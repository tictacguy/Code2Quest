"""Big pieces for the wide Vale and its coast, each drawn whole and stood on one tile like the
buildings (`block` on the rest of the foot), seen from above at three quarters, light from the
top left, outlined in ink:

  wreck            a boat run aground on the beach, heeled over away from us: the hold open
                   with its ribs bare, the near side's planking with the red band of the
                   family's boat and the side stove in, the mast broken off, planks strewn on
                   the sand. 7x3 tiles; its anchor tile does not walk.
  mountains_wide   a massif for the edge of a map, 7x3 tiles
  mountains        the same, 5x3
  mountains_small  the same, 3x2
                   Broad masses, wider than they are high, in three depths: far ridges pale
                   and bluish with snow on the highest tops only, a near ridge of darker stone
                   with crags, and at the foot rounded hills and rocks. Lit on the west side of
                   every slope. They overlap when set side by side. Each comes in three
                   variants (v0 v1 v2), the same light and different ridges, picked by place.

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
            y = top + min(1.0, abs(x - cx) / half) ** 1.4 * (base - top)
            if y < best:
                best, side = y, (-1 if x < cx else 1)
        best += ((speck(x // 2, 0, seed) - 0.5) * 1.5 + (speck(x // 5, 1, seed) - 0.5) * 3 +
                 (speck(x // 11, 2, seed) - 0.5) * 4) * rough
        edge = min(x, w - 1 - x)                                  # down to the foot at the sprite's sides,
        fall = base - edge ** 0.9 * 1.9 + math.sin(edge * 0.45 + seed) * 2.5 + \
            (speck(x // 3, 5, seed) - 0.5) * 4                    # so no ridge is cut off there, and the
        best = max(best, fall)                                    # shoulder it ends in is rough, not straight
        if x < w // 2 and best >= fall - 0.5:
            side = -1                                             # that falling end faces west, lit
        tops.append(best); sides.append(side)
    return tops, sides


def mountains(w, h, far, near, seed):
    """A massif w x h in three depths. Far ridges (peaks as (x, top, west half width, east half
    width)) are pale and bluish, with snow on their highest tops only; the near ridge is darker
    stone with crags and strata; at the foot, rounded hills and rocks. The light falls on the
    west side of every slope, the east side is in shade."""
    rock = fbm(128, seed, ((16, .5), (8, .3), (4, .2)))
    g = grid(w, h)
    foot = h - 16
    ftop, fside = ridge_line(w, far, foot, seed, 1.0)
    snowline = min(ftop) + (foot - min(ftop)) * 0.22
    for x in range(w):                                            # the far ridges: pale, bluish
        for y in range(max(0, int(ftop[x])), foot):
            v = rock(x, y)
            lit_ = fside[x] < 0
            c = ('5' if v > 0.7 else 'V' if v > 0.35 else 'l') if lit_ else ('V' if v > 0.75 else 'l')
            if y < snowline + (speck(x // 3, 3, seed) - 0.5) * 6 and y < ftop[x] + 9:
                c = 'W' if lit_ else '5'
            g[y][x] = c
    ntop, nside = ridge_line(w, near, foot + 4, seed + 1, 1.4)
    for x in range(w):                                            # the near ridge: dark stone, crags
        for y in range(max(0, int(ntop[x])), foot + 4):
            v = rock(x + 37, y)
            lit_ = nside[x] < 0
            c = ('4' if v > 0.68 else '3' if v > 0.36 else '2') if lit_ else ('2' if v > 0.62 else '1')
            if (y + x // 7) % 9 == 0 and speck(x // 4, y // 9, seed + 2) > 0.45:
                c = '2' if lit_ else 'K'                          # a stratum, a crack
            if y < ntop[x] + 1.5:
                c = '4' if lit_ else '2'                          # the crest catching the light
            g[y][x] = c
    r = __import__('random').Random(seed)                         # the foot: rounded hills and rocks
    x = -6
    while x < w + 6:
        rx, ry = r.uniform(8, 13), r.uniform(5, 8)
        cy = h - ry * 0.6 - r.uniform(0, 4)
        for y in range(int(cy - ry) - 1, h):
            for xx in range(int(x - rx) - 1, int(x + rx) + 2):
                if 0 <= xx < w and 0 <= y < h:
                    d = ((xx - x) / rx) ** 2 + ((y - cy) / ry) ** 2
                    if d <= 1:
                        lit_ = (xx - x) + (y - cy) * 0.7 < -1
                        g[y][xx] = 'H' if lit_ and d < 0.5 else 'h' if lit_ or d < 0.45 else 'G'
        if r.random() < 0.5:                                      # a rock among them
            bx, by = x + r.uniform(-6, 6), cy - ry * 0.4
            for y in range(int(by - 3), int(by + 3)):
                for xx in range(int(bx - 4), int(bx + 4)):
                    if 0 <= xx < w and 0 <= y < h and ((xx - bx) / 4) ** 2 + ((y - by) / 3) ** 2 <= 1:
                        g[y][xx] = '4' if xx < bx and y < by else '3' if xx < bx + 1 else '2'
        x += r.uniform(9, 15)
    return ink(g, 'K')


# Three variants of each size, the same light, different ridges: the engine picks one by
# place, so a chain made of the same id never repeats its skyline. Far ridges, then the near.
RANGES = {
    'mountains_wide': (112, 112, [
        ([(30, 10, 40, 44), (84, 22, 36, 40)], [(16, 52, 26, 30), (60, 44, 34, 30), (100, 58, 22, 26)]),
        ([(22, 18, 34, 38), (70, 6, 44, 46), (108, 30, 30, 30)], [(36, 50, 30, 34), (86, 56, 26, 28)]),
        ([(46, 12, 46, 50), (100, 30, 30, 34)], [(12, 56, 22, 26), (52, 48, 30, 30), (92, 54, 26, 30)])]),
    'mountains': (80, 96, [
        ([(36, 10, 36, 40)], [(18, 46, 22, 26), (62, 50, 22, 24)]),
        ([(24, 18, 28, 30), (62, 12, 30, 34)], [(40, 48, 28, 30)]),
        ([(48, 8, 40, 40)], [(14, 50, 20, 22), (54, 46, 24, 28)])]),
    'mountains_small': (48, 56, [
        ([(24, 12, 26, 28)], [(14, 32, 16, 20), (38, 34, 16, 18)]),
        ([(30, 16, 24, 26)], [(18, 30, 20, 22)]),
        ([(18, 14, 24, 28)], [(34, 30, 18, 20)])]),
}


def sprites():
    out = [(OUT, sprite_text('wreck', WRW, WRH, [('base', wreck())],
                             'A boat run aground, heeled over, ribs bare, mast broken: 7x3 tiles, stood on the\n'
                             'middle of its front row (from tools/art/vale.py).'))]
    notes = {'mountains_wide': 'A massif for the edge of a map, 7x3 tiles: far ridges, a near one, hills at the foot. Variants v0\n'
                               'v1 v2, picked by place.',
             'mountains': 'The same, 5x3 tiles.', 'mountains_small': 'The same, 3x2 tiles.'}
    for k, (name, (w, h, sets)) in enumerate(RANGES.items()):
        frames = [(f'v{i}', mountains(w, h, far, near, 3 + k * 10 + i)) for i, (far, near) in enumerate(sets)]
        out.append((OUT, sprite_text(name, w, h, frames, notes[name])))
    return out
