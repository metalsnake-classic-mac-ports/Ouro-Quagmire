//! Rewind (the Ouro ports' rules): every 5 seconds of play (150 frames of
//! the game, whatever its speed) a snapshot of the exact state - the core's
//! `Game` and the two pictures. Each snapshot knows the one before it;
//! playing on from an earlier one makes a fork, so the snapshots form a
//! tree. The timeline shows it: the chosen snapshot's picture with its
//! level, play time and clock time, and the branches as lines.
//!
//! Memory: the pictures are kept as PNG; the window as its difference to
//! the offscreen (mostly zeros), and an offscreen that did not change since
//! the last snapshot is shared.
//!
//! On disk (with Continue's state, in `continue/timeline/`): a snapshot
//! never changes once taken, so saving writes only the snapshots new since
//! the last save - `n<k>.json` (its parent, time, offscreen and game),
//! `w<k>.png`, `o<id>.png` for each offscreen (`id` = the first snapshot
//! that had it) - and then `index.json` (how many, the current one, the
//! next snapshot's frame, the ones dropped).

use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, SystemTime};

use anyhow::Result;
use quagmire_core::game::Game;
use quagmire_core::level::Script;
use quagmire_core::rect::Rect;
use quagmire_data::pack::{Image, decode_png, encode_png};
use sdl3::keyboard::Scancode;

use crate::render::{Canvas, HEIGHT, Screen, WIDTH};
use crate::text::{Face, Fonts, Line};

/// Frames between snapshots: 5 seconds at the original's 30 a second.
pub const EVERY: u64 = 150;
/// At most this many snapshots (an hour of play); the oldest go first.
const MAX: usize = 720;

const YELLOW: [u8; 3] = [255, 255, 0];
const BLACK: [u8; 3] = [0, 0, 0];
const DIM: [u8; 3] = [136, 136, 0];

struct Node {
    parent: Option<usize>,
    /// The game, without its level scripts
    game: Game,
    offscreen: Rc<Vec<u8>>,
    /// The offscreen's number on disk: the first snapshot that had it
    off_id: usize,
    /// The window XOR the offscreen, as PNG
    window: Vec<u8>,
    taken: SystemTime,
    /// Gone (dropped for memory): kept as a link of the tree only
    gone: bool,
}

/// An offscreen as pixels, as PNG and its number on disk.
type LastOffscreen = (Vec<[u8; 3]>, Rc<Vec<u8>>, usize);

#[derive(Default)]
pub struct Timeline {
    nodes: Vec<Node>,
    /// The snapshot the game now goes on from
    current: Option<usize>,
    /// The last offscreen kept, to share it while it does not change
    last: Option<LastOffscreen>,
    next_at: u64,
    /// Snapshots already on disk (0: the folder holds an older timeline)
    written: usize,
    /// The chosen snapshot while the timeline is shown
    pub chosen: Option<usize>,
    /// Its picture, made when chosen
    preview: Option<(usize, Canvas)>,
}

fn png(rgb: &[[u8; 3]]) -> Vec<u8> {
    let rgba = rgb.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect();
    encode_png(&Image { width: WIDTH, height: HEIGHT, rgba }, false)
}

fn unpng(data: &[u8]) -> Result<Vec<[u8; 3]>> {
    let img = decode_png(data)?;
    Ok(img.rgba.chunks_exact(4).map(|p| [p[0], p[1], p[2]]).collect())
}

impl Timeline {
    /// Forget everything (a new game).
    pub fn clear(&mut self) {
        *self = Timeline::default();
    }

    /// After a game frame: a snapshot when it is time.
    pub fn tick(&mut self, game: &Game, screen: &Screen) {
        if !game.playing || game.frames < self.next_at {
            return;
        }
        self.next_at = game.frames + EVERY;
        self.snapshot(game, screen);
    }

