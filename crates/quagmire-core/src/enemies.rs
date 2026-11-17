//! The enemies and hazards: the dispatcher over their kinds (seg3:0x40ba),
//! each kind's frame, their sprites' rects (seg3:0xc28) and the
//! projectile hitting them (seg3:0xede).
//!
//! Enemy table `-0xa5a` + 50 i (i 1..7): +0 active, +1 flag, +4 kind,
//! +6 / +10 / +12 parameters, +8 sub-state, +14 rect, +22 last frame's
//! rect, +30 source rect in the kind's sheet, +38 a second rect.

use crate::game::{Source, Stamp, Surface};
use crate::game::Game;
use crate::input::sect;
use crate::rect::Rect;

/// Kinds whose frame is ported.
pub const PORTED_KINDS: [i16; 14] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];

impl Game {
    /// seg3:0x40ba: each active enemy's frame by its kind.
    pub(crate) fn enemies(&mut self) {
        for i in 1..=7 {
            let e = self.level.enemies[i];
            if !e.active {
                continue;
            }
            match e.kind {
                1 => self.eyeball(i),
                2 => self.launcher(i),
                3 => self.dragon(i),
                4 => self.barrier(i),
                5 => self.witch(i),
                6 => self.crawler(i),
                7 => self.bat(i),
                8 => self.spikes(i),
                9 => self.mine(i),
                10 => self.piston(i),
                11 => self.bomb(i),
                12 => self.red_robot(i),
                13 => self.slicer(i),
                14 => self.guard(i),
                15 if self.is_sammy() => self.hopper(i),
                16 | 25 if self.is_sammy() => self.wizard(i),
                17 if self.is_sammy() => self.pelican(i),
                18 if self.is_sammy() => self.inchworm(i),
                19 if self.is_sammy() => self.knight(i),
                20 if self.is_sammy() => self.laser(i),
                21 if self.is_sammy() => self.falling_ice(i),
                22 if self.is_sammy() => self.dog(i),
                23 if self.is_sammy() => self.carrier(i),
                24 if self.is_sammy() => self.bomber(i),
                k if self.is_sammy() => self.unported(format!("Sammy's enemy kind {k}")),
                _ => {}
            }
        }
    }

    /// seg1:0x6ea8: an enemy's animation step: the source rect, the rect
    /// moved by (left, top, right, bottom) - never mirrored - and the next
    /// sub-state.
    pub(crate) fn enemy_anim(&mut self, i: usize, next: i16, src: [i16; 4], d: [i16; 4]) {
        let e = &mut self.level.enemies[i];
        e.source = Rect::set(src[0], src[1], src[2], src[3]);
        e.rect.left += d[0];
        e.rect.top += d[1];
        e.rect.right += d[2];
        e.rect.bottom += d[3];
        e.sub = next;
    }

    /// Sammy: an enemy killed stays gone when its level is entered again -
    /// where an enemy goes out, Sammy's routines clear its flag in the
    /// level's table (`-0x259b + 8 level + i`, read by the builder).
    pub(crate) fn gone_for_good(&mut self, i: usize) {
        if self.is_sammy() {
            let level = self.level.number;
            self.level.kept.set_enemy(level, i, false);
        }
    }

    /// The robot's rect 4 px narrower on both sides (`-0xe6e`).
    fn robot_body(&self) -> Rect {
        let r = self.robot.rect;
        Rect::set(r.left + 4, r.top, r.right - 4, r.bottom)
    }

    /// Hazards do not hurt the robot while it appears (1, 55) or goes into
    /// a dome (50).
    fn vulnerable(&self) -> bool {
        !matches!(self.robot.state, 1 | 55 | 50)
    }

    /// Kind 8, spikes (seg3:0x1530): down for a while (sub-state from +6
    /// up to +10), then up in 8 frames (300-307), held up (308-329), down
    /// in 8 (330-337); up, they empty the energy.
    fn spikes(&mut self, i: usize) {
        if self.level.enemies[i].sub == 500 {
            // set by a projectile hit - which seg3:0xede never does for spikes
            self.level.enemies[i].sub = 1;
        }
        let e = self.level.enemies[i];
        if e.sub >= 300 {
            let mut body = self.robot_body();
            self.feet_for_landing(&mut body);
            let r = e.rect;
            let spike = Rect::set(r.left + 4, r.top + 1, r.right - 4, r.bottom - 4);
            if sect(body, spike) && self.vulnerable() {
                self.robot.energy = 0;
            }
        }
        let e = &mut self.level.enemies[i];
        if e.sub == 1 {
            e.source = Rect::set(0, 104, 25, 107);
            e.rect = Rect::set(e.rect.left, e.rect.bottom - 3, e.rect.left + 25, e.rect.bottom);
            e.old_rect = e.rect;
            e.sub = e.p6;
        }
        if e.sub < 300 {
            e.sub += 1;
        }
        if e.sub == e.p10 {
            e.sub = 300;
        }
        if e.sub < 300 {
            return;
        }
        // the frames from the bottom of the sheet up: (top, bottom)
        const UP: [(i16, i16); 8] = [(98, 103), (90, 97), (80, 89), (68, 79), (54, 67), (38, 53), (20, 37), (0, 19)];
        let s = e.sub;
        match s {
            300..=307 => {
                let (t, b) = UP[(s - 300) as usize];
                self.enemy_anim(i, s + 1, [0, t, 25, b], [0, -2, 0, 0]);
            }
            330..=336 => {
                let (t, b) = UP[(336 - s) as usize];
                self.enemy_anim(i, s + 1, [0, t, 25, b], [0, 2, 0, 0]);
            }
            337 => {
                let p6 = self.level.enemies[i].p6;
                self.enemy_anim(i, p6, [0, 104, 25, 107], [0, 2, 0, 0]);
            }
            _ => self.level.enemies[i].sub += 1,
        }
    }

    /// Kind 9, a mine (seg3:0x1944): touched, it blows up (sound 400) for
    /// 12 frames; a small one (+6 = 1) halves the energy once, a large one
    /// empties it while the robot is in the blast.
    fn mine(&mut self, i: usize) {
        let e = &mut self.level.enemies[i];
        let small = e.p6 == 1;
        if e.sub < 500 {
            e.source = if small { Rect::set(79, 0, 91, 5) } else { Rect::set(79, 6, 97, 11) };
            e.old_rect = e.rect;
        }
        let mut body = self.robot_body();
        self.feet_for_landing(&mut body);
        let e = self.level.enemies[i];
        if sect(body, e.rect) && e.sub < 500 {
            self.level.enemies[i].sub = 500;
        }
        if self.level.enemies[i].sub == 500 {
            let e = &mut self.level.enemies[i];
            e.flag = 1;
            e.source = Rect::set(0, 0, 79, 47);
            let r = e.rect;
            e.rect = if small {
                Rect::set(r.left - 33, r.top - 21, r.right + 34, r.bottom + 21)
            } else {
                Rect::set(r.left - 30, r.top - 21, r.right + 31, r.bottom + 21)
            };
            e.sub = 501;
            self.sound(400, 30);
        }
        if self.level.enemies[i].sub <= 500 {
            return;
        }
        // the blast (without the arm's narrowing)
        let body = self.robot_body();
        let r = self.level.enemies[i].rect;
        let blast = Rect::set(r.left + 4, r.top + 1, r.right - 4, r.bottom - 4);
        if sect(body, blast) && self.vulnerable() {
            if !small {
                self.robot.energy = 0;
            } else if self.level.enemies[i].flag != 0 {
                self.robot.energy /= 2;
                self.level.enemies[i].flag = 0;
            }
        }
        let e = &mut self.level.enemies[i];
        if e.sub == 511 {
            e.source = Rect::default();
            e.rect = Rect::set(e.rect.left, e.rect.top, e.rect.left, e.rect.top);
        }
        if e.sub == 512 {
            e.active = false;
            self.gone_for_good(i);
        }
        self.level.enemies[i].sub += 1;
    }

