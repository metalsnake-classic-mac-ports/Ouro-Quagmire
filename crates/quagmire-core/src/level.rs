//! Levels: the scripts the original's level builder runs (seg5:0) and the
//! tables they fill.
//!
//! In the original a level is code: per world a few globals, per level its
//! name and calls of seven builder routines with constant arguments (once
//! a random choice between two lists of calls). The extract tool reads
//! those calls out of the code ([`Script`]); [`Level::build`] does what
//! the builders do. Table indices start at 1, as in the original; index 0
//! is unused.

use crate::random::Random;
use crate::rect::Rect;

/// The builder routines of seg5, in the order of their addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Builder {
    /// seg5:0x496e: i, x1, x2, y, type (byte), +8, +10, +12
    Platform,
    /// seg5:0x49ca: i, position, from, to, fixed coordinate, speed, horizontal (byte)
    Mover,
    /// seg5:0x4a14: i, y1, y2, x, type (byte)
    Wall,
    /// seg5:0x4ac0: i, kind, x, platform
    Item,
    /// seg5:0x4b84: i, from platform, to platform, x
    Ladder,
    /// seg5:0x4c28: i, kind, +6, +10, x, platform (or y), flag (byte), chance
    Enemy,
    /// seg5:0x4ea2: i, x, platform, dest level, arrival teleporter, its platform
    Teleporter,
}

impl Builder {
    pub const ALL: [Builder; 7] = [
        Builder::Platform,
        Builder::Mover,
        Builder::Wall,
        Builder::Item,
        Builder::Ladder,
        Builder::Enemy,
        Builder::Teleporter,
    ];

    /// The routine's offset in CODE 5.
    pub fn address(self) -> u16 {
        match self {
            Builder::Platform => 0x496e,
            Builder::Mover => 0x49ca,
            Builder::Wall => 0x4a14,
            Builder::Item => 0x4ac0,
            Builder::Ladder => 0x4b84,
            Builder::Enemy => 0x4c28,
            Builder::Teleporter => 0x4ea2,
        }
    }

    /// Number of arguments.
    pub fn arity(self) -> usize {
        match self {
            Builder::Platform | Builder::Enemy => 8,
            Builder::Mover => 7,
            Builder::Teleporter => 6,
            Builder::Wall => 5,
            Builder::Item | Builder::Ladder => 4,
        }
    }

    /// The name used in the level text format.
    pub fn name(self) -> &'static str {
        match self {
            Builder::Platform => "platform",
            Builder::Mover => "mover",
            Builder::Wall => "wall",
            Builder::Item => "item",
            Builder::Ladder => "ladder",
            Builder::Enemy => "enemy",
            Builder::Teleporter => "teleporter",
        }
    }

    pub fn from_name(s: &str) -> Option<Builder> {
        Builder::ALL.into_iter().find(|b| b.name() == s)
    }

    pub fn from_address(a: u16) -> Option<Builder> {
        Builder::ALL.into_iter().find(|b| b.address() == a)
    }
}

/// One builder call; byte arguments (Pascal `BOOLEAN`/`CHAR`) hold their value.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Call {
    pub builder: Builder,
    pub args: Vec<i16>,
}

/// A step of a level script.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Step {
    Call(Call),
    /// `if rand(n) = value then … else …` (level 48).
    Random { n: i16, value: i16, then: Vec<Step>, otherwise: Vec<Step> },
}

/// What the first switch of seg5:0 sets per world.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct World {
    /// `-0xc7a`: the background `ppat`.
    pub pattern: i16,
    /// The platform set's PICT id (returned through the VAR argument).
    pub set: i16,
    /// `-0x650`: the name box's frame colour (a QuickDraw colour constant).
    pub frame_color: i32,
}

