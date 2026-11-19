//! Sammy's ending (CODE 7 0x3a00, run by the main loop while `sequence`,
//! the original's `-0x16a`, is above 16): after the last wizard's spell
//! (`sequence` 20, set by `Game::wizard`) the wizard - the High Cardinal
//! Counsel, in pictures 311 / 312 - changes and speaks to the robot in
//! twelve lines of text, a second figure rises twice, three more lines and
//! 20 000 points, both fly up out of the window, a picture is stamped and
//! the last line shows a password; at 200 the input routine aborts the game
//! (Cmd-W, "Abort Game") and `sequence` is 0 again.
//!
//! `sequence` steps through 21-112: one step a frame while pictures change,
//! and each text line (CODE 7 0x384c) counts it on once when drawn and once
//! when wiped (its time down to 20), then waits 18 frames (to 2).
//!
//! Globals: `-0x160` the source rect in picture 311, `-0x158` where it is
//! drawn, `-0x150` where it was; `-0x13a`, `-0x13c` counters (`-0x13c` also
//! the text's x), `-0x13e` the text's time, `-0x140` its width.

use crate::game::{Game, Input, Sheet, Source, Sprite, Stamp, Surface};
use crate::ladder::grow;
use crate::rect::Rect;

/// The ending's state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ending {
    /// `-0x160`, `-0x158`, `-0x150`
    pub source: Rect,
    pub dest: Rect,
    pub old: Rect,
    /// `-0x13a`
    pub count_a: i16,
    /// `-0x13c`: a counter, and the text line's x
    pub count_b: i16,
    /// `-0x13e`: the text line's time, counting down to -2
    pub text_time: i16,
    /// `-0x140`: the text line's width
    pub text_width: i16,
}

/// The pictures of the ending (311, mask 312; CODE 1 0x55e8 / 0x56d2 make
/// their offscreens, 92 x 230).
pub const ENDING_PICTURE: i16 = 311;
pub const ENDING_MASK: i16 = 312;

/// The text lines in their order (the strings at CODE 7 0x4602 down to
/// 0x42fc; the last, 17, is "Password: " (0x42f0) and the password
/// `-0x2754`).
pub const ENDING_LINES: usize = 18;

/// The sprite queue's ids of the ending's figures (see [`Sprite::id`]).
const COUNSEL_SPRITE: u16 = 41;
const RISING_SPRITE: u16 = 42;

/// CODE 7 0x38c8: a text line's x for its width: (|640 - width| + 1) / 2.
pub fn ending_text_x(width: i16) -> i16 {
    ((640 - width).abs() + 1) / 2
}

impl Game {
    /// CODE 7 0x3a00: a frame of the ending.
    pub(crate) fn ending(&mut self, input: &Input) {
        if self.sequence == 21 {
            let d = &mut self.ending.dest;
            d.left = d.right - 35;
            d.bottom = d.top + 47;
        }
        self.ending_step();
        if self.sequence == 20 {
            // his place as the wizard left it; the pictures' offscreens
            // are made here
            let wizard = self.level.enemies[1].rect;
            let e = &mut self.ending;
            e.old = wizard;
            e.dest = wizard;
            e.source = Rect::set(0, 0, 35, 47);
            self.sequence = 21;
        }
        let e = &mut self.ending;
        if self.sequence == 32 || self.sequence == 52 {
            e.old = e.dest;
        }
        if self.sequence == 52 {
            e.old.left = e.dest.left - 10;
            e.old.right = e.dest.right + 20;
        }
        let e = *e;
        self.sprites.push(Sprite { sheet: Sheet::Ending, source: e.source, dest: e.dest, old: e.old, id: COUNSEL_SPRITE });
        self.ending.old = self.ending.dest;
        self.ending_robot();
        self.robot.old_rect = self.robot.rect;
        self.ending_text_timer(input);
    }

    /// CODE 7 0x39be: the figure's next picture, its rect moved by (left,
    /// top, right, bottom), and the next value of `sequence`.
    fn ending_picture(&mut self, next: i16, src: [i16; 4], d: [i16; 4]) {
        let e = &mut self.ending;
        e.source = Rect::set(src[0], src[1], src[2], src[3]);
        grow(&mut e.dest, d[0], d[1], d[2], d[3]);
        self.sequence = next;
    }

