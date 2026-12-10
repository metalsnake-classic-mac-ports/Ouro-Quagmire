//! The title screen's credits: a small robot pulls a sign along the rail,
//! from the left and from the right in turn (seg3:0x228 every tick while
//! no game runs, seg3:0x0 making each sign). The signs' texts are drawn
//! into the sign at the picture's resolution, as QuickDraw drew them.
//!
//! seg3:0x0(next, size, line 1, line 2, font, from the right, colour):
//! the sign is PICT 130 / mask 150: the board (0, 0, 155, 52) and the
//! robot (17 x 44: 156..173 facing right, 174..191 facing left) in front
//! of it, 8 px down; 172 x 52 in all. The text at (9, 19) and (9, 36) on
//! the board (26 with the robot on the left). The sign starts at x 520
//! (from the right) or -165, y 180 (183 - 3), and is shown from its 21st
//! tick on, moving 3 px a tick; it is done when its left is past 522, or
//! its right before -10 after 60 ticks.

use std::time::{Duration, Instant};

use quagmire_core::draw::Blit;
use quagmire_core::rect::Rect;
use quagmire_data::pack::Image;

use crate::render::{Assets, Canvas, HEIGHT, WIDTH, quickdraw_color};
use crate::text::{Face, Fonts, Fill, Line};

const SHEET: i16 = 130;
const TICK: Duration = Duration::from_micros(16_667);
const TOP: i16 = 180;
const W: i16 = 172;
const H: i16 = 52;

/// One sign of seg3:0x228's table.
pub struct Sign {
    pub lines: [&'static str; 2],
    pub font: &'static str,
    pub size: f32,
    pub from_right: bool,
    pub color: i32,
}

const fn sign(a: &'static str, b: &'static str, font: &'static str, size: f32, from_right: bool, color: i32) -> Sign {
    Sign { lines: [a, b], font, size, from_right, color }
}

/// The signs in order (the strings as the original has them: centred by
/// spaces).
pub const SIGNS: [Sign; 10] = [
    sign("         P r o d u c e d  B y", "           C e l l u S o f t", "Times", 12.0, false, 33),
    sign("   Created By Tony Small", " America Online - TonyS33", "Times", 12.0, true, 33),
    sign("   Sound Tool ©1993 by", "  Andrew Welch/Ambrosia", "Geneva", 10.0, false, 33),
    sign("  Background Textures by", "            Synesthesia", "Geneva", 10.0, true, 33),
    sign("  Monitor Tool ©1993 by", "  Andrew Welch/Ambrosia", "Geneva", 10.0, false, 33),
    sign("     Title Screen Created by", "    Trevor Powell in Infini-D", "Geneva", 9.0, true, 33),
    sign("          BE HONEST!", "     PAY SHAREWARE!", "Times", 12.0, false, 33),
    sign("    ONLY $10 Registration!", "Type Command/P to Register!", "Geneva", 9.0, true, 33),
    sign("Quagmire© 1993 Tony Small", "All Rights Reserved WorldWide", "Geneva", 9.0, false, 33),
    sign("S T A N F O R D", " B E A T  C A L", "Courier", 15.0, true, 205),
];

/// The shareware signs (7 and 8): the port plays as registered and has no
/// Command-P, so they are left out (`Credits::shareware`, off in the game;
/// the test against the original turns it on).
const SHAREWARE: [usize; 2] = [6, 7];

/// The sign's place after a tick: shown, its left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Place {
    sign: usize,
    shown: bool,
    left: i16,
}

pub struct Credits {
    /// The sign to make next (`-0x57c`), the tick counter (`-0x57a`)
    next: usize,
    timer: i32,
    sign: usize,
    left: i16,
    right: i16,
    before: Place,
    now: Place,
    /// When the next tick is due
    due: Option<Instant>,
    pictures: Vec<Option<Image>>,
    /// Show the shareware signs (the original)
    pub shareware: bool,
}

impl Default for Credits {
    fn default() -> Credits {
        Credits::new()
    }
}

impl Credits {
    /// As the title screen starts (seg2:0x3c8 clears both counters).
    pub fn new() -> Credits {
        let p = Place { sign: 0, shown: false, left: 0 };
        Credits { next: 0, timer: 0, sign: 0, left: 0, right: 0, before: p, now: p, due: None, pictures: (0..SIGNS.len()).map(|_| None).collect(), shareware: false }
    }

