"""Reedholm, the lake town: its walkways, posts, sluices, houses on stilts, the keep and the
fish market. Built on the same pieces as the jetties in bridges.py and the buildings in
buildings.py, so the boards, the stone and the roofs match the rest of the game.

  boardwalk_ne, boardwalk_nw, boardwalk_se, boardwalk_sw
                      the walkway turning a corner: boards fanned round a curve, joining a
                      dock (north-south) on one side and a dock_h (east-west) on the other
  boardwalk_jog_s, boardwalk_jog_e
                      a dock_h that bows south, a dock that bows east, in the middle of the
                      tile: put one inside a run so no run is straight for long
  notch_post_1, notch_post_2, notch_post_3
                      a post in the lake with three painted marks, the water at the top mark,
                      the middle one, the lowest one; below the waterline of the day the wood
                      is dark and green where the water stood
  lily_a, lily_b, lily_flower   lily pads on the water, a floor
  reeds_dense_a       a thick stand of reeds, taller than `reeds`
  lake_sluice_closed, lake_sluice_open
                      a sluice on the lake: a plank gate between two posts under a winch; open,
                      the gate is wound up and the water runs under it
  stilt_house_tall    a narrow house of two floors on piles in the water, plank walls, a steep
                      gabled roof of reed thatch, a landing and a ladder at the door
  keep_tower, keep_wall_h
                      the keep: a low square tower, stone below and a timber gallery above
                      under a hipped roof; the curtain wall between towers in the same build
  fish_stall_l, fish_stall_r   a market stall, two tiles across: an awning sagging between
                      poles over a counter of boards with the catch laid on it
Light from the top left. Standard library only."""
import math
import random

from common import grid, sprite_text
from bridges import board, jag
from shapes import Canvas
import fisher
from buildings import (DARKER, LIGHTER, chimney, ink, lit, paste, post, put, rect, roof3d,
                       shell, speck, stone, underside, window, door, gable)

OUT = 'assets/sprites/tiles/reedholm.sprite'

# the decks the walkway joins: dock runs north-south on x 1..13, dock_h east-west on y 1..11
VX = (1, 13)
HY = (1, 11)


def water_shadow(g, deck):
    """The beam under a deck's south edge, then its shadow on the water, down and to the right."""
    h, w = len(g), len(g[0])
    beam = set()
    for y in range(h):
        for x in range(w):
            if deck[y][x] and y + 1 < h and not deck[y + 1][x]:
                for d, c in ((1, 'U'), (2, 'u')):
                    if y + d < h and not deck[y + d][x]:
                        g[y + d][x] = c
                        beam.add((x, y + d))
    solid = [[deck[y][x] or (x, y) in beam for x in range(w)] for y in range(h)]
    for y in range(h):
        for x in range(w):
            if solid[y][x] or g[y][x] != '.':
                continue
            near = any(0 <= y - dy < h and 0 <= x - dx < w and solid[y - dy][x - dx]
                       for dx, dy in ((0, 1), (1, 0), (1, 1), (0, 2), (2, 0)))
            if near and (x + y) % 2 == 0:
                g[y][x] = 'a'


def edge_ink(g, deck):
    """A dark line where the deck meets the water on its north and west, as on the docks."""
    h, w = len(g), len(g[0])
    for y in range(h):
        for x in range(w):
            if deck[y][x] or g[y][x] not in '.a':
                continue
            if (y + 1 < h and deck[y + 1][x]) or (x + 1 < w and deck[y][x + 1]) or (x > 0 and deck[y][x - 1]):
                g[y][x] = 'm'


def piles_under(g, deck, xs):
    """Piles going down into the water under the deck's south edge at columns xs: two wide,
    lit and shaded, a ripple at the foot, as on dock_h."""
    h = len(g)
    for x in xs:
        bottom = max((y for y in range(h) if deck[y][x]), default=None)
        if bottom is None:
            continue
        foot = min(h - 1, bottom + 6)
        for y in range(bottom + 1, foot):
            put(g, x, y, 'U'); put(g, x + 1, y, 'u')
        put(g, x - 1, foot, 'D'); put(g, x + 2, foot, 'D')
        put(g, x, foot, 'd'); put(g, x + 1, foot, 'd')


def pile_head(g, x, y):
    """The top of a pile coming up through the deck at its edge: a round of end grain, lit,
    its rim the dark of the wood."""
    for dy, row in enumerate(('uuu', 'uZu', 'uuu')):
        for dx, c in enumerate(row):
            if c != '.':
                put(g, x + dx, y + dy, c)


def bollard(g, x, y):
    """A mooring post standing up from the deck, its foot at (x, y): a round post, inked so it
    stands clear of the boards, its cut top showing the end grain, a rope wound round it, its
    shadow on the boards to the east, a coil of rope beside it."""
    top = y - 10
    for yy in range(top, y + 1):                                     # the post
        for dx, c in ((-2, 'm'), (-1, 'n'), (0, 'U'), (1, 'U'), (2, 'u'), (3, 'm')):
            put(g, x + dx, yy, c)
        put(g, x + 4, yy, 'u')                                       # its shadow on the deck
    for dx, c in ((-2, 'm'), (-1, 'Z'), (0, 'Z'), (1, 'X'), (2, 'X'), (3, 'm')):
        put(g, x + dx, top, c)                                       # the cut top, end grain
    for dx in range(-2, 4):
        put(g, x + dx, top - 1, 'm')
    for dx, c in ((-1, 'Z'), (0, 'X'), (1, 'X'), (2, 'z')):          # the rope round it
        put(g, x + dx, y - 5, c)
        put(g, x + dx, y - 4, 'z')
    for dx, dy, c in ((-5, 0, 'X'), (-4, 0, 'Z'), (-5, 1, 'z'), (-4, 1, 'X'), (-3, 1, 'z'), (-4, -1, 'z')):
        put(g, x + dx, y + dy, c)                                     # the coil on the deck


def deck_boards(g, deck, across, seed):
    """Fill the deck: boards laid across the way. across(x, y) is 'h' where the boards run east-west
    (a north-south walk), 'v' where they run north-south (an east-west walk), 's' on a seam."""
    for y in range(16):
        for x in range(16):
            if not deck[y][x]:
                continue
            a = across(x, y)
            if a == 's':
                g[y][x] = 'u'
                continue
            if a == 'h':
                i, k = divmod(y, 4)
                g[y][x] = 'u' if k == 3 else board(k, x, seed + i)
            else:
                i, k = divmod(x, 4)
                g[y][x] = 'u' if k == 3 else board(k, y, seed + i)


def landing(openings, seed=12):
    """A square landing where the walkway turns or branches, `openings` the sides it joins
    ('ne' joins a dock to the north and a dock_h to the east). It meets each dock exactly at the
    edge and runs a pixel wider on its closed sides; its closed corners are cut off at 45
    degrees. The boards stay across the way: on a turn they meet on a mitre from the inner
    corner, on a T they run across the walk that goes straight through. Piles come up at its
    closed corners and go down under its south edge."""
    op = set(openings)
    X0, X1 = (0, 15)
    Y0 = 0
    Y1 = 15 if 's' in op else HY[1] + 1
    if 'w' not in op:
        X0 = VX[0] - 1
    if 'e' not in op:
        X1 = VX[1] + 1
    if 'n' not in op:
        Y0 = HY[0] - 1
    cut = 2
    deck = [[False] * 16 for _ in range(16)]
    for y in range(16):
        for x in range(16):
            if not (X0 <= x <= X1 and Y0 <= y <= Y1):
                continue
            if 'n' in op and y < 2 and not VX[0] <= x <= VX[1]:
                continue
            if 's' in op and y > 13 and not VX[0] <= x <= VX[1]:
                continue
            if 'e' in op and x > 13 and not HY[0] <= y <= HY[1]:
                continue
            if 'w' in op and x < 2 and not HY[0] <= y <= HY[1]:
                continue
            for cx_, cy_, sx, sy, closed in ((X0, Y0, 1, 1, not op & {'n', 'w'}), (X1, Y0, -1, 1, not op & {'n', 'e'}),
                                             (X0, Y1, 1, -1, not op & {'s', 'w'}), (X1, Y1, -1, -1, not op & {'s', 'e'})):
                if closed and (x - cx_) * sx + (y - cy_) * sy < cut:
                    break
            else:
                deck[y][x] = True
    g = grid(16, 16)
    vert = op & {'n', 's'}
    horz = op & {'e', 'w'}
    if len(vert) == 2 or (vert and not horz):
        across = lambda x, y: 'h'
    elif len(horz) == 2 or (horz and not vert):
        across = lambda x, y: 'v'
    else:                                                          # a turn: the mitre from the inner corner
        ix = 16 if 'e' in op else 0
        iy = 0 if 'n' in op else 16

        def across(x, y):
            dv = abs(y + 0.5 - iy)                                 # how far from the dock's edge
            dh = abs(x + 0.5 - ix)                                 # and from the dock_h's
            if abs(dv - dh) < 0.75:
                return 's'
            return 'h' if dv < dh else 'v'
    deck_boards(g, deck, across, seed)
    edge_ink(g, deck)
    water_shadow(g, deck)
    corners = []                                                   # pile heads on the closed edges, clear
    if not op & {'n', 'w'}:                                        # of the mitre and the cut corner
        corners.append((X0 + 1, Y0 + 6))
    if not op & {'n', 'e'}:
        corners.append((X1 - 3, Y0 + 6))
    if not op & {'s', 'w'}:
        corners.append((X0 + 1, Y1 - 8))
    if not op & {'s', 'e'}:
        corners.append((X1 - 3, Y1 - 8))
    for (px, py) in corners:
        pile_head(g, px, py)
    legs = [px + 1 for (px, py) in corners if py > 4]
    if 's' not in op:
        legs += [x for x in (X0 + 2, X1 - 3) if x + 1 not in legs and x - 1 not in legs and x not in legs]
    piles_under(g, deck, sorted(set(legs))[:2])
    return g


def straight_post(axis, seed=7):
    """A stretch of the walkway with its piles showing: a dock_h (axis 'h') or a dock (axis 'v')
    whose pile heads come up through the deck at its edges. Put one every two tiles."""
    from bridges import dock, dock_h
    g = dock_h() if axis == 'h' else dock()
    if axis == 'h':
        for x in (1, 10):
            pile_head(g, x, 0)
    else:
        for y in (5,):
            pile_head(g, 0, y)
            pile_head(g, 11, y)
    return g


def jetty_end(direction, seed=9):
    """The end of a short jetty going `direction` ('s' a dock going south, 'e' a dock_h going east):
    its last boards squared off with the corners cut, piles at the corners, and a mooring post
    standing up at the end, a rope round it."""
    op = {'s': 'n', 'e': 'w'}[direction]
    g = landing(op, seed)
    if direction == 's':
        bollard(g, 8, 11)
    else:
        bollard(g, 10, 11)
    return g


def boardwalk_jog(axis, seed=7, amp=2.0):
    """A dock_h (axis 'h') bowing south, or a dock (axis 'v') bowing east, by amp pixels in the
    middle of the tile and back, its ends where the straight pieces' are."""
    g = grid(16, 16)
    deck = [[False] * 16 for _ in range(16)]
    for a in range(16):
        off = round(amp * math.sin(math.pi * (a + 0.5) / 16))
        i, k = divmod(a, 4)
        if axis == 'h':
            t = HY[0] + jag(i, seed, (0, 1, 2, 1)) + off
            b = HY[1] - jag(i, seed + 7, (0, 0, 1)) + off
            for y in range(t, b + 1):
                deck[y][a] = True
                g[y][a] = 'u' if k == 3 else board(k, y, seed + i)
        else:
            lo = VX[0] + jag(i, seed, (0, 1, 0, 1, 1)) + off
            hi = VX[1] - jag(i, seed + 3, (0, 1, 1, 0)) + off
            for x in range(lo, hi + 1):
                deck[a][x] = True
                g[a][x] = 'u' if k == 3 else board(k, x, seed + i)
    edge_ink(g, deck)
    water_shadow(g, deck)
    if axis == 'h':
        piles_under(g, deck, (2, 10))
    return g


# ---- the posts with the three marks -----------------------------------------------------------

MARK_GAP = 7                   # pixels between the painted marks


