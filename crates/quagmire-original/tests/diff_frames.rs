//! The game frame by frame against the original's: scenario dumps of the
//! original's main loop run in Unicorn (`re/tools/run_scenarios.py` →
//! `re/work/diff/scenarios/NAME.txt`, Random from seed 1) - the same
//! script played into the port, the robot's fields and the sounds
//! compared every frame: the robot, the projectile, the movers, the items,
//! the enemies and the sounds. Each scenario names the parts of the
//! original not ported yet that it may touch (none left in play).

mod common;

use quagmire_core::enemies::PORTED_KINDS;
use quagmire_core::game::{Game, Input, Sheet};

/// Key names of the scenario scripts → Mac key codes.
fn key(name: &str) -> Option<usize> {
    Some(match name {
        "a" => 0x00,
        "s" => 0x01,
        "d" => 0x02,
        "w" => 0x0d,
        "q" => 0x0c,
        "space" | " " => 0x31,
        "opt" => 0x3a,
        "t" => 0x11,
        "m" => 0x2e,
        "g" => 0x05,
        "left" => 0x7b,
        "right" => 0x7c,
        "down" => 0x7d,
        "up" => 0x7e,
        _ => return None,
    })
}

/// Sounds only the enemies play (NOTES.md, "Sounds").
const ENEMY_SOUNDS: [i16; 13] = [400, 401, 402, 403, 404, 406, 407, 411, 419, 420, 421, 422, 423];

fn apply(script: &str, input: &mut Input, game: &mut Game) {
    let names: Vec<&str> = script.split('+').filter(|n| *n != "-" && !n.is_empty()).collect();
    input.button = names.contains(&"click");
    input.keymap = [0; 16];
    for n in &names {
        if let Some(m) = n.strip_prefix("mouse=") {
            let (x, y) = m.split_once(',').unwrap();
            input.mouse = (x.parse().unwrap(), y.parse().unwrap());
        } else if let Some((i, rest)) = n.strip_prefix('e').and_then(|r| r.split_once('.')) {
            // "e<i>.<field>=<value>": an enemy's field set once (top, left:
            // the rect moved there, the old rect with it)
            let (field, v) = rest.split_once('=').unwrap();
            let e = &mut game.level.enemies[i.parse::<usize>().unwrap()];
            let v: i16 = v.parse().unwrap();
            match field {
                "p6" => e.p6 = v,
                "sub" => e.sub = v,
                "p10" => e.p10 = v,
                "p12" => e.p12 = v,
                "flag" => e.flag = v as u8,
                "top" => {
                    let d = v - e.rect.top;
                    for r in [&mut e.rect, &mut e.old_rect] {
                        r.top += d;
                        r.bottom += d;
                    }
                }
                "left" => {
                    let d = v - e.rect.left;
                    for r in [&mut e.rect, &mut e.old_rect] {
                        r.left += d;
                        r.right += d;
                    }
                }
                _ => panic!("field {field}"),
            }
        } else if let Some(k) = key(n) {
            input.keymap[k >> 3] |= 1 << (k & 7);
        }
    }
}

/// One frame, with `TickCount` as the frame runner keeps it: from 1000, +
/// the ticks per frame (at least 1) while playing, + 1 otherwise.
fn step(game: &mut Game, input: &mut Input) {
    game.frame(input);
    input.ticks += if game.paused || !game.playing { 1 } else { game.ticks_per_frame.max(1) as i32 };
}

/// The robot part of a dump line, as `emu_frame.py` writes it.
fn robot_line(g: &Game) -> String {
    let r = &g.robot;
    let rr = |x: quagmire_core::rect::Rect| format!("{},{},{},{}", x.top, x.left, x.bottom, x.right);
    format!(
        "lv {} st {}.{} rect {} src {} face {} plat {} v {} aim {} hp {} lives {} shots {} score {}",
        g.level.number, r.state, r.sub, rr(r.rect), rr(r.source), r.facing_right as u8, r.platform, r.v, r.aim, r.energy, r.lives,
        r.projectiles, r.score
    )
}

/// The robot part and the sounds (id, priority) of a dump line.
fn recorded_robot(line: &str) -> (String, Vec<(i16, i16)>) {
    let rest = line.split_once(' ').unwrap().1;
    let robot = rest.split(" P ").next().unwrap().split(" I").next().unwrap().to_string();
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
    (robot, sounds)
}

