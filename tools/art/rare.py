"""Rare forms of the monsters: the same creature, met once in a long while, with new colours and
something more to it (gilded fur, crystal growths, ember tusks, a crest). Each rare form is drawn
on top of its base sprite, read from the file the base lives in, so it keeps the base's size,
frames and poses. Written whole into assets/sprites/monsters/rare.sprite; the game finds a rare
form as `<id>_rare`."""
import os

from common import ROOT, sprite_text
from shapes import Canvas

WHOLE_FILES = True
RARE = 'assets/sprites/monsters/rare.sprite'
VALE = 'assets/sprites/monsters/vale.sprite'
OPENWORLD = 'assets/sprites/monsters/openworld.sprite'
BOSSES = 'assets/sprites/monsters/bosses.sprite'


# ---------- reading the base ----------

def read(rel, name):
    """(w, h, [(frame, grid)]) of one sprite in a .sprite file, `= mirror` and `= copy` resolved."""
    frames, inside, size, cur = [], False, None, None
    for line in open(os.path.join(ROOT, rel)):
        line = line.rstrip('\n')
        if line.startswith('sprite '):
            if inside:
                break
            inside = line == f'sprite {name}'
            continue
        if not inside or line.startswith('#') or not line:
            continue
        if line.startswith('size '):
            size = tuple(int(v) for v in line.split()[1:3])
        elif line.startswith('frame '):
            parts = line.split()
            if len(parts) > 2:
                src = dict(frames)[parts[4]]
                g = [r[::-1] for r in src] if parts[3] == 'mirror' else [r[:] for r in src]
                frames.append((parts[1], g))
                cur = None
            else:
                cur = []
                frames.append((parts[1], cur))
        elif cur is not None:
            cur.append(list(line))
    assert frames and size, (rel, name)
    return size[0], size[1], frames


# ---------- tools for drawing on a grid ----------

def recolor(g, m, box=None):
    """Swap keys by the map m, inside box (x0, y0, x1, y1, inclusive) or everywhere."""
    x0, y0, x1, y1 = box or (0, 0, len(g[0]) - 1, len(g) - 1)
    for y in range(max(0, y0), min(len(g) - 1, y1) + 1):
        row = g[y]
        for x in range(max(0, x0), min(len(row) - 1, x1) + 1):
            row[x] = m.get(row[x], row[x])


def shift(base, g, box, reach=3):
    """How far the part of `base` inside box moved in g: the (dx, dy) with the fewest differences."""
    x0, y0, x1, y1 = box
    best = None
    for dy in range(-reach, reach + 1):
        for dx in range(-reach, reach + 1):
            bad = 0
            for y in range(y0, y1 + 1):
                for x in range(x0, x1 + 1):
                    yy, xx = y + dy, x + dx
                    k = g[yy][xx] if 0 <= yy < len(g) and 0 <= xx < len(g[0]) else '.'
                    bad += k != base[y][x]
            cost = (bad, abs(dx) + abs(dy))
            if best is None or cost < best[0]:
                best = (cost, (dx, dy))
    return best[1]


def put(g, x, y, k):
    if 0 <= y < len(g) and 0 <= x < len(g[0]):
        g[y][x] = k


def stack(g, draw, ink='K', behind=False):
    """Draw a part on its own sheet, ink its outline and lay it over g (or only into the empty
    pixels of g, when it sits behind the body)."""
    c = Canvas(len(g[0]), len(g))
    draw(c)
    if ink:
        c.outline(ink)
    for y in range(len(g)):
        for x in range(len(g[0])):
            k = c.g[y][x]
            if k != '.' and (not behind or g[y][x] == '.'):
                g[y][x] = k


def stamp(g, x, y, rows, behind=False):
    """Hand-drawn rows; '.' and ' ' leave what is there."""
    for j, r in enumerate(rows):
        for i, k in enumerate(r):
            if k not in '. ' and (not behind or (0 <= y + j < len(g) and 0 <= x + i < len(g[0])
                                                 and g[y + j][x + i] == '.')):
                put(g, x + i, y + j, k)


