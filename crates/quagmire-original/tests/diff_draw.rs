//! The still parts of a level against the original's drawing: seg2:0x5f2
//! run in Unicorn after the builder (`re/tools/emu_draw.py` →
//! `re/work/diff/draw.txt`, every CopyMask until the name box, seed 1,
//! `-0x856` = the set id): sheet, source and destination rects, in order.
//! The teleporter domes come after the name box and are not recorded.

mod common;

use quagmire_core::draw::{SMALL_ITEMS, still_parts};
use quagmire_core::level::Level;
use quagmire_core::random::Random;

fn rect(s: &str) -> [i16; 4] {
    let v: Vec<i16> = s.trim_matches(|c| c == '(' || c == ')').split(", ").map(|x| x.parse().unwrap()).collect();
    [v[0], v[1], v[2], v[3]]
}

#[test]
fn still_parts_match_the_original_drawing() {
    let (Some(scripts), Some(path)) = (common::scripts(), common::work_file("diff/draw.txt")) else { return };
    let text = std::fs::read_to_string(path).unwrap();
    let mut recorded: std::collections::BTreeMap<i16, Vec<(i16, [i16; 4], [i16; 4])>> = Default::default();
    for line in text.lines() {
        // 1 src 133 mask 134 dst screen srect (0, 0, 8, 29) mrect (...) drect (...) site ada
        let lv: i16 = line.split(' ').next().unwrap().parse().unwrap();
        let src: i16 = line.split(" src ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
        let get = |key: &str| rect(line.split(key).nth(1).unwrap().split(')').next().unwrap());
        assert_eq!(get(" srect "), get(" mrect "));
        recorded.entry(lv).or_default().push((src, get(" srect "), get(" drect ")));
    }
    let mut n = 0;
    for s in &scripts {
        let mut level = Level::default();
        level.clear();
        level.build(s, s.world.set, &mut Random::new(1));
        let mine: Vec<(i16, [i16; 4], [i16; 4])> = still_parts(&mut level)
            .into_iter()
            .filter(|b| b.sheet != SMALL_ITEMS)
            .map(|b| (b.sheet, [b.src.top, b.src.left, b.src.bottom, b.src.right], [b.dst.top, b.dst.left, b.dst.bottom, b.dst.right]))
            .collect();
        let theirs = recorded.get(&s.number).cloned().unwrap_or_default();
        assert_eq!(mine.len(), theirs.len(), "level {}", s.number);
        for (k, (a, b)) in mine.iter().zip(&theirs).enumerate() {
            assert_eq!(a, b, "level {} copy {k}", s.number);
        }
        n += mine.len();
    }
    eprintln!("{n} copies compared");
}
