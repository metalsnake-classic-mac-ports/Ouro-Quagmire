//! Playing the story sequences: the movie engine's events
//! (`quagmire_core::movie`) carried out on the original's three pictures -
//! the offscreen, the buffer and the window - with the captions as texts
//! over the window, the fades as brightness, the waits by the clock (60
//! ticks a second, whatever the game's speed).
//!
//! The original skips a movie when the mouse button is down (it then
//! draws nothing more and fades out); the port also takes a key or a
//! gamepad button. The original's Review Movies (seg1:0x731a, 0x748c:
//! asks for a password, plays the intro and the movies up to its level,
//! never the ending) is replaced by the movies in the level selection.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};
use quagmire_core::draw::Blit;
use quagmire_core::movie::{Event, Pic, Script, events};
use quagmire_core::rect::Rect;
use quagmire_data::pack::Image;

use crate::render::{Assets, Canvas, HEIGHT, WIDTH, mirrored, quickdraw_color};
use crate::text::{Face, Fill, Line};

const TICK: Duration = Duration::from_micros(16_667);

/// The story sheet, PICT 164; PICT 132; the robot, PICT 137.
const STORY: i16 = 164;
const SMALL: i16 = 132;
const ROBOT: i16 = 137;

/// The movies by name, read from the pack's `movies.txt`.
pub fn load(files: &BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Script> {
    let Some(text) = files.get("movies.txt") else {
        eprintln!("the pack has no movies.txt: no story sequences");
        return BTreeMap::new();
    };
    match quagmire_data::movies::read(&String::from_utf8_lossy(text)) {
        Ok(v) => v.into_iter().map(|s| (s.name.clone(), s)).collect(),
        Err(e) => {
            eprintln!("movies.txt: {e}");
            BTreeMap::new()
        }
    }
}

/// The movie played after leaving `level` (`Game::movie`).
pub fn after_level(level: i16) -> &'static str {
    match level {
        10 | 11 => "l10",
        20 => "l20",
        30 => "l30",
        40 => "l40",
        _ => "end",
    }
}

/// The movies in the game's order, each after the level it follows (the
/// intro before level 1: 0).
pub const ALL: [(&str, i16); 6] = [("intro", 0), ("l10", 10), ("l20", 20), ("l30", 30), ("l40", 40), ("end", 50)];

/// A movie's title in the level selection.
pub fn title(name: &str) -> String {
    match name {
        "intro" => "Movie: The Beginning".into(),
        "end" => "Movie: The End".into(),
        _ => format!("Movie: After Level {}", &name[1..]),
    }
}

/// The levels to have done for a movie (decided 2026-11-13): the ten it
/// follows (l10: 1-10, ..., the ending: 41-50); the intro needs none.
pub fn needs(name: &str) -> Option<(i16, i16)> {
    ALL.iter().find(|m| m.0 == name).filter(|m| m.1 > 0).map(|m| (m.1 - 9, m.1))
}

/// Whether `name` may be played, by the levels `done`. A movie after a
/// level plays only when unlocked, and the level selection plays only
/// those.
pub fn unlocked(name: &str, done: impl Fn(i16) -> bool) -> bool {
    needs(name).is_none_or(|(a, b)| (a..=b).all(done))
}

/// A still of a movie for the level selection: the window at the wait
/// (of a third of a second or more) with the most colour (actors, not
/// the white strip or the black around it), before the
/// movie's last fade out.
pub fn still(name: &str, movies: &BTreeMap<String, Script>, assets: &Assets) -> Option<Canvas> {
    let blank = Canvas::scaled(WIDTH, HEIGHT, assets.scale);
    let mut p = Player::new(&[name], movies, &blank, &[], Instant::now())?;
    let end = p.events.iter().rposition(|e| matches!(e, Event::FadeOut(_))).unwrap_or(p.events.len());
    let mut best: Option<(usize, Canvas)> = None;
    for k in 0..end {
        match p.events[k].clone() {
            Event::Wait(t) if t >= 20 => {
                let lit = p.w.rgb.iter().filter(|c| **c != [0, 0, 0] && **c != [255, 255, 255]).count();
                if best.as_ref().is_none_or(|b| lit > b.0) {
                    best = Some((lit, p.w.clone()));
                }
            }
            e => p.draw(e, assets).ok()?,
        }
    }
    best.map(|b| b.1)
}

