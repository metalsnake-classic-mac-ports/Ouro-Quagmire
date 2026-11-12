//! The movie engine: a story sequence's script ([`Script`]) run against
//! the A5 globals the original keeps for it, giving the QuickDraw calls,
//! waits, fades and sounds of the original in their order ([`Event`]).
//!
//! The primitives are ported from CODE 4 (seg4:0x0, 0x44, 0x8c, 0x282,
//! 0x4a6, 0x4d0, 0x40da) and the routines they use: the sprite queue and
//! pass (seg3:0x948, 0x8b0, 0x6b8), mirroring (seg3:0xb88), the domes'
//! lights (seg3:0x96c), CopyBits (seg1:0x4c1c). The whole movie is run at
//! once: it does not depend on time or input, except that the mouse button
//! skips it - the player then goes to the last fade (seg4:0x5c80): after a
//! skip the original draws nothing more.

use crate::rect::Rect;

use super::script::{Arg, Cmd, Op, Script, Val};

/// A port or sheet, by the global that points at it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pic {
    /// The offscreen -0xd94
    O,
    /// The buffer -0xd88
    B,
    /// The window -0xd34
    W,
    /// The story sheet, PICT 164 (-0x5aa), its mask 165 (-0x5a6)
    Story,
    StoryMask,
    /// Both mirrored (seg2:0x335c: -0x5b2, -0x5ae)
    StoryMirrored,
    StoryMirroredMask,
    /// PICT 132 (-0xd90) and its mask 131 (-0xd8c)
    Small,
    SmallMask,
    /// The robot's sheet, PICT 137 (-0xd74), its mask 138 (-0xd70)
    Robot,
    RobotMask,
}

impl Pic {
    pub fn from_global(g: i16) -> Option<Pic> {
        Some(match g {
            -0xd94 => Pic::O,
            -0xd88 => Pic::B,
            -0xd34 => Pic::W,
            -0x5aa => Pic::Story,
            -0x5a6 => Pic::StoryMask,
            -0x5b2 => Pic::StoryMirrored,
            -0x5ae => Pic::StoryMirroredMask,
            -0xd90 => Pic::Small,
            -0xd8c => Pic::SmallMask,
            -0xd74 => Pic::Robot,
            -0xd70 => Pic::RobotMask,
            _ => return None,
        })
    }

    /// The short name the recordings use.
    pub fn name(self) -> &'static str {
        match self {
            Pic::O => "O",
            Pic::B => "B",
            Pic::W => "W",
            Pic::Story => "S164",
            Pic::StoryMask => "S164m",
            Pic::StoryMirrored => "S164r",
            Pic::StoryMirroredMask => "S164rm",
            Pic::Small => "P",
            Pic::SmallMask => "PM",
            Pic::Robot => "R",
            Pic::RobotMask => "RM",
        }
    }

    /// A port's or sheet's width (portRect.right), for mirroring.
    fn width(self) -> i16 {
        match self {
            Pic::Story | Pic::StoryMask | Pic::StoryMirrored | Pic::StoryMirroredMask => 352,
            _ => 512,
        }
    }
}

/// What the movie does, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Wait this many ticks (60ths of a second); 0 waits not at all
    Wait(i16),
    /// The screen faded to black / back, in this many steps
    FadeOut(i16),
    FadeIn(i16),
    Sound { id: i16, priority: i16 },
    /// FillRect with the QuickDraw pattern at this A5 offset (-0x3e white,
    /// -0x46 black)
    Fill { port: Pic, rect: Rect, pattern: i16 },
    /// FrameRect in a classic QuickDraw colour (33 black, 69 yellow, ...)
    Frame { port: Pic, rect: Rect, color: i32 },
    /// CopyBits srcCopy
    Copy { from: Pic, to: Pic, src: Rect, dst: Rect },
    /// CopyMask (the mask rect is the source rect everywhere here)
    Mask { sheet: Pic, mask: Pic, to: Pic, src: Rect, mask_rect: Rect, dst: Rect },
    /// DrawString at (h, v) (the baseline's start)
    Text { port: Pic, h: i16, v: i16, font: String, size: i16, color: i32, text: String },
}

