"""Reedholm's keep, inside: grey stone below and dark timber above, rushes on the floor, real
fire. Every wall is one cell thick and seen as the rest of the interiors are: a wall with floor to
its south shows its face, a wall running north-south shows only its top, a strip of the timber
plate down the middle of the cell with the floor on either side. All take the `wall` autotile
(frames l c r).

  walls      wall_keep, wall_keep_b, wall_keep_c   the face: the plate on top, dark boards, a sill
                                       beam, two courses of stone. b and c cut their boards and
                                       stones elsewhere: mix the three along a wall
             wall_keep_v               a north-south wall between two rooms, its top
             wall_keep_v_top           the same where its north end stands free (below a door)
             wall_keep_v_end           its south end, where floor lies below: the end's face
             wall_keep_tee             a face with a north-south wall going on south from it
             wall_keep_tee_w, wall_keep_tee_e
                                       a north-south wall with a face joining it from the west,
                                       from the east
             wall_keep_side_l, wall_keep_side_r
                                       the outer west and east walls, the dark outside beyond
             wall_keep_side_l_tee, wall_keep_side_r_tee
                                       the same where a face leaves them toward the room
             wall_keep_bottom, wall_keep_corner_l, wall_keep_corner_r, wall_keep_bottom_tee
                                       the outer south wall, low, its corners, and where a
                                       north-south wall meets it
  openings   keep_door                 an open door in a face, the leaf swung back
             keep_door_side            an open door in a north-south wall
             keep_door_in              the way out, in the south wall, seen from inside
             keep_arch_l, keep_arch_c, keep_arch_r
                                       an open arch three cells wide in a face
             keep_gate_l, keep_gate_c, keep_gate_r
                                       the great door, three cells, both oak leaves open
             keep_window, keep_window_b
                                       a tall light on the lake in a face, at night dark
                                       (overlays on the face)
             keep_window_side_l, keep_window_side_r
                                       a window in the outer west and east walls
  cloth      keep_banner               the lake's teal on the wall, a pale wave and border

Light from the top left. Standard library only."""
import math

from common import bayer, grid, sprite_text
from rooms import ink, put, rect, rows_at, speck

OUT = 'assets/sprites/tiles/keep.sprite'

UP = {'1': '2', '2': '3', '3': '4', '4': '5', '5': '5'}
DOWN = {'5': '4', '4': '3', '3': '2', '2': '1', '1': '1'}


def stones(g, x0, x1, y0, h, cuts, seed, edge='3'):
    """One course of rough stones across x0..x1, rows y0..y0+h-1, the last row the mortar. The
    stones at the two ends carry on into the next tile, so their tone is `edge` and no joint
    falls there. Each stone is lit along its top, shaded at its east end, its corners worn."""
    bounds = [x0 - 1] + list(cuts) + [x1 + 1]
    for i in range(len(bounds) - 1):
        a, b = bounds[i] + 1, bounds[i + 1] - 1
        if i in (0, len(bounds) - 2):
            tone = edge
        else:
            v = speck(a, y0, seed)
            tone = '4' if v > 0.75 else '2' if v < 0.25 else '3'
        for y in range(y0, y0 + h - 1):
            for x in range(a, b + 1):
                c = UP[tone] if y == y0 else tone
                if x == b and b != x1:
                    c = DOWN[c]
                if y > y0 and speck(x, y, seed + 3) > 0.9:
                    c = DOWN[c]                                         # a pit
                g[y][x] = c
            if b - a >= 2:
                if a != x0:
                    g[y0][a] = DOWN[tone]                               # worn corners
                if b != x1:
                    g[y0][b] = DOWN[tone]
        for x in range(a, b + 1):
            g[y0 + h - 1][x] = '1'
        if i < len(bounds) - 2:
            for y in range(y0, y0 + h):
                g[y][bounds[i + 1]] = '1'


# The face, 16 rows: the plate's top (0-1), its shadow (2), dark boards (3-7), the sill beam (8),
# stone (9-15). Where each kind cuts its boards and stones: never on the tile's edge, and the
# joints of one course well off those of the next.
CUTS = {'': ((4, 9, 13), (5, 12), (2, 9)),
        'b': ((2, 7, 11), (8,), (4, 11)),
        'c': ((5, 10), (3, 10), (6, 13))}


def face(kind='', w=16, x0=0):
    """The face of a wall, w wide; x0 shifts the boards and stones so a wide piece runs on."""
    g = grid(w, 16)
    boards, c1, c2 = CUTS[kind]
    for x in range(w):
        g[0][x] = 'n'
        g[1][x] = 'U' if speck(x + x0, 1, 5) < 0.85 else 'n'
        g[2][x] = 'm' if bayer(x, 2) < 0.5 else 'u'
        px = (x + x0) % 16
        for y in range(3, 8):                                           # two dark planks laid along
            plank = 0 if y < 6 else 1
            c = 'u'
            if y == 6:
                c = 'U' if speck(x + x0, y, 13) > 0.3 else 'u'          # the low plank's top, worn
            if y == 5:
                c = 'm'                                                 # the seam
            if (px in boards[plank::2] or px in boards[:1] and plank) and y != 5:
                c = 'm'                                                 # a butt joint
            g[y][x] = c
        g[8][x] = 'U'
    for y0, h, cuts, seed in ((9, 4, c1, 3), (13, 3, c2, 4)):
        row = grid(16, 16)
        stones(row, 0, 15, y0, h, cuts, seed=seed + len(kind) * 11)
        for x in range(w):
            for y in range(y0, y0 + h):
                g[y][x] = row[y][(x + x0) % 16]
    for x in range(w):
        if g[15][x] == '1' and bayer(x, 15) < 0.5:
            g[15][x] = 'K'                                              # where it meets the floor
    return g


def ends(g):
    """The frames l c r of a wall piece: l and r end it with a lit and a shaded quoin."""
    out = []
    for part in 'lcr':
        f = [r[:] for r in g]
        if part == 'l':
            for y in range(16):
                f[y][0] = 'm'
                f[y][1] = 'n' if y < 2 else 'U' if y < 9 else '1' if f[y][3] == '1' and f[y][5] == '1' else '4'
        if part == 'r':
            for y in range(16):
                f[y][15] = 'm'
                f[y][14] = 'U' if y < 2 else 'K' if y < 9 else '1' if f[y][14] == '1' else '2'
        out.append((part, f))
    return out


def same(g):
    return [(p, [r[:] for r in g]) for p in 'lcr']


STRIP = (4, 11)                               # the north-south wall's top, x 4..11


def strip(g, y0=0, y1=15, top_end=False):
    """The top of a north-south wall seen from above: a pale oak plate, plain, so it never reads as
    the boards of a wall's face; its west edge lit, the east edge in shade, ink each side."""
    a, b = STRIP
    for y in range(y0, y1 + 1):
        for x in range(a, b + 1):
            c = 'S' if x == a else 'U' if x == b else 'n'
            if c == 'n' and speck(x, y, 9) > 0.93:
                c = 'U'
            g[y][x] = c
        g[y][a - 1] = 'm'
        g[y][b + 1] = 'm'
    if top_end:
        for x in range(a - 1, b + 2):
            g[y0][x] = 'm'
        for x in range(a, b + 1):
            g[y0 + 1][x] = 'S'


def wall_v(top_end=False):
    g = grid(16, 16)
    strip(g, top_end=top_end)
    return same(g)


def wall_v_end():
    """The south end of a north-south wall: the plate's top, then the end's face."""
    f = face('c')
    g = grid(16, 16)
    a, b = STRIP
    for y in range(16):
        for x in range(a, b + 1):
            g[y][x] = f[y][x]
        g[y][a - 1] = 'm'
        g[y][b + 1] = 'm'
    for y in range(9, 16):
        if g[y][a] != '1':
            g[y][a] = '4'                                               # the corner stones, lit
        if g[y][b] != '1':
            g[y][b] = '2'
    return same(g)


def wall_tee(side=''):
    """A face with a north-south wall's top over it: the wall going on south (side ''), or a
    north-south wall the face joins from the west (w) or the east (e), floor beyond."""
    g = face('')
    a, b = STRIP
    if side == 'w':
        for y in range(16):
            for x in range(b + 1, 16):
                g[y][x] = '.'
    if side == 'e':
        for y in range(16):
            for x in range(0, a):
                g[y][x] = '.'
    strip(g)
    return same(g)


def side(sd, tee=False):
    """An outer west (l) or east (r) wall: the plate's top along the room's edge, the dark
    outside beyond. tee: a face leaves it toward the room."""
    g = grid(16, 16)
    for y in range(16):
        for x in range(16):
            g[y][x] = 'K'
        for x in range(8, 15):
            c = 'S' if x == 8 else 'U' if x == 14 else 'n'
            if c == 'n' and speck(x, y, 19) > 0.93:
                c = 'U'
            g[y][x] = c
        g[y][7] = 'm'
        g[y][15] = 'm'
    if tee:
        f = face('b')
        for y in range(16):
            g[y][15] = f[y][15]
    if sd == 'r':
        g = [r[::-1] for r in g]
        for y in range(16):
            g[y][1], g[y][7] = 'S', 'U'                                 # the light stays on the left
    return same(g)