    /// Kind 7, a bat (seg3:0x2eec): hangs (sub-state 2) until rand(130) =
    /// 50, drops (10-13), then flaps (20-25); at 20 it picks a new speed,
    /// each axis 1 px towards the robot (4 in 8), away (2 in 8) or not.
    /// +6 holds the sub-state before (500: hit, falling), +38 the speed
    /// (top: dy, left: dx). Touching the robot: energy - 1 a frame.
    fn bat(&mut self, i: usize) {
        if self.rng.rand(200) == 25 {
            self.sound(411, 1);
        }
        let e = &mut self.level.enemies[i];
        if e.sub == 500 {
            // hit (seg3:0xede): back to the sub-state before, falling
            self.robot.score += 1500;
            e.sub = e.p6;
            e.p6 = 500;
        }
        if e.sub == 1 {
            e.source = Rect::set(26, 5, 33, 14);
            e.zone = Rect::default();
            e.sub = 2;
        }
        if e.sub == 2 && self.rng.rand(130) == 50 {
            self.level.enemies[i].sub = 10;
        }
        let e = &mut self.level.enemies[i];
        if e.sub == 2 && e.p6 == 500 {
            // hit while hanging: it only flies off
            e.sub = 10;
            e.p6 = 0;
        }
        if self.level.enemies[i].p6 == 500 {
            match self.level.enemies[i].sub {
                25 => self.enemy_anim(i, 26, [16, 0, 29, 5], [1, 0, -1, 1]),
                26 => self.enemy_anim(i, 27, [16, 6, 25, 11], [2, 0, -2, 0]),
                27 => self.enemy_anim(i, 28, [16, 11, 25, 17], [0, 0, 0, 1]),
                _ => {}
            }
            let bottom = self.window_bottom();
            let e = &mut self.level.enemies[i];
            e.rect.top += 6;
            e.rect.bottom += 6;
            if bottom + 10 < e.rect.top {
                e.active = false;
                self.gone_for_good(i);
            }
        }
        match self.level.enemies[i].sub {
            10 => self.enemy_anim(i, 11, [16, 11, 25, 17], [-1, 4, 1, 1]),
            11 => self.enemy_anim(i, 12, [16, 6, 25, 11], [0, 2, 0, 1]),
            12 => self.enemy_anim(i, 13, [16, 0, 29, 5], [-2, 2, 2, 2]),
            13 => self.enemy_anim(i, 20, [0, 0, 15, 4], [-1, 3, 1, 2]),
            20 => self.enemy_anim(i, 21, [0, 5, 15, 9], [0; 4]),
            21 => self.enemy_anim(i, 22, [0, 10, 15, 14], [0; 4]),
            22 => self.enemy_anim(i, 23, [0, 15, 15, 19], [0; 4]),
            23 => self.enemy_anim(i, 24, [0, 10, 15, 14], [0; 4]),
            24 => self.enemy_anim(i, 25, [0, 5, 15, 9], [0; 4]),
            25 => self.enemy_anim(i, 20, [0, 0, 15, 4], [0; 4]),
            _ => {}
        }
        let e = &mut self.level.enemies[i];
        if e.p6 < 500 {
            e.p6 = e.sub;
        }
        if e.sub == 20 && e.p6 < 500 {
            // towards the robot: 1-4, away: 5-6, still: 7-8
            let toward = |r: i16| match r {
                1..=4 => 1,
                5 | 6 => -1,
                _ => 0,
            };
            let r = self.rng.rand(8);
            let e = &mut self.level.enemies[i];
            e.p10 = r;
            let y = self.robot.rect.top + 20;
            if y >= e.rect.top {
                e.rect.top += toward(r);
                e.rect.bottom += toward(r);
            }
            if y <= e.rect.top {
                e.rect.top -= toward(r);
                e.rect.bottom -= toward(r);
            }
            let r = self.rng.rand(8);
            let e = &mut self.level.enemies[i];
            e.p10 = r;
            let x = self.robot.rect.left + 5;
            if x >= e.rect.left + 7 {
                e.rect.left += toward(r);
                e.rect.right += toward(r);
            }
            if x <= e.rect.left + 7 {
                e.rect.left -= toward(r);
                e.rect.right -= toward(r);
            }
            e.zone.left = e.rect.left - e.old_rect.left;
            e.zone.top = e.rect.top - e.old_rect.top;
        }
        let e = &mut self.level.enemies[i];
        if e.p6 < 500 && e.sub != 20 {
            let (dx, dy) = (e.zone.left, e.zone.top);
            e.rect.left += dx;
            e.rect.top += dy;
            e.rect.right += dx;
            e.rect.bottom += dy;
        }
        let hit = sect(self.robot.rect, self.level.enemies[i].rect);
        let r = self.level.enemies[i].rect;
        self.scratch = if hit { crate::game::intersection(self.robot.rect, r) } else { Rect::default() };
        if hit && self.vulnerable() {
            self.robot.energy -= 1;
        }
    }

    /// Kind 4, an electric barrier (seg3:0x245e): two posts +6 apart
    /// (stamped into the picture for good at sub-state 1); a counter fires
    /// at 25 (1 in 2), 50 (1 in 2) or 75; the lights go on at 1000 (above,
    /// with the flag +1 - for +10 = 3 chosen 1 in 2 - or below), and at
    /// 1020 a beam between the posts empties the robot's energy and hits
    /// the bats it crosses; at 1022 the lights go off and the counter
    /// starts again at 2. The rect is the left post's 2 px strip, +38 the
    /// right post's.
    fn barrier(&mut self, i: usize) {
        let e = self.level.enemies[i];
        let lit = |e: &crate::level::Enemy| {
            let t = e.rect.top;
            if e.flag != 0 {
                (t + 2, t + 11)
            } else if e.p10 != 3 {
                (t + 33, t + 42)
            } else {
                (t + 35, t + 44)
            }
        };
        match e.sub {
            1 => {
                let e = &mut self.level.enemies[i];
                e.rect.bottom = e.rect.top + if e.p10 == 3 { 46 } else { 44 };
                if e.p10 == 2 {
                    e.rect.top += 2;
                    e.rect.bottom += 2;
                }
                // the posts are stamped (seg3:0x2980 ff.): the left one
                // where the rect is, the right one +6 further; a +10 other
                // than 1..3 would stamp stale rects (never in a level)
                let r = e.rect;
                let posts = match e.p10 {
                    1 => Some((Rect::set(47, 0, 58, 44), Rect::set(13, 0, 24, 44))),
                    2 => Some((Rect::set(36, 2, 47, 46), Rect::set(24, 2, 35, 46))),
                    3 => Some((Rect::set(58, 0, 69, 46), Rect::set(2, 0, 13, 46))),
                    _ => None,
                };
                let p6 = e.p6;
                if let Some((left, right)) = posts {
                    self.stamp_enemy(i, left, r);
                    self.stamp_enemy(i, right, Rect::set(r.left + p6, r.top, r.right + p6, r.bottom));
                }
                let e = &mut self.level.enemies[i];
                e.zone = Rect::set(r.left + e.p6 + 2, r.top, r.left + e.p6 + 4, r.bottom);
                e.rect = Rect::set(r.left + 7, r.top, r.left + 9, r.bottom);
                self.scratch = e.rect;
                e.sub = 2;
            }
            25 => {
                if self.rng.rand(2) == 1 {
                    self.level.enemies[i].sub += 1;
                } else {
                    self.level.enemies[i].sub = 1000;
                }
            }
            50 => {
                if self.rng.rand(2) == 1 {
                    self.level.enemies[i].sub = 1000;
                } else {
                    self.level.enemies[i].sub += 1;
                }
            }
            75 => self.level.enemies[i].sub = 1000,
            1000 => {
                if e.p10 == 3 {
                    self.level.enemies[i].flag = (self.rng.rand(2) == 1) as u8;
                }
                // the lights go on (seg3:0x2506): stamped where the rect
                // is for a moment moved to; the right post's rect follows
                let e = &mut self.level.enemies[i];
                let (t, b) = lit(e);
                e.zone.top = t;
                e.zone.bottom = b;
                e.sub = if e.flag == 1 { 1001 } else { 1007 };
                let (r, z) = (Rect::set(e.rect.left, t, e.rect.right, b), e.zone);
                self.stamp_enemy(i, Rect::set(0, 0, 2, 9), r);
                self.stamp_enemy(i, Rect::set(0, 10, 2, 19), z);
                self.scratch = Rect::set(0, 0, 2, 9);
            }
            1020 => {
                self.sound(406, 4);
                let e = self.level.enemies[i];
                let (l, t, p6) = (e.rect.left, e.rect.top, e.p6);
                // the beam: a yellow line, 3 px pen, into the window
                let y = if e.flag != 0 { t + 5 } else { t + 39 };
                self.stamps.push(Stamp::Line { to: Surface::Window, from: (l + 2, y), end: (l + p6 - 9, y), pen: (3, 3), color: 69 });
                let beam = if e.flag != 0 {
                    Rect::set(l + 2, t + 4, l + p6 - 9, t + 6)
                } else {
                    Rect::set(l + 2, t + 38, l + p6 - 9, t + 40)
                };
                self.scratch = beam;
                let mut body = self.robot_body();
                self.feet_for_landing(&mut body);
                if sect(body, beam) && self.vulnerable() {
                    self.robot.energy = 0;
                }
                // bats in the beam (their rect with last frame's) are hit
                for b in &mut self.level.enemies[1..=7] {
                    if !b.active || b.kind != 7 || b.p6 == 500 {
                        continue;
                    }
                    let r = b.rect;
                    let o = b.old_rect;
                    let both = Rect::new(r.top.min(o.top), r.left.min(o.left), r.bottom.max(o.bottom), r.right.max(o.right));
                    if sect(beam, both) {
                        b.sub = 500;
                    }
                }
                self.level.enemies[i].sub = 1021;
            }
            1022 => {
                // the beam erased in the window from the offscreen, the
                // lights off (seg3:0x27e2)
                let e = self.level.enemies[i];
                let l = e.rect.left;
                let beam = if e.flag != 0 {
                    Rect::set(l + 2, e.rect.top + 5, l + e.p6, e.rect.top + 8)
                } else {
                    Rect::set(l + 2, e.rect.top + 39, l + e.p6, e.rect.top + 42)
                };
                self.stamps.push(Stamp::Copy { from: Source::Offscreen, to: Surface::Window, src: beam, dst: beam });
                let (t, b) = lit(&e);
                self.stamp_enemy(i, Rect::set(0, 20, 2, 29), Rect::set(e.rect.left, t, e.rect.right, b));
                self.stamp_enemy(i, Rect::set(0, 30, 2, 39), e.zone);
                self.scratch = Rect::set(0, 20, 2, 29);
                self.level.enemies[i].sub = 2;
            }
            _ => self.level.enemies[i].sub += 1,
        }
    }

