# TODO

Open work only; what is done is in NOTES.md, BUGS.md and the git history.

## Watch the original
- [ ] Sound: record a run with `SS_SOUND_FILE` (check it plays, and what
      "LevelClear" 417 does)
- [ ] Password Continue, Review Movies, Pause, Abort Game, the registration
      form (⌘P twice in the menus?); a level end and the password shown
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
- [ ] Password check and display (seg1:0x6fba ff., seg2:0xfea)
- [ ] Story sequences (seg4) and when they play
- [ ] The `LSP ` 2000 resource; who reads it
- [ ] Confirm THINK Pascal (runtime routine shapes) and note its calling convention
      for `machine.py`

## Port rules (CLAUDE.md, "How every port plays", 2026-11-12)
- [ ] Deaths instead of lives: no game over; in the status bar one robot card, then "×"
      and the deaths (decided 2026-11-12); extra lives at 10 000 / 20 000 and Option+T's
      lives have nothing left to do
- [ ] No passwords: the status bar shows the level's name and time instead of
      "PASSWORD:" and the password (decided 2026-11-12); drop the passwords in the
      settings; Password Continue becomes the level selection
- [ ] Level selection in the main menu: 50 levels with name ("Level n name" from the
      scripts) and a thumbnail of the start view, done mark, best / first / latest time,
      deaths; decide what a run's time is (teleporters lead between levels, some back)
- [ ] Continue: save the exact state on quitting (program or game), "Continue" first in
      the main menu - needs `Game` serialisable (serde), including the RNG and the
      frontend's offscreen/window pictures (or rebuild them: they depend on the drawing
      history, so save them)
- [ ] Rewind: a snapshot every few seconds, forks as a tree, a timeline with screenshots
- [ ] Game speed separate from the frame rate: the core keeps its 30 / 15 / fast frames a
      second (Option+S), the picture runs at the display's rate with the sprites drawn
      between their last two positions; replaces the 60 / 120 fps "fast" display steps
      (the fast setting stays as game speeds 60 and 120); with the original's pictures
      this shows little - fan datasets with more animation steps make it visible
- [ ] Fan datasets (CLAUDE.md rule 8): graphics in higher resolution and with more
      animation steps, sounds, levels with higher limits (10 platforms, 7 enemies, 6 items,
      5 movers, 3 teleporters, 50 levels...), a config file in the format shared by the
      ports; loading from the pack library later. Until then keep the renderer free of
      the 512 × 364 size and the sheets' frame rects where it can be

## Port
- [ ] Level tests: the enemies' second rect (+0x26, bomb and slicer) and the movers prepared
      by seg2:0x53e are not in the recording yet (emu_levels.py: dump them)
- [ ] Pack: the fixed row of PICT 133 for the platform-edge option; the name box font
- [ ] Frontend: the name box (seg2:0x428, a font for "Level n name"), settings in
      SDL's pref folder, the title screen and menus (New Game, Password, Pause,
      Help pages, keys dialog), the story sequences (`Game::movie`)
- [ ] Frontend: the teleport's presentation (fades, seg2:0x1222), the dome lights
      (seg3:0x96c), the game over sequence (sound 416, fade, title)
- [ ] Aiming: the original's window sits on a 480-line screen, so `GetMouse` reaches
      above and below it (the 17 aim bands use 480 / 17); in a window just the
      size of the picture the lowest aims need the pointer below the picture -
      map the window's height to the screen's? (to try in play)
- [ ] Hazards while the robot appears or enters a dome (states 1, 50: no harm) -
      not reached by a scenario yet
- [ ] Tests still to reach: riding a mover's feet rect, a horizontal mover hitting its
      end exactly; up at a ladder's top with no projectiles (the snap without a ladder
      found); a projectile hitting the robot itself
- [ ] Scenario dumps from other levels than via New Game (start_level) in diff_frames
- [ ] Option: platform set 133's right end edge original (white) / fixed (yellow), see
      BUGS.md; the pack needs both versions of row 9
