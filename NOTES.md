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
  can) and plays sound 414 "Good" - the game's speed (checked in the
  emulator).
- **Option+G** (keys 0x05 + 0x3A, seg5:0x66e0, same 40-tick guard)
  cycles the single `-0x59e(a5)` 0.2 → 0.1 → 0.6 → 0.2 (constants at
  seg5:0x6b2e/0x6b38/0x6b42; seg5:0x641e = round(x · 10)), sound 414.
  New Game sets 0.2. It is the **gravity** (checked in the emulator):
  the fall, the projectile, the rockets and the bombs multiply by it
  (seg2:0x391a ff., seg3:0x10d8, 0x1118, 0x1baa, seg1:0x6b56).
- Keys are read from the `GetKeys` map at `-0x53c(a5)` (16 bytes; key k
  = bit k mod 8 of byte k / 8).
- **Option+T** (0x11, seg5:0x65d6): energy 114, lives 3, projectiles 10,
  sound 414 - **only while `-0xd9e` ("cheated") is clear**, and it sets
  it: so it works once, and not at all after any other cheat. Checked
  in the Unicorn run (re-throwing and pressing it again: no refill, no
  sound). `-0xd9e` is cleared only by the menu commands New Game
  (seg1:0x6fb2) and Password Continue (seg1:0x6ff2).
- **Option+M** (key code 0x2E is M, not the full stop - that is 0x2F;
  seg5:0x6552, at most every 25 ticks, sharing the guard time with
  Option+G/S): sound 414; if mover 1's speed (+0x22) is not 0 all five
  movers' speeds are set to 0 (the lifts stop), else each gets rand(2)
  (1 or 2 px a frame - restarted lifts may run twice as fast). Checked
  in level 2.
- Option+arrows (0x7B-0x7E, every frame while held): the robot's rect 2
  px that way.
- The repeat guards: `-0x12c` = TickCount when the key is seen, an action
  only when it is more than 25 (M) / 40 (G, S) ticks after `-0x130`, and
  `-0x130` = TickCount again whenever the key is held - so holding it
  never repeats; M, G and S share `-0x130`. Option+G and +S set "cheated"
  even when the guard holds them back, Option+M only when it acts.
  Port: `Game::option_keys`, `option_gravity_speed`; the frontend gives
  `Input::ticks` (60 a second).
- All of them (and the Option+arrows) set `-0xd9e`: seg2:0x49c8 then
  plays no movies after levels 10-40 (level 50 still ends the game), and
  the status bar shows "PASSWORD:  INVALID" instead of the level's
  password (seg2:0x102a).

### Input in play (seg5:0x645a)

- While playing, every frame: `GetKeys` into `-0x53c`; then for every key
  code 0..127 that is down (held keys act every frame, no edges, no
  auto-repeat): seg5:0x619e turns the code into a character by a fixed
  **US layout** table (0 → `a`, 1 → `s`, 2 → `d` ...; code 10, the ISO
  key left of 1, also gives `v`), and each of the six bindings equal to
  it calls its action on the robot record: left `-0xeb4` → seg2:0x4056,
  right `-0xeb2` → 0x40ec, down `-0xeb0` → 0x4182, up `-0xeae` →
  0x3fcc, jump `-0xeac` → 0x4220, special `-0xeaa` → 0x42ba. Keys are
  visited in code order, so with D (2) and Space (49) down together
  right acts first (seen in the frame runner: no jump then). In state
  13 the key is kept in `-0x108` for later and the state becomes 15.
  The previous map is copied to `-0x54c`.
- The mouse button (`Button`) while playing calls seg2:0x4916 (throw:
  `-0xca6` = projectiles left > 0 → state 12, then 14) unless one is
  in flight (`-0xc9e`, `-0xc82` ≤ 7).
- Events (`GetNextEvent`, or `WaitNextEvent` when the trap exists) only
  when not playing: menu keys, update events.

Details of seg5:0x645a, in order (2026-11-11):
1. The mouse button: throw (seg2:0x4916) unless a projectile is in
   flight near (`-0xc9e` set and `-0xc82` ≤ 7).
2. The key kept from state 13 (`-0x108`, 0x2B = none): its actions run
   first. When none is kept the original passes a stack word left over
   from earlier calls instead (uninitialised local `-0x1c(a6)`) - see
   BUGS.md.
3. `GetKeys`. With **Option**: Option+M (movers), Option+T (refill),
   and the **arrow keys move the robot 2 px** (0x7b left, 0x7c right,
   0x7d down, 0x7e up) - all only with Option held, all set "cheated";
   Option+G, Option+S as above.
4. With **Command**: Command+A abort, +P or +. pause, +Q quit, +S sound
   (as the menu keys); no key actions then.
5. Otherwise: every key released since last frame (down in `-0x54c`, up
   now) → its release action (left/right: seg2:0x3f10/0x3f3e - stop
   rolling unless a jump is kept; up: 0x3ec0; down: 0x3f6c); then every
   key held now → its press actions (left 0x4056, right 0x40ec, up
   0x3fcc, down 0x4182, jump 0x4220, special 0x42ba; each checks the key
   again). Keys go through seg5:0x619e (key code → character, US
   layout; codes 0..0x5c) and seg2:0 (character → key code); a key
   without a character keeps the character of the key before it in the
   loop (BUGS.md). In state 13 a movement key lowers the arm (state 15)
   and is kept for the next frame.
6. The key map is copied to `-0x54c`.

**Losing ground** (seg2:0x37e8, while rolling and stopping): the robot's
feet (left + 2, bottom - 8, right - 2, bottom + 2) against its support
(platform: x1 .. x2, y .. y + 5; mover: its rect, 4 high); no overlap →
it falls (state 6, then 10). On a platform also **trap doors**
(seg2:0x35fc): the platform's +8, +10, +12 are up to three doors' x
(0 = none), 18 px wide, flags +14..+16 "open". Feet (moved 1 px the way
the robot faces) over a door: it opens the first time (sound 408, the
area x - 6 .. x + 24 erased in window and offscreen, two lines drawn at
x - 6 and x + 24) and the robot falls through. Sets `-0xd2d` (+3 of the
record, one of the mode flags).

**Sound channels in the logic**: rolling plays "Thrust" (priority 3)
only if no channel plays a priority-3 sound now (seg1:0x49f4 asks the
Sound Tool's `ChannelStatus`); seg1:0x4a30 waits until both channels
are quiet (losing the last life, seg3). The port's core gets the two
channels' priorities from the frontend's mixer.

**The robot's sprite** (seg3:0xbbe): facing left, the source rect is
mirrored in the 397 px wide robot sheet (seg3:0xb88: left = 397 -
right) and stays so in the record (the left-facing sheet is the
mirrored picture); then rect → last frame's rect (+0x12).

### "Quagmire Prefs" (seg1:0x510e reads, 0x4fbe writes defaults)

A text file of numbers (THINK Pascal `read`/`write`): 36 (a check: any
other value and the file is written anew with defaults), the six key
bindings as character codes (left, right, down, up, jump, special;
defaults `a d s w` space `q`), 15 random numbers (ignored), **9 × 7
password letters** into `-0xf00 + 8 k` (k 0..8; one password per 5
levels: Password Continue calls seg2:0x1354(level 5, 10, ..., 45,
teleporter 2)), then 108 more random numbers as padding. The defaults
draw every password letter with seg1:0x4cfa = `a` + rand(12) - 1, i.e.
**`a`..`l`, generated at random when the file is first written**: each
copy of the game has its own passwords (the help page's "greendog" is
only an example). The port keeps them the same way: made once,
stored with the settings.

### Password Continue (seg1:0x6ff2)

Clears "cheated" (`-0xd9e`), plays 418 "What's the password?" and asks
(seg5:0x5c78, DLOG 999): the field starts with the last answer
(`-0x850`); OK takes the text with A-Z made lower case and cut to 12
characters, Cancel gives "nonex". Then, in order:
1. one of the nine level passwords (`-0xf00 + 8 k`, 7 letters `a`-`l`,
   made per copy: "Quagmire Prefs") → seg2:0x1354(level 5 k + 5, 2);
2. "nonex" (Cancel, or typed) → nothing;
3. a joke word → its text in DLOG 140 (seg5:0x511e: ParamText, OK),
   then back to the title. The words and texts are Pascal strings after
   the routine (seg1:0x7539-0x7a9b), checked in this order: greendog
   (the help page's example: "Did you really think Tony would make
   "greendog" a real password???"), cellusoft, shareware, quagmire,
   stanford, tony small, lawyer, harvard, wood, yale or princeton (one
   text), fund;
4. anything else → New Game (seg2:0x13ba): a wrong password starts the
   game at level 1, without a message.
No other word does anything (no cheat or level password beyond the
nine). Review Movies (seg1:0x731a) compares only "nonex" and the nine;
anything else plays the intro alone. The port has neither (rules: no
passwords).

### Set Controls (seg2:0x2f82)

The keys dialog, from the Game menu (also while playing: seg2:0x31d2
saves the play window first and the end restores it).
- A window 512 x 257 (`NewWindow`, white) centred on the screen's width,
  top (h - 257 + 20) / 2: (64, 121) on 640 x 480. PICT 141 at its frame,
  a black strip (509, 0, 513, 210); PICT 142 / mask 143 loaded as a
  sheet: the arrow (75, 24, 95, 37) and the pressed buttons.
- The keys are worked on in a copy (`-0xea8`, actions 1..6 = left,
  right, down, up, jump, special as in `-0xeb4`); the chosen action in
  the dialog's frame (`-0x1c(a6)`), 1 at the start.
- seg2:0x271c draws the six keys' frames, pen 2, in order 1..6, each in
  its action's colour: red 205, yellow 69, cyan 273 (down), green 341
  (up), blue 409, magenta 137 (the names on the picture in the same
  colours). seg2:0x254e is a key's frame rect: rows of keys 16 apart -
  `q`..`]` from (231, 33), `a`..`'` from (235, 50) (17 high, the others
  18), `z`..`/` from (243, 67), the keypad's 7 8 9 / 4 5 6 / 1 2 3 from
  (434, 33 / 50 / 67), keypad 0 (434, 83, 466, 102), space (275, 83,
  379, 101).
- seg2:0x1f5c maps a character to its key's index (q..] 1..12, a..' 21..31,
  z../ 41..50, keypad 7 8 9 61..63, 4 5 6 71..73, 1 2 3 81..83, 0 → 0,
  space → 100; anything else 500: not on the picture); seg2:0x21f8 back.
  44 keys can be chosen; the digits are the keypad's (a typed digit of
  the number row frames the keypad key, and only the keypad works in
  play: seg5:0x619e knows only the keypad's digits).
- seg2:0x2c4c, the event loop (`WaitNextEvent`, sleep 60): Return held
  (`GetKeys`, 0x24) is OK. A keyDown's character (`message & 0xff`, as
  typed: the keyboard layout's, Shift included - `A` is not on the
  picture) goes through seg2:0x2884 (on the picture?) to seg2:0x280a:
  only when **no action has that key yet** (the chosen one included), the
  old frame is drawn over in black, the key set and all frames drawn
  again. So a key taken by another action must first be given away.
- A mouseDown (point in rect seg2:0x24a0: strictly inside) checks OK
  (76, 224, 145, 243), Save Settings (356, 224, 478, 243), Cancel (181,
  225, 255, 242); each draws its pressed picture (142: OK (0, 0, 69, 19),
  Cancel (0, 20, 74, 37), Save (0, 38, 120, 55)) and ends the dialog; OK
  and Save copy the keys back to `-0xeb4`, Save also writes the prefs
  (seg1:0x4ea6). Then the names' rows (x 0..210; y 14..40 left, 44..60
  right, 75..91 **up**, 108..135 **down**, 143..170 jump, 181..207
  special) choose an action (seg2:0x2b9e: the old arrow drawn over in
  black through its mask, the new one drawn - seg2:0x2acc: at (14, 14 /
  44 / 108 / 75 / 143 / 181) for actions 1..6). Then a click on the
  keyboard picture (seg2:0x28b0: each key's rect 16 x 17, keypad 0
  (434, 84, 466, 101), space (275, 84, 378, 101)) gives that key as a
  typed one would.

Not ported (the Ouro ports' rule: special menus like this one become a
modern settings page, decided by the user 2026-11-12; see "Port
improvements"). Read from the code; the key tables were also run once in
Unicorn and matched the reading.

### The robot (record `-0xd30`, seg2:0x79a4 → 0x4d2a)

State `-0xd26`, sub-state `-0xd24` (frame counter), rect `-0xd16`
(top, left, bottom, right; the robot is 44 high), source rect in the
robot sheet PICT 137 `-0xd0e`, facing `-0xd29` (1 = right), energy
`-0xd00` (114 full), lives `-0xd04`, projectiles `-0xca6` (10), fall
speed `-0xd20`, platform `-0xd28`. seg2:0x4d2a switches over the state
(0..55, seg2:0x7816) and in most states over the sub-state; an
animation step is seg2:0x7a10(next sub-state, source rect, deltas for
left, top, right, bottom): the robot's motion is scripted frame by
frame, the deltas mirrored when it faces left. `re/tools/robot_anim.py`
lists all states and steps (`re/work/diff/robot_states.txt`, 180 of the
198 steps; the rest have computed arguments).

Seen in the frame runner (scenarios in `re/tools/scenarios.txt`):

| State | What | Seen |
|---|---|---|
| 0 | stand (36 idle frames) | |
| 1 | appear: 43 frames, the rect grows 1 px a frame out of the platform to 44 px; sound 398 "Beat" (priority 12) | New Game, after a teleport, after a lost life |
| 3 / 4 | turn to face left / right (6 frames), then roll | |
| 5 | roll: 4 px a frame, frames 6-7-8 repeating, sound 428 "Thrust" | |
| 6 | stop rolling (about 5 frames) | |
| 7 | jump standing: up 5, 4, 4, 3, 2, 1, 0, 0 px and down 1, 2, 3, 4, 4, 5 (19 px, 14 frames; the fall step below with v from 0), sound 426 "Jump" | |
| 10 | fall: speed v from 10, down `round(gravity · 4 · v) - 6` a frame (seg1:0x4b9c; gravity `-0x59e` 0.2: 2, 3, 4, 4, 5, 6, 7, 8 ...), v + 1; seg2:0x391a lands; below the window (top > portRect.bottom 364): sub-state 3, **energy -7 a frame** (sound 413 "Aya") until ≤ 0, then a life is lost (seg2:0x141e) | rolling off a platform |
| 11 | running jump: jump while rolling with the roll past its 4th frame (seg2:0x4220; earlier the jump is kept in `-0x54d`); about 12 frames, 40 px far | onto the lift in level 2 |
| 13 | **aiming**: holding a projectile, the frame chosen by the aim `-0xca0` (1-17); with projectiles left, state 0 goes through 12 (seg2:0x4916) into 13 in the same frame | standing |
| 16 / 17 | the arm moves down / up a group of aim values (1-3, 4-7, 8-11, 12-14, 15-17; seg5:0x5e0c), one frame | moving the mouse |
| 12 / 14 | throw (from 0 / from 13): 5 frames, sound 427 "FireRock", a 4x4 projectile towards the mouse (record `-0xc9e` flag, rect `-0xc94`), projectiles - 1 | |
| 20 / 22 / 21 | to the ladder going up (x snaps to the ladder), climb up (18-frame cycle, 16 px: the rect moves 4 px at sub-state 6, 2 px at 7-12, the frames 1-6 and 13-18 only change the picture), hang (when up is released at the end of a cycle) | `w` at a ladder |
| 26 / 24 | stepped off at the top or foot (seg2:0x4bba: put on the platform there), turn away from the ladder; left / right while hanging: turn away and **fall** (`-0xd2a` set, state 24 ends in 10) | |
| 25 / 23 | to the ladder going down, climb down | `s` at a ladder top |
| 30 | disintegrate (energy ≤ 0: seg2:0x4cc4, sound 410 "Die"), 21 frames, then a life is lost | |
| 40 / 41 | duck (down without a ladder, 6 frames down, held), get up (down released: back through the frames from where it is) | `s` standing |
| 50 / 55 | teleport: 14 frames, then 49 frames dissolving (the rect shrinks to nothing), then the next level is built and state 1 | `q` under a dome |

Hazards seen: the small mine (enemy kind 9, 12 x 5) takes half the
energy (-57) and plays 400 "Pow"; spikes (kind 8) set the energy to 0 when they
are up - their counter (+8) runs 20..59 down (rect top 217) and 300..
337 coming up and going down (top 201 = fully up); the timing comes
from the builder's arguments (+6, +10). A rolling robot passed spikes
that were down. The lift (moving platform) moves 1 px a frame; the robot
standing on it moves with it.

### The special key, teleporting, items, death

- seg2:0x42ba (the special key, standing only): an active item meeting
  the robot's lowest 10 px → state 45 (pick up, `-0xd20` = the item);
  else, with energy left, a dome meeting the robot's rect 5 px narrower
  from 60 px above its bottom → state 50 (`-0xd20` = the teleporter) -
  except the ways back that are closed (destination, level): (0, 1),
  (10, 12), (11, 12), (20, 21), (30, 31), (40, 41), (15, 16), (25, 26),
  (35, 36), (45, 46), (5, 6), (48, 50); else state 46 (a shrug, 4
  frames).
- State 50 (seg2:0x4dc2): 14 frames into the dome, then 55. State 55
  (seg2:0x61d4): the teleporter is marked used; the picture shrinks from
  the top for 43 frames, then the robot is a point (source and rect
  empty) until sub-state 50: seg2:0x49c8, then (still playing)
  seg2:0x1222 builds the next level.
- seg2:0x49c8: through teleporter 2 (the exit) of level 10 or 11, 20,
  30, 40 a story sequence (CODE 4: 0x2b6a, 0x1fea, 0x1938, 0x1086)
  plays, of level 50 the ending (0x48c6), after which the game goes back
  to the title (playing cleared). After a cheat (`-0xd9e`) no sequences,
  but level 50 still ends the game. The port: `Game::movie`,
  `Game::finished`.
- State 45 (seg2:0x5022): 20 frames bending down and up; at sub-state 11
  the item is gone (its rect erased and added to the robot's dirty rect
  `-0xd1e`) and seg2:0x4a76 applies it: 1 energy + 60 (sound 414), 2
  energy - 45 (409), 3 projectiles + 5 (412), 4 projectiles + 3 (412),
  5 nothing, 6 energy full (414), 7 a life (412), 8 score + 5000 (414),
  9 energy 0 (409), 10 score div 2 (409), 11 score 0 (409), all at
  priority 2; projectiles at most 10 (the slots are not touched).
- State 30 (seg2:0x570e, energy ≤ 0 seen by seg2:0x4cc4): 21 frames
  disintegrating, then seg2:0x141e (a life lost).

### Throwing and the projectile (seg2:0x4916, 0x689e, 0x4524; seg3:0x106c)

The projectile lives in the robot record: `-0xc9e` in flight, `-0xc9c`
source rect, `-0xc94` last frame's rect, `-0xc8c` rect, `-0xc84` kind
(from the slot) or 1000-1004 exploding, `-0xc82` frames since thrown
(t), `-0xc80` / `-0xc7e` speed x / y. The ten slots `-0xcd2 + 4 n`
(byte: still there, word: kind; all kind 1 at a new game) - the one
thrown is n = projectiles left.
- seg2:0x4916 (the mouse button, seg5:0x6476: only with no projectile
  in flight or t > 7; also the state machine with the robot standing):
  with projectiles left, state 0 → 12 (ready), 13 → 14 (throw); a
  projectile still in flight (kind < 1000) **explodes** (kind 1000,
  sound 405 "Explode"? priority 3, rect 2 px wider to the left, 1 px to
  the top and right). Holding the button throws and, at t = 8, blows
  that projectile up.
- State 14 (seg2:0x689e): 6 frames by aim group, the arm swinging out
  over three pictures and back; sound 427 at sub-state 4; at the end
  seg2:0x4524 launches it and the state goes back to 13, or 15 with
  none left.
- seg2:0x4524: the rect (4 x 4) at (3, -1), (14, 0), (18, 15), (15,
  23), (3, 29) from the robot's left side and top by aim group (from the
  right side facing left); kind and picture from the slot (seg2:0x18ae:
  kind 1 (0,0,4,4), kind 2 (0,4,4,8); other kinds leave the scratch
  rect `-0xe7e` as it was - BUGS.md); projectiles - 1; t = 0; speed
  (seg2:0x44f8) vy = aim - 9, vx = 8 - |aim - 9|, mirrored facing left.
