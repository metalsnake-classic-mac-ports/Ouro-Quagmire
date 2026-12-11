//! Playing Sammy the Cyclebot: from the game library (or with its pack on
//! the command line) into its menu over the title, or straight into a new
//! game (or `--level N`). The menus are the ports' shared screens of
//! ouro-ui in Sammy's look (`crate::games::Styled`): the main menu in the
//! title's box (where the original lists its high scores), the level
//! selection with the level records (`records-sammy.json`), the keys page
//! (the keys and pad buttons are Quagmire's: one setting for both games),
//! and the original's own help screen (`crate::sammy_help`). The original's
//! menu bar (File: New Game, Abort Game, Password Continue, Print
//! Registration Form, Quit; Game: Pause, Sound, Set Controls, Erase High
//! Scores, Help, How to contact the author) is replaced by them as in
//! Quagmire.
//!
//! In play: its 640 x 480 screen (`crate::sammy_screen`), the mouse (or a
//! pad's right stick) aims and throws, sound; the game's frames by its own
//! clock, the picture at the display's rate (sprites drawn in between).
//! Esc (a pad's Start) opens the menu, Backspace (a pad's Back) the
//! timeline, Command-P pauses (and goes on), focus lost pauses. By the
//! ports' rules deaths are counted instead of lives, leaving the game or
//! the program keeps it for Continue (`continue-sammy/`, save.rs), and a
//! snapshot every 5 seconds makes the timeline to rewind (timeline.rs).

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

use ouro_ui::{Ink, Rect};
use sdl3::keyboard::Scancode;

use crate::games::{GameId, Look, Styled, scaled_into, ui_key};
use crate::render::Canvas;
use crate::sammy::{self, Assets, HEIGHT, WIDTH};
use crate::sammy_help::Help;
use crate::sammy_screen::Screen;
use crate::settings::{KEYS, PAD, Settings};
use crate::{Exit, Sys, audio, fade, keys, save, timeline, overlay, pad, play_mouse, present, records, settings, speed, text, with_text, write_bmp};

/// A new game into level `level` (New Game: 1), by the ports' rules.
fn start(game: &mut Game, level: Option<i16>) {
    // a fresh game: from the menu during a game nothing of the old level
    // stays (projectiles, enemies' frames, the sprites' list); the random
    // numbers go on, the ending's widths are set again before a frame
    *game = Game::sammy(std::mem::take(&mut game.scripts), game.rng.seed);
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
/// frames without input, with `--menu PAGE` (main, levels, options,
/// controls) a page of the menus; else the game.
pub fn run(files: &BTreeMap<String, Vec<u8>>, number: Option<i16>, screenshot: Option<&str>, frames: Option<u32>, menu: Option<&str>) -> Result<()> {
    let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy)?;
    let assets = Assets::load_scaled(files, crate::render::draw_scale(), |_| 1)?;
    if let Some(n) = number
        && !scripts.iter().any(|s| s.number == n)
    {
        return Err(anyhow!("no level {n}"));
    }
    if let (Some(out), Some(page)) = (screenshot, menu) {
        return menu_shot(files, &scripts, &assets, page, out);
    }
    if let Some(out) = screenshot {
        let fonts = text::Fonts::load();
        let Some(frames) = frames else {
            let n = number.ok_or_else(|| anyhow!("--screenshot needs --level N (or --frames F)"))?;
            return still(&scripts, n, &assets, out);
        };
        let mut game = Game::sammy(scripts, 1);
        game.ending_widths = assets.ending_widths();
        start(&mut game, number);
        let mut screen = Screen::at(assets.scale);
        screen.update(&game, &assets);
        for k in 0..frames {
            game.frame(&Input { ticks: 1000 + 2 * k as i32, ..Input::default() });
            screen.update(&game, &assets);
            if let Some(what) = game.unported.take() {
                eprintln!("not ported yet: {what}");
            }
        }
        return write_bmp(out, &with_text(&screen.window, &fonts, &screen.lines(&game, &fonts)));
    }
    let mut sys = crate::Sys::open()?;
    let open = match number {
        Some(n) => Open::Level(n),
        None => Open::Menu,
    };
    play(&mut sys, files, scripts, &assets, open, false).map(|_| ())
}

/// How the game is entered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Open {
    Menu,
    Continue,
    NewGame,
    Level(i16),
}

/// From the game library: the menu, or a new game; Esc on the menu goes
/// back to it.
pub fn play_from_library(sys: &mut Sys, files: &BTreeMap<String, Vec<u8>>, open: Open) -> Result<Exit> {
    let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy)?;
    let assets = Assets::load_scaled(files, crate::render::draw_scale(), |_| 1)?;
    play(sys, files, scripts, &assets, open, true)
}

