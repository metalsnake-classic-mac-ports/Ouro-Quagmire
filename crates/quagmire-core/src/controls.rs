//! The keys dialog, Set Controls (seg2:0x2f82): which keys can be chosen,
//! where they are on its picture (PICT 141), what a click or a typed key
//! does. The frontend draws it; the rules are the original's. All rects in
//! the dialog window's coordinates (512 x 257).
//!
//! The six actions are numbered as in the key table `-0xeb4` (the dialog
//! works on a copy at `-0xea8`): 1 left, 2 right, 3 down, 4 up, 5 jump,
//! 6 special - note that the picture lists UP above DOWN/DUCK.

use crate::rect::Rect;

/// seg2:0x1f5c: the keys of the picture by row, as characters, and the
/// index of a row's first key (indexes count on by one within a row).
const ROWS: [(&[u8], i16); 6] = [
    (b"qwertyuiop[]", 1),
    (b"asdfghjkl;'", 21),
    (b"zxcvbnm,./", 41),
    (b"789", 61),
    (b"456", 71),
    (b"123", 81),
];
/// The keypad's 0 and the space bar have indexes of their own.
const ZERO: i16 = 0;
const SPACE: i16 = 100;

/// seg2:0x1f5c: a character's key on the picture (`None` for the
/// original's 500: not there, cannot be chosen).
pub fn key_index(c: i16) -> Option<i16> {
    match c {
        0x30 => return Some(ZERO),
        0x20 => return Some(SPACE),
        _ => {}
    }
    ROWS.iter().find_map(|(keys, first)| keys.iter().position(|&k| i16::from(k) == c).map(|p| first + p as i16))
}

/// seg2:0x21f8: the character of a key index.
pub fn index_char(i: i16) -> Option<i16> {
    match i {
        ZERO => return Some(0x30),
        SPACE => return Some(0x20),
        _ => {}
    }
    ROWS.iter().find_map(|(keys, first)| keys.get(usize::try_from(i - first).ok()?).map(|&k| i16::from(k)))
}

/// A key row's place: left of its first key, top, bottom (keys 16 apart).
fn row_place(i: i16) -> Option<(i16, i16, i16, i16)> {
    // (first index, left, top, bottom of the frame)
    let (first, left, top) = match i {
        1..=19 => (1, 231, 33),
        21..=39 => (21, 235, 50),
        41..=59 => (41, 243, 67),
        61..=69 => (61, 434, 33),
        71..=79 => (71, 434, 50),
        81..=89 => (81, 434, 67),
        _ => return None,
    };
    Some((first, left + 16 * (i - first), top, top + 18))
}

/// seg2:0x254e: the rect framed (pen 2) around a character's key.
pub fn frame_rect(c: i16) -> Option<Rect> {
    let i = key_index(c)?;
    Some(match i {
        ZERO => Rect::set(434, 83, 466, 102),
        SPACE => Rect::set(275, 83, 379, 101),
        _ => {
            let (_, left, top, bottom) = row_place(i)?;
            // the letters' middle row is a pixel lower than the others
            let bottom = if (21..40).contains(&i) { bottom - 1 } else { bottom };
            Rect::set(left, top, left + 16, bottom)
        }
    })
}

/// seg2:0x24a0: the click strictly inside the rect.
fn inside(r: Rect, v: i16, h: i16) -> bool {
    v > r.top && v < r.bottom && h > r.left && h < r.right
}

/// seg2:0x28b0: the character a click at (v, h) picks on the keyboard
/// picture (the last key whose rect has it, in the original's order).
pub fn click_key(v: i16, h: i16) -> Option<i16> {
    let mut picked = None;
    if inside(Rect::set(434, 84, 466, 101), v, h) {
        picked = Some(0x30);
    } else if inside(Rect::set(275, 84, 378, 101), v, h) {
        picked = Some(0x20);
    }
    for (keys, first) in ROWS {
        for k in 0..keys.len() as i16 {
            let (_, left, top, _) = row_place(first + k).expect("a key of a row");
            if inside(Rect::set(left, top, left + 16, top + 17), v, h) {
                picked = index_char(first + k);
            }
        }
    }
    picked
}

