//! QuickDraw pictures (PICT version 1 and 2), drawn as `DrawPicture`
//! would draw them into an 8-bit offscreen: every bitmap opcode
//! (BitsRect/BitsRgn/PackBitsRect/PackBitsRgn) with a 1-bit BitMap or an
//! indexed PixMap of 1, 2, 4 or 8 bits, its mask region and the clip
//! region applied pixel by pixel, transfer modes srcCopy, srcOr, srcXor,
//! srcBic and transparent. Port of `ouro-tools/re/pict.py` (`render`).
//! Text, lines, shapes and DirectBits are not drawn (they are listed in
//! `notes`); Quagmire's pictures have none.

use std::collections::HashSet;

use crate::bytes::{be16, be32};

/// A picture drawn into its frame (white first), as RGB.
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<[u8; 3]>,
    /// What was not drawn exactly.
    pub notes: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("PICT: {0}")]
    Bad(String),
}

#[derive(Clone, Copy)]
struct Rect {
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
}

fn rect(p: &[u8], o: usize) -> Rect {
    Rect { top: be16(p, o) as i16 as i32, left: be16(p, o + 2) as i16 as i32, bottom: be16(p, o + 4) as i16 as i32, right: be16(p, o + 6) as i16 as i32 }
}

/// A region: its bbox and, unless rectangular, the pixels inside.
struct Region {
    bbox: Rect,
    inside: Option<HashSet<(i32, i32)>>,
}

impl Region {
    fn contains(&self, x: i32, y: i32) -> bool {
        let b = self.bbox;
        b.top <= y && y < b.bottom && b.left <= x && x < b.right && self.inside.as_ref().is_none_or(|s| s.contains(&(x, y)))
    }
}

/// A region at `o`: (region, its size). Lines are `y, x x ... 0x7FFF`
/// inversion points ending with 0x7FFF; a line's inside spans are the XOR
/// of all inversion points so far, paired.
fn region(p: &[u8], o: usize) -> (Region, usize) {
    let size = be16(p, o) as usize;
    let bbox = rect(p, o + 2);
    if size <= 10 {
        return (Region { bbox, inside: None }, size);
    }
    let mut inside = HashSet::new();
    let mut xs: Vec<i32> = Vec::new();
    let mut q = o + 10;
    let end = o + size;
    let mut prev_y: Option<i32> = None;
    while q + 2 <= end {
        let y = be16(p, q) as i16 as i32;
        q += 2;
        if y == 0x7fff {
            break;
        }
        if let Some(py) = prev_y {
            let mut on = xs.clone();
            on.sort();
            for yy in py..y {
                for pair in on.chunks(2) {
                    if let [a, b] = pair {
                        for x in *a..*b {
                            inside.insert((x, yy));
                        }
                    }
                }
            }
        }
        loop {
            let x = be16(p, q) as i16 as i32;
            q += 2;
            if x == 0x7fff {
                break;
            }
            if let Some(i) = xs.iter().position(|&v| v == x) {
                xs.remove(i);
            } else {
                xs.push(x);
            }
        }
        prev_y = Some(y);
    }
    (Region { bbox, inside: Some(inside) }, size)
}

/// PackBits (`UnpackBits`).
pub fn unpack_bits(src: &[u8], len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    let mut i = 0;
    while out.len() < len && i < src.len() {
        let n = src[i] as i8;
        i += 1;
        if n >= 0 {
            let k = n as usize + 1;
            out.extend_from_slice(&src[i..(i + k).min(src.len())]);
            i += k;
        } else if n != -128 {
            out.extend(std::iter::repeat_n(src[i], (1 - n as isize) as usize));
            i += 1;
        }
    }
    out.resize(len, 0);
    out
}

struct Bits {
    bounds: Rect,
    depth: usize,
    palette: Vec<[u8; 3]>,
    src: Rect,
    dst: Rect,
    mode: u16,
    mask: Option<Region>,
    rows: Vec<Vec<u8>>,
}

impl Bits {
    fn pixel(&self, row: &[u8], x: i32) -> usize {
        let bit = x as usize * self.depth;
        let byte = row.get(bit >> 3).copied().unwrap_or(0);
        ((byte >> (8 - self.depth - (bit & 7))) & ((1 << self.depth) - 1) as u8) as usize
    }
}

