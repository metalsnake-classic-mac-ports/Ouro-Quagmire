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

    /// Kind 20, the laser (CODE 7 0x149a): a gun on a wall (+12 the wall,
    /// +10 its y; the flag +1: on the wall's left side, facing left). It
    /// turns towards the robot one step a frame through seven directions,
    /// sub-states 2 (up) to 8 (down), 5 level, and fires a bolt in its
    /// direction (+0x30) when the robot is on its side and the last bolt
    /// left the window 16 frames ago (+12 counts the frames). The bolt
    /// (+0x26) flies 8 px a frame and empties the energy. Shot (500): it
    /// flashes for 3 frames (+0x2e 10-12; 150 points, sound 445) and loses
    /// one of its +6 hits; with none left it turns down (+0x2e = 100,
    /// sound 448) and stays as a wreck (200), stamped into the level.
    pub(crate) fn laser(&mut self, i: usize) {
        if self.level.enemies[i].sub == 1 {
            self.laser_mounts(i);
        }
        let e = self.level.enemies[i];
        if e.sub == 500 || (e.vx > 0 && e.vx != 100 && e.vx != 200) {
            self.laser_hit(i);
        }
        let e = self.level.enemies[i];
        if e.vx == 100 || (e.sub != 1 && e.vx != 200) {
            self.laser_aims(i);
        }
        let e = self.level.enemies[i];
        let robot_left = self.robot.rect.left;
        let facing = (robot_left < e.rect.left && e.flag != 0) || (robot_left > e.rect.left && e.flag == 0);
        if e.p12 > 15 && (e.vy != 0 || (facing && e.vx != 100 && e.vx != 200)) {
            self.laser_bolt(i);
        }
        let e = self.level.enemies[i];
        if e.vx == 100 && e.sub == 8 {
            self.level.enemies[i].vx = 200;
        } else if e.vx == 200 {
            self.laser_wrecked(i);
        }
        let e = &mut self.level.enemies[i];
        e.p12 += 1;
        // facing left its pictures are 46 px to the right in the sheet
        if e.source.right < 46 && e.flag != 0 {
            grow(&mut e.source, 46, 0, 46, 0);
        }
    }

    /// CODE 7 0x14b4: built: level, at the wall's x (+12, the wall's
    /// number), 20 x 9; +12 then counts the frames.
    fn laser_mounts(&mut self, i: usize) {
        self.enemy_anim(i, 5, [0, 63, 20, 72], [0, 0, 0, 0]);
        let e = self.level.enemies[i];
        let x = self.level.walls.get(e.p12 as usize).map_or(0, |w| w.x);
        let e = &mut self.level.enemies[i];
        let y = e.p10;
        e.rect = if e.flag != 0 { Rect::set(x - 20, y, x, y + 9) } else { Rect::set(x + 8, y, x + 28, y + 9) };
        e.p12 = 0;
    }

    /// CODE 7 0x1544: shot (500) or flashing (+0x2e 10-12): its direction
    /// back from its picture; the flash (by the hits left: 5 and more,
    /// 4, 3, 2, none for 1) over its muzzle end, queued as a sprite, wiped
    /// from the window at 12 through the flash's mask.
    fn laser_hit(&mut self, i: usize) {
        let e = self.level.enemies[i];
        let sub = match e.source.top {
            0 => Some(2),
            24 => Some(3),
            46 => Some(4),
            63 => Some(5),
            73 => Some(6),
            90 => Some(7),
            // 58: the wreck's picture
            58 | 112 => Some(8),
            _ => None,
        };
        if let Some(sub) = sub {
            self.level.enemies[i].sub = sub;
        }
        self.scratch = match e.p6 {
            5.. => Rect::set(21, 58, 31, 77),
            4 => Rect::set(21, 78, 31, 97),
            3 => Rect::set(21, 98, 31, 117),
            2 => Rect::set(21, 118, 31, 137),
            1 => Rect::set(0, 0, 0, 0),
            _ => Rect::set(21, 58, 31, 77),
        };
        let e = self.level.enemies[i];
        // the muzzle end: lower when it points up, higher when down
        let (from_top, from_bottom) = match e.sub {
            2 => (14, 0),
            3 => (12, 0),
            4 => (7, 0),
            6 => (0, 7),
            7 => (0, 12),
            8 => (0, 14),
            _ => (0, 0),
        };
        let mut mask_rect = Rect::set(21, 58, 31, 77);
        if e.flag != 0 {
            grow(&mut self.scratch, 46, 0, 46, 0);
            grow(&mut mask_rect, 46, 0, 46, 0);
        }
        let r = e.rect;
        let (top, bottom) = (r.top + from_top - 5, r.bottom - from_bottom + 5);
        self.scratch2 =
            if e.flag != 0 { Rect::set(r.right - 10, top, r.right, bottom) } else { Rect::set(r.left, top, r.left + 10, bottom) };
        if self.scratch.top == 0 {
            self.scratch2 = Rect::set(r.right, r.top, r.right, r.top);
        }
        let kind = e.kind;
        if e.vx == 12 {
            let e = &mut self.level.enemies[i];
            e.old_rect.top -= 6;
            e.old_rect.bottom += 6;
            // its slot's mask: the kind's (the laser's sheet is never changed)
            let flash = self.scratch2;
            self.stamps.push(Stamp::Mask {
                from: Source::Offscreen,
                mask: Source::EnemyMask(kind),
                to: Surface::Window,
                src: flash,
                mask_rect,
                dst: flash,
            });
        } else {
            self.sprites.push(crate::game::Sprite {
                sheet: crate::game::Sheet::Enemy(kind),
                source: self.scratch,
                dest: self.scratch2,
                old: self.scratch2,
                id: LASER_FLASH_SPRITE + i as u16,
            });
        }
        let e = &mut self.level.enemies[i];
        if e.vx == 0 {
            self.robot.score += 150;
            e.vx = 10;
            e.p6 -= 1;
            self.sound(445, 4);
        } else {
            e.vx += 1;
        }
        let e = &mut self.level.enemies[i];
        if e.vx > 12 {
            e.vx = 0;
            if e.p6 == 0 {
                e.vx = 100;
                self.sound(448, 8);
            }
        }
    }

    /// CODE 7 0x1856: the direction towards the robot's top + 15 from the
    /// muzzle (its top, lower when pointing up) and its near side, by the
    /// ratio of the distances (integer division); turning down (8) once
    /// its hits are gone. One step a frame; facing left it keeps its right
    /// side where it is.
    fn laser_aims(&mut self, i: usize) {
        let e = self.level.enemies[i];
        let robot = self.robot.rect;
        let muzzle = match e.sub {
            2 => 14,
            3 => 12,
            4 => 7,
            _ => 0,
        };
        let mut dy = e.rect.top + muzzle - (robot.top + 15);
        let mut dx = if e.flag == 1 { e.rect.right - robot.right } else { e.rect.left - robot.left };
        if dy == 0 {
            dy = 1;
        }
        if dx == 0 {
            dx = 1;
        }
        // divs.w, the quotient made positive
        let ratio = |a: i16, b: i16| (a as i32 / b as i32).abs();
        let mut aim = e.sub;
        if ratio(dy, dx) >= 2 {
            aim = if dy > 0 { 2 } else { 8 };
        } else if ratio(dx, dy) >= 4 {
            aim = 5;
        } else if ratio(dx, dy) >= 2 {
            aim = if dy > 0 { 4 } else { 6 };
        } else if ratio(dy, dx) >= 1 || ratio(dx, dy) >= 1 {
            aim = if dy > 0 { 3 } else { 7 };
        }
        if e.vx == 100 {
            aim = 8;
        }
        self.scratch = e.rect;
        if aim > e.sub {
            match e.sub {
                2 => self.enemy_anim(i, 3, [0, 24, 18, 45], [0, 2, 5, 0]),
                3 => self.enemy_anim(i, 4, [0, 46, 20, 62], [0, 5, 2, 0]),
                4 => self.enemy_anim(i, 5, [0, 63, 20, 72], [0, 7, 0, 0]),
                5 => self.enemy_anim(i, 6, [0, 73, 20, 89], [0, 0, 0, 7]),
                6 => self.enemy_anim(i, 7, [0, 90, 18, 111], [0, 0, -2, 5]),
                7 => self.enemy_anim(i, 8, [0, 112, 13, 135], [0, 0, -5, 2]),
                _ => {}
            }
        } else if aim < e.sub {
            match e.sub {
                3 => self.enemy_anim(i, 2, [0, 0, 13, 23], [0, -2, -5, 0]),
                4 => self.enemy_anim(i, 3, [0, 24, 18, 45], [0, -5, -2, 0]),
                5 => self.enemy_anim(i, 4, [0, 46, 20, 62], [0, -7, 0, 0]),
                6 => self.enemy_anim(i, 5, [0, 63, 20, 72], [0, 0, 0, -7]),
                7 => self.enemy_anim(i, 6, [0, 73, 20, 89], [0, 0, 2, -5]),
                8 => self.enemy_anim(i, 7, [0, 90, 18, 111], [0, 0, 5, -2]),
                _ => {}
            }
        }
        let e = &mut self.level.enemies[i];
        if e.flag != 0 {
            let shift = e.rect.right - self.scratch.right;
            e.rect.right -= shift;
            e.rect.left -= shift;
        }
    }

    /// CODE 7 0x1c10: the bolt: started (sound 441) in the laser's
    /// direction at its muzzle, it moves each frame (queued as a sprite,
    /// not once the laser is a wreck) and is gone off the window; on the
    /// robot's feet it empties the energy.
    fn laser_bolt(&mut self, i: usize) {
        let e = self.level.enemies[i];
        if e.vy == 0 {
            let r = e.rect;
            let start = match e.sub {
                2 => Some(Rect::set(r.right - 3, r.top - 15, r.right + 2, r.top)),
                3 => Some(Rect::set(r.right, r.top - 13, r.right + 13, r.top)),
                4 => Some(Rect::set(r.right, r.top - 5, r.right + 15, r.top)),
                5 => Some(Rect::set(r.right, r.top + 3, r.right + 16, r.top + 4)),
                6 => Some(Rect::set(r.right, r.bottom - 3, r.right + 15, r.bottom + 2)),
                7 => Some(Rect::set(r.right, r.bottom, r.right + 13, r.bottom + 13)),
                8 => Some(Rect::set(r.right - 3, r.bottom, r.right + 2, r.bottom + 15)),
                _ => None,
            };
            let e = &mut self.level.enemies[i];
            e.vy = e.sub;
            if let Some(z) = start {
                e.zone = z;
            }
            e.p50 = 5;
            // facing left: as wide, ending at its left side
            if e.flag != 0 {
                let width = e.zone.right - e.zone.left;
                e.zone.left = r.left - width;
                e.zone.right = e.zone.left + width;
            }
            self.sound(441, 4);
        }
        let e = self.level.enemies[i];
        let old = e.zone;
        let picture = match e.vy {
            2 => Some(Rect::set(21, 14, 26, 29)),
            3 => Some(Rect::set(21, 44, 34, 57)),
            4 => Some(Rect::set(21, 0, 36, 5)),
            5 => Some(Rect::set(21, 6, 37, 7)),
            6 => Some(Rect::set(21, 8, 36, 13)),
            7 => Some(Rect::set(21, 30, 34, 43)),
            8 => Some(Rect::set(27, 14, 32, 29)),
            _ => None,
        };
        if let Some(p) = picture {
            self.scratch = p;
        }
        if e.flag != 0 {
            grow(&mut self.scratch, 46, 0, 46, 0);
        }
        // its step (left, top) of a rect in `-0x26fa`
        let step = match e.vy {
            2 => Some(Rect::set(3, -7, 2, -6)),
            3 => Some(Rect::set(5, -5, 5, -5)),
            4 => Some(Rect::set(7, -3, 6, -2)),
            5 => Some(Rect::set(8, 0, 8, 0)),
            6 => Some(Rect::set(7, 3, 6, 2)),
            7 => Some(Rect::set(5, 5, 5, 5)),
            8 => Some(Rect::set(3, 7, 2, 6)),
            _ => None,
        };
        if let Some(s) = step {
            self.scratch2 = s;
        }
        let (dx, dy) = (self.scratch2.left, self.scratch2.top);
        let dx = if e.flag == 1 { -dx } else { dx };
        let kind = e.kind;
        let e = &mut self.level.enemies[i];
        grow(&mut e.zone, dx, dy, dx, dy);
        if e.vx != 200 {
            let bolt = e.zone;
            self.sprites.push(crate::game::Sprite {
                sheet: crate::game::Sheet::Enemy(kind),
                source: self.scratch,
                dest: bolt,
                old,
                id: LASER_BOLT_SPRITE + i as u16,
            });
        } else {
            e.zone = old;
        }
        let e = &mut self.level.enemies[i];
        e.p50 += 1;
        let z = e.zone;
        if z.bottom < 0 || z.right < -10 || z.top > 500 || z.left > 650 {
            e.p50 = 0;
            e.vy = 0;
            e.p12 = 0;
        }
        let mut feet = self.robot.rect;
        self.feet_for_landing(&mut feet);
        let hit = sect(feet, z);
        self.scratch3 = if hit { crate::game::intersection(feet, z) } else { Rect::default() };
        let state = self.robot.state;
        if hit && state != 55 && state != 1 && state != 50 {
            self.robot.energy = 0;
        }
    }

    /// CODE 7 0x2072: the wreck stamped into the window and the level's
    /// offscreen, the bolt wiped from the window; gone for good.
    fn laser_wrecked(&mut self, i: usize) {
        let mut source = Rect::set(32, 58, 45, 81);
        if self.level.enemies[i].flag != 0 {
            grow(&mut source, 46, 0, 46, 0);
        }
        self.level.enemies[i].source = source;
        let e = self.level.enemies[i];
        self.stamp_enemy(i, source, e.rect);
        self.stamps.push(Stamp::Copy { from: Source::Offscreen, to: Surface::Window, src: e.zone, dst: e.zone });
        self.level.enemies[i].vx = 200;
        self.gone_for_good(i);
        self.level.enemies[i].active = false;
    }

    /// Kind 21, falling ice (CODE 7 0x116a): an icicle of three sizes
    /// (+0x32 = rand(3): 14, 19 or 24 px long) comes down into the window
    /// one px every +10 frames (10), hangs there wobbling by +1, -2, +2, -1
    /// px every +10 frames (20) and falls at rand(7) = 2 then (sound 457)
    /// or when shot (500): from its column (+12), +0x30 counting from 6, by
    /// round(gravity · +0x30) a frame. Touching the robot once costs 30
    /// energy per size step. Below y 540 it waits 14 · +10 frames and comes
    /// again (1).
    pub(crate) fn falling_ice(&mut self, i: usize) {
        let e = &mut self.level.enemies[i];
        if e.sub >= 500 {
            e.rect.left = e.p12;
            e.rect.right = e.rect.left + 9;
            e.vy = 6;
            e.sub = 30;
        }
        if e.sub == 10 {
            e.vx += 1;
            if e.vx == e.p10 {
                e.vx = 0;
                e.vy = 1;
                grow(&mut e.rect, 0, 1, 0, 1);
                if e.rect.top >= 0 {
                    e.sub = 20;
                }
            }
        }
        if self.level.enemies[i].sub == 20 {
            self.falling_ice_wobbles(i);
        }
        if self.level.enemies[i].sub >= 30 {
            self.falling_ice_falls(i);
        }
        if self.level.enemies[i].sub == 1 {
            self.falling_ice_comes(i);
        }
    }

    /// CODE 7 0x11f0: hanging: every +10 frames a step of +0x30 px in x,
    /// the next one of 1 → -2 → 2 → -1 → 1, and the roll for falling.
    fn falling_ice_wobbles(&mut self, i: usize) {
        let e = &mut self.level.enemies[i];
        e.vx += 1;
        if e.vx != e.p10 {
            return;
        }
        e.vx = 0;
        let step = e.vy;
        grow(&mut e.rect, step, 0, step, 0);
        e.vy = match step {
            -2 => 2,
            -1 => 1,
            1 => -2,
            2 => -1,
            other => other,
        };
        if self.rng.rand(7) == 2 {
            self.sound(457, 4);
            let e = &mut self.level.enemies[i];
            e.rect.left = e.p12;
            e.rect.right = e.rect.left + 9;
            e.vy = 6;
            e.sub = 30;
        }
    }

    /// CODE 7 0x1298: falling, and counting below the window.
    fn falling_ice_falls(&mut self, i: usize) {
        // the robot's feet are narrowed (CODE 2 0x5b7c) into `-0x26f2`, but
        // the test takes the robot's whole rect and overwrites them
        let mut feet = self.robot.rect;
        self.feet_for_landing(&mut feet);
        let e = self.level.enemies[i];
        let robot = self.robot.rect;
        let hit = sect(robot, e.rect);
        self.scratch3 = if hit { crate::game::intersection(robot, e.rect) } else { Rect::default() };
        let state = self.robot.state;
        if hit && state != 55 && state != 1 && state != 50 && e.zone.left == 5 {
            self.robot.energy -= e.p50.wrapping_mul(30);
            self.level.enemies[i].zone.left = 1;
        }
        if e.rect.top <= 540 {
            // round(single(gravity · t)), SANE as in the hopper's flight
            let fall = crate::real::round_real((self.gravity as f64 * e.vy as f64) as f32);
            grow(&mut self.level.enemies[i].rect, 0, fall, 0, fall);
        }
        let e = &mut self.level.enemies[i];
        e.vy += 1;
        if e.rect.top > 540 {
            e.sub += 1;
            if e.sub == e.p10.wrapping_mul(14).wrapping_add(30) {
                e.sub = 1;
            }
        }
    }

    /// CODE 7 0x13b6: a new icicle above the window at its column, its size
    /// by rand(3); facing right (the flag +1 not 1) its pictures are 10 px
    /// to the right.
    fn falling_ice_comes(&mut self, i: usize) {
        let size = self.rng.rand(3);
        let e = &mut self.level.enemies[i];
        e.zone.left = 5;
        e.p50 = size;
        e.p12 = e.rect.left;
        e.rect = Rect::set(e.rect.left, -14, e.rect.left + 9, 0);
        match size {
            1 => self.enemy_anim(i, 10, [0, 0, 9, 14], [0, 0, 0, 0]),
            2 => self.enemy_anim(i, 10, [0, 15, 9, 34], [0, -5, 0, 0]),
            3 => self.enemy_anim(i, 10, [0, 35, 9, 59], [0, -10, 0, 0]),
            _ => {}
        }
        let e = &mut self.level.enemies[i];
        e.vx = 0;
        if e.flag != 1 {
            grow(&mut e.source, 10, 0, 10, 0);
        }
    }

    /// Kind 24, the bomber (CODE 7 0x0): at rand(25) = 5 it comes in at y
    /// +10 from beyond an edge (the flag +1: from the right) and flies
    /// across 8 px a frame, its two frames changing every 6. Over the
    /// robot - twice as far below as 50 px behind its right side - it drops
    /// a bomb (sound 437; one at a time) that flies on 4 px a frame and
    /// falls by round(gravity · t), and explodes on a platform or a mover
    /// it reaches from above (sound 400): 6 frames that empty the energy on
    /// the robot's feet. Shot (500): 100 points, sound 449, flies on. Past
    /// the far edge it turns and waits again (1).
    pub(crate) fn bomber(&mut self, i: usize) {
        let mut feet = self.robot.rect;
        self.feet_for_landing(&mut feet);
        self.scratch3 = feet;
        let e = self.level.enemies[i];
        if e.vx > 199 {
            let hit = sect(feet, e.zone);
            self.scratch3 = if hit { crate::game::intersection(feet, e.zone) } else { Rect::default() };
            let state = self.robot.state;
            if hit && state != 55 && state != 1 && state != 50 {
                self.robot.energy = 0;
            }
        }
        if e.sub == 500 {
            // back to what it did (+6 keeps last frame's sub-state)
            self.level.enemies[i].sub = e.p6;
            self.sound(449, 4);
            self.robot.score += 100;
        }
        let e = self.level.enemies[i];
        if e.sub == 1 && e.vx == 0 && self.rng.rand(25) == 5 {
            self.level.enemies[i].rect = Rect::set(0, 0, 0, 0);
            let y = e.p10;
            if e.flag != 0 {
                self.enemy_anim(i, 2, [0, 0, 40, 8], [650, y, 690, y + 8]);
            } else {
                self.enemy_anim(i, 2, [41, 0, 81, 8], [-50, y, -10, y + 8]);
            }
            self.level.enemies[i].p12 = 0;
        }
        if self.level.enemies[i].sub == 2 {
            self.bomber_flies(i);
        }
        let e = self.level.enemies[i];
        if e.vx > 199 {
            self.bomber_explodes(i);
        } else if e.vx > 0 {
            self.bomber_bomb_falls(i);
        }
        let e = &mut self.level.enemies[i];
        e.p6 = e.sub;
    }

    /// CODE 7 0x120: flying across, dropping a bomb, turning past the far
    /// edge.
    fn bomber_flies(&mut self, i: usize) {
        let robot = self.robot.rect;
        let e = &mut self.level.enemies[i];
        let left = e.flag != 0;
        let step = if left { -8 } else { 8 };
        grow(&mut e.rect, step, 0, step, 0);
        e.p12 += 1;
        if e.p12 == 26 {
            grow(&mut e.source, 0, -9, 0, -9);
            e.p12 = 0;
        }
        if e.p12 == 6 {
            grow(&mut e.source, 0, 9, 0, 9);
            e.p12 = 20;
        }
        if e.vx == 0 {
            let behind = robot.right + if left { 50 } else { -50 };
            let mut dx = (e.rect.left + 20 - behind).wrapping_abs();
            let mut dy = (e.rect.bottom - robot.bottom).wrapping_abs();
            if dx == 0 {
                dx = 1;
            }
            if dy == 0 {
                dy = 1;
            }
            if dy / dx > 1 {
                e.vx = 8;
                e.vy = if left { -4 } else { 4 };
                let r = e.rect;
                e.zone = Rect::set(r.left + 15, r.top + 5, r.left + 21, r.top + 8);
                self.sound(437, 4);
            }
        }
        let e = &mut self.level.enemies[i];
        if (e.rect.right < -5 && e.flag != 0) || (e.rect.left > 645 && e.flag == 0) {
            e.flag = if e.flag != 0 { 0 } else { 1 };
            e.sub = 1;
        }
    }

    /// CODE 7 0x27e: the explosion (+0x2e 200-205, picture (82, 0) 42 x
    /// 27), queued as a sprite over the bomb's last place; at 206 it is
    /// over.
    fn bomber_explodes(&mut self, i: usize) {
        let e = self.level.enemies[i];
        if e.vx == 200 {
            self.sound(400, 30);
        }
        self.scratch2 = Rect::set(82, 0, 124, 27);
        let e = &mut self.level.enemies[i];
        e.vx += 1;
        self.scratch = e.zone;
        // what the sprite pass restores reaches down to the bomb's last place
        if e.p50 > self.scratch.bottom {
            self.scratch.bottom = e.p50;
            e.p50 = 0;
        }
        if e.vx == 206 {
            let z = e.zone;
            e.zone = Rect::set(z.left, z.top, z.left, z.top);
            self.scratch2 = Rect::set(0, 0, 0, 0);
            e.vx = 0;
        }
        let (kind, dest) = (e.kind, e.zone);
        self.sprites.push(crate::game::Sprite {
            sheet: crate::game::Sheet::Enemy(kind),
            source: self.scratch2,
            dest,
            old: self.scratch,
            id: BOMB_SPRITE + i as u16,
        });
    }

    /// CODE 7 0x336: the bomb falls (picture (0, 18) 6 x 3), gone below y
    /// 510; it explodes on a platform's or mover's top it passed this
    /// frame, strictly between its ends (the last of them wins).
    fn bomber_bomb_falls(&mut self, i: usize) {
        let e = &mut self.level.enemies[i];
        e.vx += 1;
        self.scratch = e.zone;
        self.scratch2 = Rect::set(0, 18, 6, 21);
        let fall = crate::real::round_real((self.gravity as f64 * e.vx as f64) as f32);
        let vy = e.vy;
        grow(&mut e.zone, vy, fall, vy, fall);
        let (kind, dest) = (e.kind, e.zone);
        self.sprites.push(crate::game::Sprite {
            sheet: crate::game::Sheet::Enemy(kind),
            source: self.scratch2,
            dest,
            old: self.scratch,
            id: BOMB_SPRITE + i as u16,
        });
        let e = &mut self.level.enemies[i];
        if e.zone.top > 510 {
            e.vx = 0;
        }
        let before = self.scratch.top;
        let lands = |z: Rect, y: i16, x1: i16, x2: i16| before <= y && z.bottom >= y && z.left > x1 && z.right < x2;
        for k in 1..=10 {
            let p = self.level.platforms[k];
            let e = &mut self.level.enemies[i];
            if p.active && lands(e.zone, p.y, p.x1, p.x2) {
                e.vx = 200;
                e.p50 = e.zone.bottom;
                e.zone = Rect::set(e.zone.left - 18, p.y - 27, e.zone.right + 18, p.y);
            }
        }
        if self.level.enemies[i].vx == 200 {
            return;
        }
        for k in 1..=5 {
            let m = self.level.movers[k];
            let r = m.rect2;
            let e = &mut self.level.enemies[i];
            if m.active && lands(e.zone, r.top, r.left, r.right) {
                e.vx = 200;
                e.p50 = e.zone.bottom;
                e.zone = Rect::set(e.zone.left - 18, r.top - 27, e.zone.right + 18, r.top);
            }
        }
    }

    /// Kind 18, the inchworm (CODE 6 0x1038): it crawls along its wire
    /// (+12) 1-2 px a frame in 9-step cycles, to the left (10-18; the flag
    /// +1 set) or the right (60-68), and turns round (21-27, 71-77) 10 px
    /// before an end, at rand(15) = 5 (drawn at every 10 and 60), or once
    /// shot (500: +0x2a = 5, 50 points). Touching the robot's feet (17 px
    /// taller) while it hangs on a wire knocks it off into a jump. +10 not
    /// 1: its other colour (63 px further down in the sheet).
    pub(crate) fn inchworm(&mut self, i: usize) {
        let mut feet = self.robot.rect;
        self.feet_for_landing(&mut feet);
        feet.top -= 17;
        let body = self.level.enemies[i].rect;
        let hit = sect(feet, body);
        self.scratch3 = if hit { crate::game::intersection(feet, body) } else { Rect::default() };
        let state = self.robot.state;
        if hit && state != 55 && state != 1 && state != 50 && self.robot.energy > 0 && self.robot.sammy.b5 {
            self.inchworm_knocks_off();
        }
        let e = &mut self.level.enemies[i];
        if e.sub == 500 {
            e.sub = e.p6;
            e.zone.bottom = 5;
            self.robot.score += 50;
        }
        let e = self.level.enemies[i];
        let wire = self.level.wires.get(e.p12 as usize).copied().unwrap_or_default();
        match e.sub {
            1 => {
                let e = &mut self.level.enemies[i];
                e.zone.bottom = 1;
                e.source = if e.flag != 0 { Rect::set(0, 56, 21, 62) } else { Rect::set(0, 0, 21, 6) };
                e.rect = Rect::set(e.rect.left, wire.y - 5, e.rect.left + 21, wire.y + 1);
                e.old_rect = e.rect;
                e.sub = if e.flag != 0 { 10 } else { 60 };
            }
            10 => {
                // Pascal's `or`: the roll is drawn every time
                let near_end = e.rect.left - 10 < wire.from;
                let roll = self.rng.rand(15) == 5;
                if near_end || roll || e.zone.bottom == 5 {
                    self.enemy_anim(i, 21, [0, 49, 19, 55], [2, 0, 0, 0]);
                    self.level.enemies[i].zone.bottom = 1;
                    self.sound(453, 4);
                } else {
                    self.enemy_anim(i, 11, [22, 28, 42, 34], [0, 0, -1, 0]);
                }
            }
            11 => self.enemy_anim(i, 12, [22, 35, 40, 41], [0, 0, -2, 0]),
            12 => self.enemy_anim(i, 13, [22, 42, 38, 48], [0, 0, -2, 0]),
            13 => self.enemy_anim(i, 14, [22, 49, 36, 55], [0, 0, -2, 0]),
            14 => self.enemy_anim(i, 15, [22, 49, 36, 55], [0, 0, 0, 0]),
            15 => self.enemy_anim(i, 16, [22, 42, 38, 48], [-2, 0, 0, 0]),
            16 => self.enemy_anim(i, 17, [22, 35, 40, 41], [-2, 0, 0, 0]),
            17 => self.enemy_anim(i, 18, [22, 28, 42, 34], [-2, 0, 0, 0]),
            18 => self.enemy_anim(i, 10, [0, 56, 21, 62], [-1, 0, 0, 0]),
            21 => self.enemy_anim(i, 22, [0, 42, 19, 48], [0, 0, 0, 0]),
            22 => self.enemy_anim(i, 23, [0, 35, 19, 41], [0, 0, 0, 0]),
            23 => self.enemy_anim(i, 24, [0, 28, 19, 34], [0, 0, 0, 0]),
            24 => self.enemy_anim(i, 25, [0, 21, 19, 27], [0, 0, 0, 0]),
            25 => self.enemy_anim(i, 26, [0, 14, 19, 20], [0, 0, 0, 0]),
            26 => self.enemy_anim(i, 27, [0, 7, 19, 13], [0, 0, 0, 0]),
            27 => {
                self.enemy_anim(i, 60, [0, 0, 21, 6], [0, 0, 2, 0]);
                self.level.enemies[i].flag = 0;
            }
            60 => {
                let near_end = e.rect.right + 10 > wire.to;
                let roll = self.rng.rand(15) == 5;
                if near_end || roll || e.zone.bottom == 5 {
                    self.enemy_anim(i, 71, [0, 7, 19, 13], [0, 0, -2, 0]);
                    self.level.enemies[i].zone.bottom = 1;
                    self.sound(453, 4);
                } else {
                    self.enemy_anim(i, 61, [22, 0, 42, 6], [1, 0, 0, 0]);
                }
            }
            61 => self.enemy_anim(i, 62, [22, 7, 40, 13], [2, 0, 0, 0]),
            62 => self.enemy_anim(i, 63, [22, 14, 38, 20], [2, 0, 0, 0]),
            63 => self.enemy_anim(i, 64, [22, 21, 36, 27], [2, 0, 0, 0]),
            64 => self.enemy_anim(i, 65, [22, 21, 36, 27], [0, 0, 0, 0]),
            65 => self.enemy_anim(i, 66, [22, 14, 38, 20], [0, 0, 2, 0]),
            66 => self.enemy_anim(i, 67, [22, 7, 40, 13], [0, 0, 2, 0]),
            67 => self.enemy_anim(i, 68, [22, 0, 42, 6], [0, 0, 2, 0]),
            68 => self.enemy_anim(i, 60, [0, 0, 21, 6], [0, 0, 1, 0]),
            71 => self.enemy_anim(i, 72, [0, 14, 19, 20], [0, 0, 0, 0]),
            72 => self.enemy_anim(i, 73, [0, 21, 19, 27], [0, 0, 0, 0]),
            73 => self.enemy_anim(i, 74, [0, 28, 19, 34], [0, 0, 0, 0]),
            74 => self.enemy_anim(i, 75, [0, 35, 19, 41], [0, 0, 0, 0]),
            75 => self.enemy_anim(i, 76, [0, 42, 19, 48], [0, 0, 0, 0]),
            76 => self.enemy_anim(i, 77, [0, 49, 19, 55], [0, 0, 0, 0]),
            77 => {
                self.enemy_anim(i, 10, [0, 56, 21, 62], [-2, 0, 0, 0]);
                self.level.enemies[i].flag = 1;
            }
            _ => {}
        }
        let e = &mut self.level.enemies[i];
        if e.p10 != 1 {
            grow(&mut e.source, 0, 63, 0, 63);
        }
        e.p6 = e.sub;
    }

    /// CODE 6 0x10c8: the robot falls off its wire into a jump (state 7,
    /// sub-state 10, v 9), 44 px tall, 12 px wide at its back side.
    fn inchworm_knocks_off(&mut self) {
        let r = &mut self.robot;
        r.sammy.b5 = false;
        if r.sammy.w14 < 20 {
            r.sammy.w14 += 20;
        }
        self.wire_hooked = -5;
        r.state = 7;
        r.sub = 10;
        r.v = 9;
        r.rect.bottom = r.rect.top + 44;
        if r.facing_right {
            r.rect.right = r.rect.left + 12;
        } else {
            r.rect.left = r.rect.right - 12;
        }
    }

    /// Kind 19, the knight (CODE 6 0x62): walks its platform (+12) - 10-12
    /// and 15-17 to the left (the flag +1 set), 20-22 and 25-27 to the
    /// right, by which way it faces (+2 set: left) - turning at 10 px
    /// before an end (1 decides each step), and turns to face the robot
    /// (30-37 to the left, 40-47 to the right; sound 451). With 20 steps
    /// walked (+10), no lance out, the robot within 80 px in y and rand(8)
    /// = 5 (drawn every step) it throws its lance (70-75 facing left, 80-85
    /// right; sound 429) at the robot's top + 10 and left + 6 (+0x32,
    /// +0x30). The lance (+0x26; +0x2e its state) flies up and level
    /// (10-23 to the left, 30-43 to the right), then on level (23 / 43),
    /// down 1 px a frame (24 / 44) once the target is within a slope of 5,
    /// or with +6 above 0 falls in an arc (27 / 47); it empties the energy
    /// on the robot's feet. +6 counts down once a lance is over, held at
    /// 2 or less.
    pub(crate) fn knight(&mut self, i: usize) {
        if self.level.enemies[i].vx != 0 {
            self.knight_lance(i);
        }
        let e = self.level.enemies[i];
        match e.sub {
            1 => self.knight_decides(i),
            70 => {
                self.enemy_anim(i, 71, [185, 0, 230, 38], [-25, 0, 0, 0]);
                self.knight_aims(i, 10);
            }
            80 => {
                self.enemy_anim(i, 81, [0, 39, 45, 77], [0, 0, 25, 0]);
                self.knight_aims(i, 30);
            }
            71..=74 | 81..=84 => self.level.enemies[i].sub += 1,
            75 => self.enemy_anim(i, 1, [164, 0, 184, 38], [25, 0, 0, 0]),
            85 => self.enemy_anim(i, 1, [0, 0, 20, 38], [0, 0, -25, 0]),
            30 => self.enemy_anim(i, 31, [21, 0, 39, 38], [2, 0, 0, 0]),
            31 => self.enemy_anim(i, 32, [40, 0, 57, 38], [2, 0, 1, 0]),
            32 => self.enemy_anim(i, 33, [58, 0, 75, 38], [1, 0, 1, 0]),
            33 => self.enemy_anim(i, 34, [76, 0, 93, 38], [2, 0, 2, 0]),
            34 => self.enemy_anim(i, 35, [94, 0, 109, 38], [3, 0, 1, 0]),
            35 => self.enemy_anim(i, 36, [110, 0, 126, 38], [2, 0, 3, 0]),
            36 => self.enemy_anim(i, 37, [127, 0, 144, 38], [2, 0, 3, 0]),
            37 => self.enemy_anim(i, 1, [145, 0, 163, 38], [0, 0, 1, 0]),
            40 => self.enemy_anim(i, 41, [145, 0, 163, 38], [2, 0, 0, 0]),
            41 => self.enemy_anim(i, 42, [127, 0, 144, 38], [2, 0, 1, 0]),
            42 => self.enemy_anim(i, 43, [110, 0, 126, 38], [1, 0, 0, 0]),
            43 => self.enemy_anim(i, 44, [94, 0, 109, 38], [1, 0, 0, 0]),
            44 => self.enemy_anim(i, 45, [76, 0, 93, 38], [1, 0, 3, 0]),
            45 => self.enemy_anim(i, 46, [58, 0, 75, 38], [0, 0, 0, 0]),
            46 => self.enemy_anim(i, 47, [40, 0, 57, 38], [0, 0, 0, 0]),
            47 => self.enemy_anim(i, 1, [21, 0, 39, 38], [0, 0, 1, 0]),
            10 => self.enemy_anim(i, 11, [161, 39, 181, 77], [-1, 0, -1, 0]),
            11 => self.enemy_anim(i, 12, [137, 39, 160, 77], [-4, 0, -1, 0]),
            12 => self.enemy_anim(i, 1, [114, 39, 136, 77], [-1, 0, -2, 0]),
            15 => self.enemy_anim(i, 16, [91, 39, 113, 77], [-3, 0, -1, 0]),
            16 => self.enemy_anim(i, 17, [67, 39, 90, 77], [-2, 0, -1, 0]),
            17 => self.enemy_anim(i, 1, [46, 39, 66, 77], [-1, 0, -4, 0]),
            20 => self.enemy_anim(i, 21, [46, 39, 66, 77], [1, 0, 1, 0]),
            21 => self.enemy_anim(i, 22, [67, 39, 90, 77], [1, 0, 4, 0]),
            22 => self.enemy_anim(i, 1, [91, 39, 113, 77], [2, 0, 1, 0]),
            25 => self.enemy_anim(i, 26, [114, 39, 136, 77], [1, 0, 3, 0]),
            26 => self.enemy_anim(i, 27, [137, 39, 160, 77], [1, 0, 2, 0]),
            27 => self.enemy_anim(i, 1, [161, 39, 181, 77], [4, 0, 1, 0]),
            _ => {}
        }
    }

    /// CODE 6 0xa50 / 0xa92: the lance's state and its target.
    fn knight_aims(&mut self, i: usize, lance: i16) {
        let robot = self.robot.rect;
        let e = &mut self.level.enemies[i];
        e.vx = lance;
        e.p50 = robot.top + 10;
        e.vy = robot.left + 6;
    }

    /// CODE 6 0x7b2: a step done: the walking pictures' x fixed up, then
    /// the throw, the walk's next steps, the turn to the robot or at the
    /// platform's ends.
    fn knight_decides(&mut self, i: usize) {
        let e = &mut self.level.enemies[i];
        match e.source.left {
            91 => e.rect.left += 2,
            114 => e.rect.right -= 2,
            145 => e.rect.right += 2,
            21 => e.rect.left -= 2,
            _ => {}
        }
        e.p10 += 1;
        let e = self.level.enemies[i];
        let robot = self.robot.rect;
        // Pascal's `and`: the roll is drawn every time
        let ready = e.p10 >= 20 && e.vx == 0 && (robot.top - e.rect.top).wrapping_abs() < 80;
        let roll = self.rng.rand(8) == 5;
        let facing_left = e.visible;
        if ready && roll {
            if facing_left {
                self.enemy_anim(i, 70, [164, 0, 184, 38], [0, 0, 0, 0]);
            } else {
                self.enemy_anim(i, 80, [0, 0, 20, 38], [0, 0, 0, 0]);
            }
            self.sound(429, 4);
            return;
        }
        let walking_left = e.flag != 0;
        match (walking_left, facing_left) {
            (true, true) => self.enemy_anim(i, 10, [164, 0, 184, 38], [0, 0, 0, 0]),
            (true, false) => self.enemy_anim(i, 15, [0, 0, 20, 38], [0, 0, 0, 0]),
            (false, false) => self.enemy_anim(i, 20, [0, 0, 20, 38], [0, 0, 0, 0]),
            (false, true) => self.enemy_anim(i, 25, [164, 0, 184, 38], [0, 0, 0, 0]),
        }
        let e = self.level.enemies[i];
        let platform = self.level.platforms.get(e.p12 as usize).copied().unwrap_or_default();
        let e = &mut self.level.enemies[i];
        if !e.visible && robot.right < e.rect.left {
            e.sub = 30;
            e.visible = true;
            self.sound(451, 2);
        } else if robot.left > e.rect.right && e.visible {
            e.sub = 40;
            e.visible = false;
            self.sound(451, 2);
        } else if e.rect.left - 10 < platform.x1 && e.flag != 0 {
            e.flag = 0;
            e.sub = if e.visible { 25 } else { 20 };
        } else if e.flag == 0 && e.rect.right + 10 > platform.x2 {
            e.flag = 1;
            e.sub = if e.visible { 10 } else { 15 };
        }
    }

    /// CODE 6 0x0: a step of the lance: its picture (`scratch`), its rect
    /// moved, its next state; `scratch3` takes `scratch2` (CODE 6 0x44).
    fn knight_lance_step(&mut self, i: usize, next: i16, src: [i16; 4], d: [i16; 4]) {
        self.scratch = Rect::set(src[0], src[1], src[2], src[3]);
        let e = &mut self.level.enemies[i];
        grow(&mut e.zone, d[0], d[1], d[2], d[3]);
        self.scratch3 = self.scratch2;
        e.vx = next;
    }

    /// CODE 6 0x7c: the lance's frame (+0x2e 10-47), queued as a sprite of
    /// the knight's sheet, then its hit on the robot's feet.
    fn knight_lance(&mut self, i: usize) {
        let e = self.level.enemies[i];
        let old = e.zone;
        let lance = e.vx;
        // round(single(gravity · t)) for the arcs, t = +0x30 counting
        let arc = |g: &Game, t: i16| crate::real::round_real((g.gravity as f64 * t as f64) as f32);
        match lance {
            10 => {
                let r = e.rect;
                self.level.enemies[i].zone = Rect::set(r.left, r.top + 10, r.left + 16, r.top + 19);
                self.knight_lance_step(i, 11, [203, 43, 219, 52], [0, 0, 0, 0]);
            }
            11..=13 => self.knight_lance_step(i, lance + 1, [203, 43, 219, 52], [-5, -2, -5, -2]),
            14 => self.knight_lance_step(i, 15, [202, 53, 219, 61], [-6, -1, -5, -2]),
            15..=17 => self.knight_lance_step(i, lance + 1, [202, 53, 219, 61], [-5, -1, -5, -1]),
            18 => self.knight_lance_step(i, 19, [201, 62, 219, 67], [-6, 3, -5, 0]),
            19..=21 => self.knight_lance_step(i, lance + 1, [201, 62, 219, 67], [-5, 0, -5, 0]),
            22 => self.knight_lance_step(i, 23, [201, 39, 219, 42], [-5, 2, -5, 0]),
            23 => {
                self.knight_lance_step(i, 23, [201, 39, 219, 42], [-5, 0, -5, 0]);
                self.knight_lance_levels(i, 3, 27, 24);
                if self.level.enemies[i].zone.right < -10 {
                    self.knight_lance_gone(i);
                }
            }
            24 => {
                self.knight_lance_step(i, 24, [201, 39, 219, 42], [-5, 1, -5, 1]);
                // CODE 6 0x66e: with the knight hit (+6 above 0) the
                // lance going down to the left is put back 3 px a frame
                // and stays in this state (no arc); 44, its mirror, has
                // no such test (BUGS.md)
                if self.level.enemies[i].p6 > 0 {
                    grow(&mut self.level.enemies[i].zone, 3, 0, 3, 0);
                }
                if self.level.enemies[i].zone.right < -10 {
                    self.knight_lance_gone(i);
                }
            }
            27 => {
                self.level.enemies[i].vy += 1;
                let fall = arc(self, self.level.enemies[i].vy);
                self.knight_lance_step(i, 27, [201, 39, 219, 42], [-2, fall, -2, fall]);
                if self.level.enemies[i].zone.top > 500 {
                    self.knight_lance_gone(i);
                }
            }
            30 => {
                let r = e.rect;
                self.level.enemies[i].zone = Rect::set(r.right - 16, r.top + 10, r.right, r.top + 19);
                self.knight_lance_step(i, 31, [182, 43, 198, 52], [0, 0, 0, 0]);
            }
            31..=33 => self.knight_lance_step(i, lance + 1, [182, 43, 198, 52], [5, -2, 5, -2]),
            34 => self.knight_lance_step(i, 35, [182, 53, 199, 61], [5, -1, 6, -2]),
            35..=37 => self.knight_lance_step(i, lance + 1, [182, 53, 199, 61], [5, -1, 5, -1]),
            38 => self.knight_lance_step(i, 39, [182, 62, 200, 67], [5, 3, 6, 0]),
            39..=41 => self.knight_lance_step(i, lance + 1, [182, 62, 200, 67], [5, 0, 5, 0]),
            42 => self.knight_lance_step(i, 43, [182, 39, 200, 42], [5, 2, 5, 0]),
            43 => {
                self.knight_lance_step(i, 43, [182, 39, 200, 42], [5, 0, 5, 0]);
                self.knight_lance_levels(i, -3, 47, 44);
                if self.level.enemies[i].zone.left > 650 {
                    self.knight_lance_gone(i);
                }
            }
            44 => {
                self.knight_lance_step(i, 44, [182, 39, 200, 42], [5, 1, 5, 1]);
                if self.level.enemies[i].zone.left > 650 {
                    self.knight_lance_gone(i);
                }
            }
            47 => {
                self.level.enemies[i].vy += 1;
                let fall = arc(self, self.level.enemies[i].vy);
                self.knight_lance_step(i, 47, [182, 39, 200, 42], [2, fall, 2, fall]);
                if self.level.enemies[i].zone.top > 500 {
                    self.knight_lance_gone(i);
                }
            }
            _ => {}
        }
        let e = self.level.enemies[i];
        self.sprites.push(crate::game::Sprite {
            sheet: crate::game::Sheet::Enemy(e.kind),
            source: self.scratch,
            dest: e.zone,
            old,
            id: KNIGHT_LANCE_SPRITE + i as u16,
        });
        let mut feet = self.robot.rect;
        self.feet_for_landing(&mut feet);
        let hit = sect(feet, e.zone);
        self.scratch3 = if hit { crate::game::intersection(feet, e.zone) } else { Rect::default() };
        let state = self.robot.state;
        if hit && state != 55 && state != 1 && state != 50 && self.robot.energy > 0 {
            self.robot.energy = 0;
        }
        let e = &mut self.level.enemies[i];
        if e.vx == 0 {
            if e.p6 > 0 {
                e.p6 -= 1;
            }
            if e.p6 > 2 {
                e.p6 = 2;
            }
        }
    }

    /// CODE 6 0x290 / 0x5de: level flight: with +6 above 0 an arc (back
    /// `back` px, +0x30 = 5), else down 1 px a frame once the target is
    /// within a slope of 5 (|dx| / |dy| <= 5, dx from the lance's right).
    /// The original divides by dy as it is: 0 (the lance level with the
    /// target) stops it with a divide-by-zero error; the port takes it as
    /// a slope above 5 (on level) - BUGS.md.
    fn knight_lance_levels(&mut self, i: usize, back: i16, arc: i16, down: i16) {
        let e = &mut self.level.enemies[i];
        if e.p6 > 0 {
            grow(&mut e.zone, back, 0, back, 0);
            e.vy = 5;
            e.vx = arc;
        } else {
            let dx = (e.zone.right - e.vy).wrapping_abs() as i32;
            let dy = (e.zone.top - e.p50).wrapping_abs() as i32;
            if dy != 0 && dx / dy <= 5 {
                e.vx = down;
            }
        }
    }

    /// The lance gone (off the window): +0x2e and the steps (+10) start
    /// again.
    fn knight_lance_gone(&mut self, i: usize) {
        let e = &mut self.level.enemies[i];
        e.vx = 0;
        e.p10 = 0;
    }

    /// Kinds 16 and 25, the wizard (CODE 6 0x266c; levels 35, 70 and 100,
    /// where 25 is the second one). Waiting (1), at rand(15) = 5 (drawn
    /// every frame) he appears at a random place away from the robot,
    /// blinks (2-7) and at rand(3) = 1 (drawn every 5) after 8 blinks
    /// casts (20-24, sound 446), shrinks into a ball (30-34) and flies at
    /// where the robot was (35: +-(+10 - 2 · +6) px a frame in x and y,
    /// homing on one axis at a time, `zone` the target), which empties
    /// the energy; off the window he waits again. Shot (500) while
    /// blinking or casting: one of +6 hits gone (not while `sequence` is
    /// 5) - 500 points and a turn back (150-158, sound 448), or with none
    /// left 2500 points and he falls away (100-101, sound 430). Shot as a
    /// ball, with the robot not on a mover, it flies back (+12 = 5). In
    /// level 100 he drives the ending through `sequence`.
    pub(crate) fn wizard(&mut self, i: usize) {
        let mut feet = self.robot.rect;
        self.feet_for_landing(&mut feet);
        let r = self.level.enemies[i].rect;
        let body = Rect::set(r.left + 2, r.top + 2, r.right - 2, r.bottom);
        let hit = sect(feet, body);
        self.scratch3 = if hit { crate::game::intersection(feet, body) } else { Rect::default() };
        let state = self.robot.state;
        if hit && self.level.enemies[i].sub == 35 && state != 55 && state != 1 && state != 50 {
            self.robot.energy = 0;
        }
        if self.level.enemies[i].sub == 500 {
            self.wizard_hit(i);
        }
        let e = self.level.enemies[i];
        match e.sub {
            1 => self.wizard_appears(i),
            2 => self.enemy_anim(i, 3, [60, 0, 89, 47], [0, 0, 0, 0]),
            3 => self.enemy_anim(i, 4, [90, 0, 119, 47], [0, 0, 0, 0]),
            4 => self.enemy_anim(i, 5, [120, 0, 149, 47], [0, 0, 0, 0]),
            5 => {
                // Pascal's `and`: the roll is drawn every time
                let roll = self.rng.rand(3) == 1;
                let sequence = self.sequence;
                if roll && e.vx > 7 && (sequence < 10 || sequence == 15) {
                    self.enemy_anim(i, 20, [0, 0, 29, 47], [0, 0, 0, 0]);
                    if sequence != 15 {
                        self.sound(446, 4);
                    }
                } else {
                    self.enemy_anim(i, 6, [90, 0, 119, 47], [0, 0, 0, 0]);
                }
                let e = &mut self.level.enemies[i];
                e.flag = 1;
                e.vx += 1;
            }
            6 => self.enemy_anim(i, 7, [60, 0, 89, 47], [0, 0, 0, 0]),
            7 => self.enemy_anim(i, 2, [30, 0, 59, 47], [0, 0, 0, 0]),
            20 => self.enemy_anim(i, 21, [150, 0, 179, 47], [0, 0, 0, 0]),
            21 => self.enemy_anim(i, 22, [180, 0, 209, 47], [0, 0, 0, 0]),
            22 => self.enemy_anim(i, 23, [210, 0, 241, 47], [-1, 0, 1, 0]),
            23 => self.enemy_anim(i, 24, [242, 0, 277, 47], [-2, 0, 2, 0]),
            24 => {
                self.level.enemies[i].sub += 1;
                // the ending: his last spell (CODE 7 0x3780 brought the
                // robot to the middle)
                if self.sequence == 15 {
                    self.enemy_anim(i, 20, [242, 0, 277, 47], [0, 0, 0, 0]);
                    self.sequence = 20;
                    self.level.enemies[i].active = false;
                }
            }
            25..=29 => self.level.enemies[i].sub += 1,
            30 => self.enemy_anim(i, 31, [278, 0, 307, 38], [3, 4, -3, -5]),
            31 => self.enemy_anim(i, 32, [308, 0, 333, 29], [2, 4, -2, -5]),
            32 => self.enemy_anim(i, 33, [334, 0, 355, 21], [2, 4, -2, -4]),
            33 => self.enemy_anim(i, 34, [356, 0, 371, 15], [3, 3, -3, -3]),
            34 => {
                let robot = self.robot.rect;
                let e = &mut self.level.enemies[i];
                e.sub = 35;
                e.vx = 0;
                e.vy = 0;
                e.zone = robot;
                e.p12 = 0;
            }
            35 => self.wizard_flies(i),
            100 => {
                self.enemy_anim(i, 101, [372, 0, 399, 45], [0, 0, 0, 0]);
                let e = &mut self.level.enemies[i];
                e.rect.right = e.rect.left + 27;
                e.rect.bottom = e.rect.top + 45;
                e.p50 = 0;
            }
            101 => {
                let e = &mut self.level.enemies[i];
                e.p50 += 1;
                grow(&mut e.rect, 0, 6, 0, 6);
                if e.rect.top > 500 {
                    e.sub = 1;
                    e.active = false;
                }
            }
            150 => {
                self.enemy_anim(i, 151, [210, 0, 241, 47], [0, 0, 0, 0]);
                let e = &mut self.level.enemies[i];
                e.rect.right = e.rect.left + 31;
            }
            151 => self.enemy_anim(i, 152, [180, 0, 209, 47], [1, 0, -1, 0]),
            152 => self.enemy_anim(i, 153, [150, 0, 179, 47], [0, 0, 0, 0]),
            153 => self.enemy_anim(i, 154, [120, 0, 149, 47], [0, 0, 0, 0]),
            154 => self.enemy_anim(i, 155, [90, 0, 119, 47], [0, 0, 0, 0]),
            155 => self.enemy_anim(i, 156, [60, 0, 89, 47], [0, 0, 0, 0]),
            156 => self.enemy_anim(i, 157, [30, 0, 59, 47], [0, 0, 0, 0]),
            157 => self.enemy_anim(i, 158, [30, 0, 30, 0], [15, 25, -14, -22]),
            158 => self.level.enemies[i].sub = 1,
            _ => {}
        }
        let e = &mut self.level.enemies[i];
        e.p50 = e.sub;
    }

    /// CODE 6 0x26f8: shot (500); +0x32 holds last frame's sub-state. In
    /// the casting frames (2-29) a hit costs a life (+6; not in sequence 5):
    /// 500 points and sound 448 (150), the last 2500 and 430 (100). The ball
    /// (35) is sent back - speeds negated, the target's left set to 5 -
    /// unless the robot rides a mover or in sequence 5.
    fn wizard_hit(&mut self, i: usize) {
        let e = self.level.enemies[i];
        let on_mover = self.robot.mode_flags[2];
        if e.p50 > 1 && e.p50 < 30 {
            let e = &mut self.level.enemies[i];
            if self.sequence != 5 {
                e.p6 -= 1;
            }
            if e.p6 == 0 {
                e.sub = 100;
                self.sound(430, 4);
                self.robot.score += 2500;
            } else {
                self.robot.score += 500;
                e.sub = 150;
                self.sound(448, 4);
            }
        } else if e.p50 == 35 && !on_mover && self.sequence != 5 {
            let e = &mut self.level.enemies[i];
            e.sub = 35;
            e.vy = -e.vy;
            e.vx = -e.vx;
            // +0x28 (the target's left), not the ball's flag +0xc
            // (BUGS.md, "Sammy's wizard ball sent back")
            e.zone.left = 5;
        } else {
            self.level.enemies[i].sub = e.p50;
        }
    }

    /// CODE 6 0x2972: waiting; he appears 29 x 47 at a random place: at
    /// the robot's height to the right with the robot on a horizontal
    /// mover, else at y rand(346) (80 px lower if that is the robot's
    /// height) and x away from the robot (80 px further if on it). Sound
    /// 444 and `sequence` = 1; in level 100 the second wizard alone plays
    /// 452 and sets 5, the first alone (the robot not appearing) stands in
    /// the middle and sets 10.
    fn wizard_appears(&mut self, i: usize) {
        let roll = self.rng.rand(15) == 5;
        let level = self.level.number;
        let robot = self.robot.rect;
        let state = self.robot.state;
        if !(roll && (level != 100 || i == 2 || state != 1)) {
            return;
        }
        let platform = self.robot.platform;
        let horizontal_mover = self.level.movers.get(platform as usize).is_some_and(|m| m.horizontal);
        if self.robot.mode_flags[2] && horizontal_mover {
            self.level.enemies[i].rect = Rect::set(600, robot.top - 80, 629, robot.top - 33);
        } else {
            if i == 2 && !self.level.enemies[1].active && level == 100 {
                self.sequence = 5;
                self.sound(452, 8);
            } else {
                // `-0x16c` is cleared too; nothing reads it
                self.sequence = 1;
                self.sound(444, 4);
            }
            let top = self.rng.rand(346);
            let e = &mut self.level.enemies[i];
            e.rect.top = top;
            e.rect.bottom = top + 47;
            if robot.top - 5 < e.rect.top && robot.bottom + 7 > e.rect.bottom {
                grow(&mut e.rect, 0, 80, 0, 80);
            }
            let left = if robot.left < 150 {
                self.rng.rand(300) + 300
            } else if robot.right > 490 {
                self.rng.rand(300)
            } else if !self.robot.facing_right {
                self.rng.rand(640 - robot.right) + robot.right
            } else {
                self.rng.rand(robot.left)
            };
            let e = &mut self.level.enemies[i];
            e.rect.left = left;
            e.rect.right = left + 29;
            if robot.left - 5 < e.rect.left && robot.right + 7 > e.rect.right {
                grow(&mut e.rect, 80, 0, 80, 0);
            }
            if i == 1 && !self.level.enemies[2].active && level == 100 && state != 1 {
                self.level.enemies[i].rect = Rect::set(230, 248, 259, 295);
                self.sequence = 10;
            }
        }
        self.enemy_anim(i, 2, [30, 0, 59, 47], [0, 0, 0, 0]);
        let e = &mut self.level.enemies[i];
        e.flag = 0;
        e.vx = 1;
    }

    /// CODE 6 0x2e8c: the ball flies at the target (`zone`; it follows a
    /// horizontal mover the robot stands on in y): a speed is taken on
    /// an axis while it is 0 and the target lies beyond the ball on it;
    /// near the target on one axis the other speed stops (+12 = 5: no new
    /// speeds). Its picture by the direction (16 x 16 at row 48); off the
    /// window (top > 500, bottom < -20, left > 660, right < -20) it waits
    /// again.
    fn wizard_flies(&mut self, i: usize) {
        let platform = self.robot.platform;
        let mover = self.level.movers.get(platform as usize).copied().unwrap_or_default();
        let on_mover = self.robot.mode_flags[2] && mover.horizontal;
        let e = &mut self.level.enemies[i];
        if on_mover {
            let height = e.zone.bottom - e.zone.top;
            e.zone.bottom = mover.fixed;
            e.zone.top = e.zone.bottom - height;
        }
        let speed = e.p10 - 2 * e.p6;
        let (r, z) = (e.rect, e.zone);
        if r.left > z.right && e.vx == 0 && e.p12 != 5 {
            e.vx = -speed;
        }
        if r.right < z.left && e.vx == 0 && e.p12 != 5 {
            e.vx = speed;
        }
        if r.top > z.bottom && e.vy == 0 && e.p12 != 5 {
            e.vy = -speed;
        }
        if r.bottom < z.top && e.vy == 0 && e.p12 != 5 {
            e.vy = speed;
        }
        if z.bottom - 5 > r.bottom && z.bottom - 40 < r.top && e.vx != 0 {
            e.vy = 0;
            e.p12 = 5;
        }
        if z.right + 4 > r.right && z.left - 4 < r.left && e.vy != 0 {
            e.vx = 0;
            e.p12 = 5;
        }
        let column = match (e.vx.signum(), e.vy.signum()) {
            (-1, 0) => Some(0),
            (0, -1) => Some(16),
            (1, 0) => Some(32),
            (0, 1) => Some(48),
            (-1, 1) => Some(64),
            (-1, -1) => Some(80),
            (1, -1) => Some(96),
            (1, 1) => Some(112),
            _ => None,
        };
        if let Some(x) = column {
            e.source = Rect::set(x, 48, x + 15, 63);
        }
        let (vx, vy) = (e.vx, e.vy);
        grow(&mut e.rect, vx, vy, vx, vy);
        let r = e.rect;
        if r.top > 500 || r.bottom < -20 || r.left > 660 || r.right < -20 {
            e.sub = 1;
        }
    }
}

/// The sprite queue's ids of the laser's flash and bolt (see
/// [`crate::game::Sprite::id`]).
const LASER_FLASH_SPRITE: u16 = 60;
const LASER_BOLT_SPRITE: u16 = 70;
/// The sprite queue's ids of the bomber's bomb and the knight's lance.
const BOMB_SPRITE: u16 = 80;
const KNIGHT_LANCE_SPRITE: u16 = 90;
