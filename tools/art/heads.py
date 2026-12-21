"""Hair styles for the people in people.py: one head template per style, 16 wide, for the views
down, left and up (right is the mirror of left). Same letters as people.HEADS: h H I hair
dark/mid/light, k s S skin, r blush, e eye, o O x hood. A template may run past the usual ten
rows; the extra rows fall over the shoulders. The face sits where the 'short' head has it, so
every style fits every body."""


def over(base, rows):
    """base with rows laid on top: a '.' keeps the base, any other letter replaces it,
    and a '_' clears the pixel."""
    out = []
    for i in range(max(len(base), len(rows))):
        b = base[i] if i < len(base) else '.' * 16
        r = (rows[i] if i < len(rows) else '').ljust(16, '.')
        out.append(''.join('.' if rc == '_' else (bc if rc == '.' else rc) for bc, rc in zip(b, r)))
    return out


SHORT_DOWN = [
    '.....hhhhhh.....',
    '...hhHHHHHHhh...',
    '..hHHHIIIIHHHh..',
    '.hHHIIHHHHHHHHh.',
    '.hHHHHHHHHHHHHh.',
    '.hHHSHHSSHHSHHh.',
    '.hHsSeSSSSeSsHh.',
    '.hhsSeSSSSeSshh.',
    '..hsrSSSSSSrsh..',
    '....kssssssk....',
]
SHORT_LEFT = [
    '.....hhhhhh.....',
    '...hhHHHHHHhh...',
    '..hHHIIIHHHHHh..',
    '.hHIIHHHHHHHHHh.',
    '.hHHHHHHHHHHHHh.',
    '.hSSHSHHHHHHHHh.',
    '.SSeSSSkHHHHHHh.',
    'SSSeSSskHHHHHHh.',
    '.rSSSskHHHHHHhh.',
    '..kssskhhhhhh...',
]
SHORT_UP = [
    '.....hhhhhh.....',
    '...hhHHHHHHhh...',
    '..hHHHIIIIHHHh..',
    '.hHHIIHHHHHHHHh.',
    '.hHHHHHHHHHHHHh.',
    '.hHHHHHHHHHHHHh.',
    '.hHHHHHHHHHHHHh.',
    '.hhHHHHHHHHHHhh.',
    '..hhhHHHHHHhhh..',
    '....hhhhhhhh....',
]
# a face with no hair round it, for the styles that pull the hair back or have none
FACE_DOWN = [
    '................',
    '................',
    '................',
    '................',
    '................',
    '..sSSSSSSSSSSs..',
    '.ksSSeSSSSeSSsk.',
    '.ksSSeSSSSeSSsk.',
    '..ksrSSSSSSrsk..',
    '....kssssssk....',
]

STYLES = {}

# spiky: short hair standing up in points (warrior)
STYLES['spiky'] = {
    'down': over(SHORT_DOWN, [
        '..h.h.hh.hh.h.h.',
        '.hHhHhHHhHHhHhh.',
        '.hHHHHIIIIHHHHh.',
        '.',
        '.',
        '.hHHSHSSHSSHSHh.',
        '.',
        '..hsSeSSSSeSsh..',
        '...srSSSSSSrs...',
    ]),
    'left': over(SHORT_LEFT, [
        '...h.h.hh.h.h...',
        '..hHhHhHHhHhHhh.',
        '.hHHIIIHHHHHHHHh',
        '.hHIIHHHHHHHHHHh',
        '.hHHHHHHHHHHHHh.',
        '.hSHSSHHHHHHHHh.',
        '.SSeSSSkHHHHHh..',
        'SSSeSSskHHHHh...',
        '.rSSSskhHHHh....',
        '..kssskkhhh.....',
    ]),
    'up': over(SHORT_UP, [
        '..h.h.hh.hh.h.h.',
        '.hHhHhHHhHHhHhh.',
        '.hHHHHIIIIHHHHh.',
        '.',
        '.',
        '.',
        '.',
        '..hHHHHHHHHHHh..',
        '...hhhhhhhhhh...',
        '....kssssssk....',
    ]),
}

