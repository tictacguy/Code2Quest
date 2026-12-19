"""The party seen from behind, for the battle layout where the whole party stands in front of a
boss: eight classes, 24x40, the head about a third of the height or less, the class read from the
silhouette (what is carried on the back, the headgear, the cut of the clothes).

Hair, tunic and skin use the same keys as the walking sprites (hair U n u, tunic B b c, skin
S k s), so the look chosen for the hero recolours them too; everything else keeps clear of those
keys. Frames: idle_0 and idle_1 (a one-pixel breath). Standard library only."""
from common import sprite_text
from shapes import layered

OUT = 'assets/sprites/characters/backs.sprite'
W, H = 24, 40

HAIR = ['u', 'U', 'n']
TUNIC = ['b', 'B', 'c']
SKIN = ['k', 's', 'S']
CLOTH = ['1', '2', '3']          # trousers
STEEL = ['2', '3', '4', '5']
WHITE = ['4', '5', 'W']
HOOD = ['i', 'I', 'j']           # the ranger's green
COWL = ['1', '2', '3']           # the thief's grey
WOOD = ['y', 'Y', 'L']
PACK = ['z', 'X', 'Z']


def legs(s, dy, robe=False):
    if robe:
        return
    for x in (9.5, 14.5):
        s.poly([(x - 2, 27), (x + 2, 27), (x + 2, 36), (x - 2, 36)], CLOTH, bias=0)
        s.poly([(x - 2.5, 36), (x + 2.5, 36), (x + 2.5, 39), (x - 2.5, 39)], None, flat='r')   # boots


def torso(s, dy, ramp=TUNIC, robe=False, bare_arms=False):
    bottom = 39 if robe else 28
    s.poly([(5, 13 + dy), (19, 13 + dy), (17 + (3 if robe else 0), bottom), (7 - (3 if robe else 0), bottom)], ramp, bias=0)
    for side in (-1, 1):                                       # arms down at the sides
        x = 12 + side * 8
        s.poly([(x - 2, 14 + dy), (x + 2, 14 + dy), (x + 1.5 + side * .5, 25 + dy), (x - 1.5 + side * .5, 25 + dy)],
               SKIN if bare_arms else ramp, bias=.1)
        s.ellipse(x + side * .5, 26 + dy, 1.8, 1.8, SKIN, bias=.2)          # hands
    if not robe:
        s.line(7, 26 + dy, 17, 26 + dy, 'y')                                # belt


def head(s, dy, ramp=HAIR, style='short'):
    """The back of the head in one of the walking sprites' hair styles."""
    skin_head = style in ('topknot', 'bald')
    s.ellipse(12, 12.5 + dy, 2, 1.5, SKIN, bias=0)                          # nape
    s.ellipse(12, 7 + dy, 5, 5.5, SKIN if skin_head else ramp, bias=.1)
    for side in (-1, 1):                                                    # ears showing
        s.put(12 + side * 5, 8 + dy, 'k')
    if style == 'buzz':                                                     # clipped: a smaller, flatter cap
        s.ellipse(12, 7.5 + dy, 4.6, 4.8, ramp, bias=.05)
    if style == 'spiky':
        for x in (8, 10.5, 13.5, 16):
            s.poly([(x - 1.5, 3 + dy), (x + 1.5, 3 + dy), (x, -.5 + dy)], ramp, bias=.2)
    elif style == 'bob':                                                    # level at the jaw
        s.poly([(7, 6 + dy), (17, 6 + dy), (17.5, 13 + dy), (6.5, 13 + dy)], ramp, bias=0)
    elif style in ('tied', 'braid', 'tail', 'bandana'):                                # gathered at the nape, down the back
        s.ellipse(12, 12 + dy, 1.6, 1.3, ramp, bias=.3)
        long = {'tied': 17, 'bandana': 17, 'tail': 19, 'braid': 22}[style]
        for y in range(13, long):
            w = .9 if style == 'braid' else 1.2
            s.ellipse(12 + (.4 if style == 'braid' and y % 2 else 0), y + dy, w, .7, ramp, bias=.3)
    elif style in ('crop', 'buzz'):                                         # cut high, the nape bare
        s.poly([(7, 10 + dy), (17, 10 + dy), (16, 13 + dy), (8, 13 + dy)], SKIN, bias=0)
    elif style == 'combed':                                                 # the parting, low on the left
        s.line(9, 3 + dy, 9, 7 + dy, ramp[0])
    elif style == 'topknot':
        s.ellipse(12, 1.5 + dy, 1.6, 1.4, ramp, bias=.2)
    elif style == 'bald':                                                   # a fringe round the back
        s.poly([(7, 8 + dy), (17, 8 + dy), (16.5, 11 + dy), (7.5, 11 + dy)], ramp, bias=0)


    if style == 'bandana':                                                  # a cloth band knotted at the back
        s.line(7, 4 + dy, 17, 4 + dy, 'T')
        s.line(7, 5 + dy, 17, 5 + dy, 't')
        s.rows(11, 5 + dy, ['TtT', 'T.T'])


