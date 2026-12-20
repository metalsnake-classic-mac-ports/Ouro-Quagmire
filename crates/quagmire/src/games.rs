//! The program's first screen: the game library of ouro-ui with
//! Quagmire and Sammy the Cyclebot, each drawn in its game's style (the
//! theme follows the chosen game), their fan datasets, and adding packs -
//! dropped on the window or chosen in the file browser.
//!
//! The packs: both games' packs are built into the program; packs added
//! by the player are kept in SDL's pref folder (`Ouro Quagmire/packs/`,
//! as `<id>-<version>.zip`). Each is a fan dataset (rule 8 of the ports;
//! the format is ouro-packs' FORMAT.md) of the game its `pack.toml`
//! names, checked by `ouro-pack` when it is added: when on, its files are
//! loaded over the game's pack, file by file. `library.txt` there keeps
//! the game played last and the datasets switched on. "Get packs
//! online..." fetches packs from the pack library (`crate::get_packs`) and
//! installs them the same way.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::Result;
use ouro_ui::{Ink, Key, Mark, Rect, Role, Theme};
use quagmire_core::rect::Rect as QdRect;
use quagmire_data::pack::{read_zip, read_zip_some};
use sdl3::event::{Event, WindowEvent};
use sdl3::keyboard::Scancode;

use crate::render::Canvas;
use crate::{sammy_style, style};
use crate::text::{Face, Fonts, Fill, Line};
use crate::{Sys, play_mouse, present};

/// The library's screen: Sammy's size, the larger of the two.
pub const WIDTH: usize = 640;
pub const HEIGHT: usize = 480;
const SCREEN: Rect = Rect::new(0, 0, WIDTH as i32, HEIGHT as i32);

/// Sammy's pack, built into the program as Quagmire's is.
pub(crate) const SAMMY_PACK: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/ouro-sammy-data.zip"));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameId {
    Quagmire,
    Sammy,
}

impl GameId {
    const ALL: [GameId; 2] = [GameId::Quagmire, GameId::Sammy];

    pub fn id(self) -> &'static str {
        match self {
            GameId::Quagmire => "quagmire",
            GameId::Sammy => "sammy",
        }
    }

    /// Its folder for Continue (save.rs).
    pub fn save_folder(self) -> &'static str {
        match self {
            GameId::Quagmire => crate::save::QUAGMIRE,
            GameId::Sammy => crate::save::SAMMY,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            GameId::Quagmire => "Quagmire",
            GameId::Sammy => "Sammy the Cyclebot",
        }
    }

    fn from_id(id: &str) -> Option<GameId> {
        GameId::ALL.into_iter().find(|g| g.id() == id)
    }
}

/// How a game is started from the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// The saved game
    Continue,
    /// A new game (Quagmire: with the intro)
    New,
    /// The title and menu
    Menu,
}

pub enum Choice {
    Quit,
    Play(GameId, Start),
}

/// What a pack's `pack.toml` says that the library needs.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PackInfo {
    game: GameId,
    id: String,
    version: ouro_pack::semver::Version,
    name: String,
}

impl PackInfo {
    /// The file it is kept as in the packs folder.
    fn file(&self) -> String {
        format!("{}-{}.zip", self.id, self.version)
    }
}

/// What the manifest in a pack's zip says, if it is a pack for one of the
/// two games.
fn pack_info(zip_file: impl std::io::Read + std::io::Seek) -> Option<PackInfo> {
    let manifest = ouro_pack::read_manifest(zip_file).ok()?;
    Some(PackInfo { game: GameId::from_id(&manifest.game)?, id: manifest.id, version: manifest.version, name: manifest.name })
}

/// What a file is, for adding: an Ouro pack and its game.
fn what_file(path: &Path) -> Option<PackInfo> {
    let is_zip = path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("zip"));
    if !is_zip {
        return None;
    }
    pack_info(std::fs::File::open(path).ok()?)
}

fn note(path: &Path) -> Option<String> {
    what_file(path).map(|i| format!("Ouro pack for {}", i.game.name()))
}

fn pref_dir() -> Option<PathBuf> {
    crate::settings::pref_dir()
}

fn packs_dir() -> Option<PathBuf> {
    pref_dir().map(|d| d.join("packs"))
}

/// The game played last, the datasets switched on and the packs installed
/// from the pack library (`library.txt`: `last = sammy`, `on = file.zip`,
/// `online = id` lines).
#[derive(Debug, Default, PartialEq, Eq)]
struct Kept {
    last: Option<String>,
    on: Vec<String>,
    online: Vec<String>,
}

impl Kept {
    fn parse(text: &str) -> Kept {
        let mut k = Kept::default();
        for line in text.lines() {
            let Some((name, value)) = line.split_once('=') else { continue };
            match name.trim() {
                "last" => k.last = Some(value.trim().to_string()),
                "on" => k.on.push(value.trim().to_string()),
                "online" => k.online.push(value.trim().to_string()),
                _ => {}
            }
        }
        k
    }

    fn text(&self) -> String {
        let mut s = String::new();
        if let Some(l) = &self.last {
            s += &format!("last = {l}\n");
        }
        for f in &self.on {
            s += &format!("on = {f}\n");
        }
        for id in &self.online {
            s += &format!("online = {id}\n");
        }
        s
    }

    fn load() -> Kept {
        pref_dir().and_then(|d| std::fs::read_to_string(d.join("library.txt")).ok()).map(|t| Kept::parse(&t)).unwrap_or_default()
    }

    fn save(&self) {
        let Some(d) = pref_dir() else { return };
        if let Err(e) = std::fs::write(d.join("library.txt"), self.text()) {
            eprintln!("library.txt: {e}");
        }
    }
}

/// A dataset installed: its file in the packs folder.
struct Installed {
    file: String,
    info: PackInfo,
}

fn installed() -> Vec<Installed> {
    packs_dir().map(|dir| installed_in(&dir)).unwrap_or_default()
}

/// The packs in `dir`; files that are not packs (older datasets with only
/// a `pack.txt`) are passed over.
fn installed_in(dir: &Path) -> Vec<Installed> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<Installed> =
        entries.flatten().filter_map(|e| Some(Installed { file: e.file_name().to_string_lossy().into_owned(), info: what_file(&e.path())? })).collect();
    v.sort_by_key(|s| s.info.name.to_lowercase());
    v
}

/// Check the pack at `path` and copy it into `dir` (an older version of it
/// is replaced, on if it was); a new pack is switched on if `switch_on`
/// (the option "Packs Added"). Err: why it was not added.
fn install(path: &Path, dir: &Path, packs: &Packs, kept: &mut Kept, switch_on: bool) -> std::result::Result<PackInfo, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    install_bytes(&bytes, &path.display().to_string(), dir, packs, kept, switch_on)
}

