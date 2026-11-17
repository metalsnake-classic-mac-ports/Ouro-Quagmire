"""Python stand-ins for the Toolbox traps Quagmire's game logic calls, for
running its routines in Unicorn (ouro-tools/re/machine.py).

Rect arithmetic (SetRect, SectRect, UnionRect, OffsetRect, InsetRect,
EqualRect, PtInRect) and the SANE operations the game uses are computed
exactly; drawing, sound, cursor and text calls only pop their arguments
(text widths are 0); input comes from the Input object (keys, mouse
button, mouse position, ticks).

install(m, inp) stubs every call site found in re/work/dis/seg*.s.
"""
import os
import re
import struct

from unicorn.m68k_const import UC_M68K_REG_A7, UC_M68K_REG_D0

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DIS = os.path.join(ROOT, "re", "work", "dis")


class Input:
    """What the Mac would report: key map (set of ADB key codes), mouse
    button, mouse position (local coordinates), the tick counter."""

    def __init__(self):
        self.keys = set()
        self.button = False
        self.mouse = (0, 0)
        self.ticks = 1000

    def keymap(self):
        b = bytearray(16)
        for k in self.keys:
            b[k >> 3] |= 1 << (k & 7)
        return bytes(b)


# Called as DRAW(m, name, args) for every drawing trap when set (the frame
# runner records what is drawn into the level's offscreen).
DRAW = None

# The global that holds the play window, which GetPort reports (Quagmire's
# -0xd34; Sammy's -0x181c).
WINDOW = -0xD34

DRAWING = ("CopyMask", "CopyBits", "SetPort", "EraseRect", "PaintRect", "FrameRect", "FillRect", "MoveTo",
           "LineTo", "PenSize", "PenMode", "PenNormal", "ForeColor", "RGBForeColor")


def _sites(name, dis=None):
    """Call sites of a trap, from the disassembly in `dis` (default
    Quagmire's re/work/dis; Sammy's: re/work/sammy/dis)."""
    out = []
    dis = dis or DIS
    seg = 0
    while os.path.exists(os.path.join(dis, f"seg{seg + 1}.s")):
        seg += 1
        for line in open(os.path.join(dis, f"seg{seg}.s")):
            m = re.match(r"\s*([0-9a-f]+) _" + name + r"\b", line)
            if m:
                out.append((seg, int(m.group(1), 16)))
    return out


def _rect(m, a):
    return list(struct.unpack(">4h", m.uc.mem_read(a, 8)))   # top, left, bottom, right


def _put_rect(m, a, r):
    m.uc.mem_write(a, struct.pack(">4h", *r))


def _empty(r):
    return r[0] >= r[2] or r[1] >= r[3]


def pascal(m, args, result, fn):
    """Read `args` (struct format, Pascal order = pushed first), call fn,
    store its result in the slot above the args, pop the args."""
    sp = m.uc.reg_read(UC_M68K_REG_A7)
    size = struct.calcsize(">" + args) if args else 0
    vals = list(reversed(struct.unpack(">" + "".join(reversed(_split(args))), m.uc.mem_read(sp, size)))) if args else []
    r = fn(*vals)
    if result:
        fmt = {2: ">h", 4: ">i"}[result]
        if result == 2 and isinstance(r, bool):
            m.uc.mem_write(sp + size, bytes([1 if r else 0, 0]))
        else:
            m.uc.mem_write(sp + size, struct.pack(fmt, int(r)))
    m.uc.reg_write(UC_M68K_REG_A7, sp + size)


def _split(fmt):
    return re.findall(r"\d*[a-zA-Z]", fmt)


SANE_ENV = {"env": 0, "flags": 0}     # rounding direction bits 14-13; exception flags (bit = index)
INEXACT = 4                            # exception index (FTESTXCP operand)


def _round(v, mode):
    """Round to an integer by the SANE rounding direction (0 nearest even,
    1 upward, 2 downward, 3 toward zero)."""
    import math
    if mode == 0:
        return round_even(v)
    if mode == 1:
        return math.ceil(v)
    if mode == 2:
        return math.floor(v)
    return math.trunc(v)


