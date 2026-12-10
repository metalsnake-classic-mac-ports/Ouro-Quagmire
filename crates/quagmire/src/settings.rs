//! The settings kept between runs, in SDL's pref folder
//! (`Ouro Quagmire/settings.txt`, `name = value` lines as in S.C.Out): for
//! the game keys and pad buttons, the sound, the picture's scaling and full
//! screen (both games share them). The original kept its keys in "Quagmire Prefs"
//! (seg1:0x510e) and set them in its own dialog (Set Controls, NOTES.md);
//! the port sets them in a modern menu page instead (the Ouro ports' rule:
//! any key, a key in use is swapped), with a gamepad's buttons beside them
//! (`pad_left = dpleft` ..., `pad_throw = righttrigger`).

use std::path::PathBuf;

use sdl3::gamepad::{Axis, Button};
use sdl3::keyboard::Scancode;

use crate::pad::PadInput;

const FOLDER: &str = "Ouro Quagmire";
const FILE: &str = "settings.txt";

/// The game keys: left, right, down, up, jump, special (the order of the
/// core's `Game::keys`); their names in the settings file.
pub const KEYS: usize = 6;
pub const KEY_NAMES: [&str; KEYS] = ["left", "right", "down", "up", "jump", "special"];

/// The gamepad's bindings: the six actions, then throwing (the mouse
/// button's part).
pub const PAD: usize = KEYS + 1;
pub const PAD_NAMES: [&str; PAD] = ["pad_left", "pad_right", "pad_down", "pad_up", "pad_jump", "pad_special", "pad_throw"];
pub const DEFAULT_PAD: [PadInput; PAD] = [
    PadInput::Button(Button::DPadLeft),
    PadInput::Button(Button::DPadRight),
    PadInput::Button(Button::DPadDown),
    PadInput::Button(Button::DPadUp),
    PadInput::Button(Button::South),
    PadInput::Button(Button::East),
    PadInput::Trigger(Axis::TriggerRight),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub keys: [Scancode; KEYS],
    pub pad: [PadInput; PAD],
    /// The platform-edge option (BUGS.md; Debug submenu; saved as
    /// `debug_platform_edge = original | fixed` only when not the default)
    pub edge: Edge,
    /// The crawler's middle frame shown (BUGS.md; Debug submenu; saved as
    /// `debug_crawler = original` only when not the default, fixed)
    pub fix_crawler: bool,
    /// The sound on (the original's Game → Sound, not kept by it)
    pub sound: bool,
    /// How the picture is scaled to the window (the port's; `scaling =
    /// whole | fill | original`)
    pub scaling: Scaling,
    pub fullscreen: bool,
    /// A pack added in the game library is switched on at once (the
    /// port's; `packs_on = on | off`)
    pub packs_on: bool,
}

/// How the picture is scaled to the window or the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scaling {
    /// By the largest whole multiple that fits (sharp pixels).
    Whole,
    /// As large as fits, keeping the shape.
    Fill,
    /// Not at all: one pixel of the original is one point of the screen,
    /// in the middle (cut off if the window is smaller).
    Original,
}

impl Scaling {
    pub const ALL: [Scaling; 3] = [Scaling::Whole, Scaling::Fill, Scaling::Original];

    pub fn name(self) -> &'static str {
        match self {
            Scaling::Whole => "Whole multiples (sharp)",
            Scaling::Fill => "Fill the window",
            Scaling::Original => "Original size",
        }
    }

    /// The word in the settings file.
    fn word(self) -> &'static str {
        match self {
            Scaling::Whole => "whole",
            Scaling::Fill => "fill",
            Scaling::Original => "original",
        }
    }
}

/// How sheet 133 is drawn: as the original (its region leaves out some
/// pixels, drawn white), with the red platforms' right ends' top edge
/// drawn (Fixed), or with every pixel the region leaves out drawn (Full:
/// also the middle pieces' top edge and 7 px of an item).
/// Full Fixed is the default (decided 2026-11-13).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edge {
    Original,
    Fixed,
    #[default]
    Full,
}

impl Edge {
    pub const ALL: [Edge; 3] = [Edge::Original, Edge::Fixed, Edge::Full];

    pub fn name(self) -> &'static str {
        match self {
            Edge::Original => "Original",
            Edge::Fixed => "Fixed",
            Edge::Full => "Full Fixed",
        }
    }

    /// In the settings file.
    pub fn id(self) -> &'static str {
        match self {
            Edge::Original => "original",
            Edge::Fixed => "fixed",
            Edge::Full => "full",
        }
    }
}

/// The original's defaults (seg1:0x4fbe): A D S W, Space, Q - by
/// position, so the left hand stays on them while the right one aims with
/// the mouse.
pub const DEFAULT_KEYS: [Scancode; KEYS] = [Scancode::A, Scancode::D, Scancode::S, Scancode::W, Scancode::Space, Scancode::Q];

