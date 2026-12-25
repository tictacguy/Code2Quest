"""Where the scarp pieces go, from a grid of heights, and the rules a map on levels must keep.
The pieces are the ones in the header of scarps.py; this is the one place where they are placed,
so a map script calls it instead of writing the rules again.

    from levels import place
    ids = place(heights, skin=lambda x, y: 'rock' if x >= 40 else 'earth')

heights   rows of digits (strings or lists of ints), 0 for the ground and the sea, 1-9 for
          levels stacked on it. Outside the map a height is the one of the cell on its border.
skin      skin(x, y) -> 'earth', 'rock' or 'stone' (a paved level), for the level whose cell is
          (x, y). A face takes the skin of the level above it.
ground    optional rows of the ground's ids ('grass', 'sand', 'water', 'path', ...) for the
          shades: scarp_shade under a face on grass, scarp_shade_sand on sand, scarp_surf on
          water, nothing on a path or anything else. Grass everywhere if left out.
stairs    {(x, y): 'stairs' | 'stairs_l' | 'stairs_r'} on a face.
water     optional rows of True where a cell is water (the sea, a lake, a pond, a river, or an
          object standing in one; a dock or a bridge is not), see wet_tile(). Only for check.
check     refuse (LevelsError) heights that break a rule no piece can draw well: a level one
          cell wide or deep (it has a side or a face on one side only), a stair of steps 1 cell
          long, a tooth of 1 cell, two levels that touch, a checkerboard, a terrace with fewer
          than 2 free cells, with water a corner of a level touching water, even diagonally
          (rules 1-5, 9 and 10 of problems()). check_map() places with check=False
          and reports them as problems.

Returns {(x, y): id} for every cell that takes a scarp piece, a shade or surf; every other cell
keeps its ground. The edges run on the sides of the cells and turn at right angles:

  a face      a cell whose neighbour above is higher. In order: stairs where the map has them;
              s_in_w if the cell to the west is as high as the level above (the face meets that
              level's side), s_w if the cell above to the west is lower (the face's west end),
              s_in_e and s_e the same to the east; else s. A face one cell wide that meets a side
              to the west and ends to the east is s_in_w_e, the other way round s_in_e_w.
              Where the level above drops two or more (not on stone), the face is two rows high: under it s_low, s_low_w, s_low_e,
              s_low_in_w or s_low_in_e, as the face's own piece, and the shade under that. An end (s_w, s_e) shows the ground
              under its rounded corners: s_w_sand, s_w_water (and _e) where the cell it ends beside
              (west of s_w, east of s_e) is sand or water, else the plain piece, on grass.
  a level     a cell higher than 0 that is not a face, unless its skin is stone (a paved level has
              only its wall). With n, w, e for the neighbour that way being lower: nw, ne, n;
              in_sw if w and the cell above to the west is not lower, else w; in_se or e the same
              to the east; then in_nw, in_ne if only the cell above to that side is lower.
  shades      under a face that is not stairs, where the cell is free: scarp_shade on grass,
              scarp_shade_sand on sand, scarp_surf on water. The shade east of a side is drawn by
              the engine: scarp_shade_e in an old map changes nothing and check_map() skips it.
              A cell with an object on it (a house, a hedge, flowers) or in a wood (canopy) is not free: no shade there.

A map built on levels keeps its heights beside it, in data/maps/<id>.levels:

    # comments start with #
    0000000000          the heights, one digit a cell
    0011111100
    0011222100

    ..........          optional, after one empty line: the skin, the same size,
    ..rrrr....          . earth, r rock, s stone (paved); all earth if left out
    ..........

`art.py check` places the pieces again from it and fails if the map differs, so the map and its
heights never drift apart, and fails on the rules no piece can draw (problems()). convert()
turns a file of the old format (one grid: digits earth, A-I earth with tall faces, a-i rock)
into this one. Run this file to check the rules on small islands.
Standard library only."""
import os
import tomllib

SKINS = {'.': 'earth', 'r': 'rock', 's': 'stone'}
LONG = 7          # a straight edge fails from 7 cells on: "longer than 6"


END_GROUND = {'sand': '_sand', 'water': '_water'}    # s_w, s_e on sand or water: their variants


def place(heights, skin, ground=None, stairs=None, check=True, water=None):
    hts = [[int(c) for c in row] for row in heights]
    H, W = len(hts), len(hts[0])
    stairs = stairs or {}
    if check:
        paved = lambda x, y: skin(x, y) == 'stone'
        natural = lambda a, b, c1, c2: not (paved(*c1) or paved(*c2))
        low = lambda x, y, c: hts[min(max(y, 0), H - 1)][min(max(x, 0), W - 1)] < c
        bad = ([((x, y), 'a level one cell wide or deep') for y in range(H) for x in range(W)    # rule 1
                if hts[y][x] > 0 and ((low(x, y - 1, hts[y][x]) and low(x, y + 1, hts[y][x]))
                                      or (low(x - 1, y, hts[y][x]) and low(x + 1, y, hts[y][x])))]
               + [(c, 'a stair of steps of 1 cell') for c, *_ in stair_runs(hts, natural)]
               + [(c, 'a tooth of 1 cell') for c, *_ in teeth(hts, paved)]
               + [(c, 'two levels touching') for c in contacts(hts, paved, ground)]
               + [(c, 'a checkerboard') for c, *_ in checkers(hts)]
               + [(c, 'a terrace too shallow') for c in shallow_terraces(hts, paved, ground)]
               + [(c, 'a corner of a level touching water')
                  for c in (level_water(hts, lambda x, y: water[y][x], paved, ground) if water else [])])
        if bad:
            raise LevelsError('the heights break the rules of the levels: ' + '; '.join(
                f'({x}, {y}) {what}' for (x, y), what in bad[:8]) + (' ...' if len(bad) > 8 else ''))

    def h(x, y):
        return hts[min(max(y, 0), H - 1)][min(max(x, 0), W - 1)]

    def base(x, y):
        return ground[y][x] if ground else 'grass'

    out, faces = {}, []
    for y in range(H):
        for x in range(W):
            c = h(x, y)
            if y > 0 and h(x, y - 1) > c:                              # the face under a level
                lv, sk = h(x, y - 1), f'scarp_{skin(x, y - 1)}_'
                if (x, y) in stairs:
                    out[(x, y)] = sk + stairs[(x, y)]
                    continue
                w_in, e_in = h(x - 1, y) >= lv, h(x + 1, y) >= lv
                w_end, e_end = h(x - 1, y - 1) < lv, h(x + 1, y - 1) < lv
                p = 's_in_w_e' if w_in and e_end and not e_in else 's_in_e_w' if e_in and w_end and not w_in else \
                    's_in_w' if w_in else 's_w' if w_end else 's_in_e' if e_in else 's_e' if e_end else 's'
                if p in ('s_w', 's_e'):                               # an end shows the ground beside it,
                    nx = x - 1 if p == 's_w' else x + 1               # on the side it ends on
                    near = base(nx, y) if 0 <= nx < W else base(x, y + 1) if y + 1 < H else 'grass'
                    p += END_GROUND.get(near, '')
                out[(x, y)] = sk + p
                faces.append((x, y))
                continue
            if c == 0 or skin(x, y) == 'stone':
                continue
            n, w, e = h(x, y - 1) < c, h(x - 1, y) < c, h(x + 1, y) < c
            p = 'nw' if n and w else 'ne' if n and e else 'n' if n else \
                ('in_sw' if h(x - 1, y - 1) >= c else 'w') if w else \
                ('in_se' if h(x + 1, y - 1) >= c else 'e') if e else \
                'in_nw' if h(x - 1, y - 1) < c else 'in_ne' if h(x + 1, y - 1) < c else None
            if p:
                out[(x, y)] = f'scarp_{skin(x, y)}_{p}'
    for i, (x, y) in enumerate(faces):                                # a drop of two or more: two rows
        sk_ = skin(x, y - 1)
        if sk_ == 'stone' or h(x, y - 1) - h(x, y) < 2 or y + 1 >= H or h(x, y + 1) != h(x, y) \
                or (x, y + 1) in out:
            continue
        p = out[(x, y)].split('_', 2)[2].replace('_sand', '').replace('_water', '')
        q = 's_low' + {'s_in_w_e': 's_e', 's_in_e_w': 's_w'}.get(p, p)[1:]
        if q in ('s_low_w', 's_low_e'):
            nx = x - 1 if q == 's_low_w' else x + 1
            q += END_GROUND.get(base(nx, y + 1) if 0 <= nx < W else 'grass', '')
        out[(x, y + 1)] = f'scarp_{sk_}_{q}'
        faces[i] = (x, y + 1)
    for (x, y) in faces:                                              # the shade a face casts
        if y + 1 < H and (x, y + 1) not in out:
            t = {'grass': 'scarp_shade', 'sand': 'scarp_shade_sand', 'water': 'scarp_surf'}.get(base(x, y + 1))
            if t:
                out[(x, y + 1)] = t
    return out


