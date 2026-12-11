//! Sammy the Cyclebot's screen in play: the level's offscreen and the
//! window (640 x 480 each), carrying out what the core asks for - the
//! level's drawing (`Game::sammy_picture`, CODE 2 0x40bc), the game
//! routines' stamps, the sprite pass (CODE 3 0x778) - and the status bar
//! (CODE 2 0x53b2) and name box (CODE 2 0x3e5a) by the ports' rules.
//! Pure: RGB canvases, no SDL.
//!
//! Sammy draws with separate masks (CopyMask): a mask picture is black
//! where the sheet's pixel is drawn. Facing left the robot comes from a
//! mirrored copy of its sheet and mask (CODE 1 0x5420), as Quagmire's.

use std::collections::BTreeMap;

use quagmire_core::draw_sammy::{Buffer, ENEMY_SHEETS, Paint, Port, set_sheet};
use quagmire_core::game::{Game, Sheet, Source, Sprite, Stamp, Surface};
use quagmire_core::rect::Rect;

use crate::render::{Canvas, quickdraw_color};
use crate::sammy::{Assets, HEIGHT, WIDTH};
use crate::text::{Face, Fonts, Fill, Line};

/// The robot's sheet and mask (CODE 2 0x2bb6: PICT 137, 138).
pub const ROBOT: i16 = 137;
pub const ROBOT_MASK: i16 = 138;
/// The port's names for the pictures the start-up makes from them: the
/// mirrored sheet and mask (`-0x186c`, `-0x1868`) and the masks the robot
/// blinks through while invincible (`-0x1858` right, `-0x185c` left).
pub const ROBOT_LEFT: i16 = -137;
pub const ROBOT_MASK_LEFT: i16 = -138;
pub const BLINK_MASK: i16 = -1;
pub const BLINK_MASK_LEFT: i16 = -2;

/// Small things: projectiles, the domes, the robot's card (`-0x1880`,
/// mask `-0x187c`).
const SMALL: i16 = 132;
const SMALL_MASK: i16 = 131;

/// The status bar's band (CODE 3 0x778 draws no sprite there) and its
/// picture (`-0x46a`, copied to (0, 396) at every level: CODE 2 0x53e0).
pub const BAR_TOP: i16 = 396;
pub const BAR_BOTTOM: i16 = 448;
const BAR_PICTURE: i16 = 129;
/// The column of picture 129 drawn twice (see `status_bar`).
const BAR_DOUBLED: usize = 444;
/// The ports' rules put the level's name, number and time at the bar's
/// left: the energy and fuel boxes (picture 129's x 73..219 with their
/// arrows), the robot card and the deaths move right by this much, into
/// room the original leaves free before the projectiles (x 379 on).
const SHIFT: i16 = 50;
const BOXES_LEFT: i16 = 70;
const BOXES_RIGHT: i16 = 224;
/// The name's room: from x 10 to the moved energy box.
const NAME_WIDTH: f32 = (BOXES_LEFT + SHIFT - 16) as f32;

const BLACK: [u8; 3] = [0, 0, 0];
const YELLOW: [u8; 3] = [255, 255, 0];

/// The original's pictures while playing.
pub struct Screen {
    pub offscreen: Canvas,
    pub window: Canvas,
    /// The window without the sprites (their places restored from the
    /// offscreen): what they are drawn over between game frames
    bare: Canvas,
    /// `-0x1878`: where the sprite pass composes a group
    scratch: Canvas,
    /// The backgrounds saved under enemies 1-7 (`-0x197a + 4 i`, 18 x 32)
    saved: Vec<Canvas>,
    /// The save buffers of the level's drawing (items, the lock's wall,
    /// the trap doors)
    buffers: [Canvas; 3],
    /// Sheets the game drew into (the hopper's eyes go into its kind's
    /// sheet, CODE 3 0x1b88): copies of the pack's, by PICT id
    changed: BTreeMap<i16, Canvas>,
    /// The background pattern the level was drawn with (`EraseRect`'s)
    pattern: i16,
    serial: Option<u32>,
    /// The sprites' places in the frame before and in this one, by id
    before: Vec<(u16, Rect)>,
    now: Vec<(u16, Rect)>,
}

fn buffer_index(b: Buffer) -> usize {
    match b {
        Buffer::Items => 0,
        Buffer::LockWall => 1,
        Buffer::TrapDoors => 2,
    }
}

/// Pixels read from a picture: `width` x `height` of the original's, at
/// `scale` (`scale` x `scale` pixels each), None outside it.
struct Grab {
    width: i32,
    height: i32,
    scale: i32,
    pixels: Vec<Option<[u8; 3]>>,
}

impl Grab {
    /// The pixel for (x, y) (pixels at the scale) of a destination of
    /// (dw, dh) (the original's): QuickDraw stretches the source to the
    /// destination; at a scale above 1 each of the original's pixels brings
    /// its block (as `Canvas::blit`).
    fn at(&self, x: i32, y: i32, dw: i32, dh: i32) -> Option<[u8; 3]> {
        if self.width <= 0 || self.height <= 0 {
            return None;
        }
        let k = self.scale;
        let (sx, sy) = ((x / k) * self.width / dw * k + x % k, (y / k) * self.height / dh * k + y % k);
        self.pixels[(sy * self.width * k + sx) as usize]
    }
}

fn grab(c: &Canvas, r: Rect) -> Grab {
    let (w, h) = ((r.right - r.left).max(0) as i32, (r.bottom - r.top).max(0) as i32);
    let pixels = c.read(Rect::new(r.top, r.left, r.top + h as i16, r.left + w as i16));
    Grab { width: w, height: h, scale: c.scale as i32, pixels }
}

/// Pixels into `dst` (stretched from `src`), where the mask is black (no
/// mask: everywhere).
fn put(to: &mut Canvas, dst: Rect, src: &Grab, mask: Option<&Grab>) {
    put_shifted(to, dst, src, mask, (0, 0));
}

/// [`put`] moved by `shift` pixels at the canvas' scale (a sprite between
/// two game frames).
fn put_shifted(to: &mut Canvas, dst: Rect, src: &Grab, mask: Option<&Grab>, shift: (i32, i32)) {
    let k = to.scale as i32;
    let (dw, dh) = ((dst.right - dst.left) as i32, (dst.bottom - dst.top) as i32);
    if dw <= 0 || dh <= 0 {
        return;
    }
    for y in 0..dh * k {
        let dy = dst.top as i32 * k + y + shift.1;
        if dy < 0 || dy >= to.height as i32 {
            continue;
        }
        for x in 0..dw * k {
            let dx = dst.left as i32 * k + x + shift.0;
            if dx < 0 || dx >= to.width as i32 {
                continue;
            }
            if let Some(m) = mask
                && m.at(x, y, dw, dh) != Some(BLACK)
            {
                continue;
            }
            if let Some(p) = src.at(x, y, dw, dh) {
                to.rgb[dy as usize * to.width + dx as usize] = p;
            }
        }
    }
}

/// Copy `r` of `from` into the same place of `to`.
fn empty(r: Rect) -> bool {
    r.top >= r.bottom || r.left >= r.right
}

/// QuickDraw `SectRect` as a test.
fn meets(a: Rect, b: Rect) -> bool {
    a.top.max(b.top) < a.bottom.min(b.bottom) && a.left.max(b.left) < a.right.min(b.right)
}

/// QuickDraw `UnionRect` (an empty rect adds nothing).
fn union(a: Rect, b: Rect) -> Rect {
    match (empty(a), empty(b)) {
        (true, true) => Rect::default(),
        (true, false) => b,
        (false, true) => a,
        _ => Rect::new(a.top.min(b.top), a.left.min(b.left), a.bottom.max(b.bottom), a.right.max(b.right)),
    }
}