def bottom_rows(g, x0, x1):
    """The low south wall: its top seen from above (1-4), its face (5-11): boards over stone."""
    for x in range(x0, x1 + 1):
        g[1][x] = 'S'
        g[2][x] = 'n'
        g[3][x] = 'n' if speck(x, 3, 23) < 0.85 else 'U'
        g[4][x] = 'U'
        g[5][x] = 'm' if x % 5 == 2 else 'u'
        g[6][x] = 'U'
    row = grid(16, 16)
    stones(row, 0, 15, 7, 5, (5, 12), seed=29)
    for x in range(x0, x1 + 1):
        for y in range(7, 12):
            g[y][x] = row[y][x % 16]
    for x in range(x0, x1 + 1):
        g[12][x] = 'm'


def bottom(part):
    g = grid(16, 16)
    x0 = 1 if part == 'l' else 0
    x1 = 14 if part == 'r' else 15
    bottom_rows(g, x0, x1)
    for y in range(16):
        for x in range(16):
            if g[y][x] == '.':
                g[y][x] = 'K'
    if part == 'l':
        for y in range(1, 13):
            g[y][0] = 'm'
    if part == 'r':
        for y in range(1, 13):
            g[y][15] = 'm'
    return g


def wall_bottom():
    return [(p, bottom(p)) for p in 'lcr']


def wall_bottom_tee():
    g = bottom('c')
    a, b = STRIP
    strip(g, 0, 1)
    for x in range(a, b + 1):
        g[1][x] = 'n' if a < x < b else g[1][x]
    return same(g)


def wall_corner(sd):
    """Where the outer west (l) or east (r) wall meets the low south wall."""
    g = grid(16, 16)
    bottom_rows(g, 8, 15)
    for y in range(0, 2):
        for x in range(8, 15):
            g[y][x] = 'S' if x == 8 else 'U' if x == 14 else 'n'
    for y in range(13):
        g[y][7] = 'm'
    g[0][15] = 'm'
    for y in range(16):
        for x in range(16):
            if g[y][x] == '.':
                g[y][x] = 'K'
    if sd == 'r':
        g = [r[::-1] for r in g]
    return same(g)


# ---- openings ------------------------------------------------------------------------------------

def leaf(g, x0, x1, y0, y1, lit=False):
    """A door leaf of dark oak boards bound with iron, seen face on."""
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            c = 'U' if (x - x0) % 3 == 0 else 'u'
            if lit and x == x0:
                c = 'n'
            g[y][x] = c
    for by in (y0 + 2, y1 - 2):
        for x in range(x0, x1 + 1):
            g[by][x] = '2' if (x - x0) % 3 else '4'


def keep_door():
    """An open door in a face: oak posts and a lintel, the leaf swung back against the west
    post, the floor beyond showing through."""
    g = face('b')
    for y in range(3, 16):
        for x in range(4, 12):
            g[y][x] = '.'
    for y in range(2, 16):
        g[y][3] = 'U'; g[y][2] = 'm' if y > 3 else g[y][2]
        g[y][12] = 'u'; g[y][13] = 'm' if y > 3 else g[y][13]
    rect(g, 2, 2, 13, 3, 'U'); rect(g, 2, 2, 13, 2, 'n'); rect(g, 3, 4, 12, 4, 'm')
    leaf(g, 4, 6, 5, 15, lit=True)
    for y in range(5, 16):
        g[y][7] = 'm'
    return same(g)


def keep_door_side():
    """An open door in a north-south wall: a sill of worn boards across the gap, the leaf swung
    open into the east room, seen from above."""
    g = grid(16, 16)
    a, b = STRIP
    for y in range(16):
        for x in range(a, b + 1):
            g[y][x] = 'n' if y % 4 == 1 else 'u' if y % 4 == 0 else 'U'
    for x in range(a, b + 1):
        g[0][x] = 'U'
        g[15][x] = 'U'
    rect(g, b + 1, 11, 15, 11, 'n'); rect(g, b + 1, 12, 15, 13, 'u')      # the leaf, its top edge lit
    rect(g, b + 1, 14, 15, 14, 'm')
    put(g, b + 1, 10, 'm')
    for x in range(b + 2, 16):
        put(g, x, 10, 'm')
    put(g, 13, 12, '2')
    return same(g)


def keep_door_in():
    """The way out, in the south wall, from inside: oak posts, a heavy lintel, the leaf shut,
    an iron ring, a worn step."""
    g = bottom('c')
    for y in range(1, 13):
        g[y][3] = 'U'; g[y][12] = 'u'
        g[y][2] = 'm'; g[y][13] = 'm'
    rect(g, 2, 1, 13, 1, 'n'); rect(g, 2, 2, 13, 2, 'U')
    leaf(g, 4, 11, 3, 11)
    rows_at(g, 9, 7, ['.3.', '3.3', '.3.'])
    rect(g, 2, 12, 13, 12, '4'); rect(g, 2, 13, 13, 13, '2')
    return same(g)


def wide(n, x0=0):
    """A face n cells wide, its boards and stones running on across the cells."""
    g = grid(16 * n, 16)
    for c in range(n):
        f = face('', 16, 0)
        for y in range(16):
            for x in range(16):
                g[y][c * 16 + x] = f[y][x]
    return g


def cut3(g, name):
    return [(f'{name}_{p}', same([r[i * 16:i * 16 + 16] for r in g])) for i, p in enumerate('lcr')]


