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

    /// Kind 23 (CODE 7 0x530; sheet 209): hovers (1-8, a 4-frame wing beat)
    /// and at the end of each beat, at rand(2) = 1, flies off (10, sound
    /// 435) 6 px a frame towards the farther end of its platform (+12; the
    /// distances in +0x30, +0x32, then the speed in +0x32), costing 2
    /// energy a frame when it meets the robot's feet (15); back to
    /// hovering 10 px before that end or at rand(27) = 5. It holds an item
    /// (kind +10): each hit (500; only while not flying off) counts +6 down
    /// (100 points, sound 440, the last 442); at 0, 400 points more, the
    /// item (12) is built under it and drawn, and it flies out to the right
    /// (20) for good.
    pub(crate) fn carrier(&mut self, i: usize) {
        let mut feet = self.robot.rect;
        self.feet_for_landing(&mut feet);
        self.scratch3 = feet;
        let e = self.level.enemies[i];
        if e.sub == 15 {
            let hit = sect(feet, e.rect);
            self.scratch3 = if hit { crate::game::intersection(feet, e.rect) } else { Rect::default() };
            let state = self.robot.state;
            if hit && state != 55 && state != 1 && state != 50 {
                self.robot.energy -= 2;
            }
        }
        if e.sub == 500 {
            // +0x2e: the sub-state before the hit
            if e.vx < 10 {
                self.level.enemies[i].p6 -= 1;
                if self.level.enemies[i].p6 > 0 {
                    self.sound(440, 4);
                } else {
                    self.sound(442, 4);
                }
                self.robot.score += 100;
            }
            let e = &mut self.level.enemies[i];
            e.sub = e.vx;
            if e.p6 == 0 {
                self.robot.score += 400;
                self.level.enemies[i].sub = 20;
                self.carrier_drops(i);
            }
        }
        let e = self.level.enemies[i];
        let p = self.level.platforms[e.p12 as usize];
        match e.sub {
            1 => self.enemy_anim(i, 2, [0, 50, 31, 74], [0, 0, 0, 0]),
            2 => self.enemy_anim(i, 3, [0, 75, 31, 99], [0, 0, 0, 0]),
            3 => self.enemy_anim(i, 4, [0, 100, 31, 124], [0, 0, 0, 0]),
            4 => self.enemy_anim(i, 5, [0, 75, 31, 99], [0, 0, 0, 0]),
            5 => {
                self.enemy_anim(i, 6, [0, 50, 31, 74], [0, 0, 0, 0]);
                if self.rng.rand(2) == 1 {
                    self.level.enemies[i].sub = 10;
                }
            }
            6 => self.enemy_anim(i, 7, [0, 25, 31, 49], [0, 0, 0, 0]),
            7 => self.enemy_anim(i, 8, [0, 0, 31, 24], [0, 0, 0, 0]),
            8 => self.enemy_anim(i, 1, [0, 25, 31, 49], [0, 0, 0, 0]),
            10 => {
                self.sound(435, 4);
                let e = &mut self.level.enemies[i];
                e.vy = (e.rect.left - p.x1).abs();
                e.p50 = (p.x2 - e.rect.right).abs();
                e.p50 = if e.p50 > e.vy { 6 } else { -6 };
                let d = e.p50;
                self.enemy_anim(i, 15, [0, 125, 31, 149], [d, 0, d, 0]);
            }
            15 => {
                let d = e.p50;
                self.enemy_anim(i, 15, [0, 125, 31, 149], [d, 0, d, 0]);
                self.level.enemies[i].flag = 0;
                if self.rng.rand(27) == 5 {
                    self.level.enemies[i].flag = 1;
                }
                let e = &mut self.level.enemies[i];
                if (e.p50 > 0 && e.rect.right + 10 > p.x2) || (e.p50 < 0 && e.rect.left - 10 < p.x1) {
                    e.flag = 1;
                }
                if e.flag != 0 {
                    e.sub = 1;
                }
            }
            20 => {
                self.enemy_anim(i, 20, [0, 125, 31, 149], [6, 0, 6, 0]);
                if self.level.enemies[i].rect.left > 650 {
                    self.level.enemies[i].active = false;
                    let level = self.level.number;
                    self.level.kept.set_enemy(level, i, false);
                }
            }
            _ => {}
        }
        let e = &mut self.level.enemies[i];
        e.vx = e.sub;
    }

    /// CODE 7 0x602: the carrier's item (kind +10) built as item 12 under
    /// it (CODE 5 0x2bce: x + 10, its platform), the background under it
    /// saved at `-0x47c` in the items' buffer, and its picture drawn into
    /// the window and the level - by the kind item 12 has (built or not):
    /// 13 the small sheet, 12 its own, else the platform set at the rect
    /// chosen by +10 (the scratch rect kept for kinds outside 1-11).
    fn carrier_drops(&mut self, i: usize) {
        use crate::draw_sammy::{set_sheet, Buffer, ITEM_12, SMALL_ITEMS};
        use crate::level::{Builder, Call};
        let e = self.level.enemies[i];
        let call = Call { builder: Builder::Item, args: vec![12, e.p10, e.rect.left + 10, e.p12] };
        self.level.call_sammy(&call, &mut self.rng);
        let item = self.level.items[12];
        let end = self.level.drawn.items_end;
        let saved = Rect::set(end, 0, item.rect.right - item.rect.left + end, item.rect.bottom - item.rect.top);
        self.level.drawn.item_saved[12] = saved;
        self.stamps.push(Stamp::Copy { from: Source::Offscreen, to: Surface::Buffer(Buffer::Items), src: item.rect, dst: saved });
        match e.p10 {
            1 | 6..=8 => self.scratch = Rect::set(107, 0, 112, 14),
            2 | 9..=11 => self.scratch = Rect::set(113, 0, 118, 14),
            3 => self.scratch = Rect::set(107, 14, 117, 20),
            4 => self.scratch = Rect::set(107, 21, 117, 26),
            5 => self.scratch = Rect::set(107, 26, 117, 29),
            _ => {}
        }
        let (sheet, mask) = match item.kind {
            13 => {
                self.scratch = Rect::set(38, 32, 45, 45);
                (SMALL_ITEMS, SMALL_ITEMS - 1)
            }
            12 => {
                self.scratch = Rect::set(0, 64, 11, 73);
                (ITEM_12, ITEM_12 + 1)
            }
            _ => set_sheet(self.level.drawn.set),
        };
        let src = self.scratch;
        for to in [Surface::Window, Surface::Offscreen] {
            self.stamps.push(Stamp::Mask { from: Source::Picture(sheet), mask: Source::Picture(mask), to, src, mask_rect: src, dst: item.rect });
        }
    }

    /// Kind 17, the pelican (CODE 6 0x18f6; the help's "needs fuel for its
    /// young"). Its nest sits on wall +12 (`zone` top and left; `zone`
    /// bottom then counts the nest's mode: 1 waiting, 5 fuel taken, 10
    /// feeding, 15 fed), its young are a second sprite (state +10, CODE 6
    /// 0x185c). With the robot holding fuel (or after a hit) it flies
    /// across at the robot's height from the side it faces (2; +0x2e 1-2,
    /// 5 px a frame, following the robot's bottom - 10 up and down);
    /// touching the robot's feet takes all its fuel (and, once hit, with
    /// no fuel left, its life: +6 = -200). With fuel taken - or at
    /// rand(800) = 5 - it flies to the nest (3-4), feeds the young for 45
    /// frames (5-49) and leaves. Hit (500): sound 438, 2000 points, +6 =
    /// -100 from then on.
    pub(crate) fn pelican(&mut self, i: usize) {
        let mut feet = self.robot.rect;
        self.feet_for_landing(&mut feet);
        let r = self.level.enemies[i].rect;
        let body = Rect::set(r.left + 2, r.top + 2, r.right - 2, r.bottom);
        let hit = sect(feet, body);
        self.scratch3 = if hit { crate::game::intersection(feet, body) } else { Rect::default() };
        let state = self.robot.state;
        if hit && state != 55 && state != 1 && state != 50 {
            let e = &mut self.level.enemies[i];
            if e.p6 == -100 && self.robot.sammy.fuel == 0 && e.zone.bottom != 5 {
                self.robot.energy = 0;
                e.p6 = -200;
            }
            self.robot.sammy.fuel = 0;
            self.level.enemies[i].zone.bottom = 5;
        }
        if self.level.enemies[i].sub == 500 {
            let e = &mut self.level.enemies[i];
            e.sub = e.p6;
            self.sound(438, 4);
            self.level.enemies[i].p6 = -100;
            self.robot.score += 2000;
        }
        if matches!(self.level.enemies[i].zone.bottom, 5 | 10 | 15) {
            self.pelican_young(i);
        }
        self.pelican_flies(i);
        self.pelican_states(i);
        self.pelican_follows(i);
        let e = &mut self.level.enemies[i];
        if e.p6 != -100 && e.p6 != -200 {
            e.p6 = e.sub;
        }
    }

    /// CODE 6 0x185c: the young's picture step: `src` from the sheet into
    /// `scratch`, drawn `-dy` px high from the nest's top + 1, `dx` from its
    /// left (`scratch2`; `scratch3` 2 px larger all round, what the sprite
    /// pass restores), and their next state.
    fn pelican_young_step(&mut self, i: usize, next: i16, src: [i16; 4], dx: i16, dy: i16) {
        let z = self.level.enemies[i].zone;
        self.scratch = Rect::set(src[0], src[1], src[2], src[3]);
        let width = src[2] - src[0];
        self.scratch2 = Rect::set(z.left + dx, z.top + dy + 1, z.left + dx + width, z.top + 1);
        let mut around = self.scratch2;
        grow(&mut around, -2, -2, 2, 2);
        self.scratch3 = around;
        self.level.enemies[i].p10 = next;
    }

    /// CODE 6 0x19f4: the young, while fuel is coming (5), fed (10) or
    /// done (15): they rise out of the nest (1-6), open their beaks (10-15;
    /// held at 12 while fed), sink back (25-29) and wait (1). States 7-9
    /// and 16-24 draw the scratch rects as they are. Queued as a sprite
    /// of the pelican's sheet (CODE 3 0x9a4).
    fn pelican_young(&mut self, i: usize) {
        const BEAK: [i16; 4] = [0, 89, 9, 0];
        let tall = |h: i16| [BEAK[0], BEAK[1], BEAK[2], 89 + h];
        let e = self.level.enemies[i];
        match e.p10 {
            1 => self.pelican_young_step(i, 2, tall(1), 4, -1),
            2 => self.pelican_young_step(i, 3, tall(2), 4, -2),
            3 => self.pelican_young_step(i, 4, tall(3), 4, -3),
            4 => self.pelican_young_step(i, 5, tall(4), 4, -4),
            5 => self.pelican_young_step(i, 6, tall(5), 4, -5),
            6 => self.pelican_young_step(i, 10, tall(6), 4, -5),
            10 => self.pelican_young_step(i, 11, [0, 83, 10, 88], 4, -5),
            11 => self.pelican_young_step(i, 12, [0, 77, 10, 82], 4, -5),
            12 => {
                self.pelican_young_step(i, 13, [0, 71, 11, 76], 3, -5);
                if e.zone.bottom == 10 {
                    self.level.enemies[i].p10 -= 1;
                }
            }
            13 => self.pelican_young_step(i, 14, [0, 77, 10, 82], 4, -5),
            14 => self.pelican_young_step(i, 15, [0, 83, 10, 88], 4, -5),
            15 => {
                self.sound(443, 4);
                self.pelican_young_step(i, 10, tall(6), 4, -6);
                if e.zone.bottom == 15 {
                    self.level.enemies[i].p10 = 25;
                }
            }
            25 => self.pelican_young_step(i, 26, tall(5), 4, -5),
            26 => self.pelican_young_step(i, 27, tall(4), 4, -4),
            27 => self.pelican_young_step(i, 28, tall(3), 4, -3),
            28 => self.pelican_young_step(i, 29, tall(2), 4, -2),
            29 => {
                self.pelican_young_step(i, 2, tall(1), 4, 0);
                let e = &mut self.level.enemies[i];
                if e.p6 == -200 {
                    e.p6 = 0;
                }
                e.zone.bottom = 1;
                e.p10 = 1;
            }
            _ => {}
        }
        let kind = self.level.enemies[i].kind;
        self.sprites.push(crate::game::Sprite {
            sheet: crate::game::Sheet::Enemy(kind),
            source: self.scratch,
            dest: self.scratch2,
            old: self.scratch3,
            id: 50 + i as u16,
        });
    }

    /// CODE 6 0x1d3a: the pelican's flight by +0x2e: near the robot (1 ↔ 2
    /// within 100 px: the other set of pictures, 1 px taller), to the nest
    /// (3-4: 2 px a frame, landing on it within 9 / 3 px), feeding (5-49)
    /// and leaving (50 → 1).
    fn pelican_flies(&mut self, i: usize) {
        let robot_left = self.robot.rect.left;
        let e = &mut self.level.enemies[i];
        let near = (robot_left - e.rect.left).abs();
        if e.vx == 1 && near < 100 {
            e.rect.bottom += 1;
            e.sub += 10;
            e.vx = 2;
        }
        if e.vx == 2 && near > 100 {
            e.rect.bottom -= 1;
            e.sub -= 10;
            e.vx = 1;
        }
        let left = e.flag == 1;
        if e.vx == 3 || e.vx == 4 {
            let d = if left { -2 } else { 2 };
            grow(&mut e.rect, d, 0, d, 0);
            let (z, height) = (e.zone, e.source.bottom - e.source.top);
            if e.rect.left - z.left < 9 && e.flag != 0 {
                e.sub += 30;
                e.rect = Rect::set(z.left + 5, z.top - 23, z.left + 45, z.top - 23 + height + 10);
                e.vx = 5;
                e.zone.bottom = 10;
            }
            let (z, height) = (e.zone, e.source.bottom - e.source.top);
            if e.flag != 1 && z.left - e.rect.right + 3 < 0 {
                e.sub += 30;
                e.rect = Rect::set(z.left - 28, z.top - 23, z.left + 12, z.top - 23 + height + 10);
                e.vx = 5;
                e.zone.bottom = 10;
            }
        }
        if e.vx > 4 {
            e.vx += 1;
            if e.vx == 50 {
                e.vx = 1;
                e.rect.bottom -= 10;
                if e.flag != 0 {
                    e.rect.left = e.rect.right - 34;
                } else {
                    e.rect.right = e.rect.left + 34;
                }
                e.sub -= 30;
                e.p10 = 11;
                e.zone.bottom = 15;
            }
        }
    }

    /// CODE 6 0x1f2a: the pelican's states.
    fn pelican_states(&mut self, i: usize) {
        match self.level.enemies[i].sub {
            1 => {
                // the nest on top of wall +12, stamped
                let e = self.level.enemies[i];
                let w = self.level.walls[e.p12 as usize];
                let nest = Rect::set(w.x - 4, w.y1 - 7, w.x + 12, w.y1);
                self.level.enemies[i].p6 = 0;
                self.level.enemies[i].zone = nest;
                self.scratch = Rect::set(0, 63, 16, 70);
                self.stamp_enemy(i, self.scratch, nest);
                let e = &mut self.level.enemies[i];
                e.p10 = 1;
                e.zone.bottom = 0;
                e.zone.right = 0;
                e.sub = 2;
                e.flag = 1;
                e.vx = 0;
            }
            2 => self.pelican_starts(i),
            5 => self.enemy_anim(i, 6, [0, 15, 34, 26], [0, 3, 0, 0]),
            6 => self.enemy_anim(i, 7, [0, 27, 34, 38], [0, 0, 0, 0]),
            7 => self.enemy_anim(i, 8, [0, 39, 34, 50], [0, 0, 0, 0]),
            8 => self.enemy_anim(i, 9, [0, 51, 34, 62], [0, 0, 0, 0]),
            9 => self.enemy_anim(i, 10, [0, 39, 34, 50], [0, 0, 0, 0]),
            10 => self.enemy_anim(i, 11, [0, 27, 34, 38], [0, 0, 0, 0]),
            11 => self.enemy_anim(i, 12, [0, 15, 34, 26], [0, 0, 0, 0]),
            12 => self.enemy_anim(i, 5, [0, 0, 34, 14], [0, -3, 0, 0]),
            15 => self.enemy_anim(i, 16, [35, 16, 69, 28], [0, 3, 0, 0]),
            16 => self.enemy_anim(i, 17, [35, 29, 69, 41], [0, 0, 0, 0]),
            17 => self.enemy_anim(i, 18, [35, 42, 69, 54], [0, 0, 0, 0]),
            18 => self.enemy_anim(i, 19, [35, 55, 69, 67], [0, 0, 0, 0]),
            19 => self.enemy_anim(i, 20, [35, 42, 69, 54], [0, 0, 0, 0]),
            20 => self.enemy_anim(i, 21, [35, 29, 69, 41], [0, 0, 0, 0]),
            21 => self.enemy_anim(i, 22, [35, 16, 69, 28], [0, 0, 0, 0]),
            22 => self.enemy_anim(i, 15, [35, 0, 69, 15], [0, -3, 0, 0]),
            35 => self.enemy_anim(i, 36, [70, 25, 110, 46], [0, 3, 0, 0]),
            36 => self.enemy_anim(i, 37, [70, 47, 110, 68], [0, 0, 0, 0]),
            37 => self.enemy_anim(i, 38, [70, 69, 110, 90], [0, 0, 0, 0]),
            38 => self.enemy_anim(i, 39, [70, 91, 110, 112], [0, 0, 0, 0]),
            39 => self.enemy_anim(i, 40, [70, 69, 110, 90], [0, 0, 0, 0]),
            40 => self.enemy_anim(i, 41, [70, 47, 110, 68], [0, 0, 0, 0]),
            41 => self.enemy_anim(i, 42, [70, 25, 110, 46], [0, 0, 0, 0]),
            42 => self.enemy_anim(i, 35, [70, 0, 110, 24], [0, -3, 0, 0]),
            _ => {}
        }
    }

    /// CODE 6 0x1fae, state 2 (waiting off the window): with the robot
    /// holding fuel (or once hit) it comes at the robot's height from the
    /// side it faces (650 / -50; 10 px higher when the robot ducks); then
    /// with fuel taken - or at rand(800) = 5, drawn each such frame - it
    /// flies to the nest at its height instead.
    fn pelican_starts(&mut self, i: usize) {
        let state = self.robot.state;
        if state == 55 || state == 1 || state == 50 {
            return;
        }
        let top = self.robot.rect.top;
        let e = self.level.enemies[i];
        if self.robot.sammy.fuel > 0 || e.p6 == -100 || e.p6 == -200 {
            let e = &mut self.level.enemies[i];
            e.rect = if e.flag != 0 { Rect::set(650, top + 15, 684, top + 29) } else { Rect::set(-50, top + 15, -16, top + 29) };
            e.source = Rect::set(0, 0, 34, 14);
            if state == 40 {
                grow(&mut e.rect, 0, -10, 0, -10);
            }
            e.sub = 5;
            e.vx = 1;
        }
        let fuel_taken = self.level.enemies[i].zone.bottom == 5;
        let chance = self.rng.rand(800) == 5;
        if fuel_taken || chance {
            let e = &mut self.level.enemies[i];
            e.vx = 3;
            if e.zone.bottom != 5 {
                e.p10 = 1;
            }
            e.zone.bottom = 5;
            let z = e.zone;
            e.rect = if e.flag != 0 { Rect::set(650, z.top - 25, 684, z.top - 11) } else { Rect::set(-50, z.top - 25, -16, z.top - 11) };
            e.source = Rect::set(0, 0, 34, 14);
            e.sub = 5;
        }
    }

    /// CODE 6 0x2500: shot, from 35 on, its pictures 41 px further; flying
    /// at the robot (+0x2e 1-2) it follows the robot's bottom - 10 (+0x32,
    /// last frame's +0x30) 2 px a frame (up 1 px while the rotor starts)
    /// and crosses 5 px a frame, turning back to waiting (2) off the
    /// window; facing right its pictures are 152 px further.
    fn pelican_follows(&mut self, i: usize) {
        let robot_bottom = self.robot.rect.bottom;
        let rotor_starting = self.robot.sammy.bb;
        let e = &mut self.level.enemies[i];
        if e.sub >= 35 && e.p6 == -200 {
            grow(&mut e.source, 41, 0, 41, 0);
        }
        if e.vx == 1 || e.vx == 2 {
            e.p50 = robot_bottom - 10;
            if e.p50 > e.vy {
                grow(&mut e.rect, 0, 2, 0, 2);
            } else if e.p50 < e.vy {
                let up = if rotor_starting { -1 } else { -2 };
                grow(&mut e.rect, 0, up, 0, up);
            }
            e.vy = e.p50;
            let d = if e.flag != 1 { 5 } else { -5 };
            grow(&mut e.rect, d, 0, d, 0);
            if e.rect.right + 5 < -10 && e.flag != 0 {
                e.flag = 0;
                e.sub = 2;
                e.vx = 0;
            } else if e.flag != 1 && e.rect.left > 655 {
                e.flag = 1;
                e.sub = 2;
                e.vx = 0;
            }
        }
        if e.flag != 1 && e.vx != 0 {
            grow(&mut e.source, 152, 0, 152, 0);
        }
    }
}
