"""New monsters of the Vale, drawn from code at 32x32 in the style of the other monsters: two that
come out at night (hushmoth, peat_hound) and three by day (strawjack, flintback, cliffkite).
Each has idle_0, idle_1 (a one-pixel breath) and act, keeps its top two rows empty, and is
written whole into assets/sprites/monsters/beasts.sprite."""
from common import sprite_text
from monsters import three
from rare import put, stamp, taper
from shapes import layered

WHOLE_FILES = True
BEASTS = 'assets/sprites/monsters/beasts.sprite'
W = H = 32


# ---------- Hushmoth: a furry lilac moth; two spots on its wings glow like lit windows ----------
FUR = ['2', '3', '4', '5']
WING = ['p', '2', '3', 'v']
WINDOW = ['ppppp', 'pLpLp', 'ppppp', 'pYpYp', 'ppppp']


def hushmoth(dy, act):
    lift = -2 if act else dy                     # the wings rise to strike, droop on the breath

    def lower_wings(c):
        for s in (-1, 1):
            c.poly([(16 + s * 2, 16 + dy), (16 + s * 10, 16.5 + dy), (16 + s * 11.5, 21 + dy),
                    (16 + s * 8, 26.5 + dy), (16 + s * 3, 24 + dy)], ['p', 'P', '3', 'v'], bias=-.05)

    def upper_wings(c):
        for s in (-1, 1):
            c.poly([(16 + s * 2, 11 + dy), (16 + s * 8, 6.5 + lift), (16 + s * 15, 4.5 + lift),
                    (16 + s * 15.5, 7.5 + lift), (16 + s * 12.5, 14.5 + dy), (16 + s * 7, 17 + dy),
                    (16 + s * 2.5, 16 + dy)], WING, bias=.25)
            c.line(16 + s * 14.5, 5.5 + lift, 16 + s * 12, 14 + dy, 'v')     # a lilac band near the tip
            c.line(16 + s * 3, 12 + dy, 16 + s * 13, 6 + (lift + dy) / 2, '2')   # veins
            c.line(16 + s * 3, 14 + dy, 16 + s * 10, 15.5 + dy, '2')

    def body(c):
        c.ellipse(16, 21 + dy, 3, 6, ['2', '3', '4', '5'], bias=-.05)

    def thorax(c):
        c.ellipse(16, 14 + dy, 3.6, 3.0, FUR, bias=0)
        c.ellipse(16, 10 + dy, 3.4, 2.8, FUR, bias=.1)

    def antennae(c):
        for s in (-1, 1):
            x0, x1 = 16 + s * 1.5, 16 + s * 7
            taper(c, [(x0, 7.5 + dy), (x1, 3.5 + dy)], 1.2, ['4', '5'], 1.0)
            for k in range(2):                    # feathered like a fern
                t = .45 + k * .3
                c.put(x0 + (x1 - x0) * t + s, 7.5 + dy + (3.5 - 7.5) * t + 1, '4')

    c = layered(W, H, [lower_wings, upper_wings, antennae, body, thorax])
    g = c.g
    for y in range(18, 26, 2):                     # the bands of the abdomen
        for x in (15, 16):
            if g[y + dy][x] not in '.K':
                g[y + dy][x] = '2'
    for s in (-1, 1):                              # the lit windows on the upper wings
        stamp(g, 16 + s * 9 - 2, 8 + (lift + dy + 1) // 2, WINDOW)
    stamp(g, 12, 9 + dy, ['.KK', 'KKv', 'KKK', '.K.'])   # big dark eyes on the sides of the head, a glint
    stamp(g, 17, 9 + dy, ['KK.', 'vKK', 'KKK', '.K.'])
    for x in (14, 16, 18):                      # a fur collar
        if g[16 + dy][x] not in '.':
            g[16 + dy][x] = '5'
    dust = ((4, 28), (27, 27), (2, 21)) if not act else ((3, 28), (6, 30), (25, 29), (28, 25), (1, 22), (30, 20))
    for x, y in dust:
        if g[y][x] == '.':
            g[y][x] = 'v' if (x + y) % 2 else '5'
    return c


# ---------- Peat hound: a low dog of wet peat, roots grown along its flanks, green eyes ----------
# Seen from the side, facing the party's left: the head hung low under a mossy hump.
PEAT = ['K', 'u', 'U', 'k']
FAR = ['K', 'u', 'u', 'U']
ROOT = ['u', 'U', 'U', 'n']


def peat_hound(dy, act):
    hy = dy - (2 if act else 0)                    # the head comes up to bite

    def far(c):                                    # the far legs, in shade
        c.poly([(10, 20 + dy), (13, 20 + dy), (12.5, 29), (10, 29)], FAR, bias=-.3)
        c.poly([(22, 20 + dy), (25, 20 + dy), (25.5, 29), (23, 29)], FAR, bias=-.3)

    def tail(c):
        taper(c, [(25, 14 + dy), (28.5, 15 + dy), (30.5, 19 + dy)], 2.4, PEAT, 1.0)

    def body(c):
        c.ellipse(18, 18 + dy, 8.5, 5, PEAT, bias=.05)
        c.ellipse(14.5, 14 + dy, 6, 4.2, PEAT, bias=.2)          # the hump over the shoulders

    def near(c):                                   # the near legs: a planted foreleg, a haunch
        c.poly([(8, 18 + dy), (12, 18 + dy), (11, 29), (7.5, 29)], PEAT, bias=0)
        c.ellipse(23, 19 + dy, 4, 4.5, PEAT, bias=.05)
        c.poly([(21, 21 + dy), (25.5, 21 + dy), (27, 29), (23.5, 29)], PEAT, bias=-.1)

    def ear(c):
        c.poly([(6, 15 + hy), (7.5, 10 + hy), (10.5, 15 + hy)], ['U', 'k', 'k', 's'], bias=.1)

    def head(c):
        c.ellipse(7.5, 17.5 + hy, 3.8, 3.3, ['u', 'U', 'U', 'k'], bias=.15)
        jaw = 2 if act else 0
        c.poly([(5, 17 + hy), (1, 18.5 + hy), (1, 20.5 + hy), (5.5, 21.5 + hy)], ['u', 'U', 'k', 'k'], bias=.2)
        if act:
            c.poly([(5, 21 + hy), (1.5, 21 + hy + jaw), (2, 22.5 + hy + jaw), (6, 22.5 + hy)], ['u', 'U', 'U', 'k'])

    def roots(c):                                  # a few roots, grown into the flank
        taper(c, [(13, 12 + dy), (15, 15.5 + dy), (14.5, 19 + dy), (16, 22 + dy)], 1.3, ROOT, 1.0)
        taper(c, [(20, 14 + dy), (21.5, 17 + dy), (20.5, 20 + dy)], 1.1, ROOT, 1.0)

    c = layered(W, H, [far, tail, body, near, roots, head, ear])
    g = c.g
    for x, y, k in ((11, 10, 'G'), (12, 10, 'h'), (13, 9, 'G'), (14, 10, 'h'), (16, 10, 'G'), (17, 10, 'G')):
        if g[y + dy][x] not in '.':                # moss on the hump
            g[y + dy][x] = k
        elif g[y + dy + 1][x] not in '.':
            g[y + dy + 1][x] = k
    stamp(g, 5, 16 + hy, ['KKK', '.Hh'])           # a green eye under a heavy brow
    stamp(g, 0, 19 + hy, ['KK'])                   # the nose
    if act:
        stamp(g, 1, 21 + hy, ['WrrrK', '.WrrK'])
    else:
        stamp(g, 1, 21 + hy, ['KKKK'])
    for x, y in ((2, 22 + hy), (2, 23 + hy), (17, 24 + dy), (17, 26), (25, 30)):    # it drips
        if 0 <= y < H and g[y][x] == '.':
            g[y][x] = 'c' if y % 2 else 'C'
    for x, y in ((9, 13 + dy), (11, 12 + dy), (21, 15 + dy)):                       # a wet sheen
        if g[y][x] not in '.K':
            g[y][x] = '3'
    for x in (7, 9, 23, 25):                       # claws
        put(g, x, 29, '4')
    return c


# ---------- Strawjack: a living scarecrow with a sack for a head and a crow on its shoulder ----------
SACK = ['U', 'n', 'n', 'S']
COAT = ['g', 'G', 'G', 'h']
STRAW = ['y', 'Y', 'L']


def strawjack(dy, act):
    up = -3 if act else 0                          # the arms fling up and the crow takes off

    def pole(c):
        c.poly([(15, 21 + dy), (17.5, 21 + dy), (17.5, 29), (15, 29)], ['u', 'U', 'U', 'n'], bias=0)

    def arms(c):
        for s in (-1, 1):
            c.poly([(16 + s * 3, 13 + dy), (16 + s * 11, 12.5 + dy + up), (16 + s * 11.5, 16 + dy + up),
                    (16 + s * 4, 18 + dy)], COAT, bias=-.1)

    def straw(c):                                  # straw bursting from the cuffs and below the coat
        for s in (-1, 1):
            for k, (ex, ey) in enumerate(((14, 11), (15, 14), (14.5, 17))):
                taper(c, [(16 + s * 11, 14 + dy + up), (16 + s * ex, ey + dy + up)], 1.2, STRAW, 1.0)
        for x in (11.5, 13.5, 18.5, 20.5):
            taper(c, [(x, 21 + dy), (x + (x - 16) * .25, 25 + dy)], 1.3, STRAW, 1.0)

    def coat(c):
        c.poly([(11, 13 + dy), (21, 13 + dy), (22, 23 + dy), (16, 22 + dy), (10, 23 + dy)], COAT, bias=0)

    def head(c):
        c.ellipse(16, 9.5 + dy, 4.3, 3.8, SACK, bias=.1)

    def hat(c):
        c.poly([(9, 6.5 + dy), (23, 6 + dy), (22, 7.5 + dy), (10, 8 + dy)], ['y', 'U', 'n', 'n'], bias=0)
        c.poly([(12.5, 6.5 + dy), (14, 3 + dy), (18, 2.5 + dy), (19.5, 6.5 + dy)], ['y', 'U', 'n', 'n'], bias=.1)

    c = layered(W, H, [pole, straw, arms, coat, head, hat])
    g = c.g
    stamp(g, 13, 8 + dy, ['KK.KK', 'Ko.oK'])       # holes for eyes, an ember in each
    stamp(g, 13, 11 + dy, ['KnKnK'])               # a stitched grin
    for x in range(12, 21):                        # the rope at the neck and the belt
        if g[13 + dy][x] not in '.':
            g[13 + dy][x] = 'n' if x % 2 else 'U'
        if g[20 + dy][x] not in '.':
            g[20 + dy][x] = 'n' if x % 2 else 'U'
    stamp(g, 12, 15 + dy, ['RR', 'RO'])            # a red patch and stitches on the coat
    stamp(g, 18, 17 + dy, ['K.K', '.K.'])
    stamp(g, 19, 5 + dy, ['R'])                    # a red band on the hat
    crow = (['..KK....', '.K12K...', 'K1W1KYY.', 'K1111K..', '.K111K..', '..K1K...', '...KK...']
            if not act else
            ['K.....K.', 'K1...1K.', '.K1.12K.', '..K11W1K', '..K111KYY', '...K11K..', '....K....'])
    cx, cy = (21, 8 + dy) if not act else (22, 4)
    if act:
        cx, cy = 23, 3
    for j, r in enumerate(crow):                   # the crow, perched or taking off
        for i, k in enumerate(r):
            if k != '.':
                put(g, cx + i, cy + j, k)
    for x, y in ((14, 29), (18, 29), (13, 28), (19, 28)):                  # straw on the ground
        if g[y][x] == '.':
            g[y][x] = 'Y'
    return c


# ---------- Flintback: a heavy lizard of the hills; the flint plates on its back strike sparks ----------
# Seen at three quarters, facing the party's left: low and long, legs splayed, a ragged crest
# of knapped flint along the spine from the neck to the tail.
HIDE = ['u', 'U', 'y', 'Y']
FARHIDE = ['K', 'u', 'U', 'y']
FLINT = ['1', '2', '3', '4']
# (x, height, half width): plates along the spine, uneven like a knapped edge
PLATES = ((9.5, 3, 1.5), (12, 6, 1.8), (14.5, 4, 1.5), (17.5, 7, 2.2), (20.5, 3.5, 1.6), (23, 5, 1.8),
          (26, 2.5, 1.4))


def spine(x):
    """Where the back is at column x: it rises over the shoulders and drops along the tail."""
    return 17 - 2.2 * max(0.0, 1 - abs(x - 16) / 10) + max(0.0, x - 24) * .3


def flintback(dy, act):
    hy = dy + (1 if act else 0)                    # the head dips and the jaw opens to strike

    def far(c):                                    # the far legs, splayed out behind
        c.poly([(8, 20 + dy), (11, 20 + dy), (10, 25 + dy), (7, 25.5 + dy)], FARHIDE, bias=-.2)
        c.poly([(21, 20 + dy), (24, 20 + dy), (26, 24.5 + dy), (23, 25 + dy)], FARHIDE, bias=-.2)

    def plate(x, h, w):
        def draw(c):
            base = spine(x) + dy + 1
            c.poly([(x - w, base), (x - w * .7, base - h * .7), (x - .2, base - h), (x + w * .5, base - h * .8),
                    (x + w, base - h * .3), (x + w, base)], FLINT, bias=.15)
        return draw

    def tail(c):
        taper(c, [(23, 20 + dy), (27, 21 + dy), (30, 23.5 + dy), (30.5, 27 + dy)], 3.2, HIDE, 1.0)

    def body(c):
        c.ellipse(16.5, 20 + dy, 9, 4, HIDE, bias=.05)

    def near(c):                                   # the near legs, elbows out, claws in the dirt
        c.poly([(9, 21 + dy), (12.5, 21 + dy), (12, 25 + dy), (13.5, 28), (8.5, 28), (9.5, 25 + dy)],
               HIDE, bias=0)
        c.poly([(19.5, 21 + dy), (23.5, 21 + dy), (24, 25 + dy), (25, 28), (20, 28), (20.5, 25 + dy)],
               HIDE, bias=0)

    def head(c):
        c.poly([(10, 17.5 + hy), (6, 17 + hy), (2.5, 18.5 + hy), (1, 20.5 + hy), (2.5, 22 + hy),
                (7, 22.5 + hy), (10.5, 22 + hy)], HIDE, bias=.25)
        if act:
            c.poly([(2.5, 22 + hy), (7, 22.5 + hy), (8, 24.5 + hy), (3, 24 + hy)], HIDE, bias=0)

    c = layered(W, H, [far, tail] + [plate(*p) for p in PLATES] + [body, near, head])
    g = c.g
    for x, h, w in PLATES:                         # a pale facet on each flint plate
        top = int(spine(x) + dy + 1 - h) + 1
        for j in range(max(1, int(h) - 2)):
            if g[top + j][int(x) - 1] not in '.K':
                g[top + j][int(x) - 1] = '5'
    for x in range(8, 24, 3):                      # pale scales along the belly
        if g[22 + dy][x] not in '.K':
            g[22 + dy][x] = 'Y'
    stamp(g, 5, 18 + hy, ['UKK', 'KoK'])           # an ember eye under a heavy brow
    put(g, 2, 19 + hy, 'K')                        # the nostril
    if act:
        stamp(g, 2, 22 + hy, ['WKWKW', 'rrrrK'])
    else:
        stamp(g, 3, 21 + hy, ['KKKKK'])
    for x in (9, 11, 13, 20, 22, 24):              # claws
        put(g, x, 28, '4')
    sparks = (((14, 7), 'L'), ((21, 8), 'O'), ((17, 6), 'W')) if not act else \
        (((13, 6), 'L'), ((15, 5), 'W'), ((17, 3), 'O'), ((20, 5), 'L'), ((22, 7), 'W'), ((11, 8), 'O'),
         ((24, 9), 'L'), ((19, 3), 'o'))
    for (x, y), k in sparks:                       # sparks struck off the crest
        yy = y + (dy if not act else 0)
        if 2 <= yy < H and g[yy][x] == '.':
            g[yy][x] = k
    return c


# ---------- Cliffkite: a rust-red raptor of the cliffs with a deep forked tail ----------
RUST = ['r', 'R', 'k', 'o']
CHEST = ['R', 'k', 'k', 's']


def cliffkite(dy, act):
    lift = -3 if act else dy                       # the wings rise high and the talons reach to strike

    def tail(c):
        c.poly([(13.5, 19 + dy), (18.5, 19 + dy), (23, 29.5), (20, 29), (16, 25 + dy), (12, 29), (9, 29.5)],
               RUST, bias=-.05)

    def wings(c):
        for s in (-1, 1):
            pts = [(16 + s * 3, 12 + dy), (16 + s * 9, 6 + lift), (16 + s * 15, 3.5 + lift),
                   (16 + s * 15.5, 6 + lift), (16 + s * 14, 7.5 + lift), (16 + s * 15, 9.5 + lift),
                   (16 + s * 13, 10.5 + lift), (16 + s * 14, 13 + (lift + dy) / 2), (16 + s * 11.5, 13.5 + dy),
                   (16 + s * 12, 16.5 + dy), (16 + s * 8, 18.5 + dy), (16 + s * 4, 19 + dy)]
            c.poly(pts, RUST, bias=.1)
            c.line(16 + s * 4, 15 + dy, 16 + s * 12.5, 12 + (lift + dy) / 2, 'r')     # the edge of the coverts
            c.line(16 + s * 5, 17.5 + dy, 16 + s * 11.5, 15 + dy, 'r')

    def legs(c):
        for s in (-1, 1):
            reach = 2 if act else 0
            c.poly([(16 + s * 1.5, 20 + dy), (16 + s * 3.5, 20 + dy), (16 + s * 3.5, 22.5 + dy + reach),
                    (16 + s * 1.5, 22.5 + dy + reach)], ['y', 'Y', 'Y', 'L'], bias=.1)

    def body(c):
        c.ellipse(16, 16 + dy, 4.2, 5.5, CHEST, bias=.05)


    c = layered(W, H, [tail, wings, legs, body])
    g = c.g
    for s in (-1, 1):                              # dark fingers on the wing tips and a pale bar
        for x, y in ((15, 4), (15, 5), (14, 7), (14, 8), (13, 10), (13, 11)):
            xx, yy = 16 + s * x, y + lift
            if 0 <= yy < H and g[yy][xx] not in '.K':
                g[yy][xx] = 'u'
        for x, y in ((11, 6), (12, 6), (11, 7)):  # the pale patch near the wing tip
            xx, yy = 16 + s * x, y + lift
            if 0 <= yy < H and g[yy][xx] not in '.K':
                g[yy][xx] = 'S'
    for x, y in ((14, 14), (17, 15), (15, 17), (18, 18), (13, 18)):      # streaks on the chest
        if g[y + dy][x] not in '.K':
            g[y + dy][x] = 'r'
    # the head, turned to the party's left: a rust crown, a dark brow over a gold eye, a pale
    # cheek, and a hooked beak, gold at the base and dark at the tip
    head = ['....KKKKK...', '...KkRkRkK..', '..KKKKKkskK.', '.KYKLKrsSsK.', 'KYYYYKsSSsK.']
    head += (['KuYYKsSSSkK.', 'Ku.KKsSSkK..', '.K..KksskK..'] if not act else
             ['KKKKKsSSSkK.', 'KrrrKsSSkK..', '.KyyKksskK..'])
    stamp(g, 10, 4 + dy, head)
    for s in (-1, 1):                              # talons
        ty = 23 + dy + (2 if act else 0)
        stamp(g, 12 if s < 0 else 17, ty, ['4K4'])
    return c

FORMS = [
    ('hushmoth', hushmoth, 'hushmoth: a furry lilac moth of the night; two spots on its wings glow like lit windows.'),
    ('peat_hound', peat_hound, 'peat_hound: a low dog of wet peat with roots along its flanks and green eyes.'),
    ('strawjack', strawjack, 'strawjack: a living scarecrow with a sack for a head and a crow on its shoulder.'),
    ('flintback', flintback, 'flintback: a heavy lizard of the hills; the flint plates on its back strike sparks.'),
    ('cliffkite', cliffkite, 'cliffkite: a rust-red raptor of the cliffs with a deep forked tail.'),
]


def sprites():
    text = ('# New monsters of the Vale, drawn by tools/art/beasts.py. 32x32, idle_0 idle_1 act.\n\n')
    blocks = [sprite_text(name, W, H, three(draw), note) for name, draw, note in FORMS]
    return [(BEASTS, text + '\n'.join(blocks))]
