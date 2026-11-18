//! Sammy's game frame by frame against the original's: the scenarios of
//! `re/tools/sammy_scenarios.txt` run in Unicorn (`re/tools/sammy_frame.py
//! --scenarios` → `re/work/sammy/diff/scenarios/NAME.txt`, Random from
//! the scenario's seed), the same script played into the port
//! (`Game::sammy`), and every frame the robot's whole record (0x198 bytes
//! and the projectile records' rest, the port's fields written into
//! Sammy's layout), the level's tables, the bonus (CODE 3 0x0), Random's
//! seed and the sounds compared.

mod common;

use quagmire_core::draw_sammy::{set_sheet, Buffer, ENEMY_SHEETS};
use quagmire_core::game::{Game, Input, Sheet, Source, Stamp, Surface};
use quagmire_core::sammy_ending::{ENDING_MASK, ENDING_PICTURE};
use quagmire_core::rect::Rect;

/// Key names of the scenario scripts → Mac key codes.
fn key(name: &str) -> Option<usize> {
    Some(match name {
        "a" => 0x00,
        "s" => 0x01,
        "d" => 0x02,
        "w" => 0x0d,
        "q" => 0x0c,
        "space" | " " => 0x31,
        "left" => 0x7b,
        "right" => 0x7c,
        "down" => 0x7d,
        "up" => 0x7e,
        _ => return None,
    })
}

fn apply(script: &str, input: &mut Input, game: &mut Game) {
    let names: Vec<&str> = script.split('+').filter(|n| *n != "-" && !n.is_empty()).collect();
    input.button = names.contains(&"click");
    input.keymap = [0; 16];
    for n in &names {
        if let Some(m) = n.strip_prefix("mouse=") {
            let (x, y) = m.split_once(',').unwrap();
            input.mouse = (x.parse().unwrap(), y.parse().unwrap());
        } else if let Some(at) = n.strip_prefix("at=") {
            // the recorder's shortcut: the robot's left and bottom put
            // there, standing on platform p
            let v: Vec<i16> = at.split(',').map(|s| s.parse().unwrap()).collect();
            let (x, y) = (v[0], v[1]);
            let r = &mut game.robot.rect;
            *r = Rect::new(y - (r.bottom - r.top), x, y, x + r.right - r.left);
            game.robot.platform = v[2];
        } else if let Some(f) = n.strip_prefix("fuel=") {
            // the recorder's shortcut: the helicopter's fuel (+0x42)
            game.robot.sammy.fuel = f.parse().unwrap();
        } else if let Some(i) = n.strip_prefix("gone=") {
            // the recorder's shortcut: enemy i gone, as if shot
            game.level.enemies[i.parse::<usize>().unwrap()].active = false;
        } else if let Some(k) = key(n) {
            input.keymap[k >> 3] |= 1 << (k & 7);
        }
    }
}

/// Sammy's robot record as the original keeps it at `-0x1818`, from the
/// port's fields (quagmire_core::sammy, the layout), and per byte the
/// field's name for the messages.
struct Record {
    bytes: Vec<u8>,
    names: Vec<&'static str>,
}

impl Record {
    fn new(size: usize) -> Record {
        Record { bytes: vec![0; size], names: vec!["?"; size] }
    }
    fn byte(&mut self, at: usize, v: u8, name: &'static str) {
        self.bytes[at] = v;
        self.names[at] = name;
    }
    fn flag(&mut self, at: usize, v: bool, name: &'static str) {
        self.byte(at, v as u8, name);
    }
    fn word(&mut self, at: usize, v: i16, name: &'static str) {
        self.bytes[at..at + 2].copy_from_slice(&v.to_be_bytes());
        self.names[at] = name;
        self.names[at + 1] = name;
    }
    fn long(&mut self, at: usize, v: i32, name: &'static str) {
        self.bytes[at..at + 4].copy_from_slice(&v.to_be_bytes());
        for k in 0..4 {
            self.names[at + k] = name;
        }
    }
    fn rect(&mut self, at: usize, r: Rect, name: &'static str) {
        for (k, v) in [r.top, r.left, r.bottom, r.right].into_iter().enumerate() {
            self.word(at + 2 * k, v, name);
        }
    }
}

