"""The hero by class: 24x26 figures built from layered parts (hair, face, armour, cloth, weapon).
A dark line goes where a front part meets a back one, light comes from the top left, and the
outer outline is drawn last. Hair (u U n), skin (k s S) and the player's colour (b B c) keep the
hero's recolour keys. Front (down_0) and back (up_0) views for now."""
from common import bayer, sprite_text

RAMPS = {
    'hair': 'uUUUn', 'skin': 'sSSSS', 'neck': 'k', 'steel': '2334', 'cloth': 'bBBBc', 'leather': 'ryyy',
    'trousers': '12', 'mail': '234', 'gold': 'yYY', 'grip': 'r',
}


LEG_PARTS = {'legs', 'boots'}
ARM_PARTS = {'arm', 'sleeve'}
HAND_PARTS = {'glove', 'hand', 'fist'}
HEM_PARTS = {'robe'}


def posed(name, rows, up):
    """One side of a mirrored part, moved for a walk frame. `up`: this side's foot is raised
    (its arm swings back, the hand a pixel lower); otherwise the arm swings forward."""
    if name in LEG_PARTS:
        out = [(y - 2, a, b) for (y, a, b) in rows] if up else rows
        if up and name == 'boots':                    # the raised foot: a narrower sole
            low = max(y for (y, a, b) in out)
            out = [(y, a + 1 if y == low else a, b) for (y, a, b) in out]
        return out
    if name in ARM_PARTS:
        low = max(y for (y, a, b) in rows)
        if up:                                        # the arm swings back: a pixel longer
            return rows + [(low + 1, a, b) for (y, a, b) in rows if y == low]
        return [r for r in rows if r[0] != low]       # forward: a pixel shorter
    if name in HAND_PARTS:
        return [(y + (1 if up else -1), a, b) for (y, a, b) in rows]
    if name in HEM_PARTS and up:                      # the hem follows the raised knee
        low = max(y for (y, a, b) in rows)
        return [(y, a + 1 if y >= 23 else a, b) for (y, a, b) in rows if y != low or b - a < 2] + \
            [(low, a + 2, b) for (y, a, b) in rows if y == low and b - a >= 2]
    return rows


class Fig:
    def __init__(s, w, h, step=0, back=False):
        """step 0: standing; 1: the left foot up (the right one seen from the back); 3: the
        other foot."""
        s.w, s.h = w, h
        s.step, s.back = step, back
        s.key = [['.'] * w for _ in range(h)]
        s.z = [[-1] * w for _ in range(h)]
        s.part = [[None] * w for _ in range(h)]

    def spans(s, name, z, ramp, rows, sym=True, light=0.0, flat=None, box=None):
        """rows: [(y, x0, x1)] on the left half; mirrored if sym."""
        if sym and s.step and name in LEG_PARTS | ARM_PARTS | HAND_PARTS | HEM_PARTS:
            # each side moves on its own, under the light of the standing figure
            cells = [(x, y) for (y, a, b) in rows for x in range(a, b + 1)]
            cells += [(s.w - 1 - x, y) for (x, y) in cells]
            xs = [c[0] for c in cells]; ys = [c[1] for c in cells]
            box = box or (min(xs), max(xs), min(ys), max(ys))
            left_up = (s.step == 1) != s.back
            for side, up in (('l', left_up), ('r', not left_up)):
                moved = posed(name, rows, up)
                if side == 'r':
                    moved = [(y, s.w - 1 - b, s.w - 1 - a) for (y, a, b) in moved]
                s.spans(name, z, ramp, moved, sym=False, light=light, flat=flat, box=box)
            return
        cells = []
        for (y, x0, x1) in rows:
            for x in range(x0, x1 + 1):
                cells.append((x, y))
                if sym:
                    cells.append((s.w - 1 - x, y))
        s.fill(name, z, ramp, cells, light, flat, box)

    def fill(s, name, z, ramp, cells, light=0.0, flat=None, box=None):
        """Shade the cells from the top left of their bounding box, or of `box` (x0, x1, y0, y1)
        when two calls must share one light, as the two legs of a walk frame do."""
        if not cells:
            return
        xs = [c[0] for c in cells]; ys = [c[1] for c in cells]
        x0, x1, y0, y1 = box or (min(xs), max(xs), min(ys), max(ys))
        r = RAMPS[ramp]
        for (x, y) in cells:
            if not (0 <= x < s.w and 0 <= y < s.h) or z < s.z[y][x]:
                continue
            fx = (x - x0) / max(1, x1 - x0); fy = (y - y0) / max(1, y1 - y0)
            v = 1 - 0.65 * fx - 0.35 * fy + light + (bayer(x, y) - .5) * .25
            i = max(0, min(len(r) - 1, int(v * len(r))))
            s.key[y][x] = flat if flat else r[i]
            s.z[y][x] = z
            s.part[y][x] = name

    def px(s, x, y, c, z=99, name='detail'):
        if 0 <= x < s.w and 0 <= y < s.h:
            s.key[y][x] = c; s.z[y][x] = z; s.part[y][x] = name

    def lines(s, skip=()):
        """K on the back pixel wherever two parts meet."""
        out = [r[:] for r in s.key]
        for y in range(s.h):
            for x in range(s.w):
                a = s.part[y][x]
                if a is None or a == 'detail':
                    continue
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    nx, ny = x + dx, y + dy
                    if 0 <= nx < s.w and 0 <= ny < s.h:
                        b = s.part[ny][nx]
                        if b and b != a and b != 'detail' and s.z[ny][nx] > s.z[y][x] \
                                and (a, b) not in skip and (b, a) not in skip:
                            out[y][x] = 'K'
                            break
        s.key = out

    def outer(s):
        out = [r[:] for r in s.key]
        for y in range(s.h):
            for x in range(s.w):
                if s.key[y][x] != '.':
                    continue
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    nx, ny = x + dx, y + dy
                    if 0 <= nx < s.w and 0 <= ny < s.h and s.key[ny][nx] != '.':
                        out[y][x] = 'K'
                        break
        s.key = out
        return s.key


def line(x0, y0, x1, y1):
    n = max(abs(x1 - x0), abs(y1 - y0))
    return [(round(x0 + (x1 - x0) * t / n), round(y0 + (y1 - y0) * t / n)) for t in range(n + 1)]


def mirror_rows(rows):
    """Spans of the left half moved to the right half."""
    return [(y, 23 - x1, 23 - x0) for (y, x0, x1) in rows]


LEG = [(y, 9, 10) for y in range(19, 23)]
BOOT = [(22, 9, 10), (23, 8, 10), (24, 8, 10), (25, 7, 10)]
ARM = [(y, 6, 7) for y in range(12, 18)]
GLOVE = [(17, 6, 7), (18, 6, 7), (19, 6, 7)]


def lift(rows, dy, floor=None):
    """Rows moved up by dy, cut at `floor` (rows at or below it dropped)."""
    return [(y - dy, a, b) for (y, a, b) in rows if floor is None or y - dy < floor]


