//! Sammy the Cyclebot's help (Game menu, Help...: CODE 2 0x112c): its own
//! screen, black, the frame picture 163 (512 x 342, "Sammy the Cyclebot
//! Help") centred, with ten pages of 512 x 237 in its middle and a caption
//! (267 x 12) in its title bar (CODE 2 0xba8: page → pictures). Page 1 is
//! the topic menu (picture 180); a click on a topic goes to its first
//! page; at the bottom the arrows go back and on, "Goto Menu" to page 1,
//! "Exit Help" leaves.
//!
//! The port leaves out page 10, "Why Register?" (decided 2026-11-19: it
//! plays as registered): its topic line is covered black on page 1, the
//! last page is 9.
//!
//! A new page is put together off the screen and revealed over the old
//! one in 256 steps of a 2 px column (CODE 2 0xf98 ff., a CopyBits each):
//! from the left going back and to the topic page, from the right going
//! on and to a topic. The original takes the steps as fast as the Mac
//! copies; the port takes 256 in [`WIPE`] (an estimate, not measured).
//! The first page appears while the screen is black (the fades around the
//! help: `crate::fade`), under a line drawn across in 30 px steps that
//! cannot be seen then - the port leaves that out.
//!
//! The port adds keys (← → the pages, ↑ ↓ and Return the topics on page 1,
//! Home the menu, Esc leaves) and a frame around the topic chosen by the
//! keys.

use std::time::{Duration, Instant};

use quagmire_core::rect::Rect;

use crate::render::Canvas;
use crate::sammy::{Assets, HEIGHT, WIDTH};

/// The frame picture.
const FRAME: i16 = 163;
/// The pages: (picture, caption) by page 1..9 (CODE 2 0xd76's table; its
/// tenth, (840, 841) "Why Register?", left out).
const PAGES: [(i16, i16); 9] = [(180, 162), (304, 303), (301, 300), (302, 300), (216, 300), (306, 305), (307, 305), (308, 305), (309, 310)];
const LAST: u8 = PAGES.len() as u8;
/// Page 1's line "Why Register?" (its topic rect: page 10)
const REGISTER: Rect = Rect::set(110, 269, 400, 294);
/// The frame's place: centred on the 640 x 480 screen (CODE 2 0x115a).
const LEFT: i16 = (WIDTH as i16 - 512) / 2;
const TOP: i16 = (HEIGHT as i16 - 342) / 2;
/// In the frame: the page and the caption (CODE 2 0xd9c).
const PAGE: Rect = Rect::set(0, 64, 512, 301);
const CAPTION: Rect = Rect::set(124, 48, 391, 60);
/// The buttons (CODE 2 0x125a ff., in the frame): back, on, menu, exit.
const BACK: Rect = Rect::set(12, 312, 40, 333);
const ON: Rect = Rect::set(470, 312, 499, 333);
const MENU: Rect = Rect::set(128, 312, 225, 333);
const EXIT: Rect = Rect::set(300, 312, 383, 333);
/// The topics on page 1 (in the frame) and the page each opens
/// (CODE 2 0x132a ff.).
const TOPICS: [(Rect, u8); 4] = [
    (Rect::set(110, 103, 400, 128), 2),
    (Rect::set(110, 143, 400, 169), 3),
    (Rect::set(110, 187, 400, 213), 6),
    (Rect::set(110, 229, 400, 254), 9),
];

/// The topics' frame (the port's): the help frame's green.
const MARK: [u8; 3] = [0, 255, 0];

/// The time the port takes to reveal a page (256 columns of 2 px).
pub const WIPE: Duration = Duration::from_millis(400);
const COLUMNS: u32 = 256;

pub struct Help {
    /// 1..=LAST
    page: u8,
    /// The topic the keys chose on page 1
    topic: usize,
    /// The screen as last shown
    shown: Option<Canvas>,
    /// A page change to reveal: from the left (else from the right)
    pending: Option<bool>,
    /// Revealing: the old screen, since when, from the left
    wipe: Option<(Canvas, Instant, bool)>,
}

