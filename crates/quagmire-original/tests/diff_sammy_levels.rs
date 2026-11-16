//! Sammy the Cyclebot's level scripts against the original's: the level
//! build run in Unicorn for all 110 levels (`re/tools/sammy_levels.py
//! --calls` → `re/work/sammy/diff/levels_calls.txt`, Random from seed 1
//! for each level, the combination 0 before) - the name, the world and
//! every builder call with its arguments, loops and conditions run.

mod common;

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
