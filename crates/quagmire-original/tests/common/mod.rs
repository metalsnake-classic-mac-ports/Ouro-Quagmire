//! Shared by the differential tests: where the work folder is, and
//! skipping when it is missing (the original is not in the repository).

use std::path::PathBuf;

/// `re/work` of the repository.
pub fn work() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../re/work")
}

/// The file under `re/work`, or `None` (and a note) when it is missing.
pub fn work_file(rel: &str) -> Option<PathBuf> {
    let p = work().join(rel);
    if p.exists() {
        Some(p)
    } else {
        eprintln!("skipped: {} missing (run re/tools/prepare_work.sh and the emu tools)", p.display());
        None
    }
}

/// The level scripts read from the original's CODE 5.
#[allow(dead_code)]
pub fn scripts() -> Option<Vec<quagmire_core::level::Script>> {
    let app = work_file("orig/Quagmire.rsrc")?;
    let file = std::fs::read(app).unwrap();
    let res = quagmire_original::resfork::Resources::parse(&quagmire_original::resfork::fork_of(&file)).unwrap();
    let code5 = res.get(b"CODE", 5).unwrap();
    Some(quagmire_original::levels::extract(&code5[4..]).unwrap())
}

/// The story sequences read from the original's CODE 4 (and CODE 0).
#[allow(dead_code)]
pub fn movies() -> Option<Vec<quagmire_core::movie::Script>> {
    let app = work_file("orig/Quagmire.rsrc")?;
    let file = std::fs::read(app).unwrap();
    let res = quagmire_original::resfork::Resources::parse(&quagmire_original::resfork::fork_of(&file)).unwrap();
    let code4 = res.get(b"CODE", 4).unwrap();
    Some(quagmire_original::movies::extract(&code4[4..], res.get(b"CODE", 0).unwrap()).unwrap())
}

/// Sammy the Cyclebot's level scripts read from its CODE 0, 4 and 5.
#[allow(dead_code)]
pub fn sammy_scripts() -> Option<Vec<quagmire_core::level::Script>> {
    let code0 = std::fs::read(work_file("sammy/app/rsrc/CODE_0.bin")?).unwrap();
    let code4 = std::fs::read(work_file("sammy/app/code/seg04.bin")?).unwrap();
    let code5 = std::fs::read(work_file("sammy/app/code/seg05.bin")?).unwrap();
    Some(quagmire_original::sammy_levels::extract(&code0, &code4, &code5).unwrap())
}

/// A Sammy level as re/tools/sammy_levels.py builds it: from `preset`
/// (see [`before_build`]), built with Random from `seed`.
#[allow(dead_code)]
pub fn sammy_level(script: &quagmire_core::level::Script, seed: u32, preset: Preset) -> quagmire_core::level::Level {
    let (_, mut level) = before_build(preset);
    level.build(script, 0, &mut quagmire_core::random::Random::new(seed));
    level
}

/// The state a recording starts from (sammy_levels.py --preset).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Preset {
    /// A new game.
    None,
    /// A game under way: the level before left its lock and something in
    /// every field the clear touches; every level solved, the even items,
    /// walls and enemies gone, a combination drawn and partly entered.
    Game,
    /// Steps entered, no combination drawn.
    Entered,
}