# crop: cut close and flat on top, the forehead clear (paladin)
STYLES['crop'] = {
    'down': [
        '................',
        '...hhhhhhhhhh...',
        '..hHHHIIIIHHHh..',
        '.hHHIIHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hhSSSSSSSSSShh.',
        '.ksSSeSSSSeSSsk.',
        '.ksSSeSSSSeSSsk.',
        '..ksrSSSSSSrsk..',
        '....kssssssk....',
    ],
    'left': [
        '................',
        '...hhhhhhhhhh...',
        '..hHHIIIHHHHHh..',
        '.hHIIHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.SSSSSShHHHHHHh.',
        '.SSeSSSkkHHHHHh.',
        'SSSeSSsksHHHHh..',
        '.rSSSsskkhhhh...',
        '..kssssskk......',
    ],
    'up': [
        '................',
        '...hhhhhhhhhh...',
        '..hHHHIIIIHHHh..',
        '.hHHIIHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.khHHHHHHHHHHhk.',
        '.khhHHHHHHHHhhk.',
        '..kshhhhhhhhsk..',
        '....kssssssk....',
    ],
}

# bob: parted in the middle, cut level at the jaw (priest)
STYLES['bob'] = {
    'down': [
        '.....hhhhhh.....',
        '...hhHHHhHHhh...',
        '..hHHIIhIIIHHh..',
        '.hHHIIHhHHHHHHh.',
        '.hHHHHhhhHHHHHh.',
        '.hHHHSSSSSSHHHh.',
        '.hHHSeSSSSeSHHh.',
        '.hHHSeSSSSeSHHh.',
        '.hHHrSSSSSSrHHh.',
        '.hhhhkssssskhhh.',
    ],
    'left': [
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hHHIIIHHHHHh..',
        '.hHIIHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hSSSHHHHHHHHHh.',
        '.SSeSShHHHHHHHh.',
        'SSSeSShHHHHHHHh.',
        '.rSSSshHHHHHHHh.',
        '..ksskhhhhhhhhh.',
    ],
    'up': [
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hHHHIIIIHHHh..',
        '.hHHIIHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hhhhhhhhhhhhhh.',
    ],
}

# tied: combed back into a tail at the nape, the forehead clear (merchant)
STYLES['tied'] = {
    'down': over(FACE_DOWN, [
        '................',
        '....hhhhhhhh....',
        '...hHHIIIIHHh...',
        '..hHIIHHHHHHHh..',
        '.hHHHHHHHHHHHHh.',
        '.hHS...........h',
        '.h............hH',
        '.............khH',
        '..............hh',
    ]),
    'left': [
        '................',
        '....hhhhhhhh....',
        '...hHIIIHHHHh...',
        '..hIIHHHHHHHHh..',
        '.hHHHHHHHHHHHhh.',
        '.SSSSSHHHHHHhHHh',
        '.SSeSSSkHHHHhHHh',
        'SSSeSSskkHHhhHHh',
        '.rSSSsskkhh.hHh.',
        '..kssssskk..hHh.',
        '............hHh.',
        '.............h..',
    ],
    'up': [
        '................',
        '....hhhhhhhh....',
        '...hHHIIIIHHh...',
        '..hHIIHHHHHHHh..',
        '.hHHHHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.khHHHHHHHHHHhk.',
        '.kkhhHHhhHHhhkk.',
        '..kssshHHhsssk..',
        '....kshHHhsk....',
        '......hHHh......',
        '.......hh.......',
    ],
}

# topknot: the sides shaved to a shadow, a knot on the crown (martial artist)
STYLES['topknot'] = {
    'down': [
        '......hHHh......',
        '.....hHIIHh.....',
        '...kkhhHHhhkk...',
        '..ksSSSSSSSSsk..',
        '.kssSSSSSSSSssk.',
        '.ksSSSSSSSSSSsk.',
        '.ksSSeSSSSeSSsk.',
        '.ksSSeSSSSeSSsk.',
        '..ksrSSSSSSrsk..',
        '....kssssssk....',
    ],
    'left': [
        '.......hHHh.....',
        '......hHIIHh....',
        '....kkkhhhhkk...',
        '..kSSSSSSsssskk.',
        '.kSSSSSSSssssk..',
        '.SSSSSSSsssssk..',
        '.SSeSSSkssssssk.',
        'SSSeSSsksssssk..',
        '.rSSSsskssssk...',
        '..kssssskkkk....',
    ],
    'up': [
        '......hHHh......',
        '.....hHIIHh.....',
        '...kkhhHHhhkk...',
        '..kssssssssssk..',
        '.kssssssssssssk.',
        '.kssssssssssssk.',
        '.kssssssssssssk.',
        '.kkssssssssssk..',
        '..kkssssssssk...',
        '....kssssssk....',
    ],
}

