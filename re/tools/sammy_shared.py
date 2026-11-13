"""Which of Quagmire's routines behave the same in Sammy the Cyclebot: the
routine map's pairs (re/sammy/routine-map.md, its JSON in
re/work/sammy/map.json) run in lockstep in both originals on the same
random data (ouro-tools/re/lockstep.py). A pair that never differs is the
evidence for sharing the port's routine (NOTES-Sammy.md, "Plan for the
shared core", step 2): the port equals Quagmire's original (its own
differential tests), Quagmire's equals Sammy's (this).

Usage: python3 -I re/tools/sammy_shared.py [--runs N] [--all] [--plant SEG:OFF:HEX] [ROUTINE ...]
  ROUTINE  a Quagmire address (2:0x4cc4) or a port name (crawler);
           default: the pairs the map calls same or constants only whose
           Quagmire routine the port's core has
  --all    every matched pair, changed ones too (to see where they part)
  --plant  write bytes into Sammy's code first (a planted bug: the run
           must then differ)
"""
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOLS = os.environ.get("OURO_TOOLS", os.path.join(ROOT, "..", "ouro-tools"))
sys.path.insert(0, os.path.join(TOOLS, "re"))
sys.path.insert(0, os.path.join(ROOT, "re", "tools"))

from lockstep import compare  # noqa: E402
from machine import Machine  # noqa: E402
import toolbox  # noqa: E402

W = os.path.join(ROOT, "re", "work")


def own_toolbox():
    """A copy of toolbox.py of its own: its SANE state (rounding, flags)
    is module-level, and the two machines must not share it."""
    import importlib.util
    spec = importlib.util.spec_from_file_location("toolbox_copy", toolbox.__file__)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def machines():
    q = Machine(os.path.join(W, "app"))
    s = Machine(os.path.join(W, "sammy", "app"))
    tq, ts = own_toolbox(), own_toolbox()
    tq.install(q, tq.Input(), os.path.join(W, "dis"))
    ts.install(s, ts.Input(), os.path.join(W, "sammy", "dis"))
    for m in (q, s):
        try:
            m.stub_random()
        except AssertionError:
            pass
    return q, s


def arg_bytes(m, key):
    """The bytes of arguments a Pascal routine pops (its end: movea.l
    (a7)+,a0; addq/lea n(a7),a7; jmp (a0) - or rts: none)."""
    import struct
    seg, off = at(key)
    code = bytes(m.uc.mem_read(m.address(seg, 0), m.segments[seg]))
    i = off + 2
    while i < len(code) - 8:
        w = struct.unpack(">H", code[i:i + 2])[0]
        if w == 0x4E56:                      # the next routine
            break
        if w == 0x205F:                      # movea.l (a7)+,a0
            n = struct.unpack(">H", code[i + 2:i + 4])[0]
            if n & 0xF1FF == 0x504F:         # addq.w #q,a7
                return ((n >> 9) & 7) or 8
            if n == 0x4FEF:                  # lea d16(a7),a7
                return struct.unpack(">h", code[i + 4:i + 6])[0]
            if n == 0x4ED0:                  # jmp (a0)
                return 0
        if w == 0x4E75:                      # rts
            return 0
        i += 2
    return None


def changed_callees(q, k, pairs):
    """Stubs for the callees of Quagmire's routine k the map pairs with a
    changed routine (tested on their own), so the run goes on past them."""
    import re as _re
    seg, off = at(k)
    out = []
    dis = open(os.path.join(W, "dis", f"seg{seg}.s")).read().split("\n")
    inside = False
    for line in dis:
        m = _re.match(r"\s*([0-9a-f]+) ", line)
        if not m:
            continue
        a = int(m.group(1), 16)
        if a == off:
            inside = True
        elif inside and "link.w   a6" in line:
            break
        if not inside:
            continue
        t = _re.search(r"; CODE (\d+) (0x[0-9a-f]+)", line) or _re.search(r"(?:jsr|bsr\.[bw])\s+\$([0-9a-f]+)$", line)
        if not t:
            continue
        callee = f"{t.group(1)}:{t.group(2)}" if t.lastindex == 2 else f"{seg}:{int(t.group(1), 16):#x}"
        v = pairs.get(callee)
        if v and v["status"] == "changed":
            n = arg_bytes(q, callee)
            if n is not None:
                out.append((at(callee), at(v["b"]), n, callee))
    return out


def at(key):
    seg, off = key.split(":")
    return int(seg), int(off, 16)


def main():
    args = sys.argv[1:]
    runs = 300
    if "--runs" in args:
        i = args.index("--runs")
        runs = int(args[i + 1])
        del args[i : i + 2]
    plant = None
    if "--plant" in args:
        i = args.index("--plant")
        plant = args[i + 1]          # SEG:OFF:HEX - bytes written into Sammy's code (a planted bug)
        del args[i : i + 2]
    every = "--all" in args
    if every:
        args.remove("--all")
    pairs = json.load(open(os.path.join(W, "sammy", "map.json")))["pairs"]
    names = {}
    for line in open(os.path.join(W, "routine_names.tsv")):
        k, n = line.rstrip("\n").split("\t", 1)
        names[k] = n
    chosen = []
    for k, v in pairs.items():
        name = names.get(k, "")
        if args:
            if k in args or (name and name.split()[-1] in args):
                chosen.append(k)
        elif every or (name.startswith("quagmire-core") and v["status"] in ("same", "constants", "same code, other globals/callees")):
            chosen.append(k)
    q, s = machines()
    if plant:
        seg, off, data = plant.split(":")
        s.uc.mem_write(s.address(int(seg), int(off, 16)), bytes.fromhex(data))
    for k in sorted(chosen, key=lambda k: (int(k.split(":")[0]), int(k.split(":")[1], 16))):
        v = pairs[k]
        stubs = changed_callees(q, k, pairs)
        r = compare(q, at(k), s, at(v["b"]), runs=runs, stubs=[x[:3] for x in stubs])
        c = r["counts"]
        ok = {"same", "long", "both fault", "layout", "one memory fault"}
        verdict = ("SAME" if set(c) <= ok and c.get("same") else "DIFFERS" if "differ" in c
                   else "CALLEE" if "differ in a callee" in c else "?")
        print(f"{k:9} {names.get(k, '').split()[-1] if names.get(k) else '':22} -> {v['b']:9} {v['status']:10} "
              f"{verdict:7} {c} reached {r['in_routine']}/{r['routine_instructions']}")
        if stubs:
            print("           callees stubbed (changed in Sammy):", ", ".join(f"{x[3]} {names.get(x[3], '').split()[-1] if names.get(x[3]) else ''}" for x in stubs))
        for d in r["details"][:2]:
            print("          ", d)


if __name__ == "__main__":
    main()
