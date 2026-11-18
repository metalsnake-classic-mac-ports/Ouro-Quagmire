"""Sammy the Cyclebot: run its game logic frame by frame in Unicorn - New
Game (CODE 2 0x5136), then the main loop's routines in the order of CODE 5
0x6b5e, with scripted input. The base for Sammy's whole-frame
differential tests (as emu_frame.py is Quagmire's).

Usage: python3 -I re/tools/sammy_frame.py FRAMES "SCRIPT" [LEVEL]
       python3 -I re/tools/sammy_frame.py --scenarios [NAME ...]
       python3 -I re/tools/sammy_frame.py --sweep [LEVEL ...]
  SCRIPT: "45:d 50:- 60:space" - from frame 45 the key D, from 50 none,
  from 60 space; a "+"-list of key names, "click", "mouse=x,y".
Prints one line per frame (dump()); --scenarios runs those of
re/tools/sammy_scenarios.txt into re/work/sammy/diff/scenarios/NAME.txt
(the reference of tests/diff_sammy_frames.rs); --sweep stands in every
level (run_sweep).
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sammy_levels import WORK, Machine  # noqa: E402
from machine import A5  # noqa: E402
import toolbox  # noqa: E402
from toolbox import Input, hook_pascal, install, skip  # noqa: E402

SOUNDS = []
PORTS = 0xA00000
SHEET = 0xB00000      # stand-in sheet "pointers" (never dereferenced)
NEXT_PORT = [PORTS + 0x900]   # the next stand-in offscreen port
# what the input and the game routines draw this frame (not the sprite pass CODE 3 0x778,
# the status bar CODE 2 0x53b2 or a level's drawing CODE 2 0x3f7e, 0x4fa6) and
# the sprite queue as the sprite pass finds it: see draw(), queue()
DRAWN = []
QUEUE = [""]
LOGGING = [False]
QUIET = [0]
CURRENT = [0]
PEN = {}

# The sheets the start-up loads (CODE 2 0x1550 ff.; not run here): a
# distinct stand-in "port" each, named by its PICT id - the platform sets
# (-0x6be + 4 k, masks -0x6aa + 4 k), the enemy kinds (-0x696 + 4 k, masks
# -0x632 + 4 k), the small things, the hook, the rotor, the lock's buttons
# - the save buffers (items BI, the lock's wall BL, the trap doors BT), the
# bonus (B, mask BM) -
# and the robot's (R right, L left; their masks RM / LM and the blinking
# ones RI / LI). The level build copies them on (the movers' set sheet
# -0x1874, enemy i's -0x1858 + 4 i), so a pointer is named by the first
# global of this list that holds it.
SETS_LOADED = {1: 133, 2: 172, 3: 170, 4: 174, 5: 156}
KIND_SHEETS = {1: 135, 2: 139, 3: 144, 4: 146, 5: 148, 6: 152, 7: 154, 8: 158, 9: 160,
               10: 162, 11: 166, 12: 168, 13: 176, 14: 178, 15: 193, 16: 195, 17: 197,
               18: 199, 19: 201, 20: 203, 21: 205, 22: 207, 23: 209, 24: 211, 25: 214}


def sheet_globals():
    out = []
    for k, pict in SETS_LOADED.items():
        out += [(-0x6BE + 4 * k, f"P{pict}"), (-0x6AA + 4 * k, f"P{pict + 1}")]
    for k, pict in KIND_SHEETS.items():
        out += [(-0x696 + 4 * k, f"P{pict}"), (-0x632 + 4 * k, f"P{pict + 1}")]
    out += [(-0x1880, "P132"), (-0x187C, "P131"), (-0x1964, "P188"), (-0x1960, "P189"),
            (-0x1954, "P186"), (-0x1950, "P187"), (-0x194C, "P191"), (-0x1948, "P192"),
            (-0x1942, "BI"), (-0x193E, "BL"), (-0x193A, "BT"), (-0x4C2, "B"), (-0x4BE, "BM"),
            (-0x1864, "R"), (-0x1860, "RM"), (-0x1858, "RI"),
            (-0x186C, "L"), (-0x1868, "LM"), (-0x185C, "LI")]
    return out


# offscreens made while playing (stand-ins from new_offscreen) and the
# drawing's targets: named by the global that holds them
DYNAMIC = [(-0x181C, "W"), (-0x1884, "O"), (-0x1942, "BI"), (-0x193E, "BL"), (-0x193A, "BT"),
           (-0x148, "N"), (-0x144, "NM")] + \
          [(-0x197A + 4 * i, f"V{i}") for i in range(1, 8)]


def names(m):
    """Pointer -> name, for the ports and (+2) their bits."""
    out = {}
    for off, name in sheet_globals() + DYNAMIC:
        v = m.g32(off)
        if v and v not in out:
            out[v] = name
            out[v + 2] = name
    return out


def entry(off):
    """Jump table entry for `jsr off(a5)`."""
    return (off - 34) // 8


def setup(seed=1):
    m = Machine(os.path.join(WORK, "app"))
    m.seed = seed
    m.stub_random()
    inp = Input()
    toolbox.WINDOW = -0x181C
    install(m, inp, dis=os.path.join(WORK, "dis"))
    # Sound: PlaySound(id, priority) (CODE 1 0x53e2) and "are the channels
    # done" (CODE 1 0x5382: true)
    hook_pascal(m, entry(0x26A), 4, lambda mm, a: SOUNDS.append(struct.unpack(">hh", a)))
    hook_pascal(m, entry(0x25A), 0, lambda mm, a: 0x100, result=2)
    # the play window (-0x181c) and the level's offscreen (-0x1884):
    # GrafPorts with portRect at +0x10, 640 x 480
    m.uc.mem_map(PORTS, 0x10000)
    NEXT_PORT[0] = PORTS + 0x900
    for i, off in enumerate((-0x181C, -0x1884)):
        port = PORTS + 0x200 * i
        m.uc.mem_write(port + 0x10, struct.pack(">4h", 0, 0, 480, 640))
        m.g32(off, port)
    m.write(-0xAA, struct.pack(">4h", 0, 0, 480, 640))      # screenBits.bounds
    # what start-up sets from the prefs: mouse aiming on (-0x111; Quagmire's
    # -0x10e), sound on (-0x2698; Quagmire's -0xe1c)
    m.g8(-0x111, 1)
    m.g8(-0x2698, 1)
    # the Sound Tool's state (CODE 1 0x2d40, "which priorities do the two
    # channels play"): open (-0x3272), its record (-0x3252) with no sound in
    # either channel (+6, +0x1a nil), so both report -1 (idle) - without it
    # the routine leaves its caller's locals as they are
    m.g8(-0x3272, 1)
    m.uc.mem_write(PORTS + 0x800, bytes(0x40))
    m.g32(-0x3252, PORTS + 0x800)
    # a new offscreen (CODE 1 0x55e8(var port, picture id, width, height);
    # the red robot's saved background makes one at its first shot): a
    # stand-in port with its portRect, the picture not loaded
    def new_offscreen(mm, args):
        height, width, _picture, var = struct.unpack(">hhhI", args)
        port = NEXT_PORT[0]
        NEXT_PORT[0] += 0x100
        mm.uc.mem_write(port + 0x10, struct.pack(">4h", 0, 0, height, width))
        mm.uc.mem_write(var, struct.pack(">I", port))
    hook_pascal(m, entry(0x2A2), 10, new_offscreen)
    # its mask (CODE 1 0x56d2, the same arguments; the ending's picture 312)
    hook_pascal(m, entry(0x2AA), 10, new_offscreen)
    # the ending's text line (CODE 7 0x384c(text, time)): drawn in the font
    # "Star Trek" (presentation); what the logic keeps: the time `-0x13e`,
    # `-0x16a` + 1, and the line's x and width (`-0x13c`, `-0x140`), here
    # 320 and 0 for a width the recorder cannot measure (Game::ending_text
    # does the same)
    from unicorn import UC_HOOK_CODE
    from unicorn.m68k_const import UC_M68K_REG_A7

    def ending_text(uc, address, size, _):
        sp = uc.reg_read(UC_M68K_REG_A7)
        time, _text = struct.unpack(">hI", bytes(uc.mem_read(sp + 4, 6)))
        m.g16(-0x140, 0)
        m.g16(-0x13C, 320)
        m.g16(-0x13E, time)
        m.g16(-0x16A, m.g16(-0x16A) + 1)
    skip(m, 7, 0x384C, 6)
    # a note's page (CODE 7 0x5840): a window of text lines waiting for a
    # click - the logic (the flagged note found, `-0x162`, its flag
    # cleared) runs, the page's routine is jumped over (bra.w 0x5906)
    m.uc.mem_write(m.address(7, 0x5872), bytes.fromhex("60000092"))
    at = m.address(7, 0x384C)
    m.uc.hook_add(UC_HOOK_CODE, ending_text, begin=at, end=at)
    # the sheets' stand-ins (never dereferenced)
    for n, (off, _name) in enumerate(sheet_globals()):
        m.g32(off, SHEET + 0x10 * n)
    toolbox.DRAW = draw
    # the status bar (CODE 2 0x53b2), a level's drawing (CODE 2 0x3f7e) and
    # the way into a level around it (CODE 2 0x4fa6: the status bar's
    # picture, a black box) are not recorded (the frontend's; the port
    # marks a level entered)
    from unicorn.m68k_const import UC_M68K_REG_A7 as A7
    returns = []

    def enter(uc, address, size, _):
        returns.append(struct.unpack(">I", uc.mem_read(uc.reg_read(A7), 4))[0])
        QUIET[0] += 1
        uc.hook_add(UC_HOOK_CODE, leave, begin=returns[-1], end=returns[-1])

    def leave(uc, address, size, _):
        if returns and address == returns[-1] and QUIET[0]:
            returns.pop()
            QUIET[0] -= 1
    for seg, off in ((2, 0x53B2), (2, 0x3F7E), (2, 0x4FA6)):
        at = m.address(seg, off)
        m.uc.hook_add(UC_HOOK_CODE, enter, begin=at, end=at)
    # presentation only: fades (CODE 2 0x3a08, 0x3a54), menus (0x3a98,
    # 0x39e8), the palette (0x3932), the background pattern (0x4060), the
    # title picture after a game over (0x3d5c)
    for seg, off, n in ((2, 0x3A08, 4), (2, 0x3A54, 4), (2, 0x3A98, 0), (2, 0x39E8, 0),
                        (2, 0x3932, 0), (2, 0x4060, 2), (2, 0x3D5C, 0)):
        skip(m, seg, off, n)
    return m, inp


def draw(m, name, args):
    """Record a drawing trap while LOGGING (not QUIET): CopyBits
    C<from>><to>/<src>/<dst>/<mode>, CopyMask K<from>:<mask>><to>/<src>/
    <mask rect>/<dst>, Erase/Paint/Frame<port>/<rect>, Fill<port>/<rect>/
    <pattern's global>, lines L<port>/h1,v1,h2,v2/<pen w,h>/<colour> (the
    pen calls folded in); rects top,left,bottom,right."""
    if name == "SetPort":
        CURRENT[0] = args[0]
        return
    named = names(m)
    port = named.get(CURRENT[0], f"?{CURRENT[0]:x}")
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
    nm = lambda a: named.get(a, f"?{a:x}")
    if name == "CopyBits":
        src, dst, sr, dr, mode, rgn = args
        DRAWN.append(f"C{nm(src)}>{nm(dst)}/{rect(sr)}/{rect(dr)}/{mode}")
    elif name == "CopyMask":
        src, mask, dst, sr, mr, dr = args
        DRAWN.append(f"K{nm(src)}:{nm(mask)}>{nm(dst)}/{rect(sr)}/{rect(mr)}/{rect(dr)}")
    elif name in ("EraseRect", "PaintRect", "FrameRect"):
        DRAWN.append(f"{name[:-4]}{port}/{rect(args[0])}")
    elif name == "FillRect":
        DRAWN.append(f"Fill{port}/{rect(args[0])}/{args[1] - A5:#x}")
    elif name == "LineTo":
        (h, v), (w, hh) = pen["at"], pen["size"]
        DRAWN.append(f"L{port}/{h},{v},{args[0]},{args[1]}/{w},{hh}/{pen['color']}")
        pen["at"] = args
    elif name == "PenMode":
        DRAWN.append(f"PenMode{port}/{args[0]}")


def queue(m):
    """The sprite queue (CODE 3 0x9a4: 18 slots at -0x3fe + 34 i): per
    used slot <sheet>:<mask>/<source>/<destination>/<old rect>."""
    named = names(m)
    out = []
    for i in range(1, 19):
        b = -0x3FE + 34 * i
        if not m.g8(b):
            continue
        r = lambda o: ",".join(str(v) for v in struct.unpack(">4h", m.read(b + o, 8)))
        sheet, mask = m.g32(b + 0x1A), m.g32(b + 0x1E)
        out.append(f"{named.get(sheet, f'?{sheet:x}')}:{named.get(mask, f'?{mask:x}')}/{r(0x12)}/{r(0xA)}/{r(2)}")
    return ";".join(out)


# default keys (Set Controls' defaults, CODE 2 0x2376), key codes: left,
# right, down, up, jump, special
KEYS = {-0x2730: 0x00, -0x272E: 0x02, -0x272C: 0x01, -0x272A: 0x0D, -0x2728: 0x31, -0x2726: 0x0C}


def new_game(m, level=1):
    """File > New Game: CODE 2 0x5136 (a hidden teleporter into level 1);
    another level: the hidden teleporter's destination (+4) set before
    CODE 2 0x4fa6 goes through it (as Game::start_level does)."""
    from unicorn import UC_HOOK_CODE
    for off, code in KEYS.items():
        m.g16(off, code)
    # what the menu command does before (CODE 4 0x5b6e): the bonus's budget
    # (-0x490) 100, none flying (-0x4ba), the sequence counter (-0x16a) 0
    m.g16(-0x490, 100)
    m.g8(-0x4BA, 0)
    m.g16(-0x16A, 0)
    if level != 1:
        def to_level(uc, address, size, _):
            m.g16(-0xF9C + 276 + 4, level)
        at = m.address(2, 0x5194)
        m.uc.hook_add(UC_HOOK_CODE, to_level, begin=at, end=at)
    m.call_pascal(2, 0x5136, [])


def step(m, inp):
    """One pass of the main loop CODE 5 0x6b92 (the tick wait left out):
    input, then the game routines in the original's order. False when no
    game frame ran (paused, not playing)."""
    QUEUE[0] = ""
    DRAWN.clear()
    QUIET[0] = 0
    # the input draws too (the up key's head test opens trap doors)
    LOGGING[0] = True
    m.call_pascal(5, 0x665A, [])
    LOGGING[0] = False
    QUIET[0] = 0
    if m.g8(-0x45E) != 0 or m.g8(-0x8CA) == 0:
        inp.ticks += 1
        return False
    m.call_pascal(2, 0x53B2, [(">h", 0x0100)])
    # called from here, the status bar ends at the caller's stop address,
    # where its return hook never runs
    QUIET[0] = 0
    m.call_pascal(3, 0xA3C, [])
    if m.g16(-0x17FE) == 13 and m.g8(-0x180F):
        m.g16(-0x17FE, 15)
    m.call_pascal(6, 0x4192, [])
    beam = m.g16(-0x16A)
    LOGGING[0] = True
    if beam < 10:
        m.call_pascal(6, 0x720C, [(">I", A5 - 0x1818)])
    elif beam < 16:
        m.call_pascal(7, 0x3780, [])
    LOGGING[0] = False
    if m.g8(-0x8CA):
        LOGGING[0] = True
        m.call_pascal(3, 0x19B8, [])
        m.call_pascal(3, 0x506A, [(">I", A5 - 0x1678)])
        if m.g16(-0x16A) < 16:
            m.call_pascal(3, 0x1132, [(">I", A5 - 0x1818)])
        for off in (0x195C, 0x188E, 0x1B88):
            m.call_pascal(3, off, [])
        if m.g16(-0x16A) > 16:
            m.call_pascal(7, 0x3A00, [])
        m.call_pascal(3, 0x1EEE, [])
        m.call_pascal(3, 0x282, [])
        LOGGING[0] = False
        # the queue as the sprite pass finds it (it frees the slots it draws)
        QUEUE[0] = queue(m)
        m.call_pascal(3, 0x778, [])
        m.call_pascal(5, 0x6336, [])
    inp.ticks += max(1, m.g16(-0x47E))
    return True


TABLES, TABLES_END = -0x1680, -0x8C8


def dump(m, frame, sounds):
    """One line per frame: the frame, level `-0x1648`, `-0x16a`, playing
    `-0x8ca`, Random's seed, the robot's whole record (R: 0x198 bytes from
    -0x1818, and on to the fifth projectile record's end, 0x1a0; hex), the
    level's tables (T: from -0x1680 to -0x8c8, the notes' end, hex), the
    bonus (B: -0x4ba to -0x48e, hex), the ending's globals (E: -0x160 to
    -0x138, hex), what the game keeps per level (K: -0x259b to -0x1900:
    enemies and items gone, levels solved, walls gone; hex) and the sounds
    started (id:priority)."""
    return (f"{frame} lv {m.g16(-0x1648)} seq {m.g16(-0x16A)} play {m.g8(-0x8CA)} rng {m.seed}"
            f" R {bytes(m.read(-0x1818, 0x1A0)).hex()}"
            f" T {bytes(m.read(TABLES, TABLES_END - TABLES)).hex()}"
            f" B {bytes(m.read(-0x4BA, 0x2C)).hex()}"
            f" E {bytes(m.read(-0x160, 0x28)).hex()}"
            f" K {bytes(m.read(-0x259B, 0x259B - 0x1900)).hex()}"
            + (" snd " + ",".join(f"{i}:{p}" for p, i in sounds) if sounds else "")
            + " Q " + QUEUE[0] + " S " + ";".join(DRAWN))


KEYCODES = {"a": 0x00, "s": 0x01, "d": 0x02, "w": 0x0D, "q": 0x0C, " ": 0x31, "space": 0x31,
            "left": 0x7B, "right": 0x7C, "down": 0x7D, "up": 0x7E}


def parse_script(text):
    return {int(k): v for k, v in (t.split(":", 1) for t in text.split())}


def run(m, inp, frames, script, out):
    for f in range(frames):
        if f in script:
            names = [n for n in script[f].split("+") if n not in ("-", "")]
            inp.button = "click" in names
            for n in names:
                if n.startswith("mouse="):
                    x, y = n[6:].split(",")
                    inp.mouse = (int(x), int(y))
                elif n.startswith("at="):
                    # a test's shortcut: the robot's left and bottom put
                    # there, standing on platform p
                    x, y, p = (int(v) for v in n[3:].split(","))
                    top, left, bottom, right = struct.unpack(">4h", m.read(-0x17EE, 8))
                    m.write(-0x17EE, struct.pack(">4h", y - (bottom - top), x, y, x + right - left))
                    m.g16(-0x1800, p)
                elif n.startswith("fuel="):
                    # a test's shortcut: the helicopter's fuel (+0x42)
                    m.g16(-0x1818 + 0x42, int(n[5:]))
                elif n.startswith("gone="):
                    # a test's shortcut: enemy i gone (its active byte
                    # cleared), as if shot - the projectiles are not ported
                    m.uc.mem_write(A5 - 0x1028 + 52 * int(n[5:]), b"\0")
            inp.keys = {KEYCODES[k] for k in names if k in KEYCODES}
        n = len(SOUNDS)
        step(m, inp)
        out.append(dump(m, f, SOUNDS[n:]))


HERE = os.path.dirname(os.path.abspath(__file__))


def scenarios():
    """name | level | frames | script [| seed], from
    re/tools/sammy_scenarios.txt (Random's seed 1 if not given)."""
    for line in open(os.path.join(HERE, "sammy_scenarios.txt")):
        if line.strip() and not line.startswith("#"):
            fields = [f.strip() for f in line.split("|")]
            name, level, frames, script = fields[:4]
            seed = int(fields[4]) if len(fields) > 4 else 1
            yield name, int(level), int(frames), script, seed


def run_scenarios(names):
    out_dir = os.path.join(WORK, "diff", "scenarios")
    os.makedirs(out_dir, exist_ok=True)
    for name, level, frames, script, seed in scenarios():
        if names and name not in names:
            continue
        SOUNDS.clear()
        m, inp = setup(seed)
        new_game(m, level)
        out = []
        run(m, inp, frames, parse_script(script) if script != "-" else {}, out)
        with open(os.path.join(out_dir, name + ".txt"), "w") as f:
            f.write(f"# {name} | {level} | {frames} | {script} | {seed}\n")
            f.write("\n".join(out) + "\n")
        print(name, frames, "frames")


SWEEP_FRAMES = 400


def run_sweep(levels):
    """Every level (or those given) standing still for SWEEP_FRAMES frames
    after New Game into it: re/work/sammy/diff/sweep/idle_lNNN.txt, the
    enemies' net (tests/diff_sammy_frames.rs skips a level whose enemies
    are not all ported)."""
    out_dir = os.path.join(WORK, "diff", "sweep")
    os.makedirs(out_dir, exist_ok=True)
    for level in levels or range(1, 101):
        name = f"idle_l{level:03}"
        SOUNDS.clear()
        m, inp = setup()
        new_game(m, level)
        out = []
        run(m, inp, SWEEP_FRAMES, {}, out)
        with open(os.path.join(out_dir, name + ".txt"), "w") as f:
            f.write(f"# {name} | {level} | {SWEEP_FRAMES} | - | 1\n")
            f.write("\n".join(out) + "\n")
        print(name, flush=True)


def main():
    if sys.argv[1:2] == ["--scenarios"]:
        run_scenarios(sys.argv[2:])
        return
    if sys.argv[1:2] == ["--sweep"]:
        run_sweep([int(a) for a in sys.argv[2:]])
        return
    frames = int(sys.argv[1]) if len(sys.argv) > 1 else 60
    script = parse_script(sys.argv[2]) if len(sys.argv) > 2 else {}
    level = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    m, inp = setup()
    new_game(m, level)
    out = []
    run(m, inp, frames, script, out)
    print("\n".join(out))


if __name__ == "__main__":
    main()
