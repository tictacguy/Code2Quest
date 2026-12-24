"""The common foes of the first chapter, drawn from code at 32x32 like the other monsters: three of
the fields round Thornwick (squawklepto, boingoar, baambino) and two of the shell grotto (nessalt,
shellvoid). Each has idle_0, idle_1 (a one-pixel breath) and act, keeps its top two rows empty, and
is written whole into assets/sprites/monsters/foes.sprite."""
from common import sprite_text
from monsters import three
from rare import put, stamp, taper
from shapes import layered

WHOLE_FILES = True
FOES = 'assets/sprites/monsters/foes.sprite'
W = H = 32


def dab(g, x, y, k, ok='.K'):
    """Colour a pixel of the figure, never the empty ground nor the ink."""
    x, y = int(round(x)), int(round(y))
    if 0 <= y < H and 0 <= x < W and g[y][x] not in ok:
        g[y][x] = k


# ---------- Squawklepto: a gull with a burglar's mask and somebody's coin in its beak ----------
GULL = ['3', '4', '5', 'W']
MANTLE = ['1', '2', '3', '4']
WEB = ['y', 'Y', 'O']


def squawklepto(dy, act, red=False):
    cloth = ['r', 'R', 'R', 'o'] if red else ['K', '1', '1', '2']

    def feet(c):
        for s in (-1, 1):
            x = 16 + s * 3.5
            c.poly([(x - .8, 25 + dy), (x + .8, 25 + dy), (x + .8, 28), (x - .8, 28)], WEB)
            c.poly([(x - .8, 27.5), (x + .8, 27.5), (x + 2.8, 30), (x - 2.8, 30)], WEB, bias=.2)

    def tail(c):
        c.poly([(20, 21 + dy), (27, 25 + dy), (25, 27 + dy), (18, 25 + dy)], ['K', '1', '2', '3'])

    def wings(c):
        for s in (-1, 1):
            if act:                                # flung wide: a grab and a squawk
                c.poly([(16 + s * 4, 14), (16 + s * 9, 7), (16 + s * 15, 3.5), (16 + s * 15.5, 8),
                        (16 + s * 14.5, 13), (16 + s * 11, 18), (16 + s * 6, 21)], MANTLE, bias=.2)
            else:                                  # held off the body, like hands on hips
                c.poly([(16 + s * 5, 14 + dy), (16 + s * 10, 15 + dy), (16 + s * 13, 20 + dy),
                        (16 + s * 11, 25 + dy), (16 + s * 8, 23 + dy), (16 + s * 5.5, 23 + dy)], MANTLE, bias=.1)

    def body(c):
        c.ellipse(16, 20 + dy, 7, 7, GULL, bias=.2)

    def head(c):
        c.ellipse(16, 10.5 + dy, 6.3, 5.8, GULL, bias=.3)

    def knot(c):                                   # the tails of the mask, tied behind
        c.poly([(21, 8 + dy), (26, 5 + dy), (27, 7.5 + dy), (22, 10 + dy)], cloth)
        c.poly([(21, 9 + dy), (26.5, 10 + dy), (25, 12.5 + dy), (21, 11 + dy)], cloth, bias=-.3)

    c = layered(W, H, [tail, feet, wings, body] + [knot, head])
    g = c.g
    for s in (-1, 1):                              # black wing tips with a white spot
        for y in range(H):
            for x in range(W):
                far = (x + .5 - 16) * s
                if g[y][x] in '1234' and ((act and far > 11.5) or (not act and far > 8 and y > 21 + dy)):
                    g[y][x] = '1'
        put(g, 16 + s * (13 if act else 10) - (s < 0), (8 if act else 23 + dy), 'W')
    y = 8 + dy                                     # the mask, with two eye holes
    rows = (('RRRRRRRRRRRR', 'RKKKRRRRKKKR', 'RKWWKRRKWWKR', 'rRWKRrrRKWRr') if red else
            ('111111111111', '1KKK1111KKK1', 'KWWWK11KWWWK', '1KWKKKKKKWK1'))
    for j, r in enumerate(rows):
        for i, k in enumerate(r):
            dab(g, 10 + i, y + j, k)
    if not red:                                    # it dips over the cheeks like a domino mask
        for x in (11, 12, 19, 20):
            dab(g, x, y + 4, '1')
    if act:
        stamp(g, 12, 12, ['..KKKKK.', '.KLYYYYK', 'KLYYYYYK', 'KYYrrrrK', '.KrrorrK', '.KYYYYK.', '..KooK..', '...KK...'])
    else:
        stamp(g, 12, 12 + dy, ['..KKKKK.', '.KLLYYYK', 'KLYYYYyK', 'KYYYoyK.', '.KyyoK..', '..KKK...'])
        stamp(g, 10, 17 + dy, ['.KKK.', 'KLLYK', 'KLyYK', 'KYYyK', '.KKK.'])      # the coin
    for x, yy in ((13, 21), (18, 22), (15, 24), (19, 19)):
        dab(g, x, yy + dy, '4')
    stamp(g, 15, 3 + dy, ['K.K', '5KW'])           # a tuft
    if act:
        for x, yy in ((4, 22), (26, 21), (8, 27), (24, 27)):       # coins that were yours
            stamp(g, x, yy, ['.KK.', 'KLYK', 'KYyK', '.KK.'])
    return c