/// [`install`] for a pack's bytes (`label` names it in the log).
fn install_bytes(bytes: &[u8], label: &str, dir: &Path, packs: &Packs, kept: &mut Kept, switch_on: bool) -> std::result::Result<PackInfo, String> {
    let manifest = ouro_pack::read_manifest(std::io::Cursor::new(bytes)).map_err(|problems| problems.join("; "))?;
    let Some(game) = GameId::from_id(&manifest.game) else { return Err(format!("a pack for {}, not for Quagmire or Sammy", manifest.game)) };
    if manifest.kind == ouro_pack::Kind::Levels {
        return Err("level packs cannot be played yet".to_string());
    }
    let report = ouro_pack::check(bytes, &packs.catalogue(game)?);
    if !report.ok() {
        for problem in &report.problems {
            eprintln!("{label}: {problem}");
        }
        return Err(report.problems[0].clone());
    }
    let info = PackInfo { game, id: manifest.id, version: manifest.version, name: manifest.name };
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    // the versions of it already here go; the new one is on if one of them was
    let mut was_on = false;
    for old in installed_in(dir).into_iter().filter(|s| s.info.id == info.id) {
        was_on |= kept.on.contains(&old.file);
        kept.on.retain(|f| *f != old.file);
        let _ = std::fs::remove_file(dir.join(&old.file));
    }
    let file = info.file();
    std::fs::write(dir.join(&file), bytes).map_err(|e| e.to_string())?;
    if (was_on || switch_on) && !kept.on.contains(&file) {
        kept.on.push(file);
    }
    Ok(info)
}

/// A game's files - its pack with the datasets switched on over it - and
/// the scale of each picture a dataset gave (its manifest's `scale`; the
/// game's own pictures and every other file at 1). Reads as the files.
#[derive(Clone, Default)]
pub struct GameFiles {
    files: BTreeMap<String, Vec<u8>>,
    scales: BTreeMap<String, usize>,
}

impl GameFiles {
    /// Files all at the original's scale (a pack given on the command line).
    pub fn plain(files: BTreeMap<String, Vec<u8>>) -> GameFiles {
        GameFiles { files, scales: BTreeMap::new() }
    }

    /// `over`'s files over these, its pictures at `scale`.
    fn extend(&mut self, over: BTreeMap<String, Vec<u8>>, scale: usize) {
        for (name, data) in over {
            if scale > 1 && name.ends_with(".png") {
                self.scales.insert(name.clone(), scale);
            } else {
                self.scales.remove(&name);
            }
            self.files.insert(name, data);
        }
    }

    /// The scale of file `name`'s picture.
    pub fn scale_of(&self, name: &str) -> usize {
        self.scales.get(name).copied().unwrap_or(1)
    }

    /// The scale the game draws at: the largest of its pictures' (1, 2 or
    /// 4, so each of them goes into it), or `OURO_SCALE`'s when that is
    /// more (a test aid).
    pub fn draw_scale(&self) -> usize {
        self.scales.values().copied().max().unwrap_or(1).max(crate::render::draw_scale())
    }
}

impl std::ops::Deref for GameFiles {
    type Target = BTreeMap<String, Vec<u8>>;
    fn deref(&self) -> &Self::Target {
        &self.files
    }
}

/// The built-in packs of both games.
pub struct Packs {
    quagmire: BTreeMap<String, Vec<u8>>,
    sammy: BTreeMap<String, Vec<u8>>,
}

impl Packs {
    pub fn load(quagmire: &[u8]) -> Result<Packs> {
        Ok(Packs { quagmire: read_zip(quagmire)?, sammy: read_zip(SAMMY_PACK)? })
    }

    fn base(&self, game: GameId) -> &BTreeMap<String, Vec<u8>> {
        match game {
            GameId::Quagmire => &self.quagmire,
            GameId::Sammy => &self.sammy,
        }
    }

    /// The game's files: its pack with the datasets switched on over it
    /// (their manifest and preview aside).
    pub fn files(&self, game: GameId) -> GameFiles {
        match packs_dir() {
            Some(dir) => self.files_with(game, &dir, &Kept::load()),
            None => GameFiles::plain(self.base(game).clone()),
        }
    }

    /// The game's files with the packs in `dir` that `kept` has on.
    fn files_with(&self, game: GameId, dir: &Path, kept: &Kept) -> GameFiles {
        let mut files = GameFiles::plain(self.base(game).clone());
        let game_file = |name: &str| name != ouro_pack::manifest::FILE && name != ouro_pack::check::PREVIEW;
        for set in installed_in(dir).into_iter().filter(|s| s.info.game == game && kept.on.contains(&s.file)) {
            let read = std::fs::read(dir.join(&set.file)).map_err(anyhow::Error::from).and_then(|bytes| {
                // the pack was checked when it was added: its pictures are at its scale
                let manifest = ouro_pack::read_manifest(std::io::Cursor::new(&bytes)).map_err(|problems| anyhow::anyhow!(problems.join("; ")))?;
                Ok((read_zip_some(&bytes, game_file)?, manifest.scale as usize))
            });
            match read {
                Ok((over, scale)) => files.extend(over, scale),
                Err(e) => eprintln!("{}: {e:#}", set.file),
            }
        }
        files
    }

    /// The catalogue a pack for `game` is checked against: its built-in
    /// pack, this port's version, its screen.
    fn catalogue(&self, game: GameId) -> std::result::Result<ouro_pack::Catalogue, String> {
        let port = ouro_pack::semver::Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;
        let screen = match game {
            GameId::Quagmire => (crate::render::WIDTH as u32, crate::render::HEIGHT as u32),
            GameId::Sammy => (crate::sammy::WIDTH as u32, crate::sammy::HEIGHT as u32),
        };
        let files = self.base(game).iter().map(|(path, bytes)| (path.as_str(), bytes.as_slice()));
        ouro_pack::Catalogue::from_files(files, game.id(), port, screen)
    }
}

/// The catalogue of a game by its id (`--catalogue`): the files and
/// picture sizes its packs are checked against, as text.
pub fn catalogue_text(id: &str) -> Result<String> {
    let game = GameId::from_id(id).ok_or_else(|| anyhow::anyhow!("no game {id}: quagmire or sammy"))?;
    let packs = Packs::load(crate::BUNDLED)?;
    Ok(packs.catalogue(game).map_err(anyhow::Error::msg)?.to_text())
}

/// The look of one game: its colours, its title picture, for Quagmire
/// the steel of its title's letters (`crate::style`), for Sammy the small
/// Sammys of its help's corners (`crate::sammy_style`).
pub(crate) struct Look {
    game: GameId,
    /// The scale its pictures are at (the game's: `crate::render::Assets::scale`)
    pub scale: usize,
    pub title: Option<Canvas>,
    steel: Option<Canvas>,
    corners: Option<sammy_style::Corners>,
    /// How much narrower Sammy's tabs are drawn on each side (the main
    /// menu's, beside its small Sammys)
    tab_inset: std::cell::Cell<i32>,
}

