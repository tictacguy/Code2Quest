"""The shore between the sand and the meadow, and what lies about on it, for Saltmere and any
coast. Light from the top left, the palette of the rest of the ground art.

  dune_grass   ground, 64x64, seamless: sand climbing into the meadow, clumps of beach grass
               and patches of turf on it. It blends over both sand and grass, with no rim, so a
               band of it between the two makes the change soft.
  marram       a clump of beach grass, three variants picked by place (object, walkable).
  sea_pinks    a cushion of sea pinks (object, walkable), on the turf at the top of a beach.
  beach_rock   a weathered boulder half sunk in the sand, two variants (object, blocks).

Standard library only."""
import math
import random

from common import bayer, fbm, grid, ramp_pick, sprite_text

OUT = 'assets/sprites/tiles/coast.sprite'
P = 64


def speck(x, y, seed):
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff


def blades(g, x, y, r, tall, wrap=True, dry=0.3):
    """A clump of beach grass rooted at (x, y): thin blades leaning out from the middle, lit
    on the left, some dry and straw coloured; a little shade on the sand at its foot."""
    h, w = len(g), len(g[0])

    def put(px, py, c):
        if wrap:
            g[py % h][px % w] = c
        elif 0 <= px < w and 0 <= py < h:
            g[py][px] = c
    for dx in (-2, -1, 0, 1, 2, 3):
        if r.random() < 0.7:
            put(x + dx, y + 1, 'e')                                   # shade at its foot
    for k in range(r.randint(4, 6)):
        lean = (k - 2.5) * 0.45 + r.uniform(-0.2, 0.2)
        n = r.randint(tall - 2, tall)
        straw = r.random() < dry
        for i in range(n):
            px = x + round(lean * i * 0.6)
            py = y - i
            if straw:
                c = 'Z' if i > n - 3 else 'X'
            else:
                c = 'J' if i > n - 2 else 'j' if lean < 0 else 'I'
            put(px, py, c)


def dune_grass():
    sand = fbm(P, 31, ((32, .5), (16, .3), (8, .2)))
    turf = fbm(P, 57, ((32, .6), (16, .3), (8, .1)))
    g = grid(P, P)
    for y in range(P):
        for x in range(P):
            if turf(x, y) > 0.5:                                      # patches of turf, the meadow's greens
                g[y][x] = ramp_pick(turf(x, y), x, y, [0.55, 0.62, 0.72], 'IjjJ', 0.04)
            else:
                g[y][x] = ramp_pick(sand(x, y), x, y, [0.22, 0.55], 'eEf', 0.05)
    r = random.Random(11)
    for _ in range(24):                                               # wind ripples on the open sand
        x0, y0 = r.randrange(P), r.randrange(P)
        for i in range(r.randint(4, 7)):
            yy, xx = (y0 + round(math.sin(i * 0.8) * 0.8)) % P, (x0 + i) % P
            if g[yy][xx] in 'Ef':
                g[yy][xx] = 'e'
    pts = []
    while len(pts) < 22:                                              # clumps of beach grass
        x, y = r.randrange(P), r.randrange(P)
        if all(min(abs(x - a), P - abs(x - a)) + min(abs(y - b), P - abs(y - b)) > 9 for a, b in pts):
            pts.append((x, y))
    for x, y in sorted(pts, key=lambda p: p[1]):
        blades(g, x, y, r, r.randint(6, 10))
        blades(g, x + 3, y + 1, r, r.randint(5, 8))
    for _ in range(10):                                               # a few sea pinks in the turf
        x, y = r.randrange(P), r.randrange(P)
        if g[y][x] in 'Ij':
            g[y][x] = 'P'
            g[(y - 1) % P][x] = 'v'
    return g


def marram(seed):
    g = grid(16, 16)
    r = random.Random(seed)
    for cx, tall in ((5, 10), (10, 12), (8, 8))[:2 + seed % 2]:
        blades(g, cx + r.randint(-1, 1), 13, r, tall, wrap=False, dry=0.35)
    return g


def sea_pinks():
    g = grid(16, 16)
    for y in range(8, 15):                                            # a low cushion of leaves
        for x in range(2, 14):
            if ((x - 7.5) / 6) ** 2 + ((y - 12) / 3.2) ** 2 < 1:
                g[y][x] = 'I' if y > 12 or x > 10 else 'j' if bayer(x, y) < 0.5 else 'J'
    r = random.Random(4)
    for _ in range(9):                                                # flower heads on stalks
        x, y = r.randint(3, 12), r.randint(5, 10)
        for yy in range(y + 1, min(13, y + 4)):
            if g[yy][x] == '.':
                g[yy][x] = 'j'
        g[y][x] = 'v'
        g[y][x - 1 if x > 3 else x + 1] = 'P'
        if y > 0:
            g[y - 1][x] = 'P' if r.random() < 0.6 else 'v'
    return g


def beach_rock(v):
    """A boulder worn round by the sea, half sunk in the sand: stone lit on the top left, a
    wet dark band where it meets the sand, sand drifted against it, barnacles (`v` 1) or a
    weed-green streak (`v` 0)."""
    g = grid(16, 16)
    cx, cy, rx, ry = (8, 10, 6.5, 5) if v == 0 else (7.5, 11, 6, 4)
    for y in range(16):
        for x in range(16):
            u, w = (x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry
            d = u * u + w * w
            if d > 1 or y > 13:
                continue
            light = -0.6 * u - 0.8 * w
            c = '5' if light > 0.75 else '4' if light > 0.25 else '3' if light > -0.35 else '2'
            if speck(x, y, 91 + v) > 0.88:
                c = {'5': '4', '4': '3', '3': '2', '2': '1'}[c]       # pits
            if d > 0.82:
                c = '1' if light < 0 else c                           # its round edge in shade
            if y >= 12:
                c = '1' if x > cx else '2'                            # wet where the sand meets it
            if v == 0 and abs(u + 0.2 - w * 0.4) < 0.12 and w > -0.3:
                c = 'G' if light > 0 else 'g'                         # weed
            g[y][x] = c
    if v == 1:
        for x, y in ((9, 9), (11, 10), (10, 11), (5, 11)):
            g[y][x] = 'W'
            g[y][x + 1] = '2'
    for y in range(16):                                               # outline
        for x in range(16):
            if g[y][x] == '.' and any(0 <= x + a < 16 and 0 <= y + b < 16 and g[y + b][x + a] not in '.efE'
                                      for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                g[y][x] = 'K' if y < 12 else '.'
    for x in range(1, 15):                                            # sand drifted against its foot
        if speck(x, 0, 93) > 0.2:
            g[13][x] = 'E' if x < cx else 'e'
        if speck(x, 1, 93) > 0.5:
            g[14][x] = 'e'
    return g


def sprites():
    return [
        (OUT, sprite_text('dune_grass', P, P, [('base', dune_grass())],
                          'Sand climbing into the meadow: beach grass and turf on it (ground, tools/art/coast.py).')),
        (OUT, sprite_text('marram', 16, 16, [(f'v{i}', marram(i)) for i in range(3)],
                          'A clump of beach grass, three variants picked by place.')),
        (OUT, sprite_text('sea_pinks', 16, 16, [('base', sea_pinks())], 'A cushion of sea pinks.')),
        (OUT, sprite_text('beach_rock', 16, 16, [('v0', beach_rock(0)), ('v1', beach_rock(1))],
                          'A boulder half sunk in the sand: weed on one, barnacles on the other.')),
    ]
