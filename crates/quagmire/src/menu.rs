//! Quagmire's menus: the ports' shared screens of ouro-ui (`menu`,
//! `levels`, `keys`) in Quagmire's look (`crate::games::Styled`: the
//! status bar's yellow on black), as Sammy's menus are. The main menu sits
//! over the title picture (PICT 128) under its rail; the level selection
//! lists the story sequences at their places between the levels; the keys
//! page is the one Sammy shares (one setting for both games). They replace
//! the original's menu bar (File: New Game, Abort Game, Password Continue,
//! Review Movies, Print Registration Form, Quit; Game: Pause, Sound, Set
//! Controls, Help) by the Ouro ports' rules: Resume / Continue first, a
//! level selection instead of Password Continue (with the story sequences
//! in place of Review Movies), no registration form, and the keys set in a
//! list of the actions (any key, and a gamepad's buttons) instead of the
//! original's keys dialog. The help keeps the original's own pages. With
//! `--debug` a Debug submenu holds options for comparing (the platform
//! edges, the crawler's frames).

use ouro_ui::{Ink, Role, Theme};
use quagmire_core::rect::Rect;
use sdl3::keyboard::Scancode;

use crate::games::{Styled, scaled_into, ui_key};
use crate::pad::PadInput;
use crate::records::Records;
use crate::render::{Assets, Canvas, HEIGHT, WIDTH};
use crate::settings::{KEYS, PAD, Settings};
use crate::text::Line;

const TITLE: i16 = 128;
/// The help pages in the original's order (seg2: 180, then 151, then 181).
pub const HELP: [i16; 3] = [180, 151, 181];

const SCREEN: ouro_ui::Rect = ouro_ui::Rect::new(0, 0, WIDTH as i32, HEIGHT as i32);

/// What the player chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Resume,
    Continue,
    Timeline,
    NewGame,
    Level(i16),
    /// A movie chosen in the level selection (played if unlocked)
    Movie(&'static str),
    Sound,
    /// The platform-edge option toggled
    Edge,
    /// The crawler option toggled
    Crawler,
    Quit,
    /// A key or pad binding changed (saved at once)
    Controls(Settings),
    /// Escape on the title: back to the game library
    Games,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Resume,
    Continue,
    Timeline,
    NewGame,
    Levels,
    Controls,
    Help,
    Sound,
    Edge,
    Crawler,
    /// The Debug submenu (shown with `--debug`)
    Debug,
    /// Back from the Debug submenu
    Back,
    Quit,
}

/// A row of the level selection: a level (1-based) or a story sequence,
/// at its place in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Level(i16),
    Movie(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Main,
    /// The Debug submenu, drawn as the main page
    Debug,
    Levels,
    /// A help page (index into `HELP`)
    Help(usize),
    /// The game's keys and pad buttons
    Controls,
}

/// The keys page: the actions' names and what they do (the last,
/// throwing, is the mouse button's: a pad button only).
const ACTIONS: [(&str, &str); PAD] = [
    ("Left", "Walk left"),
    ("Right", "Walk right"),
    ("Down / Duck", "Duck, climb down"),
    ("Up", "Climb up"),
    ("Jump", "Jump over gaps and enemies"),
    ("Special", "Use a teleporter, a switch"),
    ("Throw", "Throw a projectile (hold to aim)"),
];
/// The page's rows in the original dialog's order (UP above DOWN/DUCK):
/// indexes into the bindings.
const ORDER: [usize; PAD] = [0, 1, 3, 2, 4, 5, 6];
const KEY_NOTES: [&str; 2] = ["Aim: the mouse or the right stick, up and down; the left stick walks", "The same keys as Sammy the Cyclebot's (one setting for both games)"];

/// The title's rail ends here (the credits sign runs on it, y 180..232).
const RAIL: i32 = 236;

