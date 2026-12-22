"""The three story bosses redrawn, 96x96 like the rest, each in two phases: Skarrow, Orrimund and
Vaedris. Bodies are sculpted (sculpt.py): rounded solids lit from the top left in several tones,
shadows where one lies over another, an ink outline; teeth, eyes, glints and effects go on after.

Phase 1 is the boss as the party meets it; phase 2, below half its life, is the same creature
changed in shape, pose and parts, not in colour alone. Standard library only."""
import math

from sculpt import Sculpt, Up, arm, aura, fist, flame, put, rim, rows

N = 96

SKIN = ['g', 'G', 'I', 'h', 'j', 'H']
GOLD = ['u', 'y', 'Y', 'L', 'W']
CLOAK = ['K', 'r', 'R', 'o']
LINING = ['K', 'r', 'r', 'R']
LEATHER = ['K', 'u', 'U', 'k', 'n']
IRON = ['1', '2', '3', '4', '5']
TEAL_FIRE = ('t', 'T', 'd', 'D', 'W')


def line(g, x0, y0, x1, y1, k, w=1):
    n = int(max(abs(x1 - x0), abs(y1 - y0)) * 2) + 1
    for i in range(n + 1):
        t = i / n
        x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
        for dx in range(w):
            put(g, x + dx, y, k)


def gem(g, cx, cy, r):
    """The Lantern Stone: a pale teal egg of light, white at its heart."""
    for y in range(int(cy - r - 1), int(cy + r + 2)):
        for x in range(int(cx - r), int(cx + r + 1)):
            d = ((x + .5 - cx) / (r * .8)) ** 2 + ((y + .5 - cy) / r) ** 2
            if d <= 1:
                put(g, x, y, 'W' if d < .12 else 'D' if d < .4 else 'd' if d < .75 else 'T')


def warts(g, pts, k='G'):
    for x, y in pts:
        if g[y][x] not in '.K':
            put(g, x, y, k)


# ---------- Skarrow, King of Scrap ----------

def skarrow_head(s, x, y, z, ears=(29, -7), jaw=0):
    """The head: a broad skull, a heavy jaw (opened by `jaw` pixels), a long hooked nose, a
    jutting brow and long ears."""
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


