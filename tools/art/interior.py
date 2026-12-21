"""Furniture for the interiors, drawn from code and hand rows: counter ends, shelves with goods,
a cupboard, a potted plant, a laid table, a desk, an anvil, a lectern, a zone carpet in nine
pieces, stairs up and down, an occupied bed, and the Warmwell's bath (six pieces with steam and
the VITA rune), a towel rack and the Lantern Stone in its niche.

Base palette, tinted outlines (m), as the rest of the interiors. Standard library only."""
from common import grid, sprite_text
from shapes import Canvas

TOWN = 'assets/sprites/tiles/town.sprite'
E = '................'

# ---------- counter ends: the counter's own rows with a capped side ----------
COUNTER = [
    E, E,
    "mmmmmmmmmmmmmmmm",
    "SSSSSSSSSSSSSSSS",
    "nnnnnnnnnnnnnnnn",
    "nnnSnnnnnnnnSnnn",
    "UUUUUUUUUUUUUUUU",
    "uuuuuuuuuuuuuuuu",
    "UnnnnnuUUnnnnnuU",
    "UnUUUUuUUnUUUUuU",
    "UnUUUUuUUnUUUUuU",
    "UnUUUUuUUnUUUUuU",
    "UuuuuuuUUuuuuuuU",
    "UUUUUUUUUUUUUUUU",
    "uuuuuuuuuuuuuuuu",
    "mmmmmmmmmmmmmmmm",
]


def counter_end(side):
    rows = [list(r) for r in COUNTER]
    x, inner = (0, 1) if side == 'l' else (15, 14)
    for y in range(2, 16):
        rows[y][x] = 'm'
    rows[2][x] = '.'
    for y in range(3, 15):
        rows[y][inner] = 'S' if side == 'l' and y < 6 else ('u' if side == 'r' else rows[y][inner])
    return [''.join(r) for r in rows]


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

