"""The Drownway and its bank: causeway lamps hung with weed, standing in the flood or on the dry road,
the north bridge under water, and the carter's cart and mule (assets/sprites/tiles/ebb.sprite)."""
from common import sprite_text
from shapes import Canvas

EBB = 'assets/sprites/tiles/ebb.sprite'


def rows(w, h, lines):
    g = [list(r.ljust(w, '.')) for r in lines]
    assert len(g) == h and all(len(r) == w for r in g), [(i, len(r)) for i, r in enumerate(g) if len(r) != w] + [len(g)]
    return g


# The lamp of the causeway: a square iron lantern on a stout post set in a stone block, its glass
# dark. LAMP is the dry one with weed up to the tide's height; the flood shows its top half.
LAMP = [
    "......mm........",
    ".....m43m.......",
    "....m4332m......",
    "...m433322m.....",
    "..mmmmmmmmmm....",
    "...m2VmmQ1m.....",
    "...m2VVmQ1m.....",
    "...m2dVmQ1m.....",
    "...m2VVmQ1m.....",
    "...mhVVmQ1m.....",
    "..mGmmmmmmmm....",
    "..mGh3222Gm.....",
    "...mGm32mGm.....",
    "....mm32mhm.....",
    ".....m32mGm.....",
    ".....mG2mm......",
    "....mGh2m.......",
    "....mG32Gm......",
    ".....mh2hGm.....",
    ".....mGhmGm.....",
    ".....m3Gmm......",
    "....mG32m.......",
    "....mGhGm.......",
    "....mGGhGm......",
    "...mmhGGhmm.....",
    "..m44GhG332m....",
    "..m43hGGh32m....",
    "..m3GG33G22m....",
    "..m2hG22222m....",
    "..mmmmmmmmmm....",
]


def mirror(g):
    return [list(reversed(r)) for r in g]


def lamp_dry(b=False):
    """b: the same post leaning a little, its lantern a pane short, the weed on the other side."""
    g = rows(16, 30, LAMP)
    if b:
        g = mirror(g)
        g = [['.'] + r[:-1] for r in g[:14]] + g[14:]
        for y in (6, 7):
            for x in range(16):
                if g[y][x] in 'Vd':
                    g[y][x] = 'm'
    return g


def lamp_drowned(b=False):
    """The top of the lamp out of the flood: the water breaks round the post, weed floats off it."""
    g = lamp_dry(b)[:18]
    g = [['.'] * 16 for _ in range(4)] + g + [['.'] * 16 for _ in range(2)]
    foot = 21
    xs = [x for x in range(16) if g[foot][x] != '.']
    lo, hi = min(xs), max(xs)
    for x in range(lo, hi + 1):
        g[foot][x] = 'a'
    for x, y, c in ((lo - 2, foot, 'D'), (lo - 1, foot, 'W'), (hi + 1, foot, 'D'), (hi + 2, foot, 'D'),
                    (lo, foot + 1, 'D'), (lo + 1, foot + 1, 'W'), (lo + 2, foot + 1, 'D'), (hi, foot + 1, 'D'),
                    (hi + 1, foot - 1, 'G'), (hi + 2, foot - 1, 'h')):
        if 0 <= x < 16:
            g[y][x] = c
    return g