def walk_limbs(f, step, legs=('trousers', 'leather'), arms=('mail', 'leather'), back=False):
    """Legs and arms for a walk frame. step 0: standing; 1: the left foot up, the right arm
    forward; 3: the other way. Seen from the back the sides swap, so the same step reads as the
    same moment of the walk."""
    up_left = step == 1
    up_right = step == 3
    if back:
        up_left, up_right = up_right, up_left
    for side, up in (('l', up_left), ('r', up_right)):
        put = (lambda r: r) if side == 'l' else mirror_rows
        leg = lift(LEG, 2, 22) if up else LEG
        # the raised foot is seen from above a little: its sole is narrower
        boot = [(y, a + (1 if y == 23 else 0), b) for (y, a, b) in lift(BOOT, 2)] if up else BOOT
        f.spans('legs', 3, legs[0], put(leg), sym=False, box=(9, 14, 19, 22))
        f.spans('boots', 4, legs[1], put(boot), sym=False, light=.2, box=(7, 16, 22, 25))
        # the arm on the side of the raised foot swings back (it goes down a pixel, it is
        # longer), the other one forward (shorter)
        swing = 0 if step == 0 else (-1 if up else 1)
        arm = [(y, a, b) for (y, a, b) in ARM if y < 18 - swing]
        glove = [(y - swing, a, b) for (y, a, b) in GLOVE]
        if arms:
            f.spans('arm', 8, arms[0], put(arm), sym=False, box=(6, 17, 12, 17))
            f.spans('glove', 9, arms[1], put(glove), sym=False, light=.2, box=(6, 17, 17, 19))


def warrior(step=0):
    f = Fig(24, 26)
    blade = []
    for (x, y) in line(17, 8, 3, 23):
        blade += [(x, y), (x + 1, y)]
    f.fill('blade', 0, 'steel', blade, light=.2)
    gd = line(15, 8, 21, 6)
    f.fill('guard', 1, 'gold', gd + [(x, y + 1) for (x, y) in gd])
    f.fill('grip', 1, 'grip', line(18, 6, 20, 2) + [(x + 1, y) for (x, y) in line(18, 6, 20, 2)])
    f.fill('pommel', 2, 'gold', [(20, 0), (21, 0), (20, 1), (21, 1)], light=.3)
    walk_limbs(f, step)
    f.spans('skirt', 5, 'cloth', [(17, 8, 11), (18, 8, 11), (19, 8, 11), (20, 8, 10)], light=.1)
    f.spans('torso', 6, 'steel', [(10, 9, 11), (11, 9, 11), (12, 9, 11), (13, 9, 11), (14, 9, 11)], light=.15)
    f.spans('tunic', 6, 'cloth', [(15, 9, 11)], light=.1)
    f.spans('belt', 7, 'leather', [(16, 9, 11)], light=.1)
    f.spans('pauldron', 10, 'steel', [(10, 5, 7), (11, 5, 7), (12, 5, 7), (13, 6, 7)], light=.25)
    f.spans('neck', 11, 'neck', [(10, 11, 11)], light=-.6)
    f.spans('face', 12, 'skin', [(5, 8, 11), (6, 7, 11), (7, 7, 11), (8, 8, 11), (9, 9, 11)], light=.35)
    f.spans('hair', 13, 'hair', [(1, 9, 11), (2, 7, 11), (3, 6, 11), (4, 5, 11), (5, 5, 7), (6, 5, 6),
                                 (7, 5, 6), (8, 6, 6)], light=.1)
    for (x, y) in [(10, 0), (13, 0), (8, 1), (15, 1), (5, 3), (18, 3), (4, 5), (19, 5), (5, 7), (18, 7)]:
        f.fill('hair', 13, 'hair', [(x, y)], light=.1)
    for (x, y) in [(9, 5), (10, 5), (12, 5), (13, 5), (15, 5)]:
        f.fill('hair', 13, 'hair', [(x, y)], light=.1)
    f.lines(skip={('face', 'neck'), ('face', 'hair'), ('torso', 'tunic'), ('tunic', 'belt'), ('blade', 'guard'),
                  ('guard', 'grip'), ('grip', 'pommel'), ('legs', 'boots')})
    for y in range(f.h):
        for x in range(f.w):
            if f.part[y][x] == 'hair' and any(0 <= y + dy < f.h and 0 <= x + dx < f.w and f.part[y + dy][x + dx] == 'face'
                                              for dx, dy in ((1, 0), (-1, 0), (0, 1))):
                f.key[y][x] = 'u'
            if f.part[y][x] == 'arm' and f.key[y][x] != 'K':
                f.key[y][x] = '3' if (x + y) % 2 else '2'
    for (x, y) in [(9, 6), (9, 7), (14, 6), (14, 7)]:
        f.px(x, y, 'K')
    f.px(11, 16, 'Y'); f.px(12, 16, 'Y')
    for (x, y) in line(16, 10, 8, 15):
        if f.part[y][x] in ('torso', 'tunic'):
            f.px(x, y, 'y')
    f.px(11, 11, '5'); f.px(10, 12, '5'); f.px(6, 10, '5'); f.px(5, 11, '5')
    return f.outer()


RAMPS.update({'white': '345WW', 'green': 'gGGh', 'wood': 'ryyy', 'crystal': 'tTCC', 'bandage': '45WW',
              'dark': '1122', 'pack': 'ryyY', 'gold2': 'yYYL'})
SKIP = {('face', 'neck'), ('face', 'hair'), ('torso', 'tunic'), ('tunic', 'belt'), ('legs', 'boots'),
        ('blade', 'guard'), ('guard', 'grip'), ('grip', 'pommel'), ('staff', 'orb'), ('hood', 'hoodin')}
EYES = [(9, 6), (9, 7), (14, 6), (14, 7)]
FACE = [(5, 8, 11), (6, 7, 11), (7, 7, 11), (8, 8, 11), (9, 9, 11)]
HAIR = [(1, 9, 11), (2, 7, 11), (3, 6, 11), (4, 5, 11), (5, 5, 7), (6, 5, 6), (7, 5, 6), (8, 6, 6)]
SPIKES = [(10, 0), (13, 0), (8, 1), (15, 1), (5, 3), (18, 3), (4, 5), (19, 5), (5, 7), (18, 7)]
FRINGE = [(9, 5), (10, 5), (12, 5), (13, 5), (15, 5)]


def head(f, hair=True, spikes=True):
    f.spans('neck', 11, 'neck', [(10, 11, 11)], light=-.6)
    f.spans('face', 12, 'skin', FACE, light=.35)
    if hair:
        f.spans('hair', 13, 'hair', HAIR, light=.1)
        for p in (SPIKES if spikes else []) + FRINGE:
            f.fill('hair', 13, 'hair', [p], light=.1)


def legs(f, boots='leather', trousers='trousers'):
    f.spans('legs', 3, trousers, [(y, 9, 10) for y in range(19, 23)])
    f.spans('boots', 4, boots, [(22, 9, 10), (23, 8, 10), (24, 8, 10), (25, 7, 10)], light=.2)


def finish(f, extra=()):
    f.lines(skip=SKIP | set(extra))
    for y in range(f.h):
        for x in range(f.w):
            if f.part[y][x] == 'hair' and any(0 <= y + dy < f.h and 0 <= x + dx < f.w and f.part[y + dy][x + dx] == 'face'
                                              for dx, dy in ((1, 0), (-1, 0), (0, 1))):
                f.key[y][x] = 'u'
            if f.part[y][x] == 'arm' and f.key[y][x] != 'K':
                f.key[y][x] = '3' if (x + y) % 2 else '2'
    for (x, y) in EYES:
        f.px(x, y, 'K')


