//! Throwing (seg2:0x4916, state 14 at seg2:0x689e, the launch
//! seg2:0x4524) and the projectile's flight (seg3:0x106c).
//!
//! The projectile lives in the robot record (+0x92 ... +0xb2). Its kind
//! comes from the slot `b[n]` of the projectile thrown (n = projectiles
//! left); from 1000 on it is exploding (1000 ... 1004, then gone).

use crate::game::{Game, aim_group};
use crate::ladder::grow;
use crate::rect::Rect;

/// The arm per aim group (as in the robot's states 12-17).
const ARM: [[i16; 4]; 5] = [[139, 49, 150, 93], [323, 49, 338, 93], [187, 49, 204, 93], [259, 49, 274, 93], [91, 49, 102, 93]];

/// The explosion's first frame (PICT 132), set when it hits a wall or a
/// platform or when the button is pressed with a projectile in flight.
const BURST: Rect = Rect { top: 46, left: 38, bottom: 51, right: 45 };

impl Game {
    /// seg2:0x4916: the mouse button (or the state machine with the robot
    /// standing). Standing: ready a projectile (state 12); aiming: throw
    /// (state 14), and a projectile still in flight explodes.
    pub(crate) fn throw(&mut self) {
        if self.robot.projectiles <= 0 {
            return;
        }
        if self.robot.state == 0 {
            self.robot.state = 12;
            self.robot.sub = 1;
        } else if self.robot.state == 13 {
            self.robot.state = 14;
            self.robot.sub = 1;
            if self.is_sammy() {
                // CODE 2 0x7a24
                self.sammy_throw_from_aiming();
            } else if self.robot.throwing && self.robot.p_kind < 1000 {
                self.robot.p_kind = 1000;
                self.sound(405, 3);
                self.burst();
            }
        }
    }

    /// The explosion starts: its picture, the rect 2 px wider to the left,
    /// 1 px to the top and right.
    fn burst(&mut self) {
        let r = &mut self.robot;
        r.p_source = BURST;
        let q = r.p_rect;
        r.p_rect = Rect::set(q.left - 2, q.top - 1, q.right + 1, q.bottom);
    }

    /// State 14: the throwing arm (seg2:0x689e), 6 frames by aim group; the
    /// projectile leaves at the end (seg2:0x4524).
    pub(crate) fn throw_steps(&mut self) {
        let g = aim_group(self.robot.aim);
        let s = self.robot.sub;
        if (1..=5).contains(&g) && (1..=6).contains(&s) {
            let [l, t, r, b] = ARM[g as usize - 1];
            let w = r - l;
            // the arm swings out over three frames and back
            let k = [1, 2, 3, 2, 1, 0][s as usize - 1];
            let left = l + k * (w + 1);
            self.anim(s + 1, [left, t, left + w, b], [0; 4]);
        }
        if self.robot.sub == 4 {
            self.sound(427, 4);
        }
        if self.robot.sub == 7 {
            self.robot.sub = 1;
            self.robot.state = 13;
            if self.is_sammy() {
                self.sammy_launch();
            } else {
                self.launch();
            }
            if self.robot.projectiles == 0 {
                self.robot.state = 15;
            }
        }
    }

    /// seg2:0x4524: the projectile leaves the hand: its rect by aim group
    /// and facing, its kind and picture from its slot, its speed by aim
    /// (seg2:0x44f8).
    fn launch(&mut self) {
        let r = &mut self.robot;
        let (top, left, right) = (r.rect.top, r.rect.left, r.rect.right);
        // (x from the robot's side, y from its top) per aim group
        const AT: [(i16, i16); 5] = [(3, -1), (14, 0), (18, 15), (15, 23), (3, 29)];
        if let g @ 1..=5 = aim_group(r.aim) {
            let (dx, dy) = AT[g as usize - 1];
            r.p_rect = if r.facing_right {
                Rect::set(left + dx, top + dy, left + dx + 4, top + dy + 4)
            } else {
                Rect::set(right - dx - 4, top + dy, right - dx, top + dy + 4)
            };
        }
        r.throwing = true;
        let n = r.projectiles as usize;
        r.p_kind = r.b[n].1;
        r.b[n].0 = false;
        // seg2:0x18ae: kinds 1 and 2; any other leaves the source as it was
        match r.p_kind {
            1 => r.p_source = Rect::set(0, 0, 4, 4),
            2 => r.p_source = Rect::set(0, 4, 4, 8),
            _ => {}
        }
        r.projectiles -= 1;
        r.p_old = r.p_rect;
        r.p_time = 0;
        if (1..=17).contains(&r.aim) {
            r.p_vy = r.aim - 9;
            r.p_vx = 8 - (r.aim - 9).abs();
            if !r.facing_right {
                r.p_vx = -r.p_vx;
            }
        }
    }

