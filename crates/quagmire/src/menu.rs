//! The main menu over the title picture (PICT 128), in the style of the
//! status bar: black boxes with a yellow frame, yellow Chicago text, the
//! chosen line inverted. It replaces the original's menu bar (File: New
//! Game, Abort Game, Password Continue, Review Movies, Print Registration
//! Form, Quit; Game: Pause, Sound, Set Controls, Help) by the Ouro ports'
//! rules: Resume / Continue first, a level selection instead of Password
//! Continue (with the story sequences in place of Review Movies), no
//! registration form, and the keys set in a list of the
//! actions (any key, and a gamepad's buttons) instead of the original's
//! keys dialog. With `--debug` a Debug submenu holds options for
//! comparing (the platform edges, the crawler's frames).

use quagmire_core::rect::Rect;
use sdl3::keyboard::Scancode;

use crate::records::{Records, clock};
use crate::pad::PadInput;
use crate::settings::{KEYS, PAD, Settings};
use crate::render::{Assets, Canvas, HEIGHT, WIDTH};
use crate::text::{Face, Fonts, Line};

const TITLE: i16 = 128;
/// The help pages in the original's order (seg2: 180, then 151, then 181).
pub const HELP: [i16; 3] = [180, 151, 181];

const YELLOW: [u8; 3] = [255, 255, 0];
const BLACK: [u8; 3] = [0, 0, 0];
const DIM: [u8; 3] = [136, 136, 0];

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    Main,
    /// The Debug submenu, drawn as the main page
    Debug,
    /// The level selection: the chosen row is `selected`, the first shown
    Levels { first: usize },
    /// A help page (index into `HELP`)
    Help(usize),
    /// The game's keys and pad buttons: the row chosen is `selected` (the
    /// actions and throwing, then Defaults, Back); `waiting` for the new
    /// key or button
    Controls { waiting: bool },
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
/// The page's rows in the picture's order (UP above DOWN/DUCK, as the
/// original's dialog lists them): indexes into the bindings.
const ORDER: [usize; PAD] = [0, 1, 3, 2, 4, 5, 6];
const CONTROL_ROWS: usize = PAD + 2;
/// The rows, then room for two lines: the chosen row's text and the aim.
const CONTROLS: Rect = Rect::set(56, 40, 456, 40 + CONTROL_ROWS as i16 * ROW + 16 + 40);
/// The columns: action, key, pad
const KEY_COLUMN: i16 = 150;
const PAD_COLUMN: i16 = 280;

pub struct Menu {
    pub page: Page,
    selected: usize,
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
}

/// The main box and its row height. Over the title: under the rail
/// (y 236 on), where the credits sign does not pass, in rows of 14; over
/// the game: centred low, in rows of 18, moved up when it would not fit.
fn main_layout(rows: usize, title: bool) -> (Rect, i16) {
    if title {
        let h = rows as i16 * TITLE_ROW + 16;
        let top = (RAIL + (HEIGHT as i16 - RAIL - h) / 2).max(RAIL).min(HEIGHT as i16 - h);
        return (Rect::set(150, top, 362, top + h), TITLE_ROW);
    }
    let h = rows as i16 * ROW + 16;
    let top = 200.min(HEIGHT as i16 - 8 - h);
    (Rect::set(150, top, 362, top + h), ROW)
}
/// The title's rail ends here (the credits sign runs on it, y 180..232).
const RAIL: i16 = 236;
const TITLE_ROW: i16 = 14;
const ROW: i16 = 18;
/// The level list: 14 rows.
const LIST: Rect = Rect::set(8, 20, 504, 20 + LIST_ROWS as i16 * 16 + 32);
/// The list's column (the rest shows the chosen level)
const COLUMN: i16 = 236;
/// The chosen level's start picture at half size, and its records under it
const PREVIEW: (i16, i16) = (LIST.left + COLUMN + 4, LIST.top + 12);
const LIST_ROWS: usize = 14;

impl Menu {
    pub fn new(names: Vec<String>) -> Menu {
        Menu { page: Page::Main, selected: 0, game: false, saved: false, names, controls: Settings::default(), edge: Default::default(), fix_crawler: true, debug: false, from_library: false }
    }

