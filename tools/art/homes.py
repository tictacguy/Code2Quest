"""Pieces for the homes of Thornwick, at the scale of the people (docs/ART_GUIDE.md):

  cradle_wood                 a cradle on rockers with split logs stacked in it.
  table_great_{n,m,s}         one very long table a cell wide: `n` and `s` its ends, `m` as many
                              times as needed between them. One plate, by the only chair.
  bed_double_{nw,ne,sw,se}    a double bed of four cells, the bed of topdown.py made wide.
  bed_double_worn_{nw,sw}     its west half, sunk on that side: use them with the plain ne and se.
  wall_saw                    a saw with a handle at each end, hung on two pegs.
  blackboard                  a school slate in an oak frame, chalk on its ledge.
  wall_portrait               a man standing far over on the left, the rest of the canvas empty.
  oars_{l,r}                  four oars on a rail against the back wall, 16x40 each.
  table_cups_{l,r}            a low table two cells long, a used mug by each chair, 16x24 each.

The three wall pieces are 16x24 overlays on the low row, like wall_painting in rooms.py.
Standard library only."""
import cottage
import topdown
from common import grid, sprite_text
from furnish import cells, on_wall
from rooms import box, ink, put, rect, rows_at
from saltmere import wardrobe

OUT = 'assets/sprites/tiles/homes.sprite'
LOG = ['.nn.', 'nSSU', 'uUUu']


def cradle_wood():
    g = grid(16, 16)
    for x, y in ((6, 1), (4, 4), (8, 4)):                            # split logs, their cut ends to us
        rows_at(g, x, y, LOG)
    rect(g, 1, 2, 2, 11, 'n'); rect(g, 2, 3, 2, 11, 'U')            # the head, taller
    rect(g, 13, 5, 14, 11, 'n'); rect(g, 14, 6, 14, 11, 'U')        # the foot
    rect(g, 3, 7, 12, 7, 'S')                                       # the rail
    for x in range(3, 13):                                          # slats
        rect(g, x, 8, x, 10, 'n' if x % 2 else 'u')
    rect(g, 3, 11, 12, 11, 'U')
    rows_at(g, 0, 12, ['U..U........U..U', 'UU.U........U.UU', '.UUUUUUUUUUUUUU.'])   # the rockers
    return ink(g)


def table_great():
    """16x64: four cells, the two in the middle alike."""
    g = grid(16, 64)
    box(g, 1, 14, 2, 55, 3)
    rect(g, 1, 2, 12, 2, 'S'); rect(g, 1, 3, 1, 56, 'S')
    for x, y0, y1 in ((8, 3, 6), (11, 5, 15), (4, 12, 15), (9, 11, 15), (6, 49, 53), (11, 48, 51), (4, 48, 50)):
        rect(g, x, y0, x, y1, 'U')
    for cell in (16, 32):                                           # the middle cells repeat
        for x, y0, y1 in ((4, 0, 5), (9, 0, 3), (11, 0, 8), (6, 7, 14), (11, 12, 15), (4, 13, 15)):
            rect(g, x, cell + y0, x, cell + y1, 'U')
    rows_at(g, 3, 7, ['.WWW.', 'W555W', '.WWW.'])                   # the one plate, by the chair
    for x in (2, 12):
        put(g, x, 60, 'u'); put(g, x + 1, 60, 'u'); put(g, x, 61, 'u')
    return ink(g)


