//! Input while playing (seg5:0x645a) and the key actions on the robot
//! (seg2:0x3ec0 ... 0x42ba).

use crate::game::{Game, Input};
use crate::rect::Rect;

/// seg5:0x619e: key code → character (a fixed US layout); codes without
/// an entry leave the character as it was (see [`Game::input`]).
const KEY_TO_CHAR: [(u8, u8); 51] = [
    (0x00, b'a'), (0x01, b's'), (0x02, b'd'), (0x03, b'f'), (0x04, b'h'), (0x05, b'g'), (0x06, b'z'), (0x07, b'x'),
    (0x08, b'c'), (0x09, b'v'), (0x0a, b'v'), (0x0b, b'b'), (0x0c, b'q'), (0x0d, b'w'), (0x0e, b'e'), (0x0f, b'r'),
    (0x10, b'y'), (0x11, b't'), (0x18, b'='), (0x1b, b'-'), (0x1e, b']'), (0x1f, b'o'), (0x20, b'u'), (0x21, b'['),
    (0x22, b'i'), (0x23, b'p'), (0x25, b'l'), (0x26, b'j'), (0x27, b'\''), (0x28, b'k'), (0x29, b';'), (0x2a, b'\\'),
    (0x2b, b','), (0x2c, b'/'), (0x2d, b'n'), (0x2e, b'm'), (0x2f, b'.'), (0x31, b' '), (0x41, b'.'), (0x42, b'*'),
    (0x46, b'+'), (0x52, b'0'), (0x53, b'1'), (0x54, b'2'), (0x55, b'3'), (0x56, b'4'), (0x57, b'5'), (0x58, b'6'),
    (0x59, b'7'), (0x5b, b'8'), (0x5c, b'9'),
];

pub fn key_to_char(code: usize) -> Option<i16> {
    KEY_TO_CHAR.iter().find(|(k, _)| *k as usize == code).map(|(_, c)| *c as i16)
}

/// seg2:0: character → key code (the first code with that character).
pub fn char_to_key(c: i16) -> Option<usize> {
    KEY_TO_CHAR.iter().find(|(k, ch)| *ch as i16 == c && *k != 0x0a && *k != 0x41).map(|(k, _)| *k as usize)
}

/// "No key" in `-0x108`.
pub(crate) const NO_KEY: i16 = 0x2b;

const OPTION: usize = 0x3a;
const COMMAND: usize = 0x37;

pub(crate) fn down(map: &[u8; 16], code: usize) -> bool {
    map[code >> 3] & (1 << (code & 7)) != 0
}

/// A menu command chosen with a Command key while playing (seg5:0x67d6):
/// the frontend carries it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MenuCommand {
    Abort,
    Pause,
    Quit,
    Sound,
}

impl Game {
    pub(crate) fn key_down(&self, c: i16) -> bool {
        char_to_key(c).is_some_and(|k| down(&self.keymap, k))
    }

    fn key_down_before(&self, c: i16) -> bool {
        char_to_key(c).is_some_and(|k| down(&self.keymap_before, k))
    }

    /// The actions for a key's character, in the original's order.
    fn actions(&mut self, ch: i16) {
        let [left, right, down_, up, jump, special] = self.keys;
        if ch == left {
            self.action_left();
        }
        if ch == right {
            self.action_right();
        }
        if ch == up {
            self.action_up();
        }
        if ch == down_ {
            self.action_down();
        }
        if ch == jump {
            self.action_jump();
        }
        if ch == special {
            self.special();
        }
    }

