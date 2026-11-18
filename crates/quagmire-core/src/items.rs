//! Picking up (state 45, seg2:0x5022), the items' effects (seg2:0x4a76)
//! and the shrug when the special key finds nothing (state 46,
//! seg2:0x5636).

use crate::game::Game;
use crate::rect::Rect;

const STAND: [i16; 4] = [78, 49, 90, 93];
const BENT: [i16; 4] = [91, 49, 102, 93];

impl Game {
    /// State 45: bending down for the item `-0xd20` and up again, 20
    /// frames; the item is taken at sub-state 11.
    pub(crate) fn pick_up(&mut self) {
        let s = self.robot.sub;
        let low = |k: i16| [11 * k, 94, 11 * k + 11, 138];
        match s {
            1 => self.anim(2, BENT, [0, 0, -1, 0]),
            2..=10 => self.anim(s + 1, low(s - 2), [0; 4]),
            11 => {
                self.anim(12, low(7), [0; 4]);
                let v = self.robot.v as usize;
                self.level.items[v].active = false;
                // its picture is erased from the level offscreen
                // (seg2:0x51ca); the robot's dirty rect grows over it
                // (UnionRect into `-0xd1e`)
                let a = self.robot.old_rect;
                let b = self.level.items[v].rect;
                if self.is_sammy() {
                    // Sammy (CODE 6 0x47d0): its background put back from
                    // the items' buffer
                    use crate::game::{Source, Stamp, Surface};
                    let saved = self.level.drawn.item_saved[v];
                    let from = Source::Buffer(crate::draw_sammy::Buffer::Items);
                    self.stamps.push(Stamp::Copy { from, to: Surface::Offscreen, src: saved, dst: b });
                } else {
                    self.stamps.push(crate::game::Stamp::Erase { to: crate::game::Surface::Offscreen, rect: b });
                }
                self.robot.old_rect = Rect::new(a.top.min(b.top), a.left.min(b.left), a.bottom.max(b.bottom), a.right.max(b.right));
                let kind = self.level.items[v].kind;
                if self.is_sammy() {
                    self.item_effect_sammy(kind);
                    // taken for good
                    let level = self.level.number;
                    self.level.kept.set_item(level, v, false);
                } else {
                    self.item_effect(kind);
                }
            }
            12..=18 => self.anim(s + 1, low(18 - s), [0; 4]),
            19 => self.anim(20, BENT, [0; 4]),
            20 => {
                self.anim(1, STAND, [0, 0, 1, 0]);
                self.robot.state = 0;
            }
            _ => {
                self.anim(1, STAND, [0; 4]);
                self.robot.state = 0;
            }
        }
    }

    /// Sammy's (CODE 6 0x3e54): Quagmire's kinds 1-11 with full energy 131
    /// and the status bar's projectile count redrawn (3, 4); 12 fuel + 450
    /// (sound 432), 13 invincibility (+0x12; its time +0x10 + 1280, at
    /// least 1280; sound 431); projectiles at most 20.
    fn item_effect_sammy(&mut self, kind: i16) {
        let r = &mut self.robot;
        let sound = match kind {
            1 => {
                r.energy += 60;
                Some(414)
            }
            2 => {
                r.energy -= 45;
                Some(409)
            }
            3 | 4 => {
                r.projectiles += if kind == 3 { 5 } else { 3 };
                r.w8c = 0;
                Some(412)
            }
            6 => {
                r.energy = crate::sammy::ENERGY_FULL;
                Some(414)
            }
            7 => {
                r.lives += 1;
                Some(412)
            }
            8 => {
                r.score += 5000;
                Some(414)
            }
            9 => {
                r.energy = 0;
                Some(409)
            }
            10 => {
                r.score /= 2;
                Some(409)
            }
            11 => {
                r.score = 0;
                Some(409)
            }
            12 => {
                r.sammy.fuel += 450;
                Some(432)
            }
            13 => {
                r.sammy.b12 = true;
                r.sammy.w10 = (r.sammy.w10 + 0x500).max(0x500);
                Some(431)
            }
            _ => None,
        };
        if let Some(id) = sound {
            self.sound(id, 2);
        }
        if self.robot.projectiles > 20 {
            self.robot.projectiles = 20;
        }
    }

