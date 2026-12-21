"""Big pieces for the wide Vale and its coast, each drawn whole and stood on one tile like the
buildings (`block` on the rest of the foot), seen from above at three quarters, light from the
top left, outlined in ink:

  wreck            a boat run aground on the beach, heeled over away from us: the hold open
                   with its ribs bare, the near side's planking with the red band of the
                   family's boat and a stretch of it gone, the mast broken off, its top lying
                   in the sand, the stern half buried. 7x3 tiles; its anchor tile does not walk.
  mountains_wide   a chain of peaks for the edge of a map, 7x3 tiles
  mountains        the same, 5x3
  mountains_small  the same, 3x2
                   Rock lit on the west faces and in shade on the east, a little snow on the
                   tops, the foot going green so it sits in a meadow or a wood. They overlap
                   when set side by side. Each comes in three variants (v0 v1 v2), the same
                   light and different summits, picked by place.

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
    for y in range(64, WRH):                                      # sand blown over the stern
        for x in range(0, 50):
            a = math.atan2(y - 84, x - 18)
            rim = 1 + (speck(int(a * 4) + 9, 0, 21) - 0.5) * 0.5  # an uneven drift
            d = ((x - 18) / 22) ** 2 + ((y - 84) / 10) ** 2
            if d < rim and not (d > rim * 0.8 and bayer(x, y) > 0.5):
                lit_ = (x - 18) * 0.3 + (y - 84) < -2
                c = 'E'
                if lit_ and bayer(x, y) < 0.5:
                    c = 'f'
                elif not lit_ and d > rim * 0.45 and bayer(x, y) < 0.6:
                    c = 'e'
                g[y][x] = c
    return ink(g, 'K')


# ---- the mountains ----------------------------------------------------------------------------

def mountains(w, h, peaks, seed):
    """A chain of peaks w x h: peaks are (x, top, west half width, east half width). The ridge
    at a column is the lowest of the peaks' slopes there, broken by noise at three scales so no
    edge runs straight; the side of the peak that makes it gives the light. Gullies run down
    from the ridge with snow in their heads, and the foot is a row of tree crowns."""
    rock = fbm(128, seed, ((16, .5), (8, .3), (4, .2)))
    g = grid(w, h)
    foot = h - 14
    ridge_at, side_at, peak_at = [], [], []
    for x in range(w):
        best, side, pk = h, 0, None
        for (cx, top, hw, he) in peaks:
            half = hw if x < cx else he
            ridge = top + (abs(x - cx) / half) ** 0.9 * (foot - top)
            if ridge < best:
                best, side, pk = ridge, (-1 if x < cx else 1), (cx, top, hw, he)
        best += (speck(x // 2, 0, seed) - 0.5) * 2 + (speck(x // 5, 1, seed) - 0.5) * 5 + \
            (speck(x // 11, 2, seed) - 0.5) * 7
        ridge_at.append(best); side_at.append(side); peak_at.append(pk)
    gullies = [(x0, speck(x0, 3, seed)) for x0 in range(3, w - 3, 7) if speck(x0, 4, seed) > 0.35]
    for x in range(w):
        side, (cx, top, hw, he) = side_at[x], peak_at[x]
        for y in range(max(0, int(ridge_at[x])), h):
            v = rock(x, y)
            snowline = top + (foot - top) * 0.3 + (speck(x // 3, 5, seed) - 0.5) * 8
            gully = any(abs(x - (gx + (y - ridge_at[min(w - 1, max(0, gx))]) * (0.35 if gx < cx else -0.35)
                              + math.sin(y * 0.3 + k * 6) * 1.5)) < 0.9 for gx, k in gullies)
            if side < 0:
                c = '5' if v > 0.66 else '4' if v > 0.4 else '3'
            else:
                c = '3' if v > 0.7 else '2' if v > 0.38 else '1'
            if gully:
                c = '2' if side < 0 else '1'
            if y < snowline or (gully and y < snowline + 10):
                c = 'W' if side < 0 and v > 0.35 else '5' if side < 0 or v > 0.5 else '4'
            if y > foot + 5 and y < h - 7:
                c = 'i'                                           # the wood behind the crowns
            elif y >= h - 7:
                c = '.'
            if y >= h - 2 and speck(x, y, seed + 9) > 0.4:
                c = '.'
            g[y][x] = c
    r = __import__('random').Random(seed)                         # the foot: a row of tree crowns
    x = -4
    while x < w + 4:
        rx, ry = r.uniform(5, 8), r.uniform(4, 6)
        cy = h - ry - 1 - r.uniform(0, 5)                         # crowns at different heights, round below
        for y in range(int(cy - ry) - 1, h):
            for xx in range(int(x - rx) - 1, int(x + rx) + 2):
                if 0 <= xx < w and 0 <= y < h:
                    d = ((xx - x) / rx) ** 2 + ((y - cy) / ry) ** 2
                    if d <= 1:
                        lit_ = (xx - x) + (y - cy) < -2
                        g[y][xx] = 'j' if lit_ and d < 0.6 else 'I' if d < 0.85 or y > cy else 'i'
        x += r.uniform(6, 10)
    return ink(g, 'K')


# Three variants of each size, the same light, different summits: the engine picks one by
# place, so a chain made of the same id never repeats its skyline.
RANGES = {
    'mountains_wide': (112, 136, [
        [(18, 30, 22, 30), (36, 56, 10, 12), (52, 4, 32, 40), (70, 46, 10, 10), (86, 18, 26, 30), (104, 50, 14, 18)],
        [(14, 20, 20, 24), (40, 44, 12, 10), (62, 10, 28, 34), (92, 30, 22, 26), (106, 58, 10, 10)],
        [(24, 8, 26, 30), (48, 50, 10, 12), (72, 24, 22, 26), (98, 14, 24, 28)]]),
    'mountains': (80, 112, [
        [(26, 6, 26, 34), (10, 44, 10, 10), (44, 40, 8, 10), (60, 26, 20, 26)],
        [(20, 24, 18, 22), (48, 8, 26, 30), (72, 42, 10, 10)],
        [(34, 14, 30, 30), (64, 38, 14, 16), (10, 48, 8, 8)]]),
    'mountains_small': (48, 72, [
        [(20, 8, 18, 24), (8, 32, 8, 8), (38, 26, 12, 16)],
        [(28, 14, 20, 20), (10, 32, 10, 10)],
        [(18, 22, 16, 18), (36, 10, 14, 20)]]),
}


def sprites():
    out = [(OUT, sprite_text('wreck', WRW, WRH, [('base', wreck())],
                             'A boat run aground, heeled over, ribs bare, mast broken: 7x3 tiles, stood on the\n'
                             'middle of its front row (from tools/art/vale.py).'))]
    notes = {'mountains_wide': 'A chain of peaks for the edge of a map, 7x3 tiles; the foot goes green. Variants v0\n'
                               'v1 v2, picked by place.',
             'mountains': 'The same, 5x3 tiles.', 'mountains_small': 'The same, 3x2 tiles: foothills in front.'}
    for k, (name, (w, h, sets)) in enumerate(RANGES.items()):
        frames = [(f'v{i}', mountains(w, h, peaks, 3 + k * 10 + i)) for i, peaks in enumerate(sets)]
        out.append((OUT, sprite_text(name, w, h, frames, notes[name])))
    return out
