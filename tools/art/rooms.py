"""Furniture and rooms for the interiors of Thornwick's buildings, in the 3D look of the buildings
outside: every piece shows its top a step lighter, its front, and a darker side on the right, and
is outlined in line ink (m) like the rest of the interiors. Colours come from each building's
front: oak and plaster for the tavern, pale stone and green copper for the Warmwell, rough sooty
stone for the forge.

  furniture that opens (closed and _open, for loot in drawers and cupboards):
    dresser        16x24  a chest of drawers; open, the top drawer pulled out, a cloth and a purse in it
    sideboard      16x24  a low cupboard with plates on its rack; open, the doors wide, jars and bread
    blanket_chest  16x16  a painted chest for a wall or a bed's foot; open, the lid up, a folded blanket
  the tavern       bar_taps (a counter piece with two brass taps), keg_rack, stool
  the Warmwell     bath_bench, bath_bench_side_l/_r_top over _bottom (in profile, two cells), wash_basin, cubbies
  benches          bench_side_l + bench_side_r: the wooden bench in profile, for the side of a table
  the forge        forge_hearth (16x48, its hood rising through the two wall rows to the ceiling, embers f0 f1 f2),
                   bellows (24x16), quench_tub, weapon_rack
  the big rooms    armchair, tavern_table_l + tavern_table_r (one long table), nightstand,
                   lute_stand (16x24), notice_board (an overlay on wall_timber_in); in the forge
                   workbench_l + workbench_r (one bench), coal_heap, grindstone (16x24)
  walls            wall_timber_in, wall_ashlar, wall_rough: frames l c r like wall_wood
  windows          window_timber_in, window_ashlar: overlays on those walls, like window
  floors           floor_tile (the Warmwell, 32x32), floor_earth (the forge)

Standard library only."""
from common import PNoise, bayer, grid, sprite_text
from interior import COUNTER

OUT = 'assets/sprites/tiles/rooms.sprite'
E = '.'


def speck(x, y, seed):
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff


def put(g, x, y, c):
    if 0 <= y < len(g) and 0 <= x < len(g[0]) and c != '.':
        g[y][x] = c


def rect(g, x0, y0, x1, y1, c):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            put(g, x, y, c(x, y) if callable(c) else c)


def rows_at(g, x0, y0, rows):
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


def box(g, x0, x1, y0, depth, height, top='n', front='U', side='u', lip='S'):
    """A piece of furniture seen from the front and a little above: its top `depth` rows, lit,
    with a bright front edge; its front `height` rows; the last two columns its side in shade."""
    for y in range(y0, y0 + depth):
        for x in range(x0, x1 + 1):
            put(g, x, y, top)
    for x in range(x0, x1 - 1):
        put(g, x, y0 + depth - 1, lip)                                # the front edge of the top
    for y in range(y0 + depth, y0 + depth + height):
        for x in range(x0, x1 + 1):
            put(g, x, y, side if x >= x1 - 1 else front)


# ---- furniture that opens -------------------------------------------------------------------

def dresser(open_=False):
    g = grid(16, 24)
    box(g, 1, 14, 5, 3, 15)
    for i in range(3):                                                # three drawers
        y = 9 + i * 5
        rect(g, 2, y, 11, y + 3, 'U')
        rect(g, 2, y + 3, 11, y + 3, 'u')
        rect(g, 2, y, 11, y, 'n')
        put(g, 6, y + 2, 'Y'); put(g, 7, y + 2, 'Y')                  # brass pulls
    for x in (2, 12):                                                 # feet
        put(g, x, 23, 'u'); put(g, x + 1, 23, 'u')
    rows_at(g, 9, 1, ['.L.', '.W.', 'WWW', 'x3x'])                     # a candle in a dish on top
    if open_:
        rect(g, 1, 9, 13, 15, '.')                                    # the top drawer pulled out to us
        box(g, 1, 13, 9, 4, 4, top='K', front='U', side='u', lip='n')
        rect(g, 2, 10, 6, 11, 'w'); rect(g, 2, 11, 6, 11, 'x')        # a folded cloth
        rows_at(g, 8, 9, ['.y.', 'yYy', 'yYy'])                       # a purse
        put(g, 9, 10, 'L')
        put(g, 6, 15, 'Y'); put(g, 7, 15, 'Y')
        rect(g, 2, 16, 11, 16, 'K')                                   # the dark gap it left
    return ink(g)


def plate(g, cx, cy):
    """A plate standing on its rim, seen face on: a grey rim all round, pale inside, a bright
    spot of light at the upper left."""
    for y in range(cy - 2, cy + 3):
        for x in range(cx - 2, cx + 3):
            d = (x - cx) ** 2 + (y - cy) ** 2
            if d <= 5:
                put(g, x, y, '4' if d >= 4 else '5' if x > cx or y > cy else 'W')


def sideboard(open_=False):
    g = grid(16, 24)
    rect(g, 2, 1, 13, 11, 'u')                                        # the plate rack's back board
    rect(g, 2, 1, 13, 1, 'n')
    for cx in (4, 7, 10):                                             # three plates in a row, overlapping
        plate(g, cx, 4 if cx != 7 else 5)
    rows_at(g, 12, 3, ['q', 'Q', 'Q'])                                # a small jug at the end
    rect(g, 2, 7, 13, 7, 'n'); rect(g, 2, 8, 13, 8, 'U')              # the shelf
    rows_at(g, 3, 9, ['nnnn', 'yUUy'])                                # a bowl
    rows_at(g, 9, 9, ['.5W', '5W5'])                                  # a cup lying down
    box(g, 1, 14, 12, 3, 9)
    rect(g, 2, 16, 6, 19, 'U'); rect(g, 7, 16, 11, 19, 'U')          # two doors
    rect(g, 6, 15, 7, 20, 'u')
    put(g, 5, 17, 'Y'); put(g, 8, 18, 'Y')
    for x in (2, 12):
        put(g, x, 23, 'u'); put(g, x + 1, 23, 'u')
    if open_:
        rect(g, 2, 15, 11, 20, 'K')                                   # the inside
        rect(g, 2, 18, 11, 18, 'u')                                   # a shelf
        rows_at(g, 3, 14, ['.n.', 'qQq', 'qQq', 'qqq'])               # a stoppered jar
        rows_at(g, 7, 16, ['.yyy', 'yyyy'])                           # a loaf of bread
        rows_at(g, 3, 19, ['CCCCc', 'ccccc'])                         # folded cloths
        rows_at(g, 9, 19, ['5', '4'])                                 # a knife's handle
        for y in range(14, 21):                                       # the doors swung open
            put(g, 0, y, 'n'); put(g, 1, y, 'U')
            put(g, 14, y, 'U'); put(g, 15, y, 'u')
    return ink(g)


def blanket_chest(open_=False):
    g = grid(16, 16)
    box(g, 1, 14, 5, 3, 8, top='h', front='G', side='g', lip='H')
    for x in range(1, 15):                                            # iron bands
        put(g, x, 8, 'g')
    for y in range(5, 15):
        put(g, 3, y, '2'); put(g, 11, y, '2')
    rows_at(g, 6, 10, ['.R.', 'RLR', '.R.'])                          # a painted flower
    put(g, 7, 13, 'h'); put(g, 6, 13, 'G')
    put(g, 7, 9, 'Y'); put(g, 8, 9, 'Y')                              # the lock
    if open_:
        rect(g, 1, 0, 14, 4, 'u')                                     # the lid raised: dark oak inside
        rect(g, 2, 1, 13, 3, 'U')
        rect(g, 2, 1, 13, 1, 'n')
        rect(g, 1, 5, 14, 7, 'K')                                     # the chest open
        rect(g, 2, 5, 12, 6, 'C'); rect(g, 2, 7, 12, 7, 'c')          # a folded blanket, cream
        rect(g, 2, 6, 12, 6, 'c')
    return ink(g)


# ---- the tavern -----------------------------------------------------------------------------

def bar_taps():
    g = [list(r) for r in COUNTER]
    for cx in (5, 10):                                                # two brass taps on the counter
        rows_at(g, cx - 1, 0, ['.U.', '.U.', 'YLY', '.Y.', '.y.'])
        put(g, cx, 5, 'y')
    rows_at(g, 12, 2, ['WW', '5W'])                                   # a tankard
    return g


