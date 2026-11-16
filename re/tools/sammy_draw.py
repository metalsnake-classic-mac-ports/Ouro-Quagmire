"""Sammy the Cyclebot: run its level drawing (CODE 2 0x40bc, what CODE 2
0x3f7e calls after building a level) in Unicorn after the build
(sammy_levels.py) and record every QuickDraw call it makes, in order:
CopyMask and CopyBits with the sheets by name, the rects; SetPort, MoveTo,
LineTo, ForeColor; the name box (CODE 2 0x3e5a, text) as one line. Then
compose the level picture from the work folder's PNGs.

Usage: python3 -I re/tools/sammy_draw.py [--preset game] [LEVEL ...]
       (default 1..100)
Writes re/work/sammy/diff/draw.txt (one line per call) and
re/work/sammy/levels/draw_NNN.png (640 x 480); with --preset (a game under
way, sammy_levels.py) draw_game.txt alone. Needs Pillow.

The ports of the sheets are fake: every global that holds one gets a
marker address (and, read as a handle, a marker that points to one), so a
call's source and destination name the global and the PICT loaded there
(CODE 2 0x1550 ff., 0x2936 ff.).
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sammy_levels import WORK, build, trap_sites  # noqa: E402
from machine import A5  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402
from unicorn.m68k_const import UC_M68K_REG_A7, UC_M68K_REG_PC  # noqa: E402

# global (A5 offset) -> what it holds; PICT ids where the loaders name them
SETS = {1: 133, 2: 172, 3: 170, 4: 174, 5: 156}   # -0x6be + 4 k, as loaded
KINDS = {1: 135, 2: 139, 3: 144, 4: 146, 5: 148, 6: 152, 7: 154, 8: 158, 9: 160,
         10: 162, 11: 166, 12: 168, 13: 176, 14: 178, 15: 193, 16: 195, 17: 197,
         18: 199, 19: 201, 20: 203, 21: 205, 22: 207, 23: 209, 24: 211, 25: 214}


def port_globals():
    """(A5 offset, name) of every global holding a port the drawing uses."""
    out = []
    for k, pict in SETS.items():
        out.append((-0x6BE + 4 * k, f"PICT {pict}"))
        out.append((-0x6AA + 4 * k, f"PICT {pict + 1}"))
    for k, pict in KINDS.items():
        out.append((-0x696 + 4 * k, f"PICT {pict}"))
        out.append((-0x632 + 4 * k, f"PICT {pict + 1}"))
    out += [(-0x1880, "PICT 132"), (-0x187C, "PICT 131"), (-0x1964, "PICT 188"),
            (-0x1960, "PICT 189"), (-0x1954, "PICT 186"), (-0x1950, "PICT 187"),
            (-0x194C, "PICT 191"), (-0x1948, "PICT 192"), (-0x1942, "g-0x1942"),
            (-0x193E, "g-0x193e"), (-0x193A, "g-0x193a"), (-0x1884, "level"),
            (-0x181C, "window")]
    return out


MARK = 0x00A00000          # fake ports: MARK + 0x100 n
HANDLES = 0x00A80000       # fake handles: HANDLES + 0x10 n holds MARK + 0x100 n


def draw(level, preset=None):
    m, _ = build(level, preset=preset)
    m.uc.mem_map(MARK, 0x100000)
    names = {}
    for n, (offset, name) in enumerate(port_globals()):
        port = MARK + 0x100 * n
        m.g32(offset, port)
        m.uc.mem_write(HANDLES + 0x10 * n, struct.pack(">I", port))
        names[port] = name
        names[port + 2] = name           # its bits (port + 2)
        names[A5 + offset] = name        # the global's address, used as a handle
    # the builder copied the kinds' ports into the enemies before the
    # markers were set: copy them again (-0x1858 / -0x183c + 4 i)
    for i in range(1, 8):
        at = -0x1028 + 52 * i
        if m.g8(at):
            kind = m.g16(at + 4)
            m.g32(-0x1858 + 4 * i, m.g32(-0x696 + 4 * kind))
            m.g32(-0x183C + 4 * i, m.g32(-0x632 + 4 * kind))
    calls = []

    def name(address):
        return names.get(address, f"{address:#x}")

    def rect(address):
        return struct.unpack(">4h", m.uc.mem_read(address, 8))

    def stack(size):
        sp = m.uc.reg_read(UC_M68K_REG_A7)
        return sp, bytes(m.uc.mem_read(sp, size))

    def copy_mask(mm):
        sp, data = stack(24)
        dst_rect, mask_rect, src_rect, dst, mask, src = struct.unpack(">6I", data)
        calls.append(f"CopyMask {name(src)} {name(mask)} {name(dst)} {rect(src_rect)} {rect(mask_rect)} {rect(dst_rect)}")
        mm.uc.reg_write(UC_M68K_REG_A7, sp + 24)

    def copy_bits(mm):
        sp, data = stack(22)
        rgn, mode, dst_rect, src_rect, dst, src = struct.unpack(">IhIIII", data)
        calls.append(f"CopyBits {name(src)} {name(dst)} {rect(src_rect)} {rect(dst_rect)} mode {mode}")
        mm.uc.reg_write(UC_M68K_REG_A7, sp + 22)

    def set_port(mm):
        sp, data = stack(4)
        calls.append(f"SetPort {name(struct.unpack('>I', data)[0])}")
        mm.uc.reg_write(UC_M68K_REG_A7, sp + 4)

    def two_words(label):
        def stub(mm):
            sp, data = stack(4)
            v, h = struct.unpack(">hh", data)
            calls.append(f"{label} {h} {v}")
            mm.uc.reg_write(UC_M68K_REG_A7, sp + 4)
        return stub

    def fore_color(mm):
        sp, data = stack(4)
        calls.append(f"ForeColor {struct.unpack('>i', data)[0]}")
        mm.uc.reg_write(UC_M68K_REG_A7, sp + 4)

    for trap, stub in (("CopyMask", copy_mask), ("CopyBits", copy_bits), ("SetPort", set_port),
                       ("MoveTo", two_words("MoveTo")), ("LineTo", two_words("LineTo")),
                       ("ForeColor", fore_color)):
        for seg, off in trap_sites(trap):
            if seg in (1, 2):
                m.stub_trap(seg, off, stub)

    # the background pattern (CODE 2 0x4060) and the name box (0x3e5a):
    # recorded as one line each, not run (Pascal: the callee pops its
    # arguments - 2 bytes, none)
    def skip(label, argument_bytes, describe):
        def hook(uc, address, size, _):
            sp = uc.reg_read(UC_M68K_REG_A7)
            ret = struct.unpack(">I", uc.mem_read(sp, 4))[0]
            calls.append(f"{label} {describe(sp)}".rstrip())
            uc.reg_write(UC_M68K_REG_A7, sp + 4 + argument_bytes)
            uc.reg_write(UC_M68K_REG_PC, ret)
        return hook
    for offset, label, size, describe in (
            (0x4060, "Background ppat", 2, lambda sp: struct.unpack(">h", m.uc.mem_read(sp + 4, 2))[0]),
            (0x3E5A, "NameBox", 0, lambda sp: "")):
        address = m.address(2, offset)
        m.uc.hook_add(UC_HOOK_CODE, skip(label, size, describe), begin=address, end=address)
    m.call_pascal(2, 0x40BC, [(">h", m.g16(-0x8C4)), (">I", m.g32(-0x1884))])
    return m, calls


def compose(m, calls):
    """The level offscreen: the background ppat tiled, then every CopyMask
    into it (sheets from re/work/sammy/png with their masks)."""
    import re
    from PIL import Image
    pattern = m.g16(-0x1644)
    canvas = Image.new("RGB", (640, 480))
    path = os.path.join(WORK, "png", f"ppat_{pattern}.png")
    if os.path.exists(path):
        tile = Image.open(path).convert("RGB")
        for y in range(0, 480, tile.height):
            for x in range(0, 640, tile.width):
                canvas.paste(tile, (x, y))
    cache = {}

    def sheet(pict):
        if pict not in cache:
            cache[pict] = Image.open(os.path.join(WORK, "png", f"tPIC_{pict}.png")).convert("RGB")
        return cache[pict]
    pixels = canvas.load()
    for line in calls:
        found = re.match(r"CopyMask PICT (\d+) PICT (\d+) level \(([-\d, ]+)\) \(([-\d, ]+)\) \(([-\d, ]+)\)", line)
        if not found:
            continue
        src, mask = sheet(int(found.group(1))), sheet(int(found.group(2)))
        sr, mr, dr = (tuple(int(v) for v in found.group(k).split(", ")) for k in (3, 4, 5))
        h, w = sr[2] - sr[0], sr[3] - sr[1]
        if (dr[2] - dr[0], dr[3] - dr[1]) != (h, w) or h <= 0 or w <= 0:
            continue
        sp, kp = src.load(), mask.load()
        for y in range(h):
            for x in range(w):
                if sr[1] + x < src.width and sr[0] + y < src.height and kp[mr[1] + x, mr[0] + y] == (0, 0, 0):
                    tx, ty = dr[1] + x, dr[0] + y
                    if 0 <= tx < 640 and 0 <= ty < 480:
                        pixels[tx, ty] = sp[sr[1] + x, sr[0] + y]
    return canvas


def main():
    arguments = sys.argv[1:]
    preset = None
    if "--preset" in arguments:
        at = arguments.index("--preset")
        preset = arguments[at + 1]
        del arguments[at:at + 2]
    levels = [int(a) for a in arguments] or list(range(1, 101))
    os.makedirs(os.path.join(WORK, "levels"), exist_ok=True)
    os.makedirs(os.path.join(WORK, "diff"), exist_ok=True)
    name = f"draw_{preset}.txt" if preset else "draw.txt"
    with open(os.path.join(WORK, "diff", name), "w") as out:
        for level in levels:
            m, calls = draw(level, preset)
            out.write(f"level {level}\n")
            for line in calls:
                out.write(f"  {line}\n")
            if not preset:
                compose(m, calls).save(os.path.join(WORK, "levels", f"draw_{level:03d}.png"))
            print(level, len(calls), "calls")


if __name__ == "__main__":
    main()
