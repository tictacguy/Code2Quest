"""Hiding places for Thornwick's secrets, each full (something waits inside, a glint on it) and
_empty (only the dark), for a tile to swap when the player takes what was hidden:

    pot_old       16x16  an old clay pot at the nook, chipped at the rim, moss on its shoulder
    tree_hollow   32x40  an old oak at the clearing, a hollow in its thick trunk
    log_hollow    16x16  a hollow log by the woodpile, lying, its open end turned to the viewer

Outlined in m and lit from the top left like the other objects. Standard library only."""
import math

from common import outline, sprite_text, sway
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


def tree_hollow(full):
    c = Canvas(32, 40)
    for cx, cy, rx, ry in ((16, 10, 13, 9), (8, 14, 7, 6), (24, 13, 7.5, 6.5)):   # the crown
        c.ellipse(cx, cy, rx, ry, ['7', '8', '9', '0'], bias=.1)
    for y in range(20):                                                      # leaves: tufts a step darker
        for x in range(32):
            k = c.get(x, y)
            if k in ('9', '0', '8') and (x * 7 + y * 13) % 11 == 0:
                c.put(x, y, {'0': '9', '9': '8', '8': '7'}[k])
                c.put(x + 1, y, {'0': '9', '9': '8', '8': '7'}[k])
    for y in range(17, 40):                                                  # the thick old trunk, flaring at the foot
        d = max(0, y - 32)
        x0 = 10 - d * 1.5 - (1 if y >= 37 else 0)                           # roots: one spreads wide on the left,
        x1 = 22 + d * 0.6 + (2 if y >= 38 else 0)                            # a short one and a knuckle on the right
        for x in range(int(x0), int(math.ceil(x1))):
            t = (x - x0) / max(1, x1 - x0)
            c.put(x, y, 'n' if t < .25 else 'U' if t < .7 else 'u')
            if (x * 3 + y) % 7 == 0 and .2 < t < .8:
                c.put(x, y, 'u')                                             # furrows in the bark
    for x in range(9, 24):                                                   # the crown's shadow on the trunk
        if c.get(x, 17) != '.':
            c.put(x, 17, 'u')
    c.ellipse(15.5, 28, 3.6, 5, ['K'])                                       # the hollow
    for y in range(23, 34):                                                  # its lit rim on the left, dark on the right
        for x in range(10, 21):
            if c.get(x, y) == 'K' and c.get(x - 1, y) not in ('K', '.') and x < 15:
                c.put(x - 1, y, 'Z')
    if full:
        pouch(c, 15, 31)
    for x, y in ((6, 38), (11, 37), (20, 37), (24, 39), (25, 39)):           # root furrows
        c.put(x, y, 'u')
    return c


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
                frames = sway(fn(full).g, 10, 4, 'm')
            else:
                frames = [('base', outline(fn(full).g, 'm'))]
            out.append((OUT, sprite_text(name, w, h, frames, note if full else None)))
    return out
