"""What changes with the story in the house of Ommelda, Mira and Nilo
(docs/ART_GUIDE.md, homes.py draws their group):

  shelf_shells_{l,r}          three shelves on the wall, two cells: twenty-one shells, small to large.
  shelf_dust_{l,r}            the same shelves, twenty-one clean rounds in pale dust.
  shelf_shell_one_{l,r}       the same shelves, clean, one shell.
  wall_notches_two            two rows of notches on the plaster, the heights of two children.
  wall_notches_gone           one row, and beside it a paler patch where the other was.
  wall_notches_one            the other row, alone.
  bed_nilo{_head,}            a blue bed, two shells by the pillow and a few crumbs;
                              bed_nilo_crumbs{_head,}, crumbs all over.
  bed_mira{_head,}            a violet one, perfectly made.
  table_family_{n,s}          the long table, three plates (one chipped) and three cups;
                              table_two_plates_{n,s}, table_three_plates_{n,s}.
  bucket_sand                 a bucket standing in wet sand; sand_trail_{1..6}, what
                              spilt from it on the way to the door, the last two over the carpet.

The shelves and notches are 16x24 overlays on the wall's low row. Standard library only."""
import random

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
            rect(g, 2, y - 1, 29, floor, '4')                       # a coat of pale dust, in shade at the back
            rect(g, 2, y - 1, 29, y - 1, '3')
        for i, x in enumerate(SLOTS):
            if state == 'dust':
                # a clean round of wood in it, one nearer, one farther
                clean = ['zUz', 'UUU', 'zUz'] if s == 0 else ['.UU.', 'UUUU', 'UUUU', '.UU.']
                rows_at(g, x, y - 1 + (h - len(clean)) * (i % 2), clean)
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


# ---------- the beds ----------
def bed(cloth, dark, dots, hem):
    """32 rows: the single bed with a blanket of another colour."""
    swap = {'R': cloth, 'r': dark, 'o': dots}
    g = [[swap.get(c, c) for c in r] for r in topdown.rows('bed_long')]
    rect(g, 2, 26, 12, 26, hem)
    return g


def bed_nilo(crumbs=False):
    g = bed('c', 'B', 'B', 'C')
    if crumbs:
        for i, (x, y) in enumerate(((4, 9), (7, 10), (10, 9), (5, 13), (9, 14), (3, 17), (6, 16), (10, 17), (8, 19), (4, 20),
                                    (11, 20), (6, 22), (9, 23), (3, 24), (7, 25), (11, 25))):
            put(g, x, y, 'y' if y < 16 else 'O'); put(g, x + 1, y, 'U' if i % 3 == 0 else g[y][x + 1])
    else:
        rows_at(g, 3, 8, ['.OO.', 'OoOo', 'OoOo', '.OO.'])          # two shells by the pillow
        rows_at(g, 8, 8, ['.vv.', 'vPvP', 'vPvP', '.vv.'])
        for x, y in ((4, 13), (7, 14), (10, 13)):                   # and a few crumbs
            put(g, x, y, 'y')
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
    rows_at(g, 0, 12, ['..X..........X..', '.zzX........Xz..', 'XzzzzXzzzzzzzzX.', '..XzzzzXzzzXz...'])
    return g


TRAIL = ((8, 4), (7, 4), (7, 5), (6, 5), (5, 5), (4, 5))            # the cells it crosses, from the bucket to the door
PATH = ((136, 65), (133, 73), (124, 79), (115, 85), (103, 89), (90, 87), (78, 88), (71, 93))


def trail():
    """Wet sand spilt on the way to the door, one 16x16 grid for each of TRAIL: loose patches,
    close together by the bucket and sparse by the door, the floor showing between them."""
    rng = random.Random(9)
    room = {}
    ends = list(zip(PATH, PATH[1:]))
    steps = [(ax + (bx - ax) * k / 8, ay + (by - ay) * k / 8) for (ax, ay), (bx, by) in ends for k in range(8)]
    inside = lambda x, y: (x // 16, y // 16) in TRAIL
    for n, (cx, cy) in enumerate(steps):
        far = n / len(steps)
        if rng.random() < 0.55 * far:
            continue
        spread, r = 2.5 + far, 3.4 - 1.7 * far
        x0, y0 = cx + rng.uniform(-spread, spread), cy + rng.uniform(-spread, spread)
        rx, ry = r * rng.uniform(0.7, 1.3), r * rng.uniform(0.5, 0.85)
        blob = {(x, y): ((x - x0) / rx) ** 2 + ((y - y0) / ry) ** 2
                for x in range(int(x0 - 6), int(x0 + 7)) for y in range(int(y0 - 6), int(y0 + 7))}
        blob = {at: d for at, d in blob.items() if d <= 1}
        if all(inside(*at) for at in blob):
            for at, d in blob.items():
                if d < 0.55:
                    room[at] = 'z'
                elif rng.random() < 0.8:
                    room.setdefault(at, 'X')
        for _ in range(2):                                          # loose grains round it
            at = (round(x0 + rng.uniform(-6, 6)), round(y0 + rng.uniform(-4, 4)))
            if inside(*at):
                room.setdefault(at, rng.choice('zX'))
    return [[[room.get((cx * 16 + x, cy * 16 + y), '.') for x in range(16)] for y in range(16)] for cx, cy in TRAIL]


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
    for name, b, what in (('bed_nilo', bed_nilo(), "the boy's, blue, two shells by the pillow"),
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
    for i, g in enumerate(trail(), 1):
        one(f'sand_trail_{i}', g, f'Wet sand spilt on the floor, {i} of 6 from the bucket to the door.')
    return out
