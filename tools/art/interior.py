"""Furniture for the interiors, drawn from code and hand rows: counter ends, shelves with goods,
a cupboard, a potted plant, a laid table, a desk, an anvil, a lectern, a zone carpet in nine
pieces, stairs up and down, an occupied bed, and the Warmwell's bath (six pieces with steam and
the VITA rune), a towel rack and the Lantern Stone in its niche.

Base palette, tinted outlines (m), as the rest of the interiors. Standard library only."""
from common import grid, sprite_text
from shapes import Canvas
import topdown

TOWN = 'assets/sprites/tiles/town.sprite'
E = '................'

# ---------- counter ends: the counter's own rows with a capped side ----------
COUNTER = topdown.rows('counter')                              # the bar, seen from above at three quarters


def counter_end(side):
    """The bar's end (side l or r): its deep top and short panelled front close off (tools/art/topdown.py)."""
    return topdown.rows('counter_' + side)


# ---------- shelves ----------
def shelf(top, bottom):
    """A two-shelf wall unit; top and bottom are three rows of 14 keys each."""
    frame = ["mmmmmmmmmmmmmmmm", "nnnnnnnnnnnnnnnn", "UuuuuuuuuuuuuuuU"]
    mid = ["UUUUUUUUUUUUUUUU", "nnnnnnnnnnnnnnnn", "UuuuuuuuuuuuuuuU"]
    end = ["UUUUUUUUUUUUUUUU", "nnnnnnnnnnnnnnnn", "UuuuuuuuuuuuuuuU", "mmmmmmmmmmmmmmmm"]
    return frame + ['U' + r + 'U' for r in top] + mid + ['U' + r + 'U' for r in bottom] + end


SHELF_BOTTLES = shelf(
    ["uGuuuRuuuhuuBu", "mGmumRmumhmmBm", "GhGmRoRmhHhmBc"],
    ["uWWuuWWuuuWWuu", "unnmunnmuunnmu", "uUUuuUUuuuUUuu"])
SHELF_TOOLS = shelf(
    ["u44uu3u3uu45uu", "uunuuu3uuunuuu", "uunuu3u3uunuuu"],
    ["u4u4u3u3u5u5uu", "u4u4u3u3u5u5uu", "uu44uu33uu55uu"])

CUPBOARD = [                                                     # its top seen from above, then its front
    ".mmmmmmmmmmmmmm.",
    "mSSSSSSSSSSSSSSm",
    "mnnnnnnnnnnnnnUm",
    "mnnnnnnnnnnnnnUm",
    "mUUUUUUUUUUUUUum",
    "mUuuuuuuuuuuuuUm",
    "mUu5W5u5W5u5W5Um",
    "mUu5W5u5W5u5W5Um",
    "mnnnnnnnnnnnnnUm",
    "mUuuuuuuuuuuuuUm",
    "mUuWWuuWWuuNNuUm",
    "mUuWWuuWWuNqqNUm",
    "mUu55uu55uMNNMUm",
    "mnnnnnnnnnnnnnUm",
    "mUnnnnnmmnnnnnUm",
    "mUnUUUUmmUUUUnUm",
    "mUnUUYUmmUYUUnUm",
    "mUnUUUUmmUUUUnUm",
    "mUnUUUUmmUUUUnUm",
    "mUuuuuummuuuuuUm",
    "mUUUUUUUUUUUUUum",
    "muuuuuuuuuuuuuum",
    "mUum........mUum",
    ".mm..........mm.",
]

PLANT = [
    "......m..m......",
    ".....mjmmIm.....",
    "..m.mIjmIjm.m...",
    ".mJmmjIjjImmIm..",
    ".mIJmIjIjImIjm..",
    "..mIJmjIjmJjm.m.",
    ".m.mIjmIjIjImmJm",
    "mJmmmIjIjjIjmJIm",
    "mIJJmIjIIjImIjm.",
    ".mmIJmjIjIjJIm..",
    "...mmIjIjIjmm...",
    "..mJmmIjjImmJm..",
    "..mIJJmIImJJIm..",
    "...mmmmIImmmm...",
    "....mmmmmmmm....",
    "....mqNNNNMm....",
    "....mNqNNNMm....",
    "....mNNNNNMm....",
    "....mNNNNNMm....",
    ".....mNNNMm.....",
    ".....mNNNMm.....",
    ".....mMMMMm.....",
    "......mmmm......",
    E,
]

