"""Monsters of the open world and the river, drawn from code at 32x32 (the bosses are in
bosses.py). Each has the frames every monster has:
idle_0, idle_1 (a one-pixel breath) and act. Flat shading in bands, ink outlines (K)."""
import math

from common import sprite_text
from shapes import Canvas, layered

OPENWORLD = 'assets/sprites/monsters/openworld.sprite'
RIVER = 'assets/sprites/monsters/river.sprite'


def three(draw):
    """idle_0, idle_1 (1 px breath) and act from draw(dy, act), which returns an inked canvas."""
    return fit_top([(name, draw(dy, act).g) for name, dy, act in
                    (('idle_0', 0, False), ('idle_1', 1, False), ('act', 0, True))])


TOP = 2                     # a monster leaves its top two rows empty in every frame


def fit_top(frames, margin=TOP):
    """Keep the top `margin` rows of every frame empty without moving the feet: take out of the
    upper part of the figure the rows that look most like the row below them (a stretch of
    horn, crest or flame), so tips and outlines stay whole. Every frame loses the same number
    of rows, and the other frames take the rows idle_0 took where they can, so the breath
    still reads as a breath."""
    def top(g):
        return next(y for y, r in enumerate(g) if any(k != '.' for k in r))

    def bottom(g):
        return max(y for y, r in enumerate(g) if any(k != '.' for k in r))

    n = max(0, margin - min(top(g) for _, g in frames))
    if not n:
        return frames
    ref_top, ref_rows, out = top(frames[0][1]), [], []
    for i, (name, g) in enumerate(frames):
        g = [list(r) for r in g]
        dy = top(g) - ref_top
        for k in range(n):
            t, b = top(g), bottom(g)
            best = None
            for r in range(t + 1, t + max(2, int((b - t) * .6))):
                cost = sum(a != c for a, c in zip(g[r], g[r + 1]))
                if i and k < len(ref_rows) and r == ref_rows[k] + dy + k:
                    cost -= 2                     # follow idle_0, so the frames stay alike
                if best is None or cost < best[0]:
                    best = (cost, r)
            r = best[1]
            if not i:
                ref_rows.append(r - k)
            g = [['.'] * len(g[0])] + g[:r] + g[r + 1:]
        out.append((name, g))
    return out


def inked(draw):
    """Wrap a drawing that does not ink itself."""
    def run(dy, act):
        c = draw(dy, act)
        c.outline()
        return c
    return run


# ---------- Crag ram: a ram of the high downs, heavy curled horns, a fleece like a cloud ----------
WOOL = ['3', '4', '5', 'W']

FACE = ['1', '2', '3']

HORN = ['u', 'U', 'n', 'S']

