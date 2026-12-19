"""Monsters of the open world, drawn from code: five 32x32 beasts of the downs, the marsh and
the pastures, and Old Greymane, the 48x48 pack leader. Each has the frames every monster has:
idle_0, idle_1 (a one-pixel breath) and act. Flat shading in bands, ink outlines (K)."""
import math

from common import sprite_text
from shapes import Canvas, layered

OPENWORLD = 'assets/sprites/monsters/openworld.sprite'
BOSSES = 'assets/sprites/monsters/bosses.sprite'


def three(draw):
    """idle_0, idle_1 (1 px breath) and act from draw(dy, act), which returns an inked canvas."""
    return [(name, draw(dy, act).g) for name, dy, act in
            (('idle_0', 0, False), ('idle_1', 1, False), ('act', 0, True))]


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

    # the neck: idle, a tight S above the mantle; act, uncoiled and reaching down-left
    if not act:
        P = [(17, 12 + dy), (22, 8 + dy), (12, 6 + dy), (16, 2.5 + dy)]
        head, beak_to = (16.5, 2.8 + dy), (6, 6 + dy)
    else:
        P = [(16, 12), (17, 5), (10, 3), (8, 8)]
        head, beak_to = (8, 8.5), (0, 16)

    def neck(s):
        for k in range(40):
            t = k / 39
            x, y = bez(*P, t)
            w = 1.6 - .4 * t
            s.ellipse(x, y, w, w, NECK, bias=.3)

    def headpart(s):
        hx, hy = head
        s.ellipse(hx, hy, 2.4, 1.9, NECK, bias=.4)
        # black crest plume trailing back
        s.line(hx + 1, hy - 1, hx + 5, hy - 2, 'K')
        s.line(hx + 3, hy - 1, hx + 6, hy, 'K')
        # spear beak: gold, two pixels at the base, a fine point
        bx, by = beak_to
        n = 24
        for k in range(n + 1):
            t = k / n
            x, y = hx - 1.5 + (bx - hx + 1.5) * t, hy + .5 + (by - hy - .5) * t
            s.put(x, y, 'Y')
            if t < .6:
                s.put(x, y + 1, 'y')
        s.put(hx - .5, hy - .5, 'R')

    return layered(32, 32, [legs, water, mantle, neck, headpart])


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
    c = Canvas(32, 32)
    BARK = ['u', 'U', 'n']
    # legs
    for lx in (11, 14, 18, 21):
        c.line(lx, 22 + dy, lx, 30, 'u')
        c.put(lx, 30, 'K')
    # body
    c.ellipse(16, 20 + dy, 8.5, 5, BARK, bias=-.05)
    # bark furrows
    for x in range(10, 23, 3):
        c.line(x, 17 + dy, x + 1, 23 + dy, 'u')
    # neck and head
    hy = 11 + dy + (3 if act else 0)
    c.ellipse(16, 15 + dy, 3.2, 4.5, BARK, bias=.05)
    c.ellipse(16, hy, 3.6, 3.6, BARK, bias=.1)
    c.ellipse(16, hy + 3, 2, 1.6, ['U', 'n', 'S'], bias=.1)
    c.put(16, hy + 3, 'K')
    # glowing eyes
    c.put(14, hy, 'T')
    c.put(18, hy, 'T')
    # antlers: branches with leaves
    for side in (-1, 1):
        x0, y0 = 16 + side * 2, hy - 3
        x1, y1 = 16 + side * 8, hy - 9
        if act:
            x1, y1 = 16 + side * 10, hy - 6
        c.line(x0, y0, x1, y1, 'U')
        c.line((x0 + x1) / 2, (y0 + y1) / 2, (x0 + x1) / 2 - side * 1, y1 - 1, 'U')
        c.line(x1, y1, x1 + side * 2, y1 - 1, 'U')
        for (lx, ly) in ((x1, y1 - 1), ((x0 + x1) / 2 - side, y1 - 2), (x1 + side * 2, y1 - 2)):
            c.ellipse(lx + .5, ly + .5, 1.6, 1.3, ['G', 'h', 'H'], bias=.2)
    # moss and a teal mushroom on the back
    c.ellipse(13, 16 + dy, 2.5, 1.2, ['G', 'h'], bias=.2)
    c.put(21, 15 + dy, 'T')
    c.put(21, 16 + dy, '5')
    return c


# ---------- Old Greymane: the old pack leader, long and low, a silver ruff, scars (48x48) ----------
FUR = ['1', '2', '3']
FAR = ['1', '1', '2']
RUFF = ['3', '4', '5']


def leg(s, x0, y0, x1, y1, ramp, w=3, knee=None):
    pts = [(x0, y0), knee, (x1, y1)] if knee else [(x0, y0), (x1, y1)]
    for (ax, ay), (bx, by) in zip(pts, pts[1:]):
        n = int(max(abs(bx - ax), abs(by - ay)) * 2) + 1
        for k in range(n + 1):
            t = k / n
            x, y = ax + (bx - ax) * t, ay + (by - ay) * t
            for d in range(w):
                s.put(x - w / 2 + d + .5, y, ramp[1] if d < w - 1 else ramp[0])
            s.put(x - w / 2 + .5, y, ramp[2])
    # paw
    s.rows(int(x1 - w / 2 - .5), int(y1), [ramp[1] * (w + 1), 'K' * (w + 1)])


