//! `movies.txt`: the story sequences' scripts
//! (`quagmire_core::movie::Script`).
//!
//! ```text
//! movie l10
//! fill_rect [0 0 364 512] &-0x3e
//! stamp 25 40 75 41 80 121 g-0x5aa.4 g-0x5a6.4 g-0xd94.4 1 &-0xe86
//! caption "Miss Redwood I presume?" "New York" 180 290 14 20 130 273
//! actor 2 g-0x1e4.2 g-0x1e6.2-102 ... 1
//! set1 &-0x13f 0
//! play 3 100
//! end
//! ```
//!
//! One command per line: its name and arguments. An argument is a number,
//! a string in double quotes (`\"` and `\\` escaped), `&-0x13f` (the
//! address of an A5 global), `g-0x1de.2+5` (that global's 2-byte value
//! plus 5, read when the command runs), or a rect `[top left bottom right]`
//! of such values. Blank lines and lines starting with `#` are ignored.

use quagmire_core::movie::{Arg, Cmd, Op, Script, Val};

use crate::{Result, corrupt};

fn hex(v: i32) -> String {
    if v < 0 { format!("-0x{:x}", -(v as i64)) } else { format!("0x{v:x}") }
}

fn val(v: &Val) -> String {
    match *v {
        Val::Int(n) => n.to_string(),
        Val::Global { addr, size, add } => {
            let mut s = format!("g{}.{size}", hex(addr.into()));
            if add != 0 {
                s += &format!("{add:+}");
            }
            s
        }
    }
}

fn arg(a: &Arg) -> String {
    match a {
        Arg::Val(v) => val(v),
        Arg::Str(s) => format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
        Arg::Rect(r) => format!("[{}]", r.iter().map(val).collect::<Vec<_>>().join(" ")),
        Arg::Var(a) => format!("&{}", hex((*a).into())),
    }
}

pub fn write(scripts: &[Script]) -> String {
    let mut out = String::new();
    for s in scripts {
        out += &format!("movie {}\n", s.name);
        for c in &s.cmds {
            out.push_str(c.op.name());
            for a in &c.args {
                out.push(' ');
                out += &arg(a);
            }
            out.push('\n');
        }
        out += "end\n\n";
    }
    out
}

fn parse_int(s: &str) -> Option<i32> {
    let (neg, s) = s.strip_prefix('-').map_or((false, s), |r| (true, r));
    let v = match s.strip_prefix("0x") {
        Some(h) => i64::from_str_radix(h, 16).ok()?,
        None => s.parse::<i64>().ok()?,
    };
    i32::try_from(if neg { -v } else { v }).ok()
}

fn parse_val(t: &str) -> Option<Val> {
    if let Some(g) = t.strip_prefix('g') {
        let (addr, rest) = g.split_once('.')?;
        let (size, add) = match rest.find(['+', '-']) {
            Some(i) => (&rest[..i], parse_int(rest[i..].trim_start_matches('+'))?),
            None => (rest, 0),
        };
        return Some(Val::Global { addr: i16::try_from(parse_int(addr)?).ok()?, size: size.parse().ok()?, add });
    }
    parse_int(t).map(Val::Int)
}

/// The tokens of a line: words, quoted strings, bracketed rects.
fn tokens(line: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c == ' ' {
            chars.next();
        } else if c == '"' {
            chars.next();
            let mut s = String::from("\"");
            loop {
                match chars.next()? {
                    '\\' => s.push(chars.next()?),
                    '"' => break,
                    ch => s.push(ch),
                }
            }
            out.push(s);
        } else if c == '[' {
            let mut s = String::new();
            for ch in chars.by_ref() {
                s.push(ch);
                if ch == ']' {
                    break;
                }
            }
            out.push(s);
        } else {
            let mut s = String::new();
            while let Some(&ch) = chars.peek() {
                if ch == ' ' {
                    break;
                }
                s.push(ch);
                chars.next();
            }
            out.push(s);
        }
    }
    Some(out)
}

fn parse_arg(t: &str) -> Option<Arg> {
    if let Some(s) = t.strip_prefix('"') {
        return Some(Arg::Str(s.to_string()));
    }
    if let Some(r) = t.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
        let v: Vec<Val> = r.split_whitespace().map(parse_val).collect::<Option<_>>()?;
        return Some(Arg::Rect(v.try_into().ok()?));
    }
    if let Some(a) = t.strip_prefix('&') {
        return Some(Arg::Var(i16::try_from(parse_int(a)?).ok()?));
    }
    parse_val(t).map(Arg::Val)
}

pub fn read(text: &str) -> Result<Vec<Script>> {
    let mut out: Vec<Script> = Vec::new();
    let mut open = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let bad = || corrupt(format!("movies.txt: {line:?}"));
        if let Some(name) = line.strip_prefix("movie ") {
            out.push(Script { name: name.trim().to_string(), cmds: Vec::new() });
            open = true;
            continue;
        }
        if line == "end" {
            open = false;
            continue;
        }
        if !open {
            return Err(bad());
        }
        let t = tokens(line).ok_or_else(bad)?;
        let op = Op::from_name(&t[0]).ok_or_else(bad)?;
        let args = t[1..].iter().map(|a| parse_arg(a)).collect::<Option<Vec<_>>>().ok_or_else(bad)?;
        out.last_mut().ok_or_else(bad)?.cmds.push(Cmd { op, args });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let s = vec![Script {
            name: "l10".into(),
            cmds: vec![
                Cmd { op: Op::Caption, args: vec![Arg::Str("Say \"hi\" \\ there".into()), Arg::Str("New York".into()), Arg::Val(Val::Int(-180))] },
                Cmd { op: Op::Set1, args: vec![Arg::Var(-0x13f), Arg::Val(Val::Int(0))] },
                Cmd {
                    op: Op::Stamp,
                    args: vec![Arg::Rect([Val::Global { addr: -0x1de, size: 2, add: -102 }, Val::Int(1), Val::Global { addr: -0x5aa, size: 4, add: 0 }, Val::Int(3)])],
                },
                Cmd { op: Op::Reset, args: vec![] },
            ],
        }];
        let text = write(&s);
        assert_eq!(read(&text).unwrap(), s, "{text}");
    }
}