# ---- the edges, as lines on the sides of the cells -----------------------------------------

def edge_lines(g, natural):
    """Every edge between two classes of g (a grid of values) as lines of unit steps along the
    sides of the cells, the first class of the pair on the left: [(pair, [(dir, node)], closed)].
    natural(a, b, c1, c2) says which edges count. Open lines are walked from their ends; where
    two cells touch only at a corner the line turns left. The same walk as the terrain gate."""
    H, W = len(g), len(g[0])
    segs = {}

    def add(p, node, step):
        segs.setdefault(p, {}).setdefault(node, []).append(step)

    for y in range(1, H):                                             # (x, y-1) above, (x, y) below
        for x in range(W):
            a, b = g[y - 1][x], g[y][x]
            if a != b and natural(a, b, (x, y - 1), (x, y)):
                p = tuple(sorted((a, b), key=str))
                if a == p[0]:
                    add(p, (x, y), ((1, 0), (x + 1, y)))
                else:
                    add(p, (x + 1, y), ((-1, 0), (x, y)))
    for y in range(H):                                                # (x-1, y) left, (x, y) right
        for x in range(1, W):
            a, b = g[y][x - 1], g[y][x]
            if a != b and natural(a, b, (x - 1, y), (x, y)):
                p = tuple(sorted((a, b), key=str))
                if b == p[0]:
                    add(p, (x, y), ((0, 1), (x, y + 1)))
                else:
                    add(p, (x, y + 1), ((0, -1), (x, y)))
    out = []
    for p, nodes in segs.items():
        def walk(start):
            path, node, d0 = [], start, None
            while nodes.get(node):
                opts = nodes[node]
                if d0 is not None and len(opts) > 1:
                    opts.sort(key=lambda o: -(d0[0] * o[0][1] - d0[1] * o[0][0]))
                d, to = opts.pop(0)
                path.append((d, node))
                node, d0 = to, d
            return path, node == start
        while True:                                                   # open lines first, from their ends
            indeg = {}
            for n in nodes.values():
                for _, to in n:
                    indeg[to] = indeg.get(to, 0) + 1
            s = next((n for n in nodes if len(nodes[n]) > indeg.get(n, 0)), None)
            if s is None:
                break
            out.append((p, walk(s)[0], False))
        for s in list(nodes):
            while nodes.get(s):
                path, closed = walk(s)
                out.append((p, path, closed))
    return out


def runs(path, closed):
    """A line as its straight runs [dir, length, first node], a closed line's first and last
    run joined when they go the same way."""
    r = []
    for d, node in path:
        if r and r[-1][0] == d:
            r[-1][1] += 1
        else:
            r.append([d, 1, node])
    if closed and len(r) > 1 and r[0][0] == r[-1][0]:
        r[0][1] += r[-1][1]
        r[0][2] = r[-1][2]
        r.pop()
    return r


def turn(d1, d2):
    return d1[0] * d2[1] - d1[1] * d2[0]


def one_steps(r, closed):
    """For each run, whether it is a step: 1 cell long, with its two turns opposite ways. A run
    at an end of an open line has one turn only and is not."""
    n = len(r)
    return [r[i][1] == 1 and (closed or 0 < i < n - 1)
            and turn(r[i - 1][0], r[i][0]) * turn(r[i][0], r[(i + 1) % n][0]) < 0 for i in range(n)]


STAIR = 3        # a stair counts from 3 steps of 1 in a row (gate v7-o, rule (A))


def stair_runs(g, natural):
    """Stairs: three or more steps of 1 cell in a row (a run of 1 between turns opposite ways),
    which at 90 degrees read as a diagonal; a lone step between longer runs is a shift, and two
    in a row (E>=2 S1 E1 S>=2, the way a turn goes round without a square corner) are a short
    diagonal: both fine. [((x, y) where the stair starts, steps, pair)]."""
    found = []
    for p, path, closed in edge_lines(g, natural):
        r = runs(path, closed)
        n = len(r)
        flags = one_steps(r, closed)
        if closed and n and all(flags):
            if n >= STAIR:
                found.append((r[0][2], n, p))
            continue
        i0 = next(i for i in range(n) if not flags[i]) if closed else 0
        k = 0
        while k < n:
            if flags[(i0 + k) % n]:
                j = k
                while j < n and flags[(i0 + j) % n]:
                    j += 1
                if j - k >= STAIR:
                    found.append((r[(i0 + k) % n][2], j - k, p))
                k = j
            else:
                k += 1
    return sorted(found, key=lambda f: (f[0][1], f[0][0]))


def teeth(g, paved):
    """Teeth of 1 cell: a cell with 3 or 4 of its neighbours that are in the map at one height,
    not its own. That is a bump or a notch on an edge, a level of one cell, a hole of one cell,
    the tip of a tongue 1 cell wide. Skipped where the cell, or one of those neighbours, is
    paved(x, y). [((x, y), its height, the neighbours' height)]."""
    H, W = len(g), len(g[0])
    found = []
    for y in range(H):
        for x in range(W):
            v = g[y][x]
            nb = [(x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)) if 0 <= x + dx < W and 0 <= y + dy < H]
            for w in {g[q][p] for p, q in nb} - {v}:
                same = [(p, q) for p, q in nb if g[q][p] == w]
                if len(same) >= 3 and not paved(x, y) and not any(paved(p, q) for p, q in same):
                    found.append(((x, y), v, w))
    return found


