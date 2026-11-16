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
//!
//! Sammy the Cyclebot's levels add a fourth `world` number (the scenery)
//! and, where a level depends on its lock's combination, values and
//! blocks:
//!
//! ```text
//! if combination(1) = 0      ... else ... end (else may be left out)
//! combination 4 5
//! end
//! set $7 120                 variable 7 := 120
//! for $5 1 combination(1)    for variable 5 := 1 to combination(1)
//! enemy $6 7 1 1 $7 1 1 100  arguments may be values
//! set $7 $7+30
//! end
//! remove-enemy rand(4)
//! clear-combination          the lock's combination forgotten
//! ```
//!
//! A value has no spaces: a number, `$n` (a variable), `combination(v)`,
//! `left(v)` (a platform's left end), `rand(n)`, and sums of them with `+`.

use quagmire_core::level::{Builder, Call, Script, Step, Title, Value, World};

use crate::{Result, corrupt};

pub fn write(scripts: &[Script]) -> String {
    let mut out = String::new();
    for s in scripts {
        out += &format!("level {}\n", s.number);
        out += &format!("world {} {} {}", s.world.pattern, s.world.set, s.world.frame_color);
        if s.world.scenery != 0 {
            out += &format!(" {}", s.world.scenery);
        }
        out += &format!("\nname {}\n", s.name);
        write_steps(&s.steps, &mut out);
        out += "\n";
    }
    out
}

fn value_text(v: &Value) -> String {
    match v {
        Value::Const(c) => c.to_string(),
        Value::Var(k) => format!("${k}"),
        Value::Combination(n) => format!("combination({})", value_text(n)),
        Value::PlatformLeft(n) => format!("left({})", value_text(n)),
        Value::Rand(n) => format!("rand({n})"),
        Value::Sum(a, b) => format!("{}+{}", value_text(a), value_text(b)),
    }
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
            Step::Build { builder, args } => {
                out.push_str(builder.name());
                for a in args {
                    out.push_str(&format!(" {}", value_text(a)));
                }
                out.push('\n');
            }
            Step::Set { var, value } => out.push_str(&format!("set ${var} {}\n", value_text(value))),
            Step::For { var, from, to, body } => {
                out.push_str(&format!("for ${var} {} {}\n", value_text(from), value_text(to)));
                write_steps(body, out);
                out.push_str("end\n");
            }
            Step::IfEqual { left, right, then, otherwise } => {
                out.push_str(&format!("if {} = {}\n", value_text(left), value_text(right)));
                write_steps(then, out);
                if !otherwise.is_empty() {
                    out.push_str("else\n");
                    write_steps(otherwise, out);
                }
                out.push_str("end\n");
            }
            Step::RemoveEnemy(n) => out.push_str(&format!("remove-enemy {}\n", value_text(n))),
            Step::ClearCombination => out.push_str("clear-combination\n"),
        }
    }
}

