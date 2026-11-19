//! Texts in Sammy's code: the ending's lines (CODE 7 0x3b8a ff.: each
//! `pea string(pc)`, `move.w #time, -(a7)`, `jsr 0x384c(pc)` - the text
//! line routine - with the Pascal string in the code after the routines).

use crate::bytes::{be16, be16s};
use crate::pack::Error;

/// CODE 7's text line routine (draws a line centred at y 220).
const TEXT_LINE: usize = 0x384c;
/// Its last call draws "Password: " and the password: not a line of the
/// port (the Ouro ports have no passwords).
const PASSWORD: &str = "Password: ";
/// The lines the ending shows before it.
pub const ENDING_LINES: usize = 17;

/// The ending's lines in the order shown, from CODE 7 (without its 4-byte
/// header).
pub fn ending_lines(code7: &[u8]) -> Result<Vec<String>, Error> {
    let mut lines = Vec::new();
    let mut at = 0;
    while at + 12 <= code7.len() {
        // pea d16(pc): the string at at + 2 + d16; a jsr d16(pc) to the
        // routine within the next 8 bytes
        if be16(code7, at) == 0x487a {
            let string = (at as i64 + 2 + be16s(code7, at + 2) as i64) as usize;
            let calls = (at + 4..=at + 8).step_by(2).any(|j| be16(code7, j) == 0x4eba && (j as i64 + 2 + be16s(code7, j + 2) as i64) as usize == TEXT_LINE);
            if calls && string < code7.len() {
                let n = code7[string] as usize;
                let text = crate::text::mac_roman(code7.get(string + 1..string + 1 + n).ok_or_else(|| Error::Other("ending: a string beyond CODE 7".into()))?);
                lines.push(text);
            }
        }
        at += 2;
    }
    if lines.last().map(String::as_str) != Some(PASSWORD) || lines.len() != ENDING_LINES + 1 {
        return Err(Error::Other(format!("ending: {} lines in CODE 7, not {} and the password's", lines.len(), ENDING_LINES)));
    }
    lines.pop();
    Ok(lines)
}
