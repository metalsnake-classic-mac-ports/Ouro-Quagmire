//! Sammy's own enemy kinds (15-25), dispatched by CODE 3 0x506a like
//! Quagmire's (`crate::enemies`). The record is Quagmire's (`Enemy`) with
//! Sammy's three more words: +0x2e (`vx`), +0x30 (`vy`), +0x32 (`p50`); the
//! rect at +0x26 (`zone`) often holds four counters instead.

use crate::game::{Game, Source, Stamp, Surface};
use crate::input::sect;
use crate::ladder::grow;
use crate::rect::Rect;

impl Game {
    /// Kind 15, the hopper (CODE 6 0x3316; "Macintosh clones" in the help).
    /// It bobs on its platform (+12) in a loop of frames - sub-states 2-13
    /// and 56 facing right (the flag +1 set), 52-63 and 56 facing left -
    /// and at 7, with the robot standing on its platform (mode flag +1, not
    /// hooked, no rotor starting), jumps at it (sound 433): `zone.right` =
    /// 2 · |round(1/gravity) · +10| frames, +6 = the robot's distance /
    /// that (a speed in x), `zone.bottom` = the rest; in flight (+0x28 = 5)
    /// it moves by (+6, round(gravity · t) + +10) each frame, t (+0x2e)
    /// counting, held at its platform's ends, the rest spread over the
    /// flight one px at a time; its frames turn it in the air (20-31 to the
    /// right, 70-82 to the left) and it lands at t = `zone.right` + 2 on its
    /// platform. Touching the robot in flight costs +0x32 energy a frame
    /// (+6 as built).
    pub(crate) fn hopper(&mut self, i: usize) {
        // the robot's feet against the hopper 2 px narrower and lower: the
        // intersection goes to `-0x26f2`
        let mut feet = self.robot.rect;
        self.feet_for_landing(&mut feet);
        let r = self.level.enemies[i].rect;
        let body = Rect::set(r.left + 2, r.top + 2, r.right - 2, r.bottom);
        let hit = sect(feet, body);
        self.scratch3 = if hit { crate::game::intersection(feet, body) } else { Rect::default() };
        let state = self.robot.state;
        if hit && state != 55 && state != 1 && state != 50 && self.level.enemies[i].zone.left == 5 {
            self.robot.energy -= self.level.enemies[i].p50;
        }
        let right = self.level.enemies[i].flag != 0;
        match self.level.enemies[i].sub {
            1 => {
                self.enemy_anim(i, 2, [282, 0, 299, 32], [0, 0, 0, 0]);
                let e = &mut self.level.enemies[i];
                e.zone.left = 1;
                e.p50 = e.p6;
            }
            2 | 4 | 6 | 8 | 10 | 12 | 14 | 52 | 54 | 58 | 60 | 62 | 64 => self.level.enemies[i].sub += 1,
            3 => self.enemy_anim(i, 4, [300, 0, 317, 34], [0, -2, 0, 0]),
            5 => self.enemy_anim(i, 56, [318, 0, 335, 36], [0, -2, 0, 0]),
            7 => self.hopper_jumps(i, right),
            9 => self.enemy_anim(i, 10, [282, 0, 299, 32], [0, 2, 0, 0]),
            11 => self.enemy_anim(i, 12, [264, 0, 281, 30], [0, 2, 0, 0]),
            13 => self.enemy_anim(i, 2, [282, 0, 299, 32], [0, -2, 0, 0]),
            // turning to the right in the air: once it moves less than 5
            // px a frame in y and to the right
            20 => {
                let e = self.level.enemies[i];
                if (e.rect.top - e.old_rect.top).abs() < 5 && e.p6 > 0 {
                    self.enemy_anim(i, 21, [180, 0, 197, 36], [0, 0, 0, 0]);
                }
            }
            21 => self.enemy_anim(i, 22, [198, 0, 215, 36], [0, 0, 0, 0]),
            22 => self.enemy_anim(i, 23, [216, 0, 233, 36], [0, 0, 0, 0]),
            23 => self.enemy_anim(i, 24, [36, 0, 53, 36], [0, 0, 0, 0]),
            24 => self.enemy_anim(i, 25, [18, 0, 35, 34], [0, 2, 0, 0]),
            25 => {
                self.enemy_anim(i, 100, [234, 0, 251, 32], [0, 2, 0, 0]);
                self.hopper_blinks(i);
            }
            26 => self.enemy_anim(i, 27, [18, 0, 35, 34], [0, -2, 0, 0]),
            27 => self.enemy_anim(i, 28, [36, 0, 53, 36], [0, -2, 0, 0]),
            28 => self.enemy_anim(i, 29, [54, 0, 71, 36], [0, 0, 0, 0]),
            29 => self.enemy_anim(i, 30, [72, 0, 89, 36], [0, 0, 0, 0]),
            30 => self.enemy_anim(i, 31, [90, 0, 107, 36], [0, 0, 0, 0]),
            31 => {
                self.enemy_anim(i, 32, [108, 0, 125, 36], [0, 0, 0, 0]);
                self.level.enemies[i].flag = 0;
            }
            53 => self.enemy_anim(i, 54, [126, 0, 143, 34], [0, -2, 0, 0]),
            55 => self.enemy_anim(i, 56, [108, 0, 125, 36], [0, -2, 0, 0]),
            56 => self.level.enemies[i].sub = 7,
            59 => self.enemy_anim(i, 60, [144, 0, 161, 32], [0, 2, 0, 0]),
            61 => self.enemy_anim(i, 62, [162, 0, 179, 30], [0, 2, 0, 0]),
            63 => self.enemy_anim(i, 52, [144, 0, 161, 32], [0, -2, 0, 0]),
            // the same to the left
            70 => {
                let e = self.level.enemies[i];
                if (e.rect.top - e.old_rect.top).abs() < 5 && e.p6 < 0 {
                    self.enemy_anim(i, 71, [90, 0, 107, 36], [0, 0, 0, 0]);
                }
            }
            71 => self.enemy_anim(i, 72, [72, 0, 89, 36], [0, 0, 0, 0]),
            72 => self.enemy_anim(i, 73, [54, 0, 71, 36], [0, 0, 0, 0]),
            73 => self.enemy_anim(i, 74, [36, 0, 53, 36], [0, 0, 0, 0]),
            74 => self.enemy_anim(i, 75, [18, 0, 35, 34], [0, 2, 0, 0]),
            75 => {
                self.enemy_anim(i, 200, [234, 0, 251, 32], [0, 2, 0, 0]);
                self.hopper_blinks(i);
            }
            76 => self.enemy_anim(i, 77, [18, 0, 35, 34], [0, -2, 0, 0]),
            77 => self.enemy_anim(i, 78, [36, 0, 53, 36], [0, -2, 0, 0]),
            78 => self.enemy_anim(i, 79, [216, 0, 233, 36], [0, 0, 0, 0]),
            79 => self.enemy_anim(i, 80, [198, 0, 215, 36], [0, 0, 0, 0]),
            80 => self.enemy_anim(i, 81, [180, 0, 197, 36], [0, 0, 0, 0]),
            81 => {
                self.enemy_anim(i, 82, [318, 0, 335, 36], [0, 0, 0, 0]);
                self.level.enemies[i].flag = 1;
            }
            // past the top of the jump: turning back down when t > 6 · |+10|
            100 | 200 => {
                let e = self.level.enemies[i];
                if e.p10.abs() * 6 < e.vx {
                    self.level.enemies[i].sub = if e.sub == 100 { 26 } else { 76 };
                }
            }
            _ => {}
        }
        if self.level.enemies[i].zone.left == 5 {
            self.hopper_flies(i);
        }
    }

