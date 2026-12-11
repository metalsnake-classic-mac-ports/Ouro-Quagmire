# TODO

Open work only; what is done is in NOTES.md, BUGS.md and the git history.

## After the first release
- [ ] Play the Windows and Linux builds and try a real gamepad; then drop
      the "not played yet" notes in README, CHANGELOG and the website

## Website
- [ ] Update the screenshots which show the menus.

## Watch the original
- [ ] Sound: record a run with `SS_SOUND_FILE` (check it plays)
- [ ] Pause, Abort Game, the registration form (⌘P twice in the
      menus?); a level end
- [ ] Measure a frame in the emulator (a memory read of `-0x5b4` and the
      frame rate) - needs a peek command or a debug build
- [ ] The monitor's short clicks were sometimes not taken (the movie skip
      works with a short click by hand; Help went through all four pages at
      once)
- [ ] The 16-colour-palette sprites (135, 139, 142, 146, 154) on screen: which
      standard colours QuickDraw picks (only the yellow is seen: index 5)

## Reverse engineering
- [ ] More scenarios: every level once (random keys, fixed seeds), items, every enemy
      kind; the dump to cover all state the port keeps (enemy fields, items, score)

## Port rules (CLAUDE.md, "How every port plays", 2026-11-12)
- [ ] Fan datasets (CLAUDE.md rule 8): graphics in higher resolution and with more
      animation steps, sounds, levels with higher limits (10 platforms, 7 enemies, 6 items,
      5 movers, 3 teleporters, 50 levels...), a config file in the format shared by the
      ports. Done: every frame a file of its own
      (`frames.txt`, `frames/GROUP/NAME.png`), drawn from on loading; packs with a
      `pack.toml`, checked by `ouro-pack` when added (2026-12-10); "Get packs online..." installs from the
      pack library (2026-12-10). Next: high-res graphics (section below); with it, datasets that
      bring whole sheets instead of frames (both games): `files()` in games.rs cuts a
      dataset's sheet into its frames by the frame list before laying it over the pack,
      so the game still reads only frames (a sheet alone now does nothing: the pack's
      frames cover it). Rules: the dataset's own frames win over its sheet; a Sammy sheet
      without its mask in the dataset takes the pack's; the sheet's size a whole multiple
      of the original's, the same factor for its frames; Quagmire's 133 cut from the
      dataset's `133-full.png` as the extract tool does. The cutting moves from
      quagmire-original's pack.rs into quagmire-data, shared by both. Frames for facing left
      (`robot/stand-left.png`, else mirrored), more animation steps between two of the
      game's (`roll-1+1.png`, `roll-1+2.png`... shown between game frames, rule 7; then in
      ouro-pack's catalogue too), a dataset folder; then the sheets can leave the pack.
      Packs with `scale` above 1 are refused until the renderer draws them

## High-res graphics (decided 2026-12-10)
Packs with `graphics.scale` 2 or 4 (ouro-pack allows 1, 2, 4). The game draws at the
largest scale of the packs on and enlarges the others and the original's pictures pixel
for pixel (nearest neighbour). The canvas gets the factor S: every coordinate stays the
original's, every drawing operation writes S × S pixels per original pixel - the core and
the stamps are unchanged, at S = 1 everything stays bit for bit as it is (all tests,
the differential ones too). Test for every step: at S = 2 without a high-res pack the
picture is exactly the S = 1 picture enlarged. All screens in one go before `scale` > 1
is let in. Where the window is not a whole multiple of S × the screen (whole-multiple
scaling, 3× with S = 2), SDL smooths the picture (linear filtering).
- [x] 1. `Canvas` with S (copy, blit, put, fill, tile, line, get, picture) and `Assets`
      loaded at S: originals enlarged, a pack's pictures and frames at S, the
      platform-edge variants and the mirrored robot; the enlarged-picture test
- [x] 2. Quagmire's play screen: stamps, sprite pass, status bar, `between`
- [x] 3. Sammy: `sammy.rs` (its stretched masks), `sammy_screen.rs`, the saved backgrounds
- [x] 4. The other screens: menus, level selection and its thumbnails, timeline previews,
      story sequences (`movie.rs` reads pixels), help, notes, credits, fades, the game
      library's title pictures
- [x] 5. `present`: the texture at S, text and mouse by the logical size; linear
      filtering where the factor is not whole; the window at the screen's pixels (high
      pixel density); `OURO_SCALE=2|4` draws at S for tests until 8
- [x] 6. Continue and the timeline: pictures at their S; one of another S converted on
      loading (the window's width tells it; enlarged, or each block's mean)
- [ ] 7. Speed: copy only the rectangles that change (the sprite pass clones the whole
      offscreen per group, `between` the whole window); measure S = 2 and 4 in release
- [ ] 8. Let packs with `scale` 2 and 4 in (`install`), S from the packs on; a synthetic
      test pack, a live test; NOTES "Port improvements", README, CHANGELOG. Each file's
      own scale (`scale_of`, now `|_| 1`) into `Assets::load_scaled`, `Look::scaled`
      (also the library's two looks, drawn at their S) and Sammy's notes; README: Whole scaling
      goes by the pack's pixels (coarser steps, always sharp), Fill smooths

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
      the frontend (playable since 2026-11-18, `sammy_play.rs`; the menus,
      level selection, keys page, help, gamepad, Continue and rewind, the
      ending's lines since 2026-11-19, the notes' pages since 2026-11-27:
      next compare the ending and the help's reveal with the
      original running); the game marks items taken, walls and enemies
      gone, levels solved
- [ ] The core for both games, steps 3-5 of NOTES-Sammy.md "Plan for the shared core"
      (one core with `Title`; the level scripts done): next the sprite queue's size
      (18 against 15) and the tables' sizes by title, then the near-same routines
- [ ] lockstep coverage: barrier reaches 316 of 512 instructions (sub-states the fill
      does not hit); seed it with values from a recorded run

## Later (postponed 2026-11-13: too little gain for the effort for now)
- [ ] **Input recordings for the differential tests.** An option on the options page (with `--debug`)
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