def straights(g, natural):
    """Straight edges of LONG cells or more between the same two classes: [((x, y), length,
    'row' or 'column')], the first cell of the run."""
    H, W = len(g), len(g[0])
    found = []
    for y in range(H - 1):                                            # between rows y and y+1
        x = 0
        while x < W:
            k = (g[y][x], g[y + 1][x])
            if k[0] == k[1] or not natural(*k, (x, y), (x, y + 1)):
                x += 1
                continue
            x0 = x
            while x < W and (g[y][x], g[y + 1][x]) == k and natural(*k, (x, y), (x, y + 1)):
                x += 1
            if x - x0 >= LONG:
                found.append(((x0, y), x - x0, 'row'))
    for x in range(W - 1):                                            # between columns x and x+1
        y = 0
        while y < H:
            k = (g[y][x], g[y][x + 1])
            if k[0] == k[1] or not natural(*k, (x, y), (x + 1, y)):
                y += 1
                continue
            y0 = y
            while y < H and (g[y][x], g[y][x + 1]) == k and natural(*k, (x, y), (x + 1, y)):
                y += 1
            if y - y0 >= LONG:
                found.append(((x, y0), y - y0, 'column'))
    return found


# ---- the rules --------------------------------------------------------------------------------

QUARTERS = {'all': ((0, 0), (1, 0), (0, 1), (1, 1)), 'top': ((0, 0), (1, 0)), 'left': ((0, 0), (0, 1)),
            'right': ((1, 0), (1, 1)), 'tl': ((0, 0),), 'tr': ((1, 0),), 'bl': ((0, 1),), 'br': ((1, 1),)}


def footprint(g, stone=None, ground=None, pieces=None):
    """{(qx, qy): {levels}}: the quarters of cell (2x2 a cell) that the pieces of each level
    cover. A piece belongs to the level it drops from: a face the whole cell under the drop, and
    the cell under that too where place() gives it a second row (a drop of two or more, not
    from a paved level, onto a cell as low as the face's own that has no edge piece of its
    own); the shade under every face (straight, an end or an inner one) the top half of the
    cell after the face's last row, or all of it on water (scarp_surf), where that cell is no
    face, has no edge piece of its own and its ground is grass, sand, water or not known; the
    edge piece place() picks for a level's cell (none on a paved one): a north edge the top
    half of the cell, a west or east side the column on that side, an inner corner one quarter;
    after an e, ne or in_se piece its shade, the west column of the cell east of it, where that
    cell is not taken by another piece or shade and its ground is grass, sand or not known.
    stone(x, y) says where the skin is stone; ground, rows like place()'s (ground_of()), what
    is under each cell ('grass', 'sand', 'water', anything else for no shade, None for not
    known), not known everywhere if left out. With pieces a list, each piece goes in it too as
    (x, y, level, part): 'face' for a face and its second row, 'shade' for the shade under it, 'top' for a
    north edge, 'left' and 'right' for the sides and the shade east of a side, 'tl' and 'tr' for
    the inner corners. Rule (ii) of the terrain gate v7-k."""
    H, W = len(g), len(g[0])
    stone = stone or (lambda x, y: False)

    def h(x, y):
        return g[min(max(y, 0), H - 1)][min(max(x, 0), W - 1)]

    def face(x, y):
        return y > 0 and h(x, y - 1) > h(x, y)

    F, taken, east = {}, set(), []              # taken: the cells place() fills; east: sides with a shade

    def put(x, y, lv, part, kind=None):
        if 0 <= x < W and 0 <= y < H:
            if pieces is not None:
                pieces.append((x, y, lv, kind or part))
            for i, j in QUARTERS[part]:
                F.setdefault((2 * x + i, 2 * y + j), set()).add(lv)

    def edge(x, y):                             # the cell has an edge piece of its own, as in place()
        c = h(x, y)
        if face(x, y) or c == 0 or stone(x, y):
            return False
        return h(x, y - 1) < c or h(x - 1, y) < c or h(x + 1, y) < c or h(x - 1, y - 1) < c or h(x + 1, y - 1) < c

    for y in range(H):
        for x in range(W):
            c = h(x, y)
            if face(x, y):
                a = h(x, y - 1)
                tall = a - c >= 2
                put(x, y, a, 'all', 'face')
                taken.add((x, y))
                two = tall and not stone(x, y - 1) and y + 1 < H and h(x, y + 1) == c and not edge(x, y + 1)
                foot = y + 1 if two else y
                if foot != y:
                    put(x, foot, a, 'all', 'face')
                    taken.add((x, foot))
                fy = foot + 1                                         # the shade, as place() casts it
                if fy < H and not face(x, fy) and not edge(x, fy):
                    under = ground[fy][x] if ground else None
                    if under in (None, 'grass', 'sand', 'water'):
                        put(x, fy, a, 'all' if under == 'water' else 'top', 'shade')
                        taken.add((x, fy))
                continue
            if c == 0 or stone(x, y):                                 # a paved level has no edge
                continue
            n, w, e = h(x, y - 1) < c, h(x - 1, y) < c, h(x + 1, y) < c
            p = 'nw' if n and w else 'ne' if n and e else 'n' if n else \
                ('in_sw' if h(x - 1, y - 1) >= c else 'w') if w else \
                ('in_se' if h(x + 1, y - 1) >= c else 'e') if e else \
                'in_nw' if h(x - 1, y - 1) < c else 'in_ne' if h(x + 1, y - 1) < c else None
            if p is None:                                             # no piece: the cell stays grass
                continue
            taken.add((x, y))
            if n:
                put(x, y, c, 'top')
            if w:
                put(x, y, c, 'left')
            if e:
                put(x, y, c, 'right')
            if p == 'in_nw':
                put(x, y, c, 'tl')
            if p == 'in_ne':
                put(x, y, c, 'tr')
            if p in ('e', 'in_se', 'ne'):
                east.append((x, y, c))
    for x, y, c in east:                                              # the shade east of a side
        if x + 1 < W and (x + 1, y) not in taken and (ground[y][x + 1] if ground else None) in (None, 'grass', 'sand'):
            put(x + 1, y, c, 'left')
            taken.add((x + 1, y))
    return F


