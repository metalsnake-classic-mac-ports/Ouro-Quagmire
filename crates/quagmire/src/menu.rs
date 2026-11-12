//! The main menu over the title picture (PICT 128), in the style of the
//! status bar: black boxes with a yellow frame, yellow Chicago text, the
//! chosen line inverted. It replaces the original's menu bar (File: New
//! Game, Abort Game, Password Continue, Review Movies, Print Registration
//! Form, Quit; Game: Pause, Sound, Set Controls, Help) by the Ouro ports'
//! rules: Resume / Continue first, a level selection instead of Password
//! Continue, no registration form, and the keys set in a list of the
//! actions (any key) instead of the original's keys dialog.

use quagmire_core::rect::Rect;
use sdl3::keyboard::Scancode;

use crate::records::{Records, clock};
use crate::settings::{DEFAULT_KEYS, KEYS, Settings};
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
    Sound,
    Quit,
    /// A key of the game changed (saved at once)
    Keys([Scancode; KEYS]),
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
    Quit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    Main,
    /// The level selection: the chosen level (0-based) and the first shown
    Levels { first: usize },
    /// A help page (index into `HELP`)
    Help(usize),
    /// The game's keys: the row chosen is `selected` (the actions, then
    /// Defaults, Back); `waiting` for the new key
    Controls { waiting: bool },
}

/// The keys page: the actions' names and what they do.
const ACTIONS: [(&str, &str); KEYS] = [
    ("Left", "Walk left"),
    ("Right", "Walk right"),
    ("Down / Duck", "Duck, climb down"),
    ("Up", "Climb up"),
    ("Jump", "Jump over gaps and enemies"),
    ("Special", "Use a teleporter, a switch"),
];
/// The page's rows in the picture's order (UP above DOWN/DUCK, as the
/// original's dialog lists them): indexes into the keys.
const ORDER: [usize; KEYS] = [0, 1, 3, 2, 4, 5];
const CONTROL_ROWS: usize = KEYS + 2;
/// The rows, then room for two lines: the chosen row's text and the mouse.
const CONTROLS: Rect = Rect::set(96, 50, 416, 50 + CONTROL_ROWS as i16 * ROW + 16 + 40);

pub struct Menu {
    pub page: Page,
    selected: usize,
    /// A game is under way (Resume is offered, Escape resumes)
    pub game: bool,
    /// A saved game is there (Continue is offered when no game is under way)
    pub saved: bool,
    /// The levels' names
    names: Vec<String>,
    /// The game's keys
    pub keys: [Scancode; KEYS],
}

