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

fn press(map: &mut [u8; 16], code: u8) {
    map[usize::from(code >> 3)] |= 1 << (code & 7);
}

/// The key map now. Control is the Mac's Control on a Mac and Command
/// elsewhere (the menu shortcuts).
pub fn keymap(state: &KeyboardState) -> [u8; 16] {
    let mut map = [0; 16];
    for &(sc, code) in KEYS {
        if state.is_scancode_pressed(sc) {
            press(&mut map, code);
        }
    }
    let ctrl = if cfg!(target_os = "macos") { CONTROL } else { COMMAND };
    if state.is_scancode_pressed(Scancode::LCtrl) || state.is_scancode_pressed(Scancode::RCtrl) {
        press(&mut map, ctrl);
    }
    for sc in state.pressed_scancodes() {
        let key = Keycode::from_scancode(sc, SDL_KMOD_NONE, false).map_or(0, |k| k as u32);
        if let Some(c) = char::from_u32(key).filter(char::is_ascii_lowercase) {
            press(&mut map, LETTERS[usize::from(c as u8 - b'a')]);
        }
    }
    map
}

/// The character the original's keys dialog gets for a key pressed: a
/// letter by the keyboard layout, any other key by its position (as in
/// play, so a key chosen there works the same in play).
pub fn character(sc: Scancode) -> Option<i16> {
    let key = Keycode::from_scancode(sc, SDL_KMOD_NONE, false).map_or(0, |k| k as u32);
    if let Some(c) = char::from_u32(key).filter(char::is_ascii_lowercase) {
        return Some(c as i16);
    }
    let &(_, code) = KEYS.iter().find(|(s, _)| *s == sc)?;
    quagmire_core::input::key_to_char(usize::from(code))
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
}
