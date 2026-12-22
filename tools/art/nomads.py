"""The two nomad merchants of the Vale and their camp.

tiles/nomads.sprite: the tent as it shows on the Vale (ow_nomad_tent, 16x16), the big tent of the
camp (nomad_tent, 48x40, stood on its door cell like the boathouse), the campfire (f0 f1 f2), a
rug and the merchant's crates, and Saffa's goat with her packs (poses here, walk from walkers.py).

characters/nomads.sprite: Saffa and Ilvo at the world's scale (people.py's bodies and heads,
20x22), and the firefly that follows whoever wears its charm (6x6, the engine adds the glow).

Light keys: the tents and the fire have `glow`, so lemon, gold and flame (L Y O) stay lit after
dark. On them those keys are used only for flame and lamplight; brass and rope take Z X y."""
import math

import people
import walkers
from common import sprite_text
from shapes import Canvas, inside, layered

TILES = 'assets/sprites/tiles/nomads.sprite'
FOLK = 'assets/sprites/characters/nomads.sprite'


# ---- the tent on the Vale: a small ridge tent, its door lit from inside -----------------------

def ow_tent():
    """The tent seen from afar, 24x24, a little taller than a person so it reads as a place to go
    in: undyed canvas with terracotta bands fanning from the pole, the east half in shade, a dark
    door with a lamp in it and one flap tied back, a red pennant on the pole, a rope pegged out
    to each side. It stands on the bottom of its cell and spills four pixels to either side."""
    N = 24
    apex, left, right = (12, 3), (1.5, 22.5), (22.5, 22.5)
    BELL = [apex, (15.5, 7), (19.5, 13), (22, 19), right, left, (2, 19), (4.5, 13), (8.5, 7)]   # its sides belly out

    def cloth(s):
        a0 = math.atan2(left[0] - apex[0], left[1] - apex[1])
        a1 = math.atan2(right[0] - apex[0], right[1] - apex[1])
        for y in range(N):
            for x in range(N):
                px, py = x + .5, y + .5
                if not inside(BELL, px, py):
                    continue
                k = int((math.atan2(px - apex[0], py - apex[1]) - a0) / (a1 - a0) * 8)
                lit = px <= apex[0] + 1
                band = k % 2 == 1
                s.put(x, y, ('N' if band else 'w') if lit else ('M' if band else 'x'))
        for x in range(N):                                          # the hem, dusty
            if inside(BELL, x + .5, 21.5):
                s.put(x, 21, 'X' if x + .5 <= apex[0] + 1 else 'z')
        for y in range(14, 23):                                     # the doorway, dark inside
            half = (y - 14) * .3 + .9
            for x in range(N):
                if abs(x + .5 - 12.5) < half:
                    s.put(x, y, 'K' if abs(x + .5 - 12.5) < half - 1 else '1')
        s.rows(12, 18, ['O', 'Y'])                                  # the lamp inside
        s.rows(14, 16, ['N', 'Nq', 'q.'])                           # the flap tied back

    def pole(s):
        s.rows(12, 0, ['RRr', 'Ur.', 'U..'])                        # the pennant on the pole

    def ropes(s):
        s.line(4.5, 14.5, 0.5, 22.5, 'z')
        s.line(19.5, 14.5, 23.5, 22.5, 'z')

    return layered(N, N, [ropes, pole, cloth], ink='m')


# ---- the camp's tent: a round tent in three quarters --------------------------------------------

W, H = 48, 40
CX = 24
EAVE_Y, EAVE_RX, EAVE_RY = 19, 21.5, 4.5         # the roof's rim, an ellipse seen from above
HEM_Y, HEM_RX, HEM_RY = 33, 23, 5                 # the foot of the wall, a wider ellipse


def eave_at(x):
    """The front of the roof's rim at column x (or None past its ends)."""
    t = (x + .5 - CX) / EAVE_RX
    return None if abs(t) > 1 else EAVE_Y + EAVE_RY * math.sqrt(1 - t * t)


def hem_at(x):
    t = (x + .5 - CX) / HEM_RX
    return None if abs(t) > 1 else HEM_Y + HEM_RY * math.sqrt(1 - t * t)


