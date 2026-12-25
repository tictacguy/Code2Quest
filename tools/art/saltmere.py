"""Saltmere, the family's island: the lighthouse they live in, inside and out, and the island's
pieces. Light from the top left, outlines in ink, the palette of the rest of the town art.

Inside, every floor of the lighthouse is the same round room, 9x7 tiles (144x112 pixels), a
little wider than the tower outside, drawn as two big pieces over a 9x7 grid whose corners
outside the circle are `lh_void` (it blocks, and draws the floorboards so the floor runs right
up to the wall; outside the circle the pieces cover it with black):

  lh_<floor>_top   144x32, rows 0-1: the inner face of the round wall, its windows; anchored on
                   the tile (4, 1). Everyone in the room stands in front of it.
  lh_<floor>_low   144x80, rows 2-6: the wall's sides and the near band; anchored on (4, 6).
                   The living floor's has the way out at (4, 6).

  floors: living (ground floor), sleep (the bedrooms), attic (the neglected top)

Outside: the lighthouse as on the title (grey stone banded red, red dome, its lantern dark by
day and lit at night) and the boathouse, each drawn whole at the hero's scale and stood on its
door tile (`block` under the rest of their foot), the grandfather's grave, the boat under its tarp, the shed's doors. Inside: the wardrobe, the grandfather's door whole and broken.
Standard library only."""
import math
import os

import scenery
from buildings import DARKER, LIGHTER, glass
from common import ROOT, bayer, grid, sprite_text

OUT = 'assets/sprites/tiles/saltmere.sprite'
TW, TH = 13, 10                    # the round room in tiles
RW, RH = TW * 16, TH * 16
CX, CY = RW // 2, 81               # centre of the wall's ellipse
ORX, ORY = RW // 2 - 1, 77         # outside of the wall; the near side stands NEAR rows deeper
IRX, IRY = ORX - 8, 71             # inside of the wall's top (the cap is between)
NEAR = 2
FACE = 20                          # how far the inner face hangs down, at the back


def speck(x, y, seed):
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff


def put(g, x, y, c):
    if 0 <= y < len(g) and 0 <= x < len(g[0]) and c != '.':
        g[y][x] = c


def ell(x, y, rx, ry):
    return ((x + 0.5 - CX) / rx) ** 2 + ((y - CY) / ry) ** 2         # pixel centres: symmetric about CX


def face_top(x):
    """Where the wall's inner face starts (the cap's inner edge) at column x, and how deep it
    hangs: full at the back, nothing at the sides."""
    u = (x + 0.5 - CX) / IRX
    if abs(u) >= 1:
        return None, 0
    s = math.sqrt(1 - u * u)
    return CY - IRY * s, FACE * s ** 1.4


def window_box(wx, x):
    """Top row and height of the window at wx, in its column x: every column starts under the face's
    top there, so on the sides of the room the window leans with the wall and keeps its height."""
    top, depth = face_top(wx)
    return int(face_top(x)[0]) + 3, max(8, int(depth * 0.7))


FLOORS = {
    # wall face: (upper key, lower key, trim), windows at these x (over the middle of columns 2 and
    # 6, or 4), how the windows look
    'living': dict(floor='2', upper='w', shade='x', lower='U', lower_shade='u', trim='n', windows=(56, 151), glass='c'),
    'sleep': dict(floor='x', upper='f', shade='E', lower='l', lower_shade='m', trim='4', windows=(56, 151), glass='b'),
    'stairs': dict(floor='X', upper='w', shade='x', lower='V', lower_shade='Q', trim='4', windows=(56, 155), glass='b'),
    'parents': dict(floor='U', upper='w', shade='x', lower='M', lower_shade='k', trim='n', windows=(56,), glass='b'),
    'attic': dict(floor='z', upper='U', shade='u', lower='U', lower_shade='u', trim='u', windows=(125,), glass='C'),
}


