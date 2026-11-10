"""Summarise enemies in a scenario dump: per enemy, the runs of sub-state
and movement (dx, dy of the rect per frame), the rect range, the robot's
energy changes and the sounds. Usage: python3 enemy_summary.py DUMP [kind]"""
import re
import sys

path = sys.argv[1]
want = int(sys.argv[2]) if len(sys.argv) > 2 else None
tracks, hp, snd = {}, [], []
for line in open(path):
    if line.startswith("#"):
        continue
    f = int(line.split()[0])
    m = re.search(r" hp (-?\d+)", line)
    hp.append((f, int(m.group(1))))
    m = re.search(r" snd ([\d,]+)", line)
    if m:
        snd.append((f, m.group(1)))
    for e in re.finditer(r"E(\d)k(\d+) f(\d+)/(\d+) s(-?\d+) p(-?\d+),(-?\d+),(-?\d+) r(-?\d+),(-?\d+),(-?\d+),(-?\d+) i(-?\d+),(-?\d+),(-?\d+),(-?\d+)", line):
        v = [int(x) for x in e.groups()]
        tracks.setdefault(v[0], []).append((f, v))
for i, tr in sorted(tracks.items()):
    kind = tr[0][1][1]
    if want and kind != want:
        continue
    print(f"enemy {i} kind {kind} params p={tr[0][1][5:8]} first rect {tr[0][1][8:12]}")
    runs, prev = [], None
    for (f, v), (f2, v2) in zip(tr, tr[1:]):
        key = (v2[4], v2[9] - v[9], v2[8] - v[8], v2[2], v2[3])   # sub, dx, dy, flags
        if runs and runs[-1][1] == key:
            runs[-1][2] += 1
        else:
            runs.append([f2, key, 1])
    print("   runs (frame: sub dx dy flag/vis x count):",
          " ".join(f"{r[0]}:{r[1][0]} {r[1][1]:+d}{r[1][2]:+d} {r[1][3]}/{r[1][4]}x{r[2]}" for r in runs[:40]))
    xs = [v[9] for _, v in tr]; ys = [v[8] for _, v in tr]
    print(f"   left {min(xs)}..{max(xs)}, top {min(ys)}..{max(ys)}; source rects {sorted(set(tuple(v[12:16]) for _, v in tr))[:12]}")
changes = [(f, h) for (f, h), (_, h0) in zip(hp[1:], hp) if h != h0]
print("robot energy changes:", changes[:20])
print("sounds:", snd[:20])