    /// seg5:0x6552 (Option held): the cheats. Each sets "cheated".
    /// Option+M (0x2E; at most every 25 ticks): the movers stop, or start
    /// again at rand(2) px a frame. Option+T (0x11): energy, lives and
    /// projectiles refilled - only while not "cheated" yet, so once.
    /// Option+arrows: the robot 2 px that way, every frame.
    fn option_keys(&mut self, map: &[u8; 16], ticks: i32) {
        if down(map, 0x2e) {
            self.cheat_now = ticks;
            if self.cheat_now.wrapping_sub(self.cheat_last) > 25 {
                self.cheated = true;
                self.sound(414, 2);
                if self.level.movers[1].speed != 0 {
                    for m in &mut self.level.movers[1..=5] {
                        m.speed = 0;
                    }
                } else {
                    for k in 1..=5 {
                        self.level.movers[k].speed = self.rng.rand(2);
                    }
                }
            }
            self.cheat_last = ticks;
        }
        if down(map, 0x11) && !self.cheated {
            self.sound(414, 2);
            self.cheated = true;
            let r = &mut self.robot;
            r.energy = crate::game::ENERGY_FULL;
            r.lives = 3;
            r.projectiles = 10;
        }
        // left, right, down, up
        for (code, dx, dy) in [(0x7b, -2, 0), (0x7c, 2, 0), (0x7d, 0, 2), (0x7e, 0, -2)] {
            if down(map, code) {
                self.cheated = true;
                let r = &mut self.robot.rect;
                r.left += dx;
                r.right += dx;
                r.top += dy;
                r.bottom += dy;
            }
        }
    }

    /// seg5:0x66ba: Option+G (gravity 0.2 → 0.1 → 0.6 → 0.2) and Option+S
    /// (ticks per frame 2 → 4 → 0 → 2), each at most every 40 ticks.
    fn option_gravity_speed(&mut self, map: &[u8; 16], ticks: i32) {
        if down(map, 0x05) && down(map, OPTION) {
            self.cheated = true;
            self.cheat_now = ticks;
            if self.cheat_now.wrapping_sub(self.cheat_last) > 40 {
                self.sound(414, 2);
                // seg5:0x641e: round(gravity · 10), in extended
                self.gravity = match ((self.gravity as f64) * 10.0).round() as i16 {
                    2 => 0.1,
                    1 => 0.6,
                    _ => 0.2,
                };
            }
            self.cheat_last = ticks;
        }
        if down(map, 0x01) && down(map, OPTION) {
            self.cheated = true;
            self.cheat_now = ticks;
            if self.cheat_now.wrapping_sub(self.cheat_last) > 40 {
                self.sound(414, 2);
                self.ticks_per_frame = match self.ticks_per_frame {
                    2 => 4,
                    4 => 0,
                    _ => 2,
                };
            }
            self.cheat_last = ticks;
        }
    }

