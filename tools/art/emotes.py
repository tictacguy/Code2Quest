"""Emotes, 8x8 like the interface icons: a speech bubble over a person's head, light inside, an
ink border and a short tail at the bottom middle pointing down at whoever speaks. One frame
`base` each. For now only `emote_bang`, the "!" of someone who has noticed the player; the file
is meant for more ("?", "...") later.

Standard library only."""
from common import sprite_text

EMOTES = 'assets/sprites/ui/emotes.sprite'

BANG = ['.KKKKKK.',
        'KWWRrWWK',
        'KWWRrWWK',
        'KWWRrW5K',
        'KWWWWW5K',
        'KWWRrW5K',
        '.KKWWKK.',
        '...KK...']


def sprites():
    return [(EMOTES, sprite_text('emote_bang', 8, 8, [('base', [list(r) for r in BANG])],
                                 'Emotes, 8x8: a speech bubble over a head. emote_bang is a red "!" for someone\n'
                                 'who has noticed the player. Drawn by tools/art/emotes.py.'))]