def keep_arch():
    """An open arch three cells wide: stone piers, a shallow arch of wedge stones, the timber
    above it, the floor beyond showing through."""
    W = 48
    g = wide(3)
    cx = 23.5

    def soffit(x):
        return 4 + ((x - cx) / 19.0) ** 2 * 7

    for x in range(5, 43):
        top = soffit(x)
        for y in range(16):
            if y >= top:
                g[y][x] = '.'
        ring = int(round(top))
        k = int((x - 5) // 5)
        for y in (ring - 3, ring - 2, ring - 1):
            if 3 <= y:
                c = '1' if (x - 5) % 5 == 4 else ('4' if k % 2 else '3')
                if y == ring - 3 and c != '1':
                    c = UP[c]
                g[y][x] = c
        if ring - 4 >= 3:
            g[ring - 4][x] = 'm'
    for y in range(9, 16):                                              # the piers' inner edges
        g[y][4] = 'u' if y < 9 else '2'
        g[y][43] = '4'
    for y in range(16):
        for x in (4, 43):
            if g[y][x] != '.' and y > 10:
                g[y][x] = '2' if x == 4 else '4'
    return cut3(g, 'keep_arch')


def keep_gate():
    """The great door of the king's hall, three cells: heavy oak posts and a lintel bound in iron,
    both leaves open and folded back, the hall beyond."""
    g = wide(3)
    for y in range(3, 16):
        for x in range(7, 41):
            g[y][x] = '.'
    for y in range(2, 16):                                              # the posts
        for x in (4, 5, 6):
            g[y][x] = 'n' if x == 4 else 'U'
        for x in (41, 42, 43):
            g[y][x] = 'u' if x == 43 else 'U'
        g[y][3] = 'm'; g[y][44] = 'm'
    rect(g, 3, 1, 44, 1, 'n'); rect(g, 3, 2, 44, 3, 'U'); rect(g, 3, 4, 44, 4, 'u')   # the lintel
    for x in (8, 9, 38, 39):
        put(g, x, 2, '3'); put(g, x, 3, '2')
    rect(g, 7, 5, 44, 5, 'm')
    leaf(g, 7, 11, 6, 15, lit=True)                                     # the leaves, folded back
    leaf(g, 36, 40, 6, 15)
    for y in range(6, 16):
        g[y][12] = 'm'; g[y][35] = 'm'
    rows_at(g, 9, 10, ['3']); rows_at(g, 38, 10, ['3'])
    return cut3(g, 'keep_gate')


def keep_window(kind='', night=False):
    """A tall light in a face, on the lake: a stone surround, a round head, leaded glass; the sky
    above and the water below. b: two narrow lights and a stone mullion. At night the glass is
    dark, a pale streak on the water."""
    g = grid(16, 16)
    for y in range(2, 15):                                              # the surround
        for x in range(2, 14):
            if y < 5 and math.hypot(x - 7.5, y - 5.5) > 6.2:
                continue
            g[y][x] = '4' if x < 5 else '2' if x > 10 else '3'
    for x in range(1, 15):
        g[13][x] = '5' if x < 13 else '4'
        g[14][x] = '2'
    lights = [(4, 11)] if kind == '' else [(4, 6), (9, 11)]
    for a, b in lights:
        cx = (a + b) / 2
        r = (b - a + 1) / 2
        for y in range(3, 13):
            for x in range(a, b + 1):
                if y < 3 + r and math.hypot(x - cx, y - (3 + r)) > r + 0.2:
                    continue
                if night:
                    c = 'b' if y < 9 else 'B'
                    if y == 10 and (x + y) % 2 == 0:
                        c = 'c'
                else:
                    c = 'C' if y < 6 else 'c' if y < 9 else 'd' if y < 11 else 'A'
                    if y >= 9 and (x * 3 + y) % 5 == 0:
                        c = 'D'
                    if y < 9 and x - y in (1,):
                        c = 'W'
                g[y][x] = c
        for y in range(3, 13):                                          # lead
            for x in range(a, b + 1):
                if g[y][x] in 'CcdADbBW' and (y in (6, 9) or (kind == '' and x == 7 and y > 4)):
                    g[y][x] = 'K' if night else '2'
    return ink(g)


def window_side(sd, night=False):
    """A window in an outer west (l) or east (r) wall, seen from above: the glass set in the
    wall's top between two stone sills."""
    g = [r[:] for r in side(sd)[0][1]]
    if sd == 'r':
        g = [r[::-1] for r in g]
    for x in range(8, 15):
        g[3][x] = '4'; g[12][x] = '2'
        g[2][x] = 'm'; g[13][x] = 'm'
    for y in range(4, 12):
        for x in range(9, 14):
            if night:
                c = 'b' if x < 12 else 'B'
            else:
                c = 'C' if x < 11 else 'c' if x < 13 else 'd'
                if (x + y) % 6 == 0:
                    c = 'W'
            g[y][x] = c
        g[y][8] = '3'
        g[y][14] = '2'
    for x in range(9, 14):
        g[7][x] = 'K' if night else '2'
    if sd == 'r':
        g = [r[::-1] for r in g]
    return g


def keep_banner():
    """A banner of the lake on the wall: a rod under the plate, teal cloth with one pale
    band across, a fold in shade, a fringe at its foot."""
    g = grid(16, 16)
    rect(g, 1, 2, 14, 2, 'U'); put(g, 0, 2, 'u'); put(g, 15, 2, 'u')
    for y in range(3, 15):
        for x in range(3, 13):
            c = 't'
            if y == 5 and 4 <= x <= 11:
                c = 'D'                                                 # a pale band
            if x == 11 and y % 2:
                c = 'a'                                                 # a fold in shade
            if x == 3:
                c = 'T'
            if x == 12:
                c = 'a'
            if y == 14 and x % 2:
                c = '.'                                                 # the fringe
            g[y][x] = c
    return ink(g)


# ---- fire and light --------------------------------------------------------------------------------

def flames(g, x0, y0, f, wide=8):
    """A fire's flames over logs, frame f of three."""
    rows = (['..O...O.', '.OLO.OLO', 'OLLLOLLO', 'oOYLLYOo'],
            ['...O.O..', '..OLOLO.', '.OLLLLLO', 'oOYLLYOo'],
            ['.O....O.', '.OLO..LO', 'OLLLLOLO', 'oOYLLLOo'])[f]
    if wide < 8:
        rows = [r[1:1 + wide] for r in rows]
    rows_at(g, x0, y0, rows)


def keep_hearth(f):
    """A great hearth in a face: big rough stones round the opening, soot above it, an oak mantel
    the whole width, the fire on its logs between iron dogs. Frames f0 f1 f2."""
    g = face('c')
    for y in range(2, 16):                                              # the stones round it
        for x in range(1, 15):
            g[y][x] = '3'
    stones(g, 1, 14, 6, 4, (5, 10), seed=51)
    stones(g, 1, 14, 10, 6, (3, 12), seed=52)
    for y in range(2, 6):
        for x in range(1, 15):
            g[y][x] = '2' if bayer(x, y) < 0.5 else '1'                 # soot under the mantel
    rect(g, 0, 2, 15, 2, 'n'); rect(g, 0, 3, 15, 3, 'U'); rect(g, 0, 4, 15, 4, 'u')
    for y in range(7, 16):                                              # the opening, rounded at the top
        for x in range(3, 13):
            if y == 7 and x in (3, 12):
                continue
            g[y][x] = 'K' if y < 9 or bayer(x, y) < 0.5 else '1'
    flames(g, 4, 10, f)
    rect(g, 4, 14, 11, 14, 'y'); rect(g, 5, 15, 10, 15, 'u')            # the logs
    put(g, 3, 13, '2'); put(g, 3, 14, '2'); put(g, 12, 13, '2'); put(g, 12, 14, '2')
    return g


def keep_oven(f):
    """The kitchen's oven in a face: a dome of clay set in the stone, its round mouth glowing,
    a stone ledge before it, a peel's handle on the ledge. Frames f0 f1."""
    g = face('b')
    for y in range(3, 14):                                              # the clay dome
        for x in range(1, 15):
            if math.hypot((x - 7.5) / 7, (y - 10) / 7) > 1:
                continue
            c = 'q' if x < 7 else 'N'
            if math.hypot((x - 7.5) / 7, (y - 10) / 7) > 0.85:
                c = 'M'
            g[y][x] = c
    for y in range(8, 14):                                              # the mouth
        for x in range(5, 11):
            if y < 9 and x in (5, 10):
                continue
            g[y][x] = 'K' if y < 10 else 'o' if (x + y + f) % 3 else 'O'
    if f:
        put(g, 7, 11, 'L'); put(g, 8, 12, 'Y')
    else:
        put(g, 6, 12, 'L'); put(g, 9, 11, 'Y')
    rect(g, 1, 13, 14, 13, '5'); rect(g, 1, 14, 14, 14, '3'); rect(g, 1, 15, 14, 15, '1')   # the ledge
    rect(g, 10, 12, 14, 12, 'n')                                        # the peel's handle
    return g


def keep_brazier(f, night):
    """An iron bowl on three legs, 16x24: by day the coals glow low under a small flame, at night
    the fire stands up. Frames d0 d1 by day, n0 n1 n2 at night."""
    g = grid(16, 24)
    for y in range(15, 23):                                             # the legs, splayed
        t = (y - 15) / 7
        put(g, round(5 - 2 * t), y, '2')
        put(g, round(10 + 2 * t), y, '1')
        put(g, 8, y, '2' if y < 21 else '1')
    rows_at(g, 2, 10, ['.33333333333.', '3555444444432', '.2333333332..', '..222222221..', '....22221....'])
    if night:
        flames(g, 4, 6, f)
    else:
        rows_at(g, 4, 8, [['...O..O.', '..oOooLO'], ['..O...O.', '.oOOoLOo']][f])
    for x in range(3, 14):                                              # its foot on the floor, soft
        if bayer(x, 23) < 0.5:
            put(g, x, 23, 'K')
    return ink(g)


# ---- the throne and its dais -----------------------------------------------------------------------

def keep_throne():
    """The king's chair, 16x24, rustic: dark oak, two tall posts with round knobs above a curved
    top rail, a back of broad boards with a teal cloth over it, arms that stand out to each side
    on their own front posts, a dark pelt on the seat, all on a low plinth of grey stone; no
    crown, no sign. It stands on keep_dais_throne, which holds its soft shadow."""
    g = grid(16, 24)
    for y in range(1, 19):                                              # the posts
        put(g, 3, y, 'n'); put(g, 4, y, 'U')
        put(g, 11, y, 'U'); put(g, 12, y, 'u')
    rows_at(g, 2, 0, ['.nU.'])
    rows_at(g, 10, 0, ['.Uu.'])
    for x in range(5, 11):                                              # the top rail, curved
        put(g, x, 2 if x in (5, 10) else 1, 'n')
        put(g, x, 3 if x in (5, 10) else 2, 'U')
    for y in range(3, 13):                                              # the back's boards
        for x in range(5, 11):
            if y < 4 and x not in (5, 10):
                continue
            g[y][x] = 'u' if x == 8 else 'U'
    for x in range(5, 11):
        g[6][x] = 'T' if x % 2 else 't'                                 # a teal cloth over the back
        g[7][x] = 't'; g[8][x] = 'a'
    for ax, lit in ((0, True), (12, False)):                            # the arms, on front posts
        rect(g, ax, 12, ax + 3, 12, 'n' if lit else 'U')
        rect(g, ax, 13, ax + 3, 13, 'U' if lit else 'u')
        fx = ax + (0 if lit else 3)
        for y in range(14, 20):
            put(g, fx, y, 'U' if lit else 'u')
    for y in range(12, 18):                                             # the pelt on the seat
        for x in range(4, 12):
            if y == 17 and x % 2:
                continue
            g[y][x] = 'X' if (x + y) % 3 else 'z'
            if y == 12:
                g[y][x] = 'Z'
    rect(g, 4, 18, 11, 18, 'u')                                         # the seat's front rail
    for y in range(19, 24):                                             # the plinth of stone
        for x in range(1, 15):
            c = '3'
            if y == 19:
                c = '5' if x < 13 else '4'
            elif x >= 13:
                c = '2'
            elif y == 23:
                c = '2'
            g[y][x] = c
    put(g, 6, 20, '2'); put(g, 6, 21, '2'); put(g, 10, 21, '2'); put(g, 10, 22, '2')
    return ink(g)


def keep_dais(part, shade=False):
    """A low platform of boards laid across, 16x16, a ground, its riser along the bottom; l c r,
    the ends lit and shaded. shade: the middle under the throne, with the chair's shadow on the
    boards, soft, falling right and down."""
    g = grid(16, 16)
    for y in range(0, 12):
        band = y // 3
        for x in range(16):
            if y % 3 == 2:
                c = 'U'                                                 # the seam between boards
            else:
                c = 'U' if speck(x, y, 71 + len(part)) > 0.97 else 'n'          # a knot here and there
            g[y][x] = c
    for x in range(16):
        g[12][x] = 'S'
        g[13][x] = 'U'
        g[14][x] = 'u'
        g[15][x] = 'u' if bayer(x, 15) < 0.5 else 'U'                  # the riser's foot, soft
    if part == 'l':
        for y in range(15):
            g[y][0] = 'S' if y <= 12 else 'U'
    if part == 'r':
        for y in range(15):
            g[y][15] = 'u' if y <= 12 else 'u'
    if shade:
        dark_of = {'n': 'U', 'U': 'u', 'u': 'u', 'S': 'U'}
        for y in range(13):
            for x in range(16):
                inside = 12 <= x <= 15 and 2 <= y <= 11
                rim = (x == 11 and 3 <= y <= 11) or (y == 12 and 12 <= x <= 15) or (y == 1 and 13 <= x)
                if inside or (rim and bayer(x, y) < 0.5):
                    g[y][x] = dark_of.get(g[y][x], g[y][x])
    return g


# ---- the long table and its benches, laid north-south -------------------------------------------

TOP = (2, 13)                                  # the table's top, x 2..13
SEAT_W, SEAT_E = (8, 13), (2, 7)               # the benches' seats in their cells, next to the table


def keep_table(part, items=''):
    """The long table, north-south, a part (head, mid, foot): its top in long boards seen from
    above, lit on the west edge; the head ends it to the north, the foot shows its end and two
    legs. mid has no joint across; items: '' plain, 'b' bowls, 'c' a loaf and a cup."""
    g = grid(16, 16)
    a, b = TOP
    y0 = 2 if part == 'head' else 0
    y1 = 10 if part == 'foot' else 15
    for y in range(y0, y1 + 1):
        for x in range(a, b + 1):
            c = 'S' if x == a else 'U' if x == b else 'n'
            if c == 'n' and (x - a) % 4 == 0:
                c = 'U' if speck(x, y // 5, 3 + len(part)) > 0.3 else 'n'   # the long boards' seams
            g[y][x] = c
    if part == 'head':
        for x in range(a, b + 1):
            g[2][x] = 'S'
    if part == 'foot':
        for x in range(a, b + 1):
            g[11][x] = 'U'; g[12][x] = 'u'                              # its end, under the top
        for lx in (a + 1, b - 1):
            for y in range(13, 16):
                put(g, lx, y, 'u')
        for x in range(a, b + 1):
            if bayer(x, 15) < 0.5 and g[15][x] == '.':
                g[15][x] = 'K'
    if items == 'b':
        rows_at(g, 4, 3, ['.444.', '43334', '.444.'])
        rows_at(g, 7, 10, ['.444.', '43334', '.444.'])
    if items == 'c':
        rows_at(g, 4, 5, ['.yyy.', 'yYYYy', 'yYYYy', '.yyy.'])
        rows_at(g, 9, 11, ['33', '24'])
    if items == 'd':                                                  # flowers in a clay jug
        rows_at(g, 5, 3, ['.R.L.', 'RGRGL', '.GvG.', 'v.G.W', '..G..'])
        rows_at(g, 6, 8, ['qqN', 'qqN', 'qNN'])
    g = ink(g)
    if part != 'head':
        for x in range(16):
            g[0][x] = g[1][x]
    if part != 'foot':
        for x in range(16):
            g[15][x] = g[14][x]
    return g


def keep_bench(sd, part):
    """A bench beside the long table, north-south, a part (head, mid, foot), on the west (w) or
    east (e) side: a seat of two boards seen from above, its end and its legs at the foot."""
    g = grid(16, 16)
    a, b = SEAT_W if sd == 'w' else SEAT_E
    y0 = 3 if part == 'head' else 0
    y1 = 11 if part == 'foot' else 15
    for y in range(y0, y1 + 1):
        for x in range(a, b + 1):
            c = 'S' if x == a else 'u' if x == b else 'n'
            if x == (a + b) // 2 + 1:
                c = 'U'
            g[y][x] = c
    if part == 'head':
        for x in range(a, b + 1):
            g[3][x] = 'S'
    if part == 'foot':
        for x in range(a, b + 1):
            g[12][x] = 'U'
        for lx in (a + 1, b - 1):
            for y in range(13, 16):
                put(g, lx, y, 'u')
    g = ink(g)
    if part != 'head':
        for x in range(16):
            g[0][x] = g[1][x]
    if part != 'foot':
        for x in range(16):
            g[15][x] = g[14][x]
    return g


# ---- the rush mat, a ground, three cells wide, laid north-south ---------------------------------

def keep_mat(col, row):
    """Rushes woven in blocks that turn each way, a braided edge down each side, a bound end
    with the rush ends showing past it at the north and south."""
    g = grid(16, 16)
    for y in range(16):
        for x in range(16):
            bx, by = x // 4, y // 4
            along = (bx + by) % 2 == 0
            k = (y % 4) if along else (x % 4)
            c = 'f' if k == 0 else 'E'
            if k == 3 and speck(x // 2, y // 2, 61) > 0.5:
                c = 'e'                                                 # the strands' shade, broken
            g[y][x] = c
    if col == 'w':
        for y in range(16):
            g[y][0] = 'y'; g[y][1] = 'Y' if y % 2 else 'y'; g[y][2] = 'e'
    if col == 'e':
        for y in range(16):
            g[y][15] = 'y'; g[y][14] = 'Y' if y % 2 == 0 else 'y'; g[y][13] = 'e'
    if row == 'n':
        for x in range(16):
            g[0][x] = 'f' if x % 2 else 'E'
            g[1][x] = 'y'; g[2][x] = 'Y' if x % 2 else 'y'; g[3][x] = 'e'
    if row == 's':
        for x in range(16):
            g[15][x] = 'f' if x % 2 == 0 else 'E'
            g[14][x] = 'y'; g[13][x] = 'Y' if x % 2 == 0 else 'y'; g[12][x] = 'e'
    return g


# ---- rooms ---------------------------------------------------------------------------------------

def keep_worktable(part):
    """The kitchen's work table, two cells across (l r): a thick top scrubbed pale, a board with a
    knife and onions, a fish; stout legs, a shelf low down with a crock."""
    g = grid(16, 16)
    x0 = 1 if part == 'l' else 0
    x1 = 14 if part == 'r' else 15
    for y in range(2, 9):
        for x in range(x0, x1 + 1):
            g[y][x] = 'n' if y == 2 else 'S' if (x + y) % 7 == 0 else 'n'
    for x in range(x0, x1 + 1):
        g[8][x] = 'U'; g[9][x] = 'U'; g[10][x] = 'u'
    lx = 2 if part == 'l' else 12
    for y in range(11, 16):
        put(g, lx, y, 'U'); put(g, lx + 1, y, 'u')
    rect(g, x0, 13, x1, 13, 'u')
    if part == 'l':
        rows_at(g, 3, 3, ['UUUUUU', 'UnnnnU', 'UUUUUU'])                 # a board
        rows_at(g, 5, 4, ['444u'])                                      # a knife on it
        rows_at(g, 10, 3, ['.W.', 'WWh', '.w.']); rows_at(g, 12, 5, ['W', 'w'])   # onions
        rows_at(g, 6, 12, ['NN', 'qN'])                                 # a crock on the shelf
    else:
        rows_at(g, 2, 4, ['.33333.', '3444442', '.3.3332'])              # a fish
        rows_at(g, 9, 3, ['.yy', 'yYy', 'yyy'])
    g = ink(g)
    joins = {'l': (15,), 'r': (0,)}[part]
    for x in joins:
        inner = 14 if x == 15 else 1
        for y in range(16):
            g[y][x] = g[y][inner]
    return g


def keep_pots():
    """An iron rail under the plate with a copper pan and an iron pot hung from it, on a face."""
    g = grid(16, 16)
    rect(g, 0, 1, 15, 1, '4'); rect(g, 0, 2, 15, 2, '2')
    g = ink(g)
    stamp(g, 1, 3, ['..44..', '..44..', '..44..', '.OOOO.', 'OOYYYy', 'OYYYYy', 'OYYYYy', 'YYYYyy', '.yyyy.'])
    stamp(g, 9, 3, ['..44..', '.4..4.', '4....4', '555544', '433333', '433332', '433332', '433332', '.3322.'])
    return g


# The sheet turned down at the foot of a bed's north cell, rows 13..15 from column 2, as the
# town bed's (tools/art/topdown.py): the sleeper frame in tools/art/people.py lays the same rows
# over a sleeper's chin.
SHEET = ['WWWWWWWWWWWW', 'WWWWWWWWWWW5', '555555555555']


def keep_cot():
    """A guard's cot, two cells long, head to the north: a plain dark oak frame on short legs,
    a cream pillow, the sheet turned down over a wine-red wool blanket, a pale band near the
    foot, its end hanging unevenly over the foot rail. 16x32: keep_cot_head is the north
    cell, keep_cot the south one."""
    g = grid(16, 32)
    for y in range(2, 30):                                              # the side rails
        put(g, 1, y, 'U'); put(g, 14, y, 'u')
    for x in range(1, 15):                                              # the head rail, low
        put(g, x, 1, 'U'); put(g, x, 2, 'u')
    put(g, 1, 1, 'n'); put(g, 2, 1, 'n'); put(g, 1, 2, 'n')
    for y in range(3, 13):                                              # the canvas, at the head
        for x in range(2, 14):
            g[y][x] = 'x'
    rows_at(g, 3, 5, ['.WWWWWWWW.', 'WWWWwWWWWw', 'WWwWWWWWwx', '.xwwwwwwx.'])  # the pillow, dented
    for x in range(2, 14):
        g[12][x] = 'X'                                                  # the canvas's fold
    for dy, r in enumerate(SHEET):
        for dx, c in enumerate(r):
            g[13 + dy][2 + dx] = c
    for y in range(16, 29):                                             # the blanket
        for x in range(2, 14):
            c = 'R'
            if y == 16:
                c = 'r'
            elif y == 24:
                c = 'N'                                                 # the pale band
            if x == 13 and y > 16:
                c = 'r'
            g[y][x] = c
    for x in range(2, 14):                                              # the end, over the rail
        g[29][x] = 'r' if x not in (4, 8, 9) else '.'
    put(g, 2, 29, 'R')
    put(g, 1, 29, 'u'); put(g, 1, 30, 'u'); put(g, 14, 30, 'u'); put(g, 14, 29, 'u')  # the legs
    return ink(g)

def keep_pillar(kind=''):
    """A pillar of the king's hall, 16x32, standing on its cell and rising one cell above: a shaft
    of the walls' dark timber with a faint grain and a knot, an oak collar on a foot of their grey
    stone, and at its top a thick oak cap on two curled brackets, where a beam would rest. The soft
    shadow at its foot is the one every piece of furniture gets. b: the grain and the knot
    elsewhere."""
    g = grid(16, 32)
    for y in range(4, 25):                                              # the shaft
        for x in range(5, 11):
            g[y][x] = 'n' if x == 5 else 'u' if x >= 9 else 'U'
    grain = ((7, 8, 5), (8, 16, 4)) if kind == '' else ((8, 7, 4), (7, 14, 6))
    for x, y0, n in grain:                                              # the grain, faint
        for y in range(y0, y0 + n):
            g[y][x] = 'u'
    kx, ky = (7, 21) if kind == '' else (8, 11)                         # a knot
    rows_at(g, kx, ky, ['uu', 'mu'])
    for y in range(0, 4):                                               # the cap
        for x in range(2, 14):
            g[y][x] = 'n' if y == 0 else 'U' if y < 3 else 'u'
    for x, y in ((2, 0), (13, 0), (2, 3), (13, 3)):
        g[y][x] = '.'
    put(g, 3, 0, 'Z'); put(g, 4, 0, 'Z')
    rows_at(g, 3, 4, ['Uu', '.U'])                                      # the brackets, curled
    rows_at(g, 11, 4, ['uu', 'u.'])
    put(g, 4, 6, '.'); put(g, 11, 6, '.')
    for x in range(4, 12):                                              # the collar
        g[24][x] = 'n' if x < 6 else 'U' if x < 10 else 'u'
        g[25][x] = 'u'
    for y in range(26, 32):                                             # the stone foot
        for x in range(3, 13):
            c = '3'
            if y == 26:
                c = '4' if x < 12 else '3'
            elif y == 29:
                c = '2'                                                 # a course
            elif y == 31:
                c = '1'
            if x == 3 and 26 < y < 31 and y != 29:
                c = '4'
            if x == 12 and y > 26:
                c = '2'
            g[y][x] = c
    put(g, 8, 27, '2'); put(g, 8, 28, '2'); put(g, 5, 30, '2')          # the joints
    return ink(g)


def stamp(g, x0, y0, rows):
    """A thing drawn over the rest with its own ink round it, so it stands off what is behind."""
    h, w = len(rows), len(rows[0])
    t = grid(w + 2, h + 2)
    rows_at(t, 1, 1, rows)
    for dy, r in enumerate(ink(t)):
        for dx, c in enumerate(r):
            if c != '.' and 0 <= y0 - 1 + dy < len(g) and 0 <= x0 - 1 + dx < len(g[0]):
                g[y0 - 1 + dy][x0 - 1 + dx] = c
    return g


def keep_keys():
    """A board of keys on a face: a pale oak board on the wall and two great brass keys on it,
    each with a round bow, a shaft and a toothed bit."""
    g = grid(16, 16)
    rect(g, 1, 1, 14, 14, 'n'); rect(g, 1, 1, 14, 1, 'S'); rect(g, 14, 2, 14, 14, 'U'); rect(g, 2, 14, 14, 14, 'U')
    g = ink(g)
    stamp(g, 3, 3, ['YYY.', 'Y.Y.', 'YYY.', '.Y..', '.Y..', '.YY.', '.Y..', '.YY.'])
    stamp(g, 9, 3, ['444.', '4.4.', '444.', '.4..', '.4..', '.4..', '.44.', '.4..', '.44.'])
    return g


def keep_arms():
    """Two swords crossed behind a round shield, on a face."""
    g = grid(16, 16)
    a = grid(16, 16)
    for i in range(14):                                                 # the blades, points up
        for x, c in ((1 + i, '5'), (2 + i, '4')):
            put(a, x, 1 + i, c); put(a, 15 - x, 1 + i, c)
    for x, y in ((10, 13), (11, 12), (12, 11), (13, 10)):               # the hilts, across the blades
        put(a, x, y, 'Y'); put(a, 15 - x, y, 'Y')
    for x, y in ((13, 13), (14, 14)):
        put(a, x, y, 'U'); put(a, 15 - x, y, 'U')
    g = ink(a)
    stamp(g, 4, 3, ['..4444..', '.4RRRR3.', '4RRYYRr3', '4RYYYYr3', '4RYYYyr3', '4RRYyrr3', '.3rrrr3.', '..3333..'])
    return g


def keep_rack():
    """The guards' rack against the back wall, two cells wide, 32x24: an oak frame with a sword, an
    axe, a spear and a shield standing in it, well apart."""
    g = grid(32, 24)
    rect(g, 1, 6, 30, 19, 'u')                                          # the back board
    rect(g, 1, 6, 30, 7, 'n'); rect(g, 1, 8, 30, 8, 'U')                # the top rail
    rect(g, 1, 18, 30, 19, 'n'); rect(g, 1, 20, 30, 21, 'U')            # the foot
    for x in (1, 29):
        rect(g, x, 6, x + 1, 22, 'n')
    g = ink(g)
    stamp(g, 4, 2, ['..5..', '.54..', '.54..', '.54..', '.54..', '.54..', '.54..', '.54..', '.54..', '.54..', 'YYYY.',
                    '.UU..', '.UU..', '.YY..'])
    stamp(g, 10, 2, ['...nU.', '.44nU.', '5444U4', '5444U4', '5444U4', '.44nU.', '...nU.', '...nU.', '...nU.', '...nU.',
                     '...nU.', '...nU.', '...nU.', '...nU.', '...nU.'])
    stamp(g, 18, 0, ['.5.', '554', '554', '554', '.4.', '.nU', '.nU', '.nU', '.nU', '.nU', '.nU', '.nU', '.nU', '.nU', '.nU',
                     '.nU', '.nU'])
    stamp(g, 22, 9, ['.4444.', '4ttttT', '4tYYtT', '4tYYtT', '4ttttT', '4ttttT', '.TTTT.'])
    return g


def keep_strongbox():
    """The castellan's strongbox: a squat box of iron plates, studs along its bands, a great brass
    lock on its front."""
    g = grid(16, 16)
    rect(g, 1, 3, 14, 14, '3')
    rect(g, 1, 3, 14, 6, '4'); rect(g, 2, 3, 13, 3, '5')                # its lid, lit
    rect(g, 1, 7, 14, 7, '1')
    rect(g, 1, 13, 14, 14, '2'); rect(g, 14, 4, 14, 14, '2')
    for x in (3, 12):                                                   # the bands and their studs
        rect(g, x, 3, x, 14, '2')
        for y in (4, 9, 12):
            put(g, x, y, '5')
    g = ink(g)
    return stamp(g, 5, 6, ['YYYYYY', 'YY11Yy', 'YY11Yy', 'YYy1Yy', 'yyyyyy'])


def keep_bed():
    """A bed of the family, two cells long, head to the north: a carved oak headboard between
    two posts against the wall, a pale linen pillow, the sheet turned down over a dark wool
    cover, two pelts thrown over its foot, a footboard. 16x32: keep_bed_head is the north
    cell, keep_bed the south one."""
    g = grid(16, 32)
    for y in range(1, 31):                                              # the posts and side rails
        put(g, 1, y, 'n'); put(g, 14, y, 'u')
    for y in range(1, 8):                                               # the headboard
        for x in range(2, 14):
            g[y][x] = 'U'
    for x in range(2, 14):
        g[1][x] = 'n'
    rows_at(g, 3, 2, ['uuuuuuuuuu', 'unnUUUUnnu', 'uUUuuuuUUu'])       # its carved panel
    put(g, 2, 1, 'S'); put(g, 1, 1, 'S')
    for x in range(2, 14):
        g[7][x] = 'u'                                                   # its foot, in shadow
    for y in range(8, 13):                                              # the pillow on the sheet
        for x in range(2, 14):
            g[y][x] = 'W'
    rows_at(g, 3, 8, ['5WWWWWWWW5', 'WWWWWWWWW5', 'WWWWWWWWW5', '5555555555'])
    put(g, 2, 12, '5'); put(g, 13, 12, '5')
    for dy, r in enumerate(SHEET):
        for dx, c in enumerate(r):
            g[13 + dy][2 + dx] = c
    for y in range(16, 28):                                             # the dark wool cover
        for x in range(2, 14):
            g[y][x] = 'p' if (x + y) % 5 else 'P'
            if x == 13:
                g[y][x] = 'p'
    for x in range(2, 14):                                              # the pelts over its foot
        top = 21 + (x * 7 + 3) % 3 // 2                                 # a fleece, its edge uneven
        for y in range(top, 28):
            g[y][x] = 'X' if (x * 5 + y * 3) % 7 == 0 else 'Z'
        g[top][x] = 'X' if x % 3 else 'Z'
    for x in range(6, 14):                                              # a grey wolfskin over it
        top = {6: 26, 7: 25, 8: 24, 9: 24, 10: 23, 11: 24, 12: 24, 13: 25}[x]
        for y in range(top, 28):
            g[y][x] = '3' if (x * 3 + y * 5) % 6 == 0 or x == 13 else '4'
    for x in range(2, 14):                                              # the footboard
        g[28][x] = 'n'; g[29][x] = 'U'
    put(g, 1, 30, 'u'); put(g, 14, 30, 'u'); put(g, 2, 30, 'u'); put(g, 13, 30, 'u')
    return ink(g)

def keep_washstand():
    """A washstand: an oak stand on two legs, a wide white bowl of water on it and a white jug
    with a blue band beside it."""
    g = grid(16, 16)
    rect(g, 1, 8, 14, 9, 'n'); rect(g, 1, 10, 14, 11, 'U')
    for x in (2, 12):
        rect(g, x, 12, x + 1, 15, 'u')
    g = ink(g)
    stamp(g, 1, 3, ['.WWWWWW.', 'WCCCCCCw', 'WcCCcccw', '.WWWWWw.', '..wwww..'])
    stamp(g, 10, 0, ['WWW..', '.WWWw', 'WWw.w', 'cccw.', 'WWww.', 'WWww.', '.ww..'])
    return g


def keep_loom():
    """An upright loom against the back wall, two cells wide, 32x32: two stout posts and two
    beams, the cream warp stretched between them, and at its foot the banner woven so far, teal
    with a gold band and a pale wave."""
    g = grid(32, 32)
    rect(g, 4, 4, 27, 27, 'x')
    for x in range(4, 28, 2):                                           # the warp
        rect(g, x, 4, x, 27, 'W')
    for y in range(15, 27):                                             # the cloth
        for x in range(4, 28):
            c = 't' if x < 26 else 'T'
            if y in (17, 24):
                c = 'Y'
            elif y == 20 + (0, 0, 1, 1, 0, 0, -1, -1)[x % 8]:
                c = 'W'
            g[y][x] = c
    rect(g, 4, 14, 27, 14, 'W')
    for y0 in (1, 26):                                                  # the beams
        rect(g, 1, y0, 30, y0, 'S'); rect(g, 1, y0 + 1, 30, y0 + 2, 'n'); rect(g, 1, y0 + 3, 30, y0 + 3, 'U')
    rect(g, 3, 9, 28, 9, 'n'); rect(g, 3, 10, 28, 10, 'U')              # the heddle bar
    for x in (1, 28):                                                   # the posts
        rect(g, x, 1, x, 31, 'S'); rect(g, x + 1, 1, x + 1, 31, 'n'); rect(g, x + 2, 1, x + 2, 31, 'U')
    g = ink(g)
    return stamp(g, 11, 12, ['.RRRRRR.', 'nRRRRRRn', '.rrrrrr.'])       # the shuttle, wound with red


def keep_basket():
    """A wide basket of cloth and wool: folded lengths of teal and cream, skeins on top."""
    g = grid(16, 16)
    for y in range(7, 15):
        for x in range(2, 14):
            if y > 12 and x in (2, 13):
                continue
            g[y][x] = 'y' if (x + y) % 3 else 'Y'
    for x in range(2, 14):
        g[7][x] = 'Y'
    rows_at(g, 3, 4, ['tttTTt', 'ttaata', 'WWWWWw'])                     # cloth
    rows_at(g, 9, 3, ['.ww.', 'wWWw', 'wWxw'])                           # a skein of cream
    rows_at(g, 5, 2, ['MM', 'Mq'])                                      # a skein of madder
    return ink(g)


def flush_west(g, rows):
    """Against the west wall: no line of ink down the side that touches it."""
    for y in rows:
        if g[y][0] == 'm':
            g[y][0] = '.'
    return g


def keep_bench_side(part):
    """A long bench against the west wall, north-south, two cells (n s): its seat of two boards
    seen from above, its end and legs to the south; the wall side has no outline."""
    g = grid(16, 16)
    a, b = 0, 8
    y0 = 2 if part == 'n' else 0
    y1 = 11 if part == 's' else 15
    for y in range(y0, y1 + 1):
        for x in range(a, b + 1):
            c = 'U' if x == a else 'S' if x == a + 1 else 'u' if x == b else 'n'
            if x == 5:
                c = 'U'
            g[y][x] = c
    if part == 'n':
        for x in range(a, b + 1):
            g[2][x] = 'n'
    if part == 's':
        for x in range(a, b + 1):
            g[12][x] = 'u'
        for y in range(13, 16):
            put(g, 1, y, 'u'); put(g, 7, y, 'u')
        for x in range(0, 10):
            if bayer(x, 15) < 0.5 and g[15][x] == '.':
                g[15][x] = 'K'
    g = ink(g)
    g = flush_west(g, range(16))
    if part == 'n':
        for x in range(16):
            g[15][x] = g[14][x]
    else:
        for x in range(16):
            g[0][x] = g[1][x]
    return g


def keep_dresser_side(part):
    """A dresser against the west wall, north-south, two cells (n s): its deep top running along
    the wall with jugs and cups on it, its short end turned to us at the south; no outline on the
    wall side."""
    g = grid(16, 16)
    a, b = 0, 9
    y0 = 2 if part == 'n' else 0
    for y in range(y0, 16 if part == 'n' else 9):
        for x in range(a, b + 1):
            c = 'u' if x == a else 'n' if x == a + 1 else 'u' if x == b else 'U'
            g[y][x] = c
    if part == 'n':
        for x in range(a, b + 1):
            g[2][x] = 'n'
        rows_at(g, 2, 4, ['.qq.', 'qqqN', 'qqqN', '.NN.'])               # a jug
        rows_at(g, 3, 10, ['444', '323'])                                # a cup
        rows_at(g, 6, 12, ['44', '33'])
    else:
        rows_at(g, 2, 1, ['.qq.', 'qqqN', '.NN.'])                       # a smaller jug
        rows_at(g, 7, 2, ['44', '33'])
        for y in range(9, 16):                                          # its end, two doors
            for x in range(a, b + 1):
                c = 'U' if x < b - 1 else 'u'
                if y == 9:
                    c = 'S'
                if x == 5:
                    c = 'u'
                g[y][x] = c
        put(g, 4, 12, '4'); put(g, 6, 12, '4')
    g = ink(g)
    g = flush_west(g, range(16))
    if part == 'n':
        for x in range(16):
            g[15][x] = g[14][x]
    else:
        for x in range(16):
            g[0][x] = g[1][x]
    return g


# ---- out ------------------------------------------------------------------------------------------

# ---- colour: rugs, hangings, plants (Reedholm's teal, dark red and ochre) --------------------------

def runner(col, row):
    """The long red rug from the great door to the dais, three cells across, a floor: a dark edge,
    a teal border with a running wave of pale stitches, an ochre line, then the red field woven
    with short ochre dashes in a staggered lattice. Its ends are bound in bronze with a cream
    fringe; the floor shows past the fringe and the edge. col w c e, row n m s; the middle rows
    repeat every 16 pixels, so as many as needed go between the ends."""
    g = grid(16, 16)
    x0 = {'w': 0, 'c': 16, 'e': 32}[col]
    for y in range(16):
        for x in range(16):
            X, Y = x0 + x, y
            if row == 'n':
                Y = y - 7                                               # the end band from row 7 up
            if row == 's':
                Y = 8 - y
            d = min(X - 1, 46 - X)                                      # how far in from a side
            e = 99 if row == 'm' else (y if row == 'n' else 15 - y) - 2  # how far in from the end
            c = 'R'
            sh = 4 if (y // 8) % 2 else 0
            if y % 8 == 3 and (X - 6 + sh) % 8 in (0, 1):
                c = 'Y'                                                 # the lattice of dashes
            if y % 8 == 4 and (X - 6 + sh) % 8 in (0, 1):
                c = 'y'
            k = min(d, e)
            if k == 3:
                c = 'Y'                                                 # the ochre line
            elif k in (1, 2):
                c = 't'                                                 # the teal border
                along = y if d <= e else X
                if (d if d <= e else e) == 1 and along % 4 == 0 or (d if d <= e else e) == 2 and along % 4 == 2:
                    c = 'T'                                             # its wave of stitches
            elif k == 0:
                c = 'r'                                                 # the edge
            if d < 0:
                c = '.'
            if e < 0:                                                   # the end: binding and fringe
                c = 'y' if e == -1 else ('w' if (X % 2 == 0 and d >= 0) else '.')
                if e == -3 and X % 4:
                    c = '.'
            g[y][x] = c
    return g


def small_rug(field, fd, band, bd, w, h, fringe, motif=None):
    """A small rug, a floor w x h pixels: an edge, a band of `band` with stitches of `bd`, the
    field of `field` with a few `fd` threads, a cream fringe on the `fringe` ends ('we' or 'ns');
    motif(g, x, y) may set the field's pixels."""
    g = grid(w, h)
    for y in range(h):
        for x in range(w):
            ex = x - 2 if 'w' in fringe else x - 1
            ex2 = (w - 3 - x) if 'w' in fringe else (w - 2 - x)
            ey = y - 2 if 'n' in fringe else y - 1
            ey2 = (h - 3 - y) if 'n' in fringe else (h - 2 - y)
            k = min(ex, ex2, ey, ey2)
            if k < 0:
                fr = (('w' in fringe and (ex < 0 or ex2 < 0) and 0 <= min(ey, ey2)) or
                      ('n' in fringe and (ey < 0 or ey2 < 0) and 0 <= min(ex, ex2)))
                edge_y = 'n' in fringe and (ey < 0 or ey2 < 0)
                along = x if edge_y else y
                c = '.'
                if fr and along % 2 == 0:
                    c = 'w' if min(ex, ex2, ey, ey2) == -1 else 'W'
                g[y][x] = c
                continue
            c = field if (x * 3 + y * 5) % 9 else fd
            if k == 0:
                c = DARK.get(field, 'r')
            elif k in (1, 2):
                c = band if (x + y) % 4 else bd
            elif k == 3:
                c = bd
            elif motif:
                c = motif(x, y, c)
            g[y][x] = c
    return g


DARK = {'Y': 'y', 't': 'a', 'r': 'u', 'R': 'r'}


def rug_hearth():
    """For a hearth: ochre wool with a dark red border, a cream fringe at the short ends."""
    return small_rug('Y', 'y', 'r', 'R', 32, 16, 'we',
                     lambda x, y, c: 'R' if y == 7 and 8 <= x <= 23 and x % 3 else c)


def rug_teal():
    """For the family's room, 32x32: teal wool with short ochre dashes in a staggered lattice, a
    dark red band edged in ochre, a cream fringe north and south."""
    def lattice(x, y, c):
        sh = 4 if (y // 6) % 2 else 0
        if y % 6 == 2 and (x + sh) % 8 in (0, 1):
            return 'Y'
        if y % 6 == 3 and (x + sh) % 8 in (0, 1):
            return 'y'
        return c
    return small_rug('t', 't', 'R', 'Y', 32, 32, 'ns', lattice)


def rug_study():
    """For the study: dark red with a band of ochre and teal in turn, a teal stripe along the
    middle, a cream fringe at the short ends."""
    def stripe(x, y, c):
        return 'T' if y == 8 and 7 <= x <= 24 else 't' if y in (7, 9) and 7 <= x <= 24 else c
    g = small_rug('r', 'R', 'Y', 't', 32, 16, 'we', stripe)
    for y in range(16):
        for x in range(32):
            if g[y][x] in 'Yt' and 2 < x < 29 and 0 < y < 15:
                g[y][x] = 'Y' if (x // 2 + y // 2) % 2 else 't'
    return g


def standard(kind):
    """A standard of Reedholm on a face: a rod with round knobs under the plate, the cloth in two
    halves of colour with a pale border, its foot rounded, a gold tassel. a: red and ochre;
    b: teal and red."""
    left, right = ('R', 'Y') if kind == 'a' else ('t', 'R')
    dl, dr = ('r', 'y') if kind == 'a' else ('a', 'r')
    g = grid(16, 16)
    rect(g, 2, 2, 13, 2, 'U'); put(g, 1, 2, 'n'); put(g, 14, 2, 'u')
    for y in range(3, 14):
        for x in range(3, 13):
            if y >= 12 and (x - 3 < y - 11 or 12 - x < y - 11):
                continue                                                # the rounded foot
            c = left if x < 8 else right
            if x == 12 or (y == 12 and x > 7):
                c = dr if x >= 8 else dl                                # in shade
            if x == 3 or y == 3:
                c = 'f'                                                 # the pale border
            g[y][x] = c
    put(g, 7, 14, 'Y'); put(g, 8, 14, 'y'); put(g, 7, 15, 'L')          # the tassel
    return ink(g)


def tapestry():
    """A hanging three cells wide on a face: a rod, a dark red border edged in ochre, and inside
    the lake: a pale sky, a far green shore, teal water with pale ripples, a boat with a cream
    sail in the middle, reeds at both ends; a fringe at its foot."""
    W = 48
    g = grid(W, 16)
    rect(g, 1, 1, W - 2, 1, 'U'); put(g, 0, 1, 'n'); put(g, W - 1, 1, 'u')
    for y in range(2, 15):
        for x in range(2, W - 2):
            b = min(x - 2, W - 3 - x, y - 2, 14 - y)
            if b == 0:
                c = 'r'
            elif b == 1:
                c = 'Y'
            elif y <= 6:
                c = 'C' if y <= 4 else 'c'
            elif y == 7:
                c = 'G' if math.sin(x / 5.0) > -0.3 else 'c'            # the far shore
            else:
                c = 't' if y > 9 else 'a'
                if y in (10, 12) and (x + y * 3) % 7 == 0:
                    c = 'D'
            g[y][x] = c
    rows_at(g, 20, 4, ['...W....', '...WW...', '...WWW..', '...W....', 'UUUUUUU.', '.uuuuu..'])   # the boat
    for x0 in (4, 6, 41, 43):                                           # reeds
        for y in range(7, 13):
            put(g, x0, y, 'G' if y > 8 else 'h')
        put(g, x0, 6, 'U')
    for x in range(2, W - 2):
        g[15][x] = 'r' if x % 2 else '.'                                # the fringe
    return ink(g)


def shields():
    """Three shields on an oak rail on a face, each painted in Reedholm's colours: a heater
    shape, lit on its west edge, a rim and a band across."""
    g = grid(16, 16)
    rect(g, 0, 3, 15, 3, 'U'); rect(g, 0, 4, 15, 4, 'u')
    for x0, body, band in ((1, 'R', 'Y'), (6, 't', 'f'), (11, 'Y', 'r')):
        rows = ['44444', '4bbb4', '4ccc4', '4bbb4', '4bbb4', '.4b4.', '..4..']
        for dy, r in enumerate(rows):
            for dx, ch in enumerate(r):
                c = {'4': '3', 'b': body, 'c': band}.get(ch, '.')
                if ch == '4' and dx == 0:
                    c = '4'
                put(g, x0 + dx, 5 + dy, c)
    return ink(g)


def antlers():
    """A stag's antlers on a round oak plaque on a face: two beams curving up and out, three
    tines each, in pale bone, lit on the west."""
    g = grid(16, 16)
    rows_at(g, 5, 8, ['.UUUU.', 'UnUUUu', 'UUUUUu', '.uuuu.'])           # the plaque
    rows_at(g, 6, 7, ['ff', ])
    for side in (-1, 1):
        cx = 7.5 + side * 1.5
        pts = [(0, 7), (1, 6), (2, 5), (3, 4), (4, 3), (5, 2), (5, 1)]  # the beam, from the skull
        for dx, y in pts:
            put(g, int(cx + side * dx), y, 'f' if side < 0 else 'e')
        for bx, by in ((2, 5), (4, 3)):                                 # tines, up and in
            put(g, int(cx + side * (bx - 1)), by - 1, 'E')
            put(g, int(cx + side * (bx - 1)), by - 2, 'f' if side < 0 else 'e')
    return ink(g)


LAKE = ['....aaaa.Aaaa.......',                                     # drawn by hand: bays and
        '..aaAAAAaAAAAaa.....',                                     # inlets, so it reads as a
        '.aAAddddAAAddAAa....',                                     # shore and not a shape
        'aAAdddddddddddAAa...',
        'aAddddddhhdddddAa...',
        'aAAddddddddddAAa....',
        '.aAAdddAAAAAAAa.....',
        '..aAAAa.aaAAAa......',
        '...aaa....aaa.......']


def lake_map():
    """The map of the lake for the study, two cells: a parchment between two rods; the blue lake
    with its bays and an island, a river coming down into it, brown hills to the east, and a
    red dotted way from Reedholm, a house, round the shore to a cross."""
    W = 32
    g = grid(W, 16)
    rect(g, 1, 1, W - 2, 1, 'n'); rect(g, 1, 14, W - 2, 14, 'U')        # the rods
    for y in range(2, 14):
        for x in range(2, W - 2):
            g[y][x] = 'f' if (x + y * 2) % 13 else 'E'
    for dy, row in enumerate(LAKE):
        for dx, c in enumerate(row):
            if c != '.':
                g[3 + dy][5 + dx - (dx > 12)] = {'a': 'c', 'A': 'c', 'd': 'C', 'h': 'h'}[c]
    put(g, 14, 2, 'c')                                                  # the river from the north
    for x, y in ((23, 3), (26, 5)):                                     # the hills
        rows_at(g, x, y, ['.u..', 'uUu.', 'UUUu'])
    rows_at(g, 3, 9, ['.R.', 'RRR', 'nun'])                             # Reedholm
    for x, y in ((7, 12), (10, 12), (13, 12), (16, 12), (19, 11), (22, 11)):
        put(g, x, y, 'R')
    rows_at(g, 24, 10, ['R.R', '.R.', 'R.R'])
    return ink(g)


def plant(kind):
    """A plant in a pot, 16x24. a: a bay tree clipped round in a stone urn. b: a shrub in
    flower, violet and pink, in a teal glazed pot."""
    g = grid(16, 24)
    if kind == 'a':
        for y in range(1, 15):                                          # the crown
            for x in range(1, 15):
                r = math.hypot((x - 7.5) / 6.5, (y - 7.5) / 6.5) + 0.1 * math.sin(x * 1.7 + y)
                if r < 1:
                    lit_ = (x - 7.5) + (y - 7.5) < -3
                    c = 'h' if lit_ else 'G' if r < 0.8 or (x + y) % 3 else 'g'
                    if (x * 5 + y * 3) % 7 == 0:
                        c = 'H' if lit_ else 'h'
                    if x > 10 and y > 8:
                        c = 'g'
                    g[y][x] = c
        for y in range(14, 17):
            put(g, 7, y, 'U'); put(g, 8, y, 'u')                        # the stem
        rows_at(g, 3, 16, ['4444444444', '.43333332.', '.43333332.', '..433332..', '..433332..',
                           '..433332..', '.44333322.', '.22222222.'])    # the urn
    else:                                                               # a flowering shrub
        for y in range(2, 16):
            for x in range(2, 14):
                r = math.hypot((x - 7.5) / 5.8, (y - 8.5) / 6.5) + 0.12 * math.sin(x * 2.1 + y * 1.3)
                if r < 1:
                    lit_ = (x - 7.5) + (y - 8.5) < -3
                    c = 'G' if (x + y) % 4 else 'g'
                    if lit_:
                        c = 'h'
                    if x > 10 and y > 9:
                        c = 'g'
                    if (x * 7 + y * 5) % 9 == 0 and r < 0.85:
                        c = 'v' if (x + y) % 2 else 'q'                 # blossoms; not '6', kept for cheeks
                    g[y][x] = c
        for y in range(15, 17):
            put(g, 7, y, 'U'); put(g, 8, y, 'u')
        rows_at(g, 3, 16, ['TTTTTTTTTT', '.tTttttta.', '.tTttttta.', '.tTttttta.', '..tTttta..',
                           '..tTttta..', '..aaaaaa..'])                  # the glazed pot
    return ink(g)


def sprites():
    def one(name, frames, what, w=16, h=16):
        return (OUT, sprite_text(name, w, h, frames, what + ' From tools/art/keep.py.'))

    out = []
    for kind in ('', 'b', 'c'):
        out.append(one('wall_keep' + (f'_{kind}' if kind else ''), ends(face(kind)),
                       "The keep's wall, its face: dark timber over grey stone."))
    out.append(one('wall_keep_v', wall_v(), "The keep's wall running north-south between rooms, its top."))
    out.append(one('wall_keep_v_top', wall_v(top_end=True), 'The same, its north end standing free.'))
    out.append(one('wall_keep_v_end', wall_v_end(), 'The same, its south end: the face of the end.'))
    out.append(one('wall_keep_tee', wall_tee(), 'A face with a north-south wall going on south from it.'))
    out.append(one('wall_keep_tee_w', wall_tee('w'), 'A north-south wall with a face joining it from the west.'))
    out.append(one('wall_keep_tee_e', wall_tee('e'), 'A north-south wall with a face joining it from the east.'))
    for sd, nm in (('l', 'west'), ('r', 'east')):
        out.append(one(f'wall_keep_side_{sd}', side(sd), f"The keep's outer {nm} wall, seen from above."))
        out.append(one(f'wall_keep_side_{sd}_tee', side(sd, tee=True), f'The outer {nm} wall where a face leaves it.'))
        out.append(one(f'wall_keep_corner_{sd}', wall_corner(sd), f'The outer {nm} wall meeting the low south wall.'))
        out.append(one(f'keep_window_side_{sd}', [('base', window_side(sd)), ('n0', window_side(sd, True))],
                       f'A window in the outer {nm} wall.'))
    out.append(one('wall_keep_bottom', wall_bottom(), "The keep's low south wall."))
    out.append(one('wall_keep_bottom_tee', wall_bottom_tee(), 'The low south wall where a north-south wall meets it.'))
    out.append(one('keep_door', keep_door(), 'An open door in a face of the keep.'))
    out.append(one('keep_door_side', keep_door_side(), 'An open door in a north-south wall of the keep.'))
    out.append(one('keep_door_in', keep_door_in(), "The keep's way out, in the south wall, from inside."))
    for nm, frames in keep_arch() + keep_gate():
        what = 'An open arch three cells wide' if 'arch' in nm else "The king's hall's great door, open"
        out.append(one(nm, frames, f'{what}, part {nm[-1]}.'))
    for kind in ('', 'b'):
        out.append(one('keep_window' + (f'_{kind}' if kind else ''),
                       [('base', keep_window(kind)), ('n0', keep_window(kind, True))],
                       'A tall light on the lake in a face of the keep.'))
    out.append(one('keep_banner', [('base', keep_banner())], 'A banner of the lake, teal with a pale wave and border.'))
    out.append(one('keep_hearth', [(f'f{f}', keep_hearth(f)) for f in range(3)], 'A great hearth in a face of the keep, its fire burning.'))
    out.append(one('keep_oven', [(f'f{f}', keep_oven(f)) for f in range(2)], "The kitchen's oven in a face, its mouth glowing."))
    out.append(one('keep_brazier', [(f'd{f}', keep_brazier(f, False)) for f in range(2)]
                   + [(f'n{f}', keep_brazier(f, True)) for f in range(3)],
                   'An iron brazier on three legs: low by day, burning high at night.', h=24))
    out.append(one('keep_throne', [('base', keep_throne())], "The king's rustic chair: oak on a block of stone, a pelt over the seat.", h=24))
    for part in 'lcr':
        out.append(one(f'keep_dais_{part}', [('base', keep_dais(part))], f'The low dais of boards, its {part} part.'))
    out.append(one('keep_dais_throne', [('base', keep_dais('c', shade=True))], "The dais's middle under the throne, the chair's soft shadow on it."))
    for part, items in (('head', ''), ('mid', ''), ('mid', 'b'), ('mid', 'c'), ('mid', 'd'), ('foot', '')):
        nm = f'keep_table_{part}' + (f'_{items}' if items else '')
        out.append(one(nm, [('base', keep_table(part, items))], f'The long table, north-south: its {part}.'))
    for sd in 'we':
        for part in ('head', 'mid', 'foot'):
            out.append(one(f'keep_bench_{sd}_{part}', [('base', keep_bench(sd, part))],
                           f"The bench on the long table's {'west' if sd == 'w' else 'east'} side: its {part}."))
    for row in 'nms':
        for col in 'wce':
            nm = 'keep_mat_' + {'n': 'n', 'm': '', 's': 's'}[row] + {'w': 'w', 'c': '', 'e': 'e'}[col]
            if nm == 'keep_mat_':
                nm = 'keep_mat_c'
            out.append(one(nm, [('base', keep_mat(col, row))], 'The rush mat down the hall.'))
    for part in 'lr':
        out.append(one(f'keep_worktable_{part}', [('base', keep_worktable(part))], f"The kitchen's work table, its {part} part."))
    out.append(one('keep_pots', [('base', keep_pots())], 'Pots and ladles on an iron rail, on a face.'))
    cot, bed = keep_cot(), keep_bed()
    out.append(one('keep_cot_head', [('base', cot[:16])], "A guard's cot, two cells long: its north cell, where the sleeper lies."))
    out.append(one('keep_cot', [('base', cot[16:])], "The guard's cot, its south cell."))
    out.append(one('keep_pillar', [('base', keep_pillar())], 'A pillar of the hall, dark timber on a stone foot.', h=32))
    out.append(one('keep_pillar_b', [('base', keep_pillar('b'))], 'The same pillar, another grain.', h=32))
    out.append(one('keep_keys', [('base', keep_keys())], 'A board of keys on a face.'))
    out.append(one('keep_strongbox', [('base', keep_strongbox())], "The castellan's strongbox."))
    out.append(one('keep_bed_head', [('base', bed[:16])], 'A bed of the family, two cells long: its north cell, where the sleeper lies.'))
    out.append(one('keep_bed', [('base', bed[16:])], 'The bed of the family with pelts, its south cell.'))
    out.append(one('keep_washstand', [('base', keep_washstand())], 'A washstand with a basin and a jug.'))
    for name, g, h, what in (('keep_loom', keep_loom(), 32, 'An upright loom, a lake banner half woven on it.'),
                             ('keep_rack', keep_rack(), 24, "The guards' rack: a sword, an axe, a spear and a shield.")):
        for i, part in enumerate('lr'):
            out.append(one(f'{name}_{part}', [('base', [r[i * 16:i * 16 + 16] for r in g])], what, h=h))
    out.append(one('keep_arms', [('base', keep_arms())], 'Two swords crossed behind a round shield, on a face.'))
    out.append(one('keep_basket', [('base', keep_basket())], 'A basket of cloth and wool.'))
    for part in 'ns':
        out.append(one(f'keep_bench_side_{part}', [('base', keep_bench_side(part))], f'A long bench against the west wall, its {part} part.'))
        out.append(one(f'keep_dresser_side_{part}', [('base', keep_dresser_side(part))], f'A dresser against the west wall, its {part} part.'))
    for row in 'nms':                                                   # the long red rug
        for col in 'wce':
            nm = 'keep_runner_' + {'n': 'n', 'm': '', 's': 's'}[row] + {'w': 'w', 'c': '', 'e': 'e'}[col]
            if nm == 'keep_runner_':
                nm = 'keep_runner_c'
            out.append(one(nm, [('base', runner(col, row))], 'The long red rug from the door to the dais.'))
    for name, fn, w, h, what in (('keep_rug_hearth', rug_hearth, 32, 16, 'An ochre rug for a hearth.'),
                                 ('keep_rug_study', rug_study, 32, 16, 'A dark red rug for the study.')):
        g = fn()
        for i, part in enumerate('lr'):
            out.append(one(f'{name}_{part}', [('base', [r[i * 16:i * 16 + 16] for r in g])], what))
    g = rug_teal()
    for j, rp in enumerate('ns'):
        for i, cp in enumerate('we'):
            out.append(one(f'keep_rug_teal_{rp}{cp}', [('base', [r[i * 16:i * 16 + 16] for r in g[j * 16:j * 16 + 16]])],
                           "A teal rug for the family's room."))
    for kind in 'ab':
        out.append(one(f'keep_standard_{kind}', [('base', standard(kind))], "A standard of Reedholm on a face."))
    g = tapestry()
    for i, part in enumerate('lcr'):
        out.append(one(f'keep_tapestry_{part}', [('base', [r[i * 16:i * 16 + 16] for r in g])], 'A hanging of the lake, three cells.'))
    out.append(one('keep_shields', [('base', shields())], 'Three painted shields on a rail, on a face.'))
    out.append(one('keep_antlers', [('base', antlers())], "A stag's antlers on an oak plaque, on a face."))
    g = lake_map()
    for i, part in enumerate('lr'):
        out.append(one(f'keep_lakemap_{part}', [('base', [r[i * 16:i * 16 + 16] for r in g])], 'The map of the lake, on a face.'))
    for kind in 'ab':
        out.append(one(f'keep_plant_{kind}', [('base', plant(kind))], 'A plant in a pot.', h=24))
    return out
