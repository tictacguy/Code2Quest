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
  n            the level's north edge (lower above): no stone; the lower ground darker behind
               the clumps' unbroken dark rim, their tops lit.
  w, e         its west and east sides (lower to that side): a strip of the side wall, lit on
               the west, in shade on the east, the grass spilling over it. Also the south
               corners of the level, where the side runs down into the face's end.
  nw, ne       outer corners on the north (lower above and to that side), rounded.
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
# under it; a side is a line of stone with the grass's clumps over it (1 to 3 wide there, 2 to 4
# here, so a side still reads on a meadow); a north edge
# is the clumps alone; outer corners on the north rounded by 6, the ends of a face by 3, inner
# corners filled by 3; the shade under a face 2 rows deep and 2 of dither.
TOP = 5          # where the grass hanging over a face ends, on the cell's sides
HANG = (3, 8)    # how far it hangs, least and most
UPPER = (4, 9)   # the face's two courses of stones, rows (first, last)
LOWER = (10, 14)
FOOT = 15        # the face's foot, the bottom row of its cell
SIDE = 3         # how wide a side's line of stone shows, at the ends of a cell (2 to 4 inside)
ROUND_N = 6      # how far an outer corner on the north is rounded off
ROUND = 3        # the ends of a face, and the fill of an inner corner
INSET = 0        # how far a side stands in from its cell's side (the lower ground's, past it)


def speck(x, y, seed):
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff


def clumps(seed, base, lo, hi):
    """An edge made of clumps of grass: a depth for each t (0..15), held for 2 to 4 pixels at a
    time, between `lo` and `hi`, `base` at both ends of the cell so any frame meets any other."""
    out, t = [], 0
    while len(out) < 16:
        n = 2 + int(speck(t, seed, 7) * 3)
        v = base if t == 0 or t + n >= 15 else lo + int(speck(t, seed, 8) * (hi - lo + 1))
        out += [v] * n
        t += n
    out = out[:16]
    out[0] = out[15] = base
    return out


# ---- colours, by skin -------------------------------------------------------------------

# A side's line of stone from its outer edge in: the west in the light, the east in shade.
LINE_KEYS = {'w': '234', 'e': '211'}
# A face's stones: (joint, dark side, body, lit side, highlight).
STONES = {'earth': 'u1234', 'rock': 'K1234', 'stone': 'm2345'}
DARKER = {'4': '3', '3': '2', '2': '1', '1': 'm', 'm': 'K', '5': '4', 'X': 'z', 'z': 'U', 'U': 'u',
          'u': 'K', 'Z': 'X', 'J': 'j', 'j': 'I', 'I': 'i', 'i': 'i', 'K': 'K'}
LIGHTER = {'m': '1', '1': '2', '2': '3', '3': '4', '4': '4', '5': '5', 'u': 'U', 'U': 'z', 'z': 'X',
           'X': 'Z', 'Z': 'Z', 'K': 'm'}


def grass_px(x, y, seed):
    """The level's grass, as the ground tile draws it: mostly mid, a lit or a dark blade here
    and there."""
    r = speck(x, y, seed)
    return 'J' if r > 0.9 else 'I' if r > 0.84 else 'j'


def edge_px(skin, side, d, line, cover, x, y):
    """A pixel `d` in from an edge that drops, on the side `side`. On the north, no stone: the
    lower ground behind the clumps in their shade (1 or 2 px), their dark rim unbroken, the
    clump's top lit. On a side, the line of stone (`line` wide, at least 2 px showing past the
    clumps that come over it to `cover`), then in the light (west) a lit lip of grass, in the
    shade (east) a dark rim. Past that the level's grass (None)."""
    if side == 'n':
        if d < cover:
            return 'I'
        if d == cover:
            return 'i' if speck(x, y, 31) > 0.15 else 'I'
        if d == cover + 1:
            return 'J' if speck(x, y, 33) > 0.3 else None
        if d == cover + 2:
            return 'J' if speck(x, y, 32) > 0.75 else None
        return None
    if d < cover:
        k = LINE_KEYS[side][min(d, len(LINE_KEYS[side]) - 1)]
        if speck(x, y, 29) > 0.8:
            k = DARKER[k] if side == 'e' or speck(x, y, 30) > 0.5 else LIGHTER[k]   # a stone in the line
        return k
    if side == 'w':
        if d == cover:
            return 'J' if speck(x, y, 31) > 0.15 else 'j'             # the lip, in the light
        if d == cover + 1:
            return 'J' if speck(x, y, 32) > 0.55 else None
        return None
    if d == cover:
        return 'i' if speck(x, y, 31) > 0.25 else 'I'                 # the rim, in shade
    if d == cover + 1:
        return 'I' if speck(x, y, 32) > 0.5 else None
    return None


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