    /// Keep the state now, after the current snapshot.
    pub fn snapshot(&mut self, game: &Game, screen: &Screen) {
        let (off, off_id) = match &self.last {
            Some((raw, data, id)) if *raw == screen.offscreen.rgb => (data.clone(), *id),
            _ => {
                let data = Rc::new(png(&screen.offscreen.rgb));
                let id = self.nodes.len();
                self.last = Some((screen.offscreen.rgb.clone(), data.clone(), id));
                (data, id)
            }
        };
        let diff: Vec<[u8; 3]> =
            screen.window.rgb.iter().zip(&screen.offscreen.rgb).map(|(w, o)| [w[0] ^ o[0], w[1] ^ o[1], w[2] ^ o[2]]).collect();
        let mut g = game.clone();
        g.scripts = Vec::new();
        self.nodes.push(Node { parent: self.current, game: g, offscreen: off, off_id, window: png(&diff), taken: SystemTime::now(), gone: false });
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
            n.window = Vec::new();
            n.offscreen = Rc::new(Vec::new());
        }
    }

    /// The game and screen of snapshot `k`; the game goes on from it.
    pub fn restore(&mut self, k: usize, scripts: &[Script]) -> Result<(Game, Screen)> {
        let n = &self.nodes[k];
        let mut game = n.game.clone();
        game.scripts = scripts.to_vec();
        let (off, win) = pictures(n)?;
        self.current = Some(k);
        self.next_at = game.frames + EVERY;
        self.last = None;
        let serial = game.picture_serial;
        Ok((game, Screen::restored(off, win, serial)))
    }

    /// Open the timeline at the latest snapshot of the current branch.
    pub fn open(&mut self) {
        self.chosen = self.current.filter(|&k| !self.nodes[k].gone);
        self.preview = None;
    }

    fn children(&self, k: usize) -> Vec<usize> {
        (0..self.nodes.len()).filter(|&c| self.nodes[c].parent == Some(k) && !self.nodes[c].gone).collect()
    }

    /// A key in the timeline: ← → along the time, ↑ ↓ to the branch above
    /// or below at about the same time; Return plays on from there (its
    /// number), Escape goes back to the game.
    pub fn key(&mut self, code: Scancode) -> Option<Choice> {
        let Some(k) = self.chosen else {
            return matches!(code, Scancode::Escape | Scancode::Backspace).then_some(Choice::Back);
        };
        match code {
            Scancode::Left => {
                if let Some(p) = self.nodes[k].parent.filter(|&p| !self.nodes[p].gone) {
                    self.chosen = Some(p);
                }
            }
            Scancode::Right => {
                // the child on the same lane, else the first
                let lanes = self.lanes();
                let kids = self.children(k);
                if let Some(&c) = kids.iter().find(|&&c| lanes[c] == lanes[k]).or(kids.first()) {
                    self.chosen = Some(c);
                }
            }
            Scancode::Up | Scancode::Down => {
                let lanes = self.lanes();
                let want = if code == Scancode::Up { lanes[k].checked_sub(1) } else { Some(lanes[k] + 1) };
                if let Some(want) = want {
                    let d = self.depths();
                    let best = (0..self.nodes.len())
                        .filter(|&c| !self.nodes[c].gone && lanes[c] == want)
                        .min_by_key(|&c| (d[c] as i64 - d[k] as i64).abs());
                    if let Some(c) = best {
                        self.chosen = Some(c);
                    }
                }
            }
            Scancode::Return | Scancode::KpEnter | Scancode::Space => return Some(Choice::Play(k)),
            Scancode::Escape | Scancode::Backspace => return Some(Choice::Back),
            _ => {}
        }
        None
    }

    /// How deep each snapshot is in the tree (its place in time).
    fn depths(&self) -> Vec<usize> {
        let mut d = vec![0; self.nodes.len()];
        for k in 0..self.nodes.len() {
            d[k] = self.nodes[k].parent.map_or(0, |p| d[p] + 1);
        }
        d
    }

    /// A lane (row) per branch: a snapshot's first child goes on in its
    /// lane, every other child opens the next free lane below.
    fn lanes(&self) -> Vec<usize> {
        let mut lane = vec![0; self.nodes.len()];
        let mut next = 1;
        for k in 0..self.nodes.len() {
            if let Some(p) = self.nodes[k].parent {
                let first = (0..k).find(|&c| self.nodes[c].parent == Some(p)).is_none();
                if first {
                    lane[k] = lane[p];
                } else {
                    lane[k] = next;
                    next += 1;
                }
            } else if k > 0 {
                lane[k] = next;
                next += 1;
            }
        }
        lane
    }

    /// Draw the timeline into `c` and return its texts.
    pub fn draw(&mut self, c: &mut Canvas, fonts: &Fonts) -> Vec<Line> {
        let mut lines = Vec::new();
        c.fill(Rect::set(0, 0, WIDTH as i16, HEIGHT as i16), BLACK);
        let title = "TIMELINE";
        lines.push(Line { x: WIDTH as f32 / 2.0 - fonts.width(Face::Chicago, 12.0, title) / 2.0, baseline: 16.0, size: 12.0, face: Face::Chicago, color: YELLOW, text: title.into() });
        let Some(k) = self.chosen else {
            lines.push(Line { x: 180.0, baseline: 150.0, size: 12.0, face: Face::Chicago, color: YELLOW, text: "No snapshots yet".into() });
            return lines;
        };
        // the chosen snapshot's picture at half size
        if self.preview.as_ref().is_none_or(|p| p.0 != k)
            && let Ok((_, win)) = pictures(&self.nodes[k])
        {
            self.preview = Some((k, win));
        }
        let (px, py) = (128i16, 24i16);
        c.fill(Rect::set(px - 1, py - 1, px + 257, py + 183), YELLOW);
        if let Some((_, p)) = &self.preview {
            for y in 0..182 {
                for x in 0..256 {
                    c.rgb[(py + y) as usize * WIDTH + (px + x) as usize] = p.rgb[2 * y as usize * WIDTH + 2 * x as usize];
                }
            }
        }
        let n = &self.nodes[k];
        let s = n.game.frames / 30;
        let clock = n.taken.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let local = local_hms(clock);
        let info = format!(
            "Level {} {}  ·  played {}:{:02}:{:02}  ·  {}  ·  {} deaths",
            n.game.level.number,
            n.game.level.name,
            s / 3600,
            s / 60 % 60,
            s % 60,
            local,
            n.game.deaths
        );
        let w = fonts.width(Face::Chicago, 10.0, &info);
        let size = if w > 496.0 { 10.0 * 496.0 / w } else { 10.0 };
        let w = fonts.width(Face::Chicago, size, &info);
        lines.push(Line { x: WIDTH as f32 / 2.0 - w / 2.0, baseline: 222.0, size, face: Face::Chicago, color: YELLOW, text: info });

        // the branches: x by depth (8 px a snapshot, the chosen one in the
        // middle), y by lane
        let depths = self.depths();
        let lanes = self.lanes();
        let (top, step, gap) = (236i16, 8i16, 10i16);
        let first_lane = lanes[k].saturating_sub(4);
        let x_of = |j: usize| WIDTH as i16 / 2 + (depths[j] as i16 - depths[k] as i16) * step;
        let y_of = |j: usize| top + (lanes[j] as i16 - first_lane as i16) * gap;
        let visible = |j: usize| lanes[j] >= first_lane && lanes[j] < first_lane + 9;
        for j in 0..self.nodes.len() {
            if !visible(j) {
                continue;
            }
            let (x, y) = (x_of(j), y_of(j));
            if let Some(p) = self.nodes[j].parent {
                // a line to the parent: along its lane, then up to it
                let (px, py) = (x_of(p), y_of(p));
                c.fill(Rect::set(px.min(x), y, px.max(x) + 1, y + 1), DIM);
                if py != y {
                    c.fill(Rect::set(px, py.min(y), px + 1, py.max(y) + 1), DIM);
                }
            }
        }
        for j in 0..self.nodes.len() {
            if !visible(j) || self.nodes[j].gone {
                continue;
            }
            let (x, y) = (x_of(j), y_of(j));
            let color = if Some(j) == self.current { [255, 255, 255] } else { YELLOW };
            c.fill(Rect::set(x - 1, y - 1, x + 2, y + 2), color);
        }
        let (x, y) = (x_of(k), y_of(k));
        c.fill(Rect::set(x - 3, y - 3, x + 4, y - 2), YELLOW);
        c.fill(Rect::set(x - 3, y + 3, x + 4, y + 4), YELLOW);
        c.fill(Rect::set(x - 3, y - 3, x - 2, y + 4), YELLOW);
        c.fill(Rect::set(x + 3, y - 3, x + 4, y + 4), YELLOW);
        let hint = "← → time   ↑ ↓ branch   Return: play from here   Esc: back";
        lines.push(Line { x: WIDTH as f32 / 2.0 - fonts.width(Face::Chicago, 9.0, hint) / 2.0, baseline: 356.0, size: 9.0, face: Face::Chicago, color: YELLOW, text: hint.into() });
        lines
    }
}

