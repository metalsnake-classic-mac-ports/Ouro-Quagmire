//! Composing pictures from the data pack: the level's background pattern
//! tiled from the top left, the still parts copied on top
//! (`quagmire_core::draw`). Pure: an RGB canvas, no SDL.

use std::collections::BTreeMap;

use anyhow::{Context, Result, anyhow};
use quagmire_core::draw::{Blit, ENEMY_SHEETS};
use quagmire_core::game::{Game, Sheet, Sprite, Stamp};
use quagmire_core::level::Level;
use quagmire_core::rect::Rect;
use quagmire_data::pack::{Image, decode_png};

/// The play window: 512 x 364 (seg2:0x31f8).
pub const WIDTH: usize = 512;
pub const HEIGHT: usize = 364;

/// The status bar band (seg3:0x6b8 draws no sprite there) and its picture.
pub const BAR_TOP: usize = 292;
pub const BAR_BOTTOM: usize = 344;
const BAR_PICTURE: i16 = 129;

/// The robot's sheet (seg2:0x344c); facing left the original draws from a
/// mirrored copy (seg1:0x4ace).
const ROBOT: i16 = 137;
/// The projectile and its burst (seg2:0x33f0).
const PROJECTILE: i16 = 132;

/// The decoded pictures of the pack.
pub struct Assets {
    pub sheets: BTreeMap<i16, Image>,
    pub patterns: BTreeMap<i16, Image>,
    pub pictures: BTreeMap<i16, Image>,
    /// PICT 137 mirrored left to right
    pub robot_left: Image,
}

impl Assets {
    pub fn load(files: &BTreeMap<String, Vec<u8>>) -> Result<Assets> {
        let mut a = Assets { sheets: BTreeMap::new(), patterns: BTreeMap::new(), pictures: BTreeMap::new(), robot_left: Image { width: 0, height: 0, rgba: Vec::new() } };
        for (name, data) in files {
            let Some((dir, file)) = name.split_once('/') else { continue };
            let Some(id) = file.strip_suffix(".png").and_then(|s| s.parse::<i16>().ok()) else { continue };
            let map = match dir {
                "sheets" => &mut a.sheets,
                "patterns" => &mut a.patterns,
                "pictures" => &mut a.pictures,
                _ => continue,
            };
            map.insert(id, decode_png(data).with_context(|| name.clone())?);
        }
        let robot = a.sheets.get(&ROBOT).ok_or_else(|| anyhow!("sheet {ROBOT} missing"))?;
        a.robot_left = mirrored(robot);
        Ok(a)
    }

    /// The picture a sprite is cut from; movers come from the level's set.
    pub fn sheet(&self, sheet: Sheet, set: i16) -> Option<&Image> {
        match sheet {
            Sheet::RobotRight => self.sheets.get(&ROBOT),
            Sheet::RobotLeft => Some(&self.robot_left),
            Sheet::Mover => self.sheets.get(&set),
            Sheet::Projectile => self.sheets.get(&PROJECTILE),
            Sheet::Enemy(k) => ENEMY_SHEETS.get(k as usize).and_then(|id| self.sheets.get(id)),
        }
    }
}

fn mirrored(img: &Image) -> Image {
    let mut rgba = Vec::with_capacity(img.rgba.len());
    for y in 0..img.height {
        for x in (0..img.width).rev() {
            let o = (y * img.width + x) * 4;
            rgba.extend_from_slice(&img.rgba[o..o + 4]);
        }
    }
    Image { width: img.width, height: img.height, rgba }
}

