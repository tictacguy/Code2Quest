"""Furniture at the scale of the people, for the interiors laid out as in docs/ART_GUIDE.md: a
chair takes a cell, a table two or four, a bed two, and the tall pieces stand on one cell against
the back wall and rise a cell over its face.

  stair_up_{w,m,e}_{n,s}     a flight of six steps along the back wall, three cells long and
                             two deep, rising east into the corner: each step a strip of boards
                             higher than the one west of it, the stringer's face a wedge that
                             grows to the east under a railing. The north cells are 16x32 and
                             rise over the wall's face; the foot is the west column.
  stair_down_{w,m,e}_{n,s}   the same opening going down: the steps sink east into the dark of
                             the cellar, a railing along the south rim.
  stair_down_round_{w,e}_{n,s}  the same opening two cells long, for the lighthouse.
  stair_rug                  the rug under Grandpa's door, as wide as the door and half a cell
                             deep, in the upper half of its cell.
  stair_rug_{up,down}_{n,s}  the same rug turned, beside the first step of a flight of three cells
  stair_rug_round            up, of any flight down and of the lighthouse's flight up: as long as
                             the side it touches, in the right half of its one or two cells.
  table_sq_{nw,ne,sw,se}     a square table of four cells laid for four: plates, mugs, a jug.
  table_wares_{nw,ne,sw,se}  Pell's table of wares, four cells: herbs, bottles, lozenges, pouches.
  table_long_{n,s}           a table one cell wide and two long, two plates on it.
  sideboard_tall             a dresser for the plates, 16x32: a rack of two shelves over a
                             cupboard with two doors.
  dresser_tall, dresser_low  a chest of three drawers against the back wall, 16x32, a candle
                             on its top, or nothing.

Every piece covers whole cells and stands on its cell's bottom row but one, as the rest of the
furniture. Keys as in tools/art/rooms.py. Standard library only."""
from common import grid
from rooms import box, ink, plate, put, rect, rows_at

# ---------- stairs ----------
STEPS = 6
SW = 8                              # each step 8 px wide, six in three cells
ELEV = [3, 5, 8, 10, 13, 15]        # how high each tread stands over the floor
NORTH, SOUTH = 16, 45               # the foot's north and south edges in the 48x48 drawing


