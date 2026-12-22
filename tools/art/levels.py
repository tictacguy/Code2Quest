"""Where the scarp pieces go, from a grid of heights. The rules are the ones in the header of
scarps.py; this is the one place they are written as code, so a map script calls it instead of
writing them again.

    from levels import place
    ids = place(heights, skin=lambda x, y: 'rock' if x >= 40 else 'earth')

heights   rows of digits (strings or lists of ints), 0 for the ground and the sea, 1, 2, 3 ...
          for levels stacked on it. Every level is at least two rows deep.
skin      skin(x, y) -> 'earth' or 'rock', for the level whose cell is (x, y).
tall      tall(x, y) -> True for a level with two-row faces. Rock levels by default.
ground    optional rows of the ground's ids ('grass', 'sand', 'water', 'path', ...) for the
          shade under a face: scarp_shade on grass, scarp_shade_sand on sand, scarp_surf on
          water, nothing on a path. Grass everywhere if left out.
stairs    {(x, y): 'stairs' | 'stairs_l' | 'stairs_r'} on the first row of a face.

Returns {(x, y): id} for every cell that takes a scarp piece, a shade or surf; every other
cell keeps its ground. Run this file to check the rules on a small island.

A map built on levels keeps its heights beside it, in data/maps/<id>.levels: one character a
cell, `0` for the ground and the sea, `1`-`9` for a level of earth, `A`-`I` for a level of
earth with tall faces (two rows, like rock), `a`-`i` for a level of rock (a and A are 1, b and
B are 2 ...). `art.py check` places the pieces again from it and fails if the map differs, so
the map and its heights never drift apart.
Standard library only."""
import os
import tomllib


