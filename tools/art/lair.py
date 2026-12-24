"""The hall under the grotto: the pieces that turn the archive's vault into the room of the battle
scene `bs_archive_warden` (scenes.py), seen from above on the map. The same grey courses and pale
columns, the arched niches full of coloured books, the great round wheel in the middle of the far
wall, the circle of rune light cut into the floor, books in heaps and candles.

One green only: everything that shines here is `T` (rune), and nothing else is green or teal but
the moss and the books.

The walls and the floor come from dungeon.sprite, so the pieces stay in step with them. The far
wall is two rows high: `lair_wall_top` over `lair_wall`. Standard library only."""
import math
import random

from common import bayer, sprite_text
from shapes import Canvas, inside
from shortcuts import dungeon

FILE = 'assets/sprites/tiles/lair.sprite'
FACE = dungeon('dwall_face', 'base')
SPINES = 'RBGYPrMV'                                                 # the books of scenes.shelf


def wall_top():
    """The far wall's upper row: the cap of dwall_face, then its courses run on down."""
    c = [r[:] for r in FACE]
    return c[:13] + [r[:] for r in c[3:6]]


def wall_low():
    """The far wall's lower row: the courses go on from wall_top, down to the floor's shadow."""
    c = [r[:] for r in FACE]
    return [c[6], c[7]] + [r[:] for r in c[8:13]] + [r[:] for r in c[3:8]] + [['2'] * 16, c[13], c[14], c[15]]


def wall(cols):
    """`cols` cells of the far wall, both rows, 32 pixels high, to draw a piece on."""
    return [r * cols for r in wall_top() + wall_low()]


def column():
    """A pale column against the far wall, both rows high, a moulded head and foot."""
    c = Canvas(16, 34)
    for y in range(2, 34):
        for x, k in zip(range(3, 13), '5554443332'):
            c.put(x, y, k)
    for y, x0, x1 in ((0, 1, 14), (1, 1, 14), (2, 1, 14), (3, 2, 13), (29, 2, 13), (30, 1, 14), (31, 1, 14), (32, 1, 14), (33, 1, 14)):
        for x in range(x0, x1 + 1):
            f = (x - x0) / (x1 - x0)
            c.put(x, y, '5' if f < .3 else '4' if f < .65 else '3')
    for x in range(2, 14):                                          # the shade under the head and over the foot
        c.put(x, 4, '2' if x > 9 else '3')
    for x in range(1, 15):
        c.put(x, 33, '2')
    for y in (11, 20):                                              # the joints between its drums
        for x in range(3, 13):
            c.put(x, y, '3' if x < 9 else '2')
    c.outline('K')
    return c.g


def column_broken():
    """The same column standing free by the way in, snapped off at half its height."""
    c = Canvas(16, 28)
    full = column()
    for y in range(28):
        for x in range(16):
            c.put(x, y, full[y + 6][x])
    edge = [4, 3, 3, 2, 3, 5, 6, 5, 3, 2]                           # the broken top, by column from x = 3
    for i, e in enumerate(edge):
        for y in range(e + 4):
            c.g[y][3 + i] = '.'
        c.put(3 + i, e + 4, '5' if i < 6 else '4')
        c.put(3 + i, e + 5, '4' if i < 6 else '3')
    for y in range(12):
        c.g[y][2] = c.g[y][13] = '.' if y < 8 else c.g[y][2]
        c.g[y][0] = c.g[y][1] = c.g[y][14] = c.g[y][15] = '.'
    for y in range(8, 24):
        c.put(2, y, 'K')
        c.put(13, y, 'K')
    c.outline('K')
    return c.g


def shelf_row(g, x0, x1, base, r, new=None):
    """Books on one board: coloured spines of uneven height, a lit left edge now and then, a gap or
    a leaning one. `new` is the x of the one new book, pale and with nothing on its spine."""
    x = x0
    last = ''
    while x <= x1 - 1:
        w = 2 if x + 2 > x1 else r.choice((2, 2, 3))
        if new is not None and x <= new < x + w:
            for yy in range(base - 6, base):
                g[yy][x], g[yy][x + 1] = 'W', '4'
            x += 2
            new = None
            continue
        if r.random() < .08:
            x += 1
            continue
        k = r.choice([s for s in SPINES if s != last])
        last = k
        h = r.choice((5, 6, 6, 7))
        for yy in range(base - h, base):
            for xx in range(x, min(x + w, x1 + 1)):
                g[yy][xx] = k
        if w == 3 and k in 'RBGPr':                                 # a gilt band on the thick ones
            for xx in range(x, min(x + w, x1 + 1)):
                g[base - h + 1][xx] = 'Y'
        x += w


