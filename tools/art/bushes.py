"""Low bushes for the edge of a wood, where a tree would hide a lamp, a person or a chest:

    bush_a .. bush_f   20x16   18 px wide, 10 to 14 px tall, anchored bottom-centre

Each is a few round lobes run together, lit from the top left, darker along the bottom, outlined
in m on the right and bottom and in 7 on the top and left. Shapes: round, low and wide, two lobes,
two tall dark leaves (bush_d, the only one over 12 px), bumpy, a tuft. A cell takes two, one
behind the other, so they overlap their neighbours as the trees do. No berries: a bush must not
read as something to pick up. Canopy greens only (7 8 9 0) and m. Standard library only."""
import math
import random

from common import sprite_text

OUT = 'assets/sprites/tiles/bushes.sprite'
W, H = 20, 16

# lobes (centre x, centre y, radius) and tall leaves (column, top row)
SHAPES = {
    'bush_a': ([(10, 8.5, 6.0), (5.2, 10.6, 4.4), (14.8, 10.6, 4.4), (10, 11.5, 5.6)], []),
    'bush_b': ([(4.6, 10.8, 3.8), (10, 9.6, 4.6), (15.4, 10.8, 3.8), (10, 12, 5.8)], []),
    'bush_c': ([(6, 9.2, 4.8), (13.6, 8.6, 5.0), (10, 12, 5.4), (3.6, 12, 2.8), (16.6, 12, 2.6)], []),
    'bush_d': ([(9, 9.6, 5.2), (14.6, 10.8, 4.2), (4.6, 11.4, 3.8), (10, 12.2, 5.6)], [(6, 2), (13, 1)]),
    'bush_e': ([(4.8, 10.6, 3.8), (9.6, 8.4, 4.0), (14.8, 10.2, 3.9), (10, 12.2, 5.4), (16.8, 12.4, 2.4)], []),
    'bush_f': ([(10, 6.8, 3.6), (10, 9.6, 4.8), (5.6, 11.2, 4.2), (14.4, 11.2, 4.2), (10, 12.4, 5.2)], []),
}


def inside(lobes, x, y):
    return any((x + .5 - cx) ** 2 + (y + .5 - cy) ** 2 <= r * r for cx, cy, r in lobes)


def bush(lobes, leaves, seed):
    rnd = random.Random(seed)
    g = [['.'] * W for _ in range(H)]
    for y in range(H - 1):
        for x in range(1, W - 1):
            if inside(lobes, x, y):
                g[y][x] = 'F'
    for y in range(H):                     # shade from the nearest lobe: light top left, dark bottom right
        for x in range(W):
            if g[y][x] != 'F':
                continue
            d, cx, cy, r = min((math.hypot(x + .5 - cx, y + .5 - cy) / r, cx, cy, r)
                               for cx, cy, r in lobes if math.hypot(x + .5 - cx, y + .5 - cy) <= r)
            lx, ly = (x + .5 - cx) / r, (y + .5 - cy) / r
            light = -(lx * .6 + ly * .8) + .15 - d * .25 + rnd.uniform(-.18, .18)
            g[y][x] = '0' if light > .62 else '9' if light > .12 else '8' if light > -.38 else '7'
    for x in range(W):                     # the bottom two rows of every column in shade
        col = [y for y in range(H) if g[y][x] != '.']
        for y in col[-2:]:
            g[y][x] = '7'
    filled = lambda x, y: 0 <= x < W and 0 <= y < H and g[y][x] != '.'
    out = [row[:] for row in g]
    for y in range(H):
        for x in range(W):
            if not filled(x, y):
                continue
            if not filled(x, y + 1) or not filled(x + 1, y):
                out[y][x] = 'm'
            elif not filled(x, y - 1) or not filled(x - 1, y):
                out[y][x] = '7'
    for lx, top in leaves:                 # a dark blade from the crown up, its tip leaning out
        crown = min(y for y in range(H) if out[y][lx] != '.')
        lean = -1 if lx < W // 2 else 1
        for y in range(top, crown + 1):
            x = lx + (lean if y == top else 0)
            out[y][x] = 'm' if y == top else '7'
            if y > top:
                out[y][x - lean] = '8' if y > top + 1 else '7'
    return [''.join(r) for r in out]


def sprites():
    out = []
    for i, (name, (lobes, leaves)) in enumerate(SHAPES.items()):
        note = __doc__.split('\n\n')[0] if i == 0 else None
        out.append((OUT, sprite_text(name, W, H, [('base', bush(lobes, leaves, 11 + i))], note)))
    return out
