//! Sammy the Cyclebot's pictures (its own pack, `pack::build_sammy` of
//! quagmire-original): a level as Sammy's drawing leaves it in the 640 x
//! 480 offscreen (`quagmire_core::draw_sammy`). Pure: an RGB canvas, no SDL.

use std::collections::BTreeMap;

use anyhow::{Context, Result, anyhow};
use quagmire_core::draw_sammy::{Paint, Port, still_parts};
use quagmire_core::level::Level;
use quagmire_core::rect::Rect;
use quagmire_data::font::{BitmapFont, Glyph};
use quagmire_data::pack::{Image, decode_png};

use crate::render::{Canvas, enlarged, quickdraw_color};

/// Sammy's screen and level offscreen.
pub const WIDTH: usize = 640;
pub const HEIGHT: usize = 480;

/// The marker of Sammy's pack (the second line of `pack.txt`).
pub const MARK: &str = "game Sammy the Cyclebot";

/// Whether the pack's files are Sammy's.
pub fn is_sammy(files: &BTreeMap<String, Vec<u8>>) -> bool {
    files.get("pack.txt").is_some_and(|t| String::from_utf8_lossy(t).lines().nth(1) == Some(MARK))
}

/// Sammy's pictures (sheets and masks alike, opaque) and patterns; the
/// pictures also as canvases, with those the start-up makes from them
/// (`crate::sammy_screen::ROBOT_LEFT` ...).
pub struct Assets {
    pub pictures: BTreeMap<i16, Image>,
    pub patterns: BTreeMap<i16, Image>,
    canvases: BTreeMap<i16, Canvas>,
    /// The ending's lines (`texts/ending.txt`) and their font
    /// (`fonts/star-trek-18`); none in a pack without them
    pub ending_lines: Vec<String>,
    pub ending_font: Option<ScaledFont>,
    /// The notes' pages (`texts/notes.txt` and what draws them); none in a
    /// pack without them
    pub notes: Option<crate::sammy_note::Notes>,
    /// The pictures' scale (as `crate::render::Assets::scale`)
    pub scale: usize,
    /// The status bar's picture stretched to the window's width
    /// (`crate::sammy_screen::wide_bar`), made once: it is drawn each frame
    pub(crate) wide_bar: Option<Canvas>,
}

/// Each frame's file (`frames/GROUP/NAME.png`, quagmire_data::frames'
/// Sammy list) over its place in its sheet, its alpha into the sheet's
/// mask (black where drawn): the frames are the pack's unit a fan dataset
/// replaces, the sheets only where they are cut from. A frame has its size
/// in the original times its file's scale; it is enlarged to `scale`, the
/// sheets' (already enlarged).
fn paste_frames(pictures: &mut BTreeMap<i16, Image>, files: &BTreeMap<String, Vec<u8>>, scale: usize, scale_of: &impl Fn(&str) -> usize) -> Result<()> {
    for f in quagmire_data::frames::Frames::sammy_list().frames {
        let path = f.path();
        let Some(data) = files.get(&path) else { continue };
        let img = decode_png(data).with_context(|| path.clone())?;
        let own = scale_of(&path).max(1);
        let r = f.rect;
        let (w, h) = ((r.right - r.left) as usize, (r.bottom - r.top) as usize);
        if (img.width, img.height) != (w * own, h * own) {
            return Err(anyhow!("{path}: {}x{}, the frame is {}x{} (at scale {own})", img.width, img.height, w * own, h * own));
        }
        if !scale.is_multiple_of(own) {
            return Err(anyhow!("{path}: at scale {own}, the game draws at {scale}"));
        }
        let img = enlarged(&img, scale / own);
        let (w, h) = (w * scale, h * scale);
        let (left, top) = (r.left as usize * scale, r.top as usize * scale);
        let sheet = pictures.get_mut(&f.sheet).ok_or_else(|| anyhow!("{path}: sheet {} missing", f.sheet))?;
        let sheet_width = sheet.width;
        for y in 0..h {
            for x in 0..w {
                let (o, d) = ((y * w + x) * 4, ((top + y) * sheet_width + left + x) * 4);
                sheet.rgba[d..d + 3].copy_from_slice(&img.rgba[o..o + 3]);
            }
        }
        if f.mask == 0 {
            continue;
        }
        let mask = pictures.get_mut(&f.mask).ok_or_else(|| anyhow!("{path}: mask {} missing", f.mask))?;
        let (mask_width, mask_height) = (mask.width, mask.height);
        // only where the mask reaches (the bonus' is smaller than its sheet)
        for y in 0..h.min(mask_height.saturating_sub(top)) {
            for x in 0..w.min(mask_width.saturating_sub(left)) {
                let (o, d) = ((y * w + x) * 4, ((top + y) * mask_width + left + x) * 4);
                let v = if img.rgba[o + 3] >= 128 { 0 } else { 255 };
                mask.rgba[d..d + 3].copy_from_slice(&[v, v, v]);
            }
        }
    }
    Ok(())
}

