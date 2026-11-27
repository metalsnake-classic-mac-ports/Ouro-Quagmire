# Bugs of the original

Every bug or oddity of the original: where, intent, effect, and what the
port does (kept / fixed / option) and why.

## Candidates (to be confirmed)

- **`snd ` 417 "LevelClear" is empty** (0 sample frames) - and never
  played: no code uses its id (nor those of 399 "Quagmire" and 404
  "Throw", NOTES.md "Sounds"), so the silence never shows. Port: nothing
  to do.

- **Only two extra lives for score.** The help (PICT 181) says "Score
  10,000 points for an extra life!", but seg2:0x17c8 gives a life only
  when the score passes 10 000 and when it passes 20 000, never again.
  Maybe meant, maybe not; to see in play (score 30 000 is reachable with
  items of kind 8). Port: keep; an option "a life every 10 000" can be
  proposed.
- **Item kind 5 does nothing** (seg2:0x4a76 has no case for it). It
  has its own small picture; one level places it (levels.txt). Port:
  kept.
- **Item kind 10 (score / 2) is never placed** - no level script uses
  it. Port: kept (dead code in the original).

- **A key without a character repeats the key before it.** seg5:0x619e
  leaves its result unchanged for key codes it does not know (modifiers,
  function keys, the number row except - and =): holding Shift with D
  runs the right action twice in one frame. Port: kept (it changes
  nothing most of the time: the actions check their own key again).
- **An uninitialised key** (seg5:0x64ac): when no key is kept from state
  13, the original runs the actions for whatever character a stack word
  holds from earlier calls. The actions check their key again, so at
  most a held key acts twice. Port: fixed - no key then (a garbage
  read).
