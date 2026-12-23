"""Scarps: the edges of raised ground, for maps on more than one level (Saltmere's headland,
Thornwick's slopes). The map thinks in blocks: a level is a block of cells one height above the
ground around it, its edges run on the sides of the cells and turn only at right angles. In the
pixels the edge is soft: corners rounded off by a few pixels, the grass spilling over it
unevenly. Under its south edge a face fills the row below the ledge: 3 to 8 px of grass
hanging over about 10 px of stone (0.6 of a cell), its foot at the bottom of the cell. Light
from the top left.

The pieces are named scarp_<skin>_<piece>, in three skins: `earth`, a bank of soil and stones
under the grass, for meadows and hills; `rock`, grey stones, for headlands and sea cliffs;
`stone`, a dressed wall with no turf, for a paved level (a square). Stone has only the face.

On the level's own cells (objects over the level's grass; the side strips block):
  n            the level's north edge (lower above): a band of round clumps of grass with a
               dark outline, lit on their top left, the lower ground in their shade; no stone.
  w, e         its west and east sides (lower to that side): the same band of clumps, lit on
               the west, in shade on the east, a stone showing at its foot here and there. Also
               the south corners of the level, where the side runs down into the face's end.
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

Under the face:
  scarp_shade, scarp_shade_sand   the shade a face casts on the row under it, on grass or sand.
  scarp_shade_e  on plain grass right of an `e` side: the shade of the side wall.
  scarp_surf     (tools/art/coast.py) on the water under a face that stands in the sea.

Every piece of a kind meets every other at the sides of its cell (each edge comes in at the
same depth at both ends, the stones of a face meet at the same joint), so the frames can be
picked by place and a long edge never repeats. Standard library only."""

import math

from common import bayer, grid, sprite_text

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
TOP = 5          # where the grass hanging over a face ends, on the cell's sides
HANG = (3, 8)    # how far it hangs, least and most
UPPER = (4, 9)   # the face's two courses of stones, rows (first, last)
LOWER = (10, 14)
FOOT = 15        # the face's foot, the bottom row of its cell
ROUND_N = 6      # how far an outer corner on the north is rounded off
ROUND = 3        # the ends of a face, and the fill of an inner corner
INSET = 0        # how far a side stands in from its cell's side (the lower ground's, past it)


def speck(x, y, seed):
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff


def bumps(seed, base, lo, hi, notch=1):
    """A rim made of humps, like clumps of grass: humps 2 to 4 px wide, each rounded (its ends
    `notch` shallower), between `lo` and `hi`; `base` at both ends of the cell so any frame
    meets any other."""
    out, t = [], 0
    while len(out) < 16:
        w = 2 + int(speck(t, seed, 7) * 3)
        p = lo + int(speck(t, seed, 8) * (hi - lo + 1))
        out += [max(lo, p - notch) if w >= 3 and i in (0, w - 1) else p for i in range(w)]
        t += w
    out = out[:16]
    out[0] = out[15] = base
    out[1], out[14] = (out[1] + base) // 2, (out[14] + base) // 2
    return out


END = 2          # where a band's outline stands at the cell's ends, so any frame meets any other


def band(seed, st=None, quiet=0):
    """A band of clumps of grass along an edge that drops: round clumps 5 to 8 long, each 3 or
    4 deep, standing 0 or 1 in from the edge, overlapping a little. `st` is where a stone shows
    at the foot (its width at each t); for t < `quiet` the outline stays on the edge (where a
    rounded corner meets it). Returns (front, clump): `front[t]` is where the outline stands and
    `clump(d, t)` the clump a pixel falls in, as (nd, nt), its offset from that clump's middle
    over its radii, or None."""
    st = st or [0] * 16
    blobs, t = [], 0
    while t < 16:
        n = 5 + int(speck(t, seed, 91) * 4)
        if 16 - t - n < 5:                                            # the last clump fills the cell
            n = 16 - t if 16 - t <= 9 else 16 - t - 5
        f, rd = int(speck(t, seed, 93) * 2), 3 + int(speck(t, seed, 92) * 2)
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
    return front, clump