/// The ending's font in the pack.
const ENDING_FONT: &str = "fonts/star-trek-18";

/// The window's y of the ending's lines' baseline (CODE 7 0x38f6).
const ENDING_BASELINE: i32 = 220;

/// A bitmap font whose picture may be at a scale above 1 (a dataset's,
/// in higher resolution): its metrics stay in the original's pixels, each
/// of its picture's pixels is drawn as a block of the canvas' scale over
/// its own. Reads as the font.
pub struct ScaledFont {
    font: BitmapFont,
    /// Its picture's scale
    scale: usize,
}

impl ScaledFont {
    /// The font `name` from its metrics (`.txt`) and picture (`.png`) at
    /// `own` scale, to be drawn at `scale`.
    pub fn read(metrics: &[u8], png: &[u8], name: &str, own: usize, scale: usize) -> Result<ScaledFont> {
        let own = own.max(1);
        if !scale.is_multiple_of(own) {
            return Err(anyhow!("{name}.png: at scale {own}, the game draws at {scale}"));
        }
        let image = decode_png(png).with_context(|| format!("{name}.png"))?;
        if !image.width.is_multiple_of(own) || !image.height.is_multiple_of(own) {
            return Err(anyhow!("{name}.png: {} x {} is not at scale {own}", image.width, image.height));
        }
        // the metrics checked against the picture's size in the original's
        // pixels (an empty one of that size), then the picture put in
        let (width, height) = (image.width / own, image.height / own);
        let mut font = BitmapFont::read(&String::from_utf8_lossy(metrics), Image { width, height, rgba: vec![0; width * height * 4] })
            .with_context(|| format!("{name}.txt (its picture at scale {own})"))?;
        font.image = image;
        Ok(ScaledFont { font, scale: own })
    }

    /// Glyph `g` into `c` in `colour`, its picture's top left at the
    /// original's (x, y).
    pub fn draw_glyph(&self, c: &mut Canvas, g: &Glyph, (x, y): (i32, i32), colour: [u8; 3]) {
        let (image, own) = (&self.font.image, self.scale);
        // the canvas' pixels per pixel of the font's picture
        let block = (c.scale / own).max(1);
        let k = c.scale as i32;
        for gy in 0..image.height {
            for gx in 0..g.width * own {
                if image.rgba[(gy * image.width + g.x * own + gx) * 4 + 3] == 0 {
                    continue;
                }
                let (left, top) = (x * k + (gx * block) as i32, y * k + (gy * block) as i32);
                for (px, py) in (0..block * block).map(|n| (left + (n % block) as i32, top + (n / block) as i32)) {
                    if px >= 0 && py >= 0 && (px as usize) < c.width && (py as usize) < c.height {
                        c.rgb[py as usize * c.width + px as usize] = colour;
                    }
                }
            }
        }
    }
}