impl Default for Settings {
    fn default() -> Settings {
        Settings { keys: DEFAULT_KEYS, pad: DEFAULT_PAD, edge: Edge::Full, fix_crawler: true, sound: true, scaling: Scaling::Whole, fullscreen: false, packs_on: true }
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

/// The folder for everything the game keeps (settings, records, the kept
/// game ...): `OURO_PREFS` if set (tests, a fresh start, someone's state
/// to look at; made if missing), else SDL's preference folder.
pub fn pref_dir() -> Option<PathBuf> {
    match std::env::var_os("OURO_PREFS") {
        Some(dir) => {
            let dir = PathBuf::from(dir);
            std::fs::create_dir_all(&dir).ok()?;
            Some(dir)
        }
        None => sdl3::filesystem::get_pref_path("", FOLDER).ok(),
    }
}

fn path() -> Option<PathBuf> {
    pref_dir().map(|d| d.join(FILE))
}

impl Settings {
    /// The saved settings, or the defaults (for each line not there or not
    /// understood).
    pub fn load() -> Settings {
        path().and_then(|p| std::fs::read_to_string(p).ok()).map_or_else(Settings::default, |t| Settings::parse(&t))
    }

    /// Settings from the file's text.
    fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let Some((name, value)) = line.split_once('=') else { continue };
            if let Some(i) = KEY_NAMES.iter().position(|k| k.eq_ignore_ascii_case(name.trim()))
                && let Some(code) = Scancode::from_name(value.trim()).filter(|&c| !reserved(c))
            {
                s.set_key(i, code);
            }
            if let Some(i) = PAD_NAMES.iter().position(|k| k.eq_ignore_ascii_case(name.trim()))
                && let Some(p) = PadInput::from_id(value.trim()).filter(|&p| !crate::pad::reserved(p))
            {
                s.set_pad(i, p);
            }
            // the old `platform_edge` (saved by everyone while Original
            // was the default) is not read: Full Fixed applies to all
            if name.trim() == "debug_platform_edge" {
                s.edge = Edge::ALL.into_iter().find(|e| e.id() == value.trim()).unwrap_or_default();
            }
            if name.trim() == "debug_crawler" {
                s.fix_crawler = value.trim() != "original";
            }
            match (name.trim(), value.trim()) {
                ("sound", v) => s.sound = v != "off",
                ("scaling", v) => s.scaling = Scaling::ALL.into_iter().find(|sc| sc.word() == v).unwrap_or(Scaling::Whole),
                ("fullscreen", v) => s.fullscreen = v == "on",
                ("packs_on", v) => s.packs_on = v != "off",
                _ => {}
            }
        }
        s
    }

    pub fn save(&self) {
        let Some(p) = path() else { return };
        if let Err(e) = std::fs::write(&p, self.text()) {
            eprintln!("cannot save the settings to {}: {e}", p.display());
        }
    }

    /// The settings file's text.
    fn text(&self) -> String {
        let mut text: String = KEY_NAMES.iter().zip(self.keys).map(|(n, k)| format!("{n} = {}\n", k.name())).collect();
        text.extend(PAD_NAMES.iter().zip(self.pad).map(|(n, p)| format!("{n} = {}\n", p.id())));
        let on = |b: bool| if b { "on" } else { "off" };
        text.push_str(&format!(
            "sound = {}\nscaling = {}\nfullscreen = {}\npacks_on = {}\n",
            on(self.sound),
            self.scaling.word(),
            on(self.fullscreen),
            on(self.packs_on)
        ));
        if self.edge != Edge::default() {
            text.push_str(&format!("debug_platform_edge = {}\n", self.edge.id()));
        }
        if !self.fix_crawler {
            text.push_str("debug_crawler = original\n");
        }
        text
    }

    /// Give `action` the key `code`; an action that had it gets the old key
    /// of `action`, so no key does two things (as in S.C.Out).
    pub fn set_key(&mut self, action: usize, code: Scancode) {
        if let Some(other) = self.keys.iter().position(|&k| k == code) {
            self.keys[other] = self.keys[action];
        }
        self.keys[action] = code;
    }

    /// The same for a gamepad input (`action` 6: throwing).
    pub fn set_pad(&mut self, action: usize, input: PadInput) {
        if let Some(other) = self.pad.iter().position(|&p| p == input) {
            self.pad[other] = self.pad[action];
        }
        self.pad[action] = input;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_through_the_file() {
        let mut s = Settings { sound: false, scaling: Scaling::Original, fullscreen: true, packs_on: false, edge: Edge::Original, fix_crawler: false, ..Settings::default() };
        s.set_key(0, Scancode::J);
        assert_eq!(Settings::parse(&s.text()), s);
        assert_eq!(Settings::parse(""), Settings::default());
    }

    #[test]
    fn a_key_in_use_is_swapped() {
        let mut s = Settings::default();
        s.set_key(0, Scancode::D);
        assert_eq!(&s.keys[..2], &[Scancode::D, Scancode::A]);
        s.set_key(4, Scancode::Up);
        assert_eq!(s.keys[4], Scancode::Up);
    }

    #[test]
    fn a_pad_button_in_use_is_swapped() {
        let mut s = Settings::default();
        s.set_pad(6, PadInput::Button(Button::South));
        assert_eq!(s.pad[6], PadInput::Button(Button::South));
        assert_eq!(s.pad[4], PadInput::Trigger(Axis::TriggerRight));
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
