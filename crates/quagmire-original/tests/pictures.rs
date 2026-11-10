//! The Rust PICT and ppat decoders against the Python ones
//! (`ouro-tools/re/pict.py` / `ppat.py` → `re/work/png`, made by
//! `re/tools/prepare_work.sh`): every picture and pattern pixel for pixel.
//! The Python renderer's level 1 is checked against a screenshot of the
//! original (NOTES.md, "Drawing a level").

mod common;

use quagmire_original::{pict, ppat, resfork};

fn png_rgb(path: &std::path::Path) -> (usize, usize, Vec<[u8; 3]>) {
    let mut d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap()));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).unwrap();
    let n = info.color_type.samples();
    let px = buf[..info.buffer_size()].chunks_exact(n).map(|c| [c[0], c[1 % n], c[2 % n]]).collect();
    (info.width as usize, info.height as usize, px)
}

#[test]
fn pictures_and_patterns_match_the_python_renderer() {
    let (Some(app), Some(png_dir)) = (common::work_file("orig/Quagmire.rsrc"), common::work_file("png")) else { return };
    let res = resfork::Resources::parse(&resfork::fork_of(&std::fs::read(app).unwrap())).unwrap();
    let mut n = 0;
    for (ty, decode) in [(b"PICT", 0), (b"ppat", 1)] {
        for id in res.ids(ty) {
            let data = res.get(ty, id).unwrap();
            let (w, h, rgb) = if decode == 0 {
                let p = pict::render(data).unwrap();
                assert!(p.notes.is_empty(), "PICT {id}: {:?}", p.notes);
                (p.width, p.height, p.rgb)
            } else {
                let p = ppat::decode(data).unwrap();
                (p.width, p.height, p.rgb)
            };
            let name = format!("{}_{id}.png", std::str::from_utf8(ty).unwrap());
            let (pw, ph, prgb) = png_rgb(&png_dir.join(&name));
            assert_eq!((w, h), (pw, ph), "{name}");
            let diff = rgb.iter().zip(&prgb).filter(|(a, b)| a != b).count();
            assert_eq!(diff, 0, "{name}: {diff} pixels differ");
            n += 1;
        }
    }
    assert_eq!(n, 59 + 8);
}