def taper(c, pts, w0, ramp, w1=1.0):
    """A tapering stroke along the points (horn, tusk, spike), shaded light on the upper left."""
    segs = list(zip(pts, pts[1:]))
    total = sum(((bx - ax) ** 2 + (by - ay) ** 2) ** .5 for (ax, ay), (bx, by) in segs) or 1
    run = 0
    for (ax, ay), (bx, by) in segs:
        n = max(1, int(max(abs(bx - ax), abs(by - ay)) * 4))
        ln = ((bx - ax) ** 2 + (by - ay) ** 2) ** .5
        for k in range(n + 1):
            t = k / n
            x, y = ax + (bx - ax) * t, ay + (by - ay) * t
            w = w0 + (w1 - w0) * (run + ln * t) / total
            r = w / 2
            for yy in range(int(y - r - 1), int(y + r + 2)):
                for xx in range(int(x - r - 1), int(x + r + 2)):
                    dx, dy = xx + .5 - x, yy + .5 - y
                    if dx * dx + dy * dy <= r * r + .1:
                        light = (-dx - dy) / max(r, .5) * .6
                        c.put(xx, yy, c.shade(light, ramp))
        run += ln


# ---------- the rare forms ----------
# Each takes (frame name, grid, idle_0 of the base) and changes the grid in place.

def bramblehog(name, g, base):
    """Emberbriar: the bramble has turned to autumn fire with gold berries, the hide is charred
    dark, ember cracks run over the brow and the tusks are long and gilded."""
    top = 17 if name != 'act' else 18
    recolor(g, {'g': 'r', 'G': 'R', 'h': 'o', 'H': 'O', 'R': 'Y', 'O': 'L', 'r': 'y',
                'u': '1', 'U': '2', 'n': '3'}, (0, 0, 31, top - 1))
    recolor(g, {'u': '1', 'U': '2', 'n': '3', 'k': '3', 's': '4', 'S': '5',
                'O': 'L', 'o': 'Y', 'L': 'L', 'W': 'L', '5': 'Y', '4': 'y', '2': '2', '1': '1'},
            (0, top, 31, 31))
    dx, dy = shift(base, g, (6, 19, 25, 24))
    # ember cracks over the brow
    for x, y, k in ((15, 18, 'o'), (16, 18, 'o'), (14, 19, 'O'), (17, 19, 'O'), (11, 19, 'o'), (20, 19, 'o')):
        if g[y + dy][x + dx] not in '.K':
            put(g, x + dx, y + dy, k)
    # long gilded tusks curling up past the cheeks
    stack(g, lambda c: taper(c, [(10 + dx, 22.5 + dy), (7.5 + dx, 21 + dy), (6 + dx, 18.5 + dy), (6.5 + dx, 16.5 + dy)], 2.4,
                             ['y', 'Y', 'L'], .9))
    stack(g, lambda c: taper(c, [(22 + dx, 22.5 + dy), (24.5 + dx, 21 + dy), (26 + dx, 18.5 + dy), (25.5 + dx, 16.5 + dy)], 2.4,
                             ['y', 'Y', 'L'], .9))


def gnawer(name, g, base):
    """Gilded gnawer: gold fur, a ruby set in its brow, white teeth and red-hot eyes."""
    dx, dy = shift(base, g, (7, 5, 24, 14))
    recolor(g, {'n': 'L', 'U': 'Y', 'u': 'y', 'R': 'R', 'o': 'O'})
    # the teeth and the bell stay pale against the gold
    recolor(g, {'L': 'W', 'Y': '5'}, (13, 19 + dy, 18, 22 + dy))
    # a ruby set in the brow
    stamp(g, 14 + dx, 6 + dy, ['.KK.', 'KRrK', 'KOrK', '.KK.'])
    # notched ears with dark tips
    for x, y in ((3, 3), (4, 3), (26, 3), (27, 3)):
        if g[y + dy][x + dx] not in '.K':
            put(g, x + dx, y + dy, 'u')


def copperbeak(name, g, base):
    """Stormcrest: violet plumage over a gold breast, a beak of dark iron, teal eyes and two long
    crimson plumes sweeping back from the crown."""
    dx, dy = shift(base, g, (9, 0, 22, 9))
    recolor(g, {'C': 'v', 'c': 'P', 'B': 'p', 'b': '1', '3': '4', '4': '5', '5': 'W',
                'Y': '3', 'y': '2', 'O': '4', 'L': 'T', 'r': 't'})
    for side in (-1, 1):
        cx = 15.5
        pts = [(cx + side * 2.5 + dx, 4 + dy), (cx + side * 6 + dx, 1.8 + dy), (cx + side * 10 + dx, 1 + dy),
               (cx + side * 13 + dx, 2 + dy)]
        stack(g, lambda c, pts=pts: taper(c, pts, 3.2, ['r', 'R', 'o', 'O'], 1.2), behind=True)