- seg3:0x106c every frame in flight: after 10 frames it **hits the robot
  itself** (energy 0) if it meets the robot's rect narrowed by 4 px
  (not in states 1 and 55); it moves by (vx, vy + round(single(gravity
  · t))); the explosion's pictures 1000-1003 (its rect grows by 1 and
  shrinks), at 1004 it is gone; it explodes on walls of kind ≠ 0 (rect
  x .. x + 6) and on platforms not red (kind ≠ 1; y .. y + 8) - over a
  trap door that door opens instead (seg2:0x35fc); t + 1; out of the
  window (left > 512, right < 0, top > 364, bottom < 0) it is gone.
  Hitting enemies is not in this routine.

### Walls (seg2:0x78c2)

Wall table `-0xb84` + 8 i (i 1..10): active, kind (byte +1), y1, y2, x.
seg2:0x78c2 runs after the state machine (seg2:0x79a4), only while
playing and not in mode 5: per active wall, the rect (y1, x, y2, x + 8)
into the scratch rect `-0xe86`; if the robot's rect meets it (SectRect's
result into `-0xe7e`, read by nobody) and the robot is not in the first
frames of a roll (state 5 with sub-state ≤ 5), the robot is pushed out
horizontally by the side it faces: facing right its right edge goes to
the wall's left, facing left its left edge to the wall's right - so a
robot facing away from a wall it overlaps would jump through it (not
seen: the robot turns in place). Every kind stops the robot; only for
projectiles does kind 0 not count (seg3:0x106c, 6 px wide there). A
roll started at a wall goes 2 px into it for its first frames (sub-state
≤ 5) and is pushed back at sub-state 6.

### Ladders (seg2:0x3b4c, 0x3d58, 0x4bba)

Ladder table `-0xb34` + 8 i (i 1..10): active, from (the upper platform),
to (the lower), x; the ladder is 18 px wide, from the upper platform's y
to the lower's. While on a ladder the robot's platform `-0xd28` holds the
ladder's number.
- seg2:0x3b4c(keep) "up?": per ladder, while none found: the robot rect,
  in state 0 widened by the arm (aim 4-7 and 12-14: 3 px, 8-11: 5 px,
  the way it faces); if it meets the ladder and the state is 0 or 13,
  x snaps to ladder x + 3; found if the robot rect (2 px narrower; not
  in state 0: 2 px wider) meets the ladder's middle line (x + 9) and
  its bottom is below the upper platform; `-0xd20` = the ladder. Without
  `keep` x is restored - with it the snap stays even when no ladder was
  found.
- seg2:0x3d58 "down?": the 10 px above the ladder's top meeting the
  robot in state 0 snaps x; found if the robot (3 px narrower, ...)
  meets the middle line from 2 px above the top and its bottom is above
  the lower platform.
- Up (seg2:0x3fcc) / down (seg2:0x4182), not while jumping or falling:
  a ladder found: from state 0 → 20 / 25, from hanging (21) → 22 / 23;
  down without a ladder in state 0 → 40 (duck).
- Released (seg2:0x3ec0 / 0x3f6c): up in 20-22, down in 21, 23, 25:
  the "keep going" flag `-0xd2b` cleared; still in state 20 / 25 the
  platform becomes the ladder's lower / upper platform (the robot turns
  back: state 24). Down released in 40 → 41.
- Climbing (22 / 23) at sub-state 13 asks both checks again (both are
  always called; their results combined by state); none: off the
  ladder. After every step: bottom above the upper platform or below
  the lower one: off the ladder (seg2:0x4bba: bottom set to that
  platform, platform = it, state 26, mode flags written directly to "on
  a platform").
- While aiming (state 13) every held key runs seg2:0x3b4c(false)
  (seg5:0x69d8), so `-0xd20` changes when a ladder is near; up counts
  as "a key" only with a ladder found.

### Enemies (seg3:0x40ba)

Every frame seg3:0x40ba(level record) calls, for each active enemy
`-0xa5a + 50 i`, the routine of its kind (switch at seg3:0x4196) with
the index. Record: +0 active, +1 flag (from the builder), +2 visible?,
+4 kind, +6 / +10 / +12 parameters, +8 sub-state (an animation counter
or phase), +14 rect, +22 previous rect, +30 source rect in the kind's
sheet. seg1:0x6ea8(i, next sub-state, source rect, deltas) is the
enemies' animation step (like the robot's seg2:0x7a10); seg1:0x6efe
stamps a sprite into the window and the offscreen for good. Seen with
the robot standing still (`watch_*` scenarios; `re/tools/
enemy_summary.py` condenses a dump):

| Kind | Routine | Sheet | Levels | Seen |
|---|---|---|---|---|
| 1 eyeballs | seg3:0x38de | 135 | 5, 12, 20, 22, 38 | blink (sub-states 1-10, sound 401 "Wink"), hop (40-49) |
| 2 rocket launcher | seg3:0x1f42 | 139 | 8, 17, 21, 25, 41 | fires a rocket that flies 2 px a frame across the screen on a wave (±3 px), sound 400 |
| 3 red dragon | seg3:0x2118 | 144 | 3, 4, 27 | walks 1 px a frame to and fro, 8-frame cycle, frames 31 x 27 |
| 4 electric barrier | seg3:0x245e | 146 + lines | 7, 10, 11, 15, 18, 30, 38 | a vertical 2 px beam (drawn with LineTo) that fires at random times, sound 406 "Electro" |
| 5 witch | seg3:0x2bea | 148 | 12, 14, 23, 31 | flies across the screen at a fixed height, from off-screen to off-screen |
| 6 crawler | seg3:0x3484 | 152 (1-bit) | 31, 32, 48 | 8 x 4 crawlers out of a hole, 2 px a frame; touching: energy -4 a frame |
| 7 bat | seg3:0x2eec | 154 | 5, 6, 7, 9, 16, 18, 19, 22, 33, 34 | hangs, then flies off on a wavy path, sound 411 "Bat" |
| 8 spikes | seg3:0x1530 | 158 | 1, 2, 13, 25, 29, 33, 35-37, 46, 47 | come up and go down on a timer (+6, +10 from the builder); up: energy 0 |
| 9 mine | seg3:0x1944 | 160 | 2, 14, 15, 30, 31, 40 | lies still; touched: energy -57, sound 400 "Pow" |
| 10 piston | seg1:0x6c14 | 162 | 19, 20, 24, 26, 42 | moves up and down 3 px a frame; touching: energy 0 |
| 11 bomb | seg1:0x6842 | 166 | 26, 28, 29, 32, 35, 39, 41, 42, 45 | falls from the top on a parabola (singles); a hit: energy -4 a frame for 5 frames |
| 12 red robot | seg1:0x622c | 168 | 36, 37, 38, 40, 49 | patrols 2 px a frame; touching: energy 0 |
| 13 slicer | seg1:0x5d32 | 176 | 43-47 | rises, then flies left on a wave; touching: energy 0 |
| 14 guard | seg1:0x5806 | 178 | 50 | stands still while the robot is far (to watch with the robot near) |

(Names of kinds 4, 6, 10, 13 from what they do; the sounds "SliceOut",
"SlicerHit", "Launch", "EvilLaunch", "EvilHit" are to be placed.) Losing
energy plays 415 "oomph" (seg2:0x79a4: energy below last frame's,
except while picking up or falling off the screen).

Frame order: seg3:0x40ba (each kind's frame) after the movers;
seg3:0xc28 (sprites; for the shown ones the rect becomes the old rect
+22) after the robot's and the movers' sprites; seg3:0xede (the
projectile hitting enemies) before the projectile's own frame
(seg3:0x106c).

Hazards hurt the robot unless it appears (state 1, 55) or goes into a
dome (50). The robot's rect for them is `-0xe6e` = its rect 4 px
narrower on both sides; for the spikes and the mine's trigger also
seg2:0x3516 (the arm taken off while aiming, 3 or 5 px by aim group;
the rolling frames) - not for the mine's blast.

- **Spikes (8, seg3:0x1530).** Sub-state 1 (start; also 500, which
  nothing sets for spikes - seg3:0xede never hits them): source (0, 104,
  25, 107), rect (bottom - 3 .. bottom, left .. left + 25), sub-state =
  +6; then + 1 a frame up to +10, there 300: up in 8 frames (300-307,
  the rect's top - 2 a frame, source tops 98, 90, 80, 68, 54, 38, 20, 0),
  held to 329, down in 8 (330-337), then +6 again. From 300 on (checked
  before the step) the robot meeting (left + 4, top + 1, right - 4,
  bottom - 4) loses all its energy. Level 1 (+6 30, +10 50): a 58-frame
  cycle, 38 frames dangerous.
- **Mine (9, seg3:0x1944).** Below 500: source small (+6 = 1: (79, 0,
  91, 5)) or large ((79, 6, 97, 11)), old rect = rect. The robot meeting
  it: 500 - flag +1 = 1, source (0, 0, 79, 47), sound 400 priority 30,
  rect grown by (33, 21, 34, 21) small or (30, 21, 31, 21) large, 501.
  From 501 the robot meeting the blast (left + 4, top + 1, right - 4,
  bottom - 4): large: energy 0; small: energy div 2 once (the flag).
  511: source and rect empty (a point at the top left); 512: inactive.
  A projectile also sets it off (seg3:0xede → 500).
- **Electric barrier (4, seg3:0x245e).** Sub-state 1: the rect's
  bottom = top + 46 (+10 = 3) or + 44, 2 px lower for +10 = 2; the two
  posts are stamped for good (seg1:0x6efe; sources by +10: 1 (13, 0, 24,
  44) / (47, 0, 58, 44), 2 (24, 2, 35, 46) / (36, 2, 47, 46), 3 (2, 0, 13,
  46) / (58, 0, 69, 46), the right one +6 further); then the rect is the
  left post's strip (left + 7 .. + 9) and +38 the right post's (left + 6
  + 2 .. + 4); 2. Then + 1 a frame; at 25 rand(2) = 1 goes on, else 1000;
  at 50 rand(2) = 1 → 1000; at 75 → 1000. 1000: for +10 = 3 the flag +1
  = (rand(2) = 1); the lights are stamped on at the beam's height (flag
  1: top + 2 .. + 11, else + 33 .. + 42, for +10 = 3 + 35 .. + 44; +38
  takes those rows); 1001 (flag 1) or 1007. 1020: sound 406 priority 4,
  the beam drawn 3 px thick (ForeColor 69) from left + 2 to left + 6 - 9
  at top + 5 or + 39; its rect (left + 2, top + 4 / + 38, left + 6 - 9,
  + 6 / + 40) empties the robot's energy (narrowed rect with the arm)
  and hits every bat not falling whose rect with its old rect meets it
  (sub-state 500: 1500 points); 1021. 1022: the beam erased, the lights
  off (sources (0, 20, 2, 29), (0, 30, 2, 39)); 2. Not drawn as a sprite
  (seg3:0xc28 leaves kind 4 out): the frontend draws posts, lights and
  beam from the sub-state, the flag and the rects.
- **Piston (10, seg1:0x6c14).** First, every frame: the robot's
  narrowed rect (with the arm) meeting it empties the energy. 1-4: an
  idle cycle (sources (0, 3, 17, 9), (0, 9, 17, 15), (0, 15, 17, 21),
  (0, 21, 17, 27)); at 4 +12 + 1; at 1, when +12 = +10: +12 = 1, +38
  left = 1, 10. 10: a piece of the rod stamped into the offscreen, the
  rect 3 px down, +38 left + 1; when platform +6's y - 4 ≤ its bottom,
  15. 15-19: held. 20: the rod's lowest piece erased in the offscreen,
  +38 left - 1, the rect 3 px up; at +38 left = 1 back to 1.
- **Guard (14, seg1:0x5806).** The robot's full rect meeting it: energy
  0. 1: source (48, 0, 61, 43), old rect = rect; its rect 34 px wider to
  the left meeting the robot → 2. 2: a strike (0, 0, 47, 43), left - 34;
  3-44 count; 45: back (48, 0, 61, 43), left + 34; 1. 500 (shot, only at
  1): (62, 0, 75, 48) 5 px up, sound 402 priority 5; 502 (76, 0, 89, 53)
  5 up; 504 down 5; 506 down 5; 508: score + 50, +6 - 1: at 0 sound 419
  priority 11 and 509, else 1; +10 = 1. 509: source (48, +10, 61, 43),
  top + 1, +10 + 1; at 45 gone. Level 50: +6 = 40 hits.
- **Eyeball (1, seg3:0x38de).** The robot's narrowed rect (no arm)
  meeting it: energy - 4 a frame. Blink: 1 → 50 → 51 → 2 (eye (0, 0,
  19, 10)), 2-5 closing ((0, 180 / 191 / 202 / 213, 19, + 10); at 5,
  unless the robot appears, sound 401 priority 1), 6-8 opening, 9, 10.
  10: the first time (+12 = 1) +12 = 2 and blink again; else a hop:
  flag ≠ 1 right (20-29), flag 1 left (40-49), ten frames each with the
  rect's corners moving (NOTES' table in the code); at 29 / 49: +12 =
  +10 → blink (1), +12 = 1, flag 1 / 0 (turn); else 10 and +12 + 1 (each
  landing 2 px lower in the deltas' sum: the hop's deltas end at 0).
  500 (shot): sound 402 priority 5, score + 1150, (0, 224, 21, 240), the
  rect (left - 2, top - 2, left + 19, top + 14); 501-508 count; 509:
  erased, gone.
- **Slicer (13, seg1:0x5d32).** +46 / +48 its speed (x, y), a "bounced
  this frame" flag in the routine's frame. +12 > 6: the robot's rect 4 px
  narrower at the sides and the top meeting it: energy 0, sub-state
  501. Sub-state ≥ 500 (that, or shot - only with +12 > 5): with energy
  left sound 400 priority 29 and score + 1000; its picture erased; back
  to +12 = 2 (sub-state 1). +12: 1 the base (0, 0, 42, 12) stamped at
  +38, rect = +38, 2; 2 rand(30) = 10 (with +10, +6 ≥ 0) → 4; 4 rect
  (base left + 14, top, right - 15, top), source (43, 0, 56, 0), flag
  0, sound 420 priority 12, 5; 5 top - 1 and source bottom + 1 until 16
  → 6; 6 up 1 px until base top - bottom = 5 → 7, speeds 0; 7: turns
  (flag 0 and robot to the left → 8; flag set and robot to the right →
  9), then seg1:0x5b18 towards the robot: 2 / 1 (x), 4 / 3 (y), each:
  speed ± 1, both clamped to ±+10, a move on that axis, then (not yet
  bounced) up/down: each platform (x1, y, x2, y + 8), sideways: each
  wall (x .. x + 8) it meets: seg1:0x5a66 - sound 422 priority 11 when
  rand(3) = 2, the speed full the other way, the direction flipped -
  and bounced; sub-state 1. 8 / 9: 6 turning frames, then 7 with flag 1
  / 0.
- **Crawler (6, seg3:0x3484).** Every frame: the robot's narrowed rect
  (with the arm) meeting it: energy - 4. 500 (shot): score + 50, source
  bottom - 1, top + 1 - a frame, until top > bottom: 10. 1: the hole by
  +10 (1 (0, 10, 8, 14), 2 (17, 0, 30, 9), 3 (31, 3, 37, 9), others the
  scratch rect as it is; all levels use 2; the port fixes 1 and others:
  BUGS.md) stamped at the rect's top left (seg3:0x2e7a: that size), +38 =
  that rect, rect empty; 10. 10: rand(50) = 5 → the flag (1: right) =
  rand(2) = 1, rect (hole left + 2, hole bottom - 4, + 10, hole bottom),
  20, +10 = +6 div 2, +12 = 1. 20-22: source column by sub-state (0 / 9
  / 18, + 8), row by the flag (1: 15-19, else 10-14); 2 px the flag's way;
  +10 + its move; 20 → 22 → 20 (through 21 and +12); turning: (+10 > +6
  and right) or rand(50) = 25, then (+10 < 0 and left) or rand(50) = 25
  (both draws always made); its middle (left + 3 .. + 5) over the hole's
  middle (± 1) and rand(6) = 5: 10, the rect a point. (The NOTES' "small
  shot" was this.)
- **Witch (5, seg3:0x2bea).** 450 → 50. The robot's narrowed rect (no
  arm) meeting her empties the energy. 500 (shot, only below 500): +6 -
  1; left over: sound 405 priority 2, 5, score + 500; the last: score +
  2000, sound 407 priority 5, source (0, 80, 36, 108), rect by (-2, 4,
  1, -5) - she drops, counting on from 500. 510: source (33 / 0, 74, 66
  / 33, 80) by the flag, top + 21, bottom = top + 6. Below 500 she flaps
  (even sub-states (0, 0, 33, 37), odd (33, 0, 66, 37); not flag 1: 37
  px lower in the sheet). seg3:0x2af0 (dodge): with a projectile in
  flight longer than 8 frames coming at her (vx > 0 from her left while
  she flies left - flag 1 -, vx < 0 from her right flying right; vx = 0:
  on that side): she turns (only below 500); past 5, with both sound
  channels idle (seg1:0x4a30), sound 403 priority 8. Else, past 0, she
  flies +10 px a frame (flag 1: left). Right < -15 flying left, or left
  > 525 flying right: gone if dropping (above 500), else turned and
  -30 (she waits 30 frames). + 1 a frame. The dodge's result is unset
  (an old register value) with a projectile in flight but no dodge - a
  garbage read (BUGS.md); the frame runner sets d6 = 0 before
  seg3:0x40ba.
