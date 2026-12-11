//! Continue: the exact state when the game or the program is left, in SDL's
//! pref folder (`Ouro Quagmire/continue/` for Quagmire,
//! `continue-sammy/` for Sammy the Cyclebot): the core's state as JSON
//! (`game.json`, without the level scripts, which come from the pack), the
//! screen's pictures as PNG (`offscreen.png`, `window.png`, ...: they
//! depend on what was drawn into them, so they cannot be made again from
//! the state) and the rest of its state (`screen.json`, when it has one;
//! see [`Kept`]). The rewind timeline goes with it (`timeline/`, see
//! timeline.rs).
//!
//! Saves across versions: `game.json` holds the format it was written in
//! (`{"format": 1, "game": ...}`; a save without one is format 0, the
//! same shape as 1). A save of an older format is brought up to this
//! one step by step ([`upgrade`]) before it is read; a field added to the
//! core's state takes `#[serde(default)]`, so older saves read without a
//! step. The test `the_saved_state_keeps_its_shape` notices every change
//! of the saved types (against `save-format.json`), and
//! `older_saves_still_load` reads the kept samples of every format
//! (`saves/format-N.json`). A save this version cannot read (from a
//! newer version) is not overwritten: it is moved aside first
//! (`continue.unreadable/`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, Result, anyhow};
use quagmire_core::game::Game;
use quagmire_core::level::Script;

use crate::render::Canvas;
use crate::timeline::{Kept, Timeline, marked, png, rescaled, unpng};

/// The games' folders in the pref folder.
pub const QUAGMIRE: &str = "continue";
pub const SAMMY: &str = "continue-sammy";

/// The format the game's state is saved in. Raise it when a change of
/// the core's state is more than an added field with a default (a field
/// renamed, its meaning or type changed), and add the step to
/// [`upgrade`].
pub const FORMAT: u32 = 1;

fn dir(game: &str) -> Option<PathBuf> {
    crate::settings::pref_dir().map(|d| d.join(game))
}

/// The game's state in the format of this version, from a save of any
/// format up to it.
pub fn upgrade(format: u32, game: serde_json::Value) -> Result<serde_json::Value> {
    if format > FORMAT {
        return Err(anyhow!("saved in format {format} by a newer version (this one reads up to {FORMAT})"));
    }
    // the steps, oldest first: `if format < N { game = ...; }` for each
    // format N that changed the shape (none yet: format 0 is format 1
    // without the number)
    Ok(game)
}

/// A game's state as saved (`game.json`, a snapshot's `game`): the
/// format and the state.
pub fn game_to_json(game: &Game) -> Result<serde_json::Value> {
    Ok(serde_json::json!({ "format": FORMAT, "game": serde_json::to_value(game)? }))
}

/// The game's state from what [`game_to_json`] wrote, of any format up to
/// this version's (without its level scripts).
pub fn game_from_json(saved: serde_json::Value) -> Result<Game> {
    let (format, game) = match saved {
        serde_json::Value::Object(mut o) if o.contains_key("format") => {
            let format = o.get("format").and_then(|f| f.as_u64()).ok_or_else(|| anyhow!("a format that is no number"))? as u32;
            (format, o.remove("game").ok_or_else(|| anyhow!("no game"))?)
        }
        // format 0: the state alone
        other => (0, other),
    };
    Ok(serde_json::from_value(upgrade(format, game)?)?)
}

fn read_game(d: &std::path::Path) -> Result<Game> {
    game_from_json(serde_json::from_slice(&std::fs::read(d.join("game.json"))?)?)
}

/// A saved state is there that this version can read.
pub fn exists(game: &str) -> bool {
    dir(game).is_some_and(|d| read_game(&d).is_ok())
}

/// Before a save replaces one this version cannot read (from a newer
/// version, or damaged): move it aside, so it is not lost.
fn keep_unreadable(d: &std::path::Path) {
    if d.join("game.json").exists()
        && let Err(e) = read_game(d)
    {
        let aside = d.with_extension("unreadable");
        let _ = std::fs::remove_dir_all(&aside);
        match std::fs::rename(d, &aside) {
            Ok(()) => eprintln!("the saved game cannot be read ({e:#}): kept in {}", aside.display()),
            Err(r) => eprintln!("the saved game cannot be read ({e:#}) nor moved aside: {r}"),
        }
    }
}

/// Save the game, its screen and the timeline. The game's JSON is written
/// last, so a save cut short leaves the one before it (or none).
pub fn save<S: Kept>(game_folder: &str, game: &Game, screen: &S, timeline: &mut Timeline) -> Result<()> {
    let d = dir(game_folder).ok_or_else(|| anyhow!("no pref folder"))?;
    save_in(&d, game, screen, timeline)
}

