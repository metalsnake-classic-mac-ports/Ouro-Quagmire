//! The level records of the level selection (the Ouro ports' rules,
//! decided for Quagmire 2026-11-12): a level is done when the robot leaves
//! it through a teleporter to a higher level; a run's time is from entering
//! the level to that, deaths do not reset it; going back and coming in
//! again starts a new run. Per level the first, the best and the latest
//! done run, each with its deaths. Runs with a cheat (Option keys) are not
//! recorded. Kept in SDL's pref folder (`Ouro Quagmire/records.json`).
//!
//! Also kept: the story sequences seen after a level, which Review
//! Movies then offers (in place of the original's password).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use quagmire_core::game::Run;
use serde::{Deserialize, Serialize};

const FOLDER: &str = "Ouro Quagmire";

/// A done run: frames (30 a second) and deaths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Time {
    pub frames: u32,
    pub deaths: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub first: Time,
    pub best: Time,
    pub latest: Time,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Records {
    pub levels: BTreeMap<i16, Record>,
    /// The movies seen after a level (`movie::after_level`)
    #[serde(default)]
    pub movies: BTreeSet<String>,
}

fn path() -> Option<PathBuf> {
    sdl3::filesystem::get_pref_path("", FOLDER).ok().map(|d| d.join("records.json"))
}

impl Records {
    pub fn load() -> Records {
        path().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    fn save(&self) {
        let Some(p) = path() else { return };
        match serde_json::to_vec_pretty(self) {
            Ok(b) => {
                if let Err(e) = std::fs::write(&p, b) {
                    eprintln!("{}: {e}", p.display());
                }
            }
            Err(e) => eprintln!("records: {e}"),
        }
    }

    /// A run ended: record and save it if the level was done.
    pub fn add(&mut self, run: &Run) {
        if self.record(run) {
            self.save();
        }
    }

    /// A story sequence played after a level: Review Movies offers it.
    pub fn saw(&mut self, movie: &str) {
        if self.movies.insert(movie.to_string()) {
            self.save();
        }
    }

    /// Record a done run (true if it was one).
    fn record(&mut self, run: &Run) -> bool {
        if !run.done() {
            return false;
        }
        let t = Time { frames: run.frames, deaths: run.deaths };
        let r = self.levels.entry(run.level).or_insert(Record { first: t, best: t, latest: t });
        if (t.frames, t.deaths) < (r.best.frames, r.best.deaths) {
            r.best = t;
        }
        r.latest = t;
        true
    }
}

/// m:ss
pub fn clock(frames: u32) -> String {
    let s = frames / 30;
    format!("{}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_best_latest() {
        let mut r = Records::default();
        for (frames, deaths, to) in [(900, 2, 4), (600, 0, 4), (300, 1, 2), (750, 1, 4)] {
            r.record(&Run { level: 3, to, frames, deaths });
        }
        let e = r.levels[&3];
        assert_eq!((e.first.frames, e.best.frames, e.latest.frames), (900, 600, 750));
        // back to level 2 is not done
        assert!(!r.record(&Run { level: 5, to: 4, frames: 10, deaths: 0 }));
        assert_eq!(clock(1830), "1:01");
    }

    /// Records written before the movies were kept still load.
    #[test]
    fn old_records_load() {
        let r: Records = serde_json::from_str(r#"{"levels":{}}"#).unwrap();
        assert!(r.movies.is_empty());
    }

    /// Through level 1's exit (as the scenario teleport_l1: the robot put
    /// under teleporter 2, the special key): the core reports the run.
    #[test]
    fn leaving_a_level_reports_a_done_run() {
        use quagmire_core::game::{Game, Input};
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"])).unwrap();
        let mut g = Game::new(scripts, 1);
        g.count_deaths = true;
        g.start_level(1, &Input::default());
        let mut input = Input { ticks: 1000, ..Input::default() };
        for _ in 0..45 {
            g.frame(&input);
            input.ticks += 2;
        }
        let r = g.robot.rect;
        g.robot.rect = quagmire_core::rect::Rect::new(225 - (r.bottom - r.top), 476, 225, 476 + (r.right - r.left));
        g.robot.platform = 2;
        let mut run = None;
        for f in 0..200 {
            input.keymap = [0; 16];
            if (5..8).contains(&f) {
                input.keymap[1] |= 1 << 4; // q (0x0c)
            }
            g.frame(&input);
            input.ticks += 2;
            run = run.or(g.run);
        }
        let run = run.expect("no run reported");
        assert_eq!((run.level, run.to, run.deaths, run.done()), (1, 2, 0, true));
        assert!(run.frames > 45);
        assert_eq!(g.level.number, 2);
    }
}
