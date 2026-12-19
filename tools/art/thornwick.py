"""Thornwick's edge of the wood, its cottages, the shepherd's pen and Nell's jetty.

Ground: forest_floor (64x64). Objects: tree_c, fern, thicket, woodpile. Structures:
roof_thatch, roof_slate, wall_plaster, window_flowers, door_round, sheep_pen. Nell's jetty:
dock_h, dock_h_shore, dock_rail and dock_rope.
"""
import math
import random

from common import fbm, grid, outline, ramp_pick, sprite_text, stamp
from objects import roof, tree, wall, window
from shapes import Canvas

P = 64
TERRAIN = 'assets/sprites/tiles/terrain.sprite'
STRUCTURES = 'assets/sprites/tiles/structures.sprite'
TOWN = 'assets/sprites/tiles/town.sprite'


# ---------- forest floor: loam and moss under the trees, with fallen leaves ----------
def forest_floor():
    """Darker and browner than grass: patches of bare loam in moss, leaf litter, a few twigs.
    Seamless at 64x64, no feature cut by an edge."""
    n = fbm(P, 71, ((32, .5), (16, .3), (8, .2)))
    g = grid(P, P)
    for y in range(P):
        for x in range(P):
            g[y][x] = ramp_pick(n(x, y), x, y, [0.3, 0.66], 'ziI', 0.05)
    r = random.Random(73)
    leaves = [["xy"], ["x", "y"], ["xx", ".y"], [".x", "yy"]]
    for _ in range(90):
        x, y = r.randrange(P), r.randrange(P)
        on_loam = g[y][x] == 'z'
        lit, body = ('Z', 'X') if on_loam else ('z', 'X') if r.random() < .5 else ('X', 'z')
        sh = r.choice(leaves)
        stamp(g, x, y, [row.replace('x', body).replace('y', lit if r.random() < .5 else body) for row in sh],
              wrap=True)
    for _ in range(14):                      # twigs: short dark strokes, a pixel lit on top
        x, y = r.randrange(P), r.randrange(P)
        d = r.choice((1, -1))
        for i in range(r.randint(3, 5)):
            g[(y + (i // 2) * d) % P][(x + i) % P] = 'u'
    for _ in range(70):                      # moss catching light
        x, y = r.randrange(P), r.randrange(P)
        if g[y][x] == 'I':
            g[y][x] = 'j'
    return g


# ---------- a second broadleaf: a dark, wide oak ----------
OAK = [(16, 18, 11), (6, 21, 6), (26, 21, 6), (9, 13, 7), (23, 13, 7), (16, 9, 7),
       (8, 26, 6), (24, 26, 6), (16, 26, 8)]


# ---------- fern and thicket: the ragged edge of the wood ----------
def fern():
    """Six arching fronds from one root, leaflets on both sides that shorten to the tip,
    lit on top, a darker rib."""
    c = Canvas(16, 16)
    fronds = ((-162, 8), (-135, 9), (-104, 10), (-76, 10), (-45, 9), (-18, 8))
    for ang, length in fronds:
        a = math.radians(ang)
        pts = []
        for i in range(length + 1):
            t = i / length
            x = 7.5 + math.cos(a) * i
            y = 15 + math.sin(a) * i * 1.1 + 4 * t * t * abs(math.cos(a))   # arches, droops at the tip
            pts.append((x, y))
        for i, (x, y) in enumerate(pts[1:], 1):
            lx, ly = pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]
            d = math.hypot(lx, ly) or 1
            px, py = -ly / d, lx / d                         # across the frond
            leaf = 2 if i < length - 2 else 1
            for k in range(1, leaf + 1):
                c.put(x + px * k, y + py * k, 'I' if py * k > 0 else 'j')
                c.put(x - px * k, y - py * k, 'I' if -py * k > 0 else 'j')
            if i % 2 == 0 and leaf == 2:
                c.put(x + px * 2 - lx / d, y + py * 2 - ly / d, 'J' if py < 0 else 'j')
        for x, y in pts:
            c.put(x, y, 'i')
    return [('base', outline(c.g, 'i'))]


def thicket():
    """Brambles too thick to walk through: tangled dark puffs, thorny canes, a few berries."""
    c = Canvas(16, 24)
    for cx, cy, rx, ry in ((8, 15, 7, 7), (4, 18, 4, 4), (12, 18, 4, 4), (6, 11, 4, 4), (11, 11, 4, 4),
                           (8, 20, 6, 3)):
        c.ellipse(cx, cy, rx, ry, '7789')
    r = random.Random(81)
    for _ in range(4):                                   # canes arching out of the mass
        x, y = r.randint(3, 12), r.randint(9, 19)
        d = r.choice((1, -1))
        for i in range(4):
            c.put(x + i * d, y - (1 if i in (1, 2) else 0), 'U')
    for x, y in ((5, 13), (10, 16), (12, 12), (7, 19), (3, 18)):
        c.put(x, y, 'R')
        c.put(x, y + 1, 'r')
    return [('base', outline(c.g, 'm'))]


# ---------- woodpile: split logs stacked end on ----------
def woodpile():
    c = Canvas(16, 16)
    for cx, cy in ((3, 12.5), (8, 12.5), (13, 12.5), (5.5, 8.5), (10.5, 8.5), (8, 4.5)):
        for y in range(16):
            for x in range(16):
                d = math.hypot(x - cx + .5, y - cy + .5)
                if d <= 2.6:
                    lit = (x - cx) + (y - cy) < -1
                    c.put(x, y, 'U' if d > 1.9 else ('z' if d < .8 else ('Z' if lit else 'X')))
    return [('base', outline(c.g, 'm'))]


# ---------- roofs, wall, window, door for the cottages ----------
def wall_plaster():
    """Plaster between dark timbers: a post in every tile, a rail across, a brace at each end."""
    frames = []
    for part, g in wall():
        for y in range(2, 12):
            if part == 'c':
                g[y][7], g[y][8] = 'U', 'u'
            if part == 'l':
                bx = 3 + (11 - y) // 2
                g[y][bx], g[y][bx + 1] = 'U', 'u'
            if part == 'r':
                bx = 11 - (11 - y) // 2
                g[y][bx - 1], g[y][bx] = 'U', 'u'
        for x in range(16):
            if g[6][x] in 'wx':
                g[6][x] = 'U'
                g[7][x] = 'u' if g[7][x] in 'wx' else g[7][x]
        frames.append((part, g))
    return frames


def window_flowers():
    """A window with green shutters and a box of flowers spilling over the sill."""
    g = [r[:] for r in window()[0][1]]
    shutter = {'d': 'h', 'V': 'G', 'Q': 'g'}
    for y in range(3, 10):
        for x in (1, 2, 13, 14):
            g[y][x] = shutter.get(g[y][x], g[y][x])
    rows = [
        ".mRoIWvjRoIvWjm.",
        ".mjRIjoIjWvIjRm.",
        ".mUnnnnnnnnnnUm.",
        "..mImmmmmmmmjm..",
        "...I........I...",
    ]
    for i, row in enumerate(rows):
        g[11 + i] = list(row)
    return [('base', g)]


def door_round():
    """An arched plank door in a stone frame, a ring for a handle, on a stone step. 16x24, like
    `door`: it rises 8 pixels into the wall row above."""
    g = grid(16, 24)
    cx, cy = 7.5, 9
    for y in range(2, 21):
        for x in range(16):
            dx, dy = x - cx, y - cy
            ring = math.hypot(dx, dy) if y < cy else abs(dx)
            if ring <= 4.6:                                   # the planks
                k = (x - 3) % 3
                g[y][x] = 'u' if k == 2 else ('n' if k == 0 and y > cy - 2 else 'U')
                if y == 21 - 1 or (y < cy + 1 and ring > 3.8):
                    g[y][x] = 'u'                            # shade under the arch
            elif ring <= 6.6:                                 # the stone frame
                stone = int((math.atan2(dy, dx) * 3) if y < cy else y // 3) % 2
                lit = dx + dy < -2
                g[y][x] = '5' if lit and stone else '4' if stone or lit else '3'
                if 5.8 < ring and not lit:
                    g[y][x] = '2'
    for y in (11, 17):                                        # iron straps
        for x in range(4, 11):
            if g[y][x] in 'nUu':
                g[y][x] = '2'
    g[14][10], g[15][10], g[14][9] = 'Y', 'y', 'y'           # the ring
    g = outline(g, 'm')
    g[21] = list('.m444444444444m.')
    g[22] = list('m45555555555554m')
    g[23] = list('m33333333333333m')
    return [('base', g)]


# ---------- sheep pen: woven hurdles between stakes ----------
def sheep_pen():
    def stake():
        g = grid(16, 16)
        g[1][6:10] = list('mmmm')
        for y in range(2, 13):
            g[y][5:11] = list('mnUUum')
        g[2][6:10] = list('SnUu')
        g[13][6:10] = list('mmmm')
        return g

    def hurdle(x0, x1):
        g = grid(16, 16)
        for x in range(x0, x1 + 1):
            g[3][x] = g[12][x] = 'm'
            for k, y in enumerate((4, 6, 8, 10)):
                over = ((x // 3) + k) % 2 == 0
                g[y][x] = 'Z' if over else 'X'
                g[y + 1][x] = 'X' if over else 'z'
        return g

    def run(y0, y1):
        g = grid(16, 16)
        for y in range(y0, y1 + 1):
            g[y][6:10] = list('mZXm')
        return g
    return [('post', stake()), ('n', run(0, 0)), ('e', hurdle(10, 15)), ('s', run(14, 15)),
            ('w', hurdle(0, 5))]


# ---------- Nell's jetty on the pond ----------
# A pier that runs east to west: boards laid along it, seen from above, a thin dark edge
# and a narrow beam along its front. The north side has a hand rail on posts standing on the deck's edge; the
# south side, in the water, piles with a rope slung between them. Both are fence pieces, so
# they join along the pier and end on a post. On the bank the planks rest on a stone abutment.
def planks(g, x0, x1):
    """Boards seen from above, laid along the jetty: four boards of 3 rows, pale on top, a
    dark seam under each, butt joints staggered with a nail either side; a thin dark edge
    above and a narrow beam face below."""
    r = random.Random(91)
    for x in range(x0, x1 + 1):
        g[0][x] = 'm'
        for k in range(4):
            y = 1 + 3 * k
            butt = (5 + 7 * k) % 16
            g[y][x], g[y + 1][x], g[y + 2][x] = 'n', 'n', 'U'
            if x == butt:
                g[y][x] = g[y + 1][x] = 'U'
            elif abs(x - butt) == 1 and r.random() < .7:
                g[y + 1][x] = 'u'                            # nails by the joint
            elif r.random() < .06:
                g[y][x] = 'Z'                                # a worn, sunlit patch
        g[13][x], g[14][x] = 'U', 'm'
        g[15][x] = '.'


def dock_h():
    g = grid(16, 16)
    planks(g, 0, 15)
    return [('base', g)]


def stones(g, x0, x1, y0, y1, seed):
    """A face of dressed stones, courses of 3 rows staggered, lit on top."""
    r = random.Random(seed)
    for cy in range(y0, y1 + 1, 3):
        off = r.randrange(5)
        for y in range(cy, min(cy + 3, y1 + 1)):
            for x in range(x0, x1 + 1):
                k = (x + off) % 5
                row = y - cy
                g[y][x] = '1' if k == 0 else ('4' if row == 0 else '3' if row == 1 else '2')
                if row == 0 and k == 1:
                    g[y][x] = '5'
        if r.random() < .6:
            g[cy][r.randint(x0, x1)] = 'j'                    # a fleck of moss


def dock_h_shore():
    """The landward end: the planks rest on a stone abutment, its top in flags, its face toward
    the viewer in coursed stone."""
    g = grid(16, 16)
    planks(g, 0, 7)
    for y in range(0, 12):
        for x in range(8, 16):
            flag = (x - 8) // 4 + (y // 4) * 2
            edge = (x - 8) % 4 == 3 or y % 4 == 3
            g[y][x] = '2' if edge else ('5' if (x + y) % 9 == 0 else '4' if flag % 3 else '3')
    for y in range(0, 16):
        g[y][8] = 'm'
    stones(g, 9, 15, 12, 15, 7)
    for x in range(8, 16):
        g[0][x] = 'm'
    for y in range(16):
        g[y][15] = 'm' if y else g[y][15]
    return [('base', g)]


def dock_rail():
    """North side: slim posts on the deck's edge and one thin hand rail across their tops."""
    post = grid(16, 16)
    post[6][6:10] = list('mmmm')
    post[7][6:10] = list('mnUm')
    for y in range(8, 16):
        post[y][6:10] = list('mnum')

    def rails(x0, x1):
        g = grid(16, 16)
        for x in range(x0, x1 + 1):
            g[6][x], g[7][x], g[8][x] = 'm', 'n', 'm'
        return g
    return [('post', post), ('n', grid(16, 16)), ('e', rails(10, 15)), ('s', grid(16, 16)),
            ('w', rails(0, 5))]


def dock_rope():
    """South side, in the water in front of the deck: piles with a rope slung between them."""
    post = grid(16, 16)
    for y in range(0, 11):
        post[y][6:10] = list('mnUu')
    post[0][6:10] = list('mmmm')
    post[1][6:10] = list('mSnU')
    post[11][5:11] = list('dmmmmd')
    post[12][6:10] = list('dddd')
    for y in range(0, 11):
        post[y][10] = 'm'

    def rope(x0, x1):
        g = grid(16, 16)
        for x in range(x0, x1 + 1):
            t = (x - x0) / max(1, x1 - x0)
            near = t if x0 > 8 else 1 - t                   # sag away from the pile
            y = 2 + round(2 * math.sin(near * math.pi / 2))
            g[y][x] = 'Z'
            g[y + 1][x] = 'z'
        return g
    return [('post', post), ('n', grid(16, 16)), ('e', rope(11, 15)), ('s', grid(16, 16)),
            ('w', rope(0, 5))]


def sprites():
    return [
        (TERRAIN, sprite_text('forest_floor', P, P, [('base', forest_floor())],
                              'Floor of the wood: loam and moss, fallen leaves and twigs, 64x64.')),
        (TERRAIN, sprite_text('tree_c', 32, 40, tree(4, puffs=OAK, shade=.2, blossoms=False),
                              'a dark, wide oak for the edge of the wood')),
        (TERRAIN, sprite_text('fern', 16, 16, fern(), 'a fern at the foot of the trees')),
        (TERRAIN, sprite_text('thicket', 16, 24, thicket(), 'brambles too thick to walk through')),
        (TOWN, sprite_text('woodpile', 16, 16, woodpile(), 'split logs stacked end on')),
        (STRUCTURES, sprite_text('roof_thatch', 16, 16, roof('thatch'),
                                 'Thatch: bundled straw in courses, a bound ridge, a thick eave. Frames as roof_red.')),
        (STRUCTURES, sprite_text('roof_slate', 16, 16, roof('grey'),
                                 'Grey slate in staggered courses. Frames as roof_red.')),
        (STRUCTURES, sprite_text('wall_plaster', 16, 16, wall_plaster(),
                                 'Plaster between dark timbers, a brace at each end: frames l c r.')),
        (STRUCTURES, sprite_text('window_flowers', 16, 16, window_flowers(),
                                 'Window with green shutters and a box of flowers.')),
        (STRUCTURES, sprite_text('door_round', 16, 24, door_round(),
                                 'Arched plank door in a stone frame; anchored like door.')),
        (STRUCTURES, sprite_text('sheep_pen', 16, 16, sheep_pen(),
                                 'Woven hurdles between stakes: frames post n e s w, like fence.')),
        (TOWN, sprite_text('dock_h', 16, 16, dock_h(),
                           'A jetty running east to west: pale boards laid along it, a thin dark edge.')),
        (TOWN, sprite_text('dock_h_shore', 16, 16, dock_h_shore(),
                           'its landward end: the planks rest on a stone abutment')),
        (TOWN, sprite_text('dock_rail', 16, 16, dock_rail(),
                           'Thin hand rail on slim posts, north of dock_h: frames post n e s w, like fence.')),
        (TOWN, sprite_text('dock_rope', 16, 16, dock_rope(),
                           'Piles in the water south of dock_h, a rope slung between: frames as fence.')),
    ]