/// A page of the menus as it first shows (the levels: level 15 chosen;
/// the keys: Jump), with the default settings, into `out`.
fn menu_shot(files: &BTreeMap<String, Vec<u8>>, scripts: &[quagmire_core::level::Script], assets: &Assets, page: &str, out: &str) -> Result<()> {
    let fonts = text::Fonts::load();
    let look = Look::scaled(GameId::Sammy, files, assets.scale, |_| 1);
    let theme = Styled { look: &look, fonts: &fonts };
    let levels: Vec<i16> = scripts.iter().map(|s| s.number).filter(|&n| (1..=LEVELS).contains(&n)).collect();
    let names: BTreeMap<i16, String> = scripts.iter().map(|s| (s.number, s.name.clone())).collect();
    let mut menus = Menus {
        page: Page::Main,
        game: false,
        from_library: true,
        saved: false,
        main: main_menu(),
        levels: ouro_ui::levels::Levels::default(),
        options: ouro_ui::options::Options::default(),
        keys: ouro_ui::keys::Keys::default(),
    };
    match page {
        "main" => {}
        // the main menu with entry N chosen (0: New Game)
        p if p.starts_with("main-") => menus.main.select(p[5..].parse().map_err(|_| anyhow!("--menu main-N"))?),
        "levels" => {
            menus.take(Item::Levels, &levels, 15);
        }
        "options" => {
            menus.take(Item::Options, &levels, 1);
        }
        "controls" => {
            menus.page = Page::Keys;
            for _ in 0..4 {
                menus.keys.key(ouro_ui::Key::Down, ACTIONS.len());
            }
        }
        _ => return Err(anyhow!("--menu main|main-N|levels|options|controls")),
    }
    let mut c = Canvas::scaled(WIDTH, HEIGHT, assets.scale);
    let behind = (Canvas::scaled(WIDTH, HEIGHT, assets.scale), Vec::new());
    let lines = draw_menus(&mut menus, &theme, &mut c, assets, &behind, &Settings::default(), &records::Records::default(), &levels, &names, Instant::now(), |n| {
        start_view(scripts, n, assets, &fonts)
    });
    write_bmp(out, &with_text(&c, &fonts, &lines))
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


/// The title's box (picture 128: navy, 192..458 x 191..443), where the
/// original lists its high scores: the main menu goes there.
const BOX: Rect = Rect::new(192, 191, 458, 443);
/// Under the entries: the line "Esc: back to ...".
const HINT_ROOM: i32 = 20;

/// The main menu: large entries spread over the title's sign (as the
/// original's high score list fills it), room for the Esc line under them.
fn main_menu() -> ouro_ui::menu::Menu {
    ouro_ui::menu::Menu { large: true, footer: HINT_ROOM, ..Default::default() }
}
const SCREEN: Rect = Rect::new(0, 0, WIDTH as i32, HEIGHT as i32);
/// The title picture.
const TITLE: i16 = 128;
/// The levels in the selection: 101-110 are no levels of the game
/// (NOTES-Sammy.md: empty, or 100 again; no teleporter leads there).
const LEVELS: i16 = 100;

/// The keys page's rows in the original's order (Set Controls: up above
/// down), as indexes into the bindings, with what each does.
const ACTIONS: [(usize, &str, &str); PAD] = [
    (0, "Left", "Roll left"),
    (1, "Right", "Roll right"),
    (3, "Up", "Climb up"),
    (2, "Down / Duck", "Duck, climb down"),
    (4, "Jump", "Jump; with Special while jumping: hook onto a wire"),
    (5, "Special", "Fly (with fuel), pick up, read notes, teleporters, locks"),
    (6, "Fire", "Fire a projectile (aim with the mouse)"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Resume,
    Continue,
    Timeline,
    NewGame,
    Levels,
    Options,
    Help,
    Quit,
}

enum Page {
    Main,
    Levels,
    /// Sound, scaling, full screen (`crate::options`)
    Options,
    Keys,
    Help(Help),
}

/// Sammy's menus: which page is shown and the shared screens' states.
struct Menus {
    page: Page,
    /// A game is under way behind the menu (Resume first, Esc resumes)
    game: bool,
    /// Started from the game library: Esc on the main page goes back
    from_library: bool,
    /// A game is saved (Continue is offered when none is under way)
    saved: bool,
    main: ouro_ui::menu::Menu,
    levels: ouro_ui::levels::Levels,
    options: ouro_ui::options::Options,
    keys: ouro_ui::keys::Keys,
}

/// What the menus ask the game to do.
enum Action {
    Resume,
    Continue,
    Timeline,
    /// Play on from this snapshot of the timeline
    Rewind(usize),
    NewGame,
    Level(i16),
    /// A setting changed (saved): apply it
    Settings,
    Quit,
    Library,
}

impl Menus {
    fn items(&self) -> Vec<Item> {
        let mut v = Vec::new();
        if self.game {
            v.push(Item::Resume);
            v.push(Item::Timeline);
        } else if self.saved {
            v.push(Item::Continue);
        }
        v.extend([Item::NewGame, Item::Levels, Item::Options, Item::Help, Item::Quit]);
        v
    }

    fn entries(&self) -> Vec<ouro_ui::menu::Entry> {
        self.items()
            .into_iter()
            .map(|i| {
                ouro_ui::menu::Entry::new(match i {
                    Item::Resume => "Resume".to_string(),
                    Item::Continue => "Continue".into(),
                    Item::Timeline => "Timeline".into(),
                    Item::NewGame => "New Game".into(),
                    Item::Levels => "Levels".into(),
                    Item::Options => "Options".into(),
                    Item::Help => "Help".into(),
                    Item::Quit => "Quit".into(),
                })
            })
            .collect()
    }

    /// The main page, the selection on the first entry.
    fn open(&mut self, game: bool) {
        self.page = Page::Main;
        self.game = game;
        self.main.select(0);
    }

    /// Back to the main page on `item`.
    fn back(&mut self, item: Item) {
        self.page = Page::Main;
        self.main.select(self.items().iter().position(|&i| i == item).unwrap_or(0));
    }

    fn take(&mut self, item: Item, levels: &[i16], last: i16) -> Option<Action> {
        match item {
            Item::Resume => Some(Action::Resume),
            Item::Continue => Some(Action::Continue),
            Item::Timeline => Some(Action::Timeline),
            Item::NewGame => Some(Action::NewGame),
            Item::Levels => {
                self.page = Page::Levels;
                let k = levels.iter().position(|&n| n == last).unwrap_or(0);
                self.levels.select(k, SCREEN);
                None
            }
            Item::Options => {
                self.page = Page::Options;
                self.options = ouro_ui::options::Options::default();
                None
            }
            Item::Help => {
                self.page = Page::Help(Help::new());
                None
            }
            Item::Quit => Some(Action::Quit),
        }
    }
}

/// The keys page's rows from the settings.
fn bindings(s: &Settings) -> Vec<ouro_ui::keys::Binding> {
    ACTIONS
        .iter()
        .map(|&(a, name, about)| ouro_ui::keys::Binding {
            action: name.into(),
            key: if a < KEYS { keys::name(s.keys[a]) } else { "Mouse button".into() },
            pad: s.pad[a].label(),
            about: about.into(),
        })
        .collect()
}

const KEY_NOTES: [&str; 2] = ["Aim: the mouse or the right stick, up and down; the left stick moves", "The same keys as Quagmire's (one setting for both games)"];

/// A level's start view for the level selection: the window after the
/// level's first frame (seed 1), its texts (the name box) drawn in.
fn start_view(scripts: &[quagmire_core::level::Script], n: i16, assets: &Assets, fonts: &text::Fonts) -> Canvas {
    let mut game = Game::sammy(scripts.to_vec(), 1);
    start(&mut game, Some(n));
    let mut screen = Screen::at(assets.scale);
    screen.update(&game, assets);
    game.frame(&Input { ticks: 1000, ..Input::default() });
    screen.update(&game, assets);
    with_text(&screen.window, fonts, &screen.lines(&game, fonts))
}

fn play(sys: &mut Sys, files: &BTreeMap<String, Vec<u8>>, scripts: Vec<quagmire_core::level::Script>, assets: &Assets, open: Open, from_library: bool) -> Result<Exit> {
    let mut settings = settings::Settings::load();
    let mut audio = audio::Audio::open(&sys.sdl, audio::load(files));
    audio.on = settings.sound;
    sys.canvas.window_mut().set_title("Sammy the Cyclebot")?;
    sys.display(WIDTH, HEIGHT, &settings);
    let vsync = sys.vsync;
    let creator = sys.canvas.texture_creator();
    let mut texture = creator.create_texture_streaming(PixelFormat::RGB24, WIDTH as u32, HEIGHT as u32)?;
    texture.set_scale_mode(ScaleMode::Nearest);
    let fonts = text::Fonts::load();
    let look = Look::scaled(GameId::Sammy, files, assets.scale, |_| 1);
    let theme = Styled { look: &look, fonts: &fonts };
    let mut records = records::Records::load_file(records::SAMMY);
    let levels: Vec<i16> = scripts.iter().map(|s| s.number).filter(|&n| (1..=LEVELS).contains(&n)).collect();
    let names: BTreeMap<i16, String> = scripts.iter().map(|s| (s.number, s.name.clone())).collect();
    let mut previews: BTreeMap<i16, Canvas> = BTreeMap::new();
    let mut pad = pad::Pad::new(&sys.sdl);
    let sender = sys.sdl.event()?;
    let ending_widths = assets.ending_widths();

    let clock = Instant::now();
    // `TickCount`: 60ths of a second; any start will do
    let ticks = || 1000 + (clock.elapsed().as_micros() * 60 / 1_000_000) as i32;
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs() as u32) | 1;
    let mut game = Game::sammy(scripts.clone(), seed);
    let mut menus = Menus {
        page: Page::Main,
        game: false,
        from_library,
        saved: save::exists(save::SAMMY),
        main: main_menu(),
        levels: ouro_ui::levels::Levels::default(),
        options: ouro_ui::options::Options::default(),
        keys: ouro_ui::keys::Keys::default(),
    };
    let mut in_menu = true;
    let mut pending = match open {
        Open::Menu => None,
        Open::Continue => Some(Action::Continue),
        Open::NewGame => Some(Action::NewGame),
        Open::Level(n) => Some(Action::Level(n)),
    };
    let mut screen = Screen::at(assets.scale);
    // the picture shown, drawn anew each pass into the same memory
    let mut view = Canvas::scaled(WIDTH, HEIGHT, assets.scale);
    let mut menu_canvas = Canvas::scaled(WIDTH, HEIGHT, assets.scale);
    // the help's fades: the menus' last picture, whether the help is shown
    let mut last_menu: Option<(Canvas, Vec<text::Line>)> = None;
    let mut in_help = false;
    let mut help_fade: Option<fade::Fade> = None;
    // the game behind the menu
    let mut behind = (Canvas::scaled(WIDTH, HEIGHT, assets.scale), Vec::new());
    let speed = speed::Speed::default();
    let mut text_texture = None;
    let mut text_shown = None;
    let mut focus_lost = false;
    let mut menu_before = None;
    let mut next = Instant::now();
    // rewind: the snapshots, and the timeline's screen while it is shown
    let mut timeline = timeline::Timeline::default();
    let mut timeline_view = ouro_ui::timeline::Timeline::default();
    let mut in_timeline = false;
    // a note being read (CODE 7 0x5840): its number and its note's picture;
    // the game waits until a click or a key
    let mut note: Option<(i16, i16)> = None;
    loop {
        if sys.step()? {
            eprintln!("{} game frames", game.frames);
            return quit(&game, &screen, &mut timeline);
        }
        let mut action = pending.take();
        for e in sys.events.poll_iter() {
            // the gamepad: plugged in or out; a button on the keys page; in
            // the menus the D-pad, A and B, in play Start as Escape
            pad.device(&e);
            let pressed = pad.pressed(&e);
            if in_menu && matches!(menus.page, Page::Keys) && menus.keys.waiting {
                if let Some(p) = pressed {
                    if pad::reserved(p) {
                        if p == pad::PadInput::Button(sdl3::gamepad::Button::Start) {
                            menus.keys.done();
                        }
                    } else {
                        settings.set_pad(ACTIONS[menus.keys.selected].0, p);
                        settings.save();
                        menus.keys.done();
                    }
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
            // a note's page goes on a click (as the original), a key or a
            // pad's button
            if note.is_some() && !in_menu && !in_timeline && (pressed.is_some() || matches!(e, Event::MouseButtonDown { .. } | Event::KeyDown { repeat: false, .. })) {
                note = None;
                next = Instant::now();
                continue;
            }
            match e {
                Event::Quit { .. } => return quit(&game, &screen, &mut timeline),
                Event::KeyDown { scancode: Some(sc), .. } if in_timeline => match timeline::screen::key(&mut timeline_view, &timeline, sc) {
                    Some(ouro_ui::timeline::Choice::Play(k)) => action = Some(Action::Rewind(k)),
                    Some(ouro_ui::timeline::Choice::Back) => {
                        in_timeline = false;
                        next = Instant::now();
                    }
                    None => {}
                },
                Event::MouseButtonDown { x, y, .. } if in_timeline => {
                    if let Some(ouro_ui::timeline::Choice::Play(k)) = timeline::screen::mouse(&mut timeline_view, &timeline, play_mouse(&sys.canvas, x, y), true, SCREEN) {
                        action = Some(Action::Rewind(k));
                    }
                }
                // Backspace (the Mac's Delete; a pad's Back) in play: the timeline
                Event::KeyDown { scancode: Some(Scancode::Backspace), repeat: false, .. } if !in_menu => {
                    timeline_view.open(&timeline.tree(), timeline.current());
                    in_timeline = true;
                }
                Event::KeyDown { scancode: Some(sc), repeat, .. } if in_menu => {
                    // held arrows repeat in the lists
                    if !repeat || matches!(sc, Scancode::Up | Scancode::Down | Scancode::PageUp | Scancode::PageDown | Scancode::Left | Scancode::Right) {
                        action = action.or(menu_key(&mut menus, sc, &mut settings, &levels, game.level.number));
                    }
                }
                Event::MouseMotion { x, y, .. } if in_menu => {
                    let (h, v) = play_mouse(&sys.canvas, x, y);
                    action = action.or(menu_mouse(&mut menus, h, v, false, &mut settings, &levels, game.level.number));
                }
                Event::MouseButtonDown { x, y, .. } if in_menu => {
                    let (h, v) = play_mouse(&sys.canvas, x, y);
                    action = action.or(menu_mouse(&mut menus, h, v, true, &mut settings, &levels, game.level.number));
                }
                Event::MouseWheel { y, .. } if in_menu && matches!(menus.page, Page::Levels) => menus.levels.wheel(y.round() as i32, levels.len(), SCREEN),
                // Escape opens the menu (the game waits behind it, darkened)
                Event::KeyDown { keycode: Some(Keycode::Escape), repeat: false, .. } => {
                    in_menu = true;
                    menus.open(true);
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
        if matches!(action, Some(Action::Rewind(_) | Action::Continue | Action::NewGame | Action::Level(_))) {
            note = None;
        }
        match action {
            Some(Action::Resume) => in_menu = false,
            Some(Action::Timeline) => {
                timeline_view.open(&timeline.tree(), timeline.current());
                in_timeline = true;
                in_menu = false;
            }
            Some(Action::Rewind(k)) => match timeline.restore(k, &scripts, assets.scale) {
                Ok((g, s)) => {
                    game = g;
                    screen = s;
                    in_timeline = false;
                    next = Instant::now();
                }
                Err(e) => eprintln!("rewind: {e:#}"),
            },
            Some(Action::Continue) => match save::load(save::SAMMY, &scripts, assets.scale) {
                Ok((g, s, t)) => {
                    game = g;
                    screen = s;
                    timeline = t;
                    in_menu = false;
                    next = Instant::now();
                }
                Err(e) => {
                    eprintln!("continue: {e:#}");
                    menus.saved = false;
                    menus.open(false);
                }
            },
            Some(Action::NewGame) => {
                timeline.clear();
                start(&mut game, None);
                screen = Screen::at(assets.scale);
                screen.update(&game, assets);
                in_menu = false;
                next = Instant::now();
            }
            Some(Action::Level(n)) => {
                timeline.clear();
                start(&mut game, Some(n));
                screen = Screen::at(assets.scale);
                screen.update(&game, assets);
                in_menu = false;
                next = Instant::now();
            }
            Some(Action::Settings) => {
                audio.on = settings.sound;
                sys.display(WIDTH, HEIGHT, &settings);
            }
            Some(Action::Quit) => return quit(&game, &screen, &mut timeline),
            Some(Action::Library) => {
                keep(&game, &screen, &mut timeline);
                return Ok(Exit::Library);
            }
            None => {}
        }

        if in_timeline {
            let mut c = std::mem::replace(&mut menu_canvas, Canvas::new(0, 0));
            if c.logical() != (WIDTH, HEIGHT) || c.scale != assets.scale {
                c = Canvas::scaled(WIDTH, HEIGHT, assets.scale);
            }
            let lines = timeline::screen::draw::<Screen>(&timeline_view, &mut timeline, &theme, &mut c, SCREEN);
            menu_canvas = c;
            present(&mut sys.canvas, &mut texture, &creator, &menu_canvas, &fonts, lines, &mut text_texture, &mut text_shown)?;
            sys.canvas.present();
            std::thread::sleep(Duration::from_millis(8));
            next = Instant::now();
            continue;
        }

        sys.grab_mouse(!in_menu && !in_timeline && !game.paused && !focus_lost);
        if in_menu {
            let mut c = std::mem::replace(&mut menu_canvas, Canvas::new(0, 0));
            let now = Instant::now();
            let mut lines = draw_menus(&mut menus, &theme, &mut c, assets, &behind, &settings, &records, &levels, &names, now, |n| {
                previews.entry(n).or_insert_with(|| start_view(&scripts, n, assets, &fonts)).clone()
            });
            // the help's fades (CODE 2 0x112c): out in 30 steps from what
            // was shown, in with 60 to the help, with 45 back from it
            let help = matches!(menus.page, Page::Help(_));
            if help != in_help {
                in_help = help;
                if let Some((picture, texts)) = last_menu.take() {
                    help_fade = Some(fade::Fade::steps_out_in(picture, texts, HELP_OUT, if help { HELP_IN } else { HELP_BACK }, now));
                }
            }
            last_menu = Some((c.clone(), lines.clone()));
            match help_fade.as_ref().and_then(|f| f.show(now)) {
                Some(fade::Show::Old(picture, texts, b)) => {
                    c = fade::dim(picture, b);
                    lines = fade::dim_lines(texts, b);
                }
                Some(fade::Show::New(b)) => {
                    c = fade::dim(&c, b);
                    lines = fade::dim_lines(&lines, b);
                }
                None => help_fade = None,
            }
            menu_canvas = c;
            present(&mut sys.canvas, &mut texture, &creator, &menu_canvas, &fonts, lines, &mut text_texture, &mut text_shown)?;
            sys.canvas.present();
            std::thread::sleep(Duration::from_millis(8));
            next = Instant::now();
            continue;
        }

        let mut steps = 0;
        while !focus_lost && note.is_none() && Instant::now() >= next && steps < 8 {
            steps += 1;
            let mouse = sys.events.mouse_state();
            let (pad_held, pad_fire) = pad.actions(&settings.pad);
            let (h, v) = play_mouse(&sys.canvas, mouse.x(), mouse.y());
            let input = Input {
                keymap: keys::play_keymap(&sys.events.keyboard_state(), &settings.keys, &game.keys, &pad_held),
                button: mouse.left() || pad_fire,
                // the window is the whole screen of the original
                mouse: (h, pad.aim_in((mouse.x(), mouse.y()), v, Instant::now(), pad::SAMMY_AIM)),
                sound_channels: audio.status(),
                ticks: ticks(),
            };
            // fixed always (BUGS.md): only fan levels show the difference;
            // a setting, not saved with the game
            game.fix_witch_dodge = true;
            // asked for (NOTES.md "Port improvements"): items reached a
            // little further than the original's 2 pixel strip
            game.easy_pickup = true;
            // the ending's lines' widths (not saved with the game either)
            if game.ending_widths.is_empty() {
                game.ending_widths = ending_widths.clone();
            }
            let sequence_before = game.sequence;
            game.frame(&input);
            if let Some(run) = game.run
                && !game.cheated
            {
                records.add(&run);
            }
            // level 100 has no exit: it is done when the ending begins (the
            // last wizard gone), its time up to then
            if sequence_before <= ENDING_FROM && game.sequence > ENDING_FROM && !game.cheated {
                let l = game.level.number;
                records.add(&quagmire_core::game::Run { level: l, to: l + 1, frames: game.level_frames, deaths: game.level_deaths });
            }
            screen.update(&game, assets);
            timeline.tick(&game, &screen);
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
                        settings.save();
                    }
                    // the ending over (`sequence` 200: the original aborts
                    // the game): won, nothing to continue
                    Some(MenuCommand::Abort) if sequence_before == ENDING_OVER => {
                        save::remove(save::SAMMY);
                        timeline.clear();
                        game.playing = false;
                        in_menu = true;
                        menus.saved = false;
                        menus.open(false);
                    }
                    Some(MenuCommand::Abort) => {
                        // leaving the game keeps it for Continue
                        keep(&game, &screen, &mut timeline);
                        game.playing = false;
                        in_menu = true;
                        menus.saved = save::exists(save::SAMMY);
                        menus.open(false);
                    }
                    None => {}
                }
            }
            menu_before = game.menu;
            if let Some(what) = game.unported.take() {
                eprintln!("not ported yet: {what}");
            }
            if game.finished {
                // won: nothing to continue
                save::remove(save::SAMMY);
                timeline.clear();
                game.finished = false;
                in_menu = true;
                menus.saved = false;
                menus.open(false);
                break;
            }
            next += speed.period(game.frame_ticks());
            // a note read: its page until a click (the core leaves the
            // number for the frontend)
            if let Some(number) = game.note_shown.take() {
                let picture = game.level.notes.get(game.note_index as usize).map_or(0, |n| n.picture);
                note = Some((number, picture));
                break;
            }
        }
        if in_menu {
            continue;
        }
        let waiting = game.paused || focus_lost || note.is_some();
        if steps == 8 || waiting {
            next = next.max(Instant::now());
        }
        let period = speed.period(game.frame_ticks()).as_secs_f32();
        let alpha = if waiting { 1.0 } else { 1.0 - (next.saturating_duration_since(Instant::now()).as_secs_f32() / period).clamp(0.0, 1.0) };
        screen.between_into(alpha, &game, assets, &mut view);
        let mut lines = screen.lines(&game, &fonts);
        if let (Some((number, picture)), Some(notes)) = (note, &assets.notes) {
            notes.draw(number, picture, &mut view, &mut lines);
        }
        present(&mut sys.canvas, &mut texture, &creator, &view, &fonts, lines, &mut text_texture, &mut text_shown)?;
        if game.paused || focus_lost {
            overlay(&mut sys.canvas, "PAUSED")?;
        }
        sys.canvas.present();
        if !vsync || focus_lost {
            std::thread::sleep(Duration::from_millis(if focus_lost { 10 } else { 2 }));
        }
    }
}

/// Keep a game under way for Continue.
fn keep(game: &Game, screen: &Screen, timeline: &mut timeline::Timeline) {
    if game.playing
        && !game.finished
        && let Err(e) = save::save(save::SAMMY, game, screen, timeline)
    {
        eprintln!("saving the game: {e:#}");
    }
}

/// Leave the program, keeping a game under way.
fn quit(game: &Game, screen: &Screen, timeline: &mut timeline::Timeline) -> Result<Exit> {
    keep(game, screen, timeline);
    Ok(Exit::Quit)
}

/// A key in the menus.
fn menu_key(menus: &mut Menus, sc: Scancode, settings: &mut Settings, levels: &[i16], last: i16) -> Option<Action> {
    match &mut menus.page {
        Page::Help(help) => {
            if !help.key(sc) {
                menus.back(Item::Help);
            }
            None
        }
        Page::Keys if menus.keys.waiting => {
            // Escape keeps the old key; the menus' and shortcuts' keys
            // cannot be taken, nor a key for firing (the mouse button's)
            let action = ACTIONS[menus.keys.selected].0;
            if sc == Scancode::Escape {
                menus.keys.done();
            } else if !settings::reserved(sc) && action < KEYS {
                settings.set_key(action, sc);
                settings.save();
                menus.keys.done();
            }
            None
        }
        Page::Keys => {
            let choice = menus.keys.key(ui_key(sc)?, PAD)?;
            keys_choice(menus, choice, settings);
            None
        }
        Page::Options => {
            let choice = menus.options.key(ui_key(sc)?, &crate::options::rows(&crate::options::items(false), settings))?;
            options_choice(menus, choice, settings)
        }
        Page::Levels => match menus.levels.key(ui_key(sc)?, levels.len(), SCREEN)? {
            ouro_ui::levels::Choice::Take(k) => Some(Action::Level(levels[k])),
            ouro_ui::levels::Choice::Back => {
                menus.back(Item::Levels);
                None
            }
        },
        Page::Main => {
            let items = menus.items();
            // the entries' labels do not matter for the keys
            let entries: Vec<_> = items.iter().map(|_| ouro_ui::menu::Entry::new("")).collect();
            match menus.main.key(ui_key(sc)?, &entries)? {
                ouro_ui::menu::Choice::Take(k) => menus.take(items[k], levels, last),
                ouro_ui::menu::Choice::Back if menus.game => Some(Action::Resume),
                ouro_ui::menu::Choice::Back if menus.from_library => Some(Action::Library),
                ouro_ui::menu::Choice::Back => None,
            }
        }
    }
}

/// What was taken on the keys page.
fn keys_choice(menus: &mut Menus, choice: ouro_ui::keys::Choice, settings: &mut Settings) {
    match choice {
        // the page waits for the key or button now
        ouro_ui::keys::Choice::Change(_) => {}
        ouro_ui::keys::Choice::Defaults => {
            let d = Settings::default();
            settings.keys = d.keys;
            settings.pad = d.pad;
            settings.save();
        }
        ouro_ui::keys::Choice::Back => menus.page = Page::Options,
    }
}

/// What was taken on the options page: a setting changed is saved at once.
fn options_choice(menus: &mut Menus, choice: ouro_ui::options::Choice, settings: &mut Settings) -> Option<Action> {
    use crate::options::Item as O;
    let items = crate::options::items(false);
    match choice {
        ouro_ui::options::Choice::Take(k) if items[k] == O::Keys => {
            menus.page = Page::Keys;
            menus.keys = ouro_ui::keys::Keys::default();
            None
        }
        ouro_ui::options::Choice::Change(k, step) => {
            crate::options::change(settings, items[k], step);
            settings.save();
            Some(Action::Settings)
        }
        ouro_ui::options::Choice::Take(k) => {
            crate::options::change(settings, items[k], 1);
            settings.save();
            Some(Action::Settings)
        }
        ouro_ui::options::Choice::Back => {
            menus.back(Item::Options);
            None
        }
    }
}

/// The mouse in the menus at (h, v) of the picture.
fn menu_mouse(menus: &mut Menus, h: i16, v: i16, click: bool, settings: &mut Settings, levels: &[i16], last: i16) -> Option<Action> {
    let (x, y) = (i32::from(h), i32::from(v));
    match &mut menus.page {
        Page::Help(help) => {
            if click && !help.click(h, v) {
                menus.back(Item::Help);
            } else if !click {
                help.hover(h, v);
            }
            None
        }
        Page::Keys => {
            let choice = menus.keys.mouse(x, y, click, PAD, KEY_NOTES.len(), SCREEN)?;
            keys_choice(menus, choice, settings);
            None
        }
        Page::Options => {
            let choice = menus.options.mouse(x, y, click, &crate::options::rows(&crate::options::items(false), settings), 0, SCREEN)?;
            options_choice(menus, choice, settings)
        }
        Page::Levels => match menus.levels.mouse(x, y, click, levels.len(), SCREEN)? {
            ouro_ui::levels::Choice::Take(k) => Some(Action::Level(levels[k])),
            ouro_ui::levels::Choice::Back => None,
        },
        Page::Main => {
            let entries = menus.entries();
            match menus.main.mouse(x, y, click, &entries, BOX, false)? {
                ouro_ui::menu::Choice::Take(k) => menus.take(menus.items()[k], levels, last),
                ouro_ui::menu::Choice::Back => None,
            }
        }
    }
}

/// `Game::sequence`: above this the ending runs (CODE 5 0x6b5e), at
/// [`ENDING_OVER`] the input routine aborts the game (CODE 5 0x67ce).
const ENDING_FROM: i16 = 16;
const ENDING_OVER: i16 = 200;

/// The help's fades' steps (CODE 2 0x113a, 0x122a, 0x1438).
const HELP_OUT: u32 = 30;
const HELP_IN: u32 = 60;
const HELP_BACK: u32 = 45;

/// The menus' picture into `c` and their texts at `now`.
#[allow(clippy::too_many_arguments)]
fn draw_menus(
    menus: &mut Menus,
    theme: &Styled,
    c: &mut Canvas,
    assets: &Assets,
    behind: &(Canvas, Vec<text::Line>),
    settings: &Settings,
    records: &records::Records,
    levels: &[i16],
    names: &BTreeMap<i16, String>,
    now: Instant,
    mut preview: impl FnMut(i16) -> Canvas,
) -> Vec<text::Line> {
    use ouro_ui::Theme;
    if c.logical() != (WIDTH, HEIGHT) || c.scale != assets.scale {
        *c = Canvas::scaled(WIDTH, HEIGHT, assets.scale);
    }
    match &mut menus.page {
        Page::Help(help) => {
            help.draw(c, assets, now);
            vec![theme.text(16.0, (HEIGHT - 8) as f32, ouro_ui::Role::Hint, Ink::Dim, "← →: pages   ↑ ↓ Return: a topic   Home: the help's menu   Esc: back")]
        }
        Page::Keys => menus.keys.draw(theme, c, SCREEN, &bindings(settings), &KEY_NOTES),
        Page::Options => menus.options.draw(theme, c, SCREEN, "Options", &crate::options::rows(&crate::options::items(false), settings), &[]),
        Page::Levels => {
            let rows: Vec<_> = levels
                .iter()
                .map(|&n| ouro_ui::levels::Row { number: Some(i32::from(n)), name: names.get(&n).cloned().unwrap_or_default(), done: records.done(n), locked: false })
                .collect();
            let n = levels.get(menus.levels.selected).copied().unwrap_or(1);
            let picture = preview(n);
            menus.levels.draw(theme, c, SCREEN, "Levels", &rows, &records.lines(n), |c, r| scaled_into(c, r, &picture))
        }
        Page::Main => {
            // over the title, or over the game waiting behind
            let mut lines = Vec::new();
            match (menus.game, assets.canvas(TITLE)) {
                (true, _) => {
                    // (the game's picture at another scale: fitted)
                    if behind.0.width == c.width && behind.0.height == c.height {
                        c.rgb.copy_from_slice(&behind.0.rgb);
                    } else {
                        scaled_into(c, SCREEN, &behind.0);
                    }
                    // texts are drawn over the picture: none from under the box
                    lines.extend(behind.1.iter().filter(|l| !BOX.contains(l.x as i32, l.baseline as i32)).cloned());
                }
                (false, Some(t)) if t.width == c.width && t.height == c.height => c.rgb.copy_from_slice(&t.rgb),
                _ => c.fill(crate::games::qd(SCREEN), [0; 3]),
            }
            // the help's small Sammys left and right of the entries
            let entries = menus.entries();
            let rows = Rect::new(BOX.left, BOX.top, BOX.right, BOX.bottom - HINT_ROOM);
            lines.extend(theme.look.beside(c, rows, |c| menus.main.draw(theme, c, BOX, None, &entries)));
            let back = if menus.game {
                "Esc: back to the game"
            } else if menus.from_library {
                "Esc: back to the games"
            } else {
                ""
            };
            // in the box: the ground under it is too light for the text
            let w = theme.width(ouro_ui::Role::Hint, back);
            lines.push(theme.text((BOX.left + BOX.right) as f32 / 2.0 - w / 2.0, (BOX.bottom - 10) as f32, ouro_ui::Role::Hint, Ink::Dim, back));
            lines
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A level chosen in the menu during a game starts as that level
    /// started fresh: nothing of the old one stays; only the random
    /// numbers go on.
    #[test]
    fn a_level_from_the_menu_starts_fresh() {
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        let mut played = Game::sammy(scripts.clone(), 1);
        start(&mut played, Some(1));
        for k in 0..400 {
            // rolling right (D) and firing now and then
            let mut input = Input { ticks: 1000 + 2 * k, button: k % 20 < 3, mouse: (300, 200), ..Input::default() };
            input.keymap[0] |= 1 << 2;
            played.frame(&input);
        }
        assert!(!played.sprites.is_empty(), "something of level 1 under way");
        start(&mut played, Some(3));
        let mut fresh = Game::sammy(scripts, played.rng.seed);
        start(&mut fresh, Some(3));
        let rest: Vec<String> = crate::tests::state_diff(&played, &fresh).into_iter().filter(|d| !d.starts_with(".rng")).collect();
        assert!(rest.is_empty(), "{rest:#?}");
    }

    /// Level 1's note, right of the start: Sammy rolls to it and reads it
    /// with the special key (state 80), the core leaves its number for the
    /// frontend, and the frontend draws its page over the screen.
    /// `OURO_NOTE_SHOT=file.bmp` writes the picture.
    #[test]
    fn level_1s_note_is_read_and_shown() {
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        let assets = Assets::load(&files).unwrap();
        let mut game = Game::sammy(scripts, 1);
        start(&mut game, Some(1));
        let mut screen = Screen::at(assets.scale);
        screen.update(&game, &assets);
        let held = |action: usize, game: &Game| {
            let code = quagmire_core::input::char_to_key(game.keys[action]).unwrap();
            let mut keymap = [0u8; 16];
            keymap[code / 8] |= 1 << (code % 8);
            keymap
        };
        let note = game.level.notes[1].rect;
        let mut read = None;
        for k in 0..600 {
            // right (key 1) until over the note, then special (key 5)
            let keymap = if game.robot.rect.right < note.left + 4 { held(1, &game) } else { held(5, &game) };
            game.frame(&Input { keymap, ticks: 1000 + 2 * k, ..Input::default() });
            screen.update(&game, &assets);
            if let Some(number) = game.note_shown.take() {
                read = Some((number, game.level.notes[game.note_index as usize].picture));
                break;
            }
        }
        let (number, picture) = read.expect("level 1's note read");
        assert_eq!(number, 1, "level 1 has the first page");
        let fonts = text::Fonts::load();
        let mut view = screen.window.clone();
        let mut lines = screen.lines(&game, &fonts);
        assets.notes.as_ref().unwrap().draw(number, picture, &mut view, &mut lines);
        assert_ne!(view.rgb, screen.window.rgb);
        if let Some(out) = std::env::var_os("OURO_NOTE_SHOT") {
            write_bmp(&out.to_string_lossy(), &with_text(&view, &fonts, &lines)).unwrap();
        }
    }

    /// High-res (TODO.md "High-res graphics"): without a high-res pack,
    /// every page of Sammy's menus at scale 2 - the main menu over the
    /// title and over the game, the levels (without a preview: a preview
    /// is fitted at the scale's resolution and keeps more), the options,
    /// the keys, the help's topics and a page being revealed - is the
    /// scale-1 picture enlarged. The game with its texts as `with_text`
    /// makes it is at scale 2 either way: the same picture.
    #[test]
    fn menus_at_scale_2_are_menus_at_1_enlarged() {
        use crate::render::tests::enlarged_canvas;
        let files = quagmire_data::pack::read_zip(crate::games::SAMMY_PACK).unwrap();
        let scripts = quagmire_data::levels::read_title(&String::from_utf8_lossy(&files["levels.txt"]), Title::Sammy).unwrap();
        let fonts = text::Fonts::load();
        let levels: Vec<i16> = scripts.iter().map(|s| s.number).filter(|&n| (1..=LEVELS).contains(&n)).collect();
        let names: BTreeMap<i16, String> = scripts.iter().map(|s| (s.number, s.name.clone())).collect();
        let shots = |scale: usize| -> Vec<(String, Canvas)> {
            let assets = Assets::load_scaled(&files, scale, |_| 1).unwrap();
            let look = Look::scaled(GameId::Sammy, &files, scale, |_| 1);
            let theme = Styled { look: &look, fonts: &fonts };
            let mut game = Game::sammy(scripts.clone(), 1);
            start(&mut game, Some(1));
            let mut screen = Screen::at(scale);
            screen.update(&game, &assets);
            game.frame(&Input { ticks: 1000, ..Input::default() });
            screen.update(&game, &assets);
            let behind = (screen.window.clone(), Vec::new());
            let mut out = vec![("the game with its texts".to_string(), with_text(&screen.window, &fonts, &screen.lines(&game, &fonts)))];
            let t0 = Instant::now();
            for page in 0..7 {
                let mut menus = Menus {
                    page: Page::Main,
                    game: page == 1,
                    from_library: true,
                    saved: false,
                    main: main_menu(),
                    levels: ouro_ui::levels::Levels::default(),
                    options: ouro_ui::options::Options::default(),
                    keys: ouro_ui::keys::Keys::default(),
                };
                menus.page = match page {
                    2 => Page::Levels,
                    3 => Page::Options,
                    4 => Page::Keys,
                    5 | 6 => Page::Help(Help::new()),
                    _ => Page::Main,
                };
                let mut c = Canvas::new(0, 0);
                let draw = |menus: &mut Menus, c: &mut Canvas, now: Instant| {
                    draw_menus(menus, &theme, c, &assets, &behind, &Settings::default(), &records::Records::default(), &levels, &names, now, |_| Canvas::new(0, 0));
                };
                draw(&mut menus, &mut c, t0);
                if page == 6 {
                    // on to page 2: revealed from the right, halfway
                    if let Page::Help(help) = &mut menus.page {
                        help.key(Scancode::Right);
                    }
                    draw(&mut menus, &mut c, t0);
                    draw(&mut menus, &mut c, t0 + crate::sammy_help::WIPE / 2);
                }
                out.push((format!("page {page}"), c));
            }
            out
        };
        let (one, two) = (shots(1), shots(2));
        assert!(one[0].1.scale == 2 && one[0].1.rgb == two[0].1.rgb, "the game with its texts");
        for ((what, a), (_, b)) in one.iter().zip(&two).skip(1) {
            assert!(b.rgb == enlarged_canvas(a, 2).rgb, "{what}");
        }
    }
}
