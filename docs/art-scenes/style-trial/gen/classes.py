"""All eight classes, front view, 24x26, body one tile wide. Same layered parts as the Warrior.
Player colour (cloth b B c), hair (u U n) and skin (k s S) recolour as on the hero."""
import sys
from parts import Fig, line, RAMPS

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


if __name__ == '__main__':
    import parts, tomllib
    from PIL import Image, ImageDraw, ImageFont
    PAL = {c['key']: c['hex'] for c in tomllib.load(open(sys.argv[1], 'rb'))['color']}
    figs = [('Warrior', parts.warrior_slim()), ('Mage', mage()), ('Priest', priest()), ('Thief', thief()),
            ('Peddler', peddler()), ('Brawler', brawler()), ('Ranger', ranger()), ('Paladin', paladin())]
    for n, g in figs:
        open(f'class_{n.lower()}.txt', 'w').write('\n'.join(''.join(r) for r in g) + '\n')
    S = 8; cw = 24 * S + 16
    img = Image.new('RGB', (cw * 4 + 16, (26 * S + 44) * 2 + 10), '#86b552')
    d = ImageDraw.Draw(img)
    font = ImageFont.truetype('/System/Library/Fonts/Menlo.ttc', 20)
    for i, (n, g) in enumerate(figs):
        ox, oy = 12 + (i % 4) * cw, 8 + (i // 4) * (26 * S + 44)
        d.text((ox, oy), n, fill='#14101c', font=font)
        for y, r in enumerate(g):
            for x, c in enumerate(r):
                if c != '.':
                    d.rectangle([ox + x * S, oy + 30 + y * S, ox + x * S + S - 1, oy + 30 + y * S + S - 1], fill=PAL[c])
    img.save('classes.png'); print(img.size)
    base = Image.open('/private/tmp/claude-501/s/843566171967/scratchpad/style/d6/000.png').convert('RGB')
    im = base.crop((300, 380, 1300, 720)).copy(); d = ImageDraw.Draw(im, 'RGBA')
    for i, (n, g) in enumerate(figs):
        fx, fy = 150 + i * 100, 300 - (i % 2) * 30
        d.ellipse([fx - 30, fy - 8, fx + 30, fy + 6], fill=(20, 16, 28, 80))
        for y, r in enumerate(g):
            for x, c in enumerate(r):
                if c != '.':
                    X = fx - 48 + x * 4; Y = fy - 104 + y * 4
                    d.rectangle([X, Y, X + 3, Y + 3], fill=PAL[c])
    im.save('classes-scene.png'); print(im.size)