    /// seg5:0x645a while playing.
    pub(crate) fn input(&mut self, input: &Input) {
        if input.button {
            if !self.paused && self.playing {
                // seg5:0x6476: unless a projectile has just been thrown
                // (Sammy's: CODE 5 0x665a)
                let may = if self.is_sammy() { self.sammy_may_throw() } else { !self.robot.throwing || self.robot.p_time > 7 };
                if may {
                    self.throw();
                }
            } else {
                self.unported("a click outside play (seg5:0x6148)");
            }
        }
        if self.paused || !self.playing {
            return;
        }
        // the key kept from state 13 (seg5:0x64a4). When none is kept the
        // original uses a stack word left over from earlier calls; the
        // port uses "no key" there (BUGS.md). Sammy keeps the key (CODE 5
        // 0x6a18) but never reads it.
        if self.robot.energy > 0 && !self.is_sammy() {
            if self.key_kept != NO_KEY {
                let k = self.key_kept;
                self.actions(k);
            }
            self.key_kept = NO_KEY;
        }
        self.keymap = input.keymap;
        let map = self.keymap;
        if self.is_sammy() {
            // CODE 5 0x66e8; Sammy has no Option keys
            self.sammy_warp();
        } else {
            if down(&map, OPTION) {
                self.option_keys(&map, input.ticks);
            }
            self.option_gravity_speed(&map, input.ticks);
        }
        // Sammy (CODE 5 0x67ce): the ending over, Cmd-W - Abort Game
        if self.is_sammy() && self.sequence == 200 {
            self.menu = Some(MenuCommand::Abort);
            self.sequence = 0;
        }
        // Sammy (CODE 5 0x688e, 0x6908): no key acts from `sequence` 10 on
        let keys_act = !self.is_sammy() || self.sequence < 10;
        if down(&map, COMMAND) {
            self.menu = if down(&map, 0x00) {
                Some(MenuCommand::Abort)
            } else if down(&map, 0x23) || down(&map, 0x2f) {
                Some(MenuCommand::Pause)
            } else if down(&map, 0x0c) {
                Some(MenuCommand::Quit)
            } else if down(&map, 0x01) {
                Some(MenuCommand::Sound)
            } else {
                None
            };
        } else if keys_act {
            let [left, right, down_, up, ..] = self.keys;
            // released since last frame (seg5:0x687e)
            for code in 0..128 {
                if down(&map, code) || !down(&self.keymap_before, code) {
                    continue;
                }
                let Some(ch) = key_to_char(code) else { continue };
                if ch == left {
                    self.release_left_right();
                }
                if ch == right {
                    self.release_left_right();
                }
                if ch == up {
                    self.release_up();
                }
                if ch == down_ {
                    self.release_down();
                }
            }
            // held now (seg5:0x68fa); a code without a character repeats
            // the last one
            let mut ch = NO_KEY;
            for code in 0..128 {
                if !down(&map, code) {
                    continue;
                }
                if let Some(c) = key_to_char(code) {
                    ch = c;
                }
                if self.paused {
                    continue;
                }
                // Sammy flying (+0xa) acts in state 13 too, and up and down
                // keep it aiming (CODE 5 0x692e, 0x69d0, 0x69fa)
                let flying = self.is_sammy() && self.robot.sammy.ba;
                if (self.robot.state != 13 || flying) && self.robot.energy > 0 {
                    self.actions(ch);
                }
                if self.robot.state == 13 && self.robot.energy > 0 {
                    let [left, right, down_, up, jump, special] = self.keys;
                    // seg5:0x69d8: the ladder check runs for every key held
                    let ladder = self.ladder_up(false);
                    let any = ch == left || ch == right || (ch == up && (ladder || flying)) || ch == down_ || ch == jump || ch == special;
                    if any {
                        if !(flying && (ch == up || ch == down_)) {
                            self.robot.state = 15;
                        }
                        self.key_kept = ch;
                    } else {
                        self.key_kept = NO_KEY;
                    }
                }
            }
        }
        if self.is_sammy() && self.robot.sammy.ba && !down(&map, COMMAND) {
            // CODE 5 0x6a2e: flying, the head against what is above
            self.head_bump();
        }
        self.keymap_before = self.keymap;
    }

    /// seg2:0x4056
    fn action_left(&mut self) {
        if !self.key_down(self.keys[0]) || !(self.robot.mode_flags[1] || self.robot.mode_flags[2]) {
            return;
        }
        let r = &mut self.robot;
        if r.state == 0 {
            if r.facing_right {
                r.b5 = true;
                r.state = 3;
                r.sub = 1;
            } else {
                r.state = 5;
                r.sub = 1;
                r.b5 = true;
            }
        } else if r.state == 21 {
            r.state = 24;
            r.dying = true;
            if r.facing_right {
                self.turn();
            }
        }
    }

    /// seg2:0x40ec
    fn action_right(&mut self) {
        if !self.key_down(self.keys[1]) || !(self.robot.mode_flags[1] || self.robot.mode_flags[2]) {
            return;
        }
        let r = &mut self.robot;
        if r.state == 0 {
            if !r.facing_right {
                r.b5 = true;
                r.state = 4;
                r.sub = 1;
            } else {
                r.state = 5;
                r.sub = 1;
                r.b5 = true;
            }
        } else if r.state == 21 {
            r.state = 24;
            r.dying = true;
            if !r.facing_right {
                self.turn();
            }
        }
    }