    /// Kind 10, a piston (seg1:0x6c14): idles in a 4-frame cycle, counting
    /// cycles in +12; after +10 of them it pushes down 3 px a frame (10)
    /// to platform +6's height - 4, holds (15-19), and goes back up as many
    /// steps (20; +38 left counts them). Touching it empties the energy.
    fn piston(&mut self, i: usize) {
        let mut body = self.robot_body();
        self.feet_for_landing(&mut body);
        if sect(body, self.level.enemies[i].rect) && self.vulnerable() {
            self.robot.energy = 0;
        }
        match self.level.enemies[i].sub {
            1 => {
                self.enemy_anim(i, 2, [0, 3, 17, 9], [0; 4]);
                let e = &mut self.level.enemies[i];
                if e.p12 == e.p10 {
                    e.p12 = 1;
                    e.sub = 10;
                    e.zone.left = 1;
                }
            }
            2 => self.enemy_anim(i, 3, [0, 9, 17, 15], [0; 4]),
            3 => self.enemy_anim(i, 4, [0, 15, 17, 21], [0; 4]),
            4 => {
                self.enemy_anim(i, 1, [0, 21, 17, 27], [0; 4]);
                self.level.enemies[i].p12 += 1;
            }
            10 => {
                // a piece of the rod stamped into the offscreen only
                // (seg1:0x6d48): the window shows it when the sprite pass
                // redraws there
                self.scratch = Rect::set(0, 0, 11, 3);
                let (r, k) = (self.level.enemies[i].rect, self.level.enemies[i].kind);
                let src = Rect::set(0, 0, 11, 3);
                let dst = Rect::set(r.left + 3, r.top, r.right - 3, r.top + 3);
                self.stamps.push(Stamp::Mask { from: Source::Enemy(k), mask: Source::EnemyMask(k), to: Surface::Offscreen, src, mask_rect: src, dst });
                let e = &mut self.level.enemies[i];
                e.rect.top += 3;
                e.rect.bottom += 3;
                if self.level.platforms[e.p6 as usize].y - 4 <= e.rect.bottom {
                    e.sub = 15;
                }
                e.zone.left += 1;
            }
            15..=19 => self.level.enemies[i].sub += 1,
            20 => {
                // the rod's lowest piece erased in the offscreen (seg1:0x6e00)
                let e = &mut self.level.enemies[i];
                self.scratch = Rect::set(e.rect.left + 3, e.rect.top - 3, e.rect.right - 3, e.rect.top);
                self.stamps.push(Stamp::Erase { to: Surface::Offscreen, rect: self.scratch });
                e.zone.left -= 1;
                e.rect.top -= 3;
                e.rect.bottom -= 3;
                if e.zone.left == 1 {
                    e.sub = 1;
                }
            }
            _ => {}
        }
    }

    /// Kind 11, a bomb launcher (seg1:0x6842) with a fuse of +6 pieces to
    /// the right and +10 to the left (+38: the launcher's rect). At rand(20)
    /// = 10 it throws a bomb (4) that steers towards the robot (at most
    /// 3 px a frame) and falls (round(single(gravity · +12)) - 5, seg1:0x4b9c); it hurts
    /// 4 a frame and is gone below 384. Shot (500): 900 points and a fuse
    /// piece burnt; with a side used up it throws no more.
    fn bomb(&mut self, i: usize) {
        let sammy = self.is_sammy();
        match self.level.enemies[i].sub {
            1 => {
                // the launcher and its fuse pieces are stamped (seg1:0x693c):
                // +6 pieces to the right, +10 to the left; the scratch rect
                // is left at the last piece
                let e = self.level.enemies[i];
                let z = e.zone;
                let mut last = Rect::set(0, 0, 24, 32);
                self.stamp_enemy(i, last, z);
                let fuse = Rect::set(24, 0, 31, 7);
                for k in 1..=e.p6 {
                    last = Rect::set(z.right + 7 * k, z.bottom - 7, z.right + 7 + 7 * k, z.bottom);
                    self.stamp_enemy(i, fuse, last);
                }
                for k in 1..=e.p10 {
                    last = Rect::set(z.left - 7 - 7 * k, z.bottom - 7, z.left - 7 * k, z.bottom);
                    self.stamp_enemy(i, fuse, last);
                }
                self.scratch = last;
                self.level.enemies[i].sub = 2;
            }
            2 => {
                let e = self.level.enemies[i];
                if self.rng.rand(20) == 10 && e.p10 >= 0 && e.p6 >= 0 {
                    self.level.enemies[i].sub = 4;
                }
            }
            4 => {
                self.sound(424, 16);
                self.sound(400, 2);
                let e = &mut self.level.enemies[i];
                e.source = Rect::set(24, 0, 31, 7);
                let z = e.zone;
                e.rect = Rect::set(z.left + 9, z.top - 10, z.left + 16, z.top - 3);
                e.sub = 5;
                e.old_rect = e.rect;
                e.p12 = 1;
            }
            5 => {
                if sect(self.robot_body(), self.level.enemies[i].rect) && self.vulnerable() {
                    self.robot.energy -= 4;
                }
                let e = self.level.enemies[i];
                let dx = (self.robot.rect.left + 3 - e.rect.left).clamp(-3, 3);
                let g = ((self.gravity as f64) * (e.p12 as f64)) as f32;
                let dy = crate::real::round_real(g) - 5;
                let e = &mut self.level.enemies[i];
                e.rect.left += dx;
                e.rect.top += dy;
                e.rect.right += dx;
                e.rect.bottom += dy;
                e.p12 += 1;
                // Sammy's (CODE 7 0x32ca) window: 490
                if e.rect.top > if sammy { 490 } else { 384 } {
                    e.sub = 2;
                }
            }
            500 => {
                self.sound(423, 2);
                self.robot.score += 900;
                // the bomb erased in the window (seg1:0x687e), a fuse
                // piece burnt: erased in both (seg1:0x6812) while a side
                // has pieces left
                let r = self.level.enemies[i].rect;
                self.stamps.push(Stamp::Copy { from: Source::Offscreen, to: Surface::Window, src: r, dst: r });
                let e = &mut self.level.enemies[i];
                let z = e.zone;
                let piece = if e.p6 > e.p10 {
                    let k = e.p6;
                    e.p6 -= 1;
                    Rect::set(z.right + 7 * k, z.bottom - 7, z.right + 7 + 7 * k, z.bottom)
                } else {
                    let k = e.p10;
                    e.p10 -= 1;
                    Rect::set(z.left - 7 - 7 * k, z.bottom - 7, z.left - 7 * k, z.bottom)
                };
                self.scratch = piece;
                e.sub = 2;
                if !sammy {
                    if e.p6 >= 0 || e.p10 >= 0 {
                        self.stamps.push(Stamp::Erase { to: Surface::Offscreen, rect: piece });
                        self.stamps.push(Stamp::Erase { to: Surface::Window, rect: piece });
                    }
                } else if z.left - 8 > piece.left || z.right + 8 < piece.right {
                    // Sammy (CODE 7 0x33a0): only a piece clear of the
                    // launcher (not the one at its side, k = 0), filled
                    // black 2 px inside (CODE 7 0x327a)
                    let inside = Rect::new(piece.top + 2, piece.left + 2, piece.bottom - 2, piece.right - 2);
                    self.stamps.push(Stamp::Fill { to: Surface::Offscreen, rect: inside });
                    self.stamps.push(Stamp::Fill { to: Surface::Window, rect: inside });
                }
            }
            _ => {}
        }
    }

    /// Kind 2, a rocket launcher (seg3:0x1f42): counts to 100, fires (the
    /// flag +1 chooses the way: set, to the left) and the record becomes
    /// the rocket (+38 keeps the launcher's rect) until it leaves the
    /// window (back to 1).
    fn launcher(&mut self, i: usize) {
        if self.level.enemies[i].sub < 100 {
            self.level.enemies[i].sub += 1;
        }
        let left = self.level.enemies[i].flag != 0;
        match self.level.enemies[i].sub {
            100 => {
                let e = &mut self.level.enemies[i];
                e.zone = e.rect;
                e.old_rect = e.rect;
                let src = if left { [51, 0, 77, 28] } else { [51, 29, 77, 57] };
                self.enemy_anim(i, 1010, src, [0; 4]);
                self.sound(400, 8);
            }
            1010 => self.level.enemies[i].sub = 101,
            101 => {
                let src = if left { [78, 0, 103, 28] } else { [78, 29, 103, 57] };
                self.enemy_anim(i, 102, src, [1, 0, 0, 0]);
            }
            102 => {
                // the rocket: a 8 x 8 picture out of the launcher's mouth
                let d = if left { [-10, 5, -27, -15] } else { [27, 5, 10, -15] };
                self.enemy_anim(i, 103, [104, 0, 112, 8], d);
            }
            103 => {
                let e = &mut self.level.enemies[i];
                e.p10 = if left { -2 } else { 2 };
                e.p12 = -2;
                e.p6 = 0;
                self.rocket(i);
                self.level.enemies[i].sub = 104;
            }
            104 => self.rocket(i),
            _ => {}
        }
    }

