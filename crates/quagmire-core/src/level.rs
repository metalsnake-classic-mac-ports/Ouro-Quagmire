//! Levels: the scripts the original's level builder runs (seg5:0) and the
//! tables they fill.
//!
//! In the original a level is code: per world a few globals, per level its
//! name and calls of seven builder routines with constant arguments (once
//! a random choice between two lists of calls). The extract tool reads
//! those calls out of the code ([`Script`]); [`Level::build`] does what
//! the builders do. Sammy the Cyclebot's levels ([`Title::Sammy`]) have
//! four more builders, and a few of them loops and computed arguments
//! ([`Value`], the further [`Step`]s). Table indices start at 1, as in the original; index 0
//! is unused.

use crate::random::Random;
use crate::rect::Rect;

/// Which game of the engine: Quagmire (1993) or its sequel Sammy the
/// Cyclebot, built from the same code (NOTES-Sammy.md). What the two share
/// is written once; where they differ, the title decides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Title {
    #[default]
    Quagmire,
    Sammy,
}

/// The builder routines the level scripts call. Addresses in the comments
/// are Quagmire's (seg5); Sammy's are in [`Builder::address`].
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
    /// (Sammy: and a byte)
    Teleporter,
    /// Sammy only (CODE 5 0x31ae): i, y, from x, to x
    Wire,
    /// Sammy only (CODE 5 0x31e2): i, picture (1-3), number, platform, x
    Note,
    /// Sammy only (CODE 5 0x297e): ten words (NOTES-Sammy.md)
    Lock,
    /// Sammy only (CODE 5 0x2924): count, range - the lock's combination,
    /// `count` numbers of 1..range
    Combination,
}

impl Builder {
    pub const ALL: [Builder; 11] = [
        Builder::Platform,
        Builder::Mover,
        Builder::Wall,
        Builder::Item,
        Builder::Ladder,
        Builder::Enemy,
        Builder::Teleporter,
        Builder::Wire,
        Builder::Note,
        Builder::Lock,
        Builder::Combination,
    ];

    /// The routine's offset in the title's CODE 5 (`None`: the title has
    /// no such builder).
    pub fn address(self, title: Title) -> Option<u16> {
        Some(match (title, self) {
            (Title::Quagmire, Builder::Platform) => 0x496e,
            (Title::Quagmire, Builder::Mover) => 0x49ca,
            (Title::Quagmire, Builder::Wall) => 0x4a14,
            (Title::Quagmire, Builder::Item) => 0x4ac0,
            (Title::Quagmire, Builder::Ladder) => 0x4b84,
            (Title::Quagmire, Builder::Enemy) => 0x4c28,
            (Title::Quagmire, Builder::Teleporter) => 0x4ea2,
            (Title::Quagmire, _) => return None,
            (Title::Sammy, Builder::Platform) => 0x2888,
            (Title::Sammy, Builder::Combination) => 0x2924,
            (Title::Sammy, Builder::Lock) => 0x297e,
            (Title::Sammy, Builder::Mover) => 0x2a58,
            (Title::Sammy, Builder::Wall) => 0x2aa8,
            (Title::Sammy, Builder::Item) => 0x2bce,
            (Title::Sammy, Builder::Ladder) => 0x2cdc,
            (Title::Sammy, Builder::Enemy) => 0x2d80,
            (Title::Sammy, Builder::Teleporter) => 0x3122,
            (Title::Sammy, Builder::Wire) => 0x31ae,
            (Title::Sammy, Builder::Note) => 0x31e2,
        })
    }

    /// Number of arguments in the title (0: the title has no such builder).
    pub fn arity(self, title: Title) -> usize {
        match (title, self) {
            (_, Builder::Platform | Builder::Enemy) => 8,
            (Title::Quagmire, Builder::Mover) => 7,
            (Title::Sammy, Builder::Mover) => 8,
            (Title::Quagmire, Builder::Teleporter) => 6,
            (Title::Sammy, Builder::Teleporter) => 7,
            (_, Builder::Wall) => 5,
            (_, Builder::Item | Builder::Ladder) => 4,
            (Title::Quagmire, _) => 0,
            (Title::Sammy, Builder::Wire) => 4,
            (Title::Sammy, Builder::Note) => 5,
            (Title::Sammy, Builder::Lock) => 10,
            (Title::Sammy, Builder::Combination) => 2,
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
            Builder::Wire => "wire",
            Builder::Note => "note",
            Builder::Lock => "lock",
            Builder::Combination => "combination",
        }
    }

    pub fn from_name(s: &str) -> Option<Builder> {
        Builder::ALL.into_iter().find(|b| b.name() == s)
    }

    pub fn from_address(title: Title, a: u16) -> Option<Builder> {
        Builder::ALL.into_iter().find(|b| b.address(title) == Some(a))
    }
}

/// One builder call; byte arguments (Pascal `BOOLEAN`/`CHAR`) hold their value.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Call {
    pub builder: Builder,
    pub args: Vec<i16>,
}

/// A value a script computes when it runs (Sammy's levels with a lock:
/// what they hold depends on the lock's random combination).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Value {
    Const(i16),
    /// A script variable (the original's registers d4-d7 and one global).
    Var(u8),
    /// Entry n (1..8) of the lock's combination.
    Combination(Box<Value>),
    /// The left end (x1) of platform n.
    PlatformLeft(Box<Value>),
    /// `rand(n)`, drawn when the value is taken.
    Rand(i16),
    Sum(Box<Value>, Box<Value>),
}

/// Script variables: 0-7 the registers d0-d7 (the scripts use d4-d7), 8
/// Sammy's global -0x5ca.
pub const VARIABLES: usize = 9;

