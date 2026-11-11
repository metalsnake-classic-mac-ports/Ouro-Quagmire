//! Ladders (states 20-26) and ducking (40/41): the ladder checks
//! (seg2:0x3b4c, 0x3d58), getting off a ladder (seg2:0x4bba) and the
//! states' steps (seg2:0x5b28 ... 0x6148, 0x539a ... 0x5636).
//!
//! While the robot is on a ladder, its platform field (`-0xd28`) holds the
//! ladder's number; the checks leave the ladder found in `-0xd20`.

use crate::game::Game;
use crate::input::sect;
use crate::rect::Rect;

const STAND: [i16; 4] = [78, 49, 90, 93];
/// Hanging on a ladder.
const HANG: [i16; 4] = [207, 4, 218, 48];
/// The climbing frames (seg2:0x5b8c ...).
const CLIMB: [[i16; 4]; 3] = [[219, 4, 230, 47], [231, 4, 242, 46], [243, 4, 254, 44]];
/// Turning to and from the ladder: the turn frames of states 3/4.
const TURN: [[i16; 4]; 3] = [[0, 4, 11, 48], [12, 4, 22, 48], [23, 4, 34, 48]];
/// Ducking (seg2:0x539a).
const DUCK: [[i16; 4]; 6] =
    [[99, 94, 111, 136], [111, 94, 123, 133], [123, 94, 135, 129], [135, 94, 147, 124], [147, 94, 159, 120], [159, 94, 171, 117]];

/// seg1:0x54ec: add to left, top, right and bottom.
pub(crate) fn grow(r: &mut Rect, dl: i16, dt: i16, dr: i16, db: i16) {
    r.left += dl;
    r.top += dt;
    r.right += dr;
    r.bottom += db;
}

impl Game {
    fn platform_y(&self, p: i16) -> i16 {
        self.level.platforms[p as usize].y
    }

    /// seg2:0x3b4c(keep): is there a ladder to climb up? Standing or
    /// aiming at a ladder's side the robot's x snaps to it (kept only with
    /// `keep`; without a ladder found too). Leaves the ladder in `-0xd20`.
    pub(crate) fn ladder_up(&mut self, keep: bool) -> bool {
        let mut found = false;
        for i in 1..=10 {
            let l = self.level.ladders[i];
            if !l.active || found {
                continue;
            }
            let (left, right) = (self.robot.rect.left, self.robot.rect.right);
            let (top, bottom) = (self.platform_y(l.from), self.platform_y(l.to));
            let ladder = Rect::set(l.x, top, l.x + 18, bottom);
            self.scratch = ladder;
            let mut r = self.robot.rect;
            if self.robot.state == 0 {
                // the robot's arm sticks out by the aim
                let reach = match self.robot.aim {
                    4..=7 | 12..=14 => 3,
                    8..=11 => 5,
                    _ => 0,
                };
                if self.robot.facing_right {
                    grow(&mut r, 0, 0, reach, 0);
                } else {
                    grow(&mut r, -reach, 0, 0, 0);
                }
            }
            if sect(ladder, r) && matches!(self.robot.state, 0 | 13) {
                let w = right - left;
                self.robot.rect.left = l.x + 3;
                self.robot.rect.right = self.robot.rect.left + w;
            }
            let line = Rect::set(l.x + 9, top, l.x + 10, bottom);
            self.scratch = line;
            let rr = self.robot.rect;
            let mut feet = Rect::set(rr.left + 2, rr.top, rr.right - 2, rr.bottom);
            if self.robot.state != 0 {
                grow(&mut feet, -2, 0, 2, 0);
            }
            if sect(feet, line) && self.robot.rect.bottom > top {
                self.robot.v = i as i16;
                found = true;
            }
            if !keep {
                self.robot.rect.left = left;
                self.robot.rect.right = right;
            }
        }
        found
    }

