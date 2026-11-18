//! The robot's state machine (seg2:0x4d2a): a switch over the state
//! `-0xd26` and in most states over the sub-state `-0xd24`; each step sets
//! the source rect in the robot sheet, moves the robot's rect and sets
//! the next sub-state (seg2:0x7a10, [`Game::anim`]).
//!
//! Ported: 0 stand, 1 appear, 3 / 4 turn, 5 roll, 6 stop, 7 jump, 10 fall,
//! 11 running jump, 12 / 13 aim, 15 (the aim lowered), 16 / 17 the arm
//! moving down / up; landing (seg2:0x391a). In other files: ladders
//! 20-26 and ducking 40 / 41 (`ladder.rs`), throwing 14
//! (`projectile.rs`), teleporting 50 / 55 (`teleport.rs`), picking up
//! 45, the shrug 46 and death 30 (`items.rs`). Other states set
//! `Game::unported`.

use crate::game::{Game, aim_group};
use crate::rect::Rect;

/// The play window's bottom (its portRect, seg2:0x31f8).
pub(crate) const WINDOW_BOTTOM: i16 = 364;
const STAND: [i16; 4] = [78, 49, 90, 93];

impl Game {
    /// The play window's bottom: Quagmire's 364, Sammy's 480.
    pub(crate) fn window_bottom(&self) -> i16 {
        if self.is_sammy() { 480 } else { WINDOW_BOTTOM }
    }

    /// The vertical step of jumps and falls: `round(single(gravity · 4 ·
    /// v)) - 6` (SANE in extended, rounded to single; seg1:0x4b9c rounds,
    /// halves down).
    fn fall_step(&self) -> i16 {
        let x = (self.gravity as f64) * 4.0 * (self.robot.v as f64);
        crate::real::round_real(x as f32) - 6
    }

    /// The part of jumps after a step: speed + 1, the step's height kept in
    /// `-0x132`, landing; returns (landed, step).
    fn after_step(&mut self) -> (bool, i16) {
        self.robot.v += 1;
        let step = self.robot.rect.bottom - self.robot.old_rect.bottom;
        (self.landing(), step)
    }

    /// seg2:0x763a: jump standing.
    fn jump(&mut self) {
        if self.robot.sub == 1 {
            self.sound(426, 3);
            self.robot.v = 1;
            self.robot.sub = 10;
        }
        match self.robot.sub {
            10 => {
                let d = self.fall_step();
                self.anim(10, STAND, [0, d, 0, d]);
                let (landed, step) = self.after_step();
                if landed {
                    self.robot.sub = 11;
                    self.robot.v = step;
                }
                if self.robot.rect.top > self.window_bottom() {
                    self.robot.sub = 3;
                    self.sound(413, 20);
                    self.robot.state = 10;
                }
            }
            11 => {
                // a hard landing hurts: 2 x the last step above 6 px (Sammy,
                // CODE 6 0x6d5e: 6 x above 12, not hooked onto a wire)
                if self.is_sammy() {
                    if self.robot.v > 12 && !self.robot.sammy.b5 {
                        self.robot.energy -= 6 * self.robot.v;
                    }
                } else if self.robot.v > 6 {
                    self.robot.energy -= 2 * self.robot.v;
                }
                self.anim(16, [114, 4, 126, 47], [0, 1, 0, 0]);
            }
            16 => {
                self.robot.state = 0;
                self.anim(1, STAND, [0, -1, 0, 0]);
                self.robot.b5 = false;
            }
            _ => {
                self.anim(1, STAND, [0; 4]);
                self.robot.state = 0;
            }
        }
    }

