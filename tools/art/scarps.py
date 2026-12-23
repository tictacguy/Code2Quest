"""Scarps: the edges of raised ground, for maps on more than one level (Saltmere's headland,
Thornwick's slopes, the Vale). One set of pieces in two skins, named scarp_<skin>_<piece>:
`earth`, soil under grass, for meadows and hills, and `rock`, a cliff of brown earth with beds
of dark rock, for headlands and sea cliffs. An edge takes the material of its ground: earth in
a meadow, rock only on a headland or over the sea, never stone on sand. Light from the top left.

A level is a block of grass cells, one height above the ground around it. A level's face is
one row high (s) or, on a tall level, two (s_tall over s_low). Levels stack into tiers: a
level's face can stand on another level's grass, even on the row right under that level's own
face. The pieces, and where each goes (a cell is "lower" when its level is lower):

On the level's own cells:
  n, w, e        the rim where the cell above, to the left or to the right is lower. Thin on
                 the north, a bank on the sides. Block.
  nw, ne         outer corners on the north (lower above and to that side): cut on the
                 diagonal. Block.
  in_nw, in_ne   a cell whose only lower neighbour is the one up and to that side: the small
                 triangle that joins two rims into one diagonal. Walkable.
  sw_rim, se_rim south corners (lower to that side and below, not above): the rim along the
                 diagonal and the top of a sloping face. Block.
  in_sw_rim, in_se_rim   a cell whose neighbour down and to that side is lower, right beside
                 such a corner: either its only lower neighbour, or the cell on the level's
                 south edge next to the corner. The end of the rim. Walkable, and it holds no
                 object. Without it a sloping edge breaks into steps.
  w_mid, e_mid   (rock only) a w (e) rim whose west (east) neighbour is the face of a corner
                 jutting out above it (sw_mid, se_mid): the face fills the rim's bite, where the
                 plain rim shows the ground. Block.
  in_sw_lip, in_se_lip   an in_sw_rim or in_se_rim whose other neighbour on that side
                 is a straight edge with its face below: the rim ends at that edge's lip instead
                 of rising above it. Walkable, no object.

A level is at least two rows deep everywhere: a cell lower both above and below it has no
piece.

On the row under the level (the face):
  s              the face of a short level: a ground tile, 64 wide so it never repeats every
                 tile. The level's grass lips over its top. Blocks.
  s_tall, s_low  a tall level's face: s_tall on the first row, s_low on the second. Block.
  sw, se         a short level's face under a south corner, where the face ends: the rest of
                 the sloping face, the lower ground below it. Block. A level edge stepping one
                 cell at a time down to the south-west (sw_rim, sw, sw_rim, sw, ...) draws as
                 one straight sloping face.
  sw_mid, sw_low, se_mid, se_low   the same for a tall level: _mid on the first row, _low on
                 the second.
  sw_w, se_e, sw_low_w, se_low_e   the same ends (sw/se, or the _low row of a tall face) when
                 the face stands on the edge of the level below and that level's side goes on
                 down past it: the lower level's rim carries on under the diagonal.
  in_sw, in_se   a short level's face whose west (east) neighbour is the level itself, where
                 the face meets a level that comes further south: the crease. Block.
  stairs         steps cut into the face, walkable; stairs_l, stairs_r the same two tiles
                 wide. On a tall level, the same piece on both rows.

Under the face:
  scarp_shade, scarp_shade_sand   the shade a face casts on the row under it, on grass or on
                 sand: floors, walkable. Only under s and s_low, not under stairs or the
                 sloping ends (sw, se, in_sw, in_se and their _mid/_low), which carry their own.
  scarp_shade_e  on plain grass right of an `e` rim (that piece only): the shade of the bank.
  scarp_surf     (tools/art/coast.py) on the water under a face that stands in the sea: foam
                 and fallen boulders.

Edges at other angles need no other pieces: 45 degrees is a step of one cell a row, a gentler
slope is straight runs between single steps. Standard library only."""

import math

import scenery
from common import PNoise, bayer, grid, sprite_text

OUT = 'assets/sprites/tiles/scarps.sprite'
SKINS = ('earth', 'rock')


def speck(x, y, seed):
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff


def earth_face(h=16):
    """Soil in layers under the grass, 64 wide and `h` high, wrapping sideways: lit toward the
    top, bands of darker earth, pebbles, a root or two hanging, the foot in shade."""
    tex = PNoise(64, 8, 41)
    band = PNoise(64, 16, 42)
    g = grid(64, h)
    for y in range(h):
        for x in range(64):
            v = 0.95 - y / (h * 1.25) + (tex(x, y * 2) - 0.5) * 0.35
            stratum = (y + band(x, 0) * 5) % 5
            if stratum < 0.9:
                v -= 0.25                                             # a darker layer
            g[y][x] = scenery_ramp(v, x, y, [0.25, 0.45, 0.65, 0.85], 'uUzXZ')
            if speck(x, y, 43) > 0.975 and 4 < y < h - 2:
                g[y][x] = 'u'                                         # a pebble, lit on top
                if y > 0 and speck(x, y, 44) > 0.4:
                    g[y - 1][x] = 'Z'
    for x in range(64):                                               # roots hanging under the lip
        if speck(x, 0, 45) > 0.9:
            for y in range(3, 3 + int(speck(x, 1, 45) * 6)):
                g[y][x] = 'u'
    for x in range(64):                                               # the foot: no ink crease, dark soil
        g[h - 1][x] = 'u' if speck(x, 15, 46) > 0.45 else 'U'
        if bayer(x, 14) < 0.5:
            g[h - 2][x] = 'U' if g[h - 2][x] in 'zXZ' else g[h - 2][x]
    tall = [0] * 64                                                   # the meadow's grass grows up over it in
    x, k = int(speck(0, 20, 47) * 4), 0                               # clumps: each its own width and height,
    while x < 64:                                                     # highest in the middle, with gaps of bare
        w = 2 + int(speck(k, 21, 47) * 6)                             # soil between them, so no even comb
        peak = 2 + speck(k, 22, 47) * 5
        for i in range(w):
            side = abs(i - (w - 1) / 2) / (w / 2)
            t = round(peak * (1 - side * 0.75) + (speck(x + i, 23, 47) - 0.5) * 2.2)
            tall[(x + i) % 64] = max(tall[(x + i) % 64], t)
        x += w + int(speck(k, 24, 47) ** 1.6 * 10)
        k += 1
    for x in range(64):
        t = min(tall[x], h - 4)
        if t == 0 and speck(x, 25, 47) > 0.85:
            t = 1 + int(speck(x, 26, 47) * 2)                         # a stray blade in a gap
        for y in range(h - t, h):
            g[y][x] = 'I' if speck(x, y, 48) > 0.45 else 'i'
        if t >= 3 and speck(x, 17, 47) > 0.6:
            g[h - t - 1][x] = 'I'                                     # a blade a pixel above the clump
    return g


