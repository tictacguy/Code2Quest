"""Small things that stand around the houses of a village, each on one cell.

flowers_warm_a/b, flowers_cool_a/b   a bed of flowers straight in the grass, no box and no outline; 16x19,
                                     so that each cell covers the gap to the one behind it and
                                     a few of them run together into a patch of any shape
stepping_stones_a/b                  flat slabs from a door to the road, walked on; they repeat down a column
stones_small_a/b                     two or three stones in the grass

Standard library only."""
from common import grid, sprite_text, stamp

OUT = 'assets/sprites/tiles/yard.sprite'
WARM = {'red': ['.OO.', 'OLoR', 'ooRR', '.Rr.'], 'gold': ['.L.', 'LYL', '.y.'], 'bud': ['oR']}
COOL = {'red': ['.vv.', 'vLPP', 'vPPp', '.Pp.'], 'gold': ['.W.', 'WLW', '.x.'], 'bud': ['vP']}
# (kind, x, y): big heads, small heads and buds, from the back to the front
BEDS = {'a': [('gold', 3, 1), ('red', 8, 1), ('bud', 13, 4), ('red', 1, 5), ('gold', 7, 6), ('red', 11, 7), ('red', 5, 10), ('gold', 1, 11), ('bud', 11, 13)],
        'b': [('red', 3, 1), ('gold', 10, 2), ('bud', 1, 6), ('red', 7, 5), ('gold', 13, 7), ('gold', 3, 8), ('red', 10, 10), ('red', 1, 11), ('bud', 7, 13)]}
LEAVES = {'a': ['....jj...jj.....', '..jjIIjjjIIjj...', '.jIIIIjIIIIIIj..', 'jIIjIIIIjjIIIIj.', 'IIjIIIIjIIIjIIIj', 'jIIIijIIIIjIIiII',
                'IIIiIIIIiIIIIIIj', 'IjIIIjIIIIIjIIII', 'jIIjIIIIjIIIIjII', 'IIIIIiIIIIiIIIIj', 'iIjIIIIjIIIIjIIi', 'IIIIjIIIIjIIIIII',
                '.iIIIIiIIIIIiIi.', '.iiIIiIIiIIiIIi.', '..iiiiIiiiiiii..', '....ii...iii....'],
          'b': ['...jjj....jj....', '.jjIIIjjjjIIj...', '.IIjIIIIIIIIIjj.', 'jIIIIjIIjIIIjIIj', 'IIiIIIIIIIjIIIII', 'jIIIjIIiIIIIIjII',
                'IIIIIIjIIIIiIIIj', 'IiIjIIIIjIIIIIII', 'jIIIIIiIIIIjIIiI', 'IIjIIIIIIjIIIIIj', 'IIIIIjIIIIIIjIIi', 'iIIjIIIIiIIIIIIi',
                '.IIIIIjIIIIjIIi.', '.iiIiIIIIiIIIii.', '...iiiiiIiiii...', '.....iii...i....']}


def bed(tint, shape):
    g = grid(16, 19)
    rows = LEAVES[shape]
    stamp(g, 0, 0, rows[:7] + rows[4:7] + rows[7:])
    for kind, x, y in BEDS[shape]:
        head = tint[kind]
        y += 3 if y > 6 else 1 if y > 3 else 0
        for k in range(len(head[0])):                                # the shade a head throws on the leaves
            if y + len(head) < 18 and g[y + len(head)][min(15, x + k)] != '.' and 0 < k:
                g[y + len(head)][min(15, x + k)] = 'i'
        stamp(g, x, y, head)
    return g


SLABS = {'a': (2, ['..445555544..', '.45555455554.', '4455554455544', '.34444444443.', '..233333332..'],
               2, ['..44555554...', '.455555545554', '4455455555543', '3444444444432', '.2333333332..']),
         'b': (1, ['...44555544..', '.455455555544', '4555555455543', '.344444444432', '..2333333322.'],
               2, ['..455555544..', '4455545555554', '.455555545543', '.34444444432.', '...23333332..'])}


def slabs(shape):
    g = grid(16, 16)
    x0, one, x1, two = SLABS[shape]
    stamp(g, x0, 1, one)
    stamp(g, x1, 9, two)
    for x, y, c in ((1, 6, 'I'), (2, 5, 'I'), (14, 13, 'I'), (13, 14, 'I'), (15, 5, 'I')):  # grass over the edges
        g[y][x] = c
    return g


STONES = {'a': ['................', '................', '................', '.........mmm....', '.......mm554m...', '......m455543m..', '......m4454332m.', '..mmm.m3443332m.',
                '.m554mm2332222m.', 'm45443mmm22mmm..', 'm44333m.immmi...', 'm3332mm554m.....', '.mmmmm45433m....', '..ii.m43332m....', '......mmmmm.....', '.......iii......'],
          'b': ['................', '................', '................', '................', '................', '....mmm.........', '..mm5554m.......', '.m4555443m......',
                '.m4544433m......', 'm44433332m.mmm..', 'm34333322mm554m.', '.m2332222m45433m', '..mmmmmmmm43332m', '....iiiii.mmmmm.', '...........iii..', '................']}


def stones(shape):
    return [list(r) for r in STONES[shape]]


def sprites():
    out = []
    for name, tint in (('warm', WARM), ('cool', COOL)):
        for v in 'ab':
            out.append((OUT, sprite_text(f'flowers_{name}_{v}', 16, 19, [('base', bed(tint, v))])))
    for v in 'ab':
        out.append((OUT, sprite_text(f'stepping_stones_{v}', 16, 16, [('base', slabs(v))])))
    for v in 'ab':
        out.append((OUT, sprite_text(f'stones_small_{v}', 16, 16, [('base', stones(v))])))
    return out