fn bits_op(p: &[u8], mut o: usize, op: u16) -> Result<(Bits, usize), Error> {
    let rb = be16(p, o);
    let (row_bytes, bounds, pack_type, depth, palette);
    if rb & 0x8000 != 0 {
        let pm = o;
        row_bytes = (rb & 0x3fff) as usize;
        bounds = rect(p, pm + 2);
        pack_type = be16(p, pm + 12);
        depth = be16(p, pm + 28) as usize;
        if ![1, 2, 4, 8].contains(&depth) {
            return Err(Error::Bad(format!("pixel size {depth}")));
        }
        let ct = pm + 46;
        let flags = be16(p, ct + 4);
        let size = be16(p, ct + 6) as usize;
        let mut pal = vec![[0u8; 3]; 1 << depth];
        for k in 0..=size {
            let e = ct + 8 + k * 8;
            let idx = if flags & 0x8000 != 0 { k } else { be16(p, e) as usize };
            if idx < pal.len() {
                pal[idx] = [p[e + 2], p[e + 4], p[e + 6]];
            }
        }
        palette = pal;
        o = ct + 8 + (size + 1) * 8;
    } else {
        row_bytes = rb as usize;
        bounds = rect(p, o + 2);
        pack_type = 0;
        depth = 1;
        palette = vec![[255, 255, 255], [0, 0, 0]];
        o += 10;
    }
    let src = rect(p, o);
    let dst = rect(p, o + 8);
    let mode = be16(p, o + 16);
    o += 18;
    let mut mask = None;
    if op == 0x91 || op == 0x99 {
        let (r, size) = region(p, o);
        mask = Some(r);
        o += size;
    }
    let height = (bounds.bottom - bounds.top).max(0) as usize;
    let packed = (op == 0x98 || op == 0x99) && row_bytes >= 8 && pack_type != 1;
    let mut rows = Vec::with_capacity(height);
    for _ in 0..height {
        if packed {
            let count = if row_bytes > 250 {
                let c = be16(p, o) as usize;
                o += 2;
                c
            } else {
                let c = p[o] as usize;
                o += 1;
                c
            };
            rows.push(unpack_bits(&p[o..(o + count).min(p.len())], row_bytes));
            o += count;
        } else {
            rows.push(p[o..o + row_bytes].to_vec());
            o += row_bytes;
        }
    }
    Ok((Bits { bounds, depth, palette, src, dst, mode, mask, rows }, o))
}

/// Data lengths of the fixed-size opcodes (version 2 numbering; v1 the same below 0x100).
fn fixed(op: u16) -> Option<usize> {
    Some(match op {
        0x00 | 0x17..=0x19 | 0x1c | 0x1e => 0,
        0x04 => 1,
        0x03 | 0x05 | 0x08 | 0x0d | 0x15 | 0x16 | 0x23 | 0xa0 => 2,
        0x06 | 0x07 | 0x0b | 0x0c | 0x0e | 0x0f | 0x21 => 4,
        0x1a | 0x1b | 0x1d | 0x1f | 0x22 => 6,
        0x02 | 0x09 | 0x0a | 0x10 | 0x20 => 8,
        _ => return None,
    })
}

/// Draw the picture.
pub fn render(p: &[u8]) -> Result<Picture, Error> {
    render_with(p, true)
}

