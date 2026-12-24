//! Ouro Quagmire: Quagmire and its sequel Sammy the Cyclebot.
//!
//! Usage: ouro-quagmire [pack] [--debug] [--level N] [--screenshot out.bmp]
//! Without arguments the game library (`games.rs`, ouro-ui's library):
//! both games' packs are built into the program, the fan datasets added
//! there are loaded over them. A pack from the command line,
//! `QUAGMIRE_DATA`, or `ouro-quagmire-data.zip` next to the program or in
//! the current folder plays that pack directly (Sammy's pack: Sammy,
//! `sammy_play`). `--level N` starts in level N;
//! `--screenshot FILE` writes level N's picture and quits, with
//! `--frames F` the screen after F frames without input. Esc quits.
//! `--debug` shows the Debug submenu in the main menu (the platform-edge
//! and crawler options). `--catalogue quagmire|sammy` prints the
//! catalogue fan packs for the game are checked against (ouro-pack) and
//! quits: the pack library keeps these.

mod audio;
mod credits;
mod fade;
mod games;
mod get_packs;
mod keys;
mod menu;
mod movie;
mod options;
mod pad;
mod records;
mod render;
mod sammy;
mod sammy_help;
mod sammy_note;
mod sammy_play;
mod sammy_screen;
mod sammy_style;
mod save;
mod settings;
mod speed;
mod style;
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
use sdl3::sys::render::{SDL_LOGICAL_PRESENTATION_INTEGER_SCALE, SDL_LOGICAL_PRESENTATION_LETTERBOX};

use render::{Assets, Canvas, HEIGHT, WIDTH};

/// The data pack built into the program.
/// Quagmire's screen for ouro-ui's screens.
const QUAGMIRE_SCREEN: ouro_ui::Rect = ouro_ui::Rect::new(0, 0, WIDTH as i32, HEIGHT as i32);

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

