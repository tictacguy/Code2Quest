"""Pieces for houses of different shapes, built from tiles like the ones there are:

  roof_<kind>_gable   a roof whose ridge runs toward the viewer, three tiles wide, its front a
                      gable of plaster under two bargeboards. Next to an ordinary roof (a
                      different sprite, so the engine keeps them apart) it makes an L-shaped
                      house with a wing to the front; alone, a narrow tall cottage. Frames as
                      roof_red; the eave row (bl b br) is the gable end.
  roof_shed, roof_red_shed   a roof of one slope, high at the back: sheds, lean-tos, a lower
                      wing against a taller house. Frames as roof_red.
  wall_timber         a timber-framed upper floor (posts, braces, a sill beam at its foot):
                      put a row of it over a row of wall for a house of two floors. Frames l c r.
  window_small        a small upper window with shutters and no flower box.
  porch_l, porch_c, porch_r   a porch in front of a door, on the ground row: porch_l and
                      porch_r are 32x48 objects with a post, the deck and half the roof over
                      the middle; porch_c is the middle of the deck, a floor. The roof sits
                      under the eave, clear of the door. Keep windows out of the porch's three
                      columns.
  chimney_stone, chimney_brick, chimney_pipe   other chimneys, 16x24 like `chimney`.
Light from the top left. Standard library only."""
from common import bayer, grid, sprite_text
from objects import roof_tex

STRUCTURES = 'assets/sprites/tiles/structures.sprite'
ORDER = ['tl', 't', 'tr', 'l', 'c', 'r', 'bl', 'b', 'br']
SHADE = {'q': 'N', 'N': 'M', 'M': 'M', 'Z': 'X', 'X': 'z', 'z': 'u', '4': '3', '3': '2', '2': '1', '5': '4',
         'd': 'V', 'V': 'Q', 'Q': 'Q', 'n': 'U', 'U': 'u', 'u': 'u'}


def frame_name(vr, hc):
    return {'t': {'l': 'tl', 'c': 't', 'r': 'tr'}, 'c': {'l': 'l', 'c': 'c', 'r': 'r'},
            'b': {'l': 'bl', 'c': 'b', 'r': 'br'}}[vr][hc]


def gable(kind):
    """A front-gabled roof, 48 pixels across (three tiles). The two planes fall left and right
    from a ridge down the middle, their courses running along it; the right plane is in shade.
    The eave row is the gable end: two bargeboards meeting at the top, plaster under them, a
    small round vent."""
    lit, mid, dark, tex = roof_tex(kind)
    frames = []
    for vr in 'tcb':
        for k, hc in enumerate('lcr'):
            g = grid(16, 16)
            for y in range(16):
                Y = y + 'tcb'.index(vr) * 16
                for x in range(16):
                    X = x + k * 16
                    d = 23 - X if X < 24 else X - 24                    # distance from the ridge
                    c = tex(Y, d)                                     # courses run along the ridge
                    if X >= 24:
                        c = SHADE.get(c, c)
                    if X in (23, 24):
                        c = lit if X == 23 else mid                   # the ridge cap
                    elif X in (22, 25):
                        c = 'm'
                    if X == 0 or X == 47:
                        c = 'm'
                    elif X in (1, 2):
                        c = 'n' if X == 1 else 'U'                    # verge boards
                    elif X in (45, 46):
                        c = 'U' if X == 45 else 'u'
                    if vr == 't' and y == 0:
                        c = 'm'
                    if vr == 'b':
                        edge = (23.5 - abs(X - 23.5)) * 15 / 23.5     # the bargeboards' underside
                        if y > edge + 0.5:
                            c = 'x' if y < edge + 2.5 else 'w'        # the gable, shaded under the boards
                            if X > 34 and (X + y) % 2:
                                c = 'x'
                        elif y > edge - 2.5:
                            c = ('n' if y < edge - 0.5 else 'U') if X < 24 else ('U' if y < edge - 0.5 else 'u')
                        elif y > edge - 3.5:
                            c = 'm'
                        if y == 15 and y > edge + 0.5:
                            c = 'l'
                    g[y][x] = c
            if vr == 'b' and hc == 'c':                               # a round vent in the gable
                for (vx, vy, vc) in ((6, 9, 'm'), (7, 8, 'm'), (8, 8, 'm'), (9, 9, 'm'), (6, 10, 'm'), (9, 10, 'm'),
                                     (7, 11, 'm'), (8, 11, 'm'), (7, 9, 'U'), (8, 9, 'u'), (7, 10, 'u'), (8, 10, 'u')):
                    g[vy][vx] = vc
            frames.append((frame_name(vr, hc), g))
    frames.sort(key=lambda f: ORDER.index(f[0]))
    return frames


