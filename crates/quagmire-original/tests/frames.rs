//! The frame list (crates/quagmire-data/frames.txt) against what is cut
//! from the sheets: every cut the original makes in its recorded runs
//! (`re/tools/frames_used.py` → `re/work/diff/frames_used.txt`), every cut
//! of the story sequences, and of the port playing every level with random
//! keys, lies in a frame of the list.

mod common;

use quagmire_core::draw::{ENEMY_SHEETS, still_parts};
use quagmire_core::game::{Game, Input, Sheet, Source, Stamp};
use quagmire_core::movie::engine::{Event, Pic, events};
use quagmire_core::random::Random;
use quagmire_core::rect::Rect;
use quagmire_data::frames::Frames;

/// The robot sheet's and the story sheet's widths (their mirrors).
const ROBOT_WIDTH: i16 = 397;
const STORY_WIDTH: i16 = 352;

fn mirror(r: Rect, width: i16) -> Rect {
    Rect::set(width - r.right, r.top, width - r.left, r.bottom)
}

fn empty(r: Rect) -> bool {
    r.right <= r.left || r.bottom <= r.top
}

/// The cuts no frame holds, once each.
fn missing(frames: &Frames, cuts: impl IntoIterator<Item = (i16, Rect, String)>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (sheet, r, at) in cuts {
        if frames.find(sheet, r).is_none() {
            let s = format!(
                "{sheet} {},{},{},{} ({at})",
                r.left, r.top, r.right, r.bottom
            );
            if !out
                .iter()
                .any(|o| o.split(" (").next() == s.split(" (").next())
            {
                out.push(s);
            }
        }
    }
    out
}

type Cut = (i16, Rect, String);

/// The original's recorded cuts.
fn original_cuts() -> Option<Vec<Cut>> {
    let path = common::work_file("diff/frames_used.txt")?;
    let text = std::fs::read_to_string(path).unwrap();
    Some(
        text.lines()
            .map(|l| {
                let f: Vec<&str> = l.split_whitespace().collect();
                let v: Vec<i16> = f[1].split(',').map(|x| x.parse().unwrap()).collect();
                (
                    f[0].parse().unwrap(),
                    Rect::set(v[0], v[1], v[2], v[3]),
                    f[3..].join(" "),
                )
            })
            .collect(),
    )
}

#[test]
fn frames_cover_the_original() {
    let Some(cuts) = original_cuts() else { return };
    let miss = missing(&Frames::list(), cuts);
    assert!(miss.is_empty(), "not in frames.txt:\n{}", miss.join("\n"));
}

/// The story sequences' cuts.
fn movie_cuts() -> Option<Vec<Cut>> {
    let movies = common::movies()?;
    let mut cuts = Vec::new();
    for m in &movies {
        for e in events(m).unwrap() {
            if let Event::Mask {
                sheet, src, dst, ..
            }
            | Event::Copy {
                from: sheet,
                src,
                dst,
                ..
            } = e
            {
                if empty(dst) {
                    continue;
                }
                let at = m.name.clone();
                match sheet {
                    Pic::Story => cuts.push((164, src, at)),
                    Pic::StoryMirrored => cuts.push((164, mirror(src, STORY_WIDTH), at)),
                    Pic::Small => cuts.push((132, src, at)),
                    Pic::Robot => cuts.push((137, src, at)),
                    _ => {}
                }
            }
        }
    }
    Some(cuts)
}

#[test]
fn frames_cover_the_movies() {
    let Some(cuts) = movie_cuts() else { return };
    assert!(cuts.len() > 1000);
    let miss = missing(&Frames::list(), cuts);
    assert!(miss.is_empty(), "not in frames.txt:\n{}", miss.join("\n"));
}

/// The sheet of the platform set by level (NOTES.md, "Patterns").
fn world(level: i16) -> i16 {
    match level {
        ..=11 => 133,
        12..=20 => 170,
        21..=30 => 172,
        31..=40 => 156,
        _ => 174,
    }
}

/// The port's cuts in one frame: the sprite queue and the stamps.
fn cuts_of(g: &Game, at: &str, out: &mut Vec<(i16, Rect, String)>) {
    for s in &g.sprites {
        if empty(s.dest) {
            continue;
        }
        let (sheet, src) = match s.sheet {
            Sheet::RobotRight => (137, s.source),
            Sheet::RobotLeft => (137, mirror(s.source, ROBOT_WIDTH)),
            Sheet::Mover => (world(g.level.number), s.source),
            Sheet::Projectile => (132, s.source),
            Sheet::Enemy(k) => (ENEMY_SHEETS[k as usize], s.source),
            Sheet::RobotInvincible(_) | Sheet::Bonus | Sheet::Ending | Sheet::Hook | Sheet::Rotor => unreachable!("Sammy's sheet in a Quagmire game"),
        };
        out.push((sheet, src, at.to_string()));
    }
    for st in &g.stamps {
        let (from, src, dst) = match *st {
            Stamp::Copy { from, src, dst, .. } | Stamp::Mask { from, src, dst, .. } => {
                (from, src, dst)
            }
            _ => continue,
        };
        if empty(dst) {
            continue;
        }
        match from {
            Source::Small => out.push((132, src, at.to_string())),
            Source::Enemy(k) => out.push((ENEMY_SHEETS[k as usize], src, at.to_string())),
            _ => {}
        }
    }
}

