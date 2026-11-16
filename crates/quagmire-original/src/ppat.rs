//! Colour pixel patterns (`ppat`): a PixPat record (patType 1 = full
//! colour, offsets of the PixMap and the pixel data, an 8 x 8 1-bit
//! fallback), the PixMap of one tile (pmTable = offset of its colour table
//! in the resource), unpacked pixels. patType 3 (not in Inside Macintosh;
//! 32-Bit QuickDraw, Sammy the Cyclebot's backgrounds) has direct colours
//! instead: 16- or 32-bit pixels, no table. Port of `ouro-tools/re/ppat.py`.

use crate::bytes::{be16, be32};

/// One tile of the pattern, as RGB.
pub struct Pattern {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<[u8; 3]>,
}

#[derive(Debug, thiserror::Error)]
#[error("ppat: {0}")]
pub struct Error(String);

pub fn decode(d: &[u8]) -> Result<Pattern, Error> {
    if d.len() < 0x1c {
        return Err(Error("too short".into()));
    }
    let pat_type = be16(d, 0);
    if pat_type == 0 {
        let rgb = (0..64).map(|i| if (d[0x14 + i / 8] >> (7 - i % 8)) & 1 != 0 { [0, 0, 0] } else { [255, 255, 255] }).collect();
        return Ok(Pattern { width: 8, height: 8, rgb });
    }
    if pat_type != 1 && pat_type != 3 {
        return Err(Error(format!("patType {pat_type}")));
    }
    let (pmap, pdata) = (be32(d, 2) as usize, be32(d, 6) as usize);
    let row_bytes = (be16(d, pmap + 4) & 0x3fff) as usize;
    let (top, left, bottom, right) = (be16(d, pmap + 6) as i16, be16(d, pmap + 8) as i16, be16(d, pmap + 10) as i16, be16(d, pmap + 12) as i16);
    let depth = be16(d, pmap + 32) as usize;
    if pat_type == 3 {
        return direct(d, pdata, row_bytes, (right - left) as usize, (bottom - top) as usize, depth);
    }
    if ![1, 2, 4, 8].contains(&depth) {
        return Err(Error(format!("pixel size {depth}")));
    }
    let ct = be32(d, pmap + 42) as usize;
    let flags = be16(d, ct + 4);
    let size = be16(d, ct + 6) as usize;
    let mut pal = vec![[0u8; 3]; 256];
    for k in 0..=size {
        let e = ct + 8 + k * 8;
        let idx = if flags & 0x8000 != 0 { k } else { be16(d, e) as usize & 0xff };
        pal[idx] = [d[e + 2], d[e + 4], d[e + 6]];
    }
    let (w, h) = ((right - left) as usize, (bottom - top) as usize);
    let mut rgb = Vec::with_capacity(w * h);
    for y in 0..h {
        let line = &d[pdata + y * row_bytes..pdata + (y + 1) * row_bytes];
        for x in 0..w {
            let bit = x * depth;
            let v = (line[bit >> 3] >> (8 - depth - (bit & 7))) & ((1u16 << depth) - 1) as u8;
            rgb.push(pal[v as usize]);
        }
    }
    Ok(Pattern { width: w, height: h, rgb })
}

/// patType 3: direct pixels - 16 bits x RRRRR GGGGG BBBBB (each channel
/// widened as QuickDraw does, its top bits repeated) or 32 bits x R G B.
fn direct(d: &[u8], pdata: usize, row_bytes: usize, w: usize, h: usize, depth: usize) -> Result<Pattern, Error> {
    if depth != 16 && depth != 32 {
        return Err(Error(format!("direct pattern of {depth} bits")));
    }
    if pdata + h * row_bytes > d.len() {
        return Err(Error("pixels past the end".into()));
    }
    let widen = |c: u16| ((c << 3) | (c >> 2)) as u8;
    let mut rgb = Vec::with_capacity(w * h);
    for y in 0..h {
        let line = &d[pdata + y * row_bytes..pdata + (y + 1) * row_bytes];
        for x in 0..w {
            rgb.push(if depth == 16 {
                let v = be16(line, 2 * x);
                [widen((v >> 10) & 31), widen((v >> 5) & 31), widen(v & 31)]
            } else {
                [line[4 * x + 1], line[4 * x + 2], line[4 * x + 3]]
            });
        }
    }
    Ok(Pattern { width: w, height: h, rgb })
}