# bald: a bare crown with a shine and a fringe of hair round the back (elder, a villager)
STYLES['bald'] = {
    'down': [
        '................',
        '.....kkkkkk.....',
        '...kkSSWSSSkk...',
        '..kSSWSSSSSSSk..',
        '.ksSSSSSSSSSSsk.',
        '.hsSSSSSSSSSSsh.',
        '.hsSSeSSSSeSSsh.',
        '.hhSSeSSSSeSShh.',
        '..ksrSSSSSSrsk..',
        '....kssssssk....',
    ],
    'left': [
        '................',
        '.....kkkkkk.....',
        '...kkSSWSSSkk...',
        '..kSSWSSSSSSSk..',
        '.kSSSSSSSSSssk..',
        '.SSSSSSksssshh..',
        '.SSeSSSkhHHHHh..',
        'SSSeSSskhHHHh...',
        '.rSSSskhhhhh....',
        '..kssskk........',
    ],
    'up': [
        '................',
        '.....kkkkkk.....',
        '...kkSSSSSSkk...',
        '..kSSSSSSSSSSk..',
        '.kSSSSSSSSSSSsk.',
        '.kSSSSSSSSSSSsk.',
        '.hhSSSSSSSSSShh.',
        '.hHhhhhhhhhhhHh.',
        '..hHHHHHHHHHHh..',
        '....hhhhhhhh....',
    ],
}

# curly: a round mop of curls, bigger than the head (villagers, the child)
STYLES['curly'] = {
    'down': [
        '...hh.hhhh.hh...',
        '..hHHhHHHHhHHh..',
        '.hHIHHIIHHIHHHh.',
        'hHIHHHHHHHHIHHHh',
        'hHHHIHHIHHHHIHHh',
        'hHHSHSSHSSHSHHHh',
        '.hHsSeSSSSeSsHh.',
        '.hhsSeSSSSeSshh.',
        '..hsrSSSSSSrsh..',
        '....kssssssk....',
    ],
    'left': [
        '...hh.hhhh.hh...',
        '..hHHhHHHHhHHh..',
        '.hHIHHIIHHIHHHh.',
        'hHIHHHHHHHHIHHHh',
        'hHHHIHHIHHHHIHHh',
        '.hSSHSHHHIHHHHHh',
        '.SSeSSSkHHHIHHh.',
        'SSSeSSskHIHHHHh.',
        '.rSSSskhHHHIHh..',
        '..kssskhhhhhh...',
    ],
    'up': [
        '...hh.hhhh.hh...',
        '..hHHhHHHHhHHh..',
        '.hHIHHIIHHIHHHh.',
        'hHIHHHHHHHHIHHHh',
        'hHHHIHHIHHHHIHHh',
        'hHHIHHHHHIHHHHHh',
        '.hHHHHIHHHHHIHh.',
        '.hhHIHHHHIHHHhh.',
        '..hhhHHHHHHhhh..',
        '....hhhhhhhh....',
    ],
}

# braid: drawn back, one long braid over the right shoulder (Maelis, a villager)
STYLES['braid'] = {
    'down': [
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hHHHIIIIHHHh..',
        '.hHHIIHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hHSSSSSSSSSSHh.',
        '.hhSSeSSSSeSShh.',
        '..ksSeSSSSeSsHh.',
        '..ksrSSSSSSrhHh.',
        '....kssssssk.hHh',
        '.............hHh',
        '............hHh.',
        '............hIh.',
        '.............h..',
    ],
    'left': [
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hHHIIIHHHHHh..',
        '.hHIIHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.SSSSSHHHHHHHHh.',
        '.SSeSSSkHHHHHHh.',
        'SSSeSSskHHHHHHh.',
        '.rSSSsskhHHHHh..',
        '..ksssskkhHh....',
        '.........hHh....',
        '..........hHh...',
        '..........hIh...',
        '...........h....',
    ],
    'up': [
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hHHHIIIIHHHh..',
        '.hHHIIHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.khHHHHHHHHHHhk.',
        '..khhHHHHHHhhk..',
        '...kshhHHhhsk...',
        '....kshHHhsk....',
        '......hHHh......',
        '.......hHh......',
        '......hHh.......',
        '......hIh.......',
    ],
}