/// A sprite's sheet and mask by PICT id (the port's ids for the robot's
/// made pictures).
fn sheet_ids(sheet: Sheet, game: &Game) -> (i16, i16) {
    match sheet {
        Sheet::RobotRight => (ROBOT, ROBOT_MASK),
        Sheet::RobotLeft => (ROBOT_LEFT, ROBOT_MASK_LEFT),
        Sheet::RobotInvincible(true) => (ROBOT, BLINK_MASK),
        Sheet::RobotInvincible(false) => (ROBOT_LEFT, BLINK_MASK_LEFT),
        Sheet::Mover => set_sheet(game.level.drawn.set),
        Sheet::Projectile => (SMALL, SMALL_MASK),
        Sheet::Enemy(k) => {
            let id = ENEMY_SHEETS.get(k as usize).copied().unwrap_or(0);
            (id, id + 1)
        }
        Sheet::Bonus => (220, 221),
        Sheet::Ending => (quagmire_core::sammy_ending::ENDING_PICTURE, quagmire_core::sammy_ending::ENDING_MASK),
        Sheet::Hook => (188, 189),
        Sheet::Rotor => (186, 187),
    }
}

/// Enemy i's sheet (`-0x1858 + 4 i`): its kind's own.
fn slot_sheet(game: &Game, i: u8) -> i16 {
    let kind = game.level.enemies.get(i as usize).map_or(0, |e| e.kind);
    ENEMY_SHEETS.get(kind as usize).copied().unwrap_or(0)
}

impl Screen {
    #[cfg(test)]
    pub fn new() -> Screen {
        Screen::at(1)
    }

    /// A screen at `scale` (as `crate::render::Screen::at`).
    pub fn at(scale: usize) -> Screen {
        let full = || Canvas::scaled(WIDTH, HEIGHT, scale);
        Screen {
            offscreen: full(),
            window: full(),
            bare: full(),
            scratch: full(),
            saved: (0..8).map(|_| Canvas::scaled(18, 32, scale)).collect(),
            buffers: [full(), full(), full()],
            changed: BTreeMap::new(),
            pattern: 0,
            serial: None,
            before: Vec::new(),
            now: Vec::new(),
        }
    }

    /// A sheet as the game has it now (changed or the pack's).
    fn sheet<'a>(&'a self, id: i16, assets: &'a Assets) -> Option<&'a Canvas> {
        self.changed.get(&id).or_else(|| assets.canvas(id))
    }

    /// After a frame of the core: the level drawn when one was entered,
    /// its stamps, the sprite pass, the status bar.
    pub fn update(&mut self, game: &Game, assets: &Assets) {
        // the scale changed: the level drawn again at the new one
        if self.window.scale != assets.scale {
            *self = Screen::at(assets.scale);
        }
        if self.serial != Some(game.picture_serial) && !game.stamps.contains(&Stamp::Level) {
            self.enter(game, assets);
        }
        for st in &game.stamps {
            self.stamp(st, game, assets);
        }
        let moved_on = self.serial == Some(game.picture_serial);
        self.serial = Some(game.picture_serial);
        self.bare.clone_from(&self.window);
        self.sprite_pass(game, assets);
        self.before = if moved_on { std::mem::take(&mut self.now) } else { Vec::new() };
        self.now = game.sprites.iter().map(|s| (s.id, s.dest)).collect();
        status_bar(&mut self.window, game, assets);
        status_bar(&mut self.bare, game, assets);
    }

    /// The level's drawing (CODE 2 0x40bc) into the offscreen and the
    /// window, its saves into the buffers.
    fn enter(&mut self, game: &Game, assets: &Assets) {
        self.changed.clear();
        let mut port = Port::Level;
        for p in &game.sammy_picture {
            match *p {
                Paint::SetPort(to) => port = to,
                Paint::Background(id) => {
                    self.pattern = id;
                    if let Some(pattern) = assets.patterns.get(&id) {
                        self.offscreen.tile(pattern);
                        self.window.tile(pattern);
                    }
                }
                Paint::Mask { sheet, mask, src, mask_rect, dst } => {
                    let (Some(s), Some(m)) = (assets.canvas(sheet), assets.canvas(mask)) else { continue };
                    // CopyMask names its destination: always the level's
                    // offscreen, whatever the port (the domes come after
                    // SetPort(window), before the offscreen is shown)
                    let (s, m) = (grab(s, src), grab(m, mask_rect));
                    put(&mut self.offscreen, dst, &s, Some(&m));
                }
                Paint::Save { buffer, src, dst } => {
                    let g = grab(&self.offscreen, src);
                    put(&mut self.buffers[buffer_index(buffer)], dst, &g, None);
                }
                Paint::Line { from, to, color } => self.port(port).line(from, to, (1, 1), quickdraw_color(color)),
                // the ports' rules: the status bar names the level (as
                // Quagmire's port); the box is not drawn
                Paint::NameBox => {}
                Paint::Present => self.window.clone_from(&self.offscreen),
            }
        }
    }

    fn port(&mut self, p: Port) -> &mut Canvas {
        match p {
            Port::Level => &mut self.offscreen,
            Port::Window => &mut self.window,
        }
    }

    fn surface(&mut self, s: Surface, game: &Game, assets: &Assets) -> Option<&mut Canvas> {
        Some(match s {
            Surface::Offscreen => &mut self.offscreen,
            Surface::Window => &mut self.window,
            Surface::Saved(i) => self.saved.get_mut(i as usize)?,
            Surface::Buffer(b) => &mut self.buffers[buffer_index(b)],
            Surface::Slot(i) => {
                let id = slot_sheet(game, i);
                if !self.changed.contains_key(&id) {
                    let copy = assets.canvas(id)?.clone();
                    self.changed.insert(id, copy);
                }
                self.changed.get_mut(&id)?
            }
        })
    }

    fn read(&self, from: Source, r: Rect, game: &Game, assets: &Assets) -> Option<Grab> {
        let c = match from {
            Source::Offscreen => &self.offscreen,
            Source::Window => &self.window,
            Source::Small => self.sheet(SMALL, assets)?,
            Source::SmallMask => self.sheet(SMALL_MASK, assets)?,
            Source::Enemy(k) => self.sheet(*ENEMY_SHEETS.get(k as usize)?, assets)?,
            Source::EnemyMask(k) => self.sheet(*ENEMY_SHEETS.get(k as usize)? + 1, assets)?,
            Source::Saved(i) => self.saved.get(i as usize)?,
            Source::Slot(i) => self.sheet(slot_sheet(game, i), assets)?,
            Source::Picture(id) => self.sheet(id, assets)?,
            Source::Buffer(b) => &self.buffers[buffer_index(b)],
        };
        Some(grab(c, r))
    }

    fn stamp(&mut self, st: &Stamp, game: &Game, assets: &Assets) {
        match *st {
            Stamp::Level => self.enter(game, assets),
            // the ending's text lines: into the window only (the wipe copies
            // the offscreen over them)
            Stamp::EndingText { line } => assets.draw_ending_line(&mut self.window, line as usize),
            Stamp::Erase { to, rect } => {
                let Some(p) = assets.patterns.get(&self.pattern) else { return };
                let Some(c) = self.surface(to, game, assets) else { return };
                let rect = crate::render::scaled_rect(rect, c.scale);
                for y in rect.top.max(0)..rect.bottom.min(c.height as i16) {
                    for x in rect.left.max(0)..rect.right.min(c.width as i16) {
                        let (x, y) = (x as usize, y as usize);
                        // (the pattern is loaded at the scale)
                        let o = ((y % p.height) * p.width + x % p.width) * 4;
                        c.rgb[y * c.width + x] = [p.rgba[o], p.rgba[o + 1], p.rgba[o + 2]];
                    }
                }
            }
            Stamp::Copy { from, to, src, dst } => {
                let Some(g) = self.read(from, src, game, assets) else { return };
                if let Some(c) = self.surface(to, game, assets) {
                    put(c, dst, &g, None);
                }
            }
            Stamp::Mask { from, mask, to, src, mask_rect, dst } => {
                let (Some(g), Some(m)) = (self.read(from, src, game, assets), self.read(mask, mask_rect, game, assets)) else { return };
                if let Some(c) = self.surface(to, game, assets) {
                    put(c, dst, &g, Some(&m));
                }
            }
            Stamp::Line { to, from, end, pen, color } => {
                if let Some(c) = self.surface(to, game, assets) {
                    c.line(from, end, pen, quickdraw_color(color));
                }
            }
            Stamp::Fill { to, rect } => {
                if let Some(c) = self.surface(to, game, assets) {
                    c.fill(rect, BLACK);
                }
            }
        }
    }

