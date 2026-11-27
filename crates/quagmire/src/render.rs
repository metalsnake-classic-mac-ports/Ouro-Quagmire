//! Composing pictures from the data pack: the level's background pattern
//! tiled from the top left, the still parts copied on top
//! (`quagmire_core::draw`). Pure: an RGB canvas, no SDL.

use std::collections::BTreeMap;

use anyhow::{Context, Result, anyhow};
use quagmire_core::draw::{Blit, ENEMY_SHEETS};
use quagmire_core::game::{Game, Sheet, Source, Sprite, Stamp, Surface};
use quagmire_core::level::Level;
use quagmire_core::rect::Rect;
use quagmire_data::frames::Frames;
use quagmire_data::pack::{Image, decode_png};

use crate::settings::Edge;
use crate::text::{Face, Fonts, Fill, Line};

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
    /// Sheet 133 as the original draws it, with its right ends' top edge
    /// fixed (`sheets/133-fixed.png`) and with every pixel its region
    /// leaves out drawn (`sheets/133-full.png`), for the platform-edge
    /// option
    edge: Option<[Image; 3]>,
}

/// The sheet with the platform-edge fault (BUGS.md, "A white line on the
/// right end of red platforms") and the parts of it the fixes change: the
/// right ends' top edge, the middles' top edge, an item's 7 px (and their
/// copy below it, which no platform uses).
pub const EDGE_SHEET: i16 = 133;
const EDGE_RECTS: [Rect; 4] = [Rect::set(0, 9, 28, 10), Rect::set(0, 17, 58, 18), Rect::set(109, 18, 113, 20), Rect::set(109, 27, 113, 29)];

impl Assets {
    pub fn load(files: &BTreeMap<String, Vec<u8>>) -> Result<Assets> {
        let mut a = Assets { sheets: BTreeMap::new(), patterns: BTreeMap::new(), pictures: BTreeMap::new(), robot_left: Image { width: 0, height: 0, rgba: Vec::new() }, edge: None };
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
        let raw = match (a.sheets.get(&EDGE_SHEET), files.get(&format!("sheets/{EDGE_SHEET}-fixed.png")), files.get(&format!("sheets/{EDGE_SHEET}-full.png"))) {
            (Some(orig), Some(fixed), Some(full)) => {
                Some([orig.clone(), decode_png(fixed).context("the fixed platform sheet")?, decode_png(full).context("the fully fixed platform sheet")?])
            }
            _ => None,
        };
        paste_frames(&mut a.sheets, files)?;
        // the platform-edge variants: the sheet with its frames, the parts
        // the fixes change as each variant has them
        if let (Some(raw), Some(sheet)) = (raw, a.sheets.get(&EDGE_SHEET)) {
            a.edge = Some(raw.map(|v| {
                let mut img = sheet.clone();
                for r in EDGE_RECTS {
                    copy_rect(&v, &mut img, r, (r.left, r.top));
                }
                img
            }));
            // as before any set_edge: the original's
            a.set_edge(Edge::Original);
        }
        let robot = a.sheets.get(&ROBOT).ok_or_else(|| anyhow!("sheet {ROBOT} missing"))?;
        a.robot_left = mirrored(robot);
        Ok(a)
    }

    /// The platform-edge option: sheet 133 as the original draws it (white
    /// edges), fixed (the right ends yellow) or fully fixed (every edge
    /// yellow, the item blue). Without the fixed sheets in the pack, the
    /// original's.
    pub fn set_edge(&mut self, edge: Edge) {
        if let Some(sheets) = &self.edge {
            let i = Edge::ALL.iter().position(|&e| e == edge).unwrap();
            self.sheets.insert(EDGE_SHEET, sheets[i].clone());
        }
    }

    /// The picture a sprite is cut from; movers come from the level's set.
    pub fn sheet(&self, sheet: Sheet, set: i16) -> Option<&Image> {
        match sheet {
            Sheet::RobotRight => self.sheets.get(&ROBOT),
            Sheet::RobotLeft => Some(&self.robot_left),
            Sheet::Mover => self.sheets.get(&set),
            Sheet::Projectile => self.sheets.get(&PROJECTILE),
            Sheet::Enemy(k) => ENEMY_SHEETS.get(k as usize).and_then(|id| self.sheets.get(id)),
            // Sammy's (drawn by crate::sammy, not here)
            Sheet::RobotInvincible(_) | Sheet::Bonus | Sheet::Ending | Sheet::Hook | Sheet::Rotor => None,
        }
    }
}

