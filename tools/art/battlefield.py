"""Battle field for the vale, seen from above at three quarters, 384x216 (x5 = 1920x1080).

Four planes, in three layers:
  back   sky, far hills and the coast, veiled by haze: small, pale, little contrast;
  ground the meadow in perspective, with the enemies' clearing (feet around y 116) and the
         party's grass below (feet around y 184-192); details get bigger and darker towards
         the viewer, and everything standing casts a soft cold shadow down and to the right;
  front  transparent, drawn over the units: big dark bushes, a branch and tall grass, cut by
         the edges of the screen. Two frames: the grass and the leaves move in the wind.
Light is warm from the top left; shadows are cold. Standard library only."""
import functools
import math
import random

from common import PNoise, bayer, fbm, grid, ramp_pick

W, H = 384, 216
HORIZON = 62            # where the meadow starts
SHADOW = 'l'            # the cold shadow colour, dithered


def speck(x, y, seed):
    """A fixed pseudo-random value in 0..1 per pixel: scattered texture with no grid."""
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff


def depth(y):
    """0 at the horizon, 1 at the bottom edge."""
    return max(0.0, min(1.0, (y - HORIZON) / (H - HORIZON)))


def world(x, y):
    """Screen to ground coordinates: far rows are squeezed, so a pattern laid on the ground
    shrinks towards the horizon."""
    t = depth(y)
    z = 1 / (t + 0.18)
    return (x - W / 2) * z * 0.25 + 400, z * 40


# ---------- back: sky, hills, coast ----------

def back():
    g = grid(W, H)
    sky_soft(g, 3, bottom=HORIZON + 2)
    return far_planes(g)


def far_planes(g):
    """Everything beyond the meadow but the sky: mountains, the sea, the hills, a far wood."""
    # far mountains, almost lost in the haze: lit faces to the left, shaded to the right
    peaks = [(-10, 26, 50), (40, 32, 40), (96, 22, 60), (170, 30, 46), (236, 20, 70), (318, 28, 52), (380, 24, 44)]
    rough = PNoise(W * 2, 8, 5)
    for x in range(W):
        best, face = 99, 0
        for (px, py, hw) in peaks:
            yt = py + abs(x - px) * (26 / hw) + (rough(x, 0) - 0.5) * 5 + (rough(x * 3, 7) - 0.5) * 2.5
            if yt < best:
                best, face = yt, (1 if x > px else -1)
        for y in range(int(best), 50):
            if face < 0:
                g[y][x] = '5' if y < best + 1.5 or (y < best + 5 and speck(x, y, 12) < 0.3) else 'C'
            else:
                g[y][x] = '4' if y < best + 1 or (y < best + 4 and speck(x, y, 13) < 0.25) else '4' if speck(x, y, 16) < 0.22 else 'C'
    # the sea, far off on the right, with glints
    for y in range(44, 52):
        for x in range(214 - (y - 44) * 3, 300 + (y - 44) * 3):
            g[y][x] = 'D' if y < 47 else ramp_pick((y - 47) / 5, x, y, [0.5], 'Dd', 0.2)
            if speck(x, y, 7) < 0.05:
                g[y][x] = 'W'
    # rolling hills nearer: greener, the top part still veiled
    mid = profile(6, 52, 10, spacing=(28, 52), width=(20, 38), wobble=1.5)
    for x in range(W):
        top = int(mid[x] - max(0, 110 - x) * 0.07)
        dip = max(0.0, 1 - ((x - 257) / 24) ** 2)               # a saddle in the hills, the sea in it
        top = int(top + (54 - top) * dip ** 0.6) if dip else top
        for y in range(top, HORIZON + 2):
            if y < top + 1:
                g[y][x] = 'J'
            elif y < top + 6 and speck(x, y, 14) < 0.6 - (y - top) * 0.1:
                g[y][x] = 'D'                                     # haze on the far slopes
            else:
                g[y][x] = 'j' if speck(x, y, 15) > 0.15 else 'J'
    # a far wood along the foot of the hills: little round crowns, blue-green with haze
    r2 = random.Random(9)
    crowns = []
    for x in clumps(r2, ((232, 282),)):                       # the wood stands on the meadow's far edge
        crowns.append((x, planes(VALE)[0][max(0, min(W - 1, int(x)))] - 4 + r2.uniform(-1.5, 1.5), r2.uniform(2.2, 3.8)))
    puffs(g, crowns, 9, keys='JdVVV')
    # birds far away
    for (bx, by) in ((150, 22), (158, 19), (164, 24), (262, 30)):
        g[by][bx - 1] = g[by][bx + 1] = 'l'
        g[by - 1][bx - 2] = g[by - 1][bx + 2] = 'l'
    return g


# ---------- ground: the meadow in perspective ----------

