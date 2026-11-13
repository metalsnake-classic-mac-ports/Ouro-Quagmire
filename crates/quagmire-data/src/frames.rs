//! The frame list (`frames.txt`): every picture the game cuts from a
//! sprite sheet, named, with its place in the sheet. The extract tool
//! writes each frame as its own file (`frames/GROUP/NAME.png`), the unit a
//! fan dataset replaces.

use quagmire_core::rect::Rect;

use crate::{Result, corrupt};

/// The list as the port knows it.
pub const LIST: &str = include_str!("../frames.txt");

/// One frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// The sheet (PICT id)
    pub sheet: i16,
    /// Its group (one per sheet; the five world sheets share their names)
    pub group: String,
    pub name: String,
    pub rect: Rect,
}

impl Frame {
    /// Its file in a pack.
    pub fn path(&self) -> String {
        format!("frames/{}/{}.png", self.group, self.name)
    }
}

/// All frames, by sheet.
#[derive(Clone, Debug)]
pub struct Frames {
    pub frames: Vec<Frame>,
}

impl Frames {
    /// The port's list.
    pub fn list() -> Frames {
        Frames::parse(LIST).expect("frames.txt")
    }

    /// Read a list: `[GROUP SHEET] ...` sections, `NAME LEFT TOP RIGHT
    /// BOTTOM` lines, `#` comments.
    pub fn parse(text: &str) -> Result<Frames> {
        let mut frames = Vec::new();
        let mut groups: Vec<(String, i16)> = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap().trim();
            if line.is_empty() {
                continue;
            }
            let bad = || corrupt(format!("frames.txt line {}: {line:?}", n + 1));
            if line.starts_with('[') {
                groups.clear();
                for part in line.split(']').map(str::trim).filter(|p| !p.is_empty()) {
                    let (group, sheet) = part
                        .strip_prefix('[')
                        .and_then(|p| p.split_once(' '))
                        .ok_or_else(bad)?;
                    groups.push((group.to_string(), sheet.trim().parse().map_err(|_| bad())?));
                }
                continue;
            }
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() != 5 || groups.is_empty() {
                return Err(bad());
            }
            let v: Vec<i16> = f[1..]
                .iter()
                .map(|s| s.parse().map_err(|_| bad()))
                .collect::<Result<_>>()?;
            let rect = Rect::set(v[0], v[1], v[2], v[3]);
            if rect.right <= rect.left || rect.bottom <= rect.top {
                return Err(bad());
            }
            for (group, sheet) in &groups {
                frames.push(Frame {
                    sheet: *sheet,
                    group: group.clone(),
                    name: f[0].to_string(),
                    rect,
                });
            }
        }
        Ok(Frames { frames })
    }

    /// The frame of `sheet` that `src` lies in (a cut of it or all of it).
    pub fn find(&self, sheet: i16, src: Rect) -> Option<&Frame> {
        self.frames
            .iter()
            .find(|f| f.sheet == sheet && inside(src, f.rect))
    }
}

/// `a` lies within `b`.
pub fn inside(a: Rect, b: Rect) -> bool {
    b.left <= a.left && b.top <= a.top && a.right <= b.right && a.bottom <= b.bottom
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Names are unique in a group, and a sheet's frames do not overlap
    /// (so a cut belongs to one frame).
    #[test]
    fn the_list_is_sound() {
        let f = Frames::list();
        assert!(f.frames.len() > 200);
        for (i, a) in f.frames.iter().enumerate() {
            for b in &f.frames[i + 1..] {
                if a.group == b.group {
                    assert_ne!(a.name, b.name, "{} twice", a.path());
                }
                if a.sheet == b.sheet {
                    let r = (a.rect, b.rect);
                    let overlap = r.0.left < r.1.right
                        && r.1.left < r.0.right
                        && r.0.top < r.1.bottom
                        && r.1.top < r.0.bottom;
                    assert!(!overlap, "{} and {} overlap", a.path(), b.path());
                }
            }
        }
    }
}
