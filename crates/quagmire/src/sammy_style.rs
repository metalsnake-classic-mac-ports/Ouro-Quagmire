//! The materials Sammy's menus are drawn in, taken from the one screen the
//! original dressed up: its help window (`tPIC` 163). Its parts are
//! divided by a double line, yellow outside and green inside; the page's
//! caption sits in a tab of the same lines with a white field inside; a
//! small Sammy stands in each upper corner; "Goto Menu", "Exit Help" and
//! the arrows are cyan. With the navy of the title's box and the high
//! score list's yellow Star Trek (`crate::games`) that makes Sammy's look:
//!
//! - a box: navy inside the double line; in the main menu's box a small
//!   Sammy left and right of the entries (`Look::beside`), the chosen
//!   entry's tab narrower to leave them room;
//! - the chosen row and button: a tab of the double line with pointed
//!   ends around a yellow field;
//! - a rule: the double line.

use ouro_ui::Rect;

use crate::render::Canvas;

pub const YELLOW: [u8; 3] = [255, 255, 0];
pub const GREEN: [u8; 3] = [0, 238, 0];
pub const NAVY: [u8; 3] = [0, 0, 51];
pub const CYAN: [u8; 3] = [0, 153, 255];

/// The small Sammys of the help's upper corners (`tPIC` 163: left at
/// (7, 9), right at (492, 9), 11 x 43, on black).
pub struct Corners {
    left: Canvas,
    right: Canvas,
}

const CORNER_LEFT: (usize, usize) = (7, 9);
const CORNER_RIGHT: (usize, usize) = (492, 9);
const CORNER_SIZE: (usize, usize) = (11, 43);
/// How far in from the box's edge they stand.
const BESIDE_IN: i32 = 6;
/// How much narrower the main menu's tabs are on each side, so that they
/// end before the Sammys (the rows start 10 in from the box's edge).
pub const TAB_INSET: i32 = 10;

impl Corners {
    /// Cut from the help's frame picture (at its scale: the corners at
    /// it too); none when it is missing or smaller than the original's.
    pub fn cut(frame: &Canvas) -> Option<Corners> {
        let k = frame.scale;
        let cut = |(x0, y0): (usize, usize)| {
            let (w, h) = CORNER_SIZE;
            let (x0, y0) = (x0 * k, y0 * k);
            let mut c = Canvas::scaled(w, h, k);
            (x0 + c.width <= frame.width && y0 + c.height <= frame.height).then(|| {
                for y in 0..c.height {
                    for x in 0..c.width {
                        c.rgb[y * c.width + x] = frame.rgb[(y0 + y) * frame.width + x0 + x];
                    }
                }
                c
            })
        };
        Some(Corners { left: cut(CORNER_LEFT)?, right: cut(CORNER_RIGHT)? })
    }

    /// Both into box `r`, left and right, in the middle of its height
    /// (where the menu's entries are; black is not drawn).
    pub fn draw(&self, c: &mut Canvas, r: Rect) {
        let (w, h) = CORNER_SIZE;
        let top = (r.top + r.bottom - h as i32) / 2;
        for (icon, x) in [(&self.left, r.left + BESIDE_IN), (&self.right, r.right - BESIDE_IN - w as i32)] {
            // pixel for pixel at the canvas' scale (the icon's: both are
            // the assets')
            let k = c.scale as i32;
            for y in 0..icon.height {
                for dx in 0..icon.width {
                    let p = icon.rgb[y * icon.width + dx];
                    let (px, py) = (x * k + dx as i32, top * k + y as i32);
                    if p != [0, 0, 0] && px >= 0 && py >= 0 && (px as usize) < c.width && (py as usize) < c.height {
                        c.rgb[py as usize * c.width + px as usize] = p;
                    }
                }
            }
        }
    }
}

/// The original's pixel (x, y): its block at a scale.
fn put(c: &mut Canvas, x: i32, y: i32, colour: [u8; 3]) {
    c.dot(x, y, colour);
}

fn fill(c: &mut Canvas, r: Rect, colour: [u8; 3]) {
    for y in r.top..r.bottom {
        for x in r.left..r.right {
            put(c, x, y, colour);
        }
    }
}

/// A box: navy inside the double line (yellow outside, green inside).
pub fn panel(c: &mut Canvas, r: Rect) {
    fill(c, r, YELLOW);
    fill(c, r.inset(1), GREEN);
    fill(c, r.inset(2), NAVY);
}