TABLE = [                                                        # seen from above: a deep top, short legs
    E, E,
    ".mmmmmmmmmmmmmm.",
    "mSSSSSSSSSSSSSUm",
    "mnnnnnnnnnnnnnUm",
    "mnnnnnnnnnnnnnUm",
    "mnnnnnnnnnnnnnUm",
    "mnnnnnnnnnnnnnUm",
    "mnnnnnnnnnnnnnUm",
    "mnnnnnnnnnnnnnum",
    "mUUUUUUUUUUUUUum",
    "muuuuuuuuuuuuuum",
    "mUummmmmmmmmmUum",
    "mUum........mUum",
    "mUum........muum",
    ".mm..........mm.",
]


def on_table(rows, things):
    t = [list(r) for r in TABLE]
    for x, y, r in things:
        for j, row in enumerate(r):
            for i, c in enumerate(row):
                if c != '.':
                    t[y + j][x + i] = c
    return [''.join(r) for r in t]


TABLE_SET = on_table(TABLE, [                                    # its things seen from above, no ink round them
    (2, 4, ['.WWW.', 'W555W', '.WWW.']),                    # a plate
    (7, 6, ['ZU', 'UZ']),                                   # a heel of bread beside it
    (10, 4, ['.UU.', 'UYYU', '.UUu']),                      # a mug of ale
])
DESK = on_table(TABLE, [
    (1, 5, ['WWWmWWW', 'W5W4W5W', 'WWWmWWW']),              # an open book
    (10, 1, ['.O.', '.L.', '.W.', 'W4W']),                  # a candle standing in its dish
    (10, 7, ['ZZX', 'XZz']),                                # a rolled map
])

ANVIL = [
    E, E, E, E, E,
    "..mmmmmmmmmmm...",
    ".m5555555555mm..",
    "mm44444444443m..",
    ".mmm4333332mm...",
    "...m433332m.....",
    "...m322222m.....",
    "..mUnnnnnnUm....",
    "..mUnUUUUnum....",
    "..mUUUUUUUum....",
    "..muUUUUUuum....",
    "..mmmmmmmmmm....",
]

LECTERN = [
    E, E,
    "..mmmmmmmmmmmm..",
    ".mWWWWWmWWWWWWm.",
    ".mW555WmW555W5m.",
    ".mWWWWWmWWWWWWm.",
    "..mmmmmmmmmmmm..",
    "..mnnnnnnnnnnm..",
    "...mUUUUUUUum...",
    ".....mnUUum.....",
    ".....mnUUum.....",
    ".....mnUUum.....",
    ".....mnUUum.....",
    "...mmnnUUuumm...",
    "..mnnnnUUuuuum..",
    "..mmmmmmmmmmmm..",
]

def stairs_up():
    """16x32 on the floor row against the back wall, rising into the wall row: a flight of oak
    steps going up through an opening, each tread lit at its nose with the riser below in
    shade, narrowing as they climb, a hand rail on the right, warm light from the floor above."""
    g = grid(16, 32)
    for y in range(32):                                   # the opening: dark at the top, the wall's edge
        for x in range(16):
            g[y][x] = 'm' if x in (0, 15) else 'K'
    step = 0
    for top in range(28, 0, -4):                          # one step every 4 rows, from the floor up
        inset = (28 - top) // 8                            # narrower as they climb
        x0, x1 = 1 + inset, 12 - inset
        for x in range(x0, x1 + 1):
            g[top][x] = 'q' if x < x0 + 3 else 'n'         # the nose, lit
            g[top + 1][x] = 'n'
            g[top + 2][x] = 'U'                            # the riser, in shade
            g[top + 3][x] = 'u' if (x + top) % 2 else 'U'
        g[top + 1][x0] = g[top + 2][x0] = 'U'
        step += 1
    for y in range(0, 32):                                # the hand rail and its balusters, on the right
        g[y][13] = 'm'
        g[y][14] = 'n' if y % 6 else 'q'
        if y % 6 == 0:
            g[y][13] = 'U'
    for y in range(0, 9):                                 # light from the floor above, falling down the flight
        for x in range(2, 12):
            if (x + y) % 2 == 0 or y < 3:
                g[y][x] = 'L' if y < 2 else 'Y' if y < 5 else ('y' if g[y][x] == 'K' else g[y][x])
    for x in range(16):
        g[31][x] = 'm'
    return g


