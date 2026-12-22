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
# Facing the party: the head thrust forward and a little turned, the mossy back behind it,
# shoulders wider than the haunches, the forelegs splayed and planted, one a step ahead.
PEAT = ['K', 'u', 'U', 'k']
ROOT = ['u', 'U', 'U', 'n']


def peat_hound(dy, act):
    hy = dy + (1 if act else 0)                    # the head drops and lunges to bite

    def back(c):                                   # the haunches and the back, going away
        c.ellipse(17.5, 14.5 + dy, 6.5, 4, PEAT, bias=.2)
        for s in (-1, 1):                          # hind feet, behind and apart
            c.poly([(17.5 + s * 5, 15 + dy), (17.5 + s * 8.5, 15 + dy), (17.5 + s * 9, 20 + dy),
                    (17.5 + s * 6, 20 + dy)], ['K', 'u', 'u', 'U'], bias=-.2)

    def shoulders(c):
        c.ellipse(16, 18 + dy, 10, 5, PEAT, bias=.1)

    def legs(c):                                   # the left foreleg a step ahead
        c.poly([(7, 19 + dy), (12, 19 + dy), (11.5, 30), (6, 30)], PEAT, bias=.05)
        c.poly([(20, 19 + dy), (25, 19 + dy), (26, 28), (21, 28)], PEAT, bias=-.1)

    def roots(c):                                  # roots grown over the shoulders, close to the body
        taper(c, [(12, 13 + dy), (9.5, 16 + dy), (9, 19 + dy), (10, 23 + dy)], 1.3, ROOT, 1.0)
        taper(c, [(21.5, 13 + dy), (23, 16 + dy), (22.5, 19.5 + dy)], 1.1, ROOT, 1.0)

    def ears(c):
        c.poly([(9.5, 16 + hy), (8.5, 8 + hy), (13.5, 13.5 + hy)], ['U', 'k', 'k', 's'], bias=.1)
        c.poly([(16, 13.5 + hy), (20.5, 8.5 + hy), (20, 16 + hy)], ['U', 'k', 'k', 's'], bias=-.1)

    def head(c):
        c.ellipse(14.5, 17.5 + hy, 5, 4, ['u', 'U', 'U', 'k'], bias=.15)
        c.ellipse(13.5, 22 + hy, 3, 3 + (1 if act else 0), ['U', 'k', 'k', 's'], bias=.25)

    c = layered(W, H, [back, shoulders, legs, roots, ears, head])
    g = c.g
    for x, k in ((14, 'G'), (15, 'h'), (17, 'G'), (18, 'h'), (19, 'G'), (21, 'G')):    # moss on the back
        for y in range(5, 16):
            if g[y + dy][x] not in '.K':
                g[y + dy][x] = k
                break
    stamp(g, 10, 16 + hy, ['KKK', 'KHh'])          # green eyes under a heavy brow, the head turned
    stamp(g, 15, 16 + hy, ['KK', 'Hh'])
    stamp(g, 9, 11 + hy, ['.r', '.r', 'rr'])       # inside the near ear
    stamp(g, 12, 21 + hy, ['KKK', '.K.'])          # the nose
    if act:
        stamp(g, 11, 23 + hy, ['WrrrW', 'KrrrK', '.WKW.'])
    else:
        stamp(g, 11, 24 + hy, ['KKKKK'])
    for x, y in ((13, 26 + hy), (13, 27 + hy), (17, 25 + dy), (27, 29)):           # it drips
        if 0 <= y < H and g[y][x] == '.':
            g[y][x] = 'c' if y % 2 else 'C'
    for x, y in ((12, 15 + hy), (8, 17 + dy), (20, 10 + dy)):                       # a wet sheen
        if g[y][x] not in '.K':
            g[y][x] = '3'
    for x in (6, 8, 10, 21, 23, 25):               # claws
        put(g, x, 30 if x < 16 else 28, '4')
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
# Facing the party, low to the ground: a wide flat head thrust forward and a little turned, the
# back running away behind it with a ragged crest of knapped flint down the spine (the near
# plates big, the far ones small and higher up), legs splayed with the elbows out, one foreleg
# a step ahead, the tail swinging out behind.
HIDE = ['u', 'U', 'y', 'Y']
FACE = ['y', 'Y', 'Y', 'L']
FLINT = ['1', '2', '3', '4']
# (x, top, base, half width), far to near: staggered off the spine like a knapped edge
PLATES = ((17.5, 4, 8.5, 1.2), (14.5, 5.5, 10.5, 1.5), (18.5, 7, 12.5, 1.8), (14, 9, 15, 2.1),
          (18.5, 10.5, 17, 2.3))