def mage(step=0):
    f = Fig(24, 26, step)
    # staff in the left hand (viewer's left), a rune crystal on top
    f.fill('staff', 0, 'wood', [(3, y) for y in range(5, 26)])
    f.fill('orb', 1, 'crystal', [(2, 2), (3, 2), (4, 2), (2, 3), (3, 3), (4, 3), (3, 1), (3, 4)], light=.3)
    # long robe to the feet, wide at the hem
    f.spans('robe', 5, 'cloth', [(y, 8, 11) for y in range(10, 22)] + [(22, 7, 11), (23, 7, 11), (24, 6, 11), (25, 6, 11)], light=.1)
    f.spans('belt', 7, 'gold', [(16, 9, 11)], light=.2)
    f.spans('sleeve', 8, 'cloth', [(11, 6, 7), (12, 5, 7), (13, 5, 7), (14, 5, 7), (15, 4, 7), (16, 4, 7)], light=.2)
    f.spans('hand', 9, 'skin', [(17, 5, 6)], light=.3)
    head(f, spikes=False)
    # the hood over the hair
    f.spans('hood', 14, 'cloth', [(0, 9, 11), (1, 7, 11), (2, 6, 11), (3, 5, 11), (4, 5, 9), (5, 4, 7), (6, 4, 6),
                                  (7, 4, 6), (8, 4, 6), (9, 5, 7)], light=.2)
    f.fill('hood', 14, 'cloth', [(11, 0), (12, 0)], light=.2)
    finish(f, [('hood', 'hair')])
    f.px(11, 16, 'Y'); f.px(12, 16, 'Y'); f.px(3, 2, 'C')
    return f.outer()


def priest(step=0):
    f = Fig(24, 26, step)
    # mace in the right hand
    f.fill('staff', 0, 'wood', [(20, y) for y in range(13, 20)])
    f.fill('orb', 1, 'steel', [(19, 10), (20, 10), (21, 10), (19, 11), (20, 11), (21, 11), (19, 12), (20, 12), (21, 12),
                               (20, 9), (18, 11), (22, 11)], light=.3)
    f.spans('robe', 5, 'white', [(y, 8, 11) for y in range(10, 22)] + [(22, 7, 11), (23, 7, 11), (24, 7, 11), (25, 7, 11)], light=.2)
    f.spans('stole', 6, 'cloth', [(y, 10, 11) for y in range(10, 24)], light=.1)
    f.spans('belt', 7, 'gold', [(16, 9, 11)], light=.2)
    f.spans('sleeve', 8, 'white', [(11, 6, 7), (12, 6, 7), (13, 5, 7), (14, 5, 7), (15, 5, 7), (16, 5, 7)], light=.3)
    f.spans('hand', 9, 'skin', [(17, 6, 6)], light=.3)
    head(f, spikes=False)
    finish(f, [('robe', 'stole'), ('stole', 'belt')])
    f.px(11, 12, 'Y'); f.px(12, 12, 'Y'); f.px(11, 13, 'Y'); f.px(12, 13, 'Y')     # a small sun on the stole
    for x in range(8, 16):
        f.px(x, 3, 'Y') if f.part[3][x] == 'hair' else None                        # a thin circlet
    return f.outer()


def thief(step=0):
    f = Fig(24, 26, step)
    legs(f, boots='dark', trousers='dark')
    f.spans('torso', 6, 'leather', [(y, 9, 11) for y in range(10, 16)], light=.2)
    f.spans('tunic', 6, 'cloth', [(15, 9, 11), (17, 9, 11), (18, 9, 11)], light=.1)
    f.spans('belt', 7, 'dark', [(16, 9, 11)], light=.1)
    f.spans('sleeve', 8, 'dark', [(y, 7, 7) for y in range(12, 17)], light=.2)
    f.spans('hand', 9, 'leather', [(17, 7, 7)], light=.2)
    # daggers on both hips
    for x0 in (6, 17):
        f.fill('blade', 10, 'steel', [(x0, 17), (x0, 18), (x0, 19)], light=.3)
        f.fill('guard', 10, 'gold', [(x0 - 1, 16), (x0, 16), (x0 + 1, 16)])
    head(f)
    # a scarf in the player's colour up to the nose, a short dark cowl on the shoulders
    f.spans('scarf', 14, 'cloth', [(8, 8, 11), (9, 8, 11), (10, 8, 11), (11, 9, 11)], light=.2)
    f.spans('cowl', 13, 'dark', [(10, 6, 8), (11, 6, 8), (12, 7, 8)], light=.3)
    f.fill('scarf', 14, 'cloth', [(15, 11), (16, 12), (16, 13)], light=0)
    finish(f, [('torso', 'cowl')])
    return f.outer()


def peddler(step=0):
    f = Fig(24, 26, step)
    # a tall pack on the back, a rolled blanket on top
    f.spans('pack', 0, 'pack', [(y, 2, 11) for y in range(4, 16)], light=.2)
    f.spans('roll', 1, 'cloth', [(1, 3, 11), (2, 2, 11), (3, 2, 11)], light=.2)
    legs(f)
    f.spans('torso', 6, 'leather', [(y, 9, 11) for y in range(10, 16)], light=.3)
    f.spans('tunic', 6, 'white', [(y, 10, 11) for y in range(10, 15)], light=.2)
    f.spans('skirt', 5, 'leather', [(17, 8, 11), (18, 8, 11), (19, 8, 11)], light=.2)
    f.spans('belt', 7, 'dark', [(16, 8, 11)], light=.1)
    f.spans('sleeve', 8, 'cloth', [(y, 7, 7) for y in range(11, 16)] + [(11, 6, 6)], light=.2)
    f.spans('hand', 9, 'skin', [(16, 7, 7)], light=.3)
    f.fill('purse', 10, 'gold2', [(15, 17), (16, 17), (15, 18), (16, 18), (15, 19)], light=.3)
    head(f, spikes=False)
    # strap of the pack
    finish(f)
    for y in range(10, 16):
        f.px(8, y, 'r'); f.px(15, y, 'r')
    for y in range(5, 15, 3):                         # buckles on the pack
        if f.key[y][3] != 'K':
            f.px(3, y, 'Y'); f.px(20, y, 'Y')
    return f.outer()


