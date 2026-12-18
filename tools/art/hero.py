"""The hero by class: 24x26 figures built from layered parts (hair, face, armour, cloth, weapon).
A dark line goes where a front part meets a back one, light comes from the top left, and the
outer outline is drawn last. Hair (u U n), skin (k s S) and the player's colour (b B c) keep the
hero's recolour keys. Front (down_0) and back (up_0) views for now."""
from common import bayer

RAMPS = {
    'hair': 'uUUUn', 'skin': 'sSSSS', 'neck': 'k', 'steel': '2334', 'cloth': 'bBBBc', 'leather': 'ryyy',
    'trousers': '12', 'mail': '234', 'gold': 'yYY', 'grip': 'r',
}


class Fig:
    def __init__(s, w, h):
        s.w, s.h = w, h
        s.key = [['.'] * w for _ in range(h)]
        s.z = [[-1] * w for _ in range(h)]
        s.part = [[None] * w for _ in range(h)]

    def spans(s, name, z, ramp, rows, sym=True, light=0.0, flat=None):
        """rows: [(y, x0, x1)] on the left half; mirrored if sym."""
        cells = []
        for (y, x0, x1) in rows:
            for x in range(x0, x1 + 1):
                cells.append((x, y))
                if sym:
                    cells.append((s.w - 1 - x, y))
        s.fill(name, z, ramp, cells, light, flat)

    def fill(s, name, z, ramp, cells, light=0.0, flat=None):
        if not cells:
            return
        xs = [c[0] for c in cells]; ys = [c[1] for c in cells]
        x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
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


def warrior():
    f = Fig(24, 26)
    blade = []
    for (x, y) in line(17, 8, 3, 23):
        blade += [(x, y), (x + 1, y)]
    f.fill('blade', 0, 'steel', blade, light=.2)
    gd = line(15, 8, 21, 6)
    f.fill('guard', 1, 'gold', gd + [(x, y + 1) for (x, y) in gd])
    f.fill('grip', 1, 'grip', line(18, 6, 20, 2) + [(x + 1, y) for (x, y) in line(18, 6, 20, 2)])
    f.fill('pommel', 2, 'gold', [(20, 0), (21, 0), (20, 1), (21, 1)], light=.3)
    f.spans('legs', 3, 'trousers', [(y, 9, 10) for y in range(19, 23)])
    f.spans('boots', 4, 'leather', [(22, 9, 10), (23, 8, 10), (24, 8, 10), (25, 7, 10)], light=.2)
    f.spans('skirt', 5, 'cloth', [(17, 8, 11), (18, 8, 11), (19, 8, 11), (20, 8, 10)], light=.1)
    f.spans('torso', 6, 'steel', [(10, 9, 11), (11, 9, 11), (12, 9, 11), (13, 9, 11), (14, 9, 11)], light=.15)
    f.spans('tunic', 6, 'cloth', [(15, 9, 11)], light=.1)
    f.spans('belt', 7, 'leather', [(16, 9, 11)], light=.1)
    f.spans('arm', 8, 'mail', [(y, 6, 7) for y in range(12, 18)])
    f.spans('glove', 9, 'leather', [(17, 6, 7), (18, 6, 7), (19, 6, 7)], light=.2)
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


def mage():
    f = Fig(24, 26)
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


def priest():
    f = Fig(24, 26)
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


def thief():
    f = Fig(24, 26)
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


def peddler():
    f = Fig(24, 26)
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


def brawler():
    f = Fig(24, 26)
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


def ranger():
    f = Fig(24, 26)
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


def paladin():
    f = Fig(24, 26)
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


def warrior_back():
    f = Fig(24, 26)
    f.spans('legs', 3, 'trousers', [(y, 9, 10) for y in range(19, 23)])
    f.spans('boots', 4, 'leather', [(22, 9, 10), (23, 8, 10), (24, 8, 10), (25, 7, 10)], light=.2)
    f.spans('skirt', 5, 'cloth', [(17, 8, 11), (18, 8, 11), (19, 8, 11), (20, 8, 11)], light=.1)
    f.spans('torso', 6, 'steel', [(y, 9, 11) for y in range(10, 16)], light=0)
    f.spans('belt', 7, 'leather', [(16, 9, 11)], light=.1)
    f.spans('arm', 8, 'mail', [(y, 6, 7) for y in range(12, 18)])
    f.spans('glove', 9, 'leather', [(17, 6, 7), (18, 6, 7), (19, 6, 7)], light=.2)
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


def mage_back():
    f = Fig(24, 26)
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


def priest_back():
    f = Fig(24, 26)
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


def thief_back():
    f = Fig(24, 26)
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


def peddler_back():
    f = Fig(24, 26)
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


def brawler_back():
    f = Fig(24, 26)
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


def ranger_back():
    f = Fig(24, 26)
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


def paladin_back():
    f = Fig(24, 26)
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


def figures(view='down'):
    table = CLASSES if view == 'down' else BACKS
    return {cid: make() for cid, make in table.items()}
