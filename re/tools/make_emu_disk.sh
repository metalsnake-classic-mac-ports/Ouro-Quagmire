#!/bin/sh
# Make the Basilisk II setup for the original in re/work/emu:
#   quagmire.dsk     an 8 MB HFS disk "Quagmire" with the game (writable copy)
#   basilisk.prefs   System 7.5 + Sound Manager 3.1 boot disk, 68040, 8 bit
#   shared/          a host folder the Mac sees as a disk (extfs)
# Run re/tools/prepare_work.sh first (needs re/work/orig/Quagmire.rsrc).
# Usage: re/tools/make_emu_disk.sh        (needs hfsutils from brew)
# Start: BasiliskII --config re/work/emu/basilisk.prefs
#   (ouro build in ../ouro-macemu; EMULATOR_MONITOR_PORT=19840 for the
#   monitor, SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy for no window)
set -e
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
T="${OURO_TOOLS:-$ROOT/../ouro-tools}"
T="$(cd "$T" && pwd)"
W="$ROOT/re/work"
E="$W/emu"
mkdir -p "$E/shared"
# AppleDouble (unar) -> MacBinary II, so hcopy keeps type, creator, flags
"$W/.venv/bin/python" -I - "$W/orig/Quagmire.rsrc" "$E/Quagmire.bin" <<'PY'
import struct, sys
src, dst = sys.argv[1], sys.argv[2]
d = open(src, "rb").read()
assert d[:4] == b"\x00\x05\x16\x07", "not AppleDouble"
entries = {}
for i in range(struct.unpack(">H", d[24:26])[0]):
    eid, off, ln = struct.unpack(">III", d[26 + 12 * i:38 + 12 * i])
    entries[eid] = d[off:off + ln]
rsrc, finfo = entries[2], entries[9][:16]
name = b"Quagmire"
h = bytearray(128)
h[1] = len(name)
h[2:2 + len(name)] = name
h[65:73] = finfo[0:8]          # type, creator
h[73] = finfo[8]               # Finder flags, high byte
h[83:91] = struct.pack(">II", 0, len(rsrc))
h[91:99] = struct.pack(">II", 0xA8A6B000, 0xA8A6B000)   # 1993
h[101] = finfo[9]              # Finder flags, low byte
h[122], h[123] = 129, 129
crc = 0
for b in h[:124]:
    crc ^= b << 8
    for _ in range(8):
        crc = ((crc << 1) ^ 0x1021) if crc & 0x8000 else crc << 1
        crc &= 0xFFFF
h[124:126] = struct.pack(">H", crc)
pad = (-len(rsrc)) % 128
open(dst, "wb").write(bytes(h) + rsrc + bytes(pad))
PY
rm -f "$E/quagmire.dsk"
dd if=/dev/zero of="$E/quagmire.dsk" bs=1024 count=8192 2>/dev/null
hformat -l Quagmire "$E/quagmire.dsk" >/dev/null
hmount "$E/quagmire.dsk" >/dev/null
hcopy -m "$E/Quagmire.bin" :Quagmire
hls -l
humount
cat > "$E/basilisk.prefs" <<EOF
rom $T/roms/PERFORMA.ROM
disk $T/systems/system75-sound.dsk
disk $E/quagmire.dsk
extfs $E/shared
xpram $E/xpram
ramsize 16777216
modelid 5
cpu 4
fpu true
screen win/640/480
displaycolordepth 8
frameskip 1
mag_rate 2
nocdrom true
nogui true
jit false
idlewait true
title Quagmire (original)
EOF
echo "ok: $E"