def brawler(step=0):
    f = Fig(24, 26, step)
    f.spans('legs', 3, 'white', [(y, 8, 10) for y in range(18, 23)], light=-.1)
    f.spans('boots', 4, 'dark', [(23, 8, 10), (24, 8, 10), (25, 7, 10)], light=.2)
    f.spans('torso', 6, 'cloth', [(y, 9, 11) for y in range(11, 16)], light=.2)
    f.spans('chest', 7, 'skin', [(10, 10, 11), (11, 11, 11)], light=.3)
    f.spans('belt', 7, 'dark', [(16, 8, 11), (17, 8, 11)], light=.1)
    f.spans('arm', 8, 'skin', [(10, 7, 8), (11, 6, 8), (12, 6, 7), (13, 6, 7), (14, 6, 7), (15, 6, 7)], light=.3)
    f.spans('fist', 9, 'bandage', [(16, 5, 7), (17, 5, 7), (18, 5, 7)], light=.2)
    head(f)
    # a headband in the player's colour, its tails in the wind
    f.spans('band', 14, 'cloth', [(4, 5, 11)], light=.1)
    f.fill('band', 14, 'cloth', [(19, 4), (20, 5), (21, 5), (20, 6), (21, 7)], light=0)
    finish(f, [('arm', 'chest')])
    for y in range(f.h):
        for x in range(f.w):
            if f.part[y][x] == 'arm' and f.key[y][x] != 'K':
                f.key[y][x] = 's' if x > 11 else 'S'
    return f.outer()


def ranger(step=0):
    f = Fig(24, 26, step)
    # bow on the back, from the right shoulder to the left hip; a quiver of arrows
    bow = line(19, 2, 21, 8) + line(21, 8, 21, 14) + line(21, 14, 18, 20)
    f.fill('bow', 0, 'wood', bow + [(x - 1, y) for (x, y) in bow], light=.2)
    f.fill('string', 0, 'white', [(18, y) for y in range(3, 20)], light=.2)
    f.fill('quiver', 1, 'leather', [(4, y) for y in range(2, 11)] + [(5, y) for y in range(2, 11)], light=.2)
    for x in (3, 4, 5, 6):
        f.px(x, 1, 'W' if x % 2 else 'R', z=1, name='quiver')
    legs(f)
    f.spans('tunic', 6, 'cloth', [(y, 9, 11) for y in range(10, 20)], light=.1)
    f.spans('belt', 7, 'leather', [(16, 9, 11)], light=.1)
    # a green cloak over the shoulders
    f.spans('cloak', 8, 'green', [(10, 7, 9), (11, 6, 8), (12, 6, 8), (13, 6, 8), (14, 6, 8), (15, 6, 8),
                                  (16, 6, 8), (17, 6, 8), (18, 7, 8)], light=.2)
    f.spans('hand', 9, 'leather', [(18, 9, 9)], light=.2)
    head(f, spikes=False)
    f.spans('hood', 14, 'green', [(8, 5, 6), (9, 5, 7), (10, 6, 7)], light=.2)
    finish(f, [('cloak', 'hood')])
    f.px(11, 10, 'Y'); f.px(12, 10, 'Y')        # cloak clasp
    return f.outer()


def paladin(step=0):
    f = Fig(24, 26, step)
    f.spans('legs', 3, 'steel', [(y, 9, 10) for y in range(19, 23)], light=.3)
    f.spans('boots', 4, 'steel', [(22, 9, 10), (23, 8, 10), (24, 8, 10), (25, 7, 10)], light=.2)
    f.spans('skirt', 5, 'cloth', [(17, 8, 11), (18, 8, 11), (19, 8, 11), (20, 9, 11)], light=.1)
    f.spans('torso', 6, 'steel', [(y, 9, 11) for y in range(10, 16)], light=.4)
    f.spans('belt', 7, 'gold', [(16, 9, 11)], light=.2)
    f.spans('arm', 8, 'steel', [(y, 7, 7) for y in range(12, 17)], light=.4)
    f.spans('pauldron', 10, 'steel', [(10, 5, 8), (11, 5, 8), (12, 6, 8)], light=.45)
    # sword at the hip, shield on the left arm (viewer's right)
    f.fill('blade', 9, 'steel', [(6, y) for y in range(17, 24)], light=.4)
    f.fill('guard', 9, 'gold', [(5, 16), (6, 16), (7, 16)])
    shield = [(x, y) for y in range(12, 22) for x in range(15, 21)
              if not ((y >= 19 and (x - 15 < y - 18 or 20 - x < y - 18)))]
    f.fill('shield', 12, 'cloth', shield, light=.2)
    head(f)
    finish(f)
    for (x, y) in shield:                         # gold rim and a cross
        if (x in (15, 20) or y == 12) and f.key[y][x] != 'K':
            f.px(x, y, 'Y')
    for (x, y) in [(17, 14), (18, 14), (16, 15), (19, 15), (16, 16), (19, 16), (17, 17), (18, 17)]:
        f.px(x, y, 'Y')                               # a gold diamond
    f.px(17, 15, 'L'); f.px(18, 16, 'y')
    f.px(10, 11, '5'); f.px(6, 10, 'W')
    return f.outer()



# ---------- back views (up_0): what is carried on the back now covers the body, and sides swap ----------
HAIR_BACK = [(1, 9, 11), (2, 7, 11), (3, 6, 11), (4, 5, 11), (5, 5, 11), (6, 5, 11), (7, 5, 11), (8, 6, 11),
             (9, 7, 11)]


def head_back(f, spikes=True):
    f.spans('neck', 11, 'neck', [(10, 10, 11)], light=-.6)
    f.spans('hair', 13, 'hair', HAIR_BACK, light=.2)
    for p in (SPIKES if spikes else []):
        f.fill('hair', 13, 'hair', [p], light=.1)
    for (x, y) in [(8, 4), (11, 3), (14, 5), (10, 7), (15, 7)]:     # a few strands
        f.fill('hair', 13, 'hair', [(x, y)], flat='u')


def finish_back(f, extra=()):
    f.lines(skip=SKIP | set(extra))
    for y in range(f.h):
        for x in range(f.w):
            if f.part[y][x] == 'arm' and f.key[y][x] != 'K':
                f.key[y][x] = '3' if (x + y) % 2 else '2'


def warrior_back(step=0):
    f = Fig(24, 26)
    walk_limbs(f, step, back=True)
    f.spans('skirt', 5, 'cloth', [(17, 8, 11), (18, 8, 11), (19, 8, 11), (20, 8, 11)], light=.1)
    f.spans('torso', 6, 'steel', [(y, 9, 11) for y in range(10, 16)], light=0)
    f.spans('belt', 7, 'leather', [(16, 9, 11)], light=.1)
    f.spans('pauldron', 10, 'steel', [(10, 5, 7), (11, 5, 7), (12, 5, 7), (13, 6, 7)], light=.25)
    head_back(f)
    blade = []
    for (x, y) in line(6, 8, 19, 23):
        blade += [(x, y), (x + 1, y)]
    f.fill('blade', 12, 'steel', blade, light=.3)
    gd = line(8, 8, 2, 6)
    f.fill('guard', 14, 'gold', gd + [(x, y + 1) for (x, y) in gd])
    f.fill('grip', 14, 'grip', line(5, 6, 3, 2) + [(x - 1, y) for (x, y) in line(5, 6, 3, 2)])
    f.fill('pommel', 14, 'gold', [(2, 0), (3, 0), (2, 1), (3, 1)], light=.3)
    finish_back(f)
    return f.outer()


