//! The level records of the level selection (the Ouro ports' rules,
//! decided for Quagmire 2026-11-12): a level is done when the robot leaves
//! it through a teleporter to a higher level; a run's time is from entering
//! the level to that, deaths do not reset it; going back and coming in
//! again starts a new run. Per level the first, the best and the latest
//! done run, each with its deaths. Runs with a cheat (Option keys) are not
//! recorded. Kept in SDL's pref folder (`Ouro Quagmire/records.json`).

use std::collections::BTreeMap;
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
}