CUPBOARD = [
    ".mmmmmmmmmmmmmm.",
    "mnnnnnnnnnnnnnnm",
    "mnSSSSSSSSSSSSUm",
    "mUuuuuuuuuuuuuUm",
    "mUu5W5u5W5u5W5Um",
    "mUuW4WuW4WuW4WUm",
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

TABLE = [
    E, E, E, E,
    ".mmmmmmmmmmmmmm.",
    "mSnnnnnnnnnnnnUm",
    "mnnnnnnnnnnnnnUm",
    "mnnnSnnnnnnnnnUm",
    "mnnnnnnnnnnnnnum",
    "mUUUUUUUUUUUUUum",
    "muuuuuuuuuuuuuum",
    "mUummmmmmmmmmUum",
    "mUum........mUum",
    "mUum........mUum",
    "mUum........muum",
    "muum........muum",
]


def on_table(rows, things):
    t = [list(r) for r in TABLE]
    for x, y, r in things:
        for j, row in enumerate(r):
            for i, c in enumerate(row):
                if c != '.':
                    t[y + j][x + i] = c
    return [''.join(r) for r in t]


TABLE_SET = on_table(TABLE, [
    (2, 4, ['.mmm.', 'm5W5m', 'mWqWm', '.mmm.']),           # a plate with a slice of something
    (8, 3, ['mmmm', 'mWWm', 'mnnmm', 'mnnmm', 'mmmm.']),     # a mug with a head of foam
    (11, 5, ['YYy', 'yYy']),                                # a heel of bread
])
DESK = on_table(TABLE, [
    (1, 5, ['mmmmmmm', 'mWWmWWm', 'mW5m5Wm', 'mmmmmmm']),   # an open book
    (9, 1, ['.O.', '.L.', 'mWm', 'mWm', 'm4m']),            # a candle
    (11, 5, ['ZZX', 'XZz']),                                # a rolled map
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
    """A stairwell in the floor: a rail round three sides on oak posts, the steps going down into
    the dark, each lit at its nose."""
    g = grid(16, 16)
    for y in range(16):
        for x in range(16):
            g[y][x] = 'K'
    shade = ['n', 'U', 'u', 'm']
    for k, top in enumerate(range(3, 15, 3)):             # four steps, darker as they go down
        for x in range(3 + k, 13 - k):                      # each step down a little narrower
            g[top][x] = 'q' if k == 0 else shade[k - 1]
            g[top + 1][x] = shade[k]
            g[top + 2][x] = 'm' if k < 2 else 'K'
    for y in range(16):                                   # side rails on posts
        g[y][0], g[y][1], g[y][2] = 'm', 'n', 'U'
        g[y][13], g[y][14], g[y][15] = 'u', 'U', 'm'
    for x in range(16):                                   # the rail across the top, a gap to go down
        g[0][x], g[1][x], g[2][x] = 'm', 'n', 'U'
    for y in (1, 8, 14):
        g[y][1] = 'q'
        g[y][14] = 'n'
    for x in range(4, 12):                                # the gap in the top rail where the flight starts
        g[0][x], g[1][x], g[2][x] = 'n', 'q', 'n'
    for x in range(16):
        g[15][x] = 'm'
    return g



BED = [
    "..mm........mm..",
    ".mSnmmmmmmmmSnm.",
    ".mnUnnnnnnnnnUm.",
    ".mnUUUUUUUUUUum.",
    ".mnuuuuuuuuuuum.",
    ".mn5WWWWWWW54um.",
    ".mn4555555544um.",
    ".mnWWWWWWWWW5um.",
    ".mnRooRRooRRRum.",
    ".mnRooRRooRRrum.",
    ".mnRRooRRooRrum.",
    ".mnRRooRRooRrum.",
    ".mnrrrrrrrrrrum.",
    ".mnnnnnnnnnnnUm.",
    ".mUUUUUUUUUUUum.",
    "..mmmmmmmmmmmm..",
]


def bed_asleep(breath):
    """Someone asleep: a head of hair on the pillow and the quilt over a curled shape."""
    b = [list(r) for r in BED]
    for x, y, r in ((5, 4, ['.mmmm.', 'mUUUUm', 'mUkkUm', '.mmmm.']),):
        for j, row in enumerate(r):
            for i, c in enumerate(row):
                if c != '.':
                    b[y + j][x + i] = c
    hump = ['..mmmmmmmm..', '.mRoRRoRRom.'] if breath else ['............', '..mmmmmmmm..']
    for j, row in enumerate(hump):
        for i, c in enumerate(row):
            if c != '.':
                b[7 + j][2 + i] = c
    if breath:
        b[1][14], b[0][14] = 'W', '.'
    return [''.join(r) for r in b]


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
        (TOWN, sprite_text('counter_l', 16, 16, [('base', counter_end('l'))],
                           'Interior furniture from tools/art/interior.py: counter ends, shelves with goods, a cupboard,\n'
                           'a plant, a laid table, a desk, an anvil, a lectern, stairs, a bed with a sleeper, the\n'
                           "Warmwell's bath, a towel rack, the Lantern Stone's niche, and the zone carpet.")),
        (TOWN, sprite_text('counter_r', 16, 16, [('base', counter_end('r'))])),
        (TOWN, sprite_text('shelf_bottles', 16, 16, [('base', SHELF_BOTTLES)])),
        (TOWN, sprite_text('shelf_tools', 16, 16, [('base', SHELF_TOOLS)])),
        (TOWN, sprite_text('cupboard', 16, 24, [('base', CUPBOARD)])),
        (TOWN, sprite_text('plant', 16, 24, [('base', PLANT)])),
        (TOWN, sprite_text('table_set', 16, 16, [('base', TABLE_SET)])),
        (TOWN, sprite_text('desk', 16, 16, [('base', DESK)])),
        (TOWN, sprite_text('anvil', 16, 16, [('base', ANVIL)])),
        (TOWN, sprite_text('lectern', 16, 16, [('base', LECTERN)])),
        (TOWN, sprite_text('stairs_wood_up', 16, 32, [('base', stairs_up())], 'Stairs up: on the floor row against the back wall, rising into it.')),
        (TOWN, sprite_text('stairs_wood_down', 16, 16, [('base', stairs_down())], 'A stairwell in the floor with a rail round it.')),
        (TOWN, sprite_text('bed_asleep', 16, 16, [('f0', bed_asleep(False)), ('f1', bed_asleep(True))])),
        (TOWN, sprite_text('towel_rack', 16, 16, [('base', TOWEL_RACK)])),
        (TOWN, sprite_text('niche_lantern', 16, 16, [('base', NICHE)])),
    ]
    for part in ('tl', 't', 'tr', 'bl', 'b', 'br'):
        h = 24 if part[0] == 't' else 16
        out.append((TOWN, sprite_text(f'bath_{part}', 16, h, [(f'f{f}', bath(part, f)) for f in range(3)])))
    for part, g in CARPET.items():
        out.append((TOWN, sprite_text(f'carpet_{part}', 16, 16, [('base', g)])))
    return out
