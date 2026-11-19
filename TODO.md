# TODO

Open work only; what is done is in NOTES.md, BUGS.md and the git history.

## Watch the original
- [ ] Sound: record a run with `SS_SOUND_FILE` (check it plays)
- [ ] Pause, Abort Game, the registration form (⌘P twice in the
      menus?); a level end
- [ ] Measure a frame in the emulator (a memory read of `-0x5b4` and the
      frame rate) - needs a peek command or a debug build
- [ ] The monitor's short clicks were sometimes not taken (the movie skip
      works with a short click by hand; Help went through all four pages at
      once)
- [ ] Port: Help shows 180, 151, 181; the original (seg5:0x5b8a) also shows
      182 "About The Author" as the fourth page (`menu.rs` `HELP`)
- [ ] The 16-colour-palette sprites (135, 139, 142, 146, 154) on screen: which
      standard colours QuickDraw picks (only the yellow is seen: index 5)

## Reverse engineering
- [ ] Seed Ghidra with routine starts from `link a6` (seg2 shows only 8 functions)
- [ ] More scenarios: every level once (random keys, fixed seeds), items, every enemy
      kind; the dump to cover all state the port keeps (enemy fields, items, score)

## Port rules (CLAUDE.md, "How every port plays", 2026-11-12)
- [ ] Level selection: the same layout in every Ouro port (S.C.Out and Harry to follow
      Quagmire's: list left with ticks, start view and first / best / latest time right)
- [ ] Fan datasets (CLAUDE.md rule 8): graphics in higher resolution and with more
      animation steps, sounds, levels with higher limits (10 platforms, 7 enemies, 6 items,
      5 movers, 3 teleporters, 50 levels...), a config file in the format shared by the
      ports; loading from the pack library later. Done: every frame a file of its own
      (`frames.txt`, `frames/GROUP/NAME.png`), drawn from on loading. Next: frames in a
      whole multiple of their size (a renderer above 512 × 364), frames for facing left
      (`robot/stand-left.png`, else mirrored), more animation steps between two of the
      game's (`roll-1+1.png`, `roll-1+2.png`... shown between game frames, rule 7), the
      dataset's config file (name, author, licence, version, limits), a dataset folder
      (a zip is loaded over the pack since 2026-11-19: the game library); then the sheets
      can leave the pack

## Port
- [ ] Level tests: the enemies' second rect (+0x26, bomb and slicer) and the movers prepared
      by seg2:0x53e are not in the recording yet (emu_levels.py: dump them)
- [ ] Story sequences: watch one after a level in the window (after level 10); the
      intro is compared (NOTES.md, "Story sequences" in the port's part)
- [ ] The emulator's System 7.5 disk without fonts (empty Fonts folder): add New York,
      Helvetica, Times (from a System 7.5 install) to compare the captions' fonts;
      and find out why its recording shows no palette fades (8-bit screen)
- [ ] Gamepad: try it with a real pad (aim speed, dead zone, the menus); maybe later
      shared by all ports in a common Ouro framework
- [ ] Hazards while the robot appears or enters a dome (states 1, 50: no harm) -
      not reached by a scenario yet
- [ ] Tests still to reach: riding a mover's feet rect, a horizontal mover hitting its
      end exactly; up at a ladder's top with no projectiles (the snap without a ladder
      found); a projectile hitting the robot itself

## Game library (ouro-framework; decided 2026-11-19)
- [ ] While a file is dragged over the window: the drop overlay of the mockup (SDL3's
      drop position events)
- [ ] Saves across versions: a version in the save, or a conversion, so an update keeps
      Continue (a save of 2026-11-13 no longer loads)
- [ ] Sammy's Continue (and the saved moment as the library's preview); its
      records are done (2026-11-19)
- [ ] Quagmire's menu onto ouro-ui's shared screens (`menu`, `levels`, `keys`), as
      Sammy's, so both look and work the same (Quagmire's `menu.rs` is the older
      version: its level list, keys page and boxes in its own code)
- [ ] The pack library (server) behind "Get packs online..."

