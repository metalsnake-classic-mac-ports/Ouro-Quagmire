//! Ouro Quagmire. For now a level viewer: the level built by the ported
//! builder and drawn as the original's seg2:0x5f2 draws it.
//!
//! Usage: ouro-quagmire [pack] [--level N] [--screenshot out.bmp]
//! The data pack (`ouro-quagmire-data.zip`, made by ouro-quagmire-extract)
//! comes from the command line, `QUAGMIRE_DATA`, next to the program or the
//! current folder; else the one built into the program
//! (`data/ouro-quagmire-data.zip`). Keys: ← → level, Esc quits.

mod render;

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use quagmire_core::level::{Level, Script};
use quagmire_core::random::Random;
use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::pixels::PixelFormat;
use sdl3::render::ScaleMode;
use sdl3::sys::render::SDL_LOGICAL_PRESENTATION_INTEGER_SCALE;

use render::{Assets, Canvas, HEIGHT, WIDTH};

/// The data pack built into the program.
const BUNDLED: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/ouro-quagmire-data.zip"));
const PACK: &str = "ouro-quagmire-data.zip";

/// The pack's bytes: from the command line (must exist), `QUAGMIRE_DATA`,
/// next to the program or in the current folder, else the built-in one.
fn pack_bytes(arg: Option<&str>) -> Result<Vec<u8>> {
    if let Some(a) = arg {
        return std::fs::read(a).with_context(|| a.to_string());
    }
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let candidates = std::env::var_os("QUAGMIRE_DATA").map(PathBuf::from).into_iter().chain(exe_dir.map(|d| d.join(PACK))).chain([PathBuf::from(PACK)]);
    for p in candidates {
        if p.exists() {
            return std::fs::read(&p).with_context(|| p.display().to_string());
        }
    }
    Ok(BUNDLED.to_vec())
}

/// Build level `number` as New Game would (seed 1 for now).
fn build(scripts: &[Script], number: i16) -> Level {
    let mut level = Level::default();
    level.clear();
    let s = &scripts[(number - 1) as usize];
    level.build(s, 0, &mut Random::new(1));
    level.prepare_movers();
    level
}

fn write_bmp(path: &str, c: &Canvas) -> Result<()> {
    let row = (c.width * 3).div_ceil(4) * 4;
    let size = 54 + row * c.height;
    let mut b = Vec::with_capacity(size);
    b.extend_from_slice(b"BM");
    b.extend_from_slice(&(size as u32).to_le_bytes());
    b.extend_from_slice(&[0; 4]);
    b.extend_from_slice(&54u32.to_le_bytes());
    b.extend_from_slice(&40u32.to_le_bytes());
    b.extend_from_slice(&(c.width as i32).to_le_bytes());
    b.extend_from_slice(&(c.height as i32).to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24u16.to_le_bytes());
    b.extend_from_slice(&[0; 24]);
    for y in (0..c.height).rev() {
        let start = b.len();
        for x in 0..c.width {
            let p = c.rgb[y * c.width + x];
            b.extend_from_slice(&[p[2], p[1], p[0]]);
        }
        b.resize(start + row, 0);
    }
    std::fs::write(path, b).with_context(|| path.to_string())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut pack_arg = None;
    let mut number: i16 = 1;
    let mut screenshot = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--level" => {
                number = args.get(i + 1).and_then(|s| s.parse().ok()).ok_or_else(|| anyhow!("--level N"))?;
                i += 1;
            }
            "--screenshot" => {
                screenshot = Some(args.get(i + 1).cloned().ok_or_else(|| anyhow!("--screenshot FILE"))?);
                i += 1;
            }
            a => pack_arg = Some(a.to_string()),
        }
        i += 1;
    }
    let files = quagmire_data::pack::read_zip(&pack_bytes(pack_arg.as_deref())?)?;
    let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"]))?;
    let assets = Assets::load(&files)?;
    let count = scripts.len() as i16;
    number = number.clamp(1, count);

    if let Some(out) = screenshot {
        let mut level = build(&scripts, number);
        return write_bmp(&out, &render::level_picture(&mut level, &assets)?);
    }

    let sdl = sdl3::init()?;
    let video = sdl.video()?;
    let window = video.window("Quagmire", 2 * WIDTH as u32, 2 * HEIGHT as u32).resizable().position_centered().build()?;
    let mut canvas = window.into_canvas();
    let _ = canvas.set_logical_size(WIDTH as u32, HEIGHT as u32, SDL_LOGICAL_PRESENTATION_INTEGER_SCALE);
    let creator = canvas.texture_creator();
    let mut texture = creator.create_texture_streaming(PixelFormat::RGB24, WIDTH as u32, HEIGHT as u32)?;
    texture.set_scale_mode(ScaleMode::Nearest);
    let mut events = sdl.event_pump()?;
    let mut shown = None;
    loop {
        for e in events.poll_iter() {
            match e {
                Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), .. } => return Ok(()),
                Event::KeyDown { keycode: Some(Keycode::Right), .. } => number = number % count + 1,
                Event::KeyDown { keycode: Some(Keycode::Left), .. } => number = (number + count - 2) % count + 1,
                _ => {}
            }
        }
        if shown != Some(number) {
            let mut level = build(&scripts, number);
            let pic = render::level_picture(&mut level, &assets)?;
            texture.with_lock(None, |buf: &mut [u8], pitch: usize| {
                for (y, line) in pic.rgb.chunks_exact(WIDTH).enumerate() {
                    for (x, p) in line.iter().enumerate() {
                        buf[y * pitch + x * 3..y * pitch + x * 3 + 3].copy_from_slice(p);
                    }
                }
            })?;
            canvas.window_mut().set_title(&format!("Quagmire - Level {number} {}", level.name))?;
            shown = Some(number);
        }
        canvas.clear();
        canvas.copy(&texture, None, None)?;
        canvas.present();
        std::thread::sleep(Duration::from_millis(16));
    }
}
