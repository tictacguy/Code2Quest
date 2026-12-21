"""Saltmere, the family's island: the lighthouse they live in, inside and out, and the island's
pieces. Light from the top left, outlines in ink, the palette of the rest of the town art.

Inside, every floor of the lighthouse is the same round room, 15x11 tiles (240x176 pixels),
drawn as two big pieces over a 15x11 grid whose corners outside the circle are `lh_void`:

  lh_<floor>_top   240x32, rows 0-1: the inner face of the round wall, its windows; anchored on
                   the tile (7, 1). Everyone in the room stands in front of it.
  lh_<floor>_low   240x144, rows 2-10: the wall's sides and the near band; anchored on (7, 10).
                   The living floor's has the way out at (7, 10).

  floors: living (ground floor), sleep (the bedrooms), attic (the neglected top)

Outside: the lighthouse as on the title (grey stone banded red, red dome, lit lantern) in three
16-wide pieces, the grandfather's grave, the old jetty, the boat under its tarp and without it,
the shed's doors. Inside: the wardrobe, the grandfather's door whole and broken.
Standard library only."""
import math

import scenery
from common import bayer, grid, sprite_text

OUT = 'assets/sprites/tiles/saltmere.sprite'
TW, TH = 15, 11                    # the round room in tiles
RW, RH = TW * 16, TH * 16
CX, CY = RW // 2, RH // 2 + 4      # centre of the wall's ellipse
ORX, ORY = RW // 2 - 1, CY - 4     # outside of the wall
IRX, IRY = ORX - 8, CY - 10        # inside of the wall's top (the cap is between)
FACE = 20                          # how far the inner face hangs down, at the back


def speck(x, y, seed):
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff


def put(g, x, y, c):
    if 0 <= y < len(g) and 0 <= x < len(g[0]) and c != '.':
        g[y][x] = c


def ell(x, y, rx, ry):
    return ((x - CX) / rx) ** 2 + ((y - CY) / ry) ** 2


def face_top(x):
    """Where the wall's inner face starts (the cap's inner edge) at column x, and how deep it
    hangs: full at the back, nothing at the sides."""
    u = (x - CX) / IRX
    if abs(u) >= 1:
        return None, 0
    s = math.sqrt(1 - u * u)
    return CY - IRY * s, FACE * s ** 1.4


FLOORS = {
    # wall face: (upper key, lower key, trim), windows at these x, how the windows look
    'living': dict(upper='w', shade='x', lower='U', lower_shade='u', trim='n', windows=(56, 184), glass='c'),
    'sleep': dict(upper='w', shade='x', lower='V', lower_shade='Q', trim='4', windows=(48, 192), glass='b'),
    'attic': dict(upper='U', shade='u', lower='U', lower_shade='u', trim='u', windows=(120,), glass='C'),
}