def mage_back(step=0):
    f = Fig(24, 26, step, back=True)
    f.fill('staff', 0, 'wood', [(20, y) for y in range(5, 26)])
    f.fill('orb', 1, 'crystal', [(19, 2), (20, 2), (21, 2), (19, 3), (20, 3), (21, 3), (20, 1), (20, 4)], light=.3)
    f.spans('robe', 5, 'cloth', [(y, 8, 11) for y in range(10, 22)] + [(22, 7, 11), (23, 7, 11), (24, 6, 11), (25, 6, 11)], light=0)
    f.spans('belt', 7, 'gold', [(16, 9, 11)], light=.2)
    f.spans('sleeve', 8, 'cloth', [(11, 6, 7), (12, 5, 7), (13, 5, 7), (14, 5, 7), (15, 4, 7), (16, 4, 7)], light=.2)
    f.spans('hand', 9, 'skin', [(17, 5, 6)], light=.3)
    f.spans('hood', 14, 'cloth', [(0, 9, 11), (1, 7, 11), (2, 6, 11), (3, 5, 11), (4, 5, 11), (5, 4, 11), (6, 4, 11),
                                  (7, 4, 11), (8, 4, 11), (9, 5, 11), (10, 6, 11), (11, 8, 11), (12, 9, 11), (13, 10, 11)],
            light=.1)
    f.fill('hood', 14, 'cloth', [(11, 0), (12, 0)], light=.2)
    finish_back(f)
    f.px(20, 2, 'C')
    return f.outer()


def priest_back(step=0):
    f = Fig(24, 26, step, back=True)
    f.fill('staff', 0, 'wood', [(3, y) for y in range(13, 20)])
    f.fill('orb', 1, 'steel', [(2, 10), (3, 10), (4, 10), (2, 11), (3, 11), (4, 11), (2, 12), (3, 12), (4, 12),
                               (3, 9), (1, 11), (5, 11)], light=.3)
    f.spans('robe', 5, 'white', [(y, 8, 11) for y in range(10, 22)] + [(22, 7, 11), (23, 7, 11), (24, 7, 11), (25, 7, 11)], light=.1)
    f.spans('belt', 7, 'gold', [(16, 9, 11)], light=.2)
    f.spans('sleeve', 8, 'white', [(11, 6, 7), (12, 6, 7), (13, 5, 7), (14, 5, 7), (15, 5, 7), (16, 5, 7)], light=.3)
    f.spans('hand', 9, 'skin', [(17, 6, 6)], light=.3)
    head_back(f, spikes=False)
    f.spans('hood', 12, 'cloth', [(10, 8, 11), (11, 9, 11)], light=.1)       # the stole falls over the shoulders
    finish_back(f)
    for x in range(5, 19):
        if f.part[3][x] == 'hair' and f.key[3][x] != 'K':
            f.px(x, 3, 'Y')                                                     # the circlet, seen from behind
    return f.outer()


def thief_back(step=0):
    f = Fig(24, 26, step, back=True)
    legs(f, boots='dark', trousers='dark')
    f.spans('torso', 6, 'leather', [(y, 9, 11) for y in range(10, 16)], light=.1)
    f.spans('tunic', 6, 'cloth', [(17, 9, 11), (18, 9, 11)], light=.1)
    f.spans('belt', 7, 'dark', [(16, 9, 11)], light=.1)
    f.spans('sleeve', 8, 'dark', [(y, 7, 7) for y in range(12, 17)], light=.2)
    f.spans('hand', 9, 'leather', [(17, 7, 7)], light=.2)
    for x0 in (6, 17):
        f.fill('blade', 10, 'steel', [(x0, 17), (x0, 18), (x0, 19)], light=.3)
        f.fill('guard', 10, 'gold', [(x0 - 1, 16), (x0, 16), (x0 + 1, 16)])
    head_back(f)
    f.spans('cowl', 14, 'dark', [(9, 7, 11), (10, 6, 11), (11, 6, 11), (12, 7, 9)], light=.2)
    f.fill('scarf', 15, 'cloth', [(11, 8), (12, 8), (10, 9), (13, 9), (12, 10), (13, 11), (12, 12), (13, 13)], light=.1)
    finish_back(f, [('torso', 'cowl')])
    return f.outer()


def peddler_back(step=0):
    f = Fig(24, 26, step, back=True)
    legs(f)
    f.spans('skirt', 5, 'leather', [(17, 8, 11), (18, 8, 11), (19, 8, 11)], light=.2)
    f.spans('torso', 6, 'leather', [(y, 9, 11) for y in range(10, 17)], light=.2)
    f.spans('sleeve', 8, 'cloth', [(y, 7, 7) for y in range(11, 16)] + [(11, 6, 6)], light=.2)
    f.spans('hand', 9, 'skin', [(16, 7, 7)], light=.3)
    head_back(f, spikes=False)
    f.spans('pack', 14, 'wood', [(y, 5, 11) for y in range(7, 19)], light=.3)
    f.spans('roll', 15, 'cloth', [(5, 5, 11), (6, 4, 11)], light=.2)
    f.spans('flap', 15, 'leather', [(8, 7, 11), (9, 7, 11), (10, 8, 11)], light=.2)
    finish_back(f, [('pack', 'flap')])
    for y in (12, 16):
        f.px(11, y, 'Y'); f.px(12, y, 'Y')
    return f.outer()


def brawler_back(step=0):
    f = Fig(24, 26, step, back=True)
    f.spans('legs', 3, 'white', [(y, 8, 10) for y in range(18, 23)], light=-.1)
    f.spans('boots', 4, 'dark', [(23, 8, 10), (24, 8, 10), (25, 7, 10)], light=.2)
    f.spans('torso', 6, 'cloth', [(y, 9, 11) for y in range(10, 16)], light=.1)
    f.spans('belt', 7, 'dark', [(16, 8, 11), (17, 8, 11)], light=.1)
    f.fill('belt', 7, 'dark', [(13, 18), (14, 19), (13, 20)], light=0)                # the sash knot hangs
    f.spans('arm', 8, 'skin', [(10, 7, 8), (11, 6, 8), (12, 6, 7), (13, 6, 7), (14, 6, 7), (15, 6, 7)], light=.3)
    f.spans('fist', 9, 'bandage', [(16, 5, 7), (17, 5, 7), (18, 5, 7)], light=.2)
    head_back(f)
    f.spans('band', 14, 'cloth', [(4, 5, 11)], light=.1)
    f.fill('band', 14, 'cloth', [(11, 5), (12, 5), (11, 6), (12, 7), (13, 8), (11, 7), (10, 8), (10, 9)], light=0)
    finish_back(f)
    for y in range(f.h):
        for x in range(f.w):
            if f.part[y][x] == 'arm' and f.key[y][x] != 'K':
                f.key[y][x] = 's' if x > 11 else 'S'
    return f.outer()


def ranger_back(step=0):
    f = Fig(24, 26, step, back=True)
    legs(f)
    f.spans('cloak', 8, 'green', [(10, 6, 11), (11, 5, 11)] + [(y, 6, 11) for y in range(12, 21)] + [(21, 7, 11)],
            light=.1)
    f.spans('hand', 9, 'leather', [(18, 5, 5)], light=.2)
    head_back(f, spikes=False)
    f.spans('hood', 12, 'green', [(9, 7, 11), (10, 8, 11)], light=0)
    bow = line(4, 2, 2, 8) + line(2, 8, 2, 14) + line(2, 14, 5, 20)
    f.fill('bow', 13, 'wood', bow + [(x + 1, y) for (x, y) in bow], light=.2)
    f.fill('string', 12, 'white', [(5, y) for y in range(3, 20)], light=.2)
    f.fill('quiver', 14, 'leather', [(x, y) for y in range(3, 13) for x in (17, 18)], light=.2)
    for x in (16, 17, 18, 19):
        f.px(x, 2, 'W' if x % 2 else 'R', z=14, name='quiver')
    finish_back(f, [('cloak', 'hood'), ('bow', 'string')])
    return f.outer()


