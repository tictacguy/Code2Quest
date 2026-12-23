"""Summer ground textures, 64x64, seamless, no tile grid."""
import math
import random

from common import PNoise, bayer, fbm, grid, ramp_pick, sprite_text

P = 64


# ---------- grass ----------
def grass():
    """128x128 (the largest ground the engine takes). The light and dark patches are small and
    the darkest and lightest tones rare, so a wide meadow shows no large shape repeating every
    eight tiles; the noise is bent by another noise so they come in irregular shapes, never in
    rows."""
    G = 128
    n = fbm(G, 11, ((32, .3), (16, .35), (8, .22), (4, .13)))
    wx, wy = fbm(G, 71, ((32, .6), (16, .4))), fbm(G, 73, ((32, .6), (16, .4)))
    g = grid(G, G)
    for y in range(G):
        for x in range(G):
            v = n(x + (wx(x, y) - 0.5) * 20, y + (wy(x, y) - 0.5) * 20)
            c = 'j'
            if v < 0.4 and bayer(x, y) < (0.4 - v) * 2.4:
                c = 'I'                                           # shade as a dither, never a blot
            elif v > 0.6 and bayer(x, y) < (v - 0.6) * 2.4:
                c = 'J'
            g[y][x] = c
    r = random.Random(5)
    # tufts: little blades, darker than where they stand, a light tip
    darker = {'J': 'j', 'j': 'I', 'I': 'i'}
    lighter = {'J': 'f', 'j': 'J', 'I': 'j'}
    pts = []
    while len(pts) < 280:
        x, y = r.randrange(G), r.randrange(G)
        if all(min(abs(x - a), G - abs(x - a)) + min(abs(y - b), G - abs(y - b)) > 5 for a, b in pts[-400:]):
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
                    g[(y + dy) % G][(x + dx) % G] = d
        # tip light above first blade
        if l != 'f':
            g[(y - 1) % G][x % G] = l
    # speckles of sun
    for _ in range(240):
        x, y = r.randrange(G), r.randrange(G)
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
    """128x128, one tone almost everywhere: the variation is all small (grain, short ripples,
    soft patches in a light dither), so a wide beach shows no checks or blots repeating."""
    G = 128
    n = fbm(G, 31, ((16, .45), (8, .35), (4, .2)))
    broad = fbm(G, 37, ((32, .6), (16, .4)))
    g = grid(G, G)
    for y in range(G):
        for x in range(G):
            v = n(x, y) * 0.75 + broad(x, y) * 0.25
            c = 'E'
            if v < 0.36 and bayer(x, y) < (0.36 - v) * 2.2:
                c = 'e'                                           # a damper patch, as a dither
            elif v > 0.64 and bayer(x, y) < (v - 0.64) * 2.2:
                c = 'f'                                           # a drier one
            g[y][x] = c
    r = random.Random(3)
    for _ in range(150):                                          # ripples: short wavy dashes
        x0, y0 = r.randrange(G), r.randrange(G)
        L = r.randint(3, 7)
        for i in range(L):
            yy = y0 + round(math.sin(i * 0.9 + x0) * 0.7)
            g[yy % G][(x0 + i) % G] = 'e'
            g[(yy - 1) % G][(x0 + i) % G] = 'f'
    for _ in range(260):                                          # grains
        x, y = r.randrange(G), r.randrange(G)
        g[y][x] = r.choice('eef')
    return g


# ---------- water: teal, broad soft swells, small waves that rise and fall ----------
W = 128
WAVE_DX, WAVE_DY = 10, 5               # how far apart the waves keep
CALM, SWELL = 20, 13                    # how far apart dark strokes keep: in calm water, in the swells


