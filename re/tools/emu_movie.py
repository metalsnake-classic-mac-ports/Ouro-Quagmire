"""Run one of Quagmire's story sequences (CODE 4) in Unicorn and record
what it draws, with the tick of each call: the reference for the port's
movie player.

The clock advances one tick per TickCount call (the waits poll it), the
mouse button is never down (no skipping). Every drawing trap is written as
one line: `tick name port args`, rects as top,left,bottom,right; strings
as text; sheets by name (S164 the story sheet, S164m its mask, S164r /
S164rm the mirrored copies, O the level offscreen, B the second offscreen
-0xd88, W the window).

Usage: python3 -I re/tools/emu_movie.py NAME [out.txt]
  NAME: intro (0x342a), l10 (0x2b6a), l20 (0x1fea), l30 (0x1938),
  l40 (0x1086), end (0x48c6)
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import emu_frame as E  # noqa: E402
import toolbox  # noqa: E402

MOVIES = {"intro": 0x342a, "l10": 0x2b6a, "l20": 0x1fea, "l30": 0x1938, "l40": 0x1086, "end": 0x48c6}
OUT = []


class Ticking(toolbox.Input):
    """TickCount advances by one at every call."""

    @property
    def ticks(self):
        self._t += 1
        return self._t

    @ticks.setter
    def ticks(self, v):
        self._t = v


def pstr(m, a):
    n = m.uc.mem_read(a, 1)[0]
    return bytes(m.uc.mem_read(a + 1, n)).decode("mac_roman")


def main():
    name = sys.argv[1]
    E.Input = Ticking
    toolbox.DRAWING = toolbox.DRAWING + ("DrawString", "TextFont", "TextSize", "HideCursor", "ShowCursor")
    m, inp = E.setup()
    from machine import A5
    m.a5 = A5
    sheets = {}
    # the story sheet 164 and its mask 165 (seg2:0x332e), their mirrored
    # copies (seg1:0x4ace), the second offscreen -0xd88
    # (ports with their portRect: the mirroring reads the width)
    for i, (off, label) in enumerate(((-0x5aa, "S164"), (-0x5a6, "S164m"), (-0x5b2, "S164r"), (-0x5ae, "S164rm"))):
        port = E.PORTS + 0x600 + 0x100 * i
        m.uc.mem_write(port + 0x10, struct.pack(">4h", 0, 0, 153, 352))
        m.g32(off, port)
        sheets[port + 2] = label
    # the game's stand-in sheets are read too (their sizes do not matter)
    m.uc.mem_map(E.SHEET, 0x1000)
    port_b = E.PORTS + 0x400
    m.uc.mem_write(port_b + 0x10, struct.pack(">4h", 0, 0, 364, 512))
    m.g32(-0xd88, port_b)
    names = {m.g32(-0xd94): "O", m.g32(-0xd34): "W", port_b: "B"}
    current = [0]

    def sheet(bits):
        return sheets.get(bits) or E.sheet_name(m, bits) if bits != port_b + 2 else "B"

    def rect(a):
        return ",".join(str(v) for v in struct.unpack(">4h", m.uc.mem_read(a, 8)))

    def draw(mm, n, args):
        t = inp._t
        port = names.get(current[0], f"?{current[0]:x}")
        if n == "SetPort":
            current[0] = args[0]
            return
        if n == "CopyBits":
            src, dst, sr, dr, mode, rgn = args
            OUT.append(f"{t} CopyBits {sheet(src)}>{sheet(dst)} {rect(sr)} {rect(dr)} {mode}")
        elif n == "CopyMask":
            src, mask, dst, sr, mr, dr = args
            OUT.append(f"{t} CopyMask {sheet(src)}:{sheet(mask)}>{sheet(dst)} {rect(sr)} {rect(mr)} {rect(dr)}")
        elif n in ("EraseRect", "PaintRect", "FrameRect"):
            OUT.append(f"{t} {n} {port} {rect(args[0])}")
        elif n == "FillRect":
            OUT.append(f"{t} FillRect {port} {rect(args[0])} pat{args[1] - m.a5:#x}")
        elif n == "DrawString":
            OUT.append(f"{t} DrawString {port} {pstr(m, args[0])!r}")
        elif n in ("MoveTo", "LineTo", "PenSize", "ForeColor", "TextFont", "TextSize", "PenMode"):
            OUT.append(f"{t} {n} {port} {' '.join(str(a) for a in args)}")
        elif n == "RGBForeColor":
            OUT.append(f"{t} RGBForeColor {port} {struct.unpack('>3H', m.uc.mem_read(args[0], 6))}")
        else:
            OUT.append(f"{t} {n} {port}")

    toolbox.DRAW = draw
    E.LOGGING[0] = True
    sheet_bits = {}
    del sheet_bits
    # the sheet pointers are passed as bits (port + 2): the names above
    m.call_pascal(4, MOVIES[name], [], count=2_000_000_000)
    text = "\n".join(OUT) + "\n"
    if len(sys.argv) > 2:
        open(sys.argv[2], "w").write(text)
    else:
        sys.stdout.write(text)


if __name__ == "__main__":
    main()