def greymane(dy, act):
    hd = 3 if act else 0       # head drops and pushes forward when it lunges
    hx = -2 if act else 0

    def far_legs(s):
        leg(s, 23, 27 + dy, 23, 40, FAR, knee=(24, 34))
        leg(s, 35, 28 + dy, 36, 40, FAR, knee=(37, 33))

    def tail(s):
        # a heavy brush, held low and out behind
        for k in range(14):
            t = k / 13
            x = 41 + t * 5
            y = 23 + dy + t * 9 + t * t * 2
            r = 2.4 + t * 1.4 - t * t * 1.9
            s.ellipse(x, y, r, r + .3, FUR if t < .75 else ['2', '3', '4'], bias=-.05)

    def body(s):
        s.ellipse(30, 27 + dy, 12, 5.6, FUR, bias=-.2)       # long low trunk
        s.ellipse(37.5, 26 + dy, 5.6, 5.8, FUR, bias=-.1)        # haunch
        s.ellipse(21, 23 + dy, 7.5, 7.8, FUR, bias=.05)        # hunched shoulders, high
        # a pale line down the spine and two old scars on the flank
        for x in range(16, 42):
            y = round(15.6 + dy + (x - 21) ** 2 * .018 + (4 if x > 26 else 0) * min(1, (x - 26) / 6))
            if s.get(x, y + 1) != '.':
                s.put(x, y + 1, '3')
        s.line(29, 24 + dy, 32, 28 + dy, 'r')
        s.line(32, 24 + dy, 34, 27 + dy, 'r')

    def near_legs(s):
        leg(s, 17, 27 + dy, 15, 40, FUR, w=4, knee=(17, 34))
        leg(s, 39.5, 28 + dy, 39.5, 40, FUR, w=4, knee=(42.5, 33))

    def ruff(s):
        # silver ruff round the neck only: short, shaggy, under the jaw
        s.ellipse(15.5 + hx, 23 + dy + hd * .5, 4.6, 7.4, RUFF, bias=.25)
        for (x, y) in ((17, 16.5), (19.5, 18.5)):
            s.poly([(x - 1.5 + hx, y + 2 + dy), (x + 1.5 + hx, y + 2 + dy), (x + 1 + hx, y - 1.5 + dy)], RUFF, bias=.3)
        for (x, y) in ((12, 30), (14.5, 31.5), (17, 31)):
            s.poly([(x - 1.5 + hx, y - 2 + dy), (x + 1.5 + hx, y - 2 + dy), (x + hx, y + 1.5 + dy)], RUFF, bias=.1)

    def head(s):
        cx, cy = 11 + hx, 22 + dy + hd
        s.ellipse(cx, cy, 5.2, 4.4, FUR, bias=.1)
        # ears laid back
        s.poly([(cx - 1, cy - 3), (cx + 1.5, cy - 9), (cx + 2.5, cy - 3)], None, flat='2')
        s.poly([(cx + 2, cy - 3), (cx + 5.5, cy - 8), (cx + 5, cy - 6.5), (cx + 6, cy - 5.5), (cx + 5, cy - 2)], None, flat='1')
        s.put(cx + 1.5, cy - 6, 'k')
        s.put(cx + 1.5, cy - 5, 'k')
        # long snout reaching forward and a little down
        s.poly([(cx - 3, cy - 1.5), (cx - 11, cy + 2), (cx - 11, cy + 4), (cx - 2, cy + 4)], FUR, bias=.2)
        s.put(cx - 11, cy + 2, 'K')
        s.put(cx - 11, cy + 3, 'K')
        # brow ridge, amber eye, and the blind far eye under a scar
        s.line(cx - 4, cy - 2, cx - 1, cy - 1.5, '1')
        s.rows(int(cx - 3), int(cy - 1), ['OO'])
        s.put(cx - 2, cy - 1, 'K')
        s.put(cx + 2, cy - 1, '5')
        s.line(cx + 1.5, cy - 3, cx + 2.5, cy, 'r')
        # mouth
        if act:
            s.rows(int(cx - 10), int(cy + 4), ['KWKWKWKWK', 'KrrrrrrrK', '.KWKWKWK.'])
        else:
            s.line(cx - 10, cy + 4, cx - 3, cy + 4, '1')
            s.put(cx - 8, cy + 4, 'W')

    return layered(48, 48, [far_legs, tail, body, near_legs, ruff, head])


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
                                'stiltwader: a marsh heron under a mantle of wings; the neck uncoils to strike.')),
        (OPENWORLD, sprite_text('mossback', 32, 32, three(mossback),
                                'mossback: a great tortoise whose shell is a mossy hillock.')),
        (OPENWORLD, sprite_text('barkstag', 32, 32, three(inked(barkstag)),
                                'barkstag: a stag of bark and root; its antlers are living branches.')),
        (OPENWORLD, sprite_text('stone_scribe', 32, 32, three(stone_scribe),
                                'stone_scribe: the scribe statue come alive, an empty hood, rune light in its cracks;\n'
                                'it holds its stone book like a shield and slams it open in act.')),
        (BOSSES, sprite_text('greymane', 48, 48, three(greymane),
                             'Old Greymane 48x48: the old pack leader, long and low, scarred, a silver ruff.')),
    ]