def niche(seed, new):
    """An arched niche in the far wall, three cells wide and both rows high, full of books on oak
    boards; `new` = (board, x) of the one book that is not old."""
    g = wall(3)
    cx, top, half = 24, 1, 21
    r = random.Random(seed)
    base = 29

    def in_arch(x, y, rad):
        if y > base:
            return False
        yc = top + 12
        if y >= yc:
            return abs(x + .5 - cx) < rad
        return ((x + .5 - cx) / rad) ** 2 + ((y - yc) / (12 + rad - half)) ** 2 < 1
    for y in range(32):
        for x in range(48):
            if in_arch(x, y, half):
                edge = not in_arch(x, y, half - 1.1)
                g[y][x] = 'K' if edge and x > cx else '4' if x < cx - 6 else '3' if x < cx + 10 else '2'
            if in_arch(x, y, half - 3):
                g[y][x] = 'u'
            if in_arch(x, y, half - 3) and not in_arch(x, y, half - 4):
                g[y][x] = 'K'
    inner = Canvas(48, 32)
    for i, b in enumerate((12, 20, 28)):
        shelf_row(inner.g, cx - 17, cx + 16, b, r, new[1] if new[0] == i else None)
        for x in range(cx - 17, cx + 17):
            inner.g[b][x] = 'n' if x < cx + 8 else 'U'
    for y in range(32):
        for x in range(48):
            if inner.g[y][x] != '.' and in_arch(x, y, half - 4):
                g[y][x] = inner.g[y][x]
    for x in range(cx - half, cx + half):                           # the sill
        g[base][x] = '4' if x < cx + 8 else '3'
        g[base + 1][x] = '2'
    return g


def wheel(eight=False):
    """The great stone wheel, still: a round of dressed stone set in the wall, a rim, four spokes
    (or `eight`) and three rings of runes that hold a little light. Its foot goes into the floor."""
    w, h = 48, 40
    c = Canvas(w, h)
    cx, cy, R = 24, 20, 20
    for y in range(h - 2):
        for x in range(w):
            dx, dy = x + .5 - cx, y + .5 - cy
            d = math.hypot(dx, dy)
            if d > R:
                continue
            lit = (-dx * .6 - dy * .8) / max(d, 1)                  # which way this bit of the round looks
            if d > R - 1:
                k = 'K'
            elif d > R - 4:                                         # the rim, a raised band
                k = '5' if lit > .75 else '4' if lit > .1 else '3' if lit > -.6 else '2'
            elif d > R - 5:
                k = 'K' if lit > -.2 else '1'
            else:
                k = '2' if dx + dy < 0 else '1'
            c.put(x, y, k)
    for rad, n, gap in ((13, 8, .22), (8.6, 6, .28), (5, 4, .3)):   # three rings cut in arcs, a little light in them
        for y in range(h):
            for x in range(w):
                d = math.hypot(x + .5 - cx, y + .5 - cy)
                a = (math.atan2(y + .5 - cy, x + .5 - cx) / (2 * math.pi) * n + rad) % 1
                if abs(d - rad) < .56 and gap < a:
                    c.put(x, y, 'T')
    for t in range(-15, 16):                                        # the spokes, two pixels, lit on the left and on top
        c.put(cx - 1, cy + t, '4')
        c.put(cx, cy + t, '3')
        c.put(cx + t, cy - 1, '4')
        c.put(cx + t, cy, '3')
    if eight:
        for t in range(-11, 12):
            for s in (1, -1):
                y = cy + t if s > 0 else cy - 1 - t
                c.put(cx + t - 1, y, '4')
                c.put(cx + t, y, '3')
    c.ellipse(cx, cy, 3.6, 3.6, '2345')
    for x, y in ((cx - 1, cy - 1), (cx, cy - 1), (cx - 1, cy), (cx, cy)):
        c.put(x, y, 'K')
    for x in range(w):                                              # the floor's edge in front of its foot
        for y in (h - 3,):
            if c.get(x, y) != '.':
                c.put(x, y, 'K')
    g = [['.'] * w for _ in range(8)] + wall(3)                      # the wall behind it, so its side cells can be `block`
    for y in range(h - 1):
        for x in range(w):
            if c.g[y][x] != '.':
                g[y + 1][x] = c.g[y][x]
    return g