const BLACK: [u8; 3] = [0, 0, 0];

impl Look {
    /// The look with its pictures at `scale`, each enlarged from its own
    /// (`scale_of`, as `crate::render::Assets::load_scaled`).
    /// The look from the game's files, drawn at their scale.
    pub(crate) fn of(game: GameId, files: &GameFiles) -> Look {
        Look::scaled(game, files, files.draw_scale(), |name| files.scale_of(name))
    }

    pub(crate) fn scaled(game: GameId, files: &BTreeMap<String, Vec<u8>>, scale: usize, scale_of: impl Fn(&str) -> usize) -> Look {
        let picture = |name: &str| files.get(name).and_then(|data| Canvas::from_png(data, scale_of(name), scale));
        let (steel, corners) = match game {
            GameId::Quagmire => (picture("patterns/202.png"), None),
            GameId::Sammy => (None, picture("pictures/163.png").and_then(|frame| sammy_style::Corners::cut(&frame))),
        };
        Look { game, scale, title: picture("pictures/128.png"), steel, corners, tab_inset: std::cell::Cell::new(0) }
    }

    /// Draw with `draw` Sammy's main menu in box `r`: its tabs narrower,
    /// then the help's small Sammys left and right of the entries.
    pub(crate) fn beside<T>(&self, c: &mut Canvas, r: Rect, draw: impl FnOnce(&mut Canvas) -> T) -> T {
        self.tab_inset.set(sammy_style::TAB_INSET);
        let out = draw(c);
        self.tab_inset.set(0);
        if let Some(corners) = &self.corners {
            corners.draw(c, r);
        }
        out
    }

    /// Quagmire: light steel on the blue plate, the chosen row's text the
    /// plate's dark blue on steel, the rivets' copper; Sammy: its high
    /// score list's yellow on the navy of its title's box, the cyan of its
    /// heading "Super Cyclebots" and of its help's buttons (0099ff).
    fn colours(&self, ink: Ink) -> [u8; 3] {
        match (self.game, ink) {
            (GameId::Quagmire, Ink::Normal) => [236, 236, 244],
            (GameId::Quagmire, Ink::Chosen) => style::PLATE_DARK,
            (GameId::Quagmire, Ink::Dim) => [140, 150, 210],
            (GameId::Quagmire, Ink::Accent) => [255, 178, 122],
            (GameId::Sammy, Ink::Normal) => sammy_style::YELLOW,
            (GameId::Sammy, Ink::Chosen) => sammy_style::NAVY,
            (GameId::Sammy, Ink::Dim) => [170, 170, 120],
            (GameId::Sammy, Ink::Accent) => sammy_style::CYAN,
        }
    }

    /// The face of a text: Sammy's lists, headings and small print in its
    /// Star Trek (the high score list's font), the hints in Chicago.
    fn face(&self, role: Role) -> (Face, f32) {
        match (self.game, role) {
            (GameId::Sammy, Role::Heading) => (Face::StarTrek, 18.0),
            (GameId::Sammy, Role::Row) => (Face::StarTrek, 12.0),
            // a name too long for its row: Star Trek scaled down
            (GameId::Sammy, Role::Small) => (Face::StarTrek, 10.0),
            _ => (Face::Chicago, role_size(role)),
        }
    }
}

/// A look with the fonts: the theme the library (and Sammy's menus)
/// draw with.
pub(crate) struct Styled<'a> {
    pub look: &'a Look,
    pub fonts: &'a Fonts,
}

pub(crate) fn qd(r: Rect) -> QdRect {
    QdRect::set(r.left as i16, r.top as i16, r.right as i16, r.bottom as i16)
}

fn role_size(role: Role) -> f32 {
    match role {
        Role::Heading => 16.0,
        Role::Row => 12.0,
        Role::Small => 10.0,
        Role::Hint => 9.0,
    }
}

impl Theme for Styled<'_> {
    type Surface = Canvas;
    type Text = Line;

    fn width(&self, role: Role, text: &str) -> f32 {
        let (face, size) = self.look.face(role);
        self.fonts.width(face, size, text)
    }

    fn backdrop(&self, c: &mut Canvas, screen: Rect) {
        match (self.look.game, &self.look.title) {
            // the game's title picture behind, darkened (when it is the
            // screen's size: not in the library)
            (_, Some(t)) if t.width == c.width && t.height == c.height => {
                for (to, from) in c.rgb.iter_mut().zip(&t.rgb) {
                    *to = from.map(|v| (v as u16 * 2 / 5) as u8);
                }
            }
            _ => c.fill(qd(screen), BLACK),
        }
    }

    fn panel(&self, c: &mut Canvas, r: Rect) {
        match self.look.game {
            GameId::Quagmire => style::plate(c, r),
            GameId::Sammy => sammy_style::panel(c, r),
        }
    }

    fn highlight(&self, c: &mut Canvas, r: Rect) {
        match self.look.game {
            GameId::Quagmire => style::steel(c, r, self.look.steel.as_ref()),
            GameId::Sammy => {
                let inset = self.look.tab_inset.get();
                sammy_style::tab(c, Rect::new(r.left + inset, r.top, r.right - inset, r.bottom));
            }
        }
    }

    fn button(&self, c: &mut Canvas, r: Rect, _primary: bool, focused: bool) {
        match (self.look.game, focused) {
            (GameId::Quagmire, true) => style::steel(c, r, self.look.steel.as_ref()),
            (GameId::Quagmire, false) => style::small_plate(c, r),
            (GameId::Sammy, true) => sammy_style::tab(c, r),
            (GameId::Sammy, false) => sammy_style::button(c, r),
        }
    }

    /// Sammy's buttons not chosen in its help's cyan ("Goto Menu").
    fn button_ink(&self, _primary: bool, focused: bool) -> Ink {
        match (focused, self.look.game) {
            (true, _) => Ink::Chosen,
            (false, GameId::Quagmire) => Ink::Normal,
            (false, GameId::Sammy) => Ink::Accent,
        }
    }

    fn rule(&self, c: &mut Canvas, r: Rect) {
        match self.look.game {
            GameId::Quagmire => style::groove(c, r),
            GameId::Sammy => sammy_style::rule(c, r),
        }
    }

    fn fill(&self, c: &mut Canvas, r: Rect, ink: Ink) {
        c.fill(qd(r), self.look.colours(ink));
    }

    fn mark(&self, c: &mut Canvas, x: i32, y: i32, mark: Mark, ink: Ink) {
        // Sammy's scroll arrows in its help's cyan, as its arrows
        let colour = match (self.look.game, mark) {
            (GameId::Sammy, Mark::MoreUp | Mark::MoreDown) => sammy_style::CYAN,
            _ => self.look.colours(ink),
        };
        let (x, y) = (x as i16, y as i16);
        match mark {
            Mark::MoreUp | Mark::MoreDown => {
                for k in 0..5 {
                    let row = if mark == Mark::MoreDown { y + k } else { y + 4 - k };
                    c.fill(QdRect::set(x + k, row, x + 9 - k, row + 1), colour);
                }
            }
            Mark::Tick => {
                for k in 0..4 {
                    c.fill(QdRect::set(x + k, y + 4 + k, x + k + 2, y + 6 + k), colour);
                }
                for k in 0..5 {
                    c.fill(QdRect::set(x + 4 + k, y + 6 - k, x + 6 + k, y + 8 - k), colour);
                }
            }
            Mark::Play => {
                // a triangle pointing right, 7 x 9
                for k in 0..5 {
                    c.fill(QdRect::set(x, y + k, x + 2 + k * 3 / 2, y + 1 + k), colour);
                    c.fill(QdRect::set(x, y + 8 - k, x + 2 + k * 3 / 2, y + 9 - k), colour);
                }
            }
            Mark::Folder => {
                c.fill(QdRect::set(x, y + 2, x + 11, y + 10), colour);
                c.fill(QdRect::set(x, y, x + 5, y + 2), colour);
            }
        }
    }

    fn text(&self, x: f32, baseline: f32, role: Role, ink: Ink, text: &str) -> Line {
        let (face, size) = self.look.face(role);
        // Quagmire's headings in the steel of its title's letters
        let fill = if self.look.game == GameId::Quagmire && role == Role::Heading { Fill::Steel } else { Fill::Colour };
        Line { x, baseline, size, face, color: self.look.colours(ink), text: text.to_string(), fill }
    }
}