def stretches(seed, lo=2, hi=3):
    """Where a stone shows at the foot of a side, and how wide: one or two stones 3 to 4 px
    long, narrower at their ends, with long gaps; none at the cell's ends."""
    out, t, on = [0] * 16, 2 + int(speck(0, seed, 81) * 5), True
    while t < 14:
        n = (3 + int(speck(t, seed, 82) * 2)) if on else (5 + int(speck(t, seed, 83) * 5))
        if on:
            w = lo + int(speck(t, seed, 84) * (hi - lo + 1))
            for i in range(n):
                if t + i < 14:
                    out[t + i] = w - 1 if i in (0, n - 1) and w > 1 else w
        t += n
        on = not on
    return out


# ---- colours, by skin -------------------------------------------------------------------

# A face's stones: (joint, dark side, body, lit side, highlight).
STONES = {'earth': 'u2345', 'rock': 'K2345', 'stone': '13455'}
DARKER = {'4': '3', '3': '2', '2': '1', '1': 'm', 'm': 'K', '5': '4', 'X': 'z', 'z': 'U', 'U': 'u',
          'u': 'K', 'Z': 'X', 'J': 'j', 'j': 'I', 'I': 'i', 'i': 'i', 'K': 'K'}
LIGHTER = {'m': '1', '1': '2', '2': '3', '3': '4', '4': '4', '5': '5', 'u': 'U', 'U': 'z', 'z': 'X',
           'X': 'Z', 'Z': 'Z', 'K': 'm'}


def grass_px(x, y, seed):
    """The level's grass, as the ground tile draws it: mostly mid, a lit or a dark blade here
    and there."""
    r = speck(x, y, seed)
    return 'J' if r > 0.9 else 'I' if r > 0.84 else 'j'


def stone_side(side, d, ph):
    """A pixel `d` in of a stone showing at the foot of a side, `ph` along it (0 top .. 1 foot):
    lit on the west, in shade on the east."""
    if side == 'w':
        return '5' if ph < 0.25 and d >= 1 else '4' if d >= 1 else '3'
    return '2' if ph < 0.3 else '1'


def lit(side, nd, nt):
    """How lit a clump is where its surface faces (nd in from the edge, nt along it): the light
    comes from the top left."""
    nx, ny = {'n': (nt, nd), 'w': (nd, nt), 'e': (-nd, nt)}[side]
    return -(0.55 * nx + 0.85 * ny) - (0.35 if side == 'e' else 0)


def clump_px(side, d, t, front, clump, st, x, y):
    """A pixel `d` in from an edge that drops, `t` along it, in a band of clumps (see band()):
    a stone where one shows, the lower ground (in the clumps' shade on the north and the east),
    the clumps' dark outline, each clump round and lit on its top left, its back in shade on the
    level's grass (None past it)."""
    if d < st[t]:
        return stone_side(side, d, t / 15)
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


