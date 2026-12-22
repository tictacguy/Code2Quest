"""Item icons, 16x16: one frame per item id in data/items, and a frame per kind (type_weapon,
type_body, ...) for an item without its own. The menu's 11x11 icons (sword, herb, flask, thread,
feather, salts, root, quill) are the starting point for the items they stand for, redrawn at
this size. Outline m like the interface icons, light from the top left."""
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
    for part in (weapons(), armour(), consumables(), keys(), generic()):
        out.update(part)
    return out


def sprites():
    frames = [(name, c.g) for name, c in all_icons().items()]
    return [(ITEMS, sprite_text('items', N, N, frames,
                                'Item icons, 16x16: a frame per item id in data/items, and type_weapon, type_body,\n'
                                'type_head, type_shield, type_accessory, type_consumable, type_key and\n'
                                'type_collectible for an item without its own. Drawn by tools/art/items.py.'))]
