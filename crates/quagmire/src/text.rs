//! Text in the original's Mac fonts: Chicago (the password), New York
//! (the score), for the story sequences' captions Helvetica, Times and
//! Geneva, and Courier on a credits sign. When the system has a font of that name it is used (macOS
//! has an outline New York; Chicago only if the user installed one);
//! otherwise a font that looks alike and comes with the system. QuickDraw's
//! point size is the em in pixels of the 512 × 364 picture; text is drawn
//! at the window's resolution on top of it.
//!
//! One bitmap face: "Star Trek", the `FONT` of Sammy's high score list and
//! notes, from Sammy's built-in pack (sizes 12 and 18), for Sammy's menus.
//! Its pixels are drawn as blocks of the window's pixels, as the game's
//! pictures are.

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use quagmire_data::font::{BitmapFont, to_mac_roman};
use quagmire_data::pack::{decode_png, read_zip_some};

use crate::render::{HEIGHT, WIDTH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Chicago,
    NewYork,
    Helvetica,
    Times,
    Geneva,
    Courier,
    /// Sammy's bitmap font (not a Mac system font: never by name)
    StarTrek,
}

impl Face {
    /// A face by its Mac name (`GetFNum`); unknown names are Geneva, the
    /// application font.
    pub fn named(name: &str) -> Face {
        match name {
            "Chicago" => Face::Chicago,
            "New York" => Face::NewYork,
            "Helvetica" => Face::Helvetica,
            "Times" => Face::Times,
            "Courier" => Face::Courier,
            _ => Face::Geneva,
        }
    }
}

/// A line of text on the play window.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub x: f32,
    /// The baseline (QuickDraw's `MoveTo` before `DrawString`).
    pub baseline: f32,
    /// Point size (= em in picture pixels).
    pub size: f32,
    pub face: Face,
    pub color: [u8; 3],
    pub text: String,
}

pub struct Fonts {
    chicago: Option<FontVec>,
    new_york: Option<FontVec>,
    helvetica: Option<FontVec>,
    times: Option<FontVec>,
    geneva: Option<FontVec>,
    courier: Option<FontVec>,
    /// Star Trek's sizes, smallest first
    star_trek: Vec<BitmapFont>,
}

/// The first of `families` the system has (else its default of that kind).
fn find(families: &[&str], weight: fontdb::Weight, fallback: fontdb::Family) -> Option<(FontVec, String)> {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    let mut fam: Vec<fontdb::Family> = families.iter().map(|&f| fontdb::Family::Name(f)).collect();
    fam.push(fallback);
    let id = db.query(&fontdb::Query { families: &fam, weight, ..Default::default() })?;
    let name = db.face(id).and_then(|f| f.families.first().map(|(n, _)| n.clone())).unwrap_or_default();
    db.with_face_data(id, |data, index| FontVec::try_from_vec_and_index(data.to_vec(), index).ok()).flatten().map(|f| (f, name))
}

/// The scale that makes the em `size` pixels.
fn scale(font: &FontVec, size: f32) -> PxScale {
    let em = font.units_per_em().unwrap_or(1000.0);
    PxScale::from(size * font.height_unscaled() / em)
}