    pub fn open(&mut self, game: bool, saved: bool) {
        self.page = Page::Main;
        self.game = game;
        self.saved = saved;
        self.selected = 0;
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

    /// A key pressed in the menu.
    pub fn key(&mut self, code: Scancode) -> Option<Action> {
        match self.page.clone() {
            Page::Main => {
                let items = self.items();
                match code {
                    Scancode::Up => self.selected = (self.selected + items.len() - 1) % items.len(),
                    Scancode::Down => self.selected = (self.selected + 1) % items.len(),
                    Scancode::Return | Scancode::KpEnter | Scancode::Space => return self.choose(items[self.selected]),
                    Scancode::Escape if self.game => return Some(Action::Resume),
                    Scancode::Escape if self.from_library => return Some(Action::Games),
                    _ => {}
                }
            }
            Page::Debug => {
                let items = self.items();
                match code {
                    Scancode::Up => self.selected = (self.selected + items.len() - 1) % items.len(),
                    Scancode::Down => self.selected = (self.selected + 1) % items.len(),
                    Scancode::Return | Scancode::KpEnter | Scancode::Space => return self.choose(items[self.selected]),
                    Scancode::Escape => self.back(Item::Debug),
                    _ => {}
                }
            }
            Page::Levels { first } => {
                let entries = self.entries();
                let n = entries.len();
                let mut sel = self.selected;
                match code {
                    Scancode::Up => sel = (sel + n - 1) % n,
                    Scancode::Down => sel = (sel + 1) % n,
                    Scancode::PageUp => sel = sel.saturating_sub(LIST_ROWS),
                    Scancode::PageDown => sel = (sel + LIST_ROWS).min(n - 1),
                    Scancode::Home => sel = 0,
                    Scancode::End => sel = n - 1,
                    Scancode::Return | Scancode::KpEnter | Scancode::Space => return Some(Self::take(entries[sel])),
                    Scancode::Escape => {
                        self.back(Item::Levels);
                        return None;
                    }
                    _ => {}
                }
                self.selected = sel;
                let first = if sel < first { sel } else if sel >= first + LIST_ROWS { sel + 1 - LIST_ROWS } else { first };
                self.page = Page::Levels { first };
            }
            Page::Controls { waiting: true } => {
                // Escape cancels; the menu's and the shortcuts' keys cannot
                // be taken, nor a key for throwing (the mouse button's)
                let action = ORDER[self.selected];
                if !crate::settings::reserved(code) && action < KEYS {
                    self.controls.set_key(action, code);
                    self.page = Page::Controls { waiting: false };
                    return Some(Action::Controls(self.controls));
                }
                if code == Scancode::Escape {
                    self.page = Page::Controls { waiting: false };
                }
            }
            Page::Controls { waiting: false } => match code {
                Scancode::Up => self.selected = (self.selected + CONTROL_ROWS - 1) % CONTROL_ROWS,
                Scancode::Down | Scancode::Tab => self.selected = (self.selected + 1) % CONTROL_ROWS,
                Scancode::Return | Scancode::KpEnter | Scancode::Space => return self.take_control_row(),
                Scancode::Escape => self.back(Item::Controls),
                _ => {}
            },
            Page::Help(k) => match code {
                Scancode::Escape => self.back(Item::Help),
                Scancode::Left | Scancode::Up if k > 0 => self.page = Page::Help(k - 1),
                _ if k + 1 < HELP.len() => self.page = Page::Help(k + 1),
                _ => self.back(Item::Help),
            },
        }
        None
    }

    /// Waiting for a key or button on the keys page.
    pub fn waiting(&self) -> bool {
        self.page == Page::Controls { waiting: true }
    }

    /// A pad button or trigger while waiting on the keys page: it is the
    /// action's (swapped with one that had it); Start cancels.
    pub fn pad(&mut self, input: PadInput) -> Option<Action> {
        if !self.waiting() {
            return None;
        }
        if crate::pad::reserved(input) {
            if input == PadInput::Button(sdl3::gamepad::Button::Start) {
                self.page = Page::Controls { waiting: false };
            }
            return None;
        }
        self.controls.set_pad(ORDER[self.selected], input);
        self.page = Page::Controls { waiting: false };
        Some(Action::Controls(self.controls))
    }

    /// The mouse moved to (x, y) in picture pixels: the line under it is
    /// chosen; a click there takes it.
    pub fn mouse(&mut self, x: i16, y: i16, click: bool) -> Option<Action> {
        match self.page.clone() {
            Page::Main | Page::Debug => {
                let items = self.items();
                if let Some(k) = row_at(main_layout(items.len(), !self.game).0, x, y, items.len()) {
                    self.selected = k;
                    if click {
                        return self.choose(items[k]);
                    }
                }
            }
            Page::Levels { first } => {
                if let Some(k) = row_at(Rect::set(LIST.left, LIST.top + 8, LIST.left + COLUMN, LIST.bottom), x, y, LIST_ROWS) {
                    let sel = first + k;
                    let entries = self.entries();
                    if sel < entries.len() {
                        self.selected = sel;
                        if click {
                            return Some(Self::take(entries[sel]));
                        }
                    }
                }
            }
            Page::Controls { waiting: false } => {
                if let Some(k) = row_at(Rect::set(CONTROLS.left, CONTROLS.top, CONTROLS.right, CONTROLS.bottom - 40), x, y, CONTROL_ROWS) {
                    self.selected = k;
                    if click {
                        return self.take_control_row();
                    }
                }
            }
            Page::Controls { waiting: true } => {}
            Page::Help(_) if click => return self.key(Scancode::Space),
            Page::Help(_) => {}
        }
        None
    }

    /// The mouse wheel in the level list.
    pub fn wheel(&mut self, dy: f32) {
        if let Page::Levels { first } = self.page {
            let max = self.entries().len().saturating_sub(LIST_ROWS);
            let first = (first as i32 - dy.round() as i32).clamp(0, max as i32) as usize;
            self.page = Page::Levels { first };
        }
    }

    fn choose(&mut self, item: Item) -> Option<Action> {
        match item {
            Item::Resume => Some(Action::Resume),
            Item::Continue => Some(Action::Continue),
            Item::Timeline => Some(Action::Timeline),
            Item::NewGame => Some(Action::NewGame),
            Item::Levels => {
                self.selected = 0;
                self.page = Page::Levels { first: 0 };
                None
            }
            Item::Controls => {
                self.selected = 0;
                self.page = Page::Controls { waiting: false };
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
                self.selected = 0;
                self.page = Page::Debug;
                None
            }
            Item::Back => {
                self.back(Item::Debug);
                None
            }
            Item::Quit => Some(Action::Quit),
        }
    }

    /// Return on a row of the keys page: wait for an action's key, the
    /// defaults, or back.
    fn take_control_row(&mut self) -> Option<Action> {
        match self.selected {
            k if k < PAD => self.page = Page::Controls { waiting: true },
            PAD => {
                self.controls = Settings::default();
                return Some(Action::Controls(self.controls));
            }
            _ => self.back(Item::Controls),
        }
        None
    }

    fn back(&mut self, to: Item) {
        self.page = Page::Main;
        self.selected = self.items().iter().position(|&i| i == to).unwrap_or(0);
    }

    /// The row chosen in the level selection.
    pub fn chosen(&self) -> Option<Entry> {
        matches!(self.page, Page::Levels { .. }).then(|| self.entries().get(self.selected).copied()).flatten()
    }

    /// Draw the menu into `c` (the picture behind it is drawn first:
    /// the title, a help page, or the game when `game_picture` is given) and
    /// return its texts. `preview`: the chosen level's start picture or the
    /// chosen movie's still (level selection). `on_title` draws onto the
    /// title under the main page's box (the credits sign).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        c: &mut Canvas,
        assets: &Assets,
        fonts: &Fonts,
        game_picture: Option<&Canvas>,
        sound: bool,
        records: &Records,
        preview: Option<&Canvas>,
        on_title: impl FnOnce(&mut Canvas),
    ) -> Vec<Line> {
        let mut lines = Vec::new();
        if let Page::Help(k) = self.page {
            if let Some(p) = assets.pictures.get(&HELP[k]) {
                c.picture(p);
            }
            lines.push(hint(fonts, "Any key: next page   Esc: back"));
            return lines;
        }
        match (game_picture, assets.pictures.get(&TITLE)) {
            (Some(g), _) => c.rgb.copy_from_slice(&g.rgb),
            (None, Some(t)) => {
                c.picture(t);
                if matches!(self.page, Page::Main | Page::Debug) {
                    on_title(c);
                }
            }
            _ => c.fill(Rect::set(0, 0, WIDTH as i16, HEIGHT as i16), BLACK),
        }
        match self.page {
            Page::Main | Page::Debug => {
                let items = self.items();
                let (r, row) = main_layout(items.len(), !self.game);
                panel(c, r);
                for (k, &item) in items.iter().enumerate() {
                    let top = r.top + 8 + k as i16 * row;
                    let chosen = k == self.selected;
                    if chosen {
                        c.fill(Rect::set(r.left + 4, top, r.right - 4, top + row), YELLOW);
                    }
                    let text = self.label(item, sound);
                    let w = fonts.width(Face::Chicago, 12.0, &text);
                    let x = (r.left + r.right) as f32 / 2.0 - w / 2.0;
                    lines.push(Line { x, baseline: (top + row / 2 + 4) as f32, size: 12.0, face: Face::Chicago, color: if chosen { BLACK } else { YELLOW }, text });
                }
                // at the top: the box reaches the title's bottom
                if self.page == Page::Main && !self.game && self.from_library {
                    let mut l = hint(fonts, "Esc: back to the games");
                    l.baseline = 12.0;
                    lines.push(l);
                }
            }
            Page::Levels { first } => {
                panel(c, LIST);
                let entries = self.entries();
                let done = |n: i16| records.done(n);
                for k in 0..LIST_ROWS {
                    let n = first + k;
                    let Some(&entry) = entries.get(n) else { break };
                    let top = LIST.top + 16 + k as i16 * 16;
                    let chosen = n == self.selected;
                    if chosen {
                        c.fill(Rect::set(LIST.left + 4, top - 2, LIST.left + COLUMN, top + 14), YELLOW);
                    }
                    let color = if chosen { BLACK } else { YELLOW };
                    let base = (top + 10) as f32;
                    let name = match entry {
                        Entry::Level(level) => {
                            let num = level.to_string();
                            lines.push(Line { x: (LIST.left + 30) as f32 - fonts.width(Face::Chicago, 10.0, &num), baseline: base, size: 10.0, face: Face::Chicago, color, text: num });
                            // done: a tick before the name
                            if done(level) {
                                tick(c, LIST.left + 36, top + 1, color);
                            }
                            self.names[level as usize - 1].clone()
                        }
                        Entry::Movie(m) => {
                            // a play mark, dim while locked
                            let open = crate::movie::unlocked(m, done);
                            play_mark(c, LIST.left + 22, top + 1, if chosen { BLACK } else if open { YELLOW } else { DIM });
                            crate::movie::title(m)
                        }
                    };
                    let color = match entry {
                        Entry::Movie(m) if !chosen && !crate::movie::unlocked(m, done) => DIM,
                        _ => color,
                    };
                    let room = (COLUMN - 56) as f32;
                    let w = fonts.width(Face::Chicago, 10.0, &name);
                    let size = if w > room { 10.0 * room / w } else { 10.0 };
                    lines.push(Line { x: (LIST.left + 50) as f32, baseline: base, size, face: Face::Chicago, color, text: name });
                }
                // the chosen level: its start picture and records; the
                // chosen movie: a still, or what unlocks it
                let (px, py) = PREVIEW;
                c.fill(Rect::set(px - 1, py - 1, px + 257, py + 183), YELLOW);
                c.fill(Rect::set(px, py, px + 256, py + 182), BLACK);
                let entry = entries.get(self.selected).copied().unwrap_or(Entry::Level(1));
                let open = match entry {
                    Entry::Movie(m) => crate::movie::unlocked(m, done),
                    Entry::Level(_) => true,
                };
                if let (Some(p), true) = (preview, open) {
                    for y in 0..182 {
                        for x in 0..256 {
                            c.rgb[(py + y) as usize * WIDTH + (px + x) as usize] = p.rgb[(2 * y as usize) * WIDTH + 2 * x as usize];
                        }
                    }
                }
                let row = |k: i16, text: String| Line { x: px as f32, baseline: (py + 196 + 13 * k) as f32, size: 10.0, face: Face::Chicago, color: YELLOW, text };
                match entry {
                    Entry::Level(n) => match records.levels.get(&n) {
                        Some(r) => {
                            let t = |t: crate::records::Time| format!("{}  ({} {})", clock(t.frames), t.deaths, if t.deaths == 1 { "death" } else { "deaths" });
                            lines.push(row(0, format!("Best:     {}", t(r.best))));
                            lines.push(row(1, format!("First:    {}", t(r.first))));
                            lines.push(row(2, format!("Latest:  {}", t(r.latest))));
                        }
                        None => lines.push(row(0, "Not done yet".into())),
                    },
                    Entry::Movie(m) => match crate::movie::needs(m) {
                        Some((a, b)) if !open => {
                            let have = (a..=b).filter(|&k| done(k)).count();
                            let locked = "Locked";
                            let w = fonts.width(Face::Chicago, 12.0, locked);
                            lines.push(Line { x: px as f32 + 128.0 - w / 2.0, baseline: (py + 95) as f32, size: 12.0, face: Face::Chicago, color: DIM, text: locked.into() });
                            lines.push(row(0, format!("Finish levels {a} to {b} to unlock")));
                            lines.push(row(1, format!("this story sequence ({have} of 10 done).")));
                        }
                        _ => lines.push(row(0, "Story sequence: Return plays it".into())),
                    },
                }
                // more above / below: small triangles at the right
                if first > 0 {
                    triangle(c, LIST.left + COLUMN - 14, LIST.top + 6, false);
                }
                if first + LIST_ROWS < entries.len() {
                    triangle(c, LIST.left + COLUMN - 14, LIST.bottom - 12, true);
                }
                lines.push(hint(fonts, "↑ ↓ choose   Return: play   Esc: back"));
            }
            Page::Controls { waiting } => {
                let r = CONTROLS;
                panel(c, r);
                c.fill(Rect::set(r.left + 12, r.bottom - 44, r.right - 12, r.bottom - 43), DIM);
                for k in 0..CONTROL_ROWS {
                    let top = r.top + 8 + k as i16 * ROW;
                    let chosen = k == self.selected;
                    if chosen {
                        c.fill(Rect::set(r.left + 4, top, r.right - 4, top + ROW), YELLOW);
                    }
                    let color = if chosen { BLACK } else { YELLOW };
                    let base = (top + 13) as f32;
                    let (label, key, pad) = match k {
                        _ if k < PAD => {
                            let action = ORDER[k];
                            let key = if action < KEYS { crate::keys::name(self.controls.keys[action]) } else { "Mouse button".into() };
                            (ACTIONS[action].0, key, self.controls.pad[action].label())
                        }
                        PAD => ("Defaults", String::new(), String::new()),
                        _ => ("Back", String::new(), String::new()),
                    };
                    lines.push(Line { x: (r.left + 16) as f32, baseline: base, size: 12.0, face: Face::Chicago, color, text: label.into() });
                    if waiting && chosen {
                        let ask = if ORDER[k] < KEYS { "press a key or a pad button..." } else { "press a pad button..." };
                        lines.push(Line { x: (r.left + KEY_COLUMN) as f32, baseline: base, size: 12.0, face: Face::Chicago, color, text: ask.into() });
                    } else {
                        lines.push(Line { x: (r.left + KEY_COLUMN) as f32, baseline: base, size: 12.0, face: Face::Chicago, color, text: key });
                        lines.push(Line { x: (r.left + PAD_COLUMN) as f32, baseline: base, size: 12.0, face: Face::Chicago, color, text: pad });
                    }
                }
                let about = match self.selected {
                    k if k < PAD => ACTIONS[ORDER[k]].1,
                    PAD => "A D S W, Space, Q (the original's keys); D-pad, A, B, RT",
                    _ => "Back to the menu",
                };
                let mid = |fonts: &Fonts, y: i16, text: &str| {
                    let w = fonts.width(Face::Chicago, 10.0, text);
                    Line { x: WIDTH as f32 / 2.0 - w / 2.0, baseline: y as f32, size: 10.0, face: Face::Chicago, color: YELLOW, text: text.into() }
                };
                lines.push(mid(fonts, r.bottom - 26, about));
                lines.push(mid(fonts, r.bottom - 10, "Aim: the mouse or the right stick, up and down; the left stick walks"));
                lines.push(hint(fonts, if waiting { "Press the new key or button   Esc / Start: keep the old one" } else { "↑ ↓ choose   Return: change   Esc: back" }));
            }
            Page::Help(_) => {}
        }
        lines
    }
}