/// Every level played by the port with random keys (held for a while),
/// a few seeds each; and each level's still parts.
fn port_cuts() -> Option<Vec<Cut>> {
    let scripts = common::scripts()?;
    let mut cuts = Vec::new();
    let mut rng = Random::new(7);
    // left, right, up, down, jump (space), special (opt), the arrows
    const KEYS: [usize; 8] = [0x00, 0x02, 0x0d, 0x01, 0x31, 0x3a, 0x7b, 0x7c];
    for level in 1..=50 {
        for seed in 1..=3 {
            let mut g = Game::new(scripts.clone(), seed);
            g.count_deaths = true;
            let mut input = Input {
                ticks: 1000,
                ..Input::default()
            };
            g.start_level(level, &input);
            let mut parts = g.level.clone();
            for b in still_parts(&mut parts) {
                if !empty(b.dst) {
                    cuts.push((b.sheet, b.src, format!("level {level} drawing")));
                }
            }
            let mut held = 0;
            for f in 0..1500 {
                if held == 0 {
                    input.keymap = [0; 16];
                    for _ in 0..1 + rng.rand(2) {
                        let k = KEYS[rng.rand(KEYS.len() as i16) as usize - 1];
                        input.keymap[k >> 3] |= 1 << (k & 7);
                    }
                    input.button = rng.rand(6) == 1;
                    input.mouse = (rng.rand(512), rng.rand(364));
                    held = 1 + rng.rand(40);
                }
                held -= 1;
                g.frame(&input);
                input.ticks += g.ticks_per_frame.max(1) as i32;
                if g.level.number != level {
                    break;
                }
                cuts_of(
                    &g,
                    &format!("level {level} seed {seed} frame {f}"),
                    &mut cuts,
                );
            }
        }
    }
    Some(cuts)
}

#[test]
fn frames_cover_the_port() {
    let Some(cuts) = port_cuts() else { return };
    let miss = missing(&Frames::list(), cuts);
    assert!(miss.is_empty(), "not in frames.txt:\n{}", miss.join("\n"));
}

/// The frames no run shows: known only from the code (the frontend's own
/// cuts: the status bar's card, the credits sign), or never drawn at all
/// (the crawler's middle frames: BUGS.md; holes 1 and 3: every crawler
/// of the levels has hole 2; items 4 and 5 in some worlds: no level there has
/// them).
#[test]
fn frames_from_the_code_only() {
    let (Some(a), Some(b), Some(c)) = (original_cuts(), movie_cuts(), port_cuts()) else {
        return;
    };
    let cuts: Vec<Cut> = a.into_iter().chain(b).chain(c).collect();
    let list = Frames::list();
    let mut unseen: Vec<String> = list
        .frames
        .iter()
        .filter(|f| {
            !cuts
                .iter()
                .any(|(s, r, _)| *s == f.sheet && quagmire_data::frames::inside(*r, f.rect))
        })
        .map(|f| format!("{}/{}", f.group, f.name))
        .collect();
    unseen.sort();
    assert_eq!(
        unseen,
        [
            "crawler/hole-1",
            "crawler/hole-3",
            "crawler/left-2",
            "crawler/right-2",
            "credits/board",
            "credits/puller-left",
            "credits/puller-right",
            "small/card",
            "world-1/item-5",
            "world-2/item-4",
            "world-3/item-5",
            "world-4/item-5",
            "world-5/item-5",
        ]
    );
}

/// Sammy's frame list (crates/quagmire-data/frames-sammy.txt) against the
/// original's level drawing (`re/tools/sammy_draw.py` →
/// `re/work/sammy/diff/draw.txt` and `draw_game.txt`: every CopyMask of
/// levels 1-100, rects as "(top, left, bottom, right)"): each cut lies in a
/// frame of its sheet, the part in the sheet. The sprites are checked in
/// the frontend (`the_frames_cover_the_cuts`, the port's core against the
/// original by the frame tests).
#[test]
fn sammy_frames_cover_the_original() {
    let frames = Frames::sammy_list();
    let mut cuts = Vec::new();
    for file in ["sammy/diff/draw.txt", "sammy/diff/draw_game.txt"] {
        let Some(path) = common::work_file(file) else { return };
        let mut level = String::new();
        for line in std::fs::read_to_string(path).unwrap().lines() {
            let line = line.trim();
            if let Some(n) = line.strip_prefix("level ") {
                level = n.to_string();
            }
            let Some(rest) = line.strip_prefix("CopyMask PICT ") else { continue };
            let sheet: i16 = rest.split_whitespace().next().unwrap().parse().unwrap();
            let open = rest.find('(').unwrap();
            let close = rest[open..].find(')').unwrap() + open;
            let v: Vec<i16> = rest[open + 1..close].split(',').map(|x| x.trim().parse().unwrap()).collect();
            let r = Rect::set(v[1].max(0), v[0].max(0), v[3], v[2]);
            if !empty(r) {
                cuts.push((sheet, r, format!("{file} level {level}")));
            }
        }
    }
    assert!(cuts.len() > 10_000, "{} cuts", cuts.len());
    let miss = missing(&frames, cuts);
    assert!(miss.is_empty(), "not in frames-sammy.txt:\n{}", miss.join("\n"));
}
