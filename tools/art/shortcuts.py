"""The dungeons' shortcuts, 16x16, drawn on the stones of dungeon.sprite.

  hatch_shut, hatch_open
             the goblin king's way out, seen from the warren's first gallery: a hatch of planks
             set in the floor, shut and stuck; then stood open on its hinge over a black hole,
             the top of a rope ladder hooked on the rim.
  rope_shaft, rope_shaft_down
             the same way seen from the king's hall: an arched mouth in the back wall over a dark
             chute, the ladder rolled up high in it; then let down to the floor.
  rune_plate_cold, rune_plate_lit
             the twin plates of the archive: a ring with the black door's lantern eye inside it,
             cut in grey stone and still; then awake in sea-teal light, two frames that pulse.

The floor, the wall face and the plate come from dungeon.sprite, so the pieces stay in step
with the stones round them.
"""
import os

from common import ROOT, sprite_text

OUT = 'assets/sprites/tiles/shortcuts.sprite'
N = 16


def dungeon(name, frame):
    """The rows of one frame of a hand-drawn sprite in dungeon.sprite."""
    rows, cur, fr = [], None, None
    with open(os.path.join(ROOT, 'assets/sprites/tiles/dungeon.sprite')) as fh:
        for line in fh:
            line = line.rstrip('\n')
            if line.startswith('sprite '):
                cur, fr = line.split()[1], None
            elif line.startswith('frame '):
                fr = line.split()[1]
            elif cur == name and fr == frame and line and not line.startswith(('size', '#')):
                rows.append(list(line))
    assert len(rows) == N, (name, frame)
    return rows


def put(g, x, y, k):
    if 0 <= x < N and 0 <= y < N:
        g[y][x] = k


# The hatch is a slab of the floor made of wood: as big as the cell nearly, lit a tone along its
# top and left edges and in a dark slit along its bottom and right, as the stone slabs are. Its
# planks run across in a grey-brown close to the stone.
HX0, HX1, HY0, HY1 = 1, 14, 2, 14
SEAMS = (5, 8, 11)                                                # between the planks
JOINTS = {4: 9, 7: 4, 10: 11, 13: 6}                              # a butt joint in each plank, staggered


def boards(g, y0, y1, flip=False):
    """Planks across from y0 to y1, grey-brown on top and in shade below, the seams dark, a
    butt joint in each."""
    for y in range(y0, y1 + 1):
        row = (y1 - (y - y0)) if flip else y
        lower = (row + 1) in SEAMS or row == HY1 - 1                 # each plank's lower half in shade
        for x in range(HX0 + 1, HX1):
            g[y][x] = '2' if lower else 'z'
        if row in SEAMS:
            for x in range(HX0 + 1, HX1):
                g[y][x] = '1'
        elif row in JOINTS:
            g[y][JOINTS[row]] = '1'
    return g


def hatch_shut():
    """The goblin king's hatch, shut: a wooden slab in the floor, an iron ring in the middle."""
    g = dungeon('dfloor', 'v0')
    boards(g, HY0 + 1, HY1 - 1)
    for x in range(HX0, HX1 + 1):
        g[HY0][x] = '3'                                             # the lit top edge
        g[HY1][x] = 'K'                                             # the slit below
    for y in range(HY0, HY1 + 1):
        g[y][HX0] = '3' if y < HY1 else 'K'                         # the lit left edge
        g[y][HX1] = 'K'                                             # the slit on the right
    for x, y in ((4, 6), (11, 9), (6, 12), (10, 3)):
        g[y][x] = '2'                                               # worn spots in the boards
    for (x, y), k in zip(((7, 7), (8, 7), (6, 8), (9, 8), (7, 9), (8, 9)), '443322'):
        g[y][x] = k                                                 # the iron ring
    g[8][7] = g[8][8] = 'z'
    return g


def hatch_open():
    """The same hatch open: the lid turned up over its far edge, the same boards; below it the
    hole, black, with the top two rungs of a rope ladder."""
    g = dungeon('dfloor', 'v0')
    top = 8                                                         # the far rim of the hole
    boards(g, HY0 - 1, top - 2, flip=True)                          # the lid's underside, standing up
    for x in range(HX0, HX1 + 1):
        g[HY0 - 2][x] = '3'                                         # its edge, lit
        g[top - 1][x] = '2'                                         # its foot, in shade
    for y in range(HY0 - 2, top):
        g[y][HX0] = '3'
        g[y][HX1] = '2'
    for x in (3, 12):                                               # the battens under the lid
        for y in range(HY0 - 1, top - 1):
            g[y][x] = '2'
    for y in range(top, HY1 + 1):                                   # the hole, black under its far wall
        for x in range(HX0, HX1 + 1):
            g[y][x] = '1' if y == top or x == HX0 else 'K'
    for x in (5, 10):                                               # the ladder's rails, into the dark
        for y, k in ((top, 'z'), (top + 1, 'z'), (top + 2, '2'), (top + 3, '2'), (top + 4, '1')):
            g[y][x] = k
    for y, k in ((top + 1, 'z'), (top + 3, '2')):                   # two rungs, the second dimmer
        for x in range(6, 10):
            g[y][x] = k
    return g


