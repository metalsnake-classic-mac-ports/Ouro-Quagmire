"""Run the original's level drawing (seg2:0x5f2, what seg2:0x53e calls
after building a level) in Unicorn and record every CopyMask: which
sprite sheet (by a marker pointer put into the port tables), source and
destination rects. Then compose the level picture from the pack-to-be
PNGs (re/work/png): the background ppat tiled, the recorded copies on top.

Usage: python3 -I re/tools/emu_draw.py [level ...]   (default 1..50)
Writes re/work/diff/draw.txt (one line per copy) and
re/work/levels/draw_NN.png (512 x 364). Needs Pillow.

Port tables (seg2:0x1af6 and 0x1bc0 load them with seg1:0x4c96 / 0x4d7a):
  -0x650 + 4 k, k 1..5: platform sets 133, 172, 170, 174, 156
  -0x63c + 4 k: their masks (PICT + 1)
  -0x628 + 4 k, k 1..14: enemy kinds (PICT below), -0x5f0 + 4 k: masks
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from emu_levels import ROOT, build, set_rect, trap_sites  # noqa: E402
from machine import A5, SEG_BASE, SEG_SIZE  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402
from unicorn.m68k_const import UC_M68K_REG_A7  # noqa: E402

W = os.path.join(ROOT, "re", "work")
SETS = {1: 133, 2: 172, 3: 170, 4: 174, 5: 156}
KINDS = {1: 135, 2: 139, 3: 144, 4: 146, 5: 148, 6: 152, 7: 154, 8: 158,
         9: 160, 10: 162, 11: 166, 12: 168, 13: 176, 14: 178}
MARK = 0x900000          # fake GrafPorts: MARK + 0x100 * n
DEST = MARK + 0x100 * 99  # the offscreen the level is drawn into


def markers():
    """(A5 offset of the pointer, PICT id) for every port table entry."""
    out = []
    for k, pic in SETS.items():
        out.append((-0x650 + 4 * k, pic))
        out.append((-0x63c + 4 * k, pic + 1))
    for k, pic in KINDS.items():
        out.append((-0x628 + 4 * k, pic))
        out.append((-0x5f0 + 4 * k, pic + 1))
    return out


def draw(level):
    m, _ = build(level)
    m.uc.mem_map(MARK, 0x10000)
    pics = {}
    for n, (off, pic) in enumerate(markers()):
        m.g32(off, MARK + 0x100 * n)
        pics[MARK + 0x100 * n + 2] = pic
    # the builder copied the kind pointers before they were set: copy again
    for i in range(1, 8):
        b = -0xa5a + 50 * i
        if m.g8(b):
            kind = m.g16(b + 4)
            m.g32(-0xd70 + 4 * i, m.g32(-0x628 + 4 * kind))
            m.g32(-0xd54 + 4 * i, m.g32(-0x5f0 + 4 * kind))
    pics[DEST + 2] = "screen"
    copies = []

    def copy_mask(mm, site):
        sp = mm.uc.reg_read(UC_M68K_REG_A7)
        dr, mr, sr, dst, msk, src = struct.unpack(">6I", mm.uc.mem_read(sp, 24))
        rect = lambda a: struct.unpack(">4h", mm.uc.mem_read(a, 8))
        copies.append((pics.get(src, hex(src)), pics.get(msk, hex(msk)), pics.get(dst, hex(dst)),
                       rect(sr), rect(mr), rect(dr), site))
        mm.uc.reg_write(UC_M68K_REG_A7, sp + 24)

    def set_port(mm):
        mm.uc.reg_write(UC_M68K_REG_A7, mm.uc.reg_read(UC_M68K_REG_A7) + 4)

    for seg, off in trap_sites("CopyMask"):
        if seg == 2:
            m.stub_trap(seg, off, lambda mm, site=off: copy_mask(mm, site))
    for seg, off in trap_sites("SetPort"):
        if seg == 2:
            m.stub_trap(seg, off, set_port)
    # stop before the name box (seg2:0xf1c) - drawn by text, not copies
    stop = SEG_BASE + 2 * SEG_SIZE + 0xf1c
    m.uc.hook_add(UC_HOOK_CODE, lambda uc, a, s, _: uc.emu_stop(), begin=stop, end=stop)
    m.call_pascal(2, 0x5f2, [(">h", m.g16(-0x856)), (">I", DEST)])
    return m, copies


def compose(m, copies):
    from PIL import Image
    tile = Image.open(os.path.join(W, "png", f"ppat_{m.g16(-0xc7a)}.png")).convert("RGB")
    im = Image.new("RGB", (512, 364))
    for y in range(0, 364, tile.height):
        for x in range(0, 512, tile.width):
            im.paste(tile, (x, y))
    cache = {}

    def png(pic):
        if pic not in cache:
            cache[pic] = Image.open(os.path.join(W, "png", f"PICT_{pic}.png")).convert("RGB")
        return cache[pic]
    for src, msk, dst, sr, mr, dr, _ in copies:
        if dst != "screen" or not isinstance(src, int):
            continue
        s, k = png(src), png(msk)
        h, w = sr[2] - sr[0], sr[3] - sr[1]
        if (dr[2] - dr[0], dr[3] - dr[1]) != (h, w) or h <= 0 or w <= 0:
            continue
        sp, kp, ip = s.load(), k.load(), im.load()
        for y in range(h):
            for x in range(w):
                if kp[mr[1] + x, mr[0] + y] == (0, 0, 0):
                    tx, ty = dr[1] + x, dr[0] + y
                    if 0 <= tx < 512 and 0 <= ty < 364:
                        ip[tx, ty] = sp[sr[1] + x, sr[0] + y]
    return im


if __name__ == "__main__":
    levels = [int(a) for a in sys.argv[1:]] or list(range(1, 51))
    os.makedirs(os.path.join(W, "levels"), exist_ok=True)
    os.makedirs(os.path.join(W, "diff"), exist_ok=True)
    with open(os.path.join(W, "diff", "draw.txt"), "w") as out:
        for lv in levels:
            m, copies = draw(lv)
            for c in copies:
                out.write(f"{lv} src {c[0]} mask {c[1]} dst {c[2]} srect {c[3]} mrect {c[4]} drect {c[5]} site {c[6]:x}\n")
            compose(m, copies).save(os.path.join(W, "levels", f"draw_{lv:02d}.png"))
            print(lv, len(copies), "copies")
