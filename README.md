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
- `quagmire`: the program, `ouro-quagmire` (SDL3): both games

The screens all Ouro ports share (the game library, the file browser)
come from [ouro-framework](https://github.com/metalsnake-classic-mac-ports/ouro-framework),
checked out next to this repository (`../ouro-framework`):

      cargo run --release --bin ouro-quagmire
      cargo test

The program starts in the game library: Quagmire and Sammy the Cyclebot,
the one played last chosen (Return continues it), each drawn in its
game's style. Esc on either game's title goes back to it.

**Packs and fan datasets.** Both games' data,
`data/ouro-quagmire-data.zip` and `data/ouro-sammy-data.zip` (PNG, WAV,
text), are built into the program. More packs are added in the library:
drop an Ouro pack (a zip with its `pack.txt`) on the window, or choose
"Add from a file..." (a file browser that works in full screen and with
a gamepad). An added pack is a dataset of the game its `pack.txt` names
(`game Sammy the Cyclebot`, else Quagmire; `name ...` for its name); when
switched on (Space), its files are loaded over the game's pack. They are
kept in the settings folder (`Ouro Quagmire/packs/`). The originals
took no add-on files, so the library adds only Ouro packs.
`OURO_PREFS=<folder>` keeps the settings, records, kept games and packs in
another folder instead of SDL's preference folder (for tests or a fresh
start).

A pack on the command line, in `QUAGMIRE_DATA` or named
`ouro-quagmire-data.zip` next to the program starts that pack directly,
without the library (as do `--level N` and `--screenshot`). It is
made from the original application (`re/tools/prepare_work.sh` puts it
into `re/work/orig/`):

      cargo run --release --bin ouro-quagmire-extract -- re/work/orig/Quagmire.rsrc data/ouro-quagmire-data.zip

SDL3 comes from Homebrew on macOS (`brew install sdl3`).

The tests against the original are skipped when `re/work` is missing.

## Sammy the Cyclebot

Quagmire's sequel (Tony Small, 1995) is ported in the same workspace and
chosen in the game library: Play starts a new game, "Title and menu" its
menu over the title - New Game, Levels (any of the 100, with your times),
Options (sound, scaling, full screen, the keys), the original's Help. In play Esc opens the menu. Its pack is made from Sammy's application
(MacBinary or resource fork) by the same tool; with a pack on the command
line the game plays it directly:

      cargo run --release --bin ouro-quagmire-extract -- re/work/sammy/files/Sammy.bin ouro-sammy-data.zip
      cargo run --release --bin ouro-quagmire -- ouro-sammy-data.zip [--level N]

The keys are Quagmire's (one setting for both games); the mouse or a
gamepad's right stick aims, its button fires. As in all Ouro ports the
deaths are counted instead of lives; leaving the game keeps it for
Continue, and Backspace (a pad's Back) opens the timeline to rewind.

An update of the port keeps Continue, the timeline and the level
records. A saved game it cannot read (one from a newer version) is not
overwritten: it is kept as `continue.unreadable` in the settings folder.

## Working on it

The original (`Quagmire.sit`) is not part of this repository. To build the
work folder (`re/work/`, gitignored) with resources, pictures,
disassembly and decompiled C:

    re/tools/prepare_work.sh /path/to/Quagmire.sit

It needs `unar` and Ghidra (Homebrew) and the shared tools in
`../ouro-tools` (or `OURO_TOOLS`).

When a change to the game's state makes the test
`the_saved_state_keeps_its_shape` fail, see `save.rs`: an added field
with `#[serde(default)]` only needs `OURO_BLESS=1 cargo test`, anything
else a new save format with a conversion step.

## Credits
Quagmire © 1993 Tony Small (CelluSoft). Title screen: Trevor Powell
(Infini-D); background textures: Synesthesia; many of the digitized
sounds: Sound Library 2000; Sound Tool and Monitor Tool © 1993 Andrew
Welch / Ambrosia Software. The game data in `data/` is theirs; this
project is not affiliated with them.

## License
The code is free software under the GNU General Public License, version 3
or later (see [LICENSE](LICENSE)). The game data in `data/` (pictures,
sounds, levels) is not covered by it: it belongs to the authors of the
original game.