# ---------- the north bridge under water: the pile heads of the rails, the boards a shadow below ----------
def bridge(kind):
    """kind: 'v' a stretch, 'pier' the one over the stone pier, 'n' and 's' the ends."""
    g = [['.'] * 16 for _ in range(16)]
    for y in range(16):                                                    # the boards, deep and broken by the water
        for x in range(3, 13):
            if y % 4 != 3 and (x + y * 3) % 5 not in (0, 3) and not (x < 5 and y % 8 > 4) and not (x > 10 and y % 8 < 2):
                g[y][x] = 'a'
    def pile(x, y, top):                                                   # a post head: lit cap, dark side, a ring of water
        for yy in range(top, y + 1):
            for xx, c in ((x, 'm'), (x + 1, 'n'), (x + 2, 'U'), (x + 3, 'm')):
                g[yy][xx] = c
        for xx, c in ((x + 1, 'q'), (x + 2, 'n')):
            g[top][xx] = c
        g[y][x + 1] = 'G'
        if y + 1 < 16:
            for xx, c in ((x - 1, 'D'), (x, 'W'), (x + 1, 'D'), (x + 2, 'D'), (x + 3, 'W')):
                if 0 <= xx < 16:
                    g[y + 1][xx] = c
    def cap(x, y):                                                         # a pier's stone cap, awash
        for yy, r in enumerate(('mmmm', 'm55m', 'm54m', 'm43m', 'm43m', 'm3Gm', 'mG2m', 'WDDW')):
            for xx, c in enumerate(r):
                g[y + yy][x + xx] = c
    if kind == 'v':
        pile(0, 6, 1)
        pile(12, 13, 9)
    elif kind == 'pier':
        cap(0, 4)
        cap(12, 4)
    elif kind == 'n':
        pile(0, 10, 4)
        pile(12, 11, 5)
    else:
        pile(0, 8, 2)
        pile(12, 7, 2)
    return g


# ---------- the carter's cart: two wheels, a load under canvas, the shafts to the east ----------
def cart():
    c = Canvas(32, 24)
    # the load: two sacks and a chest, a canvas thrown over the back of it
    c.ellipse(17.5, 9, 4.5, 4.5, ['U', 'n', 'x'], bias=.1)
    c.rows(16, 3, ['.uu.', 'nUUn'])
    c.poly([(2, 12), (2, 6), (5, 4.6), (12, 4.6), (14, 6.5), (14.4, 12)], ['z', 'x', 'w'], bias=.35)
    for x in (5, 11):                                                      # its folds and the ropes over it
        c.line(x, 5, x - .5, 11, 'U')
    c.rows(6, 8, ['z...', '.zz.', '...z'])
    c.line(2, 10, 14, 10, 'z')
    # the bed: two boards and a rail
    for y, k in ((12, 'n'), (13, 'U'), (14, 'n'), (15, 'u')):
        for x in range(1, 23):
            c.put(x, y, 'u' if x in (1, 8, 15, 22) else k)
    # the shafts, down to the mule's side
    c.line(23, 14, 31, 13, 'U')
    c.line(23, 15, 31, 14, 'u')
    c.outline('m')
    # the wheel in front
    w = Canvas(32, 24)
    w.ellipse(10, 17, 6, 6, ['u', 'U', 'n'], bias=.1)
    w.ellipse(10, 17, 4.4, 4.4, ['m'])
    for x0, y0, x1, y1 in ((10, 13, 10, 20), (6, 16.5, 13, 16.5), (7, 14, 12.5, 19.5), (7, 19.5, 12.5, 14)):
        w.line(x0, y0, x1, y1, 'n')
    w.ellipse(10, 17, 1.6, 1.6, ['2', '4'], bias=.3)
    w.outline('m')
    for y in range(24):
        for x in range(32):
            if w.g[y][x] != '.':
                c.g[y][x] = w.g[y][x]
    c.line(20, 16, 20, 22, 'u')                                            # the prop that holds it level
    c.line(21, 16, 21, 22, 'm')
    c.line(19, 17, 19, 22, 'm')
    return c.g


# ---------- the mule: facing east, a bridle, a collar, patience ----------
MULE = [
    "................m.m...",
    "...............mzmzm..",
    "...............mzmzm..",
    "...............mzmzm..",
    "..............mmzzzm..",
    ".............mumxxxxm.",
    "............mumxxKxxmm",
    "...........mumxxxxxxxm",
    "...mmmmmmmmumRxxxuxwwm",
    "..mxxxxxxxxxRRxxuuxwKm",
    ".mxxxxxxxxxxRRxm.mwwm.",
    ".mxzxxxxxxxxRRzm..mm..",
    "mumxxxxxxxxxRRzm......",
    "mumzxxxxxxxxxzzm......",
    "mumzzxxxxxxzzzm.......",
    "mumzzzwwwwzzzzm.......",
    ".mmzxmmmmmmxzzm.......",
    "..mzxm...mzxzxm.......",
    "..mzxm...mzxzxm.......",
    "..mzxm...mzxzxm.......",
    "..muum...muumum.......",
    "..mmmm...mmmmmm.......",
]


