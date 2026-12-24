"""The walls of a room as the player sees them from inside. The back wall and the walls across a
room show their face: the frames l c r. All the others are seen from above: a thin strip of one
colour with a clean ink edge. The engine picks the frame from the walls around (see "Walls of a
room" in docs/ART_GUIDE.md), so a map only says where a wall stands.

  side_l side_r          the outer walls, their strip against the floor and the dark outside beyond
  side_l_tee side_r_tee  the same where a face leaves them
  bottom                 the low south wall, its top and a little of its outer face
  bottom_l bottom_r      where it begins and ends beside a doorway
  corner_l corner_r      where an outer wall meets it
  bottom_tee             where a wall between two rooms comes down to it
  v v_top v_end          a wall between two rooms, its free north end, the face of its south end
  tee tee_l tee_r        the same with a face on both sides, only on the left, only on the right
  l_up c_up r_up         the upper cell of a face two cells high: its cornice and no footing
  l_low c_low r_low      the lower cell: its footing and no cornice, so the two read as one wall
  tee_up tee_l_up tee_r_up, tee_low tee_l_low tee_r_low
                         the tees against such a face

`rooms.sprites()` writes wall_stone; wall_wood is in objects.py and wall_ashlar in rooms.py.

Light from the top left. Standard library only."""
from common import grid, sprite_text

OUT = 'assets/sprites/tiles/structures.sprite'

# What a strip is made of: its lit edge, its one colour, its shaded edge; the lit and plain tones
# of the low wall's outer face and the ink between its pieces; how far apart those pieces are.
# `high` and `under` say which rows of the face c take the place of others where the face is two
# cells high: in the upper cell the footing goes, in the lower one the cornice.
WOOD = {'lit': 's', 'top': 'n', 'dark': 'U', 'face_lit': 'U', 'face': 'u', 'seam': 'm', 'step': 5,
        'high': {12: 10, 13: 11, 14: 8, 15: 3}, 'under': {0: 3, 1: 10, 2: 11}}
ASHLAR = {'lit': 'w', 'top': '5', 'dark': '4', 'face_lit': '4', 'face': '3', 'seam': '2', 'step': 8,
          'high': {8: 10, 9: 2, 14: 12, 15: 11}, 'under': {0: 2, 1: 10}}      # one green band, low
STONE = {'lit': '4', 'top': '3', 'dark': '2', 'face_lit': '2', 'face': '1', 'seam': 'K', 'step': 8,
         'high': {15: 12}, 'under': {0: 9, 1: 10, 2: 11, 3: 12}}

STONE_FACE = """
4444311144443111
3333311333333113
3111111131111111
1111111111111111
2422244322255422
5442232222544442
4432222222444432
2322244322243322
2222222222222222
2555422243222422
4444432333224432
2433322232222322
2222222222222222
2444443222444322
3333333223333322
1311111111311111
""".split()

V = (4, 11)                                   # a wall between rooms: its ink edges at x 4 and 11
SIDE = {'l': (9, 15), 'r': (0, 6)}            # an outer wall's, against the floor
CAP, FOOT = 4, 9                              # the low wall: its top ends at row 4, its face at 9


def strip(g, m, a, b, y0=0, y1=15):
    """A wall's top running north to south between the ink edges a and b."""
    for y in range(y0, y1 + 1):
        for x in range(a, b + 1):
            g[y][x] = ('m' if x in (a, b) else m['lit'] if x == a + 1 else
                       m['dark'] if x == b - 1 else m['top'])


def side(m, sd):
    g = grid(16, 16, 'K')
    strip(g, m, *SIDE[sd])
    return g