/// A level as the recording has it, up to the build: (the state before
/// the clear, the level after the clear and New Game's reset). As
/// sammy_levels.py: a lock left from before (preset), the clear, the kept
/// flags of a new game, then the preset's changes.
#[allow(dead_code)]
pub fn before_build(preset: Preset) -> (quagmire_core::level::Level, quagmire_core::level::Level) {
    use quagmire_core::level::{Edge, Kept, Level, Lock, Title};
    use quagmire_core::rect::Rect;
    let mut level = Level { title: Title::Sammy, ..Level::default() };
    if preset == Preset::Game {
        // sammy_levels.py's preset_before_clear
        level.lock = Lock { active: true, mover: false, target: 1, ..Lock::default() };
        level.world.scenery = 7;
        level.wires[1..=6].iter_mut().for_each(|w| w.active = true);
        level.items[1..=12].iter_mut().for_each(|i| i.active = true);
        for n in &mut level.notes[1..=5] {
            n.active = true;
            n.p1 = 1;
        }
        let seven = Edge { active: true, from: 7, to: 7, at: 7 };
        for w in &mut level.walls[1..=10] {
            w.active = true;
            w.ends = [seven; 2];
        }
        for p in &mut level.platforms[1..=10] {
            p.active = true;
            p.ends = [seven; 2];
        }
        level.ladders[1..=10].iter_mut().for_each(|l| l.active = true);
        level.movers[1..=5].iter_mut().for_each(|m| m.active = true);
        for t in &mut level.teleporters[1..=5] {
            t.used = true;
            t.active = true;
        }
        let r = Rect::new(7, 7, 7, 7);
        for e in &mut level.enemies[1..=7] {
            e.active = true;
            e.visible = true;
            (e.kind, e.p6, e.sub, e.p10, e.p12) = (7, 7, 7, 7, 7);
            (e.rect, e.old_rect) = (r, r);
        }
    }
    let before = level.clone();
    level.clear();
    level.kept = Kept::new_game();
    match preset {
        Preset::None => {}
        Preset::Game => {
            for number in 1..=110 {
                level.kept.set_solved(number, true);
                for i in (2..=12).step_by(2) {
                    level.kept.set_item(number, i, false);
                }
                for i in (2..=10).step_by(2) {
                    level.kept.set_wall(number, i, false);
                }
                for i in (2..=7).step_by(2) {
                    level.kept.set_enemy(number, i, false);
                }
            }
            level.combination[1..=8].fill(2);
            level.entered[1..=8].fill(3);
        }
        Preset::Entered => level.entered[1..=8].fill(3),
    }
    (before, level)
}


#[derive(Default)]
#[allow(dead_code)]
pub struct Bytes(pub std::collections::BTreeMap<i32, u8>);

#[allow(dead_code)]
impl Bytes {
    pub fn byte(&mut self, at: i32, v: u8) {
        self.0.insert(at, v);
    }

    pub fn word(&mut self, at: i32, v: i16) {
        self.byte(at, (v >> 8) as u8);
        self.byte(at + 1, v as u8);
    }

    /// A QuickDraw rect: top, left, bottom, right.
    pub fn rect(&mut self, at: i32, r: quagmire_core::rect::Rect) {
        for (k, v) in [r.top, r.left, r.bottom, r.right].into_iter().enumerate() {
            self.word(at + 2 * k as i32, v);
        }
    }
}