/// The frame's stamps as the frame runner records the drawing calls.
fn stamps(game: &Game) -> Vec<String> {
    use quagmire_core::game::{Source, Stamp, Surface};
    let rr = |x: quagmire_core::rect::Rect| format!("{},{},{},{}", x.top, x.left, x.bottom, x.right);
    let to = |s: Surface| if s == Surface::Offscreen { "O" } else { "W" };
    let from = |s: Source| match s {
        Source::Offscreen => "O".to_string(),
        Source::Window => "W".to_string(),
        Source::Small => "P".to_string(),
        Source::SmallMask => "PM".to_string(),
        Source::Enemy(k) => format!("E{k}"),
        Source::EnemyMask(k) => format!("EM{k}"),
        Source::Saved(_) | Source::Slot(_) | Source::Picture(_) | Source::Buffer(_) => unreachable!("Sammy's pictures in a Quagmire game"),
    };
    game.stamps
        .iter()
        .filter_map(|s| match *s {
            Stamp::Copy { from: f, to: t, src, dst } => Some(format!("C{}>{}/{}/{}/0", from(f), to(t), rr(src), rr(dst))),
            Stamp::Mask { from: f, mask, to: t, src, mask_rect, dst } => {
                Some(format!("K{}:{}>{}/{}/{}/{}", from(f), from(mask), to(t), rr(src), rr(mask_rect), rr(dst)))
            }
            Stamp::Erase { to: t, rect } => Some(format!("Erase{}/{}", to(t), rr(rect))),
            Stamp::Line { to: t, from: (h1, v1), end: (h2, v2), pen: (w, h), color } => {
                Some(format!("L{}/{h1},{v1},{h2},{v2}/{w},{h}/{color}", to(t)))
            }
            Stamp::Fill { .. } | Stamp::EndingText { .. } => unreachable!("Sammy's stamp in a Quagmire game"),
            Stamp::Level => None,
        })
        .collect()
}

/// Run a scenario; `allowed`: unported parts it may touch. Returns the
/// frames compared.
fn run(name: &str, allowed: &[&str]) -> Option<usize> {
    run_to(name, allowed, false).map(|(n, _)| n)
}

/// With `stop`: compare until the first frame that needs a part not
/// ported yet (other than `allowed`) and return how far it got and why.
fn run_to(name: &str, allowed: &[&str], stop: bool) -> Option<(usize, Option<String>)> {
    run_limited(name, allowed, stop, usize::MAX)
}

