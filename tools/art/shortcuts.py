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


# The hatch, seen from above: four planks, each a pixel off its neighbours at the ends, so the
# lid is not a clean box. (first x, last x, top y, bottom y) of each plank.
PLANKS = [(2, 4, 8, 13), (5, 7, 7, 13), (8, 10, 8, 14), (11, 13, 7, 13)]
HINGES = (4, 11)                                                  # on the far edge


def lid(g, flip=False):
    """The cells of the lid (or of the hole it covers), and the slit of shade round them."""
    cells = set()
    for x0, x1, y0, y1 in PLANKS:
        for x in range(x0, x1 + 1):
            for y in range(y0, y1 + 1):
                cells.add((x, y))
    if flip:                                                      # turned over on its hinges, lying behind
        cells = {(x, 13 - y) for x, y in cells if 13 - y >= 1}
    for x, y in cells:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            if (x + dx, y + dy) not in cells:
                put(g, x + dx, y + dy, 'K')
    return cells


def hatch_shut():
    """A hatch of old planks flush with the floor: a dark slit all round, worn boards a little out
    of true, two hinges on the far edge and an iron ring. No sides, no shadow: it lies in the floor."""
    g = dungeon('dfloor', 'v0')
    cells = lid(g)
    for x, y in cells:
        col = next(x - x0 for x0, x1, _, _ in PLANKS if x0 <= x <= x1)
        g[y][x] = 'u' if col == 2 else 'U'
    for x, y in ((3, 10), (6, 12), (9, 9), (12, 10)):
        g[y][x] = 'z'                                               # worn spots
    for hx in HINGES:                                               # strap hinges from the far edge
        top = min(y for x, y in cells if x == hx)
        g[top][hx], g[top + 1][hx], g[top][hx + 1] = '3', '2', '2'
    g[11][7], g[11][8], g[12][7], g[12][8] = '3', '4', '2', '3'     # the ring, in its worn hollow
    return g


def hatch_open():
    """The same hatch open: the lid turned over on its hinges and lying behind, its underside up
    (two battens and a brace); the hole black, the top two rungs of a rope ladder catching the
    light before the dark takes them."""
    g = dungeon('dfloor', 'v0')
    hole = lid(g)
    for x, y in hole:
        g[y][x] = 'K'
    for x, y in hole:                                               # the far wall of the shaft, then black
        if (x, y - 1) not in hole:
            g[y][x] = '1'
    under = lid(g, flip=True)
    for x, y in under:
        col = next(x - x0 for x0, x1, _, _ in PLANKS if x0 <= x <= x1)
        g[y][x] = 'u' if col == 2 else 'U'
    for x, y in under:
        if y in (2, 5) or (y in (3, 4) and x in (9 - 2 * (y - 3), 8 - 2 * (y - 3))):
            g[y][x] = 'z'                                           # battens and the brace
    for hx in HINGES:
        g[6][hx] = '3'                                              # hinges at the turn
    for x, k in ((5, 'e'), (10, 'z')):                              # the ladder's rails, into the dark
        for y, kk in ((7, k), (8, k), (9, 'z'), (10, 'z'), (11, 'u'), (12, 'u')):
            if (x, y) in hole:
                g[y][x] = kk
    for y, k in ((8, 'n'), (10, 'U'), (12, 'u')):                   # three rungs, each dimmer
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


def plate(keys, face='2', rim=None):
    g = dungeon('rune_plate', 'f0')
    for y in range(4, 12):
        for x in range(4, 12):
            g[y][x] = rim if rim and (x == 4 or y == 4) else '3' if (x == 4 or y == 4) else face
    for dy, r in enumerate(MARK):
        for dx, k in enumerate(r):
            if k != '.':
                g[5 + dy][5 + dx] = keys[k]
    return g


def plate_cold():
    """A shortcut plate asleep: the ring and the eye cut in grey stone, no light in them."""
    return plate({'o': '1', 'e': '1', 'c': '3'})


def plate_lit(step):
    """The plate awake, in sea-teal light: f0 the ring and the eye lit, f1 a little brighter."""
    if step == 0:
        return plate({'o': 'T', 'e': 'T', 'c': 'C'}, face='t', rim='T')
    return plate({'o': 'T', 'e': 'C', 'c': 'W'}, face='t', rim='C')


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
