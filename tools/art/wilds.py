"""The open world's scenery, drawn from code: rune stones, glowstones, a lever, a mill sluice,
quarry stone, the scribe statue, the marsh mill, dry stone walls, reeds and sheep (tiles), and
the battle backdrops of the downs, the marsh and the pastures, by day and by night.

Rune stones and glowstones have night frames (n0, n1) for the `night` list of their `[anim]`
table in data/tiles.toml: the rune key T keeps its day colour after dark and D grows brighter,
so they shine with their own pixels and cast no pool of light. Backdrops are 64x40 and repeat
every 64 columns; each night backdrop is its day one with night keys, a sky of stars and a moon."""
import math
import random

from common import sprite_text
from shapes import Canvas, layered

WILDS = 'assets/sprites/tiles/wilds.sprite'
BACKDROPS = 'assets/sprites/ui/backdrops.sprite'


STONE = ['2', '3', '4', '5']


def finish(c, ink='m'):
    c.outline(ink)
    return c.text()


# ---------- rune stone: a rough standing stone with a carved rune; set several in a ring ----------
RUNE = ['..X..', '.XXX.', 'X.X.X', '..X..', '.X.X.', 'X...X']
RUNE_B = ['X...X', '.X.X.', '..X..', '.XXX.', '..X..', '..X..']


def rune_stone(rune, lean, night):
    c = Canvas(16, 28)
    # rough and uneven: a chipped shoulder, a slanted top, wider at the foot than at the head
    L = lean
    c.poly([(3, 25), (3.2, 17), (4.2 + L, 9), (5 + L, 5), (7.5 + L, 3), (9 + L, 4), (11 + L, 2.5),
            (12.2 + L * .5, 6), (11.8 + L * .5, 8), (12.8, 15), (13.2, 25)], STONE, bias=-.05)
    c.line(11.5 + L * .5, 6.5, 10 + L * .5, 7.5, '2')
    # a lichen patch and the grass at its foot
    c.rows(9, 20, ['.G', 'Gh', 'G.'])
    c.rows(3, 25, ['hG..........Gh', '.G..........G.'])
    for j, r in enumerate(rune):
        for i, ch in enumerate(r):
            if ch == 'X':
                x, y = 6 + i + round(lean * (1 - j / 10)), 11 + j
                if night == 0:
                    c.put(x, y, '1')
                elif night == 1:
                    c.put(x, y, 'T')
                else:
                    c.put(x, y, 'D' if (i + j) % 2 else 'T')
    if night == 2:
        c.put(8 + lean, 13, 'W')
    return c


def rune_stone_frames(rune, lean):
    return [('base', finish(rune_stone(rune, lean, 0))), ('n0', finish(rune_stone(rune, lean, 1))),
            ('n1', finish(rune_stone(rune, lean, 2)))]


# ---------- glowstones: pale pebbles in the grass that shine only at night ----------
def glowstones(night):
    c = Canvas(16, 16)
    peb = [(5, 10, 2.6, 2.0), (10.5, 12, 2.2, 1.7), (9, 7, 1.6, 1.3), (12.5, 8.5, 1.2, 1.0)]
    if night == 0:
        ramp = ['3', '4', '5', 'W']
    elif night == 1:
        ramp = ['T', 'T', 'D', 'W']
    else:
        ramp = ['T', 'D', 'D', 'W']
    for (x, y, rx, ry) in peb:
        c.ellipse(x, y, rx, ry, ramp, bias=.15)
    c.rows(2, 12, ['h', 'G'])
    c.rows(13, 13, ['h', 'G'])
    rows = finish(c, 'l' if night else 'm')
    if night == 2:
        g = [list(r) for r in rows]
        for (x, y) in ((3, 6), (14, 11), (7, 3)):
            g[y][x] = 'D'
        rows = [''.join(r) for r in g]
    return rows


def glowstones_frames():
    return [('base', glowstones(0)), ('n0', glowstones(1)), ('n1', glowstones(2))]


# ---------- lever: an iron lever on a stone block, up and down ----------
def lever(down):
    c = Canvas(16, 24)
    # the handle first, so the block covers its pivot
    if not down:
        c.line(8, 15, 4, 5, '3', w=2)
        c.ellipse(4, 5, 1.8, 1.8, ['M', 'N', 'q'], bias=.3)
    else:
        c.line(8, 15, 13, 9, '3', w=2)
        c.ellipse(13, 9, 1.8, 1.8, ['M', 'N', 'q'], bias=.3)
    c.poly([(2.5, 15), (13.5, 15), (13.5, 22), (2.5, 22)], ['2', '3', '4'], bias=0)
    c.line(3, 15, 13, 15, '5')
    c.line(5, 16, 11, 16, '1')        # the slot
    c.ellipse(8, 16.5, 1.4, 1.4, ['2', '3', '4'], bias=.4)
    c.line(3, 19, 13, 19, '2')         # a seam between the courses
    c.put(6, 20, '2')
    c.put(10, 18, '2')
    return c