def edge(skin, piece, seed=0):
    """A transparent 16x16 piece of a level's edge on the level's own cell. Along each side that
    drops, a band of round clumps of grass with a dark outline (see band()); on a side a stone
    shows at its foot in stretches, on the north there is none. An outer corner on the north is
    one big clump, rounded off by ROUND_N; an inner one is rounded by ROUND; inside, the
    level's grass (transparent)."""
    g = grid(16, 16)
    corner = piece in ('nw', 'ne')
    side_ = 'w' if piece in ('w', 'nw', 'in_nw', 'in_sw') else 'e'
    prof = {'n': (*band(seed + 50, quiet=ROUND_N + 3 if corner else 0), [0] * 16)}
    for i, s_ in enumerate('we'):
        st = stretches(seed + 60 + i)
        if corner and s_ == side_:
            st = [0 if t <= ROUND_N + 3 else v for t, v in enumerate(st)]
        prof[s_] = (*band(seed + 52 + i, st, ROUND_N + 3 if corner and s_ == side_ else 0), st)

    def at(side, d, t):
        return ('px', clump_px(side, d, t, *prof[side], x, y))

    for y in range(16):
        for x in range(16):
            cx = (x if piece in ('w', 'nw', 'in_nw', 'in_sw') else 15 - x) - INSET   # as if on the west side
            hit = None
            if piece in ('n', 'nw', 'ne'):
                hit = at('n', y, x)
            if piece in ('w', 'e', 'nw', 'ne'):
                if hit is None or cx < y - INSET:
                    hit = at(side_, cx, y)
            if piece in ('nw', 'ne') and cx <= ROUND_N and y <= ROUND_N:  # the corner, one big clump
                c, rr = ROUND_N + 1, ROUND_N + 0.5                    # rounded off by ROUND_N
                r = math.hypot(c - cx - 0.5, c - y - 0.5)
                a = math.atan2(c - y - 0.5, c - cx - 0.5) / (math.pi / 2)   # 0 side .. 1 north
                if r > rr:                                            # outside: the lower ground,
                    if a > 0.4 and r <= rr + 1:                       # in the clumps' shade on the north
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
            if piece in ('in_sw', 'in_se'):                           # the side starts under a face's grass
                start = TOP + (0, 0, 1, 2, 3)[min(max(cx, 0), 4)]
                if y >= start:
                    hit = at(side_, cx, y)
                elif y == start - 1 and cx < 3:
                    hit = (side_, 1, 1)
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
    if skin == 'rock':
        pebbles(g, piece, seed)
    return g


# A stone showing through the grass near a rock edge: (dx, dy, key), lit from the top left.
PEBBLES = ([(1, 0, '4'), (2, 0, '3'), (0, 1, '3'), (1, 1, '2'), (2, 1, '2'), (3, 1, '1'), (1, 2, '1'), (2, 2, '1'), (3, 2, 'i')],
           [(0, 0, '4'), (1, 0, '3'), (0, 1, '2'), (1, 1, '1'), (2, 1, 'i')])


def pebbles(g, piece, seed):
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
            cx = depth + INSET
            x0, y0 = (cx if side == 'w' else 15 - cx - 3), along
        shape = PEBBLES[int(speck(seed, i, 63) * 2)]
        if all(0 <= x0 + dx < 16 and 0 <= y0 + dy < 16 and g[y0 + dy][x0 + dx] == '.' for dx, dy, _ in shape):
            for dx, dy, k in shape:
                g[y0 + dy][x0 + dx] = k


# ---- the face ---------------------------------------------------------------------------

def hang(seed):
    """The bottom of the grass hanging over a face, as rows from the top at each x: in clumps 2
    to 4 wide, 3 to 8 rows down, TOP on the cell's sides."""
    h = bumps(seed + 11, TOP, *HANG, notch=2)
    return lambda x: h[x]


def layout(seed):
    """The stones of a face cell, as (x0, x1, y0, y1): a heap of round stones in two courses
    whose joints never line up, the lower ones bigger, the upper ones half under the grass,
    of different sizes. Every frame has a joint on the cell's west side and a stone ending on its
    east side in each course, so any frame meets any other."""
    out = []
    for course, (ya, yb, lo, hi, first) in enumerate(((UPPER[0] - 1, UPPER[1], 4, 6, 2), (UPPER[1] + 1, LOWER[1], 5, 7, 4))):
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
    """The face's stones over columns x0..x1, under the grass already drawn; between them the
    joints (on earth, soil), at the bottom the foot."""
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
    if skin == 'rock':
        cracks(g, seed, x0, x1)
    if skin != 'stone':
        foot_grass(g, seed, x0, x1)


def cracks(g, seed, x0, x1):
    """A crack down the rock, lit on its left, inside the cell."""
    x = x0 + 3 + int(speck(0, seed, 43) * max(1, x1 - x0 - 6))
    y = UPPER[0] + 1 + int(speck(1, seed, 44) * 3)
    for _ in range(3 + int(speck(2, seed, 45) * 4)):
        if not (x0 < x < x1 and y < FOOT) or g[y][x] in 'ijIJK':
            break
        g[y][x] = 'K'
        if g[y][x - 1] not in 'KmijIJ.':
            g[y][x - 1] = LIGHTER.get(g[y][x - 1], g[y][x - 1])
        y += 1
        x += 1 if speck(x, y, seed + 46) > 0.6 else -1 if speck(x, y, seed + 47) > 0.75 else 0


