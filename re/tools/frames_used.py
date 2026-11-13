"""Every source rect the original cuts from a sprite sheet, as its runs in
Unicorn recorded them (re/work/diff): the scenarios' sprite queues and
drawing calls, the level drawing and the story sequences. The evidence for
the frame list (crates/quagmire-data/src/frames.rs, test
`frames_cover_the_original` in quagmire-original).

One line per sheet and rect, sorted, with how often it was used and
where first seen:

  SHEET left,top,right,bottom COUNT FIRST-SEEN

Mirrored sources (the robot facing left, sheet 137 drawn mirrored; the
story sheet's mirror) are mirrored back into the sheet's own coordinates.

Usage: python3 -I re/tools/frames_used.py [out.txt]
"""
import collections
import glob
import os
import re
import sys

WORK = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "work", "diff")
# seg2:0x1bc0: the sheet of enemy kind k
ENEMY_SHEETS = [0, 135, 139, 144, 146, 148, 152, 154, 158, 160, 162, 166, 168, 176, 178]
# the platform set by level (NOTES.md, "Patterns")
SETS = [(11, 133), (20, 170), (30, 172), (40, 156), (50, 174)]
# sheet widths for mirroring (portRect.right)
WIDTH = {137: 397, 164: 352}

seen = collections.Counter()
first = {}


def set_of(level):
    for last, sheet in SETS:
        if level <= last:
            return sheet
    raise ValueError(level)


def empty(tlbr):
    t, l, b, r = tlbr
    return b <= t or r <= l


def add(sheet, tlbr, where, mirror=None, dst=None):
    """`dst`: where it is drawn; nothing is drawn into an empty rect (the
    robot appearing, its first frame), so the source does not count."""
    if dst is not None and empty(dst):
        return
    t, l, b, r = tlbr
    if mirror is not None:
        l, r = mirror - r, mirror - l
    if r <= l or b <= t:
        return
    key = (sheet, (l, t, r, b))
    seen[key] += 1
    first.setdefault(key, where)


def rect(s):
    return tuple(int(v) for v in s.split(","))


def scenarios():
    for path in sorted(glob.glob(os.path.join(WORK, "scenarios", "*.txt"))):
        name = os.path.basename(path)[:-4]
        for line in open(path):
            if line.startswith("#"):
                continue
            m = re.search(r" lv (\d+) ", line)
            level = int(m.group(1)) if m else 1
            q = re.search(r" Q (\S+)", line)
            if q:
                for part in q.group(1).split(";"):
                    sheet, src, dst = part.split("/")[:3]
                    src, dst = rect(src), rect(dst)
                    if sheet == "R":
                        add(137, src, name, dst=dst)
                    elif sheet == "L":
                        add(137, src, name, WIDTH[137], dst=dst)
                    elif sheet == "M":
                        add(set_of(level), src, name, dst=dst)
                    elif sheet == "P":
                        add(132, src, name, dst=dst)
                    elif sheet.startswith("E"):
                        add(ENEMY_SHEETS[int(sheet[1:])], src, name, dst=dst)
            s = re.search(r" S (\S+)", line)
            if s:
                for op in s.group(1).split(";"):
                    m = re.match(r"([CK])([A-Z]+)(\d*)[:>]", op)
                    if not m or m.group(2) not in ("P", "E"):
                        continue
                    f = op.split("/")
                    src, dst = rect(f[1]), rect(f[2] if m.group(1) == "C" else f[3])
                    sheet = 132 if m.group(2) == "P" else ENEMY_SHEETS[int(m.group(3))]
                    add(sheet, src, name, dst=dst)


def draw():
    for line in open(os.path.join(WORK, "draw.txt")):
        m = re.match(r"(\d+) src (\d+) .* srect \(([^)]*)\) .* drect \(([^)]*)\)", line)
        if m:
            add(int(m.group(2)), rect(m.group(3).replace(" ", "")), f"draw level {m.group(1)}", dst=rect(m.group(4).replace(" ", "")))


def movies():
    for path in sorted(glob.glob(os.path.join(WORK, "movies", "*.txt"))):
        name = "movie " + os.path.basename(path)[:-4]
        for line in open(path):
            m = re.match(r"mask (\w+):\w+>\w+ (\S+) \S+ (\S+)", line)
            if not m:
                continue
            pic, src, dst = m.group(1), rect(m.group(2)), rect(m.group(3))
            if pic == "S164":
                add(164, src, name, dst=dst)
            elif pic == "S164r":
                add(164, src, name, WIDTH[164], dst=dst)
            elif pic == "P":
                add(132, src, name, dst=dst)
            elif pic == "R":
                add(137, src, name, dst=dst)


def main():
    scenarios()
    draw()
    movies()
    out = [f"{sheet} {r[0]},{r[1]},{r[2]},{r[3]} {n} {first[(sheet, r)]}" for (sheet, r), n in sorted(seen.items())]
    text = "\n".join(out) + "\n"
    if len(sys.argv) > 1:
        open(sys.argv[1], "w").write(text)
    else:
        sys.stdout.write(text)


if __name__ == "__main__":
    main()
