"""Battle field for the vale, seen from above at three quarters, 384x216 (x5 = 1920x1080).

Four planes, in three layers:
  back   sky, far hills and the coast, veiled by haze: small, pale, little contrast;
  ground the meadow in perspective, with the enemies' clearing (feet around y 116) and the
         party's grass below (feet around y 184-192); details get bigger and darker towards
         the viewer, and everything standing casts a soft cold shadow down and to the right;
  front  transparent, drawn over the units: big dark bushes, a branch and tall grass, cut by
         the edges of the screen. Two frames: the grass and the leaves move in the wind.
Light is warm from the top left; shadows are cold. Standard library only."""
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
    r = random.Random(3)
    for y in range(HORIZON + 2):
        for x in range(W):
            g[y][x] = ramp_pick(1 - y / 40, x, y, [0.25, 0.6], 'CcB', 0.1)
    # clouds: soft, lit from the top left
    for (cx, cy, cw) in ((60, 9, 58), (205, 5, 44), (310, 13, 76), (380, 4, 30)):
        for y in range(cy - 6, cy + 5):
            for x in range(cx - cw // 2, cx + cw // 2):
                d = ((x - cx) / (cw / 2)) ** 2 + ((y - cy) / 5) ** 2 + math.sin(x * 0.4 + cy) * 0.15
                if d < 1 and 0 <= y < H and 0 <= x < W:
                    g[y][x] = 'W' if y < cy - 1 or (d < 0.3 and y < cy + 1) else '5'
    # far mountains, almost lost in the haze: lit faces to the left, shaded to the right
    peaks = [(-10, 26, 50), (40, 32, 40), (96, 22, 60), (170, 30, 46), (236, 20, 70), (318, 28, 52), (380, 24, 44)]
    rough = PNoise(W * 2, 8, 5)
    for x in range(W):
        best, face = 99, 0
        for (px, py, hw) in peaks:
            yt = py + abs(x - px) * (26 / hw) + (rough(x, 0) - 0.5) * 3
            if yt < best:
                best, face = yt, (1 if x > px else -1)
        for y in range(int(best), 50):
            if face < 0:
                g[y][x] = '5' if y < best + 1.5 or (y < best + 5 and speck(x, y, 12) < 0.3) else 'C'
            else:
                g[y][x] = '4' if y < best + 1 or (y < best + 4 and speck(x, y, 13) < 0.25) else 'C'
    # the sea, far off on the right, with glints
    for y in range(44, 52):
        for x in range(214 - (y - 44) * 3, 300 + (y - 44) * 3):
            g[y][x] = 'D' if y < 47 else ramp_pick((y - 47) / 5, x, y, [0.5], 'Dd', 0.2)
            if speck(x, y, 7) < 0.05:
                g[y][x] = 'W'
    # rolling hills nearer: greener, the top part still veiled
    mid = PNoise(W * 2, 48, 6)
    for x in range(W):
        top = int(50 - mid(x, 0) * 10 - max(0, 110 - x) * 0.07)
        if 215 < x < 300:
            top = max(top, 52 + int(abs(x - 257) < 30) * 2)      # dips where the sea shows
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
    x = -4
    while x < W + 4:
        if not 205 < x < 300:
            crowns.append((x, 58 + r2.uniform(-1.5, 1.5), r2.uniform(2.2, 3.8)))
        x += r2.uniform(3, 5.5)
    puffs(g, crowns, 9, keys='JdVVV')
    # birds far away
    for (bx, by) in ((150, 22), (158, 19), (164, 24), (262, 30)):
        g[by][bx - 1] = g[by][bx + 1] = 'l'
        g[by - 1][bx - 2] = g[by - 1][bx + 2] = 'l'
    return g


# ---------- ground: the meadow in perspective ----------

def clearing(x, y):
    """How bare the ground is at a screen pixel: > 0 inside the trodden clearing or the path."""
    wx, wz = world(x, y)
    ex, ez = world(W / 2, 112)
    n = PN_EDGE(wx * 0.6, wz * 0.6) - 0.5
    d = math.hypot((wx - ex) / 46, (wz - ez) / 30)
    v = 1 - d + n * 0.9
    # a path: from the bottom left, through the clearing, out towards the far right
    px = ex - 70 + (wz - ez) * -1.4 if wz > ez else ex + (ez - wz) * 2.2
    p = 1 - abs(wx - px) / (6 + n * 4) + n * 0.4
    return max(v, p * 0.7)


PN_EDGE = fbm(1024, 51, ((24, .5), (12, .3), (6, .2)))
PN_LUSH = fbm(1024, 52, ((40, .45), (20, .3), (10, .15), (5, .1)))
PN_SOIL = fbm(1024, 53, ((10, .5), (5, .3), (2, .2)))


def grass_key(x, y):
    """Meadow colour: near rows dark and saturated, far rows pale and flat."""
    t = depth(y)
    wx, wz = world(x, y)
    v = PN_LUSH(wx, wz)
    if t < 0.18:
        return ramp_pick(v, x, y, [0.45], 'jJ', 0.06)
    if t < 0.55:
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
    # the meadow and the bare earth
    for y in range(HORIZON, H):
        for x in range(W):
            v = clearing(x, y)
            grass = grass_key(x, y)
            if v > 0.14:
                g[y][x] = soil_key(x, y, v)
            elif v > 0.0:
                g[y][x] = grass if bayer(x, y) > v / 0.14 else ('Z' if grass in 'Jj' else 'X')
            else:
                g[y][x] = grass
    # stones, footprints and tufts on the earth
    for _ in range(260):
        x, y = r.randrange(W), r.randrange(HORIZON + 10, H)
        v = clearing(x, y)
        t = depth(y)
        if v > 0.25:
            if r.random() < 0.25 and t > 0.25:
                put(g, x, y, ['ZXz'] if r.random() < 0.5 else ['XZ', '.z'])   # a little pebble
            elif r.random() < 0.15 and t > 0.3:                              # a footprint, pointing up
                for (dx, dy) in ((0, 0), (1, 0), (0, 1), (1, 1), (0, 2)):
                    if y + dy < H and x + dx < W:
                        g[y + dy][x + dx] = 'z'
            elif r.random() < 0.3:                                           # grass coming in
                for dx in range(-1, 2):
                    if 0 <= x + dx < W:
                        g[y][x + dx] = 'I' if dx else 'j'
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
    # flowers in clusters, away from where the units stand
    for _ in range(46):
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
    # a fence going back to the right, smaller as it goes
    def fence(g):
        pts = [(250 + i * 15 - i * i * 0.6, 96 - i * 4.2) for i in range(6)]
        for i, (fx, fy) in enumerate(pts):
            t = depth(fy)
            hgt = int(4 + t * 10)
            x, y = int(fx), int(fy)
            shadow(g, x + 3, y + 1, 3 + t * 3, 1.2)
            for k in range(hgt):
                g[y - k][x] = 'U' if k else 'u'
                if t > 0.3:
                    g[y - k][x + 1] = 'u'
            g[y - hgt][x] = 'n'
            if i + 1 < len(pts):
                nx, ny = pts[i + 1]
                for frac in range(0, 20):
                    rx = int(fx + (nx - fx) * frac / 20)
                    for rail in (0.35, 0.75):
                        ry = int(fy - hgt * rail + (ny - fy) * frac / 20 + (hgt - int(4 + depth(ny) * 10)) * rail * frac / 20)
                        if 0 <= rx < W:
                            g[ry][rx] = 'n' if rail > 0.5 else 'U'
    things.append((96, fence))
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
