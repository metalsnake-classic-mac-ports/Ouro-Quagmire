"""Read the story sequences' scripts out of CODE 4 without running them:
each movie routine is a straight chain of argument pushes and calls of the
movie helpers. Prints one command per call with its arguments (strings as
text). A prototype for the extract tool's parser; anything it does not
know is printed as `??` with its address.

Usage: python3 -I re/tools/movie_scripts.py [name]
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CODE = open(os.path.join(HERE, "..", "work", "app", "code", "seg04.bin"), "rb").read()
MOVIES = {"intro": 0x342a, "l10": 0x2b6a, "l20": 0x1fea, "l30": 0x1938, "l40": 0x1086, "end": 0x48c6}
HELPERS = {0x0: "reset", 0x44: "wait", 0x8c: "actor", 0x282: "play", 0x4a6: "erase_caption", 0x4d0: "caption",
           0x598: "costume", 0x101e: "h101e", 0x1836: "h1836", 0x1f82: "h1f82", 0x41ae: "scene", 0x47ec: "h47ec",
           0x485a: "h485a", 0x5c80: "end"}


def w(o):
    return struct.unpack(">H", CODE[o:o + 2])[0]


def s(o):
    return struct.unpack(">h", CODE[o:o + 2])[0]


def pstr(o):
    n = CODE[o]
    return CODE[o + 1:o + 1 + n].decode("mac_roman")


def parse(start):
    o = start
    assert w(o) == 0x4e56, hex(o)   # link a6
    o += 4
    stack = []
    d0 = None
    out = []
    while True:
        op = w(o)
        if op == 0x3f3c:                       # move.w #imm,-(a7)
            stack.append(s(o + 2)); o += 4
        elif op == 0x4267:                     # clr.w -(a7)
            stack.append(0); o += 2
        elif op == 0x1f3c:                     # move.b #imm,-(a7)
            stack.append(("b", CODE[o + 3])); o += 4
        elif op == 0x4227:                     # clr.b -(a7)
            stack.append(("b", 0)); o += 2
        elif op & 0xff00 == 0x7000:            # moveq #imm,d0
            d0 = struct.unpack(">b", CODE[o + 1:o + 2])[0]; o += 2
        elif op == 0x2f00:                     # move.l d0,-(a7)
            stack.append(("l", d0)); o += 2
        elif op == 0x2f3c:                     # move.l #imm,-(a7)
            stack.append(("l", struct.unpack(">i", CODE[o + 2:o + 6])[0])); o += 6
        elif op == 0x487a:                     # pea d16(pc)
            stack.append(("s", pstr(o + 2 + s(o + 2)))); o += 4
        elif op == 0x486d:                     # pea d16(a5)
            stack.append(("g", s(o + 2))); o += 4
        elif op == 0x4eba:                     # jsr d16(pc)
            t = o + 2 + s(o + 2)
            out.append((o, HELPERS.get(t, f"seg4:{t:#x}"), stack)); stack = []; o += 4
        elif op == 0x4ead:                     # jsr d16(a5): jump table
            out.append((o, f"jt{s(o + 2):#x}", stack)); stack = []; o += 4
        elif op == 0x1b7c:                     # move.b #imm,d16(a5)
            out.append((o, f"set.b {s(o + 4):#x}", [CODE[o + 3]])); o += 6
        elif op == 0x3b7c:                     # move.w #imm,d16(a5)
            out.append((o, f"set.w {s(o + 4):#x}", [s(o + 2)])); o += 6
        elif op == 0x422d:                     # clr.b d16(a5)
            out.append((o, f"set.b {s(o + 2):#x}", [0])); o += 4
        elif op == 0x426d:                     # clr.w d16(a5)
            out.append((o, f"set.w {s(o + 2):#x}", [0])); o += 4
        elif op == 0x48e7:                     # movem.l regs,-(a7): saved registers
            o += 4
        elif op == 0x2f0e:                     # move.l a6,-(a7): a nested routine's static link
            stack.append(("a6", 0)); o += 2
        elif op == 0x4e5e:                     # unlk
            break
        else:
            out.append((o, f"?? {op:04x}", stack)); break
    return out


def fmt(a):
    if isinstance(a, tuple):
        k, v = a
        return repr(v) if k == "s" else (f"{v:#x}" if k == "g" else ("a6" if k == "a6" else f"{k}{v}"))
    return str(a)


for name, at in MOVIES.items():
    if len(sys.argv) > 1 and name != sys.argv[1]:
        continue
    print(f"== {name} {at:#x}")
    for o, cmd, args in parse(at):
        print(f"  {o:5x} {cmd} {' '.join(fmt(a) for a in args)}")
