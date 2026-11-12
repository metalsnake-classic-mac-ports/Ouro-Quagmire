//! The story sequences' scripts out of CODE 4 (NOTES.md, "Story
//! sequences").
//!
//! Each movie routine is run here by a small 68k interpreter, with the
//! constants it has: the scene's set-up (seg4:0x41ae, a switch over the
//! scene), the costume table (0x598, a switch over the costume), the nested
//! helpers and the loops of the intro and the ending are run through, and
//! what is left is a flat list of the engine's primitives
//! (`quagmire_core::movie::Op`) with their arguments. The A5 globals the
//! movie engine keeps at run time (the actors, the teleporters the domes
//! use) are not known here: reading one gives a reference to it
//! (`Val::Global`), writing one becomes a `set` command. Only the
//! instruction forms these routines use are known; anything else is an
//! error naming its address, so nothing is skipped unnoticed.
//!
//! The waits poll `-0x138` ("running", cleared by the mouse button); here
//! it is set: everything runs. The engine does the skipping.

use std::collections::HashMap;

use quagmire_core::movie::{Arg, Cmd, Op, Script, Val};

use crate::bytes::be16;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("CODE 4 at {0:#x}: {1}")]
    At(u32, String),
    #[error("CODE 4: {0}")]
    Bad(String),
}

/// The movies: name and routine.
pub const MOVIES: [(&str, u32); 6] = [("intro", 0x342a), ("l10", 0x2b6a), ("l20", 0x1fea), ("l30", 0x1938), ("l40", 0x1086), ("end", 0x48c6)];

/// The engine's primitives in CODE 4 (not run here).
const PRIMITIVES: [(u32, Op); 7] =
    [(0x0, Op::Reset), (0x44, Op::Wait), (0x8c, Op::Actor), (0x282, Op::Play), (0x4a6, Op::EraseCaption), (0x4d0, Op::Caption), (0x40da, Op::Stamp)];

/// Routines of other segments called through the jump table: (segment,
/// offset) as CODE 0 resolves them.
const JUMP_TABLE: [((u16, u16), Op); 5] =
    [((2, 0x280), Op::FadeOut), ((2, 0x2cc), Op::FadeIn), ((1, 0x4c1c), Op::Copy), ((1, 0x4a90), Op::Sound), ((3, 0x96c), Op::DomeLights)];

/// The A5 globals the engine keeps (reads are references, writes
/// commands): the actors and the captions (-0x326 .. -0x139), the
/// teleporters (-0x8dc .. -0x8a1).
fn volatile(off: i32) -> bool {
    (-0x326..-0x138).contains(&off) || (-0x8dc..-0x8a0).contains(&off)
}

const CODE: u32 = 0x10_0000;
const A5: u32 = 0x80_0000;
const STACK: u32 = 0x70_0000;
/// The return address of the movie routine: reaching it ends the run.
const DONE: u32 = 0x60_0000;
/// The three ports the movies draw in (the offscreen -0xd94, the buffer
/// -0xd88, the window -0xd34): stand-in GrafPorts here, with their
/// portRect (512 x 364) at +0x10; passed on as references to their
/// globals.
const PORTS: [i16; 3] = [-0xd94, -0xd88, -0xd34];
const PORT_BASE: u32 = 0x90_0000;

/// A value: a number, or a global read when the movie runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum V {
    Int(i64),
    Sym { addr: i16, size: u8, add: i64 },
}

impl V {
    fn int(self, at: u32) -> Result<i64, Error> {
        match self {
            V::Int(n) => Ok(n),
            V::Sym { addr, .. } => Err(Error::At(at, format!("needs the run-time value of {addr:#x}"))),
        }
    }

    fn add(self, k: i64) -> V {
        match self {
            V::Int(n) => V::Int(n + k),
            V::Sym { addr, size, add } => V::Sym { addr, size, add: add + k },
        }
    }

    fn val(self) -> Val {
        match self {
            V::Int(n) if (PORT_BASE as i64..PORT_BASE as i64 + 0x300).contains(&n) && n % 0x100 == 0 => {
                Val::Global { addr: PORTS[((n - PORT_BASE as i64) / 0x100) as usize], size: 4, add: 0 }
            }
            V::Int(n) => Val::Int(n as i32),
            V::Sym { addr, size, add } => Val::Global { addr, size, add: add as i32 },
        }
    }
}