def paladin_back(step=0):
    f = Fig(24, 26, step, back=True)
    f.spans('legs', 3, 'steel', [(y, 9, 10) for y in range(19, 23)], light=.3)
    f.spans('boots', 4, 'steel', [(22, 9, 10), (23, 8, 10), (24, 8, 10), (25, 7, 10)], light=.2)
    f.spans('torso', 6, 'steel', [(y, 9, 11) for y in range(10, 16)], light=.3)
    f.spans('arm', 8, 'steel', [(y, 7, 7) for y in range(12, 17)], light=.4)
    f.fill('blade', 9, 'steel', [(17, y) for y in range(17, 24)], light=.4)
    f.fill('guard', 9, 'gold', [(16, 16), (17, 16), (18, 16)])
    f.spans('cape', 9, 'cloth', [(y, 8, 11) for y in range(11, 22)] + [(22, 9, 11)], light=0)
    f.spans('pauldron', 10, 'steel', [(10, 5, 8), (11, 5, 8), (12, 6, 8)], light=.45)
    shield = [(x, y) for y in range(12, 22) for x in range(3, 9)
              if not ((y >= 19 and (x - 3 < y - 18 or 8 - x < y - 18)))]
    f.fill('shield', 12, 'leather', shield, light=.2)
    head_back(f)
    finish_back(f, [('cape', 'torso')])
    for (x, y) in shield:
        if (x in (3, 8) or y == 12) and f.key[y][x] != 'K':
            f.px(x, y, '3')                                                    # the steel rim, from behind
    for y in (14, 18):
        for x in range(4, 8):
            f.px(x, y, 'r')                                                    # the straps
    return f.outer()


CLASSES = {'warrior': warrior, 'mage': mage, 'priest': priest, 'thief': thief, 'merchant': peddler,
           'martial_artist': brawler, 'ranger': ranger, 'paladin': paladin}


BACKS = {'warrior': warrior_back, 'mage': mage_back, 'priest': priest_back, 'thief': thief_back,
         'merchant': peddler_back, 'martial_artist': brawler_back, 'ranger': ranger_back, 'paladin': paladin_back}


# ---------- seen from the side, facing left (right is the mirror) ----------

def side_legs(f, step, legs=('trousers', 'leather')):
    """Two legs in profile. step 0: together; 1: the near leg forward, the far one back;
    3: the other way round. The far leg is drawn darker and behind."""
    stand = ([(y, 9, 10) for y in range(19, 23)], [(22, 9, 10), (23, 8, 10), (24, 7, 10), (25, 6, 10)])
    stand_far = ([(y, 12, 13) for y in range(19, 23)], [(22, 12, 13), (23, 12, 13), (24, 11, 13), (25, 10, 13)])
    front = ([(19, 9, 10), (20, 8, 9), (21, 7, 8), (22, 6, 7)], [(22, 6, 7), (23, 5, 7), (24, 4, 7), (25, 3, 7)])
    rear = ([(19, 12, 13), (20, 13, 14), (21, 14, 15), (22, 14, 15)], [(22, 14, 16), (23, 14, 16), (24, 13, 16), (25, 13, 15)])
    near, far = {0: (stand, stand_far), 1: (front, rear), 3: (rear, front)}[step]
    f.spans('farleg', 1, legs[0], far[0], sym=False, light=-.35)
    f.spans('farboot', 2, legs[1], far[1], sym=False, flat='y')
    f.spans('legs', 3, legs[0], near[0], sym=False)
    f.spans('boots', 4, legs[1], near[1], sym=False, light=.2)


def side_arm(f, step, arms=('mail', 'leather'), names=('arm', 'glove')):
    """The near arm, swinging against the near leg."""
    arm = {0: [(y, 11, 12) for y in range(13, 17)],
           1: [(13, 11, 12), (14, 12, 13), (15, 12, 13), (16, 13, 14)],
           3: [(13, 11, 12), (14, 10, 11), (15, 10, 11), (16, 9, 10)]}[step]
    glove = {0: [(17, 11, 12), (18, 11, 12), (19, 11, 12)],
             1: [(17, 13, 15), (18, 13, 15)],
             3: [(17, 8, 10), (18, 8, 10)]}[step]
    f.spans(names[0], 8, arms[0], arm, sym=False)
    f.spans(names[1], 9, arms[1], glove, sym=False, light=.2)


SIDE_FACE = [(4, 6, 10), (5, 5, 11), (6, 5, 11), (7, 5, 11), (8, 6, 11), (9, 7, 10)]
SIDE_HAIR = [(0, 8, 14), (1, 6, 16), (2, 5, 17), (3, 4, 17), (4, 4, 17), (5, 11, 18), (6, 12, 18),
             (7, 12, 18), (8, 12, 17), (9, 12, 16)]
SIDE_FRINGE = [(4, 5), (5, 4), (5, 6), (4, 8), (5, 9)]
SIDE_SPIKES = [(9, 0), (12, 0), (16, 1), (18, 3), (19, 5), (19, 7), (3, 3)]


def side_head(f, spikes=True):
    f.spans('neck', 11, 'neck', [(10, 8, 9)], sym=False, light=-.6)
    f.spans('face', 12, 'skin', SIDE_FACE, sym=False, light=.35)
    f.spans('hair', 13, 'hair', SIDE_HAIR, sym=False, light=.15)
    for p in SIDE_FRINGE + (SIDE_SPIKES if spikes else []):
        f.fill('hair', 13, 'hair', [p], light=.1)
    f.fill('ear', 14, 'skin', [(12, 6), (12, 7)], light=-.2)


def finish_side(f, extra=()):
    f.lines(skip=SKIP | {('face', 'ear'), ('hair', 'ear'), ('farleg', 'farboot'), ('torso', 'belt')} | set(extra))
    for y in range(f.h):
        for x in range(f.w):
            if f.part[y][x] == 'hair' and any(0 <= y + dy < f.h and 0 <= x + dx < f.w and f.part[y + dy][x + dx] == 'face'
                                              for dx, dy in ((1, 0), (-1, 0), (0, 1))):
                f.key[y][x] = 'u'
            if f.part[y][x] == 'arm' and f.key[y][x] != 'K':
                f.key[y][x] = '3' if (x + y) % 2 else '2'
    f.px(7, 6, 'K')
    f.px(7, 7, 'K')
    f.px(12, 7, 'k')