/// `src` into `r`, as large as fits without changing its shape, centred;
/// the rest black. In pixels at both pictures' own scales: a picture of a
/// higher scale keeps its detail.
pub(crate) fn scaled_into(c: &mut Canvas, r: Rect, src: &Canvas) {
    c.fill(qd(r), BLACK);
    if src.width == 0 || src.height == 0 {
        return;
    }
    let k = c.scale as i32;
    let (rw, rh) = (r.width() * k, r.height() * k);
    let scale = (rw as f32 / src.width as f32).min(rh as f32 / src.height as f32);
    let (w, h) = ((src.width as f32 * scale) as i32, (src.height as f32 * scale) as i32);
    let (left, top) = (r.left * k + (rw - w) / 2, r.top * k + (rh - h) / 2);
    for y in 0..h {
        let sy = (y as f32 / scale) as usize;
        for x in 0..w {
            let sx = (x as f32 / scale) as usize;
            let (dx, dy) = ((left + x) as usize, (top + y) as usize);
            if dx < c.width && dy < c.height {
                c.rgb[dy * c.width + dx] = src.rgb[sy.min(src.height - 1) * src.width + sx.min(src.width - 1)];
            }
        }
    }
}

/// The games' saved games for the library (in `GameId::ALL`'s order):
/// the window as left and a line about it.
type Saved = [Option<(Canvas, String)>; 2];

/// The window as left with its texts (the status bar's) drawn in.
fn saved_games(fonts: &Fonts) -> Saved {
    GameId::ALL.map(|g| {
        let (game, window, texts) = match g {
            GameId::Quagmire => {
                let (game, window) = crate::save::peek::<crate::render::Screen>(g.save_folder())?;
                let texts = crate::render::Screen::texts(&game, fonts);
                (game, window, texts)
            }
            GameId::Sammy => {
                let (game, window) = crate::save::peek::<crate::sammy_screen::Screen>(g.save_folder())?;
                let texts = crate::sammy_screen::Screen::texts(&game, fonts);
                (game, window, texts)
            }
        };
        let screen = crate::with_text(&window, fonts, &texts);
        let deaths = if game.deaths == 1 { "1 death".to_string() } else { format!("{} deaths", game.deaths) };
        Some((screen, format!("Saved: level {} {}, {deaths}", game.level.number, game.level.name)))
    })
}

/// The library's games as they are now.
fn games(packs: &Packs, kept: &Kept, saved: &Saved) -> Vec<ouro_ui::library::Game> {
    let sets = installed();
    GameId::ALL
        .into_iter()
        .enumerate()
        .map(|(k, g)| {
            let mut about = Vec::new();
            if let Some((_, line)) = &saved[k] {
                about.push(line.clone());
            }
            match g {
                GameId::Quagmire => {
                    let levels = quagmire_data::levels::read(&String::from_utf8_lossy(&packs.quagmire["levels.txt"])).map(|s| s.len()).unwrap_or(0);
                    let done = crate::records::Records::load().levels.len();
                    about.push(format!("{levels} levels, {done} done"));
                }
                GameId::Sammy => {
                    let done = crate::records::Records::load_file(crate::records::SAMMY).levels.keys().filter(|&&n| n <= 100).count();
                    about.push(format!("100 levels, {done} done"));
                }
            }
            ouro_ui::library::Game {
                id: g.id().into(),
                name: g.name().into(),
                about,
                saved: saved[k].is_some(),
                menu: true,
                datasets: sets
                    .iter()
                    .filter(|s| s.info.game == g)
                    .map(|s| ouro_ui::library::Dataset { id: s.file.clone(), name: s.info.name.clone(), on: kept.on.contains(&s.file) })
                    .collect(),
            }
        })
        .collect()
}

pub(crate) fn ui_key(sc: Scancode) -> Option<Key> {
    Some(match sc {
        Scancode::Up => Key::Up,
        Scancode::Down => Key::Down,
        Scancode::Left => Key::Left,
        Scancode::Right => Key::Right,
        Scancode::PageUp => Key::PageUp,
        Scancode::PageDown => Key::PageDown,
        Scancode::Home => Key::Home,
        Scancode::End => Key::End,
        Scancode::Return | Scancode::KpEnter => Key::Accept,
        Scancode::Escape => Key::Back,
        Scancode::Space => Key::Toggle,
        _ => return None,
    })
}