def foot_grass(g, seed, x0, x1):
    """Tufts of grass growing up in front of the face's foot, never at the cell's sides."""
    for x in range(x0 + 2, x1 - 1):
        if speck(x, seed, 48) > 0.8:
            for i in range(1 + int(speck(x, seed, 49) * 3)):
                g[FOOT - i][x] = 'i' if i == 0 else 'I' if i == 1 else 'j'


def turf(g, bottom, x0=0, x1=15, seed=0):
    """The level's grass hanging over the top of a face down to bottom(x): its top like the
    ground's grass, a shaded band and a dark underside, blades hanging past it."""
    for x in range(x0, x1 + 1):
        b = bottom(x)
        for y in range(b):
            d = b - 1 - y
            g[y][x] = ('i' if speck(x, y, seed + 61) > 0.25 else 'I') if d == 0 else \
                ('I' if speck(x, y, seed + 62) > 0.45 else 'j') if d == 1 else grass_px(x, y, seed + 63)
        if 0 < x < 15 and speck(x, seed, 64) > 0.72 and b + 1 < FOOT:
            g[b][x] = 'I'                                             # a blade hanging over the stone
            if speck(x, seed, 65) > 0.5:
                g[b + 1][x] = 'i'


def face(skin, seed=0, x0=0, x1=15):
    """A cell of the face, columns x0..x1 (the rest left transparent for the caller)."""
    g = grid(16, 16)
    if skin == 'stone':
        coping(g, x0, x1, seed)
    else:
        turf(g, hang(seed), x0, x1, seed)
    stones(g, skin, seed, x0, x1)
    return g


def coping(g, x0, x1, seed):
    """The stone skin's top: a course of coping stones over the wall, lit along its edge, the
    paving of the square behind it; then the wall's joint under it."""
    for x in range(x0, x1 + 1):
        for y in range(TOP):
            g[y][x] = '5' if y == 0 else '4' if y == 1 else '3' if y < TOP - 1 else 'm'
            if y in (1, 2) and x % 8 == 7:
                g[y][x] = '2'                                         # the joint between two copings
            elif y == 2 and speck(x, y, seed + 71) > 0.85:
                g[y][x] = '2'


def face_end(skin, side, seed=0):
    """The face's west (east) end, under a south corner: the side's rim comes down from the
    level above through the grass hanging over the face, and the stones run on to the cell's
    side, the outer corners rounded at the top (ROUND + 1) and at the foot (ROUND), so the
    stones turn the corner."""
    g = face(skin, seed)
    h = hang(seed)
    for y in range(16):
        for d in range(4):
            x = d + INSET if side == 'w' else 15 - d - INSET
            if skin != 'stone' and y < h(x):                          # the side, down to the stone
                k = edge_px(side, d, 1, x, y)
                if k:
                    g[y][x] = k
            elif d == 0 and y < FOOT and g[y][x] in 'Kmu1':           # no joint at the end: the stone
                g[y][x] = g[y][x + 1 if side == 'w' else x - 1]       # runs on to the side
    top = min(h(0 if side == 'w' else 15), TOP) if skin != 'stone' else TOP
    for (cy, rr, up) in ((top + ROUND + 1, ROUND + 1, True), (15 - ROUND, ROUND, False)):
        for y in range(16):
            for d in range(rr):
                x = d if side == 'w' else 15 - d
                if (up and y < top) or (up and y >= cy) or (not up and y <= cy):
                    continue
                dist = math.hypot(rr - d - 0.5, (cy - y - 0.5) if up else (y - cy - 0.5))
                if dist > rr:
                    g[y][x] = '.'
                elif dist > rr - 1 and g[y][x] not in '.ijIJ':
                    g[y][x] = STONES[skin][1] if not up else STONES[skin][3] if side == 'w' else STONES[skin][1]
    return g


def face_join(skin, side, seed=0):
    """A face whose west (east) neighbour is the level reaching further south: it meets that
    level's side. On the west the side wall shades it."""
    g = face(skin, seed)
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