/// A snapshot on disk, without its pictures.
#[derive(serde::Serialize, serde::Deserialize)]
struct SavedNode {
    parent: Option<usize>,
    /// Milliseconds since 1970
    taken: u64,
    offscreen: usize,
    game: Game,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Index {
    count: usize,
    current: Option<usize>,
    next_at: u64,
    gone: Vec<usize>,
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
            if !n.gone {
                let off = dir.join(format!("o{}.png", n.off_id));
                if !off.exists() {
                    std::fs::write(off, &*n.offscreen)?;
                }
                std::fs::write(dir.join(format!("w{k}.png")), &n.window)?;
            }
            let taken = n.taken.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
            let saved = SavedNode { parent: n.parent, taken, offscreen: n.off_id, game: n.game.clone() };
            std::fs::write(dir.join(format!("n{k}.json")), serde_json::to_vec(&saved)?)?;
        }
        // pictures of snapshots dropped since (an offscreen may still be
        // shared by a later one: those stay)
        let gone: Vec<usize> = (0..self.nodes.len()).filter(|&k| self.nodes[k].gone).collect();
        for &k in &gone {
            let _ = std::fs::remove_file(dir.join(format!("w{k}.png")));
        }
        let index = Index { count: self.nodes.len(), current: self.current, next_at: self.next_at, gone };
        let tmp = dir.join("index.json.new");
        std::fs::write(&tmp, serde_json::to_vec(&index)?)?;
        std::fs::rename(&tmp, dir.join("index.json"))?;
        self.written = self.nodes.len();
        Ok(())
    }

    /// The timeline saved in `dir`.
    pub fn load(dir: &Path) -> Result<Timeline> {
        let index: Index = serde_json::from_slice(&std::fs::read(dir.join("index.json"))?)?;
        let mut offscreens: HashMap<usize, Rc<Vec<u8>>> = HashMap::new();
        let mut nodes = Vec::with_capacity(index.count);
        for k in 0..index.count {
            let n: SavedNode = serde_json::from_slice(&std::fs::read(dir.join(format!("n{k}.json")))?)?;
            let gone = index.gone.contains(&k);
            let (offscreen, window) = if gone {
                (Rc::new(Vec::new()), Vec::new())
            } else {
                let off = match offscreens.get(&n.offscreen) {
                    Some(o) => o.clone(),
                    None => {
                        let o = Rc::new(std::fs::read(dir.join(format!("o{}.png", n.offscreen)))?);
                        offscreens.insert(n.offscreen, o.clone());
                        o
                    }
                };
                (off, std::fs::read(dir.join(format!("w{k}.png")))?)
            };
            let taken = SystemTime::UNIX_EPOCH + Duration::from_millis(n.taken);
            nodes.push(Node { parent: n.parent, game: n.game, offscreen, off_id: n.offscreen, window, taken, gone });
        }
        Ok(Timeline { nodes, current: index.current, last: None, next_at: index.next_at, written: index.count, chosen: None, preview: None })
    }
}

