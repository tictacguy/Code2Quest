"""The three story bosses redrawn, 96x96 like the rest, each in two phases: Skarrow, Orrimund and
Vaedris. Bodies are sculpted (sculpt.py): rounded solids lit from the top left in several tones,
shadows where one lies over another, an ink outline; teeth, eyes, glints and effects go on after.

Phase 1 is the boss as the party meets it; phase 2, below half its life, is the same creature
changed in shape, pose and parts, not in colour alone. Standard library only."""
import math

from sculpt import Sculpt, arm, aura, fist, flame, put, rows, smoke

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


def skarrow(pose='idle', t=0):
    """Phase 1: the self-crowned king, standing tall in his red curtain of a cloak, the golden
    stew pot on his head, the stolen Lantern Stone at his chest. One fist shaken over his head,
    the other on his sceptre, a bent toasting fork planted at his side."""
    s = Sculpt(N, N)
    b = t if pose == 'idle' else 0
    up = pose == 'act'
    hem = [(80, 90), (74, 94), (66, 88), (58, 94), (50, 90), (42, 95), (33, 89), (25, 94), (17, 89)]
    s.sheet([(22, 36), (74, 36), (82, 60)] + hem + [(14, 60)], CLOAK, z=-30, bulge=.45)
    s.sheet([(26, 40), (70, 40), (74, 64), (66, 88), (30, 88), (22, 64)], LINING, z=-28, bulge=.3)
    for side in (-1, 1):
        s.limb(48 + side * 9, 70, 9, 48 + side * 15, 81, 7.5, SKIN, z0=-2, z1=2)
        s.blob(48 + side * 15, 80, 6, 5, SKIN, z=6, rz=4)                            # the knee
        s.limb(48 + side * 15, 82, 7, 48 + side * 15, 90, 6.5, SKIN, z0=2, z1=3)
        s.blob(48 + side * 16, 91, 9, 4, LEATHER, z=6, rz=4)
    s.sheet([(34, 68), (62, 68), (60, 84), (53, 80), (48, 87), (42, 80), (36, 84)], LEATHER, z=14, bulge=.6)
    s.blob(48, 60 + b, 19, 13, SKIN, z=4, rz=15)
    s.blob(48, 47 + b, 22, 12, SKIN, z=3, rz=13)
    s.blob(48, 36 + b, 16, 6, SKIN, z=2, rz=6)                                       # the traps
    for side in (-1, 1):
        s.blob(48 + side * 10, 45 + b, 10, 7, SKIN, z=9, rz=8, tilt=side * .2)
        s.blob(48 + side * 25, 39 + b, 10, 9, SKIN, z=7, rz=9)
    s.sheet([(30, 66 + b), (66, 66 + b), (66, 70 + b), (30, 70 + b)], LEATHER, z=20, bulge=.2)
    # the shaken fist (in act both arms come up, the sceptre high)
    if up and t:
        arm(s, 24, 40, 14, 26, 18, 10, 8.5, SKIN, z=6, dz=(2, 6))
        fist(s, 19, 8, 7, SKIN, z=10)
    else:
        arm(s, 24, 40 + b, 11, 28, 12, 13, 8.5, SKIN, z=6, dz=(-2, 2))
        fist(s, 12, 9, 7, SKIN, z=6, side=-1)
    if not (up and t):
        s.limb(11.5, 21, 6.4, 12, 17, 6.4, IRON, z0=7, z1=8)
    # the sceptre arm, the fist round the shaft
    hx, hy = (80, 18) if up else (82, 66)
    if up:
        arm(s, 72, 40, 82, 32, hx, hy + 6, 8.5, SKIN, z=6, dz=(2, 6))
    else:
        arm(s, 72, 40 + b, 80, 54, hx, hy - 4, 8.5, SKIN, z=6, dz=(4, 8))
    s.limb(hx + 4, hy + 28 if up else 93, 1.8, hx + 5, hy - 40 if up else 6, 1.8, IRON, z0=12)   # the shaft
    fist(s, hx, hy, 7, SKIN, z=15, side=1)
    skarrow_head(s, 48, 27 + b, 14, jaw=3 if up else 0)
    # the crown
    s.sheet([(35, 4 + b), (61, 4 + b), (62, 16 + b), (34, 16 + b)], GOLD, z=16, bulge=.95)
    s.blob(48, 16 + b, 16, 3.5, GOLD, z=20, rz=4)
    s.blob(48, 4 + b, 13, 2.5, GOLD, z=18, rz=3)
    s.limb(63, 9 + b, 2.2, 69, 8 + b, 1.6, GOLD, z0=16)
    s.limb(33, 9 + b, 2.2, 27, 8 + b, 1.6, GOLD, z0=16)
    g = s.render()
    # the fork's tines, bent
    tx, ty = (hx + 5, hy - 40) if up else (hx + 5, 6)
    for dx in (-5, 0, 5):
        line(g, tx + dx, ty - 5, tx + dx * .6, ty + 1, 'Y'); put(g, tx + dx, ty - 6, 'L')
    line(g, tx - 5, ty + 1, tx + 5, ty + 1, 'y')
    skarrow_face(g, 48, 27 + b, jaw=3 if up else 0, roar=up)
    line(g, 54, 4 + b, 64, -6, 'K', 2); line(g, 55, 4 + b, 64, -5, '4')            # the ladle
    for k in range(-11, 12):
        put(g, 48 + k, 41 + b + abs(k) * .45, '3' if k % 2 else '2')
    gem(g, 48, 48 + b, 3.5)
    warts(g, [(40, 58 + b), (57, 63 + b), (30, 44 + b), (66, 40 + b), (44, 30 + b)])
    if pose == 'hit':
        return [r[2:] + ['.', '.'] for r in g]
    return g


