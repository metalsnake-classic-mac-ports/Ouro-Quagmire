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
from machine import STUB  # noqa: E402
from unicorn.m68k_const import UC_M68K_REG_A7, UC_M68K_REG_D6  # noqa: E402
import toolbox  # noqa: E402
from toolbox import Input, hook_pascal, install, skip  # noqa: E402

SOUNDS = []
QUEUE = [""]
# what the game routines draw this frame (not the sprite pass seg3:0x6b8
# nor the status bar): see draw()
DRAWN = []
LOGGING = [False]
CURRENT = [0]
# the pen of each port: (h, v), size, colour; inside seg2:0x1222 (a level
# entered: its own presentation) nothing is recorded
PEN = {}
QUIET = [0]
PORTS = 0xA00000
SHEET = 0xB00000      # stand-in sheet "pointers" (never dereferenced)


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
    # segment 1 calls PlaySound (seg1:0x4a90) directly too (the enemies of
    # kinds 11-14 and more): its first instruction jumps to the same hook
    k = entry(0x1ea)
    seg, off = m.entries[k]
    m.uc.mem_write(m.address(seg, off), struct.pack(">HI", 0x4EF9, STUB + 0x10 + 2 * k))
    # the play window (seg2:0x31f8: 512 x 364, centred) and the offscreen
    # the level is drawn into: GrafPorts with portRect at +0x10
    m.uc.mem_map(PORTS, 0x1000)
    for i, off in enumerate((-0xd34, -0xd94)):
        port = PORTS + 0x200 * i
        m.uc.mem_write(port + 0x10, struct.pack(">4h", 0, 0, 364, 512))
        m.g32(off, port)
    # what the main program's start-up sets that the game reads: the
    # screen (QuickDraw screenBits.bounds at -0xaa: a 640 x 480 Mac), mouse
    # aiming on (-0x10e), sound on (-0xe1c), WaitNextEvent there (-0x110)
    m.write(-0xaa, struct.pack(">4h", 0, 0, 480, 640))
    # the sprite sheets (bitmaps the drawing only passes to stubbed
    # CopyMask): distinct stand-in values, so the queue names its sheets -
    # robot right/left, movers, projectile (sheet, mask), and per enemy
    # kind k (-0x628 / -0x5f0 + 4 k, copied per enemy by the builder)
    for i, off in enumerate((-0xd70, -0xd74, -0xd78, -0xd7c, -0xd80, -0xd84, -0xd8c, -0xd90)):
        m.g32(off, SHEET + 4 * i)
    for k in range(1, 15):
        m.g32(-0x628 + 4 * k, SHEET + 0x100 + 4 * k)
        m.g32(-0x5f0 + 4 * k, SHEET + 0x200 + 4 * k)
    # the level sets (seg2:0x1af6: -0x650 + 4 k, masks -0x63c + 4 k) - the
    # movers' sheet is set k's (seg2:0x642)
    for k in range(1, 6):
        m.g32(-0x650 + 4 * k, SHEET + 0x300 + 4 * k)
    toolbox.DRAW = draw
    # seg2:0x1222 draws the new level: not recorded (the port rebuilds the
    # picture from `Game::picture`)
    from unicorn import UC_HOOK_CODE
    ret = []

    def enter(uc, a, size, _):
        ret.append(struct.unpack(">I", uc.mem_read(uc.reg_read(UC_M68K_REG_A7), 4))[0])
        QUIET[0] += 1
        uc.hook_add(UC_HOOK_CODE, leave, begin=ret[-1], end=ret[-1])

    def leave(uc, a, size, _):
        if ret and a == ret[-1] and QUIET[0]:
            ret.pop()
            QUIET[0] -= 1
    t = m.address(2, 0x1222)
    m.uc.hook_add(UC_HOOK_CODE, enter, begin=t, end=t)
    m.g8(-0x10e, 1)
    m.g8(-0xe1c, 1)
    m.g8(-0x110, 1)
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


def start_level(m, level, teleporter=1, platform=1):
    """New Game, but into any level: what seg2:0x13ba does, with the hidden
    teleporter (seg5:0x4ea2(1, x 0, platform 0, dest, a, b)) leading to
    `level`, its teleporter `teleporter` on platform `platform`."""
    for off, ch in KEYS.items():
        m.g16(off, ord(ch))
    m.g16(-0x5b4, 2)
    m.write(-0x59e, struct.pack(">f", struct.unpack(">f", struct.pack(">f", 0.2))[0]))
    m.g16(-0xc7c, 5)
    m.g16(-0x856, 0)
    m.g8(-0x85c, 1)
    m.call_pascal(5, 0x4ea2, [(">h", 1), (">h", 0), (">h", 0), (">h", level),
                              (">h", teleporter), (">h", platform)])
    m.call_pascal(1, 0x5736, [(">I", m.a5 - 0xd30)])
    m.call_pascal(2, 0x1222, [(">h", 1)])