def warrior_side(step=0):
    f = Fig(24, 26)
    # the sword on the back: the hilt stands up behind the head, the blade runs down the back
    f.fill('blade', 0, 'steel', [(x, y) for (x, y) in line(17, 7, 16, 21)] + [(x + 1, y) for (x, y) in line(17, 7, 16, 21)],
           light=.3)
    f.fill('guard', 15, 'gold', [(15, 6), (16, 6), (17, 6), (18, 6), (19, 6)])
    f.fill('grip', 15, 'grip', [(18, 3), (18, 4), (18, 5), (19, 3), (19, 4), (19, 5)])
    f.fill('pommel', 15, 'gold', [(19, 1), (20, 1), (19, 2), (20, 2)], light=.3)
    side_legs(f, step)
    f.spans('skirt', 5, 'cloth', [(17, 7, 14), (18, 7, 14), (19, 7, 15), (20, 7, 15)], sym=False, light=.1)
    f.spans('torso', 6, 'steel', [(y, 8, 14) for y in range(10, 15)], sym=False, light=.15)
    f.spans('tunic', 6, 'cloth', [(15, 8, 14)], sym=False, light=.1)
    f.spans('belt', 7, 'leather', [(16, 8, 14)], sym=False, light=.1)
    side_arm(f, step)
    f.spans('pauldron', 10, 'steel', [(10, 11, 13), (11, 10, 14), (12, 10, 14), (13, 11, 13)], sym=False, light=.3)
    side_head(f)
    finish_side(f)
    f.px(8, 16, 'Y')
    return f.outer()


def side_robe(f, step, ramp, light=.1):
    """A long robe in profile; the hem swings with the stride."""
    hem = {0: [(22, 7, 15), (23, 7, 15), (24, 6, 16), (25, 6, 16)],
           1: [(22, 6, 15), (23, 5, 15), (24, 4, 15), (25, 4, 14)],
           3: [(22, 7, 16), (23, 7, 17), (24, 7, 17), (25, 8, 18)]}[step]
    f.spans('robe', 5, ramp, [(y, 8, 14) for y in range(10, 22)] + hem, sym=False, light=light)


def mage_side(step=0):
    f = Fig(24, 26)
    # the staff held out in front, the rune crystal on top
    f.fill('staff', 10, 'wood', [(3, y) for y in range(5, 26)])
    f.fill('orb', 15, 'crystal', [(2, 2), (3, 2), (4, 2), (2, 3), (3, 3), (4, 3), (3, 1), (3, 4)], light=.3)
    side_robe(f, step, 'cloth')
    f.spans('belt', 7, 'gold', [(16, 8, 14)], sym=False, light=.2)
    f.spans('sleeve', 8, 'cloth', [(11, 10, 13), (12, 9, 12), (13, 8, 11), (14, 6, 10), (15, 5, 8)], sym=False, light=.2)
    f.spans('hand', 12, 'skin', [(15, 3, 4), (16, 3, 4)], sym=False, light=.3)
    side_head(f, spikes=False)
    f.spans('hood', 14, 'cloth', [(0, 8, 14), (1, 6, 16), (2, 5, 17), (3, 4, 17), (4, 4, 5), (4, 11, 17), (5, 12, 18),
                                  (6, 13, 18), (7, 13, 18), (8, 12, 18), (9, 12, 17), (10, 11, 16)], sym=False, light=.2)
    f.fill('hood', 14, 'cloth', [(15, 0), (16, 0), (18, 1)], light=.2)
    finish_side(f, [('hood', 'hair'), ('hood', 'ear')])
    f.px(3, 2, 'C')
    return f.outer()


def priest_side(step=0):
    f = Fig(24, 26)
    side_robe(f, step, 'white', light=.2)
    f.spans('stole', 6, 'cloth', [(y, 8, 8) for y in range(10, 23)], sym=False, light=.1)
    f.spans('belt', 7, 'gold', [(16, 8, 14)], sym=False, light=.2)
    # the mace held up in front, like the mage's staff
    f.fill('staff', 10, 'wood', [(3, y) for y in range(11, 19)])
    f.fill('orb', 15, 'steel', [(2, 8), (3, 8), (4, 8), (2, 9), (3, 9), (4, 9), (2, 10), (3, 10), (4, 10), (3, 7), (1, 9), (5, 9)],
           light=.3)
    f.spans('sleeve', 8, 'white', [(11, 10, 13), (12, 9, 12), (13, 8, 11), (14, 6, 10), (15, 5, 8)], sym=False, light=.3)
    f.spans('hand', 12, 'skin', [(15, 3, 4), (16, 3, 4)], sym=False, light=.3)
    side_head(f, spikes=False)
    finish_side(f, [('robe', 'stole'), ('stole', 'belt')])
    f.px(8, 12, 'Y')                                     # the sun on the stole
    for x in range(4, 18):
        if f.part[3][x] == 'hair' and f.key[3][x] != 'K':
            f.px(x, 3, 'Y')                              # the circlet
    return f.outer()


def thief_side(step=0):
    f = Fig(24, 26)
    f.fill('blade', 4, 'steel', [(16, 17), (16, 18), (16, 19)], light=.3)       # the far dagger
    f.fill('guard', 4, 'gold', [(15, 16), (16, 16), (17, 16)])
    side_legs(f, step, legs=('dark', 'dark'))
    f.spans('tunic', 5, 'cloth', [(17, 8, 14), (18, 8, 14)], sym=False, light=.1)
    f.spans('torso', 6, 'leather', [(y, 8, 14) for y in range(10, 16)], sym=False, light=.2)
    f.spans('belt', 7, 'dark', [(16, 8, 14)], sym=False, light=.1)
    side_arm(f, step, arms=('dark', 'leather'), names=('sleeve', 'hand'))
    f.fill('blade', 10, 'steel', [(7, 17), (7, 18), (7, 19)], light=.3)         # the near dagger
    f.fill('guard', 10, 'gold', [(6, 16), (7, 16), (8, 16)])
    side_head(f)
    f.spans('scarf', 14, 'cloth', [(8, 5, 11), (9, 6, 11), (10, 8, 12)], sym=False, light=.2)
    f.spans('cowl', 13, 'dark', [(10, 13, 14), (11, 12, 15), (12, 13, 15)], sym=False, light=.3)
    f.fill('scarf', 14, 'cloth', [(13, 11), (14, 12), (15, 13)], light=0)       # its tail behind
    finish_side(f, [('torso', 'cowl'), ('face', 'scarf')])
    return f.outer()


def peddler_side(step=0):
    f = Fig(24, 26)
    side_legs(f, step)
    f.spans('skirt', 5, 'leather', [(17, 7, 14), (18, 7, 14), (19, 7, 14)], sym=False, light=.2)
    f.spans('torso', 6, 'leather', [(y, 8, 14) for y in range(10, 16)], sym=False, light=.3)
    f.spans('tunic', 6, 'white', [(y, 8, 9) for y in range(10, 15)], sym=False, light=.2)
    f.spans('belt', 7, 'dark', [(16, 7, 14)], sym=False, light=.1)
    f.fill('purse', 10, 'gold2', [(6, 17), (7, 17), (6, 18), (7, 18), (6, 19)], light=.3)
    side_arm(f, step, arms=('cloth', 'skin'), names=('sleeve', 'hand'))
    # the tall pack on the back, a rolled blanket on top
    f.spans('pack', 12, 'pack', [(y, 15, 21) for y in range(4, 18)], sym=False, light=.2)
    f.spans('roll', 13, 'cloth', [(1, 15, 21), (2, 14, 22), (3, 14, 22)], sym=False, light=.2)
    side_head(f, spikes=False)
    finish_side(f)
    for y in range(10, 16):
        if f.part[y][13] == 'torso':
            f.px(13, y, 'r')                             # the strap
    for y in (7, 11, 15):
        f.px(21, y, 'Y')                                 # buckles
    return f.outer()


