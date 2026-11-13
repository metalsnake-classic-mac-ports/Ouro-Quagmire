"""Run the title screen's credits (seg3:0x228, one call a tick) in Unicorn
and record what it does: the reference for the port's credits sign
(crates/quagmire/src/credits.rs, test `credits_as_the_original`).

seg2:0x3c8 clears both counters first. One line per sign made (seg3:0x0,
its arguments) and per tick:

  sign NEXT SIZE FROM_RIGHT COLOUR FONT 'line 1' 'line 2'
  text H,V 'string'                  DrawString at the pen (into the sign)
  tick K TIMER NEXT left,top,right,bottom [shown]
                                     after call K: the counters, the sign's
                                     rect (-0x58c); shown = queued for the
                                     sprite pass (seg3:0x8b0)

Usage: python3 -I re/tools/emu_credits.py TICKS [out.txt]
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import emu_frame as E  # noqa: E402
import toolbox  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402
from unicorn.m68k_const import UC_M68K_REG_A7  # noqa: E402

OUT = []
# the sign and its mask (-0x574 / -0x56c), PICT 130 and 150 (-0x578 /
# -0x570), the offscreen, buffer and window
PORTS = (-0x574, -0x56c, -0x578, -0x570, -0xd94, -0xd88, -0xd34)


def pstr(m, a):
    n = m.uc.mem_read(a, 1)[0]
    return bytes(m.uc.mem_read(a + 1, n)).decode("mac_roman")


def main():
    ticks = int(sys.argv[1])
    toolbox.DRAWING = toolbox.DRAWING + ("DrawString", "TextFont", "TextSize")
    m, inp = E.setup()
    from machine import A5
    m.a5 = A5
    for k, g in enumerate(PORTS):
        port = E.PORTS + 0x400 + 0x80 * k
        m.uc.mem_write(port + 0x10, struct.pack(">4h", 0, 0, 364, 512))
        m.g32(g, port)
    pen = {"at": (0, 0)}

    def draw(mm, n, args):
        if n == "MoveTo":
            pen["at"] = args
        elif n == "DrawString":
            h, v = pen["at"]
            OUT.append(f"text {h},{v} {pstr(m, args[0])!r}")

    toolbox.DRAW = draw
    E.LOGGING[0] = True
    queued = [False]
    sp = lambda: m.uc.reg_read(UC_M68K_REG_A7)

    def make(uc):
        # Pascal: the arguments under the return address, the last first
        s = sp() + 4
        color, flag, font, l2, l1, size, nxt = struct.unpack(">IHIIIhh", bytes(uc.mem_read(s, 22)))
        OUT.append(f"sign {nxt} {size} {flag >> 8} {color} {pstr(m, font)} {pstr(m, l1)!r} {pstr(m, l2)!r}")

    def at(off, fn):
        a = m.address(3, off)
        m.uc.hook_add(UC_HOOK_CODE, lambda uc, ad, s, _: fn(uc), begin=a, end=a)

    at(0x0, make)
    at(0x8b0, lambda uc: queued.__setitem__(0, True))
    m.g16(-0x57a, 0)
    m.g16(-0x57c, 0)
    for k in range(1, ticks + 1):
        queued[0] = False
        m.call(3, 0x228)
        r = struct.unpack(">4h", m.read(-0x58c, 8))
        top, left, bottom, right = r
        OUT.append(f"tick {k} {m.g16(-0x57a)} {m.g16(-0x57c)} {left},{top},{right},{bottom}" + (" shown" if queued[0] else ""))
    text = "\n".join(OUT) + "\n"
    if len(sys.argv) > 2:
        open(sys.argv[2], "w").write(text)
    else:
        sys.stdout.write(text)


if __name__ == "__main__":
    main()