def gloomcap(name, g, base):
    """Glowcap: a cap of deep night blue that glows teal at the spots and gills and drips light,
    a darker stem and teal eyes."""
    dx, dy = shift(base, g, (2, 0, 29, 13))
    recolor(g, {'v': 'B', 'P': 'b', 'p': '1', 'W': 'C', '5': 'T'}, (0, 0, 31, 10 + dy))
    recolor(g, {'v': 'B', 'P': 'b', 'p': '1', 'L': 'T'}, (0, 11 + dy, 31, 31))
    for box in ((0, 15, 7, 31), (24, 15, 31, 31)):          # the spores glow too
        recolor(g, {'5': 'C', 'B': 'T', 'b': 't', 'W': 'C'}, box)
    recolor(g, {'3': '2', '4': '3'})
    # the gills glow in a row
    for y, row in enumerate(base):
        if 'pPpPpP' in ''.join(row):
            for x, k in enumerate(row):
                if k == 'P' and 0 <= y + dy < len(g) and g[y + dy][x + dx] == 'b':
                    g[y + dy][x + dx] = 'T'
    # glowing drops hang from the rim
    for x, y, rows in ((0, 16, ['KTK', 'KtK', '.K.']), (29, 16, ['KTK', 'KtK', '.K.']),
                       (4, 14, ['KtK', '.K.']), (25, 14, ['KtK', '.K.'])):
        stamp(g, x + dx, y + dy, rows, behind=True)


def mire_wisp(name, g, base):
    """Hollow wisp: the flame burns cold blue, the face is pale, and two small wisplings circle it."""
    dx, dy = shift(base, g, (6, 0, 25, 29))
    recolor(g, {'H': 'c', 'h': 'B', 'G': 'b', 'L': 'C', 'W': 'W', 'C': 'T', 'g': 'T'})
    off = {'idle_0': 0, 'idle_1': 1, 'act': -1}.get(name, 0)
    for x, y in ((1, 13 + off), (26, 9 - off)):
        stamp(g, x, y, ['.K..', 'KCK.', 'KcCK', 'KBcK', '.KK.'])


def thornwolf(name, g, base):
    """Frostfang: dark blue fur, thorns turned to ice, frost on the brow, cold white eyes and two
    ice shards out of the shoulders."""
    dx, dy = shift(base, g, (6, 8, 25, 24))
    thorns = {'5': 'W', '3': 'C', '4': 'C', '2': 'c', '1': 'B', 'u': 'c'}
    fur = {'1': '1', '2': '1', '3': '2', '4': '3', '5': '4', 'g': 'C', 'G': 'c', 'h': 'W',
           'O': 'C', 'o': 'T', 'L': 'W', 'u': '1'}
    recolor(g, thorns, (0, 0, 31, 7 + dy))
    recolor(g, thorns, (0, 8 + dy, 8 + dx, 13 + dy))
    recolor(g, thorns, (23 + dx, 8 + dy, 31, 13 + dy))
    recolor(g, fur, (0, 8 + dy, 31, 31) if False else (9 + dx, 8 + dy, 22 + dx, 13 + dy))
    recolor(g, fur, (0, 14 + dy, 31, 31))
    for side in (-1, 1):
        x0 = 15.5 + side * 8.5 + dx
        pts = [(x0, 18.5 + dy), (x0 + side * 3, 15.5 + dy), (x0 + side * 5, 13.5 + dy)]
        stack(g, lambda c, pts=pts: taper(c, pts, 2.6, ['c', 'C', 'W'], 1.0), behind=True)


