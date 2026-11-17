//! Ouro Quagmire. For now straight into a new game (no title or menus
//! yet): the level picture, the sprites, the status bar picture, sound.
//!
//! Usage: ouro-quagmire [pack] [--debug] [--level N] [--screenshot out.bmp]
//! The data pack (`ouro-quagmire-data.zip`, made by ouro-quagmire-extract)
//! comes from the command line, `QUAGMIRE_DATA`, next to the program or the
//! current folder; else the one built into the program
//! (`data/ouro-quagmire-data.zip`). `--level N` starts in level N;
//! `--screenshot FILE` writes level N's picture and quits, with
//! `--frames F` the screen after F frames without input. Esc quits.
//! `--debug` shows the Debug submenu in the main menu (the platform-edge
//! and crawler options).
//!
//! A pack of Sammy the Cyclebot (Quagmire's sequel; ouro-quagmire-extract
//! on Sammy's application) is not playable yet: `--level N --screenshot
//! FILE` writes a level's picture.

mod audio;
mod credits;
mod fade;
mod keys;
mod menu;
mod movie;
mod pad;
mod records;
mod render;
mod sammy;
mod save;
mod settings;
mod speed;
mod timeline;
mod text;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow};
use quagmire_core::level::{Level, Script};
use quagmire_core::random::Random;
use quagmire_core::game::{Game, Input};
use quagmire_core::input::MenuCommand;
use sdl3::event::{Event, WindowEvent};
use sdl3::keyboard::{Keycode, Scancode};
use sdl3::pixels::PixelFormat;
use sdl3::render::ScaleMode;
use sdl3::sys::render::SDL_LOGICAL_PRESENTATION_INTEGER_SCALE;

use render::{Assets, Canvas, HEIGHT, WIDTH};

/// The data pack built into the program.
pub(crate) const BUNDLED: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/ouro-quagmire-data.zip"));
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

