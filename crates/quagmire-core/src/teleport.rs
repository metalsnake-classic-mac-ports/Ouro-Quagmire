//! The special key (seg2:0x42ba), teleporting (states 50 and 55,
//! seg2:0x4dc2, 0x61d4) and the story sequences between levels
//! (seg2:0x49c8).

use crate::game::Game;
use crate::input::sect;
use crate::rect::Rect;

const STAND: [i16; 4] = [78, 49, 90, 93];

/// Teleporters that do not take the robot back: (destination, level) -
/// the first level after a story sequence cannot go back (seg2:0x439e).
const ONE_WAY: [(i16, i16); 12] =
    [(0, 1), (10, 12), (11, 12), (20, 21), (30, 31), (40, 41), (15, 16), (25, 26), (35, 36), (45, 46), (5, 6), (48, 50)];

impl Game {
    /// seg2:0x42ba: standing, the special key picks up an item at the
    /// robot's feet (state 45) or else, with energy left, goes into a dome
    /// above (state 50); with neither the robot shrugs (state 46).
    pub(crate) fn special(&mut self) {
        if self.is_sammy() {
            self.sammy_special();
            return;
        }
        let mut found = false;
        let r = self.robot.rect;
        self.scratch = Rect::set(r.left, r.bottom - 10, r.right, r.bottom);
        if self.robot.state == 0 {
            for i in 1..=6 {
                let it = self.level.items[i];
                if it.active && !found && sect(it.rect, self.scratch) {
                    self.robot.state = 45;
                    self.robot.sub = 1;
                    found = true;
                    self.robot.v = i as i16;
                }
            }
        }
        let mut s = Rect::set(r.left + 5, r.bottom - 10, r.right - 5, r.bottom);
        s.top -= 50;
        self.scratch = s;
        if self.robot.energy > 0 && self.robot.state == 0 {
            for i in 1..=3 {
                let t = self.level.teleporters[i];
                if !t.active || found || ONE_WAY.contains(&(t.dest, self.level.number)) {
                    continue;
                }
                if sect(t.rect, self.scratch) {
                    self.robot.state = 50;
                    self.robot.sub = 1;
                    found = true;
                    self.robot.v = i as i16;
                }
            }
        }
        if !found && self.robot.state == 0 {
            self.robot.state = 46;
            self.robot.sub = 1;
        }
    }

    /// State 50: into the dome (seg2:0x4dc2), 14 frames, then 55.
    pub(crate) fn teleporting(&mut self) {
        const STEPS: [([i16; 4], [i16; 4]); 14] = [
            ([139, 49, 150, 93], [0, 0, -1, 0]),
            ([345, 0, 356, 44], [0; 4]),
            ([356, 0, 367, 45], [0, -1, 0, 0]),
            ([367, 0, 378, 48], [0, -3, 0, 0]),
            ([386, 0, 397, 51], [0, -3, 0, 0]),
            ([386, 52, 397, 106], [0, -3, 0, 0]),
            ([386, 52, 397, 106], [0; 4]),
            ([386, 52, 397, 106], [0; 4]),
            ([386, 0, 397, 51], [0, 3, 0, 0]),
            ([367, 0, 378, 48], [0, 3, 0, 0]),
            ([356, 0, 367, 45], [0, 3, 0, 0]),
            ([345, 0, 356, 44], [0, 1, 0, 0]),
            ([139, 49, 150, 93], [0; 4]),
            (STAND, [0, 0, 1, 0]),
        ];
        match self.robot.sub {
            s @ 1..=13 => {
                let (src, d) = STEPS[s as usize - 1];
                self.anim(s + 1, src, d);
            }
            14 => {
                let (src, d) = STEPS[13];
                self.anim(1, src, d);
                // Sammy's state 60 (a lock's button pressed) ends standing
                self.robot.state = if self.robot.state == 50 { 55 } else { 0 };
            }
            _ => {
                self.anim(1, STAND, [0; 4]);
                self.robot.state = 0;
            }
        }
    }

    /// State 55: dissolving (seg2:0x61d4): the picture shrinks from the
    /// top for 43 frames, then the robot is a point; at sub-state 50 the
    /// story sequence, if any, and the next level (seg2:0x1222).
    pub(crate) fn dissolving(&mut self) {
        if self.is_sammy() {
            return self.sammy_dissolving();
        }
        let v = self.robot.v as usize;
        self.level.teleporters[v].used = true;
        let s = self.robot.sub;
        if s < 44 {
            self.anim(s + 1, [78, s + 49, 90, 93], [0, 1, 0, 0]);
        } else {
            if s != 50 && s != 51 {
                self.robot.sub += 1;
            }
            let r = &mut self.robot;
            r.source = Rect::default();
            r.rect = Rect::set(r.rect.left, r.rect.top, r.rect.left, r.rect.top);
        }
        if self.robot.sub == 50 {
            let to = self.level.teleporters[v].dest;
            self.run = Some(crate::game::Run { level: self.level.number, to, frames: self.level_frames, deaths: self.level_deaths });
            self.movie_check();
            if self.playing {
                let mouse = self.frame_mouse;
                self.teleport(v, mouse);
            }
        }
    }

    /// seg2:0x49c8: through the exit (teleporter 2) of levels 10, 11, 20,
    /// 30, 40 and 50 a story sequence plays (CODE 4) - not after a cheat;
    /// after level 50 the game ends (also after a cheat).
    fn movie_check(&mut self) {
        let level = self.level.number;
        if !self.cheated {
            if self.robot.v == 2 && matches!(level, 10 | 11 | 20 | 30 | 40 | 50) {
                self.movie = Some(level);
                if level == 50 {
                    self.playing = false;
                    self.finished = true;
                }
            }
        } else if level == 50 {
            // the end without its movie
            self.playing = false;
            self.finished = true;
        }
    }
}