- **Red dragon (3, seg3:0x2118).** +6 ≥ 500 (hit; seg3:0xede sets +6,
  not the sub-state, for kind 3): at 500 score + 100; + 1 a frame; past
  570 back to 1 - frozen and harmless meanwhile (a hit while frozen
  starts it again, with another 100). Else the robot's narrowed rect (no
  arm) meeting it: energy - 2 a frame. 1-9: a step, the rect 1 px a
  frame the way the flag +1 says (1 right, 0 left), sources (0, 27 / 54
  / 81 / 108 / 135 / 108 / 81 / 54 / 27, 31, + 27); at 9 +12 + 1: if not
  +10, 2, else -16 and +12 = 1. -16 .. 0 a pause: -16, -8 (0, 0, 31, 27),
  -14, -6 (0, 27, 31, 54), the others only count (source left 0, right
  31); 0: (0, 0, 31, 27), the flag turned, 1. Facing left (flag ≠ 1)
  the source is 32 px further right.
- **Red robot (12, seg1:0x622c).** First, at 21 or 31 (its shot): the
  robot's rect 4 px narrower at the sides and the top meeting it empties
  the energy. 581: sub-state = +12. 1-4 walk left ((57 / 38 / 19 / 0, 0,
  .. + 18, 32), 2 px a frame); 5: more than 8 px from platform +10's
  left end: on (2), and with the robot to its left within |top - robot
  top| < left - robot left, not appearing, and rand(10) = 5: 20; at the
  end: turn (6). 6-9 the same to the right ((57, 33, 75, 65), (0 / 19 /
  38, 33, ...)), firing 30. 20 / 30: sound 421 priority 14, its picture
  stamped where it stands, +38 = rect, the shot (76, 0 / 6, 92, 5 / 11)
  by (-16, 10, -18, -18) / (18, 10, 16, -18), +12 = (robot top + 14 -
  top) div ((dx) div 5), clamped to ±5; 21 / 31: 5 px a frame, +12
  down; past the window (right < 0 / left > 512): rect = +38, source
  (57, 0, 75, 32), the stamp erased, 2 / 6. 500 (shot by a projectile;
  not at 20, 21, 30, 31): sound 419 priority 13, (76, 12, 94, 44), +12 =
  +6, score + 275; 501-580 just count (+ 1, same picture). Last, +6 =
  sub-state. With the robot less than 5 px ahead the slope divides by
  zero (BUGS.md).
- **Rocket launcher (2, seg3:0x1f42).** Below 100: + 1 a frame (first).
  100: +38 = rect (the launcher), old rect = rect, source (51, 0, 77, 28)
  with the flag +1 (fires left) or (51, 29, 77, 57), sound 400 priority
  8; 1010. 1010: 101. 101: source (78, 0 / 29, 103, 28 / 57), left + 1;
  102. 102: the rocket's picture (104, 0, 112, 8), the rect by (-10, 5,
  -27, -15) left or (27, 5, 10, -15) right; 103. 103: +10 = ∓2, +12 =
  -2, +6 = 0, a flight step; 104: flight steps. Shown (seg3:0xc28) above
  100; never hit by projectiles.
- **The rocket's flight (seg3:0x1b7a).** The rect moves by (+10,
  round(single(gravity · +6)) + +12; seg1:0x4b9c); the robot's narrowed rect (no arm)
  meeting it empties the energy (not in states 1, 50, 55); +6 + 1. Per
  active platform (scratch rect = its top (x1, y, x2, y + 3)): meeting
  it while falling (bottom > old bottom) and (y + 3 > bottom or fall - 1
  > 0): +12 = -(fall - 1), the rocket put on it (y - 8 .. y), |+12| < 1
  → -1, +6 = 0. Per active mover (its rect2): meeting it while falling:
  +12 = -(rect2.bottom - rect.bottom ∓ speed) for a vertical one going
  up / down, -(... - 1) for a horizontal one; put on it; |+12| < 2 → -2;
  +6 = 0. Every wall (any kind, x .. x + 8) it meets turns it (+10
  negated). Top > 396, right < -12 or left > 526: back to 1 with the
  launcher's rect.
- **Bomb launcher (11, seg1:0x6842).** +38 is the launcher's rect, +6 /
  +10 the fuse pieces right / left (7 x 7 each, beside its bottom). 1:
  the launcher (source (0, 0, 24, 32)) and the fuse (source (24, 0, 31,
  7)) stamped for good; 2. 2: rand(20) = 10 with +10 ≥ 0 and +6 ≥ 0 → 4.
  4: sound 424 priority 16 ("Launch"?), sound 400 priority 2, source
  (24, 0, 31, 7), the bomb (7 x 7) at the launcher's left + 9, top - 10,
  old rect = rect, +12 = 1; 5. 5: the robot's narrowed rect (no arm)
  meeting it: energy - 4; it moves by dx = robot left + 3 - its left
  clamped to ±3 and dy = round(single(gravity · +12)) - 5 (seg1:0x4b9c,
  as the projectile); +12 + 1; top > 384: 2. 500 (shot, only while
  flying): sound 423 priority 2, score + 900, the bomb erased, the fuse
  piece on the side with more (+6 > +10: the right one) erased and its
  count - 1; 2. With +10 < 0 it throws no more (+6 never goes below 0
  first: equal counts burn the left side). Shown (seg3:0xc28) only at 5.
  seg1 calls PlaySound (seg1:0x4a90) directly: the frame runner hooks
  the routine itself, not only its jump table entry (before, the sounds
  of kinds 11-14 were missed; no other scenario changed).
