//! Sammy the Cyclebot: drawing a level's still parts (CODE 2 0x40bc, what
//! CODE 2 0x3f7e calls after building a level). Quagmire's is
//! `draw::still_parts`; Sammy's draws more (the lock's buttons, notes,
//! wires, platforms' trap doors saved first) and the whole 640 x 480
//! screen. The core lists the QuickDraw calls in their order ([`Paint`]);
//! the frontend executes them.
//!
//! The routine also changes game state, ported here too: launchers' rects
//! become their rockets' start rects (as Quagmire's), a solved level's
//! lock is taken off (-0x1642), a wall the level no longer keeps is taken
//! out, and the rects where the backgrounds under items, trap doors and
//! the lock's wall are saved are kept for the game to put them back.

use crate::level::{Level, Title};
use crate::rect::Rect;

/// The platform sets as Sammy loads them (CODE 2 0x15ac ff.: the ports
/// -0x6be + 4 k, k 1..5). The drawing picks k by the world's set id with
/// another order (see [`set_sheet`]).
const SETS_LOADED: [i16; 6] = [0, 133, 172, 170, 174, 156];

/// The sheet (PICT id) of each enemy kind 1..25 (CODE 2 0x1666).
pub const ENEMY_SHEETS: [i16; 26] = [
    0, 135, 139, 144, 146, 148, 152, 154, 158, 160, 162, 166, 168, 176, 178, 193, 195, 197, 199, 201, 203, 205, 207, 209, 211, 214,
];

/// Small things: notes, item 13, the domes (`-0x1880`, mask 131).
pub const SMALL_ITEMS: i16 = 132;
/// Item 12 (`-0x1954`, mask 187).
pub const ITEM_12: i16 = 186;
/// The lock's buttons (`-0x194c`, mask 192).
pub const LOCK_BUTTONS: i16 = 191;
/// The wires' ends (`-0x1964`, mask 189).
pub const WIRE_ENDS: i16 = 188;

/// Where a QuickDraw call draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Port {
    /// The level's offscreen (`-0x1884`).
    Level,
    /// The window (`-0x181c`).
    Window,
}

/// The offscreens the backgrounds are saved in, before something is drawn
/// over them (so the game can put them back).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Buffer {
    /// `-0x1942`: under the items.
    Items,
    /// `-0x193e`: under the wall the lock holds.
    LockWall,
    /// `-0x193a`: under the platforms' trap doors.
    TrapDoors,
}

/// One QuickDraw call of the drawing, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Paint {
    SetPort(Port),
    /// The level's background pattern (`ppat`) into the level and the
    /// window (CODE 2 0x4060: GetPixPat, BackPixPat, EraseRect on both).
    Background(i16),
    /// CopyMask from `sheet` (mask `mask`) into the level offscreen. `src`
    /// and `mask_rect` differ only for the lock's buttons.
    Mask { sheet: i16, mask: i16, src: Rect, mask_rect: Rect, dst: Rect },
    /// CopyBits of the level offscreen's `src` into a save buffer.
    Save { buffer: Buffer, src: Rect, dst: Rect },
    /// MoveTo `from`, ForeColor `color`, LineTo `to` (h, v).
    Line { from: (i16, i16), to: (i16, i16), color: i32 },
    /// The level's name box (CODE 2 0x3e5a, text) into the current port.
    NameBox,
    /// CopyBits of the whole level offscreen into the window.
    Present,
}

/// What Sammy's drawing keeps in globals for the game.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Drawn {
    /// `-0x8c8`: the set id the level was drawn with.
    pub set: i16,
    /// `-0x2702`, `-0x26fa`, `-0x26f2`: the routine's rect variables; they
    /// keep their values between the parts and between drawings.
    pub scratch: [Rect; 3],
    /// `-0x18ee + 8 i`: where item i's background is saved (in
    /// [`Buffer::Items`]); entry 0 is where the lock's wall's is.
    pub item_saved: [Rect; 13],
    /// `-0x1886`: the items' save buffer used up to here.
    pub item_saved_end: i16,
    /// `-0x47c`: the same, copied after each item drawn - so a level
    /// without items keeps the last level's (kind 23 saves item 12's
    /// background there, CODE 7 0x622)
    #[serde(default)]
    pub items_end: i16,
    /// `-0x1956 + 24 i + 8 k`: where platform i's trap door k is saved.
    pub trap_saved: [[Rect; 4]; 11],
    /// `-0x1944`: the trap doors' save buffer used up to here.
    pub trap_saved_end: i16,
    /// `-0x160e + 8 k`: the lock's buttons on the screen.
    pub lock_buttons: [Rect; 6],
}

