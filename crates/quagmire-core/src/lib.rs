//! Quagmire's game logic, ported from the original's 68k code (THINK
//! Pascal, 1993). Pure and deterministic: no I/O; one call of the frame
//! routine is one pass of the original's main loop (seg5:0x6b4c).
//! Addresses in comments are the original's (`segN:0xOFFSET`, A5 offsets
//! of globals as `-0x…`); see NOTES.md.

mod bonus;
pub mod draw;
pub mod draw_sammy;
pub mod enemies;
pub mod game;
pub mod input;
mod items;
pub mod movie;
pub mod level;
mod ladder;
mod projectile;
mod teleport;
pub mod random;
mod real;
pub mod rect;
mod robot;
pub mod sammy;
mod sammy_enemies;
pub mod sammy_ending;
mod sammy_flight;
mod sammy_lock;
mod sammy_shots;