    /// CODE 7 0x3a26: what each value of `sequence` does.
    fn ending_step(&mut self) {
        let s = self.sequence;
        match s {
            // two pictures, the same (CODE 7 0x3a2e and 0x3a54 are alike)
            21..=30 => self.ending_picture(s + 1, [36, 0, 71, 47], [0, 0, 0, 0]),
            31 => self.ending_picture(32, [0, 0, 1, 47], [17, 0, -16, 0]),
            // a column of the picture widening 2 px a frame, while its
            // right is below 107
            32..=50 => {
                if s == 32 {
                    self.sound(431, 8);
                }
                if self.ending.source.right < 107 {
                    self.ending_picture(s + 1, [120 - s, 0, s + 59, 47], [-1, 0, 1, 0]);
                } else {
                    self.sequence += 1;
                }
            }
            51 => self.ending_picture(52, [135, 52, 158, 52], [10, 52, -2, 5]),
            // growing up from its foot 1 px a frame to 52 px
            52 => {
                let height = self.ending.dest.bottom - self.ending.dest.top + 1;
                if height == 2 {
                    self.sound(430, 8);
                }
                self.ending_picture(52, [135, 52 - height, 158, 52], [0, -1, 0, 0]);
                if height == 52 {
                    self.sequence = 55;
                }
            }
            55 => self.ending_text(0, 70),
            57 => self.ending_text(1, 80),
            59 => self.ending_text(2, 90),
            61 => self.ending_text(3, 80),
            63 => self.ending_text(4, 80),
            65 => self.ending_text(5, 80),
            67 => self.ending_text(6, 80),
            69 => self.ending_text(7, 80),
            71 => self.ending_text(8, 70),
            73 => self.ending_text(9, 70),
            75 => self.ending_text(10, 80),
            77 => self.ending_text(11, 80),
            79 => {
                self.ending_picture(80, [159, 0, 190, 52], [0, 0, 8, 0]);
                self.ending.count_a = 1;
                self.ending.count_b = 1;
            }
            80 => self.ending_rises(),
            81 => self.ending_flies_off(),
            82 => self.ending_picture(83, [135, 0, 158, 52], [0, 0, -8, 0]),
            83 => self.ending_text(12, 80),
            85 => self.ending_text(13, 80),
            87 => {
                self.ending_text(14, 80);
                self.ending_picture(88, [159, 0, 190, 52], [0, 0, 8, 0]);
                self.robot.score += 20000;
            }
            // 90 is skipped
            89 => self.ending_picture(91, [135, 0, 158, 52], [0, 0, -8, 0]),
            91 => self.ending_text(15, 80),
            93 => self.ending_text(16, 80),
            95 => self.ending_picture(96, [159, 0, 190, 52], [0, 0, 8, 0]),
            96 => self.ending_picture(97, [108, 0, 134, 60], [0, -8, -5, 0]),
            97 => {
                self.sound(425, 8);
                self.ending_picture(98, [204, 0, 230, 65], [0, -5, 0, 0]);
            }
            // both fly up out of the window
            98 => {
                grow(&mut self.ending.dest, 0, -5, 0, -5);
                grow(&mut self.robot.rect, 0, -5, 0, -5);
                if self.ending.dest.bottom < -5 && self.robot.rect.bottom < -5 {
                    self.sequence = 100;
                }
            }
            // a picture (0, 66) 173 x 26 stamped at (233, 170)
            100 => {
                self.ending.count_b = 233;
                self.scratch = Rect::set(233, 170, 233 + 173, 196);
                self.scratch2 = Rect::set(0, 66, 173, 92);
                let (src, dst) = (self.scratch2, self.scratch);
                for to in [Surface::Window, Surface::Offscreen] {
                    self.stamps.push(Stamp::Mask {
                        from: Source::Picture(ENDING_PICTURE),
                        mask: Source::Picture(ENDING_MASK),
                        to,
                        src,
                        mask_rect: src,
                        dst,
                    });
                }
                self.ending.count_b = 1;
                self.sound(425, 8);
                self.sequence = 101;
            }
            101 => {
                self.ending.count_b += 1;
                if self.ending.count_b == 50 {
                    self.sequence = 110;
                }
            }
            110 => {
                self.ending_text(17, 200);
                self.sound(431, 8);
            }
            112 => self.sequence = 200,
            _ => {}
        }
    }

    /// CODE 7 0x3c7a: a figure rising out of the floor at (260, 247), 1 px
    /// a frame for 47 frames (sound 444 at the start).
    fn ending_rises(&mut self) {
        let a = self.ending.count_a;
        if a == 1 {
            self.sound(444, 8);
        }
        self.scratch = Rect::set(260, 247 - a, 295, 247);
        self.scratch2 = Rect::set(72, 47 - a, 107, 47);
        self.scratch3 = self.scratch;
        self.push_ending_figure();
        self.ending.count_a += 1;
        if self.ending.count_a == 48 {
            self.sequence = 81;
            self.ending.count_a = 1;
        }
    }