# ---------- Boingoar: a boar as round as a ball, striped like a piglet, that fights by bouncing ----------
BOAR = ['U', 'n', 'n', 'S']
SNOUT = ['k', 's', 'S', 'S']


def boingoar(dy, act):
    cy, rx, ry = (13.5, 11, 10.5) if act else (17.5 + dy * .5, 12 + dy * .6, 11 - dy * .5)

    def legs(c):
        for s in (-1, 1):
            if act:                                # tucked under in the air
                c.poly([(16 + s * 3, 22), (16 + s * 7, 21), (16 + s * 7.5, 24.5), (16 + s * 4.5, 25)],
                       ['K', 'u', 'U', 'U'])
            else:
                c.poly([(16 + s * 4, 25), (16 + s * 8, 25), (16 + s * 8, 30), (16 + s * 4.5, 30)],
                       ['K', 'u', 'U', 'U'])

    def ears(c):
        for s in (-1, 1):
            c.poly([(16 + s * 5, cy - ry + 3.5), (16 + s * 10.5, cy - ry - .5), (16 + s * 10.5, cy - ry + 6)],
                   BOAR, bias=.2 if s < 0 else -.1)

    def tail(c):
        c.line(16 + rx - 1, cy + 3, 16 + rx + 1.5, cy + 1, 'U')
        c.line(16 + rx + 1.5, cy + 1, 16 + rx + 1, cy - 1, 'U')

    def ball(c):
        c.ellipse(16, cy, rx, ry, BOAR, bias=.1)

    def snout(c):
        c.ellipse(16, cy + 2.3, 4.6, 3.1, SNOUT, bias=.1)

    c = layered(W, H, [tail, legs, ears, ball, snout])
    g = c.g
    top = cy - ry
    for s in (-1, 1):                              # a piglet's stripes, curving down the flanks
        for off, y0, y1 in ((.6, -5, 6), (.83, -2, 5)):
            for yy in range(y0, y1):
                x = s * rx * off * (1 - (yy / ry) ** 2) ** .5 * (1.16 if off < .7 else 1.05)
                if yy < -3 or yy > 0 or off > .7:
                    dab(g, int(16 + x) - (s > 0), int(cy) + yy, 'u' if s > 0 else 'U')
    for x, h in ((13, 0), (14, 1), (15, 2), (16, 1), (17, 2), (18, 0)):      # a short mane
        for k in range(h + 2):
            put(g, x, int(top + 1.5) - k, 'K' if k == h + 1 else ('u' if x % 2 else 'U'))
    e = int(cy - 5)
    if act:
        stamp(g, 9, e, ['KK..', '.KKK', 'KWWK', '.KK.'])            # eyes squeezed for the blow
        stamp(g, 19, e, ['..KK', 'KKK.', 'KWWK', '.KK.'])
    else:
        stamp(g, 9, e, ['KK..', '.KKK', '.WKK', '.WKK'])
        stamp(g, 19, e, ['..KK', 'KKK.', 'KKW.', 'KKW.'])
    n = int(cy + 1.5)
    stamp(g, 14, n, ['K..K', 'K..K'])
    for s, x in ((-1, 9), (1, 21)):                # tusks curling up from the corners of the mouth
        stamp(g, x, n + 1, ['W..', 'WW.', '.5W'] if s < 0 else ['..W', '.W5', 'W5.'])
    if act:
        stamp(g, 13, n + 3, ['KrrrrK', '.KKKK.'])
        for x, y, k in ((5, 28, '4'), (8, 29, '5'), (11, 30, '4'), (20, 30, '5'), (23, 29, '4'), (26, 28, '5'),
                        (3, 26, '3'), (28, 26, '3')):               # the dust of the bounce
            put(g, x, y, k)
            put(g, x + 1, y, k)
        for x in (12, 15, 18):                      # the lines of the leap
            for y in (26, 27):
                put(g, x, y + (x == 15), 'W')
    return c


