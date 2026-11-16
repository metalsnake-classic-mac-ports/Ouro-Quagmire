//! Sammy the Cyclebot's level scripts (CODE 4 and 5, THINK Pascal).
//!
//! As in Quagmire a level is code (NOTES-Sammy.md, "Levels"): CODE 4
//! 0x2d9c switches over the level number `-0x1648` for the world, then
//! for the level - 1-25 in its own switch, 26-50 in CODE 5 0x3258, 51-75
//! in CODE 4 0x0, 76-110 in CODE 5 0x0 - and ends every level with four
//! calls for the screen's edges. A case copies the name and calls the
//! builders in CODE 5 (through the jump table from CODE 4). A few cases
//! also loop and compute arguments from the lock's combination; they
//! become the script's `For`, `IfEqual`, `Set`, `Build`, `RemoveEnemy`
//! and `ClearCombination` steps. This module reads the cases without running them: exactly the
//! instruction forms they use, anything else is an error naming its
//! address.

use quagmire_core::level::{Builder, Call, Script, Step, Title, Value, World};

use crate::bytes::{be16, be32};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Sammy CODE {0}: unexpected code at {1:#x}: {2:04x}")]
    Unexpected(u8, usize, u16),
    #[error("Sammy levels: {0}")]
    Bad(&'static str),
}

const LEVEL: i16 = -0x1648;
const SCENERY: i16 = -0x1644;
const PATTERN: i16 = -0x1646;
const FRAME_COLOR: i16 = -0x6be;
const NAME: i16 = -0x7be;
/// The combination's entry 0 (`-0x1618 + 2 i` is entry i).
const COMBINATION: i16 = -0x1618;
/// The for loops' limit, a local of the level routines.
const LIMIT: i16 = -0x1a;
/// A global one case keeps a combination entry in: script variable 8.
const KEPT: i16 = -0x5ca;
const KEPT_VARIABLE: u8 = 8;
/// `rand`'s jump table offset (CODE 1 0x5f56).
const RAND_ENTRY: u16 = 0x02ca;
/// The level routines.
const MAIN: usize = 0x2d9c;

/// One CODE segment (without its 4-byte header).
#[derive(Clone, Copy)]
struct Segment<'a> {
    number: u8,
    code: &'a [u8],
}

impl Segment<'_> {
    fn word(&self, at: usize) -> Result<u16, Error> {
        crate::bytes::try_be16(self.code, at).ok_or(Error::Bad("code ends early"))
    }

    fn signed(&self, at: usize) -> Result<i16, Error> {
        Ok(self.word(at)? as i16)
    }

    fn unexpected(&self, at: usize) -> Error {
        Error::Unexpected(self.number, at, self.word(at).unwrap_or(0))
    }

    /// Fails unless the words at `at` are `words`.
    fn expect(&self, at: usize, words: &[u16]) -> Result<(), Error> {
        for (k, &w) in words.iter().enumerate() {
            if self.word(at + 2 * k)? != w {
                return Err(self.unexpected(at + 2 * k));
            }
        }
        Ok(())
    }

    /// The target of a pc-relative word displacement at `at`.
    fn relative(&self, at: usize) -> Result<usize, Error> {
        Ok((at as isize + self.signed(at)? as isize) as usize)
    }
}

/// The application's code the levels are in.
struct Code<'a> {
    jump_table: &'a [u8],
    segment4: Segment<'a>,
    segment5: Segment<'a>,
}

impl Code<'_> {
    /// (segment, offset) of the jump table entry `jsr offset(a5)` calls:
    /// entry k is at A5 + 32 + 8 k, called at its second word.
    fn entry(&self, a5_offset: u16) -> Result<(u8, usize), Error> {
        let k = (a5_offset as usize).checked_sub(34).ok_or(Error::Bad("jump table offset"))? / 8;
        let at = 16 + 8 * k;
        if at + 8 > self.jump_table.len() {
            return Err(Error::Bad("jump table offset past its end"));
        }
        Ok((be16(self.jump_table, at + 4) as u8, be16(self.jump_table, at) as usize))
    }
}

