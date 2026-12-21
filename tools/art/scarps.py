"""Scarps: the edges of raised ground, for maps on more than one level (Saltmere's terraces,
Thornwick's slopes, the Vale). One set of pieces in two skins, `earth` (soil under grass) and
`rock` (the cliff's rounded stones), named scarp_<skin>_<piece>. Light from the top left.

A level is a block of grass cells. Its edges are drawn like this:

  s          the face below the level's south edge: a ground tile on the row under the level,
             64 wide so the engine draws it by world pixel and it never repeats every tile.
             The level's grass lips over its top. Blocks.
  n, w, e    the rim on the level's own edge cells, north, west and east: transparent over the
             grass. Block.
  nw, ne     the level's outer corners on the north, on its corner cells. Block.
  in_nw, in_ne   inner corners on the north: on a level cell whose only lower neighbour is the
             one on that diagonal. A small piece joining the rims; walkable.
  sw, se     drawn over the face's end cells, under the level's west and east edge columns:
             the side rim comes down the face's end. Block.
  in_sw, in_se   drawn over a face cell whose west (east) neighbour is the level, where the
             face meets a level that comes further south: the crease in the corner. Block.
  stairs     steps cut into the face, a ground tile on the face's row, walkable;
  stairs_l, stairs_r   the same two tiles wide.

  scarp_shade, scarp_shade_sand   the shade a face casts on the row under it, on grass or on
             sand: floors, walkable, for every cell under a face (not under stairs).

Levels stack: a level's face can sit on another level's grass, even on the row right under
that level's own face. Standard library only."""
import math

import scenery
from common import PNoise, bayer, grid, sprite_text

OUT = 'assets/sprites/tiles/scarps.sprite'
SKINS = ('earth', 'rock')


def speck(x, y, seed):
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff


def earth_face():
    """Soil in layers under the grass, 64x16, wrapping sideways: lit toward the top, bands of
    darker earth, pebbles, a root or two hanging, the foot in shade."""
    tex = PNoise(64, 8, 41)
    band = PNoise(64, 16, 42)
    g = grid(64, 16)
    for y in range(16):
        for x in range(64):
            v = 0.95 - y / 20 + (tex(x, y * 2) - 0.5) * 0.35
            stratum = (y + band(x, 0) * 5) % 5
            if stratum < 0.9:
                v -= 0.25                                             # a darker layer
            g[y][x] = scenery_ramp(v, x, y, [0.25, 0.45, 0.65, 0.85], 'uUzXZ')
            if speck(x, y, 43) > 0.975 and 4 < y < 14:
                g[y][x] = 'u'                                         # a pebble, lit on top
                if y > 0 and speck(x, y, 44) > 0.4:
                    g[y - 1][x] = 'Z'
    for x in range(64):                                               # roots hanging under the lip
        if speck(x, 0, 45) > 0.9:
            for y in range(3, 3 + int(speck(x, 1, 45) * 6)):
                g[y][x] = 'u'
    for x in range(64):
        g[15][x] = 'u' if speck(x, 15, 46) > 0.3 else 'K'             # the crease at its foot
        if bayer(x, 14) < 0.5:
            g[14][x] = 'U' if g[14][x] in 'zXZ' else g[14][x]
    return g


def rock_face():
    """The cliff's stones at one tile high, 64x16, wrapping sideways: the story's rock texture."""
    items = [(4, 2, 9, 17), (15, 5, 7, 17), (26, 1, 9, 17), (38, 4, 8, 17), (50, 2, 9, 17), (60, 6, 6, 17)]
    items = [(cx + k * 64, ty, hw, bot) for k in (-1, 0, 1) for cx, ty, hw, bot in items]
    g, _ = scenery.rocks_textured(64, 16, items, 47, light=(-0.6, -0.8), ramp='m1234', cracks=8)
    g = [[c if c != '.' else 'm' for c in r] for r in g]
    for x in range(64):
        g[15][x] = 'm' if speck(x, 15, 48) > 0.3 else 'K'
    return g


def scenery_ramp(v, x, y, stops, keys, dither=0.06):
    v = v + (bayer(x, y) - 0.5) * 2 * dither
    for i, s in enumerate(stops):
        if v < s:
            return keys[i]
    return keys[-1]


FACES = {'earth': earth_face, 'rock': rock_face}
# A rim's colours across its depth, from its outer edge in, by the way it faces: west lit, east
# in shade, north seen from above. The last is where the grass meets it.
RIM = {'earth': {'w': 'uUzXXZ', 'e': 'uuUUzz', 'n': 'uUzzXX'},
       'rock': {'w': 'm1233 4', 'e': 'mm1122', 'n': 'm12233'}}
