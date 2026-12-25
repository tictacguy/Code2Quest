"""Place banners: the sign that drops in at the top of the screen when you enter a place.

banners.sprite: one sprite `banners`, 32x56 frames <kind>_l, <kind>_m, <kind>_r for village,
dungeon, castle and wild. The engine draws _l, then _m as many times as the name needs, then
_r. Each kind is drawn as one strip 96 wide and cut in three; everything in the middle third
repeats every 32 pixels, so _m joins itself and both ends without a seam. The board takes
rows 16 to 55, room for a 32x32 emblem and a line of text; the chains, cords or pole hang
above it.

emblems.sprite: one sprite `emblems`, 32x32, a frame per place id.
"""
import math
import random

from common import sprite_text
from shapes import Canvas

W, H = 96, 56
TOP, BOTTOM = 16, 55                # the board
L0, R0 = 4, W - 5                   # its outer left and right columns
BANNERS = 'assets/sprites/ui/banners.sprite'
EMBLEMS = 'assets/sprites/ui/emblems.sprite'


def streaks(seed, n, y0, y1):
    """Wood grain: short horizontal runs, as (x % 32, y) points, so a middle frame repeats."""
    r = random.Random(seed)
    pts = set()
    for _ in range(n):
        x, y, ln = r.randrange(32), r.randrange(y0, y1), r.randint(3, 8)
        pts |= {((x + i) % 32, y) for i in range(ln)}
    return pts


def ink(c, key='m'):
    c.outline(key)


def chain(c, x, y0, y1, lit='4', mid='3', dark='2'):
    """A hanging chain, links face on and edge on in turn, 3 wide from x."""
    for y in range(y0, y1 + 1):
        k = (y - y0) % 4
        row = ('.' + lit + '.', lit + 'm' + mid, '.' + mid + '.', '.' + dark + '.')[k]
        for i, ch in enumerate(row):
            if ch != '.':
                c.put(x + i, y, ch)


def cord(c, x0, y0, x1, y1, a='Z', b='X'):
    """A twisted rope: two keys alternating along it."""
    n = int(max(abs(x1 - x0), abs(y1 - y0))) + 1
    for k in range(n + 1):
        t = k / n
        c.put(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, a if k % 2 else b)


def rounded(x, y, r=3):
    """Inside the board with corners cut round by r."""
    if not (L0 <= x <= R0 and TOP <= y <= BOTTOM):
        return False
    for cx, cy in ((L0 + r, TOP + r), (R0 - r, TOP + r), (L0 + r, BOTTOM - r), (R0 - r, BOTTOM - r)):
        if (x < L0 + r or x > R0 - r) and (y < TOP + r or y > BOTTOM - r):
            if (x - cx) ** 2 + (y - cy) ** 2 > r * r + .5 and abs(x - cx) <= r and abs(y - cy) <= r:
                return False
    return True


def chamfered(x, y, r=4):
    if not (L0 <= x <= R0 and TOP <= y <= BOTTOM):
        return False
    dx = min(x - L0, R0 - x)
    dy = min(y - TOP, BOTTOM - y)
    return dx + dy >= r


def depth(x, y, inside):
    """How many pixels in from the board's edge (up to 6)."""
    for d in range(6):
        if not all(inside(x + i, y + j) for i in range(-d - 1, d + 2) for j in (-d - 1, d + 1)) or \
                not all(inside(x + i, y + j) for j in range(-d - 1, d + 2) for i in (-d - 1, d + 1)):
            return d
    return 6


def side(x, y, inside):
    """+1 when the nearest edge is to the top or left (lit), -1 bottom or right (shade)."""
    up = 0
    while inside(x, y - up - 1) and up < 8:
        up += 1
    down = 0
    while inside(x, y + down + 1) and down < 8:
        down += 1
    left = 0
    while inside(x - left - 1, y) and left < 8:
        left += 1
    right = 0
    while inside(x + right + 1, y) and right < 8:
        right += 1
    return 1 if min(up, left) <= min(down, right) else -1