def skarrow_face(g, x, y, jaw=0, eyes=('L', 'Y'), roar=False):
    for side in (-1, 1):
        ex = x + side * 6
        rows(g, ex - 2, y - 3, ['KKKK', ('K' + eyes[0] + eyes[1] + 'K') if side < 0 else ('K' + eyes[1] + eyes[0] + 'K'), '.KK.'])
    m = y + 7
    w = 22
    rows(g, x - w // 2, m, ['K' * w])
    rows(g, x - w // 2, m + 1, ['KWxKWWxKKKKKKKKKWxKWxK'])                         # crooked upper teeth
    for k in range(jaw + 1):
        rows(g, x - w // 2 + 1, m + 2 + k, ['K' + ('r' if k < jaw - 1 else 'R') * (w - 4) + 'K'])
    rows(g, x - w // 2 + 1, m + 3 + jaw, ['KxWKKKxWKKxWKKKWxKKK'])                  # the lower tusks
    put(g, x - 7, m + 2 + jaw, 'W'); put(g, x + 7, m + 2 + jaw, 'W')
    if roar:
        rows(g, x - 3, m + 2 + jaw // 2, ['RoooR'])                                # the tongue


def _canvas(k):
    """The canvas for a boss: N x N, or the same layout sculpted again k times as big."""
    return Sculpt(round(N * k), round(N * k), k)


def _view(g, k):
    """The grid as the details after the sculpting see it, in layout coordinates."""
    return g if k == 1 else Up(g, k)


def _end(g, pose, k):
    """The finished frame; hit is the same figure knocked back two pixels."""
    if pose == 'hit':
        d = round(2 * k)
        return [r[d:] + ['.'] * d for r in g]
    return g


def skarrow(pose='idle', t=0, k=1.0):
    """Phase 1: the self-crowned king in his red curtain of a cloak, the golden stew pot on his
    head, the stolen Lantern Stone at his chest. His weight is on his front foot; one fist shaken
    over his head, the other levelling the bent toasting fork at the party. In act both arms go
    up and the fork is raised high."""
    s = _canvas(k)
    b = t if pose == 'idle' else 0
    up = pose == 'act'
    hx = 48 if up else 45                                              # the head leans to the fist
    hem = [(80, 90), (74, 94), (66, 88), (58, 94), (50, 90), (42, 95), (33, 89), (25, 94), (17, 89)]
    s.sheet([(22, 36), (74, 36), (82, 60)] + hem + [(14, 60)], CLOAK, z=-30, bulge=.45)
    s.sheet([(26, 40), (70, 40), (74, 64), (66, 88), (30, 88), (22, 64)], LINING, z=-28, bulge=.3)
    for side, kx, fy, fz, fw in ((-1, 18, 91, 8, 10), (1, 13, 89, 2, 8)):   # front foot, back foot
        s.limb(48 + side * 9, 70, 9, 48 + side * kx, 80, 7.5, SKIN, z0=-2, z1=fz - 4)
        s.blob(48 + side * kx, 79, 6, 5, SKIN, z=fz, rz=4)
        s.limb(48 + side * kx, 81, 7, 48 + side * kx, fy - 1, 6.5, SKIN, z0=fz - 4, z1=fz - 3)
        s.blob(48 + side * (kx + 1), fy, fw, 4, LEATHER, z=fz, rz=4)
    s.sheet([(34, 68), (62, 68), (60, 84), (53, 80), (48, 87), (42, 80), (36, 84)], LEATHER, z=14, bulge=.6)
    s.blob(48, 60 + b, 19, 13, SKIN, z=4, rz=15)
    s.blob(48, 47 + b, 22, 12, SKIN, z=3, rz=13)
    s.blob(hx, 36 + b, 16, 6, SKIN, z=2, rz=6)                                       # the traps
    for side in (-1, 1):
        s.blob(48 + side * 10, 45 + b, 10, 7, SKIN, z=9, rz=8, tilt=side * .2)
        s.blob(48 + side * 25, 39 + b + (2 if side > 0 and not up else 0), 10, 9, SKIN, z=7, rz=9)
    s.sheet([(30, 66 + b), (66, 66 + b), (66, 70 + b), (30, 70 + b)], LEATHER, z=20, bulge=.2)
    if up and t:
        arm(s, 24, 40, 14, 26, 18, 10, 8.5, SKIN, z=6, dz=(2, 6))
        fist(s, 19, 8, 7, SKIN, z=10)
    else:
        arm(s, 24, 40 + b, 11, 28, 12, 13, 8.5, SKIN, z=6, dz=(-2, 2))
        fist(s, 12, 9, 7, SKIN, z=6, side=-1)
        s.limb(11.5, 21, 6.4, 12, 17, 6.4, IRON, z0=7, z1=8)
    if up:                                                             # the fork raised high
        hx2, hy2 = 80, 18
        arm(s, 72, 40, 82, 32, hx2, hy2 + 6, 8.5, SKIN, z=6, dz=(2, 6))
        s.limb(hx2 + 4, hy2 + 28, 1.8, hx2 + 5, hy2 - 40, 1.8, IRON, z0=12)
        fist(s, hx2, hy2, 7, SKIN, z=15, side=1)
        tip, dirv = (hx2 + 5, hy2 - 40), (0.0, -1.0)
    else:                                                              # the fork levelled at the party
        arm(s, 72, 42 + b, 84, 56, 70, 63 + b, 8.5, SKIN, z=6, dz=(8, 16))
        s.limb(91, 34 + b, 1.8, 54, 86, 2.2, IRON, z0=6, z1=30)
        fist(s, 70, 63 + b, 7, SKIN, z=24, side=1)
        tip, dirv = (54, 86), (-.57, .82)
    skarrow_head(s, hx, 27 + b, 14, jaw=3 if up else 0)
    s.sheet([(hx - 13, 4 + b), (hx + 13, 4 + b), (hx + 14, 16 + b), (hx - 14, 16 + b)], GOLD, z=16, bulge=.95)
    s.blob(hx, 16 + b, 16, 3.5, GOLD, z=20, rz=4)
    s.blob(hx, 4 + b, 13, 2.5, GOLD, z=18, rz=3)
    s.limb(hx + 15, 9 + b, 2.2, hx + 21, 8 + b, 1.6, GOLD, z0=16)
    s.limb(hx - 15, 9 + b, 2.2, hx - 21, 8 + b, 1.6, GOLD, z0=16)
    G = s.render()
    rim(G, s, None, d=(1, -.4))
    g = _view(G, k)
    px, py = -dirv[1], dirv[0]                                          # the tines, across the shaft
    tx, ty = tip
    line(g, tx - px * 5, ty - py * 5, tx + px * 5, ty + py * 5, 'y')
    for o in (-5, 0, 5):
        bx, by = tx + px * o, ty + py * o
        ln = 6 if up else 8
        line(g, bx, by, bx + dirv[0] * ln + px * o * .15, by + dirv[1] * ln + py * o * .15, 'Y')
        put(g, bx + dirv[0] * (ln + 1), by + dirv[1] * (ln + 1), 'L')
    skarrow_face(g, hx, 27 + b, jaw=3 if up else 0, roar=up)
    line(g, hx + 6, 4 + b, hx + 16, -6, 'K', 2); line(g, hx + 7, 4 + b, hx + 16, -5, '4')     # the ladle
    for i in range(-11, 12):
        put(g, 48 + i, 41 + b + abs(i) * .45, '3' if i % 2 else '2')
    gem(g, 48, 48 + b, 3.5)
    warts(g, [(40, 58 + b), (57, 63 + b), (30, 44 + b), (66, 40 + b), (hx - 4, 30 + b)])
    return _end(G, pose, k)


def skarrow_p2(pose='idle', t=0, k=1.0):
    """Phase 2: the Lantern Stone has sunk into his chest and its light runs through him. He
    drops forward onto one set of knuckles, swollen, scrap stuck in his back like spines, the pot
    crumpled over one ear, the cloak torn to a rag round his waist, teal fire off his shoulders;
    his other fist is up, ready to come down. In act it does."""
    s = _canvas(k)
    b = t if pose == 'idle' else 0
    smash = pose == 'act' and t
    for side in (-1, 1):                                       # spines of scrap behind
        for (dx, h) in ((14, 18), (24, 14), (32, 10)):
            s.limb(48 + side * dx, 36, 2.2, 48 + side * (dx + 6), 36 - h, .8, IRON, z0=-10)
    for side in (-1, 1):
        s.limb(48 + side * 10, 72, 10, 48 + side * 20, 82, 8, SKIN, z0=-4, z1=0)
        s.blob(48 + side * 20, 81, 6, 5, SKIN, z=4, rz=4)
        s.limb(48 + side * 20, 82, 8, 48 + side * 22, 90, 7, SKIN, z0=0, z1=2)
        s.blob(48 + side * 23, 91, 9, 4, LEATHER, z=4, rz=4)
    s.sheet([(30, 70), (66, 70), (70, 80), (60, 78), (54, 88), (46, 80), (38, 88), (28, 80)], CLOAK, z=8, bulge=.6)
    s.blob(48, 64 + b, 21, 12, SKIN, z=2, rz=14)
    s.blob(46, 50 + b, 26, 14, SKIN, z=4, rz=15)
    for side in (-1, 1):
        s.blob(47 + side * 11, 48 + b, 12, 8, SKIN, z=11, rz=9, tilt=side * .25)
        s.blob(47 + side * 29, 38 + b - (4 if side > 0 and not smash else 0), 13, 11, SKIN, z=7, rz=12)
    # the planted arm, out like a gorilla's
    arm(s, 18, 42 + b, 6, 60, 12, 80, 10, SKIN, z=8, dz=(6, 14))
    s.limb(7, 66, 9.5, 8, 70, 9.6, IRON, z0=15, z1=16)
    fist(s, 12, 86, 9, SKIN, z=22, down=True, side=1)
    if smash:                                                  # the other fist down too, nearer
        arm(s, 78, 40, 90, 58, 82, 80, 10, SKIN, z=10, dz=(8, 18))
        s.limb(89, 64, 9.5, 88, 68, 9.6, IRON, z0=19, z1=20)
        fist(s, 82, 86, 10, SKIN, z=28, down=True, side=-1)
    else:                                                      # the fist up over his head
        arm(s, 78, 34 + b, 90, 24, 84, 11, 10, SKIN, z=6, dz=(2, 6))
        s.limb(88, 20, 9.5, 87, 16, 9.6, IRON, z0=9, z1=10)
        fist(s, 82, 9, 9, SKIN, z=10, side=-1)
    skarrow_head(s, 44, 40 + b, 22, ears=(27, 4), jaw=4)
    s.sheet([(24, 24 + b), (46, 16 + b), (54, 28 + b), (48, 32 + b), (36, 29 + b), (26, 35 + b)], GOLD, z=26, bulge=.9)
    s.blob(36, 32 + b, 13, 3, GOLD, z=30, rz=3, tilt=-.35)
    G = s.render()
    rim(G, s, ('d', 'D'), d=(.2, -1), cut=.3)
    g = _view(G, k)
    veins = [((46, 56), (34, 50), (22, 44)), ((46, 56), (58, 50), (72, 40)), ((46, 56), (42, 65), (38, 72)),
             ((46, 56), (52, 65), (56, 72)), ((22, 44), (8, 60), (10, 76)), ((72, 40), (86, 28), (84, 17))]
    for pts in veins:
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            n = int(max(abs(x1 - x0), abs(y1 - y0))) * 2
            for i in range(n + 1):
                x = x0 + (x1 - x0) * i / n + math.sin(i * .9) * .8
                y = y0 + (y1 - y0) * i / n + b
                if 0 <= int(y) < len(g) and g[int(y)][int(x)] not in '.K':
                    put(g, x, y, 'd' if i % 3 else 'D')
    gem(g, 46, 56 + b, 5)
    skarrow_face(g, 44, 40 + b, jaw=4, eyes=('D', 'W'), roar=True)
    for x, h, sd in ((14, 16, 0), (22, 21, 1.3), (64, 18, 2.1)):
        flame(g, x, 30 + b, h + 2 * t, 8, keys=TEAL_FIRE, seed=sd + t)
    aura(G, ['D', 'T', 't'], r=3)
    return _end(G, pose, k)


# ---------- Orrimund, Keeper of the First Leaf ----------

STONE = ['F', '2', '3', '4', '5']
STONE_DARK = ['K', 'F', '2', '3', '4']
BRONZE = ['u', 'y', 'Y', 'L']


def glyphs(g, face, keys=('t', 'T'), rowsn=3, seed=0):
    """Rows of carved letters across a tablet's front face: short strokes, gaps between words."""
    (ax, ay), (bx, by), (cx, cy), (dx, dy) = face
    for r in range(rowsn):
        v = (r + 1) / (rowsn + 1)
        for i in range(24):
            u = .12 + i * .032
            if u > .88:
                break
            if (i * 7 + r * 3 + seed) % 5 == 0:
                continue                                    # a gap between words
            x = ax + (bx - ax) * u + (dx - ax) * v
            y = ay + (by - ay) * u + (dy - ay) * v
            put(g, x, y, keys[(i + r + seed) % 2])


def rune_eye(g, cx, cy, r, keys=('t', 'T', 'd', 'D', 'W')):
    """A round eye of rune-light: a dark socket ring, a glowing iris, a slit pupil, a glint."""
    for y in range(int(cy - r - 2), int(cy + r + 3)):
        for x in range(int(cx - r - 2), int(cx + r + 3)):
            d = math.hypot(x + .5 - cx, y + .5 - cy)
            if d <= r + 1.5:
                k = 'K' if d > r else keys[min(4, int((1 - d / r) * 5 + .5))]
                put(g, x, y, k)
    for y in range(int(cy - r * .7), int(cy + r * .7) + 1):
        put(g, cx, y, 'K')
    put(g, cx - r * .4, cy - r * .45, 'W')


def crack(g, pts, k='K'):
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        n = int(max(abs(x1 - x0), abs(y1 - y0))) * 2 + 1
        for i in range(n + 1):
            x, y = x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n
            if 0 <= int(y) < len(g) and 0 <= int(x) < len(g[0]) and g[int(y)][int(x)] != '.':
                put(g, x, y, k)


def orrimund(pose='idle', t=0, k=1.0):
    """Phase 1: a colossus of carved stone tablets bent forward under its own weight, the hump of
    its back higher than its head, plates bound with straps of green-bronze. The head is a tablet
    of its own, set low and forward, apart from the body, with one big round rune eye. One arm
    hangs to the floor and leans on its fist; the other is raised, the fist over its head. Small
    tablets hang in the air round it. In act both fists are up."""
    s = _canvas(k)
    b = t if pose == 'idle' else 0
    up = pose == 'act'
    faces = []
    for x0, tl in ((30, .06), (54, -.06)):                                # short thick legs
        s.slab(x0 - 2, 87, x0 + 14, 94, STONE_DARK, z=2, depth=3, tilt=tl)
        faces.append(s.slab(x0, 72, x0 + 12, 88, STONE, z=4, depth=4, tilt=tl, chip=2))
    s.slab(32, 60 + b, 66, 76 + b, STONE, z=6, depth=5, tilt=-.05, chip=3)
    s.slab(26, 12 + b, 70, 30 + b, STONE, z=6, depth=6, tilt=-.04, chip=4)    # the hump of the back
    back = s.slab(20, 26 + b, 76, 62 + b, STONE, z=9, depth=6, tilt=.06, chip=4)
    faces.append(back)
    s.slab(22, 50 + b, 74, 53 + b, BRONZE, z=16, depth=2, tilt=.06)
    s.slab(28, 18 + b, 68, 21 + b, BRONZE, z=13, depth=2, tilt=-.04)
    s.slab(6, 22 + b, 34, 42 + b, STONE, z=15, depth=6, tilt=.28, chip=3)     # shoulders, the right one higher
    s.slab(62, 14 + b, 90, 34 + b, STONE, z=15, depth=6, tilt=-.32, chip=3)
    s.slab(8, 30 + b, 32, 33 + b, BRONZE, z=21, depth=2, tilt=.28)
    s.slab(64, 22 + b, 88, 25 + b, BRONZE, z=21, depth=2, tilt=-.32)
    # the left arm, down to the floor, leaning on its fist (raised too in act)
    if up:
        s.slab(10, 14 - t, 24, 34, STONE, z=12, depth=4, tilt=.25, chip=1)
        s.slab(2, -2 - t, 28, 15 - t, STONE, z=14, depth=5, tilt=.2, chip=3)
    else:
        s.slab(10, 40 + b, 24, 60 + b, STONE, z=16, depth=4, tilt=.1, chip=1)
        s.slab(8, 58 + b, 22, 76, STONE, z=17, depth=4, tilt=.04, chip=1)
        s.slab(1, 74, 27, 93, STONE, z=19, depth=5, chip=3, tilt=.03)
        s.slab(6, 68, 24, 70, BRONZE, z=22, depth=2, tilt=.04)
    # the right arm, raised
    s.slab(72, 14 - 2 * t * up, 86, 32 + b, STONE, z=13, depth=4, tilt=-.22, chip=1)
    s.slab(68, 4 - 2 * t * up, 94, 18 - 2 * t * up, STONE, z=15, depth=5, chip=3, tilt=-.15)
    s.slab(72, 20, 86, 22, BRONZE, z=18, depth=2, tilt=-.22)
    # the neck in shadow, then the head, low and forward, well apart from the body
    s.slab(38, 24 + b, 58, 34 + b, STONE_DARK, z=12, depth=3)
    head = s.slab(35, 28 + b, 61, 50 + b, STONE, z=30, depth=5, chip=3, tilt=-.04)
    for (x, y) in ((34, 6), (56, 6), (93, 52), (3, 18), (90, 70)):
        yy = y + (t if x < 48 else -t)
        if up and x < 30:
            continue
        faces.append(s.slab(x - 3, yy - 4, x + 3, yy + 4, STONE, z=26, depth=2, tilt=.3 if x < 48 else -.25))
    G = s.render()
    rim(G, s, None, d=(1, -.4))
    g = _view(G, k)
    glyphs(g, back, rowsn=6)
    glyphs(g, head, rowsn=1, seed=5)
    for f in faces:
        glyphs(g, f, rowsn=2, seed=3)
    rune_eye(g, 48, 39 + b, 7.5)
    crack(g, [(26, 36 + b), (30, 42 + b), (27, 48 + b)])
    crack(g, [(68, 38 + b), (65, 46 + b), (69, 56 + b)])
    crack(g, [(12, 26 + b), (20, 32 + b)])
    crack(g, [(38, 62 + b), (42, 68 + b)])
    for (x, y) in ((26, 51), (70, 52), (20, 31), (76, 23)):                # rivets and verdigris
        put(g, x, y + b, 'L')
    for (x, y) in ((34, 51), (60, 52), (12, 31), (84, 24)):
        put(g, x, y + b, 'T')
    return _end(G, pose, k)


def orrimund_p2(pose='idle', t=0, k=1.0):
    """Phase 2: the tower comes apart. Its tablets float loose round a column of rune-light, each
    one turned, the bronze bands snapped; the head's tablet has split in two and the eye, grown
    huge, hangs open between the halves in a ring of letters on a dark disc. One fist hangs low,
    the other high; its legs lie broken under it and the light pours down to the floor."""
    s = _canvas(k)
    b = t if pose == 'idle' else 0
    up = pose == 'act'
    faces = []
    for (x0, y0, w, h, tl) in ((22, 86, 14, 7, .3), (60, 87, 13, 6, -.35), (42, 89, 10, 5, .1)):   # its legs, fallen
        s.slab(x0, y0, x0 + w, y0 + h, STONE_DARK, z=0, depth=3, tilt=tl, chip=1)
    sp = 2 * t
    for (x0, y0, x1, y1, tl, z) in ((12, 56 - sp, 36, 68 - sp, -.25, 10), (60, 54 - sp, 84, 67 - sp, .28, 10),
                                    (8, 34, 32, 50, .18, 14), (64, 30, 90, 47, -.2, 14), (34, 68 + sp, 60, 78 + sp, .08, 8)):
        faces.append(s.slab(x0, y0 + b, x1, y1 + b, STONE, z=z, depth=5, tilt=tl, chip=2))
    s.slab(6, 42 + b, 22, 44 + b, BRONZE, z=18, depth=2, tilt=.18)         # snapped bands
    s.slab(72, 38 + b, 90, 40 + b, BRONZE, z=18, depth=2, tilt=-.2)
    lift = -10 if up else 0
    s.slab(0, 64 + lift + b, 16, 78 + lift + b, STONE, z=16, depth=5, tilt=-.3, chip=2)   # the low fist
    s.slab(78, 5 - lift // 2 + b, 95, 19 - lift // 2 + b, STONE, z=16, depth=5, tilt=.35, chip=2)   # the high one
    s.slab(80, 18 + b, 92, 28 + b, STONE, z=12, depth=4, tilt=.25)
    s.slab(2, 52 + b, 14, 62 + b, STONE, z=12, depth=4, tilt=-.2)
    s.slab(18, 5 + b, 38, 26 + b, STONE, z=16, depth=5, tilt=-.4, chip=2)  # the head, split wide
    s.slab(58, 6 + b, 78, 27 + b, STONE, z=16, depth=5, tilt=.4, chip=2)
    for (x, y) in ((6, 12), (48, 5), (10, 84), (88, 80), (92, 50)):
        yy = y + (t if x < 48 else -t)
        faces.append(s.slab(x - 3, yy - 4, x + 3, yy + 4, STONE, z=22, depth=2, tilt=.4 if x < 48 else -.4))
    G = s.render()
    rim(G, s, ('d', 'D'), d=(1, -.1), cut=.3)
    g = _view(G, k)
    cy = 30 + b
    for y in range(len(g)):                                    # a dark disc behind the eye
        for x in range(len(g[0])):
            if g[y][x] == '.' and math.hypot(x + .5 - 48, y + .5 - cy) < 19:
                g[y][x] = 't' if math.hypot(x + .5 - 48, y + .5 - cy) < 17 or (x + y) % 2 else '.'
    for y in range(0, 92):                                     # the column of light, bright in the middle
        for x in range(28, 69):
            if g[y][x] == '.':
                d = abs(x + .5 - 48) / 20
                kk = 'W' if d < .12 else 'D' if d < .3 else 'd' if d < .5 else 'T' if d < .72 else 't'
                if d < .95 and (d < .8 or (x + y) % 2):
                    g[y][x] = kk
    for f in faces:
        glyphs(g, f, rowsn=2, keys=('d', 'D'), seed=1)
    ring = 14
    for a in range(0, 360, 5):
        if (a // 5) % 4 == 3:
            continue
        x = 48 + math.cos(math.radians(a + t * 8)) * ring
        y = cy + math.sin(math.radians(a + t * 8)) * ring
        put(g, x, y, 'W' if (a // 5) % 2 else 'D')
    rune_eye(g, 48, cy, 10)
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


def vaedris(pose='idle', t=0, k=1.0):
    """Phase 1: an old hollow stump as wide as a cottage, its bark in deep ridges flaring into
    roots, its top broken into splinters with a few living shoots. Moss lies over it in heaps and
    hangs down like long hair. Two lanterns burn in knots of wood for eyes; below them the hollow
    gapes, a tall split ringed with splinters, a glow far inside. On its left the roots crawl out
    toward the party and the left arm reaches down among them; the right arm holds up a lantern
    on a crooked branch. In act both arms lift and the crawling roots rear."""
    s = _canvas(k)
    b = t if pose == 'idle' else 0
    up = pose == 'act'
    lift = 2 if up else 0
    roots(s, 82, ((36, 16, 95, 5), (60, 80, 95, 5), (68, 94, 92, 7), (48, 46, 95, 5)), BARK, z=4, lift=lift)
    # the roots crawling out on the left, nearer than the rest, tips curling up
    for (x0, mx, my, ex, ey, r) in ((28, 12, 90, 0, 84, 6.5), (32, 20, 95, 6, 95, 5), (24, 10, 80, 2, 72, 4.5)):
        rise = 6 if up else 0
        s.limb(x0, 82, r, mx, my - rise, r * .7, BARK, z0=8, z1=14)
        s.limb(mx, my - rise, r * .7, ex, ey - rise * 1.5, 1, BARK, z0=14, z1=16)
    tops = {23: 34, 30: 24, 37: 18, 44: 22, 51: 15, 58: 21, 65: 27, 72: 36}
    for x, top in tops.items():
        zz = 8 - abs(x - 48) * .18
        s.limb(x, top + 2 + b, 4.4, x + (x - 48) * .3, 86, 6.6, BARK, z0=zz, z1=zz + 1)
        s.limb(x, top + b, 2.6, x + (1 if x % 2 else -1) * 2, top - 6 + b, .5, BARK, z0=zz + 1)   # splinters
    for (x, y, rx, ry) in ((30, 28, 9, 5), (42, 22, 10, 6), (55, 20, 9, 5), (66, 28, 8, 5), (48, 27, 12, 5)):
        s.blob(x, y + b, rx, ry, MOSS[:4], z=14 + (ry - 5), rz=ry)
    for side in (-1, 1):
        for i, (dx, ln, w) in enumerate(((6, 18, 2.6), (12, 30, 3.2), (18, 22, 2.6), (23, 38, 3.4), (28, 26, 2.8), (31, 16, 2.2))):
            sx, sy = 48 + side * dx, 26 + b
            mx = sx + side * (2 + i * .6)
            s.limb(sx, sy, w, mx, sy + ln * .55, w * .7, MOSS[:4], z0=16 - i * .5, z1=15 - i)
            s.limb(mx, sy + ln * .55, w * .7, mx - side * 1.5, sy + ln, .6, MOSS[:4], z0=15 - i, z1=13 - i)
    if up:
        arm(s, 22, 52 + b, 8, 40, 10, 20, 5.5, BARK, z=14, dz=(2, 4))
        fingers(s, 10, 18, -1.6, 4, 12, BARK, z=18)
        arm(s, 74, 52 + b, 88, 40, 86, 20, 5.5, BARK, z=14, dz=(2, 4))
        fingers(s, 86, 18, -1.55, 4, 12, BARK, z=18)
        staff = (88, 16, 82, 2)
    else:
        arm(s, 22, 52 + b, 6, 62, 14, 78, 5.5, BARK, z=16, dz=(4, 10))      # reaching down among the roots
        fingers(s, 14, 80, 2.0, 4, 12, BARK, z=26)
        arm(s, 74, 52 + b, 88, 48, 85, 32, 5.5, BARK, z=14, dz=(2, 4))
        fingers(s, 85, 32, -1.4, 3, 7, BARK, z=22, spread=.55)
        staff = (85, 36, 79, 8)
    s.limb(staff[0], staff[1] + 14, 1.8, staff[2], staff[3], 1.2, BARK, z0=20, z1=21)
    for side in (-1, 1):
        s.blob(48 + side * 10, 40 + b, 6.5, 5.5, BARK, z=19, rz=5)
    s.limb(48, 36 + b, 3, 48, 46 + b, 2.2, BARK, z0=19, z1=20)
    for (x, y, a) in ((36, 14, -2.0), (60, 10, -1.2), (52, 12, -1.7)):
        s.limb(x, y + 6 + b, 1.2, x + math.cos(a) * 8, y + b + math.sin(a) * 8, .6, MOSS, z0=10)
    G = s.render()
    rim(G, s, ('n', 'O'), d=(1, -.3), cut=.45)                           # her own lantern's light
    g = _view(G, k)
    cy = 64 + b
    for y in range(48, 82):
        for x in range(32, 65):
            dy = (y + .5 - cy) / 15
            half = 11 * (1 - max(0, -dy) ** 1.6) * (1 - max(0, dy) ** 3) + math.sin(y * 1.7) * 1.2
            dx = abs(x + .5 - 48 - math.sin(y * .3) * 1.2)
            if abs(dy) <= 1 and dx <= half:
                edge = half - dx
                g[y][x] = 'K' if edge > 1.4 else ('n' if dy > .25 else 'U' if x > 48 else 'u')
    for (x, y) in ((40, 58), (55, 60), (42, 72), (54, 70), (48, 52)):
        put(g, x, y + b, 'U'); put(g, x + (1 if x < 48 else -1), y + b, 'u')
    for (x, y, kk) in ((46, 70, 'y'), (49, 71, 'Y'), (48, 72, 'O'), (47, 71, 'Y'), (50, 72, 'y'), (48, 71, 'L')):
        put(g, x, y + b, kk)
    eyes = LANTERN if not up else ('Y', 'O', 'L', 'W', 'W')
    for side in (-1, 1):
        lantern(g, 48 + side * 10, 40 + b, 3.6 if not up else 4.2, keys=eyes)
    lx, ly = staff[2] - 3, staff[3] + 6
    line(g, staff[2], staff[3], lx, ly - 4, 'K')
    lantern(g, lx, ly, 3.2)
    for (x, y) in ((6, 30), (92, 54), (18, 8), (72, 4), (94, 80), (30, 6)):
        yy = y + (t * 2 if x < 48 else -t * 2)
        if 0 <= yy < N and g[yy][x] == '.':
            put(g, x, yy, 'L' if (x + t) % 2 else 'J')
    for (x, y) in ((22, 92), (76, 90), (8, 82)):
        rows(g, x - 2, y - 3, ['.KK.', 'KoOK', 'KKKK', '.WK.'])
    return _end(G, pose, k)


def vaedris_p2(pose='idle', t=0, k=1.0):
    """Phase 2: the stump splits down its middle and its two halves fall open to the sides like a
    cloak. Out of it stands the spirit: a tall body of roots twisted together, bleached grey as
    ash, opening at the chest into a cage round a heart of amber light; a long carved mask with
    the lanterns burning white in slits; a crown of antlers; moss hair lifted and streaming. Her
    roots carry her and crawl ahead of her on the left. One arm reaches down at the party with
    claws of twig, the other is raised. In act both arms spread wide and the antlers flare."""
    s = _canvas(k)
    b = t if pose == 'idle' else 0
    up = pose == 'act'
    for side in (-1, 1):                                                 # the halves of the stump
        for i in range(4):
            x = 48 + side * (17 + i * 6)
            top = 38 + i * 7
            s.limb(x, top + b, 4.4, x + side * 7, 86 - i * 2, 5.8, BARK, z0=-10 - i, z1=-8 - i)
            s.limb(x, top + b, 2.4, x - side * 2, top - 6 + b, .5, BARK, z0=-9 - i)
    for side in (-1, 1):                                                 # moss hair, streaming
        for i, (dx, mx, my, ex, ey) in enumerate(((4, 14, 10, 20, 30), (6, 20, 16, 28, 40), (7, 24, 24, 34, 52),
                                                  (6, 18, 30, 26, 62))):
            w = 3.6 - i * .3
            x0, y0 = 48 + side * dx, 16 + i * 3 + b
            s.limb(x0, y0, w, 48 + side * mx, my + b, w * .85, MOSS[:4], z0=-1, z1=-3)
            s.limb(48 + side * mx, my + b, w * .85, 48 + side * ex, ey + 2 * t, .8, MOSS[:4], z0=-3, z1=-6)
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
        arm(s, 31, 41 + b, 16, 54, 14, 72, 4.6, ASH, z=12, dz=(6, 14))     # reaching down at the party
        fingers(s, 14, 73, 2.0, 4, 14, ASH, z=26, spread=.38)
        arm(s, 65, 41 + b, 82, 34, 88, 18, 4.6, ASH, z=10, dz=(2, 4))      # raised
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
    G = s.render()
    rim(G, s, ('O', 'L'), d=(1, -.5), cut=.3)
    rim(G, s, ('O', 'L'), d=(-1, -.5), cut=.3)
    g = _view(G, k)
    for y in range(40, 72):                                              # the heart of amber light
        for x in range(36, 61):
            d = ((x + .5 - 48) / 10) ** 2 + ((y + .5 - 55 - b) / 12) ** 2
            if d > 1 or g[y][x] == '.':
                continue
            if s.z[min(len(G) - 1, int(y * k))][min(len(G) - 1, int(x * k))] < 11 * k or d < .12:
                g[y][x] = 'W' if d < .06 else 'L' if d < .18 else 'O' if d < .4 else 'Y' if d < .7 else 'y'
            elif g[y][x] != 'K':
                g[y][x] = 'L' if d < .4 else 'O'
    for (x0, y0, x1, y1) in ((48, 64, 44, 76), (48, 64, 52, 78), (48, 46, 46, 36)):
        for i in range(10):
            x, y = x0 + (x1 - x0) * i / 9, y0 + b + (y1 - y0) * i / 9 + math.sin(i) * .6
            if g[int(y)][int(x)] not in '.':
                put(g, x, y, 'O' if i < 5 else 'Y')
    for side in (-1, 1):                                                 # the eyes: lanterns in slits
        ex = 48 + side * 4
        rows(g, ex - 3 if side < 0 else ex - 1, 22 + b, ['KKKKK'])
        rows(g, ex - 3 if side < 0 else ex - 1, 23 + b, ['KOLWK' if side < 0 else 'KWLOK'])
        rows(g, ex - 3 if side < 0 else ex - 1, 24 + b, ['.KYOK' if side < 0 else 'KOYK.'])
    rows(g, 46, 31 + b, ['KKKKK'])
    for (x, y) in ((6, 30), (90, 24), (30, 60), (84, 64), (4, 46), (92, 44), (26, 6), (70, 4), (8, 60), (88, 86)):
        yy = (y + (t * 3 if x % 3 else -t * 2)) % N
        if g[yy][x] == '.':
            put(g, x, yy, 'L')
            if g[yy][min(N - 1, x + 1)] == '.':
                put(g, x + 1, yy, 'O')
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


def transform(p1, p2, keys):
    """The change, six frames, the shape always readable but in one: phase 1 glows, light breaks
    through it, it is washed in the light, a single bright frame where the two shapes meet, phase
    2 washed in the light, phase 2 with the light still breaking out. `keys` is the boss's light,
    darkest first (five keys). The engine follows the last frame with a white flash."""
    import common
    pal = common.load_palette()
    a, z = p1('idle', 0), p2('idle', 0)
    f0 = [r[:] for r in a]
    aura(f0, [keys[2], keys[1]], r=2)
    f1 = [r[:] for r in a]
    _cracks(f1, keys, 7, 0.0)
    aura(f1, [keys[3], keys[2], keys[1]], r=3)
    f2 = _tint(a, keys, pal)
    _cracks(f2, keys, 9, .5)
    aura(f2, [keys[3], keys[2], keys[1]], r=3)
    f3 = [['.'] * N for _ in range(N)]
    for y in range(N):
        for x in range(N):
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