# her neck and head asleep, from the collar on: laid over the body at (11, 7)
ASLEEP = [
    ".mm...m.m..",
    "mRummmzmzm.",
    "xRRuumzmzm.",
    "xRRxxumzzm.",
    "xRRxxxxxxxm",
    "xRRzxxmmxxm",
    "xzzzmxxuxxm",
    "zzzm.mxuwwm",
    "zzzm..mwwKm",
    "zzzm...mmm.",
]


def mule(ear=False, tail=False, asleep=0):
    g = rows(22, 22, MULE)
    if ear:                                                                # an ear turned back
        for y, r in enumerate(("..............mm..m...", ".............mzzmmzm..", "..............mzzmzm..", "...............mzmzm..")):
            g[y] = list(r)
    if tail:                                                               # the tail swung out
        for y in range(12, 16):
            g[y][0] = '.'
            g[y][1] = 'm' if y == 12 else g[y][1]
        for x, y, c in ((0, 11, 'm'), (0, 12, 'u'), (1, 12, 'u'), (0, 13, 'm'), (1, 13, 'm')):
            g[y][x] = c
    if asleep:                                                             # head low, eyes shut, standing as mules sleep
        g = [['.'] * 22 for _ in range(8)] + g[8:]
        for y in range(8, 14):
            for x in range(12, 22):
                g[y][x] = '.'
        for y, r in enumerate(ASLEEP):
            for x, k in enumerate(r):
                if k != '.':
                    g[7 + y + (asleep - 1 if x > 4 else 0)][11 + x] = k
    return g


def halves(g):
    return [r[:16] for r in g], [r[16:] for r in g]


def sprites():
    l, r = halves(cart())
    return [
        (EBB, sprite_text('causeway_lamp_a', 16, 30, [('base', lamp_dry())],
                          'Lamps of the Drownway on the dry road, dark, hung with weed as high as the sea stood\n'
                          '(tools/art/ebb.py); b leans, a pane gone.')),
        (EBB, sprite_text('causeway_lamp_b', 16, 30, [('base', lamp_dry(True))])),
        (EBB, sprite_text('causeway_lamp_drowned_a', 16, 24, [('base', lamp_drowned())],
                          'The same lamps with the sea halfway up them, for the flooded road.')),
        (EBB, sprite_text('causeway_lamp_drowned_b', 16, 24, [('base', lamp_drowned(True))])),
        (EBB, sprite_text('bridge_drowned_v', 16, 16, [('base', bridge('v'))],
                          'The long bridge under water, north-south: the pile heads out, the boards a shadow below.')),
        (EBB, sprite_text('bridge_drowned_pier_v', 16, 16, [('base', bridge('pier'))], 'Over the stone pier: its caps awash.')),
        (EBB, sprite_text('bridge_drowned_n', 16, 16, [('base', bridge('n'))], 'Its north end.')),
        (EBB, sprite_text('bridge_drowned_s', 16, 16, [('base', bridge('s'))], 'Its south end.')),
        (EBB, sprite_text('ow_cart_l', 16, 24, [('base', l)], 'A two-wheeled cart, its load under canvas, two cells wide: the back half.')),
        (EBB, sprite_text('ow_cart_r', 16, 24, [('base', r)], 'The front half, its shafts to the east, where the mule stands.')),
        (EBB, sprite_text('mule', 22, 22, [('f0', mule()), ('f1', mule(ear=True)), ('f2', mule(tail=True)),
                                           ('n0', mule(asleep=1)), ('n1', mule(asleep=2))],
                          'A mule in a red collar: f0 still, f1 an ear turned back, f2 her tail; n0 n1 asleep on her feet.')),
    ]
