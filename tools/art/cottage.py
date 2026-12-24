"""Things people look at in the homes of Thornwick, some of them changing with the story
(docs/ART_GUIDE.md, homes.py draws their group):

  shelf_shells_{l,r}          three shelves on the wall, two cells: twenty-one shells, small to large.
  shelf_dust_{l,r}            the same shelves, twenty-one bare rounds in the dust.
  shelf_shell_one_{l,r}       the same shelves, clean, one shell.
  wall_notches_two            two rows of notches on the plaster, the heights of two children.
  wall_notches_gone           one row, and beside it a paler patch where the other was.
  wall_notches_one            the other row, alone.
  window_stars                the window with curtains sewn with little stars.
  bed_patched{_head,}         a single bed, its green blanket patched and stitched with fishing line.
  bed_nilo{_head,}            a blue one, a shell on the pillow; bed_nilo_crumbs{_head,}, crumbs all over.
  bed_mira{_head,}            a violet one, perfectly made.
  table_family_{n,s}          the long table, three plates (one chipped) and three cups;
                              table_two_plates_{n,s}, table_three_plates_{n,s}.
  bucket_sand                 a bucket standing in wet sand; sand_wet_{nw,es,e}, its trail.
  wall_saw_big_{l,r}          a saw for two, two cells long, a tall wooden handle at each end.

The shelves, notches and saw are 16x24 overlays on the wall's low row, the window 16x16. Standard library only."""
import objects
import topdown
from common import grid, sprite_text
from furnish import table_long
from rooms import ink, put, rect, rows_at

OUT = 'assets/sprites/tiles/cottage.sprite'


# ---------- the shelf of shells ----------
SHELVES = (3, 9, 16)                                                # each space's first row
DEEP = (5, 6, 6)                                                    # and its height, over a plank
SLOTS = [2 + 4 * i for i in range(7)]


def shelf(state):
    """32x24. The shells grow along each shelf and from the top one down."""
    g = grid(32, 24)
    rect(g, 1, 1, 30, 22, 'U')
    rect(g, 1, 1, 30, 1, 'S'); rect(g, 1, 1, 1, 22, 'n')
    for s, (y, h) in enumerate(zip(SHELVES, DEEP)):
        rect(g, 2, y - 1, 29, y + h - 2, 'u')
        rect(g, 2, y + h - 1, 29, y + h - 1, 'n')                   # the plank, lit
        floor = y + h - 2
        if state == 'dust':
            rect(g, 2, floor - 1, 29, floor, '3')
            rect(g, 2, floor - 2, 29, floor - 2, '2')
        for i, x in enumerate(SLOTS):
            if state == 'dust':
                w = 2 if s == 0 else 3
                rect(g, x, floor - 1, x + w - 1, floor, 'K')
            elif state == 'full' or (s, i) == (0, 0):
                a, b = (('W', 'O'), ('O', 'o'), ('5', 'v'))[(i + s) % 3]
                shell = (['.a.', 'aab'], ['.a.', 'aab', 'aab'], ['.aa', 'aab', 'aab', '.b.'])[s]
                if state == 'one':
                    shell = ['.aa', 'aab', 'aab']
                rows_at(g, x, floor - len(shell) + 1, [r.replace('a', a).replace('b', b) for r in shell])
    return ink(g)


# ---------- the notches ----------
def notches(rows, pale=False):
    """Marks cut in the plaster, one over the other: `m` the elder's, `n` the younger's, who has
    grown a lot this year."""
    g = grid(16, 24)
    if pale:
        rect(g, 9, 3, 14, 21, 'W')                                  # where nothing has hung or been cut
        rect(g, 9, 21, 14, 21, 'x'); rect(g, 14, 3, 14, 21, 'x')
    for x, ys in (('m', (3, 6, 9, 12, 15, 18)), ('n', (6, 13, 15, 17, 19))):
        if x in rows:
            x0 = 2 if x == 'm' else 9
            for y in ys:
                rect(g, x0, y, x0 + 4, y, 'u'); put(g, x0 + 4, y, 'U')
            rect(g, x0, ys[0], x0 + 4, ys[0], 'R' if x == 'm' else 'B')   # this year's, in chalk
    return g