/// A switch `subq.w #1,d0` or `addi.w #-first,d0`; `cmpi.w #n,d0; bcc
/// default; add.w d0,d0; move.w table(pc,d0.w),d0; jmp table(pc,d0.w)`:
/// (the first value, the default's address, the cases' addresses).
fn switch(s: Segment, mut at: usize) -> Result<(i16, usize, Vec<usize>), Error> {
    let first = match s.word(at)? {
        0x5340 => {
            at += 2;
            1
        }
        0x0640 => {
            let first = -s.signed(at + 2)?;
            at += 4;
            first
        }
        _ => return Err(s.unexpected(at)),
    };
    s.expect(at, &[0x0c40])?;
    let count = s.word(at + 2)? as usize;
    at += 4;
    let default = match s.word(at)? {
        0x6400 => {
            let target = s.relative(at + 2)?;
            at += 4;
            target
        }
        w if w >> 8 == 0x64 => {
            at += 2;
            (at as isize + (w & 0xff) as u8 as i8 as isize) as usize
        }
        _ => return Err(s.unexpected(at)),
    };
    s.expect(at, &[0xd040, 0x303b, 0x0006, 0x4efb, 0x0002])?;
    let table = at + 10;
    let cases = (0..count).map(|k| Ok((table as isize + s.signed(table + 2 * k)? as isize) as usize)).collect::<Result<_, Error>>()?;
    Ok((first, default, cases))
}

/// One world case: constants into the scenery, the pattern, the set
/// (through the VAR argument in a4) and the name box's colour, then a `bra`.
fn world(s: Segment, mut at: usize) -> Result<World, Error> {
    let mut w = World::default();
    let mut d0 = 0i32;
    loop {
        let op = s.word(at)?;
        match op {
            0x3b7c if s.signed(at + 4)? == SCENERY => {
                w.scenery = s.signed(at + 2)?;
                at += 6;
            }
            0x3b7c if s.signed(at + 4)? == PATTERN => {
                w.pattern = s.signed(at + 2)?;
                at += 6;
            }
            0x38bc => {
                w.set = s.signed(at + 2)?;
                at += 4;
            }
            0x2b7c if s.signed(at + 6)? == FRAME_COLOR => {
                w.frame_color = be32(s.code, at + 2) as i32;
                at += 8;
            }
            0x7000..=0x70ff => {
                d0 = (op & 0xff) as u8 as i8 as i32;
                at += 2;
            }
            0x2b40 if s.signed(at + 2)? == FRAME_COLOR => {
                w.frame_color = d0;
                at += 4;
            }
            0x6000..=0x60ff => return Ok(w),
            _ => return Err(s.unexpected(at)),
        }
    }
}

/// How a run of steps ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum End {
    /// At the address asked for.
    Reached(usize),
    /// With a branch to this address.
    Branch(usize),
    /// At the routine's end (`movem.l (a7)+, …`).
    Return,
}

fn constant(n: i16) -> Value {
    Value::Const(n)
}

fn sum(a: Value, b: i16) -> Value {
    Value::Sum(Box::new(a), Box::new(constant(b)))
}

/// The combination entry a global's A5 offset is.
fn combination_entry(a5_offset: i16) -> Option<Value> {
    let entry = (a5_offset - COMBINATION) / 2;
    ((1..=8).contains(&entry) && (a5_offset - COMBINATION) % 2 == 0).then(|| Value::Combination(Box::new(constant(entry))))
}

/// Reads the cases' code.
struct Reader<'a> {
    code: &'a Code<'a>,
    /// The level's name, once a case copied it.
    name: Option<String>,
}

