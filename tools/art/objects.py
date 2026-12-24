"""Summer structures, objects, trees and animals."""
import math
import random

import walkers
import walls
from common import bayer, grid, sprite_text, stamp, sway


# ---------- roofs: 9 frames, tl t tr / l c r / bl b br ----------
def roof_tex(kind):
    """(lit, mid, dark, tex(x, y)) of a roof covering: clay, thatch, grey slate, fish-scale slate
    or wooden shingles."""
    if kind == 'clay':   # barrel tiles in staggered courses
        lit, mid, dark = 'q', 'N', 'M'

        def tex(x, y):
            row = y % 4
            col = (x + (2 if (y // 4) % 2 else 0)) % 4
            if row == 3:
                return dark if col != 1 else mid
            if col == 0:
                return dark
            if col == 1:
                return lit
            return mid if not (row == 0 and col == 2) else lit
    elif kind == 'thatch':   # bundled straw: courses with a shaded lip, grooves between straws
        lit, mid, dark = 'Z', 'X', 'z'

        def tex(x, y):
            row, course = y % 4, y // 4
            h = (x * 7 + course * 11 + (x * x) % 5) % 6
            if row == 3:
                return dark if h < 4 else mid
            if row == 0:
                return lit if h < 3 else mid
            return dark if h == 5 else (lit if h == 0 and row == 1 else mid)
    elif kind == 'grey':     # grey slates, staggered, a joint and a lit corner on each
        lit, mid, dark = '4', '3', '2'

        def tex(x, y):
            row = y % 4
            col = (x + (2 if (y // 4) % 2 else 0)) % 4
            pale = (x // 4 * 5 + y // 4 * 3) % 7 == 0
            if row == 3 or col == 0:
                return dark
            if row == 0 and col == 1:
                return '5' if pale else lit
            return lit if pale else mid
    elif kind == 'shingle':  # split oak shingles, staggered, a dark gap under each course
        lit, mid, dark = 'n', 'U', 'u'

        def tex(x, y):
            row = y % 4
            col = (x + (3 if (y // 4) % 2 else 0)) % 5
            if row == 3 or col == 0:
                return dark
            return lit if row == 0 and col in (1, 2) else mid
    else:                # fish-scale slate
        lit, mid, dark = 'd', 'V', 'Q'

        def tex(x, y):
            row = y % 4
            col = (x + (2 if (y // 4) % 2 else 0)) % 4
            if row == 0:
                return lit if col in (1, 2) else mid
            if row == 3:
                return dark if col in (0, 3) else 'Q' if col == 2 else mid
            if row == 2:
                return dark if col == 3 else mid
            return mid
    return lit, mid, dark, tex


def roof(kind):
    lit, mid, dark, tex = roof_tex(kind)
    frames = []
    for vr, vn in ((0, 't'), (1, 'c'), (2, 'b')):
        for hc, hn in ((0, 'l'), (1, 'c'), (2, 'r')):
            g = grid(16, 16)
            for y in range(16):
                for x in range(16):
                    c = tex(x, y)
                    # ridge cap along the top
                    if vr == 0:
                        if y == 0:
                            c = 'm'
                        elif y == 1:
                            c = lit
                        elif y == 2:
                            c = mid if x % 3 else lit
                        elif y == 3:
                            c = dark
                        elif y == 4:
                            c = 'm' if kind in ('clay', 'thatch') else dark
                    # eave: tile ends, a lip, and the dark underside
                    if vr == 2:
                        if y == 12:
                            c = lit if (x + 1) % 4 else mid
                        elif y == 13:
                            c = mid if x % 4 else dark
                        elif y == 14:
                            c = 'm'
                        elif y == 15:
                            c = 'm'
                    # verge boards on the sides (thatch rolls over the gable instead)
                    if kind == 'thatch' and hc != 1:
                        edge = x if hc == 0 else 15 - x
                        if edge == 0 or (vr == 2 and y >= 14):
                            c = 'm'
                        elif edge == 1:
                            c = dark if hc == 2 else mid
                        elif edge == 2 and hc == 2:
                            c = dark if (x + y) % 2 else c
                    elif hc == 0:
                        if x == 0:
                            c = 'm'
                        elif x == 1:
                            c = 'n' if vr != 2 or y < 14 else 'm'
                        elif x == 2:
                            c = 'U' if vr != 2 or y < 14 else 'm'
                    elif hc == 2:
                        if x == 15:
                            c = 'm'
                        elif x == 14:
                            c = 'u' if vr != 2 or y < 14 else 'm'
                        elif x == 13:
                            c = 'U' if vr != 2 or y < 14 else 'm'
                        elif x in (11, 12) and c in (mid, lit) and (x + y) % 2:
                            c = dark   # the right side falls into shade
                    g[y][x] = c
            name = {'t': {'l': 'tl', 'c': 't', 'r': 'tr'},
                    'c': {'l': 'l', 'c': 'c', 'r': 'r'},
                    'b': {'l': 'bl', 'c': 'b', 'r': 'br'}}[vn][hn]
            frames.append((name, g))
    order = ['tl', 't', 'tr', 'l', 'c', 'r', 'bl', 'b', 'br']
    frames.sort(key=lambda f: order.index(f[0]))
    return frames


# ---------- whitewashed wall ----------
def wall():
    out = []
    r = random.Random(4)
    spots = [(r.randrange(16), r.randrange(4, 11)) for _ in range(5)]
    for part in 'lcr':
        g = grid(16, 16)
        for y in range(16):
            for x in range(16):
                if y == 0:
                    c = 'l'                      # eave shadow
                elif y == 1:
                    c = 'x' if bayer(x, y) < .75 else 'l'
                elif y == 2:
                    c = 'x' if bayer(x, y) < .5 else 'w'
                elif y < 12:
                    c = 'w'
                elif y == 12:
                    c = 'x'
                else:                            # rounded stone footing
                    sx = (x + (3 if y == 14 else 0)) % 6
                    c = '4' if y == 13 and sx in (1, 2, 3) else '3' if sx else 'l'
                    if y == 15:
                        c = 'l' if sx in (0, 5) else '2'
                g[y][x] = c
        for (sx, sy) in spots:
            g[sy][sx] = 'x'
        if part == 'l':
            for y in range(16):
                g[y][0] = 'm'
                if 1 <= y < 12:
                    g[y][1] = 'n'
                    g[y][2] = 'U'
        if part == 'r':
            for y in range(16):
                g[y][15] = 'm'
                if 1 <= y < 12:
                    g[y][14] = 'u'
                    g[y][13] = 'U'
                    g[y][12] = 'x' if y % 2 else 'w'
        out.append((part, g))
    return out


def wall_wood():
    """The whitewashed wall and, for a room, its timber top seen from above."""
    face = wall()
    return face + walls.room(walls.WOOD, face[1][1])


def window():
    rows = [
        "................",
        "....mmmmmmmm....",
        "mmmmUnnnnnnUmmmm",
        "mdVmnLLYLLYnmVQm",
        "mVVmnLLYLYYnmVQm",
        "mdVmnYYUYYOnmVQm",
        "mVVmnUUUUUUnmVQm",
        "mdVmnLYUYYOnmVQm",
        "mVVmnYYUYOOnmVQm",
        "mdVmnUUUUUUnmVQm",
        "mmmmnnnnnnnnmmmm",
        "..mqNjqIqNjqNm..",
        ".mjIqNIjNqjINIm.",
        ".mUnnnnnnnnnnUm.",
        "..mmmmmmmmmmmm..",
        "................",
    ]
    return [('base', [list(r) for r in rows])]


def door():
    """A door for a person of 16x18: 12x20 with its frame, teal planks like the shutters, two
    iron bands and a brass handle, on a stone step. Anchored at the bottom of the wall tile, it
    rises 8 pixels into the wall row above."""
    plank, band = '.mUdVVQVVQVVQUm.', '.mU3222222222Um.'
    rows = ['................'] * 2 + [
        '.mmmmmmmmmmmmmm.',
        '.mnnnnnnnnnnnnm.',
        '.mUUUUUUUUUUUUm.',
        '.mUmmmmmmmmmmUm.',
        plank, plank, band, plank, plank, plank, plank, plank,
        '.mUdVVQVVQVYQUm.',
        plank, band, plank, plank, plank,
        '.mUQQQQQQQQQQUm.',
        '.m444444444444m.',
        'm45555555555554m',
        'm33333333333333m',
    ]
    return [('base', [list(r) for r in rows])]


def chimney():
    rows = ["................"] * 3 + [
        "...mmmmmmmmmm...",
        "...mqqqqqqqNm...",
        "...mNNNNNNNMm...",
        "...mmmmmmmmmm...",
        "....mwwwwwxm....",
        "....mwwwwwxm....",
        "....mwwxwwxm....",
        "....mwwwwwxm....",
        "....mwwwwxxm....",
        "....mwxwwwxm....",
        "....mwwwwwxm....",
        "....mwwwwwxm....",
        "....mwwwxwxm....",
        "....mwwwwwxm....",
        "....mwwwwwxm....",
        "....mxwwwwxm....",
        "....mwwwwwxm....",
        "....mwwwwxxm....",
        "...mmxxxxxxmm...",
        "...mllllllllm...",
        "...mmmmmmmmmm...",
    ]
    return [('base', [list(r) for r in rows])]


# ---------- lantern post: a hanging paper lantern ----------
def lamp():
    rows = [
        "................",
        "................",
        "....mmmmmmmm....",
        "...mqqqqqqNNm...",
        "..mMMMMMMMMMMm..",
        "......mUm.......",
        "......mUmmmmmm..",
        "......mUnnnnUm..",
        "......mUmmmmmm..",
        "......mUm...m...",
        "......mUm..mum..",
        "......mUm.mOLOm.",
        "......mUm.mLLYm.",
        "......mUmmOLWLYm",
        "......mUmmYLLLOm",
        "......mUmmOLLYOm",
        "......mUmmOYYOOm",
        "......mUm.mOOOm.",
        "......mUm..mum..",
        "......mUm...mO..",
        "......mUm.......",
        "......mUm.......",
        "......mnm.......",
        "......mUm.......",
        "......mUm.......",
        "......mUm.......",
        "......mUm.......",
        "......mnm.......",
        ".....mnUUm......",
        "....m33332m.....",
        "....mllllll.....",
        "................",
    ]
    rows = [r.ljust(16, '.')[:16] for r in rows]
    return [('base', [list(r) for r in rows])]


# ---------- trees: round puffs, cool violet shade ----------
# The crown is drawn on the canopy keys (7 8 9 0), so biomes and the night can colour
# trees apart from the grass.
ROUND = [(16, 17, 11), (8, 20, 7), (24, 20, 7), (11, 12, 7), (21, 12, 7), (16, 9, 6),
         (10, 25, 6), (22, 25, 6), (16, 25, 7)]


# Trees stand about three heads above the hero: the crowns below are laid out on the old 32x40
# grid and drawn again at TREE_S, every pixel shaded and dithered at its own size.
TREE_S = 1.6


def tree(seed, fruit=None, count=9, puffs=ROUND, shade=0.0, blossoms=True, wind=(15, 6), s=TREE_S):
    """A tree in the wind (see leafy): wind is the rows (bend, tip) on the 32x40 grid for its
    frames (common.sway)."""
    g = leafy(seed, fruit, count, puffs, shade, blossoms, s)
    return sway(g, round(wind[0] * s), round(wind[1] * s), key='m')


def leafy(seed, fruit=None, count=9, puffs=ROUND, shade=0.0, blossoms=True, s=TREE_S, foot=None, lift=0):
    """A leafy tree at rest, before its outline. fruit: the two keys of each fruit, lit side first, or None. puffs: the crown as
    (x, y, radius) circles on the 32x40 grid, back to front, drawn s times larger about the foot
    of the trunk, with a few small puffs on the rim so a big crown is not a handful of smooth
    balls. shade darkens the whole crown a little. foot(g, cx, s) draws the trunk under the crown
    in place of the plain one; lift says how many rows of the grid the crown sits higher than a
    plain tree's, so its violet underside and its fruit follow it up."""
    W, H = 2 * round(18 * s) + 2, round(40 * s)    # room for the rim; tall() trims the sides
    r = random.Random(seed)
    g = grid(W, H)
    cx0 = W / 2
    P = [(cx0 + (x - 16) * s, H - (40 - y) * s, rad * s) for x, y, rad in puffs]
    for _ in range(int(6 * (s - 1))):                  # small puffs on the rim
        x, y, rad = r.choice(P)
        a = r.uniform(0, 2 * math.pi)
        P.append((x + math.cos(a) * rad * .8, y + math.sin(a) * rad * .7 - 1, rad * r.uniform(.3, .45)))
    P.sort(key=lambda q: q[1])
    if foot:
        foot(g, cx0, s)
    else:
        trunk(g, cx0, H - 10 * s, round(4 * s), s)
    owner = {}
    for i, (cx, cy, rad) in enumerate(P):
        for y in range(max(0, int(cy - rad - 1)), min(H, int(cy + rad + 2))):
            for x in range(max(0, int(cx - rad - 1)), min(W, int(cx + rad + 2))):
                dx, dy = x - cx + .5, y - cy + .5
                d = math.hypot(dx, dy)
                if d <= rad:
                    owner[(x, y)] = (i, dx / rad, dy / rad, d / rad)
    for (x, y), (i, nx, ny, d) in owner.items():
        light = -nx * .55 - ny * .8           # light from the top left
        v = light + (bayer(x, y) - .5) * .35 - shade
        if d > .86 and ny > .1:
            c = '7'                            # lower rim of each puff
        elif v > .45:
            c = '0'
        elif v > .05:
            c = '9'
        elif v > -.4:
            c = '8'
        else:
            c = '7'
        g[y][x] = c
    # canopy underside goes violet: shade on the bottom puffs
    wave = r.uniform(0, math.tau)
    for (x, y), (i, nx, ny, d) in owner.items():
        edge = H - (13 + lift) * s + 1.6 * s * math.sin(x * .42 + wave)       # a wavy edge, not a ruled line
        if y > edge - 2 and ny > .2 and g[y][x] in '78' and (y > edge or bayer(x, y) < (y - edge + 2) / 3):
            g[y][x] = 'l' if bayer(x, y) < .6 else '7'
    top = H - (11 + lift) * s                  # fruit and blossoms hang above the underside
    if fruit:
        for _ in range(round(count * s * s)):
            pts = list(owner.items())
            (x, y), (i, nx, ny, d) = r.choice(pts)
            if d < .8 and 0 < x < W - 2 and y < top:
                g[y][x] = fruit[0]
                g[y][x + 1] = fruit[1]
                if y + 1 < H:
                    g[y + 1][x] = 'Y'
    elif blossoms:
        for _ in range(round(6 * s * s)):     # little white blossoms
            (x, y), (i, nx, ny, d) = r.choice(list(owner.items()))
            if d < .8 and y < top:
                g[y][x] = 'W'
    return g


def trunk(g, cx, top, tw, s):
    """A trunk tw wide from row `top` to the foot, lit on its left, that flares in its last rows
    and parts into three roots on the ground."""
    H = len(g)
    flare = max(2, round(3 * s))
    for y in range(int(top), H):
        k = y - (H - flare)                   # rows into the flare, the last is the roots
        w = tw + (2 * round(k * 3 * s / flare) if k >= 0 else 0)
        x0 = round(cx - w / 2)
        for x in range(x0, x0 + w):
            u = (x - x0) / max(1, w - 1)
            if y == H - 1 and w > tw + 3 and abs(u - .5) > .12 and (abs(u - .25) < .07 or abs(u - .75) < .07):
                continue                      # the ground between the roots
            g[y][x] = 'n' if u < .2 else ('u' if u > .7 else 'U')


# tree_b's crown: the same size as ROUND, its lobes heaped to one side and a shoulder on the other.
LOPSIDED = [(15, 18, 11), (6, 22, 6), (25, 18, 7), (9, 11, 7), (20, 9, 7), (26, 25, 5),
            (12, 26, 6), (21, 26, 6), (14, 6, 5)]


# Two more crowns so a wood is not one tree repeated: a tall narrow one and a broad low one.
TALL = [(16, 22, 8), (11, 27, 5), (21, 27, 5), (12, 16, 6), (20, 16, 6), (16, 12, 7), (16, 7, 5),
        (16, 28, 7)]
BROAD = [(16, 21, 10), (5, 23, 6), (27, 23, 6), (9, 17, 7), (23, 17, 7), (16, 15, 7),
         (4, 27, 4), (28, 27, 4), (10, 27, 6), (22, 27, 6), (16, 28, 7)]


# Firs, as (top, foot, half width) for each tier on the old 24x40 grid, top tier first.
FIR = [(2, 10, 4), (9, 17, 6), (16, 24, 8), (23, 31, 10), (30, 36, 11)]       # pine_c: five tiers
FIR_BROAD = [(2, 13, 5), (11, 20, 9), (19, 27, 10.5), (26, 34, 11.5)]         # pine_a: four broad tiers
FIR_SLENDER = [(2, 10, 3.5), (8, 15, 5), (13, 20, 6), (18, 25, 7),            # pine_b: six slender tiers
               (23, 30, 8), (28, 35, 9)]


def pine(seed, tiers=FIR, foot=36, wind=(18, 9), s=TREE_S):
    """A fir, its tiers of boughs (FIR) drawn s times larger: each tier is lit on its upper left
    and darker toward the right, the tier above throws a band of shade on the one below, the skirt
    of each is scalloped into bough tips. The trunk shows from row `foot` of the 24x40 grid down."""
    W, H = 2 * round(14 * s) + 2, round(40 * s)
    g = grid(W, H)
    r = random.Random(seed)
    cx = W / 2
    T = [(top * s, ft * s, hw * s) for top, ft, hw in tiers]
    trunk(g, cx, foot * s - 2, round(3 * s), s * .6)
    for k in range(len(T) - 1, -1, -1):              # bottom first: each tier hangs over the next
        top, ft, hw = T[k]
        droop = 1.5 * s                               # the boughs hang lower toward their tips
        for y in range(int(top), int(ft + droop) + 1):
            t = min(1, (y - top) / (ft - top))
            half = 0.8 + (hw - 0.8) * max(0, t) ** 0.9
            for x in range(W):
                u = (x + 0.5 - cx) / half
                if abs(u) > 1:
                    continue
                tips = 1.2 * s * abs(math.sin(abs(u) * hw * .55 + k))   # the bough tips along the hem
                if y > ft + droop * u * u - tips:      # the skirt, curved and scalloped
                    continue
                v = -u * 0.7 - t * 0.6 + 0.25 + (bayer(x, y) - 0.5) * 0.12
                g[y][x] = 'H' if v > 0.45 else 'h' if v > 0.1 else 'G' if v > -0.35 else 'g'
        if k > 0:                                     # shade cast by the tier above
            pfoot = int(T[k - 1][1])
            for y in range(pfoot + 1, min(H, pfoot + 1 + round(2 * s))):
                for x in range(W):
                    if g[y][x] in 'Hh':
                        g[y][x] = 'G'
                    elif g[y][x] == 'G' and bayer(x, y) < 0.5:
                        g[y][x] = 'g'
    return sway(g, round(wind[0] * s), round(wind[1] * s), key='K')


def tall(name, frames, note=None):
    """sprite_text for a tree, its size read from its frames once the empty columns are trimmed
    off both sides alike (so the trunk stays in the middle), one left clear for the wind."""
    W = len(frames[0][1][0])
    used = [x for _, g in frames for row in g for x, c in enumerate(row) if c != '.']
    k = min(min(used), W - 1 - max(used)) - 1
    assert k >= 0, name                                 # nothing may touch a side of the canvas
    frames = [(f, [row[k:W - k] for row in g]) for f, g in frames]
    g = frames[0][1]
    assert all(c == '.' for c in g[0]), name                   # nor its top
    return sprite_text(name, len(g[0]), len(g), frames, note)


def fx_leaf():
    """A leaf carried off by the wind, 4x4, for the engine to draw as a particle, turning over
    as it goes: f0 face up and lit on its upper left, f1 turning, f2 edge on, f3 its darker
    underside. Inked on the lower right only, as a whole outline would leave no leaf at this
    size. A shade lighter than the crown (0 and 9) with its lit edge in L, so it shows against
    the grass and the trees it falls past."""
    shapes = [
        ["..L.", ".L0m", "L09m", ".mm."],
        ["...L", "..0m", ".09m", ".m.."],
        ["....", "..L0", ".9m.", "m..."],
        ["....", ".89.", "m889", ".mm."],
    ]
    return [(f'f{i}', [list(r) for r in rows]) for i, rows in enumerate(shapes)]

def canopy():
    """A dense wood seen from above, 128x128: crowns that touch, each lit on its upper left with
    a dark rim at its foot, dark shade in the gaps. It wraps, so a wood of any size has no seams."""
    S = 128
    r = random.Random(41)
    puffs = []
    tries = 0
    while len(puffs) < 110 and tries < 8000:
        tries += 1
        x, y, rad = r.uniform(0, S), r.uniform(0, S), r.choice([9, 10, 11, 12, 13])
        if all(math.hypot(min(abs(x - a), S - abs(x - a)), min(abs(y - b), S - abs(y - b))) > (rad + c) * 0.6
               for a, b, c in puffs):
            puffs.append((x, y, rad))
    puffs.sort(key=lambda p: p[1])                        # back to front: lower crowns overlap
    g = grid(S, S, 'l')
    owner = {}
    for i, (cx, cy, rad) in enumerate(puffs):
        for yy in range(int(cy - rad) - 1, int(cy + rad) + 2):
            for xx in range(int(cx - rad) - 1, int(cx + rad) + 2):
                dx, dy = xx + .5 - cx, yy + .5 - cy
                d = math.hypot(dx, dy) / rad
                if d <= 1:
                    owner[(xx % S, yy % S)] = (dx / rad, dy / rad, d)
    for y in range(S):
        for x in range(S):
            if (x, y) not in owner:
                g[y][x] = 'g' if bayer(x, y) < 0.7 else 'l'      # deep shade between crowns
                continue
            nx, ny, d = owner[(x, y)]
            v = -nx * .55 - ny * .8 + (bayer(x, y) - .5) * .35
            if d > .88 and ny > .05:
                c = 'm' if d > .95 else '7'
            elif v > .5:
                c = '0'
            elif v > .1:
                c = '9'
            elif v > -.4:
                c = '8'
            else:
                c = '7'
            g[y][x] = c
    return g


# ---------- animals, two frames each ----------
# Bodies use base keys (cream, stone, red, flame, ember, gold, tan), not the scenery
# materials, so a biome that recolours roofs or plaster leaves the hens alone. Only the
# lines (m, l) follow the biome, as on every tile.
HEN0 = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "........mm......",
    ".......mRRm.....",
    "......mWWWm.....",
    "......mWmWYm....",
    ".mm...mWWWYYm...",
    "mW4m..mWWWm.....",
    "mWW4mmWWW4m.....",
    ".mWWWWWWW4m.....",
    ".m4WWWWW44m.....",
    "..m444444m......",
    "....mY.mY.......",
]
HEN1 = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".mm.............",
    "mW4m............",
    "mWW4mmmmmm......",
    ".mWWWWWWWWmm....",
    ".m4WWWWWWWRRm...",
    "..m4444WWmWmYm..",
    "....m44mmWWmYYm.",
    "....mY.mY.mm....",
]
CAT0 = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "..mm.mm.........",
    ".mnOmnOm........",
    ".mOOOOOmmmmmm...",
    ".mmOmOOOnOnOOm..",
    ".mOOOOOnOnOOOnm.",
    "..mnnOOOOOOOnnm.",
    "...mmmmmmmmmmm..",
]
CAT1 = [r for r in CAT0]
CAT1 = CAT1[:13] + [".mOOOOOnOnOOOnmm", "..mnnOOOOOOOnnmn", "...mmmmmmmmmmmm."]
CRAB0 = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...mm......mm...",
    "..mOom....moOm..",
    "..mom.mmmm.mom..",
    "...mmmOOOOmmm...",
    "....momoomom....",
    "...momoooomom...",
    "...m.mmmmmm.m...",
]
CRAB1 = CRAB0[:9] + [
    "................",
    "..mm........mm..",
    ".mOom.mmmm.moOm.",
    "..mmmmOOOOmmmm..",
    "....momoomom....",
    "...momoooomom...",
    "....m.mmmm.m....",
]
GULL0 = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "........mmm.....",
    ".......mWWWm....",
    ".......mWmWYYm..",
    "...mmmmmWWWmm...",
    "..mllll4WWWm....",
    ".mll44WWWW4m....",
    "..mmllWWW4m.....",
    "....mmm44m......",
    ".......mYm......",
    "......mYYm......",
]
GULL1 = GULL0[:6] + [
    "................",
    "........mmm.....",
    ".......mWWWm....",
    "...mmmmmWmWYYm..",
    "..mllll4WWWmm...",
    ".mll44WWWW4m....",
    "..mmllWWW4m.....",
    "....mmm44m......",
    ".......mYm......",
    "......mYYm......",
]


# ---------- Vale animals: a dog, a crow, butterflies, a fish that jumps ----------
E = '................'

DOG0 = [E] * 4 + [
    "................",
    "..mm............",
    ".mUnm...........",
    "mnnmnnm.........",
    "unnnnSm.....mm..",
    ".mmSSnmmmmmmnUm.",
    "...mSSnnnnnnnUm.",
    "...mSnnnnnnnUm..",
    "...mnnUUUUnnUm..",
    "...mnmnm.mnmnm..",
    "...mnmnm.mnmnm..",
    "...mmmmm.mmmmm..",
]
# tail wag: the tip swings down
DOG1 = DOG0[:8] + [
    "unnnnSm.........",
    ".mmSSnmmmmmmnmm.",
    "...mSSnnnnnnnUUm",
] + DOG0[11:]
# head up, ear pricked, mouth open (panting)
DOG2 = DOG0[:5] + [
    ".mm.............",
    "mUnm............",
    "mnmnnm..........",
    "unnnnm......mm..",
    "mrmSSnmmmmmmnUm.",
] + DOG0[10:]
# scratching: a back leg up at the ear
DOG3 = DOG0[:12] + [
    "...mnnUUUUnnnUm.",
    "...mnmnm.mnmmUm.",
    "...mnmnm.mnm.mm.",
    "...mmmmm.mmm....",
]
DOG_SLEEP = [E] * 10 + [
    "....mmmmmmmmm...",
    ".mmmnnnnnnnnnUm.",
    "mUnnmnnnnnnnnUm.",
    "mmnnnnnnnnnnUUm.",
    "unnSSmmnnnnnnUm.",
    ".mmmmmmmmmmmmmm.",
]

CROW0 = [E] * 6 + [
    ".....mmm........",
    "....m1111m......",
    "..mm14111m......",
    ".m33m11111mm....",
    "..mmm111111lmm..",
    "....m1111111llm.",
    ".....m11111llm..",
    "......mm1mmmmm..",
    ".......m2m......",
    "......m22m......",
]
# pecking: the head down at the ground
CROW1 = [E] * 9 + [
    "......mmmmmm....",
    ".....m1111111mm.",
    "...mm11111111llm",
    ".mm14m1111111lm.",
    "m33mmmm1111mmm..",
    ".m....m2m.......",
    "......m22m......",
]
# looking back over the shoulder
CROW2 = [E] * 6 + [
    ".....mmm........",
    "....m1111m......",
    "....m11141mm....",
    "....m1111m33m...",
] + CROW0[10:]
# a hop: the whole bird a pixel up, feet tucked
CROW3 = CROW0[1:14] + [
    ".......mmm......",
    "................",
    "................",
]
CROW_SLEEP = [E] * 10 + [
    ".....mmmmm......",
    "....m11111mm....",
    "...m1111111llm..",
    "....m11111llmm..",
    ".....mm1mmmm....",
    "......m22m......",
]

def flutter(spots):
    """Two butterflies over a flower patch, one lemon and one cream: (x, y, wings open, keys)."""
    g = [list(E) for _ in range(16)]
    for (x, y, open_, c, d) in spots:
        wing = [c + c + 'm' + c + c, '.' + d + 'm' + d + '.'] if open_ else ['.' + c + '.' + c + '.', '..m..']
        for j, row in enumerate(wing):
            for i, ch in enumerate(row):
                if ch != '.':
                    g[y + j][x + i] = ch
    return [''.join(r) for r in g]


FLY0 = flutter([(2, 5, True, 'L', 'Y'), (9, 8, False, 'W', '5')])
FLY1 = flutter([(2, 4, False, 'L', 'Y'), (9, 9, True, 'W', '5')])
FLY2 = flutter([(3, 6, True, 'L', 'Y'), (8, 7, True, 'W', '5')])
FLY3 = flutter([(3, 5, False, 'L', 'Y'), (8, 8, False, 'W', '5')])
NOFLY = [E] * 16

# a fish that jumps out of the water now and then
RIPPLE = [E] * 11 + ["................", "......CC........", ".....C..C.......", "......CC........", "................"]
FISH_UP = [E] * 7 + [
    "......m.........",
    ".....m5m........",
    ".....m4m........",
    "....m545m.......",
    ".....m4m........",
    "....mmcmm.......",
    "....C.C.C.......",
    ".....CCC........",
    "................",
]
FISH_TOP = [E] * 6 + [
    "................",
    "........mmm.....",
    "......mm5W5m....",
    "...mmm44455m....",
    "..m4mmmm44m.....",
    "...m....mm......",
    "................",
    "................",
    "......C.........",
    "................",
]
FISH_DOWN = [E] * 8 + [
    "........mm......",
    "........m5m.....",
    ".......m454m....",
    "........m4m.....",
    ".........mcm....",
    "......CC.CCC.C..",
    ".......CCCCC....",
    "................",
]
SPLASH = [E] * 10 + [
    "..C.......C.....",
    "....C...C.......",
    ".....CCC........",
    "....C...C.......",
    "................",
    "................",
]


def anim(*frames, night=()):
    """Day frames f0 f1 f2 ..., then night frames n0 n1 ... (asleep, from dusk to dawn)."""
    out = [(f'f{i}', [list(r) for r in f]) for i, f in enumerate(frames)]
    return out + [(f'n{i}', [list(r) for r in f]) for i, f in enumerate(night)]


def breathe(rows, widest):
    """An animal asleep breathing in: everything above row `widest` rises a pixel."""
    return rows[1:widest + 1] + [rows[widest]] + rows[widest + 1:]


def shift(rows, dx):
    """The same pose a pixel to the side (a crab's sidestep)."""
    if dx > 0:
        return ['.' * dx + r[:-dx] for r in rows]
    return [r[-dx:] + '.' * -dx for r in rows]


# ---------- more poses: a hen looking up and scratching, a cat blinking and twitching an ear, a
# gull flapping and calling; hens, cats and gulls asleep at night ----------
CRAB_SLEEP = ["................"] * 11 + [                # the crab dug into the sand for the night:
    "................",                                    # the eyes drawn in, claws folded, a heap
    "....m.mmmm.m....",                                    # of sand over its back
    "...mOmOOOOmOm...",
    "..eEmoooooomEe..",
    ".eEEEEeEEEEEEEe.",
]
CRAB_SLEEP2 = CRAB_SLEEP[:12] + [                          # an eye peeps out
    "....mmmmmm.m....",
    "...mOmOOOOmOm...",
    "..eEmoooooomEe..",
    ".eEEEEeEEEEEEEe.",
]
CRAB_SLEEP2 = CRAB_SLEEP2[:11] + ["......m........."] + CRAB_SLEEP2[12:]
HEN2 = HEN0[:4] + HEN0[5:10] + HEN0[9:]               # the neck stretched, head up
HEN3 = HEN0[:15] + ["..mYm..mY......."]               # a foot scratching back
HEN_SLEEP = ["................"] * 10 + [
    ".mm......mm.....",
    "mW4m...mmRRm....",
    "mWW4mmmWWWWWm...",
    ".mWWWWWWWWmWYm..",
    ".m4WWWWWW44WYm..",
    "..mm44444444mm..",
]
CAT2 = CAT0[:12] + [".mnOnOOOnOnOOm.."] + CAT0[13:]   # a blink
CAT3 = CAT0[:9] + ["..mm............", ".mnOmmmm........"] + CAT0[11:]   # an ear flicks back
CAT_SLEEP = CAT0[:12] + [".mnOnOOOnOnOOm..", CAT0[13], "..mnnOOOOOOOnnmm", "...mmmmmmmmmmmnm"]   # eyes shut, tail curled round
CRAB2 = shift(CRAB0, 1)
CRAB3 = shift(CRAB0, -1)
GULL2 = GULL0[:6] + [
    "..m.....mmm.....",
    ".mlm...mWWWm....",
    ".mllm..mWmWYYm..",
    "..mllmmmWWWmm...",
    "...ml44WWWWm....",
    "....m4WWWW4m....",
    "...mmmWWW4m.....",
] + GULL0[13:]                                        # wings up
GULL3 = GULL0[:8] + [".......mWmWYYYm.", "...mmmmmWWWmmYm."] + GULL0[10:]   # calling
GULL_SLEEP = ["................"] * 10 + [
    "...mmmmmmm......",
    "..mllll4WWm.....",
    ".mll44WWWWWm....",
    "..mmllWWWmWm....",
    "....mm44mmm.....",
    "......mYYm......",
]



# ---------- washing line, flapping ----------
def washing():
    base = [
        "m..............................m",
        "Un............................Un",
        "Unmm.......................mm.Un",
        "Un..mmmmm..............mmmm...Un",
        "Un.......mmmmmmmmmmmmmm.......Un",
    ]
    frames = []
    for f in range(2):
        g = grid(32, 24)
        for y in range(24):
            if y >= 1:
                g[y][0] = 'U'
                g[y][1] = 'n'
                g[y][30] = 'U'
                g[y][31] = 'n'
        g[0][0] = g[0][1] = g[0][30] = g[0][31] = 'm'
        # line sags
        line = {}
        for x in range(2, 30):
            yy = 2 + round(3 * math.sin(math.pi * (x - 2) / 28))
            line[x] = yy
            g[yy][x] = 'm'
        # cloths: (x0, width, height, colours)
        cloths = [(5, 6, 8, 'wwx'), (13, 5, 6, 'dVQ'), (20, 6, 9, 'qNM')]
        for (x0, w, h, (c1, c2, c3)) in cloths:
            top = max(line[x] for x in range(x0, x0 + w)) + 1
            sway = 1 if f else 0
            for y in range(top, top + h):
                k = (y - top) * sway // 4
                for x in range(x0 + k, x0 + w + k):
                    if x == x0 + k or x == x0 + w + k - 1:
                        g[y][x] = c3
                    else:
                        g[y][x] = c2 if (x - x0 - k) == w - 2 else c1
            for x in range(x0 + (h - 1) * sway // 4, x0 + w + (h - 1) * sway // 4):
                g[top + h][x] = 'm'
            g[top][x0] = g[top][x0 + w - 1] = 'm'   # pegs
        for y in range(22, 24):
            for x in (0, 1, 30, 31):
                g[y][x] = 'm' if y == 23 else g[y][x]
        frames.append((f'f{f}', g))
    return frames


# ---------- a small rowboat pulled up on the sand ----------
def boat():
    """A rowing boat two cells long, its hull filling both cells end to end so it sits on the grid:
    drawn whole at 32x12, then cut into the halves boat_l and boat_r."""
    rows = [
        "................................",
        "................................",
        "................................",
        "mm............................mm",
        "mqNmmmmmmmmmmmmmmmmmmmmmmmmmmNqm",
        "mNqqqqqqqqqqqqqqqqqqqqqqqqqqqqNm",
        "mmNnnnnnnnnUnnnnnnnnnnUnnnnnNNmm",
        ".mMNUUUUUUUUUUUUUUUUUUUUUUUUNMm.",
        ".mMNNNNNNNNNNNNNNNNNNNNNNNNNNMm.",
        "..mMMMMMMMMMMMMMMMMMMMMMMMMMMm..",
        "..mmmmmmmmmmmmmmmmmmmmmmmmmmmm..",
        "................................",
    ]
    return [list(r) for r in rows]


def halves(frames):
    """Cut 32-wide frames into a west and an east half, one sprite for each cell."""
    left = [(n, [r[:16] for r in g]) for n, g in frames]
    right = [(n, [r[16:] for r in g]) for n, g in frames]
    return left, right


STONE = ['1', '2', '3', '4', '5']


def statue():
    """The scribe on Thornwick's square, 32x48, two tiles wide: a hooded scribe holding an open
    book over a stepped plinth with a worn plaque, a sprig of barley at its feet. Returned as the
    left and right halves, one sprite per tile."""
    from shapes import layered

    def box(s, x0, y0, x1, y1, face, top, side):
        s.poly([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], None, flat=face)
        s.line(x0, y0, x1 - 1, y0, top)
        s.line(x1 - 1, y0 + 1, x1 - 1, y1 - 1, side)

    def plinth(s):
        box(s, 1, 44, 31, 48, '3', '5', '2')                                  # bottom step
        box(s, 5, 37, 27, 44, '3', '5', '2')                                  # the block
        s.poly([(10, 39), (22, 39), (22, 42), (10, 42)], None, flat='2')     # the worn plaque
        s.line(11, 40, 20, 40, '1')

    def robe(s):
        s.poly([(10, 14), (22, 14), (25, 37), (7, 37)], ['2', '3', '4', '5'], bias=-.1)
        for x0, x1 in ((11, 10), (14, 13.5), (18, 18.5), (21, 22)):
            s.line(x0, 28, x1, 36, '2')                                     # folds below the book

    def hood(s):
        s.poly([(16, 0.5), (21, 6), (11, 6)], ['2', '3', '4'], bias=.2)       # the point of the hood
        s.ellipse(16, 8.5, 5.5, 5.5, ['2', '3', '4', '5'], bias=.05)
        s.ellipse(16, 10, 2.8, 3.2, ['1', '1', '1'])                        # the dark under the hood

    def sleeves(s):
        s.poly([(9, 15), (13, 15), (12, 24), (7, 24)], ['2', '3', '4'], bias=.1)
        s.poly([(19, 15), (23, 15), (25, 24), (20, 24)], ['2', '3', '4'], bias=-.1)

    def book(s):
        s.poly([(6, 20), (16, 22), (26, 20), (26, 27), (16, 29), (6, 27)], None, flat='2')   # covers
        s.poly([(7, 20.5), (15.5, 22.4), (15.5, 27.6), (7, 26)], None, flat='W')            # lit page
        s.poly([(16.5, 22.4), (25, 20.5), (25, 26), (16.5, 27.6)], None, flat='5')          # far page
        for y in (23, 24.8):
            s.line(9, y, 13.5, y + 1, '4')                                  # lines of writing
            s.line(18.5, y + 1, 23, y, '4')

    def barley(s):
        s.line(27, 36, 28.5, 32, 'y')
        s.rows(28, 30, ['L', 'Y', 'Y'])

    g = layered(32, 48, [plinth, robe, hood, sleeves, book, barley], ink='m').g
    return [('base', [r[:16] for r in g])], [('base', [r[16:] for r in g])]


def flowerpot():
    rows = [
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....m...m......",
        "....mqm.mNm.m...",
        "...mjNmmqmmqNm..",
        "..mIjmJIjImjm...",
        "...mIjIjIjIm....",
        "....mmmmmmmm....",
        "....mqNNNNMm....",
        "....mNNNNNMm....",
        ".....mNNNMm.....",
        ".....mMMMMm.....",
        "......mmmm......",
    ]
    return [('base', [list(r) for r in rows])]


STRUCTURES = 'assets/sprites/tiles/structures.sprite'
TOWN = 'assets/sprites/tiles/town.sprite'
TERRAIN = 'assets/sprites/tiles/terrain.sprite'
ANIMALS = 'assets/sprites/tiles/animals.sprite'
FX = 'assets/sprites/fx/fx.sprite'


def sprites():
    return [
        (STRUCTURES, sprite_text('roof_red', 16, 16, roof('clay'), 'Clay roof: frames tl t tr / l c r / bl b br. Ridge on top, eave at the bottom.')),
        (STRUCTURES, sprite_text('roof_blue', 16, 16, roof('slate'), 'Slate roof, fish scales: frames tl t tr / l c r / bl b br.')),
        (STRUCTURES, sprite_text('wall_wood', 16, 16, wall_wood(), 'Whitewashed wall under the eave on a stone footing: the face l c r, then the frames of a room (tools/art/walls.py).')),
        (STRUCTURES, sprite_text('window', 16, 16, window())),
        (STRUCTURES, sprite_text('door', 16, 24, door(), 'Door: 12x20 with its frame, a little taller than a person; it rises into the wall row above.')),
        (STRUCTURES, sprite_text('chimney', 16, 24, chimney())),
        (TOWN, sprite_text('lamp', 16, 32, lamp(), 'lantern post: a paper lantern on a wooden arm')),
        (TERRAIN, tall('tree_a', tree(1), 'round summer trees with violet shade')),
        (TERRAIN, tall('tree_b', tree(2, ('L', 'Y'), puffs=LOPSIDED))),
        (TERRAIN, tall('tree_d', tree(5, puffs=TALL, shade=.1, blossoms=False, wind=(16, 6)),
                              'a tall narrow crown, for woods that are not one tree repeated')),
        (TERRAIN, tall('tree_e', tree(6, puffs=BROAD, shade=.15, blossoms=False, wind=(14, 10)),
                              'a broad low crown')),
        (TERRAIN, tall('pine_c', pine(7), 'a fir of five tiers, drooping at the tips')),
        (TERRAIN, tall('pine_a', pine(1, FIR_BROAD, 35, (18, 10)), 'conifer, four broad tiers')),
        (TERRAIN, tall('pine_b', pine(2, FIR_SLENDER, 36, (19, 8)), 'conifer, slender, six tiers')),
        (TERRAIN, sprite_text('canopy', 128, 128, [('base', canopy())],
                              'a dense wood from above: crowns that touch, one 128x128 texture')),
        (FX, sprite_text('fx_leaf', 4, 4, fx_leaf(), 'A leaf blown off a tree, 4x4, turning over: f0 f1 f2 f3 (tools/art/objects.py).')),
        (TERRAIN, tall('tree_apple', tree(3, ('o', 'R'), 16),
                              'an apple tree for the orchards, the same crown hung with red apples')),
        (ANIMALS, sprite_text('hen', 16, 16, anim(HEN0, HEN1, HEN2, HEN3, night=(HEN_SLEEP, breathe(HEN_SLEEP, 12))) + walkers.frames('hen'), 'island animals: day poses f0 f1 ..., asleep at night n0 n1 (their [anim] tables). Those that\n'
                              'move also walk (walk_down_0 .. walk_right_1, the crab only left and right), react (react_0 ..\n'
                              'react_2) and, the gull and the crow, fly (fly_0 fly_1): from walkers.py')),
        (ANIMALS, sprite_text('cat', 16, 16, anim(CAT0, CAT1, CAT2, CAT3, night=(CAT_SLEEP, breathe(CAT_SLEEP, 13))) + walkers.frames('cat'))),
        (ANIMALS, sprite_text('crab', 16, 16, anim(CRAB0, CRAB1, CRAB2, CRAB3, night=(CRAB_SLEEP, CRAB_SLEEP2)) + walkers.frames('crab'))),
        (ANIMALS, sprite_text('gull', 16, 16, anim(GULL0, GULL1, GULL2, GULL3, night=(GULL_SLEEP, breathe(GULL_SLEEP, 12))) + walkers.frames('gull'))),
        (ANIMALS, sprite_text('dog', 16, 16, anim(DOG0, DOG1, DOG2, DOG3, night=(DOG_SLEEP, breathe(DOG_SLEEP, 13))) + walkers.frames('dog'),
                              'vale animals: a dog (f1 wags, f2 pants, f3 scratches), a crow (f1 pecks, f2 looks back,\n'
                              'f3 hops), butterflies (gone at night), a fish that leaps from the water (f0 a ripple).')),
        (ANIMALS, sprite_text('crow', 16, 16, anim(CROW0, CROW1, CROW2, CROW3, night=(CROW_SLEEP, breathe(CROW_SLEEP, 12))) + walkers.frames('crow'))),
        (ANIMALS, sprite_text('butterflies', 16, 16, anim(FLY0, FLY1, FLY2, FLY3, night=(NOFLY,)))),
        (ANIMALS, sprite_text('fish', 16, 16, anim(RIPPLE, FISH_UP, FISH_TOP, FISH_DOWN, SPLASH))),
        (TOWN, sprite_text('washing_l', 16, 24, halves(washing())[0],
                           'washing line between two posts, two cells wide: the west half, its post on the outer edge')),
        (TOWN, sprite_text('washing_r', 16, 24, halves(washing())[1])),
        (TOWN, sprite_text('boat_l', 16, 12, halves([('base', boat())])[0],
                           'a rowing boat two cells long, the hull filling both cells: the west half')),
        (TOWN, sprite_text('boat_r', 16, 12, halves([('base', boat())])[1])),
        (TOWN, sprite_text('flowerpot', 16, 16, flowerpot())),
        (TOWN, sprite_text('statue_l', 16, 48, statue()[0],
                           "The scribe on Thornwick's square, 32x48 over two tiles: statue_l on the left tile, statue_r on the right.")),
        (TOWN, sprite_text('statue_r', 16, 48, statue()[1])),
    ]