- **`*` and `+` on the wrong key codes** in seg5:0x619e (0x42 / 0x46
  instead of the keypad's 0x43 / 0x45). Harmless: the keys dialog does
  not offer them. Port: kept.
- **Lives reset when the shown count is negative** (seg2:0x15e6): if
  the shown lives `-0xd06` are below 0 (other than -1 with 3 lives),
  lives and shown lives become 0. Lives are never negative in play, so
  it does not show. Port: kept.
- **A life card to a stale rect** (seg2:0x15e6): after seg1:0x56f0
  sets the shown lives to -1, the drawing loop counts up from -1 and
  draws a card for slot 0 too; seg2:0x1560 sets no rect for 0, so the
  card goes to whatever `-0xe7e` holds (the last SectRect's result) -
  in the window over the level, if that rect is not empty. Not seen.
  Port: fixed (a garbage read) - no card for slot 0.
- **A dead check for energy -100** (seg2:0x16b8): the energy is not
  clamped to 0 when it is -100, but nothing ever sets the energy to
  -100 (only the shown energy). Port: kept.
- **Up at a ladder's top moves the robot** (seg2:0x3b4c with keep):
  standing on the upper platform at a ladder, up snaps the robot's x to
  the ladder although it cannot climb (its bottom is not below the
  top), and the snap is not undone. Only in state 0, so only with no
  projectiles left (otherwise the robot aims). Not seen yet. Port:
  kept.
- **The robot's own projectile kills it** (seg3:0x106c): more than 10
  frames after the throw, a projectile meeting the robot sets the
  energy to 0. Probably meant (a thrown rock falling back). Port: kept.
- **Projectile kinds never change**: every slot is set to kind 1 (new
  game, a lost life: seg2:0x148c) and nothing else writes them, so the
  second picture (kind 2) and the stale scratch rect `-0xe7e` for other
  kinds (seg2:0x18ae) never occur. Port: kept (dead code).
- **Option+T refills only once** (seg5:0x65d6): it acts only while the
  "cheated" flag `-0xd9e` is clear and sets it; every other Option cheat
  sets it too, and only New Game or Password Continue clears it. So one
  refill per game, none after any other cheat. Maybe meant (one free
  refill), maybe not. Port: kept.
- **The arrow keys with Option move the robot** 2 px a step anywhere
  (a debug cheat, marks the game "cheated": no movies after levels
  10-40). Port: kept, as a cheat.

- **Walls push by facing, not by side** (seg2:0x78c2): a robot
  overlapping a wall is moved to the wall's left edge when it faces
  right and to its right edge when it faces left - whichever side it is
  on. Moving, the robot always faces where it goes, so it is stopped
  correctly; one overlapping a wall while facing away (not seen) would
  be put through it. Port: kept.
- **A roll starts 2 px into a wall**: the push-out skips the first
  frames of a roll (state 5, sub-state ≤ 5), so a roll started at a
  wall draws the robot 2 px inside it until sub-state 6 pushes it back
  (wall_restart_l13). Port: kept.

- **The witch's dodge test reads an unset register** (seg3:0x2af0): its
  result d6 is set only when not throwing (false) or when a dodge
  condition holds (true); with a projectile in flight up to 8 frames old,
  or one that does not come at her, it returns d6 as the callers left it
  (in the original the main program's register; nonzero would make every
  witch turn every frame while such a projectile flies). Port: **fixed**
  (a garbage read): false. The frame runner sets d6 = 0 before
  seg3:0x40ba to compare that path; no recorded scenario changed.
- **The red robot divides by zero** (seg1:0x65d6, 0x66dc): firing, its
  shot's slope is (robot top + 14 - its top) div (dx div 5); with the
  robot ahead by 1-4 px (and |dy| < dx) the divisor is 0 and the 68k
  traps (a system error: the game crashes). Port: **fixed** (a crash):
  the limit is taken - ±5 by the sign of dy, 0 for dy = 0.
- **A falling bat hit again pays every frame** (seg3:0x2eec, 0xede): a
  hit bat falls with +6 = 500; seg3:0xede does not leave falling bats out,
  so a second projectile sets its sub-state to 500 again, and the bat's
  routine then adds 1500 points, sets the sub-state to +6 (500) - and
  next frame sees 500 again: 1500 points every frame until the bat has
  fallen out of the window (about 50 000 from the ceiling, with an extra
  life at 10 000). Seen in the Unicorn run (bat_hit_twice_l34, the state
  set by the script). Probably not meant. Port: **kept as in the
  original** (decided 2026-11-11).
- **Spikes reset by a projectile hit that never comes** (seg3:0x1530):
  the spikes' routine turns sub-state 500 (what seg3:0xede sets for an
  enemy hit by a projectile) into 1, but seg3:0xede leaves spikes out, so
  projectiles fly through them. Port: kept (dead code).

- **Sammy's knight divides by zero** (Sammy CODE 6 0x2d2, 0x620, kind
  19): flying level (23 / 43), the lance goes down once |its right - the
  target's x| / |its top - the target's y| is 5 or less - a `divs` by the
  second distance as it is. With the lance's top level with the target
  (the robot's top + 10 when thrown) it is 0: a divide-by-zero exception,
  a system error. Not seen (the lance starts 10 px below the knight's
  top and rises). Port: **fixed** outright (a crash): a distance of 0
  counts as a slope above 5, the lance flies on level.
- **Sammy's blink mask from a pattern never loaded** (Sammy CODE 2
  0x2c50): the mask the invincible robot is drawn through is its mask
  where a pattern is set; the pattern comes from `GetIndPattern(pat, 0,
  9)` (CODE 1 0x28d6), which leaves `pat` alone for index 0 - so it is
  whatever the stack held. The look of the blinking may differ from run
  to run. Port: every other pixel.
- **Sammy's knight's lance slows only to the left** (Sammy CODE 6
  0x66e, kind 19): going down to the left (24), the lance is put back 3 px
  every frame while the knight has been hit (+6 above 0), so it moves 2
  px a frame instead of 5 and stays in that state; going down to the
  right (44, 0x44c) has no such test and flies on at 5 px. Flying level
  (23 / 43) both sides turn to the arc alike. Probably a test copied to
  one side only. Seen in `hit_knight_lance_l96`. Port: kept.
- **Sammy's launch looks past the fifth projectile record** (Sammy CODE
  2 0x755a): the first free record is searched without a bound, so with
  all five in flight a sixth would be written over the level's table at
  `-0x1678`. Not reachable: with all five in flight the button makes the
  first one explode (CODE 2 0x7a24), and it is gone after 4 frames, before
  the throw ends after 6. Port: stops at the fifth (no write).
- **Sammy's projectile warp with another arrival** (Sammy CODE 5 0x66e8):
  the teleporter it takes the robot to is chosen for arrivals 1, 2 and 3
  only; for any other the register keeps what the main loop left in it.
  Every level's arrival is 1, 2 or 3 (levels.txt). Port: nothing happens
  then (the sound and the flag do).