    /// CODE 6 0x34a8, sub-state 7: the robot on the hopper's platform
    /// (+0x18 = +12), standing (mode flag +1), not hooked (+5), no rotor
    /// starting (+0xb): the jump; else on bobbing.
    fn hopper_jumps(&mut self, i: usize, right: bool) {
        let r = &self.robot;
        let e = self.level.enemies[i];
        let near = r.platform == e.p12 && r.mode_flags[1] && !r.sammy.bb && !r.sammy.b5;
        if !near {
            if right {
                self.enemy_anim(i, 8, [300, 0, 317, 34], [0, 2, 0, 0]);
            } else {
                self.enemy_anim(i, 58, [126, 0, 143, 34], [0, 2, 0, 0]);
            }
            return;
        }
        let robot_left = self.robot.rect.left;
        let e = &mut self.level.enemies[i];
        e.vx = 0;
        e.zone.left = 5;
        e.sub = 20;
        self.sound(433, 4);
        let e = &mut self.level.enemies[i];
        if !right {
            e.sub = 70;
        }
        e.zone.top = 0;
        // 1 / gravity in SANE's extended, to single, rounded (CODE 1 0x54ee)
        let per_px = crate::real::round_real((1.0 / self.gravity as f64) as f32);
        let e = &mut self.level.enemies[i];
        e.zone.right = (per_px.wrapping_mul(e.p10)).wrapping_abs().wrapping_mul(2);
        let distance = robot_left - e.rect.left;
        if e.zone.right != 0 {
            e.p6 = distance / e.zone.right;
        }
        e.zone.bottom = 1;
        if e.zone.right != 0 {
            e.zone.bottom = distance % e.zone.right;
        }
    }

