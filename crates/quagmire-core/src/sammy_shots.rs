//! Sammy's five projectiles (Quagmire throws one at a time,
//! `crate::projectile`): the mouse button (CODE 5 0x665a), readying and
//! throwing (CODE 2 0x7a24), the launch at the end of the throw (CODE 2
//! 0x755a), the hits on enemies (CODE 3 0x1b88) and the flight (CODE 3
//! 0x1eee); and the warp three projectiles straight up make (CODE 5
//! 0x66e8). NOTES-Sammy.md, "The projectiles".
//!
//! The records (`-0x1744 + 34 i`, i 1..5, `crate::sammy::SammyShot`): a
//! new one goes into the first free record; one that hits or ends its
//! explosion lets the ones after it move up and frees the fifth, one that
//! leaves the window just frees its own (so there can be gaps).

use crate::game::{Game, Sheet, Source, Sprite, Stamp, Surface, intersection};
use crate::input::sect;
use crate::ladder::grow;
use crate::rect::Rect;

/// The explosion's first picture (as Quagmire's): the rect 2 px wider to
/// the left, 1 px to the top and to the right.
const BURST: Rect = Rect::set(38, 46, 45, 51);

/// The projectile's picture in flight (`-0x1880`).
const FLYING: Rect = Rect::set(0, 0, 4, 4);

/// The sprite ids of the projectiles: 30 + i.
const SHOT_SPRITE: u16 = 30;

impl Game {
    /// CODE 5 0x665a: the mouse button throws unless a projectile has just
    /// left: with none in flight, or when the newest one (the record
    /// before the first free one; the first while one or none flies) has
    /// flown more than 6 frames.
    pub(crate) fn sammy_may_throw(&self) -> bool {
        let shots = &self.robot.sammy.shots;
        let flying = shots[1..=5].iter().filter(|s| s.active).count();
        !shots[1].active || shots[flying.max(1)].time > 6
    }

    /// CODE 2 0x7a24 from state 13 (aiming): the throw starts; with all five
    /// records taken, the first projectile explodes unless it does already
    /// (Quagmire: the one in flight).
    pub(crate) fn sammy_throw_from_aiming(&mut self) {
        let first = self.robot.sammy.shots[1];
        if self.robot.sammy.shots[5].active && first.kind < 1000 {
            self.sound(405, 3);
            self.burst_shot(1);
        }
    }

    /// The explosion starts (kind 1000, its first picture); sound 405
    /// is the caller's.
    fn burst_shot(&mut self, i: usize) {
        let shot = &mut self.robot.sammy.shots[i];
        shot.kind = 1000;
        shot.source = BURST;
        let q = shot.rect;
        shot.rect = Rect::set(q.left - 2, q.top - 1, q.right + 1, q.bottom);
    }