def braids(s, dy, ramp, sides=(-1, 1)):
    """Braids hanging from under a hood."""
    for side in sides:
        x = 12 + side * 4.5
        for y in range(12, 19):
            s.ellipse(x + (.4 if y % 2 else 0), y + dy, .9, .7, ramp, bias=.3)


def pauldrons(s, dy):
    for side in (-1, 1):
        s.ellipse(12 + side * 7, 14.5 + dy, 3.8, 3, STEEL, bias=.15)


# ---- the eight classes: parts drawn back to front, each a list of functions (s, dy) ----

def warrior(dy, style='buzz', hair=HAIR, tunic=TUNIC):
    def sword(s):
        s.line(6, 33, 17, 3 + dy, '3')                         # the greatsword across the back
        s.line(7, 33, 18, 3 + dy, '5')
        s.line(14, 9 + dy, 20, 12 + dy, 'Y')                   # crossguard
        s.line(18, 2 + dy, 19, 0 + dy, 'y')                    # the grip over the shoulder
    return [lambda s: legs(s, dy), lambda s: torso(s, dy, tunic), lambda s: head(s, dy, hair, style), sword,
            lambda s: pauldrons(s, dy)]


def mage(dy, style=None, hair=HAIR, tunic=TUNIC):
    """style None: hooded; a hair style: bareheaded."""
    def staff(s):
        s.line(21, 38, 21, 2 + dy, 'y')
        s.ellipse(21, 2.5 + dy, 1.8, 2.2, ['t', 'T', 'D'], bias=.3)           # the rune crystal
    def hood(s):
        s.ellipse(12, 7 + dy, 5.5, 6, tunic, bias=.1)
        s.poly([(9, 2 + dy), (15, 2 + dy), (12, -2 + dy)], tunic, bias=.2)     # the point of the hood
        s.poly([(6, 10 + dy), (18, 10 + dy), (19, 16 + dy), (5, 16 + dy)], tunic, bias=0)   # hood on the shoulders
        for side in (-1, 1):                                   # long hair out of the hood
            s.line(12 + side * 6.5, 15 + dy, 12 + side * 6.5, 19 + dy, hair[1])
    if style:
        return [lambda s: torso(s, dy, tunic, robe=True), staff, lambda s: head(s, dy, hair, style)]
    return [lambda s: torso(s, dy, tunic, robe=True), staff, hood]


def priest(dy, style='bob', hair=HAIR, robe=WHITE):
    def mace(s):
        s.line(21, 27 + dy, 21, 33, '3')
        s.ellipse(21, 33.5, 1.8, 1.8, STEEL, bias=.2)
    def circlet(s):
        s.line(7.5, 6 + dy, 16.5, 6 + dy, 'Y')
    def trim(s):
        s.line(12, 14 + dy, 12, 38, 'B')                       # a stripe of the player's colour down the robe
    return [lambda s: torso(s, dy, robe, robe=True), trim, lambda s: head(s, dy, hair, style), circlet, mace]


def thief(dy, cowl_ramp=COWL, hair=HAIR, tunic=TUNIC, two_braids=False):
    def daggers(s):
        s.line(8, 21 + dy, 14, 27 + dy, '4')
        s.line(16, 21 + dy, 10, 27 + dy, '4')
        s.put(8, 21 + dy, 'y')
        s.put(16, 21 + dy, 'y')
    def cowl(s):
        s.ellipse(12, 7 + dy, 5.3, 5.8, cowl_ramp, bias=.1)
        s.poly([(5, 11 + dy), (19, 11 + dy), (20, 20 + dy), (12, 22 + dy), (4, 20 + dy)], cowl_ramp, bias=0)   # short cape
        if two_braids:
            braids(s, dy, hair)
        else:                                                  # a lock of the fringe at the side
            s.line(6.5, 9 + dy, 6.5, 12 + dy, hair[1])
    return [lambda s: legs(s, dy), lambda s: torso(s, dy, tunic), cowl, daggers]


