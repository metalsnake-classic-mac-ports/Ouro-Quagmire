//! The options page of both games' menus (ouro-ui's `options`, the Ouro
//! ports' rule 9): the sound (the original's Game → Sound), the picture's
//! scaling, full screen and whether a pack added is switched on (the
//! port's), the keys page, and with `--debug`
//! the options for comparing with the original (the platform edges, the
//! crawler's frames; BUGS.md). One setting for both games.

use ouro_ui::options::{Row, on_off};

use crate::settings::{Scaling, Settings};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Sound,
    Scaling,
    Fullscreen,
    /// A pack added in the game library switched on at once
    PacksOn,
    /// The keys page
    Keys,
    Edge,
    Crawler,
    /// Everything but the keys back to the defaults
    Defaults,
}

/// The rows; the debug options only with `--debug`.
pub fn items(debug: bool) -> Vec<Item> {
    let mut v = vec![Item::Sound, Item::Scaling, Item::Fullscreen, Item::PacksOn, Item::Keys];
    if debug {
        v.extend([Item::Edge, Item::Crawler]);
    }
    v.push(Item::Defaults);
    v
}

pub fn rows(items: &[Item], s: &Settings) -> Vec<Row> {
    items
        .iter()
        .map(|i| match i {
            Item::Sound => Row::setting("Sound", on_off(s.sound), "The game's sounds"),
            Item::Scaling => Row::setting(
                "Scaling",
                s.scaling.name(),
                match s.scaling {
                    Scaling::Whole => "Always sharp; with a high-res pack maybe smaller - Fill: larger",
                    Scaling::Fill => "As large as the window allows, smoothed in between",
                    Scaling::Original => "Not scaled: one pixel of the original per point",
                },
            ),
            Item::Fullscreen => Row::setting("Full Screen", on_off(s.fullscreen), "The whole screen, or a window"),
            Item::PacksOn => Row::setting("Packs Added", if s.packs_on { "Switched On" } else { "Left Off" }, "A pack added in the game library is used at once, or left off"),
            Item::Keys => Row::action("Set Controls...", "The keys and gamepad buttons of both games"),
            // BUGS.md: the original leaves the red platforms' right ends
            // with a white top edge
            Item::Edge => Row::setting("Platform Edges", s.edge.name(), "Debug: the red platforms' edges as the original draws them, or fixed"),
            // BUGS.md: the original never shows the crawler's middle frame
            Item::Crawler => Row::setting("Crawler Frames", if s.fix_crawler { "Fixed" } else { "Original" }, "Debug: the crawler's middle frame shown, or never as in the original"),
            Item::Defaults => Row::action("Defaults", "Sound, scaling, full screen and packs as at first (the keys stay)"),
        })
        .collect()
}

/// Step a setting by `step` (-1 back, 1 on); all have two or three values.
pub fn change(s: &mut Settings, item: Item, step: i32) {
    match item {
        Item::Sound => s.sound = !s.sound,
        Item::Scaling => {
            let all = crate::settings::Scaling::ALL;
            let k = all.iter().position(|&sc| sc == s.scaling).unwrap_or(0) as i32;
            s.scaling = all[(k + step).rem_euclid(all.len() as i32) as usize];
        }
        Item::Fullscreen => s.fullscreen = !s.fullscreen,
        Item::PacksOn => s.packs_on = !s.packs_on,
        Item::Edge => {
            let all = crate::settings::Edge::ALL;
            let k = all.iter().position(|&e| e == s.edge).unwrap_or(0) as i32;
            s.edge = all[(k + step).rem_euclid(all.len() as i32) as usize];
        }
        Item::Crawler => s.fix_crawler = !s.fix_crawler,
        Item::Defaults => {
            let d = Settings::default();
            *s = Settings { sound: d.sound, scaling: d.scaling, fullscreen: d.fullscreen, packs_on: d.packs_on, ..*s };
        }
        Item::Keys => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Edge;

    #[test]
    fn steps_and_defaults() {
        let mut s = Settings::default();
        change(&mut s, Item::Edge, 1);
        assert_eq!(s.edge, Edge::Original, "round the end");
        change(&mut s, Item::Edge, -1);
        assert_eq!(s.edge, Edge::Full);
        change(&mut s, Item::Scaling, -1);
        assert_eq!(s.scaling, crate::settings::Scaling::Original, "round the start");
        change(&mut s, Item::Scaling, -1);
        assert_eq!(s.scaling, crate::settings::Scaling::Fill);
        change(&mut s, Item::Sound, 1);
        s.keys[0] = sdl3::keyboard::Scancode::J;
        change(&mut s, Item::Defaults, 1);
        assert!(s.scaling == crate::settings::Scaling::Whole && s.sound);
        assert_eq!(s.keys[0], sdl3::keyboard::Scancode::J, "the keys stay");
        assert!(!items(false).contains(&Item::Edge));
        assert_eq!(rows(&items(true), &s).len(), 8);
    }
}