def shed(kind):
    """A roof of one slope, falling to the front from a high back edge: a fascia beam along the
    top instead of a ridge, the usual eave at the bottom."""
    lit, mid, dark, tex = roof_tex(kind)
    frames = []
    for vr in 'tcb':
        for hc in 'lcr':
            g = grid(16, 16)
            for y in range(16):
                for x in range(16):
                    c = tex(x, y)
                    if vr == 't':
                        c = {0: 'm', 1: 'n', 2: 'U', 3: 'u', 4: dark}.get(y, c)
                        if y == 5 and (x + y) % 2:
                            c = dark                                  # shadow under the fascia
                    if vr == 'b':
                        c = {12: lit if (x + 1) % 4 else mid, 13: mid if x % 4 else dark, 14: 'm', 15: 'm'}.get(y, c)
                    if hc == 'l':
                        c = {0: 'm', 1: 'n', 2: 'U'}.get(x, c) if vr != 'b' or y < 14 or x == 0 else 'm'
                    if hc == 'r':
                        c = {15: 'm', 14: 'u', 13: 'U'}.get(x, c) if vr != 'b' or y < 14 or x == 15 else 'm'
                    g[y][x] = c
            frames.append((frame_name(vr, hc), g))
    frames.sort(key=lambda f: ORDER.index(f[0]))
    return frames


def wall_timber():
    """An upper floor in timber framing: plaster panels between oak posts and braces, a sill
    beam at the foot that sits on the floor below, the eave's shadow at the top."""
    out = []
    for part in 'lcr':
        g = grid(16, 16)
        for y in range(16):
            for x in range(16):
                if y == 0:
                    c = 'l'
                elif y == 1:
                    c = 'x' if bayer(x, y) < .6 else 'l'
                elif y >= 13:
                    c = {13: 'n', 14: 'U', 15: 'u'}[y]                 # the sill beam
                else:
                    c = 'w' if (x + y) % 11 else 'x'
                    if x in (0, 15) or x == 8:
                        c = 'U' if x != 15 else 'u'                   # posts
                    elif abs((x - 1) - (12 - y) * 0.6) < 0.8 and x < 8:
                        c = 'U'                                       # a brace, left panel
                    elif abs((15 - x) - (12 - y) * 0.6) < 0.8 and x > 8:
                        c = 'u'                                       # and its mirror, in shade
                    elif y == 7:
                        c = 'U' if x not in (0, 8, 15) else c         # the rail across
                g[y][x] = c
        if part == 'l':
            for y in range(16):
                g[y][0] = 'm'
        if part == 'r':
            for y in range(16):
                g[y][15] = 'm'
                if 1 <= y < 13 and g[y][14] in 'wx':
                    g[y][14] = 'x'
        out.append((part, g))
    return out


def window_small():
    rows = [
        "................",
        "................",
        "....mmmmmmmm....",
        "..mmmUnnnnUmmm..",
        "..mVmnLLYLnmQm..",
        "..mVmnLYYUnmQm..",
        "..mdmnUUUUnmQm..",
        "..mVmnYYUOnmQm..",
        "..mVmnLYUOnmQm..",
        "..mmmnnnnnnmmm..",
        "....mUUUUUUm....",
        ".....mmmmmm.....",
        "................",
        "................",
        "................",
        "................",
    ]
    return [('base', [list(r) for r in rows])]


def _porch_roof(x):
    """The porch roof at column x of the porch (0 at its left edge, 48 wide): 8 rows of clay
    with the beam against the wall at the top and a lip at the front."""
    lit, mid, dark, tex = roof_tex('clay')
    col = []
    for y in range(8):
        c = tex(x, y)
        if y == 0:
            c = 'U'
        elif y == 6:
            c = lit if (x + 1) % 4 else mid
        elif y == 7:
            c = 'm'
        col.append(c)
    if x in (0, 47):
        col = ['m'] * 8
    elif x == 1:
        col = ['n'] * 8
    elif x == 46:
        col = ['u'] * 8
    return col