/// `render` with the bits' mask regions left out (`masks` false): what
/// the picture would show without them (PICT 133's row 9, BUGS.md).
pub fn render_with(p: &[u8], masks: bool) -> Result<Picture, Error> {
    if p.len() < 12 {
        return Err(Error::Bad("too short".into()));
    }
    let frame = rect(p, 2);
    let (w, h) = ((frame.right - frame.left) as usize, (frame.bottom - frame.top) as usize);
    let mut canvas = vec![[255u8; 3]; w * h];
    let mut notes: Vec<String> = Vec::new();
    let mut clip: Option<Region> = None;
    let v2 = be16(p, 10) == 0x0011;
    let mut o = 10;
    loop {
        if o >= p.len() {
            break;
        }
        let op;
        if v2 {
            o += o & 1;
            op = be16(p, o);
            o += 2;
        } else {
            op = p[o] as u16;
            o += 1;
        }
        let start = o;
        match op {
            0xff => break,
            0x11 => o += if v2 { 2 } else { 1 },
            0x01 => {
                let (r, size) = region(p, o);
                clip = Some(r);
                o += size;
            }
            0x70..=0x77 | 0x80..=0x87 => o += be16(p, o) as usize,
            0x90 | 0x91 | 0x98 | 0x99 => {
                let (b, next) = bits_op(p, o, op)?;
                o = next;
                draw(&b, frame, w, h, &clip, masks, &mut canvas, &mut notes);
            }
            0x9a | 0x9b => return Err(Error::Bad("DirectBits not supported".into())),
            0x12..=0x14 => return Err(Error::Bad("PixPat opcodes not supported".into())),
            0x28 => o += 4 + 1 + p[o + 4] as usize,
            0x29 | 0x2a => o += 2 + p[o + 1] as usize,
            0x2b => o += 3 + p[o + 2] as usize,
            0x24..=0x2f | 0x92..=0x97 | 0x9c..=0x9f | 0xa2..=0xaf => o += 2 + be16(p, o) as usize,
            0x30..=0x37 | 0x40..=0x47 | 0x50..=0x57 => {
                o += 8;
                notes.push(format!("opcode {op:#x} not drawn"));
            }
            0x38..=0x3f | 0x48..=0x4f | 0x58..=0x5f | 0x78..=0x7f | 0x88..=0x8f | 0xb0..=0xcf | 0x8000..=0x80ff => {}
            0x60..=0x67 => o += 12,
            0x68..=0x6f => o += 4,
            0xa1 => o += 4 + be16(p, o + 2) as usize,
            0xd0..=0xfe | 0x8100..=0xffff => o += 4 + be32(p, o) as usize,
            0x0100..=0x7fff => o += (op >> 8) as usize * 2,
            _ => match fixed(op) {
                Some(n) => o += n,
                None => return Err(Error::Bad(format!("unknown opcode {op:#x} at {start}"))),
            },
        }
        if matches!(op, 0x20..=0x23 | 0x28..=0x2b) {
            notes.push(format!("opcode {op:#x} not drawn"));
        }
    }
    notes.sort();
    notes.dedup();
    Ok(Picture { width: w, height: h, rgb: canvas, notes })
}

#[allow(clippy::too_many_arguments)]
fn draw(b: &Bits, frame: Rect, w: usize, h: usize, clip: &Option<Region>, masks: bool, canvas: &mut [[u8; 3]], notes: &mut Vec<String>) {
    let mode = b.mode & !64;
    if ![0, 1, 2, 3, 36].contains(&mode) {
        notes.push(format!("mode {mode} drawn as srcCopy"));
    }
    let (sw, sh) = (b.src.right - b.src.left, b.src.bottom - b.src.top);
    let (dw, dh) = (b.dst.right - b.dst.left, b.dst.bottom - b.dst.top);
    if (sw, sh) != (dw, dh) {
        notes.push(format!("scaled {sw}x{sh} -> {dw}x{dh}"));
    }
    if dw <= 0 || dh <= 0 {
        return;
    }
    for y in 0..dh {
        let cy = b.dst.top + y - frame.top;
        if cy < 0 || cy >= h as i32 {
            continue;
        }
        let Some(row) = b.rows.get((b.src.top + y * sh / dh - b.bounds.top) as usize) else { continue };
        for x in 0..dw {
            let cx = b.dst.left + x - frame.left;
            if cx < 0 || cx >= w as i32 {
                continue;
            }
            let (px, py) = (b.dst.left + x, b.dst.top + y);
            if (masks && b.mask.as_ref().is_some_and(|m| !m.contains(px, py))) || clip.as_ref().is_some_and(|c| !c.contains(px, py)) {
                continue;
            }
            let v = b.pixel(row, b.src.left + x * sw / dw - b.bounds.left);
            let c = b.palette[v];
            let at = cy as usize * w + cx as usize;
            if b.depth == 1 && matches!(mode, 1..=3) {
                if v == 0 {
                    continue;
                }
                canvas[at] = match mode {
                    1 => [0, 0, 0],
                    3 => [255, 255, 255],
                    _ => canvas[at].map(|k| 255 - k),
                };
                continue;
            }
            if mode == 36 && c == [255, 255, 255] {
                continue;
            }
            canvas[at] = c;
        }
    }
}
