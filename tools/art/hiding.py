"""Hiding places for Thornwick's secrets, each full (something waits inside, a glint on it) and
_empty (only the dark), for a tile to swap when the player takes what was hidden:

    pot_old       16x16  an old clay pot at the nook, chipped at the rim, moss on its shoulder
    tree_hollow   about 54x64  an old oak at the clearing, a hollow in its thick trunk
    log_hollow    16x16  a hollow log by the woodpile, lying, its open end turned to the viewer

Outlined in m and lit from the top left like the other objects. Standard library only."""
import math

from common import outline, sprite_text, stamp, sway
from objects import TREE_S, leafy, tall
from shapes import Canvas

OUT = 'assets/sprites/tiles/hiding.sprite'


def pouch(c, cx, cy):
    """A little leather pouch tied at the neck, one glint of light on it."""
    c.rows(cx - 2, cy - 3, ['..Y..', '.nUu.', 'nnUUu', 'nUUUu', '.uuu.'])
    c.put(cx - 1, cy - 1, 'W')


def pot_old(full):
    c = Canvas(16, 16)
    c.ellipse(8, 10.5, 6.2, 5, ['u', 'M', 'N', 'q'], bias=.15)                 # the belly, old clay
    for x in range(4, 12):                                                   # the neck
        c.put(x, 5, 'M'); c.put(x, 6, 'N' if x < 9 else 'M')
    for x in range(3, 13):                                                   # the rim, chipped on the right
        if x not in (10, 11):
            c.put(x, 3, 'q' if x < 7 else 'N')
        c.put(x, 4, 'u')                                                     # the dark mouth
    c.put(10, 4, 'K'); c.put(11, 4, 'K')
    for x, y in ((4, 7), (5, 7), (6, 7), (3, 8), (4, 8), (12, 9), (13, 10)):  # moss on the shoulder
        c.put(x, y, 'I' if (x + y) % 2 else '8')
    for x, y in ((9, 8), (10, 9), (10, 10), (11, 11), (11, 12)):             # a crack
        c.put(x, y, 'u')
    if full:
        c.rows(5, 1, ['.wx.', 'wwwx', '.xx.'])                                # a cloth stuffed in the mouth
    return c


# The old oak's crown: tree_c's lobes set five rows higher, so the trunk shows below it.
HOLLOW = [(16, 13, 11), (6, 17, 6), (26, 17, 6), (9, 10, 6), (23, 10, 6), (16, 7, 6),
          (8, 21, 6), (24, 21, 6), (16, 20, 6)]
ROOTS = ((-1, 7, 10, 3), (-1, 3, 5, 2), (1, 6, 8, 3), (1, 3, 4, 2), (1, 1, 2, 1))  # side, rise, reach, girth


def oak_foot(g, cx, s):
    """The old oak's trunk, about half as wide as its crown and lit on its left, and its short
    roots: straight wedges that taper into the ground, a few to a side and none alike, the
    ground showing between them."""
    H = len(g)
    spot = lambda x, y, n: (x * 73856093 ^ y * 19349663) % n == 0            # scattered, not in rows
    tw = round(15 * s)
    x0, x1 = round(cx - tw / 2), round(cx + tw / 2)
    for y in range(round(H - 20 * s), H):
        for x in range(x0, x1):
            t = (x - x0) / (x1 - x0 - 1)
            g[y][x] = 'n' if t < .25 else 'U' if t < .7 else 'u'
            if spot(x, y // 2, 7) and .2 < t < .85:
                g[y][x] = 'u'                                                # furrows in the bark
    for side, rise, reach, girth in ROOTS:
        edge = x0 if side < 0 else x1 - 1
        for i in range(reach + 1):
            t = i / reach
            x, foot = edge + side * i, H - 1 - rise * (1 - t)                 # its underside, down to the tip
            th = max(1, round(girth * (1 - t) + .4))
            for dy in range(th):
                y = round(foot) - dy
                g[y][x] = 'u' if dy == 0 else ('n' if side < 0 else 'U')


def tree_hollow(full, s=TREE_S):
    """The old oak at the clearing, drawn like the other trees: tree_c's crown set higher on a
    thick trunk with a hollow in it, a pouch inside while it is full."""
    g = leafy(4, puffs=HOLLOW, shade=.2, blossoms=False, s=s, foot=oak_foot, lift=5)
    H, W = len(g), len(g[0])
    hx, hy, rx, ry = W / 2 - .5 * s, H - 7.5 * s, 3.6 * s, 4.6 * s
    for y in range(H):                                                       # the hollow
        for x in range(W):
            if ((x + .5 - hx) / rx) ** 2 + ((y + .5 - hy) / ry) ** 2 <= 1:
                g[y][x] = 'K'
    for y in range(H):                                                       # its lit rim on the left
        for x in range(1, W):
            if g[y][x] == 'K' and g[y][x - 1] in 'nUu' and x < hx:
                g[y][x - 1] = 'Z'
    if full:                                                                 # a pouch tucked in, a glint on it
        stamp(g, round(hx) - 2, round(hy + 2.5 * s) - 3, ['..Y..', '.nUu.', 'nnUUu', 'nUUUu', '.uuu.'])
        g[round(hy + 2.5 * s) - 1][round(hx) - 1] = 'W'
    return g


def log_hollow(full):
    c = Canvas(16, 16)
    for x in range(5, 15):                                                   # the log lying east to west, round
        for y in range(5, 15):
            if x == 14 and y in (5, 14):
                continue
            c.put(x, y, 'n' if y < 7 else 'U' if y < 12 else 'u')
    for x in (8, 11):                                                        # cracks in the bark
        c.put(x, 8, 'u'); c.put(x + 1, 9, 'u')
    c.put(9, 5, 'I'); c.put(10, 5, '8'); c.put(13, 6, 'I')                   # moss on its back
    c.ellipse(5, 9.5, 3.8, 5, ['U', 'X', 'Z'], bias=.2)                      # its open end, turned to us, the rings
    c.ellipse(5.2, 9.7, 2.4, 3.4, ['K'])                                     # the hollow
    if full:
        c.rows(4, 9, ['.Y.', 'nUu', 'nUu', '.u.'])                           # a pouch tucked in
        c.put(4, 10, 'W')
    return c


def sprites():
    out = []
    for i, (fn, w, h) in enumerate(((pot_old, 16, 16), (tree_hollow, 32, 40), (log_hollow, 16, 16))):
        note = __doc__.split('\n\n')[0].replace('"""', '') if i == 0 else None
        for full, name in ((True, fn.__name__), (False, fn.__name__ + '_empty')):
            if fn is tree_hollow:                                            # its crown moves in the wind
                frames = sway(fn(full), round(10 * TREE_S), round(4 * TREE_S), 'm')
                out.append((OUT, tall(name, frames, note if full else None)))
                continue
            frames = [('base', outline(fn(full).g, 'm'))]
            out.append((OUT, sprite_text(name, w, h, frames, note if full else None)))
    return out