def contacts(g, stone=None, ground=None):
    """Two levels that touch: the cells with a quarter of footprint() that two levels share, or
    that has a quarter of another level among its 8 neighbours, even only at a corner. Between
    the pieces of two levels there must be grass. [(x, y)], sorted by row."""
    F = footprint(g, stone, ground)
    bad = set()
    for (qx, qy), L in F.items():
        if len(L) > 1 or any(F.get((qx + dx, qy + dy), L) != L for dx in (-1, 0, 1) for dy in (-1, 0, 1)):
            bad.add((qx // 2, qy // 2))
    return sorted(bad, key=lambda c: (c[1], c[0]))


TERRACE = 2      # a terrace needs 2 free cells between two faces


def shallow_terraces(g, stone=None, ground=None):
    """Terraces too shallow: a run of cells of one level L, in a column or a row, with a higher
    level at one end and a lower one at the other (not a ridge or a ditch, not a run that
    reaches the map's edge), with fewer than TERRACE cells free. A cell is free where no piece
    of footprint() narrows it that way: in a column a face, its second row, the shade under it
    or a north edge; in a row a west or east side or the shade east of a side; an inner corner
    both ways. The higher level can be on any side. [(x, y)] of each cell of those runs,
    sorted by row; rule (iii) of the terrain gate v7-l."""
    H, W = len(g), len(g[0])
    pieces = []
    footprint(g, stone, ground, pieces)
    rows = {(x, y) for x, y, _, part in pieces if part in ('face', 'shade', 'top', 'tl', 'tr')}
    cols = {(x, y) for x, y, _, part in pieces if part in ('left', 'right', 'tl', 'tr')}
    bad = set()
    for vertical in (True, False):
        for a in range(W if vertical else H):
            line = [(a, b) if vertical else (b, a) for b in range(H if vertical else W)]
            v = [g[y][x] for x, y in line]
            b = 0
            while b < len(line):
                b0 = b
                while b < len(line) and v[b] == v[b0]:
                    b += 1
                if b0 == 0 or b == len(line) or not (v[b0 - 1] > v[b0] > v[b] or v[b0 - 1] < v[b0] < v[b]):
                    continue
                cells = line[b0:b]
                covered = rows if vertical else cols
                if sum(1 for p in cells if p not in covered) < TERRACE:
                    bad.update(cells)
    return sorted(bad, key=lambda c: (c[1], c[0]))


WATER = ('water', 'pond', 'river', 'river_mouth')    # the sea, lakes, ponds and rivers


def wet_tile(tile, info):
    """Whether a cell holding `tile` is water for level_water(): a ground tile that is, or whose
    terrain is, one of WATER, or an object or a structure standing on one (its ground). Docks
    and bridges (layer floor) are not. info is the tile's entry in data/tiles.toml ({} if none)."""
    layer = info.get('layer', 'ground')
    if layer == 'ground':
        return tile in WATER or info.get('terrain') in WATER
    return layer in ('object', 'structure') and info.get('ground') in WATER


def level_water(g, wet, stone=None, ground=None):
    """Corners of a level that touch water, even only diagonally. The shape of the levels is their
    cells (height above 0) and the cells of the faces place() draws, the second row of a tall face
    too (not the shade); a corner is a cell of the shape with its horizontal and its vertical
    neighbour on one diagonal side both outside it, and it fails where one of the three cells
    outside around it (those two and the diagonal) is water: wet(x, y), see wet_tile(). A
    straight side passes. stone and ground as for footprint(). [(x, y)], sorted by row; rule
    (iv) of the terrain gate v7-m."""
    H, W = len(g), len(g[0])
    pieces = []
    footprint(g, stone, ground, pieces)
    shape = {(x, y) for y in range(H) for x in range(W) if g[y][x] > 0}
    shape |= {(x, y) for x, y, _, part in pieces if part == 'face'}
    bad = set()
    for x, y in shape:
        for dx in (-1, 1):
            for dy in (-1, 1):
                if (x + dx, y) in shape or (x, y + dy) in shape:
                    continue
                if any(0 <= cx < W and 0 <= cy < H and (cx, cy) not in shape and wet(cx, cy)
                       for cx, cy in ((x + dx, y), (x, y + dy), (x + dx, y + dy))):
                    bad.add((x, y))
    return sorted(bad, key=lambda c: (c[1], c[0]))


def checkers(g):
    """Checkerboards: a corner where the four cells around it have their two diagonals at one
    height each, and the two heights differ (a 1 and a 0 too). [((x, y), a, b)], with (x, y)
    the cell north-west of the corner, a its height and b the other diagonal's."""
    return [((x, y), g[y][x], g[y][x + 1]) for y in range(len(g) - 1) for x in range(len(g[0]) - 1)
            if g[y][x] == g[y + 1][x + 1] and g[y][x + 1] == g[y + 1][x] and g[y][x] != g[y][x + 1]]


def problems(heights, skin=None, stairs=None, built=None, ground=None, water=None):
    """The cells that break the rules, as [(x, y, what)]:
      1. a level one cell wide or one row deep;
      2. a stair of three or more steps 1 cell long on a level's edge (see stair_runs());
      3. a tooth or a notch of 1 cell: a cell with 3 of its 4 neighbours at one other height
         (see teeth());
      4. the pieces of two levels that touch, at a side or only at a corner (see contacts()):
         between two edges there must be grass;
      5. a checkerboard: two diagonals of a corner at two heights (see checkers());
      6. a paved (stone) level that drops to the north, the east or the west: it has only its
         wall, on the south;
      7. stairs_l with no stairs_r east of it (or the other way round), stairs not on a face;
      8. a straight edge longer than 6 cells;
      9. a terrace with fewer than 2 free cells between two faces (see shallow_terraces());
     10. a corner of a level that touches water, even only diagonally (see level_water()).
    A cell is paved where its skin is stone or built(x, y) (a map's tile with stone in its id).
    Edges where either cell is paved are built, not natural: they are not checked for 2 and 8,
    and 3 skips a paved cell. 2-5 look at the heights (4 also at the ground under a face's
    shade, rows like place()'s, None where not known; not known everywhere if left out) and
    have no exceptions: they are the rules of the terrain gate v7, written the same. 9 looks at
    the heights and at the same pieces as 4 (gate v7-l). 10 looks at the same pieces and at water,
    rows of True where a cell is water (see wet_tile()); with no water it finds nothing (gate v7-m)."""
    hts = [[int(c) for c in row] for row in heights]
    H, W = len(hts), len(hts[0])
    skin = skin or (lambda x, y: 'earth')
    stairs = stairs or {}
    built = built or (lambda x, y: False)

    def h(x, y):
        return hts[min(max(y, 0), H - 1)][min(max(x, 0), W - 1)]

    def paved(x, y):
        return skin(x, y) == 'stone' or built(x, y)

    def natural(a, b, c1, c2):
        return not (paved(*c1) or paved(*c2))

    out = []
    for y in range(H):
        for x in range(W):
            c = h(x, y)
            face = y > 0 and h(x, y - 1) > c
            if c > 0 and ((h(x, y - 1) < c and h(x, y + 1) < c) or (h(x - 1, y) < c and h(x + 1, y) < c)):
                out.append((x, y, 'a level one cell wide or deep'))
            if c > 0 and not face and skin(x, y) == 'stone' and (h(x, y - 1) < c or h(x - 1, y) < c or h(x + 1, y) < c):
                out.append((x, y, 'a paved level that drops to the north, east or west'))
    for (x, y), t in sorted(stairs.items(), key=lambda s: (s[0][1], s[0][0])):
        if not (y > 0 and h(x, y - 1) > h(x, y)):
            out.append((x, y, f'{t} not on a face'))
        elif t == 'stairs_l' and stairs.get((x + 1, y)) != 'stairs_r':
            out.append((x, y, 'stairs_l with no stairs_r east of it'))
        elif t == 'stairs_r' and stairs.get((x - 1, y)) != 'stairs_l':
            out.append((x, y, 'stairs_r with no stairs_l west of it'))
    for (x, y), n, p in stair_runs(hts, natural):
        out.append((x, y, f'a stair of {n} steps of 1 cell between levels {p[0]} and {p[1]}'))
    for (x, y), v, w in teeth(hts, paved):
        out.append((x, y, f'a tooth or a notch of 1 cell, level {v} with {w} on three sides'))
    for x, y in contacts(hts, lambda x, y: skin(x, y) == 'stone', ground):
        out.append((x, y, 'a level touching another: no grass between their pieces'))
    for (x, y), a, b in checkers(hts):
        out.append((x, y, f'a checkerboard of levels {a} and {b} at the corner south-east of the cell'))
    for (x, y), n, way in straights(hts, natural):
        out.append((x, y, f'a straight edge of {n} cells along a {way}'))
    for x, y in shallow_terraces(hts, lambda x, y: skin(x, y) == 'stone', ground):
        out.append((x, y, f'a terrace with fewer than {TERRACE} free cells between two faces'))
    if water:
        for x, y in level_water(hts, lambda x, y: water[y][x], lambda x, y: skin(x, y) == 'stone', ground):
            out.append((x, y, 'a corner of a level touching water'))
    return out


# ---- the .levels file -------------------------------------------------------------------------

class LevelsError(ValueError):
    pass


def parse_levels(text):
    """(heights, skin) from the text of a .levels file (see the header). Anything else, the old
    format with its letters included, raises LevelsError: nothing is guessed."""
    blocks, cur = [], []
    for line in text.split('\n'):
        if line.startswith('#'):
            continue
        if line.strip():
            cur.append(line.rstrip('\r'))
        elif cur:
            blocks.append(cur)
            cur = []
    if cur:
        blocks.append(cur)
    if not blocks or len(blocks) > 2:
        raise LevelsError(f'{len(blocks)} grids: the heights, then optionally the skin')
    hts = blocks[0]
    if len({len(r) for r in hts}) != 1:
        raise LevelsError('the heights are not a rectangle')
    if not all(c.isdigit() for r in hts for c in r):
        bad = sorted({c for r in hts for c in r if not c.isdigit()})
        old = ' (the old format: convert it with levels.convert)' if all(c in 'ABCDEFGHIabcdefghi' for c in bad) else ''
        raise LevelsError(f'the heights have {"".join(bad)}, only digits{old}')
    skin = [['.'] * len(hts[0]) for _ in hts]
    if len(blocks) == 2:
        sk = blocks[1]
        if len(sk) != len(hts) or any(len(a) != len(b) for a, b in zip(sk, hts)):
            raise LevelsError('the skin is not the size of the heights')
        bad = sorted({c for r in sk for c in r if c not in SKINS})
        if bad:
            raise LevelsError(f'the skin has {"".join(bad)}, only . r s')
        skin = [list(r) for r in sk]
    return [[int(c) for c in r] for r in hts], (lambda x, y: SKINS[skin[y][x]])


def read_levels(path):
    """(heights, skin) from a .levels file."""
    return parse_levels(open(path).read())


def convert(text):
    """A .levels file of the old format (one grid: 0-9 earth, A-I earth with tall faces, a-i
    rock; a and A are 1) in the format of the header: the same heights as digits, r where it was
    rock. A tall face becomes one row: its second row is lower ground, in the face's shade."""
    rows = [r for r in text.split('\n') if r.strip()]
    bad = sorted({c for r in rows for c in r if c not in '0123456789ABCDEFGHIabcdefghi'})
    if bad or len({len(r) for r in rows}) != 1:
        raise LevelsError(f'not the old format ({"".join(bad) or "not a rectangle"})')
    hts = [''.join(c if c.isdigit() else str(ord(c.lower()) - ord('a') + 1) for c in r) for r in rows]
    skin = [''.join('r' if c.islower() else '.' for c in r) for r in rows]
    return ('# heights: 0 for the ground and the sea, 1-9 for levels\n' + '\n'.join(hts) + '\n\n'
            '# skin: . earth, r rock, s stone (paved)\n' + '\n'.join(skin) + '\n')


GROUND = {'water': 'water', 'scarp_surf': 'water', 'sea_rock': 'water', 'sand': 'sand',
          'scarp_shade_sand': 'sand', 'scarp_shade_e_sand': 'sand', 'dune_grass': 'sand',
          'path': 'path', 'canopy': 'wood'}


def ground_of(tile, tiles):
    """What place() sees under a cell holding `tile`: water, sand, path, wood (canopy), object
    (anything on the object or structure layer: no shade goes there), else grass. tiles as
    tile_entries() gives it."""
    if tile in GROUND:
        return GROUND[tile]
    return 'object' if tiles.get(tile, {}).get('layer', 'ground') in ('object', 'structure') else 'grass'


def tile_entries(root):
    """{tile id: its entry} from data/tiles.toml under root."""
    with open(os.path.join(root, 'data', 'tiles.toml'), 'rb') as fh:
        return {t['id']: t for t in tomllib.load(fh)['tile']}


def one_wide_as_before(t, w):
    """Whether t is the piece a map drawn before s_in_w_e and s_in_e_w has where w is one of them."""
    old = {'s_in_w_e': 's_in_w', 's_in_e_w': 's_w'}.get((w or '').split('_', 2)[-1])
    return old is not None and t.replace('_sand', '').replace('_water', '') == w.rsplit('_', 4)[0] + '_' + old


def check_map(map_path, levels_path, tiles=None):
    """The cells where a map's scarp pieces differ from what its heights give, as
    (x, y, in the map, from the heights), and the cells that break the rules (problems())."""
    m = tomllib.load(open(map_path, 'rb'))
    rows = m['grid'].strip('\n').split('\n')
    ids = [[m['legend'][c] for c in r] for r in rows]
    heights, skin = read_levels(levels_path)
    if len(heights) != len(ids) or any(len(a) != len(b) for a, b in zip(heights, ids)):
        return [('size', len(ids), len(heights), 'the .levels file is not the size of the map')], []
    tiles = tiles if tiles is not None else tile_entries(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(map_path)))))
    ground = [[ground_of(t, tiles) for t in r] for r in ids]
    water = [[wet_tile(t, tiles.get(t, {})) for t in r] for r in ids]
    stairs = {(x, y): t.split('_', 2)[2] for y, r in enumerate(ids) for x, t in enumerate(r)
              if t.startswith('scarp_') and '_stairs' in t}
    want = place(heights, skin, ground=ground, stairs=stairs, check=False)
    diff = [(x, y, t, want.get((x, y))) for y, r in enumerate(ids) for x, t in enumerate(r)
            if want.get((x, y)) != (t if t.startswith('scarp_') and not t.startswith('scarp_shade_e') else None)
            and not one_wide_as_before(t, want.get((x, y)))]
    return diff, problems(heights, skin, stairs, built=lambda x, y: 'stone' in ids[y][x], ground=ground,
                          water=water)