def horn(c, cx, cy, side):
    """A heavy horn seen from the front: it leaves the top of the head, sweeps out and down and
    curls forward to end by the cheek. side -1 = left, 1 = right."""
    turns = 1.45 * math.pi
    for k in range(300):
        t = k / 299
        th = -math.pi / 2 + side * t * turns
        r = 4.6 - 2.4 * t
        x = cx + math.cos(th) * r
        y = cy + math.sin(th) * r
        w = 2.0 - 1.0 * t
        ridge = (k // 22) % 2
        for a in range(-4, 5):
            for b in range(-4, 5):
                if a * a + b * b <= (w * 2) ** 2:
                    px, py = x + a * .5, y + b * .5
                    light = (-a * .25 - b * .35) / 2 + (.2 if ridge else -.1)
                    c.put(px, py, c.shade(light, HORN))

def body(c, dy=0, head_dy=0, lift=0):
    # legs first (behind the wool)
    for lx, ly in ((9, 26), (13, 27), (19, 27), (23, 26)):
        up = lift if lx == 9 else 0
        c.rows(lx, ly + 1 - up, ['22', '23', '12', '12', 'KK'])
    # wool body
    c.ellipse(16, 20 + dy, 11.5, 7, WOOL, bias=-.05)
    # lumpy fleece along the edge
    for (x, y, r) in ((6, 18, 2.6), (8, 24, 2.4), (26, 18, 2.6), (24, 24, 2.4), (11, 14.5, 2.4),
                      (21, 14.5, 2.4), (16, 26.5, 2.2), (4.8, 21.5, 1.8), (27.2, 21.5, 1.8)):
        c.ellipse(x, y + dy, r, r, WOOL, bias=-.05)
    # wool curls: small darker arcs
    for (x, y) in ((9, 18), (13, 16), (18, 17), (22, 19), (11, 22), (16, 23), (21, 22), (25, 21), (7, 21)):
        c.put(x, y + dy, '3')
        c.put(x + 1, y + dy - 1, '3')
    hy = 12 + dy + head_dy
    # horns, behind the face
    horn(c, 9.5, hy, -1)
    horn(c, 22.5, hy, 1)
    # head
    c.ellipse(16, hy, 4.2, 5.6, FACE, bias=.25)
    # muzzle
    c.ellipse(16, hy + 4, 2.8, 2.0, ['3', '4', '5'], bias=.1)
    c.put(15, hy + 4, '1')
    c.put(17, hy + 4, '1')
    # eyes: amber with a dark bar
    for ex in (14, 18):
        c.put(ex, hy, 'O')
        c.put(ex, hy - 1, '1')
    # forelock of wool between the horns
    c.ellipse(16, hy - 5, 3.2, 2, WOOL, bias=.3)


def crag_ram(dy, act):
    c = Canvas(32, 32)
    body(c, dy, 3 if act else 0, 2 if act else 0)
    return c


# ---------- Burrowtusk: a badger-faced boar that digs, shovel tusks, earth flying ----------
def burrowtusk(dy, act):
    c = Canvas(32, 32)
    HIDE = ['1', '2', '3']
    # dirt mound it is digging out of (behind the paws)
    c.ellipse(16, 29.5, 14, 3.2, ['u', 'U', 'n'], bias=.1)
    # body
    c.ellipse(16, 19 + dy, 12, 7.5, HIDE, bias=-.1)
    # bristle crest along the back
    for k, x in enumerate(range(7, 26, 2)):
        h = 3 if 11 <= x <= 21 else 2
        c.line(x, 12.5 + dy, x + (1 if x > 16 else -1), 12.5 + dy - h, '1')
    # head, low and wide
    hy = 18 + dy + (2 if act else 0)
    c.ellipse(16, hy, 7.2, 5.8, ['2', '3', '4'], bias=-.15)
    # pale blaze from the brow down the snout
    c.poly([(14.5, hy - 5.5), (17.5, hy - 5.5), (17, hy + 2), (15, hy + 2)], None, flat='5')
    # ears
    c.poly([(8.5, hy - 3), (10.5, hy - 7.5), (12, hy - 3.5)], None, flat='2')
    c.poly([(20, hy - 3.5), (21.5, hy - 7.5), (23.5, hy - 3)], None, flat='2')
    # snout
    c.ellipse(16, hy + 4, 3.6, 2.4, ['k', 's', '6'], bias=0)
    c.put(15, hy + 4, 'K')
    c.put(17, hy + 4, 'K')
    # eyes, small and red
    c.put(13, hy - 1, 'R')
    c.put(19, hy - 1, 'R')
    # shovel tusks curving up and out
    for side in (-1, 1):
        x0 = 16 + side * 3
        for k in range(14):
            t = k / 13
            x = x0 + side * (t * 5.5)
            y = hy + 4.5 - t * 6 + t * t * 1.5
            c.put(x, y, 'W' if t < .7 else '5')
            c.put(x, y + 1, '4')
    # digging claws
    for px in (9, 22):
        c.rows(px, 25 + (0 if not act else -1), ['222', '333', 'W.W'])
    if act:
        # clods of earth thrown up
        for (x, y) in ((4, 8), (6, 5), (27, 6), (25, 9), (3, 13), (28, 12)):
            c.rows(x, y, ['Uu', 'uu'])
    return c


# ---------- Stiltwader: a marsh heron mantling, wings like a dark umbrella, an S-neck ----------
WING = ['b', 'B', 'c']
NECK = ['4', '5', 'W']


def bez(p0, p1, p2, p3, t):
    u = 1 - t
    return tuple(u ** 3 * a + 3 * u * u * t * b + 3 * u * t * t * c + t ** 3 * d for a, b, c, d in zip(p0, p1, p2, p3))


def stiltwader(dy, act):
    def legs(s):
        s.line(14, 20, 14, 29, '2')
        s.line(18, 20, 18, 29, '2')
        s.line(15, 29, 12, 29, '1')
        s.line(19, 29, 16, 29, '1')

    def water(s):
        for x0, x1, y in ((8, 24, 30), (5, 11, 31), (21, 27, 31)):
            s.line(x0, y, x1, y, 'C')

    def mantle(s):
        top = 11 + dy - (1 if act else 0)
        sp = 13.5 if not act else 14.5
        s.poly([(16 - sp, 22 + dy), (16 - 8, top + 1), (16, top - 1), (16 + 8, top + 1), (16 + sp, 22 + dy),
                (16 + 10, 20 + dy), (16 + 6, 23 + dy), (16, 21 + dy), (16 - 6, 23 + dy), (16 - 10, 20 + dy)],
               WING, bias=-.1)
        for x in range(3, 30, 3):
            y = 21 + dy + (1 if x % 2 else 0)
            if abs(x - 16) > 2:
                s.line(x, y, x - .5, y + 2, 'b')

    # facing the party. Idle: the neck a short S above the mantle, the head looking straight at
    # you with the beak pointing down at you. Act: the neck uncoils toward the party, so the head
    # comes down and closer (bigger) and the beak opens.
    if not act:
        P = [(16, 13 + dy), (12.5, 10 + dy), (19.5, 8 + dy), (16, 6 + dy)]
        hx, hy, hr = 16, 5 + dy, 3.2
    else:
        P = [(16, 13), (11, 9), (21, 7), (16, 5)]
        hx, hy, hr = 16, 5, 4

    def neck(s):
        for k in range(40):
            t = k / 39
            x, y = bez(*P, t)
            w = 1.7 - .4 * t
            s.ellipse(x, y, w, w, NECK, bias=.3)

    def headpart(s):
        # black crest plumes flaring up behind the head
        s.line(hx, hy - hr + .5, hx + 3, hy - hr - 3, 'K')
        s.line(hx + 1, hy - hr + .5, hx + 5, hy - hr - 1.5, 'K')
        s.ellipse(hx, hy, hr, hr * .85, NECK, bias=.4)
        e = 1 if act else 0
        s.line(hx + 1 + e, hy - 1.5, hx + hr - .5, hy - hr + .5, '1')   # the dark stripe to the crest
        s.put(hx - 2 - e, hy - .5, 'K')                   # an eye each side of the beak
        s.put(hx + 1 + e, hy - .5, 'K')
        y = int(hy + 1)
        if not act:
            # the spear beak seen end on: wide at the base, a point that drops toward you
            s.rows(int(hx) - 1, y, ['YY', 'YY', 'Yy', 'Yy', 'Yy', '.y'])
        else:
            # thrust at the party, the beak wide open
            s.rows(int(hx) - 2, y, ['.YY.', 'YrrY', 'YrrY', 'YrRy', 'YrRy', 'Y..y', 'Y..y', 'y..y'])

    return layered(32, 32, [legs, water, mantle, neck, headpart])


# ---------- Reedstalker: a lean heron of the river reeds, turned three quarters to the party ----------
PLUME = ['u', 'U', 'n']
BREAST = ['n', 'L', 'W']
BILL = ['2', '3', '4']


def spear(s, x0, y0, x1, y1, lo='3', hi='4'):
    """A long bill from (x0, y0) to a point at (x1, y1): two pixels thick for the first half."""
    n = int(max(abs(x1 - x0), abs(y1 - y0)) * 2) + 1
    for k in range(n + 1):
        t = k / n
        x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
        s.put(x, y, hi)
        if t < .55:
            s.put(x, y + 1, lo)


def reeds(c):
    """Cattails either side, drawn on the finished canvas so they stay unlined."""
    for x, top in ((4, 22), (6, 19), (25, 24), (27, 21), (29, 23)):
        c.put(x, top, 'n')
        c.put(x, top + 1, 'n')
        for y in range(top + 2, 32):
            c.put(x, y, 'h' if y < top + 5 else 'G')


def reedstalker(dy, act):
    def legs(s):
        for x in (14, 18):
            s.line(x, 24 + dy, x, 30, 'n')
            s.line(x - 1, 31, x + 1, 31, 'y')

    def body(s):
        s.ellipse(16, 19 + dy, 4.6, 7, PLUME, bias=-.05)           # folded wings, narrow
        s.ellipse(15.5, 18 + dy, 2.3, 5.5, BREAST, bias=.15)       # the pale streaked breast
        for y in range(15, 23, 2):
            s.put(15, y + dy, 'n')
            s.put(17, y + 1 + dy, 'n')
        s.poly([(13, 24 + dy), (19, 24 + dy), (16, 28 + dy)], PLUME, bias=-.3)   # tail between the legs

    if not act:
        P = [(16, 13 + dy), (13.5, 10 + dy), (18.5, 8 + dy), (15.5, 5.5 + dy)]
        hx, hy, hr = 15.5, 4.5 + dy, 2.5
        tip = (hx - 7, hy + 6)
    else:
        P = [(16, 14), (17, 9), (13, 8), (11, 9)]
        hx, hy, hr = 10.5, 9, 3
        tip = (1, 18)

    def neck(s):
        for k in range(30):
            t = k / 29
            x, y = bez(*P, t)
            s.ellipse(x, y, 1.4, 1.4, BREAST, bias=.3)
        for k in range(2, 28, 4):
            x, y = bez(*P, k / 29)
            s.put(x, y, 'n')

    def head(s):
        s.line(hx + 1, hy - hr + .5, hx + 4, hy - hr - 2.5, 'G')      # the green crest plumes
        s.line(hx + 2, hy - hr + 1, hx + 5, hy - hr - 1, 'g')
        s.ellipse(hx, hy, hr, hr * .85, ['5', 'W', 'W'], bias=.3)
        s.line(hx - 1.5, hy - 1.5, hx + 1.5, hy - 1.5, '1')            # the dark cap
        s.put(hx - 1.5, hy - .5, 'K')                                  # both eyes show
        s.put(hx + 1, hy - .5, 'K')
        if act:
            spear(s, hx - 1.5, hy + .5, tip[0], tip[1] - 2)            # the bill opens to strike
            spear(s, hx - .5, hy + 1.5, tip[0] + 2, tip[1], lo='2', hi='3')
        else:
            spear(s, hx - 1, hy + .5, *tip)

    c = layered(32, 32, [legs, body, neck, head])
    reeds(c)
    return c


# ---------- Shellgrind: a river turtle with a shell of polished stone, facing the party ----------
SHELL = ['2', '3', '4', '5']
SKIN = ['g', 'G', 'h']


def shellgrind(dy, act):
    def shell(s):
        s.ellipse(16, 17 + dy, 13, 9, SHELL, bias=-.2)
        for x in (9.5, 16, 22.5):                                     # the seams between plates
            k = (x - 16) * .35
            s.line(x, 9.5 + dy, x + k, 22 + dy, '2')
        s.line(4, 18 + dy, 28, 18 + dy, '2')
        for x, y in ((7, 13), (12, 11), (18, 11), (24, 13)):         # polished highlights
            s.put(x, y + dy, '5')

    def rim(s):
        # moss hanging off the front rim, in tufts
        for x in range(4, 29):
            d = 1 if x % 3 == 0 else 0
            s.line(x, 22 + dy, x, 23 + dy + d, 'h' if x % 2 else 'G')

    def legs(s):
        for side in (-1, 1):
            x = 16 + side * 10.5
            s.ellipse(x, 25.5, 3.2, 3.8, SKIN, bias=.1)               # stubby front legs
            s.rows(int(x) - 2, 29, ['K.K.K'])                         # claws

    hy = 24.5 + dy + (1.5 if act else 0)
    hr = 4 if not act else 4.8

    def head(s):
        s.ellipse(16, hy, hr + .5, hr, SKIN, bias=.35)
        e = 3 if not act else 3.5
        s.rows(int(16 - e), int(hy - 1), ['YK'])                       # amber eyes, set wide
        s.rows(int(15 + e), int(hy - 1), ['KY'])
        s.line(16 - e - .5, hy - 2, 16 - e + 1, hy - 2, 'g')          # heavy brows
        s.line(15 + e - 1, hy - 2, 15 + e + .5, hy - 2, 'g')
        if act:
            s.rows(13, int(hy + 1), ['KYYYYK', 'KrrrrK', 'KrRRrK', '.KYYK.'])   # the beak gapes
        else:
            s.rows(14, int(hy + 1), ['YYYY', 'yYYy', '.yy.'])                  # the hooked beak, shut

    return layered(32, 32, [shell, rim, legs, head])


# ---------- Glass eel: a clear eel rising from its coil, its bones and a pale light showing ----------
GLASS = ['c', 'C', 'C']


def eel_path(dy, act):
    """Points (x, y, r) along the eel from the tail tip to the neck: a coil lying on the water,
    then the body rising to the head."""
    pts = []
    for k in range(90):                                   # a full coil, seen a little from above:
        t = k / 89                                        # round the back first, then the front
        a = math.pi * (.35 + 1.65 * t)
        pts.append((16 + math.cos(a) * 9, 25 - math.sin(a) * 3.4, .7 + 1.3 * t))
    top = (16, 9 + dy) if not act else (16, 7)
    lean = 0 if not act else -3
    for k in range(1, 50):
        t = k / 49
        x, y = bez((24.5, 23.5), (27, 16 + dy), (8 + lean, 15), top, t)
        pts.append((x, y, 2.1 - .3 * t))
    return pts


def glass_eel(dy, act):
    c = Canvas(32, 32)
    pts = eel_path(dy, act)
    for x, y, r in pts:
        c.ellipse(x, y, r + .4, r + .4, GLASS, bias=.1)
    for i, (x, y, r) in enumerate(pts):                   # see-through: the core is empty...
        if r > 1.2:
            c.ellipse(x, y, r - .9, r - .9, ['.'] * 3)
    for i, (x, y, r) in enumerate(pts):                   # ...but for the spine and its ribs
        if i % 3:
            c.put(x, y, '5' if i % 2 else 'W')
        elif r > 1.4:
            c.put(x - 1, y, '4')
            c.put(x + 1, y, '4')
    lx, ly, _ = pts[len(pts) - 22]                        # the pale light inside, mid-body
    for x, y in ((0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)):
        c.put(lx + x, ly + y, 'T')
    hx, hy = pts[-1][0], pts[-1][1] - 1.5
    hr = 3.6 if not act else 4.4
    c.ellipse(hx, hy, hr, hr * .8, ['c', 'C', '5'], bias=.3)
    e = 2 if not act else 2.5
    c.put(hx - e, hy - .5, 'T')                            # glowing eyes
    c.put(hx + e - 1, hy - .5, 'T')
    if act:
        c.rows(int(hx) - 2, int(hy + 1), ['bWbWb', 'bbbbb', '.WbW.'])   # needle teeth, jaws apart
        for x, y in ((6, 6), (26, 5), (4, 12), (28, 11), (9, 2), (23, 1)):
            c.put(x, y, 'C')                               # drops flung off as it rears
    else:
        c.line(hx - 1, hy + 1.5, hx, hy + 1.5, 'b')
    c.outline('b')
    return c


# ---------- Mossback: a great tortoise whose shell is a mossy hillock ----------
MOSS = ['g', 'G', 'h']


def mossback(dy, act):
    def legs(s):
        for lx in (3, 8, 21, 26):
            s.rows(lx, 21, ['333', '333', '233', '223', '122', '122', 'K1K'])

    def shell(s):
        s.ellipse(16, 12.5 + dy, 14.5, 10, MOSS, bias=-.05, mask=lambda x, y: y < 19 + dy)
        for (x0, y0, x1, y1) in ((10, 7, 8, 17), (16, 4, 16, 17), (22, 7, 24, 17), (6, 12, 26, 12)):
            s.line(x0, y0 + dy, x1, y1 + dy, 'g')
        s.ellipse(16, 18.5 + dy, 15, 2.2, ['1', '2', '3'], bias=-.1)
        for (x, y) in ((8, 8), (21, 5), (25, 12)):
            s.ellipse(x, y + dy, 1.8, 1.4, ['3', '4', '5'], bias=.2)
        s.line(14, 4 + dy, 12, 0 + dy, 'G')
        s.line(14, 4 + dy, 16, 0 + dy, 'h')
        s.line(14, 4 + dy, 14, 0 + dy, 'H')

    def head(s):
        # pushed out past the rim, low and forward
        hy = 25 + dy + (1 if act else 0)
        s.ellipse(16, hy, 6.4, 4.6, ['2', '3', '4', '5'], bias=-.1)
        # small gold eyes set wide, on the sides of the head
        for ex in (11, 21):
            s.put(ex, hy - 1, 'L')
            s.put(ex, hy - 2, '1')
        # a dark hooked beak: a wedge in the middle, the mouth line running back to the cheeks
        s.poly([(12.5, hy + .2), (19.5, hy + .2), (16.6, hy + 4.8), (15.4, hy + 4.8)], None, flat='1')
        s.line(12.5, hy + .5, 15.5, hy + 4.5, 'K')
        s.line(19.5, hy + .5, 16.5, hy + 4.5, 'K')
        s.line(12, hy + .5, 10, hy - .3, 'K')
        s.line(20, hy + .5, 22, hy - .3, 'K')
        s.put(15, hy + .5, '1')
        s.put(17, hy + .5, '1')
        s.put(14, hy + 1, '3')
        if act:
            s.line(14.5, hy + 2, 17.5, hy + 2, 'r')
            s.put(16, hy + 3, 'r')

    return layered(32, 32, [legs, shell, head])


# ---------- Barkstag: a stag of bark and root, antlers that are living branches ----------
def barkstag(dy, act):
    """48x48: one of the strongest of the open world, so drawn a size up. A stag of bark and
    root: leaf ears, glowing teal eyes, antlers that are living branches in leaf, moss and a
    teal mushroom on its back, roots spreading from its hooves."""
    c = Canvas(48, 48)
    BARK = ['u', 'U', 'n']
    LEAF = ['G', 'h', 'H']
    hy = 19 + dy + (4 if act else 0)            # it lowers its head to charge
    # hind legs, behind the body
    for lx in (16, 31):
        c.line(lx, 34 + dy, lx, 45, 'u', 2)
        c.put(lx, 45, 'K'); c.put(lx + 1, 45, 'K')
    # body, with bark furrows
    c.ellipse(24, 32 + dy, 12.5, 7, BARK, bias=-.05)
    for i, x in enumerate(range(15, 34, 4)):
        for y in range(27 + dy, 38 + dy):
            c.put(x + (1 if (y + i) % 5 < 2 else 0), y, 'u')
    for x, y in ((19, 30), (28, 34), (32, 29)):  # knots
        c.put(x, y + dy, 'K')
    # front legs, splayed and planted, roots spreading from the hooves
    for s, lx in ((-1, 20), (1, 27)):
        c.line(lx, 36 + dy, lx, 45, 'U', 2)
        c.line(lx + (1 if s < 0 else 0), 37 + dy, lx + (1 if s < 0 else 0), 44, 'n')
        for x in (lx, lx + 1):
            c.put(x, 45, 'K'); c.put(x, 46, 'K')
        c.line(lx + 2 * s + (1 if s > 0 else 0), 46, lx + 4 * s + (1 if s > 0 else 0), 46, 'u')   # a root along the ground
    # moss on the back and a teal mushroom
    c.ellipse(17.5, 26.5 + dy, 4.5, 1.8, LEAF, bias=.2)
    c.line(32, 25 + dy, 32, 27 + dy, '5')
    c.rows(30, 23 + dy, ['.CTT.', 'CTTTT'])
    # neck, head and muzzle
    c.ellipse(24, 26 + dy, 4.5, 6, BARK, bias=.05)
    for s in (-1, 1):                           # ears like leaves, behind the head, pointing up and out
        c.poly([(24 + s * 3, hy - 2), (24 + s * 6, hy - 5), (24 + s * 10, hy - 6.5),
                (24 + s * 8.5, hy - 3), (24 + s * 5, hy)], LEAF, bias=.15)
        c.line(24 + s * 4, hy - 2, 24 + s * 9, hy - 5.5, 'g')    # its midrib
    c.ellipse(24, hy, 5.2, 5, BARK, bias=.1)
    c.ellipse(24, hy + 5, 3, 2.4, ['U', 'n', 'S'], bias=.1)
    c.put(23, hy + 6, 'K'); c.put(24, hy + 6, 'K')
    # glowing eyes
    for ex in (20, 26):
        c.rows(ex, hy - 1, ['CT', 'TT'])
    # antlers: branches with leaves
    for s in (-1, 1):
        x0, y0 = 24 + s * 3, hy - 4
        if act:                                 # thrust forward and out
            mid, end, tine, out = (24 + s * 9, hy - 7), (24 + s * 16, hy - 8), (24 + s * 11, hy - 13), (24 + s * 18, hy - 12)
        else:
            mid, end, tine, out = (24 + s * 7, hy - 9), (24 + s * 13, hy - 12), (24 + s * 6, hy - 14), (24 + s * 17, hy - 10)
        c.line(x0, y0, mid[0], mid[1], 'U', 2)
        c.line(mid[0], mid[1], end[0], end[1], 'U', 2)
        c.line(mid[0], mid[1], tine[0], tine[1], 'U')
        c.line(end[0], end[1], out[0], out[1], 'U')
        c.line(end[0], end[1], end[0] + s, end[1] - 2, 'U')
        for lx, ly, r in ((tine[0], tine[1] - 1, 2.6), (end[0] + s, end[1] - 3, 3.0), (out[0] + s, out[1] - 1, 2.4)):
            c.ellipse(lx + .5, ly + .5, r, r * .7, LEAF, bias=.2)           # a clump of leaves
            c.ellipse(lx + .5 - s * r * .6, ly + 1.5, r * .6, r * .45, LEAF, bias=-.1)
    return c


# ---------- Stone scribe: the scribe statue come alive, guardian of the shrine's riddle ----------
STONE_ROBE = ['2', '3', '4', '5']


def stone_scribe(dy, act):
    """The guardian: the scribe's statue come alive, cracked, with rune light in the cracks and
    the eyes; it holds the stone book out like a shield and, in act, slams it open."""
    def robe(s):
        s.poly([(10, 12 + dy), (22, 12 + dy), (27, 30), (5, 30)], STONE_ROBE, bias=0)
        s.line(16, 16 + dy, 15, 29, '2')
        s.line(21, 18 + dy, 23, 29, '2')
        s.line(10, 20 + dy, 8, 29, '2')
        # cracks with rune light
        s.line(12, 24, 14, 27, 'T')
        s.line(14, 27, 13, 29, 'T')
        s.line(24, 21 + dy, 22, 24 + dy, 'T')

    def arms(s):
        for side in (-1, 1):
            x = 16 + side * 9
            s.ellipse(x, 17 + dy, 3, 4, STONE_ROBE, bias=.1)

    def head(s):
        hy = 7 + dy + (1 if act else 0)
        s.poly([(10, hy + 6), (11, hy - 2), (16, hy - 5), (21, hy - 2), (22, hy + 6)], STONE_ROBE, bias=.1)
        s.ellipse(16, hy + 1.5, 3.6, 3.4, ['1', '1', '2'], bias=0)      # the dark of the hood
        s.put(14, hy + 1, 'T')
        s.put(18, hy + 1, 'T')
        s.put(14, hy + 2, 'D' if act else 'T')
        s.put(18, hy + 2, 'D' if act else 'T')

    def book(s):
        if not act:
            # held closed, a heavy slab across the chest
            s.rows(8, 17 + dy, ['.KKKKKKKKKKKKKK.', 'K33333333333333K', 'K3444444444444 2K'.replace(' ', '4'),
                                'K3444444TT44442K', 'K3444444TT44442K', 'K2222222222222 2K'.replace(' ', '2'),
                                '.KKKKKKKKKKKKKK.'])
        else:
            # slammed open: two pages and a flash of runes
            s.rows(5, 16, ['.KKKKKKKKKKKKKKKKKKKKK.', 'K5555555555K5555555555K', 'K5WT5T55W5K5T55WT5T55K',
                           'K5555T555T5K55T5555T55K', 'K4444444444K4444444444K', '.KKKKKKKKKKKKKKKKKKKKK.'])
            for (x, y) in ((4, 12), (9, 10), (16, 9), (23, 10), (28, 12)):
                s.put(x, y, 'D')
                s.put(x, y - 1, 'T')

    parts = [robe, arms, head, book]
    return layered(32, 32, parts)


def sprites():
    return [
        (OPENWORLD, sprite_text('crag_ram', 32, 32, three(inked(crag_ram)),
                                'crag_ram: a ram of the high downs with heavy curled horns.')),
        (OPENWORLD, sprite_text('burrowtusk', 32, 32, three(inked(burrowtusk)),
                                'burrowtusk: a badger-faced boar that digs with shovel tusks.')),
        (OPENWORLD, sprite_text('stiltwader', 32, 32, three(stiltwader),
                                'stiltwader: a marsh heron under a mantle of wings, facing the party; the neck uncoils to strike.')),
        (OPENWORLD, sprite_text('mossback', 32, 32, three(mossback),
                                'mossback: a great tortoise whose shell is a mossy hillock.')),
        (OPENWORLD, sprite_text('barkstag', 48, 48, three(inked(barkstag)),
                                'barkstag: a stag of bark and root; its antlers are living branches.')),
        (OPENWORLD, sprite_text('stone_scribe', 32, 32, three(stone_scribe),
                                'stone_scribe: the scribe statue come alive, an empty hood, rune light in its cracks;\n'
                                'it holds its stone book like a shield and slams it open in act.')),
        (RIVER, sprite_text('reedstalker', 32, 32, three(reedstalker),
                            'A tall, lean heron with a spear of a beak and reed-coloured plumes, turned three\n'
                            'quarters to the party; in act the neck strikes and the bill opens.')),
        (RIVER, sprite_text('shellgrind', 32, 32, three(shellgrind),
                            'A river turtle with a shell of polished stone and moss along its rim, facing the\n'
                            'party; in act the head pushes out and the beak gapes.')),
        (RIVER, sprite_text('glass_eel', 32, 32, three(glass_eel),
                            'A clear eel: its bones show and a pale light burns inside. Seen only at night.\n'
                            'It rises from its coil to face the party; in act it rears and bares its teeth.')),
    ]