/// A slot of the sprite queue (seg3, `-0x546 + 34 i`).
#[derive(Clone, Copy, Debug, Default)]
struct Slot {
    used: bool,
    old: Rect,
    dest: Rect,
    source: Rect,
    sheet: Option<Pic>,
    mask: Option<Pic>,
}

/// The globals of a movie (A5 offsets).
const RUNNING: i16 = -0x138;
const ACTIVE: i16 = -0x141; // + k
const FACING: i16 = -0x13d; // + k
const PENDING: i16 = -0x226; // + 8 k
const OLD: i16 = -0x20e; // + 8 k
const RECT: i16 = -0x1f6; // + 8 k
const SOURCE: i16 = -0x1f6; // + 0x18 k + 8 f
const DELTA: i16 = -0x1ae; // + 0x18 k + 8 f
const FRAME: i16 = -0x148; // + 2 k
const TELEPORTER: i16 = -0x8dc; // + 18 i
/// The black of the classic colours
const BLACK: i32 = 33;

struct Engine {
    /// A5 - 0x1000 .. A5
    mem: Vec<u8>,
    port: Pic,
    colors: Vec<(Pic, i32)>,
    queue: [Slot; 16],
    /// seg4:0x4d0's last caption: font, size, h, v, text (-0x326 ...)
    caption: Option<(String, i16, i16, i16, String)>,
    events: Vec<Event>,
}

impl Engine {
    fn new() -> Engine {
        let mut e = Engine { mem: vec![0; 0x1000], port: Pic::W, colors: Vec::new(), queue: [Slot::default(); 16], caption: None, events: Vec::new() };
        e.w8(RUNNING, 1);
        e
    }

    fn at(off: i16) -> usize {
        (0x1000 + off as i32) as usize
    }

    fn r8(&self, off: i16) -> i32 {
        self.mem[Self::at(off)] as i8 as i32
    }

    fn w8(&mut self, off: i16, v: i32) {
        self.mem[Self::at(off)] = v as u8;
    }

    fn r16(&self, off: i16) -> i16 {
        let i = Self::at(off);
        i16::from_be_bytes([self.mem[i], self.mem[i + 1]])
    }

    fn w16(&mut self, off: i16, v: i32) {
        let i = Self::at(off);
        self.mem[i..i + 2].copy_from_slice(&(v as i16).to_be_bytes());
    }

    fn r32(&self, off: i16) -> i32 {
        let i = Self::at(off);
        i32::from_be_bytes(self.mem[i..i + 4].try_into().unwrap())
    }

    fn w32(&mut self, off: i16, v: i32) {
        let i = Self::at(off);
        self.mem[i..i + 4].copy_from_slice(&v.to_be_bytes());
    }

    fn rect(&self, off: i16) -> Rect {
        Rect::new(self.r16(off), self.r16(off + 2), self.r16(off + 4), self.r16(off + 6))
    }

    fn set_rect(&mut self, off: i16, r: Rect) {
        for (k, v) in [r.top, r.left, r.bottom, r.right].into_iter().enumerate() {
            self.w16(off + 2 * k as i16, v.into());
        }
    }

    fn running(&self) -> bool {
        self.r8(RUNNING) != 0
    }

    fn val(&self, v: &Val) -> i32 {
        match *v {
            Val::Int(n) => n,
            Val::Global { addr, size, add } => {
                add + match size {
                    1 => self.r8(addr),
                    2 => self.r16(addr).into(),
                    _ => self.r32(addr),
                }
            }
        }
    }

    fn color(&self, port: Pic) -> i32 {
        self.colors.iter().find(|(p, _)| *p == port).map_or(BLACK, |&(_, c)| c)
    }

    fn fore_color(&mut self, c: i32) {
        let p = self.port;
        self.colors.retain(|(q, _)| *q != p);
        self.colors.push((p, c));
    }

    /// CopyMask with the source rect as the mask rect.
    fn mask(&mut self, sheet: Pic, mask: Pic, to: Pic, src: Rect, dst: Rect) {
        self.events.push(Event::Mask { sheet, mask, to, src, mask_rect: src, dst });
    }

