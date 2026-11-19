//! The original's fades: the screen's colour table faded to black
//! (seg2:0x280 → seg1:0x38fc) and back to `clut` 128 (seg2:0x2cc →
//! seg1:0x3aaa), `steps` `SetEntries` calls without a delay of their own -
//! on the Macs of the time one a screen refresh, so a step is taken as a
//! 60th of a second. Each step moves every entry by (target - start) /
//! steps, so the picture's brightness goes linearly.
//!
//! - Teleporting (seg2:0x1222): out in 30 steps from the level left, the
//!   new level built while black, in with 40 (the game waits).
//! - New Game (seg2:0x13ba) and Password Continue (seg2:0x1354): out in
//!   40 from the title, in with 40; the port does so for every game
//!   started from the menu (New Game, a level, Continue).
//! - Sammy's help (CODE 2 0x112c, its fades CODE 2 0x3a08 / 0x3a54 the
//!   same way): out in 30, in with 60 when it opens; out in 30, in with
//!   45 when it is left.

use std::time::{Duration, Instant};

use crate::render::Canvas;
use crate::text::Line;

const STEP: Duration = Duration::from_micros(16_667);
/// seg2:0x1222 and seg2:0x13ba's step counts.
pub const TELEPORT_OUT: u32 = 30;
pub const START_OUT: u32 = 40;
pub const IN: u32 = 40;

pub struct Fade {
    /// The picture faded out, and its texts
    from: Canvas,
    from_lines: Vec<Line>,
    out: u32,
    /// The steps of the fade in
    into: u32,
    start: Instant,
}

/// What to show now.
pub enum Show<'a> {
    /// The picture faded out, at this brightness (0..=1)
    Old(&'a Canvas, &'a [Line], f32),
    /// The game's picture at this brightness
    New(f32),
}

impl Fade {
    pub fn new(from: Canvas, from_lines: Vec<Line>, out: u32, now: Instant) -> Fade {
        Fade::steps_out_in(from, from_lines, out, IN, now)
    }

    /// Out in `out` steps, in with `into`.
    pub fn steps_out_in(from: Canvas, from_lines: Vec<Line>, out: u32, into: u32, now: Instant) -> Fade {
        Fade { from, from_lines, out, into, start: now }
    }

    /// Steps taken by `now`.
    fn steps(&self, now: Instant) -> u32 {
        (now.saturating_duration_since(self.start).as_micros() / STEP.as_micros()) as u32
    }

    /// The fade's state now, `None` once it is over.
    pub fn show(&self, now: Instant) -> Option<Show<'_>> {
        let k = self.steps(now);
        if k <= self.out {
            Some(Show::Old(&self.from, &self.from_lines, 1.0 - k as f32 / self.out as f32))
        } else if k - self.out < self.into {
            Some(Show::New((k - self.out) as f32 / self.into as f32))
        } else {
            None
        }
    }

    /// The game may step again (the fade in is over).
    pub fn done(&self, now: Instant) -> bool {
        self.show(now).is_none()
    }
}

/// `c` at brightness `b`.
pub fn dim(c: &Canvas, b: f32) -> Canvas {
    let mut out = c.clone();
    for p in &mut out.rgb {
        *p = p.map(|v| (v as f32 * b) as u8);
    }
    out
}

/// Texts at brightness `b`.
pub fn dim_lines(lines: &[Line], b: f32) -> Vec<Line> {
    lines.iter().map(|l| Line { color: l.color.map(|v| (v as f32 * b) as u8), ..l.clone() }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn out_then_in() {
        let t = Instant::now();
        let f = Fade::new(Canvas::new(1, 1), Vec::new(), TELEPORT_OUT, t);
        assert!(matches!(f.show(t), Some(Show::Old(_, _, b)) if b == 1.0));
        assert!(matches!(f.show(t + STEP * 15), Some(Show::Old(_, _, b)) if (b - 0.5).abs() < 1e-6));
        assert!(matches!(f.show(t + STEP * 50), Some(Show::New(b)) if (b - 0.5).abs() < 1e-6));
        assert!(f.done(t + STEP * 70));
        assert!(!f.done(t + STEP * 69));
    }
}