pub struct Menu {
    pub page: Page,
    /// A game is under way (Resume is offered, Escape resumes)
    pub game: bool,
    /// A saved game is there (Continue is offered when no game is under way)
    pub saved: bool,
    /// The levels' names
    names: Vec<String>,
    /// The game's keys and pad buttons
    pub controls: Settings,
    /// The platform-edge option (the label shows it)
    pub edge: crate::settings::Edge,
    /// The crawler option (the label shows it)
    pub fix_crawler: bool,
    /// Started with `--debug`: the main page offers the Debug submenu
    pub debug: bool,
    /// Started from the game library: Escape on the title goes back to it
    pub from_library: bool,
    main: ouro_ui::menu::Menu,
    levels: ouro_ui::levels::Levels,
    keys: ouro_ui::keys::Keys,
}

/// The main box. Over the title: under the rail, where the credits sign
/// does not pass (the rows get lower to fit); over the game: low, so
/// the game shows above it, moved up when it would not fit.
fn main_area(rows: usize, title: bool) -> ouro_ui::Rect {
    let h = ouro_ui::menu::height(rows, false);
    let top = if title {
        let h = h.min(HEIGHT as i32 - 4 - RAIL);
        RAIL + (HEIGHT as i32 - 4 - RAIL - h) / 2
    } else {
        200.min(HEIGHT as i32 - 8 - h)
    };
    let h = h.min(HEIGHT as i32 - 4 - top);
    ouro_ui::Rect::new(150, top, 362, top + h)
}

impl Menu {
    pub fn new(names: Vec<String>) -> Menu {
        Menu {
            page: Page::Main,
            game: false,
            saved: false,
            names,
            controls: Settings::default(),
            edge: Default::default(),
            fix_crawler: true,
            debug: false,
            from_library: false,
            main: Default::default(),
            levels: Default::default(),
            keys: Default::default(),
        }
    }

    pub fn open(&mut self, game: bool, saved: bool) {
        self.page = Page::Main;
        self.game = game;
        self.saved = saved;
        self.main.select(0);
    }

    /// The level selection's rows: the intro, the levels, a movie after
    /// each tenth.
    fn entries(&self) -> Vec<Entry> {
        let mut v = Vec::new();
        for (name, after) in crate::movie::ALL {
            if after == 0 {
                v.push(Entry::Movie(name));
            }
        }
        for n in 1..=self.names.len() as i16 {
            v.push(Entry::Level(n));
            v.extend(crate::movie::ALL.iter().filter(|m| m.1 == n).map(|m| Entry::Movie(m.0)));
        }
        v
    }

    fn take(entry: Entry) -> Action {
        match entry {
            Entry::Level(n) => Action::Level(n),
            Entry::Movie(m) => Action::Movie(m),
        }
    }

    /// The rows of the main page or the Debug submenu.
    fn items(&self) -> Vec<Item> {
        if self.page == Page::Debug {
            return vec![Item::Edge, Item::Crawler, Item::Back];
        }
        let mut v = Vec::new();
        if self.game {
            v.push(Item::Resume);
            v.push(Item::Timeline);
        } else if self.saved {
            v.push(Item::Continue);
        }
        v.extend([Item::NewGame, Item::Levels, Item::Controls, Item::Help, Item::Sound]);
        if self.debug {
            v.push(Item::Debug);
        }
        v.push(Item::Quit);
        v
    }

    fn label(&self, item: Item, sound: bool) -> String {
        match item {
            Item::Resume => "Resume".into(),
            Item::Continue => "Continue".into(),
            Item::Timeline => "Timeline".into(),
            Item::NewGame => "New Game".into(),
            Item::Levels => "Levels".into(),
            Item::Controls => "Set Controls".into(),
            Item::Help => "Help".into(),
            Item::Sound => format!("Sound: {}", if sound { "On" } else { "Off" }),
            // BUGS.md: the original leaves the red platforms' right ends
            // with a white top edge
            Item::Edge => format!("Platform Edges: {}", self.edge.name()),
            // BUGS.md: the original never shows the crawler's middle frame
            Item::Crawler => format!("Crawler Frames: {}", if self.fix_crawler { "Fixed" } else { "Original" }),
            Item::Debug => "Debug".into(),
            Item::Back => "Back".into(),
            Item::Quit => "Quit".into(),
        }
    }