/// Each frame's file (`frames/GROUP/NAME.png`, quagmire_data::frames)
/// drawn over its place in its sheet: the frames are the pack's unit a fan
/// dataset replaces, the sheets only where the frames are cut from. A frame
/// must have its size in the original (higher resolutions: not yet).
fn paste_frames(sheets: &mut BTreeMap<i16, Image>, files: &BTreeMap<String, Vec<u8>>) -> Result<()> {
    for f in Frames::list().frames {
        let path = f.path();
        let Some(data) = files.get(&path) else { continue };
        let img = decode_png(data).with_context(|| path.clone())?;
        let r = f.rect;
        let (w, h) = ((r.right - r.left) as usize, (r.bottom - r.top) as usize);
        if (img.width, img.height) != (w, h) {
            return Err(anyhow!("{path}: {}x{}, the frame is {w}x{h}", img.width, img.height));
        }
        let sheet = sheets.get_mut(&f.sheet).ok_or_else(|| anyhow!("{path}: sheet {} missing", f.sheet))?;
        copy_rect(&img, sheet, Rect::set(0, 0, w as i16, h as i16), (r.left, r.top));
    }
    Ok(())
}

/// The part `r` of `from` into `to` at `at` (alpha too).
fn copy_rect(from: &Image, to: &mut Image, r: Rect, at: (i16, i16)) {
    for y in 0..(r.bottom - r.top) as usize {
        for x in 0..(r.right - r.left) as usize {
            let (sx, sy) = (r.left as usize + x, r.top as usize + y);
            let (dx, dy) = (at.0 as usize + x, at.1 as usize + y);
            if sx < from.width && sy < from.height && dx < to.width && dy < to.height {
                let o = (sy * from.width + sx) * 4;
                let d = (dy * to.width + dx) * 4;
                to.rgba[d..d + 4].copy_from_slice(&from.rgba[o..o + 4]);
            }
        }
    }
}

