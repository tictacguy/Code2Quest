"""The shore between the sand and the meadow, and what lies about on it, for Saltmere and any
coast. Light from the top left, the palette of the rest of the ground art.

  dune_grass   ground, 64x64, seamless: sand climbing into the meadow, clumps of beach grass
               and patches of turf on it. It blends over both sand and grass, with no rim, so a
               band of it between the two makes the change soft.
  marram       a clump of beach grass, three variants picked by place (object, walkable).
  sea_pinks    a cushion of sea pinks (object, walkable), on the turf at the top of a beach.
  beach_rock   a weathered boulder half sunk in the sand, two variants (object, blocks).
  sea_rock, sea_rock_b   a rock standing in the sea, foam washing round it, two shapes;
               f0..f2 move the foam (object over water, blocks).
  surf_a, surf_b, surf_c   the sea at the foot of a cliff face: foam that washes against the
               face and fallen boulders in the cliff's colours (a, b, d) or foam alone (c). An object
               over water, on the row under a face that stands in the sea; f0..f2 move the foam.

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


def sea_rock(v, f):
    """16x16: a dark wet rock rising out of the sea, lit on its top left, weed at the waterline,
    a ring of foam round its foot that swells and draws back with the frame `f`."""
    g = grid(16, 16)
    cx, cy, rx, ry = (8, 7.5, 5.5, 6) if v == 0 else (7.5, 8.5, 6.5, 5)
    wl = 11.5                                                         # the waterline
    ph = f * math.tau / 3
    for y in range(16):
        for x in range(16):
            u, w = (x + 0.5 - cx) / 7.6, (y + 0.5 - wl) / 3.2
            d = math.hypot(u, w)
            k = math.sin(math.atan2(w, u) * 3 + ph)
            if 0.62 + 0.08 * k < d <= 1:
                g[y][x] = 'W' if d < 0.86 + 0.06 * k else 'C' if speck(x, y + f, 81) > 0.3 else '.'
            elif d <= 0.62 + 0.08 * k:
                g[y][x] = 'C' if speck(x + f, y, 82) > 0.6 else '.'
    for y in range(16):
        for x in range(16):
            u, w = (x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry
            if u * u + w * w > 1 or y > wl:
                continue
            light = -0.6 * u - 0.8 * w
            c = '4' if light > 0.7 else '3' if light > 0.2 else '2' if light > -0.4 else '1'
            if speck(x, y, 83 + v) > 0.86:
                c = {'4': '3', '3': '2', '2': '1', '1': '1'}[c]
            if y >= wl - 1.5:
                c = 'g' if speck(x, y, 85) > 0.5 else 'l'             # weed and the wet dark band
            g[y][x] = c
    for y in range(16):
        for x in range(16):
            if g[y][x] in '.CW' and y < wl - 1 and any(0 <= x + a < 16 and 0 <= y + b < 16 and g[y + b][x + a] in '1234lg'
                                                      for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                g[y][x] = 'K'
    return g


def surf(v):
    """16x16 over the water under a cliff face: a band of foam along the top that swells and
    draws back, boulders fallen from the cliff and lying at its foot with foam round them
    (v 0, 1, 3), or foam alone (v 2). Transparent elsewhere, so the sea shows. Three frames."""
    stones = {0: [(4, 4.5, 4.2, 3.2), (10.5, 6.5, 2.4, 1.9)], 1: [(11, 3.5, 5, 3.4)],
              2: [], 3: [(3.5, 7.5, 2.2, 1.7)]}[v]
    frames = []
    for f in range(3):
        g = grid(16, 16)
        ph = f * math.tau / 3
        for x in range(16):
            reach = 3.4 + 1.2 * math.sin(math.tau * x / 16 + ph + v) + 0.7 * math.sin(math.tau * x / 8 - ph + v)
            for y in range(16):
                if y < reach - 1.5:
                    g[y][x] = 'W' if speck(x, y + f * 5, 74 + v) > 0.12 else 'C'
                elif y < reach:
                    g[y][x] = 'C'
                elif y < reach + 2 and speck(x, y + f * 7, 70 + v) > 0.72:
                    g[y][x] = 'C'                                     # spray breaking off the band
        for (cx, cy, rx, ry) in stones:
            for y in range(16):
                for x in range(16):
                    u, w = (x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry
                    d = u * u + w * w
                    if d <= 1.9 and d > 1 and w > -0.2 and g[y][x] == '.':
                        k = (x + y + f) % 3
                        g[y][x] = 'W' if d < 1.35 and k else 'C' if k != 1 else '.'
            for y in range(16):
                for x in range(16):
                    u, w = (x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry
                    d = u * u + w * w
                    if d > 1:
                        continue
                    light = -0.6 * u - 0.8 * w
                    c = 'n' if light > 0.7 else 'U' if light > 0.25 else 'u' if light > -0.3 else 'm'
                    if speck(x, y, 77) > 0.85:
                        c = '2' if c in 'nU' else '1'                 # a bed of dark rock in it
                    if d > 0.8 and light < 0:
                        c = 'K'
                    if w > 0.55:
                        c = 'l' if light > 0 else 'K'                 # wet at the waterline
                    g[y][x] = c
        frames.append((f'f{f}', g))
    return frames


def sprites():
    return [
        (OUT, sprite_text('dune_grass', P, P, [('base', dune_grass())],
                          'Sand climbing into the meadow: beach grass and turf on it (ground, tools/art/coast.py).')),
        (OUT, sprite_text('marram', 16, 16, [(f'v{i}', marram(i)) for i in range(3)],
                          'A clump of beach grass, three variants picked by place.')),
        (OUT, sprite_text('sea_pinks', 16, 16, [('base', sea_pinks())], 'A cushion of sea pinks.')),
        (OUT, sprite_text('sea_rock', 16, 16, [(f'f{f}', sea_rock(0, f)) for f in range(3)],
                          'A rock standing in the sea; f0..f2 move the foam round it.')),
        (OUT, sprite_text('sea_rock_b', 16, 16, [(f'f{f}', sea_rock(1, f)) for f in range(3)])),
        (OUT, sprite_text('surf_a', 16, 16, surf(0),
                          'The sea at the foot of a cliff face: foam and fallen boulders; f0..f2 move the foam.')),
        (OUT, sprite_text('surf_b', 16, 16, surf(1))),
        (OUT, sprite_text('surf_c', 16, 16, surf(2))),
        (OUT, sprite_text('surf_d', 16, 16, surf(3))),
        (OUT, sprite_text('beach_rock', 16, 16, [('v0', beach_rock(0)), ('v1', beach_rock(1))],
                          'A boulder half sunk in the sand: weed on one, barnacles on the other.')),
    ]