# tail: long and loose to the shoulders, tied low behind (Corvin)
STYLES['tail'] = {
    'down': [
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hHHHIIIIHHHh..',
        '.hHHIIHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hHHSSSSSSSSHHh.',
        '.hHsSeSSSSeSsHh.',
        '.hHsSeSSSSeSsHh.',
        '.hHhrSSSSSSrhHh.',
        '.hHh.kssssk.hHh.',
        '..h..........h..',
    ],
    'left': [
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hHHIIIHHHHHh..',
        '.hHIIHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hSSSSHHHHHHHHh.',
        '.SSeSSSkHHHHHHh.',
        'SSSeSSskHHHHHHh.',
        '.rSSSskhHHHHHHh.',
        '..ksssskhHHHHh..',
        '.........hHHh...',
        '..........hHh...',
        '..........hh....',
    ],
    'up': [
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hHHHIIIIHHHh..',
        '.hHHIIHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hHHHHhhhhHHHHh.',
        '.hHHhhHHHHhhHHh.',
        '..hh..hHHh..hh..',
        '......hHHh......',
        '.......hh.......',
    ],
}

# pigtails: two short tails tied at the sides (the child, a villager)
STYLES['pigtails'] = {
    'down': over(SHORT_DOWN, [
        '.',
        '.',
        '.',
        '.',
        '.',
        '.',
        'hhHsSeSSSSeSsHhh',
        'hHhsSeSSSSeSshHh',
        'hHhhrSSSSSSrhhHh',
        '.hh.kssssssk.hh.',
    ]),
    'left': over(SHORT_LEFT, [
        '.',
        '.',
        '.',
        '.',
        '.',
        '.',
        '.SSeSSSkHHHHHHhh',
        'SSSeSSskHHHHHhHh',
        '.rSSSskHHHHHhhHh',
        '..kssskhhhhhh.hh',
    ]),
    'up': over(SHORT_UP, [
        '.',
        '.',
        '.',
        '.',
        '.',
        '.',
        'hhHHHHHHHHHHHHhh',
        'hHhHHHHHHHHHHhHh',
        'hHhhhHHHHHHhhhHh',
        '.hh.hhhhhhhh.hh.',
    ]),
}

HOOD = {
    'down': [
        '......oooo......',
        '....ooOOxxoo....',
        '...oOOxxOOOOo...',
        '..oOxxOOOOOOOo..',
        '.oOxOOOOOOOOOOo.',
        '.oOOohHHHHhoOOo.',
        '.oOosSeSSeSsoOo.',
        '.oOosSeSSeSsoOo.',
        '.oOOorSSSSroOOo.',
        '..oOOoksskoOOo..',
    ],
    'left': [
        '......oooo......',
        '....ooOOxxoo....',
        '...oOOxxOOOOo...',
        '..oOxxOOOOOOOo..',
        '.oOxOOOOOOOOOOo.',
        '.ohHHoOOOOOOOOo.',
        '.SeSSoOOOOOOOOo.',
        'SSeSsoOOOOOOOOo.',
        '.rSskoOOOOOOOoo.',
        '..kssoOOOOOOoo..',
    ],
    'up': [
        '......oooo......',
        '....ooOOxxoo....',
        '...oOOxxOOOOo...',
        '..oOxxOOOOOOOo..',
        '.oOxOOOOOOOOOOo.',
        '.oOOOOOOOOOOOOo.',
        '.oOOOOOOOOOOOOo.',
        '.oOOOOOOOOOOOOo.',
        '.ooOOOOOOOOOOoo.',
        '..ooOOOOOOOOoo..',
    ],
}

# hood_long: long hair falling out of the hood onto the chest (mage)
STYLES['hood_long'] = {
    'down': over(HOOD['down'], [
        '.', '.', '.', '.', '.',
        '.oOohHHHHHHhoOo.',
        '.oOhsSeSSeSshOo.',
        '.oOhsSeSSeSshOo.',
        '.oOhHrSSSSrHhOo.',
        '..ohHhksskhHho..',
        '...hHh....hHh...',
        '...hh......hh...',
    ]),
    'left': over(HOOD['left'], [
        '.', '.', '.', '.', '.',
        '.ohHHhOOOOOOOOo.',
        '.SeSShoOOOOOOOo.',
        'SSeSshoOOOOOOOo.',
        '.rSskhoOOOOOOoo.',
        '..ksshHoOOOOoo..',
        '.....hHh........',
        '.....hh.........',
    ]),
    'up': HOOD['up'],
}