def bed_double(worn=False):
    """32x32 from the single bed: one headboard, two pillows, one quilt."""
    out = []
    pillow = ['m5WWWWWWWW5m', 'mWWWWWWWWW5m', 'mWWWWWWWWW5m', 'm5555555555m']
    for y, r in enumerate(topdown.rows('bed_long')):
        if 8 <= y <= 11:
            inner = pillow[y - 8] + '5555' + pillow[y - 8]
        elif 16 <= y <= 25:
            inner = (r[2:13] * 3)[:27] + r[13]
        else:
            inner = r[2:8] + r[8] * 16 + r[8:14]
        out.append(list(r[:2] + inner + r[14:]))
    if worn:                                                        # the west side sunk by one sleeper
        for y, row in enumerate(('.55555.', '5444445', '.55555.')):
            for x, c in enumerate(row):                             # the dent in the pillow
                if c != '.':
                    out[8 + y][4 + x] = c
        flat = [r[:] for r in out]
        for x in range(3, 15):                                      # sheet and quilt lie two pixels lower there
            for y in range(14, 26):
                out[y][x] = flat[y - 2][x]
            out[26][x], out[27][x] = flat[25][x], flat[26][x]       # and the hem one
        for y in range(18, 26):                                     # the step up to the flat side: shade, then light
            out[y][14], out[y][15] = 'r', 'N'
    return out


def wall_saw():
    g = grid(16, 24)
    for x in (4, 11):                                               # the pegs
        put(g, x, 7, 'n'); put(g, x, 8, 'u')
    for x in range(2, 14):                                          # the blade, long and thin
        low = 11 if 4 <= x <= 11 else 10
        rect(g, x, 9, x, low, '4'); put(g, x, 9, '5')
        put(g, x, low + 1, '3' if x % 2 else '.')                   # its teeth
    for x in (1, 14):                                               # an upright handle at each end
        rect(g, x, 5, x, 12, 'n'); rect(g, x, 11, x, 12, 'U'); put(g, x, 5, 'S')
    g = ink(g)
    for x in range(4, 12, 2):                                       # the gaps between the teeth stay dark
        put(g, x, 12, 'm')
    return g


def blackboard():
    g = grid(16, 24)
    rect(g, 1, 3, 14, 15, 'U'); rect(g, 1, 3, 14, 3, 'n'); rect(g, 1, 3, 1, 15, 'n')
    rect(g, 2, 4, 13, 14, 'g')
    rows_at(g, 2, 5, ['WWW.....WWW',                                # a sum, waiting for its answer
                      '..W..4....W',
                      'WWW.444.WWW',
                      'W....4..W..',
                      'WWW.....WWW'])
    rows_at(g, 3, 11, ['444', '...', '444'])
    rect(g, 8, 12, 12, 12, 'i')                                     # a smear where it was wiped
    rect(g, 1, 16, 14, 16, 'n'); rect(g, 1, 17, 14, 17, 'u')        # the ledge
    put(g, 10, 15, 'W'); put(g, 11, 15, 'W')                        # a stub of chalk
    return ink(g)


def oars():
    """Four oars in a row against the back wall, 32x40, blades up on a rail: all alike, the paint
    gone from the same edge of each blade and the same stretch of each shaft worn pale."""
    g = grid(32, 40)
    rect(g, 1, 19, 30, 19, 'n'); rect(g, 1, 20, 30, 20, 'U')        # the rail
    for x in range(1, 32, 8):
        rows_at(g, x, 2, ['.cB.', 'ccBB', 'ccBB', 'ccBB', 'ccBB', 'ccBn', 'ccnn', 'ccnn', 'WWWx', 'nnUU', '.nU.'])
        rect(g, x + 1, 13, x + 1, 30, 'n'); rect(g, x + 2, 13, x + 2, 30, 'U')
        rect(g, x + 1, 24, x + 1, 27, 'w'); rect(g, x + 2, 24, x + 2, 27, 'S')
    g = ink(g)
    for y in range(3, 24):                                          # their shadow on the wall
        for x in range(31, 0, -1):
            if g[y][x] == '.' and g[y - 1][x - 1] not in '.x2':
                g[y][x] = 'x' if y < 21 else '2'
    return g