impl std::ops::Deref for ScaledFont {
    type Target = BitmapFont;
    fn deref(&self) -> &BitmapFont {
        &self.font
    }
}

impl Assets {
    /// The pictures at the original's size.
    #[cfg(test)]
    pub fn load(files: &BTreeMap<String, Vec<u8>>) -> Result<Assets> {
        Assets::load_scaled(files, 1, |_| 1)
    }

    /// The pictures at `scale`, each file enlarged from its own
    /// (`scale_of`), as `crate::render::Assets::load_scaled`.
    /// The pictures of the game's files at their scale (its datasets').
    pub fn of(files: &crate::games::GameFiles) -> Result<Assets> {
        Assets::load_scaled(files, files.draw_scale(), |name| files.scale_of(name))
    }

    pub fn load_scaled(files: &BTreeMap<String, Vec<u8>>, scale: usize, scale_of: impl Fn(&str) -> usize) -> Result<Assets> {
        let mut a = Assets {
            pictures: BTreeMap::new(),
            patterns: BTreeMap::new(),
            canvases: BTreeMap::new(),
            ending_lines: Vec::new(),
            ending_font: None,
            notes: crate::sammy_note::Notes::load_scaled(files, scale, &scale_of)?,
            scale,
            wide_bar: None,
        };
        if let Some(t) = files.get("texts/ending.txt") {
            a.ending_lines = String::from_utf8_lossy(t).lines().map(str::to_string).collect();
        }
        if let (Some(m), Some(p)) = (files.get(&format!("{ENDING_FONT}.txt")), files.get(&format!("{ENDING_FONT}.png"))) {
            a.ending_font = Some(ScaledFont::read(m, p, ENDING_FONT, scale_of(&format!("{ENDING_FONT}.png")), scale)?);
        }
        for (name, data) in files {
            let Some((dir, file)) = name.split_once('/') else { continue };
            let Some(id) = file.strip_suffix(".png").and_then(|s| s.parse::<i16>().ok()) else { continue };
            let map = match dir {
                "pictures" => &mut a.pictures,
                "patterns" => &mut a.patterns,
                _ => continue,
            };
            let own = scale_of(name).max(1);
            if !scale.is_multiple_of(own) {
                return Err(anyhow!("{name}: at scale {own}, the game draws at {scale}"));
            }
            map.insert(id, enlarged(&decode_png(data).with_context(|| name.clone())?, scale / own));
        }
        paste_frames(&mut a.pictures, files, scale, &scale_of)?;
        for (&id, img) in &a.pictures {
            a.canvases.insert(id, Canvas::from_image(img, scale));
        }
        a.robot_pictures();
        a.wide_bar = crate::sammy_screen::wide_bar(&a);
        Ok(a)
    }

    /// The ending's lines' widths in their font (the pen after each), for
    /// the core (`Game::ending_widths`): it places and wipes them by these.
    pub fn ending_widths(&self) -> Vec<i16> {
        let Some(f) = &self.ending_font else { return Vec::new() };
        self.ending_lines.iter().map(|l| f.width(&quagmire_data::font::to_mac_roman(l)) as i16).collect()
    }

    /// CODE 7 0x384c: ending line `line` into the window `c`, white, its
    /// pen from x ([`quagmire_core::sammy_ending::ending_text_x`]) on the
    /// baseline 220 (QuickDraw's srcOr: only the glyphs' pixels).
    pub fn draw_ending_line(&self, c: &mut Canvas, line: usize) {
        let (Some(f), Some(text)) = (&self.ending_font, self.ending_lines.get(line)) else { return };
        let bytes = quagmire_data::font::to_mac_roman(text);
        let mut pen = quagmire_core::sammy_ending::ending_text_x(f.width(&bytes) as i16) as i32;
        let top = ENDING_BASELINE - f.ascent;
        for b in bytes {
            let Some(g) = f.glyph(b) else { continue };
            f.draw_glyph(c, g, (pen + g.left, top), [255, 255, 255]);
            pen += g.advance;
        }
    }

