"""The family's heads, drawn at any scale from one description per person (PEOPLE): granny,
mother, father, the hero as a child and grown. film.py uses them, so a face in a story close-up
is the same face at every size. The hero keeps the player's colour keys: hair u U n, skin
k s S, cloth b B c. Standard library only."""
import math

PW, PH = 64, 72


def bayer4(x, y):
    return ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))[y % 4][x % 4] / 16


def put(g, x, y, c):
    if 0 <= y < len(g) and 0 <= x < len(g[0]) and c != '.':
        g[y][x] = c


def ell(g, cx, cy, rx, ry, fn):
    for y in range(int(cy - ry) - 1, int(cy + ry) + 2):
        for x in range(int(cx - rx) - 1, int(cx + rx) + 2):
            d = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2
            if d <= 1:
                put(g, x, y, fn(x, y, d))


def shade3(lit, mid, dark, cx, rx):
    """Light from the upper left: lit on the left third, dark on the right edge."""
    def fn(x, y, d):
        u = (x - cx) / rx
        if u < -0.35 and d < 0.8:
            return lit
        if u > 0.45 or d > 0.86:
            return dark
        return mid
    return fn


# Eyes for big heads (scale 1.4 and up): the person's own eye is drawn at portrait size.
BIG_EYES = {
    'open': ['..mmmm..', '.mWWFFm.', 'mWWFFFFm', 'mWFFFFWm', '.mmmmmm.'],
    'wide': ['..mmmm..', '.mWWWWm.', 'mWWFFWWm', 'mWWFFWWm', '.mWWWWm.', '..mmmm..'],
    'shut': ['........', '........', 'm......m', '.mmmmmm.', '........'],
    'old': ['........', 'mmmmmmmm', '.mWFFm..', '..mmm...', '........'],
    'up': ['..mmmm..', '.mFFFFm.', 'mWFFFFWm', 'mWWWWWWm', '.mmmmmm.'],
    'left': ['..mmmm..', '.mFWWWm.', 'mFFFWWWm', 'mFFFWWWm', '.mmmmmm.'],
    'look': ['..mmmm..', '.mWWWFm.', 'mWWWFFFm', 'mWWWFFFm', '.mmmmmm.'],
}
SMALL_SHUT = ['.....', '.....', 'm...m', '.mmm.']
MOUTHS = {'talk': ['.mmmm.', 'mrRRrm', '.mmmm.'], 'smile': ['m....m', '.mmmm.'], 'open': ['.mmm.', 'mrRrm', '.mmm.']}


