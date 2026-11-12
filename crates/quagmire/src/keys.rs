//! The keyboard as the original's `GetKeys` map (Mac virtual key codes).
//! Letters go by the keyboard layout (a German Z is the Mac's Z), all other
//! keys by their position on a US keyboard.

use sdl3::keyboard::{KeyboardState, Keycode, Scancode};
use sdl3::sys::keycode::SDL_KMOD_NONE;

/// Mac key codes of the letters a..z (US positions).
const LETTERS: [u8; 26] = [
    0x00, 0x0B, 0x08, 0x02, 0x0E, 0x03, 0x05, 0x04, 0x22, 0x26, 0x28, 0x25, 0x2E, 0x2D, 0x1F, 0x23, 0x0C, 0x0F, 0x01, 0x11,
    0x20, 0x09, 0x0D, 0x07, 0x10, 0x06,
];

/// Every other key by position.
const KEYS: &[(Scancode, u8)] = &[
    (Scancode::_1, 0x12),
    (Scancode::_2, 0x13),
    (Scancode::_3, 0x14),
    (Scancode::_4, 0x15),
    (Scancode::_5, 0x17),
    (Scancode::_6, 0x16),
    (Scancode::_7, 0x1A),
    (Scancode::_8, 0x1C),
    (Scancode::_9, 0x19),
    (Scancode::_0, 0x1D),
    (Scancode::Minus, 0x1B),
    (Scancode::Equals, 0x18),
    (Scancode::LeftBracket, 0x21),
    (Scancode::RightBracket, 0x1E),
    (Scancode::Backslash, 0x2A),
    (Scancode::Semicolon, 0x29),
    (Scancode::Apostrophe, 0x27),
    (Scancode::Comma, 0x2B),
    (Scancode::Period, 0x2F),
    (Scancode::Slash, 0x2C),
    (Scancode::Grave, 0x32),
    (Scancode::NonUsBackslash, 0x0A),
    (Scancode::Return, 0x24),
    (Scancode::Tab, 0x30),
    (Scancode::Space, 0x31),
    (Scancode::Backspace, 0x33),
    (Scancode::Escape, 0x35),
    (Scancode::LGui, 0x37),
    (Scancode::RGui, 0x37),
    (Scancode::LShift, 0x38),
    (Scancode::RShift, 0x38),
    (Scancode::CapsLock, 0x39),
    (Scancode::LAlt, 0x3A),
    (Scancode::RAlt, 0x3A),
    (Scancode::KpPeriod, 0x41),
    (Scancode::KpMultiply, 0x43),
    (Scancode::KpPlus, 0x45),
    (Scancode::KpDivide, 0x4B),
    (Scancode::KpEnter, 0x4C),
    (Scancode::KpMinus, 0x4E),
    (Scancode::KpEquals, 0x51),
    (Scancode::Kp0, 0x52),
    (Scancode::Kp1, 0x53),
    (Scancode::Kp2, 0x54),
    (Scancode::Kp3, 0x55),
    (Scancode::Kp4, 0x56),
    (Scancode::Kp5, 0x57),
    (Scancode::Kp6, 0x58),
    (Scancode::Kp7, 0x59),
    (Scancode::Kp8, 0x5B),
    (Scancode::Kp9, 0x5C),
    (Scancode::Left, 0x7B),
    (Scancode::Right, 0x7C),
    (Scancode::Down, 0x7D),
    (Scancode::Up, 0x7E),
];

const COMMAND: u8 = 0x37;
const CONTROL: u8 = 0x3B;
const OPTION: u8 = 0x3A;

fn press(map: &mut [u8; 16], code: u8) {
    map[usize::from(code >> 3)] |= 1 << (code & 7);
}

fn release(map: &mut [u8; 16], code: u8) {
    map[usize::from(code >> 3)] &= !(1 << (code & 7));
}

fn down(map: &[u8; 16], code: u8) -> bool {
    map[usize::from(code >> 3)] & (1 << (code & 7)) != 0
}

/// A key's Mac key code: a letter by the keyboard layout, any other key
/// by its position (Ctrl has none here: see [`keymap`]).
pub fn mac_code(sc: Scancode) -> Option<u8> {
    let key = Keycode::from_scancode(sc, SDL_KMOD_NONE, false).map_or(0, |k| k as u32);
    if let Some(c) = char::from_u32(key).filter(char::is_ascii_lowercase) {
        return Some(LETTERS[usize::from(c as u8 - b'a')]);
    }
    KEYS.iter().find(|(s, _)| *s == sc).map(|&(_, code)| code)
}

/// The key map now. Control is the Mac's Control on a Mac and Command
/// elsewhere (the menu shortcuts).
pub fn keymap(state: &KeyboardState) -> [u8; 16] {
    let mut map = [0; 16];
    for sc in state.pressed_scancodes() {
        if let Some(code) = mac_code(sc) {
            press(&mut map, code);
        }
    }
    let ctrl = if cfg!(target_os = "macos") { CONTROL } else { COMMAND };
    if state.is_scancode_pressed(Scancode::LCtrl) || state.is_scancode_pressed(Scancode::RCtrl) {
        press(&mut map, ctrl);
    }
    map
}

