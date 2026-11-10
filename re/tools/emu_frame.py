"""Run Quagmire's game logic frame by frame in Unicorn: New Game, then the
main loop's routines in the order of seg5:0x6b4c, with scripted input.
The base for the whole-frame differential tests.

Usage: python3 -I re/tools/emu_frame.py [frames]
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from emu_levels import ROOT, machine  # noqa: E402
from toolbox import Input, hook_pascal, install, skip  # noqa: E402

SOUNDS = []
PORTS = 0xA00000


def entry(off):
    """Jump table entry for `jsr off(a5)`."""
    return (off - 34) // 8


def setup(seed=1):
    m = machine(seed)
    inp = Input()
    install(m, inp)
    # Sound Tool: PlaySound(id, priority) and "is the channel done" (true)
    hook_pascal(m, entry(0x1ea), 4, lambda mm, a: SOUNDS.append(struct.unpack(">hh", a)))
    hook_pascal(m, entry(0x1da), 0, lambda mm, a: 0x100, result=2)
    # the play window (seg2:0x31f8: 512 x 364, centred) and the offscreen
    # the level is drawn into: GrafPorts with portRect at +0x10
    m.uc.mem_map(PORTS, 0x1000)
    for i, off in enumerate((-0xd34, -0xd94)):
        port = PORTS + 0x200 * i
        m.uc.mem_write(port + 0x10, struct.pack(">4h", 0, 0, 364, 512))
        m.g32(off, port)
    # presentation only: fades, menus, title picture, menu bar region, pattern
    for seg, off, n in ((2, 0x280, 4), (2, 0x2cc, 4), (2, 0x310, 0), (2, 0x274, 0),
                        (2, 0x3f0, 0), (2, 0x202, 0), (2, 0x11c6, 2)):
        skip(m, seg, off, n)
    return m, inp


# default key bindings from "Quagmire Prefs" (seg1:0x4fbe), as characters:
# left, right, down, up, jump, special
KEYS = {-0xeb4: "a", -0xeb2: "d", -0xeb0: "s", -0xeae: "w", -0xeac: " ", -0xeaa: "q"}


def new_game(m):
    """File > New Game: seg2:0x13ba (a hidden teleporter into level 1)."""
    for off, ch in KEYS.items():
        m.g16(off, ord(ch))
    m.call_pascal(2, 0x13ba, [])


def password_continue(m, level, teleporter=2):
    """What Password Continue calls after a right password: seg2:0x1354."""
    m.call_pascal(2, 0x1354, [(">h", level), (">h", teleporter)])


TRUE = (">h", 0x0100)      # a Pascal BOOLEAN argument: the byte in the word's high half


def step(m, inp):
    """One pass of the main loop seg5:0x6b80 (the tick wait left out):
    input, then the game routines in the original's order."""
    m.call_pascal(5, 0x645a, [])
    if m.g8(-0x596) != 0 or m.g8(-0x85c) == 0:      # paused or not playing
        inp.ticks += 1
        return False
    m.call_pascal(2, 0x14f0, [TRUE])
    m.call_pascal(3, 0x948, [])
    if m.g16(-0xd26) == 13 and m.g8(-0xd2a):
        m.g16(-0xd26, 15)
    m.call_pascal(2, 0x4cc4, [])
    m.call_pascal(2, 0x79a4, [(">I", m.a5 - 0xd30)])
    if m.g8(-0x85c):
        m.call_pascal(3, 0xd38, [])
        m.call_pascal(3, 0x40ba, [(">I", m.a5 - 0xc7c)])
        m.call_pascal(3, 0xbbe, [(">I", m.a5 - 0xd30)])
        for off in (0xcdc, 0xc28, 0xede, 0x106c, 0x6b8):
            m.call_pascal(3, off, [])
        m.call_pascal(5, 0x5e7a, [])          # GetPort gives the window: always
    inp.ticks += max(1, m.g16(-0x5b4))
    return True


def robot(m):
    return (m.g16(-0xd26), m.g16(-0xd24), struct.unpack(">4h", m.read(-0xd16, 8)), m.g16(-0xd00))


if __name__ == "__main__":
    frames = int(sys.argv[1]) if len(sys.argv) > 1 else 60
    m, inp = setup()
    m.a5 = __import__("machine").A5
    new_game(m)
    last = None
    for f in range(frames):
        script = {45: {0x02}, 50: set(), 60: {0x31}, 62: set(), 100: {0x02, 0x31}, 103: {0x02}, 125: set()}
        if f in script:
            inp.keys = script[f]       # 0x02 D (right), 0x31 space (jump)
        step(m, inp)
        r = robot(m)
        if r != last:
            print(f, "state", r[0], r[1], "rect", r[2], "health", r[3], "sounds", SOUNDS[-3:])
            last = r