pub(crate) fn mirrored(img: &Image) -> Image {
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

    /// An opaque picture at (0, 0), clipped.
    pub fn picture(&mut self, img: &Image) {
        for y in 0..img.height.min(self.height) {
            for x in 0..img.width.min(self.width) {
                let o = (y * img.width + x) * 4;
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
    /// A destination of another size than the source gets the source
    /// stretched to it, as QuickDraw does (the story sequences' Mr. Z: his
    /// frames are 23-27 px wide, his moves change the rect's width by
    /// other amounts; NOTES.md, "Story sequences").
    pub fn blit(&mut self, sheet: &Image, b: &Blit) {
        self.blit_rows(sheet, b, 0..self.height);
    }

    /// [`Canvas::blit`] for the destination rows in `rows` only.
    pub fn blit_rows(&mut self, sheet: &Image, b: &Blit, rows: std::ops::Range<usize>) {
        let (sw, sh) = ((b.src.right - b.src.left) as i32, (b.src.bottom - b.src.top) as i32);
        let (dw, dh) = ((b.dst.right - b.dst.left) as i32, (b.dst.bottom - b.dst.top) as i32);
        if sw <= 0 || sh <= 0 || dw <= 0 || dh <= 0 {
            return;
        }
        for y in 0..dh {
            for x in 0..dw {
                let (sx, sy) = (b.src.left as i32 + x * sw / dw, b.src.top as i32 + y * sh / dh);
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

/// Sammy's saved backgrounds, one per enemy slot 0-7 (CODE 7 0x2f34 makes
/// each 18 x 32 at its first use).
fn saved_backgrounds() -> Vec<Canvas> {
    (0..8).map(|_| Canvas::new(18, 32)).collect()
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
    /// The window without this frame's sprites (their places restored from
    /// the offscreen): what the sprites are drawn over between frames
    bare: Canvas,
    /// The sprites' places in the frame before and in this one, by id
    before: Vec<(u16, Rect)>,
    now: Vec<(u16, Rect)>,
    /// Sammy: the backgrounds saved under enemies 1-7 (18 x 32 each; the
    /// red robot's, [`Surface::Saved`]); not kept in a save
    saved: Vec<Canvas>,
}

impl Screen {
    pub fn new() -> Screen {
        Screen {
            offscreen: Canvas::new(WIDTH, HEIGHT),
            window: Canvas::new(WIDTH, HEIGHT),
            serial: None,
            bare: Canvas::new(WIDTH, HEIGHT),
            before: Vec::new(),
            now: Vec::new(),
            saved: saved_backgrounds(),
        }
    }

    /// A screen as saved: its pictures of the level `serial`.
    pub fn restored(offscreen: Canvas, window: Canvas, serial: u32) -> Screen {
        Screen { bare: window.clone(), offscreen, window, serial: Some(serial), before: Vec::new(), now: Vec::new(), saved: saved_backgrounds() }
    }

    /// The status bar's texts by the ports' rules: where the original shows
    /// the password (seg2:0xfea) the level's number, its name and its time;
    /// the deaths after one robot card; the score (seg2:0x17c8). The name
    /// box the original draws at the top left (seg2:0x428) is left out: the
    /// status bar names the level.
    pub fn lines(&self, game: &Game, fonts: &Fonts) -> Vec<Line> {
        Screen::texts(game, fonts)
    }

    /// [`Screen::lines`]: they come from the game alone (for a saved
    /// picture's preview too).
    pub fn texts(game: &Game, fonts: &Fonts) -> Vec<Line> {
        let mut out = Vec::new();
        let s = game.level_frames / 30;
        let (name, size) = fit_name(fonts, &game.level.name, NAME_WIDTH);
        let mut rows = vec![(format!("Level {}", game.level.number), 10.0)];
        rows.extend(name.into_iter().map(|n| (n, size)));
        rows.push((format!("{}:{:02}", s / 60, s % 60), 10.0));
        for (k, (text, size)) in rows.into_iter().enumerate() {
            out.push(Line { x: 8.0, baseline: 306.0 + 10.0 * k as f32, size, face: Face::Chicago, color: YELLOW, text, fill: Fill::Colour });
        }
        if game.count_deaths {
            // the "×" in the bolder face: New York's is a hairline
            out.push(Line { x: 186.0, baseline: 323.0, size: 16.0, face: Face::Chicago, color: YELLOW, text: "×".into(), fill: Fill::Colour });
            out.push(Line { x: 200.0, baseline: 324.0, size: 18.0, face: Face::NewYork, color: YELLOW, text: game.deaths.to_string(), fill: Fill::Colour });
        }
        if game.robot.score_shown >= 0 {
            out.push(Line { x: 426.0, baseline: 324.0, size: 18.0, face: Face::NewYork, color: YELLOW, text: game.robot.score_shown.to_string(), fill: Fill::Colour });
        }
        out
    }
}

const YELLOW: [u8; 3] = [255, 255, 0];

/// The room for the level's name left of the energy box.
const NAME_WIDTH: f32 = 64.0;

/// The level's name in at most two lines of Chicago 10 of `width`, broken
/// between words; only if it does not fit so it is made smaller (Sammy's
/// status bar too).
pub(crate) fn fit_name(fonts: &Fonts, name: &str, width: f32) -> (Vec<String>, f32) {
    let mut size = 10.0;
    loop {
        let lines = wrap(fonts, name, size, width);
        if size <= 6.0 || (lines.len() <= 2 && lines.iter().all(|l| fonts.width(Face::Chicago, size, l) <= width)) {
            return (lines, size);
        }
        size -= 0.5;
    }
}

/// Greedy line breaking at spaces (a word wider than a line gets its own).
fn wrap(fonts: &Fonts, text: &str, size: f32, width: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(l) if fonts.width(Face::Chicago, size, &format!("{l} {word}")) <= width => {
                l.push(' ');
                l.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

impl Screen {
    /// After a frame of the core: its stamps, then the sprite pass and the
    /// status bar.
    pub fn update(&mut self, game: &Game, assets: &Assets) -> Result<()> {
        // a level entered outside a frame (New Game): no `Stamp::Level` then
        let entered = self.serial != Some(game.picture_serial);
        if entered && !game.stamps.contains(&Stamp::Level) {
            self.enter(game, assets)?;
        }
        for st in &game.stamps {
            self.stamp(st, game, assets)?;
        }
        let moved_on = self.serial == Some(game.picture_serial);
        self.serial = Some(game.picture_serial);
        self.bare = self.window.clone();
        self.sprite_pass(game, assets);
        // where the sprites were: only within the same level
        self.before = if moved_on { std::mem::take(&mut self.now) } else { Vec::new() };
        self.now = game.sprites.iter().map(|s| (s.id, s.dest)).collect();
        status_bar(&mut self.window, game, assets);
        status_bar(&mut self.bare, game, assets);
        Ok(())
    }

    /// The window as shown at `alpha` (0..1) of the way from the last game
    /// frame to the next (the Ouro ports' rule: the picture at the
    /// display's rate): the sprites drawn over the bare window between
    /// where they were the frame before and where they are now. A sprite
    /// new in this frame, one that jumped (more than 32 px) or one whose
    /// size changed (spikes coming up: the top moves, the bottom stays - moved
    /// as a whole they would rise off the floor) is drawn where it is. At 1
    /// this is the window as the original shows it.
    pub fn between(&self, alpha: f32, game: &Game, assets: &Assets) -> Canvas {
        if alpha >= 1.0 || self.before.is_empty() {
            return self.window.clone();
        }
        let mut out = self.bare.clone();
        for s in &game.sprites {
            let mut s = *s;
            if let Some(&(_, b)) = self.before.iter().find(|(id, _)| *id == s.id) {
                let (dx, dy) = (s.dest.left - b.left, s.dest.top - b.top);
                let same_size = s.dest.right - s.dest.left == b.right - b.left && s.dest.bottom - s.dest.top == b.bottom - b.top;
                if same_size && dx.abs() <= 32 && dy.abs() <= 32 {
                    let back = |d: i16| ((1.0 - alpha) * d as f32).round() as i16;
                    let (bx, by) = (back(dx), back(dy));
                    s.dest = Rect::new(s.dest.top - by, s.dest.left - bx, s.dest.bottom - by, s.dest.right - bx);
                }
            }
            draw_sprite(&mut out, &s, game.level.world.set, assets);
        }
        out
    }

    /// After the platform-edge option changed: the level's platform ends
    /// drawn again (the pixels the options change, from the sheet now in use) in the
    /// offscreen and the window - only those pixels, so what the game drew
    /// since the level began stays.
    pub fn refresh_edge(&mut self, game: &Game, assets: &Assets) -> Result<()> {
        if !game.playing || !game.picture.iter().any(|b| b.sheet == EDGE_SHEET) {
            return Ok(());
        }
        let fresh = picture_of(&game.level, &game.picture, assets)?;
        for (b, e) in game.picture.iter().filter(|b| b.sheet == EDGE_SHEET).flat_map(|b| EDGE_RECTS.iter().map(move |e| (b, e))) {
            let (l, t) = (b.src.left.max(e.left), b.src.top.max(e.top));
            let (r, bo) = (b.src.right.min(e.right), b.src.bottom.min(e.bottom));
            for sy in t..bo {
                for sx in l..r {
                    let (x, y) = (b.dst.left + sx - b.src.left, b.dst.top + sy - b.src.top);
                    if let Some(p) = fresh.get(x, y) {
                        let i = y as usize * WIDTH + x as usize;
                        self.offscreen.rgb[i] = p;
                        self.window.rgb[i] = p;
                        self.bare.rgb[i] = p;
                    }
                }
            }
        }
        Ok(())
    }

    /// A game just started outside a frame (New Game, a level, after the
    /// intro): its level and status bar drawn now, as the original does
    /// before it fades in (seg2:0x1222), so the fade in shows them - the
    /// game's first frame runs only after the fade.
    pub fn started(&mut self, game: &Game, assets: &Assets) -> Result<()> {
        self.enter(game, assets)?;
        self.serial = Some(game.picture_serial);
        self.before.clear();
        self.now.clear();
        status_bar(&mut self.window, game, assets);
        self.bare = self.window.clone();
        Ok(())
    }

    fn enter(&mut self, game: &Game, assets: &Assets) -> Result<()> {
        self.offscreen = picture_of(&game.level, &game.picture, assets)?;
        self.window = self.offscreen.clone();
        Ok(())
    }

    fn stamp(&mut self, st: &Stamp, game: &Game, assets: &Assets) -> Result<()> {
        // Sammy's pictures, enemies' own sheets and save buffers are not
        // loaded yet (the Sammy frontend)
        let sammy_only = |s: Source| matches!(s, Source::Slot(_) | Source::Picture(_) | Source::Buffer(_));
        let sammy_only_to = |s: Surface| matches!(s, Surface::Slot(_) | Surface::Buffer(_));
        match *st {
            Stamp::Copy { from, to, .. } if sammy_only(from) || sammy_only_to(to) => return Ok(()),
            Stamp::Mask { from, mask, to, .. } if sammy_only(from) || sammy_only(mask) || sammy_only_to(to) => return Ok(()),
            _ => {}
        }
        match *st {
            Stamp::Level => self.enter(game, assets)?,
            // Sammy's ending's text (its frontend is not done)
            Stamp::EndingText { .. } => {}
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
            Stamp::Fill { to, rect } => {
                let c = self.surface(to);
                for y in rect.top.max(0)..rect.bottom.min(c.height as i16) {
                    for x in rect.left.max(0)..rect.right.min(c.width as i16) {
                        c.rgb[y as usize * c.width + x as usize] = [0, 0, 0];
                    }
                }
            }
        }
        Ok(())
    }

    fn surface(&mut self, s: Surface) -> &mut Canvas {
        match s {
            Surface::Offscreen => &mut self.offscreen,
            Surface::Window => &mut self.window,
            Surface::Saved(i) => &mut self.saved[i as usize],
            Surface::Slot(_) | Surface::Buffer(_) => unreachable!("left out in stamp()"),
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
                    Source::Saved(i) => self.saved[i as usize].get(x, y),
                    Source::Slot(_) | Source::Picture(_) | Source::Buffer(_) => None,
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
                    self.bare.rgb[o] = self.offscreen.rgb[o];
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
pub(crate) fn quickdraw_color(c: i32) -> [u8; 3] {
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
/// is black. By the ports' rules one card stands for the robot when
/// deaths are counted (the count is text, `Screen::lines`).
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
    let cards = if game.count_deaths { 1 } else { r.w2a.min(4) };
    for k in 1..=cards {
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

/// Continue and rewind keep the offscreen and the window (the saved
/// backgrounds are not kept: they are made again).
impl crate::timeline::Kept for Screen {
    fn pictures(&self) -> Vec<(String, &Canvas)> {
        vec![("offscreen".into(), &self.offscreen), ("window".into(), &self.window)]
    }

    fn texts(game: &Game, fonts: &Fonts) -> Vec<Line> {
        Screen::texts(game, fonts)
    }

    fn restored(mut pictures: std::collections::BTreeMap<String, Canvas>, _rest: serde_json::Value, game: &Game) -> Result<Screen> {
        let mut take = |name: &str| {
            let c = pictures.remove(name).ok_or_else(|| anyhow::anyhow!("no {name} picture"))?;
            if (c.width, c.height) != (WIDTH, HEIGHT) {
                return Err(anyhow::anyhow!("{name}: picture of {} x {}", c.width, c.height));
            }
            Ok(c)
        };
        let offscreen = take("offscreen")?;
        let window = take("window")?;
        Ok(Screen::restored(offscreen, window, game.picture_serial))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quagmire_core::game::Input;

    /// Between frames: at 1 the window as the original shows it; halfway a
    /// CopyMask into a rect of another size stretches the source (Mr. Z in
    /// the story sequences: 27 px of his frame into 25), as QuickDraw.
    #[test]
    fn blit_stretches() {
        // a sheet of 4 x 1: red, green, blue, transparent
        let mut rgba = Vec::new();
        for p in [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [9, 9, 9, 0]] {
            rgba.extend_from_slice(&p);
        }
        let sheet = Image { width: 4, height: 1, rgba };
        let row = |dst: Rect| {
            let mut c = Canvas::new(8, 1);
            c.blit(&sheet, &Blit { sheet: 0, src: Rect::set(0, 0, 4, 1), dst });
            c.rgb[..(dst.right as usize)].to_vec()
        };
        let (r, g, b, k) = ([255, 0, 0], [0, 255, 0], [0, 0, 255], [0, 0, 0]);
        assert_eq!(row(Rect::set(0, 0, 4, 1)), [r, g, b, k]);
        assert_eq!(row(Rect::set(0, 0, 2, 1)), [r, b]);
        assert_eq!(row(Rect::set(0, 0, 8, 1)), [r, r, g, g, b, b, k, k]);
    }

    /// A game started from the menu shows its level at once (what the fade
    /// in brightens), and its first frame gives the same picture as without.
    #[test]
    fn a_started_game_shows_its_level() {
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"])).unwrap();
        let assets = Assets::load(&files).unwrap();
        for start in [None, Some(7)] {
            let mut g = Game::new(scripts.clone(), 1);
            match start {
                None => g.new_game(&Input::default()),
                Some(n) => g.start_level(n, &Input::default()),
            }
            let mut s = Screen::new();
            s.started(&g, &assets).unwrap();
            let lit = s.window.rgb.iter().filter(|p| **p != [0, 0, 0]).count();
            assert!(lit > s.window.rgb.len() / 2, "{start:?}: the level shown ({lit} pixels)");
            assert_eq!(s.between(0.3, &g, &assets).rgb, s.window.rgb);
            // after the first frame the same as without (the level drawn
            // by update then)
            g.frame(&Input { ticks: 1000, ..Input::default() });
            s.update(&g, &assets).unwrap();
            let mut plain = Screen::new();
            plain.update(&g, &assets).unwrap();
            assert!(s.offscreen.rgb == plain.offscreen.rgb && s.window.rgb == plain.window.rgb, "{start:?}: the first frame as without");
        }
    }

    /// moving mover is drawn halfway (level 2's lift, 1 px a frame: at
    /// 0.5 it is the window of the frame before only where nothing moves).
    #[test]
    fn drawing_between_frames() {
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"])).unwrap();
        let assets = Assets::load(&files).unwrap();
        let mut g = Game::new(scripts, 1);
        g.start_level(2, &Input::default());
        let mut s = Screen::new();
        let mut input = Input { ticks: 1000, ..Input::default() };
        for _ in 0..60 {
            g.frame(&input);
            input.ticks += 2;
            s.update(&g, &assets).unwrap();
        }
        assert!(s.between(1.0, &g, &assets).rgb == s.window.rgb);
        let lift = g.sprites.iter().find(|p| p.id == 11).copied().expect("the lift");
        let before = s.before.iter().find(|(id, _)| *id == 11).unwrap().1;
        assert_ne!(lift.dest, before, "the lift moves");
        // at 0: the sprites where they were the frame before
        let at0 = s.between(0.0, &g, &assets);
        let mut moved = g.clone();
        for p in &mut moved.sprites {
            if let Some((_, b)) = s.before.iter().find(|(id, _)| *id == p.id) {
                p.dest = *b;
            }
        }
        let mut want = s.bare.clone();
        for p in &moved.sprites {
            draw_sprite(&mut want, p, g.level.world.set, &assets);
        }
        assert!(at0.rgb == want.rgb);
        assert!(at0.rgb != s.window.rgb);
    }

    /// The platform-edge option in level 1: Fixed gives the two red
    /// platforms' right ends a yellow top edge (56 pixels, as the
    /// screenshot of the original shows them white), Full also every
    /// middle piece's; nothing else changes; Original again is the
    /// original's.
    #[test]
    fn frames_replace_their_part_of_the_sheet() {
        let mut files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        // the pack's frames are cut from its sheets: loading changes nothing
        let a = Assets::load(&files).unwrap();
        for (id, img) in &a.sheets {
            let raw = decode_png(&files[&format!("sheets/{id}.png")]).unwrap();
            assert!(img.rgba == raw.rgba, "sheet {id}");
        }
        // a frame replaced (as a fan dataset would): its part of the sheet,
        // mirrored for the robot facing left
        let red = Image { width: 12, height: 44, rgba: [255, 0, 0, 255].repeat(12 * 44) };
        files.insert("frames/robot/stand.png".into(), quagmire_data::pack::encode_png(&red, true));
        let a = Assets::load(&files).unwrap();
        let px = |img: &Image, x: usize, y: usize| img.rgba[(y * img.width + x) * 4..][..4].to_vec();
        assert_eq!(px(&a.sheets[&137], 78, 49), [255, 0, 0, 255]);
        assert_eq!(px(&a.sheets[&137], 89, 92), [255, 0, 0, 255]);
        assert_ne!(px(&a.sheets[&137], 90, 92), [255, 0, 0, 255]);
        assert_eq!(px(&a.robot_left, 397 - 79, 49), [255, 0, 0, 255]);
        // the wrong size is an error naming the file
        let small = Image { width: 6, height: 22, rgba: vec![0; 6 * 22 * 4] };
        files.insert("frames/robot/stand.png".into(), quagmire_data::pack::encode_png(&small, true));
        let err = Assets::load(&files).err().unwrap().to_string();
        assert!(err.contains("frames/robot/stand.png"), "{err}");
    }

    #[test]
    fn platform_edge_option() {
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"])).unwrap();
        let mut assets = Assets::load(&files).unwrap();
        let mut g = Game::new(scripts, 1);
        g.start_level(1, &Input::default());
        let mut s = Screen::new();
        g.frame(&Input { ticks: 1000, ..Input::default() });
        s.update(&g, &assets).unwrap();
        let (off, win) = (s.offscreen.rgb.clone(), s.window.rgb.clone());
        let mut fixed = Vec::new();
        for (edge, at_least) in [(Edge::Fixed, 56), (Edge::Full, 57)] {
            assets.set_edge(edge);
            s.refresh_edge(&g, &assets).unwrap();
            let changed: Vec<usize> = (0..off.len()).filter(|&i| s.offscreen.rgb[i] != off[i]).collect();
            if edge == Edge::Fixed {
                assert_eq!(changed.len(), 56);
                fixed = changed.clone();
            } else {
                assert!(changed.len() >= at_least && fixed.iter().all(|i| changed.contains(i)), "{}", changed.len());
            }
            for &i in &changed {
                assert_eq!(off[i], [255, 255, 255]);
                assert_eq!(s.offscreen.rgb[i], [255, 255, 0]);
                assert_eq!(s.window.rgb[i], [255, 255, 0]);
            }
            assert_eq!((0..win.len()).filter(|&i| s.window.rgb[i] != win[i]).count(), changed.len());
            // a level drawn anew with the sheet is the same
            assert!(picture_of(&g.level, &g.picture, &assets).unwrap().rgb.iter().zip(&s.offscreen.rgb).all(|(a, b)| a == b));
        }
        assets.set_edge(Edge::Original);
        s.refresh_edge(&g, &assets).unwrap();
        assert!(s.offscreen.rgb == off && s.window.rgb == win);
    }

    /// Level 1's spikes coming up (the top 2 px higher a frame, the bottom
    /// on the floor) are drawn as they are, not moved up between frames.
    #[test]
    fn growing_spikes_stay_on_the_floor() {
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"])).unwrap();
        let assets = Assets::load(&files).unwrap();
        let mut g = Game::new(scripts, 1);
        g.start_level(1, &Input::default());
        let mut s = Screen::new();
        let mut input = Input { ticks: 1000, ..Input::default() };
        let mut seen = 0;
        for _ in 0..200 {
            g.frame(&input);
            input.ticks += 2;
            s.update(&g, &assets).unwrap();
            for p in &g.sprites {
                let Some(&(_, b)) = s.before.iter().find(|(id, _)| *id == p.id) else { continue };
                if p.dest.bottom == b.bottom && p.dest.top < b.top {
                    seen += 1;
                    let at = s.between(0.3, &g, &assets);
                    for y in p.dest.top..p.dest.bottom {
                        for x in p.dest.left..p.dest.right {
                            assert_eq!(at.get(x, y), s.window.get(x, y), "({x}, {y})");
                        }
                    }
                }
            }
        }
        assert!(seen > 0, "no spikes came up");
    }
}