# ---------- Baambino: a lamb with a club bigger than itself ----------
WOOL = ['4', '5', 'W', 'W']
FACE = ['K', '1', '2', '3']
CLUB = ['u', 'U', 'n', 'n']


def baambino(dy, act):
    X = 23 if act else 12.5
    up = 0 if act else -2                          # the head, high enough to show in the turn order                        # it leans away from the blow it strikes

    def legs(c):
        for s in (-1, 1):
            c.poly([(X + s * 3.2 - 1.4, 25 + dy), (X + s * 3.2 + 1.4, 25 + dy), (X + s * 3.2 + 1.4, 30),
                    (X + s * 3.2 - 1.4, 30)], FACE)

    def club(c):
        if act:                                    # brought down on the ground in front
            c.poly([(21, 22.5), (21, 19.5), (15, 19.5), (9.5, 16), (5, 16), (1.5, 19.5), (1.5, 24.5), (4.5, 28.7), (8.5, 28.7),
                    (14, 23.5)], CLUB, bias=.15)
        else:                                      # upright on its shoulder, taller than the lamb
            c.poly([(16.5, 27 + dy), (19, 28 + dy), (26, 20.5 + dy), (31, 12.5 + dy), (31, 7.5 + dy), (28.5, 4.5 + dy),
                    (24, 4.5 + dy), (20.5, 7.5 + dy), (20, 15 + dy)], CLUB, bias=.15)

    def body(c):
        for x, y, r in ((-4.5, 21, 3.6), (4.5, 21, 3.6), (-3.5, 24.5, 3), (3.5, 24.5, 3), (0, 25, 3.4), (0, 20.5, 4.4)):
            c.ellipse(X + x, y + dy, r, r, WOOL, bias=.15)

    def ears(c):
        for s in (-1, 1):
            c.poly([(X + s * 3.5, 14.5 + dy + up), (X + s * (7.5 if act else 8.5), 14.5 + dy + up - (2 if act else -1)),
                    (X + s * 8, 17 + dy + up - (1 if act else -1)), (X + s * 3.5, 17.5 + dy + up)], ['1', '2', '3', '3'])

    def face(c):
        c.ellipse(X, 16.5 + dy + up, 4.6, 4.8, FACE, bias=.35)

    def cap(c):
        for x, y, r in ((-3, 12.2, 2.5), (3, 12.2, 2.5), (0, 11, 3)):
            c.ellipse(X + x, y + dy + up, r, r, WOOL, bias=.2)

    def hoof(c):                                   # it holds on for dear life
        if act:
            c.ellipse(19.5, 21.5, 2, 1.8, FACE, bias=.2)
        else:
            c.ellipse(18.5, 24 + dy, 2, 1.8, FACE, bias=.2)

    c = layered(W, H, [legs, body, club, ears, face, cap, hoof] if act else [legs, club, body, ears, face, cap, hoof])
    g = c.g
    knots = ((5, 19), (9, 21), (5, 24), (13, 21)) if act else ((25, 7), (28, 11), (23, 11), (26, 15), (23, 19))
    for x, y in knots:                             # knots in the wood
        for i, k in enumerate(('u', 'u')):
            dab(g, x + i, y + dy, k)
        dab(g, x, y + 1 + dy, 'u')
    x, y = int(X), 15 + dy + up
    stamp(g, x - 3, y, ['KK...KK', 'WWK.KWW', '.WK.KW.'] if act else ['KK...KK', 'WWK.KWW', 'WWK.KWW'])
    stamp(g, x - 1, y + 4, ['sSs', 'rrr'] if act else ['sSs', '.k.'])
    for x, yy in ((-5, 22), (-1, 23), (4, 22), (-3, 25), (2, 26)):        # curls
        for i in (0, 1):
            if g[yy + dy][int(X + x + i)] in '5W':
                dab(g, int(X + x + i), yy + dy, '4')
    if act:                                        # the ground jumps
        for x, y, k in ((0, 28, 'W'), (1, 30, '5'), (4, 30, 'W'), (8, 30, 'W'), (11, 29, '5'), (13, 30, '4'),
                        (0, 14, '5'), (3, 13, 'W')):
            if g[y][x] == '.':
                g[y][x] = k
    return c


