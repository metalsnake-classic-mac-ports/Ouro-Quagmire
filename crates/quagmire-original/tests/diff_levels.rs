//! The level builder against the original's: seg5:0 run in Unicorn for
//! all 50 levels (`re/tools/emu_levels.py` → `re/work/diff/levels.txt`,
//! Random from seed 1 for each level, `-0x856` = the set id as in that
//! run) - every call made, the name, the world and every table entry.

mod common;

use std::collections::BTreeMap;

use quagmire_core::level::{Builder, Level, Title};
use quagmire_core::random::Random;

/// One level of levels.txt: header fields, calls (routine, raw words),
/// table rows (table name, field → value).
struct Recorded {
    name: String,
    pattern: i16,
    set: i16,
    color: i32,
    calls: Vec<(u16, Vec<i32>)>,
    rows: Vec<(String, BTreeMap<String, i32>)>,
}

fn parse(text: &str) -> BTreeMap<i16, Recorded> {
    let mut out = BTreeMap::new();
    let mut cur: Option<i16> = None;
    for line in text.lines() {
        if !line.starts_with(' ') {
            // 1 'Piece of Cake' ppat 201 set 133 -0x650 205
            let (num, rest) = line.split_once(' ').unwrap();
            let q = rest.chars().next().unwrap();
            let end = rest[1..].find(q).unwrap() + 1;
            let name = rest[1..end].to_string();
            let f: Vec<&str> = rest[end + 1..].split_whitespace().collect();
            let n: i16 = num.parse().unwrap();
            out.insert(n, Recorded {
                name,
                pattern: f[1].parse().unwrap(),
                set: f[3].parse().unwrap(),
                color: f[5].parse().unwrap(),
                calls: Vec::new(),
                rows: Vec::new(),
            });
            cur = Some(n);
            continue;
        }
        let r = out.get_mut(&cur.unwrap()).unwrap();
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("call ") {
            let (addr, args) = rest.split_once(' ').unwrap();
            let args = args.trim_matches(|c| c == '[' || c == ']').split(", ").map(|v| v.parse().unwrap()).collect();
            r.calls.push((u16::from_str_radix(addr, 16).unwrap(), args));
        } else {
            // platforms {'i': 1, 'type': 1, ..., 'rect': (145, 30, 163, 57)}
            let (table, dict) = l.split_once(' ').unwrap();
            let mut fields = BTreeMap::new();
            let body = dict.trim_matches(|c| c == '{' || c == '}');
            let mut rest = body;
            while let Some(k0) = rest.find('\'') {
                let k1 = rest[k0 + 1..].find('\'').unwrap() + k0 + 1;
                let key = &rest[k0 + 1..k1];
                let after = rest[k1 + 1..].trim_start_matches(": ");
                if let Some(tuple) = after.strip_prefix('(') {
                    let close = tuple.find(')').unwrap();
                    for (n, v) in tuple[..close].split(", ").enumerate() {
                        fields.insert(format!("{key}{n}"), v.parse().unwrap());
                    }
                    rest = &tuple[close + 1..];
                } else {
                    let end = after.find(',').unwrap_or(after.len());
                    fields.insert(key.to_string(), after[..end].trim().parse().unwrap());
                    rest = &after[end..];
                }
            }
            r.rows.push((table.to_string(), fields));
        }
    }
    out
}

/// Byte arguments: the recorded word holds the value in its high byte.
fn byte_arg(b: Builder, n: usize) -> bool {
    matches!((b, n), (Builder::Platform, 4) | (Builder::Mover, 6) | (Builder::Wall, 4) | (Builder::Enemy, 6))
}

fn rows(level: &Level) -> Vec<(String, BTreeMap<String, i32>)> {
    let mut out = Vec::new();
    let row = |table: &str, kv: &[(&str, i32)]| (table.to_string(), kv.iter().map(|(k, v)| (k.to_string(), *v)).collect::<BTreeMap<_, _>>());
    let rect = |r: quagmire_core::rect::Rect, key: &str| {
        [(format!("{key}0"), r.top as i32), (format!("{key}1"), r.left as i32), (format!("{key}2"), r.bottom as i32), (format!("{key}3"), r.right as i32)]
    };
    let with_rect = |mut row: (String, BTreeMap<String, i32>), r, key: &str| {
        row.1.extend(rect(r, key));
        row
    };
    for (i, p) in level.platforms.iter().enumerate().skip(1).filter(|(_, p)| p.active) {
        out.push(row("platforms", &[("i", i as i32), ("type", p.kind as i32), ("x1", p.x1 as i32), ("x2", p.x2 as i32), ("y", p.y as i32), ("f8", p.f8 as i32), ("f10", p.f10 as i32), ("f12", p.f12 as i32)]));
    }
    for (i, t) in level.teleporters.iter().enumerate().skip(1).filter(|(_, t)| t.active) {
        out.push(with_rect(row("teleporters", &[("i", i as i32), ("dest", t.dest as i32), ("f4", t.arrive as i32), ("f6", t.arrive_platform as i32), ("platform", t.platform as i32)]), t.rect, "rect"));
    }
    for (i, e) in level.enemies.iter().enumerate().skip(1).filter(|(_, e)| e.active) {
        out.push(with_rect(row("enemies", &[("i", i as i32), ("kind", e.kind as i32), ("flag", e.flag as i32), ("f6", e.p6 as i32), ("f8", e.sub as i32), ("f10", e.p10 as i32)]), e.rect, "rect"));
    }
    for (i, it) in level.items.iter().enumerate().skip(1).filter(|(_, it)| it.active) {
        out.push(with_rect(row("items", &[("i", i as i32), ("kind", it.kind as i32)]), it.rect, "rect"));
    }
    for i in 1..=10 {
        let w = &level.walls[i];
        if w.active {
            out.push(row("t4a14", &[("i", i as i32), ("f1", w.kind as i32), ("f2", w.y1 as i32), ("f4", w.y2 as i32), ("f6", w.x as i32)]));
        }
        let l = &level.ladders[i];
        if l.active {
            out.push(row("t4b84", &[("i", i as i32), ("f2", l.from as i32), ("f4", l.to as i32), ("f6", l.x as i32)]));
        }
    }
    for (i, m) in level.movers.iter().enumerate().skip(1).filter(|(_, m)| m.active) {
        out.push(row("t49ca", &[("i", i as i32), ("f1", m.horizontal as i32), ("f1a", m.from as i32), ("f1c", m.to as i32), ("f1e", m.fixed as i32), ("f20", m.position as i32), ("f22", m.speed as i32)]));
    }
    out
}