    fn copy(&mut self, from: Pic, to: Pic, src: Rect, dst: Rect) {
        self.events.push(Event::Copy { from, to, src, dst });
    }

    /// seg4:0x44(ticks).
    fn wait(&mut self, ticks: i32) {
        self.events.push(Event::Wait(ticks as i16));
    }

    /// seg4:0x0: no actors.
    fn reset(&mut self) {
        if !self.running() {
            return;
        }
        for k in 1..=3 {
            self.w8(ACTIVE + k, 0);
        }
        for k in 1..=3 {
            self.set_rect(PENDING + 8 * k, Rect::default());
        }
    }

    /// seg4:0x8c: actor k at a place with three frames: per frame its
    /// source in the sheet and how its rect moves, the moves mirrored
    /// facing left. `w` are the 24 frame words in call order.
    fn actor(&mut self, k: i16, place: [i32; 4], w: [i32; 24], facing: bool) {
        if !self.running() {
            return;
        }
        let s = if facing { 1 } else { -1 };
        if self.r8(ACTIVE + k) != 0 {
            let r = self.rect(RECT + 8 * k);
            self.set_rect(PENDING + 8 * k, r);
        }
        self.w8(ACTIVE + k, 1);
        let [left, top, right, bottom] = place;
        self.set_rect(RECT + 8 * k, Rect::set(left as i16, (top + 0x66) as i16, right as i16, (bottom + 0x66) as i16));
        // the moves: per frame (left, top, right, bottom); facing left the
        // horizontal ones swap sides
        for f in 0..3 {
            let (a, top, b, bottom) = (w[4 * f], w[4 * f + 1], w[4 * f + 2], w[4 * f + 3]);
            let (l, r) = if facing { (s * a, s * b) } else { (s * b, s * a) };
            self.set_rect(DELTA + 0x18 * k + 8 * (f as i16 + 1), Rect::set(l as i16, top as i16, r as i16, bottom as i16));
        }
        self.w8(FACING + k, facing.into());
        // the sources: the lefts, tops, rights and bottoms of frames 1-3
        for f in 0..3 {
            let r = Rect::set(w[12 + f] as i16, w[15 + f] as i16, w[18 + f] as i16, w[21 + f] as i16);
            self.set_rect(SOURCE + 0x18 * k + 8 * (f as i16 + 1), r);
        }
        self.w16(FRAME + 2 * k, 1);
    }

    /// seg3:0x948: the queue emptied.
    fn clear_queue(&mut self) {
        for s in &mut self.queue[1..] {
            s.used = false;
        }
    }

    /// seg3:0x8b0(old, dest, source, sheet, mask): into the first free
    /// slot of 1..14, else 15.
    fn enqueue(&mut self, old: Rect, dest: Rect, source: Rect, sheet: Pic, mask: Pic) {
        let mut k = 1;
        while k < 15 && self.queue[k].used {
            k += 1;
        }
        self.queue[k] = Slot { used: true, old, dest, source, sheet: Some(sheet), mask: Some(mask) };
    }