/// What the player chose in the timeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Play(usize),
    Back,
}

/// A snapshot's offscreen and window.
fn pictures(n: &Node) -> Result<(Canvas, Canvas)> {
    let off = unpng(&n.offscreen)?;
    let diff = unpng(&n.window)?;
    let win: Vec<[u8; 3]> = off.iter().zip(&diff).map(|(o, d)| [o[0] ^ d[0], o[1] ^ d[1], o[2] ^ d[2]]).collect();
    let mut a = Canvas::new(WIDTH, HEIGHT);
    a.rgb = off;
    let mut b = Canvas::new(WIDTH, HEIGHT);
    b.rgb = win;
    Ok((a, b))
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
    use quagmire_core::game::Input;

    /// Four snapshots, back to the second, two more: a fork in a second
    /// lane; restoring gives back the exact state and pictures.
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
        let (g2, s2) = t.restore(1, &scripts).unwrap();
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
        assert_eq!(t.lanes(), vec![0, 0, 0, 0, 1, 1]);
        // the timeline: from the newest (lane 1) up to the main lane
        t.open();
        assert_eq!(t.chosen, Some(5));
        t.key(Scancode::Up);
        assert_eq!(t.chosen, Some(3));
        t.key(Scancode::Left);
        t.key(Scancode::Left);
        assert_eq!(t.chosen, Some(1));
        t.key(Scancode::Right);
        assert_eq!(t.chosen, Some(2));

        // saved and loaded: the same tree, states and pictures; a later
        // save writes only what is new
        let dir = std::env::temp_dir().join(format!("ouro-quagmire-timeline-{}", std::process::id()));
        t.save(&dir).unwrap();
        let mut u = Timeline::load(&dir).unwrap();
        assert_eq!(u.nodes.len(), 6);
        assert_eq!(u.current, t.current);
        assert_eq!(u.lanes(), t.lanes());
        for k in 0..6 {
            assert_eq!(u.nodes[k].parent, t.nodes[k].parent);
            assert_eq!(serde_json::to_string(&u.nodes[k].game).unwrap(), serde_json::to_string(&t.nodes[k].game).unwrap());
            assert!(pictures(&u.nodes[k]).unwrap().1.rgb == pictures(&t.nodes[k]).unwrap().1.rgb);
        }
        let (g3, s3) = u.restore(1, &scripts).unwrap();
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
}
