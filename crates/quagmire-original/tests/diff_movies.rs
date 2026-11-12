//! The story sequences against the original (re/tools/emu_movie.py runs
//! each movie routine of CODE 4 in Unicorn and records its QuickDraw
//! calls, waits, fades and sounds: re/work/diff/movies/NAME.txt). The
//! port: the scripts read out of CODE 4 (quagmire_original::movies), run
//! by the movie engine (quagmire_core::movie::events). Every line must be
//! the same.

mod common;

use quagmire_core::movie::{Event, events};
use quagmire_core::rect::Rect;

fn r(r: &Rect) -> String {
    format!("{},{},{},{}", r.top, r.left, r.bottom, r.right)
}

/// Python's repr of a string, as the recorder prints it.
fn py_repr(s: &str) -> String {
    let q = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut out = String::from(q);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            c if c == q => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out.push(q);
    out
}

fn line(e: &Event) -> String {
    match e {
        Event::Wait(t) => format!("wait {t}"),
        Event::FadeOut(n) => format!("fade_out {n}"),
        Event::FadeIn(n) => format!("fade_in {n}"),
        Event::Sound { id, priority } => format!("sound {id} {priority}"),
        Event::Fill { port, rect, pattern } => format!("fill {} {} {pattern}", port.name(), r(rect)),
        Event::Frame { port, rect, color } => format!("frame {} {} {color}", port.name(), r(rect)),
        Event::Copy { from, to, src, dst } => format!("copy {}>{} {} {}", from.name(), to.name(), r(src), r(dst)),
        Event::Mask { sheet, mask, to, src, mask_rect, dst } => format!("mask {}:{}>{} {} {} {}", sheet.name(), mask.name(), to.name(), r(src), r(mask_rect), r(dst)),
        Event::Text { port, h, v, size, color, text, .. } => format!("text {} {h},{v} {size} {color} {}", port.name(), py_repr(text)),
    }
}

#[test]
fn movies() {
    let Some(scripts) = common::movies() else { return };
    let mut failed = Vec::new();
    for s in &scripts {
        let Some(path) = common::work_file(&format!("diff/movies/{}.txt", s.name)) else { return };
        let want: Vec<String> = std::fs::read_to_string(path).unwrap().lines().map(str::to_string).collect();
        let got: Vec<String> = events(s).unwrap().iter().map(line).collect();
        if let Some(k) = (0..want.len().max(got.len())).find(|&k| want.get(k) != got.get(k)) {
            let from = k.saturating_sub(3);
            failed.push(format!(
                "{}: line {} of {} / {}\n  original: {:?}\n  port:     {:?}",
                s.name,
                k + 1,
                want.len(),
                got.len(),
                &want[from..(k + 3).min(want.len())],
                &got[from..(k + 3).min(got.len())]
            ));
        } else {
            eprintln!("{}: {} lines equal", s.name, want.len());
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