def brawler_side(step=0):
    f = Fig(24, 26)
    side_legs(f, step, legs=('white', 'dark'))
    f.spans('torso', 6, 'cloth', [(y, 8, 14) for y in range(11, 16)], sym=False, light=.2)
    f.spans('chest', 7, 'skin', [(10, 8, 10), (11, 8, 9)], sym=False, light=.3)
    f.spans('belt', 7, 'dark', [(16, 7, 15), (17, 7, 15)], sym=False, light=.1)
    f.fill('belt', 7, 'dark', [(16, 18), (17, 19)], light=0)                    # the sash end
    side_arm(f, step, arms=('skin', 'bandage'), names=('arm', 'fist'))
    side_head(f)
    f.spans('band', 14, 'cloth', [(4, 4, 17)], sym=False, light=.1)
    f.fill('band', 14, 'cloth', [(18, 4), (19, 5), (20, 5), (21, 6), (20, 6), (22, 7)], light=0)
    finish_side(f, [('arm', 'chest')])
    for y in range(f.h):
        for x in range(f.w):
            if f.part[y][x] == 'arm' and f.key[y][x] != 'K':
                f.key[y][x] = 'S' if (x + y) % 3 else 's'
    return f.outer()


def ranger_side(step=0):
    f = Fig(24, 26)
    # the bow and the quiver on the back, the cloak behind
    bow = line(18, 2, 20, 9) + line(20, 9, 19, 15) + line(19, 15, 16, 20)
    f.fill('bow', 0, 'wood', bow, light=.2)
    f.fill('string', 0, 'white', line(18, 3, 16, 19), light=.2)
    f.fill('quiver', 1, 'leather', [(x, y) for y in range(3, 12) for x in (16, 17)], light=.2)
    for x in (15, 16, 17, 18):
        f.px(x, 2, 'W' if x % 2 else 'R', z=1, name='quiver')
    f.spans('cape', 2, 'green', [(y, 12, 16) for y in range(10, 21)] + [(21, 13, 17)], sym=False, light=0)
    side_legs(f, step)
    f.spans('tunic', 6, 'cloth', [(y, 8, 13) for y in range(10, 20)], sym=False, light=.1)
    f.spans('belt', 7, 'leather', [(16, 8, 13)], sym=False, light=.1)
    side_arm(f, step, arms=('green', 'leather'), names=('sleeve', 'hand'))
    side_head(f, spikes=False)
    f.spans('hood', 14, 'green', [(9, 12, 16), (10, 11, 16)], sym=False, light=.2)
    finish_side(f, [('cape', 'hood'), ('bow', 'string'), ('quiver', 'cape')])
    f.px(11, 11, 'Y')                                    # cloak clasp
    return f.outer()


def paladin_side(step=0):
    f = Fig(24, 26)
    f.spans('cape', 0, 'cloth', [(y, 13, 16) for y in range(11, 22)] + [(22, 14, 16)], sym=False, light=0)
    f.fill('guard', 1, 'gold', [(15, 16), (16, 16), (17, 16)])                  # the sword at the far hip
    f.fill('blade', 1, 'steel', [(16, 17), (16, 18), (16, 19), (16, 20), (16, 21)], light=.4)
    side_legs(f, step, legs=('steel', 'steel'))
    f.spans('skirt', 5, 'cloth', [(17, 7, 13), (18, 7, 13), (19, 7, 14), (20, 8, 14)], sym=False, light=.1)
    f.spans('torso', 6, 'steel', [(y, 8, 13) for y in range(10, 16)], sym=False, light=.4)
    f.spans('belt', 7, 'gold', [(16, 8, 13)], sym=False, light=.2)
    f.spans('pauldron', 10, 'steel', [(10, 10, 12), (11, 9, 13), (12, 10, 13)], sym=False, light=.45)
    # the shield on the near arm, held still
    shield = [(x, y) for y in range(12, 22) for x in range(5, 11)
              if not (y >= 19 and (x - 5 < y - 18 or 10 - x < y - 18))]
    f.fill('shield', 12, 'cloth', shield, light=.2)
    side_head(f)
    finish_side(f, [('cape', 'torso')])
    for (x, y) in shield:
        if (x in (5, 10) or y == 12) and f.key[y][x] != 'K':
            f.px(x, y, 'Y')
    for (x, y) in [(7, 14), (8, 14), (6, 15), (9, 15), (6, 16), (9, 16), (7, 17), (8, 17)]:
        f.px(x, y, 'Y')
    f.px(7, 15, 'L'); f.px(8, 16, 'y')
    return f.outer()


SIDES = {'mage': mage_side, 'priest': priest_side, 'thief': thief_side, 'merchant': peddler_side,
         'martial_artist': brawler_side, 'ranger': ranger_side, 'paladin': paladin_side}


def breathe(g):
    """The idle frame: everything above the waist one pixel lower, as the hero breathes out."""
    out = [r[:] for r in g]
    for y in range(17, 0, -1):
        out[y] = g[y - 1][:]
    out[0] = ['.'] * len(g[0])
    return out


def warrior_frames():
    """Every frame of the Warrior's game sprite, by name. _2 is left out: the engine uses _0."""
    out = {}
    for d, make in (('down', warrior), ('up', warrior_back), ('left', warrior_side)):
        out[f'{d}_0'], out[f'{d}_1'], out[f'{d}_3'] = make(0), make(1), make(3)
        out[f'{d}_idle_0'], out[f'{d}_idle_1'] = out[f'{d}_0'], breathe(out[f'{d}_0'])
    return out


def class_frames(cid):
    """Every frame of a class's game sprite, the same set as the Warrior's."""
    if cid == 'warrior':
        return warrior_frames()
    out = {}
    for d, make in (('down', CLASSES[cid]), ('up', BACKS[cid]), ('left', SIDES[cid])):
        out[f'{d}_0'], out[f'{d}_1'], out[f'{d}_3'] = make(0), make(1), make(3)
        out[f'{d}_idle_0'], out[f'{d}_idle_1'] = out[f'{d}_0'], breathe(out[f'{d}_0'])
    return out


CLASS_FILE = 'assets/sprites/characters/classes.sprite'


def sprites():
    """The class sprites for the game, 24x26; right is the mirror of left."""
    out = []
    for cid in CLASSES:
        frames = class_frames(cid)
        text = sprite_text(f'hero_{cid}', 24, 26, list(frames.items()),
                           f'The {cid.replace("_", " ")}: walk in four steps (_2 is _0), idle breathing.\n'
                           'Hair u U n, skin k s S and cloth b B c take the player\'s colours.')
        for name in frames:
            if name.startswith('left_'):
                text += f'frame right_{name[5:]} = mirror {name}\n'
        out.append((CLASS_FILE, text))
    return out


def figures(view='down'):
    table = CLASSES if view == 'down' else BACKS
    return {cid: make() for cid, make in table.items()}