/// The rows of the actions' names a click chooses (seg2:0x2d18), with
/// their action: the picture's order, UP before DOWN/DUCK.
pub const ACTION_ROWS: [(Rect, usize); 6] = [
    (Rect::set(0, 14, 210, 40), 1),
    (Rect::set(0, 44, 210, 60), 2),
    (Rect::set(0, 75, 210, 91), 4),
    (Rect::set(0, 108, 210, 135), 3),
    (Rect::set(0, 143, 210, 170), 5),
    (Rect::set(0, 181, 210, 207), 6),
];

/// seg2:0x2acc: where the arrow (PICT 142's (75, 24, 95, 37)) points at
/// action k's name.
pub fn arrow_rect(action: usize) -> Rect {
    let top = [14, 44, 108, 75, 143, 181][action - 1];
    Rect::set(14, top, 34, top + 13)
}
/// The arrow in PICT 142.
pub const ARROW: Rect = Rect::set(75, 24, 95, 37);

/// seg2:0x271c: each action's frame colour (QuickDraw colours).
pub const COLORS: [i32; 6] = [205, 69, 273, 341, 409, 137];

/// The buttons: where a click takes them (seg2:0x2d18), and the pressed
/// button drawn from PICT 142 (source, destination) before the dialog
/// closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Ok,
    Cancel,
    SaveSettings,
}

impl Button {
    pub fn area(self) -> Rect {
        match self {
            Button::Ok => Rect::set(76, 224, 145, 243),
            Button::Cancel => Rect::set(181, 225, 255, 242),
            Button::SaveSettings => Rect::set(356, 224, 478, 243),
        }
    }

    pub fn pressed(self) -> (Rect, Rect) {
        match self {
            Button::Ok => (Rect::set(0, 0, 69, 19), Rect::set(76, 224, 145, 243)),
            Button::Cancel => (Rect::set(0, 20, 74, 37), Rect::set(181, 225, 255, 242)),
            Button::SaveSettings => (Rect::set(0, 38, 120, 55), Rect::set(358, 225, 478, 243)),
        }
    }
}

/// The dialog's state: the keys being chosen (a copy, taken over by OK or
/// Save Settings) and the action chosen (1..6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Controls {
    pub keys: [i16; 6],
    pub action: usize,
}

/// What a click in the dialog did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Button(Button),
    /// Another action chosen, or a key given to the chosen one
    Changed,
    Nothing,
}

impl Controls {
    pub fn new(keys: [i16; 6]) -> Controls {
        Controls { keys, action: 1 }
    }

    /// seg2:0x280a: give the chosen action the key `c` - only when no action
    /// has it yet (the chosen one included). True if it changed.
    pub fn give(&mut self, c: i16) -> bool {
        if key_index(c).is_none() || self.keys.contains(&c) {
            return false;
        }
        self.keys[self.action - 1] = c;
        true
    }

    /// seg2:0x2d18: a click at (v, h): the buttons (OK first; each one
    /// ends the dialog), the actions' names, then the keyboard.
    pub fn click(&mut self, v: i16, h: i16) -> Click {
        for b in [Button::Ok, Button::SaveSettings, Button::Cancel] {
            if inside(b.area(), v, h) {
                return Click::Button(b);
            }
        }
        let mut changed = false;
        for (r, action) in ACTION_ROWS {
            if inside(r, v, h) && action != self.action {
                self.action = action;
                changed = true;
            }
        }
        if let Some(c) = click_key(v, h) {
            changed |= self.give(c);
        }
        if changed { Click::Changed } else { Click::Nothing }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_goes_to_one_action_only() {
        let mut c = Controls::new([b'a' as i16, b'd' as i16, b's' as i16, b'w' as i16, b' ' as i16, b'q' as i16]);
        assert!(!c.give(b'd' as i16), "right's key");
        assert!(!c.give(b'A' as i16), "not on the picture");
        assert!(c.give(b'j' as i16));
        assert_eq!(c.keys[0], b'j' as i16);
        // the UP row chooses action 4
        assert_eq!(c.click(80, 20), Click::Changed);
        assert_eq!(c.action, 4);
        assert_eq!(arrow_rect(4).top, 75);
        assert_eq!(c.click(230, 100), Click::Button(Button::Ok));
    }
}