    /// seg3:0x6b8: the sprite pass (NOTES.md "The sprite pass"), here as
    /// its QuickDraw calls.
    fn sprite_pass(&mut self) {
        let union = |a: Rect, b: Rect| Rect::new(a.top.min(b.top), a.left.min(b.left), a.bottom.max(b.bottom), a.right.max(b.right));
        let meets = |a: Rect, b: Rect| a.top.max(b.top) < a.bottom.min(b.bottom) && a.left.max(b.left) < a.right.min(b.right);
        let mut place = [Rect::default(); 16];
        for k in 1..=15 {
            if self.queue[k].used {
                place[k] = union(self.queue[k].dest, self.queue[k].old);
            }
        }
        let mut done = [false; 16];
        for d6 in 1..=15 {
            if !self.queue[d6].used {
                continue;
            }
            let mut group = [false; 16];
            let mut r = place[d6];
            loop {
                let mut grew = false;
                for d7 in 1..=15 {
                    if self.queue[d7].used && !done[d7] && meets(r, place[d7]) {
                        done[d7] = true;
                        group[d7] = true;
                        self.queue[d7].used = false;
                        r = union(place[d7], r);
                        grew = true;
                    }
                }
                if !grew {
                    break;
                }
            }
            // the status bar band (y 292..344)
            let band = Rect::set(0, 0x124, 0x200, 0x158);
            let mut skip = false;
            if meets(r, band) {
                if r.top < 0x124 {
                    r.bottom = 0x124;
                } else if r.bottom > 0x124 {
                    r.top = 0x158;
                } else {
                    skip = true;
                }
            }
            group[d6] = true;
            if skip {
                continue;
            }
            self.copy(Pic::O, Pic::B, r, r);
            for d7 in d6..=15 {
                if group[d7] {
                    let s = self.queue[d7];
                    self.mask(s.sheet.unwrap(), s.mask.unwrap(), Pic::B, s.source, s.dest);
                }
            }
            self.copy(Pic::B, Pic::W, r, r);
        }
    }

    /// seg3:0xb88(VAR r, width): `r` mirrored in a sheet `width` wide.
    fn mirror(r: Rect, width: i16) -> Rect {
        let w = r.right - r.left;
        let left = width - r.right;
        Rect::new(r.top, left, r.bottom, left + w)
    }

    /// seg4:0x282(ticks, frames): per frame each actor's next frame.
    fn play(&mut self, ticks: i32, frames: i32) {
        for _ in 1..=frames {
            if !self.running() {
                continue;
            }
            self.clear_queue();
            for k in 1..=3i16 {
                if self.r8(ACTIVE + k) == 0 {
                    continue;
                }
                let f = match self.r16(FRAME + 2 * k) {
                    1 => 2,
                    2 => 3,
                    _ => 1,
                };
                self.w16(FRAME + 2 * k, f);
                let rect = self.rect(RECT + 8 * k);
                if self.r16(PENDING + 8 * k + 2) == 0 {
                    self.set_rect(OLD + 8 * k, rect);
                } else {
                    let p = self.rect(PENDING + 8 * k);
                    self.set_rect(OLD + 8 * k, p);
                    self.w16(PENDING + 8 * k + 2, 0);
                }
                let d = self.rect(DELTA + 0x18 * k + 8 * f as i16);
                let moved = Rect::new(rect.top + d.top, rect.left + d.left, rect.bottom + d.bottom, rect.right + d.right);
                self.set_rect(RECT + 8 * k, moved);
                let old = self.rect(OLD + 8 * k);
                let src = self.rect(SOURCE + 0x18 * k + 8 * f as i16);
                if self.r8(FACING + k) != 0 {
                    self.enqueue(old, moved, src, Pic::Story, Pic::StoryMask);
                } else {
                    let src = Self::mirror(src, Pic::Story.width());
                    self.enqueue(old, moved, src, Pic::StoryMirrored, Pic::StoryMirroredMask);
                }
            }
            self.port = Pic::W;
            self.sprite_pass();
            self.wait(ticks);
        }
    }

    /// seg4:0x4a6: the last caption drawn again in the window's colour
    /// (black after a caption: it is gone).
    fn erase_caption(&mut self) {
        if !self.running() {
            return;
        }
        self.port = Pic::W;
        if let Some((font, size, h, v, text)) = self.caption.clone() {
            let color = self.color(Pic::W);
            self.events.push(Event::Text { port: Pic::W, h, v, font, size, color, text });
        }
    }

    /// seg4:0x4d0: a caption.
    #[allow(clippy::too_many_arguments)]
    fn caption(&mut self, text: &str, font: &str, h: i32, v: i32, size: i32, before: i32, after: i32, color: i32) {
        if !self.running() {
            return;
        }
        self.wait(before);
        self.port = Pic::W;
        self.fore_color(color);
        self.events.push(Event::Text { port: Pic::W, h: h as i16, v: v as i16, font: font.into(), size: size as i16, color, text: text.into() });
        self.fore_color(BLACK);
        self.caption = Some((font.into(), size as i16, h as i16, v as i16, text.into()));
        if after > 0 {
            self.wait(after);
            self.erase_caption();
        }
    }

