"""Sammy the Cyclebot: run its level build in Unicorn as New Game does
(seg2:0x50f2: CODE 1 0x622a clears the level, 0x6446 the robot's record,
level number into -0x1648,
CODE 4 0x2d9c builds it), record which globals the build writes, and
compare them with a dump of the running original (MAME, drive.lua's
`dump -0x2000,8192,FILE` taken in that level).

Usage: python3 -I re/tools/sammy_levels.py LEVEL [MAME_DUMP]
  without a dump: the written globals as runs of bytes (A5 offset, hex)
  with a dump: per run equal / differing, and the differing bytes
Random (enemies placed by chance) is Park-Miller from seed 1 here and
the clock's in the original: such runs may differ.
"""
import os
import re
import struct
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOLS = os.environ.get("OURO_TOOLS", os.path.join(ROOT, "..", "ouro-tools"))
sys.path.insert(0, os.path.join(TOOLS, "re"))
from machine import A5, Machine  # noqa: E402
from unicorn import UC_HOOK_MEM_WRITE  # noqa: E402
from unicorn.m68k_const import UC_M68K_REG_A7  # noqa: E402

WORK = os.path.join(ROOT, "re", "work", "sammy")
DUMP_START = -0x2000  # the dump's first byte, relative to A5


def trap_sites(name):
    """(segment, offset) of every call of a trap in Sammy's disassembly."""
    sites = []
    for seg in range(1, 8):
        path = os.path.join(WORK, "dis", f"seg{seg}.s")
        if not os.path.exists(path):
            continue
        for line in open(path):
            found = re.match(r"\s*([0-9a-f]+) _" + name + r"\b", line)
            if found:
                sites.append((seg, int(found.group(1), 16)))
    return sites


def set_rect(m):
    """SetRect(VAR r; left, top, right, bottom), Pascal: callee pops 12 bytes."""
    sp = m.uc.reg_read(UC_M68K_REG_A7)
    bottom, right, top, left, rect_address = struct.unpack(">hhhhI", m.uc.mem_read(sp, 12))
    m.uc.mem_write(rect_address, struct.pack(">hhhh", top, left, bottom, right))
    m.uc.reg_write(UC_M68K_REG_A7, sp + 12)


def build(level, seed=1):
    """New Game's build of `level`; returns the machine and the written
    A5 offsets (sorted)."""
    m = Machine(os.path.join(WORK, "app"))
    m.seed = seed
    m.stub_random()
    for seg, off in trap_sites("SetRect"):
        m.stub_trap(seg, off, set_rect)
    written = set()

    def on_write(uc, access, address, size, value, _):
        offset = address - A5
        if DUMP_START <= offset < 0:
            written.update(range(offset, offset + size))

    m.uc.hook_add(UC_HOOK_MEM_WRITE, on_write)
    m.call_pascal(1, 0x622A, [(">I", A5 - 0x1678)])      # clear the level's tables
    m.call_pascal(1, 0x6446, [(">I", A5 - 0x1818)])      # and the robot's record
    m.g8(-0x8CA, 1)
    m.g16(-0x1648, level)
    m.call_pascal(4, 0x2D9C, [(">I", A5 - 0x8C4)])       # build it
    return m, sorted(o for o in written if DUMP_START <= o < 0)


def runs(offsets):
    """Contiguous runs of offsets: [(first, last)]."""
    out = []
    for o in offsets:
        if out and o == out[-1][1] + 1:
            out[-1][1] = o
        else:
            out.append([o, o])
    return out


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    level = int(sys.argv[1])
    m, written = build(level)
    dump = open(sys.argv[2], "rb").read() if len(sys.argv) > 2 else None
    equal = differ = 0
    for first, last in runs(written):
        ours = m.read(first, last - first + 1)
        if dump is None:
            print(f"-{-first:#x} .. -{-last:#x}  {ours.hex()}")
            continue
        theirs = dump[first - DUMP_START:last - DUMP_START + 1]
        if ours == theirs:
            equal += len(ours)
            print(f"-{-first:#x} .. -{-last:#x}  equal ({len(ours)} bytes)")
        else:
            differ += sum(a != b for a, b in zip(ours, theirs))
            print(f"-{-first:#x} .. -{-last:#x}  DIFFER\n    unicorn {ours.hex()}\n    mame    {theirs.hex()}")
    if dump is not None:
        print(f"{equal} bytes in equal runs, {differ} bytes differing")


if __name__ == "__main__":
    main()
