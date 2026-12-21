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
  the Warmwell     bath_bench, wash_basin, cubbies
  the forge        forge_hearth (16x32, its hood rising into the wall row above, embers f0 f1 f2),
                   bellows (24x16), quench_tub, weapon_rack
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
    g = grid(16, 16)
    box(g, 0, 15, 6, 3, 3, top='5', front='4', side='3', lip='W')
    for x0 in (1, 11):                                                # two stone legs
        rect(g, x0, 12, x0 + 3, 15, '3')
        rect(g, x0, 12, x0, 15, '4')
        rect(g, x0 + 3, 12, x0 + 3, 15, '2')
    rows_at(g, 9, 4, ['CCC', 'ccc'])                                  # a folded towel on it
    return ink(g)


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
    """The forge's hearth on its floor tile, its hood rising into the wall row above. 16x32."""
    g = grid(16, 32)
    for y in range(0, 17):                                            # the hood, narrowing up into the wall
        half = 5 + y * 3 // 16
        for x in range(8 - half, 8 + half):
            c = '2' if x < 6 else '1' if x < 11 else 'm'
            if (x + y // 3) % 5 == 0:
                c = '1'
            put(g, x, y, c)
        if y > 12:
            put(g, 8 - half, y, '3')
    for y in range(17, 32):                                           # the brick hearth
        for x in range(1, 15):
            course = (y - 17) // 3
            c = 'N' if (x + course * 2) % 6 else 'M'
            if (y - 17) % 3 == 2:
                c = 'M'
            if x >= 13:
                c = 'M'
            put(g, x, y, c)
    for x in range(1, 15):
        put(g, x, 17, 'q'); put(g, x, 18, 'N')                        # the hearth's lip
    for y in range(20, 27):                                           # the fire bed: coals, alive
        for x in range(3, 13):
            heat = speck(x, y, f + 3)
            c = 'K'
            if y > 22:
                c = 'L' if heat > 0.8 else 'O' if heat > 0.45 else 'o' if heat > 0.15 else 'r'
            elif y > 20 and heat > 0.6 - f * 0.1:
                c = 'o' if heat < 0.85 else 'O'
            put(g, x, y, c)
    rows_at(g, 6, 22 - (f % 2), ['.4', '4.'])                         # tongs in the fire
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
            c = 'z' if speck(x // 2, (y + (x // 2) % 2) // 2, 12) > 0.78 else 'X'
            if s > 0.95:
                c = 'e' if c == 'X' else 'X'
            if s < 0.012:
                c = '1'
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
        (OUT, sprite_text('wash_basin', 16, 24, one(wash_basin()))),
        (OUT, sprite_text('cubbies', 16, 24, one(cubbies()))),
        (OUT, sprite_text('forge_hearth', 16, 32, [(f'f{f}', forge_hearth(f)) for f in range(3)])),
        (OUT, sprite_text('bellows', 24, 16, one(bellows()))),
        (OUT, sprite_text('quench_tub', 16, 16, one(quench_tub()))),
        (OUT, sprite_text('weapon_rack', 16, 24, one(weapon_rack()))),
        (OUT, sprite_text('wall_timber_in', 16, 16, wall_frames(timber_in))),
        (OUT, sprite_text('wall_ashlar', 16, 16, wall_frames(ashlar_wall))),
        (OUT, sprite_text('wall_rough', 16, 16, wall_frames(rough_wall))),
        (OUT, sprite_text('window_timber_in', 16, 16, one(window_timber_in()))),
        (OUT, sprite_text('window_ashlar', 16, 16, one(window_ashlar()))),
        (OUT, sprite_text('floor_tile', 32, 32, one(floor_tile()))),
        (OUT, sprite_text('floor_earth', 16, 16, one(floor_earth()))),
    ]
    return out
