"""Run the original's level builder (seg5:0) in Unicorn and record what it
writes into the globals, level by level.

Usage: python3 -I re/tools/emu_levels.py [level ...]   (default 1..50)
Prints per level: name, background ppat, platform set PICT, -0x650, every
builder call with its word arguments in Pascal order, and the tables after
the build (see NOTES.md, "Levels"). Random (enemy chances) is Park-Miller
from seed 1.
"""
import os
import struct
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOLS = os.environ.get("OURO_TOOLS", os.path.join(ROOT, "..", "ouro-tools"))
sys.path.insert(0, os.path.join(TOOLS, "re"))
from machine import A5, Machine  # noqa: E402
from unicorn import UC_HOOK_MEM_WRITE  # noqa: E402
from unicorn.m68k_const import UC_M68K_REG_A7  # noqa: E402
import re  # noqa: E402

WORK = os.path.join(ROOT, "re", "work", "app")
DIS = os.path.join(ROOT, "re", "work", "dis")


def trap_sites(name):
    """(segment, offset) of every call of a trap, from re/work/dis/seg*.s."""
    sites = []
    for seg in range(1, 6):
        for line in open(os.path.join(DIS, f"seg{seg}.s")):
            m = re.match(r"\s*([0-9a-f]+) _" + name + r"\b", line)
            if m:
                sites.append((seg, int(m.group(1), 16)))
    return sites


def set_rect(m):
    """SetRect(VAR r; left, top, right, bottom), Pascal: callee pops 12 bytes."""
    sp = m.uc.reg_read(UC_M68K_REG_A7)
    bottom, right, top, left, r = struct.unpack(">hhhhI", m.uc.mem_read(sp, 12))
    m.uc.mem_write(r, struct.pack(">hhhh", top, left, bottom, right))
    m.uc.reg_write(UC_M68K_REG_A7, sp + 12)


def machine(seed=1):
    m = Machine(WORK)
    m.seed = seed
    m.stub_random()
    for seg, off in trap_sites("SetRect"):
        m.stub_trap(seg, off, set_rect)
    return m


BUILDERS = [0x496e, 0x49ca, 0x4a14, 0x4ac0, 0x4b84, 0x4c28, 0x4ea2]


def pop_size(offset):
    """Argument bytes a Pascal routine of seg5 pops: from its epilogue
    `movea.l (a7)+, a0; addq.w #n, a7 | lea.l n(a7), a7; jmp (a0)`."""
    for line in open(os.path.join(DIS, "seg5.s")):
        m = re.match(r"\s*([0-9a-f]+) (.*)", line)
        if not m or int(m.group(1), 16) <= offset:
            continue
        ins = m.group(2)
        a = re.match(r"(?:addq\.w\s+#\$|lea\.l\s+\$)([0-9a-f]+)(?:, a7|\(a7\), a7)", ins)
        if a:
            n = int(a.group(1), 16)
        if ins.startswith("jmp      (a0)"):
            return n
    raise ValueError(offset)


