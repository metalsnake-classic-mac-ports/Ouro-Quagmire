//! A bitmap font as the pack keeps it: the glyphs side by side in one
//! picture (`fonts/NAME.png`, white where a glyph's pixel is set, else
//! transparent; as tall as the font, its top `ascent` above the baseline)
//! and a text file of its metrics (`fonts/NAME.txt`):
//!
//! ```text
//! font Star Trek
//! size 18
//! ascent 17
//! descent 5
//! leading 1
//! glyph 65 491 13 0 14
//! glyph missing 1530 9 0 10
//! ```
//!
//! A `glyph` line: the character (Mac Roman code, or `missing` for the one
//! drawn for characters the font has not), its column in the picture, its
//! width there, where its image starts from the pen (`left`) and how far
//! the pen moves on (`advance`) - QuickDraw's rules for a bitmap font.

use std::collections::BTreeMap;

use crate::pack::Image;
use crate::{Result, corrupt};

/// Characters 0x80–0xff of Mac Roman.
pub const MAC_ROMAN_HIGH: &str = "ÄÅÇÉÑÖÜáàâäãåçéèêëíìîïñóòôöõúùûü†°¢£§•¶ß®©™´¨≠ÆØ∞±≤≥¥µ∂∑∏π∫ªºΩæø¿¡¬√ƒ≈∆«»… ÀÃÕŒœ–—“”‘’÷◊ÿŸ⁄€‹›ﬁﬂ‡·‚„‰ÂÊÁËÈÍÎÏÌÓÔ\u{f8ff}ÒÚÛÙıˆ˜¯˘˙˚¸˝˛ˇ";

/// `text` in Mac Roman, the fonts' characters ('?' for what it has not).
pub fn to_mac_roman(text: &str) -> Vec<u8> {
    text.chars()
        .map(|c| if (c as u32) < 0x80 { c as u8 } else { MAC_ROMAN_HIGH.chars().position(|h| h == c).map_or(b'?', |p| 0x80 + p as u8) })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
    /// Its column in the picture and its width there
    pub x: usize,
    pub width: usize,
    /// Its image's left edge from the pen
    pub left: i32,
    /// The pen's move
    pub advance: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BitmapFont {
    pub name: String,
    pub size: i32,
    pub ascent: i32,
    pub descent: i32,
    pub leading: i32,
    pub glyphs: BTreeMap<u8, Glyph>,
    /// For characters without a glyph
    pub missing: Option<Glyph>,
    /// The glyphs side by side (RGBA)
    pub image: Image,
}

impl BitmapFont {
    /// The glyph of Mac Roman character `c`.
    pub fn glyph(&self, c: u8) -> Option<&Glyph> {
        self.glyphs.get(&c).or(self.missing.as_ref())
    }

    /// The pen's move over `text` (QuickDraw's `StringWidth`).
    pub fn width(&self, text: &[u8]) -> i32 {
        text.iter().filter_map(|&c| self.glyph(c)).map(|g| g.advance).sum()
    }

    /// The metrics file.
    pub fn metrics(&self) -> String {
        let mut s = format!("font {}\nsize {}\nascent {}\ndescent {}\nleading {}\n", self.name, self.size, self.ascent, self.descent, self.leading);
        let line = |code: String, g: &Glyph| format!("glyph {code} {} {} {} {}\n", g.x, g.width, g.left, g.advance);
        for (c, g) in &self.glyphs {
            s += &line(c.to_string(), g);
        }
        if let Some(g) = &self.missing {
            s += &line("missing".into(), g);
        }
        s
    }

    /// A font from its metrics file and its picture.
    pub fn read(metrics: &str, image: Image) -> Result<BitmapFont> {
        let mut f = BitmapFont { name: String::new(), size: 0, ascent: 0, descent: 0, leading: 0, glyphs: BTreeMap::new(), missing: None, image };
        for (k, line) in metrics.lines().enumerate() {
            let bad = || corrupt(format!("font line {}: {line}", k + 1));
            let (key, rest) = line.split_once(' ').unwrap_or((line, ""));
            let number = || rest.trim().parse::<i32>().map_err(|_| bad());
            match key {
                "" => {}
                "font" => f.name = rest.to_string(),
                "size" => f.size = number()?,
                "ascent" => f.ascent = number()?,
                "descent" => f.descent = number()?,
                "leading" => f.leading = number()?,
                "glyph" => {
                    let w: Vec<&str> = rest.split_whitespace().collect();
                    if w.len() != 5 {
                        return Err(bad());
                    }
                    let n = |i: usize| w[i].parse::<i32>().map_err(|_| bad());
                    let g = Glyph { x: n(1)? as usize, width: n(2)? as usize, left: n(3)?, advance: n(4)? };
                    if g.x + g.width > f.image.width {
                        return Err(bad());
                    }
                    match w[0] {
                        "missing" => f.missing = Some(g),
                        c => {
                            f.glyphs.insert(c.parse().map_err(|_| bad())?, g);
                        }
                    }
                }
                _ => return Err(bad()),
            }
        }
        if f.image.height as i32 != f.ascent + f.descent {
            return Err(corrupt(format!("font {}: picture {} high, not ascent + descent", f.name, f.image.height)));
        }
        Ok(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metrics_round_trip() {
        let image = Image { width: 10, height: 3, rgba: vec![0; 120] };
        let mut glyphs = BTreeMap::new();
        glyphs.insert(b'A', Glyph { x: 0, width: 4, left: 0, advance: 5 });
        glyphs.insert(b' ', Glyph { x: 4, width: 0, left: 0, advance: 3 });
        let f = BitmapFont { name: "Test Font".into(), size: 2, ascent: 2, descent: 1, leading: 0, glyphs, missing: Some(Glyph { x: 4, width: 6, left: -1, advance: 6 }), image: image.clone() };
        let g = BitmapFont::read(&f.metrics(), image).unwrap();
        assert_eq!(g, f);
        assert_eq!(g.width(b"A A"), 13);
        assert_eq!(g.width(b"A~"), 11, "the missing glyph");
    }
}