/// The packs installed for `game`, for the pack library's screen.
fn installed_here(game: GameId, kept: &Kept) -> Vec<crate::get_packs::Here> {
    let Some(dir) = packs_dir() else { return Vec::new() };
    installed_in(&dir)
        .into_iter()
        .filter(|s| s.info.game == game)
        .map(|s| {
            let path = dir.join(&s.file);
            let manifest = std::fs::File::open(&path).ok().and_then(|file| ouro_pack::read_manifest(file).ok());
            let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            let entry = ouro_ui::online::Entry {
                id: s.info.id.clone(),
                name: s.info.name.clone(),
                version: s.info.version.to_string(),
                kind: match manifest.as_ref().map(|m| m.kind) {
                    Some(ouro_pack::Kind::Levels) => "Level pack".to_string(),
                    _ => "Mod".to_string(),
                },
                authors: manifest.as_ref().map(|m| m.authors.join(", ")).unwrap_or_default(),
                licence: manifest.as_ref().map(|m| m.licence.clone()).unwrap_or_default(),
                size: crate::get_packs::size_text(size),
                description: manifest.map(|m| m.description).unwrap_or_default(),
                installed: ouro_ui::online::Installed::Yes,
            };
            let from_library = kept.online.contains(&s.info.id);
            let preview = from_library
                .then(|| std::fs::read(&path).ok())
                .flatten()
                .and_then(|zip| read_zip_some(&zip, |name| name == ouro_pack::check::PREVIEW).ok())
                .and_then(|mut files| files.remove(ouro_pack::check::PREVIEW));
            crate::get_packs::Here { from_library, id: s.info.id, version: s.info.version, entry, preview }
        })
        .collect()
}

/// Install a pack downloaded from the library: the line for its screen.
fn install_downloaded(bytes: &[u8], packs: &Packs, kept: &mut Kept) -> String {
    let Some(dir) = packs_dir() else { return "No folder for packs".to_string() };
    let switch_on = crate::settings::Settings::load().packs_on;
    match install_bytes(bytes, "download", &dir, packs, kept, switch_on) {
        Ok(info) => {
            if !kept.online.contains(&info.id) {
                kept.online.push(info.id.clone());
            }
            kept.save();
            format!("Installed: {} {}", info.name, info.version)
        }
        Err(e) => format!("Not installed: {e}"),
    }
}

/// Add the pack at `path`: the line for the library's message.
fn add(path: &Path, packs: &Packs, kept: &mut Kept) -> String {
    let Some(dir) = packs_dir() else { return "No folder for packs".to_string() };
    let switch_on = crate::settings::Settings::load().packs_on;
    match install(path, &dir, packs, kept, switch_on) {
        Ok(info) => {
            kept.save();
            format!("Added for {}: {} {}", info.game.name(), info.name, info.version)
        }
        Err(e) => {
            eprintln!("adding {}: {e}", path.display());
            format!("Not added: {e}")
        }
    }
}

/// The library until a game is chosen or the program left.
pub fn run(sys: &mut Sys, packs: &Packs, fonts: &Fonts) -> Result<Choice> {
    sys.display(WIDTH, HEIGHT, &crate::settings::Settings::load());
    sys.canvas.window_mut().set_title("Ouro Quagmire")?;
    let creator = sys.canvas.texture_creator();
    let mut texture = creator.create_texture_streaming(sdl3::pixels::PixelFormat::RGB24, WIDTH as u32, HEIGHT as u32)?;
    texture.set_scale_mode(sdl3::render::ScaleMode::Nearest);
    let mut text_texture = None;
    let mut text_shown = None;
    let mut pad = crate::pad::Pad::new(&sys.sdl);

    // with the datasets switched on (one may replace the title picture)
    // each drawn at the scale of its game's pictures
    let looks_now = || GameId::ALL.map(|game| Look::of(game, &packs.files(game)));
    let mut looks = looks_now();
    // the mouse chooses only once it has moved: entering a screen sends a
    // motion event where the pointer happens to be
    let mouse_at_start = {
        let m = sys.events.mouse_state();
        (m.x(), m.y())
    };
    let mut mouse_moved = false;
    let mut kept = Kept::load();
    let saved = saved_games(fonts);
    let mut library = ouro_ui::library::Library::new(games(packs, &kept, &saved), kept.last.as_deref());
    library.online = true;
    let mut browser: Option<ouro_ui::browser::Browser> = None;
    let mut get_packs: Option<crate::get_packs::GetPacks> = None;
    let what = |p: &Path| note(p);
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"));
    // back from a game: the mouse free again
    sys.grab_mouse(false);
    loop {
        if sys.step()? {
            return Ok(Choice::Quit);
        }
        let mut keys = Vec::new();
        let mut action = None;
        let mut picked = None;
        let mut shop_action = None;
        for e in sys.events.poll_iter() {
            pad.device(&e);
            if let Event::GamepadButtonDown { button: sdl3::gamepad::Button::West, .. } = e {
                keys.push(Key::Toggle);
            } else if let Some(k) = pad.menu_key(&e).and_then(ui_key) {
                keys.push(k);
            }
            match e {
                Event::Quit { .. } => return Ok(Choice::Quit),
                Event::KeyDown { scancode: Some(sc), .. } => keys.extend(ui_key(sc)),
                Event::DropFile { filename, .. } => {
                    library.message = Some(add(Path::new(&filename), packs, &mut kept));
                    browser = None;
                    if let Some(shop) = get_packs.take() {
                        shop.close();
                    }
                    library = rebuilt(library, packs, &kept, &saved);
                    looks = looks_now();
                }
                Event::MouseMotion { x, y, .. } if !mouse_moved && (x, y) == mouse_at_start => {}
                Event::MouseMotion { x, y, .. } | Event::MouseButtonDown { x, y, .. } => {
                    mouse_moved = true;
                    let click = matches!(e, Event::MouseButtonDown { .. });
                    let (h, v) = play_mouse(&sys.canvas, x, y);
                    match (&mut browser, &mut get_packs) {
                        (Some(b), _) => {
                            let width = |s: &str| fonts.width(Face::Chicago, role_size(Role::Small), s);
                            picked = picked.or(b.mouse(h as i32, v as i32, click, SCREEN, &width, &what));
                        }
                        (None, Some(shop)) => shop_action = shop_action.or(shop.screen.mouse(h as i32, v as i32, click, SCREEN)),
                        (None, None) => action = action.or(library.mouse(h as i32, v as i32, click, SCREEN)),
                    }
                }
                Event::MouseWheel { y, .. } => match (&mut browser, &mut get_packs) {
                    (Some(b), _) => b.wheel(y.round() as i32, SCREEN),
                    (None, Some(shop)) => shop.screen.wheel(y.round() as i32, SCREEN),
                    (None, None) => library.wheel(y.round() as i32, SCREEN),
                },
                Event::Window { win_event: WindowEvent::FocusLost, .. } => {}
                _ => {}
            }
        }
        for k in keys {
            match (&mut browser, &mut get_packs) {
                (Some(b), _) => picked = picked.or(b.key(k, SCREEN, &what)),
                (None, Some(shop)) => shop_action = shop_action.or(shop.screen.key(k, SCREEN)),
                (None, None) => action = action.or(library.key(k, SCREEN)),
            }
        }
        if let Some(shop) = &mut get_packs {
            let game = shop.game;
            if let Some(bytes) = shop.poll(|| installed_here(game, &kept)) {
                shop.screen.message = Some(install_downloaded(&bytes, packs, &mut kept));
                shop.refresh(&installed_here(game, &kept));
                library = rebuilt(library, packs, &kept, &saved);
                looks = looks_now();
            }
            match shop_action {
                Some(ouro_ui::online::Action::Install(id)) => shop.download(&id),
                Some(ouro_ui::online::Action::Close) => {
                    shop.close();
                    get_packs = None;
                }
                None => {}
            }
        }
        match picked {
            Some(ouro_ui::browser::Action::Pick(path)) => {
                browser = None;
                let message = add(&path, packs, &mut kept);
                library = rebuilt(library, packs, &kept, &saved);
                library.message = Some(message);
                looks = looks_now();
            }
            Some(ouro_ui::browser::Action::Close) => browser = None,
            None => {}
        }
        use ouro_ui::library::Action;
        match action {
            Some(Action::Quit) => return Ok(Choice::Quit),
            Some(Action::Play(ref id) | Action::Menu(ref id)) if GameId::from_id(id).is_some() => {
                let game = GameId::from_id(id).unwrap_or(GameId::Quagmire);
                kept.last = Some(id.clone());
                kept.save();
                let start = match (game, &action) {
                    (_, Some(Action::Menu(_))) => Start::Menu,
                    (g, _) if saved[g as usize].is_some() => Start::Continue,
                    _ => Start::New,
                };
                return Ok(Choice::Play(game, start));
            }
            Some(Action::Toggle(_, file, on)) => {
                kept.on.retain(|f| *f != file);
                if on {
                    kept.on.push(file);
                }
                kept.save();
                looks = looks_now();
            }
            Some(Action::Add) => browser = Some(ouro_ui::browser::Browser::new(ouro_ui::browser::places(&home), &what)),
            Some(Action::Online) => {
                let game = GameId::ALL[library.game().min(1)];
                get_packs = Some(crate::get_packs::open(game));
            }
            _ => {}
        }

        let shown_game = match &get_packs {
            Some(shop) => shop.game as usize,
            None => library.game().min(1),
        };
        let look = &looks[shown_game];
        let theme = Styled { look, fonts };
        let mut c = Canvas::scaled(WIDTH, HEIGHT, look.scale);
        let texts = match (&mut browser, &mut get_packs) {
            (Some(b), _) => b.draw(&theme, &mut c, SCREEN),
            (None, Some(shop)) => crate::get_packs::draw(shop, &theme, &mut c, SCREEN),
            (None, None) => library.draw(&theme, &mut c, SCREEN, true, |c, r, g| {
                let g = g.min(1);
                let picture = saved[g].as_ref().map(|s| &s.0).or(looks[g].title.as_ref());
                match picture {
                    Some(p) => scaled_into(c, r, p),
                    None => c.fill(qd(r), BLACK),
                }
            }),
        };
        present(&mut sys.canvas, &mut texture, &creator, &c, fonts, texts, &mut text_texture, &mut text_shown)?;
        sys.canvas.present();
        std::thread::sleep(Duration::from_millis(8));
    }
}

