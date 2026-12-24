"""Canals: the stone banks of a canal cut into a town at the ground's level (Reedholm), in the
style of the dressed-stone skin of tools/art/scarps.py.

A canal is a run of water cells. On every water cell beside the land the paving's edge, the
coping, stands MARGIN px out over the water; where the water lies south of it the quay's wall
shows under the coping, two courses of round dressed stones down to a dark foot at the
waterline, and its shade lies on the water under it. A corner can be cut: a cell split along its
diagonal, its land half paved with the coping's slabs, the bank running across it at 45 degrees.

Every piece is worked out in pixels from the cell and its 8 neighbours, each one of
  w  water          l  land
  a  land on its north-west half    b  north-east    c  south-east    d  south-west
the coping being every water pixel within MARGIN of a land pixel, the wall hanging from the
coping's south edge, so any piece meets any other at the sides of its cell. Light from the top
left: the coping's north and west edges lit, a shade on the water east of a west bank.

Pieces (on water, layer object, ground canal_water, unless said):
  canal_<sides>[_x<corners>]   the banks at right angles: the land sides (n, e, s, w) and the
                               land corners whose two sides are water.
  canal_k_<code>               a bank with a cut corner near it: code is the cell and its
                               neighbours n, ne, e, se, s, sw, w, nw in the letters above.
  canal_n_end_e ... _s_end_w   a north (south) bank ending where the canal runs out into open
                               water to the east (west).
  canal_stairs_n_l, _r         steps down a north bank's wall to the water, two cells, west to
                               east; canal_stairs_s_l, _r the same down a south bank.
  bridge_canal_h_nw ... _se    a stone bridge two cells wide carrying an east-west way over a
                               canal two cells wide; bridge_canal_v_* (rows n, m, s) a north-south way.
  dock_canal_s, _n, _w, _e     the first cell of a jetty (bridges.deck_v, deck_h) leaving a bank;
                               dock_canal_v its far end over open canal water.
  dock_canal_wide_wn, _ws, _n, a jetty two cells wide running east-west, one deck over both cells:
  _s, _en, _es                 its first cell on a west bank, its length, its free east end.
  boat_canal_l, _r             objects.boat() afloat; boat_moored_l, _r tied along a south bank to
                               a bollard; boat_moored_ring_l, _r, _bl, _br tied to a ring in a north bank.
  canal_n_ring, canal_s_ring   iron mooring rings in a bank's wall, in its coping.
On land: canal_quay, the quay's paving (ground), a strip one cell wide along every bank;
canal_quay_<a|b|c|d> the quay on half a cell, so its outer edge is cut as the bank is (floor,
over grass, path, cobble or sand: quay_cuts() says where); canal_bollard, canal_bollard_rope on it.
canal_water is the water sprite with no blend, so no foam laps at a stone bank.

  python3 tools/art/art.py write canals    writes assets/sprites/tiles/canals.sprite
  python3 tools/art/canals.py tiles        prints the block of data/tiles.toml for the kit
Standard library only."""

import math
import sys

from common import grid, sprite_text

OUT = 'assets/sprites/tiles/canals.sprite'
WHOLE_FILES = True                     # art.py writes canals.sprite whole

MARGIN = 3     # how far the coping stands out over the water
FILL = 2       # the fill of an inner corner of the water
COURSE = 5     # rows of a course of the wall's stones

ORDER = ((0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1))   # n ne e se s sw w nw
NAMES = ('n', 'ne', 'e', 'se', 's', 'sw', 'w', 'nw')


def speck(x, y, seed):
    n = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFF) / 65535.0


def slab(x, y, seed=0):
    """A pixel of the quay's paving of B slabs, the same in every cell so a cut corner's land
    half runs on into the canal_quay beside it: two courses of slabs 8 rows high, their joints
    staggered by the variant (none on the cell's sides, so the slabs run on from cell to cell),
    each slab lit along its top and left edge."""
    course = y // 8
    cut = (5 + 6 * seed) % 13 + 1 if course == 0 else (11 + 5 * seed) % 13 + 1
    if y % 8 == 7:
        return '3'                                                # the joint under a course
    if x == cut:
        return '3'                                                # the joint between two slabs
    if y % 8 == 0 or x == cut + 1:
        return '5' if speck(x, y, seed + 90) > 0.35 else '4'      # lit on its top and left edge
    r = speck(x, y, seed + 91)
    return '5' if r > 0.94 else '3' if r < 0.04 else '4'


def quay(seed=0):
    """canal_quay: a cell of the bank's paving, a strip one cell wide along a canal."""
    return [[slab(x, y, seed) for x in range(16)] for y in range(16)]


def quay_half(h, seed=0):
    """canal_quay_<h>: the quay's paving on half h of the cell only (h as for the cut corners:
    a north-west, b north-east, c south-east, d south-west), the rest left to the ground under
    it, so the quay's outer edge runs at 45 degrees with the bank's cut; the slabs' edge along
    the cut lit where it faces north-west, a joint where it faces south-east."""
    edge = {'a': '3', 'b': '3', 'c': '5', 'd': '4'}[h]
    g = [['.'] * 16 for _ in range(16)]
    for v in range(16):
        for u in range(16):
            if half(h, u, v):
                inner = all(half(h, u + du, v + dv) for du, dv in ((1, 0), (-1, 0), (0, 1), (0, -1))
                            if 0 <= u + du < 16 and 0 <= v + dv < 16)
                g[v][u] = slab(u, v, seed) if inner else edge
    return g


