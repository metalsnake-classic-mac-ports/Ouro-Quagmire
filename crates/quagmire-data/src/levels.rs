//! `levels.txt`: the level scripts (`quagmire_core::level::Script`).
//!
//! ```text
//! level 1
//! world 201 133 205          pattern, platform set, frame colour
//! name Piece of Cake
//! platform 1 10 100 215 1 0 0 0
//! random 2 1                 if rand(2) = 1 ...
//! teleporter 2 424 2 50 1 1
//! else
//! teleporter 2 424 2 49 1 1
//! end
//! ```
//!
//! One call per line: the builder's name and its arguments in the
//! original's order (see `quagmire_core::level::Builder`). Blank lines and
//! lines starting with `#` are ignored.

use quagmire_core::level::{Builder, Call, Script, Step, World};

use crate::{Result, corrupt};

pub fn write(scripts: &[Script]) -> String {
    let mut out = String::new();
    for s in scripts {
        out += &format!("level {}\n", s.number);
        out += &format!("world {} {} {}\n", s.world.pattern, s.world.set, s.world.frame_color);
        out += &format!("name {}\n", s.name);
        write_steps(&s.steps, &mut out);
        out += "\n";
    }
    out
}

fn write_steps(steps: &[Step], out: &mut String) {
    for st in steps {
        match st {
            Step::Call(c) => {
                out.push_str(c.builder.name());
                for a in &c.args {
                    out.push_str(&format!(" {a}"));
                }
                out.push('\n');
            }
            Step::Random { n, value, then, otherwise } => {
                out.push_str(&format!("random {n} {value}\n"));
                write_steps(then, out);
                out.push_str("else\n");
                write_steps(otherwise, out);
                out.push_str("end\n");
            }
        }
    }
}

pub fn read(text: &str) -> Result<Vec<Script>> {
    let mut scripts: Vec<Script> = Vec::new();
    // stack of (steps being filled, the pending random step's n and value, its then-list)
    let mut stack: Vec<(Vec<Step>, Option<(i16, i16, Option<Vec<Step>>)>)> = Vec::new();
    let num = |s: &str, line: &str| s.parse::<i64>().map_err(|_| corrupt(format!("levels.txt: bad number in {line:?}")));
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let (word, rest) = l.split_once(' ').unwrap_or((l, ""));
        match word {
            "level" => {
                if let Some(s) = scripts.last_mut() {
                    if stack.len() != 1 {
                        return Err(corrupt("levels.txt: random without end"));
                    }
                    s.steps = stack.pop().unwrap().0;
                }
                scripts.push(Script { number: num(rest, l)? as i16, name: String::new(), world: World::default(), steps: Vec::new() });
                stack = vec![(Vec::new(), None)];
            }
            "world" => {
                let v: Vec<i64> = rest.split_whitespace().map(|x| num(x, l)).collect::<Result<_>>()?;
                let s = scripts.last_mut().ok_or_else(|| corrupt("levels.txt: world before level"))?;
                if v.len() != 3 {
                    return Err(corrupt(format!("levels.txt: {l:?}")));
                }
                s.world = World { pattern: v[0] as i16, set: v[1] as i16, frame_color: v[2] as i32 };
            }
            "name" => {
                scripts.last_mut().ok_or_else(|| corrupt("levels.txt: name before level"))?.name = rest.to_string();
            }
            "random" => {
                let v: Vec<i64> = rest.split_whitespace().map(|x| num(x, l)).collect::<Result<_>>()?;
                if v.len() != 2 {
                    return Err(corrupt(format!("levels.txt: {l:?}")));
                }
                stack.push((Vec::new(), Some((v[0] as i16, v[1] as i16, None))));
            }
            "else" => {
                let top = stack.last_mut().ok_or_else(|| corrupt("levels.txt: else outside random"))?;
                match &mut top.1 {
                    Some((_, _, then @ None)) => *then = Some(std::mem::take(&mut top.0)),
                    _ => return Err(corrupt("levels.txt: else outside random")),
                }
            }
            "end" => {
                let (steps, r) = stack.pop().ok_or_else(|| corrupt("levels.txt: end outside random"))?;
                let Some((n, value, Some(then))) = r else {
                    return Err(corrupt("levels.txt: end without random/else"));
                };
                stack
                    .last_mut()
                    .ok_or_else(|| corrupt("levels.txt: end outside random"))?
                    .0
                    .push(Step::Random { n, value, then, otherwise: steps });
            }
            _ => {
                let builder = Builder::from_name(word).ok_or_else(|| corrupt(format!("levels.txt: unknown line {l:?}")))?;
                let args: Vec<i16> = rest.split_whitespace().map(|x| num(x, l).map(|v| v as i16)).collect::<Result<_>>()?;
                if args.len() != builder.arity() {
                    return Err(corrupt(format!("levels.txt: {} needs {} arguments: {l:?}", word, builder.arity())));
                }
                stack.last_mut().ok_or_else(|| corrupt("levels.txt: call before level"))?.0.push(Step::Call(Call { builder, args }));
            }
        }
    }
    if let Some(s) = scripts.last_mut() {
        if stack.len() != 1 {
            return Err(corrupt("levels.txt: random without end"));
        }
        s.steps = stack.pop().unwrap().0;
    }
    Ok(scripts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_round_trip() {
        let text = "level 48\nworld 134 174 205\nname Chose Wisely\nplatform 1 10 100 215 1 0 0 0\n\
                    random 2 1\nteleporter 2 424 2 50 1 1\nelse\nteleporter 2 424 2 49 1 1\nend\nitem 1 7 415 2\n\n";
        let s = read(text).unwrap();
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].steps.len(), 3);
        assert!(matches!(&s[0].steps[1], Step::Random { n: 2, value: 1, then, otherwise } if then.len() == 1 && otherwise.len() == 1));
        assert_eq!(write(&s), text);
    }
}