impl Fonts {
    /// Find the fonts; text in a missing one is not shown.
    pub fn load() -> Fonts {
        // Chicago: a bold sans serif; the fan-made outlines go by these names
        let chicago = find(
            &["Chicago", "ChicagoFLF", "Charcoal", "Lucida Grande", "Tahoma", "Verdana", "DejaVu Sans"],
            fontdb::Weight::BOLD,
            fontdb::Family::SansSerif,
        );
        // New York: a serif (macOS has Apple's outline New York, hidden as
        // ".New York")
        let new_york =
            find(&["New York", ".New York", "Times", "Times New Roman", "Liberation Serif", "DejaVu Serif"], fontdb::Weight::NORMAL, fontdb::Family::Serif);
        let helvetica = find(&["Helvetica", "Arial", "Liberation Sans", "DejaVu Sans"], fontdb::Weight::NORMAL, fontdb::Family::SansSerif);
        let times = find(&["Times", "Times New Roman", "Liberation Serif", "DejaVu Serif"], fontdb::Weight::NORMAL, fontdb::Family::Serif);
        let geneva = find(&["Geneva", "Verdana", "DejaVu Sans"], fontdb::Weight::NORMAL, fontdb::Family::SansSerif);
        let courier = find(&["Courier", "Courier New", "Liberation Mono", "DejaVu Sans Mono"], fontdb::Weight::NORMAL, fontdb::Family::Monospace);
        for (what, f) in [("Chicago", &chicago), ("New York", &new_york), ("Helvetica", &helvetica), ("Times", &times), ("Geneva", &geneva), ("Courier", &courier)] {
            match f {
                Some((_, name)) if name.trim_start_matches('.') != what => eprintln!("font {what} not installed: {name} instead"),
                None => eprintln!("font {what} not found: its texts are not shown"),
                _ => {}
            }
        }
        let f = |x: Option<(FontVec, String)>| x.map(|f| f.0);
        let star_trek = star_trek(crate::games::SAMMY_PACK);
        if star_trek.is_empty() {
            eprintln!("font Star Trek not in Sammy's pack: its texts are not shown");
        }
        Fonts { chicago: f(chicago), new_york: f(new_york), helvetica: f(helvetica), times: f(times), geneva: f(geneva), courier: f(courier), star_trek }
    }

    /// The bitmap size for point size `size`: the largest not above it,
    /// else the smallest (12 for 12 to 17, 18 from 18 on).
    fn bitmap(&self, face: Face, size: f32) -> Option<&BitmapFont> {
        if face != Face::StarTrek {
            return None;
        }
        self.star_trek.iter().rev().find(|f| f.size as f32 <= size).or(self.star_trek.first())
    }

    fn font(&self, face: Face) -> Option<&FontVec> {
        match face {
            Face::Chicago => self.chicago.as_ref(),
            Face::NewYork => self.new_york.as_ref(),
            Face::Helvetica => self.helvetica.as_ref(),
            Face::Times => self.times.as_ref(),
            Face::Geneva => self.geneva.as_ref(),
            Face::Courier => self.courier.as_ref(),
            Face::StarTrek => None,
        }
    }

    /// The width of a text in picture pixels (QuickDraw's `StringWidth`).
    pub fn width(&self, face: Face, size: f32, text: &str) -> f32 {
        if let Some(bitmap) = self.bitmap(face, size) {
            return bitmap.width(&to_mac_roman(text)) as f32;
        }
        let Some(font) = self.font(face) else { return 0.0 };
        let s = font.as_scaled(scale(font, size));
        let mut w = 0.0;
        let mut last = None;
        for c in text.chars() {
            let id = font.glyph_id(c);
            if let Some(p) = last {
                w += s.kern(p, id);
            }
            w += s.h_advance(id);
            last = Some(id);
        }
        w
    }

    /// Draw the lines into an RGBA image of `k` window pixels per picture
    /// pixel (Quagmire's picture size).
    pub fn draw(&self, lines: &[Line], k: usize) -> Vec<u8> {
        self.draw_sized(lines, k, WIDTH, HEIGHT)
    }

    /// The same for a picture of `width` x `height` (Sammy's 640 x 480).
    pub fn draw_sized(&self, lines: &[Line], k: usize, width: usize, height: usize) -> Vec<u8> {
        let (width, height) = (width * k, height * k);
        let mut rgba = vec![0u8; width * height * 4];
        let block = k;
        let k = k as f32;
        for line in lines {
            if let Some(bitmap) = self.bitmap(line.face, line.size) {
                draw_bitmap(&mut rgba, width, height, block, bitmap, line);
                continue;
            }
            let Some(font) = self.font(line.face) else { continue };
            let sc = scale(font, line.size * k);
            let scaled = font.as_scaled(sc);
            let mut caret = line.x * k;
            let baseline = line.baseline * k;
            let mut last = None;
            for c in line.text.chars() {
                let id = font.glyph_id(c);
                if let Some(p) = last {
                    caret += scaled.kern(p, id);
                }
                let glyph = id.with_scale_and_position(sc, ab_glyph::point(caret, baseline));
                caret += scaled.h_advance(id);
                last = Some(id);
                let Some(outline) = font.outline_glyph(glyph) else { continue };
                let b = outline.px_bounds();
                outline.draw(|gx, gy, cov| {
                    let x = b.min.x as i32 + gx as i32;
                    let y = b.min.y as i32 + gy as i32;
                    if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                        return;
                    }
                    let at = (y as usize * width + x as usize) * 4;
                    let a = (cov.clamp(0.0, 1.0) * 255.0) as u8;
                    if a > rgba[at + 3] {
                        rgba[at..at + 4].copy_from_slice(&[line.color[0], line.color[1], line.color[2], a]);
                    }
                });
            }
        }
        rgba
    }
}