def keg_rack():
    g = grid(16, 24)
    for y in range(4, 24):                                            # the cradle's posts
        put(g, 1, y, 'U'); put(g, 2, y, 'u')
        put(g, 13, y, 'U'); put(g, 14, y, 'u')
    for cy in (8, 18):                                                # two kegs lying, ends to us
        for y in range(cy - 5, cy + 5):
            for x in range(2, 14):
                dx, dy = (x - 7.5) / 5.6, (y - cy + 0.5) / 5
                if dx * dx + dy * dy <= 1:
                    c = 'n' if dx * 0.7 + dy * 0.7 < -0.3 else 'U' if dx * 0.7 + dy * 0.7 < 0.4 else 'u'
                    if abs(dx * dx + dy * dy - 0.82) < 0.14:
                        c = '3' if dy < 0 else '2'                    # the hoop
                    if x in (5, 10) and abs(dy) < 0.8:
                        c = 'u'                                       # staves
                    put(g, x, y, c)
        rows_at(g, 7, cy + 2, ['Y', 'y'])                             # the spigot
    for x in range(1, 15):
        put(g, x, 13, 'n'); put(g, x, 23, 'u')                        # the cradle's rails
    return ink(g)


def stool():
    g = grid(16, 16)
    for y in range(5, 9):                                             # the round seat
        for x in range(3, 13):
            dx, dy = (x - 7.5) / 5, (y - 6.5) / 2
            if dx * dx + dy * dy <= 1:
                put(g, x, y, 'n' if y < 7 else 'U')
    for x in range(4, 12):
        put(g, x, 9, 'u')
    for x, d in ((4, -1), (7, 0), (11, 1)):                           # three legs, splayed
        for k in range(6):
            put(g, x + (d if k > 3 else 0), 10 + k, 'U' if d <= 0 else 'u')
    return ink(g)


# ---- the Warmwell ---------------------------------------------------------------------------

def bath_bench():
    """A marble bench for the baths, a bench of stone and nothing else: a thick flat slab, lit on
    top with a bright front edge, its front and its shaded right end, on two marble feet at the
    ends with the floor showing between them; a terracotta cloth folded on the left end."""
    g = grid(16, 16)
    box(g, 1, 14, 5, 3, 3, top='5', front='4', side='3', lip='W')     # the slab, thick and flat
    for x0 in (2, 10):                                                # two feet at the ends
        rect(g, x0, 11, x0 + 3, 14, '4')
        rect(g, x0 + 2, 11, x0 + 3, 14, '3')
        rect(g, x0, 11, x0 + 3, 11, '2')                              # in the slab's shadow
    rows_at(g, 2, 4, ['NNN', 'MMM'])                                  # a cloth folded on one end
    return ink(g)


BENCH = {'wood': dict(top='n', front='U', side='u', lip='S', back='n', back_front='U', leg='U', leg_dark='u')}


def bench_side(facing, mat):
    """A bench in profile, running north to south, for the side of a table: its seat seen from
    above as a long narrow board, the backrest a rail along the far side on two posts, the near
    end and its legs at the foot. `facing` is where the sitter looks: 'r' east, the backrest on
    the west; 'l' west. The light stays from the top left either way."""
    m = BENCH[mat]
    g = grid(16, 16)
    back_x, (s0, s1) = (3, (6, 11)) if facing == 'r' else (11, (4, 9))
    post_x = back_x + 2 if facing == 'r' else back_x - 1
    rect(g, back_x, 0, back_x + 1, 10, m['back'])                     # the backrest's rail
    rect(g, back_x + 1, 0, back_x + 1, 10, m['side'] if facing == 'l' else m['back'])
    for y in (3, 8):                                                  # on two posts
        rect(g, post_x, y, post_x, y + 1, m['leg_dark'])
    rect(g, back_x, 11, back_x + 1, 15, m['back_front'])              # its back leg
    rect(g, back_x + 1, 11, back_x + 1, 15, m['leg_dark'])
    rect(g, s0, 2, s1, 11, m['top'])                                  # the seat, a long board
    rect(g, s0, 2, s0, 11, m['lip'])                                  # its lit west edge
    rect(g, s1, 2, s1, 11, m['side'])                                 # and the edge in shade
    rect(g, s0, 12, s1, 13, m['front'])                               # the near end
    rect(g, s1, 12, s1, 13, m['side'])
    for x in (s0, s1 - 1):                                            # two legs under the near end
        rect(g, x, 14, x + 1, 15, m['leg'])
        put(g, x + 1, 15, m['leg_dark'])
    return ink(g)


def bath_bench_side(facing, part):
    """A marble bench in profile, two cells long, seen from above: `part` 'top' or 'bottom', one
    over the other, make one continuous seat. A pale strip with a lit edge down its whole west
    side and one shaded side, unbroken; feet only at the two ends, the far pair showing past
    the seat's sides, the near pair under its near end. `facing` ('r' east, 'l' west) raises a
    thin lip along the far edge, so the bath shows which way the sitter looks."""
    g = grid(16, 16)
    x0, x1 = 4, 11
    y0 = 2 if part == 'top' else 0
    y1 = 15 if part == 'top' else 10
    rect(g, x0, y0, x1 - 1, y1, '5')                                  # the seat from above
    rect(g, x0, y0, x0, y1, 'W')                                      # the lit west edge
    rect(g, x1, y0 + (1 if part == 'top' else 0), x1, y1 + (0 if part == 'top' else 2), '3')   # the side in shade
    lip = x0 + 1 if facing == 'r' else x1 - 1
    rect(g, lip, y0 + (1 if part == 'top' else 0), lip, y1, '4')      # the raised far edge
    if part == 'top':
        rect(g, x0, y0, x1 - 1, y0, 'W')                              # the far end, lit
        for fx in (x0 - 1, x1 + 1):                                   # the far feet, past the sides
            rect(g, fx, y0 + 2, fx, y0 + 4, '3' if fx < x0 else '2')
    else:
        rect(g, x0, 11, x1 - 1, 12, '4')                              # the near end, thick
        for fx in (x0, x1 - 1):                                       # the near feet
            rect(g, fx, 13, fx + 1, 15, '3')
            put(g, fx + 1, 15, '2')
        rect(g, x0 + 2, 13, x1 - 2, 13, '2')                          # the shadow under the seat
    return ink(g)                       # the seat runs off the cell at the join, so no outline crosses it


def wash_basin():
    g = grid(16, 24)
    rect(g, 5, 12, 10, 21, '4')                                       # the pedestal
    rect(g, 9, 12, 10, 21, '3')
    rect(g, 5, 12, 5, 21, '5')
    box(g, 3, 12, 21, 1, 2, top='4', front='3', side='2', lip='5')    # its foot
    for y in range(6, 13):                                            # the stone basin
        for x in range(1, 15):
            dx, dy = (x - 7.5) / 7, (y - 8) / 4.5
            if dx * dx + dy * dy <= 1 and y >= 6:
                put(g, x, y, '5' if dx < -0.3 else '4' if dx < 0.45 else '3')
    for x in range(2, 14):                                            # its rim, green copper, and the water
        put(g, x, 6, 'T' if x % 3 else 'V')
    for x in range(3, 13):
        put(g, x, 7, 'd' if x < 6 else 'A')
    put(g, 4, 7, 'W')
    rows_at(g, 11, 3, ['.CC', 'CCc'])                                 # a folded cloth on the rim
    return ink(g)


