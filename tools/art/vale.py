"""Big pieces for the wide Vale and its coast, each drawn whole and stood on one tile like the
buildings (`block` on the rest of the foot), seen from above at three quarters, light from the
top left, outlined in ink:

  wreck            a boat run aground on the beach, heeled over away from us: the hold open
                   with its ribs bare, the near side's planking with the red band of the
                   family's boat and the side stove in, the mast broken off, planks strewn on
                   the sand. 7x3 tiles; its anchor tile does not walk.
  mountains_wide   a massif for the edge of a map, 13x5 tiles
  mountains        the same, 9x4
  mountains_small  the same, 5x3
                   Big masses, several times a tree's height, drawn as the title's cliffs:
                   far ridges pale and bluish with light snow on the highest tops, a near
                   ridge of dark stone split by upright cracks, lit edges, moss near the top.
                   The foot stands on the bottom edge of the tile row, across the whole
                   width, with no ink along it, and grass falls over its last 3 to 8 pixels
                   in uneven tufts, so the stone stands on its cells rather than above them.
                   They overlap when set side by side.
                   Each comes in three variants (v0 v1 v2), the same light and different
                   ridges, picked by place.
  hill             a grassy rounded hill on one cell, in three variants; only its block of
                   terrain.sprite is written from here.

Standard library only."""
import math

from buildings import ink, put, speck
from common import bayer, fbm, grid, sprite_text

OUT = 'assets/sprites/tiles/vale.sprite'


# ---- the wreck --------------------------------------------------------------------------------

WRW, WRH = 112, 96


def wreck():
    g = grid(WRW, WRH)
    sx, sy, bx, by = 10, 80, 104, 24                              # stern in the sand, bow up on the beach
    L = math.hypot(bx - sx, by - sy)
    ux, uy = (bx - sx) / L, (by - sy) / L                         # along the keel
    nx, ny = -uy, ux                                              # across it, toward us

    def beam(t):
        if t < 0 or t > 1:
            return 0
        if t > 0.55:
            return 22 * (1 - ((t - 0.55) / 0.45) ** 1.5)          # narrowing to the bow
        return 22 * (1 - ((0.55 - t) / 0.55) ** 2 * 0.4)          # a broad stern

    ribs = [0.08 + 0.065 * k for k in range(14)]
    rib = lambda t: any(abs(t - r) < 0.009 for r in ribs)
    hole = lambda t, k: 0.24 < t < 0.74 and k > 0.34 + 0.2 * speck(int(t * 60), 0, 41) and \
        k < 0.98 - 0.1 * speck(int(t * 50), 1, 42)                 # the side stove in, its edge torn
    for y in range(WRH):
        for x in range(WRW):
            px, py = x + 0.5 - sx, y + 0.5 - sy
            t = (px * ux + py * uy) / L
            s = px * nx + py * ny
            b = beam(t)
            if b <= 0 or abs(s) > b:
                continue
            k = s / b                                             # -1 far gunwale .. 1 the near keel side
            if k < -0.86 and 0.5 < t < 0.62:
                continue                                          # a stretch of the far gunwale gone
            if k < 0.15:                                          # the hold, open to the sky
                c = 'K' if (x + y) % 3 else 'u'
                if rib(t):
                    c = 'n' if k < -0.3 else 'U'                  # a rib, bare
                if k < -0.86:
                    c = 'U'                                       # the far gunwale, its inside
            elif k < 0.3:
                c = 'n' if k < 0.2 else 'R' if k < 0.26 else 'r'  # the near gunwale and its red band
            else:                                                 # the near side's planking
                band = int((k - 0.3) / 0.7 * 7)
                c = 'U' if band % 2 else 'n'
                if (x * 3 + y) % 13 == 0:
                    c = 'u'
                if k > 0.88:
                    c = 'u'                                       # the keel side, in shade
                if hole(t, k):
                    c = 'U' if rib(t) else 'K' if (x + y) % 4 else 'u'   # stove in: dark, the ribs across
            g[y][x] = c
    for t0 in (0.3, 0.38, 0.47, 0.56, 0.66):                      # planks snapped, sticking out of the hole
        k0 = 0.5 + 0.3 * speck(int(t0 * 100), 2, 43)
        x0 = sx + ux * t0 * L + nx * k0 * beam(t0)
        y0 = sy + uy * t0 * L + ny * k0 * beam(t0)
        for i in range(7):
            put(g, x0 + i * 0.9, y0 + i * 0.5, 'n'); put(g, x0 + i * 0.9, y0 + i * 0.5 + 1, 'u')
    mx, my = sx + ux * 0.45 * L, sy + uy * 0.45 * L               # the mast, snapped, leaning out
    for i in range(34):
        cx, cy = mx - i * 0.55, my - i * 0.85
        for d in range(-2, 2):
            put(g, cx + d, cy, 'n' if d < 0 else 'U' if d == 0 else 'u')
    for d in range(-2, 3):                                        # its splintered top
        put(g, mx - 34 * 0.55 + d, my - 34 * 0.85 - (d % 2) * 2 - 1, 'n')
    for i in range(40):                                           # a rope from it to the bow
        f = i / 39
        put(g, (mx - 30 * 0.55) * (1 - f) + (bx - 6) * f, (my - 30 * 0.85) * (1 - f) + (by + 4) * f + math.sin(f * math.pi) * 6, 'u')
    for (x0, y0, n_, dy) in ((60, 90, 26, 0.1), (84, 84, 14, -0.2), (36, 92, 12, 0.05)):   # wreckage on the sand
        for i in range(n_):
            put(g, x0 + i, y0 + i * dy, 'n'); put(g, x0 + i, y0 + i * dy + 1, 'U'); put(g, x0 + i, y0 + i * dy + 2, 'u')
    return ink(g, 'K')