    fn menu_entries(&self, sound: bool) -> Vec<ouro_ui::menu::Entry> {
        self.items().into_iter().map(|i| ouro_ui::menu::Entry::new(self.label(i, sound))).collect()
    }

    /// A key pressed in the menu.
    pub fn key(&mut self, code: Scancode) -> Option<Action> {
        match self.page {
            Page::Main | Page::Debug => {
                let items = self.items();
                // the entries' labels do not matter for the keys
                let entries: Vec<_> = items.iter().map(|_| ouro_ui::menu::Entry::new("")).collect();
                match self.main.key(ui_key(code)?, &entries)? {
                    ouro_ui::menu::Choice::Take(k) => return self.choose(items[k]),
                    ouro_ui::menu::Choice::Back if self.page == Page::Debug => self.back(Item::Debug),
                    ouro_ui::menu::Choice::Back if self.game => return Some(Action::Resume),
                    ouro_ui::menu::Choice::Back if self.from_library => return Some(Action::Games),
                    ouro_ui::menu::Choice::Back => {}
                }
            }
            Page::Levels => {
                let entries = self.entries();
                match self.levels.key(ui_key(code)?, entries.len(), SCREEN)? {
                    ouro_ui::levels::Choice::Take(k) => return Some(Self::take(entries[k])),
                    ouro_ui::levels::Choice::Back => self.back(Item::Levels),
                }
            }
            Page::Controls if self.keys.waiting => {
                // Escape cancels; the menu's and the shortcuts' keys cannot
                // be taken, nor a key for throwing (the mouse button's)
                let action = ORDER[self.keys.selected];
                if code == Scancode::Escape {
                    self.keys.done();
                } else if !crate::settings::reserved(code) && action < KEYS {
                    self.controls.set_key(action, code);
                    self.keys.done();
                    return Some(Action::Controls(self.controls));
                }
            }
            Page::Controls => {
                let choice = self.keys.key(ui_key(code)?, PAD)?;
                return self.controls_choice(choice);
            }
            Page::Help(k) => match code {
                Scancode::Escape => self.back(Item::Help),
                Scancode::Left | Scancode::Up if k > 0 => self.page = Page::Help(k - 1),
                _ if k + 1 < HELP.len() => self.page = Page::Help(k + 1),
                _ => self.back(Item::Help),
            },
        }
        None
    }

    fn controls_choice(&mut self, choice: ouro_ui::keys::Choice) -> Option<Action> {
        match choice {
            // the page waits for the key or button now
            ouro_ui::keys::Choice::Change(_) => None,
            ouro_ui::keys::Choice::Defaults => {
                self.controls = Settings { edge: self.controls.edge, fix_crawler: self.controls.fix_crawler, ..Settings::default() };
                Some(Action::Controls(self.controls))
            }
            ouro_ui::keys::Choice::Back => {
                self.back(Item::Controls);
                None
            }
        }
    }

    /// Waiting for a key or button on the keys page.
    pub fn waiting(&self) -> bool {
        self.page == Page::Controls && self.keys.waiting
    }

    /// A pad button or trigger while waiting on the keys page: it is the
    /// action's (swapped with one that had it); Start cancels.
    pub fn pad(&mut self, input: PadInput) -> Option<Action> {
        if !self.waiting() {
            return None;
        }
        if crate::pad::reserved(input) {
            if input == PadInput::Button(sdl3::gamepad::Button::Start) {
                self.keys.done();
            }
            return None;
        }
        self.controls.set_pad(ORDER[self.keys.selected], input);
        self.keys.done();
        Some(Action::Controls(self.controls))
    }

