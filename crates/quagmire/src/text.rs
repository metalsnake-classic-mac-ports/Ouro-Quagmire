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
    /// How the letters are filled
    pub fill: Fill,
}

/// The letters' paint: their colour, or (Quagmire's headings, as on the
/// website) the steel of its title's letters - the grey `ppat` 202, lit
/// from above, standing out of the plate with two shadows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fill {
    #[default]
    Colour,
    Steel,
}

/// The steel's shadows (as `docs/site/style.css`'s headings, at half
/// their size: the site's 32 px headings, the game's 16): their offset in
/// picture pixels and colour, the farther first.
const STEEL_SHADOWS: [((f32, f32), [u8; 3]); 2] = [((1.0, 1.5), [2, 3, 26]), ((0.5, 0.5), [80, 80, 92])];

pub struct Fonts {
    chicago: Option<FontVec>,
    new_york: Option<FontVec>,
    helvetica: Option<FontVec>,
    times: Option<FontVec>,
    geneva: Option<FontVec>,
    courier: Option<FontVec>,
    /// Star Trek's sizes, smallest first
    star_trek: Vec<BitmapFont>,
    /// The steel's texture (Quagmire's `ppat` 202), for [`Fill::Steel`]
    steel: Option<quagmire_data::pack::Image>,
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
        let steel = read_zip_some(crate::BUNDLED, |name| name == "patterns/202.png").ok().and_then(|f| decode_png(f.get("patterns/202.png")?).ok());
        Fonts { chicago: f(chicago), new_york: f(new_york), helvetica: f(helvetica), times: f(times), geneva: f(geneva), courier: f(courier), star_trek, steel }
    }

    /// The bitmap size for point size `size`: the largest not above it,
    /// else the smallest (12 for up to 17, 18 from 18 on); scaled to
    /// `size` when it is not that size.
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
            return bitmap.width(&to_mac_roman(text)) as f32 * size / bitmap.size as f32;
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
        let mut layer = Layer { rgba: vec![0u8; width * height * 4], width, height };
        for line in lines {
            let covered = self.coverage(line, k as f32, width, height);
            match line.fill {
                Fill::Colour => {
                    for &(x, y, a) in &covered {
                        layer.most(x, y, line.color, a);
                    }
                }
                Fill::Steel => self.steel(&mut layer, &covered, line, k as f32),
            }
        }
        layer.rgba
    }

    /// The window pixels a line's letters cover and how much (0 to 1).
    fn coverage(&self, line: &Line, k: f32, width: usize, height: usize) -> Vec<(i32, i32, f32)> {
        let mut out = Vec::new();
        if let Some(bitmap) = self.bitmap(line.face, line.size) {
            bitmap_coverage(&mut out, bitmap, line, k);
        } else if let Some(font) = self.font(line.face) {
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
                outline.draw(|gx, gy, cov| out.push((b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32, cov.clamp(0.0, 1.0))));
            }
        }
        out.retain(|&(x, y, a)| x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height && a > 0.0);
        out
    }

    /// Steel letters: the shadows, then the texture lit from above - a
    /// third lighter at the top, as is in the upper middle, a quarter
    /// darker at the baseline (the website's heading gradient).
    fn steel(&self, layer: &mut Layer, covered: &[(i32, i32, f32)], line: &Line, k: f32) {
        for ((dx, dy), colour) in STEEL_SHADOWS {
            let (dx, dy) = ((dx * k).round().max(1.0) as i32, (dy * k).round().max(1.0) as i32);
            for &(x, y, a) in covered {
                layer.over(x + dx, y + dy, colour, a);
            }
        }
        let top = (line.baseline - line.size * 0.75) * k;
        let bottom = line.baseline * k;
        for &(x, y, a) in covered {
            let base = match &self.steel {
                Some(t) if t.width > 0 && t.height > 0 => {
                    let (tx, ty) = (((x as f32 / k) as usize) % t.width, ((y as f32 / k) as usize) % t.height);
                    let p = &t.rgba[(ty * t.width + tx) * 4..][..3];
                    [p[0], p[1], p[2]]
                }
                _ => [188, 188, 200],
            };
            let t = ((y as f32 - top) / (bottom - top).max(1.0)).clamp(0.0, 1.0);
            let lit = if t < 0.45 { mix(base, [255; 3], 0.35 * (1.0 - t / 0.45)) } else { mix(base, [0; 3], 0.25 * (t - 0.45) / 0.55) };
            layer.over(x, y, lit, a);
        }
    }
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

