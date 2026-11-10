"""Schematic pictures of the 50 levels from the original's level builder
(emu_levels.py): the background ppat tiled from the play area's top left,
platforms as lines (red: type 1, green: type 0, other: blue), teleporter
domes, enemies and items as labelled boxes. For looking at the levels and
checking the tables against screenshots - not how the game draws them.

Usage: python3 -I re/tools/render_levels.py [level ...]
Writes re/work/levels/level_NN.png (512 x 364). Needs Pillow.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from emu_levels import ROOT, build, tables  # noqa: E402
from PIL import Image, ImageDraw  # noqa: E402

W = os.path.join(ROOT, "re", "work")


def render(level):
    m, _ = build(level)
    t = tables(m)
    tile = Image.open(os.path.join(W, "png", f"ppat_{m.g16(-0xc7a)}.png")).convert("RGB")
    im = Image.new("RGB", (512, 364))
    for y in range(0, 364, tile.height):
        for x in range(0, 512, tile.width):
            im.paste(tile, (x, y))
    d = ImageDraw.Draw(im)
    for p in t["platforms"]:
        col = {0: (0, 200, 0), 1: (220, 0, 0)}.get(p["type"], (0, 0, 255))
        d.rectangle((p["x1"], p["y"], p["x2"], p["y"] + 3), fill=col, outline=(0, 0, 0))
        d.text((p["x1"] + 2, p["y"] + 5), f"P{p['i']}", fill=(255, 255, 255))
    for e in t["teleporters"]:
        top, left, bottom, right = e["rect"]
        d.rectangle((left, top, right, bottom), outline=(255, 255, 0))
        d.text((left, top - 11), f"T{e['i']}>{e['dest']}", fill=(255, 255, 0))
    for e in t["enemies"]:
        top, left, bottom, right = e["rect"]
        d.rectangle((left, top, max(left, right), max(top, bottom)), outline=(255, 0, 255))
        d.text((left, top - 11), f"E{e['kind']}", fill=(255, 0, 255))
    for e in t["items"]:
        top, left, bottom, right = e["rect"]
        d.rectangle((left, top, max(left, right), max(top, bottom)), outline=(0, 255, 255))
        d.text((left, top - 11), f"I{e['kind']}", fill=(0, 255, 255))
    name = m.read(-0x750, 36)
    d.text((4, 350), f"{level} {name[1:1 + name[0]].decode('mac_roman')}", fill=(255, 255, 255))
    return im


if __name__ == "__main__":
    levels = [int(a) for a in sys.argv[1:]] or list(range(1, 51))
    os.makedirs(os.path.join(W, "levels"), exist_ok=True)
    for lv in levels:
        render(lv).save(os.path.join(W, "levels", f"level_{lv:02d}.png"))