/// As `run_to`, comparing at most `limit` frames.
fn run_limited(name: &str, allowed: &[&str], stop: bool, limit: usize) -> Option<(usize, Option<String>)> {
    let scripts = common::scripts()?;
    let path = common::work_file(&format!("diff/scenarios/{name}.txt"))?;
    let text = std::fs::read_to_string(path).unwrap();
    let head = text.lines().next().unwrap();
    let level: i16 = head.split(" level ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
    let place = head.split(" place ").nth(1).unwrap().split(' ').next().unwrap().to_string();
    let script_text = head.split(" script ").nth(1).unwrap();
    let mut script = std::collections::BTreeMap::new();
    if script_text != "-" {
        for t in script_text.split_whitespace() {
            let (f, s) = t.split_once(':').unwrap();
            script.insert(f.parse::<usize>().unwrap(), s.to_string());
        }
    }
    let mut game = Game::new(scripts, 1);
    let mut input = Input { ticks: 1000, ..Input::default() };
    if level == 0 {
        game.new_game(&input);
    } else {
        game.start_level(level, &input);
    }
    if place != "-" {
        // as run_scenarios.py: 45 frames (or the fourth number), then the
        // robot moved to (x, bottom) on a platform
        let v: Vec<i16> = place.split(',').map(|x| x.parse().unwrap()).collect();
        for _ in 0..v.get(3).copied().unwrap_or(45) {
            step(&mut game, &mut input);
            game.unported = None;
        }
        let r = game.robot.rect;
        game.robot.rect = quagmire_core::rect::Rect::new(v[1] - (r.bottom - r.top), v[0], v[1], v[0] + (r.right - r.left));
        game.robot.platform = v[2];
    }
    let mut frames = 0;
    for (f, raw) in text.lines().skip(1).take(limit).enumerate() {
        // the drawing: " S op;..." at the end, before it the sprite queue:
        // " Q sheet/source/dest;..."
        let (raw, drawn) = raw.split_once(" S ").map(|(a, b)| (a, b)).unwrap_or((raw.trim_end_matches(" S"), ""));
        let (line, queue) = raw.split_once(" Q ").unwrap_or((raw, ""));
        if let Some(s) = script.get(&f) {
            apply(s, &mut input, &mut game);
        }
        step(&mut game, &mut input);
        if let Some(u) = game.unported.take() {
            if !allowed.iter().any(|a| u.starts_with(a)) {
                assert!(stop, "{name} frame {f}: needs {u}");
                return Some((frames, Some(u)));
            }
        }
        let (robot, sounds) = recorded_robot(line);
        assert_eq!(robot_line(&game), robot, "{name} frame {f}");
        // the movers: " M<i> t,l,b,r/t,l,b,r v<speed>" (rects at +2 and +10)
        let movers: Vec<String> = line.split(" M").skip(1).map(|m| m.split(" E").next().unwrap().split(" snd").next().unwrap().trim().to_string()).collect();
        let mine: Vec<String> = (1..=5)
            .filter(|&i| game.level.movers[i].active)
            .map(|i| {
                let m = game.level.movers[i];
                let (r, q) = (m.rect, m.rect2);
                format!("{i} {},{},{},{}/{},{},{},{} v{}", r.top, r.left, r.bottom, r.right, q.top, q.left, q.bottom, q.right, m.speed)
            })
            .collect();
        assert_eq!(mine, movers, "{name} frame {f}: movers");
        // the items still there: " I<i>k<kind>"
        let theirs: Vec<String> = line.split(" I").skip(1).map(|t| t.split(' ').next().unwrap().to_string()).collect();
        let mine: Vec<String> =
            (1..=6).filter(|&i| game.level.items[i].active).map(|i| format!("{i}k{}", game.level.items[i].kind)).collect();
        assert_eq!(mine, theirs, "{name} frame {f}: items");
        // the projectile: " P flag:old/rect s<source> k<kind> t<time> v<vx>,<vy>"
        let theirs = line.split(" P ").nth(1).unwrap().split(" M").next().unwrap().split(" E").next().unwrap().split(" snd").next().unwrap().trim();
        let p = &game.robot;
        let rr = |x: quagmire_core::rect::Rect| format!("{},{},{},{}", x.top, x.left, x.bottom, x.right);
        let mine = format!(
            "{}:{}/{} s{} k{} t{} v{},{}",
            p.throwing as u8, rr(p.p_old), rr(p.p_rect), rr(p.p_source), p.p_kind, p.p_time, p.p_vx, p.p_vy
        );
        assert_eq!(mine, theirs, "{name} frame {f}: projectile");
        // the enemies of the kinds ported: " E<i>k<kind> f<flag>/<+2> s<sub> p<+6>,<+10>,<+12> r<rect> i<source> o<old> z<+38>"
        let theirs: Vec<String> = line
            .split(" E")
            .skip(1)
            .map(|e| e.split(" snd").next().unwrap().trim().to_string())
            .filter(|e| PORTED_KINDS.contains(&e.split_once('k').unwrap().1.split(' ').next().unwrap().parse().unwrap()))
            .collect();
        let mine: Vec<String> = (1..=7)
            .filter(|&i| game.level.enemies[i].active && PORTED_KINDS.contains(&game.level.enemies[i].kind))
            .map(|i| {
                let e = game.level.enemies[i];
                format!(
                    "{i}k{} f{}/{} s{} p{},{},{} r{} i{} o{} z{}",
                    e.kind,
                    e.flag,
                    e.visible as u8,
                    e.sub,
                    e.p6,
                    e.p10,
                    e.p12,
                    rr(e.rect),
                    rr(e.source),
                    rr(e.old_rect),
                    rr(e.zone)
                )
            })
            .collect();
        // kinds not ported draw random numbers too: while one is about, the
        // others' random choices (and sounds) cannot be compared
        let others = game.level.enemies[1..=7].iter().any(|e| e.active && !PORTED_KINDS.contains(&e.kind));
        if !others {
            assert_eq!(mine, theirs, "{name} frame {f}: enemies");
        }
        // the queue (empty in the dump while not playing)
        if !queue.trim().is_empty() || (game.playing && !game.paused) {
            let rr = |x: quagmire_core::rect::Rect| format!("{},{},{},{}", x.top, x.left, x.bottom, x.right);
            let mine: Vec<String> = game
                .sprites
                .iter()
                .map(|s| {
                    let sheet = match s.sheet {
                        Sheet::RobotRight => "R".to_string(),
                        Sheet::RobotLeft => "L".to_string(),
                        Sheet::Mover => "M".to_string(),
                        Sheet::Projectile => "P".to_string(),
                        Sheet::Enemy(k) => format!("E{k}"),
                        Sheet::RobotInvincible(right) => format!("I{}", right as u8),
                        Sheet::Bonus => "B".to_string(),
                        Sheet::Ending => "N".to_string(),
                        Sheet::Hook | Sheet::Rotor => unreachable!("Sammy's sheet in a Quagmire game"),
                    };
                    format!("{sheet}/{}/{}/{}", rr(s.source), rr(s.dest), rr(s.old))
                })
                .collect();
            let theirs: Vec<String> = queue.trim().split(';').filter(|q| !q.is_empty()).map(String::from).collect();
            assert_eq!(mine, theirs, "{name} frame {f}: sprite queue");
        }
        if !others {
            let theirs: Vec<String> = drawn.trim().split(';').filter(|q| !q.is_empty()).map(String::from).collect();
            assert_eq!(stamps(&game), theirs, "{name} frame {f}: drawing");
        }
        let mut mine: Vec<(i16, i16)> = game.sounds.iter().map(|s| (s.id, s.priority)).collect();
        let sounds: Vec<(i16, i16)> = if allowed.contains(&"enemies") && others {
            mine.retain(|(id, _)| !ENEMY_SOUNDS.contains(id));
            sounds.into_iter().filter(|(id, _)| !ENEMY_SOUNDS.contains(id)).collect()
        } else {
            sounds
        };
        assert_eq!(mine, sounds, "{name} frame {f}: sounds");
        frames += 1;
    }
    Some((frames, None))
}

#[test]
fn start_idle() {
    if let Some(n) = run("start_idle", &["enemies"]) {
        eprintln!("start_idle: {n} frames equal");
    }
}

#[test]
fn aiming() {
    if let Some(n) = run("aim_l1", &["enemies"]) {
        eprintln!("aim_l1: {n} frames equal");
    }
}

#[test]
fn aim_bands() {
    // the mouse just above and on every band boundary (28 k - 50)
    if let Some(n) = run("aim_bands_l1", &["enemies"]) {
        eprintln!("aim_bands_l1: {n} frames equal");
    }
}

#[test]
fn rolling() {
    // New Game, turn and roll right, stop; a jump at frame 60 (state 7, not ported yet)
    if let Some((n, why)) = run_to("roll_fall_l1", &["enemies"], true) {
        eprintln!("roll_fall_l1: {n} frames equal, then {why:?}");
        assert!(n >= 61, "turning, rolling and stopping should be equal up to the jump at frame 60");
    }
}

#[test]
fn turning_and_rolling_in_level_2() {
    // level 2, placed on platform 2 facing left: turn right, roll over the items, stop
    if let Some((n, why)) = run_to("items_roll_l2", &["enemies", "movers"], true) {
        eprintln!("items_roll_l2: {n} frames equal, then {why:?}");
        assert_eq!(why, None);
    }
}

#[test]
fn running_jump_onto_the_lift() {
    // level 2: roll right, running jump over the gap onto the lift, ride it
    if let Some((n, why)) = run_to("running_jump_l2", &["enemies"], true) {
        eprintln!("running_jump_l2: {n} frames equal, then {why:?}");
        assert!(n >= 295, "up to the running jump");
    }
}

#[test]
fn hard_landing() {
    // level 2: off platform 2 (y 75) onto platform 1 (y 220): energy - 2 x 15
    if let Some((n, why)) = run_to("hard_landing_l2", &["enemies"], true) {
        eprintln!("hard_landing_l2: {n} frames equal, then {why:?}");
        assert_eq!(why, None);
    }
}

#[test]
fn trap_door() {
    // level 31: roll left over platform 1's trap door, fall through, meet
    // a mine
    if let Some((n, why)) = run_to("trapdoor_l31", &[], true) {
        eprintln!("trapdoor_l31: {n} frames equal, then {why:?}");
        assert_eq!((n, why), (160, None));
    }
}

#[test]
fn walking_off() {
    // level 4: walk left off platform 1 and on (the other walk_* scenarios
    // are in the enemies' tests)
    if let Some((n, why)) = run_to("walk_a_l4", &["enemies"], true) {
        eprintln!("walk_a_l4: {n} frames equal, then {why:?}");
        assert_eq!((n, why), (300, None));
    }
}

#[test]
fn landing_steps_6_and_7() {
    // level 1: a standing jump lands with a last step of 6 (no harm); placed
    // 8 px above the platform, with 7 (energy - 14)
    for name in ["jump6_l1", "jump7_l1"] {
        if let Some((n, why)) = run_to(name, &["enemies"], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (60, None));
        }
    }
}

