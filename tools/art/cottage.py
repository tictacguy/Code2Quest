"""Pieces for the cottage by the grove in Thornwick, whose rooms change with the story:

  bed_nilo_head, bed_nilo           a small boy's bed: a patchwork quilt with fish on it, two shells
                                    and a few crumbs by the pillow.
  bed_nilo_crumbs_head, bed_nilo_crumbs
                                    the same bed, the shells gone and crumbs all over it.
  bed_mira_head, bed_mira           a bed made to perfection: a plump pillow, a straight sheet, a
                                    smooth violet quilt with a pressed fold.
  pail_wet                          a bucket on the boards, wet sand under it.
  sand_wet_{a,b,c,d}                the trail of wet sand from the bucket, one cell each: from the
                                    north to the west, east to south, north to west, and its end.
  table_three_{n,s}                 the long table laid for three: a plate and a glass at each
                                    place, the north plate chipped.
  table_two_{n,s}                   laid for two, the north place empty.

The beds are the bed of topdown.py, two cells from north to south. Standard library only."""
import math

import topdown
from common import grid, sprite_text
from furnish import cells, table_long
from rooms import ink, put, rect, rows_at

OUT = 'assets/sprites/tiles/cottage.sprite'


# ---------- beds ----------
def dress(quilt):
    """The town's bed with another quilt: `quilt(x, y)` gives its key at 0..10, 0..9."""
    g = topdown.grid('bed_long')
    for y in range(16, 26):
        for x in range(2, 13):
            g[y][x] = quilt(x - 2, y - 16)
    return g


SHELL = ['oOo', 'OWO', '.o.']
FISH = ['Y.LY.', 'YYYFY', 'Y.YY.']


