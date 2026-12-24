"""What tells one house of Thornwick from another: the tools of a trade and the things people keep.
Oak in n U u, iron in 5 4 3 2, outline m, the light from the upper left. The pieces that stand
against a back wall leave their last 8 rows empty, their feet by the skirting, and
furnish.on_wall() lays their shadow; the flat wall pieces are overlays, like wall_saw.

scythes, scythes_kept    two scythes against a rail, rusty; and a pair whose right one is kept bright.
                         Side by side they make one long row: four rusty pairs and the kept one are ten.
stove                    an iron stove, its pipe going up into the wall
mannequin, mannequin_small   a stand with a breastplate; a small one with a child's padded jerkin
wall_medal               a medal cut out by hand, hung on its own ribbon
hat_rack_l, hat_rack_r   a board with two pegs, two cells wide: two hats of one kind, the right one worn through
table_cards_l, table_cards_r   a table two cells wide, a hand of cards face down at each end

Standard library only."""
from common import grid, sprite_text
from furnish import on_wall
from rooms import ink, put, rect, rows_at

OUT = 'assets/sprites/tiles/trades.sprite'


def scythes(kept=False):
    g = grid(16, 32)
    for x0, bright in ((0, False), (8, kept)):
        lit, mid, dark = ('W', '5', '4') if bright else ('q', 'N', 'M')
        rect(g, x0 + 6, 6, x0 + 6, 28, 'n'); rect(g, x0 + 6, 18, x0 + 6, 28, 'U')      # the long shaft
        rows_at(g, x0, 6, ['...' + lit * 3, '.' + lit * 2 + mid * 3, lit + mid * 2 + '...',      # the blade, a thin crescent
                           lit + mid + '....', mid + '.....', mid + '.....', dark + '.....'])
    g = ink(g)
    for x in range(16):                                                                # the rail they lean on
        for y, c in ((20, 'S'), (21, 'n'), (22, 'u')):
            if x % 8 != 6:
                g[y][x] = c
    return g


def stove():
    g = grid(16, 40)
    rect(g, 6, 0, 9, 14, '3'); rect(g, 6, 0, 6, 14, '4'); rect(g, 9, 0, 9, 14, '2')       # the pipe
    rect(g, 5, 0, 10, 1, '4'); rect(g, 5, 7, 10, 7, '4'); rect(g, 10, 7, 10, 7, '3')      # its collars
    rect(g, 1, 14, 13, 16, '3'); rect(g, 1, 14, 13, 14, '4')                               # the top
    rect(g, 2, 17, 12, 28, '2'); rect(g, 2, 17, 2, 28, '3')                                # the body
    rect(g, 4, 19, 10, 25, '1')                                                            # the door, fire behind it
    rows_at(g, 5, 20, ['oOOo.', 'OLLOo', 'OLWLO', 'oOLOo'])
    for x in (6, 8):
        rect(g, x, 20, x, 23, '2')
    rect(g, 4, 26, 10, 26, '3'); put(g, 11, 22, 'Y')
    rect(g, 2, 29, 3, 30, '2'); rect(g, 11, 29, 12, 30, '2')                               # its feet
    return on_wall(g)


def mannequin():
    g = grid(16, 27)
    rect(g, 7, 17, 8, 23, 'n'); rect(g, 8, 17, 8, 23, 'U')                                 # the pole and its foot
    rect(g, 4, 24, 11, 25, 'U'); rect(g, 4, 24, 11, 24, 'n')
    rect(g, 6, 1, 9, 3, 'n'); put(g, 6, 1, 'S'); put(g, 7, 1, 'S'); rect(g, 7, 4, 8, 4, 'U')     # a wooden knob for a head
    rows_at(g, 2, 5, ['.4555.54443.',
                      '44.5W5444.43',
                      '35.55W444.32',
                      '...55W444...',
                      '...5554443..',
                      '...4554433..',
                      '...3333332..',
                      '...UYUUUUu..',
                      '..rRRRRRRr..',
                      '..rRRrRRrr..',
                      '..rR.rR.rr..'])
    return ink(g)


