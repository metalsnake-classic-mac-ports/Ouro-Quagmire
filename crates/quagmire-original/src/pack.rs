//! Builds the data pack from the original's resources (see
//! `quagmire_data::pack` for the contents).

use std::collections::BTreeMap;

use quagmire_core::rect::Rect;
use quagmire_data::frames::Frames;
use quagmire_data::pack::{FORMAT, Image, encode_png, encode_wav};

use crate::bytes::be16;
use crate::resfork::Resources;
use crate::{levels, movies, pict, ppat, snd};

/// Sprite sheets and their mask pictures (NOTES.md, "Pictures": sprite N
/// has its mask in N + 1, except 132/131 and 130/150).
pub const SHEETS: [(i16, i16); 24] = [
    (130, 150), (132, 131), (133, 134), (135, 136), (137, 138), (139, 140), (142, 143), (144, 145),
    (146, 147), (148, 149), (152, 153), (154, 155), (156, 157), (158, 159), (160, 161), (162, 163),
    (164, 165), (166, 167), (168, 169), (170, 171), (172, 173), (174, 175), (176, 177), (178, 179),
];

/// Opaque pictures: screens, status bar, keys dialog, logos.
pub const PICTURES: [i16; 11] = [128, 129, 141, 151, 180, 181, 182, 183, 184, 185, 190];

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Res(#[from] crate::resfork::Error),
    #[error(transparent)]
    Pict(#[from] pict::Error),
    #[error(transparent)]
    Ppat(#[from] ppat::Error),
    #[error(transparent)]
    Levels(#[from] levels::Error),
    #[error(transparent)]
    Movies(#[from] movies::Error),
    #[error("{0}")]
    Other(String),
}

/// The screen palette: `clut` 128 (the standard 8-bit Mac palette).
pub fn screen_palette(res: &Resources) -> Result<Vec<[u8; 3]>, Error> {
    let d = res.get(b"clut", 128)?;
    let n = be16(d, 6) as usize + 1;
    Ok((0..n).map(|k| [d[8 + k * 8 + 2], d[8 + k * 8 + 4], d[8 + k * 8 + 6]]).collect())
}

/// A colour as the 8-bit screen shows it: itself if in the palette, else
/// the nearest palette entry (seen for one colour: QuickDraw drew the
/// yellow 252/243/5 of PICT 142 as 255/255/0 - NOTES.md).
pub fn on_screen(c: [u8; 3], pal: &[[u8; 3]]) -> [u8; 3] {
    if pal.contains(&c) {
        return c;
    }
    *pal.iter()
        .min_by_key(|p| (0..3).map(|i| (p[i] as i32 - c[i] as i32).pow(2)).sum::<i32>())
        .unwrap()
}

fn image(w: usize, h: usize, rgb: &[[u8; 3]], alpha: impl Fn(usize) -> u8) -> Image {
    let rgba = rgb.iter().enumerate().flat_map(|(i, c)| [c[0], c[1], c[2], alpha(i)]).collect();
    Image { width: w, height: h, rgba }
}

/// PICT 133 (the platform set of levels 1-11): its region leaves out row
/// 9, columns 0-27, the yellow top edge of the red platforms' right end;
/// `sheets/133-fixed.png` has it drawn. It also leaves out row 17, columns
/// 0-57 (the middle pieces' top edge) and 7 px of an item (rows 18-19,
/// columns 109-112): `sheets/133-full.png` has every pixel the region
/// leaves out drawn.
const EDGE_SHEET: i16 = 133;
const EDGE_ROW: usize = 9;
const EDGE_COLUMNS: std::ops::Range<usize> = 0..28;

/// The part `r` of `img`.
pub fn crop(img: &Image, r: Rect) -> Image {
    let (w, h) = ((r.right - r.left) as usize, (r.bottom - r.top) as usize);
    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in r.top as usize..r.bottom as usize {
        let o = (y * img.width + r.left as usize) * 4;
        rgba.extend_from_slice(&img.rgba[o..o + w * 4]);
    }
    Image { width: w, height: h, rgba }
}

pub fn build(res: &Resources) -> Result<BTreeMap<String, Vec<u8>>, Error> {
    let mut files = BTreeMap::new();
    files.insert("pack.txt".to_string(), format!("{FORMAT}\n").into_bytes());
    let code5 = res.get(b"CODE", 5)?;
    let scripts = levels::extract(&code5[4..])?;
    files.insert("levels.txt".to_string(), quagmire_data::levels::write(&scripts).into_bytes());
    let code4 = res.get(b"CODE", 4)?;
    let movies = movies::extract(&code4[4..], res.get(b"CODE", 0)?)?;
    files.insert("movies.txt".to_string(), quagmire_data::movies::write(&movies).into_bytes());
    let pal = screen_palette(res)?;
    // the sheets as the frames are cut from them (133: every pixel drawn)
    let mut cut_from: BTreeMap<i16, Image> = BTreeMap::new();
    for (sheet, mask) in SHEETS {
        let s = pict::render(res.get(b"PICT", sheet)?)?;
        let m = pict::render(res.get(b"PICT", mask)?)?;
        if (s.width, s.height) != (m.width, m.height) {
            return Err(Error::Other(format!("PICT {sheet} and its mask {mask} differ in size")));
        }
        let rgb: Vec<[u8; 3]> = s.rgb.iter().map(|&c| on_screen(c, &pal)).collect();
        let img = image(s.width, s.height, &rgb, |i| if m.rgb[i] == [0, 0, 0] { 255 } else { 0 });
        files.insert(format!("sheets/{sheet}.png"), encode_png(&img, true));
        cut_from.insert(sheet, img);
        if sheet == EDGE_SHEET {
            // the platform-edge option: the row the region leaves out,
            // drawn (BUGS.md, "A white line on the right end")
            let full = pict::render_with(res.get(b"PICT", sheet)?, false)?;
            let mut fixed = rgb.clone();
            for x in EDGE_COLUMNS {
                let i = EDGE_ROW * s.width + x;
                fixed[i] = on_screen(full.rgb[i], &pal);
            }
            let img = image(s.width, s.height, &fixed, |i| if m.rgb[i] == [0, 0, 0] { 255 } else { 0 });
            files.insert(format!("sheets/{sheet}-fixed.png"), encode_png(&img, true));
            let all: Vec<[u8; 3]> = full.rgb.iter().map(|&c| on_screen(c, &pal)).collect();
            let img = image(s.width, s.height, &all, |i| if m.rgb[i] == [0, 0, 0] { 255 } else { 0 });
            files.insert(format!("sheets/{sheet}-full.png"), encode_png(&img, true));
            cut_from.insert(sheet, img);
        }
    }
    for f in Frames::list().frames {
        let sheet = cut_from.get(&f.sheet).ok_or_else(|| Error::Other(format!("{}: sheet {} not in the pack", f.path(), f.sheet)))?;
        files.insert(f.path(), encode_png(&crop(sheet, f.rect), true));
    }
    for id in PICTURES {
        let p = pict::render(res.get(b"PICT", id)?)?;
        let rgb: Vec<[u8; 3]> = p.rgb.iter().map(|&c| on_screen(c, &pal)).collect();
        files.insert(format!("pictures/{id}.png"), encode_png(&image(p.width, p.height, &rgb, |_| 255), false));
    }
    for id in res.ids(b"ppat") {
        let p = ppat::decode(res.get(b"ppat", id)?)?;
        files.insert(format!("patterns/{id}.png"), encode_png(&image(p.width, p.height, &p.rgb, |_| 255), false));
    }
    for id in res.ids(b"snd ") {
        let s = snd::decode(res.get(b"snd ", id)?).ok_or_else(|| Error::Other(format!("snd {id}: not a sampled sound")))?;
        files.insert(format!("sounds/{id}.wav"), encode_wav(s.rate, &s.samples));
    }
    Ok(files)
}

/// The marker of a Sammy the Cyclebot pack (CelluSoft, 1994: Quagmire's
/// sequel, the same engine): the second line of `pack.txt`.
pub const SAMMY_MARK: &str = "game Sammy the Cyclebot";

/// Sammy's pack: `pack.txt` (the format and [`SAMMY_MARK`]), `levels.txt`
/// (Sammy's script format), every picture (resource type `tPIC`: PICT v2
/// under another type) opaque in the screen's colours - sheets and masks
/// alike, since Sammy's CopyMasks pair them by more than one rule (the
/// lock's buttons, 191, have one small mask, 192) and the frontend applies
/// the mask picture as the original does -, the patterns, the sounds.
/// `frames/GROUP/NAME.png` (every frame of the sprite sheets on its own,
/// its mask as alpha: `quagmire_data::frames::SAMMY_LIST`), `texts/ending.txt`
/// (the ending's lines) and `fonts/star-trek-18.png` / `.txt` (their font,
/// see `quagmire_data::font`), `texts/notes.txt` (the notes' pages:
/// [`crate::sammy_texts::notes_file`]) with `fonts/star-trek-12` and
/// `icons/ID.png` (the pages' colour icons, the mask as alpha).
pub fn build_sammy(res: &Resources) -> Result<BTreeMap<String, Vec<u8>>, Error> {
    let mut files = BTreeMap::new();
    files.insert("pack.txt".to_string(), format!("{FORMAT}\n{SAMMY_MARK}\n").into_bytes());
    let code = |n: i16| res.get(b"CODE", n).map(|c| c.to_vec());
    let (code0, code4, code5) = (code(0)?, code(4)?, code(5)?);
    let scripts = crate::sammy_levels::extract(&code0, &code4[4..], &code5[4..]).map_err(|e| Error::Other(e.to_string()))?;
    files.insert("levels.txt".to_string(), quagmire_data::levels::write(&scripts).into_bytes());
    let pal = screen_palette(res)?;
    let mut pictures = BTreeMap::new();
    for id in res.ids(b"tPIC") {
        let p = pict::render(res.get(b"tPIC", id)?)?;
        let rgb: Vec<[u8; 3]> = p.rgb.iter().map(|&c| on_screen(c, &pal)).collect();
        let img = image(p.width, p.height, &rgb, |_| 255);
        files.insert(format!("pictures/{id}.png"), encode_png(&img, false));
        pictures.insert(id, img);
    }
    // every frame on its own, its mask (black: drawn) as alpha
    for f in Frames::sammy_list().frames {
        let sheet = pictures.get(&f.sheet).ok_or_else(|| Error::Other(format!("{}: sheet {} missing", f.path(), f.sheet)))?;
        let mut cut = crop(sheet, f.rect);
        if f.mask != 0 {
            // drawn where the mask is black; where the mask does not reach
            // (the bonus' 221 is 31 x 175, its sheet 47 x 351) nothing is
            let mask = pictures.get(&f.mask).ok_or_else(|| Error::Other(format!("{}: mask {} missing", f.path(), f.mask)))?;
            let w = cut.width;
            for (k, px) in cut.rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let (x, y) = (f.rect.left as usize + k % w, f.rect.top as usize + k / w);
                let black = x < mask.width && y < mask.height && mask.rgba[(y * mask.width + x) * 4..][..3] == [0, 0, 0];
                px[3] = if black { 255 } else { 0 };
            }
        }
        files.insert(f.path(), encode_png(&cut, true));
    }
    for id in res.ids(b"ppat") {
        let p = ppat::decode(res.get(b"ppat", id)?)?;
        files.insert(format!("patterns/{id}.png"), encode_png(&image(p.width, p.height, &p.rgb, |_| 255), false));
    }
    for id in res.ids(b"snd ") {
        let s = snd::decode(res.get(b"snd ", id)?).ok_or_else(|| Error::Other(format!("snd {id}: not a sampled sound")))?;
        files.insert(format!("sounds/{id}.wav"), encode_wav(s.rate, &s.samples));
    }
    // the ending's lines and their font, "Star Trek" 18 (CODE 7 0x384c)
    let lines = crate::sammy_texts::ending_lines(&code(7)?[4..])?;
    files.insert("texts/ending.txt".to_string(), (lines.join("\n") + "\n").into_bytes());
    let font = crate::font::of_application(res, ENDING_FONT.0, ENDING_FONT.1)?;
    files.insert(format!("fonts/{ENDING_FONT_FILE}.txt"), font.metrics().into_bytes());
    files.insert(format!("fonts/{ENDING_FONT_FILE}.png"), encode_png(&font.image, true));
    // the notes' pages (CODE 7 0x5840), their font "Star Trek" 12 and the
    // colour icons two pages show; the colours as the 8-bit screen shows
    // QuickDraw's blueColor, redColor, greenColor (the text, by the note's
    // picture 1-3: 0x4622) and cyanColor (the inner frame: 0x483e)
    let code7 = &code(7)?[4..];
    let pages = crate::sammy_texts::note_pages(code7)?;
    let click = crate::sammy_texts::note_click_line(code7)?;
    let colors = [[0x00, 0x00, 0xd4], [0xdd, 0x08, 0x06], [0x00, 0x80, 0x11], [0x02, 0xab, 0xea]].map(|c| on_screen(c, &pal));
    files.insert("texts/notes.txt".to_string(), crate::sammy_texts::notes_file(&click, &colors, &pages).into_bytes());
    let font = crate::font::of_application(res, NOTE_FONT.0, NOTE_FONT.1)?;
    files.insert(format!("fonts/{NOTE_FONT_FILE}.txt"), font.metrics().into_bytes());
    files.insert(format!("fonts/{NOTE_FONT_FILE}.png"), encode_png(&font.image, true));
    for id in pages.iter().filter_map(|p| p.icon.map(|i| i.0)) {
        let icon = crate::cicn::decode(res.get(b"cicn", id)?).map_err(|e| Error::Other(e.to_string()))?;
        let img = image(icon.width, icon.height, &icon.rgb, |k| if icon.mask[k] { 255 } else { 0 });
        files.insert(format!("icons/{id}.png"), encode_png(&img, true));
    }
    Ok(files)
}

/// The ending's font: family 36 ("Star Trek"), 18 point; its files in the
/// pack.
const ENDING_FONT: (i16, i16) = (36, 18);
pub const ENDING_FONT_FILE: &str = "star-trek-18";
/// The notes' font: "Star Trek" 12 (CODE 7 0x4766 for size 12).
const NOTE_FONT: (i16, i16) = (36, crate::sammy_texts::NOTE_SIZE as i16);
pub const NOTE_FONT_FILE: &str = "star-trek-12";