def ring(floor, door=False):
    """The whole round wall of a floor, 176x144."""
    f = FLOORS[floor]
    g = grid(RW, RH)
    for y in range(RH):
        for x in range(RW):
            o = ell(x, y, ORX, ORY)
            i = ell(x, y, IRX, IRY)
            if o > 1:
                g[y][x] = 'K'                                         # outside the tower
            elif i > 1:                                               # the cap: the top of a thick wall
                c = '4' if speck(x // 3, y // 2, 3) > 0.2 else '3'
                if o > 0.93:
                    c = '2'
                if i < 1.06:
                    c = 'm' if y > CY else '5'
                if (x * 7 + y * 3) % 23 == 0:
                    c = '3'                                           # joints between the stones
                g[y][x] = c
    for x in range(RW):                                               # the inner face, at the back
        top, depth = face_top(x)
        if top is None or depth < 1:
            continue
        y0 = int(math.ceil(top)) + 1
        y1 = int(top + depth)
        u = (x - CX) / IRX
        for y in range(y0, y1 + 1):
            if g[y][x] not in '.':
                continue
            v = (y - y0) / max(1, y1 - y0)
            side = abs(u) > 0.62 + bayer(x, y) * 0.2                  # the face turns away: darker
            if floor == 'attic':
                c = f['shade'] if (x // 6) % 2 or side else f['upper']   # bare boards
                if (x % 6) == 0:
                    c = 'u'
            elif v < 0.55:
                c = f['shade'] if side else f['upper']
                if speck(x, y, 7) > 0.97:
                    c = f['shade']
            else:
                c = f['lower_shade'] if side or (x % 5 == 0) else f['lower']
            if abs(v - 0.55) < 0.05 and floor != 'attic':
                c = f['trim']                                         # a rail along the wall
            g[y][x] = c
        put(g, x, y1 + 1, 'm')                                        # where the face meets the floor
        if y1 + 2 < RH and g[y1 + 2][x] == '.' and depth > 4:
            put(g, x, y1 + 2, '.')
    for wx in f['windows']:                                           # arched windows
        top, depth = face_top(wx)
        y0 = int(top) + 2
        h = int(depth * 0.62)
        for y in range(y0, y0 + h):
            for x in range(wx - 5, wx + 6):
                d = abs(x - wx)
                arch = y0 + 3 - int(math.sqrt(max(0, 25 - d * d)) * 0.6)
                if y < arch:
                    continue
                edge = d == 5 or y == y0 + h - 1 or y == arch
                c = 'm' if edge else f['glass']
                if not edge and (x == wx or y == y0 + h // 2):
                    c = f['trim']                                     # glazing bars
                if not edge and c == f['glass'] and (x - wx) < -1 and y < y0 + 5:
                    c = 'C' if f['glass'] != 'C' else 'W'
                g[y][x] = c
        for x in range(wx - 6, wx + 7):                               # the sill
            put(g, x, y0 + h, '5'); put(g, x, y0 + h + 1, '3')
    if floor == 'sleep':
        for wx in f['windows']:                                       # curtains
            top, depth = face_top(wx)
            y0 = int(top) + 2
            for y in range(y0, y0 + int(depth * 0.6)):
                for x in (wx - 7, wx - 6, wx + 6, wx + 7):
                    put(g, x, y, 'R' if x in (wx - 7, wx + 6) else 'r')
    if floor == 'attic':
        for k in range(-3, 4):                                        # rafters from the middle
            x = CX + k * 22
            top, depth = face_top(x)
            if top is None:
                continue
            for y in range(int(top) - 2, int(top + depth) + 1):
                put(g, x, y, 'n'); put(g, x + 1, y, 'U'); put(g, x + 2, y, 'u')
        for cx_, cy_ in ((40, 36), (200, 34)):                        # cobwebs in the corners
            for a in range(5):
                ang = math.pi * (0.15 + a * 0.17)
                for r in range(2, 12):
                    put(g, int(cx_ + math.cos(ang) * r * (1 if cx_ < CX else -1)), int(cy_ - 14 + math.sin(ang) * r), '4')
            for r in (5, 9):
                for t in range(10):
                    ang = math.pi * (0.15 + t * 0.07)
                    put(g, int(cx_ + math.cos(ang) * r * (1 if cx_ < CX else -1)), int(cy_ - 14 + math.sin(ang) * r), '3')
    if door:                                                          # the way out, at the bottom middle
        dx0 = (TW // 2) * 16
        for y in range(RH - 18, RH):
            for x in range(dx0, dx0 + 16):
                g[y][x] = 'm' if x in (dx0, dx0 + 15) else '.'
        for x in range(dx0 + 1, dx0 + 15):                            # a worn stone sill
            put(g, x, RH - 3, '4'); put(g, x, RH - 2, '3'); put(g, x, RH - 1, '2')
    return g


def ring_pieces(floor, door=False):
    g = ring(floor, door)
    return g[:32], g[32:]


def walkable(floor):
    """The room's cells as text rows: '.' where the floor shows (walkable), '#' under the wall,
    'K' outside the circle. A cell is floor when the ring covers less than a quarter of it; the
    last row is the near wall, cut away so the room shows, and blocks but for the living floor's
    door at (7, 10)."""
    g = ring(floor, door=floor == 'living')
    rows = []
    for ty in range(TH):
        row = ''
        for tx in range(TW):
            px = [g[ty * 16 + y][tx * 16 + x] for y in range(16) for x in range(16)]
            solid = sum(c != '.' for c in px)
            row += '.' if solid < 64 else 'K' if all(c == 'K' for c in px) else '#'
        rows.append(row)
    rows[-1] = ''.join('K' if c == 'K' else '#' for c in rows[-1])
    if floor == 'living':
        rows[-1] = rows[-1][:7] + '.' + rows[-1][8:]
    return rows


def void():
    return grid(16, 16, 'K')


def rows_to(g, x0, y0, rows):
    for dy, r in enumerate(rows):
        for dx, c in enumerate(r):
            put(g, x0 + dx, y0 + dy, c)


def ink(g, key='m'):
    """Outline: every empty pixel beside a drawn one."""
    h, w = len(g), len(g[0])
    out = [r[:] for r in g]
    for y in range(h):
        for x in range(w):
            if g[y][x] == '.' and any(0 <= x + dx < w and 0 <= y + dy < h and g[y + dy][x + dx] != '.'
                                      for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                out[y][x] = key
    return out


# ---- outside --------------------------------------------------------------------------------

def lighthouse():
    """The lighthouse as on the title: grey stone banded red, a railed gallery, the lit lantern,
    a red dome; on a footing of rough stones, the door at the bottom middle. 48x112, cut into
    three 16-wide pieces. Light from the top left."""
    w, h = 48, 112
    g = grid(w, h)
    cx = 24
    top, bottom = 30, 100
    for y in range(top, bottom):
        t = (y - top) / (bottom - top)
        half = 13 + t * 6
        band = ((y - top) // 12) % 2 == 1
        for x in range(int(cx - half), int(cx + half) + 1):
            u = (x - cx) / half
            if band:
                c = 'R' if u < -0.25 else 'r' if u < 0.6 else 'u'
            else:
                c = '4' if u < -0.35 else '3' if u < 0.5 else '2'
                if (y + (x // 5) * 3) % 6 == 0 and abs(u) < 0.9:
                    c = '2' if u < 0.5 else '1'                       # courses of stone
            g[y][x] = c
        g[y][int(cx - half) - 1] = 'K'
        g[y][int(cx + half) + 1] = 'K'
    for wy in (46, 70):                                               # windows, lit from inside
        for y in range(wy, wy + 6):
            for x in (cx - 2, cx - 1, cx, cx + 1):
                g[y][x] = 'K' if y in (wy, wy + 5) or x in (cx - 2, cx + 1) else 'Y'
    for y in range(86, bottom):                                       # the door, arched, with a step
        for x in range(cx - 5, cx + 6):
            d = abs(x - cx + 0.5)
            if y < 86 + 4 - int(math.sqrt(max(0, 25 - d * d)) * 0.8):
                continue
            edge = d > 4.5 or y == 86
            g[y][x] = 'K' if edge else ('n' if x < cx - 2 else 'U' if x < cx + 3 else 'u')
            if not edge and (x - cx) % 3 == 0:
                g[y][x] = 'u'
        g[y][cx + 3] = 'Y' if y == 94 else g[y][cx + 3]
    for x in range(cx - 7, cx + 8):                                   # the step
        g[bottom][x] = '4' if x < cx + 2 else '3'
        g[bottom + 1][x] = '2'
    for y in range(bottom, h):                                        # the footing: rough stones
        half = min(23, 21 + (y - bottom) // 3)
        for x in range(cx - half, cx + half + 1):
            if g[y][x] != '.':
                continue
            u = (x - cx) / half
            stone = ((x + (y // 4) * 5) // 7 + y // 4) % 3
            c = '3' if u < -0.2 else '2'
            if stone == 0:
                c = '4' if u < 0 else '3'
            if (x + (y // 4) * 5) % 7 == 0 or y % 4 == 0:
                c = '1'
            g[y][x] = c
    for x in range(4, 44):                                            # grass at the foot of the footing
        if speck(x, 3, 4) > 0.4:
            g[h - 1][x] = 'h' if speck(x, 4, 4) > 0.5 else 'G'
            if speck(x, 5, 4) > 0.6:
                g[h - 2][x] = 'h'
    for x in range(cx - 18, cx + 19):                                 # the gallery
        g[top - 1][x] = 'K'
        g[top - 2][x] = '4' if x < cx else '3'
        g[top - 3][x] = 'K' if x in (cx - 18, cx + 18) else '.'
        if x % 3 == 0:
            g[top - 4][x] = 'K'; g[top - 3][x] = 'K'
    for x in range(cx - 18, cx + 19):
        g[top - 5][x] = 'K'
    for y in range(top - 15, top - 5):                                # the lantern, lit
        for x in range(cx - 8, cx + 9):
            d = abs(x - cx)
            c = 'W' if d < 3 and top - 13 < y < top - 7 else 'L' if d < 6 else 'Y'
            if d in (8,) or x == cx - 4 or x == cx + 4:
                c = 'K'                                               # mullions
            g[y][x] = c
    for y, half in ((top - 16, 10), (top - 17, 9), (top - 18, 8), (top - 19, 7), (top - 20, 6),
                    (top - 21, 5), (top - 22, 4), (top - 23, 3), (top - 24, 2)):
        for x in range(cx - half, cx + half + 1):
            g[y][x] = 'K' if abs(x - cx) == half else 'R' if x < cx - 1 else 'r'
    for y in range(top - 28, top - 24):
        g[y][cx] = 'K'
    g[top - 29][cx] = 'Y'
    return g


def thirds(g):
    return [[r[i * 16:(i + 1) * 16] for r in g] for i in range(3)]


def grave():
    """The grandfather's grave: a weathered headstone with an anchor cut in it, a cairn of
    beach pebbles at its foot and sea pinks. 16x24."""
    g = grid(16, 24)
    for y in range(2, 21):
        for x in range(3, 13):
            d = abs(x - 7.5)
            if y < 6 and (y - 2) * 2 + 1 < (5 - d) * 1.6 - 3 + 4:
                if (x - 7.5) ** 2 + ((y - 7) * 1.2) ** 2 > 30:
                    continue
            c = '4' if x < 6 else '3' if x < 11 else '2'
            if speck(x, y, 5) > 0.88:
                c = '2'
            g[y][x] = c
    rows_to(g, 6, 7, ['.mm.', '..m.', 'mmmm', '..m.', 'm.mm', '.mm.'])          # an anchor
    for x in range(5, 11):                                            # the worn name
        if x % 2:
            g[15][x] = '2'
    for x, y in ((4, 4), (5, 3), (11, 9), (12, 12)):                  # lichen
        g[y][x] = 'G'
    g = ink(g, 'm')
    for x, y, c in ((2, 22, '3'), (4, 22, '4'), (3, 21, '4'), (12, 22, '3'), (13, 21, '4'),
                    (11, 22, '5'), (6, 22, '4'), (9, 22, '3')):       # pebbles
        g[y][x] = c
    for x, y in ((1, 21), (14, 20), (13, 23)):                        # sea pinks
        g[y][x] = 'P'; g[y - 1][x] = 'v'
        g[y + 1 if y < 23 else y][x] = 'G'
    return g


CLIFF_ROCKS = [(4, 1, 12, 21), (17, 7, 9, 23), (29, 2, 11, 20), (42, 9, 10, 22), (55, 3, 11, 21),
               (9, 17, 11, 33), (24, 20, 9, 33), (37, 15, 12, 33), (51, 19, 10, 33), (62, 22, 7, 33)]


def cliff_strip(seed=5):
    """The cliff's rock, two tiles high and 64 wide, drawn like the story's rocks (rounded
    masses with facets, grain, cracks and moss on the tops) and wrapping sideways: as ground the
    engine samples it by world pixel, so a face of any width shows no repeat every tile. Light
    from the top left."""
    items = [(cx + k * 64, ty, hw, bot) for k in (-1, 0, 1) for cx, ty, hw, bot in CLIFF_ROCKS]
    g, _ = scenery.rocks_textured(64, 32, items, seed, light=(-0.6, -0.8), ramp='m1234', cracks=14)
    return [[c if c != '.' else 'm' for c in r] for r in g]


def cliff(foot=False):
    """A cliff face below a raised ledge, 64x16 ground: the top course with the ledge's grass
    lipping over (`cliff_face`), or the bottom course with rubble at its foot (`cliff_foot`)."""
    strip = cliff_strip()
    g = [r[:] for r in (strip[16:] if foot else strip[:16])]
    if not foot:                                                      # the ledge's grass lips over
        for x in range(64):
            g[0][x] = 'h'
            g[1][x] = 'G'
            if speck(x, 0, 3) > 0.45:
                g[2][x] = 'G'
                if speck(x, 1, 3) > 0.6:
                    g[3][x] = 'g'
    else:                                                             # rubble at the foot
        for x in range(64):
            g[15][x] = 'm'
            if speck(x, 2, 7) > 0.55:
                g[14][x] = '3' if speck(x, 4, 7) > 0.5 else '2'
                g[15][x] = '1'
    return g


def cliff_end(side):
    """Where the cliff ends, 16x32, both courses: the rock rounds off over the sand on the `w`
    or `e` side, the ledge's grass on top. An object on the foot's tile, with sand under it."""
    strip = cliff_strip()
    g = grid(16, 32)
    for y in range(32):
        reach = 16 if y < 4 else int(16 - 9 * ((y - 4) / 28) ** 0.7)       # the end slopes away downhill
        for k in range(reach):
            x = 15 - k if side == 'w' else k
            g[y][x] = strip[y][(x + (0 if side == 'w' else 48)) % 64]
        edge = 16 - reach
        x = edge if side == 'w' else 15 - edge
        if 0 <= x < 16:
            g[y][x] = 'm'
    for x in range(16):
        if g[0][x] != '.':
            g[0][x] = 'h'; g[1][x] = 'G'
            if speck(x, 0, 3) > 0.45:
                g[2][x] = 'G'
    return g


def cliff_stairs():
    """Steps cut into the cliff, 16x16, repeating up the face: worn treads lit at the lip,
    between cheeks of the same rock as the face."""
    a = cliff_strip()
    g = grid(16, 16)
    for y in range(16):
        for x in range(16):
            if x < 3 or x > 12:
                c = a[y][x + 20]
                if x in (0, 3, 12, 15):
                    c = 'm' if x in (0, 15) else 'K'               # cut into the rock
            else:
                k = (y + (1 if speck(x // 3, y // 4, 9) > 0.7 else 0)) % 4   # treads, not ruled lines
                c = '4' if k == 0 else '3' if k == 1 else '2' if k == 2 else 'm'
                if k in (1, 2) and speck(x, y, 10) > 0.85:
                    c = '2' if k == 1 else '1'                        # grain and wear
                if k == 0 and x in (4, 11):
                    c = '3'
            g[y][x] = c
    return g


def cliff_side(side):
    """The ledge's edge where it runs north-south: a rim of the same rock dropping away on one
    side of a grass tile. 16x16, transparent over the grass; repeats down the edge."""
    a = cliff_strip(9)
    g = grid(16, 16)
    for y in range(16):
        width = 5 + int(1.5 * math.sin(y / 2.5))
        for k in range(width):
            x = k if side == 'w' else 15 - k
            src = a[(y + 4) % 32 if (y + 4) < 32 else 0][(k * 2 + 3) % 16]
            g[y][x] = src if src != '.' else '1'
        x = width if side == 'w' else 15 - width
        g[y][x] = 'h' if y % 3 else 'G'
    return g


def shed_doors():
    """The shed's double doors, 16x24, standing on the bottom of the wall tile like `door`:
    weathered planks, iron hinges, the right leaf ajar on the dark inside."""
    g = grid(16, 24)
    for y in range(4, 24):
        for x in range(1, 15):
            if x < 8:
                c = 'U' if x % 3 else 'u'
                if y in (8, 18):
                    c = '2'                                           # hinge straps
            elif x < 10:
                c = 'K'
            else:
                c = 'U' if x % 3 else 'u'
                if y in (9, 19):
                    c = '2'
            g[y][x] = c
    for x in range(0, 16):
        g[3][x] = 'u'; g[2][x] = 'n'
    for y in range(2, 24):
        g[y][0] = 'u'; g[y][15] = 'u'
    return g


def boat_tarp():
    """The grandfather's boat on its chocks, under a grey tarp lashed with rope; the bow peeks
    out on the right. 48x24, cut into three pieces."""
    g = grid(48, 24)
    for x in range(2, 46):                                            # the hull under the tarp
        u = (x - 24) / 22
        top = 6 + int(4 * u * u)
        bottom = 20 - int(3 * u * u * u * u)
        for y in range(top, bottom):
            v = (y - top) / max(1, bottom - top)
            c = '4' if v < 0.3 and x < 30 else '3' if v < 0.7 else '2'
            if (x + y * 2) % 13 == 0:
                c = '2'                                               # folds
            g[y][x] = c
    for x in range(40, 47):                                           # the bow
        for y in range(9, 18):
            if (x - 40) * 1.2 < 18 - y and g[y][x] in '.234':
                g[y][x] = 'n' if y < 12 else 'U'
    for rx in (12, 24, 36):                                           # rope lashings
        for y in range(4, 21):
            if g[y][rx] != '.':
                g[y][rx] = 'u' if y % 2 else 'n'
    for x in (8, 38):                                                 # the chocks
        for y in range(19, 24):
            for dx in range(-2, 3):
                g[y][x + dx] = 'U' if dx < 1 else 'u'
    return ink(g, 'm')


def door_gramps(broken=False):
    """The grandfather's door, 16x24 like `door`: oak planks banded in iron with a lock plate,
    shut fast. Broken: split down the middle, the lock torn off, one panel hanging, splinters on
    the sill, the dark room behind."""
    g = grid(16, 24)
    for y in range(2, 24):
        for x in range(1, 15):
            edge = x in (1, 14) or y == 2
            c = 'm' if edge else ('n' if x < 4 else 'U' if x < 11 else 'u')
            if not edge and x in (5, 9):
                c = 'u'
            if not edge and y in (7, 17):
                c = '2'                                               # iron bands
            g[y][x] = c
    for x in range(0, 16):
        g[1][x] = 'u'; g[0][x] = 'n' if x < 12 else 'U'
    if not broken:
        rows_to(g, 10, 11, ['44', '4m', '44'])                        # lock plate and keyhole
        return g
    for y in range(3, 23):                                            # the dark room through the split
        for x in range(4, 12):
            if abs(x - 8 + (y % 5 - 2) * 0.6) < 2.2 + (y > 12) * 1.5:
                g[y][x] = 'K'
    for y in range(10, 22):                                           # a panel hanging askew
        x = 11 + (y - 10) // 4
        g[y][x] = 'n'; g[y][x + 1] = 'U'
    for x, y in ((3, 23), (6, 22), (12, 23), (9, 23), (14, 22)):      # splinters
        g[y][x] = 'n'
    g[12][10] = 'K'; g[11][10] = 'K'                                  # where the lock was
    return g


def wardrobe(open_=False):
    """A tall oak wardrobe, 16x32. Open: the doors swung wide and the grandfather's old coat
    and clothes hanging inside."""
    g = grid(16, 32)
    for y in range(2, 31):
        for x in range(1, 15):
            c = 'n' if x < 4 else 'U' if x < 12 else 'u'
            if y in (2, 3):
                c = 'n' if x < 12 else 'U'                            # the cornice
            if x == 8 and 4 < y < 29:
                c = 'u'
            g[y][x] = c
    for x in range(2, 14):
        g[30][x] = 'u'
    g[16][6] = 'Y'; g[16][10] = 'Y'                                   # handles
    if open_:
        for y in range(5, 29):                                        # the inside, dark, and the clothes
            for x in range(3, 13):
                g[y][x] = 'K'
        for x in range(3, 13):
            g[6][x] = '3'                                             # the rail
        for y in range(7, 26):                                        # a long sea coat
            for x in range(4, 9):
                if y < 9 and x in (4, 8):
                    continue
                g[y][x] = 'B' if x < 6 else 'b'
            g[y][6] = 'Y' if y % 4 == 0 and y < 20 else g[y][6]
        for y in range(7, 18):                                        # a shirt
            for x in range(9, 12):
                g[y][x] = 'w' if x < 11 else 'x'
        for y in range(4, 30):                                        # the doors open wide
            g[y][0] = 'U'; g[y][15] = 'u'
    return ink(g, 'm')


def table_broken():
    """The table thrown over on the floor, two legs up, a leg broken off. 16x16."""
    g = grid(16, 16)
    for y in range(7, 14):
        for x in range(1, 15):
            if y - 7 < (x - 1) * 0.6 + 3:
                g[y][x] = 'n' if y < 9 else 'U' if y < 12 else 'u'
    for x, y0, y1 in ((3, 1, 8), (12, 3, 10)):                        # the legs, up
        for y in range(y0, y1):
            g[y][x] = 'U'; g[y][x + 1] = 'u'
    for x in range(6, 11):                                            # the broken leg on the floor
        g[14][x] = 'U'
    g[14][11] = 'n'
    return ink(g, 'm')


def chair_broken():
    """A chair on its side, its back snapped. 16x16."""
    g = grid(16, 16)
    for x in range(3, 13):
        g[10][x] = 'n'; g[11][x] = 'U'
    for x in (4, 11):
        for y in range(4, 10):
            g[y][x] = 'U'
    for y in range(12, 15):
        g[y][3] = 'u'; g[y][12] = 'u'
    for i in range(5):                                                # the back, split
        g[13 - i][13 + (i > 2)] = 'U'
    g[14][6] = 'n'; g[14][7] = 'U'
    return ink(g, 'm')


def crockery_broken():
    """Plates broken on the floor, walked over: shards of white and blue. 16x16."""
    g = grid(16, 16)
    for x, y, c in ((3, 6, 'W'), (4, 6, '5'), (4, 7, 'c'), (9, 4, 'W'), (10, 4, 'W'), (10, 5, 'c'),
                    (12, 10, '5'), (13, 10, 'W'), (6, 11, 'W'), (7, 11, 'c'), (7, 12, '5'),
                    (2, 13, '5'), (11, 13, 'W'), (8, 8, '4')):
        g[y][x] = c
    return g


def hearth_round():
    """The living floor's hearth, built against the round wall: a stone chimney breast with a
    fire, 32x40, standing on its tile and rising into the wall above. Frames f0 f1 f2."""
    frames = []
    for f in range(3):
        g = grid(32, 40)
        for y in range(0, 40):
            for x in range(2, 30):
                half = 11 if y < 18 else 14
                if abs(x - 16) > half:
                    continue
                u = (x - 16) / half
                c = '4' if u < -0.4 else '3' if u < 0.5 else '2'
                if (x + (y // 4) * 5) % 8 == 0 or y % 4 == 0:
                    c = '1' if u > 0 else '2'
                g[y][x] = c
        for x in range(2, 30):                                        # the mantel
            g[18][x] = 'n'; g[19][x] = 'U'; g[20][x] = 'u'
        for y in range(24, 40):                                       # the firebox
            for x in range(8, 24):
                g[y][x] = 'K' if y < 37 else '1'
        for i, (x, base) in enumerate(((11, 37), (14, 36), (17, 36), (20, 37))):   # flames
            hgt = 6 + (i + f) % 3 * 2
            for k in range(hgt):
                xx = x + (1 if (k + f) % 3 == 0 else 0) - (1 if k > hgt - 3 else 0)
                g[base - k][xx] = 'L' if k < 2 else 'O' if k < hgt - 2 else 'o'
                if k < hgt - 3:
                    g[base - k][xx + 1] = 'Y' if k < 3 else 'O'
        for x in range(9, 23):                                        # logs
            g[38][x] = 'U' if x % 4 else 'u'
        rows_to(g, 6, 13, ['..W.', '.WW5'])                           # a pot and a jug on the mantel
        rows_to(g, 22, 14, ['M', 'N'])
        frames.append((f'f{f}', ink(g, 'm')))
    return frames


def dust_sheet():
    """Old furniture under a dust sheet in the attic, 16x24."""
    g = grid(16, 24)
    for y in range(3, 23):
        for x in range(1, 15):
            u = (x - 7.5) / 7
            if y < 6 and abs(u) > (y - 2) / 4:
                continue
            c = '5' if u < -0.3 else '4' if u < 0.5 else '3'
            if (x * 2 + y) % 11 == 0:
                c = '3'
            g[y][x] = c
    for x in range(2, 14):
        g[22][x] = '3' if x % 3 else '2'
    return ink(g, 'm')


def sea_chest():
    """The grandfather's sea chest in the attic, dusty, iron bound. 16x16."""
    g = grid(16, 16)
    for y in range(4, 15):
        for x in range(1, 15):
            c = 'U' if y > 7 else 'n'
            if x in (4, 11):
                c = '2'
            if y == 8:
                c = 'u'
            g[y][x] = c
    for x in range(2, 14):
        g[3][x] = 'n'
    g[9][7] = 'Y'; g[9][8] = 'Y'; g[10][7] = 'y'
    for x in range(2, 13, 3):
        g[4][x] = '4'                                                 # dust on the lid
    return ink(g, 'm')


def sprites():
    out = []
    for floor in FLOORS:
        top, low = ring_pieces(floor, door=floor == 'living')
        out.append((OUT, sprite_text(f'lh_{floor}_top', RW, 32, [('base', top)],
                                     f'The lighthouse, {floor} floor: the back of the round wall, rows 0-1 (tools/art/saltmere.py).')))
        out.append((OUT, sprite_text(f'lh_{floor}_low', RW, RH - 32, [('base', low)],
                                     f'The lighthouse, {floor} floor: the sides and the near band of the round wall, rows 2-10.')))
    out.append((OUT, sprite_text('lh_void', 16, 16, [('base', void())], 'Outside the round room: nothing.')))
    out.append((OUT, sprite_text('lh_hearth', 32, 40, hearth_round(), 'The living floor hearth against the round wall, fire f0 f1 f2.')))
    for name, part in zip(('lighthouse_l', 'lighthouse_door', 'lighthouse_r'), thirds(lighthouse())):
        out.append((OUT, sprite_text(name, 16, 112, [('base', part)], 'The lighthouse, a third of it (48x112 in all).')))
    for name, part in zip(('boat_tarp_l', 'boat_tarp_c', 'boat_tarp_r'), thirds(boat_tarp())):
        out.append((OUT, sprite_text(name, 16, 24, [('base', part)], 'The boat under its tarp, a third of it (48x24).')))
    out += [
        (OUT, sprite_text('grave_gramps', 16, 24, [('base', grave())], "The grandfather's grave.")),
        (OUT, sprite_text('cliff_face', 64, 16, [('base', cliff())], 'Cliff face under a ledge, grass lipping over; ground, 64 wide, so it does not repeat by tile.')),
        (OUT, sprite_text('cliff_foot', 64, 16, [('base', cliff(True))], 'Cliff face, the bottom course with rubble at its foot; ground, 64 wide.')),
        (OUT, sprite_text('cliff_end_w', 16, 32, [('base', cliff_end('w'))], "The cliff's west end over the sand, both courses.")),
        (OUT, sprite_text('cliff_end_e', 16, 32, [('base', cliff_end('e'))], "The cliff's east end over the sand, both courses.")),
        (OUT, sprite_text('cliff_stairs', 16, 16, [('base', cliff_stairs())], 'Steps cut into the cliff; repeats up the face.')),
        (OUT, sprite_text('cliff_side_w', 16, 16, [('base', cliff_side('w'))], "The ledge's west edge.")),
        (OUT, sprite_text('cliff_side_e', 16, 16, [('base', cliff_side('e'))], "The ledge's east edge.")),
        (OUT, sprite_text('shed_doors', 16, 24, [('base', shed_doors())], "The shed's doors, one ajar.")),
        (OUT, sprite_text('door_gramps', 16, 24, [('base', door_gramps())], "The grandfather's door, locked.")),
        (OUT, sprite_text('door_gramps_broken', 16, 24, [('base', door_gramps(True))], "The grandfather's door, broken in.")),
        (OUT, sprite_text('wardrobe', 16, 32, [('base', wardrobe())], 'A tall oak wardrobe, shut.')),
        (OUT, sprite_text('wardrobe_open', 16, 32, [('base', wardrobe(True))], "The wardrobe open: the grandfather's clothes.")),
        (OUT, sprite_text('table_broken', 16, 16, [('base', table_broken())], 'A table thrown over.')),
        (OUT, sprite_text('chair_broken', 16, 16, [('base', chair_broken())], 'A chair on its side, broken.')),
        (OUT, sprite_text('crockery_broken', 16, 16, [('base', crockery_broken())], 'Broken plates on the floor.')),
        (OUT, sprite_text('dust_sheet', 16, 24, [('base', dust_sheet())], 'Furniture under a dust sheet.')),
        (OUT, sprite_text('sea_chest', 16, 16, [('base', sea_chest())], "The grandfather's sea chest.")),
    ]
    return out
