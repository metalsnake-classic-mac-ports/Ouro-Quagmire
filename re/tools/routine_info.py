"""Summarise routines of the original from the disassembly (re/work/dis):
size, Toolbox traps, calls, level tables and the globals used most.

Usage: python3 -I re/tools/routine_info.py SEG:OFF [SEG:OFF ...]
A routine runs from its `link` to the next `link` in the segment.
"""
import collections
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DIS = os.path.join(ROOT, "re", "work", "dis")
TABLES = {"platform": (-0xc8a, 18, 11), "teleporter": (-0x8dc, 18, 4), "enemy": (-0xa5a, 50, 8),
          "item": (-0xbd0, 12, 7), "mover": (-0xb00, 36, 6), "wall": (-0xb84, 8, 11),
          "ladder": (-0xb34, 8, 11), "obj8a2": (-0x8a2, 14, 5)}


def lines(seg):
    out = []
    for line in open(os.path.join(DIS, f"seg{seg}.s")):
        m = re.match(r"\s*([0-9a-f]+) (.*)", line)
        if m:
            out.append((int(m.group(1), 16), m.group(2)))
    return out


def table_of(v):
    for name, (base, size, n) in TABLES.items():
        if base <= v < base + size * n:
            return f"{name}+{(v - base) % size:#x}"
    return None


def info(seg, start):
    ls = lines(seg)
    starts = sorted(a for a, t in ls if t.startswith("link.w"))
    nxt = next((a for a in starts if a > start), 1 << 20)
    body = [(a, t) for a, t in ls if start <= a < nxt]
    traps = collections.Counter(x for _, t in body for x in re.findall(r"_[A-Z][A-Za-z0-9]*", t))
    calls = collections.Counter()
    for _, t in body:
        m = re.search(r"jsr\s+\$([0-9a-f]+)\(pc\)", t)
        if m:
            calls[f"{seg}:{m.group(1)}"] += 1
        m = re.search(r"; CODE (\d) 0x([0-9a-f]+)", t)
        if m:
            calls[f"{m.group(1)}:{m.group(2)}"] += 1
    glob = collections.Counter(re.findall(r"-\$([0-9a-f]+)\(a5\)", " ".join(t for _, t in body)))
    tabs = collections.Counter()
    for _, t in body:
        for v in re.findall(r"#\$(f[0-9a-f]{3})\b", t):
            name = table_of(int(v, 16) - 0x10000)
            if name:
                tabs[name] += 1
    return nxt - start, traps, calls, glob, tabs


if __name__ == "__main__":
    for arg in sys.argv[1:]:
        seg, off = arg.split(":")
        size, traps, calls, glob, tabs = info(int(seg), int(off, 16))
        print(f"== {arg} ({size} bytes)")
        print("   traps:", dict(traps.most_common()))
        print("   calls:", dict(calls.most_common()))
        print("   tables:", dict(tabs.most_common()))
        print("   globals:", ", ".join(f"-{g}x{n}" for g, n in glob.most_common(14)))
