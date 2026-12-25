"""Full battle scenes, one per place that has a battle backdrop today, in the style of the vale
battle field (battlefield.py): 384x216 (x5 = 1920x1080), seen from above at three quarters,
sky and far planes at the top, an arena of bare ground in the middle where the enemies stand
(feet around y 116), the party's ground below (feet around y 184-192), and dark, big things
cut by the edges in the bottom corners. The foreground is part of the picture.

Sprites bs_<name> in assets/sprites/ui/scenes.sprite, frame `base`:
  vale, night (the vale at night), hills, hills_night, marsh, marsh_night, pasture,
  pasture_night, forest, ruins (the archive), warren, grotto (the shell grotto), and the boss arenas mudscrap_king,
  archive_warden, rootmother, greymane, weirmaw.
  howlgrima is the old mill on the river, the arena of its boss, by day.
Light is warm from the top left; shadows are cold. Standard library only."""
import math
import random

import battlefield as bf
from battlefield import H, W, depth, put, puffs, shadow, speck, tree, world, STONE, STONE_BIG, MUSHROOM, MUSHROOM_S
from common import PNoise, bayer, fbm, grid, overlay, ramp_pick, sprite_text

# The three story bosses are 128 tall and stand nearer than other enemies, their feet 18 rows
# lower (156 against 138 on the battle screen): the trodden ground under them moves down with them.
BOSS_DROP = 18

OUT = 'assets/sprites/ui/scenes.sprite'
SKY = '~'                      # stands for the sky until the sky is painted
HZ = bf.HORIZON

# ---------- night and dusk: the same scene under another light ----------

NIGHT = {
    'J': 'I', 'j': 'I', 'H': 'I', 'h': 'i', 'I': 'i', 'i': 'g', 'G': 'g',
    '0': '8', '9': '8', '8': '7',
    'Z': 'X', 'X': 'z', 'f': 'e', 'E': 'e', 'e': 'z',
    '5': '3', '4': '2', '3': '2', '2': '1', 'W': '3',
    'C': 'B', 'c': 'B', 'D': 'A', 'd': 'a', 'A': 'a', 'a': 'b',
    'n': 'U', 'U': 'u', 'Y': 'y', 'L': 'Y', 'q': 'M', 'N': 'M', 'v': 'P', 'P': 'p',
    'l': 'm', 'x': '2', 'w': '3', 'V': 'Q', 'T': 'V', 'R': 'r', 'o': 'R', 'O': 'o',
}
# the Vale's fields at night: bare earth a step under the grass so it lies in the meadow, the worn
# grass round it ('0', '9' from bf.earth) a little paler and yellower than the grass, the tufts'
# roots ('8') dark on the earth
NIGHT_FIELD = dict(NIGHT, E='z', Z='z', X='U', z='U', **{'0': 'h', '9': 'h', '8': 'g'})
DUSK = dict(NIGHT, **{'J': 'j', 'j': 'I', 'H': 'j', 'h': 'I', 'I': 'i', 'Z': 'X', 'X': 'z', 'W': '4',
                      '5': '4', '4': '3', 'C': 'P', 'c': 'P'})


def relight(g, table, keep=()):
    """Every pixel through `table`, except the sky and the keys in `keep` (lights stay lit)."""
    for row in g:
        for x, c in enumerate(row):
            if c != SKY and c not in keep:
                row[x] = table.get(c, c)


# ---------- skies, painted into what is left of the sky ----------

