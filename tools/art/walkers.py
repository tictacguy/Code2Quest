"""Animals that walk about: the hen, the cat and the dog, in four directions, two steps each,
and a reaction when the hero comes up to them. The frames go into their sprites in
animals.sprite, after the poses they keep on the spot (f0..) and asleep (n0..):

  walk_down_0 walk_down_1   toward us
  walk_up_0   walk_up_1     away from us
  walk_left_0 walk_left_1   to the west
  walk_right_0 walk_right_1 to the east
  react_0 react_1 react_2   the hen flaps, the cat sits and swishes its tail, the dog jumps

16x16 like the rest of animals.sprite, outlined in line ink (m). Each side view is drawn
once and turned for the other side. Standard library only."""

E = '.' * 16


def mirror(rows):
    return [r[::-1] for r in rows]


def lift(rows, n=1):
    """The same pose n pixels higher: a step's bounce."""
    return rows[n:] + [E] * n


def bob(body, legs):
    """A step's bounce: the body a pixel higher, the legs a pixel longer under it."""
    return body[1:] + [legs[0]] + legs


def check(name, rows):
    assert len(rows) == 16 and all(len(r) == 16 for r in rows), (name, [len(r) for r in rows])
    return rows


# ---- the hen: white, a red comb, yellow beak and legs ----------------------------------------

HEN_SIDE = [                                   # facing east
    E, E, E, E, E,
    "........mm......",
    ".......mRRm.....",
    "......mWWWm.....",
    "......mWmWYm....",
    ".mm...mWWWYYm...",
    "mW4m..mWWWm.....",
    "mWW4mmWWW4m.....",
    ".mWWWWWWW4m.....",
    ".m4WWWWW44m.....",
    "..m444444m......",
]
HEN_RIGHT_0 = HEN_SIDE + ["...mY...mY......"]
HEN_RIGHT_1 = bob(HEN_SIDE, ["....mYmY........"])

HEN_FRONT = [
    E, E, E, E,
    ".......mm.......",
    "......mRRm......",
    ".....mWWWWm.....",
    ".....mmWWmm.....",
    ".....mWYYWm.....",
    "......mRRm......",
    "....mmWWWWmm....",
    "...mWWWWWWWWm...",
    "...mWWWWWWW4m...",
    "...m4WWWWW44m...",
    "....m444444m....",
]
HEN_DOWN_0 = HEN_FRONT + [".....mY..mY....."]
HEN_DOWN_1 = bob(HEN_FRONT, ["......mYmY......"])

HEN_BACK = [
    E, E, E, E,
    ".......mm.......",
    "......mRRm......",
    ".....mmWWmm.....",
    "....mWmWWmWm....",
    "....mW4mm4Wm....",
    ".....m4WW4m.....",
    "....mmWWWWmm....",
    "...mWWWWWWWWm...",
    "...mWWWWWWW4m...",
    "...m4WWWWW44m...",
    "....m444444m....",
]
HEN_UP_0 = HEN_BACK + [".....mY..mY....."]
HEN_UP_1 = bob(HEN_BACK, ["......mYmY......"])

HEN_FLAP = [                                    # facing east, wings up, out, down
    [E, E, E, E,
     "........mm......",
     ".......mRRm.....",
     "..mm..mWWWm.....",
     ".mWWm.mWmWYm....",
     "mWW4m.mWWWYYm...",
     "mW4mmmmWWWm.....",
     ".mmWWWWWW4m.....",
     ".mWWWWWWW4m.....",
     ".m4WWWWW44m.....",
     "..m444444m......",
     "...mY..mY.......",
     E],
    [E, E, E, E, E,
     "........mm......",
     ".......mRRm.....",
     "......mWWWm.....",
     "mmmm..mWmWYm....",
     "mWWWmmmWWWYYm...",
     ".m44WWWWWWm.....",
     "..mmWWWWW4m.....",
     ".mWWWWWWW4m.....",
     ".m4WWWWW44m.....",
     "..m444444m......",
     "...mY..mY......."],
    HEN_RIGHT_0,
]


# ---- the cat: orange, a tan belly and stripes ------------------------------------------------

CAT_SIDE = [                                    # facing east
    E, E, E, E, E,
    "............m.m.",
    "...........mOmOm",
    "..m........mOOOm",
    ".mOm.......mOmOm",
    ".mOm..mmmmmmOOm.",
    "..mOmmnOnOnOOm..",
    "...mOOOnOnOOOm..",
    "...mOOOOOOOOm...",
    "...mOmmmmmmOm...",
]
CAT_RIGHT_0 = CAT_SIDE + ["...mOm....mOm...", "...mmm....mmm..."]
CAT_RIGHT_1 = CAT_SIDE + ["....mOm..mOm....", "....mmm..mmm...."]

CAT_FACE = [
    E, E, E, E, E,
    ".....m.....m....",
    "....mOm...mOm...",
    "....mOOmmmOOm...",
    "....mOmOOOmOm...",
    "....mOOOnOOOm...",
    ".....mmOOOmm....",
    "....mOOnOnOOm...",
    "....mOOnOnOOm...",
    "....mOOOOOOOm...",
]
CAT_DOWN_0 = CAT_FACE + [".....mOm.mOm....", ".....mmm.mmm...."]
CAT_DOWN_1 = bob(CAT_FACE, [".....mOm.mOm....", "......mm.mmm...."])

CAT_BACK = [
    E, E, E, E, E,
    ".....m.....m....",
    "....mOm...mOm...",
    "....mOOmmmOOm...",
    "....mOOOOOOOm...",
    ".....mmOOOmm..m.",
    "....mOnOOOnOmmOm",
    "....mOnOOOnOmOm.",
    "....mOOOOOOOOm..",
    "....mOOOOOOOm...",
]
CAT_UP_0 = CAT_BACK + [".....mOm.mOm....", ".....mmm.mmm...."]
CAT_UP_1 = bob(CAT_BACK, [".....mOm.mOm....", ".....mmm.mm....."])

