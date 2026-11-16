"""Sammy the Cyclebot: run its level build in Unicorn as New Game does
(seg2:0x50f2: CODE 1 0x622a clears the level, 0x6446 the robot's record,
level number into -0x1648,
CODE 4 0x2d9c builds it), record which globals the build writes, and
compare them with a dump of the running original (MAME, drive.lua's
`dump -0x2000,8192,FILE` taken in that level).

Usage: python3 -I re/tools/sammy_levels.py LEVEL [MAME_DUMP]
       python3 -I re/tools/sammy_levels.py --calls [LEVEL ...]
       python3 -I re/tools/sammy_levels.py --writes [--seeds N] [--preset game|entered] [LEVEL ...]
  without a dump: the written globals as runs of bytes (A5 offset, hex)
  with a dump: per run equal / differing with its table, and the differing
               bytes (--brief: only the summary line)
  --calls: per level (default 1..110) its name, the world's values and
           every builder call with its word arguments in Pascal order
  --writes [--seeds N] [--preset game|entered] [LEVEL ...]: per seed
           (1..N, default 1) and level every byte the clear, the reset and
           the build write into the level's tables (for
           tests/diff_sammy_levels.rs); --preset: in a game under way
           (preset_before_clear, preset_after_reset)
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


# The builders the level scripts call, all in CODE 5 (NOTES-Sammy.md).
BUILDERS = [0x2888, 0x2924, 0x297E, 0x2A58, 0x2AA8, 0x2BCE, 0x2CDC, 0x2D80,
            0x3122, 0x31AE, 0x31E2, 0x60BA, 0x6144]


def argument_bytes(m, offset):
    """The bytes of arguments a Pascal routine of CODE 5 pops, from its end:
    `movea.l (a7)+,a0; addq.w #n,a7 | lea n(a7),a7; jmp (a0)`, or
    `move.l (a7)+,(a7); rts` for four bytes (plain rts: none)."""
    code = bytes(m.uc.mem_read(m.address(5, 0), m.segments[5]))
    at = offset + 4
    while at < len(code) - 6:
        word, following = struct.unpack(">HH", code[at:at + 4])
        if word == 0x205F:                       # movea.l (a7)+, a0
            if following & 0xF1FF == 0x504F:     # addq.w #n, a7
                return ((following >> 9) & 7) or 8
            if following == 0x4FEF:              # lea n(a7), a7
                return struct.unpack(">h", code[at + 4:at + 6])[0]
            if following == 0x4ED0:              # jmp (a0)
                return 0
        if word == 0x2E9F and following == 0x4E75:   # move.l (a7)+, (a7); rts
            return 4
        if word == 0x4E75:                       # rts
            return 0
        at += 2
    raise ValueError(f"no end found for CODE 5 {offset:#x}")


def record_calls(m):
    """m.calls gets (builder offset, [word arguments in Pascal order])."""
    from unicorn import UC_HOOK_CODE
    m.calls = []
    for offset in BUILDERS:
        size = argument_bytes(m, offset)

        def hook(uc, address, _size, _user, offset=offset, size=size):
            sp = uc.reg_read(UC_M68K_REG_A7)
            words = struct.unpack(f">{size // 2}h", uc.mem_read(sp + 4, size))
            m.calls.append((offset, list(reversed(words))))
        address = m.address(5, offset)
        m.uc.hook_add(UC_HOOK_CODE, hook, begin=address, end=address)


def preset_before_clear(m):
    """--preset game: the level before left its lock (holding wall 1) and
    something in every field the clear (CODE 1 0x622a) touches."""
    m.g8(-0x1642, 1)
    m.g8(-0x1640, 0)
    m.g16(-0x1634, 1)
    m.g16(-0x1644, 7)
    for i in range(1, 7):
        m.g8(-0x1680 + 8 * i, 1)
    for i in range(1, 13):
        m.g8(-0x1496 + 12 * i, 1)
    for i in range(1, 6):
        at = -0x936 + 18 * i
        m.g8(at, 1)
        m.g8(at + 1, 1)
    for i in range(1, 11):
        at = -0x1446 + 76 * i
        m.g8(at, 1)
        m.g8(at + 0x8, 1)
        m.g8(at + 0x2A, 1)
        for field in (0xA, 0xC, 0xE, 0x2C, 0x2E, 0x30):
            m.g16(at + field, 7)
        at = -0x1600 + 34 * i
        m.g8(at, 1)
        m.g8(at + 0x12, 1)
        m.g8(at + 0x1A, 1)
        for field in (0x14, 0x16, 0x18, 0x1C, 0x1E, 0x20):
            m.g16(at + field, 7)
        m.g8(-0x110A + 8 * i, 1)
    for i in range(1, 6):
        m.g8(-0x10D8 + 38 * i, 1)
        at = -0xF9C + 276 * i
        m.g8(at, 1)
        m.g8(at + 1, 1)
    for i in range(1, 8):
        at = -0x1028 + 52 * i
        m.g8(at, 1)
        m.g8(at + 2, 1)
        for field in range(4, 0x1E, 2):
            m.g16(at + field, 7)


def preset_after_reset(m, preset):
    """--preset game: a game under way - every level solved, every even
    item, wall and enemy gone, a combination drawn and partly entered.
    --preset entered: steps entered but no combination drawn."""
    if preset == "entered":
        for i in range(1, 9):
            m.g16(-0x1632 + 2 * i, 3)
        return
    for level in range(1, 111):
        m.g8(-0x1DC3 + level, 1)
        for i in range(2, 13, 2):
            m.g8(-0x227F + 12 * level + i, 0)
        for i in range(2, 11, 2):
            m.g8(-0x1D69 + 10 * level + i, 0)
        for i in range(2, 8, 2):
            m.g8(-0x259B + 8 * level + i, 0)
    for i in range(1, 9):
        m.g16(-0x1618 + 2 * i, 2)
        m.g16(-0x1632 + 2 * i, 3)


def build(level, seed=1, preset=None):
    """New Game's build of `level`: the clear, New Game's reset, the build.
    Returns the machine and the written A5 offsets (sorted). preset: a
    game under way instead of a new one (preset_* above; their own writes,
    made from Python, are not among the written)."""
    m = Machine(os.path.join(WORK, "app"))
    record_calls(m)
    m.seed = seed
    m.stub_random()
    written = set()

    def set_rect_recorded(m):
        # the stub writes from Python, which Unicorn's write hook does not see
        rect_address = struct.unpack(">I", m.uc.mem_read(m.uc.reg_read(UC_M68K_REG_A7) + 8, 4))[0]
        set_rect(m)
        offset = rect_address - A5
        written.update(o for o in range(offset, offset + 8) if DUMP_START <= o < 0)

    for seg, off in trap_sites("SetRect"):
        m.stub_trap(seg, off, set_rect_recorded)

    def on_write(uc, access, address, size, value, _):
        offset = address - A5
        if DUMP_START <= offset < 0:
            written.update(range(offset, offset + size))

    m.uc.hook_add(UC_HOOK_MEM_WRITE, on_write)
    if preset == "game":
        preset_before_clear(m)
    m.call_pascal(1, 0x622A, [(">I", A5 - 0x1678)])      # clear the level's tables
    m.call_pascal(1, 0x6446, [(">I", A5 - 0x1818)])      # and the robot's record
    if preset:
        preset_after_reset(m, preset)
    m.g8(-0x8CA, 1)
    m.g16(-0x1648, level)
    m.call_pascal(4, 0x2D9C, [(">I", A5 - 0x8C4)])       # build it
    return m, sorted(o for o in written if DUMP_START <= o < 0)


# The level's tables (first byte of record 1, record size, records, name),
# from the builders' code; the robot's record and other state above them.
# Capacities from CODE 1 0x622a (the clear).
TABLES = [
    (-0x1818, 0x198, 1, "robot"),
    (-0x1680 + 8, 8, 6, "wire"),
    (-0x1648, 0x42, 1, "level and lock"),
    (-0x1600 + 34, 34, 10, "platform"),
    (-0x1496 + 12, 12, 12, "item"),
    (-0x1446 + 76, 76, 10, "wall"),
    (-0x110A + 8, 8, 10, "ladder"),
    (-0x10D8 + 38, 38, 5, "mover"),
    (-0x1028 + 52, 52, 7, "enemy"),
    (-0xF9C + 276, 276, 5, "teleporter"),
    (-0x936 + 18, 18, 5, "note"),
]
# What the level build fills: the tables above but the robot.
LEVEL_TABLES = [t for t in TABLES if t[3] != "robot"]


def in_level_tables(offset):
    return any(first <= offset < first + size * count for first, size, count, _ in LEVEL_TABLES)


def table_of(offset):
    """'platform 3 +6' for an A5 offset inside a table, else ''."""
    for first, size, count, name in TABLES:
        if first <= offset < first + size * count:
            index, field = divmod(offset - first, size)
            return f"{name} {index + 1} +{field:#x}" if count > 1 else f"{name} +{field:#x}"
    return ""


def runs(offsets):
    """Contiguous runs of offsets: [(first, last)]."""
    out = []
    for o in offsets:
        if out and o == out[-1][1] + 1:
            out[-1][1] = o
        else:
            out.append([o, o])
    return out


def print_calls(levels):
    for level in levels:
        m, _ = build(level)
        name = m.read(-0x7BE, 36)
        print(level, repr(name[1:1 + name[0]].decode("mac_roman")),
              "-0x1644", m.g16(-0x1644), "-0x1646", m.g16(-0x1646),
              "set", m.g16(-0x8C4), "-0x6be", m.g32(-0x6BE))
        for offset, words in m.calls:
            print(f"   call {offset:x}", words)


def print_writes(levels, seeds, preset=None):
    """Per seed and level every byte the clear, New Game's reset and the
    build write into the level's tables, as runs: `-0xOFF hex` (the values
    after the build)."""
    for seed in seeds:
        for level in levels:
            m, written = build(level, seed, preset=preset)
            print(f"level {level} seed {seed}" + (f" preset {preset}" if preset else ""))
            for first, last in runs([o for o in written if in_level_tables(o)]):
                print(f"  -{-first:#x} {m.read(first, last - first + 1).hex()}")


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    if sys.argv[1] == "--writes":
        seeds = [1]
        if "--seeds" in sys.argv:
            at = sys.argv.index("--seeds")
            seeds = range(1, int(sys.argv[at + 1]) + 1)
            del sys.argv[at:at + 2]
        preset = None
        if "--preset" in sys.argv:
            at = sys.argv.index("--preset")
            preset = sys.argv[at + 1]
            del sys.argv[at:at + 2]
        print_writes([int(a) for a in sys.argv[2:]] or range(1, 111), seeds, preset)
        return
    if sys.argv[1] == "--calls":
        print_calls([int(a) for a in sys.argv[2:]] or range(1, 111))
        return
    brief = "--brief" in sys.argv
    if brief:
        sys.argv.remove("--brief")
    level = int(sys.argv[1])
    m, written = build(level)
    dump = open(sys.argv[2], "rb").read() if len(sys.argv) > 2 else None
    equal = differ = 0
    differing_tables = set()
    for first, last in runs(written):
        ours = m.read(first, last - first + 1)
        if dump is None:
            print(f"-{-first:#x} .. -{-last:#x}  {ours.hex()}")
            continue
        theirs = dump[first - DUMP_START:last - DUMP_START + 1]
        if ours == theirs:
            equal += len(ours)
            if not brief:
                print(f"-{-first:#x} .. -{-last:#x}  equal ({len(ours)} bytes)  {table_of(first)}")
        else:
            differ += sum(a != b for a, b in zip(ours, theirs))
            differing_tables.add(table_of(first).split(" +")[0] or f"-{-first:#x}")
            if not brief:
                print(f"-{-first:#x} .. -{-last:#x}  DIFFER  {table_of(first)}\n"
                      f"    unicorn {ours.hex()}\n    mame    {theirs.hex()}")
    if dump is not None:
        print(f"level {level}: {equal} bytes in equal runs, {differ} bytes differing"
              + (f" (in: {', '.join(sorted(differing_tables))})" if differing_tables else ""))


if __name__ == "__main__":
    main()