CX0, CY0 = 5, 3                                                     # the map cell of the circle's top left corner


def circle(f, lit=True):
    """The circle of rune light cut into the floor, five cells by five. A ground texture is laid
    from the map's corner, so it is turned here to start at the cell (5, 3) of grotto_lair: its
    cells are columns 5-9 and rows 3-7. Not `lit`, the light is out and only the cut is left."""
    n = 80
    g = [['.'] * n for _ in range(n)]
    v = [dungeon('dfloor', f'v{i}') for i in range(3)]
    for y in range(n):
        for x in range(n):
            s = v[((x // 16) * 7 + (y // 16) * 5) % 3]
            g[y][x] = s[y % 16][x % 16]
    c = (n - 1) / 2
    for y in range(n):
        for x in range(n):
            d = math.hypot(x - c, y - c)
            if 32 <= d <= 36:
                g[y][x] = 'T'
            elif 31 <= d < 32 or 36 < d <= 37:                      # the cut's edge, plain dark stone
                g[y][x] = '1'
            elif 25 <= d <= 28:                                     # the marks inside, one in four resting
                turn = math.atan2(y - c, x - c) / (2 * math.pi) * 24
                if .22 < turn % 1 < .78:
                    g[y][x] = '1' if (int(turn % 24) + f) % 4 == 0 else 'T'
    if not lit:
        for row in g:
            for x, k in enumerate(row):
                row[x] = {'T': '1'}.get(k, k)
    ox, oy = CX0 * 16 % n, CY0 * 16 % n
    return [[g[(y - oy) % n][(x - ox) % n] for x in range(n)] for y in range(n)]


def hewn(c, pts, seed, dark=0):
    """One hewn stone, `pts` its outline clockwise from the top left: the face it turns up is lit,
    the front in half tone, the right side in shade, an ink line round it."""
    r = random.Random(seed)
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
    top = y0 + (y1 - y0) * .42                                      # where the upper face turns into the front
    s = Canvas(c.w, c.h)
    for y in range(int(y0), int(y1) + 1):
        for x in range(int(x0), int(x1) + 1):
            if not inside(pts, x + .5, y + .5):
                continue
            slant = top + (x - x0) * .08
            if y < slant:
                k = 3 if x < x1 - 3 else 2
            else:
                k = 2 if x < x1 - 3 else 1
            s.put(x, y, 'F2345'[max(0, k - dark)])
    for y in range(c.h):                                            # a lit edge on the upper left
        for x in range(c.w):
            if s.get(x, y) != '.' and s.get(x, y - 1) == '.' and x < x1 - 4:
                s.put(x, y, 'F2345'[4 - dark])
            elif s.get(x, y) != '.' and s.get(x - 1, y) == '.' and y < top + 2:
                s.put(x, y, 'F2345'[4 - dark])
    for _ in range(2):                                              # a chip or two in the front
        x, y = r.randint(int(x0) + 3, max(int(x0) + 3, int(x1) - 5)), r.randint(int(top) + 1, max(int(top) + 1, int(y1) - 2))
        if s.get(x, y) != '.' and s.get(x + 1, y) != '.':
            s.put(x, y, 'F2345'[max(0, 1 - dark)])
            s.put(x + 1, y, 'F2345'[max(0, 1 - dark)])
    s.outline('K')
    for y in range(c.h):
        for x in range(c.w):
            c.put(x, y, s.g[y][x] if s.g[y][x] != '.' else None)


def strap(c, x0, x1, y, slope=0.):
    """A strap of bronze bent round a stone, a rivet near each end."""
    for x in range(x0, x1 + 1):
        yy = y + (x - x0) * slope
        c.put(x, yy, 'Y' if x < x1 - 2 else 'y')
        c.put(x, yy + 1, 'y' if x < x1 - 2 else 'u')
    c.put(x0 + 1, y, 'L')
    c.put(x1 - 3, y + (x1 - 3 - x0) * slope, 'L')


def mound():
    """A heap of hewn stones in the middle of the circle, as they came down: the stones of the
    battle's colossus, some moss on them, straps of bronze still round a few. Nothing in it looks
    alive."""
    c = Canvas(48, 40)

    def st(cx, cy, w, h, rot, seed, dark=0):
        r = random.Random(seed + 40)
        pts = [(-.5, -.3), (-.32, -.5), (.34, -.5), (.5, -.26), (.5, .34), (.36, .5), (-.38, .5), (-.5, .3)]
        pts = [((x + r.uniform(-.06, .06)) * w, (y + r.uniform(-.06, .06)) * h) for x, y in pts]
        ca, sa = math.cos(rot), math.sin(rot)
        hewn(c, [(cx + x * ca - y * sa, cy + x * sa + y * ca) for x, y in pts], seed, dark)
    st(26, 12, 17, 12, .1, 1, 1)                                    # behind, in shade
    st(12, 21, 14, 11, -.3, 2, 1)
    st(36, 19, 14, 12, .35, 3)
    st(20, 9, 15, 12, -.22, 4)                                      # the top one, slipped to one side
    st(24, 21, 19, 13, .12, 5)
    st(8, 30, 14, 11, .16, 6)
    st(38, 30, 16, 12, -.14, 7)
    st(21, 32, 17, 12, -.1, 8)
    st(31, 35, 8, 7, .3, 9)
    st(12, 36, 7, 5, .1, 10)
    st(43, 36, 6, 5, -.2, 12)
    strap(c, 16, 32, 21, .12)
    strap(c, 32, 45, 31, -.14)
    # moss: flat tufts that lie on the upper faces and hang a little over the edge
    for x, y, rows in ((15, 3, ['...jIIj.', '.IIGIIGI', 'IGG..GG.', '.g....g.']),
                       (7, 16, ['..IjI.', 'IGIIG.', 'G.GG..', '...g..']),
                       (35, 13, ['.jIIG', 'IIGGg', '.G..g']),
                       (3, 25, ['.jI..', 'IIGG.', 'G.g..']),
                       (15, 27, ['.jIjI..', 'IIGIIG.', '.GG.g..'])):
        c.rows(x, y, rows)
    return c.g


def table():
    """The stone table, laid for one: a slab on two blocks; a plate, a spoon, a folded napkin."""
    c = Canvas(48, 22)
    for x0, x1 in ((6, 14), (33, 41)):                              # the two blocks under it
        for y in range(15, 21):
            for x in range(x0, x1 + 1):
                c.put(x, y, '3' if x < x0 + 2 else '2' if x < x1 - 1 else '1')
    for y in range(3, 13):                                          # the top
        for x in range(2, 46):
            c.put(x, y, '5' if y == 3 or x == 2 and y < 12 else '3' if x > 43 or y == 12 else '4')
    for y in range(13, 17):                                         # its front edge
        for x in range(2, 46):
            c.put(x, y, '3' if y == 13 else '2')
    for x, y in ((8, 8), (9, 8), (10, 9), (37, 6), (38, 6), (39, 7), (14, 11), (15, 11), (34, 11)):
        c.put(x, y, '3')                                            # wear in the stone
    for x, y in ((12, 14), (12, 15), (30, 14), (31, 15)):
        c.put(x, y, '1')
    c.outline('K')
    c.ellipse(24, 8, 5.2, 3.6, 'W')                                 # the plate
    for x in range(20, 28):
        c.put(x, 11, '3') if c.get(x, 11) != 'W' else None
    c.ellipse(24, 8, 3.2, 1.9, '5')
    for x in range(22, 26):
        c.put(x, 7, '4')
    for y in range(6, 11):                                          # the spoon, to its right
        c.put(32, y, '2')
    c.rows(31, 4, ['.2.', '2W2', '2W2'])
    c.rows(13, 6, ['WWWWW', 'W55W5', 'WRRRR', '55555'])             # the napkin, to its left
    return c.g


def books(kind):
    """Books heaped on the floor, seen from the front with their covers and page edges."""
    piles = {
        # (x, width, cover, pages on the right)
        'a': [(3, 10, 'B', 1), (2, 9, 'R', 0), (4, 9, 'Y', 1), (3, 8, 'P', 1), (5, 8, 'G', 0)],
        'b': [(2, 11, 'M', 1), (4, 9, 'P', 1), (3, 9, 'B', 0)],
        'c': [(4, 9, 'R', 1), (3, 9, 'G', 1), (5, 8, 'B', 0), (4, 8, 'Y', 1)],
    }[kind]
    dark = {'B': 'b', 'R': 'r', 'Y': 'y', 'P': 'p', 'G': 'g', 'M': 'u'}
    c = Canvas(16, 16)
    y = 14
    for x, w, k, right in piles:
        for i in range(w):
            c.put(x + i, y - 2, k)
            c.put(x + i, y - 1, 'W' if 0 < i < w - 1 and (i > 2 if right else i < w - 3) else k)
            c.put(x + i, y, dark[k])
        y -= 3 if kind != 'a' else 2
    x, w, k, _ = piles[-1]
    top = y + 1
    for i in range(1, w - 1):                                       # the top one's cover, seen from above
        c.put(x + i, top - 2 + (kind == 'a'), k)
    if kind == 'b':                                                 # still damp: a wet shine, drops, a small pool
        c.rows(x + 1, top - 2, ['.CC.C'])
        c.outline('K')
        c.rows(9, 14, ['.CB', 'BCCB'])
        return c.g
    c.outline('K')
    return c.g


def candles(f):
    """Three candles stood on the flags, each in its own spilt wax; the flames lean in turn."""
    c = Canvas(16, 16)
    for i, (x, top, foot) in enumerate(((2, 6, 10), (11, 5, 11), (6, 8, 14))):
        s = Canvas(16, 16)
        for y in range(top, foot + 1):
            s.put(x, y, 'W')
            s.put(x + 1, y, '5' if y == top else '4')
        s.put(x - 1, foot, '5')
        s.put(x + 2, foot, '4')
        s.put(x + (1 if i % 2 else 0), top + 2, '5')
        s.outline('m')
        s.put(x, top - 1, 'y')
        s.rows(x - 1, top - 4, ['.L.', '.LO', '.O.'] if (f + i) % 3 else ['..L', '.LO', '.O.'])
        for y in range(16):
            for xx in range(16):
                if s.g[y][xx] != '.':
                    c.put(xx, y, s.g[y][xx])
    return c.g


def well_bucket():
    """The town well's bucket at the end of its rope, over an empty basin of the hall's stone. The
    rope goes up into the hole in the ceiling: it thins out into the dark at the top."""
    w, h = 48, 64
    c = Canvas(w, h)
    cx = 24
    for y in range(h):                                              # the basin: an oval wall of stone, dry inside
        for x in range(w):
            d = ((x + .5 - cx) / 20) ** 2 + ((y + .5 - 55) / 8) ** 2
            low = ((x + .5 - cx) / 20) ** 2 + ((y + .5 - 51) / 7) ** 2
            hole = ((x + .5 - cx) / 16) ** 2 + ((y + .5 - 51) / 4.6) ** 2
            if d <= 1 and y > 51:
                c.put(x, y, '4' if x < 13 else '3' if x < 30 else '2')
            if low <= 1:
                c.put(x, y, '5' if x + y < 70 else '4' if x + y < 84 else '3')
            if hole <= 1:
                c.put(x, y, '1' if y < 51 else '2')
    for x in (10, 18, 27, 35):                                      # the joints of its blocks
        for y in range(57, 63):
            if c.get(x, y) in '234':
                c.put(x, y, '1' if x > 12 else '2')
    for x, y in ((14, 53), (15, 53), (16, 53), (30, 53), (31, 54), (22, 54), (23, 54)):
        c.put(x, y, '3')                                            # a dry rime on the bottom
    c.outline('K')
    b = Canvas(w, h)
    for y in range(0, 27):                                          # the rope, two strands twisted
        for x in (cx - 1, cx):
            if y < 10 and bayer(x * 3, y) > (y + 1) / 10:
                continue
            b.put(x, y, 'Z' if (y + (x == cx)) % 3 else 'U')
    b.rows(cx - 6, 26, ['.....ZU.....',
                        '....m..m....',
                        '...m....m...',
                        '..m......m..',
                        '.m........m.'])
    rows = ['.SSnnnnnnU.', 'SnuuuuuuunU', '45555444332', 'SSnUnnUnnUu', 'SnnUnnUnnUu', 'SnnUnnUnUUu', '44555444332',
            '.SnUnnUnUu.', '.SnUnnUnUu.', '..nUnUUuu..']
    body = Canvas(w, h)
    body.rows(cx - 6, 31, rows)
    body.outline('m')
    for y in range(h):
        for x in range(w):
            for s in (b, body):
                if s.g[y][x] != '.':
                    c.put(x, y, s.g[y][x])
    return c.g


def door():
    """The stone door of the grotto from the hall's side. It stands in the near wall, so it is seen
    from above and behind: the tops of its two jambs, the thick slab swung in on the west, and on
    the east the gap it leaves, going down into the dark. The same dressed stone as the grotto's."""
    w, h = 48, 20
    dw = dungeon('dwall', 'base')
    g = [['.'] * w for _ in range(h - 16)] + [r * 3 for r in dw]
    top = h - 16
    for y in range(top, h):                                         # the way through, darker as it goes
        for x in range(15, 33):
            d = y - top
            g[y][x] = '2' if d < 3 else '1' if d < 7 else 'K'
    for x0 in (9, 33):                                              # the jambs, a block each, proud of the wall
        for y in range(top - 3, h):
            for x in range(x0, x0 + 6):
                g[y][x] = '4' if x < x0 + 3 else '3'
            g[y][x0 + 5] = '2'
        for x in range(x0, x0 + 6):
            g[top - 3][x] = '5'
            g[top + 5][x] = g[top + 12][x] = '1'                    # its courses
            g[top - 4][x] = 'K'
        for y in range(top - 3, h):
            g[y][x0 - 1] = g[y][x0 + 6] = 'K'
    for y in range(top - 1, h):                                     # the slab, a hand thick, its upper edge lit
        for x in range(16, 26):
            d = y - (top - 1)
            g[y][x] = '5' if d == 0 else '4' if d < 4 else '1' if d == 4 else '3'
        g[y][25] = '2'
        g[y][26] = 'K'
    for x in range(16, 26):
        g[top - 2][x] = 'K'
    for x, y in ((18, 9), (19, 10), (19, 11), (20, 12), (22, 15), (23, 16), (21, 6)):
        g[y][x] = '2'                                               # old cracks
    return g


def sprites():
    def one(name, frames, what):
        g = frames[0][1]
        return FILE, sprite_text(name, len(g[0]), len(g), frames, what)
    return [
        one('lair_wall_top', [('base', wall_top())], "The hall's far wall, the upper of its two rows."),
        one('lair_wall', [('base', wall_low())], "The hall's far wall, the lower row, down to the floor."),
        one('lair_column', [('base', column())], 'A pale column against the far wall.'),
        one('lair_column_broken', [('base', column_broken())], 'The same column standing free, snapped off.'),
        one('lair_niche_a', [('base', niche(4, (1, 27)))], 'An arched niche full of books, three cells wide, both rows of the wall. One book is new.'),
        one('lair_niche_b', [('base', niche(11, (2, 17)))], 'The other niche, with other books.'),
        one('lair_wheel', [('base', wheel())], 'The great stone wheel in the middle of the far wall, still. Three cells wide.'),
        one('lair_circle', [(f'f{f}', circle(f)) for f in range(4)],
            'The circle of rune light in the floor, five cells by five, to lay on columns 5-9 and rows 3-7 (see lair.py).'),
        one('lair_circle_out', [('base', circle(0, lit=False))], 'The same circle once its light is out: the cut in the stone.'),
        one('lair_door', [('base', door())], "The grotto's stone door from the hall's side, ajar. Three cells wide."),
        one('lair_mound', [('base', mound())], 'A heap of hewn stones, moss on it, straps of bronze round a few. Three cells wide.'),
        one('lair_table', [('base', table())], 'The stone table, laid for one. Three cells wide.'),
        one('lair_books_a', [('base', books('a'))], 'Books heaped on the floor.'),
        one('lair_books_b', [('base', books('b'))], 'Books heaped on the floor, the top one still damp.'),
        one('lair_books_c', [('base', books('c'))], 'Books heaped on the floor.'),
        one('lair_candles', [(f'f{f}', candles(f)) for f in range(3)], 'Three candles in their own wax.'),
        one('lair_bucket', [('base', well_bucket())], "The town well's bucket on its rope, over an empty basin. Three cells wide."),
    ]