def mannequin_small():
    g = grid(16, 20)
    rect(g, 7, 13, 8, 16, 'n'); rect(g, 8, 13, 8, 16, 'U')
    rect(g, 5, 17, 10, 18, 'U'); rect(g, 5, 17, 10, 17, 'n')
    rect(g, 6, 2, 9, 4, 'n'); put(g, 6, 2, 'S'); put(g, 7, 2, 'S')
    rows_at(g, 4, 5, ['.cCCcccB', 'cCcCcccB', 'c.CcCc.B', '..cCcB..', '..UYUu..', '..cccB..', '..cc.B..'])
    return ink(g)


def wall_medal():
    g = grid(16, 24)
    rows_at(g, 4, 3, ['RR....RR', 'oRR..RRr', '.oRRRRr.', '..oRRr..', '...RR...'])               # the ribbon
    rows_at(g, 3, 8, ['..LLLLY...', '.LLYYYYy..', 'LLYYLYYYy.', 'LYYLLLYYyy', 'LYLLLLLYYy', 'LYYLLLYYy.', '.YYLYLYYy.', '..YYYYyy..', '...yyy....'])
    return ink(g)


HAT = ['...4444333...', '..444433332..', '..433333332..', '..rRRRRRRrr..', '.44333333322.', '4443333333222', '.32222222222.']
OLD = ['...xxxxe....', '..xxxxxxee..', '..xxxmxxee..', '..NNNNNN.M..', '.xxxxxxxeee.', 'xx.xxxxxee.ee', '....eeee.....']


def hat_rack():
    """An oak board with two pegs, 32x24: a hat on each, the same grey felt and red band."""
    g = grid(32, 24)
    rect(g, 1, 4, 30, 8, 'n'); rect(g, 1, 4, 30, 4, 'S'); rect(g, 1, 8, 30, 8, 'U')
    g = ink(g)
    for x0, hat in ((2, HAT), (17, OLD)):
        h = grid(32, 24)
        rows_at(h, x0, 9, hat)
        rect(h, x0 + 6, 6, x0 + 7, 8, 'U')                                                # the peg it hangs from
        h = ink(h)
        for y in range(24):
            for x in range(32):
                if h[y][x] != '.':
                    g[y][x] = h[y][x]
    return g


def table_cards():
    g = grid(32, 24)
    rect(g, 2, 3, 29, 15, 'n'); rect(g, 3, 3, 28, 3, 'S'); rect(g, 2, 4, 2, 14, 'S')       # the top
    rect(g, 2, 16, 29, 18, 'U'); rect(g, 2, 18, 29, 18, 'u')
    rect(g, 3, 19, 5, 22, 'U'); rect(g, 26, 19, 28, 22, 'U'); rect(g, 5, 19, 5, 22, 'u'); rect(g, 28, 19, 28, 22, 'u')
    back = ['WWWW', 'WBcW', 'WcBW', 'WBcW', 'WWWW']
    for x, y in ((4, 4), (6, 7), (4, 10)):                                                   # a hand face down at each end
        rows_at(g, x, y, back); rows_at(g, 28 - x, y, back)
    for x, pip in ((12, 'R'), (17, 'm')):                                                    # two cards played, and the deck
        rows_at(g, x, 9, ['WWWW', 'W' + pip + 'WW', 'WW' + pip + 'W', 'WWWW', 'xxxx'])
    rows_at(g, 14, 4, ['WWWW', 'WBcW', 'WWWW', '4444'])
    return ink(g)


def sprites():
    one = lambda n, g, note: (OUT, sprite_text(n, 16, len(g), [('base', g)], note))
    t, h = table_cards(), hat_rack()
    return [one('scythes', scythes(), 'Two scythes against a rail, both rusty. Repeat it for a long row.'),
            one('scythes_kept', scythes(True), 'Two scythes on the same rail: the right one is kept bright.'),
            one('stove', stove(), 'An iron stove, lit, its pipe going up into the wall.'),
            one('mannequin', mannequin(), 'A stand with a breastplate and a red skirt.'),
            one('mannequin_small', mannequin_small(), "A small stand with a child's blue jerkin."),
            one('wall_medal', wall_medal(), 'A medal cut out by hand, on a red ribbon.'),
            one('hat_rack_l', [r[:16] for r in h], 'A board with two pegs, its left half: a grey hat.'),
            one('hat_rack_r', [r[16:] for r in h], 'Its right half: the same hat, worn through.'),
            one('table_cards_l', [r[:16] for r in t], 'A card table, its left end: a hand face down.'),
            one('table_cards_r', [r[16:] for r in t], 'A card table, its right end: a hand face down.')]
