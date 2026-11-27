//! The data pack `ouro-quagmire-data.zip`: a zip of ordinary files, made by
//! `ouro-quagmire-extract` from the original, read by the game. No
//! original resource bytes, only converted files:
//!
//! - `pack.txt`: [`FORMAT`] on the first line
//! - `levels.txt`: the level scripts ([`crate::levels`])
//! - `sheets/ID.png`: sprite sheets (PICT id), RGBA: the picture as the
//!   game draws it into its offscreen (colours of the 16-colour system
//!   palette mapped to the screen's), alpha from its mask picture
//! - `sheets/133-fixed.png`: sheet 133 with the row its region leaves out
//!   (the red platforms' right end's top edge yellow, not white): the
//!   platform-edge option "Fixed"
//! - `sheets/133-full.png`: sheet 133 with every pixel its region leaves
//!   out (also the middle pieces' top edge and 7 px of an item): the
//!   option "Full"
//! - `frames/GROUP/NAME.png`: every frame of [`crate::frames`] cut from
//!   its sheet (sheet 133 from `133-full.png`), RGBA; the game draws from
//!   these, a fan dataset replaces them one by one
//! - `pictures/ID.png`: screens and other opaque pictures, RGB
//! - `patterns/ID.png`: one tile of each `ppat`, RGB
//! - `sounds/ID.wav`: the `snd ` resources, 8-bit unsigned mono WAV
//!
//! Sammy's pack: `pictures/ID.png` every picture (sheets and their masks
//! opaque), `patterns/`, `sounds/`, `frames/GROUP/NAME.png` (every frame of
//! its sprite sheets on its own, its mask as alpha: [`crate::frames`]'
//! Sammy list), `texts/ending.txt` (the ending's lines) and
//! `fonts/star-trek-18.png` / `.txt` (their font: [`crate::font`]).

use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};

use crate::{Result, corrupt};

/// The first line of `pack.txt`.
pub const FORMAT: &str = "Quagmire data pack 1";

/// An image in RGBA.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

pub fn encode_png(img: &Image, alpha: bool) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut e = png::Encoder::new(&mut out, img.width as u32, img.height as u32);
        e.set_color(if alpha { png::ColorType::Rgba } else { png::ColorType::Rgb });
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().expect("PNG header");
        let data: Vec<u8> = if alpha { img.rgba.clone() } else { img.rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect() };
        w.write_image_data(&data).expect("PNG data");
    }
    out
}

pub fn decode_png(data: &[u8]) -> Result<Image> {
    let mut d = png::Decoder::new(Cursor::new(data));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().map_err(|e| corrupt(format!("PNG: {e}")))?;
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).map_err(|e| corrupt(format!("PNG: {e}")))?;
    let n = info.color_type.samples();
    let mut rgba = Vec::with_capacity(info.width as usize * info.height as usize * 4);
    for px in buf[..info.buffer_size()].chunks_exact(n) {
        rgba.extend(match n {
            1 => [px[0], px[0], px[0], 255],
            2 => [px[0], px[0], px[0], px[1]],
            3 => [px[0], px[1], px[2], 255],
            _ => [px[0], px[1], px[2], px[3]],
        });
    }
    Ok(Image { width: info.width as usize, height: info.height as usize, rgba })
}

/// An 8-bit unsigned mono WAV.
pub fn encode_wav(rate: u32, samples: &[u8]) -> Vec<u8> {
    let mut w = Vec::with_capacity(44 + samples.len());
    let len = samples.len() as u32;
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + len + (len & 1)).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes()); // PCM
    w.extend_from_slice(&1u16.to_le_bytes()); // mono
    w.extend_from_slice(&rate.to_le_bytes());
    w.extend_from_slice(&rate.to_le_bytes()); // bytes per second
    w.extend_from_slice(&1u16.to_le_bytes()); // block align
    w.extend_from_slice(&8u16.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&len.to_le_bytes());
    w.extend_from_slice(samples);
    if len & 1 == 1 {
        w.push(0);
    }
    w
}

