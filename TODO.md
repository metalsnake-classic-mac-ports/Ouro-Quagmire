# TODO

Open work only; what is done is in NOTES.md, BUGS.md and the git history.

## Watch the original
- [ ] Run Quagmire in Basilisk II (System 7.5 + Sound Manager 3.1 disk from
      `ouro-tools/systems`, frameskip 1): screenshots of title, menus, keys
      dialog, level 1; the screen palette (clut 128 vs. what is shown)
- [ ] Find the default ticks per frame (`-0x5b4(a5)`) and whether a menu
      changes it

## Reverse engineering
- [ ] 1-bit mask PICTs (BitsRect) to PNG; look at 129, 130, 151, 181, 182, 184, 190
- [ ] `ppat` and `clut` 128 to PNG / palette
- [ ] Seed Ghidra with routine starts from `link a6` (seg2 shows only 8 functions)
- [ ] Name the routines of the main loop (seg2:0x14f0, 0x4cc4, 0x79a4; seg3:0x948,
      0xd38, 0x40ba, 0xbbe, 0xcdc, 0xc28, 0xede, 0x106c, 0x6b8; seg5:0x5e7a)
- [ ] The level builder routines in seg5 (0x496e, 0x49ca, 0x4a14, 0x4b84,
      0x4c28, 0x4ea2): what each places; dump all 50 levels
- [ ] Object/enemy kinds and their update routines; the player's physics (singles)
- [ ] Input: `GetKeys` in seg2:0x2c76 and seg5:0x653e, the key settings and where
      "Save Settings" stores them
- [ ] Passwords: how they are made and checked (seg2 "PASSWORD:")
- [ ] Story sequences (seg4) and when they play
- [ ] The `LSP ` 2000 resource; who reads it
- [ ] Confirm THINK Pascal (runtime routine shapes) and note its calling convention
      for `machine.py`

## Port
- [ ] Workspace: `quagmire-core`, `quagmire-data`, `quagmire-original`, `ouro-quagmire`
