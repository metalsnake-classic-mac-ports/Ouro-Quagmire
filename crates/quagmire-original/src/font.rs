//! Bitmap fonts (`FONT` / `NFNT` resources; Inside Macintosh: Text, "The
//! Bitmapped Font (NFNT) Resource"): a header, the glyphs' image (one bit
//! a pixel, `rowWords` words a row, `fRectHeight` rows), the location
//! table (each glyph's first column; one more than glyphs) and the
//! offset/width table (high byte the image's offset from the pen plus
//! `kernMax`, low byte the advance; -1: no glyph). The glyph after
//! `lastChar` is the missing symbol.
//!
//! Sammy's ending draws its text lines in "Star Trek" 18 (FONT 4626: family
//! 36 = 4608 / 128, whose resource names the family; 4626 = 36 * 128 + 18).

use std::collections::BTreeMap;

use quagmire_data::font::{BitmapFont, Glyph};
use quagmire_data::pack::Image;

use crate::bytes::{be16, be16s};
use crate::pack::Error;
use crate::resfork::Resources;

/// The font in a `FONT` / `NFNT` resource.
pub fn decode(d: &[u8], name: &str, size: i32) -> Result<BitmapFont, Error> {
    let bad = |what: &str| Error::Other(format!("font {name} {size}: {what}"));
    if d.len() < 26 {
        return Err(bad("too short"));
    }
    let first = be16(d, 2) as usize;
    let last = be16(d, 4) as usize;
    let kern_max = be16s(d, 8) as i32;
    let height = be16(d, 14) as usize;
    let (ascent, descent, leading) = (be16s(d, 18) as i32, be16s(d, 20) as i32, be16s(d, 22) as i32);
    let row_bytes = be16(d, 24) as usize * 2;
    if last < first || last > 255 {
        return Err(bad("characters out of range"));
    }
    let count = last - first + 3;
    let image_at = 26;
    let loc_at = image_at + row_bytes * height;
    let ow_at = loc_at + 2 * count;
    if d.len() < ow_at + 2 * count {
        return Err(bad("tables cut short"));
    }
    let width = be16(d, loc_at + 2 * (count - 1)) as usize;
    let mut rgba = vec![0u8; width * height * 4];
    for y in 0..height {
        for x in 0..width {
            if d[image_at + y * row_bytes + x / 8] >> (7 - x % 8) & 1 == 1 {
                rgba[(y * width + x) * 4..][..4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
    }
    let mut glyphs = BTreeMap::new();
    let mut missing = None;
    // the glyphs, then the missing symbol (index count - 2)
    for k in 0..count - 1 {
        let ow = be16(d, ow_at + 2 * k);
        if ow == 0xffff {
            continue;
        }
        let (x, next) = (be16(d, loc_at + 2 * k) as usize, be16(d, loc_at + 2 * k + 2) as usize);
        if next < x || next > width {
            return Err(bad("location table out of order"));
        }
        let g = Glyph { x, width: next - x, left: kern_max + (ow >> 8) as i32, advance: (ow & 0xff) as i32 };
        if k == count - 2 {
            missing = Some(g);
        } else {
            glyphs.insert((first + k) as u8, g);
        }
    }
    let image = Image { width, height, rgba };
    Ok(BitmapFont { name: name.to_string(), size, ascent, descent, leading, glyphs, missing, image })
}

/// A font of the application by family and size: its family's name from
/// the `FONT` resource `family * 128` (size 0).
pub fn of_application(res: &Resources, family: i16, size: i16) -> Result<BitmapFont, Error> {
    let name = res.name(b"FONT", family * 128).unwrap_or_default();
    decode(res.get(b"FONT", family * 128 + size)?, &name, size as i32)
}