/// A level as the original's code describes it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Script {
    pub number: i16,
    pub name: String,
    pub world: World,
    pub steps: Vec<Step>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Platform {
    /// +0
    pub active: bool,
    /// +1: 1 red/yellow, 0 green (row of the set sheet)
    pub kind: u8,
    /// +2, +4, +6
    pub x1: i16,
    pub x2: i16,
    pub y: i16,
    /// +8, +10, +12 (meaning not known yet)
    pub f8: i16,
    pub f10: i16,
    pub f12: i16,
    /// +14, +15, +16 (cleared by the builder)
    pub flags: [u8; 3],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Teleporter {
    /// +0: set when the robot comes out of it
    pub used: bool,
    /// +1
    pub active: bool,
    /// +2: the level it leads to (0: none, ends the game)
    pub dest: i16,
    /// +4, +6: the teleporter and platform the robot arrives at there
    pub arrive: i16,
    pub arrive_platform: i16,
    /// +8
    pub platform: i16,
    /// +10: the dome
    pub rect: Rect,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Enemy {
    /// +0
    pub active: bool,
    /// +1
    pub flag: u8,
    /// +2
    pub visible: bool,
    /// +4
    pub kind: i16,
    /// +6
    pub p6: i16,
    /// +8: sub-state / animation counter
    pub sub: i16,
    /// +10
    pub p10: i16,
    /// +12
    pub p12: i16,
    /// +14
    pub rect: Rect,
    /// +22
    pub old_rect: Rect,
    /// +30: source rect in the kind's sheet
    pub source: Rect,
    /// +38: a second rect - the builder puts the size rect here instead of
    /// at +14 for the bomb (11) and the slicer (13)
    pub zone: Rect,
    /// +46, +48: the slicer's speed (x, y)
    pub vx: i16,
    pub vy: i16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Item {
    /// +0
    pub active: bool,
    /// +2
    pub kind: i16,
    /// +4
    pub rect: Rect,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Wall {
    pub active: bool,
    /// +1
    pub kind: u8,
    /// +2, +4, +6
    pub y1: i16,
    pub y2: i16,
    pub x: i16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ladder {
    pub active: bool,
    /// +2, +4, +6
    pub from: i16,
    pub to: i16,
    pub x: i16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Mover {
    pub active: bool,
    /// +1
    pub horizontal: bool,
    /// +2: rect (copy of +10 after seg2:0x53e)
    pub rect: Rect,
    /// +10
    pub rect2: Rect,
    /// +18: source rect in the set sheet
    pub source: Rect,
    /// +0x1a, +0x1c: the range it moves in
    pub from: i16,
    pub to: i16,
    /// +0x1e: the coordinate that stays
    pub fixed: i16,
    /// +0x20: position along the range
    pub position: i16,
    /// +0x22
    pub speed: i16,
}

/// The level tables and the globals the builder sets.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Level {
    /// `-0xc7c`
    pub number: i16,
    /// `-0x750`
    pub name: String,
    pub world: World,
    /// `-0xc8a + 18 i`, i 1..10
    pub platforms: [Platform; 11],
    /// `-0x8dc + 18 i`, i 1..3
    pub teleporters: [Teleporter; 4],
    /// `-0xa5a + 50 i`, i 1..7
    pub enemies: [Enemy; 8],
    /// `-0xbd0 + 12 i`, i 1..6
    pub items: [Item; 7],
    /// `-0xb84 + 8 i`, i 1..10
    pub walls: [Wall; 11],
    /// `-0xb34 + 8 i`, i 1..10
    pub ladders: [Ladder; 11],
    /// `-0xb00 + 36 i`, i 1..5
    pub movers: [Mover; 6],
}

impl Level {
    /// seg1:0x55de: clear the "in use" flags before a build. Other fields
    /// keep their old values, as in the original.
    pub fn clear(&mut self) {
        for i in &mut self.items[1..=6] {
            i.active = false;
        }
        for w in &mut self.walls[1..=10] {
            w.active = false;
        }
        for p in &mut self.platforms[1..=10] {
            p.active = false;
        }
        for m in &mut self.movers[1..=5] {
            m.active = false;
        }
        for l in &mut self.ladders[1..=10] {
            l.active = false;
        }
        for t in &mut self.teleporters[1..=3] {
            t.used = false;
            t.active = false;
        }
        for e in &mut self.enemies[1..=7] {
            e.visible = false;
            e.active = false;
            e.kind = 0;
            e.p6 = 0;
            e.sub = 0;
            e.p10 = 0;
            e.rect = Rect::default();
            e.old_rect = Rect::default();
        }
    }

    /// seg5:0: build `script` into the tables. `previous` is `-0x856` (the
    /// level the robot came from): items are not placed when it equals the
    /// level number (seg5:0x4ac0). Draws `rand(100)` for every enemy and
    /// `rand(n)` for a random step, in script order. Returns the calls
    /// made, in order.
    pub fn build(&mut self, script: &Script, previous: i16, rng: &mut Random) -> Vec<Call> {
        self.number = script.number;
        self.name = script.name.clone();
        self.world = script.world;
        let mut made = Vec::new();
        self.run(&script.steps, previous, rng, &mut made);
        made
    }

    fn run(&mut self, steps: &[Step], previous: i16, rng: &mut Random, made: &mut Vec<Call>) {
        for s in steps {
            match s {
                Step::Call(c) => {
                    self.call(c, previous, rng);
                    made.push(c.clone());
                }
                Step::Random { n, value, then, otherwise } => {
                    let branch = if rng.rand(*n) == *value { then } else { otherwise };
                    self.run(branch, previous, rng, made);
                }
            }
        }
    }

    fn platform_y(&self, i: i16) -> i16 {
        self.platforms[i as usize].y
    }

    fn call(&mut self, c: &Call, previous: i16, rng: &mut Random) {
        let a = &c.args;
        let i = a[0] as usize;
        match c.builder {
            Builder::Platform => {
                let p = &mut self.platforms[i];
                p.active = true;
                p.x1 = a[1];
                p.x2 = a[2];
                p.y = a[3];
                p.f8 = a[5];
                p.f10 = a[6];
                p.f12 = a[7];
                p.flags = [0; 3];
                p.kind = a[4] as u8;
            }
            Builder::Mover => {
                let m = &mut self.movers[i];
                m.active = true;
                m.position = a[1];
                m.from = a[2];
                m.to = a[3];
                m.fixed = a[4];
                m.speed = a[5];
                m.horizontal = a[6] != 0;
            }
            Builder::Wall => {
                let w = &mut self.walls[i];
                w.active = true;
                w.y1 = a[1];
                w.y2 = a[2];
                w.x = a[3];
                w.kind = a[4] as u8;
            }
            Builder::Item => {
                // seg5:0x4ac0; the rect comes from seg5:0x4a50 (dy, w, h)
                if self.number != previous {
                    self.items[i].active = true;
                }
                let (kind, x, plat) = (a[1], a[2], a[3]);
                self.items[i].kind = kind;
                let size = match kind {
                    1 | 2 | 6..=11 => Some((-14, 5, 14)),
                    3 => Some((-6, 10, 6)),
                    4 => Some((-5, 10, 5)),
                    5 => Some((-3, 10, 3)),
                    _ => None,
                };
                if let Some((dy, w, h)) = size {
                    let y = self.platform_y(plat);
                    self.items[i].rect = Rect::set(x, y + dy, x + w, y + dy + h);
                }
            }
            Builder::Ladder => {
                let l = &mut self.ladders[i];
                l.active = true;
                l.from = a[1];
                l.to = a[2];
                l.x = a[3];
            }
            Builder::Enemy => self.enemy(a, rng),
            Builder::Teleporter => {
                let (x, plat) = (a[1], a[2]);
                let y = self.platform_y(plat);
                let t = &mut self.teleporters[i];
                t.platform = plat;
                t.active = true;
                t.dest = a[3];
                t.rect = Rect::set(x, y - 70, x + 27, y - 52);
                t.arrive = a[4];
                t.arrive_platform = a[5];
            }
        }
    }

    /// seg5:0x4c28: placed only if `rand(100) <= chance`; the rect from
    /// the kind's size (seg5:0x4bb8: x .. x + w, platform y + dy .. + h;
    /// the witch: seg5:0x4944, 33 x 37 at (x, the "platform" argument)).
    fn enemy(&mut self, a: &[i16], rng: &mut Random) {
        let (i, kind, p6, p10, x, plat, flag, chance) = (a[0] as usize, a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
        if rng.rand(100) > chance {
            return;
        }
        let y = if (1..=10).contains(&plat) { self.platform_y(plat) } else { 0 };
        let e = &mut self.enemies[i];
        e.visible = true;
        e.active = true;
        e.kind = kind;
        e.sub = 1;
        e.flag = flag as u8;
        e.p6 = p6;
        e.rect = Rect::set(x, plat, 0, 0);
        let size = match kind {
            1 => Some((-10, 19, 10)),
            2 => Some((-23, 50, 24)),
            3 => Some((-27, 31, 27)),
            4 => Some((-47, 11, 0)),
            6 => Some((-9, 0, 0)),
            7 => Some((6, 7, 9)),
            8 => Some((-3, 25, 3)),
            9 if p6 == 1 => Some((-5, 12, 5)),
            9 => Some((-5, 18, 5)),
            10 => Some((6, 17, 6)),
            11 => Some((-32, 24, 32)),
            12 => Some((-32, 18, 32)),
            13 => Some((-12, 42, 12)),
            14 => Some((-43, 13, 43)),
            _ => None,
        };
        if let Some((dy, w, h)) = size {
            let r = Rect::set(x, y + dy, x + w, y + dy + h);
            if kind == 11 || kind == 13 {
                e.zone = r;
            } else {
                e.rect = r;
            }
        } else if kind == 5 {
            e.rect.right = e.rect.left + 33;
            e.rect.bottom = e.rect.top + 37;
        }
        e.old_rect = e.rect;
        e.p10 = p10;
        e.p12 = 1;
        if kind == 2 {
            e.sub = e.p10;
        }
    }

    /// seg2:0x53e after the build: the movers' source rect in the set
    /// sheet and their 31 x 6 rect at the start position.
    pub fn prepare_movers(&mut self) {
        for m in &mut self.movers[1..=5] {
            if !m.active {
                continue;
            }
            m.source = Rect::set(19, 24, 50, 30);
            m.rect2 = if m.horizontal {
                Rect::set(m.position, m.fixed, m.position + 31, m.fixed + 6)
            } else {
                Rect::set(m.fixed, m.position, m.fixed + 31, m.position + 6)
            };
            m.rect = m.rect2;
        }
    }
}