    /// CODE 7 0x3d0c: it flies up 5 px a frame; out of the window it rises
    /// once more (80), the second time it is gone (82).
    fn ending_flies_off(&mut self) {
        let a = self.ending.count_a;
        self.scratch = Rect::set(260, 200 - 5 * a, 295, 247 - 5 * a);
        self.scratch2 = Rect::set(72, 0, 107, 47);
        self.scratch3 = self.scratch;
        grow(&mut self.scratch3, 0, 5, 0, 5);
        self.push_ending_figure();
        self.ending.count_a += 1;
        if self.scratch3.bottom < 0 {
            self.ending.count_a = 1;
            self.ending.count_b += 1;
            self.sequence = if self.ending.count_b == 2 { 80 } else { 82 };
        }
    }

    fn push_ending_figure(&mut self) {
        self.sprites.push(Sprite {
            sheet: Sheet::Ending,
            source: self.scratch2,
            dest: self.scratch,
            old: self.scratch3,
            id: RISING_SPRITE,
        });
    }

    /// CODE 7 0x384c: a text line drawn at ([`ending_text_x`], 220) in the
    /// font "Star Trek", 18 point, white, into the window (the frontend's:
    /// the line by its number; 17, the password, the port does not show -
    /// the Ouro ports have none); its width (the pen after drawing it, from
    /// `ending_widths`; 0 without), its x, its time, `sequence` + 1. The
    /// width and x place the wipe.
    fn ending_text(&mut self, line: u8, time: i16) {
        self.stamps.push(Stamp::EndingText { line });
        let width = self.ending_widths.get(line as usize).copied().unwrap_or(0);
        self.ending.text_width = width;
        self.ending.count_b = ending_text_x(width);
        self.ending.text_time = time;
        self.sequence += 1;
    }

    /// CODE 7 0x4274: the text's time counts down to -2; the mouse button
    /// cuts it to 20; from 20 down the line's rect is set each frame (at 20
    /// it is wiped from the offscreen and `sequence` counts on), at 2 the
    /// pause is over (but not at 80 or 98); `sequence` stops at 200.
    fn ending_text_timer(&mut self, input: &Input) {
        if self.ending.text_time > 20 && input.button {
            self.ending.text_time = 20;
        }
        let t = self.ending.text_time;
        if t <= 20 && t > -1 {
            // CODE 7 0x396c
            let e = &mut self.ending;
            self.scratch = Rect::set(e.count_b, 200, e.count_b + e.text_width, 230);
            if t == 20 {
                // wiped: the offscreen copied over it into the window
                let r = self.scratch;
                self.stamps.push(Stamp::Copy { from: Source::Offscreen, to: Surface::Window, src: r, dst: r });
                self.sequence += 1;
            }
            self.ending.text_width = 1;
        }
        if self.ending.text_time == 2 && self.sequence != 80 && self.sequence != 98 {
            self.sequence += 1;
        }
        if self.sequence > 200 {
            self.sequence = 200;
        }
        if self.ending.text_time >= -1 {
            self.ending.text_time -= 1;
        }
    }

    /// CODE 7 0x41c0: the robot during the ending: standing, facing left,
    /// in its sheet's picture (78, 49) (mirrored in the sheet 397 wide,
    /// CODE 3 0x104c); from 87 on the High Protector, (191, 0) 12 x 53 of
    /// picture 311, its bottom kept.
    fn ending_robot(&mut self) {
        let r = &mut self.robot;
        r.facing_right = false;
        let sheet = if self.sequence < 87 {
            r.source = Rect::set(78, 49, 90, 93);
            r.rect.right = r.rect.left + 12;
            r.rect.bottom = r.rect.top + 44;
            let w = r.source.right - r.source.left;
            r.source.left = 397 - r.source.right;
            r.source.right = r.source.left + w;
            Sheet::RobotLeft
        } else {
            r.source = Rect::set(191, 0, 203, 53);
            r.rect.right = r.rect.left + 12;
            r.rect.top = r.rect.bottom - 53;
            Sheet::Ending
        };
        let r = self.robot.clone();
        self.sprites.push(Sprite { sheet, source: r.source, dest: r.rect, old: r.old_rect, id: 0 });
    }

    /// How many ticks this frame takes (CODE 5 0x6c52): `ticks_per_frame`
    /// (`-0x47e`), but 5 in Sammy's ending (`sequence` above 20).
    pub fn frame_ticks(&self) -> i16 {
        if self.is_sammy() && self.sequence > 20 { 5 } else { self.ticks_per_frame }
    }
}