def notch_post(level):
    """A post standing in the lake, 16x32, its foot on the water at the bottom of the cell.
    Three marks painted round it: red for the flood at the top, white for the king's still
    between, ochre for the long dry lowest. The water stands at mark `level` (1 the flood,
    today), so the lower the lake the more of the post shows; the stretch the water left is
    dark and green."""
    g = grid(16, 32)
    x0, x1 = 6, 10                                                  # the post, five wide
    water = 28                                                      # the waterline in the sprite
    red = water - 2 - (level - 1) * MARK_GAP                        # where the flood mark is now
    marks = [red, red + MARK_GAP, red + 2 * MARK_GAP]
    top = max(1, red - 10)                                          # the post stands well above the flood mark
    for y in range(top, water):
        for x in range(x0, x1 + 1):
            c = 'n' if x == x0 else 'U' if x < x1 - 1 else 'u'
            if speck(x, y, 3) > 0.9 and x > x0:
                c = 'u'
            g[y][x] = c
    for x in range(x0, x1 + 1):                                     # the top, cut and weathered
        g[top][x] = 'q' if x < x1 - 1 else 'n'
    for y in range(red + 2, water):                                 # the band the water left
        for x in range(x0, x1 + 1):
            c = 'u' if x > x0 else 'U'
            if speck(x, y, 5) > 0.6:
                c = 'i' if x < x1 else 'g'
            g[y][x] = c
    for y, (light, dark) in zip(marks, (('R', 'r'), ('W', '4'), ('Y', 'y'))):
        if y < water:
            for x in range(x0, x1 + 1):
                g[y][x] = light if x < x1 - 1 else dark
                g[y + 1][x] = dark if x < x1 - 1 else 'm'
    g = ink(g, 'm')
    for y in range(water, 32):
        for x in range(16):
            g[y][x] = '.'
    for x in range(x0 - 2, x1 + 3):                                 # rings round its foot
        if x0 - 1 <= x <= x1 + 1:
            put(g, x, water, 'D' if x < x0 + 2 else 'd')
        else:
            put(g, x, water + 1, 'd')
    for x in range(x1 + 1, x1 + 5):                                 # its shadow on the water
        if (x + water) % 2:
            put(g, x, water + 1, 'a')
    return g


# ---- on the water -----------------------------------------------------------------------------

def lily(seed, flower=False):
    """Two or three round pads with their notch, a lit rim, the odd one curling; a flower."""
    g = grid(16, 16)
    pads = {1: ((4, 5, 3.4), (11, 9, 2.8), (5, 12, 2.2)), 2: ((10, 4, 3.0), (4, 10, 3.6)),
            3: ((5, 6, 3.2), (11, 11, 3.0))}[seed]
    for (px, py, r) in pads:
        for y in range(16):
            for x in range(16):
                dx, dy = x + 0.5 - px, (y + 0.5 - py) * 1.25          # flattened: seen at a slant
                d = math.hypot(dx, dy)
                if d > r:
                    continue
                ang = math.atan2(dy, dx)
                if abs(ang - 0.6) < 0.35 and d > r * 0.25:              # the notch
                    continue
                c = 'I' if dx < 0.3 else 'G'
                if d > r - 1.0:
                    c = 'j' if dy < 0 else 'i'
                if abs(ang + 2.0) < 0.5 and d > r * 0.4 and d < r - 1:   # the vein
                    c = 'j'
                g[y][x] = c
        for x in range(int(px - r + 1), int(px + r)):                 # its shadow
            put(g, x + 1, int(py + r / 1.25) + 1, 'a')
    if flower:
        fx, fy = pads[0][0], pads[0][1] - 1
        for dx, dy, c in ((0, 0, 'W'), (-1, 0, 'W'), (1, 0, 'v'), (0, -1, 'W'), (-1, 1, 'v'), (1, 1, 'v'),
                          (0, 1, 'L'), (-2, 1, 'W'), (2, 1, 'v')):
            put(g, fx + dx, fy + dy, c)
    return g


def reeds_dense(seed=0):
    """A thick stand of reeds, 16x24: blades crowded from the water, leaning a little, the ones
    behind darker, brown heads on a few. seed draws another stand."""
    g = grid(16, 24)
    rows = [(2 + seed % 2, 'i', 'g', 6 + seed), (5, 'I', 'i', 4 + seed), (8, 'j', 'I', 1 + seed)]
    for layer, (step, lt, dk, seed) in enumerate(rows):
        x = seed % 3
        while x < 16:
            hgt = 12 + int(speck(x, layer, seed) * 9)
            lean = (speck(x, layer, seed + 1) - 0.5) * 0.35
            foot = 23 - layer
            for k in range(hgt):
                xx = round(x + lean * k)
                put(g, xx, foot - k, lt if k < hgt - 2 or layer < 2 else dk)
                if k < hgt // 2:
                    put(g, xx + 1, foot - k, dk)
            if speck(x, layer, seed + 2) > 0.55:                       # a head
                hx = round(x + lean * hgt)
                for k in range(3):
                    put(g, hx, foot - hgt - k, 'u' if k else 'U')
                    put(g, hx + 1, foot - hgt - k, 'u')
            x += step - 1 + int(speck(x, layer, seed + 3) * 3)
    for x in range(1, 16):                    # the water round the stems, in the pools' tones
        if x % 3:
            put(g, x, 23, 'A' if x % 5 == 2 else 'a')
    return g


# ---- the houses on stilts ---------------------------------------------------------------------