def big_tent():
    """The camp's tent, 48x40: a round tent seen from above at three quarters. The cone of the roof
    is the biggest thing, undyed panels sewn with terracotta seams round a red crown; its rim is a
    thick curved edge with a scalloped valance that throws a shadow on the wall. The wall bellies
    out to a wider foot, a woven band running round it, the east side in shade. The door is an
    arch with its flap rolled up over it and a lamp lit inside; patches of mended cloth, ropes
    pegged out to each side. Stand it on its door cell like the boathouse: it covers 3 cells across and 2 rows
    back; the engine casts its shadow (wall_shadow)."""
    apex = (CX, 3)

    def roof(s):
        left, right = (CX - EAVE_RX, EAVE_Y), (CX + EAVE_RX, EAVE_Y)
        for y in range(H):
            for x in range(W):
                px, py = x + .5, y + .5
                e = eave_at(x)
                if not (inside([apex, right, left], px, py) or (e is not None and EAVE_Y <= py <= e)):
                    continue
                a = math.atan2(px - CX, py - apex[1])               # the panels fan from the pole
                k = (a + 1.3) / 2.6 * 10
                seam = abs(k - round(k)) < .09 and py > 7
                r = math.hypot((px - CX) / EAVE_RX, (py - apex[1]) / (EAVE_Y + EAVE_RY - apex[1]))
                shade = px > CX + 1.5 + (py - apex[1]) * .25        # the east slope turns away
                if py < 8.5:
                    key = 'r' if shade else 'R'                     # the crown, dyed red
                elif seam:
                    key = 'M' if shade else 'N'
                else:
                    key = ('x' if r > .8 else 'w') if not shade else ('X' if r > .85 else 'x')
                s.put(x, y, key)
        for x in range(W):                                          # the rim's thickness
            e = eave_at(x)
            if e is None:
                continue
            shade = x + .5 > CX + 8
            for d in range(3):
                s.put(x, int(e) + d, ('q' if d == 0 else 'N' if d == 1 else 'M') if not shade
                      else ('N' if d == 0 else 'M'))
            if x % 4 == 1:
                s.put(x, int(e) + 3, 'M')                          # the valance's scallops

    def wall(s):
        for x in range(W):
            e, h = eave_at(x), hem_at(x)
            if h is None:
                continue
            top = int(e) + 3 if e is not None else HEM_Y
            for y in range(top, int(h) + 1):
                px = x + .5
                shade = px > CX + 9 or (px > CX + 6 and (x + y) % 2 == 0)
                under = y - top                                     # the rim's shadow, fading
                if under == 0:
                    key = 'z' if shade else 'X'
                elif under <= 3 and (x + y) % (under + 1) == 0:
                    key = 'X' if shade else 'x'
                else:
                    key = 'x' if shade else 'w'
                band = int(e) + 7 if e is not None else -9          # the woven band follows the rim
                if band <= y <= band + 2:
                    if y == band + 1 and (x % 6) in (2, 3):
                        key = 'Q' if shade else 'V'
                    else:
                        key = 'M' if shade else 'N'
                if y >= int(h) - 1:
                    key = 'z' if shade else 'X'                     # the hem, dusty
                s.put(x, y, key)

    def door(s):
        for y in range(23, 40):                                     # an arched opening
            for x in range(W):
                h = hem_at(x)
                if h is None or y > h:
                    continue
                d = abs(x + .5 - CX)
                half = 2.6 + (y - 23) * .19 - max(0, 24.5 - y) * .8
                if d < half:
                    s.put(x, y, 'K' if d < half - 1.2 and y > 24 else '1')
        s.rows(CX - 1, 27, ['u', 'O', 'Y'])                         # the lamp, hung inside
        s.rows(CX - 3, 36, ['..N..', '.MNNq'])                      # a rug on the threshold
        s.rows(CX - 5, 21, ['.qqqqqqqqq.', 'qNqNqNqNqNq', 'MNMNMNMNMNM'])   # the door flap, rolled up
        s.rows(CX + 4, 25, ['w', 'wq', 'xq', 'x.', 'y'])            # its ties hang down the sides
        s.rows(CX - 5, 25, ['w', 'qw', 'qx', '.x', '.y'])

    def ropes(s):
        s.line(3.5, 21.5, 0.5, 37.5, 'z')
        s.line(44.5, 21.5, 47.5, 37.5, 'z')
        for x in (0, 47):
            s.rows(x, 37, ['u', 'u'])

    def pole(s):
        s.rows(CX - 1, 0, ['.Uu', 'Uuu', '.u.'])

    c = layered(W, H, [ropes, wall, roof, pole, door], ink='K')
    for (x, y, rows) in ((8, 26, ['VVV', 'VQV', 'VVV']), (37, 24, ['ZZ', 'zZ'])):
        for j, r in enumerate(rows):                                # mended where it tore
            for i, k in enumerate(r):
                if c.g[y + j][x + i] in 'wxX':
                    c.g[y + j][x + i] = k
    return c


