"""Run one of Quagmire's story sequences (CODE 4) in Unicorn and record
what it does: the reference for the port's movie engine
(crates/quagmire-original/tests/diff_movies.rs).

The clock advances one tick per TickCount call (the waits poll it), the
mouse button is never down (no skipping). One line per event, in the
format the port's engine prints (`quagmire_core::movie::Event`):

  wait N                       a wait of N ticks (seg4:0x44, or a frame
                               of seg4:0x282)
  fade_out N / fade_in N       seg2:0x280 / 0x2cc with N steps
  sound ID PRIORITY            PlaySound (seg1:0x4a90)
  fill PORT t,l,b,r PATTERN    FillRect (pattern: its A5 offset)
  frame PORT t,l,b,r COLOUR    FrameRect in the port's ForeColor
  copy FROM>TO src dst         CopyBits srcCopy
  mask SHEET:MASK>TO src mask dst   CopyMask
  text PORT h,v SIZE COLOUR 'string'   DrawString at the pen, TextSize,
                               ForeColor (the font is not recorded: the
                               harness's GetFNum knows no names)

Ports and sheets by their globals: O offscreen -0xd94, B buffer -0xd88,
W window -0xd34, S164 / S164m the story sheet and its mask (-0x5aa /
-0x5a6), S164r / S164rm mirrored (-0x5b2 / -0x5ae), P / PM PICT 132 and
its mask (-0xd90 / -0xd8c), R / RM the robot sheet and its mask (-0xd74
/ -0xd70).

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
from unicorn import UC_HOOK_CODE  # noqa: E402
from unicorn.m68k_const import UC_M68K_REG_A6, UC_M68K_REG_A7  # noqa: E402

MOVIES = {"intro": 0x342a, "l10": 0x2b6a, "l20": 0x1fea, "l30": 0x1938, "l40": 0x1086, "end": 0x48c6}
NAMES = {-0xd94: "O", -0xd88: "B", -0xd34: "W", -0x5aa: "S164", -0x5a6: "S164m", -0x5b2: "S164r", -0x5ae: "S164rm",
         -0xd90: "P", -0xd8c: "PM", -0xd74: "R", -0xd70: "RM"}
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


class Sounds(list):
    def append(self, v):
        # hook_pascal hands the argument bytes from the stack's top: the
        # priority (pushed last) first
        prio, sid = v
        OUT.append(f"sound {sid} {prio}")


def pstr(m, a):
    n = m.uc.mem_read(a, 1)[0]
    return bytes(m.uc.mem_read(a + 1, n)).decode("mac_roman")


def main():
    name = sys.argv[1]
    E.Input = Ticking
    E.SOUNDS = Sounds()
    toolbox.DRAWING = toolbox.DRAWING + ("DrawString", "TextFont", "TextSize")
    m, inp = E.setup()
    from machine import A5
    m.a5 = A5
    # every port or sheet gets a stand-in GrafPort with a portRect (the
    # mirroring reads the width): 512 x 364, the story sheet 352 x 153
    by_bits = {}
    for k, (g, label) in enumerate(NAMES.items()):
        port = E.PORTS + 0x400 + 0x80 * k
        size = (153, 352) if label.startswith("S164") else (364, 512)
        m.uc.mem_write(port + 0x10, struct.pack(">4h", 0, 0, *size))
        m.g32(g, port)
        by_bits[port + 2] = label
    by_port = {b - 2: n for b, n in by_bits.items()}
    state = {"port": None, "color": {}, "at": (0, 0), "size": 12}

    def rect(a):
        return ",".join(str(v) for v in struct.unpack(">4h", m.uc.mem_read(a, 8)))

    def draw(mm, n, args):
        port = by_port.get(state["port"], f"?{state['port']}")
        if n == "SetPort":
            state["port"] = args[0]
        elif n == "ForeColor":
            state["color"][port] = args[0]
        elif n == "MoveTo":
            state["at"] = args
        elif n == "TextSize":
            state["size"] = args[0]
        elif n == "CopyBits":
            src, dst, sr, dr, mode, rgn = args
            OUT.append(f"copy {by_bits.get(src)}>{by_bits.get(dst)} {rect(sr)} {rect(dr)}")
        elif n == "CopyMask":
            src, mask, dst, sr, mr, dr = args
            OUT.append(f"mask {by_bits.get(src)}:{by_bits.get(mask)}>{by_bits.get(dst)} {rect(sr)} {rect(mr)} {rect(dr)}")
        elif n == "FillRect":
            OUT.append(f"fill {port} {rect(args[0])} {args[1] - m.a5}")
        elif n == "FrameRect":
            OUT.append(f"frame {port} {rect(args[0])} {state['color'].get(port, 33)}")
        elif n == "DrawString":
            h, v = state["at"]
            OUT.append(f"text {port} {h},{v} {state['size']} {state['color'].get(port, 33)} {pstr(m, args[0])!r}")

    toolbox.DRAW = draw
    E.LOGGING[0] = True

    def at(seg, off, fn):
        a = m.address(seg, off)
        m.uc.hook_add(UC_HOOK_CODE, lambda uc, ad, s, _: fn(uc), begin=a, end=a)

    word = lambda uc, a: struct.unpack(">h", uc.mem_read(a, 2))[0]
    sp = lambda uc: uc.reg_read(UC_M68K_REG_A7)
    # seg4:0x44(ticks); seg4:0x282's frame wait ($a(a6)) after its sprite
    # pass; the fades (steps under the flag byte)
    at(4, 0x44, lambda uc: OUT.append(f"wait {word(uc, sp(uc) + 4)}"))
    at(4, 0x460, lambda uc: OUT.append(f"wait {word(uc, uc.reg_read(UC_M68K_REG_A6) + 0xa)}"))
    at(2, 0x280, lambda uc: OUT.append(f"fade_out {word(uc, sp(uc) + 6)}"))
    at(2, 0x2cc, lambda uc: OUT.append(f"fade_in {word(uc, sp(uc) + 6)}"))
    m.call_pascal(4, MOVIES[name], [], count=2_000_000_000)
    text = "\n".join(OUT) + "\n"
    if len(sys.argv) > 2:
        open(sys.argv[2], "w").write(text)
    else:
        sys.stdout.write(text)


if __name__ == "__main__":
    main()