- **Sammy's footing on a wire returns nothing** (Sammy CODE 2 0x6248):
  hanging on a wire (+5), the routine tests the hand against the wire's
  ends and jumps to its end without writing its result (nor the mode
  flag +6 a lost footing sets). Intent: lost when the hand is off the
  wire. Effect: the caller reads whatever its `subq.w #2, a7` left in the
  slot. In the roll and the stop (CODE 6 0x5bd8, 0x6728) that is the high
  byte of the animation call's first argument (a sub-state, so 0, not
  lost): the robot rolls one more frame and the next one tests the
  platform of the wire's number (seen: `hook_roll_end_l82`). The jump key
  (CODE 2 0x7030) while rolling on a wire reads an older leftover of the
  input routine - not reached, not known. Port: not lost (kept).

- **Sammy's note goes at once while the mouse button is held** (Sammy
  CODE 7 0x492c): the page waits with `Button` until the button *is* down,
  not for a new click. Intent: "Click the mouse to continue...". Effect:
  with the button still held from throwing, the page shows for a moment
  and is gone. Port: waits for a new click, a key or a pad's button
  (NOTES.md, "Port improvements").
- **Sammy reaches an item only with the middle of its wheel** (Sammy
  CODE 2 0x7122): the special key looks for items in the robot's rect 5
  pixels in from both sides - 2 of its 12 pixels wide (Quagmire's
  seg2:0x42ba takes the robot's whole width). Intent unclear (the same
  rect serves the locks' buttons above). Effect: Sammy has to stand very
  exactly at a bottle to take it. Port: the strip reaches 4 pixels further
  to either side (`Game::easy_pickup`; asked for 2026-11-27; the
  differential tests run without it).

## Oddities (seen)

- **Sammy's projectile after a hit is tested on without being in
  flight** (Sammy CODE 3 0x1b88): a hit frees the record and the ones
  after it move up; the loop over the enemies goes on with the record
  that moved in, without testing again whether it flies (that test comes
  once per record, before the enemies) - a free record's old rect can hit
  an enemy after the one just hit. The record that moved up is not moved
  that frame either (CODE 3 0x1eee moves the record before the gone one
  is dropped; seen in `shots_held_l1`: the second projectile keeps its
  place for a frame when the first ends its explosion). Port: **kept**.
- **Sammy's wizard ball sent back** (Sammy CODE 6 0x27a8): a projectile
  hitting the wizard's ball negates its speeds and sets the word +0x28 -
  the left of its target - to 5, while the ball's flight (CODE 6 0x2e8c)
  tests +0xc for 5 ("stop homing"). So the ball homes on at a target
  whose left is now x 5, toward the window's left edge. Maybe meant (send
  it away), maybe a wrong offset. Seen in `hit_wizard_l35`. Port:
  **kept**.
- **Sammy aims "straight up" at 2, not 1** (Sammy CODE 2 0x79fc): the
  speeds per aim are Quagmire's (dy = aim - 9, dx = 8 - |dy|) but for aim
  1 and 2 swapped: the topmost aim throws 1 px a frame forward, the next
  straight up. Seen in `warp_l1`. Port: **kept**.
- **Sammy's projectile slots 11-20 are empty** (Sammy CODE 3 0x140): the
  bonus sets 20 projectiles without filling the slots above 10, so those
  fly as kind 0 with the picture the second scratch rect holds at the
  launch (CODE 2 0x58ec sets it only for kinds 1 and 2). The flight sets
  the picture of every projectile in flight anyway, before it is drawn,
  so nothing shows. Port: **kept**.

- **Sammy's robot drifts to the middle by its bottom** (Sammy CODE 7
  0x3814, level 100's end): bringing the robot to (320, 300) it moves left
  while its left is above 320, else right while its *bottom* - not its
  left - is below 320. Below 320 at the bottom (always: it drifts to 300)
  it swings between 320 and 321 until its bottom reaches 300 on a frame
  its left is 320. Seen in the recorded ending. Port: **kept** (it only
  changes the frame the ending starts).

- **Sammy's witch dodge starts from her number** (Sammy CODE 3 0x3a2e):
  the result register d7 is not set before the loop over the five
  projectiles, so it starts as the caller left it - the witch's number i
  (CODE 3 0x3b48 keeps it in d7). The loop skips everything while d7 = 1,
  sets 0 for a projectile not in flight and 1 for one to dodge; the
  caller turns her only at 1, sound 403 tests the lowest bit. So a witch
  at number 1 would turn every frame, and with all five projectiles in
  flight and none to dodge a witch at an odd number plays 403 without
  turning. No level of the original puts a witch at 1. Port: **fixed**
  as a switch (2026-11-17, by the user's wish, for fan levels): with
  `Game::fix_witch_dodge` d7 starts at 0 (no dodge); on in the game, off
  in the differential tests, which keep the original's path (test
  `sammy_witch_dodge`). In the original's levels it changes only the
  sound 403 of a witch at an odd number while all five projectiles fly.

