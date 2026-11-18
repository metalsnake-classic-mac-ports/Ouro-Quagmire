//! Sammy the Cyclebot's game (`Title::Sammy`): what its code does
//! differently from Quagmire's around the shared routines - New Game, the
//! way into a level, the robot's reset and the main loop's order. Sammy's
//! addresses are `CODE n 0x…` and its globals A5 offsets (NOTES-Sammy.md,
//! "The main loop and New Game").
//!
//! Sammy's robot record (`-0x1818`, 0x198 bytes) is Quagmire's (`-0xd30`)
//! with its fields from the state on 0x10 bytes further and its first
//! bytes rearranged: mode flags at +0, +1, +3, +6, +7, `b5` +8, `dying`
//! +9, facing +0x16, platform +0x18; state +0x1a, sub-state +0x1c, mode
//! +0x1e, `v` +0x20, old rect +0x22, rect +0x2a, source +0x32, `w2a`
//! +0x3a, lives +0x3c, energy shown +0x3e, energy +0x40. From there on
//! Sammy's own layout: fuel +0x42 / +0x44, score shown +0x46, score +0x4a,
//! `a` (20) +0x4a + 4 i, `b` +0x9a + 4 i, projectiles +0xee, `w8c` +0xf0,
//! aim before +0xf2, aim +0xf4, five projectile records +0xd4 + 34 i.
//! What only Sammy has is in [`SammyRobot`].

use crate::game::{Game, Input, Sheet, Source, Sprite, Stamp, Surface};
use crate::ladder::grow;
use crate::level::{Builder, Call, Title};
use crate::rect::Rect;

/// The parts of Sammy's robot record Quagmire's does not have (offsets in
/// Sammy's record).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SammyRobot {
    /// +2: cleared when the robot is put at a teleporter (CODE 1 0x6178)
    pub b2: bool,
    /// +4, +5, +0xa, +0xb: cleared by the reset (CODE 1 0x6446)
    pub b4: bool,
    pub b5: bool,
    pub ba: bool,
    pub bb: bool,
    /// +0xc, +0xe: cleared by the reset
    pub wc: i16,
    pub we: i16,
    /// +0x10 (word), +0x12 (byte): cleared by New Game (CODE 2 0x5136)
    pub w10: i16,
    pub b12: bool,
    /// +0x14
    pub w14: i16,
    /// +0x42: helicopter fuel; +0x44 as last drawn (-100: draw it)
    pub fuel: i16,
    pub fuel_shown: i16,
    /// +0x4a + 4 i, i 1..20 (bytes; Quagmire's `a` has 10)
    pub a: [bool; 21],
    /// The five projectile records, +0xd4 + 34 i (i 1..5; `-0x1744 + 34 i`;
    /// `crate::sammy_shots`)
    pub shots: [SammyShot; 6],
}

/// One of Sammy's projectiles (the record at `-0x1744 + 34 i`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SammyShot {
    /// +0: in flight
    pub active: bool,
    /// +2: its picture in the projectile sheet (`-0x1880`)
    pub source: Rect,
    /// +0xa: where it was drawn last
    pub old: Rect,
    /// +0x12
    pub rect: Rect,
    /// +0x1a: its kind from the robot's slot (`b`); 1000-1004 exploding
    pub kind: i16,
    /// +0x1c: frames in flight
    pub time: i16,
    /// +0x1e, +0x20: its speed (gravity adds to the vertical one)
    pub dx: i16,
    pub dy: i16,
}

/// Sammy's energy when full (CODE 1 0x6446; Quagmire's 114).
pub(crate) const ENERGY_FULL: i16 = 131;

impl Game {
    /// A game of Sammy's: the level scripts of Sammy's pack.
    pub fn sammy(scripts: Vec<crate::level::Script>, seed: u32) -> Game {
        let mut game = Game::new(scripts, seed);
        game.level.title = Title::Sammy;
        // the keys page's defaults (CODE 2 0x2376), as characters like
        // Quagmire's: A, D, S, W, space, Q
        game
    }

