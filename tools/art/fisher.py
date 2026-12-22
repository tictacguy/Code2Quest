"""lakefolk_fisher_rod (tools/art/fisher.py, written by the reedholm group): the Reedholm fisherwoman (CAST['lakefolk_fisher']) fishing from the dock.

The figure is the same woman, drawn by people.py from the same head, body, legs and keys. The
sprite is 52x26: the figure stands in the middle 20 columns with her feet on the bottom row but
one, as every person does, so the engine, which centres a sprite on its cell, puts her on her
own cell. The 16 columns on each side reach one cell over: when she faces west the rod leans
out over the water on the west side, its line falling to a float on the water one cell over,
and the east side stays empty. right_* are the mirror of left_*.

Frames: walk down/up/left/right _0 _1 _3 (the rod carried upright in her hand), down_idle and
up_idle (breathing, rod carried), left_idle_0 and _1 (fishing: in _1 the rod tip is pulled down
by a tug, the float dips a pixel and rings spread on the water), right_idle as their mirror, and
sleep (asleep on her back as people.py lays them, the rod on the boards beside her)."""
from common import sprite_text
import people as P

NPCS = 'assets/sprites/characters/npcs.sprite'

W, H = 52, 26
OX, OY = (W - P.W) // 2, H - P.H        # the 20x22 figure's top left on the wide canvas
LINE = P.LINE
# A reed-cane rod (the sand keys of the lakefolk's reed belts) with the outline ink under it, a
# cork grip, a steel reel; a pale grey line; a red and white float; the water's own light ring key.
ROD, TIP, CORK, REEL, FLOAT_TOP, FLOAT_LOW, CAST_LINE, RING = 'E', 'e', 'n', '3', 'R', 'W', '5', 'D'

BASE = P.CAST['lakefolk_fisher']


def person(extra):
    return dict(BASE, over=BASE['over'] + extra)


def widen(rows):
    """A 20x22 frame on the wide canvas, feet kept on the bottom row but one."""
    g = [['.'] * W for _ in range(H)]
    for y, r in enumerate(rows):
        for x, c in enumerate(r):
            if c != '.':
                g[OY + y][OX + x] = c
    return g


def text(g):
    return [''.join(r) for r in g]


def quad(p0, p1, p2, n=64):
    """A quadratic curve as a one pixel line: 8-connected, no corner pixels, no repeats."""
    pts = []
    for i in range(n + 1):
        t = i / n
        x = (1 - t) ** 2 * p0[0] + 2 * (1 - t) * t * p1[0] + t * t * p2[0]
        y = (1 - t) ** 2 * p0[1] + 2 * (1 - t) * t * p1[1] + t * t * p2[1]
        p = (round(x), round(y))
        if not pts or pts[-1] != p:
            pts.append(p)
    # drop the elbow of any L (a pixel whose neighbours touch each other diagonally)
    out = []
    for i, p in enumerate(pts):
        if out and i + 1 < len(pts):
            a, b = out[-1], pts[i + 1]
            if abs(a[0] - b[0]) == 1 and abs(a[1] - b[1]) == 1:
                continue
        out.append(p)
    return out


def put(g, px):
    for (x, y), c in px.items():
        if 0 <= x < W and 0 <= y < H:
            g[y][x] = c


def put_rod(g, px):
    """The rod and its fittings, with the outline ink on the empty pixel under each one: a full
    outline would make a diagonal rod three pixels thick and heavy as a spear, while the ink
    underneath keeps it slim and still lifts the light cane off planks and water alike."""
    put(g, px)
    for (x, y) in px:
        if y + 1 < H and g[y + 1][x] == '.':
            g[y + 1][x] = LINE


def rod_px(p0, p1, p2, tip=4):
    """A rod from p0 (the hand) bending through p1 to p2, the last pixels a shade darker."""
    pts = quad(p0, p1, p2)[1:]
    return {p: TIP if i >= len(pts) - tip else ROD for i, p in enumerate(pts)}


# ---- fishing, facing west -------------------------------------------------------------------

# Her near arm, which people.py hangs at her side, bends at the elbow and comes forward at belt
# height: two skin pixels are her two hands on the grip in front of her waist.
ARM_FORWARD = {(8, 16): 'I', (7, 16): 'I', (6, 16): 's', (5, 16): 's'}