# ---- the campfire, the rug and the crates -------------------------------------------------------

def campfire(step):
    """A ring of stones round two crossed logs, the flames in three frames that lean and lick."""
    c = Canvas(16, 16)
    for (x, y, k) in ((3, 12, '3'), (5, 13, '4'), (8, 13, '3'), (11, 13, '4'), (13, 12, '3'),
                      (2, 11, '4'), (14, 11, '2'), (4, 10, '3'), (12, 10, '3')):
        c.rows(x - 1, y - 1, [k + k, k + '2'])                      # the ring of stones
    c.line(4.5, 12.5, 11.5, 9.5, 'U', 1)                             # two logs, crossed
    c.line(4.5, 9.5, 11.5, 12.5, 'u', 1)
    flames = (['...Y....', '..YLY.Y.', '.YLWLYY.', '.OYLLYO.', 'oOYLYOOo', '.oOOOOo.'],
              ['....Y...', '.Y.YLY..', '.YYLWLY.', '.OYLLYO.', 'oOOYLOOo', '.oOOOOo.'],
              ['..Y.....', '..YY.Y..', '.YLLYLY.', '.OYWLYO.', 'oOYLYOOo', '.oOOOOo.'])[step]
    c.rows(4, 4, flames)
    c.outline('m')
    for (x, y) in ((6, 1), (9, 2), (7, 0)):                          # sparks over the outline
        if step == (x + y) % 3:
            c.put(x, y, 'L')
    return c


def rug():
    """A woven rug laid on the ground before the tent: a red field, ochre borders, a fringe."""
    c = Canvas(16, 16)
    for y in range(3, 13):
        for x in range(1, 15):
            edge = y in (3, 12) or x in (1, 14)
            band = y in (4, 11) or x in (2, 13)
            k = 'y' if edge else 'Z' if band else ('R' if (x + y) % 4 else 'r')
            if not edge and not band and abs(x - 7.5) + abs(y - 7.5) < 3:
                k = 'Z' if abs(x - 7.5) + abs(y - 7.5) < 1.5 else 'V'
            c.put(x, y, k)
    for x in range(1, 15, 2):
        c.put(x, 2, 'w')
        c.put(x, 13, 'w')                                           # the fringe at each end
    return c


def crates():
    """The merchant's stock: two crates, one on the other, and a sack leaning on them."""
    def low(s):
        s.poly([(1, 9), (11, 9), (11, 15), (1, 15)], None, flat='X')
        s.rows(1, 9, ['ZZZZZZZZZZ'])
        for y in (11, 13):
            s.rows(1, y, ['zzzzzzzzzz'])
        s.rows(1, 10, ['z', 'z', 'z', 'z', 'z'])
        s.rows(10, 10, ['z', 'z', 'z', 'z', 'z'])

    def high(s):
        s.poly([(3, 3), (10, 3), (10, 9), (3, 9)], None, flat='X')
        s.rows(3, 3, ['ZZZZZZZ'])
        s.rows(3, 6, ['zzzzzzz'])
        s.rows(5, 4, ['.u.', 'u.u'])                                 # a brand burnt into the board

    def sack(s):
        s.ellipse(12.5, 12, 3, 3.6, ['z', 'X', 'Z'], bias=.15)
        s.rows(11, 8, ['.u.', 'uuu'])
    return layered(16, 16, [low, high, sack], ink='m')


# ---- Saffa's goat: a brown nanny with green packs, horns swept back -----------------------------

COAT = ['z', 'X', 'Z']
PACK = ['i', 'I', 'j']


