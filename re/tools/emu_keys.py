"""The keys dialog (Set Controls, seg2:0x2f82) from the original:
- seg2:0x1f5c maps a typed character to the index of its key in PICT 141
  (500: not on the picture, cannot be chosen);
- seg2:0x21f8 maps an index back to its character;
- seg2:0x254e gives the rect framed around a character's key;
- seg2:0x28b0 is a click on the keyboard picture: which character it picks
  (seg2:0x280a, patched to record its argument).
All are nested Pascal routines: the static link is the last argument, and
0x24a0 (point in rect) reads the click and the window's origin from the
dialog's frame through it.

Usage: python3 -I re/tools/emu_keys.py
Writes re/work/diff/keys.txt:
  C char index        for every char 0..255
  I index char        for every index 0..100 that 0x1f5c gives
  R char t l b r      the frame rect for every char with a key
  K v h char          for every point of the dialog a click picks a key at
"""
import os
import struct
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOLS = os.environ.get("OURO_TOOLS", os.path.join(ROOT, "..", "ouro-tools"))
sys.path.insert(0, os.path.join(TOOLS, "re"))
from machine import STACK, Machine  # noqa: E402
from unicorn.m68k_const import UC_M68K_REG_A7  # noqa: E402

W = os.path.join(ROOT, "re", "work")
RECT = STACK - 0x9000   # the VAR rect of 0x254e
FRAME = STACK - 0x8000  # the dialog's frame (a6 of seg2:0x2f82)
PICKED = 0x800          # where the patched 0x280a writes its character


def set_rect(m):
    sp = m.uc.reg_read(UC_M68K_REG_A7)
    bottom, right, top, left = struct.unpack(">hhhh", m.uc.mem_read(sp, 8))
    (ptr,) = struct.unpack(">I", m.uc.mem_read(sp + 8, 4))
    m.uc.mem_write(ptr, struct.pack(">hhhh", top, left, bottom, right))
    m.uc.reg_write(UC_M68K_REG_A7, sp + 12)


def main():
    m = Machine(os.path.join(W, "app"))
    for site in m.find(2, b"\xa8\xa7"):
        if 0x254E <= site < 0x271C:
            m.stub_trap(2, site, set_rect)
    # 0x280a(char, link): write the char to PICKED and return
    m.uc.mem_write(m.address(2, 0x280A), bytes.fromhex("33ef00080000" + f"{PICKED:04x}" + "205f5c4f4ed0"))
    out, chars = [], []
    for c in range(256):
        (i,) = struct.unpack(">h", m.call_pascal(2, 0x1F5C, [(">h", c), (">I", 0)], result=2))
        out.append(f"C {c} {i}")
        if i != 500:
            chars.append((c, i))
    for _, i in sorted(chars, key=lambda x: x[1]):
        (c,) = struct.unpack(">h", m.call_pascal(2, 0x21F8, [(">h", i), (">I", 0)], result=2))
        out.append(f"I {i} {c}")
    for c, _ in chars:
        m.call_pascal(2, 0x254E, [(">I", RECT), (">h", c), (">I", 0)])
        t, l, b, r = struct.unpack(">hhhh", m.uc.mem_read(RECT, 8))
        out.append(f"R {c} {t} {l} {b} {r}")
    m.uc.mem_write(FRAME - 0x3E, struct.pack(">hh", 0, 0))  # window origin
    for v in range(20, 110):
        for h in range(220, 480):
            m.uc.mem_write(PICKED, b"\0\0")
            m.uc.mem_write(FRAME - 0x30, struct.pack(">hh", v, h))
            m.call_pascal(2, 0x28B0, [(">I", FRAME)])
            (c,) = struct.unpack(">h", m.uc.mem_read(PICKED, 2))
            if c:
                out.append(f"K {v} {h} {c}")
    with open(os.path.join(W, "diff", "keys.txt"), "w") as f:
        f.write("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