/// The robot's record (0x198 bytes) and the last projectile record's end,
/// which lies past it (+0xd4 + 34 · 5 + 0x20).
const ROBOT_BYTES: usize = 0x1a0;

fn record(g: &Game) -> Record {
    let r = &g.robot;
    let s = &r.sammy;
    let mut out = Record::new(ROBOT_BYTES);
    // mode flags (CODE 1 0x659a): mode 1 → +1, 2 → +0, 3 → +6, 4 → +3, 5 → +7
    for (flag, at) in [(1, 1), (0, 0), (3, 6), (2, 3), (4, 7)] {
        out.flag(at, r.mode_flags[flag], "mode flag");
    }
    out.flag(2, s.b2, "b2");
    out.flag(4, s.b4, "b4");
    out.flag(5, s.b5, "sammy b5");
    out.flag(8, r.b5, "b5 (+8)");
    out.flag(9, r.dying, "dying");
    out.flag(0xa, s.ba, "ba");
    out.flag(0xb, s.bb, "bb");
    out.word(0xc, s.wc, "wc");
    out.word(0xe, s.we, "we");
    out.word(0x10, s.w10, "w10");
    out.flag(0x12, s.b12, "b12");
    out.word(0x14, s.w14, "w14");
    out.flag(0x16, r.facing_right, "facing right");
    out.word(0x18, r.platform, "platform");
    out.word(0x1a, r.state, "state");
    out.word(0x1c, r.sub, "sub-state");
    out.word(0x1e, r.mode, "mode");
    out.word(0x20, r.v, "v");
    out.rect(0x22, r.old_rect, "old rect");
    out.rect(0x2a, r.rect, "rect");
    out.rect(0x32, r.source, "source");
    out.word(0x3a, r.w2a, "w2a");
    out.word(0x3c, r.lives, "lives");
    out.word(0x3e, r.energy_shown, "energy shown");
    out.word(0x40, r.energy, "energy");
    out.word(0x42, s.fuel, "fuel");
    out.word(0x44, s.fuel_shown, "fuel shown");
    out.long(0x46, r.score_shown, "score shown");
    out.long(0x4a, r.score, "score");
    for i in 1..=20 {
        out.flag(0x4a + 4 * i, s.a[i], "a[i]");
    }
    for i in 1..=20 {
        out.flag(0x9a + 4 * i, r.b[i].0, "b[i] flag");
        out.word(0x9c + 4 * i, r.b[i].1, "b[i]");
    }
    out.word(0xee, r.projectiles, "projectiles");
    out.word(0xf0, r.w8c, "w8c");
    out.word(0xf2, r.aim_before, "aim before");
    out.word(0xf4, r.aim, "aim");
    for i in 1..=5 {
        let (shot, at) = (&s.shots[i], 0xd4 + 34 * i);
        out.flag(at, shot.active, "shot active");
        out.rect(at + 2, shot.source, "shot source");
        out.rect(at + 0xa, shot.old, "shot old rect");
        out.rect(at + 0x12, shot.rect, "shot rect");
        out.word(at + 0x1a, shot.kind, "shot kind");
        out.word(at + 0x1c, shot.time, "shot time");
        out.word(at + 0x1e, shot.dx, "shot dx");
        out.word(at + 0x20, shot.dy, "shot dy");
    }
    out
}

/// The bonus's globals (CODE 3 0x0) from `-0x4ba` on, as the port keeps
/// them; the words at `-0x4ae` and `-0x492` are others' and left out.
fn bonus(g: &Game) -> Record {
    let b = &g.bonus;
    let mut out = Record::new(0x2c);
    out.flag(0, b.flying, "bonus flying");
    out.flag(1, b.taken, "bonus taken");
    out.word(2, b.kind, "bonus kind");
    out.word(4, b.dy, "bonus dy");
    out.word(6, b.dx, "bonus dx");
    out.word(8, b.step, "bonus step");
    out.word(0xa, b.steps, "bonus steps");
    out.rect(0x10, b.rect, "bonus rect");
    out.rect(0x18, b.old_rect, "bonus old rect");
    out.rect(0x20, b.source, "bonus source");
    out.word(0x2a, b.budget, "bonus budget");
    out
}

/// The first A5 offset of the tables in a dump line (`T`).
const TABLES: i32 = -0x1680;