/// A box like the status bar's: black, a yellow frame.
fn panel(c: &mut Canvas, r: Rect) {
    c.fill(r, YELLOW);
    c.fill(Rect::set(r.left + 2, r.top + 2, r.right - 2, r.bottom - 2), BLACK);
}

/// A triangle 9 px wide, 5 high, pointing down or up, at (x, y).
fn triangle(c: &mut Canvas, x: i16, y: i16, down: bool) {
    for k in 0..5 {
        let row = if down { y + k } else { y + 4 - k };
        c.fill(Rect::set(x + k, row, x + 9 - k, row + 1), DIM);
    }
}

/// A play mark (a triangle pointing right), 7 x 9.
fn play_mark(c: &mut Canvas, x: i16, y: i16, color: [u8; 3]) {
    for k in 0..5 {
        c.fill(Rect::set(x, y + k, x + 2 + k * 3 / 2, y + 1 + k), color);
        c.fill(Rect::set(x, y + 8 - k, x + 2 + k * 3 / 2, y + 9 - k), color);
    }
}

/// A tick mark, 9 x 8.
fn tick(c: &mut Canvas, x: i16, y: i16, color: [u8; 3]) {
    for k in 0..4 {
        c.fill(Rect::set(x + k, y + 4 + k, x + k + 2, y + 6 + k), color);
    }
    for k in 0..5 {
        c.fill(Rect::set(x + 4 + k, y + 6 - k, x + 6 + k, y + 8 - k), color);
    }
}