def bed_nilo(crumbs=False):
    def quilt(x, y):                                                # squares of two blues
        return 'cB'[(x // 4 + y // 4) % 2] if x < 10 else 'B'
    g = dress(quilt)
    rect(g, 2, 25, 12, 25, 'b')
    for y, k in ((26, 'C'), (27, 'c')):                             # its hem
        for x in range(2, 14):
            g[y][x] = k
    for x0, y0 in ((3, 17), (7, 21)):                               # two fish sewn on it
        for dy, r in enumerate(FISH):
            for dx, c in enumerate(r):
                if c != '.':
                    g[y0 + dy][x0 + dx] = c
    if crumbs:
        spots = ((4, 9), (7, 8), (10, 10), (5, 11), (8, 10), (3, 13), (6, 13), (9, 12), (11, 13), (4, 15), (8, 14), (10, 15),
                 (12, 14), (6, 15), (3, 20), (6, 18), (10, 17), (12, 20), (5, 23), (9, 19), (4, 25), (12, 24))
        for i, (x, y) in enumerate(spots):
            g[y][x] = 'y' if i % 3 else 'n'
            if i % 4 == 0:
                g[y][x + 1] = 'Y'
    else:
        for x0 in (3, 10):                                          # the shells, out from under the pillow
            rows_at(g, x0, 12, SHELL)
        for x, y in ((7, 13), (8, 14), (6, 15)):
            g[y][x] = 'y'
    return g


def bed_mira():
    def quilt(x, y):                                                # smooth, one fold down the middle
        return 'v' if x == 0 or y == 0 else 'p' if x == 10 else 'P'
    g = dress(quilt)
    rows_at(g, 2, 8, ['5WWWWWWWWWW5', 'WWWWWWWWWWWW', 'WWWWWWWWWW55', '555555555555'])     # the pillow, square on
    for y in range(12, 16):                                         # the sheet, folded straight
        for x in range(2, 14):
            g[y][x] = 'W' if y < 15 else '4'
    rect(g, 2, 13, 13, 13, 'v')                                     # a stitched line along it
    rect(g, 7, 17, 7, 25, 'v')                                      # the pressed fold
    rect(g, 2, 26, 13, 26, 'v'); rect(g, 2, 27, 13, 27, 'P')
    return g


# ---------- the bucket and its sand ----------
PATH = [(40, 13), (40, 24), (24, 24), (24, 40), (7, 40)]            # over 3x3 cells: bucket, turn, turn, turn, end


def trail():
    """The whole trail, 48x48: three cells wide from the bucket's column westward, three rows from
    the bucket's down."""
    g = grid(48, 48)

    def near(px, py):
        best = (99, 0)
        done = 0
        for (ax, ay), (bx, by) in zip(PATH, PATH[1:]):
            n = math.hypot(bx - ax, by - ay)
            t = max(0, min(1, ((px - ax) * (bx - ax) + (py - ay) * (by - ay)) / n / n))
            best = min(best, (math.hypot(px - ax - t * (bx - ax), py - ay - t * (by - ay)), done + t * n))
            done += n
        return best
    for y in range(48):
        for x in range(48):
            d, along = near(x + .5, y + .5)
            wide = 3.6 + .9 * math.sin(along * .55) + .6 * math.sin(along * .23 + 1)
            if along > 50:                                          # it runs out toward the door
                wide -= (along - 50) * .22
            if y < 16:                                              # the pool under the bucket
                wide = 7.4
                d = math.hypot((x + .5 - 40) * .92, (y + .5 - 12.5) * 2.1)
            h = (x * 7 + y * 13 + x * y * 3) % 11
            if d <= wide:
                g[y][x] = 'z' if d > wide - 1.2 else 'E' if h == 0 else 'X' if h in (3, 7) else 'e'
            elif d <= wide + 2.4 and h == 5:
                g[y][x] = 'z'                                       # grains beside it
    return g


def pail(under):
    """The bucket on the 16x16 cell `under`, its iron handle up."""
    t = grid(16, 16)
    rows_at(t, 2, 0, ['...44443...',
                      '..4.....3..',
                      '.4.......3.',
                      '.4.......3.',
                      '.SSnnnnnnU.', 'SnuuuuuuunU', '45555444332', 'SSnUnnUnnUu', 'SnnUnnUnnUu', 'SnnUnnUnUUu', '44555444332',
                      '.SnUnnUnUu.', '.SnUnnUnUu.', '..nUnUUuu..'])
    t = ink(t)
    return [[a if a != '.' else b for a, b in zip(r, u)] for r, u in zip(t, under)]


# ---------- the table ----------
PLATE = ['.555.', '5WWW4', '5WWW4', '.444.']


def table(places):
    """The long table on the rug, laid at `places` of n, w and e: a plate and a glass each."""
    g = table_long()
    clean = {'S': 'S', 'n': 'n', 'U': 'U', 'u': 'u', 'm': 'm', '.': '.'}
    for y in range(4, 23):                                          # the two old plates off
        for x in range(3, 12):
            if g[y][x] not in clean:
                g[y][x] = 'n'
    for p, (x, y, gx, gy) in {'n': (7, 4, 4, 4), 'w': (2, 17, 3, 12), 'e': (8, 17, 9, 12)}.items():
        if p not in places:
            continue
        rows_at(g, x, y, PLATE)
        rows_at(g, gx, gy, ['C5', 'cC', 'cC', 'BB'])                # a glass
        if p == 'n':                                                # its plate is chipped
            put(g, x + 3, y, 'n'); put(g, x + 4, y + 1, 'n'); put(g, x + 3, y + 1, '3'); put(g, x + 2, y + 2, '3')
    return g


def sprites():
    out = []

    def one(name, rows, what):
        out.append((OUT, sprite_text(name, len(rows[0]), len(rows), [('base', rows)], what)))
    for name, g, what in (('bed_nilo', bed_nilo(), "A boy's bed, a patchwork quilt with fish, two shells and crumbs by the pillow"),
                          ('bed_nilo_crumbs', bed_nilo(True), 'The same bed, crumbs all over it'),
                          ('bed_mira', bed_mira(), 'A bed made to perfection, a violet quilt')):
        one(f'{name}_head', g[:16], what + ': the head.')
        one(name, g[16:], what + ': the foot.')
    t = trail()

    def cell(cx, cy):
        return [r[cx * 16:cx * 16 + 16] for r in t[cy * 16:cy * 16 + 16]]
    one('pail_wet', pail(cell(2, 0)), 'A bucket on the floor, wet sand under it.')
    for k, at, what in (('a', (2, 1), 'from the north to the west'), ('b', (1, 1), 'from the east to the south'),
                        ('c', (1, 2), 'from the north to the west'), ('d', (0, 2), 'its end, from the east')):
        one(f'sand_wet_{k}', cell(*at), f'A trail of wet sand on a floor, {what}.')
    for name, places, what in (('table_three', 'nwe', 'The long table laid for three, one plate chipped'),
                               ('table_two', 'we', 'The long table laid for two')):
        for nm, rows in cells(table(places), [[f'{name}_n'], [f'{name}_s']]):
            one(nm, rows, f"{what}: its {'north' if nm[-1] == 'n' else 'south'} half.")
    return out