CORNER = {(-1, -1): 'a', (1, -1): 'b', (1, 1): 'c', (-1, 1): 'd'}


def quay_cuts(at, W, H):
    """Where the quay's outer edge is cut at 45 degrees, as the bank is: at(x, y) is 'q' for a
    canal_quay cell (a W x H map), 'w' for the canal (water, banks, bridges), 'x' for what the quay may meet
    at a right angle (a building, a wall, a way crossing at a bridge), 'o' for other ground.
    A cell of other ground with quay on two sides round a corner (a hollow of the edge) takes
    the quay on that half; then a quay cell with other ground on two sides round a corner (a
    point of the edge) keeps the quay only on the opposite half, unless a hollow beside it was
    cut already. Returns {(x, y): half}."""
    cells = [(x, y) for y in range(H) for x in range(W)]
    out = {}
    for x, y in cells:
        if at(x, y) != 'o':
            continue
        for (sx, sy), h in CORNER.items():
            if at(x + sx, y) == 'q' and at(x, y + sy) == 'q' and at(x + sx, y + sy) in 'qw' \
                    and at(x - sx, y) != 'q' and at(x, y - sy) != 'q':
                out[(x, y)] = h
    for x, y in cells:
        if at(x, y) != 'q' or any((x + dx, y + dy) in out for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
            continue
        for (sx, sy), h in CORNER.items():
            if at(x + sx, y) == 'o' and at(x, y + sy) == 'o' and at(x + sx, y + sy) == 'o' \
                    and at(x - sx, y) in 'qw' and at(x, y - sy) in 'qw':
                out[(x, y)] = CORNER[(-sx, -sy)]
    return out


def half(t, u, v):
    """Whether pixel (u, v) of a cell of type t is land."""
    return (t == 'l' or (t == 'a' and u + v <= 15) or (t == 'b' and u > v)
            or (t == 'c' and u + v >= 16) or (t == 'd' and u <= v))


def cells(code):
    """{(dx, dy): type} for a 9-letter code: the cell, then its neighbours in ORDER."""
    out = {(0, 0): code[0]}
    for d, t in zip(ORDER, code[1:]):
        out[d] = t
    return out


_SOLID = {}


def solid(code):
    """(land, top) over the 48x48 pixels of the cell and its neighbours (the cell at 16..31):
    the land, and the coping on the water within MARGIN of it, an inner corner filled."""
    if code in _SOLID:
        return _SOLID[code]
    c = cells(code)
    land = [[half(c.get((x // 16 - 1, y // 16 - 1), 'w'), x % 16, y % 16) for x in range(48)] for y in range(48)]
    top = [[False] * 48 for _ in range(48)]
    r = MARGIN
    for y in range(48):
        for x in range(48):
            if land[y][x]:
                continue
            for dy in range(-r, r + 1):
                for dx in range(-r, r + 1):
                    yy, xx = y + dy, x + dx
                    if 0 <= yy < 48 and 0 <= xx < 48 and land[yy][xx] and math.hypot(dx, dy) <= r + 0.01:
                        top[y][x] = True
                        break
                if top[y][x]:
                    break
    for cx in range(3):                  # each water cell: fill its inner corners at right angles
        for cy in range(3):
            if c.get((cx - 1, cy - 1), 'w') != 'w':
                continue
            for sx, sy in ((-1, -1), (1, -1), (-1, 1), (1, 1)):
                if c.get((cx - 1 + sx, cy - 1), 'w') == 'l' and c.get((cx - 1, cy - 1 + sy), 'w') == 'l':
                    ox = cx * 16 + (r if sx < 0 else 15 - r)
                    oy = cy * 16 + (r if sy < 0 else 15 - r)
                    for k in range(FILL + 1):
                        for j in range(FILL + 1):
                            if math.hypot(FILL - k + 0.5, FILL - j + 0.5) > FILL + 0.3:
                                top[oy - sy * j][ox - sx * k] = True
    _SOLID[code] = (land, top)
    return land, top


def piece(code, seed=0):
    """The 16x16 piece for the cell of `code` (water, or a cut corner)."""
    land, top = solid(code)
    sol = lambda x, y: 0 <= x < 48 and 0 <= y < 48 and (land[y][x] or top[y][x])
    g = grid(16, 16)
    c = cells(code)
    horiz = c[(0, -1)] != 'w' or c[(0, 1)] != 'w'
    cuts = set()
    x = 2 + int(speck(1, seed, 72) * 5)
    while x < 16:
        cuts.add(x)
        x += 4 + int(speck(x, seed, 73) * 6)
    for y in range(16):                                           # the coping, and the slabs of a cut corner
        for x in range(16):
            X, Y = x + 16, y + 16
            if not (top[Y][X] or land[Y][X]):
                continue
            wn, ww, we, ws = not sol(X, Y - 1), not sol(X - 1, Y), not sol(X + 1, Y), not sol(X, Y + 1)
            r = speck(x, y, seed + 70)
            if wn or ww:
                k = '5'                                            # the arris toward the light
            elif we or ws:
                k = '3'                                            # the arris away from it
            else:
                k = '5' if r > 0.86 else '3' if r < 0.14 else '4'
            if land[Y][X] and not (wn or ww or we or ws):
                k = slab(x, y, seed)                               # the land half: the quay's slabs
            elif (horiz and x in cuts and not (wn or ws)) or (not horiz and y in cuts and not (ww or we)):
                k = '3'                                            # a joint between two slabs
            g[y][x] = k

    courses = 1 if c[(0, 1)] == 'l' else 2                       # a canal a cell wide: the far bank in the way
    wall = COURSE * courses + 1

    def wall_top(x, y):
        for k in range(1, wall + 3):
            if sol(x + 16, y + 16 - k):
                return k
        return 0

    sts = []                                                       # the stones: (x0, x1, k0, k1)
    for cc in range(courses):
        edges, x = [0], (4 + int(speck(cc, seed, 23) * 4)) if cc else (6 + int(speck(cc, seed, 24) * 4))
        while x < 12:
            edges.append(x)
            x += 7 + int(speck(x, seed, 22 + cc) * 5)
        edges.append(16)
        for a, b in zip(edges, edges[1:]):
            sts.append((a + 1, b - 1, 1 + COURSE * cc, COURSE + COURSE * cc))

    def stone(x, k, st):
        x0, x1, k0, k1 = st
        w, h = max(1, x1 - x0 + 1), k1 - k0 + 1
        nx, ny = (x - x0 + 0.5) / w * 2 - 1, (k - k0 + 0.5) / h * 2 - 1
        if abs(nx) ** 2.4 + abs(ny) ** 2.4 > 1:
            return None
        t = nx * 0.55 + ny
        if t < -0.7:
            return '5' if nx < 0 and speck(x, k, seed + 31) > 0.45 else '4'
        if t < -0.25:
            return '4'
        if t > 0.75 or (nx > 0.8 and ny > -0.2):
            return '2' if k >= wall - 2 else '3'
        return '4' if speck(x, k, seed + 32) > 0.93 else '3'

    for y in range(16):                                           # the wall under the coping's south edge
        for x in range(16):
            if g[y][x] != '.':
                continue
            k = wall_top(x, y)
            if not k:
                continue
            if k < wall:
                px = next((p for st in sts if st[0] - 1 <= x <= st[1] + 1 and st[2] <= k <= st[3]
                           for p in [stone(x, k, st)] if p), None)
                g[y][x] = px or ('1' if k >= wall - 1 else '2')
            elif k == wall:
                g[y][x] = '1' if speck(x, y, seed + 41) > 0.35 else 'm'   # the foot, wet
            elif k == wall + 1 or (k == wall + 2 and (x + y) % 2 == 0):
                g[y][x] = 'a'                                         # its shade on the water
    for y in range(16):                                           # the water beside the coping
        for x in range(16):
            if g[y][x] != '.':
                continue
            X, Y = x + 16, y + 16
            if (sol(X - 1, Y) or sol(X - 2, Y)) and not sol(X, Y - 1):
                g[y][x] = 'a'                                         # the shade east of a west bank
            elif sol(X - 3, Y) and not sol(X, Y - 1) and y % 2 == 0:
                g[y][x] = 'a'
            elif sol(X, Y + 1) and (x + seed) % 3:
                g[y][x] = 'd'                                         # a glint under a south bank
            elif sol(X + 1, Y) and (y + seed) % 3:
                g[y][x] = 'd'                                         # and beside an east bank
    return g


def canon(code):
    """The code with the corners that change nothing set to x: a corner beside a land side."""
    c = list(code)
    for i in (2, 4, 6, 8):                                         # ne, se, sw, nw
        if c[i - 1] == 'l' or c[(i % 8) + 1] == 'l':
            c[i] = 'x'
    return ''.join(c)


def name_of(code):
    code = canon(code)
    if set(code) <= set('wlx'):
        c = cells(code)
        sides = ''.join(s for s, d in zip('nesw', ((0, -1), (1, 0), (0, 1), (-1, 0))) if c[d] == 'l')
        corners = [n for n, d in zip(NAMES, ORDER) if len(n) == 2 and c[d] == 'l']
        return 'canal_' + (sides or 'o') + ('_x' + '_'.join(corners) if corners else '')
    return 'canal_k_' + code


def code_at(kind, x, y):
    """The code of cell (x, y) of a map, kind(x, y) giving each cell's letter ('w' outside)."""
    return kind(x, y) + ''.join(kind(x + dx, y + dy) for dx, dy in ORDER)


def pick(kind, x, y, is_open=lambda x, y: False):
    """The id for cell (x, y): kind(x, y) its letter, is_open(x, y) the open water (a lake)
    a canal runs out into. 'canal_o' is open canal water: canal_water."""
    n = name_of(code_at(kind, x, y))
    for side, dx in (('e', 1), ('w', -1)):
        if n in ('canal_n', 'canal_s') and is_open(x + dx, y):
            return f'{n}_end_{side}'
    return n


# ---------- the shapes the pieces are made for ----------
def ring(c, W=16, H=14, width=2):
    """A canal `width` wide round a block, both banks cut at every corner by c cells (0: right
    angles): the letters of its cells, rows of strings."""
    g = [['l'] * W for _ in range(H)]
    ox0, oy0, ox1, oy1 = 2, 2, W - 3, H - 3                       # the water's outer edge
    for y in range(oy0, oy1 + 1):
        for x in range(ox0, ox1 + 1):
            g[y][x] = 'w'
    bx0, by0, bx1, by1 = ox0 + width, oy0 + width, ox1 - width, oy1 - width   # the block inside
    for y in range(by0, by1 + 1):
        for x in range(bx0, bx1 + 1):
            g[y][x] = 'l'
    if c:
        for (cx, cy, sx, sy, out_t, in_t) in ((ox0, oy0, 1, 1, 'a', 'c'), (ox1, oy0, -1, 1, 'b', 'd'),
                                              (ox0, oy1, 1, -1, 'd', 'b'), (ox1, oy1, -1, -1, 'c', 'a')):
            for y in range(H):
                for x in range(W):
                    d = (x - cx) * sx + (y - cy) * sy
                    if (x - cx) * sx >= 0 and (y - cy) * sy >= 0:
                        if d < c - 1:
                            g[y][x] = 'l'
                        elif d == c - 1:
                            g[y][x] = out_t
        for (cx, cy, sx, sy, t) in ((bx0, by0, 1, 1, 'c'), (bx1, by0, -1, 1, 'd'),
                                    (bx0, by1, 1, -1, 'b'), (bx1, by1, -1, -1, 'a')):
            for y in range(H):
                for x in range(W):
                    d = (x - cx) * sx + (y - cy) * sy
                    if (x - cx) * sx >= 0 and (y - cy) * sy >= 0:
                        if d < c - 1:
                            g[y][x] = 'w'
                        elif d == c - 1:
                            g[y][x] = t
    return [''.join(r) for r in g]


ROT = {'a': 'b', 'b': 'c', 'c': 'd', 'd': 'a', 'w': 'w', 'l': 'l'}


def rotations(g):
    """The shape g (rows of letters) turned through 0, 90, 180 and 270 degrees, clockwise."""
    out = [g]
    for _ in range(3):
        h, w = len(g), len(g[0])
        g = [''.join(ROT[g[h - 1 - y][x]] for y in range(h)) for x in range(w)]
        out.append(g)
    return out


def stub(width, c):
    """A canal `width` wide running in from the east and ending, both corners of its end cut
    by c cells (0: right angles), and a branch `width` wide leaving it to the south, the land's
    corners at the branch cut by c too."""
    W, H = 14, 10 + width
    g = [['l'] * W for _ in range(H)]
    for y in range(2, 2 + width):
        for x in range(2, W):
            g[y][x] = 'w'
    for y in range(2 + width, H):
        for x in range(7, 7 + width):
            g[y][x] = 'w'
    if c:
        g[2][2], g[1 + width][2] = 'a', 'd'                     # the end's corners, land to the west
        g[2 + width][6], g[2 + width][7 + width] = 'd', 'c'     # the land's corners at the branch
    return [''.join(r) for r in g]


def jog(width):
    """A canal `width` wide running west to east and stepping a cell south half way, both
    banks cut by a cell at the step; turned and mirrored it gives every jog."""
    W, H = 16, 8 + width
    g = [['l'] * W for _ in range(H)]
    for x in range(W):
        top = 3 if x < 8 else 4
        for y in range(top, top + width):
            g[y][x] = 'w'
    g[3][8], g[3 + width][8] = 'b', 'd'
    return [''.join(r) for r in g]


MIRROR = {'a': 'b', 'b': 'a', 'c': 'd', 'd': 'c', 'w': 'w', 'l': 'l'}


def mirrored(g):
    """The shape g flipped east to west."""
    return [''.join(MIRROR[c] for c in reversed(r)) for r in g]


def all_codes():
    """Every code a piece is made for: the right angles in every arrangement, the cut corners
    in the shapes of ring() and stub() (turned every way)."""
    out = {}
    for bits in range(256):
        code = 'w' + ''.join('l' if bits >> i & 1 else 'w' for i in range(8))
        out.setdefault(name_of(code), canon(code))
    shapes = [ring(c, width=w) for c in (1, 2) for w in (2, 3)]
    shapes += [r for w in (2, 3) for r in rotations(stub(w, 1))]
    shapes += [r for w in (2, 3) for m in (jog(w), mirrored(jog(w))) for r in rotations(m)]
    for g in shapes:
        kind = lambda x, y: g[y][x] if 0 <= y < len(g) and 0 <= x < len(g[0]) else 'l'
        for y in range(len(g)):
            for x in range(len(g[0])):
                if g[y][x] != 'l':
                    code = code_at(kind, x, y)
                    out.setdefault(name_of(code), canon(code))
    out.pop('canal_o', None)
    return out


# ---------- pieces over the banks ----------
def paste(g, over, dy=0):
    for y, row in enumerate(over):
        for x, k in enumerate(row):
            if k != '.' and 0 <= y + dy < 16:
                g[y + dy][x] = k
    return g


def bank(sides, seed=0):
    """The piece for a water cell with land on `sides` only (no cut corners)."""
    c = {d: 'w' for d in ORDER}
    for s, d in zip('nesw', ((0, -1), (1, 0), (0, 1), (-1, 0))):
        if s in sides:
            c[d] = 'l'
    return piece('w' + ''.join(c[d] for d in ORDER), seed)


def bank_end(side_bank, side, seed=0):
    """The last cell of a bank where the canal runs out into open water: the coping rounded
    off and the wall ending in a stone in shade, on that side."""
    g = bank(side_bank, seed)
    fx = (lambda x: 15 - x) if side == 'w' else (lambda x: x)
    if side_bank == 'n':
        for y in range(16):
            for x in (14, 15):
                if g[y][fx(x)] == '.':
                    continue
                if (x, y) in ((15, 2), (15, 13), (14, 13), (15, 12)) or (x == 15 and y > 13):
                    g[y][fx(x)] = '.'
                elif x == 15 and 2 < y < 12:
                    g[y][fx(x)] = '2' if y % 4 else '1'
                elif x == 14 and 2 < y < 12 and g[y][fx(x)] in '45':
                    g[y][fx(x)] = '3'
    else:
        for (x, y) in ((15, 13), (15, 14), (14, 13)):
            g[y][fx(x)] = '.'
        g[14][fx(14)] = '4'
    return g


STEP_X = (0, 7, 13, 20, 26, 32)     # the treads of a flight two cells long, west to east
STEP_Y = (3, 5, 7, 9, 11)           # the row of each tread's lip, lower for each step


def steps(half_, seed=0):
    """A flight of steps along a north bank's wall, down to the water from west to east, two
    cells long: five blocks in front of the wall, each lower than the one before; of each the
    tread on top (its lip lit), the riser in front a shade darker, its east end in shade; each
    step throws its shade on the west end of the tread below it, the wall shows dark above the
    lower treads, and the flight throws its shade on the water."""
    g = bank('n', seed)
    off = 0 if half_ == 'l' else 16
    for i in range(5):
        x0, x1, t = STEP_X[i], STEP_X[i + 1], STEP_Y[i]
        for xa in range(x0, x1):
            x = xa - off
            if not 0 <= x < 16:
                continue
            if i:
                for y in range(max(0, t - 2), t):
                    g[y][x] = '2' if y == t - 1 else g[y][x]       # the wall behind, in the step's shade
            for y in range(t, 14):
                k = y - t
                col = '5' if k == 0 else '4' if k < 3 else '3' if y < 12 else '2'   # lip, tread, riser, foot
                if i and xa < x0 + 2 and 0 < k < 3:
                    col = '3'                                     # the shade of the step above
                if i == 4 and k >= 3:
                    col = 'a' if k >= 4 else 'A'                  # the lowest step, awash
                g[y][x] = col
            if xa == x1 - 1 and i < 4:
                for y in range(t + 1, 13):
                    g[y][x] = '2'                                 # the block's east end, in shade
            for y in (14, 15):
                g[y][x] = 'a' if y == 14 or (x + y) % 2 == 0 else g[y][x]   # the flight's shade on the water
    return g


def steps_s(half_, seed=0):
    """A flight of steps along a south bank, down to the water from west to east, two cells
    long: six treads in front of the coping, each lower and wetter, the lower ones sinking
    under the water; their lips lit, the water's shade at their east ends."""
    g = bank('s', seed)
    for i in range(6):
        for xa in range(6 * i, 6 * i + 6):
            x = xa - (0 if half_ == 'l' else 16)
            if not 0 <= x < 16:
                continue
            y0 = 8 + i                                              # its lip, lower for each step
            for y in range(y0, 13):
                k = y - y0
                col = '5' if k == 0 else ('4', '4', '3', '3', '2', '2')[i] if k < 3 else ('3', '3', '2', '2', '1', '1')[i]
                if i >= 4 and k > 0:
                    col = 'a'                                     # awash
                g[y][x] = col
            if xa == 6 * i + 5:
                for y in range(y0, 13):
                    g[y][x] = '2' if g[y][x] != 'a' else 'a'      # its east end, in shade
    return g


def bridge(cell, seed=0):
    """A stone bridge two cells wide carrying an east-west way over a canal two cells wide:
    cell 'nw', 'ne' (the deck) or 'sw', 'se' (the deck's south edge, the arch under it)."""
    side = cell[1]
    g = bank('w' if side == 'w' else 'e', seed)
    south = cell[0] == 's'
    for y in range(16):
        for x in range(16):
            xx = x if side == 'w' else 15 - x                     # from the abutment out
            if not south:
                k = '5' if y == 0 and speck(x, y, 81) > 0.3 else '4' if y == 0 else \
                    '3' if (x % 7 == (3 if (y // 5) % 2 else 6)) or y % 5 == 0 else '4' if speck(x, y, 82) > 0.15 else '5'
            elif y < 8:
                k = '3' if (x % 7 == (3 if y < 4 else 6)) or y == 4 else '4' if speck(x, y, 82) > 0.15 else '5'
            elif y == 8:
                k = '3'
            elif y == 9:
                k = 'm'
            else:
                crown = 10 + max(0, (8 - xx) // 2) if xx >= 4 else 99
                if xx >= 4 and y > crown:
                    k = 'm' if y == crown + 1 else 'a'
                elif xx >= 4 and y == crown:
                    k = '2'
                else:
                    k = '4' if (xx + y) % 5 == 0 else '3' if y < 15 else '2'
            g[y][x] = k
    return g


def bridgev(cell, seed=0):
    """The same for a north-south way over an east-west canal, a cell for each row of water:
    'n', 'm' or 's' (the north bank's row, a middle one, the south bank's) and 'w' or 'e'.
    Across both cells (x 0-31): the canal beside the bridge (x 0-1, 30-31) with the bridge's
    shade on it, more to the east; the deck's sides, dark; a kerb of long lit stones along
    each edge, jointed every 8 rows, the west kerb's shade on the deck beside it; the deck of
    slabs a shade darker than the quay between."""
    row, west = cell[0], cell[1] == 'w'
    g = bank({'n': 'n', 's': 's', 'm': ''}[row], seed)
    dark = {'5': '4', '4': '3', '3': '2', '2': '2', '1': '1'}
    for y in range(16):
        for x in range(16):
            xa = x if west else x + 16
            if xa < 2 or xa > 29:
                if g[y][x] in '.dA':
                    g[y][x] = 'a' if xa > 29 or xa == 1 or (x + y) % 2 == 0 else g[y][x]
                continue
            joint = (y + (3 if xa < 16 else 7)) % 8 == 7
            if xa == 2:
                k = '2'                                           # the deck's west side
            elif xa == 29:
                k = '1'                                           # its east side, in shade
            elif xa in (3, 4, 5):
                k = '3' if joint else '5' if xa < 5 else '4'      # the west kerb, lit
            elif xa == 6:
                k = '2'                                           # its shade on the deck
            elif xa in (25, 26, 27, 28):
                k = '3' if joint else '4' if xa < 27 else '3' if xa == 27 else '2'   # the east kerb
            else:
                k = dark[slab(xa % 16, y, seed + 7 * (xa // 16))]
            g[y][x] = k
    return g


def dock_over(kind, sides, seed=0):
    """The first cell of a jetty of the town's boards (bridges.deck_v, deck_h) leaving a bank."""
    import bridges
    g = bank(sides, seed)
    o = grid(16, 16)
    if kind == 'v':
        bridges.deck_v(o, 4 if not sides else 0, 12 if sides == 's' else 15, 4, 11, seed=2 + seed)
        if not sides:
            for x in range(4, 12):
                o[3][x] = 'm' if 4 < x < 11 else '.'               # the jetty's end, its dark edge
    else:
        bridges.deck_h(o, 0, 15, 2, 11, seed=1 + seed)
    return paste(g, o)


def dock_wide(part, end, seed=0):
    """A jetty two cells wide running east-west, one deck over both cells: part 'n', 's' its
    north and south cell; end 'w' its first cell, leaving a west bank, 'e' its free east end
    (the deck stops short, a dark edge), '' between. Boards 2 cells long north-south, one beam
    and its shadow on the south side only, the piles under the south cell."""
    import bridges
    big = grid(16, 32)
    x1 = 12 if end == 'e' else 15
    bridges.deck_h(big, 0, x1, 0, 27, seed=1 + seed, shadow=False, piles=())
    for x in range(0, x1 + 1):
        for y in (30, 31):
            if (x + y) % 2 == 0 or y == 30:
                big[y][x] = 'a'
    for px in ((2,) if end != 'e' else (2, 10)):
        for y in range(28, 32):
            big[y][px], big[y][px + 1] = 'U', 'u'
        big[31][px - 1] = big[31][px + 2] = 'D'
    if end == 'e':
        for y in range(1, 30):
            big[y][x1 + 1] = 'm' if y < 28 else 'a'
    half = big[:16] if part == 'n' else big[16:]
    return paste(bank('w' if end == 'w' else '', seed), half)


def boat_over(half_, sides, seed=0):
    """objects.boat()'s halves, afloat: on open canal water or tied along a south bank."""
    import objects
    left, right = objects.halves([('base', objects.boat())])
    o = (left if half_ == 'l' else right)[0][1]
    g = bank(sides, seed) if sides else grid(16, 16)
    paste(g, o, dy=1 if sides == 's' else 2)
    if sides == 's' and half_ == 'l':
        for y in range(9, 16):                                    # the painter, down to the bollard
            g[y][6] = 'U' if y % 2 else 'n'
    return g


def ring_px(g, x0, y0):
    """An iron mooring ring, 5x4, hanging from its staple at (x0 + 2, y0)."""
    for dx, dy, k in ((2, 0, 'm'), (1, 1, 'l'), (3, 1, 'm'), (0, 2, 'l'), (4, 2, 'm'), (1, 3, 'm'), (2, 3, 'm'), (3, 3, 'm')):
        g[y0 + dy][x0 + dx] = k
    return g


def ring_n(seed=0, rope=False):
    """A north bank with an iron ring let into its wall; with rope, a boat's line down from it."""
    g = ring_px(bank('n', seed), 5, 5)
    if rope:
        for y in range(9, 16):
            g[y][7] = 'U' if y % 2 else 'n'
    return g


def ring_s(seed=0):
    """A south bank with an iron ring let into its coping."""
    g = bank('s', seed)
    for dx, dy, k in ((1, 0, 'm'), (2, 0, 'm'), (3, 0, 'm'), (0, 1, 'm'), (4, 1, 'l'), (1, 2, 'l'), (2, 2, 'l'), (3, 2, 'm')):
        g[12 + dy][4 + dx] = k
    return g


def boat_ring(part, seed=0):
    """A boat tied alongside a north bank's wall to a ring in it: part 'l', 'r' the bank's
    cells (the ring and its line on the west one, the boat's upper half at the wall's foot),
    'bl', 'br' the cells under them (its lower half, over the south bank of a canal two
    cells wide). The ring stands out of the wall, lit on its top; the line runs down from it
    to the boat's bow."""
    import objects
    left, right = objects.halves([('base', objects.boat())])
    o = (left if part[-1] == 'l' else right)[0][1]                # 16 wide, 12 high
    if part in ('l', 'r'):
        g = bank('n', seed)
        paste(g, o[:6], dy=10)
        if part == 'l':
            for dx, dy, k in ((2, 0, 'K'), (1, 1, '5'), (2, 1, '5'), (3, 1, '4'), (0, 2, 'K'), (4, 2, 'K'),
                              (0, 3, 'K'), (4, 3, 'K'), (1, 4, 'K'), (2, 4, 'K'), (3, 4, 'K'), (1, 2, '4')):
                g[4 + dy][4 + dx] = k                             # the ring, 5x5, its staple at the top
            for x, y in ((7, 8), (8, 9), (9, 10), (10, 11), (11, 12), (12, 13)):
                g[y][x] = 'n'
                if g[y + 1][x] not in 'nU':
                    g[y + 1][x] = 'U'                             # the line, its shade under it
    else:
        g = paste(bank('s', seed), o[6:], dy=0)
    return g


def bollard(rope=False):
    """A squat stone bollard with an iron band, at the top of a quay's paving cell; with rope,
    the boat's line coming in from the north and round it."""
    g = grid(16, 16)
    for y in range(3, 10):
        for x in range(4, 9):
            k = '4' if x == 4 or y == 3 else '2' if x == 8 else '3'
            if y == 5:
                k = 'm' if x > 4 else '2'
            if y == 3 and x in (4, 8):
                k = '.'
            g[y][x] = k
    for x in range(5, 10):
        g[10][x] = 'l' if x % 2 else '.'
    g[10][9] = g[9][9] = 'l'
    if rope:
        for y in range(0, 5):
            g[y][6] = 'n' if y % 2 else 'U'
        g[5][5], g[5][6], g[5][7] = 'n', 'U', 'n'
    return g


EXTRA = [   # (id, draw(seed), frames, note, kind: floor = walkable, object = not)
    ('canal_n_end_e', lambda k: bank_end('n', 'e', k), 2, 'A north bank ending where the canal runs out into open water, east.', 'object'),
    ('canal_n_end_w', lambda k: bank_end('n', 'w', k), 2, 'The same, west.', 'object'),
    ('canal_s_end_e', lambda k: bank_end('s', 'e', k), 2, 'A south bank ending, east.', 'object'),
    ('canal_s_end_w', lambda k: bank_end('s', 'w', k), 2, 'A south bank ending, west.', 'object'),
    ('canal_stairs_n_l', lambda k: steps('l', k), 1, 'Steps down a north bank to the water, west to east: the upper half.', 'object'),
    ('canal_stairs_n_r', lambda k: steps('r', k), 1, 'The lower half, at the water.', 'object'),
    ('canal_stairs_s_l', lambda k: steps_s('l', k), 1, 'Steps down a south bank to the water, west to east: the upper half.', 'object'),
    ('canal_stairs_s_r', lambda k: steps_s('r', k), 1, 'The lower half, at the water.', 'object'),
] + [(f'bridge_canal_h_{c}', (lambda c: lambda k: bridge(c, k))(c), 2,
      'A stone bridge two cells wide carrying an east-west way over a canal two cells wide.', 'floor') for c in ('nw', 'ne', 'sw', 'se')] \
  + [(f'bridge_canal_v_{c}', (lambda c: lambda k: bridgev(c, k))(c), 2,
      'The same for a north-south way over an east-west canal: n, m, s the row, w, e the side.', 'floor')
     for c in ('nw', 'ne', 'mw', 'me', 'sw', 'se')] + [
    ('dock_canal_s', lambda k: dock_over('v', 's', k), 1, 'A jetty leaving a south bank, north over the water.', 'floor'),
    ('dock_canal_n', lambda k: dock_over('v', 'n', k), 1, 'A jetty leaving a north bank, south over its wall.', 'floor'),
    ('dock_canal_w', lambda k: dock_over('h', 'w', k), 1, 'A jetty leaving a west bank, east over the water.', 'floor'),
    ('dock_canal_e', lambda k: dock_over('h', 'e', k), 1, 'A jetty leaving an east bank, west over the water.', 'floor'),
    ('dock_canal_v', lambda k: dock_over('v', '', k), 1, 'The far end of a jetty over open canal water, north of its first cell; it stops short of the far bank.', 'floor'),
    ('dock_canal_wide_wn', (lambda p, e: lambda k: dock_wide(p, e, k))('n', 'w'), 1, 'A jetty two cells wide, east-west: its north cell, leaving a west bank.', 'floor'),
    ('dock_canal_wide_ws', (lambda p, e: lambda k: dock_wide(p, e, k))('s', 'w'), 1, 'A jetty two cells wide, east-west: its south cell, leaving a west bank.', 'floor'),
    ('dock_canal_wide_n', (lambda p, e: lambda k: dock_wide(p, e, k))('n', ''), 1, 'A jetty two cells wide, east-west: its north cell.', 'floor'),
    ('dock_canal_wide_s', (lambda p, e: lambda k: dock_wide(p, e, k))('s', ''), 1, 'A jetty two cells wide, east-west: its south cell.', 'floor'),
    ('dock_canal_wide_en', (lambda p, e: lambda k: dock_wide(p, e, k))('n', 'e'), 1, 'A jetty two cells wide, east-west: its north cell at its free east end.', 'floor'),
    ('dock_canal_wide_es', (lambda p, e: lambda k: dock_wide(p, e, k))('s', 'e'), 1, 'A jetty two cells wide, east-west: its south cell at its free east end.', 'floor'),
    ('boat_canal_l', lambda k: boat_over('l', '', k), 1, 'A rowing boat afloat on a canal: its west half.', 'object'),
    ('boat_canal_r', lambda k: boat_over('r', '', k), 1, 'Its east half.', 'object'),
    ('boat_moored_l', lambda k: boat_over('l', 's', k), 1, 'The boat tied along a south bank: its west half, the line to the bollard.', 'object'),
    ('boat_moored_r', lambda k: boat_over('r', 's', k), 1, 'Its east half.', 'object'),
    ('canal_n_ring', lambda k: ring_n(k), 1, 'A north bank with an iron mooring ring in its wall.', 'object'),
    ('canal_s_ring', lambda k: ring_s(k), 1, 'A south bank with an iron mooring ring in its coping.', 'object'),
    ('boat_moored_ring_l', lambda k: boat_ring('l', k), 1, 'A boat tied to a ring in a north bank: the bank, the ring, the upper half of its west end.', 'object'),
    ('boat_moored_ring_r', lambda k: boat_ring('r', k), 1, 'Its east end, upper half.', 'object'),
    ('boat_moored_ring_bl', lambda k: boat_ring('bl', k), 1, 'Its lower half, west, over the south bank of a canal two cells wide.', 'object'),
    ('boat_moored_ring_br', lambda k: boat_ring('br', k), 1, 'Its lower half, east.', 'object'),
]
LAND_EXTRA = [
    ('canal_quay', lambda k: quay(k), 'The paving of a canal bank, B slabs, a strip one cell wide (ground, walkable).'),
] + [(f'canal_quay_{h}', (lambda h: lambda k: quay_half(h, k))(h),
      f'The quay on the {n} half of the cell, its outer edge cut at 45 degrees (floor, over grass, path, cobble or sand).')
     for h, n in (('a', 'north-west'), ('b', 'north-east'), ('c', 'south-east'), ('d', 'south-west'))] + [
    ('canal_bollard', lambda k: bollard(), 'A stone bollard on a quay.'),
    ('canal_bollard_rope', lambda k: bollard(True), "The bollard with a boat's line tied to it, from the north."),
]


def sprites():
    """Every piece, as one whole file for art.py."""
    blocks = []
    for n, code in sorted(all_codes().items()):
        frames = [(f, piece(code, k)) for k, f in enumerate(('base', 'v1', 'v2'))]
        blocks.append(sprite_text(n, 16, 16, frames, 'A stone bank of a canal (tools/art/canals.py).'))
    for n, draw, nf, note, _ in EXTRA:
        blocks.append(sprite_text(n, 16, 16, [(f, draw(k)) for k, f in enumerate(('base', 'v1', 'v2')[:nf])], note))
    for n, draw, note in LAND_EXTRA:
        nf = 3 if n.startswith('canal_quay') else 1
        blocks.append(sprite_text(n, 16, 16, [(f, draw(k)) for k, f in enumerate(('base', 'v1', 'v2')[:nf])], note))
    head = '# The stone banks of the canals of Reedholm and their pieces, drawn by tools/art/canals.py.\n\n'
    return [(OUT, head + '\n'.join(b.rstrip('\n') + '\n' for b in blocks))]


QUAY_GROUNDS = ('grass', 'path', 'cobble', 'sand')     # what the other half of a canal_quay_<h>_<ground> shows


def tile(id_, sprite, walk, glyph, color, layer, **more):
    lines = ['[[tile]]', f'id = "{id_}"', f'sprite = "{sprite}"', f'walk = {"true" if walk else "false"}',
             'encounter = 0', f'glyph = "{glyph}"', f'color = "{color}"', f'layer = "{layer}"']
    lines += [f'{k} = "{v}"' if isinstance(v, str) else f'{k} = {"true" if v is True else "false" if v is False else v}'
              for k, v in more.items()]
    return '\n'.join(lines) + '\n'


def tiles_toml():
    """The kit's entries for data/tiles.toml, one block."""
    out = ['# The canals of Reedholm (tools/art/canals.py, python3 tools/art/canals.py tiles prints this block).',
           '# canal_water: the canal, one water with the lake (terrain) but no blend, so no foam at the stone.',
           '# canal_quay: the B slabs of the quay along every bank, built ground like cobble (terrain stone_quay).',
           '# canal_quay_<half>_<ground>: the quay on half a cell over that ground, its outer edge cut as the',
           '# bank is; quay_cuts() in canals.py says where. The banks and the pieces over the water lie on',
           '# canal_water; bridges and jetties are walked on, the steps down to the water are not.', '']
    out.append(tile('canal_water', 'water', False, '~', 'water-2', 'ground', water=True, terrain='water', priority=0, blend=False))
    for n in sorted(all_codes()):
        out.append(tile(n, n, False, '~', 'stone-3', 'object', shadow=False, ground='canal_water'))
    for n, _, _, _, kind in EXTRA:
        walk = kind == 'floor'
        out.append(tile(n, n, walk, '=' if walk else '~', 'stone-3', 'floor' if walk else 'object',
                        shadow=False, ground='canal_water'))
    out.append(tile('canal_quay', 'canal_quay', True, ':', 'stone-3', 'ground', terrain='stone_quay', blend=False))
    for h in 'abcd':
        for g in QUAY_GROUNDS:
            out.append(tile(f'canal_quay_{h}_{g}', f'canal_quay_{h}', True, ':', 'stone-3', 'floor', ground=g))
    for n in ('canal_bollard', 'canal_bollard_rope'):
        out.append(tile(n, n, False, 'i', 'stone-2', 'object', ground='canal_quay'))
    return '\n'.join(out)


if __name__ == '__main__':
    if sys.argv[1:] == ['tiles']:
        print(tiles_toml(), end='')
    else:
        print(__doc__)
