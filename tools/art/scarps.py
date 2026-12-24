"""Scarps: the edges of raised ground, for maps on more than one level (Saltmere's headland,
Thornwick's slopes). The map thinks in blocks: a level is a block of cells one height above the
ground around it, its edges run on the sides of the cells and turn only at right angles. In the
pixels the edge is soft: corners rounded off by a few pixels, the grass spilling over it
unevenly. Under its south edge a face fills the row below the ledge: 1 to 5 px of grass
hanging over the face, its foot at the bottom of the cell; where the level drops two or more,
the face goes on down a second row. The light falls from the top left on the level's top; the
face is in shade.

The pieces are named scarp_<skin>_<piece>, in three skins: `earth`, a bank of soil under the
grass, in clods with a ledge, rooted, a stone bedded in it here and there, for meadows and hills; `rock`,
a cliff in broad ledges running from cell to cell, for headlands and sea cliffs; `stone`, a dressed wall
with no turf, for a paved level (a square). Stone has only the face.

On the level's own cells (objects over the level's grass; the side strips block):
  n            the level's north edge (lower above): a band of round clumps of grass with a
               dark outline, lit on their top left, the lower ground in their shade; no stone.
  w, e         its west and east sides (lower to that side): the same band of clumps, lit on
               the west, in shade on the east, the side's wall showing 2 or 3 px outside them.
               Also the south corners of the level, where the side runs down into the face's end.
               A band, outline and wall included, stays within 8 px of its side.
  nw, ne       outer corners on the north (lower above and to that side): one big clump,
               rounded.
  in_nw, in_ne inner corners on the north: the only lower neighbour is the one up and to that
               side. The side above ends in a small rounded fill. Walkable.
  in_sw, in_se a side whose neighbour up and to that side is not lower: beside the face of the
               level reaching that way, the side wall starts under that face's grass.

On the row under the level (the face; blocks):
  s            the face: the level's grass hanging over its top, then the stone, down to its
               foot at the bottom of the cell. Frames picked by place.
  s_w, s_e     the face's west (east) end, under a south corner: the side wall comes down and
               turns into it.
  s_in_w, s_in_e   a face whose west (east) neighbour is the level, reaching further south: it
               meets that level's side; on the west, in that side's shade.
  stairs       steps cut into the face, walkable; stairs_l, stairs_r the same two cells wide.
  s_low, s_low_w, s_low_e, s_low_in_w, s_low_in_e   (earth, rock) the row under a face where the
               level drops two or more: the face goes on down to its foot there, two rows high.

Under the face:
  scarp_shade, scarp_shade_sand   the shade a face casts on the row under it, on grass or sand.
  scarp_shade_e  on plain grass right of an `e` side: the shade of the side wall.
  scarp_surf     (tools/art/coast.py) on the water under a face that stands in the sea.

Every piece of a kind meets every other at the sides of its cell (each edge comes in at the
same depth at both ends, the stones of a face meet at the same joint), so the frames can be
picked by place and a long edge never repeats. Standard library only."""

import math

from common import PNoise, bayer, grid, ramp_pick, sprite_text

OUT = 'assets/sprites/tiles/scarps.sprite'
WHOLE_FILES = True
SKINS = ('earth', 'rock', 'stone')
GRASS_SKINS = ('earth', 'rock')

# The numbers measured on Tommaso's reference (one pixel of its art is one of ours), see the sheet
# 2026-12-23_c2q-art4-misure-riferimento-morbido: the face is the whole row under the level,
# the grass hanging 3 to 8 pixels over its top in clumps 2 to 4 wide, about 10 pixels of stone
# under it; a side and a north edge are a band of the grass's clumps (5 to 8 long, 3 or 4 deep
# here, so an edge still reads on a meadow, where the reference's stand over water), a side with
# a stone at its foot in stretches; outer corners on the north rounded by 6, the ends of a face by 3, inner
# corners filled by 3; the shade under a face 2 rows deep and 2 of dither.
TOP = 3          # where the grass hanging over a face ends, on the cell's sides
END = 2          # where a band's outline stands at the cell's ends, so any frame meets any other
HANG = TOP - 1 + END   # the row its outline stands on where a clump hangs lowest
UPPER = (4, 9)   # the face's two courses of stones, rows (first, last)
LOWER = (10, 14)
FOOT = 15        # the face's foot, the bottom row of its cell
ROUND_N = 6      # how far an outer corner on the north is rounded off
ROUND = 3        # the ends of a face, and the fill of an inner corner
INSET = 3        # how far a side (w, e) stands in from its cell's side: the engine draws the
                 # lower ground there, in shade on the east (tiles.toml `inset`), so the sprite
                 # leaves those columns empty
INSET_PIECES = ('w', 'e', 'nw', 'ne', 'in_sw', 'in_se')   # the pieces with a side that stand in


def speck(x, y, seed):
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff




def band(seed, st=None, quiet=0, rd=3):
    """A band of clumps of grass along an edge that drops: round clumps 5 to 8 long, each 3
    deep, standing 0 or 1 in from the edge, overlapping a little: the band, outline and all, stays
    inside the half of the cell next to the edge (8 px), so a strip of one cell between two levels
    keeps a strip of plain ground. `st` is where a stone shows
    at the foot (its width at each t); for t < `quiet` the outline stays on the edge (where a
    rounded corner meets it). Returns (front, clump): `front[t]` is where the outline stands and
    `clump(d, t)` the clump a pixel falls in, as (nd, nt), its offset from that clump's middle
    over its radii, or None. A smaller `rd` (a side standing in by INSET) keeps the clumps
    shallower and on the wall."""
    st = st or [0] * 16
    blobs, t = [], 0
    while t < 16:
        n = 5 + int(speck(t, seed, 91) * 4)
        if 16 - t - n < 5:                                            # the last clump fills the cell
            n = 16 - t if 16 - t <= 9 else 16 - t - 5
        f = int(speck(t, seed, 93) * 2) if rd >= 3 else 0.4
        blobs.append((f + rd, t + (n - 1) / 2, rd, n / 2 + 0.3))
        t += n

    def clump(d, t):
        best = None
        for dc, tc, rd, rt in blobs:
            nd, nt = (d - dc) / rd, (t - tc) / rt
            q = nd * nd + nt * nt
            if q <= 1 and (best is None or q < best[0]):
                best = (q, nd, nt)
        return best and best[1:]

    front = []
    for t in range(16):
        f = next((d for d in range(12) if clump(d, t)), 12)
        front.append(0 if t < quiet else END if t in (0, 15) else max(f, st[t]))
    if rd < 3:                                                        # shallow: each clump hangs over
        for t in range(1, 15):                                        # the wall by 1 in its middle
            if any(abs(t - tc) / rt < 0.5 for _, tc, _, rt in blobs):
                front[t] = st[t] = min(st[t], 1)
    return front, clump


# ---- colours, by skin -------------------------------------------------------------------

# A face's stones: (joint, dark side, body, lit side, highlight).
STONES = {'earth': 'u2345', 'rock': 'K2345', 'stone': '23345'}
DARKER = {'4': '3', '3': '2', '2': '1', '1': 'm', 'm': 'K', '5': '4', 'X': 'z', 'z': 'U', 'U': 'u',
          'u': 'K', 'Z': 'X', 'J': 'j', 'j': 'I', 'I': 'i', 'i': 'i', 'K': 'K'}
LIGHTER = {'m': '1', '1': '2', '2': '3', '3': '4', '4': '4', '5': '5', 'u': 'U', 'U': 'z', 'z': 'X',
           'X': 'Z', 'Z': 'Z', 'K': 'm'}


def grass_px(x, y, seed):
    """The level's grass, as the ground tile draws it: mostly mid, a lit or a dark blade here
    and there."""
    r = speck(x, y, seed)
    return 'J' if r > 0.9 else 'I' if r > 0.84 else 'j'


def wall(seed):
    """How much of a side's wall shows outside its grass, at each t: 2 px, 3 in stretches, 2 at
    the cell's ends so any frame meets any other. The wall is what makes the level stand up
    from the ground beside it."""
    out, t = [2] * 16, 2 + int(speck(0, seed, 81) * 4)
    while t < 13:
        n = 3 + int(speck(t, seed, 82) * 4)
        for i in range(n):
            if t + i < 14:
                out[t + i] = 3
        t += n + 3 + int(speck(t, seed, 83) * 4)
    return out


def stone_side(side, d, ph, skin='rock', w=2):
    """A pixel `d` in of a side's wall (w wide), `ph` along it (0 top .. 1 foot): lit on the
    west, in shade on the east; its outer pixel darker, the one under the grass lit."""
    if skin == 'earth':
        if side == 'w':
            return 'U' if d == 0 else 'X' if d == w - 1 and ph < 0.5 else 'z'
        return 'u' if d == 0 else 'U'
    if side == 'w':
        return '2' if d == 0 else '4' if d == w - 1 else '3'
    return '1' if d == 0 else '2'


def lit(side, nd, nt):
    """How lit a clump is where its surface faces (nd in from the edge, nt along it): the light
    comes from the top left."""
    nx, ny = {'n': (nt, nd), 's': (nt, -nd), 'w': (nd, nt), 'e': (-nd, nt)}[side]
    return -(0.55 * nx + 0.85 * ny) - (0.35 if side == 'e' else 0)


SKIN = ['rock']        # the skin edge() is drawing, for the side's wall


def clump_px(side, d, t, front, clump, st, x, y):
    """A pixel `d` in from an edge that drops, `t` along it, in a band of clumps (see band()):
    a stone where one shows, the lower ground (in the clumps' shade on the north and the east),
    the clumps' dark outline, each clump round and lit on its top left, its back in shade on the
    level's grass (None past it)."""
    if d < st[t]:
        return stone_side(side, d, t / 15, SKIN[0], st[t])
    if d < front[t]:
        return 'I' if side in 'ne' and d == front[t] - 1 else None
    near = [front[u] for u in (t - 1, t + 1) if 0 <= u < 16]
    if d == front[t] or any(d < v for v in near):
        return 'K'
    c = clump(d, t)
    if c is None:
        return None
    v = lit(side, *c)
    if clump(d + 1, t) is None:                                       # its back, on the level
        return 'i' if v < 0.1 else 'I'
    return 'J' if v > 0.5 else 'j' if v > 0.05 else 'I' if v > -0.45 else 'i'