/// The library again with the packs as they are now, on the same game.
fn rebuilt(old: ouro_ui::library::Library, packs: &Packs, kept: &Kept, saved: &Saved) -> ouro_ui::library::Library {
    let id = old.games[old.game()].id.clone();
    let mut l = ouro_ui::library::Library::new(games(packs, kept, saved), Some(&id));
    l.message = old.message;
    l.online = old.online;
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pack for `game` made of `files` with a manifest of `id`,
    /// `version` and `kind`, and a preview of the game's screen size.
    fn pack(game: GameId, id: &str, version: &str, kind: &str, files: &[(&str, Vec<u8>)]) -> Vec<u8> {
        pack_scaled(game, id, version, kind, 1, files)
    }

    fn pack_scaled(game: GameId, id: &str, version: &str, kind: &str, scale: usize, files: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let manifest = format!(
            "format = 1\nid = \"{id}\"\nname = \"Pack {id}\"\nversion = \"{version}\"\nkind = \"{kind}\"\nauthors = [\"Test\"]\n\
             licence = \"CC0-1.0\"\ndescription = \"A test.\"\n[game]\nid = \"{}\"\nport = \"*\"\n[graphics]\nscale = {scale}\n",
            game.id()
        );
        let (width, height) = match game {
            GameId::Quagmire => (crate::render::WIDTH, crate::render::HEIGHT),
            GameId::Sammy => (crate::sammy::WIDTH, crate::sammy::HEIGHT),
        };
        let (width, height) = (width * scale, height * scale);
        let preview = quagmire_data::pack::Image { width, height, rgba: vec![255; width * height * 4] };
        let mut all = BTreeMap::new();
        all.insert("pack.toml".to_string(), manifest.into_bytes());
        all.insert("preview.png".to_string(), quagmire_data::pack::encode_png(&preview, false));
        for (path, bytes) in files {
            all.insert(path.to_string(), bytes.clone());
        }
        quagmire_data::pack::write_zip(&all)
    }

    /// Adding packs: checked, kept as id-version, a newer version replaces
    /// the older (on if it was), level packs and broken packs refused.
    #[test]
    fn adding_packs() {
        let packs = Packs::load(crate::BUNDLED).unwrap();
        let dir = std::env::temp_dir().join(format!("ouro-quagmire-packs-{}", std::process::id()));
        let packs_dir = dir.join("packs");
        std::fs::create_dir_all(&dir).unwrap();
        let picture = "pictures/128.png";
        let frame = packs.sammy[picture].clone();
        let write = |name: &str, bytes: Vec<u8>| {
            std::fs::write(dir.join(name), bytes).unwrap();
            dir.join(name)
        };
        let mut kept = Kept::default();

        let first = write("first.zip", pack(GameId::Sammy, "smooth", "1.0.0", "mod", &[(picture, frame.clone())]));
        assert_eq!(what_file(&first).map(|i| i.game), Some(GameId::Sammy));
        assert_eq!(note(&first).as_deref(), Some("Ouro pack for Sammy the Cyclebot"));
        let info = install(&first, &packs_dir, &packs, &mut kept, true).unwrap();
        assert_eq!(info.file(), "smooth-1.0.0.zip");
        assert_eq!(kept.on, ["smooth-1.0.0.zip"]);

        let second = write("second.zip", pack(GameId::Sammy, "smooth", "1.1.0", "mod", &[(picture, frame.clone())]));
        install(&second, &packs_dir, &packs, &mut kept, false).unwrap();
        let here: Vec<String> = installed_in(&packs_dir).into_iter().map(|s| s.file).collect();
        assert_eq!(here, ["smooth-1.1.0.zip"], "the older version goes");
        assert_eq!(kept.on, ["smooth-1.1.0.zip"], "on, as the older one was");
        // the pack's file is played, its manifest and preview are not game files
        let inverted = b"The end, as a fan wrote it.\n".to_vec();
        let third = write("third.zip", pack(GameId::Sammy, "smooth", "1.2.0", "mod", &[("texts/ending.txt", inverted.clone())]));
        install(&third, &packs_dir, &packs, &mut kept, true).unwrap();
        let files = packs.files_with(GameId::Sammy, &packs_dir, &kept);
        // the catalogue the library keeps is the one packs are checked against here
        let text = catalogue_text("sammy").unwrap();
        assert_eq!(ouro_pack::Catalogue::parse(&text).unwrap(), packs.catalogue(GameId::Sammy).unwrap());
        assert!(text.contains("screen 640x480") && text.contains("picture 640x480 pictures/128.png"));
        assert!(catalogue_text("harry").is_err());
        assert_eq!(files["texts/ending.txt"], inverted);
        assert!(!files.contains_key("pack.toml") && !files.contains_key("preview.png"));
        kept.on.clear();
        assert_eq!(packs.files_with(GameId::Sammy, &packs_dir, &kept)["texts/ending.txt"], packs.sammy["texts/ending.txt"], "off: the game's own");
        kept.on.push("smooth-1.2.0.zip".into());

        let off = write("off.zip", pack(GameId::Quagmire, "other", "1.0.0", "mod", &[]));
        install(&off, &packs_dir, &packs, &mut kept, false).unwrap();
        assert_eq!(kept.on.len(), 1, "a new pack stays off with the option off");

        let levels = write("levels.zip", pack(GameId::Sammy, "more", "1.0.0", "levels", &[]));
        assert!(install(&levels, &packs_dir, &packs, &mut kept, true).unwrap_err().contains("level packs"));
        // pictures at twice the size are let in (`high_res_packs`)
        let high = write("high.zip", pack_scaled(GameId::Quagmire, "high", "1.0.0", "mod", 2, &[]));
        install(&high, &packs_dir, &packs, &mut kept, true).unwrap();
        // a frame of the wrong size
        let small = quagmire_data::pack::encode_png(&quagmire_data::pack::Image { width: 1, height: 1, rgba: vec![0; 4] }, true);
        let broken = write("broken.zip", pack(GameId::Sammy, "broken", "1.0.0", "mod", &[(picture, small)]));
        assert!(install(&broken, &packs_dir, &packs, &mut kept, true).unwrap_err().contains("pictures/128.png"));
        // an old dataset with only a pack.txt is not a pack any more
        let mut old = BTreeMap::new();
        old.insert("pack.txt".to_string(), format!("{}\n{}\n", quagmire_data::pack::FORMAT, crate::sammy::MARK).into_bytes());
        let old = write("old.zip", quagmire_data::pack::write_zip(&old));
        assert_eq!(what_file(&old), None);
        assert!(install(&old, &packs_dir, &packs, &mut kept, true).is_err());
        std::fs::write(dir.join("notes.txt"), b"text").unwrap();
        assert_eq!(what_file(&dir.join("notes.txt")), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The robot's standing frame at `scale`, each of its pixels a block
    /// whose top left pixel is `corner` (detail an enlarged picture lacks).
    fn detailed_frame(packs: &Packs, scale: usize, corner: [u8; 3]) -> Vec<u8> {
        let original = quagmire_data::pack::decode_png(&packs.quagmire[ROBOT_FRAME]).unwrap();
        let mut big = crate::render::enlarged(&original, scale);
        for y in (0..big.height).step_by(scale) {
            for x in (0..big.width).step_by(scale) {
                let at = (y * big.width + x) * 4;
                if big.rgba[at + 3] != 0 {
                    big.rgba[at..at + 3].copy_from_slice(&corner);
                }
            }
        }
        quagmire_data::pack::encode_png(&big, true)
    }

    const ROBOT_FRAME: &str = "frames/robot/stand.png";

    /// High-res packs: a pack's pictures are at its scale, the game draws
    /// at the largest scale of the pictures in use, a picture another pack
    /// replaces takes that pack's scale, and the pack's detail reaches the
    /// screen (the pack checked and added as a player adds it).
    #[test]
    fn high_res_packs() {
        let packs = Packs::load(crate::BUNDLED).unwrap();
        let dir = std::env::temp_dir().join(format!("ouro-quagmire-high-res-{}", std::process::id()));
        let packs_dir = dir.join("packs");
        std::fs::create_dir_all(&dir).unwrap();
        let mut kept = Kept::default();
        let add = |kept: &mut Kept, id: &str, scale: usize, files: &[(&str, Vec<u8>)]| {
            let path = dir.join(format!("{id}.zip"));
            std::fs::write(&path, pack_scaled(GameId::Quagmire, id, "1.0.0", "mod", scale, files)).unwrap();
            install(&path, &packs_dir, &packs, kept, true).map(|info| info.file())
        };
        let corner = [1, 2, 3];
        // installed packs are laid over each other by name: a, then b
        let levels = ("levels.txt", packs.quagmire["levels.txt"].clone());
        let twice = add(&mut kept, "a-twice", 2, &[(ROBOT_FRAME, detailed_frame(&packs, 2, corner)), levels]).unwrap();
        let files = packs.files_with(GameId::Quagmire, &packs_dir, &kept);
        assert_eq!((files.scale_of(ROBOT_FRAME), files.scale_of("pictures/128.png"), files.scale_of("levels.txt")), (2, 1, 1));
        assert_eq!(files.draw_scale(), 2);
        // the detail on the screen: the robot drawn in level 1
        let assets = crate::render::Assets::of(&files).unwrap();
        assert_eq!(assets.scale, 2);
        let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"])).unwrap();
        let mut game = quagmire_core::game::Game::new(scripts, 1);
        game.start_level(1, &quagmire_core::game::Input::default());
        let mut screen = crate::render::Screen::at(assets.scale);
        screen.started(&game, &assets).unwrap();
        game.frame(&quagmire_core::game::Input { ticks: 1000, ..Default::default() });
        screen.update(&game, &assets).unwrap();
        assert!(screen.window.rgb.contains(&corner), "the pack's detail in the window");
        assert_eq!(Look::of(GameId::Quagmire, &files).scale, 2);
        // a pack at 4 for the title picture: the game draws at 4, the frame
        // is enlarged from its 2
        let title = quagmire_data::pack::decode_png(&packs.quagmire["pictures/128.png"]).unwrap();
        let four = add(&mut kept, "b-four", 4, &[("pictures/128.png", quagmire_data::pack::encode_png(&crate::render::enlarged(&title, 4), true))]).unwrap();
        let files = packs.files_with(GameId::Quagmire, &packs_dir, &kept);
        assert_eq!((files.draw_scale(), files.scale_of("pictures/128.png"), files.scale_of(ROBOT_FRAME)), (4, 4, 2));
        assert_eq!(crate::render::Assets::of(&files).unwrap().scale, 4);
        // switched off: back to 2
        kept.on.retain(|f| *f != four);
        assert_eq!(packs.files_with(GameId::Quagmire, &packs_dir, &kept).draw_scale(), 2);
        // the frame replaced by a pack of the original's size: at 1 again
        add(&mut kept, "c-plain", 1, &[(ROBOT_FRAME, packs.quagmire[ROBOT_FRAME].clone())]).unwrap();
        let files = packs.files_with(GameId::Quagmire, &packs_dir, &kept);
        assert_eq!((files.scale_of(ROBOT_FRAME), files.draw_scale()), (1, 1), "{twice} under c-plain");
        // a pack whose pictures are not at its scale is refused
        assert!(add(&mut kept, "d-wrong", 2, &[(ROBOT_FRAME, packs.quagmire[ROBOT_FRAME].clone())]).unwrap_err().contains(ROBOT_FRAME));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A synthetic high-res pack for live tests: every picture of the
    /// game's pack at `OURO_TEST_PACK_SCALE` (2 or 4, default 2), enlarged
    /// with detail an enlarged original lacks (each block's diagonal a
    /// quarter darker; the fonts enlarged plainly). Run with
    /// `OURO_TEST_PACK=<zip> OURO_TEST_PACK_GAME=quagmire|sammy
    /// cargo test -- --ignored write_high_res_pack`; the pack is checked
    /// as when added.
    #[test]
    #[ignore]
    fn write_high_res_pack() {
        let Ok(out) = std::env::var("OURO_TEST_PACK") else { panic!("OURO_TEST_PACK=<zip> names the pack to write") };
        let game = match std::env::var("OURO_TEST_PACK_GAME").as_deref() {
            Ok("sammy") => GameId::Sammy,
            _ => GameId::Quagmire,
        };
        let scale: usize = std::env::var("OURO_TEST_PACK_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(2);
        let packs = Packs::load(crate::BUNDLED).unwrap();
        let mut files = Vec::new();
        for (name, data) in packs.base(game).iter().filter(|(name, _)| name.ends_with(".png")) {
            let mut big = crate::render::enlarged(&quagmire_data::pack::decode_png(data).unwrap(), scale);
            if !name.starts_with("fonts/") {
                for y in 0..big.height {
                    for x in 0..big.width {
                        if x % scale == y % scale {
                            let at = (y * big.width + x) * 4;
                            big.rgba[at..at + 3].iter_mut().for_each(|v| *v = (*v as u32 * 3 / 4) as u8);
                        }
                    }
                }
            }
            files.push((name.as_str(), quagmire_data::pack::encode_png(&big, true)));
        }
        let id = format!("fine-{}-{scale}x", game.id());
        let mut bytes = pack_scaled(game, &id, "1.0.0", "mod", scale, &files);
        // pictures that pack too well for the check's guard against zip
        // bombs (nearly one colour) are left out, one after the other (the
        // check stops at the first)
        loop {
            let report = ouro_pack::check(&bytes, &packs.catalogue(game).unwrap());
            let too_small: Vec<String> = report.problems.iter().filter(|p| p.contains("packed more than")).cloned().collect();
            if too_small.is_empty() {
                break;
            }
            files.retain(|(name, _)| !too_small.iter().any(|p| p.starts_with(&format!("{name}:"))));
            bytes = pack_scaled(game, &id, "1.0.0", "mod", scale, &files);
        }
        let report = ouro_pack::check(&bytes, &packs.catalogue(game).unwrap());
        assert!(report.ok(), "{:?}", report.problems);
        std::fs::write(&out, bytes).unwrap();
        eprintln!("{out}: {} pictures at scale {scale}", files.len());
    }

    #[test]
    fn kept_round_trip() {
        let k = Kept { last: Some("sammy".into()), on: vec!["a.zip".into(), "b c.zip".into()], online: vec!["smooth-sammy".into()] };
        assert_eq!(Kept::parse(&k.text()), k);
    }

    /// Both packs are built in and each is its game's.
    #[test]
    fn both_packs_built_in() {
        let packs = Packs::load(crate::BUNDLED).unwrap();
        assert!(!crate::sammy::is_sammy(&packs.quagmire));
        assert!(crate::sammy::is_sammy(&packs.sammy));
        assert!(packs.sammy.contains_key("pictures/128.png"));
    }

    /// Scaled into a box: Quagmire's 512 x 364 into 360 x 270 keeps its
    /// shape, black above and below.
    #[test]
    fn scaled_keeps_the_shape() {
        let mut src = Canvas::new(512, 364);
        src.rgb.iter_mut().for_each(|p| *p = [255, 0, 0]);
        let mut c = Canvas::new(640, 480);
        scaled_into(&mut c, Rect::new(0, 0, 360, 270), &src);
        assert_eq!(c.rgb[0], BLACK, "a bar above");
        assert_eq!(c.rgb[135 * 640 + 180], [255, 0, 0]);
        assert_eq!(c.rgb[135 * 640 + 361], BLACK, "outside the box untouched");
    }

    /// High-res: a preview fitted into a box of a screen at scale 2 fills
    /// the box's pixels at that scale, its detail kept (a picture at 2 into
    /// a box of its size: pixel for pixel).
    #[test]
    fn scaled_into_a_screen_at_scale_2() {
        // 40 x 30 of the original's at scale 2, a checkerboard of pixels
        let mut src = Canvas::scaled(40, 30, 2);
        for y in 0..src.height {
            for x in 0..src.width {
                src.rgb[y * src.width + x] = if (x + y) % 2 == 0 { [255, 0, 0] } else { [0, 0, 255] };
            }
        }
        let mut c = Canvas::scaled(640, 480, 2);
        c.rgb.fill([9; 3]);
        scaled_into(&mut c, Rect::new(100, 50, 140, 80), &src);
        for y in 0..60 {
            for x in 0..80 {
                assert_eq!(c.rgb[(100 + y) * c.width + 200 + x], src.rgb[y * src.width + x], "({x}, {y})");
            }
        }
        assert_eq!(c.rgb[100 * c.width + 280], [9; 3], "outside the box untouched");
        assert_eq!(c.rgb[99 * c.width + 200], [9; 3], "outside the box untouched");
    }
}