/// An RGB picture.
#[derive(Clone)]
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<[u8; 3]>,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Canvas {
        Canvas { width, height, rgb: vec![[0; 3]; width * height] }
    }

    /// Tile `img` from (0, 0).
    pub fn tile(&mut self, img: &Image) {
        for y in 0..self.height {
            for x in 0..self.width {
                let o = ((y % img.height) * img.width + x % img.width) * 4;
                self.rgb[y * self.width + x] = [img.rgba[o], img.rgba[o + 1], img.rgba[o + 2]];
            }
        }
    }

    /// A rect filled with one colour, clipped.
    pub fn fill(&mut self, r: Rect, c: [u8; 3]) {
        for y in r.top.max(0)..r.bottom.min(self.height as i16) {
            for x in r.left.max(0)..r.right.min(self.width as i16) {
                self.rgb[y as usize * self.width + x as usize] = c;
            }
        }
    }

    /// CopyBits (srcCopy) from a sheet: opaque, same size, clipped.
    pub fn copy(&mut self, sheet: &Image, src: Rect, dst: Rect) {
        for y in 0..(src.bottom - src.top).min(dst.bottom - dst.top) {
            for x in 0..(src.right - src.left).min(dst.right - dst.left) {
                let (sx, sy) = ((src.left + x) as usize, (src.top + y) as usize);
                let (dx, dy) = (dst.left + x, dst.top + y);
                if sx >= sheet.width || sy >= sheet.height || dx < 0 || dy < 0 || dx as usize >= self.width || dy as usize >= self.height {
                    continue;
                }
                let o = (sy * sheet.width + sx) * 4;
                self.rgb[dy as usize * self.width + dx as usize] = [sheet.rgba[o], sheet.rgba[o + 1], sheet.rgba[o + 2]];
            }
        }
    }

    /// CopyMask from a sheet: pixels with alpha copied, clipped to both.
    pub fn blit(&mut self, sheet: &Image, b: &Blit) {
        self.blit_rows(sheet, b, 0..self.height);
    }

    /// [`Canvas::blit`] for the destination rows in `rows` only.
    pub fn blit_rows(&mut self, sheet: &Image, b: &Blit, rows: std::ops::Range<usize>) {
        let (sw, sh) = ((b.src.right - b.src.left) as i32, (b.src.bottom - b.src.top) as i32);
        let (dw, dh) = ((b.dst.right - b.dst.left) as i32, (b.dst.bottom - b.dst.top) as i32);
        if sw <= 0 || sh <= 0 || (sw, sh) != (dw, dh) {
            return;
        }
        for y in 0..sh {
            for x in 0..sw {
                let (sx, sy) = (b.src.left as i32 + x, b.src.top as i32 + y);
                let (dx, dy) = (b.dst.left as i32 + x, b.dst.top as i32 + y);
                if sx < 0 || sy < 0 || sx >= sheet.width as i32 || sy >= sheet.height as i32 {
                    continue;
                }
                if dx < 0 || dy < 0 || dx >= self.width as i32 || !rows.contains(&(dy as usize)) {
                    continue;
                }
                let o = (sy as usize * sheet.width + sx as usize) * 4;
                if sheet.rgba[o + 3] != 0 {
                    self.rgb[dy as usize * self.width + dx as usize] = [sheet.rgba[o], sheet.rgba[o + 1], sheet.rgba[o + 2]];
                }
            }
        }
    }
}

/// The level as seg2:0x5f2 leaves it in the offscreen (without the name box).
pub fn level_picture(level: &mut Level, assets: &Assets) -> Result<Canvas> {
    let parts = quagmire_core::draw::still_parts(level);
    picture_of(level, &parts, assets)
}

/// The pattern tiled, the still parts copied on top.
pub fn picture_of(level: &Level, parts: &[Blit], assets: &Assets) -> Result<Canvas> {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    let pattern = assets.patterns.get(&level.world.pattern).ok_or_else(|| anyhow!("pattern {} missing", level.world.pattern))?;
    c.tile(pattern);
    for b in parts {
        let sheet = assets.sheets.get(&b.sheet).ok_or_else(|| anyhow!("sheet {} missing", b.sheet))?;
        c.blit(sheet, b);
    }
    Ok(c)
}