- **The crawler's middle frame** (seg3:0x3484, kind 6): the crawl cycle
  is meant as 20 → 21 → 22 → 21 → 20 (frames left/right 1, 2, 3, 2), but
  the routine turns sub-state 21 into 22 or 20 in the same pass that
  sets it, after the picture was chosen; so sub-state 21 never reaches
  the picture and the crawler alternates between its first and third
  frame (columns 0-7 and 18-25); the middle one (9-16) is never drawn.
  Seen in the original's recorded runs (no cut of columns 9-16 in
  thousands of crawler frames). Port: **fixed** (2026-11-13, by the
  user's wish; only the picture changes, not where the crawler is or
  what it does): the core switch `Game::fix_crawler` goes on from 21 only
  when the frame began with 21, so the crawler shows 1, 2, 3, 2, 1. On
  by default; the Debug submenu (`--debug`) has "Crawler Frames:
  Original" for comparing (saved as `debug_crawler = original`). The
  differential tests run the original's path (test `crawler_frames`).

- **The crawler's holes 1 and others** (seg3:0x3484, kind 6, sub-state
  1): the hole number (+10) picks the picture stamped into the
  background: 2 (17, 0, 30, 9) and 3 (31, 3, 37, 9) are holes, but 1 is
  cut at (0, 10, 8, 14) - the crawler's own first frame, not the 16 x 9
  hole at (0, 0) of the sheet, which nothing cuts - and any other number
  leaves the scratch rect as the last routine set it (a garbage picture,
  of whatever size). Never seen: every crawler of the levels has hole 2.
  Port: **fixed** outright (2026-11-13, by the user's wish; fan levels
  may use other numbers; no option, since the original's levels never
  show it and the differential tests do not reach it): hole 1 is the
  sheet's hole at (0, 0, 16, 9) (`frames/crawler/hole-1.png`), numbers
  outside 1-3 take hole 2 (test `crawler_holes`).

- **A white line on the right end of red platforms** (and on every
  platform's middle). PICT 133 (the platform set of levels 1-11) is a
  PackBitsRgn whose mask region leaves out row 9, columns 0-27 - the
  yellow top edge of the right end piece of type-1 platforms - and row
  17, columns 0-57 - the same edge of both middle pieces (and 7 pixels
  of an item, NOTES.md). DrawPicture draws only inside the region, so
  the offscreen copy of the sheet keeps white there, and the mask (PICT
  134) makes those pixels opaque: in levels 1-11 a platform's top edge is
  yellow on its left end and white from there on (yellow again on a
  type-0 right end). Probably an accident of how the picture was cut:
  the data under the region is yellow, and the other four sets (same
  layout) draw the edge in one colour. Seen in level 1's screenshot.
  Port: **fixed** (decided 2026-11-13: Full Fixed is the default), the
  other values kept in the Debug submenu (`--debug`) for comparing:
  Original (white), Fixed (only the right end's row 9 drawn, as known
  until 2026-11-13: yellow, white, yellow along a platform) and Full
  Fixed (every pixel the region leaves out drawn: the whole edge yellow,
  the item's 7 pixels blue). The pack holds the sheet as drawn
  (`sheets/133.png`), with row 9 drawn (`sheets/133-fixed.png`) and with
  everything drawn (`sheets/133-full.png`); the Debug submenu's
  "Platform Edges" steps through them, saved as `debug_platform_edge =
  original | fixed` only when not the default (the old `platform_edge`,
  which every settings file has as `original`, is ignored), and redraws the platforms of the level under way at once.
- **The keys dialog's arrow leaves black marks** (seg2:0x2b9e): moving to
  another action, the old arrow is drawn over in black through its mask
  instead of the picture being drawn again; at LEFT (7 pixels) and
  SPECIAL (24) the arrow covers the picture's blue frame, which then
  keeps black spots. Port: the dialog is not ported (a keys page
  instead).
- **A number-row digit chooses the keypad's** (seg2:0x1f5c works on the
  typed character): the keypad key is framed, and only it works in play.
  Also only 44 keys can be chosen at all (no arrows, no number row), and
  a key another action has is refused. Port: not kept - any key, by its
  own keys page.