- **Bat (7, seg3:0x2eec).** Every frame first rand(200) = 25: sound 411
  priority 1 (a chirp). 500 (hit): score + 1500, sub-state = +6 (the
  sub-state before), +6 = 500 (falling). 1: source (26, 5, 33, 14), +38
  cleared, 2 (hanging); at 2, rand(130) = 50 drops it (10); hanging and
  hit: 10 and +6 = 0 - it only flies off. +6 = 500: 25-27 fold the wings
  (to 28), the rect 6 px down a frame, gone when its top passes the
  window's bottom + 10 (364 + 10); it still hurts. Then by sub-state:
  10-13 drop from the ceiling (to 20), 20-25 flap (25 → 20). +6 = sub-
  state (unless 500). At 20 (as just set): for each axis rand(8) (into
  +10): 1-4 one px towards the robot (its top + 20, its left + 5 against
  the bat's top, left + 7), 5-6 away, 7-8 not; the check is done from
  both sides, the second with the moved rect. The speed (+38 top = dy,
  left = dx) is the rect minus the old rect (this frame's move); the
  other frames it moves by that speed. Touching the robot's full rect:
  energy - 1 a frame (not in states 1, 50, 55).
- **seg3:0xede**, with a projectile in flight and not exploding (kind <
  1000): every active enemy (all seven, so one throw can hit several)
  whose rect meets the projectile's (kind 7: 4 px larger) - sub-state
  (kind 3: +6) = 500, the projectile gone (seg1:0x4c1c erases its
  picture), the intersection into the scratch rect `-0xe86`. Never hit:
  kinds 2, 4, 8, 10; kind 5 from 500, kind 11 but at 5, kind 12 at 20,
  21, 30, 31 and from 500, kind 13 with +12 ≤ 5, kind 14 but at 1. (The
  decompiler's version of this test is wrong for kind 8; the
  disassembly is the reference.)

### Items (`-0xbd0`, seg2:0x42ba and state 45)

The special key over an item (rect test in seg2:0x42ba) starts state 45,
pick up (20 frames); at sub-state 11 the item is removed from the
window and the offscreen and seg2:0x4a76(kind) applies it; the special
key with nothing there gives state 46 (3 frames). Rolling over items
does nothing.

| Kind | Effect | Sound |
|---|---|---|
| 1 | energy +60 | 414 "Good" |
| 2 | energy -45 | 409 "Bad" |
| 3 | projectiles +5 | 412 "Hey" |
| 4 | projectiles +3 | 412 |
| 5 | nothing | - |
| 6 | energy full (114) | 414 |
| 7 | lives +1 | 412 |
| 8 | score +5000 | 414 |
| 9 | energy 0 | 409 |
| 10 | score / 2 | 409 |
| 11 | score 0 | 409 |

Projectiles are capped at 10 right there. **Pictures** (seg2:0x5f2,
call site 0x82e; from the world's set sheet, in its colours): kinds 1, 6,
7, 8 (good) all `bottle-a`, kinds 2, 9, 10, 11 (bad) all `bottle-b` - the
help's "learn which bottles to pick up": the bad bottle can be told, a
good one's effect not; 3 `item-3` (10 x 6), 4 `item-4` (10 x 5), 5
`item-5` (10 x 3; the rects of seg5:0x4a50 match). `item-4` and
`item-5` are the top (rows 21-25) and the bottom (26-28) of one drawing
in the sheets, never shown whole. Kind 5 lies only in level 19.

### The sprite queue (seg3)

Every frame seg3:0x948 clears a queue of 15 sprites (`-0x546 + 34 i`);
seg3:0x8b0(source, destination, old rect, sheet, mask) puts one into
the first free slot: the robot (seg3:0xbbe; its sheet by facing,
`-0xd70`/`-0xd74` right, `-0xd78`/`-0xd7c` left), the movers (0xcdc),
the enemies (0xc28: not the barrier (4), launchers only with their
counter above 100, bombs only at sub-state 5, slicers only with +12
≥ 5), the projectile (seg3:0x106c, at its end while in flight). A slot
(34 bytes at `-0x546 + 34 i`): +0 used, +2 old rect, +0xa destination,
+0x12 source, +0x1a sheet, +0x1e mask; seg3:0x8b0 takes the first free
of 1..14, else 15 (overwritten) - the robot, 5 movers, 7 enemies and the
projectile never fill it. Sheets (sheet / mask globals): robot right
`-0xd74` / `-0xd70`, left `-0xd7c` / `-0xd78`, movers `-0xd84` /
`-0xd80`, projectile `-0xd90` / `-0xd8c`, enemy i `-0xd70 + 4 i` /
`-0xd54 + 4 i` (per kind from `-0x628 + 4 k` / `-0x5f0 + 4 k`).
seg3:0x6b8 draws them: per slot the union of old and new rect, merged
with every other slot it meets (repeatedly), clipped against the status
bar band (y 292..344: a rect reaching into it from above ends at 292,
one starting inside it but reaching below starts at 344, one inside it
is not drawn), the background restored from the offscreen `-0xd94` into
the buffer `-0xd88`, the merged sprites CopyMask'ed in queue order, the
buffer copied to the window. That is drawing only: the port's core
hands the queue to the frontend (`Game::sprites`: sheet, source,
destination), which draws the whole frame. The frame runner records
the queue before seg3:0x6b8 frees it (" Q" in the dump; the sheet
pointers get stand-in values there to tell them apart).

### Drawing by the game routines (stamps)

Besides the sprite pass the frame's routines draw for themselves, into
the level's offscreen `-0xd94` (for good: the sprite pass restores from
it), into the window `-0xd34` (stays until a sprite's place or a restore
covers it), or both. The frame runner records every such call (" S" in
the dump; seg2:0x1222's own drawing of a new level left out); the port
lists them as `Game::stamps` (`Stamp`: Copy = CopyBits srcCopy, Mask =
CopyMask, Erase = EraseRect with the level pattern, Line = MoveTo/LineTo
with pen and colour, Level = a level entered) and the frontend carries
them out. seg1:0x6efe(i, src, dst) stamps enemy i's picture through its
mask into the window and the offscreen. Per routine:

- Dome lights (seg3:0x96c, robot state 1): per used teleporter a 1-px
  row of PICT 132 (0, 33 + s mod 11)-(25, +1) copied to the window at
  (dome left + 1, top + 16), two lights ((s mod 11) mod 3 → PICT 132
  x 34 / 30 / 26, y 40, 3 x 5) masked at (left + 6, top + 8) and 12 px to
  the right, into the window only; at 43 the dome (0, 46)-(27, 64)
  masked into both.
- Item taken (seg2:0x51ca): its rect erased in the offscreen; the robot's
  dirty rect covers it in the window.
- Life lost (seg2:0x588a): old ∪ new robot rect copied offscreen → window.
- Trap door opening (seg2:0x36fe): (x - 6, y)-(x + 24, y + 8) erased and
  two black 1-px lines at x - 6 and x + 24, y .. y + 8, in the offscreen,
  then the same in the window.
- Projectile: hitting an enemy (seg3:0x1046) its rect copied offscreen →
  window; at its end (1004, seg3:0x12a0) its old rect masked offscreen →
  window through PICT 131 at its source rect, unless the old rect meets
  (0, 302)-(512, 334).
- Barrier (seg3:0x245e): posts at sub-state 1 (+10 = 1: PICT 146 (47, 0,
  58, 44) and (13, 0, 24, 44); 2: (36, 2, 47, 46) / (24, 2, 35, 46); 3: (58,
  0, 69, 46) / (2, 0, 13, 46)) at the rect and +6 to the right; lights on
  (1000): (0, 0, 2, 9) at the left light's rect (top + 2 .. + 11 with the
  flag, else + 33 .. + 42, + 35 .. + 44 for +10 = 3), (0, 10, 2, 19) at +38;
  the beam (1020): a yellow (69) line with a 3 x 3 pen from (left + 2,
  top + 5 / + 39) to (left + +6 - 9, same), window only; off (1022): the
  beam's rect (left + 2, top + 5 / + 39, left + +6, + 3) copied offscreen →
  window, the lights (0, 20, 2, 29) and (0, 30, 2, 39).
- Piston (seg1:0x6d48): pushing down, a rod piece PICT 162 (0, 0, 11, 3)
  masked into the offscreen only at (left + 3, top, right - 3, top + 3);
  going up (seg1:0x6e00) (left + 3, top - 3, right - 3, top) erased there.
- Bomb launcher (seg1:0x693c): at sub-state 1 the launcher PICT 166 (0, 0,
  24, 32) at +38 and a fuse piece (24, 0, 31, 7) per +6 to the right and +10
  to the left; shot (500): the bomb's rect copied offscreen → window, the
  burnt piece erased in both (seg1:0x6812) while a side has pieces.
- Red robot (seg1:0x6582): firing, its picture stamped where it stands;
  back (seg1:0x6646, 0x6744) that place erased in the offscreen.
- Slicer (seg1:0x5de4, 0x5e10): shot, its rect copied offscreen → window;
  the base (0, 0, 42, 12) stamped at +38.
- Crawler (seg3:0x35c6): the hole stamped at +38.
- Eyeball gone (seg3:0x39d6): its rect copied offscreen → window.
- Game over (seg2:0x141e → seg1:0x552e): the whole window copied into
  the offscreen (watch_k13_l46 frame 462).
- Not reached by a scenario: the other callers of seg1:0x4c1c in seg1
  (0x7b50 ff.) and seg5:0x6b0a, the end of the game (seg2:0x1222 with no
  destination).

Compared in all 155 scenarios (9363 frames with drawing): every call
equal. Planted bugs caught: the beam's pen, a dome light's offset, a
trap door line, the piston rod, a barrier light and post, the
projectile's end mask, a bomb fuse piece and its window erase, the red
robot's stamp and both erases, the slicer's base and erase, the
eyeball's erase, the crawler's hole, the death redraw, the game over
copy, the item erase.

### The sprite pass (seg3:0x6b8)

Per used slot the union of its old rect (+2) and destination (+0xa);
from each slot not yet drawn, every place meeting the growing rect is
merged in (repeatedly; QuickDraw's UnionRect, empty rects ignored);
the rect is cut at the status bar band (292..344: reaching into it from
above it ends at 292, else it starts at 344); the offscreen copied into
the buffer `-0xd88` there, the group's sprites CopyMasked into the
buffer in queue order, the buffer copied to the window. The frontend
(`render::Screen`) does the same with its offscreen and window. The queue's
old rects are compared too (" Q" in the dump: sheet/source/dest/old);
the frontend's pass itself is not compared with the original (only read
from the code), nor are its pixels with screenshots beyond level 1's
start.

### Rules inside the status bar drawing (seg2:0x14f0)

The status bar is drawn every frame (`seg2:0x14f0(true)`, first in the
frame) and its parts change the game state - the port has to do the
same at the same point of the frame:
- seg2:0x16b8 (energy bar): energy above 114 becomes 114 (so item 1
  never overfills), below 0 becomes 0 (except the value -100, which no
  routine writes into `-0xd00`: only the shown energy `-0xd02` is set to
  -100, by seg1:0x56f0, so the bar is drawn whole); then shown energy =
  energy. The robot's hurt sound (seg2:0x79a4) compares the two, so the
  status bar has to run first in the frame;
- seg2:0x17c8(sound) (score): score `-0xcfa`, shown score `-0xcfe`; when
  the score passes **10 000 or 20 000** (shown below, score at or above;
  for 20 000 also shown ≠ -1), lives + 1 and, if the argument is true,
  sound 412 "Hey" (priority 28) - only these two, no extra life after
  20 000 (BUGS.md); then shown = score;
- seg2:0x1988 (projectiles): shown `-0xca4` follows `-0xca6`, drawing only;
- seg2:0x1aa8: only `rts`;
- seg2:0x15e6 (lives): shown `-0xd06` against lives `-0xd04`. Shown
  above lives: drawing only. Otherwise: shown < 0 (but not shown -1 with
  3 lives) clears both; lives above 4 become 4 (the bar holds four
  heads) and shown 0; then the heads are drawn one by one; at the end
  shown = lives.

seg2:0x1222 (teleporting) calls `seg2:0x14f0(false)` between the two
level builds, with the lives saved before and restored after it. The
port: `Game::status_bar` (the rules only; drawing is the frontend's).

**The name box** (seg2:0x428, from seg2:0x5f2 when a level is built,
into the offscreen; the window gets it with the rest): Chicago 12,
black; the box (4, 4)-(StringWidth("Level " + n + "  " + name) + 13, 21)
filled white (`-0x3e`, QuickDraw's `white`), framed black, a frame one
pixel further out in the world's colour `-0x650` (205 red, 273 cyan, 69
yellow, 341 green); the text at (9, 17). Level 1's screenshot: the box
to x 157, the outer frame (221, 0, 0). The port leaves it out ("Port
improvements").

**The drawing** (window port; QuickDraw colours: 33 black, 69 yellow,
205 red, 341 green, 409 blue; `-0x46(a5)` is the `black` pattern):
- seg2:0x151a (at every level, from seg2:0x12e0): PICT 129 (its
  offscreen `-0x5a2`) copied to (0, 292)-(512, 344) in the level
  offscreen and the window; then seg2:0x12ea paints the energy box
  (76, 305)-(133, 320) in the current colour (black).
- Energy (seg2:0x16b8): shown -100 → green (76, 305)-(76 + e/2, 320);
  else when e/2 changed, the difference filled black (less) or painted
  green (more). Seen: greenColor is (0, 136, 0) on screen.
- Score (seg2:0x17c8): New York 18; the old number drawn again in black
  at (426, 324) (baseline; seg1:0x265a = NumToString), the new one in
  yellow.
- Projectiles (seg2:0x1988): dot n (seg2:0x1908) at (279 + 12 (n - 1),
  308), n > 5 at (279 + 12 (n - 6), 321), 4 x 4: more → CopyMask of
  PICT 132 (0, 0, 4, 4) (kind 2 would take (0, 4, 4, 8), seg2:0x18ae)
  for each new dot; fewer → only dot `shown` CopyMasked from the mask
  through itself (black).
- Lives (seg2:0x15e6): slot n (seg2:0x1560) at left 155, 185, 215, 245,
  top 302, 25 x 32: more → CopyBits of PICT 132 (4, 0, 29, 32) per new
  slot; fewer → slot `shown` (at least 1) filled black.
- Password (seg2:0xfea, from seg2:0x11c6 at every level): Chicago 10,
  yellow "PASSWORD:" at (8, 312); at (8, 332) the password of levels 5,
  10, ..., 45 on levels 6, 12, 16, 21, 26, 31, 36, 41, 46 (`-0xf00 + 8 k`,
  7 letters, copied by seg1:0xeec, drawn by seg2:0xfb8 in yellow, also
  kept in `-0x850`), else "   ------" in blue (409), and "  INVALID" in
  red (205) when "cheated" (the strings at seg2:0x11a0, 0x11aa, with
  their leading spaces). Drawn only when a level is entered: a cheat
  shows at the next level.
Under the cards and dots PICT 129 is black, so the bar follows from the
shown values alone (the frontend draws it whole each frame). Compared
with two screenshots (gamma undone): the energy box, cards, empty slots
and dots equal pixel for pixel.

### Aiming (seg5:0x5e7a, every frame)

In state 13, if `-0x10e` (mouse aiming, set at start-up) and `-0xd22`
≠ 5: the mouse's vertical position in the window picks the aim: 1 if
v < h div 17 - 50, 2 if v < 2 (h div 17) - 50, ..., 17 otherwise, with
h the **screen's** height (`screenBits.bounds.bottom`, `-0xa6`) - so the
bands depend on the monitor; on the 640 x 480 Mac the game is made for,
28 px each. The aim moves at most one step a frame toward that value.
When it crosses into another group (seg5:0x5e0c: 1-3, 4-7, 8-11, 12-14,
15-17 → 1..5) the state becomes 17 (up) or 16 (down). The port uses
h = 480.

### The frame runner (`re/tools/emu_frame.py`)

The original's game logic in Unicorn, one main-loop pass per call:
seg5:0x645a (input), seg2:0x14f0(true), seg3:0x948, the 13 → 15 rule,
seg2:0x4cc4, seg2:0x79a4(robot), then seg3:0xd38, 0x40ba(level),
0xbbe(robot), 0xcdc, 0xc28, 0xede, 0x106c, 0x6b8, seg5:0x5e7a - the
order of seg5:0x6b80. New Game is seg2:0x13ba (a hidden teleporter into
level 1, teleporter 1, platform 1). `re/tools/toolbox.py` stands in for
the Toolbox: rect arithmetic, SANE (with the rounding direction and the
inexact flag), NumToString, `GetKeys`/`Button`/`GetMouse`/`TickCount`
from a script; drawing and sound only pop their arguments (PlaySound
calls are recorded). It sets what the main program's start-up sets and
the game reads: screenBits.bounds (0, 0, 480, 640), mouse aiming
`-0x10e`, sound `-0xe1c`, `-0x110`. (Before 2026-11-11 these were 0:
dumps made then had no aiming.) Presentation routines are skipped (fades
seg2:0x280/0x2cc, menus 0x310/0x274, title 0x3f0, menu bar region
0x202, pattern 0x11c6). The play window and the offscreen are GrafPorts
with portRect (0, 0, 364, 512) - the code reads the window's bottom.
`dump()` writes one line a frame: level, state.sub-state, robot rect,
source rect, facing, platform, `-0xd20`, energy, lives, projectiles, the
projectile (flag and rect), every moving platform's rects at +2 and
+10 and its speed +0x22 (`M<i> t,l,b,r/t,l,b,r v<speed>`), every
enemy's kind, counter, flag and rect (E), the sounds started.
`re/tools/run_scenarios.py` runs `re/tools/scenarios.txt` (level, frames,
an optional placement of the robot, a key/mouse script) and writes
`re/work/diff/scenarios/NAME.txt` - reproducible (Random from seed 1),
the reference for the port's frame tests. `re/tools/dump_changes.py`
shows only the state changes of a dump.

## Resources (947)

| Type | Count | What |
|---|---|---|
| `CODE` | 0-5 | 68k code, see below |
| `DATA`/`ZERO`/`DREL` | 1 each | initialised globals (THINK runtime); DATA holds only "Printer Dump" |
| `PICT` | 128-185, 190 | screens and sprite sheets, see below |
| `snd ` | 398-428 | 31 sounds, all format 1, one sampled sound, 8-bit, 11127.27 Hz (rate 0x2B7745D1) |
| `ppat` | 130, 134, 139, 140, 196 "Vines", 200 "Lamark", 201, 202 "White" | colour pixel patterns: background textures |
| `clut` | 128 | 256 colours (2056 bytes) |
| `cicn` | 128-132 | colour icons (32x32, 4 bit) of the dialogs' icon items, drawn by the Dialog Manager (no code loads them: no `GetCIcon`): 128 a punk face in the registration form (DLOG 139 / DITL 133, item 1, next to "Only with your support..."); 129-132 in the About box (DLOG 128, items 9, 10, 8, 11, left to right) over "Mr. MakeMagic  Fist Fighters!  Movod  Movod II" ("Try these other fun programs by CelluSoft..."): a wizard, two fists with "FF", a monitor and chair, a disc with a pipe. `ICON` 129-132 are their black-and-white versions. Not in the port (no About box or registration form) |
| `DLOG`/`DITL` | 128 About, 139 Registration, 140, 999 Password; ALRT 128 | dialogs |
| `STR ` | 1000 | the joke text "This, boys and girls, is called an application..." - never loaded (the only `GetString` is seg1:0x49ba, id -8192): a message for resource-editor snoopers |
| `LSP ` | 2000 | the THINK (formerly Lightspeed) Pascal runtime's settings, 18 bytes `0003 2000 0003 2000 0004 0009 1388 0000 0000`: the init (seg1:0x9c) keeps its pointer in `-0x1328`; +0 the stack size 0x32000 (seg1:0x190: `SetApplLimit(sp - it)`), +4 a second long (0x32000; its reader not found), +8/+0xa/+0xc the Text window's font 4 (Monaco), size 9 and 5000 (seg1:0x85e, the Text window's setup; most likely the characters it keeps), +0xe/+0x10 two echo file refnums (0: none; seg1:0x74e, 0xa6a). The game never opens the Text window. A runtime error looks for `LSP ` 2001 / 2002 (an error handler; not there) and else does `DebugStr("RUNTIME ERROR")`, `ExitToShell` (seg1:0x13a2) |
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
0xFFFFFFFE) - a silent sound.

**Never played** (2026-11-14): 399 "Quagmire", 404 "Throw" and 417 - no
code pushes their ids (every other id 398-428 is an immediate somewhere
in CODE 1-5), and the port's diff-tested core plays none of them.

### Title screen credits (seg3:0x0, 0x228)

While no game runs, the main loop (seg5:0x6c40) calls seg3:0x228 once a
tick (it waits until TickCount moved on). seg2:0x3c8 (title shown)
clears the counters `-0x57a` (ticks of the sign) and `-0x57c` (the next
sign). Each call: seg3:0x948 (the sprite queue cleared); when `-0x57a` is
0 the next sign is made from a table of ten (seg3:0x23e ff., a jump
table on `-0x57c`) with seg3:0x0(next, size, line 1, line 2, font name,
from the right, colour):

- the sign's offscreen `-0x574` and its mask `-0x56c` erased, then from
  PICT 130 (`-0x578`) and its mask PICT 150 (`-0x570`) with CopyBits
  (seg1:0x4c1c): the board (0, 0, 155, 52) to x 17 (from the right) or
  0, the robot (17 x 44 from 174 facing left, or 156 facing right) to
  (0, 8) or (155, 8): 172 x 52 in all (`-0x584`);
- its rect `-0x58c`: (520, 183, 675, 235) from the right, (-165, 183,
  -10, 235) from the left, then 3 px up (seg1:0x54ec adds to left, top,
  right, bottom);
- the two lines with GetFNum(font), TextSize, ForeColor at (26, 19) and
  (26, 36) with the robot on the left, else (9, 19), (9, 36);
- `-0x568` := from the right, `-0x57c` := next, `-0x57a` := 1.

Then `-0x594` := the rect, `-0x57a` + 1; past 20 the rect moves 3 px
(left from the right, else right); when its left is past 522, or its
right before -10 with `-0x57a` past 60, `-0x57a` := 0 (the next call
makes the next sign); past 20 its right := left + 172 and it is queued
(seg3:0x8b0: the sign, its mask, the old rect) for the sprite pass
(seg3:0x6b8). A sign from the left is shown for 230 ticks and lasts 249,
one from the right 254.

The table (next, size, from the right, colour, font, lines; centred by
spaces): Produced By / CelluSoft (Times 12); Created By Tony Small /
America Online - TonyS33 (Times 12, right); Sound Tool ©1993 by / Andrew
Welch/Ambrosia (Geneva 10); Background Textures by / Synesthesia (Geneva
10, right); Monitor Tool ©1993 by / Andrew Welch/Ambrosia (Geneva 10);
Title Screen Created by / Trevor Powell in Infini-D (Geneva 9, right); BE
HONEST! / PAY SHAREWARE! (Times 12); ONLY $10 Registration! / Type
Command/P to Register! (Geneva 9, right); Quagmire© 1993 Tony Small / All
Rights Reserved WorldWide (Geneva 9); S T A N F O R D / B E A T  C A L
(Courier 15, red 205, right); then the first again. Recorded by
`re/tools/emu_credits.py`.

### Story sequences (CODE 4)

Six "movies", each a routine of seg4 (called through the jump table):
the intro 0x342a (New Game seg1:0x6fb6; Review Movies, see below),
after level 10/11 0x2b6a, 20 0x1fea, 30 0x1938,
40 0x1086 (seg2:0x49c8, see "After a level"), the ending 0x48c6 (level
50). They draw into the play window (512x364): black, a strip framed in
cyan (FrameRect 106,2,260,510 in colour 273 and 105,1,261,511 in black)
with the scene's still parts, actors moved over it, captions above and
below it, "Movie in progress.  Press mouse button to skip." (Geneva 9,
blue 409) at (3, 350).

The movie routines are chains of argument pushes and calls of a few
helpers (strings pc-relative after the routine's code); the intro and
the ending also hold loops and Toolbox calls of their own:

| Helper | Arguments (call order) | What |
|---|---|---|
| 0x41ae | VAR running (-0x138), scene | HideCursor, fade out (seg2:0x280, 40 steps), the scene's still parts into the offscreen O (-0xd94) and the second offscreen B (-0xd88) (a switch per scene 1-6), the strip copied to the window, black above and below |
| 0x0 | - | reset: actors 1-3 inactive, their pending rects empty |
| 0x44 | ticks | wait; the mouse button clears -0x138 (skips: every helper does nothing then) |
| 0x8c | 30 words, flag | an actor: number, place, 3 frames (source rects and the rect's change per frame, mirrored by the flag) |
| 0x598 | actor, costume, flag (facing) | an actor's costume from a table (switch at 0xfd0) - calls 0x8c with the actor's current place |
| 0x282 | frames, ticks per frame | animate: per frame each active actor's next frame (1 → 2 → 3 → 1), its rect moved by the frame's change, drawn through the game's sprite pass (CODE 3 0x8b0 / 0xb88 mirrored, 0x6b8) from the story sheet 164 (mask 165; -0x5aa / -0x5a6, mirrored copies -0x5b2 / -0x5ae) |
| 0x4d0 | text, font name, h, v, size, wait before, wait after, colour | a caption: wait, GetFNum(font) (unknown: the font at 0x590 and size - 2), DrawString in ForeColor colour (classic colours: 69 yellow, 205 red, 273 cyan, 341 green, 409 blue, 33 black), kept in -0x31e; with "wait after" > 0 wait, then erased |
| 0x4a6 | - | erase the last caption: drawn again in black |
| 0x101e, 0x1836, 0x1f82 | (text ...), static link | nested helpers of the 40, 30 and 20 movies (lines of a report) |
| 0x47ec, 0x485a | ... | nested helpers of the ending |
| 0x5c80 | - | the end: fade, back |

Fonts named: Helvetica, New York, Times, Geneva. Globals: -0x138 running,
-0x141 + k actor k active, -0x13d + k facing, -0x1f6 + 8 k actor k's
rect, -0x20e + 8 k its old rect, -0x226 + 8 k a rect it jumps to, frame
tables at -0x1ee + 0x18 k (sources) and -0x1ae + 0x18 k (changes), -0x148
+ 2 k the frame shown.

**The port** (2026-11-12). The extract tool runs each movie routine in a
small 68k interpreter (`quagmire_original::movies`, only the instruction
forms these routines use; anything else is an error naming its address)
with the constants it has: the scene's set-up, the costume table, the
nested helpers and the loops are run through, and what is left is the
list of the engine's primitives (`quagmire_core::movie::Op`: the seg4
helpers 0x0, 0x44, 0x8c, 0x282, 0x4a6, 0x4d0, 0x40da; CopyBits
seg1:0x4c1c, PlaySound 0x4a90, the fades seg2:0x280 / 0x2cc, the domes'
lights seg3:0x96c; SetPort, ForeColor, FillRect, FrameRect), written to
`movies.txt` in the pack. The globals the engine keeps (actors and
captions -0x326 .. -0x139, teleporters -0x8dc .. -0x8a1) are not known
there: reading one gives a reference (`g-0x1de.2-102`, read when the
command runs), writing one a `set` command; a run-time value copied into
a local becomes a snapshot in an engine slot from -0x1000 on (the ending
saves actor 2's rect at 0x4c54 and puts it back at 0x4fa6, after it
moved). The core's engine (`quagmire_core::movie::events`) runs a script
against those globals and gives the QuickDraw calls, waits, fades and
sounds in order (`Event`), with the sprite queue and pass (seg3:0x948,
0x8b0, 0x6b8 as QuickDraw calls) and the mirroring (0xb88) ported.

`re/tools/emu_movie.py NAME` runs a movie in Unicorn (TickCount one tick
a call, the button never down) and records every event in the engine's
format (`re/work/diff/movies/*.txt`); `tests/diff_movies.rs` compares:
**all six equal, line for line** (intro 3336 lines, l10 1409, l20 3096,
l30 3741, l40 2241, end 10042). Planted bugs caught: the mirrored moves,
the domes' last step, the pending rect, the mirroring's width. Not
reached: the sprite pass's status bar band (the movies' sprites stay in
the strip, y 106-260). `re/tools/movie_scripts.py` was the parser's
first sketch (straight call chains only).


**Review Movies** (File item 5, seg1:0x731a) is enabled whenever no game
runs (seg2:0x310: with `-0x85c` = 1 it disables New Game, Password
Continue, Review Movies and Print Registration Form and enables Abort
Game and Pause; otherwise the other way round). It plays sound 418
"What's the password?" and asks for a password (seg5:0x5c78, the
dialog of Password Continue); "nonex" back (Cancel, seg1:0x7538) does
nothing. The answer is compared with the nine passwords (`-0xf00 + 8 k`,
levels 5, 10, ..., 45): password k+1 (none matching: 0) decides how far
it plays (seg1:0x748c): always the intro, then l10 from level 10's
password on, l20 from level 20's, l30 from 30's, l40 from 40's. The
ending is never shown. Then the title screen again (seg2:0x3f0, 0x3c8).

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

**A region that cuts sprite rows**: PICT 133's region leaves out (all
pixels a sheet's mask shows; checked over every sheet 2026-11-13, no
other has any):
- row 9, columns 0-27: the yellow top edge of the type-1 right end;
- row 17, columns 0-57: the yellow top edge of both middle pieces;
- rows 18-19, columns 109-112: 7 pixels of an item (source rect 14, 107,
  20, 117), blue (0,102,255 / 0,204,255) in the data, white drawn;
- rows 27-28, columns 109-112: no source rect reaches them.

Drawn without the region, the data shows (yellow edges, blue item).
**Seen in the original** (level 1's screenshot, row 216 and 221 of the
window): the platforms' top edge is yellow on the left ends (and type-0
right ends) and white on every middle piece and the type-1 right ends,
as `render()` with the region gives. The other four sets (156, 170, 172,
174, same layout) draw that edge in one colour along the whole platform
and the item's pixels blue (BUGS.md).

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

Help (seg5:0x5b8a) shows four pages in turn, each faded in (30 steps)
and left after a mouse click: 180, 151, 181, 182 (seg5:0x5b56 draws a
PICT at (0, 0, 512, 364)). In the emulator only page 1 showed and a
click went back to the title - the click was held over all four.

The play screen is **512x364** (title and full-screen pictures).

### Frames (where the sheets are cut)

Every picture the game cuts from a sprite sheet is listed, named, in
`crates/quagmire-data/frames.txt` (the full list: 21 sheets, 323 names,
the five world sheets sharing one list): the source rects of the code
(robot states, enemy kinds, the level drawing seg2:0x5f2, the dome
lights seg3:0x96c, the story sequences' costumes, the credits sign, the
status bar), each with its routine. A cut inside a frame (a ladder's last
piece, a platform's or wall's rest, the robot appearing row by row from
`stand`, the slicer rising from `spin-1`, the guard sinking from `stand`,
a dome's scan line from `dome-scan`) is a part of that frame, never a
picture of its own; no two frames of a sheet overlap.

| Sheet | Group | Frames |
|---|---|---|
| 137 | robot | stand, idle 1-6, turn 1-3, roll 1-3, stop 1-2, land, land-rolling, aim 1-5 (by aim group, 1 high), throw (3 per group), hang, climb 1-3, duck 1-6, pick-up 1-9, beam 1-5 (into the dome), die 1-8; facing left drawn mirrored |
| 132 | small | projectile (also the status bar's dots), burst 1-4, card (status bar), dome, dome-scan (11 rows), light 1-3 |
| 133, 170, 172, 156, 174 | world-1 .. world-5 | platform ends and middles (red, green), wall pieces (a, b), ladder, mover, bottle a / b, item 3-5 |
| 135 | eyeball | look, blink 1-4, hop 1-10, burst |
| 139 | launcher | launcher left / right, fire 1-2 each way, rocket |
| 144 | dragon | right 1-6, left 1-6 |
| 146 | barrier | posts a / b in three steps, beam 1-4 |
| 148 | witch | left 1-2, right 1-2, broom left / right, pow |
| 152 | crawler | hole 1-3 (hole 1 as the port fixes it; the original's is left-1), left 1-3, right 1-3 |
| 154 | bat | hang, wake 1-3, fly 1-4 |
| 158 | spikes | down, rise 1-7, up |
| 160 | mine | small, large, boom |
| 162 | piston | base, piston 1-4 |
| 166 | bomb | launcher, fuse (also the bomb) |
| 168 | red-robot | left 1-4, right 1-4, shot left / right, stunned |
| 176 | slicer | base, spin 1-7 |
| 178 | guard | stand, strike, bob 1-2 |
| 164 | story | Dr. Quagmire (doctor 1-6, red / pink, the empty chair 1-4), shadow 1-3, coat 1-5 / aim, woman 1-2 / aim, suit 1-4, robot, armchair 1-2, door, sign-home, line, lights, screens, tubes, bars |
| 130 | credits | board, puller right / left |

Checked (`tests/frames.rs`): every cut of the original's recorded runs
(`re/tools/frames_used.py` over the 155 scenarios, the level drawing and
the six movies: 564 distinct cuts; a sprite with an empty destination,
the robot's first appearing frame, draws nothing and is left out), every
cut of the movie scripts and every cut of the port playing each level
with random keys lies in a frame. No run shows: the status bar's card
and the credits sign (the frontend's), crawler holes 1 and 3 (all five
crawlers of the levels have hole 2),
items 4 / 5 in some worlds (no level there has them), and the crawler's
middle frames - never drawn (BUGS.md, "The crawler's middle frame").

Never cut at all (opaque art outside every frame, by a scan of the
sheets): in 137 four robot frames between `roll-3`/`land` and `hang`
(columns 127-151 and 171-205, rows 4-45); in 132 the six corner-lamp
pieces of the unused `-0x8a2` objects (columns 30-56, rows 0-38), a
second projectile (0, 4, 4, 8: the never used projectile kind 2,
BUGS.md) and a twelfth scan row (row 44); in 139 a second rocket (104,
29, 112, 37); in 152 a 16 x 9 hole at (0, 0) (the original cuts its hole 1 at the
crawler's first frame instead, 0, 10, 8, 14; the port uses this one as
hole 1, `crawler/hole-1`: BUGS.md);
in 164 two more Dr. Quagmire poses (134-163: `doctor-5` but for 7
pixels of the spokes; 321-351: facing the viewer like `doctor-6`, mouth
open), a
fourth figure of the woman (160-185, rows 42-93), the balloon "The
Secretary is Mr. Z!" (290-351, rows 44-93) and two small pieces.

### Patterns (`ppat`)

`ouro-tools/re/ppat.py` decodes them: PixPat type 1 (full colour), an
unpacked PixMap tile and its own colour table; the 1-bit fallback
pattern is 50 % grey (`aa55...`) in all. All colours lie in the standard
palette (so they are drawn without change on the 8-bit screen). All
tile seamlessly.

| ppat | Tile | Depth / colours | Look | Levels (platform set) |
|---|---|---|---|---|
| 130 | 128x128 | 8 / 47 | pale turquoise streaks | 41, 43, 45, 47, 49, 50 (set 174) |
| 134 | 128x128 | 8 / 102 | blue-pink worm texture | 42, 44, 46, 48 (174) |
| 139 | 128x128 | 8 / 28 | red lava rock | 31, 33, 35, 37, 39 (156) |
| 140 | 64x64 | 8 / 19 | orange-yellow flames | 32, 34, 36, 38, 40 (156) |
| 196 "Vines" | 128x128 | 8 / 33 | green vines on black | 12-20 (170) |
| 200 "Lamark" | 128x128 | 8 / 58 | dark brown-gold rubble | 21-30 (172) |
| 201 | 128x128 | 8 / 56 | turquoise streaks | 1, 3, 5, 7, 9 (133) |
| 202 "White" | 128x128 | 4 / 8 | white-grey marble | 2, 4, 6, 8, 10, 11 (133) |

The pattern and set of each level come from seg5:0's world switch
(`levels.txt`'s `world` line): every world alternates two patterns
level by level, except 12-20 and 21-30 (one each). **Level 1 uses ppat
201**, tiled from the top left corner of the play
area (screenshot with the gamma undone: 282 of 348 samples equal, the
rest are sprites and the name box).

## The code

- **THINK Pascal**, confirmed: the runtime reads its settings from
  `LSP ` 2000 (Lightspeed Pascal, THINK Pascal's former name; table
  above) and a runtime error stops with "RUNTIME ERROR". CODE 1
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
- **TRUNC and ROUND** (THINK Pascal runtime): seg1:0x1a8 (jump table 15)
  and seg1:0x1ac take a pointer to an extended and return a longint:
  FPROCENTRY, FSETENV(0x6000 = round toward zero), FX2L; ROUND then
  tests the inexact exception (FTESTXCP 4) and, if set, converts
  `±(|x| + 0.5)` again: halves round away from zero. seg1:0x4b9c (a
  single by value → integer; every fall step: robot, projectile, bombs,
  rockets) **rounds**: t = TRUNC(x), then FCPX of 0.5 against single(x -
  t), above it t + 1 - halves down (0.5 → 0, 0.6 → 1), negative values
  truncated (`real.rs`). Until 2026-11-12 the notes and the port said
  truncation: the harness's FCPX stub wrote the condition codes into SR,
  which Unicorn's m68k does not hand on to the Bcc after it, so the
  recorded "original" truncated too and the differential tests agreed.
  The user's video of the emulated original (level 8: the rockets hop
  low and roll off the platform; the port's jumped high and stayed up)
  showed it; ouro-tools' `Machine.set_ccr` fixes the harness, the
  scenario dumps were recorded again (69 changed) and the port rounds. `0x100A` FCPX compares (extended vs single) into
  the condition codes (less: N, C; equal: Z; unordered: V).
- **Random**: seg1:0x530e(n) (jump table 68) = `abs(Random) · n div
  32768 + 1`, i.e. **1..n** (long multiply seg1:0xeac, long divide
  seg1:0xe82); called from seg1, seg3 (12x) and seg5.

### Segment roles (first look, from traps and strings)

| Seg | Size | Traps / strings | Role (guess) |
|---|---|---|---|
| 1 | 32466 | file I/O, menus, GDevice, palette, printing (`PrGlue`), Sound Tool, Monitor Tool | runtime, init, libraries, menus |
| 2 | 31350 | `CopyMask` x24, `NewCWindow`, `GetKeys`, "Level ", "PASSWORD:", "INVALID" | play screen, drawing, input, password entry |
| 3 | 16842 | `SetRect` x109, `SectRect` x24, SANE, `Random`, credits strings | objects / collisions (rect tests), about screen |
| 4 | 23696 | `Button`, `TickCount`, story text ("Hmmm... the robot!", "Sir, it looks like our only hope maybe that robot.") | story sequences |
| 5 | 27938 | dialogs (`ModalDialog`), `MenuSelect`, `WaitNextEvent`, `GetKeys`; level builder; main loop | levels, events, main program |

### Main program (seg5:0x6c70)

In order:

| Routine | What |
|---|---|
| seg1:0x9c, 0x1fd0, 0x164, 0x17a | THINK Pascal runtime init (`LSP ` 2000, Toolbox init, `SetApplLimit`) |
| seg1:0x30e6 `OpenMonitorTool` | screen depth 8 |
| seg1:0x266c `OpenSoundTool` | |
| seg1:0x4a64 | every sound loaded (`LoadSound` seg1:0x2afa for `snd ` 398..428, handles at `-0x1452 + 4 id`) |
| seg1:0x510e | "Quagmire Prefs" read (keys, section below) |
| `HideCursor` | |
| seg2:0x1d38 | the start screens: a window (`NewCWindow`), PICT 183 "Logo" and 185 (the robot with the title), each shown for a while or until the mouse button (`TickCount`, `Button`) |
| `-0x558` := 0xBAA | a low-memory address |
| seg2:0x32be | loading: the sprite sheets and masks into their offscreens (seg1:0x4c96 / 0x4d7a make them, 0x4ace links mask and sheet), a progress dot after each step (seg2:0x3298 draws ". ") |
| seg2:0x31f8 | the game window `-0xd34` (`NewCWindow`, `ShowWindow`) |
| seg1:0x7ca8 | the menu bar (Apple, File, Game; `AddResMenu` for the desk accessories) |
| seg2:0x3f0 | the title picture (PICT 128) into the window |
| cursor, seg2:0x3c8 | title shown: the credits sign's counters cleared |
| seg5:0x6b4c | the main loop |
| `FlushEvents`, `CloseSoundTool`, `CloseMonitorTool`, `ExitToShell` | on quit |

### Main loop (seg5:0x6b4c)

- `-0x110(a5)` = WaitNextEvent available (trap 0x60 address ≠ unimplemented
  0x9F, via `NGetTrapAddress` at seg1:0x237a).
- Loops until `-0xe88(a5)` (quit) is 1. Each pass: seg5:0x645a (events
  and input, `GetKeys`; "Input in play"). Then by `-0x85c(a5)` (1 =
  playing) and `-0x596(a5)` (paused):
  - **game frame** (the port's `Game::frame`):

    | Routine | What | Port |
    |---|---|---|
    | `TickCount` → `-0x52c` | the frame's start | |
    | seg2:0x14f0(true) | the status bar (energy, score with extra lives, lives, time), with sounds | `status_bar` |
    | seg3:0x948 | the sprite queue cleared | `sprites.clear()` |
    | | robot state `-0xd26` 13 (aiming) while dying (`-0xd2a`) → 15 (the aim lowered, then state 0, where the death check takes it) | in `frame` |
    | seg2:0x4cc4 | the death check: energy ≤ 0 → state 30, sound 410 | `death_check` |
    | seg2:0x79a4(&-0xd30) | the robot's frame: its states, walls, energy | `robot_frame` |
    | | if still playing: | |
    | seg3:0xd38 | the movers move and turn | `movers` |
    | seg3:0x40ba(&-0xc7c) | the enemies' frames by kind | `enemies` |
    | seg3:0xbbe(&-0xd30) | the robot into the sprite queue | `robot_sprite` |
    | seg3:0xcdc | the movers into the sprite queue | in `frame` |
    | seg3:0xc28 | the enemies shown into the sprite queue | `enemy_sprites` |
    | seg3:0xede | the projectile hitting enemies | `projectile_hits` |
    | seg3:0x106c | the projectile's flight | `projectile` |
    | seg3:0x6b8 | the sprite pass: restore, draw, copy to the window | the frontend (`render.rs`) |
    | seg5:0x5e7a | aiming by the mouse (only when the current port is the window `-0xd34`) | `aim` |

    Then it waits until `TickCount - start >= -0x5b4(a5)` (**ticks per
    frame**, 2 = 30 fps, see "Speed and hidden keys").
  - otherwise (title): seg3:0x228 (the credits sign) and one tick.

### Levels (seg5:0)

Levels are code. `seg5:0(VAR set: INTEGER)` (called by New Game,
seg2:0x1354, with `&-0x856`) switches twice over the level number
`-0xc7c(a5)` (1-50):

1. per world: `-0xc7a` = the background **ppat** id, `set^` = the **PICT
   id of the platform set** (sprite sheet), `-0x650` = a long (205, 273,
   69, 341; meaning unknown);
2. per level: the level name into `-0x750` (`String[35]`, copied from a
   literal after the code, seg5:0x45e8...0x4944), then calls of the
   builder routines with constant arguments.

Before, seg1:0x55de clears every table (its loop bounds give the
capacities). `re/tools/emu_levels.py` runs seg5:0 in Unicorn (SetRect in
Python, Toolbox Random as Park-Miller) and prints, per level, every
builder call and the tables afterwards: `re/work/diff/levels.txt`.
`re/tools/render_levels.py` draws them schematically
(`re/work/levels/level_NN.png`); level 1 matches the screenshot of the
original to a few pixels (platforms, spikes, domes).

**Drawing a level** (seg2:0x53e = clear, build, draw): seg2:0x5f2(set,
port) picks the set's offscreen port (1..5 for sets 133, 172, 170, 174,
156: `-0x650 + 4 k`, masks `-0x63c + 4 k`) and CopyMasks into the
level's offscreen (`-0xd94`): rocket launchers (enemy kind 2), items,
`-0x8a2` objects, ladders, platforms, walls, then the name box
(seg2:0x428: `Level n` and the name, 12 pt, framed in the world's
colour `-0x650`), teleporters. Platforms are pieces 29 px wide and 8
high from the set sheet: left end, right end, middle (repeated, the
last one cut). In the set sheet (rects are top, left, bottom, right):
rows 0-7 left end, 8-15 right end, 16-23 middle; columns 0-28 type 1,
29-57 type 0 (`re/work/diff/draw.txt`).
`re/tools/emu_draw.py` runs seg2:0x5f2 in Unicorn after the builder,
with marker pointers in the port tables, records every CopyMask (sheet,
source, mask and destination rects, call site) into
`re/work/diff/draw.txt` and composes `re/work/levels/draw_NN.png` from
the PNGs. **Level 1: all 3240 platform pixels equal the original's
screenshot** (gamma undone); what differs are the moving sprites
(domes, robot, spikes) and the name box, which seg2:0x5f2 does not draw
that way.

**Sprite sheets in offscreen ports** (seg2:0x1af6, 0x1bc0; seg1:0x4c96
loads a PICT into a new offscreen port of the given size, 0x4d7a its
mask = PICT + 1): sets as above (118x32 each); enemy kind k into
`-0x628 + 4 k` (mask `-0x5f0 + 4 k`): 1 eyeballs 135, 2 rocket launcher
139, 3 red dragon 144, 4 bars 146, 5 witch 148, 6 small black-and-white
sprite 152, 7 bats 154, 8 spikes 158, 9 "BOOM!" 160, 10 striped thing
162, 11 bomb 166, 12 red robot 168, 13 ramp/arrows 176, 14 guard 178.

**Builders** (Pascal; arguments in call order; `i` = table index):

| Routine | Table | Cap. | Arguments → fields |
|---|---|---|---|
| 0x496e platform | `-0xc8a` + 18 i | 10 | i, x1 (+2), x2 (+4), y (+6), type (byte +1: 0 or 1, the look of the right end; the levels use only these), +8, +10, +12 (trap doors' x, 0 = none: "Losing ground"); +0 = 1 (in use), +14..16 cleared (the doors' "open" flags) |
| 0x4ea2 teleporter | `-0x8dc` + 18 i | 3 | i, x, platform (+8), dest level (+2), arrival teleporter there (+4), its platform (+6); +1 = 1; rect +10 = (plat.y - 70, x, plat.y - 52, x + 27) |
| 0x4c28 enemy / hazard | `-0xa5a` + 50 i | 7 | i, kind (+4), +6, +10, x, platform, flag (byte +1), chance; placed only if `rand(100) <= chance` (seg1:0x530e: 1..100); +0 = +2 = 1, +8 = 1 (kind 2: +8 = +10); rect +14 from a size table per kind, relative to the platform (`seg5:0x4bb8`: x .. x + w, plat.y + dy .. + h); copied to +22; pointers `-0x628 + 4 kind` → `-0xd70 + 4 i`, `-0x5f0 + 4 kind` → `-0xd54 + 4 i` (sprite data per kind?) |
| 0x4ac0 item | `-0xbd0` + 12 i | 6 | i, kind (+2), x, platform; rect +4 relative to the platform (seg5:0x4a50); +0 = 1 only if level ≠ `-0x856` (always during the build: `-0x856` then holds the set PICT id); drawn from the set sheet (seg2:0x82e) |
| 0x49ca moving platform | `-0xb00` + 36 i | 5 | i, position (+0x20), from (+0x1a), to (+0x1c), fixed coordinate (+0x1e), speed (+0x22: px a frame, its sign the direction, turned at the ends by seg3:0xd38; 1 or 2 in the levels; Option+M), horizontal (byte +1); seg2:0x53e gives it a 31x6 rect at +0xa and +2: vertical (+1 = 0): left = +0x1e, top = +0x20; horizontal: left = +0x20, top = +0x1e. Level 2: vertical at x 450 between y 75 and 220 (the two platforms); level 35: horizontal at y 240, x 220-340. Drawn each frame, not by seg2:0x5f2 |
| 0x4a14 wall | `-0xb84` + 8 i | 10 | i, y1 (+2), y2 (+4), x (+6), type (byte +1: 0 or 1, 14 walls each - the pieces drawn, and kind 0 lets projectiles through: "Walls"); drawn like a platform standing up, 4 kinds of pieces (seg2:0xd3e...0xf0c). Level 35 "A-Wall": a vine wall at x 310, y 20-180 |
| 0x4b84 ladder | `-0xb34` + 8 i | 10 | i, from platform (+2), to platform (+4), x (+6); drawn in pieces between the two platforms' heights (seg2:0x99c, 0xa3e). Level 2: x 110 between platforms 2 and 1 |

Byte arguments (`move.b x, -(a7)`) take a word on the stack with the
value in its high byte: the recorded words show them as value · 256 +
a leftover low byte (256 = true, 235 = false).

**`-0x8a2` + 14 i** (i 1..4): **an unused feature**. seg1:0x55de clears
+0 of each entry; nothing else in the code writes the table (no builder,
no other access - the only other use is the drawing). The level drawing
(seg2:0x83c, after the items) would CopyMask each entry with +0 set from
the projectile sheet PICT 132 (`-0xd90` / mask `-0xd8c`) to the rect at
+6, one of four 11 x 15 sources chosen by the bytes +1 and +2 (rects as
left, top, right, bottom): +1 and +2 → (30, 9, 41, 24); else +1 and
(+2 - 1) → (46, 9, 57, 24); else +2 → (30, 25, 41, 39); else (46, 25,
57, 39) - the grey cones with red lights in the sheet's right half,
facing the four diagonals (corner lamps or guns). Since +0 stays 0,
nothing is ever drawn; the port leaves the table out.

Kinds used: enemies 1-14 (most: 7, 8 = spikes, 9, 10, 11, 4); items
1-9, 11. Chances below 100 % in 7 calls (50, 80, 90, 95): **those
enemies are there or not, by chance, each time the level is built**.

**Worlds** (background ppat / platform set): 1-11 201 or 202 / 133;
12-20 196 / 170; 21-30 200 / 172; 31-40 139 or 140 / 156; 41-50 130 or
134 / 174.

**Teleporters and the level graph**: every teleporter leads somewhere
(seg2:0x1222, "teleport through teleporter i"): to level `dest`,
arriving at that level's teleporter `a` on its platform `b`
(seg1:0x5530(a, b) puts the robot there; `-0x858` = a, kept for a
restart after death). Teleporters work both ways: level 1's exit leads
to level 2's teleporter 1, and that one leads back to level 1's
teleporter 2. `dest` 0 (level 1's first teleporter, where the game
starts) ends the game when used. The robot uses a teleporter by
standing under it and pressing the special key (help page 151).
Every level leads to the next one and back to the previous one, except:
- 9 "Nocturnal Nightmare" leads to 10 "The Easy Way" and 11 "The Hard
  Way"; both lead to 12 (which leads back to both);
- 27 "Cliffhanger" has a third teleporter to itself (teleporter 1);
- 48 "Chose Wisely" leads to 50 "The Final Guard" and 49 "You chose
  poorly"; both of 49's teleporters lead to 49 itself - a dead end
  (deliberate, by its name);
- 50 leads to 51: the end of the game.

**Fades** (seg2:0x280 out, seg2:0x2cc in): palette fades of the
screen's `GDevice` (only on a colour screen: `-0xf06`; `-0x554` is set
while the screen shows, so a fade out or in runs once). Out
(seg1:0x38fc(steps, black)): every entry of the device's colour table
moves to black in `steps` `SetEntries` calls, each step (target - start)
/ steps (on the colour values >> 2); with its flag first seg2:0x202
hides the menu bar (an empty region, the desk filled black). Then
seg1:0x3818 puts `clut` 128 back into the table without `SetEntries`
(the screen stays black). In (seg1:0x3d26 black, seg1:0x3aaa(steps,
clut 128)) the other way; with its flag seg2:0x274 shows the menu bar
again. No delay of their own: a step is one `SetEntries` (on many cards
of the time synchronised with the refresh; the port takes a 60th of a
second). Who fades:
- seg2:0x1222 (a teleporter used): out in 30 steps (with the menu bar) -
  not when arriving at level 1's teleporter 1 on platform 1 (New Game,
  which faded already) or after Password Continue (`-0x856` = -5); the
  level built, the energy box (76, 305, 133, 320) painted black, the
  status bar, the level drawn, the robot placed; then in with 40 (the
  menu bar stays hidden). The game loop does not run meanwhile. With no
  destination (the end of the game) the title is drawn and faded in.
- New Game (seg2:0x13ba) and Password Continue (seg2:0x1354): out in 40.
- Game over (seg2:0x141e, lives -1): waits until both sound channels are
  idle (seg1:0x4a30), plays 416 (priority 13), out in 30, waits again,
  the title.
seg1:0x552e, called before the fades, is empty (`rts`).

**The previous level** `-0x856`: on a level change (seg2:0x1222) it
becomes the level left, unless the robot goes back to exactly that
level (then it stays). The item builder (seg5:0x4ac0) places no items
when the new level equals `-0x856`: going back into the level just left
gives no new items; any other way in fills them again. (`-0x856` also
receives the set id from seg5:0 at New Game, then -5.)

**A life lost** (seg2:0x141e, after state 30 or a fall below the
window) does **not** build the level again: enemies, items taken, trap
doors opened and movers stay as they are. Lives - 1; at -1 the game is
over (the fades above). Else: projectiles 10 (`-0xca6`), all ten slots
`-0xcd2 + 4 k` reset (+0 byte 1, +2 word 1), the aim 2, sub-state 1,
state 1 (appearing), energy 114, `-0xd2a` (dying) cleared, and the
robot placed (seg1:0x5530) at the teleporter it last came out of
(`-0x858`) on that teleporter's platform. The level is built only by a
teleporter (seg2:0x1222, through seg2:0x53e) and New Game / Password
Continue (seg2:0x13ba / 0x1354, both through seg2:0x1222).

**After a level** (seg2:0x49c8): leaving level 10 or 11, 20, 30, 40
plays a story movie (seg4:0x2b6a, 0x1fea, 0x1938, 0x1086); level 50
plays seg4:0x48c6 and ends the game.

**Names** (`String[35]`): 1 Piece of Cake, 2 Up or Down?, 3 The Three
Gopherteers, 4 The Hard Way or The Unhealthy Way?, 5 Four Stories High,
6 Long Way Across, 7 Electric Shock, 8 Balls of Fury, 9 Nocturnal
Nightmare, 10 The Easy Way, 11 The Hard Way, 12 Three's a Crowd, 13 Take
the long way!, 14 Witches Everywhere!, 15 Jump or Duck?, 16 Another Long
Way Across, 17 Bombs Away!, 18 Electric Attraction, 19 Three Levels o'
Danger, 20 Monster Mash, 21 Jumper's Dream, 22 Timing = Everything, 23
Long Climb Up, 24 Leap before you Think, 25 You'r Half-Way There!, 26
Dodge-Ball, 27 Cliffhanger, 28 Don't Look Up, 29 Flying Bullets, 30 Easy
Way Out, 31 Creaky Floors, 32 Rats!, 33 One Floor - Many Obstacles, 34
Holy Trap Doors Batman!, 35 A-Wall, 36 Robot from Hell, 37 More Robots
from Hell, 38 Floor Four Jeopardy, 39 Cats and Dogs, 40 Three Bombs and
a Bady, 41 Cannons of Candide, 42 Launcher's Rush, 43 Slice of Death, 44
Under the Knife, 45 Montezuma's Fury, 46 Lead the Way, 47 Mac the Knife,
48 Chose Wisely, 49 You chose poorly, 50 The Final Guard. The screen
shows "Level n" and the name ("Level 1 Piece of Cake").

**The robot record** `-0xd30` (passed to seg2:0x79a4, seg3:0xbbe, seg1:
0x57a0): seg1:0x5530(teleporter, platform) puts it at a teleporter:
copies the dome rect to `-0xe86`, marks the teleporter (+0), `-0xd28` =
platform, `-0xd26` = `-0xd24` = 1, rect `-0xd16` = (top plat.y, left
dome.left + 6, bottom plat.y, right dome.left + 18) - a line on the
platform under the dome - copied to `-0xd1e`;
`-0xd29` = (`-0xd10` < 250).

### Globals (A5-relative, first guesses)

| Offset | Meaning |
|---|---|
| -0x110 | WaitNextEvent available |
| -0x12c, -0x130 | `TickCount` for key repeat guards (Option+S/G) and suspend/resume |
| -0x528, -0x52c | `TickCount` now / at frame start |
| -0x53c | `GetKeys` key map (16 bytes) |
| -0x596 | 1 = no game frames (the main loop then runs seg3:0x228 once a tick); set/cleared in the event code seg1:0x7aea (suspend/resume?) |
| -0x59e | single: gravity 0.2 / 0.1 / 0.6 (Option+G) |
| -0x5b4 | ticks per frame: 2 (Option+S: 4, 0) |
| -0x650 | long set per world (205, 273, 69, 341) |
| -0x85c | play state |
| -0xc7a | background ppat id of the level |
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

## The port

Rust workspace (see README). What is ported and tested:

- **Level builder** (`quagmire-core::level`): the scripts are read out of
  CODE 5 by `quagmire-original::levels` (a small interpreter of the
  case code: pushes, builder calls, the name copy - `move.l` or a
  `dbra` loop -, the `rand(2)` branch of level 48) and written as
  `levels.txt` (`quagmire-data::levels`). `Level::clear` (seg1:0x55de)
  and `Level::build` (seg5:0 and its builders) fill the tables.
  `tests/diff_levels.rs`: every call made and every table entry equal
  the original's for all 50 levels (seed 1: 570 rows), and for seeds
  2..20 plus a build with the previous level = the level (1000 builds;
  `re/tools/emu_levels.py --seeds 20`). Planted bugs caught: dome
  height, chance comparison, item size, the item rule, the random
  branch, enemy kind 2's start counter, kind 9's size choice, mover
  fields. Not covered: the enemies' second rect (+0x26) and
  `prepare_movers` (seg2:0x53e).
- The enemies' size rect goes to +0x26 instead of +14 for kinds 11
  (bomb) and 13 (slicer) - found by the test (seg5:0x4de0, 0x4e12).
- **Still parts of a level** (`quagmire-core::draw::still_parts`, port
  of seg2:0x5f2): the list of CopyMasks (sheet, source, destination) in
  the original's order - rocket launchers (and their rect turned into
  the rocket's start rect, which seg2:0x5f2 does), items, ladders,
  platforms, walls, teleporter domes (PICT 132, source (46, 0, 64, 27)).
  `tests/diff_draw.rs`: all 2102 copies of the 50 levels equal the
  original's (the domes are not in the recording). Planted bugs caught:
  ladder end piece, platform remainder width, launcher source, ladder
  piece count. Item kind 10 survives: **no level places item kind 10**
  ("score / 2" never occurs).
- Item pictures (seg2:0x5f2): kinds 1, 6, 7, 8 (energy +60, energy
  full, a life, +5000) share one bottle, kinds 2, 9, 10, 11 (energy -45,
  energy 0, score / 2, score 0) another - the help's "learn which
  bottles to pick up"; 3 and 4 (projectiles) and 5 (nothing) have their
  own pictures.
- **Pictures and patterns** (`quagmire-original::pict`, `ppat`): Rust
  ports of `pict.py` (`render`) and `ppat.py`; `tests/pictures.rs`: all
  59 PICTs and 8 ppats equal the Python output pixel for pixel (planted
  bugs caught: mask region ignored, 4-bit pixel offset).
- **Data pack** (`quagmire-data::pack`, built by `quagmire-original::
  pack` / `ouro-quagmire-extract`): `ouro-quagmire-data.zip` with
  `levels.txt`, 24 sprite sheets (RGBA, alpha from the mask picture,
  colours outside the screen palette mapped to the nearest one), 11
  pictures, 8 patterns, 31 sounds (WAV), and every frame of
  `frames.txt` as its own file `frames/GROUP/NAME.png` (world-1 cut from
  `133-full.png`, the default look). On loading, the frontend draws each
  frame file over its place in its sheet (`render::paste_frames`), so a
  frame file replaced changes what is drawn; the platform-edge variants
  then put back the pixels they differ in.
- **The game frame** (`quagmire-core::game`, `robot`): New Game
  (seg2:0x13ba), teleporting into a level (seg2:0x1222: the level is
  **built twice** - seg5:0 directly and again by seg2:0x53e after
  clearing -, so every enemy's chance is drawn twice; the first build is
  there to get the new level's pattern id `-0xc7a` for seg2:0x11c6,
  which fills window and offscreen with it before seg2:0x53e draws;
  everything the first build sets is cleared and set again, so the only
  trace is the random numbers drawn - same probabilities, kept in the
  port for equal random sequences), placing the robot
  (seg1:0x5530), its start values (seg1:0x5736/0x56f0/0x57a0), the
  death check, the status bar's rules (seg2:0x14f0), the robot's
  frame (seg2:0x79a4) with states 0, 1, 3-7, 10-13, 15-17 (standing,
  appearing, turning, rolling, stopping, jumping, falling, running
  jump, aiming), landing (seg2:0x391a), trap doors (seg2:0x35fc),
  losing a life (seg2:0x141e), the movers and riding them (seg3:0xd38),
  ladders (states 20-26, seg2:0x3b4c, 0x3d58, 0x4bba) and ducking (40,
  41), throwing (12-14, seg2:0x4916, 0x4524) and the projectile
  (seg3:0x106c), the special key (seg2:0x42ba), teleporting (50, 55,
  seg2:0x49c8), picking up (45, seg2:0x4a76), the shrug (46) and death
  (30),
  the arrival dome's sound (seg3:0x96c) and aiming (seg5:0x5e7a, screen
  height 480). What is not ported yet sets `Game::unported`.
  `tests/diff_frames.rs` plays the scenarios' scripts into the port and
  compares the robot's fields, the movers and the sounds every frame:
  start_idle (200 frames), aim_l1 (120), aim_bands_l1 (645: the mouse
  just above and on every band boundary), roll_fall_l1, items_roll_l2,
  running_jump_l2 (520, onto the lift and riding it), hard_landing_l2,
  jump6_l1 / jump7_l1 (landing steps 6 and 7: the damage threshold),
  walk_a_l4 (300: two falls out of the window, two lives lost),
  trapdoor_l31 (105 frames, up to a mine), ladder_l2 / ladder_foot_l2 /
  ladder_hang_l2 / ladder_hang_d_l2 (up, off at the top, down, off at
  the foot, hanging, climbing on, stepping off sideways into a fall),
  ladder_tap_l2 / _l4 (released in state 20), ladder_top_l2,
  ladder_even_l14 / ladder_even_down_l14 (a ladder whose ends the climb
  meets exactly; the latter up to frame 235, where an enemy hits),
  reach_a_l2 / reach_b_l2, duck_l1, throw_l1, throw_detonate_l1,
  throw_hold_l1, throw_aims_l1 / throw_aims_left_l1 (every second aim,
  both ways, bursting on platforms), throw_all_l2 / _b / _c (all ten,
  then up beside the ladder standing, at and just outside the arm's
  reach), teleport_l1 (into the dome, dissolving, level 2 built,
  appearing), shrug_l1 (the closed way back from level 1), items_take_l2,
  take_k<kind>_l<level> for kinds 2, 3, 4, 6, 7, 8, 9 (death and a new
  life), 11, take_k3_after6 / after4_l2, take_k4_after4_l34 (after
  throws: +5, +3 and the limit of 10) - equal. The dump has the
  projectile's fields and the sounds' priorities since then; while
  enemies are not ported the test leaves their sounds (400-404, 406,
  407, 411, 419-423) out and compares only up to an enemy's first hit.
  Teleport, items and death, caught: the closed ways back, a teleport
  step, the dissolving's length, point and frame, the bending frames,
  the item taken, kinds 2, 3, 4, 7, 8, 11, the limit of 10 (only with
  6 + 5), the item sounds' priority, a death step and its length, the
  shrug. Survived, equivalent: the item reach (10 → 9 px: items stand
  on the robot's platform), the dome reach (50 → 49 px above), the
  dirty rect's union (reset at the end of the frame by seg3:0xbbe).
  Planted bugs caught: arm delta, appear source, band boundary (only
  with aim_bands_l1), dome sound frame, facing at arrival, the
  projectile rule, fall step truncated instead of rounded (since the harness fix), damage factor
  and threshold (5 and 7; only with jump6/jump7), the vertical mover's
  turn (`>=` → `>`; only after the dump got the +10 rect), shown energy
  not set. Survived, equivalent: single rounding of the fall step left
  out (gravity 0.1, 0.2, 0.6 are all slightly above as singles, so the
  product never falls below an integer), the energy clamp without its
  -100 exception (never written), landing with `old bottom ≤ top` (the
  robot then stood there and only leaves it through an open trap door,
  which blocks the landing). Survived, not reached yet: the riding feet rect ± 1, the horizontal
  mover's turn (level 4's mover never hits its end exactly: 29 px at 2
  a frame). The other walk_* scenarios meet enemies first.
  Walls (level 13: rolling and a running jump into both walls, a roll
  started at a wall; level 23: projectiles), caught: the 8 px width, both
  push-outs (± 1), the state-5 exception and its sub-state bound (> 4,
  > 6), mode 5, no walls at all; projectiles: kind 0 ignored, the 6 px
  width (5 and 7, with a throw whose left edge reaches the wall's right
  edge exactly and one short of it), no walls.
  Spikes and mines (seg3:0x1530, 0x1944, 0xede, 0xc28), caught: the
  spikes' rect (left, right, bottom; standing at its edges, placed
  while they are down), the robot's narrowed rect (both sides), the arm
  (aiming beside spikes and beside a mine), the timer (`==` +10, the
  start at +6), the frames up and down, the last step; the mine's
  sources, both blast sizes, the blast's edges (both sides, ± 1), the
  sound's priority, the flag (a second halving), div 2, the large
  mine's energy 0, its end (511, 512); spikes immune to projectiles, a
  hit's 500, the projectile gone, the exploding projectile not hitting
  (set off just before a mine), the sprites' old rect. Survived,
  equivalent: the spikes' top + 1 (+ 2: the top moves 2 px a frame; a
  robot jumping over them might tell), the mine's own old-rect copy
  (seg3:0xc28 copies it anyway). Not reached: the exceptions for states
  1 and 50 (a hazard going off while the robot appears or enters a
  dome).
  Bats (watch, walk and take scenarios of levels 6, 9, 34; throws at
  them; states set by the script: a falling bat hit again, a hanging one
  hit, a falling one at top 374, one level with the robot at its turn),
  caught: the chirp and its priority, the 1500 points, the sub-state
  after a hit, the hanging source, the drop chance, the hanging hit's
  sub-state, the fall, the end below the window (+ 9, `<=`), the wing
  and drop frames, moving away, the robot's top + 20 and left + 5, both
  `>=` checks, the speed, moving at 20, the touch (- 2, the narrowed
  rect). Survived, equivalent: the hanging hit's +6 = 0 (overwritten in
  the same frame), the second vertical check's `<=` (after the first
  moved the bat, equality only remains with no step), `p6 < 500` as
  `< 499`. The double hit also reached the extra life at 10 000 and the
  limit of four lives: caught there the 20 000 test, the limit of 4 and
  the extra life's sound priority; 10 000 → 10 001 survives (the score
  passes 10 000 by 1500 steps; exactly 10 000 needs two items of kind 8).
  Barriers (watch, walk and take scenarios of levels 7, 10, 11, 18; bats
  put into a beam about to fire), caught: the heights (46, 44, the
  shift), both strips, all three random choices, 75, the light rows (all
  three), the wait (1001 / 1007), the sound, the beam's edges (bottom,
  top of the lower one, right end), the arm, the bats hit (500, not the
  falling ones), the steps 1021 and 2. Survived, equivalent: the union
  with the bat's old rect - in the only levels with both kinds (7, 18)
  the bats come after the barriers in the table, so their old rect is
  their rect when the beam fires.
  Pistons (levels 19 and 24; the robot under one, beside one at its
  edge and aiming beside one; +10 set to 3; one moved to meet the stop
  height exactly), caught: the arm, the first source, the counter's
  reset and step, the rod counter's start, down and up, the stop (`<=`,
  - 4), the hold, the way back.
  Bombs (level 26: thrown at the robot left and right of the launcher,
  shot down; set by the script: a longer fuse, a bomb held at 384, one
  beside the robot), caught: the chance, both sounds, the start rect,
  +12's start, the harm, both clamps, the robot's left + 3, the rounding, the
  end below 384, the shot's sound and points, the side burnt, the
  narrowed rect, seg3:0xede only at 5. Survived, equivalent: +6 ≥ 0 in
  the throw test (never negative while +10 is not, with the builders'
  values).
  Rockets (levels 8, 17, 21, 25: bouncing on platforms and on both kinds
  of movers, turning at walls, leaving the window, hitting the robot),
  caught: the count, the sound, the launch frames' deltas, both speeds,
  the rounding, the narrowed rect, a fast fall, the bounce's +12, the movers'
  +12 (all three ways; going up only with + 3: + 1 stays under the -2
  floor), the movers' floor, the wall's width, the right exit. Survived,
  not reached: a landing with a 1 px fall (the platform test's second
  part, the -1 floor: with gravity 0.2 the bounces land with 2 px), the
  platform rect's height (only a rocket skipping into it from 3 px
  down), the bottom and left exits exactly at 396 / -12. Equivalent:
  shown at sub-state 100 (it is 1010 by then).
  Red robots (level 36: watching, the robot below right; a stun set by
  the script; level 40: projectiles crossing its shot), caught: the
  shot's victim rect (top, side), the stun's end and resume, both
  sounds, the appearing exception, the chance, the aim's + 14 and div 5,
  the firing deltas, both speeds, the left exit, the way back right, its
  immunity while its shot flies, +6. Not reached: the platform ends
  exactly (it checks every 8 px; the start positions' phase never makes
  the difference), |dy| = dx, a slope beyond 4 (the clamp), the right
  exit at 512 exactly, a real projectile hit (the robot was always shot
  first; the stun was set by the script).
  Dragons (levels 2-4 walking, turning, touching; level 3: shot many
  times, and once until it thaws), caught: the points, the frozen time
  and the way back, the harm, the pause frames, the steps' pictures,
  the turn, the step count and its reset, the pause source, the
  mirroring.
  Witches (levels 14, 23: flying, waiting, turning from projectiles
  thrown at them, also straight up; flying into the robot; hits and last
  hits set by the script, dropping out both ways), caught: the 8 frames,
  all three dodge cases, the dodge sound, the harm, both point values,
  the hit's 5, the drop rect, 510, the flapping and its mirror, the
  speed, the wait, its length, gone both ways. Not reached: the dodge
  sound's "past 5" (a dodge at sub-state 5 exactly), 450 (they never fly
  that long at 3-4 px a frame), the window edges exactly (-16 / 526).
  Crawlers (levels 31, 32: out, crawling, turning, back in, touching;
  the robot aiming beside a hole; a hit set by the script), caught: the
  harm, the arm, the points, the shrinking and its end, hole 2, the
  chance out, the direction, the rect out, +10's start, the pictures,
  the speed, both range turns and the random one, the middles, the
  chance back. Equivalent in the levels: holes 1 and 3 (every crawler
  has +10 = 2).
  Slicers (levels 43, 44, 46, 47 watched; thrown at; turned both ways
  with the flag set by the script), caught: the shot's sound and points,
  the way back, the chance, the rising rect, sound 420, the rising ends,
  the turn to the right, moving down, the turning frames, both clamps,
  the platform and wall sizes, the bounce sound, three of the bounce
  speeds. Not reached: touching or shooting it while it rises (+12 = 6),
  the robot's top edge exactly, the turn-left test's equality, two
  bounces in one frame (the once-a-frame flag, the direction flip), a
  bounce moving right off a wall.
  Eyeballs (levels 5, 12, 20: blinking, hopping both ways, touching; a
  hit set by the script), caught: the harm, the blink pictures, the
  appearing exception, the sound, the first blink, both hops, the turn,
  the count, the points, the burst's rect and length.
  Guard (level 50: watched, rolled into, shot, sinking after +6 set to
  2, the robot at the edge of its reach), caught: the full rect, the
  reach, the strike, its length, the bob, the points, the sound, the
  sinking's length. Not reached: a hit at sub-state 2 (the strike's
  first frame). All 149 recorded scenarios now run equal to the end.
  Option keys (cheat_* scenarios: T twice, M stop / start / too soon /
  with T, G with jumps, S, the arrows; at 1 tick a frame M, G and S just
  at their guards), caught: M's guard, its "cheated", rand(2), T only
  once, T's lives, an arrow's step, both gravity values, the G and S
  guards. Not distinguishable here: Option+S's 0 against 1 (only the
  frame pacing, the frontend's, differs; the frame runner counts at least
  one tick a frame).
  The sprite queue (all 155 scenarios, compared every frame), caught:
  the mirrored sheet, an extra entry, the movers' destination, the bomb
  shown only when flying, the projectile's destination, the clearing.
  Ladders, caught: keep, the foot check, the platform on leaving, the
  mode flags on leaving, the climbing step, falling after stepping off,
  the ducking deltas, up while aiming, the platform set on releasing up
  (only with level 4: in level 2 ladder 1 ends at platform 1) and down,
  passing the top / foot (`<` → `<=`; only with an exact ladder).
  Survived: the arm's reach, the snap and `bottom > top` of the up
  check - they matter only in state 0, and with projectiles left the
  robot aims (13) instead (needs throwing first); the down check's
  head rect (10 → 9 px) and line (2 → 1 px above the top) - equivalent
  for a robot standing on the platform (it is 44 px high); "dying"
  while climbing down (needs enemies); the two checks short-circuited
  (the second only sets `-0xd20`, which leaving the ladder overwrites).
  Throwing, caught: the fall's rounding, vy, mirroring vx, the launch
  rects (both ways), the arm's frames, the throw sound's frame, the
  burst rects, red platforms, the button's t > 7, the ladder reach (3
  and 5 px, only with no projectiles), the idle cycle's wrap (sub-state
  36 → 1; a porting slip found by throw_all: with projectiles left the
  robot never idles). Survived, not reached: hitting itself (t > 10;
  no throw came back), the
  exit at bottom < 0 exactly, a click at kind 1000 exactly, the slot's
  flag (not in the dump; nothing reads it yet).
  Not yet compared: enemies, items, the sprite queue.