    /// CODE 2 0x755a (the end of the throw, state 14): a projectile into
    /// the first free record - by the aim's group from the hand's place,
    /// its kind and picture from the robot's slot of the projectile count
    /// (CODE 2 0x58ec), its speed by the aim (CODE 2 0x751c).
    pub(crate) fn sammy_launch(&mut self) {
        // The original looks on past the fifth record without a bound; all
        // five in flight cannot happen here: the button then makes the
        // first explode, and it is gone (4 frames) before the throw ends
        // (6 frames).
        let Some(i) = (1..=5).find(|&i| !self.robot.sammy.shots[i].active) else {
            return;
        };
        let r = &self.robot;
        let (left, top, right) = (r.rect.left, r.rect.top, r.rect.right);
        // (left, top) of the 4 x 4 rect per aim group, facing right / left
        let at = match (r.facing_right, crate::game::aim_group(r.aim)) {
            (true, 1) => Some((left + 3, top - 1)),
            (true, 2) => Some((right + 1, top)),
            (true, 3) => Some((right + 1, top + 15)),
            (true, 4) => Some((right + 1, top + 23)),
            (true, 5) => Some((left + 3, top + 29)),
            (false, 1) => Some((right - 7, top - 1)),
            (false, 2) => Some((left - 5, top)),
            (false, 3) => Some((left - 5, top + 15)),
            (false, 4) => Some((left - 5, top + 23)),
            (false, 5) => Some((right - 7, top + 29)),
            _ => None,
        };
        let n = self.robot.projectiles as usize;
        let shot = &mut self.robot.sammy.shots[i];
        if let Some((x, y)) = at {
            shot.rect = Rect::set(x, y, x + 4, y + 4);
        }
        shot.active = true;
        shot.kind = self.robot.b[n].1;
        self.robot.b[n].0 = false;
        // CODE 2 0x58ec: kinds 1 and 2 set the second scratch rect, the
        // picture is what it holds (others leave it as it was)
        match shot.kind {
            1 => self.scratch2 = Rect::set(0, 0, 4, 4),
            2 => self.scratch2 = Rect::set(0, 4, 4, 8),
            _ => {}
        }
        shot.source = self.scratch2;
        self.robot.projectiles -= 1;
        shot.old = shot.rect;
        shot.time = 0;
        // (dx, dy) by the aim: 8 px a frame, up (1) to down (17); aim 1
        // and 2 are swapped against Quagmire's, so straight up is 2
        let aim = self.robot.aim;
        if (1..=17).contains(&aim) {
            let (dx, dy) = match aim {
                1 => (1, -7),
                2 => (0, -8),
                a => (8 - (a - 9).abs(), a - 9),
            };
            shot.dx = if self.robot.facing_right { dx } else { -dx };
            shot.dy = dy;
        }
    }

    /// Record `i` is gone: the ones after it move up, the fifth is free.
    fn drop_shot(&mut self, i: usize) {
        let shots = &mut self.robot.sammy.shots;
        for k in i + 1..=5 {
            shots[k - 1] = shots[k];
        }
        shots[5].active = false;
    }

    /// CODE 3 0x1b88: each projectile in flight (not exploding) against
    /// each enemy that can be hit; a hit takes the projectile away (its
    /// picture erased from the window) and the next record moves into its
    /// place - which the remaining enemies are then tested against,
    /// whether it flies or not (the test of "in flight" is made once per
    /// record, before the enemies).
    pub(crate) fn sammy_shots_hit(&mut self) {
        for i in 1..=5 {
            let shot = self.robot.sammy.shots[i];
            if !shot.active || shot.kind >= 1000 {
                continue;
            }
            for j in 1..=7 {
                let e = self.level.enemies[j];
                if !e.active || !hittable(&e) {
                    continue;
                }
                self.scratch2 = self.robot.sammy.shots[i].rect;
                if e.kind == 7 {
                    // the bat: 4 px more each way
                    grow(&mut self.scratch2, -4, -4, 4, 4);
                }
                if e.kind == 17 {
                    // the pelican's young (16 x 7 at its zone's top left)
                    let z = e.zone;
                    self.scratch3 = Rect::set(z.left, z.top, z.left + 16, z.top + 7);
                }
                let body = sect(e.rect, self.scratch2);
                // both tests run; the second's result stays in the scratch
                // rect whatever the kind
                let young = sect(self.scratch3, self.scratch2);
                self.scratch = intersection(self.scratch3, self.scratch2);
                if !(body || (e.kind == 17 && young)) {
                    continue;
                }
                let e = &mut self.level.enemies[j];
                match e.kind {
                    // the knight counts its hits
                    19 => e.p6 += 1,
                    3 => e.p6 = 500,
                    15 => {}
                    _ => e.sub = 500,
                }
                if e.kind == 15 {
                    // the hopper: 250 points, and its eyes (252, 20) over
                    // (237, 3) in its own sheet; one jump less (+0x32)
                    self.robot.score += 250;
                    self.scratch = Rect::set(237, 3, 248, 12);
                    self.scratch2 = Rect::set(252, 20, 263, 29);
                    let slot = j as u8;
                    self.stamps.push(Stamp::Copy { from: Source::Slot(slot), to: Surface::Slot(slot), src: self.scratch2, dst: self.scratch });
                    let e = &mut self.level.enemies[j];
                    if e.p50 > 1 {
                        e.p50 -= 1;
                    }
                }
                self.robot.sammy.shots[i].active = false;
                let p = self.robot.sammy.shots[i].rect;
                self.stamps.push(Stamp::Copy { from: Source::Offscreen, to: Surface::Window, src: p, dst: p });
                self.drop_shot(i);
            }
        }
    }