# ---------- Nessalt: a little heap of salt in the shape of a person, with no face ----------
SALT = ['3', '4', '5', 'W']


CUBE = ['.KKK.', 'KWWWK', 'K554K', 'K554K', '.KKK.']     # salt grows in cubes


def nessalt(dy, act, person=False):
    """One mass, with no ink between the limbs: the shape of a person poured out of salt."""
    def figure(c):
        c.poly([(2.5, 30), (6, 27.5), (9.5, 25), (12, 20), (20, 20), (22.5, 25), (26.5, 28), (29.5, 30)] if not person else
               [(10, 22), (22, 22), (23.5, 30), (17, 30), (16, 26.5), (15, 30), (8.5, 30)], SALT, bias=.1)
        c.poly([(9, 17 + dy), (12, 14 + dy), (20, 14 + dy), (23, 17 + dy), (22, 24), (10, 24)], SALT, bias=.1)
        if act:                                    # both arms thrown up, crumbling at the ends
            taper(c, [(11, 17), (6.5, 15), (4, 9.5)], 4.4, SALT, 3)
            taper(c, [(21, 17), (25.5, 15), (28, 9.5)], 4.4, SALT, 3)
        elif person:
            taper(c, [(10.5, 17 + dy), (8, 20.5 + dy), (8, 25 + dy)], 4, SALT, 3)
            taper(c, [(21.5, 17 + dy), (24, 20.5 + dy), (24, 25 + dy)], 4, SALT, 3)
        else:                                      # hanging, already running into the heap
            taper(c, [(10.5, 17 + dy), (7.5, 21 + dy), (6, 27)], 4, SALT, 4)
            taper(c, [(21.5, 17 + dy), (24.5, 21 + dy), (26, 27)], 4, SALT, 4)
        c.ellipse(16, 9.5 + dy, 4.6, 5.2, SALT, bias=.1)
        c.poly([(13.5, 13 + dy), (18.5, 13 + dy), (19, 16 + dy), (13, 16 + dy)], SALT, bias=-.1)

    c = layered(W, H, [figure])
    g = c.g
    for x in range(13, 20):                        # the shadow of the chin, and of the arms on the sides
        dab(g, x, 14 + dy, '3')
    darker = {'W': '5', '5': '4', '4': '3'}
    for y in range(3, 30):                         # the grain of the salt, still while it breathes
        for x in range(W):
            yy = y + (dy if y < 24 else 0)
            if (x * 7 + y * 13 + x * y * 3) % 11 < 2 and g[yy][x] in darker:
                g[yy][x] = darker[g[yy][x]]
    if not act:
        for k in range(6):
            dab(g, 10.5 - k * .15, 18 + k + dy, '3')
            dab(g, 21.5 + k * .15, 18 + k + dy, '2')
    for n, (x, y) in enumerate(((13, 18), (18, 20), (15, 22), (12, 26), (19, 26), (16, 28), (9, 28), (23, 28), (17, 17))):           # the grain
        yy = y + (dy if y < 24 else 0)
        dab(g, x, yy, 'W' if n % 3 == 0 else '4')
        dab(g, x + 1, yy + 1, '3' if n % 2 else '4')
    cubes = ((20, 13), (8, 25), (18, 26)) if not person else ((20, 13), (19, 23))
    for x, y in cubes:
        stamp(g, x, y + (dy if y < 24 else 0), CUBE)
    for x, y in ((1, 30), (30, 30), (4, 28 + dy), (28, 27 + dy)):
        if g[y][x] == '.':
            g[y][x] = '5'
    if act:
        for x, y, k in ((2, 5, 'W'), (5, 5, '5'), (1, 8, '5'), (30, 5, 'W'), (27, 5, '5'), (31, 8, '5'), (4, 3, '4'),
                        (28, 3, '4'), (1, 13, '4'), (31, 13, '4'), (6, 20, '5'), (25, 20, '5'), (3, 24, 'W'),
                        (28, 23, 'W')):
            if g[y][x] == '.':
                put(g, x, y, k)
    return c


