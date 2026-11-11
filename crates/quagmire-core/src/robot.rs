//! The robot's state machine (seg2:0x4d2a): a switch over the state
//! `-0xd26` and in most states over the sub-state `-0xd24`; each step sets
//! the source rect in the robot sheet, moves the robot's rect and sets
//! the next sub-state (seg2:0x7a10, [`Game::anim`]).
//!
//! Ported: 0 stand, 1 appear, 12 / 13 aim, 15 (the aim lowered after
//! dying), 16 / 17 the arm moving down / up. Other states set
//! `Game::unported`.

use crate::game::{Game, aim_group};
use crate::rect::Rect;

impl Game {
    /// seg2:0x7a10: source rect (left, top, right, bottom), deltas added to
    /// the robot's left, top, right, bottom - mirrored when it faces left
    /// (left and right deltas swapped and negated) - and the next sub-state.
    pub(crate) fn anim(&mut self, next: i16, src: [i16; 4], d: [i16; 4]) {
        let [mut dl, dt, mut dr, db] = d;
        if !self.robot.facing_right {
            let old = dl;
            dl = -dr;
            dr = -old;
        }
        let r = &mut self.robot;
        r.source = Rect::set(src[0], src[1], src[2], src[3]);
        r.rect.left += dl;
        r.rect.top += dt;
        r.rect.right += dr;
        r.rect.bottom += db;
        r.sub = next;
    }

    /// seg2:0x4916 (from the state machine, the robot standing): ready a
    /// projectile.
    fn ready_projectile(&mut self) {
        if self.robot.projectiles > 0 && self.robot.state == 0 {
            self.robot.state = 12;
            self.robot.sub = 1;
        }
    }