def edge_px(side, d, o, x, y):
    """A pixel `d` in from a rounded corner whose outline stands `o` in: the lower ground in
    the clumps' shade, the dark outline, then a clump lit on its top (west and north) or in
    shade (east), its back in shade on the level's grass (None past it)."""
    if d < o:
        return 'I' if side in 'ne' and d == o - 1 else None
    k = d - o
    if k == 0:
        return 'K'
    if k == 1:
        return ('J' if speck(x, y, 33) > 0.4 else 'j') if side != 'e' else 'I'
    if k == 2:
        return 'I' if side != 'e' else 'i'
    if k == 3:
        return 'i'
    return None


def edge(skin, piece, seed=0, with_pebbles=True):
    """A transparent 16x16 piece of a level's edge on the level's own cell. Along each side that
    drops, a band of round clumps of grass with a dark outline (see band()); on a side its wall
    shows outside them (see wall()), on the north there is none. An outer corner on the north is
    one big clump, rounded off by ROUND_N; an inner one is rounded by ROUND; inside, the
    level's grass (transparent)."""
    g = grid(16, 16)
    SKIN[0] = skin
    ins = INSET if piece in INSET_PIECES or piece in ('in_nw', 'in_ne') else 0   # the side stands in
    corner = piece in ('nw', 'ne')
    side_ = 'w' if piece in ('w', 'nw', 'in_nw', 'in_sw') else 'e'
    prof = {'n': (*band(seed + 50), [0] * 16)}
    for i, s_ in enumerate('we'):
        st = wall(seed + 60 + i) if not ins else [2] * 16             # standing in: 2 px of wall,
        prof[s_] = (*band(seed + 52 + i, st, 0, 3 if not ins else 2.2), st)   # so it stays within 8

    def at(side, d, t):
        return ('px', clump_px(side, d, t, *prof[side], x, y))

    for y in range(16):
        for x in range(16):
            cx = (x if piece in ('w', 'nw', 'in_nw', 'in_sw') else 15 - x) - ins   # as if on the west side
            if cx < 0:
                if piece in ('in_nw', 'in_ne'):                       # the north edge beside it runs on
                    k = edge_px('n', y, END, x, y)
                    if k:
                        g[y][x] = k
                continue                                              # the lower ground, by the engine
            hit = None
            if piece in ('n', 'nw', 'ne'):
                hit = at('n', y, x)
            if piece in ('w', 'e', 'nw', 'ne'):
                if hit is None or cx < y:
                    hit = at(side_, cx, y)
            if piece in ('nw', 'ne') and cx <= ROUND_N and y <= ROUND_N:  # the corner, one big clump
                c, rr = ROUND_N + 1, ROUND_N                          # rounded off by ROUND_N
                r = math.hypot(c - cx - 0.5, c - y - 0.5)
                a = math.atan2(c - y - 0.5, c - cx - 0.5) / (math.pi / 2)   # 0 side .. 1 north
                if r > rr:                                            # outside: the side's wall turning
                    if a < 0.5 and r <= rr + 2:                       # with it, fading out to the north;
                        g[y][x] = stone_side(side_, 1 if r - rr < 1 else 0, 0, skin, 2)
                    elif r <= rr + 1:                                 # the lower ground in the clumps' shade
                        g[y][x] = 'I'
                    continue
                d = int(rr - r)
                if d == 0:
                    g[y][x] = 'K'
                elif d < 4:
                    sx = (c - cx - 0.5) / rr * (1 if side_ == 'e' else -1)
                    sy = -(c - y - 0.5) / rr
                    v = -(0.55 * sx + 0.85 * sy) - (0.35 if side_ == 'e' else 0)
                    g[y][x] = 'J' if v > 0.5 else 'j' if v > 0.05 else 'I' if v > -0.45 else 'i'
                elif d == 4:
                    g[y][x] = 'i' if a < 0.3 or a > 0.7 or speck(x, y, 38) > 0.5 else 'I'   # its back, on the level
                continue
            if piece in ('in_nw', 'in_ne'):                           # the side above ends round the corner
                if cx < 0:
                    continue
                r = math.hypot(cx + 0.5, y + 0.5)
                a = math.atan2(y + 0.5, cx + 0.5) / (math.pi / 2)     # 0 along the north .. 1 down the side
                if r < ROUND + 3:
                    hit = ('n' if a < 0.5 else side_, round(r) - 1, ROUND - 1)
                    if (a >= 0.5 or cx <= 1) and round(r) - 1 < ROUND - 1:   # the side's wall, down to the corner
                        hit = ('px', stone_side(side_, min(cx, 1), 0, skin, 2))
            if piece in ('in_sw', 'in_se'):                           # the side starts under a face's grass
                if y >= TOP:                                          # its wall from under the face's
                    hit = at(side_, cx, y)                            # grass, the outline turning with
                elif y == TOP - 1 and cx <= prof[side_][0][TOP]:      # the grass's line
                    hit = ('px', 'K')
            if hit is None:
                continue
            if hit[0] == 'px':
                k = hit[1]
            else:
                side, d, o = hit
                if d < 0:
                    continue
                k = edge_px(side, d, o, x, y)
            if k:
                g[y][x] = k
    if skin == 'rock' and with_pebbles:
        add_pebbles(g, piece, seed, ins)
    return g


