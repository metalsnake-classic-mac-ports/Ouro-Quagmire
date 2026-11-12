//! The story sequences (CODE 4, NOTES.md "Story sequences"): their scripts
//! as data ([`script`]) and the engine that plays them.

pub mod engine;
pub mod script;

pub use engine::{Event, Pic, events};
pub use script::{Arg, Cmd, Op, Script, Val};