    /// seg2:0x4a76: what an item of `kind` does; projectiles at most 10.
    fn item_effect(&mut self, kind: i16) {
        let r = &mut self.robot;
        let good = match kind {
            1 => {
                r.energy += 60;
                Some(414)
            }
            2 => {
                r.energy -= 45;
                Some(409)
            }
            3 => {
                r.projectiles += 5;
                Some(412)
            }
            4 => {
                r.projectiles += 3;
                Some(412)
            }
            6 => {
                r.energy = 114;
                Some(414)
            }
            7 => {
                r.lives += 1;
                Some(412)
            }
            8 => {
                r.score += 5000;
                Some(414)
            }
            9 => {
                r.energy = 0;
                Some(409)
            }
            10 => {
                r.score /= 2;
                Some(409)
            }
            11 => {
                r.score = 0;
                Some(409)
            }
            // 5 and others: nothing
            _ => None,
        };
        if let Some(id) = good {
            self.sound(id, 2);
        }
        if self.robot.projectiles > 10 {
            self.robot.projectiles = 10;
        }
    }

    /// State 30: disintegrating (seg2:0x570e), 21 frames; then a life is
    /// lost (seg2:0x141e).
    pub(crate) fn disintegrate(&mut self) {
        const STEPS: [([i16; 4], [i16; 4]); 9] = [
            ([255, 0, 267, 46], [0, -2, 0, 0]),
            ([268, 0, 280, 48], [0, -2, 0, 0]),
            ([255, 0, 267, 46], [0, 2, 0, 0]),
            ([281, 0, 295, 45], [0, 1, 2, 0]),
            ([296, 0, 311, 39], [0, 6, 1, 0]),
            ([312, 0, 328, 28], [0, 11, 1, 0]),
            ([329, 0, 345, 21], [0, 7, 0, 0]),
            ([329, 22, 345, 39], [0, 4, 0, 0]),
            ([312, 29, 328, 46], [0; 4]),
        ];
        match self.robot.sub {
            s @ 1..=9 => {
                let (src, d) = STEPS[s as usize - 1];
                self.anim(s + 1, src, d);
            }
            s @ 10..=20 => self.anim(s + 1, [312, 29, 328, 46], [0; 4]),
            21 => {
                // the place it was is redrawn (UnionRect into the scratch rect)
                let (a, b) = (self.robot.old_rect, self.robot.rect);
                self.scratch = Rect::new(a.top.min(b.top), a.left.min(b.left), a.bottom.max(b.bottom), a.right.max(b.right));
                // and redrawn in the window from the offscreen (seg2:0x5898)
                let r = self.scratch;
                self.stamps.push(crate::game::Stamp::Copy { from: crate::game::Source::Offscreen, to: crate::game::Surface::Window, src: r, dst: r });
                self.life_lost();
                // seg2:0x310: the menu bar (drawing)
            }
            _ => {
                self.anim(1, STAND, [0; 4]);
                self.robot.state = 0;
            }
        }
    }

    /// State 46: a shrug - the special key found nothing (seg2:0x5636).
    pub(crate) fn shrug(&mut self) {
        match self.robot.sub {
            1 => self.anim(2, [255, 0, 267, 46], [0, -2, 0, 0]),
            2 => self.anim(3, [268, 0, 280, 48], [0, -2, 0, 0]),
            3 => self.anim(4, [255, 0, 267, 46], [0, 2, 0, 0]),
            4 => {
                self.anim(1, STAND, [0, 2, 0, 0]);
                self.robot.state = 0;
            }
            _ => {
                self.anim(1, STAND, [0; 4]);
                self.robot.state = 0;
            }
        }
    }
}