    /// seg3:0x1b7a: the rocket's frame: it moves by (+10, round(single(
    /// gravity · +6)) + +12) - +6 counting the frames since it last
    /// bounced - empties the robot's energy, bounces on platforms and
    /// movers it comes down on and turns at walls; out of the window it
    /// is the launcher again.
    fn rocket(&mut self, i: usize) {
        let e = self.level.enemies[i];
        let g = ((self.gravity as f64) * (e.p6 as f64)) as f32;
        let dy = crate::real::round_real(g) + e.p12;
        let dx = e.p10;
        {
            let r = &mut self.level.enemies[i].rect;
            r.left += dx;
            r.top += dy;
            r.right += dx;
            r.bottom += dy;
        }
        if sect(self.robot_body(), self.level.enemies[i].rect) && self.vulnerable() {
            self.robot.energy = 0;
        }
        self.level.enemies[i].p6 += 1;
        for k in 1..=10 {
            let p = self.level.platforms[k];
            if !p.active {
                continue;
            }
            let top = Rect::set(p.x1, p.y, p.x2, p.y + 3);
            self.scratch = top;
            let e = &mut self.level.enemies[i];
            let (r, o) = (e.rect, e.old_rect);
            if sect(r, top) && r.bottom > o.bottom && (p.y + 3 > r.bottom || r.bottom - o.bottom - 1 > 0) {
                e.p12 = -(r.bottom - o.bottom - 1);
                e.rect = Rect::set(r.left, p.y - 8, r.right, p.y);
                if e.p12.abs() - 1 < 0 {
                    e.p12 = -1;
                }
                e.p6 = 0;
            }
        }
        for k in 1..=5 {
            let m = self.level.movers[k];
            if !m.active {
                continue;
            }
            let e = &mut self.level.enemies[i];
            let (r, o) = (e.rect, e.old_rect);
            if sect(r, m.rect2) && r.bottom > o.bottom {
                let fall = m.rect2.bottom - m.rect.bottom;
                e.p12 = if !m.horizontal && m.speed <= 0 {
                    -(fall - m.speed)
                } else if !m.horizontal && m.speed > 0 {
                    -(fall + m.speed)
                } else {
                    -(fall - 1)
                };
                e.rect = Rect::set(r.left, m.rect2.top - 8, r.right, m.rect2.top);
                if e.p12.abs() - 2 < 0 {
                    e.p12 = -2;
                }
                e.p6 = 0;
            }
        }
        for k in 1..=10 {
            let w = self.level.walls[k];
            if !w.active {
                continue;
            }
            let wall = Rect::set(w.x, w.y1, w.x + 8, w.y2);
            self.scratch = wall;
            if sect(self.level.enemies[i].rect, wall) {
                self.level.enemies[i].p10 = -self.level.enemies[i].p10;
            }
        }
        // the window's bottom and right side: Sammy's (CODE 3 0x2ab6) 500, 650
        let (bottom, right) = if self.is_sammy() { (500, 650) } else { (396, 526) };
        let e = &mut self.level.enemies[i];
        if e.rect.top > bottom || e.rect.right < -12 || e.rect.left > right {
            e.sub = 1;
            e.rect = e.zone;
        }
    }

    /// Kind 12, a red robot (seg1:0x622c): walks to and fro on platform
    /// +10 (1-5 left, 6-9 right, 2 px a frame, 8 px from its ends); with
    /// the robot ahead within the angle it faces (|dy| < dx) it may fire
    /// (rand(10) = 5): its picture is stamped where it stands, the record
    /// becomes the shot (21 left, 31 right; +38 keeps the robot's rect)
    /// flying 5 px a frame with a slope +12 towards the robot's top + 14,
    /// at most 5. The shot empties the robot's energy. Hit by a projectile:
    /// 275 points, stunned for 81 frames (501-581), then on where it was
    /// (+6 holds last frame's sub-state).
    fn red_robot(&mut self, i: usize) {
        const STUNNED: [i16; 4] = [76, 12, 94, 44];
        // where the shot to the right is gone: Sammy's (CODE 7 0x318c) 640
        let right = if self.is_sammy() { 640 } else { 512 };
        let sub = self.level.enemies[i].sub;
        if sub == 31 || sub == 21 {
            let r = self.robot.rect;
            let body = Rect::set(r.left + 4, r.top + 4, r.right - 4, r.bottom);
            if sect(body, self.level.enemies[i].rect) && self.vulnerable() {
                self.robot.energy = 0;
            }
        }
        if self.level.enemies[i].sub == 581 {
            self.level.enemies[i].sub = self.level.enemies[i].p12;
        }
        // the shot's slope: (robot top + 14 - its top) div (dx div 5), at
        // most 5 either way. The original divides by zero (a system error)
        // with the robot less than 5 px ahead; the port takes the limit.
        let slope = |e: &crate::level::Enemy, robot_top: i16, dx: i16| -> i16 {
            let dy = robot_top + 14 - e.rect.top;
            let q = if dx / 5 == 0 { dy.signum() * 6 } else { dy / (dx / 5) };
            if q.abs() - 5 > 0 { if q > 0 { 5 } else { -5 } } else { q }
        };
        match self.level.enemies[i].sub {
            500 => {
                self.sound(419, 13);
                self.enemy_anim(i, 501, STUNNED, [0; 4]);
                let e = &mut self.level.enemies[i];
                e.p12 = e.p6;
                self.robot.score += 275;
            }
            1 => self.enemy_anim(i, 2, [57, 0, 75, 32], [-2, 0, -2, 0]),
            2 => self.enemy_anim(i, 3, [38, 0, 56, 32], [-2, 0, -2, 0]),
            3 => self.enemy_anim(i, 4, [19, 0, 37, 32], [-2, 0, -2, 0]),
            4 => self.enemy_anim(i, 5, [0, 0, 18, 32], [-2, 0, -2, 0]),
            5 => {
                let e = self.level.enemies[i];
                let p = self.level.platforms[e.p10 as usize];
                if e.rect.left - p.x1 - 8 > 0 {
                    self.enemy_anim(i, 2, [57, 0, 75, 32], [-2, 0, -2, 0]);
                    let e = self.level.enemies[i];
                    let r = self.robot.rect;
                    if (e.rect.top - r.top).abs() < e.rect.left - r.left && self.robot.state != 1 && self.rng.rand(10) == 5 {
                        self.level.enemies[i].sub = 20;
                    }
                } else {
                    self.enemy_anim(i, 6, [57, 33, 75, 65], [0; 4]);
                }
            }
            6 => self.enemy_anim(i, 7, [0, 33, 18, 65], [2, 0, 2, 0]),
            7 => self.enemy_anim(i, 8, [19, 33, 37, 65], [2, 0, 2, 0]),
            8 => self.enemy_anim(i, 9, [38, 33, 56, 65], [2, 0, 2, 0]),
            9 => {
                let e = self.level.enemies[i];
                let p = self.level.platforms[e.p10 as usize];
                if p.x2 - e.rect.right - 8 > 0 {
                    self.enemy_anim(i, 6, [57, 33, 75, 65], [2, 0, 2, 0]);
                    let e = self.level.enemies[i];
                    let r = self.robot.rect;
                    if (e.rect.top - r.top).abs() < r.left - e.rect.left && self.robot.state != 1 && self.rng.rand(10) == 5 {
                        self.level.enemies[i].sub = 30;
                    }
                } else {
                    self.enemy_anim(i, 2, [57, 0, 75, 32], [0; 4]);
                }
            }
            20 | 30 => {
                let left = self.level.enemies[i].sub == 20;
                self.sound(421, 14);
                let e = self.level.enemies[i];
                if self.is_sammy() {
                    // Sammy (CODE 7 0x2f06): the offscreen under it saved
                    // first (into its own 18 x 32 port, made at the first
                    // shot), to be put back instead of erased
                    let saved = Rect::new(0, 0, 32, 18);
                    self.stamps.push(Stamp::Copy { from: Source::Offscreen, to: Surface::Saved(i as u8), src: e.rect, dst: saved });
                }
                // its picture stamped where it stands (seg1:0x6582)
                self.stamp_enemy(i, e.source, e.rect);
                let e = &mut self.level.enemies[i];
                e.zone = e.rect;
                if left {
                    self.enemy_anim(i, 21, [76, 0, 92, 5], [-16, 10, -18, -18]);
                } else {
                    self.enemy_anim(i, 31, [76, 6, 92, 11], [18, 10, 16, -18]);
                }
                let e = self.level.enemies[i];
                let (rt, rl) = (self.robot.rect.top, self.robot.rect.left);
                let dx = if left { e.rect.left - rl } else { rl - e.rect.left };
                self.level.enemies[i].p12 = slope(&e, rt, dx);
            }
            21 => {
                let v = self.level.enemies[i].p12;
                self.enemy_anim(i, 21, [76, 0, 92, 5], [-5, v, -5, v]);
                let e = &mut self.level.enemies[i];
                if e.rect.right < 0 {
                    // back where it fired; that place erased in the offscreen
                    // (seg1:0x6646)
                    e.rect = e.zone;
                    e.source = Rect::set(57, 0, 75, 32);
                    e.sub = 2;
                    let rect = e.rect;
                    self.red_robot_back(i, rect);
                }
            }
            31 => {
                let v = self.level.enemies[i].p12;
                self.enemy_anim(i, 31, [76, 6, 92, 11], [5, v, 5, v]);
                let e = &mut self.level.enemies[i];
                if e.rect.left > right {
                    // seg1:0x6744
                    e.rect = e.zone;
                    e.source = Rect::set(57, 0, 75, 32);
                    e.sub = 6;
                    let rect = e.rect;
                    self.red_robot_back(i, rect);
                }
            }
            s => self.enemy_anim(i, s + 1, STUNNED, [0; 4]),
        }
        let e = &mut self.level.enemies[i];
        e.p6 = e.sub;
    }