def ring(floor, door=False):
    """The whole round wall of a floor, 176x144."""
    f = FLOORS[floor]
    g = grid(RW, RH)
    for y in range(RH):
        for x in range(RW):
            o = ell(x, y, ORX, ORY + (NEAR if y > CY else 0))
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
                if y > CY + 6:                                        # the near wall: a smooth cap, then its outer side falling away
                    a, b = math.sqrt(i) - 1, 1 - math.sqrt(o)
                    q = a / (a + b)
                    c = 'm' if q < .14 else '5' if q < .3 else '4' if q < .52 else 'm' if q < .62 else '2' if (x + y) % 9 else '1'
                g[y][x] = c
    shade = f['floor']
    for y in range(int(CY - IRY * .55), RH):                          # the left wall's shade on the floor
        if floor == 'sleep' and 64 <= y < 112:                        # none over Gran's bed and the wall of its alcove
            continue
        for x in range(CX):
            if g[y][x] == '.':
                w = 5 if y < CY + 30 else 3
                for k in range(w):
                    if x + k < CX and (k < w - 2 or bayer(x + k, y) < .5):
                        g[y][x + k] = shade
                break
    for x in range(RW):                                               # the inner face, at the back
        top, depth = face_top(x)
        if top is None or depth < 1:
            continue
        y0 = int(math.ceil(top)) + 1
        y1 = int(top + depth)
        u = (x + 0.5 - CX) / IRX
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
        for x in range(wx - 5, wx + 6):
            y0, h = window_box(wx, x)
            d = abs(x - wx)
            arch = y0 + 3 - int(math.sqrt(max(0, 25 - d * d)) * 0.6)
            for y in range(arch, y0 + h):
                edge = d == 5 or y == y0 + h - 1 or y == arch
                c = 'm' if edge else f['glass']
                if not edge and (x == wx or y == y0 + h // 2):
                    c = f['trim']                                     # glazing bars
                if not edge and c == f['glass'] and (x - wx) < -1 and y < y0 + 5:
                    c = 'C' if f['glass'] != 'C' else 'W'
                g[y][x] = c
        for x in range(wx - 6, wx + 7):                               # the sill
            y0, h = window_box(wx, x)
            put(g, x, y0 + h, '5'); put(g, x, y0 + h + 1, '3')
        if floor in ('sleep', 'stairs', 'parents'):                   # curtains
            for x in (wx - 7, wx - 6, wx + 6, wx + 7):
                y0, h = window_box(wx, x)
                for y in range(y0, y0 + h):
                    put(g, x, y, 'R' if x in (wx - 7, wx + 6) else 'r')
    if floor == 'attic':
        for k in range(-5, 6):                                        # rafters from the middle
            x = CX + k * 14
            top, depth = face_top(x)
            if top is None:
                continue
            for y in range(int(top) - 2, int(top + depth) + 1):
                put(g, x, y, 'n'); put(g, x + 1, y, 'U'); put(g, x + 2, y, 'u')
        for cx_, cy_ in ((58, 35), (152, 35)):                        # cobwebs in the corners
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
            for x in range(dx0, dx0 + 16):                            # the boards, a sill, a stone step in the daylight
                k = y - (RH - 9)
                g[y][x] = '.' if k < 0 else 'mnUm5444m'[k]
        for x0 in (dx0 - 4, dx0 + 15):                                # an oak jamb on each side, no higher than the wall
            for x in range(x0, x0 + 5):
                y0 = min(y for y in range(RH - 20, RH) if g[y][dx0 - 5 if x0 < CX else dx0 + 20] != '.')
                for y in range(y0, RH):
                    d = x - x0
                    g[y][x] = 'm' if d in (0, 4) or y in (y0, RH - 1) else 'XnU'[d - 1]
    return g


def ring_pieces(floor, door=False):
    g = ring(floor, door)
    return g[:32], g[32:]


def walkable(floor):
    """The room's cells as text rows: '.' where the floor shows (walkable), '#' under the wall,
    'K' outside the circle. A cell is floor when the ring covers less than a quarter of it; the
    last row is the near wall, cut away so the room shows, and blocks but for the living floor's
    door in its middle."""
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
        rows[-1] = rows[-1][:TW // 2] + '.' + rows[-1][TW // 2 + 1:]
    return rows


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

LW, LH = 128, 256                  # the tower's sprite, standing on its door tile
LCX = 64                           # its axis
SQUASH = 0.42                      # how flat a level circle looks from above: the footing's circle
                                   # fills the 7x3 tiles of its foot, as the houses' plans do
FOOT_Y, FOOT_RX, FOOT_UP = 226, 54, 5   # the footing: its top's centre, radius, and height
BODY_TOP, BODY_FOOT = 64, FOOT_Y   # the body, in height along the axis
HW_TOP, HW_FOOT = 30, 44           # its half width at the top and at the foot
BANDS = (64, 93, 125, 156)         # red from the first to the second, white to the third, ...
GY, GHW = BODY_TOP - 2, 40         # the gallery's deck: its centre and radius
LTOP, LHW = 25, 19                 # the lantern: the centre of its top and its radius
DOME_H = 14                        # how high the dome rises over the lantern's top


def half_at(h):
    t = (h - BODY_TOP) / (BODY_FOOT - BODY_TOP)
    return HW_TOP + (HW_FOOT - HW_TOP) * t


def lit(u):
    """How much light a round surface takes at `u` (-1 left edge, 1 right edge), from the top
    left and a little from the front."""
    s = math.sqrt(max(0.0, 1 - u * u))
    return -0.62 * u + 0.78 * s


def shade_key(v, x, y, keys, stops):
    v = v + (bayer(x, y) - 0.5) * 0.12
    for k, s in zip(keys, stops):
        if v < s:
            return k
    return keys[-1]


def arc(cy, r, x, side=1):
    """The near (side 1) or far (side -1) edge, at column x, of a level circle of radius r whose
    centre is at height cy, seen from above; None off the circle."""
    u = (x + 0.5 - LCX) / r
    if abs(u) > 1:
        return None
    return cy + side * SQUASH * r * math.sqrt(1 - u * u)


def cold_glass(u, x, y, top, bottom):
    """A pane of the unlit lantern at (x, y), u across the drum (-1 to 1), between the glass's
    top and bottom at that column: dark glass like the houses' windows by day, the sky caught
    on the lit west side and one cold glint down it, the dead lamp a darker shape inside."""
    t = (y - top) / max(1, bottom - top)                             # 0 at the top, 1 at the foot
    dx = x + 0.5 - LCX
    k = (t - 0.4) / 0.32
    if abs(k) < 1 and abs(dx) < 8.5 * math.sqrt(1 - 0.6 * k * k):    # the lens, a ribbed barrel
        rib = int(y - top) % 4 == 0
        if dx < -2:
            return '1' if rib else '2'
        return '1'
    if t >= 0.72 and abs(dx) < 3 + (t - 0.72) * 8:
        return 'K'                                                   # its stand
    if -0.56 <= u < -0.42 and 0.06 < t < 0.7:                        # the glint, brightest high up
        bright = u < -0.49 and (t < 0.16 or t < 0.3 and y % 2 == 0)
        return 'C' if bright else 'l'
    if u < -0.3 and t < 0.25 - (u + 0.3) * 0.35 or u < -0.8:
        return 'l'                                                   # the sky, top left
    return 'b' if u > 0.5 else 'm'


def halo(g):
    """The lantern's light round it at night: an oval of pale lemon about the glass and the
    dome, dense beside them and thinning out in three ordered-dither bands, mirrored about the
    axis so it is even on both sides. Its foot thins out the same way just above the rail
    behind the lantern, never in it: the dome, the rail and the deck stand dark against it."""
    cy, rx, ry = 33, LHW + 19, 31                                    # the oval: lantern and dome inside
    for x in range(LW):
        back = arc(GY, GHW, x, -1)
        low = LH if back is None else int(back) - 10                 # down to the rail behind, not in it
        for y in range(low):
            if g[y][x] != '.':
                continue
            d = math.hypot((x + 0.5 - LCX) / rx, (y + 0.5 - cy) / ry)
            d = max(d, 0.72 + 0.23 * (y - (low - 9)) / 9)            # and fading out above the rail
            mx = x if x >= LCX else 2 * LCX - 1 - x                  # the dither mirrored, too
            fill = 0.75 if d < 0.72 else 0.5 if d < 0.84 else 0.25 if d < 0.95 else 0
            if bayer(mx, y) < fill:
                g[y][x] = 'L'


def lighthouse(night=False):
    """The lighthouse as on the title, at the hero's scale and seen from above at three
    quarters like the houses: a stone tower tapering up, banded red and white, every course a
    curve; the gallery's deck and the footing seen from above; a railed gallery, the
    lantern, a red dome. 128x256, stood on its door tile: the footing covers seven tiles across
    and three rows back. Light from the top left: the east side is in shade. The shadow on the
    ground is the engine's (`wall_shadow`). By day the lantern is out: dark glass catching the
    sky. At `night` the windows are lit like the houses' and the lantern burns, with a halo
    round it, in the light keys only (L Y O), the ones the engine keeps warm after dark."""
    g = grid(LW, LH)
    cx = LCX
    # the body: every pixel finds the level it belongs to on the round tower
    for y in range(LH):
        for x in range(LW):
            h = y
            for _ in range(4):                    # solve h from y = h + SQUASH * hw * s
                hw = half_at(h)
                u = (x + 0.5 - cx) / hw
                if abs(u) > 1:
                    break
                h = y - SQUASH * hw * math.sqrt(1 - u * u)
            hw = half_at(h)
            u = (x + 0.5 - cx) / hw
            if abs(u) > 1 or not (BODY_TOP <= h < BODY_FOOT):
                continue
            v = lit(u)
            band = sum(h >= b for b in BANDS)
            red = band in (1, 3)
            along = math.asin(max(-1, min(1, u))) * hw          # along the round, in pixels
            course = int((h - BODY_TOP) // 7)
            wobble = (speck(int(along) // 6, course, 63) - 0.5) * 1.2    # hand-laid courses
            joint_v = (h - BODY_TOP + wobble) % 7 < 1
            joint_h = int(along + course * 6) % 13 == 0
            if red:
                c = shade_key(v, x, y, 'rrRRo', (0.1, 0.42, 0.95, 1.2))
                if (joint_v or joint_h) and c in 'Ro' and v > 0.3:
                    c = 'r' if c == 'R' else 'R'
            else:
                c = shade_key(v, x, y, '12345', (0.08, 0.3, 0.6, 0.88))
                if joint_v or joint_h:
                    c = {'5': '4', '4': '3', '3': '2', '2': '1', '1': '1'}[c]
                elif speck(int(along) // 4, course, 61) > 0.86 and c in '45':
                    c = '4'                                           # a weathered stone
            if band == 4 and h > BODY_FOOT - 12:
                c = {'5': '4', '4': '3', '3': '2'}.get(c, c) if speck(x, y, 62) > 0.4 else c   # damp at the foot
            g[y][x] = c
    # windows up the front, small and deep, a little off the middle and turning with the stair:
    # set into the curve, so their sills and heads bow with the courses
    for hc, uc in ((109, -0.18), (141, 0.22), (176, -0.14)):
        hw = half_at(hc)
        for x in range(cx + int(uc * hw) - 4, cx + int(uc * hw) + 6):
            u = (x + 0.5 - cx) / hw
            wy = hc + SQUASH * hw * math.sqrt(max(0, 1 - u * u))
            d = x - (cx + int(uc * hw))
            if abs(d) > 3 and d != 4:
                continue
            top, foot = int(wy - 7 + (1 if abs(d) == 3 else 0)), int(wy + 5)
            for y in range(top, foot + 1):
                if d == 4:
                    if g[y][x] != '.':
                        g[y][x] = '2'                                 # the reveal, in shade
                    continue
                frame = abs(d) == 3 or y in (top, foot) or (abs(d) == 2 and y == top + 1)
                if frame:
                    g[y][x] = 'K'
                elif night:
                    g[y][x] = glass(d + 2, y - top - 1, 5, foot - top - 1, True)
                else:
                    g[y][x] = '1' if d >= 0 or y > wy - 3 else '3'
        for x in range(cx + int(uc * hw) - 4, cx + int(uc * hw) + 5):    # the sill
            u = (x + 0.5 - cx) / hw
            sy = int(hc + SQUASH * hw * math.sqrt(max(0, 1 - u * u))) + 6
            g[sy][x] = '5' if x < cx + int(uc * hw) + 2 else '4'
            g[sy + 1][x] = '2'
    # the door: an arch of light stones round planks, its foot on the footing
    dfoot = int(arc(FOOT_Y, HW_FOOT, cx - 1)) + 1
    dtop = dfoot - 29
    spring = dtop + 8
    for y in range(dtop - 5, dfoot):
        for x in range(cx - 12, cx + 13):
            d = abs(x - cx + 0.5)
            outer = 12 if y >= spring else math.sqrt(max(0, 12 ** 2 - (spring - y) ** 2 * 2.2))
            inner = 8 if y >= spring else math.sqrt(max(0, 8 ** 2 - (spring - y) ** 2 * 2.2))
            if y >= spring - 12 / 1.5 and d < outer and not (d < inner and y >= dtop):
                ang = math.atan2(spring - y, x - cx + 0.5)
                stone = int(ang * 5) if y < spring else int((y - spring) // 6)
                c = '5' if (stone % 2) == 0 else '4'
                if x > cx + 6:
                    c = '3' if c == '5' else '2'
                if d >= outer - 1:
                    c = 'K'
                g[y][x] = c
            elif d < inner and y >= dtop - 6 and (y >= spring or (spring - y) ** 2 * 2.2 < inner ** 2):
                plank = int(x - cx + 8) // 4
                c = 'n' if plank == 0 else 'U' if plank < 3 else 'u'
                if int(x - cx + 8) % 4 == 0:
                    c = 'u' if plank < 3 else 'q'
                if y in (spring + 3, dfoot - 6):
                    c = '1'                                           # iron straps
                if y == spring + 3 and x % 4 == 0 or y == dfoot - 6 and x % 4 == 2:
                    c = '3'
                g[y][x] = c
    for y in (dfoot - 13, dfoot - 12):
        g[y][cx + 4] = 'Y'                                            # the ring
    g[dfoot - 11][cx + 4] = 'y'
    # the footing: a low ring of rough stones, its top seen from above, its face in front
    for y in range(LH):
        for x in range(LW):
            if g[y][x] != '.':
                continue
            back, front = arc(FOOT_Y, FOOT_RX, x, -1), arc(FOOT_Y, FOOT_RX, x)
            if back is None or not (back <= y < front + FOOT_UP):
                continue
            u = (x + 0.5 - cx) / FOOT_RX
            stone = (int((x - cx) // 9 + (y // 5) * 7)) % 5
            if y >= front - 1:                                       # the face, darker to the east
                v = lit(u) - (y - front) / 12
                c = shade_key(v, x, y, '1223', (0.2, 0.45, 0.7))
                if (y - int(front)) % 3 == 2 or (x + (int(y - front) // 3) * 4) % 9 == 0:
                    c = '1'
            else:                                                    # the top, worn flags
                c = '4' if lit(u) > 0.45 else '3'
                if stone == 0:
                    c = '3' if c == '4' else '2'
                if (x + (y // 3) * 5) % 11 == 0:
                    c = '2'
                body = arc(FOOT_Y, half_at(FOOT_Y - 1), x)
                if body is not None and x > cx + 10 and y < body + 6:
                    c = '2' if c in '34' else '1'                    # in the tower's shade
            g[y][x] = c
    # the step to the door, over the footing's face
    for y in range(dfoot, min(LH, dfoot + 9)):
        k = (y - dfoot) // 2
        for x in range(cx - 11 + k, cx + 12 - k):
            g[y][x] = '5' if y == dfoot else '4' if (y - dfoot) % 3 != 2 and x < cx + 6 else '3' if (y - dfoot) % 3 != 2 else '2'
    # the gallery: a stone deck round the top of the body, seen from above, corbels under it
    for y in range(LH):
        for x in range(LW):
            back, front = arc(GY, GHW, x, -1), arc(GY, GHW, x)
            if back is None:
                continue
            u = (x + 0.5 - cx) / GHW
            if back <= y < front:
                c = '3' if lit(u) > 0.45 else '2'                    # the deck
                if int((math.atan2((y - GY) / SQUASH, x + 0.5 - cx) + 4) * 7) % 3 == 0:
                    c = {'3': '2', '2': '1'}[c]                      # its slabs, laid round
                g[y][x] = c
            elif front <= y < front + 4:
                g[y][x] = '2' if y < front + 1 else '1'              # its edge, and under it
                if int(front) + 3 == y and x % 6 == 0:
                    g[y + 1][x] = '1'                                # corbels
                    g[y + 2][x] = 'K'
    # the lantern: a glazed drum on the deck, out by day and lit at night; its stone base, then the glass
    for y in range(LH):
        for x in range(cx - LHW, cx + LHW + 1):
            top, foot = arc(LTOP, LHW, x), arc(GY, LHW, x)
            if top is None or not (top <= y < foot):
                continue
            u = (x + 0.5 - cx) / LHW
            if y > foot - 8:
                c = shade_key(lit(u), x, y, '1234', (0.2, 0.5, 0.8))
            else:
                along = math.asin(max(-1, min(1, u))) * LHW
                mull = int(along + 40) % 9 == 0 or y < top + 2 or foot - 10 <= y < foot - 8
                if mull:
                    c = 'K'
                elif night:                                           # only the keys kept warm
                    c = 'L' if abs(u) < 0.85 else 'Y'
                else:                                                 # unlit: cold dark glass
                    c = cold_glass(u, x, y, top, foot - 10)
            g[y][x] = c
    for x in range(cx - LHW - 1, cx + LHW + 2):                     # the drum's outline
        for y in range(LTOP - 10, GY + 10):
            if g[y][x] == '.' and (g[y][x + 1] != '.' or g[y][x - 1] != '.'):
                g[y][x] = 'K'
    # the dome, red: its base a level circle over the lantern, rising to a vent and a rod
    drx = LHW + 3
    for y in range(LH):
        for x in range(cx - drx, cx + drx + 1):
            u = (x + 0.5 - cx) / drx
            if abs(u) > 1:
                continue
            s = math.sqrt(1 - u * u)
            crown, rim = LTOP - DOME_H * s, LTOP + SQUASH * drx * s
            if not (crown <= y < rim):
                continue
            t = (y - crown) / max(1, rim - crown)                  # 0 at the crown, 1 at the rim
            v = lit(u) * 0.75 + (1 - t) * 0.25 + 0.1
            c = shade_key(v, x, y, 'KrRRo', (0.15, 0.45, 0.85, 0.97))
            if y >= rim - 2:
                c = 'K' if y >= rim - 1 else 'r'                     # the rim's lip, inked
            g[y][x] = c
    vt = int(LTOP - DOME_H) - 5
    for y in range(vt, vt + 6):
        for x in range(cx - 2, cx + 3):
            g[y][x] = 'K' if abs(x - cx) == 2 or y in (vt, vt + 5) else '2' if x < cx else '1'
    for y in range(vt - 4, vt):
        g[y][cx] = 'K'
    # the rail round the deck: posts and two bars, dark; in front of the lantern at the front
    for x in range(cx - GHW, cx + GHW + 1):
        front, back = arc(GY, GHW, x), arc(GY, GHW, x, -1)
        if front is None:
            continue
        front, back = int(front), int(back)
        u = (x + 0.5 - cx) / GHW
        for ry in (front - 9, front - 5):
            g[ry][x] = 'K'
        if x % 5 == 0 or abs(u) > 0.96:
            for ry in range(front - 9, front):
                g[ry][x] = 'K'
        for ry in (back - 9, back - 5):                              # the rail behind, beside the lantern
            if g[ry][x] == '.':
                g[ry][x] = 'K'
        if x % 5 == 0:
            for ry in range(back - 9, back):
                if g[ry][x] == '.':
                    g[ry][x] = 'K'
    # the plinth: one low step of dressed stone as wide as the seven tiles of the foot, the round
    # footing standing on it, so the tower stands on whole cells; its top seen at three quarters,
    # light, its face in front darker, down to the bottom edge
    px0, px1 = (LW - 112) // 2 + 1, (LW + 112) // 2 - 2
    for y in range(LH - 10, LH - 1):
        for x in range(px0, px1 + 1):
            if g[y][x] != '.':
                continue
            if y < LH - 5:                                            # the top, flags
                c = '5' if y == LH - 10 and x < cx else '4' if x < cx else '3'
                if x % 12 == 0:
                    c = '3' if c in '45' else '2'
            elif y == LH - 5:                                         # its front edge
                c = '3' if x < cx else '2'
            else:                                                     # the face, in shade to the east
                c = '2' if x < cx else '1'
                if (x + (y // 2) * 6) % 12 == 0:
                    c = '1'
            g[y][x] = c
    g = ink(g, 'K')
    if night:
        halo(g)
    for x in range(10, LW - 10):                                    # grass at the foot of the footing
        if g[LH - 1][x] == '.' and speck(x, 3, 4) > 0.45:
            g[LH - 1][x] = 'h' if speck(x, 4, 4) > 0.5 else 'G'
            if speck(x, 5, 4) > 0.6:
                g[LH - 2][x] = 'h' if g[LH - 2][x] == '.' else g[LH - 2][x]
    return g

BW, BH = 112, 144                  # the boathouse's sprite, standing on its doors' middle tile
BCX = 56


def boathouse():
    """The boathouse, big enough for the grandfather's boat: a timber building with its gable to
    the sea, slates on the roof, a hoist beam under the apex, the double doors open on the dark
    inside where the boat's bow shows, on a footing of stones. 112x144, stood on the tile of
    its doors' middle: it covers seven tiles across and four rows back. Light from the top left."""
    g = grid(BW, BH)
    cx = BCX
    apex, eave_y, depth = 58, 100, 56          # the front gable's apex and eave line, the roof's depth on screen
    wall_l, wall_r, wall_top, wall_foot = 3, 108, 96, 138   # the footing, two out, is flush with the 7 cells
    slope = (eave_y - apex) / (cx - 2)

    def barge(x):                              # the front edge of the roof at x
        return apex + abs(x - cx) * slope

    # the roof seen from above: two planes between the rear and front barge lines
    for x in range(2, BW - 2):
        front = barge(x)
        for y in range(int(front - depth), int(front) + 1):
            if y < 0:
                continue
            left = x < cx
            along = (front - y) / depth                      # 0 at the front, 1 at the back
            course = (x - 2) // 6 if left else (BW - 3 - x) // 6
            k = (x - 2) % 6 if left else (BW - 3 - x) % 6
            row = int(y + (course % 2) * 4) // 8                 # slates in staggered rows
            if left:
                c = '3' if k == 1 else 'l'
                if k == 0:
                    c = '2'
                if (y + (course % 2) * 4) % 8 == 0:
                    c = '2'                                       # a row's lower edge
                elif speck(course, row, 71) > 0.85:
                    c = '2'                                       # a slate darker than its neighbours
            else:
                c = '2' if k > 0 else '1'
                if (y + (course % 2) * 4) % 8 == 0:
                    c = '1'
                elif speck(course, row, 71) > 0.85:
                    c = 'l'
            if along > 0.92:
                c = '1'                                       # the rear edge
            g[y][x] = c
    for y in range(int(apex - depth), apex + 1):             # the ridge
        if y >= 0:
            g[y][cx - 1] = '4'; g[y][cx] = '3'; g[y][cx + 1] = 'K'
    # the gable end and the front wall: boards and battens, weathered
    for y in range(apex, wall_foot):
        for x in range(wall_l, wall_r + 1):
            if y < barge(x) + 2:
                continue
            b = (x - wall_l) % 7
            v = 1 - (x - wall_l) / (wall_r - wall_l)        # lit on the left
            c = 'n' if v > 0.62 else 'U' if v > 0.22 else 'u'
            if b == 0:
                c = 'u' if v > 0.3 else 'K'                  # a batten's shadow
            elif b == 1:
                c = 'X' if v > 0.5 else 'n' if v > 0.2 else 'U'   # the batten, catching the light
            if speck(x, y // 3, 73) > 0.95 and b > 1:
                c = '3'                                       # silvered by salt
            if y < wall_top and speck(x // 2, y, 74) > 0.9 and b > 1:
                c = 'u'                                       # knots
            g[y][x] = c
    for x in range(wall_l, wall_r + 1):                       # the eave beam across the front
        for y in (wall_top, wall_top + 1, wall_top + 2):
            g[y][x] = 'n' if y == wall_top else 'U' if y == wall_top + 1 else 'u'
    # the barge boards along the front of the roof, lit on the left
    for x in range(0, BW):
        f = barge(x)
        if f > eave_y + 4:
            continue
        for d in range(4):
            y = int(f) + d - 1
            if 0 <= y < BH:
                left = x < cx
                g[y][x] = ('K' if d == 3 else 'n' if d == 0 and left else 'Z' if left else 'U' if d == 0 else 'u')
    for y in range(apex - 4, apex + 2):                        # the finial at the apex
        g[y][cx] = 'K'; g[y][cx - 1] = 'n' if y > apex - 3 else 'K'
    # the hoist beam under the apex, its pulley and rope
    for y in range(apex + 8, apex + 13):
        for x in range(cx - 3, cx + 4):
            g[y][x] = 'K' if y in (apex + 8, apex + 12) or abs(x - cx) == 3 else 'n' if y < apex + 10 else 'U'
    for y in range(apex + 13, apex + 17):
        g[y][cx] = '2'
    for y in range(apex + 17, apex + 21):
        for x in range(cx - 2, cx + 3):
            g[y][x] = 'K' if abs(x - cx) == 2 or y in (apex + 17, apex + 20) else '3'
    for y in range(apex + 21, wall_top - 2):
        g[y][cx] = 'n' if y % 2 else 'U'                       # the rope
    # a round window in the gable, either side of the rope
    for wx in (cx - 16, cx + 16):
        wy = apex + 26
        for y in range(wy - 4, wy + 5):
            for x in range(wx - 4, wx + 5):
                r = math.hypot(x - wx, y - wy)
                if r < 4.6:
                    g[y][x] = 'K' if r > 3.6 else ('1' if x - wx > -1 or y - wy > 0 else '3')
    # the double doors open: the dark inside, the leaves folded back, the boat's bow inside
    dl, dr, dt = cx - 22, cx + 22, wall_top + 6
    for y in range(dt, wall_foot):
        for x in range(dl, dr + 1):
            g[y][x] = 'K' if y < dt + 3 or x in (dl, dr) else '1' if (y - dt) < 10 else 'K'
    gun = dt + 11                                               # the boat's bow, head on, out of the dark:
    for y in range(gun - 3, wall_foot):                         # the stem, the hull flaring to the gunwale
        t_ = (y - gun) / (wall_foot - gun)
        half = 2 if y < gun else 15 * (1 - t_) ** 0.8 + 2
        for x in range(int(cx - half), int(cx + half) + 1):
            u = (x - cx) / max(1, half)
            c = 'n' if u < -0.35 else 'U' if u < 0.3 else 'u'
            if gun + 3 <= y <= gun + 4:
                c = 'R' if u < 0.3 else 'r'                     # its red band
            if y in (gun, gun + 1):
                c = 'X' if u < 0.2 else 'n'                     # the gunwale
            if abs(u) > 0.9 or y == gun - 1:
                c = 'K'
            if abs(x - cx) < 1 and y >= gun:
                c = 'K' if y > gun + 1 else c                   # the stem post
            g[y][x] = c
    for side in (-1, 1):                                        # the leaves, swung back on the wall
        x0 = dl - 12 if side < 0 else dr + 1
        for y in range(dt, wall_foot):
            for x in range(x0, x0 + 12):
                k = (x - x0) % 4
                c = 'U' if k else 'u'
                if side < 0 and k == 1:
                    c = 'n'
                brace = abs((x - x0) - (y - dt) * 11 / (wall_foot - dt) if side < 0 else (x0 + 11 - x) - (y - dt) * 11 / (wall_foot - dt))
                if brace < 1.2 or y in (dt + 3, wall_foot - 4):
                    c = 'u' if side > 0 else 'U'
                if x in (x0, x0 + 11) or y == dt:
                    c = 'K'
                g[y][x] = c
    for y in range(dt - 3, dt):                                 # the lintel over the opening
        for x in range(dl - 2, dr + 3):
            g[y][x] = 'K' if y == dt - 3 else 'U' if x < cx + 10 else 'u'
    # the footing: a course of stones under the walls, the slipway's rails out of the door
    for y in range(wall_foot, BH):
        for x in range(wall_l - 2, wall_r + 3):
            if dl < x < dr:
                g[y][x] = 'K' if y == wall_foot else ('u' if (x - cx) % 16 in (6, 7, 8) else '.' )
                if (x - cx) % 16 == 7 and y > wall_foot:
                    g[y][x] = 'U'
                continue
            st = (x + (y - wall_foot) * 5) // 6
            c = '3' if x < cx else '2'
            if (x + (y - wall_foot) * 5) % 6 == 0 or y == BH - 1:
                c = '1'
            elif st % 3 == 0:
                c = '4' if x < cx else '3'
            g[y][x] = c
    g = ink(g, 'K')
    # volume, as Thornwick's buildings: the west slope's darks lifted, the east slope a step
    # down, the barge boards' shadow on the gable, the eave beam's on the wall, the east edge
    # deeper. The shadow on the ground is the engine's (`wall_shadow` on the tile).
    for x in range(BW):
        f = barge(x)
        for y in range(0, int(f) - 1):
            c = g[y][x]
            if c in '.K':
                continue
            if x < cx - 1:
                g[y][x] = LIGHTER.get(c, c) if c in '12' else c
            elif (x + y) % 3:
                g[y][x] = DARKER.get(c, c)
        if wall_l <= x <= wall_r:
            for d in range(3, 9):
                y = int(f) + d
                if y < wall_top and g[y][x] != '.':
                    g[y][x] = darker(g[y][x], 3 if d < 6 else 1)
            for y in (wall_top + 3, wall_top + 4, wall_top + 5):
                if g[y][x] not in '.K':
                    g[y][x] = DARKER.get(g[y][x], g[y][x])
    for y in range(60, BH):
        for x in range(wall_r - 5, wall_r + 1):
            if g[y][x] not in '.K':
                g[y][x] = DARKER.get(g[y][x], g[y][x])
    return g


def darker(c, n):
    for _ in range(n):
        c = DARKER.get(c, c)
    return c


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


# A striped shell, open like a fan: cream and orange ribs from the hinge to the rim.
SHELL = ['....mmmmm....',
         '..mmWWmWWmm..',
         '.mmNWWNWWNmm.',
         'mWNNWWNWWNNWm',
         'mWWNWWNWWNWWm',
         'mWWNNWNWNNWWm',
         '.mWWNWNWNWWm.',
         '..mWNWNWNWm..',
         '...mmWNWmm...',
         '...mqqqqqm...',
         '...mmmmmmm...']


def grave_shell():
    """The grave with the striped shell left on the grass at the foot of the stone, on the left."""
    g = [list(r) for r in grave()]
    top = len(g) - len(SHELL)
    for y, row in enumerate(SHELL):
        for x, c in enumerate(row):
            if c != '.':
                g[top + y][2 + x] = c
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


DEAD_FIRE = [            # charred logs fallen across each other, grey ash under and around them
    '......32..',
    '.32..3u1..',
    '.1u23u1...',
    '..1uu133..',
    '.32u1uuu2.',
    '3u11411u13',
    '4344354434',
]


def hearth_round(out=False):
    """The living floor's hearth, built against the round wall: a stone chimney breast with a
    fire, 32x40, standing on its tile and rising into the wall above. Frames f0 f1 f2.
    The breast, the mantel and the firebox stay inside the cell (columns 8 to 23, with the ink),
    so the hearth stands on one whole cell between the cupboard and the stairs; the chimney above
    the mantel is narrower still. `out`: the same stones with the fire dead, burnt logs on a bed
    of ash, one frame."""
    frames = []
    for f in range(1 if out else 3):
        g = grid(32, 40)
        for y in range(0, 40):
            for x in range(32):
                half = 5 if y < 18 else 7                             # chimney 10..21, breast 9..22
                u = (x + .5 - 16) / half
                if abs(u) > 1:
                    continue
                c = '4' if u < -0.4 else '3' if u < 0.5 else '2'
                if (x + (y // 4) * 5) % 8 == 0 or y % 4 == 0:
                    c = '1' if u > 0 else '2'
                g[y][x] = c
        for x in range(9, 23):                                        # the mantel
            g[18][x] = 'n'; g[19][x] = 'U'; g[20][x] = 'u'
        for y in range(24, 40):                                       # the firebox, jambs of two
            for x in range(11, 21):
                g[y][x] = 'K' if y < 37 else '1'
        flames = () if out else ((12, 37), (14, 36), (16, 36), (18, 37))
        for i, (x, base) in enumerate(flames):
            hgt = 6 + (i + f) % 3 * 2
            for k in range(hgt):
                xx = x + (1 if (k + f) % 3 == 0 else 0) - (1 if k > hgt - 3 else 0)
                g[base - k][xx] = 'L' if k < 2 else 'O' if k < hgt - 2 else 'o'
                if k < hgt - 3:
                    g[base - k][xx + 1] = 'Y' if k < 3 else 'O'
        for x in range(12, 20):                                       # logs
            g[38][x] = 'U' if x % 4 else 'u'
        if out:
            rows_to(g, 11, 33, DEAD_FIRE)
        rows_to(g, 10, 16, ['..W.', '.WW5'])                          # a pot and a jug on the mantel
        rows_to(g, 19, 16, ['M', 'N'])
        frames.append(('base' if out else f'f{f}', ink(g, 'm')))
    return frames


def dust_sheet():
    """Old furniture under a dust sheet in the attic, 16x24: a square armchair, its back, arms
    and seat showing through the cloth as flat tops and straight sides, the sheet falling in
    straight folds to a hem just off the floor, the chair's wooden feet under it. Warm cloth
    colours, lit on top: never the round grey of a stone."""
    g = grid(16, 24)
    back = (2, 13, 5, 13)                                             # x0, x1, top, bottom
    arms = ((0, 2, 11), (13, 15, 11))                                 # x0, x1, top
    seat_top, hem = 13, 21
    for y in range(24):
        for x in range(16):
            c = None
            if back[0] <= x <= back[1] and back[2] <= y <= back[3]:
                c = 'w' if y <= back[2] + 1 else 'x' if x < back[1] - 1 else 'e'
            for (a0, a1, at) in arms:
                if a0 <= x <= a1 and at <= y <= hem:
                    c = 'w' if y <= at else 'x' if a0 == 0 else 'e'
            if 0 <= x <= 15 and seat_top <= y <= hem and not (x <= 2 or x >= 13):
                c = 'w' if y == seat_top else 'x'
            if c is None:
                continue
            if y > seat_top + 1 and x in (5, 9) and c == 'x':
                c = 'e'                                               # straight folds in the skirt
            if y == hem and x % 4 in (1, 2):
                c = 'e'                                               # the hem, a little uneven
            g[y][x] = c
    for x in range(3, 13):                                            # the shade under the back's top edge
        g[back[3]][x] = 'e' if g[back[3]][x] == 'x' else g[back[3]][x]
    for x in (1, 2, 13, 14):                                          # the chair's feet under the hem
        g[22][x] = 'U' if x in (1, 13) else 'u'
        g[23][x] = 'u'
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


# A blanket off the beds, laid straight over someone on the floor, seen from above: low and flat,
# its hem and fringe on the boards. Only a hint of a head, a body and feet under it, given by light
# and by the woven bands. h light, l the raised cloth, b the cloth, d its shade, e the hem, s S the
# bands (they bow over the legs), f the fringe. The two lowest rows are its base (feet.py): they
# reach two pixels past the cell on each side and no more.
BLANKET = {'e': 'Q', 'd': 'Q', 'b': 'V', 'l': 'A', 'h': 'd', 's': 'w', 'S': 'x', 'f': 'w'}
COVERED = [
    '........................',
    '........................',
    '..bsbbbbbbbbbbbbbbbsbb..',
    '.bbsbbbbbbbbbbbbbbbsbbb.',
    'fbbsbbhhhhbbbbbbbbbsbbbf',
    '.bbsbhllllhbbbbbbbbsbbb.',
    'fbbshlllllllhhhhhhsbbbbf',
    '.bbshlllllllllllllslbbb.',
    'fbbshllllllbllllllslbbbf',
    '.bbshlllllbblllllbsbdbb.',
    'fbbsbllllbbdbbbbbbsbdbbf',
    '.bbsbbbbbbddbbbbbbsddbb.',
    'fbbsdbbbbdddddddddSbbbbf',
    '.bbsbdddddbbbbbbbbbsbbb.',
    'fbbsbbbbbbbbbbbbbbbsbbbf',
    '..esbbbeeebbbbbbeebsee..',
    '....eee...eeeeee..e.....',
    '........................',
]


def covered_body():
    """Someone under a blanket, 24x18: nothing else shows."""
    return [[BLANKET.get(c, '.') for c in r] for r in COVERED]


# ---- the floors, one kind for each storey, and the low partition -----------------------------

FLOOR_KEYS = {
    'flag': ('floor_stone', dict(zip('W54', '443'))),     # the kitchen: dark flagstones
    'oak': ('floor_wood', dict(zip('ZXeE', 'nUnn'))),     # Mum and Dad's: dark boards laid the other way
    'pale': ('floor_wood', dict(zip('ZXeE', 'wxxW'))),    # Gran's: scrubbed white boards
    'dust': ('floor_wood', dict(zip('ZXeE', 'XzzZ'))),    # Grandpa's: grey with twenty-five years of dust
}


def town_frames(name):
    """The frames of a floor in town.sprite: [(frame name, rows)]."""
    with open(os.path.join(ROOT, 'assets', 'sprites', 'tiles', 'town.sprite')) as fh:
        body = fh.read().split(f'sprite {name}\n')[1].split('\nsprite ')[0]
    out = []
    for line in body.split('\n')[1:]:
        if line.startswith('frame '):
            out.append((line[6:], []))
        elif len(line) == 16 and not line.startswith('#'):
            out[-1][1].append(line)
    return out


def floors():
    """[(kind, frames)]: the town's boards and flagstones in the lighthouse's own colours."""
    out = []
    for kind, (src, keys) in FLOOR_KEYS.items():
        frames = []
        for fn, g in town_frames(src):
            if kind == 'oak':
                g = [list(r) for r in zip(*g)]
            frames.append((fn, [[keys.get(c, c) for c in r] for r in g]))
        out.append((kind, frames))
        if kind == 'flag':                                            # a wooden sill where the flags meet the boards
            boards = [list(r) for r in town_frames('floor_wood')[0][1]]
            out.append(('flag_e', [(fn, [r[:6] + list('UnnU') + b[10:] for r, b in zip(g, boards)]) for fn, g in frames]))
    return out


def partition(kind):
    """A partition as high as a person's waist, 16x24, standing on its cell: `h` runs across the
    room; `v` runs away from the viewer and shows only its cap; `v_s` is the near end of a `v`."""
    g = grid(16, 24)
    if kind == 'h':
        for y in range(7, 24):
            for x in range(16):
                g[y][x] = ('m' if y in (7, 11, 23) else 'X' if y == 8 else 'n' if y < 11 else 'u' if y == 22 or x % 5 == 0
                           else 'n' if x % 5 == 1 else 'U')
        return g
    for y in range(24):
        for x in range(3, 14):                                        # the cap, then its side falling to the floor
            front = kind == 'v_s' and y > 11
            edge = x in (3, 13) or (kind == 'v_s' and (y == 23 or (y == 11 and x < 10)))
            if front:
                c = 'u' if y == 22 or x > 9 else 'n' if x == 4 else 'U'
            else:
                c = 'X' if x < 6 else 'n' if x < 9 else 'm' if x == 9 else 'u' if (y % 6) == 5 else 'U'
            g[y][x] = 'm' if edge else c
    return g


def wall_across(floor, end=False):
    """A wall across a room, 16x24: the smooth top seen from above, then its face like the room's
    back wall, with the rail and the skirting. `end`: it stops on the right."""
    f = FLOORS[floor]
    g = grid(16, 24)
    for x in range(16):
        for y in range(24):
            if y in (0, 6, 23):
                c = 'm'
            elif y < 6:
                c = '5' if y == 1 else '3' if y == 5 else '4'
            elif y < 14:
                c = f['shade'] if speck(x, y, 7) > .95 or y == 7 else f['upper']
            else:
                c = f['trim'] if y == 14 else f['lower_shade'] if x % 5 == 0 or y > 20 else f['lower']
            g[y][x] = c
    if end:
        for y in range(24):
            g[y][15] = 'm'
    return g


def rail():
    """The railing on the near side of a hatch, 16x16: a handrail over thin balusters, a post at each end."""
    g = grid(16, 16)
    for x in range(16):
        for y, c in ((2, 'm'), (3, 'X'), (4, 'n'), (5, 'm'), (12, 'm'), (13, 'U'), (14, 'm')):
            g[y][x] = c
    for x in (4, 7, 8, 11):
        for y in range(6, 12):
            g[y][x] = 'U' if x != 8 else 'u'
    for x0 in (0, 13):
        for y in range(16):
            for x in range(x0, x0 + 3):
                g[y][x] = 'm' if y in (0, 15) or x != x0 + 1 else 'X' if y == 1 else 'n'
    return g


def desk_hutch(dusty=False):
    """A writing desk against the wall, 16x24: the town's desk with a row of pigeonholes on its back."""
    g = grid(16, 24)
    with open(os.path.join(ROOT, 'assets', 'sprites', 'tiles', 'town.sprite')) as fh:
        rows = fh.read().split('sprite desk\n')[1].split('frame base\n')[1].split('\n')[:16]
    for y in range(1, 11):
        for x in range(1, 15):
            c = 'n' if y == 1 else 'U' if y in (2, 6) or x in (1, 5, 10, 14) else 'u'
            if c == 'u' and (x * 3 + y // 5 * 5) % 7 < 3 and y % 5 in (0, 4):
                c = 'w' if x % 2 else 'x'                             # rolled papers
            g[y][x] = c
    if dusty:
        for x in (2, 3, 7, 8, 12):
            g[1][x] = '4'
    g = ink(g, 'm')
    rows_to(g, 0, 8, rows)
    return g


def sprites():
    out = []
    out.append((OUT, sprite_text('lh_desk', 16, 24, [('base', desk_hutch())], 'A writing desk with pigeonholes, for the curved wall of the lighthouse.')))
    out.append((OUT, sprite_text('lh_desk_dusty', 16, 24, [('base', desk_hutch(True))], "The grandfather's desk, dust on its shelf.")))
    for kind, frames in floors():
        out.append((OUT, sprite_text(f'lh_floor_{kind}', 16, 16, frames, 'A floor of the lighthouse (tools/art/saltmere.py).')))
    for kind in ('v', 'v_s'):
        out.append((OUT, sprite_text(f'lh_part_{kind}', 16, 24, [('base', partition(kind))], 'The low partition inside the lighthouse.')))
    for floor, end in (('sleep', ''), ('sleep', 'e')):
        out.append((OUT, sprite_text(f'lh_wall_{floor}' + (end and '_' + end), 16, 24, [('base', wall_across(floor, end))], 'A wall across the room, in the lighthouse.')))
    out.append((OUT, sprite_text('lh_rail', 16, 16, [('base', rail())], 'The parapet before a hatch in the lighthouse.')))
    for floor in FLOORS:
        whole = [a[:] for g in ring_pieces(floor, door=floor == 'living') for a in g]
        # The back wall stands on row 2, on the blocking cells 3 and 9, so the furniture of that row
        # is drawn over it; what falls below row 2 stays with the near band.
        if floor == 'sleep':                                          # the door is a structure, drawn before the wall: leave its place open
            for y in range(24, 48):
                for x in range(112 if y < 26 else 113, 128 if y < 26 else 127):
                    whole[y][x] = '.'
        left = [['.'] * 32 + r[:144] for r in whole[:48]]
        right = [['.'] * 48 + r[144:] for r in whole[:48]]
        out.append((OUT, sprite_text(f'lh_{floor}_top', 176, 48, [('base', left)],
                                     f'The lighthouse, {floor} floor: the back of the round wall, rows 0-2, up to column 8 (tools/art/saltmere.py).')))
        out.append((OUT, sprite_text(f'lh_{floor}_top_e', 112, 48, [('base', right)],
                                     f'The lighthouse, {floor} floor: the back of the round wall, rows 0-2, from column 9.')))
        out.append((OUT, sprite_text(f'lh_{floor}_low', RW, RH - 48, [('base', whole[48:])],
                                     f'The lighthouse, {floor} floor: the sides and the near band of the round wall, rows 3-9.')))
    out.append((OUT, sprite_text('lh_hearth', 32, 40, hearth_round(), 'The living floor hearth against the round wall, fire f0 f1 f2.')))
    out.append((OUT, sprite_text('lh_hearth_out', 32, 40, hearth_round(out=True), 'The same hearth with the fire dead: burnt logs and ash.')))
    out.append((OUT, sprite_text('lighthouse_door', LW, LH, [('base', lighthouse()), ('n0', lighthouse(night=True))],
                                 'The lighthouse, whole, stood on its door tile (128x256); the lantern out by day, n0 lit at night with its halo.')))
    out.append((OUT, sprite_text('boathouse', BW, BH, [('base', boathouse())],
                                 "The boathouse, whole, stood on its doors' middle tile (112x144).")))
    out.append((OUT, sprite_text('block', 16, 16, [('base', grid(16, 16))],
                                 'Nothing to draw: it blocks, under the foot of a building drawn whole.')))
    for name, part in zip(('boat_tarp_l', 'boat_tarp_c', 'boat_tarp_r'), thirds(boat_tarp())):
        out.append((OUT, sprite_text(name, 16, 24, [('base', part)], 'The boat under its tarp, a third of it (48x24).')))
    out += [
        (OUT, sprite_text('grave_gramps', 16, 24, [('base', grave())], "The grandfather's grave.")),
        (OUT, sprite_text('grave_gramps_shell', 16, 24, [('base', grave_shell())], "The grandfather's grave, with the striped shell left at its foot.")),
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
        (OUT, sprite_text('covered_body', 24, 18, [('base', covered_body())], 'A blanket laid over someone on the floor.')),
    ]
    return out