    /// CODE 6 0x3c2e: the hopper in flight (+0x28 = 5).
    fn hopper_flies(&mut self, i: usize) {
        let e = self.level.enemies[i];
        // round(single(gravity · t)) + +10, SANE: single → extended, times
        // the integer t, back to single
        let fall = crate::real::round_real((self.gravity as f64 * e.vx as f64) as f32) + e.p10;
        let e = &mut self.level.enemies[i];
        grow(&mut e.rect, e.p6, fall, e.p6, fall);
        e.vx += 1;
        if e.zone.top > 0 {
            e.zone.top += 1;
        }
        let e = self.level.enemies[i];
        let p = self.level.platforms[e.p12 as usize];
        // past the platform's ends (still heading out), or every other frame
        // while `zone.top` counts: the step in x taken back
        let off_left = e.rect.left < p.x1 && (e.p6 < 0 || e.zone.bottom < 0);
        let off_right = e.rect.right > p.x2 && (e.p6 > 0 || e.zone.bottom > 0);
        if off_left || off_right || e.zone.top % 2 == 1 {
            let e = &mut self.level.enemies[i];
            grow(&mut e.rect, -e.p6, 0, -e.p6, 0);
        } else if e.zone.right + 2 != 0 && e.zone.bottom != 0 {
            // the rest of the distance, one px every (flight / rest) frames
            let every = (e.zone.right + 2) / e.zone.bottom;
            if every != 0 && e.vx % every == 0 {
                let step = if e.zone.bottom < 0 { -1 } else { 1 };
                let e = &mut self.level.enemies[i];
                grow(&mut e.rect, step, 0, step, 0);
            }
        }
        let e = self.level.enemies[i];
        if e.zone.right + 2 == e.vx {
            if e.flag != 0 {
                self.enemy_anim(i, 9, [300, 0, 317, 34], [0, 2, 0, 0]);
            } else {
                self.enemy_anim(i, 59, [126, 0, 143, 34], [0, 2, 0, 0]);
            }
            let y = self.level.platforms[e.p12 as usize].y;
            let e = &mut self.level.enemies[i];
            e.zone.left = 1;
            e.rect.bottom = y;
            e.rect.top = y - 34;
        }
    }

    /// CODE 6 0x3256: the hopper lands: rand(12) - at 1 the picture at
    /// (252, 10), at 2 the one at (252, 0) (11 x 9) is copied over (237, 3)
    /// in its own copy of the sheet (each enemy loads its own, CODE 2
    /// 0x1550), so its look changes from then on.
    fn hopper_blinks(&mut self, i: usize) {
        self.scratch = Rect::set(237, 3, 248, 12);
        let roll = self.rng.rand(12);
        self.scratch2 = if roll == 2 { Rect::set(252, 0, 263, 9) } else { Rect::set(252, 10, 263, 19) };
        if roll == 1 || roll == 2 {
            let slot = i as u8;
            self.stamps.push(Stamp::Copy { from: Source::Slot(slot), to: Surface::Slot(slot), src: self.scratch2, dst: self.scratch });
        }
    }

