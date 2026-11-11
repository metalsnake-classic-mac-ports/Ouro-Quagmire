//! The enemies and hazards: the dispatcher over their kinds (seg3:0x40ba),
//! each kind's frame, their sprites' rects (seg3:0xc28) and the
//! projectile hitting them (seg3:0xede).
//!
//! Enemy table `-0xa5a` + 50 i (i 1..7): +0 active, +1 flag, +4 kind,
//! +6 / +10 / +12 parameters, +8 sub-state, +14 rect, +22 last frame's
//! rect, +30 source rect in the kind's sheet, +38 a second rect.

use crate::game::Game;
use crate::input::sect;
use crate::rect::Rect;

/// Kinds whose frame is ported.
pub const PORTED_KINDS: [i16; 2] = [8, 9];

impl Game {
    /// seg3:0x40ba: each active enemy's frame by its kind.
    pub(crate) fn enemies(&mut self) {
        for i in 1..=7 {
            let e = self.level.enemies[i];
            if !e.active {
                continue;
            }
            match e.kind {
                8 => self.spikes(i),
                9 => self.mine(i),
                // 1 seg3:0x38de, 2 0x1f42, 3 0x2118, 4 0x245e, 5 0x2bea,
                // 6 0x3484, 7 0x2eec, 10 seg1:0x6c14, 11 0x6842,
                // 12 0x622c, 13 0x5d32, 14 0x5806
                k @ 1..=14 => self.unported(format!("enemies: kind {k}")),
                _ => {}
            }
        }
    }

    /// seg1:0x6ea8: an enemy's animation step: the source rect, the rect
    /// moved by (left, top, right, bottom) - never mirrored - and the next
    /// sub-state.
    fn enemy_anim(&mut self, i: usize, next: i16, src: [i16; 4], d: [i16; 4]) {
        let e = &mut self.level.enemies[i];
        e.source = Rect::set(src[0], src[1], src[2], src[3]);
        e.rect.left += d[0];
        e.rect.top += d[1];
        e.rect.right += d[2];
        e.rect.bottom += d[3];
        e.sub = next;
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
        }
        e.sub += 1;
    }

    /// seg3:0xc28: the enemies shown into the sprite queue (drawing); their
    /// rect becomes last frame's rect. Not shown: kind 4, kind 2 up to
    /// sub-state 100, kind 11 but at sub-state 5, kind 13 below +12 = 5.
    pub(crate) fn enemy_sprites(&mut self) {
        for e in &mut self.level.enemies[1..=7] {
            if !e.active || e.kind == 4 {
                continue;
            }
            if (e.kind == 2 && e.sub <= 100) || (e.kind == 11 && e.sub != 5) || (e.kind == 13 && e.p12 < 5) {
                continue;
            }
            e.old_rect = e.rect;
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
                // seg1:0x4c1c: the projectile's picture erased (drawing)
            }
        }
    }
}
