"""Sammy the Cyclebot: write its frame list (crates/quagmire-data/
frames-sammy.txt) from

- the cuts the game makes (the port's census, its core checked against
  the original: `OURO_CENSUS=FILE cargo test --release -p quagmire
  census_of_the_cuts -- --ignored`; lines "sheet mask l t r b ml mt mr mb"),
- the original's level drawing (re/work/sammy/diff/draw.txt and
  draw_game.txt: every CopyMask, levels 1-100),
- the opaque areas of each sheet's mask (8-connected black pixels), so a
  sprite the runs did not reach still gets its frame,

merged until no two frames of a sheet overlap (a cut then lies in one
frame). Frames are named by their place in the sheet (x LEFT - y TOP),
grouped by the sheet's role.

Usage: python3 -I re/tools/sammy_frames.py CENSUS PICTURES_DIR [DRAW_FILE...] > crates/quagmire-data/frames-sammy.txt
  PICTURES_DIR: the pack's pictures/ (unzip data/ouro-sammy-data.zip)
  DRAW_FILE: the original's recorded drawing (re/work/sammy/diff/draw*.txt)
"""
import collections
import struct
import sys
import zlib

# The sheets by role: group name, sheet, its mask (None: frames without
# alpha - the lock's buttons use their mask at other rects).
GROUPS = [
    ("small", 132, 131),
    ("platforms-133", 133, 134),
    ("platforms-156", 156, 157),
    ("platforms-170", 170, 171),
    ("platforms-172", 172, 173),
    ("platforms-174", 174, 175),
    ("robot", 137, 138),
    ("eyeball", 135, 136),
    ("launcher", 139, 140),
    ("dragon", 144, 145),
    ("barrier", 146, 147),
    ("witch", 148, 149),
    ("crawler", 152, 153),
    ("bat", 154, 155),
    ("spikes", 158, 159),
    ("mine", 160, 161),
    ("bomb-launcher", 166, 167),
    ("red-robot", 168, 169),
    ("slicer", 176, 177),
    ("guard", 178, 179),
    ("hopper", 193, 194),
    ("wizard", 195, 196),
    ("pelican", 197, 198),
    ("inchworm", 199, 200),
    ("knight", 201, 202),
    ("laser", 203, 204),
    ("falling-ice", 205, 206),
    ("dog", 207, 208),
    ("kind-23", 209, 210),
    ("bomber", 211, 212),
    ("wizard-2", 214, 215),
    ("rotor", 186, 187),
    ("hook", 188, 189),
    ("lock-buttons", 191, None),
    ("bonus", 220, 221),
    ("ending", 311, 312),
]


