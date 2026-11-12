//! Ouro Quagmire. For now straight into a new game (no title or menus
//! yet): the level picture, the sprites, the status bar picture, sound.
//!
//! Usage: ouro-quagmire [pack] [--level N] [--screenshot out.bmp]
//! The data pack (`ouro-quagmire-data.zip`, made by ouro-quagmire-extract)
//! comes from the command line, `QUAGMIRE_DATA`, next to the program or the
//! current folder; else the one built into the program
//! (`data/ouro-quagmire-data.zip`). `--level N` starts in level N;
//! `--screenshot FILE` writes level N's picture and quits, with
//! `--frames F` the screen after F frames without input. Esc quits.

mod audio;
mod keys;
mod render;
mod settings;
mod speed;
mod text;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow};
use quagmire_core::level::{Level, Script};
use quagmire_core::random::Random;
use quagmire_core::game::{Game, Input};
use quagmire_core::input::MenuCommand;
use sdl3::event::{Event, WindowEvent};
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
    let mut number: Option<i16> = None;
    let mut screenshot = None;
    let mut frames: Option<u32> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--level" => {
                number = Some(args.get(i + 1).and_then(|s| s.parse().ok()).ok_or_else(|| anyhow!("--level N"))?);
                i += 1;
            }
            "--frames" => {
                frames = Some(args.get(i + 1).and_then(|s| s.parse().ok()).ok_or_else(|| anyhow!("--frames N"))?);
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
    let number = number.map(|n| n.clamp(1, count));

    let start = |game: &mut Game| {
        let input = Input::default();
        // the menu's New Game clears "cheated" (seg1:0x6fb2)
        game.cheated = false;
        match number {
            Some(n) => game.start_level(n, &input),
            None => game.new_game(&input),
        }
    };
    if let Some(out) = screenshot {
        let Some(n) = frames else {
            let mut level = build(&scripts, number.unwrap_or(1));
            return write_bmp(&out, &render::level_picture(&mut level, &assets)?);
        };
        let mut game = Game::new(scripts, 1);
        start(&mut game);
        let fonts = text::Fonts::load();
        let mut screen = render::Screen::new(std::array::from_fn(|_| "-------".to_string()));
        for k in 0..n {
            game.frame(&Input { ticks: 1000 + 2 * k as i32, ..Input::default() });
            screen.update(&game, &assets, &fonts)?;
        }
        if n == 0 {
            screen.update(&game, &assets, &fonts)?;
        }
        // with the texts, at twice the size
        let lines = screen.lines(&game);
        let rgba = fonts.draw(&lines, 2);
        let w = &screen.window;
        let mut big = Canvas::new(WIDTH * 2, HEIGHT * 2);
        for y in 0..HEIGHT * 2 {
            for x in 0..WIDTH * 2 {
                let p = w.rgb[(y / 2) * WIDTH + x / 2];
                let t = &rgba[(y * WIDTH * 2 + x) * 4..][..4];
                let a = t[3] as u32;
                big.rgb[y * WIDTH * 2 + x] = std::array::from_fn(|i| ((t[i] as u32 * a + p[i] as u32 * (255 - a)) / 255) as u8);
            }
        }
        return write_bmp(&out, &big);
    }

    let sdl = sdl3::init()?;
    let mut audio = audio::Audio::open(&sdl, audio::load(&files));
    let video = sdl.video()?;
    let window = video.window("Quagmire", 2 * WIDTH as u32, 2 * HEIGHT as u32).resizable().position_centered().build()?;
    let mut canvas = window.into_canvas();
    let _ = canvas.set_logical_size(WIDTH as u32, HEIGHT as u32, SDL_LOGICAL_PRESENTATION_INTEGER_SCALE);
    let creator = canvas.texture_creator();
    let mut texture = creator.create_texture_streaming(PixelFormat::RGB24, WIDTH as u32, HEIGHT as u32)?;
    texture.set_scale_mode(ScaleMode::Nearest);
    let mut events = sdl.event_pump()?;

    let clock = Instant::now();
    // `TickCount`: 60ths of a second; any start will do
    let ticks = || 1000 + (clock.elapsed().as_micros() * 60 / 1_000_000) as i32;
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs() as u32) | 1;
    let mut game = Game::new(scripts, seed);
    start(&mut game);

    let mut speed = speed::Speed::default();
    let mut title_serial = None;
    let settings = settings::Settings::load();
    let fonts = text::Fonts::load();
    let mut screen = render::Screen::new(settings.passwords.clone());
    // the texts at the window's resolution: k window pixels per picture pixel
    let mut text_texture: Option<(sdl3::render::Texture, usize)> = None;
    let mut text_shown: Option<(Vec<text::Line>, usize)> = None;
    let mut menu_before = None;
    let mut focus_lost = false;
    let mut next = Instant::now();
    loop {
        for e in events.poll_iter() {
            match e {
                Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), .. } => return Ok(()),
                // Command-P again ends the pause (the core reads no keys
                // while paused)
                Event::KeyDown { keycode: Some(Keycode::P), keymod, repeat: false, .. }
                    if game.paused && keymod.intersects(sdl3::keyboard::Mod::LGUIMOD | sdl3::keyboard::Mod::RGUIMOD | sdl3::keyboard::Mod::LCTRLMOD | sdl3::keyboard::Mod::RCTRLMOD) =>
                {
                    game.paused = false;
                }
                Event::Window { win_event: WindowEvent::FocusLost, .. } => {
                    focus_lost = true;
                    audio.pause();
                }
                Event::Window { win_event: WindowEvent::FocusGained, .. } => {
                    focus_lost = false;
                    audio.resume();
                    next = Instant::now();
                }
                _ => {}
            }
        }
        let now = Instant::now();
        if focus_lost || now < next {
            std::thread::sleep((next.saturating_duration_since(now)).min(Duration::from_millis(5)).max(Duration::from_millis(1)));
            if !focus_lost {
                continue;
            }
        } else {
            let mouse = events.mouse_state();
            let input = Input {
                keymap: keys::keymap(&events.keyboard_state()),
                button: mouse.left(),
                mouse: play_mouse(&canvas, mouse.x(), mouse.y()),
                sound_channels: audio.status(),
                ticks: ticks(),
            };
            let before = game.ticks_per_frame;
            game.frame(&input);
            screen.update(&game, &assets, &fonts)?;
            speed.after_frame(&mut game, before, now);
            for s in &game.sounds {
                audio.play(s.id, s.priority);
            }
            if game.menu != menu_before {
                match game.menu {
                    Some(MenuCommand::Quit) => return Ok(()),
                    Some(MenuCommand::Pause) => game.paused = true,
                    Some(MenuCommand::Sound) => audio.on = !audio.on,
                    Some(MenuCommand::Abort) => start(&mut game),
                    None => {}
                }
            }
            menu_before = game.menu;
            if let Some(what) = game.unported.take() {
                eprintln!("not ported yet: {what}");
            }
            if game.finished || (game.game_over && audio.status() == [-1, -1]) {
                game.finished = false;
                game.game_over = false;
                start(&mut game);
            }
            next = (next + speed.period(game.ticks_per_frame)).max(now);
        }

        if title_serial != Some(game.picture_serial) {
            canvas.window_mut().set_title(&format!("Quagmire - Level {} {}", game.level.number, game.level.name))?;
            title_serial = Some(game.picture_serial);
        }
        texture.with_lock(None, |buf: &mut [u8], pitch: usize| {
            for (y, line) in screen.window.rgb.chunks_exact(WIDTH).enumerate() {
                for (x, p) in line.iter().enumerate() {
                    buf[y * pitch + x * 3..y * pitch + x * 3 + 3].copy_from_slice(p);
                }
            }
        })?;
        canvas.set_draw_color(sdl3::pixels::Color::RGB(0, 0, 0));
        canvas.clear();
        canvas.copy(&texture, None, None)?;
        let (ow, oh) = canvas.output_size()?;
        let k = ((ow as usize / WIDTH).min(oh as usize / HEIGHT)).max(1);
        let lines = screen.lines(&game);
        if text_shown.as_ref() != Some(&(lines.clone(), k)) {
            if text_texture.as_ref().is_none_or(|t| t.1 != k) {
                let mut t = creator.create_texture_streaming(PixelFormat::ABGR8888, (WIDTH * k) as u32, (HEIGHT * k) as u32)?;
                t.set_blend_mode(sdl3::render::BlendMode::Blend);
                text_texture = Some((t, k));
            }
            let rgba = fonts.draw(&lines, k);
            if let Some((t, _)) = &mut text_texture {
                t.update(None, &rgba, WIDTH * k * 4)?;
            }
            text_shown = Some((lines, k));
        }
        if let Some((t, _)) = &text_texture {
            canvas.copy(t, None, None)?;
        }
        if let Some(text) = speed.overlay(now) {
            overlay(&mut canvas, &text)?;
        }
        if game.paused || focus_lost {
            overlay(&mut canvas, "PAUSED")?;
        }
        canvas.present();
    }
}