    /// seg2:0x3d58: is there a ladder to climb down? Standing above a
    /// ladder's top the robot's x snaps to it. Leaves the ladder in `-0xd20`.
    pub(crate) fn ladder_down(&mut self) -> bool {
        let mut found = false;
        for i in 1..=10 {
            let l = self.level.ladders[i];
            if !l.active || found {
                continue;
            }
            let (top, bottom) = (self.platform_y(l.from), self.platform_y(l.to));
            let head = Rect::set(l.x, top - 10, l.x + 18, top);
            self.scratch = head;
            if sect(head, self.robot.rect) && self.robot.state == 0 {
                let w = self.robot.rect.right - self.robot.rect.left;
                self.robot.rect.left = l.x + 3;
                self.robot.rect.right = self.robot.rect.left + w;
            }
            let line = Rect::set(l.x + 9, top - 2, l.x + 10, bottom);
            self.scratch = line;
            let rr = self.robot.rect;
            let mut feet = Rect::set(rr.left + 3, rr.top, rr.right - 3, rr.bottom);
            if self.robot.state != 0 {
                grow(&mut feet, -2, 0, 2, 0);
            }
            if sect(feet, line) && self.robot.rect.bottom < bottom {
                self.robot.v = i as i16;
                found = true;
            }
        }
        found
    }

    /// seg2:0x4bba: off the ladder at its top or foot: the robot is put on
    /// the platform there and steps off (state 26).
    fn leave_ladder(&mut self) {
        let l = self.level.ladders[self.robot.platform as usize];
        let (top, bottom) = (self.platform_y(l.from), self.platform_y(l.to));
        let r = &mut self.robot;
        r.v = r.rect.bottom - r.rect.top;
        if r.rect.bottom < top {
            r.rect.bottom = top;
            r.rect.top = r.rect.bottom - r.v;
        } else if r.rect.bottom > bottom {
            r.rect.bottom = bottom;
            r.rect.top = r.rect.bottom - r.v;
        }
        if r.state == 22 {
            r.platform = l.from;
        }
        if r.state == 23 {
            r.platform = l.to;
        }
        self.anim(1, HANG, [0; 4]);
        let r = &mut self.robot;
        r.state = 26;
        r.b5 = true;
        // the mode flags written directly: "on a platform" (mode 1's flag)
        r.mode_flags[0] = false;
        r.mode_flags[1] = true;
    }

    /// States 20 (to the ladder, going up) and 25 (going down): seg2:0x5f26.
    pub(crate) fn to_ladder(&mut self) {
        match self.robot.sub {
            1 => {
                let r = &mut self.robot;
                r.platform = r.v;
                r.v = r.rect.right - r.rect.left;
                r.rect.left = self.level.ladders[r.platform as usize].x + 3;
                r.rect.right = r.rect.left + r.v;
                self.anim(2, TURN[0], [0, 0, -1, 0]);
            }
            2 => self.anim(3, TURN[1], [0, 0, -1, 0]),
            3 => self.anim(4, TURN[2], [0, 0, 1, 0]),
            4 => {
                self.anim(1, HANG, [0; 4]);
                let r = &mut self.robot;
                r.state = if !r.b5 {
                    24
                } else if r.state == 20 {
                    22
                } else {
                    23
                };
            }
            _ => {
                self.anim(1, STAND, [0; 4]);
                self.robot.state = 0;
            }
        }
    }

    /// State 21: hanging on the ladder (seg2:0x5b28).
    pub(crate) fn hang(&mut self) {
        self.anim(1, HANG, [0; 4]);
        if self.robot.dying {
            self.robot.state = 24;
        }
    }

    /// State 26: stepped off the ladder (seg2:0x5b5a).
    pub(crate) fn stepped_off(&mut self) {
        self.anim(1, HANG, [0; 4]);
        self.robot.state = 24;
    }