    /// The mouse moved to (x, y) in picture pixels: the line under it is
    /// chosen; a click there takes it.
    pub fn mouse(&mut self, x: i16, y: i16, click: bool) -> Option<Action> {
        let (x, y) = (i32::from(x), i32::from(y));
        match self.page {
            Page::Main | Page::Debug => {
                let items = self.items();
                let entries: Vec<_> = items.iter().map(|_| ouro_ui::menu::Entry::new("")).collect();
                match self.main.mouse(x, y, click, &entries, main_area(items.len(), !self.game), false)? {
                    ouro_ui::menu::Choice::Take(k) => self.choose(items[k]),
                    ouro_ui::menu::Choice::Back => None,
                }
            }
            Page::Levels => {
                let entries = self.entries();
                match self.levels.mouse(x, y, click, entries.len(), SCREEN)? {
                    ouro_ui::levels::Choice::Take(k) => Some(Self::take(entries[k])),
                    ouro_ui::levels::Choice::Back => None,
                }
            }
            Page::Controls => {
                let choice = self.keys.mouse(x, y, click, PAD, KEY_NOTES.len(), SCREEN)?;
                self.controls_choice(choice)
            }
            Page::Help(_) if click => self.key(Scancode::Space),
            Page::Help(_) => None,
        }
    }

    /// The mouse wheel in the level list.
    pub fn wheel(&mut self, dy: f32) {
        if self.page == Page::Levels {
            self.levels.wheel(dy.round() as i32, self.entries().len(), SCREEN);
        }
    }

    fn choose(&mut self, item: Item) -> Option<Action> {
        match item {
            Item::Resume => Some(Action::Resume),
            Item::Continue => Some(Action::Continue),
            Item::Timeline => Some(Action::Timeline),
            Item::NewGame => Some(Action::NewGame),
            Item::Levels => {
                self.page = Page::Levels;
                self.levels.select(0, SCREEN);
                None
            }
            Item::Controls => {
                self.page = Page::Controls;
                self.keys = Default::default();
                None
            }
            Item::Help => {
                self.page = Page::Help(0);
                None
            }
            Item::Sound => Some(Action::Sound),
            Item::Edge => Some(Action::Edge),
            Item::Crawler => Some(Action::Crawler),
            Item::Debug => {
                self.page = Page::Debug;
                self.main.select(0);
                None
            }
            Item::Back => {
                self.back(Item::Debug);
                None
            }
            Item::Quit => Some(Action::Quit),
        }
    }

    fn back(&mut self, to: Item) {
        self.page = Page::Main;
        self.main.select(self.items().iter().position(|&i| i == to).unwrap_or(0));
    }

    /// The row chosen in the level selection.
    pub fn chosen(&self) -> Option<Entry> {
        (self.page == Page::Levels).then(|| self.entries().get(self.levels.selected).copied()).flatten()
    }

    /// The keys page's rows from the settings.
    fn bindings(&self) -> Vec<ouro_ui::keys::Binding> {
        ORDER
            .iter()
            .map(|&a| ouro_ui::keys::Binding {
                action: ACTIONS[a].0.into(),
                key: if a < KEYS { crate::keys::name(self.controls.keys[a]) } else { "Mouse button".into() },
                pad: self.controls.pad[a].label(),
                about: ACTIONS[a].1.into(),
            })
            .collect()
    }