/// A Sammy the Cyclebot pack: not playable yet; `--level N --screenshot
/// FILE` writes level N as Sammy's drawing leaves it (built as New Game
/// does, without the name box and the sprites).
fn sammy_main(files: &std::collections::BTreeMap<String, Vec<u8>>, number: Option<i16>, screenshot: Option<&str>) -> Result<()> {
    use quagmire_core::level::{Kept, Level, Title};
    let (Some(number), Some(out)) = (number, screenshot) else {
        return Err(anyhow!("a Sammy the Cyclebot pack: not playable yet - --level N --screenshot FILE writes a level's picture"));
    };
    let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy)?;
    let script = scripts.iter().find(|s| s.number == number).ok_or_else(|| anyhow!("no level {number}"))?;
    let mut level = Level { title: Title::Sammy, ..Level::default() };
    level.clear();
    level.kept = Kept::new_game();
    level.build(script, 0, &mut quagmire_core::random::Random::new(1));
    let assets = sammy::Assets::load(files)?;
    write_bmp(out, &sammy::level_picture(&mut level, &assets)?)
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
    let mut menu_page: Option<String> = None;
    let mut credits_at: f32 = 2.5;
    let mut edge = None;
    // the Debug submenu in the main menu
    let mut debug = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--level" => {
                number = Some(args.get(i + 1).and_then(|s| s.parse().ok()).ok_or_else(|| anyhow!("--level N"))?);
                i += 1;
            }
            "--credits" => {
                credits_at = args.get(i + 1).and_then(|a| a.parse().ok()).ok_or_else(|| anyhow!("--credits SECONDS"))?;
                i += 1;
            }
            "--debug" => debug = true,
            "--edge" => {
                let v = args.get(i + 1).map(|s| s.as_str());
                edge = Some(settings::Edge::ALL.into_iter().find(|e| Some(e.id()) == v).ok_or_else(|| anyhow!("--edge original|fixed|full"))?);
                i += 1;
            }
            "--menu" => {
                menu_page = Some(args.get(i + 1).cloned().ok_or_else(|| anyhow!("--menu main|levels|levels-intro|levels-locked|controls|debug"))?);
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
    if sammy::is_sammy(&files) {
        return sammy_main(&files, number, screenshot.as_deref());
    }
    let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"]))?;
    let mut assets = Assets::load(&files)?;
    // the game sets it from the settings; the screenshots from `--edge`
    assets.set_edge(edge.unwrap_or_default());
    let movies = movie::load(&files);
    let count = scripts.len() as i16;
    let number = number.map(|n| n.clamp(1, count));

    let start = |game: &mut Game, level: Option<i16>| {
        let input = Input::default();
        // the menu's New Game clears "cheated" (seg1:0x6fb2)
        game.cheated = false;
        game.paused = false;
        // the Ouro ports' rules: deaths counted instead of lives
        game.count_deaths = true;
        game.fix_crawler = true;
        game.fix_witch_dodge = true;
        match level {
            Some(n) => game.start_level(n, &input),
            None => game.new_game(&input),
        }
    };
    if let (Some(out), Some(page)) = (&screenshot, &menu_page) {
        let fonts = text::Fonts::load();
        let mut m = menu::Menu::new(scripts.iter().map(|s| s.name.clone()).collect());
        m.debug = debug || page == "debug";
        m.edge = edge.unwrap_or_default();
        // levels: level 15; levels-intro: the intro; levels-locked: the
        // movie after level 10 (locked: no records here)
        let downs = match page.as_str() {
            "levels" => Some(16),
            "levels-intro" => Some(0),
            "levels-locked" => Some(11),
            _ => None,
        };
        if let Some(downs) = downs {
            m.key(Scancode::Down);
            m.key(Scancode::Return);
            for _ in 0..downs {
                m.key(Scancode::Down);
            }
        }
        if page == "debug" {
            // New Game, Levels, Set Controls, Help, Sound, Debug
            for _ in 0..5 {
                m.key(Scancode::Down);
            }
            m.key(Scancode::Return);
        }
        if page == "controls" {
            // Set Controls, jump on the up arrow
            for _ in 0..2 {
                m.key(Scancode::Down);
            }
            m.key(Scancode::Return);
            for _ in 0..4 {
                m.key(Scancode::Down);
            }
            m.key(Scancode::Return);
            m.key(Scancode::Up);
        }
        let mut c = Canvas::new(WIDTH, HEIGHT);
        let preview = match m.chosen() {
            Some(menu::Entry::Level(n)) => Some(start_view(&scripts, n, &assets)?),
            Some(menu::Entry::Movie(name)) => movie::still(name, &movies, &assets),
            None => None,
        };
        // main: the credits sign as it is after `--credits SECONDS` (2.5)
        let mut credits = credits::Credits::new();
        let t = Instant::now();
        let end = t + Duration::from_secs_f32(credits_at);
        let mut at = t;
        while at < end {
            credits.update(at);
            at += Duration::from_millis(100);
        }
        credits.update(end);
        let lines = m.draw(&mut c, &assets, &fonts, None, true, &records::Records::default(), preview.as_ref(), |c| credits.draw(c, end, &assets, &fonts));
        return write_bmp(out, &with_text(&c, &fonts, &lines));
    }
    if let Some(out) = screenshot {
        let Some(n) = frames else {
            let mut level = build(&scripts, number.unwrap_or(1));
            return write_bmp(&out, &render::level_picture(&mut level, &assets)?);
        };
        let mut game = Game::new(scripts, 1);
        start(&mut game, number);
        let fonts = text::Fonts::load();
        let mut screen = render::Screen::new();
        for k in 0..n {
            game.frame(&Input { ticks: 1000 + 2 * k as i32, ..Input::default() });
            screen.update(&game, &assets)?;
        }
        if n == 0 {
            screen.update(&game, &assets)?;
        }
        let lines = screen.lines(&game, &fonts);
        return write_bmp(&out, &with_text(&screen.window, &fonts, &lines));
    }

    let sdl = sdl3::init()?;
    let mut audio = audio::Audio::open(&sdl, audio::load(&files));
    let video = sdl.video()?;
    let window = video.window("Quagmire", 2 * WIDTH as u32, 2 * HEIGHT as u32).resizable().position_centered().build()?;
    let mut canvas = window.into_canvas();
    let _ = canvas.set_logical_size(WIDTH as u32, HEIGHT as u32, SDL_LOGICAL_PRESENTATION_INTEGER_SCALE);
    // the picture at the display's rate
    // SAFETY: the renderer is alive
    let vsync = unsafe { sdl3::sys::render::SDL_SetRenderVSync(canvas.raw(), 1) };
    let creator = canvas.texture_creator();
    let mut texture = creator.create_texture_streaming(PixelFormat::RGB24, WIDTH as u32, HEIGHT as u32)?;
    texture.set_scale_mode(ScaleMode::Nearest);
    let mut events = sdl.event_pump()?;

    let clock = Instant::now();
    // `TickCount`: 60ths of a second; any start will do
    let ticks = || 1000 + (clock.elapsed().as_micros() * 60 / 1_000_000) as i32;
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs() as u32) | 1;
    let names: Vec<String> = scripts.iter().map(|s| s.name.clone()).collect();
    let mut game = Game::new(scripts, seed);
    let mut settings = settings::Settings::load();
    // straight into a level with --level, else the menu over the title
    let all_scripts = game.scripts.clone();
    let mut records = records::Records::load();
    let mut credits = credits::Credits::new();
    let mut previews: std::collections::BTreeMap<i16, Canvas> = std::collections::BTreeMap::new();
    let mut stills: std::collections::BTreeMap<&str, Option<Canvas>> = std::collections::BTreeMap::new();
    let mut menu = menu::Menu::new(names);
    menu.controls = settings;
    menu.edge = settings.edge;
    menu.fix_crawler = settings.fix_crawler;
    menu.debug = debug;
    assets.set_edge(settings.edge);
    let mut pad = pad::Pad::new(&sdl);
    menu.saved = save::exists();
    let mut in_menu = number.is_none();
    if let Some(n) = number {
        start(&mut game, Some(n));
    }
    let mut menu_canvas = Canvas::new(WIDTH, HEIGHT);
    let mut timeline = timeline::Timeline::default();
    // a test aid: OURO_KEYS="120:Down 130:Return" presses keys at those
    // passes of the main loop; OURO_SHOT=file.bmp OURO_SHOT_AT=n saves the
    // window as shown after pass n and quits
    let mut script: Vec<(u64, Scancode)> = std::env::var("OURO_KEYS")
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|t| t.split_once(':').and_then(|(n, k)| Some((n.parse().ok()?, Scancode::from_name(k)?))))
        .collect();
    script.reverse();
    let shot = std::env::var("OURO_SHOT").ok();
    let shot_at: u64 = std::env::var("OURO_SHOT_AT").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let sender = sdl.event()?;
    let mut pass: u64 = 0;
    let mut in_timeline = false;

    let mut speed = speed::Speed::default();
    let mut title_serial = None;
    let fonts = text::Fonts::load();
    let mut screen = render::Screen::new();
    // the texts at the window's resolution: k window pixels per picture pixel
    let mut text_texture: Option<(sdl3::render::Texture, usize)> = None;
    let mut text_shown: Option<(Vec<text::Line>, usize)> = None;
    let mut menu_before = None;
    let mut focus_lost = false;
    let mut next = Instant::now();
    // the fades (fade.rs): from the picture last shown
    let mut fading: Option<fade::Fade> = None;
    let mut last_view = Canvas::new(WIDTH, HEIGHT);
    let mut last_lines: Vec<text::Line> = Vec::new();
    // a story sequence playing (movie.rs), and what follows it
    let mut player: Option<movie::Player> = None;
    let mut after_movie = AfterMovie::Menu;
    loop {
        pass += 1;
        while script.last().is_some_and(|(n, _)| *n <= pass) {
            let (_, sc) = script.pop().unwrap();
            let e = Event::KeyDown {
                timestamp: 0,
                window_id: canvas.window().id(),
                keycode: Keycode::from_scancode(sc, sdl3::sys::keycode::SDL_KMOD_NONE, false),
                scancode: Some(sc),
                keymod: sdl3::keyboard::Mod::NOMOD,
                repeat: false,
                which: 0,
                raw: 0,
            };
            let _ = sender.push_event(e);
        }
        if let Some(path) = &shot
            && pass == shot_at
        {
            canvas.read_pixels(None)?.save_bmp(path)?;
            eprintln!("shot after {pass} passes, {:.2} s, {} game frames", clock.elapsed().as_secs_f32(), game.frames);
            return Ok(());
        }
        let mut action = None;
        for e in events.poll_iter() {
            // the gamepad: plugged in or out; a button on the keys page;
            // in the menus and the timeline the arrows, Return and Escape,
            // in play Start and Back as Escape and Backspace
            pad.device(&e);
            // a story sequence: the mouse button (as the original), a key
            // or a pad button skips it
            if let Some(p) = &mut player {
                match e {
                    Event::Quit { .. } => return quit(&game, &screen, &mut timeline),
                    Event::MouseButtonDown { .. } | Event::KeyDown { repeat: false, .. } | Event::GamepadButtonDown { .. } => p.skip(Instant::now()),
                    Event::Window { win_event: WindowEvent::FocusLost, .. } => {
                        focus_lost = true;
                        audio.pause();
                    }
                    Event::Window { win_event: WindowEvent::FocusGained, .. } => {
                        focus_lost = false;
                        audio.resume();
                        p.resume(Instant::now());
                    }
                    _ => {}
                }
                continue;
            }
            let pressed = pad.pressed(&e);
            if in_menu && menu.waiting() {
                if let Some(p) = pressed {
                    action = action.or(menu.pad(p));
                    continue;
                }
            } else if let Some(sc) = if in_menu || in_timeline { pad.menu_key(&e) } else { pad::Pad::play_key(&e) } {
                let _ = sender.push_event(Event::KeyDown {
                    timestamp: 0,
                    window_id: canvas.window().id(),
                    keycode: Keycode::from_scancode(sc, sdl3::sys::keycode::SDL_KMOD_NONE, false),
                    scancode: Some(sc),
                    keymod: sdl3::keyboard::Mod::NOMOD,
                    repeat: false,
                    which: 0,
                    raw: 0,
                });
            }
            match e {
                Event::Quit { .. } => return quit(&game, &screen, &mut timeline),
                Event::KeyDown { scancode: Some(sc), .. } if in_timeline => match timeline.key(sc) {
                    Some(timeline::Choice::Play(k)) => match timeline.restore(k, &all_scripts) {
                        Ok((g, s)) => {
                            game = g;
                            screen = s;
                            in_timeline = false;
                        }
                        Err(e) => eprintln!("rewind: {e:#}"),
                    },
                    Some(timeline::Choice::Back) => in_timeline = false,
                    None => {}
                },
                // Backspace (the Mac's Delete) in play: the timeline
                Event::KeyDown { scancode: Some(Scancode::Backspace), repeat: false, .. } if !in_menu => {
                    timeline.open();
                    in_timeline = true;
                }
                Event::KeyDown { scancode: Some(sc), repeat: false, .. } if in_menu => action = action.or(menu.key(sc)),
                Event::KeyDown { scancode: Some(sc), .. } if in_menu && matches!(sc, Scancode::Up | Scancode::Down | Scancode::PageUp | Scancode::PageDown) => {
                    action = action.or(menu.key(sc));
                }
                Event::MouseMotion { x, y, .. } if in_menu => {
                    let (h, v) = play_mouse(&canvas, x, y);
                    action = action.or(menu.mouse(h, v, false));
                }
                Event::MouseButtonDown { x, y, .. } if in_menu => {
                    let (h, v) = play_mouse(&canvas, x, y);
                    action = action.or(menu.mouse(h, v, true));
                }
                Event::MouseWheel { y, .. } if in_menu => menu.wheel(y),
                // Escape opens the menu (the game waits behind it)
                Event::KeyDown { keycode: Some(Keycode::Escape), repeat: false, .. } => {
                    in_menu = true;
                    menu.open(true, false);
                }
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
        match action {
            Some(menu::Action::Resume) => in_menu = false,
            Some(menu::Action::Timeline) => {
                timeline.open();
                in_timeline = true;
                in_menu = false;
            }
            Some(menu::Action::NewGame) => {
                timeline.clear();
                in_menu = false;
                // the intro first (seg1:0x6fb6), then the game
                player = movie::Player::new(&["intro"], &movies, &last_view, &last_lines, Instant::now());
                if player.is_some() {
                    after_movie = AfterMovie::NewGame;
                } else {
                    start(&mut game, None);
                    screen.started(&game, &assets)?;
                    fading = Some(fade::Fade::new(last_view.clone(), last_lines.clone(), fade::START_OUT, Instant::now()));
                }
            }
            Some(menu::Action::Movie(name)) => {
                // from the level selection, if unlocked; back to it after
                if movie::unlocked(name, |n| records.done(n)) {
                    player = movie::Player::new(&[name], &movies, &last_view, &last_lines, Instant::now());
                    after_movie = AfterMovie::Menu;
                }
            }
            Some(menu::Action::Level(n)) => {
                timeline.clear();
                start(&mut game, Some(n));
                screen.started(&game, &assets)?;
                in_menu = false;
                fading = Some(fade::Fade::new(last_view.clone(), last_lines.clone(), fade::START_OUT, Instant::now()));
            }
            Some(menu::Action::Sound) => audio.on = !audio.on,
            Some(menu::Action::Edge) => {
                settings.edge = settings.edge.next();
                menu.edge = settings.edge;
    menu.debug = debug;
                settings.save();
                assets.set_edge(settings.edge);
                screen.refresh_edge(&game, &assets)?;
                // the level list's start pictures, made with the old sheet
                previews.clear();
            }
            Some(menu::Action::Crawler) => {
                settings.fix_crawler = !settings.fix_crawler;
                menu.fix_crawler = settings.fix_crawler;
                settings.save();
            }
            Some(menu::Action::Controls(c)) => {
                settings.keys = c.keys;
                settings.pad = c.pad;
                settings.save();
            }
            Some(menu::Action::Quit) => return quit(&game, &screen, &mut timeline),
            Some(menu::Action::Continue) => match save::load(&all_scripts) {
                Ok((g, s, t)) => {
                    game = g;
                    screen = s;
                    in_menu = false;
                    timeline = t;
                    fading = Some(fade::Fade::new(last_view.clone(), last_lines.clone(), fade::START_OUT, Instant::now()));
                }
                Err(e) => eprintln!("continue: {e:#}"),
            },
            None => {}
        }
        let now = Instant::now();
        if let Some(p) = &mut player {
            let done = !focus_lost && p.update(now, &assets, &mut audio)?;
            let (c, l) = p.view();
            present(&mut canvas, &mut texture, &creator, &c, &fonts, l.clone(), &mut text_texture, &mut text_shown)?;
            if focus_lost {
                overlay(&mut canvas, "PAUSED")?;
            }
            canvas.present();
            if !vsync || focus_lost {
                std::thread::sleep(Duration::from_millis(if focus_lost { 10 } else { 2 }));
            }
            if done {
                player = None;
                last_view = c;
                last_lines = l;
                // the movie ended faded out: what follows fades in from black
                let black = Canvas::new(WIDTH, HEIGHT);
                match after_movie {
                    AfterMovie::NewGame => {
                        start(&mut game, None);
                        screen.started(&game, &assets)?;
                        fading = Some(fade::Fade::new(black, Vec::new(), fade::START_OUT, Instant::now()));
                    }
                    AfterMovie::Teleport => fading = Some(fade::Fade::new(black, Vec::new(), fade::TELEPORT_OUT, Instant::now())),
                    AfterMovie::Menu => {}
                }
            }
            next = Instant::now();
            continue;
        }
        if in_timeline {
            let mut c = std::mem::replace(&mut menu_canvas, Canvas::new(0, 0));
            let lines = timeline.draw(&mut c, &fonts);
            menu_canvas = c;
            present(&mut canvas, &mut texture, &creator, &menu_canvas, &fonts, lines, &mut text_texture, &mut text_shown)?;
            canvas.present();
            std::thread::sleep(Duration::from_millis(8));
            next = Instant::now();
            continue;
        }
        if in_menu {
            let lines = {
                let behind = menu.game.then_some(&screen.window);
                let pic = menu_canvas.clone();
                let mut c = pic;
                let preview = match menu.chosen() {
                    Some(menu::Entry::Level(n)) => {
                        if !previews.contains_key(&n) {
                            previews.insert(n, start_view(&all_scripts, n, &assets)?);
                        }
                        previews.get(&n)
                    }
                    Some(menu::Entry::Movie(name)) => stills.entry(name).or_insert_with(|| movie::still(name, &movies, &assets)).as_ref(),
                    None => None,
                };
                let now = Instant::now();
                let l = menu.draw(&mut c, &assets, &fonts, behind, audio.on, &records, preview, |c| {
                    credits.update(now);
                    credits.draw(c, now, &assets, &fonts);
                });
                menu_canvas = c;
                l
            };
            last_view = menu_canvas.clone();
            last_lines = lines.clone();
            present(&mut canvas, &mut texture, &creator, &menu_canvas, &fonts, lines, &mut text_texture, &mut text_shown)?;
            canvas.present();
            std::thread::sleep(Duration::from_millis(8));
            next = Instant::now();
            continue;
        }
        // the game's frames by its own clock (`ticks_per_frame`); the
        // picture at the display's rate, sprites drawn in between
        if fading.as_ref().is_some_and(|f| f.done(Instant::now())) {
            fading = None;
            next = Instant::now();
        }
        let mut steps = 0;
        while !focus_lost && !in_menu && !in_timeline && fading.is_none() && player.is_none() && Instant::now() >= next && steps < 8 {
            steps += 1;
            let mouse = events.mouse_state();
            let (pad_held, pad_throw) = pad.actions(&settings.pad);
            let (h, v) = aim_mouse(play_mouse(&canvas, mouse.x(), mouse.y()));
            let input = Input {
                keymap: keys::play_keymap(&events.keyboard_state(), &settings.keys, &game.keys, &pad_held),
                button: mouse.left() || pad_throw,
                mouse: (h, pad.aim((mouse.x(), mouse.y()), v, Instant::now())),
                sound_channels: audio.status(),
                ticks: ticks(),
            };
            let before = game.ticks_per_frame;
            // a setting, not saved with the game (rewind, Continue)
            game.fix_crawler = settings.fix_crawler;
            // fixed always: only fan levels show the difference
            game.fix_witch_dodge = true;
            game.frame(&input);
            // the level's run first: it may unlock the movie
            if let Some(run) = game.run
                && !game.cheated
            {
                records.add(&run);
            }
            // a story sequence after the level left (seg2:0x49c8), when
            // unlocked (its ten levels done), then the teleport's fade (or,
            // after level 50, the menu)
            if let Some(level) = game.movie.take()
                && movie::unlocked(movie::after_level(level), |n| records.done(n))
            {
                player = movie::Player::new(&[movie::after_level(level)], &movies, &last_view, &last_lines, Instant::now());
                after_movie = if game.finished { AfterMovie::Menu } else { AfterMovie::Teleport };
            }
            // teleported (seg2:0x1222): fade out from the picture shown,
            // the game waits until the fade in is over
            if player.is_none() && game.stamps.contains(&quagmire_core::game::Stamp::Level) {
                fading = Some(fade::Fade::new(last_view.clone(), last_lines.clone(), fade::TELEPORT_OUT, Instant::now()));
            }
            screen.update(&game, &assets)?;
            timeline.tick(&game, &screen);
            speed.after_frame(&mut game, before, now);
            for s in &game.sounds {
                audio.play(s.id, s.priority);
            }
            if game.menu != menu_before {
                match game.menu {
                    Some(MenuCommand::Quit) => return quit(&game, &screen, &mut timeline),
                    Some(MenuCommand::Pause) => game.paused = true,
                    Some(MenuCommand::Sound) => audio.on = !audio.on,
                    Some(MenuCommand::Abort) => {
                        // leaving the game keeps it for Continue
                        keep(&game, &screen, &mut timeline);
                        game.playing = false;
                        in_menu = true;
                        menu.open(false, save::exists());
                    }
                    None => {}
                }
            }
            menu_before = game.menu;
            if let Some(what) = game.unported.take() {
                eprintln!("not ported yet: {what}");
            }
            if game.finished || (game.game_over && audio.status() == [-1, -1]) {
                save::remove();
                game.finished = false;
                game.game_over = false;
                in_menu = true;
                menu.open(false, save::exists());
            }
            next += speed.period(game.ticks_per_frame);
        }
        if steps == 8 || focus_lost || game.paused {
            // fallen behind, or waiting: no catching up
            next = next.max(Instant::now());
        }
        // how far between the last game frame and the next
        let period = speed.period(game.ticks_per_frame).as_secs_f32();
        let alpha = if game.paused || focus_lost { 1.0 } else { 1.0 - (next.saturating_duration_since(Instant::now()).as_secs_f32() / period).clamp(0.0, 1.0) };

        if title_serial != Some(game.picture_serial) {
            canvas.window_mut().set_title(&format!("Quagmire - Level {} {}", game.level.number, game.level.name))?;
            title_serial = Some(game.picture_serial);
        }
        let lines = screen.lines(&game, &fonts);
        let view = screen.between(alpha, &game, &assets);
        match fading.as_ref().and_then(|f| f.show(Instant::now())) {
            Some(fade::Show::Old(c, l, b)) => {
                let (c, l) = (fade::dim(c, b), fade::dim_lines(l, b));
                present(&mut canvas, &mut texture, &creator, &c, &fonts, l, &mut text_texture, &mut text_shown)?;
            }
            Some(fade::Show::New(b)) => {
                let (c, l) = (fade::dim(&view, b), fade::dim_lines(&lines, b));
                present(&mut canvas, &mut texture, &creator, &c, &fonts, l, &mut text_texture, &mut text_shown)?;
            }
            None => {
                present(&mut canvas, &mut texture, &creator, &view, &fonts, lines.clone(), &mut text_texture, &mut text_shown)?;
                last_view = view;
                last_lines = lines;
            }
        }
        if let Some(text) = speed.overlay(now) {
            overlay(&mut canvas, &text)?;
        }
        if game.paused || focus_lost {
            overlay(&mut canvas, "PAUSED")?;
        }
        canvas.present();
        if !vsync || focus_lost {
            std::thread::sleep(Duration::from_millis(if focus_lost { 10 } else { 2 }));
        }
    }
}

/// What follows a story sequence.
enum AfterMovie {
    /// The intro: the game starts
    NewGame,
    /// After a level: the teleport's fade into the next
    Teleport,
    /// A movie from the level selection, the ending: the menu
    Menu,
}

/// A level's start view for the level selection: the window after the
/// first frame of the level (seed 1: random placements as in the tests).
fn start_view(scripts: &[quagmire_core::level::Script], n: i16, assets: &Assets) -> Result<Canvas> {
    let mut g = Game::new(scripts.to_vec(), 1);
    g.count_deaths = true;
    g.start_level(n, &Input::default());
    g.frame(&Input { ticks: 1000, ..Input::default() });
    let mut s = render::Screen::new();
    s.update(&g, assets)?;
    Ok(s.window)
}

/// Keep a game under way for Continue.
fn keep(game: &Game, screen: &render::Screen, timeline: &mut timeline::Timeline) {
    if game.playing && !game.game_over && !game.finished {
        if let Err(e) = save::save(game, screen, timeline) {
            eprintln!("saving the game: {e:#}");
        }
    }
}

/// Quit the program, keeping a game under way.
fn quit(game: &Game, screen: &render::Screen, timeline: &mut timeline::Timeline) -> Result<()> {
    keep(game, screen, timeline);
    Ok(())
}

/// A picture with its texts, at twice the size (for screenshots).
fn with_text(w: &Canvas, fonts: &text::Fonts, lines: &[text::Line]) -> Canvas {
    let rgba = fonts.draw(lines, 2);
    let mut big = Canvas::new(WIDTH * 2, HEIGHT * 2);
    for y in 0..HEIGHT * 2 {
        for x in 0..WIDTH * 2 {
            let p = w.rgb[(y / 2) * WIDTH + x / 2];
            let t = &rgba[(y * WIDTH * 2 + x) * 4..][..4];
            let a = t[3] as u32;
            big.rgb[y * WIDTH * 2 + x] = std::array::from_fn(|i| ((t[i] as u32 * a + p[i] as u32 * (255 - a)) / 255) as u8);
        }
    }
    big
}

/// The picture and its texts into the window (not yet shown: overlays may
/// follow, then `canvas.present()`). The texts are drawn at the window's
/// resolution: k window pixels per picture pixel; their texture is made
/// again only when they change.
#[allow(clippy::too_many_arguments)]
fn present<'a>(
    canvas: &mut sdl3::render::WindowCanvas,
    texture: &mut sdl3::render::Texture,
    creator: &'a sdl3::render::TextureCreator<sdl3::video::WindowContext>,
    picture: &Canvas,
    fonts: &text::Fonts,
    lines: Vec<text::Line>,
    text_texture: &mut Option<(sdl3::render::Texture<'a>, usize)>,
    text_shown: &mut Option<(Vec<text::Line>, usize)>,
) -> Result<()> {
    texture.with_lock(None, |buf: &mut [u8], pitch: usize| {
        for (y, line) in picture.rgb.chunks_exact(WIDTH).enumerate() {
            for (x, p) in line.iter().enumerate() {
                buf[y * pitch + x * 3..y * pitch + x * 3 + 3].copy_from_slice(p);
            }
        }
    })?;
    canvas.set_draw_color(sdl3::pixels::Color::RGB(0, 0, 0));
    canvas.clear();
    canvas.copy(texture, None, None)?;
    let (ow, oh) = canvas.output_size()?;
    let k = ((ow as usize / WIDTH).min(oh as usize / HEIGHT)).max(1);
    if text_shown.as_ref() != Some(&(lines.clone(), k)) {
        if text_texture.as_ref().is_none_or(|t| t.1 != k) {
            let mut t = creator.create_texture_streaming(PixelFormat::ABGR8888, (WIDTH * k) as u32, (HEIGHT * k) as u32)?;
            t.set_blend_mode(sdl3::render::BlendMode::Blend);
            *text_texture = Some((t, k));
        }
        let rgba = fonts.draw(&lines, k);
        if let Some((t, _)) = text_texture {
            t.update(None, &rgba, WIDTH * k * 4)?;
        }
        *text_shown = Some((lines, k));
    }
    if let Some((t, _)) = text_texture {
        canvas.copy(t, None, None)?;
    }
    Ok(())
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

/// The mouse for aiming (the only use of its place in play). The original's
/// window sits at line 68 of a 480-line screen and `GetMouse` reaches
/// above and below it: the 17 aim bands (seg5:0x5e7a) span the screen,
/// v from -68 to 411, the lowest ones only below the window. The port's
/// window is just the picture, so its height stands for the screen's:
/// every aim is reached inside it.
fn aim_mouse((h, v): (i16, i16)) -> (i16, i16) {
    const TOP: i32 = 68;
    const SCREEN: i32 = 480;
    (h, (i32::from(v) * SCREEN / HEIGHT as i32 - TOP) as i16)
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

#[cfg(test)]
mod tests {
    /// The picture's top reaches the highest aim band, its bottom the
    /// lowest (bands of 480 / 17 = 28: aim 1 below v = -22, aim 17 from
    /// v = 398).
    #[test]
    fn every_aim_inside_the_window() {
        assert!(super::aim_mouse((0, 0)).1 < 28 - 50);
        assert!(super::aim_mouse((0, super::HEIGHT as i16 - 1)).1 >= 16 * 28 - 50);
    }
}