SX0, SX1 = 3, 12                                                     # the shaft's mouth in the wall


def shaft(down):
    """An arched mouth in the wall face over a dark chute; the ladder rolled up high, or let down."""
    g = dungeon('dwall_face', 'base')
    for y in range(15):
        for x in range(SX0, SX1 + 1):
            edge = x in (SX0, SX1) or y == 0 or (y == 1 and x in (SX0 + 1, SX1 - 1))
            g[y][x] = 'K' if edge else '1' if y < 6 or x < SX0 + 3 else '2' if x > SX1 - 2 else 'K'
    for y in range(1, 15):
        g[y][SX0 - 1] = '4' if y % 4 else '3'                         # dressed stones round the mouth
        g[y][SX1 + 1] = '3' if y % 4 else '2'
    for x in range(SX0 + 1, SX1):
        g[15][x] = '2'                                                # its sill on the floor
    if down:
        for y in range(1, 15):
            g[y][5], g[y][10] = 'e', 'z'
            if y % 3 == 2:
                for x in range(6, 10):
                    g[y][x] = 'n' if y > 4 else 'U'
        for x, k in ((4, 'z'), (5, 'E'), (6, 'e'), (9, 'e'), (10, 'E'), (11, 'z')):
            g[15][x] = k                                              # the slack on the sill
    else:
        roll = ['.eEEEEe.', 'eEnEnEne', 'zeUeUeUz', '.zzzzzz.']        # rolled on itself, rung ends out
        for dy, r in enumerate(roll):
            for dx, k in enumerate(r):
                if k != '.':
                    g[2 + dy][SX0 + 1 + dx] = k
        g[1][5] = g[1][10] = 'z'                                      # the cords that hold it up
    return g


# The plates' mark, on the 7x7 face inside the plate's rim: a ring, and inside it the lantern
# eye of the black door, a small ring round a bright pupil. o: ring, e: eye, c: pupil.
MARK = ['..ooo..',
        '.o...o.',
        'o..e..o',
        'o.ece.o',
        'o..e..o',
        '.o...o.',
        '..ooo..']


def plate(keys):
    g = dungeon('rune_plate', 'f0')
    for y in range(4, 12):
        for x in range(4, 12):
            g[y][x] = '3' if x == 4 or y == 4 else '2'
    for dy, r in enumerate(MARK):
        for dx, k in enumerate(r):
            if k != '.':
                g[5 + dy][5 + dx] = keys[k]
    return g


def plate_cold():
    """A shortcut plate asleep: the ring and the eye cut in grey stone, no light in them."""
    return plate({'o': '1', 'e': '1', 'c': '3'})


def plate_lit(step):
    """The same plate awake: its ring lit sea-teal and at its heart a round point of light, a soft
    3x3, a full point in f0, its corners dimmer in f1, which is a little brighter."""
    corner, side, heart = ('T', 'T', 'D') if step == 0 else ('T', 'D', 'W')
    g = plate({'o': 'T', 'e': side, 'c': heart})
    for dx in (-1, 1):
        for dy in (-1, 1):
            g[8 + dy][8 + dx] = corner
    return g


def sprites():
    return [
        (OUT, sprite_text('hatch_shut', N, N, [('base', hatch_shut())],
                          'The goblin king\'s hatch, flush with the warren\'s floor, shut and stuck: worn planks,\n'
                          'two hinges, a ring.')),
        (OUT, sprite_text('hatch_open', N, N, [('base', hatch_open())],
                          'The same hatch open: the lid turned over behind it, a black hole, two rungs of a ladder.')),
        (OUT, sprite_text('rope_shaft', N, N, [('base', shaft(False))],
                          'The way up from the king\'s hall, on the wall face row: an arched mouth, the ladder rolled\n'
                          'up high in the chute.')),
        (OUT, sprite_text('rope_shaft_down', N, N, [('base', shaft(True))],
                          'The same shaft with the ladder let down to the floor.')),
        (OUT, sprite_text('rune_plate_cold', N, N, [('base', plate_cold())],
                          'A shortcut plate before it wakes: a ring and a lantern eye cut in grey stone, still.')),
        (OUT, sprite_text('rune_plate_lit', N, N, [(f'f{i}', plate_lit(i)) for i in range(2)],
                          'The plate awake in sea-teal light; f0 f1 pulse, f1 a little brighter. No glow: the\n'
                          'engine\'s light is warm.')),
    ]
