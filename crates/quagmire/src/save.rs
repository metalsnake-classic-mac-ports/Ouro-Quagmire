//! Continue: the exact state when the game or the program is left, in SDL's
//! pref folder (`Ouro Quagmire/continue/`): the core's state as JSON
//! (`game.json`, without the level scripts, which come from the pack) and
//! the two pictures the original keeps, the level's offscreen and the
//! window, as PNG (they depend on what was drawn into them, so they cannot
//! be made again from the state). The rewind timeline goes with it
//! (`continue/timeline/`, see timeline.rs).

use std::path::PathBuf;

use anyhow::{Context, Result, anyhow};
use quagmire_core::game::Game;
use quagmire_core::level::Script;
use quagmire_data::pack::{Image, decode_png, encode_png};

use crate::render::{Canvas, HEIGHT, Screen, WIDTH};
use crate::timeline::Timeline;

const FOLDER: &str = "Ouro Quagmire";

fn dir() -> Option<PathBuf> {
    sdl3::filesystem::get_pref_path("", FOLDER).ok().map(|d| d.join("continue"))
}

/// A saved state is there that this version can read (a save from an
/// older version may not be: the core's state changed).
pub fn exists() -> bool {
    dir().and_then(|d| std::fs::read(d.join("game.json")).ok()).is_some_and(|b| serde_json::from_slice::<Game>(&b).is_ok())
}

fn png(c: &Canvas) -> Vec<u8> {
    let rgba = c.rgb.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect();
    encode_png(&Image { width: c.width, height: c.height, rgba }, false)
}

fn canvas(data: &[u8]) -> Result<Canvas> {
    let img = decode_png(data)?;
    if (img.width, img.height) != (WIDTH, HEIGHT) {
        return Err(anyhow!("picture of {} x {}", img.width, img.height));
    }
    let mut c = Canvas::new(WIDTH, HEIGHT);
    for (k, p) in img.rgba.chunks_exact(4).enumerate() {
        c.rgb[k] = [p[0], p[1], p[2]];
    }
    Ok(c)
}

/// Save the game, its pictures and the timeline. The game's JSON is
/// written last, so a save cut short leaves the one before it (or none).
pub fn save(game: &Game, screen: &Screen, timeline: &mut Timeline) -> Result<()> {
    let d = dir().ok_or_else(|| anyhow!("no pref folder"))?;
    std::fs::create_dir_all(&d).with_context(|| d.display().to_string())?;
    // a timeline that cannot be saved does not stop the game being kept
    if let Err(e) = timeline.save(&d.join("timeline")) {
        eprintln!("saving the timeline: {e:#}");
    }
    std::fs::write(d.join("offscreen.png"), png(&screen.offscreen))?;
    std::fs::write(d.join("window.png"), png(&screen.window))?;
    let json = serde_json::to_vec(game)?;
    let tmp = d.join("game.json.new");
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, d.join("game.json"))?;
    Ok(())
}

/// The saved game (with the level scripts of the pack), its screen and its
/// timeline (empty if it cannot be read).
pub fn load(scripts: &[Script]) -> Result<(Game, Screen, Timeline)> {
    let d = dir().ok_or_else(|| anyhow!("no pref folder"))?;
    let mut game: Game = serde_json::from_slice(&std::fs::read(d.join("game.json"))?)?;
    game.scripts = scripts.to_vec();
    let offscreen = canvas(&std::fs::read(d.join("offscreen.png"))?)?;
    let window = canvas(&std::fs::read(d.join("window.png"))?)?;
    let screen = Screen::restored(offscreen, window, game.picture_serial);
    let timeline = Timeline::load(&d.join("timeline")).unwrap_or_else(|e| {
        eprintln!("loading the timeline: {e:#}");
        Timeline::default()
    });
    Ok((game, screen, timeline))
}

/// The saved game without its scripts and the window as it was left, for
/// the library's preview; `None` when there is none.
pub fn peek() -> Option<(Game, Canvas)> {
    let d = dir()?;
    let game: Game = serde_json::from_slice(&std::fs::read(d.join("game.json")).ok()?).ok()?;
    let window = canvas(&std::fs::read(d.join("window.png")).ok()?).ok()?;
    Some((game, window))
}

/// Forget the saved game (the game was won).
pub fn remove() {
    if let Some(d) = dir() {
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