# ---------- village: a painted board with a gilt line, hung on chains ----------
def village():
    c = Canvas(W, H)
    r = random.Random(3)
    grain = streaks(3, 26, TOP, BOTTOM)
    for y in range(H):
        for x in range(W):
            if not rounded(x, y):
                continue
            d, s = depth(x, y, rounded), side(x, y, rounded)
            if d < 3:                                        # the moulding, lit top and left
                ch = ('n', 'U', 'u')[d] if s > 0 else ('u', 'U', 'u')[d]
            elif d == 3:
                ch = 'Y' if s > 0 else 'y'                   # the gilt line
            else:
                ch = 'U' if (x % 32, y) in grain else 'u'
                if (y - TOP) % 10 == 9 and d > 4:
                    ch = 'k'                                  # seams between the boards
            c.put(x, y, ch)
    for x in (13, W - 16):                                    # chains to the eyes on the board
        chain(c, x, 0, TOP - 1)
        c.put(x + 1, TOP, 'Y')
    ink(c)
    return c.g


# ---------- dungeon: a carved stone slab, a sunken panel, runes in the ends ----------
RUNE = ["..T..", ".T.T.", "T...T", ".T.T.", "..T..", "..T..", ".TTT."]


def dungeon():
    c = Canvas(W, H)
    r = random.Random(5)
    cracks = []
    for _ in range(3):
        x, y = r.choice((r.randrange(12, 26), r.randrange(68, 82))), r.randrange(TOP + 6, BOTTOM - 12)
        pts = [(x, y)]
        for _ in range(5):
            x, y = x + r.choice((1, 1, 0)), y + r.choice((-1, 1))
            pts.append((x, y))
        cracks += pts
    cracks = set(cracks)
    for y in range(H):
        for x in range(W):
            if not chamfered(x, y):
                continue
            d, s = depth(x, y, chamfered), side(x, y, chamfered)
            if d < 3:                                        # bevelled rim
                ch = ('5' if d == 0 else '4') if s > 0 else ('2' if d == 0 else '3')
            elif d == 3:
                ch = '1' if s > 0 else '4'                   # the panel's sunken edge
            else:
                ch = '2'
                if (x, y) in cracks:
                    ch = '1'
            if d < 3 and y == BOTTOM - d and r.random() < .35:
                ch = 'G' if r.random() < .6 else 'h'         # moss along the foot
            c.put(x, y, ch)
    for x0 in (8, W - 13):                                    # a rune cut in each end
        c.rows(x0 - 1, TOP + 16, RUNE)
    for x in (13, W - 16):
        chain(c, x, 0, TOP - 1, '3', '2', '1')
    ink(c)
    return c.g


# ---------- castle: a cloth banner on a pole, gold trim, a dagged hem ----------
def castle():
    c = Canvas(W, H)
    hem = BOTTOM - 6

    def cloth(x, y):
        if not (L0 + 1 <= x <= R0 - 1 and 15 <= y <= BOTTOM):
            return False
        if y > hem:
            if x < 32 or x >= 64:                            # the ends hang in a point
                tip = L0 + 6 if x < 32 else R0 - 6
                return abs(x - tip) <= (BOTTOM - y) * 1.2 and abs(x - tip) <= 5
            k = (x % 8) - 3.5
            return abs(k) <= (BOTTOM - y) * .7               # dags, 8 wide
        return True
    for y in range(H):
        for x in range(W):
            if not cloth(x, y):
                continue
            fold = math.sin(x * math.tau / 32)
            ch = 'R'
            if fold > .92:
                ch = 'o'
            elif fold < -.92:
                ch = 'r'
            if y in (17, 18) or y in (hem - 2, hem - 1):
                ch = 'Y' if y in (17, hem - 2) else 'y'      # gold trim
            if x in (L0 + 3, R0 - 3) and 17 <= y < hem:
                ch = 'Y' if x == L0 + 3 else 'y'
            if y < 17 and x % 8 in (6, 7):
                ch = 'r'                                     # loops over the pole
            c.put(x, y, ch)
    for x in range(L0 - 3, R0 + 4):                           # the pole
        c.put(x, 12, 'n')
        c.put(x, 13, 'U')
        c.put(x, 14, 'u')
    for x0 in (L0 - 4, R0 + 1):                               # gilt knobs
        c.rows(x0, 11, ["LY.", "YYy", "Yyy", ".y."])
    cord(c, L0 + 6, 0, L0 + 6, 11)
    cord(c, R0 - 6, 0, R0 - 6, 11)
    for tip in (L0 + 6, R0 - 6):                              # tassels at the points
        c.rows(tip - 1, BOTTOM - 3, [".Y.", "YLy", "yYy"])
    ink(c)
    return c.g