/// A line of text in a dark box at the top of the play window (SDL's
/// built-in 8x8 font).
fn overlay(canvas: &mut sdl3::render::WindowCanvas, text: &str) -> Result<()> {
    let w = 8.0 * text.len() as f32;
    let (x, y) = ((WIDTH as f32 - w) / 2.0, 8.0);
    canvas.set_draw_color(sdl3::pixels::Color::RGB(0, 0, 0));
    canvas.fill_rect(sdl3::render::FRect::new(x - 4.0, y - 3.0, w + 8.0, 14.0))?;
    canvas.set_draw_color(sdl3::pixels::Color::RGB(255, 255, 255));
    canvas.draw_debug_text(text, (x, y))?;
    Ok(())
}

/// The mouse in the play window's coordinates (`GetMouse`), from the
/// window's: outside the picture it goes on beyond its edges.
fn play_mouse(canvas: &sdl3::render::WindowCanvas, x: f32, y: f32) -> (i16, i16) {
    let (mut fx, mut fy) = (0.0f32, 0.0f32);
    // SAFETY: the renderer is alive; the out pointers are valid
    unsafe {
        sdl3::sys::render::SDL_RenderCoordinatesFromWindow(canvas.raw(), x, y, &mut fx, &mut fy);
    }
    (fx.floor() as i16, fy.floor() as i16)
}