def low(m, x0=0, x1=15, end_l=False, end_r=False):
    """The low south wall from x0 to x1: ink, its top, ink, a band of its outer face, ink."""
    g = grid(16, 16, 'K')
    for x in range(x0, x1 + 1):
        g[0][x] = 'm'
        g[1][x] = m['lit']
        g[2][x] = g[3][x] = m['top']
        g[CAP][x] = 'm'
        for y in range(CAP + 1, FOOT):
            g[y][x] = m['seam'] if x % m['step'] == 2 else m['face_lit'] if y == CAP + 1 else m['face']
        g[FOOT][x] = 'm'
    for x, end in ((x0, end_l), (x1, end_r)):
        if end:
            for y in range(FOOT + 1):
                g[y][x] = 'm'
    return g


def corner(m, sd):
    a, b = SIDE[sd]
    g = low(m, a, 15, end_l=True) if sd == 'l' else low(m, 0, b, end_r=True)
    for x in range(a + 1, b):                                           # the side runs into it
        g[0][x] = m['lit'] if x == a + 1 else m['top']
        if sd == 'l' or x < b - 1:
            g[1][x] = g[0][x]
    if sd == 'l':
        g[2][a + 1] = g[3][a + 1] = m['lit']
    else:
        for y in range(4):
            g[y][b - 1] = m['dark']
    return g


def bottom_tee(m):
    g = low(m)
    a, b = V
    for x in range(a + 1, b):
        g[0][x] = m['lit'] if x == a + 1 else m['dark'] if x == b - 1 else m['top']
        g[1][x] = m['top']
    return g


def divider(m, face=None, left=False, right=False):
    """A wall between two rooms, a face joining it on the sides asked for."""
    a, b = V
    g = grid(16, 16)
    for y in range(16):
        for x in range(16):
            if (left and x < a) or (right and x > b):
                g[y][x] = face[y][x]
    strip(g, m, a, b)
    return g


def v_top(m):
    a, b = V
    g = divider(m)
    for x in range(a, b + 1):
        g[0][x] = 'm'
    for x in range(a + 1, b):
        g[1][x] = m['lit']
    return g


def v_end(m, face):
    """The strip stops at row 5; below, the wall's end as a face."""
    a, b = V
    g = divider(m)
    for x in range(a, b + 1):
        g[5][x] = 'm'
        for y in range(6, 16):
            g[y][x] = 'm' if x in (a, b) else face[y][x]
    return g


def swap_rows(g, rows):
    """g with the rows named in `rows` taken from other rows of it."""
    return [g[rows.get(y, y)][:] for y in range(16)]


def room(m, face):
    """The frames of a wall in a room beside `face`, its frames l c r."""
    c = face[1][1]
    out = [
        ('side_l', side(m, 'l')), ('side_r', side(m, 'r')),
        ('side_l_tee', side(m, 'l')), ('side_r_tee', side(m, 'r')),
        ('bottom', low(m)), ('bottom_l', low(m, end_l=True)), ('bottom_r', low(m, end_r=True)),
        ('corner_l', corner(m, 'l')), ('corner_r', corner(m, 'r')), ('bottom_tee', bottom_tee(m)),
        ('v', divider(m)), ('v_top', v_top(m)), ('v_end', v_end(m, c)),
    ]
    for tail, rows in (('', {}), ('_up', m['high']), ('_low', m['under'])):
        g = swap_rows(c, rows)
        out += [('tee' + tail, divider(m, g, True, True)), ('tee_l' + tail, divider(m, g, left=True)),
                ('tee_r' + tail, divider(m, g, right=True))]
        if rows:
            out += [(part + tail, swap_rows(f, rows)) for part, f in face]
    return out


def stone():
    """Coursed stone: the face, and its two ends inked."""
    c = [list(r) for r in STONE_FACE]
    left = [['m'] + r[1:] for r in c]
    right = [r[:15] + ['m'] for r in c]
    return [('l', left), ('c', c), ('r', right)]


def sprites():
    face = stone()
    return [(OUT, sprite_text('wall_stone', 16, 16, face + room(STONE, face),
                              'Coursed stone wall: the face l c r, then the frames of a room (tools/art/walls.py).'))]
