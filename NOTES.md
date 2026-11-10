# Quagmire - notes on the original

How the original works: files, formats, code. Every finding goes here,
also the small ones - this is the specification of the port.

## The original

- **Quagmire 1.0** (`vers` 1: 1.0 final, file date 1993-09-10), shareware
  ($10) by **Tony Small** (CelluSoft; AOL "TonyS33"). Credits from the
  about screen (seg3 strings): title screen by Trevor Powell (Infini-D),
  background textures by Synesthesia, Sound Tool and Monitor Tool
  © 1993 Andrew Welch / Ambrosia; "Beat Cal / Stanford" (a Stanford -
  Berkeley joke, to be read in context).
- Story (PICT 180): the robot XCJH-56910, a "hum-bot", rescues the
  kidnapped Dr. Quagmire. "Levels upon levels" with short animated story
  sequences between some levels; passwords to jump ahead.
- Source: `Quagmire.sit` (StuffIt 5, Arsenic), one file `Quagmire`:
  type `APPL`, creator `LtFt`, **resource fork only** (1 187 258 bytes).
  `unar -k visible` writes it as AppleDouble (`Quagmire.rsrc`);
  `re/tools/prepare_work.sh` builds the whole work folder from the archive.
- `SIZE` -1: flags 0x4080, preferred 2 600 000, minimum 2 000 000 bytes.
- Shareware: "Type Command/P to Register!", a registration dialog
  (DLOG 139) and a password dialog (DLOG/DITL 999 "PassWord", with the
  sound "What's the password?"). The port plays as registered (rules).

## Running the original (Basilisk II)

`re/tools/make_emu_disk.sh` writes `re/work/emu/`: `quagmire.dsk` (8 MB
HFS with the game, made from the AppleDouble via MacBinary II and
`hcopy -m`), `basilisk.prefs` (Performa ROM, System 7.5 + Sound Manager
3.1 disk from `ouro-tools/systems`, 68040, 16 MB, 640x480x8,
frameskip 1), `shared/`. Headless with the monitor:

    EMULATOR_MONITOR_PORT=19840 SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy \
        ../ouro-macemu/BasiliskII/src/Unix/BasiliskII --config re/work/emu/basilisk.prefs
    python3 -I ../ouro-macemu/tools/emumonitor.py shot x.png

Shut the Mac down from the Finder (Special > Shut Down), not with the
monitor's `quit`: the System 7.5 disk is shared with the other ports.
Screenshots of the first run (2026-11-10) are in `re/work/emu/shots/`.

What the first run showed:
- **Start**: PICT 185 (robot with logo) centred on black, then the
  **title screen**: menu bar, black screen, PICT 128 at (64, 58) with a
  credits scroller: a small robot pulls signs along the rail ("Created
  By Tony Small / America Online - TonyS33", "©1993 by ... Ambrosia",
  "BE HONEST! PAY SHAREWARE!" ...; the seg3 strings).
- **Menus** are built in code (there are no `MENU` resources):
  - File: New Game ⌘N, Abort Game ⌘A, Password Continue... ⌘C, Review
    Movies..., Print Registration Form... ⌘P, Quit ⌘Q
  - Game: Pause ⌘P, Sound ⌘S (checked), Set Controls..., Help...
  (⌘P twice: Pause while playing, the registration form otherwise - to
  check in the code.)
- **Set Controls** draws PICT 141 at (64, 121) under a strip of the
  title (stars) and above the rail; the chosen key is framed in the
  action's colour. **Default keys**: Left **A**, Right **D**, Up **W**,
  Down/Duck **S**, Jump **Space**, Special **Q**; the mouse aims (up and
  down) and its button throws. The picture shows letters, `[ ] ; ' , . /`,
  Space and the keypad digits: only those can be chosen.
- **Help** is one page: PICT 180 at (64, 68); a click returns.
- **New Game** starts a "movie" (seg4): "YEAR: 2042 LOCATION: Dr.
  Quagmire's Laboratory", a white strip 512 wide with small sprites (the
  robot, the doctor in his wheelchair, a dome), captions ("The doctor
  seems nervous...", "Lets see... Computer systems off..."), and "Movie
  in progress. Press mouse button to skip." A short click skips it (the
  user, on a real run; the monitor's first `hold 300 ms` was not taken,
  holding 4 s was - why is open, maybe the movie was between polls of
  `Button` or the click came too early after the menu command).