def sky_day(g, seed=3):
    for y in range(H):
        for x in range(W):
            if g[y][x] == SKY:
                g[y][x] = ramp_pick(1 - y / 40, x, y, [0.25, 0.6], 'CcB', 0.1)
    r = random.Random(seed)
    for _ in range(4):
        cx, cy, cw = r.randrange(20, W - 20), r.randrange(4, 16), r.randrange(30, 76)
        for y in range(cy - 6, cy + 5):
            for x in range(cx - cw // 2, cx + cw // 2):
                d = ((x - cx) / (cw / 2)) ** 2 + ((y - cy) / 5) ** 2 + math.sin(x * 0.4 + cy) * 0.15
                if d < 1 and 0 <= y < H and 0 <= x < W and g[y][x] in 'CcB':
                    g[y][x] = 'W' if y < cy - 1 or (d < 0.3 and y < cy + 1) else '5'


def sky_night(g, moon=(300, 14), seed=5):
    for y in range(H):
        for x in range(W):
            if g[y][x] == SKY:
                g[y][x] = ramp_pick(y / 58, x, y, [0.35, 0.8], 'KbB', 0.08)
    r = random.Random(seed)
    for _ in range(170):
        x, y = r.randrange(W), r.randrange(0, 60)
        if g[y][x] in 'KbB':
            g[y][x] = 'W' if r.random() < 0.3 else '4' if r.random() < 0.6 else 'C'
    if moon:
        mx, my = moon
        for y in range(my - 6, my + 7):
            for x in range(mx - 6, mx + 7):
                if 0 <= x < W and 0 <= y < H and g[y][x] in 'KbBW4C':
                    d = math.hypot(x - mx, y - my)
                    cut = math.hypot(x - mx - 3, y - my + 2)
                    if d < 6 and cut > 5:
                        g[y][x] = 'W' if d < 4.5 else '5'
                    elif d < 8 and bayer(x, y) < (8 - d) / 6 and g[y][x] != 'W':
                        g[y][x] = 'B'


def sky_dusk(g):
    for y in range(H):
        for x in range(W):
            if g[y][x] == SKY:
                g[y][x] = ramp_pick(y / 62, x, y, [0.25, 0.5, 0.7, 0.86], 'bpPRo', 0.06)
    r = random.Random(8)
    for _ in range(50):
        x, y = r.randrange(W), r.randrange(0, 22)
        if g[y][x] in 'bp':
            g[y][x] = '4' if r.random() < 0.6 else 'W'
    for (cx, cy, cw) in ((80, 30, 70), (250, 24, 90), (360, 34, 50)):        # long lit clouds
        for y in range(cy - 2, cy + 2):
            for x in range(cx - cw // 2, cx + cw // 2):
                if 0 <= x < W and g[y][x] in 'bpPRo' and abs(x - cx) < cw / 2 - abs(y - cy) * 6:
                    g[y][x] = 'O' if y < cy else 'R'


# ---------- far planes ----------

def ridge(g, top_at, bottom, keys='Jjj', haze=True, seed=6):
    """A band of land from top_at(x) down to `bottom`: lit edge, hazy top, then grass."""
    for x in range(W):
        top = int(top_at(x))
        for y in range(max(0, top), bottom):
            if y < top + 1:
                g[y][x] = keys[0]
            elif haze and y < top + 6 and speck(x, y, 14 + seed) < 0.6 - (y - top) * 0.1:
                g[y][x] = 'D'
            else:
                g[y][x] = keys[1] if speck(x, y, 15 + seed) > 0.15 else keys[2]


def far_wood(g, y0, gaps=(), seed=9, keys='JdVVV', size=(2.2, 3.8), top=None):
    """A far row of little round crowns at y0; with top (a meadow's far edge per column, as
    from bf.planes) it stands in clumps and rises and falls with the meadow under it."""
    r = random.Random(seed)
    crowns = []
    if top:                                              # in clumps, standing on the meadow
        for x in bf.clumps(r, gaps):
            crowns.append((x, y0 + top[max(0, min(W - 1, int(x)))] - HZ + r.uniform(-1.5, 1.5), r.uniform(*size)))
    x = -4
    while x < W + 4 and not top:
        if not any(a < x < b for a, b in gaps):
            crowns.append((x, y0 + r.uniform(-1.5, 1.5), r.uniform(*size)))
        x += r.uniform(3, 5.5)
    puffs(g, crowns, seed, keys=keys)


def birds(g, pts):
    for (bx, by) in pts:
        g[by][bx - 1] = g[by][bx + 1] = 'l'
        g[by - 1][bx - 2] = g[by - 1][bx + 2] = 'l'


def water_band(g, y0, y1, left, right, glint=0.05):
    for y in range(y0, y1):
        for x in range(max(0, int(left(y))), min(W, int(right(y)))):
            g[y][x] = 'D' if y < y0 + 3 else ramp_pick((y - y0 - 3) / max(1, y1 - y0 - 3), x, y, [0.5], 'Dd', 0.2)
            if speck(x, y, 7) < glint:
                g[y][x] = 'W'


# ---------- the meadow ----------

def meadow(g, grass=('jJ', 'IjjJ', 'iIhj'), arena=1.0, path=True, tufts=1800, flowers=46,
           flower_keys='WLqvW', seed=11, soil='zXZ', shape=0, middle=112, relief=False, soft=False):
    """Grass in perspective with the trodden arena (and a path) of bare earth, pebbles,
    footprints, tufts and flowers, as in the vale field. The arena is round the screen row
    `middle`, where the enemies stand (BOSS_DROP rows lower for a story boss). With `relief` the
    bare earth is drawn in relief and the far meadow hazes over (bf.earth), with no path. With `soft`
    the near, middle and far greens run into each other in waves, never along a level line."""
    r = random.Random(seed)

    def bare(x, y):
        wx, wz = world(x, y)
        ex, ez = world(W / 2, middle)
        n = bf.PN_EDGE(wx * 0.6 + shape * 53, wz * 0.6 + shape * 17) - 0.5
        v = 1 - math.hypot((wx - ex) / 46, (wz - ez) / 30) + n * 0.9
        if path and not relief:                 # the relief fields have no path: it read as a straight line
            px = ex - 70 + (wz - ez) * -1.4 if wz > ez else ex + (ez - wz) * 2.2
            v = max(v, (1 - abs(wx - px) / (6 + n * 4) + n * 0.4) * 0.7)
        return v * arena if v > 0 else v

    pl = bf.planes(FIELD_PLANES + shape)

    def gkey(x, y):
        t = depth(y)
        wx, wz = world(x, y)
        v = bf.PN_LUSH(wx, wz)
        if relief:
            p, tone = bf.plane_of(pl, x, y)
            v += tone
        else:
            e = t
            if soft:
                e += (bf.PN_EDGE(x * .045 + 31, y * .09 + 7) - .5) * .42 + .05 * math.sin(x * .023 + 2) + (bayer(x, y) - .5) * .16
            p = (e >= 0.18) + (e >= 0.55)
        if p == 0:
            return ramp_pick(v, x, y, [0.45], grass[0], 0.06)
        if p == 1:
            return ramp_pick(v, x, y, [0.36, 0.5, 0.62], grass[1], 0.05)
        return ramp_pick(v - (max(0, t - 0.55) if soft else t - 0.55) * 0.25, x, y, [0.3, 0.42, 0.56], grass[2], 0.05)

    def skey(x, y, v):
        wx, wz = world(x, y)
        s = bf.PN_SOIL(wx, wz)
        keys = soil if depth(y) > 0.2 else soil[1] + soil[2] + soil[2]
        return ramp_pick(s - (v > 0.5) * 0.05, x, y, [0.38, 0.62], keys, 0.06)

    if relief:
        bf.paint_meadow(g, pl, gkey)
        bf.haze(g, top=pl[0])
        bf.earth(g, bare, gkey, seed)
    for y in range(HZ, H) if not relief else ():
        for x in range(W):
            v = bare(x, y)
            gr = gkey(x, y)
            if v > 0.14:
                g[y][x] = skey(x, y, v)
            elif v > 0.0:
                g[y][x] = gr if bayer(x, y) > v / 0.14 else (soil[2] if gr in grass[0] else soil[1])
            else:
                g[y][x] = gr
    for _ in range(260 if not relief else 0):
        x, y = r.randrange(W), r.randrange(HZ + 10, H)
        v, t = bare(x, y), depth(y)
        if v > 0.25:
            if r.random() < 0.25 and t > 0.25:
                put(g, x, y, [soil[1] + soil[2] + soil[0]] if r.random() < 0.5 else [soil[1] + soil[2], '.' + soil[0]])
            elif r.random() < 0.15 and t > 0.3:
                for (dx, dy) in ((0, 0), (1, 0), (0, 1), (1, 1), (0, 2)):
                    if y + dy < H and x + dx < W:
                        g[y + dy][x + dx] = soil[0]
    darker = {}
    ramp = grass[2] + grass[1] + grass[0]
    for c in set(ramp):
        order = 'gi' + 'IhjJH'
        k = order.find(c)
        darker[c] = order[max(0, k - 1)] if k > 0 else 'g'
    for _ in range(tufts):
        x, y = r.randrange(W), r.randrange(HZ + 2, H)
        t = depth(y)
        if r.random() > t * 1.1 + 0.1 or bare(x, y) > 0:
            continue
        dark = darker.get(g[y][x])
        if not dark:
            continue
        n = 1 + int(t * 3)
        for k in range(-n, n + 1, 2):
            for hgt in range(1 + int(t * 3 * (1 - abs(k) / (n + 1)))):
                yy, xx = y - hgt, x + k + (hgt if k > 0 and hgt > 1 else -hgt if k < 0 and hgt > 1 else 0) // 2
                if 0 <= xx < W and HZ <= yy < H:
                    g[yy][xx] = dark
        if t > 0.5 and r.random() < 0.25:
            g[y - int(t * 3)][x] = grass[0][0]
    for _ in range(flowers):
        cx, cy = r.randrange(W), r.randrange(HZ + 6, H)
        if 150 < cy < 200 and 80 < cx < 280 or bare(cx, cy) > -0.1:
            continue
        t = depth(cy)
        col = r.choice(flower_keys)
        for _ in range(3 + int(t * 6)):
            x, y = cx + r.randint(-int(4 + t * 8), int(4 + t * 8)), cy + r.randint(-int(1 + t * 3), int(1 + t * 3))
            if 0 <= x < W and HZ < y < H - 1 and bare(x, y) < 0:
                g[y][x] = col
                if t > 0.45:
                    if x + 1 < W:
                        g[y][x + 1] = col if col != 'W' else 'L'
                    g[y + 1][x] = grass[2][0]
    return bare


# ---------- props ----------

def stones(g, pts):
    for (sx, sy, big) in pts:
        rows = STONE_BIG if big else STONE
        shadow(g, sx + len(rows[0]) * 0.8, sy, len(rows[0]) * 0.7, 1.6)
        put(g, sx, sy - len(rows), rows)


def boulder(g, cx, by, rw, rh, seed):
    """A big round rock standing on `by`, lit from the top left, moss on top."""
    shadow(g, cx + rw * 0.6, by, rw * 1.1, rh * 0.25)
    for y in range(by - rh, by + 1):
        for x in range(cx - rw, cx + rw + 1):
            u, v = (x - cx) / rw, (y - (by - rh * 0.45)) / (rh * 0.6)
            d = u * u + v * v
            if d < 1 and 0 <= x < W and 0 <= y < H:
                lit = -u * 0.6 - v * 0.7 + (speck(x, y, seed) - 0.5) * 0.3
                c = '4' if lit > 0.6 else '3' if lit > 0.1 else '2' if lit > -0.4 else '1'
                if d > 0.82:
                    c = 'm' if v > -0.2 else '2'
                if v < -0.55 and speck(x, y, seed + 1) < 0.5:
                    c = 'I' if lit < 0.5 else 'j'
                g[y][x] = c


def log(g, x0, y0, n=40):
    shadow(g, x0 + n // 2 + 2, y0 + 2, n // 2 + 2, 3)
    for k in range(n):
        for j in range(7):
            yy, xx = y0 - 6 + j + k // 10, x0 + k
            if 0 <= xx < W:
                g[yy][xx] = 'n' if j < 2 else 'U' if j < 5 else 'u'
                if j in (2, 4) and speck(xx, yy, 9) < 0.3:
                    g[yy][xx] = 'u'
    for j in range(7):
        for i in range(-3, 4):
            if (i * i) / 9 + ((j - 3) ** 2) / 12 <= 1 and 0 <= x0 + n + i < W:
                g[y0 - 6 + j + n // 10 - 1][x0 + n + i] = 'E' if (abs(i) + abs(j - 3)) % 3 else 'e'
    for k in range(0, n, 3):
        g[y0 - 6 + k // 10][x0 + k] = 'I' if k % 2 else 'j'


def hay(g, cx, by, s):
    """A round hay bale, rolled: rings on the face, straw on top."""
    rw, rh = int(7 * s), int(6 * s)
    shadow(g, cx + rw, by, rw * 1.2, 1.6 * s)
    for y in range(by - 2 * rh, by + 1):
        for x in range(cx - rw, cx + rw + 1):
            u, v = (x - cx) / rw, (y - (by - rh)) / rh
            if u * u + v * v <= 1 and 0 <= x < W:
                ring = int(math.hypot(u, v) * 4)
                lit = -u * 0.5 - v * 0.6
                g[y][x] = ('L' if lit > 0.5 else 'Y' if lit > -0.2 else 'y') if ring % 2 == 0 or ring == 3 else 'Y' if lit > 0 else 'y'
                if u * u + v * v > 0.85:
                    g[y][x] = 'u' if v > 0 else 'y'


def farmhouse(g, cx, by):
    """A cottage far away: cream wall, red roof, a dark door."""
    for y in range(by - 6, by):
        for x in range(cx - 7, cx + 8):
            g[y][x] = 'w' if x < cx + 4 else 'x'
    for k in range(6):
        for x in range(cx - 9 + k, cx + 10 - k):
            g[by - 7 - k][x] = 'N' if x < cx else 'M'
    g[by - 3][cx - 3] = g[by - 2][cx - 3] = g[by - 1][cx - 3] = 'U'
    g[by - 4][cx + 3] = 'C'


def reeds(g, x, by, hgt, sway=0, head=True):
    for k in range(hgt):
        xx = int(x + (k * k * sway) / (hgt * 8))
        if 0 <= xx < W and 0 <= by - k < H:
            g[by - k][xx] = 'g' if k < hgt * 0.4 else 'G' if k < hgt * 0.8 else 'h'
    if head and hgt > 6:
        xx = int(x + (hgt * sway) / 8)
        for k in range(2, 5):
            if 0 <= xx < W:
                g[by - hgt + k][xx] = 'u' if k > 2 else 'U'


def pool(g, cx, cy, rx, ry, seed):
    """Still water lying in the grass, with a muddy rim, a pale reflection and lily pads."""
    n = PNoise(256, 9, seed)
    for y in range(int(cy - ry) - 2, int(cy + ry) + 3):
        for x in range(int(cx - rx) - 3, int(cx + rx) + 4):
            if not (0 <= x < W and HZ <= y < H):
                continue
            d = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 + (n(x * 2, y * 2) - 0.5) * 0.5
            if d < 1:
                g[y][x] = 'a' if d > 0.75 and y < cy else 'A' if d > 0.4 else 'd' if (y - cy) < -ry * 0.3 else 'A'
                if speck(x, y, seed) < 0.03:
                    g[y][x] = 'D'
            elif d < 1.25:
                g[y][x] = 'z' if bayer(x, y) < (1.25 - d) * 6 else g[y][x]
    r = random.Random(seed)
    for _ in range(int(rx / 6)):
        px, py = int(cx + r.uniform(-rx * 0.6, rx * 0.6)), int(cy + r.uniform(-ry * 0.4, ry * 0.4))
        put(g, px, py, ['.hh', 'GhG'] if r.random() < 0.6 else ['hL'])


def dead_tree(g, cx, by, s, seed):
    """A bare grey tree: a leaning trunk and a few crooked branches."""
    r = random.Random(seed)
    hgt = int(30 * s)
    shadow(g, cx + 10 * s, by + 1, 12 * s, 2.5 * s)
    pts = []
    for k in range(hgt):
        x = cx + int(math.sin(k * 0.12 + seed) * 2 * s)
        w = max(1, int((3.5 - k / hgt * 2.5) * s))
        for dx in range(w):
            if 0 <= x + dx < W:
                g[by - k][x + dx] = '2' if dx == 0 else '3' if dx < w - 1 else '1'
        pts.append((x + w // 2, by - k))
    for _ in range(4):
        x, y = pts[r.randrange(hgt // 3, hgt)]
        d = r.choice((-1, 1))
        for k in range(int(r.uniform(6, 12) * s)):
            x += d
            if k % 3 == 0:
                y -= 1
            if 0 <= x < W and 0 <= y < H:
                g[y][x] = '2'


def bushes_front(g, seed=22, keys='IiggK', fruit=6, sway=0):
    puffs(g, [(10, 200, 26), (40, 210, 20), (0, 172, 20), (66, 214, 12)], seed, dark=0.35, keys=keys, outline='m', fruit=fruit)
    puffs(g, [(378, 196, 26), (350, 210, 18), (384, 168, 16), (328, 216, 10)], seed + 1, dark=0.35, keys=keys, outline='m')


def tall_grass_front(g, seed=24, keys='giI', spots=((0, 110), (290, W)), n=70, sway=0):
    r = random.Random(seed)
    for _ in range(n):
        a, b = r.choice(spots)
        x = r.randrange(a, b)
        hgt = r.randint(8, 20)
        lean = r.choice((-1, 1))
        for k in range(hgt):
            bend = (k * k * (lean + sway * 0.6)) / (hgt * 6)
            xx, yy = int(x + bend), H - 1 - k
            if 0 <= xx < W:
                g[yy][xx] = keys[0] if k < hgt * 0.5 else keys[1] if k < hgt - 2 else keys[2]


def rock_front(g, cx, w, h, keys='321m'):
    for y in range(H - h, H):
        for x in range(cx - w, cx + w):
            u, v = (x - cx) / w, (y - H) / h
            if u * u + v * v < 1 and 0 <= x < W:
                lit = -u * 0.5 - v * 0.2 + (speck(x, y, 3) - 0.5) * 0.3
                g[y][x] = keys[0] if lit > 0.55 else keys[1] if lit > 0.15 else keys[2] if lit > -0.2 else keys[3]


def front_branch(g, seed=21):
    for x in range(0, 70):
        y = int(2 + x * 0.12 + math.sin(x * 0.15) * 1.5)
        for k in range(3 if x < 30 else 2):
            g[y + k][x] = 'u' if k == 0 else 'U'
    leaves = [(8, 8, 10), (22, 5, 9), (36, 12, 8), (50, 10, 7), (62, 16, 6), (16, 18, 8), (44, 22, 6)]
    puffs(g, leaves, seed, dark=0.25, keys='IiigK', outline='m')


def draw_sorted(g, things):
    for _, draw in sorted(things, key=lambda t: t[0]):
        draw(g)


# ---------- outdoor scenes ----------

def ridge_lit(g, top_at, bottom, keys, seed):
    """A band of far land from top_at(x) down to `bottom`, shaded by its own slope: keys are
    (lit, body, shade); the slopes turned to the top left catch the light, the others fall into
    shade, the crest a step lighter."""
    lit, body, shade = keys
    for x in range(W):
        top = int(top_at(x))
        slope = top_at(x + 2) - top_at(x - 2)
        for y in range(max(0, top), bottom):
            d = (y - top) / 6
            c = body
            if slope > 0.5 and bayer(x, y) < min(0.75, slope * 0.35) * max(0.3, 1 - d * 0.3):
                c = shade
            elif slope < -0.5 and bayer(x, y) < min(0.6, -slope * 0.3) * max(0, 1 - d):
                c = lit
            if y == top:
                c = lit if slope <= 0.5 else body
            g[y][x] = c


def outcrop(g, cx, top, w, h, seed):
    """Grey rock breaking through a far slope: lit on the left, a dark seam, grass at its foot."""
    for y in range(top, top + h):
        half = w * (0.55 + 0.45 * (y - top) / h) * (0.85 + 0.3 * speck(cx, y, seed))
        for x in range(int(cx - half), int(cx + half) + 1):
            if 0 <= x < W and 0 <= y < H:
                u = (x - cx) / max(1, half)
                if (y - top) < 1 and abs(u) > 0.6:
                    continue                                              # round the shoulders
                g[y][x] = '4' if u < -0.45 and y < top + h - 2 else '3' if u < 0.3 else '2'
                if speck(x, y, seed + 2) < 0.18 and y > top + 1:
                    g[y][x] = 'I' if y > top + h // 2 else '2'           # moss and cracks
        if 0 <= y < H and 0 <= int(cx) < W and speck(cx, y, seed + 1) < 0.4:
            g[y][int(cx)] = '2'
    for x in range(int(cx - w), int(cx + w) + 1):
        if 0 <= x < W and top + h < H and speck(x, top, seed) < 0.6:
            g[top + h - 1][x] = 'I'


FIELD_PLANES = 70        # + a meadow's shape: the seed of its planes (bf.planes)
MID_RISES = ((30, 62, 6), (140, 72, 9), (262, 60, 5), (356, 58, 8))
FAR_HILLS = ((-10, 70, 14), (70, 52, 20), (150, 60, 11), (232, 74, 22), (318, 50, 15), (392, 60, 18))


def hills():
    g = grid(W, H, SKY)
    noise0 = PNoise(W * 2, 90, 30)
    def far(x):                                         # far: pale and cool, a few rounded hills of their own sizes
        rise = max(h * max(0.0, 1 - ((x - c) / w) ** 2) for c, w, h in FAR_HILLS)
        return 44 - rise + (noise0(x, 0) - 0.5) * 6
    ridge_lit(g, far, HZ + 2, 'DDd', 0)
    noise = PNoise(W * 2, 60, 31)
    top1 = lambda x: 45 - max(h * max(0.0, 1 - ((x - c) / w) ** 2) for c, w, h in MID_RISES) + (noise(x, 0) - 0.5) * 5
    ridge_lit(g, top1, HZ + 2, 'JjI', 1)
    for cx in (60, 140, 300):                                                    # rock on the middle hills
        outcrop(g, cx, int(top1(cx)) - 2, 4, 6, cx)
    noise2 = PNoise(W * 2, 40, 32)
    top2 = lambda x: 50 + noise2(x, 0) * 9 + math.sin(x / 50) * 3
    ridge_lit(g, top2, HZ + 2, 'jIi', 2)
    for cx in (22, 250, 352):
        outcrop(g, cx, int(top2(cx)) - 3, 6, 8, cx + 5)
    far_wood(g, 61, gaps=((168, 214),), seed=12, size=(1.8, 3.0), top=bf.planes(FIELD_PLANES + 2)[0])
    birds(g, ((120, 20), (128, 17), (300, 26)))
    meadow(g, grass=('jJ', 'IjjJ', 'iIhj'), flower_keys='vPvLW', flowers=60, shape=2, relief=True)
    things = []
    for (cx, by, rw, rh, seed) in ((40, 96, 16, 20, 41), (78, 84, 8, 9, 42), (330, 100, 20, 24, 43),
                                   (292, 80, 7, 8, 44), (360, 78, 6, 7, 45), (110, 74, 5, 5, 46), (262, 72, 4, 4, 47)):
        things.append((by, lambda g, a=(cx, by, rw, rh, seed): boulder(g, *a)))
    things.append((86, lambda g: tree(g, 236, 86, 0.75, 6)))
    things.append((140, lambda g: stones(g, ((262, 132, 0), (300, 140, 1), (88, 150, 1), (160, 76, 0), (110, 120, 0),
                                              (52, 104, 0), (60, 108, 0), (346, 116, 1)))))
    # a standing stone on the far rise, worn at the top
    def menhir(g):
        x0, by = 190, 66
        for y in range(by - 12, by):
            for x in range(x0, x0 + 4):
                g[y][x] = '4' if x == x0 else '3' if x < x0 + 3 else '2'
        g[by - 12][x0] = g[by - 12][x0 + 3] = g[by - 13][x0] if by - 13 >= 0 else SKY
        g[by - 1][x0 - 1] = g[by - 1][x0 + 4] = 'I'
    things.append((66, menhir))
    draw_sorted(g, things)
    f = grid(W, H)
    bushes_front(f, fruit=0)
    rock_front(f, 80, 22, 24)
    tall_grass_front(f)
    return overlay(g, f)


def fields(g, seed):
    """Fields on the far rise, a patchwork that follows the ground: ripe barley, green young
    crops and a ploughed strip, their rows curving with the slope, hedges of dark bushes between
    them."""
    tops = bf.profile(seed * 13 + 1, HZ + 5, 6, spacing=(18, 36), width=(12, 24), wobble=0.8)
    bottoms = bf.profile(seed * 13 + 2, HZ + 17, 6, spacing=(20, 40), width=(14, 28), wobble=0.8)
    top = lambda x: tops[max(0, min(W - 1, int(x)))]
    bottom = lambda x: bottoms[max(0, min(W - 1, int(x)))]
    cuts = [lambda y: 128 + (y - HZ) * 1.6 + 4 * math.sin(y / 3.1),
            lambda y: 208 - (y - HZ) * 0.8 + 3 * math.sin(y / 2.7 + 1),
            lambda y: 290 + (y - HZ) * 1.1 + 4 * math.sin(y / 3.5 + 2)]
    kinds = (('X', 'z'), ('L', 'Y'), ('J', 'j'), ('L', 'Y'))
    hedge = []
    for y in range(HZ, HZ + 22):
        for x in range(96, 360):
            lo = 96 + 10 * math.sin(y / 4) + 8
            hi = 352 - 8 * math.sin(y / 5 + 1)
            if not top(x) <= y <= bottom(x) or not lo <= x <= hi:
                continue
            i = sum(1 for c in cuts if x > c(y))
            a, b = kinds[i]
            row = int((y - top(x)) / 1.6 + math.sin(x / 23 + i) * 0.6)
            g[y][x] = a if row % 2 == 0 else b
            if speck(x, y, seed) < 0.05:
                g[y][x] = b
            if any(abs(x - c(y)) < 1 for c in cuts) or abs(y - bottom(x)) < 1:
                hedge.append((x, y))
    gaps = ((150, 162), (232, 244), (318, 328))                 # gates and gaps: the hedge is no ruled line
    hedge = [(x, y) for (x, y) in hedge if not any(a < x < b for a, b in gaps)]
    big = [(x, bottom(x) - 2.5, 3 + speck(x, 0, seed) * 0.8) for x in (122, 206, 282, 344)]
    puffs(g, [(x, y - 1, 1.6 + speck(x, y, seed) * 0.8) for (x, y) in hedge[::3]] + big, seed, keys='jIIig')


def windmill_big(g, cx, by, s=1.7):
    """A windmill on the rise, nearer than the far one: a tapering white tower lit on the
    left, a dark cap, a door, four lattice sails."""
    h = int(16 * s)
    for y in range(by - h, by):
        half = int((2 + (y - (by - h)) / 6) * s * 0.8)
        for x in range(cx - half, cx + half + 1):
            g[y][x] = '5' if x < cx - half // 3 else '4' if x < cx + half // 2 else '3'
    for k in range(int(3 * s)):
        for x in range(cx - int(3 * s) + k, cx + int(3 * s) - k + 1):
            g[by - h - 1 - k][x] = 'M' if x < cx else 'r'
    for y in range(by - 5, by):
        g[y][cx - 1] = g[y][cx] = 'u'
    hub = (cx, by - h + 1)
    for k in range(-int(11 * s), int(11 * s) + 1):
        for (dx, dy) in ((k, k * 0.9), (k, -k * 0.9)):
            x, y = int(hub[0] + dx), int(hub[1] + dy)
            if 0 <= x < W and 0 <= y < H:
                g[y][x] = 'U'
                if abs(k) > 2 and (k > 0) == (dy > 0):
                    for j in (1, 2):
                        xx = x + (j if dy > 0 else -j)
                        if 0 <= xx < W and g[y][xx] != 'U':
                            g[y][xx] = 'W' if (abs(k) + j) % 3 else '4'
    g[hub[1]][hub[0]] = 'm'


PASTURE_RISES = ((0, 46, 9), (64, 40, 6), (130, 50, 12), (198, 42, 7), (264, 56, 13), (332, 40, 8), (394, 48, 10))


def pasture():
    g = grid(W, H, SKY)
    noise = PNoise(W * 2, 70, 21)
    def far(x):                                          # low rounded rises, none the same
        rise = max(h * max(0.0, 1 - ((x - c) / w) ** 2) for c, w, h in PASTURE_RISES)
        return 53 - rise + (noise(x, 0) - 0.5) * 4
    ridge_lit(g, far, HZ + 2, 'JjI', 3)
    far_wood(g, 57, gaps=((40, 120), (200, 330)), seed=13, top=bf.planes(FIELD_PLANES + 3)[0])
    farmhouse(g, 92, 56)
    birds(g, ((170, 20), (178, 24), (60, 28)))
    meadow(g, grass=('JH', 'jjJH', 'IhjJ'), flower_keys='WLWLq', flowers=70, shape=3, relief=True)
    fields(g, 5)
    windmill_big(g, 272, 66)
    things = []
    def old_fences(g):                                  # what is left of two field fences: short runs, gaps, a post down
        left = [(150 - i * 20 - i * i * 0.4, 80 + i * 4.6) for i in range(7)]
        right = [(250 + i * 15 - i * i * 0.6, 96 - i * 4.2) for i in range(7)]
        bf.fence(g, right[5:], 43, broken=0, thick=True, sag=1.4)
        bf.fallen_post(g, 294, 83, 7)
        bf.fence(g, right[1:4], 42, thick=True, sag=2.0)
        bf.fence(g, left[:3], 41, thick=True, sag=1.8)
        bf.fallen_post(g, 84, 96, 9)
        bf.fence(g, left[4:6], 44, broken=0, thick=True, sag=1.4)
    things.append((100, old_fences))
    for (cx, by, s) in ((300, 120, 1.2), (330, 132, 1.4), (60, 112, 1.1), (276, 86, 0.8)):
        things.append((by, lambda g, a=(cx, by, s): hay(g, *a)))
    things.append((84, lambda g: tree(g, 30, 84, 1.0, 1)))
    things.append((140, lambda g: stones(g, ((118, 92, 0), (300, 150, 1), (88, 150, 0)))))
    draw_sorted(g, things)
    f = grid(W, H)
    bushes_front(f, fruit=8)
    tall_grass_front(f, keys='iIj')
    return overlay(g, f)


def marsh():
    g = grid(W, H, SKY)
    noise = PNoise(W * 2, 50, 41)
    ridge(g, lambda x: 47 + noise(x, 0) * 6, 54, keys='jIj', seed=4)
    water_band(g, 50, HZ + 2, lambda y: 0, lambda y: W, glint=0.04)
    far_wood(g, 49, gaps=((60, 110), (250, 290)), seed=14, keys='IdVQQ', size=(2.5, 4.5))
    bare = meadow(g, grass=('Ij', 'iIIj', 'giIi'), soil='zXZ', flower_keys='vWv', flowers=30, shape=4)
    things = []
    for (cx, cy, rx, ry, seed) in ((70, 100, 40, 7, 51), (310, 96, 34, 6, 52), (40, 160, 30, 9, 53),
                                   (350, 150, 26, 8, 54), (190, 72, 50, 3, 55)):
        things.append((cy - 20, lambda g, a=(cx, cy, rx, ry, seed): pool(g, *a)))
    things.append((86, lambda g: dead_tree(g, 34, 86, 1.0, 3)))
    things.append((80, lambda g: dead_tree(g, 352, 80, 0.8, 4)))
    r = random.Random(57)
    for _ in range(60):
        x, by = r.randrange(W), r.randrange(HZ + 6, H - 30)
        if bare(x, by) < -0.1 and not (110 < x < 280 and by > 140):
            t = depth(by)
            things.append((by, lambda g, a=(x, by, int(6 + t * 14), r.choice((-1, 0, 1))): reeds(g, *a)))
    things.append((128, lambda g: log(g, 40, 128, 34)))
    draw_sorted(g, things)
    # mist lying over the water far off
    for y in range(HZ - 6, HZ + 6):
        for x in range(W):
            if g[y][x] not in (SKY,) and bayer(x, y) < 0.18 - abs(y - HZ) * 0.025 and speck(x, y, 61) < 0.7:
                g[y][x] = 'D'
    f = grid(W, H)
    r = random.Random(58)
    for _ in range(46):
        x = r.choice([r.randrange(0, 90), r.randrange(300, W)])
        reeds(f, x, H - 1 + r.randint(0, 3), r.randint(18, 34), r.choice((-1, 1)))
    puffs(f, [(0, 205, 22), (30, 214, 14), (384, 200, 22), (356, 214, 12)], 59, dark=0.4, keys='IiggK', outline='m')
    return overlay(g, f)


def greymane():
    """The wolf's moor at dusk: a red sun gone under dark hills, boulders on the heath."""
    g = grid(W, H, SKY)
    noise = PNoise(W * 2, 60, 71)
    for x in range(W):
        top = int(42 + noise(x, 0) * 12)
        for y in range(top, HZ + 2):
            g[y][x] = 'p' if y < top + 1 else 'b' if speck(x, y, 3) < 0.7 else 'p'
    noise2 = PNoise(W * 2, 40, 72)
    ridge(g, lambda x: 54 + noise2(x, 0) * 6, HZ + 2, keys='Gig', haze=False, seed=5)
    meadow(g, grass=('Ij', 'iIIj', 'giIi'), flower_keys='vPv', flowers=40, shape=5)
    things = []
    for (cx, by, rw, rh, seed) in ((30, 100, 18, 22, 73), (84, 82, 9, 10, 74), (340, 96, 22, 26, 75), (300, 78, 8, 9, 76)):
        things.append((by, lambda g, a=(cx, by, rw, rh, seed): boulder(g, *a)))
    things.append((84, lambda g: dead_tree(g, 250, 80, 0.9, 7)))
    things.append((140, lambda g: stones(g, ((262, 132, 0), (300, 146, 1), (88, 150, 1), (130, 92, 0)))))
    # bones by the arena
    things.append((130, lambda g: (put(g, 130, 126, ['W4W.', '.44W']), put(g, 254, 120, ['4WW4']))))
    draw_sorted(g, things)
    f = grid(W, H)
    rock_front(f, 60, 30, 30)
    rock_front(f, 350, 36, 26)
    tall_grass_front(f, keys='gGi')
    relight(f, DUSK)
    relight(g, DUSK, keep='')
    sky_dusk(g)
    return overlay(g, f)


def mill_bank(x, noise):
    """The near edge of the river at column x, never straight for long."""
    cove = max(0, 1 - ((max(x, 101) - 101) / 26) ** 2) ** .5 * 25 if x > 78 else 0   # the river comes in under the wheel, from the mill's corner
    return HZ + 17 + (noise(x, 0) - .5) * 9 + 2.5 * math.sin(x * .021 + 1) + cove


def mill_river(g, noise):
    for x in range(W):
        edge = mill_bank(x, noise)
        far = HZ - 3 + (noise(x + 200, 0) - .5) * 7
        for y in range(int(far), int(edge) + 4):
            if y < far + 1:
                k = 'i'
            elif y > edge + 1.5:
                k = 'z' if y > edge + 2.5 else 'X'              # the cut bank
            elif y > edge:
                k = 'W' if speck(x // 3, 0, 81) < .55 else 'D'   # the lap at the edge
            else:
                f = (y - far) / max(1, edge - far)
                run = math.sin(x * .09 + y * 1.7 + 3 * noise(x, 7)) + (speck(x // 5, y, 82) - .5) * 1.6
                k = 'D' if f < .16 else 'd' if f < .5 else 'A'
                if run > 1.25:
                    k = {'D': 'W', 'd': 'D', 'A': 'd'}[k]         # long flat glints, downstream
                elif run < -1.3:
                    k = {'D': 'd', 'd': 'A', 'A': 'a'}[k]
            g[y][x] = k


def oldmill(g, x0, by):
    """The mill, 58 wide and 60 high, its foot at row `by`; the wheel on the east side."""
    r = random.Random(88)
    wx1 = x0 + 44
    top = by - 30
    m = {}

    def p(x, y, k):
        m[(int(x), int(y))] = k
    cx, cy, rad = x0 + 56, by - 11, 17                            # the wheel, behind the corner
    for y in range(cy - rad - 3, cy + rad + 4):
        for x in range(cx - rad - 3, cx + rad + 4):
            dx, dy = x - cx, y - cy
            d = math.hypot(dx, dy)
            a = math.degrees(math.atan2(dy, dx)) % 360
            if rad - 3.2 < d <= rad:
                p(x, y, 'n' if dx + dy < -12 else 'U' if d > rad - 2 else 'u')
            elif d <= rad - 3.2:
                sp = min((a - 12) % 45, 45 - (a - 12) % 45)
                if d < 3:
                    p(x, y, '3' if dx + dy < 0 else '2')
                elif math.radians(sp) * d < 1.1 and not (190 < a < 215):   # one spoke is gone
                    p(x, y, 'n' if dy < 0 else 'U')
            elif d <= rad + 2.6 and (a % 24) < 9 and not (290 < a < 312):  # the paddles, one lost
                p(x, y, 'U' if dy < 0 else 'u')
    for y in range(top, by):                                      # the plaster front
        for x in range(x0 + 3, wx1):
            k = 'w' if x < x0 + 16 else 'x' if speck(x // 3, y // 2, 83) < .82 else 'e'
            if y > by - 9:                                        # its stone footing
                row = (y - by + 9) // 3
                j = (x + row * 4) % 8
                k = '2' if (y - by + 9) % 3 == 2 or j == 0 else '4' if x < x0 + 18 and j < 5 else '3'
            p(x, y, k)
    for (px, py, w, h) in ((x0 + 27, top + 12, 9, 6), (x0 + 7, by - 15, 6, 4)):   # plaster fallen from the laths
        for y in range(h):
            for x in range(w):
                if ((x - w / 2 + .5) / (w / 2)) ** 2 + ((y - h / 2 + .5) / (h / 2)) ** 2 < 1.05:
                    p(px + x, py + y, 'M' if (y % 2) else 'N')
    for x in (x0 + 3, x0 + 4, x0 + 21, x0 + 22, wx1 - 2, wx1 - 1):                 # timbers
        for y in range(top, by - 9):
            p(x, y, 'U' if x % 2 else 'u')
    for x in range(x0 + 3, wx1):
        p(x, top + 9, 'U')
        p(x, top + 10, 'u')
    for y in range(top + 13, top + 20):                           # a window, shuttered on one side
        for x in range(x0 + 9, x0 + 17):
            p(x, y, 'u' if x in (x0 + 9, x0 + 16) or y in (top + 13, top + 19) else 'U' if x < x0 + 13 else '1')
    for y in range(by - 15, by):                                  # the door, ajar on the dark
        for x in range(x0 + 25, x0 + 35):
            if y > by - 15 or x0 + 26 < x < x0 + 33:
                p(x, y, 'u' if x in (x0 + 25, x0 + 34) else 'K' if x > x0 + 31 else 'n' if (x - x0) % 3 else 'U')
    peak = top - 25
    for y in range(peak, top + 3):                                # the slate roof, hipped, its eave sagging
        f = (y - peak) / (top + 3 - peak)
        lo, hi = x0 + 13 - 15 * f, x0 + 33 + 15 * f
        for x in range(int(lo), int(hi) + 1):
            sag = 1.6 * math.sin((x - x0) / 47 * math.pi)
            yy = int(y + sag)
            c = (y - peak) % 4
            k = 'A' if x < x0 + 18 and c == 1 else 'V'
            if c == 0 or (c == 3 and (x + (y // 4) * 3) % 6 == 0):
                k = 'Q'
            p(x, yy, k)
    for (hx, hy, w) in ((x0 + 29, top - 9, 7), (x0 + 11, top - 4, 5)):               # shingles gone, the rafters
        for y in range(4):
            for x in range(w - (y % 2)):
                p(hx + x, hy + y, 'u' if x % 3 else 'U')
    for x, y in ((x0 + 6, top + 1), (x0 + 7, top + 1), (x0 + 8, top), (x0 + 36, top - 14), (x0 + 37, top - 14), (x0 + 37, top - 13), (x0 + 20, top - 24), (x0 + 21, top - 24)):
        p(x, y, 'h')                                             # moss
    for y in range(peak - 7, peak + 5):                           # the chimney
        for x in range(x0 + 27, x0 + 33):
            p(x, y, '2' if x == x0 + 32 or (y - peak) % 3 == 0 else '4' if x == x0 + 27 else '3')
    for (x, y), k in m.items():
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            q = (x + dx, y + dy)
            if q not in m and y + dy < by + 1 and 0 <= q[0] < W and 0 <= q[1] < H:
                g[q[1]][q[0]] = 'm'
    for (x, y), k in m.items():
        if 0 <= x < W and 0 <= y < H:
            g[y][x] = k
    return cx, cy, rad


def mill_path(g, foot):
    """Trodden earth from the mill's door to the clearing, wider as it comes nearer, its edges worn."""
    way = ((64, foot + 1, 6), (66, foot + 7, 7), (75, foot + 14, 8), (92, foot + 20, 10), (116, foot + 24, 13))
    for (x0, y0, w0), (x1, y1, w1) in zip(way, way[1:]):
        n = 4 * max(abs(x1 - x0), abs(y1 - y0))
        for i in range(n + 1):
            f = i / n
            cx, cy, w = x0 + (x1 - x0) * f, y0 + (y1 - y0) * f, w0 + (w1 - w0) * f
            for y in range(int(cy - w * .3) - 1, int(cy + w * .3) + 2):
                for x in range(int(cx - w), int(cx + w) + 1):
                    d = ((x - cx) / w) ** 2 + ((y - cy) / (w * .32)) ** 2
                    if not (0 <= x < W and HZ < y < H) or g[y][x] not in 'JHjhIi':
                        continue
                    if d < .55 or d < 1 and bayer(x, y) > (d - .55) / .45:
                        g[y][x] = 'z' if speck(x // 3, y // 2, 95) < .18 else 'Z' if speck(x // 2, y, 96) > .8 else 'X'


def mill_line(x, x0, by):
    """The row where the ground meets the mill's footing at column x: high on the meadow side, over
    half of the footing, and down to the water at the wheel's corner."""
    f = max(0, min(1, (x - x0 - 2) / 43))
    return by - 3 + int(11.5 * f ** 1.35 + .5)


def mill_rise(g, noise, x0, by):
    """The low rise the mill was built on, over the river's floods: its crest hides a little of the water
    behind, its front rolls down to the clearing."""
    n = PNoise(400, 14, 131)
    for x in range(4, x0 + 46):
        up = 8.5 * math.exp(-((x - x0 - 14) / 21) ** 2)
        edge = int(mill_bank(x, noise)) + 3
        crest = int(edge - 2 - up + (n(x, 0) - .5) * 2)
        for y in range(crest, edge + 1):
            g[y][x] = 'h' if y == crest and up > 1.5 else 'j' if y < crest + 3 or bayer(x, y) < .5 else 'J'
    for x in range(6, x0 + 60):                                   # the front of it, turned from the light
        d = (x - x0 - 16) / 40
        if abs(d) >= 1:
            continue
        low = by + 7 + 9 * math.sqrt(1 - d * d) + (n(x, 40) - .5) * 4
        for y in range(int(low) - 11, int(low) + 5):              # darkest on the steep part, fading up and down
            t = 1 - abs(y - low + 2) / (9 if y < low - 2 else 6)
            if g[y][x] in 'JjH' and bayer(x, y) < t * .8 * (1 - abs(d) ** 3):
                g[y][x] = 'h'


def mill_shore(g, noise, x0):
    """The bank under the wheel, left as the river made it: earth and grass going down into the water,
    a few stones, reeds in two clumps."""
    rim = int(mill_bank(x0 + 96, noise)) + 2
    at = lambda x: max(rim, int(mill_bank(x, noise)))
    for x in range(x0 + 45, x0 + 95):
        e = at(x)
        steep = max(0, at(x - 1) - e) if x > x0 + 46 else 0
        deep = 2 + steep + (speck(x // 4, 0, 121) < .4)
        for k in range(deep):
            g[e + k][x] = 'z' if k == deep - 1 else 'X'
        if speck(x // 3, 1, 123) < .5:                            # grass hanging over the earth
            for k in range(1 + int(speck(x, 1, 123) * 2)):
                g[e + deep - 1 - k][x] = 'I' if k == 0 else 'h'
        if steep < 2 and speck(x // 4, 2, 124) < .45:
            g[e - 1][x] = 'W' if speck(x // 2, 3, 124) < .5 else 'D'
    for x, w in ((x0 + 58, 5), (x0 + 64, 3), (x0 + 84, 4)):
        top = at(x + w // 2) - 1
        for y in range(3):
            for k in range(y == 0, w - (y == 0)):
                g[top + y][x + k] = '4' if y == 0 else '1' if y == 2 else '3' if k < w - 2 else '2'
    for x, h, lean in ((x0 + 70, 7, 0), (x0 + 72, 10, 1), (x0 + 75, 8, 0), (x0 + 88, 9, 0), (x0 + 90, 7, 1)):
        reeds(g, x, at(x) + 2, h, lean)


MILL_SHADE = {'J': 'I', 'H': 'I', 'j': 'I', 'h': 'I', 'I': 'i', 'X': 'z', 'Z': 'z', 'D': 'A', 'd': 'A', 'A': 'a', 'W': 'd'}


def mill_ground(g, x0, by):
    """What seats the mill: a footing of three courses set in the ground, its shade touching it all along
    like the town houses', the doorstep, and grass grown against the stones."""
    r = random.Random(103)
    lo, hi = x0 + 2, x0 + 46                                      # the footing stands out a pixel on each side
    pier = x0 + 39                                                # the wheel's corner, stone up to the axle
    line = lambda x: mill_line(max(lo, min(hi - 1, x)), x0, by)
    for x in range(lo + 3, hi + 8):                               # the shade on the ground
        y0 = line(x)
        for y in range(y0, y0 + 6):
            if y < y0 + 4 or bayer(x, y) < .55:
                g[y][x] = MILL_SHADE.get(g[y][x], g[y][x])
    for x in range(lo, hi):
        foot = line(x)
        top = by - 17 if x >= pier else by - 8
        for y in range(top, foot):
            row, k = divmod(y - by + 88, 4)
            j = (x + (row % 2) * 4) % 8
            if x in (lo, hi - 1) or y == foot - 1:
                c = 'm'
            elif k == 3 or j == 0:
                c = '1'
            elif k == 0:
                c = '5' if x < x0 + 20 else '4'
            else:
                c = '4' if x < x0 + 14 and speck(x // 8, row, 125) < .6 else '3' if x < x0 + 30 or speck(x // 8, row, 126) < .35 else '2'
            if y >= foot - 4 and c not in 'm1' and speck(x // 3, y // 2, 127) < .22:
                c = 'I'                                           # moss low on the stones
            g[y][x] = c
        g[foot][x] = 'i' if speck(x // 2, 0, 106) < .65 else 'u'  # dark where stone and earth touch
    for y in range(by - 15, by):                                  # the door stands before the footing
        for x in range(x0 + 25, x0 + 35):
            if y > by - 9:
                g[y][x] = 'u' if x in (x0 + 25, x0 + 34) else 'K' if x > x0 + 31 else 'n' if (x - x0) % 3 else 'U'
    for x in range(x0 + 23, x0 + 37):                             # the doorstep, and the path worn up to it
        g[by][x] = '5' if x < x0 + 30 else '4'
        g[by + 1][x] = '3'
        g[by + 2][x] = 'm'
        for y in range(by + 3, max(by + 6, line(x) + 3)):
            if x0 + 24 < x < x0 + 37 - (y == by + 3):
                g[y][x] = 'z' if y < by + 5 or speck(x // 2, y, 128) < .4 else 'X'

    def tuft(x, y, h, lean):
        for k in range(h):
            g[y - k][x + (lean if k > h // 2 else 0)] = 'i' if k == 0 else 'I' if k < h - 1 else 'h'
    for x0_, x1_, tall in ((lo - 3, lo + 5, 5), (lo + 9, lo + 13, 3), (lo + 17, lo + 20, 3), (lo + 35, lo + 38, 3)):
        for x in range(x0_, x1_):                                 # grass against the stones, in clumps
            for n in range(1 + (speck(x, 1, 129) < .4)):
                tuft(x, line(x) + 1 + n * 2, r.randint(2, tall), r.choice((-1, 0, 1)))


def howlgrima():
    """The old mill on the south bank of the river, by day, on a low rise of earth: the river runs
    behind the arena and comes in under the wheel; plaster and shingles are gone, reeds stand along the bank."""
    g = grid(W, H, SKY)
    noise = PNoise(W * 2, 60, 85)
    rise = PNoise(W * 2, 70, 86)
    ridge_lit(g, lambda x: 42 + (rise(x, 0) - .5) * 14, HZ + 2, 'JjI', 6)
    far_wood(g, HZ - 3, gaps=((150, 190), (300, 340)), seed=87)
    birds(g, ((250, 18), (258, 22)))
    meadow(g, grass=('JH', 'jjJH', 'IhjJ'), flower_keys='WLvW', flowers=50, shape=6, path=False,
           soft=True)
    mill_river(g, noise)
    things = []
    foot = 95                                                   # the row the mill stands on

    mill_rise(g, noise, 34, foot)
    mill_path(g, foot)

    def mill(g):
        land = [row[:] for row in g]
        cx, cy, rad = oldmill(g, 34, foot)
        for x in range(78, W):                                    # the wheel dips in the river, a little foam where it goes in
            for y in range(cy + 11, cy + rad + 5):
                if g[y][x] != land[y][x]:
                    g[y][x] = land[y][x]
                    if y == cy + 11 and y < mill_bank(x, noise):
                        g[y][x] = 'W' if speck(x // 2, y, 91) < .7 else 'D'
                    elif y < mill_bank(x, noise) and y < cy + 15 and speck(x // 3, y, 89) < .5:
                        g[y][x] = 'a'                             # its shade in the water
        for y in range(foot - 14, foot + 8):                      # the mill's shade on the water beside it
            for x in range(79, 92 - max(0, foot - 6 - y)):
                if g[y][x] in 'DdAW' and y < mill_bank(x, noise) and bayer(x, y) < (92 - x) / 9:
                    g[y][x] = 'A' if g[y][x] in 'DW' else 'a'
        mill_shore(g, noise, 34)
        mill_ground(g, 34, foot)
        for x in range(77, cx + 4):                               # the axle, from its socket in the stone to the hub
            for k, c in enumerate('mnUm'):
                g[cy - 2 + k][x] = c
        for y in range(cy - 3, cy + 3):
            for x in range(74, 78):
                g[y][x] = 'm' if x == 74 or y in (cy - 3, cy + 2) else '1'
    things.append((foot, mill))
    r = random.Random(91)
    for _ in range(34):
        x = r.randrange(W)
        by = int(mill_bank(x, noise)) + r.randint(1, 5)
        if 26 < x < 122:
            continue
        things.append((by, lambda g, a=(x, by, r.randint(7, 13), r.choice((-1, 0, 1))): reeds(g, *a)))
    for (cx, by, rw, rh, seed) in ((330, 96, 17, 17, 92), (300, 84, 8, 8, 93), (16, 120, 11, 11, 94)):
        things.append((by, lambda g, a=(cx, by, rw, rh, seed): boulder(g, *a)))
    things.append((130, lambda g: log(g, 318, 132, 34)))
    things.append((140, lambda g: stones(g, ((262, 132, 0), (300, 150, 1), (88, 150, 1), (130, 98, 0)))))
    draw_sorted(g, things)
    f = grid(W, H)
    bushes_front(f, fruit=4)
    tall_grass_front(f, keys='iIj')
    return overlay(g, f)


def weirmaw():
    """The weir on the river: a stone weir with white water across the back, the river in
    front of it, and a shingle bank where the party stands."""
    g = grid(W, H, SKY)
    noise = PNoise(W * 2, 60, 81)
    ridge(g, lambda x: 38 + noise(x, 0) * 8, 52, keys='JjJ', seed=6)
    far_wood(g, 49, seed=15, size=(2.5, 4.2))
    # the weir: a dam of dressed stone, water sliding over its lip and falling white
    for y in range(44, 62):
        for x in range(W):
            if y < 46:
                g[y][x] = '4' if y == 44 else '3'
            elif y < 52:
                course = (y - 46) % 3 == 2
                joint = (x + (6 if (y - 46) // 3 % 2 else 0)) % 12 == 0
                g[y][x] = 'm' if course or joint else '3' if speck(x, y, 87) < 0.5 else '2'
                if speck(x // 3, y, 88) < 0.18 and not course:
                    g[y][x] = 'V'                                # wet moss on the stones
            else:
                fall = speck(x, 0, 89)
                g[y][x] = 'W' if (y < 56 and fall < 0.6) or speck(x, y, 82) < 0.2 else 'D' if fall < 0.85 else 'd'
    for x0 in range(10, W, 64):                                  # sluice gates in the dam
        for y in range(40, 52):
            for dx in range(14):
                x = x0 + dx
                if x < W:
                    g[y][x] = 'u' if dx in (0, 13) or y == 40 else 'U' if dx % 4 else 'u'
    water_band(g, 62, HZ + 26, lambda y: 0, lambda y: W, glint=0.015)
    # shingle bank: the arena is pebbles, wet at the waterline
    meadow(g, grass=('Ij', 'IjjJ', 'iIhj'), soil='eEf', flower_keys='WvW', flowers=20, path=False, shape=6)
    for y in range(HZ, HZ + 26):
        for x in range(W):
            shore = HZ + 14 + math.sin(x / 30) * 4 + max(0, abs(x - 192) - 120) * 0.15
            if y < shore:
                g[y][x] = ramp_pick((y - HZ) / 26, x, y, [0.5], 'Ad', 0.2) if speck(x, y, 84) > 0.012 else 'D'
            elif y < shore + 2:
                g[y][x] = 'D' if bayer(x, y) < 0.5 else 'e'
    r = random.Random(85)
    for _ in range(140):
        x, y = r.randrange(W), r.randrange(HZ + 18, H)
        if g[y][x] in 'eEf':
            put(g, x, y, ['43', '21'] if depth(y) > 0.5 else ['3'])
    things = [(80, lambda g: reeds(g, 20, 84, 14, 1)), (80, lambda g: reeds(g, 30, 86, 12, -1)),
              (86, lambda g: reeds(g, 360, 90, 14, 1))]
    things.append((140, lambda g: stones(g, ((60, 140, 1), (320, 150, 1), (150, 100, 0)))))
    draw_sorted(g, things)
    f = grid(W, H)
    r = random.Random(86)
    for _ in range(30):
        x = r.choice([r.randrange(0, 80), r.randrange(310, W)])
        reeds(f, x, H - 1, r.randint(16, 30), r.choice((-1, 1)))
    rock_front(f, 40, 30, 26)
    rock_front(f, 360, 30, 22)
    sky_day(g, 7)
    return overlay(g, f)


# ---------- the wood ----------

def trunk(g, cx, top, by, w, keys='uUn', outline='m', roots=True):
    """A straight trunk from `top` to `by`, lit on the left, with root flares at the foot."""
    for y in range(max(0, top), min(by, H)):
        flare = int(max(0, (y - (by - 8))) * 0.9) if roots else 0
        for x in range(cx - w // 2 - flare, cx + (w + 1) // 2 + flare):
            if 0 <= x < W:
                f = (x - (cx - w // 2 - flare)) / max(1, w + 2 * flare)
                c = keys[2] if f < 0.25 else keys[1] if f < 0.7 else keys[0]
                if speck(x, y // 3, cx) < 0.12:
                    c = keys[0]                                   # bark furrows
                g[y][x] = c
        for x in (cx - w // 2 - flare - 1, cx + (w + 1) // 2 + flare):
            if 0 <= x < W and outline:
                g[y][x] = outline


def shafts(g, keys='J', strength=0.22, seed=91, region=(0, HZ + 40)):
    """Light falling in slanted bands from the top left, dithered over whatever is there."""
    r = random.Random(seed)
    bands = [(r.uniform(-60, W), r.uniform(8, 18)) for _ in range(5)]
    for y in range(region[0], region[1]):
        for x in range(W):
            for (bx, bw) in bands:
                d = abs((x - y * 0.55) - bx)
                if d < bw and bayer(x, y) < strength * (1 - d / bw) and g[y][x] not in 'm':
                    g[y][x] = keys


def forest(night=False, middle=112):
    g = grid(W, H, 'g')
    # the depth of the wood: hazy trunks, then darker ones, under a canopy
    for y in range(0, HZ + 4):
        for x in range(W):
            g[y][x] = ramp_pick(y / (HZ + 4), x, y, [0.35, 0.7], 'VQt', 0.06)
    r = random.Random(92)
    for _ in range(22):
        trunk(g, r.randrange(W), 0, HZ + 2, r.randint(3, 5), keys='QtQ', outline=None, roots=False)
    for _ in range(9):
        trunk(g, r.randrange(W), 0, HZ + 4, r.randint(6, 9), keys='uUU', outline=None)
    puffs(g, [(x, r.uniform(-4, 10), r.uniform(14, 24)) for x in range(-10, W + 20, 26)], 93, dark=0.1, keys='JjIig', outline='m')
    puffs(g, [(x, r.uniform(16, 26), r.uniform(8, 12)) for x in range(0, W, 34)], 94, dark=0.2, keys='jIiig')
    meadow(g, grass=('Ij', 'iIIj', 'giIi'), flower_keys='WLW', flowers=20, shape=7, tufts=1400, middle=middle)
    # leaf litter on the floor
    for _ in range(900):
        x, y = r.randrange(W), r.randrange(HZ + 4, H)
        if g[y][x] in 'giIj':
            g[y][x] = r.choice('uUnY' if depth(y) > 0.3 else 'Un')
    things = []
    for (cx, by, w) in ((30, 104, 18), (356, 110, 20), (84, 84, 10), (300, 84, 11), (250, 74, 7), (130, 74, 6)):
        things.append((by, lambda g, a=(cx, by, w): (shadow(g, a[0] + a[2], a[1] + 1, a[2] * 1.6, 3),
                                                     trunk(g, a[0], 0, a[1], a[2]))))
    def ferns(g, cx, by, s):
        for k in range(-3, 4):
            for j in range(int(9 * s)):
                x, y = int(cx + k * j * 0.5 * s), int(by - j * (1.3 - abs(k) * 0.25))
                if 0 <= x < W and 0 <= y < H:
                    g[y][x] = 'j' if j > 5 * s else 'I' if j > 2 else 'i'
    for (cx, by, s) in ((60, 112, 1.2), (330, 120, 1.3), (110, 90, 0.8), (276, 96, 0.9), (20, 140, 1.4)):
        things.append((by, lambda g, a=(cx, by, s): ferns(g, *a)))
    things.append((132, lambda g: log(g, 250, 132, 44)))
    things.append((150, lambda g: (put(g, 342, 150, MUSHROOM), put(g, 351, 152, MUSHROOM_S), put(g, 80, 160, MUSHROOM))))
    things.append((140, lambda g: stones(g, ((150, 96, 0), (230, 140, 1), (90, 150, 0)))))
    draw_sorted(g, things)
    shafts(g)
    f = grid(W, H)
    trunk(f, 8, 0, H + 6, 26)
    trunk(f, 378, 0, H + 6, 22)
    puffs(f, [(30, 0, 30), (70, -4, 22), (350, 2, 28), (310, -6, 20)], 95, dark=0.3, keys='IiigK', outline='m')
    for (cx, s) in ((50, 2.2), (90, 1.6), (300, 1.8), (346, 2.4)):
        ferns(f, cx, H - 1, s)
    puffs(f, [(60, 214, 16), (330, 214, 14)], 96, dark=0.4, keys='IiggK', outline='m')
    return overlay(g, f)


def rootmother():
    """The heart of the hollow by night: huge roots arching out of the dark, fireflies, a glow."""
    g = forest(middle=112 + BOSS_DROP)
    relight(g, NIGHT)
    relight(g, {'Q': 'b', 't': 'b', 'V': 'Q', 'J': 'I'})
    # roots: thick curves out of the dark, coming from the sides and the back
    def root(cx, top, bend, w, seed):
        for y in range(top, HZ + 30):
            x = cx + math.sin((y - top) / 18 + seed) * bend
            ww = w + (y - top) * 0.04
            for xx in range(int(x - ww), int(x + ww) + 1):
                if 0 <= xx < W:
                    f = (xx - (x - ww)) / (2 * ww)
                    g[y][xx] = 'n' if f < 0.2 else 'U' if f < 0.65 else 'u'
            for xx in (int(x - ww) - 1, int(x + ww) + 1):
                if 0 <= xx < W:
                    g[y][xx] = 'm'
    for (cx, top, bend, w, seed) in ((60, 0, 14, 5, 0), (120, 6, 10, 3, 1), (270, 0, 12, 4, 2), (330, 4, 16, 6, 3), (200, 10, 8, 2, 4)):
        root(cx, top, bend, w, seed)
    r = random.Random(97)
    for _ in range(40):                                           # fireflies
        x, y = r.randrange(8, W - 8), r.randrange(10, H - 40)
        g[y][x] = 'L'
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            if g[y + dy][x + dx] not in 'L':
                g[y + dy][x + dx] = 'y' if r.random() < 0.5 else g[y + dy][x + dx]
    for (cx, cy) in ((96, 128), (300, 132), (60, 170), (330, 176)):  # glowing caps
        put(g, cx, cy, ['.TdT.', 'TDTDT', '..D..'])
    return g


# ---------- halls and tunnels ----------

WALL = HZ + 8      # where the back wall meets the floor


def floor(g, stone=True, keys='23', line='1', size=(14, 10), arena=None, seed=101):
    """A floor in perspective from WALL down: flags (or packed earth) that shrink with distance."""
    n = PNoise(512, 40, seed)
    for y in range(WALL, H):
        for x in range(W):
            wx, wz = world(x, y)
            v = n(wx * 2, wz * 2)
            c = ramp_pick(v - depth(y) * 0.08, x, y, [0.5], keys, 0.12)
            if stone:
                row = int(wz // size[1])
                off = (row % 2) * size[0] / 2
                if (wz % size[1]) < 0.8 + (1 - depth(y)) * 0.6 or ((wx + off) % size[0]) < 0.5 + depth(y) * 0.4:
                    c = line
            g[y][x] = c
            if arena:
                a = arena(wx, wz, x, y)
                if a:
                    g[y][x] = a


def course_wall(g, y0, y1, keys='32', mortar='m', bw=16, bh=6, seed=102):
    """Dressed stone: courses of blocks, joints staggered, lit from the top left."""
    for y in range(y0, y1):
        for x in range(W):
            row = (y - y0) // bh
            if (y - y0) % bh == bh - 1 or (x + (bw // 2 if row % 2 else 0)) % bw == 0:
                g[y][x] = mortar
            else:
                g[y][x] = keys[0] if speck(x // 4, y // 3, seed + row) < 0.55 - x / W * 0.3 else keys[1]


def arch(g, cx, top, w, base, fill=None, frame='4', inner='1'):
    """An arched opening: posts up to the spring, a round head; `fill(x, y)` paints inside."""
    r = w / 2
    spring = top + r
    for y in range(top, base):
        for x in range(int(cx - r) - 3, int(cx + r) + 4):
            if not (0 <= x < W):
                continue
            dx = x - cx
            inside = abs(dx) < r and (y >= spring or dx * dx + (y - spring) ** 2 < r * r)
            rim = abs(dx) < r + 3 and (y >= spring or dx * dx + (y - spring) ** 2 < (r + 3) ** 2)
            if inside:
                g[y][x] = fill(x, y) if fill else inner
            elif rim:
                g[y][x] = frame if dx < 0 else '3'


def pillar(g, cx, top, base, w=10):
    def setp(x, y, c):
        if 0 <= x < W and 0 <= y < H:
            g[y][x] = c
    for y in range(top, base):
        for x in range(cx - w // 2, cx + w // 2):
            f = (x - (cx - w // 2)) / w
            setp(x, y, '5' if f < 0.2 else '4' if f < 0.55 else '3' if f < 0.85 else '2')
        if y in (top, top + 1, base - 2, base - 1):
            for x in (cx - w // 2 - 2, cx - w // 2 - 1, cx + w // 2, cx + w // 2 + 1):
                setp(x, y, '4' if x < cx else '2')
    for x in (cx - w // 2 - 3, cx + w // 2 + 2):
        for y in (top, base - 1):
            setp(x, y, 'm')


def shelf(g, x0, y0, w, h, seed):
    """A bookcase: oak frame, shelves of coloured spines, a gap here and there."""
    r = random.Random(seed)
    for y in range(y0, y0 + h):
        for x in range(x0, x0 + w):
            g[y][x] = 'u' if x in (x0, x0 + w - 1) or y in (y0, y0 + h - 1) else 'U' if x in (x0 + 1, x0 + w - 2) else 'u'
    y = y0 + 2
    while y + 7 < y0 + h:
        x = x0 + 2
        while x < x0 + w - 3:
            bw = r.choice((2, 2, 3))
            if r.random() < 0.1:
                x += bw
                continue
            col = r.choice('RBGYPrMV')
            hb = r.randint(5, 7)
            for yy in range(y + 7 - hb, y + 7):
                for xx in range(x, min(x + bw, x0 + w - 2)):
                    g[yy][xx] = col if xx == x else ('Y' if yy == y + 7 - hb + 1 and r.random() < 0.3 else col)
            x += bw
        for xx in range(x0 + 1, x0 + w - 1):
            g[y + 7][xx] = 'n'
        y += 8


def candle(g, x, by):
    put(g, x, by - 6, ['.O.', '.L.', '.W.', '.W.', '.4.', '323'])


def glow(g, cx, cy, rad, keys='OY', strength=0.5):
    """Warm light thrown around a flame: dithered, only on what is darker than it."""
    for y in range(int(cy - rad), int(cy + rad) + 1):
        for x in range(int(cx - rad), int(cx + rad) + 1):
            if 0 <= x < W and 0 <= y < H:
                d = math.hypot(x - cx, (y - cy) * 1.3) / rad
                if d < 1 and bayer(x, y) < (1 - d) * strength and g[y][x] in '12mKbpgiuzQt':
                    g[y][x] = {'1': '2', '2': '3', 'm': '2', 'K': 'u', 'b': 'p', 'p': 'P', 'g': 'i', 'i': 'I',
                               'u': 'U', 'z': 'X', 'Q': 'V', 't': 'V'}.get(g[y][x], g[y][x])


def books_heap(g, x, by, seed, n=6):
    r = random.Random(seed)
    for k in range(n):
        col = r.choice('RBGYPM')
        bw, bh = r.randint(5, 8), 2
        xx, yy = x + r.randint(-3, 3), by - k * 2
        for j in range(bh):
            for i in range(bw):
                if 0 <= xx + i < W:
                    g[yy - j][xx + i] = 'W' if i == bw - 1 else col


def archive(warden=False):
    g = grid(W, H, '1')
    # vaulted ceiling in shadow, then the wall of dressed stone
    for y in range(0, 14):
        for x in range(W):
            g[y][x] = ramp_pick(y / 14, x, y, [0.5], 'Km', 0.15)
    course_wall(g, 14, WALL)
    # pillars and arched bays between them
    bays = (48, 144, 240, 336)
    for cx in bays:
        if warden and cx in (144, 240):
            continue
        arch(g, cx, 22, 60, WALL, fill=None, inner='u')
        shelf(g, cx - 28, 42, 56, WALL - 42, cx)
    for cx in (0, 96, 192, 288, 384):
        if warden and cx == 192:
            continue
        pillar(g, cx, 16, WALL)
    if warden:
        # the sealed vault: a great round door banded with iron, its runes awake
        cx, cy, rad = 192, 46, 34
        for y in range(10, WALL):
            for x in range(cx - 40, cx + 41):
                d = math.hypot(x - cx, (y - cy) * 1.05)
                if d < rad + 5 and y < WALL:
                    g[y][x] = '3' if d > rad + 2 else ('2' if d > rad else None) or g[y][x]
                if d <= rad:
                    ring = int(d) % 9
                    g[y][x] = '1' if ring in (0, 1) else '2' if (x - cx) < 0 else '1'
                    if ring == 0 and speck(x, y, 5) < 0.6:
                        g[y][x] = 'T'
                    if abs(x - cx) < 2 or abs(y - cy) < 2:
                        g[y][x] = '3'
        glow(g, cx, cy, 46, strength=0.35)
        for y in range(WALL, WALL + 4):
            for x in range(cx - 30, cx + 31):
                g[y][x] = '2'
    else:
        # a tall window over the middle bay, rune-light in its glass
        def glass(x, y):
            if (x - 192) % 9 == 0 or (y - 18) % 10 == 0:
                return 'm'
            return ramp_pick((y - 18) / 46, x, y, [0.35, 0.7], 'DTV', 0.1)
        arch(g, 192, 18, 44, WALL - 8, fill=glass, frame='4')
    # the floor: flags, worn round the middle
    def worn(wx, wz, x, y):
        ex, ez = world(W / 2, 114 + (BOSS_DROP if warden else 0))
        d = math.hypot((wx - ex) / 40, (wz - ez) / 26)
        if warden:
            if abs(d - 0.85) < 0.05 + depth(y) * 0.02:
                return 'T'
            if abs(d - 0.7) < 0.03 and int(math.atan2(wz - ez, wx - ex) * 6) % 2:
                return 'V'
            return None
        if d < 0.9:
            if d > 0.82:
                return 'R'
            if abs(d - 0.66) < 0.035 or abs(d - 0.2) < 0.04:
                return 'Y'
            return 'r' if speck(int(wx * 2), int(wz), 3) < 0.9 else 'R'
        return None
    floor(g, arena=worn)
    if not warden:
        # light from the window across the floor
        for y in range(WALL, H):
            for x in range(W):
                if abs(x - (192 + (y - WALL) * 0.5)) < 22 + (y - WALL) * 0.25 and bayer(x, y) < 0.18:
                    g[y][x] = {'1': '2', '2': '3', '3': '4', 'r': 'R', 'R': 'o'}.get(g[y][x], g[y][x])
    things = []
    for (x, by, seed) in ((70, 100, 1), (300, 104, 2), (40, 150, 3)):
        things.append((by, lambda g, a=(x, by, seed): books_heap(g, *a)))
    for (x, by) in ((120, 86), (262, 88), (100, 130), (290, 128)):
        things.append((by, lambda g, a=(x, by): (candle(g, *a), glow(g, a[0] + 1, a[1] - 5, 14))))
    things.append((140, lambda g: stones(g, ((330, 140, 1), (60, 120, 0)))))
    draw_sorted(g, things)
    f = grid(W, H)
    pillar(f, 12, 150, H, 22)                                     # a broken column, near
    for y in range(146, 152):
        for x in range(0, 26):
            if speck(x, y, 7) < 0.6 - (y - 146) * 0.1:
                f[y][x] = '4'
    books_heap(f, 330, H - 2, 9, 10)
    rock_front(f, 370, 26, 20, keys='4321')
    for (x0, d) in ((0, 1), (W - 1, -1)):                         # cobwebs in the top corners
        for k in range(0, 26, 2):
            for j in range(26 - k):
                if (j + k) % 6 == 0 or j == k:
                    xx, yy = x0 + d * j, k
                    if 0 <= xx < W:
                        f[yy][xx] = '4'
    return overlay(g, f)


def warren(king=False):
    g = grid(W, H, 'u')
    # an earth wall under a low ceiling, roots through it, tunnel mouths
    n = PNoise(512, 10, 111)
    for y in range(0, WALL):
        for x in range(W):
            v = n(x, y * 2)
            g[y][x] = ramp_pick(v + y / WALL * 0.3, x, y, [0.45, 0.7], 'uUz', 0.08)
            if y < 10 + math.sin(x / 23) * 4:
                g[y][x] = 'K' if y < 6 + math.sin(x / 23) * 4 else 'm'
    for (cx, w, top) in ((70, 46, 30), (300, 54, 26)) if not king else ((50, 40, 34), (334, 40, 34)):
        for y in range(top, WALL):
            for x in range(cx - w // 2, cx + w // 2):
                dx = (x - cx) / (w / 2)
                if dx * dx + ((y - WALL) / (WALL - top)) ** 2 < 1:
                    g[y][x] = 'K' if dx * dx + ((y - WALL) / (WALL - top)) ** 2 < 0.7 else 'm'
    r = random.Random(112)
    for _ in range(26):                                           # roots hanging down
        x, ln = r.randrange(W), r.randint(8, 30)
        for k in range(ln):
            xx = x + int(math.sin(k / 4 + x) * 1.5)
            if 0 <= xx < W:
                g[k + 4][xx] = 'n' if k % 5 else 'U'
    # wooden props holding the roof
    for cx in ((130, 254) if not king else (100, 160, 224, 284)):
        for y in range(8, WALL):
            for x in (cx, cx + 1, cx + 2, cx + 3):
                g[y][x] = 'n' if x == cx else 'U' if x < cx + 3 else 'u'
        for x in range(cx - 14, cx + 18):
            for y in (8, 9, 10):
                if 0 <= x < W:
                    g[y][x] = 'n' if y == 8 else 'U' if y == 9 else 'u'
    if king:
        # the king's heap: a high-backed seat of planks and scrap on a low mound, under lamps
        for y in range(52, WALL + 8):
            for x in range(140, 245):
                d = ((x - 192) / 52) ** 2 + ((y - (WALL + 8)) / 18) ** 2
                if d < 1:
                    g[y][x] = 'z' if d > 0.8 else 'X' if speck(x // 3, y // 2, 113) < 0.6 else 'z'
        for y in range(22, 62):
            for x in range(170, 215):
                edge = x in (170, 214) or y == 22
                g[y][x] = 'm' if edge else 'U' if (x - 170) % 7 else 'u'
                if y > 46 and 176 <= x <= 208:
                    g[y][x] = 'R' if y < 50 else 'r'               # the cushion
        for x in range(166, 220, 6):
            put(g, x, 16, ['.3.', '343', '.2.', '.2.', '.2.', '.2.'])   # spikes of scrap on the back
        put(g, 186, 10, ['Y.Y.Y', 'YYYYY', 'yLyLy'])              # a crown hung on the seat
        for (x0, y0) in ((150, 56), (226, 58), (160, 64), (214, 66)):
            put(g, x0, y0, ['4334', '3y23', '.22.'])                # pots, pans, a shield
        for (x, y) in ((30, 30), (110, 22), (270, 24), (352, 30)):
            put(g, x, y, ['.u.', 'uOu', 'OLO', 'uOu'])            # lanterns
            glow(g, x + 1, y + 2, 24, strength=0.45)
        for _ in range(60):                                        # ore in the walls
            x, y = r.randrange(W), r.randrange(14, WALL - 4)
            if g[y][x] in 'uUz':
                put(g, x, y, ['YL', 'yY'])
    else:
        for (x, y) in ((190, 26),):
            put(g, x, y, ['.u.', 'uOu', 'OLO', 'uOu'])
            glow(g, x + 1, y + 2, 30, strength=0.4)
    def trodden(wx, wz, x, y):
        ex, ez = world(W / 2, 114 + (BOSS_DROP if king else 0))
        d = math.hypot((wx - ex) / 44, (wz - ez) / 28) + (bf.PN_EDGE(wx, wz) - 0.5) * 0.4
        if d < 0.9:
            return 'u' if speck(x // 2, y // 2, 114) < 0.015 else 'z'
        if d < 1.0:
            return 'z' if bayer(x, y) < (1.0 - d) * 8 else None
        return None
    floor(g, stone=False, keys='XZ', arena=trodden, seed=116)
    for _ in range(300):
        x, y = r.randrange(W), r.randrange(WALL + 2, H)
        if g[y][x] in 'XZ' and r.random() < 0.5:
            put(g, x, y, ['z'] if depth(y) < 0.4 else ['zX', '.z'])
    things = []
    for (x, by) in ((70, 108), (320, 112), (150, 86), (240, 84)):
        things.append((by, lambda g, a=(x, by): put(g, a[0], a[1] - 3, ['W4.4W', '.454.', 'W4.4W'] if a[0] % 2 else ['5W5', '.4.'])))
    for (cx, cy) in ((40, 130), (340, 128), (110, 100)):
        things.append((cy, lambda g, a=(cx, cy): put(g, a[0], a[1], ['.TdT.', 'TDTDT', '..D..'])))
    things.append((140, lambda g: stones(g, ((60, 140, 1), (310, 150, 1), (140, 96, 0), (250, 100, 0)))))
    if king:
        for (x0, by) in ((30, 104), (320, 110)):                 # heaps of scrap
            things.append((by, lambda g, a=(x0, by): [put(g, a[0] + i * 3, a[1] - (i % 4), [r.choice(('34', '2y', 'n3', '4U'))]) for i in range(14)]))
    draw_sorted(g, things)
    f = grid(W, H)
    rock_front(f, 40, 44, 40, keys='Unum')
    rock_front(f, 350, 48, 36, keys='Unum')
    for x in range(0, W, 7):                                      # roots across the top, near
        ln = int(10 + speck(x, 0, 115) * 20)
        for k in range(ln):
            xx = x + int(math.sin(k / 3 + x) * 2)
            if 0 <= xx < W:
                f[k][xx] = 'U' if k % 4 else 'u'
    return overlay(g, f)


# ---------- the shell grotto ----------
GROTTO_ROCK = 'K1m2'                     # the bare rock, dark to light: the grotto's map uses the same
SHELL_KEYS = (('k', 's', 'S', 'w'), ('z', 'X', 'Z', 'w'), ('2', '3', '4', '5'), ('l', '3', '4', 'W'),
              ('k', 'N', 'q', 'S'))        # dark, body, light, rim
SHELL_DARK = {'W': '4', '5': '3', '4': '3', '3': '2', '2': '1', 'l': 'm', 'w': 'x', 'S': 's', 's': 'k', 'k': 'u',
              'Z': 'X', 'X': 'z', 'z': 'u', 'q': 'N', 'N': 'M', 'x': 'z', 'm': '1', '1': 'K'}
GROTTO_POOL = (72, 97, 44, 11)           # centre and radii: left of the enemies, clear of the commands


def wall_shell(g, cx, cy, r, keys, kind, to=(W / 2, 104), ink='K'):
    """A shell stuck to the rock with its mouth turned towards `to`, the middle of the cave: a fan
    whose ribs open that way, or a whelk with its point behind and its long mouth on that side."""
    dark, body, light, rim = keys
    a = math.atan2(to[1] - cy, to[0] - cx)
    ux, uy = math.cos(a), math.sin(a)
    for y in range(int(cy - r * 1.6) - 2, int(cy + r * 1.6) + 3):
        for x in range(int(cx - r * 1.6) - 2, int(cx + r * 1.6) + 3):
            if not (0 <= x < W and 0 <= y < H):
                continue
            dx, dy = x + .5 - cx, y + .5 - cy
            f, l = (dx * ux + dy * uy) / r, (dy * ux - dx * uy) / r      # towards the mouth, and across
            lit = -(dx * .55 + dy * .8) / r
            if kind == 'fan':
                f += 1                                                   # from the hinge outwards
                d = math.hypot(f, l) / 1.8
                ang = math.atan2(l, f)
                if d > 1.16 or abs(ang) > 1.05:
                    continue
                if d > 1 or abs(ang) > .9:
                    g[y][x] = ink
                elif d > .86:
                    g[y][x] = rim
                else:
                    g[y][x] = dark if int((ang + 2) * 5.5) % 2 and d > .25 else light if lit > -.1 else body
            else:
                # half width along the shell: a point at the back, widest at the mouth, a short lip
                t = (f + 1.2) / 2.1
                half = .86 * math.sin(min(1, max(0, t) / .66) * math.pi / 2) if t < .66 else .86 * math.sqrt(max(0, 1 - ((t - .66) / .36) ** 2))
                edge = half - abs(l)
                if edge < -1.05 / r or t < -.04 or t > 1.06:
                    continue
                m = math.hypot((f - .42 - l * .2) / .27, (l - .1) / .56)
                if edge < 0:
                    g[y][x] = ink
                elif m < .5:
                    g[y][x] = 'K'
                elif m < .85:
                    g[y][x] = dark
                elif m < 1.25 and f > .3:
                    g[y][x] = rim
                else:                                                    # the turns, slanting across
                    band = (f * 1.0 + l * .45 + 2) * 2.1 % 1
                    g[y][x] = dark if band < .24 else light if lit > .1 else body


def grotto_glow(g):
    """The light of the pool, the one green T: strong on the rock behind it, fainter on the floor."""
    px, py, rx, ry = GROTTO_POOL
    for y in range(H):
        for x in range(W):
            if y < WALL + 4:
                d = math.hypot((x - px) / 92, (y - WALL - 8) / 74)
            else:
                d = math.hypot((x - px) / 96, (y - py) / 34)
            if d < 1:
                v = (1 - d) * .55 + (math.sin(x / 5 + y / 3) * math.sin(x / 9 - y / 4)) * .08
                b, c = bayer(x, y), g[y][x]
                if c in 'K':
                    if b < v * .35:
                        g[y][x] = 't'
                elif c in '1m2ulzk':
                    if b < v:
                        g[y][x] = 't'
                elif b < v * .75:
                    g[y][x] = 'T' if c in '45WwSZT' else 't'


def grotto():
    rock = GROTTO_ROCK
    g = grid(W, H, rock[1])
    n, m = PNoise(512, 24, 131), PNoise(512, 8, 132)
    for y in range(WALL):
        for x in range(W):
            v = n(x, y * 1.6) * .65 + m(x, y * 1.6) * .35
            roof = 9 + 6 * math.sin(x / 41 + 1) + 4 * math.sin(x / 17) + ((x - W / 2) / W * 2) ** 2 * 12
            g[y][x] = rock[0] if y < roof - 4 else rock[1] if y < roof else ramp_pick(v, x, y, [.36, .52], rock[1:], .06)
    px, py, rx, ry = GROTTO_POOL
    def way(x, y):                                                 # the passage going on, on the right
        return math.hypot((x - 268) / 25, (y - WALL) / 37) + (m(x, y) - .5) * .22
    for y in range(WALL):
        for x in range(236, 300):
            if way(x, y) < 1:
                g[y][x] = rock[0]
            elif way(x, y) < 1.12:
                g[y][x] = rock[1]
    r = random.Random(133)
    # the shells: big ones first, then smaller ones in the gaps, thinning out towards the roof
    placed = []
    for lo, hi, tries in ((6.5, 8.5, 260), (4.4, 6, 1400), (2.8, 3.8, 3600)):
        for _ in range(tries):
            x, y, rad = r.uniform(-4, W + 4), r.uniform(10, WALL + 4), r.uniform(lo, hi)
            keep = .1 + 1.0 * (y / WALL) ** 1.3 + (n(x * 1.3, y * 1.3) - .5) * 2.4
            if y - rad < 10 or r.random() > keep or way(x, y) < 1 + rad / 30:
                continue
            if all(math.hypot(x - a, y - b) > (rad + c) * .95 for a, b, c in placed):
                placed.append((x, y, rad))

    def trodden(wx, wz, x, y):
        ex, ez = world(W / 2, 114)
        d = math.hypot((wx - ex) / 44, (wz - ez) / 28) + (bf.PN_EDGE(wx, wz) - .5) * .4
        if d < .9:
            return 'z' if speck(x // 2, y // 2, 134) > .02 else 'u'
        if d < 1:
            return 'X' if bayer(x, y) < (1 - d) * 8 else None
        return None
    floor(g, stone=False, keys='zX', arena=trodden, seed=135)
    for x in range(W):                                             # the foot of the wall in shadow
        dp = 2 + int(n(x, 90) * 5)
        for y in range(WALL, WALL + dp + 3):
            g[y][x] = 'u' if y < WALL + dp or bayer(x, y) < .5 else g[y][x]
    for _ in range(420):                                           # crushed shell in the sand
        x, y = r.randrange(W), r.randrange(WALL + 6, H)
        if g[y][x] in 'zX' and r.random() < .6:
            put(g, x, y, r.choice((['Z'], ['Z'], ['u'], ['uZ'], ['w'])) if depth(y) < .5 else
                r.choice((['uZ'], ['Zu'], ['wZ', '.u'], ['uu'])))
    for x, y, rad in sorted(placed, key=lambda t: t[1]):           # on the wall, and heaped at its foot
        keys = SHELL_KEYS[r.choice((0, 1, 1, 2, 2, 2, 3, 4))]
        lit = 1.15 - math.hypot((x - px) / 150, (y - WALL) / 70) + r.uniform(-.25, .25)
        for _ in range(0 if lit > .5 else 1 if lit > -.3 else 2):   # the further from the light the darker
            keys = tuple(SHELL_DARK.get(k, k) for k in keys)
        wall_shell(g, x, y, rad, keys, 'fan' if r.random() < .45 else 'whelk', ink='K' if rad > 4 else '1')
    # the pool
    for y in range(H):
        for x in range(W):
            d = math.hypot((x - px) / rx, (y - py) / ry) + (n(x, y * 2) - .5) * .3
            if d < 1.22 and y > WALL:
                if d >= 1.1:
                    if bayer(x, y) < .55:
                        g[y][x] = 'u'
                elif d >= 1:
                    g[y][x] = '3' if y < py else '1'
                elif d > .86:
                    g[y][x] = 't'
                else:
                    g[y][x] = 'T'
    for x, y, k in ((52, 93, 5), (80, 91, 8), (64, 98, 9), (90, 99, 6), (74, 103, 5), (46, 99, 4)):
        for i in range(k):
            g[y][x + i] = 'W' if i in (1, 2) else 't'
    for y in range(WALL, H):                                       # the sand darkens away from the middle
        for x in range(W):
            d = math.hypot((x - W / 2) / 210, (y - 128) / 92)
            if g[y][x] in 'Xz' and bayer(x, y) < (d - .5) * 1.5:
                g[y][x] = 'z' if g[y][x] == 'X' else 'U'
    grotto_glow(g)
    things = []
    for x, by, rad, i in ((24, 104, 4, 0), (116, 92, 3.4, 1), (112, 108, 4.4, 2), (286, 88, 3.6, 3), (318, 104, 5, 0),
                          (344, 96, 4, 2), (20, 138, 6, 1), (330, 142, 6.5, 4), (250, 80, 3, 1), (296, 152, 5, 2)):
        things.append((by, lambda g, a=(x, by, rad, i): (
            shadow(g, a[0] + a[2] * .5, a[1], a[2] * 1.4, 1.8),
            wall_shell(g, a[0], a[1] - a[2] * .8, a[2], SHELL_KEYS[a[3]], 'whelk' if a[3] % 2 else 'fan'))))
    things.append((150, lambda g: stones(g, ((60, 150, 1), (330, 128, 1), (270, 100, 0), (140, 84, 0)))))
    draw_sorted(g, things)
    f = grid(W, H)                                                 # near rocks, crusted like the walls
    rock_front(f, 30, 60, 44, keys='21mK')
    rock_front(f, 362, 56, 40, keys='21mK')
    near = []
    for lo, hi, tries in ((8, 10, 300), (5, 6.5, 500), (3, 4, 700)):
        for _ in range(tries):
            x, y, rad = r.choice((r.uniform(0, 90), r.uniform(306, W))), r.uniform(172, H + 4), r.uniform(lo, hi)
            xx, yy = min(W - 1, int(x)), min(H - 1, int(y))
            if f[yy][xx] != '.' and all(math.hypot(x - a, y - b) > (rad + c) * 1.02 for a, b, c in near):
                near.append((x, y, rad))
    for x, y, rad in sorted(near, key=lambda t: t[1]):
        keys = tuple(SHELL_DARK.get(k, k) for k in r.choice(SHELL_KEYS))
        if r.random() < .5:
            keys = tuple(SHELL_DARK.get(k, k) for k in keys)
        wall_shell(f, x, y, rad, keys, r.choice(('fan', 'whelk')), to=(W / 2, 130))
    return overlay(g, f)


def vale():
    return overlay(bf.ground(), bf.front(0))


def night_of(day_fn, moon, soft=False):
    """The day scene relit for the night, with a night sky where the day sky was (the soft
    one, bf.sky_night_soft, for the Vale's fields)."""
    def make():
        g = day_fn(sky=False)
        if soft:
            relight(g, dict(NIGHT_FIELD, D='2', d='1'))       # far hills slate, not teal
            bf.sky_night_soft(g, moon, 5, bottom=HZ + 2, where=lambda x, y: g[y][x] == SKY)
        else:
            relight(g, NIGHT)
            sky_night(g, moon)
        return g
    return make


def with_sky(fn, soft=False):
    """Call a scene builder that leaves the sky as SKY, then paint a day sky (or not): the
    soft one with cumulus (bf.sky_soft) for the Vale's fields, the older one elsewhere."""
    def make(sky=True):
        g = fn()
        if sky and soft:
            bf.sky_soft(g, 4, bottom=HZ + 2, where=lambda x, y: g[y][x] == SKY)
        elif sky:
            sky_day(g)
        return g
    return make


def vale_sky_free():
    """The vale field with its sky left as SKY, so it can take a night sky: battlefield's own
    ground and front, on a back without the day sky."""
    def back():
        return bf.far_planes(grid(W, H, SKY))
    day_back = bf.back
    bf.back = back
    try:
        return overlay(bf.ground(), bf.front(0))
    finally:
        bf.back = day_back


SCENES = {
    'vale': vale,
    'night': lambda: night_vale(),
    'hills': with_sky(hills, soft=True),
    'hills_night': night_of(with_sky(hills, soft=True), (80, 16), soft=True),
    'pasture': with_sky(pasture, soft=True),
    'pasture_night': night_of(with_sky(pasture, soft=True), (320, 12), soft=True),
    'marsh': with_sky(marsh),
    'marsh_night': night_of(with_sky(marsh), (200, 14)),
    'forest': forest,
    'ruins': archive,
    'warren': warren,
    'grotto': grotto,
    'mudscrap_king': lambda: warren(king=True),
    'archive_warden': lambda: archive(warden=True),
    'rootmother': rootmother,
    'greymane': greymane,
    'howlgrima': with_sky(howlgrima, soft=True),
    'weirmaw': weirmaw,
}


def night_vale():
    g = vale_sky_free()
    relight(g, NIGHT_FIELD)
    bf.sky_night_soft(g, (300, 12), 5, bottom=HZ + 2, where=lambda x, y: g[y][x] == SKY)
    bf.fireflies(g, [(34, 96), (62, 104), (88, 90), (318, 98), (344, 106), (366, 94), (300, 150), (70, 150),
                     (24, 132), (356, 140), (236, 80), (150, 84), (112, 166), (284, 172)])
    return g


def build(name):
    g = SCENES[name]()
    assert not any(SKY in row for row in g), name
    return g


def sprites():
    return [(OUT, sprite_text(f'bs_{name}', W, H, [('base', build(name))])) for name in SCENES]
