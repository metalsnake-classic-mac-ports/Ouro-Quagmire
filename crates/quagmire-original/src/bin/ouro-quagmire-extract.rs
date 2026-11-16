//! Converts the original Quagmire application - or its sequel Sammy the
//! Cyclebot, told by its `tPIC` pictures - into the port's data pack
//! (`quagmire_data::pack`).
//!
//! Usage: ouro-quagmire-extract <Quagmire or Sammy (AppleDouble .rsrc, MacBinary or fork)> <pack.zip>

use quagmire_original::{pack, resfork};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: ouro-quagmire-extract <Quagmire.rsrc> <ouro-quagmire-data.zip>");
        std::process::exit(2);
    }
    let file = std::fs::read(&args[1]).unwrap_or_else(|e| die(&format!("{}: {e}", args[1])));
    let res = resfork::Resources::parse(&resfork::fork_of(&file)).unwrap_or_else(|e| die(&e.to_string()));
    let sammy = !res.ids(b"tPIC").is_empty();
    let files = if sammy { pack::build_sammy(&res) } else { pack::build(&res) }.unwrap_or_else(|e| die(&e.to_string()));
    let zip = quagmire_data::pack::write_zip(&files);
    std::fs::write(&args[2], &zip).unwrap_or_else(|e| die(&format!("{}: {e}", args[2])));
    println!("{}: {} files, {} bytes", args[2], files.len(), zip.len());
}

fn die(msg: &str) -> ! {
    eprintln!("ouro-quagmire-extract: {msg}");
    std::process::exit(1);
}