/// The texts' RGBA image (window pixels), laid over the picture.
struct Layer {
    rgba: Vec<u8>,
    width: usize,
    height: usize,
}

impl Layer {
    fn at(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height).then(|| (y as usize * self.width + x as usize) * 4)
    }

    /// `colour` where it covers more than what is there (lines over each
    /// other: the stronger edge wins).
    fn most(&mut self, x: i32, y: i32, colour: [u8; 3], cover: f32) {
        let Some(at) = self.at(x, y) else { return };
        let a = (cover * 255.0) as u8;
        if a > self.rgba[at + 3] {
            self.rgba[at..at + 4].copy_from_slice(&[colour[0], colour[1], colour[2], a]);
        }
    }

    /// `colour` laid over what is there (a shadow under the letters).
    fn over(&mut self, x: i32, y: i32, colour: [u8; 3], cover: f32) {
        let Some(at) = self.at(x, y) else { return };
        let old_a = self.rgba[at + 3] as f32 / 255.0;
        let a = cover + old_a * (1.0 - cover);
        if a <= 0.0 {
            return;
        }
        for (i, &value) in colour.iter().enumerate() {
            let mixed = (value as f32 * cover + self.rgba[at + i] as f32 * old_a * (1.0 - cover)) / a;
            self.rgba[at + i] = mixed.round() as u8;
        }
        self.rgba[at + 3] = (a * 255.0).round() as u8;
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

/// The window pixels a line in a bitmap font covers. At its own size
/// each font pixel is a `k` x `k` block, as the game's pictures are drawn;
/// scaled (a name too long for its row), each window pixel is covered by
/// the share of it the font's pixels take (4 x 4 samples).
fn bitmap_coverage(out: &mut Vec<(i32, i32, f32)>, font: &BitmapFont, line: &Line, k: f32) {
    let scale = line.size / font.size as f32;
    // window pixels per font pixel
    let step = k * scale;
    let whole = (step - step.round()).abs() < 1e-3;
    let lit = |g: &quagmire_data::font::Glyph, gx: i32, gy: i32| {
        gx >= 0 && gy >= 0 && (gx as usize) < g.width && (gy as usize) < font.image.height && font.image.rgba[(gy as usize * font.image.width + g.x + gx as usize) * 4 + 3] != 0
    };
    // the pen and the glyphs' top in picture pixels
    let mut pen = line.x;
    let top = line.baseline - font.ascent as f32 * scale;
    for c in to_mac_roman(&line.text) {
        let Some(g) = font.glyph(c) else { continue };
        let left = (pen + g.left as f32 * scale) * k;
        let (w, h) = (g.width as f32 * step, font.image.height as f32 * step);
        if whole {
            let (left, top) = (left.round() as i32, (top * k).round() as i32);
            let block = step.round() as i32;
            for gy in 0..font.image.height as i32 {
                for gx in 0..g.width as i32 {
                    if lit(g, gx, gy) {
                        for by in 0..block {
                            for bx in 0..block {
                                out.push((left + gx * block + bx, top + gy * block + by, 1.0));
                            }
                        }
                    }
                }
            }
        } else {
            let top = top * k;
            for y in top.floor() as i32..(top + h).ceil() as i32 {
                for x in left.floor() as i32..(left + w).ceil() as i32 {
                    let mut hits = 0;
                    for sy in 0..4 {
                        for sx in 0..4 {
                            let fx = ((x as f32 + (sx as f32 + 0.5) / 4.0 - left) / step).floor() as i32;
                            let fy = ((y as f32 + (sy as f32 + 0.5) / 4.0 - top) / step).floor() as i32;
                            hits += lit(g, fx, fy) as i32;
                        }
                    }
                    if hits > 0 {
                        out.push((x, y, hits as f32 / 16.0));
                    }
                }
            }
        }
        pen += g.advance as f32 * scale;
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
        let line = Line { x: 2.0, baseline: 14.0, size: 12.0, face: Face::StarTrek, color: [255, 255, 0], text: "I".into(), fill: Fill::Colour };
        let rgba = fonts.draw_sized(&[line], 2, 20, 20);
        let lit: Vec<(usize, usize)> = (0..40 * 40).filter(|k| rgba[k * 4 + 3] == 255).map(|k| (k % 40, k / 40)).collect();
        assert!(!lit.is_empty());
        // whole blocks: every lit pixel's 2 x 2 block is lit
        assert!(lit.iter().all(|&(x, y)| lit.contains(&(x ^ 1, y)) && lit.contains(&(x, y ^ 1))));
        assert!(lit.iter().all(|&(x, y)| x >= 4 && y < 28), "right of x 2, above the baseline 14 (+ descent)");
    }

    /// Scaled down (a name too long for its row), Star Trek is as much
    /// narrower and drawn with soft edges instead of blocks.
    #[test]
    fn star_trek_scales_down() {
        let fonts = Fonts::load();
        let text = "Cannon Capone's Vault";
        let (full, small) = (fonts.width(Face::StarTrek, 12.0, text), fonts.width(Face::StarTrek, 10.0, text));
        assert!((small - full * 10.0 / 12.0).abs() < 0.01, "{full} {small}");
        let line = Line { x: 2.0, baseline: 14.0, size: 10.0, face: Face::StarTrek, color: [255, 255, 0], text: "Vault".into(), fill: Fill::Colour };
        let rgba = fonts.draw_sized(&[line], 2, 60, 20);
        let alphas: Vec<u8> = rgba.chunks_exact(4).map(|p| p[3]).filter(|&a| a > 0).collect();
        assert!(alphas.contains(&255) && alphas.iter().any(|&a| a < 255), "full and partly covered pixels");
    }

    /// Steel letters: a dark shadow below right of them, and the letters
    /// lighter at the top than at the baseline.
    #[test]
    fn steel_letters_have_shadows_and_light() {
        let fonts = Fonts::load();
        let line = Line { x: 2.0, baseline: 20.0, size: 16.0, face: Face::Chicago, color: [0; 3], text: "I".into(), fill: Fill::Steel };
        let rgba = fonts.draw_sized(&[line], 2, 20, 30);
        let px = |x: usize, y: usize| &rgba[(y * 40 + x) * 4..][..4];
        // the letter's column: its brightest pixel per row, top and bottom
        let lit_rows: Vec<(usize, u32)> = (0..60)
            .filter_map(|y| (0..40).filter(|&x| px(x, y)[3] == 255).map(|x| px(x, y)[..3].iter().map(|&v| v as u32).sum::<u32>()).max().map(|v| (y, v)))
            .collect();
        assert!(lit_rows.len() > 10, "{lit_rows:?}");
        let (first, last) = (lit_rows[1].1, lit_rows[lit_rows.len() - 4].1);
        assert!(first > last, "lit from above: {first} {last}");
        // below the letter's last row: the shadow, nearly black
        let bottom = lit_rows.iter().map(|r| r.0).max().unwrap();
        assert!((0..40).any(|x| { let p = px(x, bottom); p[3] == 255 && p[0] < 20 && p[2] < 40 }), "the plate's shadow at the bottom");
    }
}
