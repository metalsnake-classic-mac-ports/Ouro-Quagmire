# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Packs with pictures at 2 or 4 times the original's size (`scale` in `pack.toml`): the
  game draws at the size of the largest pack switched on, everything else enlarged pixel
  for pixel; menus, levels, story sequences, help, notes, Continue and the timeline
  included. A game kept at one size continues at another when packs are switched on or
  off.

### Changed

- On high-resolution screens (Retina) the window is drawn at the screen's own pixels: the
  picture and the texts are sharper, and whole-multiple scaling has finer steps.
- Scaling to fill the window smooths the picture where it is not a whole multiple of its
  size (it was blocky before).
- With a pack of larger pictures, whole-multiple scaling goes by the picture's own pixels:
  it stays sharp, in coarser steps.
- The options page describes the scaling chosen: whole multiples stay sharp, so with a
  high-res pack the picture may be smaller; Fill the window shows it larger, smoothed.
- Drawing is faster, at the original's size too.

## [0.2.0] - 2026-12-10

Fan packs: the Ouro pack format and the pack library online. Built with
[ouro-framework](https://github.com/metalsnake-classic-mac-ports/ouro-framework) 0.4.0.

### Added

- "Get packs online..." in the game library: the approved packs of the pack library for the
  game chosen, with preview, authors, licence, size and description; installs and updates
  them with the same checks as a pack added by hand. Packs installed from the library that
  it no longer has are listed as withdrawn.
- Options → Packs Added: a pack added in the game library is switched on at once (as
  before), or left off.
- `--catalogue quagmire|sammy` prints the list of the game's files and picture sizes that
  fan packs are checked against, for the pack library.

### Changed

- Packs are now Ouro packs with a `pack.toml` (name, version, authors, licence, game), the
  format shared by all Ouro ports. They are checked when added; the library says what is
  wrong with a pack it refuses. A newer version of a pack replaces the older one.

### Removed

- Packs with only a `pack.txt` (made before) are no longer read.

## [0.1.0] - 2026-12-02

The first release: Quagmire (1993) and Sammy the Cyclebot (1995) in one program.
Built with [ouro-framework](https://github.com/metalsnake-classic-mac-ports/ouro-framework)
0.2.0, the screens shared by all Ouro ports; building from source needs it next to
the port (see the README). Played on macOS only: the Windows and Linux builds
are built and started by the tests, but nobody has played them yet.

### Added

- Quagmire: all 50 levels, the story movies, the title with its credits sign, the help
  pages, sound; the rules from the original's 68k code, checked against it.
- Sammy the Cyclebot: all 100 levels, the ending, the help, the notes Sammy reads (the
  story and the locks' riddles), sound; flying, wires, locks, teleporters and the
  enemies of the original.
- A game library to choose the game; Ouro packs (fan datasets) can be added to it.
- Menus in each game's own materials: Quagmire's in the riveted steel and blue metal of
  its title's logo, Sammy's like its high score list and help window (its Star Trek
  font, yellow on navy, the help's yellow and green lines and small Sammys).
- As in every Ouro port: deaths counted instead of lives, a level selection with your
  best, first and latest times, Continue where you left, and Backspace to rewind along
  a timeline of snapshots.
- Options: keys and gamepad buttons (Set Controls), sound, scaling (whole multiples,
  filling the window, or the original size) and full screen.
- A gamepad: the D-pad or the left stick moves, the right stick aims, the right trigger
  throws. Not tried with a real controller yet.
- While a game runs the mouse belongs to it: the cursor is hidden and kept in the window,
  so a throw beside the picture does not switch to another program.
- Sammy picks up bottles and other items a little further from his middle; the original
  takes them only from a strip 2 pixels wide.
- `ouro-quagmire --version` and `--help`.
- `OURO_PREFS=<folder>` keeps the settings, records, kept games and packs in that
  folder instead of the usual one (for tests or a fresh start).

[Unreleased]: https://github.com/metalsnake-classic-mac-ports/Ouro-Quagmire/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/metalsnake-classic-mac-ports/Ouro-Quagmire/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/metalsnake-classic-mac-ports/Ouro-Quagmire/releases/tag/v0.1.0