def stairs_down():
    """A stairwell in the floor: four steps going down, each narrower and darker than the one
    above, the last lost in the dark, between two rails on oak posts."""
    g = grid(16, 16)
    for y in range(16):
        for x in range(16):
            g[y][x] = '1' if y < 13 else 'K'               # the well's side walls, then the dark
    steps = [('E', 'Z', 'z'), ('Z', 'X', 'U'), ('X', 'z', 'u'), ('z', 'U', 'K')]
    for k, (nose, tread, riser) in enumerate(steps):
        top = 1 + 3 * k
        for x in range(2 + k, 14 - k):
            g[top][x], g[top + 1][x], g[top + 2][x] = nose, tread, riser
        g[top + 1][2 + k] = g[top + 2][2 + k] = 'm'           # a dark edge where the step meets the wall
        g[top + 1][13 - k] = g[top + 2][13 - k] = 'm'
    for y in range(16):                                   # the rails, lit on the left
        g[y][0], g[y][1] = 'm', 'n'
        g[y][14], g[y][15] = 'U', 'm'
    for y in (0, 7, 14):                                  # posts
        g[y][1], g[y][14] = 'q', 'n'
    for x in range(2, 14):
        g[0][x] = 'm'                                     # the floor's edge, where the flight starts
    for x in range(16):
        g[15][x] = 'm'
    return g



BED_LONG = topdown.rows('bed_long')                            # 1x2: bed_head is its north cell, bed the south one


def bed_asleep_head():
    """The bed's north cell with someone asleep on the pillow, for a bed with no person standing
    on it: the head and the sheet of the sleep frame in tools/art/people.py, without the z and
    without the blush, a key only people use."""
    import people
    g = [list(r) for r in BED_LONG[:16]]
    frame = people.sleep(people.compose(people.CAST['villager_m'], 'down', 0), z=False)
    for y in range(16):
        for x in range(16):
            c = frame[6 + y][2 + x]
            if c != '.':
                g[y][x] = 's' if c == '6' else c                     # blush is for people only
    return [''.join(r) for r in g]


def bed_asleep(breath):
    """The bed's south cell over a sleeper: the quilt rounds over the body, its east side in
    shade down to the feet, the shoulders lit; breathing in, the shoulders rise a pixel wider."""
    g = [list(r) for r in BED_LONG[16:]]
    w = 1 if breath else 0
    for y in range(0, 10):                                      # the shade along the body's east side
        x = 11 if y < 4 else 10
        g[y][x + (w if y < 2 else 0)] = 'r'
    for y in range(0, 2 + w):                                   # the shoulders, lit
        for x in range(4 - w, 7):
            g[y][x] = 'o' if (x + y) % 2 == 0 else 'R'
    g[10][7], g[10][8], g[10][9] = 'r', 'r', 'r'                # the feet
    return [''.join(r) for r in g]


TOWEL_RACK = [
    E, E,
    "..mm........mm..",
    "..mnmmmmmmmmnm..",
    "..mnWWWWcWWWnm..",
    "..mnW5WWcW5Wnm..",
    "..mnWWWWcWWWnm..",
    "..mnmmmmmmmmnm..",
    "..mnqqqqNqqqnm..",
    "..mnqNqqNqNqnm..",
    "..mnqqqqNqqqnm..",
    "..mnmmmmmmmmnm..",
    "..mnm......mnm..",
    "..mnm......mnm..",
    ".mUnUm....mUnUm.",
    ".mmmmm....mmmmm.",
]

