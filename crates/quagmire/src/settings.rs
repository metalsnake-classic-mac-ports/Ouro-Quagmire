//! The settings kept between runs, in SDL's pref folder
//! (`Ouro Quagmire/settings.json`): for now the keys, as the original kept
//! them in its "Quagmire Prefs" (seg1:0x510e) - written by the keys
//! dialog's Save Settings only, as there.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

const FOLDER: &str = "Ouro Quagmire";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// left, right, down, up, jump, special (characters, as `Game::keys`)
    pub keys: [i16; 6],
}

impl Default for Settings {
    fn default() -> Settings {
        // the original's defaults (seg1:0x4fbe)
        Settings { keys: [b'a' as i16, b'd' as i16, b's' as i16, b'w' as i16, b' ' as i16, b'q' as i16] }
    }
}

fn path() -> Option<PathBuf> {
    sdl3::filesystem::get_pref_path("", FOLDER).ok().map(|d| d.join("settings.json"))
}

impl Settings {
    /// The saved settings; keys that the dialog could not have chosen (an
    /// edited file) give the defaults.
    pub fn load() -> Settings {
        let s: Settings = path().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let mut seen = s.keys.to_vec();
        seen.sort_unstable();
        seen.dedup();
        let valid = seen.len() == 6 && s.keys.iter().all(|&c| quagmire_core::controls::key_index(c).is_some());
        if valid { s } else { Settings::default() }
    }

    pub fn save(&self) {
        let Some(p) = path() else { return };
        match serde_json::to_vec_pretty(self) {
            Ok(b) => {
                if let Err(e) = std::fs::write(&p, b) {
                    eprintln!("{}: {e}", p.display());
                }
            }
            Err(e) => eprintln!("settings: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_the_cores() {
        let g = quagmire_core::game::Game::new(Vec::new(), 1);
        assert_eq!(Settings::default().keys, g.keys);
    }
}
