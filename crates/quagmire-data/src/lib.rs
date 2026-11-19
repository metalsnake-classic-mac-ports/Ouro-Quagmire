//! Quagmire's game data as the port reads it: ordinary text and picture
//! files, written by `ouro-quagmire-extract` from the original.

pub mod font;
pub mod frames;
pub mod levels;
pub mod movies;
pub mod pack;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Corrupt(String),
}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn corrupt(s: impl Into<String>) -> Error {
    Error::Corrupt(s.into())
}