#[test]
fn levels_match_the_original_builder() {
    let (Some(scripts), Some(path)) = (common::scripts(), common::work_file("diff/levels.txt")) else { return };
    let recorded = parse(&std::fs::read_to_string(path).unwrap());
    assert_eq!(scripts.len(), 50);
    assert_eq!(recorded.len(), 50);
    let mut compared = 0;
    for s in &scripts {
        let r = &recorded[&s.number];
        assert_eq!(s.name, r.name, "level {}", s.number);
        assert_eq!((s.world.pattern, s.world.set, s.world.frame_color), (r.pattern, r.set, r.color), "level {} world", s.number);
        let mut level = Level::default();
        level.clear();
        let made = level.build(s, s.world.set, &mut Random::new(1));
        let calls: Vec<(u16, Vec<i32>)> = made
            .iter()
            .map(|c| (c.builder.address(Title::Quagmire).unwrap(), c.args.iter().enumerate().map(|(n, &a)| a as i32 * if byte_arg(c.builder, n) { 256 } else { 1 }).collect()))
            .collect();
        let recorded_calls: Vec<(u16, Vec<i32>)> = r
            .calls
            .iter()
            .map(|(a, args)| {
                let b = Builder::from_address(Title::Quagmire, *a).unwrap();
                (*a, args.iter().enumerate().map(|(n, &v)| if byte_arg(b, n) { (v >> 8) * 256 } else { v }).collect())
            })
            .collect();
        assert_eq!(calls, recorded_calls, "level {} calls", s.number);
        let key = |row: &(String, BTreeMap<String, i32>)| (row.0.clone(), row.1["i"]);
        let mut mine = rows(&level);
        mine.sort_by_key(key);
        let mut theirs = r.rows.clone();
        theirs.sort_by_key(key);
        assert_eq!(mine.len(), theirs.len(), "level {} rows: {:?}\nrecorded {:?}", s.number, mine, theirs);
        for (a, b) in mine.iter().zip(&theirs) {
            assert_eq!(a, b, "level {} {}", s.number, a.0);
        }
        compared += mine.len();
    }
    eprintln!("compared {compared} table rows of 50 levels");
}

/// The same with Random seeds 2..20 for every level, and once per level
/// with `-0x856` = the level itself (no items: coming back into the level
/// just left) - `re/tools/emu_levels.py --seeds 20` → `levels_seeds.txt`.
#[test]
fn levels_match_with_other_seeds_and_a_previous_level() {
    let (Some(scripts), Some(path)) = (common::scripts(), common::work_file("diff/levels_seeds.txt")) else { return };
    let text = std::fs::read_to_string(path).unwrap();
    let mut builds = 0;
    let mut placed_or_not = std::collections::BTreeSet::new();
    for block in text.split("# seed ").skip(1) {
        let (head, body) = block.split_once('\n').unwrap();
        let (seed, prev) = head.split_once(" previous ").unwrap();
        let seed: u32 = seed.parse().unwrap();
        let recorded = parse(body);
        let (&number, r) = recorded.iter().next().unwrap();
        let s = &scripts[number as usize - 1];
        let previous = if prev == "set" { s.world.set } else { prev.parse().unwrap() };
        let mut level = Level::default();
        level.clear();
        let made = level.build(s, previous, &mut Random::new(seed));
        assert_eq!(made.len(), r.calls.len(), "level {number} seed {seed}: calls");
        let key = |row: &(String, BTreeMap<String, i32>)| (row.0.clone(), row.1["i"]);
        let mut mine = rows(&level);
        mine.sort_by_key(key);
        let mut theirs = r.rows.clone();
        theirs.sort_by_key(key);
        assert_eq!(mine, theirs, "level {number} seed {seed} previous {prev}");
        for e in &mine {
            if e.0 == "enemies" {
                placed_or_not.insert((number, e.1["i"]));
            }
        }
        builds += 1;
    }
    assert_eq!(builds, 19 * 50 + 50);
    eprintln!("{builds} builds compared, {} enemies seen placed", placed_or_not.len());
}