/// Write the files (path → bytes) as a zip.
pub fn write_zip(files: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in files {
        z.start_file(name.as_str(), opt).expect("zip entry");
        z.write_all(data).expect("zip data");
    }
    z.finish().expect("zip").into_inner()
}

/// The `pack.txt` of a zip, read without the rest (to tell what a file
/// is); `None` when it is not a pack of [`FORMAT`].
pub fn pack_txt<R: Read + std::io::Seek>(reader: R) -> Option<String> {
    let mut z = zip::ZipArchive::new(reader).ok()?;
    let mut f = z.by_name("pack.txt").ok()?;
    let mut text = String::new();
    f.read_to_string(&mut text).ok()?;
    (text.lines().next() == Some(FORMAT)).then_some(text)
}

/// Only the files of a zip whose names `keep` takes (path → bytes), not
/// checked as a pack: a few files out of a large pack.
pub fn read_zip_some(data: &[u8], keep: impl Fn(&str) -> bool) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut z = zip::ZipArchive::new(Cursor::new(data)).map_err(|e| corrupt(format!("pack: {e}")))?;
    let names: Vec<String> = z.file_names().filter_map(|n| n.ok().map(|n| n.to_string())).filter(|n| keep(n)).collect();
    let mut out = BTreeMap::new();
    for name in names {
        let mut f = z.by_name(&name).map_err(|e| corrupt(format!("pack: {e}")))?;
        let mut b = Vec::new();
        f.read_to_end(&mut b).map_err(|e| corrupt(format!("pack: {e}")))?;
        out.insert(name, b);
    }
    Ok(out)
}

/// All files of a zip (path → bytes); checks `pack.txt`.
pub fn read_zip(data: &[u8]) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut z = zip::ZipArchive::new(Cursor::new(data)).map_err(|e| corrupt(format!("pack: {e}")))?;
    let mut out = BTreeMap::new();
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|e| corrupt(format!("pack: {e}")))?;
        if f.is_dir() {
            continue;
        }
        let name = f.name().map_err(|e| corrupt(format!("pack: {e}")))?.to_string();
        let mut b = Vec::new();
        f.read_to_end(&mut b).map_err(|e| corrupt(format!("pack: {e}")))?;
        out.insert(name, b);
    }
    let head = out.get("pack.txt").map(|b| String::from_utf8_lossy(b).lines().next().unwrap_or("").to_string());
    if head.as_deref() != Some(FORMAT) {
        return Err(corrupt(format!("not a pack of format {FORMAT:?} (pack.txt: {head:?})")));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zip_and_png_round_trip() {
        let img = Image { width: 2, height: 1, rgba: vec![1, 2, 3, 255, 4, 5, 6, 0] };
        let mut files = BTreeMap::new();
        files.insert("pack.txt".to_string(), format!("{FORMAT}\n").into_bytes());
        files.insert("sheets/1.png".to_string(), encode_png(&img, true));
        let back = read_zip(&write_zip(&files)).unwrap();
        assert_eq!(decode_png(&back["sheets/1.png"]).unwrap(), img);
        let wav = encode_wav(11127, &[0x80, 0x81, 0x7f]);
        assert_eq!(&wav[..4], b"RIFF");
        assert_eq!(wav.len(), 44 + 4);
    }

    /// `pack.txt` alone: a pack's, not another zip's.
    #[test]
    fn pack_txt_alone() {
        let mut files = BTreeMap::new();
        files.insert("pack.txt".to_string(), format!("{FORMAT}\ngame X\n").into_bytes());
        files.insert("a.png".to_string(), vec![0; 100]);
        assert_eq!(pack_txt(Cursor::new(write_zip(&files))).as_deref(), Some(format!("{FORMAT}\ngame X\n").as_str()));
        files.insert("pack.txt".to_string(), b"something else\n".to_vec());
        assert_eq!(pack_txt(Cursor::new(write_zip(&files))), None);
        assert_eq!(pack_txt(Cursor::new(b"not a zip".to_vec())), None);
    }
}
