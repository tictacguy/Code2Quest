"""The three story bosses redrawn, each in two phases: Skarrow, Orrimund and Vaedris. Each is laid
out on a 96 x 96 grid and sculpted at any size k times that (k = 4/3 gives 128 x 128), so the
figure is as fine at either size. Bodies are sculpted (sculpt.py): rounded masses lit from the top
left in several tones, a spot of shine on what is glossy, a fleck of grain on what is rough, a
darker seam where one mass lies over another, an ink outline. Stones and bark are their own solids
with bevelled, chipped edges. Teeth, eyes, runes, glints and effects go on after, at the pixel
size of the finished frame.

Phase 1 is the boss as the party meets it; phase 2, below half its life, is the same creature
changed in shape, pose and parts, not in colour alone. Standard library only."""
import math

from sculpt import Sculpt, arm, aura, brawn_arm, brawn_leg, brawn_torso, fist, flame, inside, put, rim, rows

N = 96          # the layout grid; a frame is round(N * k) pixels square
K128 = 128 / 96

SKIN = ['g', 'G', 'I', 'h', 'j', 'H']
GOLD = ['u', 'y', 'Y', 'L', 'W']
POT_INSIDE = ['K', 'u', 'y']
CLOAK = ['K', 'r', 'R', 'o']
LINING = ['K', 'r', 'r', 'R']
LEATHER = ['K', 'u', 'U', 'k', 'n']
IRON = ['1', '2', '3', '4', '5']
TEAL_FIRE = ('t', 'T', 'd', 'D', 'W')


def _h(seed, i):
    """A repeatable number in [0, 1) for a seed and an index."""
    v = math.sin(seed * 12.9898 + i * 78.233) * 43758.5453
    return v - math.floor(v)


def each(g, k, x0, y0, x1, y1):
    """The pixels of the finished frame over a box of the layout, each with its layout point."""
    for y in range(max(0, int(y0 * k)), min(len(g), int(y1 * k) + 1)):
        for x in range(max(0, int(x0 * k)), min(len(g[0]), int(x1 * k) + 1)):
            yield x, y, (x + .5) / k, (y + .5) / k


def line(g, x0, y0, x1, y1, key, w=1):
    n = int(max(abs(x1 - x0), abs(y1 - y0)) * 2) + 1
    for i in range(n + 1):
        t = i / n
        x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
        for dx in range(w):
            put(g, x + dx, y, key)


def gem(g, cx, cy, r):
    """The Lantern Stone: a pale teal egg of light, white at its heart."""
    for y in range(int(cy - r - 1), int(cy + r + 2)):
        for x in range(int(cx - r), int(cx + r + 1)):
            d = ((x + .5 - cx) / (r * .8)) ** 2 + ((y + .5 - cy) / r) ** 2
            if d <= 1:
                put(g, x, y, 'W' if d < .12 else 'D' if d < .4 else 'd' if d < .75 else 'T')


def warts(g, pts, key='G'):
    for x, y in pts:
        x, y = int(x), int(y)
        if 0 <= y < len(g) and 0 <= x < len(g[0]) and g[y][x] not in '.K':
            put(g, x, y, key)


def _end(g, pose, k):
    """The finished frame; hit is the same figure knocked back two pixels."""
    if pose == 'hit':
        d = round(2 * k)
        return [r[d:] + ['.'] * d for r in g]
    return g


# ---------- Skarrow, King of Scrap ----------

def skarrow_head(s, x, y, z, ears=(29, -7), jaw=0):
    """The head: a broad skull, a heavy jaw (opened by `jaw`), a long hooked nose, a jutting brow
    and long ears."""
    for side in (-1, 1):
        s.limb(x + side * 10, y - 1, 5, x + side * ears[0], y + ears[1], 1, SKIN, z0=z - 2, z1=z - 6)
        s.limb(x + side * 12, y - 1, 2.4, x + side * (ears[0] - 6), y + ears[1] + 1, .6, ['K', 'g', 'G'], z0=z - 1, z1=z - 5)
    s.blob(x, y, 14, 11, SKIN, z=z, rz=12)
    s.blob(x, y + 8 + jaw, 15, 7, SKIN, z=z + 5, rz=7)
    for side in (-1, 1):
        s.blob(x + side * 9, y + 4, 5, 4, SKIN, z=z + 7, rz=4)                     # cheekbones
        s.blob(x + side * 6, y - 5, 6.5, 2.6, SKIN, z=z + 10, rz=3, tilt=-side * .45)  # the brow
    s.limb(x, y - 2, 3.2, x - 1, y + 6, 2.4, SKIN, z0=z + 13, z1=z + 15)            # the long nose
    s.blob(x - 1, y + 6, 3, 2.2, SKIN, z=z + 15, rz=2)