impl Reader<'_> {
    /// The steps of the straight code from `at` up to `stop`, a branch or
    /// the routine's end. `exit` is where the routine's cases all end.
    fn steps(&mut self, s: Segment, mut at: usize, stop: Option<usize>, exit: usize) -> Result<(Vec<Step>, End), Error> {
        let mut out: Vec<Step> = Vec::new();
        // where each step of `out` began (to fold a loop that ends with a backward branch)
        let mut started: Vec<usize> = Vec::new();
        let mut stack: Vec<Value> = Vec::new();
        let mut d0: Option<Value> = None;
        let mut limit: Option<Value> = None;
        let mut name_source: Option<usize> = None;
        let mut copied = 0usize;
        loop {
            if Some(at) == stop {
                return Ok((out, End::Reached(at)));
            }
            let begin = at;
            let op = s.word(at)?;
            let mut step: Option<Step> = None;
            match op {
                // --- arguments --------------------------------------------
                0x3f3c => {
                    stack.push(constant(s.signed(at + 2)?));
                    at += 4;
                }
                0x4267 | 0x4227 => {
                    stack.push(constant(0));
                    at += 2;
                }
                0x1f3c => {
                    stack.push(constant(s.code[at + 3] as i8 as i16));
                    at += 4;
                }
                0x3f00 => {
                    stack.push(d0.take().ok_or(s.unexpected(at))?);
                    at += 2;
                }
                0x3f04..=0x3f07 => {
                    stack.push(Value::Var((op & 7) as u8));
                    at += 2;
                }
                // --- the name ----------------------------------------------
                0x41fa => {
                    name_source = Some(s.relative(at + 2)?);
                    at += 4;
                }
                0x43ed if s.signed(at + 2)? == NAME => at += 4,
                // moveq #n,d0; move.l (a0)+,(a1)+; dbra d0,*-2: copies 4 (n + 1) bytes
                0x7000..=0x70ff if s.word(at + 2)? == 0x22d8 && s.word(at + 4)? == 0x51c8 => {
                    copied += 4 * ((op & 0xff) as usize + 1);
                    at += 8;
                }
                0x22d8 | 0x32d8 | 0x12d8 => {
                    copied += match op {
                        0x22d8 => 4,
                        0x32d8 => 2,
                        _ => 1,
                    };
                    at += 2;
                }
                // --- calls -------------------------------------------------
                0x4eba | 0x4ead => {
                    let (segment, target) = if op == 0x4eba { (s.number, s.relative(at + 2)?) } else { self.code.entry(s.word(at + 2)?)? };
                    let builder = (segment == 5).then(|| Builder::from_address(Title::Sammy, target as u16)).flatten().ok_or(s.unexpected(at))?;
                    if stack.len() != builder.arity(Title::Sammy) {
                        return Err(Error::Bad("a builder call with another number of arguments"));
                    }
                    let args = std::mem::take(&mut stack);
                    let constants: Option<Vec<i16>> = args.iter().map(|a| if let Value::Const(c) = a { Some(*c) } else { None }).collect();
                    step = Some(match constants {
                        Some(args) => Step::Call(Call { builder, args }),
                        None => Step::Build { builder, args },
                    });
                    at += 4;
                }
                // subq.w #2,a7; move.w #n,-(a7); jsr rand: a random number
                0x554f => {
                    s.expect(at + 2, &[0x3f3c])?;
                    s.expect(at + 6, &[0x4ead, RAND_ENTRY])?;
                    let n = s.signed(at + 4)?;
                    at += 10;
                    match s.word(at)? {
                        // cmpi.w #value,(a7)+; bne else: one of two lists of steps
                        0x0c5f => {
                            let value = s.signed(at + 2)?;
                            let (then_at, else_at) = self.branch_not_equal(s, at + 4)?;
                            let (then, otherwise, end) = self.two_ways(s, then_at, else_at, exit)?;
                            out.push(Step::Random { n, value, then, otherwise });
                            started.push(begin);
                            match end {
                                End::Reached(join) => at = join,
                                other => return Ok((out, other)),
                            }
                            continue;
                        }
                        // move.w (a7)+,d0; muls.w #52,d0; addi.w #enemies,d0;
                        // clr.b (a5,d0.w): that enemy's "in use" cleared
                        0x301f => {
                            s.expect(at + 2, &[0xc1fc, 0x0034, 0x0640, 0xefd8, 0x4235, 0x0000])?;
                            step = Some(Step::RemoveEnemy(Value::Rand(n)));
                            at += 14;
                        }
                        // the result stays on the stack: an argument
                        _ => stack.push(Value::Rand(n)),
                    }
                }
                // for d7 := 1 to 8: combination entry d7 and the entered
                // step d7 (-0x1632 + 2 d7) cleared
                0x7e01 if s.word(at + 2)? == 0x3007 && s.word(at + 4)? == 0xd040 => {
                    s.expect(at + 6, &[0x0640, COMBINATION as u16, 0x4275, 0x0000])?;
                    s.expect(at + 14, &[0x3007, 0xd040, 0x0640, 0xe9ce, 0x4275, 0x0000, 0x5247, 0x0c47, 0x0008, 0x6fe0])?;
                    step = Some(Step::ClearCombination);
                    at += 34;
                }
                // --- variables ---------------------------------------------
                // moveq #n,dK (K 4..7): a variable set - or, before `bra.b`,
                // a for loop up to the limit
                0x7800..=0x78ff | 0x7a00..=0x7aff | 0x7c00..=0x7cff | 0x7e00..=0x7eff => {
                    let var = ((op >> 9) & 7) as u8;
                    let from = constant((op & 0xff) as u8 as i8 as i16);
                    if s.word(at + 2)? >> 8 == 0x60 && s.word(at + 2)? & 0xff != 0 {
                        let (body, after) = self.for_loop(s, at + 2, var, exit)?;
                        let to = limit.take().ok_or(Error::Bad("a for loop without its limit"))?;
                        step = Some(Step::For { var, from, to, body });
                        at = after;
                    } else {
                        step = Some(Step::Set { var, value: from });
                        at += 2;
                    }
                }
                // move.w #n,dK
                0x383c | 0x3a3c | 0x3c3c | 0x3e3c => {
                    step = Some(Step::Set { var: ((op >> 9) & 7) as u8, value: constant(s.signed(at + 2)?) });
                    at += 4;
                }
                // addi.w #n,dK
                0x0640 => {
                    d0 = Some(sum(d0.take().ok_or(s.unexpected(at))?, s.signed(at + 2)?));
                    at += 4;
                }
                0x0644..=0x0647 => {
                    let var = (op & 7) as u8;
                    step = Some(Step::Set { var, value: sum(Value::Var(var), s.signed(at + 2)?) });
                    at += 4;
                }
                // addq.w #q,dK
                _ if op & 0xf1f8 == 0x5040 => {
                    let quick = match (op >> 9) & 7 {
                        0 => 8,
                        q => q as i16,
                    };
                    let register = (op & 7) as u8;
                    match register {
                        0 => d0 = Some(sum(d0.take().ok_or(s.unexpected(at))?, quick)),
                        4..=7 => step = Some(Step::Set { var: register, value: sum(Value::Var(register), quick) }),
                        _ => return Err(s.unexpected(at)),
                    }
                    at += 2;
                }
                // move.w dA,d0 - alone, or the start of
                // `add.w d0,d0; addi.w #combination,d0; move.w (a5,d0.w),limit`
                0x3004..=0x3007 => {
                    let var = Value::Var((op & 7) as u8);
                    if s.word(at + 2)? == 0xd040 {
                        s.expect(at + 4, &[0x0640, COMBINATION as u16, 0x3d75, 0x0000, LIMIT as u16])?;
                        limit = Some(Value::Combination(Box::new(var)));
                        at += 14;
                    } else {
                        d0 = Some(var);
                        at += 2;
                    }
                }
                // move.w dA,dB (A, B 4..7)
                _ if op & 0xf1fc == 0x3004 && (4..=7).contains(&((op >> 9) & 7)) => {
                    step = Some(Step::Set { var: ((op >> 9) & 7) as u8, value: Value::Var((op & 7) as u8) });
                    at += 2;
                }
                // muls.w #34,dK; lea platforms+2(a5),a0; move.w (a0,dK.w),d0;
                // [addi.w #n,d0;] move.w d0,dK: dK := platform dK's left end [+ n]
                _ if op & 0xf1ff == 0xc1fc && (4..=7).contains(&((op >> 9) & 7)) => {
                    let var = ((op >> 9) & 7) as u8;
                    s.expect(at + 2, &[0x0022, 0x41ed, 0xea02, 0x3030, (var as u16) << 12])?;
                    at += 12;
                    let mut value = Value::PlatformLeft(Box::new(Value::Var(var)));
                    if s.word(at)? == 0x0640 {
                        value = sum(value, s.signed(at + 2)?);
                        at += 4;
                    }
                    s.expect(at, &[0x3000 | (var as u16) << 9])?;
                    at += 2;
                    step = Some(Step::Set { var, value });
                }
                // move.w combination entry(a5), the limit or the kept global
                0x3d6d | 0x3b6d => {
                    let entry = combination_entry(s.signed(at + 2)?).ok_or(s.unexpected(at))?;
                    match (op, s.signed(at + 4)?) {
                        (0x3d6d, LIMIT) => limit = Some(entry),
                        (0x3b6d, KEPT) => step = Some(Step::Set { var: KEPT_VARIABLE, value: entry }),
                        _ => return Err(s.unexpected(at)),
                    }
                    at += 6;
                }
                // move.w kept(a5),dK
                0x382d | 0x3a2d | 0x3c2d | 0x3e2d if s.signed(at + 2)? == KEPT => {
                    step = Some(Step::Set { var: ((op >> 9) & 7) as u8, value: Value::Var(KEPT_VARIABLE) });
                    at += 4;
                }
                // --- conditions and loops' ends ---------------------------
                // tst.w combination entry(a5); bne skip
                0x4a6d => {
                    let left = combination_entry(s.signed(at + 2)?).ok_or(s.unexpected(at))?;
                    let (then_at, else_at) = self.branch_not_equal(s, at + 4)?;
                    let (then, otherwise, end) = self.two_ways(s, then_at, else_at, exit)?;
                    out.push(Step::IfEqual { left, right: constant(0), then, otherwise });
                    started.push(begin);
                    match end {
                        End::Reached(join) => at = join,
                        other => return Ok((out, other)),
                    }
                    continue;
                }
                // cmpi.w #n,dK; then `ble.b` back (a loop's end) or `bne` on (an if)
                0x0c44..=0x0c47 => {
                    let var = (op & 7) as u8;
                    let n = s.signed(at + 2)?;
                    let branch = s.word(at + 4)?;
                    if branch >> 8 == 0x6f {
                        // the steps since the branch's target are the body
                        let back = (at as isize + 6 + (branch & 0xff) as u8 as i8 as isize) as usize;
                        let first = started.iter().position(|&a| a >= back).ok_or(Error::Bad("a loop's start is not a step"))?;
                        let mut body: Vec<Step> = out.drain(first..).collect();
                        started.truncate(first);
                        if body.pop() != Some(Step::Set { var, value: sum(Value::Var(var), 1) }) {
                            return Err(Error::Bad("a loop does not end with its variable + 1"));
                        }
                        let Some(Step::Set { var: set, value: from }) = out.pop() else {
                            return Err(Error::Bad("a loop without its variable's start"));
                        };
                        if set != var {
                            return Err(Error::Bad("a loop's variable is not set right before it"));
                        }
                        started.pop();
                        out.push(Step::For { var, from, to: constant(n), body });
                        started.push(begin);
                        at += 6;
                    } else {
                        let (then_at, else_at) = self.branch_not_equal(s, at + 4)?;
                        let (then, otherwise, end) = self.two_ways(s, then_at, else_at, exit)?;
                        out.push(Step::IfEqual { left: Value::Var(var), right: constant(n), then, otherwise });
                        started.push(begin);
                        match end {
                            End::Reached(join) => at = join,
                            other => return Ok((out, other)),
                        }
                    }
                    continue;
                }
                // --- ends --------------------------------------------------
                0x6000 => return Ok((out, End::Branch(s.relative(at + 2)?))),
                0x6001..=0x60ff => return Ok((out, End::Branch((at as isize + 2 + (op & 0xff) as u8 as i8 as isize) as usize))),
                0x4cdf => return Ok((out, End::Return)),
                _ => return Err(s.unexpected(at)),
            }
            if let Some(source) = name_source.filter(|_| copied > 0) {
                let length = (s.code[source] as usize).min(copied - 1);
                self.name = Some(crate::text::mac_roman(&s.code[source + 1..source + 1 + length]));
            }
            if let Some(step) = step {
                if !stack.is_empty() {
                    return Err(Error::Bad("arguments left before a step"));
                }
                out.push(step);
                started.push(begin);
            }
            if stack.len() > 16 {
                return Err(Error::Bad("the argument stack grows without a call"));
            }
        }
    }

    /// `bne` (byte or word) at `at`: (where the equal case goes on, the
    /// branch's target).
    fn branch_not_equal(&self, s: Segment, at: usize) -> Result<(usize, usize), Error> {
        match s.word(at)? {
            0x6600 => Ok((at + 4, s.relative(at + 2)?)),
            w if w >> 8 == 0x66 => Ok((at + 2, (at as isize + 2 + (w & 0xff) as u8 as i8 as isize) as usize)),
            _ => Err(s.unexpected(at)),
        }
    }

    /// The two lists of an if: the one from `then_at`, which runs into
    /// `else_at` (no else) or branches over the other one, and how the two
    /// end together: at their join, or as the else list ends.
    fn two_ways(&mut self, s: Segment, then_at: usize, else_at: usize, exit: usize) -> Result<(Vec<Step>, Vec<Step>, End), Error> {
        let (then, then_end) = self.steps(s, then_at, Some(else_at), exit)?;
        match then_end {
            End::Reached(_) => Ok((then, Vec::new(), End::Reached(else_at))),
            End::Branch(join) => {
                let (otherwise, end) = self.steps(s, else_at, Some(join), exit)?;
                if end != End::Reached(join) && end != End::Branch(join) {
                    return Err(Error::Bad("an if whose lists end apart"));
                }
                // both at the cases' common exit: the case ends here
                let end = if join == exit { End::Branch(join) } else { End::Reached(join) };
                Ok((then, otherwise, end))
            }
            End::Return => Err(Error::Bad("a list of an if ends the routine")),
        }
    }

    /// A for loop from its `bra.b` to the test at `branch_at`: `body…;
    /// addq.w #1,dK; bvs out; test: cmp.w limit(a6),dK; ble.b body`.
    /// Returns the body and the address after the loop.
    fn for_loop(&mut self, s: Segment, branch_at: usize, var: u8, exit: usize) -> Result<(Vec<Step>, usize), Error> {
        let test = branch_at + 2 + (s.word(branch_at)? & 0xff) as usize;
        s.expect(test, &[0xb06e | (var as u16) << 9, LIMIT as u16])?;
        if s.word(test + 4)? >> 8 != 0x6f {
            return Err(s.unexpected(test + 4));
        }
        // bvs.w (4 bytes) or bvs.b (2) before the test, addq.w #1,dK before it
        let overflow = if s.word(test - 4)? == 0x6900 { test - 4 } else { test - 2 };
        if s.word(overflow)? >> 8 != 0x69 {
            return Err(s.unexpected(overflow));
        }
        s.expect(overflow - 2, &[0x5240 | var as u16])?;
        let (body, end) = self.steps(s, branch_at + 2, Some(overflow - 2), exit)?;
        if end != End::Reached(overflow - 2) {
            return Err(Error::Bad("a for loop's body leaves it"));
        }
        Ok((body, test + 6))
    }

    /// One level's case: its name and steps.
    fn case(&mut self, s: Segment, at: usize, exit: usize) -> Result<(String, Vec<Step>), Error> {
        if at == exit {
            return Ok((String::new(), Vec::new()));
        }
        self.name = None;
        let (steps, end) = self.steps(s, at, None, exit)?;
        if end != End::Branch(exit) {
            return Err(Error::Bad("a level case does not end at the common exit"));
        }
        Ok((self.name.take().unwrap_or_default(), steps))
    }
}