def skarrow_p2(pose='idle', t=0):
    """Phase 2: the Lantern Stone has sunk into his chest and its light runs through him. He
    drops to his knuckles, swollen, scrap stuck in his back like spines, the pot crumpled over one
    ear, the cloak torn to a rag round his waist, teal fire off his shoulders."""
    s = Sculpt(N, N)
    b = t if pose == 'idle' else 0
    for side in (-1, 1):                                       # spines of scrap behind
        for k, (dx, h) in enumerate(((14, 18), (24, 14), (32, 10))):
            s.limb(48 + side * dx, 36, 2.2, 48 + side * (dx + 6), 36 - h, .8, IRON, z0=-10)
    for side in (-1, 1):
        s.limb(48 + side * 10, 72, 10, 48 + side * 20, 82, 8, SKIN, z0=-4, z1=0)
        s.blob(48 + side * 20, 81, 6, 5, SKIN, z=4, rz=4)
        s.limb(48 + side * 20, 82, 8, 48 + side * 22, 90, 7, SKIN, z0=0, z1=2)
        s.blob(48 + side * 23, 91, 9, 4, LEATHER, z=4, rz=4)
    s.sheet([(30, 70), (66, 70), (70, 80), (60, 78), (54, 88), (46, 80), (38, 88), (28, 80)], CLOAK, z=8, bulge=.6)
    s.blob(48, 64 + b, 21, 12, SKIN, z=2, rz=14)
    s.blob(48, 50 + b, 26, 14, SKIN, z=4, rz=15)
    for side in (-1, 1):
        s.blob(48 + side * 11, 48 + b, 12, 8, SKIN, z=11, rz=9, tilt=side * .25)
        s.blob(48 + side * 29, 38 + b, 13, 11, SKIN, z=7, rz=12)
    reach = 6 if pose == 'act' and t else 0
    for side in (-1, 1):                                       # the arms out like a gorilla's
        arm(s, 48 + side * 30, 42 + b, 48 + side * 42, 60, 48 + side * (38 - reach), 80, 10, SKIN, z=8, dz=(6, 14))
        s.limb(48 + side * 41, 66, 9.5, 48 + side * 40, 70, 9.6, IRON, z0=15, z1=16)
        fist(s, 48 + side * (38 - reach), 86, 9, SKIN, z=22, down=True, side=-side)
    skarrow_head(s, 48, 38 + b, 22, ears=(27, 4), jaw=4)
    s.sheet([(28, 22 + b), (50, 14 + b), (58, 26 + b), (52, 30 + b), (40, 27 + b), (30, 33 + b)], GOLD, z=26, bulge=.9)
    s.blob(40, 30 + b, 13, 3, GOLD, z=30, rz=3, tilt=-.35)
    g = s.render()
    veins = [((48, 54), (36, 48), (26, 42)), ((48, 54), (60, 48), (72, 42)), ((48, 54), (44, 63), (40, 70)),
             ((48, 54), (54, 63), (58, 70)), ((26, 42), (12, 58), (10, 76)), ((72, 42), (84, 58), (86, 76))]
    for pts in veins:
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            n = int(max(abs(x1 - x0), abs(y1 - y0))) * 2
            for i in range(n + 1):
                x = x0 + (x1 - x0) * i / n + math.sin(i * .9) * .8
                y = y0 + (y1 - y0) * i / n + b
                if 0 <= int(y) < N and g[int(y)][int(x)] not in '.K':
                    put(g, x, y, 'd' if i % 3 else 'D')
    gem(g, 48, 54 + b, 4.5)
    skarrow_face(g, 48, 38 + b, jaw=4, eyes=('D', 'W'), roar=True)
    for x, h, sd in ((16, 15, 0), (23, 19, 1.3), (73, 19, 2.1), (80, 14, 3.0)):
        flame(g, x, 30 + b, h + 2 * t, 7, keys=TEAL_FIRE, seed=sd + t)
    if pose == 'hit':
        return [r[2:] + ['.', '.'] for r in g]
    return g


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


