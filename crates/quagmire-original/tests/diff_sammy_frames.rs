//! Sammy's game frame by frame against the original's: the scenarios of
//! `re/tools/sammy_scenarios.txt` run in Unicorn (`re/tools/sammy_frame.py
//! --scenarios` → `re/work/sammy/diff/scenarios/NAME.txt`, Random from
//! seed 1), the same script played into the port (`Game::sammy`), and
//! every frame the robot's whole record (0x198 bytes, the port's fields
//! written into Sammy's layout) and the sounds compared.

mod common;

use quagmire_core::game::{Game, Input};
use quagmire_core::rect::Rect;

/// Key names of the scenario scripts → Mac key codes.
fn key(name: &str) -> Option<usize> {
    Some(match name {
        "a" => 0x00,
        "s" => 0x01,
        "d" => 0x02,
        "w" => 0x0d,
        "q" => 0x0c,
        "space" | " " => 0x31,
        "left" => 0x7b,
        "right" => 0x7c,
        "down" => 0x7d,
        "up" => 0x7e,
        _ => return None,
    })
}

fn apply(script: &str, input: &mut Input) {
    let names: Vec<&str> = script.split('+').filter(|n| *n != "-" && !n.is_empty()).collect();
    input.button = names.contains(&"click");
    input.keymap = [0; 16];
    for n in &names {
        if let Some(m) = n.strip_prefix("mouse=") {
            let (x, y) = m.split_once(',').unwrap();
            input.mouse = (x.parse().unwrap(), y.parse().unwrap());
        } else if let Some(k) = key(n) {
            input.keymap[k >> 3] |= 1 << (k & 7);
        }
    }
}

/// Sammy's robot record as the original keeps it at `-0x1818`, from the
/// port's fields (quagmire_core::sammy, the layout), and per byte the
/// field's name for the messages.
struct Record {
    bytes: Vec<u8>,
    names: Vec<&'static str>,
}

impl Record {
    fn new() -> Record {
        Record { bytes: vec![0; 0x198], names: vec!["?"; 0x198] }
    }
    fn byte(&mut self, at: usize, v: u8, name: &'static str) {
        self.bytes[at] = v;
        self.names[at] = name;
    }
    fn flag(&mut self, at: usize, v: bool, name: &'static str) {
        self.byte(at, v as u8, name);
    }
    fn word(&mut self, at: usize, v: i16, name: &'static str) {
        self.bytes[at..at + 2].copy_from_slice(&v.to_be_bytes());
        self.names[at] = name;
        self.names[at + 1] = name;
    }
    fn long(&mut self, at: usize, v: i32, name: &'static str) {
        self.bytes[at..at + 4].copy_from_slice(&v.to_be_bytes());
        for k in 0..4 {
            self.names[at + k] = name;
        }
    }
    fn rect(&mut self, at: usize, r: Rect, name: &'static str) {
        for (k, v) in [r.top, r.left, r.bottom, r.right].into_iter().enumerate() {
            self.word(at + 2 * k, v, name);
        }
    }
}

fn record(g: &Game) -> Record {
    let r = &g.robot;
    let s = &r.sammy;
    let mut out = Record::new();
    // mode flags (CODE 1 0x659a): mode 1 → +1, 2 → +0, 3 → +6, 4 → +3, 5 → +7
    for (flag, at) in [(1, 1), (0, 0), (3, 6), (2, 3), (4, 7)] {
        out.flag(at, r.mode_flags[flag], "mode flag");
    }
    out.flag(2, s.b2, "b2");
    out.flag(4, s.b4, "b4");
    out.flag(5, s.b5, "sammy b5");
    out.flag(8, r.b5, "b5 (+8)");
    out.flag(9, r.dying, "dying");
    out.flag(0xa, s.ba, "ba");
    out.flag(0xb, s.bb, "bb");
    out.word(0xc, s.wc, "wc");
    out.word(0xe, s.we, "we");
    out.word(0x10, s.w10, "w10");
    out.flag(0x12, s.b12, "b12");
    out.word(0x14, s.w14, "w14");
    out.flag(0x16, r.facing_right, "facing right");
    out.word(0x18, r.platform, "platform");
    out.word(0x1a, r.state, "state");
    out.word(0x1c, r.sub, "sub-state");
    out.word(0x1e, r.mode, "mode");
    out.word(0x20, r.v, "v");
    out.rect(0x22, r.old_rect, "old rect");
    out.rect(0x2a, r.rect, "rect");
    out.rect(0x32, r.source, "source");
    out.word(0x3a, r.w2a, "w2a");
    out.word(0x3c, r.lives, "lives");
    out.word(0x3e, r.energy_shown, "energy shown");
    out.word(0x40, r.energy, "energy");
    out.word(0x42, s.fuel, "fuel");
    out.word(0x44, s.fuel_shown, "fuel shown");
    out.long(0x46, r.score_shown, "score shown");
    out.long(0x4a, r.score, "score");
    for i in 1..=20 {
        out.flag(0x4a + 4 * i, s.a[i], "a[i]");
    }
    for i in 1..=10 {
        out.flag(0x9a + 4 * i, r.b[i].0, "b[i] flag");
        out.word(0x9c + 4 * i, r.b[i].1, "b[i]");
    }
    out.word(0xee, r.projectiles, "projectiles");
    out.word(0xf0, r.w8c, "w8c");
    out.word(0xf2, r.aim_before, "aim before");
    out.word(0xf4, r.aim, "aim");
    out
}

/// The first A5 offset of the tables in a dump line (`T`).
const TABLES: i32 = -0x1680;

