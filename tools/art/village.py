"""Pieces for the villages, written whole into assets/sprites/tiles/village.sprite:

    tree_dark_a .. _e, tree_gold_a .. _e   the summer trees a, b, d, e of objects.py in two more
                       greens, a deep one and a yellowing one, so a clump is not all one colour
    garden_soil        dug earth in low ridges, 64x64 ground
    garden_cabbages, garden_turnips, garden_onions _a _b   planted on the ridges, two layouts each
    garden_canes_a/b   beans climbing a row of crossed canes; cells side by side join into one row

The two tints use keys the canopy keys never meet at night (canopy turns rose there): the deep
one the pine greens, the gold one leaf green up to gold. Standard library only."""
import math
import random

from common import bayer, sprite_text
from objects import BROAD, LOPSIDED, TALL, tall, tree

WHOLE_FILES = True
OUT = 'assets/sprites/tiles/village.sprite'
P = 64

DARK = {'7': 'g', '8': 'G', '9': 'I', '0': 'h'}
GOLD = {'7': 'G', '8': 'hy', '9': 'HY', '0': 'L'}              # two keys: one pixel of each, in checks
TREES = (('a', lambda: tree(1)), ('b', lambda: tree(2, ('L', 'Y'), puffs=LOPSIDED)),
         ('d', lambda: tree(5, puffs=TALL, shade=.1, blossoms=False, wind=(16, 6))),
         ('e', lambda: tree(6, puffs=BROAD, shade=.15, blossoms=False, wind=(14, 10))))


def tint(frames, keys):
    return [(name, [[keys.get(c, c)[(x + y) % len(keys.get(c, c))] for x, c in enumerate(row)] for y, row in enumerate(g)]) for name, g in frames]


def soil():
    """Ridges eight pixels apart, two to a tile, a little uneven: a lit crown, a dark furrow."""
    r = random.Random(171)
    g = [['U'] * P for _ in range(P)]
    for x in range(P):
        w = round(.7 * math.sin(math.tau * 2 * x / P) + .5 * math.sin(math.tau * 5 * x / P + 1))
        for y in range(P):
            k = (y - w) % 8
            g[y][x] = 'z' if k in (1, 2) or k == 3 and bayer(x, y) < .5 else 'u' if k == 7 or k == 6 and bayer(x, y) < .4 else 'U'
    for _ in range(70):                            # clods and a few pale stones
        x, y = r.randrange(P), r.randrange(P)
        g[y][x] = r.choice('XuuU')
        g[y][(x + 1) % P] = 'u' if g[y][x] == 'X' else g[y][x]
    return g


CABBAGE = ['...iiii..', '..ijJJji.', '.ijJJjjIi', 'iIjJjJjIi', 'ijIjjJIIi', 'iIjIjIjIi', '.iIIIIIi.', '..uuuuu..']
TURNIP = ['.j...j.', '.Ij.jI.', 'iIIjIIi', '.iIIIi.', '..vWv..', '..PWv..', '..uuu..']
ONION = ['..J....', '..j.J..', '.Ij.j..', '..IjI..', '..IjI..', '..nEn..', '..uuu..']


def greens(rows, spots):
    """A cell of plants, each at its own spot, so no two rows line up like a grid."""
    g = [['.'] * 16 for _ in range(16)]
    for x0, y0 in spots:
        for j, row in enumerate(rows):
            for i, c in enumerate(row):
                if c != '.' and y0 + j < 16 and x0 + i < 16:
                    g[y0 + j][x0 + i] = c
    return g


BIG = {'a': ((0, 0), (7, 8)), 'b': ((6, 1), (0, 8))}
SMALL = {'a': ((1, 1), (9, 0), (4, 9)), 'b': ((5, 1), (0, 9), (9, 8))}


def canes(seed, flower):
    """16x24. Two pairs of canes crossed at the top and tied to a rail, beans climbing them."""
    r = random.Random(seed)
    g = [['.'] * 16 for _ in range(24)]
    for x in range(16):
        g[4][x] = 'n'
        g[5][x] = 'U'
    for cx in (4, 12):
        for s in (-1, 1):
            for y in range(1, 23):
                x = round(cx + s * (y - 4) * .19)
                if 0 <= x < 16:
                    g[y][x] = 'n' if s < 0 else 'U'
    leaf = ['.Jj.', 'JjII', '.Ii.']
    for y in range(21, 4, -1):                     # leaves up both canes, thinning to the top
        for cx in (4, 12):
            for s in (-1, 1):
                if r.random() < .28 + (y - 4) * .02:
                    x = round(cx + s * (y - 4) * .19) - 2 + r.choice((0, 0, 1))
                    for j, row in enumerate(leaf):
                        for i, c in enumerate(row if s < 0 else row.replace('J', 'j').replace('jj', 'jI')):
                            if c != '.' and 0 <= x + i < 16:
                                g[y - 1 + j][x + i] = c
    for x in range(1, 16):                         # the shade they stand in
        if g[22][x] != '.':
            g[23][x] = 'u'
    for _ in range(12):
        x, y = r.randrange(1, 15), r.randrange(6, 21)
        if g[y][x] in 'IjJ':
            g[y][x] = flower
    return g


def sprites():
    out = ['# Village pieces, drawn by tools/art/village.py.\n']
    for tone, keys, note in (('dark', DARK, 'the round summer trees in a deep green'),
                             ('gold', GOLD, 'the round summer trees turning yellow')):
        for i, (n, make) in enumerate(TREES):
            fr = tint(make(), keys)
            out.append(tall(f'tree_{tone}_{n}', fr, note if not i else None))
    out.append(sprite_text('garden_soil', P, P, [('base', soil())], 'dug earth in low ridges, two to a tile'))
    for n, rows, spots in (('cabbages', CABBAGE, BIG), ('turnips', TURNIP, SMALL), ('onions', ONION, SMALL)):
        for v in 'ab':
            out.append(sprite_text(f'garden_{n}_{v}', 16, 16, [('base', greens(rows, spots[v]))]))
    out.append(sprite_text('garden_canes_a', 16, 24, [('base', canes(4, 'o'))], 'beans on crossed canes'))
    out.append(sprite_text('garden_canes_b', 16, 24, [('base', canes(5, 'W'))]))
    return [(OUT, '\n'.join(out))]
