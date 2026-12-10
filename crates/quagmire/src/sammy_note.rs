//! Sammy's notes (CODE 7 0x5840 ff.): reading a note (the robot's state
//! 80, `Game::note_shown`) shows its page until a click. The page routine
//! (one of fourteen) clears the offscreen (white: Sammy never changes its
//! background colour) and picks the text's colour by the note's picture
//! (0x4622: 1 blueColor, 2 redColor, 3 greenColor), draws each line in
//! "Star Trek" 12 at x 15 from baseline 20 on, 22 apart (0x4766), on two
//! pages a colour icon in a corner (0x4680), then 0x483e writes "Click the
//! mouse to continue..." in Courier 10 under the lines, frames the page
//! black and cyan inside, and copies it into the middle of the 640 x 480
//! screen until the mouse button is down. From the pack:
//! `texts/notes.txt`, `fonts/star-trek-12`, `icons/ID.png`.

use std::collections::BTreeMap;

use anyhow::{Context, Result, anyhow};
use quagmire_data::font::{BitmapFont, to_mac_roman};
use quagmire_data::pack::{Image, decode_png};

use crate::render::Canvas;
use crate::text::{Face, Fill, Line};

/// A page: its lines and its colour icon (`cicn` id, corner 1 top left, 2
/// top right, 3 bottom left, 4 bottom right).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub lines: Vec<String>,
    pub icon: Option<(i16, i16)>,
}

/// The notes' pages and what draws them.
pub struct Notes {
    click: String,
    /// The text by the note's picture 1-3, then the inner frame.
    colors: [[u8; 3]; 4],
    pages: BTreeMap<i16, Page>,
    font: BitmapFont,
    icons: BTreeMap<i16, Image>,
}

const FILE: &str = "texts/notes.txt";
const FONT: &str = "fonts/star-trek-12";
/// 0x4766: the pen's x; 0x4622: the first baseline; the step between lines.
const LEFT: i32 = 15;
const FIRST_BASELINE: i32 = 20;
const LINE_STEP: i32 = 22;
/// 0x483e: the click line's size, its x before the middle and its
/// baseline under the last line's step.
const CLICK_SIZE: f32 = 10.0;
const CLICK_BEFORE_MIDDLE: i32 = 65;
const CLICK_BELOW: i32 = 8;
/// The screen the page is put into the middle of.
const SCREEN: (i32, i32) = (640, 480);

/// What `texts/notes.txt` holds: the click line, the colours, the pages.
type NotesFile = (String, [[u8; 3]; 4], BTreeMap<i16, Page>);

/// The pages of `texts/notes.txt`: the click line, the colours, then each
/// page's `[N]` (and `icon ID CORNER`) line and its lines.
pub fn parse(text: &str) -> Result<NotesFile> {
    let (mut click, mut colors, mut pages) = (None, None, BTreeMap::new());
    let mut current: Option<i16> = None;
    for line in text.lines() {
        if current.is_none() && line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            let (number, after) = rest.split_once(']').ok_or_else(|| anyhow!("{FILE}: {line}"))?;
            let number: i16 = number.parse().with_context(|| format!("{FILE}: {line}"))?;
            let words: Vec<&str> = after.split_whitespace().collect();
            let icon = match words.as_slice() {
                [] => None,
                ["icon", id, corner] => Some((id.parse()?, corner.parse()?)),
                _ => return Err(anyhow!("{FILE}: {line}")),
            };
            pages.insert(number, Page { lines: Vec::new(), icon });
            current = Some(number);
        } else if let Some(page) = current.and_then(|n| pages.get_mut(&n)) {
            page.lines.push(line.to_string());
        } else if let Some(c) = line.strip_prefix("click ") {
            click = Some(c.to_string());
        } else if let Some(c) = line.strip_prefix("colors ") {
            let read = |hex: &str| -> Option<[u8; 3]> {
                let v = u32::from_str_radix(hex, 16).ok().filter(|_| hex.len() == 6)?;
                Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
            };
            let list: Vec<[u8; 3]> = c.split_whitespace().map(read).collect::<Option<_>>().ok_or_else(|| anyhow!("{FILE}: {line}"))?;
            colors = Some(list.try_into().map_err(|_| anyhow!("{FILE}: four colours, not {line}"))?);
        } else if !line.is_empty() {
            return Err(anyhow!("{FILE}: {line}"));
        }
    }
    Ok((click.ok_or_else(|| anyhow!("{FILE}: no click line"))?, colors.ok_or_else(|| anyhow!("{FILE}: no colours"))?, pages))
}

impl Notes {
    /// The notes from the pack; none in a pack without them.
    #[cfg(test)]
    pub fn load(files: &BTreeMap<String, Vec<u8>>) -> Result<Option<Notes>> {
        Notes::load_scaled(files, 1, |_| 1)
    }