def clearing(x, y):
    """How bare the ground is at a screen pixel: > 0 inside the trodden clearing."""
    wx, wz = world(x, y)
    ex, ez = world(W / 2, 112)
    n = PN_EDGE(wx * 0.6, wz * 0.6) - 0.5
    d = math.hypot((wx - ex) / 46, (wz - ez) / 30)
    return 1 - d + n * 0.9                     # no path out of it: on the ground it read as a straight line


PN_EDGE = fbm(1024, 51, ((24, .5), (12, .3), (6, .2)))
PN_LUSH = fbm(1024, 52, ((40, .45), (20, .3), (10, .15), (5, .1)))
PN_SOIL = fbm(1024, 53, ((10, .5), (5, .3), (2, .2)))


# ---------- the meadow in overlapping planes ----------
# A field is never flat: it rolls away in swells, each one hiding the foot of the next. The
# meadow is drawn as three planes whose edges are profiles of bumps of different heights, and
# the planes blend into each other in patches across each edge, so no edge runs across the
# picture as a line.

def profile(seed, base, height, spacing=(30, 62), width=(22, 44), wobble=1.2):
    """A skyline of bumps, one value per screen column: base minus a rise of up to `height`,
    bell-shaped bumps of their own widths and heights, and a small wobble on top."""
    r = random.Random(seed)
    bumps, c = [], -40.0
    while c < W + 40:
        bumps.append((c, r.uniform(*width), r.uniform(0.3, 1.0) * height))
        c += r.uniform(*spacing)
    nz = PNoise(W * 2, 16, seed)
    return [base - max(h * max(0.0, 1 - ((x - c) / w) ** 2) ** 2 for c, w, h in bumps)
            + (nz(x, 0) - 0.5) * 2 * wobble for x in range(W)]


@functools.lru_cache(maxsize=None)
def planes(seed):
    """The meadow's far edge and the two edges between its planes, per screen column."""
    return (profile(seed, HORIZON, 9, wobble=0.8),
            profile(seed + 1, 90, 8),
            profile(seed + 2, 147, 13, spacing=(36, 70), width=(28, 52)))


PN_BLEND = fbm(1024, 58, ((10, .5), (5, .3), (2, .2)))


def plane_of(pl, x, y):
    """(plane, tone): plane 0 is the far one, 1 the middle, 2 the near one; tone is a shift for
    the grass value. The planes do not meet on a line: round each edge they reach into each
    other in tongues and patches, different in every column, and across some sixteen rows the
    top of the nearer plane pales and the foot of the farther one deepens, so one tone gives way
    to the next the way grass does."""
    j = (PN_BLEND(x * 0.7, y * 1.3) - 0.5) * 26 + (speck(x, y, 59) - 0.5) * 3
    p, tone = 0, 0.0
    for k, f in ((1, 1.0), (2, 1.2)):
        d = y + j * f - pl[k][x]
        if d >= 0:
            p = k
            if d < BLEND_ROWS:
                tone = 0.14 * (1 - d / BLEND_ROWS)            # the nearer plane's top, paler
        elif d > -BLEND_ROWS:
            tone = -0.1 * (1 + d / BLEND_ROWS)                # the farther plane's foot, deeper
    return p, tone


BLEND_ROWS = 7


def clumps(r, gaps=()):
    """Where the crowns of a far wood stand: in clumps of some 25-70 pixels with open meadow
    between them, never in one even row; none inside gaps ((x0, x1), ...)."""
    xs, x = [], r.uniform(-8, 6)
    while x < W + 4:
        end = x + r.uniform(25, 70)
        while x < end:
            if not any(a < x < b for a, b in gaps):
                xs.append(x)
            x += r.uniform(3, 5.5)
        x += r.uniform(10, 24)
    return xs


def paint_meadow(g, pl, key):
    """The meadow from its own wavy far edge down, key(x, y) giving each pixel's grass."""
    for y in range(int(min(pl[0])), H):
        for x in range(W):
            if y >= pl[0][x]:
                g[y][x] = key(x, y)


def edge_bushes(g, pl, k, xs, seed, size):
    """Bushes sitting on the edge k between two planes: they break its line."""
    r = random.Random(seed)
    for x in xs:
        y = pl[k][x] if k else pl[0][x]
        rad = r.uniform(*size)
        blobs = [(x + r.uniform(-rad, rad) * 0.9, y - rad * r.uniform(0.3, 0.7), rad * r.uniform(0.6, 0.95))
                 for _ in range(3)] + [(x, y - rad * 0.55, rad)]
        shadow(g, x + rad, y + 0.5, rad * 1.3, 1.2 + rad * 0.15)
        puffs(g, blobs, seed + x, keys='JjIig' if k == 2 else 'jhIil')


VALE = 61               # the Vale field's planes


