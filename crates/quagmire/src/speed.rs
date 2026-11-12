//! The game's speed (Option+S) on a modern machine.
//!
//! The original runs a frame every `ticks_per_frame` 60ths of a second:
//! 2 (30 fps), 4 (15 fps) or 0 - "as fast as the Mac can", which on a
//! modern machine would be thousands of frames a second. The port gives
//! the fast setting two steps, 60 and 120 game frames a second, so
//! Option+S goes 30 → 15 → 60 → 120 → 30 (decided 2026-11-12), shown as
//! 100%, 50%, 200%, 400%: the game's speed, apart from the picture's rate
//! (the display's; sprites drawn between game frames). The core keeps the
//! original's cycle 2 → 4 → 0 → 2; when it leaves 0 after the 60 fps step,
//! the frontend puts it back to 0 and takes the 120 fps step instead. Every
//! change shows the new rate for a moment.

use std::time::{Duration, Instant};

use quagmire_core::game::Game;

const SHOW: Duration = Duration::from_millis(1500);

/// The two steps of "as fast as possible".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Fast {
    #[default]
    Sixty,
    OneTwenty,
}

#[derive(Default)]
pub struct Speed {
    fast: Fast,
    /// The rate shown and since when.
    shown: Option<(u32, Instant)>,
}

impl Speed {
    /// Frames per second for the core's ticks per frame.
    pub fn fps(&self, ticks_per_frame: i16) -> u32 {
        match ticks_per_frame {
            t if t > 0 => 60 / t as u32,
            _ => match self.fast {
                Fast::Sixty => 60,
                Fast::OneTwenty => 120,
            },
        }
    }

    pub fn period(&self, ticks_per_frame: i16) -> Duration {
        Duration::from_nanos(1_000_000_000 / u64::from(self.fps(ticks_per_frame)))
    }

    /// After a frame: if Option+S changed the speed, apply the port's
    /// steps and show the new rate.
    pub fn after_frame(&mut self, game: &mut Game, before: i16, now: Instant) {
        let after = game.ticks_per_frame;
        if after == before {
            return;
        }
        if before <= 0 && after > 0 && self.fast == Fast::Sixty {
            game.ticks_per_frame = 0;
            self.fast = Fast::OneTwenty;
        } else if after <= 0 {
            self.fast = Fast::Sixty;
        }
        self.shown = Some((self.fps(game.ticks_per_frame), now));
    }

    /// The text to show now, if any.
    pub fn overlay(&self, now: Instant) -> Option<String> {
        let (fps, since) = self.shown?;
        // the game's speed against the original's 30 frames a second (the
        // picture runs at the display's rate whatever it is)
        (now.duration_since(since) < SHOW).then(|| format!("SPEED: {}%", fps * 100 / 30))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Option+S four times: 30 → 15 → 60 → 120 → 30.
    #[test]
    fn option_s_cycles_through_both_fast_steps() {
        let mut game = Game::new(Vec::new(), 1);
        let mut speed = Speed::default();
        let now = Instant::now();
        let mut seen = vec![speed.fps(game.ticks_per_frame)];
        for _ in 0..4 {
            let before = game.ticks_per_frame;
            // what the core's Option+S does (seg5:0x6782)
            game.ticks_per_frame = match before {
                2 => 4,
                4 => 0,
                _ => 2,
            };
            speed.after_frame(&mut game, before, now);
            seen.push(speed.fps(game.ticks_per_frame));
            assert_eq!(speed.overlay(now), Some(format!("SPEED: {}%", seen.last().unwrap() * 100 / 30)));
        }
        assert_eq!(seen, [30, 15, 60, 120, 30]);
    }
}