# ---- the mountains ----------------------------------------------------------------------------

def ridge_line(w, peaks, base, seed, rough):
    """The top of a ridge across w columns: the lowest of the peaks' slopes, each a broad
    shoulder (half widths larger than the height), broken by noise at three scales. Returns the
    heights and, per column, which side of its peak the column is on (-1 west, 1 east)."""
    tops, sides = [], []
    for x in range(w):
        best, side = base, 1
        for (cx, top, hw, he) in peaks:
            half = hw if x < cx else he
            y = top + min(1.0, abs(x - cx) / half) ** 0.95 * (base - top)
            if y < best:
                best, side = y, (-1 if x < cx else 1)
        best += ((speck(x // 2, 0, seed) - 0.5) * 1.5 + (speck(x // 5, 1, seed) - 0.5) * 3 +
                 (speck(x // 11, 2, seed) - 0.5) * 4) * rough
        edge = min(x, w - 1 - x)                                  # down to the foot at the sprite's sides,
        fall = base - edge * 5 + math.sin(edge * 0.45 + seed) * 2.5 + \
            (speck(x // 3, 5, seed) - 0.5) * 4                    # so no ridge is cut off there, and the
        best = max(best, fall)                                    # shoulder it ends in is rough, not straight
        if x < w // 2 and best >= fall - 0.5:
            side = -1                                             # that falling end faces west, lit
        tops.append(best); sides.append(side)
    return tops, sides


def mountains(w, h, far, near, seed):
    """A massif w x h, drawn as the title's cliffs are: dark stone in two or three tones split by
    upright cracks, its upper edges lit, moss in the hollows near the top. Far ridges (peaks as
    (x, top, west half width, east half width)) are pale and bluish behind, with light snow on
    the highest tops only; the near ridge is the dark stone. The light falls on the west side
    of every slope. The foot (foot_line) is the bottom row, with no ink along it and grass in
    tufts over its last pixels (grass_foot)."""
    rock = fbm(128, seed, ((16, .45), (8, .35), (4, .2)))
    g = grid(w, h)
    base = h - 1
    ftop, fside = ridge_line(w, far, base, seed, 1.2)
    ntop, nside = ridge_line(w, near, base, seed + 1, 1.6)
    floor_ = foot_line(w, base)
    snowline = min(ftop) + (base - min(ftop)) * 0.12
    for x in range(w):
        crack_w = speck(x // 2, 4, seed) > 0.95                   # now and then a crack down the far face
        for y in range(max(0, int(ftop[x])), floor_[x] + 1):
            lit_ = fside[x] < 0
            v = rock(x, y)
            c = ('5' if v > 0.72 else 'V' if v > 0.36 else 'l') if lit_ else ('l' if v > 0.62 else 'm')
            if crack_w and ftop[x] + 6 < y < ftop[x] + 30:
                c = 'm'
            if y < ftop[x] + 1.5:
                c = '5' if lit_ else 'V'                          # its crest catching the light
            if y < snowline + (speck(x // 3, 3, seed) - 0.5) * 5 and y < ftop[x] + 7:
                c = 'W' if lit_ else '5'                          # a little snow on the highest
            g[y][x] = c
    cracks = [(x0, speck(x0, 7, seed)) for x0 in range(2, w - 2) if speck(x0, 6, seed) > 0.9]
    for x in range(w):                                            # the near ridge: dark stone, cracked
        for y in range(max(0, int(ntop[x])), floor_[x] + 1):
            lit_ = nside[x] < 0
            depth = y - ntop[x]
            v = rock(x + 41, y)
            if lit_:
                c = '4' if depth < 3 or v > 0.72 else '3' if v > 0.4 else '2'
            else:
                c = '2' if depth < 2 or v > 0.75 else '1' if v > 0.35 else 'm'
            for (cx0, k) in cracks:                               # a crack: a run down part of the face
                start = ntop[min(w - 1, cx0)] + 4 + k * 20
                if abs(x - (cx0 + (y - start) * 0.15)) < 0.8 and start < y < start + 14 + k * 30:
                    c = 'm' if lit_ else 'K'
                elif lit_ and abs(x - 1 - (cx0 + (y - start) * 0.15)) < 0.8 and start < y < start + 14 + k * 30:
                    c = '4'                                       # its lit lip
            if depth < 6 and speck(x // 2, y, seed + 7) > 0.8 and lit_:
                c = 'g' if speck(x, y, seed + 8) > 0.5 else 'G'   # moss in a hollow near the top
            g[y][x] = c
    return grass_foot(ink(g, 'K'), floor_, seed)


def wave(x, step, seed, k):
    """Value noise along x: a speck every `step` columns, eased between them."""
    i, t = divmod(x / step, 1)
    a, b = speck(int(i), k, seed), speck(int(i) + 1, k, seed)
    t = t * t * (3 - 2 * t)
    return a + (b - a) * t


def foot_line(w, base):
    """The bottom of the rock per column: the sprite's last row, the bottom edge of the cells it
    stands on, so no mountain floats over its foot. The grass over it (grass_foot) breaks the
    line."""
    return [base] * w


def grass_foot(g, floor_, seed, low=3):
    """Where the rock meets the ground: no ink along the foot, and grass grows up over its
    last pixels in tufts of uneven height, lit on the left of each blade, so the stone stands in
    the meadow rather than on a drawn line. The tufts are `low` to `low` + 5 pixels high."""
    h, w = len(g), len(g[0])
    top = min(floor_) - 1
    for y in range(max(0, top), h):                               # the ink along the foot goes
        for x in range(w):
            if g[y][x] == 'K' and y > floor_[x] - 1 and not (x in (0, w - 1)):
                below_rock = y > floor_[x]
                side = any(0 <= x + d < w and y <= floor_[x + d] for d in (-1, 1))
                if below_rock or not side or y > min(floor_[max(0, x - 1)], floor_[min(w - 1, x + 1)]) - 3:
                    g[y][x] = '.'
    for x in range(w):
        if g[floor_[x]][x] in '.K':
            continue
        t = low + int(wave(x, 2.6, seed, 12) * 4 + speck(x, 13, seed) * 2)   # low..low+5 pixels of grass
        for y in range(floor_[x] - t + 1, floor_[x] + 1):
            if 0 <= y < h and g[y][x] not in '.K':
                g[y][x] = 'I' if speck(x, y, seed + 14) > 0.45 else 'i'
        if t >= 3 and speck(x, 15, seed) > 0.6 and floor_[x] + 1 < h:
            g[floor_[x] + 1][x] = 'I'                             # a blade a pixel past the stone
    return g


# Three variants of each size, the same light, different ridges: the engine picks one by
# place, so a chain made of the same id never repeats its skyline. Far ridges, then the near.
RANGES = {
    'mountains_wide': (208, 144, [
        ([(60, 6, 100, 96), (150, 22, 90, 96)], [(40, 70, 70, 74), (120, 60, 80, 76), (190, 80, 56, 60)]),
        ([(40, 16, 84, 88), (130, 2, 104, 100), (200, 40, 70, 70)], [(80, 66, 76, 80), (170, 74, 64, 70)]),
        ([(100, 8, 110, 116)], [(30, 76, 60, 64), (110, 62, 74, 76), (180, 72, 60, 70)])]),
    'mountains': (144, 112, [
        ([(66, 6, 80, 84)], [(34, 56, 54, 58), (112, 62, 52, 54)]),
        ([(44, 18, 66, 70), (110, 8, 70, 76)], [(74, 58, 64, 68)]),
        ([(84, 4, 90, 90)], [(28, 62, 48, 52), (98, 54, 56, 62)])]),
    'mountains_small': (80, 72, [
        ([(40, 6, 48, 50)], [(24, 38, 34, 38), (62, 42, 32, 34)]),
        ([(50, 10, 44, 48)], [(30, 36, 38, 40)]),
        ([(30, 8, 44, 50)], [(56, 38, 34, 38)])]),
}


# ---- the hills ----------------------------------------------------------------------------------

TERRAIN = 'assets/sprites/tiles/terrain.sprite'
HILL_W, HILL_H = 16, 20
HILLS = [(4, 0.0, 51), (3, -1.5, 52), (6, 1.5, 53)]              # (crest row, lean of the crest, seed)


def hill(top, lean, seed):
    """A grassy rounded hill on one cell: a dome as wide as the cell at its foot, crest near row
    `top` and leaning by `lean` pixels, lit from the top left, a dark rim on its right and a
    light one on its left, and grass in tufts over the foot (grass_foot), with no ink there and
    the meadow showing between the blades on the last two rows. It
    is taller than the cell, so in a run of hills each one overlaps the foot of the one behind."""
    w, h = HILL_W, HILL_H
    g = grid(w, h)
    mid = w / 2 + lean
    crest = []
    for x in range(w):
        nx = (x + .5 - mid) / (mid if x + .5 < mid else w - mid)          # -1..1, each side its own half
        y = h - (h - top) * math.sqrt(max(0.0, 1 - min(1.0, nx * nx)))
        crest.append((nx, int(round(y + (speck(x // 2, 0, seed) - .5) * 1.4))))
    for x, (nx, y0) in enumerate(crest):
        for y in range(max(0, y0), h):
            light = -0.6 * nx + 0.55 * (1 - 2 * (y - top) / (h - top)) + (speck(x, y, seed + 1) - .5) * 0.3
            g[y][x] = 'H' if light > 0.55 else 'h' if light > 0.05 else 'G' if light > -0.45 else 'g'
        if 0 < y0 <= h - 1:
            g[y0 - 1][x] = 'K' if nx > 0.15 else 'g'                       # the rim over the crest
    g = grass_foot(g, [h - 1] * w, seed, low=1)
    for y in (h - 2, h - 1):                                       # the blades part over the meadow
        for x in range(w):
            if g[y][x] in 'Ii' and speck(x, y, seed + 20) < (0.3 if y == h - 2 else 0.45):
                g[y][x] = '.'
    return g


def sprites():
    out = [(OUT, sprite_text('wreck', WRW, WRH, [('base', wreck())],
                             'A boat run aground, heeled over, ribs bare, mast broken: 7x3 tiles, stood on the\n'
                             'middle of its front row (from tools/art/vale.py).'))]
    notes = {'mountains_wide': 'A massif for the edge of a map, 13x5 tiles: far ridges, a near one of dark stone. Variants v0\n'
                               'v1 v2, picked by place.',
             'mountains': 'The same, 9x4 tiles.', 'mountains_small': 'The same, 5x3 tiles.'}
    for k, (name, (w, h, sets)) in enumerate(RANGES.items()):
        frames = [(f'v{i}', mountains(w, h, far, near, 3 + k * 10 + i)) for i, (far, near) in enumerate(sets)]
        out.append((OUT, sprite_text(name, w, h, frames, notes[name])))
    out.append((TERRAIN, sprite_text('hill', HILL_W, HILL_H, [(f'v{i}', hill(*v)) for i, v in enumerate(HILLS)],
                                     'A grassy rounded hill on one cell, its foot on the bottom edge: variants v0 v1 v2,\n'
                                     'picked by place (from tools/art/vale.py).')))
    return out