def edge(skin, piece, seed=0):
    """A transparent 16x16 piece of a level's edge on the level's own cell: along each side that
    drops, the line of stone with the grass's clumps over it (on the north the clumps alone),
    the level's grass (transparent) inside. Outer corners on the north are rounded off; the
    lower ground outside the round is the fusion's, as on the sides."""
    g = grid(16, 16)
    line = {s_: [min(4, max(2, SIDE + (1 if speck(t // 3, seed, 40 + i) > 0.7 else -1 if speck(t // 3, seed, 42 + i) > 0.75 else 0)))
                 if 0 < t < 15 else SIDE for t in range(16)] for i, s_ in enumerate('we')}
    line['n'] = [0] * 16
    over = {s_: clumps(seed + 50 + i, 1 if s_ == 'n' else 0, 1 if s_ == 'n' else 0, 2) for i, s_ in enumerate('nwe')}

    def at(side, d, t):
        cover = max(2, line[side][t] - over[side][t]) if side != 'n' else over['n'][t]
        return side, d, line[side][t], cover

    for y in range(16):
        for x in range(16):
            cx = (x if piece in ('w', 'nw', 'in_nw', 'in_sw') else 15 - x) - INSET   # as if on the west side
            hit = None
            if piece in ('n', 'nw', 'ne'):
                hit = at('n', y, x)
            if piece in ('w', 'e', 'nw', 'ne'):
                side = 'w' if piece in ('w', 'nw') else 'e'
                if hit is None or cx < y - INSET:
                    hit = at(side, cx, y)
            if piece in ('nw', 'ne') and cx < ROUND_N and y < ROUND_N:  # the corner rounded off
                r = math.hypot(ROUND_N - cx - 0.5, ROUND_N - y - 0.5)
                if r > ROUND_N or cx < 0:                             # outside: the lower ground,
                    if cx >= 0 and r <= ROUND_N + 1.6 and y < cx + 1:  # in the shade of the round on the north
                        g[y][x] = 'I'
                    continue
                a = math.atan2(ROUND_N - y - 0.5, ROUND_N - cx - 0.5) / (math.pi / 2)   # 0 side .. 1 north
                side = 'n' if a > 0.5 else ('w' if piece == 'nw' else 'e')
                hit = (side, round(ROUND_N - r), round(SIDE * (1 - a)), max(0, round(SIDE * (1 - a)) - 1))
            if piece in ('in_nw', 'in_ne'):                           # the side above ends round the corner
                if cx < 0:
                    continue
                r = math.hypot(cx + 0.5, y + 0.5)
                a = math.atan2(y + 0.5, cx + 0.5) / (math.pi / 2)     # 0 along the north .. 1 down the side
                if r < ROUND + 1:
                    side = ('w' if piece == 'in_nw' else 'e') if a > 0.5 else 'n'
                    w_ = round(SIDE * a)
                    hit = (side, max(0, round(r - (ROUND - w_ - 1))) if a <= 0.5 else round(r) - 1, w_, max(0, w_ - 1))
            if piece in ('in_sw', 'in_se'):                           # the side starts under a face's grass
                side = 'w' if piece == 'in_sw' else 'e'
                start = TOP + (0, 0, 1, 2, 3)[min(max(cx, 0), 4)]
                if y >= start:
                    hit = at(side, cx, y)
                elif y == start - 1 and cx < SIDE + 1:
                    hit = (side, SIDE, SIDE, SIDE)
            if hit is None:
                continue
            side, d, w_, cover = hit
            if d < 0:
                continue
            k = edge_px(skin, side, d, w_, cover, x, y)
            if k:
                g[y][x] = k
    if skin == 'rock':
        pebbles(g, piece, seed)
    return g


# ---- the face ---------------------------------------------------------------------------

def hang(seed):
    """The bottom of the grass hanging over a face, as rows from the top at each x: in clumps 2
    to 4 wide, 3 to 8 rows down, TOP on the cell's sides."""
    h = clumps(seed + 11, TOP, *HANG)
    return lambda x: h[x]


def layout(seed):
    """The stones of a face cell, as (x0, x1, y0, y1): big rounded boulders the face's whole
    height, two or three to a cell, in some frames one of them split into two stacked. Every
    frame has a joint on the cell's west side and a boulder ending on its east side, so any
    frame meets any other; the boulders' round shoulders leave that joint a notch at the top and
    the foot, never a line down the face."""
    out, x = [], 1
    cuts = []
    while True:
        x += 5 + int(speck(x, seed, 22) * 4)
        if x > 11:
            break
        cuts.append(x)
    edges = [0] + cuts + [16]
    for k, (a, b) in enumerate(zip(edges, edges[1:])):
        a, b = a + 1, b - 1
        if b - a >= 4 and speck(k, seed, 23) > 0.7:                   # two stones stacked
            m = UPPER[1] + int(speck(k, seed, 24) * 2) - 1
            out += [(a, b, UPPER[0], m), (a, b, m + 1, LOWER[1])]
        else:
            out.append((a, b, UPPER[0] - int(speck(k, seed, 25) * 2), LOWER[1]))
    return out


def stone_px(skin, x, y, st, seed):
    """A pixel of one stone: rounded at its corners (more for a big one), its top edge lit, its
    left side lit above, the rest of it dark and darker toward its foot, a grain in its body."""
    joint, dark, body, lit, high = STONES[skin]
    x0, x1, y0, y1 = st
    r = 3 if x1 - x0 >= 5 and y1 - y0 >= 7 else 2 if x1 - x0 >= 3 and y1 - y0 >= 3 else 1
    dx, dy = min(x - x0, x1 - x), min(y - y0, y1 - y)
    if dx < r and dy < r and (r - dx - 0.5) ** 2 + (r - dy - 0.5) ** 2 > r * r:
        return None                                                   # a corner rounded off
    v = (y - y0) / max(1, y1 - y0)
    if y - y0 <= max(0, r - dx) and y < (y0 + y1) / 2:               # its top edge, round its shoulders
        return high if x - x0 <= r and speck(x, y, seed + 31) > 0.4 else lit
    if x == x0:
        return lit if v < 0.5 else body
    if x == x1 or y == y1:
        return dark
    k = speck(x, y, seed + 33)
    if v > 0.55 and bayer(x, y) < (v - 0.55) * 2.2:
        return dark                                                   # in shade toward its foot
    return lit if k > 0.93 else dark if k > 0.8 else body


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
            for st in sts:
                if st[0] <= x <= st[1] and st[2] <= y <= st[3]:
                    k = stone_px(skin, x, y, st, seed)
                    break
            if k is None and skin == 'earth' and speck(x, y, seed + 34) > 0.6:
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
    """The face's west (east) end, under a south corner: the side's line of stone comes down
    from the level above, through the grass hanging over the face, and the stones run on to the
    cell's side, the last of them rounded at the foot."""
    g = face(skin, seed)
    h = hang(seed)
    for y in range(16):
        for d in range(SIDE + 2):
            x = d + INSET if side == 'w' else 15 - d - INSET
            if skin != 'stone' and y < h(x):                          # the side, down to the stone
                k = edge_px(skin, side, d, SIDE, SIDE, x, y)
                if k:
                    g[y][x] = k
            elif d == 0 and y < FOOT and g[y][x] in 'Kmu':           # no joint at the end: the stone
                g[y][x] = g[y][x + 1 if side == 'w' else x - 1]       # runs on to the side
    for y in range(16 - ROUND, 16):                                   # rounded at the foot
        for d in range(ROUND):
            x = d if side == 'w' else 15 - d
            if math.hypot(ROUND - d - 0.5, y - (15 - ROUND) - 0.5) > ROUND:
                g[y][x] = '.'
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