def place(heights, skin, tall=None, ground=None, stairs=None, curves=None):
    hts = [[int(c) for c in row] for row in heights]
    H, W = len(hts), len(hts[0])
    tall = tall or (lambda x, y: skin(x, y) == 'rock')
    stairs = stairs or {}

    def hh(x, y):
        return hts[min(max(y, 0), H - 1)][min(max(x, 0), W - 1)]

    def base(x, y):
        return ground[y][x] if ground else 'grass'

    face = [[y > 0 and hh(x, y - 1) > hh(x, y) for x in range(W)] for y in range(H)]

    def corner(x, y, dx):
        c = hh(x, y)
        return hh(x + dx, y) < c and hh(x, y + 1) < c and not (y > 0 and hh(x, y - 1) < c)

    out, under = {}, set()
    for y in range(H):
        for x in range(W):
            if (x, y) in out:
                continue
            if face[y][x]:                                            # the face under a level
                lv = hh(x, y - 1)
                sk, tl = f'scarp_{skin(x, y - 1)}_', tall(x, y - 1)
                if (x, y) in stairs:
                    out[(x, y)] = sk + stairs[(x, y)]
                    if tl and y + 1 < H:
                        out[(x, y + 1)] = sk + stairs[(x, y)]
                    continue
                top, low = sk + ('s_tall' if tl else 's'), sk + 's_low'
                if x > 0 and hh(x - 1, y - 1) < lv and not face[y][x - 1]:
                    top, low = sk + ('sw_mid' if tl else 'sw'), sk + 'sw_low'
                elif hh(x + 1, y - 1) < lv and (x + 1 >= W or not face[y][x + 1]):
                    top, low = sk + ('se_mid' if tl else 'se'), sk + 'se_low'
                elif not tl and x > 0 and hh(x - 1, y) >= lv:
                    top = sk + 'in_sw'
                elif not tl and x + 1 < W and hh(x + 1, y) >= lv:
                    top = sk + 'in_se'
                foot = y + 1 if tl and y + 1 < H else y
                if top.endswith(('sw', 'sw_mid')) and hh(x - 1, foot) < hh(x, foot):
                    low, top = low + '_w', top if tl else top + '_w'    # on the west edge of the level below
                elif top.endswith(('se', 'se_mid')) and hh(x + 1, foot) < hh(x, foot):
                    low, top = low + '_e', top if tl else top + '_e'
                out[(x, y)] = top
                if tl and y + 1 < H:
                    out[(x, y + 1)] = low
                if top.endswith(('_s', '_s_tall')) and foot + 1 < H:
                    under.add((x, foot + 1))
                continue
            c = hh(x, y)
            if c == 0:
                continue
            sk = f'scarp_{skin(x, y)}_'
            n_ = y > 0 and hh(x, y - 1) < c
            w_ = x > 0 and hh(x - 1, y) < c
            e_ = x + 1 < W and hh(x + 1, y) < c
            s_ = y + 1 < H and hh(x, y + 1) < c
            p = None
            if w_ and s_ and not n_:
                p = 'sw_rim'
            elif e_ and s_ and not n_:
                p = 'se_rim'
            elif n_ and w_:
                p = 'nw'
            elif n_ and e_:
                p = 'ne'
            elif n_:
                p = 'n'
            elif w_:
                p = 'w'
            elif e_:
                p = 'e'
            elif y > 0 and x > 0 and hh(x - 1, y - 1) < c:
                p = 'in_nw'
            elif y > 0 and x + 1 < W and hh(x + 1, y - 1) < c:
                p = 'in_ne'
            elif y + 1 < H and x > 0 and hh(x - 1, y + 1) < c and (not s_ or corner(x - 1, y, -1)):
                p = 'in_sw_rim'
            elif y + 1 < H and x + 1 < W and hh(x + 1, y + 1) < c and (not s_ or corner(x + 1, y, 1)):
                p = 'in_se_rim'
            if p in ('in_sw_rim', 'in_se_rim'):
                dx = -1 if p == 'in_sw_rim' else 1                    # beside a straight edge with its face below
                if hh(x + dx, y) == c and hh(x + dx, y + 1) < c and not corner(x + dx, y, dx):
                    p = p[:-4] + '_lip'                               # the rim's end turns into that edge's lip
            if p:
                out[(x, y)] = sk + p
    slopes(out, under, hh, curves or set(), lambda x, y: base(x, min(y, H - 1)))
    for (x, y), t in list(out.items()):                               # a side rim beside the face of a
        for side, dx in (('w', -1), ('e', 1)):                         # corner jutting out above it
            if t == f'scarp_rock_{side}' and out.get((x + dx, y)) == f'scarp_rock_s{side}_mid':
                out[(x, y)] = t + '_mid'
    for (x, y) in under:                                              # the shade a face casts
        if (x, y) in out:
            continue
        g = base(x, y)
        shade = {'grass': 'scarp_shade', 'sand': 'scarp_shade_sand', 'water': 'scarp_surf'}.get(g)
        if shade:
            out[(x, y)] = shade
    for y in range(H):                                                # the bank's shade east of an e rim
        for x in range(1, W):
            if out.get((x - 1, y)) in ('scarp_earth_e', 'scarp_rock_e') \
                    and (x, y) not in out and base(x, y) == 'grass':
                out[(x, y)] = 'scarp_shade_e'
    return out


def slopes(out, under, hh, curves, base=lambda x, y: 'grass'):
    """A south edge that runs two cells before it drops a row draws as one gentle slope over the
    two (sw2*/se2*, its face under both), and one that drops straight for two rows before a step
    as one steep slope down the two (swv*/sev*), so a coast or a bank turns a little at a time.
    Each end of a slope bends to come in along what it meets (scarps.SLOPES): `h` a straight
    south edge, `v` a straight side, `d` a corner or another slope; the id says which, e.g.
    sw2hd. The level's cells beside the block where its rim spills over take its in_* pieces; on
    rock a gentle slope's low cells over the sea take their _sea pieces, foam at the foot, and a
    steep one rising from a side with a face beside it its _face pieces.
    Rock and earth alike; under a short earth level (a face one row high) the block has no mid
    row and its pieces take `s_` before the part (sw2hd_s_rim). Only where the pieces are exactly
    the plain ones such a run gives: a run next to stairs, another level or a lower level's edge
    keeps them, and only where the map asks for them: one of the slope's cells is in `curves`
    (as with stairs, the map's own pieces say so), so the rest of a coast keeps its corners."""
    for sk in ('scarp_rock_', 'scarp_earth_'):
        slopes_of(sk, out, under, hh, curves, base)