    /// seg2:0x3fcc
    fn action_up(&mut self) {
        if self.is_sammy() && self.key_down(self.keys[3]) && self.robot.sammy.ba {
            // Sammy flying (CODE 2 0x6da6): 1 px up for 1 fuel
            self.robot.rect.top -= 1;
            self.robot.rect.bottom -= 1;
            self.robot.sammy.fuel -= 1;
            self.head_bump();
            return;
        }
        if !self.key_down(self.keys[3]) || matches!(self.robot.state, 10 | 7 | 11) {
            return;
        }
        if self.ladder_up(true) {
            let r = &mut self.robot;
            if r.state == 0 {
                r.state = 20;
                r.b5 = true;
                r.sub = 1;
            } else if r.state == 21 {
                r.state = 22;
                r.b5 = true;
                r.sub = 1;
            }
        }
    }

    /// seg2:0x4182
    fn action_down(&mut self) {
        if self.is_sammy() && self.key_down(self.keys[2]) && self.robot.sammy.ba {
            // Sammy flying (CODE 2 0x6f78): 2 px down
            self.robot.rect.top += 2;
            self.robot.rect.bottom += 2;
            self.fly_down_onto();
            return;
        }
        if !self.key_down(self.keys[2]) || matches!(self.robot.state, 10 | 7 | 11) {
            return;
        }
        let found = self.ladder_down();
        let r = &mut self.robot;
        if found {
            if r.state == 0 {
                r.state = 25;
                r.b5 = true;
                r.sub = 1;
            } else if r.state == 21 {
                r.state = 23;
                r.b5 = true;
                r.sub = 1;
            }
        } else if r.state == 0 {
            // duck
            r.state = 40;
            r.sub = 1;
        }
    }

    /// seg2:0x4220 (also called by state 5 for a kept jump)
    pub(crate) fn action_jump(&mut self) {
        let k = self.keys[4];
        if !(self.key_down(k) || self.key_down_before(k)) {
            return;
        }
        if self.is_sammy() {
            self.action_jump_sammy();
            return;
        }
        if self.robot.state == 0 {
            self.robot.state = 7;
            self.robot.sub = 1;
            return;
        }
        let rolling = self.robot.state == 5;
        if rolling && !self.ground_lost() {
            if self.robot.sub > 4 {
                self.robot.state = 11;
                self.robot.sub = 1;
            } else {
                self.jump_kept = true;
            }
        }
    }

    /// Sammy's (CODE 2 0x7030): not while flying (+0xa); a jump from
    /// standing lets go of the wire (+5); and `ground_lost` runs whatever
    /// the state (Pascal's `and` takes both operands) - in the air with the
    /// key held it sets the mode flag +6 each frame.
    fn action_jump_sammy(&mut self) {
        if self.robot.sammy.ba {
            return;
        }
        if self.robot.state == 0 {
            self.robot.state = 7;
            self.robot.sub = 1;
            self.robot.sammy.b5 = false;
            return;
        }
        let rolling = self.robot.state == 5;
        let lost = self.ground_lost();
        if rolling && !lost {
            if self.robot.sub > 4 {
                self.robot.sammy.b5 = false;
                self.robot.state = 11;
                self.robot.sub = 1;
            } else {
                // `-0x411`
                self.jump_kept = true;
            }
        }
    }

    /// seg2:0x3f10 / 0x3f3e: left or right released.
    pub(crate) fn release_left_right(&mut self) {
        self.robot.b5 = false;
        if !self.jump_kept && self.robot.state == 5 {
            self.robot.state = 6;
        }
    }

    /// seg2:0x3ec0: up released.
    fn release_up(&mut self) {
        if matches!(self.robot.state, 22 | 21 | 20) {
            self.robot.b5 = false;
        }
        if self.robot.state == 20 {
            self.robot.platform = self.level.ladders[self.robot.platform as usize].to;
        }
    }