enum Fading {
    Out { steps: i16, start: Instant },
    In { steps: i16, start: Instant },
}

pub struct Player {
    queue: Vec<Vec<Event>>,
    events: Vec<Event>,
    next: usize,
    /// When the next event is due
    due: Instant,
    o: Canvas,
    b: Canvas,
    w: Canvas,
    lines: Vec<Line>,
    /// The screen's brightness (the original fades the colour table)
    bright: f32,
    fading: Option<Fading>,
    mirrored_story: Option<Image>,
}

impl Player {
    /// Play `names` in order, starting over the picture now shown.
    pub fn new(names: &[&str], movies: &BTreeMap<String, Script>, shown: &Canvas, shown_lines: &[Line], now: Instant) -> Option<Player> {
        let mut queue: Vec<Vec<Event>> = Vec::new();
        for n in names {
            match movies.get(*n).map(events) {
                Some(Ok(e)) => queue.push(e),
                Some(Err(e)) => eprintln!("movie {n}: {e}"),
                None => eprintln!("movie {n}: not in the pack"),
            }
        }
        if queue.is_empty() {
            return None;
        }
        queue.reverse();
        let events = queue.pop().unwrap();
        Some(Player {
            queue,
            events,
            next: 0,
            due: now,
            o: shown.clone(),
            b: shown.clone(),
            w: shown.clone(),
            lines: shown_lines.to_vec(),
            bright: 1.0,
            fading: None,
            mirrored_story: None,
        })
    }

    /// The mouse button, a key or a pad button: the rest of this movie
    /// is skipped, to its last fade out (seg4:0x5c80).
    pub fn skip(&mut self, now: Instant) {
        if let Some(k) = self.events.iter().rposition(|e| matches!(e, Event::FadeOut(_)))
            && k > self.next
        {
            self.next = k;
            self.due = now;
            self.fading = None;
        }
    }

    /// The game paused (focus lost): the clock waits.
    pub fn resume(&mut self, now: Instant) {
        self.due = self.due.max(now);
    }

    /// Carry out what is due by `now`; true when all movies are over.
    pub fn update(&mut self, now: Instant, assets: &Assets, audio: &mut crate::audio::Audio) -> Result<bool> {
        loop {
            if let Some(f) = &self.fading {
                let (out, steps, start) = match *f {
                    Fading::Out { steps, start } => (true, steps, start),
                    Fading::In { steps, start } => (false, steps, start),
                };
                let k = (now.saturating_duration_since(start).as_micros() / TICK.as_micros()) as f32;
                let t = (k / steps.max(1) as f32).min(1.0);
                self.bright = if out { 1.0 - t } else { t };
                if t < 1.0 {
                    return Ok(false);
                }
                self.fading = None;
                self.due = start + TICK * steps.max(0) as u32;
            }
            if now < self.due {
                return Ok(false);
            }
            if self.next >= self.events.len() {
                // the next movie, from the picture as it is (black)
                match self.queue.pop() {
                    Some(e) => {
                        self.events = e;
                        self.next = 0;
                        continue;
                    }
                    None => return Ok(true),
                }
            }
            let e = self.events[self.next].clone();
            self.next += 1;
            match e {
                Event::Wait(t) => {
                    // the clock goes on from when the wait was due; fallen
                    // far behind, from now
                    let from = if now.saturating_duration_since(self.due) > Duration::from_millis(250) { now } else { self.due };
                    self.due = from + TICK * t.max(0) as u32;
                }
                Event::FadeOut(steps) => self.fading = Some(Fading::Out { steps, start: self.due.max(now - Duration::from_millis(250)) }),
                Event::FadeIn(steps) => self.fading = Some(Fading::In { steps, start: self.due.max(now - Duration::from_millis(250)) }),
                Event::Sound { id, priority } => audio.play(id, priority),
                e => self.draw(e, assets)?,
            }
        }
    }

