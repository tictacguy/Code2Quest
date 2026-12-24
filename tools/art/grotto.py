"""The sea cave under Thornwick, drawn on the stone keys and the sands of the shore.

  grotto_floor   128x128, the cave's floor: worn rock in broad plates, wet in the hollows.
  grotto_rock    64x64, the top of its walls seen from above, dark and close.
  grotto_face    64x16, the front of its walls: raw rock crusted with shells.
  shells_w ...   the crust along the walls seen from above, on the side that meets the floor.
  grotto_pool    128x64, three frames, the water that gives light: the sea-teal of the runes.
  shell_niche    112x24, a shelf cut in the face with twenty-three shells in a row, from the
                 smallest to the largest; the fourth has been set down out of its place.
  shell_niche_set  the same row with the fourth put back.
  shell_glint    16x16, a shell fallen on the floor with the water's light caught in its mouth.
  stone_door_ajar  48x32, a door of dressed stone in the raw rock, open by a hand, with the wall
                 on both sides of it.

Every shell on a wall has its hinge in the rock and its mouth towards the room, whichever side
the wall is on: they all face in, as if to listen.
"""
import math
import random

from common import BAYER, fbm, frame_text, grid, sprite_text

OUT = 'assets/sprites/tiles/grotto.sprite'

# ---------- shells: hinge at the top, mouth at the bottom ----------
# '1' the shade it throws on the rock, a b c its light, body and shade.
FANS = [
    ['..bbb..', '.abcbb.', 'abacbcb', 'abacbcb', '.a.b.b.'],
    ['.bbb.', 'abcbb', 'abcbc', '.a.b.'],
    ['..bb..', '.abcb.', 'abacbc', 'abacbc', '.a..b.'],
]
WHELKS = [
    ['..c.', '.ab.', '.cc.', 'abbc', 'abbc', '.aK.'],
    ['.c..', '.ab.', 'abbc', '.aK.'],
]
SMALL = [['.b.', 'abc', 'a.b'], ['ab', 'bc'], ['.b.', 'abc']]
TINTS = [('f', 'e', 'z'), ('S', 'q', 'M'), ('f', 'x', 'z'), ('5', '4', '3'), ('E', 'X', 'z')]


def turn(rows, side):
    """The same shell with its mouth towards `side`: s, n, e or w."""
    if side == 's':
        return rows
    if side == 'n':
        return rows[::-1]
    cols = [''.join(r[x] for r in rows) for x in range(len(rows[0]))]       # hinge on the left
    return cols if side == 'e' else [r[::-1] for r in cols]


def set_shell(g, x, y, rows, tint, wrap):
    """A shell at x, y with the shade under it, light from the top left."""
    H, W = len(g), len(g[0])
    cells = [(x + i, y + j, k) for j, r in enumerate(rows) for i, k in enumerate(r) if k != '.']
    for px, py, _ in cells:
        qx, qy = px + 1, py + 1
        if wrap:
            qx %= W
        if 0 <= qx < W and 0 <= qy < H:
            g[qy][qx] = 'K'
    for px, py, k in cells:
        if wrap:
            px %= W
        if 0 <= px < W and 0 <= py < H:
            g[py][px] = 'K' if k == 'K' else tint['abc'.index(k)]


def crust(g, side, seed, box, tries, wrap=False):
    """Shells packed over `box` (x0, y0, x1, y1), the large ones first, then small ones between."""
    r = random.Random(seed)
    W = len(g[0])
    taken, last = set(), None
    for shapes, n in ((FANS + WHELKS, tries), (SMALL, tries * 2)):
        for _ in range(n):
            shape, k = turn(r.choice(shapes), side), 0
            w, h = len(shape[0]), len(shape)
            x = r.randint(box[0], box[2] - (0 if wrap else w))
            y = r.randint(box[1], max(box[1], box[3] - h))
            cells = {((x + i) % W if wrap else x + i, y + j) for j in range(-1, h + 1) for i in range(-1, w + 1)}
            if cells & taken:
                continue
            taken |= {((x + i) % W if wrap else x + i, y + j) for j in range(h) for i in range(w)}
            pale = shapes is SMALL                                  # a large pale fan reads as a skull
            tint = r.choice([t for t in TINTS if t != last and (pale or t[0] != '5')])
            last = tint
            set_shell(g, x, y, shape, tint, wrap)