    /// Kind 22, the dog (CODE 7 0xb36; the help's Cocker Spaniel): walks
    /// its platform (+12) +10 px a frame (10; the flag +1: to the left),
    /// its picture a column of 16 px rows (wrapping past 112), turning in
    /// 8 frames 5 px before an end (20-27 to the right, 30-37 to the left;
    /// the turn sets +2). With the robot standing on its platform ahead of
    /// it and +2 set it runs at it biting (50, sound 454): 2 · +10 a frame,
    /// 10 energy a frame on touching (its rect 4 px lower), until 40 px past
    /// the robot or 20 px before an end (which clears +2: it bites again
    /// only after a turn). Shot (500): back to what it did, sound 456, 500
    /// points lost. Facing left its frames are 29 px to the right.
    pub(crate) fn dog(&mut self, i: usize) {
        let e = self.level.enemies[i];
        let mut lower = e.rect;
        lower.top += 4;
        self.scratch2 = lower;
        let hit = sect(self.robot.rect, lower);
        self.scratch3 = if hit { crate::game::intersection(self.robot.rect, lower) } else { Rect::default() };
        let state = self.robot.state;
        if hit && state != 55 && state != 1 && state != 50 && e.sub == 50 {
            self.robot.energy -= 10;
        }
        if e.sub == 500 {
            self.sound(456, 4);
            self.level.enemies[i].sub = e.p6;
            self.robot.score -= 500;
        }
        match self.level.enemies[i].sub {
            20 => self.enemy_anim(i, 21, [0, 128, 25, 143], [2, 0, 0, 0]),
            21 => {
                let e = &mut self.level.enemies[i];
                e.flag = 0;
                e.visible = true;
                self.enemy_anim(i, 22, [0, 238, 22, 253], [3, 0, 0, 0]);
            }
            22 => self.enemy_anim(i, 23, [0, 222, 17, 237], [5, 0, 0, 0]),
            23 => self.enemy_anim(i, 24, [0, 206, 11, 221], [6, 0, 0, 0]),
            24 => self.enemy_anim(i, 25, [0, 190, 17, 205], [0, 0, 6, 0]),
            25 => self.enemy_anim(i, 26, [0, 174, 22, 189], [0, 0, 5, 0]),
            26 => self.enemy_anim(i, 27, [0, 128, 25, 143], [0, 0, 3, 0]),
            27 => self.enemy_anim(i, 11, [0, 0, 27, 15], [0, 0, 2, 0]),
            30 => self.enemy_anim(i, 31, [0, 128, 25, 143], [0, 0, -2, 0]),
            31 => self.enemy_anim(i, 32, [0, 174, 22, 189], [0, 0, -3, 0]),
            32 => self.enemy_anim(i, 33, [0, 190, 17, 205], [0, 0, -5, 0]),
            33 => self.enemy_anim(i, 34, [0, 206, 11, 221], [0, 0, -6, 0]),
            34 => self.enemy_anim(i, 35, [0, 222, 17, 237], [-6, 0, 0, 0]),
            35 => self.enemy_anim(i, 36, [0, 238, 22, 253], [-5, 0, 0, 0]),
            36 => {
                let e = &mut self.level.enemies[i];
                e.flag = 1;
                e.visible = true;
                self.enemy_anim(i, 37, [0, 128, 25, 143], [-3, 0, 0, 0]);
            }
            37 => self.enemy_anim(i, 11, [0, 0, 27, 15], [-2, 0, 0, 0]),
            _ => {}
        }
        if self.level.enemies[i].sub == 50 {
            self.dog_bites(i);
        }
        if self.level.enemies[i].sub == 10 {
            self.dog_walks(i);
        }
        let e = &mut self.level.enemies[i];
        if e.sub == 11 {
            e.sub = 10;
        }
        if e.sub == 1 {
            self.enemy_anim(i, 10, [0, 0, 27, 15], [0, 0, 0, 0]);
        }
        let e = &mut self.level.enemies[i];
        if e.source.right < 29 && e.flag != 0 {
            grow(&mut e.source, 29, 0, 29, 0);
        }
        e.p6 = e.sub;
    }

    /// CODE 7 0xe80: the dog running at the robot, biting.
    fn dog_bites(&mut self, i: usize) {
        let robot = self.robot.rect;
        let e = &mut self.level.enemies[i];
        e.source = Rect::set(0, 144, 28, 158);
        if (e.rect.left - robot.left).abs() < 70 {
            e.source = Rect::set(0, 159, 28, 173);
        }
        let left = e.flag != 0;
        let step = if left { -2 * e.p10 } else { 2 * e.p10 };
        grow(&mut e.rect, step, 0, step, 0);
        e.rect.right = e.rect.left + 28;
        e.rect.top = e.rect.bottom - 14;
        // back to walking: 40 px past the robot, or 20 px before an end
        // (then it bites no more until it turned)
        let past = (robot.right - 40 > e.rect.left && left) || (!left && robot.left + 40 < e.rect.right);
        if past {
            e.rect.right = e.rect.left + 27;
            e.rect.top = e.rect.bottom - 15;
            e.sub = 10;
        }
        let p = self.level.platforms[e.p12 as usize];
        let at_end = (e.rect.left - 20 < p.x1 && left) || (!left && e.rect.right + 20 > p.x2);
        if at_end {
            e.sub = 10;
            e.rect.right = e.rect.left + 27;
            e.rect.top = e.rect.bottom - 15;
            e.visible = false;
        }
    }

    /// CODE 7 0xff6: the dog walking.
    fn dog_walks(&mut self, i: usize) {
        let e = &mut self.level.enemies[i];
        grow(&mut e.source, 0, 16, 0, 16);
        if e.source.top > 112 {
            e.source = Rect::set(0, 0, 27, 15);
        }
        let left = e.flag != 0;
        let step = if left { -e.p10 } else { e.p10 };
        grow(&mut e.rect, step, 0, step, 0);
        let p = self.level.platforms[e.p12 as usize];
        if e.rect.left - 5 < p.x1 && left {
            e.sub = 20;
        } else if !left && e.rect.right + 5 > p.x2 {
            e.sub = 30;
        }
        let e = self.level.enemies[i];
        let r = &self.robot;
        if r.platform == e.p12 && r.mode_flags[1] {
            let ahead = (r.rect.right < e.rect.left && left) || (!left && r.rect.left > e.rect.right);
            if ahead && e.visible {
                self.level.enemies[i].sub = 50;
                self.sound(454, 4);
            }
        }
    }
}
