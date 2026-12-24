"""Thornwick's edge of the wood, its cottages and the shepherd's pen.

Ground: forest_floor (64x64). Objects: tree_c, fern, thicket, woodpile. Structures:
roof_thatch, roof_slate, wall_plaster, window_flowers, door_round, sheep_pen. Nell's jetty is
in bridges.py.
"""
import math
import random

from common import fbm, grid, outline, ramp_pick, sprite_text, stamp
from objects import roof, tall, tree, wall, window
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
    lit on top. It lies flat on the ground, so its ink is only on the shaded side, below and to
    the right, and the ribs and the rest of the edge are a mid green: a dark line all round made
    each fern a small dark W on the grass."""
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
            c.put(x, y, 'I')
    src = c.g
    g = [r[:] for r in src]
    for y in range(16):                                   # the edge: dark only on the shaded side
        for x in range(16):
            if src[y][x] != '.':
                continue
            n = [(dx, dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))
                 if 0 <= x + dx < 16 and 0 <= y + dy < 16 and src[y + dy][x + dx] != '.']
            if n:
                g[y][x] = 'i' if any(dx < 0 or dy < 0 for dx, dy in n) else 'I'
    return [('base', g)]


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


def sheep_pen_gored():
    """The pen's stake where a hurdle has been torn away: two pale gouges slanting the same way, as a pair
    of horns leaves them, and the splintered end of the hurdle below it."""
    frames = dict(sheep_pen())
    g = frames['post']
    for y0 in (3, 7):                                                # the gouges, one above the other
        for k in range(4):
            g[y0 + k][6 + k] = 'S'
            g[y0 + k + 1][6 + k] = 'K' if k < 2 else 'u'
    g[13][5:11] = list('mmZXmm')
    g[14][6:10] = list('mzXm')
    g[15][6:10] = list('.mm.')
    return list(frames.items())


def sprites():
    return [
        (TERRAIN, sprite_text('forest_floor', P, P, [('base', forest_floor())],
                              'Floor of the wood: loam and moss, fallen leaves and twigs, 64x64.')),
        (TERRAIN, tall('tree_c', tree(4, puffs=OAK, shade=.2, blossoms=False, wind=(14, 5)),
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
        (STRUCTURES, sprite_text('sheep_pen_gored', 16, 16, sheep_pen_gored(),
                                 'The stake by the gap in the pen, two horn marks in it: frames as sheep_pen.')),
    ]
