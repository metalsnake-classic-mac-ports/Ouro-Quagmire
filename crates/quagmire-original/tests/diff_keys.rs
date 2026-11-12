//! The keys dialog (Set Controls) against the original's routines run in
//! Unicorn (`re/tools/emu_keys.py` → `re/work/diff/keys.txt`): every
//! character's key index (seg2:0x1f5c), every index's character
//! (0x21f8), every frame rect (0x254e) and, for every point of the dialog
//! around the keyboard picture, the key a click picks (0x28b0).

mod common;

use std::collections::BTreeMap;

use quagmire_core::controls::{click_key, frame_rect, index_char, key_index};

#[test]
fn keys_dialog_matches_the_original() {
    let Some(path) = common::work_file("diff/keys.txt") else { return };
    let text = std::fs::read_to_string(path).unwrap();
    let mut clicks = BTreeMap::new();
    let (mut chars, mut indexes, mut rects) = (0, 0, 0);
    for line in text.lines() {
        let f: Vec<i16> = line[2..].split(' ').map(|n| n.parse().unwrap()).collect();
        match &line[..1] {
            "C" => {
                chars += 1;
                let want = (f[1] != 500).then_some(f[1]);
                assert_eq!(key_index(f[0]), want, "char {}", f[0]);
            }
            "I" => {
                indexes += 1;
                assert_eq!(index_char(f[0]), Some(f[1]), "index {}", f[0]);
            }
            "R" => {
                rects += 1;
                let r = frame_rect(f[0]).unwrap();
                assert_eq!((r.top, r.left, r.bottom, r.right), (f[1], f[2], f[3], f[4]), "char {}", f[0]);
            }
            "K" => {
                clicks.insert((f[0], f[1]), f[2]);
            }
            _ => panic!("{line}"),
        }
    }
    assert_eq!((chars, indexes, rects), (256, 44, 44));
    // the dump covers v 20..110, h 220..480
    for v in 20..110 {
        for h in 220..480 {
            assert_eq!(click_key(v, h), clicks.get(&(v, h)).copied(), "click at ({v}, {h})");
        }
    }
    assert!(frame_rect(b'A' as i16).is_none());
}