    /// The red robot's shot is gone: where the robot stood, the offscreen
    /// erased (seg1:0x6646) - Sammy puts its saved background back (CODE 7
    /// 0x303c).
    fn red_robot_back(&mut self, i: usize, rect: Rect) {
        if self.is_sammy() {
            let saved = Rect::new(0, 0, 32, 18);
            self.stamps.push(Stamp::Copy { from: Source::Saved(i as u8), to: Surface::Offscreen, src: saved, dst: rect });
        } else {
            self.stamps.push(Stamp::Erase { to: Surface::Offscreen, rect });
        }
    }

    /// Kind 3, a red dragon (seg3:0x2118): walks 1 px a frame the way the
    /// flag +1 says (set: right) in 9-frame steps (1-9), +12 counting
    /// them; after +10 steps it pauses (-16 .. 0) and turns. Touching it:
    /// energy - 2 a frame. Hit (+6 = 500): 100 points, frozen and harmless
    /// for 70 frames. Facing left its pictures are 32 px further right.
    fn dragon(&mut self, i: usize) {
        let e = &mut self.level.enemies[i];
        if e.p6 >= 500 {
            if e.p6 == 500 {
                self.robot.score += 100;
            }
            e.p6 += 1;
            if e.p6 > 570 {
                e.p6 = 1;
            }
            return;
        }
        if sect(self.robot_body(), self.level.enemies[i].rect) && self.vulnerable() {
            self.robot.energy -= 2;
        }
        let d = if self.level.enemies[i].flag != 0 { 1 } else { -1 };
        const WALK: [(i16, i16); 9] = [(27, 54), (54, 81), (81, 108), (108, 135), (135, 162), (108, 135), (81, 108), (54, 81), (27, 54)];
        let s = self.level.enemies[i].sub;
        match s {
            -16 | -8 => self.enemy_anim(i, s + 1, [0, 0, 31, 27], [0; 4]),
            -14 | -6 => self.enemy_anim(i, s + 1, [0, 27, 31, 54], [0; 4]),
            0 => {
                self.enemy_anim(i, 1, [0, 0, 31, 27], [0; 4]);
                let e = &mut self.level.enemies[i];
                e.flag = if e.flag != 0 { 0 } else { 1 };
            }
            1..=9 => {
                let (t, b) = WALK[(s - 1) as usize];
                self.enemy_anim(i, s + 1, [0, t, 31, b], [d, 0, d, 0]);
                if s == 9 {
                    let e = &mut self.level.enemies[i];
                    e.p12 += 1;
                    if e.p12 != e.p10 {
                        e.sub = 2;
                    } else {
                        e.sub = -16;
                        e.p12 = 1;
                    }
                }
            }
            _ => {
                let e = &mut self.level.enemies[i];
                e.sub += 1;
                e.source.left = 0;
                e.source.right = 31;
            }
        }
        let e = &mut self.level.enemies[i];
        if e.flag != 1 {
            e.source.left += 32;
            e.source.right += 32;
        }
    }

    /// seg3:0x2af0: does the witch turn from a projectile? With one in
    /// flight for more than 8 frames, coming at her from the way she flies
    /// (or standing still in x on that side); then, past sub-state 5 and
    /// with both sound channels idle, sound 403. The original leaves its
    /// result unset (a register's old value) in the other cases with a
    /// projectile in flight; the port takes false there (BUGS.md).
    fn witch_dodges(&mut self, i: usize) -> bool {
        if self.is_sammy() {
            return self.witch_dodges_sammy(i);
        }
        let mut dodge = false;
        if self.robot.throwing && self.robot.p_time > 8 {
            let e = self.level.enemies[i];
            let (p, w) = (self.robot.p_rect.left, e.rect.left);
            let vx = self.robot.p_vx;
            let left = e.flag != 0;
            if (vx > 0 && p < w && left) || (vx < 0 && p > w && !left) {
                dodge = true;
            } else if vx == 0 && ((p < w && left) || (p > w && !left)) {
                dodge = true;
            }
        }
        if self.level.enemies[i].sub > 5 && dodge && self.sound_channels == [-1, -1] {
            self.sound(403, 8);
        }
        dodge
    }

    /// Sammy's (CODE 3 0x3a2e): the same test over the five projectiles
    /// (`-0x1744 + 34 i`; in flight +0, frames +0x1c, rect +0x12, dx
    /// +0x1e). Its result d7 starts as the caller left it - the witch's
    /// number (CODE 3 0x3b48 keeps i there) - and only the value 1 makes
    /// her turn: d7 = 1 skips the remaining projectiles, one not in flight
    /// sets 0, one up to 8 frames old leaves d7 as it is, a dodge sets 1.
    /// Sound 403 takes d7's lowest bit. Kept by default (BUGS.md): with
    /// every projectile in flight and none to dodge, a witch at an odd
    /// number plays 403 without turning; no level of the original has a
    /// witch at 1, which would turn every frame. `fix_witch_dodge` starts
    /// d7 at 0 (no dodge) for fan levels.
    fn witch_dodges_sammy(&mut self, i: usize) -> bool {
        let mut d7 = if self.fix_witch_dodge { 0 } else { i as u8 };
        for k in 1..=5 {
            if d7 == 1 {
                continue;
            }
            let shot = self.robot.sammy.shots[k];
            if !shot.active {
                d7 = 0;
                continue;
            }
            if shot.time <= 8 {
                continue;
            }
            let witch = self.level.enemies[i];
            self.scratch = shot.rect;
            self.scratch2 = witch.rect;
            let (p, w) = (shot.rect.left, witch.rect.left);
            let left = witch.flag != 0;
            let coming = (shot.dx > 0 && p < w && left) || (shot.dx < 0 && p > w && !left);
            let standing_on_her_side = shot.dx == 0 && ((p < w && left) || (p > w && !left));
            if coming || standing_on_her_side {
                d7 = 1;
            }
        }
        if self.level.enemies[i].sub > 5 && d7 & 1 != 0 && self.sound_channels == [-1, -1] {
            self.sound(403, 8);
        }
        d7 == 1
    }

    /// Kind 5, a witch (seg3:0x2bea): flies across the window +10 px a
    /// frame (the flag +1: to the left), waits 30 frames off the edge and
    /// comes back; she turns from projectiles coming at her. Touching her
    /// empties the energy. Shot: +6 hits to go (500 points each); the last
    /// gives 2000 and she drops away (500 on, gone off the window).
    fn witch(&mut self, i: usize) {
        if self.level.enemies[i].sub == 450 {
            self.level.enemies[i].sub = 50;
        }
        if sect(self.robot_body(), self.level.enemies[i].rect) && self.vulnerable() {
            self.robot.energy = 0;
        }
        if self.level.enemies[i].sub == 500 {
            self.level.enemies[i].p6 -= 1;
            if self.level.enemies[i].p6 > 0 {
                self.sound(405, 2);
                self.level.enemies[i].sub = 5;
                self.robot.score += 500;
            } else {
                self.robot.score += 2000;
                self.sound(407, 5);
                let e = &mut self.level.enemies[i];
                e.source = Rect::set(0, 80, 36, 108);
                let r = e.rect;
                e.rect = Rect::set(r.left - 2, r.top + 4, r.right + 1, r.bottom - 5);
            }
        }
        let e = &mut self.level.enemies[i];
        if e.sub == 510 {
            e.source = if e.flag != 0 { Rect::set(33, 74, 66, 80) } else { Rect::set(0, 74, 33, 80) };
            e.rect.top += 21;
            e.rect.bottom = e.rect.top + 6;
        }
        if e.sub < 500 {
            e.source = if e.sub % 2 == 0 { Rect::set(0, 0, 33, 37) } else { Rect::set(33, 0, 66, 37) };
            if e.flag != 1 {
                e.source.top += 37;
                e.source.bottom += 37;
            }
        }
        if self.witch_dodges(i) {
            let e = &mut self.level.enemies[i];
            if e.sub < 500 {
                e.flag = if e.flag != 0 { 0 } else { 1 };
            }
        } else {
            let e = &mut self.level.enemies[i];
            if e.sub > 0 {
                let d = if e.flag != 0 { -e.p10 } else { e.p10 };
                e.rect.left += d;
                e.rect.right += d;
            }
        }
        // the window's right side: Sammy's (CODE 3 0x3b48) 650
        let right = if self.is_sammy() { 650 } else { 525 };
        let e = self.level.enemies[i];
        let leaves = (e.rect.right < -15 && e.flag != 0) || (e.flag == 0 && e.rect.left > right);
        if leaves {
            if e.sub > 500 {
                self.level.enemies[i].active = false;
                self.gone_for_good(i);
            }
            let e = &mut self.level.enemies[i];
            e.flag = if e.flag != 0 { 0 } else { 1 };
            e.sub = -30;
        }
        self.level.enemies[i].sub += 1;
    }