# ---------- the rock ----------
def plates(P, n, seed, squash=1.0):
    """Nearest and second nearest of n points on a P x P torus: (id, d1, d2, dx, dy)."""
    r = random.Random(seed)
    pts = []
    while len(pts) < n:
        best = max(((r.uniform(0, P), r.uniform(0, P)) for _ in range(12)),
                   key=lambda p: min([math.hypot((p[0] - q[0] + P / 2) % P - P / 2, (p[1] - q[1] + P / 2) % P - P / 2)
                                      for q in pts] or [P]))
        pts.append(best)

    def at(x, y):
        ds = []
        for i, (a, b) in enumerate(pts):
            dx, dy = (x - a + P / 2) % P - P / 2, ((y - b + P / 2) % P - P / 2) * squash
            ds.append((math.hypot(dx, dy), i, dx, dy))
        ds.sort()
        return ds[0][1], ds[0][0], ds[1][0], ds[0][2], ds[0][3]
    return at


def floor():
    P = 128
    at, warp = plates(P, 54, 11, 1.45), fbm(P, 5, ((16, .6), (8, .4)))
    worn = fbm(P, 31, ((16, .6), (8, .4)))
    g = grid(P, P, '2')
    for y in range(P):
        for x in range(P):
            wx, wy = x + (warp(x, y) - .5) * 9, y + (warp(x + 21, y + 40) - .5) * 9
            i, d1, d2, dx, dy = at(wx, wy)
            gap = d2 - d1
            k = '2'
            if gap < 1.0 and worn(x, y) > .44:
                k = '1'                                             # the crack between two plates, worn away here and there
            elif gap < 2.4 and dx + dy < -2 and worn(x, y) > .52:
                k = '3' if (x + 2 * y + i) % 5 < 3 else '2'          # a plate's edge in the light
            g[y][x] = k
    r = random.Random(4)
    for _ in range(80):                                             # grit
        x, y = r.randrange(P), r.randrange(P)
        if g[y][x] == '2':
            g[y][x] = '3'
            g[(y + 1) % P][x] = '1'
    return g


def rock():
    P = 64
    at, warp = plates(P, 34, 23, 1.2), fbm(P, 8, ((16, .6), (8, .4)))
    g = grid(P, P, '1')
    for y in range(P):
        for x in range(P):
            wx, wy = x + (warp(x, y) - .5) * 10, y + (warp(x + 30, y + 11) - .5) * 10
            i, d1, d2, dx, dy = at(wx, wy)
            gap = d2 - d1
            if gap < 1.6:
                g[y][x] = 'K'
            elif gap < 3.2 and dx + dy < -1.5 and (x + y + i) % 7 < 5:
                g[y][x] = '2'
    return g


def face_rock():
    """64x16 of bare face: a lit lip, bulging rock in shade below, dark at its foot."""
    P = 64
    warp = fbm(P, 77, ((16, .6), (8, .4)))
    at = plates(P, 15, 40, 1.0)
    g = grid(P, 16, '2')
    for y in range(16):
        for x in range(P):
            lip = 4 + (warp(x, 3) > .5)
            i, d1, d2, dx, dy = at(x + (warp(x, y) - .5) * 8, y * 1.0 + 20)
            gap = d2 - d1
            if y < 3:                                               # hidden under the rock, or the foot of the face above
                k = 'K'
            elif y < lip:
                k = '4' if y == 3 and warp(x, 40) > .42 else '3'
            elif gap < 1.2:
                k = 'K' if y > 4 else '1'
            elif gap < 3 and dx + dy < -1 and y < 11:
                k = '3'
            else:
                k = '2' if y < 11 or (y < 13 and (x + y) % 2) else '1'
            if y >= 14:
                k = '1' if y == 14 else 'K'
            g[y][x] = k
    return g


def face():
    g = face_rock()
    crust(g, 's', 9, (0, 4, 63, 15), 60, wrap=True)
    return g


