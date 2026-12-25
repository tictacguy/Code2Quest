"""Pieces for a barn whose work has stopped.

sacks_web_l, sacks_web_r   two pairs of sacks side by side, a cobweb strung between their necks, the
                           left cell and the right one

Standard library only."""
from common import grid, sprite_text, stamp
from rooms import sacks

OUT = 'assets/sprites/tiles/barn.sprite'
# The web between the two pairs: W the spokes, up to the necks and down the fronts, 5 the rings.
WEB = ['W.......W.......W',
       '.W......W......W.',
       '..W..555W555..W..',
       '...W5...W...5W...',
       '..5.W...W...W.5..',
       '..5..W5.W.5W..5..',
       '..5..5W.W.W5..5..',
       'WWWWWWWWWWWWWWWWW',
       '..5..5W.W.W5..5..',
       '..5..W5.W.5W..5..',
       '..5.W...W...W.5..',
       '...W5...W...5W...',
       '..W..555W555..W..']


def pair():
    g = grid(32, 16)
    one = [''.join(r) for r in sacks()]
    stamp(g, 0, 0, one)
    stamp(g, 16, 0, one)
    stamp(g, 8, 2, WEB)
    return g


def sprites():
    g = pair()
    return [(OUT, sprite_text('sacks_web_' + part, 16, 16, [('base', [r[x:x + 16] for r in g])])) for part, x in (('l', 0), ('r', 16))]