# ---------- Shellvoid: a shell that walks on its own; there is nobody inside ----------
SHELL = ['y', 'n', 'S', 'W']


def shellvoid(dy, act):
    up = -1 if act else dy + 1

    def points(c):                                 # it walks on the points of its own lip
        for x, x1, y1 in ((8, 5, 30), (13.5, 12.5, 30.5), (19.5, 20.5, 30.5), (24, 27, 30)):
            taper(c, [(x, 21 + up), (x1, y1)], 5, ['u', 'y', 'n', 'S'], 1.2)

    def knobs(c):                                  # the horns of an old shell, blunt and heavy
        for x, y, x1, y1, ramp in ((26, 17, 30, 15.5, SHELL), (25.5, 21, 29.5, 22, SHELL),
                                   (10, 11, 6.5, 7, ['n', 'S', 'S', 'W']), (5, 15, 1.8, 11, ['n', 'S', 'S', 'W'])):
            taper(c, [(x, y + up), (x1, y1 + up)], 5, ramp, 1.4)

    def tip(c):
        c.poly([(21.5, 7 + up), (26, 3.5 + up), (27.5, 4.5 + up), (26, 10 + up)], SHELL, bias=.1)

    def turn(c):
        c.ellipse(22, 9 + up, 4.6, 3.8, SHELL, bias=.1)

    def crown(c):
        c.ellipse(19, 12.5 + up, 7.8, 5.4, SHELL, bias=.1)

    def whorl(c):
        c.ellipse(15.5, 17.5 + up, 11.7, 8, SHELL, bias=.05)

    def lip(c):
        c.ellipse(12.5, 17.5 + up, 8.2, 6 + (1 if act else 0), ['k', 's', 'S', 'W'], bias=.15)

    c = layered(W, H, [points, knobs, tip, turn, crown, whorl, lip])
    g = c.g
    for y0, x0, x1 in ((8, 19, 26), (11, 16, 27)):       # a dark band along each turn
        for x in range(x0, x1):
            if x % 5 in (0, 1):
                dab(g, x, y0 + up + (1 if x > (x0 + x1) / 2 else 0), 'U' if x > 20 else 'k')
    for k in range(6):                             # growth lines on the last turn
        dab(g, 22.5 + k * .1, 14 + k + up, 'U')
        dab(g, 25 - k * .1, 15 + k + up, 'U')
    ry = 5.2 if act else 4.2
    for y in range(H):                             # the opening: nothing at all
        for x in range(W):
            d = ((x + .5 - 12.5) / 6.2) ** 2 + ((y + .5 - 17.5 - up) / ry) ** 2
            if d <= 1:
                g[y][x] = 'K' if d < .7 else ('p' if y < 17 + up else 'k')
    return c


FORMS = [
    ('squawklepto', squawklepto, "squawklepto: a gull with a burglar's mask and a coin in its beak."),
    ('boingoar', boingoar, 'boingoar: a boar as round as a ball, striped like a piglet; it fights by bouncing.'),
    ('baambino', baambino, 'baambino: a lamb with a club bigger than itself.'),
    ('nessalt', nessalt, 'nessalt: a little heap of salt in the shape of a person, with no face.'),
    ('shellvoid', shellvoid, 'shellvoid: a shell that walks on the points of its own lip, empty inside.'),
]


def sprites():
    text = '# The common foes of the first chapter, drawn by tools/art/foes.py. 32x32, idle_0 idle_1 act.\n\n'
    return [(FOES, text + '\n'.join(sprite_text(name, W, H, three(draw), note) for name, draw, note in FORMS))]
