//! Sammy's helicopter (NOTES-Sammy.md, "The helicopter"). With fuel above
//! 6 the special key starts the rotor (`crate::sammy_lock`: +0xb, the
//! step +0xc from 1); the sprite routine counts the steps (CODE 3 0x1132,
//! `Game::robot_sprite_sammy`) and at 7 the robot flies (+0xa). Flying,
//! the up key lifts it 1 px a frame for 1 fuel (CODE 2 0x6da6), the down
//! key lowers it 2 px (CODE 2 0x6f78); left and right roll it as on the
//! ground, which it never loses while flying (CODE 2 0x6248). Here: what
//! stops it - a platform, a wall's lower end or a mover above its head
//! (CODE 2 0x6014, also run every frame by the input while flying), a
//! platform or a wall's top below its feet (CODE 2 0x5e98).

use crate::game::Game;
use crate::rect::Rect;

impl Game {
    /// The robot's head (its top 8 px) narrowed as the feet are (CODE 2
    /// 0x5b7c), into the second scratch rect.
    fn head(&mut self) -> Rect {
        let r = self.robot.rect;
        let mut head = Rect::set(r.left, r.top, r.right, r.top + 8);
        self.feet_for_landing(&mut head);
        self.scratch2 = head;
        head
    }

    /// Its feet (its lowest 8 px), narrowed, into the second scratch rect.
    fn feet_box(&mut self) -> Rect {
        let r = self.robot.rect;
        let mut feet = Rect::set(r.left, r.bottom - 8, r.right, r.bottom);
        self.feet_for_landing(&mut feet);
        self.scratch2 = feet;
        feet
    }

    /// CODE 2 0x6014: flying up into something. A platform (12 px from its
    /// top; unless a trap door there opens - tested with the head 7 px
    /// higher) or a wall's lower end piece (12 px) the head came up through
    /// since last frame (its old top below the thing's bottom, its top now
    /// at or above it) pushes the robot down 1 px; a mover (5 px below its
    /// rect, the tests inclusive) puts its top 1 px under the mover.
    pub(crate) fn head_bump(&mut self) {
        for i in 1..=10 {
            let p = self.level.platforms[i];
            if !p.active {
                continue;
            }
            self.scratch = Rect::set(p.x1, p.y, p.x2, p.y + 12);
            let head = self.head();
            self.scratch3 = Rect::set(head.left, head.top - 7, head.right, head.bottom - 7);
            if self.came_up_through(head, false) && !self.trap_doors(i as i16, self.scratch3) {
                self.robot.rect.top += 1;
                self.robot.rect.bottom += 1;
            }
        }
        for i in 1..=10 {
            let end = self.level.walls[i].ends[1];
            if !end.active {
                continue;
            }
            self.scratch = Rect::set(end.from, end.at, end.to, end.at + 12);
            let head = self.head();
            if self.came_up_through(head, false) {
                self.robot.rect.top += 1;
                self.robot.rect.bottom += 1;
            }
        }
        for i in 1..=5 {
            let m = self.level.movers[i];
            if !m.active {
                continue;
            }
            let mut below = m.rect2;
            below.bottom += 5;
            self.scratch = below;
            let head = self.head();
            if self.came_up_through(head, true) {
                let r = &mut self.robot.rect;
                let h = r.bottom - r.top;
                r.top = below.bottom + 1;
                r.bottom = r.top + h;
            }
        }
    }

    /// The head over the scratch rect's width, its old top below the rect's
    /// bottom and its top now at or above it (`inclusive`: the movers' test
    /// with >= and <=).
    fn came_up_through(&self, head: Rect, inclusive: bool) -> bool {
        let s = self.scratch;
        let (old_top, top) = (self.robot.old_rect.top, self.robot.rect.top);
        if inclusive {
            head.right >= s.left && head.left <= s.right && old_top >= s.bottom && top <= s.bottom
        } else {
            head.right > s.left && head.left < s.right && old_top > s.bottom && top <= s.bottom
        }
    }

    /// CODE 2 0x5e98: flying down onto something. A platform (from 1 px
    /// below its top; unless a trap door under the feet opens) or a wall's
    /// top end piece the feet came down to since last frame (their old
    /// bottom above its top, the bottom now at or below it) sets the robot
    /// on it, 1 px above (it flies on, hovering there).
    pub(crate) fn fly_down_onto(&mut self) {
        for i in 1..=10 {
            let p = self.level.platforms[i];
            if !p.active {
                continue;
            }
            self.scratch = Rect::set(p.x1, p.y + 1, p.x2, p.y + 5);
            let feet = self.feet_box();
            if self.came_down_to(feet) && !self.trap_doors(i as i16, feet) {
                self.set_down();
            }
        }
        for i in 1..=10 {
            let end = self.level.walls[i].ends[0];
            if !end.active {
                continue;
            }
            self.scratch = Rect::set(end.from, end.at + 1, end.to, end.at + 5);
            let feet = self.feet_box();
            if self.came_down_to(feet) {
                self.set_down();
            }
        }
    }

    fn came_down_to(&self, feet: Rect) -> bool {
        let s = self.scratch;
        let (old_bottom, bottom) = (self.robot.old_rect.bottom, self.robot.rect.bottom);
        feet.right > s.left && feet.left < s.right && old_bottom < s.top && bottom >= s.top
    }

    /// The robot's bottom 1 px above the scratch rect's top.
    fn set_down(&mut self) {
        let r = &mut self.robot.rect;
        let h = r.bottom - r.top;
        r.bottom = self.scratch.top - 1;
        r.top = r.bottom - h;
    }
}
