"""Pieces for the tavern and for the bailiff's house in Thornwick (docs/ART_GUIDE.md):

  hearth_mugs_{l,c,r}   a wide stone hearth set into the back wall, three cells, 16x32 each, an oak
                        mantel along it and on the mantel seven mugs, each with a name carved on it.
                        Overlays on the wall's low row; the middle one burns, frames f0 f1.
  counter_register      the bar's west end with the guest book open on it and a quill, 16x24.
  nightstand_wall       a bedside table against the back wall, its candle out, 16x24.
  table_great_c         a middle cell of homes.py's very long table with a candelabrum on it.

Standard library only."""
import topdown
from common import grid, sprite_text
from homes import table_great
from rooms import box, ink, put, rect, rows_at

OUT = 'assets/sprites/tiles/tavern.sprite'
MUGS = (('5', '4', '2'), ('o', 'q', 'u'), ('4', '3', '2'), ('C', 'B', 'b'), ('5', '4', '2'), ('o', 'q', 'u'), ('4', '3', '2'))


def hearth_mugs(f):
    """48x32."""
    g = grid(48, 32)
    for y in range(2, 32):
        for x in range(2, 46):
            if y < 17 and not 15 <= x <= 32:
                continue                                            # the chimney breast is only in the middle
            course = y // 3
            c = '2' if y % 3 == 2 or (x + course * 3) % 6 == 0 else '4' if x in (2, 3, 15, 16) else '3'
            put(g, x, y, c)
    rect(g, 1, 17, 46, 17, 'S'); rect(g, 1, 18, 46, 18, 'n'); rect(g, 1, 19, 46, 19, 'U')     # the mantel
    rect(g, 15, 21, 32, 21, '5'); rect(g, 15, 22, 32, 31, 'K')      # the lintel and the opening
    flames = (['....O...O.....', '.O.OLO.OLO..O.', 'OLOLLLOLLLOOLO', 'oOLLLLLLLLLLOo', 'ooOOOOOOOOOOoo'],
              ['...O...O......', 'O..OLO.OLO.O..', 'LOOLLLOLLOOLOO', 'OLLLLLLLLLLLOo', 'ooOOOOOOOOOOoo'])[f]
    rows_at(g, 17, 24, flames)
    rect(g, 17, 29, 30, 30, 'y'); rect(g, 19, 29, 28, 29, 'o')      # the logs
    g = ink(g)
    for i, (lit, mid, mark) in enumerate(MUGS):                     # over the outline, so that they stay apart
        x = 1 + i * 13 // 2
        rows_at(g, x, 10, ['mmmmm..', f'm{lit}{lit}{mid}mm.', f'm{lit}{mid}{mid}m.m', f'm{mark}{mid}{mark}mm.',
                           f'm{lit}{mark}{mid}m..', f'm{lit}{mid}{mid}m..', 'mmmmm..'])
    return g


def counter_register():
    g = [list(r) for r in topdown.rows('counter_l')]
    rows_at(g, 2, 3, ['mmmmmmmmmmmm', 'mWWWWmmWWWWm', 'mW22WmmWWWWm', 'mWWWWmmWWWWm', 'mW2WWmmWWWWm', 'mWWWWmmWWWWm',
                      'mrrrrrrrrrrm', 'mmmmmmmmmmmm'])
    return g


def nightstand_wall():
    g = grid(16, 24)
    box(g, 2, 12, 5, 3, 7)
    rect(g, 3, 9, 9, 12, 'U'); rect(g, 3, 12, 9, 12, 'u')
    put(g, 6, 10, 'Y'); put(g, 7, 10, 'Y')
    rows_at(g, 6, 2, ['.W.', '.x.', 'YYy'])
    return ink(g)


def table_candles():
    g = [r[:] for r in table_great()[16:32]]
    for y in range(14):
        for x in range(3, 13):
            put(g, x, y, 'n')                                       # plain wood round it, so it reads
    rows_at(g, 3, 0, ['.m..mm..m.', 'mWmmWWmmWm', 'mWmmWWmmWm', 'mxmmxxmmxm', 'mYYmYYmYYm', '.mLYYYYym.', '..mmYymm..',
                      '...mYym...', '...mYym...', '..mLYYym..', '.mYYYYyym.', '..mmmmmm..'])
    return g


def sprites():
    f0, f1 = hearth_mugs(0), hearth_mugs(1)
    part = lambda g, x: [r[x:x + 16] for r in g]
    out = [(OUT, sprite_text('hearth_mugs_l', 16, 32, [('base', part(f0, 0))],
                             'A wide hearth, seven mugs with a name carved on each along its mantel: the west cell.')),
           (OUT, sprite_text('hearth_mugs_c', 16, 32, [('f0', part(f0, 16)), ('f1', part(f1, 16))], 'Its middle, the fire.')),
           (OUT, sprite_text('hearth_mugs_r', 16, 32, [('base', part(f0, 32))], 'Its east cell.'))]
    for name, rows, what in (('counter_register', counter_register(), "The bar's west end, the guest book open on it."),
                             ('nightstand_wall', nightstand_wall(), 'A bedside table against the back wall, its candle out.'),
                             ('table_great_c', table_candles(), 'A middle cell of the very long table, a candelabrum on it.')):
        out.append((OUT, sprite_text(name, len(rows[0]), len(rows), [('base', rows)], what)))
    return out