# A stone showing through the grass near a rock edge: (dx, dy, key), lit from the top left.
PEBBLES = ([(1, 0, '4'), (2, 0, '3'), (0, 1, '3'), (1, 1, '2'), (2, 1, '2'), (3, 1, '1'), (1, 2, '1'), (2, 2, '1'), (3, 2, 'i')],
           [(0, 0, '4'), (1, 0, '3'), (0, 1, '2'), (1, 1, '1'), (2, 1, 'i')])


def add_pebbles(g, piece, seed, ins=0):
    """One or two stones in the grass of a rock edge's cell, 5 to 8 px in from the side that
    drops, where the level's grass shows."""
    sides = ('n',) if piece == 'n' else ('w',) if piece in ('w', 'in_sw') else ('e',) if piece in ('e', 'in_se') else \
        ('n', 'w' if piece == 'nw' else 'e') if piece in ('nw', 'ne') else ()
    for i in range(2 if speck(seed, len(piece), 60) > 0.55 else 1):
        side = sides[i % len(sides)] if sides else None
        if side is None:
            return
        depth, along = 5 + int(speck(seed, i, 61) * 3), 2 + int(speck(seed, i, 62) * 10)
        if i and abs(along - (2 + int(speck(seed, 0, 62) * 10))) < 5:
            along = (along + 6) % 11 + 2
        if side == 'n':
            x0, y0 = along, depth
        else:
            cx = depth + ins
            x0, y0 = (cx if side == 'w' else 15 - cx - 3), along
        shape = PEBBLES[int(speck(seed, i, 63) * 2)]
        if all(0 <= x0 + dx < 16 and 0 <= y0 + dy < 16 and g[y0 + dy][x0 + dx] == '.' for dx, dy, _ in shape):
            for dx, dy, k in shape:
                g[y0 + dy][x0 + dx] = k


# ---- the face ---------------------------------------------------------------------------

def hang(seed):
    """The first row of stone under the grass hanging over a face, at each x: the grass's
    clumps (see band()) hang 4 to 7 rows down, TOP on the cell's sides."""
    front, _ = band(seed + 11)
    return lambda x: HANG - front[x] + 1