def mudscrap(name, g, base):
    """Ashen goblin: violet skin with teal war paint, a blackened pot for a helm with two bone horns
    and a crimson sack."""
    dx, dy = shift(base, g, (5, 2, 24, 11))
    recolor(g, {'5': '4', '4': '3', '3': '2', '2': '1'}, (3, 0, 31, 11 + dy))
    recolor(g, {'g': 'p', 'G': 'P', 'h': 'v', 'H': 'W', 'U': 'R', 'u': 'r', 'n': 'o'}, (0, 12 + dy, 22, 31))
    recolor(g, {'g': 'p', 'G': 'P', 'h': 'v', 'H': 'W'}, (12, 26, 22, 31))
    # war paint under the eyes
    for x, y in ((11, 15), (12, 15), (18, 15), (19, 15)):
        if g[y + dy][x + dx] not in '.K':
            put(g, x + dx, y + dy, 'T')
    hy = max(dy, -1)                       # the horns sit a little lower when the helm rears up
    for pts in ([(11, 5), (8.8, 2.5), (8.3, .5)], [(21, 5), (23.2, 2.5), (23.7, .5)]):
        pts = [(x + dx, y + hy) for x, y in pts]
        stack(g, lambda c, pts=pts: taper(c, pts, 2.6, ['4', '5', 'W'], 1.0))


def rust_sentinel(name, g, base):
    """Gilded sentinel: bronze and gold armour gone green with age, an ember rune in place of the
    teal one and a crimson plume on the helm."""
    dx, dy = shift(base, g, (10, 0, 21, 8))
    recolor(g, {'5': 'L', '4': 'Y', '3': 'y', '2': 'u', '1': '1', 'W': 'W',
                'U': 't', 'n': 'T', 'u': 't', 'T': 'o', 'C': 'L', 't': 'O'})
    pts = [(16 + dx, 1.5 + dy), (19.5 + dx, .8 + dy), (22.5 + dx, 2.5 + dy), (23.5 + dx, 6 + dy)]
    stack(g, lambda c: taper(c, pts, 2.8, ['r', 'R', 'o'], 1.2), behind=True)


GLYPHS = [['KTK', 'TCT', 'KTK'], ['TTK', 'KCT', 'TTK'], ['KTT', 'TCK', 'KTT']]


def inkling(name, g, base):
    """Gilt inkling: violet ink flecked with gold leaf, two more eyes, and rune letters floating
    round it."""
    dx, dy = shift(base, g, (5, 5, 26, 28))
    recolor(g, {'b': 'p', 'B': 'P', 'P': 'b', 'C': 'v'})
    for x, y in ((12, 17), (18, 19), (14, 23), (19, 25), (11, 26), (16, 21)):
        if g[y + dy][x + dx] == 'p':
            put(g, x + dx, y + dy, 'Y')
    for x, y in ((12, 21), (17, 24)):
        stamp(g, x + dx, y + dy, ['KKK', 'KLY', 'KKK'])
    off = {'idle_1': 1, 'act': -1}.get(name, 0)
    for (x, y), glyph in zip(((0, 8 - off), (27, 4 + off), (28, 17 - off)), GLYPHS):
        stamp(g, x, y, glyph, behind=True)


def crystal(c, x, y, h, ramp, lean=0.0, w=3.0):
    """A faceted shard standing on (x, y), h tall to the shoulder, leaning by lean, with a pointed
    tip: the left facet lit, a bright edge down the middle and the right facet in shade.
    ramp is dark to light, at least three keys."""
    pts = [(x - w / 2, y + .5), (x + w / 2, y + .5), (x + w / 2 + lean, y - h), (x + lean, y - h - w * .7),
           (x - w / 2 + lean, y - h)]
    from shapes import inside
    for yy in range(int(y - h - w - 1), int(y + 2)):
        for xx in range(int(x - w - abs(lean) - 1), int(x + w + abs(lean) + 2)):
            if not inside(pts, xx + .5, yy + .5):
                continue
            t = (y - (yy + .5)) / max(1, h)                    # 0 at the foot, 1 at the shoulder
            axis = x + lean * min(1, t)
            d = xx + .5 - axis
            k = ramp[-1] if abs(d) < .5 and t > .3 else ramp[-2] if d < 0 else ramp[0]
            c.put(xx, yy, k)