    /// seg4:0x40da(6 words, sheet, mask, port, flag, VAR rect): a still
    /// part stamped at (w5, w6 + 102) from the source (w1, w2)-(w3, w4),
    /// into the offscreen also into the buffer; the rect is where it went.
    #[allow(clippy::too_many_arguments)]
    fn stamp(&mut self, w: [i32; 6], sheet: Pic, mask: Pic, port: Pic, flag: i32, out: i16) {
        let mut src = Rect::set(w[0] as i16, w[1] as i16, w[2] as i16, w[3] as i16);
        let top = (w[5] + 0x66) as i16;
        let dst = Rect::set(w[4] as i16, top, (w[4] + w[2] - w[0]) as i16, (w[5] + 0x66 + w[3] - w[1]) as i16);
        self.set_rect(out, dst);
        if flag != 1 {
            src = Self::mirror(src, sheet.width());
        }
        self.mask(sheet, mask, port, src, dst);
        if port == Pic::O {
            self.mask(sheet, mask, Pic::B, src, dst);
        }
    }

    /// seg3:0x96c(step): the domes' lights (NOTES.md "Dome lights") for the
    /// teleporters in use.
    fn dome_lights(&mut self, step: i32) {
        for i in 1..=3 {
            let t = TELEPORTER + 18 * i;
            if step > 43 || self.r8(t) == 0 {
                continue;
            }
            if step == 2 {
                self.events.push(Event::Sound { id: 398, priority: 12 });
            }
            if step == 43 {
                self.w8(t, 0);
            }
            let r = self.rect(t + 0xa);
            let d7 = step % 11;
            let src = Rect::set(0, (d7 + 33) as i16, 25, (d7 + 34) as i16);
            let dst = Rect::set(r.left + 1, r.top + 16, r.left + 26, r.top + 17);
            self.copy(Pic::Small, Pic::W, src, dst);
            let light = match d7 % 3 {
                0 => Rect::set(34, 40, 37, 45),
                1 => Rect::set(30, 40, 33, 45),
                _ => Rect::set(26, 40, 29, 45),
            };
            let at = Rect::set(r.left + 6, r.top + 8, r.left + 9, r.top + 13);
            self.mask(Pic::Small, Pic::SmallMask, Pic::W, light, at);
            let at = Rect::new(at.top, at.left + 12, at.bottom, at.right + 12);
            self.mask(Pic::Small, Pic::SmallMask, Pic::W, light, at);
            if self.r8(t) != 1 {
                let dome = Rect::set(0, 46, 27, 64);
                self.mask(Pic::Small, Pic::SmallMask, Pic::W, dome, r);
                self.mask(Pic::Small, Pic::SmallMask, Pic::O, dome, r);
            }
        }
    }

    fn pic(&self, v: &Arg) -> Result<Pic, String> {
        match v {
            Arg::Val(Val::Global { addr, size: 4, add: 0 }) | Arg::Var(addr) => Pic::from_global(*addr).ok_or(format!("no picture at {addr:#x}")),
            _ => Err(format!("not a picture: {v:?}")),
        }
    }

    fn int(&self, a: &Arg) -> Result<i32, String> {
        match a {
            Arg::Val(v) => Ok(self.val(v)),
            _ => Err(format!("not a number: {a:?}")),
        }
    }

    fn rect_arg(&self, a: &Arg) -> Result<Rect, String> {
        match a {
            Arg::Rect(r) => {
                let v: Vec<i16> = r.iter().map(|x| self.val(x) as i16).collect();
                Ok(Rect::new(v[0], v[1], v[2], v[3]))
            }
            _ => Err(format!("not a rect: {a:?}")),
        }
    }

    fn str_arg(a: &Arg) -> Result<&str, String> {
        match a {
            Arg::Str(s) => Ok(s),
            _ => Err(format!("not a string: {a:?}")),
        }
    }

