"""Sammy the Cyclebot in MAME, level by level: start the original without
a window (re/tools/make_mame_disk.sh sammy first), enter a level by its
code (Password Continue, the codes of re/work/sammy/files/codes.txt; level
1 by New Game), dump its globals there and compare them with the level
build in Unicorn (sammy_levels.py).

Usage: python3 -I re/tools/sammy_mame.py [--shot] [LEVEL ...]
  LEVEL   1 or a level with a code (default: all of them)
  --shot  also a screenshot of each level (re/work/sammy/mame/snap)
Writes re/work/sammy/mame/dumps/lNN.bin (8192 bytes from A5 - 0x2000) and
prints sammy_levels.py's summary per level. About 20 s a level.
"""
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOLS = os.path.abspath(os.environ.get("OURO_TOOLS", os.path.join(ROOT, "..", "ouro-tools")))
MAME_DIR = os.path.join(ROOT, "re", "work", "sammy", "mame")
CODES = os.path.join(ROOT, "re", "work", "sammy", "files", "codes.txt")

# Emulated seconds since power-on: the title is up at about 100.
MENU_TIME = 106.0       # Cmd+N or Cmd+C
TYPING_TIME = 111.0     # the password dialog is open (after its sound)
KEY_INTERVAL = 0.4


def level_codes():
    """{level: code} from the codes file ("Level 06 - KEBDFAL")."""
    codes = {}
    for line in open(CODES, encoding="mac_roman"):
        found = re.match(r"Level (\d+) - ([A-L]{7})", line)
        if found:
            codes[int(found.group(1))] = found.group(2).lower()
    return codes


def drive_script(level, code, dump_path, shot):
    """drive.lua's actions that reach `level` and dump its globals."""
    if level == 1:
        actions = [f"{MENU_TIME} key cmd+n"]
        level_time = MENU_TIME + 3
    else:
        actions = [f"{MENU_TIME} key cmd+c"]
        for position, letter in enumerate(code):
            actions.append(f"{TYPING_TIME + KEY_INTERVAL * position:.1f} key {letter}")
        return_time = TYPING_TIME + KEY_INTERVAL * len(code) + 0.7
        actions.append(f"{return_time:.1f} key return")
        level_time = return_time + 4.5
    if shot:
        actions.append(f"{level_time} shot")
    actions.append(f"{level_time} dump -0x2000,8192,{dump_path}")
    actions.append(f"{level_time + 1} exit")
    return "; ".join(actions)


def run_level(level, code, shot):
    dumps = os.path.join(MAME_DIR, "dumps")
    os.makedirs(dumps, exist_ok=True)
    dump_path = os.path.join(dumps, f"l{level:02d}.bin")
    if os.path.exists(dump_path):
        os.remove(dump_path)
    # a fresh disk each run: `exit` leaves it "not shut down properly"
    shutil.copyfile(os.path.join(MAME_DIR, "boot.hd"), os.path.join(MAME_DIR, "run.hd"))
    environment = dict(os.environ, MAME_HEADLESS="1", MAME_DRIVE=drive_script(level, code, dump_path, shot))
    subprocess.run([os.path.join(TOOLS, "run-mame.sh"), "macqd700", MAME_DIR, "-ramsize", "8M",
                    "-hard1", os.path.join(MAME_DIR, "run.hd")],
                   env=environment, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return dump_path


def main():
    arguments = sys.argv[1:]
    shot = "--shot" in arguments
    if shot:
        arguments.remove("--shot")
    codes = level_codes()
    levels = [int(a) for a in arguments] or [1] + sorted(codes)
    for level in levels:
        if level != 1 and level not in codes:
            print(f"level {level}: no code in codes.txt")
            continue
        dump_path = run_level(level, codes.get(level), shot)
        subprocess.run([sys.executable, "-I", os.path.join(ROOT, "re", "tools", "sammy_levels.py"),
                        "--brief", str(level), dump_path], check=True)


if __name__ == "__main__":
    main()
