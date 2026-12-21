"""Thornwick's buildings with a role, each drawn whole at the hero's scale and stood on its door
tile like any object, as the lighthouse and the boathouse are on Saltmere. A building's foot is
a block of cells across and a few rows back: the door tile is walkable, `block` goes on every
other cell of the foot, and anyone north of the door's row is behind the building.

  tavern     the Barley & Bell: two floors, the upper one timber-framed and jettied, a red tile
             roof with two chimneys and a dormer, a veranda across the front on oak posts with a
             table and benches under it, and the sign, a bell with a sheaf of barley.
  warmwell   the bathhouse over the hot spring: pale dressed stone, a copper roof gone green
             with a lantern on the ridge breathing steam, tall arched windows, a porch of four
             columns over the doors.
  forge      Brannock's forge: rough stone, a slate roof, a big chimney at the side, and an
             open front under a lean-to where the hearth glows, the anvil and the quench tub
             in front.
  shop       Pell's Provisions: plaster between timbers, a thatched roof, a striped awning over a
             wide window of goods, crates of produce and sacks by the door.
  elder      Elder Hal's house: stone below and plaster above, a slate roof, and a round study
             tower at the side with a pointed roof, a weathervane and a window full of books.
  farm       Dunstan's farmhouse: long and low, field stone, a deep thatch, a stable door,
             hay and a cart wheel by the wall.
  cottage_thatch, cottage_slate, cottage_tile
             the village's houses, five tiles across: plaster and timbers under thatch, field
             stone under slates with a bench by the door, plaster under red tiles with a woodshed.

Every building with windows has day frames f0.. and night frames n0..: by day the windows are
dark glass catching the sky, from dusk to dawn they are lit. Their tiles have `glow`, so after dark the
engine keeps lemon, gold and flame (L Y O) warm on them and nothing else: those keys are used
only for light. The forge's smoke and the Warmwell's steam rise in six frames that loop.

Light from the top left, outline in ink. Standard library only."""
import math

from common import bayer, grid, sprite_text

OUT = 'assets/sprites/tiles/buildings.sprite'


def speck(x, y, seed):
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff


def put(g, x, y, c):
    x, y = int(x), int(y)
    if 0 <= y < len(g) and 0 <= x < len(g[0]) and c and c != '.':
        g[y][x] = c


def rect(g, x0, y0, x1, y1, c):
    for y in range(int(y0), int(y1) + 1):
        for x in range(int(x0), int(x1) + 1):
            put(g, x, y, c(x, y) if callable(c) else c)