    /// One call of seg3:0x228.
    fn tick(&mut self) {
        if self.timer == 0 {
            // seg3:0x0
            self.sign = self.next;
            let s = &SIGNS[self.sign];
            (self.left, self.right) = if s.from_right { (520, 675) } else { (-165, -10) };
            self.timer = 1;
            self.next = (self.next + 1) % SIGNS.len();
            while !self.shareware && SHAREWARE.contains(&self.next) {
                self.next = (self.next + 1) % SIGNS.len();
            }
        }
        self.timer += 1;
        let from_right = SIGNS[self.sign].from_right;
        if self.timer > 20 {
            let d = if from_right { -3 } else { 3 };
            self.left += d;
            self.right += d;
        }
        if self.left > 522 || (self.right < -10 && self.timer > 60) {
            self.timer = 0;
        }
        if self.timer > 20 {
            self.right = self.left + W;
        }
        self.before = self.now;
        self.now = Place { sign: self.sign, shown: self.timer > 20, left: self.left };
    }

    /// Run the ticks due by `now` (the clock starts at the first call; a
    /// gap of more than a quarter second, the title not shown, is skipped).
    pub fn update(&mut self, now: Instant) {
        let due = match self.due {
            Some(d) if now.saturating_duration_since(d) < Duration::from_millis(250) => d,
            _ => now,
        };
        let mut due = due;
        while due <= now {
            self.tick();
            due += TICK;
        }
        self.due = Some(due);
    }

    /// Draw the sign where it is at `now` (between its last two ticks,
    /// for smooth movement at any frame rate).
    pub fn draw(&mut self, c: &mut Canvas, now: Instant, assets: &Assets, fonts: &Fonts) {
        let Place { sign, shown, left } = self.now;
        if !shown {
            return;
        }
        let left = match (self.due, self.before) {
            (Some(due), b) if b.shown && b.sign == sign => {
                let t = 1.0 - (due.saturating_duration_since(now).as_secs_f32() / TICK.as_secs_f32()).clamp(0.0, 1.0);
                (b.left as f32 + (left - b.left) as f32 * t).round() as i16
            }
            _ => left,
        };
        if self.pictures[sign].is_none() {
            self.pictures[sign] = picture(&SIGNS[sign], assets, fonts);
        }
        if let Some(img) = &self.pictures[sign] {
            c.blit(img, &Blit { sheet: 0, src: Rect::set(0, 0, W, H), dst: Rect::set(left, TOP, left + W, TOP + H) });
        }
    }
}

