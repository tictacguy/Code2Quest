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
  cottage_thatch, cottage_slate, cottage_slate_b, cottage_tile
             the village's houses, five tiles across: plaster and timbers under thatch, field
             stone under slates with a bench by the door, plaster under red tiles with a woodshed.
  home_long, home_tall, home_porch
             smaller homes where people live, no sign on them: long and low under thatch, narrow
             and tall under slate, small under red tiles with a hood over the door.

Every building with windows has day frames f0.. and night frames n0..: by day the windows are
dark glass catching the sky, from dusk to dawn they are lit. Their tiles have `glow`, so after dark the
engine keeps lemon, gold and flame (L Y O) warm on them and nothing else: those keys are used
only for light. The forge's smoke and the Warmwell's steam rise in six frames that loop.

Seen from above at three quarters (the rules are under `buildings.sprite` in docs/ART_GUIDE.md):
a deep roof with its thickness showing, hip faces lit and shaded, the eave's shadow on the wall.
The building's shadow on the ground is the engine's (`wall_shadow` on its tile). Walls and fittings are drawn first on a canvas the old
size (`shell` then sets them on the final one); roofs, chimneys and gables go over them.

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


# ---- volume ---------------------------------------------------------------------------------
# Seen from above at three quarters: the roof is the biggest thing, its thickness shows at the
# eave and at the ends, it throws a shadow on the wall under it, and the building one on the
# ground, which the engine casts (`wall_shadow` on the tile).

SHADES = {                         # per roof: lit face, plane, shaded face, the dark underside
    'tile': ('q', 'N', 'M', 'r'),
    'slate': ('V', 'Q', 'm', 'K'),
    'thatch': ('Z', 'X', 'z', 'u'),
    'copper': ('T', 't', 'm', 'K'),
}