/// A value's text: sums of terms, a term a number, `$n` or `name(value)`.
fn parse_value(text: &str) -> Option<Value> {
    // split at the `+` signs outside brackets
    let mut depth = 0;
    let mut terms = Vec::new();
    let mut start = 0;
    for (at, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            '+' if depth == 0 => {
                terms.push(&text[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    terms.push(&text[start..]);
    let mut sum: Option<Value> = None;
    for term in terms {
        let v = parse_term(term)?;
        sum = Some(match sum {
            None => v,
            Some(left) => Value::Sum(Box::new(left), Box::new(v)),
        });
    }
    sum
}

fn parse_term(term: &str) -> Option<Value> {
    if let Ok(c) = term.parse::<i16>() {
        return Some(Value::Const(c));
    }
    if let Some(k) = term.strip_prefix('$') {
        return k.parse().ok().filter(|&k: &u8| (k as usize) < quagmire_core::level::VARIABLES).map(Value::Var);
    }
    let (name, inner) = term.strip_suffix(')')?.split_once('(')?;
    match name {
        "combination" => Some(Value::Combination(Box::new(parse_value(inner)?))),
        "left" => Some(Value::PlatformLeft(Box::new(parse_value(inner)?))),
        "rand" => inner.parse().ok().map(Value::Rand),
        _ => None,
    }
}

fn parse_var(text: &str) -> Option<u8> {
    match parse_term(text)? {
        Value::Var(k) => Some(k),
        _ => None,
    }
}

/// An open block of the text and the steps read into it so far.
enum Block {
    Level,
    Random { n: i16, value: i16, then: Option<Vec<Step>> },
    For { var: u8, from: Value, to: Value },
    If { left: Value, right: Value, then: Option<Vec<Step>> },
}

/// Quagmire's levels.
pub fn read(text: &str) -> Result<Vec<Script>> {
    read_title(text, Title::Quagmire)
}

/// The levels of `title` (its builders and their numbers of arguments).
pub fn read_title(text: &str, title: Title) -> Result<Vec<Script>> {
    let mut scripts: Vec<Script> = Vec::new();
    let mut stack: Vec<(Block, Vec<Step>)> = Vec::new();
    let num = |s: &str, line: &str| s.parse::<i64>().map_err(|_| corrupt(format!("levels.txt: bad number in {line:?}")));
    let bad = |line: &str| corrupt(format!("levels.txt: {line:?}"));
    let close_level = |scripts: &mut Vec<Script>, stack: &mut Vec<(Block, Vec<Step>)>| -> Result<()> {
        if let Some(s) = scripts.last_mut() {
            if stack.len() != 1 {
                return Err(corrupt("levels.txt: a block without end"));
            }
            s.steps = stack.pop().unwrap().1;
        }
        Ok(())
    };
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let (word, rest) = l.split_once(' ').unwrap_or((l, ""));
        let words: Vec<&str> = rest.split_whitespace().collect();
        let push = |stack: &mut Vec<(Block, Vec<Step>)>, step: Step| -> Result<()> {
            stack.last_mut().ok_or_else(|| corrupt("levels.txt: a step before level"))?.1.push(step);
            Ok(())
        };
        match word {
            "level" => {
                close_level(&mut scripts, &mut stack)?;
                scripts.push(Script { number: num(rest, l)? as i16, name: String::new(), world: World::default(), steps: Vec::new() });
                stack = vec![(Block::Level, Vec::new())];
            }
            "world" => {
                let v: Vec<i64> = words.iter().map(|x| num(x, l)).collect::<Result<_>>()?;
                let s = scripts.last_mut().ok_or_else(|| corrupt("levels.txt: world before level"))?;
                if v.len() != 3 && v.len() != 4 {
                    return Err(bad(l));
                }
                s.world = World {
                    pattern: v[0] as i16,
                    set: v[1] as i16,
                    frame_color: v[2] as i32,
                    scenery: v.get(3).copied().unwrap_or(0) as i16,
                };
            }
            "name" => {
                scripts.last_mut().ok_or_else(|| corrupt("levels.txt: name before level"))?.name = rest.to_string();
            }
            "random" => {
                let v: Vec<i64> = words.iter().map(|x| num(x, l)).collect::<Result<_>>()?;
                if v.len() != 2 {
                    return Err(bad(l));
                }
                stack.push((Block::Random { n: v[0] as i16, value: v[1] as i16, then: None }, Vec::new()));
            }
            "for" => {
                let (Some(var), Some(from), Some(to)) =
                    (words.first().and_then(|w| parse_var(w)), words.get(1).and_then(|w| parse_value(w)), words.get(2).and_then(|w| parse_value(w)))
                else {
                    return Err(bad(l));
                };
                stack.push((Block::For { var, from, to }, Vec::new()));
            }
            "if" => {
                let (Some(left), Some(&"="), Some(right)) = (words.first().and_then(|w| parse_value(w)), words.get(1), words.get(2).and_then(|w| parse_value(w)))
                else {
                    return Err(bad(l));
                };
                stack.push((Block::If { left, right, then: None }, Vec::new()));
            }
            "else" => {
                let top = stack.last_mut().ok_or_else(|| corrupt("levels.txt: else outside a block"))?;
                match &mut top.0 {
                    Block::Random { then: then @ None, .. } | Block::If { then: then @ None, .. } => *then = Some(std::mem::take(&mut top.1)),
                    _ => return Err(corrupt("levels.txt: else outside random / if")),
                }
            }
            "end" => {
                let (block, steps) = stack.pop().ok_or_else(|| corrupt("levels.txt: end outside a block"))?;
                let step = match block {
                    Block::Level => return Err(corrupt("levels.txt: end outside a block")),
                    Block::Random { n, value, then: Some(then) } => Step::Random { n, value, then, otherwise: steps },
                    Block::Random { then: None, .. } => return Err(corrupt("levels.txt: end without random/else")),
                    Block::For { var, from, to } => Step::For { var, from, to, body: steps },
                    Block::If { left, right, then: Some(then) } => Step::IfEqual { left, right, then, otherwise: steps },
                    Block::If { left, right, then: None } => Step::IfEqual { left, right, then: steps, otherwise: Vec::new() },
                };
                push(&mut stack, step)?;
            }
            "set" => {
                let (Some(var), Some(value)) = (words.first().and_then(|w| parse_var(w)), words.get(1).and_then(|w| parse_value(w))) else {
                    return Err(bad(l));
                };
                push(&mut stack, Step::Set { var, value })?;
            }
            "clear-combination" => push(&mut stack, Step::ClearCombination)?,
            "remove-enemy" => {
                let value = words.first().and_then(|w| parse_value(w)).ok_or_else(|| bad(l))?;
                push(&mut stack, Step::RemoveEnemy(value))?;
            }
            _ => {
                let builder = Builder::from_name(word).ok_or_else(|| corrupt(format!("levels.txt: unknown line {l:?}")))?;
                let args: Vec<Value> = words.iter().map(|w| parse_value(w).ok_or_else(|| bad(l))).collect::<Result<_>>()?;
                if args.len() != builder.arity(title) {
                    return Err(corrupt(format!("levels.txt: {} needs {} arguments: {l:?}", word, builder.arity(title))));
                }
                // all numbers: a plain call
                let constants: Option<Vec<i16>> = args.iter().map(|a| if let Value::Const(c) = a { Some(*c) } else { None }).collect();
                let step = match constants {
                    Some(args) => Step::Call(Call { builder, args }),
                    None => Step::Build { builder, args },
                };
                push(&mut stack, step)?;
            }
        }
    }
    close_level(&mut scripts, &mut stack)?;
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

    #[test]
    fn sammy_values_and_blocks_round_trip() {
        let text = "level 76\nworld 130 174 205 137\nname Bats\nif combination(1) = 0\ncombination 4 5\nend\n\
                    set $7 120\nfor $5 1 combination($4)\nenemy $6 7 1 1 $7 1 1 100\nset $7 left($4+1)+10\nend\n\
                    if $5 = 2\nwire 1 50 100 200\nelse\nremove-enemy rand(4)\nend\n\n";
        let s = read_title(text, Title::Sammy).unwrap();
        assert_eq!(s[0].world.scenery, 137);
        assert_eq!(s[0].steps.len(), 4);
        assert!(matches!(&s[0].steps[2], Step::For { var: 5, body, .. } if body.len() == 2));
        assert_eq!(write(&s), text);
        // Quagmire has no combination builder
        assert!(read(text).is_err());
    }
}
