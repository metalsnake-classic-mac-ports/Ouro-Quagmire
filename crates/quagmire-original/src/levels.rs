//! The level scripts in CODE 5 (seg5:0, THINK Pascal).
//!
//! seg5:0(VAR set) switches over the level number `-0xc7c` twice: per world
//! it sets `-0xc7a` (pattern), `set^` (PICT id of the platform set) and
//! `-0x650` (frame colour); per level it copies the name into `-0x750`
//! and calls the builder routines with constant arguments. This module
//! reads those cases without running them: a small interpreter for exactly
//! the instruction forms they use. Anything else is an error naming its
//! address, so nothing is skipped unnoticed.

use quagmire_core::level::{Builder, Call, Script, Step, Title, World};

use crate::bytes::{be16, be32};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("CODE 5: unexpected code at {0:#x}: {1:04x}")]
    Unexpected(usize, u16),
    #[error("CODE 5: {0}")]
    Bad(&'static str),
}

const LEVEL: i16 = -0xc7c;
const PATTERN: i16 = -0xc7a;
const FRAME_COLOR: i16 = -0x650;
const NAME: i16 = -0x750;

fn s16(c: &[u8], o: usize) -> i16 {
    be16(c, o) as i16
}

fn get16(c: &[u8], o: usize) -> Result<u16, Error> {
    crate::bytes::try_be16(c, o).ok_or(Error::Bad("code ends early"))
}

/// A `subq.w #1,d0; cmpi.w #n,d0; bcc.b default; add.w d0,d0;
/// move.w table(pc,d0.w),d0; jmp table(pc,d0.w)` switch at `at`:
/// (default address, case addresses for values 1..n).
fn switch(c: &[u8], at: usize) -> Result<(usize, Vec<usize>), Error> {
    let expect = |o: usize, w: u16| -> Result<(), Error> {
        if get16(c, o)? == w { Ok(()) } else { Err(Error::Unexpected(o, be16(c, o))) }
    };
    expect(at, 0x5340)?;
    expect(at + 2, 0x0c40)?;
    let n = be16(c, at + 4) as usize;
    if c[at + 6] != 0x64 {
        return Err(Error::Unexpected(at + 6, be16(c, at + 6)));
    }
    let default = at + 8 + c[at + 7] as i8 as isize as usize;
    expect(at + 8, 0xd040)?;
    expect(at + 10, 0x303b)?;
    expect(at + 12, 0x0006)?;
    expect(at + 14, 0x4efb)?;
    expect(at + 16, 0x0002)?;
    let table = at + 18;
    let cases = (0..n).map(|k| (table as isize + s16(c, table + 2 * k) as isize) as usize).collect();
    Ok((default, cases))
}

/// `move.w -$c7c(a5),d0; bra.w switch` at `at`: the switch's address.
fn level_dispatch(c: &[u8], at: usize) -> Result<usize, Error> {
    if get16(c, at)? != 0x302d || s16(c, at + 2) != LEVEL || be16(c, at + 4) != 0x6000 {
        return Err(Error::Unexpected(at, be16(c, at)));
    }
    Ok((at as isize + 6 + s16(c, at + 6) as isize) as usize)
}

/// One world case: moves of constants into the pattern, `set^` and the
/// frame colour, then a `bra.w` to the end.
fn world(c: &[u8], mut at: usize) -> Result<World, Error> {
    let mut w = World::default();
    let mut d0 = 0i32;
    loop {
        let op = get16(c, at)?;
        match op {
            0x3b7c if s16(c, at + 4) == PATTERN => {
                w.pattern = s16(c, at + 2);
                at += 6;
            }
            0x38bc => {
                w.set = s16(c, at + 2);
                at += 4;
            }
            0x2b7c if s16(c, at + 6) == FRAME_COLOR => {
                w.frame_color = be32(c, at + 2) as i32;
                at += 8;
            }
            0x7000..=0x70ff => {
                d0 = (op & 0xff) as u8 as i8 as i32;
                at += 2;
            }
            0x2b40 if s16(c, at + 2) == FRAME_COLOR => {
                w.frame_color = d0;
                at += 4;
            }
            0x6000..=0x60ff => return Ok(w),
            _ => return Err(Error::Unexpected(at, op)),
        }
    }
}

/// What a level case does: its name and its steps.
struct Case {
    name: String,
    steps: Vec<Step>,
}