    /// A sprite through its mask; `keep_bar`: the status bar's rows stay
    /// as they were (drawn between game frames).
    fn draw_sprite(&self, out: &mut Canvas, s: &Sprite, game: &Game, assets: &Assets, keep_bar: bool) {
        self.draw_sprite_shifted(out, s, game, assets, keep_bar, (0, 0));
    }

    /// [`Screen::draw_sprite`] moved by `shift` pixels at the canvas' scale.
    fn draw_sprite_shifted(&self, out: &mut Canvas, s: &Sprite, game: &Game, assets: &Assets, keep_bar: bool, shift: (i32, i32)) {
        let (sheet, mask) = sheet_ids(s.sheet, game);
        let (Some(c), Some(m)) = (self.sheet(sheet, assets), assets.canvas(mask)) else { return };
        let (g, mg) = (grab(c, s.source), grab(m, s.source));
        let rows = |y: i16| y as usize * out.scale * out.width;
        let band = rows(BAR_TOP)..rows(BAR_BOTTOM).min(out.rgb.len());
        let kept = keep_bar.then(|| out.rgb[band.clone()].to_vec());
        put_shifted(out, s.dest, &g, Some(&mg), shift);
        if let Some(rows) = kept {
            out.rgb[band].copy_from_slice(&rows);
        }
    }