pub(crate) fn write_bmp(path: &str, c: &Canvas) -> Result<()> {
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

const HELP: &str = "\
Ouro Quagmire: Quagmire (1993) and Sammy the Cyclebot (1995), the Mac games
by Tony Small, for modern systems.

usage: ouro-quagmire [PACK] [--level N]
       ouro-quagmire --version | --help
       ouro-quagmire --catalogue quagmire|sammy

Without arguments the game library opens: choose Quagmire or Sammy the
Cyclebot. PACK (a data pack made by ouro-quagmire-extract; so do
QUAGMIRE_DATA and ouro-quagmire-data.zip next to the program) or --level N
start that game directly. OURO_PREFS=FOLDER keeps the settings, records,
kept games and packs in FOLDER. --catalogue prints the list of the game's
files that fan packs are checked against (for the pack library).

Esc opens the menu, Backspace the timeline to rewind; the keys and the
gamepad's buttons can be changed in the options (Set Controls).";

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        // a Windows test build adds its date and commit (OURO_BUILD, set by windows.yml);
        // only shown here: packs are checked against the plain version
        println!("ouro-quagmire {}{}", env!("CARGO_PKG_VERSION"), option_env!("OURO_BUILD").unwrap_or(""));
        return Ok(());
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    if let Some(at) = args.iter().position(|a| a == "--catalogue") {
        let game = args.get(at + 1).ok_or_else(|| anyhow!("--catalogue quagmire|sammy"))?;
        print!("{}", games::catalogue_text(game)?);
        return Ok(());
    }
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
                menu_page = Some(args.get(i + 1).cloned().ok_or_else(|| anyhow!("--menu main|levels|levels-intro|levels-locked|options|controls|debug"))?);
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
    // no pack, level or picture asked for: the game library
    if pack_arg.is_none() && number.is_none() && screenshot.is_none() && menu_page.is_none() {
        return library(&pack_bytes(None)?, debug);
    }
    let files = games::GameFiles::plain(quagmire_data::pack::read_zip(&pack_bytes(pack_arg.as_deref())?)?);
    if sammy::is_sammy(&files) {
        return sammy_play::run(&files, number, screenshot.as_deref(), frames, menu_page.as_deref());
    }
    let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"]))?;
    let mut assets = Assets::of(&files)?;
    // the game sets it from the settings; the screenshots from `--edge`
    assets.set_edge(edge.unwrap_or_default());
    let movies = movie::load(&files);
    let count = scripts.len() as i16;
    let number = number.map(|n| n.clamp(1, count));

    let start = start_quagmire;
    if let (Some(out), Some(page)) = (&screenshot, &menu_page) {
        let fonts = text::Fonts::load();
        let mut m = menu::Menu::new(scripts.iter().map(|s| s.name.clone()).collect());
        m.debug = debug || page == "debug";
        m.settings.edge = edge.unwrap_or_default();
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
        if matches!(page.as_str(), "options" | "debug" | "controls") {
            // New Game, Levels, Options
            m.key(Scancode::Down);
            m.key(Scancode::Down);
            m.key(Scancode::Return);
        }
        if page == "controls" {
            // Sound, Scaling, Full Screen, Set Controls...; jump on the up arrow
            for _ in 0..3 {
                m.key(Scancode::Down);
            }
            m.key(Scancode::Return);
            for _ in 0..4 {
                m.key(Scancode::Down);
            }
            m.key(Scancode::Return);
            m.key(Scancode::Up);
        }
        let mut c = Canvas::scaled(WIDTH, HEIGHT, assets.scale);
        let preview = match m.chosen() {
            Some(menu::Entry::Level(n)) => Some(start_view(&scripts, n, &assets, &fonts)?),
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
        let look = games::Look::of(games::GameId::Quagmire, &files);
        let theme = games::Styled { look: &look, fonts: &fonts };
        let lines = m.draw(&theme, &mut c, &assets, None, &records::Records::default(), preview.as_ref(), |c| credits.draw(c, end, &assets, &fonts));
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
        let mut screen = render::Screen::at(assets.scale);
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
    let mut sys = Sys::open()?;
    let open = match number {
        Some(n) => Open::Level(n),
        None => Open::Menu,
    };
    play_quagmire(&mut sys, &files, assets, movies, open, Mode { debug, from_library: false }).map(|_| ())
}

/// The game library, then the game chosen, and back (ouro-ui's library,
/// `games.rs`): both games' packs built in, the datasets switched on over
/// them.
fn library(quagmire: &[u8], debug: bool) -> Result<()> {
    let packs = games::Packs::load(quagmire)?;
    let fonts = text::Fonts::load();
    let mut sys = Sys::open()?;
    loop {
        let exit = match games::run(&mut sys, &packs, &fonts)? {
            games::Choice::Quit => return Ok(()),
            games::Choice::Play(games::GameId::Quagmire, start) => {
                let files = packs.files(games::GameId::Quagmire);
                let mut assets = Assets::of(&files)?;
                assets.set_edge(settings::Settings::load().edge);
                let movies = movie::load(&files);
                let open = match start {
                    games::Start::Continue => Open::Continue,
                    games::Start::New => Open::NewGame,
                    games::Start::Menu => Open::Menu,
                };
                play_quagmire(&mut sys, &files, assets, movies, open, Mode { debug, from_library: true })?
            }
            games::Choice::Play(games::GameId::Sammy, start) => {
                let open = match start {
                    games::Start::Menu => sammy_play::Open::Menu,
                    games::Start::Continue => sammy_play::Open::Continue,
                    games::Start::New => sammy_play::Open::NewGame,
                };
                sammy_play::play_from_library(&mut sys, &packs.files(games::GameId::Sammy), open)?
            }
        };
        if exit == Exit::Quit {
            return Ok(());
        }
    }
}

/// The window and SDL, shared by the library and the games.
pub(crate) struct Sys {
    pub sdl: sdl3::Sdl,
    _video: sdl3::VideoSubsystem,
    pub canvas: sdl3::render::WindowCanvas,
    pub events: sdl3::EventPump,
    /// The picture is shown at the display's rate
    pub vsync: bool,
    /// Test aids across all screens: OURO_KEYS="120:Down 130:Return"
    /// presses keys at those passes of the screens' loops (counted
    /// together); OURO_SHOT=file.bmp OURO_SHOT_AT=n saves the picture last
    /// shown after pass n (with its texts, at twice its size) and quits.
    /// The shot is the port's own picture, not read back from the
    /// renderer: SDL's `read_pixels` after a present can give an older
    /// frame (it gave the title's first one 170 passes on)
    script: Vec<(u64, Scancode)>,
    shot: Option<(String, u64)>,
    pub pass: u64,
}

impl Sys {
    /// Keep the mouse to the game (`on`) or let it go. While a game runs
    /// the mouse aims and its button throws: SDL's relative mode hides the
    /// cursor, keeps it in the window and gives every click to the game
    /// (a click beside the picture would otherwise switch to another
    /// program, or with a plain grab be lost; Port improvements). SDL
    /// still keeps the position (constrained to the window), which the
    /// aim reads. The menus, a pause and a lost focus let it go.
    pub fn grab_mouse(&mut self, on: bool) {
        let mouse = self.sdl.mouse();
        if mouse.relative_mouse_mode(self.canvas.window()) != on {
            mouse.set_relative_mouse_mode(self.canvas.window(), on);
        }
    }

    /// A window of twice the library's size (Sammy's screen), resizable.
    pub fn open() -> Result<Sys> {
        // in relative mode (`grab_mouse`) the mouse moves as fast as the
        // system's cursor, not by its raw counts
        sdl3::hint::set("SDL_MOUSE_RELATIVE_SYSTEM_SCALE", "1");
        let sdl = sdl3::init()?;
        let video = sdl.video()?;
        let window = video.window("Ouro Quagmire", 2 * games::WIDTH as u32, 2 * games::HEIGHT as u32).resizable().high_pixel_density().position_centered().build()?;
        let canvas = window.into_canvas();
        // SAFETY: the renderer is alive
        let vsync = unsafe { sdl3::sys::render::SDL_SetRenderVSync(canvas.raw(), 1) };
        let events = sdl.event_pump()?;
        let shot_at = std::env::var("OURO_SHOT_AT").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
        let shot = std::env::var("OURO_SHOT").ok().map(|f| (f, shot_at));
        KEEP_SHOWN.store(shot.is_some(), std::sync::atomic::Ordering::Relaxed);
        Ok(Sys { sdl, _video: video, canvas, events, vsync, script: key_script(), shot, pass: 0 })
    }

    /// The picture of `width` x `height` in the window as the settings say:
    /// scaled by whole multiples, as large as the window allows or not at
    /// all (then placed by [`present`] each pass), full screen or not.
    pub fn display(&mut self, width: usize, height: usize, s: &settings::Settings) {
        ORIGINAL_SIZE.store(s.scaling == settings::Scaling::Original, std::sync::atomic::Ordering::Relaxed);
        WHOLE.store(s.scaling == settings::Scaling::Whole, std::sync::atomic::Ordering::Relaxed);
        let mode = if s.scaling == settings::Scaling::Whole { SDL_LOGICAL_PRESENTATION_INTEGER_SCALE } else { SDL_LOGICAL_PRESENTATION_LETTERBOX };
        let _ = self.canvas.set_logical_size(width as u32, height as u32, mode);
        self.canvas.set_viewport(None);
        let _ = self.canvas.window_mut().set_fullscreen(s.fullscreen);
    }

    /// A pass of a screen's loop begins: the test keys due now are sent;
    /// true when the test shot was taken (the program ends).
    pub fn step(&mut self) -> Result<bool> {
        self.pass += 1;
        push_script_keys(&mut self.script, self.pass, &self.sdl, &self.canvas)?;
        if let Some((path, at)) = &self.shot
            && self.pass == *at
        {
            match SHOWN.with(|s| s.borrow_mut().take()) {
                Some((picture, lines)) => write_bmp(path, &with_text(&picture, &text::Fonts::load(), &lines))?,
                // nothing shown through `present` yet
                None => self.canvas.read_pixels(None)?.save_bmp(path)?,
            }
            eprintln!("shot after {} passes", self.pass);
            return Ok(true);
        }
        Ok(false)
    }
}

/// How Quagmire is entered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Open {
    /// The title and menu
    Menu,
    /// The saved game (the menu if there is none)
    Continue,
    /// New Game: the intro, then level 1
    NewGame,
    /// `--level N`
    Level(i16),
}

/// Where a game was left to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Exit {
    /// Back to the game library
    Library,
    /// The program ends
    Quit,
}