pub(crate) fn save_in<S: Kept>(d: &std::path::Path, game: &Game, screen: &S, timeline: &mut Timeline) -> Result<()> {
    let d = d.to_path_buf();
    keep_unreadable(&d);
    std::fs::create_dir_all(&d).with_context(|| d.display().to_string())?;
    // a timeline that cannot be saved does not stop the game being kept
    if let Err(e) = timeline.save(&d.join("timeline")) {
        eprintln!("saving the timeline: {e:#}");
    }
    let pictures = screen.pictures();
    // pictures of an earlier save that this one has not (a sheet the game
    // drew into in another level) would come back on loading
    for entry in std::fs::read_dir(&d)?.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        if let Some(name) = file.strip_suffix(".png")
            && !pictures.iter().any(|(n, _)| n == name)
        {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    for (name, c) in pictures {
        std::fs::write(d.join(format!("{name}.png")), png(c))?;
    }
    let rest = screen.rest();
    let rest_file = d.join("screen.json");
    if rest.is_null() {
        let _ = std::fs::remove_file(rest_file);
    } else {
        std::fs::write(rest_file, serde_json::to_vec(&rest)?)?;
    }
    let tmp = d.join("game.json.new");
    std::fs::write(&tmp, serde_json::to_vec(&game_to_json(game)?)?)?;
    std::fs::rename(&tmp, d.join("game.json"))?;
    Ok(())
}

/// The saved game (with the level scripts of the pack), its screen with
/// its pictures at `scale` (the assets' now) and its timeline (empty if it
/// cannot be read).
pub fn load<S: Kept>(game_folder: &str, scripts: &[Script], scale: usize) -> Result<(Game, S, Timeline)> {
    let d = dir(game_folder).ok_or_else(|| anyhow!("no pref folder"))?;
    load_from(&d, scripts, scale)
}

pub(crate) fn load_from<S: Kept>(d: &std::path::Path, scripts: &[Script], scale: usize) -> Result<(Game, S, Timeline)> {
    let mut game = read_game(d)?;
    game.scripts = scripts.to_vec();
    let mut pictures = BTreeMap::new();
    for entry in std::fs::read_dir(d)?.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        if let Some(name) = file.strip_suffix(".png") {
            pictures.insert(name.to_string(), unpng(&std::fs::read(entry.path())?).with_context(|| file.clone())?);
        }
    }
    let rest = match std::fs::read(d.join("screen.json")) {
        Ok(b) => serde_json::from_slice(&b)?,
        Err(_) => serde_json::Value::Null,
    };
    let screen = S::restored(rescaled(marked(pictures, S::WIDTH)?, scale), rest, &game)?;
    let timeline = Timeline::load(&d.join("timeline")).unwrap_or_else(|e| {
        eprintln!("loading the timeline: {e:#}");
        Timeline::default()
    });
    Ok((game, screen, timeline))
}

/// The saved game without its scripts and the window as it was left (at
/// the scale it was kept at), for the library's preview; `None` when there
/// is none.
pub fn peek<S: Kept>(game_folder: &str) -> Option<(Game, Canvas)> {
    let d = dir(game_folder)?;
    let game = read_game(&d).ok()?;
    let window = unpng(&std::fs::read(d.join("window.png")).ok()?).ok()?;
    let window = marked(BTreeMap::from([("window".to_string(), window)]), S::WIDTH).ok()?.remove("window")?;
    Some((game, window))
}

/// Forget the saved game (the game was won).
pub fn remove(game_folder: &str) {
    if let Some(d) = dir(game_folder) {
        let _ = std::fs::remove_dir_all(d);
    }
}

#[cfg(test)]
mod tests {
    use quagmire_core::game::{Game, Input};
    use std::path::PathBuf;

    /// The test files: `save-format.json` and `saves/` in the crate.
    fn crate_file(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(name)
    }

    /// `OURO_BLESS=1 cargo test` writes the expected files anew.
    fn bless() -> bool {
        std::env::var_os("OURO_BLESS").is_some()
    }

    /// Every type a save holds, field by field (serde-reflection): the
    /// core's state, the records, Sammy's screen rest, the timeline's
    /// index.
    fn shape() -> String {
        use serde_reflection::{Samples, Tracer, TracerConfig};
        let mut tracer = Tracer::new(TracerConfig::default());
        // the enums first: their variants one by one (a new enum in the
        // state fails as MissingVariants: add it here)
        tracer.trace_simple_type::<quagmire_core::input::MenuCommand>().unwrap();
        tracer.trace_simple_type::<quagmire_core::level::Title>().unwrap();
        tracer.trace_simple_type::<quagmire_core::game::Sheet>().unwrap();
        tracer.trace_simple_type::<quagmire_core::game::Surface>().unwrap();
        tracer.trace_simple_type::<quagmire_core::game::Source>().unwrap();
        tracer.trace_simple_type::<quagmire_core::game::Stamp>().unwrap();
        tracer.trace_simple_type::<quagmire_core::draw_sammy::Port>().unwrap();
        tracer.trace_simple_type::<quagmire_core::draw_sammy::Paint>().unwrap();
        tracer.trace_simple_type::<quagmire_core::draw_sammy::Buffer>().unwrap();
        let samples = Samples::new();
        tracer.trace_type::<Game>(&samples).unwrap();
        tracer.trace_type::<crate::records::Records>(&samples).unwrap();
        tracer.trace_type::<crate::sammy_screen::Rest>(&samples).unwrap();
        tracer.trace_type::<crate::timeline::Index>(&samples).unwrap();
        let registry = tracer.registry().unwrap();
        serde_json::to_string_pretty(&registry).unwrap() + "\n"
    }