def roof3d(g, x0, x1, yr, ye, kind, hip=0, seed=1, ends=True):
    """A roof seen from above: the front slope from the ridge (yr) down to its eave, whose
    thickness is the last rows down to ye. hip > 0 makes the ends hipped: each end is a
    sloping face, the west one in the light and the east one in shade, between the hip
    line and the eave's corner. Without a hip the ends show the roof's thickness: a lit
    board at the west, a shaded edge at the east. ends=False leaves both for a caller that
    joins this roof to another."""
    lit_, mid, dark, under = SHADES[kind]
    thick = 4 if kind == 'thatch' else 3                         # the eave's edge, seen from the front
    yp = ye - thick                                               # the slope's last row
    h = max(1, yp - yr)
    for y in range(yr, yp + 1):
        t = (y - yr) / h
        for x in range(x0, x1 + 1):
            inset = hip * (1 - t)
            side = yr + h * 0.3 * (1 - (x - x0) / hip) if hip else yr
            side_e = yr + h * 0.3 * (1 - (x1 - x) / hip) if hip else yr
            if hip and x < x0 + inset:                            # the west hip face
                if y >= side:
                    if kind == 'copper':                          # seams close together, T never darkens
                        g[y][x] = 'T' if x % 3 == 0 else 'A' if speck(x, y, seed) > 0.8 else 't'
                    else:
                        g[y][x] = lit_ if speck(x, y // 3, seed) > 0.08 else mid
                continue
            if hip and x > x1 - inset:                            # the east hip face, in shade
                if y >= side_e:
                    if kind == 'copper':
                        g[y][x] = 't' if x % 7 == 0 else 'K' if speck(x, y // 2, seed) > 0.8 else 'm'
                    else:
                        g[y][x] = dark if speck(x, y // 2, seed) > 0.8 else under
                continue
            c = roof_px(kind, x, y, yr, t, lit(x, x0, x1), seed)
            if t < 0.3 and kind != 'copper' and (x + y) % 3:      # the slope: paler toward the ridge
                c = LIGHTER.get(c, c)
            elif t > 0.68 and (x + y) % 2:                         # and darker toward the eave
                c = DARKER.get(c, c)
            g[y][x] = c
        if hip:                                                   # the hip lines: lit west, inked east
            put(g, x0 + hip * (1 - t), y, lit_)
            put(g, x1 - hip * (1 - t), y, 'K')
        elif ends:
            put(g, x0, y, lit_); put(g, x0 + 1, y, lit_); put(g, x0 + 2, y, lit_)
            put(g, x1, y, under); put(g, x1 - 1, y, under); put(g, x1 - 2, y, dark); put(g, x1 - 3, y, dark)
    for x in range(x0 + int(hip), x1 - int(hip) + 1):            # the ridge, capped
        put(g, x, yr, under if x > x1 - hip - 2 else dark)
        put(g, x, yr + 1, lit_ if lit(x, x0, x1) > 0.35 else mid)
    for y in range(yp + 1, ye + 1):                               # the eave's edge: its thickness
        for x in range(x0, x1 + 1):
            k = y - yp
            c = lit_ if k == 1 else mid if k < thick else 'K'
            if kind == 'thatch' and 1 < k < thick:
                c = 'z' if (x + y) % 3 else 'u'
            if x >= x1 - 1 and ends:
                c = under
            g[y][x] = c


def underside(g, x0, x1, y, rows=4):
    """The shadow the eave throws on the wall right under it: a sharp edge three steps darker,
    then two, then one, the last row dithered so it fades out."""
    for d in range(rows):
        steps = 3 if d == 0 else 2 if d < rows - 2 else 1
        for x in range(x0, x1 + 1):
            if d == rows - 1 and (x + y + d) % 2:
                continue
            c = g[y + d][x]
            for _ in range(steps):
                c = DARKER.get(c, c)
            if g[y + d][x] != '.':
                g[y + d][x] = c


DARKER = {'W': 'w', 'w': 'x', 'x': 'X', 'X': 'z', 'n': 'U', 'U': 'u', 'u': 'K', '5': '4', '4': '3',
          '3': '2', '2': '1', '1': 'K', 'f': 'E', 'E': 'e', 'e': 'X', 'Z': 'X', 'z': 'u',
          'L': 'Y', 'Y': 'O', 'O': 'o', 'm': 'K', 'l': 'm', 'B': 'b', 'b': 'K', 'G': 'g',
          'h': 'G', 'V': 'Q', 'Q': 'm', 'q': 'N', 'N': 'M', 'M': 'r', 'R': 'r'}

LIGHTER = {'w': 'W', 'x': 'w', 'X': 'Z', 'z': 'X', 'u': 'U', 'U': 'n', '1': '2', '2': '3', '3': '4',
           '4': '5', 'e': 'E', 'E': 'f', 'm': 'Q', 'Q': 'V', 'M': 'N', 'N': 'q', 'r': 'M', 'l': 'V'}

def chimney(g, x, ytop, ybot, w=8, keys='12345'):
    """A stone chimney as a block: its front, its east side in shade, a cap seen from above
    with the dark flue in it."""
    stone(g, x, ytop, x + w - 1, ybot, keys, course=4, seed=x)
    for yy in range(ytop + 2, ybot + 1):
        put(g, x + w, yy, keys[1] if yy % 4 else keys[0])
        put(g, x + w + 1, yy, keys[0])
    rect(g, x - 1, ytop - 1, x + w + 1, ytop + 1, lambda xx, yy: keys[4] if yy == ytop - 1 else keys[3] if xx < x + w else keys[1])
    for xx in range(x + 1, x + w - 1):
        put(g, xx, ytop, 'K')


def paste(g, src, dx, dy):
    for y, row in enumerate(src):
        for x, c in enumerate(row):
            if c != '.':
                put(g, x + dx, y + dy, c)


def shell(src, h):
    """A new canvas h tall for a building whose walls and fittings are drawn in src, set at its
    bottom; the rows above are for the roof. Returns the canvas and the offsets."""
    g = grid(len(src[0]), h)
    dy = h - len(src)
    paste(g, src, 0, dy)
    return g, 0, dy


def gable(g, cx, ya, yg, hw, kind, depth=6):
    """The roof over a gable that faces us (a dormer, a porch): two bands of roof running back
    from the gable's sloping edges, apex (cx, ya), eaves (cx +- hw, yg); the west one lit, the
    east one in shade, each with its edge board."""
    lit_, mid, dark, under = SHADES[kind]
    for y in range(ya - depth, yg + 1):
        for x in range(int(cx - hw - 1), int(cx + hw + 2)):
            edge = ya + abs(x + 0.5 - cx) / hw * (yg - ya)          # the gable's edge at this x
            d = edge - y
            if 0 <= d <= depth and abs(x + 0.5 - cx) <= hw + 1:
                west = x < cx
                if d < 1.5:
                    c = lit_ if west else under
                elif d < 2.5:
                    c = mid if west else dark
                else:
                    c = (mid if (y + x // 6) % 4 else dark) if west else (dark if (y + x // 6) % 4 else under)
                put(g, x, y, c)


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

TW, TH = 144, 176                  # the walls and fittings are drawn on this, the roof over them


def tavern(night=False):
    """The Barley & Bell, stood on its door tile: nine tiles across, four rows back."""
    lo = grid(TW, TH)
    cx = TW // 2
    # the upper floor, jettied out over the lower, timber-framed
    up0, up1 = 76, 112
    plaster(lo, 10, up0, 133, up1, posts=(10, 40, 70, 100, 131), rails=(up0, up1 - 1),
            braces=((13, up1 - 2, 38, up0 + 2), (103, up0 + 2, 128, up1 - 2)))
    for wx in (20, 52, 82, 112):
        window(lo, wx, up0 + 12, 12, 13, night, panes=2, box=True)
    # the lower floor, stone, behind the veranda
    lo0, lo1 = 114, 160
    stone(lo, 14, lo0, 129, lo1, seed=4)
    door(lo, cx, lo1, w=16, h=28)
    for wx in (26, 98):
        window(lo, wx, lo0 + 18, 18, 13, night, panes=3)
    # the veranda's posts and its deck of planks
    for px in (6, 44, 96, 134):
        post(lo, px, 127, 166)
        rect(lo, px - 1, 166, px + 3, 167, '3')
    planks(lo, 4, 162, 139, 168)
    for x in range(4, 140):                                       # the deck's edge, a step down
        put(lo, x, 169, 'u'); put(lo, x, 170, '2')
    # a table with two benches under the veranda, a barrel by the post
    for (tx, ty) in ((14, 161), (108, 161)):
        rect(lo, tx, ty - 9, tx + 20, ty - 7, lambda x, y: 'n' if y == ty - 9 else 'U' if y == ty - 8 else 'u')
        for lx in (tx + 2, tx + 17):
            rect(lo, lx, ty - 6, lx + 1, ty, 'u')
        for mx in (tx + 4, tx + 13):                              # tankards
            rect(lo, mx, ty - 13, mx + 2, ty - 10, lambda x, y: 'W' if y == ty - 13 else '4' if x < mx + 2 else '3')
            put(lo, mx + 3, ty - 12, '3')
        rect(lo, tx - 2, ty - 3, tx + 22, ty - 2, lambda x, y: 'n' if y == ty - 3 else 'u')   # the bench in front
    barrel(lo, 50, 160)
    barrel(lo, 86, 160)
    # the sign, a bell with a sheaf of barley, hung from a bracket on the jetty
    for x in range(126, 143):
        put(lo, x, 90, 'm')
    for y in range(90, 95):
        put(lo, 140, y, 'm')
    for y in range(95, 111):
        for x in range(131, 144):
            r = math.hypot((x - 137) / 6, (y - 102) / 7.5)
            if y < 109 and r < 1:
                lo[y][x] = 'Z' if x < 136 else 'X' if x < 140 else 'y'      # the bell, brass
        put(lo, 137, 110, 'y')
    for i, x in enumerate(range(131, 144)):
        put(lo, x, 108, 'X' if i % 2 else 'y')                    # its lip
    for y in range(98, 109):
        put(lo, 133 + (y % 2), y, 'E')                            # the barley over it
        put(lo, 134, y - 1, 'e')
    footing(lo, 2, 141, 171, TH - 1)                              # the footing under the deck
    g, P, dy = shell(lo, 169)
    ye = up0 + dy + 3
    yr = ye - 60
    underside(g, P + 10, P + 133, ye + 1, 5)
    roof3d(g, P + 4, P + 139, yr, ye, 'tile', hip=16, seed=1)
    # the dormer: a gable to the front with a round window, its own little roof
    gx, gb = P + cx, ye - 8
    for y in range(gb - 24, gb + 1):
        for x in range(gx - 12, gx + 12):
            g[y][x] = 'w' if x < gx + 4 else 'x'
    for y in range(gb - 20, gb - 5):
        for x in range(gx - 7, gx + 7):
            r = math.hypot(x + 0.5 - gx, y - (gb - 13))
            if r < 7:
                g[y][x] = 'u' if r > 5.5 else glass(int(x - gx + 7), int(y - gb + 20), 14, 14, night)
    gable(g, gx, gb - 30, gb - 10, 16, 'tile', depth=7)
    underside(g, gx - 12, gx + 11, gb - 16, 3)
    chimney(g, P + 24, yr - 10, yr + 16)
    chimney(g, P + 108, yr - 10, yr + 16)
    # the veranda: a lean-to of tiles across the front, over the stone floor
    vr, ve = 110 + dy, 126 + dy
    underside(g, P + 14, P + 129, ve + 1, 4)
    roof3d(g, P + 3, P + 140, vr, ve, 'tile', seed=7)
    g = ink(g, 'K')
    return g


# ---- the Warmwell ---------------------------------------------------------------------------

WW, WH = 176, 144
STEAM = 40                         # rows of steam over the lantern; the sprite is that much taller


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
    """The Warmwell, stood on its door tile: eleven tiles across, four rows back."""
    lo = grid(WW, WH)
    cx = WW // 2
    w0, w1 = 70, 134
    ashlar(lo, 8, w0, WW - 9, w1)                                 # the walls of dressed stone
    for wx in (18, 42, 118, 142):
        arch_window(lo, wx, 84, 14, 32, night)
    door(lo, cx, w1 - 1, w=22, h=30, leaf='U', dark='u')
    p0 = 76
    for colx in (cx - 30, cx - 18, cx + 15, cx + 27):             # the porch's columns
        for y in range(p0 + 4, w1 + 1):
            for d in range(5):
                c = 'f' if d == 0 else 'E' if d < 3 else 'e' if d < 4 else 'x'
                if y in (p0 + 4, p0 + 5, w1 - 1, w1):
                    c = 'f' if d < 2 else 'e'
                put(lo, colx + d, y, c)
        rect(lo, colx - 1, p0 + 4, colx + 4, p0 + 5, 'f')
    for i, y in enumerate(range(w1 + 1, WH)):                     # the steps across the front
        for x in range(8, WW - 8):
            if cx - 36 - i * 3 <= x <= cx + 36 + i * 3:
                lo[y][x] = 'f' if (y - w1) % 3 == 1 else 'e'
            else:
                lo[y][x] = '3' if x < cx else '2'
    g, P, dy = shell(lo, 155)
    gx = P + cx
    ye = w0 + dy + 2
    yr = ye - 48
    underside(g, P + 8, P + WW - 9, ye + 1, 5)
    roof3d(g, P + 3, P + WW - 4, yr, ye, 'copper', hip=30, seed=5)
    # the lantern on the ridge: a block of dressed stone, louvres, a little copper dome
    lt, lb = yr - 20, yr + 6
    for y in range(lt, lb + 1):
        for x in range(gx - 12, gx + 15):
            g[y][x] = 'f' if x < gx - 4 else 'E' if x < gx + 6 else 'e' if x < gx + 12 else 'x'
    for lx in (gx - 9, gx - 3, gx + 3):                           # its louvres, steam showing
        rect(g, lx, lt + 7, lx + 3, lb - 4, lambda x, y: 'K' if y < lt + 9 else 'w' if (x + y) % 3 else 'x')
    for y in range(lt - 12, lt + 1):
        half = 15 * math.sqrt(max(0, 1 - ((lt - y) / 12) ** 2))
        for x in range(int(gx - half + 1), int(gx + half) + 2):
            g[y][x] = 'T' if x < gx - half * 0.5 else 'A' if x < gx else 't'
    put(g, gx, lt - 13, 'D')
    # the porch's pediment, its entablature, and the roof running back from it
    pb = p0 + dy
    for y in range(pb - 18, pb):
        half = (y - (pb - 18)) * 1.9
        for x in range(int(gx - half), int(gx + half) + 1):
            g[y][x] = 'E' if x < gx else 'e'
    for y in range(pb - 9, pb - 2):                               # the rune of warm water in it
        put(g, gx - 3 + (y % 3), y, 'T'); put(g, gx + 1 + ((y + 1) % 3), y, 'T')
    rect(g, gx - 35, pb, gx + 35, pb + 4, lambda x, y: 'f' if y == pb else 'E' if y < pb + 3 else 'e')
    gable(g, gx, pb - 19, pb, 36, 'copper', depth=6)
    underside(g, gx - 33, gx + 33, pb + 5, 3)
    g = ink(g, 'K')
    g = pad_top(g, STEAM)                                         # steam rising from the lantern
    plume(g, gx - 3, STEAM + lt - 12, STEAM, phase, 4, 8, 'W54', lean=0.15, seed=1, n=5)
    plume(g, gx + 5, STEAM + lt - 11, STEAM - 8, (phase + 0.5) % 1, 3, 6, 'W54', lean=0.4, seed=3, n=4)
    return g


# ---- the forge ------------------------------------------------------------------------------

FW, FH = 112, 112
SMOKE = 56                         # rows of smoke over the chimney; the sprite is that much taller


def forge(phase=0.0):
    """Brannock's forge, stood on its door tile: seven tiles across, three rows back."""
    lo = grid(FW, FH)
    stone(lo, 6, 54, 87, 104, seed=5)                             # the walls of rough stone
    # the open bay: the dark inside, the hearth glowing at the back
    for y in range(66, 104):
        for x in range(30, 82):
            lo[y][x] = 'K' if y < 70 else '1' if x > 70 else 'K'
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
            lo[y][x] = c
    for (bx, by) in ((44, 94), (55, 95), (49, 93), (59, 94)):     # the coals
        put(lo, bx, by, 'W')
    rect(lo, 66, 88, 76, 99, lambda x, y: 'U' if (x + y) % 4 else 'u')   # the bellows
    rect(lo, 64, 92, 66, 94, '2')
    for px in (14, 95):
        post(lo, px, 66, 104)
    # in front: the anvil on its block, the quench tub
    rect(lo, 12, 98, 18, 106, 'U')
    rect(lo, 6, 93, 24, 97, lambda x, y: '3' if y == 93 else '2' if x < 20 else '1')
    rect(lo, 2, 93, 6, 94, '2')
    footing(lo, 4, 108, 105, FH - 1)
    for x in range(30, 82):
        for y in range(105, FH):
            lo[y][x] = '2' if (x + y) % 5 else '1'                # the bay's floor of beaten earth
    g, P, dy = shell(lo, 111)
    ye = 54 + dy + 3
    yr = ye - 40
    roof3d(g, P + 2, P + 90, yr, ye, 'slate', seed=3)
    # the lean-to over the open front
    ve = 66 + dy
    underside(g, P + 16, P + 95, ve + 1, 4)
    roof3d(g, P + 12, P + 99, 52 + dy, ve, 'slate', seed=4)
    # the big chimney at the east end, from the ground up past the roof: a block
    ct = yr - 12
    stone(g, P + 88, ct, P + 104, 104 + dy, course=5, seed=7)
    for y in range(ct + 2, 105 + dy):
        for d in range(3):
            put(g, P + 105 + d, y, '2' if d == 0 and y % 5 else '1')
    rect(g, P + 86, ct - 2, P + 107, ct + 1, lambda x, y: '5' if y == ct - 2 else '4' if x < P + 105 else '2')
    for x in range(P + 90, P + 103):                              # its mouth, glowing faintly
        put(g, x, ct - 1, 'o' if x % 3 else 'K'); put(g, x, ct, 'K')
    for y in range(96 + dy, 108 + dy):                            # the quench tub, dark water in it
        for x in range(P + 92, P + 106):
            c = 'n' if x < P + 95 else 'U' if x < P + 102 else 'u'
            if y in (98 + dy, 104 + dy):
                c = '2'
            g[y][x] = c
    rect(g, P + 93, 96 + dy, P + 104, 97 + dy, lambda x, y: 'a' if (x + y) % 3 else 'A')
    g = ink(g, 'K')
    g = pad_top(g, SMOKE)                                         # smoke from the chimney
    plume(g, P + 97, SMOKE + ct - 2, SMOKE, phase, 4, 9, '543', lean=0.25, seed=2, n=4)
    return g


# ---- the shop -------------------------------------------------------------------------------

SW_, SH_ = 112, 117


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
    """Pell's Provisions, stood on its door tile: seven tiles across, three rows back."""
    W, H = SW_, SH_
    g = grid(W, H)
    cx = W // 2
    wb = H - 1                                                    # the bottom of the footing
    wx0, wx1 = 6, W - 7                                   # the walls
    wt = wb - 47                                                  # their top, under the eave
    ye = wt + 3
    yr = ye - 54
    plaster(g, wx0, wt, wx1, wb - 4, posts=(wx0, wx0 + 30, wx1 - 32, wx1 - 2), rails=(wt, wb - 5),
            braces=((wx0 + 3, wb - 7, wx0 + 27, wt + 6), (wx1 - 29, wt + 6, wx1 - 5, wb - 7)))
    door(g, cx, wb - 4, w=12, h=26, arch=False)
    # two wide windows of goods under striped awnings
    wy = wb - 30
    for (wx, ww) in ((wx0 + 6, 22), (wx1 - 27, 22)):
        rect(g, wx - 1, wy - 1, wx + ww, wy + 19, 'u')
        for y in range(wy, wy + 19):
            for x in range(wx, wx + ww):
                d = (x - wx) + (y - wy) < 16
                g[y][x] = ('Y' if d else 'O') if night else 'u' if d else 'K'
        for x in range(wx, wx + ww):                              # shelves of goods
            for (sy, keys) in ((wy + 7, 'RnBRqn'), (wy + 15, 'ZnRyJn')):
                put(g, x, sy, 'U')
                if x % 3 != 2:
                    put(g, x, sy - 1, keys[(x // 3) % len(keys)])
                    put(g, x, sy - 2, keys[(x // 3 + 1) % len(keys)] if x % 3 == 0 else keys[(x // 3) % len(keys)])
        rect(g, wx - 2, wy + 19, wx + ww + 1, wy + 20, 'n')
        awning(g, wx - 4, wx + ww + 3, wy - 10, wy - 3)
    # the sign: a loaf on a board, hung over the door
    sy0 = wy - 12
    rect(g, cx - 10, sy0, cx + 9, sy0 + 7, lambda x, y: 'n' if y == sy0 else 'U' if y < sy0 + 7 else 'u')
    for x in range(cx - 6, cx + 6):
        for y in range(sy0 + 1, sy0 + 6):
            if ((x + 0.5 - cx) / 6) ** 2 + ((y - sy0 - 4) / 3) ** 2 < 1:
                g[y][x] = 'Z' if y < sy0 + 3 else 'X'
    footing(g, wx0 - 2, wx1 + 2, wb - 3, wb)
    # crates of produce and sacks by the door
    for (bx, keys) in ((wx0 + 2, 'RrR'), (wx0 + 22, 'JjJ'), (wx1 - 30, 'qNq')):
        rect(g, bx, wb - 8, bx + 12, wb, lambda x, y: 'n' if y == wb - 8 or x == bx else 'U' if (x + y) % 4 else 'u')
        for x in range(bx + 1, bx + 12):
            put(g, x, wb - 9, keys[x % 3]); put(g, x, wb - 10, keys[(x + 1) % 3] if x % 2 else '.')
    sx = wx1 - 12                                                 # a sack of flour, folded open
    for y in range(wb - 12, wb + 1):
        for x in range(sx, sx + 11):
            if ((x - sx - 5) / 5.5) ** 2 + ((y - wb + 4) / 6) ** 2 < 1:
                g[y][x] = 'w' if x < sx + 4 else 'x' if x < sx + 8 else 'e'
    rect(g, sx + 2, wb - 11, sx + 8, wb - 10, 'W')
    underside(g, wx0, wx1, ye + 1, 5)
    roof3d(g, wx0 - 5, wx1 + 5, yr, ye, 'thatch', hip=18, seed=6)
    chimney(g, wx1 - 26, yr - 6, yr + 16)
    g = ink(g, 'K')
    return g


# ---- Elder Hal's house ----------------------------------------------------------------------

EW, EH = 112, 144


def elder(night=False):
    """Elder Hal's house, stood on its door tile: seven tiles across, three rows back."""
    lo = grid(EW, EH)
    cx = EW // 2
    plaster(lo, 6, 86, 78, 108, posts=(6, 40, 76), rails=(86, 107))   # plaster above, stone below
    window(lo, 16, 94, 12, 9, night, shutters=('V', 'Q'))
    window(lo, 52, 94, 12, 9, night, shutters=('V', 'Q'))
    stone(lo, 6, 110, 78, 136, seed=12)
    door(lo, cx, 136, w=12, h=26)
    window(lo, 18, 116, 14, 12, night, panes=2, box=True)
    footing(lo, 4, 110, 137, EH - 1)
    hi = grid(EW, EH)                                             # the round study tower at the east end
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
            hi[y][x] = c
    rect(hi, 85, 56, 101, 82, 'u')                                # the study window full of books
    for y in range(57, 82):
        for x in range(86, 101):
            hi[y][x] = ('L' if (x - 86) + (y - 57) < 12 else 'Y') if night else 'u' if (x - 86) + (y - 57) < 12 else 'K'
    for sy in (64, 72, 80):
        for x in range(86, 101):
            put(hi, x, sy, 'U')
            for d in (1, 2, 3, 4):
                if speck(x, sy, 21) > 0.2:
                    put(hi, x, sy - d, 'RBGPyN'[int(speck(x, sy, 22) * 6)] if d < 4 or speck(x, sy, 23) > 0.5 else '.')
    rect(hi, 83, 82, 103, 83, 'n')
    window(hi, 88, 104, 10, 11, night)                            # a narrow window below
    underside(hi, tx0, tx1, 40, 4)                                # under the cone's eave
    for y in range(0, 40):                                        # its pointed roof
        half = (y / 39) * 18
        for x in range(int(tcx - half), int(tcx + half) + 1):
            u = (x - tcx) / max(1, half)
            c = 'V' if u < -0.2 else 'Q' if u < 0.5 else 'm'
            if (y % 5) == 4:
                c = 'Q' if c == 'V' else 'm'
            hi[y][x] = c
    for y in range(36, 40):                                       # its eave, thick, round
        for x in range(tx0 - 2, tx1 + 3):
            u = (x - tcx) / 17
            put(hi, x, y, 'V' if y == 36 and u < 0.3 else 'Q' if u < 0.4 else 'm' if y < 39 else 'K')
    for y in range(0, 4):                                         # the weathervane, an arrow and a quill
        put(hi, tcx, y + 2, 'y')
    for x in range(tcx - 6, tcx + 7):
        put(hi, x, 3, 'y')
    put(hi, tcx + 6, 2, 'n'); put(hi, tcx + 6, 4, 'n'); put(hi, tcx - 6, 2, 'n')
    g, P, dy = shell(lo, 145)
    ye = 86 + dy + 3
    yr = ye - 50
    underside(g, P + 6, P + 78, ye + 1, 5)
    roof3d(g, P + 1, P + 83, yr, ye, 'slate', hip=12, seed=8)
    chimney(g, P + 14, yr - 10, yr + 14)
    paste(g, hi, P, dy)
    g = ink(g, 'K')
    return g


# ---- the farmhouse --------------------------------------------------------------------------

AW, AH = 144, 112


def farm(night=False):
    """Dunstan's farmhouse, stood on its door tile: nine tiles across, three rows back."""
    lo = grid(AW, AH)
    cx = AW // 2
    stone(lo, 6, 64, AW - 7, 104, seed=14)
    door(lo, cx, 104, w=12, h=26, arch=False)
    for wx in (20, 46):
        window(lo, wx, 78, 12, 11, night, shutters=('h', 'G'), box=True)
    # the stable door, in two halves, the top one open
    sx0, sx1 = 92, 122
    rect(lo, sx0 - 2, 74, sx1 + 2, 104, lambda x, y: '3' if x < sx0 + 10 else '2')
    for y in range(76, 105):
        for x in range(sx0, sx1 + 1):
            if y < 89:
                c = 'K' if y > 77 else 'u'
            else:
                c = 'U' if (x - sx0) % 4 else 'u'
                if abs((x - sx0) - (y - 89) * 2) < 1.5:
                    c = 'n'                                       # its brace
            lo[y][x] = c
    rect(lo, sx0, 89, sx1, 89, 'n')
    for x in range(sx0 + 6, sx1 - 4):                             # hay showing in the dark
        if speck(x, 1, 31) > 0.4:
            put(lo, x, 87, 'Z'); put(lo, x, 86 + (x % 2), 'X')
    # hay bales at the west corner, two stacked clear of the window and its shutters, one lying
    # under the flower box; each lit on top and to the west, shaded to the east and below, tied
    # twice, and the stack throws its shade on the wall to the east. A cart wheel on the east.
    for (bx, by) in ((14, 106), (2, 106), (2, 97)):
        for x in range(bx, bx + 13):
            for y in range(by - 9, by + 1):
                c = 'X' if (x * 3 + y) % 7 else 'z'
                if y == by - 9 or x == bx:
                    c = 'Z'                                       # lit edges
                if x == bx + 12 or y == by:
                    c = 'u'                                       # shaded edges
                if x in (bx + 4, bx + 9) and by - 9 < y < by:
                    c = 'z'                                       # the twine
                put(lo, x, y, c)
    for y in range(89, 97):                                       # the stack's shade on the wall
        for x in (15, 16):
            if lo[y][x] in '12345':
                put(lo, x, y, '2' if x == 15 else '3')
    wcx, wcy, r = 132, 98, 9
    for y in range(wcy - r, wcy + r + 1):
        for x in range(wcx - r, wcx + r + 1):
            d = math.hypot(x - wcx, y - wcy)
            a = math.atan2(y - wcy, x - wcx)
            if r - 2 <= d <= r:
                put(lo, x, y, 'n' if x < wcx else 'U')
            elif d < r - 2 and (abs(math.sin(a * 4)) < 0.18 or d < 2):
                put(lo, x, y, 'U')
    footing(lo, 4, AW - 5, 105, AH - 1)
    g, P, dy = shell(lo, 115)
    ye = 64 + dy + 3
    yr = ye - 58
    underside(g, P + 6, P + AW - 7, ye + 1, 5)
    roof3d(g, P + 1, P + AW - 2, yr, ye, 'thatch', hip=26, seed=9)
    chimney(g, P + 34, yr - 8, yr + 16)
    g = ink(g, 'K')
    return g


# ---- the cottages ---------------------------------------------------------------------------

CW, CH = 80, 96


def cottage_thatch(night=False):
    """Plaster between oak timbers under a deep thatch, a round green door, flower boxes."""
    lo = grid(CW, CH)
    cx = CW // 2
    plaster(lo, 6, 58, CW - 7, 87, posts=(6, 26, 52, CW - 9), rails=(58, 86))
    door(lo, cx, 87, w=12, h=26, leaf='G', dark='g')
    for wx in (12, 58):
        window(lo, wx, 68, 10, 9, night, box=True)
    footing(lo, 4, CW - 5, 88, CH - 1)
    g, P, dy = shell(lo, 97)
    ye = 58 + dy + 3
    yr = ye - 48
    underside(g, P + 6, P + CW - 7, ye + 1, 5)
    roof3d(g, P + 1, P + CW - 2, yr, ye, 'thatch', hip=14, seed=21)
    chimney(g, P + 54, yr - 8, yr + 14)
    g = ink(g, 'K')
    return g


def cottage_slate(night=False):
    """Field stone under slates, blue shutters and a blue door, a bench and a rain barrel."""
    lo = grid(CW, CH)
    cx = CW // 2
    stone(lo, 6, 58, CW - 7, 88, seed=23)
    door(lo, cx, 88, w=12, h=26, arch=False, leaf='B', dark='b')
    for wx in (16, 54):
        window(lo, wx, 68, 10, 9, night, shutters=('B', 'b'))
    rect(lo, 52, 80, 70, 81, lambda x, y: 'n' if y == 80 else 'U')    # the bench by the door
    for lx in (54, 67):
        rect(lo, lx, 82, lx + 1, 86, 'u')
    barrel(lo, 8, 87)                                             # the rain barrel
    footing(lo, 4, CW - 5, 89, CH - 1)
    g, P, dy = shell(lo, 97)
    ye = 58 + dy + 3
    yr = ye - 46
    underside(g, P + 6, P + CW - 7, ye + 1, 5)
    roof3d(g, P + 1, P + CW - 2, yr, ye, 'slate', hip=8, seed=22)
    chimney(g, P + 14, yr - 8, yr + 14)
    g = ink(g, 'K')
    return g



def cottage_slate_b(night=False):
    """The same field stone and slates, told apart from cottage_slate from the street: an arched
    red door, a wide window of three panes with red shutters to the west, a small square one
    with a flower box to the east, the chimney at the east end and the rain barrel at the east
    corner."""
    lo = grid(CW, CH)
    cx = CW // 2
    stone(lo, 6, 58, CW - 7, 88, seed=27)
    door(lo, cx, 88, w=12, h=26, arch=True, leaf='R', dark='r')
    window(lo, 13, 68, 15, 9, night, shutters=('R', 'r'), panes=3)
    window(lo, 55, 70, 8, 7, night, box=True, panes=1)
    barrel(lo, CW - 15, 87)                                       # the rain barrel at the east corner
    footing(lo, 4, CW - 5, 89, CH - 1)
    g, P, dy = shell(lo, 97)
    ye = 58 + dy + 3
    yr = ye - 46
    underside(g, P + 6, P + CW - 7, ye + 1, 5)
    roof3d(g, P + 1, P + CW - 2, yr, ye, 'slate', hip=12, seed=28)
    chimney(g, P + 58, yr - 8, yr + 14)
    g = ink(g, 'K')
    return g

def cottage_tile(night=False):
    """Plaster over a stone ground floor under red tiles, and a woodshed against the west end."""
    lo = grid(CW, CH)
    cx = CW // 2
    plaster(lo, 18, 56, CW - 7, 72, posts=(18, CW - 9), rails=(56,))
    stone(lo, 18, 73, CW - 7, 88, seed=25)
    door(lo, cx, 88, w=12, h=26, arch=False)
    window(lo, 21, 63, 9, 7, night)                               # clear of the taller door
    window(lo, 54, 63, 10, 7, night)
    window(lo, 56, 78, 10, 6, night, panes=2)
    for y in range(62, 89):                                       # the woodshed's open front, stacked with logs
        for x in range(4, 18):
            lo[y][x] = 'K'
    post(lo, 2, 62, 88)
    for row in range(4):
        for i in range(3 - (row % 2)):
            lx, ly = 7 + i * 4 + (row % 2) * 2, 86 - row * 4
            rect(lo, lx - 1, ly - 1, lx + 1, ly + 1, lambda x, y: 'n' if (x, y) == (lx, ly) else 'U')
            put(lo, lx + 1, ly + 1, 'u')
    footing(lo, 2, CW - 5, 89, CH - 1)
    g, P, dy = shell(lo, 97)
    ye = 56 + dy + 3
    yr = ye - 46
    underside(g, P + 18, P + CW - 7, ye + 1, 5)
    roof3d(g, P + 13, P + CW - 2, yr, ye, 'tile', hip=10, seed=24)
    chimney(g, P + 58, yr - 8, yr + 14)
    underside(g, P + 4, P + 17, 64 + dy, 4)                       # the woodshed's lean-to of tiles
    roof3d(g, P + 1, P + 21, 50 + dy, 63 + dy, 'tile', seed=26)
    g = ink(g, 'K')
    return g


# ---- the homes: small houses where people live ----------------------------------------------

def home_long(night=False):
    """A long low home under thatch, five tiles across, two rows back: two small windows either
    side of the door, a chimney at the end."""
    lo = grid(80, 40)
    plaster(lo, 6, 4, 73, 33, posts=(6, 24, 54, 71), rails=(4, 32))   # eaves up, roof shallower:
    door(lo, 40, 33, w=12, h=24, arch=False)                          # the same height in all
    for wx in (12, 58):
        window(lo, wx, 18, 10, 8, night, box=True)
    footing(lo, 4, 75, 34, 39)
    g, P, dy = shell(lo, 84)
    ye = 4 + dy + 3
    yr = ye - 36
    underside(g, 6, 73, ye + 1, 5)
    roof3d(g, 1, 78, yr, ye, 'thatch', hip=16, seed=31)
    chimney(g, 60, yr - 8, yr + 12)
    return ink(g, 'K')


def home_tall(night=False):
    """A narrow home of two floors, three tiles across, two rows back: field stone below with
    the door, plaster and a window above, a steep slate roof."""
    lo = grid(48, 64)
    plaster(lo, 6, 4, 41, 28, posts=(6, 39), rails=(4, 27))
    window(lo, 18, 10, 12, 10, night, shutters=('V', 'Q'))
    stone(lo, 6, 29, 41, 57, seed=32)
    door(lo, 24, 57, w=12, h=26)
    window(lo, 9, 37, 6, 8, night, panes=1)
    footing(lo, 4, 43, 58, 63)
    g, P, dy = shell(lo, 104)
    ye = 4 + dy + 3
    yr = ye - 40
    underside(g, 6, 41, ye + 1, 5)
    roof3d(g, 1, 46, yr, ye, 'slate', hip=10, seed=33)
    chimney(g, 32, yr - 7, yr + 12)
    return ink(g, 'K')


def home_porch(night=False):
    """A small home under red tiles, three tiles across, two rows back, with a little gabled
    hood over the door on two posts."""
    lo = grid(48, 50)
    plaster(lo, 6, 8, 41, 43, posts=(6, 39), rails=(8, 42))
    door(lo, 24, 43, w=10, h=24, arch=False, leaf='G', dark='g')
    window(lo, 8, 24, 5, 7, night, panes=1, box=True)
    window(lo, 35, 24, 4, 7, night, panes=1)
    for px in (14, 31):                                           # the hood's posts
        post(lo, px, 18, 43)
    footing(lo, 4, 43, 44, 49)
    g, P, dy = shell(lo, 90)
    ye = 8 + dy + 3
    yr = ye - 42
    underside(g, 6, 41, ye + 1, 5)
    roof3d(g, 1, 46, yr, ye, 'tile', hip=10, seed=34)
    chimney(g, 8, yr - 7, yr + 12)
    hy = 18 + dy                                                  # the hood over the door
    gable(g, 24, hy - 8, hy, 12, 'tile', depth=5)
    underside(g, 15, 33, hy + 1, 3)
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
        one('cottage_slate_b', cottage_slate_b, 'The stone cottage under slates with an arched red door, told apart from cottage_slate.'),
        one('cottage_tile', cottage_tile, 'A cottage under red tiles with a woodshed, whole: five tiles across, two rows back.'),
        one('home_long', home_long, 'A long low home under thatch, whole: five tiles across, two rows back.'),
        one('home_tall', home_tall, 'A narrow home of two floors under slate, whole: three tiles across, two rows back.'),
        one('home_porch', home_porch, 'A small home under red tiles with a hood over the door: three tiles across, two rows back.'),
    ]