def boards_v(g, x0, y0, x1, y1, seed=1):
    """Plank walls, the boards upright and four wide with a batten on each joint, lit from the
    left; the odd board a shade darker, weathered."""
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            i, k = divmod(x - x0, 4)
            v = lit(x, x0, x1)
            c = 'n' if v > 0.55 else 'U'
            if speck(i, 0, seed) > 0.7:
                c = 'U' if c == 'n' else 'u'
            if k == 3:
                c = 'u'
            elif k == 0 and v > 0.3:
                c = 'q' if c == 'n' else 'n'
            if speck(x, y // 3, seed + 1) > 0.97:
                c = 'u'
            g[y][x] = c


def pile(g, x, y0, y1, wet_from):
    """A pile into the water: oak, three wide, dark and green below the waterline of floods."""
    for y in range(y0, y1 + 1):
        wet = y >= wet_from
        put(g, x, y, 'i' if wet and speck(x, y, 2) > 0.6 else 'U' if wet else 'n')
        put(g, x + 1, y, 'u' if wet else 'U')
        put(g, x + 2, y, 'u')


STAIR = (1, 14)    # the steps down from a stilt house's door, across its middle cell: 14 wide, as stilt_landing


def stilt_stairs(g, W, H, floor):
    """The steps from the door down to the walkway: on the middle cell of the bottom row, as wide
    as stilt_landing, running right down to the cell's foot so they land on its boards with no
    water between. A post and a hand rail each side."""
    cell = W // 2 - 8                                              # the middle cell's west edge
    x0, x1 = cell + STAIR[0], cell + STAIR[1]
    for y in range(floor + 2, H):
        i, k = divmod(y - floor - 2, 3)
        for x in range(x0, x1 + 1):
            g[y][x] = 'q' if k == 0 and x < x1 - 3 else 'n' if k == 0 else 'U' if k == 1 else 'u'
    for y in range(floor + 2, H):                                  # the stringers each side
        put(g, x0 - 1, y, 'U'); put(g, x1 + 1, y, 'u')
    for x in (x0 - 2, x1 + 1):                                     # posts and rails
        for y in range(floor - 4, floor + 4):
            put(g, x, y, 'n'); put(g, x + 1, y, 'U')
    for y in range(floor - 6, floor - 4):
        for x in range(x0 - 4, x0):
            put(g, x, y, 'n')
        for x in range(x1 + 1, x1 + 5):
            put(g, x, y, 'U')


def stilt_landing(side, seed=14):
    """The walkway's landing at the foot of a stilt house's steps: as wide as the steps, square
    under them, the steps' shadow on its first boards, piles under its corners. The walkway
    comes to it from the south ('s', straight on) or from the west or east ('w', 'e', turning
    there). The boards run across the way up the steps."""
    deck = [[False] * 16 for _ in range(16)]
    for y in range(16):
        for x in range(16):
            inside = STAIR[0] <= x <= STAIR[1] and y <= 12
            if side == 's' and y > 12 and VX[0] <= x <= VX[1]:
                inside = True
            if side == 'w' and x < 1 and HY[0] <= y <= HY[1]:
                inside = True
            if side == 'e' and x > 14 and HY[0] <= y <= HY[1]:
                inside = True
            if y > 10 and inside and not (side == 's' and y > 12):   # cut the closed corners
                if (x <= 2 and side != 'w') or (x >= 13 and side != 'e'):
                    if (x <= 2 and x + (12 - y) < 2) or (x >= 13 and (14 - x) + (12 - y) < 2):
                        inside = False
            deck[y][x] = inside
    g = grid(16, 16)
    deck_boards(g, deck, lambda x, y: 'h', seed)
    for y in range(0, 3):                                          # the steps' shadow on the boards
        for x in range(16):
            if deck[y][x] and (y < 2 or (x + y) % 2):
                g[y][x] = DARKER.get(g[y][x], g[y][x])
    edge_ink(g, deck)
    water_shadow(g, deck)
    for px in (1, 12):                                             # pile heads at its corners
        pile_head(g, px, 8)
    if side != 's':
        piles_under(g, deck, (2, 12))
    return g


def stilt_house_tall(night=False):
    """A narrow house of two floors on piles over the water, three tiles across: plank walls,
    a steep reed-thatched roof whose gable faces us, a landing and a ladder at the door on the
    middle cell of the bottom row, piles under the rest."""
    W, H = 48, 112
    g = grid(W, H)
    floor = 92                                                     # the house's floor beam
    for x in (1, 13, 32, 44):                                      # piles, the back row first
        pile(g, x, floor - 2, H - 3, H - 9)
    for x in range(1, W - 1):                                      # the shadow under the house
        for y in range(floor + 2, H - 6):
            if g[y][x] == '.' and (x + y) % 2 == 0:
                g[y][x] = 'a'
    for x in range(3, W - 3):
        put(g, x, floor + 2, 'K')
    boards_v(g, 3, 50, W - 4, floor - 1, seed=4)                   # the walls, two floors
    for x in range(3, W - 3):                                      # the floor beam and the sill between floors
        put(g, x, floor, 'U'); put(g, x, floor + 1, 'u')
        put(g, x, 66, 'U'); put(g, x, 67, 'u')
    for x in (3, W - 5):                                           # corner posts
        post(g, x, 50, floor + 1)
    door(g, W // 2, floor - 1, w=10, h=24, arch=False, leaf='t', dark='Q')
    window(g, 9, 73, 6, 7, night, panes=1, shutters=None)
    window(g, 33, 73, 6, 7, night, panes=1)
    window(g, 19, 55, 10, 8, night, shutters=('t', 'Q'))
    stilt_stairs(g, W, H, floor)
    # the roof: a steep gable facing us, its two slopes of reed thatch running back
    roof_gable(g, W // 2, 34, 50, W // 2 - 1, 26, seed=41)
    underside(g, 3, W - 4, 51, 4)
    return ink(g, 'K')


def stilt_body(g, W, H, floor, wall_top, piles, seed=4):
    """What every house on stilts shares: piles into the water with the shadow under the house,
    plank walls from wall_top down to the floor beam, corner posts, and the steps at the door."""
    for x in piles:
        pile(g, x, floor - 2, H - 3, H - 9)
    for x in range(1, W - 1):
        for y in range(floor + 2, H - 6):
            if g[y][x] == '.' and (x + y) % 2 == 0:
                g[y][x] = 'a'
    for x in range(3, W - 3):
        put(g, x, floor + 2, 'K')
    boards_v(g, 3, wall_top, W - 4, floor - 1, seed=seed)
    for x in range(3, W - 3):
        put(g, x, floor, 'U'); put(g, x, floor + 1, 'u')
    for x in (3, W - 5):
        post(g, x, wall_top, floor + 1)
    stilt_stairs(g, W, H, floor)


def stilt_house_low(night=False):
    """A low house of one floor on piles, three tiles across: plank walls, a deep hipped roof of
    reed thatch coming down low over them, a pipe chimney, the steps at the door."""
    W, H = 48, 96
    g = grid(W, H)
    floor = H - 20
    stilt_body(g, W, H, floor, 45, (1, 13, 32, 44), seed=6)        # eaves high enough for the door
    door(g, W // 2, floor - 1, w=10, h=24, arch=False, leaf='t', dark='Q')
    window(g, 8, 60, 6, 6, night, panes=1, shutters=('t', 'Q'))
    window(g, 34, 60, 6, 6, night, panes=1, shutters=('t', 'Q'))
    underside(g, 3, W - 4, 46, 4)
    roof3d(g, 1, W - 2, 12, 45, 'thatch', hip=12, seed=45)
    for y in range(4, 22):                                          # a pipe chimney, iron
        put(g, 34, y, '3'); put(g, 35, y, '2'); put(g, 36, y, '1')
    for x in range(33, 38):
        put(g, x, 3, '2'); put(g, x, 4, '3')
    return ink(g, 'K')


def stilt_house_long(night=False):
    """A long house on piles, five tiles across: plank walls, a reed-thatched roof hipped at
    both ends with a little gable over the door, shuttered windows, nets hung to dry on the
    wall, the steps at the door in the middle."""
    W, H = 80, 104
    g = grid(W, H)
    floor = H - 20
    stilt_body(g, W, H, floor, 52, (1, 16, 29, 50, 63, 76), seed=8)
    door(g, W // 2, floor - 1, w=10, h=24, arch=False, leaf='t', dark='Q')
    for wx in (12, 58):
        window(g, wx, 60, 8, 7, night, shutters=('t', 'Q'))
    for nx in (24, 49):                                              # nets hung on the wall
        for y in range(56, 74):
            for x in range(nx, nx + 7):
                if (x + y) % 3 == 0 or (x - y) % 3 == 0:
                    put(g, x, y, '3' if y < 70 else '4')
        for x in range(nx - 1, nx + 8):
            put(g, x, 55, 'U')
    underside(g, 3, W - 4, 53, 4)
    roof3d(g, 1, W - 2, 14, 52, 'thatch', hip=16, seed=46)
    gable(g, W // 2, 34, 50, 12, 'thatch', depth=6)                  # the little gable over the door
    for y in range(36, 50):                                          # its face of boards
        half = (y - 34) / 16 * 11
        for x in range(int(W // 2 - half), int(W // 2 + half) + 1):
            g[y][x] = 'u' if x % 3 == 2 else ('n' if x < W // 2 else 'U')
    return ink(g, 'K')


def roof_gable(g, cx, ya, yg, hw, depth, seed=1, kind='thatch'):
    """A roof whose gable faces us, seen from above: the gable a triangle of boards from its
    apex (cx, ya) to its eaves (cx +- hw, yg); the two slopes run back from its edges, depth
    pixels, the west lit and the east in shade, their courses parallel to the eaves, a thick
    cut edge at the front and a ridge down the middle."""
    from buildings import roof_px
    for y in range(ya, yg + 1):                                     # the gable's boards
        half = (y - ya) / (yg - ya) * hw
        for x in range(int(cx - half), int(cx + half) + 1):
            k = x % 3
            g[y][x] = 'u' if k == 2 else ('n' if x < cx else 'U')
    vy = ya + (yg - ya) // 2                                        # a round vent
    for y in range(vy - 3, vy + 3):
        for x in range(cx - 3, cx + 3):
            if math.hypot(x + 0.5 - cx, y + 0.5 - vy) < 2.6:
                g[y][x] = 'K'
    for y in range(ya - depth - 2, yg + 1):
        for x in range(cx - hw - 1, cx + hw + 2):
            off = abs(x + 0.5 - cx)
            if off > hw + 1:
                continue
            edge = ya + off / hw * (yg - ya)
            d = edge - y
            if d < 0 or d > depth:
                continue
            west = x < cx
            t = 1 - d / depth
            c = roof_px(kind, x, int(depth - d), 0, t, 0.85 if west else 0.2, seed)
            if not west:
                c = DARKER.get(c, c)
            if d < 3:                                               # the thick cut edge
                c = ('Z' if d < 1 else 'X') if west else ('z' if d < 1 else 'u')
            g[y][x] = c
    for y in range(ya - depth, ya + 1):                             # the ridge
        put(g, cx - 1, y, 'Z'); put(g, cx, y, 'X'); put(g, cx + 1, y, 'u')


# ---- the shore and the market: boats, nets, the lake bed --------------------------------------

def boat_beached(side):
    """An open boat pulled up on the shore, 32x16, tilted on its keel: its inside showing, two
    thwarts, an oar laid in it, its hull dark and wet at the foot, its shadow on the sand. side
    'l' has its bow to the west, 'r' to the east."""
    g = grid(32, 16)
    for y in range(2, 13):
        for x in range(2, 30):
            u = (x - 2) / 27                                         # bow at u=0
            half = 5.2 * min(1.0, u / 0.5)                         # pointed bow, flat stern
            cy = 7
            if abs(y + 0.5 - cy) > half:
                continue
            inner = abs(y + 0.5 - cy) < half - 2
            if inner:
                c = 'U' if y < cy else 'n'                            # the planks inside, lit on the far side
                if (x - 2) % 6 == 0:
                    c = 'u'
            else:
                c = 'N' if y < cy else 'M'                            # the painted gunwale
                if y > cy:
                    c = 'u'
            g[y][x] = c
    for y in range(3, 12):                                           # the transom, square across the stern
        if g[y][29] != '.':
            g[y][29] = 'u'; g[y][28] = 'U' if g[y][28] != '.' else '.'
    for tx in (11, 20):                                              # thwarts
        for y in range(4, 11):
            if g[y][tx] in 'Un':
                g[y][tx] = 'q'; g[y][tx + 1] = 'n'
    for k in range(18):                                              # an oar laid in it
        put(g, 6 + k, 6 + k // 9, 'X' if k < 14 else 'Z')
    g = ink(g, 'm')
    for x in range(4, 30):                                           # its shadow on the sand
        if (x % 2) == 0:
            put(g, x, 14, 'e')
    if side == 'r':
        g = [row[::-1] for row in g]
    return g


def net_rack():
    """A net hung to dry, 16x32: two poles driven in, a line between, the net sagging from it in
    a diamond mesh, cork floats along its foot."""
    g = grid(16, 32)
    for px in (1, 13):
        for y in range(4, 31):
            put(g, px, y, 'n'); put(g, px + 1, y, 'U')
        put(g, px, 3, 'q'); put(g, px + 1, 3, 'n')
    for x in range(2, 14):
        put(g, x, 6, 'X')
    for y in range(7, 24):
        sag = round(2 * math.sin(math.pi * (y - 7) / 16))
        for x in range(3, 13):
            if (x + y) % 4 == 0 or (x - y) % 4 == 0:
                put(g, x, y + sag // 2, '4' if y < 18 else '3')
    for x in range(3, 13, 3):                                         # floats
        put(g, x, 24, 'N'); put(g, x + 1, 24, 'q')
    return ink(g, 'm')


def drying_rack():
    """Fish hung to dry, 16x32: a low rack, two short forked posts and two poles across, a big
    fish slung under each by its head and tail, the lower one turned the other way."""
    g = grid(16, 32)
    for px in (0, 14):                                                # the posts, forked at the top
        for y in range(13, 31):
            put(g, px, y, 'U'); put(g, px + 1, y, 'u')
        put(g, px, 12, 'U'); put(g, px + 1, 11, 'U')
    for py in (13, 21):                                               # the poles across
        for x in range(0, 16):
            put(g, x, py, 'n'); put(g, x, py + 1, 'u')
    draw_fish(g, 2, 15)
    draw_fish(g, 2, 23, flip=True)
    return ink(g, 'm')


def fish_basket():
    """A round basket of the catch, 16x16: woven reed, the fish heaped in it, tails up."""
    g = grid(16, 16)
    for y in range(6, 15):
        for x in range(2, 14):
            if abs(x + 0.5 - 8) > 6 - (y - 6) * 0.15:
                continue
            g[y][x] = 'Y' if (x + y) % 2 else 'y'
    for x in range(2, 14):
        put(g, x, 6, 'L' if x < 9 else 'Y')
    for fx, fy in ((4, 4), (7, 3), (10, 4)):
        for dx, dy, c in ((0, 0, '4'), (1, 0, '5'), (0, 1, '3'), (1, 1, '4'), (2, 1, 'D'), (0, 2, '3'), (1, 2, '3')):
            put(g, fx + dx, fy + dy, c)
        put(g, fx - 1, fy - 1, '3'); put(g, fx + 1, fy - 1, '3')
    return ink(g, 'm')


def lakebed():
    """The lake's bed where the water has drawn back, 64x64: wet mud, pebbles, a few shells and
    puddles holding the sky, weed lying where it was left."""
    g = grid(64, 64)
    def smooth(x, y, n, seed):                                         # value noise that wraps at 64
        cx, cy = x * n / 64, y * n / 64
        x0, y0 = int(cx), int(cy)
        fx, fy = cx - x0, cy - y0
        fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
        at = lambda i, j: speck(i % n, j % n, seed)
        top = at(x0, y0) * (1 - fx) + at(x0 + 1, y0) * fx
        bot = at(x0, y0 + 1) * (1 - fx) + at(x0 + 1, y0 + 1) * fx
        return top * (1 - fy) + bot * fy
    for y in range(64):
        for x in range(64):
            v = smooth(x, y, 8, 31) * 0.7 + smooth(x, y, 16, 32) * 0.3
            dith = ((x + y) % 2) * 0.06                                # a light dither between tones
            c = 'z' if v + dith < 0.42 else 'X' if v + dith < 0.66 else 'e'
            g[y][x] = c
    for i in range(14):                                                # pebbles
        px, py = int(speck(i, 0, 33) * 62), int(speck(i, 1, 33) * 62)
        put(g, px, py, '4'); put(g, px + 1, py, '3'); put(g, px, py + 1, '2')
    for i in range(4):                                                 # puddles, round, the sky in them
        px, py = int(speck(i, 2, 34) * 52) + 5, int(speck(i, 3, 34) * 54) + 4
        rx, ry = 3.5 + speck(i, 6, 34) * 1.5, 2.2
        for y in range(py - 3, py + 4):
            for x in range(px - 5, px + 6):
                d = math.hypot((x + 0.5 - px) / rx, (y + 0.5 - py) / ry)
                if d < 1:
                    put(g, x, y, 'd' if (y < py - 0.5 and x < px) else 'A')
                elif d < 1.3 and y > py:
                    put(g, x, y, 'Z')                                  # the wet rim under it
    for i in range(6):                                                 # weed left lying
        px, py = int(speck(i, 4, 35) * 58), int(speck(i, 5, 35) * 60)
        for k in range(5):
            put(g, px + k, py + (k % 2), 'i' if k % 2 else 'I')
    return g


def cobble_flooded(phase=0):
    """The low square under a hand of water when the lake rose, 64x64, three frames: the cobbles
    of `cobble` seen through it, gone teal, ripples of light drifting over."""
    import re
    import os
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'assets', 'sprites', 'tiles', 'town.sprite')
    text = open(path).read()
    block = text[text.index('sprite cobble\n'):]
    rows = [r for r in block.split('\n')[3:67]]
    tint = {'4': 'd', '5': 'D', '3': 'A', '2': 'a', '1': 'b', 'x': 'd', 'w': 'D', 'X': 'A', 'z': 'a', 'e': 'A',
            'E': 'd', 'Z': 'd', 'f': 'D', 'W': 'D', 'u': 'a', 'U': 'A', 'n': 'd', 'm': 'b', 'K': 'b'}
    g = [[tint.get(c, 'A') for c in r[:64]] for r in rows]
    for y in range(64):
        for x in range(64):
            if (x * 3 + y * 7 + phase * 5) % 23 == 0 or (x * 5 - y * 3 + phase * 7) % 31 == 0:
                g[y][x] = 'D'
    return g


# ---- the keep ---------------------------------------------------------------------------------

def stone_band(g, x0, y0, x1, y1, period=16, seed=3, course=6):
    """Courses of stone that repeat every `period` pixels across, so a wall of tiles joins up:
    each stone lit on its top row, mortar the darkest, the face a shade darker to the east of
    every stone so the courses have relief."""
    for y in range(y0, y1 + 1):
        row = (y - y0) // course
        sy = (y - y0) % course
        cuts = (0, 7, 12) if row % 2 == 0 else (3, 10)
        for x in range(x0, x1 + 1):
            px = x % period
            joint = px in cuts
            nxt = min([c for c in cuts if c > px] + [period])
            v = speck(px // 4, row, seed)
            c = '3' if v > 0.4 else '2'
            if sy == 0:
                c = '4' if c == '3' else '3'
            if nxt - px == 1 and sy:
                c = '1' if c == '2' else '2'                        # the stone's shaded east end
            if joint or sy == course - 1:
                c = '1'
            if sy == course - 2 and not joint and v < 0.3:
                c = 'i'                                             # a little moss in the lowest joints
            g[y][x] = c


def gallery(g, x0, y0, x1, y1, period=16):
    """The timber gallery on top of the stone: upright boards, a beam top and bottom, dark
    openings between posts to shoot from."""
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            k = x % 4
            c = 'u' if k == 3 else 'n' if k == 0 else 'U'
            g[y][x] = c
    for x in range(x0, x1 + 1):
        g[y0][x] = 'n'; g[y0 + 1][x] = 'U'
        g[y1][x] = 'U'; g[y1 - 1][x] = 'u'
    for x in range(x0, x1 + 1):
        px = x % period
        if 5 <= px <= 9:                                            # an opening every period
            for y in range(y0 + 4, y1 - 3):
                g[y][x] = 'K' if px > 5 else 'u'


def keep_wall_h():
    """The keep's curtain wall, east-west, 16x40: stone below, a timber gallery on top under a
    slate cap; it repeats across, the openings one a tile."""
    g = grid(16, 40)
    for y in range(1, 7):                                           # a lean-to of boards over the gallery,
        for x in range(16):                                         # its edge thick at the front
            k = x % 4
            c = 'n' if y < 3 else 'U'
            if k == 3:
                c = 'u'
            if y == 1:
                c = 'm'
            if y == 5:
                c = 'q' if x % 4 else 'n'
            if y == 6:
                c = 'u'
            g[y][x] = c
    gallery(g, 0, 7, 15, 18)
    stone_band(g, 0, 19, 15, 39, seed=5)
    underside(g, 0, 15, 19, 3)
    return g


def keep_wall_h_b():
    """The curtain wall with a buttress: the same build as keep_wall_h, the gallery closed on
    this tile, and a stone buttress stepping out from the wall below it, its face lit, its east
    side in shade, its top sloped to shed the rain; put it between plain stretches."""
    g = keep_wall_h()
    for y in range(7 + 4, 18 - 3):                                  # close the gallery's opening
        for x in range(5, 10):
            g[y][x] = 'u' if x % 4 == 3 else 'n' if x % 4 == 0 else 'U'
    x0, x1 = 4, 10                                                  # the buttress
    for y in range(24, 40):
        for x in range(x0, x1 + 1):
            row = (y - 24) // 5
            c = '4' if x < x0 + 3 else '3'
            if (y - 24) % 5 == 4 or (x == x0 + 3 + (row % 2) * 2 and (y - 24) % 5):
                c = '2'
            if (y - 24) % 5 == 0:
                c = '5' if x < x0 + 3 else '4'
            g[y][x] = c
        g[y][x1 + 1] = '2'; g[y][x1 + 2] = '1'                     # its side in shade
        if y > 26:
            g[y][x1 + 3] = '1' if y % 2 else g[y][x1 + 3]           # and its shadow on the wall
    for k in range(4):                                              # the sloped top
        for x in range(x0, x1 + 3):
            g[20 + k][x] = '5' if k < 2 and x < x1 else '4' if k < 3 else '3'
        g[20 + k][x0 - 1] = 'm'
    for x in range(x0 - 1, x1 + 4):
        g[19][x] = 'm'
    for y in range(20, 40):
        g[y][x0 - 1] = 'm'
        g[y][x1 + 3] = 'm' if y < 24 else g[y][x1 + 3]
    return g


def keep_wall_v():
    """The curtain wall running north-south, 16x16, seen from above: the board lean-to over its
    walk runs down the middle, lit on its west slope, shaded on its east; the stone shows a
    little on each side, the west face lit, the east in shade. It repeats down the map."""
    g = grid(16, 16)
    for y in range(16):
        for x in range(2, 14):
            if x < 4:
                c = '4' if (y // 4 + x) % 3 else '3'                 # the stone's west face, lit
                if y % 4 == 3:
                    c = '2'
            elif x > 11:
                c = '2' if (y // 4 + x) % 3 else '1'                 # its east face, in shade
                if y % 4 == 3:
                    c = '1'
            elif x < 8:
                c = 'n' if y % 4 else 'u'                            # the lean-to's lit slope
                if x == 4:
                    c = 'q' if y % 4 else 'U'
            else:
                c = 'U' if y % 4 else 'u'                            # its shaded slope
            if x == 7 or x == 8:
                c = 'Z' if x == 7 else 'u'                           # the ridge board
            g[y][x] = c
        g[y][1] = 'm'; g[y][14] = 'm'
    return g


def keep_tower(b=False):
    """A low square tower of the keep, whole, three tiles across and two rows back: stone with
    quoins at the corners, a slit window, a timber gallery jutting out on corbels under a
    hipped slate roof that shows its thickness at the eave. b: a squatter one, two small
    windows in place of the slit, the gallery's openings spaced otherwise, so four towers are
    not all alike."""
    W, H = 48, 112
    g = grid(W, H)
    if b:
        return keep_tower_b()
    x0, x1 = 3, 44                                                  # the stone body; its plinth, two out, is flush with the cells
    stone_band(g, x0, 60, x1, H - 6, seed=8)
    for y in range(60, H - 6):                                      # the east edge turns away from the light
        for x in range(x1 - 6, x1 + 1):
            g[y][x] = DARKER.get(g[y][x], g[y][x])
    for qy in range(60, H - 6, 8):                                  # quoins: big dressed stones at the corners
        w = 6 if (qy // 8) % 2 else 4
        rect(g, x0, qy, x0 + w - 1, qy + 6, '4'); rect(g, x0, qy, x0 + w - 1, qy, '5')
        rect(g, x1 - w + 1, qy, x1, qy + 6, '2'); rect(g, x1 - w + 1, qy, x1, qy, '3')
        rect(g, x0, qy + 7, x1 if False else x0 + w - 1, qy + 7, '1')
        rect(g, x1 - w + 1, qy + 7, x1, qy + 7, '1')
    for y in range(74, 90):                                         # a slit window, deep
        put(g, 22, y, '1'); put(g, 23, y, 'K'); put(g, 24, y, 'K'); put(g, 25, y, '2')
    rect(g, 20, 73, 27, 73, '5'); rect(g, 20, 90, 27, 90, '4')
    stone_band(g, x0 - 2, H - 6, x1 + 2, H - 1, seed=9, course=3)    # the plinth, a step out
    for x in range(x0 - 2, x1 + 3):
        put(g, x, H - 6, '5' if x < x1 - 4 else '3')
    for cx in range(x0 + 1, x1, 7):                                 # corbels under the gallery
        rect(g, cx, 58, cx + 2, 62, 'U'); put(g, cx, 62, 'n'); rect(g, cx + 1, 63, cx + 2, 63, 'u')
    gallery(g, x0 - 3, 40, x1 + 3, 58, period=13)
    for y in range(40, 59):                                         # the gallery's east end in shade
        for x in range(x1 - 3, x1 + 4):
            g[y][x] = DARKER.get(g[y][x], g[y][x])
    underside(g, x0 - 3, x1 + 3, 59, 3)
    roof3d(g, 1, W - 2, 6, 42, 'slate', hip=16, seed=44)
    return ink(g, 'K')


def keep_tower_b():
    W, H = 48, 100
    g = grid(W, H)
    x0, x1 = 3, 44
    stone_band(g, x0, 54, x1, H - 6, seed=12)
    for y in range(54, H - 6):
        for x in range(x1 - 6, x1 + 1):
            g[y][x] = DARKER.get(g[y][x], g[y][x])
    for qy in range(54, H - 6, 8):
        w = 4 if (qy // 8) % 2 else 6
        rect(g, x0, qy, x0 + w - 1, qy + 6, '4'); rect(g, x0, qy, x0 + w - 1, qy, '5')
        rect(g, x1 - w + 1, qy, x1, qy + 6, '2'); rect(g, x1 - w + 1, qy, x1, qy, '3')
    for wx in (14, 28):                                             # two small deep windows
        rect(g, wx - 1, 67, wx + 5, 67, '5')
        for y in range(68, 76):
            put(g, wx, y, '1'); put(g, wx + 1, y, 'K'); put(g, wx + 2, y, 'K'); put(g, wx + 3, y, 'K'); put(g, wx + 4, y, '2')
        rect(g, wx - 1, 76, wx + 5, 76, '4')
    stone_band(g, x0 - 2, H - 6, x1 + 2, H - 1, seed=13, course=3)
    for x in range(x0 - 2, x1 + 3):
        put(g, x, H - 6, '5' if x < x1 - 4 else '3')
    for cx in range(x0 + 3, x1, 9):
        rect(g, cx, 52, cx + 2, 56, 'U'); put(g, cx, 56, 'n'); rect(g, cx + 1, 57, cx + 2, 57, 'u')
    gallery(g, x0 - 3, 36, x1 + 3, 52, period=17)
    for y in range(36, 53):
        for x in range(x1 - 3, x1 + 4):
            g[y][x] = DARKER.get(g[y][x], g[y][x])
    underside(g, x0 - 3, x1 + 3, 53, 3)
    roof3d(g, 1, W - 2, 8, 38, 'slate', hip=20, seed=47)
    return ink(g, 'K')


def keep_gate(night=False):
    """The keep's gate, whole, three tiles across: a gatehouse of stone with the timber gallery
    over it, a round arch with the two oak leaves folded back inside, the passage dark beyond,
    a lantern either side; stood on the passage, which is walkable."""
    W, H = 48, 96
    g = grid(W, H)
    x0, x1 = 1, 46                                                  # flush with the three cells
    stone_band(g, x0, 50, x1, H - 1, seed=15)
    for y in range(50, H):
        for x in range(x1 - 5, x1 + 1):
            g[y][x] = DARKER.get(g[y][x], g[y][x])
    cx, top = W // 2, 66                                             # the arch
    for y in range(top - 3, H):
        for x in range(cx - 11, cx + 11):
            r = math.hypot(x + 0.5 - cx, y - (top + 8))
            if y < top + 8 and r > 11:
                continue
            g[y][x] = '4' if x < cx else '3'                         # voussoirs and jambs, dressed
            if y < top + 8 and r > 8.5 and int(math.degrees(math.atan2(y - top - 8, x + 0.5 - cx))) % 25 < 3:
                g[y][x] = '2'
    for y in range(top, H):
        for x in range(cx - 8, cx + 8):
            r = math.hypot(x + 0.5 - cx, y - (top + 8))
            if y < top + 8 and r > 8:
                continue
            g[y][x] = 'K' if y < H - 6 else '1'                       # the passage, its floor a little lit
    for side in (-1, 1):                                             # the leaves, folded back
        lx = cx - 8 if side < 0 else cx + 5
        for y in range(top + 6, H - 1):
            for x in range(lx, lx + 3):
                g[y][x] = 'U' if (x - lx) == 1 else 'u'
            if y in (top + 10, H - 6):
                for x in range(lx, lx + 3):
                    g[y][x] = '2'
    for lx in (cx - 15, cx + 13):                                    # lanterns
        rect(g, lx, 70, lx + 2, 74, 'O' if night else 'y'); put(g, lx + 1, 69, '2'); put(g, lx + 1, 75, '2')
        if night:
            put(g, lx + 1, 72, 'L')
    for cxx in range(x0 + 2, x1, 8):
        rect(g, cxx, 48, cxx + 2, 52, 'U'); put(g, cxx, 52, 'n')
    gallery(g, 0, 32, W - 1, 48, period=14)                          # the gallery over the walls, to the edge
    underside(g, 0, W - 1, 49, 3)
    roof3d(g, 1, W - 2, 6, 34, 'slate', hip=10, seed=48)
    return ink(g, 'K')


# ---- the lake: the old pier, the ford, the keep's reflection, the shrine ---------------------

def pier_stones(g, x0, x1, y0, y1, seed, wet=False):
    """The old pier's deck: big flags of stone, the joints dark, weed in the joints and on the
    edges; wet, it is all darker and greener, just come out of the lake."""
    for y in range(y0, y1 + 1):
        row = (y - y0) // 5
        for x in range(x0, x1 + 1):
            off = (row % 2) * 4
            jx = (x - x0 + off) % 7 == 0
            jy = (y - y0) % 5 == 4
            c = '4' if speck((x + off) // 7, row, seed) > 0.4 else '3'
            if (y - y0) % 5 == 0 and not jx:
                c = '5' if c == '4' else '4'
            if jx or jy:
                c = '2'
            weed = speck(x, y, seed + 1)
            if (jx or jy or x in (x0, x1)) and weed > 0.45:
                c = 'I' if weed > 0.75 else 'i'
            elif weed > 0.93:
                c = 'j'
            if wet:
                c = DARKER.get(c, c) if c in '345' else c
            g[y][x] = c


def dock_old_moss(end=False, wet=False):
    """The old pier, north-south: a causeway of stone flags grown over with weed, its east face
    in shade, the lake lapping at it; end: its last flags squared off with a step down."""
    g = grid(16, 16)
    y1 = 11 if end else 15
    pier_stones(g, 2, 12, 0, y1, seed=21, wet=wet)
    for y in range(0, y1 + 1):                                       # the east face, in shade
        g[y][13] = '2'; g[y][14] = '1' if y % 3 else 'i'
        g[y][1] = 'm'; g[y][15] = 'm'
    if end:
        for x in range(1, 15):                                       # the end face and a step
            g[12][x] = '2'; g[13][x] = '1' if x % 4 else 'i'
            g[14][x] = 'D' if x % 2 else 'd'
    for y in range(0, y1 + 1, 4):                                    # the water lapping on the sides
        put(g, 0, y, 'D'); put(g, 15, y + 2, 'd')
    return g


# the wooden pier under the high lake, read from above by its planks: one every four rows, three
# tall with a crack of water between. Per cell: (the missing plank, a shifted plank and how far,
# the plank sagging askew); the rows are 0, 4, 8, 12.
SUNK_PIER = ((8, (4, 2), None), (0, (12, -2), 8), (12, (0, 1), 4))


def dock_old_sunk(v=0, end=False, start=False):
    """The old wooden pier under the lake while it is high, seen from above through the water: its
    planks across, almost as wide as the pier, close together with a crack of water between, a
    few missing, shifted or sagging askew; the two beams under them run at the same place
    through every cell, edge to edge, faint in the cracks. Only the planks differ by cell. A step darker than the lake, and fainter the further it runs from the shore: start is
    the cell that leaves the sand, the plainest, with a pair of piles standing at its sides;
    the middle cells (v picks one of three) are a little fainter; end, the pier's head, is
    faintest, its last planks broken off short at different lengths."""
    g = grid(16, 16)
    seed = 40 + v * 13 + (7 if end else 0) + (3 if start else 0)
    gone, (sy, sdx), askew = ((None, (None, 0), None) if start else
                              ((None, (8, 1), None) if end else SUNK_PIER[v % 3]))
    fade = 2 if end else (0 if start else 1)                         # 0 plain .. 2 faintest
    for py in (0, 4, 8, 12):
        if py == gone or (end and py == 12):
            continue
        dx = sdx if py == sy else 0
        x0 = 2 + dx + (speck(py, 0, seed) > .6)
        x1 = 13 + dx - (speck(py, 1, seed) > .6)
        if end:                                                      # broken off short, unevenly
            x1 -= (0, 2, 5)[py // 4]
            x0 += (0, 1, 0)[py // 4]
        for x in range(x0, x1 + 1):
            sag = 1 if py == askew and x > 8 else 0
            for r in range(3):
                y = py + r + sag
                if y > 15:
                    continue
                c = 'a'                                              # fainter rows: the grey of wood deep down
                if r > 2 - fade or (fade == 2 and speck(x, y, seed + 5) > .45):
                    c = 'V'
                elif r == 0 and fade == 0 and speck(x, py, seed + 3) > .82:
                    c = 'V'                                          # a worn spot
                put(g, x, y, c)
    for bx, last in ((4, 12 if end else 15), (11, 10 if end else 15)):  # the beams, at the same place in
        for y in range(last + 1):                                    # every cell, faint in the cracks
            if g[y][bx] == '.':
                put(g, bx, y, 'V')
    if start:                                                        # a pair of piles where it leaves the sand
        for px in (0, 14):
            put(g, px, 1, 'z'); put(g, px + 1, 1, 'z')
            put(g, px, 2, 't'); put(g, px + 1, 2, 't')
            for fx, fy in ((px - 1, 2), (px + 2, 2), (px, 3), (px + 1, 3)):
                if 0 <= fx < 16 and g[fy][fx] == '.':
                    put(g, fx, fy, 'd')                              # a thread of foam round each
    return g


def pier_plaque(tip=False):
    """The plaque at the end of the old pier, 16x24: a low wide block of stone, its top sloped
    toward us, a plate of bronze set in its face with three worn lines on it, weed at its foot.
    tip: only its top shows above the water, the lake one mark down."""
    g = grid(16, 24)
    for y in range(12, 22):                                          # the block
        for x in range(1, 15):
            c = '4' if x < 10 else '3'
            if x >= 13:
                c = '2'
            g[y][x] = c
    for y in range(9, 12):                                           # its sloped top
        for x in range(1 + (11 - y), 15 - (11 - y) // 2):
            g[y][x] = '5' if x < 10 else '4'
    for y in range(14, 19):                                          # the bronze plate, small and bright
        for x in range(4, 11):
            g[y][x] = 'y' if x in (4, 10) or y in (14, 18) else 'Y'
    for ly in (15, 17):                                              # two worn lines on it
        for x in range(5, 10):
            if speck(x, ly, 3) > 0.3:
                put(g, x, ly, 'y')
    for y in range(19, 22):
        for x in range(1, 15):
            if speck(x, y, 9) > 0.5 and not (4 <= x <= 10 and y < 19):
                g[y][x] = 'i' if speck(x, y, 10) > 0.5 else 'I'
    g = ink(g, 'm')
    if tip:
        for y in range(13, 24):
            for x in range(16):
                g[y][x] = '.'
        for x in range(0, 16):                                       # the waterline against the stone:
            put(g, x, 13, 'D' if x < 5 else 'a')                     # foam in the light, wet dark in its shade
    return g


def ford_stone(seed=1):
    """A flat stepping stone in the lake: round, lit on its top, wet and dark at the waterline,
    a ring of ripples round it. A floor, walked on."""
    g = grid(16, 16)
    cx, cy, rx, ry = (8, 7, 6.2, 4.6) if seed == 1 else (7, 8, 5.6, 4.2)
    for y in range(16):
        for x in range(16):
            d = math.hypot((x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry)
            if d < 1:
                c = '4' if (x - cx) + (y - cy) < 0 else '3'
                if d > 0.75:
                    c = '2' if y > cy else '3'
                if speck(x, y, seed) > 0.9:
                    c = 'i'
                g[y][x] = c
            elif d < 1.25 and y > cy - 1:
                g[y][x] = '1' if d < 1.1 else 'a'                    # the wet foot and its shadow
            elif d < 1.45 and (x + y) % 3 == 0:
                g[y][x] = 'D'
    return g


# The keep as reedholm.toml stands it, for its reflection: (sprite, cell x, cell y), the cells
# of the map. The reflection is drawn from these, so it keeps the keep's own outline.
KEEP_PIECES = (
    ('keep_wall_h', 50, 7), ('keep_wall_h_b', 51, 7), ('keep_wall_h', 52, 7), ('keep_wall_h_b', 53, 7),
    ('keep_wall_h', 54, 7), ('keep_tower', 48, 8), ('keep_tower_b', 56, 8), ('keep_wall_v', 47, 9),
    ('keep_wall_v', 57, 9), ('keep_tower_b', 48, 11), ('keep_wall_h', 50, 11), ('keep_gate', 52, 11),
    ('keep_wall_h', 54, 11), ('keep_tower', 56, 11),
)
REFL_X0, REFL_W, REFL_H = 47, 176, 96     # cells 47..57, as wide as the keep; six rows of lake
# The lake at its three heights: the patch sets that lower it, and the reflection's top row
# (the first row of open water under the island) and the cell it stands on at each height.
LAKES = (
    ('high', (), 15, (52, 20)),
    ('one_mark', ('lake_one_mark',), 16, (52, 21)),
    ('kings_still', ('lake_one_mark', 'lake_kings_still'), 17, (52, 22)),
)


def keep_front():
    """The keep's front as the game draws it, 176x192, from the island's west edge (cell 47)
    and the top of the map: every piece stood on its cell, the back ones first."""
    W, H = REFL_W, 12 * 16
    pieces = {'keep_wall_h': keep_wall_h(), 'keep_wall_h_b': keep_wall_h_b(),
              'keep_wall_v': keep_wall_v(), 'keep_tower': keep_tower(),
              'keep_tower_b': keep_tower_b(), 'keep_gate': keep_gate(True)}
    g = grid(W, H)
    for name, cx, cy in sorted(KEEP_PIECES, key=lambda p: (p[2], p[1])):
        s = pieces[name]
        x0 = (cx - REFL_X0) * 16 + 8 - len(s[0]) // 2
        y0 = (cy + 1) * 16 - len(s)
        for y, row in enumerate(s):
            for x, c in enumerate(row):
                if c != '.' and 0 <= x0 + x < W and 0 <= y0 + y < H:
                    g[y0 + y][x0 + x] = c
    return g


def lake_cells(flags):
    """The map's cells at one height of the lake: the grid, then the patch sets those flags
    turn on (only the lake's own, the ones the reflection has to keep clear of)."""
    import tomllib
    from common import ROOT
    m = tomllib.load(open(f'{ROOT}/data/maps/reedholm.toml', 'rb'))
    rows = m['grid'].strip('\n').split('\n')
    cells = {(x, y): m['legend'].get(ch, '?') for y, r in enumerate(rows) for x, ch in enumerate(r)}
    sets = [('lake_one_mark', 'flag:lake_one_mark'), ('lake_kings_still', 'flag:lake_kings_still'),
            ('dusk_stones', 'time:dusk'), ('dusk_stones_sunk', '!flag:lake_kings_still')]
    for ps in m['patch_sets']:
        for sid, cond in sets:
            if ps['id'] != sid:
                continue
            on = cond == 'time:dusk' or (cond.startswith('!') and cond[6:] not in flags) or cond[5:] in flags
            if not on:
                continue
            ax, ay = ps['at']
            for dy, r in enumerate(ps['grid'].split('\n')):
                for dx, ch in enumerate(r):
                    if ch != ' ':
                        cells[(ax + dx, ay + dy)] = ps['legend'][ch]
    return cells


def keep_reflection(lake):
    """The keep's reflection on the lake at dusk, 176x96, as wide as the keep and lying close
    under the island's south shore: the keep's own front turned upside down and squashed, every
    row shifted a little as the water moves, broken by bands of open water and fading out
    downwards; stone, timber and slate gone to the lake's dark blues, the gate's lantern a few
    gold dashes. Every other pixel is left clear so the water shows through. Nothing is drawn
    within two pixels of the shore, or within three of the old pier and the ford's stones, so
    those stay as they are. lake: 0, 1 or 2, the lake high, one mark down, at the king's mark."""
    _, flags, top, _ = LAKES[lake]
    cells = lake_cells(flags)
    def open_water(px, py, margin):
        for dy in range(-margin, margin + 1):
            for dx in range(-margin, margin + 1):
                if cells.get(((px + dx) // 16, (py + dy) // 16)) != 'water':
                    return False
        return True
    def margin_at(px, py):
        near = {cells.get(((px + dx) // 16, (py + dy) // 16), '')
                for dy in (-3, 0, 3) for dx in (-3, 0, 3)}
        return 3 if any(t.startswith(('dock_old', 'pier_plaque', 'ford_stone')) for t in near) else 2
    src = keep_front()
    sh = len(src)
    tone = {}                                                         # the keep's colours, on the lake at dusk
    for cs, t in (('1ubpgr', 'b'), ('Km2QlUiyMk', 'Q'), ('3VnqzXN', 'V'), ('45WwxSZ', 'd'), ('YLOo', 'Y')):
        for c in cs:
            tone[c] = t
    g = grid(REFL_W, REFL_H)
    for r in range(REFL_H):
        sy = sh - 1 - int(r * 1.25)                                   # a little squashed, from the keep's foot up
        if sy < 0:
            break
        wob = round(1.8 * math.sin(r * 0.9 + 0.5))                    # each row shifted as the water moves
        fade = r / (REFL_H - 1)
        keep = (0.9 if r % 2 == 0 else 0.22) * (1 - 0.6 * fade)       # every other row mostly open water
        for x in range(REFL_W):
            sx = x - wob
            if not 0 <= sx < REFL_W or src[sy][sx] == '.':
                continue
            edge = min(sx, REFL_W - 1 - sx) + speck(r, 0, 53) * 4      # the sides frayed, not cut straight
            if speck((x + r * 5) // 3, r, 47) > keep * min(1, edge / 8):
                continue                                              # broken into short dashes
            px, py = REFL_X0 * 16 + x, top * 16 + r
            if not open_water(px, py, margin_at(px, py)):
                continue
            g[r][x] = tone.get(src[sy][sx], 'Q')
    return g

def lake_shrine(night=False):
    """The lake's shrine on its islet, whole, three tiles across and two rows back: a low open
    shrine, a hipped roof of reeds on four thin pillars and nothing between them, so the lake
    shows through on every side; on the islet's floor of flags, in the middle, a low stone bowl
    of water; the roof's shade lies over the back of the floor. The islet's rocks round its
    foot, weed at the waterline, three narrow steps down to the water in the middle of the
    front, where it is entered. The rocks and the steps all come down to the bottom row, so the
    shrine stands on its three cells across, from edge to edge."""
    W, H = 48, 60
    g = grid(W, H)
    cx = W // 2
    pc, ph, pw = 41.5, 7.5, 20.5                                      # the floor: centre row, half height, half width
    def inside(x, y):
        dx, dy = (x + 0.5 - cx) / pw, (y + 0.5 - pc) / ph
        wob = (speck(int(math.atan2(dy, dx) * 6) % 40, 0, 60) - 0.5) * 0.14
        return abs(dx) ** 2.6 + abs(dy) ** 2.6 < 1 + wob
    # the islet: rocks of different sizes round the floor's foot
    for i in range(10):
        rx0 = 2 + i * 4.8 + speck(i, 0, 61) * 2
        if cx - 7 < rx0 < cx + 7:
            continue                                                  # the steps go here
        rw, rh = 3.2 + speck(i, 1, 61) * 2.5, 2.4 + speck(i, 2, 61) * 1.8
        ry0 = 58.6 - rh + speck(i, 3, 61) * 0.8                       # every rock sits on the foot of the cells
        for y in range(int(ry0 - rh), H - 1):
            for x in range(int(rx0 - rw), int(rx0 + rw) + 1):
                d = math.hypot((x + 0.5 - rx0) / rw, (y + 0.5 - ry0) / rh)
                if d < 1 and 0 <= x < W:
                    u = (x + 0.5 - (rx0 - rw)) / (2 * rw)
                    c = '4' if u < 0.35 and y < ry0 else '3' if u < 0.7 else '2'
                    if y > ry0 + rh * 0.3:
                        c = '2' if c != '2' else '1'
                    if speck(x, y, 62) > 0.7 and y > ry0 - 1:
                        c = 'i' if speck(x, y, 63) > 0.5 else 'I'
                    g[y][x] = c
    # the floor's low face under its outline, then the floor of flags
    for x in range(W):
        bottom = max((y for y in range(H) if inside(x, y)), default=None)
        if bottom is None:
            continue
        for y in range(bottom + 1, bottom + 4):
            c = '3' if y == bottom + 1 else '2'
            if speck(x, y, 66) > 0.7:
                c = 'i'
            put(g, x, y, c)
    for y in range(H):
        for x in range(W):
            if not inside(x, y):
                continue
            row = (y - 30) // 4
            sx = x + (4 if row % 2 else 0)
            j = (y - 30) % 4 == 3 or sx % 8 == 0
            c = '2' if j else ('4' if speck(sx // 8, row, 64) > 0.5 else '3')
            if y < 39 or (y < 41 and (x + y) % 2):                      # the roof's shade on the back
                c = DARKER.get(c, c) if c != '2' else '1'
            g[y][x] = c
    # the bowl: low, round, standing on the floor in the middle, dark water in it
    bx, by, rx, ry = cx, 40, 8, 3.2
    for x in range(bx - 9, bx + 9):                                    # its side, three rows, under the rim
        for y in range(by, by + 7):
            if math.hypot((x + 0.5 - bx) / rx, (y - 3 + 0.5 - by) / ry) < 1:
                put(g, x, y, '3' if x < bx - 3 else '2' if x < bx + 4 else '1')
    for y in range(by - 4, by + 4):
        for x in range(bx - 9, bx + 9):
            d = math.hypot((x + 0.5 - bx) / rx, (y + 0.5 - by) / ry)
            if d < 0.75:
                g[y][x] = 'a' if y < by else 't'
            elif d < 1:
                g[y][x] = '4' if (x < bx and y <= by) else '3'
    put(g, bx - 4, by - 1, 'D'); put(g, bx - 3, by - 1, 'D')            # a small glint
    # three narrow steps down to the water, lit treads and dark risers, to the foot of the cell
    for y in range(48, H):
        k = (y - 48) % 4
        for x in range(cx - 4, cx + 4):
            if k == 3:
                c = '1'
            elif k == 0:
                c = '5' if x < cx + 2 else '4'
            else:
                c = '4' if x < cx - 1 else '3'
            if y > H - 4 and speck(x, y, 68) > 0.5:
                c = 'i'
            put(g, x, y, c)
    # four thin pillars standing apart; nothing between them, the lake shows through
    def pillar(x0, y0, y1):
        for y in range(y0, y1 + 1):
            put(g, x0, y, '4'); put(g, x0 + 1, y, '3'); put(g, x0 + 2, y, '2')
            if y > y1 - 3 and speck(x0, y, 69) > 0.5:
                put(g, x0 + 1, y, 'i')
        for x in range(x0 - 1, x0 + 4):                                # cap and foot
            put(g, x, y0, '4' if x <= x0 else '2'); put(g, x, y1, '2')
    pillar(10, 22, 35)
    pillar(W - 13, 22, 35)
    pillar(5, 22, 46)
    pillar(W - 8, 22, 46)
    roof3d(g, 0, W - 1, 3, 21, 'thatch', hip=13, seed=71)             # the roof of reeds, overhanging
    for x in range(4, W - 4):                                         # the eave's shadow on the pillars
        for y in (22, 23):
            if g[y][x] != '.':
                g[y][x] = DARKER.get(g[y][x], g[y][x])
    return ink(g, 'K')


# ---- the sluices ------------------------------------------------------------------------------

def lake_sluice(open_, phase=0):
    """A sluice in the lake, 16x32: two thick posts in the water, a beam across their tops with
    the winch on it, and a gate of planks between them. Closed, the gate stands down to the
    water and the water is still; open, it is wound up under the beam and the water pours out
    under it, three frames."""
    g = grid(16, 32)
    water = 27
    for px in (0, 12):                                              # the posts
        for y in range(6, water + 1):
            put(g, px, y, 'n'); put(g, px + 1, y, 'U'); put(g, px + 2, y, 'U'); put(g, px + 3, y, 'u')
        for y in range(water - 5, water + 1):
            put(g, px + 1, y, 'i' if (y + px) % 3 else 'U')
    gy0 = 9 if open_ else 13                                        # the gate
    gy1 = 17 if open_ else water
    for y in range(gy0, gy1 + 1):
        for x in range(4, 12):
            k = (y - gy0) % 4
            c = 'u' if k == 3 else ('n' if x < 7 else 'U') if k else 'q' if x < 7 else 'n'
            if open_ is False and y > water - 4:
                c = 'i' if (x + y) % 2 else 'u'                      # wet and green at the foot
            g[y][x] = c
        put(g, 5, y, '2'); put(g, 10, y, '2')                       # iron straps
    for y in range(6, gy0):                                         # the canal behind, in the gate's shadow
        for x in range(4, 12):
            g[y][x] = 'a' if (x + y) % 3 else 'A'
    for x in range(0, 16):                                          # the beam across the posts
        put(g, x, 6, 'n'); put(g, x, 7, 'U'); put(g, x, 8, 'u')
    for px in (0, 12):                                              # the posts stand above it, cut square
        for y in range(3, 6):
            put(g, px, y, 'n'); put(g, px + 1, y, 'U'); put(g, px + 2, y, 'U'); put(g, px + 3, y, 'u')
        put(g, px, 3, 'q'); put(g, px + 1, 3, 'n'); put(g, px + 2, 3, 'n')
    for y in range(1, 6):                                           # the winch: a drum of oak across the
        for x in range(3, 13):                                      # posts, rope wound round it
            c = 'n' if y < 3 else 'U' if y < 5 else 'u'
            if x % 2 == 0 and 1 < y < 5:
                c = 'X' if y < 4 else 'z'
            put(g, x, y, c)
    for y in range(0, 4):                                           # the crank at its east end
        put(g, 14, y, '3')
    put(g, 15, 0, 'n'); put(g, 15, 1, 'U')
    rect(g, 7, 7, 9, 7, '2')                                        # the chain down to the gate
    for y in range(8, gy0):
        put(g, 8, y, '3' if y % 2 else '2')
    if open_:                                                       # the water pouring out under the gate
        for y in range(gy1 + 1, 32):
            for x in range(4, 12):
                c = 'd' if x % 3 == 1 else 'D' if x % 3 == 2 else 'A'
                if (y - phase * 2 + int(speck(x, 0, 7) * 6)) % 6 == 0:
                    c = 'W'                                         # bright dashes falling
                put(g, x, y, c)
        for x in range(2, 14):                                      # foam where it lands
            for y in (29, 30, 31):
                if (x * 3 + y + phase * 2) % 4 < 2:
                    put(g, x, y, 'W' if (x + phase) % 2 else 'D')
    else:
        for x in range(4, 12):
            put(g, x, water + 1, 'd' if x % 2 else 'A')
    g = ink(g, 'm')
    for y in range(water + 1, 32):                                  # no ink on the water
        for x in range(16):
            if g[y][x] == 'm':
                g[y][x] = '.'
    return g


# ---- the fish market --------------------------------------------------------------------------

FISH = ['...3444.....',
        '..3455543.3.',
        '.3K5555544D3',
        '..3DDDD43.3.',
        '...3333.....']


def draw_fish(g, x, y, flip=False):
    """A fish lying on its side, 12x5: dark back, silver flank, pale belly, an eye, a forked
    tail; flip turns it to face east."""
    for dy, row in enumerate(FISH):
        for dx, c in enumerate(row[::-1] if flip else row):
            if c != '.':
                put(g, x + dx, y + dy, c)


def fish_stall(phase=None):
    """A fish stall, 32x32 (drawn whole, cut into _l and _r): an awning of teal and cream
    sagging between two poles, its edge cut in scallops; under it a counter of boards seen from
    above with the catch laid out, the front in plank, the stallholder's side behind."""
    g = grid(32, 32)
    for px in (1, 29):                                              # the poles
        for y in range(3, 31):
            put(g, px, y, 'n'); put(g, px + 1, y, 'U')
    for x in range(1, 31):                                          # the awning, sagging in the middle
        sag = round(2.5 * math.sin(math.pi * (x - 1) / 29))
        top = 2 + sag
        bot = 10 + sag
        for y in range(top, bot + 1):
            stripe = (x // 4) % 2
            c = ('T' if stripe else 'W') if y < bot - 1 else ('t' if stripe else 'x')
            if y == top:
                c = 'A' if stripe else 'w'
            g[y][x] = c
        if x % 4 in (1, 2):                                         # the scallops
            put(g, x, bot + 1, 't' if (x // 4) % 2 else 'x')
    # the counter: a top seen from above, the front below
    for y in range(19, 25):
        for x in range(3, 29):
            i, k = divmod(y - 19, 3)
            g[y][x] = 'u' if k == 2 else board(k, x, 21 + i)
    for y in range(25, 30):
        for x in range(3, 29):
            g[y][x] = 'U' if x % 5 else 'u'
    for x in range(3, 29):
        put(g, x, 25, 'n')
    for x in (4, 27):
        rect(g, x, 30, x + 1, 31, 'u')
    draw_fish(g, 3, 18)                                             # the catch: two big fish on the boards
    draw_fish(g, 12, 20, flip=True)
    for y in range(16, 22):                                         # a basket at the east end, tails out of it
        for x in range(24, 29):
            put(g, x, y, 'Y' if (x + y) % 2 else 'y')
    rect(g, 24, 16, 28, 16, 'L')
    for x, c in ((25, '3'), (26, '4'), (27, '3')):
        put(g, x, 15, c)
    put(g, 24, 14, '3'); put(g, 26, 14, '3'); put(g, 28, 14, '3')
    return ink(g, 'm')


def half(g, side):
    return [row[:16] if side == 'l' else row[16:] for row in g]


# ---- inside: the hall, the fishmonger, the shrine ---------------------------------------------

def room_ink(g):
    from rooms import ink as rink
    return rink(g)


def throne():
    """The king's chair on its piece of the dais, 16x38: plain dark oak, a tall back with a carved top rail cut in a
    shallow wave, arms, a teal cushion on the seat; no crown, nothing gilt. It stands on the dais."""
    from rooms import box, rect
    g = grid(16, 32)
    for y in range(4, 22):                                            # the back
        for x in range(3, 13):
            c = 'U' if x < 11 else 'u'
            if x == 3:
                c = 'n'
            g[y][x] = c
    for x in range(3, 13):                                            # its top rail, a shallow wave
        top = 3 - round(math.sin(math.pi * (x - 3) / 9))
        for y in range(top, 5):
            g[y][x] = 'n' if x < 11 else 'U'
    for y in range(7, 19):                                            # the back's panel, inset
        for x in range(5, 11):
            g[y][x] = 'u' if x in (5, 10) or y in (7, 18) else 'U'
    box(g, 2, 13, 21, 3, 6, top='n', front='U', side='u', lip='q')     # the seat and its front
    rect(g, 4, 21, 11, 22, 'T'); rect(g, 4, 23, 11, 23, 't')            # the cushion
    for ax in (1, 13):                                                # the arms
        rect(g, ax, 17, ax + 1, 20, 'U'); rect(g, ax, 17, ax + 1, 17, 'n')
    for lx in (2, 12):
        rect(g, lx, 30, lx + 1, 31, 'u')
    chair = room_ink(g)
    # One tile holds one piece, so the throne brings its own piece of dais: it goes in the
    # middle of dais_l and dais_r, its riser level with theirs, the chair's feet on the boards.
    out = grid(16, 38)
    for y, row in enumerate(dais('c')):
        out[22 + y] = list(row)
    for y in range(32):
        for x in range(16):
            if chair[y][x] != '.':
                out[y][x] = chair[y][x]
    return out


def dais(part):
    """A low dais of boards laid across, a floor, one row deep: lighter than the wainscot
    behind it so the two do not run together, a lit front edge, the riser a step down; part
    l c r, the ends lit or shaded."""
    g = grid(16, 16)
    for y in range(0, 11):
        band = y // 3
        for x in range(16):
            if y % 3 == 2:
                c = 'U'                                                 # the joint between boards
            elif (x + band * 7) % 16 == 5:
                c = 'U'                                                 # one butt end a board, so no bricks
            else:
                c = 'q' if band % 2 == 0 else 'n'
            g[y][x] = c
    for x in range(16):
        g[11][x] = 'W'                                                  # the lit front edge
        g[12][x] = 'n'
        g[13][x] = 'U'
        g[14][x] = 'u'
        g[15][x] = 'K'
    if part == 'l':
        for y in range(15):
            g[y][0] = 'W' if y <= 11 else 'n'
    if part == 'r':
        for y in range(15):
            g[y][15] = 'u' if y <= 11 else 'K'
    return g


def council_table(part):
    """The long council table, one tile per part (l c r), dark oak: its top in long boards
    seen from above, a lit front edge, an apron under it; legs at the two ends only."""
    from rooms import box, rect
    g = grid(16, 16)
    x0 = 1 if part == 'l' else 0
    x1 = 14 if part == 'r' else 15
    box(g, x0, x1, 2, 7, 3, top='U', front='u', side='u', lip='n')
    for y in range(2, 8):                                              # the long boards' joints
        if y in (4, 6):
            for x in range(x0, x1 + 1):
                if g[y][x] == 'U':
                    g[y][x] = 'u' if (x + y) % 9 else 'U'
    for x in range(x0, x1 + 1):
        g[2][x] = 'n'
    if part in ('l', 'r'):
        lx = 2 if part == 'l' else 12
        rect(g, lx, 12, lx + 1, 15, 'u'); rect(g, lx, 12, lx, 15, 'U')
    if part == 'c':                                                    # papers and a candle on it
        rect(g, 4, 4, 8, 6, 'W'); rect(g, 5, 5, 7, 5, 'x')
        put(g, 11, 3, 'L'); put(g, 11, 4, 'W'); put(g, 11, 5, 'w')
    from rooms import ink as rink
    g = rink(g)
    # Where two parts meet, the outline would cut across the table: carry the column inside
    # on to the edge instead, so the top's ink line and the boards run on into the next part.
    joins = {'l': (15,), 'c': (0, 15), 'r': (0,)}[part]
    for x in joins:
        inner = 14 if x == 15 else 1
        for y in range(16):
            g[y][x] = g[y][inner]
    return g


def banner_lake(b=False):
    """A plain banner of the lake on the wall, 16x24, an overlay hung across the line between
    the rows: cloth from a rod, a band of the lake's teal with a pale wave line across it; b
    has three bands of blue-grey instead. Its foot cut in a shallow point."""
    g = grid(16, 24)
    for x in range(2, 14):
        put(g, x, 3, 'U'); put(g, x, 2, 'n')
    put(g, 1, 2, 'U'); put(g, 14, 2, 'U')
    for y in range(4, 20):
        for x in range(3, 13):
            if y > 16 and abs(x + 0.5 - 8) < (y - 16) * 1.6 - 0.5:
                continue                                               # the cut foot
            c = 't' if not b else ('Q' if (y - 4) // 4 % 2 else 'V')
            if x == 3:
                c = 'T' if not b else 'V'
            if x == 12:
                c = 'a' if not b else 'Q'
            g[y][x] = c
    if not b:
        for x in range(4, 12):                                         # the wave line
            put(g, x, 11 + round(math.sin(x * 1.1)), 'D')
    return room_ink(g)


def fish_counter(side):
    """The fishmonger's counter, one tile per side: a counter of boards like counter_l/r, a slab
    of pale stone on its top where the fish lie; the r end has a hanging scale."""
    from rooms import box, rect
    g = grid(16, 16)
    x0 = 1 if side == 'l' else 0
    x1 = 15 if side == 'l' else 14
    box(g, x0, x1, 4, 5, 7, top='2', front='U', side='u', lip='3')
    for y in range(9, 16):
        for x in range(x0, x1 + 1):
            if (x - x0) % 5 == 4 and g[y][x] == 'U':
                g[y][x] = 'u'
    if side == 'l':
        draw_fish(g, 2, 3)
    else:
        for y in range(0, 5):                                          # the scale on its post
            put(g, 9, y, '2')
        rect(g, 5, 1, 13, 1, '3')
        for px in (5, 12):
            put(g, px, 2, '3'); put(g, px - 1, 3, 'y'); put(g, px, 3, 'Y'); put(g, px + 1, 3, 'y')
    g = room_ink(g)
    edge = 15 if side == 'l' else 0
    for y in range(16):
        if g[y][edge] == 'm':
            g[y][edge] = '.'
    return g


def shrine_floor_water(phase=0):
    """The drowned shrine's floor, 64x64, three frames: worn flags under a hand of still water,
    their joints dim, a few rings spreading slowly from drips, glints drifting. Walked on."""
    g = grid(64, 64)
    for y in range(64):
        for x in range(64):
            fx, fy = (x + (8 if (y // 16) % 2 else 0)) // 16, y // 16
            if y % 16 == 0 or (x + (8 if (y // 16) % 2 else 0)) % 16 == 0:
                c = 'a'
            else:
                v = speck(fx % 4, fy, 51)                              # a flag a shade lighter: dithered
                c = 'A' if v > 0.55 and (x + y) % 2 == 0 and speck(x, y, 56) > 0.5 else 't'
                if speck(x, y, 55) > 0.985:
                    c = 'T'
            g[y][x] = c
    for cx, cy, lag in ((19, 21, 0), (46, 45, 1), (50, 12, 2)):      # drips, each in its own beat
        r = 1.5 + ((phase + lag) % 3) * 2.2
        for ang in range(0, 360, 12):
            x = round(cx + r * math.cos(math.radians(ang)) * 1.3)
            y = round(cy + r * math.sin(math.radians(ang)) * 0.8)
            put(g, x, y, 'd')
    for gx, gy in ((7, 38), (31, 7), (38, 57)):                       # glints drifting east
        put(g, gx + phase, gy, 'D'); put(g, gx + phase + 1, gy, 'd')
    return g


def shrine_wall_waterline():
    """The shrine's wall where the water stands, a face like dwall_wet_face: courses of dark
    stone, a pale tide mark at half height, below it the stone darker and green with weed."""
    g = grid(16, 16)
    for y in range(16):
        for x in range(16):
            off = 4 if (y // 5) % 2 else 0
            if y % 5 == 4:
                c = 'K'
            elif (x + off) % 11 == 10:
                c = 'K'
            else:
                c = '4' if y % 5 == 0 else ('3' if y % 5 < 3 else '2')
            if y >= 9 and c != 'K':
                c = '2' if c in '43' else '1'
                if speck(x, y, 52) > 0.62:
                    c = 'i'
            g[y][x] = c
    for x in range(16):                                                # the tide mark
        g[8][x] = 'D' if x % 4 else 'd'
    for y in range(14, 16):                                            # the water at its foot
        for x in range(16):
            g[y][x] = 'A' if (x + y) % 4 else 'd'
    return g


def shrine_altar():
    """The altar in the drowned shrine, 32x24, two tiles: a low slab of the shrine's own dark
    green-grey stone, its outline worn and uneven, a corner broken off; in its top an uneven
    hollow, worn rather than cut, the dark water in it almost to the brim with a small glint;
    moss on its corners and at its foot where the water stands."""
    g = grid(32, 24)
    def edge(x):                                                       # the slab's top edge, worn
        e = 9 + round(speck(x // 2, 0, 81) * 2.2) + max(0, 3 - x) + max(0, x - 27)
        return e + (2 if 22 <= x <= 26 else 0)                         # the broken corner
    def foot(x):
        return 21 - round(speck(x // 3, 1, 81) * 2) - max(0, 2 - x) - max(0, x - 28)
    face = 17
    for x in range(1, 31):
        for y in range(edge(x), foot(x) + 1):
            if y < face:
                c = '3' if x < 12 else '2'
                if speck(x, y, 85) > 0.78:
                    c = 'i'                                            # green in the grey
            else:
                c = '2' if x < 10 else '1'
                if y == face:
                    c = '3' if x < 16 else '2'                         # the top's worn lip
            g[y][x] = c
    hol = [(14, 13.4, 4.2, 2.4), (17.5, 14.2, 2.8, 1.9), (12, 14.6, 2.4, 1.5)]
    def hollow(x, y):                                                   # the hollow: three worn lobes
        return any(math.hypot((x + 0.5 - hx) / rx, (y + 0.5 - hy) / ry) < 1 for hx, hy, rx, ry in hol)
    for y in range(9, 17):
        for x in range(5, 25):
            if hollow(x, y):
                g[y][x] = 'a' if y < 13 else 't'                       # dark water, near the brim
            elif hollow(x, y + 1) and g[y][x] != '.':
                g[y][x] = '1'                                          # the hollow's far lip, in shade
    put(g, 12, 13, 'd'); put(g, 13, 13, 'd')                           # a small glint
    for (mx, my, r) in ((3, 11, 2.5), (28, 12, 2), (26, 19, 3), (5, 20, 3.5), (17, 21, 2.5)):
        for y in range(int(my - r), int(my + r) + 1):                  # moss on the corners and the foot
            for x in range(int(mx - r), int(mx + r) + 1):
                if 0 <= x < 32 and 0 <= y < 24 and g[y][x] != '.' and math.hypot(x - mx, y - my) < r \
                        and speck(x, y, 83) > 0.35:
                    g[y][x] = 'i' if speck(x, y, 84) > 0.45 else 'I'
    return room_ink(g)


# ---------- the lake king's statue on the square ----------

SW, SH = 32, 48
SCX = 16                       # the statue's axis, between columns 15 and 16
SSTONE = '2345'                # dark to light


def lake_king_statue():
    """The lake king on Reedholm's square, 32x48, one frame: a crowned, bearded king in a long cloak
    standing tall on a moulded pedestal, a spear held upright at his right side (the viewer's left),
    its butt resting on the pedestal. Pale stone with moss in the hollows, light from the top left.
    On the front of the pedestal a small gold notch, the mark of the Stillness: a short level bar,
    like the water mark cut on a post. A soft shadow falls on the ground to the lower right.
    Bottom-centred on its cell; it rises over the cells above."""
    rnd = random.Random(1171)

    def worn(x, y):
        """A small fixed noise in -1..1, so the stone is not flat."""
        return (math.sin(x * 12.9898 + y * 78.233) * 43758.5453) % 1 * 2 - 1

    def course(s, rows, top=(), under=(), round_=.45):
        """One course of the pedestal: rows is [(y, half width)]. Shaded across like a worn,
        slightly rounded block, lit on the left; rows in `top` are the lit upper face, rows in
        `under` sit in shadow."""
        for y, hw in rows:
            for x in range(SCX - hw, SCX + hw):
                u = (x + .5 - SCX) / hw
                light = -.75 * u + round_ * math.sqrt(max(0, 1 - u * u)) - .1 + worn(x, y) * .14
                if y in top:
                    light += .6 + worn(y, x) * .3                # worn spots on the lit faces
                if y in under:
                    light -= .6
                s.put(x, y, s.shade(light, SSTONE))

    def pedestal(s):
        # cornice: a thick lip with its top face showing round the feet, rounded at the ends
        course(s, [(32, 10), (33, 11), (34, 12), (35, 12), (36, 11)], top=(32, 33, 34), under=(36,), round_=.3)
        # the die, under the lip
        course(s, [(37, 9), (38, 9), (39, 9), (40, 9), (41, 9)], under=(37,), round_=.3)
        # the foot: a fillet, a step, then a wide low base
        course(s, [(42, 10), (43, 12), (44, 13), (45, 13)], top=(42, 43), under=(45,), round_=.2)
        # chips and wear: bites out of the corners and a crack down the die
        for x, y in ((SCX - 12, 34), (SCX + 11, 35), (SCX + 12, 45), (SCX - 13, 45), (SCX + 8, 37),
                     (SCX - 10, 36), (SCX + 12, 44)):
            s.g[y][x] = '.'
        s.line(SCX + 5, 38, SCX + 6, 41, '2')
        s.put(SCX - 6, 40, '3')
        s.put(SCX - 5, 39, '5')

    def notch(s):
        # the notch of the Stillness: a short level bar cut into the die, lit on top
        s.rows(SCX - 3, 39, ['LYYYYy', 'yyyyyy'])

    def spear(s):
        # shaft on the viewer's left, its butt on the cornice; a leaf-shaped head at the top
        for y in range(7, 33):
            s.put(5, y, '4' if y % 6 else '5')
            s.put(6, y, '3')
        s.rows(4, 1, ['.5..', '.54.', '.54.', '5543', '.43.'])
        s.rows(4, 6, ['3542'])                                   # the collar under the head

    def cloak(s):
        # a long cloak, narrow at the shoulders and swelling like a bell, its hem sweeping
        # out to the right over the pedestal
        s.poly([(11, 14), (21, 14), (23, 19), (24.5, 26), (26, 31), (25, 33.5), (8.5, 33.5),
                (9.2, 27), (10, 20)], SSTONE, bias=.05)
        for x0, x1 in ((22.5, 25), (21, 22.5)):
            s.line(x0, 21, x1, 32, '2')                         # folds on the shaded side
        s.line(10.5, 24, 9.5, 32, '4')                         # the lit edge

    def body(s):
        # the robe in front, between the cloak's edges, shoes under the hem; a belt only at
        # the sides, so nothing crosses on the chest
        s.poly([(13.5, 17), (18.5, 17), (19.8, 32.5), (12.2, 32.5)], SSTONE, bias=.35)
        s.line(12.8, 23, 13.8, 23, '2')
        s.line(18.4, 23, 19.2, 23, '2')
        s.line(14, 26, 13.5, 31, '5')                           # folds of the robe, off the middle
        s.line(18, 25, 18.8, 31, '3')
        s.rows(13, 32, ['443.344'])                             # toes of the shoes

    def far_arm(s):
        # the left arm hangs at his side, the hand gathering the cloak at the hip
        s.poly([(19.5, 15), (22.5, 16), (23, 23.5), (21, 25), (19.8, 21)], SSTONE, bias=-.15)
        s.rows(20, 23, ['44', '33'])                             # the hand

    def arm(s):
        # the right arm, bent at the elbow, the fist closed on the shaft
        s.poly([(10.5, 14), (13.5, 15.5), (11, 21), (7.5, 20.5), (7, 17)], SSTONE, bias=.1)
        s.rows(4, 17, ['.45', '544', '433', '.3.'])               # the fist over the shaft

    def mantle(s):
        # a short cape over the shoulders, its edge dipping at the chest
        s.poly([(10.5, 13.5), (21.5, 13.5), (23, 16.5), (16, 18.5), (9, 16.5)], SSTONE, bias=.3)
        s.line(10, 16.5, 15, 18, '5')                           # the lit hem
        s.line(17, 18, 22.5, 16.5, '3')

    def head(s):
        # a round face and a pointed beard; only a brow shadow and a nose, no eyes
        s.rows(12, 7, ['.5555544.',
                       '453334332',                             # brow shadow; hair at the sides
                       '455554432',
                       '455534433',                             # nose shadow
                       '.4555443.',                             # cheeks into the beard
                       '..55543..',
                       '..54433..',                             # the beard, to a point
                       '..44333..',
                       '...433...',
                       '....3....'])

    def crown(s):
        # three pointed tines, the middle one tallest, on a band over the brow
        s.rows(12, 2, ['....5....',
                       '5...5...3',
                       '45.454.43',
                       '554544433'])

    def moss(g):
        # moss gathers in the hollows: under the lip, at the foot, on the cloak's shaded hem
        stone = set(SSTONE + '1')
        for (cx, cy, rx, ry) in ((SCX + 8, 36.5, 3.4, 1.4), (SCX - 10, 44.8, 3.0, 1.4),
                                 (SCX + 9, 44.5, 3.4, 1.4), (SCX - 8, 34.0, 2.6, 1.0),
                                 (SCX + 7, 41.5, 2.0, 1.2), (SCX + 9, 31.5, 1.8, 1.2),
                                 (SCX - 3, 44.5, 1.8, 1.0)):
            for y in range(int(cy - ry - 1), int(cy + ry + 2)):
                for x in range(int(cx - rx - 1), int(cx + rx + 2)):
                    d = ((x + .5 - cx) / rx) ** 2 + ((y + .5 - cy) / ry) ** 2
                    if d < 1 and g[y][x] in stone and rnd.random() > d * .6:
                        lit = 2.2 - (x + .5 - cx) / rx * 1.2 - (y + .5 - cy) / ry * .8 + rnd.random() * .6
                        g[y][x] = 'iIIj'[max(0, min(3, int(lit)))]

    # each part on its own sheet with its own ink, stacked back to front
    c = Canvas(SW, SH)
    for part in (pedestal, spear, cloak, body, far_arm, arm, mantle, head, crown):
        s = Canvas(SW, SH)
        part(s)
        s.outline('m')                                          # reads from a copy, no spreading
        for y in range(SH):
            for x in range(SW):
                if s.g[y][x] != '.':
                    c.g[y][x] = s.g[y][x]
    moss(c.g)
    notch(c)                                                    # painted on, no ink of its own

    # a soft shadow low on the right, on the ground only, dithered at its edge
    for y in range(44, SH):
        for x in range(SW):
            if c.g[y][x] != '.':
                continue
            d = ((x + .5 - (SCX + 9)) / 11) ** 2 + ((y + .5 - 47.0) / 2.2) ** 2
            if d < .45 or (d < 1 and (x + y) % 2 == 0):
                c.g[y][x] = 'l'
    return c.g


def sprites():
    def one(name, frames, what):
        g = frames[0][1]
        return (OUT, sprite_text(name, len(g[0]), len(g), frames, what + ' From tools/art/reedholm.py.'))

    def base(g):
        return [('base', g)]
    out = []
    side = {'n': 'north', 's': 'south', 'e': 'east', 'w': 'west'}
    for c in ('ne', 'nw', 'se', 'sw'):
        out.append(one(f'boardwalk_{c}', base(landing(c)),
                       f'A landing where the walkway turns: a dock to the {side[c[0]]}, a dock_h to the {side[c[1]]}.'))
    for b, op in (('n', 'ewn'), ('s', 'ews'), ('e', 'nse'), ('w', 'nsw')):
        out.append(one(f'boardwalk_t_{b}', base(landing(op)),
                       f'A landing where a short jetty leaves the walkway to the {side[b]}.'))
    out.append(one('boardwalk_h_post', base(straight_post('h')), 'A dock_h with its pile heads showing: one every two tiles.'))
    out.append(one('boardwalk_v_post', base(straight_post('v')), 'A dock with its pile heads showing: one every two tiles.'))
    for sd, what in (('s', 'from the south, straight on'), ('w', 'from the west, turning there'),
                     ('e', 'from the east, turning there')):
        out.append(one(f'stilt_landing_{sd}', base(stilt_landing(sd)),
                       f"The landing at the foot of a stilt house's steps: the walkway comes {what}."))
    out.append(one('jetty_end_s', base(jetty_end('s')), 'The end of a short jetty going south, a mooring post on it.'))
    out.append(one('jetty_end_e', base(jetty_end('e')), 'The end of a short jetty going east, a mooring post on it.'))
    out.append(one('boardwalk_jog_s', base(boardwalk_jog('h')), 'A dock_h that bows south in the middle.'))
    out.append(one('boardwalk_jog_e', base(boardwalk_jog('v')), 'A dock that bows east in the middle.'))
    for lv in (1, 2, 3):
        out.append(one(f'notch_post_{lv}', base(notch_post(lv)),
                       f'A post in the lake with three painted marks, the water at mark {lv}.'))
    out.append(one('lily_a', base(lily(1)), 'Lily pads on the water.'))
    out.append(one('lily_b', base(lily(3)), 'Lily pads on the water.'))
    out.append(one('lily_flower', base(lily(2, True)), 'Lily pads on the water, one in flower.'))
    out.append(one('reeds_dense_a', base(reeds_dense()), 'A thick stand of reeds in the water.'))
    out.append(one('reeds_dense_b', base(reeds_dense(seed=4)), 'A thick stand of reeds in the water, thinner.'))
    out.append(one('boat_beached_l', base(boat_beached('l')), 'An open boat pulled up on the shore, its bow to the west.'))
    out.append(one('boat_beached_r', base(boat_beached('r')), 'An open boat pulled up on the shore, its bow to the east.'))
    out.append(one('net_rack', base(net_rack()), 'A net hung to dry between two poles.'))
    out.append(one('drying_rack', base(drying_rack()), 'Fish hung to dry on a frame.'))
    out.append(one('fish_basket', base(fish_basket()), 'A basket of the catch.'))
    out.append(one('lakebed', base(lakebed()), "The lake's bed where the water has drawn back."))
    out.append(one('cobble_flooded', [(f'f{k}', cobble_flooded(k)) for k in range(3)],
                   'The low square under a hand of water, three frames.'))
    out.append(one('lake_sluice_closed', base(lake_sluice(False)), 'A sluice on the lake, its gate down.'))
    out.append(one('lake_sluice_open', [(f'f{k}', lake_sluice(True, k)) for k in range(3)],
                   'A sluice on the lake, its gate wound up and the water pouring under it.'))
    out.append(one('stilt_house_tall', [('f0', stilt_house_tall(False)), ('n0', stilt_house_tall(True))],
                   'A narrow house of two floors on piles over the water, whole: three tiles across, '
                   'stood on its landing.'))
    out.append(one('stilt_house_low', [('f0', stilt_house_low(False)), ('n0', stilt_house_low(True))],
                   'A low house of one floor on piles over the water, whole: three tiles across, stood on its steps.'))
    out.append(one('stilt_house_long', [('f0', stilt_house_long(False)), ('n0', stilt_house_long(True))],
                   'A long house on piles over the water, whole: five tiles across, stood on its steps.'))
    out.append(one('keep_tower', base(keep_tower()), 'A low square tower of the keep, whole: three tiles across.'))
    out.append(one('keep_tower_b', base(keep_tower_b()), 'A squatter tower of the keep, whole: three tiles across.'))
    out.append(one('keep_gate', [('f0', keep_gate(False)), ('n0', keep_gate(True))],
                   "The keep's gate, whole: three tiles across, stood on its passage."))
    out.append(one('dock_old_moss', base(dock_old_moss()), 'The old pier of stone, grown over with weed, north-south.'))
    out.append(one('dock_old_moss_end', base(dock_old_moss(end=True)), "The old pier's end, a step down to the water."))
    out.append(one('dock_old_sunk', [(f'v{v}', dock_old_sunk(v)) for v in range(3)],
                   'The old pier under the lake while it is high: its planks seen through the water;\n'
                   'three layouts, picked by place.'))
    out.append(one('dock_old_sunk_start', base(dock_old_sunk(start=True)), "The old pier where it leaves the sand under the high lake, a pile at each side."))
    out.append(one('dock_old_sunk_end', base(dock_old_sunk(end=True)), "The old pier's head under the high lake, its last planks broken off short."))
    out.append(one('pier_plaque', base(pier_plaque()), 'The stone plaque at the end of the old pier.'))
    out.append(one('pier_plaque_tip', base(pier_plaque(tip=True)), "The plaque's top above the water, the lake one mark down."))
    out.append(one('ford_stone', base(ford_stone(1)), 'A flat stepping stone in the lake.'))
    out.append(one('ford_stone_b', base(ford_stone(2)), 'A flat stepping stone in the lake.'))
    for k, (lake, _, _, _) in enumerate(LAKES):
        out.append(one(f'keep_reflection_{lake}', base(keep_reflection(k)),
                       f"The keep's reflection on the lake at dusk, as wide as the keep, under the island's shore with the lake {lake.replace('_', ' ')}."))
    out.append(one('lake_shrine', base(lake_shrine()), 'The lake shrine on its islet, open on four thin pillars, a bowl of water under its roof: three tiles across.'))
    out.append(one('keep_wall_h', base(keep_wall_h()), "The keep's curtain wall, east-west."))
    out.append(one('keep_wall_h_b', base(keep_wall_h_b()), "The keep's curtain wall with a buttress: alternate it with keep_wall_h."))
    out.append(one('keep_wall_v', base(keep_wall_v()), "The keep's curtain wall running north-south, seen from above."))
    st = fish_stall()
    out.append(one('fish_stall_l', base(half(st, 'l')), 'A fish stall, its west half.'))
    out.append(one('fish_stall_r', base(half(st, 'r')), 'A fish stall, its east half.'))
    out.append(one('throne', base(throne()), "The king's chair, plain dark oak with a teal cushion."))
    for pt in 'lcr':
        out.append(one(f'dais_{pt}', base(dais(pt)), f'A low dais of boards laid across, its {pt} part.'))
        out.append(one(f'council_table_{pt}', base(council_table(pt)), f'The long council table, its {pt} part.'))
    out.append(one('banner_lake', base(banner_lake()), 'A plain banner of the lake on the wall: teal, a pale wave across it.'))
    out.append(one('banner_lake_b', base(banner_lake(True)), 'A plain banner on the wall: three bands of blue-grey.'))
    out.append(one('fish_counter_l', base(fish_counter('l')), "The fishmonger's counter, its west end, fish on the stone."))
    out.append(one('fish_counter_r', base(fish_counter('r')), "The fishmonger's counter, its east end, a hanging scale."))
    out.append(one('shrine_floor_water', [(f'f{k}', shrine_floor_water(k)) for k in range(3)],
                   "The drowned shrine's floor under a hand of water, three frames."))
    out.append(one('shrine_wall_waterline', base(shrine_wall_waterline()), "The drowned shrine's wall, the water at half height."))
    out.append(one('shrine_altar', base(shrine_altar()), 'The altar in the drowned shrine, a low worn slab with a hollow of dark water in its top: two tiles.'))
    out.append(one('lake_king_statue', base(lake_king_statue()), "The lake king's statue for the square: a crowned king with a spear on a moulded plinth, the gold notch of the Stillness on its front; pale stone, moss, a shadow on the ground."))
    out.append(fisher.sprite())
    return out

