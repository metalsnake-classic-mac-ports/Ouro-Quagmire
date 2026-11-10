"""Extract the robot's state machine (seg2:0x4d2a) from the disassembly:
the switch over the state -0xd26 (at seg2:0x7816) and, inside a state,
the switch over the sub-state -0xd24; for every case the animation steps
(calls of seg2:0x7a10: next sub-state, source rect in the robot sheet
PICT 137 as left, top, right, bottom, and the deltas added to the
robot's rect left, top, right, bottom) and the other instructions of the
case in order (conditions, state changes, calls), so the case can be
read without the whole listing.

Usage: python3 -I re/tools/robot_anim.py [--brief]
Prints to stdout (re/work/diff/robot_states.txt by convention).
"""
import os
import re
import struct
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DIS = os.path.join(ROOT, "re", "work", "dis", "seg2.s")
CODE = open(os.path.join(ROOT, "re", "work", "app", "code", "seg02.bin"), "rb").read()
END = 0x78ba            # common exit of the state machine

LINES = []
for line in open(DIS):
    m = re.match(r"\s*([0-9a-f]+) (.*)", line)
    if m:
        LINES.append((int(m.group(1), 16), m.group(2).strip()))
INDEX = {a: i for i, (a, _) in enumerate(LINES)}


def switch(at):
    """Parse `[subq.w #k, d0] cmpi.w #n, d0; bcc dflt; add.w d0,d0;
    move.w tbl(pc,d0.w),d0; jmp tbl(pc,d0.w)` at `at`.
    Returns (first value, default address, [case addresses])."""
    i = INDEX[at]
    base = 0
    t = LINES[i][1]
    m = re.match(r"subq\.w\s+#\$([0-9a-f]+), d0", t)
    if m:
        base = int(m.group(1), 16)
        i += 1
    m = re.match(r"cmpi\.w\s+#\$([0-9a-f]+), d0", LINES[i][1])
    if not m or "(pc, d0.w)" not in LINES[i + 3][1]:
        return None
    n = int(m.group(1), 16)
    dflt = int(re.search(r"\$([0-9a-f]+)", LINES[i + 1][1]).group(1), 16)
    tbl = int(re.search(r"\$([0-9a-f]+)\(pc", LINES[i + 3][1]).group(1), 16)
    cases = [tbl + struct.unpack(">h", CODE[tbl + 2 * k:tbl + 2 * k + 2])[0] for k in range(n)]
    return base, dflt, cases


def push_value(t):
    if t.startswith("clr.w") and t.endswith("-(a7)"):
        return 0
    m = re.match(r"move\.w\s+#\$([0-9a-f]+), -\(a7\)", t)
    if m:
        v = int(m.group(1), 16)
        return v - 0x10000 if v & 0x8000 else v
    m = re.match(r"move\.w\s+(.+), -\(a7\)", t)
    return m.group(1) if m else None


def body(at, stop_at_switch=True):
    """Instructions of a case from `at` to its `bra.w END` (or the next
    case label / unconditional bra elsewhere). Animation steps folded."""
    out, pending = [], []
    i = INDEX[at]
    while i < len(LINES):
        a, t = LINES[i]
        if t.startswith("jsr      $7a10(pc)"):
            args = pending[-9:]
            out.append(("anim", a, args))
            pending = []
        else:
            v = push_value(t)
            if v is not None:
                pending.append(v)
            else:
                if pending:
                    out.extend(("push", a, p) for p in pending)
                    pending = []
                out.append(("ins", a, t))
                if t.startswith("bra.w") or t.startswith("bra.b") or t.startswith("rts") or t.startswith("jmp"):
                    break
        i += 1
    return out


def fmt(items):
    lines = []
    for kind, a, x in items:
        if kind == "anim":
            if len(x) == 9 and all(isinstance(v, int) for v in x):
                nxt, l, t, r, b, dl, dt, dr, db = x
                lines.append(f"      {a:5x} ANIM next {nxt:2} src ({l},{t},{r},{b}) d ({dl},{dt},{dr},{db})")
            else:
                lines.append(f"      {a:5x} ANIM {x}")
        elif kind == "push":
            lines.append(f"      {a:5x} push {x}")
        else:
            lines.append(f"      {a:5x} {x}")
    return lines


def main():
    base, dflt, states = switch(0x7816)
    print(f"state switch -0xd26: values {base}..{base + len(states) - 1}, default {dflt:x}")
    for s, at in enumerate(states, base):
        if at == dflt:
            continue
        print(f"\nSTATE {s} (0x{s:x}) at {at:x}")
        sw = None
        i = INDEX[at]
        for k in range(4):       # a few instructions may come before the sub-state switch
            if LINES[i + k][1] == "move.w   -$d24(a5), d0" and LINES[i + k + 1][1].startswith("bra.w"):
                sw = int(re.search(r"\$([0-9a-f]+)", LINES[i + k + 1][1]).group(1), 16)
                pre = LINES[i:i + k]
                break
        parsed = switch(sw) if sw is not None else None
        if parsed:
            for a, t in pre:
                print(f"      {a:5x} {t}")
            sbase, sdflt, subs = parsed
            print(f"   sub-state switch at {sw:x}: values {sbase}..{sbase + len(subs) - 1}, default {sdflt:x}")
            for k, sat in enumerate(subs, sbase):
                if sat == sdflt:
                    continue
                print(f"   SUB {k} at {sat:x}")
                print("\n".join(fmt(body(sat))))
            if sdflt != END:
                print(f"   DEFAULT at {sdflt:x}")
                print("\n".join(fmt(body(sdflt))))
        else:
            print("\n".join(fmt(body(at))))


if __name__ == "__main__":
    main()
