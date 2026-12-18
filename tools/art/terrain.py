"""Summer ground textures, 64x64, seamless, no tile grid."""
import math
import random

from common import PNoise, bayer, fbm, grid, ramp_pick, sprite_text

P = 64


# ---------- grass ----------
def grass():
    n = fbm(P, 11, ((32, .5), (16, .3), (8, .2)))
    g = grid(P, P)
    for y in range(P):
        for x in range(P):
            g[y][x] = ramp_pick(n(x, y), x, y, [0.36, 0.46, 0.62], 'IjjJ', 0.05)
    # the two middle bands are the same key: re-split so sunlit patches read
    r = random.Random(5)
    # tufts: little blades, darker than where they stand, a light tip
    darker = {'J': 'j', 'j': 'I', 'I': 'i'}
    lighter = {'J': 'f', 'j': 'J', 'I': 'j'}
    pts = []
    while len(pts) < 70:
        x, y = r.randrange(P), r.randrange(P)
        if all(min(abs(x - a), P - abs(x - a)) + min(abs(y - b), P - abs(y - b)) > 5 for a, b in pts):
            pts.append((x, y))
    shapes = [
        ["x.x", ".x."],
        ["x...x", ".x.x.", "..x.."],
        ["x.x.x", ".x.x."],
        [".x.", "x.x"],
    ]
    for (x, y) in pts:
        base = g[y][x]
        sh = r.choice(shapes)
        d, l = darker[base], lighter[base]
        for dy, row in enumerate(sh):
            for dx, c in enumerate(row):
                if c == 'x':
                    g[(y + dy) % P][(x + dx) % P] = d
        # tip light above first blade
        if l != 'f':
            g[(y - 1) % P][x % P] = l
    # speckles of sun
    for _ in range(60):
        x, y = r.randrange(P), r.randrange(P)
        if g[y][x] in 'jJ':
            g[y][x] = 'J' if g[y][x] == 'j' else 'j'
    return g


# ---------- path: packed earth with pebbles ----------
def path():
    n = fbm(P, 23, ((32, .45), (16, .35), (4, .2)))
    g = grid(P, P)
    for y in range(P):
        for x in range(P):
            g[y][x] = ramp_pick(n(x, y), x, y, [0.3, 0.62], 'zXZ', 0.05)
    # soften: lone z pixels become X
    r = random.Random(7)
    for _ in range(45):
        x, y = r.randrange(P), r.randrange(P)
        # pebble: lit top, shadow under
        w = r.choice([1, 2, 2, 3])
        for i in range(w):
            g[y][(x + i) % P] = 'f' if i == 0 else 'Z'
            g[(y + 1) % P][(x + i) % P] = 'z'
    for _ in range(25):
        x, y = r.randrange(P), r.randrange(P)
        g[y][x] = 'z'
        g[y][(x + 1) % P] = 'z' if r.random() < .5 else g[y][(x + 1) % P]
    return g


# ---------- sand: pale with wind ripples ----------
def sand():
    n = fbm(P, 31, ((32, .5), (16, .3), (8, .2)))
    g = grid(P, P)
    for y in range(P):
        for x in range(P):
            g[y][x] = ramp_pick(n(x, y), x, y, [0.3, 0.6], 'eEf', 0.05)
    # ripples: short wavy dashes of shade, seamless
    r = random.Random(3)
    for _ in range(38):
        x0, y0 = r.randrange(P), r.randrange(P)
        L = r.randint(4, 8)
        for i in range(L):
            yy = y0 + round(math.sin(i * 0.8) * 0.8)
            c = g[yy % P][(x0 + i) % P]
            g[yy % P][(x0 + i) % P] = 'e'
            if c == 'f' or c == 'E':
                g[(yy - 1) % P][(x0 + i) % P] = 'f'
    for _ in range(50):
        x, y = r.randrange(P), r.randrange(P)
        g[y][x] = r.choice('ef')
    return g


# ---------- water: teal, deeper patches, little waves that drift ----------
def water():
    r = random.Random(9)
    seeds = [(r.uniform(0, P), r.uniform(0, P), r.uniform(0, math.tau)) for _ in range(12)]
    depth = fbm(P, 41, ((16, .5), (8, .35), (4, .15)))
    rw = random.Random(17)
    waves = []
    while len(waves) < 22:
        x, y = rw.randrange(P), rw.randrange(P)
        if all(min(abs(x - a), P - abs(x - a)) > 7 or min(abs(y - b), P - abs(y - b)) > 4 for a, b, _ in waves):
            waves.append((x, y, rw.choice([0, 1])))
    WAVE = [["..xx..", "xx..xx"], [".xxx.", "x...x"]]
    frames = []
    for f in range(3):
        g = grid(P, P)
        ph = f * math.tau / 3
        pts = [(sx + 1.2 * math.cos(p + ph), sy + 1.2 * math.sin(p + ph)) for sx, sy, p in seeds]
        for y in range(P):
            for x in range(P):
                dv = depth(x, y)
                # small, low-contrast deep patches: mostly a checker of the two blues
                if dv < 0.34:
                    base = 'a' if (x + y) % 2 == 0 else 'A'
                elif dv < 0.39:
                    base = 'a' if bayer(x, y) < 0.2 else 'A'
                else:
                    base = 'A'
                c = base
                if base == 'a':
                    ds = sorted(math.hypot(min(abs(x - px), P - abs(x - px)), min(abs(y - py), P - abs(y - py)) * 1.3)
                                for px, py in pts)
                    if ds[1] - ds[0] < 0.7 and bayer(x, y) < 0.7:
                        c = 'A'          # a faint web of light in the deep parts
                g[y][x] = c
        for (wx, wy, k) in waves:
            sh = WAVE[k]
            ox = wx + (f if k == 0 else -f)
            for dy, row in enumerate(sh):
                for dx, ch in enumerate(row):
                    if ch == 'x':
                        xx, yy = (ox + dx) % P, (wy + dy) % P
                        g[yy][xx] = 'd' if g[yy][xx] == 'A' else 'A'
        r2 = random.Random(100 + f)
        for _ in range(6):
            x, y = r2.randrange(P), r2.randrange(P)
            if g[y][x] == 'A':
                g[y][x] = 'D'
        frames.append((f'f{f}', g))
    return frames


TERRAIN = 'assets/sprites/tiles/terrain.sprite'


def sprites():
    return [
        (TERRAIN, sprite_text('grass', P, P, [('base', grass())],
                              'summer meadow grass, one 64x64 texture so no tile grid shows')),
        (TERRAIN, sprite_text('path', P, P, [('base', path())], 'packed earth with pebbles, 64x64')),
        (TERRAIN, sprite_text('sand', P, P, [('base', sand())], 'pale beach sand with wind ripples, 64x64')),
        (TERRAIN, sprite_text('water', P, P, water(), 'teal sea, a web of light that drifts, 3-frame loop')),
    ]