def flintback(dy, act):
    hy = dy + (1 if act else 0)                    # the head dips and the jaw opens to strike

    def tail(c):
        taper(c, [(20, 11 + dy), (25, 10 + dy), (29, 12 + dy), (30.5, 16 + dy)], 2.4, HIDE, 1.0)

    def hind(c):                                   # the hind legs, splayed out behind
        for s in (-1, 1):
            c.poly([(16 + s * 4, 12 + dy), (16 + s * 9.5, 13.5 + dy), (16 + s * 10, 17 + dy),
                    (16 + s * 6, 16 + dy)], ['K', 'u', 'U', 'y'], bias=-.2)

    def back(c):                                   # hips narrower than the shoulders
        c.ellipse(16.5, 12.5 + dy, 6, 4.5, HIDE, bias=.2)

    def shoulders(c):
        c.ellipse(16, 18.5 + dy, 10, 4.5, HIDE, bias=.1)

    def plate(x, top, base, w):
        def draw(c):
            c.poly([(x - w, base + dy), (x - w * .8, top + 2 + dy), (x - .2, top + dy), (x + w * .4, top + 1.2 + dy),
                    (x + w, top + 3 + dy), (x + w * .9, base + dy)], FLINT, bias=.15)
        return draw

    def legs(c):                                   # elbows out; the left foreleg a step ahead
        c.poly([(9, 18 + dy), (5, 19 + dy), (2.5, 23 + dy), (4, 29.5), (9, 29.5), (7.5, 24 + dy),
                (10, 22 + dy)], HIDE, bias=.05)
        c.poly([(23, 18 + dy), (27, 18.5 + dy), (29.5, 22 + dy), (28.5, 27.5), (24, 27.5), (25, 23 + dy),
                (22.5, 21.5 + dy)], HIDE, bias=-.15)

    def head(c):                                   # wide and flat, turned a little to the left
        c.poly([(9.5, 20 + hy), (12, 17 + hy), (18.5, 17 + hy), (21, 19.5 + hy), (19.5, 23.5 + hy),
                (15, 25.5 + hy), (10.5, 24 + hy)], FACE, bias=.2)
        if act:
            c.poly([(11, 24 + hy), (19, 23.5 + hy), (17.5, 27 + hy), (13, 27.5 + hy)], HIDE, bias=0)

    c = layered(W, H, [tail, hind, back] + [plate(*p) for p in PLATES[:3]] + [shoulders] +
                [plate(*p) for p in PLATES[3:]] + [legs, head])
    g = c.g
    for x, top, base, w in PLATES:                 # a pale facet on each flint plate
        for j in range(max(1, int(base - top) - 3)):
            xx, yy = int(x - w * .4), int(top) + 2 + j + dy
            if g[yy][xx] not in '.K':
                g[yy][xx] = '5'
    stamp(g, 10, 18 + hy, ['UUU', 'KKKU', '.KoK'])     # ember eyes deep under heavy brows
    stamp(g, 16, 18 + hy, ['..UU', '.UKKK', '.KoK.'])
    stamp(g, 13, 22 + hy, ['K.K'])                     # nostrils
    if act:
        stamp(g, 12, 24 + hy, ['WKWKWKW', 'rrrrrrK', '.WKWKW.'])
    else:
        stamp(g, 11, 24 + hy, ['WKKKKKKW'])
    for x in (3, 5, 7, 24, 26, 28):                    # claws
        put(g, x, 29 if x < 16 else 27, '4')
    for x, y in ((5, 21), (27, 20), (13, 13), (19, 12)):    # scales
        if g[y + dy][x] not in '.K':
            g[y + dy][x] = 'u'
    sparks = (((14, 3), 'L'), ((20, 6), 'O'), ((12, 8), 'W')) if not act else \
        (((13, 3), 'L'), ((19, 2), 'W'), ((21, 5), 'O'), ((11, 6), 'L'), ((22, 9), 'W'), ((10, 10), 'O'),
         ((15, 2), 'o'), ((23, 7), 'L'))
    for (x, y), k in sparks:                           # sparks struck off the crest
        yy = y + (dy if not act else 0)
        if 2 <= yy < H and g[yy][x] == '.':
            g[yy][x] = k
    return c


# ---------- Cliffkite: a rust-red raptor of the cliffs with a deep forked tail ----------
RUST = ['r', 'R', 'k', 'o']
CHEST = ['R', 'k', 'k', 's']


