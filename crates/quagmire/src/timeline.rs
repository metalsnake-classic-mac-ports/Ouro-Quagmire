//! Rewind (the Ouro ports' rule 5): every 5 seconds of play (150 frames of
//! the game, whatever its speed) a snapshot of the exact state - the core's
//! `Game` and the screen's pictures and the rest of its state ([`Kept`]).
//! Each snapshot knows the one before it; playing on from an earlier one
//! makes a fork, so the snapshots form a tree. ouro-ui's timeline screen
//! shows it; this module keeps the snapshots, for Quagmire and Sammy alike.
//!
//! Memory: the pictures are kept as PNG; a picture that did not change
//! since the last snapshot is shared, and the window is kept as its
//! difference to the offscreen (mostly zeros).
//!
//! On disk (with Continue's state, in `continue/timeline/`): a snapshot
//! never changes once taken, so saving writes only what is new since the
//! last save - `n<k>.json` (its parent, time, game, the screen's rest and
//! its pictures' numbers), `p<id>.png` per picture - and then `index.json`
//! (how many, the current one, the next snapshot's frame, the ones
//! dropped, the next picture number).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, SystemTime};

use anyhow::{Result, anyhow};
use quagmire_core::game::Game;
use quagmire_core::level::Script;
use quagmire_data::pack::{Image, decode_png, encode_png};

use crate::render::Canvas;

/// Frames between snapshots: 5 seconds at the original's 30 a second.
pub const EVERY: u64 = 150;
/// At most this many snapshots (an hour of play); the oldest go first.
const MAX: usize = 720;

/// The picture kept as its difference to [`BASE`].
const WINDOW: &str = "window";
const BASE: &str = "offscreen";

/// A game screen's state for Continue and rewind: its pictures by name
/// (`offscreen` and `window` at least; the window is what the timeline
/// shows) and the rest as JSON.
pub trait Kept: Sized {
    fn pictures(&self) -> Vec<(String, &Canvas)>;
    fn rest(&self) -> serde_json::Value {
        serde_json::Value::Null
    }
    /// The texts drawn over the window for `game` (the status bar's),
    /// for the previews of a saved or kept window.
    fn texts(game: &Game, fonts: &crate::text::Fonts) -> Vec<crate::text::Line>;
    /// The screen from its pictures and rest, for `game` (its level's
    /// pictures).
    fn restored(pictures: BTreeMap<String, Canvas>, rest: serde_json::Value, game: &Game) -> Result<Self>;
}

/// A picture of a snapshot: its name, PNG and number on disk.
#[derive(Clone)]
struct Picture {
    name: String,
    png: Rc<Vec<u8>>,
    id: usize,
}

struct Node {
    parent: Option<usize>,
    /// The game, without its level scripts
    game: Game,
    pictures: Vec<Picture>,
    rest: serde_json::Value,
    taken: SystemTime,
    /// Gone (dropped for memory): kept as a link of the tree only
    gone: bool,
}

/// A picture kept last: its pixels, PNG and number.
type LastPicture = (Vec<[u8; 3]>, Rc<Vec<u8>>, usize);

#[derive(Default)]
pub struct Timeline {
    nodes: Vec<Node>,
    /// The snapshot the game now goes on from
    current: Option<usize>,
    /// The last picture kept by name (its pixels, PNG, number), to share
    /// it while it does not change
    last: HashMap<String, LastPicture>,
    next_at: u64,
    next_id: usize,
    /// Snapshots already on disk (0: the folder holds an older timeline)
    written: usize,
    /// The window of a snapshot, made when asked for
    preview: Option<(usize, Canvas)>,
}

pub fn png(c: &Canvas) -> Vec<u8> {
    let rgba = c.rgb.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect();
    encode_png(&Image { width: c.width, height: c.height, rgba }, false)
}

pub fn unpng(data: &[u8]) -> Result<Canvas> {
    let img = decode_png(data)?;
    let mut c = Canvas::new(img.width, img.height);
    for (k, p) in img.rgba.as_chunks::<4>().0.iter().enumerate() {
        c.rgb[k] = [p[0], p[1], p[2]];
    }
    Ok(c)
}