fn inside(r: Rect, x: i16, y: i16) -> bool {
    let (x, y) = (x - LEFT, y - TOP);
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

fn moved(r: Rect) -> Rect {
    Rect::set(r.left + LEFT, r.top + TOP, r.right + LEFT, r.bottom + TOP)
}

impl Help {
    pub fn new() -> Help {
        Help { page: 1, topic: 0, shown: None, pending: None, wipe: None }
    }

    /// To page `page`, revealed from the left or the right (CODE 2 0x1290
    /// ff.: back and Goto Menu from the left, on and the topics from the
    /// right).
    fn go(&mut self, page: u8, from_left: bool) {
        if page != self.page {
            self.page = page;
            self.pending = Some(from_left);
        }
    }

    /// A key (as the menus get them): false when the help is left.
    pub fn key(&mut self, sc: sdl3::keyboard::Scancode) -> bool {
        use sdl3::keyboard::Scancode as S;
        match sc {
            S::Escape => return false,
            S::Left if self.page > 1 => self.go(self.page - 1, true),
            S::Right if self.page < LAST => self.go(self.page + 1, false),
            S::Home | S::M => self.go(1, true),
            S::Up if self.page == 1 => self.topic = (self.topic + TOPICS.len() - 1) % TOPICS.len(),
            S::Down if self.page == 1 => self.topic = (self.topic + 1) % TOPICS.len(),
            S::Return | S::KpEnter | S::Space if self.page == 1 => self.go(TOPICS[self.topic].1, false),
            S::Return | S::KpEnter | S::Space if self.page < LAST => self.go(self.page + 1, false),
            S::Return | S::KpEnter | S::Space => self.go(1, true),
            _ => {}
        }
        true
    }

    /// A click at (x, y) on the screen, as the original's buttons and
    /// topics take it: false when the help is left.
    pub fn click(&mut self, x: i16, y: i16) -> bool {
        if inside(BACK, x, y) && self.page > 1 {
            self.go(self.page - 1, true);
        } else if inside(ON, x, y) && self.page < LAST {
            self.go(self.page + 1, false);
        } else if inside(MENU, x, y) {
            self.go(1, true);
        } else if inside(EXIT, x, y) {
            return false;
        } else if self.page == 1
            && let Some(k) = TOPICS.iter().position(|(r, _)| inside(*r, x, y))
        {
            self.topic = k;
            self.go(TOPICS[k].1, false);
        }
        true
    }

    /// The mouse over a topic chooses it (the keys' frame follows).
    pub fn hover(&mut self, x: i16, y: i16) {
        if self.page == 1
            && let Some(k) = TOPICS.iter().position(|(r, _)| inside(*r, x, y))
        {
            self.topic = k;
        }
    }

    /// The help at `now`: the page, or while one is revealed the old
    /// screen with the new page's columns over it.
    pub fn draw(&mut self, c: &mut Canvas, assets: &Assets, now: Instant) {
        self.page_picture(c, assets);
        if let Some(from_left) = self.pending.take()
            && let Some(old) = self.shown.take()
        {
            self.wipe = Some((old, now, from_left));
        }
        if let Some((old, start, from_left)) = &self.wipe {
            let steps = (now.saturating_duration_since(*start).as_secs_f64() / WIPE.as_secs_f64() * COLUMNS as f64) as u32;
            if steps >= COLUMNS {
                self.wipe = None;
            } else {
                // the new page's columns so far, the old screen elsewhere
                // (in pixels at the canvas' scale: k for each of the
                // original's)
                let k = c.scale;
                let shown = 2 * steps as usize * k;
                let (left, right) = if *from_left { (0, shown) } else { (512 * k - shown, 512 * k) };
                if old.width == c.width && old.height == c.height {
                    for y in 0..342 * k {
                        let row = (TOP as usize * k + y) * c.width + LEFT as usize * k;
                        for x in (0..512 * k).filter(|&x| x < left || x >= right) {
                            c.rgb[row + x] = old.rgb[row + x];
                        }
                    }
                }
            }
        }
        self.shown = Some(c.clone());
    }

    /// The page as it is when revealed.
    fn page_picture(&self, c: &mut Canvas, assets: &Assets) {
        c.fill(Rect::set(0, 0, WIDTH as i16, HEIGHT as i16), [0; 3]);
        let k = assets.scale;
        let mut put = |id: i16, at: Rect| {
            if let Some(p) = assets.pictures.get(&id) {
                c.copy(p, Rect::set(0, 0, (p.width / k) as i16, (p.height / k) as i16), moved(at));
            }
        };
        put(FRAME, Rect::set(0, 0, 512, 342));
        let (page, caption) = PAGES[self.page as usize - 1];
        put(page, PAGE);
        put(caption, CAPTION);
        if self.page == 1 {
            c.fill(moved(REGISTER), [0; 3]);
            let r = moved(TOPICS[self.topic].0);
            for (a, b) in [((r.left, r.top), (r.right, r.top + 1)), ((r.left, r.bottom - 1), (r.right, r.bottom)), ((r.left, r.top), (r.left + 1, r.bottom)), ((r.right - 1, r.top), (r.right, r.bottom))] {
                c.fill(Rect::set(a.0, a.1, b.0, b.1), MARK);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sdl3::keyboard::Scancode;

    #[test]
    fn topics_and_buttons() {
        let mut h = Help::new();
        // "Enemies of Cyclebot Sammy" opens page 6
        assert!(h.click(LEFT + 200, TOP + 190));
        assert_eq!(h.page, 6);
        assert!(h.click(LEFT + 20, TOP + 320));
        assert_eq!(h.page, 5);
        assert!(h.click(LEFT + 150, TOP + 320));
        assert_eq!(h.page, 1);
        assert!(!h.click(LEFT + 320, TOP + 320), "Exit Help");
        // the keys, from a new help: the fourth topic, Hints and Tips
        let mut h = Help::new();
        h.key(Scancode::Down);
        h.key(Scancode::Down);
        h.key(Scancode::Down);
        h.key(Scancode::Return);
        assert_eq!(h.page, 9);
        h.key(Scancode::Right);
        assert_eq!(h.page, 9, "no page after the ninth (Why Register? left out)");
        h.key(Scancode::Home);
        assert!(h.click(LEFT + 200, TOP + 280));
        assert_eq!(h.page, 1, "its topic does nothing");
        assert!(!h.key(Scancode::Escape));
    }

    /// Going on: the new page comes in from the right, column by column,
    /// and is whole after `WIPE`.
    #[test]
    fn a_page_is_revealed_from_the_side() {
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let assets = Assets::load(&files).unwrap();
        let mut h = Help::new();
        let mut c = Canvas::new(WIDTH, HEIGHT);
        let t = Instant::now();
        h.draw(&mut c, &assets, t);
        let first = c.clone();
        h.key(Scancode::Right);
        let mut whole = Canvas::new(WIDTH, HEIGHT);
        h.page_picture(&mut whole, &assets);
        // the reveal starts with the next picture
        h.draw(&mut c, &assets, t);
        h.draw(&mut c, &assets, t + WIPE / 2);
        let at = |c: &Canvas, x: usize| c.rgb[(TOP as usize + 150) * WIDTH + LEFT as usize + x];
        // half way: the right half new, the left half old (where they differ)
        let differ: Vec<usize> = (0..512).filter(|&x| at(&first, x) != at(&whole, x)).collect();
        assert!(differ.iter().any(|&x| x < 200) && differ.iter().any(|&x| x > 312));
        for &x in &differ {
            assert_eq!(at(&c, x), if x >= 256 { at(&whole, x) } else { at(&first, x) }, "column {x}");
        }
        h.draw(&mut c, &assets, t + WIPE * 2);
        assert!(c.rgb == whole.rgb);
    }
}