    /// Kind 6, a crawler from a hole (seg3:0x3484): the hole (+38, its
    /// picture by +10) is stamped at start; now and then (rand(50) = 5) the
    /// crawler comes out and crawls 2 px a frame within +6 px (+10 counts
    /// where it is), turning at the ends or at random, and over the hole it
    /// may go back in (rand(6) = 5). Touching it: energy - 4 a frame. Shot:
    /// 50 points a frame while it shrinks away.
    fn crawler(&mut self, i: usize) {
        let mut body = self.robot_body();
        self.feet_for_landing(&mut body);
        if sect(body, self.level.enemies[i].rect) && self.vulnerable() {
            self.robot.energy -= 4;
        }
        let e = &mut self.level.enemies[i];
        if e.sub == 500 {
            self.robot.score += 50;
            e.source.bottom -= 1;
            e.rect.top += 1;
            if e.rect.top > e.rect.bottom {
                e.sub = 10;
            }
        }
        if e.sub == 1 {
            // Fixed outright (BUGS.md, "The crawler's holes 1 and others"):
            // the original cuts hole 1 at (0, 10, 8, 14), the crawler's
            // first frame, and for any other number takes the scratch rect
            // as the last routine left it. No level of the original uses
            // anything but 2; fan levels may. Hole 1 is the sheet's unused
            // hole at (0, 0, 16, 9), other numbers take hole 2.
            let h = match e.p10 {
                1 => Rect::set(0, 0, 16, 9),
                3 => Rect::set(31, 3, 37, 9),
                _ => Rect::set(17, 0, 30, 9),
            };
            self.scratch = h;
            // the hole stamped at the rect's top left, its size (seg3:0x2e7a)
            let r = e.rect;
            e.zone = Rect::new(r.top, r.left, r.top + h.bottom - h.top, r.left + h.right - h.left);
            e.rect = Rect::default();
            e.old_rect = e.rect;
            e.sub = 10;
            let z = e.zone;
            self.stamp_enemy(i, h, z);
        }
        if self.level.enemies[i].sub == 10 && self.rng.rand(50) == 5 {
            let right = self.rng.rand(2) == 1;
            let e = &mut self.level.enemies[i];
            e.flag = right as u8;
            let z = e.zone;
            e.rect = Rect::set(z.left + 2, z.bottom - 4, z.left + 10, z.bottom);
            e.old_rect = e.rect;
            e.sub = 20;
            e.p10 = e.p6 / 2;
            e.p12 = 1;
        }
        let fix = self.fix_crawler;
        let e = &mut self.level.enemies[i];
        if !matches!(e.sub, 20..=22) {
            return;
        }
        let was = e.sub;
        let right = e.flag == 1;
        let row = if right { (15, 19) } else { (10, 14) };
        let col = match e.sub {
            20 => (0, 8),
            21 => (9, 17),
            _ => (18, 26),
        };
        e.source = Rect::set(col.0, row.0, col.1, row.1);
        let d = if e.flag != 0 { 2 } else { -2 };
        e.rect.left += d;
        e.rect.right += d;
        e.p10 += e.rect.left - e.old_rect.left;
        if e.sub == 20 {
            e.p12 = 1;
            e.sub = 21;
        } else if e.sub == 22 {
            e.p12 = 2;
            e.sub = 21;
        }
        // the original goes on from 21 at once, so 21 never reaches the
        // picture above (BUGS.md); fixed, only a 21 the frame began with
        if e.sub == 21 && (!fix || was == 21) {
            e.sub = if e.p12 == 1 { 22 } else { 20 };
        }
        // turning: at the end of its range or at random (both draws made)
        let far = e.p10 > e.p6 && e.flag != 0;
        if far | (self.rng.rand(50) == 25) {
            let e = &mut self.level.enemies[i];
            e.flag = (e.flag == 0) as u8;
        }
        let e = self.level.enemies[i];
        let back = e.p10 < 0 && e.flag == 0;
        if back | (self.rng.rand(50) == 25) {
            let e = &mut self.level.enemies[i];
            e.flag = (e.flag == 0) as u8;
        }
        let e = self.level.enemies[i];
        let mid = Rect::set(e.rect.left + 3, e.rect.top, e.rect.left + 5, e.rect.bottom);
        let z = e.zone;
        let c = (z.right - z.left) / 2 + z.left;
        let hole = Rect::set(c - 1, z.top, c + 1, z.bottom);
        let over = sect(mid, hole);
        self.scratch = if over { crate::game::intersection(mid, hole) } else { Rect::default() };
        if over && self.rng.rand(6) == 5 {
            let e = &mut self.level.enemies[i];
            e.sub = 10;
            e.rect = Rect::set(e.rect.left, e.rect.top, e.rect.left, e.rect.top);
        }
    }

    /// Kind 13, a slicer (seg1:0x5d32): rests in its base (+38, stamped at
    /// start); at rand(30) = 10 it rises out (+12: 4-6) and chases the robot
    /// (7), speeding up 1 px a frame per axis up to +10, bouncing off
    /// platforms and walls (once a frame), turning in 6 frames (8, 9).
    /// Meeting the robot empties its energy and sends it back; shot: 1000
    /// points (Sammy: 750) and back.
    fn slicer(&mut self, i: usize) {
        let mut bounced = false;
        if self.level.enemies[i].p12 > 6 {
            let r = self.robot.rect;
            let body = Rect::set(r.left + 4, r.top + 4, r.right - 4, r.bottom);
            if sect(body, self.level.enemies[i].rect) && self.vulnerable() {
                self.robot.energy = 0;
                self.level.enemies[i].sub = 501;
            }
        }
        if self.level.enemies[i].sub >= 500 {
            if self.robot.energy != 0 {
                self.sound(400, 29);
                // Sammy's (CODE 7 0x26ba): 750
                self.robot.score += if self.is_sammy() { 750 } else { 1000 };
            }
            // its picture erased in the window (seg1:0x5de4)
            let r = self.level.enemies[i].rect;
            self.stamps.push(Stamp::Copy { from: Source::Offscreen, to: Surface::Window, src: r, dst: r });
            let e = &mut self.level.enemies[i];
            e.sub = 1;
            e.p12 = 2;
            return;
        }
        match self.level.enemies[i].p12 {
            1 => {
                // the base stamped (seg1:0x5e10)
                self.scratch = Rect::set(0, 0, 42, 12);
                let z = self.level.enemies[i].zone;
                self.stamp_enemy(i, self.scratch, z);
                let e = &mut self.level.enemies[i];
                e.p12 = 2;
                e.rect = e.zone;
            }
            2 => {
                let e = self.level.enemies[i];
                if self.rng.rand(30) == 10 && e.p10 >= 0 && e.p6 >= 0 {
                    self.level.enemies[i].p12 = 4;
                }
            }
            4 => {
                let e = &mut self.level.enemies[i];
                let z = e.zone;
                e.rect = Rect::set(z.left + 14, z.top, z.right - 15, z.top);
                e.source = Rect::set(43, 0, 56, 0);
                e.p12 = 5;
                e.flag = 0;
                self.sound(420, 12);
            }
            5 => {
                let e = &mut self.level.enemies[i];
                e.rect.top -= 1;
                e.source.bottom += 1;
                if e.source.bottom == 16 {
                    e.p12 = 6;
                }
            }
            6 => {
                let e = &mut self.level.enemies[i];
                e.rect.top -= 1;
                e.rect.bottom -= 1;
                if e.zone.top - e.rect.bottom - 5 == 0 {
                    e.p12 = 7;
                }
                e.vx = 0;
                e.vy = 0;
            }
            7 => {
                let e = self.level.enemies[i];
                let r = self.robot.rect;
                if e.flag == 0 && e.rect.left > r.left {
                    self.level.enemies[i].p12 = 8;
                }
                if r.left > e.rect.left && e.flag != 0 {
                    self.level.enemies[i].p12 = 9;
                }
                if r.left > self.level.enemies[i].rect.left {
                    self.slicer_move(i, 2, &mut bounced);
                }
                if r.left < self.level.enemies[i].rect.left {
                    self.slicer_move(i, 1, &mut bounced);
                }
                if r.top > self.level.enemies[i].rect.top {
                    self.slicer_move(i, 4, &mut bounced);
                }
                if r.top < self.level.enemies[i].rect.top {
                    self.slicer_move(i, 3, &mut bounced);
                }
                self.level.enemies[i].sub = 1;
            }
            8 => {
                const STEPS: [([i16; 4], [i16; 4]); 6] = [
                    ([56, 0, 65, 16], [0, 0, -4, 0]),
                    ([65, 0, 71, 16], [0, 0, -3, 0]),
                    ([71, 0, 73, 16], [0, 0, -4, 0]),
                    ([73, 0, 79, 16], [-4, 0, 0, 0]),
                    ([79, 0, 88, 16], [-3, 0, 0, 0]),
                    ([88, 0, 101, 16], [-4, 0, 0, 0]),
                ];
                if let s @ 1..=6 = self.level.enemies[i].sub {
                    let (src, d) = STEPS[s as usize - 1];
                    self.enemy_anim(i, s + 1, src, d);
                    if s == 6 {
                        let e = &mut self.level.enemies[i];
                        e.p12 = 7;
                        e.flag = 1;
                    }
                }
            }
            9 => {
                const STEPS: [([i16; 4], [i16; 4]); 6] = [
                    ([79, 0, 88, 16], [4, 0, 0, 0]),
                    ([73, 0, 79, 16], [3, 0, 0, 0]),
                    ([71, 0, 73, 16], [4, 0, 0, 0]),
                    ([65, 0, 71, 16], [0, 0, 4, 0]),
                    ([56, 0, 65, 16], [0, 0, 3, 0]),
                    ([43, 0, 56, 16], [0, 0, 4, 0]),
                ];
                if let s @ 1..=6 = self.level.enemies[i].sub {
                    let (src, d) = STEPS[s as usize - 1];
                    self.enemy_anim(i, s + 1, src, d);
                    if s == 6 {
                        let e = &mut self.level.enemies[i];
                        e.p12 = 7;
                        e.flag = 0;
                    }
                }
            }
            _ => {}
        }
    }

