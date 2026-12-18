"""Hero built from layered parts: inner outlines where a front part meets a back part,
light from the top left, the outer outline last."""
import sys
sys.path.insert(0, '../style')
from lib import bayer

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


def warrior_24x32():
    f = Fig(24, 32)
    # greatsword on the back: hilt over the right shoulder, the tip out past the left knee
    blade = []
    for (x, y) in line(17, 10, 3, 29):
        blade += [(x, y), (x + 1, y)]
    f.fill('blade', 0, 'steel', blade, light=.2)
    f.fill('guard', 1, 'gold', [(x, y) for (x, y) in line(15, 10, 21, 8)] + [(x, y + 1) for (x, y) in line(15, 10, 21, 8)])
    f.fill('grip', 1, 'grip', line(18, 8, 20, 3) + [(x + 1, y) for (x, y) in line(18, 8, 20, 3)])
    f.fill('pommel', 2, 'gold', [(20, 1), (21, 1), (20, 2), (21, 2)], light=.3)
    # legs and boots
    f.spans('legs', 3, 'trousers', [(y, 9, 10) for y in range(24, 28)])
    f.spans('boots', 4, 'leather', [(27, 9, 10), (28, 8, 10), (29, 8, 10), (30, 7, 10)], light=.2)
    # skirt of the tabard, open in the middle
    f.spans('skirt', 5, 'cloth', [(y, 8, 11) for y in range(20, 25)] + [(25, 8, 10)], light=.1)
    # torso: chest plate over a cloth tunic
    f.spans('torso', 6, 'steel', [(13, 9, 11), (14, 8, 11), (15, 8, 11), (16, 8, 11), (17, 8, 11), (18, 9, 11)], light=.15)
    f.spans('tunic', 6, 'cloth', [(19, 8, 11)], light=.1)
    f.spans('belt', 7, 'leather', [(20, 8, 11)], light=.1)
    # arms in mail, then gauntlets
    f.spans('arm', 8, 'mail', [(y, 5, 6) for y in range(15, 22)])
    f.spans('glove', 9, 'leather', [(21, 5, 6), (22, 5, 6), (23, 5, 6), (24, 5, 6)], light=.2)
    # pauldrons
    f.spans('pauldron', 10, 'steel', [(13, 4, 7), (14, 3, 7), (15, 3, 7), (16, 4, 7)], light=.25)
    # neck, face, hair
    f.spans('neck', 11, 'neck', [(12, 11, 11)], light=-.6)
    f.spans('face', 12, 'skin', [(6, 8, 11), (7, 7, 11), (8, 7, 11), (9, 7, 11), (10, 8, 11), (11, 9, 11)], light=.35)
    f.spans('hair', 13, 'hair',
            [(1, 9, 11), (2, 7, 11), (3, 6, 11), (4, 5, 11), (5, 5, 11), (6, 5, 7), (7, 5, 6), (8, 5, 6),
             (9, 5, 6), (10, 6, 6)], light=.1)
    # spikes and fringe
    for (x, y) in [(10, 0), (13, 0), (8, 1), (15, 1), (4, 3), (19, 3), (4, 5), (19, 5), (4, 8), (19, 8)]:
        f.fill('hair', 13, 'hair', [(x, y)], light=.1)
    for (x, y) in [(9, 6), (10, 6), (12, 6), (13, 6), (15, 6)]:
        f.fill('hair', 13, 'hair', [(x, y)], light=.1)
    f.lines(skip={('face', 'neck'), ('face', 'hair'), ('torso', 'tunic'), ('tunic', 'belt'), ('blade', 'guard'),
                  ('guard', 'grip'), ('grip', 'pommel'), ('legs', 'boots')})
    # eyes, belt buckle, strap to the sword, a ridge on the plate
    for y in range(f.h):            # the hair darkens where it falls on the face
        for x in range(f.w):
            if f.part[y][x] == 'hair' and any(0 <= y + dy < f.h and 0 <= x + dx < f.w and f.part[y + dy][x + dx] == 'face'
                                              for dx, dy in ((1, 0), (-1, 0), (0, 1))):
                f.key[y][x] = 'u'
    for (x, y) in [(9, 8), (9, 9), (14, 8), (14, 9)]:
        f.px(x, y, 'K')
    f.px(11, 20, 'Y'); f.px(12, 20, 'Y')
    for (x, y) in line(16, 13, 8, 19):
        if f.part[y][x] in ('torso', 'tunic'):
            f.px(x, y, 'y')
    f.px(11, 14, '5'); f.px(10, 15, '5'); f.px(5, 13, '5'); f.px(4, 14, '5'); f.px(6, 13, '5')
    for y in range(f.h):
        for x in range(f.w):
            if f.part[y][x] == 'arm' and f.key[y][x] != 'K':
                f.key[y][x] = '3' if (x + y) % 2 else '2'
    return f.outer()


