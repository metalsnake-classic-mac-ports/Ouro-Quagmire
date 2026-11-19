//! Continue: the exact state when the game or the program is left, in SDL's
//! pref folder (`Ouro Quagmire/continue/` for Quagmire,
//! `continue-sammy/` for Sammy the Cyclebot): the core's state as JSON
//! (`game.json`, without the level scripts, which come from the pack), the
//! screen's pictures as PNG (`offscreen.png`, `window.png`, ...: they
//! depend on what was drawn into them, so they cannot be made again from
//! the state) and the rest of its state (`screen.json`, when it has one;
//! see [`Kept`]). The rewind timeline goes with it (`timeline/`, see
//! timeline.rs).

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, Result, anyhow};
use quagmire_core::game::Game;
use quagmire_core::level::Script;

use crate::render::Canvas;
use crate::timeline::{Kept, Timeline, png, unpng};

const FOLDER: &str = "Ouro Quagmire";
/// The games' folders in the pref folder.
pub const QUAGMIRE: &str = "continue";
pub const SAMMY: &str = "continue-sammy";

fn dir(game: &str) -> Option<PathBuf> {
    sdl3::filesystem::get_pref_path("", FOLDER).ok().map(|d| d.join(game))
}

/// A saved state is there that this version can read (a save from an
/// older version may not be: the core's state changed).
pub fn exists(game: &str) -> bool {
    dir(game).and_then(|d| std::fs::read(d.join("game.json")).ok()).is_some_and(|b| serde_json::from_slice::<Game>(&b).is_ok())
}

/// Save the game, its screen and the timeline. The game's JSON is written
/// last, so a save cut short leaves the one before it (or none).
pub fn save<S: Kept>(game_folder: &str, game: &Game, screen: &S, timeline: &mut Timeline) -> Result<()> {
    let d = dir(game_folder).ok_or_else(|| anyhow!("no pref folder"))?;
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
    std::fs::write(&tmp, serde_json::to_vec(game)?)?;
    std::fs::rename(&tmp, d.join("game.json"))?;
    Ok(())
}

/// The saved game (with the level scripts of the pack), its screen and its
/// timeline (empty if it cannot be read).
pub fn load<S: Kept>(game_folder: &str, scripts: &[Script]) -> Result<(Game, S, Timeline)> {
    let d = dir(game_folder).ok_or_else(|| anyhow!("no pref folder"))?;
    let mut game: Game = serde_json::from_slice(&std::fs::read(d.join("game.json"))?)?;
    game.scripts = scripts.to_vec();
    let mut pictures = BTreeMap::new();
    for entry in std::fs::read_dir(&d)?.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        if let Some(name) = file.strip_suffix(".png") {
            pictures.insert(name.to_string(), unpng(&std::fs::read(entry.path())?).with_context(|| file.clone())?);
        }
    }
    let rest = match std::fs::read(d.join("screen.json")) {
        Ok(b) => serde_json::from_slice(&b)?,
        Err(_) => serde_json::Value::Null,
    };
    let screen = S::restored(pictures, rest, &game)?;
    let timeline = Timeline::load(&d.join("timeline")).unwrap_or_else(|e| {
        eprintln!("loading the timeline: {e:#}");
        Timeline::default()
    });
    Ok((game, screen, timeline))
}

/// The saved game without its scripts and the window as it was left, for
/// the library's preview; `None` when there is none.
pub fn peek(game_folder: &str) -> Option<(Game, Canvas)> {
    let d = dir(game_folder)?;
    let game: Game = serde_json::from_slice(&std::fs::read(d.join("game.json")).ok()?).ok()?;
    let window = unpng(&std::fs::read(d.join("window.png")).ok()?).ok()?;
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