def bolt(g, pts, core='C', glow='T'):
    """A zigzag of light over the body (never onto empty pixels or the outline)."""
    for (ax, ay), (bx, by) in zip(pts, pts[1:]):
        n = max(abs(bx - ax), abs(by - ay))
        for k in range(n + 1):
            x, y = round(ax + (bx - ax) * k / n), round(ay + (by - ay) * k / n)
            for xx, kk in ((x, core), (x + 1, glow)):
                if 0 <= y < len(g) and 0 <= xx < len(g[0]) and g[y][xx] not in '.K':
                    g[y][xx] = kk


def crag_ram(name, g, base):
    """Stormfleece: a fleece dark as a thundercloud with lightning in it, gilded horns and teal eyes."""
    dx, dy = shift(base, g, (4, 4, 27, 20))
    recolor(g, {'O': 'T'}, (11 + dx, 4 + dy, 20 + dx, 13 + dy))
    face = (11 + dx, 4 + dy, 20 + dx, 15 + dy)
    for y in range(len(g)):
        for x in range(len(g[0])):
            inface = face[0] <= x <= face[2] and face[1] <= y <= face[3]
            k = g[y][x]
            if k in 'nUuS':
                g[y][x] = {'n': 'Y', 'U': 'y', 'u': 'u', 'S': 'L'}[k]
            elif not inface and y >= 14 + dy and y <= 26 + dy:
                g[y][x] = {'W': '4', '5': '3', '4': '2', '3': '2'}.get(k, k)
    bolt(g, [(6 + dx, 17 + dy), (9 + dx, 20 + dy), (7 + dx, 21 + dy), (10 + dx, 24 + dy)])
    bolt(g, [(23 + dx, 17 + dy), (25 + dx, 19 + dy), (23 + dx, 20 + dy), (25 + dx, 23 + dy)])


def burrowtusk(name, g, base):
    """Geodetusk: amethyst has grown through its back, the tusks are clear crystal, the stripe
    lilac and the eyes teal."""
    dx, dy = shift(base, g, (4, 12, 27, 25))
    recolor(g, {'5': 'v', '4': 'P', 'R': 'T', 'W': 'C'}, (0, 0, 31, 25 + dy))
    for x, h, lean in ((8.5, 3, -2), (12.5, 5, -1), (16.5, 7, 0), (20.5, 5, 1), (24.5, 3, 2)):
        stack(g, lambda c, x=x, h=h, lean=lean: crystal(c, x + dx, 11 + dy, h, ['p', 'v', 'W'], lean),
              behind=True)


def stiltwader(name, g, base):
    """Crimson wader: a mantle of wine and scarlet hemmed in gold, and two long gold plumes
    trailing from the crown."""
    dx, dy = shift(base, g, (11, 0, 21, 9))
    recolor(g, {'c': 'o', 'B': 'R', 'b': 'r'}, (0, 10, 31, 25 + dy))
    for y in range(len(g)):                      # the hem of the mantle picks up gold
        for x in range(len(g[0])):
            if g[y][x] in 'Rr' and y + 1 < len(g) and g[y + 1][x] == 'K' and y > 18 + dy:
                g[y][x] = 'Y'
    for pts in ([(18, 2.5), (22.5, 1), (27, 2.5)], [(18, 3.5), (22, 3.5), (25.5, 6)]):
        pts = [(x + dx, y + dy) for x, y in pts]
        stack(g, lambda c, pts=pts: taper(c, pts, 1.8, ['y', 'Y', 'L'], 1.0), behind=True)


def mossback(name, g, base):
    """Glassback: dark moss, the stones of its shell turned to sea glass, a ridge of glass shards
    along the top and pale eyes."""
    dx, dy = shift(base, g, (2, 0, 30, 16))
    recolor(g, {'h': 'G', 'G': 'g', 'g': '1', 'H': 'h', '5': 'C', '4': 'T'}, (0, 0, 31, 16 + dy))
    recolor(g, {'L': 'C'}, (0, 17 + dy, 31, 31))
    for x, y, h, lean in ((8, 6, 3, -1.5), (12.5, 5, 4, -.5), (16.5, 4.5, 5, .5), (21, 5, 3, 1.5), (25, 7, 2, 1.5)):
        stack(g, lambda c, x=x, y=y, h=h, lean=lean: crystal(c, x + dx, y + dy, h, ['t', 'C', 'W'], lean))