# ---------- wild: two rough planks lashed with rope, hung on rope ----------
def wild():
    c = Canvas(W, H)
    r = random.Random(9)
    jag = [r.choice((0, 0, 1)) for _ in range(32)]
    cut = {L0: [r.randint(0, 2) for _ in range(H)], R0: [r.randint(0, 2) for _ in range(H)]}

    def plank(x, y):
        if not (TOP <= y <= BOTTOM):
            return False
        if x < L0 + cut[L0][y] or x > R0 - cut[R0][y]:
            return False
        j = jag[x % 32]
        return TOP + j <= y <= BOTTOM - jag[(x * 7) % 32]
    seam = (TOP + BOTTOM) // 2
    grain = streaks(9, 30, TOP, BOTTOM)
    for y in range(H):
        for x in range(W):
            if not plank(x, y):
                continue
            ch = 'U' if (x % 32, y) not in grain else 'u'
            if not plank(x, y - 1) or y == seam + 1:
                ch = 'n'
            elif not plank(x, y + 1) or y == seam - 1:
                ch = 'u'
            elif not plank(x - 1, y):
                ch = 'n'
            elif not plank(x + 1, y):
                ch = 'u'
            if y == seam:
                ch = 'm'
            c.put(x, y, ch)
    for x0 in (L0 + 5, R0 - 8):                               # rope lashings
        for y in range(TOP - 1, BOTTOM + 2):
            for i in range(3):
                c.put(x0 + i, y, 'Z' if (y + i) % 3 == 0 else 'X' if (y + i) % 3 == 1 else 'z')
    cord(c, L0 + 6, 0, L0 + 6, TOP - 1)
    cord(c, R0 - 7, 0, R0 - 7, TOP - 1)
    for x, y in ((L0 + 12, TOP + 4), (L0 + 12, BOTTOM - 4), (R0 - 13, TOP + 4), (R0 - 13, BOTTOM - 4)):
        c.put(x, y, '3')                                     # nail heads
    ink(c)
    return c.g


def cut3(g):
    return [[row[a:a + 32] for row in g] for a in (0, 32, 64)]


def banner_frames():
    frames = []
    for kind, draw in (('village', village), ('dungeon', dungeon), ('castle', castle), ('wild', wild)):
        l, m, r = cut3(draw())
        frames += [(f'{kind}_l', l), (f'{kind}_m', m), (f'{kind}_r', r)]
    return frames


# ---------- emblems, 32x32 ----------
def thornwick():
    """A candle whose wick is a sprig of hawthorn: a flame at its tip, white blossom, a haw."""
    c = Canvas(32, 32)
    c.ellipse(16, 28, 11, 3.2, 'yYYL')                       # the dish
    c.poly([(11, 13), (21, 13), (21, 27), (11, 27)], '45WW')
    for x, y, n in ((12, 14, 4), (19, 14, 6), (15, 14, 2)):  # wax runs down
        for k in range(n):
            c.put(x, y + k, 'W')
            c.put(x + 1, y + k, '5')
    c.ellipse(16, 13.5, 5, 1.6, '5WW')
    c.line(16, 13, 16, 9, 'U')                               # the sprig
    c.line(16, 10, 20, 6, 'U')
    c.line(17, 9, 13, 6, 'u')
    for x, y in ((20, 5), (13, 5), (21, 7)):
        c.put(x, y, 'W')
    c.put(12, 6, 'R')
    c.put(12, 7, 'r')
    c.rows(14, 0, ["..O..", ".OLO.", ".OLL.", "OLWLO", ".OLO."])   # the flame
    c.outline('m')
    return c.g


