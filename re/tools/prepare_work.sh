#!/bin/sh
# Build the work folder re/work from the original archive.
# Usage: re/tools/prepare_work.sh /path/to/Quagmire.sit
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