# ---------- the crust on the walls seen from above ----------
def rim(sides, seed):
    """A cell of rock with shells along the sides that meet the floor, mouths over the edge."""
    g = grid(16, 16)
    for n, s in enumerate(sides):
        crust(g, s, seed + 7 * n, {'e': (8, 0, 16, 16), 'w': (0, 0, 8, 16), 'n': (0, 0, 16, 7)}[s], 26)
    return g


RIMS = ('w', 'e', 'n', 'nw', 'ne', 'we', 'nwe')


# ---------- the pool ----------
def pool(f):
    """Still water lit from below, 128x64: the light everywhere, deeper water in long flat
    bands, a few glints that drift."""
    P = 128
    a, b = fbm(P, 60, ((32, .3), (16, .5), (8, .2))), fbm(P, 90, ((32, .3), (16, .5), (8, .2)))
    g = grid(P, 64, 'T')
    sh = (0, 2, 4)[f]
    for y in range(64):
        for x in range(P):
            v = a(x + sh, y * 2) - b(x, y * 2 + sh)                 # flat, long bands
            if v < -.17:
                g[y][x] = 't'
            elif .09 < v < .115:
                g[y][x] = 'D'
    for y in range(64):                                             # no loose dots of either
        for x in range(P):
            if g[y][x] != 'T' and g[y][x - 1] != g[y][x] and g[y][(x + 1) % P] != g[y][x]:
                g[y][x] = 'T'
    return g


# ---------- the niche ----------
# Twenty-three widths, never going down. The one Mira moves is the twentieth in size: in its
# orange, and three times as wide as its neighbours, it is plainly wrong as the fourth.
WIDTHS = [2] * 8 + [3] * 5 + [4] * 4 + [5] * 2 + [6] * 2 + [7] * 2
MOVED = 19
PALE = [('W', 'f', 'e'), ('f', 'e', 'z'), ('5', 'S', 'q')]
ORANGE = ('O', 'o', 'o')
assert len(WIDTHS) == 23 and WIDTHS == sorted(WIDTHS)
LEDGE = 96                                                          # six cells of wall


# The shells of the row, by width: they lie on their mouth like those on the walls, the hinge up,
# ribs that spread down to a scalloped rim.
FAN = {2: ['a.', 'bc'], 3: ['.a.', 'aac', 'b.c'], 4: ['.a..', 'aab.', 'acb.', 'a.b.'],
       5: ['.aab.', '.acb.', 'acacb', 'acacb', 'a.a.b'],
       6: ['..ab..', '.aabb.', '.acab.', 'acacab', 'acacab', 'a.a.bb'],
       7: ['..aab..', '..acb..', '.aacbb.', 'acacacb', 'acacacb', 'acacacb', 'a.a.b.b']}


def niche(tidy):
    """A shelf cut in the face, six cells long and a cell and a half high: the row stands on it,
    one size after the other. Its door cell is the fourth of the six, so the sprite is seven wide
    with the last one empty."""
    base = face_rock()
    g = grid(112, 24)
    for y in range(24):
        for x in range(LEDGE):
            g[y][x] = base[(y - 8) % 16][x % 64]
    for y in range(5, 22):
        cut = 4 if y == 5 else 2 if y == 6 else 1
        for x in range(cut, LEDGE - cut):
            g[y][x] = 'K'
    for x in range(1, LEDGE - 1):
        g[20][x], g[21][x], g[22][x] = '4', '3', '1'                # the ledge, lit
    row = [(w + (n >= MOVED), n) for n, w in enumerate(WIDTHS)]     # a little air round the largest
    gap = WIDTHS[MOVED] + 1
    if not tidy:
        big = row.pop(MOVED)
        row.insert(MOVED, (gap, None))                              # the place it left
        row.insert(3, big)
    x = (LEDGE - sum(w for w, _ in row)) // 2
    for w, n in row:
        if n is not None:
            tint = ORANGE if n == MOVED else PALE[n % len(PALE)]
            shape = FAN[WIDTHS[n]]
            for j, r in enumerate(shape):
                for i, k in enumerate(r):
                    if k != '.':
                        g[20 - len(shape) + j][x + i] = tint['abc'.index(k)]
        x += w
    return g