    /// The same with the icons at `scale`, each enlarged from its own
    /// (`scale_of`, as `crate::sammy::Assets::load_scaled`).
    pub fn load_scaled(files: &BTreeMap<String, Vec<u8>>, scale: usize, scale_of: impl Fn(&str) -> usize) -> Result<Option<Notes>> {
        let (Some(text), Some(metrics), Some(png)) = (files.get(FILE), files.get(&format!("{FONT}.txt")), files.get(&format!("{FONT}.png"))) else {
            return Ok(None);
        };
        let (click, colors, pages) = parse(&String::from_utf8_lossy(text))?;
        let font = BitmapFont::read(&String::from_utf8_lossy(metrics), decode_png(png).with_context(|| format!("{FONT}.png"))?).with_context(|| format!("{FONT}.txt"))?;
        let mut icons = BTreeMap::new();
        for id in pages.values().filter_map(|p| p.icon.map(|i| i.0)) {
            let name = format!("icons/{id}.png");
            let data = files.get(&name).ok_or_else(|| anyhow!("{name} missing"))?;
            let own = scale_of(&name).max(1);
            if !scale.is_multiple_of(own) {
                return Err(anyhow!("{name}: at scale {own}, the game draws at {scale}"));
            }
            icons.insert(id, crate::render::enlarged(&decode_png(data).with_context(|| name.clone())?, scale / own));
        }
        Ok(Some(Notes { click, colors, pages, font, icons }))
    }

    /// The page's rectangle on the screen (left, top, width, height) and
    /// the pen's furthest x after a line (0x4766's `-0x166`).
    fn layout(&self, page: &Page) -> (i32, i32, i32, i32, i32) {
        let widest = page.lines.iter().map(|l| LEFT + self.font.width(&to_mac_roman(l))).max().unwrap_or(0);
        let below_last = FIRST_BASELINE + LINE_STEP * page.lines.len() as i32;
        let (width, height) = (widest + 15, below_last + 18);
        ((SCREEN.0 - width) / 2, (SCREEN.1 - height) / 2, width, height, widest)
    }