    /// Draw the menu into `c` (the picture behind it is drawn first:
    /// the title, a help page, or the game when `game_picture` is given,
    /// with its texts) and
    /// return its texts. `preview`: the chosen level's start picture or the
    /// chosen movie's still (level selection). `on_title` draws onto the
    /// title under the main page's box (the credits sign).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        theme: &Styled,
        c: &mut Canvas,
        assets: &Assets,
        game_picture: Option<(&Canvas, &[Line])>,
        sound: bool,
        records: &Records,
        preview: Option<&Canvas>,
        on_title: impl FnOnce(&mut Canvas),
    ) -> Vec<Line> {
        let centred = |y: f32, role: Role, ink: Ink, text: &str| theme.text(WIDTH as f32 / 2.0 - theme.width(role, text) / 2.0, y, role, ink, text);
        match self.page {
            Page::Help(k) => {
                if let Some(p) = assets.pictures.get(&HELP[k]) {
                    c.picture(p);
                }
                vec![centred(HEIGHT as f32 - 6.0, Role::Hint, Ink::Normal, "Any key: next page   Esc: back")]
            }
            Page::Main | Page::Debug => {
                let entries = self.menu_entries(sound);
                let area = main_area(entries.len(), !self.game);
                let mut lines = Vec::new();
                match (game_picture, assets.pictures.get(&TITLE)) {
                    (Some((g, texts)), _) => {
                        c.rgb.copy_from_slice(&g.rgb);
                        // texts are drawn over the picture: none from under the box
                        lines.extend(texts.iter().filter(|l| !area.contains(l.x as i32, l.baseline as i32)).cloned());
                    }
                    (None, Some(t)) => {
                        c.picture(t);
                        on_title(c);
                    }
                    _ => c.fill(Rect::set(0, 0, WIDTH as i16, HEIGHT as i16), [0; 3]),
                }
                lines.extend(self.main.draw(theme, c, area, None, &entries));
                // at the top: the box reaches the title's bottom
                if self.page == Page::Main && !self.game && self.from_library {
                    lines.push(centred(12.0, Role::Hint, Ink::Normal, "Esc: back to the games"));
                }
                lines
            }
            Page::Levels => {
                let done = |n: i16| records.done(n);
                let entries = self.entries();
                let rows: Vec<_> = entries
                    .iter()
                    .map(|&e| match e {
                        Entry::Level(n) => ouro_ui::levels::Row { number: Some(i32::from(n)), name: self.names[n as usize - 1].clone(), done: done(n), locked: false },
                        Entry::Movie(m) => ouro_ui::levels::Row { number: None, name: crate::movie::title(m), done: false, locked: !crate::movie::unlocked(m, done) },
                    })
                    .collect();
                // the chosen level: its records; the chosen movie: what
                // unlocks it
                let entry = entries.get(self.levels.selected).copied().unwrap_or(Entry::Level(1));
                let open = match entry {
                    Entry::Movie(m) => crate::movie::unlocked(m, done),
                    Entry::Level(_) => true,
                };
                let details = match entry {
                    Entry::Level(n) => records.lines(n),
                    Entry::Movie(m) => match crate::movie::needs(m) {
                        Some((a, b)) if !open => {
                            let have = (a..=b).filter(|&k| done(k)).count();
                            vec![(format!("Finish levels {a} to {b} to unlock"), Ink::Normal), (format!("this story sequence ({have} of 10 done)."), Ink::Normal)]
                        }
                        _ => vec![("Story sequence: Return plays it".into(), Ink::Normal)],
                    },
                };
                let mut lines = self.levels.draw(theme, c, SCREEN, "Levels", &rows, &details, |c, r| match preview.filter(|_| open) {
                    Some(p) => scaled_into(c, r, p),
                    None => c.fill(crate::games::qd(r), [0; 3]),
                });
                if !open {
                    let r = ouro_ui::levels::layout(SCREEN).preview;
                    let w = theme.width(Role::Row, "Locked");
                    lines.push(theme.text((r.left + r.right) as f32 / 2.0 - w / 2.0, ((r.top + r.bottom) / 2 + 4) as f32, Role::Row, Ink::Dim, "Locked"));
                }
                lines
            }
            Page::Controls => self.keys.draw(theme, c, SCREEN, &self.bindings(), &KEY_NOTES),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The level selection: the intro first, a movie after every tenth
    /// level; Return on a row takes it.
    #[test]
    fn level_selection_has_the_movies() {
        let mut m = Menu::new((1..=50).map(|n| format!("L{n}")).collect());
        let e = m.entries();
        assert_eq!(e.len(), 56);
        assert_eq!((e[0], e[1], e[11], e[12], e[55]), (Entry::Movie("intro"), Entry::Level(1), Entry::Movie("l10"), Entry::Level(11), Entry::Movie("end")));
        m.choose(Item::Levels);
        assert_eq!(m.key(Scancode::Return), Some(Action::Movie("intro")));
        m.key(Scancode::Down);
        assert_eq!(m.key(Scancode::Return), Some(Action::Level(1)));
        m.key(Scancode::End);
        assert_eq!(m.chosen(), Some(Entry::Movie("end")));
        m.key(Scancode::Escape);
        assert_eq!((m.page, m.items()[m.main.selected]), (Page::Main, Item::Levels));
    }

    /// Set Controls: jump onto the up arrow, then left onto D (right
    /// gets left's key); reserved keys are not taken; Defaults.
    #[test]
    fn set_controls() {
        let mut m = Menu::new(vec!["One".into()]);
        while m.page == Page::Main {
            m.key(Scancode::Down);
            if m.items()[m.main.selected] == Item::Controls {
                m.key(Scancode::Return);
            }
        }
        for _ in 0..4 {
            m.key(Scancode::Down);
        }
        m.key(Scancode::Return);
        assert_eq!(m.key(Scancode::Backspace), None, "reserved");
        let mut want = Settings::default();
        want.keys[4] = Scancode::Up;
        assert_eq!(m.key(Scancode::Up), Some(Action::Controls(want)));
        m.key(Scancode::Up);
        m.key(Scancode::Up);
        m.key(Scancode::Up);
        m.key(Scancode::Up);
        m.key(Scancode::Return);
        m.key(Scancode::D);
        assert_eq!(&m.controls.keys[..2], &[Scancode::D, Scancode::A]);
        // throwing: no key, a pad button (taken from Jump: swapped)
        for _ in 0..6 {
            m.key(Scancode::Down);
        }
        m.key(Scancode::Return);
        assert!(m.waiting());
        assert_eq!(m.key(Scancode::T), None, "no key for throwing");
        let a = PadInput::Button(sdl3::gamepad::Button::South);
        let r = m.pad(a);
        assert_eq!(m.controls.pad[6], a);
        assert_eq!(m.controls.pad[4], crate::settings::DEFAULT_PAD[6]);
        assert_eq!(r, Some(Action::Controls(m.controls)));
        // Start cancels
        m.key(Scancode::Return);
        assert_eq!(m.pad(PadInput::Button(sdl3::gamepad::Button::Start)), None);
        assert!(!m.waiting());
        m.key(Scancode::Down);
        assert_eq!(m.key(Scancode::Return), Some(Action::Controls(Settings::default())));
        m.key(Scancode::Escape);
        assert_eq!(m.page, Page::Main);
    }

    /// The Debug submenu: only with `--debug`; it holds the platform
    /// edges and the crawler; Back and Escape return to its row.
    #[test]
    fn debug_submenu() {
        let mut m = Menu::new(vec!["One".into()]);
        assert!(!m.items().contains(&Item::Debug));
        assert!(!m.items().contains(&Item::Edge));
        m.debug = true;
        let at = m.items().iter().position(|&i| i == Item::Debug).unwrap();
        m.main.select(at);
        assert_eq!(m.key(Scancode::Return), None);
        assert_eq!(m.page, Page::Debug);
        assert_eq!(m.key(Scancode::Return), Some(Action::Edge));
        m.key(Scancode::Down);
        assert_eq!(m.key(Scancode::Return), Some(Action::Crawler));
        m.key(Scancode::Down);
        m.key(Scancode::Return);
        assert_eq!((m.page, m.main.selected), (Page::Main, at));
        m.choose(Item::Debug);
        m.key(Scancode::Escape);
        assert_eq!((m.page, m.main.selected), (Page::Main, at));
    }

    /// The main box over the title stays under the rail and on the screen,
    /// with the Debug entry too.
    #[test]
    fn main_box_fits_under_the_rail() {
        for rows in [6, 7, 8] {
            let r = main_area(rows, true);
            assert!(r.top >= RAIL && r.bottom <= HEIGHT as i32, "{rows}: {r:?}");
            let r = main_area(rows + 1, false);
            assert!(r.top >= 0 && r.bottom <= HEIGHT as i32, "{rows}: {r:?}");
        }
    }
}
