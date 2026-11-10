//! Composing pictures from the data pack: the level's background pattern
//! tiled from the top left, the still parts copied on top
//! (`quagmire_core::draw`). Pure: an RGB canvas, no SDL.

use std::collections::BTreeMap;

use anyhow::{Context, Result, anyhow};
use quagmire_core::draw::Blit;
use quagmire_core::level::Level;
use quagmire_data::pack::{Image, decode_png};

/// The play window: 512 x 364 (seg2:0x31f8).
pub const WIDTH: usize = 512;
pub const HEIGHT: usize = 364;

/// The decoded pictures of the pack.
pub struct Assets {
    pub sheets: BTreeMap<i16, Image>,
    pub patterns: BTreeMap<i16, Image>,
    pub pictures: BTreeMap<i16, Image>,
}

impl Assets {
    pub fn load(files: &BTreeMap<String, Vec<u8>>) -> Result<Assets> {
        let mut a = Assets { sheets: BTreeMap::new(), patterns: BTreeMap::new(), pictures: BTreeMap::new() };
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
        Ok(a)
    }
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
                if dx < 0 || dy < 0 || dx >= self.width as i32 || dy >= self.height as i32 {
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
    let mut c = Canvas::new(WIDTH, HEIGHT);
    let pattern = assets.patterns.get(&level.world.pattern).ok_or_else(|| anyhow!("pattern {} missing", level.world.pattern))?;
    c.tile(pattern);
    for b in quagmire_core::draw::still_parts(level) {
        let sheet = assets.sheets.get(&b.sheet).ok_or_else(|| anyhow!("sheet {} missing", b.sheet))?;
        c.blit(sheet, &b);
    }
    Ok(c)
}