/// Apply a frame's stamps to the level picture.
pub fn stamp(level: &mut Canvas, game: &Game, assets: &Assets) {
    for s in &game.stamps {
        match *s {
            Stamp::Erase(r) => {
                let Some(p) = assets.patterns.get(&game.level.world.pattern) else { continue };
                for y in r.top.max(0)..r.bottom.min(level.height as i16) {
                    for x in r.left.max(0)..r.right.min(level.width as i16) {
                        let (x, y) = (x as usize, y as usize);
                        let o = ((y % p.height) * p.width + x % p.width) * 4;
                        level.rgb[y * level.width + x] = [p.rgba[o], p.rgba[o + 1], p.rgba[o + 2]];
                    }
                }
            }
        }
    }
}

/// One frame on screen: the level picture, the sprite queue in its order
/// (never into the status bar band, seg3:0x6b8), the status bar.
pub fn frame(out: &mut Canvas, level: &Canvas, game: &Game, assets: &Assets) {
    out.rgb.copy_from_slice(&level.rgb);
    for s in &game.sprites {
        draw_sprite(out, s, game.level.world.set, assets);
    }
    status_bar(out, game, assets);
}

/// `greenColor` on the 8-bit screen (seen: the energy bar)
const GREEN: [u8; 3] = [0, 136, 0];
const BLACK: [u8; 3] = [0, 0, 0];

/// The status bar as the original leaves it (seg2:0x14f0). It draws only
/// what changed, but everything it can leave behind follows from the shown
/// values: the picture (seg2:0x151a, at every level), the energy box black
/// (seg2:0x12ea) and green up to the energy (seg2:0x16b8), a robot card
/// per life in four slots - a lost one filled black (seg2:0x15e6) -, a dot
/// per projectile, two rows of five (seg2:0x1988; one thrown: its dot
/// painted black through the mask). Under the cards and dots the picture
/// is black. Not yet: the score (New York 18) and the password (Chicago).
fn status_bar(out: &mut Canvas, game: &Game, assets: &Assets) {
    if let Some(bar) = assets.pictures.get(&BAR_PICTURE) {
        for y in 0..bar.height.min(BAR_BOTTOM - BAR_TOP) {
            for x in 0..bar.width.min(out.width) {
                let o = (y * bar.width + x) * 4;
                out.rgb[(BAR_TOP + y) * out.width + x] = [bar.rgba[o], bar.rgba[o + 1], bar.rgba[o + 2]];
            }
        }
    }
    let r = &game.robot;
    out.fill(Rect::set(76, 305, 133, 320), BLACK);
    let e = r.energy_shown.clamp(0, 114) / 2;
    out.fill(Rect::set(76, 305, 76 + e, 320), GREEN);
    let Some(sheet) = assets.sheets.get(&PROJECTILE) else { return };
    // seg2:0x1560: the card slots (a count of 0 names no slot: the
    // original copies to a stale rect then - BUGS.md)
    for k in 1..=r.w2a.min(4) {
        let left = [155, 185, 215, 245][k as usize - 1];
        out.copy(sheet, Rect::set(4, 0, 29, 32), Rect::set(left, 302, left + 25, 334));
    }
    // seg2:0x1908: dot n at (279 + 12 (n - 1), 308), from n = 6 a row lower
    for n in 1..=r.w8c.min(10) {
        let (row, k) = if n <= 5 { (308, n) } else { (321, n - 5) };
        let left = 279 + 12 * (k - 1);
        let b = Blit { sheet: PROJECTILE, src: Rect::set(0, 0, 4, 4), dst: Rect::set(left, row, left + 4, row + 4) };
        out.blit(sheet, &b);
    }
}

fn draw_sprite(out: &mut Canvas, s: &Sprite, set: i16, assets: &Assets) {
    let Some(sheet) = assets.sheet(s.sheet, set) else { return };
    let b = Blit { sheet: 0, src: s.source, dst: s.dest };
    out.blit_rows(sheet, &b, 0..BAR_TOP);
    out.blit_rows(sheet, &b, BAR_BOTTOM..out.height);
}