def cubbies():
    g = grid(16, 24)
    box(g, 1, 14, 2, 2, 20, top='n', front='U', side='u', lip='S')
    towels = 'CwqCwc'
    for i in range(6):                                                # six cells, a folded towel in each
        cx, cy = 2 + (i % 2) * 6, 5 + (i // 2) * 6
        rect(g, cx, cy, cx + 5, cy + 4, 'K')
        t = towels[i]
        rect(g, cx, cy + 2, cx + 4, cy + 4, t)
        rect(g, cx, cy + 2, cx + 4, cy + 2, {'q': 'Q', 'c': 'C'}.get(t, 'W'))   # the fold, lit
    for y in (4, 10, 16, 22):
        rect(g, 1, y, 12, y, 'n')
    rect(g, 7, 4, 7, 22, 'U')
    return ink(g)


# ---- the forge ------------------------------------------------------------------------------

def forge_hearth(f):
    """The forge's hearth on its floor tile, its hood rising through the two rows of the back
    wall to the ceiling. 16x48."""
    g = grid(16, 48)
    o = 16                                                            # the hearth sits this much lower than in 16x32
    for y in range(0, 17 + o):                                        # the hood, narrowing up into the wall
        half = 5 + y * 3 // (16 + o)
        for x in range(8 - half, 8 + half):
            c = '2' if x < 6 else '1' if x < 11 else 'm'
            if (x + y // 3) % 5 == 0:
                c = '1'
            put(g, x, y, c)
        if y > 12 + o:
            put(g, 8 - half, y, '3')
    for y in range(17 + o, 32 + o):                                   # the brick hearth
        for x in range(1, 15):
            course = (y - 17 - o) // 3
            c = 'N' if (x + course * 2) % 6 else 'M'
            if (y - 17 - o) % 3 == 2:
                c = 'M'
            if x >= 13:
                c = 'M'
            put(g, x, y, c)
    for x in range(1, 15):
        put(g, x, 17 + o, 'q'); put(g, x, 18 + o, 'N')                # the hearth's lip
    for y in range(20 + o, 27 + o):                                   # the fire bed: coals, alive
        for x in range(3, 13):
            heat = speck(x, y - o, f + 3)
            c = 'K'
            if y > 22 + o:
                c = 'L' if heat > 0.8 else 'O' if heat > 0.45 else 'o' if heat > 0.15 else 'r'
            elif y > 20 + o and heat > 0.6 - f * 0.1:
                c = 'o' if heat < 0.85 else 'O'
            put(g, x, y, c)
    rows_at(g, 6, 22 + o - (f % 2), ['.4', '4.'])                     # tongs in the fire
    return ink(g)


def bellows():
    """Two pear-shaped boards with pleated leather between, the iron nozzle to the left. 24x16."""
    g = grid(24, 16)
    cy = 5
    for x in range(5, 22):                                            # the top board, a pear seen from above
        h = 4.2 * ((x - 4) / 17) ** 0.6
        if x > 19:
            h *= 0.75
        top, bot = round(cy - h * 0.8), round(cy + h * 0.45)
        for y in range(top, bot + 1):
            put(g, x, y, 'S' if y == top else 'n')
        put(g, x, bot, 'U')
        pleat = max(2, min(5, round(h * 1.2)))                        # the leather below, folded
        for y in range(bot + 1, bot + 1 + pleat):
            put(g, x, y, 'k' if (y - bot) % 2 else 'u')               # ridges of leather, one over another
        if x >= 18:                                                   # the leather bulges at the back
            for y in range(bot + 1, bot + 1 + pleat, 2):
                put(g, x + 1, y, 'k')
        put(g, x, bot + 1 + pleat, 'n')                               # the bottom board's lit edge
        put(g, x, bot + 2 + pleat, 'u')
    rows_at(g, 10, 3, ['yYy'])                                        # a brass boss on the board
    rect(g, 0, 7, 5, 7, '4'); rect(g, 0, 8, 5, 8, '2')                # the iron nozzle
    rows_at(g, 21, 1, ['UU.', '.UU'])                                 # the handle
    return ink(g)


def quench_tub():
    g = grid(16, 16)
    box(g, 1, 14, 5, 3, 9, top='a', front='U', side='u', lip='A')
    for x in range(1, 15):
        put(g, x, 4, 'n')                                             # the rim
        put(g, x, 9, '2'); put(g, x, 13, '2')                         # hoops
    for x in range(2, 13, 3):
        put(g, x, 6, 'd')                                             # light on the water
    for k in range(5):                                                # tongs resting on the rim, handles out
        put(g, 9 + k, 4 - k, '2'); put(g, 10 + k, 4 - k, '3')
        if k < 4:
            put(g, 11 + k, 5 - k, '2')
    return ink(g)


def weapon_rack():
    g = grid(16, 24)
    for y in range(3, 24):
        put(g, 1, y, 'U'); put(g, 14, y, 'u')                         # the uprights
    for x in range(1, 15):
        put(g, x, 6, 'n'); put(g, x, 18, 'U')                         # rails
    for x, top, kind in ((3, 2, 'sword'), (6, 4, 'sword'), (9, 1, 'axe'), (12, 3, 'tongs')):
        for y in range(top, 21):
            put(g, x, y, '5' if kind == 'sword' and y < 15 else '4' if kind == 'sword' else 'U')
        if kind == 'sword':
            put(g, x - 1, 15, 'Y'); put(g, x + 1, 15, 'Y'); put(g, x, 16, 'y')   # the guard and grip
        elif kind == 'axe':
            rows_at(g, x - 2, top, ['44.', '453', '44.'])
        else:
            put(g, x - 1, top, '2'); put(g, x + 1, top, '2')
    return ink(g)


# ---- big rooms: pieces for the tavern, the forge and the bedrooms --------------------------

def armchair():
    """A padded oak armchair facing us, for the tavern's hearth: a tall rounded back, rolled
    arms, a deep seat, all in faded red cloth on oak."""
    g = grid(16, 16)
    for y in range(1, 9):                                             # the back, rounded at the top
        for x in range(3, 13):
            if y == 1 and x in (3, 12):
                continue
            c = 'N' if x < 6 else 'R' if x < 11 else 'r'
            if y == 1 or (y == 2 and x in (3, 12)):
                c = 'U'                                               # the oak rail over it
            put(g, x, y, c)
    for x in (5, 10):                                                 # two buttons
        put(g, x, 4, 'r')
    put(g, 4, 2, 'q'); put(g, 5, 2, 'q')                              # light on the rail's padding
    for x0, side in ((1, 'l'), (12, 'r')):                            # the arms, rolled, lit on top
        for y in range(6, 13):
            for x in range(x0, x0 + 3):
                c = 'N' if side == 'l' and x == x0 else 'r' if side == 'r' and x == x0 + 2 else 'R'
                if y == 6:
                    c = 'q' if side == 'l' else 'N'
                if y >= 11:
                    c = 'U' if x < x0 + 2 else 'u'                    # the oak front of the arm
                put(g, x, y, c)
    rect(g, 4, 8, 11, 9, 'N')                                         # the seat cushion, lit
    rect(g, 4, 8, 6, 8, 'q')
    rect(g, 4, 10, 11, 11, 'R'); rect(g, 10, 10, 11, 11, 'r')         # its front
    rect(g, 3, 12, 12, 12, 'U'); rect(g, 11, 12, 12, 12, 'u')         # the oak apron
    for x in (2, 13):                                                 # short turned legs
        put(g, x, 13, 'U' if x == 2 else 'u'); put(g, x, 14, 'u')
    return ink(g)


def workbench(side):
    """Half of the forge's workbench: dark oak gone grey with soot, a drawer, stout legs. The
    left half has a vice and a hammer, the right a bar of iron and the tongs; side by side they
    make one bench."""
    g = grid(16, 16)
    x0, x1 = (1, 15) if side == 'l' else (0, 14)
    for y in range(5, 9):                                             # the top, sooty
        for x in range(x0, x1 + 1):
            put(g, x, y, '2' if speck(x, y, 21) > 0.82 else 'U')
    for x in range(x0, x1 + 1):
        put(g, x, 8, 'n')                                             # its front edge, worn pale
        for y in range(9, 12):
            put(g, x, y, 'u')                                         # the apron
    if side == 'r':
        for y in range(5, 12):
            put(g, 13, y, 'K'); put(g, 14, y, 'K')                    # the end in shade
    rect(g, 4 if side == 'l' else 2, 9, 10 if side == 'l' else 8, 10, 'k')   # a drawer
    put(g, 7 if side == 'l' else 5, 10, '3')
    for x in ((2, 3) if side == 'l' else (11, 12)):                   # the legs and a stretcher
        for y in range(12, 16):
            put(g, x, y, 'u' if x % 2 else 'U')
    for x in range(x0, x1 + 1):
        put(g, x, 14, 'u')
    if side == 'l':
        rows_at(g, 1, 1, ['5544', '4..3', '5443', '.33.'])              # an iron vice at the end, jaws open
        rows_at(g, 7, 4, ['54......', '43nnnnnS', '32......'])        # a hammer lying
    else:
        rows_at(g, 1, 5, ['5554443', '4333332'])                        # a bar of iron
        rows_at(g, 7, 2, ['4...4', '.4.4.', '..5..', '.4.4.', '3...3'])   # tongs, open
        rows_at(g, 2, 3, ['.o', 'Oo'])                                  # the iron's end still warm
    return ink(g)


def coal_heap():
    """A heap of coal by the forge, black with glints, a shovel stuck in it."""
    g = grid(16, 16)
    for y in range(6, 16):
        for x in range(0, 16):
            dx, dy = (x - 7.5) / 7.6, (y - 15.5) / 10
            if dx * dx + dy * dy <= 1:
                s = speck(x, y, 31)
                c = '1' if s > 0.35 else 'K'
                if s > 0.7 and dx + dy < 0.1:
                    c = '4' if s > 0.93 else '3' if s > 0.82 else '2'   # glints on the lumps, toward the light
                elif s > 0.85:
                    c = '2'
                put(g, x, y, c)
    for k in range(8):                                                # the shovel's handle, leaning
        put(g, 10 + k // 2, 1 + k, 'n' if k % 2 else 'U')
    rows_at(g, 9, 0, ['UU'])                                          # its grip
    rows_at(g, 12, 9, ['434', '323', '.2.'])                          # the blade, in the coal
    return ink(g)


def grindstone():
    """A treadle grindstone: a round stone on an oak frame, its crank, a trough of water under
    the stone and the treadle at the foot. 16x24."""
    g = grid(16, 24)
    for y in range(12, 22):                                           # the frame's legs, splayed
        put(g, 2 - (y - 12) // 6, y, 'U'); put(g, 13 + (y - 12) // 6, y, 'u')
    box(g, 3, 12, 15, 2, 3, top='a', front='U', side='u', lip='A')    # the trough, water in it
    for y in range(2, 15):                                            # the stone's edge, its thickness to the right
        for x in range(3, 15):
            dx, dy = (x - 9) / 5.2, (y - 8) / 6
            if dx * dx + dy * dy <= 1:
                put(g, x, y, '2' if dy > 0.2 else '3')
    for y in range(2, 15):                                            # the stone's flat face, a disc
        for x in range(1, 14):
            dx, dy = (x - 7) / 5.2, (y - 8) / 6
            d = dx * dx + dy * dy
            if d <= 1:
                c = '4'
                if d > 0.72:
                    c = '5' if dx + dy < 0 else '3'                   # its rim, lit at the upper left
                elif speck(x, y, 41) > 0.85:
                    c = '3'                                           # grit in the stone
                put(g, x, y, c)
    rows_at(g, 6, 7, ['22', '2K'])                                    # the hole for the axle
    rect(g, 0, 8, 1, 8, 'u'); rect(g, 14, 8, 15, 8, 'u')              # the axle on its frame
    rows_at(g, 13, 4, ['n', 'n', 'n', 'U'])                           # the crank
    rect(g, 2, 21, 13, 22, 'U'); rect(g, 2, 21, 9, 21, 'n')           # the treadle
    rows_at(g, 9, 17, ['.U', 'U.'])                                   # its rod
    return ink(g)


def nightstand():
    """A low bedside table with one drawer and a lit candle in a brass dish."""
    g = grid(16, 16)
    box(g, 3, 12, 7, 2, 6)
    rect(g, 4, 10, 10, 12, 'U'); rect(g, 4, 12, 10, 12, 'u')          # the drawer
    put(g, 7, 11, 'Y')
    for x in (3, 11):
        put(g, x, 15, 'u'); put(g, x + 1, 15, 'u')
    rows_at(g, 6, 1, ['.O.', '.L.', '.W.', '.W.', 'yYy', '.y.'])      # the candle in its dish
    put(g, 9, 7, 'w'); put(g, 10, 7, 'w')                             # a folded note
    return ink(g)


def tavern_table(side):
    """Half of a long tavern table, scrubbed oak: tankards and a plate on the left, a jug and
    tankards on the right, the legs at the two ends."""
    g = grid(16, 16)
    x0, x1 = (1, 15) if side == 'l' else (0, 14)
    for y in range(5, 10):
        for x in range(x0, x1 + 1):
            put(g, x, y, 'n')
    for x in range(x0, x1 + 1):
        put(g, x, 5, 'S'); put(g, x, 10, 'U'); put(g, x, 11, 'u')     # the far edge lit, the apron
    if side == 'r':
        for y in range(5, 12):
            put(g, 14, y, 'u')
    for x in ((2, 3) if side == 'l' else (12, 13)):                   # the legs
        for y in range(12, 16):
            put(g, x, y, 'U' if x in (2, 12) else 'u')
    def tankard(x, y):
        rows_at(g, x, y, ['WW.', '45y', '45y', '43.'])               # pewter, foam, a handle
    if side == 'l':
        tankard(3, 3)
        rows_at(g, 8, 6, ['5WW5', '4554'])                            # a plate
        put(g, 9, 6, 'q')
        tankard(12, 4)
    else:
        rows_at(g, 3, 2, ['.qq.', 'qQQq', 'QQQs', '.ss.'])            # a clay jug
        tankard(9, 4)
    return ink(g)


def notice_board():
    """A notice board on the tavern's wall: an oak frame round cork, notes pinned on it, one with
    a red seal. An overlay on wall_timber_in, like the window."""
    g = grid(16, 16)
    rect(g, 2, 2, 13, 11, 'U')                                        # the frame
    rect(g, 2, 2, 13, 2, 'n'); rect(g, 2, 2, 2, 11, 'n')
    rect(g, 3, 3, 12, 10, 'X')                                        # cork
    for x, y in ((4, 9), (9, 4), (11, 8), (6, 6)):
        put(g, x, y, 'e')
    rows_at(g, 3, 3, ['WWw', 'W4w', 'W4w', 'www'])                    # notes, some written
    rows_at(g, 8, 4, ['WWWw', 'W44w', 'WWWw', 'W4Ww', 'wwww'])
    rows_at(g, 4, 7, ['ww', 'wR'])
    put(g, 4, 3, 'R'); put(g, 9, 4, 'O')                              # pins
    rows_at(g, 10, 9, ['R'])
    rect(g, 1, 12, 14, 12, 'u')                                       # its shadow on the wainscot
    return ink(g)


def lute_stand():
    """A lute resting on a small stand by the tavern's hearth, its neck bent back. 16x24."""
    g = grid(16, 24)
    for y in range(9, 21):                                            # the body, a pear of oak ribs
        for x in range(2, 14):
            dx, dy = (x - 7.5) / 5.5, (y - 15.5) / 5.5
            if dx * dx + dy * dy <= 1:
                put(g, x, y, 'L' if dx + dy < -0.6 else 'Y' if dx + dy < 0.3 else 'y')
    rows_at(g, 6, 14, ['.uu.', 'uKKu', 'uKKu', '.uu.'])                # the rose
    rect(g, 5, 18, 10, 18, 'U')                                       # the bridge
    for y in range(1, 10):                                            # the neck
        put(g, 7, y, 'U'); put(g, 8, y, 'u')
    rows_at(g, 7, 0, ['nnU'])                                         # the pegbox, bent back
    for y in range(2, 12, 3):
        put(g, 6, y, '5')                                             # frets catching the light
    for y in range(20, 24):                                           # the stand's legs
        put(g, 3 - (y - 20) // 2, y, 'U'); put(g, 12 + (y - 20) // 2, y, 'u')
    rect(g, 3, 21, 12, 21, 'n')
    return ink(g)


# ---- walls ----------------------------------------------------------------------------------

def wall_frames(paint):
    """l c r from paint(g, x, y): the side frames take an oak post and an inked edge."""
    out = []
    for part in 'lcr':
        g = grid(16, 16)
        for y in range(16):
            for x in range(16):
                g[y][x] = paint(x, y)
            g[y][x] = g[y][x]
        for x in range(16):                                           # the ceiling's shadow at the top
            g[0][x] = 'm'
            if bayer(x, 1) < 0.5:
                g[1][x] = 'm'
        if part == 'l':
            for y in range(16):
                g[y][0] = 'm'; g[y][1] = 'n'; g[y][2] = 'U'
        if part == 'r':
            for y in range(16):
                g[y][15] = 'm'; g[y][14] = 'u'; g[y][13] = 'U'
        out.append((part, g))
    return out


def timber_in(x, y):
    """Plaster between dark timbers above an oak wainscot."""
    if y >= 10:
        if y == 10:
            return 'n'
        if y == 15:
            return 'u'
        return 'u' if x % 4 == 0 else 'U' if (x + y) % 7 else 'n'
    if x in (7, 8) or y == 4:
        return 'u' if x != 7 or y == 4 else 'U'
    return 'w' if speck(x, y, 2) > 0.08 else 'x'


def ashlar_wall(x, y):
    """Pale dressed stone, a band of green tiles, a plinth."""
    if 8 <= y <= 9:
        return 'T' if (x // 2 + y) % 2 else 't'
    if y >= 14:
        return '3' if y == 14 else '2'
    course = y // 4
    if y % 4 == 3 or (x + course * 4) % 8 == 0:
        return '4'                                                    # the joints
    return '5' if speck(x, y, 5) > 0.15 else 'w'


def window_timber_in():
    """A casement in the tavern's plaster, lit by the day outside: oak frame, four panes, a sill
    over the wainscot. An overlay on wall_timber_in, like window on wall_wood."""
    g = grid(16, 16)
    rect(g, 2, 2, 13, 10, 'n')                                        # the frame
    rect(g, 12, 3, 13, 10, 'U')
    for x0, y0 in ((3, 3), (8, 3), (3, 7), (8, 7)):                   # four panes, the light falling down-right
        for y in range(y0, y0 + 3):
            for x in range(x0, x0 + 4):
                put(g, x, y, 'L' if (x - x0) + (y - y0) < 2 else 'Y' if (x - x0) + (y - y0) < 5 else 'O')
    rect(g, 7, 3, 7, 9, 'U'); rect(g, 3, 6, 11, 6, 'U')               # the mullion and the transom
    rect(g, 1, 10, 14, 10, 'S'); rect(g, 1, 11, 14, 11, 'U')          # the sill
    return ink(g)


def window_ashlar():
    """A narrow, tall opening in the Warmwell's pale stone, round at the top, a dressed stone
    border, a green tile at its keystone and its sill. An overlay on wall_ashlar."""
    g = grid(16, 16)
    for y in range(1, 14):                                            # the stone border
        for x in range(4, 12):
            if y < 4 and (x - 7.5) ** 2 + (y - 4) ** 2 > 14:
                continue
            put(g, x, y, '5' if x < 6 else 'W' if x < 10 else '4')
    for y in range(3, 12):                                            # the opening: daylight, cool
        for x in range(6, 10):
            if y < 5 and (x - 7.5) ** 2 + (y - 5) ** 2 > 4.5:
                continue
            put(g, x, y, 'A' if x < 8 and y < 8 else 'd' if y < 10 else 'B')
    rect(g, 6, 7, 9, 7, '4')                                          # a glazing bar
    rows_at(g, 7, 1, ['TT'])                                          # the keystone
    rect(g, 3, 12, 12, 12, 'T'); rect(g, 3, 13, 12, 13, 't')          # the sill, green tile
    return ink(g)


ROUGH = PNoise(16, 4, 9)


def rough_wall(x, y):
    """Rough stones, sootier toward the top."""
    v = ROUGH(x, y) + speck(x, y, 6) * 0.2
    if v < 0.32:
        return 'm' if y < 6 else '1'                                  # the gaps between stones
    soot = y < 5 + int(3 * speck(x, 0, 4))
    if v > 0.75:
        return '2' if soot else '4'
    return '1' if soot and bayer(x, y) < 0.6 else '3' if v > 0.55 else '2'


# ---- the tavern in depth: a back wall two tiles high, side and front walls seen from above -----

def inn_wall(x, y):
    """The tavern's back wall over two rows, y 0 to 31: the ceiling's shadow, an oak wall plate,
    plaster between posts with a rail across, then an oak wainscot down to the floor."""
    if y < 2:
        return 'm' if y == 0 or bayer(x, y) < 0.5 else 'u'
    if y < 5:
        return 'nUu'[y - 2]                                           # the wall plate, lit on top
    if y >= 20:
        if y == 20:
            return 'S' if x % 8 else 'n'                              # the wainscot's cap rail
        if y == 21:
            return 'n'
        if y == 31:
            return 'u'
        return 'u' if x % 4 == 3 else 'n' if x % 4 == 0 and speck(x, y // 3, 3) > 0.4 else 'U'
    if x in (7, 8):
        return 'U' if x == 7 else 'u'                                 # a post
    if y in (12, 13):
        return 'U' if y == 12 else 'u'                                # the rail
    if y == 5:
        return 'x'                                                    # under the plate, in shade
    return 'w' if speck(x, y, 2) > 0.07 else 'x'


def wall_pair(paint):
    """Two wall sprites, the top row and the low row, each l c r, from paint(x, y) over 32 rows."""
    out = []
    for half in (0, 1):
        frames = []
        for part in 'lcr':
            g = [[paint(x, y + 16 * half) for x in range(16)] for y in range(16)]
            if part == 'l':
                for y in range(16):
                    g[y][0] = 'm'; g[y][1] = 'n'; g[y][2] = 'U'
            if part == 'r':
                for y in range(16):
                    g[y][15] = 'm'; g[y][14] = 'u'; g[y][13] = 'U'
            frames.append((part, g))
        out.append(frames)
    return out


OAK = {'lit': 'S', 'top': 'n', 'edge': 'U', 'face': 'U', 'joint': 'u', 'seed': 21}
STONE = {'lit': '5', 'top': '4', 'edge': '3', 'face': '3', 'joint': '2', 'seed': 22}


def cap(g, x0, y0, x1, y1, mat=OAK):
    """The top of a wall seen from above, its left edge catching the light, a joint now and
    then: oak for the tavern, stone for the forge."""
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            c = mat['lit'] if x == x0 else mat['edge'] if x == x1 else mat['top']
            if c == mat['top'] and speck(x, y, mat['seed']) > 0.86:
                c = mat['edge']
            if mat is STONE and y % 6 == 5 and x0 < x < x1:
                c = mat['edge']                                       # the joints between cap stones
            put(g, x, y, c)


def face(x, y, mat):
    """The face of a low wall turned to us: oak boards, or stone in courses."""
    if mat is OAK:
        return mat['joint'] if x % 5 == 4 or y == 11 else mat['face']
    if y in (8, 11) or (x + (4 if y > 8 else 0)) % 8 == 7:
        return mat['joint']
    return '4' if y in (5, 9) else mat['face']


def dark(g):
    """Ink round what is drawn, and the dark outside the room in what is left."""
    g = ink(g)
    return [[('K' if c == '.' else c) for c in r] for r in g]


def relight(g, xs, ys, mat):
    """After a mirror, put the light back on the left of a wall's top."""
    for y in ys:
        for x in xs:
            g[y][x] = {mat['lit']: mat['edge'], mat['edge']: mat['lit']}.get(g[y][x], g[y][x])


def wall_side(side, mat=OAK):
    """A side wall seen from above: the top of the wall down the inner edge of the cell, the
    dark outside beyond it. Frames l c r alike (a wall in a column takes l)."""
    g = grid(16, 16)
    cap(g, 10, 0, 14, 15, mat)
    if side == 'r':
        g = [r[::-1] for r in g]
        relight(g, range(16), range(16), mat)
    g = dark(g)
    return [(p, [r[:] for r in g]) for p in 'lcr']


def wall_bottom(mat=OAK):
    """The low front wall: its top, then its face to us; l and r are its ends by the doorway,
    c runs on."""
    out = []
    for part in 'lcr':
        g = grid(16, 16)
        x0 = 1 if part == 'l' else 0
        x1 = 14 if part == 'r' else 15
        for y in range(1, 5):
            for x in range(x0, x1 + 1):
                put(g, x, y, mat['lit'] if y == 1 else mat['top'] if speck(x, y, 23) < 0.85 else mat['edge'])
        for y in range(5, 12):
            for x in range(x0, x1 + 1):
                put(g, x, y, face(x, y, mat))
        g = dark(g)
        if part != 'l':
            for y in range(1, 12):
                g[y][0] = g[y][1]
        if part != 'r':
            for y in range(1, 12):
                g[y][15] = g[y][14]
        out.append((part, g))
    return out


def wall_corner(side, mat=OAK):
    """Where a side wall meets the low front wall: the top turns the corner, the face runs out to
    the side."""
    g = grid(16, 16)
    cap(g, 10, 0, 14, 4, mat)
    for y in range(1, 5):
        for x in range(15, 16):
            put(g, x, y, mat['lit'] if y == 1 else mat['top'])
    for y in range(5, 12):
        for x in range(10, 16):
            put(g, x, y, face(x, y, mat))
    g = dark(g)
    for x in range(10, 15):
        g[0][x] = g[1][x]
    for y in range(1, 12):
        g[y][15] = g[y][14]
    if side == 'r':
        g = [r[::-1] for r in g]
        relight(g, range(1, 6), range(5), mat)
    return [(p, [r[:] for r in g]) for p in 'lcr']


def chair_side(facing):
    """A wooden chair in profile, for the end of a table: the back post on the far side, the seat
    seen a little from above, the front leg under its edge, a stretcher between the legs. Drawn
    facing right; facing left is its mirror."""
    g = grid(16, 16)
    rect(g, 3, 1, 6, 1, 'n'); rect(g, 3, 2, 6, 2, 'U')                # the crest rail's end
    for y in range(2, 16):                                            # the back post, down to the floor
        put(g, 4, y, 'n'); put(g, 5, y, 'U')
    rect(g, 4, 5, 5, 5, 'u')                                          # a slat's end
    rect(g, 6, 8, 12, 8, 'S'); rect(g, 6, 9, 12, 9, 'n')              # the seat, its top lit
    rect(g, 4, 10, 12, 10, 'U'); rect(g, 4, 11, 12, 11, 'u')          # its edge
    for y in range(12, 16):                                           # the front leg
        put(g, 11, y, 'U'); put(g, 12, y, 'u')
    rect(g, 6, 13, 10, 13, 'u')                                       # the stretcher
    g = ink(g)
    if facing == 'l':
        g = [r[::-1] for r in g]
    return g


def bar_stool():
    """A tall stool for the counter, 16x24: a light round seat at the counter's height on thin
    legs, the floor showing between them, a footrest ring. Only the seat is inked, so the legs
    stay light."""
    g = grid(16, 24)
    for y in range(8, 12):                                            # the seat
        for x in range(3, 13):
            dx, dy = (x - 7.5) / 4.6, (y - 9.5) / 2.1
            if dx * dx + dy * dy <= 1:
                put(g, x, y, ('S' if dx + dy < -0.9 else 'n') if y < 11 else 'U')
    g = ink(g)
    for x, d, c in ((4, -1, 'U'), (11, 1, 'U'), (8, 0, 'u')):         # the legs, splayed at the foot
        for y in range(13, 24):
            put(g, x + (d if y > 19 else 0), y, c)
    for x in range(5, 11):                                            # the footrest
        put(g, x, 18, 'n' if x < 8 else 'U')
    for x in (3, 12):                                                 # the feet
        put(g, x, 23, 'u')
    return g


def stool_low():
    """The low stool, its three legs planted on the floor: a round seat, a ring under it."""
    g = grid(16, 16)
    for x, d, c in ((4, -1, 'U'), (11, 1, 'u'), (7, 0, 'U')):
        for y in range(8, 16):
            put(g, x + (d if y > 12 else 0), y, c)
    for x in range(4, 12):
        put(g, x, 12, 'U')
    for y in range(3, 8):
        for x in range(2, 14):
            dx, dy = (x - 7.5) / 5.6, (y - 4.5) / 2.4
            if dx * dx + dy * dy <= 1:
                put(g, x, y, ('S' if dx + dy < -0.9 else 'n') if y < 6 else 'U')
    for x in range(3, 13):
        put(g, x, 7, 'u')
    return ink(g)


def inn_table(side):
    """Half of a long oak table seen from above: a deep scrubbed top with its planks, the near
    edge, the legs at the two ends. Left: two tankards and a plate of bread and cheese. Right: a
    jug, a tankard and a candle."""
    g = grid(16, 16)
    x0, x1 = (1, 15) if side == 'l' else (0, 14)
    for y in range(2, 11):
        for x in range(x0, x1 + 1):
            put(g, x, y, 'S' if y == 2 else 'U' if y in (5, 8) and speck(x, y, 31) > 0.3 else 'n')
    for x in range(x0, x1 + 1):
        put(g, x, 11, 'U'); put(g, x, 12, 'u')
    if side == 'r':
        for y in range(3, 13):
            put(g, 14, y, 'u')
    for x in ((2, 3) if side == 'l' else (12, 13)):
        for y in range(13, 16):
            put(g, x, y, 'U' if x in (2, 12) else 'u')

    def tankard(x, y):
        rows_at(g, x, y, ['WW.', '45y', '43y'])

    if side == 'l':
        tankard(3, 3)
        rows_at(g, 7, 5, ['.444.', '45WL4', '4ZLY4', '.444.'])      # a plate: bread and cheese
        tankard(12, 6)
    else:
        rows_at(g, 2, 2, ['.qq.', 'qQqq', 'qqqN', '.NN.'])            # a clay jug
        tankard(8, 6)
        rows_at(g, 11, 0, ['.O.', '.L.', '.W.', '.W.', 'yYy'])        # a candle in its dish
    return ink(g)


def shelf_goods(kind):
    """Oak shelving against the back wall, 16x32, standing on the floor and rising to the plate:
    an overlay on the low wall row. 'pantry': bottles, crocks and cheeses, sacks at the bottom;
    'crockery': plates on their rims, mugs on hooks, jugs."""
    g = grid(16, 32)
    rect(g, 1, 4, 14, 31, 'u')                                        # the back boards in shade
    for y in range(4, 32):
        put(g, 1, y, 'n'); put(g, 14, y, 'U')                         # the uprights
    rect(g, 0, 3, 15, 3, 'n'); rect(g, 0, 4, 15, 4, 'U')              # the cornice
    for y in (12, 20, 28):                                            # three shelves
        rect(g, 1, y, 14, y, 'n'); rect(g, 1, y + 1, 14, y + 1, 'U')
    rect(g, 1, 30, 14, 31, 'U')
    if kind == 'pantry':
        for i, (x, c) in enumerate(((3, 'G'), (5, 'r'), (8, 'G'), (11, 'B'))):
            rows_at(g, x, 6 + (i % 2), ['n', c, c + c, c + c, c + c][: 6 - (i % 2)])
            put(g, x, 8 + (i % 2), 'W')                               # a glint on the glass
        rows_at(g, 2, 15, ['.xx.', 'NNNN', 'NqNN', 'MMMM'])           # a crock
        rows_at(g, 7, 16, ['LLLY', 'YYYy', 'yyyy'])                   # a cheese
        rows_at(g, 11, 15, ['.xx', 'NqN', 'MMM'])
        rows_at(g, 2, 23, ['.ZZ.', 'ZXXZ', 'XXXz', 'zzzz'])           # sacks of meal
        rows_at(g, 7, 23, ['.ZZ.', 'ZZXX', 'XXXz', 'zzzz'])
        rows_at(g, 11, 25, ['RR', 'Rr'])                              # apples
        put(g, 12, 24, 'R')
    else:
        for cx in (4, 8, 11):
            plate(g, cx, 8)
        for x in (3, 7, 11):                                          # mugs
            rows_at(g, x, 16, ['WW.', '45y', '43y'])
        rows_at(g, 2, 22, ['.qq.', 'qQqq', 'qqqN', 'qqqN', '.NN.'])     # jugs
        rows_at(g, 8, 22, ['.44.', '4554', '4544', '4443', '.33.'])
    return ink(g)


def window_inn():
    """A casement high in the tavern's back wall, 16x24, its middle on the line between the two
    wall rows: oak frame, four lit panes, a sill. An overlay on the low row."""
    g = grid(16, 24)
    rect(g, 2, 3, 13, 18, 'n')
    rect(g, 12, 4, 13, 18, 'U')
    for x0, y0 in ((3, 4), (8, 4), (3, 11), (8, 11)):
        for y in range(y0, y0 + 6):
            for x in range(x0, x0 + 4):
                d = (x - x0) + (y - y0)
                put(g, x, y, 'L' if d < 2 else 'Y' if d < 6 else 'O')
    rect(g, 7, 4, 7, 16, 'U'); rect(g, 3, 10, 11, 10, 'U')
    rect(g, 1, 17, 14, 17, 'S'); rect(g, 1, 18, 14, 18, 'U')
    return ink(g)


def wall_painting():
    """A small painting hung on the tavern's wall, 16x24: the vale under a pale sky, the sea
    beyond, in a plain oak frame. An overlay on the low row; it hangs over the line between the
    rows."""
    g = grid(16, 24)
    rect(g, 1, 4, 14, 15, 'U')
    rect(g, 1, 4, 14, 4, 'n'); rect(g, 1, 4, 1, 15, 'n')
    for y in range(5, 15):
        for x in range(2, 14):
            hill = 10 + int(2 * speck(x // 3, 0, 41))
            put(g, x, y, 'C' if y < 8 else 'c' if y < 9 else 'B' if y < hill else 'h' if y < 13 else 'G')
    rows_at(g, 10, 6, ['WW'])                                         # a cloud
    rect(g, 1, 16, 14, 16, 'u')                                       # its shadow on the plaster
    return ink(g)


def wall_pans():
    """Pots and pans on hooks along an oak rail, 16x24, by the tavern's kitchen hatch: a copper
    pan, a ladle, a small pot. An overlay on the low row."""
    g = grid(16, 24)
    rect(g, 0, 4, 15, 4, 'n'); rect(g, 0, 5, 15, 5, 'U')              # the rail
    for x in (3, 8, 12):
        put(g, x, 6, '3')                                             # hooks
    for y in range(7, 10):                                            # the pan's handle
        put(g, 3, y, 'u')
    for y in range(10, 17):
        for x in range(0, 7):
            dx, dy = (x - 3) / 3.2, (y - 13) / 3.2
            if dx * dx + dy * dy <= 1:
                put(g, x, y, 'O' if dx + dy < -0.8 else 'Y' if dx + dy < 0.3 else 'y')
    for y in range(7, 14):                                            # the ladle
        put(g, 8, y, '4')
    rows_at(g, 7, 14, ['454', '343'])
    rows_at(g, 10, 8, ['.3.3.', '22222', '23332', '23332', '.222.'])  # the pot
    return ink(g)


def hearth_inn(f):
    """The tavern's hearth set into the back wall, 16x32, rising to the ceiling: a stone chimney
    breast, an oak mantel with a jug on it, the fire low in its opening. Frames f0 f1."""
    g = grid(16, 32)
    for y in range(2, 32):
        for x in range(1, 15):
            course = y // 3
            c = '3' if (x + course * 3) % 6 else '2'
            if y % 3 == 2:
                c = '2'
            elif x < 4 and c == '3':
                c = '4'
            put(g, x, y, c)
    rect(g, 0, 17, 15, 17, 'n'); rect(g, 0, 18, 15, 18, 'U')          # the mantel
    rows_at(g, 11, 14, ['.q', 'qq', 'qN'])                            # a jug on it
    rect(g, 3, 21, 12, 31, 'K')                                       # the opening
    rect(g, 3, 20, 12, 20, '4')
    flames = (['..O..O..', '.OLOOLO.', 'OLLLLLOo', 'oOOOOOOo'],
              ['.O...O..', '.OLO.LO.', 'oLLLLLLO', 'oOOOOOOo'])[f]
    rows_at(g, 4, 25, flames)
    rect(g, 4, 29, 11, 30, 'y')                                       # the logs
    rect(g, 5, 29, 10, 29, 'o')
    return ink(g)


def side_shelf(side, goods):
    """A low cabinet along a side wall, seen from above, 16x24: its deep top running along the
    wall with things on it, its short end turned to us. Drawn for the left wall; the right one is
    its mirror. goods 'a': a crock, two bottles laid down, a cheese; 'b': folded cloth, a basket
    of eggs, a candle."""
    g = grid(16, 24)
    box(g, 1, 11, 6, 11, 6)
    for y in range(6, 17):                                            # the wall side of the top in shade
        put(g, 1, y, 'U')
    if goods == 'a':
        rows_at(g, 3, 4, ['.xx.', 'NNNN', 'NqNN', 'MMMM'])            # a crock
        rows_at(g, 3, 10, ['nGGGG', 'nGGGW'])                         # bottles laid down
        rows_at(g, 3, 12, ['nrrrr', 'nrrrW'])
        rows_at(g, 5, 14, ['LLY', 'YYy'])                             # a cheese
    else:
        rows_at(g, 2, 5, ['WWWWw', 'wwwwx', 'RRRRr', 'rrrrr'])        # folded linen and a red cloth
        rows_at(g, 3, 10, ['yYYy', 'WWWy', 'yWWy', '.yy.'])           # eggs in a basket
        rows_at(g, 8, 2, ['O', 'L', 'W', 'W', 'Y'])                   # a candle
    g = ink(g)
    if side == 'r':
        g = [r[::-1] for r in g]
    return g


def keg_side(side):
    """A keg lying on its cradle against a side wall, its head turned into the room with the
    spigot in it. Drawn for the left wall; the right one is its mirror."""
    g = grid(16, 16)
    for y in range(3, 12):                                            # the body, bellied
        for x in range(1, 12):
            belly = 4.6 - 0.25 * abs(x - 6) ** 1.2
            if abs(y - 7) <= belly:
                c = 'n' if y < 6 else 'U' if y < 10 else 'u'
                if x in (3, 9):
                    c = '3' if y < 7 else '2'                         # the hoops
                put(g, x, y, c)
    for y in range(3, 12):                                            # the head, an oval of end grain
        for x in range(11, 15):
            if ((x - 12.5) / 1.8) ** 2 + ((y - 7) / 4.6) ** 2 <= 1:
                put(g, x, y, 'Z' if x < 13 else 'X')
    rows_at(g, 14, 7, ['Y', 'y'])                                     # the spigot
    for x in (3, 9):                                                  # the cradle
        rect(g, x - 1, 12, x, 15, 'U')
    rect(g, 1, 13, 11, 13, 'u')
    return ink(g) if side == 'l' else [r[::-1] for r in ink(g)]


def long_chest(part):
    """Half of a long chest for the low front wall, two tiles wide: an oak lid with iron bands,
    its front to us, the lock where the halves meet."""
    g = grid(16, 16)
    x0, x1 = (1, 15) if part == 'l' else (0, 14)
    box(g, x0, x1, 4, 5, 6, top='n', front='U', side='U', lip='S')
    if part == 'r':
        for y in range(4, 15):
            put(g, 13, y, 'u'); put(g, 14, y, 'u')
    for x in ((4, 11) if part == 'l' else (4, 10)):                   # iron bands over the lid and down
        for y in range(4, 15):
            put(g, x, y, '3' if y < 9 else '2')
    if part == 'l':
        rows_at(g, 14, 9, ['YY', 'Yy'])                               # the lock, half on each piece
    else:
        rows_at(g, 0, 9, ['Y', 'y'])
    for x in ((2, 3) if part == 'l' else (12, 13)):
        put(g, x, 15, 'u')
    return ink(g)


def sacks():
    """Two sacks of meal leaning together, their necks tied, a little spilt at the foot."""
    g = grid(16, 16)
    for cx, top, w in ((5, 4, 4.2), (10, 6, 3.8)):
        for y in range(top, 15):
            for x in range(16):
                half = w * min(1, (y - top + 2) / 5)
                if abs(x - cx) <= half:
                    put(g, x, y, 'Z' if x < cx - 1 else 'X' if x < cx + 2 else 'z')
        rows_at(g, cx - 1, top - 2, ['ZX', 'yy'])                     # the tied neck
    rows_at(g, 3, 15, ['ff.ff'])
    g = ink(g)
    for x in (3, 4, 6, 7):
        g[15][x] = 'f'
    return g


def basket():
    """A wicker basket of apples with a loaf on top."""
    g = grid(16, 16)
    for y in range(8, 15):
        for x in range(2, 14):
            if abs(x - 7.5) <= 5.5 - (y - 8) * 0.3:
                put(g, x, y, 'Y' if (x + y) % 3 == 0 else 'y' if y > 11 else 'n')
    rect(g, 2, 8, 13, 8, 'Y')
    for x, y in ((4, 6), (7, 6), (10, 7), (5, 7), (9, 6)):
        rows_at(g, x, y, ['RR', 'Rr'])
        put(g, x, y, 'o')
    rows_at(g, 7, 4, ['.ZZZ.', 'ZXXXZ', 'zzzzz'])                     # the loaf
    return ink(g)


def forge_wall(x, y):
    """The forge's back wall over two rows: rough stones black with soot up high, a plinth of
    big blocks along the floor."""
    if y < 2:
        return 'm' if y == 0 or bayer(x, y) < 0.5 else '1'
    if y >= 27:
        if y == 27:
            return '4'
        return '1' if (x + (4 if y > 29 else 0)) % 8 == 0 or y == 31 else '2' if y > 29 else '3'
    v = ROUGH(x, y) + speck(x, y, 6) * 0.2
    if v < 0.32:
        return 'm' if y < 12 else '1'
    soot = y < 10 + int(5 * speck(x, 0, 4))
    if v > 0.75:
        return '2' if soot else '4'
    return '1' if soot and bayer(x, y) < 0.6 else '3' if v > 0.55 else '2'


def wall_tongs():
    """The smith's tools on a rack in the forge's wall, 16x24: tongs, a hammer, a file. An
    overlay on the low row."""
    g = grid(16, 24)
    rect(g, 0, 4, 15, 4, 'n'); rect(g, 0, 5, 15, 5, 'U')              # the rack
    for y in range(6, 18):                                            # the tongs, their jaws down
        put(g, 2 + (y > 13), y, '2'); put(g, 5 - (y > 13), y, '3')
    rows_at(g, 2, 18, ['3.3', '2.2'])
    for y in range(6, 15):                                            # the hammer's haft
        put(g, 8, y, 'U')
    rows_at(g, 6, 15, ['44443', '33332'])                             # its head
    for y in range(6, 16):                                            # the file
        put(g, 12, y, '3' if y % 2 else '4')
    rows_at(g, 12, 16, ['U', 'U', 'u'])
    return ink(g)


def wall_weapons():
    """A sword and an axe hung on pegs in the forge's wall, new from the anvil, 16x24. An
    overlay on the low row."""
    g = grid(16, 24)
    for i in range(14):                                               # the sword, point down to the right
        x, y = 2 + i * 0.55, 3 + i
        put(g, int(x), y, '5' if i < 11 else '4')
        put(g, int(x) + 1, y, '4' if i < 11 else '3')
    rows_at(g, 0, 5, ['.YYYy'])                                       # the cross guard
    rows_at(g, 1, 2, ['U', 'u', 'Y'][:3])
    for y in range(4, 20):                                            # the axe's haft
        put(g, 11, y, 'U'); put(g, 12, y, 'u')
    rows_at(g, 8, 4, ['444.', '5443', '4433', '.33.'])                # its head
    for x, y in ((3, 3), (11, 3)):
        put(g, x + 1, y, '2')                                         # the pegs
    return ink(g)


# ---- floors ---------------------------------------------------------------------------------

def floor_tile():
    """Large pale slabs, one to a tile, two shades in a soft check; a small green diamond where
    four slabs meet, once in every two by two tiles. 32x32, laid like the other wide grounds."""
    g = grid(32, 32)
    for y in range(32):
        for x in range(32):
            c = '5' if (x // 16 + y // 16) % 2 else 'w'
            if speck(x, y, 7) > 0.97:
                c = 'w' if c == '5' else '5'                          # a fleck in the stone
            if x % 16 == 0 or y % 16 == 0:
                c = 'x'                                               # the joints
            g[y][x] = c
    for dy in range(-2, 3):                                           # the diamond
        for dx in range(-2, 3):
            if abs(dx) + abs(dy) <= 2:
                g[16 + dy][16 + dx] = 't' if abs(dx) + abs(dy) == 2 else 'T'
    return g


def floor_earth():
    """Beaten earth: small darker hollows, a few pale grits, a rare flake of iron."""
    g = grid(16, 16)
    for y in range(16):
        for x in range(16):
            s = speck(x, y, 11)
            c = 'X' if speck(x // 2, (y + (x // 2) % 2) // 2, 12) > 0.78 else 'e'
            if s > 0.95:
                c = 'Z' if c == 'e' else 'e'
            if s < 0.012:
                c = '3'
            g[y][x] = c
    return g


def sprites():
    one = lambda g: [('base', g)]
    out = [
        (OUT, sprite_text('dresser', 16, 24, one(dresser()), __doc__.split('\n\n')[0].replace('"""', ''))),
        (OUT, sprite_text('dresser_open', 16, 24, one(dresser(True)))),
        (OUT, sprite_text('sideboard', 16, 24, one(sideboard()))),
        (OUT, sprite_text('sideboard_open', 16, 24, one(sideboard(True)))),
        (OUT, sprite_text('blanket_chest', 16, 16, one(blanket_chest()))),
        (OUT, sprite_text('blanket_chest_open', 16, 16, one(blanket_chest(True)))),
        (OUT, sprite_text('bar_taps', 16, 16, one(bar_taps()))),
        (OUT, sprite_text('keg_rack', 16, 24, one(keg_rack()))),
        (OUT, sprite_text('stool', 16, 16, one(stool()))),
        (OUT, sprite_text('bath_bench', 16, 16, one(bath_bench()))),
        (OUT, sprite_text('bath_bench_side_l_top', 16, 16, one(bath_bench_side('l', 'top')))),
        (OUT, sprite_text('bath_bench_side_l_bottom', 16, 16, one(bath_bench_side('l', 'bottom')))),
        (OUT, sprite_text('bath_bench_side_r_top', 16, 16, one(bath_bench_side('r', 'top')))),
        (OUT, sprite_text('bath_bench_side_r_bottom', 16, 16, one(bath_bench_side('r', 'bottom')))),
        (OUT, sprite_text('bench_side_l', 16, 16, one(bench_side('l', 'wood')))),
        (OUT, sprite_text('bench_side_r', 16, 16, one(bench_side('r', 'wood')))),
        (OUT, sprite_text('wash_basin', 16, 24, one(wash_basin()))),
        (OUT, sprite_text('cubbies', 16, 24, one(cubbies()))),
        (OUT, sprite_text('forge_hearth', 16, 48, [(f'f{f}', forge_hearth(f)) for f in range(3)])),
        (OUT, sprite_text('bellows', 24, 16, one(bellows()))),
        (OUT, sprite_text('quench_tub', 16, 16, one(quench_tub()))),
        (OUT, sprite_text('weapon_rack', 16, 24, one(weapon_rack()))),
        (OUT, sprite_text('armchair', 16, 16, one(armchair()))),
        (OUT, sprite_text('workbench_l', 16, 16, one(workbench('l')))),
        (OUT, sprite_text('workbench_r', 16, 16, one(workbench('r')))),
        (OUT, sprite_text('coal_heap', 16, 16, one(coal_heap()))),
        (OUT, sprite_text('grindstone', 16, 24, one(grindstone()))),
        (OUT, sprite_text('nightstand', 16, 16, one(nightstand()))),
        (OUT, sprite_text('tavern_table_l', 16, 16, one(tavern_table('l')))),
        (OUT, sprite_text('tavern_table_r', 16, 16, one(tavern_table('r')))),
        (OUT, sprite_text('notice_board', 16, 16, one(notice_board()))),
        (OUT, sprite_text('lute_stand', 16, 24, one(lute_stand()))),
        (OUT, sprite_text('wall_timber_in', 16, 16, wall_frames(timber_in))),
        (OUT, sprite_text('wall_ashlar', 16, 16, wall_frames(ashlar_wall))),
        (OUT, sprite_text('wall_rough', 16, 16, wall_frames(rough_wall))),
        (OUT, sprite_text('window_timber_in', 16, 16, one(window_timber_in()))),
        (OUT, sprite_text('window_ashlar', 16, 16, one(window_ashlar()))),
        (OUT, sprite_text('wall_inn_top', 16, 16, wall_pair(inn_wall)[0])),
        (OUT, sprite_text('wall_inn', 16, 16, wall_pair(inn_wall)[1])),
        (OUT, sprite_text('wall_inn_side_l', 16, 16, wall_side('l'))),
        (OUT, sprite_text('wall_inn_side_r', 16, 16, wall_side('r'))),
        (OUT, sprite_text('wall_inn_bottom', 16, 16, wall_bottom())),
        (OUT, sprite_text('wall_inn_corner_l', 16, 16, wall_corner('l'))),
        (OUT, sprite_text('wall_inn_corner_r', 16, 16, wall_corner('r'))),
        (OUT, sprite_text('chair_side_l', 16, 16, one(chair_side('l')))),
        (OUT, sprite_text('chair_side_r', 16, 16, one(chair_side('r')))),
        (OUT, sprite_text('bar_stool', 16, 24, one(bar_stool()))),
        (OUT, sprite_text('stool_low', 16, 16, one(stool_low()))),
        (OUT, sprite_text('inn_table_l', 16, 16, one(inn_table('l')))),
        (OUT, sprite_text('inn_table_r', 16, 16, one(inn_table('r')))),
        (OUT, sprite_text('shelf_pantry', 16, 32, one(shelf_goods('pantry')))),
        (OUT, sprite_text('shelf_crockery', 16, 32, one(shelf_goods('crockery')))),
        (OUT, sprite_text('window_inn', 16, 24, one(window_inn()))),
        (OUT, sprite_text('wall_painting', 16, 24, one(wall_painting()))),
        (OUT, sprite_text('wall_pans', 16, 24, one(wall_pans()))),
        (OUT, sprite_text('hearth_inn', 16, 32, [(f'f{f}', hearth_inn(f)) for f in range(2)])),
        (OUT, sprite_text('side_shelf_l', 16, 24, one(side_shelf('l', 'a')))),
        (OUT, sprite_text('side_shelf_l_b', 16, 24, one(side_shelf('l', 'b')))),
        (OUT, sprite_text('side_shelf_r', 16, 24, one(side_shelf('r', 'a')))),
        (OUT, sprite_text('side_shelf_r_b', 16, 24, one(side_shelf('r', 'b')))),
        (OUT, sprite_text('keg_side_l', 16, 16, one(keg_side('l')))),
        (OUT, sprite_text('keg_side_r', 16, 16, one(keg_side('r')))),
        (OUT, sprite_text('long_chest_l', 16, 16, one(long_chest('l')))),
        (OUT, sprite_text('long_chest_r', 16, 16, one(long_chest('r')))),
        (OUT, sprite_text('sacks', 16, 16, one(sacks()))),
        (OUT, sprite_text('basket', 16, 16, one(basket()))),
        (OUT, sprite_text('wall_forge_top', 16, 16, wall_pair(forge_wall)[0])),
        (OUT, sprite_text('wall_forge', 16, 16, wall_pair(forge_wall)[1])),
        (OUT, sprite_text('wall_forge_side_l', 16, 16, wall_side('l', STONE))),
        (OUT, sprite_text('wall_forge_side_r', 16, 16, wall_side('r', STONE))),
        (OUT, sprite_text('wall_forge_bottom', 16, 16, wall_bottom(STONE))),
        (OUT, sprite_text('wall_forge_corner_l', 16, 16, wall_corner('l', STONE))),
        (OUT, sprite_text('wall_forge_corner_r', 16, 16, wall_corner('r', STONE))),
        (OUT, sprite_text('wall_tongs', 16, 24, one(wall_tongs()))),
        (OUT, sprite_text('wall_weapons', 16, 24, one(wall_weapons()))),
        (OUT, sprite_text('floor_tile', 32, 32, one(floor_tile()))),
        (OUT, sprite_text('floor_earth', 16, 16, one(floor_earth()))),
    ]
    return out