/// The key map the game gets while playing, with the player's keys
/// (`bindings`, settings.rs) for the core's six actions (`actions`, the
/// original's keys, which the core keeps): each action's own key code is
/// set when its bound key is held, and the bound keys' and the actions'
/// codes are otherwise cleared - so a bound key does only its action (an
/// arrow, a key without a character, would else repeat the action before
/// it: BUGS.md). With Command held the map stays as pressed (the menu
/// shortcuts); with Option the cheats' keys (M, T, G, S, the arrows) stay.
/// `pad`: the actions a gamepad holds (pad.rs), as if their keys were.
pub fn play_keymap(state: &KeyboardState, bindings: &[Scancode; 6], actions: &[i16; 6], pad: &[bool; 6]) -> [u8; 16] {
    let pressed = keymap(state);
    if down(&pressed, COMMAND) {
        return pressed;
    }
    let held: Vec<bool> = bindings.iter().zip(pad).map(|(&sc, &p)| p || state.is_scancode_pressed(sc)).collect();
    remap(pressed, bindings, actions, &held)
}

fn remap(pressed: [u8; 16], bindings: &[Scancode; 6], actions: &[i16; 6], held: &[bool]) -> [u8; 16] {
    let mut map = pressed;
    let action_codes: Vec<Option<u8>> = actions.iter().map(|&c| quagmire_core::input::char_to_key(c).map(|k| k as u8)).collect();
    for code in bindings.iter().filter_map(|&sc| mac_code(sc)).chain(action_codes.iter().flatten().copied()) {
        release(&mut map, code);
    }
    for (code, &on) in action_codes.iter().zip(held) {
        if let (Some(code), true) = (code, on) {
            press(&mut map, *code);
        }
    }
    if down(&pressed, OPTION) {
        for code in [0x01, 0x05, 0x11, 0x2e, 0x7b, 0x7c, 0x7d, 0x7e] {
            if down(&pressed, code) {
                press(&mut map, code);
            }
        }
    }
    map
}

/// A key's name for the player: by the keyboard layout (a German Z is
/// shown as Z wherever it sits).
pub fn name(sc: Scancode) -> String {
    let n = Keycode::from_scancode(sc, SDL_KMOD_NONE, false).map(|k| k.name()).unwrap_or_default();
    if n.is_empty() { sc.name().to_string() } else { n }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_match_the_cores_table() {
        for (i, &code) in LETTERS.iter().enumerate() {
            let c = quagmire_core::input::key_to_char(usize::from(code));
            assert_eq!(c, Some(i16::from(b'a' + i as u8)), "letter {}", (b'a' + i as u8) as char);
        }
    }

    /// Jump on the up arrow, left on J: the arrow gives the core's space,
    /// J its A; a physical A (now unbound) and the arrow's own code are gone.
    #[test]
    fn bound_keys_become_the_cores() {
        let actions = [b'a' as i16, b'd' as i16, b's' as i16, b'w' as i16, b' ' as i16, b'q' as i16];
        let bindings = [Scancode::J, Scancode::D, Scancode::S, Scancode::W, Scancode::Up, Scancode::Q];
        let mut pressed = [0; 16];
        for code in [0x00, 0x7e] {
            press(&mut pressed, code); // A and the up arrow
        }
        let map = remap(pressed, &bindings, &actions, &[false, false, false, false, true, false]);
        let on: Vec<u8> = (0..128).filter(|&c| down(&map, c)).collect();
        assert_eq!(on, [0x31]);
        // with Option: the arrow stays for the cheat
        press(&mut pressed, OPTION);
        let map = remap(pressed, &bindings, &actions, &[false, false, false, false, true, false]);
        let on: Vec<u8> = (0..128).filter(|&c| down(&map, c)).collect();
        assert_eq!(on, [0x31, OPTION, 0x7e]);
    }

    /// In play: left on J (remapped) walks as the original's A does, and
    /// a physical A then does nothing.
    #[test]
    fn a_bound_key_plays_as_the_original() {
        use quagmire_core::game::{Game, Input};
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"])).unwrap();
        let run = |physical: u8, bindings: [Scancode; 6]| {
            let mut g = Game::new(scripts.clone(), 1);
            g.start_level(1, &Input::default());
            let mut input = Input { ticks: 1000, ..Input::default() };
            for f in 0..120 {
                let mut pressed = [0; 16];
                if f >= 45 {
                    press(&mut pressed, physical);
                }
                let held = bindings.map(|sc| f >= 45 && mac_code(sc) == Some(physical));
                input.keymap = remap(pressed, &bindings, &g.keys.clone(), &held);
                g.frame(&input);
                input.ticks += 2;
            }
            g.robot.rect
        };
        let original = crate::settings::DEFAULT_KEYS;
        let mut j = original;
        j[0] = Scancode::J;
        let a = mac_code(Scancode::A).unwrap();
        let jj = mac_code(Scancode::J).unwrap();
        let idle = run(0x7f, original);
        assert_ne!(run(a, original), idle, "A walks");
        assert_eq!(run(jj, j), run(a, original), "J walks as A did");
        assert_eq!(run(a, j), idle, "A is unbound");
    }
}