/// A sign made as seg3:0x0 does: board, robot, text (inside the mask).
fn picture(s: &Sign, assets: &Assets, fonts: &Fonts) -> Option<Image> {
    let sheet = assets.sheets.get(&SHEET)?;
    // all at the assets' scale: k x k pixels for each of the original's
    let k = assets.scale;
    let mut img = Image { width: W as usize * k, height: H as usize * k, rgba: vec![0; (W * H) as usize * k * k * 4] };
    let mut copy = |src: Rect, to: (i16, i16)| {
        for y in 0..(src.bottom - src.top) as usize * k {
            for x in 0..(src.right - src.left) as usize * k {
                let (sx, sy) = (src.left as usize * k + x, src.top as usize * k + y);
                let (dx, dy) = (to.0 as usize * k + x, to.1 as usize * k + y);
                if sx < sheet.width && sy < sheet.height && dx < img.width && dy < img.height {
                    let o = (sy * sheet.width + sx) * 4;
                    let d = (dy * img.width + dx) * 4;
                    img.rgba[d..d + 4].copy_from_slice(&sheet.rgba[o..o + 4]);
                }
            }
        }
    };
    let board = Rect::set(0, 0, 155, 52);
    let text_x = if s.from_right {
        copy(board, (17, 0));
        copy(Rect::set(174, 0, 191, 44), (0, 8));
        26
    } else {
        copy(board, (0, 0));
        copy(Rect::set(156, 0, 173, 44), (155, 8));
        9
    };
    // the text at the picture's resolution (the scale's), smoothed
    let color = quickdraw_color(s.color);
    let lines: Vec<Line> = s
        .lines
        .iter()
        .zip([19.0, 36.0])
        .map(|(t, y)| Line { x: text_x as f32, baseline: y, size: s.size, face: Face::named(s.font), color, text: t.to_string(), fill: Fill::Colour })
        .collect();
    let text = fonts.draw(&lines, k);
    for y in 0..img.height {
        for x in 0..img.width {
            let t = &text[(y * WIDTH * k + x) * 4..][..4];
            let d = (y * img.width + x) * 4;
            if t[3] != 0 && img.rgba[d + 3] != 0 {
                let a = t[3] as u32;
                for (o, &c) in img.rgba[d..d + 3].iter_mut().zip(&t[..3]) {
                    *o = ((c as u32 * a + *o as u32 * (255 - a)) / 255) as u8;
                }
            }
        }
    }
    debug_assert!(img.height <= HEIGHT * k);
    Some(img)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first sign: made at tick 1, shown from tick 20 at -162, done
    /// when past 522; then the second from the right; the shareware signs
    /// left out, the last one followed by the first.
    #[test]
    fn signs_move_as_the_original() {
        let mut c = Credits::new();
        let mut seen = Vec::new();
        let mut first_shown = None;
        let mut ticks = 0;
        while seen.len() < 9 {
            c.tick();
            ticks += 1;
            if c.now.shown && first_shown.is_none() {
                first_shown = Some((ticks, c.now.left));
            }
            if seen.last() != Some(&c.now.sign) {
                seen.push(c.now.sign);
            }
        }
        assert_eq!(first_shown, Some((20, -162)));
        assert_eq!(seen, [0, 1, 2, 3, 4, 5, 8, 9, 0]);
        // a sign from the left lasts until its left passes 522
        let mut c = Credits::new();
        let mut n = 0;
        loop {
            c.tick();
            n += 1;
            if c.timer == 0 {
                break;
            }
        }
        assert_eq!((n, c.left), (249, 525));
    }

    /// The port's lines in the format of re/tools/emu_credits.py.
    fn trace(ticks: usize) -> String {
        let mut c = Credits::new();
        c.shareware = true;
        let mut out = String::new();
        for k in 1..=ticks {
            if c.timer == 0 {
                let s = &SIGNS[c.next];
                let next = (c.next + 1) % SIGNS.len();
                out += &format!("sign {next} {} {} {} {} {:?} {:?}\n", s.size as i32, s.from_right as i32, s.color, s.font, s.lines[0], s.lines[1]);
                let x = if s.from_right { 26 } else { 9 };
                out += &format!("text {x},19 {:?}\ntext {x},36 {:?}\n", s.lines[0], s.lines[1]);
            }
            c.tick();
            out += &format!("tick {k} {} {} {},{},{},{}{}\n", c.timer, c.next, c.left, TOP, c.right, TOP + H, if c.now.shown { " shown" } else { "" });
        }
        out
    }

    /// Against the original run in Unicorn (re/work/diff/credits.txt from
    /// `emu_credits.py 2600`: every sign once, from both sides); skipped
    /// without it.
    #[test]
    fn credits_as_the_original() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../re/work/diff/credits.txt");
        let Ok(want) = std::fs::read_to_string(path) else {
            eprintln!("{path} missing: skipped");
            return;
        };
        // Python's repr quotes with ' and Rust's Debug with "
        let want = want.replace('\'', "\"");
        let got = trace(want.lines().filter(|l| l.starts_with("tick")).count());
        for (k, (a, b)) in want.lines().zip(got.lines()).enumerate() {
            assert_eq!(b, a, "line {}", k + 1);
        }
        assert_eq!(got.lines().count(), want.lines().count());
    }

    #[test]
    fn every_sign_is_made() {
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let assets = Assets::load(&files).unwrap();
        let fonts = Fonts::load();
        for s in &SIGNS {
            let img = picture(s, &assets, &fonts).unwrap();
            assert!(img.rgba.chunks(4).filter(|p| p[3] != 0).count() > 155 * 40);
        }
    }

    /// High-res: a sign at scale 2 is the one at 1 enlarged, but for its
    /// text, drawn at the scale's resolution (a sign without text: the
    /// same picture).
    #[test]
    fn a_sign_at_scale_2() {
        use crate::render::enlarged;
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let (one, two) = (Assets::load(&files).unwrap(), Assets::load_scaled(&files, 2, |_| 1).unwrap());
        let fonts = Fonts::load();
        for from_right in [false, true] {
            let blank = Sign { lines: ["", ""], font: "Geneva", size: 10.0, from_right, color: 33 };
            let (a, b) = (picture(&blank, &one, &fonts).unwrap(), picture(&blank, &two, &fonts).unwrap());
            assert_eq!((b.width, b.height), (W as usize * 2, H as usize * 2));
            assert!(b.rgba == enlarged(&a, 2).rgba, "from the right: {from_right}");
        }
        // with its text: the text's edges finer than the enlarged ones
        let (a, b) = (picture(&SIGNS[0], &one, &fonts).unwrap(), picture(&SIGNS[0], &two, &fonts).unwrap());
        let differ = b.rgba.as_chunks::<4>().0.iter().zip(enlarged(&a, 2).rgba.as_chunks::<4>().0).filter(|(p, q)| p != q).count();
        assert!(differ > 100, "{differ}");
        // drawn into the screen at its place
        let mut c = Canvas::scaled(WIDTH, HEIGHT, 2);
        c.blit(&b, &Blit { sheet: 0, src: Rect::set(0, 0, W, H), dst: Rect::set(10, TOP, 10 + W, TOP + H) });
        assert_eq!(c.pixel(20 * 2 + 1, (TOP as i32 + 10) * 2 + 1).unwrap(), b.rgba[((10 * 2 + 1) * b.width + 10 * 2 + 1) * 4..][..3]);
    }
}