    /// seg3:0x106c: the projectile's frame.
    pub(crate) fn projectile(&mut self) {
        if !self.robot.throwing {
            return;
        }
        let r = self.robot.rect;
        let body = Rect::set(r.left + 4, r.top, r.right - 4, r.bottom);
        // its own projectile hurts the robot after 10 frames
        if crate::input::sect(body, self.robot.p_rect) && self.robot.p_time > 10 && self.robot.state != 55 && self.robot.state != 1 {
            self.robot.energy = 0;
        }
        // falling: vy + round(single(gravity · t)) (seg1:0x4b9c)
        let x = (self.gravity as f64) * (self.robot.p_time as f64);
        let dy = crate::real::round_real(x as f32) + self.robot.p_vy;
        let vx = self.robot.p_vx;
        grow(&mut self.robot.p_rect, vx, dy, vx, dy);
        self.robot.p_source = Rect::set(0, 0, 4, 4);
        let p = &mut self.robot;
        let q = p.p_rect;
        match p.p_kind {
            1000 => {
                p.p_kind += 1;
                p.p_source = Rect::set(28, 46, 37, 53);
                p.p_rect = Rect::set(q.left - 1, q.top - 1, q.right + 1, q.bottom + 1);
            }
            1001 => {
                p.p_kind += 1;
                p.p_source = BURST;
                p.p_rect = Rect::set(q.left + 1, q.top + 1, q.right - 1, q.bottom - 1);
            }
            1002 => {
                p.p_kind += 1;
                p.p_source = Rect::set(46, 46, 51, 50);
                p.p_rect = Rect::set(q.left + 1, q.top + 1, q.right - 1, q.bottom);
            }
            1003 => {
                p.p_kind += 1;
                p.p_source = Rect::set(52, 46, 54, 48);
                p.p_rect = Rect::set(q.left + 2, q.top + 1, q.right - 1, q.bottom - 1);
            }
            1004 => {
                // gone; its last picture is erased from the window through
                // its mask unless it meets the status bar (seg3:0x12a0)
                p.throwing = false;
                self.scratch = Rect::set(0, 302, 512, 334);
                let (old, src) = (p.p_old, p.p_source);
                if !crate::input::sect(self.scratch, old) {
                    self.stamps.push(crate::game::Stamp::Mask {
                        from: crate::game::Source::Offscreen,
                        mask: crate::game::Source::SmallMask,
                        to: crate::game::Surface::Window,
                        src: old,
                        mask_rect: src,
                        dst: old,
                    });
                }
            }
            _ => {}
        }
        // walls (kind ≠ 0)
        for i in 1..=10 {
            let w = self.level.walls[i];
            if !w.active || w.kind == 0 {
                continue;
            }
            self.scratch = Rect::set(w.x, w.y1, w.x + 6, w.y2);
            if crate::input::sect(self.robot.p_rect, self.scratch) && self.robot.p_kind < 1000 {
                self.robot.p_kind = 1000;
                self.sound(405, 3);
                self.burst();
            }
        }
        // platforms (not the red ones); a trap door opens instead
        for i in 1..=10 {
            let pl = self.level.platforms[i];
            if !pl.active || pl.kind == 1 {
                continue;
            }
            self.scratch = Rect::set(pl.x1, pl.y, pl.x2, pl.y + 8);
            if crate::input::sect(self.robot.p_rect, self.scratch) && self.robot.p_kind < 1000 {
                let rect = self.robot.p_rect;
                if !self.trap_doors(i as i16, rect) {
                    self.robot.p_kind = 1000;
                    self.sound(405, 3);
                    self.burst();
                }
            }
        }
        if self.robot.throwing {
            // seg3:0x8b0: its picture into the sprite queue
            let r = &self.robot;
            self.sprites.push(crate::game::Sprite { sheet: crate::game::Sheet::Projectile, source: r.p_source, dest: r.p_rect, old: r.p_old, id: 30 });
            let p = &mut self.robot;
            p.p_old = p.p_rect;
            p.p_time += 1;
            let q = p.p_rect;
            if q.left > 512 || q.right < 0 || q.top > 364 || q.bottom < 0 {
                p.throwing = false;
            }
        }
    }
}