/// The double line across `r` (its top row yellow, the next green).
pub fn rule(c: &mut Canvas, r: Rect) {
    for x in r.left..r.right {
        put(c, x, r.top, YELLOW);
        put(c, x, r.top + 1, GREEN);
    }
}

/// A tab's greatest height (the large main menu's rows are higher).
const TAB_MOST: i32 = 28;

/// How far a row's tab reaches at height `y` (0 at the top, `h - 1` at
/// the bottom) from its pointed ends: they point out at the middle, the
/// edges slanting in by half the height at the top and the bottom.
fn reach(y: i32, h: i32) -> i32 {
    let middle = (h - 1) as f32 / 2.0;
    ((y as f32 - middle).abs()).round() as i32
}

/// The chosen row or button: a tab of the help's double line with
/// pointed ends - yellow outside, green, a navy gap - around a yellow
/// field.
pub fn tab(c: &mut Canvas, r: Rect) {
    // in a large menu's high rows: no higher than TAB_MOST, in the middle
    let h = r.height().min(TAB_MOST);
    let r = Rect::new(r.left, r.top + (r.height() - h) / 2, r.right, r.top + (r.height() - h) / 2 + h);
    for y in 0..h {
        let inset = reach(y, h);
        let (left, right) = (r.left + inset, r.right - 1 - inset);
        // the layers from the outside in: by the distance from the edge,
        // along the slant as well as across the top and bottom
        for x in left..=right {
            let from_edge = (x - left).min(right - x).min(y).min(h - 1 - y);
            let colour = match from_edge {
                0 => YELLOW,
                1 => GREEN,
                2 => NAVY,
                _ => YELLOW,
            };
            put(c, x, r.top + y, colour);
        }
    }
}

/// A button not chosen: navy inside a green line.
pub fn button(c: &mut Canvas, r: Rect) {
    fill(c, r, GREEN);
    fill(c, r.inset(1), NAVY);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tab: pointed at the middle of its height, slanting in by half
    /// the height at top and bottom; yellow, green, navy from the outside
    /// in, the field yellow.
    #[test]
    fn a_tab_has_pointed_ends() {
        let mut c = Canvas::new(60, 19);
        c.rgb.fill([9; 3]);
        tab(&mut c, Rect::new(0, 0, 60, 19));
        let at = |x: usize, y: usize| c.rgb[y * 60 + x];
        assert_eq!((at(0, 9), at(1, 9), at(2, 9), at(3, 9)), (YELLOW, GREEN, NAVY, YELLOW), "the point, then inwards");
        assert_eq!((at(8, 0), at(9, 0), at(30, 0)), ([9; 3], YELLOW, YELLOW), "the top edge starts 9 in");
        assert_eq!((at(30, 1), at(30, 2), at(30, 9)), (GREEN, NAVY, YELLOW));
        assert_eq!((at(59, 9), at(50, 18), at(51, 18)), (YELLOW, YELLOW, [9; 3]));
    }

    /// The small Sammys are cut from the help's frame and stand left and
    /// right in the middle of the box, black left out.
    #[test]
    fn the_corners_come_from_the_help() {
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let frame = quagmire_data::pack::decode_png(&files["pictures/163.png"]).unwrap();
        let mut canvas = Canvas::new(frame.width, frame.height);
        for (k, p) in frame.rgba.chunks_exact(4).enumerate() {
            canvas.rgb[k] = [p[0], p[1], p[2]];
        }
        let corners = Corners::cut(&canvas).expect("the help's frame");
        // its first row: orange, yellow-orange, yellow (the robot's head)
        assert_eq!(corners.left.rgb[2], [255, 102, 0]);
        let mut c = Canvas::new(200, 150);
        panel(&mut c, Rect::new(0, 0, 200, 150));
        corners.draw(&mut c, Rect::new(0, 0, 200, 150));
        // 43 high in the middle of 150: from row 53; 6 in from the left
        assert_eq!(c.rgb[53 * 200 + 6 + 2], [255, 102, 0], "the left one's head");
        assert_eq!(c.rgb[53 * 200 + 6], NAVY, "its black is not drawn");
        assert_eq!(c.rgb[52 * 200 + 8], NAVY, "nothing above it");
    }
}