    /// seg1:0x5b18(dir): the slicer speeds up (1 left, 2 right, 3 up, 4
    /// down; both speeds kept within ±+10) and moves on that axis; moving
    /// up or down it bounces off platforms (y .. y + 8), sideways off walls
    /// - unless it bounced this frame already.
    fn slicer_move(&mut self, i: usize, dir: i16, bounced: &mut bool) {
        let mut dir = dir;
        {
            let e = &mut self.level.enemies[i];
            match dir {
                2 => e.vx += 1,
                1 => e.vx -= 1,
                3 => e.vy -= 1,
                4 => e.vy += 1,
                _ => {}
            }
            let m = e.p10;
            if e.vx.abs() > m {
                e.vx = if e.vx > 0 { m } else { -m };
            }
            if e.vy.abs() > m {
                e.vy = if e.vy > 0 { m } else { -m };
            }
            if dir <= 2 {
                e.rect.left += e.vx;
                e.rect.right += e.vx;
            } else {
                e.rect.top += e.vy;
                e.rect.bottom += e.vy;
            }
        }
        if dir >= 3 && !*bounced {
            for k in 1..=10 {
                let p = self.level.platforms[k];
                if !p.active {
                    continue;
                }
                let r = Rect::set(p.x1, p.y, p.x2, p.y + 8);
                let hit = sect(r, self.level.enemies[i].rect);
                self.scratch = if hit { crate::game::intersection(r, self.level.enemies[i].rect) } else { Rect::default() };
                if hit {
                    self.slicer_bounce(i, &mut dir);
                    *bounced = true;
                }
            }
        }
        if dir <= 2 && !*bounced {
            for k in 1..=10 {
                let w = self.level.walls[k];
                if !w.active {
                    continue;
                }
                let r = Rect::set(w.x, w.y1, w.x + 8, w.y2);
                let hit = sect(r, self.level.enemies[i].rect);
                self.scratch = if hit { crate::game::intersection(r, self.level.enemies[i].rect) } else { Rect::default() };
                if hit {
                    self.slicer_bounce(i, &mut dir);
                    *bounced = true;
                }
            }
        }
    }

    /// seg1:0x5a66: a bounce: sound 422 now and then (rand(3) = 2), the
    /// speed on that axis full the other way, the direction reversed.
    fn slicer_bounce(&mut self, i: usize, dir: &mut i16) {
        if self.rng.rand(3) == 2 {
            self.sound(422, 11);
        }
        let e = &mut self.level.enemies[i];
        match *dir {
            1 => e.vx = e.p10,
            2 => e.vx = -e.p10,
            3 => e.vy = e.p10,
            4 => e.vy = -e.p10,
            _ => {}
        }
        *dir = match *dir {
            1 => 2,
            2 => 1,
            3 => 4,
            4 => 3,
            d => d,
        };
    }

    /// Kind 1, an eyeball (seg3:0x38de): blinks (1-10, 50, 51; sound 401),
    /// then hops right (20-29) or, with the flag +1 set, left (40-49);
    /// after +10 hops (+12 counts) it turns. Touching it: energy - 4 a
    /// frame. Shot: 1150 points, it bursts (500-509) and is gone.
    fn eyeball(&mut self, i: usize) {
        if sect(self.robot_body(), self.level.enemies[i].rect) && self.vulnerable() {
            self.robot.energy -= 4;
        }
        const EYE: [i16; 4] = [0, 0, 19, 10];
        const BLINK: [(i16, i16); 4] = [(180, 190), (191, 201), (202, 212), (213, 223)];
        // the hop's pictures (left, top, right, bottom) and the right hop's deltas
        const HOP: [([i16; 4], [i16; 4]); 10] = [
            ([0, 11, 19, 23], [0, -2, 0, 0]),
            ([0, 24, 18, 38], [1, -2, 0, 0]),
            ([0, 39, 16, 56], [2, -3, 0, 0]),
            ([0, 57, 14, 75], [2, -1, 0, 0]),
            ([0, 76, 12, 95], [2, -1, 0, 0]),
            ([0, 96, 11, 115], [1, 0, 0, 0]),
            ([0, 116, 14, 134], [0, 1, 3, 0]),
            ([0, 135, 17, 151], [0, 2, 3, 0]),
            ([0, 152, 18, 166], [0, 2, 1, 0]),
            ([0, 167, 19, 179], [0, 2, 1, 0]),
        ];
        const HOP_LEFT: [([i16; 4], [i16; 4]); 9] = [
            ([0, 152, 18, 166], [0, -2, -1, 0]),
            ([0, 135, 17, 151], [0, -2, -1, 0]),
            ([0, 116, 14, 134], [0, -2, -3, 0]),
            ([0, 96, 11, 115], [0, -1, -3, 0]),
            ([0, 76, 12, 95], [-1, 0, 0, 0]),
            ([0, 57, 14, 75], [-2, 1, 0, 0]),
            ([0, 39, 16, 56], [-2, 1, 0, 0]),
            ([0, 24, 18, 38], [-2, 3, 0, 0]),
            ([0, 11, 19, 23], [-1, 2, 0, 0]),
        ];
        let s = self.level.enemies[i].sub;
        match s {
            1 => self.enemy_anim(i, 50, EYE, [0; 4]),
            50 => self.enemy_anim(i, 51, EYE, [0; 4]),
            51 => self.enemy_anim(i, 2, EYE, [0; 4]),
            2..=5 => {
                let (t, b) = BLINK[(s - 2) as usize];
                self.enemy_anim(i, s + 1, [0, t, 19, b], [0; 4]);
                if s == 5 && self.robot.state != 1 {
                    self.sound(401, 1);
                }
            }
            6..=8 => {
                let (t, b) = BLINK[(8 - s) as usize];
                self.enemy_anim(i, s + 1, [0, t, 19, b], [0; 4]);
            }
            9 => self.enemy_anim(i, 10, EYE, [0; 4]),
            10 => {
                if self.level.enemies[i].p12 == 1 {
                    self.level.enemies[i].p12 += 1;
                    self.enemy_anim(i, 1, EYE, [0; 4]);
                } else if self.level.enemies[i].flag != 1 {
                    let (src, d) = HOP[0];
                    self.enemy_anim(i, 20, src, d);
                } else {
                    let (src, _) = HOP[9];
                    self.enemy_anim(i, 40, src, [0, -2, 0, 0]);
                }
            }
            20..=28 => {
                let (src, d) = HOP[(s - 19) as usize];
                self.enemy_anim(i, s + 1, src, d);
            }
            40..=48 => {
                let (src, d) = HOP_LEFT[(s - 40) as usize];
                self.enemy_anim(i, s + 1, src, d);
            }
            29 | 49 => {
                let e = self.level.enemies[i];
                if e.p12 == e.p10 {
                    self.enemy_anim(i, 1, EYE, [0, 2, 0, 0]);
                    let e = &mut self.level.enemies[i];
                    e.p12 = 1;
                    e.flag = (s == 29) as u8;
                } else {
                    self.enemy_anim(i, 10, EYE, [0, 2, 0, 0]);
                    self.level.enemies[i].p12 += 1;
                }
            }
            500 => {
                self.sound(402, 5);
                self.robot.score += 1150;
                self.enemy_anim(i, 501, [0, 224, 21, 240], [0; 4]);
                let e = &mut self.level.enemies[i];
                let r = e.rect;
                e.rect = Rect::set(r.left - 2, r.top - 2, r.left + 19, r.top + 14);
            }
            501..=508 => self.level.enemies[i].sub += 1,
            509 => {
                // erased from the window (seg3:0x39d6)
                let r = self.level.enemies[i].rect;
                self.stamps.push(Stamp::Copy { from: Source::Offscreen, to: Surface::Window, src: r, dst: r });
                self.level.enemies[i].active = false;
                self.gone_for_good(i);
            }
            _ => {}
        }
    }