def slopes_of(sk, out, under, hh, curves, base):
    def is_(x, y, *names):
        return out.get((x, y)) in names

    def spill(x, y, c, d, tid):
        if hh(x, y) == c and out.get((x, y)) in (None, sk + f'in_{d}_rim', sk + f'in_{d}_lip'):
            out[(x, y)] = tid

    for d, dx in (('sw', 1), ('se', -1)):                             # gentle: two cells, then a drop
        crease = sk + ('in_se' if d == 'sw' else 'in_sw')
        for (x, y), t in list(out.items()):
            if t != sk + f'{d}_rim':
                continue
            c = hh(x, y)
            x1, x2 = x + dx, x + 2 * dx
            if not (hh(x1, y) == c and hh(x1, y + 1) < c and hh(x2, y) == c
                    and is_(x1, y, sk + f'in_{d}_rim', sk + f'in_{d}_lip') and {(x, y), (x1, y)} & curves):
                continue
            if is_(x, y + 1, sk + f'{d}_mid') and is_(x, y + 2, sk + f'{d}_low') \
                    and is_(x1, y + 1, sk + 's_tall') and is_(x1, y + 2, sk + 's_low'):
                s_, cells = '', (((x, y), 'rim'), ((x1, y), 'in_rim'), ((x, y + 1), 'mid_a'),
                                 ((x1, y + 1), 'mid_b'), ((x, y + 2), 'low_a'), ((x1, y + 2), 'low_b'))
            elif sk == 'scarp_earth_' and is_(x, y + 1, sk + d) and is_(x1, y + 1, sk + 's', crease):
                s_, cells = 's_', (((x, y), 'rim'), ((x1, y), 'in_rim'), ((x, y + 1), 'low_a'),
                                   ((x1, y + 1), 'low_b'))          # a face one row high
            else:
                continue
            top = 'h' if hh(x - dx, y - 1) == c and hh(x - 2 * dx, y - 1) == c else 'd'
            above = out.get((x - dx, y - 1), '')                      # or another gentle one, ending
            if top == 'h' and above.startswith(sk + d + '2') and above[len(sk) + 4] == 'd':   # on 45 degrees
                top = 'd'
            end = 'd' if hh(x2, y + 1) == c else 'h'
            if end == 'h' and is_(x, y - 1, sk + ('w' if d == 'sw' else 'e')):
                continue                                              # a side, a corner, an edge: a steep slope's end
            b = sk + f'{d}2{top}{end}_{s_}'
            for (px, py), part in cells:
                sea = sk == 'scarp_rock_' and not s_ and part.startswith('low') and base(px, py + 1) == 'water'
                out[(px, py)] = b + part + ('_sea' if sea else '')   # standing in the sea, with its foam
            if end == 'd':
                under.discard((x1, y + len(cells) // 2))
                spill(x2, y, c, d, b + 'in_end')                      # the rim runs on into the next cell
            if top == 'h' and is_(x - dx, y, crease):                 # (lying down into a level edge, it has none left)
                out[(x - dx, y)] = sk + 's'                           # the edge it lies down from: no crease
                under.add((x - dx, y + 1))
    for d, dx in (('sw', -1), ('se', 1)):                             # steep: two rows, then a step
        side = 'w' if d == 'sw' else 'e'
        for (x, y), t in list(out.items()):
            if t != sk + f'{d}_rim':
                continue
            c, ix = hh(x, y), x - dx
            if not (is_(x, y - 1, sk + side) and hh(x, y - 2) == c
                    and (hh(x + dx, y - 2) == c or is_(x, y - 2, sk + side)) and {(x, y - 1), (x, y)} & curves):
                continue
            if is_(x, y + 1, sk + f'{d}_mid') and is_(x, y + 2, sk + f'{d}_low'):
                s_, face = '', ((y + 1, 'mid'), (y + 2, 'low'))
            elif sk == 'scarp_earth_' and is_(x, y + 1, sk + d):
                s_, face = 's_', ((y + 1, 'low'),)                    # a face one row high
            else:
                continue
            up = out.get((x + dx, y - 2), '')                         # what the edge comes from: a corner or
            top = 'd' if up == sk + f'{d}_rim' or (up.startswith((sk + d + '2', sk + d + 'v')) and up.endswith(('_a', '_b', '_face', 'rim'))) else 'v'   # a slope, else a side
            end = 'v' if is_(ix, y + 1, sk + side) else 'd'
            b = sk + f'{d}v{top}{end}_{s_}'
            for py, part in ((y - 1, 'a'), (y, 'b')) + face:
                out[(x, py)] = b + part
            faces = {sk + p for p in ('stairs', 'stairs_l', 'stairs_r', 's_tall', 's_low', f'{d}_mid', f'{d}_low')}
            for py, part in ((y - 1, 'a'), (y, 'b')):                 # beside a face, not the ground:
                if sk == 'scarp_rock_' and not s_ and top == 'v' and out.get((x + dx, py)) in faces:
                    out[(x, py)] = b + part + '_face'                 # the face runs on to it
            if (top, end) != ('v', 'd'):                              # rising from a side, its rim keeps in its cell
                spill(ix, y - 1, c, d, b + 'in_a')
            spill(ix, y, c, d, b + 'in_b')
        for (x, y), t in list(out.items()):                           # a steep one running down into a side:
            if t.startswith(sk + d + 'v') and t.endswith(('v_mid', 'v_s_low')):   # the side's cells beside its face
                for py, part in ((y, 'in_mid'), (y + 1, 'in_low')) if t.endswith('v_mid') else ((y, 's_in_low'),):
                    if is_(x - dx, py, sk + side):
                        out[(x - dx, py)] = t[:-3] + part if not t.endswith('s_low') else t[:-5] + part


def problems(heights):
    """Cells that break the rules no piece can draw: a level one row deep (lower both above
    and below)."""
    hts = [[int(c) for c in row] for row in heights]
    H, W = len(hts), len(hts[0])
    return [(x, y) for y in range(1, H - 1) for x in range(W)
            if hts[y][x] > 0 and hts[y - 1][x] < hts[y][x] and hts[y + 1][x] < hts[y][x]]


def parse_levels(text):
    """(heights, skin, tall) from the text of a .levels file: digits are earth, capitals
    earth with tall faces, small letters rock (always tall)."""
    rows = [r for r in text.split('\n') if r.strip()]
    heights = [[int(c) if c.isdigit() else ord(c.lower()) - ord('a') + 1 for c in r] for r in rows]
    rock = {(x, y) for y, r in enumerate(rows) for x, c in enumerate(r) if c.islower()}
    tall = {(x, y) for y, r in enumerate(rows) for x, c in enumerate(r) if c.isalpha()}
    return heights, (lambda x, y: 'rock' if (x, y) in rock else 'earth'), (lambda x, y: (x, y) in tall)


def read_levels(path):
    """(heights, skin, tall) from a .levels file."""
    return parse_levels(open(path).read())


GROUND = {'water': 'water', 'scarp_surf': 'water', 'sea_rock': 'water', 'sand': 'sand',
          'scarp_shade_sand': 'sand', 'path': 'path'}


def is_curve(tid):
    """A gentle or steep slope piece: the map asks for one where it has one."""
    return tid.startswith(('scarp_rock_s', 'scarp_earth_s')) and tid.split('_')[2][:3] in ('sw2', 'se2', 'swv', 'sev')


def check_map(map_path, levels_path):
    """The cells where a map's scarp pieces differ from what its heights give, as
    (x, y, in the map, from the heights), and the cells no piece can draw."""
    m = tomllib.load(open(map_path, 'rb'))
    rows = m['grid'].strip('\n').split('\n')
    ids = [[m['legend'][c] for c in r] for r in rows]
    heights, skin, tall = read_levels(levels_path)
    if len(heights) != len(ids) or any(len(a) != len(b) for a, b in zip(heights, ids)):
        return [('size', len(ids), len(heights), 'the .levels file is not the size of the map')], []
    ground = [[GROUND.get(t, 'grass') for t in r] for r in ids]
    stairs = {(x, y): t.split('_', 2)[2] for y, r in enumerate(ids) for x, t in enumerate(r)
              if t.startswith('scarp_') and '_stairs' in t}
    curves = {(x, y) for y, r in enumerate(ids) for x, t in enumerate(r) if is_curve(t)}
    want = place(heights, skin, tall=tall, ground=ground, stairs=stairs, curves=curves)
    diff = [(x, y, t, want.get((x, y))) for y, r in enumerate(ids) for x, t in enumerate(r)
            if want.get((x, y)) != (t if t.startswith('scarp_') else None)]
    return diff, problems(heights)


def check_maps(root):
    """Check every map that has a .levels file; returns the lines to print, empty if all hold."""
    out = []
    folder = os.path.join(root, 'data', 'maps')
    for name in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
        if not name.endswith('.levels'):
            continue
        map_path = os.path.join(folder, name[:-len('.levels')] + '.toml')
        if not os.path.exists(map_path):
            out.append(f'{name}: no map beside it')
            continue
        diff, bad = check_map(map_path, os.path.join(folder, name))
        for d in diff:
            out.append(f'{name}: ({d[0]}, {d[1]}) is {d[2]}, its heights give {d[3]}')
        for (x, y) in bad:
            out.append(f'{name}: ({x}, {y}) is a level one row deep')
    return out


if __name__ == '__main__':
    isle = ['0000000000',
            '0011111100',
            '0111111110',
            '0111111110',
            '0011111100',
            '0000000000',
            '0000000000']
    ids = place(isle, skin=lambda x, y: 'earth', stairs={(4, 5): 'stairs'})
    assert ids[(2, 1)] == 'scarp_earth_nw' and ids[(7, 1)] == 'scarp_earth_ne'
    assert ids[(3, 1)] == 'scarp_earth_n' and ids[(1, 2)] == 'scarp_earth_nw'
    assert ids[(2, 2)] == 'scarp_earth_in_nw' and ids[(1, 3)] == 'scarp_earth_sw_rim'
    assert ids[(2, 3)] == 'scarp_earth_in_sw_rim' and ids[(8, 3)] == 'scarp_earth_se_rim'
    assert ids[(1, 4)] == 'scarp_earth_sw' and ids[(2, 4)] == 'scarp_earth_sw_rim'
    assert ids[(3, 5)] == 'scarp_earth_s' and ids[(4, 5)] == 'scarp_earth_stairs'
    assert ids[(3, 6)] == 'scarp_shade' and (4, 6) not in ids and (2, 6) not in ids
    tall = place(isle, skin=lambda x, y: 'rock')
    assert tall[(3, 5)] == 'scarp_rock_s_tall' and tall[(3, 6)] == 'scarp_rock_s_low'
    assert tall[(2, 5)] == 'scarp_rock_sw_mid' and tall[(2, 6)] == 'scarp_rock_sw_low'
    assert problems(['000', '010', '000']) == [(1, 1)] and problems(isle) == []
    steps = place(['02220', '02220', '01110', '01110', '01110', '00000'], skin=lambda x, y: 'rock')
    assert steps[(3, 2)] == 'scarp_rock_se_mid' and steps[(3, 3)] == 'scarp_rock_se_low_e'
    hts, skin, tl = parse_levels('\n'.join(isle).replace('1', 'A'))       # earth with tall faces
    high = place(hts, skin, tall=tl)
    assert high[(3, 5)] == 'scarp_earth_s_tall' and high[(3, 6)] == 'scarp_earth_s_low'
    assert high[(2, 5)] == 'scarp_earth_sw_mid' and high[(7, 5)] == 'scarp_earth_se_mid'
    hts, skin, tl = parse_levels('\n'.join(isle))                         # digits stay one row
    assert place(hts, skin, tall=tl)[(3, 5)] == 'scarp_earth_s'
    hts, skin, tl = parse_levels('\n'.join(isle).replace('1', 'a'))       # rock stays tall
    assert place(hts, skin, tall=tl)[(3, 5)] == 'scarp_rock_s_tall'
    bank = place(['0110', '0110', '0000'], skin=lambda x, y: 'earth')
    assert bank[(3, 0)] == 'scarp_shade_e' and (3, 1) not in bank   # one cell, never a run
    jut = ['0000000', '0111100', '0111110', '0111110', '0111100', '0111100', '0111100', '0000000', '0000000']
    beside = place(jut, skin=lambda x, y: 'rock')                      # a rim beside a corner's face
    assert beside[(4, 4)] == 'scarp_rock_e_mid' and beside[(5, 4)] == 'scarp_rock_se_mid'
    assert beside[(4, 5)] == 'scarp_rock_e'                            # beside its foot, the plain rim
    assert place([r[::-1] for r in jut], skin=lambda x, y: 'rock')[(2, 4)] == 'scarp_rock_w_mid'
    bay = ['000000000000', '011111111110', '011111111110', '011111111110',
           '000111111100', '000001111100', '000000000000', '000000000000']
    plain = place(bay, skin=lambda x, y: 'rock')                       # slopes only where asked
    assert plain[(1, 3)] == 'scarp_rock_sw_rim' and plain[(9, 5)] == 'scarp_rock_se_rim'
    curved = place(bay, skin=lambda x, y: 'rock', curves={(1, 3), (9, 5)})
    assert [curved[(x, y)][11:] for x, y in ((1, 3), (2, 3), (1, 4), (2, 4), (1, 5), (2, 5), (3, 3))] \
        == ['sw2dd_rim', 'sw2dd_in_rim', 'sw2dd_mid_a', 'sw2dd_mid_b', 'sw2dd_low_a', 'sw2dd_low_b', 'sw2dd_in_end']
    assert [curved[(9, y)][11:] for y in range(4, 8)] == ['sevdd_a', 'sevdd_b', 'sevdd_mid', 'sevdd_low']
    assert curved[(8, 4)][11:] == 'sevdd_in_a' and curved[(8, 5)][11:] == 'sevdd_in_b'
    assert curved[(3, 4)] == 'scarp_rock_sw_rim'                        # the next run was not asked
    assert {k for k in set(curved) | set(plain) if curved.get(k) != plain.get(k)} \
        == {(1, 3), (2, 3), (1, 4), (2, 4), (1, 5), (2, 5), (3, 3), (2, 6), (8, 4), (8, 5), (9, 4), (9, 5), (9, 6), (9, 7)}
    s2 = place(['00000000', '01111110', '01111110', '00111110', '00000000', '00000000'],
               skin=lambda x, y: 'rock', curves={(2, 3)})
    assert s2[(2, 3)] == 'scarp_rock_sw2dh_rim'                         # into a straight south edge
    hts, skin, tl = parse_levels('\n'.join(bay).replace('1', 'A'))         # earth, tall: the rock's pieces
    tall_e = place(hts, skin, tall=tl, curves={(1, 3), (9, 5)})
    assert tall_e[(1, 3)] == 'scarp_earth_sw2dd_rim' and tall_e[(9, 7)] == 'scarp_earth_sevdd_low'
    hts, skin, tl = parse_levels('\n'.join(bay))                          # earth, short: no mid row
    short = place(hts, skin, tall=tl, curves={(1, 3), (9, 5)})
    assert [short[(x, y)][12:] for x, y in ((1, 3), (2, 3), (1, 4), (2, 4), (3, 3))] \
        == ['sw2dd_s_rim', 'sw2dd_s_in_rim', 'sw2dd_s_low_a', 'sw2dd_s_low_b', 'sw2dd_s_in_end']
    assert [short[(9, y)][12:] for y in range(4, 7)] == ['sevdd_s_a', 'sevdd_s_b', 'sevdd_s_low']
    hts, skin, tl = parse_levels('\n'.join(['000000000', '011111110', '011111110', '000111110', '000000000']))
    lies = place(hts, skin, tall=tl, curves={(3, 3)})                  # lying down from a straight edge:
    assert lies[(3, 3)] == 'scarp_earth_sw2hh_s_rim' and lies[(4, 4)] == 'scarp_earth_sw2hh_s_low_b'
    assert lies[(2, 3)] == 'scarp_earth_s' and lies[(2, 4)] == 'scarp_shade'   # no crease, its shade
    assert lies[(3, 2)] == 'scarp_earth_in_sw_lip'                      # and the rim ends at its lip
    print('levels: the rules hold on the test island')