def goat(down=False, ear=False, chew=False):
    """The goat standing, seen from the side facing west: head up or down to the grass; `ear`
    flicks an ear back, `chew` moves the mouthful. Inked like the sheep: one line round body and
    head, the legs, packs and horns laid over it."""
    hy = 10.5 if down else 5.5

    def body(s):
        s.ellipse(9.8, 8.4, 4.9, 2.9, COAT, bias=.1)
        s.rows(14, 4, ['X', 'X'])                                   # the tail, up

    def head(s):
        s.poly([(3.5, hy - .8), (7.5, 6.2), (7.5, 9.6), (4.5, hy + 1.4)], COAT, bias=.05)   # the neck
        s.ellipse(3.3, hy, 2, 1.8, COAT, bias=.2)
        s.ellipse(1.5, hy + .8, 1.2, 1, ['z', 'X'], bias=-.1)      # the muzzle

    c = layered(16, 16, [body, head], ink='m')
    y = int(hy)
    c.put(3, y - 1, 'm')                                            # the eye
    c.rows(1, y + 2, ['zz'] if not down else ['z'])                 # the beard
    c.rows(3, y - 3, ['.44', '3..'])                                # horns swept back
    c.rows(2, y - 3, ['3'])
    c.rows(5, y - 1, ['z'] if ear else ['zz'])                      # the ear, or flicked back
    if down:
        c.rows(0, 13, ['Jj'] if chew else ['jJ'])                   # a mouthful of grass
    for py in range(6, 11):                                         # the packs over her back
        for px in range(7, 13):
            k = 'j' if py == 6 else 'g' if py == 10 or px in (7, 12) else 'I'
            c.put(px, py, k)
    c.rows(9, 6, ['n', 'y', 'y', 'y', 'n'])                         # the strap and its buckle
    for x in (6, 8, 11, 13):                                        # thin legs, no ink between them
        c.rows(x, 11, ['X', 'z', '1'])
    c.g = [['.'] * 16] + c.g[:15]                                   # feet on row 14, like the sheep
    return c


def goat_asleep(breath):
    """Lying down at night: legs folded under, the head turned back on the flank, eyes shut;
    `breath` lifts the back a pixel."""
    def body(s):
        s.ellipse(9.5, 11.6 - breath * .5, 5.4, 2.8 + breath * .5, COAT, bias=.1)
        s.poly([(6.5, 9.5 - breath), (12.5, 9.5 - breath), (12.5, 13), (6.5, 13)], PACK, bias=.1)
        s.rows(9, 10 - breath, ['y', 'n', 'y'])

    def head(s):
        s.ellipse(3.6, 12.2, 2.1, 1.7, COAT, bias=.15)
        s.ellipse(1.8, 12.8, 1.1, 1, ['z', 'X'], bias=-.1)
        s.rows(3, 12, ['mm'])                                       # eye shut
        s.rows(4, 9, ['34', '.3'])

    return layered(16, 16, [body, head], ink='m')


# ---- Saffa and Ilvo ----------------------------------------------------------------------------

def rows_at(x0, y0, rows):
    return people.rows_at(x0, y0, rows)


SHAWL = {'down': rows_at(4, 13, ['zXXy....yXXz', 'zXXX....XXXz', '.zXX....XXz.', '..zX....Xz..', '...y....y...']),
         'up': rows_at(4, 13, ['zXXXXXXXXXXz', 'zXXXXXXXXXXz', '.zXXXZZXXXz.', '..zXXXXXXz..', '...zXXXXz...',
                               '....y..y....']),
         'left': rows_at(7, 13, ['zXXXXz', 'zXZXXz', '.zXXz.', '..yy..'])}
CROOK = ['.uU.', 'u..U', '...U']
# In profile the kerchief falls over the nape, so only a lock of grey shows at the temple and the
# hair behind the face does not read as a beard.
NAPE = {(2 + j, 3 + i): ('M' if c == 'h' else 'N') for i, row in enumerate(people.HEADS['kerchief']['left'])
        for j, c in enumerate(row) if c in 'hH' and (i, j) not in ((5, 6), (5, 7))}
# Her age, from the front: hollow cheeks in place of the blush and a crease under each eye.
LINES = {(6, 11): 'k', (13, 11): 'k', (7, 11): 's', (12, 11): 's'}
SOOT = {'down': {(4, 16): '2', (5, 16): '1', (14, 16): '1', (15, 16): '2'},
        'up': {(4, 16): '2', (5, 16): '1', (14, 16): '1', (15, 16): '2'},
        'left': {(8, 16): '1'}}
POT = ['.uu.', 'mNNq', 'MNNN', '.MM.']
APRON = {'down': rows_at(7, 15, ['uUUUUu', 'uUUUUu', 'uUUUUu', '.uUUu.']),
         'left': rows_at(5, 15, ['UUu', 'UUu', 'Uu.'])}
STUBBLE = [(1, 'down', rows_at(6, 11, ['1....1', '.1111.'])), (1, 'left', rows_at(2, 11, ['11', '.1']))]