    fn var(a: &Arg) -> Result<i16, String> {
        match a {
            Arg::Var(v) => Ok(*v),
            _ => Err(format!("not a global: {a:?}")),
        }
    }

    fn run(&mut self, c: &Cmd) -> Result<(), String> {
        let a = &c.args;
        let need = |n: usize| if a.len() == n { Ok(()) } else { Err(format!("{} takes {n} arguments", c.op.name())) };
        match c.op {
            Op::Set1 | Op::Set2 | Op::Set4 => {
                need(2)?;
                let (g, v) = (Self::var(&a[0])?, self.int(&a[1])?);
                match c.op {
                    Op::Set1 => self.w8(g, v),
                    Op::Set2 => self.w16(g, v),
                    _ => self.w32(g, v),
                }
            }
            Op::Reset => self.reset(),
            Op::Wait => {
                need(1)?;
                let t = self.int(&a[0])?;
                self.wait(t);
            }
            Op::Actor => {
                need(30)?;
                let n: Vec<i32> = a.iter().map(|x| self.int(x)).collect::<Result<_, _>>()?;
                self.actor(n[0] as i16, n[1..5].try_into().unwrap(), n[5..29].try_into().unwrap(), n[29] != 0);
            }
            Op::Play => {
                need(2)?;
                let (t, f) = (self.int(&a[0])?, self.int(&a[1])?);
                self.play(t, f);
            }
            Op::EraseCaption => self.erase_caption(),
            Op::Caption => {
                need(8)?;
                let n: Vec<i32> = a[2..].iter().map(|x| self.int(x)).collect::<Result<_, _>>()?;
                self.caption(Self::str_arg(&a[0])?, Self::str_arg(&a[1])?, n[0], n[1], n[2], n[3], n[4], n[5]);
            }
            Op::Stamp => {
                need(11)?;
                let w: Vec<i32> = a[..6].iter().map(|x| self.int(x)).collect::<Result<_, _>>()?;
                let (sheet, mask, port) = (self.pic(&a[6])?, self.pic(&a[7])?, self.pic(&a[8])?);
                let flag = self.int(&a[9])?;
                self.stamp(w.try_into().unwrap(), sheet, mask, port, flag, Self::var(&a[10])?);
            }
            Op::Copy => {
                need(4)?;
                let (from, to) = (self.pic(&a[0])?, self.pic(&a[1])?);
                let (src, dst) = (self.rect_arg(&a[2])?, self.rect_arg(&a[3])?);
                self.copy(from, to, src, dst);
            }
            Op::FadeOut => self.events.push(Event::FadeOut(self.int(&a[0])? as i16)),
            Op::FadeIn => self.events.push(Event::FadeIn(self.int(&a[0])? as i16)),
            Op::Sound => {
                need(2)?;
                let e = Event::Sound { id: self.int(&a[0])? as i16, priority: self.int(&a[1])? as i16 };
                self.events.push(e);
            }
            Op::DomeLights => {
                need(1)?;
                let s = self.int(&a[0])?;
                self.dome_lights(s);
            }
            Op::SetPort => {
                need(1)?;
                self.port = self.pic(&a[0])?;
            }
            Op::ForeColor => {
                need(1)?;
                let c = self.int(&a[0])?;
                self.fore_color(c);
            }
            Op::FillRect => {
                need(2)?;
                let e = Event::Fill { port: self.port, rect: self.rect_arg(&a[0])?, pattern: Self::var(&a[1])? };
                self.events.push(e);
            }
            Op::FrameRect => {
                need(1)?;
                let e = Event::Frame { port: self.port, rect: self.rect_arg(&a[0])?, color: self.color(self.port) };
                self.events.push(e);
            }
            Op::HideCursor => {}
        }
        Ok(())
    }
}

/// Everything `script` does, in order; an error names the command the
/// engine cannot run (a script made by hand, or a fan's).
pub fn events(script: &Script) -> Result<Vec<Event>, String> {
    let mut e = Engine::new();
    for (k, c) in script.cmds.iter().enumerate() {
        e.run(c).map_err(|err| format!("movie {}, command {}: {err}", script.name, k + 1))?;
    }
    Ok(e.events)
}