- QuickDraw's `randSeed` is `-0xb4(a5)` (`thePort` at `-0x36`, minus
  126); the main program seeds it from the clock (`GetDateTime`).
- **Frontend** `ouro-quagmire` (crate `quagmire`, SDL3): for now
  straight into a new game (`--level N`: start in level N), no title or
  menus yet. Each frame: the level picture (`render::picture_of`: the
  pattern tiled, the still parts `Game::picture` that seg2:0x5f2 drew
  when the robot came in; rebuilt when `Game::picture_serial` changes),
  the sprite queue `Game::sprites` in its order but never into the
  status bar band (y 292..344), PICT 129 as the status bar (its
  contents - energy, score, lives, projectiles, password - not yet).
  Integer scaling (an option since 2026-11-20); `--screenshot FILE.bmp` writes level N's picture
  without a window, with `--frames F` the screen after F frames without
  input. Level 1 compared with the original's screenshot (gamma
  undone): both domes, the platforms and the background equal pixel for
  pixel. The pack (`data/ouro-quagmire-data.zip`) is in the repository
  and built into the program (decided by the user 2026-11-11); one on
  the command line, in `QUAGMIRE_DATA` or next to the program replaces
  it.
  - Sheets (start-up, seg2:0x33f0 ff.): the robot PICT 137 into `-0xd74`
    (mask 138, `-0xd70`) and a mirrored copy (seg1:0x4ace(flip, from,
    to): CopyBits column by column, 1 px wide) into `-0xd7c` / `-0xd78`;
    the projectile and its burst PICT 132 / 131 into `-0xd90` / `-0xd8c`;
    the movers use the level's set sheet (seg2:0x642: `-0x650 + 4 set`
    into `-0xd84`, mask `-0x63c + 4 set` into `-0xd80`); the enemies
    `ENEMY_SHEETS` (seg2:0x1bc0).
  - Keys: the `GetKeys` map from SDL's keyboard state (`keys.rs`):
    letters by the keyboard layout, the rest by position; Alt is Option,
    Ctrl is Command outside macOS. Mouse: `GetMouse` in the play
    window's coordinates (beyond its edges while the pointer is in the
    window's border); the left button is `Button`.
  - Timing: a frame every `ticks_per_frame` 60ths of a second;
    `Input::ticks` from the clock (60 a second). Option+S's fast step:
    see "Port improvements".
  - Sound (`audio.rs`): the Sound Tool's rule (seg1:0x4a90 → seg1:0x286a,
    `-0xf0a` its record, two channels at +2..+0x12 and +0x16..+0x26):
    channel 1 if idle, else channel 2 if idle, else the channel playing
    the lower priority (channel 2 when equal) - if the new priority is
    at least that; otherwise the sound is dropped. `-0xe1c` = sound on
    (the Sound menu command). The 11127 Hz samples are repeated to
    22254 Hz (as the Mac played them) on two SDL streams; the channels'
    priorities go back to the core (`Input::sound_channels`).
  - Command keys from the core (`Game::menu`): Q quits, P pauses (Command
    P again resumes - the core reads no keys while paused), S switches
    the sound, A starts a new game (no title yet). Esc quits. Focus lost:
    the game and the sound pause. Game over (once the channels are
    quiet) and the end of the game start a new game.