def grass_key(x, y):
    """Meadow colour: the near plane dark and saturated, the far one pale and flat."""
    t = depth(y)
    wx, wz = world(x, y)
    v = PN_LUSH(wx, wz)
    p, tone = plane_of(planes(VALE), x, y)
    v += tone
    if p == 0:
        return ramp_pick(v, x, y, [0.45], 'jJ', 0.06)
    if p == 1:
        return ramp_pick(v, x, y, [0.36, 0.5, 0.62], 'IjjJ', 0.05)
    return ramp_pick(v - (t - 0.55) * 0.25, x, y, [0.3, 0.42, 0.56], 'iIhj', 0.05)


def soil_key(x, y, v):
    wx, wz = world(x, y)
    s = PN_SOIL(wx, wz)
    keys = 'zXZ' if depth(y) > 0.2 else 'XZZ'
    return ramp_pick(s - (v > 0.5) * 0.05, x, y, [0.38, 0.62], keys, 0.06)


def shadow(g, cx, cy, rx, ry, strength=1.0):
    """A soft cold ellipse cast down and to the right, dithered thinner at the rim."""
    for y in range(int(cy - ry) - 1, int(cy + ry) + 2):
        for x in range(int(cx - rx) - 1, int(cx + rx) + 2):
            if not (0 <= x < W and 0 <= y < H):
                continue
            d = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2
            if d < 1 and bayer(x, y) < (1 - d) * 1.6 * strength:
                c = g[y][x]
                if c in 'JjhIZXEzf':
                    g[y][x] = {'J': 'I', 'j': 'I', 'h': 'i', 'I': 'i', 'Z': 'z', 'X': 'z',
                               'E': 'e', 'z': 'l', 'f': 'e'}[c] if d > 0.35 else SHADOW if c in 'Iiz' else {
                        'J': 'i', 'j': 'i', 'h': 'i', 'I': SHADOW, 'Z': 'z', 'X': 'l', 'E': 'e',
                        'z': SHADOW, 'f': 'e'}[c]


def put(g, x, y, rows, keymap=None):
    for dy, row in enumerate(rows):
        for dx, c in enumerate(row):
            if c != '.' and 0 <= x + dx < W and 0 <= y + dy < H:
                g[y + dy][x + dx] = keymap.get(c, c) if keymap else c


# small things laid on the ground; their bottom row stands on the given y
STONE = ['.3W.', '3352', '2221']
STONE_BIG = ['..434..', '.43542.', '4354432', '3333222', '.22211.']
MUSHROOM = ['.NqN.', 'NqwqN', '..w..', '..w..']
MUSHROOM_S = ['NqN', '.w.']
FLOWER = {'W': 'L', 'q': 'L', 'v': 'L', 'L': 'q'}


