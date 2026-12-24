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
  driftwood    a length of branch the sea brought in, bleached brown and round like the logs by the
               wreck; v0 plain, v1 with a thin twig, picked by place (object, walkable).
  nest_eggs, nest_gull   a gull's nest of dry grass and twigs in a hollow of the sand, with
               three speckled eggs, or with the gull sitting on it (object, blocks).
  kite         the children's kite lying on the sand, red and orange, its tail curling away
               (object, walkable).
  surf_a .. surf_d   the sea at the foot of a cliff face: foam that washes against the
               face and fallen boulders in the cliff's colours (a, b, d) or foam alone (c). An object
               over water, on the row under a face that stands in the sea; f0..f2 move the foam.

Standard library only."""
import math
import random

from common import SWAY, bayer, close_pinholes, fbm, grid, lean as lean_rows, ramp_pick, sprite_text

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
    # Turf in small ragged tufts spread over the whole tile, never one large patch: the texture
    # repeats every 4 cells and a cell beside plain sand cuts it at its edge, so a big flat patch
    # became a green arrow or wedge with straight sides. The large noise only nudges where the
    # tufts gather; the threshold keeps a fifth of the tile in turf, as before.
    turf = fbm(P, 57, ((32, .6), (16, .3), (8, .1)))
    tufts = fbm(P, 53, ((8, .6), (4, .4)))
    tone = fbm(P, 54, ((8, .5), (4, .5)))
    t = [[turf(x, y) * 0.2 + tufts(x, y) * 0.8 for x in range(P)] for y in range(P)]
    cut = sorted(v for row in t for v in row)[int(P * P * 0.80)]
    g = grid(P, P)
    for y in range(P):
        for x in range(P):
            if t[y][x] > cut:                                         # a tuft: the meadow's greens, dithered
                v = tone(x, y)
                c = 'j'
                if t[y][x] - cut < 0.025 or bayer(x, y) < 0.3 + (0.5 - v) * 1.2:
                    c = 'I'                                           # a dithered rim and shade, never a flat blot
                elif v > 0.55 and bayer(x, y) < (v - 0.55) * 2:
                    c = 'J'
                g[y][x] = c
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
    """A boulder worn round by the sea, half sunk in the sand: stone lit on the top left, its
    lower half spreading wide where the sand holds it, a wet dark band as wide as the stone
    where it meets the sand, sand drifted against both sides and its own soft shade on the sand
    to the south-east (the tile draws no engine shadow, which was narrower than the stone and
    read as a stalk), barnacles (`v` 1) or a weed-green streak on the dome (`v` 0)."""
    g = grid(16, 16)
    cx, cy, rx, ry = (8, 10, 6.5, 5) if v == 0 else (7.5, 11, 6, 4)
    for y in range(16):
        for x in range(16):
            w = (y + 0.5 - cy) / ry
            u = (x + 0.5 - cx) / (rx if w < 0 else rx * 1.18)              # wider below, where the sand holds it
            d = u * u + w * w if w < 0 else abs(u) ** 3.2 + w * w
            if d > 1 or y > 12:
                continue
            light = -0.6 * u - 0.8 * w
            c = '5' if light > 0.75 else '4' if light > 0.25 else '3' if light > -0.35 else '2'
            if speck(x, y, 91 + v) > 0.88:
                c = {'5': '4', '4': '3', '3': '2', '2': '1'}[c]       # pits
            if d > 0.82 and w < 0.4:
                c = '1' if light < 0 else c                           # its round edge in shade
            if y >= 12:
                c = '1' if x > cx else '2'                            # wet where the sand meets it
            if v == 0 and abs(u + 0.2 - w * 0.4) < 0.12 and -0.3 < w and y <= 10:
                c = 'G' if light > 0 else 'g'                         # weed, on the dome only
            g[y][x] = c
    if v == 1:
        for x, y in ((9, 9), (11, 10), (10, 11), (5, 11)):
            g[y][x] = 'W'
            g[y][x + 1] = '2'
    src = [r[:] for r in g]                                           # outline, read from a copy so
    for y in range(16):                                               # the ink it adds is not taken
        for x in range(16):                                           # for stone and spread on
            if src[y][x] == '.' and any(0 <= x + a < 16 and 0 <= y + b < 16 and src[y + b][x + a] not in '.efE'
                                        for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                g[y][x] = 'K' if y < 11 else '.'                      # no ink where it sits in the sand
    cols = [x for x in range(16) if g[12][x] not in '.K']
    lo, hi = min(cols), max(cols)
    for x in range(max(0, lo - 1), min(16, hi + 2)):                  # sand drifted against its foot
        if lo <= x <= hi or speck(x, 0, 93) > 0.3:
            g[13][x] = 'E' if x < cx else 'e'
    for x in range(int(cx) - 2, min(16, hi + 3)):                      # its shade on the sand, south-east
        if speck(x, 1, 93) > 0.3:
            g[14][x] = 'e'
    return g


def put(g, x, y, c):
    """Set a pixel at rounded coordinates, if it is on the canvas."""
    x, y = int(round(x)), int(round(y))
    if 0 <= y < len(g) and 0 <= x < len(g[0]):
        g[y][x] = c


def palm(kind, lean, s=1.5):
    """A coconut palm on the sand, laid out on a 52x48 grid and drawn s times larger. A thin trunk that leans and curves, ringed with the
    scars of old fronds, grey-brown and always lit on its west side; at its top a crown of long
    broad fronds that rise, spread and droop, each a blade lit along its upper edge with short
    leaflets hanging under it, the front ones lit, the back ones in shade; coconuts under the crown. `kind` 'bow' bends in
    one long curve, 'swing' first leans the other way and then swings over (an S); `lean` 1
    puts the crown east of the foot, -1 west. Mirrored, only the shape turns: the light stays
    in the west. Nothing like the round crowns and cones of the other trees."""
    W, H = round(52 * s), round(48 * s)                               # wide enough for the crown
    g = grid(W, H)
    base_x, top_y = W / 2 - 0.5 - lean * 2.5 * s, round(19 * s)                    # the foot set back so the crown fits
    def trunk_x(y):
        t = (H - 2 - y) / (H - 2 - top_y)                             # 0 at the foot, 1 at the crown
        off = 4 * t + 1.5 * t * t if kind == 'bow' else 5.5 * t - 2 * math.sin(2 * math.pi * t)
        return base_x + lean * off * s
    for y in range(top_y, H - 1):
        x0 = trunk_x(y)
        t = (H - 2 - y) / (H - 2 - top_y)
        half = (1.4 - 0.5 * t) * s                                    # thicker at its foot
        for x in range(int(x0 - half - 0.5), int(x0 + half + 1.5)):
            u = (x + 0.5 - (x0 - half)) / (2 * half + 1)
            c = 'n' if u < 0.34 else 'X' if u < 0.67 else 'z'         # the light from the west, always
            if (y - top_y) % 4 == 0:
                c = 'U' if u > 0.3 else 'z'                           # the rings
            if 0 <= x < W:
                g[y][x] = c
    cx, cy = trunk_x(top_y), top_y
    rnd = random.Random(70 + (0 if kind == 'bow' else 7) + (lean > 0))
    # six or seven broad fronds that rise, spread and droop: each a blade two or three pixels
    # thick, lit along its upper edge, with short leaflets hanging under it; back ones first, in shade
    fronds = [(-148, 13, False), (-38, 13, False), (-172, 19, True), (-6, 19, True),
              (-118, 15, True), (-66, 15, True), (-92, 9, True)]
    if kind == 'swing':
        fronds = [(-158, 14, False), (-58, 12, False), (-128, 17, True), (-28, 18, True),
                  (178, 15, True), (8, 14, True)]
    for ang, length, front in fronds:
        ang = ang + rnd.uniform(-6, 6)
        length = length * s * rnd.uniform(.92, 1.06)
        if lean < 0:
            ang = 180 - ang                                           # the crown turned with the trunk
        a_r = math.radians(ang)
        edge, body, under = ('0', '9', '8') if front else ('9', '8', '7')
        out = 1 if math.cos(a_r) > 0 else -1                          # the way the frond reaches
        steps = int(length * 3)
        for k in range(steps + 1):
            t = k / steps
            x = cx + math.cos(a_r) * length * t
            y = cy + math.sin(a_r) * length * t * 1.05 + length * 0.6 * t * t    # rises, then droops
            th = 1 if t > .92 else 2 + (.2 < t < .7)                             # thickest in its middle
            for d in range(th):                                       # the blade, its upper edge lit
                put(g, x, y - d, edge if d == th - 1 and th > 1 else body if d else under)
            if .15 < t < .9 and k % 6 == 0:                           # leaflets under it, a step darker at the root
                for d in range(1, 3 + (t < .55)):
                    put(g, x + 0.6 * d * out, y + d, under if d == 1 else body)
    for dx, dy in ((-1.5, 2), (1, 2.5), (0, 3.5)):                    # coconuts under the crown
        x, y = cx + dx * s, cy + dy * s
        put(g, x, y, 'u'); put(g, x + 1, y, 'z'); put(g, x, y + 1, 'z'); put(g, x + 1, y + 1, 'z')
    put(g, cx, cy - 1, '0'); put(g, cx - 1, cy, '9')                  # the crown's heart, lit
    for x in range(W):                                                # a little sand drifted at its foot
        if abs(x + 0.5 - base_x - 0.5) < 3.5 * s:
            put(g, x, H - 1, 'e' if x < base_x + 0.5 else 'E')
    return g


def palm_ink(g):
    """The palm's outline in m, read from a copy; the sand at its foot stays unlined."""
    H, W = len(g), len(g[0])
    src = [r[:] for r in g]
    g = [r[:] for r in g]
    for y in range(H):
        for x in range(W):
            if src[y][x] == '.' and y < H - 1 and any(
                    0 <= x + a < W and 0 <= y + b < H and src[y + b][x + a] not in '.eE'
                    for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                g[y][x] = 'm'
    return g


def palm_frames(kind, lean):
    """The palm at rest, base, and in the wind, w1 and w2 (common.SWAY): the crown and the top
    of the trunk move, the trunk below and its foot stay put. Outlined afresh on each frame."""
    body = palm(kind, lean)
    bend = 1 + max(y for y, row in enumerate(body) if any(c in '0987' for c in row))   # under the crown
    frames = []
    for name, k in SWAY:
        f = palm_ink(lean_rows(body, bend, PALM_TIP, k))
        if k:
            close_pinholes(f, bend, 'm')
        frames.append((name, f))
    return frames


PALM_TIP = 28                                           # the rows that move: crown and its top


PALMS = (('palm_a', 'bow', 1), ('palm_b', 'bow', -1), ('palm_c', 'swing', 1), ('palm_d', 'swing', -1))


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


# Where the foam piles up against the foot, per frame (centre, half width, how much higher): one
# heap, two of different sizes, a long low swell, almost nothing, so a run of cells never beats.
SWELLS = {0: [(5, 3.5, 2.2)], 1: [(3, 2.5, 1.4), (11.5, 4, 2.6)], 2: [(9, 7, 1.1)], 3: [(13, 2, 0.8)]}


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
            env = math.sin(math.pi * (x + 0.5) / 16)                                  # the same at the cell's sides
            reach = 2.2 + env * (1.4 * math.sin(math.tau * x / 16 * 1.5 - ph + v * 2.1)  # the wash, breathing,
                                 + 0.6 * math.sin(math.tau * x / 5 + v))             # never ruled straight
            if 2 < x < 14 and speck(x // 3 + 5 * v, f, 93) < 0.22:
                reach = min(reach, 1.0)                                              # where it draws back
            for (bx, half, up) in SWELLS[v]:                                         # where it piles up
                t = (x + 0.5 - bx - 0.8 * math.sin(ph)) / half
                if abs(t) < 1:
                    reach += up * (1 - t * t)
            for y in range(16):
                if y < reach - 1.5:
                    g[y][x] = 'W' if speck(x, y + f * 5, 74 + v) > 0.3 else 'C'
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


DRIFTWOOD = {
    0: [
        "................", "................", "................", "................",
        "................", "................", "................", "..........XXXXn.",
        ".......XXXnnnUZ.", "..XXXXXUnUUuuun.", ".nnnnnUUuuu.....", ".uuuuuuu........",
        "................", "................", "................", "................",
    ],
    1: [
        "................", "................", "................", "................",
        "................", "................", "................", "............n...",
        "...........U....", ".....XXXXXU.....", ".nXXnnnnnUnXXX..", ".ZnUUUUUUUUUnnu.",
        ".nuuuuuuuuuuuu..", "................", "................", "................",
    ],
}


def driftwood(v):
    """16x16, drawn by hand after the logs round the wreck on the same beach: a length of branch
    the sea brought in, lying across most of the cell, bleached brown, shaded round like a log
    (pale on top, X n U, down to a dark underside u that runs the whole length of its foot),
    its top and bottom edges not parallel but gently waving, no ink round it. One end is cut,
    its rings showing pale (Z), the other broken off in splinters. v 1 keeps a thin side twig,
    leaning, near one end. The engine's soft shadow lies under it (`shadow` on the tile)."""
    return [list(r) for r in DRIFTWOOD[v]]


def nest(gull):
    """16x16: a gull's nest in a hollow of the sand, a ring of dry grass and twigs, three
    cream eggs with dark speckles in it (gull False), or the gull sitting on them, white with a
    grey back, a black wing tip and a yellow bill with its red spot (gull True)."""
    g = grid(16, 16)
    cx, cy = 8, 11
    for y in range(16):
        for x in range(16):
            u, w = (x + 0.5 - cx) / 7, (y + 0.5 - cy) / 3.6
            d = u * u + w * w
            if d > 1:
                continue
            if d > 0.45:
                c = 'n' if (x + y * 2) % 5 == 0 else 'U' if w < 0 else 'u'
                if speck(x, y, 99) > 0.8:
                    c = 'y'                                           # a twig
            else:
                c = 'u' if w < 0.2 else 'y'                           # the hollow, in shade
            g[y][x] = c
    for x in range(2, 14):                                            # straw sticking out of the rim
        if speck(x, 0, 101) > 0.6:
            g[8][x] = 'n'
    if not gull:
        for (ex, ey) in ((5, 10), (8, 10), (11, 11)):                # three eggs, apart
            egg = [".mm.", "mW5m", "mW43", ".mm."]
            for dy, row in enumerate(egg):
                for dx, c in enumerate(row):
                    if c != '.':
                        g[ey - 2 + dy][ex - 2 + dx] = c
    else:
        body = [
            "......mmm.......",
            ".....mWWWm......",
            ".....mWmWYYm....",
            "..mmmmWWWmRm....",
            ".mKll44WWWm.....",
            "mKll444WWWWm....",
            ".mmlll44WWWm....",
            "...mmmmmmmm.....",
        ]
        for dy, row in enumerate(body):
            for dx, c in enumerate(row):
                if c != '.':
                    g[3 + dy][1 + dx] = c
    return g


# Something small catching the light on the ground: a tapered four-point star, the upright arms
# longer than the side ones, cream at the heart, lemon arms, gold tips and a bronze foot. No
# outline and no shadow: it lies flush with the ground. f0 is the rest and reads on its own;
# f1 f2 f3 are the twinkle, the star swelling and putting out four diagonal sparks.
GLINT = [['..Y..',
          '..L..',
          'YLWLY',
          '..L..',
          '..y..'],
         ['...Y...',
          '...L...',
          '..LWL..',
          'YLWWWLY',
          '..LWL..',
          '...L...',
          '...y...'],
         ['....Y....',
          '....L....',
          '.L..L..L.',
          '...LWL...',
          'YLLWWWLLY',
          '...LWL...',
          '.L..L..L.',
          '....L....',
          '....y....']]
FAINT = {'W': 'L', 'L': 'Y', 'Y': 'y'}   # the buried glint: every colour one step lower


def glint(size, faint=False):
    """16x16: the glint at size 0 (rest), 1 or 2, centred on (8, 11), a little low in the cell."""
    g = grid(16, 16)
    rows = GLINT[size]
    h = len(rows) // 2
    for y, r in enumerate(rows):
        for x, k in enumerate(r):
            if k != '.':
                g[11 - h + y][8 - h + x] = FAINT.get(k, k) if faint else k
    return g


def kite():
    """16x16: the children's kite lying on the sand, nose up and a little turned: the left half
    red, the right half orange, a gold edge toward the sun, the spars in oak, and its grey tail
    with red and orange bows curling away across the sand."""
    g = grid(16, 16)
    kx, ky = 7, 6                                                     # the cross of the spars
    pts = [(kx, ky - 5), (kx + 5, ky), (kx, ky + 7), (kx - 5, ky)]
    for y in range(16):
        for x in range(16):
            px, py = x + 0.5, y + 0.5
            inside = True
            for i in range(4):
                (ax, ay), (bx, by) = pts[i], pts[(i + 1) % 4]
                if (bx - ax) * (py - ay) - (by - ay) * (px - ax) < 0:
                    inside = False
            if inside:
                c = ('r' if py < ky else 'R') if px < kx else ('o' if py < ky else 'O')
                g[y][x] = c
    for y in range(ky - 4, ky + 7):
        g[y][kx] = 'U'
    for x in range(kx - 4, kx + 5):
        g[ky][x] = 'U' if g[ky][x] != '.' else '.'
    for y in range(16):                                               # the edge toward the sun, gold
        for x in range(15, -1, -1):
            if g[y][x] in 'oO':
                g[y][x] = 'L'
                break
    out = [r[:] for r in g]
    for y in range(16):
        for x in range(16):
            if g[y][x] == '.' and any(0 <= x + a < 16 and 0 <= y + b < 16 and g[y + b][x + a] != '.'
                                      for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                out[y][x] = 'm'
    for i in range(14):                                               # the tail
        tx = kx + 1 + i // 2 + int(1.5 * math.sin(i / 2.2))
        ty = ky + 7 + i // 2
        if 0 <= tx < 16 and 0 <= ty < 16 and out[ty][tx] == '.':
            out[ty][tx] = 'R' if i % 5 == 3 else 'O' if i % 5 == 4 else '4'
    return out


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
        (OUT, sprite_text('driftwood', 16, 16, [('v0', driftwood(0)), ('v1', driftwood(1))],
                          'One log the sea brought in, bleached silver; two shapes picked by place.')),
        (OUT, sprite_text('nest_eggs', 16, 16, [('base', nest(False))], "A gull's nest with three eggs.")),
        (OUT, sprite_text('nest_gull', 16, 16, [('base', nest(True))], 'The gull sitting on its nest.')),
        (OUT, sprite_text('kite', 16, 16, [('base', kite())], "The children's kite lying on the sand.")),
        (OUT, sprite_text('glint', 16, 16, [(f'f{i}', glint(s)) for i, s in enumerate((0, 1, 2, 1))],
                          'Something small catching the light: f0 at rest, f1 f2 f3 the twinkle.')),
        (OUT, sprite_text('glint_faint', 16, 16, [(f'f{i}', glint(s, True)) for i, s in enumerate((0, 1, 2, 1))],
                          'The same glint one step dimmer, for something half buried.')),
        (OUT, sprite_text('surf_a', 16, 16, surf(0),
                          'The sea at the foot of a cliff face: foam and fallen boulders; f0..f2 move the foam.')),
        (OUT, sprite_text('surf_b', 16, 16, surf(1))),
        (OUT, sprite_text('surf_c', 16, 16, surf(2))),
        (OUT, sprite_text('surf_d', 16, 16, surf(3))),
    ] + [
        (OUT, sprite_text(name, 78, 72, palm_frames(kind, lean),
                          f'A coconut palm on the sand, its trunk in a {"long curve" if kind == "bow" else "swing"}, '
                          f'the crown {"east" if lean > 0 else "west"} of its foot\n'
                          '(object, blocks, tall). From tools/art/coast.py.'))
        for name, kind, lean in PALMS
    ] + [
        (OUT, sprite_text('beach_rock', 16, 16, [('v0', beach_rock(0)), ('v1', beach_rock(1))],
                          'A boulder half sunk in the sand: weed on one, barnacles on the other.')),
    ]