# ---------- the window ----------
def window_stars():
    rows = [list(r) for r in objects.window()[0][1]]
    for y in range(3, 10):
        for x in range(1, 15):
            if x <= 5 or x >= 10:
                rows[y][x] = 'B' if x not in (5, 10) else 'b'       # the curtains, drawn back
    for x in range(1, 15):
        rows[2][x] = 'n'                                            # their rod
    for x, y in ((2, 4), (4, 6), (2, 8), (12, 4), (11, 7), (13, 8)):
        put(rows, x, y, 'L')
    return rows


# ---------- the beds ----------
def bed(cloth, dark, dots, hem):
    """32 rows: the single bed with a blanket of another colour."""
    swap = {'R': cloth, 'r': dark, 'o': dots}
    g = [[swap.get(c, c) for c in r] for r in topdown.rows('bed_long')]
    rect(g, 2, 26, 12, 26, hem)
    return g


def bed_patched():
    """A green blanket, two big patches held by pale stitches."""
    g = bed('G', 'g', 'G', 'h')
    for x, y, w, h, c in ((3, 17, 4, 3, 'n'), (7, 22, 5, 3, 'c')):
        rect(g, x, y, x + w - 1, y + h - 1, c)
        for i in range(0, w, 2):
            put(g, x + i, y - 1, 'W'); put(g, x + i, y + h, 'W')
        for k in range(0, h, 2):
            put(g, x - 1, y + k, 'W'); put(g, x + w, y + k, 'W')
    for x, y in ((9, 17), (10, 18), (9, 19), (10, 20)):             # a tear sewn up with fishing line
        put(g, x, y, 'W')
    return g


def bed_nilo(crumbs=False):
    g = bed('c', 'B', 'B', 'C')
    if crumbs:
        for i, (x, y) in enumerate(((4, 9), (7, 10), (10, 9), (5, 13), (9, 14), (3, 17), (6, 16), (10, 17), (8, 19), (4, 20),
                                    (11, 20), (6, 22), (9, 23), (3, 24), (7, 25), (11, 25))):
            put(g, x, y, 'y' if y < 16 else 'O'); put(g, x + 1, y, 'U' if i % 3 == 0 else g[y][x + 1])
    else:
        rows_at(g, 5, 7, ['.OWO.', 'OWOWO', 'OWOWO', '.OWO.', '..o..'])   # a shell on the pillow
    return g


# ---------- the family's table ----------
PLATE = ['.WWW.', 'W555W', '.WWW.']
CHIPPED = ['.WWm.', 'W55mn', '.WWW.']
CUP = ['cCc', 'cBc', '.B.']


def table_family(plates, cups=0):
    """The long table of furnish.py, 16x32, laid otherwise. With cups, the last plate is chipped."""
    g = [r[:] for r in table_long()]
    rect(g, 2, 3, 12, 23, 'n')
    for x, y0, y1 in ((8, 8, 9), (6, 14, 16), (10, 22, 23), (4, 22, 23)):
        rect(g, x, y0, x, y1, 'U')
    spots = {3: ((2, 4), (7, 11), (2, 18)), 2: ((4, 5), (6, 17))}[plates]
    for i, (x, y) in enumerate(spots):
        rows_at(g, x, y, CHIPPED if cups and i == 2 else PLATE)
    for x, y in ((9, 4), (3, 11), (9, 18))[:cups]:
        rows_at(g, x, y, CUP)
    return g


# ---------- the wet sand ----------
def bucket_sand():
    """A bucket standing in wet sand."""
    g = grid(16, 16)
    rows_at(g, 4, 1, ['..3333..', '.3....3.', '3......3'])          # the handle
    rect(g, 4, 4, 11, 12, 'n'); rect(g, 10, 5, 11, 12, 'U')
    rect(g, 5, 4, 10, 5, 'u')
    for y in (7, 11):
        rect(g, 4, y, 11, y, '4'); rect(g, 10, y, 11, y, '3')
    g = ink(g)
    rows_at(g, 1, 13, ['.yy........yy.', 'yyyyyyyyyyyyyy', '..yyyyyyyyyy..'])
    for x, y in ((3, 14), (7, 15), (11, 14), (9, 14)):
        put(g, x, y, 'U')
    return g


