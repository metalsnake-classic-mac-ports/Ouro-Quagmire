#!/bin/sh
# Build the work folder re/work from the original archive.
# Usage: re/tools/prepare_work.sh /path/to/Quagmire.sit [/path/to/SammyTheCyclebot.img_.sit]
#   (with the second archive also Sammy the Cyclebot's work folder,
#   re/work/sammy/: see the end of this script)
#
# Writes (all gitignored):
#   re/work/orig/      a copy of the archive and what unar extracts
#                      (Quagmire.rsrc = the application's resource fork as
#                      AppleDouble; the application has no data fork)
#   re/work/.venv/     Python with capstone and unicorn
#   re/work/app/       unpack_app.py layout: rsrc/, code/, resources.txt;
#                      code_patched/ and decomp/ (Ghidra C per segment)
#   re/work/png/       every PICT (PICT_n.png) and ppat tile (ppat_n.png) as PNG
#   re/work/dis/       disassembly of each segment (seg1.s ... seg5.s) and
#                      the MacsBug names (syms.txt)
# Needs: unar (brew), python3, Ghidra (brew) with a Homebrew JDK.
set -e
SIT="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
T="${OURO_TOOLS:-$ROOT/../ouro-tools}"
W="$ROOT/re/work"
mkdir -p "$W/orig" "$W/png" "$W/dis"
cp "$SIT" "$W/orig/Quagmire.sit"
# a new, empty folder for what the archive contains; nothing is executed
rm -rf "$W/orig/x" && mkdir "$W/orig/x"
unar -q -k visible -o "$W/orig/x" "$W/orig/Quagmire.sit"
cp "$W/orig/x/Quagmire.rsrc" "$W/orig/Quagmire.rsrc"
[ -x "$W/.venv/bin/python" ] || { python3 -m venv "$W/.venv" && "$W/.venv/bin/pip" -q install capstone unicorn; }
PY="$W/.venv/bin/python -I"
$PY "$T/re/unpack_app.py" "$W/orig/Quagmire.rsrc" "$W/app"
for f in "$W"/app/rsrc/PICT_*.bin; do
    $PY "$T/re/pict.py" "$f" "$W/png/$(basename "$f" .bin).png" >/dev/null
done
for f in "$W"/app/rsrc/ppat_*.bin; do
    $PY "$T/re/ppat.py" "$f" "$W/png/$(basename "$f" .bin).png" >/dev/null
done
for f in "$W"/app/code/seg*.bin; do
    n=$(basename "$f" .bin | sed 's/seg0*//')
    $PY "$T/re/disasm.py" "$W/app" "$n" 0 "$(printf %x "$(wc -c < "$f")")" > "$W/dis/seg$n.s"
done
$PY "$T/re/macsbug_syms.py" "$W/app" > "$W/dis/syms.txt"
$PY "$T/re/ghidra/patch_traps.py" "$W/app" >/dev/null
PATH="$W/.venv/bin:$PATH" sh "$T/re/ghidra/decompile_all.sh" "$W/app"

# --- Sammy the Cyclebot (NOTES-Sammy.md) -----------------------------------
# re/work/sammy/  sit/ the archive, unpacked/ its HFS image, files/ the
#                 application (MacBinary) and the texts, app/ (unpack_app),
#                 png/ every picture (tPIC = PICT), dis/ the disassembly,
#                 map.md / map.json the routine map against Quagmire
# Needs hfsutils (brew); the image is read from a copy.
[ -n "$2" ] || exit 0
SAMMY="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
S="$W/sammy"
rm -rf "$S/sit" "$S/unpacked" && mkdir -p "$S/sit" "$S/unpacked" "$S/files" "$S/png" "$S/dis"
cp "$SAMMY" "$S/sit/"
unar -q -o "$S/unpacked" "$S/sit/$(basename "$SAMMY")"
IMG="$(ls "$S"/unpacked/*.img | head -1)"
cp "$IMG" "$S/copy.img"
hmount "$S/copy.img" >/dev/null
hcopy -m ":Sammy The Cyclebot" "$S/files/Sammy.bin"
hcopy -t ":Sammy Read Me" "$S/files/readme.txt"
hcopy -t ":Sammy Codes" "$S/files/codes.txt"
hcopy -m ":Cyclebot Sammy 1.1 Prefs" "$S/files/prefs.bin"
humount >/dev/null
rm -f "$S/copy.img"
$PY "$T/re/unpack_app.py" "$S/files/Sammy.bin" "$S/app"
for f in "$S"/app/rsrc/tPIC_*.bin "$S"/app/rsrc/PICT_*.bin; do
    [ -e "$f" ] && $PY "$T/re/pict.py" "$f" "$S/png/$(basename "$f" .bin).png" >/dev/null
done
for f in "$S"/app/code/seg*.bin; do
    n=$(basename "$f" .bin | sed 's/seg0*//')
    $PY "$T/re/disasm.py" "$S/app" "$n" 0 "$(printf %x "$(wc -c < "$f")")" > "$S/dis/seg$n.s"
done
(cd "$ROOT" && $PY re/tools/routine_names.py > "$W/routine_names.tsv")
$PY "$T/re/routine_map.py" "$W/app" "$S/app" --names "$W/routine_names.tsv" --out "$S/map.md" --json "$S/map.json"