## Port improvements

- **A game library first** (decided 2026-11-19): the program plays both
  Quagmire and Sammy; it starts in ouro-framework's library (the screens
  shared by the Ouro ports: their logic and layout in the framework, the
  look by the game - Quagmire's steel and blue plate (its title's
  logo), Sammy's high score list and help window (`sammy_style.rs`: Star
  Trek in yellow on its title's navy; boxes in the help's double line,
  yellow outside, green inside; the chosen row a tab of that line with
  pointed ends around a yellow field; the main menu fills the title's
  sign as the original's high score list does - its entries in Star
  Trek 18, rows up to 40 high (ouro-ui's `Menu::large`, the Esc line in
  `Menu::footer`), the tab at most 28 high - with the help's small
  Sammys left and right of the entries, cut from `tPIC` 163, its tabs 10
  narrower on each side for them; headings, buttons and
  scroll arrows in its cyan; names
  too long for a row in Star Trek scaled down to 10 points, drawn
  smooth, the bitmap's 12 and 18 in blocks), switching
  as the choice moves). The selection starts on
  the game played last (`library.txt`: `last = ...`), so Return is
  Continue; Esc on Quagmire's title (from the library) and in Sammy go
  back to it. Both packs are built in.
- **Fan datasets loaded over the pack** (rule 8): a pack dropped on the
  library or chosen in its file browser (full screen, gamepad) is checked
  by `ouro-pack` (ouro-framework; the format in ouro-packs' FORMAT.md)
  against a catalogue made from the game's built-in pack, this port's
  version and the game's screen (Quagmire 512 × 364, Sammy 640 × 480), and
  copied into `Ouro Quagmire/packs/` as `<id>-<version>.zip`; an older
  version of it goes (on if it was). Its `pack.toml` names the game
  (`quagmire` or `sammy`). Switched on (`on = file.zip` in `library.txt`),
  its files replace the pack's of the same path; its `pack.toml` and
  `preview.png` do not. Refused for now: level packs. Datasets with only a
  `pack.txt` (before 2026-12-10) are no longer read. The option Packs
  Added (`packs_on`, on at first) switches a new pack on at once.
  `--catalogue quagmire|sammy` prints the catalogue a pack is checked
  against; the pack library keeps these (ouro-packs'
  `tools/catalogues.sh`, after each release).
- **High-res packs** (rule 8; decided 2026-12-10, in since 2026-12-11):
  a pack's `scale` (1, 2, 4; ouro-pack checks every picture at the
  game's size times it) makes its pictures that much finer. The game
  draws at the largest scale of the pictures in use (`GameFiles::
  draw_scale`: a picture another pack replaces takes that pack's scale;
  only `.png` files count, so a pack of sounds at scale 2 changes
  nothing) and enlarges every other picture pixel for pixel
  (`GameFiles::scale_of` into `Assets::of`, `Look::of`, the notes);
  the library draws each game's look at its game's scale. Every
  coordinate stays the original's: the `Canvas` has the scale, each
  drawing operation writes its block of pixels (TODO steps 1-7 of
  2026-12-10/11; at scale 1 everything bit for bit as before). Sammy's
  bitmap fonts (`fonts/star-trek-12/18`, the notes and the ending) may
  be finer too (`ScaledFont`: the metrics the original's, the picture's
  pixels as blocks of the canvas' scale over its own). The menus'
  Star Trek texts come from the built-in pack only. Whole-multiple
  scaling goes by the picture's own pixels (always sharp, coarser
  steps), Fill smooths where the size is not a whole multiple, Original
  size shows one original pixel per point (the detail on a Retina
  screen). `OURO_SCALE=2|4` (a test aid) draws at least at that scale.
- **Continue only for a game this version can read**: a save from an
  older version may not load (the core's state changed: a save of
  2026-11-13 fails on an array that grew from 11 to 21); the menu and
  the library then offer New Game / Play instead of a Continue that
  fails.
- **Sammy's menus** (rules 3, 9, 10; 2026-11-19): the original's menu bar
  (File: New Game, Abort Game, Password Continue, Print Registration
  Form, Quit; Game: Pause, Sound, Set Controls, Erase High Scores, Help,
  How to contact the author) is replaced, as Quagmire's, by a menu in the
  title's navy box (where the original lists its high scores): Resume (in
  a game), New Game, Levels, Options, Help, Quit. They are
  ouro-framework's shared screens (`ouro_ui::menu`, `levels`, `options`,
  `keys`) in
  Sammy's look: the level selection lists levels 1-100 with their start
  view and the records (`records-sammy.json`, Quagmire's rules); the keys
  page sets the keys and pad buttons both games share (decided
  2026-11-19). No Password Continue (the level selection), no
  registration form; no high scores and no Erase High Scores (decided
  2026-11-19: with deaths in place of lives there is no game over to
  enter one at; the level records take their place); no "How to contact
  the author" (its addresses are out of date and there are no newer
  ones). The Help is the original's own screen (NOTES-Sammy.md, "The
  help") without its "Why Register?" page, with keys added. Gamepad in play: the
  buttons as set, the left stick moves, the right stick aims (over
  Sammy's whole screen), Start the menu.
- **Sammy: Continue and rewind** (rules 4, 5; 2026-11-19): as
  Quagmire's (save.rs, timeline.rs), in `Ouro Quagmire/continue-sammy/`.
  Sammy's screen keeps more between frames than Quagmire's, so a save
  and a snapshot hold every picture the game draws into and reads back:
  the offscreen, the window, the three save buffers (items, the lock's
  wall, the trap doors), the eight backgrounds saved under enemies, the
  sheets the game drew into (the hopper's eyes: `sheet<id>.png`), and in
  `screen.json` the background pattern, the level's serial and the name
  box. Not kept: the window without sprites and the sprites' places of
  the frame before (after a restore the first picture is the window
  itself). Menu: Continue (no game under way, one saved), Timeline (in a
  game); the library offers Continue with the saved moment. The
  previews of a saved or kept window (the library's, the timeline's)
  draw the status bar's texts in, made from the saved game
  (`timeline::Kept::texts`), for both games. Tested: a
  game stopped in levels 3, 7, 12 and 21, kept through the timeline's
  files and restored, plays on 400 frames exactly as the one that went
  on - state, sounds, window, offscreen, texts
  (`a_restored_game_plays_on_the_same`); every part of the screen comes
  back from PNG and JSON (`every_part_of_the_screen_is_kept`: planted
  omissions of buffers, saved backgrounds, sheets, the pattern caught;
  play alone does not reach them in 400 frames). Checked in the
  window: quit, Continue from the library, the timeline, rewinding.
- **Sammy's status bar by the ports' rules** (rules 1-3; as Quagmire's,
  decided 2026-11-19): at its left the level's number, its name (in up
  to two lines, smaller only if it does not fit) and its time; the name
  box the original draws at the top left is left out. For the room the
  energy and fuel boxes with their arrows (picture 129's x 70..224), the
  robot card and the deaths move 50 px right, into the space the
  original leaves before the projectiles (x 379); one robot card and "×"
  with the deaths in place of a card per life.
- **Sammy's blinking robot**: the original's blink mask comes from a
  pattern it never loads (BUGS.md); the port blinks through every other
  pixel.
- **Sammy's background patterns in their stored colours** (decided by
  the user 2026-11-17): the original dithers the 16-bit direct-colour
  patterns onto the 8-bit system palette; the port shows the colours the
  pattern holds (NOTES-Sammy.md, "A level in the port"). No option for
  the dithered look.
- **The crawler's middle frame** shown (BUGS.md): a core switch,
  `Game::fix_crawler`, on in the game, off in the differential tests;
  with `--debug` the options page has "Crawler Frames: Original | Fixed".
- **Sammy's ending without a password** (the Ouro ports' rule 2, no
  passwords): the ending's last line, "Password: " and a password, is not
  shown; its time stays (`Stamp::EndingText` 17, the frontend's choice).
- **Sammy's level password not typed in** (rule 2): a dome with the
  builder's byte (+2) types the level's password (CODE 3 0xa60, per
  level) letter by letter into the status bar's "PASSWORD:" box while
  the robot appears (CODE 3 0xd0e; NOTES-Sammy.md, "The drawing
  compared"). The port leaves the text out; the lights and the dome are
  drawn as the original's.
- **Sammy's witch dodge** (BUGS.md, "Sammy's witch dodge starts from her
  number"): a core switch, `Game::fix_witch_dodge`, on in the game, off
  in the differential tests; for fan levels (a witch at number 1 would
  turn every frame). No menu entry.
- **The crawler's holes 1 and others** (BUGS.md): hole 1 is the sheet's
  own hole, numbers outside 1-3 take hole 2; fixed in the core without a
  switch (no level of the original shows it; for fan levels).
- **Frames as files** (the Ouro ports' rule 8, decided 2026-11-13: a fan
  dataset must be easy to make by hand, one file per animation step, not
  sheets): the pack holds every frame as its own PNG, named by what it
  shows (`frames/robot/climb-2.png`), listed with its place in
  `frames.txt`; the game draws from the frames. Replacing a file
  replaces that picture; for now a frame must keep its size (higher
  resolutions and more animation steps: TODO.md).

- The red robot's shot no longer divides by zero with the robot 1-4 px
  ahead (the original crashes): the slope's limit, ±5 (BUGS.md). Not in
  the differential tests (the original cannot run that case).
- The witch's dodge test returns false where the original returns an
  unset register (BUGS.md).
- **Speed (Option+S) and frame rate** (the Ouro ports' rule 7): the
  picture runs at the display's rate (VSync); the game steps by its own
  clock, `ticks_per_frame` 60ths of a second. The original's fast step
  (ticks per frame 0, "as fast as the Mac can") gets two game speeds, 60
  and 120 frames a second: Option+S goes 30 → 15 → 60 → 120 → 30 (decided
  by the user 2026-11-12), shown for 1.5 s as "SPEED: 100%" / 50% / 200%
  / 400%. The core keeps the original's cycle 2 → 4 → 0 → 2; the frontend
  (`speed.rs`) turns its first step out of 0 into the 400% step. Between
  game frames the sprites are drawn between where they were and where
  they are (`Sprite::id`: robot 0, mover 10 + k, enemy 20 + i,
  projectile 30), over the window without this frame's sprites
  (`Screen::between`); a sprite new in the frame, jumping more than
  32 px or changing its size is drawn where it is (spikes grow upwards
  from the floor: moved as a whole between frames they rose off it;
  test `growing_spikes_stay_on_the_floor`). This shows the picture up to one game
  frame late (33 ms at 100%). With the original's pictures the gain is
  small; fan datasets with more animation steps will show it. Checked in
  the running window: 300 pictures and 153 game frames in about 5 s.
- Sound starts with the picture (a 256-frame device buffer).
- **Fonts** (decided by the user 2026-11-12): the original draws its texts
  in the Mac's bitmap fonts Chicago and New York. The port uses fonts of
  those names when the system has them (macOS has Apple's outline New
  York, hidden as ".New York"; Chicago only if the user installed one,
  e.g. ChicagoFLF), else a look-alike that comes with the system
  (Chicago: Lucida Grande / Tahoma / Verdana / DejaVu Sans, bold; New
  York: Times / Times New Roman / Liberation Serif / DejaVu Serif). Text
  is drawn at the window's resolution over the picture (`text.rs`), so
  it is not pixel-equal to the original.
- **Deaths instead of lives** (the Ouro ports' rules, `../CLAUDE.md`):
  with `Game::count_deaths` (the frontend sets it; the differential
  tests run without) a lost life is counted in `Game::deaths` and costs
  nothing - no game over. The status bar shows one robot card, "×"
  (Chicago 16: New York's is a hairline) and the count (New York 18),
  yellow, at x 186 / 200.
- **No passwords**: where the original shows "PASSWORD:" and the
  password, the status bar shows in four rows 10 px apart (baselines 306
  ..336, Chicago 10, yellow) "Level n", the level's name in one or two
  rows - broken between words first, made smaller only if it still does
  not fit 64 px -, and its time (`Game::level_frames` / 30, m:ss; from
  entering the level, deaths do not reset it). The passwords are not
  made or kept; Password Continue will be the level selection.
- **Main menu** (`menu.rs`) instead of the Mac menu bar: the ports'
  shared screens (ouro-ui's `menu`, `levels`, `keys`; since 2026-11-19,
  as Sammy's) in Quagmire's look: since 2026-11-27 the materials of its
  title's logo (`style.rs`: boxes the blue plate behind the letters, lit
  from the top left with a copper rivet in each corner; the chosen line
  and button steel, the grey `ppat` 202; text light steel; headings in
  steel letters as on the website - the texture lit from above, with a
  dark shadow (`text.rs` `Fill::Steel`); before, the status bar's yellow
  on black): Resume (while a game
  waits behind it, darkened, with its texts; Escape in play opens the
  menu), New Game, Levels (a list of the 50 levels by number and name;
  Return or a click starts one - in place of Password Continue), Set
  Controls (below), Help (the original's PICT 180, 151, 181, 182, a key or
  click for the next page), Sound, Quit. Keys and mouse; Command-Q / -S
  / -A as in the original (Abort Game goes to the menu). Left out: Print
  Registration Form. Over the title the box sits under the rail (y 236
  on; the rows get lower to fit, 14 px), so the credits sign passes
  above it; over the game the rows are 20 px. The level selection and
  the keys page show the title darkened behind them.
- **Credits sign** (`credits.rs`; "Title screen credits" above): as the
  original, a tick every 60th of a second while the title's main page is
  shown, drawn between ticks for smooth movement. The two shareware
  signs ("BE HONEST! PAY SHAREWARE!", "ONLY $10 Registration! Type
  Command/P to Register!") are left out: the port plays as registered
  and has no Command-P (`Credits::shareware`, on in the test). The texts
  are drawn into the sign at the picture's resolution (smoothed) in the
  port's fonts (Times, Geneva, Courier or look-alikes), as the original
  drew them into the sign's offscreen. Checked against Unicorn (test
  `credits_as_the_original`, 2600 ticks, every sign from its side: the
  signs made, their texts and places, the counters and the rect per
  tick); 4 of 5 planted bugs caught, the fifth (`timer > 60` in the end
  test) is equivalent: a sign from the right is past -10 only after
  about 250 ticks, one from the left never. Not compared: the pixels
  (board, robot, text, the sprite pass).
- **Level selection and records** (decided by the user 2026-11-12): a
  level is done when the robot leaves it through a teleporter to a
  higher level (`Run::done`; level 50's exit leads to "51"); a run's time
  is from entering the level to that (`Game::level_frames`, 30 a
  second), deaths do not reset it - the robot comes back at the
  teleporter it came out of, with the level as it was left, so the level
  does not start again (the rule for every port, 2026-12-17: the time
  restarts only where the whole level does) - and are counted per run
  (`Game::level_deaths`); going back and coming in again starts a new
  run. The core reports each level left (`Game::run`); the frontend
  keeps per level the first, best (fewest frames, then deaths) and latest
  done run with its deaths (`records.rs`, `Ouro Quagmire/records.json`);
  runs with a cheat are not recorded. The level list marks done levels
  with a tick and shows for the chosen one its start view (the window
  after the level's first frame, seed 1, with the status bar's texts)
  and the three times; a name too long for the list is drawn smaller.
  The story sequences stand between the levels with a play mark.
- **Rewind** (`timeline.rs`): every 150 frames of play (5 seconds at
  the original's speed, `Game::frames`) a snapshot: the `Game` (without
  the scripts) and the screen's pictures as PNG (`timeline::Kept`:
  Quagmire's two, Sammy's more, see "Sammy: Continue and rewind") - the
  window as its XOR with the offscreen, a picture unchanged since the
  last snapshot shared; at most 720 (an hour),
  the oldest give up their data first. Each snapshot knows the one it
  follows; playing on from an earlier one makes a fork. Backspace in play
  (or Timeline in the menu while a game waits) shows the timeline
  (ouro-framework's `ouro_ui::timeline` since 2026-11-19, in the game's
  look): the
  chosen snapshot's picture at half size with level, play time, clock
  time and deaths; under it the tree, a lane per branch (a snapshot's
  first follower goes on in its lane), 8 px per snapshot, the chosen one
  framed, the one the game goes on from white. ← → along the time, ↑ ↓
  to the branch above / below at about the same time, Return plays on
  from there, Escape / Backspace back. The tree is saved with
  Continue's state (`continue/timeline/`: per snapshot `n<k>.json`
  with its parent, time, game, the screen's rest and its pictures'
  numbers, a `p<id>.png` per picture, then `index.json`; a timeline in
  the format before 2026-11-19 (`w<k>.png`, `o<id>.png`) is not read:
  Continue starts with an empty one; snapshots never change,
  so each save writes only the new ones) and loaded with it; New Game
  and a level from the selection start a new tree (the next save
  replaces the old one). Tested: forks, lanes, the keys, an exact restore, saving and loading
  (`forks_and_restores`); checked in the running window (OURO_KEYS /
  OURO_SHOT, a test aid in `main.rs`).
  Pictures are kept at the scale they were drawn at (high-res packs,
  2026-12-11): a PNG at scale 2 is twice the original's size. The
  window's width over the original's (512 Quagmire, 640 Sammy) tells
  the scale on loading (1, 2 or 4, else the save is not read; every
  picture's size must go by it). A game kept at another scale than the
  packs give now is converted: enlarged pixel for pixel, or made smaller
  by each block's mean (`timeline::at_scale`); a game of the original's
  pictures comes back exactly either way. Tested: kept at 1, 2, 4 and
  loaded at another, then played on, against the game at scale 1
  enlarged (`kept_at_one_scale_and_loaded_at_another`, Sammy's
  `a_restored_game_plays_on_the_same`).
- **Drawing time at a scale** (2026-12-11, `speed` tests, release, this
  Mac): a picture at scale k has k² times the pixels, so whole-picture
  copies were cut: the sprite pass draws each group into a buffer kept
  between frames and brings only the group's rect up to date (blits go
  pixel by pixel, so nothing outside it is read); pictures drawn each
  frame (`between_into`, the bare window) reuse their memory
  (`Canvas::clone_from` by hand: the derived one allocates); the
  texture is filled row by row (10× faster); Sammy's status bar, its
  picture stretched by a column, is stretched once on loading
  (`Assets::wide_bar`), not twice a frame. A game frame / a picture
  shown (between and into the texture), before → after:

  | | scale 1 | scale 2 | scale 4 |
  |---|---|---|---|
  | Quagmire frame | 0.11 → 0.06 ms | 1.05 → 0.25 ms | 4.4 → 1.1 ms |
  | Quagmire picture | 0.12 → 0.02 ms | 0.58 → 0.10 ms | 2.8 → 0.57 ms |
  | Sammy frame | 0.41 → 0.11 ms | 1.64 → 0.45 ms | 6.8 → 1.9 ms |
  | Sammy picture | 0.06 ms | 0.29 ms | 1.4 ms |

  (Quagmire's picture before: `between` plus the pixel-by-pixel texture
  copy, measured apart; Sammy's picture after only.) At scale 4 and
  120 Hz a picture's 1.4 ms of 8.3 ms is mostly memory bandwidth (the
  window copied, 14 MB); not cut further.
- **The test aid's shot** (`main.rs`, `Sys::step`; 2026-11-19): runs
  with OURO_KEYS sometimes seemed to lose keys - the same keys gave the
  menu in one run, the help in the next. Checked one guess at a time:
  the keys are lost (no: a trace of every KeyDown showed each one in its
  pass, the page changed, no mouse events in between); the shot is not
  what was drawn (yes: the help was drawn from pass 33 on, the shot at
  pass 200 showed the title's first frame - SDL's `read_pixels` after a
  present gave an old frame). The shot is now the port's own last
  picture with its texts (`present` keeps it while a shot is asked for),
  written at twice its size; three runs of the same keys give the same
  file. Not in the shot: the PAUSED overlay (drawn by the renderer).
- **Continue** (`save.rs`): quitting the program (window closed, Quit,
  Command-Q) or leaving the game (Abort Game) saves the exact state in
  SDL's pref folder (`Ouro Quagmire/continue/`): the core's `Game` as
  JSON (serde; the level scripts are left out and taken from the pack)
  and the offscreen and window pictures as PNG. The main menu then shows
  "Continue" first (when no game waits behind it); winning the game
  removes the save. Tested: a state through JSON plays on frame for
  frame the same as the one it was saved from (600 frames of level 34,
  random numbers included; a lost RNG is caught). Not kept: the
  frontend's choice between the 60 and 120 fps fast steps.
- **Saves across versions** (`save.rs`, 2026-11-19): an update keeps
  Continue, the timeline and the records. `game.json` and each snapshot
  hold the format they were written in (`{"format": 1, "game": ...}`; a
  save without it is format 0, the same shape); an older format is
  brought up step by step (`save::upgrade`) before it is read, a field
  added to the core's state takes `#[serde(default)]`. Guarded by tests:
  `the_saved_state_keeps_its_shape` traces every saved type field by
  field (serde-reflection, the core's state, the records, Sammy's screen
  rest, the timeline's index) against `crates/quagmire/save-format.json`
  and fails on any change - written anew with `OURO_BLESS=1` when the
  change keeps older saves readable, else `FORMAT` is raised with a step;
  `older_saves_still_load` reads the kept samples of every format
  (`crates/quagmire/saves/format-N-*.json`: a new game of each title,
  no level data). Nothing is lost silently: a save this version cannot
  read (from a newer version, damaged) is moved to `continue.unreadable/`
  (`continue-sammy.unreadable/`) before a new one is written, unreadable
  records to `records.json.unreadable`. The timeline's index reads
  without `next_id` (after the highest picture). Tested: the paths above
  in unit tests, and live: a format-0 save continued and saved again as
  format 1, a format-99 save kept aside, broken records kept. Not
  covered by the shape test: what a field means (a change of meaning
  with the same type needs the format raised by hand).
- **No name box**: the original's "Level n  name" box at the top left
  (seg2:0x428, see "The name box") is left out (decided by the user
  2026-11-12) - the status bar names the level.
- **Options** (rule 9, 2026-11-20): one page for both games (ouro-ui's
  `options`), from the main menu: Sound (the original's Game → Sound,
  now kept between runs), Scaling (whole multiples, sharp, the default;
  as large as the window allows; or the original size, one picture
  pixel one point of the screen in the middle - SDL's logical size is
  then the window's and the picture a viewport, set each pass by
  `present`), Full Screen, Set Controls...,
  Defaults (all but the keys), Back; with `--debug` also the platform
  edges and the crawler's frames. Saved at once in `settings.txt`
  (`sound = on`, `scaling = whole | fill | original`, `fullscreen = off`); the game
  library takes the same scaling and full screen.
- **Set Controls** (decided by the user 2026-11-12, a rule for all Ouro
  ports): not the original's keys dialog (see "Set Controls") but a page
  of the options page like S.C.Out's keys page: the six actions (in the
  dialog's order, UP above DOWN/DUCK) with their keys and pad buttons,
  Defaults, Back (ouro-ui's keys page, one setting with Sammy's);
  Return on a row, then any key (not Escape, Backspace, Command / Ctrl,
  Option: the menu, the timeline, the shortcuts and the cheats); a key
  another action has is swapped. Saved at once in SDL's pref folder
  (`Ouro Quagmire/settings.txt`, `left = A` lines as S.C.Out's). Defaults
  are the original's A D S W, Space, Q, by position. The core keeps the
  original's six keys (`Game::keys`); the frontend (`keys::play_keymap`)
  sets an action's original key code while its bound key is held and
  clears the bound keys' own codes, so arrows, the number row, anything
  works, and a key without a character (an arrow) does not repeat the
  action before it. With Command held the keys pass as pressed (the menu
  shortcuts); with Option the cheats' keys (M, T, G, S, the arrows) stay.
  Tested: the mapping and a remapped key walking as the original's
  (`keys.rs`, two planted bugs caught), the page (`menu.rs`). Not
  tested in the running window with a held key (the test aid only sends
  key events).
- **Fades** (fade.rs): the original's palette fades as brightness over
  the picture and its texts, a step a 60th of a second (see "Fades"):
  teleporting fades out from the level left in 30 steps and into the new
  one in 40, the game waiting; every game started from the menu (New
  Game, a level, Continue) fades out from the menu in 40 and in with 40,
  as New Game did from the title. The game over sequence is not needed
  (no game over under the Ouro rules). Checked in the running window
  (the start's fade); the teleport's fade not shown there (the test aid
  cannot hold a key), its trigger (`Stamp::Level` in a frame) is the
  one the renderer uses.
- **Aiming** (`aim_mouse` in main.rs): the original's 17 aim bands span
  the 480-line screen (seg5:0x5e7a), the window from line 68: the top
  and the lowest bands needed the pointer above or below the window.
  The port maps the picture's height onto the screen's (v = y · 480 /
  364 - 68), so every aim is inside the window; the bands keep their
  order and relative size.
- **Story sequences** (`movie.rs`; NOTES.md "Story sequences"): played
  after New Game (the intro, then the game fades in from black), after
  levels 10/11, 20, 30, 40 (`Game::movie`; then the teleport's fade into
  the next level) and 50 (the ending, then the menu), not after a cheat
  (as the original). **Unlocking** (decided 2026-11-13): a movie after a
  level plays, and can be watched again, only when the ten levels it
  follows are done (level records: l10 levels 1-10, l20 11-20, l30
  21-30, l40 31-40, the ending 41-50; the intro always); the run is
  recorded before the check, so finishing the tenth unlocks and plays it.
  The level selection lists the movies at their places (the intro before
  level 1, one after every tenth level) with a still (the wait with the
  most actors on screen) and plays them on Return; a locked one shows
  "Locked" and which levels unlock it. This replaces the original's
  Review Movies (it asks for a password and plays the intro and the
  movies up to its level, never the ending; see "Story sequences"); the
  main menu has no such entry (decided 2026-11-13). The engine's events are carried out
  on three pictures (offscreen, buffer, window) as QuickDraw would; the
  captions are texts over the window in their fonts (Helvetica, Times,
  New York, Geneva; look-alikes where missing) and colours, gone when
  drawn again in black or drawn over; the fades as brightness, a step a
  60th of a second; the waits by the clock (60 ticks a second, not the
  game's speed). Skipping: the original takes the mouse button; the port
  also any key and any pad button. A skip goes to the movie's last fade
  out (seg4:0x5c80): after a skip the original draws nothing more. Checked
  in the running window: the intro from the (since removed) Review Movies
  entry (its scene, actors and captions), New Game with the intro skipped by a key (level 1 follows).
  Not seen in the window: a movie after a level (the test aid cannot play
  to level 10); the trigger is the core's `Game::movie`.
  **Compared with the emulator** (2026-11-13, the user's screen
  recordings of the intro in Basilisk II and in the port): the timing
  matches (every caption within 0.1 s of the original's, from "YEAR:
  2042" to the last line). Two port bugs found and fixed:
  - Mr. Z was missing in the intro and the ending: his frames are 23-27
    px wide, but his moves change his rect's width by other amounts, so
    127 of his CopyMasks (intro; 67 in the ending, none in l10-l40) go
    into a rect of another size than the source (e.g. 27 px into 25).
    QuickDraw stretches the source to it; the port's `Canvas::blit` drew
    nothing then. It stretches now (each destination pixel from source
    `left + x * sw / dw`; QuickDraw's exact choice of columns not
    checked; test `blit_stretches`).
  - A game started outside a frame (New Game after the intro or without
    it, a level from the selection) faded in a black picture with only
    the status bar's texts, and the level appeared at once when the fade
    was over: the level was drawn by the first frame, which waits for the
    fade. Now `Screen::started` draws the level and the status bar when
    the game starts, as the original does before its fade in
    (seg2:0x1222); test `a_started_game_shows_its_level`.
  Not comparable in that recording: the fonts - the emulator's System
  7.5 disk (`ouro-tools/systems/system75-sound.dsk`) has an empty Fonts
  folder, so New York, Helvetica and Times fall back to the scaled
  bitmaps of the System file (the captions there look like Geneva); and
  the fades - the recording shows none (the movie cuts to the level), the
  port fades as the code does (30 steps out, 40 in).
- **The mouse belongs to the game while it runs** (asked for
  2026-11-27): the mouse aims and its button throws, and with the window
  not filling the screen a click beside it switched to another program.
  `Sys::grab_mouse` puts SDL in relative mode: the cursor hidden (Quagmire's
  original hides it from the start: `HideCursor` in its init), kept in the window, every click the
  game's; the position SDL keeps (constrained to the window) still aims,
  moving at the system cursor's speed (`SDL_MOUSE_RELATIVE_SYSTEM_SCALE`).
  A plain window grab was tried first: clicks beside the picture were
  lost. Let go in the menus, a pause, the library and when the window
  loses focus.
- **Sammy reaches items a little further** (BUGS.md "Sammy reaches an
  item only with the middle of its wheel"; asked for 2026-11-27): the
  special key's strip for items 10 pixels wide instead of 2
  (`Game::easy_pickup`, `PICKUP_REACH` 4; on in the game, off in the
  differential tests). The locks' buttons and the rest keep the
  original's strip.
- **Sammy's notes wait for a new click** (BUGS.md): the original's
  `Button` also takes a button still held from throwing; the port waits
  for a new click, and a key or a pad's button go on too.
- **Platform edges** (option, BUGS.md "A white line on the right end
  of red platforms"; decided 2026-11-10): the extract tool writes sheet
  133 twice, as the original draws it (its region leaves out row 9,
  columns 0-27: white) and as `sheets/133-fixed.png` with that row
  drawn without the region (`pict::render_with`; exactly those 28
  pixels differ, yellow like the rest of the edge), and as
  `sheets/133-full.png` drawn wholly without the region (also row 17,
  columns 0-57, the middles' edge, and the item's pixels at rows 18-19
  and 27-28, columns 109-112). Full Fixed is the default
  (decided 2026-11-13). With `--debug` the options page has "Platform Edges: Original / Fixed /
  Full Fixed" to compare; it picks the sheet (`Assets::set_edge`; saved
  as `debug_platform_edge` only when not the default; the old
  `platform_edge` key, written as `original` while that was the
  default, is ignored)
  and redraws the platforms of the level under way (`Screen::
  refresh_edge`: only the pixels the options change, from the level
  drawn anew, so what the game drew since stays). Tested in level 1
  (`platform_edge_option`: Fixed 56 pixels white → yellow, Full those
  and the middles' edge, nothing else; Original again restores all).
  The screenshot aid takes `--edge original|fixed|full`. The main menu moves up when
  its rows would not fit (9 with a game under way).
- **Gamepad** (`pad.rs`; the Ouro ports' rule 10, decided for Quagmire
  2026-11-12; the original has none): any SDL gamepad, several at once
  (their inputs combined). Each of the six actions and throwing (the
  mouse button's part) has a pad input - a button, or a trigger past
  half way -, set on the keys page in a second column (Return on a row,
  then a key or a pad button; throwing takes only a pad button; Start,
  Back and Guide cannot be taken; Start cancels; a button in use is
  swapped), saved as `pad_left = dpleft` ... `pad_throw = righttrigger`
  (SDL's mapping names). Defaults: the D-pad for the directions, A jump,
  B special, the right trigger throws. The left stick (past half) walks
  and climbs as well, whatever the bindings. The right stick aims in
  place of the mouse: tilted up or down it moves the aim line (the
  screen lines -68..411 of `aim_mouse`, all 17 bands) by up to 600 lines
  a second, from where the mouse had it; let go, the aim stays; the
  mouse takes over again when it moves. Start opens the menu (Escape),
  Back the timeline (Backspace); in the menus and the timeline the D-pad
  or the left stick are the arrows, A Return, B and Start Escape. The
  pad's held actions go through `keys::play_keymap` like held keys.
  Tested: the names, the swap, the aim's speed, dead zone and ends, the
  left stick's directions, binding on the keys page (unit tests). Not
  tested with a real gamepad (none was connected); the page checked in
  the running window.
