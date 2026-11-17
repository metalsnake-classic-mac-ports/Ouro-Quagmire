//! Sammy the Cyclebot's level scripts against the original's: the level
//! build run in Unicorn for all 110 levels (`re/tools/sammy_levels.py
//! --calls` → `re/work/sammy/diff/levels_calls.txt`, Random from seed 1
//! for each level, the combination 0 before) - the name, the world and
//! every builder call with its arguments, loops and conditions run; and
//! every byte the build writes into the level's tables
//! (`sammy_levels.py --writes --seeds 3` → `levels_writes.txt`).

mod common;

use std::collections::BTreeMap;

use common::{Preset, before_build, sammy_layout as layout};
use quagmire_core::level::{Builder, Level, Script, Title};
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
