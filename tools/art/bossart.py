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