    pub fn is_sammy(&self) -> bool {
        self.level.title == Title::Sammy
    }

    /// File > New Game (CODE 2 0x5136): a hidden teleporter into level 1
    /// (CODE 5 0x3122(1, 0, 0, 1, 1, 1, false)), the robot's reset, then
    /// through it (CODE 2 0x4fa6).
    pub(crate) fn sammy_new_game(&mut self, level: i16, input: &Input) {
        // the menu command before it (CODE 4 0x5b6e): the bonus's budget
        // 100, none flying, the sequence counter 0, the warp unused
        self.bonus = crate::bonus::Bonus { budget: 100, ..Default::default() };
        self.sequence = 0;
        self.warp_used = false;
        self.deaths = 0;
        self.frames = 0;
        self.ticks_per_frame = 2;
        self.gravity = 0.2;
        self.level.number = 5;
        self.previous_level = 0;
        self.playing = true;
        self.robot.sammy.w10 = 0;
        self.robot.sammy.b12 = false;
        let hidden = Call { builder: Builder::Teleporter, args: vec![1, 0, 0, level, 1, 1, 0] };
        let mut rng = self.rng.clone();
        self.level.call_sammy(&hidden, &mut rng);
        self.rng = rng;
        self.sammy_robot_init();
        self.sammy_teleport(1, input.mouse);
    }

    /// CODE 1 0x63fa: the robot's record before a level (Quagmire's
    /// seg1:0x56f0).
    fn sammy_robot_reset(&mut self) {
        let r = &mut self.robot;
        r.energy_shown = -100;
        r.sammy.fuel_shown = -100;
        r.score_shown = -1;
        r.aim_before = -1;
        r.w2a = -1;
        r.w8c = 0;
        for i in 1..=20 {
            r.sammy.a[i] = false;
        }
    }

    /// CODE 1 0x6446: New Game's reset of the robot and of what the game
    /// keeps between levels (Quagmire's seg1:0x5736).
    fn sammy_robot_init(&mut self) {
        self.sammy_robot_reset();
        self.level.combination = [0; 9];
        self.level.entered = [0; 9];
        self.level.kept = crate::level::Kept::new_game();
        let r = &mut self.robot;
        r.sammy.b4 = false;
        r.dying = false;
        r.throwing = false;
        r.mode = 1;
        self.set_mode_flags();
        let r = &mut self.robot;
        r.energy = ENERGY_FULL;
        r.sammy.fuel = 0;
        r.sammy.fuel_shown = -100;
        r.sammy.wc = 0;
        r.sammy.we = 0;
        r.sammy.ba = false;
        r.sammy.bb = false;
        r.sammy.b5 = false;
        r.score = 0;
        r.lives = 3;
        r.projectiles = 10;
        r.sammy.b2 = false;
        for i in 1..=10 {
            r.b[i] = (true, 1);
        }
        r.aim = 2;
    }

    /// CODE 6 0x57c6, state 55: dissolving into a dome - Quagmire's
    /// (seg2:0x61d4) but for its end: no story sequence or end of the game
    /// is looked for (Quagmire's after level 50); at sub-state 50, while
    /// playing, sound 450 and CODE 2 0x4fa6 through the teleporter.
    pub(crate) fn sammy_dissolving(&mut self) {
        let v = self.robot.v as usize;
        self.level.teleporters[v].used = true;
        let s = self.robot.sub;
        if s < 44 {
            self.anim(s + 1, [78, s + 49, 90, 93], [0, 1, 0, 0]);
        } else {
            if s != 50 && s != 51 {
                self.robot.sub += 1;
            }
            let r = &mut self.robot;
            r.source = Rect::default();
            r.rect = Rect::set(r.rect.left, r.rect.top, r.rect.left, r.rect.top);
        }
        if self.robot.sub == 50 && self.playing {
            // the Ouro ports' level records (not the original's)
            let to = self.level.teleporters[v].dest;
            self.run = Some(crate::game::Run { level: self.level.number, to, frames: self.level_frames, deaths: self.level_deaths });
            self.sound(450, 9);
            let mouse = self.frame_mouse;
            self.sammy_teleport(v, mouse);
        }
    }

