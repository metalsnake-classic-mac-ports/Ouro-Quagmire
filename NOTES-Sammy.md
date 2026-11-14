# Sammy the Cyclebot: notes

Quagmire's sequel, by the same author, on the same engine. Decided
2026-11-13: it goes into this repository (`../CLAUDE.md`: games of the
same engine share one repository); the parts both games share are written
once and checked against both originals. Quagmire's own notes stay in
`NOTES.md`; this file holds what is Sammy's.

## The original

- **Sammy the Cyclebot 1.1** (`vers` 1: "1.1", "Sammy The Cyclebot ©
  1995 Tony Small"), shareware ($15) by Tony Small (CelluSoft; AOL
  "TonyS33"), like Quagmire. THINK Pascal (`LSP ` 2000, the same
  runtime), creator `StCb`.
- Source: `SammyTheCyclebot.img_.sit` (StuffIt; MD5
  97df971b22e7630acde01d0a36e85a4a) holding an HFS image (3 MB,
  volume "Sammy the Cyclebot 1.1", made 2022-10-08) with the application
  (data fork empty, 2155012 bytes of resources), "Sammy Read Me", "Sammy
  Codes" (the passwords of levels 6, 11, ..., 94 and the ending; "only
  with the included preferences file") and "Cyclebot Sammy 1.1 Prefs".
  The work copy: `re/work/sammy/` (`files/`, `app/` in unpack_app.py's
  layout, `png/` every picture).
- Read Me: needs System 7, runs best in 8-bit colour and switches the
  monitor to it.

## Seen in the emulator (2026-11-13)

Basilisk II (System 7.5, 68040, 8 bit, 640 x 480; `re/work/sammy/emu/`:
its own copy of the system disk, the original's HFS image as a second
disk, the monitor on port 19841; screenshots in `re/work/sammy/shots/`).

- Start: a splash picture (Sammy, a wizard, a pelican; "By Tony Small"),
  a click, then the title (picture 128, 640 x 480) with the high score
  list "Super Cyclebots" (ten names and scores, the `FONT` "Star Trek").
- Menus as Quagmire's: File (New Game ⌘N, Abort Game ⌘W, Password
  Continue... ⌘C, Print Registration Form... ⌘P, Quit ⌘Q), Game (Pause
  ⌘P, Sound ⌘S, Set Controls..., Erase High Scores, Help..., How to
  contact the author...).
- **No story sequence**: New Game goes straight to level 1 "Easy Street"
  (the "World is in CHAOS!" page, picture 840, is a text page). The
  passwords list names an ending scene.
- Play: the whole 640 x 480 screen; the level's name boxed at the top
  left as in Quagmire; platforms thin coloured lines; a status bar
  (y ≈ 398-445): "PASSWORD:" and its box, energy (red, a heart), fuel
  (green, "Gas"), three robot cards (lives), projectile dots, SCORE.
- Default keys as Quagmire's (D moves right; the arrows do nothing);
  rolling shows a jet flame.

**What the help pages say** (pictures 301-309, 840): Sammy fires (aim
by the mouse), runs, jumps, ducks, climbs; flies with helicopter fuel
(Special key on and off); hooks onto coloured wires (Special during a
jump); picks things up (Special); reads notes (Special); uses
teleporters (Special; one-way ones only by password); decodes
combination locks (Special; trial and error; they open walls or remove
monsters, maybe in another level); trap doors (shoot the floor ahead);
up to five projectiles at a time; potions good and bad, invincibility
potions. "100 levels". The enemies: Eyeball, Gopher, Bat, Cocker
Spaniel (shooting it is penalised), Spikes, Hopper ("Macintosh clones"),
Electric Iodes (upper and lower), Cannon, Mines, Guardian (weakened by
projectiles), Slug, Launcher (limited ammunition), Robo-Killer (vulnerable
while moving), Falling Ice, Laser (shielded), Wendy the Witch (afraid of
projectiles), Pelican (needs fuel for its young), Larry the Leaf
(harmless, may hold something), Stealth Bomber, Slicer, Knight (a shot
disrupts it), Wizard (the bosses: vulnerable only fully expanded).

## Running it in MAME (2026-11-14)

