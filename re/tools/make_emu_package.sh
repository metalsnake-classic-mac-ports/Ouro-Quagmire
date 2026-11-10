#!/bin/sh
# Make a folder (and zip) with Basilisk II and Quagmire that runs on another
# Mac by double-clicking "Quagmire starten.command" - no Homebrew needed.
#   re/work/dist/Quagmire-Basilisk/       the folder
#   $SHARE/Quagmire-Basilisk.zip          the same, zipped; SHARE defaults to
#       the VirtualBuddy share ~/Desktop/VirtualBuddyShared/Shared/Quagmire
# Contents: the ouro build of Basilisk II with its libraries (SDL2 compat,
# SDL3, mpfr, gmp) rewritten to load from its own folder and signed ad hoc;
# the Performa ROM; a copy of the System 7.5 + Sound Manager 3.1 disk with
# Quagmire in "Startup Items" (the game starts after booting); the game
# disk; a start script that writes the settings with the folder's paths.
# The target needs Apple Silicon and macOS 15 or later (what the binary
# and the Homebrew libraries are built for).
# ROM and system disk are Apple's: for the user's own Macs, not to share.
# Run re/tools/make_emu_disk.sh first.
set -e
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
T="${OURO_TOOLS:-$ROOT/../ouro-tools}"
T="$(cd "$T" && pwd)"
EMU="${OURO_MACEMU:-$ROOT/../ouro-macemu}"
W="$ROOT/re/work"
OUT="$W/dist/Quagmire-Basilisk"
SHARE="${SHARE:-$HOME/Desktop/VirtualBuddyShared/Shared/Quagmire}"
rm -rf "$OUT" "$W/dist/Quagmire-Basilisk.zip"
mkdir -p "$SHARE"
mkdir -p "$OUT/bin" "$OUT/disks" "$OUT/rom" "$OUT/shared"

