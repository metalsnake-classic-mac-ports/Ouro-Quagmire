A: Quagmire 1.0 (re/work/app) (329 routines, 132272 bytes); B: Sammy the Cyclebot 1.1 (re/work/sammy/app) (354 routines, 187270 bytes)

| status | routines | bytes of A |
|---|---|---|
| same | 139 | 14290 |
| same code, other globals/callees | 12 | 2682 |
| constants | 19 | 6392 |
| changed | 103 | 52268 |
| A only | 56 | 56640 |
| B only | 81 | (106520 bytes of B) |

| A | name | bytes | B | bytes | status | similarity | paired by | constants A→B |
|---|---|---|---|---|---|---|---|---|
| 1:0x0 |  | 72 | 1:0x0 | 72 | same | 1.0 | tokens |  |
| 1:0x48 | NOTES: seg1:0x48), routines end with movea.l (sp)+,a0; addq #n,sp; jmp (a0) | 62 | 1:0x48 | 62 | same | 1.0 | tokens |  |
| 1:0x86 |  | 22 | 1:0x86 | 22 | same | 1.0 | tokens |  |
| 1:0x9c | NOTES: LSP   2000  the THINK (formerly Lightspeed) Pascal runtime's settings, | 200 | 1:0x9c | 200 | same | 1.0 | tokens |  |
| 1:0x164 |  | 22 | 1:0x164 | 22 | same | 1.0 | tokens |  |
| 1:0x17a |  | 46 | 1:0x17a | 46 | same | 1.0 | tokens |  |
| 1:0x1a8 | quagmire-core/real.rs round_real | 6 | 1:0x1a8 | 6 | same | 1.0 | similar 1.00 |  |
| 1:0x1ae |  | 128 | 1:0x1ae | 128 | same code, other globals/callees | 1.0 | tokens |  |
| 1:0x22e |  | 68 | 1:0x22e | 68 | same code, other globals/callees | 1.0 | tokens |  |
| 1:0x272 |  | 78 | 1:0x272 | 78 | same | 1.0 | tokens |  |
| 1:0x2c0 |  | 176 | 1:0x2c0 | 176 | same | 1.0 | tokens |  |
| 1:0x370 |  | 230 | 1:0x370 | 230 | same | 1.0 | tokens |  |
| 1:0x456 |  | 86 | 1:0x456 | 86 | same | 1.0 | tokens |  |
| 1:0x4ac |  | 124 | 1:0x4ac | 124 | same | 1.0 | tokens |  |
| 1:0x528 |  | 188 | 1:0x528 | 188 | same | 1.0 | tokens |  |
| 1:0x5e4 |  | 234 | 1:0x5e4 | 234 | same | 1.0 | tokens |  |
| 1:0x6ce |  | 72 | 1:0x6ce | 72 | same | 1.0 | tokens |  |
| 1:0x716 |  | 26 | 1:0x716 | 26 | same | 1.0 | tokens |  |
| 1:0x730 |  | 140 | 1:0x730 | 140 | same | 1.0 | tokens |  |
| 1:0x7bc |  | 88 | 1:0x7bc | 88 | same | 1.0 | tokens |  |
| 1:0x814 |  | 106 | 1:0x814 | 106 | same | 1.0 | tokens |  |
| 1:0x87e |  | 198 | 1:0x87e | 198 | same | 1.0 | tokens |  |
| 1:0x944 |  | 380 | 1:0x944 | 380 | same | 1.0 | tokens |  |
| 1:0xac0 |  | 268 | 1:0xac0 | 268 | same | 1.0 | tokens |  |
| 1:0xbcc |  | 262 | 1:0xbcc | 262 | changed | 0.95 | similar 0.95 |  |
| 1:0xcd2 |  | 206 | 1:0xcd2 | 206 | same | 1.0 | tokens |  |
| 1:0xda0 |  | 226 | 1:0xda0 | 226 | same | 1.0 | tokens |  |
| 1:0xe82 | NOTES: seg1:0xe82); called from seg1, seg3 (12x) and seg5. | 42 | 1:0xe82 | 42 | same | 1.0 | tokens |  |
| 1:0xeac | NOTES: 32768 + 1, i.e. 1..n (long multiply seg1:0xeac, long divide | 64 | 1:0xeac | 64 | same | 1.0 | tokens |  |
| 1:0xeec | NOTES: 7 letters, copied by seg1:0xeec, drawn by seg2:0xfb8 in yellow, also | 42 | 1:0xeec | 42 | same | 1.0 | tokens |  |
| 1:0xf16 |  | 112 | 1:0xf16 | 112 | same | 1.0 | tokens |  |
| 1:0xf86 |  | 50 | - | - | A only | | | |
| 1:0xfb8 |  | 58 | 1:0x112e | 58 | same | 1.0 | tokens |  |
| 1:0xff2 |  | 36 | 1:0x1168 | 36 | same | 1.0 | tokens |  |
| 1:0x1016 |  | 128 | 1:0x1258 | 128 | same | 1.0 | tokens |  |
| 1:0x1096 |  | 30 | 1:0x1300 | 30 | same | 1.0 | tokens |  |
| 1:0x10b4 |  | 96 | 1:0x131e | 96 | same | 1.0 | tokens |  |
| 1:0x1114 |  | 108 | 1:0x137e | 108 | same | 1.0 | tokens |  |
| 1:0x1180 |  | 154 | 1:0x13ea | 154 | same | 1.0 | tokens |  |
| 1:0x121a |  | 72 | 1:0x1484 | 72 | same | 1.0 | tokens |  |
| 1:0x1262 |  | 320 | 1:0x14cc | 320 | changed | 0.96 | similar 0.96 |  |
| 1:0x13a2 | NOTES: LSP   2000  the THINK (formerly Lightspeed) Pascal runtime's settings, | 52 | 1:0x160c | 52 | same | 1.0 | tokens |  |
| 1:0x13d6 |  | 30 | 1:0x1640 | 30 | same | 1.0 | tokens |  |
| 1:0x13f4 |  | 104 | 1:0x165e | 104 | same | 1.0 | tokens |  |
| 1:0x145c |  | 36 | 1:0x16c6 | 36 | same | 1.0 | tokens |  |
| 1:0x1480 |  | 222 | 1:0x16ea | 222 | same | 1.0 | tokens |  |
| 1:0x155e |  | 446 | 1:0x17c8 | 446 | same | 1.0 | tokens |  |
| 1:0x171c |  | 204 | 1:0x1986 | 204 | same | 1.0 | tokens |  |
| 1:0x17e8 |  | 56 | 1:0x1a52 | 56 | same | 1.0 | tokens |  |
| 1:0x1820 |  | 46 | 1:0x1a8a | 46 | same | 1.0 | tokens |  |
| 1:0x184e |  | 100 | 1:0x1ab8 | 100 | changed | 0.92 | calls |  |
| 1:0x18b2 |  | 202 | 1:0x1b1c | 202 | same | 1.0 | tokens |  |
| 1:0x197c |  | 194 | 1:0x1be6 | 194 | changed | 0.97 | similar 0.97 |  |
| 1:0x1a3e |  | 60 | 1:0x1ca8 | 60 | same | 1.0 | tokens |  |
| 1:0x1a7a |  | 72 | 1:0x1ce4 | 72 | same | 1.0 | tokens |  |
| 1:0x1ac2 |  | 176 | 1:0x1d2c | 176 | changed | 0.96 | similar 0.96 |  |
| 1:0x1b72 |  | 74 | 1:0x1ddc | 74 | same | 1.0 | tokens |  |
| 1:0x1bbc |  | 420 | 1:0x1e26 | 420 | same | 1.0 | tokens |  |
| 1:0x1d60 |  | 48 | 1:0x1fca | 48 | same | 1.0 | tokens |  |
| 1:0x1d90 |  | 44 | 1:0x1ffa | 44 | same | 1.0 | tokens |  |
| 1:0x1dbc |  | 20 | 1:0x2026 | 20 | same | 1.0 | tokens |  |
| 1:0x1dd0 |  | 90 | 1:0x203a | 90 | same | 1.0 | tokens |  |
| 1:0x1e2a |  | 162 | 1:0x2094 | 162 | same | 1.0 | tokens |  |
| 1:0x1ecc |  | 84 | 1:0x2136 | 84 | same | 1.0 | tokens |  |
| 1:0x1f20 |  | 42 | 1:0x218a | 42 | same | 1.0 | tokens |  |
| 1:0x1f4a |  | 82 | 1:0x21b4 | 82 | same | 1.0 | tokens |  |
| 1:0x1f9c |  | 52 | 1:0x2206 | 52 | same | 1.0 | tokens |  |
| 1:0x1fd0 |  | 364 | 1:0x223a | 364 | same | 1.0 | tokens |  |
| 1:0x213c |  | 536 | 1:0x23a6 | 536 | same code, other globals/callees | 1.0 | tokens |  |
| 1:0x2354 |  | 38 | 1:0x25be | 38 | same | 1.0 | tokens |  |
| 1:0x237a | NOTES: 0x9F, via NGetTrapAddress at seg1:0x237a). | 20 | 1:0x25e4 | 20 | same | 1.0 | tokens |  |
| 1:0x238e |  | 10 | 1:0x25f8 | 10 | same | 1.0 | tokens |  |
| 1:0x2398 |  | 230 | 1:0x2602 | 230 | same | 1.0 | tokens |  |
| 1:0x247e |  | 64 | 1:0x26e8 | 64 | same | 1.0 | tokens |  |
| 1:0x24be |  | 30 | 1:0x2728 | 30 | same | 1.0 | tokens |  |
| 1:0x24dc |  | 2 | 1:0x2746 | 2 | same | 1.0 | similar 1.00 |  |
| 1:0x24de |  | 66 | 1:0x2748 | 66 | same | 1.0 | tokens |  |
| 1:0x2520 |  | 32 | 1:0x278a | 32 | same | 1.0 | tokens |  |
| 1:0x2540 |  | 62 | 1:0x27aa | 62 | same | 1.0 | tokens |  |
| 1:0x257e |  | 36 | 1:0x27e8 | 36 | same | 1.0 | tokens |  |
| 1:0x25a2 |  | 34 | 1:0x280c | 34 | same | 1.0 | tokens |  |
| 1:0x25c4 |  | 32 | 1:0x282e | 32 | same | 1.0 | tokens |  |
| 1:0x25e4 |  | 78 | 1:0x284e | 78 | same | 1.0 | tokens |  |
| 1:0x2632 |  | 40 | 1:0x289c | 40 | same | 1.0 | tokens |  |
| 1:0x265a | NOTES: at (426, 324) (baseline; seg1:0x265a = NumToString), the new one in | 18 | 1:0x28c4 | 18 | same | 1.0 | tokens |  |
| 1:0x266c | NOTES: InitSTVars, CreateDoubleBuffer, from seg1:0x266c) and Monitor Tool | 328 | 1:0x2914 | 328 | changed | 0.99 | similar 0.99 |  |
| 1:0x27b4 |  | 88 | 1:0x2a5c | 88 | same | 1.0 | tokens |  |
| 1:0x280c |  | 94 | 1:0x2ab4 | 94 | same | 1.0 | tokens |  |
| 1:0x286a | quagmire/audio.rs play | 460 | 1:0x2b12 | 372 | changed | 0.91 | similar 0.91 |  |
| 1:0x2a36 |  | 98 | 1:0x2cde | 98 | same | 1.0 | tokens |  |
| 1:0x2a98 |  | 98 | 1:0x2d40 | 98 | same | 1.0 | tokens |  |
| 1:0x2afa | NOTES: seg1:0x4a64  every sound loaded (LoadSound seg1:0x2afa for snd  398..4 | 346 | 1:0x2da2 | 346 | same | 1.0 | tokens |  |
| 1:0x2c54 |  | 128 | 1:0x2efc | 128 | same | 1.0 | tokens |  |
| 1:0x2cd4 |  | 250 | 1:0x2f7c | 250 | same | 1.0 | tokens |  |
| 1:0x2dce |  | 462 | 1:0x3076 | 462 | same code, other globals/callees | 1.0 | tokens |  |
| 1:0x2f9c |  | 224 | 1:0x3244 | 224 | same code, other globals/callees | 1.0 | tokens |  |
| 1:0x307c |  | 106 | 1:0x3324 | 106 | same code, other globals/callees | 1.0 | tokens |  |
| 1:0x30e6 | NOTES: seg1:0x30e6 OpenMonitorTool  screen depth 8 | 424 | 1:0x338e | 424 | same | 1.0 | tokens |  |
| 1:0x328e |  | 132 | 1:0x3536 | 136 | changed | 0.99 | similar 0.99 |  |
| 1:0x3312 |  | 46 | 1:0x35be | 50 | changed | 0.97 | similar 0.97 |  |
| 1:0x3340 |  | 154 | 1:0x35f0 | 154 | same | 1.0 | tokens |  |
| 1:0x33da |  | 574 | 1:0x368a | 562 | changed | 0.99 | similar 0.99 |  |
| 1:0x3618 |  | 512 | 1:0x38bc | 500 | changed | 0.99 | similar 0.99 |  |
| 1:0x3818 | NOTES: seg1:0x3818 puts clut 128 back into the table without SetEntries | 228 | 1:0x3ab0 | 220 | changed | 0.97 | calls |  |
| 1:0x38fc | NOTES: (seg1:0x38fc(steps, black)): every entry of the device's colour table | 430 | 1:0x3b8c | 418 | changed | 0.99 | calls |  |
| 1:0x3aaa | NOTES: (the screen stays black). In (seg1:0x3d26 black, seg1:0x3aaa(steps, | 424 | 1:0x3d2e | 412 | changed | 0.99 | calls |  |
| 1:0x3c52 |  | 212 | 1:0x3eca | 212 | same code, other globals/callees | 1.0 | tokens |  |
| 1:0x3d26 | NOTES: (the screen stays black). In (seg1:0x3d26 black, seg1:0x3aaa(steps, | 212 | 1:0x3f9e | 204 | changed | 0.98 | calls |  |
| 1:0x3dfa |  | 386 | 1:0x406a | 378 | changed | 0.99 | similar 0.99 |  |
| 1:0x3f7c |  | 148 | 1:0x41e4 | 148 | same | 1.0 | tokens |  |
| 1:0x4010 |  | 200 | 1:0x4278 | 200 | same | 1.0 | tokens |  |
| 1:0x40d8 |  | 88 | 1:0x4340 | 88 | same | 1.0 | tokens |  |
| 1:0x4130 |  | 166 | 1:0x4398 | 158 | changed | 0.97 | similar 0.97 |  |
| 1:0x41d6 |  | 210 | 1:0x4436 | 202 | changed | 0.97 | similar 0.97 |  |
| 1:0x42a8 |  | 310 | 1:0x4500 | 210 | changed | 0.79 | similar 0.79 |  |
| 1:0x43de |  | 102 | 1:0x46c0 | 102 | same | 1.0 | tokens |  |
| 1:0x4444 |  | 62 | 1:0x4726 | 62 | same code, other globals/callees | 1.0 | tokens |  |
| 1:0x4482 |  | 58 | 1:0x4764 | 58 | same code, other globals/callees | 1.0 | tokens |  |
| 1:0x44bc |  | 88 | 1:0x479e | 88 | same code, other globals/callees | 1.0 | tokens |  |
| 1:0x4514 |  | 152 | 1:0x47f6 | 140 | changed | 0.96 | similar 0.96 |  |
| 1:0x45ac |  | 224 | 1:0x4882 | 224 | same | 1.0 | tokens |  |
| 1:0x468c |  | 14 | 1:0x4962 | 14 | same | 1.0 | similar 1.00 |  |
| 1:0x469a |  | 14 | 1:0x4970 | 14 | same | 1.0 | similar 1.00 |  |
| 1:0x46a8 |  | 14 | 1:0x497e | 14 | same | 1.0 | similar 1.00 |  |
| 1:0x46b6 |  | 14 | 1:0x498c | 14 | same | 1.0 | similar 1.00 |  |
| 1:0x46c4 |  | 14 | 1:0x499a | 14 | same | 1.0 | similar 1.00 |  |
| 1:0x46d2 |  | 14 | 1:0x49a8 | 14 | same | 1.0 | similar 1.00 |  |
| 1:0x46e0 |  | 14 | 1:0x49b6 | 14 | same | 1.0 | similar 1.00 |  |
| 1:0x46ee |  | 14 | 1:0x49c4 | 14 | same | 1.0 | similar 1.00 |  |
| 1:0x46fc |  | 14 | 1:0x49d2 | 14 | same | 1.0 | similar 1.00 |  |
| 1:0x470a |  | 40 | 1:0x49e0 | 40 | same | 1.0 | tokens |  |
| 1:0x4732 |  | 70 | 1:0x4a08 | 70 | same | 1.0 | tokens |  |
| 1:0x4778 |  | 636 | 1:0x4a4e | 636 | same code, other globals/callees | 1.0 | tokens |  |
| 1:0x49f4 | NOTES: only if no channel plays a priority-3 sound now (seg1:0x49f4 asks the | 60 | 1:0x5346 | 60 | same | 1.0 | tokens |  |
| 1:0x4a30 | NOTES: Sound Tool's ChannelStatus); seg1:0x4a30 waits until both channels | 52 | 1:0x5382 | 52 | same | 1.0 | tokens |  |
| 1:0x4a64 | NOTES: seg1:0x4a64  every sound loaded (LoadSound seg1:0x2afa for snd  398..4 | 44 | 1:0x53b6 | 44 | constants | 1.0 | skeleton | #$ebae→#$d332, #$1ac→#$1ce |
| 1:0x4a90 | quagmire/audio.rs play | 62 | 1:0x53e2 | 62 | constants | 1.0 | skeleton | #$ebae→#$d332, #$ebae→#$d332 |
| 1:0x4ace | NOTES: (mask 138, -0xd70) and a mirrored copy (seg1:0x4ace(flip, from, | 206 | 1:0x5420 | 206 | same | 1.0 | tokens |  |
| 1:0x4b9c | quagmire-core/enemies.rs bomb | 128 | 1:0x54ee | 128 | same | 1.0 | tokens |  |
| 1:0x4c1c | NOTES: (kind 3: +6) = 500, the projectile gone (seg1:0x4c1c erases its | 54 | 1:0x556e | 54 | same | 1.0 | calls |  |
| 1:0x4c52 |  | 24 | 1:0x55a4 | 24 | same | 1.0 | similar 1.00 |  |
| 1:0x4c6a |  | 24 | 1:0x55bc | 24 | same | 1.0 | similar 1.00 |  |
| 1:0x4c82 |  | 20 | 1:0x55d4 | 20 | same | 1.0 | tokens |  |
| 1:0x4c96 | NOTES: seg2:0x32be  loading: the sprite sheets and masks into their offscreen | 100 | 1:0x55e8 | 106 | changed | 0.96 | calls |  |
| 1:0x4cfa | NOTES: draw every password letter with seg1:0x4cfa = a + rand(12) - 1, i.e. | 128 | 1:0x5652 | 128 | same | 1.0 | tokens |  |
| 1:0x4d7a |  | 100 | 1:0x56d2 | 106 | changed | 0.96 | calls |  |
| 1:0x4dde |  | 200 | 1:0x573c | 210 | changed | 0.85 | similar 0.85 |  |
| 1:0x4ea6 | NOTES: (seg1:0x4ea6). Then the names' rows (x 0..210; y 14..40 left, 44..60 | 280 | 1:0x5994 | 390 | changed | 0.76 | similar 0.76 |  |
| 1:0x4fbe |  | 336 | 1:0x5b1a | 472 | changed | 0.74 | similar 0.74 |  |
| 1:0x510e | NOTES: ### "Quagmire Prefs" (seg1:0x510e reads, 0x4fbe writes defaults) | 288 | 1:0x5cf2 | 388 | changed | 0.59 | similar 0.59 |  |
| 1:0x522e |  | 188 | 1:0x5e76 | 188 | same | 1.0 | tokens |  |
| 1:0x52ea |  | 36 | 1:0x5f32 | 36 | same | 1.0 | tokens |  |
| 1:0x530e | quagmire-core/random.rs rand | 62 | 1:0x5f56 | 62 | same | 1.0 | tokens |  |
| 1:0x534c |  | 376 | 1:0x5f94 | 376 | same | 1.0 | tokens |  |
| 1:0x54c4 |  | 40 | 1:0x610c | 40 | same | 1.0 | tokens |  |
| 1:0x54ec | quagmire-core/ladder.rs grow | 66 | 1:0x6134 | 66 | same | 1.0 | tokens |  |
| 1:0x552e | NOTES: - Game over (seg2:0x141e → seg1:0x552e): the whole window copied into | 2 | 1:0x6176 | 2 | same | 1.0 | similar 1.00 |  |
| 1:0x5530 | quagmire-core/game.rs place | 174 | 1:0x6178 | 178 | changed | 0.99 | similar 0.99 |  |
| 1:0x55de | quagmire-core/level.rs clear | 274 | 1:0x622a | 464 | changed | 0.61 | calls |  |
| 1:0x56f0 | quagmire-core/game.rs robot_reset | 70 | 1:0x63fa | 76 | changed | 0.7 | calls |  |
| 1:0x5736 | quagmire-core/game.rs robot_init | 106 | - | - | A only | | | |
| 1:0x57a0 | quagmire-core/game.rs set_mode_flags | 102 | 1:0x659a | 102 | changed | 0.83 | similar 0.83 |  |
| 1:0x5806 | quagmire-core/enemies.rs guard | 608 | 7:0x217c | 624 | changed | 0.98 | similar 0.98 |  |
| 1:0x5a66 | quagmire-core/enemies.rs slicer_bounce | 178 | 7:0x23ec | 178 | changed | 0.97 | similar 0.97 |  |
| 1:0x5b18 | quagmire-core/enemies.rs slicer_move | 538 | 7:0x249e | 540 | changed | 0.97 | similar 0.97 |  |
| 1:0x5d32 | quagmire-core/enemies.rs slicer | 1274 | 7:0x26ba | 1274 | changed | 0.97 | similar 0.97 |  |
| 1:0x622c | quagmire-core/enemies.rs red_robot | 1510 | 7:0x2bb4 | 1734 | changed | 0.9 | similar 0.90 |  |
| 1:0x6812 | NOTES: burnt piece erased in both (seg1:0x6812) while a side has pieces. | 48 | 7:0x327a | 80 | changed | 0.71 | similar 0.71 |  |
| 1:0x6842 | quagmire-core/enemies.rs bomb | 978 | 7:0x32ca | 990 | changed | 0.95 | similar 0.95 |  |
| 1:0x6c14 | quagmire-core/enemies.rs piston | 660 | - | - | A only | | | |
| 1:0x6ea8 | quagmire-core/enemies.rs enemy_anim | 86 | 7:0x36a8 | 86 | changed | 0.96 | calls |  |
| 1:0x6efe | quagmire-core/game.rs stamp_enemy | 130 | 7:0x36fe | 130 | constants | 1.0 | skeleton | #$f290→#$e7a8, #$f2ac→#$e7c4, #$f290→#$e7a8, #$f2ac→#$e7c4 |
| 1:0x6f80 |  | 34 | 4:0x5b40 | 34 | constants | 1.0 | skeleton | #$fab4→#$fbf0 |
| 1:0x6fa2 |  | 2822 | - | - | A only | | | |
| 1:0x7aa8 |  | 66 | 4:0x69d8 | 76 | changed | 0.93 | similar 0.93 |  |
| 1:0x7aea | NOTES: -0x596  1 = no game frames (the main loop then runs seg3:0x228 once a  | 364 | 4:0x6a24 | 546 | changed | 0.72 | similar 0.72 |  |
| 1:0x7c56 |  | 82 | 4:0x6c46 | 82 | same | 1.0 | tokens |  |
| 1:0x7ca8 | NOTES: seg1:0x7ca8  the menu bar (Apple, File, Game; AddResMenu for the desk  | 550 | 4:0x6c98 | 668 | changed | 0.78 | similar 0.78 |  |
| 2:0x0 |  | 514 | - | - | A only | | | |
| 2:0x202 | NOTES: / steps (on the colour values >> 2); with its flag first seg2:0x202 | 114 | 2:0x3932 | 182 | changed | 0.81 | similar 0.81 |  |
| 2:0x274 | NOTES: clut 128)) the other way; with its flag seg2:0x274 shows the menu bar | 12 | 2:0x39e8 | 32 | changed | 0.5 | similar 0.50 |  |
| 2:0x280 | NOTES: seg2:0x280/0x2cc, menus 0x310/0x274, title 0x3f0, menu bar region | 76 | 2:0x3a08 | 76 | same | 1.0 | tokens |  |
| 2:0x2cc | NOTES: Fades (seg2:0x280 out, seg2:0x2cc in): palette fades of the | 68 | 2:0x3a54 | 68 | same | 1.0 | tokens |  |
| 2:0x310 | NOTES: runs (seg2:0x310: with -0x85c = 1 it disables New Game, Password | 184 | 2:0x3a98 | 276 | changed | 0.8 | calls |  |
| 2:0x3c8 | quagmire/credits.rs new | 38 | 2:0x3bac | 38 | same | 1.0 | tokens |  |
| 2:0x3ee |  | 2 | 2:0x3bd2 | 2 | same | 1.0 | similar 1.00 |  |
| 2:0x3f0 | NOTES: ending is never shown. Then the title screen again (seg2:0x3f0, 0x3c8) | 56 | - | - | A only | | | |
| 2:0x428 | quagmire-core/draw.rs still_parts | 278 | 2:0x3e5a | 292 | changed | 0.99 | similar 0.99 |  |
| 2:0x53e | quagmire-core/level.rs prepare_movers | 180 | 2:0x3f7e | 226 | changed | 0.74 | similar 0.74 |  |
| 2:0x5f2 | quagmire-core/draw.rs still_parts | 2502 | 2:0x40bc | 3726 | changed | 0.66 | similar 0.66 |  |
| 2:0xfb8 | NOTES: 7 letters, copied by seg1:0xeec, drawn by seg2:0xfb8 in yellow, also | 50 | - | - | A only | | | |
| 2:0xfea | quagmire/render.rs lines | 442 | - | - | A only | | | |
| 2:0x11a4 |  | 34 | - | - | A only | | | |
| 2:0x11c6 | NOTES: - Password (seg2:0xfea, from seg2:0x11c6 at every level): Chicago 10, | 92 | 2:0x4060 | 92 | same | 1.0 | tokens |  |
| 2:0x1222 | quagmire-core/game.rs teleport | 306 | 2:0x4fa6 | 298 | changed | 0.88 | similar 0.88 |  |
| 2:0x1354 | NOTES: - -0x5b4(a5) = ticks per frame; New Game (seg2:0x1354, also 0x13ba) | 102 | 2:0x50d0 | 102 | same code, other globals/callees | 1.0 | tokens |  |
| 2:0x13ba | quagmire-core/game.rs new_game | 100 | 2:0x5136 | 114 | changed | 0.94 | similar 0.94 |  |
| 2:0x141e | quagmire-core/game.rs life_lost | 210 | 2:0x5284 | 302 | changed | 0.78 | similar 0.78 |  |
| 2:0x14f0 | quagmire-core/game.rs status_bar | 112 | 2:0x53b2 | 116 | changed | 0.98 | similar 0.98 |  |
| 2:0x1560 | NOTES: - Lives (seg2:0x15e6): slot n (seg2:0x1560) at left 155, 185, 215, 245 | 134 | 2:0x5426 | 134 | constants | 1.0 | skeleton | #$9b→#$f0, #$12e→#$196, #$b4→#$109, #$14e→#$1b6, #$b9→#$10e, #$12e→#$196 |
| 2:0x15e6 | quagmire/render.rs status_bar | 210 | 2:0x54ac | 184 | changed | 0.89 | similar 0.89 |  |
| 2:0x16b8 | quagmire-core/game.rs status_bar | 272 | 2:0x5564 | 310 | changed | 0.93 | similar 0.93 |  |
| 2:0x17c8 | quagmire/render.rs lines | 230 | 2:0x5806 | 230 | constants | 1.0 | skeleton | #$1aa→#$22a, #$144→#$1ac, #$1aa→#$22a, #$144→#$1ac |
| 2:0x18ae | NOTES: right side facing left); kind and picture from the slot (seg2:0x18ae: | 90 | 2:0x58ec | 90 | constants | 1.0 | skeleton | #$f330→#$e884 |
| 2:0x1908 | NOTES: - Projectiles (seg2:0x1988): dot n (seg2:0x1908) at (279 + 12 (n - 1), | 128 | 2:0x5946 | 196 | changed | 0.8 | similar 0.80 |  |
| 2:0x1988 | quagmire/render.rs status_bar | 290 | 2:0x5a0a | 370 | changed | 0.87 | similar 0.87 |  |
| 2:0x1aaa |  | 278 | 2:0x1550 | 278 | constants | 1.0 | skeleton | #$f9d8→#$f96a, #$fa10→#$f9ce, #$20→#$27, #$20→#$27, #$20→#$27, #$20→#$27 |
| 2:0x1bc0 | NOTES: ENEMY_SHEETS (seg2:0x1bc0). | 376 | 2:0x1666 | 642 | changed | 0.68 | similar 0.68 |  |
| 2:0x1d38 | NOTES: seg2:0x1d38  the start screens: a window (NewCWindow), PICT 183 "Logo" | 548 | 2:0x18e8 | 554 | changed | 0.99 | similar 0.99 |  |
| 2:0x1f5c | NOTES: - seg2:0x1f5c maps a character to its key's index (q..] 1..12, a..' 21 | 668 | - | - | A only | | | |
| 2:0x21f8 | NOTES: space → 100; anything else 500: not on the picture); seg2:0x21f8 back. | 680 | - | - | A only | | | |
| 2:0x24a0 | NOTES: - A mouseDown (point in rect seg2:0x24a0: strictly inside) checks OK | 114 | 2:0x912 | 114 | changed | 0.69 | similar 0.69 |  |
| 2:0x2512 |  | 60 | - | - | A only | | | |
| 2:0x254e | NOTES: colours). seg2:0x254e is a key's frame rect: rows of keys 16 apart - | 462 | - | - | A only | | | |
| 2:0x271c | NOTES: - seg2:0x271c draws the six keys' frames, pen 2, in order 1..6, each i | 238 | - | - | A only | | | |
| 2:0x280a | NOTES: picture) goes through seg2:0x2884 (on the picture?) to seg2:0x280a: | 122 | - | - | A only | | | |
| 2:0x2884 | NOTES: picture) goes through seg2:0x2884 (on the picture?) to seg2:0x280a: | 44 | - | - | A only | | | |
| 2:0x28b0 | NOTES: keyboard picture (seg2:0x28b0: each key's rect 16 x 17, keypad 0 | 540 | - | - | A only | | | |
| 2:0x2acc | NOTES: black through its mask, the new one drawn - seg2:0x2acc: at (14, 14 / | 210 | - | - | A only | | | |
| 2:0x2b9e | NOTES: special) choose an action (seg2:0x2b9e: the old arrow drawn over in | 174 | - | - | A only | | | |
| 2:0x2c4c | NOTES: - seg2:0x2c4c, the event loop (WaitNextEvent, sleep 60): Return held | 822 | - | - | A only | | | |
| 2:0x2f82 | NOTES: ### Set Controls (seg2:0x2f82) | 486 | - | - | A only | | | |
| 2:0x3168 |  | 106 | 2:0x2620 | 106 | same | 1.0 | tokens |  |
| 2:0x31d2 | NOTES: The keys dialog, from the Game menu (also while playing: seg2:0x31d2 | 38 | 2:0x268a | 38 | same | 1.0 | tokens |  |
| 2:0x31f8 | NOTES: seg2:0x31f8  the game window -0xd34 (NewCWindow, ShowWindow) | 160 | 2:0x26b0 | 156 | changed | 0.99 | similar 0.99 |  |
| 2:0x3298 | NOTES: seg2:0x32be  loading: the sprite sheets and masks into their offscreen | 38 | - | - | A only | | | |
| 2:0x32be | NOTES: seg2:0x32be  loading: the sprite sheets and masks into their offscreen | 600 | 2:0x2838 | 1274 | changed | 0.59 | calls |  |
| 2:0x3516 | quagmire-core/robot.rs feet_for_landing | 230 | 2:0x5b7c | 240 | changed | 0.98 | calls |  |
| 2:0x35fc | quagmire-core/input.rs ground_lost | 492 | 2:0x5c6c | 556 | changed | 0.91 | similar 0.91 |  |
| 2:0x37e8 | quagmire-core/input.rs ground_lost | 306 | 2:0x6248 | 564 | changed | 0.68 | similar 0.68 |  |
| 2:0x391a | quagmire-core/robot.rs landing | 562 | 2:0x5e98 | 380 | changed | 0.59 | similar 0.59 |  |
| 2:0x3b4c | quagmire-core/ladder.rs ladder_up | 524 | 2:0x6926 | 524 | constants | 1.0 | skeleton | #$f4cc→#$eef6, #$12→#$22, #$f37c→#$ea06, #$12→#$22, #$f37c→#$ea06, #$12→#$22 |
| 2:0x3d58 | quagmire-core/ladder.rs ladder_down | 360 | 2:0x6b32 | 338 | changed | 0.97 | similar 0.97 |  |
| 2:0x3ec0 | quagmire-core/input.rs release_up | 80 | 2:0x6c9a | 80 | changed | 0.7 | similar 0.70 |  |
| 2:0x3f10 | quagmire-core/input.rs release_left_right | 46 | 2:0x6cea | 46 | changed | 0.8 | similar 0.80 |  |
| 2:0x3f3e |  | 46 | 2:0x6d18 | 46 | changed | 0.8 | similar 0.80 |  |
| 2:0x3f6c | quagmire-core/input.rs release_down | 96 | 2:0x6d46 | 96 | changed | 0.67 | similar 0.67 |  |
| 2:0x3fcc | quagmire-core/input.rs action_up | 138 | 2:0x6da6 | 174 | changed | 0.53 | similar 0.53 |  |
| 2:0x4056 | quagmire-core/input.rs action_left | 150 | 2:0x6e54 | 146 | changed | 0.56 | similar 0.56 |  |
| 2:0x40ec | quagmire-core/input.rs action_right | 150 | 2:0x6ee6 | 146 | changed | 0.56 | similar 0.56 |  |
| 2:0x4182 | quagmire-core/input.rs action_down | 158 | 2:0x6f78 | 184 | changed | 0.53 | similar 0.53 |  |
| 2:0x4220 | quagmire-core/input.rs action_jump | 154 | 2:0x7030 | 174 | changed | 0.63 | similar 0.63 |  |
| 2:0x42ba | quagmire-core/teleport.rs special | 574 | - | - | A only | | | |
| 2:0x44f8 | quagmire-core/projectile.rs launch | 44 | - | - | A only | | | |
| 2:0x4524 | quagmire-core/projectile.rs throw_steps | 1010 | 2:0x755a | 1226 | changed | 0.65 | similar 0.65 |  |
| 2:0x4916 | quagmire-core/projectile.rs throw | 352 | - | - | A only | | | |
| 2:0x4a76 | quagmire-core/items.rs item_effect | 590 | 6:0x3e54 | 682 | changed | 0.88 | similar 0.88 |  |
| 2:0x4cc4 | quagmire-core/game.rs death_check | 102 | 6:0x4192 | 102 | same | 1.0 | tokens |  |
| 2:0x4d2a | quagmire-core/robot.rs robot_states | 11160 | 6:0x41f8 | 11506 | changed | 0.92 | similar 0.92 |  |
| 2:0x78c2 | quagmire-core/game.rs walls | 226 | 6:0x6eea | 184 | changed | 0.52 | similar 0.52 |  |
| 2:0x79a4 | quagmire-core/game.rs robot_frame | 108 | 6:0x720c | 112 | changed | 0.74 | similar 0.74 |  |
| 2:0x7a10 | quagmire-core/robot.rs anim | 98 | 6:0x727c | 98 | same | 1.0 | tokens |  |
| 3:0x0 | quagmire/credits.rs picture | 552 | - | - | A only | | | |
| 3:0x228 | quagmire/credits.rs tick | 1168 | - | - | A only | | | |
| 3:0x6b8 | quagmire-core/movie/engine.rs sprite_pass | 504 | 3:0x778 | 556 | changed | 0.87 | similar 0.87 |  |
| 3:0x8b0 | quagmire-core/movie/engine.rs enqueue | 152 | 3:0x9a4 | 152 | constants | 1.0 | skeleton | #$f→#$12, #$faba→#$fc02, #$faba→#$fc02 |
| 3:0x948 | quagmire-core/movie/engine.rs clear_queue | 36 | 3:0xa3c | 36 | constants | 1.0 | skeleton | #$faba→#$fc02, #$f→#$12 |
| 3:0x96c | quagmire-core/game.rs dome_lights | 540 | 3:0xd0e | 830 | changed | 0.69 | similar 0.69 |  |
| 3:0xb88 | quagmire-core/game.rs robot_sprite | 54 | 3:0x104c | 54 | same | 1.0 | tokens |  |
| 3:0xbbe | quagmire-core/game.rs robot_sprite | 106 | - | - | A only | | | |
| 3:0xc28 | quagmire-core/enemies.rs enemy_sprites | 180 | 3:0x188e | 206 | changed | 0.92 | similar 0.92 |  |
| 3:0xcdc | NOTES: seg3:0xcdc  the movers into the sprite queue  in frame | 92 | 3:0x195c | 92 | constants | 1.0 | skeleton | #$24→#$26, #$f500→#$ef28, #$24→#$26, #$f500→#$ef28 |
| 3:0xd38 | quagmire-core/game.rs movers | 422 | 3:0x19b8 | 464 | changed | 0.95 | similar 0.95 |  |
| 3:0xede | quagmire-core/enemies.rs projectile_hits | 398 | - | - | A only | | | |
| 3:0x106c | quagmire-core/projectile.rs projectile | 1220 | 3:0x1eee | 1380 | changed | 0.67 | similar 0.67 |  |
| 3:0x1530 | quagmire-core/enemies.rs spikes | 1044 | 3:0x2452 | 1044 | constants | 1.0 | skeleton | #$32→#$34, #$222→#$650 |
| 3:0x1944 | quagmire-core/enemies.rs mine | 566 | 3:0x2866 | 592 | changed | 0.95 | similar 0.95 |  |
| 3:0x1b7a | quagmire-core/enemies.rs rocket | 968 | 3:0x2ab6 | 970 | changed | 0.99 | similar 0.99 |  |
| 3:0x1f42 | quagmire-core/enemies.rs launcher | 470 | 3:0x2e80 | 470 | constants | 1.0 | skeleton | #$32→#$34, #$222→#$650 |
| 3:0x2118 | quagmire-core/enemies.rs dragon | 838 | 3:0x3056 | 838 | changed | 0.99 | similar 0.99 |  |
| 3:0x245e | quagmire-core/enemies.rs barrier | 1682 | 3:0x339c | 1682 | constants | 1.0 | skeleton | #$32→#$34, #$222→#$650, #$32→#$34, #$222→#$650, #$32→#$34, #$222→#$650 |
| 3:0x2af0 | quagmire-core/enemies.rs witch_dodges | 250 | 3:0x3a2e | 282 | changed | 0.65 | similar 0.65 |  |
| 3:0x2bea | quagmire-core/enemies.rs witch | 656 | 3:0x3b48 | 698 | changed | 0.93 | similar 0.93 |  |
| 3:0x2e7a | NOTES: BUGS.md) stamped at the rect's top left (seg3:0x2e7a: that size), +38  | 82 | 3:0x3e02 | 82 | same | 1.0 | tokens |  |
| 3:0x2ecc |  | 32 | 3:0x3e54 | 32 | same | 1.0 | tokens |  |
| 3:0x2eec | quagmire-core/enemies.rs bat | 1432 | 3:0x3e74 | 1452 | changed | 0.98 | similar 0.98 |  |
| 3:0x3484 | quagmire-core/enemies.rs crawler | 1114 | 3:0x4420 | 1114 | constants | 1.0 | skeleton | #$32→#$34, #$222→#$650 |
| 3:0x38de | quagmire-core/enemies.rs eyeball | 2012 | 3:0x487a | 2032 | changed | 0.99 | similar 0.99 |  |
| 3:0x40ba | quagmire-core/enemies.rs enemies | 268 | 3:0x506a | 384 | changed | 0.78 | similar 0.78 |  |
| 4:0x0 | quagmire-core/movie/engine.rs reset | 68 | - | - | A only | | | |
| 4:0x44 | quagmire-core/movie/engine.rs wait | 72 | - | - | A only | | | |
| 4:0x8c | quagmire-core/movie/engine.rs actor | 502 | - | - | A only | | | |
| 4:0x282 | quagmire-core/movie/engine.rs play | 590 | - | - | A only | | | |
| 4:0x4d0 | quagmire-core/movie/engine.rs caption | 200 | - | - | A only | | | |
| 4:0x598 |  | 2694 | - | - | A only | | | |
| 4:0x101e |  | 104 | - | - | A only | | | |
| 4:0x1086 |  | 1968 | - | - | A only | | | |
| 4:0x1836 |  | 258 | - | - | A only | | | |
| 4:0x1938 |  | 1610 | - | - | A only | | | |
| 4:0x1f82 |  | 104 | - | - | A only | | | |
| 4:0x1fea |  | 2944 | - | - | A only | | | |
| 4:0x2b6a | NOTES: plays a story movie (seg4:0x2b6a, 0x1fea, 0x1938, 0x1086); level 50 | 2240 | - | - | A only | | | |
| 4:0x342a |  | 3248 | - | - | A only | | | |
| 4:0x40da | quagmire-core/movie/engine.rs stamp | 212 | - | - | A only | | | |
| 4:0x41ae |  | 1598 | - | - | A only | | | |
| 4:0x47ec |  | 110 | - | - | A only | | | |
| 4:0x485a |  | 108 | - | - | A only | | | |
| 4:0x48c6 | NOTES: plays seg4:0x48c6 and ends the game. | 5062 | - | - | A only | | | |
| 5:0x0 |  | 18756 | - | - | A only | | | |
| 5:0x4944 | quagmire-core/level.rs enemy | 42 | 5:0x285e | 42 | same | 1.0 | tokens |  |
| 5:0x496e |  | 92 | 5:0x2a58 | 80 | changed | 0.59 | similar 0.59 |  |
| 5:0x49ca |  | 74 | 2:0x751c | 62 | changed | 0.5 | similar 0.50 |  |
| 5:0x4a14 |  | 60 | 5:0x31ae | 52 | changed | 0.65 | similar 0.65 |  |
| 5:0x4a50 | NOTES: 0x4ac0 item  -0xbd0 + 12 i  6  i, kind (+2), x, platform; rect +4 rela | 112 | 5:0x2b5e | 112 | constants | 1.0 | skeleton | #$32→#$c, #$f5a6→#$eb6a, #$12→#$22, #$f37c→#$ea06, #$12→#$22, #$f37c→#$ea06 |
| 5:0x4ac0 | quagmire-core/level.rs build | 196 | 5:0x2bce | 270 | changed | 0.72 | similar 0.72 |  |
| 5:0x4b84 |  | 52 | 5:0x2cdc | 52 | constants | 1.0 | skeleton | #$f4cc→#$eef6 |
| 5:0x4bb8 | quagmire-core/level.rs enemy | 112 | 5:0x2d10 | 112 | constants | 1.0 | skeleton | #$32→#$34, #$f5a6→#$efd8, #$12→#$22, #$f37c→#$ea06, #$12→#$22, #$f37c→#$ea06 |
| 5:0x4c28 | quagmire-core/level.rs enemy | 634 | 5:0x2d80 | 930 | changed | 0.77 | similar 0.77 |  |
| 5:0x4ea2 |  | 536 | - | - | A only | | | |
| 5:0x50ba |  | 100 | 5:0x6056 | 100 | same | 1.0 | tokens |  |
| 5:0x511e |  | 138 | 5:0x60ba | 138 | same | 1.0 | tokens |  |
| 5:0x51a8 |  | 54 | - | - | A only | | | |
| 5:0x51de |  | 32 | 2:0x0 | 32 | same | 1.0 | tokens |  |
| 5:0x51fe |  | 32 | 2:0x20 | 32 | same | 1.0 | tokens |  |
| 5:0x521e |  | 1882 | 2:0x40 | 1902 | changed | 0.97 | similar 0.97 |  |
| 5:0x5978 |  | 338 | 2:0x7ae | 288 | changed | 0.9 | similar 0.90 |  |
| 5:0x5aca |  | 140 | - | - | A only | | | |
| 5:0x5b56 |  | 52 | - | - | A only | | | |
| 5:0x5b8a |  | 238 | - | - | A only | | | |
| 5:0x5c78 | NOTES: "What's the password?" and asks for a password (seg5:0x5c78, the | 404 | 5:0x6144 | 388 | changed | 0.98 | similar 0.98 |  |
| 5:0x5e0c | quagmire-core/game.rs aim_group | 110 | 5:0x62c8 | 110 | same | 1.0 | tokens |  |
| 5:0x5e7a | quagmire-core/game.rs aim | 718 | 5:0x6336 | 718 | same | 1.0 | tokens |  |
| 5:0x6148 |  | 86 | 5:0x6604 | 86 | same | 1.0 | tokens |  |
| 5:0x619e | NOTES: auto-repeat): seg5:0x619e turns the code into a character by a fixed | 640 | - | - | A only | | | |
| 5:0x641e | NOTES: seg5:0x6b2e/0x6b38/0x6b42; seg5:0x641e = round(x · 10)), sound 414. | 60 | - | - | A only | | | |
| 5:0x645a | quagmire-core/input.rs input | 1778 | 5:0x665a | 1284 | changed | 0.54 | similar 0.54 |  |
| 5:0x6b4c | NOTES: seg5:0x6b4c  the main loop | 292 | 5:0x6b5e | 326 | changed | 0.79 | similar 0.79 |  |
| 5:0x6c70 | NOTES: program is the last code (jump table entry 0 = seg5:0x6c70) and | 16 | 5:0x6ca4 | 16 | same | 1.0 | tokens |  |
| 5:0x6c80 |  | 158 | 5:0x6cb4 | 246 | changed | 0.65 | similar 0.65 |  |

**B only** (traps used, first ones):

| B | bytes | traps |
|---|---|---|
| 1:0xf86 | 320 |  |
| 1:0x10c6 | 104 |  |
| 1:0x118c | 28 |  |
| 1:0x11a8 | 44 |  |
| 1:0x11d4 | 132 |  |
| 1:0x12d8 | 40 |  |
| 1:0x28d6 | 62 | GetResource |
| 1:0x2c86 | 88 |  |
| 1:0x45d2 | 132 | NewRgn, RectRgn, FrontWindow, GetPort, SetFontLock, trap 0xa90d, SetPort, DisposeRgn, DrawMenuBar |
| 1:0x4656 | 106 | NewRgn, RectRgn, FrontWindow, GetPort, SetFontLock, trap 0xa90d, SetPort, DisposeRgn, DrawMenuBar |
| 1:0x4cca | 1528 |  |
| 1:0x52c2 | 132 |  |
| 1:0x580e | 390 |  |
| 1:0x6446 | 340 |  |
| 2:0x8ce | 68 |  |
| 2:0x984 | 548 | SetPort, SetRect, FillRect |
| 2:0xba8 | 1412 | SetRect |
| 2:0x112c | 800 | SetPort, FillRect, SetRect, GetResource, DrawPicture, WaitNextEvent |
| 2:0x144c | 260 | InitCursor, ShowCursor, FlushEvents, GetNewDialog, ShowWindow, SetPort, ModalDialog, HideWindow, DisposeDialog |
| 2:0x1b12 | 312 | SetPort, GetFNum, TextFont, TextSize, MoveTo, DrawString, SetRect, EraseRect, GetPen, ForeColor |
| 2:0x1c4a | 120 | SetPort |
| 2:0x1cc2 | 386 |  |
| 2:0x1e44 | 246 | SetRect, SetPort, EraseRect, CopyMask |
| 2:0x1f3a | 624 |  |
| 2:0x21aa | 1142 | TickCount, GetNewDialog, SetRect, SetPort, ShowWindow, ForeColor, WaitNextEvent, SystemTask, GetNextEvent, IsDialogEvent |
| 2:0x274c | 236 | SetPort, SetRect, ForeColor, FillRect |
| 2:0x2d32 | 732 | GetFNum, SetPort, TextFont, TextSize, MoveTo, GetPen, DrawString, SetRect, ForeColor |
| 2:0x300e | 2340 | SetRect, NewCWindow, SetPort, ShowWindow, EraseRect, TickCount, UnionRect, CopyMask, Button, DisposeWindow |
| 2:0x3bd4 | 392 | SetRect, GetFNum, TextFont, TextSize, ForeColor, MoveTo, DrawString, GetPort, SetPort |
| 2:0x3d5c | 254 | HUnlock, ReleaseResource, RGBForeColor, GetForeColor, SetPort, GetCPixel, EraseRect, GetResource, DrawPicture, ForeColor |
| 2:0x4f4a | 92 | SetPort, GetFNum, TextFont, TextSize, ForeColor, MoveTo, DrawString |
| 2:0x51a8 | 220 |  |
| 2:0x569a | 364 | ForeColor, SetRect, PaintRect, FillRect |
| 2:0x6014 | 564 | SetRect |
| 2:0x647c | 1194 | SetRect |
| 2:0x6c84 | 22 |  |
| 2:0x70de | 68 | SetRect |
| 2:0x7122 | 1018 | SetRect, SectRect |
| 2:0x7a24 | 158 | SetRect |
| 3:0x0 | 642 | SetRect, SectRect |
| 3:0x282 | 1270 | SetRect, CopyMask |
| 3:0xa60 | 686 | ForeColor, DrawString |
| 3:0x1082 | 176 | SetRect |
| 3:0x1132 | 1884 | SetRect |
| 3:0x1b88 | 870 | SetRect, SectRect |
| 4:0x0 | 11676 |  |
| 4:0x2d9c | 11684 |  |
| 4:0x5b62 | 3702 | HideCursor, SetPort, FillRect, InitCursor, ShowCursor |
| 5:0x0 | 10334 |  |
| 5:0x2888 | 156 |  |
| 5:0x2924 | 90 |  |
| 5:0x297e | 218 |  |
| 5:0x2aa8 | 182 |  |
| 5:0x3122 | 140 | SetRect |
| 5:0x31e2 | 118 | SetRect |
| 5:0x3258 | 11510 |  |
| 5:0x5f4e | 264 | InitCursor, ShowCursor, FlushEvents, GetNewDialog, ShowWindow, GetDialogItem, SetDialogItemText, SelectDialogItemText, S |
| 6:0x0 | 98 | SetRect |
| 6:0x62 | 4054 | SetRect, Pack4 (SANE), SectRect |
| 6:0x1038 | 2084 | SetRect, SectRect |
| 6:0x185c | 154 | SetRect |
| 6:0x18f6 | 3446 | SetRect, SectRect |
| 6:0x266c | 3050 | SetRect, SectRect |
| 6:0x3256 | 192 | SetRect |
| 6:0x3316 | 2878 | SetRect, SectRect, Pack4 (SANE) |
| 6:0x40fe | 148 |  |
| 6:0x6fa2 | 618 | SetRect, SectRect |
| 7:0x0 | 1328 | SectRect, SetRect, Pack4 (SANE) |
| 7:0x530 | 1542 | SectRect, SetRect, CopyMask |
| 7:0xb36 | 1588 | SectRect, SetRect |
| 7:0x116a | 816 | SectRect, Pack4 (SANE), SetRect |
| 7:0x149a | 3298 | SetRect, CopyMask, SectRect |
| 7:0x3780 | 204 | SetRect |
| 7:0x384c | 370 | GetFNum, SetPort, TextFont, TextSize, MoveTo, DrawString, GetPen, ForeColor, SetRect |
| 7:0x39be | 66 | SetRect |
| 7:0x3a00 | 3106 | SetRect, CopyMask, Button |
| 7:0x4622 | 94 | SetPort, EraseRect, ForeColor |
| 7:0x4680 | 230 | GetCIcon, SetRect, PlotCIcon, trap 0xaa25 |
| 7:0x4766 | 216 | GetFNum, TextFont, TextSize, MoveTo, DrawString |
| 7:0x483e | 4098 | ForeColor, GetFNum, TextFont, TextSize, MoveTo, DrawString, SetRect, FrameRect, Button, SetPort |
| 7:0x5840 | 222 |  |