def layout(seed):
    """The stones of a face cell, as (x0, x1, y0, y1): a heap of round stones in two courses
    whose joints never line up, the lower ones bigger, the upper ones half under the grass,
    of different sizes. Every frame has a joint on the cell's west side and a stone ending on its
    east side in each course, so any frame meets any other."""
    out = []
    for course, (ya, yb, lo, hi, first) in enumerate(((UPPER[0] - 1, UPPER[1], 6, 8, 3), (UPPER[1] + 1, LOWER[1], 7, 9, 6))):
        x, cuts = 0, []
        x += first + int(speck(course, seed, 21) * 3)
        while x < 12:
            cuts.append(x)
            x += lo + int(speck(x, seed, 22 + course) * (hi - lo + 1))
        edges = [0] + cuts + [16]
        for k, (a, b) in enumerate(zip(edges, edges[1:])):
            j = int(speck(k, seed, 25 + course) * 3)
            out.append((a + 1, b - 1, ya + j, yb - j // 2) if not course else (a + 1, b - 1, ya - j, yb))
    return out


def stone_px(skin, x, y, st, seed):
    """A pixel of one stone: round (a superellipse filling its box), lit on its top left with a
    highlight there, a mid body, dark toward its foot and its right; a grain in its body."""
    joint, dark, body, lit, high = STONES[skin]
    x0, x1, y0, y1 = st
    w, h = max(1, x1 - x0 + 1), max(1, y1 - y0 + 1)
    nx, ny = (x - x0 + 0.5) / w * 2 - 1, (y - y0 + 0.5) / h * 2 - 1
    if abs(nx) ** 2.6 + abs(ny) ** 2.6 > 1:
        return None                                                   # outside its round: a joint
    t = nx * 0.55 + ny
    if t < -0.75:
        return high if nx < 0.1 and speck(x, y, seed + 31) > 0.3 else lit
    if t < -0.35:
        return lit
    if t > 0.55 or (nx > 0.75 and ny > -0.2):
        return dark
    k = speck(x, y, seed + 33)
    return lit if k > 0.93 else dark if k > 0.85 else body


def stones(g, skin, seed, x0=0, x1=15):
    """The stone skin's wall over columns x0..x1, under its coping: dressed stones in two
    courses, the joints between them, at the bottom the foot."""
    joint = STONES[skin][0]
    sts = layout(seed)
    if x0 > 0:                                                        # an end: the stone there stops short
        sts = [(max(a, x0), b, c, d) for a, b, c, d in sts if b >= x0]
    if x1 < 15:
        sts = [(a, min(b, x1), c, d) for a, b, c, d in sts if a <= x1]
    for y in range(UPPER[0] - 1, FOOT):
        for x in range(x0, x1 + 1):
            if g[y][x] != '.':
                continue
            k = None
            for st in sts[::-1]:                                       # the lower course in front
                if st[0] <= x <= st[1] and st[2] <= y <= st[3]:
                    k = stone_px(skin, x, y, st, seed)
                    if k:
                        break
            if k is None and skin == 'earth' and speck(x, y, seed + 34) > 0.8:
                k = 'U'                                               # soil between the stones
            g[y][x] = k or joint
    for x in range(x0, x1 + 1):                                       # its foot
        if g[FOOT][x] == '.':
            g[FOOT][x] = joint if speck(x, FOOT, seed + 41) > 0.35 else STONES[skin][1]


def foot_grass(g, seed, x0, x1):
    """Tufts of grass growing up in front of the face's foot, never at the cell's sides."""
    for x in range(x0 + 2, x1 - 1):
        if speck(x, seed, 48) > 0.8:
            for i in range(1 + int(speck(x, seed, 49) * 3)):
                g[FOOT - i][x] = 'i' if i == 0 else 'I' if i == 1 else 'j'


def turf(g, x0=0, x1=15, seed=0):
    """The level's grass hanging over the top of a face: like the ground's grass, down to a band
    of round clumps with a dark outline, lit on their tops, in shade underneath."""
    front, clump = band(seed + 11)
    for x in range(x0, x1 + 1):
        for y in range(HANG - front[x] + 1):
            g[y][x] = clump_px('s', HANG - y, x, front, clump, [0] * 16, x, y) or grass_px(x, y, seed + 63)


def face(skin, seed=0, x0=0, x1=15, low=False):
    """A cell of the face, columns x0..x1 (the rest left transparent for the caller). `low`: the
    second row of a face two rows high (a drop of two levels or more), with no grass on top."""
    g = grid(16, 16)
    if skin == 'stone':
        coping(g, x0, x1, seed)
        stones(g, skin, seed, x0, x1)
        return g
    top = (lambda x: 0) if low else hang(seed)
    if not low:
        turf(g, x0, x1, seed)
    (bank if skin == 'earth' else cliff)(g, seed, x0, x1, top, low)
    foot_grass(g, seed, x0, x1)
    return g


def bulge(x, seed, amp):
    """A smooth rise and fall along a face, nothing at the cell's sides, so any frame meets any
    other: where the face swells toward the light."""
    return amp * (speck(seed, 3, 101) * 2 - 1) * math.sin(math.pi * x / 15)


# How each skin's face takes the light: (its ramp from dark to lit, a ledge's lip, the dark of
# an overhang, the line under the grass's lip, the foot).
STRATA = {'rock': ('1234', '43', '1K', '12', 'K1'),
          'earth': ('uUzX', 'Xz', 'uK', 'uU', 'uU')}


def ledges(seed, low):
    """A face's ledges across a cell: each a row it stands at on the cell's sides, the same in
    every frame so a ledge runs on from cell to cell, wandering up and down 1 to 2 rows between
    them by its own amount, a different one in each frame."""
    rows = (5, 11) if not low else (3, 9)
    return [(r, (speck(i, seed, 140) * 2 - 1) * 2.2, (speck(i, seed, 141) * 2 - 1) * 1.2) for i, r in enumerate(rows)]


def strata(g, seed, x0, x1, top, low, skin):
    """A face in shade, in broad steps: ledges run across it from cell to cell, each lit on its
    lip and darker down to the next, the light falling on them unevenly (the way the title's
    rocks take it); under a lip, in places, the dark of its overhang. Nothing repeats at a fixed
    step. Under the grass's lip a broken dark line; at the foot, the dark. Returns the ledges'
    rows at each x."""
    ramp, lip, over, under, foot = STRATA[skin]
    tex = PNoise(16, 4, 500 + seed)
    rim = PNoise(16, 4, 499)                                          # the same in every frame
    ls = ledges(seed, low) if skin == 'rock' else ledges(seed, low)[1:]   # soil: one ledge, low down
    grain = (PNoise(16, 2, 600 + seed), PNoise(16, 2, 599)) if skin == 'earth' else None
    shift, a, b = 0, x0, x1
    if grain:            # soil: the ledge stands 1-2 rows up or down in each frame and stops short
        shift = (-2, -1, -1, 1)[int(speck(seed, 5, 146) * 4)]          # of the sides by an amount of
        a = x0 + 2 + int(speck(seed, 6, 148) * 5)                     # its own at each end, so from
        b = x1 - 2 - int(speck(seed, 7, 149) * 5)                     # cell to cell it never runs on
    rows = {}                                                         # at one row
    for x in range(x0, x1 + 1):
        t = top(x)
        w = math.sin(math.pi * x / 15)
        n = (tex(x, 0) * w + rim(x, 0) * (1 - w))                     # how far this column stands out
        ys = rows[x] = [min(FOOT - 3, round(r + shift + a1 * math.sin(math.pi * x / 15) + a2 * math.sin(2 * math.pi * x / 15)))
                        for r, a1, a2 in ls]
        lit = a <= x <= b
        for y in range(t, FOOT):
            if g[y][x] != '.':
                continue
            above = [yy for yy in ys if yy <= y]
            d = y - above[-1] if above else y - t + 3                 # rows under the lip above
            v = 0.4 - d * 0.1 + (n - 0.5) * 0.55 + ((tex(x, y) * w + rim(x, y) * (1 - w)) - 0.5) * 0.15
            if grain:                                                 # soil: clods, not lines; toward
                dd = min(d, 6) * w + 3 * (1 - w)                      # the sides the ledge's shade
                                                              # fades to one middle tone
                v = 0.3 - dd * 0.07 + (n - 0.5) * 0.3 + \
                    (grain[0](x, y) * w + grain[1](x, y) * (1 - w) - 0.5) * 0.7
            k = ramp_pick(v, x, y, (-0.3, 0.02, 0.34), ramp, 0.02)
            if d == 0 and above and lit and (not grain or speck(x, y, seed + 147) > 0.55):
                k = lip[0] if speck(x, y, seed + 143) > 0.25 else lip[1]   # the ledge's lip, lit
            elif y + 1 in ys and lit and speck(x, y, seed + 144) > 0.45:
                k = over[0] if speck(x, y, seed + 145) > 0.3 else over[1]  # the overhang's dark, in places
            if not low and y == t:
                k = under[0] if speck(x, y, seed + 131) > 0.35 else under[1]   # under the grass's lip
            elif y >= FOOT - 2:
                k = DARKER.get(k, k) if y == FOOT - 1 or bayer(x, y) < 0.5 else k
            g[y][x] = k
        if g[FOOT][x] == '.':
            g[FOOT][x] = foot[0] if speck(x, FOOT, seed + 126) > 0.7 else foot[1]
    return rows


def bank(g, seed, x0, x1, top, low):
    """Earth: a bank of soil in ledges (see strata()), roots hanging under the grass, a stone
    bedded in it here and there."""
    strata(g, seed, x0, x1, top, low, 'earth')
    if not low:                                                       # roots under the grass
        for i in range(2):
            rx = x0 + 2 + int(speck(i, seed, 108) * max(1, x1 - x0 - 4))
            y = top(rx)
            for j in range(2 + int(speck(i, seed, 109) * 3)):
                xx = rx + (j // 2 if speck(i, seed, 110) > 0.5 else -(j // 2))
                if x0 <= xx <= x1 and y + j < FOOT - 2 and g[y + j][xx] not in 'ijIJK':
                    g[y + j][xx] = 'u' if j == 0 else 'U'
    for i in range(int(speck(seed, 1, 111) > 0.4)):                   # a stone bedded in the soil
        px = x0 + 2 + int(speck(i, seed, 112) * max(1, x1 - x0 - 5))
        py = top(px) + 4 + int(speck(i, seed, 113) * 4) if not low else 3 + int(speck(i, seed, 113) * 8)
        shape = PEBBLES[int(speck(i, seed, 114) * 2)]
        if all(x0 <= px + dx <= x1 and py + dy < FOOT - 1 and g[py + dy][px + dx] in 'zUXu' for dx, dy, _ in shape):
            for dx, dy, k in shape:
                g[py + dy][px + dx] = k if k != 'i' else 'u'


def cliff(g, seed, x0, x1, top, low):
    """Rock: a cliff in ledges (see strata()). A crack runs down part of the way, its right edge
    catching the light; a chip stands out of the face here and there with its shadow under it."""
    rows = strata(g, seed, x0, x1, top, low, 'rock')
    cx = 3 + int(speck(seed, 10, 142) * 10) if speck(seed, 11, 142) > 0.35 else None   # a crack
    if cx is not None and x0 <= cx < x1:
        ys = rows[cx]
        for y in range(ys[0] + 1, ys[1]):
            c = cx + int(speck(y // 2, seed, 146) * 2.4) - 1                  # it wanders
            if x0 <= c < x1 and g[y][c] in '1234':
                g[y][c] = 'K' if y < ys[1] - 1 else '1'
                g[y][c + 1] = LIGHTER.get(g[y][c + 1], g[y][c + 1])
    for j in range(int(speck(seed, 9, 132) > 0.4)):                    # a chip standing out of the face
        px = x0 + 3 + int(speck(j, seed, 133) * max(1, x1 - x0 - 6))
        py = top(px) + 3 + int(speck(j, seed, 134) * 7) if not low else 2 + int(speck(j, seed, 134) * 9)
        if py + 1 < FOOT - 1 and all(g[py][px + e] in '1234' and g[py + 1][px + e] in '1234' for e in (0, 1, 2)):
            g[py][px], g[py][px + 1] = '5', '4'
            g[py + 1][px], g[py + 1][px + 1], g[py + 1][px + 2] = '1', '1', '2'


def coping(g, x0, x1, seed):
    """The stone skin's top: the edge of the square's paving over the wall, slabs of their own
    lengths in each frame (the joints never at one step), each lit a little differently along
    its edge, the light broken; under them the wall's joint, a row lower under some. The slabs
    at the cell's sides are all as deep, so any frame meets any other."""
    cuts, x = [], x0 + 3 + int(speck(seed, 1, 72) * 5)
    while x < x1 - 2:
        cuts.append(x)
        x += 4 + int(speck(x, seed, 73) * 6)
    edges = [x0] + cuts + [x1 + 1]
    for i, (a, b) in enumerate(zip(edges, edges[1:])):
        lit = speck(i, seed, 74)
        deep = TOP + (1 if 0 < i < len(edges) - 2 and speck(i, seed, 75) > 0.5 else 0)
        for x in range(a, b):
            for y in range(deep):
                if y == deep - 1:
                    k = 'm'                                           # the joint under the coping
                elif x == a and a != x0:
                    k = '2'                                           # the joint between two slabs
                elif y == 0:
                    r = speck(x, y, seed + 76)
                    k = '5' if r > 0.88 and lit > 0.4 else '4' if lit > 0.35 or r > 0.7 else '3'
                else:
                    k = '2' if speck(x, y, seed + 71) > 0.85 else '3'
                g[y][x] = k


def face_end(skin, side, seed=0, low=False):
    """The face's west (east) end, under a south corner. On grass and rock the side's wall comes
    straight down from the level above, through the grass hanging over the face and on down to
    the foot, the face's stones running into it: the wall and its outline turn the corner
    without a break. The end stands in by INSET like the side above it, the columns past it
    left empty for the ground of the cell beside it (the tile's `ground`). Stone: the stones run
    on to the cell's side, the corners rounded."""
    if skin == 'stone':
        return stone_end(side, seed)
    ins = INSET
    g = face(skin, seed, *((ins, 15) if side == 'w' else (0, 15 - ins)), low=low)
    h = (lambda x: 0) if low else hang(seed)
    for y in range(16):
        for d in range(3):
            x = d + ins if side == 'w' else 15 - d - ins
            if d < 2:                                                 # the wall, top to foot
                k = stone_side(side, d, y / 15, skin, 2)
                g[y][x] = DARKER.get(k, k) if y >= FOOT - 1 else k
            elif y < h(x) - 1:                                        # its outline, down to the grass's
                g[y][x] = 'K'
    return g


def stone_end(side, seed=0):
    """The stone skin's face end: the dressed stones run on to the side, the corners rounded at
    the top (ROUND + 1) and at the foot (ROUND), so the stones turn the corner."""
    g = face('stone', seed)
    for y in range(FOOT):
        x = 0 if side == 'w' else 15
        if g[y][x] in 'Kmu1':                                         # no joint at the end
            g[y][x] = g[y][x + 1 if side == 'w' else x - 1]
    for (cy, rr, up) in ((TOP + ROUND + 1, ROUND + 1, True), (15 - ROUND, ROUND, False)):
        for y in range(16):
            for d in range(rr):
                x = d if side == 'w' else 15 - d
                if (up and y < TOP) or (up and y >= cy) or (not up and y <= cy):
                    continue
                dist = math.hypot(rr - d - 0.5, (cy - y - 0.5) if up else (y - cy - 0.5))
                if dist > rr:
                    g[y][x] = '.'
                elif dist > rr - 1 and g[y][x] != '.':
                    g[y][x] = STONES['stone'][1] if not up else STONES['stone'][3] if side == 'w' else STONES['stone'][1]
    return g


def face_join(skin, side, seed=0, low=False):
    """A face whose west (east) neighbour is the level reaching further south: it meets that
    level's side. On the west the side wall shades it."""
    g = face(skin, seed, low=low)
    for y in range(16):
        for d in range(5):
            x = d if side == 'w' else 15 - d
            if side == 'w':
                if bayer(x, y) < 0.9 - d * 0.2 and g[y][x] != '.':
                    g[y][x] = DARKER.get(g[y][x], g[y][x])
            elif d == 0 and y >= TOP:
                g[y][x] = DARKER.get(g[y][x], g[y][x])                # the crease
    return g


def stairs(skin, cheeks):
    """Steps cut into the face, 16x16: four treads lit on their lip, risers in shade, from the
    level's grass down to the ground, between cheeks of the face on the `cheeks` sides."""
    src = face(skin, 0)
    g = grid(16, 16)
    tread, riser, edge = {'earth': ('Xz', 'u', 'Z'), 'rock': ('32', '1', '4'), 'stone': ('43', '2', '5')}[skin]
    for y in range(16):
        for x in range(16):
            if ('l' in cheeks and x < 3) or ('r' in cheeks and x > 12):
                g[y][x] = src[y][x]
                if x in (2, 13) and y >= 2:
                    g[y][x] = 'm' if x == 2 else src[y][x]            # the cut: in shade on the left
                continue
            k = (y + 2) % 4
            g[y][x] = tread[0] if k == 0 else tread[1] if k == 1 else riser
            if k == 0 and speck(x, y, 74) > 0.8:
                g[y][x] = edge                                        # wear on the lip
            if skin == 'earth' and k == 2 and x % 7 == 3:
                g[y][x] = 'K'                                         # the pegs that hold the logs
            if y < 2 and skin != 'stone':
                g[y][x] = grass_px(x, y, 75) if y == 0 else 'I'        # the grass up to the top step
    return g


def shade_e(sand=False):
    """The shade an east side casts on the ground of the cell east of it: against
    the side, three full and two of dither, as deep as the shadow at a face's foot so it reads
    from afar; a floor, walkable. On grass, or lighter on sand."""
    g = grid(16, 16)
    for y in range(16):
        for x, p in enumerate((1.0, 1.0, 1.0, 0.55, 0.25)):
            if bayer(x, y) < p:
                g[y][x] = ('X' if x < 1 else 'e') if sand else ('i' if x < 2 else 'I')
    return g


def shade(sand=False):
    """The shadow a face casts on the ground under it: two rows deep against its foot, two of
    dither, transparent below. On grass, or lighter on sand."""
    g = grid(16, 16)
    rows = ((1.0, 'i', 'i'), (1.0, 'i', 'I'), (0.55, 'I', 'I'), (0.25, 'I', 'I')) if not sand else \
        ((1.0, 'X', 'e'), (1.0, 'e', 'e'), (0.55, 'e', 'e'), (0.25, 'e', 'e'))
    for y, (p, a, b) in enumerate(rows):
        for x in range(16):
            if bayer(x, y) < p:
                g[y][x] = a if bayer(x + 1, y + 2) < p * 0.6 else b
    return g


def frames(draw, n):
    return [(name, draw(k)) for k, name in enumerate(('base', 'v1', 'v2', 'v3', 'v4')[:n])]


def pieces(skin):
    s = f'scarp_{skin}_'
    out = []
    if skin in GRASS_SKINS:
        out += [
            (s + 'n', frames(lambda k: edge(skin, 'n', k), 5), "The level's north edge, on its edge cells."),
            (s + 'w', frames(lambda k: edge(skin, 'w', k), 3), 'Its west side, lit; also its south-west corner.'),
            (s + 'e', frames(lambda k: edge(skin, 'e', k), 3), 'Its east side, in shade; also its south-east corner.'),
            (s + 'nw', frames(lambda k: edge(skin, 'nw', k), 2), 'The outer corner, north-west, rounded.'),
            (s + 'ne', frames(lambda k: edge(skin, 'ne', k), 2), 'The outer corner, north-east, rounded.'),
            (s + 'in_nw', [('base', edge(skin, 'in_nw'))], 'An inner corner on the north side, toward the north-west.'),
            (s + 'in_ne', [('base', edge(skin, 'in_ne'))], 'An inner corner on the north side, toward the north-east.'),
            (s + 'in_sw', frames(lambda k: edge(skin, 'in_sw', k), 2), "A west side starting under the face of the level beside it."),
            (s + 'in_se', frames(lambda k: edge(skin, 'in_se', k), 2), "An east side starting under the face of the level beside it."),
        ]
    out += [
        (s + 's', frames(lambda k: face(skin, k), 5), 'The face under a level (ground); five frames picked by place.'),
        (s + 's_w', frames(lambda k: face_end(skin, 'w', k), 2), "The face's west end, under a south-west corner."),
        (s + 's_e', frames(lambda k: face_end(skin, 'e', k), 2), "The face's east end, under a south-east corner."),
        (s + 's_in_w', frames(lambda k: face_join(skin, 'w', k), 2), 'A face with the level to its west: in its shade.'),
        (s + 's_in_e', frames(lambda k: face_join(skin, 'e', k), 2), 'A face with the level to its east.'),
        (s + 'stairs', [('base', stairs(skin, 'lr'))], 'Steps cut into the face, one cell wide (ground, walkable).'),
    ]
    if skin in GRASS_SKINS:
        out += [
            (s + 's_low', frames(lambda k: face(skin, k, low=True), 3), 'The second row of a face two rows high, under a drop of two levels or more.'),
            (s + 's_low_w', frames(lambda k: face_end(skin, 'w', k, low=True), 2), "Its west end."),
            (s + 's_low_e', frames(lambda k: face_end(skin, 'e', k, low=True), 2), "Its east end."),
            (s + 's_low_in_w', frames(lambda k: face_join(skin, 'w', k, low=True), 2), 'Its row with the level to its west.'),
            (s + 's_low_in_e', frames(lambda k: face_join(skin, 'e', k, low=True), 2), 'Its row with the level to its east.'),
        ]
    out += [
        (s + 'stairs_l', [('base', stairs(skin, 'l'))], 'Steps two cells wide: the left one.'),
        (s + 'stairs_r', [('base', stairs(skin, 'r'))], 'Steps two cells wide: the right one.'),
    ]
    return out


def sprites():
    blocks = [sprite_text('scarp_shade', 16, 16, [('base', shade())],
                          'The shade a face casts on the grass of the row under it: a floor, walkable (tools/art/scarps.py).'),
              sprite_text('scarp_shade_sand', 16, 16, [('base', shade(True))], 'The same on sand, lighter.'),
              sprite_text('scarp_shade_e', 16, 16, [('base', shade_e())], 'The shade an east side casts on the grass east of it: a floor, walkable.'),
              sprite_text('scarp_shade_e_sand', 16, 16, [('base', shade_e(True))], 'The same on sand, lighter.')]
    for skin in SKINS:
        for name, fr, note in pieces(skin):
            blocks.append(sprite_text(name, 16, 16, fr, note + ' (tools/art/scarps.py)'))
    return [(OUT, '\n'.join(b.rstrip('\n') + '\n' for b in blocks))]
