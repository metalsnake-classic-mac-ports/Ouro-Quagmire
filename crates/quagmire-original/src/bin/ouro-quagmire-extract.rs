//! Converts the original Quagmire application into the port's data.
//! For now it writes the level scripts.
//!
//! Usage: ouro-quagmire-extract <Quagmire (AppleDouble .rsrc, MacBinary or fork)> <out dir>

use std::path::PathBuf;

use quagmire_original::{levels, resfork};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: ouro-quagmire-extract <Quagmire.rsrc> <out dir>");
        std::process::exit(2);
    }
    let file = std::fs::read(&args[1]).unwrap_or_else(|e| die(&format!("{}: {e}", args[1])));
    let res = resfork::Resources::parse(&resfork::fork_of(&file)).unwrap_or_else(|e| die(&e.to_string()));
    let code5 = res.get(b"CODE", 5).unwrap_or_else(|e| die(&e.to_string()));
    let scripts = levels::extract(&code5[4..]).unwrap_or_else(|e| die(&e.to_string()));
    let out = PathBuf::from(&args[2]);
    std::fs::create_dir_all(&out).unwrap_or_else(|e| die(&e.to_string()));
    std::fs::write(out.join("levels.txt"), quagmire_data::levels::write(&scripts)).unwrap_or_else(|e| die(&e.to_string()));
    println!("{} levels", scripts.len());
}

fn die(msg: &str) -> ! {
    eprintln!("ouro-quagmire-extract: {msg}");
    std::process::exit(1);
}