fn xor(a: &Canvas, b: &Canvas) -> Canvas {
    let mut c = a.clone();
    for (p, q) in c.rgb.iter_mut().zip(&b.rgb) {
        *p = [p[0] ^ q[0], p[1] ^ q[1], p[2] ^ q[2]];
    }
    c
}

/// The window kept as its difference to the offscreen when both are
/// there and of one size.
fn diffed<'a>(pictures: &'a [(String, &'a Canvas)]) -> Vec<(String, std::borrow::Cow<'a, Canvas>)> {
    let base = pictures.iter().find(|p| p.0 == BASE).map(|p| p.1);
    pictures
        .iter()
        .map(|(name, c)| match base {
            Some(b) if name == WINDOW && b.width == c.width && b.height == c.height => (name.clone(), std::borrow::Cow::Owned(xor(c, b))),
            _ => (name.clone(), std::borrow::Cow::Borrowed(*c)),
        })
        .collect()
}

/// A snapshot's pictures by name, the window as it was.
fn pictures(n: &Node) -> Result<BTreeMap<String, Canvas>> {
    let mut out = BTreeMap::new();
    for p in &n.pictures {
        out.insert(p.name.clone(), unpng(&p.png)?);
    }
    if let (Some(b), Some(w)) = (out.get(BASE), out.get(WINDOW))
        && b.width == w.width
        && b.height == w.height
    {
        let w = xor(w, b);
        out.insert(WINDOW.into(), w);
    }
    Ok(out)
}

impl Timeline {
    /// Forget everything (a new game).
    pub fn clear(&mut self) {
        *self = Timeline::default();
    }

    /// After a game frame: a snapshot when it is time.
    pub fn tick<S: Kept>(&mut self, game: &Game, screen: &S) {
        if !game.playing || game.frames < self.next_at {
            return;
        }
        self.next_at = game.frames + EVERY;
        self.snapshot(game, screen);
    }

    /// Keep the state now, after the current snapshot.
    pub fn snapshot<S: Kept>(&mut self, game: &Game, screen: &S) {
        let all = screen.pictures();
        let mut kept = Vec::new();
        for (name, c) in diffed(&all) {
            let (png, id) = match self.last.get(&name) {
                Some((raw, data, id)) if *raw == c.rgb => (data.clone(), *id),
                _ => {
                    let data = Rc::new(png(&c));
                    let id = self.next_id;
                    self.next_id += 1;
                    self.last.insert(name.clone(), (c.rgb.clone(), data.clone(), id));
                    (data, id)
                }
            };
            kept.push(Picture { name, png, id });
        }
        let mut g = game.clone();
        g.scripts = Vec::new();
        self.nodes.push(Node { parent: self.current, game: g, pictures: kept, rest: screen.rest(), taken: SystemTime::now(), gone: false });
        self.current = Some(self.nodes.len() - 1);
        self.trim();
    }

    /// Drop the oldest snapshots' data beyond `MAX` (the tree's links stay).
    fn trim(&mut self) {
        let alive = self.nodes.iter().filter(|n| !n.gone).count();
        if alive <= MAX {
            return;
        }
        if let Some(n) = self.nodes.iter_mut().find(|n| !n.gone) {
            n.gone = true;
            n.pictures = Vec::new();
        }
    }

    /// The game and screen of snapshot `k`; the game goes on from it.
    pub fn restore<S: Kept>(&mut self, k: usize, scripts: &[Script]) -> Result<(Game, S)> {
        let n = self.nodes.get(k).filter(|n| !n.gone).ok_or_else(|| anyhow!("no snapshot {k}"))?;
        let mut game = n.game.clone();
        game.scripts = scripts.to_vec();
        let screen = S::restored(pictures(n)?, n.rest.clone(), &game)?;
        self.current = Some(k);
        self.next_at = game.frames + EVERY;
        self.last.clear();
        Ok((game, screen))
    }

    /// The tree for ouro-ui's timeline screen.
    pub fn tree(&self) -> Vec<ouro_ui::timeline::Node> {
        self.nodes.iter().map(|n| ouro_ui::timeline::Node { parent: n.parent, gone: n.gone, manual: false }).collect()
    }

    pub fn current(&self) -> Option<usize> {
        self.current
    }

    /// The line about snapshot `k`: level, time played, clock time, deaths.
    pub fn info(&self, k: usize) -> String {
        let Some(n) = self.nodes.get(k) else { return String::new() };
        let s = n.game.frames / 30;
        let clock = n.taken.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let deaths = if n.game.deaths == 1 { "1 death".to_string() } else { format!("{} deaths", n.game.deaths) };
        format!("Level {} {}  ·  played {}:{:02}:{:02}  ·  {}  ·  {deaths}", n.game.level.number, n.game.level.name, s / 3600, s / 60 % 60, s % 60, local_hms(clock))
    }

    /// The window of snapshot `k` with its texts drawn in (kept until
    /// another is asked for; at twice the size, as `with_text` draws).
    pub fn window<S: Kept>(&mut self, k: usize, fonts: &crate::text::Fonts) -> Option<&Canvas> {
        if self.preview.as_ref().is_none_or(|p| p.0 != k) {
            let n = self.nodes.get(k).filter(|n| !n.gone)?;
            let w = pictures(n).ok()?.remove(WINDOW)?;
            self.preview = Some((k, crate::with_text(&w, fonts, &S::texts(&n.game, fonts))));
        }
        self.preview.as_ref().map(|p| &p.1)
    }
}

/// A snapshot on disk, without its pictures.
#[derive(serde::Serialize, serde::Deserialize)]
struct SavedNode {
    parent: Option<usize>,
    /// Milliseconds since 1970
    taken: u64,
    /// The pictures: name and number (`p<id>.png`)
    pictures: Vec<(String, usize)>,
    rest: serde_json::Value,
    /// As in `game.json`: the format and the state (save.rs)
    game: serde_json::Value,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Index {
    count: usize,
    current: Option<usize>,
    next_at: u64,
    gone: Vec<usize>,
    /// The next picture's number (0 in a save without it: after the
    /// highest one used)
    #[serde(default)]
    next_id: usize,
}

impl Timeline {
    /// Write the snapshots new since the last save into `dir`.
    pub fn save(&mut self, dir: &Path) -> Result<()> {
        if self.written == 0 && dir.exists() {
            std::fs::remove_dir_all(dir)?;
        }
        std::fs::create_dir_all(dir)?;
        for k in self.written..self.nodes.len() {
            let n = &self.nodes[k];
            for p in &n.pictures {
                let file = dir.join(format!("p{}.png", p.id));
                if !file.exists() {
                    std::fs::write(file, &*p.png)?;
                }
            }
            let taken = n.taken.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
            let pictures = n.pictures.iter().map(|p| (p.name.clone(), p.id)).collect();
            let saved = SavedNode { parent: n.parent, taken, pictures, rest: n.rest.clone(), game: crate::save::game_to_json(&n.game)? };
            std::fs::write(dir.join(format!("n{k}.json")), serde_json::to_vec(&saved)?)?;
        }
        // the pictures of snapshots dropped since, unless a snapshot still
        // there shares them
        let gone: Vec<usize> = (0..self.nodes.len()).filter(|&k| self.nodes[k].gone).collect();
        if !gone.is_empty() {
            let used: HashSet<usize> = self.nodes.iter().flat_map(|n| n.pictures.iter().map(|p| p.id)).collect();
            for entry in std::fs::read_dir(dir)?.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if let Some(id) = name.strip_prefix('p').and_then(|s| s.strip_suffix(".png")).and_then(|s| s.parse::<usize>().ok())
                    && !used.contains(&id)
                {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }
        let index = Index { count: self.nodes.len(), current: self.current, next_at: self.next_at, gone, next_id: self.next_id };
        let tmp = dir.join("index.json.new");
        std::fs::write(&tmp, serde_json::to_vec(&index)?)?;
        std::fs::rename(&tmp, dir.join("index.json"))?;
        self.written = self.nodes.len();
        Ok(())
    }

    /// The timeline saved in `dir`.
    pub fn load(dir: &Path) -> Result<Timeline> {
        let index: Index = serde_json::from_slice(&std::fs::read(dir.join("index.json"))?)?;
        let mut files: HashMap<usize, Rc<Vec<u8>>> = HashMap::new();
        let mut nodes = Vec::with_capacity(index.count);
        for k in 0..index.count {
            let n: SavedNode = serde_json::from_slice(&std::fs::read(dir.join(format!("n{k}.json")))?)?;
            let gone = index.gone.contains(&k);
            let mut pictures = Vec::new();
            if !gone {
                for (name, id) in n.pictures {
                    let png = match files.get(&id) {
                        Some(p) => p.clone(),
                        None => {
                            let p = Rc::new(std::fs::read(dir.join(format!("p{id}.png")))?);
                            files.insert(id, p.clone());
                            p
                        }
                    };
                    pictures.push(Picture { name, png, id });
                }
            }
            let taken = SystemTime::UNIX_EPOCH + Duration::from_millis(n.taken);
            nodes.push(Node { parent: n.parent, game: crate::save::game_from_json(n.game)?, pictures, rest: n.rest, taken, gone });
        }
        let next_id = index.next_id.max(nodes.iter().flat_map(|n| n.pictures.iter().map(|p| p.id + 1)).max().unwrap_or(0));
        Ok(Timeline { nodes, current: index.current, last: HashMap::new(), next_at: index.next_at, next_id, written: index.count, preview: None })
    }
}

/// The local time of day of a Unix time, hh:mm:ss (SDL's time functions).
fn local_hms(unix: u64) -> String {
    let mut dt: sdl3::sys::time::SDL_DateTime = unsafe { std::mem::zeroed() };
    // SAFETY: dt is a valid out pointer; SDL_Time counts nanoseconds
    let ok = unsafe { sdl3::sys::time::SDL_TimeToDateTime(unix as i64 * 1_000_000_000, &mut dt, true) };
    if ok { format!("{:02}:{:02}:{:02}", dt.hour, dt.minute, dt.second) } else { String::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Screen;
    use quagmire_core::game::Input;

    /// Four snapshots, back to the second, two more: a fork in a second
    /// lane; restoring gives back the exact state and pictures; saved and
    /// loaded the same.
    #[test]
    fn forks_and_restores() {
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"])).unwrap();
        let assets = crate::render::Assets::load(&files).unwrap();
        let mut g = Game::new(scripts.clone(), 3);
        g.start_level(34, &Input::default());
        let mut s = Screen::new();
        let mut t = Timeline::default();
        let mut input = Input { ticks: 1000, ..Input::default() };
        let mut kept = Vec::new();
        for _ in 0..4 * EVERY as usize {
            g.frame(&input);
            input.ticks += 2;
            s.update(&g, &assets).unwrap();
            let before = t.nodes.len();
            t.tick(&g, &s);
            if t.nodes.len() > before {
                kept.push((format!("{:?}{:?}{:?}", g.robot, g.level, g.rng), s.window.rgb.clone()));
            }
        }
        assert_eq!(t.nodes.len(), 4);
        let (g2, s2): (Game, Screen) = t.restore(1, &scripts).unwrap();
        assert_eq!(format!("{:?}{:?}{:?}", g2.robot, g2.level, g2.rng), kept[1].0);
        assert!(s2.window.rgb == kept[1].1);
        g = g2;
        s = s2;
        for _ in 0..2 * EVERY as usize {
            g.frame(&input);
            input.ticks += 2;
            s.update(&g, &assets).unwrap();
            t.tick(&g, &s);
        }
        assert_eq!(t.nodes.len(), 6);
        assert_eq!(t.nodes[4].parent, Some(1));
        assert_eq!(ouro_ui::timeline::lanes(&t.tree()), vec![0, 0, 0, 0, 1, 1]);
        assert!(t.window::<Screen>(3, &crate::text::Fonts::load()).is_some());

        // saved and loaded: the same tree, states and pictures; a later
        // save writes only what is new
        let dir = std::env::temp_dir().join(format!("ouro-quagmire-timeline-{}", std::process::id()));
        t.save(&dir).unwrap();
        let mut u = Timeline::load(&dir).unwrap();
        assert_eq!(u.nodes.len(), 6);
        assert_eq!(u.current, t.current);
        assert_eq!(u.tree(), t.tree());
        for k in 0..6 {
            assert_eq!(serde_json::to_string(&u.nodes[k].game).unwrap(), serde_json::to_string(&t.nodes[k].game).unwrap());
            assert!(pictures(&u.nodes[k]).unwrap()[WINDOW].rgb == pictures(&t.nodes[k]).unwrap()[WINDOW].rgb);
        }
        let (g3, s3): (Game, Screen) = u.restore(1, &scripts).unwrap();
        assert_eq!(format!("{:?}{:?}{:?}", g3.robot, g3.level, g3.rng), kept[1].0);
        assert!(s3.window.rgb == kept[1].1);
        u.snapshot(&g3, &s3);
        u.save(&dir).unwrap();
        let v = Timeline::load(&dir).unwrap();
        assert_eq!(v.nodes.len(), 7);
        assert_eq!(v.nodes[6].parent, Some(1));
        // a new game's timeline replaces the old one
        let mut w = Timeline::default();
        w.snapshot(&g3, &s3);
        w.save(&dir).unwrap();
        assert_eq!(Timeline::load(&dir).unwrap().nodes.len(), 1);
        assert!(!dir.join("n6.json").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The oldest snapshots' pictures go beyond `MAX`; on disk only the
    /// pictures no snapshot shares any more are removed.
    #[test]
    fn dropped_pictures_leave_the_disk() {
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let scripts = quagmire_data::levels::read(&String::from_utf8_lossy(&files["levels.txt"])).unwrap();
        let assets = crate::render::Assets::load(&files).unwrap();
        let mut g = Game::new(scripts, 3);
        g.start_level(1, &Input::default());
        let mut s = Screen::new();
        s.update(&g, &assets).unwrap();
        let mut t = Timeline::default();
        for _ in 0..MAX + 2 {
            t.snapshot(&g, &s);
        }
        assert_eq!(t.nodes.iter().filter(|n| n.gone).count(), 2);
        let dir = std::env::temp_dir().join(format!("ouro-quagmire-timeline-drop-{}", std::process::id()));
        t.save(&dir).unwrap();
        // the same pictures every time: shared, so they stay
        assert!(dir.join("p0.png").exists());
        let u = Timeline::load(&dir).unwrap();
        assert_eq!(u.nodes.len(), MAX + 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// ouro-ui's timeline screen over a game's [`Timeline`]: keys, mouse and
/// drawing in the game's look.
pub mod screen {
    use ouro_ui::timeline::Choice;
    use ouro_ui::{Key, Rect};
    use sdl3::keyboard::Scancode;

    use super::{Kept, Timeline};
    use crate::games::{Styled, scaled_into};
    use crate::render::Canvas;
    use crate::text::Line;

    /// A key: the menus' keys, Backspace (which opens it) closes it.
    pub fn key(view: &mut ouro_ui::timeline::Timeline, timeline: &Timeline, sc: Scancode) -> Option<Choice> {
        let key = if sc == Scancode::Backspace { Key::Back } else { crate::games::ui_key(sc)? };
        view.key(key, &timeline.tree())
    }

    pub fn mouse(view: &mut ouro_ui::timeline::Timeline, timeline: &Timeline, (h, v): (i16, i16), click: bool, screen: Rect) -> Option<Choice> {
        view.mouse(i32::from(h), i32::from(v), click, &timeline.tree(), screen)
    }

    /// The screen; `S` is the game's screen (its texts in the preview).
    pub fn draw<S: Kept>(view: &ouro_ui::timeline::Timeline, timeline: &mut Timeline, theme: &Styled, c: &mut Canvas, screen: Rect) -> Vec<Line> {
        let tree = timeline.tree();
        let info = view.chosen.map(|k| timeline.info(k)).unwrap_or_default();
        let current = timeline.current();
        let window = view.chosen.and_then(|k| timeline.window::<S>(k, theme.fonts).cloned());
        view.draw(theme, c, screen, &tree, current, &info, |c, r| {
            if let Some(w) = &window {
                scaled_into(c, r, w);
            }
        })
    }
}