## Sammy the Cyclebot (decided 2026-11-13: in this repository; NOTES-Sammy.md)
- [ ] Play it further in MAME (`re/tools/make_mame_disk.sh sammy`, NOTES-Sammy.md
      "Running it in MAME"): flying, the wires, locks, a few levels by their codes,
      the ending; the Basilisk II setup in `re/work/sammy/emu/` is still by hand
- [ ] The level builds against MAME at the moment the build ends (`sammy_mame.py`
      dumps a few seconds later, so the robot, moving enemies and movers differ): a
      dump at a breakpoint, or the frame runner once there is one; levels without a
      code (reached by playing or by patching the level number)
- [ ] Read its robot states; what the builders' new fields mean (the platform's and
      wall's end pieces, the teleporter's byte and its 276 bytes), the wires
- [ ] Sammy's name box (CODE 2 0x3e5a) and its fonts
- [ ] Sammy in the game (`Game::sammy`, checked by tests/diff_sammy_frames.rs against
      re/tools/sammy_frame.py): done New Game, the main loop's order, appearing,
      standing, rolling, jumping, landing, falling, a life lost, ducking, items, the
      ladder, the bonus, Quagmire's enemy kinds with Sammy's changes, the hopper
      (15), the dog (22), kind 23, the pelican (17), the inchworm (18), the knight
      (19), the laser (20), the falling ice (21), the bomber (24), the wizard (16, 25),
      level 100's end (CODE 7 0x3780, the ending 0x3a00), the five projectiles
      and their hits, the warp, the special key, the lock, the items, the helicopter,
      the hook and the wires, the sprite queue and the drawing compared. Next:
      scenarios for a running jump's
      hook (state 11), landing on walls and at
      platform edges, the rest of the robot's states by the diff against Quagmire's
      (NOTES-Sammy.md), the warp from arrival 2 / 3, the wizard's last hit (falling
      away), a hit on the red robot while it turns,
      flying: a horizontal mover met from above with up held, a vertical mover
      ridden, the Command key held;
      the notes' fourteen pages into the pack (CODE 7 0x497c ff.), the frontend
      (playable since 2026-11-18, `sammy_play.rs`; the menus, level selection,
      keys page, help and gamepad since 2026-11-19: next Continue and rewind
      (Sammy's `Screen` keeps more than Quagmire's: saved backgrounds, buffers,
      changed sheets), the help's slide and fades, the high scores (shown
      where? entered when, with deaths in place of lives? - ask), "How to
      contact the author", the ending's text lines and font - the strings into the pack -, what Abort Game after the
      ending does with Continue, the name box and status bar against MAME's
      screenshot pixel by pixel); the game marks items taken, walls and enemies
      gone, levels solved
- [ ] A pack for Sammy: the extract tool for its application (levels.txt is read
      and checked; pictures, sounds, frames to come); built into the program since
      2026-11-19 (`data/ouro-sammy-data.zip`)
- [ ] The core for both games, steps 3-5 of NOTES-Sammy.md "Plan for the shared core"
      (one core with `Title`; the level scripts done): next the sprite queue's size
      (18 against 15) and the tables' sizes by title, then the near-same routines
- [ ] lockstep coverage: barrier reaches 316 of 512 instructions (sub-states the fill
      does not hit); seed it with values from a recorded run

## Later (postponed 2026-11-13: too little gain for the effort for now)
- [ ] **Input recordings for the differential tests.** An option in the Debug submenu
      records the core's input per frame (`Input`: the original's key codes, mouse,
      button, `ticks`; with the seed, start level or snapshot and the core switches; a
      rewind cuts the recording and goes on as a branch) into a small text file. Gain:
      the frame tests run with random keys or short hand-made scenarios and rarely get
      far; real play reaches every enemy kind, items, teleporters, deaths, level ends
      and later levels. A recording replayed through the port and through the
      original's frame routine in Unicorn is compared frame by frame; branching off at
      many frames (random input from there) makes hundreds of scenarios from one
      recording at places a player really reaches. The key settings do not matter:
      the frontend maps them to the original's keys before the core. Limit: the
      player adapts to the port, so after the first difference (= the bug found) the
      rest of the recording is useless until it is fixed. Replaying it in the emulator
      by sending keys does not work (not in step with the game's frames, clock-seeded
      random); recordings made in the original need a hook in ouro-macemu
      (ouro-tools/TODO.md). Same file format for both.