def skarrow_face(g, x, y, k, jaw=0, eyes=('L', 'Y'), roar=False):
    """Eyes under the brow, the mouth with crooked teeth: drawn at the frame's own pixel size, the
    face at (x, y) of the layout."""
    cx, cy = x * k, y * k
    big = k > 1.2
    for side in (-1, 1):
        ex = int(cx + side * 6 * k)
        mid = eyes[0] + eyes[1] + (eyes[1] if big else '')
        rows(g, ex - 2, int(cy - 3 * k), ['K' * (len(mid) + 2), 'K' + (mid if side < 0 else mid[::-1]) + 'K',
                                          '.' + 'K' * len(mid) + '.'])
    w = 28 if big else 22
    m = int(cy + 7 * k)
    x0 = int(cx) - w // 2
    up = ['K'] * w
    for i in range(1, w - 1):
        f = i / w
        if f < .34 or f > .66:
            up[i] = 'KWxKWWx'[i % 7]
    rows(g, x0, m, ['K' * w])
    rows(g, x0, m + 1, [''.join(up)])
    jp = round(jaw * k)
    for j in range(jp + 1):
        rows(g, x0 + 1, m + 2 + j, ['K' + ('r' if j < jp - 1 else 'R') * (w - 4) + 'K'])
    lo = ['K'] * (w - 2)
    for f in (.05, .3, .52, .76):
        i = int(f * (w - 2))
        lo[i + 1], lo[i + 2] = 'x', 'W'
    rows(g, x0 + 1, m + 3 + jp, [''.join(lo)])
    put(g, cx - 7 * k, m + 2 + jp, 'W'); put(g, cx + 7 * k, m + 2 + jp, 'W')
    if roar:
        rows(g, int(cx) - 3, m + 2 + jp // 2, ['Ro' + 'o' * (2 if big else 1) + 'oR'])


def pot(s, cx, top, bot, rw, z, tilt=0.0, dents=(), crown=True, crumple=0.0):
    """The golden stew pot he wears for a crown: a round-bellied metal drum, its top edge cut into
    points, a rolled rim at the bottom, knocked in where `dents` (dx, dy, r from its top middle)
    say, tilted by `tilt`. The inside shows dark between the points. `crumple` buckles its side."""
    my = (top + bot) / 2
    ca, sa = math.cos(-tilt), math.sin(-tilt)

    def local(X, Y):
        dx, dy = X - cx, Y - my
        return cx + dx * ca - dy * sa, my + dx * sa + dy * ca

    def back(n):
        c, s_ = math.cos(tilt), math.sin(tilt)
        return (n[0] * c - n[1] * s_, n[0] * s_ + n[1] * c, n[2])

    def inner(X, Y):
        x, y = local(X, Y)
        if ((x - cx) / rw) ** 2 + ((y - top - 2) / 2.6) ** 2 <= 1:
            return z - 2, (0, .3, 1), -.15
        return None

    def body(X, Y):
        x, y = local(X, Y)
        u = (x - cx) / rw
        if bot - 2.6 <= y <= bot + .6 and abs(x - cx) <= rw + 1.4:
            ub = (x - cx) / (rw + 1.4)
            vb = (y - (bot - 1)) / 1.8
            return z + rw * .6 * math.sqrt(max(0, 1 - ub * ub)) + 1.5, back((ub, vb * .9, math.sqrt(max(.05, 1 - ub * ub)))), 0
        if abs(u) > 1:
            return None
        tri = abs(((x - cx) / (rw / 2.5)) % 1 - .5) * 2 if crown else 0
        if not (top + 4.5 * tri <= y <= bot - 2.6):
            return None
        nx, ny = u * 1.15, -.1 + crumple * math.sin(y * 1.3 + x * .4) * .5
        lf = 0.0
        for (dx, dy, r) in dents:
            dd = math.hypot(x - cx - dx, y - top - dy) / r
            if dd < 1:
                nx -= (x - cx - dx) / r * 1.1 * (1 - dd)
                ny -= (y - top - dy) / r * 1.1 * (1 - dd)
                lf -= .08 * (1 - dd)
        return z + math.sqrt(max(0, 1 - u * u)) * rw * .6, back((nx, ny, math.sqrt(max(.05, 1 - u * u)))), lf

    r = rw + 6
    s.solid(cx - r, top - 6, cx + r, bot + 6, inner, POT_INSIDE)
    s.solid(cx - r, top - 6, cx + r, bot + 6, body, GOLD)
    for side in (-1, 1):                                        # the handles
        s.limb(cx + side * (rw - 1), top + 6, 1.3, cx + side * (rw + 3), top + 8, 1.1, GOLD, z0=z + 2, z1=z + 1)
        s.limb(cx + side * (rw + 3), top + 8, 1.1, cx + side * (rw - 1), top + 11, 1.3, GOLD, z0=z + 1, z1=z + 2)


def skarrow(pose='idle', t=0, k=K128):
    """Phase 1: the self-crowned king, pot-bellied and broad, in his red curtain of a cloak, the
    golden stew pot on his head with its points and dents, the stolen Lantern Stone at his chest.
    His weight is on his front foot; one fist shaken over his head, the other levelling the bent
    toasting fork at the party. In act both arms go up and the fork is raised high."""
    s = Sculpt(round(N * k), round(N * k), k)
    b = t if pose == 'idle' else 0
    up = pose == 'act'
    hx = 48 if up else 45                                              # the head leans to the fist
    hem = [(80, 90), (74, 94), (66, 88), (58, 94), (50, 90), (42, 95), (33, 89), (25, 94), (17, 89)]
    s.sheet([(22, 36), (74, 36), (82, 60)] + hem + [(14, 60)], CLOAK, z=-30, bulge=.45)
    s.sheet([(26, 40), (70, 40), (74, 64), (66, 88), (30, 88), (22, 64)], LINING, z=-28, bulge=.3)
    s.shine, s.grain = .35, .5
    brawn_leg(s, 40, 70, 30, 80, 30, 89, 9, SKIN, z=4, foot=(-1, 2, LEATHER))          # the front leg
    brawn_leg(s, 56, 70, 62, 79, 62, 88, 8, SKIN, z=-1, foot=(1, 1.5, LEATHER))
    s.shine, s.grain = .1, .3
    for (x0, x1, y1, cv) in ((34, 44, 84, -.45), (43, 53, 88, .1), (52, 62, 83, .45)):          # the apron, in folds
        s.sheet([(x0, 68), (x1, 68), (x1 - 1, y1 - 3), ((x0 + x1) / 2, y1), (x0 + 1, y1 - 2)], LEATHER, z=16 + (cv == .1) * 2,
                bulge=.7, curve=cv)
    s.shine, s.grain = .35, .5
    brawn_torso(s, 48, 52 + b, 38, 34, SKIN, z=4, belly=1.15, rows_=False)
    s.shine, s.grain = .1, .3
    s.sheet([(30, 67 + b), (66, 67 + b), (66, 71 + b), (30, 71 + b)], LEATHER, z=22, bulge=.2)   # the belt
    s.shine, s.grain = .35, .5
    if up and t:
        brawn_arm(s, 26, 40, 14, 26, 18, 12, 8.5, SKIN, z=6, dz=(2, 6), side=-1)
        fist(s, 19, 9, 7, SKIN, z=10)
    else:
        brawn_arm(s, 26, 40 + b, 11, 29, 12, 15, 8.5, SKIN, z=6, dz=(-2, 2), side=-1)
        fist(s, 12, 10, 7, SKIN, z=6, side=-1)
        s.shine = .6
        s.limb(11.5, 21, 5.6, 12, 18, 5.6, IRON, z0=7, z1=8)                            # an iron cuff
        s.shine = .35
    if up:                                                             # the fork raised high
        hx2, hy2 = 80, 18
        brawn_arm(s, 70, 40, 82, 32, hx2, hy2 + 6, 8.5, SKIN, z=6, dz=(2, 6), side=1)
        s.shine = .6
        s.limb(hx2 + 4, hy2 + 28, 1.6, hx2 + 5, hy2 - 40, 1.6, IRON, z0=12)
        s.shine = .35
        fist(s, hx2, hy2, 7, SKIN, z=15, side=1)
        tip, dirv = (hx2 + 5, hy2 - 40), (0.0, -1.0)
    else:                                                              # levelled at the party
        brawn_arm(s, 70, 42 + b, 84, 56, 70, 63 + b, 8.5, SKIN, z=6, dz=(8, 16), side=1)
        s.shine = .6
        s.limb(91, 34 + b, 1.6, 54, 86, 2.0, IRON, z0=6, z1=30)
        s.shine = .35
        fist(s, 70, 63 + b, 7, SKIN, z=24, side=1)
        tip, dirv = (54, 86), (-.57, .82)
    skarrow_head(s, hx, 27 + b, 14, jaw=3 if up else 0)
    s.shine, s.grain = .9, 0
    pot(s, hx, 2 + b, 17 + b, 13, 16, tilt=-.06, dents=((-6, 7, 3.2), (5, 10, 2.4), (9, 4, 2)))
    s.shine, s.grain = 0, 0
    G = s.render(crease=.7)
    rim(G, s, None, d=(1, -.4))
    q = lambda v: v * k
    px, py = -dirv[1], dirv[0]                                          # the tines, across the shaft
    tx, ty = q(tip[0]), q(tip[1])
    line(G, tx - px * q(5), ty - py * q(5), tx + px * q(5), ty + py * q(5), 'y')
    for o in (-5, 0, 5):
        bx, by = tx + px * q(o), ty + py * q(o)
        ln = q(6 if up else 8)
        line(G, bx, by, bx + dirv[0] * ln + px * q(o) * .15, by + dirv[1] * ln + py * q(o) * .15, 'Y')
        put(G, bx + dirv[0] * (ln + 1), by + dirv[1] * (ln + 1), 'L')
    skarrow_face(G, hx, 27 + b, k, jaw=3 if up else 0, roar=up)
    line(G, q(hx + 6), q(4 + b), q(hx + 16), q(-6), 'K', 2); line(G, q(hx + 7), q(4 + b), q(hx + 16), q(-5), '4')   # the ladle
    for i in range(-11, 12):                                            # the chain
        put(G, q(48 + i), q(41 + b + abs(i) * .45), '3' if i % 2 else '2')
    gem(G, q(48), q(48 + b), q(3.5))
    warts(G, [(q(40), q(60 + b)), (q(57), q(64 + b)), (q(30), q(44 + b)), (q(66), q(41 + b)), (q(hx - 4), q(30 + b))])
    return _end(G, pose, k)


def skarrow_p2(pose='idle', t=0, k=K128):
    """Phase 2: the Lantern Stone has sunk into his chest and its light runs through him in veins.
    He swells: shoulders like boulders, a chest of slabs of muscle, arms heavier than his legs. He
    drops forward onto one set of knuckles, scrap stuck in his back like spines, the pot crumpled
    over one ear, the cloak torn to a rag round his waist, teal fire off his shoulders; his other
    fist is up, ready to come down. In act it does."""
    s = Sculpt(round(N * k), round(N * k), k)
    b = t if pose == 'idle' else 0
    smash = pose == 'act' and t
    s.shine = .5
    for side in (-1, 1):                                       # spines of scrap behind
        for (dx, h) in ((14, 18), (24, 14), (32, 10)):
            s.limb(48 + side * dx, 36, 2.2, 48 + side * (dx + 6), 36 - h, .8, IRON, z0=-10)
    s.shine, s.grain = .4, .6
    brawn_leg(s, 38, 72, 24, 82, 25, 90, 10, SKIN, z=-2, foot=(-1, 2, LEATHER))
    brawn_leg(s, 58, 72, 72, 82, 71, 90, 10, SKIN, z=-2, foot=(1, 2, LEATHER))
    s.shine, s.grain = .1, .3
    s.sheet([(30, 70), (66, 70), (70, 80), (60, 78), (54, 88), (46, 80), (38, 88), (28, 80)], CLOAK, z=10, bulge=.6)
    s.shine, s.grain = .4, .6
    brawn_torso(s, 46, 52 + b, 58, 40, SKIN, z=4, belly=1.0)
    brawn_arm(s, 20, 40 + b, 6, 60, 12, 80, 10.5, SKIN, z=10, dz=(6, 14), side=-1)    # the planted arm
    fist(s, 12, 86, 9.5, SKIN, z=24, down=True, side=1)
    s.shine = .6
    s.limb(9, 70, 7.6, 10, 74, 7.6, IRON, z0=19, z1=20)
    s.shine = .4
    if smash:                                                  # the other fist down too, nearer
        brawn_arm(s, 74, 40, 90, 58, 82, 80, 10.5, SKIN, z=12, dz=(8, 18), side=1)
        fist(s, 82, 86, 10, SKIN, z=30, down=True, side=-1)
        s.shine = .6
        s.limb(86, 70, 7.6, 85, 74, 7.6, IRON, z0=25, z1=26)
    else:                                                      # the fist up over his head
        brawn_arm(s, 74, 36 + b, 90, 26, 84, 13, 10.5, SKIN, z=6, dz=(2, 6), side=1)
        fist(s, 82, 9, 9.5, SKIN, z=10, side=-1)
        s.shine = .6
        s.limb(87, 20, 7.6, 86, 17, 7.6, IRON, z0=11, z1=12)
    s.shine = .4
    skarrow_head(s, 44, 40 + b, 24, ears=(27, 4), jaw=4)
    s.shine, s.grain = .9, 0
    pot(s, 37, 18 + b, 30 + b, 11, 30, tilt=-.42, dents=((-4, 4, 3.5), (3, 7, 3), (6, 2, 2.5), (-1, 9, 2.2)),
        crumple=.8)
    s.shine, s.grain = 0, 0
    G = s.render(crease=.7)
    rim(G, s, ('d', 'D'), d=(.2, -1), cut=.3)
    q = lambda v: v * k
    veins = [((46, 56), (34, 50), (22, 44)), ((46, 56), (58, 50), (72, 40)), ((46, 56), (42, 65), (38, 72)),
             ((46, 56), (52, 65), (56, 72)), ((22, 44), (8, 60), (10, 76)), ((72, 40), (86, 28), (84, 17))]
    for pts in veins:
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            n = int(max(abs(x1 - x0), abs(y1 - y0)) * k) * 2
            for i in range(n + 1):
                x = q(x0 + (x1 - x0) * i / n) + math.sin(i * .7) * .9
                y = q(y0 + (y1 - y0) * i / n + b)
                if 0 <= int(y) < len(G) and 0 <= int(x) < len(G) and G[int(y)][int(x)] not in '.K':
                    put(G, x, y, 'd' if i % 3 else 'D')
    gem(G, q(46), q(56 + b), q(5))
    skarrow_face(G, 44, 40 + b, k, jaw=4, eyes=('D', 'W'), roar=True)
    for x, h, sd in ((14, 16, 0), (22, 21, 1.3), (64, 18, 2.1)):
        flame(G, q(x), q(30 + b), q(h + 2 * t), q(8), keys=TEAL_FIRE, seed=sd + t)
    aura(G, ['D', 'T', 't'], r=3)
    return _end(G, pose, k)


# ---------- Orrimund, Keeper of the First Leaf ----------

STONE = ['F', '2', '3', '4', '5']
STONE_DARK = ['K', 'F', '2', '3', '4']
BRONZE = ['u', 'y', 'Y', 'L']
MOSS_TUFT = ['g', 'G', 'I', 'j']


def stone(s, cx, cy, w, h, ramp, z, rot=0.0, seed=0, bevel=2.4, rough=.16, chip=1):
    """A block of hewn stone, no two alike: an uneven outline about w x h (its corners worn round,
    `chip` of them knocked off), turned by `rot`; its edges bevelled so that the edges toward the
    light shine and the others fall into shade, its face not quite flat. Returns its outline and a
    quad inset on its face for carving, both in layout points."""
    m = 11
    pts = []
    chipped = {int(_h(seed, 99 + c) * m) for c in range(chip)}
    for i in range(m):
        a = 2 * math.pi * i / m + (_h(seed, i) - .5) * .4
        p = 3.2
        r = 1 / ((abs(math.cos(a)) / (w / 2)) ** p + (abs(math.sin(a)) / (h / 2)) ** p) ** (1 / p)
        r *= 1 - rough * _h(seed, i + 50)
        if i in chipped:
            r *= .8
        x, y = r * math.cos(a), r * math.sin(a)
        pts.append((cx + x * math.cos(rot) - y * math.sin(rot), cy + x * math.sin(rot) + y * math.cos(rot)))
    edges = []
    for i in range(m):
        (ax, ay), (bx, by) = pts[i], pts[(i + 1) % m]
        ex, ey = by - ay, -(bx - ax)
        ln = math.hypot(ex, ey) or 1
        ex, ey = ex / ln, ey / ln
        if ex * ((ax + bx) / 2 - cx) + ey * ((ay + by) / 2 - cy) < 0:
            ex, ey = -ex, -ey
        edges.append((ax, ay, bx, by, ex, ey))
    fx, fy = (_h(seed, 7) - .5) * .3, (_h(seed, 8) - .5) * .3

    def fn(X, Y):
        if not inside(pts, X, Y):
            return None
        best, en = 1e9, (0, 0)
        for (ax, ay, bx, by, ex, ey) in edges:
            vx, vy = bx - ax, by - ay
            tt = max(0.0, min(1.0, ((X - ax) * vx + (Y - ay) * vy) / (vx * vx + vy * vy or 1)))
            d = math.hypot(X - ax - vx * tt, Y - ay - vy * tt)
            if d < best:
                best, en = d, (ex, ey)
        if best < bevel:
            tl = (1 - best / bevel) * 1.5
            return z + best * .7, (en[0] * tl + fx, en[1] * tl + fy, 1), 0
        return z + bevel * .7, (fx + math.sin(X * .9 + seed) * .06, fy + math.cos(Y * .8 + seed) * .06, 1), 0
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    s.solid(min(xs), min(ys), max(xs), max(ys), fn, ramp, flat=True)
    c, sn = math.cos(rot), math.sin(rot)
    face = [(cx + u * c - v * sn, cy + u * sn + v * c) for u, v in ((-w * .3, -h * .26), (w * .3, -h * .26), (w * .3, h * .26), (-w * .3, h * .26))]
    return pts, face


def carve(g, face, k, keys=('F', '4'), rowsn=2, seed=0):
    """Runes cut into a stone's face: short strokes in rows, each a dark cut with a lit lip under
    it; a gap between words."""
    (ax, ay), (bx, by), (cx, cy), (dx, dy) = [(x * k, y * k) for x, y in face]
    wpx = math.hypot(bx - ax, by - ay)
    n = max(2, int(wpx / 4.5))
    for r in range(rowsn):
        v = (r + 1) / (rowsn + 1)
        for i in range(n):
            if (i * 7 + r * 3 + seed) % 3 == 0:
                continue
            u = (i + .5) / n
            x = ax + (bx - ax) * u + (dx - ax) * v
            y = ay + (by - ay) * u + (dy - ay) * v
            ln = 1 + (i + r + seed) % 2
            for j in range(ln + 1):
                yy = int(y) - j
                if 0 <= yy < len(g) and 0 <= int(x) < len(g[0]) and g[yy][int(x)] not in '.K':
                    g[yy][int(x)] = keys[0]
            if 0 <= int(y) + 1 < len(g) and g[int(y) + 1][int(x)] not in '.K':
                g[int(y) + 1][int(x)] = keys[1]


def rune_eye(g, cx, cy, r, keys=('t', 'T', 'd', 'D', 'W')):
    """A round eye of rune-light: a dark socket ring, a glowing iris, a slit pupil, a glint."""
    for y in range(int(cy - r - 2), int(cy + r + 3)):
        for x in range(int(cx - r - 2), int(cx + r + 3)):
            d = math.hypot(x + .5 - cx, y + .5 - cy)
            if d <= r + 1.5:
                put(g, x, y, 'K' if d > r else keys[min(4, int((1 - d / r) * 5 + .5))])
    for y in range(int(cy - r * .7), int(cy + r * .7) + 1):
        put(g, cx, y, 'K')
        if r > 8:
            put(g, cx + 1, y, 'K')
    put(g, cx - r * .4, cy - r * .45, 'W')
    put(g, cx - r * .4 + 1, cy - r * .45, 'W')


def crack(g, pts, key='K'):
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        n = int(max(abs(x1 - x0), abs(y1 - y0))) * 2 + 1
        for i in range(n + 1):
            x, y = x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n
            if 0 <= int(y) < len(g) and 0 <= int(x) < len(g[0]) and g[int(y)][int(x)] != '.':
                put(g, x, y, key)


def paper(g, x, y, seed=0):
    """A torn scrap of an archive page caught in a joint, a line of writing on it."""
    rows(g, int(x), int(y), [['KKKK.', 'KwwK.', 'KlwwK', '.KwlK', '..KK.'], ['.KKK', 'KwwK', 'KwlK', 'KwwK', '.KK.']][seed % 2])


def orrimund(pose='idle', t=0, k=K128):
    """Phase 1: a colossus of hewn archive stones bent forward under its own weight, the hump of
    its back higher than its head; stones of every size, worn and chipped, cut with runes, bound
    with straps of green-bronze, moss and torn pages in the joints. The head is a stone of its own,
    low and forward, apart from the body, with one big round rune eye. One arm hangs to the floor
    and leans on its fist; the other is raised. Small stones hang in the air round it. In act both
    fists are up."""
    s = Sculpt(round(N * k), round(N * k), k)
    b = t if pose == 'idle' else 0
    up = pose == 'act'
    faces = []
    s.grain = .5

    def st(cx, cy, w, h, z, rot=0.0, seed=0, ramp=STONE, rn=2, **kw):
        pts, face = stone(s, cx, cy, w * 1.25, h * 1.25, ramp, z, rot=rot, seed=seed, **kw)
        if rn:
            faces.append((face, rn, seed))
        return pts
    st(36, 92, 17, 6, 1, .04, 1, STONE_DARK, 0)                     # feet, legs
    st(61, 92, 17, 6, 1, -.05, 2, STONE_DARK, 0)
    st(36, 84, 14, 10, 3, -.06, 3, rn=1)
    st(61, 84, 14, 10, 3, .07, 4, rn=1)
    st(37, 74, 13, 12, 4, .12, 5, rn=1)
    st(60, 74, 13, 12, 4, -.1, 6, rn=1)
    st(48, 66 + b, 30, 11, 6, .03, 7, rn=1)                         # the pelvis
    st(48, 53 + b, 46, 19, 8, -.04, 8, rn=2)                        # the lower back
    st(48, 20 + b, 30, 13, 5, .05, 9, rn=1)                         # the hump, in three stones
    st(36, 34 + b, 26, 20, 7, .15, 10)
    st(61, 31 + b, 28, 22, 7, -.12, 11)
    st(21, 34 + b, 22, 18, 13, .35, 12, rn=1)                       # shoulders, the right one higher
    st(75, 25 + b, 24, 18, 13, -.4, 13, rn=1)
    st(48, 31 + b, 17, 9, 10, 0, 14, STONE_DARK, 0)                 # the neck, in shadow
    head = st(48, 42 + b, 24, 20, 28, -.06, 15, rn=0, bevel=3)
    if up:                                                          # the left arm raised too
        st(16, 22 - t, 11, 16, 12, .2, 16, rn=1)
        st(15, 8 - t, 24, 15, 14, .12, 17, rn=1)
    else:                                                           # the left arm down to the floor
        st(16, 50 + b, 11, 17, 15, .12, 16, rn=1)
        st(14, 66 + b, 12, 15, 16, .05, 17, rn=1)
        st(13, 84, 24, 15, 18, .02, 18, rn=2)
        for i, x in enumerate((5, 12, 19)):
            st(x, 77, 7, 6, 21, .1 * i, 30 + i, rn=0)
    st(80, 18 - 2 * t * up, 11, 16, 12, -.2, 19, rn=1)              # the right arm, raised
    st(81, 7 - 2 * t * up, 24, 14, 14, -.12, 20, rn=2)
    for (x, y, sd) in ((34, 5, 21), (58, 4, 22), (93, 52, 23), (3, 20, 24), (90, 70, 25)):   # stones in the air
        if up and x < 30:
            continue
        st(x, y + (t if x < 48 else -t), 7, 9, 24, .3 if x < 48 else -.25, sd, rn=1)
    s.shine, s.grain = .6, .2
    straps = [(28, 46, 68, 48, 26), (68, 26, 84, 20, 24)] + ([] if up else [(6, 76, 21, 76, 26)])
    for (x0, y0, x1, y1, z) in straps:
        s.limb(x0, y0 + b, 1.4, x1, y1 + b, 1.4, BRONZE, z0=z, z1=z)  # bronze straps
    s.shine, s.grain = 0, .8
    for (x, y) in ((48, 27), (30, 44), (66, 42), (40, 61), (58, 62), (31, 39), (68, 34), (36, 79), (61, 79)):
        s.blob(x, y + b, 3.2, 2, MOSS_TUFT, z=24, rz=1.6)            # moss in the joints
    s.grain = 0
    G = s.render(crease=.7)
    rim(G, s, None, d=(1, -.4))
    q = lambda v: v * k
    for face, rn, sd in faces:
        carve(G, face, k, rowsn=rn, seed=sd)
    rune_eye(G, q(48), q(42 + b), q(7.5))
    crack(G, [(q(26), q(36 + b)), (q(30), q(42 + b)), (q(27), q(48 + b))])
    crack(G, [(q(68), q(38 + b)), (q(65), q(46 + b)), (q(69), q(56 + b))])
    crack(G, [(q(40), q(48 + b)), (q(44), q(54 + b)), (q(42), q(60 + b))])
    for i, (x, y) in enumerate(((33, 58), (63, 45), (20, 60), (54, 24))):
        paper(G, q(x), q(y + b), i)
    return _end(G, pose, k)


def orrimund_p2(pose='idle', t=0, k=K128):
    """Phase 2: the colossus comes apart. Its stones hang loose in a cloud round a column of
    rune-light, each one turned, the bronze straps snapped, pages blowing from the gaps; the head
    has split in two and the eye, grown huge, hangs open between the halves in a ring of letters on
    a dark disc. One fist hangs low, the other high; its legs lie broken under it."""
    s = Sculpt(round(N * k), round(N * k), k)
    b = t if pose == 'idle' else 0
    up = pose == 'act'
    faces = []
    s.grain = .5

    def st(cx, cy, w, h, z, rot=0.0, seed=0, ramp=STONE, rn=2, **kw):
        pts, face = stone(s, cx, cy, w, h, ramp, z, rot=rot, seed=seed, **kw)
        if rn:
            faces.append((face, rn, seed))
        return pts
    for (x, y, w, h, r, sd) in ((28, 90, 16, 7, .3, 40), (66, 90, 15, 6, -.35, 41), (47, 92, 11, 5, .1, 42)):
        st(x, y, w, h, 0, r, sd, STONE_DARK, 0)                     # its legs, fallen
    sp = 2 * t
    for (x, y, w, h, r, z, sd) in ((25, 60 - sp, 22, 14, -.3, 10, 43), (71, 58 - sp, 22, 15, .3, 10, 44),
                                   (19, 41, 22, 17, .2, 14, 45), (77, 37, 24, 17, -.25, 14, 46),
                                   (48, 75 + sp, 26, 12, .06, 8, 47), (36, 54, 9, 8, .5, 12, 48), (61, 51, 10, 8, -.4, 12, 49)):
        st(x, y + b, w, h, z, r, sd)
    lift = -10 if up else 0
    st(8, 70 + lift + b, 16, 13, 16, -.3, 50)                         # the low fist
    st(87, 12 - lift // 2 + b, 16, 13, 16, .35, 51)                   # the high one
    st(86, 25 + b, 11, 9, 12, .25, 52, rn=1)
    st(8, 57 + b, 11, 9, 12, -.2, 53, rn=1)
    st(28, 15 + b, 18, 21, 16, -.42, 54, bevel=3)                      # the head, split wide
    st(68, 16 + b, 18, 21, 16, .42, 55, bevel=3)
    for (x, y, w, h, sd) in ((6, 12, 7, 9, 56), (48, 5, 9, 6, 57), (10, 86, 8, 6, 58), (88, 82, 8, 6, 59),
                             (92, 50, 6, 8, 60), (14, 27, 8, 7, 61), (84, 64, 9, 7, 62)):
        st(x, y + (t if x < 48 else -t), w, h, 22, .4 if x < 48 else -.4, sd, rn=1)
    s.shine, s.grain = .6, .2
    for (x0, y0, x1, y1) in ((10, 44, 22, 41), (74, 40, 86, 36), (16, 61, 26, 58)):
        s.limb(x0, y0 + b, 1.4, x1, y1 + b, 1.4, BRONZE, z0=20, z1=20)  # snapped straps
    s.shine, s.grain = 0, .8
    for (x, y) in ((20, 33), (74, 30), (48, 69)):
        s.blob(x, y + b, 3, 1.8, MOSS_TUFT, z=22, rz=1.5)
    s.grain = 0
    G = s.render(crease=.7)
    rim(G, s, ('d', 'D'), d=(1, -.1), cut=.3)
    q = lambda v: v * k
    cy = 30 + b
    for x, y, X, Y in each(G, k, 0, 0, N, N):                         # a dark disc behind the eye
        if G[y][x] == '.':
            d = math.hypot(X - 48, Y - cy)
            if d < 17 or (d < 19 and (x + y) % 2):
                G[y][x] = 't'
    for x, y, X, Y in each(G, k, 28, 0, 68, 92):                      # the column of light
        if G[y][x] == '.':
            d = abs(X - 48) / 20
            kk = 'W' if d < .12 else 'D' if d < .3 else 'd' if d < .5 else 'T' if d < .72 else 't'
            if d < .95 and (d < .8 or (x + y) % 2):
                G[y][x] = kk
    for face, rn, sd in faces:
        carve(G, face, k, keys=('t', 'D'), rowsn=rn, seed=sd)
    ring = q(14)
    steps = int(72 * k)
    for i in range(steps):
        if (i // 2) % 4 == 3:
            continue
        a = i / steps * 2 * math.pi + t * .14
        put(G, q(48) + math.cos(a) * ring, q(cy) + math.sin(a) * ring, 'W' if (i // 2) % 2 else 'D')
    rune_eye(G, q(48), q(cy), q(10))
    for i, (x, y) in enumerate(((4, 36), (88, 44), (30, 70))):
        paper(G, q(x), q(y + (t if i % 2 else -t)), i)
    aura(G, ['D', 'T', 't'], r=3)
    return _end(G, pose, k)


# ---------- Vaedris, Lantern of the Deep Roots ----------

BARK = ['K', 'u', 'U', 'z', 'X']
MOSS = ['g', 'G', 'I', 'j', 'J']
HEART = ['u', 'U', 'n', 'Z', 'E']
LANTERN = ('y', 'Y', 'O', 'L', 'W')


def lantern(g, cx, cy, r, keys=LANTERN, frame='u'):
    """A lantern set in a knot of wood for an eye: a dark rim, a cage of bars and the flame
    inside, white at its heart."""
    for y in range(int(cy - r - 1), int(cy + r + 2)):
        for x in range(int(cx - r - 1), int(cx + r + 2)):
            d = ((x + .5 - cx) / (r * .85)) ** 2 + ((y + .5 - cy) / r) ** 2
            if d <= 1:
                put(g, x, y, keys[4] if d < .1 else keys[3] if d < .3 else keys[2] if d < .6 else keys[1])
            elif d <= 1.6:
                put(g, x, y, 'K')
    for dx in (-r * .45, r * .45):                                       # the cage bars
        for y in range(int(cy - r + 1), int(cy + r)):
            if abs(y + .5 - cy) > r * .25:
                put(g, cx + dx, y, frame)
    put(g, cx, cy - r - 1, frame); put(g, cx, cy - r - 2, frame)


def roots(s, base, spread, ramp, z=0.0, lift=0):
    """Roots running out from the foot of the trunk into the ground, each thick at the trunk."""
    for (x0, x1, y1, r) in spread:
        s.limb(x0, base, r, x1, y1 - lift, r * .35, ramp, z0=z, z1=z - 2)
        s.blob(x0 + (x1 - x0) * .35, base + (y1 - base) * .35 - 1, r * .9, r * .7, ramp, z=z + 1, rz=r * .6)


def fingers(s, x, y, ang, n, ln, ramp, z=0.0, spread=.35, r=1.6):
    """Twig fingers fanned from (x, y) about the angle `ang`, each with a bent tip."""
    for i in range(n):
        a = ang + (i - (n - 1) / 2) * spread
        mx, my = x + math.cos(a) * ln * .6, y + math.sin(a) * ln * .6
        s.limb(x, y, r, mx, my, r * .7, ramp, z0=z, z1=z + 1)
        a2 = a + .45 * (1 if i >= n / 2 else -1)
        s.limb(mx, my, r * .7, mx + math.cos(a2) * ln * .45, my + math.sin(a2) * ln * .45, .5, ramp, z0=z + 1)


ASH = ['1', '2', '3', '4', '5']
BLEACHED = ['2', '3', '4', '5', 'W']
EYE_KNOTS = ((38, 40, 6.5), (58, 40, 6.5))
KNOTS = EYE_KNOTS + ((31, 70, 3.4), (63, 60, 3.8), (51, 27, 3), (70, 78, 2.8))


def trunk(s, b, z=6.0, split=0.0, fall=0.0):
    """The stump: a broad round trunk flaring at its foot, its top broken off ragged. Its bark runs
    in ridges that bend round the knots of old branches, with deep cracks between them and breaks
    across the plates; each knot is ringed. `split` opens it down the middle by that many pixels,
    and `fall` tips each half outward from its foot by that angle, as a split stump falls open."""
    def top(X):
        return 20 + 7 * abs(math.sin(X * .31)) + 4 * abs(math.sin(X * .83 + 1)) + 9 * ((X - 48) / 26) ** 2

    def fn(X, Y):
        side = 1 if X >= 48 else -1
        if fall:
            px, py = 48 + side * split, 88 + b
            a = side * fall
            dx, dy = X - px, Y - py
            X, Y = px + dx * math.cos(a) + dy * math.sin(a), py - dx * math.sin(a) + dy * math.cos(a)
            if (X - 48) * side < 0:
                return None
        X0 = X - side * split
        if split and abs(X - 48) < split:
            return None
        Y0 = Y - b
        if Y0 > 88 or Y0 < top(X0):
            return None
        hw = 25 + 13 * max(0.0, (Y0 - 66) / 20) ** 2
        c = 48 + math.sin(Y0 * .08) * 1.5
        u = (X0 - c) / hw
        if abs(u) > 1:
            return None
        nx, ny, nz = u * 1.05, -.1 + .25 * max(0.0, (Y0 - 70) / 18), math.sqrt(1 - u * u)
        flow = X0
        lf = 0.0
        for (kx, ky, kr) in KNOTS:
            dx, dy = X0 - kx, Y0 - ky
            r2 = dx * dx + dy * dy
            flow += 26 * dx / (r2 + 10)
            d = math.sqrt(r2) / kr
            if d < 1.25:
                if .78 < d < 1.0:
                    lf -= .5                                                  # the ring round a knot
                elif d <= .78:
                    nx += dx / kr * .8
                    ny += dy / kr * .8
                    lf += .05
        rid = math.sin((flow - 48) * .95 + math.sin(Y0 * .17) * 1.3)
        lf += rid * .1
        if rid < -.8:
            lf -= .5                                                          # a crack between ridges
        elif (int(Y0) + int(flow / 6.6) * 5) % 13 == 0 and rid > -.2:
            lf -= .3                                                          # a break across a plate
        if Y0 < top(X0) + 1.6:
            ny -= .8                                                          # the broken top's edge
        return z + math.sqrt(max(0, 1 - u * u)) * hw * .5, (nx, ny, nz), lf
    s.solid(0, 0, N, 90 + b, fn, BARK, flat=True)


def vaedris(pose='idle', t=0, k=K128, split=0.0):
    """Phase 1: an old hollow stump as wide as a cottage, real bark in ridges that bend round its
    knots, flaring at its foot into roots, its top broken off ragged with a few living shoots.
    Moss lies over it in heaps and hangs down like long hair. Two lanterns burn in knots for eyes;
    below them the hollow gapes, a tall split ringed with splinters, a glow far inside. On its left
    the roots crawl out toward the party and the left arm reaches down among them; the right arm
    holds up a lantern on a crooked branch. In act both arms lift and the crawling roots rear."""
    s = Sculpt(round(N * k), round(N * k), k)
    b = t if pose == 'idle' else 0
    up = pose == 'act'
    lift = 2 if up else 0
    s.grain = .5
    roots(s, 84, ((38, 18, 95, 5), (60, 80, 95, 5), (68, 94, 92, 7), (50, 48, 95, 4.5)), BARK, z=6, lift=lift)
    for (x0, mx, my, ex, ey, r) in ((28, 12, 90, 0, 84, 6.5), (32, 20, 95, 6, 95, 5), (24, 10, 80, 2, 72, 4.5)):
        rise = 6 if up else 0                                             # crawling out on the left
        s.limb(x0, 82, r, mx, my - rise, r * .7, BARK, z0=10, z1=16)
        s.limb(mx, my - rise, r * .7, ex, ey - rise * 1.5, 1, BARK, z0=16, z1=18)
    trunk(s, b, split=split)
    for (x, top, a) in ((30, 22, -.3), (40, 16, .2), (52, 13, -.15), (64, 20, .35), (70, 28, .5)):   # splinters
        s.limb(x, top + 4 + b, 2.4, x + math.sin(a) * 4, top - 4 + b, .5, BARK, z0=12, z1=10)
    s.grain = .7
    for (x, y, rx, ry) in ((30, 28, 9, 5), (42, 22, 10, 6), (55, 20, 9, 5), (66, 28, 8, 5), (48, 27, 12, 5)):
        s.blob(x + (split if x > 48 else -split if x < 48 else 0), y + b, rx, ry, MOSS[:4], z=20 + (ry - 5), rz=ry)
    for side in (-1, 1):
        for i, (dx, ln, w) in enumerate(((6, 18, 2.6), (12, 30, 3.2), (18, 22, 2.6), (23, 38, 3.4), (28, 26, 2.8), (31, 16, 2.2))):
            sx, sy = 48 + side * (dx + split), 26 + b
            mx = sx + side * (2 + i * .6)
            s.limb(sx, sy, w, mx + math.sin(i * 1.7) * 1.5, sy + ln * .55, w * .7, MOSS[:4], z0=22 - i * .5, z1=21 - i)
            s.limb(mx + math.sin(i * 1.7) * 1.5, sy + ln * .55, w * .7, mx - side * 1.5, sy + ln, .6, MOSS[:4],
                   z0=21 - i, z1=19 - i)
    s.grain = .5
    if up:
        arm(s, 22, 52 + b, 8, 40, 10, 20, 5.5, BARK, z=20, dz=(2, 4))
        fingers(s, 10, 18, -1.6, 4, 12, BARK, z=24)
        arm(s, 74, 52 + b, 88, 40, 86, 20, 5.5, BARK, z=20, dz=(2, 4))
        fingers(s, 86, 18, -1.55, 4, 12, BARK, z=24)
        staff = (88, 16, 82, 2)
    else:
        arm(s, 22, 52 + b, 6, 62, 14, 78, 5.5, BARK, z=22, dz=(4, 10))
        fingers(s, 14, 80, 2.0, 4, 12, BARK, z=32)
        arm(s, 74, 52 + b, 88, 48, 85, 32, 5.5, BARK, z=20, dz=(2, 4))
        fingers(s, 85, 32, -1.4, 3, 7, BARK, z=28, spread=.55)
        staff = (85, 36, 79, 8)
    s.limb(staff[0], staff[1] + 14, 1.8, staff[2], staff[3], 1.2, BARK, z0=26, z1=27)
    s.grain = 0
    for (x, y, a) in ((36, 16, -2.0), (60, 12, -1.2), (52, 13, -1.7)):
        s.limb(x, y + 6 + b, 1.2, x + math.cos(a) * 8, y + b + math.sin(a) * 8, .6, MOSS, z0=16)
    G = s.render(crease=.9)
    rim(G, s, ('n', 'O'), d=(1, -.3), cut=.45)
    q = lambda v: v * k
    cy = 64 + b
    if split:                                                           # the split, glowing
        for x, y, X, Y in each(G, k, 48 - split - 1, 14 + b, 48 + split + 1, 88 + b):
            d = abs(X - 48) / (split + 1)
            if G[y][x] == '.' and d < 1:
                G[y][x] = 'W' if d < .3 else 'L' if d < .6 else 'O'
    else:
        for x, y, X, Y in each(G, k, 32, 48 + b, 65, 80 + b):          # the hollow
            dy = (Y - cy) / 15
            half = 11 * (1 - max(0, -dy) ** 1.6) * (1 - max(0, dy) ** 3) + math.sin(Y * 1.7) * 1.2
            dx = abs(X - 48 - math.sin(Y * .3) * 1.2)
            if abs(dy) <= 1 and dx <= half:
                edge = (half - dx) * k
                G[y][x] = 'K' if edge > 1.6 else ('n' if dy > .25 else 'U' if X > 48 else 'u')
        for (x, y) in ((40, 58), (55, 60), (42, 72), (54, 70), (48, 52)):
            put(G, q(x), q(y + b), 'U'); put(G, q(x) + (1 if x < 48 else -1), q(y + b), 'u')
        for (x, y, kk) in ((46, 70, 'y'), (49, 71, 'Y'), (48, 72, 'O'), (47, 71, 'Y'), (50, 72, 'y'), (48, 71, 'L')):
            put(G, q(x), q(y + b), kk)
    eyes = LANTERN if not (up or split) else ('Y', 'O', 'L', 'W', 'W')
    for (x, y, _) in EYE_KNOTS:
        lantern(G, q(x + (split if x > 48 else -split)), q(y + b), q(3.6 if not up else 4.2), keys=eyes)
    lx, ly = q(staff[2] - 3), q(staff[3] + 6)
    line(G, q(staff[2]), q(staff[3]), lx, ly - q(4), 'K')
    lantern(G, lx, ly, q(3.2))
    for (x, y) in ((6, 30), (92, 54), (18, 8), (72, 4), (94, 80), (30, 6)):
        yy, xx = int(q(y + (t * 2 if x < 48 else -t * 2))), int(q(x))
        if 0 <= yy < len(G) and G[yy][xx] == '.':
            put(G, xx, yy, 'L' if (x + t) % 2 else 'J')
    for (x, y) in ((22, 92), (76, 90), (8, 82)):
        rows(G, int(q(x)) - 2, int(q(y)) - 3, ['.KKK.', 'KoOoK', 'KKKKK', '.KWK.'] if k > 1.2 else ['.KK.', 'KoOK', 'KKKK', '.WK.'])
    return _end(G, pose, k)


def vaedris_p2(pose='idle', t=0, k=K128):
    """Phase 2: the stump splits down its middle and its two halves fall open to the sides like a
    cloak. Out of it stands the spirit: a tall body of roots twisted together, bleached grey as
    ash, opening at the chest into a cage round a heart of amber light; a long carved mask with
    the lanterns burning white in slits; a crown of antlers; moss hair lifted and streaming. Her
    roots carry her and crawl ahead of her on the left. One arm reaches down at the party with
    claws of twig, the other is raised. In act both arms spread wide and the antlers flare."""
    s = Sculpt(round(N * k), round(N * k), k)
    b = t if pose == 'idle' else 0
    up = pose == 'act'
    s.grain = .5
    trunk(s, 6 + b, z=-30, split=4, fall=.42)                                    # the halves of the stump, fallen open
    s.grain = .7
    for side in (-1, 1):                                                 # moss hair, streaming
        for i, (dx, mx, my, ex, ey) in enumerate(((4, 14, 10, 20, 30), (6, 20, 16, 28, 40), (7, 24, 24, 34, 52),
                                                  (6, 18, 30, 26, 62))):
            w = 3.6 - i * .3
            x0, y0 = 48 + side * dx, 16 + i * 3 + b
            s.limb(x0, y0, w, 48 + side * mx, my + b, w * .85, MOSS[:4], z0=-1, z1=-3)
            s.limb(48 + side * mx, my + b, w * .85, 48 + side * ex, ey + 2 * t, .8, MOSS[:4], z0=-3, z1=-6)
    s.grain, s.shine = .4, .2
    for (x0, x1, y1, r) in ((42, 4, 93, 4.4), (44, 18, 95, 4), (47, 34, 95, 3.6), (51, 62, 95, 3.4), (54, 76, 94, 3.6)):
        mx = (x0 + x1) / 2 + (x1 - x0) * .15
        s.limb(x0, 66, r, mx, 82, r * .8, ASH, z0=4, z1=6 if x1 < 30 else 5)
        s.limb(mx, 82, r * .8, x1, y1, .8, ASH, z0=6 if x1 < 30 else 5, z1=8 if x1 < 30 else 3)
    for i, dx in enumerate((-9, -5, -1, 3, 7)):                          # the body of twisted roots
        sway = 3 if i % 2 else -3
        rp = ASH if i % 2 else BLEACHED
        s.limb(48 + dx * .6, 70, 3, 48 + dx + sway, 58 + b, 2.6, rp, z0=6, z1=7)
        s.limb(48 + dx + sway, 58 + b, 2.6, 48 + dx * 1.9, 40 + b, 3, rp, z0=7 + abs(dx) * .3, z1=8)
    for side in (-1, 1):                                                 # the cage round the heart
        for i in range(3):
            y0 = 44 + i * 6 + b
            s.limb(48 + side * 3, y0, 1.6, 48 + side * (13 - i * 1.5), y0 + 5, 1.8, BLEACHED, z0=14, z1=12)
            s.limb(48 + side * (13 - i * 1.5), y0 + 5, 1.8, 48 + side * 4, y0 + 10, 1.4, BLEACHED, z0=12, z1=14)
        s.blob(48 + side * 15, 40 + b, 6, 5, BLEACHED, z=9, rz=5)
    if up:
        for side in (-1, 1):
            arm(s, 48 + side * 17, 41 + b, 48 + side * 32, 32, 48 + side * 43, 18, 4.6, ASH, z=10, dz=(2, 4))
            fingers(s, 48 + side * 43, 18, -1.57 + side * .5, 4, 12, ASH, z=14, spread=.4)
    else:
        arm(s, 31, 41 + b, 16, 54, 14, 72, 4.6, ASH, z=12, dz=(6, 14))
        fingers(s, 14, 73, 2.0, 4, 14, ASH, z=26, spread=.38)
        arm(s, 65, 41 + b, 82, 34, 88, 18, 4.6, ASH, z=10, dz=(2, 4))
        fingers(s, 88, 17, -1.3, 4, 11, ASH, z=14, spread=.42)
    s.limb(48, 20 + b, 7.5, 48, 34 + b, 4, BLEACHED, z0=12, z1=13)       # the mask
    s.blob(48, 19 + b, 8.5, 5, BLEACHED, z=16, rz=4)
    s.limb(48, 22 + b, 1.8, 48, 30 + b, 2.4, BLEACHED, z0=20, z1=21)
    fl = 4 if up else 0
    for side in (-1, 1):                                                 # the antlers
        bx, by = 48 + side * 5, 14 + b
        for (dx, dy) in ((side * 14, -12 - fl), (side * 28, -8 - fl), (side * 40, 0)):
            mx, my = bx + dx * .5, by + dy * .5 - 3
            s.limb(bx, by, 2.2, mx, my, 1.6, ASH, z0=8, z1=6)
            s.limb(mx, my, 1.6, bx + dx, by + dy, .6, ASH, z0=6, z1=4)
            s.limb(mx, my, 1.2, mx + side * 3, my - 7, .5, ASH, z0=6)
    s.grain, s.shine = 0, 0
    G = s.render(crease=.9)
    rim(G, s, ('O', 'L'), d=(1, -.5), cut=.3)
    rim(G, s, ('O', 'L'), d=(-1, -.5), cut=.3)
    q = lambda v: v * k
    for x, y, X, Y in each(G, k, 36, 40 + b, 61, 72 + b):                 # the heart of amber light
        d = ((X - 48) / 10) ** 2 + ((Y - 55 - b) / 12) ** 2
        if d > 1 or G[y][x] == '.':
            continue
        if s.z[y][x] < 11 * k or d < .12:
            G[y][x] = 'W' if d < .06 else 'L' if d < .18 else 'O' if d < .4 else 'Y' if d < .7 else 'y'
        elif G[y][x] != 'K':
            G[y][x] = 'L' if d < .4 else 'O'
    for (x0, y0, x1, y1) in ((48, 64, 44, 76), (48, 64, 52, 78), (48, 46, 46, 36)):
        n = int(12 * k)
        for i in range(n):
            x, y = q(x0 + (x1 - x0) * i / (n - 1)), q(y0 + b + (y1 - y0) * i / (n - 1)) + math.sin(i) * .6
            if G[int(y)][int(x)] != '.':
                put(G, x, y, 'O' if i < n / 2 else 'Y')
    big = k > 1.2
    for side in (-1, 1):                                                 # the eyes: lanterns in slits
        ex, ey = int(q(48 + side * 4)), int(q(22 + b))
        pat = (['KKKKKK', 'KOLWWK', '.KYOOK'] if big else ['KKKKK', 'KOLWK', '.KYOK'])
        if side > 0:
            pat = [r[::-1] for r in pat]
        rows(G, ex - (len(pat[0]) - 2 if side < 0 else 1), ey, pat)
    rows(G, int(q(48)) - 3, int(q(31 + b)), ['K' * (7 if big else 5)])
    for (x, y) in ((6, 30), (90, 24), (30, 60), (84, 64), (4, 46), (92, 44), (26, 6), (70, 4), (8, 60), (88, 86)):
        yy, xx = int(q((y + (t * 3 if x % 3 else -t * 2)) % N)), int(q(x))
        if G[yy][xx] == '.':
            put(G, xx, yy, 'L')
            if xx + 1 < len(G) and G[yy][xx + 1] == '.':
                put(G, xx + 1, yy, 'O')
    aura(G, ['L', 'O', 'y'], r=3)
    return _end(G, pose, k)


# ---------- the change from phase 1 to phase 2 ----------

def _cracks(g, keys, n, seed):
    """Light breaking out through the body: jagged lines from its middle outward."""
    h, w = len(g), len(g[0])
    pts = [(x, y) for y in range(h) for x in range(w) if g[y][x] not in '.K']
    if not pts:
        return
    cx = sum(p[0] for p in pts) / len(pts)
    cy = sum(p[1] for p in pts) / len(pts)
    for i in range(n):
        a = i * 2.39996 + seed
        x, y = cx, cy
        for step in range(40):
            a += math.sin(step * 1.3 + i) * .5
            x += math.cos(a) * 1.2
            y += math.sin(a) * 1.2
            xi, yi = int(x), int(y)
            if not (0 <= xi < w and 0 <= yi < h) or g[yi][xi] == '.':
                break
            g[yi][xi] = keys[4] if step < 6 else keys[3]


def _tint(g, keys, pal):
    """The figure washed in its light, its shading kept: each pixel's brightness picks one of
    keys[1..3], the ink stays."""
    def lum(c):
        r, gg, bb = pal[c]
        return .3 * r + .59 * gg + .11 * bb
    return [[c if c in '.K' else keys[1 + min(2, int(lum(c) / 256 * 3.6))] for c in r] for r in g]


def transform(p1, p2, keys, k=K128):
    """The change, six frames, the shape always readable but in one: phase 1 glows, light breaks
    through it, it is washed in the light, a single bright frame where the two shapes meet, phase
    2 washed in the light, phase 2 with the light still breaking out. `keys` is the boss's light,
    darkest first (five keys). The engine follows the last frame with a white flash."""
    import common
    pal = common.load_palette()
    a, z = p1('idle', 0, k), p2('idle', 0, k)
    n = len(a)
    f0 = [r[:] for r in a]
    aura(f0, [keys[2], keys[1]], r=2)
    f1 = [r[:] for r in a]
    _cracks(f1, keys, 7, 0.0)
    aura(f1, [keys[3], keys[2], keys[1]], r=3)
    f2 = _tint(a, keys, pal)
    _cracks(f2, keys, 9, .5)
    aura(f2, [keys[3], keys[2], keys[1]], r=3)
    f3 = [['.'] * n for _ in range(n)]
    for y in range(n):
        for x in range(n):
            in1, in2 = a[y][x] != '.', z[y][x] != '.'
            if in2:
                f3[y][x] = keys[4] if in1 or (x + y) % 2 else keys[3]
            elif in1 and (x // 2 + y // 2) % 2:
                f3[y][x] = keys[2]
    aura(f3, [keys[3], keys[2], keys[1]], r=3)
    f4 = _tint(z, keys, pal)
    _cracks(f4, keys, 6, 1.5)
    aura(f4, [keys[3], keys[2], keys[1]], r=3)
    f5 = [r[:] for r in z]
    _cracks(f5, keys, 4, 1.0)
    aura(f5, [keys[3], keys[2]], r=2)
    return [f0, f1, f2, f3, f4, f5]
