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

/// A note's page (CODE 7 0x5840 calls one of fourteen routines by the
/// note's number): its lines, each drawn by 0x4766 in "Star Trek" 12, and
/// the colour icon some pages put in a corner (0x4680: `cicn` id; corner 1
/// top left, 2 top right, 3 bottom left, 4 bottom right).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotePage {
    pub lines: Vec<String>,
    pub icon: Option<(i16, i16)>,
}

/// 0x5840's jump table: fourteen words relative to it, each at a `jsr` to
/// a page's routine.
const NOTE_TABLE: usize = 0x58ea;
pub const NOTE_PAGES: usize = 14;
/// The page routines' helpers: the window cleared and the colour chosen,
/// a line drawn, the icon plotted, the window shown until a click.
const NOTE_BEGIN: usize = 0x4622;
const NOTE_LINE: usize = 0x4766;
const NOTE_ICON: usize = 0x4680;
const NOTE_SHOW: usize = 0x483e;
/// The size every page's lines are drawn in (0x4766 picks "Star Trek"
/// for 12).
pub const NOTE_SIZE: u16 = 12;
/// The line 0x483e writes under the page (Courier 10, black).
const NOTE_CLICK: usize = 0x4954;

/// `jsr d16(pc)` at `at`: its target.
fn jsr_target(code7: &[u8], at: usize) -> Option<usize> {
    (at + 4 <= code7.len() && be16(code7, at) == 0x4eba).then(|| (at as i64 + 2 + be16s(code7, at + 2) as i64) as usize)
}

fn pascal(code7: &[u8], at: usize, what: &str) -> Result<String, Error> {
    let n = *code7.get(at).ok_or_else(|| Error::Other(format!("{what}: a string beyond CODE 7")))? as usize;
    Ok(crate::text::mac_roman(code7.get(at + 1..at + 1 + n).ok_or_else(|| Error::Other(format!("{what}: a string beyond CODE 7")))?))
}

/// The line under every note ("Click the mouse to continue...").
pub fn note_click_line(code7: &[u8]) -> Result<String, Error> {
    pascal(code7, NOTE_CLICK, "the notes' click line")
}

/// The fourteen notes' pages, from CODE 7 (without its 4-byte header).
pub fn note_pages(code7: &[u8]) -> Result<Vec<NotePage>, Error> {
    let bad = |page: usize, what: &str| Error::Other(format!("note page {page}: {what}"));
    let mut pages = Vec::new();
    for k in 0..NOTE_PAGES {
        let page = k + 1;
        let entry = NOTE_TABLE + 2 * k;
        if entry + 2 > code7.len() {
            return Err(bad(page, "the jump table beyond CODE 7"));
        }
        let call = (NOTE_TABLE as i64 + be16s(code7, entry) as i64) as usize;
        let start = jsr_target(code7, call).ok_or_else(|| bad(page, "no jsr in the jump table's place"))?;
        if jsr_target(code7, start) != Some(NOTE_BEGIN) {
            return Err(bad(page, "does not begin with 0x4622"));
        }
        let (mut at, mut lines, mut icon) = (start + 4, Vec::new(), None);
        loop {
            // move.w #size, -(a7); pea string(pc); jsr 0x4766
            if be16(code7, at) == 0x3f3c && be16(code7, at + 4) == 0x487a && jsr_target(code7, at + 8) == Some(NOTE_LINE) {
                if be16(code7, at + 2) != NOTE_SIZE {
                    return Err(bad(page, &format!("a line in size {}", be16(code7, at + 2))));
                }
                let string = (at as i64 + 6 + be16s(code7, at + 6) as i64) as usize;
                lines.push(pascal(code7, string, "a note's line")?);
                at += 12;
            // move.w #corner, -(a7); move.w #id, -(a7); jsr 0x4680
            } else if be16(code7, at) == 0x3f3c && be16(code7, at + 4) == 0x3f3c && jsr_target(code7, at + 8) == Some(NOTE_ICON) {
                icon = Some((be16s(code7, at + 6), be16s(code7, at + 2)));
                at += 12;
            } else if jsr_target(code7, at) == Some(NOTE_SHOW) && be16(code7, at + 4) == 0x4e75 {
                break;
            } else {
                return Err(bad(page, &format!("unknown code at {at:#x}")));
            }
        }
        if lines.is_empty() {
            return Err(bad(page, "no lines"));
        }
        // the pack's file marks a page by a line "[N]"
        if lines.iter().any(|l| l.starts_with('[')) {
            return Err(bad(page, "a line beginning with ["));
        }
        pages.push(NotePage { lines, icon });
    }
    Ok(pages)
}

/// The notes' file in the pack (`texts/notes.txt`): the click line, the
/// colours, then each page as `[N]` (with `icon ID CORNER` if it has one)
/// and its lines.
pub fn notes_file(click: &str, colors: &[[u8; 3]; 4], pages: &[NotePage]) -> String {
    let hex = |c: &[u8; 3]| format!("{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
    let mut text = String::from(
        "# Sammy's notes (CODE 7 0x5840): the line under every page; the text's colour by the\n\
         # note's picture 1-3 (blue, red, green) and the inner frame's (cyan); then each page,\n\
         # \"[N]\" and its colour icon's id and corner (1 top left .. 4 bottom right), its lines\n",
    );
    text += &format!("click {click}\n");
    text += &format!("colors {}\n", colors.iter().map(hex).collect::<Vec<_>>().join(" "));
    for (k, p) in pages.iter().enumerate() {
        text += &format!("[{}]", k + 1);
        if let Some((id, corner)) = p.icon {
            text += &format!(" icon {id} {corner}");
        }
        text += "\n";
        for l in &p.lines {
            text += l;
            text += "\n";
        }
    }
    text
}