/// Star Trek's sizes from a pack (`fonts/star-trek-N.{txt,png}`), smallest
/// first; none when the pack has none.
fn star_trek(pack: &[u8]) -> Vec<BitmapFont> {
    let Ok(files) = read_zip_some(pack, |name| name.starts_with("fonts/star-trek-")) else { return Vec::new() };
    let mut fonts: Vec<BitmapFont> = files
        .iter()
        .filter_map(|(name, metrics)| {
            let stem = name.strip_suffix(".txt")?;
            let image = decode_png(files.get(&format!("{stem}.png"))?).ok()?;
            BitmapFont::read(&String::from_utf8_lossy(metrics), image).ok()
        })
        .collect();
    fonts.sort_by_key(|f| f.size);
    fonts
}

/// A line in a bitmap font: each of its pixels a `block` x `block` square
/// of the RGBA image (`width` x `height`, the window's pixels).
fn draw_bitmap(rgba: &mut [u8], width: usize, height: usize, block: usize, font: &BitmapFont, line: &Line) {
    let mut pen = line.x.round() as i32;
    let top = line.baseline.round() as i32 - font.ascent;
    for c in to_mac_roman(&line.text) {
        let Some(g) = font.glyph(c) else { continue };
        for gy in 0..font.image.height {
            for gx in 0..g.width {
                if font.image.rgba[(gy * font.image.width + g.x + gx) * 4 + 3] == 0 {
                    continue;
                }
                let (px, py) = (pen + g.left + gx as i32, top + gy as i32);
                for by in 0..block {
                    for bx in 0..block {
                        let (x, y) = (px * block as i32 + bx as i32, py * block as i32 + by as i32);
                        if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
                            let at = (y as usize * width + x as usize) * 4;
                            rgba[at..at + 4].copy_from_slice(&[line.color[0], line.color[1], line.color[2], 255]);
                        }
                    }
                }
            }
        }
        pen += g.advance;
    }
}

#[cfg(test)]
mod bitmap_tests {
    use super::*;

    /// Star Trek comes from Sammy's pack in its two sizes; a line in it is
    /// as wide as its glyphs' advances and drawn in blocks of the scale.
    #[test]
    fn star_trek_is_drawn_from_sammys_pack() {
        let fonts = Fonts::load();
        assert_eq!(fonts.star_trek.iter().map(|f| f.size).collect::<Vec<_>>(), [12, 18]);
        assert_eq!(fonts.bitmap(Face::StarTrek, 12.0).unwrap().size, 12);
        assert_eq!(fonts.bitmap(Face::StarTrek, 16.0).unwrap().size, 12);
        assert_eq!(fonts.bitmap(Face::StarTrek, 18.0).unwrap().size, 18);
        let i = fonts.star_trek[0].glyph(b'I').unwrap().advance as f32;
        assert_eq!(fonts.width(Face::StarTrek, 12.0, "II"), 2.0 * i);
        let line = Line { x: 2.0, baseline: 14.0, size: 12.0, face: Face::StarTrek, color: [255, 255, 0], text: "I".into() };
        let rgba = fonts.draw_sized(&[line], 2, 20, 20);
        let lit: Vec<(usize, usize)> = (0..40 * 40).filter(|k| rgba[k * 4 + 3] == 255).map(|k| (k % 40, k / 40)).collect();
        assert!(!lit.is_empty());
        // whole blocks: every lit pixel's 2 x 2 block is lit
        assert!(lit.iter().all(|&(x, y)| lit.contains(&(x ^ 1, y)) && lit.contains(&(x, y ^ 1))));
        assert!(lit.iter().all(|&(x, y)| x >= 4 && y < 28), "right of x 2, above the baseline 14 (+ descent)");
    }
}
