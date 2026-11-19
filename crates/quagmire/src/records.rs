//! The level records of the level selection (the Ouro ports' rules,
//! decided for Quagmire 2026-11-12): a level is done when the robot leaves
//! it through a teleporter to a higher level; a run's time is from entering
//! the level to that, deaths do not reset it; going back and coming in
//! again starts a new run. Per level the first, the best and the latest
//! done run, each with its deaths. Runs with a cheat (Option keys) are not
//! recorded. Kept in SDL's pref folder (`Ouro Quagmire/records.json`;
//! Sammy the Cyclebot's, by the same rules, in `records-sammy.json`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use quagmire_core::game::Run;
use serde::{Deserialize, Serialize};

const FOLDER: &str = "Ouro Quagmire";

/// A done run: frames (30 a second) and deaths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Time {
    pub frames: u32,
    pub deaths: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    pub first: Time,
    pub best: Time,
    pub latest: Time,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Records {
    pub levels: BTreeMap<i16, Record>,
    /// The file in the pref folder (empty: Quagmire's)
    #[serde(skip)]
    file: String,
}

/// Quagmire's records and Sammy's.
pub const QUAGMIRE: &str = "records.json";
pub const SAMMY: &str = "records-sammy.json";

fn path(file: &str) -> Option<PathBuf> {
    let file = if file.is_empty() { QUAGMIRE } else { file };
    sdl3::filesystem::get_pref_path("", FOLDER).ok().map(|d| d.join(file))
}

impl Records {
    /// Quagmire's records.
    pub fn load() -> Records {
        Records::load_file(QUAGMIRE)
    }

    /// The records in `file` ([`QUAGMIRE`], [`SAMMY`]).
    pub fn load_file(file: &str) -> Records {
        let p = path(file);
        let mut r: Records = match p.as_ref().and_then(|p| std::fs::read(p).ok()) {
            Some(b) => serde_json::from_slice(&b).unwrap_or_else(|e| {
                // not lost with the next save: kept beside it
                let p = p.as_ref().expect("read from it");
                let aside = p.with_extension("json.unreadable");
                let _ = std::fs::rename(p, &aside);
                eprintln!("{}: {e}; kept as {}", p.display(), aside.display());
                Records::default()
            }),
            None => Records::default(),
        };
        r.file = file.to_string();
        r
    }

    fn save(&self) {
        let Some(p) = path(&self.file) else { return };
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

    /// The level selection's lines about level `n` (under its preview):
    /// best, first and latest run, or that it is not done yet.
    pub fn lines(&self, n: i16) -> Vec<(String, ouro_ui::Ink)> {
        use ouro_ui::Ink;
        match self.levels.get(&n) {
            Some(r) => {
                let t = |t: Time| format!("{}  ({} {})", clock(t.frames), t.deaths, if t.deaths == 1 { "death" } else { "deaths" });
                vec![(format!("Best:    {}", t(r.best)), Ink::Accent), (format!("First:   {}", t(r.first)), Ink::Normal), (format!("Latest:  {}", t(r.latest)), Ink::Normal)]
            }
            None => vec![("Not done yet".into(), Ink::Dim)],
        }
    }

    /// Level `n` was done at least once.
    pub fn done(&self, n: i16) -> bool {
        self.levels.contains_key(&n)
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