def password_continue(m, level, teleporter=2):
    """What Password Continue calls after a right password: seg2:0x1354."""
    m.call_pascal(2, 0x1354, [(">h", level), (">h", teleporter)])


TRUE = (">h", 0x0100)      # a Pascal BOOLEAN argument: the byte in the word's high half


def sheet_name(m, bits):
    """A sheet by the address of its bits (port + 2)."""
    names = {m.g32(-0xd94) + 2: "O", m.g32(-0xd34) + 2: "W", m.g32(-0xd74) + 2: "R", m.g32(-0xd90) + 2: "P",
             m.g32(-0xd8c) + 2: "PM"}
    names.update({SHEET + 0x100 + 4 * k + 2: f"E{k}" for k in range(1, 15)})
    names.update({SHEET + 0x200 + 4 * k + 2: f"EM{k}" for k in range(1, 15)})
    names.update({SHEET + 0x300 + 4 * k + 2: f"S{k}" for k in range(1, 6)})
    return names.get(bits, f"?{bits:x}")


def draw(m, name, args):
    """Record a drawing trap while LOGGING (not inside seg2:0x1222): per
    call the target (O the level offscreen, W the window) and its
    arguments, rects as top,left,bottom,right. The pen calls are folded
    into the lines: L<port>/h1,v1,h2,v2/pen w,h/colour (ForeColor's
    number, or r,g,b)."""
    if name == "SetPort":
        CURRENT[0] = args[0]
        return
    port = "O" if CURRENT[0] == m.g32(-0xd94) else ("W" if CURRENT[0] == m.g32(-0xd34) else f"?{CURRENT[0]:x}")
    pen = PEN.setdefault(port, {"at": (0, 0), "size": (1, 1), "color": "33"})
    if name == "MoveTo":
        pen["at"] = args
    elif name == "PenSize":
        pen["size"] = args
    elif name == "PenNormal":
        pen["size"] = (1, 1)
    elif name == "ForeColor":
        pen["color"] = str(args[0])
    elif name == "RGBForeColor":
        pen["color"] = ",".join(str(v) for v in struct.unpack(">3H", m.uc.mem_read(args[0], 6)))
    if not LOGGING[0] or QUIET[0]:
        if name == "LineTo":
            pen["at"] = args
        return
    rect = lambda a: ",".join(str(v) for v in struct.unpack(">4h", m.uc.mem_read(a, 8)))
    if name == "CopyBits":
        src, dst, sr, dr, mode, rgn = args
        DRAWN.append(f"C{sheet_name(m, src)}>{sheet_name(m, dst)}/{rect(sr)}/{rect(dr)}/{mode}")
    elif name == "CopyMask":
        src, mask, dst, sr, mr, dr = args
        DRAWN.append(f"K{sheet_name(m, src)}:{sheet_name(m, mask)}>{sheet_name(m, dst)}/{rect(sr)}/{rect(mr)}/{rect(dr)}")
    elif name in ("EraseRect", "PaintRect", "FrameRect"):
        DRAWN.append(f"{name[:-4]}{port}/{rect(args[0])}")
    elif name == "FillRect":
        DRAWN.append(f"Fill{port}/{rect(args[0])}/{args[1] - m.a5:#x}")
    elif name == "LineTo":
        (h, v), (w, hh) = pen["at"], pen["size"]
        DRAWN.append(f"L{port}/{h},{v},{args[0]},{args[1]}/{w},{hh}/{pen['color']}")
        pen["at"] = args
    elif name == "PenMode":
        DRAWN.append(f"PenMode{port}/{args[0]}")