def _sane(m, inp):
    """FP68K (_Pack4): opword on top, then the operand addresses (one or
    two). Only the operations Quagmire uses, with the environment's
    rounding direction and the inexact flag."""
    import math
    sp = m.uc.reg_read(UC_M68K_REG_A7)
    op = struct.unpack(">H", m.uc.mem_read(sp, 2))[0]
    fmt, code = op >> 8, op & 0xFF
    if code & 1:                         # one-operand environment calls
        (addr,) = struct.unpack(">I", m.uc.mem_read(sp + 2, 4))
        word = lambda: struct.unpack(">H", m.uc.mem_read(addr, 2))[0]
        if code == 0x17:                 # FPROCENTRY: save env, set default
            m.uc.mem_write(addr, struct.pack(">H", SANE_ENV["env"] | SANE_ENV["flags"]))
            SANE_ENV["env"], SANE_ENV["flags"] = 0, 0
        elif code == 0x19:               # FPROCEXIT: restore env, keep current flags
            w = word()
            SANE_ENV["flags"] |= w & 0x1F00
            SANE_ENV["env"] = w & ~0x1F00
        elif code == 0x01:               # FSETENV
            w = word()
            SANE_ENV["env"], SANE_ENV["flags"] = w & ~0x1F00, w & 0x1F00
        elif code == 0x03:               # FGETENV
            m.uc.mem_write(addr, struct.pack(">H", SANE_ENV["env"] | SANE_ENV["flags"]))
        elif code == 0x1B:               # FTESTXCP: high byte = flag of exception index
            i = word()
            m.uc.mem_write(addr, bytes([1 if SANE_ENV["flags"] & (0x100 << i) else 0]))
        elif code == 0x15:               # FSETXCP
            SANE_ENV["flags"] |= 0x100 << word()
        else:
            raise RuntimeError(f"SANE opword {op:#06x} not done")
        m.uc.reg_write(UC_M68K_REG_A7, sp + 6)
        return
    dst, src = struct.unpack(">II", m.uc.mem_read(sp + 2, 8))

    def read_ext(a):
        e, mant = struct.unpack(">HQ", m.uc.mem_read(a, 10))
        if e & 0x7FFF == 0 and mant == 0:
            return -0.0 if e & 0x8000 else 0.0
        v = mant / (1 << 63) * 2.0 ** ((e & 0x7FFF) - 16383)
        return -v if e & 0x8000 else v

    def write_ext(a, v):
        if v == 0:
            m.uc.mem_write(a, struct.pack(">HQ", 0x8000 if math.copysign(1, v) < 0 else 0, 0))
            return
        sign = 0x8000 if v < 0 else 0
        mant, ex = math.frexp(abs(v))
        m.uc.mem_write(a, struct.pack(">HQ", sign | (ex - 1 + 16383), int(mant * (1 << 64))))

    def read_src():
        if fmt == 0x10:
            return struct.unpack(">f", m.uc.mem_read(src, 4))[0]
        if fmt == 0x20:
            return struct.unpack(">h", m.uc.mem_read(src, 2))[0]
        if fmt == 0x28:
            return struct.unpack(">i", m.uc.mem_read(src, 4))[0]
        if fmt == 0x08:
            return struct.unpack(">d", m.uc.mem_read(src, 8))[0]
        return read_ext(src)

    mode = (SANE_ENV["env"] >> 13) & 3
    flags = None
    if code == 0x0E:                     # F?2X: convert format -> extended (dst)
        write_ext(dst, float(read_src()))
    elif code == 0x10:                   # FX2?: extended (src) -> format (dst)
        v = read_ext(src)
        if fmt == 0x10:
            m.uc.mem_write(dst, struct.pack(">f", v))
        elif fmt in (0x20, 0x28):
            r = _round(v, mode)
            if r != v:
                SANE_ENV["flags"] |= 0x100 << INEXACT
            m.uc.mem_write(dst, struct.pack(">h" if fmt == 0x20 else ">i", int(r)))
        else:
            raise RuntimeError(f"SANE {op:#x} not done")
    elif code in (0x08, 0x0A):           # FCMP / FCPX: dst (extended) vs src -> CCR
        a, b = read_ext(dst), read_src()
        if a != a or b != b:
            cc = 0x02                    # unordered: V
        elif a < b:
            cc = 0x19                    # less: X N C
        elif a == b:
            cc = 0x04                    # equal: Z
        else:
            cc = 0x00
        flags = cc    # set after the stack (machine.set_ccr: SR writes do not reach Bcc)
    elif code == 0x04:                   # FMUL: dst (extended) *= src
        write_ext(dst, read_ext(dst) * read_src())
    elif code == 0x00:
        write_ext(dst, read_ext(dst) + read_src())
    elif code == 0x02:
        write_ext(dst, read_ext(dst) - read_src())
    elif code == 0x06:
        write_ext(dst, read_ext(dst) / read_src())
    else:
        raise RuntimeError(f"SANE opword {op:#06x} not done")
    m.uc.reg_write(UC_M68K_REG_A7, sp + 10)
    if flags is not None:
        m.set_ccr(flags)


def round_even(v):
    import math
    f = math.floor(v)
    d = v - f
    if d > 0.5 or (d == 0.5 and f % 2):
        f += 1
    return f