def sunken_archive():
    """An open book, the lower half under water, a wave cutting across the pages."""
    c = Canvas(32, 32)
    c.poly([(3, 9), (16, 11), (29, 9), (29, 26), (16, 28), (3, 26)], 'ppP')      # the covers
    c.poly([(4, 8), (15, 10), (15, 26), (4, 24)], '45WW')
    c.poly([(17, 10), (28, 8), (28, 24), (17, 26)], '45WW')
    for k in range(5):                                       # lines of text
        y = 12 + k * 2
        c.line(6, y - (1 if k else 0), 13, y + 1, '3')
        c.line(19, y + 1, 26, y - (1 if k else 0), '3')
    c.line(16, 10, 16, 27, 'm')
    for y in range(32):
        for x in range(32):
            wave = 19 + 1.6 * math.sin(x * math.tau / 14 + 1)
            if y > wave and c.g[y][x] != '.':
                c.g[y][x] = 'c' if y < wave + 2 else ('B' if (x + y) % 5 else 'c')
            elif y > wave - 1 and y <= wave and c.g[y][x] != '.':
                c.g[y][x] = 'C'
    for x in range(2, 30):                                   # foam beyond the book
        wave = 19 + 1.6 * math.sin(x * math.tau / 14 + 1)
        if c.g[int(wave)][x] == '.':
            c.put(x, wave, 'C')
            c.put(x, wave + 1, 'c')
    c.outline('m')
    return c.g


def warren():
    """A crooked tin crown on a heap of mud, a broken spoon stuck in it."""
    c = Canvas(32, 32)
    c.ellipse(16, 27, 14, 5.5, 'uUUn')                       # the mud
    for x, y in ((6, 26), (21, 24), (26, 27), (12, 29)):
        c.put(x, y, 'n')
        c.put(x + 1, y, 'k')
    c.line(23, 24, 27, 11, '3')                              # the spoon's handle, snapped
    c.line(24, 24, 28, 11, '4')
    c.rows(26, 8, [".4..", "4m3.", ".m.."])                    # the jagged break
    crown = Canvas(18, 13)
    for y in range(7, 12):                                   # the band, dented
        for x in range(18):
            crown.put(x, y, '4' if y == 7 else '2' if y == 11 else '3')
    for x in (4, 11):
        crown.put(x, 9, '2')
        crown.put(x + 1, 8, '2')
    for cx, h in ((2, 6), (9, 7), (16, 6)):                  # three points
        for y in range(7 - h, 7):
            half = (y - (7 - h)) * 2.5 / h
            for x in range(int(cx - half), int(cx + half) + 1):
                crown.put(x, y, '4' if x <= cx else '3')
        crown.put(cx, 7 - h, '5')
    crown.put(9, 0, '.')                                     # the middle point bent over
    crown.put(10, 0, '4')
    crown.put(11, 0, '3')
    for x in (5, 9, 13):
        crown.put(x, 9, 'R')                                 # glass for gems
    for y in range(13):                                      # set it down tilted
        for x in range(18):
            ch = crown.g[y][x]
            if ch != '.':
                c.put(4 + x, 9 + y + round((x - 9) * -.18), ch)
    c.outline('m')
    return c.g