    /// Kind 14, the guard (seg1:0x5806): stands; with the robot within 34
    /// px to its left it strikes (2, then 3-44 held, 45 back). Touching it
    /// empties the energy. Shot while standing (1): it bobs (500-507), 50
    /// points; after +6 hits it sinks away (509, 44 frames).
    fn guard(&mut self, i: usize) {
        if sect(self.robot.rect, self.level.enemies[i].rect) && self.vulnerable() {
            self.robot.energy = 0;
        }
        match self.level.enemies[i].sub {
            1 => {
                let e = &mut self.level.enemies[i];
                e.source = Rect::set(48, 0, 61, 43);
                e.old_rect = e.rect;
                let mut reach = e.rect;
                reach.left -= 34;
                self.scratch = reach;
                if sect(reach, self.robot.rect) {
                    self.level.enemies[i].sub = 2;
                }
            }
            2 => self.enemy_anim(i, 3, [0, 0, 47, 43], [-34, 0, 0, 0]),
            45 => self.enemy_anim(i, 1, [48, 0, 61, 43], [34, 0, 0, 0]),
            500 => {
                self.enemy_anim(i, 501, [62, 0, 75, 48], [0, -5, 0, 0]);
                self.sound(402, 5);
            }
            502 => self.enemy_anim(i, 503, [76, 0, 89, 53], [0, -5, 0, 0]),
            504 => self.enemy_anim(i, 505, [62, 0, 75, 48], [0, 5, 0, 0]),
            506 => self.enemy_anim(i, 507, [48, 0, 61, 43], [0, 5, 0, 0]),
            508 => {
                self.robot.score += 50;
                let e = &mut self.level.enemies[i];
                e.p6 -= 1;
                if e.p6 == 0 {
                    e.sub = 509;
                    self.sound(419, 11);
                } else {
                    e.sub = 1;
                }
                self.level.enemies[i].p10 = 1;
            }
            509 => {
                let t = self.level.enemies[i].p10;
                self.enemy_anim(i, 509, [48, t, 61, 43], [0, 1, 0, 0]);
                let e = &mut self.level.enemies[i];
                e.p10 += 1;
                if e.p10 == 45 {
                    e.active = false;
                    self.gone_for_good(i);
                }
            }
            _ => self.level.enemies[i].sub += 1,
        }
    }

    /// seg3:0xc28: the enemies shown into the sprite queue (drawing); their
    /// rect becomes last frame's rect. Not shown: kind 4, kind 2 up to
    /// sub-state 100, kind 11 but at sub-state 5, kind 13 below +12 = 5.
    /// Sammy's (CODE 3 0x188e) also leaves kind 16 out at sub-state 1, and
    /// ends with the bonus (CODE 3 0x0).
    pub(crate) fn enemy_sprites(&mut self) {
        let sammy = self.is_sammy();
        for (i, e) in self.level.enemies.iter_mut().enumerate().skip(1).take(7) {
            if !e.active || e.kind == 4 {
                continue;
            }
            if (e.kind == 2 && e.sub <= 100) || (e.kind == 11 && e.sub != 5) || (e.kind == 13 && e.p12 < 5) {
                continue;
            }
            if sammy && e.kind == 16 && e.sub == 1 {
                continue;
            }
            self.sprites.push(crate::game::Sprite { sheet: crate::game::Sheet::Enemy(e.kind), source: e.source, dest: e.rect, old: e.old_rect, id: 20 + i as u16 });
            e.old_rect = e.rect;
        }
        if sammy {
            self.bonus();
        }
    }

    /// seg3:0xede: a projectile in flight (not exploding) hits an enemy:
    /// the enemy's sub-state (kind 3: +6) becomes 500 and the projectile is
    /// gone. Never hit: kinds 2, 4, 8, 10; kind 5 from 500 on, kind 11 but
    /// at sub-state 5, kind 12 at 20, 21, 30, 31 and from 500, kind 13 up to
    /// +12 = 5, kind 14 but at sub-state 1. Kind 7 is hit 4 px farther out.
    pub(crate) fn projectile_hits(&mut self) {
        if !self.robot.throwing || self.robot.p_kind >= 1000 {
            return;
        }
        for i in 1..=7 {
            let e = self.level.enemies[i];
            if !e.active {
                continue;
            }
            let (k, s) = (e.kind, e.sub);
            let immune = matches!(k, 2 | 4 | 8 | 10)
                || (k == 5 && s >= 500)
                || (k == 11 && s != 5)
                || (k == 12 && (matches!(s, 20 | 21 | 30 | 31) || s >= 500))
                || (k == 13 && e.p12 <= 5)
                || (k == 14 && s != 1);
            if immune {
                continue;
            }
            let mut p = self.robot.p_rect;
            if k == 7 {
                p = Rect::set(p.left - 4, p.top - 4, p.right + 4, p.bottom + 4);
            }
            let hit = sect(e.rect, p);
            self.scratch = if hit { crate::game::intersection(e.rect, p) } else { Rect::default() };
            if hit {
                if k == 3 {
                    self.level.enemies[i].p6 = 500;
                } else {
                    self.level.enemies[i].sub = 500;
                }
                self.robot.throwing = false;
                // the projectile's picture erased from the window (seg3:0x1046)
                let p = self.robot.p_rect;
                self.stamps.push(Stamp::Copy { from: Source::Offscreen, to: Surface::Window, src: p, dst: p });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sammy's witch dodge (BUGS.md, "Sammy's witch dodge starts from her
    /// number"): with no projectile in flight a witch at 1 dodges in the
    /// original (d7 starts as 1 and skips the loop), not with the fix; with
    /// all five in flight, old and none coming at her, a witch at 3 plays
    /// 403 in the original, not with the fix.
    #[test]
    fn sammy_witch_dodge() {
        let witch = |fix: bool, i: usize, shots: bool| {
            let mut g = Game::new(Vec::new(), 1);
            g.level.title = crate::level::Title::Sammy;
            g.fix_witch_dodge = fix;
            g.sound_channels = [-1, -1];
            let e = &mut g.level.enemies[i];
            e.kind = 5;
            e.sub = 10;
            e.flag = 1;
            e.rect = Rect::set(300, 100, 330, 130);
            if shots {
                for k in 1..=5 {
                    let shot = &mut g.robot.sammy.shots[k];
                    shot.active = true;
                    shot.time = 20;
                    // to the right of her, flying away
                    shot.rect = Rect::set(400, 110, 404, 114);
                    shot.dx = 8;
                }
            }
            let dodge = g.witch_dodges(i);
            (dodge, g.sounds.iter().any(|s| s.id == 403))
        };
        assert_eq!(witch(false, 1, false), (true, true));
        assert_eq!(witch(true, 1, false), (false, false));
        assert_eq!(witch(false, 3, true), (false, true));
        assert_eq!(witch(true, 3, true), (false, false));
        assert_eq!(witch(false, 2, true), (false, false));
    }

    /// The crawler's pictures (columns of sheet 152) over some frames: the
    /// original alternates its first and third frame; fixed it goes
    /// 1, 2, 3, 2, 1 (BUGS.md, "The crawler's middle frame").
    #[test]
    fn crawler_frames() {
        let cols = |fix: bool| {
            let mut g = Game::new(Vec::new(), 1);
            g.fix_crawler = fix;
            g.robot.rect = Rect::set(0, 0, 12, 44);
            let e = &mut g.level.enemies[1];
            e.active = true;
            e.kind = 6;
            e.sub = 20;
            e.flag = 1;
            e.p6 = 1000;
            e.zone = Rect::set(400, 300, 413, 309);
            e.rect = Rect::set(200, 305, 208, 309);
            e.old_rect = e.rect;
            (0..6)
                .map(|_| {
                    g.crawler(1);
                    let e = &mut g.level.enemies[1];
                    e.old_rect = e.rect;
                    e.source.left
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(cols(false), [0, 18, 0, 18, 0, 18]);
        assert_eq!(cols(true), [0, 9, 18, 9, 0, 9]);
    }

    /// Each hole number stamps its own picture, at its size; numbers
    /// outside 1-3 take hole 2 (BUGS.md, "The crawler's holes 1 and
    /// others").
    #[test]
    fn crawler_holes() {
        for (p10, src) in [
            (1, Rect::set(0, 0, 16, 9)),
            (2, Rect::set(17, 0, 30, 9)),
            (3, Rect::set(31, 3, 37, 9)),
            (0, Rect::set(17, 0, 30, 9)),
            (7, Rect::set(17, 0, 30, 9)),
        ] {
            let mut g = Game::new(Vec::new(), 1);
            g.robot.rect = Rect::set(0, 0, 12, 44);
            g.scratch = Rect::set(1, 2, 3, 4);
            let e = &mut g.level.enemies[1];
            e.active = true;
            e.kind = 6;
            e.sub = 1;
            e.p10 = p10;
            e.rect = Rect::set(100, 200, 108, 204);
            g.crawler(1);
            let zone = Rect::set(100, 200, 100 + src.right - src.left, 200 + src.bottom - src.top);
            assert_eq!(g.level.enemies[1].zone, zone, "hole {p10}");
            assert!(
                g.stamps.iter().any(|s| matches!(*s, Stamp::Mask { src: s, dst, .. } if s == src && dst == zone)),
                "hole {p10}: {:?}",
                g.stamps
            );
        }
    }
}