    /// CODE 2 0x2bb6 ff.: the robot's sheet and mask mirrored for facing
    /// left (CODE 1 0x5420), and the masks it blinks through while
    /// invincible: its mask where a pattern is set. That pattern is
    /// `GetIndPattern(…, 0, 9)` - index 0, which fetches nothing, so the
    /// original's is whatever its stack held (NOTES-Sammy.md); the port
    /// takes every other pixel.
    fn robot_pictures(&mut self) {
        use crate::sammy_screen::{BLINK_MASK, BLINK_MASK_LEFT, ROBOT, ROBOT_LEFT, ROBOT_MASK, ROBOT_MASK_LEFT};
        let (Some(sheet), Some(mask)) = (self.canvases.get(&ROBOT).cloned(), self.canvases.get(&ROBOT_MASK).cloned()) else { return };
        let mut blink = mask.clone();
        let k = blink.scale;
        for y in 0..blink.height {
            for x in 0..blink.width {
                // every other pixel of the original's (a block at a scale)
                if (x / k + y / k) % 2 == 1 {
                    blink.rgb[y * blink.width + x] = [255, 255, 255];
                }
            }
        }
        self.canvases.insert(ROBOT_LEFT, mirrored(&sheet));
        self.canvases.insert(ROBOT_MASK_LEFT, mirrored(&mask));
        self.canvases.insert(BLINK_MASK_LEFT, mirrored(&blink));
        self.canvases.insert(BLINK_MASK, blink);
    }

    /// A picture (or a made one) by its id.
    pub fn canvas(&self, id: i16) -> Option<&Canvas> {
        self.canvases.get(&id)
    }

    fn picture(&self, id: i16) -> Result<&Image> {
        self.pictures.get(&id).ok_or_else(|| anyhow!("picture {id} missing"))
    }
}

/// Left to right.
fn mirrored(c: &Canvas) -> Canvas {
    let mut out = c.clone();
    for y in 0..c.height {
        for x in 0..c.width {
            out.rgb[y * c.width + x] = c.rgb[y * c.width + c.width - 1 - x];
        }
    }
    out
}

fn pixel(img: &Image, x: i32, y: i32) -> Option<[u8; 3]> {
    if x < 0 || y < 0 || x as usize >= img.width || y as usize >= img.height {
        return None;
    }
    let o = (y as usize * img.width + x as usize) * 4;
    Some([img.rgba[o], img.rgba[o + 1], img.rgba[o + 2]])
}

/// QuickDraw's CopyMask: for each pixel of `dst` the source pixel and the
/// mask pixel (both rects stretched to `dst`, nearest), copied where the
/// mask is black. Clipped to the canvas and the pictures.
/// At a scale above 1 each of the original's pixels brings its block (as
/// `Canvas::blit`).
fn copy_mask(canvas: &mut Canvas, sheet: &Image, mask: &Image, src: Rect, mask_rect: Rect, dst: Rect) {
    let k = canvas.scale as i32;
    let size = |r: Rect| ((r.right - r.left) as i32, (r.bottom - r.top) as i32);
    let ((sw, sh), (mw, mh), (dw, dh)) = (size(src), size(mask_rect), size(dst));
    if sw <= 0 || sh <= 0 || mw <= 0 || mh <= 0 || dw <= 0 || dh <= 0 {
        return;
    }
    // a pixel of a picture for the pixel (x, y) of the destination: the
    // original's pixel stretched, the place in its block kept
    let from = |r: Rect, w: i32, h: i32, x: i32, y: i32| ((r.left as i32 + (x / k) * w / dw) * k + x % k, (r.top as i32 + (y / k) * h / dh) * k + y % k);
    for y in 0..dh * k {
        for x in 0..dw * k {
            let (dx, dy) = (dst.left as i32 * k + x, dst.top as i32 * k + y);
            if dx < 0 || dy < 0 || dx as usize >= canvas.width || dy as usize >= canvas.height {
                continue;
            }
            let (mx, my) = from(mask_rect, mw, mh, x, y);
            if pixel(mask, mx, my) != Some([0, 0, 0]) {
                continue;
            }
            let (sx, sy) = from(src, sw, sh, x, y);
            if let Some(c) = pixel(sheet, sx, sy) {
                canvas.rgb[dy as usize * canvas.width + dx as usize] = c;
            }
        }
    }
}