def table_cups():
    """A low table two cells long, 32x24, two mugs on it, both used: one by each chair, unlike and
    not in line."""
    g = grid(32, 24)
    box(g, 1, 30, 7, 11, 3)
    for x, y in ((14, 9), (13, 15), (2, 8), (25, 15), (14, 12)):
        rect(g, x, y, x + 3, y, 'U')
    mug = ['.mmmmm...', 'mLLLLLm..', 'mLuuuLmm.', 'mLLLLLddm', 'mLLLLdmdm', 'mLLLLdmdm', 'mLLLLddm.', '.mdddm...']
    for x, y, lit, dark in ((4, 9, 'c', 'B'), (19, 7, 'W', '4')):
        rows_at(g, x, y, [r.replace('L', lit).replace('l', lit).replace('d', dark) for r in mug])
    for x in (2, 28):
        rect(g, x, 21, x + 1, 21, 'u')
    return ink(g)


def wardrobe_wall():
    """The oak wardrobe of saltmere.py standing against the back wall, 16x40."""
    g = grid(16, 40)
    for y, r in enumerate(wardrobe()):
        g[y] = list(r)
    return on_wall(g)


def wall_portrait():
    g = grid(16, 24)
    rect(g, 1, 2, 14, 16, 'y'); rect(g, 1, 2, 14, 2, 'Y'); rect(g, 1, 2, 1, 16, 'Y')
    for x, y in ((1, 2), (14, 2), (1, 16), (14, 16)):
        put(g, x, y, 'L')
    rect(g, 2, 3, 13, 15, 'x'); rect(g, 3, 4, 13, 14, 'w')          # bare canvas, its edge in shade
    rect(g, 2, 14, 13, 15, 'x')
    rows_at(g, 2, 5, ['.44.', '4SS4', '4SS.', '.44.', 'GGGh', 'GGGh', 'GGG.', 'GGG.', 'gGg.', 'g.g.'])
    rect(g, 1, 17, 14, 17, 'u')
    return ink(g)


def sprites():
    out = []

    def one(name, rows, what):
        out.append((OUT, sprite_text(name, len(rows[0]), len(rows), [('base', rows)], what)))
    one('cradle_wood', cradle_wood(), 'A cradle on rockers, full of split logs.')
    t = table_great()
    for name, y in (('n', 0), ('m', 16), ('s', 48)):
        one(f'table_great_{name}', t[y:y + 16], {'n': 'The north end of a very long table, one plate on it.',
                                                 'm': 'Its middle: repeat it for the length.',
                                                 's': 'Its south end.'}[name])
    for name, rows in cells(bed_double(), [['bed_double_nw', 'bed_double_ne'], ['bed_double_sw', 'bed_double_se']]):
        one(name, rows, 'A double bed, four cells: ' + name[-2:] + '.')
    w = bed_double(True)
    one('bed_double_worn_nw', [r[:16] for r in w[:16]], 'The west half of the double bed, sunk by one sleeper: nw.')
    one('bed_double_worn_sw', [r[:16] for r in w[16:]], 'The west half of the double bed, sunk by one sleeper: sw.')
    o = oars()
    for side, x in (('l', 0), ('r', 16)):
        one('oars_' + side, [r[x:x + 16] for r in o], 'Four oars on a rail, worn alike: the '
            + {'l': 'west', 'r': 'east'}[side] + ' half.')
    c = table_cups()
    for side, x in (('l', 0), ('r', 16)):
        one('table_cups_' + side, [r[x:x + 16] for r in c], 'A low table with two mugs, both used: the '
            + {'l': 'west', 'r': 'east'}[side] + ' half.')
    one('wardrobe_wall', wardrobe_wall(), 'The oak wardrobe, against the back wall.')
    one('wall_saw', wall_saw(), 'A saw for two, a handle at each end, on two pegs.')
    one('blackboard', blackboard(), 'A blackboard in an oak frame, chalk on its ledge.')
    one('wall_portrait', wall_portrait(), 'A portrait: a man far over on the left, the rest of the canvas empty.')
    return out + cottage.sprites()