/// A step of a level script.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Step {
    Call(Call),
    /// `if rand(n) = value then … else …` (level 48).
    Random { n: i16, value: i16, then: Vec<Step>, otherwise: Vec<Step> },
    /// A builder call with computed arguments (taken left to right).
    Build { builder: Builder, args: Vec<Value> },
    /// variable := value
    Set { var: u8, value: Value },
    /// `for var := from to to do …`: `to` is taken once, before the loop.
    For { var: u8, from: Value, to: Value, body: Vec<Step> },
    /// `if left = right then … else …`
    IfEqual { left: Value, right: Value, then: Vec<Step>, otherwise: Vec<Step> },
    /// Enemy n is taken out again (its "in use" flag cleared).
    RemoveEnemy(Value),
    /// The lock's combination (and what was entered of it) forgotten: all
    /// eight entries 0, so the next level with a lock draws a new one.
    ClearCombination,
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
    /// Sammy's `-0x1644` (129-138 by world; what it selects is to find).
    #[serde(default)]
    pub scenery: i16,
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
    /// Which game's rules the build follows.
    #[serde(default)]
    pub title: Title,
    /// Sammy: the lock's combination (`-0x1618 + 2 i`, i 1..8). It stays
    /// over the level's builds: a script draws it only while it is 0.
    #[serde(default)]
    pub combination: [i16; 9],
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
        let mut vars = [0i16; VARIABLES];
        self.run(&script.steps, previous, rng, &mut vars, &mut made);
        made
    }

    fn run(&mut self, steps: &[Step], previous: i16, rng: &mut Random, vars: &mut [i16; VARIABLES], made: &mut Vec<Call>) {
        for s in steps {
            match s {
                Step::Call(c) => {
                    self.call(c, previous, rng);
                    made.push(c.clone());
                }
                Step::Random { n, value, then, otherwise } => {
                    let branch = if rng.rand(*n) == *value { then } else { otherwise };
                    self.run(branch, previous, rng, vars, made);
                }
                Step::Build { builder, args } => {
                    let args = args.iter().map(|a| self.value(a, vars, rng)).collect();
                    let c = Call { builder: *builder, args };
                    self.call(&c, previous, rng);
                    made.push(c);
                }
                Step::Set { var, value } => vars[*var as usize] = self.value(value, vars, rng),
                Step::For { var, from, to, body } => {
                    let last = self.value(to, vars, rng);
                    vars[*var as usize] = self.value(from, vars, rng);
                    while vars[*var as usize] <= last {
                        self.run(body, previous, rng, vars, made);
                        vars[*var as usize] += 1;
                    }
                }
                Step::IfEqual { left, right, then, otherwise } => {
                    let branch = if self.value(left, vars, rng) == self.value(right, vars, rng) { then } else { otherwise };
                    self.run(branch, previous, rng, vars, made);
                }
                Step::RemoveEnemy(n) => {
                    let n = self.value(n, vars, rng);
                    if let Some(e) = self.enemies.get_mut(n as usize) {
                        e.active = false;
                    }
                }
                Step::ClearCombination => self.combination = [0; 9],
            }
        }
    }

    /// What a script value is now.
    fn value(&self, v: &Value, vars: &[i16; VARIABLES], rng: &mut Random) -> i16 {
        match v {
            Value::Const(c) => *c,
            Value::Var(k) => vars[*k as usize],
            Value::Combination(n) => {
                let n = self.value(n, vars, rng);
                self.combination.get(n as usize).copied().unwrap_or(0)
            }
            Value::PlatformLeft(n) => {
                let n = self.value(n, vars, rng);
                self.platforms.get(n as usize).map_or(0, |p| p.x1)
            }
            Value::Rand(n) => rng.rand(*n),
            Value::Sum(a, b) => {
                let a = self.value(a, vars, rng);
                a.wrapping_add(self.value(b, vars, rng))
            }
        }
    }

    fn platform_y(&self, i: i16) -> i16 {
        self.platforms[i as usize].y
    }

    fn call(&mut self, c: &Call, previous: i16, rng: &mut Random) {
        if self.title == Title::Sammy {
            return self.call_sammy(c, rng);
        }
        let a = &c.args;
        let i = a[0] as usize;
        match c.builder {
            // Sammy's own: Quagmire's scripts have none
            Builder::Wire | Builder::Note | Builder::Lock | Builder::Combination => {}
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

    /// Sammy's builders, as far as they are ported: what the scripts'
    /// values read (a platform's left end, the combination) and the random
    /// numbers drawn, in the original's order. The other tables (walls,
    /// items, enemies ...: NOTES-Sammy.md) are not filled yet.
    fn call_sammy(&mut self, c: &Call, rng: &mut Random) {
        let a = &c.args;
        match c.builder {
            // CODE 5 0x2888
            Builder::Platform => {
                if let Some(p) = self.platforms.get_mut(a[0] as usize) {
                    p.active = true;
                    p.x1 = a[1];
                    p.x2 = a[2];
                    p.y = a[3];
                    p.kind = a[4] as u8;
                    p.f8 = a[5];
                    p.f10 = a[6];
                    p.f12 = a[7];
                    p.flags = [0; 3];
                }
            }
            // CODE 5 0x2924(count, range): the eight entries cleared, then
            // `count` numbers of 1..range
            Builder::Combination => {
                self.combination = [0; 9];
                for n in 1..=a[0].clamp(0, 8) {
                    self.combination[n as usize] = rng.rand(a[1]);
                }
            }
            // CODE 5 0x2d80 draws rand(100) first, placed or not
            Builder::Enemy => {
                rng.rand(100);
            }
            _ => {}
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