/// The sheet and mask of the world's platform set as the drawing picks
/// them (CODE 2 0x40c4): 133 → port 1, 172 → 2, 174 → 3, 156 → 4, 170 →
/// 5, anything else 1. Ports 3-5 hold 170, 174 and 156 (as loaded): so a
/// world of set 174 draws from sheet 170, 156 from 174 and 170 from 156.
pub fn set_sheet(set: i16) -> (i16, i16) {
    let k = match set {
        133 => 1,
        156 => 4,
        170 => 5,
        172 => 2,
        174 => 3,
        _ => 1,
    };
    (SETS_LOADED[k], SETS_LOADED[k] + 1)
}

/// CODE 2 0x40bc(port = the level's offscreen, set): the level's still
/// parts as QuickDraw calls. `level.title` must be Sammy.
pub fn still_parts(level: &mut Level) -> Vec<Paint> {
    debug_assert_eq!(level.title, Title::Sammy);
    let mut out = Vec::new();
    let set = level.world.set;
    level.drawn.set = set;
    let (set_pict, set_mask) = set_sheet(set);
    let number = level.number;
    // the routine's rect variables
    let [mut r2702, mut r26fa, mut r26f2] = level.drawn.scratch;
    let mask = |out: &mut Vec<Paint>, sheet: i16, mask: i16, src: Rect, mask_rect: Rect, dst: Rect| {
        out.push(Paint::Mask { sheet, mask, src, mask_rect, dst });
    };

    out.push(Paint::SetPort(Port::Level));
    out.push(Paint::Background(level.world.scenery));

    // rocket launchers (kind 2), as Quagmire's
    for e in &mut level.enemies[1..=7] {
        if e.kind != 2 || !e.active {
            continue;
        }
        r2702 = if e.flag != 0 { Rect::set(0, 0, 50, 24) } else { Rect::set(0, 29, 50, 53) };
        mask(&mut out, ENEMY_SHEETS[2], ENEMY_SHEETS[2] + 1, r2702, r2702, e.rect);
        let r = e.rect;
        e.rect = if e.flag != 0 {
            Rect::set(r.left - 23, r.top - 15, r.left + 3, r.bottom - 11)
        } else {
            Rect::set(r.right - 3, r.top - 15, r.right + 23, r.bottom - 11)
        };
        e.old_rect = e.rect;
    }

    // the lock's buttons: one per step, 64 above its platform; a solved
    // level shows them pressed - and its lock is off
    if level.lock.active {
        let top = level.platforms[level.lock.p163c as usize].y - 64;
        let steps = level.lock.steps_count;
        let mut k = 1;
        while k <= steps {
            let left = level.lock.p163a + (k - 1) * 14;
            r2702 = Rect::set(left, top, left + 11, top + 12);
            level.drawn.lock_buttons[k as usize] = r2702;
            let step = level.lock.steps[k as usize - 1];
            r26fa = Rect::set(0, (step - 1) * 13, 11, (step - 1) * 13 + 12);
            r26f2 = Rect::set(0, 0, 11, 12);
            mask(&mut out, LOCK_BUTTONS, LOCK_BUTTONS + 1, r26fa, r26f2, r2702);
            k += 1;
        }
        r26fa = Rect::set(0, 65, 11, 77);
        if level.kept.solved(number) {
            for k in 1..=steps {
                mask(&mut out, LOCK_BUTTONS, LOCK_BUTTONS + 1, r26fa, r26f2, level.drawn.lock_buttons[k as usize]);
            }
            level.lock.active = false;
        }
    }

    // notes: one of three pictures (any other number keeps the last rect)
    for n in &level.notes[1..=5] {
        if !n.active {
            continue;
        }
        match n.picture {
            1 => r2702 = Rect::set(28, 55, 36, 64),
            2 => r2702 = Rect::set(37, 55, 45, 64),
            3 => r2702 = Rect::set(46, 55, 54, 64),
            _ => {}
        }
        mask(&mut out, SMALL_ITEMS, SMALL_ITEMS - 1, r2702, r2702, n.rect);
    }

    // items: the background under each saved first, side by side in the
    // buffer; kinds 1-11 from the set sheet (as Quagmire's), 12 and 13 their own
    level.drawn.item_saved_end = 0;
    for i in 1..=12 {
        let it = level.items[i];
        if !it.active {
            continue;
        }
        match it.kind {
            1 | 6..=8 => r2702 = Rect::set(107, 0, 112, 14),
            2 | 9..=11 => r2702 = Rect::set(113, 0, 118, 14),
            3 => r2702 = Rect::set(107, 14, 117, 20),
            4 => r2702 = Rect::set(107, 21, 117, 26),
            5 => r2702 = Rect::set(107, 26, 117, 29),
            _ => {}
        }
        let end = level.drawn.item_saved_end;
        let width = it.rect.right.wrapping_sub(it.rect.left);
        let saved = Rect::set(end, 0, width.wrapping_add(end), it.rect.bottom.wrapping_sub(it.rect.top));
        level.drawn.item_saved_end = width.wrapping_add(end);
        level.drawn.items_end = level.drawn.item_saved_end;
        level.drawn.item_saved[i] = saved;
        out.push(Paint::Save { buffer: Buffer::Items, src: it.rect, dst: saved });
        if it.kind == 13 {
            r2702 = Rect::set(38, 32, 45, 45);
            mask(&mut out, SMALL_ITEMS, SMALL_ITEMS - 1, r2702, r2702, it.rect);
        } else if it.kind != 12 {
            mask(&mut out, set_pict, set_mask, r2702, r2702, it.rect);
        }
        if it.kind == 12 {
            r2702 = Rect::set(0, 64, 11, 73);
            mask(&mut out, ITEM_12, ITEM_12 + 1, r2702, r2702, it.rect);
        }
    }

    // ladders: 8 px pieces from the upper platform down, the last one cut
    for l in &level.ladders[1..=10] {
        if !l.active {
            continue;
        }
        let top = level.platforms[l.from as usize].y.wrapping_add(1);
        let bottom = level.platforms[l.to as usize].y;
        r2702 = Rect::set(0, 24, 18, 32);
        let count = (bottom.wrapping_sub(top) as i32 / 8) as i16;
        let mut k: i16 = 1;
        while k <= count {
            r26fa = Rect::set(l.x, (k - 1) * 8 + top, l.x + 18, k * 8 + top);
            mask(&mut out, set_pict, set_mask, r2702, r2702, r26fa);
            if k == count {
                let below = top + k * 8;
                let rest = bottom - below;
                r2702 = Rect::set(0, 24, 18, rest + 24);
                r26fa = Rect::set(l.x, k * 8 + top, l.x + 18, k * 8 + top + rest);
                mask(&mut out, set_pict, set_mask, r2702, r2702, r26fa);
            }
            k += 1;
        }
    }

    // platforms: the backgrounds under the trap doors saved, then the
    // left end, the right end, the middle pieces and the rest of one
    level.drawn.trap_saved_end = 0;
    for i in 1..=10 {
        let p = level.platforms[i];
        if !p.active {
            continue;
        }
        for (k, door) in [p.f8, p.f10, p.f12].into_iter().enumerate() {
            if door == 0 {
                continue;
            }
            r2702 = Rect::set(door - 6, p.y, door + 30 - 6, p.y + 8);
            let end = level.drawn.trap_saved_end;
            let saved = Rect::set(end, 0, end + 30, 8);
            level.drawn.trap_saved_end = end + 30;
            level.drawn.trap_saved[i][k + 1] = saved;
            out.push(Paint::Save { buffer: Buffer::TrapDoors, src: r2702, dst: saved });
        }
        let column = if p.kind != 0 { 0 } else { 29 };
        r2702 = Rect::set(column, 0, column + 29, 8);
        r26fa = Rect::set(p.x1, p.y, p.x1 + 29, p.y + 8);
        mask(&mut out, set_pict, set_mask, r2702, r2702, r26fa);
        r2702 = Rect::set(column, 8, column + 29, 16);
        r26fa = Rect::set(p.x2 - 29, p.y, p.x2, p.y + 8);
        mask(&mut out, set_pict, set_mask, r2702, r2702, r26fa);
        r2702 = Rect::set(column, 16, column + 29, 24);
        let span = ((p.x2 - 29) - (p.x1 + 29)) as i32;
        let count = (span / 29) as i16;
        for k in 1..=count {
            r26fa = Rect::set(29 * k + p.x1, p.y, p.x1 + 29 + 29 * k, p.y + 8);
            mask(&mut out, set_pict, set_mask, r2702, r2702, r26fa);
        }
        if span % 29 != 0 {
            let q = (span / 29) as i16;
            let left = 29 * q + p.x1 + 29;
            r26fa = Rect::set(left, p.y, p.x2 - 29, p.y + 8);
            let width = (p.x2 - 29) - left;
            r26f2 = Rect::set(r2702.left, r2702.top, r2702.left + width, r2702.bottom);
            mask(&mut out, set_pict, set_mask, r26f2, r26f2, r26fa);
        }
    }

    // walls: the one the lock holds saved first; then the top, the bottom,
    // the middle pieces and the rest of one. A wall the level no longer
    // keeps is taken out instead.
    for i in 1..=10 {
        let w = level.walls[i];
        if !w.active {
            continue;
        }
        if !level.kept.wall(number, i) {
            level.walls[i].active = false;
            continue;
        }
        if level.lock.active && !level.lock.mover && level.lock.target == i as i16 {
            r2702 = Rect::set(w.x, w.y1, w.x + 8, w.y2);
            let saved = Rect::set(0, 0, 8, w.y2 - w.y1);
            level.drawn.item_saved[0] = saved;
            out.push(Paint::Save { buffer: Buffer::LockWall, src: r2702, dst: saved });
        }
        let column = if w.kind != 0 { 58 } else { 82 };
        r2702 = Rect::set(column, 0, column + 8, 29);
        r26fa = Rect::set(w.x, w.y1, w.x + 8, w.y1 + 29);
        mask(&mut out, set_pict, set_mask, r2702, r2702, r26fa);
        r2702 = Rect::set(column + 16, 0, column + 24, 29);
        r26fa = Rect::set(w.x, w.y2 - 29, w.x + 8, w.y2);
        mask(&mut out, set_pict, set_mask, r2702, r2702, r26fa);
        r2702 = Rect::set(column + 8, 0, column + 16, 29);
        let span = ((w.y2 - 29) - (w.y1 + 29)) as i32;
        let count = (span / 29) as i16;
        for k in 1..=count {
            r26fa = Rect::set(w.x, 29 * k + w.y1, w.x + 8, w.y1 + 29 + 29 * k);
            mask(&mut out, set_pict, set_mask, r2702, r2702, r26fa);
        }
        if span % 29 != 0 {
            let q = (span / 29) as i16;
            let top = 29 * q + w.y1 + 29;
            r26fa = Rect::set(w.x, top, w.x + 8, w.y2 - 29);
            let height = (w.y2 - 29) - top;
            r26f2 = Rect::set(r2702.left, r2702.top, r2702.right, r2702.top + height);
            mask(&mut out, set_pict, set_mask, r26f2, r26f2, r26fa);
        }
    }

    // wires: three lines (black, the world's colour, black), an end at each side
    for w in &level.wires[1..=6] {
        if !w.active {
            continue;
        }
        out.push(Paint::SetPort(Port::Level));
        for (dy, color) in [(0, 33), (1, level.world.frame_color), (2, 33)] {
            out.push(Paint::Line { from: (w.from, w.y + dy), to: (w.to, w.y + dy), color });
        }
        r2702 = Rect::set(0, 0, 5, 6);
        r26fa = Rect::set(w.from, w.y, w.from + 3, w.y + 3);
        mask(&mut out, WIRE_ENDS, WIRE_ENDS + 1, r2702, r2702, r26fa);
        r26fa = Rect::set(w.to - 2, w.y, w.to + 1, w.y + 3);
        mask(&mut out, WIRE_ENDS, WIRE_ENDS + 1, r2702, r2702, r26fa);
    }

    out.push(Paint::SetPort(Port::Level));
    out.push(Paint::NameBox);
    out.push(Paint::SetPort(Port::Window));
    out.push(Paint::NameBox);

    // the teleporters' domes (a different one for those with the byte set)
    for t in &level.teleporters[1..=5] {
        if !t.active {
            continue;
        }
        r26fa = if t.p2 != 0 { Rect::set(30, 0, 57, 18) } else { Rect::set(0, 46, 27, 64) };
        mask(&mut out, SMALL_ITEMS, SMALL_ITEMS - 1, r26fa, r26fa, t.rect);
    }

    r2702 = Rect::set(0, 0, 640, 480);
    out.push(Paint::Present);
    level.drawn.scratch = [r2702, r26fa, r26f2];
    out
}