def m_a5(m):
    from machine import A5
    return A5


def _stub(m, seg, off, handler):
    """stub_trap, unless that site is already stubbed (a NOP)."""
    if m.uc.mem_read(m.address(seg, off), 1)[0] & 0xF0 == 0xA0:
        m.stub_trap(seg, off, handler)


def install(m, inp, dis=None):
    """Stub every trap call site of the application in m (its disassembly
    in `dis`, default Quagmire's)."""
    def sites(name):
        return _sites(name, dis)

    rd = lambda a: _rect(m, a)

    def set_rect(r, left, top, right, bottom):
        _put_rect(m, r, [top, left, bottom, right])

    def sect_rect(a, b, dst):
        x, y = rd(a), rd(b)
        r = [max(x[0], y[0]), max(x[1], y[1]), min(x[2], y[2]), min(x[3], y[3])]
        if _empty(r):
            r = [0, 0, 0, 0]
        _put_rect(m, dst, r)
        return r != [0, 0, 0, 0]

    def union_rect(a, b, dst):
        x, y = rd(a), rd(b)
        _put_rect(m, dst, [min(x[0], y[0]), min(x[1], y[1]), max(x[2], y[2]), max(x[3], y[3])])

    def offset_rect(r, dh, dv):
        t = rd(r)
        _put_rect(m, r, [t[0] + dv, t[1] + dh, t[2] + dv, t[3] + dh])

    def inset_rect(r, dh, dv):
        t = rd(r)
        _put_rect(m, r, [t[0] + dv, t[1] + dh, t[2] - dv, t[3] - dh])

    def pt_in_rect(pt, r):
        v, h = (pt >> 16) & 0xFFFF, pt & 0xFFFF
        v, h = (v - 0x10000 if v & 0x8000 else v), (h - 0x10000 if h & 0x8000 else h)
        t = rd(r)
        return t[0] <= v < t[2] and t[1] <= h < t[3]

    def get_mouse(pt):
        m.uc.mem_write(pt, struct.pack(">hh", inp.mouse[1], inp.mouse[0]))

    def get_keys(a):
        m.uc.mem_write(a, inp.keymap())

    table = {
        # name: (Pascal argument formats in call order, result size, function)
        "SetRect": ("Ihhhh", 0, set_rect),
        "SectRect": ("III", 2, sect_rect),
        "UnionRect": ("III", 0, union_rect),
        "OffsetRect": ("Ihh", 0, offset_rect),
        "InsetRect": ("Ihh", 0, inset_rect),
        "EqualRect": ("II", 2, lambda a, b: rd(a) == rd(b)),
        "PtInRect": ("iI", 2, pt_in_rect),
        "GetMouse": ("I", 0, get_mouse),
        "GetKeys": ("I", 0, get_keys),
        "Button": ("", 2, lambda: inp.button),
        "TickCount": ("", 4, lambda: inp.ticks),
        "StringWidth": ("I", 2, lambda s: 0),
        "CopyMask": ("IIIIII", 0, lambda *a: None),
        "CopyBits": ("IIIIhI", 0, lambda *a: None),
        "SetPort": ("I", 0, lambda p: None),
        "GetPort": ("I", 0, lambda p: m.uc.mem_write(p, bytes(m.uc.mem_read(m_a5(m) + WINDOW, 4)))),
        "EraseRect": ("I", 0, lambda r: None),
        "PaintRect": ("I", 0, lambda r: None),
        "FrameRect": ("I", 0, lambda r: None),
        "FillRect": ("II", 0, lambda r, p: None),
        "MoveTo": ("hh", 0, lambda h, v: None),
        "LineTo": ("hh", 0, lambda h, v: None),
        "PenSize": ("hh", 0, lambda h, v: None),
        "PenMode": ("h", 0, lambda x: None),
        "PenNormal": ("", 0, lambda: None),
        "ForeColor": ("i", 0, lambda c: None),
        "RGBForeColor": ("I", 0, lambda c: None),
        "GetForeColor": ("I", 0, lambda c: None),
        # the background pattern (seg2:0x11c6)
        "GetPixPat": ("h", 4, lambda pattern: 0),
        "DisposePixPat": ("I", 0, lambda handle: None),
        "BackPixPat": ("I", 0, lambda handle: None),
        "TextFont": ("h", 0, lambda f: None),
        "TextSize": ("h", 0, lambda f: None),
        "DrawString": ("I", 0, lambda s: None),
        "DrawChar": ("h", 0, lambda c: None),
        "GetFNum": ("II", 0, lambda n, p: m.uc.mem_write(p, b"\x00\x03")),
        "InitCursor": ("", 0, lambda: None),
        "ShowCursor": ("", 0, lambda: None),
        "HideCursor": ("", 0, lambda: None),
        "ObscureCursor": ("", 0, lambda: None),
        "SetCursor": ("I", 0, lambda c: None),
        "SystemTask": ("", 0, lambda: None),
        "GetNextEvent": ("hI", 2, lambda mask, e: False),
        "WaitNextEvent": ("hIiI", 2, lambda mask, e, sleep, rgn: False),
        "MenuKey": ("h", 4, lambda c: 0),
        # Sammy's: pens, devices, clipping, regions, pictures, icons
        "GetPen": ("I", 0, lambda pt: m.uc.mem_write(pt, b"\0\0\0\0")),
        "GetGDevice": ("", 4, lambda: 0),
        "SetGDevice": ("I", 0, lambda d: None),
        "NewRgn": ("", 4, lambda: 0),
        "DisposeRgn": ("I", 0, lambda r: None),
        "RectRgn": ("II", 0, lambda rgn, r: None),
        "UnionRgn": ("III", 0, lambda a, b, d: None),
        "CopyRgn": ("II", 0, lambda a, b: None),
        "SetClip": ("I", 0, lambda r: None),
        "GetClip": ("I", 0, lambda r: None),
        "ClipRect": ("I", 0, lambda r: None),
        "DrawPicture": ("II", 0, lambda p, r: None),
        "FrameRoundRect": ("Ihh", 0, lambda r, w, h: None),
        "PlotCIcon": ("II", 0, lambda r, i: None),
    }
    for name in DRAWING:
        args, result, fn = table[name]
        table[name] = (args, result, lambda *a, n=name, f=fn: (DRAW(m, n, a) if DRAW else None, f(*a))[1])
    for name, (args, result, fn) in table.items():
        for seg, off in sites(name):
            _stub(m, seg, off, lambda mm, a=args, r=result, f=fn: pascal(mm, a, r, f))
    for seg, off in sites("Pack4"):
        _stub(m, seg, off, lambda mm: _sane(mm, inp))
    # OS traps with register arguments
    for name in ("FlushEvents", "HUnlock", "HLock"):
        for seg, off in sites(name):
            _stub(m, seg, off, lambda mm: None)
    def pack7(mm):
        """Pack7 selector 0 NumToString (D0 number, A0 string) / 1 StringToNum."""
        from unicorn.m68k_const import UC_M68K_REG_A0
        sp = mm.uc.reg_read(UC_M68K_REG_A7)
        sel = struct.unpack(">h", mm.uc.mem_read(sp, 2))[0]
        a0 = mm.uc.reg_read(UC_M68K_REG_A0)
        if sel == 0:
            n = mm.uc.reg_read(UC_M68K_REG_D0)
            n = n - (1 << 32) if n & 0x80000000 else n
            t = str(n).encode()
            mm.uc.mem_write(a0, bytes([len(t)]) + t)
        else:
            t = bytes(mm.uc.mem_read(a0, 256))
            mm.uc.reg_write(UC_M68K_REG_D0, int(t[1:1 + t[0]] or b"0") & 0xFFFFFFFF)
        mm.uc.reg_write(UC_M68K_REG_A7, sp + 2)
    for seg, off in sites("Pack7"):
        _stub(m, seg, off, pack7)
    for seg, off in sites("ReleaseResource"):
        _stub(m, seg, off, lambda mm: pascal(mm, "I", 0, lambda h: None))