def warrior_16x24():
    f = Fig(16, 24)
    blade = []
    for (x, y) in line(11, 7, 2, 20):
        blade += [(x, y)]
    f.fill('blade', 0, 'steel', blade, light=.3)
    f.fill('guard', 1, 'gold', line(10, 7, 14, 5), light=.2)
    f.fill('grip', 1, 'grip', line(12, 5, 13, 2))
    f.fill('pommel', 2, 'gold', [(13, 1), (14, 1)], light=.3)
    f.spans('legs', 3, 'trousers', [(y, 6, 6) for y in range(17, 20)])
    f.spans('boots', 4, 'leather', [(19, 6, 6), (20, 5, 6), (21, 5, 6), (22, 4, 6)], light=.2)
    f.spans('skirt', 5, 'cloth', [(15, 5, 7), (16, 5, 7), (17, 5, 6)], light=.1)
    f.spans('torso', 6, 'steel', [(10, 5, 7), (11, 5, 7), (12, 5, 7), (13, 6, 7)], light=.15)
    f.spans('belt', 7, 'leather', [(14, 5, 7)], light=.1)
    f.spans('arm', 8, 'mail', [(y, 3, 3) for y in range(11, 15)])
    f.spans('glove', 9, 'leather', [(14, 3, 3), (15, 3, 3), (16, 3, 3)], light=.2)
    f.spans('pauldron', 10, 'steel', [(9, 2, 4), (10, 2, 4), (11, 3, 4)], light=.25)
    f.spans('face', 12, 'skin', [(4, 5, 7), (5, 4, 7), (6, 4, 7), (7, 5, 7), (8, 6, 7)], light=.35)
    f.spans('hair', 13, 'hair', [(1, 5, 7), (2, 4, 7), (3, 3, 7), (4, 3, 4), (5, 3, 3), (6, 3, 3), (7, 3, 4)], light=.1)
    for (x, y) in [(6, 0), (9, 0), (2, 2), (13, 2), (2, 5), (13, 5)]:
        f.fill('hair', 13, 'hair', [(x, y)], light=.1)
    for (x, y) in [(6, 4), (9, 4)]:
        f.fill('hair', 13, 'hair', [(x, y)], light=.1)
    f.lines(skip={('face', 'hair'), ('blade', 'guard'), ('guard', 'grip'), ('grip', 'pommel'), ('legs', 'boots')})
    for y in range(f.h):
        for x in range(f.w):
            if f.part[y][x] == 'hair' and any(0 <= y + dy < f.h and 0 <= x + dx < f.w and f.part[y + dy][x + dx] == 'face'
                                              for dx, dy in ((1, 0), (-1, 0), (0, 1))):
                f.key[y][x] = 'u'
    for (x, y) in [(5, 6), (5, 7), (10, 6), (10, 7)]:
        f.px(x, y, 'K')
    f.px(7, 14, 'Y'); f.px(8, 14, 'Y'); f.px(3, 9, '5'); f.px(7, 10, '5')
    for (x, y) in line(11, 9, 6, 13):
        if f.part[y][x] == 'torso':
            f.px(x, y, 'y')
    return f.outer()


def warrior_24x26():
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
    f.spans('torso', 6, 'steel', [(10, 9, 11), (11, 8, 11), (12, 8, 11), (13, 8, 11), (14, 9, 11)], light=.15)
    f.spans('tunic', 6, 'cloth', [(15, 8, 11)], light=.1)
    f.spans('belt', 7, 'leather', [(16, 8, 11)], light=.1)
    f.spans('arm', 8, 'mail', [(y, 5, 6) for y in range(12, 18)])
    f.spans('glove', 9, 'leather', [(17, 5, 6), (18, 5, 6), (19, 5, 6)], light=.2)
    f.spans('pauldron', 10, 'steel', [(10, 4, 7), (11, 3, 7), (12, 3, 7), (13, 4, 7)], light=.25)
    f.spans('neck', 11, 'neck', [(10, 11, 11)], light=-.6)
    f.spans('face', 12, 'skin', [(5, 8, 11), (6, 7, 11), (7, 7, 11), (8, 8, 11), (9, 9, 11)], light=.35)
    f.spans('hair', 13, 'hair', [(1, 9, 11), (2, 7, 11), (3, 6, 11), (4, 5, 11), (5, 5, 7), (6, 5, 6),
                                 (7, 5, 6), (8, 6, 6)], light=.1)
    for (x, y) in [(10, 0), (13, 0), (8, 1), (15, 1), (4, 3), (19, 3), (4, 5), (19, 5), (4, 7), (19, 7)]:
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
    f.px(11, 11, '5'); f.px(10, 12, '5'); f.px(5, 10, '5'); f.px(4, 11, '5'); f.px(6, 10, '5')
    return f.outer()


def warrior_slim():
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


if __name__ == '__main__':
    from PIL import Image, ImageDraw
    import tomllib
    PAL = {c['key']: c['hex'] for c in tomllib.load(open(sys.argv[1], 'rb'))['color']}
    g = warrior_24x32()
    open('w24x32.txt', 'w').write('\n'.join(''.join(r) for r in g) + '\n')
    open('wslim.txt', 'w').write('\n'.join(''.join(r) for r in warrior_slim()) + '\n')
    open('w24x26.txt', 'w').write('\n'.join(''.join(r) for r in warrior_24x26()) + '\n')
    open('w16x24.txt', 'w').write('\n'.join(''.join(r) for r in warrior_16x24()) + '\n')
    S = 12
    img = Image.new('RGB', (24 * S + 20, 32 * S + 20), '#86b552')
    d = ImageDraw.Draw(img)
    for y, r in enumerate(g):
        for x, c in enumerate(r):
            if c != '.':
                d.rectangle([10 + x * S, 10 + y * S, 10 + x * S + S - 1, 10 + y * S + S - 1], fill=PAL[c])
    img.save('p24.png'); print('ok')