    /// CODE 3 0x778: each queued sprite's old and new place, merged with
    /// every other such place it meets (again and again); the group's
    /// rect cut at the status bar's band - one that reaches over it is
    /// shown above and below it (Quagmire's only above) -, the offscreen
    /// copied there into the scratch picture, the group's sprites drawn
    /// over it in queue order, the rect shown in the window.
    fn sprite_pass(&mut self, game: &Game, assets: &Assets) {
        let q = &game.sprites;
        let places: Vec<Rect> = q.iter().map(|s| union(s.old, s.dest)).collect();
        let mut free = vec![true; q.len()];
        for i in 0..q.len() {
            if !free[i] {
                continue;
            }
            let mut r = places[i];
            let mut group = vec![false; q.len()];
            loop {
                let mut grew = false;
                for j in 0..q.len() {
                    if free[j] && meets(r, places[j]) {
                        free[j] = false;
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
            let mut both = false;
            if meets(r, Rect::new(BAR_TOP, 0, BAR_BOTTOM, WIDTH as i16)) {
                if r.top < BAR_TOP && r.bottom > BAR_TOP {
                    both = true;
                } else if r.top < BAR_TOP {
                    r.bottom = BAR_TOP;
                } else if r.bottom > BAR_TOP {
                    r.top = BAR_BOTTOM;
                } else {
                    continue;
                }
            }
            self.scratch.copy_rect_from(&self.offscreen, r);
            let mut scratch = std::mem::replace(&mut self.scratch, Canvas::new(0, 0));
            for (s, _) in q.iter().zip(&group).filter(|(_, g)| **g) {
                self.draw_sprite(&mut scratch, s, game, assets, false);
            }
            let parts = if both {
                vec![Rect::new(r.top, r.left, BAR_TOP, r.right), Rect::new(BAR_BOTTOM, r.left, r.bottom, r.right)]
            } else {
                vec![r]
            };
            for p in parts {
                self.window.copy_rect_from(&scratch, p);
                self.bare.copy_rect_from(&self.offscreen, p);
            }
            self.scratch = scratch;
        }
    }

    /// The window at `alpha` (0..1) of the way from the last game frame to
    /// the next: the sprites over the bare window between where they were
    /// the frame before and where they are now (as Quagmire's
    /// `render::Screen::between`).
    #[cfg(test)]
    pub fn between(&self, alpha: f32, game: &Game, assets: &Assets) -> Canvas {
        let mut out = Canvas::new(0, 0);
        self.between_into(alpha, game, assets, &mut out);
        out
    }

    /// [`Screen::between`] into `out` (its memory used again).
    pub fn between_into(&self, alpha: f32, game: &Game, assets: &Assets, out: &mut Canvas) {
        if alpha >= 1.0 || self.before.is_empty() {
            out.clone_from(&self.window);
            return;
        }
        out.clone_from(&self.bare);
        let k = out.scale as f32;
        for s in &game.sprites {
            // how far back, in pixels at the canvas' scale
            let mut shift = (0, 0);
            if let Some(&(_, b)) = self.before.iter().find(|(id, _)| *id == s.id) {
                let (dx, dy) = (s.dest.left - b.left, s.dest.top - b.top);
                let same_size = s.dest.right - s.dest.left == b.right - b.left && s.dest.bottom - s.dest.top == b.bottom - b.top;
                if same_size && dx.abs() <= 32 && dy.abs() <= 32 {
                    let back = |d: i16| ((1.0 - alpha) * d as f32 * k).round() as i32;
                    shift = (-back(dx), -back(dy));
                }
            }
            self.draw_sprite_shifted(out, s, game, assets, true, shift);
        }
    }

    /// The texts in the status bar by the ports' rules (as Quagmire's
    /// port): where the original shows the password the level's number,
    /// its name (the name box at the top left, CODE 2 0x3e5a, is not
    /// drawn) and its time; the deaths after one robot card; the score
    /// (New York 18, CODE 2 0x5806).
    pub fn lines(&self, game: &Game, fonts: &Fonts) -> Vec<Line> {
        Screen::texts(game, fonts)
    }

    /// [`Screen::lines`]: they come from the game alone (for a saved
    /// picture's preview too).
    pub fn texts(game: &Game, fonts: &Fonts) -> Vec<Line> {
        let mut out = Vec::new();
        let s = game.level_frames / 30;
        let (name, size) = crate::render::fit_name(fonts, &game.level.name, NAME_WIDTH);
        let mut rows = vec![(format!("Level {}", game.level.number), 10.0)];
        rows.extend(name.into_iter().map(|n| (n, size)));
        rows.push((format!("{}:{:02}", s / 60, s % 60), 10.0));
        // centred in the bar's four rows (two to four lines)
        let first = 410.0 + 5.0 * (4 - rows.len().min(4)) as f32;
        for (k, (text, size)) in rows.into_iter().enumerate() {
            out.push(Line { x: 10.0, baseline: first + 10.0 * k as f32, size, face: Face::Chicago, color: YELLOW, text, fill: Fill::Colour });
        }
        if game.count_deaths {
            let x = f32::from(SHIFT);
            out.push(Line { x: 271.0 + x, baseline: 428.0, size: 16.0, face: Face::Chicago, color: YELLOW, text: "×".into(), fill: Fill::Colour });
            out.push(Line { x: 285.0 + x, baseline: 429.0, size: 18.0, face: Face::NewYork, color: YELLOW, text: game.deaths.to_string(), fill: Fill::Colour });
        }
        out.push(Line { x: 554.0, baseline: 428.0, size: 18.0, face: Face::NewYork, color: YELLOW, text: game.robot.score.to_string(), fill: Fill::Colour });
        out
    }
}


/// The status bar (CODE 2 0x53b2) as it follows from the game's state: the
/// picture at (0, 396); the energy box black and red up to energy / 2
/// (yellow while invincible; CODE 2 0x569a), the fuel box black and green
/// up to fuel / 10 (0x5564); one robot card (the deaths are text; the
/// original shows a card per life, 0x54ac); a dot per projectile, four
/// rows of five (0x5946, 0x5a0a: rows at y 414, 424, 404, 434).
/// The status bar's picture as drawn: CODE 2 0x53e0 CopyBits the 639 px
/// picture into (0, 396)-(640, 448), so QuickDraw stretches it by a
/// column: one is doubled (MAME: one of 431-458, all black there; the
/// right part 1 px further right, x 639 black). None without the picture.
pub(crate) fn wide_bar(assets: &Assets) -> Option<Canvas> {
    let bar = assets.canvas(BAR_PICTURE)?;
    let k = bar.scale;
    let (bar_width, bar_height) = bar.logical();
    let mut wide = Canvas::scaled(WIDTH, bar_height, k);
    for y in 0..wide.height {
        for x in 0..wide.width {
            // the original's column, the place in its block kept
            let column = x / k;
            let from = if column <= BAR_DOUBLED { column } else { column - 1 };
            let from = (from.min(bar_width - 1)) * k + x % k;
            wide.rgb[y * wide.width + x] = bar.rgb[y * bar.width + from];
        }
    }
    Some(wide)
}

fn status_bar(out: &mut Canvas, game: &Game, assets: &Assets) {
    if let (Some(bar), Some(wide)) = (assets.canvas(BAR_PICTURE), &assets.wide_bar) {
        out.paste(wide, (0, BAR_TOP));
        // the energy and fuel boxes with their arrows moved right, inside
        // the bar's frame (room for the level's name at the left)
        let boxes = Rect::set(BOXES_LEFT, 5, BOXES_RIGHT, 47);
        out.fill(Rect::set(BOXES_LEFT, BAR_TOP + 5, BOXES_LEFT + SHIFT, BAR_TOP + 47), BLACK);
        put(out, Rect::set(BOXES_LEFT + SHIFT, BAR_TOP + 5, BOXES_RIGHT + SHIFT, BAR_TOP + 47), &grab(bar, boxes), None);
    }
    let r = &game.robot;
    let x = SHIFT;
    out.fill(Rect::set(75 + x, 409, 140 + x, 424), BLACK);
    let energy = r.energy.clamp(0, 131) / 2;
    let red = if r.sammy.b12 { YELLOW } else { quickdraw_color(205) };
    out.fill(Rect::set(75 + x, 409, 75 + x + energy, 424), red);
    out.fill(Rect::set(153 + x, 409, 218 + x, 424), BLACK);
    out.fill(Rect::set(153 + x, 409, 153 + x + r.sammy.fuel.clamp(0, 655) / 10, 424), quickdraw_color(341));
    let (Some(small), Some(mask)) = (assets.canvas(SMALL), assets.canvas(SMALL_MASK)) else { return };
    let card = Rect::set(4, 0, 29, 32);
    put(out, Rect::set(240 + x, 406, 265 + x, 438), &grab(small, card), Some(&grab(mask, card)));
    for n in 1..=r.projectiles.clamp(0, 20) {
        let (top, k) = match n {
            1..=5 => (414, n),
            6..=10 => (424, n - 5),
            11..=15 => (404, n - 10),
            _ => (434, n - 15),
        };
        let left = 379 + 12 * (k - 1);
        // CODE 2 0x58ec: the dot's picture by the projectile's kind
        let src = if r.b[n as usize].1 == 2 { Rect::set(0, 4, 4, 8) } else { Rect::set(0, 0, 4, 4) };
        put(out, Rect::set(left, top, left + 4, top + 4), &grab(small, src), Some(&grab(mask, src)));
    }
}

/// What Continue and rewind keep of Sammy's screen besides its pictures.
#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct Rest {
    pattern: i16,
    serial: Option<u32>,
}

/// Continue and rewind keep every picture the game draws into and reads
/// back: the offscreen, the window, the three save buffers, the
/// backgrounds saved under enemies (`saved0`..), the sheets the game drew
/// into (`sheet<id>`); and the background pattern and the level's serial. The bare window and the sprites' places of the frame
/// before are not kept: after a restore the first picture is the window
/// itself (no sprites drawn in between until the next game frame).
impl crate::timeline::Kept for Screen {
    const WIDTH: usize = WIDTH;

    fn pictures(&self) -> Vec<(String, &Canvas)> {
        let mut v = vec![("offscreen".to_string(), &self.offscreen), ("window".to_string(), &self.window)];
        for (k, b) in self.buffers.iter().enumerate() {
            v.push((format!("buffer{k}"), b));
        }
        for (k, s) in self.saved.iter().enumerate() {
            v.push((format!("saved{k}"), s));
        }
        for (id, c) in &self.changed {
            v.push((format!("sheet{id}"), c));
        }
        v
    }

    fn texts(game: &Game, fonts: &Fonts) -> Vec<Line> {
        Screen::texts(game, fonts)
    }

    fn rest(&self) -> serde_json::Value {
        serde_json::to_value(Rest { pattern: self.pattern, serial: self.serial }).unwrap_or_default()
    }

    fn restored(mut pictures: BTreeMap<String, Canvas>, rest: serde_json::Value, _game: &Game) -> anyhow::Result<Screen> {
        let rest: Rest = serde_json::from_value(rest)?;
        let scale = pictures.get("window").map_or(1, |w| w.scale);
        let mut s = Screen::at(scale);
        let mut take = |name: &str, into: &mut Canvas| -> anyhow::Result<()> {
            let c = pictures.remove(name).ok_or_else(|| anyhow::anyhow!("no {name} picture"))?;
            if (c.width, c.height, c.scale) != (into.width, into.height, into.scale) {
                return Err(anyhow::anyhow!("{name}: picture of {} x {}", c.width, c.height));
            }
            *into = c;
            Ok(())
        };
        take("offscreen", &mut s.offscreen)?;
        take("window", &mut s.window)?;
        for k in 0..s.buffers.len() {
            take(&format!("buffer{k}"), &mut s.buffers[k])?;
        }
        for k in 0..s.saved.len() {
            take(&format!("saved{k}"), &mut s.saved[k])?;
        }
        for (name, c) in pictures {
            if let Some(id) = name.strip_prefix("sheet").and_then(|n| n.parse::<i16>().ok()) {
                s.changed.insert(id, c);
            }
        }
        s.bare = s.window.clone();
        s.pattern = rest.pattern;
        s.serial = rest.serial;
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quagmire_core::game::Input;
    use quagmire_core::level::Title;

    /// Sammy's pack: its files, scripts and pictures; None when the work
    /// folder has none.
    fn pack() -> Option<(Vec<quagmire_core::level::Script>, Assets)> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../re/work/sammy/ouro-sammy-data.zip");
        let Ok(zip) = std::fs::read(&path) else {
            eprintln!("skipped: {} missing", path.display());
            return None;
        };
        let files = quagmire_data::pack::read_zip(&zip).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        Some((scripts, Assets::load(&files).unwrap()))
    }

    fn frame(game: &mut Game, screen: &mut Screen, assets: &Assets, k: i32, keymap: [u8; 16]) {
        game.frame(&Input { ticks: 1000 + 2 * k, keymap, ..Input::default() });
        screen.update(game, assets);
    }

    /// The domes are drawn into the level's offscreen though the port is
    /// the window then (CopyMask names its destination): level 1's exit
    /// dome is there. Through it (the special key, Q, under it) the
    /// screen shows level 2 as entering it anew does.
    #[test]
    fn domes_shown_and_the_next_level_drawn() {
        let Some((scripts, assets)) = pack() else { return };
        let mut game = Game::sammy(scripts.clone(), 1);
        game.new_game(&Input::default());
        let mut screen = Screen::new();
        screen.update(&game, &assets);
        let exit = game.level.teleporters[2].rect;
        let pattern = assets.patterns.get(&screen.pattern).unwrap();
        let mut plain = Canvas::new(WIDTH, HEIGHT);
        plain.tile(pattern);
        let changed = |c: &Canvas| (exit.top..exit.bottom).flat_map(|y| (exit.left..exit.right).map(move |x| (x, y))).filter(|&(x, y)| c.get(x, y) != plain.get(x, y)).count();
        assert!(changed(&screen.offscreen) > 100, "the exit dome is not in the offscreen");
        assert!(changed(&screen.window) > 100, "the exit dome is not in the window");

        // dome_exit_l1 of re/tools/sammy_scenarios.txt: under the dome, Q
        for k in 0..50 {
            frame(&mut game, &mut screen, &assets, k, [0; 16]);
        }
        let r = &mut game.robot.rect;
        *r = Rect::new(100 - (r.bottom - r.top), 40, 100, 40 + r.right - r.left);
        game.robot.platform = 2;
        let mut q = [0u8; 16];
        q[0x0c >> 3] |= 1 << (0x0c & 7);
        for k in 50..130 {
            frame(&mut game, &mut screen, &assets, k, if (55..57).contains(&k) { q } else { [0; 16] });
        }
        assert_eq!(game.level.number, 2);
        let mut fresh = Game::sammy(scripts, 1);
        fresh.start_level(2, &Input::default());
        let mut entered = Screen::new();
        entered.update(&fresh, &assets);
        let differing = screen.offscreen.rgb.iter().zip(&entered.offscreen.rgb).filter(|(a, b)| a != b).count();
        assert_eq!(differing, 0, "the offscreen after the teleport is not level 2's");
    }

    /// A cut from a sheet: sheet, mask (0: none), the rect in the sheet,
    /// the rect in the mask. The robot's mirrored sheets as the sheet's
    /// own (the rect mirrored back).
    pub(crate) type Cut = (i16, i16, [i16; 4], [i16; 4]);

    fn sides(r: Rect) -> [i16; 4] {
        [r.left, r.top, r.right, r.bottom]
    }

    fn mirror_back(r: Rect, width: i16) -> Rect {
        Rect::set(width - r.right, r.top, width - r.left, r.bottom)
    }

    /// The cuts a run of the game makes: the level's drawing, the sprites,
    /// the stamps from sheets, and the status bar's pieces.
    pub(crate) fn census(levels: impl Iterator<Item = i16>, seeds: &[u32], frames: i32, ending: bool) -> std::collections::BTreeSet<Cut> {
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        let assets = Assets::load(&files).unwrap();
        let robot_width = assets.canvas(ROBOT).unwrap().width as i16;
        let mut cuts = std::collections::BTreeSet::new();
        // the status bar (`status_bar`): the deaths' card and the dots
        for r in [Rect::set(4, 0, 29, 32), Rect::set(0, 0, 4, 4), Rect::set(0, 4, 4, 8)] {
            cuts.insert((SMALL, SMALL_MASK, sides(r), sides(r)));
        }
        let mut add = |sheet: i16, mask: i16, src: Rect, mask_rect: Rect| {
            if src.right <= src.left || src.bottom <= src.top {
                return;
            }
            let (sheet, src) = if sheet == ROBOT_LEFT { (ROBOT, mirror_back(src, robot_width)) } else { (sheet, src) };
            let (mask, mask_rect) = match mask {
                ROBOT_MASK_LEFT | BLINK_MASK_LEFT => (ROBOT_MASK, mirror_back(mask_rect, robot_width)),
                BLINK_MASK => (ROBOT_MASK, mask_rect),
                m => (m, mask_rect),
            };
            cuts.insert((sheet, mask, sides(src), sides(mask_rect)));
        };
        let levels: Vec<i16> = levels.collect();
        for &seed in seeds {
            for &level in &levels {
                let mut game = Game::sammy(scripts.clone(), seed);
                game.count_deaths = true;
                game.start_level(level, &Input::default());
                if ending {
                    game.ending.dest = Rect::set(230, 248, 259, 295);
                    game.sequence = 20;
                }
                let mut rng = seed.wrapping_mul(2654435761) | 1;
                let mut held = [0u8; 16];
                for k in 0..frames {
                    // keys held for a while, changed now and then
                    rng ^= rng << 13;
                    rng ^= rng >> 17;
                    rng ^= rng << 5;
                    if k % 20 == 0 {
                        held = [0; 16];
                        for (bit, byte, key) in [(2u32, 0usize, 0x04u8), (0, 0, 0x01), (1, 0, 0x02), (13, 1, 0x20), (27, 6, 0x02), (12, 1, 0x10)] {
                            if rng >> (bit + 3) & 1 == 1 {
                                held[byte] |= key;
                            }
                        }
                    }
                    let input = Input { ticks: 1000 + 2 * k, keymap: held, button: rng & 7 == 0, mouse: ((rng >> 8) as i16 & 511, (rng >> 20) as i16 & 383), ..Input::default() };
                    game.frame(&input);
                    for p in &game.sammy_picture {
                        if let Paint::Mask { sheet, mask, src, mask_rect, .. } = *p {
                            add(sheet, mask, src, mask_rect);
                        }
                    }
                    for sp in &game.sprites {
                        let (sheet, mask) = sheet_ids(sp.sheet, &game);
                        add(sheet, mask, sp.source, sp.source);
                    }
                    let id = |src: &Source| match *src {
                        Source::Small => Some(SMALL),
                        Source::SmallMask => Some(SMALL_MASK),
                        Source::Enemy(k) => ENEMY_SHEETS.get(k as usize).copied(),
                        Source::EnemyMask(k) => ENEMY_SHEETS.get(k as usize).map(|id| id + 1),
                        Source::Slot(i) => Some(slot_sheet(&game, i)),
                        Source::Picture(id) => Some(id),
                        _ => None,
                    };
                    let stamps: Vec<_> = game
                        .stamps
                        .iter()
                        .filter_map(|st| match st {
                            Stamp::Copy { from, src, .. } => id(from).map(|s| (s, 0, *src, Rect::default())),
                            Stamp::Mask { from, mask, src, mask_rect, .. } => id(from).map(|s| (s, id(mask).unwrap_or(0), *src, *mask_rect)),
                            _ => None,
                        })
                        .collect();
                    for (sheet, mask, src, mask_rect) in stamps {
                        add(sheet, mask, src, mask_rect);
                    }
                }
            }
        }
        cuts
    }

    /// Every cut a run makes lies in one frame of its sheet, and its mask
    /// is the frame's (at the same place) where the frame carries one: the
    /// frames cover what the game draws (levels 1-100 a while, the ending).
    #[test]
    fn the_frames_cover_the_cuts() {
        let frames = quagmire_data::frames::Frames::sammy_list();
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let assets = Assets::load(&files).unwrap();
        let mut cuts = census(1..=100, &[1], 400, false);
        cuts.extend(census(std::iter::once(100), &[1], 2500, true));
        let mut missing = Vec::new();
        for (sheet, mask, src, mask_rect) in &cuts {
            // the part in the sheet (beyond it nothing is drawn: the
            // crawler's (79, 6) is past its 37 px sheet)
            let p = &assets.pictures[sheet];
            let r = Rect::set(src[0].max(0), src[1].max(0), src[2].min(p.width as i16), src[3].min(p.height as i16));
            if r.right <= r.left || r.bottom <= r.top {
                continue;
            }
            match frames.find(*sheet, r) {
                Some(f) if f.mask == 0 || (f.mask == *mask && src == mask_rect) || *mask == 0 => {}
                Some(f) => missing.push(format!("{sheet} {src:?}: mask {mask} at {mask_rect:?}, the frame's {}", f.mask)),
                None => missing.push(format!("{sheet} {src:?}: in no frame")),
            }
        }
        assert!(cuts.len() > 500 && missing.is_empty(), "{} cuts; {missing:#?}", cuts.len());
    }

    /// `OURO_CENSUS=file cargo test census -- --ignored`: every cut of a
    /// long run through all levels (and the ending), for the frame list.
    #[test]
    #[ignore]
    fn census_of_the_cuts() {
        let mut cuts = census(1..=100, &[1, 2, 3, 4, 5, 6], 3000, false);
        cuts.extend(census(std::iter::once(100), &[1, 2, 3], 3000, true));
        let out: String = cuts
            .iter()
            .map(|(s, m, r, mr)| format!("{s} {m} {} {} {} {} {} {} {} {}\n", r[0], r[1], r[2], r[3], mr[0], mr[1], mr[2], mr[3]))
            .collect();
        std::fs::write(std::env::var("OURO_CENSUS").unwrap(), out).unwrap();
    }

    /// The status bar against MAME's screenshot of level 1 (the original
    /// running, `re/work/sammy/mame/level1.png`; skipped without it): the
    /// part the port leaves as it is - the frame, the projectiles' dots,
    /// "SCORE:", the stretched picture - pixel for pixel, through MAME's
    /// colours. Not compared: the left part the port
    /// changed (the name in place of "PASSWORD:", the boxes moved right,
    /// the deaths' card), the score's digits (text over the picture),
    /// and the energy and fuel (their state at that moment).
    #[test]
    fn the_status_bar_as_in_mame() {
        let shot = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../re/work/sammy/mame/level1.png");
        let Ok(png) = std::fs::read(&shot) else { return };
        let mame = quagmire_data::pack::decode_png(&png).unwrap();
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        let assets = Assets::load(&files).unwrap();
        let mut game = Game::sammy(scripts, 1);
        game.start_level(1, &Input::default());
        let mut screen = Screen::new();
        screen.update(&game, &assets);
        if let Ok(out) = std::env::var("OURO_BAR_PNG") {
            std::fs::write(out, crate::timeline::png(&screen.window)).unwrap();
        }
        // MAME shows the screen's colours through its own curve (each
        // channel: 0x33 75, 0x66 123, 0x99 163, 0xcc 199, 0xff 232)
        let curve = |v: u8| match v {
            0 => 0,
            0x33 => 75,
            0x66 => 123,
            0x99 => 163,
            0xcc => 199,
            0xff => 232,
            other => other,
        };
        let (mut same, mut differ) = (0, Vec::new());
        for y in BAR_TOP as usize..BAR_BOTTOM as usize {
            for x in (0..WIDTH).filter(|&x| x < 9 || (320..540).contains(&x) || x >= 600) {
                let m = &mame.rgba[(y * mame.width + x) * 4..][..3];
                if screen.window.rgb[y * WIDTH + x].map(curve) == [m[0], m[1], m[2]] {
                    same += 1;
                } else {
                    differ.push((x, y));
                }
            }
        }
        assert!(differ.is_empty(), "{same} pixels the same, {} differ, first {:?}", differ.len(), &differ[..differ.len().min(10)]);
    }

    /// The ending's first line: drawn into the window in white, centred
    /// (CODE 7 0x384c), and wiped completely when its time is down to 20
    /// (the core's rect from the line's width: without the widths it would
    /// stay). `OURO_ENDING_PNG=file` saves the window with the line.
    #[test]
    fn the_ending_lines_are_drawn_and_wiped() {
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        let assets = Assets::load(&files).unwrap();
        assert_eq!(assets.ending_lines.len(), quagmire_core::sammy_ending::ENDING_LINES - 1);
        let mut game = Game::sammy(scripts, 1);
        game.ending_widths = assets.ending_widths();
        game.start_level(100, &Input::default());
        let mut screen = Screen::new();
        screen.update(&game, &assets);
        game.frame(&Input { ticks: 1000, ..Input::default() });
        screen.update(&game, &assets);
        // straight to the first line
        game.sequence = 55;
        let before = screen.window.clone();
        game.frame(&Input { ticks: 1002, ..Input::default() });
        screen.update(&game, &assets);
        // the rows around the line (elsewhere the level moves on)
        let white: Vec<(usize, usize)> = (190..240)
            .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
            .filter(|&(x, y)| screen.window.rgb[y * WIDTH + x] == [255, 255, 255] && before.rgb[y * WIDTH + x] != [255, 255, 255])
            .collect();
        if let Ok(out) = std::env::var("OURO_ENDING_PNG") {
            std::fs::write(out, crate::timeline::png(&screen.window)).unwrap();
        }
        let left = white.iter().map(|p| p.0).min().unwrap() as i32;
        let right = white.iter().map(|p| p.0).max().unwrap() as i32 + 1;
        let (top, bottom) = (white.iter().map(|p| p.1).min().unwrap(), white.iter().map(|p| p.1).max().unwrap());
        assert!((left + right - 640).abs() <= 3, "centred: {left}..{right}");
        assert!(top > 190 && bottom < 230 && top >= 200, "in the wiped rows: {top}..{bottom}");
        // the core's x is the pen's: 'S' starts 2 px after it (its offset)
        assert_eq!(game.ending.count_b + 2, left as i16, "the core's x is the line's");
        assert_eq!(game.ending.text_width, assets.ending_widths()[0]);
        // 50 frames on (its time 70 down to 20): wiped
        for k in 0..60 {
            game.frame(&Input { ticks: 1004 + 2 * k, ..Input::default() });
            screen.update(&game, &assets);
            if game.ending.text_time < 20 {
                break;
            }
        }
        let left_over = white.iter().filter(|&&(x, y)| screen.window.rgb[y * WIDTH + x] == [255, 255, 255]).count();
        assert_eq!(left_over, 0, "the line is wiped");
    }

    /// What a frame's stamps draw reaches the bare window the pictures
    /// between frames are drawn over: after each frame it differs from the
    /// window only within the sprites' places (all of them together) and
    /// the status bar (as Quagmire's `stamps_reach_the_bare_window`).
    #[test]
    fn stamps_reach_the_bare_window() {
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        let assets = Assets::load(&files).unwrap();
        let mut stamped = 0;
        for level in [3, 7, 12, 21] {
            let mut game = Game::sammy(scripts.clone(), 5);
            game.start_level(level, &Input::default());
            let mut screen = Screen::new();
            for k in 0..300 {
                let mut keymap = [0u8; 16];
                keymap[0] |= if (k / 90) % 2 == 0 { 1 << 2 } else { 1 };
                if k % 40 < 4 {
                    keymap[6] |= 1 << 1; // space: jump
                }
                game.frame(&Input { ticks: 1000 + 2 * k, keymap, button: k % 25 < 2, mouse: (300, 200 + (k % 7) as i16 * 20), ..Input::default() });
                screen.update(&game, &assets);
                stamped += game.stamps.iter().filter(|st| !matches!(st, Stamp::Level)).count();
                let places = game.sprites.iter().flat_map(|s| [s.old, s.dest]).filter(|r| !empty(*r));
                let all = places.reduce(union).unwrap_or_default();
                for y in (0..BAR_TOP as usize).chain(BAR_BOTTOM as usize..HEIGHT) {
                    for x in 0..WIDTH {
                        let inside = (x as i16) >= all.left && (x as i16) < all.right && (y as i16) >= all.top && (y as i16) < all.bottom;
                        let i = y * WIDTH + x;
                        assert!(inside || screen.bare.rgb[i] == screen.window.rgb[i], "level {level} frame {k}: ({x}, {y})");
                    }
                }
            }
        }
        assert!(stamped > 20, "stamps drawn: {stamped}");
    }

    /// How long a game frame and a display frame (`between_into` and the
    /// copy into a texture) take at scale 1, 2 and 4: run with
    /// `cargo test --release -- --ignored --nocapture speed`.
    #[test]
    #[ignore]
    fn speed() {
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        for scale in [1, 2, 4] {
            let assets = Assets::load_scaled(&files, scale, |_| 1).unwrap();
            let (mut updating, mut shown, mut frames) = (std::time::Duration::ZERO, std::time::Duration::ZERO, 0);
            for level in [3, 7, 12, 21] {
                let mut game = Game::sammy(scripts.clone(), 5);
                game.start_level(level, &Input::default());
                let mut screen = Screen::at(scale);
                let mut view = Canvas::new(0, 0);
                let pitch = WIDTH * scale * 3 + 64;
                let mut texture = vec![0u8; pitch * HEIGHT * scale];
                for k in 0..300 {
                    let mut keymap = [0u8; 16];
                    keymap[0] |= if (k / 90) % 2 == 0 { 1 << 2 } else { 1 };
                    game.frame(&Input { ticks: 1000 + 2 * k, keymap, button: k % 25 < 2, mouse: (300, 200), ..Input::default() });
                    let start = std::time::Instant::now();
                    screen.update(&game, &assets);
                    updating += start.elapsed();
                    let start = std::time::Instant::now();
                    // two pictures a game frame: 60 Hz at the original's 30
                    for alpha in [0.5, 1.0] {
                        screen.between_into(alpha, &game, &assets, &mut view);
                        view.copy_rows_into(&mut texture, pitch);
                    }
                    shown += start.elapsed();
                    frames += 1;
                }
            }
            eprintln!("Sammy scale {scale}: update {:?}, a picture shown {:?}", updating / frames, shown / (2 * frames));
        }
    }

    /// Continue and rewind: a game stopped in the middle of a level, kept
    /// as the timeline keeps it (PNG pictures, JSON state, through its
    /// files on disk) and restored, plays on exactly as the one that went
    /// on - the core's state, the sounds and every picture shown - in
    /// levels with items, enemies, trap doors and hoppers. Restored at
    /// scale 2 (a high-res pack switched on since), it plays on as the
    /// game at scale 1 enlarged.
    #[test]
    fn a_restored_game_plays_on_the_same() {
        use crate::render::tests::enlarged_canvas;
        use crate::timeline::Timeline;
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        let assets = Assets::load(&files).unwrap();
        let twice = Assets::load_scaled(&files, 2, |_| 1).unwrap();
        let fonts = Fonts::load();
        // roll right and left, jump now and then, fire at the mouse
        let input = |k: i32| {
            let mut keymap = [0u8; 16];
            if (k / 90) % 2 == 0 {
                keymap[0] |= 1 << 2; // d: right
            } else {
                keymap[0] |= 1; // a: left
            }
            if k % 40 < 4 {
                keymap[6] |= 1 << 1; // space: jump
            }
            Input { ticks: 1000 + 2 * k, keymap, button: k % 25 < 2, mouse: (300, 200 + (k % 7) as i16 * 20), ..Input::default() }
        };
        let mut sheets = 0;
        for level in [3, 7, 12, 21] {
            let mut a = Game::sammy(scripts.clone(), 5);
            a.count_deaths = true;
            a.fix_witch_dodge = true;
            a.start_level(level, &Input::default());
            let mut sa = Screen::new();
            sa.update(&a, &assets);
            let mut t = Timeline::default();
            for k in 0..300 {
                a.frame(&input(k));
                sa.update(&a, &assets);
            }
            t.snapshot(&a, &sa);
            sheets += sa.changed.len();
            let dir = std::env::temp_dir().join(format!("ouro-sammy-restore-{}-{level}", std::process::id()));
            t.save(&dir).unwrap();
            let mut u = Timeline::load(&dir).unwrap();
            std::fs::remove_dir_all(&dir).unwrap();
            let (mut b, mut sb): (Game, Screen) = u.restore(0, &scripts, 1).unwrap();
            b.fix_witch_dodge = true;
            assert!(sb.window.rgb == sa.window.rgb, "level {level}: the window as kept");
            let (mut c, mut sc): (Game, Screen) = u.restore(0, &scripts, 2).unwrap();
            c.fix_witch_dodge = true;
            assert!(sc.window.rgb == enlarged_canvas(&sa.window, 2).rgb, "level {level}: the window at scale 2");
            for k in 300..700 {
                a.frame(&input(k));
                b.frame(&input(k));
                c.frame(&input(k));
                sa.update(&a, &assets);
                sb.update(&b, &assets);
                sc.update(&c, &twice);
                assert!(sc.window.rgb == enlarged_canvas(&sa.window, 2).rgb, "level {level}, frame {k}: the window at scale 2");
                assert_eq!(format!("{:?}{:?}{:?}", a.robot, a.level, a.rng), format!("{:?}{:?}{:?}", b.robot, b.level, b.rng), "level {level}, frame {k}");
                assert_eq!(a.sounds, b.sounds, "level {level}, frame {k}");
                assert!(sa.window.rgb == sb.window.rgb, "level {level}, frame {k}: the window");
                assert!(sa.offscreen.rgb == sb.offscreen.rgb, "level {level}, frame {k}: the offscreen");
                assert_eq!(sa.lines(&a, &fonts), sb.lines(&b, &fonts), "level {level}, frame {k}: the texts");
            }
        }
        eprintln!("sheets the game drew into at the snapshots: {sheets}");
    }

    /// Everything the screen keeps between frames comes back from its
    /// pictures and rest (through PNG and JSON, as saved): the buffers,
    /// the saved backgrounds and drawn-into sheets made different here,
    /// as play reaches them only now and then.
    #[test]
    fn every_part_of_the_screen_is_kept() {
        use crate::timeline::{Kept, png, unpng};
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        let assets = Assets::load(&files).unwrap();
        let mut game = Game::sammy(scripts, 5);
        game.start_level(7, &Input::default());
        let mut s = Screen::new();
        s.update(&game, &assets);
        game.frame(&Input { ticks: 1000, ..Input::default() });
        s.update(&game, &assets);
        let mark = |c: &mut Canvas, k: usize| {
            for (i, p) in c.rgb.iter_mut().enumerate() {
                if (i + k).is_multiple_of(7) {
                    *p = [(k * 30) as u8, i as u8, 99];
                }
            }
        };
        for (k, b) in s.buffers.iter_mut().enumerate() {
            mark(b, k + 1);
        }
        for (k, b) in s.saved.iter_mut().enumerate() {
            mark(b, k + 4);
        }
        let mut sheet = assets.canvas(201).unwrap().clone();
        mark(&mut sheet, 3);
        s.changed.insert(201, sheet);
        let pictures = s.pictures().into_iter().map(|(n, c)| (n, unpng(&png(c)).unwrap())).collect();
        let rest = serde_json::from_slice(&serde_json::to_vec(&s.rest()).unwrap()).unwrap();
        let r = Screen::restored(pictures, rest, &game).unwrap();
        assert!(r.offscreen.rgb == s.offscreen.rgb && r.window.rgb == s.window.rgb);
        for k in 0..3 {
            assert!(r.buffers[k].rgb == s.buffers[k].rgb, "buffer {k}");
        }
        for k in 0..s.saved.len() {
            assert!(r.saved[k].rgb == s.saved[k].rgb, "saved {k}");
        }
        assert_eq!(r.changed.keys().collect::<Vec<_>>(), vec![&201]);
        assert!(r.changed[&201].rgb == s.changed[&201].rgb);
        assert_eq!((r.pattern, r.serial), (s.pattern, s.serial));
        assert!(s.pattern != 0);
    }

    /// High-res (TODO.md "High-res graphics"): without a high-res pack, a
    /// level of Sammy at scale 2 and 4 is exactly its picture at scale 1
    /// enlarged.
    #[test]
    fn levels_at_scale_2_and_4_are_the_original_enlarged() {
        use crate::render::tests::enlarged_canvas;
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        let one = Assets::load(&files).unwrap();
        for scale in [2, 4] {
            let big = Assets::load_scaled(&files, scale, |_| 1).unwrap();
            assert_eq!(big.scale, scale);
            for n in [1, 2, 9, 30, 64, 100] {
                let mut game = Game::sammy(scripts.clone(), 1);
                game.start_level(n, &Input::default());
                let small = crate::sammy::level_picture(&mut game.level.clone(), &one).unwrap();
                let large = crate::sammy::level_picture(&mut game.level.clone(), &big).unwrap();
                assert_eq!((large.width, large.height, large.scale), (WIDTH * scale, HEIGHT * scale, scale));
                assert!(large.rgb == enlarged_canvas(&small, scale).rgb, "level {n} at scale {scale}");
            }
        }
    }

    /// Sammy played at scale 1 and 2 with the same keys (held for a while,
    /// changed now and then, as `census`): every frame's window and
    /// offscreen at 2 are those at 1 enlarged - the level's drawing, the
    /// sprites, the stamps, the status bar with its doubled column -, and
    /// so is the picture between two frames at 0 and 1.
    #[test]
    fn play_at_scale_2_is_play_at_1_enlarged() {
        use crate::render::tests::enlarged_canvas;
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        let (one, two) = (Assets::load(&files).unwrap(), Assets::load_scaled(&files, 2, |_| 1).unwrap());
        for level in [1, 3, 9, 17, 30, 51, 77, 100] {
            let mut game = Game::sammy(scripts.clone(), 1);
            game.count_deaths = true;
            game.ending_widths = one.ending_widths();
            game.start_level(level, &Input::default());
            if level == 100 {
                // the ending: its lines and wipes
                game.ending.dest = Rect::set(230, 248, 259, 295);
                game.sequence = 20;
            }
            let (mut small, mut large) = (Screen::new(), Screen::at(2));
            small.update(&game, &one);
            large.update(&game, &two);
            let mut rng = (level as u32).wrapping_mul(2654435761) | 1;
            let mut held = [0u8; 16];
            for frame in 0..600 {
                rng ^= rng << 13;
                rng ^= rng >> 17;
                rng ^= rng << 5;
                if frame % 20 == 0 {
                    held = [0; 16];
                    for (bit, byte, key) in [(2u32, 0usize, 0x04u8), (0, 0, 0x01), (1, 0, 0x02), (13, 1, 0x20), (27, 6, 0x02), (12, 1, 0x10)] {
                        if rng >> (bit + 3) & 1 == 1 {
                            held[byte] |= key;
                        }
                    }
                }
                game.frame(&Input { ticks: 1000 + 2 * frame, keymap: held, ..Input::default() });
                small.update(&game, &one);
                large.update(&game, &two);
                if frame % 25 == 0 || frame > 590 {
                    assert!(large.window.rgb == enlarged_canvas(&small.window, 2).rgb, "level {level} frame {frame}: window");
                    assert!(large.offscreen.rgb == enlarged_canvas(&small.offscreen, 2).rgb, "level {level} frame {frame}: offscreen");
                    for alpha in [0.0, 1.0] {
                        let (a, b) = (small.between(alpha, &game, &one), large.between(alpha, &game, &two));
                        assert!(b.rgb == enlarged_canvas(&a, 2).rgb, "level {level} frame {frame}: between at {alpha}");
                    }
                }
            }
        }
    }

    /// Stamps at scale 2: the Erase pattern (loaded at the scale) repeats
    /// every 16 pixels, a copy stretches block by block.
    #[test]
    fn stamps_at_scale_2() {
        use crate::render::tests::enlarged_canvas;
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        let (one, two) = (Assets::load(&files).unwrap(), Assets::load_scaled(&files, 2, |_| 1).unwrap());
        let mut game = Game::sammy(scripts, 1);
        game.start_level(1, &Input::default());
        let (mut small, mut large) = (Screen::new(), Screen::at(2));
        small.update(&game, &one);
        large.update(&game, &two);
        assert!(small.pattern != 0);
        let stamps = [
            Stamp::Erase { to: Surface::Window, rect: Rect::set(13, 21, 101, 77) },
            Stamp::Copy { from: Source::Window, to: Surface::Offscreen, src: Rect::set(0, 0, 40, 30), dst: Rect::set(200, 100, 260, 125) },
        ];
        for st in &stamps {
            small.stamp(st, &game, &one);
            large.stamp(st, &game, &two);
        }
        assert!(large.window.rgb == enlarged_canvas(&small.window, 2).rgb, "erase");
        assert!(large.offscreen.rgb == enlarged_canvas(&small.offscreen, 2).rgb, "copy");
    }

    /// High-res pictures keep their detail on the screen: the robot's sheet
    /// and the status bar at scale 2, every block's top left pixel one
    /// colour and its other three another. Drawn at 2 (sprites, the bar
    /// stretched by a column, the boxes cut from it), the first colour is
    /// found only at the top left of a block: no copy takes a block's
    /// pixel from the wrong place in it.
    #[test]
    fn high_res_detail_stays_in_its_block() {
        let (corner, rest) = ([1u8, 2, 3], [4u8, 5, 6]);
        let mut files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        // the frames would paste the robot back over its sheet
        files.retain(|name, _| !name.starts_with("frames/"));
        let mut detailed = Vec::new();
        for id in [ROBOT, BAR_PICTURE] {
            let name = format!("pictures/{id}.png");
            let original = quagmire_data::pack::decode_png(&files[&name]).unwrap();
            let (w, h) = (original.width * 2, original.height * 2);
            let mut rgba = Vec::with_capacity(w * h * 4);
            for y in 0..h {
                for x in 0..w {
                    let colour = if x % 2 == 0 && y % 2 == 0 { corner } else { rest };
                    rgba.extend_from_slice(&[colour[0], colour[1], colour[2], 255]);
                }
            }
            files.insert(name.clone(), quagmire_data::pack::encode_png(&quagmire_data::pack::Image { width: w, height: h, rgba }, true));
            detailed.push(name);
        }
        let assets = Assets::load_scaled(&files, 2, |name| if detailed.iter().any(|d| d == name) { 2 } else { 1 }).unwrap();
        let mut game = Game::sammy(scripts, 1);
        game.count_deaths = true;
        game.start_level(1, &Input::default());
        let mut screen = Screen::at(2);
        screen.update(&game, &assets);
        for frame in 0..30 {
            game.frame(&Input { ticks: 1000 + 2 * frame, ..Input::default() });
            screen.update(&game, &assets);
        }
        let check = |c: &Canvas, what: &str| {
            let (mut corners, mut rests) = (0, 0);
            for y in 0..c.height {
                for x in 0..c.width {
                    let p = c.rgb[y * c.width + x];
                    if p == corner {
                        corners += 1;
                        assert!(x % 2 == 0 && y % 2 == 0, "{what}: the corner's colour at ({x}, {y})");
                    } else if p == rest {
                        rests += 1;
                        assert!(x % 2 == 1 || y % 2 == 1, "{what}: the other colour at ({x}, {y})");
                    }
                }
            }
            // the bar alone is 640 x 52 of the original's
            assert!(corners > 20000 && rests > 3 * 20000, "{what}: drawn ({corners}, {rests})");
        };
        check(&screen.window, "window");
        check(&screen.between(0.0, &game, &assets), "between");
        // the robot is on the screen with its detail
        let robot = game.sprites.iter().find(|s| s.id == 0).unwrap().dest;
        let inside = |c: &Canvas| (robot.top as usize * 2..robot.bottom as usize * 2).any(|y| (robot.left as usize * 2..robot.right as usize * 2).any(|x| c.rgb[y * c.width + x] == corner));
        assert!(inside(&screen.window), "the robot's detail");
    }
}