CAT_SIT = [                                     # sitting up toward us, eyes shut, purring
    E, E, E, E,
    ".....m.....m....",
    "....mOm...mOm...",
    "....mOOmmmOOm...",
    "....mmOOOOOmm...",
    "....mOOOnOOOm...",
    ".....mmOOOmm....",
    "....mOOnOnOOm...",
    "...mOOOnOnOOOm..",
    "...mOOOOOOOOOm..",
    "...mOOOOOOOOOm..",
    "....mOmmmmmOm...",
    "....mmm...mmm...",
]
CAT_SWISH = [
    CAT_SIT[:12] + ["...mOOOOOOOOOmm.", "...mOOOOOOOOOmOm", "....mOmmmmmOm.m.", "....mmm...mmm..."],
    CAT_SIT[:12] + ["...mOOOOOOOOOm..", "...mOOOOOOOOOmmm", "....mOmmmmmOmOOm", "....mmm...mmmmm."],
    CAT_SIT[:12] + [".mmOOOOOOOOOOm..", "mOmOOOOOOOOOOm..", ".m.mOmmmmmOm....", "....mmm...mmm..."],
]


# ---- the dog: brown, a pale muzzle and chest -------------------------------------------------

DOG_SIDE = [                                    # facing west
    E, E, E, E, E,
    "..mm............",
    ".mUnm...........",
    "mnnmnnm.........",
    "unnnnSm.....mm..",
    ".mmSSnmmmmmmnUm.",
    "...mSSnnnnnnnUm.",
    "...mSnnnnnnnUm..",
    "...mnnUUUUnnUm..",
]
DOG_LEFT_0 = DOG_SIDE + ["...mnmnm.mnmnm..", "...mnmnm.mnmnm..", "...mmmmm.mmmmm.."]
DOG_LEFT_1 = DOG_SIDE + ["...mnmnm.mnmnm..", "..mnm.mnmnm.mnm.", "..mmm.mmmmm.mmm."]

DOG_FACE = [
    E, E, E,
    ".....mmmmmm.....",
    "...mmnnnnnnmm...",
    "..mUmnnnnnnmUm..",
    "..mUmnmnnmnmUm..",
    "..mUmnnSSnnmUm..",
    "...mmnSSSSnmm...",
    ".....mSmmSm.....",
    "....mmnSSnmm....",
    "...mnnSSSSnnm...",
    "...mnnSSSSnnm...",
    "...mnnnnnnnnm...",
]
DOG_DOWN_0 = DOG_FACE + ["...mnm.mm.mnm...", "...mmm....mmm..."]
DOG_DOWN_1 = bob(DOG_FACE, ["...mnm.mm.mnm...", "....mm....mmm..."])

DOG_BACK = [
    E, E, E,
    ".....mmmmmm.....",
    "...mmnnnnnnmm...",
    "..mUmnnnnnnmUm..",
    "..mUmnnnnnnmUm..",
    "..mUmnnnnnnmUm..",
    "...mmmnnnnmm.mm.",
    "....mnnnnnnmmUm.",
    "...mnnnnUnnnUm..",
    "...mnnnnUnnnm...",
    "...mnnnnUnnnm...",
    "...mnnnnnnnnm...",
]
DOG_UP_0 = DOG_BACK + ["...mnm....mnm...", "...mmm....mmm..."]
DOG_UP_1 = bob(DOG_BACK, ["...mnm....mnm...", "....mm....mmm..."])

DOG_JUMP = [                                    # toward us, up on its hind legs, the tail going
    lift(DOG_FACE[:13] + ["...mnnnnnnnnm.m.", "...mnm....mnmUm.", "...mmm....mmm..."], 2),
    lift(DOG_FACE[:13] + ["...mnnnnnnnnm...", "...mnm....mnmmUm", "...mmm....mmm.m."], 1),
    DOG_FACE[:13] + [".m.mnnnnnnnnm...", "mUmmnm....mnm...", ".m.mmm....mmm..."],
]


def frames(species):
    """The walking and reacting frames of a species, by name, as lists of characters."""
    out = {
        'hen': [('walk_down', (HEN_DOWN_0, HEN_DOWN_1)), ('walk_up', (HEN_UP_0, HEN_UP_1)),
                ('walk_left', (mirror(HEN_RIGHT_0), mirror(HEN_RIGHT_1))), ('walk_right', (HEN_RIGHT_0, HEN_RIGHT_1)),
                ('react', HEN_FLAP)],
        'cat': [('walk_down', (CAT_DOWN_0, CAT_DOWN_1)), ('walk_up', (CAT_UP_0, CAT_UP_1)),
                ('walk_left', (mirror(CAT_RIGHT_0), mirror(CAT_RIGHT_1))), ('walk_right', (CAT_RIGHT_0, CAT_RIGHT_1)),
                ('react', CAT_SWISH)],
        'dog': [('walk_down', (DOG_DOWN_0, DOG_DOWN_1)), ('walk_up', (DOG_UP_0, DOG_UP_1)),
                ('walk_left', (DOG_LEFT_0, DOG_LEFT_1)), ('walk_right', (mirror(DOG_LEFT_0), mirror(DOG_LEFT_1))),
                ('react', DOG_JUMP)],
    }[species]
    return [(f'{name}_{i}', [list(r) for r in check(f'{species} {name}_{i}', rows)])
            for name, poses in out for i, rows in enumerate(poses)]