`re/tools/make_mame_disk.sh sammy` writes `re/work/sammy/mame/boot.hd`:
ouro-tools' System 7.5.5 volume with Sammy in Startup Items and its
prefs file (the one that makes `codes.txt`'s level codes valid) in
Preferences, as a SCSI disk for MAME's Quadra 700 (8 MB). Without
window it runs at about 6.5 times real time: Sammy's title at about 100
emulated seconds, Cmd+N at 106 starts level 1 (no story sequence),
which is up by 109. Learned on the way:
- the built-in video starts in 1 bit; Sammy then switches to 8 bit
  **grays** (its SetDepth, CODE 1 0x356e and 0x4312, passes no device
  type flags and keeps the mode). The script sets 8 bit colour in the
  PRAM (byte 0x48 = 0x83) after a first boot of 40 s - after a 5 s run
  the ROM found the PRAM invalid at the next boot and reset it;
- every run on a fresh copy of boot.hd: `exit` leaves the disk not shut
  down properly, and the next boot waits in that alert.

**The level build checked against the running original.** New Game
(seg2:0x50d0) clears the level (CODE 1 0x622a with -0x1678), the robot
(0x6446 with -0x1818), sets -0x8ca, puts the level number into
**-0x1648** and calls **CODE 4 0x2d9c**(VAR -0x8c4) - Quagmire's seg5:0:
a world switch (-0x1644, -0x1646, the set id into the VAR, -0x6be) and
the level by range (1-25 in CODE 4, 26-50 CODE 5 0x3258, 51-75 CODE 4
0x0, 76-110 CODE 5 0x0); afterwards -0x8c4 = -5. `re/tools/sammy_levels.py
LEVEL [DUMP]` runs that in Unicorn and compares every global it writes
with a dump from MAME (`dump -0x2000,8192,FILE`, drive.lua). Level 1,
dumped at 109 s: **2339 bytes equal**; the 25 that differ are the robot
record after three seconds of play (-0x17de .., -0x172a ..), handles
(-0x1854, -0x1838: addresses of the Mac's heap), -0xe88 (set in play)
and -0x8c4 (-5 after the build). So the harness builds level 1 as the
original does, and the tables are where the build writes them:
platforms at -0x1600 + 34 i (34 bytes; Quagmire 18), the name at -0x7be
("Easy Street"), and the rest still to name.

## How it differs from Quagmire (first look)

- **640 x 480** throughout (window, bounds, level coordinates up to x ≈
  650) instead of 512 x 364; the title picture (128) is 640 x 480.
- **Levels**: 110 cases in four switches - 1-25 (CODE 4 0x58e6), 26-50
  (CODE 5 0x5d8c), 51-75 (CODE 4 0x2be2), 76-110 (CODE 5 0x265e); the
  world switch over all 110 at CODE 4 0x2ec4. The passwords list goes to
  level 94 and the ending. As in Quagmire a case names the level and calls
  builders with constants, but through the jump table into CODE 5
  (Quagmire: in its own segment).
- **Builders** (CODE 5; arity, value ranges over all calls): 0x2888 (8,
  platform: up to 10, extra arguments used), 0x2d80 (8, enemy: kinds
  1-25), 0x2bce (4, item: kinds 1-13), 0x2aa8 (5, wall), 0x2cdc (4,
  ladder?), 0x3122 (7), 0x2a58 (8), 0x60ba, 0x31ae, 0x297e, 0x2924,
  0x31e2, 0x6144 - about 13 against Quagmire's 7.
- **Enemies**: 25 kinds (switches over 25 at CODE 2 0x1894, CODE 3
  0x5192) against 14; new sheets 186-221 (knights, flying dragons,
  dogs, icicles, plants, ...).
- **The robot** (sheet 137, new art; the help, picture 301): fires (aim
  by the mouse), flies with helicopter fuel (Special key), hooks onto
  coloured wires (Special during a jump), picks up objects (Special);
  items: projectiles, potions, fuel.
- **Pictures**: type `tPIC` (97), ordinary PICT v2 under another type;
  ids follow Quagmire's (133/134 platform sets now 118 x 39, 164/165 the
  keys page) plus 186-221 and 300-312, 840-841 (help and text pages).
- **Sounds**: 65 (`snd ` 398-...), 29 the same bytes as Quagmire's, 2
  changed, 34 new.
- **Code**: 7 segments, 187 KB of routines against 132 KB.

## Routine map (Quagmire → Sammy)

`ouro-tools/re/routine_map.py` pairs the routines of both applications
(normalised tokens: globals and callees as placeholders; pairs by equal
tokens, by place in a matched caller's calls, by similarity), with
Quagmire's names from the port's sources (`re/tools/routine_names.py`).
The whole table: `re/sammy/routine-map.md`; made by

    python3 -I re/tools/routine_names.py > re/work/routine_names.tsv
    python3 -I ../ouro-tools/re/routine_map.py re/work/app re/work/sammy/app \
        --names re/work/routine_names.tsv --out re/sammy/routine-map.md

All routines (329 / 354): 139 the same, 12 the same code with other
globals or callees, 19 only constants differ, 103 changed, 56 Quagmire's
only, 81 Sammy's only. Of the "same", 129 are THINK Pascal's runtime in
CODE 1 (not ported). The "constants" are almost all table addresses
and record sizes (an enemy record 50 → 52 bytes, a ladder 18 → 34): the
same logic with another layout, which the port does not keep.

**The port's core routines** (85 that `quagmire-core` ports):

| class | count | routines |
|---|---|---|
| same logic (same / constants only) | 19 | rand, round_real, aim, aim_group, the enemy builder's helpers, ladder grow, ladder_up, death_check, anim, robot_sprite, bomb (1:0x4b9c), enqueue, clear_queue, stamp_enemy, spikes, launcher, barrier, crawler (with its frame bug, BUGS.md) |
| changed a little (similarity ≥ 0.9) | 24 | dragon, eyeball, rocket, bat, guard, slicer (move, bounce, frame), bomb, mine, witch, red_robot, enemy_anim, enemy_sprites, place, still_parts (0x428), status_bar, ladder_down, feet_for_landing, movers, new_game, robot_states, ground_lost (0x35fc) |
| changed more (0.75-0.9) | 8 | teleport, item_effect, sprite_pass, set_mode_flags, release_left_right, life_lost, enemies (the dispatch: 25 kinds), the enemy builder |
| changed much (< 0.75) | 21 | input, the actions (left, right, up, down, jump) and releases, landing, ground_lost (0x37e8), walls, projectile, throw_steps, witch_dodges, dome_lights, robot_frame, robot_reset, prepare_movers, the item builder, still_parts (0x5f2), level clear |
| Quagmire's only | 13 | the movie engine (CODE 4: reset, wait, actor, play, caption, stamp), throw, launch, projectile_hits, special (teleport), piston, robot_init, robot_sprite (3:0xbbe) |

So: the world (enemies, platforms, ladders, movers, the sprite pass, the
status bar) is largely shared; the robot's control (input, the actions,
landing, projectiles) is rebuilt - flying and wires; Quagmire's story
engine has no counterpart (Sammy's story, if any, is still to be found).
Sammy's own 81 routines (106 KB): the level scripts (4:0x0, 4:0x2d9c,
5:0x0, 5:0x3258; 45 KB), new enemies (CODE 6 and 7: many with
`SectRect`), a text page with fonts (7:0x483e), dialogs.

Similarity is of the instruction sequences, not of behaviour: "same"
pairs still need their differential tests against both originals before
the port shares them.

## The "same logic" routines checked (2026-11-14)

Step 1 and 2 of the plan below. `re/tools/prepare_work.sh` with Sammy's
archive as a second argument builds `re/work/sammy/` (application,
pictures, disassembly, the routine map). `re/tools/sammy_shared.py` runs
each pair in lockstep in both originals (`ouro-tools/re/lockstep.py`):
instruction by instruction, every byte read for the first time random in
Quagmire's run and the same value at Sammy's address of the same access,
so other table addresses and record sizes are covered by the pairing;
compared: the instructions taken and every value written. Toolbox traps by
`re/tools/toolbox.py` (a copy per machine), its reads and writes in the
same fill and comparison. Callees the map calls changed are skipped in
both (returned from at once; they get their own checks), so the runs go on
past them. 2000 runs per routine:

| routine | Quagmire → Sammy | result | instructions reached |
|---|---|---|---|
| rand | 1:0x530e → 1:0x5f56 | same | 24/24 |
| round_real | 1:0x1a8 → 1:0x1a8 | same | all |
| bomb (fuse helper) | 1:0x4b9c → 1:0x54ee | same | 38/38 |
| ladder grow | 1:0x54ec → 1:0x6134 | same | 20/21 |
| stamp_enemy | 1:0x6efe → 7:0x36fe | same | 42/42 |
| ladder_up | 2:0x3b4c → 2:0x6926 | same | 158/169 |
| death_check | 2:0x4cc4 → 6:0x4192 | same | 28/28 |
| anim | 2:0x7a10 → 6:0x727c | same | 29/29 |
| robot_sprite (the mirror) | 3:0xb88 → 3:0x104c | same | 16/16 |
| spikes | 3:0x1530 → 3:0x2452 | same (feet_for_landing, enemy_anim skipped) | 324/324 |
| launcher | 3:0x1f42 → 3:0x2e80 | same; its callee rocket differs (record size coded as `asl` / `muls`) | 138/141 |
| barrier | 3:0x245e → 3:0x339c | same (feet_for_landing skipped) | 316/512 |
| crawler | 3:0x3484 → 3:0x4420 | same (feet_for_landing skipped) - with its frame bug | 318/337 |
| enemy builder helpers | 5:0x4944 → 5:0x285e, 5:0x4bb8 → 5:0x2d10 | same | all |
| aim_group, aim | 5:0x5e0c → 5:0x62c8, 5:0x5e7a → 5:0x6336 | same | all |
| enqueue, clear_queue | 3:0x8b0 → 3:0x9a4, 3:0x948 → 3:0xa3c | **differ: the sprite queue has 18 slots in Sammy, 15 in Quagmire** (first free of 1..17, else 18) | all |

So 17 routines behave the same; the sprite queue differs by its size, a
parameter. Runs not counted as differences: a random index past a table
in one layout but not the other ("layout"), both sides faulting on a
random pointer, a long word saved whose upper bytes are a layout's address
rest (crawler, 1 run in 2000: only its low byte is used). The checker's
evidence: three planted bugs in Sammy's code (aim_group's group 3 → 4,
rand's 0x8000 → 0x8001, the crawler's +4 → +6) were caught.