# hood_fringe: a long fringe slanting over one eye (thief)
STYLES['hood_fringe'] = {
    'down': over(HOOD['down'], [
        '.', '.', '.', '.',
        '.oOxOOhhhOOOOOo.',
        '.oOhHHHHHHhoOOo.',
        '.oOhHHhSSeSsoOo.',
        '.oOosHhSSeSsoOo.',
    ]),
    'left': over(HOOD['left'], [
        '.', '.', '.', '.',
        '.ohhhOOOOOOOOOo.',
        'hHHHhoOOOOOOOOo.',
        '.hHhSoOOOOOOOOo.',
        'SShSsoOOOOOOOOo.',
    ]),
    'up': HOOD['up'],
}

# hood_deep: hood_fringe with the face set back inside the hood's opening, so from the side the
# rim of the hood runs in front of the brow and under the chin (Wynne)
STYLES['hood_deep'] = {
    'down': STYLES['hood_fringe']['down'],
    'left': over(HOOD['left'], [
        '.', '.', '.', '.',
        '.oxxxOOOOOOOOOo.',
        '.oxhHHoOOOOOOOo.',
        '.oxSeSoOOOOOOOo.',
        '.oxSSskOOOOOOOo.',
        '.oxrSskOOOOOOoo.',
        '..oxxxoOOOOOoo..',
    ]),
    'up': HOOD['up'],
}

# hood_braid: one braid out of the hood, down the right side (ranger)
STYLES['hood_braid'] = {
    'down': over(HOOD['down'], [
        '.', '.', '.', '.', '.', '.', '.', '.',
        '.oOOorSSSSroOhh.',
        '..oOOoksskoOhHh.',
        '............hHh.',
        '...........hHh..',
        '...........hIh..',
        '............h...',
    ]),
    'left': over(HOOD['left'], [
        '.', '.', '.', '.', '.', '.', '.', '.', '.',
        '..kssoOOOOOOoohh',
        '.............hHh',
        '............hHh.',
        '............hIh.',
        '.............h..',
    ]),
    'up': over(HOOD['up'], [
        '.', '.', '.', '.', '.', '.', '.', '.',
        '.ooOOOOhhOOOOoo.',
        '..ooOOOhHOOOoo..',
        '.......hHh......',
        '......hHh.......',
        '......hIh.......',
        '.......h........',
    ]),
}

# hood_braids: two braids out of the hood, one each side (Ilka)
STYLES['hood_braids'] = {
    'down': over(HOOD['down'], [
        '.', '.', '.', '.', '.', '.', '.', '.',
        '.hhOorSSSSroOhh.',
        '.hHhOoksskoOhHh.',
        '.hHh........hHh.',
        '..hIh......hIh..',
        '...h........h...',
    ]),
    'left': over(HOOD['left'], [
        '.', '.', '.', '.', '.', '.', '.', '.', '.',
        '..kssohhOOOOoo..',
        '......hHh.......',
        '.......hIh......',
        '........h.......',
    ]),
    'up': over(HOOD['up'], [
        '.', '.', '.', '.', '.', '.', '.', '.',
        '.hhOOOOOOOOOOhh.',
        '.hHhOOOOOOOOhHh.',
        '.hHh........hHh.',
        '..hIh......hIh..',
        '...h........h...',
    ]),
}

# kerchief: a cloth tied over the hair, knotted at the nape, a curl showing (innkeeper)
STYLES['kerchief'] = {
    'down': [
        '.....oooooo.....',
        '...ooOOxxOOoo...',
        '..oOOxxOOOOOOo..',
        '.oOxOOOOOOOOOOo.',
        '.ooOOOOOOOOOOoo.',
        '.hhSSSSSSSSSShh.',
        '.hHsSeSSSSeSsHh.',
        '.hhsSeSSSSeSshh.',
        '..hsrSSSSSSrsh..',
        '....kssssssk....',
    ],
    'left': [
        '.....oooooo.....',
        '...ooOOxxOOoo...',
        '..oOxxOOOOOOOo..',
        '.oOxOOOOOOOOOOo.',
        '.ooOOOOOOOOOOOoo',
        '.SSSSShhHHHHhoOo',
        '.SSeSSSkHHHHHhoO',
        'SSSeSSskHHHHHh.o',
        '.rSSSskhHHHHh...',
        '..kssskkhhhh....',
    ],
    'up': [
        '.....oooooo.....',
        '...ooOOxxOOoo...',
        '..oOOxxOOOOOOo..',
        '.oOxOOOOOOOOOOo.',
        '.ooOOOOOOOOOOoo.',
        '.hHHHHHooHHHHHh.',
        '.hHHHHoOOoHHHHh.',
        '.hhHHHoOOoHHHhh.',
        '..hhhHHooHHhhh..',
        '....hhhhhhhh....',
    ],
}

