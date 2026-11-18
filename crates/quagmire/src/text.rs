//! Text in the original's Mac fonts: Chicago (the password), New York
//! (the score), for the story sequences' captions Helvetica, Times and
//! Geneva, and Courier on a credits sign. When the system has a font of that name it is used (macOS
//! has an outline New York; Chicago only if the user installed one);
//! otherwise a font that looks alike and comes with the system. QuickDraw's
//! point size is the em in pixels of the 512 × 364 picture; text is drawn
//! at the window's resolution on top of it.

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};

use crate::render::{HEIGHT, WIDTH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Chicago,
    NewYork,
    Helvetica,
    Times,
    Geneva,
    Courier,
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
        Fonts { chicago: f(chicago), new_york: f(new_york), helvetica: f(helvetica), times: f(times), geneva: f(geneva), courier: f(courier) }
    }

    fn font(&self, face: Face) -> Option<&FontVec> {
        match face {
            Face::Chicago => self.chicago.as_ref(),
            Face::NewYork => self.new_york.as_ref(),
            Face::Helvetica => self.helvetica.as_ref(),
            Face::Times => self.times.as_ref(),
            Face::Geneva => self.geneva.as_ref(),
            Face::Courier => self.courier.as_ref(),
        }
    }

    /// The width of a text in picture pixels (QuickDraw's `StringWidth`).
    pub fn width(&self, face: Face, size: f32, text: &str) -> f32 {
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
        let k = k as f32;
        for line in lines {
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