NICHE = [
    "....mmmmmmmm....",
    "...m11111111m...",
    "..m1111111111m..",
    "..m1111DD1111m..",
    "..m111DTTD111m..",
    "..m11DTDDTD11m..",
    "..m11DTDDTD11m..",
    "..m111DTTD111m..",
    "..m1111DD1111m..",
    "..m4444444444m..",
    "..m5555555555m..",
    "..mmmmmmmmmmmm..",
    E, E, E, E,
]


# ---------- the zone carpet, nine pieces ----------
def carpet(part):
    """part in nw n ne w c e sw s se. A clay field with a small lozenge in each tile and a
    border of M q M on the outer edges."""
    g = [['N'] * 16 for _ in range(16)]
    for (x, y) in ((7, 6), (6, 7), (8, 7), (7, 8)):
        g[y][x] = 'M'
    g[7][7] = 'q'
    band = ['M', 'q', 'M']
    for i, key in enumerate(band):
        for k in range(16):
            if 'n' in part:
                g[i][k] = key
            if 's' in part:
                g[15 - i][k] = key
            if 'w' in part[-1:] or part == 'w':
                g[k][i] = key
            if part.endswith('e'):
                g[k][15 - i] = key
    # corners: the bands cross cleanly
    if len(part) == 2:
        for i in range(3):
            for j in range(3):
                yy = i if part[0] == 'n' else 15 - i
                xx = j if part[1] == 'w' else 15 - j
                g[yy][xx] = band[min(i, j)]
    return [''.join(r) for r in g]


CARPET = {p: carpet(p) for p in ('nw', 'n', 'ne', 'w', 'c', 'e', 'sw', 's', 'se')}


# ---------- the Warmwell's bath: a stone rim round hot water, the VITA rune in its floor ----------
RIM = ['3', '4', '5']
WATER = ['A', 'd', 'D']          # deep, ripple, glint
VITA = ['..m..',  # a seed splitting open, the sprout between the halves
        '.mDm.',
        'mD.Dm',
        'mD.Dm',
        '.mmm.']


def bath(part, f):
    """part in tl t tr bl b br; f the frame (0, 1, 2): the water shimmers and steam rises.
    The top pieces are 16x24 so the steam can rise above the rim."""
    top = part[0] == 't'
    h = 24 if top else 16
    c = Canvas(16, h)
    oy = h - 16
    for y in range(16):
        for x in range(16):
            edge = (y < 3 and top) or (y > 12 and not top) or (x < 3 and part[-1] == 'l') or \
                   (x > 12 and part[-1] == 'r')
            if edge:
                inner = (y == 2 and top) or (y == 13 and not top) or (x == 2 and part[-1] == 'l') or \
                        (x == 13 and part[-1] == 'r')
                lit = (y == 0 and top) or (x == 0 and part[-1] == 'l')
                c.put(x, y + oy, '2' if inner else '5' if lit else '4')
            else:
                c.put(x, y + oy, WATER[2] if (x * 5 + y * 9 + f * 3) % 29 == 0 else
                      WATER[1] if (x * 7 + y * 3 + f * 5) % 9 == 0 else WATER[0])
    if top:
        c.line(0, oy, 15, oy, 'm')
    else:
        c.line(0, 15, 15, 15, 'm')
    if part[-1] == 'l':
        c.line(0, oy, 0, oy + 15, 'm')
    if part[-1] == 'r':
        c.line(15, oy, 15, oy + 15, 'm')
    if part == 'b':
        for j, row in enumerate(VITA):
            for i, ch in enumerate(row):
                if ch != '.':
                    c.put(5 + i, 4 + j, 'a' if ch == 'm' else 'D')
    if top:
        # wisps of steam, rising and drifting a pixel each frame
        for k, x0 in enumerate((3, 8, 12)):
            for j in range(5):
                y = oy + 2 - j * 2 - f
                x = x0 + ((j + k + f) % 3) - 1
                if 0 <= y < h:
                    c.put(x, y, 'W' if j < 2 else '5')
    return [''.join(r) for r in c.g]


