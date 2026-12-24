"""The common foes of the shell grotto, drawn from code at 32x32 like the other monsters: nessalt and
shellvoid. Each has idle_0, idle_1 (a one-pixel breath) and act, keeps its top two rows empty, and is
written whole into assets/sprites/monsters/foes.sprite."""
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


# ---------- Nessalt: a little heap of salt in the shape of a person, with no face ----------
SALT = ['3', '4', '5', 'W']


CUBE = ['.KKK.', 'KWWWK', 'K554K', 'K554K', '.KKK.']     # salt grows in cubes


def nessalt(dy, act):
    """One mass, with no ink between the limbs: the shape of a person poured out of salt."""
    def figure(c):
        c.poly([(2.5, 30), (6, 27.5), (9.5, 25), (12, 20), (20, 20), (22.5, 25), (26.5, 28), (29.5, 30)], SALT, bias=.1)
        c.poly([(9, 17 + dy), (12, 14 + dy), (20, 14 + dy), (23, 17 + dy), (22, 24), (10, 24)], SALT, bias=.1)
        if act:                                    # both arms thrown up, crumbling at the ends
            taper(c, [(11, 17), (6.5, 15), (4, 9.5)], 4.4, SALT, 3)
            taper(c, [(21, 17), (25.5, 15), (28, 9.5)], 4.4, SALT, 3)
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
    for x, y in ((20, 13), (8, 25), (18, 26)):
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
    ('nessalt', nessalt, 'nessalt: a little heap of salt in the shape of a person, with no face.'),
    ('shellvoid', shellvoid, 'shellvoid: a shell that walks on the points of its own lip, empty inside.'),
]


def sprites():
    text = '# The common foes of the shell grotto, drawn by tools/art/foes.py. 32x32, idle_0 idle_1 act.\n\n'
    return [(FOES, text + '\n'.join(sprite_text(name, W, H, three(draw), note) for name, draw, note in FORMS))]