def barkstag(name, g, base):
    """Lantern stag: autumn leaves on its antlers with glowing fruit hanging from them, and
    gold eyes."""
    recolor(g, {'H': 'O', 'h': 'o', 'G': 'R', 'T': 'L'})
    spots = sorted((x, y) for y in range(12) for x in range(1, len(g[0]) - 1)
                   if g[y][x] in 'oOR' and g[y + 1][x] == 'K' and g[y + 2][x] == '.')
    tufts = []                                   # one lantern fruit under each leaf tuft
    for x, y in spots:
        if tufts and x - tufts[-1][-1][0] <= 2:
            tufts[-1].append((x, y))
        else:
            tufts.append([(x, y)])
    for t in tufts:
        x, y = t[len(t) // 2]
        stamp(g, x - 1, y + 1, ['.K.', 'KLK', 'KYK', '.K.'], behind=True)


def greymane(name, g, base):
    """Palemane: the old leader gone silver white, his spines turned to ice, the old scars and the
    blind eye burning teal, and three ice shards rising from the brow."""
    dx, dy = shift(base, g, (34, 10, 62, 40), reach=6)
    recolor(g, {'1': '2', '2': '3', '3': '4', '4': '5', '5': 'W', 'k': 'C', 'U': 'c', 'u': 'B',
                'r': 'T', 'R': 'C', 'O': 'C', 'o': 'T'})
    for x, h, lean in ((44.5, 5, -2), (48, 8, 0), (51.5, 5, 2)):
        stack(g, lambda c, x=x, h=h, lean=lean: crystal(c, x + dx, 21 + dy, h, ['c', 'C', 'W'], lean, 3.4))


FORMS = [
    (VALE, 'bramblehog', bramblehog, 'Emberbriar: a bramblehog whose bramble burns autumn red, with gilded tusks.'),
    (VALE, 'gnawer', gnawer, 'Gilded gnawer: gold fur and a ruby in its brow.'),
    (VALE, 'copperbeak', copperbeak, 'Stormcrest: violet plumage, an iron beak and long crimson plumes.'),
    (VALE, 'gloomcap', gloomcap, 'Glowcap: a night blue cap that glows teal and drips light.'),
    (VALE, 'mire_wisp', mire_wisp, 'Hollow wisp: a cold blue flame with two wisplings circling it.'),
    (VALE, 'thornwolf', thornwolf, 'Frostfang: a dark blue thornwolf whose thorns have turned to ice.'),
    (VALE, 'mudscrap', mudscrap, 'Ashen goblin: violet skin, war paint and a horned pot for a helm.'),
    (VALE, 'rust_sentinel', rust_sentinel, 'Gilded sentinel: bronze armour, an ember rune and a crimson plume.'),
    (VALE, 'inkling', inkling, 'Gilt inkling: violet ink with gold leaf and floating runes.'),
    (OPENWORLD, 'crag_ram', crag_ram, 'Stormfleece: a thundercloud fleece with lightning in it and gilded horns.'),
    (OPENWORLD, 'burrowtusk', burrowtusk, 'Geodetusk: amethyst grown through its back and crystal tusks.'),
    (OPENWORLD, 'stiltwader', stiltwader, 'Crimson wader: a scarlet mantle hemmed in gold, with gold plumes.'),
    (OPENWORLD, 'mossback', mossback, 'Glassback: dark moss and a ridge of sea glass shards along its shell.'),
    (OPENWORLD, 'barkstag', barkstag, 'Lantern stag: autumn antlers hung with glowing fruit.'),
    (BOSSES, 'greymane', greymane, 'Palemane: a silver white Ulfrath with ice for spines and teal scars.'),
]


def form(rel, name, draw):
    w, h, frames = read(rel, name)
    base = frames[0][1]
    out = []
    for fn, g in frames:
        g = [r[:] for r in g]
        draw(fn, g, base)
        out.append((fn, g))
    return w, h, out


def sprites():
    text = ('# Rare forms of the monsters, drawn by tools/art/rare.py over the base sprites.\n'
            '# Same size and frames as the base; the game knows each one as <id>_rare.\n\n')
    blocks = []
    for rel, name, draw, note in FORMS:
        w, h, frames = form(rel, name, draw)
        blocks.append(sprite_text(f'{name}_rare', w, h, frames, note))
    return [(RARE, text + '\n'.join(blocks))]
