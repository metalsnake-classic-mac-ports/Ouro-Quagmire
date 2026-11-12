//! The settings kept between runs, in SDL's pref folder
//! (`Ouro Quagmire/settings.txt`, `name = value` lines as in S.C.Out): for
//! now the game keys. The original kept its keys in "Quagmire Prefs"
//! (seg1:0x510e) and set them in its own dialog (Set Controls, NOTES.md);
//! the port sets them in a modern menu page instead (the Ouro ports' rule:
//! any key, a key in use is swapped).

use std::path::PathBuf;

use sdl3::keyboard::Scancode;

const FOLDER: &str = "Ouro Quagmire";
const FILE: &str = "settings.txt";

/// The game keys: left, right, down, up, jump, special (the order of the
/// core's `Game::keys`); their names in the settings file.
pub const KEYS: usize = 6;
pub const KEY_NAMES: [&str; KEYS] = ["left", "right", "down", "up", "jump", "special"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub keys: [Scancode; KEYS],
}

/// The original's defaults (seg1:0x4fbe): A D S W, Space, Q - by
/// position, so the left hand stays on them while the right one aims with
/// the mouse.
pub const DEFAULT_KEYS: [Scancode; KEYS] = [Scancode::A, Scancode::D, Scancode::S, Scancode::W, Scancode::Space, Scancode::Q];

impl Default for Settings {
    fn default() -> Settings {
        Settings { keys: DEFAULT_KEYS }
    }
}

/// Keys a game action cannot have: the menu (Escape), the timeline
/// (Backspace), and the modifiers of the shortcuts (Command / Ctrl) and the
/// cheats (Option).
pub fn reserved(sc: Scancode) -> bool {
    matches!(
        sc,
        Scancode::Escape | Scancode::Backspace | Scancode::LGui | Scancode::RGui | Scancode::LAlt | Scancode::RAlt | Scancode::LCtrl | Scancode::RCtrl
    )
}

fn path() -> Option<PathBuf> {
    sdl3::filesystem::get_pref_path("", FOLDER).ok().map(|d| d.join(FILE))
}

impl Settings {
    /// The saved settings, or the defaults (for each line not there or not
    /// understood).
    pub fn load() -> Settings {
        let mut s = Settings::default();
        let Some(text) = path().and_then(|p| std::fs::read_to_string(p).ok()) else { return s };
        for line in text.lines() {
            let Some((name, value)) = line.split_once('=') else { continue };
            if let Some(i) = KEY_NAMES.iter().position(|k| k.eq_ignore_ascii_case(name.trim()))
                && let Some(code) = Scancode::from_name(value.trim()).filter(|&c| !reserved(c))
            {
                s.set_key(i, code);
            }
        }
        s
    }

    pub fn save(&self) {
        let Some(p) = path() else { return };
        let text: String = KEY_NAMES.iter().zip(self.keys).map(|(n, k)| format!("{n} = {}\n", k.name())).collect();
        if let Err(e) = std::fs::write(&p, text) {
            eprintln!("cannot save the settings to {}: {e}", p.display());
        }
    }

    /// Give `action` the key `code`; an action that had it gets the old key
    /// of `action`, so no key does two things (as in S.C.Out).
    pub fn set_key(&mut self, action: usize, code: Scancode) {
        if let Some(other) = self.keys.iter().position(|&k| k == code) {
            self.keys[other] = self.keys[action];
        }
        self.keys[action] = code;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_in_use_is_swapped() {
        let mut s = Settings::default();
        s.set_key(0, Scancode::D);
        assert_eq!(&s.keys[..2], &[Scancode::D, Scancode::A]);
        s.set_key(4, Scancode::Up);
        assert_eq!(s.keys[4], Scancode::Up);
    }

    /// The defaults are the core's keys (the original's).
    #[test]
    fn defaults_are_the_cores() {
        let g = quagmire_core::game::Game::new(Vec::new(), 1);
        for (sc, c) in DEFAULT_KEYS.iter().zip(g.keys) {
            let code = crate::keys::mac_code(*sc).unwrap();
            assert_eq!(quagmire_core::input::char_to_key(c), Some(usize::from(code)), "{sc:?}");
        }
    }
}
