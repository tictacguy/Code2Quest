"""Inside Saltmere's boathouse (data/maps/boathouse.toml): the same boards and battens on a stone
footing as its front outside (tools/art/saltmere.py), with the same round windows.

  walls      shed_wall_top over shed_wall (frames l c r), shed_side_l/_r and shed_bottom seen from
             above with shed_corner_l/_r, shed_void for the dark outside a room that is not square
  overlays   shed_porthole, white with salt; shed_oars_l + shed_oars_r, a pair of oars on pegs

Standard library only."""
import math
from common import grid, sprite_text
import rooms
from rooms import speck

OUT = 'assets/sprites/tiles/shed.sprite'


def boards(x, y):
    """The back wall over two rows: boards and battens under a beam, on a footing of stones."""
    if y < 2:
        return 'K'
    if y < 6:                                                  # the beam the roof stands on
        return 'n' if y == 2 else 'u' if y == 5 else 'U'
    if y >= 27:                                                # the footing
        if y == 27:
            return '4'
        return '1' if y == 31 or (x + 5) % 8 == 0 else '3' if y < 30 else '2'
    b = x % 8
    if y in (6, 26) or b == 0:
        return 'K' if y == 6 else 'u'
    if b == 1:
        return 'n'
    if speck(x, y // 3, 73) > 0.96:
        return '3'                                             # silvered by salt
    return 'u' if speck(x // 2, y, 74) > 0.93 else 'U'


def porthole():
    """A round window, its glass white with salt: light comes in, nothing shows."""
    g = grid(16, 16)
    for y in range(16):
        for x in range(16):
            r = math.hypot(x - 7.5, y - 4.5)
            if r < 6:
                g[y][x] = 'K' if r > 5 else ('n' if x + y < 12 else 'U') if r > 3.9 else \
                    ('W' if x + y < 11 else '5' if x + y < 14 else '4')
    return g


def oars():
    """Two oars one over the other on pegs, blades at opposite ends. 32x16, cut in two."""
    g = grid(32, 16)
    for y0, flip in ((1, False), (6, True)):
        for x in range(2, 30):
            u = 31 - x if flip else x
            blade = u < 11
            for dy in range(4 if blade else 2):
                y = y0 + dy + (0 if blade else 1)
                g[y][x] = ('X' if dy == 0 else 'u' if dy == 3 else 'S' if dy == 1 else 'n') if blade \
                    else ('X' if dy == 0 else 'n')
            if u in (8, 9):
                for dy in range(4):
                    g[y0 + dy][x] = 'T' if dy < 3 else 't'     # the island's painted band
    for x in (13, 19):                                          # the pegs
        for y in (4, 9):
            g[y][x] = 'K'
    g = rooms.ink(g, 'K')
    return [r[:16] for r in g], [r[16:] for r in g]


def sprites():
    top, low = rooms.wall_pair(boards)
    left, right = oars()
    one = lambda g: [('base', g)]
    return [(OUT, sprite_text(n, 16, 16, f)) for n, f in (
        ('shed_wall_top', top), ('shed_wall', low),
        ('shed_side_l', rooms.wall_side('l')), ('shed_side_r', rooms.wall_side('r')),
        ('shed_bottom', rooms.wall_bottom()),
        ('shed_corner_l', rooms.wall_corner('l')), ('shed_corner_r', rooms.wall_corner('r')),
        ('shed_void', one([['K'] * 16 for _ in range(16)])),
        ('shed_porthole', one(porthole())),
        ('shed_oars_l', one(left)), ('shed_oars_r', one(right)))]