/// The level's tables as the original keeps them, for every field the port
/// has: the build's (common::sammy_layout), the movers' rects, which the
/// way into a level and the play set, and the enemies' source rects.
fn tables(g: &Game) -> std::collections::BTreeMap<i32, u8> {
    let mut out = common::Bytes(common::sammy_layout(&g.level));
    for i in 1..=5 {
        let (m, at) = (&g.level.movers[i as usize], -0x10d8 + 38 * i);
        out.rect(at + 2, m.rect);
        out.rect(at + 0xa, m.rect2);
        out.rect(at + 0x12, m.source);
    }
    for i in 1..=7 {
        let (e, at) = (&g.level.enemies[i as usize], -0x1028 + 52 * i);
        out.rect(at + 0x1e, e.source);
    }
    out.0
}

/// The table an A5 offset is in, for the messages.
fn table_name(offset: i32) -> String {
    let tables: [(i32, i32, i32, &str); 9] = [
        (-0x1680, 8, 6, "wire"),
        (-0x1600, 34, 10, "platform"),
        (-0x1496, 12, 12, "item"),
        (-0x1446, 76, 10, "wall"),
        (-0x110a, 8, 10, "ladder"),
        (-0x10d8, 38, 5, "mover"),
        (-0x1028, 52, 7, "enemy"),
        (-0xf9c, 276, 5, "teleporter"),
        (-0x936, 18, 5, "note"),
    ];
    for (base, size, count, name) in tables {
        let i = (offset - base).div_euclid(size);
        if (1..=count).contains(&i) {
            return format!("{name} {i} +{:#x}", offset - base - size * i);
        }
    }
    format!("{offset:#x}")
}

/// A dump line of the recorder.
struct Line {
    frame: u32,
    /// `-0x16a`
    sequence: i16,
    /// Random's seed
    seed: u32,
    /// the robot's record, the tables, the bonus
    robot: Vec<u8>,
    tables: Vec<u8>,
    bonus: Vec<u8>,
    /// the ending's globals (`-0x160` to `-0x138`), in newer dumps
    ending: Option<Vec<u8>>,
    /// what the game keeps per level (`-0x259b` to `-0x1900`), in newer dumps
    kept: Option<Vec<u8>>,
    /// the sounds started (id, priority)
    sounds: Vec<(i16, i16)>,
    /// the sprite queue as the sprite pass finds it and what the game
    /// routines drew (`;`-lists), in newer dumps
    queue: Option<String>,
    drawn: Option<String>,
}

fn parse(line: &str) -> Line {
    let field = |tag: &str| line.split(tag).nth(1).map(|rest| rest.split(' ').next().unwrap());
    let hex = |text: &str| (0..text.len()).step_by(2).map(|k| u8::from_str_radix(&text[k..k + 2], 16).unwrap()).collect::<Vec<u8>>();
    let sounds = field(" snd ")
        .map(|s| {
            s.split(',')
                .map(|v| {
                    let (id, p) = v.trim().split_once(':').unwrap();
                    (id.parse().unwrap(), p.parse().unwrap())
                })
                .collect()
        })
        .unwrap_or_default();
    Line {
        frame: line.split(' ').next().unwrap().parse().unwrap(),
        sequence: field(" seq ").unwrap().parse().unwrap(),
        seed: field(" rng ").unwrap().parse().unwrap(),
        robot: hex(field(" R ").unwrap()),
        tables: hex(field(" T ").unwrap()),
        bonus: hex(field(" B ").unwrap()),
        ending: field(" E ").map(hex),
        kept: field(" K ").map(hex),
        sounds,
        queue: field(" Q ").map(String::from),
        drawn: line.split(" S ").nth(1).map(|rest| rest.trim_end().to_string()),
    }
}

/// Sammy's ending's globals from `-0x160` (`crate::sammy_ending`), as the
/// port keeps them; the pictures' ports (`-0x148`, `-0x144`) are left out.
fn ending(g: &Game) -> Record {
    let e = &g.ending;
    let mut out = Record::new(0x28);
    for (at, r, name) in [(0, e.source, "ending source"), (8, e.dest, "ending dest"), (0x10, e.old, "ending old")] {
        out.word(at, r.top, name);
        out.word(at + 2, r.left, name);
        out.word(at + 4, r.bottom, name);
        out.word(at + 6, r.right, name);
    }
    out.word(0x20, e.text_width, "ending text width");
    out.word(0x22, e.text_time, "ending text time");
    out.word(0x24, e.count_b, "ending count b");
    out.word(0x26, e.count_a, "ending count a");
    out
}

