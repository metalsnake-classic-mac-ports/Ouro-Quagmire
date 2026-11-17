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

use crate::game::{Game, Input};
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
        crate::draw_sammy::still_parts(&mut self.level);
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
    fn sammy_place(&mut self, t: i16, p: i16) {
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
    /// mover puts it on top. True when it landed, not when it hooked.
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
        let landed = landed && !hooked;
        if landed && self.robot.sammy.w14 < 20 {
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