# ---------- the door ----------
def door():
    """A frame of dressed blocks, a thick slab swung in on its left side, the dark past it."""
    g = grid(32, 32)
    for y in range(2, 32):                                          # the frame
        for x in range(2, 30):
            g[y][x] = '3'
    for y in range(2, 32):
        for x in (2, 3, 4, 5, 6):
            g[y][x] = '4' if x < 5 else '3'
        for x in (25, 26, 27, 28, 29):
            g[y][x] = '3' if x < 28 else '2'
    for y in (9, 16, 23, 30):                                       # its courses
        for x in list(range(2, 7)) + list(range(25, 30)):
            g[y][x] = '1'
    for x in range(1, 31):                                          # the lintel, one long stone
        g[1][x] = '5'
        for y in (2, 3, 4):
            g[y][x] = '4'
        g[5][x], g[6][x] = '3', '1'
    for y in range(7, 32):                                          # the way in
        for x in range(7, 25):
            g[y][x] = 'K'
    for y in range(8, 31):                                          # the slab
        for x in range(8, 19):
            g[y][x] = '3'
        g[y][8] = '4'
        g[y][18], g[y][19], g[y][20] = '4', '2', '2'                # its edge: a hand thick
        g[y][17] = '2'
    for x in range(8, 19):
        g[8][x] = '4'
        g[30][x] = '2'
    for x, y in ((11, 12), (12, 13), (12, 14), (13, 15), (10, 25), (11, 24), (15, 27), (14, 21), (15, 20)):
        g[y][x] = '2'                                               # old cracks
    for y in range(8, 31):
        g[y][7] = '1'
    for x in range(7, 25):
        g[31][x] = '1' if x < 21 else 'K'
    return g


GLINTS = [(['.fef.', 'fezee', 'fezez', '.TDT.'], 5, 6), (['..ff.', 'Tefze', 'Dezze', 'Tefze', '..zz.'], 8, 7)]


def glint(v):
    """One shell alone on the floor, lying as it fell, a little of the water's teal inside it."""
    g = grid(16, 16)
    rows, x, y = GLINTS[v]
    for j, r in enumerate(rows):
        for i, k in enumerate(r):
            if k != '.':
                g[y + j + 1][x + i + 1] = 'K'
    for j, r in enumerate(rows):
        for i, k in enumerate(r):
            if k != '.':
                g[y + j][x + i] = k
    return g


def door_in_wall():
    """The door with the face of the wall on both sides of it, three cells: they are its foot."""
    wall, d = face(), door()
    g = grid(48, 32)
    for y in range(16):
        for x in range(48):
            g[16 + y][x] = wall[y][(32 + x) % 64]
    for y in range(32):
        for x in range(32):
            if d[y][x] != '.':
                g[y][8 + x] = d[y][x]
    return g


def sprites():
    blocks = [
        sprite_text('grotto_floor', 128, 128, [('base', floor())], 'The sea cave: worn rock in broad plates, damp in the hollows.'),
        sprite_text('grotto_rock', 64, 64, [('base', rock())], 'The top of its walls.'),
        sprite_text('grotto_face', 64, 16, [('base', face())], 'The front of its walls, crusted with shells, every mouth towards the room.'),
        sprite_text('grotto_pool', 128, 64, [(f'f{i}', pool(i)) for i in range(3)], 'The water that gives light.'),
        sprite_text('shell_niche', 112, 24, [('base', niche(False))], 'Twenty-three shells in a row, the fourth out of its place.'),
        sprite_text('shell_niche_set', 112, 24, [('base', niche(True))], 'The same, the fourth put back.'),
        sprite_text('stone_door_ajar', 48, 32, [('base', door_in_wall())], 'A door of dressed stone, ajar.'),
    ]
    for v in range(2):
        blocks.append(sprite_text('shell_glint' + ('_b' if v else ''), 16, 16, [('base', glint(v))],
                                  "A fallen shell with the water's light in it."))
    for n, s in enumerate(RIMS):
        for v in range(2):
            name = f'shells_{s}' + ('_b' if v else '')
            blocks.append(sprite_text(name, 16, 16, [('base', rim(s, 100 + 10 * n + v))],
                                      f'Shells along the {s} side of the rock, mouths towards the floor.'))
    return [(OUT, b) for b in blocks]
