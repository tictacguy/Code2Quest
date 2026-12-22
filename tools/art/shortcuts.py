"""The dungeons' shortcuts, 16x16, drawn on the stones of dungeon.sprite.

  hatch_shut, hatch_open
             the goblin king's way out, seen from the warren's first gallery: a hatch of planks
             set in the floor, shut and stuck; then stood open on its hinge over a black hole,
             the top of a rope ladder hooked on the rim.
  rope_shaft, rope_shaft_down
             the same way seen from the king's hall: an arched mouth in the back wall over a dark
             chute, the ladder rolled up high in it; then let down to the floor.
  rune_plate_cold, rune_plate_lit
             the twin plates of the archive: today's rune_plate with its runes put out, grey and
             still; then the whole plate awake in sea-teal light, the runes as pale as the eye on
             the black door, two frames that pulse.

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


X0, X1, Y0, Y1 = 2, 13, 5, 14          # the hatch's frame in the floor, the same shut and open


def hatch_frame(g, lip=True):
    for x in range(X0, X1 + 1):
        put(g, x, Y0, 'K')
        put(g, x, Y1, 'K')
    for y in range(Y0, Y1 + 1):
        put(g, X0, y, 'K')
        put(g, X1, y, 'K')
    if lip:
        for x in range(X0 + 1, X1):
            put(g, x, Y0 - 1, '1')                                # the stone lip behind it, in shade


def hatch_shut():
    """Planks set flush in the floor, dull with dust, two iron bands, a ring pull: flat, so it
    reads as part of the floor and not as a chest."""
    g = dungeon('dfloor', 'v0')
    hatch_frame(g, lip=False)
    for y in range(Y0 + 1, Y1):
        for x in range(X0 + 1, X1):
            p = (x - X0 - 1) % 3                                   # planks three wide: wood, wood, seam
            g[y][x] = 'u' if p == 2 else 'z' if y == Y0 + 1 else 'U'
    for y in (Y0 + 2, Y1 - 2):
        for x in range(X0 + 1, X1):
            g[y][x] = '2'
        g[y][X0 + 2] = g[y][X1 - 2] = '3'                           # rivets
    for x, y in ((7, 8), (8, 8), (6, 9), (9, 9), (7, 10), (8, 10)):
        g[y][x] = '2'                                               # the ring, sunk in its groove
    return g


def hatch_open():
    """The lid stood up on its hinge, the hole black, the top of a rope ladder coming up out of it."""
    g = dungeon('dfloor', 'v0')
    hatch_frame(g)
    for y in range(Y0 + 1, Y1):
        for x in range(X0 + 1, X1):
            g[y][x] = 'K' if y > Y0 + 2 else '1'                     # the shaft's far wall, then dark
    for x in range(X0 + 1, X1):
        g[Y0 + 1][x] = '2'
    lid = ['.KKKKKKKKKK.',                                            # the lid's underside, standing up
           'KunUunUunUuK',
           'K3333333333K',
           'KUunUunUunUK',
           'K3333333333K']
    for dy, r in enumerate(lid):
        for dx, k in enumerate(r):
            if k != '.':
                put(g, X0 + dx, Y0 - 5 + dy, k)
    for y in range(Y0 + 1, Y1 + 1):                                  # the rails, hooked on the near rim
        for x, k in ((5, 'e'), (10, 'z')):
            g[y][x] = k if y < Y1 else 'E'
    for y, k in ((Y0 + 3, '2'), (Y0 + 6, 'U'), (Y0 + 8, 'n')):       # rungs, fading into the dark
        for x in range(6, 10):
            g[y][x] = k
    for x in (5, 10):
        put(g, x, Y1 + 1, '4')                                       # iron hooks over the lip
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


def plate_cold():
    """Today's rune plate with its runes put out: grey stone, still."""
    g = dungeon('rune_plate', 'f0')
    return [[{'t': '1', 'T': '1'}.get(k, k) for k in r] for r in g]


def plate_lit(step):
    """The plate awake: its face in sea-teal light, the runes pale, light on the floor round it."""
    g = dungeon('rune_plate', 'f1')
    core = 'W' if step == 0 else 'C'
    for y in range(4, 12):
        for x in range(4, 12):
            g[y][x] = {'2': 't', '3': 'T', 'T': 'C', 'C': core}.get(g[y][x], g[y][x])
    for x in range(3, 13):
        for y in (2, 13):
            if g[y][x] in '23':
                g[y][x] = '4' if step == 0 else '3'
    return g


def sprites():
    return [
        (OUT, sprite_text('hatch_shut', N, N, [('base', hatch_shut())],
                          'The goblin king\'s hatch in the warren\'s floor, shut and stuck: planks, iron bands,\n'
                          'a ring.')),
        (OUT, sprite_text('hatch_open', N, N, [('base', hatch_open())],
                          'The same hatch open: the lid stood up on its hinge, the top of a rope ladder in the hole.')),
        (OUT, sprite_text('rope_shaft', N, N, [('base', shaft(False))],
                          'The way up from the king\'s hall, on the wall face row: an arched mouth, the ladder rolled\n'
                          'up high in the chute.')),
        (OUT, sprite_text('rope_shaft_down', N, N, [('base', shaft(True))],
                          'The same shaft with the ladder let down to the floor.')),
        (OUT, sprite_text('rune_plate_cold', N, N, [('base', plate_cold())],
                          'A shortcut plate before it wakes: rune_plate with its runes put out, grey and still.')),
        (OUT, sprite_text('rune_plate_lit', N, N, [(f'f{i}', plate_lit(i)) for i in range(2)],
                          'The plate awake: sea-teal light, pale runes, f0 f1 pulse (glow).')),
    ]