def hollow_wood():
    """A hollow log lying on roots that curl round it like a cradle; moss on its back."""
    c = Canvas(32, 32)
    for k, (x0, x1) in enumerate(((3, 10), (22, 29))):       # roots
        for i in range(3):
            c.line(x0 + i * 2, 30, (x0 + x1) / 2 + (i - 1) * 3, 21 - i, 'U')
    c.poly([(4, 12), (26, 9), (28, 23), (6, 26)], 'uUn')     # the trunk lying down
    c.ellipse(24, 16, 6, 8, 'UnZ')                           # the cut end
    c.ellipse(24, 16, 4, 6, 'mu')                            # the hollow
    c.ellipse(24.5, 16.5, 2.5, 4, 'm')
    for x in range(5, 23):                                   # moss along the top
        y = 12 - (x - 4) * 3 / 22
        c.put(x, y, 'h')
        c.put(x, y + 1, 'G' if x % 3 else 'H')
    for i, (x, y) in enumerate(((4, 20), (28, 20), (6, 15), (27, 26))):
        c.line(x, y, x + (-2 if i % 2 == 0 else 2), y + 6, 'u')   # the roots close round it
    c.outline('m')
    return c.g


def saltmere():
    """A cube of salt standing in the waves, a gull over it."""
    c = Canvas(32, 32)
    c.poly([(16, 6), (24, 10), (16, 14), (8, 10)], '', flat='W')     # the crystal: top
    c.poly([(8, 10), (16, 14), (16, 23), (8, 19)], '', flat='C')     # lit side
    c.poly([(16, 14), (24, 10), (24, 19), (16, 23)], '', flat='c')   # shaded side
    c.line(8, 10, 16, 14, '5')
    c.line(16, 14, 24, 10, '5')
    c.line(16, 14, 16, 23, 'B')
    for x, y in ((10, 13), (11, 16), (19, 15)):
        c.put(x, y, 'W')                                     # glints
    for x in range(32):                                       # the sea at its foot, round at both ends
        u = (x + .5 - 16) / 16
        low = 25 + 6 * math.sqrt(max(0, 1 - u * u))
        top = 24.4 - 1.6 * math.cos((x - 6) * math.tau / 10.5) - 1.8 * (1 - abs(u))
        for y in range(round(top), round(low)):
            d = y - round(top)
            c.put(x, y, 'W' if d < 1 else 'C' if d < 2 else 'c' if d < 4 else 'B')
    for x, y, n in ((9, 28, 4), (18, 29, 5)):                 # two ripples in the deep water
        c.line(x, y, x + n, y, 'c')
    c.rows(19, 0, [".m.......m.", "mWm.....mWm", ".mWWm.mWWm.", "...mWWWm...", "....m3m...."])
    c.outline('m')
    return c.g