    /// seg2:0x3f6c: down released.
    fn release_down(&mut self) {
        if matches!(self.robot.state, 23 | 21 | 25) {
            self.robot.b5 = false;
        } else if self.robot.state == 40 {
            self.robot.state = 41;
        }
        if self.robot.state == 25 {
            self.robot.platform = self.level.ladders[self.robot.platform as usize].from;
        }
    }

    /// seg2:0x3eaa
    pub(crate) fn turn(&mut self) {
        self.robot.facing_right = !self.robot.facing_right;
    }

    /// seg2:0x37e8: does the robot lose its footing? Its feet, moved one
    /// pixel the way it faces, against the platform (mode 1) or the mover
    /// (mode 4) it stands on; on a platform also its trap doors
    /// (seg2:0x35fc). Sets `-0xd2d` (+3) when it does.
    pub(crate) fn ground_lost(&mut self) -> bool {
        if self.is_sammy() {
            return self.ground_lost_sammy();
        }
        let r = self.robot.rect;
        let support = if self.robot.mode_flags[1] {
            let p = self.level.platforms[self.robot.platform as usize];
            Some(Rect::set(p.x1, p.y, p.x2, p.y + 5))
        } else if self.robot.mode_flags[2] {
            let m = self.level.movers[self.robot.platform as usize];
            Some(Rect::set(m.rect2.left, m.rect2.top, m.rect2.right, m.rect2.top + 4))
        } else {
            None
        };
        if let Some(s) = support {
            self.scratch = s;
        }
        let feet = Rect::set(r.left + 2, r.bottom - 8, r.right - 2, r.bottom + 2);
        let mut moved = r;
        let d = if self.robot.facing_right { 1 } else { -1 };
        moved.left += d;
        moved.right += d;
        let lost = if !sect(self.scratch, feet) {
            true
        } else {
            let p = self.robot.platform;
            self.trap_doors(p, moved) && self.robot.mode_flags[1]
        };
        if lost {
            // -0xd2d is +3, one of the five mode flags
            self.robot.mode_flags[3] = true;
        }
        lost
    }

    /// Sammy's (CODE 2 0x6248): never while flying (+0xa); standing on a
    /// wall (+2) its top end is the support (`ends[0]`: from, at, to, at +
    /// 5); hanging on a wire (+5) the hand (above the feet, 6 px wide, at
    /// the side it faces) against the wire's ends instead - off them it
    /// lets go (and CODE 2 0x70de sets the scratch rect to the robot's
    /// lowest 10 px), never lost that frame. Lost: the mode flag +6 set,
    /// +2 cleared.
    fn ground_lost_sammy(&mut self) -> bool {
        let r = self.robot.rect;
        let p = self.robot.platform;
        if self.robot.sammy.ba {
            return false;
        }
        let (on_wall, on_platform, on_mover) = (self.robot.sammy.b2, self.robot.mode_flags[1], self.robot.mode_flags[2]);
        if !on_wall && on_platform {
            let pl = self.level.platforms[p as usize];
            self.scratch = Rect::set(pl.x1, pl.y, pl.x2, pl.y + 5);
        } else if on_wall {
            let end = self.level.walls[p as usize].ends[0];
            self.scratch = Rect::set(end.from, end.at, end.to, end.at + 5);
        } else if on_mover {
            let m = self.level.movers[p as usize];
            self.scratch = Rect::set(m.rect2.left, m.rect2.top, m.rect2.right, m.rect2.top + 4);
        }
        self.scratch2 = Rect::set(r.left + 2, r.bottom - 8, r.right - 2, r.bottom + 2);
        let lost = if self.robot.sammy.b5 {
            let wire = self.level.wires[p as usize];
            let mut feet = r;
            self.feet_for_landing(&mut feet);
            self.scratch2 = if self.robot.facing_right {
                Rect::set(feet.right - 9, feet.top - 11, feet.right - 3, feet.top)
            } else {
                Rect::set(feet.left + 3, feet.top - 11, feet.left + 9, feet.top)
            };
            let off = self.scratch2.left > wire.to || self.scratch2.right < wire.from;
            if off {
                self.robot.sammy.b5 = false;
                self.scratch = Rect::set(r.left, r.bottom - 10, r.right, r.bottom);
            }
            // The wire's branch jumps to the end without writing the result
            // (nor +6): the caller reads what its `subq.w #2, a7` left in
            // the slot. The roll and the stop (CODE 6 0x5bd8, 0x6728) find
            // the high byte of the animation's first argument there (a
            // small sub-state: 0, not lost); the next frame, the hand off
            // the wire, tests the platform of the wire's number (BUGS.md).
            return false;
        } else {
            let mut moved = r;
            let d = if self.robot.facing_right { 1 } else { -1 };
            moved.left += d;
            moved.right += d;
            let hit = sect(self.scratch, self.scratch2);
            self.scratch3 = if hit { crate::game::intersection(self.scratch, self.scratch2) } else { Rect::default() };
            if !hit {
                true
            } else {
                self.trap_doors(p, moved) && self.robot.mode_flags[1]
            }
        };
        if lost {
            self.robot.mode_flags[3] = true;
            self.robot.sammy.b2 = false;
        }
        lost
    }