def sand(sides):
    """A strip of wet sand on the floor, 16x16, from the cell's middle to each of `sides`."""
    g = grid(16, 16)
    rag = (0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 0)
    for y in range(16):
        for x in range(16):
            v, h = 5 + rag[y] <= x <= 10 - rag[15 - y], 5 + rag[x] <= y <= 10 - rag[15 - x]
            if (v and ('n' in sides and y <= 10 or 's' in sides and y >= 5)
                    or h and ('w' in sides and x <= 10 or 'e' in sides and x >= 5)):
                g[y][x] = 'U' if (x * 5 + y * 3) % 11 == 0 else 'y' if (x + 2 * y) % 7 else 'Y'
    return g


# ---------- the saw ----------
def saw():
    """32x24: a straight dark blade, a row of big teeth, an upright handle at each end."""
    g = grid(32, 24)
    rect(g, 4, 8, 27, 11, '3'); rect(g, 4, 8, 27, 8, '5'); rect(g, 4, 11, 27, 11, '2')
    for x in (2, 28):
        rect(g, x, 4, x + 1, 13, 'n'); rect(g, x + 1, 5, x + 1, 13, 'U'); put(g, x, 4, 'S')
    g = ink(g)
    for x in range(4, 28, 6):                                       # four big teeth, to tell it from afar
        rows_at(g, x, 12, ['222222', '.2222.', '.2222.', '..22..', '..22..'])
    return g


def sprites():
    out = []

    def one(name, rows, what):
        out.append((OUT, sprite_text(name, len(rows[0]), len(rows), [('base', rows)], what)))

    def pair(name, g, what):
        for side, x, word in (('l', 0, 'west'), ('r', 16, 'east')):
            one(f'{name}_{side}', [r[x:x + 16] for r in g], f'{what}: the {word} half.')
    pair('shelf_shells', shelf('full'), 'Three shelves, twenty-one shells from the smallest to the largest')
    pair('shelf_dust', shelf('dust'), 'The shelves, twenty-one rounds in the dust')
    pair('shelf_shell_one', shelf('one'), 'The shelves, one shell')
    one('wall_notches_two', notches('mn'), "Two rows of notches, two children's heights.")
    one('wall_notches_gone', notches('m', True), 'One row of notches, a paler patch beside it.')
    one('wall_notches_one', notches('n'), "One row of notches, the younger child's.")
    one('window_stars', window_stars(), 'The window, its curtains sewn with little stars.')
    for name, b, what in (('bed_patched', bed_patched(), 'its green blanket patched with fishing line'),
                          ('bed_nilo', bed_nilo(), "the boy's, blue, a shell on the pillow"),
                          ('bed_nilo_crumbs', bed_nilo(True), "the boy's, blue, full of crumbs"),
                          ('bed_mira', bed('P', 'p', 'P', 'v'), 'violet, perfectly made')):
        one(name + '_head', b[:16], f'A single bed, {what}: the head.')
        one(name, b[16:], f'A single bed, {what}: the foot.')
    for name, g, what in (('table_family', table_family(3, 3), 'three plates, one chipped, and three cups'),
                          ('table_two_plates', table_family(2), 'two plates'),
                          ('table_three_plates', table_family(3), 'three plates')):
        one(name + '_n', g[:16], f'A long table, {what}: the north half.')
        one(name + '_s', g[16:], f'A long table, {what}: the south half.')
    one('bucket_sand', bucket_sand(), 'A bucket standing in wet sand.')
    for sides in ('nw', 'es', 'e'):
        one('sand_wet_' + sides, sand(sides), 'A strip of wet sand on the floor, open to: ' + ' '.join(sides) + '.')
    pair('wall_saw_big', saw(), 'A saw for two on the wall')
    return out