def strata(depth, along, seed=60):
    """What a cliff of layered earth and rock shows `depth` pixels down from its top and `along`
    it: (key). Layers of brown earth between beds of dark rock, each layer's top edge catching
    the light, the beds split into blocks by dark cracks, each block lit on its left."""
    beds = []
    y = 0
    k = 0
    while y < 40:                                                     # the same layers on every cliff
        th = (3, 7, 4, 6, 3, 8, 4, 6)[k % 8]
        beds.append((y, y + th, 'rock' if k % 2 == 0 else 'earth'))
        y += th
        k += 1
    along = int(along)
    wobble = round(math.sin(along * 0.4 + seed) * 0.8 + math.sin(along * 0.13) * 0.7)
    d = depth + wobble
    top, bot, kind = next(((a_, b_, c_) for a_, b_, c_ in beds if a_ <= d < b_), beds[-1])
    inbed = d - top
    if kind == 'rock':
        a64 = along % 64
        if speck(a64, top, seed) > 0.86:
            return 'K'                                                # a crack between two blocks
        lit = speck((a64 - 1) % 64, top, seed) > 0.86                 # just right of a crack: lit
        tone = 0.45 + (speck(a64 // 5, top, seed + 1) - 0.5) * 0.35 - inbed * 0.1 + (0.25 if lit else 0)
        if inbed == 0:
            tone += 0.35                                              # its top edge, lit
        if inbed == bot - top - 1:
            return 'K'
        return scenery_ramp(tone, along, depth, [0.3, 0.5, 0.72, 0.9], 'm1234')
    a64 = along % 64
    streak = (speck(a64 // 2, top, seed + 2) - 0.5) * 0.35             # earth in vertical streaks
    tone = 0.58 + streak - inbed * 0.05
    if inbed == 0:
        tone += 0.3
    k = scenery_ramp(tone, along, depth, [0.3, 0.48, 0.68, 0.86], 'uUUnX')
    if speck(a64, int(depth), seed + 3) > 0.97:
        k = 'u'                                                       # a root, a pebble
    return k


def rock_face(h=16):
    """A cliff of layered earth and dark rock, 64 wide and `h` high, wrapping sideways: the
    beds run the length of it, lit on their top edges, darker toward the foot."""
    g = grid(64, h)
    for y in range(h):
        for x in range(64):
            g[y][x] = strata(y, x)
            if y > h - 4 and g[y][x] not in 'Km' and bayer(x, y) < (y - (h - 4)) * 0.3:
                g[y][x] = DARKER.get(g[y][x], g[y][x])                # shade at its foot
    for x in range(64):
        g[h - 1][x] = 'K' if speck(x, 15, 48) > 0.3 else 'u'
    return g


def scenery_ramp(v, x, y, stops, keys, dither=0.06):
    v = v + (bayer(x, y) - 0.5) * 2 * dither
    for i, s in enumerate(stops):
        if v < s:
            return keys[i]
    return keys[-1]


FACES = {'earth': earth_face, 'rock': rock_face}

# A rock edge on the diagonal is never ruled: each cell takes one of these profiles, picked by
# place, all of them meeting their neighbours at the cell's corners (0 at s = 0 and s = 1), so a
# run of diagonal cells draws a coast of bluffs and coves instead of a 45-degree line. Earth
# keeps the straight one.
WOBBLES = (lambda s: 4.5 * math.sin(math.pi * s),                    # a bluff standing out
           lambda s: -3.5 * math.sin(math.pi * s),                    # a cove cut in
           lambda s: 3.2 * math.sin(2 * math.pi * s),                 # one of each
           lambda s: 6.5 * math.sin(math.pi * s) * (1 - s))           # a bluff leaning one way
STRAIGHT = lambda s: 0.0
LIGHTER = {'m': '1', '1': '2', '2': '3', '3': '4', '4': '4', 'u': 'U', 'U': 'n', 'n': 'X', 'X': 'X', 'K': 'm'}
# A rim's colours across its depth, from its outer edge in, by the way it faces: west lit, east
# in shade, north seen from above. A dark edge where it drops, the body, then the light lip
# where the grass meets it.
RIM = {'earth': {'w': 'KuUUzzXXZ', 'e': 'KuuUUzzzX', 'n': 'KuzXZ'},
       'rock': {'w': 'KmuUU12nX', 'e': 'KmuuU112U', 'n': 'KmUnX'}}
DARKER = {'Z': 'X', 'X': 'n', 'n': 'U', 'z': 'U', 'U': 'u', 'u': 'u', '4': '3', '3': '2', '2': '1', '1': 'm', 'm': 'K', 'K': 'K'}


def band_key(skin, side, d, width, x, y):
    """The colour `d` pixels into a rim `width` wide: the ramp of its side, grain in it, and
    the grass's blades hanging over its inner edge."""
    ramp = RIM[skin][side].replace(' ', '')
    k = ramp[min(len(ramp) - 1, d * len(ramp) // max(1, width))]
    if 0 < d < width - 1 and speck(x, y, 55) > 0.8:
        k = DARKER[k]                                                 # grain, a stone, a root
    if d == width - 1 and speck(x * 3 + d, y, 56) > 0.6:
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


def face(skin, rows=1, boulders=None):
    g = [r[:] for r in FACES[skin](16 * rows)]
    hang = PNoise(64, 8, 52)
    if skin == 'rock':
        relief(g, BOULDERS if boulders is None else boulders)
    for x in range(64):                                               # the level's grass, hanging over in clumps
        if skin == 'earth':                                           # of uneven depth, its top the meadow's own
            n = 1 + int(hang(x, 0) * 4 + speck(x, 7, 54) * 2.5)       # speckle, so no lit line runs along it
        else:                                                         # turf, and here and there a tongue of it over the edge
            n = 1 + int(hang(x, 0) * 3.5) + round(max(0.0, math.sin((x + 5) * math.pi / 21) * math.sin(x * math.pi / 32) - 0.35) * 9)
        for y in range(n):
            if skin == 'earth' and y == 0:
                g[y][x] = 'J' if speck(x, 0, 50) > 0.88 else 'I' if speck(x, 0, 49) > 0.92 else 'j'
                continue
            g[y][x] = 'J' if y == 0 and speck(x, 0, 50) > 0.3 else 'j' if y < n - 1 else 'I'
        lip(g, x, n, 51)
        if skin == 'earth' and speck(x, 3, 53) > 0.93:
            for y in range(n, min(16 * rows - 3, n + 3 + int(speck(x, 4, 53) * 5))):
                g[y][x] = 'I' if y % 2 else 'i'                       # a blade or a root hanging down
    return g


# Buttresses down a rock face, (centre, half width): it juts out and draws back, never a wall.
BUTTRESSES = ((6, 4), (19, 3), (31, 5), (45, 3), (55, 4))
# Boulders fallen at its foot, (centre, radius across, radius up): the stairs' cheeks keep these.
BOULDERS = ((3, 3.5, 2.6), (14, 2.5, 2), (24, 4.5, 3.2), (38, 3, 2.3), (49, 4, 2.8), (60, 2.5, 2))
# Each frame of a face has its own, each kept inside one 16-pixel segment (so a cell showing
# another frame beside it never cuts one), alone or in a heap, some segments bare: with the
# frames picked by place, a long face has them at no beat.
FRAME_BOULDERS = {'base': ((5.5, 3.5, 2.6), (40, 4.5, 3.2)),
                  'plain': ((26, 2.5, 2), (53, 3, 2.3), (59.5, 2, 1.6)),
                  'v1': ((10, 4, 2.9), (44.5, 2.2, 1.7)),
                  'v2': ((20, 2.2, 1.7), (24.5, 3.5, 2.6))}


def relief(g, boulders):
    """A rock face that juts and recedes: buttresses lit on their west edge with a shadow cast
    east of them, and boulders fallen at its foot. Wraps sideways like the face."""
    h = len(g)
    src = [r[:] for r in g]
    for cx, hw in BUTTRESSES:
        for y in range(1, h - 1):
            w = hw * (0.55 + 0.45 * y / h) + 0.7 * math.sin(y * 0.45 + cx)   # wider at its foot, never ruled
            for x0 in range(int(cx - w) - 3, int(cx + w) + 4):
                x, u = x0 % 64, (x0 + 0.5 - cx) / w
                k = src[max(1, y - 1)][x] if abs(u) <= 1 else src[y][x]   # its strata sit a pixel lower: it stands out
                if abs(u) <= 1:
                    if u < -0.45 or (u < -0.1 and bayer(x, y) < 0.5):
                        k = LIGHTER.get(k, k) if k != 'K' else 'm'     # the side to the light
                    elif u > 0.6 or (u > 0.3 and bayer(x, y) < 0.5):
                        k = DARKER.get(k, k)                            # turning away
                    g[y][x] = k
                elif 1 < u < 1.6 and src[y][x] != 'K' and bayer(x, y) < 1.6 - u:
                    g[y][x] = DARKER.get(src[y][x], src[y][x])          # its shadow on the face east of it
    for bx, rx, ry in boulders:
        cy = h - 1 - ry * 0.6
        for y in range(int(cy - ry) - 1, h):
            for x in range(int(bx - rx) - 1, int(bx + rx) + 2):
                u, v = (x + 0.5 - bx) / rx, (y + 0.5 - cy) / ry
                q = u * u + v * v
                if q > 1.25 or y < 0:
                    continue
                xx = x % 64
                if q > 1:
                    g[y][xx] = 'K'
                else:
                    light = -0.6 * u - 0.8 * v
                    g[y][xx] = '4' if light > 0.75 else '3' if light > 0.2 else '2' if light > -0.4 else '1'


def feature(g, skin, kind, cx, y0, y1):
    """One detail on a face, kept inside the middle of its 16-pixel segment (cx - 4 .. cx + 4)
    so a cell showing another variant beside it never shows a seam."""
    def put(x, y, c):
        if y0 <= y < y1 and cx - 4 <= x <= cx + 4:
            g[y][x] = c
    my = (y0 + y1) // 2
    if kind == 'stone':                                               # a stone in the bank (earth) or a boulder's boss (rock)
        lit, mid, dk = ('4', '3', '2') if skin == 'earth' else ('3', '2', '1')
        for y in range(my - 3, my + 3):
            for x in range(cx - 3, cx + 4):
                if ((x - cx) / 3.5) ** 2 + ((y - my) / 3) ** 2 < 1:
                    u = (x - cx) - (y - my)
                    put(x, y, lit if u < -1 else mid if u < 2 else dk)
        for x in range(cx - 2, cx + 3):
            put(x, my + 3, 'K')
    elif kind == 'roots' and skin == 'earth':                         # roots hanging from the lip
        for k, dx in enumerate((-2, 0, 2)):
            for y in range(y0 + 3, y0 + 7 + k * 2):
                put(cx + dx + (1 if y % 3 == 0 else 0), y, 'u')
    elif kind == 'roots':                                             # one crack down the rock, lit on its left
        x = cx - 1
        for y in range(y0 + 2, min(y1, y0 + 13)):
            if speck(x, y, 61) > 0.6:
                x += 1 if x < cx + 2 else -1
            put(x, y, 'K')
            put(x - 1, y, 'n')
    elif kind == 'hollow':                                            # a burrow, or a dark hollow in the rock
        for y in range(my - 2, my + 3):
            for x in range(cx - 3, cx + 4):
                if ((x - cx) / 3.5) ** 2 + ((y - my) / 2.5) ** 2 < 1:
                    put(x, y, 'K')
        for x in range(cx - 3, cx + 4):
            put(x, my + 3, 'Z' if skin == 'earth' else '2')          # its lit lower lip
    elif kind == 'tuft':                                              # a fern, or sea pinks in a joint
        for k, dx in enumerate((-3, -1, 1, 3)):
            for i in range(3 + k % 2):
                put(cx + dx + (i if dx > 0 else -i) // 2, my + 2 - i, 'G' if i < 2 else 'h')
        if skin == 'rock':
            put(cx - 1, my - 2, 'P'); put(cx + 1, my - 3, 'v'); put(cx + 2, my - 2, 'P')


VARIANTS = {'earth': (('stone', 'roots', None, 'hollow'), (None, 'tuft', 'stone', None)),
            'rock': (('tuft', None, 'roots', 'stone'), ('hollow', 'stone', None, 'tuft'))}


def face_frames(skin, rows=1, part=None):
    """A face's frames: two plain (so most of a long face is plain) and two with a detail in
    some of its four segments; the engine picks one by place for each cell."""
    y0, y1 = (0, 16) if part is None else (0, 16) if part == 'top' else (16, 32)
    out = []
    for name, plan in (('base', None), ('plain', None), ('v1', VARIANTS[skin][0]), ('v2', VARIANTS[skin][1])):
        g = face(skin, rows, FRAME_BOULDERS[name])
        for seg, kind in enumerate(plan or ()):
            if kind:
                feature(g, skin, kind, seg * 16 + 8, max(y0, 5) if y0 == 0 else y0 + 1, y1 - 2)
        out.append((name, g[y0:y1]))
    return out


def width_at(t, seed, skin='earth'):
    """How wide a rim is at `t` along it (0..15): 9 or 10 pixels (8 to 12 on rock, which juts
    and recedes), never ruled straight, and the same at both ends of the tile so a rim repeats
    down an edge without a step."""
    if skin == 'rock':
        return 10 + round(1.4 * math.sin(t * math.pi / 8 + seed) + 0.8 * math.sin(t * math.pi / 4 + seed * 2))
    return 9 + (1 if math.sin(t * math.pi / 8 + seed) > 0.3 else 0)


def rim(skin, piece, wob=STRAIGHT, fill=False):
    """A transparent 16x16 piece of a level's edge, by its distance `d` in from the edge: lower
    ground outside (d < 0, transparent), the rim (0 <= d < width), the level's grass inside, its
    blades lipping over the rim's inner edge.

      n, w, e     a straight rim along that side;
      nw, ne      an outer corner cut on the diagonal, from the middle of one side to the
                  other: a run of corners and inner corners makes one straight diagonal edge;
      in_nw, in_ne   an inner corner: the diagonal's small triangle in the tile's corner,
                  meeting the rims of both neighbours.

    `fill` (w, e on rock): the bite outside the rim is not ground but the face of the corner
    beside it (sw_mid, se_mid), carried on from that piece, so no ground shows between them."""
    g = grid(16, 16)
    wn = lambda t: width_at(t, 1, skin) - 5                            # a north edge is seen from above: thin
    ww = lambda t: width_at(t, 2, skin)
    we = lambda t: width_at(t, 3, skin)

    def at(x, y):
        """(d, width, side's ramp, where along a diagonal 0..1) for a pixel."""
        if piece == 'n':
            return y, wn(x), 'n', 0
        if piece == 'w':                       # on rock the edge bites in mid-cell, by its profile
            return x - round(abs(wob((y + .5) / 16)) * .6), ww(y), 'w', 0
        if piece == 'e':
            return 15 - x - round(abs(wob((y + .5) / 16)) * .6), we(y), 'e', 0
        if piece == 'nw':                      # from (15, 0) on the north to (0, 15) on the west
            s = (y + 15 - x) / 30
            return round(x + y - 15 + wob(s)), wn(0) + (ww(0) - wn(0)) * s, 'nw', s
        if piece == 'ne':                      # from (0, 0) on the north to (15, 15) on the east
            s = (x + y) / 30
            return round(y - x + wob(s)), wn(15) + (we(0) - wn(15)) * s, 'ne', s
        if piece == 'in_nw':                   # the west neighbour's north rim, the north one's west rim
            s = (y + 15 - x) / 30
            return x + y, wn(15) + (ww(15) - wn(15)) * (y / max(1, x + y)), 'nw', s
        s = (x + y) / 30                       # in_ne
        return 15 - x + y, wn(0) + (we(15) - wn(0)) * (y / max(1, 15 - x + y)), 'ne', s

    bend = 0.5 * wob(0.5) if skin == 'rock' else 0.0
    shift = 16 * WOBBLES.index(wob) if skin == 'rock' and wob in WOBBLES else 0
    for y in range(16):
        for x in range(16):
            d, w_, side, s = at(x, y)
            w_ = int(round(w_))
            if d < 0 and fill:                                        # the neighbour's face, carried on
                xx = 31 - x if side == 'e' else x + 16
                g[y][x] = slope_key(skin, side, max(1, 16 + y - xx), (xx + y) % 16, x, y, 32, bend, shift)
                continue
            if d < 0 or d >= w_:
                continue
            if side == 'nw':                    # a diagonal takes its two sides' colours, dithered
                side = 'w' if bayer(x, y) < s else 'n'
            elif side == 'ne':
                side = 'e' if bayer(x, y) < s else 'n'
            g[y][x] = band_key(skin, side, d, w_, x, y)
    for y in range(16):                                               # the grass lips over the rim
        for x in range(16):
            d, w_, _, _ = at(x, y)
            if g[y][x] == '.' and int(round(w_)) <= d < int(round(w_)) + 1:
                g[y][x] = 'J' if speck(x, y, 53) > 0.25 else 'j'          # the lip, catching the light
    return g


SOIL = {}


def slope_key(skin, side, t, v, x, y, depth=16, bend=0.0, shift=0, soil=False):
    """The colour of a face running on the diagonal, `t` pixels down from its top edge (1..16)
    and `v` along it: the same stones (or layers of soil) as the face, lit on the west side,
    in shade on the east, repeating every 16 pixels both ways so the pieces of a run join.
    `bend` sags the rock's beds inside the cell (none at its edges, so neighbours still meet);
    `shift` reads another stretch of the rock along it, so a run of cells has no beat. `soil`
    (the earth slopes) reads the earth face's own layers instead of the 45-degree pieces' ramp,
    so a slope meets the straight face beside it in the same soil."""
    lit = side == 'w'
    if skin == 'rock' or soil:                                        # the cliff's beds, following its top edge
        t += round(bend * math.sin(math.pi * (x + 0.5) / 16) * math.sin(math.pi * (y + 0.5) / 16))
        if skin == 'rock':
            k = strata(t - 1, v + shift, 64)
        else:
            face = SOIL.setdefault(depth, earth_face(depth))
            k = face[min(max(t, 1), depth) - 1][v % 64]
        if not lit and k not in 'Km':
            k = DARKER.get(k, k) if bayer(x, y) < 0.5 else k          # in shade on the east
        return k
    stratum = (t + speck(v // 4, 0, 82) * 3) % 5
    tone = 1.0 - t / (18 * depth / 16) + (0.2 if lit else -0.1) - (0.25 if stratum < 0.9 else 0)
    k = scenery_ramp(tone, x, y, [0.25, 0.45, 0.65, 0.85], 'uUzXZ')
    if speck(x, y, 83) > 0.97:
        k = 'u'                                                       # a pebble
    return k


def diagonal(skin, side, part, rows=1, wob=STRAIGHT):
    """A level's south corner cut on the diagonal, lit on the west side ('w'), in shade on the
    east ('e'). `rim`: on the level's corner cell, the rim along the diagonal and the top of the
    face under it; `foot`: on the face's end cell, the rest of the face down to its foot, the
    lower ground (transparent) below; `inner`: on the level cell beside the corner, the end of
    the rim spilling over into it. A level edge stepping one cell at a time down a diagonal
    draws as one straight sloping face. A face two rows high (`rows` 2) has `mid`, all face, on
    the row between the corner and the foot. On the east side the face's shade falls on the
    ground under its foot. On rock, `wob` also bends the beds and carves the face: a rib
    standing out on a bluff, a hollow in a cove, a crack where it does both."""
    g = grid(16, 16)
    bend = 0.5 * wob(0.5) if skin == 'rock' else 0.0
    shift = 16 * WOBBLES.index(wob) if skin == 'rock' and wob in WOBBLES else 0
    cells = set()
    for y in range(16):
        for x in range(16):
            xx = x if side == 'w' else 15 - x                         # work as if on the west side
            if part == 'lip':                                         # beside a straight edge: only the grass's
                w_ = width_at(y, 2 if side == 'w' else 3)             # lip, curling round the corner's top
                if y == 15 and xx < w_ - 1:
                    g[y][x] = 'J' if speck(x, y, 53) > 0.25 else 'j'
                elif y == 14 and xx < w_ - 4 and speck(x, y, 54) > 0.5:
                    g[y][x] = 'j'
            elif part == 'inner':                                     # the rim's end, spilling over
                d = xx - y + 16                                       # from the corner cell to the west
                w_ = width_at(y, 2 if side == 'w' else 3)
                if 0 <= d < w_:
                    g[y][x] = band_key(skin, side, d, w_, x, y)
                elif d == w_:
                    g[y][x] = 'J' if speck(x, y, 53) > 0.25 else 'j'
            elif part == 'rim':
                d = round(xx - y + wob((xx + y) / 30))                # into the level, along its profile
                w_ = width_at(y, 2 if side == 'w' else 3)
                if 0 <= d < w_:
                    g[y][x] = band_key(skin, side, d, w_, x, y)
                elif d == w_:
                    g[y][x] = 'J' if speck(x, y, 53) > 0.25 else 'j'
                elif d < 0:
                    g[y][x] = slope_key(skin, side, max(1, y - xx), (xx + y) % 16, x, y, bend=bend, shift=shift)
                    cells.add((x, y))
            elif part == 'mid':
                g[y][x] = slope_key(skin, side, 16 + y - xx, (xx + y) % 16, x, y, 32, bend, shift)
                cells.add((x, y))
            else:
                top = 16 * rows
                t = top + y - xx
                foot = top + round(wob((xx + y) / 30))                # the foot follows the profile too
                if t <= foot:
                    g[y][x] = slope_key(skin, side, min(t, top), (xx + y) % 16, x, y, top, bend, shift)
                    cells.add((x, y))
                    if t >= foot:
                        g[y][x] = 'K' if speck(x, y, 84) > 0.3 else ('u' if skin == 'earth' else 'm')   # its foot
                elif side == 'e' and bayer(x, y) < 1.0 - (t - foot) * 0.22:
                    g[y][x] = 'i' if t - foot < 3 else 'I'            # its shade on the grass
    if skin == 'rock' and wob is not STRAIGHT:
        carve(g, cells, side, wob(0.5), 7 if part == 'mid' else 6 if part == 'rim' else 9)
    if skin == 'rock' and part == 'foot' and wob is not STRAIGHT:
        for k, (along, r) in enumerate(((0.3, 2.6), (0.72, 1.9))):   # boulders fallen at the foot
            if k and wob(0.5) < 0:
                continue                                              # a cove keeps one
            xx = round(along * 15)
            y = round(xx - 16 * rows + 16 * rows + wob((2 * xx) / 30) - 1)
            cx = xx if side == 'w' else 15 - xx
            for py in range(y - 3, y + 3):
                for px in range(cx - 3, cx + 4):
                    if 0 <= py < 16 and 0 <= px < 16:
                        u, v = (px + 0.5 - cx) / r, (py + 0.5 - y) / (r * 0.75)
                        q = u * u + v * v
                        if q <= 1:
                            light = -0.6 * u - 0.8 * v
                            g[py][px] = '4' if light > 0.75 else '3' if light > 0.2 else '2' if light > -0.4 else '1'
                        elif q <= 1.3 and g[py][px] in '.iI':
                            g[py][px] = 'K'
    return g


# Edges at gentler and steeper angles than 45 degrees, so a coast can turn a little at a
# time instead of only in eighths: `2` runs one row down over two cells (its rim over the two
# cells of a run, its face over the two rows under them), `v` two rows down in one cell (its rim
# over the two rows of a run, its face over the two rows under the second). Both start and end
# on the corners of cells, like the 45-degree pieces, and never as a ruled line: each end bends
# to come in along what it meets, `h` a straight south edge (level), `v` a straight side
# (upright), `d` a 45-degree corner or another slope, so a coast rounds from one angle to the
# next with no kink. The rim is as wide across as a side's, so it thins where the edge lies
# down toward level and fades into a south edge's lip. `in_*` cells are the level's own, beside
# the block, where the rim spills over. A steep one's `a_face`, `b_face` are its a and b beside a
# face on the lower side (stairs, a south edge's face, a corner's): the face runs on to it.
# (slope in rows a cell, the ends it can take, {piece: (cell across, cell down) in the run's block})
SLOPES = {'2': (0.5, 'hd', {'rim': (0, 0), 'in_rim': (1, 0), 'in_end': (2, 0), 'mid_a': (0, 1),
                            'mid_b': (1, 1), 'low_a': (0, 2), 'low_b': (1, 2),
                            'low_a_sea': (0, 2), 'low_b_sea': (1, 2)}),
          'v': (2.0, 'vd', {'a': (0, 0), 'b': (0, 1), 'in_a': (1, 0), 'in_b': (1, 1), 'mid': (0, 2),
                            'low': (0, 3), 'in_mid': (1, 2), 'in_low': (1, 3),
                            'a_face': (0, 0), 'b_face': (0, 1)})}
SLOPE_ENDS = {'2': ('hh', 'hd', 'dh', 'dd'), 'v': ('vv', 'vd', 'dv', 'dd')}
# Earth takes the same slopes, under tall levels (B, C ...) with the same pieces and names, and
# under short ones (1, 2 ...) with a face one row high: the block loses its `mid` row, `low`
# comes up into it, and the pieces are named with `s_` before the part (sw2hd_s_rim ...).


def slope_block(kind, rows=2):
    """{piece: (cell across, cell down)} of a slope's block over a face `rows` high."""
    return {p: (c[0], c[1] - (rows < 2 and 'low' in p)) for p, c in SLOPES[kind][2].items()
            if rows == 2 or 'mid' not in p}


def slope_parts(kind, ends, rows=2):
    """The pieces of a slope's block that draw anything: a gentle slope lying down into a level
    edge spills nothing into the next cell, a steep one rising from a side nothing beside its top,
    and only a steep one running down into a side has that side's cells beside its face
    (levels.slopes leaves the same ones out)."""
    return [p for p in slope_block(kind, rows) if not (p == 'in_end' and ends[1] == 'h')
            and not (p == 'in_a' and ends == 'vd') and not (p in ('in_mid', 'in_low') and ends[1] != 'v')
            and not (p in ('a_face', 'b_face') and ends[0] != 'v')]


def bend_curve(m0, m1, span, rise):
    """The edge of a slope as rise(u) for u in 0..span: a monotone cubic from 0 to `rise`, coming
    in with slope `m0` and out with `m1` (rise per unit of u)."""
    def f(u):
        s = min(1.0, max(0.0, u / span))
        return rise * (3 * s * s - 2 * s ** 3) + span * (m0 * (s ** 3 - 2 * s * s + s) + m1 * (s ** 3 - s * s))
    return f


def invert(f, v, lo, hi):
    for _ in range(30):
        mid = (lo + hi) / 2
        if f(mid) < v:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def slope_cell(skin, side, kind, ends, cx, cy, wob=STRAIGHT, rows=2, sea=False, face=False):
    """One cell of a sloping edge's block (see SLOPES), lit on the west side ('w'), in shade
    on the east ('e'): above the edge the rim and the level's grass, under it the face, 16 pixels
    a row of it (`rows`), down to its foot, the lower ground (transparent) below. `ends` says what each end of
    the edge comes in along (top end first). The block is drawn as if on the west side, its
    corner cell at the left; the east side is its mirror. `wob` bends the rim and the foot inside
    this cell only (nothing at the cell's sides, so any frame of a neighbour meets it). With
    `sea` the face stands in the water: under its foot the foam washes against it, thin where
    the foot climbs toward the corner and thicker where it comes down to the surf beside. With
    `face` (a steep one's a and b cells, its top rising from a side) the cell beside it on the
    lower side is a face (stairs, a south edge's face, a corner's): where the steep face would
    narrow to nothing it runs on to the cell's side, so no ground shows between the two."""
    tan = {'h': 0.0, 'v': 0.0, 'd': 1.0}
    if kind == '2':                                                   # down the block: y = Y(x)
        Y = bend_curve(tan[ends[0]], tan[ends[1]], 32, 16)
        X = lambda y: invert(Y, y, 0, 32)
    else:                                                             # across it: x = X(y)
        X = bend_curve(tan[ends[0]], tan[ends[1]], 32, 16)
        Y = lambda x: invert(X, x, 0, 32)
    g = grid(16, 16)
    depth = 16 * rows
    bend = 0.5 * wob(0.5) if skin == 'rock' else 0.0
    shift = 16 * WOBBLES.index(wob) if skin == 'rock' and wob in WOBBLES else 0
    hang_at = lambda bx: round(3.5 * max(0.0, 1 - 2.5 * (Y(min(32, bx + 1)) - Y(max(0, bx - 1))) / 2))
    span_x, span_y = (32, 16) if kind == '2' else (16, 32)
    cells = set()
    for y in range(16):
        for x in range(16):
            xx = x if side == 'w' else 15 - x
            bx, by = cx * 16 + xx + 0.5, cy * 16 + y + 0.5             # in the block
            along = xx if kind == '2' else y                          # along the edge, in this cell
            if kind == 'v' and cx == 1 and cy >= 2:                   # beside the face, the side it runs
                d = xx - (round(abs(wob((y + 0.5) / 16)) * 0.6) if skin == 'rock' else 0)   # into, as a side's rim
                w_ = width_at(y, 2 if side == 'w' else 3, skin)
                if 0 <= d < w_:
                    g[y][x] = band_key(skin, side, d, w_, x, y)
                elif d == w_:
                    g[y][x] = 'J' if speck(x, y, 53) > 0.25 else 'j'
                elif d < 0:                                           # where its edge bites in, the face beside
                    g[y][x] = slope_key(skin, side, max(1, min(round(by - Y(15.5)), depth)), int(bx + by) % 64,
                                        x, y, depth, bend, shift, True)
                continue
            if by < span_y and kind == '2' and by < Y(min(bx, 32)) and hang_at(min(bx, 31.5)) >= 1:
                continue                                              # no rim where the grass hangs over
            if by < span_y:                                           # beside the edge: the rim, across
                d = bx - X(by) + (wob((along + 0.5) / 16) if kind == '2' and cx < 2 else 0)
                d = round(d)
                if d >= 0:
                    w_ = width_at(along, 2 if side == 'w' else 3, skin)
                    if d < w_:
                        g[y][x] = band_key(skin, side, d, w_, x, y)
                    elif d == w_:
                        g[y][x] = 'J' if speck(x, y, 53) > 0.25 else 'j'
                    continue
            elif bx >= span_x:
                continue                                              # the level beyond the block's end
            if bx >= span_x:
                continue
            t = by - Y(bx)                                            # down the face from its top edge
            if t < 0:
                continue
            last = cy == rows + (kind == 'v') or (kind == 'v' and cy == rows and bx < 8)
            sl = Y(min(span_x, bx + 0.5)) - Y(max(0.0, bx - 0.5))    # where the edge stands upright the face
            foot = depth * min(1.0, 3.0 / max(sl, 1e-6)) ** 2            # is seen edge on: it narrows to nothing,
            if kind == 'v' and ends[1] == 'v' and cy >= 2:            # but not where it hangs against the side
                foot = float(depth)                                   # it runs into (in_mid, in_low)
            foot += wob((xx + 0.5) / 16) if last and foot > depth - 1 else 0
            filled = face and kind == 'v' and cy < 2
            if t <= foot or filled:
                g[y][x] = slope_key(skin, side, max(1, min(round(t), depth)), int(bx + by) % 64,
                                    x, y, depth, bend, shift, True)
                cells.add((x, y))
                if kind == '2':                                       # where it lies down toward level, the
                    hang = hang_at(bx)                                # grass hangs over its top like a south edge's
                    if t < hang:
                        g[y][x] = 'J' if t < 1 and speck(x, y, 50) > 0.3 else 'j'
                        continue
                    if t < hang + 1:
                        g[y][x] = 'I'
                if t >= foot - 1 and not filled:
                    g[y][x] = 'K' if speck(x, y, 84) > 0.3 else 'm' if skin == 'rock' else 'u'   # its foot
            elif sea:
                reach = (0.8 + 3.0 * min(1.0, bx / 24)) * (0.6 + 0.4 * math.sin(bx * 0.9 + 1.3 * cx))
                if t - foot < reach:
                    g[y][x] = 'W' if t - foot < reach - 1.3 and speck(x, y, 91) > 0.2 else 'C'
                elif t - foot < reach + 2 and speck(x, y, 92) > 0.8:
                    g[y][x] = 'C'                                     # spray breaking off it
            elif side == 'e' and bayer(x, y) < 1.0 - (t - foot) * 0.22:
                g[y][x] = 'i' if t - foot < 3 else 'I'                # its shade on the ground
    if skin == 'rock' and wob is not STRAIGHT and len(cells) > 40:
        carve(g, cells, side, wob(0.5), 7)
    return g


def carve(g, face, side, a, cx):
    """One shape cut into a diagonal rock face, kept inside its cell: a rib lit on its west
    side where the profile bulges (a > 1), a dark hollow where it bites in (a < -1), else a
    crack running down it."""
    cx = cx if side == 'w' else 15 - cx
    ys = sorted(y for x, y in face if abs(x - cx) <= 1)
    if len(ys) < 4:
        return
    y0, y1 = ys[0] + 1, ys[-1] - 1
    for y in range(y0, y1 + 1):
        sway = round(math.sin(y * 0.5 + cx) * 0.7)
        if a > 1:                                                     # a rib standing out
            for dx, f in ((-2, 'K'), (-1, 'L2'), (0, 'L1'), (1, '='), (2, 'D')):
                x = cx + dx + sway
                if (x, y) in face:
                    k = g[y][x]
                    g[y][x] = ('m' if y % 4 else 'K') if f == 'K' else LIGHTER.get(LIGHTER.get(k, k), k) if f == 'L2' \
                        else LIGHTER.get(k, k) if f == 'L1' else DARKER.get(k, k) if f == 'D' else k
        elif a < -1:                                                  # a hollow, deepest in its middle
            r = 1.0 + 1.6 * math.sin(math.pi * (y - y0 + 0.5) / (y1 - y0 + 1))
            for x in range(cx - 3, cx + 4):
                if (x, y) in face and abs(x - cx - sway) <= r:
                    g[y][x] = 'K' if abs(x - cx - sway) <= r - 1.2 else DARKER.get(g[y][x], g[y][x])
            x = cx + sway + round(r) + 1
            if (x, y) in face:
                g[y][x] = LIGHTER.get(g[y][x], g[y][x])                # its lit far lip
        else:                                                         # a crack, lit on its left
            x = cx + sway
            if (x, y) in face:
                g[y][x] = 'K'
            if (x - 1, y) in face:
                g[y][x - 1] = LIGHTER.get(g[y][x - 1], g[y][x - 1])


def on_edge(skin, side, rows=1, wob=STRAIGHT):
    """A face's sloping end standing on the edge of the level below it, where that level's own
    side runs on down to lower ground or the sea: the end as `diagonal` draws it, and under the
    diagonal, instead of open ground, the lower level's rim carrying on up to meet it."""
    g = diagonal(skin, side, 'foot', rows, wob)
    r = rim(skin, side)
    for y in range(16):
        for x in range(16):
            if g[y][x] == '.' or (g[y][x] in 'iI' and r[y][x] != '.'):
                g[y][x] = r[y][x]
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
    tread, riser, edge = ('nU', 'u', 'X') if skin == 'earth' else ('32', '1', '4')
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


def shade_e():
    """The shade an east rim casts on the grass of the cell east of it: dither down its west
    side, a floor, walkable."""
    g = grid(16, 16)
    for y in range(16):
        for x in range(5):
            if bayer(x, y) < 0.95 - x * 0.22:
                g[y][x] = 'i' if x < 2 else 'I'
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


def profiles(skin, draw):
    """A diagonal piece's frames: on rock, one per profile in WOBBLES, picked by place; on earth
    the one straight piece."""
    if skin != 'rock':
        return draw(STRAIGHT)
    return [(name, draw(w)) for name, w in zip(('base', 'v1', 'v2', 'v3'), WOBBLES)]


def pieces(skin):
    s = f'scarp_{skin}_'
    return [
        (s + 's', 64, 16, face_frames(skin), 'The face under a level, 64 wide, drawn by world pixel (ground); four frames picked by place, two with details.'),
        (s + 's_tall', 64, 16, face_frames(skin, 2, 'top'), "A face two rows high: its top row, the level's grass lipping over (ground)."),
        (s + 's_low', 64, 16, face_frames(skin, 2, 'low'), 'A face two rows high: its bottom row, down to its foot (ground).'),
        (s + 'n', 16, 16, rim(skin, 'n'), "The level's north rim, over its edge cells."),
        (s + 'w', 16, 16, profiles(skin, lambda w: rim(skin, 'w', w)), 'Its west rim, lit.'),
        (s + 'e', 16, 16, profiles(skin, lambda w: rim(skin, 'e', w)), 'Its east rim, in shade.'),
        (s + 'nw', 16, 16, profiles(skin, lambda w: rim(skin, 'nw', w)), 'The outer corner, north-west, cut on the diagonal.'),
        (s + 'ne', 16, 16, profiles(skin, lambda w: rim(skin, 'ne', w)), 'The outer corner, north-east, cut on the diagonal.'),
        (s + 'in_nw', 16, 16, rim(skin, 'in_nw'), 'An inner corner on the north side: the diagonal meeting a north rim and a west rim.'),
        (s + 'in_ne', 16, 16, rim(skin, 'in_ne'), 'An inner corner on the north side: the diagonal meeting a north rim and an east rim.'),
        (s + 'sw_rim', 16, 16, profiles(skin, lambda w: diagonal(skin, 'w', 'rim', wob=w)), "The level's south-west corner, cut on the diagonal: the rim and the top of the face."),
        (s + 'se_rim', 16, 16, profiles(skin, lambda w: diagonal(skin, 'e', 'rim', wob=w)), "The level's south-east corner, cut on the diagonal."),
        (s + 'in_sw_rim', 16, 16, diagonal(skin, 'w', 'inner'), "On the level cell east of a south-west corner: the diagonal rim's end."),
        (s + 'in_se_rim', 16, 16, diagonal(skin, 'e', 'inner'), "On the level cell west of a south-east corner."),
    ] + ([
        (s + 'w_mid', 16, 16, profiles(skin, lambda w: rim(skin, 'w', w, fill=True)), "A w rim with the face of a south-west corner (sw_mid) to its west: no ground in the bite between."),
        (s + 'e_mid', 16, 16, profiles(skin, lambda w: rim(skin, 'e', w, fill=True)), "The same for an e rim with a se_mid to its east."),
    ] if skin == 'rock' else []) + [
        (s + 'in_sw_lip', 16, 16, diagonal(skin, 'w', 'lip'), "An in_sw_rim beside a straight edge: the rim ends at that edge's lip, no spike."),
        (s + 'in_se_lip', 16, 16, diagonal(skin, 'e', 'lip'), "The same for an in_se_rim."),
    ] + [
        (s + 'sw_mid', 16, 16, profiles(skin, lambda w: diagonal(skin, 'w', 'mid', 2, w)), "A face two rows high, under a south-west corner: the row between, all face."),
        (s + 'se_mid', 16, 16, profiles(skin, lambda w: diagonal(skin, 'e', 'mid', 2, w)), "The same under a south-east corner."),
        (s + 'sw_low', 16, 16, profiles(skin, lambda w: diagonal(skin, 'w', 'foot', 2, w)), "A face two rows high: its south-west end, down to its foot."),
        (s + 'se_low', 16, 16, profiles(skin, lambda w: diagonal(skin, 'e', 'foot', 2, w)), "A face two rows high: its south-east end."),
        (s + 'sw', 16, 16, profiles(skin, lambda w: diagonal(skin, 'w', 'foot', wob=w)), "Over the face's west end: the diagonal face down to its foot, the lower ground below."),
        (s + 'se', 16, 16, profiles(skin, lambda w: diagonal(skin, 'e', 'foot', wob=w)), "Over the face's east end."),
        (s + 'sw_low_w', 16, 16, profiles(skin, lambda w: on_edge(skin, 'w', 2, w)), "A face's south-west end (two rows) standing on the west edge of the level below: that level's rim runs on under it."),
        (s + 'se_low_e', 16, 16, profiles(skin, lambda w: on_edge(skin, 'e', 2, w)), "The same on the east edge."),
        (s + 'sw_w', 16, 16, profiles(skin, lambda w: on_edge(skin, 'w', 1, w)), "A one-row face's south-west end on the west edge of the level below."),
        (s + 'se_e', 16, 16, profiles(skin, lambda w: on_edge(skin, 'e', 1, w)), "The same on the east edge."),
        (s + 'in_sw', 16, 16, crease(skin, 'w'), 'Over a face cell with the level to its west: the shade in the corner.'),
        (s + 'in_se', 16, 16, crease(skin, 'e'), 'Over a face cell with the level to its east.'),
        (s + 'stairs', 16, 16, stairs(skin, 'lr'), 'Steps cut into the face, one tile wide (ground, walkable).'),
        (s + 'stairs_l', 16, 16, stairs(skin, 'l'), 'Steps two tiles wide: the left one.'),
        (s + 'stairs_r', 16, 16, stairs(skin, 'r'), 'Steps two tiles wide: the right one.'),
    ] + [(f'{s}{d}{kind}{ends}_{"s_" if rows < 2 else ""}{part}', 16, 16,
          profiles(skin, lambda w, d=d, kind=kind, ends=ends, c=c, rows=rows, part=part:
                   slope_cell(skin, 'w' if d == 'sw' else 'e', kind, ends, c[0], c[1], w, rows,
                              part.endswith('_sea'), part.endswith('_face'))),
          f'A {"gentle" if kind == "2" else "steep"} {d} edge coming in along {ends}'
          f'{" over a face one row high" if rows < 2 else ""}: its block\'s {part} cell (see SLOPES).')
         for rows in ((2, 1) if skin == 'earth' else (2,))
         for d in ('sw', 'se') for kind in SLOPES for ends in SLOPE_ENDS[kind]
         for part, c in slope_block(kind, rows).items() if part in slope_parts(kind, ends, rows)
         and not (skin == 'earth' and part.endswith(('_sea', '_face')))]


def sprites():
    out = [(OUT, sprite_text('scarp_shade', 16, 16, [('base', shade())],
                             'The shade a face casts on the grass of the row under it: a floor, walkable (tools/art/scarps.py).')),
           (OUT, sprite_text('scarp_shade_sand', 16, 16, [('base', shade(True))], 'The same on sand, lighter.')),
           (OUT, sprite_text('scarp_shade_e', 16, 16, [('base', shade_e())], 'The shade an east rim casts on the grass east of it: a floor, walkable.'))]
    for skin in SKINS:
        for name, w, h, g, note in pieces(skin):
            frames = g if isinstance(g[0], tuple) else [('base', g)]
            out.append((OUT, sprite_text(name, w, h, frames, note + ' (tools/art/scarps.py)')))
    return out
