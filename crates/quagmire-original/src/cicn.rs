//! Colour icons (`cicn`; Inside Macintosh: Imaging With QuickDraw, "Color
//! Icon Resource"): a PixMap (50 bytes), the mask's BitMap (14), the 1-bit
//! icon's BitMap (14), 4 bytes of handle, then the mask's bits, the 1-bit
//! icon's bits, the colour table and the pixels. `PlotCIcon` draws the
//! pixels where the mask's bit is set (Sammy's notes: `cicn` 130, 131).

use crate::bytes::be16;

/// The icon as RGB and its mask (true: drawn).
pub struct Icon {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<[u8; 3]>,
    pub mask: Vec<bool>,
}

#[derive(Debug, thiserror::Error)]
#[error("cicn: {0}")]
pub struct Error(String);

pub fn decode(d: &[u8]) -> Result<Icon, Error> {
    const PIXMAP: usize = 50;
    const BITMAP: usize = 14;
    const HEADER: usize = PIXMAP + 2 * BITMAP + 4;
    if d.len() < HEADER {
        return Err(Error("too short".into()));
    }
    let pix_row_bytes = (be16(d, 4) & 0x3fff) as usize;
    let (top, left, bottom, right) = (be16(d, 6) as i16, be16(d, 8) as i16, be16(d, 10) as i16, be16(d, 12) as i16);
    let (width, height) = ((right - left).max(0) as usize, (bottom - top).max(0) as usize);
    let depth = be16(d, 32) as usize;
    if ![1, 2, 4, 8].contains(&depth) {
        return Err(Error(format!("pixel size {depth}")));
    }
    let mask_row_bytes = be16(d, PIXMAP + 4) as usize;
    let icon_row_bytes = be16(d, PIXMAP + BITMAP + 4) as usize;
    let mask_at = HEADER;
    let table_at = mask_at + (mask_row_bytes + icon_row_bytes) * height;
    if table_at + 8 > d.len() {
        return Err(Error("colour table past the end".into()));
    }
    // the colour table: seed, flags, the number of entries - 1, then
    // (value, r, g, b) each; with flag 0x8000 the entries' order is the index
    let flags = be16(d, table_at + 4);
    let entries = be16(d, table_at + 6) as usize + 1;
    let mut palette = vec![[0u8; 3]; 256];
    for k in 0..entries {
        let e = table_at + 8 + k * 8;
        if e + 8 > d.len() {
            return Err(Error("colour table past the end".into()));
        }
        let index = if flags & 0x8000 != 0 { k } else { be16(d, e) as usize & 0xff };
        palette[index] = [d[e + 2], d[e + 4], d[e + 6]];
    }
    let pixels_at = table_at + 8 + entries * 8;
    if pixels_at + pix_row_bytes * height > d.len() {
        return Err(Error("pixels past the end".into()));
    }
    let mut rgb = Vec::with_capacity(width * height);
    let mut mask = Vec::with_capacity(width * height);
    for y in 0..height {
        let pixel_row = &d[pixels_at + y * pix_row_bytes..][..pix_row_bytes];
        let mask_row = &d[mask_at + y * mask_row_bytes..][..mask_row_bytes];
        for x in 0..width {
            let bit = x * depth;
            let value = (pixel_row[bit >> 3] >> (8 - depth - (bit & 7))) & ((1u16 << depth) - 1) as u8;
            rgb.push(palette[value as usize]);
            mask.push(mask_row[x >> 3] & (0x80 >> (x & 7)) != 0);
        }
    }
    Ok(Icon { width, height, rgb, mask })
}
