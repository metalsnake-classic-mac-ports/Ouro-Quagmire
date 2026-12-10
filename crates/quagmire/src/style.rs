//! The materials Quagmire's menus are drawn in, taken from its title
//! picture (PICT 128): the QUAGMIRE letters are riveted steel on a plate of
//! blue metal. A box is that plate (lit from the top left, a rivet in each
//! corner), the chosen row and button the steel (the title's grey texture,
//! `ppat` 202 "White"), a rule a groove in the plate. The website uses the
//! same materials (`docs/site/style.css`).

use ouro_ui::Rect;

use crate::render::Canvas;

/// The blue plate: its lit and its shadowed side, its edges.
pub const PLATE: [u8; 3] = [20, 28, 138];
pub const PLATE_DARK: [u8; 3] = [7, 10, 58];
pub const PLATE_LIGHT: [u8; 3] = [56, 70, 230];
pub const PLATE_EDGE: [u8; 3] = [2, 3, 26];

/// The steel's edges, lit and in shadow (the texture between them).
const STEEL_LIGHT: [u8; 3] = [244, 244, 250];
const STEEL_DARK: [u8; 3] = [80, 80, 92];

/// A rivet, 5 x 5: copper lit from the top left (the logo's rivets).
/// 0: not drawn, 1: highlight, 2: copper, 3: its shadow, 4: the plate's
/// shadow under it.
const RIVET: [[u8; 5]; 5] = [
    [0, 2, 2, 2, 0], //
    [2, 1, 1, 2, 3],
    [2, 1, 2, 2, 3],
    [2, 2, 2, 3, 3],
    [0, 3, 3, 3, 4],
];
const RIVET_COLOURS: [[u8; 3]; 4] = [[255, 190, 140], [216, 131, 74], [106, 46, 18], [0, 0, 0]];

