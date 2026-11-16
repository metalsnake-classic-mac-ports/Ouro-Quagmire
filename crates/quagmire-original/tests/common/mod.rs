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

