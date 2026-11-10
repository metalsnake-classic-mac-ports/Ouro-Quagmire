//! Shared by the differential tests: where the work folder is, and
//! skipping when it is missing (the original is not in the repository).

use std::path::PathBuf;

/// `re/work` of the repository.
pub fn work() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../re/work")
}

/// The file under `re/work`, or `None` (and a note) when it is missing.
pub fn work_file(rel: &str) -> Option<PathBuf> {
    let p = work().join(rel);
    if p.exists() {
        Some(p)
    } else {
        eprintln!("skipped: {} missing (run re/tools/prepare_work.sh and the emu tools)", p.display());
        None
    }
}

/// The level scripts read from the original's CODE 5.
#[allow(dead_code)]
pub fn scripts() -> Option<Vec<quagmire_core::level::Script>> {
    let app = work_file("orig/Quagmire.rsrc")?;
    let file = std::fs::read(app).unwrap();
    let res = quagmire_original::resfork::Resources::parse(&quagmire_original::resfork::fork_of(&file)).unwrap();
    let code5 = res.get(b"CODE", 5).unwrap();
    Some(quagmire_original::levels::extract(&code5[4..]).unwrap())
}