    /// seg2:0x71aa: fall.
    fn fall(&mut self) {
        match self.robot.sub {
            1 => {
                if self.robot.energy > -1 {
                    self.robot.dying = false;
                }
                self.robot.v = 10;
                self.anim(2, STAND, [0; 4]);
            }
            2 => {
                let d = self.fall_step();
                self.anim(2, STAND, [0, d, 0, d]);
                let (landed, step) = self.after_step();
                if landed {
                    self.robot.b5 = false;
                    self.robot.state = 7;
                    self.robot.sub = 11;
                    self.robot.v = step;
                }
                if self.robot.rect.top > self.window_bottom() {
                    self.robot.sub = 3;
                    self.sound(413, 20);
                }
            }
            3 => {
                // below the window: energy - 7 a frame
                self.robot.dying = true;
                self.robot.energy -= 7;
                self.anim(3, STAND, [0; 4]);
                if self.robot.energy <= 0 {
                    self.robot.sub = 11;
                }
            }
            11 => {
                self.life_lost();
                if self.playing {
                    self.dome_lights(self.robot.sub);
                }
            }
            _ => {
                self.anim(1, STAND, [0; 4]);
                self.robot.state = 0;
            }
        }
    }

    /// seg2:0x7398: jump while rolling.
    fn running_jump(&mut self) {
        if self.robot.sub == 1 {
            self.robot.sub = 10;
            self.robot.v = 1;
            self.sound(426, 4);
        }
        const FLY: [i16; 4] = [60, 4, 77, 48];
        match self.robot.sub {
            10 => {
                let d = self.fall_step();
                self.anim(10, FLY, [4, d, 4, d]);
                let (landed, step) = self.after_step();
                if landed {
                    self.robot.sub = 11;
                    if self.is_sammy() {
                        // Sammy (CODE 6 0x6a74): by the frames in the air
                        // (+0x20 counting from 1), not the last step: 3 x
                        // (frames - 6) above 21, not hooked onto a wire
                        let v = self.robot.v;
                        if v - 6 > 21 && !self.robot.sammy.b5 {
                            self.robot.energy -= 3 * (v - 6);
                        }
                    } else if step > 6 {
                        self.robot.energy -= 2 * step;
                    }
                }
                if self.robot.rect.top > self.window_bottom() {
                    self.robot.sub = 3;
                    self.sound(413, 20);
                    self.robot.state = 10;
                }
            }
            11 => self.anim(16, [153, 4, 170, 47], [3, 1, 3, 0]),
            16 => {
                if self.robot.b5 {
                    self.anim(10, FLY, [4, -1, 4, 0]);
                    self.jump_kept = false;
                    self.robot.sub = 6;
                    self.robot.state = 5;
                } else {
                    self.anim(16, FLY, [4, -1, 4, 0]);
                    self.robot.state = 6;
                }
            }
            _ => {
                self.anim(1, STAND, [0; 4]);
                self.robot.state = 0;
            }
        }
        // on a mover: held back (seg2:0x75b2)
        if self.robot.sub > 10 && self.robot.mode_flags[2] {
            let src = self.robot.source;
            let s = [src.left, src.top, src.right, src.bottom];
            if self.robot.sub <= 16 {
                self.anim(self.robot.sub, s, [-2, 0, -2, 0]);
            }
        }
        if !self.sound_channels.contains(&3) {
            self.sound(428, 3);
        }
    }

    /// seg2:0x3516: the feet narrowed by the arm (aiming, throwing) or the
    /// roll.
    /// Sammy's (CODE 2 0x5b7c): 4 and 6 px for the arm, 6 for the roll,
    /// and the running jump (state 11) narrowed as the roll.
    pub(crate) fn feet_for_landing(&self, feet: &mut Rect) {
        let r = &self.robot;
        let sammy = self.is_sammy();
        if r.state == 13 || r.state == 14 {
            let n = match (r.aim, sammy) {
                (4..=7 | 12..=14, false) => 3,
                (8..=11, false) => 5,
                (4..=7 | 12..=14, true) => 4,
                (8..=11, true) => 6,
                _ => 0,
            };
            if n != 0 {
                if r.facing_right {
                    feet.right -= n;
                } else {
                    feet.left += n;
                }
            }
        }
        let rolling = r.state == 5 && r.sub >= 3;
        if sammy && (rolling || r.state == 11) {
            if r.facing_right {
                feet.left += 6;
            } else {
                feet.right -= 6;
            }
        } else if rolling {
            if r.facing_right {
                feet.left += 4;
            } else {
                feet.right -= 4;
            }
        }
    }

