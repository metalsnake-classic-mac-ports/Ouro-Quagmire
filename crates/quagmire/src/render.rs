//! Composing pictures from the data pack: the level's background pattern
//! tiled from the top left, the still parts copied on top
//! (`quagmire_core::draw`). Pure: an RGB canvas, no SDL.

use std::collections::BTreeMap;

use anyhow::{Context, Result, anyhow};
use quagmire_core::draw::{Blit, ENEMY_SHEETS};
use quagmire_core::game::{Game, Sheet, Source, Sprite, Stamp, Surface};
use quagmire_core::level::Level;
use quagmire_core::rect::Rect;
use quagmire_data::pack::{Image, decode_png};

use crate::text::{Face, Fonts, Line};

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

    pub fn get(&self, x: i16, y: i16) -> Option<[u8; 3]> {
        (x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height).then(|| self.rgb[y as usize * self.width + x as usize])
    }

    /// Pixels (row by row, `dst`'s size) into `dst` where `keep(x, y)`
    /// (offsets in the rect) and the pixel exists.
    pub fn put(&mut self, dst: Rect, pixels: &[Option<[u8; 3]>], keep: impl Fn(i32, i32) -> bool) {
        let w = (dst.right - dst.left).max(0) as usize;
        for (k, p) in pixels.iter().enumerate() {
            let Some(p) = p else { continue };
            let (x, y) = ((k % w.max(1)) as i32, (k / w.max(1)) as i32);
            let (dx, dy) = (dst.left as i32 + x, dst.top as i32 + y);
            if w == 0 || dy >= dst.bottom as i32 || dx < 0 || dy < 0 || dx as usize >= self.width || dy as usize >= self.height || !keep(x, y) {
                continue;
            }
            self.rgb[dy as usize * self.width + dx as usize] = *p;
        }
    }

    /// QuickDraw's `LineTo` with a pen of (w, h): the pen's rect at every
    /// point of the line.
    pub fn line(&mut self, from: (i16, i16), to: (i16, i16), pen: (i16, i16), c: [u8; 3]) {
        let (mut x, mut y) = (from.0 as i32, from.1 as i32);
        let (x1, y1) = (to.0 as i32, to.1 as i32);
        let (dx, dy) = ((x1 - x).abs(), -(y1 - y).abs());
        let (sx, sy) = (if x < x1 { 1 } else { -1 }, if y < y1 { 1 } else { -1 });
        let mut err = dx + dy;
        loop {
            self.fill(Rect::set(x as i16, y as i16, x as i16 + pen.0, y as i16 + pen.1), c);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// QuickDraw's `FrameRect` with a 1-px pen.
    pub fn frame(&mut self, r: Rect, c: [u8; 3]) {
        self.fill(Rect::set(r.left, r.top, r.right, r.top + 1), c);
        self.fill(Rect::set(r.left, r.bottom - 1, r.right, r.bottom), c);
        self.fill(Rect::set(r.left, r.top, r.left + 1, r.bottom), c);
        self.fill(Rect::set(r.right - 1, r.top, r.right, r.bottom), c);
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

/// The original's two pictures: the level's offscreen (`-0xd94`) and the
/// window (`-0xd34`). The game routines draw into either ([`Stamp`]); the
/// sprite pass (seg3:0x6b8) restores the sprites' places in the window from
/// the offscreen and draws them there, so what is drawn only into the
/// window stays until a sprite passes or the game restores it.
pub struct Screen {
    pub offscreen: Canvas,
    pub window: Canvas,
    serial: Option<u32>,
    /// The passwords of the settings (levels 5, 10, ..., 45)
    passwords: [String; 9],
    /// The status bar's password line as drawn when the level was entered
    password: Option<(String, [u8; 3])>,
    /// The name box: its rect, its pixels as drawn, its text
    name_box: Option<(Rect, Vec<[u8; 3]>, String)>,
}

impl Screen {
    pub fn new(passwords: [String; 9]) -> Screen {
        Screen { offscreen: Canvas::new(WIDTH, HEIGHT), window: Canvas::new(WIDTH, HEIGHT), serial: None, passwords, password: None, name_box: None }
    }

    /// The status bar's texts (seg2:0xfea, drawn when a level is entered;
    /// seg2:0x17c8, the score).
    pub fn lines(&self, game: &Game) -> Vec<Line> {
        let mut out = vec![Line { x: 8.0, baseline: 312.0, size: 10.0, face: Face::Chicago, color: YELLOW, text: "PASSWORD:".into(), mask: None }];
        if let Some((text, color)) = &self.password {
            out.push(Line { x: 8.0, baseline: 332.0, size: 10.0, face: Face::Chicago, color: *color, text: text.clone(), mask: None });
        }
        if let Some((r, pixels, text)) = &self.name_box {
            // the text shows where the window still shows the box as drawn
            // (a sprite passing over it covers it)
            let (x, y, w, h) = (r.left as usize, r.top as usize, (r.right - r.left) as usize, (r.bottom - r.top) as usize);
            let mut bits = Vec::with_capacity(w * h);
            for yy in y..y + h {
                for xx in x..x + w {
                    let p = pixels[(yy - y) * w + xx - x];
                    bits.push(self.window.rgb[yy * WIDTH + xx] == p && self.offscreen.rgb[yy * WIDTH + xx] == p);
                }
            }
            out.push(Line { x: 9.0, baseline: 17.0, size: 12.0, face: Face::Chicago, color: BLACK, text: text.clone(), mask: Some((x, y, w, h, bits)) });
        }
        if game.robot.score_shown >= 0 {
            out.push(Line { x: 426.0, baseline: 324.0, size: 18.0, face: Face::NewYork, color: YELLOW, text: game.robot.score_shown.to_string(), mask: None });
        }
        out
    }
}

/// seg2:0x102a: the level's password (levels 6, 12, 16, 21, 26, 31, 36,
/// 41, 46 show those of levels 5, 10, ..., 45) in yellow, else dashes in
/// blue; "INVALID" in red after a cheat.
fn password_line(passwords: &[String; 9], level: i16, cheated: bool) -> (String, [u8; 3]) {
    if cheated {
        return ("  INVALID".into(), quickdraw_color(205));
    }
    match [6, 12, 16, 21, 26, 31, 36, 41, 46].iter().position(|&l| l == level) {
        Some(k) => (passwords[k].clone(), YELLOW),
        None => ("   ------".into(), quickdraw_color(409)),
    }
}

const YELLOW: [u8; 3] = [255, 255, 0];

impl Screen {
    /// After a frame of the core: its stamps, then the sprite pass and the
    /// status bar.
    pub fn update(&mut self, game: &Game, assets: &Assets, fonts: &Fonts) -> Result<()> {
        // a level entered outside a frame (New Game): no `Stamp::Level` then
        let entered = self.serial != Some(game.picture_serial);
        if entered && !game.stamps.contains(&Stamp::Level) {
            self.enter(game, assets, fonts)?;
        }
        for st in &game.stamps {
            self.stamp(st, game, assets, fonts)?;
        }
        self.serial = Some(game.picture_serial);
        self.sprite_pass(game, assets);
        status_bar(&mut self.window, game, assets);
        Ok(())
    }

    fn enter(&mut self, game: &Game, assets: &Assets, fonts: &Fonts) -> Result<()> {
        self.offscreen = picture_of(&game.level, &game.picture, assets)?;
        // seg2:0x428: "Level n  name" in Chicago 12, black, at (9, 17) in a
        // white box from (4, 4) to its width + 13 and 21, framed black, and
        // around it a frame in the world's colour (`-0x650`)
        let text = format!("Level {}  {}", game.level.number, game.level.name);
        let w = fonts.width(Face::Chicago, 12.0, &text).round() as i16;
        let r = Rect::set(4, 4, w + 13, 21);
        self.offscreen.fill(r, [255, 255, 255]);
        self.offscreen.frame(r, BLACK);
        self.offscreen.frame(Rect::set(r.left - 1, r.top - 1, r.right + 1, r.bottom + 1), quickdraw_color(game.level.world.frame_color));
        let pixels = (r.top..r.bottom).flat_map(|y| (r.left..r.right).map(move |x| (x, y))).map(|(x, y)| self.offscreen.get(x, y).unwrap_or(BLACK)).collect();
        self.name_box = Some((r, pixels, text));
        self.window = self.offscreen.clone();
        self.password = Some(password_line(&self.passwords, game.level.number, game.cheated));
        Ok(())
    }

    fn stamp(&mut self, st: &Stamp, game: &Game, assets: &Assets, fonts: &Fonts) -> Result<()> {
        match *st {
            Stamp::Level => self.enter(game, assets, fonts)?,
            Stamp::Erase { to, rect } => {
                let Some(p) = assets.patterns.get(&game.level.world.pattern) else { return Ok(()) };
                let c = self.surface(to);
                for y in rect.top.max(0)..rect.bottom.min(c.height as i16) {
                    for x in rect.left.max(0)..rect.right.min(c.width as i16) {
                        let (x, y) = (x as usize, y as usize);
                        let o = ((y % p.height) * p.width + x % p.width) * 4;
                        c.rgb[y * c.width + x] = [p.rgba[o], p.rgba[o + 1], p.rgba[o + 2]];
                    }
                }
            }
            Stamp::Copy { from, to, src, dst } => {
                let pixels = self.read(from, src, assets);
                self.surface(to).put(dst, &pixels, |_, _| true);
            }
            Stamp::Mask { from, mask, to, src, mask_rect, dst } => {
                let pixels = self.read(from, src, assets);
                let m = mask_image(mask, assets);
                self.surface(to).put(dst, &pixels, |x, y| {
                    let (mx, my) = (mask_rect.left as i32 + x, mask_rect.top as i32 + y);
                    m.is_some_and(|m| mx >= 0 && my >= 0 && (mx as usize) < m.width && (my as usize) < m.height && m.rgba[(my as usize * m.width + mx as usize) * 4 + 3] != 0)
                });
            }
            Stamp::Line { to, from, end, pen, color } => self.surface(to).line(from, end, pen, quickdraw_color(color)),
        }
        Ok(())
    }

    fn surface(&mut self, s: Surface) -> &mut Canvas {
        match s {
            Surface::Offscreen => &mut self.offscreen,
            Surface::Window => &mut self.window,
        }
    }

    /// The pixels of `r` in a source (None outside it).
    fn read(&self, from: Source, r: Rect, assets: &Assets) -> Vec<Option<[u8; 3]>> {
        let mut out = Vec::new();
        for y in r.top..r.bottom {
            for x in r.left..r.right {
                out.push(match from {
                    Source::Offscreen => self.offscreen.get(x, y),
                    Source::Window => self.window.get(x, y),
                    // a mask read as a picture: black where set, else white
                    Source::SmallMask | Source::EnemyMask(_) => mask_image(from, assets)
                        .and_then(|m| pixel(m, x, y))
                        .map(|p| if p[3] != 0 { [0, 0, 0] } else { [255, 255, 255] }),
                    Source::Small | Source::Enemy(_) => mask_image(from, assets).and_then(|m| pixel(m, x, y)).map(|p| [p[0], p[1], p[2]]),
                });
            }
        }
        out
    }

    /// seg3:0x6b8: every queued sprite's old and new place, merged with
    /// every other such place it meets (again and again), cut at the
    /// status bar band; there the offscreen is copied, the group's sprites
    /// drawn over it in queue order, and the result shown in the window.
    fn sprite_pass(&mut self, game: &Game, assets: &Assets) {
        let q = &game.sprites;
        let union = |a: Rect, b: Rect| -> Rect {
            match (empty(a), empty(b)) {
                (true, true) => Rect::default(),
                (true, false) => b,
                (false, true) => a,
                _ => Rect::new(a.top.min(b.top), a.left.min(b.left), a.bottom.max(b.bottom), a.right.max(b.right)),
            }
        };
        let places: Vec<Rect> = q.iter().map(|s| union(s.old, s.dest)).collect();
        let mut used = vec![true; q.len()];
        for i in 0..q.len() {
            if !used[i] {
                continue;
            }
            let mut group = vec![false; q.len()];
            let mut r = places[i];
            loop {
                let mut grew = false;
                for j in 0..q.len() {
                    if used[j] && meets(r, places[j]) {
                        used[j] = false;
                        group[j] = true;
                        r = union(r, places[j]);
                        grew = true;
                    }
                }
                if !grew {
                    break;
                }
            }
            group[i] = true;
            let band = Rect::new(BAR_TOP as i16, 0, BAR_BOTTOM as i16, WIDTH as i16);
            if meets(r, band) {
                if r.top < BAR_TOP as i16 {
                    r.bottom = BAR_TOP as i16;
                } else if r.bottom > BAR_TOP as i16 {
                    r.top = BAR_BOTTOM as i16;
                } else {
                    continue;
                }
            }
            if empty(r) {
                continue;
            }
            let mut buffer = self.offscreen.clone();
            for (j, s) in q.iter().enumerate().skip(i) {
                if group[j] {
                    draw_sprite(&mut buffer, s, game.level.world.set, assets);
                }
            }
            for y in r.top.max(0)..r.bottom.min(HEIGHT as i16) {
                for x in r.left.max(0)..r.right.min(WIDTH as i16) {
                    let o = y as usize * WIDTH + x as usize;
                    self.window.rgb[o] = buffer.rgb[o];
                }
            }
        }
    }
}

fn empty(r: Rect) -> bool {
    r.top >= r.bottom || r.left >= r.right
}

/// QuickDraw `SectRect` as a test.
fn meets(a: Rect, b: Rect) -> bool {
    a.top.max(b.top) < a.bottom.min(b.bottom) && a.left.max(b.left) < a.right.min(b.right)
}

/// The sheet behind a source that is a sheet or a mask (the mask is the
/// sheet's alpha).
fn mask_image(s: Source, assets: &Assets) -> Option<&Image> {
    match s {
        Source::Small | Source::SmallMask => assets.sheets.get(&PROJECTILE),
        Source::Enemy(k) | Source::EnemyMask(k) => ENEMY_SHEETS.get(k as usize).and_then(|id| assets.sheets.get(id)),
        _ => None,
    }
}

fn pixel(img: &Image, x: i16, y: i16) -> Option<[u8; 4]> {
    if x < 0 || y < 0 || x as usize >= img.width || y as usize >= img.height {
        return None;
    }
    let o = (y as usize * img.width + x as usize) * 4;
    Some([img.rgba[o], img.rgba[o + 1], img.rgba[o + 2], img.rgba[o + 3]])
}

/// The old QuickDraw colours (`ForeColor`) on the 8-bit screen: the
/// nearest colour of the standard palette (seen for red, green, yellow;
/// cyan, blue and magenta by the same rule).
fn quickdraw_color(c: i32) -> [u8; 3] {
    match c {
        30 => [255, 255, 255],
        69 => YELLOW,
        137 => [255, 0, 153],
        273 => [0, 153, 255],
        205 => [221, 0, 0],
        341 => GREEN,
        409 => [0, 0, 204],
        _ => BLACK,
    }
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