def step(m, inp):
    """One pass of the main loop seg5:0x6b80 (the tick wait left out):
    input, then the game routines in the original's order."""
    QUEUE[0] = ""
    DRAWN.clear()
    # a seg2:0x1222 called from Python (start_level) ends at the caller's
    # stop address, where its return hook never runs
    QUIET[0] = 0
    m.call_pascal(5, 0x645a, [])
    if m.g8(-0x596) != 0 or m.g8(-0x85c) == 0:      # paused or not playing
        inp.ticks += 1
        return False
    m.call_pascal(2, 0x14f0, [TRUE])
    m.call_pascal(3, 0x948, [])
    if m.g16(-0xd26) == 13 and m.g8(-0xd2a):
        m.g16(-0xd26, 15)
    m.call_pascal(2, 0x4cc4, [])
    LOGGING[0] = True
    m.call_pascal(2, 0x79a4, [(">I", m.a5 - 0xd30)])
    LOGGING[0] = False
    if m.g8(-0x85c):
        LOGGING[0] = True
        m.call_pascal(3, 0xd38, [])
        # d6 reaches the witch's dodge test (seg3:0x2af0) unset - a garbage
        # read in the original (BUGS.md); 0 here, as the port takes it
        m.uc.reg_write(UC_M68K_REG_D6, 0)
        m.call_pascal(3, 0x40ba, [(">I", m.a5 - 0xc7c)])
        m.call_pascal(3, 0xbbe, [(">I", m.a5 - 0xd30)])
        for off in (0xcdc, 0xc28, 0xede, 0x106c):
            m.call_pascal(3, off, [])
        LOGGING[0] = False
        # the queue as seg3:0x6b8 finds it (it frees the slots it draws)
        QUEUE[0] = queue(m)
        m.call_pascal(3, 0x6b8, [])
        m.call_pascal(5, 0x5e7a, [])          # GetPort gives the window: always
    inp.ticks += max(1, m.g16(-0x5b4))
    return True


def dump(m, frame, sounds):
    """One line of the frame dump: the robot record's main fields and the
    sounds started this frame."""
    r = m.read
    rect = struct.unpack(">4h", r(-0xd16, 8))
    src = struct.unpack(">4h", r(-0xd0e, 8))
    return (f"{frame} lv {m.g16(-0xc7c)} st {m.g16(-0xd26)}.{m.g16(-0xd24)} rect {rect[0]},{rect[1]},{rect[2]},{rect[3]}"
            f" src {src[0]},{src[1]},{src[2]},{src[3]} face {m.g8(-0xd29)} plat {m.g16(-0xd28)}"
            f" v {m.g16(-0xd20)} aim {m.g16(-0xca0)} hp {m.g16(-0xd00)} lives {m.g16(-0xd04)} shots {m.g16(-0xca6)}"
            f" score {m.g32(-0xcfa)}"
            + "".join(f" I{i}k{m.g16(-0xbd0 + 12 * i + 2)}" for i in range(1, 7) if m.g8(-0xbd0 + 12 * i))
            + f" P {m.g8(-0xc9e)}:{','.join(str(v) for v in struct.unpack('>4h', r(-0xc94, 8)))}"
            + f"/{','.join(str(v) for v in struct.unpack('>4h', r(-0xc8c, 8)))}"
            + f" s{','.join(str(v) for v in struct.unpack('>4h', r(-0xc9c, 8)))}"
            + f" k{m.g16(-0xc84)} t{m.g16(-0xc82)} v{m.g16(-0xc80)},{m.g16(-0xc7e)}"
            + "".join(f" M{i} {','.join(str(v) for v in struct.unpack('>4h', r(-0xb00 + 36 * i + 2, 8)))}"
                      f"/{','.join(str(v) for v in struct.unpack('>4h', r(-0xb00 + 36 * i + 10, 8)))}"
                      f" v{m.g16(-0xb00 + 36 * i + 0x22)}"
                      for i in range(1, 6) if m.g8(-0xb00 + 36 * i))
            + "".join(" " + enemy(m, i) for i in range(1, 8) if m.g8(-0xa5a + 50 * i))
            + (" snd " + ",".join(f"{i}:{p}" for p, i in sounds) if sounds else "")
            + " Q " + QUEUE[0] + " S " + ";".join(DRAWN))


def queue(m):
    """The sprite queue (seg3:0x8b0, 15 slots at -0x546 + 34 i): per used
    slot its sheet (by which global holds the pointer: robot right / left,
    mover, projectile, or enemy slot k) / source / destination / old rect."""
    sheets = {m.g32(-0xd74): "R", m.g32(-0xd7c): "L", m.g32(-0xd84): "M", m.g32(-0xd90): "P"}
    sheets.update({SHEET + 0x100 + 4 * k: f"E{k}" for k in range(1, 15)})
    out = []
    for i in range(1, 16):
        b = -0x546 + 34 * i
        if not m.g8(b):
            continue
        name = sheets.get(m.g32(b + 0x1a), "?")
        r = lambda o: ",".join(str(v) for v in struct.unpack(">4h", m.read(b + o, 8)))
        out.append(f"{name}/{r(0x12)}/{r(0xa)}/{r(2)}")
    return ";".join(out)