/// The original's pixel (x, y): its block at a scale.
fn put(c: &mut Canvas, x: i32, y: i32, colour: [u8; 3]) {
    c.dot(x, y, colour);
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

/// A rivet with its top left at (x, y).
pub fn rivet(c: &mut Canvas, x: i32, y: i32) {
    for (dy, row) in RIVET.iter().enumerate() {
        for (dx, &k) in row.iter().enumerate() {
            if k > 0 {
                put(c, x + dx as i32, y + dy as i32, RIVET_COLOURS[k as usize - 1]);
            }
        }
    }
}

/// Edges `width` pixels wide: `lit` on the top and left, `shadow` on the
/// bottom and right (raised; swap them for pressed in).
fn bevel(c: &mut Canvas, r: Rect, width: i32, lit: [u8; 3], shadow: [u8; 3]) {
    for k in 0..width {
        for x in r.left + k..r.right - k {
            put(c, x, r.top + k, lit);
            put(c, x, r.bottom - 1 - k, shadow);
        }
        for y in r.top + k..r.bottom - k {
            put(c, r.left + k, y, lit);
            put(c, r.right - 1 - k, y, shadow);
        }
    }
}

/// The blue plate: lit at the top left, darker towards the bottom right,
/// raised edges, a rivet in each corner when the plate is large enough.
pub fn plate(c: &mut Canvas, r: Rect) {
    let span = (r.width() + 2 * r.height()).max(1) as f32;
    for y in r.top..r.bottom {
        for x in r.left..r.right {
            let t = ((x - r.left) + 2 * (y - r.top)) as f32 / span;
            put(c, x, y, mix(PLATE, PLATE_DARK, t));
        }
    }
    bevel(c, r, 1, PLATE_LIGHT, PLATE_EDGE);
    bevel(c, r.inset(1), 1, mix(PLATE_LIGHT, PLATE, 0.5), mix(PLATE_EDGE, PLATE_DARK, 0.5));
    if r.width() >= 48 && r.height() >= 32 {
        // right inside the edges: clear of the lists' scroll arrows
        // (ouro-ui puts them 16 to 7 pixels left of the right edge)
        for (x, y) in [(r.left + 2, r.top + 2), (r.right - 7, r.top + 2), (r.left + 2, r.bottom - 7), (r.right - 7, r.bottom - 7)] {
            rivet(c, x, y);
        }
    }
}

/// A plain blue button: a small plate without rivets.
pub fn small_plate(c: &mut Canvas, r: Rect) {
    for y in r.top..r.bottom {
        let t = (y - r.top) as f32 / r.height().max(1) as f32;
        for x in r.left..r.right {
            put(c, x, y, mix(PLATE, PLATE_DARK, t));
        }
    }
    bevel(c, r, 1, PLATE_LIGHT, PLATE_EDGE);
}

/// Steel: the texture `steel` (at the canvas' scale, tiled from the
/// screen's origin, so bars line up), brighter at the top and darker at
/// the bottom like the lit letters, with raised edges.
pub fn steel(c: &mut Canvas, r: Rect, steel: Option<&Canvas>) {
    let k = c.scale as i32;
    for y in r.top..r.bottom {
        // the light from above: the texture as it is at the top, a
        // quarter darker at the bottom (by the original's rows)
        let t = (y - r.top) as f32 / r.height().max(1) as f32;
        let light = 1.0 - 0.25 * t;
        // the texture's own pixels in the block of each of the original's
        for py in y * k..(y + 1) * k {
            for px in r.left * k..r.right * k {
                if px < 0 || py < 0 || px as usize >= c.width || py as usize >= c.height {
                    continue;
                }
                let base = match steel {
                    Some(s) if s.width > 0 && s.height > 0 => s.rgb[(py.rem_euclid(s.height as i32) as usize) * s.width + px.rem_euclid(s.width as i32) as usize],
                    _ => [188, 188, 200],
                };
                c.rgb[py as usize * c.width + px as usize] = base.map(|v| (v as f32 * light).min(255.0) as u8);
            }
        }
    }
    bevel(c, r, 1, STEEL_LIGHT, STEEL_DARK);
}

/// A groove in the plate: a dark line with a lit one under it.
pub fn groove(c: &mut Canvas, r: Rect) {
    for x in r.left..r.right {
        for y in r.top..r.bottom {
            put(c, x, y, PLATE_EDGE);
        }
        put(c, x, r.bottom, mix(PLATE_LIGHT, PLATE, 0.4));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plate: its edges lit and shadowed, rivets in the corners, the
    /// inside darker at the bottom right than at the top left.
    #[test]
    fn a_plate_is_lit_from_the_top_left() {
        let mut c = Canvas::new(100, 60);
        plate(&mut c, Rect::new(0, 0, 100, 60));
        let at = |x: usize, y: usize| c.rgb[y * 100 + x];
        assert_eq!((at(10, 0), at(0, 30), at(99, 30), at(50, 59)), (PLATE_LIGHT, PLATE_LIGHT, PLATE_EDGE, PLATE_EDGE));
        assert_eq!(at(3, 3), RIVET_COLOURS[0], "the rivet's highlight");
        let (lit, dark) = (at(20, 12), at(80, 50));
        assert!(lit[2] > dark[2], "{lit:?} {dark:?}");
    }

    /// Steel bars tile from the screen's origin: two bars over each other
    /// show the same texture column.
    #[test]
    fn steel_tiles_from_the_origin() {
        let mut texture = Canvas::new(4, 4);
        for (k, p) in texture.rgb.iter_mut().enumerate() {
            *p = [(k % 4 * 40) as u8 + 60; 3];
        }
        let mut c = Canvas::new(20, 20);
        steel(&mut c, Rect::new(0, 0, 20, 10), Some(&texture));
        steel(&mut c, Rect::new(2, 10, 20, 20), Some(&texture));
        // x 5, rows 2 and 18: the same texture pixel (column 1, row 2),
        // the upper one lit more within its bar
        let (a, b) = (c.rgb[2 * 20 + 5], c.rgb[18 * 20 + 5]);
        assert_eq!(texture.rgb[2 * 4 + 1], [100; 3]);
        assert!(a[0] > b[0] && b[0] < 100, "{a:?} {b:?}");
    }
}