def water():
    """128x128, the largest ground the engine takes, so a wide sea repeats only every eight
    cells. Nothing in it may bunch, or the bunches come back every eight cells as a grid: the
    dark strokes of deeper water and the small waves both fill the sea evenly, each keeping
    its neighbours at a distance (the strokes a little closer where a broad, faint noise runs
    low). Never a dither: a dither prints as a grid. The waves rise and fall where they are,
    each a dash, then a crest, then a dash again; their turns in the loop are dealt out so
    every frame's crests are spread as evenly as the waves, and nothing jumps. A crest now
    and then carries a glint."""
    n = fbm(W, 43, ((64, .5), (32, .3), (16, .2)))
    wx, wy = fbm(W, 77, ((32, .6), (16, .4))), fbm(W, 79, ((32, .6), (16, .4)))
    depth = lambda x, y: n(x + (wx(x, y) - 0.5) * 28, y + (wy(x, y) - 0.5) * 28)

    def far(pts, x, y, dx, dy):
        return all(min(abs(x - a), W - abs(x - a)) > dx or min(abs(y - b), W - abs(y - b)) > dy
                   for a, b, *_ in pts)

    base = grid(W, W, 'A')
    r = random.Random(13)
    strokes = []                       # deep water: short dark strokes, two or three pixels
    for _ in range(30000):
        x, y = r.randrange(W), r.randrange(W)
        # each stroke keeps its neighbours at a distance, closer in the swells where the noise
        # runs low: the strokes fill the sea evenly, a little thicker there, broad and faint,
        # so the texture's period stays below what the eye picks up across a wide sea
        deep = min(1.0, max(0.0, (0.62 - depth(x, y)) / 0.4))
        if not far(strokes, x, y, round(CALM - (CALM - SWELL) * deep), 2):
            continue
        strokes.append((x, y))
        for i in range(r.choice((2, 2, 3))):
            base[y][(x + i) % W] = 'a'
    rw = random.Random(17)
    waves = []                         # (x, y, phase, glint)
    for _ in range(20000):
        # the waves fill the sea evenly too: each keeps its neighbours at a distance, so they
        # never bunch into groups that come back every eight cells
        x, y = rw.randrange(W), rw.randrange(W)
        if far(waves, x, y, WAVE_DX, WAVE_DY) and far(strokes, x, y, 3, 2):
            waves.append((x, y))
    # the phases: each wave takes the turn whose other waves lie furthest from it, among the
    # turns not yet full, so every frame's crests are spread as evenly as the waves themselves
    # and every frame is as bright
    def gap(a, b):
        dx = min(abs(a[0] - b[0]), W - abs(a[0] - b[0]))
        dy = min(abs(a[1] - b[1]), W - abs(a[1] - b[1]))
        return math.hypot(dx, dy * 2)
    turns = [[], [], []]
    full = -(-len(waves) // 3)
    for wv in waves:
        open_ = [t for t in range(3) if len(turns[t]) < full]
        t = max(open_, key=lambda t: (min((gap(wv, o) for o in turns[t]), default=W), -len(turns[t])))
        turns[t].append(wv)
    waves = [(x, y, t, rw.random() < 0.3) for t in range(3) for (x, y) in turns[t]]
    # one wave's three looks, in turn: rising, the crest, falling back
    LOOK = [["..xx."], [".xxx.", "x...x"], [".xx.."]]
    frames = []
    for f in range(3):
        g = [row[:] for row in base]
        for (x, y, ph, glint) in waves:
            k = (f + ph) % 3
            for dy, row in enumerate(LOOK[k]):
                for dx, ch in enumerate(row):
                    if ch == 'x':
                        g[(y + dy) % W][(x + dx) % W] = 'd'
            if glint and k == 1:
                g[y % W][(x + 2) % W] = 'D'
        frames.append((f'f{f}', g))
    return frames


# ---------- pond: still fresh water in the woods ----------
def pond():
    """Still fresh water: teal and lagoon green in soft patches, close in tone so it reads calm,
    with a few glints that drift slowly and no foam. The bank is the tile's edge colour."""
    depth = fbm(P, 47, ((32, .5), (16, .35), (8, .15)))
    rg = random.Random(29)
    glints = [(rg.randrange(P), rg.randrange(P), rg.choice([3, 4, 5])) for _ in range(10)]
    frames = []
    for f in range(3):
        g = grid(P, P)
        for y in range(P):
            for x in range(P):
                g[y][x] = ramp_pick(depth(x, y), x, y, [0.4, 0.62], 'tta', 0.08)
        for (gx, gy, w) in glints:
            ox = gx + f
            for dx in range(w):
                g[gy][(ox + dx) % P] = 'a' if dx in (0, w - 1) else 'A'
                if 0 < dx < w - 1:
                    g[(gy + 1) % P][(ox + dx) % P] = 't'      # the dark side of the ripple
        for (gx, gy, _) in glints[:3]:
            g[(gy + 9) % P][(gx + 7 - f) % P] = 'd'          # a sparkle that blinks across
        frames.append((f'f{f}', g))
    return frames


def river():
    """Fresh running water in the sea's own blue, a touch greener (a light dither of teal), so a
    river meets the sea without a seam; streaks of current slide along and a few sparkles. Its
    tile draws a bank of mud round it."""
    depth = fbm(P, 53, ((32, .5), (16, .35), (8, .15)))
    rs = random.Random(43)
    streaks = [(rs.randrange(P), rs.randrange(P), rs.choice([4, 5, 6, 7])) for _ in range(18)]
    frames = []
    for f in range(3):
        g = grid(P, P)
        for y in range(P):
            for x in range(P):
                v = depth(x, y)
                c = 'A'
                if random.Random(x * 131 + y * 977 + 57).random() < 0.04:
                    c = 't'                                       # the touch of green, scattered
                elif v < 0.38 and bayer(x, y) < (0.38 - v) * 1.5:
                    c = 'a'                                       # deeper water, as the sea's
                g[y][x] = c
        for (sx, sy, w) in streaks:
            ox = sx + f * 2
            for dx in range(w):
                g[sy][(ox + dx) % P] = 'd' if 0 < dx < w - 1 else 'A'
        for (sx, sy, _) in streaks[:4]:
            g[(sy + 11) % P][(sx + 5 + f * 2) % P] = 'D'
        frames.append((f'f{f}', g))
    return frames


def river_mouth():
    """Where a river meets the sea: the river's own water, which is the sea's blue, with broken
    water in it. Its tile lies above both with no bank, so it runs into each with no seam."""
    rf = random.Random(61)
    foam = [(rf.randrange(P), rf.randrange(P), rf.choice([3, 4, 5, 6])) for _ in range(14)]
    frames = []
    for f, (name, g) in enumerate(river()):
        g = [r[:] for r in g]
        for (fx, fy, w) in foam:
            for dx in range(w):
                g[fy][(fx + dx + f) % P] = 'W' if dx % 2 == 0 else 'D'
        frames.append((name, g))
    return frames


# ---------- cobble: a light, warm village pavement ----------
def cobble(body='x', lit='w', shade='4', joint='e', deep='X', grey=('4', '5', 'e')):
    """Rounded stones of about 9 pixels, packed without a grid, lit from the top left.
    Stone and joint are close in tone, so the pavement stays calm and people read on it."""
    r = random.Random(13)
    seeds = []
    for gy in range(7):
        for gx in range(7):
            seeds.append(((gx + .5 + r.uniform(-.32, .32)) * P / 7, (gy + .5 + r.uniform(-.32, .32)) * P / 7))
    tone = [r.random() for _ in seeds]
    g = grid(P, P)

    def wrap(d):
        d = abs(d) % P
        return min(d, P - d)
    for y in range(P):
        for x in range(P):
            ds = sorted((math.hypot(wrap(x - sx), wrap(y - sy) * 1.12), i) for i, (sx, sy) in enumerate(seeds))
            (d0, i0), (d1, _) = ds[0], ds[1]
            sx, sy = seeds[i0]
            ox = (x - sx + P / 2) % P - P / 2
            oy = (y - sy + P / 2) % P - P / 2
            if d1 - d0 < 1.1:
                # the joint, a shade darker below and right of a stone
                g[y][x] = deep if (ox + oy > 0 and bayer(x, y) < .5) else joint
                continue
            # a few stones are a light cool grey instead, for variety without dither
            b, li, sh = grey if tone[i0] < .2 else (body, lit, shade)
            edge = d1 - d0
            side = (ox + oy) / max(d0, 1)
            if edge < 2.6 and side < -.35:
                c = li
            elif edge < 2.4 and side > .45:
                c = sh
            else:
                c = b
            g[y][x] = c
    return g


# ---------- field: wheat in soft, wavy rows ----------
def field():
    """Ears of wheat planted along rows that wave across the field, not a grid. Each row stands
    in front of the one behind it; ears differ in height, tips catch the sun in patches, and
    a paler ear shows here and there.
    Light from the top: a lit tip, a gold body, a shaded foot."""
    tone = fbm(P, 51, ((16, .6), (8, .4)))
    tall = fbm(P, 57, ((8, .6), (4, .4)))
    g = grid(P, P, 'n')
    tau = math.tau
    rows = 8
    rp = random.Random(61)
    pale = {(rp.randrange(P), rp.randrange(rows)) for _ in range(22)}
    for r in range(rows + 1):          # one extra row so the top wraps cleanly
        for x in range(P):
            base = r * P // rows + 1.6 * math.sin(tau * 2 * x / P + r * .7) + .8 * math.sin(tau * 3 * x / P + 1.3)
            b = int(round(base)) + (x % 2)          # neighbouring ears stand a pixel apart
            h = 3 + int(round(2.4 * tall(x, b % P)))
            sunny = tone(x, b % P) > .45
            body, tip = 'Y', ('L' if sunny else 'Y')
            if (x, r % rows) in pale:
                body, tip = 'Z', 'E'                 # here and there a paler ear
            for k in range(h + 2):
                yy = (b - k) % P
                if k == 0:
                    c = 'y'                          # the furrow at its foot
                elif k == 1:
                    c = 'n'                          # shade low on the stalk
                elif k == h + 1:
                    c = tip
                else:
                    c = body
                g[yy][x] = c
    return g


TERRAIN = 'assets/sprites/tiles/terrain.sprite'
TOWN = 'assets/sprites/tiles/town.sprite'


# ---------- swamp: murky marsh water ----------
def swamp():
    """128x128, f0-f2. Dark pools in the murky water, as the 16x16 tile had them, but of many
    sizes, set at random, so a wide marsh shows no tile grid. They gather on fine noise, which
    leaves small stretches of open water between them: wide ones would be the one shape you
    could pick out where the texture repeats. Some pools carry a tuft of weed at their east
    end that sways; a few glints come and go."""
    G = 128
    r = random.Random(43)
    gate = fbm(G, 59, ((16, .5), (8, .35), (4, .15)))
    sizes = [(10, 5), (9, 5), (8, 4), (6, 4), (5, 5), (5, 4), (4, 4), (4, 3)]   # the tile's own: 10x5, 5x5, 4x4
    weights = [3, 3, 2, 2, 3, 2, 1, 1]

    def wrap(d):
        d = abs(d) % G
        return min(d, G - d)

    pools = []
    tries = 0
    while len(pools) < 400 and tries < 20000:
        tries += 1
        w, h = r.choices(sizes, weights)[0]
        cx, cy = r.uniform(0, G), r.uniform(0, G)
        if gate(cx, cy) < 0.48:
            continue                                               # open water here
        if any(wrap(cx - a) < (w + pw) / 2 + 1 and wrap(cy - b) < (h + ph) / 2 + 1
               for a, b, pw, ph in pools):
            continue
        pools.append((cx, cy, w, h))
    frames = []
    for f in range(3):
        g = grid(G, G, 't')
        for cx, cy, w, h in pools:
            x0, y0 = int(cx - w / 2), int(cy - h / 2)
            for j in range(h):
                for i in range(w):
                    u = (i + 0.5 - w / 2) / (w / 2)
                    v = (j + 0.5 - h / 2) / (h / 2)
                    if u * u + v * v < 1.0:
                        g[(y0 + j) % G][(x0 + i) % G] = 'g'
        rw = random.Random(7)
        for k, (cx, cy, w, h) in enumerate(pools):
            if w < 5 or rw.random() > 0.55:
                continue
            ph = rw.randrange(3)
            dx = (0, 1, 0)[(f + ph) % 3]
            ex, ey = int(cx + w / 2) - 1 + dx, int(cy - h / 2) + h - 1
            for i, c in ((0, 'h'), (1, 'G')):
                g[ey % G][(ex + i) % G] = c
            for i in range(3):
                g[(ey + 1) % G][(ex + i) % G] = 'G'
        rg = random.Random(11)
        for _ in range(64):
            x, y, ph = rg.randrange(G), rg.randrange(G), rg.randrange(3)
            k = (f + ph) % 3
            if k == 2 or g[y][x] != 't':
                continue
            g[y][x] = 'T'
            if k == 1 and g[y][(x + 1) % G] == 't':
                g[y][(x + 1) % G] = 'T'
        frames.append((f'f{f}', g))
    return frames


def sprites():
    return [
        (TERRAIN, sprite_text('grass', 128, 128, [('base', grass())],
                              'summer meadow grass, one 128x128 texture so no tile grid shows')),
        (TERRAIN, sprite_text('path', P, P, [('base', path())], 'packed earth with pebbles, 64x64')),
        (TERRAIN, sprite_text('river', P, P, river(),
                              'running fresh water for wide rivers, f0-f2: streaks of current slide along')),
        (TERRAIN, sprite_text('river_mouth', P, P, river_mouth(),
                              'where a river meets the sea, f0-f2: fresh and salt water mixed, a little foam')),
        (TERRAIN, sprite_text('sand', 128, 128, [('base', sand())], 'pale beach sand with wind ripples, 128x128, its variation all small')),
        (TERRAIN, sprite_text('water', W, W, water(),
                              'teal sea, 128x128: dark strokes and small waves spread evenly, the waves rise and fall, 3-frame loop')),
        (TERRAIN, sprite_text('swamp', 128, 128, swamp(),
                              'murky marsh water, f0-f2: dark pools of many sizes at random, 128x128 so no tile grid shows')),
        (TERRAIN, sprite_text('pond', P, P, pond(), 'still green pond water, mirrored crowns and slow glints, 3-frame loop')),
        (TERRAIN, sprite_text('field', P, P, [('base', field())],
                              'Wheat in rows that wave, ears of uneven height, ripe and pale patches, 64x64.')),
        (TOWN, sprite_text('cobble', P, P, [('base', cobble())],
                           'Village cobbles: light, warm stones close in tone to their joints, 64x64,\n'
                           'so the square stays calm and people read on it.')),
    ]