    /// Note `number`'s page (its note's picture `picture`, 1-3) over the
    /// screen `c`; the click line goes into `lines` (drawn in the port's
    /// fonts at the window's resolution).
    pub fn draw(&self, number: i16, picture: i16, c: &mut Canvas, lines: &mut Vec<Line>) {
        let Some(page) = self.pages.get(&number) else { return };
        let (left, top, width, height, widest) = self.layout(page);
        // the original's pixel (x, y) of the page: its block at a scale
        let k = c.scale as i32;
        let put = |c: &mut Canvas, x: i32, y: i32, color: [u8; 3]| c.dot(left + x, top + y, color);
        for y in 0..height {
            for x in 0..width {
                put(c, x, y, [255, 255, 255]);
            }
        }
        // the text's colour (another picture keeps the port's: black)
        let ink = match picture {
            1..=3 => self.colors[picture as usize - 1],
            _ => [0, 0, 0],
        };
        let font = &self.font;
        for (k, text) in page.lines.iter().enumerate() {
            let baseline = FIRST_BASELINE + LINE_STEP * k as i32;
            let mut pen = LEFT;
            for b in to_mac_roman(text) {
                let Some(g) = font.glyph(b) else { continue };
                for gy in 0..font.image.height {
                    for gx in 0..g.width {
                        if font.image.rgba[(gy * font.image.width + g.x + gx) * 4 + 3] != 0 {
                            put(c, pen + g.left + gx as i32, baseline - font.ascent + gy as i32, ink);
                        }
                    }
                }
                pen += g.advance;
            }
        }
        // the icon in its corner, 5 from the edges (PlotCIcon: its mask)
        if let Some((id, corner)) = page.icon
            && let Some(icon) = self.icons.get(&id)
        {
            // the icon at the canvas' scale: pixel for pixel
            let (w, h) = (icon.width as i32, icon.height as i32);
            let x = if corner == 2 || corner == 4 { width - 5 - w / k } else { 5 };
            let y = if corner >= 3 { height - 5 - h / k } else { 5 };
            for iy in 0..h {
                for ix in 0..w {
                    let p = &icon.rgba[((iy * w + ix) * 4) as usize..][..4];
                    let (px, py) = ((left + x) * k + ix, (top + y) * k + iy);
                    if p[3] >= 128 && px >= 0 && py >= 0 && (px as usize) < c.width && (py as usize) < c.height {
                        c.rgb[py as usize * c.width + px as usize] = [p[0], p[1], p[2]];
                    }
                }
            }
        }
        // the frame, black, and inside it cyan
        for (inset, color) in [(0, [0, 0, 0]), (1, self.colors[3])] {
            for x in inset..width - inset {
                put(c, x, inset, color);
                put(c, x, height - 1 - inset, color);
            }
            for y in inset..height - inset {
                put(c, inset, y, color);
                put(c, width - 1 - inset, y, color);
            }
        }
        lines.push(Line {
            x: (left + widest / 2 - CLICK_BEFORE_MIDDLE) as f32,
            baseline: (top + FIRST_BASELINE + LINE_STEP * page.lines.len() as i32 + CLICK_BELOW) as f32,
            size: CLICK_SIZE,
            face: Face::Courier,
            color: [0, 0, 0],
            text: self.click.clone(),
            fill: Fill::Colour,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pack_has_fourteen_pages() {
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let notes = Notes::load(&files).unwrap().expect("the notes in Sammy's pack");
        assert_eq!(notes.pages.len(), 14);
        assert_eq!(notes.click, "Click the mouse to continue...");
        assert_eq!(notes.pages[&1].icon, Some((130, 4)));
        assert_eq!(notes.pages[&2].icon, Some((131, 2)));
        assert!(notes.pages.values().skip(2).all(|p| p.icon.is_none()));
        assert_eq!(notes.pages[&13].lines, ["A mother pelican is nearby", "with many hungry babies to feed.", "Use your fuel quickly.", "He who hesitates is lost."]);
    }

    /// 0x4766 / 0x483e's layout: lines 22 apart from 20, the page 15 wider
    /// than the widest pen and 18 below the last step, in the screen's
    /// middle; white inside the cyan and black frames, the text coloured.
    #[test]
    fn a_page_is_laid_out_as_the_original() {
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let notes = Notes::load(&files).unwrap().unwrap();
        let page = &notes.pages[&3];
        let (left, top, width, height, widest) = notes.layout(page);
        assert_eq!(height, 20 + 22 * 3 + 18);
        assert_eq!(width, widest + 15);
        assert_eq!((left, top), ((640 - width) / 2, (480 - height) / 2));
        let mut c = Canvas::new(640, 480);
        c.rgb.fill([9, 9, 9]);
        let mut lines = Vec::new();
        notes.draw(3, 2, &mut c, &mut lines);
        let at = |x: i32, y: i32| c.rgb[(top + y) as usize * 640 + (left + x) as usize];
        assert_eq!((at(0, 0), at(1, 1), at(2, 2)), ([0, 0, 0], notes.colors[3], [255, 255, 255]));
        assert_eq!(at(-1, 0), [9, 9, 9], "outside the page the screen stays");
        let red = (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).filter(|&(x, y)| at(x, y) == notes.colors[1]).count();
        assert!(red > 100, "the lines in the note's colour");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].baseline as i32, top + 20 + 22 * 3 + 8);
    }

    /// High-res: a page with an icon over the screen at scale 2 is the one
    /// at 1 enlarged; an icon at scale 2 is drawn pixel for pixel.
    #[test]
    fn a_page_at_scale_2() {
        let mut files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let page = |notes: &Notes, scale: usize| {
            let mut c = Canvas::scaled(640, 480, scale);
            c.rgb.fill([9, 9, 9]);
            notes.draw(1, 1, &mut c, &mut Vec::new());
            c
        };
        let one = Notes::load(&files).unwrap().unwrap();
        let two = Notes::load_scaled(&files, 2, |_| 1).unwrap().unwrap();
        assert!(page(&two, 2).rgb == crate::render::tests::enlarged_canvas(&page(&one, 1), 2).rgb);
        // the icon (130, bottom right) at 2: a checkerboard of its pixels
        let name = "icons/130.png".to_string();
        let icon = decode_png(&files[&name]).unwrap();
        let (w, h) = (icon.width * 2, icon.height * 2);
        let mut rgba = Vec::new();
        for y in 0..h {
            for x in 0..w {
                rgba.extend_from_slice(if (x + y) % 2 == 0 { &[255, 0, 0, 255] } else { &[0, 0, 255, 255] });
            }
        }
        files.insert(name.clone(), quagmire_data::pack::encode_png(&quagmire_data::pack::Image { width: w, height: h, rgba }, true));
        let high = Notes::load_scaled(&files, 2, |n| if n == name { 2 } else { 1 }).unwrap().unwrap();
        let c = page(&high, 2);
        let (left, top, width, height, _) = high.layout(&high.pages[&1]);
        // its bottom right pixel: 5 from the page's edges
        let (x, y) = (((left + width - 5) * 2 - 1) as usize, ((top + height - 5) * 2 - 1) as usize);
        assert_eq!(c.rgb[y * c.width + x], if (w - 1 + h - 1) % 2 == 0 { [255, 0, 0] } else { [0, 0, 255] });
        assert_ne!(c.rgb[y * c.width + x], c.rgb[y * c.width + x - 1], "pixel for pixel");
        assert!(Notes::load_scaled(&files, 1, |n| if n == name { 2 } else { 1 }).is_err());
    }
}