def enemy(m, i):
    """E<i>k<kind> f<flag>/<+2> s<sub-state +8> p<+6>,<+10>,<+12> r<rect> i<source rect>
    o<old rect +22> z<second rect +38>"""
    b = -0xa5a + 50 * i
    r = lambda o: ",".join(str(v) for v in struct.unpack(">4h", m.read(b + o, 8)))
    return (f"E{i}k{m.g16(b + 4)} f{m.g8(b + 1) & 0xFF}/{m.g8(b + 2) & 0xFF} s{m.g16(b + 8)}"
            f" p{m.g16(b + 6)},{m.g16(b + 10)},{m.g16(b + 12)} r{r(14)} i{r(30)} o{r(22)} z{r(38)}")


KEYCODES = {"a": 0x00, "s": 0x01, "d": 0x02, "w": 0x0D, "q": 0x0C, " ": 0x31, "space": 0x31,
            # the Option cheats (seg5:0x6552 ...)
            "opt": 0x3A, "t": 0x11, "m": 0x2E, "g": 0x05,
            "left": 0x7B, "right": 0x7C, "down": 0x7D, "up": 0x7E}


def run(m, inp, frames, script, out):
    """script: {frame: input} with input a "+"-list of key names ("d",
    "d+space"), "click" (mouse button down), "mouse=x,y" (window
    coordinates), "-" for nothing; it holds until the next entry; and
    "e<i>.<field>=<value>" sets an enemy's field once (p6, sub, p10, p12:
    +6, +8, +10, +12; flag: +1; top, left: the rect and the old rect moved, the rect to
    it) to reach states
    play rarely gives. Writes one dump
    line per frame to out (a list)."""
    for f in range(frames):
        if f in script:
            names = [n for n in script[f].split("+") if n not in ("-", "")]
            inp.button = "click" in names
            for n in names:
                if n.startswith("mouse="):
                    x, y = n[6:].split(",")
                    inp.mouse = (int(x), int(y))
                elif n.startswith("e") and "." in n:
                    i, rest = n[1:].split(".", 1)
                    field, v = rest.split("=")
                    b = -0xa5a + 50 * int(i)
                    if field in ("top", "left"):
                        # the rect and the old rect moved by the same
                        t, l, bo, r = struct.unpack(">4h", m.read(b + 14, 8))
                        d = int(v) - (t if field == "top" else l)
                        for o in (14, 22):
                            t, l, bo, r = struct.unpack(">4h", m.read(b + o, 8))
                            t, bo, l, r = (t + d, bo + d, l, r) if field == "top" else (t, bo, l + d, r + d)
                            m.write(b + o, struct.pack(">4h", t, l, bo, r))
                    elif field == "flag":
                        m.g8(b + 1, int(v))
                    else:
                        m.g16(b + {"p6": 6, "sub": 8, "p10": 10, "p12": 12}[field], int(v))
            inp.keys = {KEYCODES[k] for k in names if k in KEYCODES}
        n = len(SOUNDS)
        step(m, inp)
        out.append(dump(m, f, SOUNDS[n:]))


def parse_script(text):
    """"45:d 50:- 60:space" -> {45: "d", 50: "-", 60: "space"}"""
    return {int(k): v for k, v in (t.split(":", 1) for t in text.split())}


def robot(m):
    return (m.g16(-0xd26), m.g16(-0xd24), struct.unpack(">4h", m.read(-0xd16, 8)), m.g16(-0xd00))


def main():
    """emu_frame.py LEVEL FRAMES "SCRIPT" [teleporter platform]"""
    level, frames, script = int(sys.argv[1]), int(sys.argv[2]), parse_script(sys.argv[3])
    tp = (int(sys.argv[4]), int(sys.argv[5])) if len(sys.argv) > 5 else (1, 1)
    m, inp = setup()
    m.a5 = __import__("machine").A5
    if level == 0:
        new_game(m)
    else:
        start_level(m, level, *tp)
    out = []
    run(m, inp, frames, script, out)
    print("\n".join(out))


if __name__ == "__main__" and len(sys.argv) > 3:
    main()
elif __name__ == "__main__":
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
