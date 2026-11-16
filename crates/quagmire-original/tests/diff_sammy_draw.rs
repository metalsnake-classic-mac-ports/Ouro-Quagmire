//! Sammy the Cyclebot's level drawing against the original's: CODE 2
//! 0x40bc run in Unicorn after New Game's build (`re/tools/sammy_draw.py`
//! → `re/work/sammy/diff/draw.txt`, seed 1, levels 1-100): every QuickDraw
//! call in order - CopyMask and CopyBits with their sheets and rects,
//! SetPort, MoveTo, ForeColor, LineTo, the name box.

mod common;

use common::Preset;

use quagmire_core::draw_sammy::{Buffer, Paint, Port, still_parts};
use quagmire_core::rect::Rect;

fn rect(r: Rect) -> String {
    format!("({}, {}, {}, {})", r.top, r.left, r.bottom, r.right)
}

/// The calls as the recorder writes them.
fn lines(paints: &[Paint]) -> Vec<String> {
    let mut out = Vec::new();
    for p in paints {
        match *p {
            Paint::SetPort(Port::Level) => out.push("SetPort level".to_string()),
            Paint::SetPort(Port::Window) => out.push("SetPort window".to_string()),
            Paint::Background(pattern) => out.push(format!("Background ppat {pattern}")),
            Paint::Mask { sheet, mask, src, mask_rect, dst } => {
                out.push(format!("CopyMask PICT {sheet} PICT {mask} level {} {} {}", rect(src), rect(mask_rect), rect(dst)))
            }
            Paint::Save { buffer, src, dst } => {
                let name = match buffer {
                    Buffer::Items => "g-0x1942",
                    Buffer::LockWall => "g-0x193e",
                    Buffer::TrapDoors => "g-0x193a",
                };
                out.push(format!("CopyBits level {name} {} {} mode 0", rect(src), rect(dst)));
            }
            Paint::Line { from, to, color } => {
                out.push(format!("MoveTo {} {}", from.0, from.1));
                out.push(format!("ForeColor {color}"));
                out.push(format!("LineTo {} {}", to.0, to.1));
            }
            Paint::NameBox => out.push("NameBox".to_string()),
            Paint::Present => out.push("CopyBits level window (0, 0, 480, 640) (0, 0, 480, 640) mode 0".to_string()),
        }
    }
    out
}

fn compare(recording: &str, preset: Preset) {
    let (Some(scripts), Some(path)) = (common::sammy_scripts(), common::work_file(recording)) else {
        return;
    };
    let text = std::fs::read_to_string(path).unwrap();
    let mut recorded: Vec<(i16, Vec<String>)> = Vec::new();
    for line in text.lines() {
        if let Some(number) = line.strip_prefix("level ") {
            recorded.push((number.parse().unwrap(), Vec::new()));
        } else {
            recorded.last_mut().unwrap().1.push(line.trim().to_string());
        }
    }
    assert_eq!(recorded.len(), 100);
    let mut calls = 0;
    for (number, original) in &recorded {
        let mut level = common::sammy_level(&scripts[*number as usize - 1], 1, preset);
        let ours = lines(&still_parts(&mut level));
        for (k, (a, b)) in ours.iter().zip(original).enumerate() {
            assert_eq!(a, b, "level {number} {preset:?} call {k}");
        }
        assert_eq!(ours.len(), original.len(), "level {number} {preset:?}: number of calls");
        calls += ours.len();
    }
    eprintln!("{preset:?}: {calls} calls compared");
}

#[test]
fn every_level_draws_as_the_original() {
    compare("sammy/diff/draw.txt", Preset::None);
}

/// In a game under way (sammy_levels.py --preset game): every level
/// solved (the lock's buttons shown pressed), the even walls gone.
#[test]
fn every_level_draws_as_the_original_in_a_game_under_way() {
    compare("sammy/diff/draw_game.txt", Preset::Game);
}
