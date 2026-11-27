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

**21 levels against the running original** (2026-11-16, `re/tools/
sammy_mame.py`: level 1 by New Game, the 20 levels with a code - 6, 11,
... 86, 94 - by Password Continue; the dump about four seconds after the
level's start). Per level 2255-2414 bytes equal and 25-75 differing, and
the differing ones always in the same places: the robot's record, the
records of enemies (they move; some are there by chance) and movers (a
speed's sign), a teleporter's first byte (set in play), two handles,
-0x8c4 and the lock's combination (-0x1616, random). Platforms, walls,
ladders, items, wires, notes and the lock never differ. Not proved byte
for byte: the enemy and mover fields at the build's end (the dump comes
later) - TODO.md.

## Levels: the builders and their tables (2026-11-16)

`re/tools/sammy_levels.py --calls` builds all 110 levels in Unicorn and
records every builder call (`re/work/sammy/diff/levels_calls.txt`).
Levels 1-100 have names and scripts; 101-109 are empty (no world, no
name), 110 repeats 100 ("Wizard's Empire"). Every level ends with the
same four calls (CODE 4 0x5956 ff., after the level's case): platforms 9
and 10 and walls 9 and 10 outside the screen (x -10..650 / y 560 and
-60; x 670 and -30) in the level's look - the screen's edges.

The builders (CODE 5; arguments in call order; `i` the table index; byte
arguments as value * 256 + rest, as in Quagmire):

| Builder | Table (A5) | Record | Arguments → fields | Quagmire's |
|---|---|---|---|---|
| 0x2888 platform | -0x1600 + 34 i, 10 | 34 | i, x1 (+2), x2 (+4), y (+6), look (byte +1), three trap doors' x (+8, +10, +12); +0 = 1; new: +0x12 = 1, +0x14 = y, +0x16 = y + 10, +0x18 = x1 and +0x1a = 1, +0x1c = y, +0x1e = y + 10, +0x20 = x2 - 10 (two end pieces, 10 wide?) | 0x496e, 18 bytes: the same first 17 |
| 0x2aa8 wall | -0x1446 + 76 i, 10 | 76 | i, y1 (+2), y2 (+4), x (+6), look (byte +1); +8 = 1, +0xa = x, +0xc = x + 10, +0xe = y1; +0x2a = 1, +0x2c = x, +0x2e = x + 10, +0x30 = y2 - 10. **Only built if** the level's wall flag is set (byte -0x1d69 + 10 level + i) and not, with the level solved (byte -0x1dc3 + level) and a lock that holds a wall (-0x1640 = 0), the wall the lock holds (-0x1634). Every level that has such a lock builds its walls *before* the lock, and the clear leaves -0x1640 / -0x1634 alone: the walls see the lock of the level played before (port: the same) | 0x4a14, 8 bytes |
| 0x2cdc ladder | -0x110a + 8 i | 8 | i, from platform (+2), to platform (+4), x (+6) | 0x4b84, the same |
| 0x2bce item | -0x1496 + 12 i, 12 | 12 | i, kind (+2: 1-13; used 1-4, 6-9, 12, 13), x, platform; rect +4 by kind, (dy, w, h) from CODE 5 0x2b5e: Quagmire's, plus 12 (-9, 11, 9) and 13 (-13, 7, 13). **Only built if** the level's item flag is set (byte -0x227f + 12 level + i) | 0x4ac0 (which leaves the items out when coming back from the next level) |
| 0x2d80 enemy | -0x1028 + 52 i, 7 | 52 | i, kind (1-25), +6, +10, x, platform, flag (byte), chance: `rand(100)` first, built only if at most the chance **and** the level's enemy flag is set (byte -0x259b + 8 level + i). Fields as Quagmire's; the rect by kind (dy, w, h) as Quagmire's for 1-14, new: 15 (-32, 17, 32), 18 (-6, 21, 6), 19 (-38, 20, 38), 22 (-15, 27, 15), 23 (-30, 31, 24), 21 a zero-wide rect at x, 16, 17, 20, 24, 25 none; for kinds 15, 17-20, 22, 23 +0xc = the platform argument; for 19 +2 (visible) = the flag; +0x2e, +0x30, +0x32 cleared | 0x4c28, 50 bytes |
| 0x3122 teleporter | -0xf9c + 276 i, 5 (the record moves Quagmire's fields two bytes on: +0 used, +1 active, +2 the byte, +4 dest ...) | 276 | i, x, platform (+0xa), destination level (+4), arrival teleporter (+6), its platform (+8), a byte (+2; new); +1 = 1, +0x14 = 0x120, rect +0xc = (plat.y - 70, x, plat.y - 52, x + 27) | 0x4ea2, 18 bytes, 3 |
| 0x2a58 mover | -0x10d8 + 38 i, 5 | 38 | i, position (+0x20), from (+0x1a), to (+0x1c), fixed coordinate (+0x1e), speed (+0x22), horizontal (byte +1), a byte (+0x24; new) | 0x49ca, 36 bytes, 5 |
| 0x31ae wire | -0x1680 + 8 i, 6 | 8 | i, y? (+6), from (+2), to (+4) - most likely the coloured wires the robot hooks onto (24 in 13 levels) | - |
| 0x31e2 note | -0x936 + 18 i, 5 | 18 | i (always 1), +0xe (1-3), +0x10 (1-14, each level another), platform (+4), x; rect +6 = (plat.y - 44, x, plat.y - 35, x + 8): an 8 x 9 picture above the platform, one in 14 levels (level 1: the small page next to the start). The level drawing (CODE 2 0x4378, up to 5 records) takes one of three pictures by +0xe from the small sheet (left 28 / 37 / 46, top 55, 8 x 9); +0x10 is most likely the number of the page's text - a note; who reads it is open | - |
| 0x297e lock | -0x1642 .. -0x1618 (one) | - | 10 words: -0x163c, -0x163a, -0x1632, -0x1634 (a mover or wall number; ≥ 1000 none), -0x1640 (byte), -0x1620 and up to four more steps -0x161e .. -0x1618 (the count in -0x163e); -0x1642 = 1; it also clears the entered steps (-0x1632 + 2 i). With the level **not yet** solved and -0x1640 set, the mover -0x1634 is taken out (17 levels: "Combination Conundrum" ...; -0x1640 = 1: the lock holds a mover, 0: a wall) | - |
| 0x2924 | -0x1618 + 2 i | - | (count, range): clears eight words there and at -0x1632 + 2 i, then `count` random numbers 1..range - a random combination (18 levels, before the lock) | - |

**Kept per level over the whole game** (new against Quagmire, which
only knew "the level just left"): a flag per enemy (-0x259b + 8 level +
i), per item (-0x227f + 12 level + i), "solved" per level (-0x1dc3 +
level) and per wall (-0x1d69 + 10 level + i) - four tables one after
another. CODE 1 0x6446 (New Game's reset, with the robot's record) sets
the enemy, item and wall flags and clears "solved", **for levels 1-100
only**: the levels 101-110 read past their table into the next one
(level 110's items are level 1's walls 9-10 ...). The port keeps the four
tables as the one block of bytes they are (`quagmire_core::level::
Kept`), so those reads give what the original's do. No teleporter of
levels 1-100 leads to 101-110; only the ending's password does, to 105
and from there to 110 (see "The ending's password"). The name box shows
a level above 100 as 100 (CODE 2 0x3e7c).

**The clear** (CODE 1 0x622a) takes the "in use" flags of the tables
(wires 6, items 12, notes 5 with +1, walls and platforms 10 - with their
ends' numbers but not their ends' flags -, movers 5, ladders 10,
teleporters 5 with +0, enemies 7 with kind, +6, +8, +10 and both rects),
the scenery (-0x1644) and the lock's flag (-0x1642); also -0x269a and
three offscreen pictures (the frontend's). The lock's other values, the
combination and the world's pattern stay.

The worlds (CODE 4 0x2ec4: -0x1644, -0x1646 = the background `ppat`, the
VAR = the platform set's picture, -0x6be = the name box's colour) by
level: 1-5, then mixed in tens; see the calls file's head lines.

**The level cases' code** (a survey of the instruction forms, for the
level reader): as Quagmire's - constants pushed, the builders called
(through the jump table from CODE 4, pc-relative in CODE 5), the name
copied, `rand` for things there by chance (28 calls). **New: loops and
computed arguments** in a few levels of 26-50 and 76-110 (the two
routines with locals, `link a6,#-26`, d4-d7): `for` loops whose bounds
are the lock's random combination (-0x1616, -0x1614, -0x1612, -0x1610),
arguments from d5-d7 and from a table (`muls`, `(a0, d6.w)`). So what a
level holds can depend on its combination: Quagmire's reader (straight
lines and `rand` only) is not enough - either the extract tool runs the
cases in its 68k interpreter (as it does the movies) or the pack's level
format gets loops and values.

## The level scripts in the port (2026-11-16)

`quagmire_original::sammy_levels::extract` reads all 110 cases out of
CODE 0, 4 and 5 into the core's `Script`s (as Quagmire's reader: the
instruction forms the cases use, anything else an error with its
address). The script format grew for it (`quagmire_core::level`,
text in `quagmire_data::levels`):

- four builders: `wire`, `note`, `lock`, `combination`; the others with
  Sammy's argument counts (mover 8, teleporter 7) by `Title`;
- `world` has a fourth number, the scenery (-0x1644: the background
  `ppat`, see "Drawing a level");
- values where a case computes: `$n` (variables: the registers d4-d7
  and, as 8, the global -0x5ca), `combination(v)`, `left(v)` (a
  platform's left end), `rand(n)`, sums;
- steps: `set`, `for … end`, `if a = b … else … end`, `remove-enemy`,
  `clear-combination`.

Eleven levels use them (25, 26, 29, 76-79, 91, 93-95). What they do:
a level with a lock draws its combination only while the entry is 0
(`if combination(4) = 0`), so it stays over the level's visits; level
25's case ends by clearing it (all eight entries, and the entered steps
at -0x1632 + 2 i). Level 76 "Electric One" shows the combination's first
number as that many enemies of kind 7 in a row; 29 "Odd Objects" and 93
"Death Be Thy Name" put `combination(k)` items of a random kind (1-4)
on a platform per entry (from its left end + 10, 20 apart); 94 keeps
the first number in the global -0x5ca, and 95 "The Path Less
Traveled..." takes one of its four enemies out at random and puts the
teleporter to level 99 by that number. `Level::build` runs the steps,
`Level::clear` and the builders follow the title: for Sammy all eleven
builders and the clear are ported (2026-11-16).

**Checked** (`tests/diff_sammy_levels.rs`): every level's name, world
and calls with all their arguments equal the original's run in Unicorn
(`levels_calls.txt`, seed 1, the combination 0 before), and the text
format gives every script back unchanged (written to
`re/work/sammy/levels.txt`). Planted bugs caught: a loop one short, the
combination's range, a platform's right end for its left, a `rand`
argument's range, the `if`'s value.

**The tables, byte for byte** (same test): `sammy_levels.py --writes`
records every byte the clear, New Game's reset and the build write into
the level's tables (`levels_writes.txt`) - all 110 levels, seeds 1-3
(other combinations) and three starting states: a new game; a game under
way (`--preset game`: the level before left its lock - holding wall 1 -
and something in every field the clear touches; every level solved, the
even items, walls and enemies gone, a combination drawn and steps
entered); steps entered but no combination (`--preset entered`). The
test lays the core's tables out as the original's memory and wants every
recorded byte equal, and every byte the core changes recorded: 990 builds,
equal. (The stubbed `SetRect` writes from Python, which Unicorn's write
hook does not see; the tool records those writes itself.) Planted bugs
caught (21 of 23): the platform's and wall's ends, sizes of items and
enemies, the kinds that keep the platform argument, the teleporter's
+0x14, the kept flags of items, walls and enemies ignored, the lock's
wall and mover by "solved", the combination keeping the entered steps,
`clear-combination` missing or keeping the entered steps, `remove-enemy`
drawing no number, the clear's counts and fields (notes, movers,
platforms' and walls' ends, enemies' +10, the lock's flag). **Not
reached**: kind 19's flag copy (every kind 19 has flag 1) and item slot
12 (no level uses it). Levels 101-109 have no world case: in the original
they keep the world of the level before, the port's scripts give 0 -
unreachable levels, not compared.