# buzz: clipped close all over, a thin dark cap over the skull (warrior)
STYLES['buzz'] = {
    'down': [
        '................',
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hHHHHHHHHHHh..',
        '.khHHHHHHHHHHhk.',
        '.ksSSSSSSSSSSsk.',
        '.ksSSeSSSSeSSsk.',
        '.ksSSeSSSSeSSsk.',
        '..ksrSSSSSSrsk..',
        '....kssssssk....',
    ],
    'left': [
        '................',
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hHHHHHHHHHHh..',
        '.hHHHHHHHHHHHHh.',
        '.SSSSSSkhHHHHHh.',
        '.SSeSSSkkhHHHHh.',
        '.SSeSSsksshHHh..',
        '.rSSSsskkkhh....',
        '..kssssskk......',
    ],
    'up': [
        '................',
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hHHHHHHHHHHh..',
        '.hHHHHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.khHHHHHHHHHHhk.',
        '.kkhHHHHHHHHhkk.',
        '..kshhhhhhhhsk..',
        '....kssssssk....',
    ],
}

# combed: parted on the left and combed across in one smooth wave (paladin)
STYLES['combed'] = {
    'down': [
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hHhIIIIIIHHh..',
        '.hHHhHHIIIIIHHh.',
        '.hHHhHHHHHHHHHh.',
        '.hHSSHHHHHHHHHh.',
        '.hhsSeSSSSeSHhh.',
        '.hksSeSSSSeSskh.',
        '..ksrSSSSSSrsk..',
        '....kssssssk....',
    ],
    'left': [
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hIIIIIHHHHHh..',
        '.hHHHIIIHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.SSHHHHHHHHHHHh.',
        '.SSeSSSkHHHHHHh.',
        '.SSeSSskkHHHHh..',
        '.rSSSsskkhhhh...',
        '..kssssskk......',
    ],
    'up': [
        '.....hhhhhh.....',
        '...hhHHHHHHhh...',
        '..hHhIIIIIIHHh..',
        '.hHHhHHIIIIIHHh.',
        '.hHHhHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.hHHHHHHHHHHHHh.',
        '.khHHHHHHHHHHhk.',
        '..khhhhhhhhhhk..',
        '....kssssssk....',
    ],
}

# bandana: the tied style under a cloth band knotted at the back (merchant)
STYLES['bandana'] = {
    'down': over(STYLES['tied']['down'], [
        '.',
        '....oooooooo....',
        '...oOOxxxxOOo...',
        '..oOOOOOOOOOOo..',
    ]),
    'left': over(STYLES['tied']['left'], [
        '.',
        '....oooooooo....',
        '...oOxxxOOOOo...',
        '..oOOOOOOOOOOoo.',
        '.............oOo',
        '..............o.',
    ]),
    'up': over(STYLES['tied']['up'], [
        '.',
        '....oooooooo....',
        '...oOOxxxxOOo...',
        '..oOOOOOOOOOOo..',
        '......oOOo......',
        '.....oO..Oo.....',
    ]),
}


def tidy(rows, view):
    """Every head gets the same two touches: in profile nothing juts out in front of the face
    (the nose is the cheek's own edge), and the upper pixel of each eye takes its own key, '!',
    so a skin recolour can light it."""
    rows = list(rows)
    if view == 'left':
        rows = ['.' + r[1:] if r[:1] == 'S' else r for r in rows]
    for i in range(len(rows) - 1):
        below = rows[i + 1]
        rows[i] = ''.join('!' if c == 'e' and x < len(below) and below[x] == 'e' else c
                          for x, c in enumerate(rows[i]))
    return rows