def ink(g, key='K'):
    """Outline: every empty pixel beside a drawn one."""
    h, w = len(g), len(g[0])
    out = [r[:] for r in g]
    for y in range(h):
        for x in range(w):
            if g[y][x] == '.' and any(0 <= x + dx < w and 0 <= y + dy < h and g[y + dy][x + dx] != '.'
                                      for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                out[y][x] = key
    return out


def lit(x, x0, x1):
    """1 at the left edge of a face, 0 at the right: the light comes from the left."""
    return 1 - (x - x0) / max(1, x1 - x0)


def pad_top(g, n):
    return [['.'] * len(g[0]) for _ in range(n)] + g


def glass(dx, dy, w, h, night):
    """A pane's colour at (dx, dy) inside a w x h opening. By day dark glass with the sky in
    its top left and a glint across it; at night warm light, brightest at the top left."""
    d = (dx + dy) / max(1, w + h)
    if night:
        if dy > h - 3:
            return 'O' if (dx + dy) % 2 else 'Y'
        return 'L' if d < 0.45 else 'Y'
    if 0.5 <= d < 0.5 + 1.5 / (w + h) or 0.62 <= d < 0.62 + 1 / (w + h):
        return 'l'
    return 'l' if d < 0.22 else 'm'


FRAMES = 6                         # frames of rising smoke or steam, looping


def plume(g, x, y, rise, phase, r0, r1, keys, lean=0.2, seed=0, n=5):
    """Smoke or steam leaving a mouth at (x, y) and rising `rise` pixels: n + 1 soft blobs
    spaced along the column, a light and a shaded side. phase (0 to 1) moves every blob up by
    one spacing, so frames at phase k / FRAMES loop. The blobs swell up to halfway, then shrink
    apart and pale, and the last stretch is a half-tone: it fades out rather than ending."""
    blobs = []
    for i in range(n + 1):
        s = (i + phase) / n
        if s > 1:
            continue
        r = (r0 + (r1 - r0) * min(1, s / 0.5)) * (1 - max(0, (s - 0.55) / 0.45)) ** 0.8
        if r > 0.8:                                               # swelling, then breaking up
            blobs.append((x + lean * s * rise + math.sin(s * 4.5 + seed) * (0.5 + 2.5 * s),
                          y - s * rise, r))
    mask = set()
    for (bx, by, r) in blobs:
        for py in range(int(by - r) - 1, int(by + r) + 2):
            if py > y:
                continue
            for px in range(int(bx - r) - 1, int(bx + r) + 2):
                e = math.hypot(px + 0.5 - bx, py + 0.5 - by) / r
                up = (y - py) / rise                              # 0 at the mouth, 1 at the top
                thin = up > 0.7 and (px + py) % 2                 # the last stretch at half density
                if e <= 1 and not thin and not (e > 0.75 and bayer(px, py) > 0.6):
                    mask.add((px, py))
    for (px, py) in mask:
        up = (y - py) / rise
        if (px + 1, py + 1) not in mask or (px + 2, py + 2) not in mask:
            c = keys[2] if up < 0.45 else keys[1]                 # the shaded side, paler higher up
        elif (px - 1, py - 1) not in mask or (px - 2, py - 1) not in mask:
            c = keys[0]
        else:
            c = keys[1] if up < 0.6 else keys[0]
        put(g, px, py, c)


# ---- walls ----------------------------------------------------------------------------------

def plaster(g, x0, y0, x1, y1, posts=(), rails=(), braces=()):
    """Lime plaster between oak timbers. posts are x of the uprights, rails y of the beams,
    braces (x_from, y_from, x_to, y_to) diagonal timbers."""
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            v = lit(x, x0, x1) * 0.5 + 0.5 - (0.25 if y < y0 + 3 else 0)
            c = 'w' if v > 0.55 else 'x'
            if speck(x, y, 3) > 0.985:
                c = 'x'
            g[y][x] = c
    for (xa, ya, xb, yb) in braces:
        n = max(abs(xb - xa), abs(yb - ya))
        for i in range(n + 1):
            x = round(xa + (xb - xa) * i / n)
            y = round(ya + (yb - ya) * i / n)
            for d in (0, 1):
                put(g, x + d, y, 'U' if d == 0 else 'u')
    for y in rails:
        for x in range(x0, x1 + 1):
            put(g, x, y, 'n' if lit(x, x0, x1) > 0.6 else 'U')
            put(g, x, y + 1, 'U' if lit(x, x0, x1) > 0.3 else 'u')
    for x in posts:
        for y in range(y0, y1 + 1):
            put(g, x, y, 'n' if lit(x, x0, x1) > 0.55 else 'U')
            put(g, x + 1, y, 'U')
            put(g, x + 2, y, 'u')


def stone(g, x0, y0, x1, y1, keys='12345', course=6, seed=1, rough=True):
    """Courses of stone, lit from the left: keys from dark to light, mortar the darkest."""
    for y in range(y0, y1 + 1):
        row = (y - y0) // course
        for x in range(x0, x1 + 1):
            off = int(speck(row, 0, seed) * 9) if rough else (row % 2) * 5
            w = 7 + int(speck((x + off) // 9, row, seed + 1) * 5) if rough else 10
            sx = (x + off) % w
            sy = (y - y0) % course
            v = lit(x, x0, x1) * 0.55 + speck((x + off) // w, row, seed + 2) * 0.35
            k = 3 if v > 0.62 else 2 if v > 0.35 else 1
            if sy == 0:
                k = k + 1                                         # a stone's lit top
            c = keys[min(k, 4)]
            if sy == course - 1 or sx == 0:
                c = keys[0]                                       # mortar
            g[y][x] = c


def footing(g, x0, x1, y0, y1, keys='12345'):
    stone(g, x0, y0, x1, y1, keys, course=4, seed=9)


# ---- roofs ----------------------------------------------------------------------------------

def roof(g, x0, x1, ytop, yeave, kind, hip=0, seed=1):
    """The front slope of a roof whose ridge runs across: a band from the ridge (ytop) to the
    eave (yeave). hip > 0 cuts the two ends in by that many pixels at the ridge. kind is
    'tile' (red clay), 'slate', 'thatch' or 'copper'."""
    h = yeave - ytop
    for y in range(ytop, yeave + 1):
        t = (y - ytop) / max(1, h)                                # 0 at the ridge, 1 at the eave
        inset = int(hip * (1 - t))
        for x in range(x0 + inset, x1 - inset + 1):
            u = lit(x, x0, x1)
            g[y][x] = roof_px(kind, x, y, ytop, t, u, seed)
        if kind == 'thatch':                                      # a thatch's rounded ends
            for x in (x0 + inset, x1 - inset):
                put(g, x, y, 'z')
    for x in range(x0, x1 + 1):                                   # the ridge
        if x0 + hip <= x <= x1 - hip:
            r = {'tile': 'M', 'slate': 'l', 'thatch': 'X', 'copper': 't'}[kind]
            put(g, x, ytop, r)
            put(g, x, ytop + 1, {'tile': 'q', 'slate': '4', 'thatch': 'Z', 'copper': 'T'}[kind]
                if lit(x, x0, x1) > 0.5 else r)


def roof_px(kind, x, y, ytop, t, u, seed):
    if kind == 'tile':                                            # rows of round clay tiles
        row = (y - ytop) // 5
        sx = (x + (row % 2) * 3) % 6
        sy = (y - ytop) % 5
        c = 'N'
        if sx == 0:
            c = 'M'
        elif sx == 1 and u > 0.3:
            c = 'q'
        if sy == 4:
            c = 'r' if u < 0.6 else 'M'                           # the shadow under a row
        if speck((x + (row % 2) * 3) // 6, row, seed) > 0.88 and c == 'N':
            c = 'M'
        if t > 0.92:
            c = 'r'
        return c
    if kind == 'slate':
        row = (y - ytop) // 4
        sx = (x + (row % 2) * 4) % 8
        c = 'V' if u > 0.55 else 'Q'
        if sx == 0 or (y - ytop) % 4 == 3:
            c = 'Q' if c == 'V' else 'm'
        if speck((x + (row % 2) * 4) // 8, row, seed) > 0.85:
            c = 'l'
        if t > 0.9:
            c = 'm'
        return c
    if kind == 'thatch':                                          # straw in courses, each lip rounded
        k = (y - ytop) % 8
        streak = speck(x, (y - ytop) // 8, seed)
        light = u * 0.45 + (1 - k / 7) * 0.55 + (streak - 0.5) * 0.35
        c = 'Z' if light > 0.62 else 'X' if light > 0.36 else 'z'
        if k == 7:
            c = 'u' if u < 0.5 or streak < 0.3 else 'z'          # the shadow under a course
        if t > 0.86:                                              # the thick cut eave
            c = 'z' if (x + (y - ytop)) % 3 else 'u'
            if t > 0.95:
                c = 'u'
        return c
    if kind == 'copper':                                          # standing seams, verdigris
        sx = x % 7                                                # dark sheets, the seams lit: rune
        c = 't'                                                   # (T) never darkens at night, so it
        if sx == 0:                                               # stays on the seams only
            c = 'T' if u > 0.35 else 'A'
        elif sx == 1 and u > 0.6:
            c = 'A'
        if speck(x, y // 3, seed) > 0.95:
            c = 'A'
        if t > 0.9:
            c = 'm'
        return c
    raise ValueError(kind)


def eave_shadow(g, x0, x1, y, rows=2):
    for x in range(x0, x1 + 1):
        for d in range(rows):
            c = g[y + d][x]
            if c != '.':
                g[y + d][x] = {'W': 'x', 'w': 'x', 'x': 'X', 'n': 'U', 'U': 'u', '5': '3', '4': '2',
                               '3': '2', '2': '1'}.get(c, c)


def chimney(g, x, ytop, ybot, w=8, keys='12345'):
    stone(g, x, ytop, x + w - 1, ybot, keys, course=4, seed=x)
    rect(g, x - 1, ytop, x + w, ytop + 1, lambda xx, yy: keys[3] if yy == ytop else keys[1])


# ---- openings -------------------------------------------------------------------------------

def window(g, x, y, w, h, night, shutters=None, box=False, panes=2):
    """A window in an oak frame: glass by day, warm light at night, panes, shutters in a colour
    key pair (light, dark) folded back either side, a flower box under it if box."""
    rect(g, x - 1, y - 1, x + w, y + h, 'u')
    for yy in range(y, y + h):
        for xx in range(x, x + w):
            g[yy][xx] = glass(xx - x, yy - y, w, h, night)
    for i in range(1, panes):
        for yy in range(y, y + h):
            put(g, x + i * w // panes, yy, 'U')
    for xx in range(x, x + w):
        put(g, xx, y + h // 2, 'U')
    rect(g, x - 2, y + h, x + w + 1, y + h, 'n')                  # the sill
    if shutters:
        a, b = shutters
        for side, sx in ((0, x - 5), (1, x + w + 1)):
            for yy in range(y - 1, y + h):
                for xx in range(sx, sx + 4):
                    c = a if side == 0 else b
                    if (yy - y) % 4 == 3:
                        c = b
                    put(g, xx, yy, c)
            for yy in range(y - 1, y + h):
                put(g, sx if side == 0 else sx + 3, yy, 'm')
    if box:
        rect(g, x - 2, y + h + 1, x + w + 1, y + h + 3, lambda xx, yy: 'U' if yy == y + h + 1 else 'u')
        for xx in range(x - 2, x + w + 2):
            if speck(xx, y, 11) > 0.35:
                put(g, xx, y + h, 'G' if speck(xx, y, 12) > 0.5 else 'h')
                if speck(xx, y, 13) > 0.7:
                    put(g, xx, y + h - 1, 'R' if speck(xx, y, 14) > 0.5 else 'W')


def door(g, cx, ybot, w=12, h=20, arch=True, leaf='U', dark='u', open_=False):
    """A plank door centred on cx, its foot on ybot, with a stone step."""
    x0, y0 = cx - w // 2, ybot - h + 1
    for y in range(y0 - 2, ybot + 1):
        for x in range(x0 - 2, x0 + w + 2):
            if arch and y < y0 + w // 2 and math.hypot(x + 0.5 - cx, y - (y0 + w // 2)) > w / 2 + 2:
                continue
            put(g, x, y, '3' if x < cx else '2')                  # the stone frame
    for y in range(y0, ybot + 1):
        for x in range(x0, x0 + w):
            if arch and y < y0 + w // 2 and math.hypot(x + 0.5 - cx, y - (y0 + w // 2)) > w / 2:
                continue
            if open_:
                c = 'K' if y > y0 + 2 else 'u'
            else:
                c = leaf if (x - x0) % 3 else dark
                if x == x0:
                    c = 'n'
                if y in (y0 + 5, ybot - 5) and x < x0 + w - 1:
                    c = 'm'                                       # iron straps
            g[y][x] = c
    if not open_:
        put(g, x0 + w - 3, y0 + h // 2 + 1, '4')                  # the ring
    rect(g, x0 - 3, ybot, x0 + w + 2, ybot, '4')                  # the step


def post(g, x, y0, y1, keys='nUu'):
    for y in range(y0, y1 + 1):
        put(g, x, y, keys[0]); put(g, x + 1, y, keys[1]); put(g, x + 2, y, keys[2])


def planks(g, x0, y0, x1, y1):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            c = 'n' if (y - y0) % 3 == 0 else 'U'
            if (x + ((y - y0) // 3) * 5) % 13 == 0:
                c = 'u'
            g[y][x] = c


def barrel(g, x, y):
    """A small barrel, its foot at y, 7 wide."""
    for yy in range(y - 8, y + 1):
        for xx in range(x, x + 7):
            c = 'n' if xx < x + 2 else 'U' if xx < x + 5 else 'u'
            if yy in (y - 7, y - 1):
                c = '3'
            g[yy][xx] = c
    for xx in range(x + 1, x + 6):
        put(g, xx, y - 8, 'u')


# ---- the tavern -----------------------------------------------------------------------------

TW, TH = 144, 176


def tavern(night=False):
    """The Barley & Bell, 144x176, stood on its door tile: nine tiles across, four rows back."""
    g = grid(TW, TH)
    cx = TW // 2
    # the roof, with a dormer in the middle and two chimneys
    chimney(g, 26, 6, 40)
    chimney(g, 108, 2, 40)
    roof(g, 6, 137, 22, 74, 'tile', hip=10)
    eave = 74
    # the upper floor, jettied out over the lower, timber-framed
    up0, up1 = 76, 112
    plaster(g, 10, up0, 133, up1, posts=(10, 40, 70, 100, 131), rails=(up0, up1 - 1),
            braces=((13, up1 - 2, 38, up0 + 2), (103, up0 + 2, 128, up1 - 2)))
    eave_shadow(g, 10, 133, up0, 3)
    for wx in (20, 52, 82, 112):
        window(g, wx, up0 + 10, 12, 14, night, panes=2, box=True)
    # the dormer, a little gable with a round window
    for y in range(36, eave - 4):
        half = min(16, (y - 36) * 0.9)
        for x in range(int(cx - half), int(cx + half) + 1):
            g[y][x] = 'w' if x < cx + 4 else 'x'
    for y in range(30, 56):                                      # its little roof, overhanging
        half = (y - 30) * 0.95 + 1
        for d in range(4):
            for x in (int(cx - half) - d, int(cx + half) + d):
                put(g, x, y, 'q' if d == 0 and x < cx else 'N' if d < 2 else 'M' if x < cx else 'r')
    for x in range(cx - 1, cx + 2):
        put(g, x, 29, 'M')
    for y in range(44, 58):
        for x in range(cx - 7, cx + 7):
            r = math.hypot(x + 0.5 - cx, y - 51)
            if r < 7:
                g[y][x] = 'u' if r > 5.5 else glass(int(x - cx + 7), int(y - 44), 14, 14, night)
    # the lower floor, stone, behind the veranda
    lo0, lo1 = 114, 160
    stone(g, 14, lo0, 129, lo1, seed=4)
    eave_shadow(g, 14, 129, lo0, 3)
    door(g, cx, lo1, w=16, h=24)
    for wx in (26, 98):
        window(g, wx, lo0 + 16, 18, 14, night, panes=3)
    # the veranda: a lean-to roof on oak posts, a deck of planks
    vr0, vr1 = 112, 124
    for y in range(vr0, vr1 + 1):
        for x in range(4, 140):
            t = (y - vr0) / (vr1 - vr0)
            g[y][x] = roof_px('tile', x, y, vr0, t, lit(x, 4, 140), 7)
    for x in range(4, 140):
        put(g, x, vr1 + 1, 'u'); put(g, x, vr1 + 2, 'U' if x % 6 else 'u')    # its beam
    for px in (6, 44, 96, 134):
        post(g, px, vr1 + 3, 166)
        rect(g, px - 1, 166, px + 3, 167, '3')
    planks(g, 4, 162, 139, 168)
    for x in range(4, 140):                                       # the deck's edge, a step down
        put(g, x, 169, 'u'); put(g, x, 170, '2')
    # a table with two benches under the veranda, a barrel by the post
    for (tx, ty) in ((14, 161), (108, 161)):
        rect(g, tx, ty - 9, tx + 20, ty - 7, lambda x, y: 'n' if y == ty - 9 else 'U' if y == ty - 8 else 'u')
        for lx in (tx + 2, tx + 17):
            rect(g, lx, ty - 6, lx + 1, ty, 'u')
        for mx in (tx + 4, tx + 13):                              # tankards
            rect(g, mx, ty - 13, mx + 2, ty - 10, lambda x, y: 'W' if y == ty - 13 else '4' if x < mx + 2 else '3')
            put(g, mx + 3, ty - 12, '3')
        rect(g, tx - 2, ty - 3, tx + 22, ty - 2, lambda x, y: 'n' if y == ty - 3 else 'u')   # the bench in front
    barrel(g, 50, 160)
    barrel(g, 86, 160)
    # the sign, a bell with a sheaf of barley, hung from a bracket on the jetty
    for x in range(126, 143):
        put(g, x, 86, 'm')
    for y in range(86, 92):
        put(g, 140, y, 'm')
    for y in range(92, 109):
        for x in range(131, 144):
            r = math.hypot((x - 137) / 6, (y - 99) / 7.5)
            if y < 106 and r < 1:
                g[y][x] = 'Z' if x < 136 else 'X' if x < 140 else 'y'      # the bell, brass
        put(g, 137, 107, 'y')
    for i, x in enumerate(range(131, 144)):
        put(g, x, 105, 'X' if i % 2 else 'y')                     # its lip
    for y in range(95, 106):
        put(g, 133 + (y % 2), y, 'E')                             # the barley over it
        put(g, 134, y - 1, 'e')
    # the footing along the front, under the deck
    footing(g, 2, 141, 171, TH - 1)
    return ink(g, 'K')


# ---- the Warmwell ---------------------------------------------------------------------------

WW, WH = 176, 144
STEAM = 40                         # rows of steam over the lantern; the sprite is WH + STEAM tall


def ashlar(g, x0, y0, x1, y1):
    """Pale dressed stone in even courses, warm, lit from the left."""
    for y in range(y0, y1 + 1):
        row = (y - y0) // 6
        for x in range(x0, x1 + 1):
            sx = (x + (row % 2) * 7) % 14
            v = lit(x, x0, x1)
            c = 'f' if v > 0.6 else 'E' if v > 0.25 else 'e'
            if (y - y0) % 6 == 0 and v > 0.3:
                c = 'f'
            if (y - y0) % 6 == 5 or sx == 0:
                c = 'e' if v > 0.4 else 'x'
            g[y][x] = c


def arch_window(g, x, y, w, h, night):
    """A tall window with a round head in a frame of dressed stone: glass by day, lit at night."""
    cx = x + w / 2
    for yy in range(y - 3, y + h + 2):
        for xx in range(x - 2, x + w + 2):
            top = y + w / 2
            if yy < top and math.hypot(xx + 0.5 - cx, yy - top) > w / 2 + 2:
                continue
            put(g, xx, yy, 'f' if xx < cx else 'e')
    for yy in range(y, y + h):
        for xx in range(x, x + w):
            top = y + w / 2
            if yy < top and math.hypot(xx + 0.5 - cx, yy - top) > w / 2:
                continue
            g[yy][xx] = glass(int((xx - x) * 1.5), yy - y, int(w * 1.5), h, night)
    for yy in range(y + 2, y + h):
        put(g, int(cx), yy, 'U')
    for xx in range(x, x + w):
        put(g, xx, y + h * 2 // 3, 'U')
    rect(g, x - 3, y + h, x + w + 2, y + h + 1, lambda xx, yy: 'f' if yy == y + h else 'e')


def warmwell(night=False, phase=0.0):
    """The Warmwell, 176x144, stood on its door tile: eleven tiles across, four rows back."""
    g = grid(WW, WH)
    cx = WW // 2
    # the lantern on the ridge, with its own little copper dome
    for y in range(8, 30):
        for x in range(cx - 12, cx + 12):
            g[y][x] = 'f' if x < cx - 4 else 'E' if x < cx + 6 else 'e'
    for lx in (cx - 9, cx - 3, cx + 3):                           # its louvres, steam showing
        rect(g, lx, 16, lx + 3, 27, lambda x, y: 'K' if y < 18 else 'w' if (x + y) % 3 else 'x')
    for y in range(0, 12):
        half = 14 * math.sqrt(max(0, 1 - ((11 - y) / 11) ** 2))
        for x in range(int(cx - half), int(cx + half) + 1):
            g[y][x] = 'T' if x < cx - half * 0.5 else 'A' if x < cx else 't'
    put(g, cx, 0, 'D')
    # the copper roof, hipped
    roof(g, 4, WW - 5, 26, 68, 'copper', hip=22)
    # the walls of dressed stone
    w0, w1 = 70, 134
    ashlar(g, 8, w0, WW - 9, w1)
    eave_shadow(g, 8, WW - 9, w0, 3)
    for x in range(4, WW - 4):                                    # a moulded cornice under the eave
        put(g, x, 69, 'f' if x < cx else 'E'); put(g, x, 70, 'e')
    for wx in (18, 42, 118, 142):
        arch_window(g, wx, 82, 14, 34, night)
    # the porch: a pediment on four columns, the doors under it
    p0 = 74
    for y in range(p0 - 18, p0 + 2):                              # the pediment
        half = (y - (p0 - 18)) * 1.75
        for x in range(int(cx - half), int(cx + half) + 1):
            if abs(x - cx) <= half - 3 and y < p0:
                g[y][x] = 'E' if x < cx else 'e'
            else:
                g[y][x] = 'f' if x < cx else 'e'
    for y in range(p0 - 8, p0 - 1):                               # the rune of warm water in it
        put(g, cx - 3 + (y % 3), y, 'T'); put(g, cx + 1 + ((y + 1) % 3), y, 'T')
    rect(g, cx - 34, p0, cx + 34, p0 + 3, lambda x, y: 'f' if y == p0 else 'E' if y < p0 + 3 else 'e')
    door(g, cx, w1 - 1, w=22, h=30, leaf='U', dark='u')
    for colx in (cx - 30, cx - 18, cx + 15, cx + 27):             # the columns
        for y in range(p0 + 4, w1 + 1):
            for d in range(4):
                c = 'f' if d == 0 else 'E' if d < 3 else 'e'
                if y in (p0 + 4, p0 + 5, w1 - 1, w1):
                    c = 'f' if d < 2 else 'e'
                put(g, colx + d, y, c)
        rect(g, colx - 1, p0 + 4, colx + 4, p0 + 5, 'f')
    # the steps across the front
    for i, y in enumerate(range(w1 + 1, WH)):
        inset = 26 - i * 2
        for x in range(8, WW - 8):
            if cx - 36 - i * 3 <= x <= cx + 36 + i * 3:
                g[y][x] = 'f' if (y - w1) % 3 == 1 else 'e'
            else:
                g[y][x] = '3' if x < cx else '2'
    g = ink(g, 'K')
    g = pad_top(g, STEAM)                                         # steam rising from the lantern
    plume(g, cx - 3, STEAM + 1, STEAM, phase, 4, 8, 'W54', lean=0.15, seed=1, n=5)
    plume(g, cx + 5, STEAM + 1, STEAM - 8, (phase + 0.5) % 1, 3, 6, 'W54', lean=0.4, seed=3, n=4)
    return g



# ---- the forge ------------------------------------------------------------------------------

FW, FH = 112, 112
SMOKE = 56                         # rows of smoke over the chimney; the sprite is FH + SMOKE tall


def forge(phase=0.0):
    """Brannock's forge, 112x112, stood on its door tile: seven tiles across, three rows back."""
    g = grid(FW, FH)
    cx = FW // 2
    roof(g, 4, 90, 18, 52, 'slate', hip=0, seed=3)
    # the big chimney at the east side, from the ground up past the roof
    stone(g, 88, 4, 106, 104, course=5, seed=7)
    rect(g, 86, 2, 108, 5, lambda x, y: '4' if y < 4 else '2')
    for x in range(91, 104):                                      # its mouth, glowing faintly
        put(g, x, 1, 'K'); put(g, x, 2, 'o' if x % 3 else 'K')
    # the walls of rough stone
    stone(g, 6, 54, 87, 104, seed=5)
    eave_shadow(g, 6, 87, 54, 3)
    # the lean-to over the open front, on two posts
    for y in range(52, 64):
        for x in range(14, 98):
            g[y][x] = roof_px('slate', x, y, 52, (y - 52) / 12, lit(x, 14, 98), 4)
    for x in range(14, 98):
        put(g, x, 64, 'u'); put(g, x, 65, 'U')
    # the open bay: the dark inside, the hearth glowing at the back
    for y in range(66, 104):
        for x in range(30, 82):
            g[y][x] = 'K' if y < 70 else '1' if x > 70 else 'K'
    for y in range(76, 100):                                      # the hearth, a hood over it
        for x in range(40, 64):
            if y < 84:
                c = '2' if x < 52 else '1'
                if y == 83:
                    c = '3'
            else:
                d = math.hypot((x - 52) / 11, (y - 96) / 9)
                c = 'L' if d < 0.35 else 'Y' if d < 0.6 else 'O' if d < 0.85 else 'o' if d < 1 else 'r'
                if y > 97:
                    c = '2'
            g[y][x] = c
    for (bx, by) in ((44, 94), (55, 95), (49, 93), (59, 94)):     # the coals
        put(g, bx, by, 'W')
    rect(g, 66, 88, 76, 99, lambda x, y: 'U' if (x + y) % 4 else 'u')   # the bellows
    rect(g, 64, 92, 66, 94, '2')
    for px in (14, 95):
        post(g, px, 66, 104)
    # a horseshoe over the bay
    for a in range(0, 181, 15):
        r = math.radians(a)
        put(g, cx + 5 * math.cos(r), 59 - 5 * math.sin(r) + 5, '4')
    # in front: the anvil on its block, the quench tub, a rack of tools against the wall
    rect(g, 12, 98, 18, 106, 'U')
    rect(g, 6, 93, 24, 97, lambda x, y: '3' if y == 93 else '2' if x < 20 else '1')
    rect(g, 2, 93, 6, 94, '2')
    for y in range(96, 108):                                      # the tub, dark water in it
        for x in range(92, 106):
            c = 'n' if x < 95 else 'U' if x < 102 else 'u'
            if y in (98, 104):
                c = '2'
            g[y][x] = c
    rect(g, 93, 96, 104, 97, lambda x, y: 'a' if (x + y) % 3 else 'A')
    footing(g, 4, 108, 105, FH - 1)
    for x in range(30, 82):
        for y in range(105, FH):
            g[y][x] = '2' if (x + y) % 5 else '1'                 # the bay's floor of beaten earth
    g = ink(g, 'K')
    g = pad_top(g, SMOKE)                                         # smoke from the chimney
    plume(g, 97, SMOKE + 1, SMOKE, phase, 4, 9, '543', lean=0.25, seed=2, n=4)
    return g


# ---- the shop -------------------------------------------------------------------------------

SW_, SH_ = 112, 112


def awning(g, x0, x1, y0, y1, a='G', b='W'):
    """A striped awning slanting out over a window, scalloped at the edge."""
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            stripe = ((x - x0) // 5) % 2
            c = a if stripe else b
            if y > y0 + (y1 - y0) * 0.6:
                c = {'G': 'g', 'W': 'x'}.get(c, c)
            g[y][x] = c
    for x in range(x0, x1 + 1):
        if (x - x0) % 5 in (1, 2, 3):
            put(g, x, y1 + 1, a if ((x - x0) // 5) % 2 else 'w')


def shop(night=False):
    """Pell's Provisions, 112x112, stood on its door tile: seven tiles across, three rows back."""
    g = grid(SW_, SH_)
    cx = SW_ // 2
    chimney(g, 80, 4, 30)
    roof(g, 2, SW_ - 3, 14, 54, 'thatch', hip=8, seed=6)
    plaster(g, 6, 56, SW_ - 7, 102, posts=(6, 36, 73, 103), rails=(56, 101),
            braces=((9, 99, 33, 59), (76, 59, 100, 99)))
    eave_shadow(g, 6, SW_ - 7, 56, 3)
    door(g, cx, 102, w=12, h=22, arch=False)
    # two wide windows of goods under striped awnings
    for (wx, ww) in ((12, 22), (78, 22)):
        rect(g, wx - 1, 72, wx + ww, 92, 'u')
        for y in range(73, 92):
            for x in range(wx, wx + ww):
                g[y][x] = ('Y' if (x - wx) + (y - 73) < 16 else 'O') if night else 'u' if (x - wx) + (y - 73) < 16 else 'K'
        for x in range(wx, wx + ww):                              # shelves of goods
            for (sy, keys) in ((80, 'RnBRqn'), (88, 'ZnRyJn')):
                put(g, x, sy, 'U')
                if x % 3 != 2:
                    put(g, x, sy - 1, keys[(x // 3) % len(keys)])
                    put(g, x, sy - 2, keys[(x // 3 + 1) % len(keys)] if x % 3 == 0 else keys[(x // 3) % len(keys)])
        rect(g, wx - 2, 92, wx + ww + 1, 93, 'n')
        awning(g, wx - 4, wx + ww + 3, 62, 70)
    # the sign: a loaf on a board, hung over the door
    rect(g, cx - 10, 60, cx + 9, 67, lambda x, y: 'n' if y == 60 else 'U' if y < 67 else 'u')
    for x in range(cx - 6, cx + 6):
        for y in range(61, 66):
            if ((x + 0.5 - cx) / 6) ** 2 + ((y - 64) / 3) ** 2 < 1:
                g[y][x] = 'Z' if y < 63 else 'X'
    # crates of produce and sacks by the door
    for (bx, keys) in ((14, 'RrR'), (34, 'JjJ'), (78, 'qNq')):
        rect(g, bx, 98, bx + 12, 106, lambda x, y: 'n' if y == 98 or x == bx else 'U' if (x + y) % 4 else 'u')
        for x in range(bx + 1, bx + 12):
            put(g, x, 97, keys[x % 3]); put(g, x, 96, keys[(x + 1) % 3] if x % 2 else '.')
    for sx in (94,):                                              # a sack of flour, folded open
        for y in range(94, 107):
            for x in range(sx, sx + 11):
                if ((x - sx - 5) / 5.5) ** 2 + ((y - 102) / 6) ** 2 < 1:
                    g[y][x] = 'w' if x < sx + 4 else 'x' if x < sx + 8 else 'e'
        rect(g, sx + 2, 95, sx + 8, 96, 'W')
    footing(g, 2, SW_ - 3, 103, SH_ - 1)
    return ink(g, 'K')


# ---- Elder Hal's house ----------------------------------------------------------------------

EW, EH = 112, 144


def elder(night=False):
    """Elder Hal's house, 112x144, stood on its door tile: seven tiles across, three rows back."""
    g = grid(EW, EH)
    cx = EW // 2
    # the house: stone below, plaster above, a slate roof
    chimney(g, 12, 30, 60)
    roof(g, 2, 80, 46, 84, 'slate', hip=6, seed=8)
    plaster(g, 6, 86, 78, 108, posts=(6, 40, 76), rails=(86, 107))
    eave_shadow(g, 6, 78, 86, 3)
    window(g, 16, 92, 12, 10, night, shutters=('V', 'Q'))
    window(g, 52, 92, 12, 10, night, shutters=('V', 'Q'))
    stone(g, 6, 110, 78, 136, seed=12)
    door(g, cx, 136, w=12, h=22)
    window(g, 18, 116, 14, 12, night, panes=2, box=True)
    # the round study tower at the east end
    tx0, tx1, tcx = 78, 108, 93
    for y in range(36, 137):
        for x in range(tx0, tx1 + 1):
            u = (x - tcx) / ((tx1 - tx0) / 2)
            if abs(u) > 1:
                continue
            light = -u * 0.6 + 0.35
            row = (y - 36) // 6
            sx = (x + (row % 2) * 4) % 8
            c = '4' if light > 0.6 else '3' if light > 0.15 else '2' if light > -0.3 else '1'
            if (y - 36) % 6 == 5 or sx == 0:
                c = '2' if light > 0.3 else '1'
            g[y][x] = c
    for y in range(0, 40):                                        # its pointed roof
        half = (y / 39) * 18
        for x in range(int(tcx - half), int(tcx + half) + 1):
            u = (x - tcx) / max(1, half)
            c = 'V' if u < -0.2 else 'Q' if u < 0.5 else 'm'
            if (y % 5) == 4:
                c = 'Q' if c == 'V' else 'm'
            g[y][x] = c
    for y in range(36, 40):
        for x in range(tx0 - 2, tx1 + 3):
            put(g, x, y, 'Q' if x < tcx else 'm')
    for y in range(-6, 4):                                        # the weathervane, an arrow and a quill
        put(g, tcx, y + 6, 'y')
    for x in range(tcx - 6, tcx + 7):
        put(g, x, 3, 'y')
    put(g, tcx + 6, 2, 'n'); put(g, tcx + 6, 4, 'n'); put(g, tcx - 6, 2, 'n')
    # the study window full of books
    rect(g, 85, 56, 101, 82, 'u')
    for y in range(57, 82):
        for x in range(86, 101):
            g[y][x] = ('L' if (x - 86) + (y - 57) < 12 else 'Y') if night else 'u' if (x - 86) + (y - 57) < 12 else 'K'
    for sy in (64, 72, 80):
        for x in range(86, 101):
            put(g, x, sy, 'U')
            for d in (1, 2, 3, 4):
                if speck(x, sy, 21) > 0.2:
                    put(g, x, sy - d, 'RBGPyN'[int(speck(x, sy, 22) * 6)] if d < 4 or speck(x, sy, 23) > 0.5 else '.')
    rect(g, 83, 82, 103, 83, 'n')
    window(g, 88, 102, 10, 12, night)                                    # a narrow window below
    footing(g, 4, 110, 137, EH - 1)
    return ink(g, 'K')


# ---- the farmhouse --------------------------------------------------------------------------

AW, AH = 144, 112


def farm(night=False):
    """Dunstan's farmhouse, 144x112, stood on its door tile: nine tiles across, three rows back."""
    g = grid(AW, AH)
    cx = AW // 2
    chimney(g, 30, 4, 30)
    roof(g, 2, AW - 3, 12, 62, 'thatch', hip=20, seed=9)
    stone(g, 6, 64, AW - 7, 104, seed=14)
    eave_shadow(g, 6, AW - 7, 64, 4)
    door(g, cx, 104, w=12, h=22, arch=False)
    for wx in (20, 46):
        window(g, wx, 76, 12, 12, night, shutters=('h', 'G'), box=True)
    # the stable door, in two halves, the top one open
    sx0, sx1 = 92, 122
    rect(g, sx0 - 2, 74, sx1 + 2, 104, lambda x, y: '3' if x < sx0 + 10 else '2')
    for y in range(76, 105):
        for x in range(sx0, sx1 + 1):
            if y < 89:
                c = 'K' if y > 77 else 'u'
            else:
                c = 'U' if (x - sx0) % 4 else 'u'
                if abs((x - sx0) - (y - 89) * 2) < 1.5:
                    c = 'n'                                       # its brace
            g[y][x] = c
    rect(g, sx0, 89, sx1, 89, 'n')
    for x in range(sx0 + 6, sx1 - 4):                             # hay showing in the dark
        if speck(x, 1, 31) > 0.4:
            put(g, x, 87, 'Z'); put(g, x, 86 + (x % 2), 'X')
    # hay bales against the west wall, a cart wheel leaning on the east
    for (bx, by) in ((6, 106), (16, 106), (11, 97)):
        rect(g, bx, by - 9, bx + 12, by, lambda x, y: 'Z' if y == by - 9 or x == bx else 'X' if (x * 3 + y) % 7 else 'z')
        for y in range(by - 9, by + 1):
            put(g, bx + 4, y, 'z'); put(g, bx + 9, y, 'z')
    wcx, wcy, r = 132, 98, 9
    for y in range(wcy - r, wcy + r + 1):
        for x in range(wcx - r, wcx + r + 1):
            d = math.hypot(x - wcx, y - wcy)
            a = math.atan2(y - wcy, x - wcx)
            if r - 2 <= d <= r:
                put(g, x, y, 'n' if x < wcx else 'U')
            elif d < r - 2 and (abs(math.sin(a * 4)) < 0.18 or d < 2):
                put(g, x, y, 'U')
    footing(g, 4, AW - 5, 105, AH - 1)
    return ink(g, 'K')


# ---- the cottages ---------------------------------------------------------------------------

CW, CH = 80, 96


def cottage_thatch(night=False):
    """Plaster between oak timbers under a deep thatch, a round green door, flower boxes."""
    g = grid(CW, CH)
    cx = CW // 2
    chimney(g, 56, 8, 30)
    roof(g, 2, CW - 3, 18, 56, 'thatch', hip=10, seed=21)
    plaster(g, 6, 58, CW - 7, 87, posts=(6, 26, 52, CW - 9), rails=(58, 86))
    eave_shadow(g, 6, CW - 7, 58, 3)
    door(g, cx, 87, w=12, h=20, leaf='G', dark='g')
    for wx in (12, 58):
        window(g, wx, 66, 10, 10, night, box=True)
    footing(g, 4, CW - 5, 88, CH - 1)
    return ink(g, 'K')


def cottage_slate(night=False):
    """Field stone under slates, blue shutters and a blue door, a bench and a rain barrel."""
    g = grid(CW, CH)
    cx = CW // 2
    chimney(g, 12, 12, 34)
    roof(g, 2, CW - 3, 24, 56, 'slate', hip=4, seed=22)
    stone(g, 6, 58, CW - 7, 88, seed=23)
    eave_shadow(g, 6, CW - 7, 58, 3)
    door(g, cx, 88, w=12, h=20, arch=False, leaf='B', dark='b')
    for wx in (16, 54):
        window(g, wx, 66, 10, 10, night, shutters=('B', 'b'))
    rect(g, 52, 80, 70, 81, lambda x, y: 'n' if y == 80 else 'U')     # the bench by the door
    for lx in (54, 67):
        rect(g, lx, 82, lx + 1, 86, 'u')
    barrel(g, 8, 87)                                              # the rain barrel
    footing(g, 4, CW - 5, 89, CH - 1)
    return ink(g, 'K')


def cottage_tile(night=False):
    """Plaster over a stone ground floor under red tiles, and a woodshed against the west end."""
    g = grid(CW, CH)
    cx = CW // 2
    chimney(g, 60, 8, 30)
    roof(g, 14, CW - 3, 20, 54, 'tile', hip=8, seed=24)
    plaster(g, 18, 56, CW - 7, 72, posts=(18, CW - 9), rails=(56,))
    stone(g, 18, 73, CW - 7, 88, seed=25)
    eave_shadow(g, 18, CW - 7, 56, 3)
    door(g, cx, 88, w=12, h=20, arch=False)
    for wx in (26, 54):
        window(g, wx, 60, 10, 8, night)
    window(g, 56, 77, 10, 6, night, panes=2)
    # the woodshed: a lean-to of tiles over an open front stacked with logs
    for y in range(52, 62):
        for x in range(2, 20):
            g[y][x] = roof_px('tile', x, y, 52, (y - 52) / 9, lit(x, 2, 20), 26)
    for y in range(62, 89):
        for x in range(4, 18):
            g[y][x] = 'K'
    post(g, 2, 62, 88)
    for row in range(4):                                          # log ends, rows staggered
        for i in range(3 - (row % 2)):
            lx, ly = 7 + i * 4 + (row % 2) * 2, 86 - row * 4
            rect(g, lx - 1, ly - 1, lx + 1, ly + 1, lambda x, y: 'n' if (x, y) == (lx, ly) else 'U')
            put(g, lx + 1, ly + 1, 'u')
    footing(g, 2, CW - 5, 89, CH - 1)
    return ink(g, 'K')


def sprites():
    def frames(fn):
        """Day frames f.., night frames n..: six of each where smoke or steam rises."""
        args = fn.__code__.co_varnames[:fn.__code__.co_argcount]
        phases = [k / FRAMES for k in range(FRAMES)] if 'phase' in args else [None]
        out = []
        for night in ((False, True) if 'night' in args else (False,)):
            for k, ph in enumerate(phases):
                kw = {'phase': ph} if ph is not None else {}
                if 'night' in args:
                    kw['night'] = night
                out.append((('n' if night else 'f') + str(k), fn(**kw)))
        return out

    def one(name, fn, what):
        fs = frames(fn)
        g = fs[0][1]
        return (OUT, sprite_text(name, len(g[0]), len(g), fs, what + ' From tools/art/buildings.py.'))
    return [
        one('tavern', tavern, 'The Barley & Bell, whole, stood on its door tile: nine tiles across, four rows back.'),
        one('warmwell', warmwell, 'The Warmwell, the bathhouse, whole: eleven tiles across, four rows back.'),
        one('forge', forge, "Brannock's forge, whole: seven tiles across, three rows back. The hearth glows day and night."),
        one('shop', shop, "Pell's Provisions, whole: seven tiles across, three rows back."),
        one('elder_house', elder, "Elder Hal's house and study tower, whole: seven tiles across, three rows back."),
        one('farmhouse', farm, "Dunstan's farmhouse, whole: nine tiles across, three rows back."),
        one('cottage_thatch', cottage_thatch, 'A cottage under thatch, whole: five tiles across, two rows back.'),
        one('cottage_slate', cottage_slate, 'A stone cottage under slates, whole: five tiles across, two rows back.'),
        one('cottage_tile', cottage_tile, 'A cottage under red tiles with a woodshed, whole: five tiles across, two rows back.'),
    ]