# emulator and libraries
cp "$EMU/BasiliskII/src/Unix/BasiliskII" "$OUT/bin/"
cp /opt/homebrew/opt/sdl2-compat/lib/libSDL2-2.0.0.dylib "$OUT/bin/"
cp /opt/homebrew/opt/sdl3/lib/libSDL3.0.dylib "$OUT/bin/libSDL3.dylib"
cp /opt/homebrew/opt/mpfr/lib/libmpfr.6.dylib "$OUT/bin/"
cp /opt/homebrew/opt/gmp/lib/libgmp.10.dylib "$OUT/bin/"
chmod u+w "$OUT"/bin/*
B="$OUT/bin/BasiliskII"
install_name_tool \
    -change /opt/homebrew/opt/sdl2-compat/lib/libSDL2-2.0.0.dylib @executable_path/libSDL2-2.0.0.dylib \
    -change /opt/homebrew/opt/mpfr/lib/libmpfr.6.dylib @executable_path/libmpfr.6.dylib \
    -change /opt/homebrew/opt/gmp/lib/libgmp.10.dylib @executable_path/libgmp.10.dylib "$B" 2>/dev/null
install_name_tool -id @executable_path/libSDL2-2.0.0.dylib "$OUT/bin/libSDL2-2.0.0.dylib" 2>/dev/null
install_name_tool -id @loader_path/libSDL3.dylib "$OUT/bin/libSDL3.dylib" 2>/dev/null
install_name_tool -id @loader_path/libmpfr.6.dylib \
    -change /opt/homebrew/opt/gmp/lib/libgmp.10.dylib @loader_path/libgmp.10.dylib "$OUT/bin/libmpfr.6.dylib" 2>/dev/null
install_name_tool -id @loader_path/libgmp.10.dylib "$OUT/bin/libgmp.10.dylib" 2>/dev/null
for f in "$OUT"/bin/*; do codesign -f -s - "$f" 2>/dev/null; done
# nothing may point into Homebrew any more
if otool -L "$OUT"/bin/* | grep -q /opt/homebrew; then
    otool -L "$OUT"/bin/* | grep /opt/homebrew >&2; exit 1
fi

# ROM, system disk with Quagmire as a startup item, game disk
cp "$T/roms/PERFORMA.ROM" "$OUT/rom/"
cp "$T/systems/system75-sound.dsk" "$OUT/disks/system75.dsk"
hmount "$OUT/disks/system75.dsk" >/dev/null
hcopy -m "$W/emu/Quagmire.bin" ":System Folder:Startup Items:Quagmire"
humount
cp "$W/emu/quagmire.dsk" "$OUT/disks/quagmire.dsk"

cat > "$OUT/Quagmire starten.command" <<'EOF'
#!/bin/sh
# Starts Quagmire in Basilisk II. The settings are written fresh each time
# with this folder's paths; xpram (PRAM) stays in the folder.
cd "$(dirname "$0")" || exit 1
D="$(pwd)"
cat > "$D/basilisk.prefs" <<PREFS
rom $D/rom/PERFORMA.ROM
disk $D/disks/system75.dsk
disk $D/disks/quagmire.dsk
extfs $D/shared
xpram $D/xpram
ramsize 16777216
modelid 5
cpu 4
fpu true
screen win/640/480
displaycolordepth 8
frameskip 1
mag_rate 2
scale_nearest true
scale_integer true
nocdrom true
nogui true
jit false
idlewait true
title Quagmire (original)
PREFS
exec "$D/bin/BasiliskII" --config "$D/basilisk.prefs"
EOF
chmod +x "$OUT/Quagmire starten.command"

cat > "$OUT/LIESMICH.txt" <<'EOF'
Quagmire (Tony Small, 1993) im Emulator Basilisk II
====================================================

Voraussetzung: Mac mit Apple Silicon (M1 oder neuer), macOS 15 oder neuer.

Start
-----
1. Den ganzen Ordner "Quagmire-Basilisk" auf den Mac kopieren.
2. Beim ersten Mal im Terminal die Quarantäne entfernen (Dateien aus dem
   Netz, von AirDrop oder einem Stick sind sonst gesperrt):
       xattr -dr com.apple.quarantine /Pfad/zu/Quagmire-Basilisk
   (Pfad: den Ordner ins Terminal-Fenster ziehen.)
3. "Quagmire starten.command" doppelklicken. Der Mac bootet System 7.5,
   danach startet Quagmire von selbst (es liegt in "Startup Items").

Bedienung
---------
- Spiel: File > New Game (Cmd-N). Tasten: A/D links/rechts, W hoch,
  S ducken, Leertaste springen, Q Spezial; Maus zielen, Klick werfen.
  Film überspringen: Mausklick.
- Cmd im Mac = Cmd auf der Tastatur. Die Maus wird vom Fenster
  übernommen; Strg+F5 gibt sie frei bzw. fängt sie wieder.
- Vollbild: Strg+Return. Das Fenster ist doppelt vergrößert (mag_rate 2
  in basilisk.prefs, im Startskript; 1 = Originalgröße).
- Beenden: im Spiel Cmd-Q, dann im Finder Special > Shut Down.
  (Fenster schließen oder Strg+Esc beendet sofort; dann prüft der Mac
  beim nächsten Start seine Disk.)

Dateien
-------
- disks/system75.dsk   System 7.5 mit Sound Manager 3.1 und Quagmire als
                       Startobjekt
- disks/quagmire.dsk   die Disk "Quagmire" mit dem Spiel
- shared/              erscheint im Mac als Disk "Unix": zum Austausch
                       von Dateien (z. B. Screenshots)
- rom/PERFORMA.ROM     ROM eines Performa 630
- bin/                 Basilisk II (ouro-macemu) mit seinen Bibliotheken

ROM und System sind von Apple: nur für die eigenen Macs, nicht
weitergeben.
EOF
xattr -cr "$OUT" 2>/dev/null || true
rm -f "$SHARE/Quagmire-Basilisk.zip"
(cd "$W/dist" && ditto -c -k --keepParent Quagmire-Basilisk "$SHARE/Quagmire-Basilisk.zip")
du -sh "$OUT" "$SHARE/Quagmire-Basilisk.zip"