CAST = {
    'saffa': {'head': 'kerchief', 'body': 'robe',
              'keys': {'o': 'M', 'O': 'N', 'x': 'q', 'h': '3', 'H': '4', 'I': '5',
                       'c': 'p', 'C': 'P', 'D': 'v', 'g': 'y', 'G': 'Z', 'f': 'u', 'F': 'U'},
              'over': [(1, v, px) for v, px in SHAWL.items()] + [(0, 'left', NAPE), (0, 'down', LINES)]
              + people.held(2, 3, 20, 'uU', top=CROOK)},
    'ilvo': {'head': 'bandana',
             'keys': {'o': 'y', 'O': 'Y', 'x': 'Z', 'h': '1', 'H': '2', 'I': '3',
                      'c': 'Q', 'C': 'V', 'D': 'A', 'g': 'u', 'G': 'U', 'p': 'z', 'P': 'X', 'f': 'u', 'F': 'U'},
             'over': [(2, v, px) for v, px in APRON.items()] + [(3, v, px) for v, px in SOOT.items()] + STUBBLE
             + [(2, 'down', rows_at(15, 16, POT)), (2, 'left', rows_at(10, 16, POT)),
                (2, 'up', rows_at(1, 16, POT))]},
}


def firefly(step):
    """The firefly, 6x6: a dark brown body, a pale wing a pixel wide on each side, and under it a
    yellow-green tail light, 2x2 at its core, that pulses: light, lighter, light, half out. The
    engine adds its glow and drift."""
    rim, core = (('J', 'L'), ('L', 'W'), ('J', 'L'), ('j', 'J'))[step]
    rows = ['..uu..', '.4uU4.', '..uu..', '.' + rim + core * 2 + rim + '.', '.' + rim + core * 2 + rim + '.',
            '..' + rim * 2 + '..']
    return [list(r) for r in rows]


def sprites():
    out = [
        (TILES, sprite_text('ow_nomad_tent', 24, 24, [('base', ow_tent().g)],
                            'A nomad merchant\'s tent on the Vale: the engine stands it where the merchant is\n'
                            'this half of the day. Its door is lit (glow), so it reads after dark.')),
        (TILES, sprite_text('nomad_tent', W, H, [('base', big_tent().g)],
                            'The camp\'s round tent, 48x40, stood on its door cell like the boathouse: 3 cells\n'
                            'across, 2 rows back, `block` on the rest of its foot; wall_shadow and glow.')),
        (TILES, sprite_text('campfire', 16, 16, [(f'f{i}', campfire(i).g) for i in range(3)],
                            'The camp\'s fire, f0 f1 f2, a ring of stones and crossed logs (glow).')),
        (TILES, sprite_text('nomad_rug', 16, 16, [('base', rug().g)],
                            'A woven rug on the ground, a floor with no ground of its own.')),
        (TILES, sprite_text('nomad_crates', 16, 16, [('base', crates().g)],
                            'The merchant\'s stock: two crates and a sack.')),
        (TILES, sprite_text('goat', 16, 16, [('f0', goat().g), ('f1', goat(down=True).g),
                                              ('f2', goat(ear=True).g), ('f3', goat(down=True, chew=True).g),
                                              ('n0', goat_asleep(0).g), ('n1', goat_asleep(1).g)]
                            + walkers.frames('goat'),
                            'Saffa\'s goat with her packs: f0 head up, f1 grazing, f2 an ear flicked, f3\n'
                            'chewing; n0 n1 lying asleep at night; she walks and bleats (walk_down_0 ..\n'
                            'walk_right_1, react_0 .. react_2, from walkers.py).')),
    ]
    for name in ('saffa', 'ilvo'):
        fr = people.frames(CAST[name])
        text = sprite_text(name, people.W, people.H, list(fr.items()),
                           {'saffa': 'saffa: the nomad with the goat. Terracotta kerchief over grey hair, an ochre shawl\n'
                                     'over a plum dress, a crook. Walk in four steps, idle breathing.',
                            'ilvo': 'ilvo: the travelling tinker. Mustard bandana, teal shirt, leather apron, sooty hands,\n'
                                    'a copper pot at his hip. Walk in four steps, idle breathing.'}[name])
        for f in fr:
            if f.startswith('left_'):
                text += f'frame right_{f[5:]} = mirror {f}\n'
        out.append((FOLK, text))
    out.append((FOLK, sprite_text('firefly', 6, 6, [(f'f{i}', firefly(i)) for i in range(4)],
                                  'The firefly that follows whoever wears its charm, f0..f3; the engine adds the glow.')))
    return out