    /// Carry out a drawing event.
    fn draw(&mut self, e: Event, assets: &Assets) -> Result<()> {
        match e {
                Event::Fill { port, rect, pattern } => {
                    let c = if pattern == -0x46 { [0, 0, 0] } else { [255, 255, 255] };
                    self.port(port)?.fill(clip(rect), c);
                    self.covered(port, rect);
                }
                Event::Frame { port, rect, color } => {
                    let c = quickdraw_color(color);
                    let p = self.port(port)?;
                    let r = rect;
                    for edge in [
                        Rect::new(r.top, r.left, r.top + 1, r.right),
                        Rect::new(r.bottom - 1, r.left, r.bottom, r.right),
                        Rect::new(r.top, r.left, r.bottom, r.left + 1),
                        Rect::new(r.top, r.right - 1, r.bottom, r.right),
                    ] {
                        p.fill(clip(edge), c);
                    }
                }
                Event::Copy { from, to, src, dst } => {
                    let pixels = self.read(from, src, assets)?;
                    self.port(to)?.put(dst, &pixels, |_, _| true);
                    self.covered(to, dst);
                }
                Event::Mask { sheet, to, src, dst, .. } => {
                    let img = self.sheet(sheet, assets)?.clone();
                    self.port(to)?.blit(&img, &Blit { sheet: 0, src, dst });
                }
                Event::Text { port: Pic::W, h, v, font, size, color, text } => {
                    if color == 33 {
                        // drawn again in black: gone
                        self.lines.retain(|l| !(l.x == h as f32 && l.baseline == v as f32 && l.text == text));
                    } else {
                        self.lines.push(Line { x: h as f32, baseline: v as f32, size: size as f32, face: Face::named(&font), color: quickdraw_color(color), text, fill: Fill::Colour });
                    }
                }
                Event::Text { .. } | Event::Wait(_) | Event::FadeOut(_) | Event::FadeIn(_) | Event::Sound { .. } => {}
        }
        Ok(())
    }

    /// What to show: the window and its captions at the screen's
    /// brightness.
    pub fn view(&self) -> (Canvas, Vec<Line>) {
        (crate::fade::dim(&self.w, self.bright), crate::fade::dim_lines(&self.lines, self.bright))
    }

    fn port(&mut self, p: Pic) -> Result<&mut Canvas> {
        match p {
            Pic::O => Ok(&mut self.o),
            Pic::B => Ok(&mut self.b),
            Pic::W => Ok(&mut self.w),
            _ => Err(anyhow!("a movie draws into {p:?}")),
        }
    }

    /// Captions under what was drawn into the window are gone.
    fn covered(&mut self, p: Pic, r: Rect) {
        if p == Pic::W {
            self.lines.retain(|l| {
                let (x, y) = (l.x as i16, l.baseline as i16);
                !(x >= r.left && x < r.right && y > r.top && y <= r.bottom)
            });
        }
    }

    fn sheet<'a>(&'a mut self, p: Pic, assets: &'a Assets) -> Result<&'a Image> {
        let id = match p {
            Pic::Story | Pic::StoryMask => STORY,
            Pic::Small | Pic::SmallMask => SMALL,
            Pic::Robot | Pic::RobotMask => ROBOT,
            Pic::StoryMirrored | Pic::StoryMirroredMask => {
                if self.mirrored_story.is_none() {
                    let s = assets.sheets.get(&STORY).ok_or_else(|| anyhow!("sheet {STORY} missing"))?;
                    self.mirrored_story = Some(mirrored(s));
                }
                return Ok(self.mirrored_story.as_ref().unwrap());
            }
            _ => return Err(anyhow!("{p:?} is no sheet")),
        };
        assets.sheets.get(&id).ok_or_else(|| anyhow!("sheet {id} missing"))
    }

    /// The pixels of `r` in a picture or sheet (None outside it).
    fn read(&mut self, p: Pic, r: Rect, assets: &Assets) -> Result<Vec<Option<[u8; 3]>>> {
        Ok(match p {
            Pic::O | Pic::B | Pic::W => self.port(p)?.read(r),
            _ => crate::render::read_image(self.sheet(p, assets)?, r, assets.scale),
        })
    }
}