def record_calls(m):
    """Hook the builders: m.calls gets (routine, [word args in Pascal order])."""
    from unicorn import UC_HOOK_CODE
    from machine import SEG_BASE, SEG_SIZE
    m.calls = []
    for off in BUILDERS:
        n = pop_size(off)

        def hook(uc, addr, size, _, off=off, n=n):
            sp = uc.reg_read(UC_M68K_REG_A7)
            words = struct.unpack(">%dh" % (n // 2), uc.mem_read(sp + 4, n))
            m.calls.append((off, list(reversed(words))))
        a = SEG_BASE + 5 * SEG_SIZE + off
        m.uc.hook_add(UC_HOOK_CODE, hook, begin=a, end=a)


def build(level, seed=1, previous=None):
    """previous: None = pass -0x856 as the VAR argument (it then holds the
    set id when the items are built, as New Game's first build); a number
    = set -0x856 to it and pass a scratch word (as seg2:0x1222 does)."""
    m = machine(seed)
    record_calls(m)
    writes = {}

    def on_write(uc, access, addr, size, value, _):
        off = addr - A5
        if -0x2000 < off < 0:
            for i in range(size):
                writes[off + i] = True

    m.uc.hook_add(UC_HOOK_MEM_WRITE, on_write)
    m.g16(-0xc7c, level)
    if previous is None:
        m.call_pascal(5, 0, [(">I", A5 - 0x856)])
    else:
        m.g16(-0x856, previous)
        m.call_pascal(5, 0, [(">I", A5 - 0x1000)])
    return m, sorted(writes)


def rect(m, off):
    return struct.unpack(">hhhh", m.read(off, 8))  # top, left, bottom, right


def tables(m):
    """The level tables after seg5:0 (capacities from seg1:0x55de)."""
    t = {"platforms": [], "teleporters": [], "enemies": [], "items": [],
         "t4a14": [], "t49ca": [], "t4b84": []}
    for i in range(1, 11):
        b = -0xc8a + 18 * i
        if m.g8(b):
            t["platforms"].append(dict(i=i, type=m.g8(b + 1) & 0xFF, x1=m.g16(b + 2), x2=m.g16(b + 4),
                                       y=m.g16(b + 6), f8=m.g16(b + 8), f10=m.g16(b + 10), f12=m.g16(b + 12)))
    for i in range(1, 4):
        b = -0x8dc + 18 * i
        if m.g8(b + 1):
            t["teleporters"].append(dict(i=i, dest=m.g16(b + 2), f4=m.g16(b + 4), f6=m.g16(b + 6),
                                         platform=m.g16(b + 8), rect=rect(m, b + 10)))
    for i in range(1, 8):
        b = -0xa5a + 50 * i
        if m.g8(b):
            t["enemies"].append(dict(i=i, kind=m.g16(b + 4), flag=m.g8(b + 1) & 0xFF, f6=m.g16(b + 6),
                                     f8=m.g16(b + 8), f10=m.g16(b + 10), rect=rect(m, b + 14)))
    for i in range(1, 7):
        b = -0xbd0 + 12 * i
        if m.g8(b):
            t["items"].append(dict(i=i, kind=m.g16(b + 2), rect=rect(m, b + 4)))
    for i in range(1, 11):
        b = -0xb84 + 8 * i
        if m.g8(b):
            t["t4a14"].append(dict(i=i, f1=m.g8(b + 1) & 0xFF, f2=m.g16(b + 2), f4=m.g16(b + 4), f6=m.g16(b + 6)))
        b = -0xb34 + 8 * i
        if m.g8(b):
            t["t4b84"].append(dict(i=i, f2=m.g16(b + 2), f4=m.g16(b + 4), f6=m.g16(b + 6)))
    for i in range(1, 6):
        b = -0xb00 + 36 * i
        if m.g8(b):
            t["t49ca"].append(dict(i=i, f1=m.g8(b + 1) & 0xFF, f1a=m.g16(b + 0x1a), f1c=m.g16(b + 0x1c),
                                   f1e=m.g16(b + 0x1e), f20=m.g16(b + 0x20), f22=m.g16(b + 0x22)))
    return t


def report(lv, m):
    name = m.read(-0x750, 36)
    print(lv, repr(name[1:1 + name[0]].decode("mac_roman")), "ppat", m.g16(-0xc7a),
          "set", m.g16(-0x856) if m.g16(-0x856) > 100 else 0, "-0x650", m.g32(-0x650))
    for off, args in m.calls:
        print("   call %x" % off, args)
    for name, rows in tables(m).items():
        for r in rows:
            print("   ", name, r)


if __name__ == "__main__" and sys.argv[1:2] == ["--seeds"]:
    # emu_levels.py --seeds N: every level with seeds 2..N and once with
    # -0x856 = the level itself (seed 1); "# seed S previous P" before each
    for seed in range(2, int(sys.argv[2]) + 1):
        for lv in range(1, 51):
            m, _ = build(lv, seed)
            print(f"# seed {seed} previous set")
            report(lv, m)
    for lv in range(1, 51):
        m, _ = build(lv, 1, previous=lv)
        print(f"# seed 1 previous {lv}")
        report(lv, m)
elif __name__ == "__main__":
    levels = [int(a) for a in sys.argv[1:]] or list(range(1, 51))
    for lv in levels:
        m, offs = build(lv)
        name = m.read(-0x750, 36)
        print(lv, repr(name[1:1 + name[0]].decode("mac_roman")), "ppat", m.g16(-0xc7a),
              "set", m.g16(-0x856), "-0x650", m.g32(-0x650))
        for off, args in m.calls:
            print("   call %x" % off, args)
        for name, rows in tables(m).items():
            for r in rows:
                print("   ", name, r)