/// The level's tables as the original lays them out at A5 (Sammy):
/// offset → byte, for every field the core keeps.
#[allow(dead_code)]
pub fn sammy_layout(level: &quagmire_core::level::Level) -> std::collections::BTreeMap<i32, u8> {
    let mut out = Bytes::default();
    let b = |v: bool| v as u8;
    out.word(-0x1648, level.number);
    out.word(-0x1646, level.world.pattern);
    out.word(-0x1644, level.world.scenery);
    let l = &level.lock;
    out.byte(-0x1642, b(l.active));
    out.byte(-0x1641, l.p1641);
    out.byte(-0x1640, b(l.mover));
    out.word(-0x163e, l.steps_count);
    out.word(-0x163c, l.p163c);
    out.word(-0x163a, l.p163a);
    out.word(-0x1638, l.p1638);
    out.word(-0x1636, l.p1636);
    out.word(-0x1634, l.target);
    out.word(-0x1632, l.p1632);
    for i in 1..=8 {
        out.word(-0x1632 + 2 * i, level.entered[i as usize]);
        out.word(-0x1618 + 2 * i, level.combination[i as usize]);
    }
    for (k, &step) in l.steps.iter().enumerate() {
        out.word(-0x1620 + 2 * k as i32, step);
    }
    for i in 1..=6 {
        let (w, at) = (&level.wires[i as usize], -0x1680 + 8 * i);
        out.byte(at, b(w.active));
        out.word(at + 2, w.from);
        out.word(at + 4, w.to);
        out.word(at + 6, w.y);
    }
    for i in 1..=10 {
        let (p, at) = (&level.platforms[i as usize], -0x1600 + 34 * i);
        out.byte(at, b(p.active));
        out.byte(at + 1, p.kind);
        for (k, v) in [p.x1, p.x2, p.y, p.f8, p.f10, p.f12].into_iter().enumerate() {
            out.word(at + 2 + 2 * k as i32, v);
        }
        for (k, &f) in p.flags.iter().enumerate() {
            out.byte(at + 14 + k as i32, f);
        }
        for (e, off) in p.ends.iter().zip([0x12, 0x1a]) {
            out.byte(at + off, b(e.active));
            out.word(at + off + 2, e.from);
            out.word(at + off + 4, e.to);
            out.word(at + off + 6, e.at);
        }
    }
    for i in 1..=12 {
        let (it, at) = (&level.items[i as usize], -0x1496 + 12 * i);
        out.byte(at, b(it.active));
        out.word(at + 2, it.kind);
        out.rect(at + 4, it.rect);
    }
    for i in 1..=10 {
        let (w, at) = (&level.walls[i as usize], -0x1446 + 76 * i);
        out.byte(at, b(w.active));
        out.byte(at + 1, w.kind);
        out.word(at + 2, w.y1);
        out.word(at + 4, w.y2);
        out.word(at + 6, w.x);
        for (e, off) in w.ends.iter().zip([0x8, 0x2a]) {
            out.byte(at + off, b(e.active));
            out.word(at + off + 2, e.from);
            out.word(at + off + 4, e.to);
            out.word(at + off + 6, e.at);
        }
    }
    for i in 1..=10 {
        let (d, at) = (&level.ladders[i as usize], -0x110a + 8 * i);
        out.byte(at, b(d.active));
        out.word(at + 2, d.from);
        out.word(at + 4, d.to);
        out.word(at + 6, d.x);
    }
    for i in 1..=5 {
        let (m, at) = (&level.movers[i as usize], -0x10d8 + 38 * i);
        out.byte(at, b(m.active));
        out.byte(at + 1, b(m.horizontal));
        for (k, v) in [m.from, m.to, m.fixed, m.position, m.speed].into_iter().enumerate() {
            out.word(at + 0x1a + 2 * k as i32, v);
        }
        out.byte(at + 0x24, m.p24);
    }
    for i in 1..=7 {
        let (e, at) = (&level.enemies[i as usize], -0x1028 + 52 * i);
        out.byte(at, b(e.active));
        out.byte(at + 1, e.flag);
        out.byte(at + 2, b(e.visible));
        for (k, v) in [e.kind, e.p6, e.sub, e.p10, e.p12].into_iter().enumerate() {
            out.word(at + 4 + 2 * k as i32, v);
        }
        out.rect(at + 0xe, e.rect);
        out.rect(at + 0x16, e.old_rect);
        out.rect(at + 0x26, e.zone);
        out.word(at + 0x2e, e.vx);
        out.word(at + 0x30, e.vy);
        out.word(at + 0x32, e.p50);
    }
    for i in 1..=5 {
        let (t, at) = (&level.teleporters[i as usize], -0xf9c + 276 * i);
        out.byte(at, b(t.used));
        out.byte(at + 1, b(t.active));
        out.byte(at + 2, t.p2);
        out.word(at + 4, t.dest);
        out.word(at + 6, t.arrive);
        out.word(at + 8, t.arrive_platform);
        out.word(at + 0xa, t.platform);
        out.rect(at + 0xc, t.rect);
        out.word(at + 0x14, t.p20);
    }
    for i in 1..=5 {
        let (n, at) = (&level.notes[i as usize], -0x936 + 18 * i);
        out.byte(at, b(n.active));
        out.byte(at + 1, n.p1);
        out.word(at + 4, n.platform);
        out.rect(at + 6, n.rect);
        out.word(at + 0xe, n.picture);
        out.word(at + 0x10, n.number);
    }
    out.0
}

