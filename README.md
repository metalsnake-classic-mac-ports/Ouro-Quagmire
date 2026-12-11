# <img src="docs/site/robot.png" alt="" width="11" height="44"> Quagmire and Sammy the Cyclebot
Mac games by Tony Small (CelluSoft): Quagmire, 1993, and its sequel Sammy
the Cyclebot, 1995; shareware.
Website: https://metalsnake-classic-mac-ports.github.io/Ouro-Quagmire/

![Level 9 of Quagmire in Ouro Quagmire](docs/site/quagmire-level9.png)

## About this project

Ouro Quagmire: a new implementation of Quagmire and Sammy the Cyclebot in
Rust, for macOS, Windows and Linux. The rules come from the originals' 68k
code (Quagmire 1.0, Sammy 1.1) and are checked against it: their routines
run in Unicorn next to the port, and both have to compute the same, case by
case. The game data comes from the original Mac versions and is converted
into data packs (PNG, WAV and text). The gameplay should stay as close to
the originals as possible, with optional modern extensions.

Part of *MetalSnake's Classic Mac Ports*; "Ouro" (from Ouroboros) is the
name these ports share.

Both games are playable, see [TODO.md](TODO.md) for what is still open
and [NOTES.md](NOTES.md) / [NOTES-Sammy.md](NOTES-Sammy.md) for how the
originals work.