def check_maps(root):
    """Check every map that has a .levels file; returns the lines to print, empty if all hold."""
    out = []
    folder = os.path.join(root, 'data', 'maps')
    tiles = tile_entries(root) if os.path.isdir(folder) else {}
    for name in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
        if not name.endswith('.levels'):
            continue
        map_path = os.path.join(folder, name[:-len('.levels')] + '.toml')
        if not os.path.exists(map_path):
            out.append(f'{name}: no map beside it')
            continue
        try:
            diff, bad = check_map(map_path, os.path.join(folder, name), tiles)
        except LevelsError as e:
            out.append(f'{name}: {e}')
            continue
        for d in diff:
            out.append(f'{name}: ({d[0]}, {d[1]}) is {d[2]}, its heights give {d[3]}')
        for (x, y, what) in bad:
            out.append(f'{name}: ({x}, {y}) {what}')
    return out


if __name__ == '__main__':
    import re
    earth = lambda x, y: 'earth'
    isle = ['000000000000',                                                # corners cut by two cells:
            '000111111000',                                                # by one, a short diagonal
            '000111111000',
            '011111111110',
            '011111111110',
            '011111111110',
            '000111111000',
            '000111111000',
            '000000000000',
            '000000000000']
    ids = place(isle, skin=earth, stairs={(5, 8): 'stairs'})
    assert ids[(3, 1)] == 'scarp_earth_nw' and ids[(8, 1)] == 'scarp_earth_ne' and ids[(4, 1)] == 'scarp_earth_n'
    assert ids[(1, 3)] == 'scarp_earth_nw' and ids[(3, 3)] == 'scarp_earth_in_nw' and ids[(8, 3)] == 'scarp_earth_in_ne'
    assert ids[(1, 4)] == 'scarp_earth_w' and ids[(10, 4)] == 'scarp_earth_e'
    assert ids[(1, 6)] == 'scarp_earth_s_w' and ids[(3, 6)] == 'scarp_earth_in_sw'   # a side beside a face
    assert ids[(9, 6)] == 'scarp_earth_s_in_w' and ids[(8, 6)] == 'scarp_earth_in_se'   # the face meets it
    assert ids[(4, 8)] == 'scarp_earth_s' and ids[(5, 8)] == 'scarp_earth_stairs'
    assert ids[(3, 8)] == 'scarp_earth_s_w' and ids[(8, 8)] == 'scarp_earth_s_e'
    assert ids[(4, 9)] == 'scarp_shade' and (5, 9) not in ids               # no shade under stairs
    assert (11, 4) not in ids and (9, 2) not in ids                 # the engine draws the shade of a side
    assert all(t.startswith('scarp_earth_') or 'shade' in t for t in ids.values())
    rock = place(isle, skin=lambda x, y: 'rock', ground=[['water'] * 12 for _ in isle])
    assert rock[(4, 8)] == 'scarp_rock_s' and rock[(4, 9)] == 'scarp_surf' and (11, 4) not in rock
    sand = place(isle, skin=earth, ground=[['sand'] * 12 for _ in isle])
    assert sand[(4, 9)] == 'scarp_shade_sand' and (11, 4) not in sand
    import tempfile                                                        # the same isle in a map on sand
    cells = [[sand.get((x, y), 'sand') for x in range(len(isle[0]))] for y in range(len(isle))]
    key = {t: chr(ord('A') + i) for i, t in enumerate(sorted({t for r in cells for t in r}))}
    with tempfile.TemporaryDirectory() as tmp:                             # reads back as placed: every piece,
        with open(os.path.join(tmp, 'isle.toml'), 'w') as fh:              # its shades on sand included
            fh.write("grid = '''\n" + '\n'.join(''.join(key[t] for t in r) for r in cells) + "\n'''\n[legend]\n"
                     + ''.join(f'{c} = "{t}"\n' for t, c in key.items()))
        with open(os.path.join(tmp, 'isle.levels'), 'w') as fh:
            fh.write('\n'.join(isle) + '\n')
        root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
        assert check_map(os.path.join(tmp, 'isle.toml'), os.path.join(tmp, 'isle.levels'), tile_entries(root)) == ([], [])
    path = place(isle, skin=earth, ground=[['path'] * 12 for _ in isle])
    assert (4, 9) not in path and (11, 4) not in path
    layers = {'house': {'layer': 'structure'}, 'hedge': {'layer': 'object'}, 'canopy': {}, 'field': {'layer': 'ground'}}
    assert [ground_of(t, layers) for t in ('house', 'hedge', 'canopy', 'field', 'sea_rock', 'grass')] == \
        ['object', 'object', 'wood', 'grass', 'water', 'grass']
    held = [['grass'] * 12 for _ in isle]
    held[9][4], held[9][6], held[4][11], held[2][9] = 'object', 'wood', 'object', 'wood'
    held = place(isle, skin=earth, ground=held)
    assert (4, 9) not in held and (6, 9) not in held and held[(7, 9)] == 'scarp_shade'   # a house, a wood: no shade
    assert (11, 4) not in held and (9, 2) not in held                       # east of a side, the same
    assert rock[(3, 8)] == 'scarp_rock_s_w_water' and rock[(8, 8)] == 'scarp_rock_s_e_water'   # ends on the sea
    assert sand[(3, 8)] == 'scarp_earth_s_w_sand' and sand[(8, 8)] == 'scarp_earth_s_e_sand'
    assert path[(3, 8)] == 'scarp_earth_s_w' and ids[(8, 8)] == 'scarp_earth_s_e'   # on a way or grass: grass
    cut1 = ['0000000000', '0011111100', '0111111110', '0111111110', '0011111100', '0000000000', '0000000000']
    assert place(cut1, skin=earth)[(2, 1)] == 'scarp_earth_nw'               # corners cut by one: 2 steps, fine
    cut3 = ['00000000', '00001110', '00011110', '00111110', '01111110', '01111110', '00000000', '00000000']
    try:                                                                    # a corner cut in 3 steps or more: refused
        place(cut3, skin=earth)
        raise AssertionError('a stair placed')
    except LevelsError as e:
        assert 'a stair of steps of 1 cell' in str(e), e
    assert place(cut3, skin=earth, check=False)[(4, 1)] == 'scarp_earth_nw'   # unless asked not to check
    try:                                                                    # a level one cell wide: refused,
        place(['00000', '00100', '00100', '00100', '00000', '00000'], skin=earth)   # it has no east side
        raise AssertionError('a level one cell wide placed')
    except LevelsError as e:
        assert 'a level one cell wide or deep' in str(e), e
    try:                                                                    # a terrace 3 rows deep under a face:
        place('00000 22222 22222 11111 11111 11111 00000 00000'.split(), skin=earth)   # 1 free row, refused
        raise AssertionError('a shallow terrace placed')
    except LevelsError as e:
        assert 'a terrace too shallow' in str(e), e
    assert place('00000 22222 22222 11111 11111 11111 11111 00000 00000'.split(), skin=earth)   # 4 rows: fine
    sea = [[(x, y) == (2, 0) for x in range(12)] for y in range(10)]     # water on the diagonal of the
    try:                                                                    # isle's corner at (3, 1): refused
        place(isle, skin=earth, water=sea)
        raise AssertionError('a corner in the water placed')
    except LevelsError as e:
        assert 'a corner of a level touching water' in str(e), e
    assert place(isle, skin=earth, water=[[False] * 12 for _ in isle])    # dry all round: fine
    here = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(here, '..', '..', 'data', 'tiles.toml'), 'rb') as fh:
        defs = {t['id']: t for t in tomllib.load(fh)['tile']}
    for sk_ in ('earth', 'rock', 'stone'):                                  # every end piece place() names
        for side in 'we':
            for g, suf in (('grass', ''), ('sand', '_sand'), ('water', '_water')):
                t = defs[f'scarp_{sk_}_s_{side}{suf}']
                assert t.get('ground') == g and t['sprite'] == f'scarp_{sk_}_s_{side}', t['id']
    tall = place(['000000000', '022222220', '022222220', '022222220', '000000000', '000000000', '000000000'],
                 skin=lambda x, y: 'rock', ground=[['water'] * 9 for _ in range(7)])
    assert [tall[(x, 4)] for x in (1, 4, 7)] == ['scarp_rock_s_w_water', 'scarp_rock_s', 'scarp_rock_s_e_water']
    assert [tall[(x, 5)] for x in (1, 4, 7)] == ['scarp_rock_s_low_w_water', 'scarp_rock_s_low', 'scarp_rock_s_low_e_water']
    assert tall[(4, 6)] == 'scarp_surf' and (0, 5) not in tall            # the shade under the second row
    one = place(['00000', '01110', '01110', '00000', '00000'], skin=lambda x, y: 'rock')
    assert one[(2, 3)] == 'scarp_rock_s' and one[(2, 4)] == 'scarp_shade'   # a drop of one: one row, on rock too
    for t in {v for v in tall.values()} | {'scarp_earth_s_low', 'scarp_earth_s_low_in_w', 'scarp_earth_s_low_e_sand'}:
        assert t in defs, t
    import scarps                                                           # a side stays in its half cell
    for sk_ in ('earth', 'rock'):
        for piece, side in (('n', 'n'), ('w', 'w'), ('e', 'e'), ('in_sw', 'w'), ('in_se', 'e'), ('nw', 'w'), ('ne', 'e')):
            for k in range(3):
                g = scarps.edge(sk_, piece, k, with_pebbles=False)
                for y in range(16):
                    for x in range(16):
                        if g[y][x] == '.':
                            continue
                        d = y if side == 'n' else x if side == 'w' else 15 - x
                        if piece in ('nw', 'ne'):                           # a corner: both its sides
                            d = min(y, x if side == 'w' else 15 - x)
                        assert d < 8, (sk_, piece, k, x, y)
    meet = place(['00000000', '01111110', '01111110', '01111110', '00001110', '00001110', '00000000'], skin=earth)
    assert [meet[(x, 4)] for x in range(1, 5)] == ['scarp_earth_s_w', 'scarp_earth_s', 'scarp_earth_s_in_e',
                                                   'scarp_earth_in_sw']    # a face meets the side of a level
    sq = place(isle, skin=lambda x, y: 'stone')                             # a paved level: only its wall
    assert sq[(4, 8)] == 'scarp_stone_s' and sq[(3, 8)] == 'scarp_stone_s_w' and (4, 1) not in sq
    assert not [k for k, t in sq.items() if t.startswith('scarp_stone_') and k[1] < 6]

    # the .levels file
    hts, skin = parse_levels('# a comment\n0110\n0110\n0000\n\n.rr.\n.rr.\n....\n')
    assert hts == [[0, 1, 1, 0], [0, 1, 1, 0], [0, 0, 0, 0]] and skin(1, 0) == 'rock' and skin(0, 0) == 'earth'
    hts, skin = parse_levels('012\n000\n')                                 # no skin: all earth
    assert skin(2, 0) == 'earth'
    for bad in ('0a\n00\n', '01\n00\n\n.x\n..\n', '01\n00\n\n.r\n', '012\n00\n', '0\n\n.\n\n.\n'):
        try:
            parse_levels(bad)
            raise AssertionError(f'{bad!r} read')
        except LevelsError:
            pass
    try:
        parse_levels('0A\n00\n')
    except LevelsError as e:
        assert 'convert' in str(e)                                          # the old format says so
    new = convert('000\n0Bb\n01a\n')
    hts, skin = parse_levels(new)
    assert hts == [[0, 0, 0], [0, 2, 2], [0, 1, 1]] and skin(2, 1) == 'rock' and skin(1, 1) == 'earth'
    assert new.startswith('#') and parse_levels(convert('012\n'))[0] == [[0, 1, 2]]

    # the rules
    def tops(t, H=9):
        """A level of 1 whose north edge stands at row t[x] in column x (0 for none)."""
        return [''.join('1' if t[x] and t[x] <= y < H - 1 else '0' for x in range(len(t))) for y in range(H)]

    flat = lambda a, b, c1, c2: True
    steps = lambda g: [n for _, n, _ in stair_runs([[int(c) for c in r] for r in g], flat)]
    assert steps(tops([0, 2, 2, 2, 3, 3, 3, 3, 0])) == []                  # H3 V1 H4: one shift
    assert steps(tops([0, 1, 1, 1, 3, 5, 5, 5, 0], 10)) == []              # H3 V2 H1 V2 H3: one step, alone
    assert steps(tops([0, 2, 2, 2, 3, 4, 4, 4, 0], 10)) == [3]             # H3 V1 H1 V1 H3: three steps in a row
    west = [''.join('1' if x >= s else '0' for x in range(8)) for s in (2, 2, 3, 3, 3, 3, 5, 5)]
    west = ['00000000'] + [r[:-1] + '0' for r in west] + ['00000000']
    assert steps(west) == []                                               # a west side 2-1-4, shifted by one
    stair = ['00000000', '01111110', '01111110', '00111110', '00011110', '00001110', '00000000', '00000000']
    assert steps(stair) == [6]                                             # a diagonal of steps fails, as one stair
    rules = lambda g, **k: sorted({re.sub(r' of \d+ (steps|cells).*| of 1 cell.*', '', w) for *_, w in problems(g, **k)})
    good = ['00000000', '01111100', '01111100', '01111110', '01111110', '01111110', '00000000', '00000000']
    assert problems(good) == [], problems(good)
    assert 'a level one cell wide or deep' in rules(['00000', '01110', '00000', '00000'])
    assert 'a tooth or a notch' in rules(['0000000', '0111110', '0111110', '0101110', '0111110', '0000000', '0000000'])
    assert 'a level touching another: no grass between their pieces' in rules(['00000000', '01111110', '01222210', '01222210',
                                                                                '01111110', '00000000', '00000000'])
    assert 'a checkerboard of levels 1 and 0 at the corner south-east of the cell' in rules(['0000', '0100', '0010', '0000'])
    assert rules(['0000000', '0111110', '0111110', '0111110', '0000000', '0000000'],
                 skin=lambda x, y: 'stone') == ['a paved level that drops to the north, east or west']
    assert rules(good, stairs={(3, 6): 'stairs_l'}) == ['stairs_l with no stairs_r east of it']
    assert rules(good, stairs={(3, 3): 'stairs'}) == ['stairs not on a face']
    assert problems(good, stairs={(2, 6): 'stairs_l', (3, 6): 'stairs_r'}) == []
    long_ = ['0000000000', '0111111110', '0111111110', '0111111110', '0000000000', '0000000000']
    assert rules(long_) == ['a straight edge']                              # 8 cells, on earth
    assert rules(long_, skin=lambda x, y: 'rock') == ['a straight edge']    # and on rock
    paved = problems(long_, skin=lambda x, y: 'stone' if 0 < y < 4 and 0 < x < 9 else 'earth')
    assert not [p for p in paved if 'straight' in p[2] or 'stair' in p[2] or 'tooth' in p[2]]   # built: none

    # the three rules of 2026-12-23, as in the terrain gate v7: each
    # fails on a case and passes on one like it
    grid = lambda s: [[int(c) for c in r] for r in s.split()]
    rows = lambda cells: sorted(cells, key=lambda c: (c[1], c[0]))
    corners = lambda s: [c for c, *_ in checkers(grid(s))]
    assert corners('000000 011000 011000 000110 000110 000000') == [(2, 2)]   # a checkerboard of one level
    assert corners('0000 0100 0010 0000') == [(1, 1)]                       # of a level and the ground
    assert corners('0000 0110 0110 0000') == []                             # a full block of 2x2: fine
    unpaved = lambda x, y: False
    tooth = lambda s, paved=unpaved: rows({c for c, *_ in teeth(grid(s), paved)})
    assert tooth('00000 00100 01110 01110 00000') == [(2, 1)]               # a bump of 1 cell
    assert tooth('0000000 0110110 0111110 0111110 0000000') == [(3, 1)]     # a notch of 1 cell
    assert tooth('00000 01110 01010 01110 00000') == [(2, 2)]               # a hole of 1 cell
    assert tooth('000 010 000') == [(1, 1)]                                 # a level of one cell
    assert tooth('000000 001100 011110 011110 000000') == []                # a bump 2 cells wide: fine
    assert tooth('00000 00100 01110 01110 00000', lambda x, y: (x, y) == (2, 1)) == []   # paved: skipped
    terraces = '3332100 3332100 3332100 2222100 1111100 0000000'           # terraces 1 cell wide
    assert contacts(grid(terraces)) == rows([(x, y) for y in (3, 4) for x in range(3)] + [(3, 4)]
                                            + [(x, y) for y in (5,) for x in range(5)]), contacts(grid(terraces))
    assert contacts(grid('3333221100 3333221100 3333221100 3333221100 2222221100 2222221100 '
                         '1111111100 1111111100 0000000000 0000000000')) == []   # 2 cells wide: fine
    drop = grid('00000 02220 00000 00000 00000')                           # a drop of 2: the face's second row
    assert footprint(drop)[(4, 7)] == {2} and footprint(drop)[(4, 8)] == {2}   # and its shade under it
    assert (4, 7) not in footprint(drop, lambda x, y: True)                 # not from a paved level: the shade
    assert footprint(drop, lambda x, y: True)[(4, 6)] == {2}                # right under the face
    edged = grid('0000000 0333330 0111110 0110110 0111110 0000000')        # (2, 3) has an edge of its own:
    assert 3 not in footprint(edged).get((4, 7), set())                     # no second row onto it
    block = grid('00000 01110 01110 00000 00000')                          # a shade under every face, its
    assert footprint(block)[(2, 8)] == {1} and (2, 9) not in footprint(block)   # ends too: the top half,
    assert footprint(block, ground=[['water'] * 5 for _ in block])[(2, 9)] == {1}   # all of it on water,
    assert (2, 8) not in footprint(block, ground=[['path'] * 5 for _ in block])     # none on a path
    side = grid('000 110 110 000')                                         # the shade east of an e side:
    assert sorted(q for q in footprint(side) if q[0] == 4) == [(4, 2), (4, 3), (4, 4), (4, 5)]   # its west column,
    held = [['grass'] * 3, ['grass', 'grass', 'object'], ['grass', 'grass', 'object'], ['grass'] * 3]
    assert not [q for q in footprint(side, ground=held) if q[0] == 4]       # none on an object
    cells = lambda F: sorted({(qx // 2, qy // 2) for qx, qy in F}, key=lambda c: (c[1], c[0]))
    assert cells(footprint(grid('000 010 000'), lambda x, y: (x, y) == (1, 1))) == [(1, 2)]   # paved: its face only
    assert cells(footprint(grid('000 010 000'))) == [(1, 1), (1, 2)]       # a level of one cell: nw and its face
    assert steps(['000000000', '011100000', '011111110', '011111110', '000000000']) == []   # a lone step
    assert steps(['000000', '011000', '011100', '011100', '000000']) == []    # a corner cut by one cell: 2 steps
    assert steps(['0000000', '0110000', '0111000', '0111100', '0111100', '0000000']) == [4]   # 3 steps or more: a stair
    two = ['000000000', '011000000', '011100000', '011110000', '011111100', '011111100', '000000000']
    assert [(c, n) for c, n, _ in stair_runs(grid(' '.join(two)), flat)] == [((3, 1), 5)]   # two cells on a diagonal
    shallow = lambda s: shallow_terraces(grid(s))                          # terraces, as in gate v7-l:
    assert shallow('00000 22222 22222 11111 11111 11111 00000 00000') == rows(
        [(x, y) for x in range(5) for y in (3, 4, 5)])                     # 3 rows under a face: face, shade, 1 free
    assert shallow('00000 22222 22222 11111 11111 11111 11111 00000 00000') == []   # 4 rows: 2 free, fine
    assert shallow('0000000 0000000 0111110 0111110 0222220 0222220 0222220 0000000') == rows(
        [(x, y) for x in range(1, 6) for y in (2, 3)])                     # higher to the south: north edge, 1 free
    assert shallow('000000000 022211100 022211100 022211100 000000000') == [(4, 2), (5, 2), (6, 2), (4, 3), (5, 3), (6, 3)]
    assert shallow('0000000000 0222111100 0222111100 0222111100 0000000000') == []   # in a row: 4 cells, fine
    assert shallow('0000000 0122210 0122210 0122210 0000000') == rows(
        [(x, y) for x in (1, 5) for y in (1, 2, 3)])                       # the 2 is a ridge, its slopes are terraces
    assert shallow('0000 0110 0110 0000') == []                            # a block is a ridge: no terrace
    assert 'a terrace with fewer than 2 free cells between two faces' in rules(
        ['00000', '22222', '22222', '11111', '11111', '11111', '00000', '00000'])
    pool = lambda s: (lambda x, y: s.split()[y][x] == '~')                 # corners in water, as in gate v7-m:
    isle = '00000 01110 01110 00000 00000 00000'
    wet = lambda s, h=isle: level_water(grid(h), pool(s))
    assert wet('~.... ..... ..... ..... ..... .....') == [(1, 1)]          # water on the corner's diagonal
    assert wet('..~.. ..... ..... ..... ..... .....') == []                # beside a straight side: fine
    assert wet('..... ..... ..... ..... ~.... .....') == [(1, 3)]          # at the corner of the face
    assert wet('..... ..... ..... ..... ..... ~....') == []                # under the shade: not the shape
    assert wet('...... ...... ...... ...... ...... ~.....', '000000 022220 022220 000000 000000 000000') == [(1, 4)]
    assert wet_tile('pond', {}) and wet_tile('reeds', {'layer': 'object', 'ground': 'river'})   # water, under an object too
    assert not wet_tile('dock', {'layer': 'floor'}) and not wet_tile('grass', {})               # a dock is not water
    assert 'a corner of a level touching water' in rules(isle.split(), water=[[c == '~' for c in r] for r in
                                                                             '~.... ..... ..... ..... ..... .....'.split()])
    print('levels: the rules hold on the test islands')
