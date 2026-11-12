//! Composing pictures from the data pack: the level's background pattern
//! tiled from the top left, the still parts copied on top
//! (`quagmire_core::draw`). Pure: an RGB canvas, no SDL.

use std::collections::BTreeMap;

use anyhow::{Context, Result, anyhow};
use quagmire_core::draw::{Blit, ENEMY_SHEETS};
use quagmire_core::game::{Game, Sheet, Sprite};
use quagmire_core::level::Level;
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

/// One frame on screen: the level picture, the sprite queue in its order
/// (never into the status bar band, seg3:0x6b8), the status bar.
pub fn frame(out: &mut Canvas, level: &Canvas, game: &Game, assets: &Assets) {
    out.rgb.copy_from_slice(&level.rgb);
    for s in &game.sprites {
        draw_sprite(out, s, game.level.world.set, assets);
    }
    if let Some(bar) = assets.pictures.get(&BAR_PICTURE) {
        for y in 0..bar.height.min(BAR_BOTTOM - BAR_TOP) {
            for x in 0..bar.width.min(out.width) {
                let o = (y * bar.width + x) * 4;
                out.rgb[(BAR_TOP + y) * out.width + x] = [bar.rgba[o], bar.rgba[o + 1], bar.rgba[o + 2]];
            }
        }
    }
}

fn draw_sprite(out: &mut Canvas, s: &Sprite, set: i16, assets: &Assets) {
    let Some(sheet) = assets.sheet(s.sheet, set) else { return };
    let b = Blit { sheet: 0, src: s.source, dst: s.dest };
    out.blit_rows(sheet, &b, 0..BAR_TOP);
    out.blit_rows(sheet, &b, BAR_BOTTOM..out.height);
}