def flight(steps=STEPS, elev=ELEV, north=NORTH, south=SOUTH, h=48):
    """The stairs up, 48x48: rows 16..47 are the foot (two cells), rows 0..15 rise over the wall.
    With other numbers, a shorter or shallower flight of the same make."""
    NORTH, SOUTH, STEPS, ELEV = north, south, steps, elev
    w = steps * SW
    g = grid(w, h)
    for i in range(STEPS):
        xa, xb = i * SW, i * SW + SW - 1
        e = ELEV[i]
        top, bot = NORTH - e, SOUTH - e
        for x in range(xa, xb + 1):
            for y in range(top, bot + 1):
                c = 'n'
                if x == xa:
                    c = 'S'                                         # the nosing, lit
                elif x == xb:
                    c = 'U'                                         # under the next step's edge
                elif (y - top + 3 * i) % 10 == 9:
                    c = 'U'                                         # a joint across the boards
                put(g, x, y, c)
            for y in range(bot + 1, SOUTH + 1):                     # the stringer's face
                put(g, x, y, 'u' if y in (bot + 1, SOUTH) else 'U')
        if i:                                                       # the riser's edge, in shade
            for y in range(top, top + ELEV[i] - ELEV[i - 1]):
                put(g, xa, y, 'U')
    for x in range(1, w):                                           # the handrail, 9 px over the treads
        i = min(x // SW, STEPS - 1)
        nxt = ELEV[min(i + 1, STEPS - 1)]
        e = ELEV[i] + (nxt - ELEV[i]) * (x % SW) / SW
        y = round(SOUTH - e - 9)
        put(g, x, y, 'S'); put(g, x, y + 1, 'U')
        if x % 6 == 3:                                              # a baluster
            for yy in range(y + 2, SOUTH - ELEV[i] + 1):
                put(g, x, yy, 'u')
    for y in range(SOUTH - 13, SOUTH + 1):                          # the newel post at the foot
        put(g, 0, y, 'n'); put(g, 1, y, 'U')
    put(g, 0, SOUTH - 14, 'S'); put(g, 1, SOUTH - 14, 'S')
    return ink(g)


def well(w=48, steps=STEPS):
    """The stairs down, by default 48x48 as flight(): an opening in the floor, its north side a
    stone face lit at the top and darker as it goes down, the steps going down east, each a step
    darker and with its lit nosing, the floor's edge in front and a railing along the south rim. The
    way in is from the west. With other numbers, a shorter opening of the same make."""
    e = w - 2
    g = grid(w, 48)
    rect(g, 2, NORTH, e, SOUTH - 1, 'K')                            # the dark below
    for dy, c in enumerate('43221'):                                   # the north side, lit at the top
        rect(g, 2, NORTH + dy, e, NORTH + dy, c)
    for x in range(5, e, 9):                                        # its joints
        rect(g, x, NORTH + 1, x, NORTH + 3, '1')
    shades = [('S', 'n', 'U'), ('S', 'n', 'U'), ('n', 'U', 'u'), ('n', 'U', 'u'), ('U', 'u', 'K'), ('u', 'K', 'K')]
    shades = shades if steps == 6 else shades[1:2] + shades[2:3] + shades[4:]
    for i in range(steps):
        xa, xb = 2 + i * 7, min(2 + i * 7 + 6, e)
        top = NORTH + 5 + (2 + 3 * i) // 2
        lit, face, dark = shades[i]
        rect(g, xa, top, xb, SOUTH - 1, face)
        rect(g, xa, top, xb, top, lit)                              # the nosing, seen from above
        rect(g, xb, top + 1, xb, SOUTH - 1, dark)                   # the drop to the next step
    rect(g, 1, SOUTH, e, SOUTH, 'S'); rect(g, 1, SOUTH + 1, e, SOUTH + 1, 'U')  # the floor's edge
    rect(g, 1, NORTH - 1, 1, SOUTH + 1, 'U')                        # the west rim
    for x in range(2, w - 1):                                      # the railing on the south rim
        put(g, x, SOUTH - 10, 'S'); put(g, x, SOUTH - 9, 'U')
        if x % 6 == 4:
            rect(g, x, SOUTH - 8, x, SOUTH - 1, 'u')
    rect(g, 0, SOUTH - 14, 0, SOUTH + 1, 'n'); rect(g, 1, SOUTH - 14, 1, SOUTH - 10, 'U')  # the newel
    return ink(g)


# Where a flight shows its side to the west, in pixel rows from the top of its foot's cell: the
# whole side of a flight up, outline and post included, and the first step of one going down. The
# flights up stand on the back wall's floor line, which their first tread rises over (to -20 and
# to -2): the rug lies on the floor, so it starts there.
MOUTHS = {'up': (-16, 14), 'round': (0, 14), 'down': (-10, 12)}
DOOR = 1, 14                        # Grandpa's door, in pixel columns of its cell, frame included


def stair_rug(n):
    """The rug at the mouth of a flight, n pixels wide and half a cell deep, as it lies under a
    door: red with a gold line, a fringe at the two ends and a gold lozenge or two."""
    g = grid(n, 8)
    rect(g, 0, 0, n - 1, 7, 'R')
    rect(g, 0, 0, n - 1, 0, 'r'); rect(g, 0, 7, n - 1, 7, 'r')       # the long edges
    rect(g, 2, 1, n - 3, 1, 'Y'); rect(g, 2, 6, n - 3, 6, 'Y')
    for x in (0, n - 1):                                            # the fringe at the two ends
        for y in range(8):
            put(g, x, y, 'L' if y % 2 else 'y')
    for x in (2, n - 3):
        rect(g, x, 1, x, 6, 'Y')
    if n < 20:
        rows_at(g, (n - 5) // 2, 2, ['..Y..', '.YoY.', '.YoY.', '..Y..'] if n % 2 else
                ['..YY.', '.YooY', '.YooY', '..YY.'])
    else:
        x = n // 5
        rows_at(g, x, 2, ['..YY..', '.YooY.', '.YooY.', '..YY..'])
        rows_at(g, n - x - 6, 2, ['..YY..', '.YooY.', '.YooY.', '..YY..'])
    return g


def stair_rugs():
    """[(name, rows)]: the rug under Grandpa's door, against the door, and the rugs beside each kind
    of flight, against its first step, as long as its side: over one cell or two."""
    g = grid(16, 16)
    rows_at(g, DOOR[0], 0, [''.join(r) for r in stair_rug(DOOR[1] - DOOR[0] + 1)])
    out = [('stair_rug', g)]
    for kind, (top, bottom) in MOUTHS.items():
        g = grid(16, 32)
        rug = [''.join(reversed(c)) for c in zip(*stair_rug(bottom - top + 1))]
        rows_at(g, 8, 16 + top, rug)
        if top < 0:
            out.append((f'stair_rug_{kind}_n', g[:16]))
        out.append((f'stair_rug_{kind}_s' if top < 0 else f'stair_rug_{kind}', g[16:]))
    return out


def cells(g, names):
    """Cut a drawing into one sprite per cell, west to east and north to south: the north row
    keeps everything over it, so its sprites are taller."""
    h, rows, w = len(g), len(names), len(g[0]) // 16
    out = []
    bottoms = [h - 16 * k for k in range(rows)][::-1]
    for r, bottom in enumerate(bottoms):
        top = 0 if r == 0 else bottom - 16
        for c in range(w):
            out.append((names[r][c], [row[16 * c:16 * c + 16] for row in g[top:bottom]]))
    return out


# ---------- tables ----------
def table_sq():
    """A square table of four cells, 32x32, laid for four: a deep top with its grain and lit
    front edge, a plate before each chair (two on the west side, two on the east), a mug by
    each plate, a jug and a loaf in the middle; a short apron, four legs."""
    g = grid(32, 32)
    box(g, 1, 30, 3, 20, 5)                                         # the top and the apron
    for x, y in ((6, 11), (9, 20), (16, 6), (24, 12), (20, 21), (26, 7), (12, 13)):  # the grain
        rect(g, x, y, x + 2, y, 'U')
    for x0, y0 in ((4, 5), (4, 15), (21, 5), (21, 15)):             # a plate at each seat
        rows_at(g, x0, y0, ['.WWWW.', 'W5555W', '.WWWW.'])
    for x0, y0 in ((10, 5), (10, 15), (19, 8), (19, 18)):           # a pewter mug by each plate
        rows_at(g, x0, y0, ['44', '33'])
    rows_at(g, 14, 10, ['.mm.', 'mBBm', 'mcBm', '.mm.'])            # the jug
    rows_at(g, 13, 16, ['.yy.', 'yYYy', '.yy.'])                    # the loaf
    for x in (2, 3, 27, 28):                                        # the legs
        for y in (28, 29):
            put(g, x, y, 'u')
    return ink(g)

def table_wares():
    """Pell's table of wares, 32x32, four cells: on a plank top, bunches of dried herbs tied
    with string, a row of stoppered bottles (green tonic, clear drops, a red fire flask), a jar of
    honey lozenges, cloth pouches drawn shut, a basket of roots and a copper charm; a short apron,
    four legs."""
    g = grid(32, 32)
    box(g, 1, 30, 3, 20, 5)
    for x0 in (3, 8):                                               # bunches of herbs
        rows_at(g, x0, 4, ['.G.G.', 'GgGgG', 'gGgGg', '.gGg.', '..y..', '..n..'])
    for k, (c, d) in enumerate((('T', 't'), ('5', '4'), ('T', 't'), ('o', 'R'))):  # bottles
        rows_at(g, 15 + k * 4, 4, ['.U.', '.' + d + '.', c + c + d, c + c + d, d + d + d])
    rows_at(g, 3, 12, ['.mmmm.', 'mYLYLm', 'mLYLYm', 'mYLYLm', '.mmmm.'])  # the jar of lozenges
    for x0 in (11, 16):                                             # pouches drawn shut
        rows_at(g, x0, 12, ['.uu.', 'XZZX', 'ZZZZ', 'XXXX'])
    rows_at(g, 21, 11, ['.UUUUUU.', 'UnUnnUnU', 'UyUnyUnU', '.UUUUUU.'])   # a basket of roots
    rows_at(g, 9, 18, ['.M.', 'MNM', '.M.'])                        # a copper charm
    rows_at(g, 20, 17, ['xxxxx', 'XxXxX'])                          # a folded cloth of hearth ash
    for x in (2, 3, 27, 28):
        for y in (28, 29):
            put(g, x, y, 'u')
    return ink(g)

def table_long():
    """A table one cell wide and two long, 16x32, seen from above: a deep plank top with its rim
    lit and the grain running along it, two plates on it, a short apron at its foot, two legs."""
    g = grid(16, 32)
    box(g, 1, 14, 2, 23, 3)
    rect(g, 1, 2, 12, 2, 'S'); rect(g, 1, 3, 1, 24, 'S')            # the top's rim, lit
    for x, y0, y1 in ((4, 8, 14), (7, 3, 7), (10, 10, 18), (5, 19, 23), (11, 21, 24)):  # grain along the planks
        rect(g, x, y0, x, y1, 'U')
    rows_at(g, 4, 4, ['.WWW.', 'W555W', '.WWW.'])                   # a plate
    rows_at(g, 6, 19, ['.WWW.', 'W555W', '.WWW.'])                  # another
    for x in (2, 12):
        put(g, x, 28, 'u'); put(g, x + 1, 28, 'u'); put(g, x, 29, 'u')
    return ink(g)


# ---------- tall pieces ----------
def sideboard_tall():
    """The dresser for the plates, 16x40, against the back wall: two shelves of plates and cups on a dark back board, a
    cupboard under them with two doors and brass knobs."""
    g = grid(16, 40)
    rect(g, 2, 1, 13, 16, 'u')                                      # the back board
    rect(g, 2, 1, 13, 1, 'n')
    for cx in (4, 7, 10):
        plate(g, cx, 4 if cx != 7 else 5)
    rect(g, 2, 7, 13, 7, 'n'); rect(g, 2, 8, 13, 8, 'U')            # the first shelf
    rows_at(g, 3, 10, ['qq.qq', 'QQ.QQ', 'QQ.QQ'])                  # cups
    rows_at(g, 9, 10, ['nnnn', 'yUUy', '.yy.'])                     # a bowl
    rect(g, 2, 13, 13, 13, 'n'); rect(g, 2, 14, 13, 14, 'U')        # the second
    box(g, 1, 14, 16, 4, 11)                                        # the cupboard
    rect(g, 2, 21, 6, 28, 'U'); rect(g, 7, 21, 11, 28, 'U')         # its doors
    rect(g, 6, 20, 7, 29, 'u')
    put(g, 5, 24, 'Y'); put(g, 8, 24, 'Y')
    return on_wall(g)


def on_wall(g):
    """The shadow a piece standing against the back wall throws on it, one column on its right,
    down to the floor. Its last 8 rows stay empty: the feet stand by the skirting, not out in
    the room."""
    g = ink(g)
    floor = len(g) - 16
    for y in range(2, floor):
        if g[y][15] == '.' and g[y - 1][14] != '.':
            g[y][15] = 'x' if y < floor - 3 else '2'
    return g


def dresser_tall(candle=True):
    """A chest of three drawers against the back wall, 16x32, a candle in a dish on its top, or
    nothing."""
    g = grid(16, 32)
    box(g, 1, 13, 4, 5, 14)
    for i in range(3):
        y = 9 + i * 4
        rect(g, 2, y, 10, y + 3, 'U')
        rect(g, 2, y + 3, 10, y + 3, 'u')
        rect(g, 2, y, 10, y, 'n')
        put(g, 6, y + 2, 'Y'); put(g, 7, y + 2, 'Y')
    if candle:
        rows_at(g, 8, 2, ['.L.', '.W.', 'WWW', 'x3x'])
    return on_wall(g)


def table_long_broken():
    """The same table the morning after it gave way, 16x32: the top split across the middle and
    fallen in, each half sloping down into the break, the north half lit, the south half in shade,
    a ragged edge and a few splinters along the split; the legs at the foot splayed, one snapped
    and lying on the floor, the plate and the cup slid into the break."""
    g = grid(16, 32)
    jag = [0, 0, 1, 1, 0, -1, 0, 1, 2, 1, 0, 0, 1, 0]
    brk = {x: 13 + x // 6 + jag[x - 1] for x in range(1, 15)}     # where the north half ends
    for x in range(1, 15):
        rect(g, x, 2, x, brk[x], 'n')                               # the north half, sloping to us
        put(g, x, brk[x], 'S')                                      # its broken edge, catching the light
        rect(g, x, brk[x] + 3, x, 23, 'U')                          # the south half, sloping away
        rect(g, x, brk[x] + 3, x, brk[x] + 4, 'u')                  # the deep of the break
    for x, y in ((3, 6), (9, 10), (6, 12)):                         # grain
        rect(g, x, y, x + 2, y, 'U')
    rect(g, 2, 9, 12, 9, 'U')
    rect(g, 2, 21, 12, 21, 'u')                                     # a joint on the south half
    for x, dy in ((4, 1), (10, 2), (13, 1)):                        # splinters at the split
        put(g, x, brk[x] + dy, 'S')
    rows_at(g, 4, 4, ['.WWW.', 'W555W', '.WWW.'])                   # the plate left on it
    rows_at(g, 6, brk[6] + 3, ['W55W', '.55.'])                     # the other, slid in
    rows_at(g, 11, 18, ['Qq', 'QQ'])                                # the cup on its side
    box(g, 1, 14, 22, 2, 3)                                         # the south edge and its apron
    for k in range(3):                                              # the legs, splayed
        put(g, 2 - k // 2, 27 + k, 'u'); put(g, 13 + k // 2, 27 + k, 'u')
    rows_at(g, 5, 30, ['SnnnnU'])                                   # a snapped leg on the floor
    put(g, 12, 31, 'S')
    return ink(g)


def sea_chart():
    """A sea chart on a board, 16x24, standing against a curved wall: an oak frame, the chart
    pinned in it, pale sea with two islands, a dotted course between them and a small compass
    rose; two legs that lean the board on the wall."""
    g = grid(16, 24)
    rect(g, 1, 2, 13, 17, 'U'); rect(g, 1, 2, 13, 2, 'n'); rect(g, 1, 2, 1, 17, 'n')
    rect(g, 14, 3, 14, 17, 'u')                                     # the board's edge, in shade
    rows_at(g, 3, 4, ['DDDDDDDDD',
                      'DDZZDDDRD',
                      'DZZZZDlWl',
                      'DZXZZDDlD',
                      'DDZZXDDDD',
                      'DDDZZDDDD',
                      'DDDDDRDDD',
                      'DDDDDDDRD',
                      'DDRDDDDDD',
                      'DDDDDDZZD',
                      'DDDDDZZXD',
                      'DDDDDDDDD'])
    rect(g, 3, 15, 11, 15, 'E')                                     # the chart's lower edge, curling
    put(g, 3, 4, 'Y'); put(g, 11, 4, 'Y')                           # pins
    for y in range(18, 23):                                         # the legs
        put(g, 3, y, 'U'); put(g, 12, y, 'u')
    return ink(g)


def pieces():
    """[(name, w, h, rows)] for every piece."""
    out = []
    for kind, g in (('up', flight()), ('down', well())):
        names = [[f'stair_{kind}_{c}_n' for c in 'wme'], [f'stair_{kind}_{c}_s' for c in 'wme']]
        for name, rows in cells(g, names):
            out.append((name, 16, len(rows), rows))
    for name, rows in cells(table_sq(), [['table_sq_nw', 'table_sq_ne'], ['table_sq_sw', 'table_sq_se']]):
        out.append((name, 16, len(rows), rows))
    for name, rows in cells(table_wares(), [['table_wares_nw', 'table_wares_ne'], ['table_wares_sw', 'table_wares_se']]):
        out.append((name, 16, len(rows), rows))
    for name, rows in cells(table_long(), [['table_long_n'], ['table_long_s']]):
        out.append((name, 16, len(rows), rows))
    for name, rows in cells(table_long_broken(), [['table_long_broken_n'], ['table_long_broken_s']]):
        out.append((name, 16, len(rows), rows))
    round_ = flight(steps=4, elev=[4, 8, 11, 15], north=19, south=29, h=32)
    for name, rows in cells(round_, [['stair_round_w', 'stair_round_e']]):
        out.append((name, 16, len(rows), rows))
    down = well(w=32, steps=4)
    for name, rows in cells(down, [['stair_down_round_w_n', 'stair_down_round_e_n'], ['stair_down_round_w_s', 'stair_down_round_e_s']]):
        out.append((name, 16, len(rows), rows))
    out += [(name, 16, 16, rows) for name, rows in stair_rugs()]
    out.append(('sea_chart', 16, 24, sea_chart()))
    out.append(('sideboard_tall', 16, 40, sideboard_tall()))
    out.append(('dresser_tall', 16, 32, dresser_tall()))
    out.append(('dresser_low', 16, 32, dresser_tall(candle=False)))
    return out
