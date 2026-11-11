# TODO

Open work only; what is done is in NOTES.md, BUGS.md and the git history.

## Watch the original
- [ ] Sound: record a run with `SS_SOUND_FILE` (check it plays, and what
      "LevelClear" 417 does)
- [ ] Password Continue, Review Movies, Pause, Abort Game, the registration
      form (⌘P twice in the menus?); a level end and the password shown
- [ ] Try Option+S and Option+G in play (speed, gravity?)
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
- [ ] Draw the moving parts too (teleporters, enemies, moving platforms, robot):
      record the per-frame drawing like `emu_draw.py` and compare with screenshots
- [ ] Enemies in detail: each kind's routine read (hit rules, timers, random use); the
      guard (14) with the robot near; the projectile hitting enemies and floors
- [ ] When the level is built again (death, password) and what `-0x856` means
      then (items are not placed when level = `-0x856`)
- [ ] Object/enemy kinds and their update routines; the player's physics (singles)
- [ ] Robot states not yet seen: 15-17, 40/41 duck, 45 (teleport arrival?), 46; the
      landing rules (seg2:0x391a), being hit by enemies; read the state code for
      the exact numbers behind the seen ones
- [ ] The projectile (seg3:0x106c, record around `-0xc9e`), enemies (seg3:0x40ba and
      its per-kind routines), items, moving platforms (seg3:0xd38/0xcdc)
- [ ] More scenarios: every level once (random keys, fixed seeds), items, every enemy
      kind; the dump to cover all state the port keeps (enemy fields, items, score)
- [ ] Password check and display (seg1:0x6fba ff., seg2:0xfea)
- [ ] Story sequences (seg4) and when they play
- [ ] The `LSP ` 2000 resource; who reads it
- [ ] Confirm THINK Pascal (runtime routine shapes) and note its calling convention
      for `machine.py`

## Port
- [ ] Level tests: the enemies' second rect (+0x26, bomb and slicer) and the movers prepared
      by seg2:0x53e are not in the recording yet (emu_levels.py: dump them)
- [ ] Pack: the fixed row of PICT 133 for the platform-edge option; the name box font
- [ ] Frontend: the name box (seg2:0x428, a font for "Level n name"), the status bar
      (seg2:0x14f0 and parts), settings in SDL's pref folder, pause on focus loss, sound
- [ ] Core frame, next: the Option keys, the enemies one kind at a time
      (done: 2 rockets, 4 barrier, 7 bat, 8 spikes, 9 mine, 10 piston, 11 bomb,
      12 red robot, 3 dragon, 5 witch, 6 crawler, 13 slicer, 1 eyeball; left: 14)
- [ ] Frontend: what the enemies stamp into the picture for good (seg1:0x6efe:
      the barrier's posts and lights) and draw with lines (its beam), from the
      core's state; the piston's rod pieces stamped into / erased from the
      offscreen; the bomb launcher and its fuse; the slicer's base, the red
      robot's picture while its shot flies, the crawlers' holes
- [ ] Decide: the falling bat that pays 1500 points every frame when hit
      again (BUGS.md) - keep, or an option, the sprite queue - each against a scenario dump
- [ ] Hazards while the robot appears or enters a dome (states 1, 50: no harm) -
      not reached by a scenario yet
- [ ] Tests still to reach: riding a mover's feet rect, a horizontal mover hitting its end
      exactly; the walk_* scenarios of levels 9-20 once enemies are ported; up at a
      ladder's top with no projectiles (the snap without a ladder found); a projectile
      hitting the robot itself
- [ ] Projectiles: which sheet the pictures (0,0,4,4) ... and the burst (28,46 ...)
      come from (seg3:0x12f2 CopyMask from `-0xd94`)
- [ ] Scenario dumps from other levels than via New Game (start_level) in diff_frames
- [ ] Option: platform set 133's right end edge original (white) / fixed (yellow), see
      BUGS.md; the pack needs both versions of row 9