def _deck(x, y):
    """The porch deck at column x of the porch (48 wide) and row y of the ground row: boards
    along the wall, staggered joints, a front edge one board thick."""
    if y >= 12:
        return 'U' if y < 14 else 'u' if y == 14 else 'm'
    r = y % 4
    joint = (x + 7 * (y // 4)) % 12 == 0
    c = 'U' if y == 0 else 'u' if r == 3 or joint else 'q' if r == 0 else 'n'
    if x in (0, 47):
        c = 'm'
    return c


def porch(part):
    """A porch three tiles wide in front of a door, on the ground row: a short lean-to roof in
    the top half of the row above the door's wall row, just under the house's eave and clear of
    the door, two posts, and a deck of boards.

    porch_l and porch_r are 32x48 objects: centred on their tile, each reaches half a tile into
    the middle column, where it carries half the roof, and their own column holds a post and
    the deck. porch_c is the middle of the deck, a 16x16 floor, so whoever walks to the door is
    drawn on top of it."""
    if part == 'c':
        g = grid(16, 16)
        for y in range(16):
            for x in range(16):
                g[y][x] = _deck(16 + x, y)
        return [('base', g)]
    g = grid(32, 48)
    # porch x of each sprite column: porch_l starts half a tile left of the porch, porch_r half
    # a tile left of its own column.
    start = -8 if part == 'l' else 24
    for sx in range(32):
        px = start + sx
        if not 0 <= px < 48:
            continue
        for y, c in enumerate(_porch_roof(px)):
            g[y][sx] = c
        if px < 16 or px >= 32:                                       # the deck under its own column
            for y in range(16):
                g[32 + y][sx] = _deck(px, y)
    post = 2 if part == 'l' else 43                                   # porch x of the post's left edge
    for y in range(8, 43):
        for i, c in enumerate('mnU' if part == 'l' else 'nUm'):
            g[y][post + i - start] = c
        side = post - 1 if part == 'l' else post + 3
        g[y][side - start] = 'm'
    for i, c in enumerate('m444m'):
        g[43][post - 1 + i - start] = c
    return [('base', g)]


def chimney(kind):
    g = grid(16, 24)
    if kind == 'stone':                                               # rough field stones, a flat cap
        for y in range(3, 23):
            for x in range(4, 12):
                k = (x * 5 + (y // 3) * 7) % 6
                c = '4' if k == 0 else '3' if k < 4 else '2'
                if y % 3 == 2 or (x + (y // 3) * 2) % 4 == 0:
                    c = '1' if x > 4 else '2'
                g[y][x] = c
            g[y][3] = g[y][12] = 'm'
        for x in range(2, 14):
            g[2][x] = 'm'
            g[3][x] = '5' if x < 9 else '4'
            g[4][x] = '3' if 3 <= x <= 12 else 'm'
        g[3][2] = g[3][13] = g[4][2] = g[4][13] = 'm'
    elif kind == 'brick':                                             # brick in courses, a clay pot on top
        for y in range(6, 23):
            for x in range(4, 12):
                course = (y - 6) // 2
                c = 'm' if (y - 6) % 2 == 1 and (x + course * 2) % 4 == 0 else 'N' if (y - 6) % 2 == 0 else 'M'
                if x == 4:
                    c = 'q' if c != 'm' else c
                g[y][x] = c
            g[y][3] = g[y][12] = 'm'
        for x in range(3, 13):
            g[5][x] = 'm'
            g[6][x] = '3' if x not in (3, 12) else 'm'
        for y in range(1, 5):                                         # the pot
            for x in range(6, 10):
                g[y][x] = 'q' if x == 6 else 'N' if x < 9 else 'M'
            g[y][5] = g[y][10] = 'm'
        for x in range(5, 11):
            g[0][x] = 'm'
    else:                                                             # a stovepipe with a hat
        for y in range(4, 23):
            g[y][7], g[y][8] = '4', '2'
            g[y][6] = g[y][9] = 'm'
        for x in range(4, 12):
            g[2][x] = 'm'
            g[3][x] = '3' if x < 8 else '2'
        g[3][4] = g[3][11] = 'm'
        g[4][5:11] = list('m2112m')
    for x in range(3, 13):                                            # where it meets the roof
        g[23][x] = 'm'
    return [('base', g)]


def sprites():
    out = []
    for kind, name in (('clay', 'roof_red'), ('slate', 'roof_blue'), ('thatch', 'roof_thatch'), ('grey', 'roof_slate')):
        out.append((STRUCTURES, sprite_text(f'{name}_gable', 16, 16, gable(kind),
                                            'A roof with its ridge toward the viewer, three tiles wide: frames as roof_red; the eave row is the gable (tools/art/houses.py).')))
    out.append((STRUCTURES, sprite_text('roof_shed', 16, 16, shed('shingle'), 'A one-slope roof of oak shingles, high at the back: frames as roof_red.')))
    out.append((STRUCTURES, sprite_text('roof_red_shed', 16, 16, shed('clay'), 'A one-slope clay roof, high at the back: frames as roof_red.')))
    out.append((STRUCTURES, sprite_text('wall_timber', 16, 16, wall_timber(), 'A timber-framed upper floor, a sill beam at its foot: frames l c r.')))
    out.append((STRUCTURES, sprite_text('window_small', 16, 16, window_small(), 'A small upper window with shutters.')))
    for part in 'lcr':
        out.append((STRUCTURES, sprite_text(f'porch_{part}', *((16, 16) if part == 'c' else (32, 48)), porch(part), 'A porch before a door, on the ground row, its roof under the eave and clear of the door: l c r.')))
    for kind in ('stone', 'brick', 'pipe'):
        out.append((STRUCTURES, sprite_text(f'chimney_{kind}', 16, 24, chimney(kind))))
    return out