    /// States 22 (climb up) and 23 (climb down): seg2:0x5b84, an 18-frame
    /// cycle.
    pub(crate) fn climb(&mut self) {
        let up = self.robot.state == 22;
        let s = self.robot.sub;
        match s {
            1 => self.anim(2, CLIMB[0], [0, 1, 0, 0]),
            2 => self.anim(3, CLIMB[1], [0, 1, 0, 0]),
            3 => self.anim(4, CLIMB[2], [0, 2, 0, 0]),
            4 => self.anim(5, CLIMB[1], [0, -2, 0, 0]),
            5 => self.anim(6, CLIMB[0], [0, -1, 0, 0]),
            6 => {
                self.anim(7, HANG, [0, -1, 0, 0]);
                let d = if up { -4 } else { 4 };
                grow(&mut self.robot.rect, 0, d, 0, d);
            }
            7..=12 => {
                self.anim(s + 1, HANG, [0; 4]);
                let d = if up { -2 } else { 2 };
                grow(&mut self.robot.rect, 0, d, 0, d);
            }
            13 => {
                // both checks always run (Pascal evaluates both sides)
                let a = up & self.ladder_up(true);
                let down = self.robot.state == 23;
                let b = down & self.ladder_down() & !self.robot.dying;
                if a || b {
                    self.anim(14, CLIMB[0], [0, 1, 0, 0]);
                } else {
                    self.leave_ladder();
                }
                if self.robot.dying {
                    self.anim(1, HANG, [0; 4]);
                    self.robot.state = 26;
                }
            }
            14 => self.anim(15, CLIMB[1], [0, 1, 0, 0]),
            15 => self.anim(16, CLIMB[2], [0, 2, 0, 0]),
            16 => self.anim(17, CLIMB[1], [0, -2, 0, 0]),
            17 => self.anim(18, CLIMB[0], [0, -1, 0, 0]),
            18 => {
                self.anim(1, HANG, [0, -1, 0, 0]);
                if !self.robot.b5 {
                    self.robot.state = 21;
                }
            }
            _ => {
                self.anim(1, STAND, [0; 4]);
                self.robot.state = 0;
            }
        }
        // seg2:0x5ebe: past the ladder's top or foot
        if matches!(self.robot.state, 22 | 23) {
            let l = self.level.ladders[self.robot.platform as usize];
            let bottom = self.robot.rect.bottom;
            if bottom < self.platform_y(l.from) || bottom > self.platform_y(l.to) {
                self.leave_ladder();
            }
        }
    }

    /// State 24: turning away from the ladder (seg2:0x605c).
    pub(crate) fn off_ladder(&mut self) {
        match self.robot.sub {
            1 => self.anim(2, TURN[2], [0; 4]),
            2 => self.anim(3, TURN[1], [0, 0, -1, 0]),
            3 => self.anim(4, TURN[0], [0, 0, 1, 0]),
            4 => {
                self.anim(1, STAND, [0, 0, 1, 0]);
                self.robot.state = if self.robot.dying { 10 } else { 0 };
            }
            _ => {
                self.anim(1, STAND, [0; 4]);
                self.robot.state = 0;
            }
        }
    }

    /// State 40: ducking (seg2:0x539a); held at the last frame.
    pub(crate) fn duck(&mut self) {
        const DOWN: [i16; 6] = [2, 3, 4, 5, 4, 3];
        match self.robot.sub {
            s @ 1..=6 => self.anim(s + 1, DUCK[s as usize - 1], [0, DOWN[s as usize - 1], 0, 0]),
            7 => {
                self.anim(7, DUCK[5], [0; 4]);
                if self.robot.energy <= 0 {
                    self.robot.state = 41;
                }
            }
            _ => {
                self.anim(1, STAND, [0; 4]);
                self.robot.state = 0;
            }
        }
    }

    /// State 41: getting up again (seg2:0x5500), from the sub-state 40 left.
    pub(crate) fn get_up(&mut self) {
        match self.robot.sub {
            2 => {
                self.anim(1, STAND, [0, -2, 0, 0]);
                self.robot.state = 0;
            }
            s @ 3..=7 => {
                const UP: [i16; 5] = [-3, -4, -5, -4, -3];
                self.anim(s - 1, DUCK[s as usize - 3], [0, UP[s as usize - 3], 0, 0]);
            }
            _ => {
                self.anim(1, STAND, [0; 4]);
                self.robot.state = 0;
            }
        }
    }
}