The callees found changed on the way, for step 4: feet_for_landing
(2:0x3516 → 2:0x5b7c), enemy_anim (1:0x6ea8 → 7:0x36a8), rocket (3:0x1b7a
→ 3:0x2ab6).

## Plan for the shared core (proposed 2026-11-13)

The routine map says what looks the same; only a differential test says
it is. So, in order:

1. **Sammy's work folder and harness**: `prepare_work.sh` unpacks Sammy
   too; `thinkc_globals.py` and `machine.py` set Sammy's application up
   in Unicorn as Quagmire's (`re/tools/` gains Sammy's side where it is
   the game's own); the routine map's global pairs give Sammy's globals
   their Quagmire names.
2. **Prove the "same logic" routines** (19): run each in Sammy's code
   with the inputs the Quagmire tests use and compare with the port's
   routine as it is - rand, aim, aim_group, the ladder's, the sprite
   queue's, spikes, launcher, barrier, crawler, death_check, anim,
   robot_sprite, bomb, stamp_enemy. Those that pass are the first shared
   part.
3. **The shared crate**: those routines move out of `quagmire-core`
   into a crate both cores use; the parts of the state they read (an
   enemy's record, the sprite queue, the level's tables) become shared
   types, their sizes (10 platforms, 7 enemies...) a parameter per game.
   Quagmire's tests must pass unchanged at every step.
4. **The near-same routines** (24 at ≥ 0.9: most enemies, movers, the
   status bar): diff each pair's code, port the difference as Sammy's
   variant (a parameter or a hook where small, Sammy's own function where
   not), each tested against both originals.
5. **Sammy's own**: the level scripts (the level reader for the jump
   table calls and the four switches), the robot (input, actions,
   flying, wires), the new enemies, 640 x 480 in the renderer.

Quagmire's movie engine, credits sign and keys page stay Quagmire's.
