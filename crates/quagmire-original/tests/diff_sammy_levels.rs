//! Sammy the Cyclebot's level scripts against the original's: the level
//! build run in Unicorn for all 110 levels (`re/tools/sammy_levels.py
//! --calls` → `re/work/sammy/diff/levels_calls.txt`, Random from seed 1
//! for each level, the combination 0 before) - the name, the world and
//! every builder call with its arguments, loops and conditions run; and
//! every byte the build writes into the level's tables
//! (`sammy_levels.py --writes --seeds 3` → `levels_writes.txt`).

mod common;

use std::collections::BTreeMap;

use quagmire_core::level::{Builder, Edge, Kept, Level, Lock, Script, Title};
use quagmire_core::rect::Rect;
use quagmire_core::random::Random;

/// One level of levels_calls.txt.
struct Recorded {
    number: i16,
    name: String,
    scenery: i16,
    pattern: i16,
    set: i16,
    color: i32,
    /// (the builder's offset in CODE 5, its words in Pascal order)
    calls: Vec<(u16, Vec<i32>)>,
}

fn parse(text: &str) -> Vec<Recorded> {
    let mut out: Vec<Recorded> = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.trim().strip_prefix("call ") {
            let (address, words) = rest.split_once(' ').unwrap();
            let words = words.trim_matches(|c| c == '[' || c == ']').split(", ").filter(|w| !w.is_empty()).map(|w| w.parse().unwrap()).collect();
            out.last_mut().unwrap().calls.push((u16::from_str_radix(address, 16).unwrap(), words));
            continue;
        }
        // 13 "Duck'n Jump" -0x1644 131 -0x1646 196 set 133 -0x6be 69
        let (number, rest) = line.split_once(' ').unwrap();
        let quote = rest.chars().next().unwrap();
        let name_end = rest[1..].rfind(quote).unwrap() + 1;
        let fields: Vec<&str> = rest[name_end + 1..].split_whitespace().collect();
        out.push(Recorded {
            number: number.parse().unwrap(),
            name: rest[1..name_end].to_string(),
            scenery: fields[1].parse().unwrap(),
            pattern: fields[3].parse().unwrap(),
            set: fields[5].parse().unwrap(),
            color: fields[7].parse().unwrap(),
            calls: Vec::new(),
        });
    }
    out
}

/// Byte arguments: the recorded word holds the value in its high byte.
fn byte_argument(builder: Builder, position: usize) -> bool {
    matches!(
        (builder, position),
        (Builder::Platform, 4) | (Builder::Mover, 6 | 7) | (Builder::Wall, 4) | (Builder::Enemy, 6) | (Builder::Teleporter, 6) | (Builder::Lock, 4)
    )
}

fn scripts() -> Option<Vec<Script>> {
    let code0 = std::fs::read(common::work_file("sammy/app/rsrc/CODE_0.bin")?).unwrap();
    let code4 = std::fs::read(common::work_file("sammy/app/code/seg04.bin")?).unwrap();
    let code5 = std::fs::read(common::work_file("sammy/app/code/seg05.bin")?).unwrap();
    Some(quagmire_original::sammy_levels::extract(&code0, &code4, &code5).unwrap())
}

#[test]
fn every_level_makes_the_originals_calls() {
    let (Some(scripts), Some(recorded)) = (scripts(), common::work_file("sammy/diff/levels_calls.txt")) else {
        return;
    };
    let recorded = parse(&std::fs::read_to_string(recorded).unwrap());
    assert_eq!(scripts.len(), 110);
    assert_eq!(recorded.len(), 110);
    let mut computed_levels = 0;
    for (script, original) in scripts.iter().zip(&recorded) {
        assert_eq!(script.number, original.number);
        assert_eq!(script.name, original.name, "level {} name", script.number);
        let world = (script.world.scenery, script.world.pattern, script.world.set, script.world.frame_color);
        assert_eq!(world, (original.scenery, original.pattern, original.set, original.color), "level {} world", script.number);
        let mut level = Level { title: Title::Sammy, ..Level::default() };
        let made = level.build(script, 0, &mut Random::new(1));
        let calls: Vec<(u16, Vec<i32>)> = made.iter().map(|c| (c.builder.address(Title::Sammy).unwrap(), c.args.iter().map(|&a| a as i32).collect())).collect();
        let original_calls: Vec<(u16, Vec<i32>)> = original
            .calls
            .iter()
            .map(|(address, words)| {
                let builder = Builder::from_address(Title::Sammy, *address).unwrap();
                (*address, words.iter().enumerate().map(|(n, &w)| if byte_argument(builder, n) { w >> 8 } else { w }).collect())
            })
            .collect();
        assert_eq!(calls, original_calls, "level {} calls", script.number);
        if quagmire_data::levels::write(std::slice::from_ref(script)).contains("for $") {
            computed_levels += 1;
        }
    }
    // the levels whose content the lock's combination decides
    assert!(computed_levels >= 5, "only {computed_levels} levels with loops read");
}