def skip(m, segment, offset, nbytes):
    """Make a routine of the original return at once, popping nbytes of
    Pascal arguments (presentation the logic does not need)."""
    if nbytes == 0:
        code = b"\x4e\x75"                                   # rts
    else:
        code = b"\x20\x5f\x4f\xef" + struct.pack(">h", nbytes) + b"\x4e\xd0"  # movea.l (a7)+,a0; lea n(a7),a7; jmp (a0)
    m.uc.mem_write(m.address(segment, offset), code)


def hook_pascal(m, entry, nbytes, fn=None, result=0):
    """Replace jump table entry `entry` (a Pascal routine popping nbytes)
    by fn(machine, args bytes) -> result."""
    def handler(mm):
        sp = mm.uc.reg_read(UC_M68K_REG_A7)
        ret = bytes(mm.uc.mem_read(sp, 4))
        args = bytes(mm.uc.mem_read(sp + 4, nbytes))
        r = fn(mm, args) if fn else None
        if result:
            mm.uc.mem_write(sp + 4 + nbytes, struct.pack(">h" if result == 2 else ">i", int(r or 0)))
        mm.uc.mem_write(sp + nbytes, ret)
        mm.uc.reg_write(UC_M68K_REG_A7, sp + nbytes)
    m.hook_entry(entry, handler)