/// Interpret straight-line level code from `at` until a `bra` (returns its
/// target) or `stop`.
fn steps(c: &[u8], mut at: usize, stop: Option<usize>, exit: usize, name: &mut Option<String>) -> Result<(Vec<Step>, usize), Error> {
    let mut out = Vec::new();
    let mut stack: Vec<i16> = Vec::new();
    let mut name_src: Option<usize> = None;
    let mut copied = 0usize;
    loop {
        if Some(at) == stop {
            return Ok((out, at));
        }
        let op = get16(c, at)?;
        match op {
            0x3f3c => {
                stack.push(s16(c, at + 2));
                at += 4;
            }
            0x4267 => {
                stack.push(0);
                at += 2;
            }
            0x1f3c => {
                stack.push((c[at + 3]) as i8 as i16);
                at += 4;
            }
            0x4227 => {
                stack.push(0);
                at += 2;
            }
            0x41fa => {
                name_src = Some((at as isize + 2 + s16(c, at + 2) as isize) as usize);
                at += 4;
            }
            0x43ed if s16(c, at + 2) == NAME => at += 4,
            // moveq #n,d0; move.l (a0)+,(a1)+; dbra d0,*-2: copies 4 (n + 1) bytes
            0x7000..=0x70ff if be16(c, at + 2) == 0x22d8 && be16(c, at + 4) == 0x51c8 && be16(c, at + 6) == 0xfffc => {
                copied += 4 * ((op & 0xff) as usize + 1);
                if let Some(src) = name_src {
                    let len = (c[src] as usize).min(copied.saturating_sub(1));
                    *name = Some(crate::text::mac_roman(&c[src + 1..src + 1 + len]));
                }
                at += 8;
            }
            0x22d8 | 0x32d8 | 0x12d8 => {
                copied += match op {
                    0x22d8 => 4,
                    0x32d8 => 2,
                    _ => 1,
                };
                if let Some(src) = name_src {
                    let len = (c[src] as usize).min(copied.saturating_sub(1));
                    *name = Some(crate::text::mac_roman(&c[src + 1..src + 1 + len]));
                }
                at += 2;
            }
            0x4eba => {
                let target = (at as isize + 2 + s16(c, at + 2) as isize) as usize;
                let b = Builder::from_address(Title::Quagmire, target as u16).ok_or(Error::Unexpected(at, op))?;
                let n = b.arity(Title::Quagmire);
                if stack.len() < n {
                    return Err(Error::Bad("builder call with too few arguments"));
                }
                let args = stack.split_off(stack.len() - n);
                out.push(Step::Call(Call { builder: b, args }));
                at += 4;
            }
            // subq.w #2,a7; move.w #n,-(a7); jsr $242(a5) (rand); cmpi.w #v,(a7)+; bne.b else
            0x554f => {
                if be16(c, at + 2) != 0x3f3c || be16(c, at + 6) != 0x4ead || be16(c, at + 8) != 0x0242 || be16(c, at + 10) != 0x0c5f || c[at + 14] != 0x66 {
                    return Err(Error::Unexpected(at, op));
                }
                let n = s16(c, at + 4);
                let value = s16(c, at + 12);
                let else_at = at + 16 + c[at + 15] as i8 as isize as usize;
                let (then, join) = steps(c, at + 16, None, exit, name)?;
                let (otherwise, end) = steps(c, else_at, Some(join), exit, name)?;
                out.push(Step::Random { n, value, then, otherwise });
                if end != join || join == exit {
                    return Ok((out, end));
                }
                at = join;
            }
            0x6000 => return Ok((out, (at as isize + 2 + s16(c, at + 2) as isize) as usize)),
            0x6000..=0x60ff => return Ok((out, (at as isize + 2 + (op & 0xff) as u8 as i8 as isize) as usize)),
            _ => return Err(Error::Unexpected(at, op)),
        }
        if !stack.is_empty() && stack.len() > 16 {
            return Err(Error::Bad("argument stack grows without a call"));
        }
    }
}

fn level_case(c: &[u8], at: usize, end: usize) -> Result<Case, Error> {
    let mut name = None;
    let (steps, exit) = steps(c, at, None, end, &mut name)?;
    if exit != end {
        return Err(Error::Bad("a level case does not end at the common exit"));
    }
    Ok(Case { name: name.unwrap_or_default(), steps })
}

/// Read all level scripts out of CODE 5 (without its 4-byte header).
pub fn extract(code5: &[u8]) -> Result<Vec<Script>, Error> {
    let c = code5;
    // seg5:0: link a6,#0; move.l a4,-(a7); movea.l 8(a6),a4; then the first dispatch
    if get16(c, 0)? != 0x4e56 || be16(c, 4) != 0x2f0c || be16(c, 6) != 0x286e {
        return Err(Error::Unexpected(0, be16(c, 0)));
    }
    let (world_end, worlds) = switch(c, level_dispatch(c, 10)?)?;
    let (end, levels) = switch(c, level_dispatch(c, world_end)?)?;
    let mut out = Vec::new();
    for (k, &at) in levels.iter().enumerate() {
        let number = k as i16 + 1;
        let world = match worlds.get(k) {
            Some(&w) if w != world_end => world(c, w)?,
            _ => World::default(),
        };
        let case = if at == end { Case { name: String::new(), steps: Vec::new() } } else { level_case(c, at, end)? };
        out.push(Script { number, name: case.name, world, steps: case.steps });
    }
    Ok(out)
}