/// The level text format holds every script unchanged. The text is kept
/// as `re/work/sammy/levels.txt`, to read (it is what a pack will hold).
#[test]
fn the_text_format_keeps_every_script() {
    let Some(scripts) = scripts() else {
        return;
    };
    let text = quagmire_data::levels::write(&scripts);
    std::fs::write(common::work().join("sammy/levels.txt"), &text).unwrap();
    assert_eq!(quagmire_data::levels::read_title(&text, Title::Sammy).unwrap(), scripts);
}

/// Bytes at A5 offsets, big-endian as on the 68k.
#[derive(Default)]
struct Bytes(BTreeMap<i32, u8>);

impl Bytes {
    fn byte(&mut self, at: i32, v: u8) {
        self.0.insert(at, v);
    }

    fn word(&mut self, at: i32, v: i16) {
        self.byte(at, (v >> 8) as u8);
        self.byte(at + 1, v as u8);
    }

    /// A QuickDraw rect: top, left, bottom, right.
    fn rect(&mut self, at: i32, r: Rect) {
        for (k, v) in [r.top, r.left, r.bottom, r.right].into_iter().enumerate() {
            self.word(at + 2 * k as i32, v);
        }
    }
}

/// The level's tables as the original lays them out at A5 (Sammy):
/// offset → byte, for every field the core keeps.
fn layout(level: &Level) -> BTreeMap<i32, u8> {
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

/// The state a recording starts from (sammy_levels.py --preset).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Preset {
    /// A new game.
    None,
    /// A game under way: the level before left its lock and something in
    /// every field the clear touches; every level solved, the even items,
    /// walls and enemies gone, a combination drawn and partly entered.
    Game,
    /// Steps entered, no combination drawn.
    Entered,
}

/// levels_writes.txt: (level, seed, preset) → offset → byte.
fn recorded_writes(text: &str) -> BTreeMap<(i16, u32, Preset), BTreeMap<i32, u8>> {
    let mut out: BTreeMap<(i16, u32, Preset), BTreeMap<i32, u8>> = BTreeMap::new();
    let mut current = (0, 0, Preset::None);
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("level ") {
            let (level, seed) = rest.split_once(" seed ").unwrap();
            let (seed, preset) = match seed.split_once(" preset ") {
                Some((seed, "game")) => (seed, Preset::Game),
                Some((seed, "entered")) => (seed, Preset::Entered),
                Some(_) => panic!("unknown preset in {line:?}"),
                None => (seed, Preset::None),
            };
            current = (level.parse().unwrap(), seed.parse().unwrap(), preset);
            out.entry(current).or_default();
            continue;
        }
        let (offset, hex) = line.trim().split_once(' ').unwrap();
        let first = -i32::from_str_radix(offset.trim_start_matches("-0x"), 16).unwrap();
        let bytes = out.get_mut(&current).unwrap();
        for k in 0..hex.len() / 2 {
            bytes.insert(first + k as i32, u8::from_str_radix(&hex[2 * k..2 * k + 2], 16).unwrap());
        }
    }
    out
}

/// A level as the recording has it, up to the build: (the state before
/// the clear, the level after the clear and New Game's reset). As
/// sammy_levels.py: a lock left from before (preset), the clear, the kept
/// flags of a new game, then the preset's changes.
fn before_build(preset: Preset) -> (Level, Level) {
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

/// Every byte the original's clear, reset and build write into the tables
/// equals the core's - and every byte the core changes, the original
/// writes too - for every level, three seeds (other combinations), in a
/// new game and in two games under way.
#[test]
fn every_level_fills_the_tables_as_the_original() {
    let (Some(scripts), Some(recorded)) = (scripts(), common::work_file("sammy/diff/levels_writes.txt")) else {
        return;
    };
    let recorded = recorded_writes(&std::fs::read_to_string(recorded).unwrap());
    assert_eq!(recorded.len(), 990);
    for (&(number, seed, preset), original) in &recorded {
        let script = &scripts[number as usize - 1];
        let (mut before, mut level) = before_build(preset);
        // the preset's values set after the clear (from Python in the
        // recording, so no writes there) count as there before
        before.combination = level.combination;
        before.entered = level.entered;
        level.build(script, 0, &mut Random::new(seed));
        let ours = layout(&level);
        let differing: Vec<String> = original
            .iter()
            .filter(|(at, v)| ours.get(at) != Some(v))
            .take(8)
            .map(|(at, v)| format!("-{:#x}: original {v:#04x}, port {:?}", -at, ours.get(at)))
            .collect();
        assert!(differing.is_empty(), "level {number} seed {seed} {preset:?}: {}", differing.join("; "));
        // what the core changed (not the level number, which the recording
        // sets from Python, nor what the preset set) the original wrote
        let before = layout(&before);
        let extra: Vec<String> = ours
            .iter()
            .filter(|&(at, v)| *at != -0x1648 && *at != -0x1647 && before.get(at) != Some(v))
            .filter(|(at, _)| !original.contains_key(at))
            .take(8)
            .map(|(at, v)| format!("-{:#x}: port {v:#04x}, the original writes nothing", -at))
            .collect();
        assert!(extra.is_empty(), "level {number} seed {seed} {preset:?}: {}", extra.join("; "));
    }
}