def reedholm():
    """A round keep on its islet in the lake, a pennant on top, its reflection broken by
    ripples; cattails at either side and a lily in flower in front."""
    c = Canvas(32, 32)
    for y in range(21, 32):                                  # the lake, calm and deep
        half = 15.5 * math.sqrt(max(0, 1 - ((y - 26.5) / 6) ** 2))
        for x in range(32):
            if abs(x + .5 - 16) <= half:
                c.put(x, y, 'A' if y < 23 else 'a')
    for x0, x1, y in ((4, 9, 24), (22, 28, 25), (7, 12, 29), (19, 24, 30), (13, 17, 27)):
        c.line(x0, y, x1, y, 'd')                            # ripples
    for k, y in enumerate(range(25, 31)):                    # the keep in the water, broken up
        if k % 2 == 0:
            c.line(13 + k * .3, y, 19 - k * .3, y, '3' if k < 3 else 'Q')
    c.ellipse(16, 23.5, 8.5, 2.6, 'zXZ')                     # the islet
    for x in range(9, 24):
        c.put(x, 22 - (x % 3 == 0), 'I' if x % 2 else 'j')   # turf on it
    for y in range(9, 23):                                   # the round keep, wider at its foot
        r = 4.7 + (y - 9) * .07 + (.8 * (y - 19) / 3 if y > 19 else 0)
        for x in range(32):
            nx = (x + .5 - 16) / r
            if abs(nx) <= 1:
                c.put(x, y, '5' if nx < -.5 else '4' if nx < 0 else '3' if nx < .6 else '2')
    for y, xs in ((12, (12, 18)), (15, (14, 19)), (18, (12, 17))):   # courses of stone, faint
        for x in xs:
            c.line(x, y, x + 1, y, '4' if x < 16 else '2')
    for y in range(6, 9):                                    # the battlements, standing out
        for x in range(10, 22):
            merlon = (x - 10) % 3 != 2
            if y == 8 or merlon:
                c.put(x, y, '5' if x < 14 else '4' if x < 18 else '3')
    c.line(10, 9, 21, 9, '2')                                # their shadow on the wall
    c.rows(17, 11, ["m", "m"])                               # one slit window
    c.rows(14, 18, [".44.", "4mm3", "4m13", "4m13"])         # the door, arched in stone
    c.line(16, 1, 16, 6, 'u')                                # the pennant
    c.rows(17, 1, ["RRRo.", "RRrRR", "rr..."])
    for x, top, lean in ((3, 11, -1), (5, 14, 0), (7, 16, 1), (27, 12, 1), (25, 15, 0), (29, 17, 1)):
        bend = lambda y: lean * ((26 - y) / 15) ** 2 * 2
        for y in range(top, 27):                             # cattails: a stalk, then a brown head
            c.put(x + bend(y), y, 'I' if y > top + 4 else 'i')
        if x in (3, 7, 27):
            for y in range(top - 3, top + 1):
                c.put(x + bend(y), y, 'U' if y < top else 'u')
                c.put(x + bend(y) + (1 if x < 16 else -1), y, 'u' if y > top - 2 else 'n')
    for x0, y0, x1, y1 in ((4, 26, 1, 17), (28, 26, 31, 19), (6, 26, 9, 19)):
        c.line(x0, y0, x1, y1, 'j')                          # blades leaning out
    c.ellipse(8, 28.5, 3.6, 1.4, 'iIj')                      # a lily pad, in flower
    c.put(9, 28, 'a')
    c.rows(6, 26, [".v.", "vWv", ".v."])
    c.outline('m')
    return c.g


def grotto():
    """A scallop standing in a pool that gives light, its ribs lit from below."""
    c = Canvas(32, 32)
    for y in range(21, 31):                                  # the pool
        half = 14.5 * math.sqrt(max(0, 1 - ((y - 25.5) / 5) ** 2))
        for x in range(32):
            if abs(x + .5 - 16) <= half:
                c.put(x, y, 'T' if y < 28 else 't')
    for y in range(3, 25):                                   # the shell: a fan on a narrow foot
        for x in range(32):
            dx, dy = x + .5 - 16, 25 - y
            a, r = math.atan2(dx, dy), math.hypot(dx, dy)
            edge = 20 - abs(a) * 3.2 + .9 * math.cos(a * 11)
            if r <= edge and abs(a) < 1.02:
                rib = math.cos(a * 11)
                k = 'M' if rib < -.55 else 'q' if a > .35 or rib < .2 else 'S'
                c.put(x, y, 'f' if r > edge - 1.6 and k == 'S' else k)
    c.rows(12, 23, ["qSSqqqqM", ".NqqqqM."])                  # its hinge
    for x0, x1, y in ((4, 9, 25), (22, 27, 24), (8, 12, 28), (18, 24, 27)):
        c.line(x0, y, x1, y, 'D')                            # the light on the water
    c.outline('m')
    return c.g


EMBLEM_LIST = (('thornwick', thornwick), ('sunken_archive', sunken_archive), ('warren', warren),
               ('hollow_wood', hollow_wood), ('saltmere', saltmere), ('reedholm', reedholm),
               ('grotto', grotto))


def sprites():
    return [
        (BANNERS, sprite_text('banners', 32, H, banner_frames(),
                              'Place banners, 32x56: <kind>_l, <kind>_m (repeats sideways), <kind>_r.\n'
                              'The board is rows 16 to 55; chains, cords or a pole hang above it.')),
        (EMBLEMS, sprite_text('emblems', 32, 32, [(n, f()) for n, f in EMBLEM_LIST],
                              'Place emblems, 32x32, one frame per place id.')),
    ]
