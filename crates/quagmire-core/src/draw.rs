//! Drawing a level's still parts (seg2:0x5f2): what the original
//! CopyMasks into the level's offscreen after building it, in its order.
//! The core only lists the copies ([`Blit`]); the frontend executes them.
//!
//! seg2:0x5f2 also changes game state: a rocket launcher's rect becomes
//! the start rect of its rocket after it is drawn - [`still_parts`] does
//! that too.

use crate::level::Level;
use crate::rect::Rect;

/// The sheet the teleporter domes (and the `-0x8a2` objects) come from.
pub const SMALL_ITEMS: i16 = 132;

/// The sprite sheet (PICT id) of each enemy kind 1..14 (seg2:0x1bc0).
pub const ENEMY_SHEETS: [i16; 15] = [0, 135, 139, 144, 146, 148, 152, 154, 158, 160, 162, 166, 168, 176, 178];

/// One CopyMask: from `sheet` (a PICT id; its mask is the sheet's alpha),
/// the `src` rect (also the mask rect) to `dst` in the level picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Blit {
    pub sheet: i16,
    pub src: Rect,
    pub dst: Rect,
}

/// seg2:0x5f2 without the name box (text, drawn by seg2:0x428): rocket
/// launchers, items, ladders, platforms, walls, teleporter domes. The
/// `-0x8a2` objects are not drawn (they are not in use after a build).
pub fn still_parts(level: &mut Level) -> Vec<Blit> {
    let set = level.world.set;
    let mut out = Vec::new();
    // `-0xe86`: the source rect variable; it keeps its value between parts
    let mut src = Rect::default();

    for e in &mut level.enemies[1..=7] {
        if e.kind != 2 || !e.active {
            continue;
        }
        let s = if e.flag != 0 { Rect::set(0, 0, 50, 24) } else { Rect::set(0, 29, 50, 53) };
        out.push(Blit { sheet: ENEMY_SHEETS[2], src: s, dst: e.rect });
        let r = e.rect;
        e.rect = if e.flag != 0 {
            Rect::set(r.left - 23, r.top - 15, r.left + 3, r.bottom - 11)
        } else {
            Rect::set(r.right - 3, r.top - 15, r.right + 23, r.bottom - 11)
        };
        e.old_rect = e.rect;
    }

    for it in &level.items[1..=6] {
        if !it.active {
            continue;
        }
        match it.kind {
            1 | 6 | 7 | 8 => src = Rect::set(107, 0, 112, 14),
            2 | 9 | 10 | 11 => src = Rect::set(113, 0, 118, 14),
            3 => src = Rect::set(107, 14, 117, 20),
            4 => src = Rect::set(107, 21, 117, 26),
            5 => src = Rect::set(107, 26, 117, 29),
            _ => {}
        }
        out.push(Blit { sheet: set, src, dst: it.rect });
    }

    for l in &level.ladders[1..=10] {
        if !l.active {
            continue;
        }
        let y = |i: i16| level.platforms[i as usize].y;
        let top = y(l.from) + 1;
        let bottom = y(l.to);
        src = Rect::set(0, 24, 18, 32);
        let n = (bottom - top) / 8;
        let mut k = 1;
        while k <= n {
            out.push(Blit { sheet: set, src, dst: Rect::set(l.x, (k - 1) * 8 + top, l.x + 18, k * 8 + top) });
            if k == n {
                let h = y(l.to) - (y(l.from) + 1 + k * 8);
                src = Rect::set(0, 24, 18, h + 24);
                out.push(Blit { sheet: set, src, dst: Rect::set(l.x, k * 8 + top, l.x + 18, k * 8 + top + h) });
            }
            k += 1;
        }
    }

    for p in &level.platforms[1..=10] {
        if !p.active {
            continue;
        }
        let red = p.kind != 0;
        src = if red { Rect::set(0, 0, 29, 8) } else { Rect::set(29, 0, 58, 8) };
        out.push(Blit { sheet: set, src, dst: Rect::set(p.x1, p.y, p.x1 + 29, p.y + 8) });
        src = if red { Rect::set(0, 8, 29, 16) } else { Rect::set(29, 8, 58, 16) };
        out.push(Blit { sheet: set, src, dst: Rect::set(p.x2 - 29, p.y, p.x2, p.y + 8) });
        src = if red { Rect::set(0, 16, 29, 24) } else { Rect::set(29, 16, 58, 24) };
        let span = (p.x2 - 29) - (p.x1 + 29);
        let n = span / 29;
        for k in 1..=n {
            out.push(Blit { sheet: set, src, dst: Rect::set(29 * k + p.x1, p.y, p.x1 + 29 + 29 * k, p.y + 8) });
        }
        if span % 29 != 0 {
            let dst = Rect::set(29 * n + p.x1 + 29, p.y, p.x2 - 29, p.y + 8);
            let w = (p.x2 - 29) - (29 * n + p.x1 + 29);
            let part = Rect::set(src.left, src.top, src.left + w, src.bottom);
            out.push(Blit { sheet: set, src: part, dst });
        }
    }

    for w in &level.walls[1..=10] {
        if !w.active {
            continue;
        }
        let a = w.kind != 0;
        src = if a { Rect::set(58, 0, 66, 29) } else { Rect::set(82, 0, 90, 29) };
        out.push(Blit { sheet: set, src, dst: Rect::set(w.x, w.y1, w.x + 8, w.y1 + 29) });
        src = if a { Rect::set(74, 0, 82, 29) } else { Rect::set(98, 0, 106, 29) };
        out.push(Blit { sheet: set, src, dst: Rect::set(w.x, w.y2 - 29, w.x + 8, w.y2) });
        src = if a { Rect::set(66, 0, 74, 29) } else { Rect::set(90, 0, 98, 29) };
        let span = (w.y2 - 29) - (w.y1 + 29);
        let n = span / 29;
        for k in 1..=n {
            out.push(Blit { sheet: set, src, dst: Rect::set(w.x, 29 * k + w.y1, w.x + 8, 29 * k + w.y1 + 29) });
        }
        if span % 29 != 0 {
            let dst = Rect::set(w.x, 29 * n + w.y1 + 29, w.x + 8, w.y2 - 29);
            let h = (w.y2 - 29) - (29 * n + w.y1 + 29);
            let part = Rect::set(src.left, src.top, src.right, src.top + h);
            out.push(Blit { sheet: set, src: part, dst });
        }
    }

    for t in &level.teleporters[1..=3] {
        if t.active {
            out.push(Blit { sheet: SMALL_ITEMS, src: Rect::set(0, 46, 27, 64), dst: t.rect });
        }
    }
    out
}