# ---------- mill sluice: a wooden gate across the mill race, shut or raised ----------
def sluice(open_):
    c = Canvas(16, 16)
    # the race: water in a channel
    for y in range(16):
        for x in range(16):
            c.put(x, y, 'A' if (x + y // 3) % 5 else 'a')
    if open_:
        for (x, y0) in ((4, 9), (7, 11), (10, 9), (12, 12), (5, 13)):
            c.line(x, y0, x, y0 + 2, 'D')
            c.put(x, y0 + 3, 'W')
    # posts and the beam
    for px in (1, 13):
        c.rows(px, 0, ['nUu'] * 16)
    c.rows(1, 1, ['nnnnnnnnnnnnnnn', 'UUUUUUUUUUUUUUU', 'uuuuuuuuuuuuuuu'])
    # the gate: planks with iron straps
    gy = 4
    gh = 9 if not open_ else 3
    for j in range(gh):
        row = ''.join('u' if i in (0, 4, 8) else ('n' if j % 3 == 0 else 'U') for i in range(10))
        c.rows(4, gy + j, [row])
    c.rows(4, gy + 1, ['2222222222'])
    if not open_:
        c.rows(4, gy + gh - 2, ['2222222222'])
        c.rows(4, gy + gh, ['DDWDDDWDDD'])     # water piling at the foot of the gate
    # a wheel spindle to wind it up
    c.rows(7, 0, ['m33m'])
    return c


# ---------- quarry: a cut block with drill marks, and a heap of broken stone ----------
def quarry_block():
    c = Canvas(16, 16)
    c.poly([(2, 5), (6, 2), (14, 2), (14, 4), (10, 7), (2, 7)], None, flat='5')           # top
    c.poly([(2, 7), (10, 7), (10, 14), (2, 14)], None, flat='3')                           # front
    c.poly([(10, 7), (14, 4), (14, 11), (10, 14)], None, flat='2')                         # side
    for x in (3, 5, 7, 9):
        c.put(x, 7, '1')                                                                   # drill line
    c.line(3, 10, 8, 10, '4')
    c.put(12, 9, '1')
    return c


def quarry_rubble():
    c = Canvas(16, 16)
    for (pts, base) in (([(1, 13), (3, 9), (7, 8), (8, 13)], STONE), ([(7, 13), (9, 7), (13, 6), (15, 10), (14, 13)], STONE),
                        ([(5, 9), (7, 5), (10, 6), (9, 9)], STONE)):
        c.poly(pts, base, bias=.1)
    c.rows(2, 14, ['zz.....zXz', '.....z....'])
    c.put(12, 8, '5')
    c.put(6, 6, '5')
    return c


# ---------- scribe statue: the shrine's riddler, a hooded scribe reading on a plinth ----------
ROBE = ['2', '3', '4', '5']


def scribe_statue():
    """A robed, hooded scribe on a plinth, reading from an open book held at the chest."""
    def plinth(s):
        s.rows(1, 22, ['55555555555555', '44444444444444', '.433333333332.', '.432222222232.', '.433333333332.', '22222222222222'])

    def robe(s):
        s.poly([(5.5, 9.5), (10.5, 9.5), (13, 22), (3, 22)], ROBE, bias=.05)
        s.line(8, 12, 7.5, 21, '2')            # a fold down the front
        s.line(10.5, 14, 11.5, 21, '2')

    def head(s):
        s.poly([(4.5, 10), (5.5, 4), (8, 2), (10.5, 4), (11.5, 10)], ROBE, bias=.1)    # hood
        s.ellipse(8, 7, 2, 2.2, ['1', '2', '2'], bias=0)                              # the dark inside
        s.put(7, 7, '3')                       # closed eyes, the face bent over the book
        s.put(9, 7, '3')

    def book(s):
        s.rows(3, 12, ['.mmmmmmmmm.', 'm55545W555m', 'm5454m4545m', '.mm44m44mm.'])
        s.put(6, 13, 'T')                      # a rune on the page
        s.rows(2, 13, ['4', '4'])               # hands at the edges
        s.rows(14, 13, ['4', '4'])

    c = Canvas(16, 28)
    for part in (plinth, robe, head, book):
        p = Canvas(16, 28)
        part(p)
        p.outline('m')
        for y in range(28):
            for x in range(16):
                if p.g[y][x] != '.':
                    c.g[y][x] = p.g[y][x]
    return c


# ---------- the marsh mill: a stone and plaster mill house, its wheel turning in the race ----------
def mill():
    """An overworld landmark 28x28, like the tower: a mill house with a slate roof and a water
    wheel on its east side, dipping into the race. Set it on the shore with the water to the east."""
    def race(s):
        for y in range(23, 28):
            for x in range(15, 28):
                s.put(x, y, 'a' if y == 23 else ('A' if (x + y) % 4 else 'D'))
        s.rows(16, 24, ['.W..WW...W.', '....D....W.'])

    def body(s):
        s.poly([(2, 14), (17, 14), (17, 27), (2, 27)], None, flat='x')     # the plaster front
        s.rows(2, 14, ['wwwwwwwwwwwwwww', 'xxxxxxxxxxxxxxx'])
        for y, row in ((22, '342344323443443'), (23, '233423343234332'), (24, '444334443343443'),
                       (25, '323432234323423'), (26, '232323232323232')):
            s.rows(2, y, [row])                                            # stone footing
        s.rows(4, 17, ['uuu', 'uLu', 'uuu'])                               # a window
        s.rows(9, 19, ['nnnn', 'nUUn', 'nUUn', 'nUUn', 'nUUn', 'nUUn', 'nUUn', 'nuun'])   # the door

    def roof(s):
        # a hipped slate roof seen from the front: shingle courses, the ridge on top
        s.poly([(0.5, 15.5), (5.5, 5), (13.5, 5), (18.5, 15.5)], None, flat='V')
        for y in range(5, 16):
            for x in range(20):
                if s.get(x, y) != '.' and (y % 3 == 1 or (y % 3 == 0 and (x + y // 3) % 4 == 0)):
                    s.put(x, y, 'Q')
        s.rows(6, 4, ['QQQQQQQ'])
        s.rows(12, 1, ['222', '343', '343', '343'])                        # the chimney

    def wheel(s):
        s.ellipse(21, 18, 7, 7.5, ['u', 'U', 'n'], bias=.2)
        s.ellipse(21, 18, 5, 5.5, ['u'], bias=0)
        for a in range(0, 360, 45):
            r = math.radians(a)
            s.line(21, 18, 21 + 5 * math.cos(r), 18 + 5.5 * math.sin(r), 'n')
        s.ellipse(21, 18, 1.4, 1.4, ['2', '3'], bias=.3)                   # the hub
        for a in range(0, 360, 30):                                        # paddles on the rim
            r = math.radians(a + 15)
            s.put(21 + 7.2 * math.cos(r), 18 + 7.7 * math.sin(r), 'u')

    c = layered(28, 28, [wheel, body, roof], ink='m')
    # the race last, over the foot of the wheel, so it dips into the water
    w = Canvas(28, 28)
    race(w)
    for y in range(28):
        for x in range(28):
            if w.g[y][x] != '.' and (c.g[y][x] in ('.', 'm') or x > 17):
                c.g[y][x] = w.g[y][x]
    return c


# ---------- dry stone wall: a fence piece (post n e s w) of stacked field stone ----------
# The engine draws the rails toward each neighbouring fence piece, then the post on top. Seen
# from the front a wall is three courses of stones (rows 4-12): a cap of flat stones and two
# courses under it, laid by map pixel so neighbouring pieces meet without a seam. Running away
# from the viewer it is the top of the cap stones between two inked sides. The post has no ink
# of its own, so a run reads as one wall.
TOP, BOTTOM = 4, 12
# each course: first row, height, the x where each stone starts (the pattern repeats every 16)
COURSES = [(4, 3, (0, 6, 11)), (7, 3, (2, 7, 13)), (10, 3, (0, 4, 10))]


def front(x, y):
    """The key of a wall seen from the front at a pixel inside the tile: rounded stones with a
    lit top edge and a dark gap around each, no two courses alike."""
    for y0, h, starts in COURSES:
        if y0 <= y < y0 + h:
            cap = y0 == TOP
            s0 = max([s for s in starts if s <= x] or [starts[-1] - 16])     # the pattern wraps
            s1 = min([s for s in starts if s > x] or [starts[0] + 16])
            r = y - y0
            if x == s0:
                return '2' if cap else '1'                    # the gap between two stones
            corner = (x == s0 + 1 or x == s1 - 1) and r in (0, h - 1)
            if corner:
                return '3' if cap else '2'                    # rounded corners
            if r == 0:
                return '5' if cap else '4'
            if r == h - 1:
                return '3' if cap else '2'
            return 'j' if cap and (x * 5 + y) % 9 == 0 else ('4' if cap else '3')
    return '.'


def above(x, y):
    """The top of the cap stones, seen from above: two stones abreast, then one long one."""
    r = y % 8
    if r < 4:
        if x == 8 or r == 3:
            return '3'
        return '5' if r == 0 or x in (4, 9) else ('j' if (x + y) % 7 == 0 else '4')
    if r == 7:
        return '3'
    return '5' if r == 4 else '4'


def drystone():
    def rail(x0, x1):
        c = Canvas(16, 16)
        for y in range(TOP, BOTTOM + 1):
            for x in range(x0, x1 + 1):
                c.put(x, y, front(x, y))
        for x in range(x0, x1 + 1):
            c.put(x, TOP - 1, 'm')
            c.put(x, BOTTOM + 1, 'm')
        return c

    def run(y0, y1):
        c = Canvas(16, 16)
        for y in range(y0, y1 + 1):
            for x in range(4, 12):
                c.put(x, y, above(x, y))
            c.put(3, y, 'm')
            c.put(12, y, 'm')
        return c

    post = Canvas(16, 16)
    for y in range(TOP, BOTTOM + 1):
        for x in range(4, 12):
            post.put(x, y, front(x, y))
    return [('post', post), ('n', run(0, 7)), ('e', rail(8, 15)), ('s', run(8, 15)), ('w', rail(0, 7))]


# ---------- reeds: a ground texture of marsh grass with clumps of reeds and cattails ----------
# Like grass_tall: 16x16 variants v0 v1 that wrap, on the same greens, so a reed bed joins
# tall grass and swamp. Each clump is a fan of stems with a shadow at its foot; some carry a
# brown cattail head.
CLUMPS = {
    'v0': [(4, 9, 7, True), (12, 15, 6, False), (12, 5, 5, False)],
    'v1': [(11, 10, 7, True), (4, 3, 5, False), (3, 15, 6, True)],
}


def reed_bed(variant):
    c = Canvas(16, 16)
    for y in range(16):
        for x in range(16):
            c.put(x, y, 'g' if (x * 7 + y * 3) % 17 == 0 else 'G')
    for (fx, fy, h, cattail) in CLUMPS[variant]:
        for dx in (-2, -1, 0, 1, 2):
            c.put((fx + dx) % 16, fy % 16, 'g')                       # the foot in shadow
        for dx, dh in ((-2, -2), (0, 0), (2, -1)):
            top = h + dh
            for k in range(1, top + 1):
                x = (fx + dx + (dx * k) // 6) % 16              # stems lean out a little
                c.put(x, (fy - k) % 16, 'H' if k == top else 'h')
        if cattail:
            for k, key in ((h, 'U'), (h + 1, 'n'), (h + 2, 'n'), (h + 3, 'h')):
                c.put(fx % 16, (fy - k) % 16, key)
    return c


# ---------- sheep: a woolly ewe for the high pasture, head up and grazing ----------
WOOL = ['4', '5', 'W']


def sheep(down):
    def body(c):
        for (cx, cy, rx, ry) in ((9, 8.5, 5, 3.6), (6.5, 7.5, 2.6, 2.4), (11.5, 7.2, 2.8, 2.4), (9, 6.4, 3, 2)):
            c.ellipse(cx, cy, rx, ry, WOOL, bias=.15)
        for (x, y) in ((7, 9), (10, 10), (12, 8), (8, 7)):
            c.put(x, y, '4')                                    # curls in the fleece

    def head(c):
        hy = 10 if down else 6
        c.ellipse(3.6, hy, 2, 2.4, ['1', '2', '3'], bias=.1)
        c.rows(1, hy - 3 if not down else hy - 2, ['22.'])   # the ear
        c.put(3, hy - 1 if not down else hy, 'W')               # the eye catches the light
        if down:
            c.rows(1, 13, ['jJ'])                               # a mouthful of grass

    c = layered(16, 16, [body, head], ink='m')
    for x in (6, 8, 11, 13):                                    # thin legs, no ink between them
        c.rows(x, 12, ['1', '1', 'm'])
    return c


# ---------- battle backdrops ----------
W, H = 256, 40     # one screen of battle wide, so nothing repeats on screen


TAU = 2 * math.pi


def wave(x, parts):
    """Sum of sines that all repeat every 64 columns: parts = [(cycles, amplitude, phase)]."""
    return sum(a * math.sin(TAU * k * x / W + p) for k, a, p in parts)


def sky(c, bands):
    """bands: [(rows, key, key2)] top to bottom; key2 makes a checker band between colours."""
    y = 0
    for n, k1, k2 in bands:
        for _ in range(n):
            for x in range(W):
                c.put(x, y, k2 if k2 and (x + y) % 2 else k1)
            y += 1


def ridge(c, base, parts, fill, top=None, until=H):
    for x in range(W):
        h = round(base + wave(x, parts))
        for y in range(h, until):
            c.put(x, y, fill)
        if top:
            c.put(x, h, top)


def cloud(c, x0, y0, w):
    for dx in range(w):
        x = (x0 + dx) % W
        c.put(x, y0, '5' if 1 < dx < w - 2 else '4')
        if 2 < dx < w - 3:
            c.put(x, y0 - 1, '5')
    for dx in range(1, w - 1):
        c.put((x0 + dx) % W, y0 + 1, '4')


def speckle(c, y0, y1, key, every, seed):
    for y in range(y0, y1):
        for x in range(W):
            if (x * 7 + y * 13 + seed) % every == 0 and c.get(x, y) not in '.':
                c.put(x, y, key)


def stamp(c, layer):
    for y in range(H):
        for x in range(W):
            if layer.g[y][x] != '.':
                c.g[y][x] = layer.g[y][x]


def h01(x, seed):
    """A fixed pseudo-random number in 0..1 for x (a column, a star) and a seed."""
    return random.Random(x * 1000003 + seed).random()


# ---------- hills: high rolling downs, a far standing stone, grey outcrops ----------
MID = [(2, 2.5, 2.1), (5, 1.5, .2), (11, .5, 1)]


def bd_hills():
    c = Canvas(W, H)
    sky(c, [(2, 'b', None), (2, 'b', 'B'), (5, 'B', None), (2, 'B', 'c'), (6, 'c', None)])
    for (x, y, w) in ((6, 4, 9), (52, 6, 7), (98, 3, 11), (150, 5, 8), (196, 7, 6), (228, 3, 9)):
        cloud(c, x, y, w)
    ridge(c, 13, [(3, 2.2, 0), (5, 1.2, 1.3), (11, .6, .4)], 'V', top='C')            # far downs
    ridge(c, 18, MID, 'I', top='j')                                                   # mid hills
    sx = 170                                                                          # one standing stone
    top = round(18 + wave(sx, MID))
    c.rows(sx, top - 5, ['m3m', 'm34', 'm33', 'm23', '223'])
    ridge(c, 24, [(3, 1.8, 4), (7, 1.0, 2.4), (17, .4, .3)], 'G', top='h')           # near slope
    rock = Canvas(W, H)
    for pts in ([(6, 27), (8, 21), (12, 19), (15, 22), (15, 27)], [(13, 27), (16, 22), (19, 23), (21, 27)],
                [(92, 27), (95, 23), (99, 24), (100, 27)],
                [(196, 27), (199, 20), (204, 18), (209, 21), (212, 27)], [(214, 27), (216, 25), (219, 27)]):
        rock.poly(pts, ['1', '2', '3', '4'], bias=-.1)
    for (x0, y0, x1, y1) in ((10, 21, 11, 26), (17, 23, 17, 26), (203, 20, 204, 26)):
        rock.line(x0, y0, x1, y1, '2')
    rock.outline('m')
    stamp(c, rock)
    c.rows(5, 26, ['hG.........hG.hG'])
    c.rows(194, 26, ['hG.hG..........hG.hG'])
    ridge(c, 30, [(5, .8, .5), (13, .4, 1.1)], 'G', top='h')                           # battle ground
    speckle(c, 31, 39, 'h', 11, 3)
    speckle(c, 33, 39, 'H', 37, 5)
    for x in range(W):
        c.put(x, 39, 'g' if x % 2 else 'G')
    return c


# ---------- marsh: haze, a dark tree line, reed beds and still pools ----------
def bd_marsh():
    c = Canvas(W, H)
    sky(c, [(3, 'B', None), (2, 'B', 'c'), (5, 'c', None), (2, 'c', 'C'), (4, 'C', None)])
    ridge(c, 15, [(5, 1.2, .3), (13, .8, 1.7), (29, .5, 0)], 'g', top='t')              # far trees
    for (x, r) in ((40, 5), (128, 4), (214, 6)):                                       # a few taller crowns
        c.ellipse(x, 13, r, r - 1, ['g', 'g', 't'], bias=.2)
        c.line(x, 13, x, 17, 'u')
    ridge(c, 19, [(3, .5, 0)], 'G')
    for y in range(20, 27):                                      # water with lines of reflected sky
        for x in range(W):
            c.put(x, y, 'A' if y > 21 else 'd')
            if (x + y * 5) % 17 == 0:
                c.put(x, y, 'D')
    for x in range(W):                                          # reeds in loose beds, open water between
        bed = math.sin(TAU * 3 * x / W + 1) + .6 * math.sin(TAU * 7 * x / W)
        if bed < -.2 or h01(x, 1) > .45:
            continue
        h = 5 + int(h01(x, 2) * 7)
        for y in range(27 - h, 27):
            c.put(x, y, 'G' if y > 27 - h + 2 else 'h')
        if h >= 8:
            for k, key in enumerate('uuU'):
                c.put(x, 27 - h + k, key)
    for x in range(3, W, 23):
        c.line(x, 26, x + (1 if h01(x, 3) > .5 else -1), 23, 'j')
    ridge(c, 29, [(7, .9, 1), (13, .5, 2)], 'G', top='h')
    for y in range(27, 30):
        for x in range(W):
            if c.get(x, y) == '.':
                c.put(x, y, 'A')
    for (x, y) in ((10, 27), (27, 28), (71, 27), (112, 28), (160, 27), (183, 28), (240, 27)):
        c.rows(x, y, ['GG', 'hG'])
    speckle(c, 30, 39, 'h', 9, 1)
    speckle(c, 31, 39, 'z', 23, 7)
    for x in range(W):
        c.put(x, 39, 'g')
    return c


# ---------- pasture: soft hills, one far mill, a fence with a gate, a meadow in flower ----------
MILL = 150


def mill_at(c, mx):
    """A far mill on the crest: a tapered plaster tower under a dark cap, four sails on a cross."""
    c.rows(mx, 8, ['.mmm.', 'mxxwm', 'mxxwm', 'mxxwm', 'mxxwm', 'mxxwm', 'mxxwm', 'mmmmm'])
    hx, hy = mx + 2, 8
    for (dx, dy) in ((-1, -1), (1, -1), (-1, 1), (1, 1)):
        for k in range(1, 7):
            x, y = hx + dx * k, hy + dy * k
            c.put(x, y, 'm')
            if 1 < k < 7:
                c.put(x, y - dy, 'w')
    c.put(hx, hy, 'U')


def bd_pasture():
    c = Canvas(W, H)
    sky(c, [(2, 'B', None), (2, 'B', 'c'), (6, 'c', None), (2, 'c', 'C'), (5, 'C', None)])
    for (x, y, w) in ((20, 5, 11), (62, 3, 6), (104, 6, 9), (184, 4, 12), (232, 6, 7)):
        cloud(c, x, y, w)
    ridge(c, 16, [(2, 1.6, 1), (5, 1.0, .1), (11, .5, .3)], 'I', top='j')
    mill_at(c, MILL)
    for (x, r) in ((44, 4), (206, 3)):                                                 # two far trees
        c.line(x, 17, x, 20, 'u')
        c.ellipse(x, 15, r, r - .5, ['G', 'h', 'H'], bias=.1)
    ridge(c, 21, [(3, 1.2, 3), (7, .8, 1.5), (13, .4, .2)], 'j', top='J')
    gate = range(84, 100)                                       # the fence, open at a gate
    for x in range(W):
        if x not in gate:
            c.put(x, 22, 'n')
            c.put(x, 24, 'U')
    for x in list(range(2, 84, 8)) + list(range(100, W, 8)):
        c.rows(x, 20 - (1 if h01(x, 5) > .7 else 0), ['m', 'U', 'n', 'U', 'U', 'u'])
    for x in (84, 99):
        c.rows(x, 19, ['m', 'U', 'n', 'U', 'U', 'U', 'u'])
    for (x, y) in ((120, 24), (128, 25), (226, 24)):                                    # sheep grazing
        c.rows(x, y, ['.mmm.', 'm555m', 'm4441', '.m.m.'])
    ridge(c, 26, [(5, .6, 0), (11, .3, 1)], 'h', top='j')
    speckle(c, 27, 39, 'G', 7, 2)
    speckle(c, 28, 39, 'L', 31, 4)
    speckle(c, 28, 39, 'W', 43, 9)
    speckle(c, 30, 39, 'v', 53, 6)
    for x in range(W):
        c.put(x, 39, 'G')
    return c


TALL = 104        # battle backdrops are this high (see Effects, UI in docs/ART_GUIDE.md)
OY = 46           # the 40-row scene sits this far down; above it the sky goes on
BAND = 95         # rows BAND..BAND+6 repeat downward under the party; the last two are the border


def tall(scene, sky_keys=(), clouds=(), above=None):
    """A 40-row scene made 104 high: more sky on top (sky_keys from the top down, the first row a
    single colour, the last the colour of the scene's first row), or, for a room or a cave,
    whatever above(c) paints over rows 0..OY-1; then the scene moved down OY rows, then the
    ground: the scene's own ground scattered down to row 101 in a pattern that repeats every 7
    rows from BAND, so rows 95-101 tile with themselves, and the scene's bottom line as the
    border. Any width."""
    W = scene.w
    c = Canvas(W, TALL)
    if above:
        above(c)
    else:
        n = len(sky_keys)
        for y in range(OY):
            k1, k2 = sky_keys[min(n - 1, y * n // OY)]
            for x in range(W):
                c.put(x, y, k2 if k2 and (x + y) % 2 else k1)
    for (x, y, w) in clouds:
        cloud(c, x, y, w)
    top = sky_line(scene) if not above else [0] * W
    top = sky_line(scene)
    for y in range(H - 1):
        for x in range(W):
            k = scene.g[y][x]
            below = y
            while k == '.' and below < H - 1:                              # a gap between two ridges
                below += 1
                k = scene.g[below][x]
            c.g[OY + y][x] = 'B' if k == 'b' and y < top[x] else k     # the high dark sky is now above
    # the ground goes on: its commonest key with the others scattered at the same density, in a
    # pattern that repeats every 7 rows from BAND
    counts = {}
    for y in range(31, H - 1):
        for x in range(W):
            counts[scene.g[y][x]] = counts.get(scene.g[y][x], 0) + 1
    base = max(counts, key=counts.get)
    total = sum(counts.values())
    for y in range(OY + 31, BAND + 7):
        r = (y - BAND) % 7
        for x in range(W):
            c.g[y][x] = base
            h = ((x * 2654435761 ^ (r + 1) * 40503 * 97) >> 7) % 1009 / 1009
            acc = 0
            for k, n in sorted(counts.items()):
                if k == base:
                    continue
                acc += n / total
                if h < acc:
                    c.g[y][x] = k
                    break
    edge = scene.g[H - 1]
    for x in range(W):
        c.g[BAND + 7][x] = edge[x] if x % 2 else scene.g[H - 2][x]
        c.g[BAND + 8][x] = edge[x]
    return c


def tall_hills():
    return tall(bd_hills(), [('b', None), ('b', 'B'), ('B', None), ('B', None)],
                [(10, 22, 10), (70, 30, 8), (120, 24, 12), (176, 36, 7), (222, 28, 9)])


def tall_marsh():
    return tall(bd_marsh(), [('b', None), ('b', 'B'), ('B', None), ('B', None)],
                [(30, 26, 9), (92, 36, 7), (160, 30, 11), (230, 38, 6)])


def tall_pasture():
    return tall(bd_pasture(), [('b', None), ('b', 'B'), ('B', None), ('B', None)],
                [(6, 24, 12), (66, 34, 8), (118, 40, 5), (170, 28, 10), (236, 36, 7)])


NIGHT = {'C': 'Q', 'V': 'Q', 'I': 't', 'j': 'G', 'J': 'G', 'h': 'G', 'H': 'G', 'G': 'g',
         '5': '3', '4': '3', '3': '2', '2': '1', 'n': 'U', 'U': 'u', 'Y': 'y', 'y': 'u',
         'd': 'B', 'A': 'b', 'D': 'c', 'L': 'y', 'W': '3', 'v': 'P', 'x': '2', 'w': '3', 'z': 'u'}


SKYKEYS = set('bBcC45')


def night(day, sky_rows, stars_seed):
    """The same land after dark: night keys for the land, a black-to-indigo sky with stars and
    no moon (the backdrop repeats across the screen, and two moons in one sky will not do).
    sky_rows: how many rows from the top are sky (the land starts below)."""
    h = day.h
    c = Canvas(W, h)
    for y in range(h):
        for x in range(W):
            k = day.g[y][x]
            if y < sky_rows[x] and k in SKYKEYS:
                if y < 3:
                    k = 'K'
                elif y < 5:
                    k = 'b' if (x + y) % 2 else 'K'
                else:
                    k = 'b'
            elif k in 'bBc':
                k = 'b'          # sky showing between the sails or the stalks
            else:
                k = NIGHT.get(k, k)
            c.g[y][x] = k
    # stars, never on the land
    for i in range(W * h // 110):
        x = int(h01(i, stars_seed) * W)
        y = int(h01(i, stars_seed + 50) * (OY + 10))
        if y < sky_rows[x] - 1 and c.g[y][x] in 'Kb':
            c.g[y][x] = 'W' if i % 5 == 0 else ('4' if i % 3 else 'C')
    return c


def sky_line(day):
    """Per column, the first row that is not sky."""
    out = []
    for x in range(day.w):
        y = 0
        while y < day.h and day.g[y][x] in SKYKEYS:
            y += 1
        out.append(y)
    return out


def lit_mill(c, oy=0):
    c.put(MILL + 2, 11 + oy, 'L')       # a lamp in the mill window
    c.put(MILL + 2, 12 + oy, 'Y')
    return c


def nights():
    out = []
    for name, day, seed in (('bd_hills', tall_hills(), 1), ('bd_marsh', tall_marsh(), 4),
                                  ('bd_pasture', tall_pasture(), 2)):
        c = night(day, sky_line(day), seed)
        if name == 'bd_pasture':
            c = lit_mill(c, OY)
        out.append((name + '_night', c))
    return out


def grid(rows):
    return [list(r) for r in rows]


def sprites():
    out = [
        (WILDS, sprite_text('rune_stone_a', 16, 28, [(n, grid(r)) for n, r in rune_stone_frames(RUNE, 0)],
                            'Rough standing stones with a carved rune, to set in a ring: base by day, n0 n1 at\n'
                            'night, when the rune shines (their anim table plays them from dusk to dawn).')),
        (WILDS, sprite_text('rune_stone_b', 16, 28, [(n, grid(r)) for n, r in rune_stone_frames(RUNE_B, -1)])),
        (WILDS, sprite_text('glowstones', 16, 16, [(n, grid(r)) for n, r in glowstones_frames()],
                            'Pale pebbles in the grass that shine only at night: base, n0, n1.')),
        (WILDS, sprite_text('lever_up', 16, 24, [('base', grid(finish(lever(False))))],
                            'An iron lever on a stone block, up and down.')),
        (WILDS, sprite_text('lever_down', 16, 24, [('base', grid(finish(lever(True))))])),
        (WILDS, sprite_text('mill_sluice_closed', 16, 16, [('base', sluice(False).g)],
                            'The mill race and its wooden gate: shut, with water piling at its foot, and raised.')),
        (WILDS, sprite_text('mill_sluice_open', 16, 16, [('base', sluice(True).g)])),
        (WILDS, sprite_text('quarry_block', 16, 16, [('base', grid(finish(quarry_block())))],
                            'Quarry stone: a cut block with its line of drill holes, and a heap of broken stone.')),
        (WILDS, sprite_text('quarry_rubble', 16, 16, [('base', grid(finish(quarry_rubble())))])),
        (WILDS, sprite_text('scribe_statue', 16, 28, [('base', scribe_statue().g)],
                            'A hooded stone scribe on a plinth, reading from a book held at the chest.')),
        (WILDS, sprite_text('ow_mill', 28, 28, [('base', mill().g)],
                            'The marsh mill, an overworld landmark: a stone and plaster mill house under slate,\n'
                            'its wheel on the east side turning in the race. Set it with the water to the east.')),
        (WILDS, sprite_text('drystone', 16, 16, [(n, c.g) for n, c in drystone()],
                            'Dry stone wall, a fence piece: post n e s w (see Structures in docs/ART_GUIDE.md).')),
        (WILDS, sprite_text('reed_bed', 16, 16, [(v, reed_bed(v).g) for v in ('v0', 'v1')],
                            'Reeds: a ground texture of marsh grass with clumps of reeds and cattails, v0 v1.')),
        (WILDS, sprite_text('sheep', 16, 16, [('f0', sheep(False).g), ('f1', sheep(True).g)],
                            'A ewe for the high pasture: f0 head up, f1 grazing.')),
        (BACKDROPS, sprite_text('bd_hills', W, TALL, [('base', tall_hills().g)],
                                'the high downs: rolling hills, a far standing stone, a grey outcrop')),
        (BACKDROPS, sprite_text('bd_marsh', W, TALL, [('base', tall_marsh().g)],
                                'the marsh: haze, a dark tree line, still water, reeds and lily pads')),
        (BACKDROPS, sprite_text('bd_pasture', W, TALL, [('base', tall_pasture().g)],
                                'the pastures: soft hills, a far windmill, a fence, a meadow in flower')),
    ]
    for name, c in nights():
        out.append((BACKDROPS, sprite_text(name, W, TALL, [('base', c.g)],
                                           f'{name[:-6]} by night: stars, no moon (it repeats), no clouds')))
    return out