- **Level 1 "Piece of Cake"**: the play area 512x364 at (64, 68) on
  the 640x480 screen: a tiled `ppat` background, the level name in a
  white box top left, thin platforms, spikes that come out of the
  platform and go back, two domes (start and exit?). The status bar
  below (y ≈ 362-410): PASSWORD (a green field), a blue and a red bar
  with a heart (energy?), three robot heads (lives), three dots, SCORE.
  The robot dropped off its platform, died and came back out of the
  left dome.
- Quitting wrote no file next to the game (nothing changed in the
  settings, though).

### Palette and gamma

- All 8-bit PICTs except 142, 146 and 154 carry the **standard Mac
  palette**, identical to `clut` 128 (index 0 white ... 255 black). The
  screen shows them **index for index** (the pixel counts per colour of
  PICT 180 match the screenshot exactly): no remapping as in S.C.Out.
- The screenshots' colours differ by the **video gamma table** of the
  emulated Mac (also in the Finder, not the game's doing):
  0, 17, 34, 51, 68, 85, 102, 119, 136, 153, 170, 187, 204, 221, 238,
  255 → 0, 39, 63, 84, 102, 119, 135, 150, 165, 179, 192, 205, 218,
  231, 243, 255. The port shows the PICT values; to compare a
  screenshot, undo this table.

### Speed and hidden keys

- `-0x5b4(a5)` = ticks per frame; New Game (seg2:0x1354, also 0x13ba)
  sets **2 → 30 frames per second** (the main loop waits until
  `TickCount - start >= 2`).
- **Option+S** (keys 0x01 + 0x3A, seg5:0x6782; at most once per 40
  ticks) cycles it 2 → 4 → 0 → 2 (30 fps, 15 fps, as fast as the Mac
  can) and plays sound 414 "Good".
- **Option+G** (keys 0x05 + 0x3A, seg5:0x66e0, same 40-tick guard)
  cycles the single `-0x59e(a5)` 0.2 → 0.1 → 0.6 → 0.2 (constants at
  seg5:0x6b2e/0x6b38/0x6b42; seg5:0x641e = round(x · 10)), sound 414.
  New Game sets 0.2. Used by multiplications in seg3 (0x10d8, 0x1118,
  0x1baa): most likely **gravity**.
- Keys are read from the `GetKeys` map at `-0x53c(a5)` (16 bytes; key k
  = bit k mod 8 of byte k / 8).

## Resources (947)

| Type | Count | What |
|---|---|---|
| `CODE` | 0-5 | 68k code, see below |
| `DATA`/`ZERO`/`DREL` | 1 each | initialised globals (THINK runtime); DATA holds only "Printer Dump" |
| `PICT` | 128-185, 190 | screens and sprite sheets, see below |
| `snd ` | 398-428 | 31 sounds, all format 1, one sampled sound, 8-bit, 11127.27 Hz (rate 0x2B7745D1) |
| `ppat` | 130, 134, 139, 140, 196 "Vines", 200 "Lamark", 201, 202 "White" | colour pixel patterns: background textures |
| `clut` | 128 | 256 colours (2056 bytes) |
| `cicn` | 128-132 | colour icons (dialogs?) |
| `DLOG`/`DITL` | 128 About, 139 Registration, 140, 999 Password; ALRT 128 | dialogs |
| `STR ` | 1000 | the joke text "This, boys and girls, is called an application..." |
| `LSP ` | 2000 | 18 bytes `0003 2000 0003 2000 0004 0009 1388 0000 0000`; unknown, not yet found in the code |
| `DDMS` | 808 | 24 bytes each, all identical (`DDIN` 0...0 1 0...); ids 128-440 and scattered up to 32742; no code refers to the type - almost certainly left by a compression utility (DiskDoubler-like), not game data |
| `ICN#`, `icl8`, `ICON`, `BNDL`, `FREF`, `LtFt`, `hfdr`, `vers`, `SIZE` | | Finder and balloon help |

The game has **no level resources**: levels are built by code (see
"Levels").

### Sounds

398 Beat, 399 Quagmire, 400 Pow, 401 Wink, 402 EyeDie, 403 Witch,
404 Throw, 405 HitWall, 406 Electro, 407 WitchDie, 408 Teleporter,
409 Bad, 410 Die, 411 Bat, 412 Hey, 413 Aya, 414 Good, 415 oomph,
416 Growl, 417 LevelClear, 418 "What's the password?", 419 EvilHit,
420 SliceOut, 421 EvilLaunch, 422 SlicerHit, 423 LaunchHit, 424 Launch,
425 Intro, 426 Jump, 427 FireRock, 428 Thrust.

`snd ` 417 "LevelClear" has **0 sample frames** (50 bytes, loop end
0xFFFFFFFE) - a silent sound. To check what the game does when it plays it.

### Pictures

All PICT v2 (0x0011 0x02FF) except 152, 184 and 190 (PICT v1). Every
picture is one bitmap opcode (183: four PackBitsRect bands); most are
PackBitsRgn (0x99) with a **mask region**, so `DrawPicture` draws only
inside that region. `ouro-tools/re/pict.py` (`render`) walks the
opcodes and draws them as QuickDraw does, region included. Depths: 8 bit
(the colour sprites and screens), 4 bit (135, 139), 1 bit (the masks,
152; v1 BitMaps 152/184/190, BitsRgn 0x91 in 136, 153, 155, 159, 163,
167).

The 8-bit pictures carry the standard palette (`clut` 128) except 142,
146, 154; those and the 4-bit ones (135, 139) use colours of the Mac's
**16-colour system palette** that are not in the 256-colour one:
(252,243,5) yellow, (255,100,2) orange, (221,8,6) red, (2,171,234)
cyan, (0,0,212) blue, (144,113,58) and (86,44,5) brown, (192,192,192)
and (128,128,128) grey. Drawn on the 8-bit screen, QuickDraw replaces
them through its inverse table. Seen: the yellow arrow of 142 in the
keys dialog is index 5 (255,255,0), the nearest standard colour. The
nearest colours for the rest would be 23 (255,102,0), 216 (221,0,0),
192 (0,153,255), 211 (0,0,204), 94 (153,102,51), 137 (102,51,0),
247 (187,187,187), 249 (136,136,136) - not seen yet (the inverse
table works with 4 bits per channel and may pick another one). The
pack should hold these sprites in the screen colours.

**Sprites and masks**: sprite N has its 1-bit mask in N + 1, except
131 = mask of 132 and 150 = mask of 130 (checked by size and cover: no
colour pixel outside its mask, except 137 (6 pixels), 130 (4), 172 (1),
174 (12) - `CopyMask` does not draw those). White pixels inside a mask
are drawn white (opaque). Drawing uses `CopyMask` (A817, 35 calls, 24 of
them in seg2).

**A region that cuts a sprite row**: PICT 133's region leaves out row 9,
columns 0-27 (the region's lines 9 and 10 invert that span and back),
and some pixels of the domes at the right; drawn without the region the
row would show. Whether the game's sheet has that gap (and it shows in
play) is to check in the emulator.

| PICT | Size | Depth | What |
|---|---|---|---|
| 128 | 512x364 | 8 | title screen (Infini-D, Trevor Powell) |
| 129 | 512x52 | 8 | the status bar: frame, password box, energy arrow and heart, "SCORE:" |
| 130 / 150 | 191x52 | 8 / 1 | the credits sign on its cart, robot frames pulling it (title screen) |
| 132 / 131 | 57x64 | 8 / 1 | small items: door/panel, robot head, sparks, a dome |
| 133 / 134 | 118x32 | 8 / 1 | level set: platforms (red/green/yellow), pipes, poles, bottles, domes |
| 135 / 136 "Eyeball Mask" | 21x240 | 4 / 1 | eyeballs (frames), blue eyes, a spark |
| 137 / 138 | 397x138 | 8 / 1 | the player robot, all frames |
| 139 / 140 | 112x57 | 4 / 1 | rocket launcher (two), fiery explosions |
| 141 | 510x247 | 8 | the keys dialog: LEFT, RIGHT, UP, DOWN/DUCK, JUMP, SPECIAL on a keyboard picture; mouse up/down aims, click throws |
| 142 / 143 | 120x55 | 8 / 1 | buttons OK, Cancel, Save Settings, check boxes, the arrow cursor (keys dialog) |
| 144 / 145 | 63x162 | 8 / 1 | a red dragon/bird creature, 6 frames |
| 146 / 147 | 69x46 | 8 / 1 | bars/cages (?), 6 frames |
| 148 / 149 | 66x108 | 8 / 1 | the witch on a broom, "POW!" |
| 151 | 512x364 | 8 | help page: teleporters ("stand underneath and press the special key"), items, the scoreboard (password e.g. "greendog", lower case; healthometer; bot cards = lives; projectiles, at most 10) |
| 152 / 153 | 37x19 | 1 / 1 | small black-and-white sprites (bats?) |
| 154 / 155 | 33x19 | 8 / 1 | bats |
| 156 / 157 | 118x32 | 8 / 1 | level set: wooden platforms, vines |
| 158 / 159 | 25x107 | 8 / 1 | spikes / flames (frames) |
| 160 / 161 | 97x47 | 8 / 1 | "BOOM!" |
| 162 / 163 | 17x27 | 8 / 1 | a small striped object (spring?) |
| 164 / 165 | 352x153 | 8 / 1 | story characters (kidnappers, Dr. Quagmire, "The Secretary is Mr. Z!", "Home Sweet Home") |
| 166 / 167 | 31x32 | 8 / 1 | a bomb / mine |
| 168 / 169 | 94x65 | 8 / 1 | a red-headed robot enemy, frames |
| 170 / 171, 172 / 173, 174 / 175 | 118x32 | 8 / 1 | more level sets (platforms, poles, bottles) |
| 176 / 177 | 101x16 | 8 / 1 | a ramp and arrow/spike strips |
| 178 / 179 | 89x53 | 8 / 1 | a man with a gun / guard (frames) |
| 180 | 512x364 | 8 | help page 1: the story and the game |
| 181 | 512x364 | 8 | help page: "Hints & Tips" (trap doors, 10 000 points = extra life, one projectile at a time, bottles ...) |
| 182 | 512x364 | 8 | "About The Author": photo of Tony Small, special thanks (Andrew Welch, Trevor Powell, Jason Pareti, John Calhoun, Dave Mark, Katherine Tompkins; testers), "Many of the digitized sounds are courtesy of Sound Library 2000" |
| 183 "Logo" | 498x342 | 8 | logo (four bands) |
| 184 "Logo" = 190 "Logo" | 99x73 | 1 | a scribbled signature/logo (identical resources) |
| 185 | 308x384 | 8 | the robot with the title (shown first at start) |

Help in the emulator showed only page 1 (180) and a click went back to
the title; 151 and 181 are help pages too - when they are shown is to
find in the code.

The play screen is **512x364** (title and full-screen pictures).

### Patterns (`ppat`)

`ouro-tools/re/ppat.py` decodes them: PixPat type 1 (full colour), an
unpacked PixMap tile and its own colour table; the 1-bit fallback
pattern is 50 % grey (`aa55...`) in all. All colours lie in the standard
palette (so they are drawn without change on the 8-bit screen). All
tile seamlessly.

| ppat | Tile | Depth / colours | Look |
|---|---|---|---|
| 130 | 128x128 | 8 / 47 | pale turquoise streaks |
| 134 | 128x128 | 8 / 102 | blue-pink worm texture |
| 139 | 128x128 | 8 / 28 | red lava rock |
| 140 | 64x64 | 8 / 19 | orange-yellow flames |
| 196 "Vines" | 128x128 | 8 / 33 | green vines on black |
| 200 "Lamark" | 128x128 | 8 / 58 | dark brown-gold rubble |
| 201 | 128x128 | 8 / 56 | turquoise streaks (level 1) |
| 202 "White" | 128x128 | 4 / 8 | white-grey marble |

**Level 1 uses ppat 201**, tiled from the top left corner of the play
area (screenshot with the gamma undone: 282 of 348 samples equal, the
rest are sprites and the name box).

## The code

- **THINK Pascal** (to be confirmed by the runtime's names): CODE 1
  starts with the Pascal string runtime (`%_CAT` at seg1:0, `%_COPY` at
  seg1:0x48), routines end with `movea.l (sp)+,a0; addq #n,sp; jmp (a0)`
  (Pascal convention: arguments pushed left to right, callee pops,
  function results in stack space reserved by the caller), the main
  program is the **last** code (jump table entry 0 = seg5:0x6c70) and
  calls the runtime init first. Globals A5-relative: below A5 0x1328
  bytes, above A5 0x500 (CODE 0 header).
- Segment names: CODE 1 "Main", CODE 2 "%_Profiler" (a name only; it
  holds game code), 3-5 unnamed.
- Jump table: 156 entries (seg1 95, seg2 33, seg3 13, seg5 9, seg4 6).
- **MacsBug names** exist only for Ambrosia's libraries in CODE 1
  (`dis/syms.txt`): Sound Tool (`OpenSoundTool` ... `DoubleBufferCallBack`,
  `InitSTVars`, `CreateDoubleBuffer`, from seg1:0x266c) and Monitor Tool
  (`OpenMonitorTool` ... `CTabToFractClut`: depth switching, clut fades).
  The game's own routines are unnamed.
- **Floating point**: `_Pack4` (SANE). The game logic (seg2, seg3, seg5)
  uses only three operations: `FX2S` 0x100E (single → extended),
  `FMULI` 0x2004 (extended × int16), `FX2S` 0x1010 (extended → single):
  `real` (single) variables multiplied by integers. Single × int16 is
  exact in extended (24 + 16 bits), so the result is single(x · n) with
  round-to-nearest-even - the same as Rust `((x as f64) * (n as f64)) as
  f32`. CODE 1 (runtime) uses more (comparisons, conversions to long and
  int: 0x1000, 0x100A, 0x2002, 0x2006, 0x280E, 0x2810, 0x17/0x19/0x1B
  environment calls).
- Random: seg1:0x530e (jump table 68) = `abs(Random) mod n` (Toolbox
  `Random`, via the runtime's longint mod at seg1:0xeac); called from
  seg1, seg3 (12x) and seg5.

### Segment roles (first look, from traps and strings)

| Seg | Size | Traps / strings | Role (guess) |
|---|---|---|---|
| 1 | 32466 | file I/O, menus, GDevice, palette, printing (`PrGlue`), Sound Tool, Monitor Tool | runtime, init, libraries, menus |
| 2 | 31350 | `CopyMask` x24, `NewCWindow`, `GetKeys`, "Level ", "PASSWORD:", "INVALID" | play screen, drawing, input, password entry |
| 3 | 16842 | `SetRect` x109, `SectRect` x24, SANE, `Random`, credits strings | objects / collisions (rect tests), about screen |
| 4 | 23696 | `Button`, `TickCount`, story text ("Hmmm... the robot!", "Sir, it looks like our only hope maybe that robot.") | story sequences |
| 5 | 27938 | dialogs (`ModalDialog`), `MenuSelect`, `WaitNextEvent`, `GetKeys`; level builder; main loop | levels, events, main program |

### Main program (seg5:0x6c70)

Runtime init (seg1:0x9c, 0x1fd0, 0x164, 0x17a); `OpenMonitorTool`
(seg1:0x30e6, depth 8); `OpenSoundTool` (seg1:0x266c); flags; init
routines (seg1:0x4a64, 0x510e); `HideCursor`; seg2:0x1d38 (window:
`NewCWindow`); `-0x558(a5)` = 0xBAA? (a low-memory address); seg2:0x32be,
seg2:0x31f8, seg1:0x7ca8, seg2:0x3f0; cursor; seg2:0x3c8; then the main
loop seg5:0x6b4c; on exit `FlushEvents`, `CloseSoundTool`,
`CloseMonitorTool`, `ExitToShell`.

### Main loop (seg5:0x6b4c)

- `-0x110(a5)` = WaitNextEvent available (trap 0x60 address ≠ unimplemented
  0x9F, via `NGetTrapAddress` at seg1:0x237a).
- Loops until `-0xe88(a5)` (quit) is 1. Each pass: seg5:0x645a (events,
  `GetKeys`). Then by state `-0x85c(a5)` (0 = not playing?, 1 = playing,
  other values?) and `-0x596(a5)`:
  - **game frame**: `TickCount` → `-0x52c`; seg2:0x14f0(true);
    seg3:0x948; if `-0xd26` = 13 and `-0xd2a` ≠ 0 then `-0xd26` := 15;
    seg2:0x4cc4; seg2:0x79a4(&-0xd30); if still playing: seg3:0xd38,
    seg3:0x40ba(&-0xc7c), seg3:0xbbe(&-0xd30), seg3:0xcdc, seg3:0xc28,
    seg3:0xede, seg3:0x106c, seg3:0x6b8; if the current port is
    `-0xd34` then seg5:0x5e7a (draw to the window?); then wait until
    `TickCount - start >= -0x5b4(a5)` (**ticks per frame**, 2 = 30 fps,
    see "Speed and hidden keys").
  - other state: seg3:0x228 and wait one tick.

### Levels (seg5:0)

Levels are code: seg5:0 takes the level number `-0xc7c(a5)` and
switches over **50** cases (`cmpi.w #$32` after `subq #1`); each sets
`-0xc7a(a5)`, a word through its argument and a long `-0x650(a5)`, then
places objects by calls with constant arguments (seg5:0x496e,
0x49ca, 0x4a14, 0x4b84, 0x4c28, 0x4ea2 ...). To read: what each
builder routine places, so the levels can be dumped (probe the routine
in Unicorn with stubs, as S.C.Out's level loader).

### Globals (A5-relative, first guesses)

| Offset | Meaning |
|---|---|
| -0x110 | WaitNextEvent available |
| -0x12c, -0x130 | `TickCount` for key repeat guards (Option+S/G) and suspend/resume |
| -0x528, -0x52c | `TickCount` now / at frame start |
| -0x53c | `GetKeys` key map (16 bytes) |
| -0x596 | 1 = no game frames (the main loop then runs seg3:0x228 once a tick); set/cleared in the event code seg1:0x7aea (suspend/resume?) |
| -0x59e | single: gravity? 0.2 / 0.1 / 0.6 (Option+G) |
| -0x5b4 | ticks per frame: 2 (Option+S: 4, 0) |
| -0x650 | long set per level |
| -0x85c | play state |
| -0xc7a | set per level (a picture or pattern id? values 0x8b-0xca) |
| -0xc7c | level number (1-50); New Game: seg2:0x1354(level) builds it with seg5:0 |
| -0xd26, -0xd2a | (13 → 15 when -0xd2a set) |
| -0xd30 | a record passed to seg2:0x79a4 and seg3:0xbbe |
| -0xd34 | the game window (port) |
| -0xe88 | quit flag |

## Tools

- `re/tools/prepare_work.sh <Quagmire.sit>`: the whole work folder
  (`re/work/`, gitignored): resources, PNGs, disassembly, Ghidra C.
- `re/tools/make_emu_disk.sh`: game disk and Basilisk II settings
  (see "Running the original").
- `re/tools/make_emu_package.sh`: `re/work/dist/Quagmire-Basilisk/` and
  the zip in the VirtualBuddy share (`~/Desktop/VirtualBuddyShared/Shared/
  Quagmire`, `SHARE=` to change; the prefs set `mag_rate 2` for Retina
  screens): Basilisk II + Quagmire to copy to another Mac (Apple Silicon, macOS 15+;
  no Homebrew): the ouro build with SDL2 compat, SDL3, mpfr and gmp next
  to it (`@executable_path` / `@loader_path`, signed ad hoc), ROM, a
  copy of the System 7.5 disk with Quagmire in Startup Items, the game
  disk, `Quagmire starten.command` (writes the prefs with the folder's
  paths) and `LIESMICH.txt`. Tested from the unpacked zip: all four
  libraries load from the folder, the game starts after booting. ROM and
  system are Apple's: for the user's own Macs only.
- Shared tools in `../ouro-tools/re` (for this game: AppleDouble input
  for `unpack_app.py`, more trap names in `disasm.py`, JDK choice in
  `ghidra/decompile_all.sh`, an opcode walker for all PICTs in
  `pict.py`, `ppat.py`).
- Ghidra finds few functions in seg2 (8): it is seeded only from the jump
  table; seeding from `link a6` would help (to do).

## Port improvements

None yet.