/// The level offscreen after `paints`: the background pattern tiled, the
/// copies and lines on top. The saves (backgrounds into buffers) and the
/// name box (text, the frontend's) leave it as it is; the window gets the
/// same picture.
pub fn picture_of(paints: &[Paint], assets: &Assets) -> Result<Canvas> {
    let mut canvas = Canvas::scaled(WIDTH, HEIGHT, assets.scale);
    let mut port = Port::Level;
    for p in paints {
        match *p {
            Paint::SetPort(to) => port = to,
            Paint::Background(id) => {
                let pattern = assets.patterns.get(&id).ok_or_else(|| anyhow!("pattern {id} missing"))?;
                canvas.tile(pattern);
            }
            Paint::Mask { sheet, mask, src, mask_rect, dst } => {
                copy_mask(&mut canvas, assets.picture(sheet)?, assets.picture(mask)?, src, mask_rect, dst);
            }
            // QuickDraw draws a line with a 1 x 1 pen: its pixels from the
            // start up to and with the end, here always one row
            Paint::Line { from, to, color } if port == Port::Level => canvas.line(from, to, (1, 1), quickdraw_color(color)),
            Paint::Line { .. } | Paint::Save { .. } | Paint::NameBox | Paint::Present => {}
        }
    }
    Ok(canvas)
}