/// A rect clipped to the picture.
fn clip(r: Rect) -> Rect {
    Rect::new(r.top.max(0), r.left.max(0), r.bottom.min(HEIGHT as i16), r.right.min(WIDTH as i16))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlocking() {
        let open = |done: &dyn Fn(i16) -> bool| ALL.iter().map(|m| m.0).filter(|m| unlocked(m, done)).collect::<Vec<_>>();
        assert_eq!(open(&|_| false), ["intro"]);
        assert_eq!(open(&|k| k <= 9), ["intro"]);
        assert_eq!(open(&|k| k <= 25), ["intro", "l10", "l20"]);
        assert_eq!(open(&|k| k <= 50), ["intro", "l10", "l20", "l30", "l40", "end"]);
        // levels 11-20 without 1-10: only l20
        assert_eq!(open(&|k| (11..=20).contains(&k)), ["intro", "l20"]);
        assert_eq!(needs("end"), Some((41, 50)));
        assert_eq!(title("l30"), "Movie: After Level 30");
    }

    #[test]
    fn stills() {
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let movies = load(&files);
        let assets = Assets::load(&files).unwrap();
        for (name, _) in ALL {
            let c = still(name, &movies, &assets).unwrap_or_else(|| panic!("no still for {name}"));
            assert!(c.rgb.iter().filter(|c| **c != [0, 0, 0] && **c != [255, 255, 255]).count() > 500, "{name}: no actors");
        }
    }

    /// Every movie of the pack plays through with the pack's sheets.
    #[test]
    fn all_movies_play() {
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let movies = load(&files);
        assert_eq!(movies.len(), 6);
        let assets = Assets::load(&files).unwrap();
        for name in ["intro", "l10", "l20", "l30", "l40", "end"] {
            let script = &movies[name];
            let ev = events(script).unwrap();
            let mut p = Player::new(&[name], &movies, &Canvas::new(WIDTH, HEIGHT), &[], Instant::now()).unwrap();
            // run every event at once (no clock)
            for e in ev {
                match e {
                    Event::Fill { port, rect, pattern } => {
                        let c = if pattern == -0x46 { [0; 3] } else { [255; 3] };
                        p.port(port).unwrap().fill(clip(rect), c)
                    }
                    Event::Copy { from, to, src, dst } => {
                        let px = p.read(from, src, &assets).unwrap();
                        p.port(to).unwrap().put(dst, &px, |_, _| true);
                    }
                    Event::Mask { sheet, to, src, dst, .. } => {
                        let img = p.sheet(sheet, &assets).unwrap().clone();
                        p.port(to).unwrap().blit(&img, &Blit { sheet: 0, src, dst });
                    }
                    _ => {}
                }
            }
        }
    }

    /// High-res: every movie played at scale 2 - copies between the
    /// pictures, the sheets' masks, fills, frames - is the movie at 1
    /// enlarged, all three pictures every few events; so is each still.
    #[test]
    fn movies_at_scale_2_are_movies_at_1_enlarged() {
        use crate::render::tests::enlarged_canvas;
        let files = quagmire_data::pack::read_zip(crate::BUNDLED).unwrap();
        let movies = load(&files);
        let (one, two) = (Assets::load(&files).unwrap(), Assets::load_scaled(&files, 2, |_| 1).unwrap());
        for (name, _) in ALL {
            let now = Instant::now();
            let mut small = Player::new(&[name], &movies, &Canvas::new(WIDTH, HEIGHT), &[], now).unwrap();
            let mut large = Player::new(&[name], &movies, &Canvas::scaled(WIDTH, HEIGHT, 2), &[], now).unwrap();
            let events = small.events.clone();
            for (k, e) in events.into_iter().enumerate() {
                if matches!(e, Event::Wait(_) | Event::FadeOut(_) | Event::FadeIn(_) | Event::Sound { .. }) {
                    continue;
                }
                small.draw(e.clone(), &one).unwrap();
                large.draw(e, &two).unwrap();
                if k % 10 == 0 {
                    for (what, a, b) in [("window", &small.w, &large.w), ("offscreen", &small.o, &large.o), ("buffer", &small.b, &large.b)] {
                        assert!(b.rgb == enlarged_canvas(a, 2).rgb, "{name}, event {k}: {what}");
                    }
                }
            }
            assert!(large.w.rgb == enlarged_canvas(&small.w, 2).rgb, "{name}: at the end");
            let (a, b) = (still(name, &movies, &one).unwrap(), still(name, &movies, &two).unwrap());
            assert!(b.rgb == enlarged_canvas(&a, 2).rgb, "{name}: still");
        }
    }
}
