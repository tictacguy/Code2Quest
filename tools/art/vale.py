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
                   when set side by side.

Standard library only."""
import math

from buildings import ink, put, speck
from common import bayer, fbm, grid, sprite_text

OUT = 'assets/sprites/tiles/vale.sprite'


# ---- the wreck --------------------------------------------------------------------------------

WRW, WRH = 112, 80


def wreck():
    g = grid(WRW, WRH)
    sx, sy, bx, by = 14, 60, 102, 34                              # stern and bow, on the sand
    L = math.hypot(bx - sx, by - sy)
    ux, uy = (bx - sx) / L, (by - sy) / L                         # along the keel
    nx, ny = -uy, ux                                              # across it, toward us (south)

    def beam(t):
        if t < 0 or t > 1:
            return 0
        if t > 0.5:
            return 15 * (1 - ((t - 0.5) / 0.5) ** 1.6)            # narrowing to the bow
        return 15 * (1 - ((0.5 - t) / 0.5) ** 2 * 0.45)           # a broad stern

    ribs = [0.12 + 0.075 * k for k in range(11)]
    for y in range(WRH):
        for x in range(WRW):
            px, py = x + 0.5 - sx, y + 0.5 - sy
            t = (px * ux + py * uy) / L
            s = px * nx + py * ny
            b = beam(t)
            if b <= 0 or abs(s) > b:
                continue
            k = s / b                                             # -1 far gunwale .. 1 the near keel side
            if k < 0.2:                                           # the hold, open to the sky
                c = 'u' if k < -0.75 else 'K' if (x + y) % 3 else 'u'
                if any(abs(t - r) < 0.011 for r in ribs):
                    c = 'n' if k < -0.3 else 'U'                  # a rib, bare
                if k < -0.85:
                    c = 'U'                                       # the far gunwale, its inside
            elif k < 0.34:
                c = 'n' if k < 0.25 else 'R'                      # the near gunwale, the red band
                if k >= 0.3:
                    c = 'r'
            else:                                                 # the near side's planking
                band = int((k - 0.34) / 0.66 * 6)
                c = 'U' if band % 2 else 'n'
                if (x + y) % 11 == 0:
                    c = 'u'
                if 0.42 < t < 0.6 and band in (1, 2, 3):          # planks gone: the ribs inside show
                    c = 'U' if any(abs(t - r) < 0.011 for r in ribs) else 'K'
                if k > 0.88:
                    c = 'u'                                       # the keel side, in shade
            g[y][x] = c
    # the mast, broken off; its top lies in the sand
    for i in range(30):
        cx, cy = 54 - i * 0.28, 40 - i
        for d in range(-2, 2):
            put(g, cx + d, cy, 'n' if d < -0 else 'U' if d == 0 else 'u')
    for d in range(-2, 2):                                        # the splintered top
        put(g, 54 - 29 * 0.28 + d, 40 - 30 - (d % 2) * 2, 'n')
    for i in range(34):                                           # the fallen top, on the sand
        x, y = 64 + i, 70 + i * 0.12
        put(g, x, y, 'n'); put(g, x, y + 1, 'U'); put(g, x, y + 2, 'u')
    # sand blown over the stern
    for y in range(48, WRH):
        for x in range(0, 48):
            a = math.atan2(y - 66, x - 20)
            rim = 1 + (speck(int(a * 4) + 9, 0, 21) - 0.5) * 0.5          # an uneven drift
            d = ((x - 20) / 21) ** 2 + ((y - 66) / 9) ** 2
            if d < rim and not (d > rim * 0.8 and bayer(x, y) > 0.5):
                lit_ = (x - 20) * 0.3 + (y - 66) < -2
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


def sprites():
    return [
        (OUT, sprite_text('wreck', WRW, WRH, [('base', wreck())],
                          'A boat run aground, heeled over, ribs bare, mast broken: 7x3 tiles, stood on the\n'
                          'middle of its front row (from tools/art/vale.py).')),
        (OUT, sprite_text('mountains_wide', 112, 96, [('base', mountains(112, 96, [(20, 24, 22, 30), (36, 40, 10, 12), (52, 4, 30, 40), (70, 34, 10, 10), (84, 16, 24, 30), (104, 38, 14, 18)], 3))],
                          'A chain of peaks for the edge of a map, 7x3 tiles; the foot goes green.')),
        (OUT, sprite_text('mountains', 80, 80, [('base', mountains(80, 80, [(26, 6, 26, 34), (12, 34, 10, 10), (44, 30, 8, 10), (60, 20, 20, 26)], 5))],
                          'The same, 5x3 tiles.')),
        (OUT, sprite_text('mountains_small', 48, 56, [('base', mountains(48, 56, [(20, 8, 18, 24), (8, 26, 8, 8), (38, 22, 12, 16)], 7))],
                          'The same, 3x2 tiles.')),
    ]
