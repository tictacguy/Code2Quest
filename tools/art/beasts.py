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
PEAT = ['K', 'u', 'U', 'k']
ROOT = ['U', 'n']


def peat_hound(dy, act):
    hy = dy - (2 if act else 0)                    # the head comes up to bite

    def hind(c):                                   # haunches and hind feet behind the shoulders
        for s in (-1, 1):
            c.ellipse(16 + s * 10, 19 + dy, 4, 5, PEAT, bias=-.1)
            c.poly([(16 + s * 9, 21 + dy), (16 + s * 12.5, 21 + dy), (16 + s * 13, 29), (16 + s * 9.5, 29)],
                   PEAT, bias=-.2)

    def body(c):                                   # a high hump of shoulders, the head hangs below it
        c.ellipse(16, 17 + dy, 10.5, 5.5, PEAT, bias=.1)

    def legs(c):
        for s in (-1, 1):
            c.poly([(16 + s * 3.5, 19 + dy), (16 + s * 8, 18 + dy), (16 + s * 7.5, 29), (16 + s * 3.5, 29)],
                   PEAT, bias=.05)

    def roots(c):                                  # roots along the flanks, one trailing to the ground
        for s in (-1, 1):
            end = [(16 + s * 13.5, 23 + dy), (16 + s * 14.5, 28)] if s < 0 else [(16 + s * 13, 20 + dy)]
            taper(c, [(16 + s * 6, 13 + dy), (16 + s * 10.5, 14 + dy), (16 + s * 12.5, 17.5 + dy)] + end,
                  1.4, ROOT, 1.0)
            taper(c, [(16 + s * 10.5, 14 + dy), (16 + s * 9, 17 + dy), (16 + s * 10, 20 + dy)], 1.0, ROOT, 1.0)

    def ears(c):
        for s in (-1, 1):
            c.poly([(16 + s * 2, 12 + hy), (16 + s * 6.5, 6.5 + hy), (16 + s * 6, 13.5 + hy)], PEAT, bias=.1)

    def head(c):
        c.ellipse(16, 14.5 + hy, 4.6, 3.8, ['u', 'U', 'U', 'k'], bias=.1)
        c.ellipse(16, 19 + hy, 2.8, 2.6 + (1 if act else 0), ['u', 'U', 'k', 'k'], bias=.2)

    c = layered(W, H, [hind, body, legs, roots, ears, head])
    g = c.g
    for x, y, k in ((9, 12, 'G'), (10, 12, 'h'), (11, 12, 'G'), (21, 12, 'G'), (22, 12, 'h'), (23, 12, 'G')):
        if g[y + dy][x] not in '.':                # moss on the hump
            g[y + dy][x] = k
    stamp(g, 12, 13 + hy, ['KKK', 'hHK'])          # green eyes under a heavy brow
    stamp(g, 17, 13 + hy, ['KKK', 'KHh'])
    stamp(g, 15, 18 + hy, ['KK'])                  # the nose
    if act:
        stamp(g, 14, 20 + hy, ['WrrrW', 'KrrrK', '.WKW.'])
    else:
        stamp(g, 15, 20 + hy, ['KK'])
    for x, y in ((16, 22 + hy), (16, 23 + hy), (6, 30), (25, 30), (9, 25 + dy)):    # it drips
        if 0 <= y < H and g[y][x] == '.':
            g[y][x] = 'c' if y % 2 else 'C'
    for x, y in ((8, 14 + dy), (9, 13 + dy), (24, 14 + dy), (14, 12 + hy)):        # a wet sheen
        if g[y][x] not in '.K':
            g[y][x] = '3'
    for s in (-1, 1):                              # claws in the mud
        for k in range(3):
            put(g, int(16 + s * (4 + k * 1.5)), 29, '4')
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
HIDE = ['u', 'U', 'y', 'Y']
FACE = ['y', 'Y', 'Y', 'L']
FLINT = ['1', '2', '3', '4']
# (x offset, top, half width, notch): chunky plates of knapped flint, the middle one the tallest
PLATES = ((-9.5, 10, 2.3, 1), (9.5, 10.5, 2.3, -1), (-5, 6.5, 2.6, -1), (5, 7, 2.6, 1), (0, 4, 2.8, 1))