/// Level `level` as Sammy draws it (the tables built, `still_parts` run).
pub fn level_picture(level: &mut Level, assets: &Assets) -> Result<Canvas> {
    picture_of(&still_parts(level), assets)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pack's frames are cut from its sheets: loading them changes no
    /// sheet and no mask. A frame of another colour changes its place in
    /// the sheet and, by its alpha, the mask; one of the wrong size is
    /// refused.
    #[test]
    fn frames_replace_their_part_of_sheet_and_mask() {
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let bare: BTreeMap<String, Vec<u8>> = files.iter().filter(|(k, _)| !k.starts_with("frames/")).map(|(k, v)| (k.clone(), v.clone())).collect();
        assert!(files.len() - bare.len() > 500, "the pack has its frames");
        let (with, without) = (Assets::load(&files).unwrap(), Assets::load(&bare).unwrap());
        assert!(with.pictures == without.pictures, "frames change nothing");
        // the robot standing (frame x78-y49 of sheet 137): red, its left
        // half transparent
        let frames = quagmire_data::frames::Frames::sammy_list();
        let f = frames.frames.iter().find(|f| f.sheet == 137 && f.rect.left == 78 && f.rect.top == 49).expect("the robot's frame");
        let (w, h) = ((f.rect.right - f.rect.left) as usize, (f.rect.bottom - f.rect.top) as usize);
        let mut img = Image { width: w, height: h, rgba: vec![0; w * h * 4] };
        for (k, px) in img.rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            px.copy_from_slice(&[255, 0, 0, if k % w >= w / 2 { 255 } else { 0 }]);
        }
        let mut changed = files.clone();
        changed.insert(f.path(), quagmire_data::pack::encode_png(&img, true));
        let a = Assets::load(&changed).unwrap();
        let at = |id: i16, x: usize, y: usize| {
            let p = &a.pictures[&id];
            p.rgba[(y * p.width + x) * 4..][..3].to_vec()
        };
        let (x, y) = (f.rect.left as usize, f.rect.top as usize);
        assert_eq!(at(137, x + w - 1, y), vec![255, 0, 0]);
        assert_eq!(at(138, x + w - 1, y), vec![0, 0, 0], "drawn");
        assert_eq!(at(138, x, y), vec![255, 255, 255], "not drawn");
        // the wrong size
        let small = Image { width: 1, height: 1, rgba: vec![0; 4] };
        changed.insert(f.path(), quagmire_data::pack::encode_png(&small, true));
        let err = Assets::load(&changed).err().unwrap().to_string();
        assert!(err.contains(&f.path()), "{err}");
    }

    /// High-res: without a high-res pack every picture at scale 2 and 4 -
    /// sheets, masks, the mirrored robot and its blink masks, patterns - is
    /// the one at 1 enlarged.
    /// A bitmap font in higher resolution (a dataset's): its metrics stay
    /// the original's, its picture's pixels are drawn pixel for pixel at
    /// its scale and as blocks above it; the original's font at scale 2
    /// is its picture enlarged; a picture finer than the game draws is
    /// refused.
    #[test]
    fn fonts_at_a_scale() {
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let (metrics, png) = (&files[&format!("{ENDING_FONT}.txt")], &files[&format!("{ENDING_FONT}.png")]);
        let original = decode_png(png).unwrap();
        // the picture at 2: each pixel's block with only its top left set
        let mut fine = Image { width: original.width * 2, height: original.height * 2, rgba: vec![0; original.width * original.height * 16] };
        for y in 0..original.height {
            for x in 0..original.width {
                let at = (y * original.width + x) * 4;
                let to = (2 * y * fine.width + 2 * x) * 4;
                fine.rgba[to..to + 4].copy_from_slice(&original.rgba[at..at + 4]);
            }
        }
        let fine = quagmire_data::pack::encode_png(&fine, true);
        let one = ScaledFont::read(metrics, png, ENDING_FONT, 1, 1).unwrap();
        let g = one.glyph(b'S').copied().unwrap();
        let draw = |font: &ScaledFont, scale: usize| {
            let mut c = Canvas::scaled(40, 30, scale);
            font.draw_glyph(&mut c, &g, (3, 2), [255, 255, 255]);
            c
        };
        let at_one = draw(&one, 1);
        assert!(at_one.rgb.contains(&[255, 255, 255]));
        assert!(draw(&ScaledFont::read(metrics, png, ENDING_FONT, 1, 2).unwrap(), 2).rgb == crate::render::tests::enlarged_canvas(&at_one, 2).rgb);
        for scale in [2, 4] {
            let high = ScaledFont::read(metrics, &fine, ENDING_FONT, 2, scale).unwrap();
            assert_eq!(high.width(b"Sammy"), one.width(b"Sammy"), "the metrics the original's");
            let c = draw(&high, scale);
            let block = scale / 2;
            for y in 0..c.height {
                for x in 0..c.width {
                    // the original's pixel under (x, y), and whether (x, y) is
                    // in the top left quarter of it (the fine picture's set pixel)
                    let (ox, oy) = (x / scale, y / scale);
                    let corner = x % scale < block && y % scale < block;
                    let expected = if corner { at_one.rgb[oy * at_one.width + ox] } else { [0; 3] };
                    assert_eq!(c.rgb[y * c.width + x], expected, "scale {scale}: ({x}, {y})");
                }
            }
        }
        assert!(ScaledFont::read(metrics, &fine, ENDING_FONT, 2, 1).is_err(), "finer than the game draws");
        assert!(ScaledFont::read(metrics, png, ENDING_FONT, 2, 2).is_err(), "not at its scale: too small for its metrics");
    }

    #[test]
    fn pictures_at_scale_2_and_4_are_the_original_enlarged() {
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let one = Assets::load(&files).unwrap();
        for scale in [2, 4] {
            let big = Assets::load_scaled(&files, scale, |_| 1).unwrap();
            assert_eq!(big.canvases.keys().collect::<Vec<_>>(), one.canvases.keys().collect::<Vec<_>>());
            for (id, c) in &one.canvases {
                assert!(big.canvases[id].rgb == crate::render::tests::enlarged_canvas(c, scale).rgb, "picture {id} at {scale}");
            }
            for (id, p) in &one.patterns {
                assert_eq!(big.patterns[id].rgba, enlarged(p, scale).rgba, "pattern {id} at {scale}");
            }
        }
    }

    /// High-res (TODO.md "High-res graphics"): a frame at scale 2 brings
    /// its own detail into the sheet at 2 (and enlarged at 4), and its
    /// alpha into the mask pixel for pixel; a frame at 2 cannot be drawn
    /// at 1.
    #[test]
    fn high_res_frames() {
        let mut files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let frames = quagmire_data::frames::Frames::sammy_list();
        let f = frames.frames.iter().find(|f| f.sheet == 137 && f.rect.left == 78 && f.rect.top == 49).expect("the robot's frame");
        let (w, h) = ((f.rect.right - f.rect.left) as usize * 2, (f.rect.bottom - f.rect.top) as usize * 2);
        // a checkerboard of single pixels, every third row transparent:
        // detail no enlarged original has
        let mut rgba = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let alpha = if y % 3 == 2 { 0 } else { 255 };
                rgba.extend_from_slice(&if (x + y) % 2 == 0 { [255, 255, 255, alpha] } else { [0, 0, 255, alpha] });
            }
        }
        files.insert(f.path(), quagmire_data::pack::encode_png(&Image { width: w, height: h, rgba }, true));
        let path = f.path();
        let scale_of = |name: &str| if name == path { 2 } else { 1 };
        let at2 = Assets::load_scaled(&files, 2, scale_of).unwrap();
        let (sheet, mask) = (&at2.pictures[&137], &at2.pictures[&138]);
        let (left, top) = (f.rect.left as usize * 2, f.rect.top as usize * 2);
        for (x, y) in [(0, 0), (1, 0), (3, 4), (2, 2), (5, 5)] {
            let o = ((top + y) * sheet.width + left + x) * 4;
            if y % 3 != 2 {
                assert_eq!(&sheet.rgba[o..o + 3], if (x + y) % 2 == 0 { &[255, 255, 255] } else { &[0, 0, 255] }, "({x}, {y})");
            }
            let drawn: &[u8] = if y % 3 == 2 { &[255, 255, 255] } else { &[0, 0, 0] };
            assert_eq!(&mask.rgba[o..o + 3], drawn, "mask ({x}, {y})");
        }
        let at4 = Assets::load_scaled(&files, 4, scale_of).unwrap();
        assert_eq!(at4.pictures[&137].rgba, enlarged(&at2.pictures[&137], 2).rgba);
        assert_eq!(at4.canvas(138).unwrap().scale, 4);
        let err = Assets::load_scaled(&files, 1, scale_of).err().unwrap().to_string();
        assert!(err.contains(&f.path()), "{err}");
    }
    use quagmire_core::level::{Kept, Title};
    use quagmire_core::random::Random;

    /// Sammy's pack and level 1 built as New Game does; None when the work
    /// folder has no Sammy pack.
    fn level_one() -> Option<(Level, Assets)> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../re/work/sammy/ouro-sammy-data.zip");
        let Ok(zip) = std::fs::read(&path) else {
            eprintln!("skipped: {} missing (target/release/ouro-quagmire-extract on Sammy)", path.display());
            return None;
        };
        let files = quagmire_data::pack::read_zip(&zip).unwrap();
        assert!(is_sammy(&files));
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        let mut level = Level { title: Title::Sammy, ..Level::default() };
        level.clear();
        level.kept = Kept::new_game();
        level.build(&scripts[0], 0, &mut Random::new(1));
        Some((level, Assets::load(&files).unwrap()))
    }

    /// MAME's Quadra 700 shows each channel's value through the video's
    /// gamma (seen over level 1: the standard palette's values 0, 34, 51,
    /// ... 255 as 0, 56, 75, 92, 108, 123, 137, 150, 163, 176, 188, 199,
    /// 211, 222, 232); undone here. Other values are kept.
    fn ungamma(v: u8) -> u8 {
        const SHOWN: [u8; 16] = [0, 56, 75, 92, 108, 123, 137, 150, 163, 176, 188, 199, 211, 222, 232, 255];
        const VALUE: [u8; 16] = [0, 34, 51, 68, 85, 102, 119, 136, 153, 170, 187, 204, 221, 238, 255, 255];
        SHOWN.iter().position(|&s| s == v).map_or(v, |k| VALUE[k])
    }

    /// Level 1 against the running original's screenshot (MAME, Quadra 700,
    /// 8 bit; re/work/sammy/mame/level1.png, taken 3 s into the level):
    /// every pixel the drawing copies a sheet to, but where a sprite, the
    /// name box or the status bar is in the screenshot. The background
    /// pattern (direct colour) is left out: the original dithers it onto
    /// the 8-bit palette, the port shows its stored colours (NOTES.md,
    /// "Port improvements").
    #[test]
    fn level_one_as_the_original_shows_it() {
        let Some((mut level, assets)) = level_one() else { return };
        let shot_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../re/work/sammy/mame/level1.png");
        let Ok(shot) = std::fs::read(&shot_path) else {
            eprintln!("skipped: {} missing", shot_path.display());
            return;
        };
        let shot = decode_png(&shot).unwrap();
        let paints = still_parts(&mut level);
        let ours = picture_of(&paints, &assets).unwrap();
        // the pixels the copies and lines cover: the same calls, white
        let mut covered = Canvas::new(WIDTH, HEIGHT);
        for p in &paints {
            match *p {
                Paint::Mask { sheet, mask, src, mask_rect, dst } => {
                    let mut white = assets.picture(sheet).unwrap().clone();
                    white.rgba.chunks_mut(4).for_each(|px| px[..3].copy_from_slice(&[255, 255, 255]));
                    copy_mask(&mut covered, &white, assets.picture(mask).unwrap(), src, mask_rect, dst);
                }
                Paint::Line { from, to, .. } => covered.line(from, to, (1, 1), [255, 255, 255]),
                _ => {}
            }
        }
        // where the screenshot has sprites, the name box and the status bar
        let skip = |x: usize, y: usize| y >= 395 || (y < 22 && x < 150) || (280..340).contains(&x) && y < 110 || (680 - 650..720 - 650).contains(&x) && (300..355).contains(&y) || (460..520).contains(&x) && (310..355).contains(&y);
        let (mut equal, mut differing) = (0, Vec::new());
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                if covered.rgb[y * WIDTH + x] != [255, 255, 255] || skip(x, y) {
                    continue;
                }
                let theirs = pixel(&shot, x as i32, y as i32).unwrap().map(ungamma);
                if ours.rgb[y * WIDTH + x] == theirs {
                    equal += 1;
                } else {
                    differing.push((x, y, ours.rgb[y * WIDTH + x], theirs));
                }
            }
        }
        eprintln!("{equal} pixels equal, {} differ", differing.len());
        if std::env::var("SAMMY_PAIRS").is_ok() {
            let mut pairs = std::collections::BTreeSet::new();
            for (_, _, a, b) in &differing {
                for k in 0..3 {
                    pairs.insert((a[k], b[k]));
                }
            }
            eprintln!("pairs {pairs:?}");
        }
        assert!(differing.is_empty(), "first differing: {:?}", &differing[..differing.len().min(8)]);
        assert!(equal > 5000);
    }
}