def sprites():
    out = [
        (TOWN, sprite_text('counter_l', 16, 24, [('base', counter_end('l'))],
                           'Interior furniture from tools/art/interior.py: counter ends, shelves with goods, a cupboard,\n'
                           'a plant, a laid table, a desk, an anvil, a lectern, stairs, a bed with a sleeper, the\n'
                           "Warmwell's bath, a towel rack, the Lantern Stone's niche, and the zone carpet.")),
        (TOWN, sprite_text('counter_r', 16, 24, [('base', counter_end('r'))])),
        (TOWN, sprite_text('counter', 16, 24, [('base', COUNTER)],
                           'Interior furniture. counter, counter_l and counter_r join seamlessly in a row.')),
        (TOWN, sprite_text('bed_head', 16, 16, [('base', BED_LONG[:16])],
                           'The bed, two cells long: bed_head (headboard, pillow, the sheet turned down) on the north\n'
                           'cell, bed (the quilt and the footboard) on the south one. A sleeper lies on bed_head.')),
        (TOWN, sprite_text('bed', 16, 16, [('base', BED_LONG[16:])])),
        (TOWN, sprite_text('chair', 16, 16, [('base', topdown.rows('chair'))])),
        (TOWN, sprite_text('crate', 16, 16, [('base', topdown.rows('crate'))])),
        (TOWN, sprite_text('shelf_bottles', 16, 16, [('base', SHELF_BOTTLES)])),
        (TOWN, sprite_text('shelf_tools', 16, 16, [('base', SHELF_TOOLS)])),
        (TOWN, sprite_text('cupboard', 16, 24, [('base', CUPBOARD)])),
        (TOWN, sprite_text('plant', 16, 24, [('base', PLANT)])),
        (TOWN, sprite_text('table_set', 16, 16, [('base', TABLE_SET)])),
        (TOWN, sprite_text('desk', 16, 16, [('base', DESK)])),
        (TOWN, sprite_text('table', 16, 16, [('base', on_table(TABLE, []))])),
        (TOWN, sprite_text('barrel', 16, 16, [('base', topdown.rows('barrel'))])),
        (TOWN, sprite_text('anvil', 16, 16, [('base', ANVIL)])),
        (TOWN, sprite_text('lectern', 16, 16, [('base', LECTERN)])),
        (TOWN, sprite_text('stairs_wood_up', 16, 32, [('base', stairs_up())], 'Stairs up: on the floor row against the back wall, rising into it.')),
        (TOWN, sprite_text('stairs_wood_down', 16, 16, [('base', stairs_down())], 'A stairwell in the floor with a rail round it.')),
        (TOWN, sprite_text('bed_asleep_head', 16, 16, [('base', bed_asleep_head())])),
        (TOWN, sprite_text('bed_asleep', 16, 16, [('f0', bed_asleep(False)), ('f1', bed_asleep(True))])),
        (TOWN, sprite_text('towel_rack', 16, 16, [('base', TOWEL_RACK)])),
        (TOWN, sprite_text('niche_lantern', 16, 16, [('base', NICHE)])),
    ]
    for part in ('tl', 't', 'tr', 'bl', 'b', 'br'):
        h = 24 if part[0] == 't' else 16
        out.append((TOWN, sprite_text(f'bath_{part}', 16, h, [(f'f{f}', bath(part, f)) for f in range(3)])))
    for part, g in CARPET.items():
        out.append((TOWN, sprite_text(f'carpet_{part}', 16, 16, [('base', g)])))
    import furnish                                               # it draws with rooms.py, which imports this file
    for name, w, h, rows in furnish.pieces():                     # at the scale of the people
        out.append((TOWN, sprite_text(name, w, h, [('base', [''.join(r) for r in rows])])))
    return out
