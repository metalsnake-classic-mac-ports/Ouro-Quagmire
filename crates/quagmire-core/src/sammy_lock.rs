//! Sammy's special key (CODE 2 0x7122; Quagmire's seg2:0x42ba) and the
//! lock's buttons (CODE 3 0x282). NOTES-Sammy.md, "The special key and
//! the lock".
//!
//! The lock (`crate::level::Lock`, built by CODE 5 0x297e) shows a button
//! per step above its platform. Standing under one, the special key
//! presses it (robot state 60, the arm up as into a dome): the button goes
//! down, its number is entered, it comes up again; with as many entered as
//! the combination is long they are compared - right, the lock opens (a
//! mover comes, a wall goes, or a kept wall or enemy of another level is
//! taken out), wrong, the buttons show it and the entries are cleared.

use crate::draw_sammy::{Buffer, LOCK_BUTTONS};
use crate::game::{Game, Source, Stamp, Surface};
use crate::input::sect;
use crate::rect::Rect;

/// A button's picture in the sheet (191): column 0 up, 12 pressed; row
/// `step - 1`, 13 px apart.
fn button(step: i16, column: i16) -> Rect {
    let top = (step - 1) * 13;
    Rect::set(column, top, column + 11, top + 12)
}

/// The buttons all shown solved (row 65) or wrong (row 65, column 12).
const SOLVED: Rect = Rect::set(0, 65, 11, 77);
const WRONG: Rect = Rect::set(12, 65, 23, 77);

/// The buttons' mask rect.
const MASK: Rect = Rect::set(0, 0, 11, 12);

/// With `Game::easy_pickup`: how much further to either side Sammy
/// reaches an item (its strip 2 wide becomes 10, still less than the
/// robot's 12).
pub const PICKUP_REACH: i16 = 4;

impl Game {
    /// CODE 2 0x7122: the special key, in the original's order - a lock's
    /// button, a teleporter's dome, a note, the hook (out in the air, or
    /// off a wire), an item, the helicopter; with none of them a shrug.
    pub(crate) fn sammy_special(&mut self) {
        let mut found = false;
        let r = self.robot.rect;
        // the place above the robot: 5 px in, from 60 above its feet
        self.scratch = Rect::set(r.left + 5, r.bottom - 60, r.right - 5, r.bottom);
        let s = self.robot.sammy.clone();
        let (state, energy) = (self.robot.state, self.robot.energy);
        let lock = self.level.lock;
        if lock.active
            && !s.ba
            && energy > 0
            && state == 0
            && self.robot.platform == lock.p163c
            && self.robot.mode_flags[1]
            && lock.p1636 == 0
        {
            for k in 1..=lock.steps_count {
                if found {
                    continue;
                }
                let b = self.level.drawn.lock_buttons[k as usize];
                let hit = sect(self.scratch, b);
                self.scratch2 = crate::game::intersection(self.scratch, b);
                if !hit {
                    continue;
                }
                let robot = &mut self.robot;
                robot.state = 60;
                robot.sub = 1;
                // the robot under the button: its side at the button's
                let width = robot.rect.right - robot.rect.left;
                self.level.lock.p1638 = k;
                self.level.lock.p1636 = 1;
                if robot.facing_right {
                    robot.rect.left = b.left;
                    robot.rect.right = b.left + width;
                } else {
                    robot.rect.right = b.right;
                    robot.rect.left = b.right - width;
                }
                found = true;
            }
        }
        if !s.ba && energy > 0 && self.robot.state == 0 {
            for i in 1..=5 {
                let t = self.level.teleporters[i];
                if !t.active || found || t.p2 == 1 {
                    continue;
                }
                let hit = sect(t.rect, self.scratch);
                self.scratch2 = crate::game::intersection(t.rect, self.scratch);
                if hit {
                    self.robot.state = 50;
                    self.robot.sub = 1;
                    found = true;
                    self.robot.v = i as i16;
                }
            }
        }
        if !found && !s.ba && energy > 0 && self.robot.state == 0 {
            for i in 1..=5 {
                let n = self.level.notes[i];
                if !n.active || found || self.robot.platform != n.platform {
                    continue;
                }
                let mut feet = self.robot.rect;
                self.feet_for_landing(&mut feet);
                self.scratch = feet;
                let hit = sect(feet, n.rect);
                self.scratch3 = crate::game::intersection(feet, n.rect);
                if hit {
                    self.robot.state = 80;
                    self.robot.sub = 1;
                    found = true;
                    self.level.notes[i].p1 = 1;
                }
            }
        }
        let (state, sub) = (self.robot.state, self.robot.sub);
        let in_air = (sub == 2 && state == 10) || (sub == 10 && state == 11) || (sub == 10 && state == 7);
        if !found && energy > 0 && in_air && !s.b4 && !s.b5 {
            // the hook out: its rect 5 px above the head
            self.robot.sammy.w14 = 1;
            let r = self.robot.rect;
            self.hook_rect = Rect::set(r.left, r.top - 5, r.right, r.top);
            found = true;
            self.robot.sammy.b4 = true;
        }
        if !found && energy > 0 && self.robot.state == 0 && self.robot.sammy.b5 {
            // off the wire: a jump from it
            let s = &mut self.robot.sammy;
            s.b5 = false;
            if s.w14 < 20 {
                s.w14 += 20;
            }
            self.wire_hooked = -5;
            self.robot.state = 7;
            self.robot.sub = 10;
            self.robot.v = 9;
            found = true;
            self.sound(455, 2);
        }
        if !found && self.robot.state == 0 {
            for i in 1..=12 {
                let it = self.level.items[i];
                if !it.active || found {
                    continue;
                }
                // the port's tolerance (`easy_pickup`): the strip wider
                let reach = if self.easy_pickup { PICKUP_REACH } else { 0 };
                let s = self.scratch;
                let hit = sect(it.rect, Rect::set(s.left - reach, s.top, s.right + reach, s.bottom));
                self.scratch2 = crate::game::intersection(it.rect, self.scratch);
                if hit {
                    self.robot.state = 45;
                    self.robot.sub = 1;
                    found = true;
                    self.robot.v = i as i16;
                }
            }
        }
        if !found && self.robot.state == 0 {
            let s = &mut self.robot.sammy;
            if !s.bb && s.fuel > 6 {
                s.bb = true;
                s.ba = false;
                s.wc = 1;
                s.we = 2;
                found = true;
            } else if s.bb && s.ba {
                // flying: it lands (the sprite routine ends the flight)
                s.we = 10;
                found = true;
            }
        }
        let s = &self.robot.sammy;
        if !found && !s.b5 && !s.bb && self.robot.state == 0 {
            self.robot.state = 46;
            self.robot.sub = 1;
        }
    }