/// `move.w level,d0; bra.w switch` at `at`: the switch's address.
fn dispatch(s: Segment, at: usize, level: &[u16]) -> Result<usize, Error> {
    s.expect(at, level)?;
    s.expect(at + level.len() * 2, &[0x6000])?;
    s.relative(at + level.len() * 2 + 2)
}

/// A level routine that gets the level as its argument (CODE 5 0x3258,
/// CODE 4 0x0, CODE 5 0x0): `link; [movem;] move.w 8(a6),d0; bra.w switch`.
fn range_routine(s: Segment, at: usize) -> Result<(i16, usize, Vec<usize>), Error> {
    s.expect(at, &[0x4e56])?;
    let after_link = if s.word(at + 4)? == 0x48e7 { at + 8 } else { at + 4 };
    switch(s, dispatch(s, after_link, &[0x302e, 0x0008])?)
}

/// Read all level scripts out of CODE 0 (the jump table), CODE 4 and
/// CODE 5 (both without their 4-byte headers).
pub fn extract(code0: &[u8], code4: &[u8], code5: &[u8]) -> Result<Vec<Script>, Error> {
    let code = Code { jump_table: code0, segment4: Segment { number: 4, code: code4 }, segment5: Segment { number: 5, code: code5 } };
    let (s4, s5) = (code.segment4, code.segment5);
    let level_global = [0x302d, LEVEL as u16];
    // CODE 4 0x2d9c: link a6; movem.l d7/a4,-(a7); movea.l 8(a6),a4; the world switch
    s4.expect(MAIN, &[0x4e56])?;
    let (_, world_end, worlds) = switch(s4, dispatch(s4, MAIN + 12, &level_global)?)?;
    // then levels 1-25; the default passes the level on by its range and
    // runs into the common end (the screen's edges)
    let (first, default, cases) = switch(s4, dispatch(s4, world_end, &level_global)?)?;
    let mut ranges: Vec<(Segment, i16, usize, Vec<usize>)> = vec![(s4, first, default, cases)];
    // cmpi.w #51,level; bge; move.w level,-(a7); jsr; bra / cmpi.w #76 … / move.w; jsr
    let mut at = default;
    let mut common_end = default;
    for block in 0..3 {
        if block < 2 {
            s4.expect(at, &[0x0c6d])?;
            s4.expect(at + 4, &[LEVEL as u16])?;
            at += 8;
        }
        s4.expect(at, &[0x3f2d, LEVEL as u16])?;
        let (segment, target) = match s4.word(at + 4)? {
            0x4ead => code.entry(s4.word(at + 6)?)?,
            0x4eba => (4, s4.relative(at + 6)?),
            _ => return Err(s4.unexpected(at + 4)),
        };
        let routine = if segment == 5 { s5 } else { s4 };
        let (first, exit, cases) = range_routine(routine, target)?;
        ranges.push((routine, first, exit, cases));
        at += 8;
        common_end = at;
        if block < 2 {
            at += 2; // bra.b to the common end
        }
    }
    let mut reader = Reader { code: &code, name: None };
    let (edges, end) = reader.steps(s4, common_end, None, usize::MAX)?;
    if end != End::Return {
        return Err(Error::Bad("the levels' common end does not end the routine"));
    }
    let mut scripts = Vec::new();
    for (range, (segment, first, exit, cases)) in ranges.iter().enumerate() {
        // the first routine's cases end at the common end, the others' at their default
        let exit = if range == 0 { common_end } else { *exit };
        for (k, &case_at) in cases.iter().enumerate() {
            let number = first + k as i16;
            let (name, mut steps) = if range == 0 && case_at == default { (String::new(), Vec::new()) } else { reader.case(*segment, case_at, exit)? };
            steps.extend(edges.iter().cloned());
            let world = match worlds.get(number as usize - 1) {
                Some(&w) if w != world_end => world(s4, w)?,
                _ => World::default(),
            };
            scripts.push(Script { number, name, world, steps });
        }
    }
    scripts.sort_by_key(|s| s.number);
    Ok(scripts)
}