/// A picture by its PICT id as the recorder names it (its stand-in
/// sheets: `P<id>`; the bonus's and the ending's offscreens by letter).
fn picture(id: i16) -> String {
    match id {
        220 => "B".into(),
        221 => "BM".into(),
        ENDING_PICTURE => "N".into(),
        ENDING_MASK => "NM".into(),
        _ => format!("P{id}"),
    }
}

/// Enemy i's sheet (`-0x1858 + 4 i`): its kind's.
fn slot(g: &Game, i: u8) -> String {
    picture(ENEMY_SHEETS[g.level.enemies[i as usize].kind as usize])
}

/// A sprite's sheet and mask, as `re/tools/sammy_frame.py` names them.
fn sheet(g: &Game, s: Sheet) -> String {
    match s {
        Sheet::RobotRight => "R:RM".into(),
        Sheet::RobotLeft => "L:LM".into(),
        Sheet::RobotInvincible(true) => "R:RI".into(),
        Sheet::RobotInvincible(false) => "L:LI".into(),
        Sheet::Mover => {
            let (sheet, mask) = set_sheet(g.level.drawn.set);
            format!("{}:{}", picture(sheet), picture(mask))
        }
        Sheet::Projectile => "P132:P131".into(),
        Sheet::Enemy(k) => format!("{}:{}", picture(ENEMY_SHEETS[k as usize]), picture(ENEMY_SHEETS[k as usize] + 1)),
        Sheet::Bonus => "B:BM".into(),
        Sheet::Ending => "N:NM".into(),
        Sheet::Hook => "P188:P189".into(),
        Sheet::Rotor => "P186:P187".into(),
    }
}

fn source(g: &Game, s: Source) -> String {
    match s {
        Source::Offscreen => "O".into(),
        Source::Window => "W".into(),
        Source::Small => "P132".into(),
        Source::SmallMask => "P131".into(),
        Source::Enemy(k) => picture(ENEMY_SHEETS[k as usize]),
        Source::EnemyMask(k) => picture(ENEMY_SHEETS[k as usize] + 1),
        Source::Saved(i) => format!("V{i}"),
        Source::Slot(i) => slot(g, i),
        Source::Picture(id) => picture(id),
        Source::Buffer(b) => buffer(b).into(),
    }
}

fn buffer(b: Buffer) -> &'static str {
    match b {
        Buffer::Items => "BI",
        Buffer::LockWall => "BL",
        Buffer::TrapDoors => "BT",
    }
}

fn surface(g: &Game, s: Surface) -> String {
    match s {
        Surface::Offscreen => "O".into(),
        Surface::Window => "W".into(),
        Surface::Saved(i) => format!("V{i}"),
        Surface::Slot(i) => slot(g, i),
        Surface::Buffer(b) => buffer(b).into(),
    }
}

fn rr(r: Rect) -> String {
    format!("{},{},{},{}", r.top, r.left, r.bottom, r.right)
}

/// The sprite queue in the recorder's form.
fn queue(g: &Game) -> Vec<String> {
    g.sprites.iter().map(|s| format!("{}/{}/{}/{}", sheet(g, s.sheet), rr(s.source), rr(s.dest), rr(s.old))).collect()
}

/// The frame's stamps in the recorder's form (a level entered draws
/// nothing the recorder sees; the ending's text is the frontend's).
fn stamps(g: &Game) -> Vec<String> {
    g.stamps
        .iter()
        .filter_map(|s| match *s {
            Stamp::Copy { from, to, src, dst } => Some(format!("C{}>{}/{}/{}/0", source(g, from), surface(g, to), rr(src), rr(dst))),
            Stamp::Mask { from, mask, to, src, mask_rect, dst } => Some(format!(
                "K{}:{}>{}/{}/{}/{}",
                source(g, from),
                source(g, mask),
                surface(g, to),
                rr(src),
                rr(mask_rect),
                rr(dst)
            )),
            Stamp::Erase { to, rect } => Some(format!("Erase{}/{}", surface(g, to), rr(rect))),
            Stamp::Fill { to, rect } => Some(format!("Fill{}/{}/-0x46", surface(g, to), rr(rect))),
            Stamp::Line { to, from: (h1, v1), end: (h2, v2), pen: (w, h), color } => {
                Some(format!("L{}/{h1},{v1},{h2},{v2}/{w},{h}/{color}", surface(g, to)))
            }
            Stamp::Level | Stamp::EndingText { .. } => None,
        })
        .collect()
}