#[test]
fn ladder() {
    // level 2: up the ladder at platform 1, off at the top, roll, back down
    if let Some((n, why)) = run_to("ladder_l2", &["enemies"], true) {
        eprintln!("ladder_l2: {n} frames equal, then {why:?}");
        assert_eq!((n, why), (330, None));
    }
    // the same, down to the ladder's foot
    if let Some((n, why)) = run_to("ladder_foot_l2", &["enemies"], true) {
        eprintln!("ladder_foot_l2: {n} frames equal, then {why:?}");
        assert_eq!((n, why), (520, None));
    }
    // stop half way, climb on, step off to the left and fall
    if let Some((n, why)) = run_to("ladder_hang_l2", &["enemies"], true) {
        eprintln!("ladder_hang_l2: {n} frames equal, then {why:?}");
        assert_eq!((n, why), (260, None));
    }
    // stop half way, a bit down, step off to the right
    if let Some((n, why)) = run_to("ladder_hang_d_l2", &["enemies"], true) {
        eprintln!("ladder_hang_d_l2: {n} frames equal, then {why:?}");
        assert_eq!((n, why), (200, None));
    }
}

#[test]
fn ladder_edges() {
    // a short tap on up (released in state 20), up and a tap on down at the
    // top, ladders whose ends the climb meets exactly (level 14: 70 px),
    // up while aiming beside a ladder (the arm in the rect)
    for (name, frames) in [
        ("ladder_tap_l2", 80),
        // ladder 2, foot platform 1: the platform set on release differs
        ("ladder_tap_l4", 80),
        ("ladder_top_l2", 300),
        ("ladder_even_l14", 260),
        // ducking at the foot, a witch hits it at frame 240
        ("ladder_even_down_l14", 260),
        ("reach_a_l2", 70),
        ("reach_b_l2", 70),
    ] {
        if let Some((n, why)) = run_limited(name, &["enemies"], true, frames) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn ducking() {
    // level 1: duck, get up; a short duck
    if let Some((n, why)) = run_to("duck_l1", &["enemies"], true) {
        eprintln!("duck_l1: {n} frames equal, then {why:?}");
        assert_eq!((n, why), (160, None));
    }
}

#[test]
fn throwing() {
    // one throw; a second click blows it up in flight; all aims facing
    // right and left (bursting on platforms); all ten projectiles, then up
    // beside the ladder standing (state 0: the arm's reach counts; b and c
    // just outside the reach of 3 and 5 px); the button held: the
    // projectile bursts at t = 8
    for (name, frames) in
        [("throw_l1", 80), ("throw_detonate_l1", 80), ("throw_aims_l1", 380), ("throw_aims_left_l1", 400), ("throw_all_l2", 400), ("throw_all_b_l2", 400), ("throw_all_c_l2", 400), ("throw_hold_l1", 80)]
    {
        if let Some((n, why)) = run_limited(name, &["enemies"], true, frames) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn teleporting() {
    // level 1: under the exit dome, the special key: into the dome,
    // dissolving, level 2 built, appearing there
    if let Some((n, why)) = run_to("teleport_l1", &["enemies"], true) {
        eprintln!("teleport_l1: {n} frames equal, then {why:?}");
        assert_eq!((n, why), (200, None));
    }
}

#[test]
fn picking_up_and_shrugging() {
    // level 2: the special key at an item (taken), roll on, the next one;
    // level 1: the special key under the arrival dome, which does not lead
    // back: a shrug; one item of each kind (take_k<kind>_l<level>; kind
    // 9 empties the energy: the robot disintegrates and appears again;
    // after throws: +5 / +3 and the
    // limit of 10 projectiles (6 + 5 = 11 → 10))
    for (name, frames) in [("items_take_l2", 140), ("shrug_l1", 80), ("take_k3_after6_l2", 260), ("take_k3_after4_l2", 200), ("take_k4_after4_l34", 200), ("take_k2_l7", 60), ("take_k3_l2", 60), ("take_k4_l9", 60), ("take_k6_l21", 60), ("take_k7_l21", 60), ("take_k8_l18", 60), ("take_k9_l17", 120), ("take_k11_l20", 60)] {
        if let Some((n, why)) = run_limited(name, &["enemies"], true, frames) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn walls() {
    // level 13: rolling into the left wall and turning at it, the same at
    // the right wall, a running jump that meets the wall in the air, a roll
    // started at the wall (its first frames go 2 px into it); a projectile
    // through a wall of kind 0 (level 13) and bursting on one of kind 1
    // (level 23; its burst hits the witches at frame 19), and from the
    // right with its left edge at the wall's right edge minus 1 and exactly
    for (name, frames) in [("wall_left_l13", 220), ("wall_right_l13", 220), ("wall_jump_l13", 200), ("wall_restart_l13", 200), ("throw_wall0_l13", 60), ("throw_wall1_l23", 60), ("throw_wall1_left_l23", 50), ("throw_wall1_left2_l23", 50)] {
        if let Some((n, why)) = run_limited(name, &["enemies"], true, frames) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn spikes_and_mines() {
    // level 1: standing on spikes when they come up (energy 0, a life
    // lost), rolling over them at two times, a projectile at them (they are
    // never hit), standing at their edges (placed while they are down) and
    // beside them aiming (the arm is not counted); level 30: rolling onto a
    // large mine; level 2: a projectile at the small mine, its blast's edge
    // (291: hit, 292: not; level 30, the left edge: 149 / 148), aiming
    // beside it, a projectile set off just before it (its burst drifts over
    // the mine and does not set it off)
    for (name, frames) in [
        ("spikes_stand_l1", 200),
        ("spikes_roll_l1", 160),
        ("spikes_roll_b_l1", 160),
        ("spikes_throw_l1", 140),
        ("mine_big_l30", 120),
        ("mine_throw_l2", 120),
        ("mine_spikes_l2", 200),
        ("spikes_edge_a_l1", 60),
        ("spikes_edge_b_l1", 60),
        ("spikes_edge_c_l1", 60),
        ("spikes_edge_d_l1", 60),
        ("spikes_aim_l1", 80),
        ("spikes_aim_b_l1", 80),
        ("mine_edge_a_l2", 70),
        ("mine_edge_b_l2", 70),
        ("mine_arm_l2", 60),
        ("mine_arm_b_l2", 60),
        ("mine_edge_c_l30", 70),
        ("mine_edge_d_l30", 70),
        ("mine_detonate_l2", 80),
    ] {
        // level 30 has a kind 4 below (not ported), far from the robot
        let allowed: &[&str] = if name.ends_with("l30") { &["enemies"] } else { &[] };
        let r = run_to(name, allowed, true);
        if let Some((n, why)) = r {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

/// How far every recorded scenario gets (cargo test -- --ignored survey
/// --nocapture): the first difference or the first part not ported.
#[test]
#[ignore]
fn survey() {
    let Some(dir) = common::work_file("diff/scenarios") else { return };
    let mut names: Vec<String> =
        std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).filter_map(|n| n.strip_suffix(".txt").map(String::from)).collect();
    names.sort();
    std::panic::set_hook(Box::new(|_| {}));
    for name in names {
        let total = std::fs::read_to_string(common::work_file(&format!("diff/scenarios/{name}.txt")).unwrap()).unwrap().lines().count() - 1;
        let n = name.clone();
        match std::panic::catch_unwind(move || run_to(&n, &[], true)) {
            Ok(Some((k, why))) => println!("{name}: {k}/{total} {}", why.unwrap_or_default()),
            Ok(None) => {}
            Err(e) => println!("{name}: DIFF {}", e.downcast_ref::<String>().map(|s| s.lines().next().unwrap_or("").to_string()).unwrap_or_default()),
        }
    }
}

#[test]
fn bats() {
    // level 6: a bat drops and flies about the robot standing still;
    // level 9: walking among four (they touch the robot, which falls off
    // the screen); level 34: projectiles at the bats coming near (a hit:
    // 1500 points, the bat falls off the screen); a falling bat hit again
    // (set by the script): 1500 points every frame until it is gone - an
    // extra life at 10 000, none at 20 000 (four lives at most); a hanging
    // bat hit (it flies off), a falling bat's top reaching 374 (gone below
    // 364 + 10), a bat put level with the robot's top + 20 at its turn
    for (name, frames) in [("watch_k7_l6", 400), ("walk_a_l9", 300), ("walk_d_l9", 300), ("take_k4_l9", 60), ("bat_throw_l34", 450), ("bat_hit_twice_l34", 60), ("bat_hit_hanging_l34", 60), ("bat_gone_l34", 40), ("bat_level_l34", 70)] {
        if let Some((n, why)) = run_to(name, &[], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn barriers() {
    // levels 7, 10, 11, 18: electric barriers firing at random (level 11:
    // +10 = 3, the beam's height chosen at random), the beam emptying the
    // robot's energy (levels 10, 18); level 18: bats put into a beam about
    // to fire (one hit, one just below; at the beam's bottom and right
    // ends exactly, at the lower beam's top - one hit, one not; a falling
    // bat, not hit)
    for (name, frames) in [
        ("watch_k4_l7", 400),
        ("take_k2_l7", 60),
        ("walk_a_l10", 300),
        ("walk_d_l10", 300),
        ("walk_a_l11", 300),
        ("walk_d_l11", 300),
        ("take_k8_l18", 60),
        ("beam_bat_l18", 60),
        ("beam_edge_l18", 60),
        ("beam_low_l18", 60),
        ("beam_fall_l18", 60),
    ] {
        if let Some((n, why)) = run_to(name, &[], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn pistons() {
    // level 19: a piston pushing down and back up, with the robot away,
    // under it, and at its right edge (417: hit, 418: not), three cycles
    // before each push (+10 set to 3); level 24: two long pistons, the
    // robot aiming beside one (the arm not counted), one put where its
    // bottom meets platform height - 4 exactly
    for (name, frames) in [("watch_k10_l19", 400), ("piston_hit_l19", 150), ("piston_edge_a_l19", 150), ("piston_edge_b_l19", 150), ("piston_count_l19", 300), ("watch_k10_l24", 300), ("piston_arm_l24", 200), ("piston_stop_l24", 200)] {
        if let Some((n, why)) = run_to(name, &[], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn bombs() {
    // level 26: bombs thrown at the robot (and the pistons), shot down with
    // projectiles straight up (900 points, the fuse burnt); a longer fuse
    // set by the script (2 right, 1 left: both sides burn); the robot to
    // the right (the bombs steer 3 px a frame that way); set by the script:
    // a bomb held at top 384 (gone only past it), one beside the robot (its
    // rect meets the robot's, not the narrowed one)
    for (name, frames) in [("watch_k11_l26", 400), ("bomb_shoot_l26", 400), ("bomb_fuse_l26", 1000), ("bomb_right_l26", 400), ("bomb_gone_l26", 60), ("bomb_side_l26", 70)] {
        if let Some((n, why)) = run_to(name, &[], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn rockets() {
    // levels 8, 17, 21, 25: rocket launchers (21: a vertical mover); the rockets bounce on platforms
    // and movers, turn at walls, leave the window (back to the launcher)
    // and empty the robot's energy (level 8: placed in their way)
    for (name, frames) in [("watch_k2_l8", 400), ("rocket_hit_l8", 300), ("watch_k2_l17", 800), ("take_k9_l17", 120), ("watch_k2_l25", 800), ("watch_k2_l21", 1500)] {
        if let Some((n, why)) = run_to(name, &[], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn red_robots() {
    // level 36: a red robot walking, firing left and right at the robot
    // (killing it), stunned by a hit set by the script (275 points, 81
    // frames, then on); level 40: projectiles crossing its shot (not hit
    // while its record is the shot)
    for (name, frames) in [("watch_k12_l36", 400), ("redbot_right_l36", 600), ("redbot_stun_l36", 150), ("redbot_throw_l40", 200)] {
        if let Some((n, why)) = run_to(name, &[], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn dragons() {
    // levels 2-4: red dragons walking, turning, touching the robot (-2 a
    // frame); level 3: projectiles at one (100 points, frozen 70 frames;
    // one hit only: it thaws)
    for (name, frames) in [("watch_k3_l3", 400), ("walk_a_l4", 300), ("walk_d_l4", 300), ("ladder_tap_l4", 80), ("dragon_throw_l3", 300), ("dragon_thaw_l3", 300)] {
        if let Some((n, why)) = run_to(name, &[], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn witches() {
    // levels 14, 23: witches flying across, waiting off the window, turning
    // from projectiles (sound 403); set by the script: a hit (500 points,
    // on) and the last hit (2000 points, she drops and is gone, both
    // ways); projectiles straight up; level 14: a witch flying into the robot
    for (name, frames) in [
        ("ladder_even_l14", 260),
        ("watch_k5_l23", 800),
        ("witch_throw_l23", 600),
        ("witch_throw_b_l23", 600),
        ("witch_throw_c_l23", 600),
        ("witch_hit_l23", 200),
        ("witch_kill_l23", 400),
        ("witch_kill_b_l23", 400),
        ("witch_up_l23", 600),
        ("ladder_even_down_l14", 260),
    ] {
        if let Some((n, why)) = run_to(name, &[], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn crawlers() {
    // levels 31, 32: crawlers coming out of their holes, crawling, turning,
    // going back in, touching the robot (-4 a frame); a hit set by the
    // script (50 points a frame while it shrinks); the robot aiming beside
    // a hole (the arm not counted)
    for (name, frames) in [("watch_k6_l31", 400), ("trapdoor_l31", 160), ("watch_k6_l32", 800), ("crawler_hit_l31", 200), ("crawler_arm_l32", 800)] {
        if let Some((n, why)) = run_to(name, &[], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn slicers() {
    // levels 43, 44, 46, 47: slicers rising, chasing, bouncing, turning,
    // killing the robot; level 43: projectiles at one (1000 points), the
    // robot placed to its right with its flag set (it turns both ways)
    for (name, frames) in [
        ("watch_k13_l43", 400),
        ("watch_k13_l44", 800),
        ("watch_k13_l46", 800),
        ("watch_k13_l47", 800),
        ("slicer_throw_l43", 600),
        ("slicer_turn_l43", 200),
    ] {
        if let Some((n, why)) = run_to(name, &[], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn eyeballs() {
    // levels 5, 12, 20: eyeballs blinking and hopping both ways, touching
    // the robot (-4 a frame); a hit set by the script (1150 points, burst)
    for (name, frames) in [("watch_k1_l5", 400), ("watch_k5_l12", 400), ("walk_a_l20", 300), ("walk_d_l20", 300), ("take_k11_l20", 60), ("eye_hit_l5", 100)] {
        if let Some((n, why)) = run_to(name, &[], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn guards() {
    // level 50: the guard standing, striking the robot rolling into its
    // reach, shot (50 points a hit), sinking after its last hit (+6 set to
    // 2 by the script); the robot at its reach's edge (255: out, 256: in)
    for (name, frames) in [("watch_k14_l50", 400), ("guard_walk_l50", 300), ("guard_throw_l50", 400), ("guard_sink_l50", 400), ("guard_edge_a_l50", 100), ("guard_edge_b_l50", 100)] {
        if let Some((n, why)) = run_to(name, &[], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}

#[test]
fn option_cheats() {
    // Option+T twice (refills only the first time), Option+M (the lifts stop,
    // start again at random speed; pressed again too soon: nothing; with T:
    // no refill), Option+G (gravity, a jump after each), Option+S (speed:
    // the repeat guard counts ticks, fewer at full speed), Option+arrows;
    // at full speed (1 tick a frame) M, G, S just at their guards (25, 40: no;
    // 26, 41: yes)
    for (name, frames) in [("cheat_t_l1", 240), ("cheat_m_l2", 220), ("cheat_g_l1", 300), ("cheat_s_l1", 200), ("cheat_arrows_l1", 120), ("cheat_guard_l2", 320)] {
        if let Some((n, why)) = run_to(name, &[], true) {
            eprintln!("{name}: {n} frames equal, then {why:?}");
            assert_eq!((n, why), (frames, None), "{name}");
        }
    }
}