def orrimund(pose='idle', t=0):
    """Phase 1: a hunched colossus of carved stone tablets, leaning plates bound with straps of
    green-bronze, shoulders heaped high and uneven, the head's tablet sunk between them with its
    one round rune eye. Its arms hang to its knees and end in fists of stacked stone. Small
    tablets hang in the air round it. In act it lifts both fists over its head."""
    s = Sculpt(N, N)
    b = t if pose == 'idle' else 0
    up = pose == 'act'
    faces = []
    for x0, tl in ((28, .05), (54, -.05)):                                # short thick legs
        s.slab(x0 - 1, 86, x0 + 15, 94, STONE_DARK, z=2, depth=3, tilt=tl)
        faces.append(s.slab(x0, 72, x0 + 14, 86, STONE, z=4, depth=4, tilt=tl, chip=2))
    faces.append(s.slab(26, 58 + b, 70, 74 + b, STONE, z=6, depth=5, tilt=-.04, chip=3))
    chest = s.slab(22, 36 + b, 74, 60 + b, STONE, z=10, depth=6, tilt=.05, chip=3)
    s.slab(30, 44 + b, 66, 47 + b, BRONZE, z=17, depth=2, tilt=.05)
    s.slab(28, 62 + b, 68, 64 + b, BRONZE, z=12, depth=2, tilt=-.04)
    head = s.slab(37, 16 + b, 59, 36 + b, STONE, z=14, depth=5, chip=2)
    s.slab(12, 22 + b, 40, 42 + b, STONE, z=16, depth=6, tilt=.22, chip=3)    # shoulder plates, uneven
    s.slab(56, 18 + b, 86, 40 + b, STONE, z=16, depth=6, tilt=-.18, chip=3)
    s.slab(14, 30 + b, 38, 33 + b, BRONZE, z=22, depth=2, tilt=.22)
    s.slab(58, 26 + b, 84, 29 + b, BRONZE, z=22, depth=2, tilt=-.18)
    if up:
        for x0, tl in ((4, -.25), (74, .25)):
            s.slab(x0 + 3, 16, x0 + 15, 34, STONE, z=12, depth=4, tilt=tl)
            s.slab(x0, 0 + 3 * t, x0 + 19, 16 + 3 * t, STONE, z=14, depth=5, chip=3, tilt=tl)
    else:
        for x0, tl in ((9, .1), (73, -.12)):                              # long arms, fists at the knees
            s.slab(x0 + 2, 40 + b, x0 + 14, 58 + b, STONE, z=12, depth=4, tilt=tl, chip=1)
            s.slab(x0 + 1, 58 + b, x0 + 15, 70 + b, STONE, z=13, depth=4, tilt=tl, chip=1)
            s.slab(x0 - 3, 69 + b, x0 + 18, 86 + b, STONE, z=15, depth=5, chip=3, tilt=tl)
            s.slab(x0 - 1, 64 + b, x0 + 16, 66 + b, BRONZE, z=18, depth=2, tilt=tl)
    for (x, y) in ((5, 12), (88, 8), (3, 46), (91, 46)):
        yy = y + (t if x < 48 else -t)
        faces.append(s.slab(x - 3, yy - 4, x + 3, yy + 4, STONE, z=24, depth=2, tilt=.3 if x < 48 else -.25))
    g = s.render()
    glyphs(g, chest, rowsn=5)
    for f in faces:
        glyphs(g, f, rowsn=2, seed=3)
    rune_eye(g, 48, 25 + b, 5.5)
    crack(g, [(30, 38 + b), (34, 44 + b), (32, 50 + b), (36, 58 + b)])
    crack(g, [(64, 40 + b), (61, 48 + b), (64, 54 + b)])
    crack(g, [(18, 26 + b), (24, 32 + b)])
    for (x, y) in ((31, 45), (48, 45), (65, 45)):                         # rivets and verdigris
        put(g, x, y + b, 'L')
    for (x, y) in ((40, 46), (56, 45), (20, 31), (70, 27)):
        put(g, x, y + b, 'T')
    if pose == 'hit':
        return [r[2:] + ['.', '.'] for r in g]
    return g