## Drawing a level (2026-11-16)

CODE 2 0x3f7e (a level change) clears and builds the level and calls
**CODE 2 0x40bc**(port = the level's offscreen -0x1884, set id) - Quagmire's
seg2:0x5f2, grown to 3.7 KB. In order:

1. -0x8c8 := the set; the set's port by its id - 133 → 1, 172 → 2, 174 →
   3, 156 → 4, 170 → 5 (else 1) - into -0x1874 (mask -0x1870). The ports
   -0x6be + 4 k are loaded (CODE 2 0x15ac ff.) with 133, 172, 170, 174,
   156: **a world of set 174 draws from sheet 170, 156 from 174, 170 from
   156**. Sammy's sheets may well be drawn for that; the port does the
   same (`draw_sammy::set_sheet`).
2. The background: CODE 2 0x4060(-0x1644) - GetPixPat, BackPixPat and
   EraseRect on the level and the window. **-0x1644 is the background
   `ppat`** (129-138; NOTES called it "scenery"); 132, 133, 135-138 are
   patType 3, direct colour (16-bit pixels; ouro-tools' ppat.py reads them
   since 2026-11-16). -0x1646 (Quagmire's pattern ids) is not used here.
3. Rocket launchers (kind 2) as Quagmire's, their rects moved to the rocket's.
4. The lock (-0x1642): a button per step (sheet 191, mask 192; 11 x 12,
   the picture by the step, 14 apart, 64 above platform -0x163c, from x
   -0x163a; their rects kept at -0x160e + 8 k); a solved level draws them
   pressed (65 down the sheet) **and takes the lock off** (-0x1642 := 0).
5. Notes (sheet 132; three pictures; any other number keeps the last rect).
6. Items: first the background under each copied (CopyBits) into the
   offscreen -0x1942, side by side (the rects at -0x18ee + 8 i, the width
   used in -0x1886 and -0x47c); kinds 1-11 from the set sheet (as
   Quagmire's), 12 from sheet 186, 13 from 132.
7. Ladders (8 px pieces, the last one cut), platforms (the backgrounds
   under the trap doors saved into -0x193a first, 30 x 8 each, rects at
   -0x1956 + 24 i + 8 k, width used in -0x1944; then the ends, the middle
   pieces, the rest), walls (the one a lock holds saved into -0x193e
   first; a wall the level no longer keeps is taken out, `clr.b`).
8. Wires (-0x1680 + 8 i): three lines - black, the world's colour
   (-0x6be), black - and an end piece (sheet 188, 5 x 6 into 3 x 3) at
   each side.
9. The name box (CODE 2 0x3e5a) into the level and the window; the
   teleporters' domes (sheet 132; another one for those with the byte +2);
   the whole offscreen into the window.

`re/tools/sammy_draw.py` runs it in Unicorn after the build and records
every QuickDraw call (the ports as marker addresses, named by the global
and the PICT loaded there) - `re/work/sammy/diff/draw.txt`, and composes
the level picture (`re/work/sammy/levels/draw_NNN.png`). Level 1's
picture equals the running original's screenshot in MAME but for the
sprites, the name box and the status bar. All 100 levels draw.

**The port**: `quagmire_core::draw_sammy::still_parts` gives the calls
(`Paint`) and changes the state as the original (`Level::drawn` keeps the
saved rects, the lock's buttons, the rect variables). **Checked**
(`tests/diff_sammy_draw.rs`): every call of every level equal, 14 427 in a
new game and 12 000 in a game under way (`--preset game`: every level
solved, the even walls gone). Planted bugs caught (15 of 16): the set
mapping, the lock's place, step pictures and pressed buttons, "solved",
note 3, item 12, a ladder's last piece, the trap doors' save rect, a
platform's rest, the walls' looks, the wires' colour and right end, the
domes, the launchers' facing. **Not reached**: a wall built but no longer
kept (only when a wall goes in play, before a redraw); the state changes
(the lock taken off, walls taken out) are not compared.

## A level in the port (2026-11-16)

**The pack**: `ouro-quagmire-extract` on Sammy's application (told by
its `tPIC` resources) writes Sammy's pack (`pack::build_sammy`):
`pack.txt` with a second line "game Sammy the Cyclebot", `levels.txt`
(Sammy's scripts), every `tPIC` opaque in the screen's colours - sheets
and masks alike: Sammy pairs them by more than one rule (the lock's
buttons, 191, have one 11 x 12 mask, 192; 162/163 are no sheet pair) -,
the 11 patterns (patType 3 read by quagmire-original's ppat too), the 65
sounds. `re/work/sammy/ouro-sammy-data.zip`, 175 files. Sizes the original
loads the sheets at (CODE 2 0x1550 etc.) equal the pictures but for the
wires' ends (188: 6 x 12 drawn into 5 x 11) and kind 10's (162: no sheet;
no level has kind 10).

**The frontend**: `crates/quagmire/src/sammy.rs` executes the drawing's
calls on a 640 x 480 canvas - CopyMask as QuickDraw does it (the source
and the mask picture each stretched to the destination, copied where the
mask is black), the wires' lines -, and `ouro-quagmire <Sammy pack>
--level N --screenshot FILE` writes a level's picture (Sammy is not
playable yet). **Checked**: level 1 against the running original's
screenshot (MAME, `re/work/sammy/mame/level1.png`): every pixel the
drawing covers, but where the screenshot has sprites, the name box and
the status bar - 10 949 pixels, all equal. MAME's Quadra 700 shows the
palette's values through its video gamma (0, 34, 51, ... 255 as 0, 56,
75, 92, 108, 123, 137, 150, 163, 176, 188, 199, 211, 222, 232), which the
test undoes. Planted bugs caught: the mask a pixel off, a ladder a pixel
right. Not compared: the background (the direct-colour pattern; the port
shows its stored colours, see below), the name box (text).

**Through a dome into the next level** (2026-11-18): the special key
under a dome (state 50), then dissolving, state 55 (CODE 6 0x57c6):
Quagmire's (seg2:0x61d4, the teleporter marked used every frame) but at
sub-state 50, while playing, no story sequence and no end after level 50
- sound 450 (priority 9) and CODE 2 0x4fa6 through the teleporter (the
port had taken Quagmire's way: the right level, but Quagmire's reset and
no Sammy drawing). 0x4fa6 keeps the lives around the robot's reset
(CODE 1 0x63fa: the cards shown -1) and the status bar, whose card count
(0x5502) then sets cards shown and lives to 0 - without Quagmire's
exception for -1 with 3 lives; the next frame's status bar draws the
cards again. Checked: `dome_exit_l1` (level 1's exit into level 2,
walking on); the recorder leaves 0x4fa6's drawing out (the status bar's
picture, a black box: the frontend's).

**Playing in the port** (2026-11-18): a Sammy pack plays
(`crates/quagmire/src/sammy_play.rs`, no menus yet: New Game or `--level
N`, Esc quits; `--frames F --screenshot FILE` writes the window after F
frames). `sammy_screen.rs` keeps the offscreen, the window, the saved
backgrounds, the three save buffers and the sheets the game drew into,
and carries out the level's drawing (now kept in `Game::sammy_picture`),
the stamps and the sprite pass. What the original does there:
- **The robot's pictures** (CODE 2 0x2bb6 ff.): sheet 137 and mask 138,
  both mirrored for facing left (CODE 1 0x5420); the masks it blinks
  through while invincible (`-0x1858`, `-0x185c`) are mask 138 where a
  pattern is set - and the pattern is never fetched: `GetIndPattern(…,
  0, 9)` (CODE 1 0x28d6) does nothing for index 0, so it is the stack's
  leftovers (BUGS.md). The port takes every other pixel.
- **The sprite pass** (CODE 3 0x778) is Quagmire's with Sammy's band: no
  sprite between y 396 and 448 (the status bar); a group that reaches
  over the band's top is shown above it and below it (Quagmire: above
  only).
- **The status bar** (CODE 2 0x53b2, into the window): picture 129 at
  (0, 396) (CODE 2 0x53e0, at each level, offscreen and window: a
  CopyBits of the 639 x 52 picture into (0, 396)-(640, 448), so it is
  stretched by a column - in MAME's level 1 one of the black columns
  before 459 is doubled, everything right of it 1 px further right and x
  639 black; the port doubles column 444, which one cannot be told); the
  energy box (75, 409)-(140, 424) black, red up to energy / 2, yellow
  while invincible (0x569a); the fuel box (153, 409)-(218, 424) black,
  green up to fuel / 10 (0x5564); a robot card (sheet 132, (4, 0, 29,
  32)) per life in slots at x 240, 270, 300, 330, y 406 (0x54ac, 0x5426);
  a dot per projectile, rows of five 12 px apart from x 379 at y 414,
  424, 404, 434 (0x5946, 0x5a0a; the dot's picture by its kind, 0x58ec);
  the score in New York 18, yellow, at (554, 428), with sound 412 at
  10 000 and 20 000 points (an extra life; 0x5806). Each part is drawn
  only when it changed; the port draws them from the state every frame.
- **The level's drawing**: its CopyMasks name the level's offscreen as
  their destination, whatever the port - the domes come after
  SetPort(window) and are still in the offscreen.
- **The name box** (CODE 2 0x3e5a): Chicago 12, "Level N  name" at (9,
  17); a box from (4, 4) to (text width + 17, 21) filled white, framed
  black, and a frame 1 px further out in the world's colour (-0x6be).
  Seen in MAME: red in level 1. The port leaves it out since 2026-11-19
  (the status bar names the level, as in Quagmire's port: NOTES.md,
  "Port improvements").
Checked by eye against MAME's level 1 (positions, the energy box's end
at x 139), and pixel for pixel by a test (`the_status_bar_as_in_mame`,
with MAME's screenshot in `re/work`): the frame, the projectiles' dots and
"SCORE:" the same, through MAME's colour curve (each channel 0x33 → 75,
0x66 → 123, 0x99 → 163, 0xcc → 199, 0xff → 232: its display, not the
game); a doubled column at 500 is caught. Not compared: what the port
changed on the left, the score's digits, energy and fuel; a test (`sammy_screen::tests`) has the domes in the offscreen
and level 2 drawn after level 1's exit as when entered anew. The ending's
text lines: see "The ending's text lines".

**The background's colours** (decided by the user 2026-11-17): Sammy's
background patterns are 16-bit direct colour (patType 3). On the 8-bit
screen the original dithers them onto the system palette (MAME, level 1:
75 colours in a 130 x 90 piece of sky, a grainy error-diffusion raster;
nearest-colour mapping matches only about half its pixels). The port
shows the pattern's stored colours instead (about 1650 colours in the
same piece): compared side by side (stored, nearest colour,
Floyd-Steinberg onto the system palette, MAME), the stored colours look
best. QuickDraw's exact dither was not read; a faithful 8-bit view
would need it. Listed in NOTES.md, "Port improvements".

## The frames (2026-11-19)

As Quagmire's pack, Sammy's has every frame of its sprite sheets as a file
of its own, the unit a fan dataset replaces: `frames/GROUP/NAME.png`, 541
frames of 36 sheets (`crates/quagmire-data/frames-sammy.txt`). Unlike
Quagmire's, Sammy's sheets have their masks as separate pictures (mostly
the sheet's id + 1; the small sheet 132's is 131): a frame's alpha is its
mask at the same place (black: drawn), and loading puts it back there.
The lock's buttons (191) use their mask (192, 11 x 12) at other places:
their frames carry no alpha and the mask stays a picture. The whole
pictures (title, help pages, status bar, splash, 143, 150) stay pictures.

The list is made by `re/tools/sammy_frames.py` from three sources: the
cuts of a long run of the port (`census_of_the_cuts`: levels 1-100, six
seeds, 3000 frames of random keys each, and the ending three times; the
core is checked against the original), the original's recorded level drawing
(`diff/draw.txt`, `draw_game.txt`), and the opaque areas of each mask
(8-connected), so a sprite no run reached still has its frame; overlapping
rects merged, so a cut lies in one frame (more runs reach more cuts and
merge more: three seeds gave 603 frames, six 541). Frames are named by their place
in the sheet (`x78-y49`), grouped by role (`robot`, `small`,
`platforms-133`, the enemy kinds' names, `bonus`, `ending`).

Checked: loading the pack's frames changes no sheet and no mask; a frame
of another colour and alpha changes its place in the sheet and the mask;
one of the wrong size is refused (`frames_replace_their_part_of_sheet_and_mask`);
every cut of the original's level drawing (`sammy_frames_cover_the_original`)
and of the port's runs (`the_frames_cover_the_cuts`) lies in a frame. The
original's drawing found a lock button the port's runs never cut (level 17,
a game under way: (0, 65, 11, 77)).

Two oddities met on the way, kept as they are:
- The bonus' mask (221) is 31 x 175, its sheet (220) 47 x 351: the core
  takes the mask at the sheet's rects, and where the mask does not reach
  the port draws nothing. The frames keep that (alpha 0 there). Not
  compared with the original's screen.
- The crawler's (6) sheet 152 is 37 px wide, but a cut of it is at (79,
  6)-(97, 11) - past the sheet, so nothing is drawn (Quagmire's crawler
  frames on Sammy's smaller sheet).

## The ending's end (2026-11-19)

At `-0x16a` 200 the input routine sends Cmd-W (Abort Game) and the game
goes back to the title. The port takes that as the game won, as
Quagmire's end: the saved game and the timeline are removed (nothing to
continue), and level 100 counts as done - from the moment the ending
begins (`-0x16a` above 16: the last wizard gone; its time up to then),
since it has no exit teleporter to report a run (`Game::run`). Not
tested in a run to the end (the frontend's part; the core's ending is
compared, above).

## The ending's password (2026-11-19)

The ending's last line shows a password (`-0x2754`, from the prefs file
like the level codes; "Sammy Codes" lists it as "Ending scene -
KIIJKBB"). Password Continue (CODE 4 0x5c20 ff.) compares the typed code
with the stored ones in turn (CODE 1 0xac0), each a new game through a
teleporter (CODE 2 0x50d0(level, teleporter): level 5 teleporter 2 for
level 6's code and so on); the last, at 0x601a, is the ending's: level
105 (0x69), teleporter 2.

- Level 105 is empty (no world, no name) but for teleporter 2, which
  leads on to level 110, arrival 1.
- Level 110 is level 100, "Wizard's Empire", with two differences: no
  second wizard (enemy 2, kind 25, the one that cannot be beaten) and
  item 4 of kind 3 at x 250 instead of kind 7 at x 400. Its teleporter
  1 leads back to level 99, as level 100's.
- What makes level 100's ending happen is tied to level 100 exactly
  (`cmpi.w #$64, -$1648(a5)`, CODE 6 0x2982 and 0x29ec;
  `wizard_appears` in the port): only there does the first wizard, the
  second gone, appear at (230, 248) and set `-0x16a` to 10 (the robot to
  the middle, his last spell, the ending). In level 110 he is an
  ordinary wizard as in levels 35 and 70: he appears at random, throws
  his ball, and shot six times falls away for 2500 points; nothing else
  follows. The name box shows "Level 100".

So the password leads to a copy of the last level with one ordinary
wizard and no ending. Read from the code and seen in the port (level 110
started with `--level 110`: the wizard there and attacking); not tried in
the running original (the MAME runs used the twenty level codes only).
Not a bug (the user's view, 2026-11-19): written down as how it is. The
port has no passwords, so levels 105 and 110 cannot be reached in it.

## The ending's text lines (2026-11-19)

CODE 7 0x384c (line, time): `GetFNum("Star Trek")`; in the port
`-0x1878` (an offscreen) `TextFont`, `TextSize` 18, `MoveTo(0, 0)`,
`DrawString` - to measure: the pen's h after it is the width, `-0x140`;
if the line is "Password: " the password `-0x2754` (7 characters, CODE 1
0xeec) is drawn after it and kept in `-0x8be`. Then x `-0x13c` = (|640 -
width| + 1) / 2 (0x38c8), and in the window (`-0x181c`) the same font,
`MoveTo(x, 220)`, `ForeColor(whiteColor)` (30), `DrawString` (srcOr: only
the glyphs' pixels), the password again for that line, the time
`-0x13e`, `ForeColor(blackColor)` (33), `-0x16a` + 1. The wipe (0x396c)
copies the offscreen over (x, 200, x + width, 230) into the window.

The lines are Pascal strings in CODE 7 after the routines, at 0x4602 down
to 0x42fc (the first line last), each passed by `pea string(pc)`,
`move.w #time, -(a7)`, `jsr 0x384c(pc)` (0x3b8a ff.); the eighteenth is
"Password: " (0x42f0). The font is in the application: `FONT` 4608
("Star Trek": family 36, the name resource), 4620 (12 point) and 4626
(18 point: ascent 17, descent 5, leading 1, characters 0-127; an NFNT
with offset/width table, e.g. 'S' 2 px after the pen, 16 on).

The port: the extract tool finds the lines by that call pattern
(`sammy_texts::ending_lines`, checked: 17 and "Password: " last) and
writes them to `texts/ending.txt`, the font as `fonts/star-trek-18.png`
(the glyphs side by side, white) and `.txt` (its metrics, per glyph its
column, width, left and advance: `quagmire_data::font`). The frontend
gives the core the lines' widths (`Game::ending_widths`, not saved;
without them a line is 0 wide at x 320, as the differential tests'
recorder stubs it), so x and the wipe are the original's, and draws a line
into the window at the stamp (`Assets::draw_ending_line`). The password
line is not shown (the Ouro ports have no passwords): it is 0 wide.
Tested (`the_ending_lines_are_drawn_and_wiped`): the first line white,
centred, in the rows the wipe covers, at the core's x, and gone after the
wipe; planted bugs (no widths, a wrong width) caught. Not compared with
the original's screen (no screenshot of the ending yet).

## The notes' pages (2026-11-27)

Reading a note (state 80, CODE 6 0x4298) calls CODE 7 0x5840 at its fourth
frame: the last note with its flag +1 set gives its number (+0x10) and
`-0x162` (its index); a jump table at 0x58ea sends numbers 1-14 to fourteen
page routines (0x497c, 0x4aec, ... 0x5740); then the flag is cleared. Each
page routine:
- 0x4622: `SetPort` to the offscreen (`-0x1878`), `EraseRect` its port
  (white: Sammy never sets a background colour - no `BackColor`,
  `RGBBackColor` or `BackPat` in its code), the widest pen `-0x166` = 0, the
  baseline `-0x164` = 20, and the text's colour by the note's picture
  (+0xe of `-0x936 + 18 i`): 1 `ForeColor(blueColor)` (409), 2 redColor
  (205), 3 greenColor (341), else unchanged.
- Each line: `move.w #12; pea string(pc); jsr 0x4766` - the font by the
  size (8 "Freehand", 12 "Star Trek", 18 "Uncial", else "Chicago"; every
  page uses 12: FONT 4620), `MoveTo(15, -0x164)`, `DrawString`, the pen's
  h into `-0x166` if wider, the baseline + 22.
- Pages 1 and 2 only: 0x4680(`cicn` 130, corner 4) / (131, corner 2) -
  `PlotCIcon` 32 x 32, 5 from the edges of the page's rect (corner 1 top
  left ... 4 bottom right): a HELP sign over a crowd; three red wizards
  over the crowd.
- 0x483e: `ForeColor(blackColor)`, Courier 10, "Click the mouse to
  continue..." at (`-0x166` / 2 - 65, baseline + 8); the page's rect
  (0, 0, `-0x166` + 15, baseline + 18) framed black, and inside it (inset
  1) `ForeColor(cyanColor)` (273); copied into the middle of the 640 x 480
  screen ((640 - w) / 2, (480 - h) / 2); `Button` waits until the mouse
  button is down (not a new click: see BUGS.md); the screen put back from
  `-0x1884`.

The pages (the strings in CODE 7 after each routine): 1-10 the story (the
council asking Sammy to destroy the three blood wizards; from page 6 on
the wizards' side: "Sammy, you have been misguided...", the Blue Sect),
11-14 riddles for the locks and a warning ("A mother pelican is
nearby..."). Which note has which page is in the levels (+0x10).

**The port**: `ouro-quagmire-extract` reads the pages through the jump
table and each routine's calls (`sammy_texts::note_pages`: anything else
in a routine is an error) into `texts/notes.txt` (the click line, the four
colours as the 8-bit screen shows QuickDraw's standard ones, each page's
`[N]` with its icon and its lines), `fonts/star-trek-12` and
`icons/130.png`, `131.png` (`cicn.rs`: the mask as alpha). The core leaves
the number in `Game::note_shown`; the frontend (`sammy_note.rs`) takes it,
holds the game and draws the page as above until a click, a key or a pad's
button. Tests: the pack's fourteen pages and icons, the layout, level 1's
note read through the core and drawn (`level_1s_note_is_read_and_shown`).
Compared with the original in Basilisk II (level 1, D held to the note,
Q): the page's place, size, lines, colour, icon and frames are the same
pixel for pixel; the click line there is in Chicago, as the emulator's
System 7.5 disk has no fonts (`GetFNum("Courier")` gives 0, the system
font) - on a Mac with Courier, as in the port.

## The help (2026-11-19)

Game menu, Help... (CODE 2 0x112c): the screen filled black (`-0x46`),
the frame picture `tPIC` 163 (512 x 342: "Sammy the Cyclebot Help", a
title bar with a white caption field, the arrows, "Goto Menu", "Exit
Help") drawn centred: at ((width - 512) / 2, (height - 342) / 2) of the
screen's bounds, (64, 69) on 640 x 480 (`-0x26f8`, `-0x26fa`). Then page
1, and a `WaitNextEvent` loop on clicks (CODE 2 0x125a ff.; the rects
CODE 2 0x912 tests are the frame's, moved by the same offset):

| Rect (in the frame) | What |
|---|---|
| (12, 312, 40, 333) | back a page, from page 2 on |
| (470, 312, 499, 333) | on a page, up to page 10 |
| (128, 312, 225, 333) | Goto Menu: page 1 |
| (300, 312, 383, 333) | Exit Help |
| on page 1: (110, 103, 400, 128), (110, 143, 400, 169), (110, 187, 400, 213), (110, 229, 400, 254), (110, 269, 400, 294) | the topics: pages 2, 3, 6, 9, 10 |

A page (CODE 2 0xba8, page in 1..10 by the table at 0xd88) loads two
pictures by CODE 1 0x55e8 into offscreens: the page (512 x 237, drawn at
(0, 64) of the frame) and its caption (267 x 12, at (124, 48), the title
bar's field):

| Page | Picture | Caption | |
|---|---|---|---|
| 1 | 180 | 162 "Help Menu" | the topics |
| 2 | 304 | 303 | Overview ("The World is in CHAOS!") |
| 3-5 | 301, 302, 216 | 300 "Functions and Abilities" | three pages |
| 6-8 | 306, 307, 308 | 305 "Enemies" | three pages |
| 9 | 309 | 310 | Hints and Tips |
| 10 | 840 | 841 | Why Register? |

CODE 2 0xba8 (help, reveal, from the left, page): the page's two
pictures into offscreens; then
- the first page (reveal 0, CODE 2 0x122c): a 32 x 2 strip of the frame
  (480, 61) copied across the window in 30 px steps (CODE 1 0x6134
  moves the rect), the same for (480, 301) 32 x 4, then the page and the
  caption copied in. This happens while the screen is faded out: it
  cannot be seen.
- any other page (reveal 1): the window copied to the offscreen
  `-0x1884`, the page and caption into it there (and the topic frames,
  CODE 2 0x984), then revealed in 256 CopyBits of a 2 px column,
  (2(k - 1), 0)-(2k, 342) of the frame: k from 1 up (from the left: back,
  0x1290, and Goto Menu, 0x12fe) or from 256 down (from the right: on,
  0x12c8, and the topics, 0x1352 ff.). No delay: as fast as the Mac
  copies.

The fades (CODE 2 0x3a08 out, 0x3a54 in: the screen's colour table to
black and back to `clut` 128, a step a `SetEntries`, the steps as
argument): opening the help out in 30, the help drawn, in with 60;
leaving out in 30, the screen drawn again (CODE 2 0x2620), in with 45.

The port (`sammy_help.rs`) draws the same pictures at the same places,
takes the same clicks, reveals a page from the same side in 256 columns
(in 0.4 s: an estimate, the original's speed not measured) and fades
as the original (`fade::Fade`, a step a 60th of a second as Quagmire's;
the strip on the black screen left out). It adds keys: ← → the pages,
↑ ↓ and Return the topics on page 1 (framed in the frame's green), Home
the topic page, Esc leaves. Tested: the reveal half way and done
(`a_page_is_revealed_from_the_side`); the fades by eye.

Page 10, "Why Register?", is left out (decided 2026-11-19: the port plays
as registered): its line on page 1 is covered black, its topic does
nothing, the last page is 9.

## The main loop and New Game (2026-11-17)

**New Game** (File menu, CODE 2 0x5136; Quagmire's seg2:0x13ba): ticks
per frame `-0x47e` = 2, gravity `-0x466` = 0.2 (SANE), the keys page's
fade (0x3a08), level `-0x1648` = 5, `-0x8c4` = 0, playing `-0x8ca` = 1,
a hidden teleporter (CODE 5 0x3122(1, 0, 0, 1, 1, 1, false): to level 1)
and the robot's reset (CODE 1 0x6446(-0x1818)), then **CODE 2 0x4fa6**(1)
(Quagmire's seg2:0x1222): through teleporter 1 into its level - the
build (CODE 4 0x2d9c), the drawing (0x3f7e), the status bar, the robot
put at the arrival (CODE 1 0x6178). The other New Game, CODE 2 0x50d0
(level, teleporter), is Password Continue's.

**The keys** (`-0x2730` .. `-0x2726`: left, right, down, up, jump,
special) are key codes, compared with the bit number of `GetKeys`'s map
(`-0x400`); the keys page's defaults (CODE 2 0x2376): A, D, S, W, space,
Q. The prefs file holds the player's.

**The main loop** (CODE 5 0x6b5e; Quagmire's seg5:0x6b4c), per pass:
input (CODE 5 0x665a), then with playing and not paused (`-0x45e`):

| Routine | What (Quagmire's) |
|---|---|
| `TickCount` → `-0x3e4` | the frame's start |
| CODE 2 0x53b2(true) | status bar |
| CODE 3 0xa3c | the sprite queue cleared (18 slots) |
| | state `-0x17fe` 13 while `-0x180f` → 15 |
| CODE 6 0x4192 | death check |
| CODE 6 0x720c(-0x1818) | the robot's frame - only while `-0x16a` < 10; from 10 to 15 CODE 7 0x3780 instead |
| | if still playing: |
| CODE 3 0x19b8 | movers |
| CODE 3 0x506a(-0x1678) | enemies |
| CODE 3 0x1132(-0x1818) | the robot into the sprite queue (while `-0x16a` < 16) |
| CODE 3 0x195c, 0x188e | movers', enemies' sprites |
| CODE 3 0x1b88 | projectiles hitting (Sammy's five) |
| CODE 7 0x3a00 | (while `-0x16a` > 16) |
| CODE 3 0x1eee | projectiles' flight |
| CODE 3 0x282 | (Sammy's: CopyMask) |
| CODE 3 0x778 | the sprite pass |
| CODE 5 0x6336 | aiming by the mouse (window current) |

Then it waits until `TickCount - start >= -0x47e` - but with `-0x16a`
above 20 for 5 ticks. `-0x16a` is a sequence counter (CODE 7 0x3780 ff.:
still to name). `re/tools/sammy_frame.py` runs this in Unicorn (New Game,
then the loop with scripted keys; one dump line per frame).

**The robot's record** `-0x1818` (0x198 bytes; Quagmire's `-0xd30`):
+0x1a state, +0x1c sub-state, +0x22 rect, +0x2a old rect, +0x32 source
rect in the robot sheet, +0x3e / +0x40 energy shown / energy (131 full),
the projectiles at +0xee ff. (records of 34 bytes, `-0x1744` + 34 i,
i 1..5). Seen in level 1: state 1 (appear, 43 frames), 13 (standing with
a projectile ready), 5 (roll, sound 428), 6 (stop), 7 (jump, sound 426).

## The game in the port (2026-11-17)

Sammy plays in Quagmire's core (`Game::sammy`; `crate::sammy` holds what
only Sammy does). Its robot record is Quagmire's 0x10 bytes further on
from the state (list in `crate::sammy`), so the robot's routines are
shared and differ where Sammy's code does: a normalising diff of the two
state machines (Quagmire's seg2:0x4d2a against CODE 6 0x41f8: addresses
dropped, Quagmire's record offsets moved, globals and callees through the
routine map) finds 92 % equal; the rest are table sizes the port does not
have, and some real changes (a new state, the wires, the hook, the five
projectiles).

Found on the way:
- **Landing** (CODE 2 0x647c; Quagmire's seg2:0x391a): first the wires -
  jumping up with the hook out (+4 set, +5 not, +0x14 6..19) the hook's tip
  (4..7 px above the head, less +0x14) meeting a wire's line from above
  hooks the robot (sound 455, priority 6; +5 set, `-0x3e8` = 1, the
  robot hangs 6 px under the wire, +0x14 = 11; not counted as landed);
  then platforms (setting mode flag +1, clearing +2), then the **tops of
  walls** (their first end piece; sets +2; an enemy of kind 17 on that
  wall gets +8 = 500) - with the trap doors of the *platform* of the
  wall's number looked up (CODE 2 0x5c6c(rect, i)), then movers. Landed:
  +0x14 below 20 gets 20 more.
- The feet (CODE 2 0x5b7c): 4 / 6 px off for the arm (Quagmire 3 / 5), 6
  for the roll (4), and the running jump narrowed as the roll.
- Trap doors are 11 px high (Quagmire 8); opened, the platform's
  background is put back from the buffer (`-0x193a`) instead of erased.
- CODE 6 0x40fe (in the robot's frame): with the hook out (+4) and not
  hooked, +0x14 counts up to 11 (and above 20 down to 20, which takes
  the hook in: +4 cleared); hooked (+5), the robot hangs under its wire.
- The status bar: energy up to 131, fuel (+0x42) up to 655, +0x10 at -5
  set to 0.
- The frame runner needs the Sound Tool's state: CODE 1 0x2d40 reports the
  channels' priorities only with the tool open (`-0x3272`), else it
  leaves its caller's locals as they were (in Unicorn: whatever was on
  the stack).

- **The main loop in the port** (`Game::sammy_frame`, CODE 5 0x6b5e): the
  robot's frame only while `-0x16a` (`Game::sequence`) is below 10 (10-15:
  CODE 7 0x3780, above 16: CODE 7 0x3a00 - not ported, reported); the
  robot's frame (CODE 6 0x720c) is states, walls (CODE 6 0x6fa2) and the
  hook (CODE 6 0x40fe).
- **Walls** (CODE 6 0x6fa2): the robot's rect narrowed as its feet for
  landing, pushed out by the side it reaches past (Quagmire: by the way it
  faces). Flying (+0xa) also the platforms' end pieces, both edges of each
  trap door place (x - 13 and x + 25, also of the places with x 0) and both
  ends of each mover push it sideways (CODE 6 0x6eea: an upright piece 6
  px wide at x + 1, from y to y + 3 more; it reads the end pieces' stored
  8 bytes as a rect, of which left, bottom and right are the piece's).
- **The robot's sprite** (CODE 3 0x1132): mirrored facing left as in
  Quagmire (the sheet is 397 px wide too); invincible (+0x12, time +0x10)
  it blinks (the ordinary picture every third frame below 46), the time
  runs down but in states 50, 55, 60, sound 434 every 16 frames below 50,
  above 999 the status bar is drawn and 1000 taken off, at 0 +0x12 is
  cleared and +0x10 = -5; and energy lost is given back. Then the hook (+4,
  drawn from PICT 188) and the **helicopter** (PICT 186): starting (+0xb)
  its step +0xc runs 1..7 (sounds 447 at 1, 439 at 16), at 7 flying (+0xa)
  with steps 20..29; each round 2 fuel (sound 460), sound 436 below 14
  fuel, out of fuel +0xe = 10; out of fuel at step 21 or disintegrating it
  falls (state 10, 12 px wide, 1 px up). The hook's and the rotor's
  pictures: see "The drawing compared".
- **A life lost** (CODE 2 0x5284): also the helicopter, the hook and the
  invincibility reset, energy 131; the game over sound is 452.
- **Wide lifts**: a mover with its byte (+0x24) is 62 px wide, its picture
  (0, 33, 62, 39) in the set sheet (CODE 2 0x3f7e).
- The fall below the window: Sammy's window is 480 high (Quagmire 364).

`tests/diff_sammy_frames.rs` compares every frame the robot's whole
record (0x198 bytes, the port's fields written into Sammy's layout), the
level's tables (every field the port keeps, from -0x1680 to -0x8c8: wires,
lock, platforms, items, walls, ladders, movers with their rects,
enemies, teleporters, notes) and the sounds with `re/tools/sammy_frame.py
--scenarios` (`re/tools/sammy_scenarios.txt`; a scenario starts with New
Game, into another level by the hidden teleporter's destination): level
1 - appearing, standing, rolling, jumping, landing, walking off and
falling out of the window, a life lost, ducking, picking an item up, the
ladder - and walking in levels 8 and 20: 2240 frames equal. Planted bugs
caught: the energy after a life lost, the landing's y, the old rect not
taken over, +0x14 after landing. Not reached: the feet narrowed by the arm
or the roll at a platform's edge, landing on a wall, the hook, flying.
Since the bonus (below) the dump also holds Random's seed (`rng`), the
bonus's globals (`B`) and the record on to 0x1a0 (the fifth projectile
record ends past the 0x198 bytes); a scenario may name its own seed.

## The enemies and the bonus (2026-11-17)

**The dispatch** (CODE 3 0x506a, the enemy table `-0x1028 + 52 i`, i
1..7): kind → routine. Quagmire's 14 kinds where Sammy has them, the rest
new; kind 10 (Quagmire's piston) is in no level, kind 25 shares 16's
routine:

| kind | routine | Quagmire's | levels (of 100) |
|---|---|---|---|
| 1 eyeball | 3:0x487a | 3:0x38de | 3, 5, 7, 27, 42, 56 |
| 2 launcher | 3:0x2e80 | 3:0x1f42 | 16-19, 44, 46, 53, 63, 67, 72, 79-81 |
| 3 dragon (gopher) | 3:0x3056 | 3:0x2118 | 1, 2, 12 |
| 4 barrier | 3:0x339c | 3:0x245e | 11-14, 18, 22-24, 28, 51, 55, 64, 73, 76, 87, 88 |
| 5 witch | 3:0x3b48 | 3:0x2bea | 21, 22, 25, 39, 43, 54, 56, 64, 88 |
| 6 crawler | 3:0x4420 | 3:0x3484 | 17 |
| 7 bat | 3:0x3e74 | 3:0x2eec | many |
| 8 spikes | 3:0x2452 | 3:0x1530 | many |
| 9 mine | 3:0x2866 | 3:0x1944 | 13, 15, 18, 41, 64 |
| 11 bomb launcher | 7:0x32ca | 1:0x6842 | 31, 33, 34, 36, 48, 55 |
| 12 red robot | 7:0x2bb4 | 1:0x622c | 37, 38, 41, 42, 55, 59, 86, 98 |
| 13 slicer | 7:0x26ba | 1:0x5d32 | 81-84, 94 |
| 14 guard | 7:0x217c | 1:0x5806 | 24, 25, 48, 50, 87, 90 |
| 15 | 6:0x3316 | - | 7, 9-11, 18, 21, 22, 25, 28, 29, 32, 33, 36, 47, 49, 58, 62, 63, 68, 69, 74, 75, 89, 91 |
| 16, 25 | 6:0x266c | - | 35, 70, 100 (the wizard) |
| 17 | 6:0x18f6 | - | 38, 40, 45, 55, 58, 63, 68, 70, 84, 86 |
| 18 | 6:0x1038 | - | 27, 45, 53, 74, 75 |
| 19 | 6:0x62 | - | 86, 87, 94, 96 |
| 20 | 7:0x149a | - | 56-63, 65, 66, 72, 85, 93, 97 |
| 21 | 7:0x116a | - | 51-53, 56, 66-68, 71, 87, 88 |
| 22 | 7:0xb36 | - | 4, 5, 14, 32, 40, 52, 77, 91 |
| 23 | 7:0x530 | - | 42, 47, 49, 50, 52, 62, 83, 84, 92 |
| 24 | 7:0x0 | - | 71, 73, 75, 80, 84, 90-92 |

**Quagmire's kinds in Sammy** (the normalising diff of each pair; besides
the record size 50 → 52 and the score at +0x4a; all ported as Sammy's
branches of `crate::enemies`):

- An enemy killed is gone for good: eyeball, bat, mine, witch (twice) and
  guard clear the level's enemy flag (`-0x259b + 8 level + i`) where they
  go out.
- Bounds for 640 x 480: the rocket leaves at y 500 / x 650 (Quagmire 396
  / 526), the witch at x 650 (525), the bomb at y 490 (384), the red
  robot's shot at x 640 (512).
- The witch dodges any of the five projectiles (3:0x3a2e loops over the
  records at `-0x1744 + 34 i`: in flight +0, frames +0x1c, rect +0x12, dx
  +0x1e); its result register d7 starts as the witch's number (BUGS.md).
- The slicer gives 750 points (1000).
- The bomb launcher: a fuse piece burnt is filled black 2 px inside (CODE
  7 0x327a; Quagmire erases it to the pattern), and only one clear of the
  launcher (+0x28 - 8 > its left or +0x2c + 8 < its right; Quagmire: while
  a fuse has pieces).
- The red robot saves the offscreen under it into a port of its own when
  it fires (`-0x197a + 4 i`, 18 x 32, made at the first shot: CODE 1
  0x55e8 with picture -1) before stamping itself, and copies it back when
  the shot is gone (Quagmire erases to the pattern) - Sammy's levels have
  pictures behind them.
- The enemies' sprites (3:0x188e): kind 16 at sub-state 1 is not shown;
  each enemy has its own copy of its kind's sheet (`-0x1858 + 4 i`, mask
  `-0x183c + 4 i`; CODE 2 0x1550 loads one per enemy, so a routine can
  change one enemy's look: the hopper does); at the end the bonus.
- Dragon, spikes, launcher, barrier, crawler: the same.

**Kind 15, the hopper** (CODE 6 0x3316, `crate::sammy_enemies`): bobs on
its platform (+12; frames 2-13 facing right, 52-63 facing left, through
56 to 7); at 7 with the robot standing on its platform (mode flag +1, not
hooked +5, rotor not starting +0xb) it jumps at it (sound 433): flight
time `zone.right` = 2 · |round(1/gravity) · +10|, speed +6 = distance div
flight time, the rest (`zone.bottom`) one px at a time every flight / rest
frames; each frame it moves by (+6, round(single(gravity · t)) + +10), t
= +0x2e, the step in x taken back past its platform's ends; it turns in
the air (20-31 right, 70-82 left; flag +1 cleared at 31, set at 81)
only when the distance was at least the flight time the way it faces,
and lands at t = flight + 2 on its platform's y. At 25 / 75 (landing)
rand(12): 1 or 2 copy another pair of eyes over (237, 3) in its sheet
(CODE 6 0x3256). Touching the robot's feet in flight: energy - +0x32 a
frame (= +6 as built; the robot not in state 1, 50, 55).

**Kind 22, the dog** (CODE 7 0xb36; the help's Cocker Spaniel): walks
its platform (+12) at +10 px a frame (10; the flag +1: to the left), its
picture a column of 16 px rows from (0, 0, 27, 15) wrapping past 112,
and turns 5 px before an end in 8 frames (20-27 to the right, 30-37 to
the left; the turn sets +2). With the robot standing on its platform
ahead of it and +2 set it runs at it (50, sound 454) at 2 · +10 a frame,
biting: 10 energy a frame when its rect (4 px lower at the top) meets the
robot's (not in state 1, 50, 55); its picture (0, 144) or, within 70 px,
(0, 159). It stops 40 px past the robot, or 20 px before an end - which
clears +2, so it bites again only after a turn. Shot (500): sound 456,
back to what it did (+6 holds the last sub-state), 500 points lost.
Facing left all its frames are 29 px to the right in the sheet. Checked
by the sweep (levels 4, 5, 14, 32; level 14's dogs bite the robot);
planted bugs caught: the bite, the frame wrap, the turn's distance. Not
reached: stopping past the robot.

**Kind 23** (CODE 7 0x530; sheet 209): hovers (1-8, a beat of 4 pictures
in a column at x 0) and at the end of each beat, at rand(2) = 1, flies off
(10, sound 435) 6 px a frame towards the farther end of its platform (+12;
the distances from both ends in +0x30, +0x32, then the speed in +0x32;
equal distances: to the left), costing 2 energy a frame when it meets the
robot's feet (15; not in state 1, 50, 55); it hovers again 10 px before
that end, or at rand(27) = 5 (drawn every frame of 15). It holds an item
(kind +10): a hit (500) counts only while not flying off (+0x2e, the last
sub-state, below 10): +6 - 1, 100 points, sound 440 (the last 442); at 0,
400 points more, item 12 is built under it (CODE 5 0x2bce: kind +10, x +
10, its platform; not if the level no longer keeps item 12) and drawn
(its background saved at `-0x47c` in the items' buffer, the picture by
item 12's kind into the window and the level), and it flies out to the
right (20) and is gone for good past x 650. Checked by the sweep (levels
42, 47, 49, 50); planted bugs caught: the energy, the turn back. Not
reached: a hit and the item (Sammy's projectiles are not ported), equal
distances, the end's margin.

**Kind 17, the pelican** (CODE 6 0x18f6; "needs fuel for its young"):
its nest sits on wall +12 (state 1 stamps it: `zone` = (x - 4, y1 - 7, x
+ 12, y1), picture (0, 63, 16, 70)); `zone.bottom` then holds the nest's
mode (1 waiting, 5 fuel taken, 10 feeding, 15 fed) and `zone.right` is
0. The young are a second sprite (+10 their state, CODE 6 0x185c: a
picture from the sheet drawn `-dy` px high over the nest's top, the
sprite pass's old rect 2 px larger all round): they rise (1-6), open
their beaks (10-15; held at 12 while fed; sound 443 at 15) and sink back
(25-29); states 7-9 and 16-24 draw the scratch rects as they are. Waiting
off the window (2): with the robot holding fuel (or once hit) it comes
at the robot's height (top + 15) from the side it faces (650 / -50; 10 px
higher when the robot ducks; +0x2e = 1), 5 px a frame, following the
robot's bottom - 10 (2 px a frame, up 1 while the rotor starts), with
the other pictures and 1 px taller within 100 px (+0x2e 2), back to
waiting off the other side. Touching the robot's feet takes all its fuel
(mode 5); once hit (+6 = -100) and with no fuel left, it takes its life
(+6 = -200: the pictures 41 px further from 35 on, reset when the young
sink). With fuel taken, or at rand(800) = 5 (drawn each waiting frame),
it flies to the nest at its height (+0x2e 3-4, 2 px a frame), lands 9 /
3 px from it (+30: pictures 35-42), feeds 45 frames (mode 10) and
leaves (mode 15). Facing right its pictures are 152 px further. Hit
(500): sound 438, 2000 points. Checked: the sweep (levels 38, 40, 55,
58, 63, 68, 70: waiting) and `pelican_nest_l40`, `pelican_nest9_l40`
(seeds 19, 9: to the nest, feeding, leaving, at the robot); planted bugs
caught: the feeding's length, the beak held, the speed, the landing.
Not reached: fuel taken (the robot has none: no fuel item picked up).
Hits and the robot's death: `hit_pelican_l40` (the projectiles, below).

**Kind 20, the laser** (CODE 7 0x149a): a gun on a wall. Built (1) at
the x of wall +12, y +10, 20 x 9, on the wall's left side with the flag
+1 (x - 20) or its right (x + 8); +12 then counts the frames. Each frame
it turns one step towards the robot - sub-states 2 (up) to 8 (down), 5
level, pictures (0, 0 / 24 / 46 / 63 / 73 / 90 / 112), the rect growing
or shrinking at its top or bottom; facing left the pictures are 46 px
further and it keeps its right side: the direction comes from dy = its
top (+14 / +12 / +7 for 2 / 3 / 4) - (the robot's top + 15) and dx = its
near side - the robot's (0 → 1), by integer division: |dy / dx| >= 2: 2
or 8; else |dx / dy| >= 4: 5; >= 2: 4 or 6; else 3 or 7. With the robot
on its side, +12 above 15 and no bolt in flight it fires (sound 441): the
bolt (+0x26; +0x30 its direction) starts at the muzzle and moves (3, -7),
(5, -5), (7, -3), (8, 0), (7, 3), (5, 5), (3, 7) a frame (x mirrored
facing left), a sprite of its sheet; off the window (bottom < 0, right <
-10, top > 500, left > 650) it is gone and +12 starts again. On the
robot's feet (CODE 2 0x5b7c) it empties the energy. Shot (500): its
direction back from its picture, 150 points, sound 445, one of its +6
hits gone, and a flash over the muzzle for 3 frames (+0x2e 10-12; a
picture by the hits left, none at 1; wiped from the window through its
mask at 12). With no hits left (sound 448) it turns down (+0x2e = 100),
then (200) stamps its wreck (32, 58) into the window and the offscreen,
wipes the bolt and is gone for good. Checked: the sweep (14 levels: the
bolts left and right, the robot shot) and `laser_down_l72` (the robot
falls below it: turned down to 8, a bolt down), `laser_up_l66` (jumping
close: turned up to 2); planted bugs caught: the bolt's speed level, the
16 frames, the window's edges, the ratio 4, the robot's top + 15, the
right side kept, the bolt's start down; the hits in `hit_laser_l58`
(the projectiles, below). Not reached: a bolt up (2: the robot dies
first).

**Kind 21, falling ice** (CODE 7 0x116a): an icicle of rand(3) sizes
(+0x32; 9 x 14, 19, 24, pictures (0, 0 / 15 / 35), 10 px further when
the flag +1 is not 1). It starts above the window at its column (+12 =
its x), comes down 1 px every +10 frames (10) until its top is in the
window, then hangs (20) wobbling by +1, -2, +2, -1 px every +10 frames;
at each wobble rand(7) = 2 lets it fall (sound 457), as does a hit
(500): back to its column, +0x30 = 6 and counting, falling by
round(gravity · +0x30) a frame (30). Touching the robot (its whole rect:
the feet narrowed by CODE 2 0x5b7c are overwritten) once (+0x28 5 → 1)
costs 30 energy per size. Below y 540 it waits 14 · +10 frames (sub-state
counting) and comes again (1).

**Kind 24, the bomber** (CODE 7 0x0): waiting (1) with no bomb out, at
rand(25) = 5 it comes in at y +10 from beyond the edge it faces (the
flag +1: from x 650, else -50; 40 x 8, pictures (0, 0) / (41, 0), the
second frame 9 px lower, changing every 6 frames by +12) and flies 8 px
a frame (2). With no bomb out and the robot's bottom at least twice as
far below as the bomber's left + 20 is from the robot's right + 50
(facing left; - 50 facing right) it drops one (sound 437): 6 x 3 at
(left + 15, top + 5), moving +-4 px and falling by round(gravity ·
+0x2e) a frame (+0x2e from 9 on), gone below y 510. It explodes (sound
400, priority 30; +0x2e 200-205, picture (82, 0) 42 x 27 standing on
the surface) on a platform's or mover's top it passed this frame
strictly between its ends - the platforms first, each tested with the
rect the one before may have moved, then the movers unless one hit. The
explosion empties the energy on the robot's feet. Past the far edge (x
645 / -5) it turns and waits (1). A hit (500) gives 100 points and sound
449 and changes nothing (+6 keeps last frame's sub-state).

**Kind 18, the inchworm** (CODE 6 0x1038): on wire +12 (6 px high, its
bottom 1 px under the wire), crawling in cycles of 9 steps of 1-2 px:
10-18 to the left (the flag +1 set), 60-68 to the right; at the cycle's
start it turns round (21-27 / 71-77, sound 453) 10 px before the wire's
end, at rand(15) = 5 (drawn at every start) or after a hit (500: +0x2a
= 5, 50 points, back to its sub-state). Touching the robot's feet (17
px taller) while it hangs on a wire (+5) knocks it off: +5 cleared,
+0x14 + 20 below 20, `-0x3e8` = -5, state 7 sub-state 10 v 9 (a jump),
44 px tall, 12 px wide at its back. +10 not 1: its other colour, 63 px
lower in the sheet.

**Kind 19, the knight** (CODE 6 0x62): walks its platform +12 in steps
of 3 pictures (10-12, 15-17 to the left, the flag +1 set; 20-22, 25-27
to the right; which pictures by the way it faces, +2 set: left), turning
10 px before an end; between steps (1) it turns to face the robot (30-37
to the left, 40-47 to the right, sound 451, priority 2). After 20 steps
(+10), with no lance out, the robot within 80 px in y and rand(8) = 5
(drawn every step) it throws its lance (70-75 facing left, 80-85 right,
the picture 25 px wider; sound 429) at the robot's top + 10, left + 6
(+0x32, +0x30). The lance (+0x26, its state +0x2e; CODE 6 0x0 a step:
picture, move, next state) rises and levels out (10-22 left, 30-42
right), flies level (23 / 43) and goes down 1 px a frame (24 / 44) once
|its right - the target's x| / |its top - the target's y| is 5 or less
(a 0 below: BUGS.md); with +6 above 0 it falls in an arc instead (27 /
47: 2 px a frame, round(gravity · +0x30)). Off the window it is over
(+0x2e, +10 = 0); +6 then counts down, held at 2 or less. It empties the
energy on the robot's feet. Shot: nothing in this routine (500 is no
state).

Checked (18, 19, 21, 24): the sweep (levels 27, 45, 53, 74, 75; 86, 87,
94, 96; 51-53, 56, 66-68, 71, 87, 88; 71, 73, 75, 80, 84, 90-92: the
inchworm's cycles and turns, the knight's walk, turns, throw to the left
and its lance's flight and arc, the icicles' wobble and fall, the bombs
and explosions) and `knight_right_l96` (the throw and lance to the
right). Planted bugs caught: the icicle's roll, wobble and wait below, the
bomber's roll, the drop's ratio, the explosion's length, the inchworm's end
margin, roll and a step, the knight's roll, steps, slope, end margin, a turn
step, the lance's steps both ways and its arc. Not caught: the icicle's
damage (it never touches the robot), the bomb landing exactly from a
platform's height. Not reached: the icicle coming again, a robot on a wire
knocked off; the hits on the bomber and the knight: `hit_bomber_l75`,
`hit_knight_lance_l96`, `hit_knight_arc_l87` (the projectiles, below).

**Kinds 16 and 25, the wizard** (CODE 6 0x266c; levels 35, 70, 100 -
in 100 a second one, kind 25, at enemy 2; `crate::sammy_enemies`).
Waiting (1; kind 16 is then not shown), at rand(15) = 5 - drawn every
frame, and in level 100 only for enemy 2 or with the robot not appearing
- he appears 29 x 47: with the robot on a horizontal mover at (600, its
top - 80), else at y rand(346) (80 px lower if that overlaps the robot's
height) and x: rand(300) + 300 with the robot left of 150, rand(300)
right of 490, else behind it (rand(640 - right) + right facing left,
rand(left) facing right), 80 px further if that overlaps it; sound 444
(4) and `-0x16a` = 1 (`-0x16c` cleared: nothing reads it). He blinks
(2-7, pictures (30-149, 0) of sheet 16), and from the 8th blink at
rand(3) = 1 (drawn every 5) casts (20-24, sound 446), shrinks into a
ball (30-34; 15 x 15) and flies (35) at where the robot was then
(`zone`): a speed of +-(+10 - 2 · +6) px is taken on an axis while 0 and
the target lies beyond the ball on it; level with the target's lower
part (bottom - 5 .. bottom - 40) the y speed stops, over it the x speed
(+12 = 5: no new speeds); the target follows a horizontal mover the
robot stands on in y; its picture (16 px columns at row 48) by the
direction. Touching the robot's feet (his rect 2 px smaller, not at the
bottom) as a ball empties the energy. Off the window (top > 500, bottom
< -20, left > 660, right < -20) he waits again. Shot (500, by +0x32,
last frame's sub-state): blinking or casting (2-29) one of his +6 hits
is gone (not while `-0x16a` is 5): 500 points and a turn back (150-158,
sound 448), or none left: 2500 points, sound 430, he falls away
(100-101, 6 px a frame; gone below 500). As a ball, with the robot not
on a mover and `-0x16a` not 5, a shot sends it back (speeds negated, +12
= 5); else nothing.

**Level 100 and `-0x16a`**: the second wizard alone (enemy 1 gone) plays
452 (8) and sets 5 - his hits then cost nothing: he cannot be beaten; the
first alone (enemy 2 gone, the robot not appearing) appears at (230,
248) and sets 10. From 10 the main loop runs CODE 7 0x3780 instead of the
robot's frame and the input routine (CODE 5 0x665a) lets no key act: the
robot gets the picture (78, 49) 12 x 44, faces left and drifts 1 px a
frame towards (320, 300) - its bottom to 300; its left down to 320, but
up only while its *bottom* is below 320 (the original compares the bottom
there too: BUGS.md) - and there sets 15. His next cast (5 → 20, no sound
at 15) ends at 24 with `-0x16a` = 20 and him gone: from above 16 the
robot's sprite is left out and CODE 7 0x3a00 runs, the ending
(`crate::sammy_ending`):

- 20: the figure (pictures 311 / 312, made here as offscreens 92 x 230)
  at the wizard's rect, (0, 0) 35 x 47; then each frame one step of
  `-0x16a`: 21-30 (36, 0), 31 one column, 32-50 widening 2 px a frame
  (sound 431), 51-52 growing up from its foot to 52 px (sound 430), from
  55 twelve text lines (55-77 odd; CODE 7 0x384c: centred at y 220 in
  the font "Star Trek", 18 point, white; `-0x16a` + 1 when drawn, + 1 when
  wiped at time 20 - the mouse button cuts the time to 20 -, + 1 at time
  2, but not at 80 or 98), 79-81 a second figure rises out of the floor
  at (260, 247) (sound 444) and flies up off the window, twice, 83-87
  three more lines and 20 000 points (the robot from 87 in picture 311's
  (191, 0), 12 x 53), 91-93 two lines, 95-97 the figure changes (sound
  425), 98 both fly up 5 px a frame off the window, 100 a picture (0, 66)
  173 x 26 stamped at (233, 170) into window and offscreen (sound 425),
  101 50 frames, 110 the last line, "Password: " and the password
  `-0x2754` (time 200, sound 431), 112: 200.
- At 200 the input routine sends Cmd-W (Abort Game, CODE 4 0x6c46) and
  sets `-0x16a` to 0.
- While `-0x16a` is above 20 a frame lasts 5 ticks (CODE 5 0x6c52;
  `Game::frame_ticks`), else `-0x47e`.
- The texts: Sammy's thanks, the story of the Blue Sect and the three
  High Cardinal Counsels, Sammy annointed High Protector (the strings at
  CODE 7 0x42fc-0x4602).

Checked: the sweep (35, 70, 100: appearing, blinking, casting, the ball)
and `wizard_second_l100`, `wizard_first_l100` - with the scenario command
`gone=i` (the recorder clears enemy i's active byte, the test does the
same: the projectiles are not ported) - the whole ending to `-0x16a` 0 at
frame 2077; the dump now has the ending's globals (E: `-0x160` to
`-0x138`), and the test compares `-0x16a` too. The recorder stubs the
text line (CODE 7 0x384c: the time, `-0x16a` + 1, and x / width 320 / 0
in place of the font's - the port keeps the same; they only place the
wipe) and the mask's offscreen (CODE 1 0x56d2). Planted bugs caught: the
wizard's roll, y range, the move away from the robot, the blinks, the
ball's speed and window edges, the shrinking, sound 452, the middle's
picture; the ending's column, widening, growing, a text's time, the
rising's length and count, the points, the pause at 101, the pause not
at 98, the High Protector's height. Not caught: the robot's drift
compared by its left (the same in this run), both or either flying off
(they leave together), 87 or 88 for the High Protector (87 counts on to
88 first), the old rect at 52 (only the sprite). Not reached:
the hits (no projectiles), a wizard sent back, the robot on a mover, the
mouse button cutting a text short; the drawing (the text, the pictures)
is not compared.

**The robot's footing** (found on the way): Sammy's `ground_lost` (CODE 2
0x6248) never loses while flying (+0xa), takes a wall's top end as the
support when the robot stands on a wall (+2), and with the robot on a
wire (+5) tests the hand against the wire's ends (letting go when off);
lost sets +6 and clears +2. Sammy's jump action (CODE 2 0x7030) calls it
whatever the state - Pascal's `and` takes both operands - so a jump key
held in the air sets +6 each frame; it does nothing while flying, and
lets go of the wire when jumping from standing or from a roll.

**The bonus** (CODE 3 0x0, `crate::bonus`): while none flies, the
budget `-0x490` is below 400 and the robot's state is not 55, it comes
when projectile 1 flies right while projectile 2 flies left, or else at
rand(100) = 7 and rand(100) = 24 - both drawn every such frame. The
budget is 100 after New Game (the menu, CODE 4 0x5b6e) and grows by 150
each time, so it comes at most twice a game. It starts above the window
at x = rand(655) - 15, 3 px a frame down and to the middle (right when x
< 320), 22 animation steps of 16 x 16 in picture 220 (mask 221; a column
per bonus, rand(3)); sound 444 (8). Touched by the robot or by a
projectile in flight, once: 1 lives = 4, 2 projectiles = 20, 5000 points,
3 invincibility (+0x12, +0x10 = 4000) and full energy; sound 431 (2). It
flies on, shown, until it leaves the window at the side it heads to.
Under the port's rule of deaths instead of lives (CLAUDE.md, 1) the lives
bonus does nothing the player sees.

**The sweep**: `re/tools/sammy_frame.py --sweep` stands 400 frames in
each of levels 1-100 (`re/work/sammy/diff/sweep/`); the test
`sammy_levels_standing_frame_by_frame` compares them all and skips (lists)
a level whose enemies are not all ported. The recorder stubs CODE 1
0x55e8 (a new offscreen: a stand-in port with its portRect). Not compared
yet: the drawing (stamps) - the red robot's saved background, the fuse's
fill, the hopper's eyes.

Checked: `bonus_lives_l1`, `bonus_shots_l1`, `bonus_invincible_l1`
(seeds 346, 4734, 57037 bring it onto the robot standing at the start of
level 1). Planted bugs caught: the points, the step wrap. Not reached:
x = 320 exactly, a projectile taking it, the crossing projectiles.

**The projectiles** (2026-11-18, `crate::sammy_shots`): five records
at `-0x1744 + 34 i` (robot +0xd4 + 34 i, i 1..5): +0 in flight, +2 the
picture in the projectile sheet (`-0x1880`, mask `-0x187c`), +0xa the old
rect, +0x12 the rect, +0x1a the kind (from the robot's slot `b`; 1000-1004
exploding), +0x1c frames in flight, +0x1e / +0x20 the speed.
- The button (CODE 5 0x665a) throws with none in flight or when the
  record at the count of those in flight (at least 1) has flown more than
  6 frames (Quagmire: 7). The throw (CODE 2 0x7a24) is Quagmire's, but
  from aiming with the fifth record in flight it makes the first explode
  (Quagmire: the one in flight). State 14 (CODE 6 0x5e7a) is Quagmire's
  arm, to the frame.
- The launch (CODE 2 0x755a) takes the first free record: the 4 x 4 rect
  by aim group from the robot's top and the side it faces (up: left + 3 /
  right - 7, top - 1; the groups 2-4 beside the robot at top, + 15, + 23;
  down: top + 29), kind and picture from slot `b[count]` (CODE 2 0x58ec),
  the speed by aim through CODE 2 0x751c - Quagmire's but with aim 1 and 2
  swapped (BUGS.md): straight up is 2. The aim follows the mouse's height
  (y -22..5 for 2 in a 480 px window).
- Hits (CODE 3 0x1b88, after the enemies' sprites): each record in flight
  and not exploding against each enemy that can be hit (`hittable`: the
  launcher, barrier, spikes and piston never; others by sub-state); the
  bat with 4 px more each way, the pelican also by a 16 x 7 rect at its
  zone's top left (its young). A hit: the knight (19) counts +6 up, the
  dragon (3) +6 = 500, the hopper (15) gives 250 points, gets its other
  eyes (252, 20) and one jump less (+0x32), every other kind sub-state
  500; the projectile is erased from the window and the records after it
  move up (the fifth freed, `-0x169a`).
- The flight (CODE 3 0x1eee, after the ending's step): Quagmire's
  (seg3:0x106c) per record - gravity, the robot hurt by its own
  projectile after 10 frames unless invincible (+0x12), the explosion
  1000-1004 then the records move up, walls (2 px wider left, 3 right
  than Quagmire's) and platforms (trap doors), the sprite (id 30 + i),
  gone outside 640 x 480 (just freed: the records can have gaps).
- **A warp** (CODE 5 0x66e8, not in the help): three projectiles in the
  first three records, all flying straight up or down (dx 0) at three
  different x, take the robot - once a game (`-0x482`, cleared by New
  Game) - to another teleporter: from arrival 1 to 3 if the level has
  one, else 2; from 2 to 1, from 3 to 2 (`-0x8c6`, the teleporter it came
  in at, is set to it). Its feet 1 px above that teleporter's platform,
  5 px in from the dome; sound 414. In level 1 this is the way out.
- Sammy has no Option-key cheats (CODE 5 0x665a tests no Option): the
  port gives Quagmire's only to Quagmire now.

Checked (`re/tools/sammy_scenarios.txt`): `shot_right_l1`,
`shots_held_l1` (all five records, the first exploding to make room, gaps
from projectiles leaving the window), `shot_up_falls_l1` (the robot hit
by its own projectile), `warp_l1`, and hits on 16 kinds with the button
held - `hit_eyeball_l3`, `hit_hopper_l9`, `hit_mine_l15`,
`hit_crawler_l17`, `hit_witch_l21`, `hit_worm_l27`, `hit_bat_l33`,
`hit_wizard_l35` (the ball sent back), `hit_ice_l51`, `hit_slicer_l82`,
`hit_dragon_l12`, `hit_dog_l14`, `hit_bomb_l48`, `hit_carrier_l50`,
`hit_guard_l90`, `hit_knight_l96` (found by a scan of 63 levels in five
aims each, hooking the hit branch 3:0x1d8e). The hits brought out a slip
in the wizard's port (the ball sent back set +0xc, the original +0x28).
Planted bugs caught: 15 of 20 (the throw's gap, the burst at five, the
launch rects, the aim swap, the fifth freed, points, the hopper's jumps,
the hit's sub-state, the bounds, the warp's place, the slot cleared, the
records moving up after an explosion and a hit). Not caught, not reached:
the bat's wider rect (no hit on its edge), the time before the robot's
own projectile hurts (it falls back after 80 frames), the walls' width
(no projectile meets a wall), the warp from arrival 2 or 3, invincibility
against its own projectile. The drawing (the erase on a hit, the
explosion's last picture, the hopper's eyes) is not compared.

Hits on the kinds a walk and aim from the start did not reach, found by
the port (`crates/quagmire-original/tests/scan_sammy_hits.rs`, an ignored
test: every walk, side and aim of a level in under a second, where the
original in Unicorn takes about 60 ms a frame), then recorded and
compared: `hit_pelican_l40` (its young in the nest, shot from the
platform above; it comes, takes the robot's life, is hit again),
`hit_laser_l58` (three hits to its last: flashes, the turn down, the
wreck), `hit_red_robot_l37`, `hit_red_robot_l98`, `hit_bomber_l75`,
`hit_wizard_cast_l35`, `hit_wizard_blink_l35`, `hit_knight_lance_l96`
(hit while its lance goes down to the left: BUGS.md, the lance put back
3 px a frame) and `hit_knight_arc_l87` (hit while the lance rises: the
arc). Planted bugs caught: 16 of 20 (the points and sounds of the
pelican, laser, bomber, red robot and wizard, the pelican hittable only
once, the laser's flash length and last hit, the bomber's sub-state
kept, the wizard's turn back, the lance put back, the arc's start and
back step, the knight's count). Not caught: the young's rect edges (the
projectile hits well inside), the red robot not hittable while turning
(21; no hit reaches it in that state), the wizard's first blinking state
(2: the hit comes a state later).

**The special key and the lock** (2026-11-18, `crate::sammy_lock`).
Sammy's special key (CODE 2 0x7122) is its own routine, not Quagmire's
(seg2:0x42ba). In order, the first that applies:
1. A lock's button: lock on, not flying (+0xa), energy, standing (state
   0) on the lock's platform (`-0x163c`, mode flag +1), no press running
   (`-0x1636` 0), the place above the robot (5 px in, from 60 px above its
   feet) meeting button k's rect: state 60, `-0x1638` = k, `-0x1636` = 1,
   the robot moved under the button (its left - or right, facing left -
   at the button's).
2. A teleporter's dome (all five; not one with the byte +2 = 1; no
   one-way list as Quagmire's): state 50, +0x20 = its number.
3. A note on the robot's platform under its feet (CODE 2 0x5b7c): state
   80, the note's +1 set.
4. The hook: in the air (state 10 sub 2, 11 sub 10, 7 sub 10), not out
   and not hooked: +0x14 = 1, +4 set, `-0x3f0` = 5 px above the head.
5. Off a wire (state 0, hooked +5): +5 cleared, +0x14 + 20 (if below
   20), `-0x3e8` = -5, a jump (state 7 sub 10, +0x20 = 9), sound 455.
6. An item (twelve; state 45).
7. The helicopter: with fuel above 6 and not flying, it starts (+0xb, +0xa
   cleared, +0xc 1, +0xe 2); flying and +0xa set, +0xe = 10 (it lands).
   See "The helicopter".
8. Else, not hooked and not flying: a shrug (46).

State 60 is state 50's picture sequence (CODE 6 0x43d0, the arm up into
the button) and ends standing (0) instead of 55. State 80 (CODE 6 0x4298)
holds the arm out over 7 frames; at the fourth CODE 7 0x5840 shows the
page of the last note flagged (+0x10, 1-14: fourteen texts in CODE 7,
each a window of lines waiting for a click; `-0x162` = the note) and
clears the flag. The port gives the page as `Game::note_shown` for the
frontend; the texts are still to go into the pack.

The lock (CODE 3 0x282, each frame after the projectiles), `-0x1636`
counting from 1: at 9 button k shows pressed (sheet 191: column 12, row
step - 1, 13 px apart; sound 422) and k is entered into the first free of
`-0x1632 + 2 i` (at most the eighth); at 14 it is up again; at 18 the
count is cleared and, with as many entered as the combination is long
(`-0x1632`), compared with `-0x1618 + 2 i`. Right: both cleared, all
buttons shown solved (row 65) in the window and the level, sound 431, the
lock off, the level solved for good (`-0x1dc3 + level`); then the target
`-0x1634`: below 1000 a mover comes (lock flag set: active, its picture
(19, 24) or with +0x24 (0, 33), its rect 31 x 6 at its place) or a wall
goes (cleared; its background put back from `-0x193e` at `-0x18ee`), from
1000 on `kind * 1000 + level * 10 + i` takes wall i (1) or enemy i (2)
of another level out for good (`-0x1634` keeps i). Wrong: the buttons
show "wrong" (row 65, column 12), the entries are cleared and the count
set to 20, so at 22 all buttons are shown up again.

Checked: `lock_l19` (one button three times, wall 3 goes),
`lock_wrong_right_l17` (seed 2, combination 1 2 1: 1 1 1 wrong, then
right - mover 1 comes), `lock_other_level_l18` (wall 1 of level 20 out,
level 18 solved; the dump's new K, the kept table, compared),
`note_l1`, `hook_out_l1`. The recorder's new `at=x,y,p` puts the robot
standing on a platform (the locks lie where a scenario hardly walks to);
the note's page is jumped over (7:0x5872). Planted bugs caught: 16 of 20
(not: the place's top, the platform test, entering the step instead of
the button - the same in these levels - and a vertical mover's rect).
Not reached: teleporters 4 and 5, items 7-12, a note other than level 1's,
off a wire, the helicopter, the robot facing left at a button.

**The helicopter** (2026-11-18, `crate::sammy_flight`). The robot's
+0xb is the rotor out, +0xa flying, +0xc the rotor's step, +0xe 10 when
it is to land; fuel +0x42 (0..655, the status bar's).
- Fuel comes from item 12 (+ 450, sound 432). Sammy's items (CODE 6
  0x3e54) are Quagmire's with full energy 131, the status bar's
  projectile count redrawn by 3 and 4 (+0xf0 = 0), 12 the fuel, 13
  invincibility (+0x12, its time +0x10 + 1280 - at least 1280; sound
  431), and projectiles at most 20 (10). Taking one (state 45, CODE 6
  0x47d0) puts its background back from the items' buffer (Quagmire
  erases it) and marks it taken for good (`-0x227f + 12 level + i`).
- The special key with fuel above 6 starts the rotor; the sprite routine
  (CODE 3 0x1132) counts its steps (sound 447 at 1) and at 7 the robot
  flies, the rotor cycling 20-29 (2 fuel and sound 460 at 25; 436 at 28
  below 14 fuel). Out of fuel, or the special key again (+0xe = 10), it
  stops at step 21: the robot falls (state 10, the rotor winding down
  from 17 with sound 439 at 16).
- Flying, the robot stays in its state (13, aiming, or a roll): Sammy's
  input runs the key actions in state 13 too, and up or down do not
  leave it (CODE 5 0x692e, 0x69d0, 0x69fa). Up (CODE 2 0x6da6): 1 px for
  1 fuel; down (CODE 2 0x6f78): 2 px; left and right roll as on the
  ground, which is never lost while flying (CODE 2 0x6248). Jumping does
  nothing (CODE 2 0x7030).
- What stops it: above (CODE 2 0x6014, run by the up key and by the input
  every frame while flying, not with Command held), the head (its top 8
  px, narrowed as the feet) coming up through a platform's 12 px (unless
  a trap door there opens - tested 7 px higher), a wall's lower end piece
  (12 px) - 1 px back down - or a mover's rect and 5 px under it (the top
  set 1 px below). Below (CODE 2 0x5e98, the down key), the feet (the
  lowest 8 px) coming down to a platform (from 1 px under its top; unless
  a trap door opens) or a wall's top end piece: set 1 px above it, still
  flying. Sideways, platforms' ends, the trap doors' sides and movers'
  ends push it out (CODE 6 0x6fa2, `walls_sammy`).
- A mover does not carry it up or down while flying (CODE 6 0x4252), and
  a horizontal mover it meets with the up key held does not catch it on
  its top (CODE 3 0x1ada).
- A hard landing (state 7, sub-state 11; CODE 6 0x6d5e) costs 6 times the
  last step above 12 px, not on a wire (Quagmire: 2 times above 6). A
  fall from the top of the window when the fuel is out kills. Rolling or
  walking off a platform (state 10) lands the same way (state 7, the last
  step kept, CODE 6 0x6894).
- A running jump's landing (state 11; CODE 6 0x6a74) goes by the frames
  in the air instead (+0x20, from 1, one up before the landing test): 3
  times (frames - 6) when that is above 21, not on a wire (Quagmire: 2
  times the last step above 6). The port had Quagmire's (found in play,
  2026-11-18). Checked: `run_jump_far_l4` (200 px down at frame 32: 78),
  `run_jump_land_l3` (frame 27: nothing, Quagmire's rule 30),
  `fall_high_l3` (rolled off, 120 px: 6 x 14).
- Sammy keeps the key that ends aiming (`-0x10c`, CODE 5 0x6a18) but
  never reads it; Quagmire runs its actions the next frame (seg5:0x64a4)
  - the port did that for Sammy too until now.

Checked: `heli_l57` (fuel taken, up, right in the air, down onto the
platform, landed with the key), `heli_bump_empty_l57` (up into the top
platform, held 12 px under it; hovering until the fuel is out, the fall
and its landing), `heli_wall_l57` (into wall 3 and up along it),
`heli_wall_top_l57` (over wall 3 and down onto its top),
`item_invincible_l15`; later (with the scenarios' `fuel=n`)
`heli_mover_bump_l2` (up into a vertical mover coming down: held under
it, then carried up), `heli_mover_l6` (up into a horizontal mover: held,
pushed aside by its end, past it; down again), `heli_wall_end_l8` (a
wall's lower end holds the head), `heli_trap_l25` (up through a trap
door and down through it), `heli_low_fuel_l2` (7 is enough to start; out
of fuel it falls). Planted bugs caught: 17 of 22 (up 1 px and its fuel,
down 2 px, aiming kept, the kept key not replayed, the platform's 12 px
above, a wall's lower end, a mover above, setting down 1 px above and
from 1 px under a platform's top, the landing's 6 x, the fuel item,
invincibility, the item kept, starting from 7, landing with the key).
Missed: the head test every frame (only with Command held it differs
from the up key's), the trap door's test 7 px higher (the door opens
either way when the robot flies through), a horizontal mover met with up
held from above (`heli_mover_l6` meets it from below), a vertical mover
not carrying a flying robot, a hard landing between 7 and 12 px, more
than 20 projectiles.

**The hook and the wires** (2026-11-18). A wire (`-0x1680 + 8 i`, six)
is a line from x +2 to +4 at y +6. The robot's +4 is the hook out, +5
hooked, +0x14 the hook's reach (1..11 going out, 20 and more coming in).
- The special key in the air (state 10 sub-state 2, 11 or 7 sub-state
  10), neither out nor hooked, puts the hook out: +4 set, +0x14 = 1
  (CODE 2 0x7122). Each frame (CODE 6 0x40fe) it reaches 1 px further,
  up to 11; landing adds 20, and from there it comes back in, 1 a frame,
  until 20 takes it in (+4 cleared).
- Landing (CODE 2 0x647c) tests the wires first, with the hook out, not
  hooked and +0x14 6..19: the hook's tip (`top - reach + 4` to `+ 7`,
  now and last frame) coming down through the wire's top (the old tip at
  or above it, the new at or below), with the robot's left right of the
  wire's start and its right left of the wire's end (both strict), hooks
  it: +5 set, sound 455 (priority 6), its top 6 px under the wire (the
  height kept), +0x14 = 11, the platform = the wire's number, `-0x3e8`
  = 1. The result is "landed" (the falls and jumps go to sub-state 11,
  their v the last step), but +0x14 gets no 20 - and the hard landing
  costs nothing with +5 set. A standing jump reaches 19 px up, the tip 7
  px above the head: the robot catches a wire falling onto it, or at the
  top of a jump from just under it - not from below.
- Hooked, CODE 6 0x40fe holds its top 5 px under the wire every frame
  (1 px higher than the hook put it). It rolls along the wire as on the
  ground; the footing (CODE 2 0x6248) tests the hand (6 x 11 px above
  the feet at the side it faces) against the wire's ends; off them it
  lets go (+5 cleared). That branch never writes the routine's result
  (BUGS.md): the caller in the roll finds 0 in the slot, so the robot
  rolls on that frame and the next one tests the platform of the wire's
  number - lost, it stops (state 6) and falls.
- Off the wire: the special key standing (state 0) drops it into a jump
  (state 7 sub-state 10, v 9, sound 455 priority 2, +0x14 + 20,
  `-0x3e8` = -5); an inchworm (kind 18) meeting it knocks it off the
  same way (CODE 6 0x10c8). The jump key from standing or a fast roll
  lets go too (CODE 2 0x7030), but leaves the hook out at 11: coming down
  from the jump's top, it catches the same wire again.

Checked: `hook_wire_l82` (the robot put in the air above wire 1 falls,
the hook catches the wire; rolling right, then left to the wire's end,
where it stops; the special key drops it off), `hook_jump_l82` (the jump
key: off and hooked again), `hook_roll_end_l82` (a roll past the wire's end: one more frame
rolling, then the fall), `inchworm_knock_l53`, `hook_out_l1`. Found on
the way: hooking counted as not landed (the robot fell on, hooked), and
the hand off the wire ended the roll a frame early. Planted bugs caught:
14 of 25 (the reach held at 11, the landing's result and +0x14, the
sound, hanging 5 px under the wire, the hook coming in at 20, the
footing's missing result, the drops off the wire by the special key, the
jump key and the inchworm). Missed: the reach's lower bound 6 (it is 11
at every wire met), the tip's 1 px (the robot falls through several a
frame), the wire's ends to the pixel and the hand's width (the roll moves
4 px a frame), the 6 px under the wire (the hook's 5 px follow in the
same frame: equivalent), `-0x3e8` (not in the dump). Not reached: a running jump's hook (state 11), the jump key while rolling on a wire
(the routine's result is then the stack's leftover).

## The drawing compared (2026-11-18)

`re/tools/sammy_frame.py` records per frame, as `emu_frame.py` does for
Quagmire (and the input's drawing too: the up key's head test opens trap
doors), the sprite queue as the sprite pass (CODE 3 0x778) finds it (Q:
18 slots at `-0x3fe + 34 i`, each the sheet and mask, source, destination,
old rect) and every drawing call of the game routines (S: CopyBits,
CopyMask, EraseRect, lines...; not the sprite pass, the status bar CODE 2
0x53b2 or a level's drawing CODE 2 0x3f7e). The sheets the start-up loads
get stand-in pointers named by their PICT id (`P133`, mask `P134`); the
robot's are R / L (right, left; `-0x1864`, `-0x186c`) with the masks RM /
LM and the blinking ones RI / LI (`-0x1858`, `-0x185c`: invincible, the
robot is drawn through another mask), the buffers BI, BL, BT, the bonus
B, the ending N, enemy i's saved background V i. The level build copies
pointers on (the movers' set sheet `-0x1874`, enemy i's sheet `-0x1858 +
4 i` - the kind's own pointer, not a copy), so a pointer is named by the
first global that holds it. `tests/diff_sammy_frames.rs` names the
port's `Sheet`, `Source` and `Surface` the same way and compares both
lists every frame.

Found on the way:
- **The hook's picture** (CODE 3 0x1362, after the robot's): with the
  hook out, sheet 188's (0, 0, 5, reach) - the reach less 20 coming in, at
  most 11 - over the head (narrowed as the feet) at the side it faces (3
  to 9 px in), empty in state 30 or below the window, 1 px to the back in
  states 40 and 41; its old rect `-0x3f0`.
- **The rotor's** (sheet 186, old rect `-0x178`): flying, CODE 3 0x1082
  per step 20-29 a picture (9 to 33 px wide, 7 high) centred 6 px over
  the head, and the next step; starting and landing (CODE 3 0x170c), the
  rotor rising out of the head step px high (step 1 sets the old rect to
  the head's top line, 11 and state 30 draw nothing); landed (step 10),
  its place is copied from the offscreen into the window.
- The hook coming in (CODE 6 0x40fe, +0x14 at 20) moves the old rect's
  top 1 px up (CODE 1 0x6134(rect, 0, -1, 0, 0)) - the port thought it
  moved nothing.
- **The domes' lights** (CODE 3 0xd0e): Sammy's look at all five
  teleporters; a dome with the builder's byte (+2) - level 1's arrival -
  has its own scan line (30, 19 + step, 55) and picture (30, 0, 57, 18) in
  the small sheet, and types the level's password (CODE 3 0xa60: a
  string per level, copied to `-0x8be`) letter by letter into the status
  bar's "PASSWORD:" box (every sixth step, the letter upper-cased,
  DrawString from (14, 436) on, the pen kept in `-0x170`; `-0x3e6` set
  and never read). Not taken over (no passwords; NOTES.md, "Port
  improvements").
- **A trap door** opening puts the platform's background back from the
  trap doors' buffer (its rect from the drawing, `Drawn::trap_saved`)
  into the offscreen and the window, then the lines (Quagmire erases).
- The ending's text line is wiped by a CopyBits of the offscreen into the
  window (the port's `Stamp::EndingTextWipe` is now that copy).
- The game over (CODE 2 0x5284) fills the 640 x 480 window black
  (FillRect) before it is copied into the offscreen (seen in the sweep:
  levels whose enemies kill the robot standing).

Checked: every scenario (67) and every level standing (the sweep), every
frame's queue and drawing equal (planted bugs: `re/tools/mutate.py`, see
its usage; the scenarios alone in a few seconds each, `--sweep` with the
levels standing - the game over's fill only the sweep reaches). Planted bugs caught: 19 of 22 (the hook's
reach, side, old rect and the old rect's 1 px; the rotor's steps,
centring, height, rising, sinking and the copy when landed; the domes'
scan line and picture; the trap door put back and its buffer rect; the
game over's fill; the ending's wipe; `hook_duck_l1` since: the hook in
states 40 / 41). Missed: the hook's 11 at most (equivalent: +0x14 never
gives more), the hook in state 30, the domes 4 and 5 (no robot arrives there in these runs). Not
compared: the status bar's drawing,
the domes' typed password (left out), a level's own drawing (`tests/diff_sammy_draw.rs`
compares that), the ending's text, the notes' pages.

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
3. **One core, the game a parameter** (decided 2026-11-16, instead of a
   shared crate under two cores: the shared routines work on the game's
   state itself, and two cores would need that state behind traits):
   `quagmire_core::level::Title` (Quagmire, Sammy) says whose rules
   hold - sizes and counts, builders, later Sammy's own routines as
   modules. What both share stays written once. Quagmire's tests must
   pass unchanged at every step. Done so far: the level scripts (below).
4. **The near-same routines** (24 at ≥ 0.9: most enemies, movers, the
   status bar): diff each pair's code, port the difference as Sammy's
   variant (a parameter or a hook where small, Sammy's own function where
   not), each tested against both originals.
5. **Sammy's own**: the level scripts (the level reader for the jump
   table calls and the four switches), the robot (input, actions,
   flying, wires), the new enemies, 640 x 480 in the renderer.

Quagmire's movie engine, credits sign and keys page stay Quagmire's.