## Installing
With [Homebrew](https://brew.sh) (macOS, Linux on x86-64 and ARM64):

    brew install metalsnake-classic-mac-ports/games/ouro-quagmire
    ouro-quagmire

On Windows (10 or newer, x64), download `ouro-quagmire-windows-x64.zip`
from the [latest release](https://github.com/metalsnake-classic-mac-ports/Ouro-Quagmire/releases/latest),
unpack it and start `ouro-quagmire.exe`. It is not signed: the first
time, Windows asks you to confirm (More info, Run anyway).

The Windows and Linux versions are built and started by the tests, but
nobody has played them yet, and the gamepad has not been tried with a
real controller: please open an issue if something does not work.

## Playing
The program starts in the game library, which lists Quagmire and Sammy the
Cyclebot, each drawn in its game's style. The game played last is chosen,
and Return continues it. Play starts a new game; "Title and menu" opens the
game's title with its menu: New Game, Levels (any level, with your times),
Options (sound, scaling, full screen, packs added on or off, the keys), the original's Help and
Quit. Esc on a game's title goes back to the library.

As in all Ouro ports, the deaths are counted instead of lives, leaving a
game keeps it for Continue, and Backspace (a pad's Back) opens the timeline
to rewind.

Keys, the same for both games, as in the originals (they can be changed in
the options, Set Controls):

| Key | Action |
|---|---|
| A / D | Left / right |
| W | Up (climb a ladder) |
| S | Down, duck |
| Space | Jump |
| Q | Special: teleporters; Sammy also flies, hooks onto a wire, picks up and reads with it |
| Mouse | Aim (up and down); the button throws |
| Option S | Game speed (the original's hidden key) |
| Backspace | Rewind: the timeline of snapshots |
| Esc | The menu (the game is kept for Continue) |

With a gamepad, the D-pad or the left stick moves, the right stick aims and
the right trigger throws.

An update of the port keeps Continue, the timeline and the level
records. A saved game it cannot read (one from a newer version) is not
overwritten: it is kept as `continue.unreadable` in the settings folder.

### Packs and fan datasets
Both games' data, `data/ouro-quagmire-data.zip` and
`data/ouro-sammy-data.zip` (PNG, WAV, text), are built into the program.
More packs are added in the library: drop an Ouro pack on the window, or
choose "Add from a file..." (a file browser that works in full screen and
with a gamepad). An Ouro pack is a zip with a `pack.toml` that names its
game, its name, version, authors and licence (the format of the Ouro
ports, described in ouro-packs' FORMAT.md). It is checked when added: it
may only replace the game's own files (pictures, sounds, texts), and the
library says what is wrong if it does not. A pack's pictures are at the
original's size or, for more detail, at 2 or 4 times it (`scale` in
`pack.toml`, the same for all its pictures). When switched
on (Space), its files are loaded over the game's pack; a pack added is
switched on at once, unless Options → Packs Added says Left Off. A newer
version of a pack replaces the older one. Packs are kept in the settings
folder (`Ouro Quagmire/packs/`).

"Get packs online..." shows the packs of the pack library
(github.com/metalsnake-classic-mac-ports/ouro-packs; every pack there was
checked and approved) for the game chosen: each with its preview,
authors, licence, size and description, marked when installed or when a
newer version is there (Update). Return or the button installs it, with
the same checks as a pack added by hand. A pack installed from the
library that it no longer has is listed as withdrawn; it stays installed
(switch it off in the game library if you like). The game goes online
only on this screen. Not yet: level packs. The originals took no add-on files, so the library adds only
Ouro packs.

With a pack of larger pictures switched on, the game draws at that size
(the largest of the packs on); the game's own pictures, and those of
packs at a smaller size, are enlarged pixel for pixel. Options → Scaling
then works on the finer picture: "Whole multiples" enlarges it by whole
steps of its own pixels, so it stays sharp but steps are coarser (a
picture twice the size may be shown at its size in a window where the
original would be enlarged 3 times); "Fill the window" fills the window
and smooths the picture where the size is not a whole multiple; "Original
size" shows one pixel of the original per point of the screen, the
detail on a high-resolution (Retina) screen.

`OURO_PREFS=<folder>` keeps the settings, records, kept games and packs in
another folder instead of SDL's preference folder (for tests or a fresh
start).
`OURO_PACKS_INDEX=<url>` reads the pack library's index from another
address (for tests with a library of one's own; plain HTTP only from this
computer).

## Building

You need Rust (via [rustup](https://rustup.rs)) and SDL3 (macOS:
`brew install sdl3`). The workspace:

- `quagmire-core`: the game logic, no I/O
- `quagmire-data`: the game's data files (`levels.txt` ...)
- `quagmire-original`: reads the original application and holds the
  differential tests against it; `ouro-quagmire-extract` converts it
  into the data pack
- `quagmire`: the program, `ouro-quagmire` (SDL3): both games

The screens all Ouro ports share (the game library, the file browser)
come from [ouro-framework](https://github.com/metalsnake-classic-mac-ports/ouro-framework),
checked out next to this repository (`../ouro-framework`):

      git clone https://github.com/metalsnake-classic-mac-ports/ouro-framework
      git clone https://github.com/metalsnake-classic-mac-ports/Ouro-Quagmire
      cd Ouro-Quagmire
      cargo test
      cargo run --release --bin ouro-quagmire

Without Homebrew (older Macs, Linux, Windows) Cargo can build SDL3 itself
and link it into the game; it needs CMake and a C compiler (on Linux also
the development files of X11/Wayland, ALSA/PulseAudio/PipeWire; the
website lists the packages):

      cargo run --release --bin ouro-quagmire --features sdl3/build-from-source-static

A pack on the command line, in `QUAGMIRE_DATA` or named
`ouro-quagmire-data.zip` next to the program starts that pack directly,
without the library (as do `--level N` and `--screenshot`).

`ouro-quagmire-extract` makes the packs from the original applications:
Quagmire's (`re/tools/prepare_work.sh` puts it into `re/work/orig/`) and
Sammy's (MacBinary or resource fork):

      cargo run --release --bin ouro-quagmire-extract -- re/work/orig/Quagmire.rsrc data/ouro-quagmire-data.zip
      cargo run --release --bin ouro-quagmire-extract -- re/work/sammy/files/Sammy.bin ouro-sammy-data.zip
      cargo run --release --bin ouro-quagmire -- ouro-sammy-data.zip [--level N]

The tests against the original are skipped when `re/work` is missing.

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
Welch / Ambrosia Software. Sammy the Cyclebot © 1995 Tony Small
(CelluSoft). The game data in `data/` is theirs; this project is not
affiliated with them.

## License
The code is free software under the GNU General Public License, version 3
or later (see [LICENSE](LICENSE)). The game data in `data/` (pictures,
sounds, levels) is not covered by it: it belongs to the authors of the
original game.