def orrimund_p2(pose='idle', t=0):
    """Phase 2: the tower comes apart. Its tablets float loose round a column of rune-light, each
    one turned, the bronze bands snapped; the head's tablet has split in two and the eye, grown
    huge, hangs open between the halves in a ring of letters. No legs now: under it the stones of
    its legs lie broken and the light pours down to the floor."""
    s = Sculpt(N, N)
    b = t if pose == 'idle' else 0
    up = pose == 'act'
    faces = []
    for (x0, y0, w, h, tl) in ((26, 86, 14, 7, .25), (56, 87, 13, 6, -.3), (42, 89, 10, 5, .1)):   # its legs, fallen
        s.slab(x0, y0, x0 + w, y0 + h, STONE_DARK, z=0, depth=3, tilt=tl, chip=1)
    spread = 2 * t
    for (x0, y0, x1, y1, tl, z) in ((20, 54 - spread, 46, 66 - spread, -.18, 10), (52, 52 - spread, 78, 65 - spread, .2, 10),
                                    (16, 34, 44, 50, .12, 14), (54, 32, 82, 49, -.14, 14), (34, 66 + spread, 62, 76 + spread, .05, 8)):
        faces.append(s.slab(x0, y0 + b, x1, y1 + b, STONE, z=z, depth=5, tilt=tl, chip=2))
    s.slab(14, 42 + b, 30, 44 + b, BRONZE, z=18, depth=2, tilt=.12)        # snapped bands
    s.slab(64, 40 + b, 84, 42 + b, BRONZE, z=18, depth=2, tilt=-.14)
    lift = -8 if up else 0
    for (x0, y0, tl) in ((0, 58 + lift, -.3), (78, 56 + lift, .35)):        # fists hanging free
        s.slab(x0, y0 + b, x0 + 17, y0 + 14 + b, STONE, z=16, depth=5, tilt=tl, chip=2)
    for (x0, y0, tl) in ((3, 40, -.2), (79, 38, .25)):
        s.slab(x0, y0 + b, x0 + 14, y0 + 12 + b, STONE, z=12, depth=4, tilt=tl)
    s.slab(24, 4 + b, 44, 26 + b, STONE, z=16, depth=5, tilt=-.32, chip=2)  # the head, split
    s.slab(52, 4 + b, 72, 26 + b, STONE, z=16, depth=5, tilt=.32, chip=2)
    for (x, y) in ((6, 10), (88, 8), (10, 82), (86, 80), (48, 2)):
        yy = y + (t if x < 48 else -t)
        faces.append(s.slab(x - 3, yy - 4, x + 3, yy + 4, STONE, z=22, depth=2, tilt=.4 if x < 48 else -.4))
    g = s.render()
    # the column of light behind and through the gaps, then the eye in its ring of letters
    for y in range(0, 92):
        for x in range(36, 61):
            if g[y][x] == '.':
                d = abs(x - 48) / 12
                k = 'D' if d < .25 else 'd' if d < .55 else 'T' if d < .85 else 't'
                if d < .95 and (d < .7 or (x + y) % 2):
                    g[y][x] = k
    for f in faces:
        glyphs(g, f, rowsn=2, keys=('d', 'D'), seed=1)
    ring = 13
    for a in range(0, 360, 6):
        if (a // 6) % 3 == 2:
            continue
        x = 48 + math.cos(math.radians(a + t * 8)) * ring
        y = 28 + b + math.sin(math.radians(a + t * 8)) * ring
        put(g, x, y, 'D' if (a // 6) % 2 else 'W')
    rune_eye(g, 48, 28 + b, 9)
    aura(g, ['T', 't'], r=2)
    if pose == 'hit':
        return [r[2:] + ['.', '.'] for r in g]
    return g