    /// CODE 2 0x4fa6: through teleporter `i` (without the fades, the
    /// palette and the drawing): the next level built - once here, once
    /// more after a clear by CODE 2 0x3f7e, which also draws it and sets
    /// the movers up - the status bar, the robot at the arrival.
    pub(crate) fn sammy_teleport(&mut self, i: usize, mouse: (i16, i16)) {
        let t = self.level.teleporters[i];
        if t.dest == 0 {
            self.unported("Sammy: teleporter without destination (the end)");
            return;
        }
        let lives = self.robot.lives;
        self.sammy_robot_reset();
        // `-0x8c4`, the level before: kept when going back to it
        if t.dest != self.previous_level {
            self.previous_level = self.level.number;
        }
        let dest = t.dest;
        self.level.number = dest;
        self.sammy_build(dest);
        self.robot.lives = lives;
        // CODE 2 0x3f7e: clear, build again, draw, the movers
        self.level.clear();
        self.sammy_build(dest);
        self.picture.clear();
        self.sammy_picture = crate::draw_sammy::still_parts(&mut self.level);
        self.picture_serial = self.picture_serial.wrapping_add(1);
        self.stamps.push(crate::game::Stamp::Level);
        self.level.prepare_movers();
        self.status_bar(false);
        self.level_frames = 0;
        self.level_deaths = 0;
        self.sammy_place(t.arrive, t.arrive_platform);
        self.arrival = t.arrive;
        self.mouse = (mouse.1, mouse.0);
        self.mouse_before = self.mouse;
        self.robot.lives = lives;
    }

    /// CODE 4 0x2d9c with the level number set (`-0x1648`): Sammy's build
    /// takes the level before from `-0x8c4`.
    fn sammy_build(&mut self, number: i16) {
        let script = self.scripts[(number - 1) as usize].clone();
        let previous = self.previous_level;
        let mut rng = self.rng.clone();
        self.level.build(&script, previous, &mut rng);
        self.rng = rng;
    }

    /// CODE 1 0x6178(teleporter, platform, flag): the robot appears under
    /// teleporter `t` on platform `p` (Quagmire's seg1:0x5530; Sammy also
    /// clears +2).
    pub(crate) fn sammy_place(&mut self, t: i16, p: i16) {
        let dome = self.level.teleporters[t as usize].rect;
        self.scratch = dome;
        self.level.teleporters[t as usize].used = true;
        let y = self.level.platforms[p as usize].y;
        let r = &mut self.robot;
        r.platform = p;
        r.state = 1;
        r.sub = 1;
        r.sammy.b2 = false;
        r.rect = Rect::set(dome.left + 6, y, dome.left + 18, y);
        r.old_rect = r.rect;
        r.mode = 1;
        self.set_mode_flags();
        self.robot.facing_right = self.robot.rect.right < 250;
    }
}

