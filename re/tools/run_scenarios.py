"""Run the scenarios of re/tools/scenarios.txt in the frame runner and
write one dump per scenario: re/work/diff/scenarios/NAME.txt (the
reference for the differential tests).

Usage: python3 -I re/tools/run_scenarios.py [name ...]
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import emu_frame as E  # noqa: E402
from machine import A5  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(E.ROOT, "re", "work", "diff", "scenarios")


def scenarios():
    for line in open(os.path.join(HERE, "scenarios.txt")):
        if line.strip() and not line.startswith("#"):
            name, level, frames, place, script = (f.strip() for f in line.split("|"))
            yield name, int(level), int(frames), place, script


def run(level, frames, place, script):
    E.SOUNDS.clear()
    m, inp = E.setup()
    m.a5 = A5
    if level == 0:
        E.new_game(m)
    else:
        E.start_level(m, level)
    out = []
    if place != "-":
        v = [int(v) for v in place.split(",")]
        x, y, plat = v[:3]
        E.run(m, inp, v[3] if len(v) > 3 else 45, {}, out)
        t, l, b, r = struct.unpack(">4h", m.read(-0xd16, 8))
        m.write(-0xd16, struct.pack(">4h", y - (b - t), x, y, x + (r - l)))
        m.g16(-0xd28, plat)
        out = []
    E.run(m, inp, frames, E.parse_script(script) if script != "-" else {}, out)
    return out


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    want = set(sys.argv[1:])
    for name, level, frames, place, script in scenarios():
        if want and name not in want:
            continue
        lines = run(level, frames, place, script)
        with open(os.path.join(OUT, name + ".txt"), "w") as f:
            f.write(f"# {name} level {level} frames {frames} place {place} script {script}\n")
            f.write("\n".join(lines) + "\n")
        print(name, len(lines))