/// The start of the error for a part the port lacks.
const NOT_PORTED: &str = "not ported: ";

/// Runs one scenario; the first difference as an error.
fn run(name: &str, text: &str, scripts: &[quagmire_core::level::Script]) -> Result<usize, String> {
    // "# name | level | frames | script | seed"
    let header: Vec<&str> = text.lines().next().unwrap().split('|').map(str::trim).collect();
    let script_text = header[3];
    let script: Vec<(u32, String)> = if script_text == "-" {
        Vec::new()
    } else {
        script_text
            .split_whitespace()
            .map(|t| {
                let (f, s) = t.split_once(':').unwrap();
                (f.parse().unwrap(), s.to_string())
            })
            .collect()
    };
    let level: i16 = header[1].parse().unwrap();
    let seed: u32 = header[4].parse().unwrap();
    let mut game = Game::sammy(scripts.to_vec(), seed);
    let mut input = Input { ticks: 1000, ..Input::default() };
    if level == 1 {
        game.new_game(&input);
    } else {
        game.start_level(level, &input);
    }
    let mut frames = 0;
    for line in text.lines().skip(1) {
        let theirs_line = parse(line);
        let Line { frame, seed: their_seed, robot: theirs, tables: their_tables, bonus: their_bonus, sounds: their_sounds, .. } = &theirs_line;
        let (frame, their_seed) = (*frame, *their_seed);
        if let Some((_, s)) = script.iter().find(|(f, _)| *f == frame) {
            apply(s, &mut input, &mut game);
        }
        game.frame(&input);
        input.ticks += if game.paused || !game.playing { 1 } else { game.ticks_per_frame.max(1) as i32 };
        if let Some(what) = &game.unported {
            return Err(format!("{name} frame {frame}: {NOT_PORTED}{what}"));
        }
        let ours = record(&game);
        let differing: Vec<String> = (0..ROBOT_BYTES)
            .filter(|&k| ours.bytes[k] != theirs[k])
            .map(|k| format!("+{k:#x} {} ours {:02x} theirs {:02x}", ours.names[k], ours.bytes[k], theirs[k]))
            .collect();
        if !differing.is_empty() {
            return Err(format!("{name} frame {frame}: robot differs:\n  {}", differing.join("\n  ")));
        }
        let differing: Vec<String> = tables(&game)
            .into_iter()
            .filter(|&(at, v)| their_tables[(at - TABLES) as usize] != v)
            .map(|(at, v)| format!("{} ours {v:02x} theirs {:02x}", table_name(at), their_tables[(at - TABLES) as usize]))
            .collect();
        if !differing.is_empty() {
            return Err(format!("{name} frame {frame}: tables differ:\n  {}", differing.join("\n  ")));
        }
        let ours = bonus(&game);
        let differing: Vec<String> = (0..0x2c)
            .filter(|&k| ours.names[k] != "?" && ours.bytes[k] != their_bonus[k])
            .map(|k| format!("+{k:#x} {} ours {:02x} theirs {:02x}", ours.names[k], ours.bytes[k], their_bonus[k]))
            .collect();
        if !differing.is_empty() {
            return Err(format!("{name} frame {frame}: bonus differs:\n  {}", differing.join("\n  ")));
        }
        if game.sequence != theirs_line.sequence {
            return Err(format!("{name} frame {frame}: sequence (-0x16a) ours {} theirs {}", game.sequence, theirs_line.sequence));
        }
        if let Some(their_ending) = &theirs_line.ending {
            let ours = ending(&game);
            let differing: Vec<String> = (0..0x28)
                .filter(|&k| ours.names[k] != "?" && ours.bytes[k] != their_ending[k])
                .map(|k| format!("+{k:#x} {} ours {:02x} theirs {:02x}", ours.names[k], ours.bytes[k], their_ending[k]))
                .collect();
            if !differing.is_empty() {
                return Err(format!("{name} frame {frame}: ending differs:\n  {}", differing.join("\n  ")));
            }
        }
        if let Some(their_kept) = &theirs_line.kept {
            let ours = &game.level.kept.bytes;
            // the tables end at -0x1977 (level 100's walls); from -0x197a on
            // the dump holds the sheets' ports (the recorder's stand-ins)
            let end = their_kept.len().min(0x259b - 0x197a);
            if let Some(k) = (0..end).find(|&k| ours.get(k) != Some(&their_kept[k])) {
                return Err(format!(
                    "{name} frame {frame}: kept differs at -{:#x}: ours {:?} theirs {:02x}",
                    0x259b - k,
                    ours.get(k),
                    their_kept[k]
                ));
            }
        }
        if game.rng.seed != their_seed {
            return Err(format!("{name} frame {frame}: Random's seed ours {} theirs {their_seed}", game.rng.seed));
        }
        let our_sounds: Vec<(i16, i16)> = game.sounds.iter().map(|s| (s.id, s.priority)).collect();
        if our_sounds != *their_sounds {
            return Err(format!("{name} frame {frame}: sounds ours {our_sounds:?} theirs {their_sounds:?}"));
        }
        let list = |text: &str| text.split(';').filter(|q| !q.is_empty()).map(String::from).collect::<Vec<String>>();
        if let Some(their_queue) = &theirs_line.queue {
            // the queue is recorded only after a game frame
            let ours = if game.playing && !game.paused { queue(&game) } else { Vec::new() };
            let theirs = list(their_queue);
            if ours != theirs {
                return Err(format!("{name} frame {frame}: sprite queue\n  ours   {ours:?}\n  theirs {theirs:?}"));
            }
        }
        if let Some(their_drawn) = &theirs_line.drawn {
            let (ours, theirs) = (stamps(&game), list(their_drawn));
            if ours != theirs {
                return Err(format!("{name} frame {frame}: drawing\n  ours   {ours:?}\n  theirs {theirs:?}"));
            }
        }
        frames += 1;
    }
    Ok(frames)
}