    /// CODE 3 0x1eee: each projectile's frame - as Quagmire's (seg3:0x106c)
    /// per record, with walls 2 px wider on the left and 3 on the right,
    /// the invincible robot unharmed by its own projectile, and a window
    /// of 640 x 480. A record that is gone lets the next move up, which
    /// this frame is then tested against walls and platforms and drawn
    /// but not moved.
    pub(crate) fn sammy_shots_fly(&mut self) {
        for i in 1..=5 {
            if !self.robot.sammy.shots[i].active {
                continue;
            }
            let r = self.robot.rect;
            let body = Rect::set(r.left + 4, r.top, r.right - 4, r.bottom);
            let shot = self.robot.sammy.shots[i];
            let touches = sect(body, shot.rect);
            self.scratch3 = intersection(body, shot.rect);
            // its own projectile hurts the robot after 10 frames
            let state = self.robot.state;
            if touches && shot.time > 10 && state != 55 && state != 1 && !self.robot.sammy.b12 {
                self.robot.energy = 0;
            }
            self.scratch = union(shot.rect, shot.old);
            // falling: dy + round(single(gravity · t)) (CODE 1 0x54ee)
            let fall = (self.gravity as f64) * (shot.time as f64);
            let dy = crate::real::round_real(fall as f32) + shot.dy;
            let shot = &mut self.robot.sammy.shots[i];
            grow(&mut shot.rect, shot.dx, dy, shot.dx, dy);
            self.scratch3 = FLYING;
            shot.source = FLYING;
            let q = shot.rect;
            match shot.kind {
                1000 => {
                    shot.kind += 1;
                    shot.source = Rect::set(28, 46, 37, 53);
                    shot.rect = Rect::set(q.left - 1, q.top - 1, q.right + 1, q.bottom + 1);
                }
                1001 => {
                    shot.kind += 1;
                    shot.source = BURST;
                    shot.rect = Rect::set(q.left + 1, q.top + 1, q.right - 1, q.bottom - 1);
                }
                1002 => {
                    shot.kind += 1;
                    shot.source = Rect::set(46, 46, 51, 50);
                    shot.rect = Rect::set(q.left + 1, q.top + 1, q.right - 1, q.bottom);
                }
                1003 => {
                    shot.kind += 1;
                    shot.source = Rect::set(52, 46, 54, 48);
                    shot.rect = Rect::set(q.left + 2, q.top + 1, q.right - 1, q.bottom - 1);
                }
                1004 => {
                    // gone; its last picture is erased from the window
                    // through its mask unless it meets the status bar
                    shot.active = false;
                    let (old, source) = (shot.old, shot.source);
                    self.scratch = Rect::set(0, 406, 512, 438);
                    self.scratch2 = intersection(self.scratch, old);
                    if !sect(self.scratch, old) {
                        self.stamps.push(Stamp::Mask {
                            from: Source::Offscreen,
                            mask: Source::SmallMask,
                            to: Surface::Window,
                            src: old,
                            mask_rect: source,
                            dst: old,
                        });
                    }
                    self.drop_shot(i);
                }
                _ => {}
            }
            self.shot_meets_walls(i);
            let shot = &mut self.robot.sammy.shots[i];
            if shot.active {
                // CODE 3 0x9a4: its picture into the sprite queue
                self.sprites.push(Sprite { sheet: Sheet::Projectile, source: shot.source, dest: shot.rect, old: shot.old, id: SHOT_SPRITE + i as u16 });
                shot.old = shot.rect;
                shot.time += 1;
                let q = shot.rect;
                if q.left > 640 || q.right < 0 || q.top > 480 || q.bottom < 0 {
                    shot.active = false;
                }
            }
        }
    }