/// Sign-extend `v` of `size` bytes.
fn sx(v: i64, size: u8) -> i64 {
    match size {
        1 => v as u8 as i8 as i64,
        2 => v as u16 as i16 as i64,
        _ => v as u32 as i32 as i64,
    }
}

struct Machine<'a> {
    code: &'a [u8],
    jump_table: Vec<(u16, u16)>,
    d: [V; 8],
    a: [V; 8],
    pc: u32,
    /// Bytes written (stack, A5 globals not kept by the engine)
    bytes: HashMap<u32, u8>,
    /// Values that are references, by address and size
    syms: HashMap<u32, (u8, V)>,
    /// N, Z, V, C of the last test
    flags: (bool, bool, bool, bool),
    /// Snapshots: a run-time value copied into a local (not an argument
    /// pushed) is kept by the engine in a slot of its own from -0x1000 on,
    /// by `set` when the copy is made, and read from there later (the
    /// ending saves actor 2's rect and puts it back after it moved)
    temps: HashMap<(u32, u8), i16>,
    next_temp: i16,
    out: Vec<Cmd>,
}

/// An operand.
#[derive(Clone, Copy, Debug)]
enum Ea {
    D(usize),
    A(usize),
    Mem(u32),
    Imm(i64),
}

impl<'a> Machine<'a> {
    fn new(code: &'a [u8], jump_table: Vec<(u16, u16)>) -> Machine<'a> {
        let mut m = Machine {
            code,
            jump_table,
            d: [V::Int(0); 8],
            a: [V::Int(0); 8],
            pc: 0,
            bytes: HashMap::new(),
            syms: HashMap::new(),
            flags: (false, false, false, false),
            temps: HashMap::new(),
            next_temp: -0x1000,
            out: Vec::new(),
        };
        m.a[5] = V::Int(A5 as i64);
        m.a[7] = V::Int(STACK as i64);
        for (k, g) in PORTS.into_iter().enumerate() {
            let port = PORT_BASE + 0x100 * k as u32;
            for (i, v) in [0, 0, 364, 512].into_iter().enumerate() {
                m.write(port + 0x10 + 2 * i as u32, 2, V::Int(v)).unwrap();
            }
            m.write((A5 as i64 + g as i64) as u32, 4, V::Int(port as i64)).unwrap();
        }
        m
    }

    fn word(&mut self) -> Result<u16, Error> {
        let o = self.pc.wrapping_sub(CODE) as usize;
        let w = self.code.get(o..o + 2).map(|_| be16(self.code, o)).ok_or_else(|| Error::At(self.pc, "past the end".into()))?;
        self.pc += 2;
        Ok(w)
    }

    fn a5_off(addr: u32) -> Option<i32> {
        let off = addr as i64 - A5 as i64;
        (-0x10000..0).contains(&off).then_some(off as i32)
    }

    fn read(&self, addr: u32, size: u8) -> V {
        if let Some(&(s, v)) = self.syms.get(&addr)
            && s == size
        {
            return v;
        }
        if let Some(off) = Self::a5_off(addr)
            && (volatile(off) || !(0..size as u32).all(|k| self.bytes.contains_key(&(addr + k))))
        {
            return V::Sym { addr: off as i16, size, add: 0 };
        }
        let mut v: i64 = 0;
        for k in 0..size as u32 {
            let b = match self.bytes.get(&(addr + k)) {
                Some(&b) => b,
                None => self.code.get((addr + k).wrapping_sub(CODE) as usize).copied().unwrap_or(0),
            };
            v = v << 8 | b as i64;
        }
        V::Int(sx(v, size))
    }

    fn write(&mut self, addr: u32, size: u8, v: V) -> Result<(), Error> {
        for k in 0..size as u32 {
            self.syms.remove(&(addr + k));
        }
        if let Some(off) = Self::a5_off(addr)
            && volatile(off)
        {
            let op = match size {
                1 => Op::Set1,
                2 => Op::Set2,
                _ => Op::Set4,
            };
            self.out.push(Cmd { op, args: vec![Arg::Var(off as i16), Arg::Val(v.val())] });
            return Ok(());
        }
        match v {
            V::Int(n) => {
                for k in 0..size as u32 {
                    self.bytes.insert(addr + k, (n >> (8 * (size as u32 - 1 - k))) as u8);
                }
            }
            V::Sym { .. } => {
                self.syms.insert(addr, (size, v));
            }
        }
        Ok(())
    }

    /// A move's write: a run-time value into memory other than a global
    /// the engine keeps is a snapshot (see `temps`).
    fn store(&mut self, addr: u32, size: u8, v: V) -> Result<(), Error> {
        let kept = Self::a5_off(addr).is_some_and(volatile);
        if let (V::Sym { .. }, false) = (v, kept) {
            let t = match self.temps.get(&(addr, size)) {
                Some(&t) => t,
                None => {
                    let t = self.next_temp;
                    self.next_temp += 4;
                    self.temps.insert((addr, size), t);
                    t
                }
            };
            let op = match size {
                1 => Op::Set1,
                2 => Op::Set2,
                _ => Op::Set4,
            };
            self.out.push(Cmd { op, args: vec![Arg::Var(t), Arg::Val(v.val())] });
            return self.write(addr, size, V::Sym { addr: t, size, add: 0 });
        }
        self.write(addr, size, v)
    }

    fn areg(&self, n: usize) -> Result<u32, Error> {
        Ok(self.a[n].int(self.pc)? as u32)
    }

    fn push(&mut self, size: u8, v: V) -> Result<(), Error> {
        // a byte goes on the stack as a word, the value in its high half
        let (n, v) = if size == 1 { (2, v) } else { (size as u32, v) };
        let sp = self.areg(7)? - n;
        self.a[7] = V::Int(sp as i64);
        if size == 1 {
            self.write(sp, 1, v)?;
            self.write(sp + 1, 1, V::Int(0))
        } else {
            self.write(sp, size, v)
        }
    }

    /// The effective address of mode/register (with extension words).
    fn ea(&mut self, mode: u16, reg: u16, size: u8) -> Result<Ea, Error> {
        let r = reg as usize;
        Ok(match mode {
            0 => Ea::D(r),
            1 => Ea::A(r),
            2 => Ea::Mem(self.areg(r)?),
            3 => {
                let a = self.areg(r)?;
                let step = if size == 1 && r == 7 { 2 } else { size as u32 };
                self.a[r] = V::Int((a + step) as i64);
                Ea::Mem(a)
            }
            4 => {
                let step = if size == 1 && r == 7 { 2 } else { size as u32 };
                let a = self.areg(r)? - step;
                self.a[r] = V::Int(a as i64);
                Ea::Mem(a)
            }
            5 => {
                let d = self.word()? as i16 as i64;
                Ea::Mem((self.areg(r)? as i64 + d) as u32)
            }
            6 => {
                let base = self.areg(r)? as i64;
                Ea::Mem((base + self.index()?) as u32)
            }
            7 => match reg {
                0 => Ea::Mem(self.word()? as i16 as i32 as u32),
                2 => {
                    let at = self.pc as i64;
                    let d = self.word()? as i16 as i64;
                    Ea::Mem((at + d) as u32)
                }
                3 => {
                    let at = self.pc as i64;
                    Ea::Mem((at + self.index()?) as u32)
                }
                4 => {
                    let v = if size == 4 {
                        let hi = self.word()? as i64;
                        (hi << 16 | self.word()? as i64) as u32 as i32 as i64
                    } else {
                        sx(self.word()? as i64, size)
                    };
                    Ea::Imm(v)
                }
                _ => return Err(Error::At(self.pc, format!("addressing mode 7/{reg}"))),
            },
            _ => unreachable!(),
        })
    }

    /// A brief extension word: d8 + Xn (word or long).
    fn index(&mut self) -> Result<i64, Error> {
        let ext = self.word()?;
        let r = (ext >> 12 & 7) as usize;
        let x = if ext & 0x8000 != 0 { self.a[r] } else { self.d[r] }.int(self.pc)?;
        let x = if ext & 0x0800 != 0 { sx(x, 4) } else { sx(x, 2) };
        Ok(ext as u8 as i8 as i64 + x)
    }

    fn get(&mut self, ea: Ea, size: u8) -> V {
        match ea {
            Ea::D(r) => match self.d[r] {
                V::Int(n) => V::Int(sx(n, size)),
                s => s,
            },
            Ea::A(r) => self.a[r],
            Ea::Mem(a) => self.read(a, size),
            Ea::Imm(v) => V::Int(v),
        }
    }

    fn put(&mut self, ea: Ea, size: u8, v: V) -> Result<(), Error> {
        match ea {
            Ea::D(r) => {
                self.d[r] = match (self.d[r], v) {
                    (V::Int(old), V::Int(n)) if size < 4 => {
                        let mask = (1i64 << (8 * size)) - 1;
                        V::Int(sx((old & !mask) | (n & mask), 4))
                    }
                    _ => v,
                };
                Ok(())
            }
            Ea::A(r) => {
                self.a[r] = v;
                Ok(())
            }
            Ea::Mem(a) => self.write(a, size, v),
            Ea::Imm(_) => Err(Error::At(self.pc, "write to an immediate".into())),
        }
    }

    fn test(&mut self, v: V, size: u8) {
        if let V::Int(n) = v {
            let n = sx(n, size);
            self.flags = (n < 0, n == 0, false, false);
        }
    }

    /// Flags of `a - b` (cmp, sub).
    fn compare(&mut self, a: i64, b: i64, size: u8) {
        let bits = 8 * size as u32;
        let mask = if bits == 32 { 0xffff_ffffi64 } else { (1i64 << bits) - 1 };
        let r = sx(a - b, size);
        let (ua, ub) = (a & mask, b & mask);
        let overflow = (sx(a, size) - sx(b, size)) != r;
        self.flags = (r < 0, r == 0, overflow, ub > ua);
    }

    fn cond(&self, c: u16) -> bool {
        let (n, z, v, cf) = self.flags;
        match c {
            0 => true,
            1 => false,
            2 => !cf && !z,
            3 => cf || z,
            4 => !cf,
            5 => cf,
            6 => !z,
            7 => z,
            8 => !v,
            9 => v,
            10 => !n,
            11 => n,
            12 => n == v,
            13 => n != v,
            14 => !z && n == v,
            _ => z || n != v,
        }
    }

    /// A Pascal string at `addr`.
    fn pstring(&self, addr: u32) -> Result<String, Error> {
        let n = self.read(addr, 1).int(addr)? as u8;
        let bytes: Vec<u8> = (0..n as u32).map(|k| self.read(addr + 1 + k, 1).int(addr).map(|b| b as u8)).collect::<Result<_, _>>()?;
        Ok(crate::text::mac_roman(&bytes))
    }

    fn rect_at(&self, addr: u32) -> Arg {
        Arg::Rect([0, 2, 4, 6].map(|k| self.read(addr + k, 2).val()))
    }

    fn var(addr: u32) -> Result<Arg, Error> {
        Self::a5_off(addr).map(|o| Arg::Var(o as i16)).ok_or_else(|| Error::Bad(format!("a VAR argument not in the globals: {addr:#x}")))
    }

    /// The arguments of a primitive on the stack (`sizes` in call order:
    /// 's' string pointer, 'r' rect pointer, 'v' VAR pointer, 'b' byte,
    /// 'w' word, 'l' long), popped. Returns them in call order.
    fn args(&mut self, sizes: &str) -> Result<Vec<Arg>, Error> {
        let mut sp = self.areg(7)?;
        let mut out = Vec::new();
        for k in sizes.chars().rev() {
            let a = match k {
                'w' => Arg::Val(self.read(sp, 2).val()),
                'b' => Arg::Val(self.read(sp, 1).val()),
                'l' => Arg::Val(self.read(sp, 4).val()),
                's' => Arg::Str(self.pstring(self.read(sp, 4).int(sp)? as u32)?),
                'r' => self.rect_at(self.read(sp, 4).int(sp)? as u32),
                'v' => Self::var(self.read(sp, 4).int(sp)? as u32)?,
                _ => unreachable!(),
            };
            out.push(a);
            sp += if matches!(k, 'w' | 'b') { 2 } else { 4 };
        }
        self.a[7] = V::Int(sp as i64);
        out.reverse();
        Ok(out)
    }

    fn emit(&mut self, op: Op) -> Result<(), Error> {
        let sizes = match op {
            Op::Reset | Op::EraseCaption | Op::HideCursor => "",
            Op::Wait | Op::DomeLights => "w",
            Op::Actor => "wwwwwwwwwwwwwwwwwwwwwwwwwwwwwb",
            Op::Play | Op::Sound => "ww",
            Op::Caption => "sswwwwwl",
            Op::Stamp => "wwwwwwlllbv",
            Op::Copy => "vvrr",
            Op::FadeOut | Op::FadeIn => "wb",
            Op::SetPort | Op::ForeColor => "l",
            Op::FillRect => "rv",
            Op::FrameRect => "r",
            Op::Set1 | Op::Set2 | Op::Set4 => unreachable!(),
        };
        let args = self.args(sizes)?;
        self.out.push(Cmd { op, args });
        Ok(())
    }

    /// A Toolbox trap (A-line word).
    fn trap(&mut self, w: u16) -> Result<(), Error> {
        match w {
            // SetRect(VAR r, left, top, right, bottom)
            0xa8a7 => {
                let sp = self.areg(7)?;
                let (bottom, right, top, left) = (self.read(sp, 2), self.read(sp + 2, 2), self.read(sp + 4, 2), self.read(sp + 6, 2));
                let r = self.read(sp + 8, 4).int(sp)? as u32;
                self.a[7] = V::Int((sp + 12) as i64);
                for (k, v) in [top, left, bottom, right].into_iter().enumerate() {
                    self.write(r + 2 * k as u32, 2, v)?;
                }
                Ok(())
            }
            0xa873 => self.emit(Op::SetPort),
            0xa862 => self.emit(Op::ForeColor),
            0xa8a5 => self.emit(Op::FillRect),
            0xa8a1 => self.emit(Op::FrameRect),
            0xa852 => self.emit(Op::HideCursor),
            _ => Err(Error::At(self.pc - 2, format!("trap {w:04x}"))),
        }
    }

    /// `jsr` to `target` (a CODE 4 offset) or through the jump table.
    fn call(&mut self, target: Option<u32>, a5_offset: Option<i16>, ret: u32) -> Result<(), Error> {
        if let Some(t) = target {
            if let Some(&(_, op)) = PRIMITIVES.iter().find(|(a, _)| *a == t) {
                return self.emit(op);
            }
            self.push(4, V::Int(ret as i64))?;
            self.pc = CODE + t;
            return Ok(());
        }
        let off = a5_offset.unwrap();
        let k = (off as i32 - 34) / 8;
        let entry = self.jump_table.get(k as usize).copied().ok_or_else(|| Error::At(ret, format!("jump table entry {k}")))?;
        let op = JUMP_TABLE.iter().find(|(e, _)| *e == entry).map(|&(_, op)| op).ok_or_else(|| Error::At(ret, format!("call of CODE {} {:#x}", entry.0, entry.1)))?;
        self.emit(op)
    }

    fn step(&mut self) -> Result<(), Error> {
        let at = self.pc;
        let w = self.word()?;
        let (mode, reg) = (w >> 3 & 7, w & 7);
        let bad = || Error::At(at, format!("instruction {w:04x}"));
        match w {
            _ if w & 0xf000 == 0xa000 => return self.trap(w),
            0x4e75 => {
                let sp = self.areg(7)?;
                self.pc = self.read(sp, 4).int(at)? as u32;
                self.a[7] = V::Int((sp + 4) as i64);
            }
            _ if w & 0xfff8 == 0x4e50 => {
                // link An,#d
                let d = self.word()? as i16 as i64;
                self.push(4, self.a[reg as usize])?;
                self.a[reg as usize] = self.a[7];
                self.a[7] = V::Int(self.areg(7)? as i64 + d);
            }
            _ if w & 0xfff8 == 0x4e58 => {
                // unlk An
                self.a[7] = self.a[reg as usize];
                let sp = self.areg(7)?;
                self.a[reg as usize] = self.read(sp, 4);
                self.a[7] = V::Int((sp + 4) as i64);
            }
            _ if w & 0xffc0 == 0x4e80 || w & 0xffc0 == 0x4ec0 => {
                // jsr / jmp <ea>
                let jsr = w & 0xffc0 == 0x4e80;
                let (target, a5) = match (mode, reg) {
                    (7, 2) => {
                        let base = self.pc;
                        let d = self.word()? as i16 as i64;
                        (Some((base as i64 + d) as u32), None)
                    }
                    (5, 5) => (None, Some(self.word()? as i16)),
                    (7, 3) => {
                        let base = self.pc as i64;
                        (Some((base + self.index()?) as u32), None)
                    }
                    (2, r) => (Some(self.areg(r as usize)?), None),
                    _ => return Err(bad()),
                };
                if jsr {
                    let ret = self.pc;
                    self.call(target.map(|t| t.wrapping_sub(CODE)), a5, ret)?;
                } else {
                    self.pc = target.ok_or_else(bad)?;
                }
            }
            _ if w & 0xffc0 == 0x4840 && mode != 0 => {
                // pea
                let Ea::Mem(a) = self.ea(mode, reg, 4)? else { return Err(bad()) };
                self.push(4, V::Int(a as i64))?;
            }
            _ if w & 0xf1c0 == 0x41c0 => {
                // lea <ea>,An
                let Ea::Mem(a) = self.ea(mode, reg, 4)? else { return Err(bad()) };
                self.a[(w >> 9 & 7) as usize] = V::Int(a as i64);
            }
            _ if w & 0xfb80 == 0x4880 && mode != 0 => {
                // movem: registers saved and restored (their values are not
                // used across calls here); only the stack pointer moves
                let mask = self.word()?;
                let n = mask.count_ones();
                let size = if w & 0x40 != 0 { 4 } else { 2 };
                let to_mem = w & 0x0400 == 0;
                match (to_mem, mode) {
                    (true, 4) => self.a[reg as usize] = V::Int((self.areg(reg as usize)? - n * size) as i64),
                    (false, 3) => self.a[reg as usize] = V::Int((self.areg(reg as usize)? + n * size) as i64),
                    _ => return Err(bad()),
                }
            }
            _ if w & 0xf100 == 0x7000 => {
                // moveq
                self.d[(w >> 9 & 7) as usize] = V::Int(w as u8 as i8 as i64);
                self.test(V::Int(w as u8 as i8 as i64), 4);
            }
            _ if w & 0xc000 == 0 && w & 0x3000 != 0 => {
                // move / movea
                let size = match w >> 12 & 3 {
                    1 => 1,
                    3 => 2,
                    _ => 4,
                };
                let src = self.ea(mode, reg, size)?;
                let v = self.get(src, size);
                let (dm, dr) = (w >> 6 & 7, w >> 9 & 7);
                let dst = self.ea(dm, dr, size)?;
                if dm == 1 {
                    self.put(dst, 4, v)?;
                } else {
                    self.test(v, size);
                    match dst {
                        // not a push: a copy into memory
                        Ea::Mem(a) if !(dm == 4 && dr == 7) => self.store(a, size, v)?,
                        _ => self.put(dst, size, v)?,
                    }
                }
            }
            _ if w & 0xff00 == 0x4200 => {
                // clr
                let size = [1u8, 2, 4][(w >> 6 & 3) as usize];
                let dst = self.ea(mode, reg, size)?;
                self.put(dst, size, V::Int(0))?;
                self.flags = (false, true, false, false);
            }
            _ if w & 0xff00 == 0x4a00 => {
                // tst
                let size = [1u8, 2, 4][(w >> 6 & 3) as usize];
                let src = self.ea(mode, reg, size)?;
                let v = self.get(src, size);
                v.int(at)?;
                self.test(v, size);
            }
            _ if w & 0xf000 == 0x5000 && w & 0xc0 != 0xc0 => {
                // addq / subq
                let size = [1u8, 2, 4][(w >> 6 & 3) as usize];
                let q = match w >> 9 & 7 {
                    0 => 8,
                    n => n as i64,
                };
                let q = if w & 0x0100 != 0 { -q } else { q };
                let ea = self.ea(mode, reg, size)?;
                let v = self.get(ea, size);
                if mode == 1 {
                    self.put(ea, 4, v.add(q))?;
                } else {
                    if let V::Int(n) = v {
                        self.compare(n, -q, size);
                    }
                    self.put(ea, size, v.add(q))?;
                }
            }
            _ if matches!(w >> 8, 0x04 | 0x06 | 0x0c) && w >> 6 & 3 != 3 => {
                // subi / addi / cmpi
                let kind = w >> 8;
                let size = [1u8, 2, 4][(w >> 6 & 3) as usize];
                let imm = match self.ea(7, 4, size)? {
                    Ea::Imm(v) => v,
                    _ => unreachable!(),
                };
                let ea = self.ea(mode, reg, size)?;
                let v = self.get(ea, size);
                match kind {
                    0x0c => {
                        let n = v.int(at)?;
                        self.compare(n, imm, size);
                    }
                    0x06 => self.put(ea, size, v.add(imm))?,
                    _ => self.put(ea, size, v.add(-imm))?,
                }
            }
            _ if w & 0xf000 == 0xd000 || w & 0xf000 == 0x9000 || w & 0xf000 == 0xb000 => {
                // add / sub / cmp <ea>,Dn (word, long)
                let opmode = w >> 6 & 7;
                let size = match opmode {
                    0 => 1,
                    1 => 2,
                    2 => 4,
                    _ => return Err(bad()),
                };
                let dn = (w >> 9 & 7) as usize;
                let src = self.ea(mode, reg, size)?;
                let s = self.get(src, size);
                let d = self.d[dn];
                match w >> 12 {
                    0xb => {
                        let (a, b) = (d.int(at)?, s.int(at)?);
                        self.compare(sx(a, size), b, size);
                    }
                    0xd => {
                        let r = match (d, s) {
                            (V::Int(a), V::Int(b)) => V::Int(a + b),
                            (sym, V::Int(b)) | (V::Int(b), sym) => sym.add(b),
                            _ => return Err(Error::At(at, "adding two run-time values".into())),
                        };
                        self.put(Ea::D(dn), size, r)?;
                    }
                    _ => {
                        let r = match (d, s) {
                            (V::Int(a), V::Int(b)) => V::Int(a - b),
                            (sym, V::Int(b)) => sym.add(-b),
                            _ => return Err(Error::At(at, "subtracting a run-time value".into())),
                        };
                        if let (V::Int(a), V::Int(b)) = (d, s) {
                            self.compare(sx(a, size), b, size);
                        }
                        self.put(Ea::D(dn), size, r)?;
                    }
                }
            }
            _ if w & 0xf1c0 == 0xc1c0 => {
                // muls.w <ea>,Dn
                let src = self.ea(mode, reg, 2)?;
                let s = self.get(src, 2).int(at)?;
                let dn = (w >> 9 & 7) as usize;
                let d = sx(self.d[dn].int(at)?, 2);
                self.d[dn] = V::Int(sx(s * d, 4));
            }
            _ if w & 0xf1f8 == 0xe140 => {
                // asl.w #q,Dn
                let q = match w >> 9 & 7 {
                    0 => 8,
                    n => n,
                };
                let n = self.d[reg as usize].int(at)?;
                self.put(Ea::D(reg as usize), 2, V::Int(n << q))?;
            }
            _ if w & 0xf000 == 0x6000 => {
                // bra / bsr / bcc
                let base = self.pc;
                let d8 = w as u8 as i8 as i64;
                let d = if d8 == 0 { self.word()? as i16 as i64 } else { d8 };
                let target = (base as i64 + d) as u32;
                let c = w >> 8 & 15;
                if c == 1 {
                    return Err(bad());
                }
                if self.cond(c) {
                    self.pc = target;
                }
            }
            _ if w & 0xf0f8 == 0x50c8 => {
                // dbcc Dn
                let base = self.pc;
                let d = self.word()? as i16 as i64;
                if !self.cond(w >> 8 & 15) {
                    let n = sx(self.d[reg as usize].int(at)?, 2) - 1;
                    self.put(Ea::D(reg as usize), 2, V::Int(n))?;
                    if n != -1 {
                        self.pc = (base as i64 + d) as u32;
                    }
                }
            }
            _ if w == 0x4e71 => {}
            _ => return Err(bad()),
        }
        Ok(())
    }

    fn run(&mut self, start: u32) -> Result<(), Error> {
        self.push(4, V::Int(DONE as i64))?;
        self.pc = CODE + start;
        let mut steps = 0u32;
        while self.pc != DONE {
            self.step()?;
            steps += 1;
            if steps > 2_000_000 {
                return Err(Error::At(self.pc, "runs forever".into()));
            }
        }
        Ok(())
    }
}

/// The scripts of the six movies. `code` is CODE 4 without its header,
/// `code0` the jump table resource CODE 0.
pub fn extract(code: &[u8], code0: &[u8]) -> Result<Vec<Script>, Error> {
    let n = crate::bytes::be32(code0, 8) as usize / 8;
    let jump_table: Vec<(u16, u16)> = (0..n).map(|k| (be16(code0, 16 + 8 * k + 4), be16(code0, 16 + 8 * k))).collect();
    let mut out = Vec::new();
    for (name, at) in MOVIES {
        let mut m = Machine::new(code, jump_table.clone());
        m.run(at)?;
        out.push(Script { name: name.to_string(), cmds: m.out });
    }
    Ok(out)
}