def read_png(path):
    """RGB(A) 8-bit, not interlaced: rows of (r, g, b)."""
    d = open(path, "rb").read()
    i, idat, w, h, ct = 8, b"", 0, 0, 0
    while i < len(d):
        n, t = struct.unpack(">I4s", d[i:i + 8])
        c = d[i + 8:i + 8 + n]
        if t == b"IHDR":
            w, h, _, ct = struct.unpack(">IIBB", c[:10])
        elif t == b"IDAT":
            idat += c
        i += 12 + n
    raw = zlib.decompress(idat)
    bpp = {2: 3, 6: 4}[ct]
    stride = w * bpp
    rows, prev, o = [], bytearray(stride), 0
    for _ in range(h):
        f, line = raw[o], bytearray(raw[o + 1:o + 1 + stride])
        o += 1 + stride
        for x in range(stride):
            a = line[x - bpp] if x >= bpp else 0
            b, c = prev[x], (prev[x - bpp] if x >= bpp else 0)
            if f == 1:
                line[x] = (line[x] + a) & 255
            elif f == 2:
                line[x] = (line[x] + b) & 255
            elif f == 3:
                line[x] = (line[x] + (a + b) // 2) & 255
            elif f == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                line[x] = (line[x] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append([tuple(line[x * bpp:x * bpp + 3]) for x in range(w)])
        prev = line
    return rows


def blobs(mask):
    """Bounding boxes of the 8-connected black areas."""
    h, w = len(mask), len(mask[0])
    seen = [[False] * w for _ in range(h)]
    boxes = []
    for y in range(h):
        for x in range(w):
            if seen[y][x] or mask[y][x] != (0, 0, 0):
                continue
            stack, box = [(x, y)], [x, y, x + 1, y + 1]
            seen[y][x] = True
            while stack:
                cx, cy = stack.pop()
                box = [min(box[0], cx), min(box[1], cy), max(box[2], cx + 1), max(box[3], cy + 1)]
                for dx in (-1, 0, 1):
                    for dy in (-1, 0, 1):
                        nx, ny = cx + dx, cy + dy
                        if 0 <= nx < w and 0 <= ny < h and not seen[ny][nx] and mask[ny][nx] == (0, 0, 0):
                            seen[ny][nx] = True
                            stack.append((nx, ny))
            boxes.append(tuple(box))
    return boxes


def merge(rects):
    """Overlapping rects into their union until none overlap."""
    rects = [list(r) for r in rects]
    merged = True
    while merged:
        merged = False
        for i in range(len(rects)):
            for j in range(i + 1, len(rects)):
                a, b = rects[i], rects[j]
                if a[0] < b[2] and b[0] < a[2] and a[1] < b[3] and b[1] < a[3]:
                    rects[i] = [min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])]
                    del rects[j]
                    merged = True
                    break
            if merged:
                break
    return sorted((tuple(r) for r in rects), key=lambda r: (r[1], r[0]))


def main():
    census, pictures, draws = sys.argv[1], sys.argv[2], sys.argv[3:]
    cuts = collections.defaultdict(set)
    for line in open(census):
        v = list(map(int, line.split()))
        cuts[v[0]].add(tuple(v[2:6]))
    for draw in draws:
        for line in open(draw):
            line = line.strip()
            if not line.startswith("CopyMask PICT "):
                continue
            sheet = int(line.split()[2])
            # "(top, left, bottom, right)"
            top, left, bottom, right = map(int, line[line.index("(") + 1:line.index(")")].split(","))
            cuts[sheet].add((left, top, right, bottom))
    print(HEADER)
    for group, sheet, mask in GROUPS:
        rects = set(cuts[sheet])
        own = mask if mask is not None else sheet + 1
        sheet_rows = read_png(f"{pictures}/{sheet}.png")
        w, h = len(sheet_rows[0]), len(sheet_rows)
        rects |= set(blobs(read_png(f"{pictures}/{own}.png")))
        # clipped to the sheet (a cut may reach past it)
        rects = {(max(0, r[0]), max(0, r[1]), min(w, r[2]), min(h, r[3])) for r in rects}
        rects = {r for r in rects if r[2] > r[0] and r[3] > r[1]}
        print(f"\n[{group} {sheet} {mask or 0}]")
        for r in merge(rects):
            print(f"x{r[0]}-y{r[1]:<10} {r[0]:4} {r[1]:4} {r[2]:4} {r[3]:4}")


HEADER = """# Sammy the Cyclebot's frames: every picture the game cuts from its
# sprite sheets, by its place in the sheet (left top right bottom, pixels,
# right and bottom exclusive). The extract tool writes each as its own file,
# frames/GROUP/NAME.png, with its mask as alpha; a fan dataset replaces
# single files (the same path and size).
#
# A section is [GROUP SHEET MASK]: the sheet's PICT id and its mask's (0: the
# frames carry no alpha - the lock's buttons use their mask at other places).
# The robot facing left is its sheet mirrored. A cut the code makes inside a
# frame takes the same part of the frame's file.
#
# Made by re/tools/sammy_frames.py: the cuts of a long run of the game
# (levels 1-100, the ending), the original's level drawing and the opaque
# areas of each mask, merged so no two frames of a sheet overlap. Names are
# the frame's place: x LEFT - y TOP.
# Checked against the original's level drawing and the port's runs (tests
# sammy_frames_cover_the_original in quagmire-original,
# the_frames_cover_the_cuts in the frontend)."""

if __name__ == "__main__":
    main()
