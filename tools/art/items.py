"""Item icons, 16x16: one frame per item id in data/items, and a frame per kind (type_weapon,
type_body, ...) for an item without its own. The menu's 11x11 icons (sword, herb, flask, thread,
feather, salts, root, quill) are the starting point for the items they stand for, redrawn at
this size. Outline m like the interface icons, light from the top left."""
import math

from common import sprite_text
from shapes import Canvas

ITEMS = 'assets/sprites/ui/items.sprite'
N = 16


def art(*rows):
    """Hand rows (all as wide, at most 14 by 14) centred on the 16x16 icon, then outlined."""
    w, h = len(rows[0]), len(rows)
    assert all(len(r) == w for r in rows) and w <= 14 and h <= 14, rows
    c = Canvas(N, N)
    c.rows((N - w) // 2, (N - h + 1) // 2, rows)
    c.outline('m')
    return c


def done(c):
    c.outline('m')
    return c


# ---------- weapons, drawn along the diagonal: the point top right, the hand bottom left ----------
STEEL = ('5', '4', '3')
BRONZE = ('L', 'Y', 'y')
COPPER = ('O', 'o', 'R')


def blade(c, length, metal=STEEL, guard=('Y', 'y'), grip='U', pommel='Y', curve=False, inlay=None, slim=False):
    hi, mid, lo = metal
    tip_x, tip_y = 13, 1
    for i in range(length):
        x, y = tip_x - i, tip_y + i
        if curve and i < length // 2:
            x += 1 if i > 1 else 0
        c.put(x, y, hi)
        if i and not slim:
            c.put(x + 1, y, lo if i > length - 3 else mid)
            if inlay and i % 2 == 0 and 1 < i < length - 2:
                c.put(x + 1, y, inlay)
    gx, gy = tip_x - length, tip_y + length
    for k in range(-2, 3):                                        # the guard, across the blade
        c.put(gx + k + 1, gy + k, guard[0] if k < 0 else guard[1])
    for j in range(3):                                            # the grip
        c.put(gx - j, gy + 1 + j, grip)
    c.put(gx - 3, gy + 4, pommel)
    c.put(gx - 4, gy + 4, pommel)
    c.put(gx - 3, gy + 5, pommel)
    return done(c)


def shaft(c, x0, y0, x1, y1, keys=('n', 'U')):
    n = max(abs(x1 - x0), abs(y1 - y0))
    for i in range(n + 1):
        x = x0 + (x1 - x0) * i // n
        y = y0 + (y1 - y0) * i // n
        c.put(x, y, keys[0])
        c.put(x + 1, y, keys[1])


def axe():
    c = Canvas(N, N)
    shaft(c, 10, 4, 2, 14)
    c.rows(8, 1, ['..554.', '.55443', '554433', '5443..', '433...', '.3....'])
    return done(c)


def spear(head=STEEL, wood=('n', 'U'), barbs=None):
    c = Canvas(N, N)
    shaft(c, 11, 4, 1, 14, wood)
    hi, mid, lo = head
    c.rows(10, 0, ['....' + hi, '...' + hi + mid, '..' + hi + mid + lo, '.' + hi + mid + lo + '.', '.' + lo + '..'])
    if barbs:
        for (x, y) in ((8, 8), (5, 11), (3, 13)):
            c.put(x, y, barbs)
            c.put(x - 1, y - 1, barbs)
    c.put(10, 5, 'Y')
    return done(c)


def mace(flanged=False):
    c = Canvas(N, N)
    shaft(c, 8, 8, 2, 14, ('n', 'U') if not flanged else ('3', '2'))
    if flanged:
        c.rows(7, 1, ['..5..5.', '.54445.', '5443343', '.4433..', '5.334.3', '..3..3.'][:6])
    else:
        c.rows(7, 1, ['..nnn..', '.nUUUn.', 'n3333Un', 'nUUUUUu', '.3333u.', '..uuu..'])
    return done(c)


def staff(top, wood=('n', 'U')):
    c = Canvas(N, N)
    shaft(c, 11, 3, 2, 14, wood)
    c.rows(9, 0, top)
    return done(c)


def bow(wood, string='5', long=False):
    c = Canvas(N, N)
    span = 14 if long else 11
    top = (N - span) // 2
    for i in range(span):
        f = i / (span - 1)
        x = 4 + round(5 * (1 - (2 * f - 1) ** 2))
        c.put(x, top + i, wood[0])
        c.put(x + 1, top + i, wood[1])
        c.put(4, top + i, string)
    c.put(x + 1, top + span // 2, 'W')
    c.rows(9, top + span // 2 - 1, ['U', 'n', 'U'])
    return done(c)


def fist(band, plate=None):
    """A clenched fist seen from the front: four knuckles, the thumb across, a band at the wrist."""
    k = plate or 'S'
    rows = ['.' + k + 's.' + k + 's.' + k + 's.' + k + 's',
            k + k + 's' + k + k + 's' + k + k + 's' + k + k + 's',
            'SsskSsskSssk', 'SSSSSSSSSssk', 'kSSSSSSSsssk', '.kSSSSSSssk.',
            '.' + band * 9 + '..', '.' + band * 9 + '..']
    return art(*rows)


def weapons():
    return {
        'copper_dagger': blade(Canvas(N, N), 6, COPPER, ('U', 'u'), 'u', 'n'),
        'short_sword': blade(Canvas(N, N), 9),
        'militia_blade': blade(Canvas(N, N), 9, guard=('5', '3'), grip='G', pommel='3'),
        'bronze_sword': blade(Canvas(N, N), 9, BRONZE, ('U', 'u'), 'u', 'U'),
        'militia_saber': blade(Canvas(N, N), 10, curve=True, guard=('L', 'Y'), grip='r', pommel='L'),
        'ember_brand': blade(Canvas(N, N), 10, inlay='O', guard=('o', 'R'), grip='u', pommel='O'),
        'hand_axe': axe(),
        'ash_spear': spear(),
        'thorn_spear': spear(wood=('G', 'g'), barbs='h'),
        'oak_mace': mace(),
        'flanged_mace': mace(True),
        'ash_staff': staff(['.nU.', 'nUUn', '.nhG', '..G.']),
        'scholar_staff': staff(['.YYY.', 'YCWCY', 'YCCcY', '.YYY.', '..Y..']),
        'rune_rod': staff(['..T.', '.TtT', '..T.'], ('U', 'u')),
        'willow_bow': bow(('n', 'U')),
        'yew_bow': bow(('U', 'u'), long=True),
        'wrap_gloves': fist('5', plate='W'),
        'iron_knuckles': fist('U', plate='4'),
        'stingblade': blade(Canvas(N, N), 8, ('5', '4', '3'), ('g', 'g'), 'G', 'g', slim=True),
    }


# ---------- armour ----------
def body(main, dark, light, trim=None, pattern=None, robe=False):
    """A garment seen from the front: shoulders and sleeves, the body below, a robe to the hem."""
    m, d, l = main, dark, light
    rows = [
        '...' + l + l + '....' + m + m + '...',
        '.' + l + l + l + l + l + '..' + m + m + m + m + d + '.',
        l + l + m + m + m + m + m + m + m + m + m + m + d + d,
        l + m + m + m + m + m + m + m + m + m + m + m + m + d,
        l + m + '.' + m + m + m + m + m + m + m + m + '.' + d + d,
        m + m + '.' + m + m + m + m + m + m + m + m + '.' + d + d,
        '...' + m + m + m + m + m + m + m + d + '...',
        '...' + m + m + m + m + m + m + m + d + '...',
        '...' + m + m + m + m + m + m + m + d + '...',
    ]
    if robe:
        rows += ['..' + m + m + m + m + m + m + m + m + d + d + '..', '..' + m + m + m + m + m + m + m + m + d + d + '..',
                 '.' + m * 10 + d * 2 + '.']
    rows = [list(r) for r in rows]
    if trim:
        for y in range(2, len(rows)):
            rows[y][7] = trim                                          # a placket down the middle
        rows[1][6] = rows[1][7] = '.'
    if pattern:
        for y, r in enumerate(rows):
            for x, k in enumerate(r):
                if k in (m, d) and pattern(x, y):
                    r[x] = pattern(x, y)
    return art(*[''.join(r) for r in rows])


def armour():
    return {
        'travel_clothes': body('B', 'b', 'c', trim='n'),
        'quilted_robe': body('P', 'p', 'v', pattern=lambda x, y: 'p' if (x + y) % 4 == 0 or (x - y) % 4 == 0 else None,
                             robe=True),
        'lantern_robe': body('W', '5', 'W', trim='Y', pattern=lambda x, y: 'L' if (x, y) in ((4, 4), (10, 4)) else None,
                             robe=True),
        'leather_jerkin': body('U', 'u', 'n', trim='u'),
        'studded_leather': body('U', 'u', 'n', pattern=lambda x, y: '4' if x % 3 == 1 and y % 2 == 1 else None),
        'chain_shirt': body('4', '3', '5', pattern=lambda x, y: '3' if (x + y) % 2 else None),
        'scale_mail': body('4', '2', '5', pattern=lambda x, y: '3' if (x + (y // 2) % 2) % 2 and y % 2 else None),
        'wool_hood': art('.....GG.....', '....GhGg....', '...GhGGGg...', '..GhGGGGGg..', '.GhGgggggGg.',
                         '.GhgkkkkgGg.', 'GhGgksskgGGg', 'GhGgksskgGGg', 'GGGggkkggGGg', 'GGGGGGGGGGgg',
                         '.GGGGGGGGgg.'),
        'leather_cap': art('...nnnn...', '..nUUUUu..', '.nUUnUUUu.', '.UUUnUUUu.', 'nnnnnnnnnu', 'uuuuuuuuuu'),
        'feathered_cap': art('.........oR', '..GGGG..oR.', '.GhGGGg.R..', '.GGGGGGgR..', 'GGGGGGGGgg.',
                             'yyyyyyyyyy.', 'gggggggggg.'),
        'iron_helm': art('...5444...', '..554443..', '.55444433.', '.54443333.', '.5443.333.', '.443.4.33.',
                         '.43.343.3.', '.33..4..3.', '.....3....'),
        'pot_lid': art('....33....', '...3443...', '.55555443.', '5555554443', '5555y54443', '554yyy4433',
                       '5544444433', '.44443333.', '...3333...'),
        'wooden_buckler': art('...nnnnn...', '.nnUnUUnUu.', 'nnnUnUUnUuu', 'nUUUn3UnUUu', 'nUUU343UUuu',
                              'nUUUn3UnUuu', 'nnUUnUUnUuu', '.nUUnUUnuu.', '...uuuuu...'),
        'iron_shield': art('5555555444', '5444444433', '54444BB433', '5444BBB433', '5444BB4433', '.54444433.',
                           '.5444443..', '..54443...', '...543....', '....3.....'),
        'lucky_shell': art('..U.......', '.U..55....', 'U..5WW54..', 'U.5W5455..', '.U5W4W45..', '..5W5W44..',
                           '..5544434.', '...54443..', '....333...'),
        'copper_charm': art('..U..U..', '...UU...', '...UU...', '.oOOOo..', 'oOOooOo.', 'oOoRRoOR', 'oOoooOoR',
                            '.oOoooR.', '..RRRR..'),
        'bitter_charm': art('U......U', '.U....U.', '..UnnU..', '.nUgnU..', '.Ungn...', '..nUgn..', '.nUgUn..',
                            '..nUn...', '...g....'),
        'tidewright_compass': art('...YY...', '..yYYy..', '.yLLLLy.', 'yLCCWCLy', 'yLCRCCLy', 'yLCCRCLy',
                                  'yLCWCCLy', '.yLLLLy.', '..yyyy..'),
        'rootheart': art('.UU..UU.', 'UnnUUnnU', 'UnRRnRRU', 'UnRrRRnU', '.UnRRrU.', '..UnRU..', '...UU...',
                         '..U..U..', '.U....U.'),
    }


# ---------- consumables ----------
def wisp(c, pixels):
    """Smoke over an outlined icon, put after the outline so it stays thin and light."""
    for x, y, k in pixels:
        c.put(x, y, k)
    return c


def flask(liquid, light, dark, cork='n', fire=False):
    top = ['..' + 'Y' + '..', '..' + 'o' + '..'] if fire else []
    rows = top + ['.' + cork * 3 + '.', '.555.', '..W..', '.5W5.',
                  '.' + light + liquid * 3 + '.', light + liquid * 3 + dark, light + liquid * 2 + dark * 2,
                  liquid * 3 + dark * 2, '.' + dark * 3 + '.']
    if fire:
        rows[-4] = 'o' + 'LYY' + 'R'
        rows[-3] = 'oYLYR'
    w = max(len(r) for r in rows)
    return art(*[r.center(w, '.') for r in rows])


def consumables():
    return {
        'herb': art('.....h....', '....hHg...', '.hh.hGg.hh', 'hHGg.G.hGg', '.hGGgGgGg.', '..hgGGGg..',
                    '....GG....', '....gG....', '....gG....', '....g.....'),
        'tonic': art('...nn...', '..UnnU..', '...UU...', '..nnnn..', '.nYYYYU.', 'nYLYYYYU', 'nYYYYYyU',
                     'nYYYYyyU', '.UyyyyU.', '..UUUU..'),
        'lantern_dew': flask('c', 'C', 'B', cork='Y'),
        'bitterroot': art('...Gh....', '..GhG....', '...nU....', '..nnnU...', '..nWnU...', '...nnU...', '..nUnUU..',
                          '.nU.nUU..', 'nU...UU..', 'U.....U..'),
        'clear_drops': art('..RR..', '..rr..', '.5WW5.', '.5CC5.', '5CCCc5', '5CWCc5', '5CCcc5', '.5cc5.', '..55..'),
        'smelling_salts': art('.444444.', '.333333.', '.5WWWW5.', '.5CWCW5.', '.5WCWC5.', '.5CWWC5.', '.5WWCW5.',
                              '.555555.'),
        'honey_lozenge': art('.yyy......', 'yLYYy.....', 'yYYYy.yyy.', '.yyy.yLYYy', '.....yYYYy', '..yyy.yyy.',
                             '.yLYYy....', '.yYYYy....', '..yyy.....'),
        'smoke_pouch': art('.4..5..4.', '..454.4..', '.5.45.5..', '...333...', '....U....', '..33333..',
                           '.3444443.', '344444443', '344444333', '.3333333.'),
        'fire_flask': flask('o', 'O', 'R', cork='U', fire=True),
        'kindling_feather': art('.........RO', '........ROO', '.......RoO.', '......RoO..', '.....RoO...',
                                '....RoO....', '...RoO.....', '..RRo......', '..RW.......', '.W.........'),
        'homing_thread': art('nnnnnnnnnn', 'uUUUUUUUUu', '.RRoRRRRr.', '.RoRRRRrr.', '.RRRRRrrr.', '.RRRRrrrr.',
                             'nnnnnnnnnn', 'uUUUUUUUUu', '.........R', '........R.'),
        # repellents: a twig of bitter wood smouldering, ash from a hearth in a clay bowl, a dark oil
        'bittersmoke': wisp(art('............', '............', '............', '............', '............',
                                '............', '............', '.........YO.', '.......nnoR.', '.....nnUUr..',
                                '...nnUU.....', '.nnUU.......', 'UU..........'),
                            [(11, 7, '4'), (11, 6, '4'), (12, 5, '5'), (12, 4, '5'), (11, 3, '5'), (11, 2, '4'),
                             (12, 1, '4'), (13, 0, '3')]),
        'hearth_ash': art('.....55.....', '...554443...', '..5444o4433.', '.5444oO44333', 'sssNNNNNNNNM',
                          'sNNNNNNNNNMM', '.sNNNNNNNMM.', '..sNNNNNMM..', '...MMMMMM...'),
        'warding_oil': art('...RRRR...', '...rRrr...', '....5W....', '....5W....', '...55W5...', '..5lWbb5..',
                           '.5lcbbbb5.', '.5cbbbbb5.', '.5lbbbbb5.', '.5bbbbbF5.', '..5bbFF5..', '...5555...'),
    }


# ---------- key items and keepsakes ----------
def page(numeral):
    marks = {1: 'I', 2: 'II', 3: 'III', 4: 'IV', 5: 'V', 6: 'VI'}[numeral]
    rows = ['WWWWWWW.', 'W5555WW5', 'WWWWWWW5', 'W555555W', 'WWWWWWWW', 'W55555WW', 'WWWWWWWW', 'WWWWWWWW',
            'WWWWWWW5', '5WWWWW55']
    r = list(rows[7])
    x = 1
    for ch in marks:                                                 # the numeral in ink at the foot
        if ch == 'I':
            r[x] = 'b'
            x += 2
        else:
            r[x] = r[x + 1] = 'b'
            x += 3
    rows[7] = ''.join(r)
    sign = {1: ['.Y.', 'YLY', 'BcB'],       # dawn over the sea off Saltmere
            2: ['...', '.G.', 'GhG'],       # the Vale's hills
            3: ['.Y.', 'YRY', '.Y.'],       # the stolen compass
            4: ['.T.', 'TtT', '.T.'],       # a rune of the Archive
            5: ['U..', '.U.', '..U'],       # the road east on Hal's maps
            6: ['.G.', 'GGG', '.U.']}[numeral]   # the stump spirit's wood
    for dy, line in enumerate(sign):
        r = list(rows[3 + dy])
        for dx, k in enumerate(line):
            if k != '.':
                r[4 + dx] = k
            elif dy:
                r[4 + dx] = 'W'
        rows[3 + dy] = ''.join(r)
    return art(*rows)


def keys():
    out = {
        'lantern_stone': art('....T....', '...TCT...', '..tTCWT..', '.tTCWWCT.', 'tTTCWCTTt', '.tTTCTTt.',
                             '..tTTTt..', '...ttt...', '....t....'),
        'first_codex_leaf': art('..CCCCC...', '.CWWWWWC..', 'CWTTWTWWC.', 'CWWWWWWWC.', 'CWTWTTWWWC', '.CWWWWWWC.',
                                '.CWTTWTWC.', '..CWWWWC..', '...CCCC...', '.....c....'),
        'pells_crate': art('nnnnnnnnnn', 'nUUUUUUUUu', 'nU.UUUU.Uu', 'nUUUyyUUUu', 'nUUyUUyUUu', 'nUUUyyUUUu',
                           'nU.UUUU.Uu', 'nUUUUUUUUu', 'uuuuuuuuuu'),
        'gloomcap_cap': art('...vvvv...', '.vPPPPPPv.', 'vPvPPPPPPp', 'PPPPPvPPPp', 'pPPPPPPPpp', '.pp.55.pp.',
                            '....54....', '....54....', '...5444...'),
        'copper_feather': art('.........On', '........OnU', '.......OnU.', '......OnU..', '.....OnU...',
                              '....OnU....', '...OnU.....', '..OOn......', '..OW.......', '.W.........'),
        'thorn_pelt': art('.u.u..u.u.', 'uUuUuuUuUu', 'UnnUnnUnnU', 'UnUnnnnUnU', 'UnnnUnnnnU', 'UnUnnnUnnU',
                          'UnnnnUnnnU', '.UnnUnnnU.', 'U.UU.UU.U.'),
        'rusted_cog': art('...oo....', '.o.ono.o.', 'ooonnnooo', '.onrrrno.', 'onr...rnr', 'onr...rnr',
                          '.onrrrnr.', 'rornnnrrr', '.r.rrr.r.', '...rr....'),
        'ferry_glass': art('nnnnnnnnnn', 'uUUUUUUUUu', 'n.WCCCCC.u', 'n.WCCCCC.u', 'n..CYYC..u',
                           'n...YY...u', 'n...CY...u', 'n...CY...u', 'n..CCYC..u', 'n.WCCLCC.u',
                           'n.WCLYYy.u', 'n.LYYYYy.u', 'uUUUUUUUUu', 'nnnnnnnnnn'),
        'ink_quill': art('.........WW', '........W5W', '.......W54.', '......W54..', '.....W54...', '....W54....',
                         '...W54.....', '..PU4......', '.PPU.......', 'pP.........'),
    }
    for n in range(1, 7):
        out[f'tidewright_page_{n}'] = page(n)
    return out


# ---------- Reedholm: what the town on the lake sells ----------
# The lake's own materials: pale reed and driftwood (e E x Z), blued and burnished iron (l Q 3),
# lake water and its stones in blue-green (t A d T V).
BLUED = ('4', 'l', 'Q')


def reedholm():
    return {
        # the apothecary and fishmonger
        'lake_tonic': flask('A', 'd', 't', cork='e'),
        'still_dew': art('....W.....', '...WC.....', '..WCCc....', '.WCWCcc...', '.WCCCcB...', '.CCCccB...',
                         '..cccB.hh.', '...BB.hHGg', '.hhh.hGGg.', 'hHGGgGGg..', '.gGGGGg...', '...ggg....'),
        'marsh_salve': art('....hH....', '..hHGgh...', '.nnnnnnnn.', 'nUUUUUUUUu', 'nhHGGhGGgu', 'nGhGGGGggu',
                           '.ussssssM.', '.sNNNNNNM.', '.sNNNNNMM.', '..MMMMMM..'),
        'tide_flask': art('..C...C...', '...C.C....', '....ZZ....', '...nyyu...', '...AAAA...', '..nnUUuu..',
                          '.nUnUUUuu.', '.nUUUUuuu.', '..uUUUuu..', '...nUUu...', '..nUUUUu..', '.nnUUUUuu.',
                          '.nUUUUuuu.', '..uuuuuu..'),
        # the armoury of the keep
        'reedguard_blade': blade(Canvas(N, N), 11, BLUED, ('V', 'Q'), 'e', 'V'),
        'boatwright_axe': bearded_axe(),
        'heron_spear': done(shafted((11, 4, 1, 14), ('x', 'e'),
                                    ['.....5', '....54', '...543', '..543.', '.443..', '4W....', '45....'], 9, 0)),
        'keep_maul': maul(),
        'stillwater_staff': staff(['..dd..', '.dTTA.', 'dTWAAt', 'dTAAAt', '.AAtt.', '..tt..'], ('x', 'e')),
        'gutting_knife': blade(Canvas(N, N), 7, STEEL, ('n', 'U'), 'U', 'n', curve=True),
        'reed_longbow': bow(('Z', 'y'), long=True),
        'tideiron_knuckles': fist('V', plate='l'),
        'lakeguard_mail': body('l', 'Q', '4', trim='T',
                               pattern=lambda x, y: '3' if y > 5 and (x + y) % 2 else ('5' if y == 2 and x % 3 == 0 else None)),
        'eelskin_coat': body('t', 'g', 'V', trim='g', pattern=lambda x, y: 'A' if (x - y) % 5 == 0 and y > 1 else None),
        'mistweave_robe': body('4', '3', '5', trim='C', robe=True,
                               pattern=lambda x, y: 'W' if y % 3 == 1 and (x + y) % 4 < 2 else None),
        'lakeguard_helm': art('.....eE.....', '....eZEe....', '....eEEe....', '...44eE33...', '..4544443Q..',
                              '.454444433Q.', '.45444443QQ.', '.mmmmmmmmmQ.', '.45l4l4l3QQ.', '.4544443QQQ.',
                              '..44443QQ...'),
        'keep_shield': art('5555555444', '5AAAAAAAA3', '5AAWWAAAA3', '5AAWmAAAA3', '5AAAWWWAA3', '5AAAWWWWA3',
                           '.5AAAWWA3.', '.5AAAYAA3.', '..5AYAY3..', '...5AA3...', '....53....'),
        # the boatwright's workshop
        'boatmans_knot': art('..uuu..uuu..', '.uzzzuuzzzu.', 'uz...zz...zu', 'uz..uzzu..zu', '.uz.uzzu.zu.',
                             '..uzzzzzzu..', '...uzzzzu...', '..uz.uu.zu..', '.uz......zu.', 'uz........zu'),
        'wind_ribbon': ribbon(),
        'oilskin_hood': art('....yyyy....', '...yLYYYy...', '..yLYYYYYy..', '..LYYYYYYy..', '..LYYkkYYy..',
                            '.LYYksskYYy.', 'LLYYksskYYyy', 'YYYYYkkYYYyy', '.yyyyyyyyyy.'),
        # the lake's mystery: the spear the king left in the drowned shrine, and his ledger
        'mirrorwake': mirror_spear(),
        'sluice_ledger': art('.wWWWW.WWWWw.', 'w4W44WwW44W4w', 'wWWWWWwWWWWWw', 'w44W4WwW4bb4w', 'wWWWWWwWbbbWw',
                             'w4W44WwW4bWWw', 'wWWWWWwWWWWWw', 'QwwwwwQwwwwwQ', 'QQQQQQQQQQQQQ', '.aaaaaaaaaaa.'),
    }


def across(c, cx, cy, key_at):
    """Paint the pixels round (cx, cy) by their place along the haft, t across it toward the
    bottom right and u along it toward the top: key_at(t, u) gives a key or None."""
    for y in range(N):
        for x in range(N):
            dx, dy = x + .5 - cx, y + .5 - cy
            k = key_at((dx + dy) / 1.414, (dx - dy) / 1.414)
            if k:
                c.put(x, y, k)


def bearded_axe():
    """A boatwright's axe: a broad head with a long beard running down the haft, the edge bright."""
    c = Canvas(N, N)
    shaft(c, 2, 14, 10, 5, ('x', 'e'))

    def head(t, u):
        if not (0.6 < t < 6.2 and -1.2 - 0.75 * t < u < 1.4 + 0.15 * t):
            return None
        return '5' if t > 4.9 else '4' if t > 2.2 else '3'
    across(c, 10.5, 4.5, head)
    c.rows(10, 3, ['nU'])                                          # the haft's top through the eye
    return done(c)


def maul():
    """The keep's maul: a heavy wooden head across the haft, shod with iron at both ends."""
    c = Canvas(N, N)
    shaft(c, 2, 14, 9, 6, ('n', 'U'))

    def head(t, u):
        if abs(t) > 4.4 or abs(u) > 2.1:
            return None
        if abs(t) > 2.6:
            return '4' if u > 0.7 else '3' if u > -0.7 else 'Q'
        return 'n' if u > 0.7 else 'U' if u > -0.7 else 'u'
    across(c, 9.5, 5.5, head)
    return done(c)


def ribbon():
    """A strip of sailcloth streaming from a knot, rippling as it goes."""
    import math
    c = Canvas(N, N)
    for x in range(2, 15):
        f = (x - 2) / 12
        y = 4 + f * 6 + 1.6 * math.sin(f * 2 * math.pi * 1.3)
        w = 2.6 - f * 1.2
        for yy in range(int(round(y - w / 2)), int(round(y + w / 2)) + 1):
            top = yy == int(round(y - w / 2))
            c.put(x, yy, 'W' if top else 'w' if yy < y + w / 2 - 1 else 'x')
    c.rows(1, 2, ['uu', 'zu', 'uu'])                               # the knot
    return done(c)


def mirror_spear():
    """Mirrorwake: a long leaf of a blade that never dries, the sky and the lake running over it,
    on a haft of pale lake-ash with a teal ring at the collar and a drop falling from the edge."""
    c = Canvas(N, N)
    shaft(c, 1, 14, 8, 7, ('w', 'x'))

    def leaf(t, u):
        if not -3.0 < u < 3.8:
            return None
        half = 1.8 * (1 - ((u - 0.2) / 3.7) ** 2) ** 0.8
        if abs(t) > half:
            return None
        if abs(t - 0.35 * u + 0.4) < 0.45:
            return 'T'                                              # the lake's light running down it
        return 'W' if t < -0.6 else 'C' if t < 0.5 else 'A'
    across(c, 11.5, 4.5, leaf)
    c.rows(7, 7, ['.T', 'Tt'])                                       # the ring at the collar
    c.put(12, 8, 'C')                                                # a drop off the edge
    return done(c)


def shafted(line, wood, head, hx, hy):
    """A hafted weapon: the shaft along `line` (x0, y0, x1, y1) in `wood`, the head's rows over
    its top at (hx, hy)."""
    c = Canvas(N, N)
    shaft(c, *line, wood)
    c.rows(hx, hy, head)
    return c


# ---------- the nomad merchants' goods: Saffa's wards and Ilvo's weapons and brews ----------
GALE = ('W', 'D', 'd')          # wind steel: pale, sea-glass, teal


def knot():
    """Nine loops of cord: eight round a gold one, red and plum by turns, and a short tassel."""
    import math
    g = [['.'] * 13 for _ in range(13)]

    def loop(cx, cy, k):
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if dx or dy:
                    g[cy + dy][cx + dx] = k
    for i in range(8):
        a = i * math.pi / 4
        loop(6 + round(4 * math.cos(a)), 5 + round(4 * math.sin(a)), 'R' if i % 2 else 'v')
    loop(6, 5, 'Y')
    for y, row in ((10, '....r.r......'), (11, '....r.r......'), (12, '...rr.rr.....')):
        g[y] = [c if c != '.' else g[y][i] for i, c in enumerate(row)]
    return art(*[''.join(r) for r in g])


def kris():
    """A short dagger, two thirds of a sword, its blade waving three times in ember and grey, the
    grip bent like a pistol's."""
    c = Canvas(N, N)
    wave = [0, 0, 1, 1, 0, -1, -1, 0, 1, 0]                   # three bends, tip first
    for i, w in enumerate(wave):
        x, y = 12 - i + w, 1 + i
        c.put(x, y, 'O' if i < 2 else 'o')
        if i:
            c.put(x + 1, y, '3')
        if i > 1:
            c.put(x - 1, y, 'R' if i < 9 else 'o')
    c.rows(1, 9, ['.....4', '....43', '...43.', '...3..'])  # the guard, wide on one side
    c.rows(2, 11, ['uU', 'u.'])                              # the grip
    c.rows(1, 13, ['Un'])                                    # bent like a pistol's
    return done(c)


def hearthstone():
    """A flat grey stone, a drop, with an ember glowing in its heart, on a leather cord."""
    return art('u......u', '.u....u.', '..u..u..', '...uu...', '...44...', '..4553..', '.45oO43.', '.4oOLo3.',
               '.43oo33.', '..4333..', '...33...')


def wraps():
    """A fist bound in old, dirty strips of cloth, the turns running across it on the slant, grey
    stone knuckles showing through, the loose end of the bandage hanging."""
    shape = ['.54.54.54.5.',
             '543543543543',
             '############',
             '############',
             '############',
             '############',
             '.##########.',
             '..#######...',
             '..#######...',
             '..#######...',
             '..#######...',
             '..#######X..',
             '.........Xz.',
             '..........X.']
    rows = []
    for y, r in enumerate(shape):
        out = ''
        for x, k in enumerate(r):
            if k == '#':
                right = r.rstrip('.X').rfind('#')
                k = 'z' if (x + y) % 5 == 0 else 'X' if x == right or y == 5 else 'Z'
            out += k
        rows.append(out)
    return art(*rows)


def recurve():
    """A recurve bow: one smooth curve from the grip out to the tips, the tips bent back out a
    pixel, a pale feather at each, the string in pale steel."""
    xs = [5, 4, 6, 7, 8, 8, 9, 9, 8, 8, 7, 6, 4, 5]          # steep at the tips, round in the middle
    g = [['.'] * 12 for _ in range(14)]
    for y, x in enumerate(xs):
        g[y][x] = 'D'
        g[y][x + 1] = 'd'
    for y in range(1, 13):
        g[y][3] = '5'
    for (x, y) in ((7, 0), (8, 0), (7, 13), (8, 13)):
        g[y][x] = 'W'                                          # the feathers at the tips
    for y in (6, 7):
        g[y][9] = 'U'
        g[y][10] = 'n'                                         # the grip
    return art(*[''.join(r) for r in g])


def long_coat():
    """A long coat to the knee, its collar turned up, buttoned down the front, the hem frayed."""
    rows = []
    for y in range(14):
        r = []
        for x in range(12):
            body = 2 + (y > 9) * -1 <= x <= 9 + (y > 9) and y >= 2
            sleeve = y >= 2 and y <= 8 and (x <= 1 or x >= 10)
            k = '.'
            if body or sleeve:
                k = 'Q' if x >= 8 or (sleeve and x >= 10) else ('d' if x <= 2 else 'V')
                if body and x == 6 and y >= 3:
                    k = 'y' if y % 3 == 1 else 'Q'                  # the front, buttoned
            r.append(k)
        rows.append(r)
    rows[0] = list('...dV..VQ...')                              # the collar, turned up
    rows[1] = list('..dVV..VVQ..')
    rows[13] = [k if k == '.' or x % 3 else '.' for x, k in enumerate(rows[13])]   # a frayed hem
    rows[12] = [('Q' if k != '.' and x % 4 == 0 else k) for x, k in enumerate(rows[12])]
    return art(*[''.join(r) for r in rows])


def veil():
    """A veil of cloth falling in folds, plum at the top shading to night blue, its hem in waves,
    two pale points like stars."""
    rows = []
    for y in range(12):
        half = 2 + y * .42
        r = ''
        for x in range(12):
            if abs(x + .5 - 6) > half:
                r += '.'
                continue
            fold = x % 3
            ramp = ('v', 'P', 'p') if y < 4 else ('P', 'p', 'B') if y < 8 else ('B', 'b', 'b')
            r += ramp[0] if fold == 0 else ramp[1] if fold == 1 else ramp[2]
        rows.append(r)
    rows[11] = ''.join(k if x % 3 != 2 else '.' for x, k in enumerate(rows[11]))     # the hem in waves
    rows = [list(r) for r in rows]
    rows[0] = list('....vPPp....')
    for (x, y) in ((4, 6), (8, 9)):
        rows[y][x] = 'C'                                       # stars
    return art(*[''.join(r) for r in rows])


def nomads():
    return {
        # Saffa's wards: charms that turn away an element or a harm, and two odd things
        'ninefold_knot': knot(),
        'hearthstone_pendant': hearthstone(),
        'rootbound_ring': art('...hG.....', '..hGG.....', '...nUUn...', '..nU..Un..', '.nU....Uu.', '.U......u.',
                              '.n......u.', '.Un....uu.', '..UUnnuu..', '...uuuu...'),
        'dusk_veil': veil(),
        'drifters_coat': long_coat(),
        'crooked_hat': art('......UUu.', '.....Unu.u', '....Unu...', '...UnUu...', '..UnUUu...', '..nUUUu.R.',
                           '.yyyyyyRo.', 'nUUUUUUUUu', '.uuuuuuuu.'),
        'whistling_turnip': wisp(art('...hG.Gh...', '....GhG....', '.....G.....', '...WWWW....', '..WWWWvv...',
                                     '.WWW5WvPv..', '.WWWWvPPv..', '..vvPPPP...', '...PPPp....', '....pp.....',
                                     '.....p.....'),
                                 [(12, 6, '5'), (13, 5, '5'), (13, 7, '5'), (14, 4, '4'), (14, 8, '4')]),
        # Ilvo's weapons, one for each element the shops lack, and his brews
        'squallbrand': blade(Canvas(N, N), 11, GALE, ('C', 'c'), 'B', 'C', inlay='W'),
        'cinder_kris': kris(),
        'galewing_bow': recurve(),
        'stonefist_wraps': wraps(),
        'dawnglass_rod': staff(['..W..', '.WLW.', 'WLWCW', '.WLW.', '..W..'], ('Z', 'X')),
        'squall_jar': art('...uuu...', '..uZZZu..', '...nUn...', '..NNNNN..', '.NqDWDNM.', 'NqDWDDDNM',
                          'NqDDWWDNM', 'NNDWDDNMM', '.NNNNNMM.', '..MMMMM..'),
        'campfire_broth': wisp(art('............', '............', '............', '............',
                                   '.UUUUUUUUUU.', 'UnXZoZXZXXuU', 'UnnnnnnnnnuU', '.UnnnnnnnuU.', '..UUnnnUU...',
                                   '...uUUUu....'),
                               [(5, 5, '5'), (6, 4, '4'), (5, 3, '5'), (9, 5, '5'), (8, 4, '4'), (9, 3, '5'),
                                (7, 6, '4')]),
        'sneezing_powder': wisp(art('.....uu.....', '....uZZu....', '.....yy.....', '...XZZZX....', '..XZZZZZX...',
                                    '.XZZZZZZZX..', '.XZZyZZZZX..', '.XZZZZZZzX..', '..XzzzzzX...', '...XXXXX....'),
                                [(10, 3, 'L'), (12, 2, 'Y'), (11, 5, 'L'), (13, 4, 'Y'), (12, 7, 'L'), (14, 6, 'Y')]),
        'firefly_charm': art('u......u', '.u....u.', '..u..u..', '...yy...', '..5uu5..', '.5JLLJ5.', '.5LWWL5.',
                             '.5JLLJ5.', '..5JJ5..', '...yy...'),
    }


# ---------- the first chapter: what Thornwick and its beach put in the hero's hands ----------
def rope():
    """A coil of rope seen from above, two turns round a hole, its end hanging out."""
    c = Canvas(N, N)
    for y in range(N):
        for x in range(N):
            r = math.hypot((x - 6.5) / 6.4, (y - 6.5) / 5.8)
            if .24 < r <= 1.0:
                turn = (r - .24) / .76 * 2
                c.put(x, y, 'U' if turn % 1 < .3 else 'Z' if (x + 2 * y) % 4 < 2 else 'X')
    c.rows(10, 10, ['ZX..', '.ZX.', '.ZXz', '..Zz'])
    return done(c)


def beach():
    # The seven shells are one find made seven times: the same picture.
    shell = ('....WSSqW....', '..WSSWSqWSq..', '.WSqSWSqWSqN.', 'WSSqSWSqWSqqN', 'SWSqSWSqWSqWN', 'SSWqSWSqWqWqN',
             '.SWSqWSqWqqN.', '..SWqWSqWqN..', '...SWWSWqN...', '....SWqqN....', '...qSSqqNN...', '...NqqNNNM...')
    out = {f'shell_{n}': art(*shell) for n in range(1, 8)}
    out.update({
        'shell_small': art('..OOOO..', '.OLRRRO.', 'OLROOORO', 'OROLLROO', 'OROLRROo', 'ORROOOOo', '.oRRRoo.', '..oooo..'),
        # The one that never stops talking: a big whorled shell, its mouth open, and its chatter.
        'shell_nilo': wisp(art('..........ZX..', '.........ZWXz.', '......Z.zzzXz.', '.....ZWZZWZXz.', '....ZWfZzzzz..',
                               '.Z.ZWffZZXXXz.', 'ZWZWffffZZXXz.', 'ZWfqqqffZZXXz.', '.WqNNNqffZXXz.', '.fqNMMNqfZXz..',
                               '.fqNMMNqZXz...', '..fqNNqZXz....', '...fqqXz......', '....zz........'),
                           [(1, 3, 'W'), (3, 2, 'W'), (0, 5, '5'), (5, 1, '5')]),
        'bottle_message': art('...nn...', '...UU...', '..DddA..', '..Dd.A..', '.DdEEdA.', 'DdEffEdA', 'DdfuufdA', 'DdffffdA',
                              'DdfuufdA', 'DdffffdA', 'DdEEEEdA', '.AAAAAA.'),
        'grumbolt_rope': rope(),
        # A little fish cut from bone, on a cord with a red bead.
        'grumbolt_charm': art('u.........u.', '.u.......u..', '..u.....u...', '...u...u....', '....uRu.....', '.....r......',
                              '4...5555....', '54.5WWWW55..', '.545WWWWKW5.', '.4455555555.', '43.4454443..', '3...3333....'),
        'coin_pouch': art('..n....n..', '..Un..nU..', '...UnnU...', '..YyYyYy..', '...nUUu.L.', '..nnUUUu.y', '.nnUUuUUu.',
                          'nnUUUUuUUu', 'nUUUUUUUUu', 'nUUUUUUUuu', '.UUUUUUuu.', '..uuuuuu..'),
        # Nilo's, finished: smooth, a slot, a crooked N cut in the side, a red cord.
        'whistle_nilo': art('..........RR..', '.........R..R.', '.SSSSSSSSSnR..', 'SnKKnnnnnnnU..', 'nnKKnunnunnU..', 'nnnnnuununnU..',
                            'nnnnnunuunnU..', '.nnnnunnunU...', '..UUUUUUUUU...'),
        # Mira's, still a stick: bark on one half, the other just cut, a notch, a shaving.
        'whistle_raw': art('.........SS.', '........SZZn', '.......SZKZn', '......SZKZn.', '.....SZZZn..', '....uyZZn...',
                           '...uUyunn...', '..uUuUyu....', '.uUyuUu..ZZ.', 'uUuUyu..Z..S', 'yuUuu....SS.', '.uuu........'),
        'wooden_ring': art('..SSSn..', '.SnnnnU.', 'Sn....UU', 'Sn....nU', 'nn....nU', 'nn....UU', '.nnnnUU.', '..UUUU..'),
        # Thick dark oak, wide enough for a wrist, studs of brass along the front.
        'oak_bracelet': art('...nnnnnnn...', '.nnUuuuuuUnn.', 'nnUu.....uUUu', 'nUu.......uUu', 'nnU.......UUu', 'nnnU.....UUUu',
                            'nSnnnUUUUUUuu', 'UnnYnnYnUYUuu', '.UnnnnUUUuuu.', '...uuuuuuu...'),
    })
    return out


def generic():
    return {
        'type_weapon': blade(Canvas(N, N), 9),
        'type_body': body('4', '3', '5'),
        'type_head': art('...4444...', '..455443..', '.45444433.', '.44444433.', '4444444333', '3333333333'),
        'type_shield': art('5555555444', '5444444433', '5444444433', '5444444433', '.54444433.', '..544433..',
                           '...5443...', '....43....'),
        'type_accessory': art('..YYYY..', '.Y....y.', 'Y......y', 'Y......y', 'Y......y', '.y....y.', '..yyyy..'),
        'type_consumable': flask('h', 'H', 'G'),
        'type_key': art('.YYY......', 'YLLYY.....', 'YL.Yy.....', 'YYYyyyyyyy', '.yyy...y.y', '.......y.y'),
        'type_collectible': art('...WW...', '..WCCc..', '.WCCCcc.', 'WCCCCccb', '.ccccbb.', '..cbbb..', '...bb...'),
    }


def all_icons():
    out = {}
    for part in (weapons(), armour(), consumables(), keys(), reedholm(), nomads(), beach(), generic()):
        out.update(part)
    return out


def sprites():
    frames = [(name, c.g) for name, c in all_icons().items()]
    return [(ITEMS, sprite_text('items', N, N, frames,
                                'Item icons, 16x16: a frame per item id in data/items, and type_weapon, type_body,\n'
                                'type_head, type_shield, type_accessory, type_consumable, type_key and\n'
                                'type_collectible for an item without its own. Drawn by tools/art/items.py.'))]
