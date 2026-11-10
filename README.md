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

Status: analysis of the original, see [NOTES.md](NOTES.md) and
[TODO.md](TODO.md).

## Working on it

The original (`Quagmire.sit`) is not part of this repository. To build the
work folder (`re/work/`, gitignored) with resources, pictures,
disassembly and decompiled C:

    re/tools/prepare_work.sh /path/to/Quagmire.sit

It needs `unar` and Ghidra (Homebrew) and the shared tools in
`../ouro-tools` (or `OURO_TOOLS`).
