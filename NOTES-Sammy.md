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
