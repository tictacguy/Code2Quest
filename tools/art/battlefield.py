"""Battle field seen from above at three quarters, 384x216 (x5 = 1920x1080).

The ground layer: sky and a strip of water on the horizon (the top fifth), then a meadow with
patches of bare earth. The foreground layer, transparent, holds bushes and trees in the bottom
corners, drawn over the units as a frame. The middle stays clear: enemies stand around y 70-130,
the party around y 150-185."""
import math
import random

import terrain
from common import PNoise, bayer, fbm, grid, ramp_pick

W, H = 384, 216
HORIZON = 30      # sky above, far shore on it
SHORE = 46        # the near shore: water above, land below


def ground():
    g = grid(W, H)
    r = random.Random(7)
    # sky: deeper at the top, pale low down; it only shows above the hills
    for y in range(HORIZON):
        for x in range(W):
            g[y][x] = ramp_pick(1 - y / 22, x, y, [0.35, 0.75], 'CcB', 0.12)
    for (cx, cy, cw) in ((60, 7, 54), (196, 4, 40), (300, 9, 70), (372, 3, 26)):
        for y in range(cy - 5, cy + 5):
            for x in range(cx - cw // 2, cx + cw // 2):
                d = ((x - cx) / (cw / 2)) ** 2 + ((y - cy) / 4.5) ** 2 + math.sin(x * 0.45) * 0.18
                if d < 1 and 0 <= y < HORIZON and 0 <= x < W:
                    g[y][x] = 'W' if y < cy or d < 0.35 else '5'
    # the far coast closes the horizon: a hazy range, then green headlands at the sides,
    # low in the middle where the sea opens, wooded on top
    far, near, wood = PNoise(W * 2, 48, 3), PNoise(W * 2, 32, 4), PNoise(W * 2, 6, 5)
    for x in range(W):
        side = abs(x - W / 2) / (W / 2)
        top = int(HORIZON - 6 - max(0.0, far(x, 0) - 0.3) * 26 - side * 4)
        for y in range(max(0, top), HORIZON):
            g[y][x] = 'C' if y == top and bayer(x, y) < 0.5 else 'l' if y < HORIZON - 3 or bayer(x, y) < 0.5 else 'i'
        land = max(0.0, side - 0.35) / 0.65            # 0 in the middle, 1 at the edges
        top = int(HORIZON - 1 - land * (8 + near(x, 0) * 8) - land * wood(x, 0) * 3)
        for y in range(max(0, top), HORIZON + 2):
            if y < top + 2 and (wood(x - 1, 0) < wood(x, 0) or y == top):
                c = 'I'                                    # sunlit tree tops
            elif y >= HORIZON:
                c = 'E' if bayer(x, y) < 0.7 else 'e'      # the shore under it
            else:
                c = 'i' if bayer(x, y) < 0.8 - (y - top) * 0.04 else 'l'
            g[y][x] = c
    # the water strip
    for y in range(HORIZON + 2, SHORE):
        for x in range(W):
            t = (y - HORIZON) / (SHORE - HORIZON)
            g[y][x] = ramp_pick(t, x, y, [0.35, 0.8], 'aAd', 0.1)
    for _ in range(40):
        x, y = r.randrange(W), r.randrange(HORIZON + 3, SHORE - 2)
        for i in range(r.randint(2, 5)):
            if 0 <= x + i < W:
                g[y][x + i] = 'D' if g[y][x + i] != 'a' else 'A'
    # meadow: painted over the whole field, so nothing repeats
    lush = fbm(W * 2, 11, ((48, .45), (24, .3), (12, .15), (6, .1)))
    sand = terrain.sand()
    worn = fbm(W * 2, 21, ((32, .5), (16, .3), (8, .2)))
    soil = fbm(W * 2, 31, ((16, .5), (8, .3), (4, .2)))
    pebbles = {(r.randrange(W), r.randrange(SHORE, H)) for _ in range(500)}
    for y in range(SHORE - 4, H):
        for x in range(W):
            shore = SHORE + 2 * math.sin(x * 0.07) + 1.5 * math.sin(x * 0.19 + 1)
            if y < shore - 1:
                continue
            if y < shore + 1:
                g[y][x] = 'W' if bayer(x, y) < 0.5 else 'D'       # foam
                continue
            if y < shore + 5:
                g[y][x] = sand[y % 64][x % 64]                     # a little beach
                continue
            # bare earth: a trodden clearing where the enemies stand, a few small patches at the sides
            ex, ey = (x - W / 2) / 118, (y - 108) / 30
            edge = (worn(x, y) - 0.5) * 1.4 + (soil(x * 2, y * 2) - 0.5) * 0.5
            v = 1 - (ex * ex + ey * ey) + edge
            for (px, py, rx, ry) in ((34, 84, 26, 10), (352, 96, 22, 9), (300, 64, 16, 6)):
                qx, qy = (x - px) / rx, (y - py) / ry
                v = max(v, 1 - (qx * qx + qy * qy) + edge * 1.8)
            grass = ramp_pick(lush(x, y), x, y, [0.31, 0.48, 0.6], 'IjjJ', 0.05)
            if v > 0.16:
                if (x, y) in pebbles:
                    g[y][x] = 'f'
                elif (x, y - 1) in pebbles:
                    g[y][x] = 'z'
                else:
                    g[y][x] = ramp_pick(soil(x, y) - (v > 0.5) * 0.04, x, y, [0.38, 0.6], 'zXZ', 0.06)
            elif v > 0.08:
                g[y][x] = 'X' if bayer(x, y) < 0.6 else 'z'          # worn rim
            elif v > -0.08:
                # grass thinning out onto the earth
                g[y][x] = grass if bayer(x, y) > (v + 0.08) / 0.16 else 'Z' if grass == 'J' else 'X'
            else:
                g[y][x] = grass
    # tufts on the grass: smaller and fewer towards the horizon
    darker = {'J': 'j', 'j': 'I', 'I': 'i'}
    shapes = [["x.x", ".x."], ["x...x", ".x.x.", "..x.."], ["x.x.x", ".x.x."], [".x.", "x.x"]]
    for _ in range(900):
        x, y = r.randrange(W), r.randrange(SHORE + 6, H)
        if r.random() > (y - SHORE) / (H - SHORE) + 0.25:
            continue
        sh = shapes[0] if y < 90 else r.choice(shapes)
        base = g[y][x]
        if base not in darker:
            continue
        for dy, row in enumerate(sh):
            for dx, c in enumerate(row):
                if c == 'x' and x + dx < W and y + dy < H and g[y + dy][x + dx] in darker:
                    g[y + dy][x + dx] = darker[base]
    # flowers away from where the units stand
    for _ in range(140):
        x, y = r.randrange(W), r.randrange(SHORE + 8, H)
        ex, ey = (x - W / 2) / 150, (y - 140) / 60
        if ex * ex + ey * ey < 1 or g[y][x] not in 'jJI':
            continue
        g[y][x] = r.choice('WLqv')
        if y + 1 < H:
            g[y + 1][x] = 'I'
    return g


def puffs(g, blobs, seed, dark=0.0, fruit=None):
    """Round foliage from overlapping puffs, lit from the top left, violet underneath."""
    r = random.Random(seed)
    owner = {}
    for i, (cx, cy, rad) in enumerate(blobs):
        for y in range(int(cy - rad) - 1, int(cy + rad) + 2):
            for x in range(int(cx - rad) - 1, int(cx + rad) + 2):
                dx, dy = x - cx + .5, y - cy + .5
                d = math.hypot(dx, dy)
                if d <= rad and 0 <= x < W and 0 <= y < H:
                    owner[(x, y)] = (dx / rad, dy / rad, d / rad)
    for (x, y), (nx, ny, d) in owner.items():
        v = -nx * .55 - ny * .8 - dark + (bayer(x, y) - .5) * .35
        if d > .86 and ny > .1:
            c = 'i'
        elif v > .5:
            c = 'J'
        elif v > .1:
            c = 'j'
        elif v > -.35:
            c = 'I'
        elif v > -.7:
            c = 'i'
        else:
            c = 'l'
        g[y][x] = c
    if fruit:
        pts = list(owner.items())
        for _ in range(fruit):
            (x, y), (nx, ny, d) = r.choice(pts)
            if d < .8 and ny < .3:
                g[y][x] = 'W'
    return owner


def foreground():
    g = grid(W, H)
    # left: a tree whose crown leans in from the edge, its trunk, bushes in front
    for y in range(118, H):
        for x in range(4, 20):
            if 0 <= x < W:
                g[y][x] = 'U' if x < 9 else 'n' if x < 12 else 'u' if x > 16 else 'U'
    puffs(g, [(10, 100, 26), (34, 108, 18), (4, 126, 16), (46, 122, 12)], 1, dark=.1)
    puffs(g, [(14, 196, 22), (44, 204, 20), (76, 210, 16), (98, 214, 10), (0, 178, 14)], 2, dark=.2, fruit=10)
    # right: bushes and a smaller tree at the edge
    for y in range(140, H):
        for x in range(368, 380):
            g[y][x] = 'U' if x < 372 else 'n' if x < 375 else 'u'
    puffs(g, [(378, 124, 22), (356, 132, 14), (384, 150, 12)], 3, dark=.1)
    puffs(g, [(372, 198, 24), (340, 206, 20), (310, 212, 14), (290, 216, 9), (384, 178, 12)], 4, dark=.2, fruit=8)
    # an outline in the zone ink, so the frame reads against the field
    out = [r[:] for r in g]
    for y in range(H):
        for x in range(W):
            if g[y][x] != '.':
                continue
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                nx, ny = x + dx, y + dy
                if 0 <= nx < W and 0 <= ny < H and g[ny][nx] != '.':
                    out[y][x] = 'm'
                    break
    return out