def cliffkite(dy, act):
    """48x48: one of the strongest of the open world, so drawn a size up. The same bird as at 32,
    with the primaries split into fingers, more streaks and a bigger head drawn by hand."""
    S = 48
    lift = -2 if act else dy                       # the wings rise high and the talons reach to strike

    def p(x, y):                                   # the 32 pixel layout, a size up
        return 24 + (x - 16) * 1.5, y * 1.5 + 2

    def tail(c):
        c.poly([p(13.5, 19 + dy), p(18.5, 19 + dy), p(23, 29.5), p(20, 29), p(16, 25 + dy), p(12, 29), p(9, 29.5)],
               RUST, bias=-.05)
        for x0, x1 in ((15, 11), (17, 21)):        # the feathers of the fork
            c.line(*p(x0, 21 + dy), *p(x1, 28.5), 'r')

    def wings(c):
        for s in (-1, 1):
            pts = [(16 + s * 3, 12 + dy), (16 + s * 9, 6 + lift), (16 + s * 15, 3.5 + lift),
                   (16 + s * 15.5, 6 + lift), (16 + s * 14, 7.5 + lift), (16 + s * 15, 9.5 + lift),
                   (16 + s * 13, 10.5 + lift), (16 + s * 14, 13 + (lift + dy) / 2), (16 + s * 11.5, 13.5 + dy),
                   (16 + s * 12, 16.5 + dy), (16 + s * 8, 18.5 + dy), (16 + s * 4, 19 + dy)]
            c.poly([p(x, y) for x, y in pts], RUST, bias=.1)
            c.line(*p(16 + s * 4, 15 + dy), *p(16 + s * 12.5, 12 + (lift + dy) / 2), 'r')     # the edge of the coverts
            c.line(*p(16 + s * 5, 17.5 + dy), *p(16 + s * 11.5, 15 + dy), 'r')
            c.line(*p(16 + s * 5, 13.5 + dy), *p(16 + s * 11, 9 + lift), 'R')                # a lit leading edge

    def legs(c):
        for s in (-1, 1):
            reach = 2 if act else 0
            c.poly([p(16 + s * 1.5, 20 + dy), p(16 + s * 3.5, 20 + dy), p(16 + s * 3.5, 22.5 + dy + reach),
                    p(16 + s * 1.5, 22.5 + dy + reach)], ['y', 'Y', 'Y', 'L'], bias=.1)
            c.ellipse(*p(16 + s * 2.5, 19.5 + dy), 2.6, 2, ['r', 'R', 'k'])               # feathered thighs

    def body(c):
        c.ellipse(*p(16, 16 + dy), 6.3, 8.2, CHEST, bias=.05)

    c = layered(S, S, [tail, wings, legs, body])
    g = c.g

    def dab(x, y, k, ok='.K'):
        x, y = round(x), round(y)
        if 0 <= y < S and 0 <= x < S and g[y][x] not in ok:
            g[y][x] = k

    for s in (-1, 1):                              # the primaries split into dark fingers
        for (x0, y0), (x1, y1) in (((15.3, 5.2), (12.6, 6.4)), ((14.7, 7.9), (12.2, 8.6)), ((14.1, 10.4), (11.8, 10.9))):
            ax, ay = p(16 + s * x0, y0 + lift)
            bx, by = p(16 + s * x1, y1 + lift)
            for k in range(7):
                dab(ax + (bx - ax) * k / 6, ay + (by - ay) * k / 6, 'u')
    for x, y in ((14, 14), (17, 15), (15, 17), (18, 18), (13, 18), (16, 13), (14.5, 20), (17.5, 20.5)):
        dab(*p(x, y + dy), 'r')                    # streaks on the chest
        dab(*p(x, y + dy + .7), 'r')
    # the head, turned to the party's left: a rust crown, a dark brow over a gold eye with a glint,
    # a pale cheek, and a hooked beak, gold at the base and dark at the tip
    head = ['......KKKKKK....',
            '....KKkRkRkRKK..',
            '...KkRkkRkkRkkK.',
            '..KKKKKKKkkkkskK',
            '.KYYKKWLKKkrsSsK',
            'KYYYYKLKKkrsSSsK',
            'KYYYYYKKkrsSSSsK']
    head += (['KuYYYYYKrsSSSSkK',
              'Ku.KKYYKsSSSSkK.',
              '.K..KKKksSSSkK..',
              '.....KkssSSkK...',
              '......KKKKKK....'] if not act else
             ['KKKKKKKKrsSSSSkK',
              'KrrrrrKksSSSSkK.',
              '.KyyyKKksSSSkK..',
              '..KKK.KkssSkK...',
              '......KKKKKK....'])
    stamp(g, 15, 7 + dy, head)
    ty = round(p(0, 23 + dy + (2 if act else 0))[1])
    for s in (-1, 1):                              # talons
        stamp(g, 17 if s < 0 else 26, ty, ['4K4K4', 'K.K.K'])
    return c


FORMS = [
    ('hushmoth', hushmoth, 'hushmoth: a furry lilac moth of the night; two spots on its wings glow like lit windows.'),
    ('peat_hound', peat_hound, 'peat_hound: a low dog of wet peat with roots along its flanks and green eyes.'),
    ('strawjack', strawjack, 'strawjack: a living scarecrow with a sack for a head and a crow on its shoulder.'),
    ('flintback', flintback, 'flintback: a heavy lizard of the hills; the flint plates on its back strike sparks.'),
    ('cliffkite', cliffkite, 'cliffkite: a rust-red raptor of the cliffs with a deep forked tail. 48x48, one of the strongest.'),
]


def sprites():
    text = ('# New monsters of the Vale, drawn by tools/art/beasts.py. 32x32 (cliffkite 48x48), idle_0 idle_1 act.\n\n')
    blocks = []
    for name, draw, note in FORMS:
        frames = three(draw)
        h, w = len(frames[0][1]), len(frames[0][1][0])         # 32, or 48 for the strongest
        blocks.append(sprite_text(name, w, h, frames, note))
    return [(BEASTS, text + '\n'.join(blocks))]
