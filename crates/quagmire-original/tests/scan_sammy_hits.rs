//! A search, not a test: plays Sammy's levels in the port with many
//! walks and aims and lists the runs where a projectile hits an enemy of
//! the kinds asked for - candidates for `re/tools/sammy_scenarios.txt`,
//! which the recorder then checks against the original. The port runs
//! about a thousand times faster than the original in Unicorn.
//!
//! SCAN_LEVELS=37,38 SCAN_KINDS=12 cargo test -p quagmire-original \
//!   --test scan_sammy_hits -- --ignored --nocapture
//!
//! More settings: SCAN_AIMS and SCAN_SIDES (the mouse's y and x, lists),
//! SCAN_AT=x,y,p (the robot put there at frame 30, as the scenarios'
//! `at=`), SCAN_SEED, SCAN_FRAMES; SCAN_SHOW=1 prints instead where the
//! robot, the enemies of those kinds, the platforms and walls are.
//! Only hits a projectile makes are found (sub-state 500 after the frame,
//! the knight's +6 one up); the port must equal the original on the way
//! there, so record a candidate before trusting it.

mod common;

use quagmire_core::game::{Game, Input};

/// The walk key's code and how many frames it is held from frame 45 on.
const MOVES: [(&str, usize, u32); 7] =
    [("stand", 0, 0), ("l15", 0x00, 15), ("r30", 0x02, 30), ("l60", 0x00, 60), ("r90", 0x02, 90), ("l120", 0x00, 120), ("r150", 0x02, 150)];
const AIMS: [i16; 8] = [40, 100, 160, 220, 280, 340, 400, 460];
/// The button is held from here on.
const FIRE: u32 = 150;
const FRAMES: u32 = 400;

fn list(name: &str) -> Vec<i16> {
    std::env::var(name).unwrap_or_default().split(',').filter(|s| !s.is_empty()).map(|s| s.parse().unwrap()).collect()
}

/// The scenario-file script of a variant.
fn script(walk: (&str, usize, u32), side: i16, y: i16) -> String {
    let key = if walk.1 == 0 { "a" } else { "d" };
    let at = std::env::var("SCAN_AT").map(|a| format!("at={a}+")).unwrap_or_default();
    let mut parts = vec![(30, format!("{at}mouse={side},{y}"))];
    if walk.2 > 0 {
        parts.push((45, format!("{key}+mouse={side},{y}")));
        parts.push((45 + walk.2, format!("mouse={side},{y}")));
    }
    parts.push((FIRE.max(45 + walk.2 + 1), format!("click+mouse={side},{y}")));
    parts.iter().map(|(f, s)| format!("{f}:{s}")).collect::<Vec<_>>().join(" ")
}

#[test]
#[ignore]
fn scan_sammy_hits() {
    let Some(scripts) = common::sammy_scripts() else {
        return;
    };
    let kinds = list("SCAN_KINDS");
    let frames = list("SCAN_FRAMES").first().map_or(FRAMES, |&f| f as u32);
    let aims = Some(list("SCAN_AIMS")).filter(|a| !a.is_empty()).unwrap_or(AIMS.to_vec());
    let sides = Some(list("SCAN_SIDES")).filter(|a| !a.is_empty()).unwrap_or(vec![600, 40]);
    let seed = list("SCAN_SEED").first().map_or(1, |&s| s as u32);
    for level in list("SCAN_LEVELS") {
        if std::env::var_os("SCAN_SHOW").is_some() {
            // where the robot starts and the enemies of the kinds asked for
            let mut game = Game::sammy(scripts.to_vec(), seed);
            let mut input = Input { ticks: 1000, ..Input::default() };
            game.start_level(level, &input);
            for _ in 0..50 {
                game.frame(&input);
                input.ticks += game.ticks_per_frame.max(1) as i32;
            }
            println!("{level}: robot {:?}", game.robot.rect);
            for (j, e) in game.level.enemies.iter().enumerate().skip(1) {
                if e.active && kinds.contains(&e.kind) {
                    println!("  e{j} k{} sub {} rect {:?} zone {:?}", e.kind, e.sub, e.rect, e.zone);
                }
            }
            for (k, p) in game.level.platforms.iter().enumerate().filter(|(_, p)| p.active) {
                println!("  platform {k}: x {}..{} y {}", p.x1, p.x2, p.y);
            }
            for (k, t) in game.level.teleporters.iter().enumerate().filter(|(_, t)| t.active) {
                println!("  teleporter {k}: rect {:?} dest {} platform {}", t.rect, t.dest, t.platform);
            }
            for (k, w) in game.level.walls.iter().enumerate().filter(|(_, w)| w.active) {
                println!("  wall {k}: x {} y {}..{}", w.x, w.y1, w.y2);
            }
            continue;
        }
        for walk in MOVES {
            for side in sides.iter().copied() {
                for y in aims.iter().copied() {
                    let text = script(walk, side, y);
                    let steps: Vec<(u32, &str)> =
                        text.split_whitespace().map(|t| t.split_once(':').unwrap()).map(|(f, s)| (f.parse().unwrap(), s)).collect();
                    let mut game = Game::sammy(scripts.to_vec(), seed);
                    let mut input = Input { ticks: 1000, ..Input::default() };
                    if level == 1 {
                        game.new_game(&input);
                    } else {
                        game.start_level(level, &input);
                    }
                    let mut found = Vec::new();
                    for frame in 0..frames {
                        if let Some((_, s)) = steps.iter().find(|(f, _)| *f == frame) {
                            let names: Vec<&str> = s.split('+').collect();
                            input.button = names.contains(&"click");
                            input.keymap = [0; 16];
                            for n in &names {
                                if let Some(m) = n.strip_prefix("mouse=") {
                                    let (x, y) = m.split_once(',').unwrap();
                                    input.mouse = (x.parse().unwrap(), y.parse().unwrap());
                                } else if let Some(at) = n.strip_prefix("at=") {
                                    let v: Vec<i16> = at.split(',').map(|s| s.parse().unwrap()).collect();
                                    let r = &mut game.robot.rect;
                                    *r = quagmire_core::rect::Rect::new(v[1] - (r.bottom - r.top), v[0], v[1], v[0] + r.right - r.left);
                                    game.robot.platform = v[2];
                                } else if *n == "a" || *n == "d" {
                                    let k = if *n == "a" { 0x00 } else { 0x02 };
                                    input.keymap[k >> 3] |= 1 << (k & 7);
                                }
                            }
                        }
                        let before: Vec<i16> = game.level.enemies.iter().map(|e| e.p6).collect();
                        let subs: Vec<i16> = game.level.enemies.iter().map(|e| e.sub).collect();
                        game.frame(&input);
                        input.ticks += if game.paused || !game.playing { 1 } else { game.ticks_per_frame.max(1) as i32 };
                        if game.unported.is_some() {
                            break;
                        }
                        // a hit leaves sub-state 500 (the knight: +6 one up)
                        for (j, e) in game.level.enemies.iter().enumerate().skip(1) {
                            let hit = if e.kind == 19 { e.p6 == before[j] + 1 } else { e.sub == 500 };
                            if e.active && kinds.contains(&e.kind) && hit && found.len() < 12 {
                                found.push(format!("f{frame} e{j} k{} from {} p6 {} 2e {}", e.kind, subs[j], e.p6, e.vx));
                            }
                        }
                    }
                    if !found.is_empty() {
                        println!("{level} {} | {text}", found.join(", "));
                    }
                }
            }
        }
    }
}