    /// seg2:0x4d2a
    pub(crate) fn robot_states(&mut self) {
        let st = self.robot.state;
        if st == 1 || st == 0x37 {
            self.dome_lights(self.robot.sub);
        }
        if self.robot.mode_flags[2] || self.b54e {
            self.unported("riding a mover (seg2:0x4d4e)");
        }
        if self.robot.state == 0 {
            self.ready_projectile();
        }
        const STAND: [i16; 4] = [78, 49, 90, 93];
        // the arm per aim group: source rects
        const ARM: [[i16; 4]; 5] = [[139, 49, 150, 93], [323, 49, 338, 93], [187, 49, 204, 93], [259, 49, 274, 93], [91, 49, 102, 93]];
        match self.robot.state {
            0 => {
                self.jump_kept = false;
                let s = self.robot.sub;
                match s {
                    1 => self.anim(2, STAND, [0; 4]),
                    2..=8 => {
                        let left = 13 * (s - 2);
                        self.anim(s + 1, [left, 49, left + 12, 93], [0; 4]);
                    }
                    9..=36 => self.anim(s + 1, STAND, [0; 4]),
                    _ => {
                        self.anim(1, STAND, [0; 4]);
                        self.robot.state = 0;
                    }
                }
                if self.robot.dying {
                    self.robot.state = 30;
                    self.robot.sub = 1;
                }
            }
            1 => {
                let s = self.robot.sub;
                self.anim(s + 1, [78, 93 - s, 90, 93], [0, -1, 0, 0]);
                if self.robot.sub > 43 {
                    let r = &mut self.robot;
                    r.source = Rect::set(r.source.left, r.source.bottom - 44, r.source.right, r.source.bottom);
                    r.rect = Rect::set(r.rect.left, r.rect.bottom - 44, r.rect.right, r.rect.bottom);
                }
                if self.robot.sub == 44 {
                    self.robot.state = 0;
                    self.robot.sub = 1;
                }
            }
            12 => {
                let dr = [-1, 3, 5, 3, -1];
                match aim_group(self.robot.aim) {
                    g @ 1..=5 => self.anim(1, ARM[g as usize - 1], [0, 0, dr[g as usize - 1], 0]),
                    _ => {
                        self.anim(1, STAND, [0; 4]);
                        self.robot.state = 0;
                    }
                }
                self.robot.state = 13;
            }
            13 => match aim_group(self.robot.aim) {
                g @ 1..=5 => self.anim(1, ARM[g as usize - 1], [0; 4]),
                _ => {
                    self.anim(1, STAND, [0; 4]);
                    self.robot.state = 0;
                }
            },
            15 => {
                let dr = match self.robot.aim {
                    1..=3 | 15..=17 => Some(1),
                    4..=7 | 12..=14 => Some(-3),
                    8..=11 => Some(-5),
                    _ => None,
                };
                if let Some(dr) = dr {
                    self.anim(1, STAND, [0, 0, dr, 0]);
                }
                self.robot.state = 0;
            }
            16 => {
                // the arm one group down (seg2:0x6ed0; aims 1..14)
                let (src, dr) = match self.robot.aim {
                    1..=3 => (Some(ARM[0]), -4),
                    4..=7 => (Some(ARM[1]), -2),
                    8..=11 => (Some(ARM[2]), 2),
                    12..=14 => (Some(ARM[3]), 4),
                    _ => (None, 0),
                };
                if let Some(src) = src {
                    self.anim(1, src, [0, 0, dr, 0]);
                }
                self.robot.state = 13;
            }
            17 => {
                // the arm one group up (seg2:0x6fa4; aims 4..17)
                let (src, dr) = match self.robot.aim {
                    4..=7 => (Some(ARM[1]), 4),
                    8..=11 => (Some(ARM[2]), 2),
                    12..=14 => (Some(ARM[3]), -2),
                    15..=17 => (Some(ARM[4]), -4),
                    _ => (None, 0),
                };
                if let Some(src) = src {
                    self.anim(1, src, [0, 0, dr, 0]);
                }
                self.robot.state = 13;
            }
            3 | 4 => {
                // turn round (seg2:0x6288)
                match self.robot.sub {
                    1 => self.anim(2, [0, 4, 11, 48], [0, 0, -1, 0]),
                    2 => self.anim(3, [12, 4, 22, 48], [0, 0, -1, 0]),
                    3 => self.anim(4, [23, 4, 34, 48], [-1, 0, 0, 0]),
                    4 => {
                        self.anim(5, [12, 4, 22, 48], [1, 0, 0, 0]);
                        self.turn();
                    }
                    5 => self.anim(6, [0, 4, 11, 48], [0, 0, 1, 0]),
                    6 => {
                        self.anim(1, STAND, [0, 0, 1, 0]);
                        self.robot.state = if self.robot.b5 { 5 } else { 0 };
                    }
                    _ => {
                        self.anim(1, STAND, [0; 4]);
                        self.robot.state = 0;
                    }
                }
            }
            5 => {
                // roll (seg2:0x63d0); the sound only if no priority-3 sound plays
                let thrust = |g: &mut Game| {
                    if !g.sound_channels.contains(&3) {
                        g.sound(428, 3);
                    }
                };
                match self.robot.sub {
                    1 => {
                        thrust(self);
                        self.anim(2, [35, 4, 46, 48], [0, 0, -1, 0]);
                    }
                    2 => self.anim(3, [47, 4, 59, 48], [-1, 0, 0, 0]),
                    3 => self.anim(4, [96, 4, 113, 48], [-4, 0, 1, 0]),
                    4 => {
                        thrust(self);
                        self.anim(5, [78, 4, 95, 48], [2, 0, 2, 0]);
                    }
                    5 => {
                        self.anim(6, [60, 4, 77, 48], [4, 0, 4, 0]);
                        if self.jump_kept {
                            self.jump_kept = false;
                            self.action_jump();
                        }
                    }
                    6 => {
                        thrust(self);
                        self.anim(7, [60, 4, 77, 48], [4, 0, 4, 0]);
                    }
                    7 => {
                        thrust(self);
                        self.anim(8, [78, 4, 95, 48], [4, 0, 4, 0]);
                    }
                    8 => {
                        thrust(self);
                        self.anim(6, [96, 4, 113, 48], [4, 0, 4, 0]);
                    }
                    _ => {
                        self.anim(1, STAND, [0; 4]);
                        self.robot.state = 0;
                    }
                }
                if self.ground_lost() || self.robot.dying {
                    self.robot.state = 6;
                }
                let [left, right, ..] = self.keys;
                let held = |g: &Game, c: i16| crate::input::char_to_key(c).is_some_and(|k| crate::input::down(&g.keymap, k));
                if !(held(self, left) || held(self, right)) {
                    self.release_left_right();
                }
            }
            6 => {
                // stop rolling (seg2:0x7078)
                if self.robot.sub > 6 {
                    self.robot.sub = 6;
                }
                match self.robot.sub {
                    6 => self.anim(5, [78, 4, 95, 48], [2, 0, 2, 0]),
                    5 => self.anim(4, [96, 4, 113, 48], [1, 0, 1, 0]),
                    4 => self.anim(3, [47, 4, 59, 48], [4, 0, -1, 0]),
                    3 => self.anim(2, [35, 4, 46, 48], [1, 0, 0, 0]),
                    2 => {
                        self.anim(1, STAND, [0, 0, 1, 0]);
                        self.robot.state = 0;
                        if self.ground_lost() {
                            self.robot.state = 10;
                        }
                    }
                    _ => {
                        self.anim(1, STAND, [0; 4]);
                        self.robot.state = 0;
                    }
                }
            }
            s => self.unported(format!("robot state {s}")),
        }
    }
}