fn row_at(r: Rect, x: i16, y: i16, rows: usize) -> Option<usize> {
    if x < r.left || x >= r.right || y < r.top + 8 {
        return None;
    }
    let h = (r.bottom - r.top - 16) / rows.max(1) as i16;
    let k = ((y - r.top - 8) / h.max(1)) as usize;
    (k < rows).then_some(k)
}

/// A hint at the bottom of the picture.
fn hint(fonts: &Fonts, text: &str) -> Line {
    let w = fonts.width(Face::Chicago, 9.0, text);
    Line { x: WIDTH as f32 / 2.0 - w / 2.0, baseline: HEIGHT as f32 - 6.0, size: 9.0, face: Face::Chicago, color: YELLOW, text: text.into() }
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
    }

    /// Set Controls: jump onto the up arrow, then left onto D (right
    /// gets left's key); reserved keys are not taken; Defaults.
    #[test]
    fn set_controls() {
        let mut m = Menu::new(vec!["One".into()]);
        while m.page == Page::Main {
            m.key(Scancode::Down);
            if m.items()[m.selected] == Item::Controls {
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
        m.selected = at;
        assert_eq!(m.key(Scancode::Return), None);
        assert_eq!(m.page, Page::Debug);
        assert_eq!(m.key(Scancode::Return), Some(Action::Edge));
        m.key(Scancode::Down);
        assert_eq!(m.key(Scancode::Return), Some(Action::Crawler));
        m.key(Scancode::Down);
        m.key(Scancode::Return);
        assert_eq!((m.page.clone(), m.selected), (Page::Main, at));
        m.choose(Item::Debug);
        m.key(Scancode::Escape);
        assert_eq!((m.page.clone(), m.selected), (Page::Main, at));
    }
}
