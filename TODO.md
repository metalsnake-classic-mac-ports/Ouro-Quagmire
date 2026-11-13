# TODO

Open work only; what is done is in NOTES.md, BUGS.md and the git history.

## Watch the original
- [ ] Sound: record a run with `SS_SOUND_FILE` (check it plays, and what
      "LevelClear" 417 does)
- [ ] Pause, Abort Game, the registration form (⌘P twice in the
      menus?); a level end
- [ ] Measure a frame in the emulator (a memory read of `-0x5b4` and the
      frame rate) - needs a peek command or a debug build
- [ ] Help: why only page 180 showed (151 and 181 are help pages too); the
      monitor's short clicks were sometimes not taken (the movie skip works
      with a short click by hand)
- [ ] The 16-colour-palette sprites (135, 139, 142, 146, 154) on screen: which
      standard colours QuickDraw picks (only the yellow is seen: index 5)

## Reverse engineering
- [ ] Where each sprite sheet is cut into frames (source rects in the code), and
      which `ppat` each level uses
- [ ] `cicn` 128-132: decode and find their use
- [ ] Seed Ghidra with routine starts from `link a6` (seg2 shows only 8 functions)
- [ ] Name the routines of the main loop (seg2:0x14f0, 0x4cc4, 0x79a4; seg3:0x948,
      0xd38, 0x40ba, 0xbbe, 0xcdc, 0xc28, 0xede, 0x106c, 0x6b8; seg5:0x5e7a)
- [ ] Level fields still open: platform +8..+12 and types other than 0/1; wall type;
      moving platform speed (+0x22); teleporter field b; the `-0x8a2` objects
- [ ] When the level is built again (death, password) and what `-0x856` means
      then (items are not placed when level = `-0x856`)
- [ ] More scenarios: every level once (random keys, fixed seeds), items, every enemy
      kind; the dump to cover all state the port keeps (enemy fields, items, score)
- [ ] The `LSP ` 2000 resource; who reads it
- [ ] Confirm THINK Pascal (runtime routine shapes) and note its calling convention
      for `machine.py`

## Port rules (CLAUDE.md, "How every port plays", 2026-11-12)
- [ ] Level selection: the same layout in every Ouro port (S.C.Out and Harry to follow
      Quagmire's: list left with ticks, start view and first / best / latest time right)
- [ ] Fan datasets (CLAUDE.md rule 8): graphics in higher resolution and with more
      animation steps, sounds, levels with higher limits (10 platforms, 7 enemies, 6 items,
      5 movers, 3 teleporters, 50 levels...), a config file in the format shared by the
      ports; loading from the pack library later. Until then keep the renderer free of
      the 512 × 364 size and the sheets' frame rects where it can be

## Port
- [ ] Level tests: the enemies' second rect (+0x26, bomb and slicer) and the movers prepared
      by seg2:0x53e are not in the recording yet (emu_levels.py: dump them)
- [ ] Story sequences: watch one after a level in the window (after level 10) and
      compare a movie's look with the emulator (fonts, colours, timing)
- [ ] Gamepad: try it with a real pad (aim speed, dead zone, the menus); maybe later
      shared by all ports in a common Ouro framework
- [ ] Hazards while the robot appears or enters a dome (states 1, 50: no harm) -
      not reached by a scenario yet
- [ ] Tests still to reach: riding a mover's feet rect, a horizontal mover hitting its
      end exactly; up at a ladder's top with no projectiles (the snap without a ladder
      found); a projectile hitting the robot itself
- [ ] Scenario dumps from other levels than via New Game (start_level) in diff_frames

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