    /// A save over one this version cannot read keeps that one aside;
    /// the new one loads.
    #[test]
    fn an_unreadable_save_is_kept_aside() {
        let root = std::env::temp_dir().join(format!("ouro-save-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let d = root.join("continue");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("game.json"), r#"{"format": 99, "game": {}}"#).unwrap();
        let game = Game::new(Vec::new(), 1);
        let screen = crate::render::Screen::new();
        let mut timeline = crate::timeline::Timeline::default();
        super::save_in(&d, &game, &screen, &mut timeline).unwrap();
        assert!(std::fs::read_to_string(root.join("continue.unreadable/game.json")).unwrap().contains("99"));
        let (g, _, _) = super::load_from::<crate::render::Screen>(&d, &[], 1).unwrap();
        assert_eq!(g.frames, game.frames);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// What a save holds has not changed since `save-format.json` was
    /// written. When it fails: a field added with `#[serde(default)]` or
    /// one taken away reads older saves as they are - write the file anew
    /// (`OURO_BLESS=1`); anything else (a field renamed, its type or
    /// meaning changed, a variant changed) needs `FORMAT` raised, a step in
    /// `upgrade` and a sample of the new format (`older_saves_still_load`).
    #[test]
    fn the_saved_state_keeps_its_shape() {
        let file = crate_file("save-format.json");
        let now = shape();
        if bless() {
            std::fs::write(&file, &now).unwrap();
        }
        let before = std::fs::read_to_string(&file).unwrap_or_default();
        if before != now {
            let changed: Vec<_> = now.lines().zip(before.lines()).enumerate().filter(|(_, (a, b))| a != b).take(5).map(|(k, (a, b))| format!("line {}: {} (was {})", k + 1, a.trim(), b.trim())).collect();
            panic!("the saved state changed (see this test's comment): {changed:?}");
        }
    }

    /// The samples of every format there was (a new game of each title,
    /// `saves/format-N-*.json`) still load; this format's are written
    /// with `OURO_BLESS=1`.
    #[test]
    fn older_saves_still_load() {
        let dir = crate_file("saves");
        if bless() {
            std::fs::create_dir_all(&dir).unwrap();
            for (name, game) in [("quagmire", Game::new(Vec::new(), 1)), ("sammy", Game::sammy(Vec::new(), 1))] {
                let json = serde_json::to_string_pretty(&super::game_to_json(&game).unwrap()).unwrap();
                std::fs::write(dir.join(format!("format-{}-{name}.json", super::FORMAT)), json).unwrap();
            }
        }
        let mut formats = std::collections::BTreeSet::new();
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let format: u32 = name.strip_prefix("format-").and_then(|n| n.split('-').next()).and_then(|n| n.parse().ok()).unwrap();
            formats.insert(format);
            let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(entry.path()).unwrap()).unwrap();
            let game = super::game_from_json(saved).unwrap_or_else(|e| panic!("{name}: {e:#}"));
            assert_eq!(game.frames, 0, "{name}");
        }
        assert!(formats.contains(&super::FORMAT), "no sample of format {}: OURO_BLESS=1", super::FORMAT);
        // format 0: the state without its number
        let bare = serde_json::to_value(Game::new(Vec::new(), 1)).unwrap();
        assert!(super::game_from_json(bare).is_ok());
        // a newer format is refused
        let newer = serde_json::json!({ "format": super::FORMAT + 1, "game": {} });
        assert!(super::game_from_json(newer).unwrap_err().to_string().contains("newer version"));
    }

    /// A state through JSON plays on exactly as the one it was saved from
    /// (random numbers included).
    #[test]
    fn a_saved_state_plays_on_the_same() {
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"])).unwrap();
        let mut a = Game::new(scripts.clone(), 7);
        a.count_deaths = true;
        a.start_level(34, &Input::default());
        let mut input = Input { ticks: 1000, ..Input::default() };
        for _ in 0..200 {
            a.frame(&input);
            input.ticks += 2;
        }
        let mut b: Game = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
        b.scripts = scripts;
        // walk right and jump now and then, so the robot meets the bats
        for f in 0..600 {
            input.keymap = [0; 16];
            input.keymap[0] |= 1 << 2; // d
            if f % 50 < 5 {
                input.keymap[6] |= 1 << 1; // space (0x31)
            }
            a.frame(&input);
            b.frame(&input);
            input.ticks += 2;
            assert_eq!(format!("{:?}{:?}{:?}", a.robot, a.level, a.rng), format!("{:?}{:?}{:?}", b.robot, b.level, b.rng), "frame {f}");
            assert_eq!(a.stamps, b.stamps);
        }
    }
}