def merchant(dy, style='bandana', hair=HAIR, tunic=TUNIC):
    def pack(s):
        s.poly([(4, 9 + dy), (20, 9 + dy), (20, 29 + dy), (4, 29 + dy)], PACK, bias=.1)   # the tall pack
        s.ellipse(12, 7.5 + dy, 9, 2.6, ['M', 'N', 'q'], bias=.2)                        # a rolled blanket on top
        s.line(4, 15 + dy, 19, 15 + dy, 'z')
        s.line(4, 21 + dy, 19, 21 + dy, 'z')
        s.ellipse(20.5, 24 + dy, 2, 2, ['2', '3', '4'], bias=.2)                          # a pot hanging off it
    return [lambda s: legs(s, dy), lambda s: torso(s, dy, tunic), pack, lambda s: head(s, dy, hair, style)]


def martial_artist(dy, style='topknot', hair=HAIR, tunic=TUNIC):
    def band(s):
        s.line(7, 5 + dy, 17, 5 + dy, 'R')
        s.line(13, 6 + dy, 17, 12 + dy, 'R')                   # the tails of the headband
        s.line(14, 6 + dy, 19, 11 + dy, 'r')
    return [lambda s: legs(s, dy), lambda s: torso(s, dy, tunic, bare_arms=True), lambda s: head(s, dy, hair, style), band]


def ranger(dy, hair=HAIR, tunic=TUNIC):
    def quiver(s):
        s.poly([(14, 8 + dy), (18, 6 + dy), (20, 22 + dy), (16, 24 + dy)], ['y', 'Y', 'Y'], bias=.1)
        for x, y in ((15, 6), (17, 5), (19, 6)):
            s.rows(x, y + dy - 2, ['W', 'R'])                   # fletchings
    def bow(s):
        s.line(3, 12 + dy, 2, 30, 'y')
        s.line(2.5, 12 + dy, 2.5, 30, 'Y')
    def hood(s):
        s.ellipse(12, 7 + dy, 5.4, 5.8, HOOD, bias=.1)
        s.poly([(6, 10 + dy), (18, 10 + dy), (18.5, 15 + dy), (5.5, 15 + dy)], HOOD, bias=0)
        braids(s, dy, hair, sides=(-1,))                       # one braid, down the left of the back
    return [lambda s: legs(s, dy), lambda s: torso(s, dy, tunic), hood, quiver, bow]


def paladin(dy, style='combed', hair=HAIR, tunic=TUNIC):
    def shield(s):
        s.poly([(6, 13 + dy), (18, 13 + dy), (18, 22 + dy), (12, 28 + dy), (6, 22 + dy)], STEEL, bias=.1)
        s.poly([(12, 15 + dy), (15, 19 + dy), (12, 23 + dy), (9, 19 + dy)], None, flat='Y')   # the gold diamond
        s.line(6, 13 + dy, 17, 13 + dy, 'y')
    return [lambda s: legs(s, dy), lambda s: torso(s, dy, tunic), lambda s: head(s, dy, hair, style),
            lambda s: pauldrons(s, dy), shield]


CLASSES = {'warrior': warrior, 'mage': mage, 'priest': priest, 'thief': thief, 'merchant': merchant,
           'martial_artist': martial_artist, 'ranger': ranger, 'paladin': paladin}


# The companions from behind: their class seen from the back, with their own hair and colours, as
# in their walking sprites. The battle looks for back_<id> before back_<class>.
COMPANIONS = {
    'oswin': lambda dy: warrior(dy, 'bald', ['u', 'U', 'n'], ['2', '3', '4']),
    'ilka': lambda dy: thief(dy, HOOD, ['y', 'Y', 'L'], ['u', 'U', 'n'], two_braids=True),
    'maelis': lambda dy: priest(dy, 'braid', ['r', 'R', 'o'], ['x', 'w', 'W']),
    'corvin': lambda dy: mage(dy, 'tail', ['1', '2', '4'], ['p', 'P', 'v']),
}


def frames(make):
    return [(name, layered(W, H, make(dy), ink='m').g) for name, dy in (('idle_0', 0), ('idle_1', 1))]


def sprites():
    out = []
    for i, (cid, make) in enumerate(CLASSES.items()):
        note = ('The party from behind, for battles where the whole party stands before a boss. 24x40,\n'
                'the head a third of the height or less; hair, tunic and skin use the walking sprites\' keys.') if i == 0 else None
        out.append((OUT, sprite_text(f'back_{cid}', W, H, frames(make), note)))
    for cid, make in COMPANIONS.items():
        out.append((OUT, sprite_text(f'back_{cid}', W, H, frames(make))))
    return out