def fishing_left(tug):
    """Facing west, rod over the water. tug=1 is the second beat: the tip bends down two pixels,
    the float is pulled under by one and rings spread."""
    fig = P.compose(person([(4, 'left', ARM_FORWARD)]), 'left', 0)
    g = widen(fig)
    hand = (OX + 5, OY + 16)
    tip = (5, 14) if tug else (5, 12)
    px = rod_px(hand, (11, 12) if tug else (11, 13), tip)
    # the cork butt runs back under her hands to the hip, the reel hangs just in front of them
    px[(hand[0] + 2, hand[1] + 1)] = CORK
    px[(hand[0] - 1, hand[1])] = REEL
    put_rod(g, px)
    # the line, from the tip to the float on the water one cell west
    water = 21
    fx = 5
    if not tug:     # riding high: a red cap over a white belly at the water line, rings close in
        flt = P.rows_at(fx - 2, water - 2, ['..' + FLOAT_TOP + '..', '.' + FLOAT_TOP * 3 + '.',
                                            RING + FLOAT_LOW * 3 + RING])
    else:           # pulled under by a pixel: the white is gone, the rings spread
        flt = P.rows_at(fx - 3, water - 1, ['...' + FLOAT_TOP + '...', RING + '.' + FLOAT_TOP * 3 + '.' + RING])
    top = min(y for _, y in flt)
    for p in P.line(tip[0], tip[1] + 1, fx, top - 1):
        if g[p[1]][p[0]] in '.' + LINE:
            g[p[1]][p[0]] = CAST_LINE
    put(g, flt)
    return text(g)


# Carrying the rod (walking and standing about): from the front it rises from her right hand
# (the viewer's left), leaning out past her head, cork and reel at her fist; from behind it is
# the same, mirrored; from the side it leans back behind her shoulder, the figure drawn over it.
HAND_DOWN = (OX + 4, OY + 16)


def carried_front():
    x, y = HAND_DOWN
    tx, ty = x - 12, y - 16
    px = rod_px((x, y), (x - 7, y - 9), (tx, ty))
    px.update({(x, y + 1): CORK, (x + 1, y + 1): REEL})
    return px


def carried_side():
    """Behind her: drawn first, the figure over it."""
    x, y = OX + 12, OY + 18
    return rod_px((x, y), (x + 5, y - 9), (x + 11, y - 15))


def with_rod(rows, px, behind=False):
    g = widen(rows)
    if behind:
        back = [['.'] * W for _ in range(H)]
        put_rod(back, px)
        g = [[c if c != '.' else b for c, b in zip(r, rb)] for r, rb in zip(g, back)]
    else:
        put_rod(g, px)
    return text(g)


def mirror(rows):
    return [r[::-1] for r in rows]


def flip_px(px):
    return {(W - 1 - x, y): c for (x, y), c in px.items()}


def sleeping(down):
    """Asleep on her back as people.py lays everyone down, the rod on the boards in front of her."""
    g = widen(P.sleep(down))
    y = H - 1
    px = rod_px((OX, y), (OX + 10, y), (OX + 20, y))
    px.update({(OX - 2, y): CORK, (OX - 1, y): CORK, (OX, y): ROD, (OX + 1, y - 1): REEL})
    put_rod(g, px)
    return text(g)


def fisher_rod_frames():
    """[(frame name, rows)] for the sprite, every frame 52x26."""
    out = {}
    base = P.frames(BASE)
    front, side = carried_front(), carried_side()
    for name, rows in base.items():
        view = name.split('_')[0]
        if view == 'down':
            out[name] = with_rod(rows, front)
        elif view == 'up':
            out[name] = with_rod(rows, flip_px(front))
        else:
            out[name] = with_rod(rows, side, behind=True)
    out['left_idle_0'] = fishing_left(0)
    out['left_idle_1'] = fishing_left(1)
    for name in list(out):
        if name.startswith('left_'):
            out['right_' + name[5:]] = mirror(out[name])
    out['sleep'] = sleeping(base['down_0'])
    order = [f'{v}_{s}' for v in ('down', 'up', 'left', 'right') for s in (0, 1, 3)] + \
            [f'{v}_idle_{i}' for v in ('down', 'up', 'left', 'right') for i in (0, 1)] + ['sleep']
    return [(n, out[n]) for n in order]


def sprite():
    """The sprite block for npcs.sprite; right_* are written as mirrors of left_*."""
    frames = [(n, g) for n, g in fisher_rod_frames() if not n.startswith('right_')]
    text = sprite_text('lakefolk_fisher_rod', W, H, frames,
                       'lakefolk_fisher_rod: the fisherwoman of Reedholm with her rod, 52x26 so the rod\n'
                       'reaches one cell over the water. Face her west or east: left_idle and right_idle fish,\n'
                       'the float on the water one cell over; the other frames carry the rod. Asleep (sleep).\n'
                       'From tools/art/fisher.py.')
    for n, _ in frames:
        if n.startswith('left_'):
            text += f'frame right_{n[5:]} = mirror {n}\n'
    return (NPCS, text)
