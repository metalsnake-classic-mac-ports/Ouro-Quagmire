//! Playing Sammy the Cyclebot: straight into a new game (or `--level N`),
//! no menus yet. Its 640 x 480 screen (`crate::sammy_screen`), the keys as
//! set for Quagmire, the mouse aims and throws, sound; the game's frames
//! by its own clock, the picture at the display's rate (sprites drawn in
//! between). Esc quits, Command-P pauses (and goes on), focus lost pauses.
//! By the ports' rules deaths are counted instead of lives.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};
use quagmire_core::game::{Game, Input};
use quagmire_core::input::MenuCommand;
use quagmire_core::level::Title;
use sdl3::event::{Event, WindowEvent};
use sdl3::keyboard::Keycode;
use sdl3::pixels::PixelFormat;
use sdl3::render::ScaleMode;
use sdl3::sys::render::SDL_LOGICAL_PRESENTATION_INTEGER_SCALE;

use crate::render::Canvas;
use crate::sammy::{self, Assets, HEIGHT, WIDTH};
use crate::sammy_screen::Screen;
use crate::{audio, keys, overlay, play_mouse, present, settings, speed, text, with_text, write_bmp};

/// A new game into level `level` (New Game: 1), by the ports' rules.
fn start(game: &mut Game, level: Option<i16>) {
    let input = Input::default();
    game.paused = false;
    game.count_deaths = true;
    match level {
        Some(n) => game.start_level(n, &input),
        None => game.new_game(&input),
    }
}

/// A Sammy pack: `--level N --screenshot FILE` writes level N's picture
/// as the level's drawing leaves it, with `--frames F` the window after F
/// frames without input; else the game.
pub fn run(files: &BTreeMap<String, Vec<u8>>, number: Option<i16>, screenshot: Option<&str>, frames: Option<u32>) -> Result<()> {
    let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy)?;
    let assets = Assets::load(files)?;
    if let Some(n) = number
        && !scripts.iter().any(|s| s.number == n)
    {
        return Err(anyhow!("no level {n}"));
    }
    if let Some(out) = screenshot {
        let fonts = text::Fonts::load();
        let Some(frames) = frames else {
            let n = number.ok_or_else(|| anyhow!("--screenshot needs --level N (or --frames F)"))?;
            return still(&scripts, n, &assets, out);
        };
        let mut game = Game::sammy(scripts, 1);
        start(&mut game, number);
        let mut screen = Screen::new();
        screen.update(&game, &assets, &fonts);
        for k in 0..frames {
            game.frame(&Input { ticks: 1000 + 2 * k as i32, ..Input::default() });
            screen.update(&game, &assets, &fonts);
            if let Some(what) = game.unported.take() {
                eprintln!("not ported yet: {what}");
            }
        }
        return write_bmp(out, &with_text(&screen.window, &fonts, &screen.lines(&game)));
    }
    play(files, scripts, &assets, number)
}

/// Level `n` as the level's drawing leaves it (built as New Game does).
fn still(scripts: &[quagmire_core::level::Script], n: i16, assets: &Assets, out: &str) -> Result<()> {
    use quagmire_core::level::{Kept, Level};
    let script = scripts.iter().find(|s| s.number == n).ok_or_else(|| anyhow!("no level {n}"))?;
    let mut level = Level { title: Title::Sammy, ..Level::default() };
    level.clear();
    level.kept = Kept::new_game();
    level.build(script, 0, &mut quagmire_core::random::Random::new(1));
    write_bmp(out, &sammy::level_picture(&mut level, assets)?)
}