    /// The walls (with a kind) and platforms (not the red ones) against
    /// record `i`, whether it flies or not: it explodes (sound 405) - on a
    /// platform unless a trap door opens there instead.
    fn shot_meets_walls(&mut self, i: usize) {
        for k in 1..=10 {
            let w = self.level.walls[k];
            if !w.active || w.kind == 0 {
                continue;
            }
            self.scratch = Rect::set(w.x - 2, w.y1, w.x + 9, w.y2);
            let shot = self.robot.sammy.shots[i];
            self.scratch2 = intersection(shot.rect, self.scratch);
            if sect(shot.rect, self.scratch) && shot.kind < 1000 {
                self.sound(405, 3);
                self.burst_shot(i);
            }
        }
        for k in 1..=10 {
            let p = self.level.platforms[k];
            if !p.active || p.kind == 1 {
                continue;
            }
            self.scratch = Rect::set(p.x1, p.y, p.x2, p.y + 8);
            let shot = self.robot.sammy.shots[i];
            self.scratch2 = intersection(shot.rect, self.scratch);
            if sect(shot.rect, self.scratch) && shot.kind < 1000 && !self.trap_doors(k as i16, shot.rect) {
                self.sound(405, 3);
                self.burst_shot(i);
            }
        }
    }

    /// CODE 5 0x66e8 (each frame while playing, once a game): three
    /// projectiles in flight - the first three records - flying straight
    /// up or down (dx 0) at three different x take the robot to another
    /// teleporter of the level: from the first to the third if there is
    /// one, else the second; from the second to the first, from the third
    /// to the second. Its feet 1 px above that teleporter's platform, 5 px
    /// in from the dome's left. Sound 414.
    pub(crate) fn sammy_warp(&mut self) {
        let s = &self.robot.sammy.shots;
        if self.warp_used || !(s[1].active && s[2].active && s[3].active) {
            return;
        }
        let (a, b, c) = (s[1], s[2], s[3]);
        if a.dx != 0 || b.dx != 0 || c.dx != 0 {
            return;
        }
        let (x1, x2, x3) = (a.rect.left, b.rect.left, c.rect.left);
        if x1 == x2 || x1 == x3 || x3 == x2 {
            return;
        }
        self.warp_used = true;
        self.sound(414, 2);
        let to = match self.arrival {
            1 if self.level.teleporters[3].active => 3,
            1 => 2,
            2 => 1,
            3 => 2,
            // the original keeps a register it never set here; the
            // arrival is 1, 2 or 3 in every level
            _ => return,
        };
        let t = self.level.teleporters[to];
        let r = &mut self.robot.rect;
        let (height, width) = (r.bottom - r.top, r.right - r.left);
        r.bottom = self.level.platforms[t.platform as usize].y - 1;
        r.top = r.bottom - height;
        r.left = t.rect.left + 5;
        r.right = r.left + width;
        self.arrival = to as i16;
    }
}

/// CODE 3 0x1b88: which enemies a projectile can hit now. Never the
/// launcher (2), the barrier (4), the spikes (8), the piston (10); the
/// witch (5), the mine (9) and the red robot (12) not from sub-state 500
/// on, the red robot also not while it turns (20, 21, 30, 31); the bat (7)
/// not while +6 is 500; the item carrier (23) only below sub-state 10; the
/// bomb (11) only at 5, the slicer (13) only with +0xc above 5, the guard
/// (14) only at 1; the pelican (17) not while +6 is -100. Every other
/// kind always.
fn hittable(e: &crate::level::Enemy) -> bool {
    let (k, s) = (e.kind, e.sub);
    !(matches!(k, 2 | 4 | 8 | 10)
        || (k == 5 && s >= 500)
        || (k == 7 && e.p6 == 500)
        || (k == 23 && s >= 10)
        || (k == 11 && s != 5)
        || (k == 12 && (matches!(s, 20 | 21 | 30 | 31) || s >= 500))
        || (k == 13 && e.p12 <= 5)
        || (k == 14 && s != 1)
        || (k == 17 && e.p6 == -100)
        || (k == 9 && s >= 500))
}

/// QuickDraw `UnionRect`.
fn union(a: Rect, b: Rect) -> Rect {
    Rect::new(a.top.min(b.top), a.left.min(b.left), a.bottom.max(b.bottom), a.right.max(b.right))
}
