#!/bin/sh
# Make a MAME boot disk (Quadra 700, System 7.5.5) that starts a game at
# boot: the game in ':System Folder:Startup Items:'.
#   quagmire  re/work/mame/boot.hd        (needs re/work/emu/Quagmire.bin:
#                                          re/tools/make_emu_disk.sh)
#   sammy     re/work/sammy/mame/boot.hd  (re/work/sammy/files from
#                                          prepare_work.sh; its prefs file
#                                          goes into Preferences, so the
#                                          level codes of codes.txt work)
# Usage: re/tools/make_mame_disk.sh quagmire|sammy   (needs hfsutils from brew,
# ouro-tools' systems/system755.dsk and systems/scsi-driver-722.bin)
# Run, without window, from the repository root (keys, shots, dumps: MAME_DRIVE,
# ../ouro-tools/re/mame/drive.lua; the game shows its title about 100
# emulated seconds after power-on). Each run on a fresh copy: a run ended by
# `exit` leaves the disk "not shut down properly", and the next boot waits
# in that alert:
#   cp re/work/sammy/mame/boot.hd re/work/sammy/mame/run.hd
#   MAME_HEADLESS=1 MAME_DRIVE="110 shot; 111 exit" \
#       ../ouro-tools/run-mame.sh macqd700 re/work/sammy/mame -ramsize 8M \
#       -hard1 re/work/sammy/mame/run.hd
# The script also sets the video to 8 bit colour in the Mac's PRAM (slot
# PRAM byte 0x48 = 0x83 in nvram/macqd700/rtc), else the built-in video
# starts in black and white and Sammy switches it to 256 grays.
set -e
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
T="${OURO_TOOLS:-$ROOT/../ouro-tools}"
T="$(cd "$T" && pwd)"
W="$ROOT/re/work"
case "$1" in
    quagmire) M="$W/mame"; APP="$W/emu/Quagmire.bin"; PREFS="" ;;
    sammy) M="$W/sammy/mame"; APP="$W/sammy/files/Sammy.bin"; PREFS="$W/sammy/files/prefs.bin" ;;
    *) sed -n '2,16p' "$0" >&2; exit 2 ;;
esac
[ -f "$APP" ] || { echo "$APP missing" >&2; exit 1; }
SYSTEM="$T/systems/system755.dsk"
DRIVER="$T/systems/scsi-driver-722.bin"
[ -f "$SYSTEM" ] && [ -f "$DRIVER" ] || { echo "$SYSTEM or $DRIVER missing (ouro-tools)" >&2; exit 1; }
mkdir -p "$M"
trap 'humount >/dev/null 2>&1 || true' EXIT
cp "$SYSTEM" "$M/volume.dsk"
hmount "$M/volume.dsk" >/dev/null
hcopy -m "$APP" ":System Folder:Startup Items:"
[ -z "$PREFS" ] || hcopy -m "$PREFS" ":System Folder:Preferences:"
hls ":System Folder:Startup Items:"
humount >/dev/null
"$W/.venv/bin/python" -I "$T/re/mkscsidisk.py" "$M/volume.dsk" "$DRIVER" "$M/boot.hd" >/dev/null
rm "$M/volume.dsk"
# 8 bit colour: PRAM as MAME keeps it. Without it, one run to create it - long
# enough for the ROM to initialise the PRAM (after a 5 s run the ROM found it
# invalid at the next boot and reset the video to 1 bit)
RTC="$M/nvram/macqd700/rtc"
if [ ! -f "$RTC" ]; then
    cp "$M/boot.hd" "$M/run.hd"
    MAME_HEADLESS=1 MAME_DRIVE="40 exit" "$T/run-mame.sh" macqd700 "$M" -ramsize 8M -hard1 "$M/run.hd" >/dev/null 2>&1
fi
printf '\203' | dd of="$RTC" bs=1 seek=72 conv=notrunc 2>/dev/null
echo "$M/boot.hd"