def tree(g, cx, base, scale, seed):
    """A tree with a round crown on a short trunk, size by depth; returns nothing."""
    r = random.Random(seed)
    th, tw = int(8 * scale), max(2, int(3 * scale))
    for y in range(base - th, base):
        for x in range(cx - tw // 2, cx - tw // 2 + tw):
            if 0 <= x < W:
                g[y][x] = 'u' if x == cx - tw // 2 else 'U' if x < cx + tw // 2 - 1 else 'n'
    rad = 9 * scale
    blobs = [(cx, base - th - rad * 0.7, rad), (cx - rad * 0.7, base - th - rad * 0.2, rad * 0.7),
             (cx + rad * 0.7, base - th - rad * 0.25, rad * 0.75), (cx + r.uniform(-2, 2), base - th - rad * 1.4, rad * 0.65)]
    puffs(g, blobs, seed, keys='JjIil', outline='m')


def puffs(g, blobs, seed, dark=0.0, keys='JjIil', outline=None, fruit=0):
    """Round foliage from overlapping puffs, lit from the top left, darker underneath."""
    r = random.Random(seed)
    owner = {}
    for (cx, cy, rad) in blobs:
        for y in range(int(cy - rad) - 1, int(cy + rad) + 2):
            for x in range(int(cx - rad) - 1, int(cx + rad) + 2):
                dx, dy = x - cx + .5, y - cy + .5
                d = math.hypot(dx, dy)
                if d <= rad and 0 <= x < W and 0 <= y < H:
                    owner[(x, y)] = (dx / rad, dy / rad, d / rad)
    for (x, y), (nx, ny, d) in owner.items():
        v = -nx * .55 - ny * .8 - dark + (bayer(x, y) - .5) * .35
        if d > .86 and ny > .1:
            c = keys[3]
        elif v > .5:
            c = keys[0]
        elif v > .1:
            c = keys[1]
        elif v > -.35:
            c = keys[2]
        elif v > -.7:
            c = keys[3]
        else:
            c = keys[4]
        g[y][x] = c
    if outline:
        for (x, y) in list(owner):
            for ddx, ddy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                p = (x + ddx, y + ddy)
                if p not in owner and 0 <= p[0] < W and 0 <= p[1] < H:
                    g[p[1]][p[0]] = outline
    pts = list(owner.items())
    for _ in range(fruit):
        (x, y), (nx, ny, d) = r.choice(pts)
        if d < .8 and ny < .3:
            g[y][x] = 'W'
    return owner


def ground():
    g = back()
    r = random.Random(11)
    # the meadow, then the bare earth in relief over it
    pl = planes(VALE)
    paint_meadow(g, pl, grass_key)
    haze(g, top=pl[0])
    earth(g, clearing, grass_key, 11)
    # grass tufts: blades, bigger and darker near the viewer
    for _ in range(1800):
        x, y = r.randrange(W), r.randrange(HORIZON + 2, H)
        t = depth(y)
        if r.random() > t * 1.1 + 0.1 or clearing(x, y) > 0:
            continue
        base = g[y][x]
        dark = {'J': 'j', 'j': 'I', 'h': 'I', 'I': 'i', 'i': 'g'}.get(base)
        if not dark:
            continue
        n = 1 + int(t * 3)
        for k in range(-n, n + 1, 2):
            for hgt in range(1 + int(t * 3 * (1 - abs(k) / (n + 1)))):
                yy, xx = y - hgt, x + k + (hgt if k > 0 and hgt > 1 else -hgt if k < 0 and hgt > 1 else 0) // 2
                if 0 <= xx < W and HORIZON <= yy < H:
                    g[yy][xx] = dark
        if t > 0.5 and r.random() < 0.25:
            g[y - int(t * 3)][x] = 'j' if dark in 'iI' else 'J'   # the sunlit tip
    # flowers in clusters, away from where the units stand: a meadow in flower
    for _ in range(110):
        cx, cy = r.randrange(W), r.randrange(HORIZON + 6, H)
        if 150 < cy < 200 and 80 < cx < 280 or clearing(cx, cy) > -0.1:
            continue
        t = depth(cy)
        col = r.choice('WLqvW')
        for _ in range(3 + int(t * 6)):
            x, y = cx + r.randint(-int(4 + t * 8), int(4 + t * 8)), cy + r.randint(-int(1 + t * 3), int(1 + t * 3))
            if 0 <= x < W and HORIZON < y < H - 1 and clearing(x, y) < 0:
                g[y][x] = col
                if t > 0.45:
                    if x + 1 < W:
                        g[y][x + 1] = col if col != 'W' else 'L'
                    g[y + 1][x] = 'i'
    things = []        # (base y, draw function): drawn from far to near
    # mid-distance trees on the sides, with their shadows
    for (cx, by, sc, seed) in ((26, 84, 1.0, 1), (54, 78, 0.8, 2), (334, 82, 1.0, 3), (362, 88, 1.15, 4), (300, 72, 0.7, 5)):
        things.append((by, lambda g, cx=cx, by=by, sc=sc, seed=seed: (
            shadow(g, cx + 8 * sc, by + 1, 13 * sc, 3.5 * sc), tree(g, cx, by, sc, seed))))
    # a fence going back to the right, smaller as it goes, a rail come loose
    def old_fence(g):                                 # what is left of a fence: two short runs and a gap
        fence(g, [(300, 110), (315, 107), (330, 108)], 31, broken=1, thick=True, sag=1.6)
        fallen_post(g, 339, 112, 10)
        fence(g, [(354, 105), (368, 104), (382, 106)], 32, thick=True, sag=2.2)
    things.append((110, old_fence))
    # a fallen log with mushrooms, on the left, between the planes
    def log(g):
        x0, y0 = 40, 128
        shadow(g, x0 + 22, y0 + 2, 22, 3)
        for k in range(40):
            for j in range(7):
                yy = y0 - 6 + j + k // 10
                xx = x0 + k
                if 0 <= xx < W:
                    g[yy][xx] = 'n' if j < 2 else 'U' if j < 5 else 'u'
                    if j in (2, 4) and speck(xx, yy, 9) < 0.3:
                        g[yy][xx] = 'u'
        for j in range(7):                               # the cut end, with rings
            for i in range(-3, 4):
                if (i * i) / 9 + ((j - 3) ** 2) / 12 <= 1:
                    g[y0 - 6 + j + 3][x0 + 40 + i] = 'E' if (abs(i) + abs(j - 3)) % 3 else 'e'
        put(g, x0 + 6, y0 - 9, MUSHROOM)
        put(g, x0 + 13, y0 - 7, MUSHROOM_S)
        put(g, x0 + 30, y0 - 5, MUSHROOM_S)
        for k in range(0, 40, 3):                        # moss on top
            g[y0 - 6 + k // 10][x0 + k] = 'I' if k % 2 else 'j'
    things.append((128, log))
    # stones with their shadows, bigger near the viewer
    for (sx, sy, big) in ((118, 92, 0), (262, 132, 0), (300, 140, 1), (88, 150, 1), (330, 112, 0), (160, 76, 0), (232, 84, 0)):
        rows = STONE_BIG if big else STONE
        things.append((sy, lambda g, sx=sx, sy=sy, rows=rows: (
            shadow(g, sx + len(rows[0]) * 0.8, sy, len(rows[0]) * 0.7, 1.6), put(g, sx, sy - len(rows), rows))))
    # mushrooms in the grass on the right
    things.append((160, lambda g: (put(g, 342, 156, MUSHROOM), put(g, 350, 158, MUSHROOM_S))))
    for _, draw in sorted(things, key=lambda t: t[0]):
        draw(g)
    return g


# ---------- the Vale's fields in depth: earth with relief, haze, crooked fences, skies ----------

PN_FINE = fbm(1024, 54, ((8, .5), (4, .3), (2, .2)))
PN_RELIEF = fbm(1024, 55, ((18, .55), (9, .3), (4, .15)))
UNITS = ((100, 92, 284, 142), (80, 160, 304, 205))   # where enemies and the party stand: kept calm


def calm(x, y):
    return any(x0 <= x <= x1 and y0 <= y <= y1 for x0, y0, x1, y1 in UNITS)


def earth(g, bare, grass_at, seed, y0=HORIZON):
    """Bare ground where bare(x, y) > 0, drawn as trodden earth with relief: the surface lit from
    the top left, darker in its hollows, a frayed edge where the grass grows in, the turf's dark
    lip along the far side, tufts and a few grass islands inside, pebbles away from the units.
    grass_at(x, y) gives the meadow's own colour, for the islands and the frayed edge.
    The worn grass is drawn in '0' and '9' and the tufts' roots in '8': the same colours as J, j
    and I by day, so that a night can light them on their own (scenes.NIGHT_FIELD)."""
    r = random.Random(seed)
    soil, worn = {}, {}
    for y in range(y0, H):
        t = depth(y)
        for x in range(W):
            v = bare(x, y)
            if v < -0.2:
                continue
            wx, wz = world(x, y)
            fine = PN_FINE(wx * 3, wz * 3)
            v += (fine - 0.5) * 0.18 + (PN_FINE(wx * 0.7 + 300, wz * 0.7) - 0.5) * 0.5
            if v <= 0.0:
                continue
            spot = PN_FINE(wx * 4 + 151, wz * 4)
            if v < 0.4:                                       # worn grass, yellowing, earth showing in specks
                if spot < 0.3 + v * 0.9:
                    pale = spot < 0.12 + v * 1.3                  # nearer the earth: the night shows it paler
                    worn[(x, y)] = 'Z' if spot < 0.06 + v * 0.7 else ('0' if pale else 'J') if t < 0.6 else ('9' if pale else 'j')
                continue
            if v < 0.55 and PN_FINE(wx * 2 + 77, wz * 2) > 0.72 and not calm(x, y):
                continue                                      # an island of grass left standing
            hx = PN_RELIEF(wx + 1, wz) - PN_RELIEF(wx - 1, wz)
            hz = PN_RELIEF(wx, wz + 1) - PN_RELIEF(wx, wz - 1)
            bank = bare(x, min(H - 1, y + 3)) - bare(x, max(y0, y - 3))
            lit = 0.52 + (hx * 0.6 + hz * 0.6) * 3.5 + (PN_SOIL(wx, wz) - 0.5) * 0.3 + (0.1 if t < 0.2 else 0)
            lit += max(-0.2, min(0.2, bank * 1.6))            # a shallow bowl: the far bank lit, the near one not
            lit += 0.08 if v < 0.15 else 0                    # the worn rim catches the light
            soil[(x, y)] = ramp_pick(lit, x, y, [0.3, 0.6, 0.86], 'zXZE', 0.05)
    darker = {'E': 'Z', 'Z': 'X', 'X': 'z', 'z': 'z'}
    lighter = {'z': 'X', 'X': 'Z', 'Z': 'E', 'E': 'E'}
    for (x, y), c in list(soil.items()):                      # a hollow lit from the top left:
        k = 2 + int(depth(y) * 3)
        if (x - 1, y) not in soil or (x - 1, y - 1) not in soil:
            soil[(x, y)] = 'u' if speck(x, y, seed + 4) < 0.55 else 'z'   # the bank's edge, in deep shade
        elif any((x - i, y - (i + 1) // 2) not in soil for i in range(1, k + 1)):
            soil[(x, y)] = darker[darker[c]]                  # in the shade of its own bank
        elif any((x + i, y + (i + 1) // 2) not in soil for i in range(1, k)):
            soil[(x, y)] = lighter[c]                         # the far bank, facing the light
    for (x, y), c in worn.items():
        g[y][x] = c
    for (x, y), c in soil.items():
        g[y][x] = c
    for (x, y) in soil:
        if (x, y - 1) not in soil and y - 1 >= y0:
            if speck(x, y, seed + 3) < 0.6:
                g[y][x] = 'z'                                 # the turf's shadow on the far side
            if (x, y + 1) in soil and depth(y) > 0.3:
                g[y + 1][x] = 'z' if speck(x, y, seed) < 0.5 else g[y + 1][x]
            above = g[y - 1][x]
            g[y - 1][x] = {'J': 'j', 'j': 'I', 'H': 'j', 'h': 'I', '0': '9', '9': '8'}.get(above, above)
        elif (x, y + 1) not in soil and y + 1 < H and speck(x, y, seed + 1) < 0.55:
            hgt = 1 + int(speck(x, y, seed + 2) * (1 + depth(y) * 3))
            for k in range(hgt):                              # blades leaning in over the near edge
                if (x, y - k) in soil:
                    g[y - k][x] = grass_at(x, y + 1) if k < hgt - 1 else 'j'
    pts = list(soil)
    for _ in range(int(len(pts) / 60)):                       # tufts on the earth
        x, y = r.choice(pts)
        if calm(x, y) or bare(x, y) > 0.75:
            continue
        n = 1 + int(depth(y) * 2)
        for k in range(-n, n + 1, 2):
            for hgt in range(1 + int(depth(y) * 3 * (1 - abs(k) / (n + 1))) + 1):
                if (x + k, y - hgt) in soil:
                    g[y - hgt][x + k] = '8' if hgt == 0 else 'j' if hgt > 1 else 'h'   # '8' is I by day
    for _ in range(int(len(pts) / 170)):                      # pebbles, lit on top, a cold shadow
        x, y = r.choice(pts)
        if calm(x, y) or depth(y) < 0.25:
            continue
        rows = ['.4.', '432', '.2m'] if depth(y) < 0.55 else ['.44.', '4532', '3221', '.mm.']
        shadow(g, x + len(rows[0]), y + 1, len(rows[0]) * 0.8, 1.2)
        put(g, x, y - len(rows) + 1, rows)
    return soil


def haze(g, top=None, rows=9, keys='D'):
    """The far meadow paler and cooler towards its far edge (top, per column; the horizon if
    None): a thinning dither of haze, deeper in some places than others."""
    nz = PNoise(W * 2, 24, 57)
    for x in range(W):
        y0 = int(math.ceil(top[x])) if top else HORIZON
        n = rows * (0.6 + 0.8 * nz(x, 0))
        for y in range(y0, min(H, y0 + int(n) + 1)):
            a = 1 - (y - y0) / n
            c = g[y][x]
            if c in 'JjhIiHg' and bayer(x, y) < a * 0.55:
                g[y][x] = keys[0] if c in 'JjH' else 'j' if c in 'h' else 'J'


def fence(g, pts, seed, broken=None, thick=False, sag=1.0):
    """A field fence along pts, far to near or near to far: posts that lean a little and differ
    in height, rails that sag between them, grass at the foot of each post, and on segment
    `broken` the upper rail come loose, its far end down in the grass. thick: posts two pixels
    wide at any distance; sag: how far the rails bow."""
    r = random.Random(seed)
    posts = []
    for (fx, fy) in pts:
        t = depth(fy)
        hgt = max(3, int(4 + t * 10) + r.randint(-1, 1))
        lean = r.choice((-1, 0, 0, 1))
        x, y = int(fx), int(fy)
        shadow(g, x + 3, y + 1, 3 + t * 3, 1.2)
        for k in range(hgt):
            xx = x + round(lean * k / hgt)
            if 0 <= xx < W:
                g[y - k][xx] = 'U' if k else 'u'
                if (t > 0.3 or thick) and xx + 1 < W:
                    g[y - k][xx + 1] = 'u'
        if 0 <= x + lean < W:
            g[y - hgt][x + lean] = 'n'
        for dx in (-1, 1, 2):                                 # grass at its foot
            for k in range(1 + int(t * 2)):
                if 0 <= x + dx < W and speck(x + dx, y, seed) < 0.8:
                    g[y - k][x + dx] = 'I' if k == 0 else 'j'
        posts.append((x, y, hgt, lean))
    for i in range(len(posts) - 1):
        (x0, y0, h0, l0), (x1, y1, h1, l1) = posts[i], posts[i + 1]
        sag_px = (0.6 + depth(max(y0, y1)) * 1.6) * sag
        for rail in (0.35, 0.75):
            a = (x0 + l0 * rail, y0 - h0 * rail)
            b = (x1 + l1 * rail, y1 - h1 * rail)
            loose = broken == i and rail > 0.5
            if loose:
                b = (x0 + (x1 - x0) * 0.85, y0 + (y1 - y0) * 0.85)   # come down to the grass
            n = max(2, int(abs(b[0] - a[0]) + abs(b[1] - a[1])) * 2)
            for k in range(n + 1):
                f = k / n
                rx = a[0] + (b[0] - a[0]) * f
                ry = a[1] + (b[1] - a[1]) * f + (0 if loose else sag_px * math.sin(math.pi * f))
                if 0 <= int(rx) < W and 0 <= int(ry) < H:
                    g[int(ry)][int(rx)] = 'n' if rail > 0.5 else 'U'


def fallen_post(g, x, y, n=8):
    """A fence post lying in the grass, lit along its top, a short shadow under it."""
    shadow(g, x + n / 2 + 1, y + 1, n / 2 + 1, 1.2)
    for k in range(n):
        if 0 <= x + k < W:
            g[y - 1][x + k] = 'n' if k < n - 1 else 'U'
            g[y][x + k] = 'U' if k else 'u'
    if 0 <= x + n < W:
        g[y][x + n] = 'I'


def sky_soft(g, seed, bottom=HORIZON, clouds=5, where=None):
    """A day sky with no bands: deep blue at the top easing to pale near the land, the
    steps dithered wide, and cumulus clouds of several puffs, lit from the top left, their
    undersides flat and cool. Paints the pixels where(x, y) allows (all of them by default)."""
    mask = {(x, y) for y in range(bottom) for x in range(W) if where is None or where(x, y)}
    ok = lambda x, y: (x, y) in mask
    for y in range(bottom):
        for x in range(W):
            if ok(x, y):
                v = y / (bottom * 0.85) + (bayer(x, y) - 0.5) * 0.22 + (speck(x // 6, y // 3, seed) - 0.5) * 0.04
                g[y][x] = 'B' if v < 0.24 else 'c' if v < 0.84 else 'C'
    r = random.Random(seed)
    for i in range(clouds):
        cx, base, wdt = r.randrange(10, W - 10), r.randrange(10, 30), r.randrange(26, 70)
        cloud(g, cx, base, wdt, seed * 7 + i, ok)


def cloud(g, cx, base, wdt, seed, ok):
    r = random.Random(seed)
    n = max(3, wdt // 9)
    blobs = []
    for i in range(n):
        f = (i + 0.5) / n
        rad = 3 + 6 * math.sin(math.pi * f) * r.uniform(0.7, 1.1)
        blobs.append((cx - wdt / 2 + wdt * f + r.uniform(-2, 2), base - rad * 0.55, rad))
    for y in range(int(base - 14), int(base) + 1):
        for x in range(int(cx - wdt / 2 - 8), int(cx + wdt / 2 + 8)):
            if not (0 <= x < W and 0 <= y < H) or not ok(x, y):
                continue
            best = None
            for (bx, by, rad) in blobs:
                d = math.hypot(x - bx, (y - by) * 1.2) / rad
                if d < 1 and (best is None or d < best[0]):
                    best = (d, (x - bx) / rad, (y - by) / rad)
            if not best:
                continue
            d, nx, ny = best
            v = -nx * 0.45 - ny * 0.85 + (bayer(x, y) - 0.5) * 0.3
            c = 'W' if v > 0.15 else '5' if v > -0.35 else 'C'
            if y >= base - 1:
                c = 'C' if bayer(x, y) < 0.6 else '5'
            g[y][x] = c


def sky_night_soft(g, moon, seed, bottom=HORIZON, where=None):
    """A night sky: black easing to deep blue over the hills, stars of three sizes, thicker up
    high, a crescent moon with a faint halo."""
    mask = {(x, y) for y in range(bottom) for x in range(W) if where is None or where(x, y)}
    ok = lambda x, y: (x, y) in mask
    for y in range(bottom):
        for x in range(W):
            if ok(x, y):
                v = y / (bottom * 0.9) + (bayer(x, y) - 0.5) * 0.24
                g[y][x] = 'K' if v < 0.3 else 'b' if v < 0.75 else 'B'
    r = random.Random(seed)
    mx, my = moon
    for _ in range(190):
        x, y = r.randrange(W), int(r.random() ** 1.6 * (bottom - 8))
        if not ok(x, y) or g[y][x] not in 'Kb' or math.hypot(x - mx, y - my) < 14:
            continue
        k = r.random()
        g[y][x] = 'W' if k < 0.12 else '4' if k < 0.5 else '3'
        if k < 0.04:                                          # a bright one, with a small cross
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if 0 <= x + dx < W and 0 <= y + dy < H and g[y + dy][x + dx] in 'Kb':
                    g[y + dy][x + dx] = '3'
    for y in range(my - 14, my + 15):
        for x in range(mx - 14, mx + 15):
            if not (0 <= x < W and 0 <= y < H) or not ok(x, y):
                continue
            d = math.hypot(x - mx, y - my)
            cut = math.hypot(x - mx - 3, y - my + 2)
            if d < 6 and cut > 5:
                g[y][x] = 'W' if d < 4.6 else '5'
            elif d < 6:
                g[y][x] = 'b'
            elif d < 13 and bayer(x, y) < (13 - d) / 16 and g[y][x] in 'Kb':
                g[y][x] = 'B' if d < 9 else 'b'


def fireflies(g, pts):
    """Fireflies over the grass at night: a lemon point with a soft green glow round it."""
    for (x, y) in pts:
        for dy in range(-2, 3):
            for dx in range(-2, 3):
                d = abs(dx) + abs(dy)
                if 0 <= x + dx < W and 0 <= y + dy < H and 0 < d <= 3:
                    if d == 1:
                        g[y + dy][x + dx] = 'H'
                    elif bayer(x + dx, y + dy) < 0.5:
                        g[y + dy][x + dx] = 'h'
        g[y][x] = 'L'


# ---------- front: dark, big, cut by the edges ----------

def front(frame=0):
    g = grid(W, H)
    sway = (0, 1)[frame]
    # a branch hanging in from the top left corner
    for x in range(0, 70):
        y = int(2 + x * 0.12 + math.sin(x * 0.15) * 1.5)
        for k in range(3 if x < 30 else 2):
            g[y + k][x] = 'u' if k == 0 else 'U'
    leaves = [(8, 8, 10), (22, 5, 9), (36, 12, 8), (50, 10, 7), (62, 16, 6), (16, 18, 8), (44, 22, 6)]
    puffs(g, [(x + sway * (x // 30), y + sway * (x // 40), rr) for (x, y, rr) in leaves], 21,
          dark=0.25, keys='IiigK', outline='m')
    # bushes in the bottom corners
    puffs(g, [(10, 200, 26), (40, 210, 20), (0, 172, 20), (66, 214, 12)], 22, dark=0.35, keys='IiggK', outline='m', fruit=6)
    puffs(g, [(378, 196, 26), (350, 210, 18), (384, 168, 16), (328, 216, 10)], 23, dark=0.35, keys='IiggK', outline='m')
    # a rock at the bottom left, half in the bush
    for y in range(194, H):
        for x in range(56, 96):
            u, v = (x - 76) / 20, (y - 216) / 22
            if u * u + v * v < 1 and g[y][x] == '.':
                lit = -u * 0.5 - v * 0.2 + (speck(x, y, 3) - 0.5) * 0.3
                g[y][x] = '3' if lit > 0.55 else '2' if lit > 0.15 else '1' if lit > -0.2 else 'm'
    # tall grass along the bottom, swaying
    r = random.Random(24)
    for _ in range(70):
        x = r.choice([r.randrange(0, 110), r.randrange(290, W)])
        hgt = r.randint(8, 20)
        lean = r.choice((-1, 1))
        for k in range(hgt):
            bend = (k * k * (lean + sway * 0.6)) / (hgt * 6)
            xx, yy = int(x + bend), H - 1 - k
            if 0 <= xx < W:
                g[yy][xx] = 'g' if k < hgt * 0.5 else 'i' if k < hgt - 2 else 'I'
    # two butterflies over the grass, wings open and shut
    for (bx, by, col) in ((118, 150, 'L'), (300, 126, 'W')):
        bx += frame * 2
        by -= frame
        wings = ['x.x', '.m.'] if frame == 0 else ['.x.', '.m.']
        for dy, row in enumerate(wings):
            for dx, c in enumerate(row):
                if c != '.':
                    g[by + dy][bx + dx] = col if c == 'x' else c
    return g


# ---------- shadows under the units, drawn by the engine ----------

def unit_shadow(w, h):
    """A soft cold ellipse for under a unit, pulled a little to the right (light from the top left).
    '.' is transparent, so the dither lets the ground show through."""
    g = grid(w, h)
    cx, cy = w / 2 + 0.5, h / 2
    for y in range(h):
        for x in range(w):
            d = ((x + .5 - cx) / (w / 2)) ** 2 + ((y + .5 - cy) / (h / 2)) ** 2
            if d < 1 and bayer(x, y) < (1 - d) * 2.2:
                g[y][x] = SHADOW
    return g


def target_ring(frame):
    """A warm ring on the ground under the chosen target, 28x8; the two frames swap the dither
    and brighten the front, so it pulses."""
    w, h = 28, 8
    g = grid(w, h)
    cx, cy = w / 2, h / 2
    for y in range(h):
        for x in range(w):
            d = math.hypot((x + .5 - cx) / (w / 2), (y + .5 - cy) / (h / 2))
            if 0.62 < d < 1:
                front = y >= h / 2
                if d > 0.8:
                    g[y][x] = 'Y' if front or (x + y + frame) % 2 else '.'
                elif (x + y + frame) % 2 == 0:
                    g[y][x] = ('L' if frame else 'Y') if front else 'O'
    return g


def shadows():
    return {'shadow_party': unit_shadow(16, 5), 'shadow_enemy': unit_shadow(24, 6)}