    /// State 80 (CODE 6 0x4298): reading a note - the arm out and back
    /// over 7 frames; at the fourth its page is shown (CODE 7 0x5840: a
    /// window of text lines, waiting for a click; the frontend's - here
    /// `Game::note_shown`) and the note's flag +1 cleared.
    pub(crate) fn reading_note(&mut self) {
        const STAND: [i16; 4] = [78, 49, 90, 93];
        match self.robot.sub {
            1 => self.anim(2, [0, 4, 11, 48], [0, 0, -1, 0]),
            2 => self.anim(3, [12, 4, 22, 48], [0, 0, -1, 0]),
            3 => self.anim(4, [23, 4, 34, 48], [0, 0, 1, 0]),
            4 => {
                self.anim(5, [23, 4, 34, 48], [0; 4]);
                self.show_note();
            }
            5 => self.anim(6, [12, 4, 22, 48], [0, 0, -1, 0]),
            6 => self.anim(7, [0, 4, 11, 48], [0, 0, 1, 0]),
            7 => {
                self.anim(1, STAND, [0, 0, 1, 0]);
                self.robot.state = 0;
            }
            _ => {}
        }
    }

    /// CODE 7 0x5840: the last note with its flag set (`-0x162` = its
    /// number) shows its page (+0x10, 1-14); its flag is cleared.
    fn show_note(&mut self) {
        let mut page = None;
        for i in 1..=5 {
            let n = self.level.notes[i];
            if n.active && n.p1 != 0 {
                page = Some(n.number);
                self.note_index = i as i16;
            }
        }
        // with none flagged the original takes a register's leftover as the
        // page; the special key flags one before this state, so one is there
        self.note_shown = page;
        let i = self.note_index as usize;
        if let Some(n) = self.level.notes.get_mut(i) {
            n.p1 = 0;
        }
    }

    /// CODE 3 0x282 (each frame, after the projectiles): a button pressed
    /// (`p1636` counts the frames from 1, `p1638` is the button): at 9 it
    /// shows pressed (sound 422) and its number is entered; at 14 it is
    /// up again; at 18, with as many entered as the combination is long
    /// (`p1632`), they are compared; at 22 (after a wrong one, set to 20)
    /// the buttons are shown up again.
    pub(crate) fn lock_buttons(&mut self) {
        if !self.level.lock.active || self.level.lock.p1636 == 0 {
            return;
        }
        let k = self.level.lock.p1638;
        let step = self.level.lock.steps.get(k as usize - 1).copied().unwrap_or(0);
        self.scratch = button(step, 0);
        self.scratch2 = button(step, 12);
        self.scratch3 = MASK;
        self.level.lock.p1636 += 1;
        let at = |g: &Game, k: i16| g.level.drawn.lock_buttons.get(k as usize).copied().unwrap_or_default();
        if self.level.lock.p1636 == 9 {
            self.sound(422, 6);
            let dst = at(self, k);
            self.button_stamp(self.scratch2, dst, Surface::Window);
            // entered: into the first free entry (at most the eighth)
            let mut d = 1;
            while self.level.entered[d] != 0 && d < 8 {
                d += 1;
            }
            self.level.entered[d] = k;
        }
        if self.level.lock.p1636 == 14 {
            let dst = at(self, k);
            self.button_stamp(self.scratch, dst, Surface::Window);
        }
        if self.level.lock.p1636 == 22 {
            for d in 1..=self.level.lock.steps_count {
                let step = self.level.lock.steps.get(d as usize - 1).copied().unwrap_or(0);
                self.scratch = button(step, 0);
                let dst = at(self, d);
                self.button_stamp(self.scratch, dst, Surface::Window);
                self.level.lock.p1636 = 0;
            }
        }
        if self.level.lock.p1636 != 18 {
            return;
        }
        self.level.lock.p1636 = 0;
        let mut entered = 1;
        while self.level.entered[entered] != 0 && entered < 8 {
            entered += 1;
        }
        if entered as i16 != self.level.lock.p1632 + 1 {
            return;
        }
        let right = (1..=8).all(|d| self.level.entered[d] == self.level.combination[d]);
        if right {
            self.lock_opens();
        } else {
            self.scratch2 = WRONG;
            for d in 1..=self.level.lock.steps_count {
                let dst = at(self, d);
                self.button_stamp(WRONG, dst, Surface::Window);
            }
            self.level.entered[1..=8].fill(0);
            self.level.lock.p1636 = 20;
        }
    }