def head(g, cx, hy, p, s=1.0, eyes=None, mouth=None, turn=0.0):
    """A person's head (portraits.PEOPLE entry) on any grid, centred at (cx, hy), at scale `s`
    (1 is the portrait). `eyes`: None for the person's own, or a BIG_EYES name (or 'shut' at
    any size); `mouth`: None, or a MOUTHS name. `turn` in -1..1 moves the features toward the
    side the person looks at, for a head a little turned. Lit from the upper left."""
    def S(v):
        return int(round(v * s))
    hair, skin = p['hair'], p['skin']
    _, hrx0, hry0 = p.get('head', (30, 15, 17))
    hrx, hry = S(hrx0), S(hry0)
    tx = int(round(turn * hrx * 0.22))
    # ears (the far one hidden when turned)
    for sx in (-1, 1):
        if turn * sx < -0.3:
            continue
        ell(g, cx + sx * (hrx - 1), hy + S(3), S(3), S(4), lambda x, y, d: skin[2] if d > 0.5 or sx > 0 else skin[1])

    def face(x, y, d):
        u, v = (x - cx) / hrx, (y - hy) / hry
        b = bayer4(x, y)
        if u + v * 0.6 < -0.55 + b * 0.25 and d < 0.85:
            return skin[0]
        if u > 0.66 + b * 0.2 or (v > 0.72 + b * 0.1 and u > 0.3):
            return skin[2]
        return skin[1]
    ell(g, cx, hy, hrx, hry, face)
    for y in range(hy + S(4), hy + hry):                              # a softer jaw: narrow the chin
        w = int(hrx * (1 - ((y - hy - S(4)) / (hry - S(3))) ** 2 * 0.45))
        for x in range(cx - hrx - 1, cx + hrx + 2):
            if abs(x - cx - tx // 2) > w and 0 <= y < len(g) and 0 <= x < len(g[0]) and g[y][x] in skin:
                g[y][x] = '.'
    p['hair_fn'](g, cx, hy, hrx, hry, hair, s)
    ey = hy + S(p.get('eye_dy', 2))
    if eyes is None or s < 1.4:
        rows = SMALL_SHUT if eyes == 'shut' else p.get('eye', ['.mmm.', 'mWFFm', 'mWFWm', '.mmm.'])
        ex0, ex1 = cx - S(8), cx + S(4)
    else:
        rows = BIG_EYES[eyes]
        ex0, ex1 = cx - S(9), cx + S(9) - len(rows[0]) + 1
    ew = len(rows[0])
    for ex in (ex0 + tx, ex1 + tx):
        for j, r in enumerate(rows):
            for i, c in enumerate(r):
                put(g, ex + i, ey + j, c)
        for i in range(-1, ew):
            put(g, ex + i, ey - S(2) - (1 if 0 < i < ew - 2 else 0) + (1 if i == -1 else 0), p.get('brow', hair[2]))
    nx = cx + tx * 2
    put(g, nx, ey + S(6), skin[2]); put(g, nx + 1, ey + S(7), skin[2]); put(g, nx, ey + S(7), skin[2])
    if s >= 1.4:
        put(g, nx + 1, ey + S(6), skin[2]); put(g, nx - 1, ey + S(7), skin[2])
        put(g, nx + 2, ey + S(7), skin[2])
    mrows = MOUTHS[mouth] if mouth else p.get('mouth', ['.mmmm.'])
    for j, r in enumerate(mrows):
        for i, c in enumerate(r):
            put(g, nx - len(r) // 2 + i, ey + S(11) + j, c)
    for ex in (cx - S(10) + tx, cx + S(7) + tx):
        for i in range(S(3)):
            put(g, ex + i, ey + S(6) + (1 if 0 < i < S(3) - 1 and s >= 1.4 else 0), '6')
    for f in p.get('marks', []):
        f(g, nx, hy, ey, s)


def ink(g, key='m'):
    """A copy of g with every empty pixel next to a drawn one set to `key`."""
    out = [r[:] for r in g]
    h, w = len(g), len(g[0])
    for y in range(h):
        for x in range(w):
            if g[y][x] == '.' and any(0 <= x + dx < w and 0 <= y + dy < h and g[y + dy][x + dx] != '.'
                                      for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                out[y][x] = key
    return out


def cap(g, cx, hy, hrx, hry, hair, spikes=0, line=-5, sides=4, fringe=0, s=1.0):
    """Hair over the head: from the crown (jagged when `spikes`) down to a hairline `line` rows
    from the eyes' level in the middle, lower at the temples, and down to `sides` at the sides.
    `fringe` lets points hang over the brow. Lit on the upper left."""
    lit, mid, dark = hair
    spikes, line, sides, fringe = (int(round(v * s)) for v in (spikes, line, sides, fringe))
    for x in range(cx - hrx - 2, cx + hrx + 3):
        u = (x - cx) / (hrx + 1.5)
        if abs(u) > 1:
            continue
        top = hy - int(math.sqrt(1 - u * u) * (hry + 1.5))
        if spikes:
            k = (x - cx + 40) % spikes
            top -= max(0, spikes // 2 - abs(k - spikes // 2)) * 2 - 1
        hl = hy + line + int(5 * s * u * u)
        if fringe and abs(u) < 0.8:
            if s < 1.4:
                if (x - cx + 40) % 4 in (1, 2):
                    hl += fringe
            else:                                                     # pointed locks on a big head
                per = int(round(5 * s))
                k = (x - cx + 40) % per
                hl += int(fringe * (1 - abs(k - per / 2) / (per / 2)))
        if abs(u) > 0.82:
            hl = hy + sides
        for y in range(top, hl):
            v = (y - top) / max(1, hl - top)
            c = dark if u > 0.5 or (u > 0.25 and v > 0.5) else lit if u < -0.2 and v < 0.45 else mid
            if c == mid and (x + y * 2) % 9 == 0 and v < 0.5:
                c = lit if u < 0.2 else dark                           # strands
            put(g, x, y, c)


def hair_bun(g, cx, hy, hrx, hry, hair, s=1.0):
    lit, mid, dark = hair
    S = lambda v: int(round(v * s))                                   # noqa: E731
    ell(g, cx + 1, hy - hry - 1, S(8), S(6), shade3(lit, mid, dark, cx + 1, S(8)))
    for x in range(cx - S(6), cx + S(8)):
        put(g, x, hy - hry + S(4), dark)
    cap(g, cx, hy, hrx, hry, hair, line=-4, sides=8, s=s)
    for y in range(hy - 1, hy + S(10)):                               # a loose lock by the cheek
        put(g, cx - hrx - 1 + (y - hy) // S(6), y, mid)


def hair_crop(g, cx, hy, hrx, hry, hair, s=1.0):
    cap(g, cx, hy, hrx, hry, hair, line=-5, sides=3, s=s)


def hair_spiky(g, cx, hy, hrx, hry, hair, s=1.0):
    cap(g, cx, hy, hrx, hry, hair, spikes=6, line=-6, sides=5, fringe=3, s=s)


def beard(g, cx, hy, ey, s=1.0):
    S = lambda v: int(round(v * s))                                   # noqa: E731
    for y in range(ey + S(7), ey + S(19)):
        for x in range(cx - S(15), cx + S(16)):
            if 0 <= y < len(g) and 0 <= x < len(g[0]) and g[y][x] in 'kSs':
                d = abs(x - cx)
                if y >= ey + S(12) or d > S(9) - (y - ey - S(7)):
                    g[y][x] = 'u' if x > cx + S(6) else 'n' if (x * 3 + y) % 7 == 0 else 'U'
    for x in range(cx - S(4), cx + S(6)):                             # moustache and mouth
        put(g, x, ey + S(10), 'U' if abs(x - cx - 1) < S(4) else 'u')
    for x in range(cx - S(2), cx + S(4)):
        put(g, x, ey + S(12), 'm')
        put(g, x, ey + S(11), 'k' if x in (cx - S(2), cx + S(4) - 1) else 's')


def wrinkles(g, cx, hy, ey, s=1.0):
    S = lambda v: int(round(v * s))                                   # noqa: E731
    for ex in (cx - S(8), cx + S(4)) if s < 1.4 else (cx - S(9), cx + S(9) - 7):
        for i in range(5 if s < 1.4 else 8):
            put(g, ex + i, ey + S(5), 'k' if i % 2 else '.')
    for sx in (-7, 7):
        put(g, cx + S(sx), ey + S(9), 'k'); put(g, cx + S(sx) + (1 if sx > 0 else -1), ey + S(10), 'k')
    if s >= 1.4:
        for sx in (-1, 1):                                            # crow's feet
            put(g, cx + sx * S(13), ey, 'k'); put(g, cx + sx * S(13), ey + 2, 'k')


def shawl(g):
    for y in range(54, PH):
        for x in range(4, 60):
            if g[y][x] != '.' and (abs(x - 32) - (y - 54)) > 3:
                g[y][x] = 'P' if x < 26 else 'p' if x > 40 else 'v' if (x + y) % 6 == 0 else 'P'
    for x, y in ((31, 58), (32, 58), (31, 59), (32, 59)):
        put(g, x, y, 'Y')
    put(g, 31, 58, 'L')


def collar(lit, dark):
    def fn(g):
        for y in range(51, 57):
            for sx in (-1, 1):
                for k in range(0, 9 - (y - 51)):
                    x = 32 + sx * (2 + k + (y - 51))
                    if g[y][x] != '.':
                        g[y][x] = lit if sx < 0 else dark
        for y in range(53, 61):
            put(g, 32, y, 'm')
    return fn


def neckline(g, key):
    for y in range(52, 60):
        for x in range(32 - (60 - y) // 2, 32 + (60 - y) // 2 + 1):
            if g[y][x] not in '.':
                g[y][x] = key


SKIN = ('S', 's', 'k')
PEOPLE = {
    'granny': dict(hair=('5', '4', '3'), skin=SKIN, cloth=('v', 'P', 'p'), head=(30, 14, 17),
                   hair_fn=hair_bun, marks=[wrinkles], collar=shawl, eye=['.....', 'mmmmm', '.mFm.', '.....'],
                   mouth=['.mkkm.']),
    'mother': dict(hair=('q', 'N', 'M'), skin=SKIN, cloth=('A', 'V', 't'), head=(30, 14, 17),
                   hair_fn=hair_bun, collar=lambda g: neckline(g, 's'), eye=['.mmm.', 'mWFFm', 'mFFWm', '.mmm.'],
                   mouth=['.m66m.']),
    'father': dict(hair=('n', 'U', 'u'), skin=SKIN, cloth=('Z', 'X', 'z'), head=(30, 15, 17), collar=collar('W', '4'),
                   hair_fn=hair_crop, marks=[beard], brow='u', eye=['.....', 'mmmmm', 'mWFWm', '.mmm.']),
    'hero_child': dict(hair=('n', 'U', 'u'), skin=SKIN, cloth=('c', 'B', 'b'), head=(31, 16, 17), collar=collar('n', 'U'),
                       hair_fn=hair_spiky, brow='u', eye_dy=3, eye=['.mmm.', 'mWFFm', 'mFFWm', 'mFFFm', '.mmm.'],
                       mouth=['..mm..']),
    'hero': dict(hair=('n', 'U', 'u'), skin=SKIN, cloth=('c', 'B', 'b'), head=(30, 14, 18), collar=collar('n', 'U'),
                 hair_fn=hair_spiky, brow='u', eye=['.mmm.', 'mWFFm', 'mFFWm', '.mmm.'], mouth=['.mmm..']),
}