#[derive(Clone, Copy)]
struct Mode {
    /// `--debug`: the Debug submenu
    debug: bool,
    /// Started from the library: Escape on the title goes back to it
    from_library: bool,
}

/// A new game of Quagmire into level `level` (New Game: 1), by the ports'
/// rules.
fn start_quagmire(game: &mut Game, level: Option<i16>) {
    // a fresh game: from the menu during a game nothing of the old level
    // stays (a projectile in flight, the sprites' list; the original's
    // New Game comes from its title, where nothing is under way). The
    // random numbers go on from where they were.
    *game = Game::new(std::mem::take(&mut game.scripts), game.rng.seed);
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
}

/// OURO_KEYS="120:Down 130:Return": keys pressed at those passes of the
/// screens' loops (a test aid), last first.
fn key_script() -> Vec<(u64, Scancode)> {
    let mut script: Vec<(u64, Scancode)> = std::env::var("OURO_KEYS")
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|t| t.split_once(':').and_then(|(n, k)| Some((n.parse().ok()?, Scancode::from_name(k)?))))
        .collect();
    script.reverse();
    script
}

/// The script's keys due at `pass`, as key events.
fn push_script_keys(script: &mut Vec<(u64, Scancode)>, pass: u64, sdl: &sdl3::Sdl, canvas: &sdl3::render::WindowCanvas) -> Result<()> {
    let sender = sdl.event()?;
    while script.last().is_some_and(|(n, _)| *n <= pass) {
        let (_, sc) = script.pop().unwrap_or((0, Scancode::Escape));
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
    Ok(())
}

/// Quagmire in the window: the title and menu, the game, the story
/// sequences, until the program is left or (from the library) Escape on
/// the title goes back.
fn play_quagmire(sys: &mut Sys, files: &games::GameFiles, mut assets: Assets, movies: std::collections::BTreeMap<String, quagmire_core::movie::Script>, open: Open, mode: Mode) -> Result<Exit> {
    let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"]))?;
    let number = match open {
        Open::Level(n) => Some(n),
        _ => None,
    };
    let debug = mode.debug;
    let start = start_quagmire;
    let mut settings = settings::Settings::load();
    sys.display(WIDTH, HEIGHT, &settings);
    sys.canvas.window_mut().set_title("Quagmire")?;
    let creator = sys.canvas.texture_creator();
    let mut texture = creator.create_texture_streaming(PixelFormat::RGB24, WIDTH as u32, HEIGHT as u32)?;
    texture.set_scale_mode(ScaleMode::Nearest);
    let mut audio = audio::Audio::open(&sys.sdl, audio::load(files));
    audio.on = settings.sound;
    // the library's Continue and Play
    let mut pending = match open {
        Open::Continue => Some(menu::Action::Continue),
        Open::NewGame => Some(menu::Action::NewGame),
        _ => None,
    };
    let clock = Instant::now();
    // `TickCount`: 60ths of a second; any start will do
    let ticks = || 1000 + (clock.elapsed().as_micros() * 60 / 1_000_000) as i32;
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs() as u32) | 1;
    let names: Vec<String> = scripts.iter().map(|s| s.name.clone()).collect();
    let mut game = Game::new(scripts, seed);
    // straight into a level with --level, else the menu over the title
    let all_scripts = game.scripts.clone();
    let mut records = records::Records::load();
    let mut credits = credits::Credits::new();
    let mut previews: std::collections::BTreeMap<i16, Canvas> = std::collections::BTreeMap::new();
    let mut stills: std::collections::BTreeMap<&str, Option<Canvas>> = std::collections::BTreeMap::new();
    let mut menu = menu::Menu::new(names);
    menu.settings = settings;
    menu.debug = debug;
    assets.set_edge(settings.edge);
    let mut pad = pad::Pad::new(&sys.sdl);
    menu.saved = save::exists(save::QUAGMIRE);
    let mut in_menu = number.is_none();
    menu.from_library = mode.from_library;
    if let Some(n) = number {
        start(&mut game, Some(n));
    }
    let mut menu_canvas = Canvas::scaled(WIDTH, HEIGHT, assets.scale);
    // the game behind the menu
    let mut behind = (Canvas::scaled(WIDTH, HEIGHT, assets.scale), Vec::new());
    let mut timeline = timeline::Timeline::default();
    let sender = sys.sdl.event()?;
    let mut in_timeline = false;
    // the timeline's screen (ouro-ui) in Quagmire's look
    let mut timeline_view = ouro_ui::timeline::Timeline::default();
    let look = games::Look::of(games::GameId::Quagmire, files);

    let mut speed = speed::Speed::default();
    let mut title_serial = None;
    let fonts = text::Fonts::load();
    let mut screen = render::Screen::at(assets.scale);
    // the texts at the window's resolution: k window pixels per picture pixel
    let mut text_texture: Option<(sdl3::render::Texture, usize)> = None;
    let mut text_shown: Option<(Vec<text::Line>, usize)> = None;
    let mut menu_before = None;
    let mut focus_lost = false;
    let mut next = Instant::now();
    // the fades (fade.rs): from the picture last shown
    let mut fading: Option<fade::Fade> = None;
    let mut last_view = Canvas::scaled(WIDTH, HEIGHT, assets.scale);
    // the picture shown, drawn anew each pass into the same memory
    let mut view = Canvas::scaled(WIDTH, HEIGHT, assets.scale);
    let mut last_lines: Vec<text::Line> = Vec::new();
    // a story sequence playing (movie.rs), and what follows it
    let mut player: Option<movie::Player> = None;
    let mut after_movie = AfterMovie::Menu;
    loop {
        if sys.step()? {
            eprintln!("{:.2} s, {} game frames", clock.elapsed().as_secs_f32(), game.frames);
            return Ok(Exit::Quit);
        }
        let mut action = pending.take();
        for e in sys.events.poll_iter() {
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
                    window_id: sys.canvas.window().id(),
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
                Event::KeyDown { scancode: Some(sc), .. } if in_timeline => match timeline::screen::key(&mut timeline_view, &timeline, sc) {
                    Some(ouro_ui::timeline::Choice::Play(k)) => match timeline.restore(k, &all_scripts, assets.scale) {
                        Ok((g, s)) => {
                            game = g;
                            screen = s;
                            in_timeline = false;
                        }
                        Err(e) => eprintln!("rewind: {e:#}"),
                    },
                    Some(ouro_ui::timeline::Choice::Back) => in_timeline = false,
                    None => {}
                },
                Event::MouseButtonDown { x, y, .. } if in_timeline => {
                    if let Some(ouro_ui::timeline::Choice::Play(k)) = timeline::screen::mouse(&mut timeline_view, &timeline, play_mouse(&sys.canvas, x, y), true, QUAGMIRE_SCREEN) {
                        match timeline.restore(k, &all_scripts, assets.scale) {
                            Ok((g, s)) => {
                                game = g;
                                screen = s;
                                in_timeline = false;
                            }
                            Err(e) => eprintln!("rewind: {e:#}"),
                        }
                    }
                }
                // Backspace (the Mac's Delete) in play: the timeline
                Event::KeyDown { scancode: Some(Scancode::Backspace), repeat: false, .. } if !in_menu => {
                    timeline_view.open(&timeline.tree(), timeline.current());
                    in_timeline = true;
                }
                Event::KeyDown { scancode: Some(sc), repeat: false, .. } if in_menu => action = action.or(menu.key(sc)),
                Event::KeyDown { scancode: Some(sc), .. } if in_menu && matches!(sc, Scancode::Up | Scancode::Down | Scancode::PageUp | Scancode::PageDown) => {
                    action = action.or(menu.key(sc));
                }
                Event::MouseMotion { x, y, .. } if in_menu => {
                    let (h, v) = play_mouse(&sys.canvas, x, y);
                    action = action.or(menu.mouse(h, v, false));
                }
                Event::MouseButtonDown { x, y, .. } if in_menu => {
                    let (h, v) = play_mouse(&sys.canvas, x, y);
                    action = action.or(menu.mouse(h, v, true));
                }
                Event::MouseWheel { y, .. } if in_menu => menu.wheel(y),
                // Escape opens the menu (the game waits behind it)
                Event::KeyDown { keycode: Some(Keycode::Escape), repeat: false, .. } => {
                    in_menu = true;
                    menu.open(true, false);
                    // darkened, with its texts, as Sammy's
                    behind = (fade::dim(&screen.window, 0.4), fade::dim_lines(&screen.lines(&game, &fonts), 0.4));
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
                timeline_view.open(&timeline.tree(), timeline.current());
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
            Some(menu::Action::Settings(new)) => {
                if new.edge != settings.edge {
                    assets.set_edge(new.edge);
                    screen.refresh_edge(&game, &assets)?;
                    // the level list's start pictures, made with the old sheet
                    previews.clear();
                }
                if (new.scaling, new.fullscreen) != (settings.scaling, settings.fullscreen) {
                    sys.display(WIDTH, HEIGHT, &new);
                }
                audio.on = new.sound;
                settings = new;
                settings.save();
            }
            Some(menu::Action::Quit) => return quit(&game, &screen, &mut timeline),
            Some(menu::Action::Games) => return Ok(Exit::Library),
            Some(menu::Action::Continue) => match save::load(save::QUAGMIRE, &all_scripts, assets.scale) {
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
            present(&mut sys.canvas, &mut texture, &creator, &c, &fonts, l.clone(), &mut text_texture, &mut text_shown)?;
            if focus_lost {
                overlay(&mut sys.canvas, "PAUSED")?;
            }
            sys.canvas.present();
            if !sys.vsync || focus_lost {
                std::thread::sleep(Duration::from_millis(if focus_lost { 10 } else { 2 }));
            }
            if done {
                player = None;
                last_view = c;
                last_lines = l;
                // the movie ended faded out: what follows fades in from black
                let black = Canvas::scaled(WIDTH, HEIGHT, assets.scale);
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
            if c.logical() != (WIDTH, HEIGHT) || c.scale != assets.scale {
                c = Canvas::scaled(WIDTH, HEIGHT, assets.scale);
            }
            let theme = games::Styled { look: &look, fonts: &fonts };
            let lines = timeline::screen::draw::<render::Screen>(&timeline_view, &mut timeline, &theme, &mut c, QUAGMIRE_SCREEN);
            menu_canvas = c;
            present(&mut sys.canvas, &mut texture, &creator, &menu_canvas, &fonts, lines, &mut text_texture, &mut text_shown)?;
            sys.canvas.present();
            std::thread::sleep(Duration::from_millis(8));
            next = Instant::now();
            continue;
        }
        sys.grab_mouse(!in_menu && !in_timeline && !game.paused && !focus_lost);
        if in_menu {
            let lines = {
                let behind = menu.game.then_some((&behind.0, &behind.1[..]));
                let pic = menu_canvas.clone();
                let mut c = pic;
                let preview = match menu.chosen() {
                    Some(menu::Entry::Level(n)) => {
                        if !previews.contains_key(&n) {
                            previews.insert(n, start_view(&all_scripts, n, &assets, &fonts)?);
                        }
                        previews.get(&n)
                    }
                    Some(menu::Entry::Movie(name)) => stills.entry(name).or_insert_with(|| movie::still(name, &movies, &assets)).as_ref(),
                    None => None,
                };
                let now = Instant::now();
                let theme = games::Styled { look: &look, fonts: &fonts };
                let l = menu.draw(&theme, &mut c, &assets, behind, &records, preview, |c| {
                    credits.update(now);
                    credits.draw(c, now, &assets, &fonts);
                });
                menu_canvas = c;
                l
            };
            last_view = menu_canvas.clone();
            last_lines = lines.clone();
            present(&mut sys.canvas, &mut texture, &creator, &menu_canvas, &fonts, lines, &mut text_texture, &mut text_shown)?;
            sys.canvas.present();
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
            let mouse = sys.events.mouse_state();
            let (pad_held, pad_throw) = pad.actions(&settings.pad);
            let (h, v) = aim_mouse(play_mouse(&sys.canvas, mouse.x(), mouse.y()));
            let input = Input {
                keymap: keys::play_keymap(&sys.events.keyboard_state(), &settings.keys, &game.keys, &pad_held),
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
                    Some(MenuCommand::Sound) => {
                        settings.sound = !settings.sound;
                        audio.on = settings.sound;
                        menu.settings = settings;
                        settings.save();
                    }
                    Some(MenuCommand::Abort) => {
                        // leaving the game keeps it for Continue
                        keep(&game, &screen, &mut timeline);
                        game.playing = false;
                        in_menu = true;
                        menu.open(false, save::exists(save::QUAGMIRE));
                    }
                    None => {}
                }
            }
            menu_before = game.menu;
            if let Some(what) = game.unported.take() {
                eprintln!("not ported yet: {what}");
            }
            if game.finished || (game.game_over && audio.status() == [-1, -1]) {
                save::remove(save::QUAGMIRE);
                game.finished = false;
                game.game_over = false;
                in_menu = true;
                menu.open(false, save::exists(save::QUAGMIRE));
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
            sys.canvas.window_mut().set_title(&format!("Quagmire - Level {} {}", game.level.number, game.level.name))?;
            title_serial = Some(game.picture_serial);
        }
        let lines = screen.lines(&game, &fonts);
        screen.between_into(alpha, &game, &assets, &mut view);
        match fading.as_ref().and_then(|f| f.show(Instant::now())) {
            Some(fade::Show::Old(c, l, b)) => {
                let (c, l) = (fade::dim(c, b), fade::dim_lines(l, b));
                present(&mut sys.canvas, &mut texture, &creator, &c, &fonts, l, &mut text_texture, &mut text_shown)?;
            }
            Some(fade::Show::New(b)) => {
                let (c, l) = (fade::dim(&view, b), fade::dim_lines(&lines, b));
                present(&mut sys.canvas, &mut texture, &creator, &c, &fonts, l, &mut text_texture, &mut text_shown)?;
            }
            None => {
                present(&mut sys.canvas, &mut texture, &creator, &view, &fonts, lines.clone(), &mut text_texture, &mut text_shown)?;
                // the picture kept by swapping: `view` is drawn anew next pass
                std::mem::swap(&mut last_view, &mut view);
                last_lines = lines;
            }
        }
        if let Some(text) = speed.overlay(now) {
            overlay(&mut sys.canvas, &text)?;
        }
        if game.paused || focus_lost {
            overlay(&mut sys.canvas, "PAUSED")?;
        }
        sys.canvas.present();
        if !sys.vsync || focus_lost {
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
fn start_view(scripts: &[quagmire_core::level::Script], n: i16, assets: &Assets, fonts: &text::Fonts) -> Result<Canvas> {
    let mut g = Game::new(scripts.to_vec(), 1);
    g.count_deaths = true;
    g.start_level(n, &Input::default());
    g.frame(&Input { ticks: 1000, ..Input::default() });
    let mut s = render::Screen::at(assets.scale);
    s.update(&g, assets)?;
    // with the status bar's texts (the level's name), as in play
    Ok(with_text(&s.window, fonts, &s.lines(&g, fonts)))
}

/// Keep a game under way for Continue.
fn keep(game: &Game, screen: &render::Screen, timeline: &mut timeline::Timeline) {
    if game.playing && !game.game_over && !game.finished {
        if let Err(e) = save::save(save::QUAGMIRE, game, screen, timeline) {
            eprintln!("saving the game: {e:#}");
        }
    }
}

/// Quit the program, keeping a game under way.
fn quit(game: &Game, screen: &render::Screen, timeline: &mut timeline::Timeline) -> Result<Exit> {
    keep(game, screen, timeline);
    Ok(Exit::Quit)
}

/// A picture with its texts, at twice the original's size or at the
/// picture's scale when that is more (for screenshots and the previews):
/// the texts drawn at that resolution.
pub(crate) fn with_text(w: &Canvas, fonts: &text::Fonts, lines: &[text::Line]) -> Canvas {
    let (width, height) = w.logical();
    let k = w.scale.max(2);
    let rgba = fonts.draw_sized(lines, k, width, height);
    let mut big = Canvas::scaled(width, height, k);
    for y in 0..big.height {
        for x in 0..big.width {
            // the picture's pixel under (x, y): enlarged by k / its scale
            let p = w.rgb[(y * w.scale / k) * w.width + x * w.scale / k];
            let t = &rgba[(y * big.width + x) * 4..][..4];
            let a = t[3] as u32;
            big.rgb[y * big.width + x] = std::array::from_fn(|i| ((t[i] as u32 * a + p[i] as u32 * (255 - a)) / 255) as u8);
        }
    }
    big
}

/// A test shot is asked for: [`present`] keeps what it shows.
static KEEP_SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The picture at its original size (`Scaling::Original`, set by
/// `Sys::display`): [`present`] places it in the middle of the window.
static ORIGINAL_SIZE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whole multiples (`Scaling::Whole`, set by `Sys::display`): of the
/// picture's own pixels, so a high-res picture stays sharp too; [`present`]
/// makes its size the logical size.
static WHOLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Logical units per pixel of the original, for the mouse ([`play_mouse`]):
/// the picture's scale under `WHOLE`, else 1.
static MOUSE_SCALE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

thread_local! {
    /// The picture and texts [`present`] showed last (only for a test shot).
    static SHOWN: std::cell::RefCell<Option<(Canvas, Vec<text::Line>)>> = const { std::cell::RefCell::new(None) };
}

/// The picture and its texts into the window (not yet shown: overlays may
/// follow, then `canvas.present()`). The texts are drawn at the window's
/// resolution: k window pixels per picture pixel; their texture is made
/// again only when they change.
#[allow(clippy::too_many_arguments)]
pub(crate) fn present<'a>(
    canvas: &mut sdl3::render::WindowCanvas,
    texture: &mut sdl3::render::Texture<'a>,
    creator: &'a sdl3::render::TextureCreator<sdl3::video::WindowContext>,
    picture: &Canvas,
    fonts: &text::Fonts,
    lines: Vec<text::Line>,
    text_texture: &mut Option<(sdl3::render::Texture<'a>, usize)>,
    text_shown: &mut Option<(Vec<text::Line>, usize)>,
) -> Result<()> {
    if KEEP_SHOWN.load(std::sync::atomic::Ordering::Relaxed) {
        SHOWN.with(|s| *s.borrow_mut() = Some((picture.clone(), lines.clone())));
    }
    // the picture's size in the original's pixels (Quagmire's 512 x 364,
    // Sammy's 640 x 480): the logical size, the texts' and the mouse's;
    // the texture has the picture's own pixels (that size times its scale)
    let (width, height) = picture.logical();
    if (texture.width(), texture.height()) != (picture.width as u32, picture.height as u32) {
        *texture = creator.create_texture_streaming(PixelFormat::RGB24, picture.width as u32, picture.height as u32)?;
    }
    texture.with_lock(None, |buf: &mut [u8], pitch: usize| {
        picture.copy_rows_into(buf, pitch);
    })?;
    // the original size: the logical size is the window's in points (one
    // point one unit) and the picture a viewport of its size in the middle;
    // SDL then also takes the mouse relative to it. Each pass, as the
    // window's size can change.
    let original = ORIGINAL_SIZE.load(std::sync::atomic::Ordering::Relaxed);
    // whole multiples: of the picture's own pixels (the logical size is
    // its size; the mouse is divided by its scale)
    let whole = !original && WHOLE.load(std::sync::atomic::Ordering::Relaxed);
    MOUSE_SCALE.store(if whole { picture.scale } else { 1 }, std::sync::atomic::Ordering::Relaxed);
    if !original {
        let wanted = if whole {
            (picture.width as u32, picture.height as u32, SDL_LOGICAL_PRESENTATION_INTEGER_SCALE)
        } else {
            (width as u32, height as u32, SDL_LOGICAL_PRESENTATION_LETTERBOX)
        };
        if canvas.logical_size() != wanted {
            let _ = canvas.set_logical_size(wanted.0, wanted.1, wanted.2);
        }
    }
    if original {
        let (ww, wh) = canvas.window().size();
        let _ = canvas.set_logical_size(ww.max(1), wh.max(1), SDL_LOGICAL_PRESENTATION_LETTERBOX);
        let at = |window: u32, picture: usize| (window as i32 - picture as i32) / 2;
        canvas.set_viewport(sdl3::rect::Rect::new(at(ww, width), at(wh, height), width as u32, height as u32));
    }
    // sharp pixels where the picture is shown at a whole multiple of its
    // own size, else smoothed (linear)
    let (ow, oh) = canvas.output_size()?;
    let shown = if original {
        let per_point = ow as f32 / canvas.window().size().0.max(1) as f32;
        (width as f32 * per_point, height as f32 * per_point)
    } else {
        let mut r = sdl3::sys::rect::SDL_FRect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 };
        // SAFETY: the renderer is alive; the out pointer is valid
        unsafe {
            sdl3::sys::render::SDL_GetRenderLogicalPresentationRect(canvas.raw(), &mut r);
        }
        (r.w, r.h)
    };
    let mode = if smooth(shown, (picture.width, picture.height)) { ScaleMode::Linear } else { ScaleMode::Nearest };
    texture.set_scale_mode(mode);
    canvas.set_draw_color(sdl3::pixels::Color::RGB(0, 0, 0));
    canvas.clear();
    canvas.copy(texture, None, None)?;
    let k = if original {
        // pixels per point (2 on a Retina screen)
        (ow as usize / canvas.window().size().0.max(1) as usize).max(1)
    } else {
        ((ow as usize / width).min(oh as usize / height)).max(1)
    };
    if text_shown.as_ref() != Some(&(lines.clone(), k)) {
        if text_texture.as_ref().is_none_or(|t| t.1 != k) {
            let mut t = creator.create_texture_streaming(PixelFormat::ABGR8888, (width * k) as u32, (height * k) as u32)?;
            t.set_blend_mode(sdl3::render::BlendMode::Blend);
            *text_texture = Some((t, k));
        }
        let rgba = fonts.draw_sized(&lines, k, width, height);
        if let Some((t, _)) = text_texture {
            t.update(None, &rgba, width * k * 4)?;
        }
        *text_shown = Some((lines, k));
    }
    if let Some((t, _)) = text_texture {
        canvas.copy(t, None, None)?;
    }
    Ok(())
}

/// Whether a picture of `pixels` shown at `shown` (window pixels) is to be
/// smoothed: when it is not a whole multiple of its size (Fill, or a
/// high-res picture made smaller).
fn smooth(shown: (f32, f32), pixels: (usize, usize)) -> bool {
    let whole = |shown: f32, pixels: usize| {
        let factor = shown / pixels.max(1) as f32;
        factor >= 1.0 && (factor - factor.round()).abs() < 0.001
    };
    !(whole(shown.0, pixels.0) && whole(shown.1, pixels.1))
}

/// A line of text in a dark box at the top of the play window (SDL's
/// built-in 8x8 font).
pub(crate) fn overlay(canvas: &mut sdl3::render::WindowCanvas, text: &str) -> Result<()> {
    let w = 8.0 * text.len() as f32;
    let width = canvas.logical_size().0.max(1) as f32;
    let (x, y) = ((width - w) / 2.0, 8.0);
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
pub(crate) fn play_mouse(canvas: &sdl3::render::WindowCanvas, x: f32, y: f32) -> (i16, i16) {
    let (mut fx, mut fy) = (0.0f32, 0.0f32);
    // SAFETY: the renderer is alive; the out pointers are valid
    unsafe {
        sdl3::sys::render::SDL_RenderCoordinatesFromWindow(canvas.raw(), x, y, &mut fx, &mut fy);
    }
    original_pixel((fx, fy), MOUSE_SCALE.load(std::sync::atomic::Ordering::Relaxed))
}

/// A point in logical units as a pixel of the original (`scale` units
/// each, beyond the edges too).
fn original_pixel((x, y): (f32, f32), scale: usize) -> (i16, i16) {
    let scale = scale.max(1) as f32;
    ((x / scale).floor() as i16, (y / scale).floor() as i16)
}

#[cfg(test)]
mod tests {
    /// The differences between two games' states as "path: a / b" lines.
    pub(crate) fn state_diff(a: &quagmire_core::game::Game, b: &quagmire_core::game::Game) -> Vec<String> {
        fn diff(path: &str, a: &serde_json::Value, b: &serde_json::Value, out: &mut Vec<String>) {
            match (a, b) {
                (serde_json::Value::Object(x), serde_json::Value::Object(y)) => {
                    for (k, v) in x {
                        diff(&format!("{path}.{k}"), v, y.get(k).unwrap_or(&serde_json::Value::Null), out);
                    }
                }
                (serde_json::Value::Array(x), serde_json::Value::Array(y)) if x.len() == y.len() => {
                    for (i, (v, w)) in x.iter().zip(y).enumerate() {
                        diff(&format!("{path}[{i}]"), v, w, out);
                    }
                }
                _ if a != b => out.push(format!("{path}: {a} / {b}")),
                _ => {}
            }
        }
        let mut out = Vec::new();
        diff("", &serde_json::to_value(a).unwrap(), &serde_json::to_value(b).unwrap(), &mut out);
        out
    }

    /// A level chosen in the menu during a game starts as that level
    /// started fresh: nothing of the old one stays (a projectile in
    /// flight, the sprites' list); only the random numbers go on.
    #[test]
    fn a_level_from_the_menu_starts_fresh() {
        use quagmire_core::game::{Game, Input};
        let files = quagmire_data::pack::read_zip(super::BUNDLED).unwrap();
        let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"])).unwrap();
        let mut played = Game::new(scripts.clone(), 1);
        super::start_quagmire(&mut played, Some(1));
        for k in 0..400 {
            // walking right (D) and throwing now and then
            let mut input = Input { ticks: 1000 + 2 * k, button: k % 20 < 3, mouse: (200, 150), ..Input::default() };
            input.keymap[0] |= 1 << 2;
            played.frame(&input);
        }
        assert!(played.robot.b5 || !played.sprites.is_empty(), "something of level 1 under way");
        super::start_quagmire(&mut played, Some(3));
        let mut fresh = Game::new(scripts, played.rng.seed);
        super::start_quagmire(&mut fresh, Some(3));
        let rest: Vec<String> = state_diff(&played, &fresh).into_iter().filter(|d| !d.starts_with(".rng")).collect();
        assert!(rest.is_empty(), "{rest:#?}");
    }

    /// The picture's top reaches the highest aim band, its bottom the
    /// lowest (bands of 480 / 17 = 28: aim 1 below v = -22, aim 17 from
    /// v = 398).
    #[test]
    fn every_aim_inside_the_window() {
        assert!(super::aim_mouse((0, 0)).1 < 28 - 50);
        assert!(super::aim_mouse((0, super::HEIGHT as i16 - 1)).1 >= 16 * 28 - 50);
    }

    /// Sharp pixels at a whole multiple of the picture's own size (Sammy's
    /// 640 x 480 at scale 2 shown 1:1 or doubled), smoothed otherwise: in
    /// between (Fill), or a picture at scale 2 shown at half its pixels.
    #[test]
    fn smoothed_where_not_a_whole_multiple() {
        assert!(!super::smooth((1280.0, 960.0), (1280, 960)));
        assert!(!super::smooth((2560.0, 1920.0), (1280, 960)));
        assert!(!super::smooth((1024.0, 728.0), (512, 364)));
        assert!(super::smooth((1600.0, 1200.0), (1280, 960)));
        assert!(super::smooth((640.0, 480.0), (1280, 960)), "made smaller");
        assert!(super::smooth((1066.0, 758.0), (512, 364)), "Fill at scale 1");
    }

    /// Whole multiples at scale 2: the logical units are the picture's
    /// pixels, two for each of the original's; beyond the edges the mouse
    /// goes on (negative too).
    #[test]
    fn the_mouse_in_original_pixels() {
        assert_eq!(super::original_pixel((101.0, 57.9), 2), (50, 28));
        assert_eq!(super::original_pixel((-1.0, 0.0), 2), (-1, 0));
        assert_eq!(super::original_pixel((101.5, 57.9), 1), (101, 57));
    }
}