impl Game {
    /// CODE 2 0x647c (Quagmire's seg2:0x391a, grown): has the robot landed?
    /// First, while it jumps up with the hook out (`b4`, not hooked `b5`,
    /// `w14` 6..19), a wire its head meets hooks it (sound 455); else a
    /// platform (not over a trap door), else the top of a wall, else a
    /// mover puts it on top. True when it landed or hooked.
    pub(crate) fn landing_sammy(&mut self) -> bool {
        let mut landed = false;
        let mut hooked = false;
        let s = self.robot.sammy.clone();
        if s.w14 < 20 && !s.b5 && s.b4 && s.w14 > 5 {
            for i in 1..=6 {
                let w = self.level.wires[i];
                if !w.active {
                    continue;
                }
                self.scratch = Rect::set(w.from, w.y, w.to, w.y + 3);
                let (r, old, reach) = (self.robot.rect, self.robot.old_rect, self.robot.sammy.w14);
                // the hook's tip now and last frame (`-0x26fa`, `-0x26f2`)
                let tip = Rect::set(r.left, r.top - reach + 4, r.right, r.top - reach + 7);
                let tip_before = Rect::set(old.left, old.top - reach + 4, old.right, old.top - reach + 7);
                self.scratch2 = tip;
                self.scratch3 = tip_before;
                if self.scratch.top <= tip.top && tip_before.top <= self.scratch.top && r.right < w.to && w.from < r.left {
                    hooked = true;
                    self.robot.sammy.b5 = true;
                    self.sound(455, 6);
                    let rr = &mut self.robot.rect;
                    let height = rr.bottom - rr.top;
                    rr.top = w.y + 6;
                    rr.bottom = height + rr.top;
                    self.robot.sammy.w14 = 11;
                    self.robot.platform = i as i16;
                    self.wire_hooked = 1;
                    landed = true;
                }
            }
        }
        if !landed {
            for i in 1..=10 {
                let p = self.level.platforms[i];
                if !p.active {
                    continue;
                }
                if self.lands_on(Rect::set(p.x1, p.y, p.x2, p.y + 5), i) {
                    self.robot.mode_flags[1] = true;
                    self.robot.sammy.b2 = false;
                    landed = true;
                    self.robot.platform = i as i16;
                    self.robot.rect.bottom = p.y;
                    self.robot.rect.top = p.y - 44;
                }
            }
        }
        if !landed {
            for i in 1..=10 {
                let w = self.level.walls[i];
                if !w.active {
                    continue;
                }
                let top = w.ends[0];
                // the trap doors looked up are platform i's (the wall's own
                // number in the platforms' table)
                if self.lands_on(Rect::set(top.from, top.at, top.to, top.at + 5), i) {
                    self.robot.sammy.b2 = true;
                    landed = true;
                    self.robot.platform = i as i16;
                    self.robot.rect.bottom = top.at;
                    self.robot.rect.top = top.at - 44;
                    // an enemy of kind 17 on this wall (+0xc) gets its
                    // counter (+8) set to 500
                    for e in &mut self.level.enemies[1..=7] {
                        if e.active && e.kind == 17 && e.p12 == i as i16 {
                            e.sub = 500;
                        }
                    }
                }
            }
        }
        if !landed {
            for i in 1..=5 {
                let m = self.level.movers[i];
                if !m.active {
                    continue;
                }
                let mut s = Rect::set(m.rect2.left, m.rect2.top, m.rect2.right, m.rect2.top + 4);
                if m.horizontal {
                    s.left += m.speed;
                    s.right += m.speed;
                    if m.speed < 1 {
                        s.left -= m.speed;
                        s.right -= 1;
                    } else {
                        s.left += 1;
                        s.right -= m.speed;
                    }
                }
                self.scratch = s;
                let r = self.robot.rect;
                let feet = Rect::set(r.left + 2, r.bottom - 8, r.right - 2, r.bottom);
                self.scratch3 = r;
                self.scratch2 = feet;
                if s.top <= r.bottom + 1 && self.robot.old_rect.bottom - 1 < s.top && feet.left < s.right && s.left < feet.right {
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
        }
        // hooked counts as landed (the caller's sub-state 11), but +0x14
        // keeps its 11
        if landed && !hooked && self.robot.sammy.w14 < 20 {
            self.robot.sammy.w14 += 20;
        }
        landed
    }

    /// The test of CODE 2 0x647c for a platform or a wall's top `s`: the
    /// robot's feet (`-0x26fa`, narrowed by CODE 2 0x5b7c) over it, its
    /// bottom reaching it from above, and no trap door of platform `i`
    /// opening under it (CODE 2 0x5c6c).
    fn lands_on(&mut self, s: Rect, i: usize) -> bool {
        self.scratch = s;
        let r = self.robot.rect;
        let mut feet = Rect::set(r.left + 2, r.bottom - 8, r.right - 2, r.bottom);
        self.feet_for_landing(&mut feet);
        self.scratch2 = feet;
        let over = feet.left < s.right && s.left < feet.right;
        over && s.top <= r.bottom && self.robot.old_rect.bottom < s.top && !self.trap_doors(i as i16, r)
    }
}

impl Game {
    /// One pass of Sammy's main loop (CODE 5 0x6b5e) after the input,
    /// while playing: like Quagmire's, with the sequence counter `-0x16a`
    /// choosing what runs.
    pub(crate) fn sammy_frame(&mut self, input: &Input) {
        self.status_bar(true);
        // CODE 3 0xa3c: the sprite queue (18 slots) cleared
        self.sprites.clear();
        if self.robot.state == 13 && self.robot.dying {
            self.robot.state = 15;
        }
        self.death_check();
        if self.sequence < 10 {
            self.robot_frame();
        } else if self.sequence < 16 {
            self.robot_to_middle();
        }
        if !self.playing {
            return;
        }
        self.movers();
        self.enemies();
        if self.sequence < 16 {
            self.robot_sprite_sammy();
        }
        // CODE 3 0x195c: the movers into the sprite queue; rect = rect2
        for k in 1..=5 {
            let m = self.level.movers[k];
            if m.active {
                self.sprites.push(Sprite { sheet: Sheet::Mover, source: m.source, dest: m.rect2, old: m.rect, id: 10 + k as u16 });
                self.level.movers[k].rect = m.rect2;
            }
        }
        self.enemy_sprites();
        self.sammy_shots_hit();
        if self.sequence > 16 {
            self.ending(input);
        }
        self.sammy_shots_fly();
        self.lock_buttons();
        self.aim(input);
    }

    /// CODE 7 0x3780 (in place of the robot's frame while `sequence` is
    /// 10-15, the wizard's last stand in level 100): the robot, 12 x 44 in
    /// its picture (78, 49), facing left, drifts 1 px a frame to (320, 300):
    /// its bottom to 300, its left down to 320 but up only while its
    /// *bottom* is below 320 (the original tests the bottom twice, so it
    /// may swing between 320 and 321); there it sets `sequence` to 15.
    fn robot_to_middle(&mut self) {
        let r = &mut self.robot;
        r.source = Rect::set(78, 49, 90, 93);
        r.rect.right = r.rect.left + 12;
        r.rect.bottom = r.rect.top + 44;
        r.facing_right = false;
        if self.sequence == 15 {
            return;
        }
        if r.rect.bottom > 300 {
            grow(&mut r.rect, 0, -1, 0, -1);
        } else if r.rect.bottom < 300 {
            grow(&mut r.rect, 0, 1, 0, 1);
        }
        if r.rect.left > 320 {
            grow(&mut r.rect, -1, 0, -1, 0);
        } else if r.rect.bottom < 320 {
            grow(&mut r.rect, 1, 0, 1, 0);
        }
        if r.rect.bottom == 300 && r.rect.left == 320 {
            self.sequence = 15;
        }
    }

    /// CODE 6 0x40fe (in the robot's frame): with the hook out (+4) and
    /// not hooked (+5), +0x14 counts up to 11 and holds; set to 20 and more
    /// (landed), it counts down to 20, which takes the hook in. Hooked,
    /// the robot hangs 5 px under its wire.
    pub(crate) fn hook(&mut self) {
        let s = &mut self.robot.sammy;
        if s.b4 && !s.b5 {
            if s.w14 < 20 {
                s.w14 += 1;
                if s.w14 > 11 {
                    s.w14 = 11;
                }
            } else {
                s.w14 -= 1;
                if s.w14 == 20 {
                    s.b4 = false;
                    // CODE 1 0x6134(old rect, 0, -1, 0, 0): its top 1 px up
                    self.robot.old_rect.top -= 1;
                }
            }
        } else if s.b5 {
            let y = self.level.wires[self.robot.platform as usize].y;
            let r = &mut self.robot.rect;
            let top = r.top;
            r.top = y + 5;
            r.bottom = r.bottom - top + r.top;
        }
    }

    /// CODE 6 0x6fa2: walls push the robot out (Quagmire's seg2:0x78c2, but
    /// by the side it meets, with its feet narrowed as for landing); flying
    /// (+0xa), the platforms' end pieces, the trap doors' edges and the
    /// movers' ends too (CODE 6 0x6eea).
    pub(crate) fn walls_sammy(&mut self) {
        if !self.playing || self.robot.mode == 5 {
            return;
        }
        for i in 1..=10 {
            let w = self.level.walls[i];
            if !w.active {
                continue;
            }
            let mut body = self.robot.rect;
            self.feet_for_landing(&mut body);
            self.scratch3 = body;
            self.scratch = Rect::set(w.x, w.y1, w.x + 8, w.y2);
            let wall = self.scratch;
            let met = crate::input::sect(body, wall);
            self.scratch2 = if met { intersection(body, wall) } else { Rect::default() };
            if met && (self.robot.state != 5 || self.robot.sub > 5) {
                self.push_out(body, wall);
            }
        }
        if !self.robot.sammy.ba {
            return;
        }
        for i in 1..=10 {
            let p = self.level.platforms[i];
            if !p.active {
                continue;
            }
            for e in p.ends {
                self.edge(e.from, e.to, e.at);
            }
            for k in 0..3 {
                let x = [p.f8, p.f10, p.f12][k];
                self.edge(p.y, p.y + 10, x - 13);
                self.edge(p.y, p.y + 10, x + 30 - 5);
            }
        }
        for i in 1..=5 {
            let m = self.level.movers[i];
            if !m.active {
                continue;
            }
            let from = if m.horizontal { m.rect2.top } else { m.rect2.top + 1 };
            let shift = if m.horizontal { m.speed } else { 0 };
            self.edge(from, m.rect2.bottom, m.rect2.left + shift);
            self.edge(from, m.rect2.bottom, m.rect2.right - 8 + shift);
        }
    }

    /// CODE 6 0x6eea: an upright piece 6 px wide at x `at` + 1, from y
    /// `from` to `to` + 3, pushes the flying robot out sideways.
    fn edge(&mut self, from: i16, to: i16, at: i16) {
        let mut body = self.robot.rect;
        self.feet_for_landing(&mut body);
        self.scratch3 = body;
        self.scratch = Rect::set(at + 1, from, at + 7, to + 3);
        let piece = self.scratch;
        let met = crate::input::sect(body, piece);
        self.scratch2 = if met { intersection(body, piece) } else { Rect::default() };
        if met {
            if body.right > piece.right {
                let d = piece.right - body.left;
                self.robot.rect.left += d;
                self.robot.rect.right += d;
            } else if body.left < piece.left {
                let d = piece.left - body.right;
                self.robot.rect.left += d;
                self.robot.rect.right += d;
            }
        }
    }

    /// The push of CODE 6 0x6fa2 for a wall met: out to its right side
    /// when the robot reaches past it, else out to its left side.
    fn push_out(&mut self, body: Rect, wall: Rect) {
        let d = if body.right > wall.right { wall.right - body.left } else { wall.left - body.right };
        self.robot.rect.left += d;
        self.robot.rect.right += d;
    }

    /// CODE 3 0x1132: the robot into the sprite queue (facing left its
    /// source mirrored in the 397 px sheet, CODE 3 0x104c), blinking while
    /// invincible (+0x12, the time +0x10: energy lost is given back), then
    /// the hook (+4) and the helicopter (+0xa flying, +0xb starting, +0xc
    /// its step, +0xe 10 when out of fuel) with their pictures (CODE 3
    /// 0x1362, 0x1082, 0x170c).
    pub(crate) fn robot_sprite_sammy(&mut self) {
        let right = self.robot.facing_right;
        if !right {
            let r = &mut self.robot;
            let w = r.source.right - r.source.left;
            r.source.left = 397 - r.source.right;
            r.source.right = r.source.left + w;
        }
        let r = self.robot.clone();
        let sheet = if right { Sheet::RobotRight } else { Sheet::RobotLeft };
        if !r.sammy.b12 {
            self.sprites.push(Sprite { sheet, source: r.source, dest: r.rect, old: r.old_rect, id: 0 });
        } else {
            let t = r.sammy.w10;
            // every third frame the ordinary picture, else the blinking one
            let blink = !(t % 3 == 0 && t < 46);
            let sheet = if blink { Sheet::RobotInvincible(right) } else { sheet };
            self.sprites.push(Sprite { sheet, source: r.source, dest: r.rect, old: r.old_rect, id: 0 });
            let s = &mut self.robot.sammy;
            if !matches!(r.state, 55 | 60 | 50) {
                s.w10 -= 1;
            }
            if (s.w10 + 5) % 16 == 0 && s.w10 < 50 {
                self.sound(434, 9);
            }
            if self.robot.sammy.w10 > 999 {
                self.status_bar(false);
                self.robot.sammy.w10 -= 1000;
            }
            let rr = &mut self.robot;
            if rr.sammy.w10 < 1 {
                rr.sammy.b12 = false;
                rr.sammy.w10 = -5;
            }
            if rr.energy < rr.energy_shown {
                rr.energy = rr.energy_shown;
            }
        }
        self.robot.old_rect = self.robot.rect;
        if self.robot.sammy.b4 {
            self.hook_sprite();
        }
        let s = self.robot.sammy.clone();
        if !s.ba {
            if s.bb {
                // starting or landing the helicopter: the rotor rising out
                // of the head, its step +0xc
                self.rotor_rising_sprite();
                if s.wc == 1 {
                    self.sound(447, 2);
                }
                if s.wc == 16 {
                    self.sound(439, 2);
                }
                let s = &mut self.robot.sammy;
                if s.wc < 10 {
                    s.wc += 1;
                } else {
                    s.wc -= 1;
                }
                if s.wc == 7 {
                    s.ba = true;
                    s.wc = 20;
                } else if s.wc == 10 {
                    // landed: the rotor's place put back in the window
                    let r = self.rotor_rect;
                    self.stamps.push(Stamp::Copy { from: Source::Offscreen, to: Surface::Window, src: r, dst: r });
                    let s = &mut self.robot.sammy;
                    s.bb = false;
                    s.wc = 0;
                }
            }
        } else {
            // flying: the rotor's steps 20..29 in turn (CODE 3 0x1082:
            // the step's picture, the next step)
            if (20..=29).contains(&self.robot.sammy.wc) {
                self.rotor_sprite();
            }
            let s = &mut self.robot.sammy;
            if s.wc == 25 {
                s.fuel -= 2;
                self.sound(460, 2);
            }
            let s = &self.robot.sammy;
            if s.wc == 28 && s.fuel < 14 {
                self.sound(436, 2);
            }
            if self.robot.sammy.fuel < 1 {
                self.robot.sammy.we = 10;
            }
            let rr = &mut self.robot;
            if rr.state == 30 || (rr.sammy.we == 10 && rr.sammy.wc == 21) {
                // out of fuel (or disintegrating): it falls
                rr.sammy.ba = false;
                rr.sammy.wc = 17;
                if rr.facing_right {
                    rr.rect.right = rr.rect.left + 12;
                } else {
                    rr.rect.left = rr.rect.right - 12;
                }
                rr.rect.top -= 1;
                rr.rect.bottom -= 1;
                rr.state = 10;
                rr.sub = 1;
            }
        }
    }
}

impl Game {
    /// CODE 3 0x1362: the hook out (+4), its reach (+0x14, less 20 coming
    /// in, at most 11) as a picture 5 px wide over the head (narrowed as
    /// the feet) at the side it faces; nothing in state 30 or below the
    /// window, 1 px towards the back in states 40 and 41. Its old rect is
    /// `-0x3f0`.
    fn hook_sprite(&mut self) {
        let mut reach = self.robot.sammy.w14;
        if reach >= 20 {
            reach -= 20;
        }
        let reach = reach.min(11);
        let mut source = Rect::set(0, 0, 5, reach);
        let mut head = self.robot.rect;
        self.feet_for_landing(&mut head);
        let right = self.robot.facing_right;
        let mut dest = if right {
            Rect::set(head.right - 9, head.top - reach, head.right - 3, head.top)
        } else {
            Rect::set(head.left + 3, head.top - reach, head.left + 9, head.top)
        };
        if self.robot.state == 30 || self.robot.rect.top > 480 {
            dest = Rect::set(dest.left, dest.top, dest.left, dest.top);
            source = Rect::set(source.left, source.top, source.left, source.top);
        }
        if matches!(self.robot.state, 40 | 41) {
            let d = if right { -1 } else { 1 };
            dest.left += d;
            dest.right += d;
        }
        self.sprites.push(Sprite { sheet: Sheet::Hook, source, dest, old: self.hook_rect, id: 1 });
        self.hook_rect = dest;
    }

    /// CODE 3 0x1082 (from CODE 3 0x14a4): flying, the rotor's picture of
    /// step +0xc (20..29) centred 6 px over the head (narrowed as the
    /// feet), and the next step. Its old rect is `-0x178`.
    fn rotor_sprite(&mut self) {
        // per step: the next step, the source (left, top, right, bottom)
        // in sheet 186, its width
        const STEPS: [(i16, [i16; 4], i16); 10] = [
            (21, [16, 32, 25, 39], 9),
            (22, [0, 32, 15, 39], 15),
            (23, [0, 24, 21, 31], 21),
            (24, [0, 16, 25, 23], 25),
            (25, [0, 8, 29, 15], 29),
            (26, [0, 0, 33, 7], 33),
            (27, [0, 40, 29, 47], 29),
            (28, [4, 48, 29, 55], 25),
            (29, [8, 56, 29, 63], 21),
            (20, [14, 64, 29, 71], 15),
        ];
        let (next, [left, top, right, bottom], width) = STEPS[(self.robot.sammy.wc - 20) as usize];
        self.robot.sammy.wc = next;
        let mut head = self.robot.rect;
        self.feet_for_landing(&mut head);
        let x = head.left - (width - (head.right - head.left)) / 2;
        let dest = Rect::set(x, head.top - 6, x + width, head.top + 1);
        let source = Rect::set(left, top, right, bottom);
        self.sprites.push(Sprite { sheet: Sheet::Rotor, source, dest, old: self.rotor_rect, id: 2 });
        self.rotor_rect = dest;
    }

    /// CODE 3 0x170c: starting (+0xc 1..6) or landing (17..11), the rotor
    /// rising out of the head (or sinking into it), `step` px of sheet
    /// 186's (16, 32, 25) at the head's left + 1. Step 1 sets the old rect
    /// to the head's top line; step 11 and state 30 draw nothing.
    fn rotor_rising_sprite(&mut self) {
        let mut step = self.robot.sammy.wc;
        if step > 10 {
            step -= 10;
        }
        let mut source = Rect::set(16, 32, 25, 32 + step);
        let mut head = self.robot.rect;
        self.feet_for_landing(&mut head);
        let mut dest = Rect::set(head.left + 1, head.top - step, head.left + 10, head.top);
        if self.robot.sammy.wc == 1 {
            self.rotor_rect = Rect::set(head.left, head.top, head.right, head.top);
        }
        if self.robot.sammy.wc == 11 {
            let r = self.rotor_rect;
            dest = Rect::set(r.left, r.top, r.left, r.top);
        }
        if self.robot.state == 30 {
            dest = Rect::set(dest.left, dest.top, dest.left, dest.top);
            source = Rect::set(source.left, source.top, source.left, source.top);
        }
        self.sprites.push(Sprite { sheet: Sheet::Rotor, source, dest, old: self.rotor_rect, id: 2 });
        self.rotor_rect = dest;
    }
}

/// QuickDraw `SectRect`'s result for overlapping rects.
fn intersection(a: Rect, b: Rect) -> Rect {
    Rect::set(a.left.max(b.left), a.top.max(b.top), a.right.min(b.right), a.bottom.min(b.bottom))
}