def flintback(dy, act):
    hy = dy + (1 if act else 0)                    # the head drops and the jaw opens to strike

    def plate(x, top, w, n):
        def draw(c):
            cx = 16 + x
            c.poly([(cx - w, 15 + dy), (cx - w * .9, top + 3 + dy), (cx - w * .3, top + dy),
                    (cx + n * .5, top + 1.5 + dy), (cx + w * .5, top + .5 + dy), (cx + w, top + 4 + dy),
                    (cx + w, 15 + dy)], FLINT, bias=.1)
        return draw

    def legs(c):
        for s in (-1, 1):
            c.poly([(16 + s * 7, 17 + dy), (16 + s * 13, 16.5 + dy), (16 + s * 14.5, 22 + dy),
                    (16 + s * 13.5, 28), (16 + s * 10, 28), (16 + s * 10, 22 + dy)], HIDE, bias=-.1)

    def body(c):
        c.ellipse(16, 17.5 + dy, 10, 4.5, HIDE, bias=0)

    def head(c):
        c.poly([(10, 21 + hy), (12, 17.5 + hy), (20, 17.5 + hy), (22, 21 + hy), (20.5, 25.5 + hy),
                (11.5, 25.5 + hy)], FACE, bias=.15)

    c = layered(W, H, [plate(*p) for p in PLATES] + [legs, body, head])
    g = c.g
    for x, top, w, n in PLATES:                    # a pale facet on each flint plate
        cx, ty = int(16 + x - w * .3), int(top) + 2 + dy
        for j in range(3):
            if g[ty + j][cx + j // 2] not in '.K':
                g[ty + j][cx + j // 2] = '5'
    stamp(g, 11, 18 + hy, ['UU...', 'KKKU', '.KoK'])     # ember eyes deep under a heavy brow
    stamp(g, 17, 18 + hy, ['...UU', '.UKKK', '.KoK.'])
    stamp(g, 14, 22 + hy, ['K..K'])                # nostrils
    if act:
        stamp(g, 12, 24 + hy, ['KKKKKKKK', 'KWrrrrWK', '.KKKKKK.'])
    else:
        stamp(g, 12, 24 + hy, ['WKKKKKKW'])
    for x in (8, 11, 21, 24):                      # scales along the flank
        if g[19 + dy][x] not in '.K':
            g[19 + dy][x] = 'u'
    for s in (-1, 1):                              # claws
        for k in range(3):
            put(g, int(16 + s * (10.5 + k * 1.3)), 28, '4')
    sparks = (((11, 6), 'L'), ((21, 6), 'O'), ((16, 2), 'L')) if not act else \
        (((11, 5), 'L'), ((21, 5), 'O'), ((10, 3), 'o'), ((22, 3), 'L'), ((5, 8), 'O'), ((27, 8), 'L'),
         ((14, 2), 'O'), ((18, 2), 'L'), ((13, 4), 'W'), ((19, 4), 'W'))
    for (x, y), k in sparks:                       # sparks struck between the plates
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

    def head(c):
        c.ellipse(16, 9 + dy, 3.6, 3.2, ['k', 's', 's', 'S'], bias=.05)

    c = layered(W, H, [tail, wings, legs, body, head])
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
    stamp(g, 13, 8 + dy, ['KKK', '.LK'])           # fierce gold eyes under a dark brow
    stamp(g, 17, 8 + dy, ['KKK', 'KL.'])
    stamp(g, 15, 10 + dy, ['YY', 'yY', '.y'] if not act else ['YY', 'rr', 'yY', '.y'])   # a hooked beak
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
