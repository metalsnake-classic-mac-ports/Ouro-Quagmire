# Quagmire

Mac game by Tony Small (CelluSoft), 1993, shareware.

# About this project

Ouro Quagmire: a new implementation of Quagmire in Rust, for macOS,
Windows and Linux. The rules come from the original's 68k code (version
1.0) and are checked against it: its routines run in Unicorn next to the
port, and both have to compute the same, case by case. The game data
comes from the original Mac version and is converted into a data pack
(PNG, WAV and text). The gameplay should stay as close to the original as
possible, with optional modern extensions.

Part of *MetalSnake's Classic Mac Ports*; "Ouro" (from Ouroboros) is the
name of these ports: the old game in a new skin.

Status: analysis of the original and the first parts of the port (the
level builder), see [NOTES.md](NOTES.md) and [TODO.md](TODO.md).

## Building

You need Rust (via [rustup](https://rustup.rs)). The workspace:

- `quagmire-core`: the game logic, no I/O
- `quagmire-data`: the game's data files (`levels.txt` ...)
- `quagmire-original`: reads the original application and holds the
  differential tests against it; `ouro-quagmire-extract` converts it
  into the data pack
- `quagmire`: the game, `ouro-quagmire` (SDL3; for now a level viewer:
  ← → change the level)

      cargo run --release --bin ouro-quagmire-extract -- re/work/orig/Quagmire.rsrc re/work/ouro-quagmire-data.zip
      cargo run --release --bin ouro-quagmire -- re/work/ouro-quagmire-data.zip
      cargo test

SDL3 comes from Homebrew on macOS (`brew install sdl3`).

The tests against the original are skipped when `re/work` is missing.

## Working on it

The original (`Quagmire.sit`) is not part of this repository. To build the
work folder (`re/work/`, gitignored) with resources, pictures,
disassembly and decompiled C:

    re/tools/prepare_work.sh /path/to/Quagmire.sit

It needs `unar` and Ghidra (Homebrew) and the shared tools in
`../ouro-tools` (or `OURO_TOOLS`).
