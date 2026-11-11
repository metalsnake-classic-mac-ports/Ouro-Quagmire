//! The game frame by frame against the original's: scenario dumps of the
//! original's main loop run in Unicorn (`re/tools/run_scenarios.py` →
//! `re/work/diff/scenarios/NAME.txt`, Random from seed 1) - the same
//! script played into the port, the robot's fields and the sounds
//! compared every frame. Each scenario names the parts of the original
//! not ported yet that it may touch without affecting what is compared.

mod common;

use quagmire_core::game::{Game, Input};

/// Key names of the scenario scripts → Mac key codes.
fn key(name: &str) -> Option<usize> {
    Some(match name {
        "a" => 0x00,
        "s" => 0x01,
        "d" => 0x02,
        "w" => 0x0d,
        "q" => 0x0c,
        "space" | " " => 0x31,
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

fn recorded_robot(line: &str) -> (String, Vec<i16>) {
    let rest = line.split_once(' ').unwrap().1;
    let robot = rest.split(" P ").next().unwrap().split(" I").next().unwrap().to_string();
    let sounds = line.split(" snd ").nth(1).map(|s| s.split(',').map(|v| v.trim().parse().unwrap()).collect()).unwrap_or_default();
    (robot, sounds)
}

/// Run a scenario; `allowed`: unported parts it may touch. Returns the
/// frames compared.
fn run(name: &str, allowed: &[&str]) -> Option<usize> {
    let scripts = common::scripts()?;
    let path = common::work_file(&format!("diff/scenarios/{name}.txt"))?;
    let text = std::fs::read_to_string(path).unwrap();
    let head = text.lines().next().unwrap();
    let level: i16 = head.split(" level ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
    assert_eq!(level, 0, "{name}: only New Game scenarios so far");
    let script_text = head.split(" script ").nth(1).unwrap();
    let mut script = std::collections::BTreeMap::new();
    if script_text != "-" {
        for t in script_text.split_whitespace() {
            let (f, s) = t.split_once(':').unwrap();
            script.insert(f.parse::<usize>().unwrap(), s.to_string());
        }
    }
    let mut game = Game::new(scripts, 1);
    let mut input = Input::default();
    game.new_game(&input);
    let mut frames = 0;
    for (f, line) in text.lines().skip(1).enumerate() {
        if let Some(s) = script.get(&f) {
            apply(s, &mut input);
        }
        game.frame(&input);
        if let Some(u) = &game.unported {
            assert!(allowed.iter().any(|a| u.starts_with(a)), "{name} frame {f}: needs {u}");
            game.unported = None;
        }
        let (robot, sounds) = recorded_robot(line);
        assert_eq!(robot_line(&game), robot, "{name} frame {f}");
        let mine: Vec<i16> = game.sounds.iter().map(|s| s.id).collect();
        assert_eq!(mine, sounds, "{name} frame {f}: sounds");
        frames += 1;
    }
    Some(frames)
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