    /// seg2:0x391a: has the robot landed on a platform (not over a trap
    /// door) or a mover? Puts it on top.
    pub(crate) fn landing(&mut self) -> bool {
        if self.is_sammy() {
            return self.landing_sammy();
        }
        let mut landed = false;
        for i in 1..=10 {
            let p = self.level.platforms[i];
            if !p.active {
                continue;
            }
            let s = Rect::set(p.x1, p.y, p.x2, p.y + 5);
            self.scratch = s;
            let r = self.robot.rect;
            let mut feet = Rect::set(r.left + 2, r.bottom - 8, r.right - 2, r.bottom);
            self.feet_for_landing(&mut feet);
            let over = feet.right > s.left && feet.left < s.right;
            if over && self.robot.old_rect.bottom < s.top && r.bottom >= s.top && !self.trap_doors(i as i16, r) {
                landed = true;
                self.robot.platform = i as i16;
                self.robot.rect.bottom = p.y;
                self.robot.rect.top = p.y - 44;
            }
        }
        if landed {
            return true;
        }
        for i in 1..=5 {
            let m = self.level.movers[i];
            if !m.active {
                continue;
            }
            let mut s = Rect::set(m.rect2.left, m.rect2.top, m.rect2.right, m.rect2.top + 4);
            if m.horizontal {
                s.left += m.speed;
                s.right += m.speed;
                if m.speed > 0 {
                    s.left += 1;
                    s.right -= m.speed;
                } else {
                    s.left -= m.speed;
                    s.right -= 1;
                }
            }
            self.scratch = s;
            let r = self.robot.rect;
            let feet = Rect::set(r.left + 2, r.bottom - 8, r.right - 2, r.bottom);
            if feet.right > s.left && feet.left < s.right && self.robot.old_rect.bottom - 1 < s.top && r.bottom + 1 >= s.top {
                landed = true;
                self.robot.platform = i as i16;
                self.robot.rect.bottom = m.rect2.top;
                self.robot.rect.top = m.rect2.top - 44;
                self.robot.mode_flags[2] = true;
                self.set_mode_flags();
                if m.horizontal {
                    self.robot.rect.left += m.speed;
                    self.robot.rect.right += m.speed;
                } else {
                    self.robot.rect.top += m.speed;
                    self.robot.rect.bottom += m.speed;
                }
            }
        }
        landed
    }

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


    /// seg2:0x4d2a
    pub(crate) fn robot_states(&mut self) {
        let st = self.robot.state;
        if st == 1 || st == 0x37 {
            self.dome_lights(self.robot.sub);
        }
        if self.robot.mode_flags[2] || self.b54e {
            // riding a mover (seg2:0x4d4e)
            let m = self.level.movers[self.robot.platform as usize];
            if m.horizontal {
                self.robot.rect.left += m.speed;
                self.robot.rect.right += m.speed;
            } else if !(self.is_sammy() && self.robot.sammy.ba) {
                // (Sammy, CODE 6 0x4252: not while flying)
                let h = self.robot.rect.bottom - self.robot.rect.top;
                self.robot.rect.bottom = m.rect2.top + 1;
                self.robot.rect.top = self.robot.rect.bottom - h;
            }
        }
        if self.robot.state == 0 {
            // seg2:0x4916 with the robot standing: ready a projectile
            self.throw();
        }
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
                    9..=35 => self.anim(s + 1, STAND, [0; 4]),
                    // seg2:0x5a6e: the idle cycle starts again
                    36 => self.anim(1, STAND, [0; 4]),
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
            14 => self.throw_steps(),
            7 => self.jump(),
            10 => self.fall(),
            11 => self.running_jump(),
            20 | 25 => self.to_ladder(),
            21 => self.hang(),
            22 | 23 => self.climb(),
            24 => self.off_ladder(),
            26 => self.stepped_off(),
            30 => self.disintegrate(),
            45 => self.pick_up(),
            46 => self.shrug(),
            50 => self.teleporting(),
            60 if self.is_sammy() => self.teleporting(),
            80 if self.is_sammy() => self.reading_note(),
            55 => self.dissolving(),
            40 => self.duck(),
            41 => self.get_up(),
            s => self.unported(format!("robot state {s}")),
        }
    }
}