/// The level's tables as the original keeps them, for every field the port
/// has: the build's (common::sammy_layout) and the movers' rects, which
/// the way into a level and the play set.
fn tables(g: &Game) -> std::collections::BTreeMap<i32, u8> {
    let mut out = common::Bytes(common::sammy_layout(&g.level));
    for i in 1..=5 {
        let (m, at) = (&g.level.movers[i as usize], -0x10d8 + 38 * i);
        out.rect(at + 2, m.rect);
        out.rect(at + 0xa, m.rect2);
        out.rect(at + 0x12, m.source);
    }
    out.0
}

/// The table an A5 offset is in, for the messages.
fn table_name(offset: i32) -> String {
    let tables: [(i32, i32, i32, &str); 9] = [
        (-0x1680, 8, 6, "wire"),
        (-0x1600, 34, 10, "platform"),
        (-0x1496, 12, 12, "item"),
        (-0x1446, 76, 10, "wall"),
        (-0x110a, 8, 10, "ladder"),
        (-0x10d8, 38, 5, "mover"),
        (-0x1028, 52, 7, "enemy"),
        (-0xf9c, 276, 5, "teleporter"),
        (-0x936, 18, 5, "note"),
    ];
    for (base, size, count, name) in tables {
        let i = (offset - base).div_euclid(size);
        if (1..=count).contains(&i) {
            return format!("{name} {i} +{:#x}", offset - base - size * i);
        }
    }
    format!("{offset:#x}")
}

/// A dump line: (frame, the robot's record, the tables, the sounds (id,
/// priority)).
fn parse(line: &str) -> (u32, Vec<u8>, Vec<u8>, Vec<(i16, i16)>) {
    let frame = line.split(' ').next().unwrap().parse().unwrap();
    let hex_of = |tag: &str| {
        let hex = line.split(tag).nth(1).unwrap().split(' ').next().unwrap();
        (0..hex.len()).step_by(2).map(|k| u8::from_str_radix(&hex[k..k + 2], 16).unwrap()).collect::<Vec<u8>>()
    };
    let bytes = hex_of(" R ");
    let table_bytes = hex_of(" T ");
    let sounds = line
        .split(" snd ")
        .nth(1)
        .map(|s| {
            s.split(',')
                .map(|v| {
                    let (id, p) = v.trim().split_once(':').unwrap();
                    (id.parse().unwrap(), p.parse().unwrap())
                })
                .collect()
        })
        .unwrap_or_default();
    (frame, bytes, table_bytes, sounds)
}

/// Runs one scenario; the first difference as an error.
fn run(name: &str, text: &str, scripts: &[quagmire_core::level::Script]) -> Result<usize, String> {
    let header = text.lines().next().unwrap();
    let script_text = header.rsplit('|').next().unwrap().trim();
    let script: Vec<(u32, String)> = if script_text == "-" {
        Vec::new()
    } else {
        script_text
            .split_whitespace()
            .map(|t| {
                let (f, s) = t.split_once(':').unwrap();
                (f.parse().unwrap(), s.to_string())
            })
            .collect()
    };
    let level: i16 = header.split('|').nth(1).unwrap().trim().parse().unwrap();
    let mut game = Game::sammy(scripts.to_vec(), 1);
    let mut input = Input { ticks: 1000, ..Input::default() };
    if level == 1 {
        game.new_game(&input);
    } else {
        game.start_level(level, &input);
    }
    let mut frames = 0;
    for line in text.lines().skip(1) {
        let (frame, theirs, their_tables, their_sounds) = parse(line);
        if let Some((_, s)) = script.iter().find(|(f, _)| *f == frame) {
            apply(s, &mut input);
        }
        game.frame(&input);
        input.ticks += if game.paused || !game.playing { 1 } else { game.ticks_per_frame.max(1) as i32 };
        if let Some(what) = &game.unported {
            return Err(format!("{name} frame {frame}: not ported: {what}"));
        }
        let ours = record(&game);
        let differing: Vec<String> = (0..0x198)
            .filter(|&k| ours.bytes[k] != theirs[k])
            .map(|k| format!("+{k:#x} {} ours {:02x} theirs {:02x}", ours.names[k], ours.bytes[k], theirs[k]))
            .collect();
        if !differing.is_empty() {
            return Err(format!("{name} frame {frame}: robot differs:\n  {}", differing.join("\n  ")));
        }
        let differing: Vec<String> = tables(&game)
            .into_iter()
            .filter(|&(at, v)| their_tables[(at - TABLES) as usize] != v)
            .map(|(at, v)| format!("{} ours {v:02x} theirs {:02x}", table_name(at), their_tables[(at - TABLES) as usize]))
            .collect();
        if !differing.is_empty() {
            return Err(format!("{name} frame {frame}: tables differ:\n  {}", differing.join("\n  ")));
        }
        let our_sounds: Vec<(i16, i16)> = game.sounds.iter().map(|s| (s.id, s.priority)).collect();
        if our_sounds != their_sounds {
            return Err(format!("{name} frame {frame}: sounds ours {our_sounds:?} theirs {their_sounds:?}"));
        }
        frames += 1;
    }
    Ok(frames)
}

#[test]
fn sammy_scenarios_frame_by_frame() {
    let Some(scripts) = common::sammy_scripts() else {
        eprintln!("skipped: Sammy's work folder missing");
        return;
    };
    let Some(dir) = common::work_file("sammy/diff/scenarios") else {
        eprintln!("skipped: no scenarios (re/tools/sammy_frame.py --scenarios)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    names.sort();
    let mut failures = Vec::new();
    for path in names {
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        let text = std::fs::read_to_string(&path).unwrap();
        match run(&name, &text, &scripts) {
            Ok(n) => eprintln!("{name}: {n} frames equal"),
            Err(e) => failures.push(e),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