    /// seg2:0x35fc: the trap doors of platform `p` (x at +8, +10, +12; 0 =
    /// none) under `r`: one not open yet opens (sound 408, its part of the
    /// platform erased) - true if one opened now.
    pub(crate) fn trap_doors(&mut self, p: i16, r: Rect) -> bool {
        let feet = if r.bottom - r.top > 6 { Rect::set(r.left + 2, r.bottom - 8, r.right - 2, r.bottom + 2) } else { r };
        let mut opened = false;
        for k in 0..3 {
            if opened {
                break;
            }
            let plat = self.level.platforms[p as usize];
            let x = [plat.f8, plat.f10, plat.f12][k];
            if x == 0 {
                continue;
            }
            // Sammy's door is 11 px high (CODE 2 0x5c6c)
            let height = if self.is_sammy() { 11 } else { 8 };
            let door = Rect::set(x, plat.y, x + 30 - 12, plat.y + height);
            if !sect(door, feet) {
                continue;
            }
            if self.level.platforms[p as usize].flags[k] != 1 {
                self.sound(408, 11);
                // its part of the platform erased, in the offscreen and the
                // window, with a black line at each end (seg2:0x36fe);
                // Sammy puts the background back from the trap doors'
                // buffer instead (both first, then the lines)
                use crate::game::{Source, Stamp, Surface};
                let y = plat.y;
                let rect = Rect::set(x - 6, y, x + 24, y + 8);
                let lines = |to| [x - 6, x + 24].map(|h| Stamp::Line { to, from: (h, y), end: (h, y + 8), pen: (1, 1), color: 33 });
                if self.is_sammy() {
                    let saved = self.level.drawn.trap_saved[p as usize][k + 1];
                    for to in [Surface::Offscreen, Surface::Window] {
                        self.stamps.push(Stamp::Copy { from: Source::Buffer(crate::draw_sammy::Buffer::TrapDoors), to, src: saved, dst: rect });
                    }
                    for to in [Surface::Offscreen, Surface::Window] {
                        self.stamps.extend(lines(to));
                    }
                } else {
                    for to in [Surface::Offscreen, Surface::Window] {
                        self.stamps.push(Stamp::Erase { to, rect });
                        self.stamps.extend(lines(to));
                    }
                }
                self.level.platforms[p as usize].flags[k] = 1;
            }
            opened = true;
        }
        opened
    }
}

/// QuickDraw `SectRect` as a test: do the rects overlap?
pub(crate) fn sect(a: Rect, b: Rect) -> bool {
    a.top.max(b.top) < a.bottom.min(b.bottom) && a.left.max(b.left) < a.right.min(b.right)
}