    /// The right combination (CODE 3 0x4c6): the buttons shown solved in
    /// the window and the level, sound 431, the lock off, the level solved
    /// for good; then what it held: a mover comes (its look, its rect at
    /// its place), a wall goes (its background put back), or - a target of
    /// 1000 and more, `kind * 1000 + level * 10 + i` - wall i (1) or enemy i
    /// (2) of another level is taken out for good.
    fn lock_opens(&mut self) {
        self.level.entered[1..=8].fill(0);
        self.level.combination[1..=8].fill(0);
        self.scratch2 = SOLVED;
        for d in 1..=self.level.lock.steps_count {
            let dst = self.level.drawn.lock_buttons.get(d as usize).copied().unwrap_or_default();
            self.button_stamp(SOLVED, dst, Surface::Window);
            self.button_stamp(SOLVED, dst, Surface::Offscreen);
        }
        self.sound(431, 8);
        self.level.lock.active = false;
        let number = self.level.number;
        self.level.kept.set_solved(number, true);
        let target = self.level.lock.target;
        if target < 1000 {
            if self.level.lock.mover {
                let m = &mut self.level.movers[target as usize];
                m.active = true;
                m.source = if m.p24 != 0 { Rect::set(0, 33, 62, 39) } else { Rect::set(19, 24, 50, 30) };
                m.rect2 = if m.horizontal {
                    Rect::set(m.position, m.fixed, m.position + 31, m.fixed + 6)
                } else {
                    Rect::set(m.fixed, m.position, m.fixed + 31, m.position + 6)
                };
                m.rect = m.rect2;
            } else {
                let w = &mut self.level.walls[target as usize];
                w.active = false;
                let (x, y1, y2) = (w.x, w.y1, w.y2);
                self.scratch = Rect::set(x, y1, x + 10, y2);
                let src = self.level.drawn.item_saved[0];
                for to in [Surface::Offscreen, Surface::Window] {
                    self.stamps.push(Stamp::Copy { from: Source::Buffer(Buffer::LockWall), to, src, dst: self.scratch });
                }
            }
        } else {
            // the target is cut down to its last digit on the way
            let kind = target / 1000;
            let rest = target - 1000 * kind;
            let level = rest / 10;
            let i = rest - 10 * level;
            self.level.lock.target = i;
            match kind {
                1 => self.level.kept.set_wall(level, i as usize, false),
                2 => self.level.kept.set_enemy(level, i as usize, false),
                _ => {}
            }
        }
    }

    /// CopyMask of a button picture (sheet 191, mask 192) to `dst`.
    fn button_stamp(&mut self, src: Rect, dst: Rect, to: Surface) {
        self.stamps.push(Stamp::Mask {
            from: Source::Picture(LOCK_BUTTONS),
            mask: Source::Picture(LOCK_BUTTONS + 1),
            to,
            src,
            mask_rect: MASK,
            dst,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Item;

    /// An item 2 pixels beside Sammy's middle strip: the original shrugs,
    /// with `easy_pickup` Sammy bends down for it.
    #[test]
    fn easy_pickup_reaches_a_little_further() {
        let take = |easy: bool| {
            let mut g = Game::sammy(Vec::new(), 1);
            g.easy_pickup = easy;
            g.robot.energy = 100;
            // the robot 100..112: its strip 105..107; the item from 109
            g.robot.rect = Rect::set(100, 50, 112, 94);
            g.level.items[1] = Item { active: true, kind: 1, rect: Rect::set(109, 80, 117, 94) };
            g.sammy_special();
            g.robot.state
        };
        assert_eq!(take(false), 46, "the original: nothing found, a shrug");
        assert_eq!(take(true), 45, "picking up");
    }
}