/// The main box: centred, under the title's sign.
fn main_rect(rows: usize) -> Rect {
    Rect::set(176, 200, 336, 200 + rows as i16 * ROW + 16)
}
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
        Menu { page: Page::Main, selected: 0, game: false, saved: false, names, keys: DEFAULT_KEYS }
    }

    pub fn open(&mut self, game: bool, saved: bool) {
        self.page = Page::Main;
        self.game = game;
        self.saved = saved;
        self.selected = 0;
    }

    fn items(&self) -> Vec<Item> {
        let mut v = Vec::new();
        if self.game {
            v.push(Item::Resume);
            v.push(Item::Timeline);
        } else if self.saved {
            v.push(Item::Continue);
        }
        v.extend([Item::NewGame, Item::Levels, Item::Controls, Item::Help, Item::Sound, Item::Quit]);
        v
    }

    fn label(item: Item, sound: bool) -> String {
        match item {
            Item::Resume => "Resume".into(),
            Item::Continue => "Continue".into(),
            Item::Timeline => "Timeline".into(),
            Item::NewGame => "New Game".into(),
            Item::Levels => "Levels".into(),
            Item::Controls => "Set Controls".into(),
            Item::Help => "Help".into(),
            Item::Sound => format!("Sound: {}", if sound { "On" } else { "Off" }),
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
                    _ => {}
                }
            }
            Page::Levels { first } => {
                let n = self.names.len();
                let mut sel = self.selected;
                match code {
                    Scancode::Up => sel = (sel + n - 1) % n,
                    Scancode::Down => sel = (sel + 1) % n,
                    Scancode::PageUp => sel = sel.saturating_sub(LIST_ROWS),
                    Scancode::PageDown => sel = (sel + LIST_ROWS).min(n - 1),
                    Scancode::Home => sel = 0,
                    Scancode::End => sel = n - 1,
                    Scancode::Return | Scancode::KpEnter | Scancode::Space => return Some(Action::Level(sel as i16 + 1)),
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
                // be taken
                if !crate::settings::reserved(code) {
                    let mut s = Settings { keys: self.keys };
                    s.set_key(ORDER[self.selected], code);
                    self.keys = s.keys;
                    self.page = Page::Controls { waiting: false };
                    return Some(Action::Keys(self.keys));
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

    /// The mouse moved to (x, y) in picture pixels: the line under it is
    /// chosen; a click there takes it.
    pub fn mouse(&mut self, x: i16, y: i16, click: bool) -> Option<Action> {
        match self.page.clone() {
            Page::Main => {
                let items = self.items();
                if let Some(k) = row_at(main_rect(items.len()), x, y, items.len()) {
                    self.selected = k;
                    if click {
                        return self.choose(items[k]);
                    }
                }
            }
            Page::Levels { first } => {
                if let Some(k) = row_at(Rect::set(LIST.left, LIST.top + 8, LIST.left + COLUMN, LIST.bottom), x, y, LIST_ROWS) {
                    let sel = first + k;
                    if sel < self.names.len() {
                        self.selected = sel;
                        if click {
                            return Some(Action::Level(sel as i16 + 1));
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
            let max = self.names.len().saturating_sub(LIST_ROWS);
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
            Item::Quit => Some(Action::Quit),
        }
    }

    /// Return on a row of the keys page: wait for an action's key, the
    /// defaults, or back.
    fn take_control_row(&mut self) -> Option<Action> {
        match self.selected {
            k if k < KEYS => self.page = Page::Controls { waiting: true },
            KEYS => {
                self.keys = DEFAULT_KEYS;
                return Some(Action::Keys(self.keys));
            }
            _ => self.back(Item::Controls),
        }
        None
    }

    fn back(&mut self, to: Item) {
        self.page = Page::Main;
        self.selected = self.items().iter().position(|&i| i == to).unwrap_or(0);
    }

    /// Draw the menu into `c` (the picture behind it is drawn first:
    /// the title, a help page, or the game when `game_picture` is given) and
    /// return its texts.
    /// The level chosen in the level selection (1-based).
    pub fn chosen_level(&self) -> Option<i16> {
        matches!(self.page, Page::Levels { .. }).then_some(self.selected as i16 + 1)
    }

    /// `preview`: the chosen level's start picture (level selection).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, c: &mut Canvas, assets: &Assets, fonts: &Fonts, game_picture: Option<&Canvas>, sound: bool, records: &Records, preview: Option<&Canvas>) -> Vec<Line> {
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
            (None, Some(t)) => c.picture(t),
            _ => c.fill(Rect::set(0, 0, WIDTH as i16, HEIGHT as i16), BLACK),
        }
        match self.page {
            Page::Main => {
                let items = self.items();
                let r = main_rect(items.len());
                panel(c, r);
                for (k, &item) in items.iter().enumerate() {
                    let top = r.top + 8 + k as i16 * ROW;
                    let chosen = k == self.selected;
                    if chosen {
                        c.fill(Rect::set(r.left + 4, top, r.right - 4, top + ROW), YELLOW);
                    }
                    let text = Self::label(item, sound);
                    let w = fonts.width(Face::Chicago, 12.0, &text);
                    let x = (r.left + r.right) as f32 / 2.0 - w / 2.0;
                    lines.push(Line { x, baseline: (top + 13) as f32, size: 12.0, face: Face::Chicago, color: if chosen { BLACK } else { YELLOW }, text });
                }
                lines.push(hint(fonts, "↑ ↓ choose   Return: take"));
            }
            Page::Levels { first } => {
                panel(c, LIST);
                for k in 0..LIST_ROWS {
                    let n = first + k;
                    if n >= self.names.len() {
                        break;
                    }
                    let top = LIST.top + 16 + k as i16 * 16;
                    let chosen = n == self.selected;
                    if chosen {
                        c.fill(Rect::set(LIST.left + 4, top - 2, LIST.left + COLUMN, top + 14), YELLOW);
                    }
                    let color = if chosen { BLACK } else { YELLOW };
                    let base = (top + 10) as f32;
                    let num = (n + 1).to_string();
                    lines.push(Line { x: (LIST.left + 30) as f32 - fonts.width(Face::Chicago, 10.0, &num), baseline: base, size: 10.0, face: Face::Chicago, color, text: num });
                    // done: a tick before the name
                    if records.levels.contains_key(&(n as i16 + 1)) {
                        tick(c, LIST.left + 36, top + 1, if chosen { BLACK } else { YELLOW });
                    }
                    let name = &self.names[n];
                    let room = (COLUMN - 56) as f32;
                    let w = fonts.width(Face::Chicago, 10.0, name);
                    let size = if w > room { 10.0 * room / w } else { 10.0 };
                    lines.push(Line { x: (LIST.left + 50) as f32, baseline: base, size, face: Face::Chicago, color, text: name.clone() });
                }
                // the chosen level: its start picture and records
                let (px, py) = PREVIEW;
                c.fill(Rect::set(px - 1, py - 1, px + 257, py + 183), YELLOW);
                if let Some(p) = preview {
                    for y in 0..182 {
                        for x in 0..256 {
                            c.rgb[(py + y) as usize * WIDTH + (px + x) as usize] = p.rgb[(2 * y as usize) * WIDTH + 2 * x as usize];
                        }
                    }
                }
                let n = self.selected as i16 + 1;
                let row = |k: i16, text: String| Line { x: px as f32, baseline: (py + 196 + 13 * k) as f32, size: 10.0, face: Face::Chicago, color: YELLOW, text };
                match records.levels.get(&n) {
                    Some(r) => {
                        let t = |t: crate::records::Time| format!("{}  ({} {})", clock(t.frames), t.deaths, if t.deaths == 1 { "death" } else { "deaths" });
                        lines.push(row(0, format!("Best:     {}", t(r.best))));
                        lines.push(row(1, format!("First:    {}", t(r.first))));
                        lines.push(row(2, format!("Latest:  {}", t(r.latest))));
                    }
                    None => lines.push(row(0, "Not done yet".into())),
                }
                // more above / below: small triangles at the right
                if first > 0 {
                    triangle(c, LIST.left + COLUMN - 14, LIST.top + 6, false);
                }
                if first + LIST_ROWS < self.names.len() {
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
                    let (label, value) = match k {
                        _ if k < KEYS => {
                            let action = ORDER[k];
                            let value = if waiting && chosen { "press a key...".to_string() } else { crate::keys::name(self.keys[action]) };
                            (ACTIONS[action].0, value)
                        }
                        KEYS => ("Defaults", String::new()),
                        _ => ("Back", String::new()),
                    };
                    lines.push(Line { x: (r.left + 16) as f32, baseline: base, size: 12.0, face: Face::Chicago, color, text: label.into() });
                    lines.push(Line { x: (r.left + 176) as f32, baseline: base, size: 12.0, face: Face::Chicago, color, text: value });
                }
                let about = match self.selected {
                    k if k < KEYS => ACTIONS[ORDER[k]].1,
                    KEYS => "A D S W, Space, Q (the original's keys)",
                    _ => "Back to the menu",
                };
                let mid = |fonts: &Fonts, y: i16, text: &str| {
                    let w = fonts.width(Face::Chicago, 10.0, text);
                    Line { x: WIDTH as f32 / 2.0 - w / 2.0, baseline: y as f32, size: 10.0, face: Face::Chicago, color: YELLOW, text: text.into() }
                };
                lines.push(mid(fonts, r.bottom - 26, about));
                lines.push(mid(fonts, r.bottom - 10, "Mouse: up and down aims, the button throws"));
                lines.push(hint(fonts, if waiting { "Press the new key   Esc: keep the old one" } else { "↑ ↓ choose   Return: change   Esc: back" }));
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
        let mut want = DEFAULT_KEYS;
        want[4] = Scancode::Up;
        assert_eq!(m.key(Scancode::Up), Some(Action::Keys(want)));
        m.key(Scancode::Up);
        m.key(Scancode::Up);
        m.key(Scancode::Up);
        m.key(Scancode::Up);
        m.key(Scancode::Return);
        m.key(Scancode::D);
        assert_eq!(&m.keys[..2], &[Scancode::D, Scancode::A]);
        m.key(Scancode::Up);
        m.key(Scancode::Up);
        assert_eq!(m.key(Scancode::Return), Some(Action::Keys(DEFAULT_KEYS)));
        m.key(Scancode::Escape);
        assert_eq!(m.page, Page::Main);
    }
}