DARKER = {'Z': 'X', 'X': 'z', 'z': 'U', 'U': 'u', 'u': 'u', '4': '3', '3': '2', '2': '1', '1': 'm', 'm': 'm'}


def band_key(skin, side, d, width, x, y):
    """The colour `d` pixels into a rim `width` wide: the ramp of its side, grain in it, and
    the grass's blades hanging over its inner edge."""
    ramp = RIM[skin][side].replace(' ', '')
    k = ramp[min(len(ramp) - 1, d * len(ramp) // max(1, width))]
    if 0 < d < width - 1 and speck(x, y, 55) > 0.8:
        k = DARKER[k]                                                 # grain, a stone, a root
    if d >= width - 2 and speck(x * 3 + d, y, 56) > (0.55 if d == width - 1 else 0.8):
        k = 'I' if speck(x, y, 57) > 0.4 else 'i'                     # a blade of the grass over it
    return k


def lip(g, x, y_top, seed):
    """The grass hanging over an edge at (x, y_top): a lit blade edge, then shade under it."""
    if 0 <= y_top < 16:
        g[y_top][x] = 'J' if speck(x, y_top, seed) > 0.35 else 'j'
    if 0 <= y_top + 1 < 16 and speck(x, 1, seed + 1) > 0.4:
        g[y_top + 1][x] = 'I'
        if 0 <= y_top + 2 < 16 and speck(x, 2, seed + 2) > 0.7:
            g[y_top + 2][x] = 'i'


def face(skin):
    g = [r[:] for r in FACES[skin]()]
    for x in range(64):                                               # the level's grass, lipping over
        g[0][x] = 'j' if speck(x, 0, 50) > 0.25 else 'I'
        lip(g, x, 1, 51)
    return g


def width_at(t, seed):
    """How wide a rim is at `t` along it (0..15): 4 or 5 pixels, never ruled straight, and the
    same at both ends of the tile so a rim repeats down an edge without a step."""
    return 6 + (1 if math.sin(t * math.pi / 8 + seed) > 0.3 else 0)


def rim(skin, sides, inner=None):
    """A transparent 16x16 piece: rims along `sides` (any of 'n', 'w', 'e'), rounded where two
    meet; `inner` ('nw' or 'ne') is just the small corner that joins two rims."""
    src = FACES[skin]()
    keys = RIM[skin]
    g = grid(16, 16)
    def depth(side, x, y):
        if side == 'n':
            return width_at(x, 1) - 1, y
        if side == 'w':
            return width_at(y, 2), x
        return width_at(y, 3), 15 - x
    for y in range(16):
        for x in range(16):
            hit = None
            for side in sides:
                w_, d = depth(side, x, y)
                if d < w_:
                    hit = side if hit is None or d < depth(hit, x, y)[1] else hit
            if inner:
                wn, dn = depth('n', x, y)
                ws, ds = depth('w' if inner == 'nw' else 'e', x, y)
                if dn < wn and ds < ws:
                    hit = 'w' if inner == 'nw' else 'e'
            if hit is None:
                continue
            w_, d = depth(hit, x, y)
            g[y][x] = band_key(skin, hit, d, w_, x, y)
    corner = {'nw': (0, 0), 'ne': (15, 0)}                            # round off an outer corner
    for k, (cx, cy) in corner.items():
        if k[0] in sides and k[1] in sides:
            for y in range(3):
                for x in range(3):
                    xx = cx + x if cx == 0 else cx - x
                    if x + y < 2:
                        g[cy + y][xx] = '.'
    for y in range(16):                                               # the grass lips over the rim
        for x in range(16):
            if g[y][x] != '.':
                continue
            for dx, dy in ((-1, 0), (1, 0), (0, -1)):
                if 0 <= x + dx < 16 and 0 <= y + dy < 16 and g[y + dy][x + dx] not in '.jJIi':
                    g[y][x] = 'J' if speck(x, y, 53) > 0.25 else 'j'          # the lip, catching the light
                    break
    return g


def corner_down(skin, side):
    """Over the face's end cell under the level's west (east) edge: the side rim carried down
    the face to the ground, lit on the west, shaded on the east; transparent elsewhere."""
    g = grid(16, 16)
    for y in range(16):
        w_ = width_at(y, 2 if side == 'w' else 3)
        for d in range(w_):
            x = d if side == 'w' else 15 - d
            c = band_key(skin, side, d, w_, x, y)
            g[y][x] = DARKER[c] if c in DARKER and y > 12 else c
        x = w_ if side == 'w' else 15 - w_
        g[y][x] = 'u' if skin == 'earth' else 'm'                     # where the side turns into the face
    for x in range(16):
        if g[0][x] != '.':
            g[0][x] = 'j'
        g[15][x] = g[15][x] if g[15][x] != '.' else '.'
    return g


def crease(skin, side):
    """Over a face cell where the face meets a level reaching further south: the corner's
    shade, deepest at the join, fading over a few pixels."""
    g = grid(16, 16)
    dark = 'u' if skin == 'earth' else 'm'
    deep = 'K'
    for y in range(2, 16):
        for d in range(5):
            x = d if side == 'w' else 15 - d
            if d == 0 or bayer(x, y) < 0.7 - d * 0.18:
                g[y][x] = deep if d == 0 else dark
    return g


def stairs(skin, cheeks):
    """Steps cut into the face, 16x16: treads lit at the lip, risers in shade, between cheeks of
    the face on the `cheeks` sides ('l', 'r')."""
    src = face(skin)
    g = grid(16, 16)
    tread, riser, edge = ('nU', 'u', 'X') if skin == 'earth' else ('43', '2', '5')
    for y in range(16):
        for x in range(16):
            cheek = ('l' in cheeks and x < 3) or ('r' in cheeks and x > 12)
            if cheek:
                c = src[y][x + 21]
                if x in (2, 13):
                    c = 'K'                                           # cut into the face
            else:
                k = (y + 1) % 4
                c = tread[0] if k == 0 else tread[1] if k == 1 else riser
                if k == 0 and speck(x, y, 54) > 0.8:
                    c = edge                                          # wear on the lip
                if skin == 'earth' and k == 2 and x % 7 == 3:
                    c = 'K'                                           # the pegs that hold the logs
            g[y][x] = c
    return g


def shade(sand=False):
    """The shadow a face casts on the ground under it: a few rows of dither at the top of the
    tile, transparent below. On grass, or lighter on sand."""
    g = grid(16, 16)
    rows = ((1.0, 'i', 'i'), (0.75, 'i', 'I'), (0.45, 'I', 'I'), (0.18, 'I', 'I')) if not sand else \
        ((0.85, 'e', 'e'), (0.5, 'e', 'e'), (0.2, 'e', 'e'))
    for y, (p, a, b) in enumerate(rows):
        for x in range(16):
            if bayer(x, y) < p:
                g[y][x] = a if bayer(x + 1, y) < p * 0.6 else b
    return g


def pieces(skin):
    s = f'scarp_{skin}_'
    return [
        (s + 's', 64, 16, face(skin), 'The face under a level, 64 wide, drawn by world pixel (ground).'),
        (s + 'n', 16, 16, rim(skin, 'n'), "The level's north rim, over its edge cells."),
        (s + 'w', 16, 16, rim(skin, 'w'), 'Its west rim, lit.'),
        (s + 'e', 16, 16, rim(skin, 'e'), 'Its east rim, in shade.'),
        (s + 'nw', 16, 16, rim(skin, 'nw'), 'The outer corner, north-west.'),
        (s + 'ne', 16, 16, rim(skin, 'ne'), 'The outer corner, north-east.'),
        (s + 'in_nw', 16, 16, rim(skin, '', 'nw'), 'An inner corner on the north side, joining a north rim and a west rim.'),
        (s + 'in_ne', 16, 16, rim(skin, '', 'ne'), 'An inner corner on the north side, joining a north rim and an east rim.'),
        (s + 'sw', 16, 16, corner_down(skin, 'w'), "Over the face's west end: the west rim carried down to the ground."),
        (s + 'se', 16, 16, corner_down(skin, 'e'), "Over the face's east end."),
        (s + 'in_sw', 16, 16, crease(skin, 'w'), 'Over a face cell with the level to its west: the shade in the corner.'),
        (s + 'in_se', 16, 16, crease(skin, 'e'), 'Over a face cell with the level to its east.'),
        (s + 'stairs', 16, 16, stairs(skin, 'lr'), 'Steps cut into the face, one tile wide (ground, walkable).'),
        (s + 'stairs_l', 16, 16, stairs(skin, 'l'), 'Steps two tiles wide: the left one.'),
        (s + 'stairs_r', 16, 16, stairs(skin, 'r'), 'Steps two tiles wide: the right one.'),
    ]


def sprites():
    out = [(OUT, sprite_text('scarp_shade', 16, 16, [('base', shade())],
                             'The shade a face casts on the grass of the row under it: a floor, walkable (tools/art/scarps.py).')),
           (OUT, sprite_text('scarp_shade_sand', 16, 16, [('base', shade(True))], 'The same on sand, lighter.'))]
    for skin in SKINS:
        for name, w, h, g, note in pieces(skin):
            out.append((OUT, sprite_text(name, w, h, [('base', g)], note + ' (tools/art/scarps.py)')))
    return out