#[test]
fn sammy_scenarios_frame_by_frame() {
    let Some(scripts) = common::sammy_scripts() else {
        eprintln!("skipped: Sammy's work folder missing");
        return;
    };
    let Some(dir) = common::work_file("sammy/diff/scenarios") else {
        eprintln!("skipped: no scenarios (re/tools/sammy_frame.py --scenarios)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    names.sort();
    let mut failures = Vec::new();
    for path in names {
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        let text = std::fs::read_to_string(&path).unwrap();
        match run(&name, &text, &scripts) {
            Ok(n) => eprintln!("{name}: {n} frames equal"),
            Err(e) => failures.push(e),
        }
        if first_fail() && !failures.is_empty() {
            break;
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// `SAMMY_FIRST_FAIL=1` stops a test at its first differing run (for
/// planted bugs, `re/tools/mutate.py`: one difference is enough).
fn first_fail() -> bool {
    std::env::var_os("SAMMY_FIRST_FAIL").is_some()
}

/// Every level standing still (`re/tools/sammy_frame.py --sweep` →
/// `re/work/sammy/diff/sweep/`): the net for the enemies. A level that
/// needs a part not ported yet is skipped (and listed), not failed.
#[test]
fn sammy_levels_standing_frame_by_frame() {
    let Some(scripts) = common::sammy_scripts() else {
        eprintln!("skipped: Sammy's work folder missing");
        return;
    };
    let Some(dir) = common::work_file("sammy/diff/sweep") else {
        eprintln!("skipped: no sweep (re/tools/sammy_frame.py --sweep)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    names.sort();
    let (mut failures, mut skipped, mut equal) = (Vec::new(), Vec::new(), 0);
    for path in names {
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        let text = std::fs::read_to_string(&path).unwrap();
        match run(&name, &text, &scripts) {
            Ok(_) => equal += 1,
            Err(e) if e.contains(NOT_PORTED) => skipped.push(e),
            Err(e) => failures.push(e),
        }
        if first_fail() && !failures.is_empty() {
            break;
        }
    }
    eprintln!("{equal} levels equal, {} skipped:\n  {}", skipped.len(), skipped.join("\n  "));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