fn play(files: &BTreeMap<String, Vec<u8>>, scripts: Vec<quagmire_core::level::Script>, assets: &Assets, number: Option<i16>) -> Result<()> {
    let sdl = sdl3::init()?;
    let mut audio = audio::Audio::open(&sdl, audio::load(files));
    let video = sdl.video()?;
    let window = video.window("Sammy the Cyclebot", 2 * WIDTH as u32, 2 * HEIGHT as u32).resizable().position_centered().build()?;
    let mut canvas = window.into_canvas();
    let _ = canvas.set_logical_size(WIDTH as u32, HEIGHT as u32, SDL_LOGICAL_PRESENTATION_INTEGER_SCALE);
    // SAFETY: the renderer is alive
    let vsync = unsafe { sdl3::sys::render::SDL_SetRenderVSync(canvas.raw(), 1) };
    let creator = canvas.texture_creator();
    let mut texture = creator.create_texture_streaming(PixelFormat::RGB24, WIDTH as u32, HEIGHT as u32)?;
    texture.set_scale_mode(ScaleMode::Nearest);
    let mut events = sdl.event_pump()?;
    let fonts = text::Fonts::load();
    let settings = settings::Settings::load();

    let clock = Instant::now();
    // `TickCount`: 60ths of a second; any start will do
    let ticks = || 1000 + (clock.elapsed().as_micros() * 60 / 1_000_000) as i32;
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs() as u32) | 1;
    let mut game = Game::sammy(scripts, seed);
    start(&mut game, number);
    let mut screen = Screen::new();
    screen.update(&game, assets, &fonts);
    let speed = speed::Speed::default();
    let mut text_texture = None;
    let mut text_shown = None;
    let mut focus_lost = false;
    let mut menu_before = None;
    let mut next = Instant::now();
    // a test aid as the Quagmire loop's: OURO_SHOT=file.bmp
    // OURO_SHOT_AT=n saves the window as shown after pass n and quits
    let shot = std::env::var("OURO_SHOT").ok();
    let shot_at: u64 = std::env::var("OURO_SHOT_AT").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let mut pass: u64 = 0;
    loop {
        pass += 1;
        if let Some(path) = &shot
            && pass == shot_at
        {
            canvas.read_pixels(None)?.save_bmp(path)?;
            eprintln!("shot after {pass} passes, {} game frames", game.frames);
            return Ok(());
        }
        for e in events.poll_iter() {
            match e {
                Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), repeat: false, .. } => return Ok(()),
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
        let mut steps = 0;
        while !focus_lost && Instant::now() >= next && steps < 8 {
            steps += 1;
            let mouse = events.mouse_state();
            let input = Input {
                keymap: keys::play_keymap(&events.keyboard_state(), &settings.keys, &game.keys, &[false; 6]),
                button: mouse.left(),
                // the window is the whole screen of the original
                mouse: play_mouse(&canvas, mouse.x(), mouse.y()),
                sound_channels: audio.status(),
                ticks: ticks(),
            };
            game.frame(&input);
            screen.update(&game, assets, &fonts);
            for s in &game.sounds {
                audio.play(s.id, s.priority);
            }
            if game.menu != menu_before {
                match game.menu {
                    Some(MenuCommand::Quit) => return Ok(()),
                    Some(MenuCommand::Pause) => game.paused = true,
                    Some(MenuCommand::Sound) => audio.on = !audio.on,
                    Some(MenuCommand::Abort) => return Ok(()),
                    None => {}
                }
            }
            menu_before = game.menu;
            if let Some(what) = game.unported.take() {
                eprintln!("not ported yet: {what}");
            }
            if game.finished {
                return Ok(());
            }
            next += speed.period(game.frame_ticks());
        }
        if steps == 8 || focus_lost || game.paused {
            next = next.max(Instant::now());
        }
        let period = speed.period(game.frame_ticks()).as_secs_f32();
        let alpha = if game.paused || focus_lost { 1.0 } else { 1.0 - (next.saturating_duration_since(Instant::now()).as_secs_f32() / period).clamp(0.0, 1.0) };
        let view: Canvas = screen.between(alpha, &game, assets);
        present(&mut canvas, &mut texture, &creator, &view, &fonts, screen.lines(&game), &mut text_texture, &mut text_shown)?;
        if game.paused || focus_lost {
            overlay(&mut canvas, "PAUSED")?;
        }
        canvas.present();
        if !vsync || focus_lost {
            std::thread::sleep(Duration::from_millis(if focus_lost { 10 } else { 2 }));
        }
    }
}
