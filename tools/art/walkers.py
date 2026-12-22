"""Animals that walk about: the hen, the cat, the dog, the gull, the crow, the crab and the
sheep, in four directions (the crab only sideways), two steps each, and a reaction when the hero
comes up to them. The frames go into their sprites (animals.sprite, the sheep in wilds.sprite),
after the poses they keep on the spot (f0..) and asleep (n0..):

  walk_down_0 walk_down_1   toward us
  walk_up_0   walk_up_1     away from us
  walk_left_0 walk_left_1   to the west
  walk_right_0 walk_right_1 to the east
  react_0 react_1 react_2   the hen flaps, the cat sits and swishes its tail, the dog jumps,
                            the gull and the crow take off, the crab raises its claws, the
                            sheep starts as it bleats
  fly_0 fly_1               the gull and the crow in the air, wings up and down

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



# ---- the gull: white, grey wings, yellow beak and legs ----------------------------------------

GULL_SIDE = [                                   # facing east
    E, E, E, E, E, E,
    "........mmm.....",
    ".......mWWWm....",
    ".......mWmWYYm..",
    "...mmmmmWWWmm...",
    "..mllll4WWWm....",
    ".mll44WWWW4m....",
    "..mmllWWW4m.....",
    "....mmm44m......",
]
GULL_RIGHT_0 = GULL_SIDE + [".......mYm......", "......mYYm......"]
GULL_RIGHT_1 = bob(GULL_SIDE, ["......mY.mY.....", ".....mYY.mYY...."])
GULL_FRONT = [
    E, E, E, E, E,
    "......mmmm......",
    ".....mWWWWm.....",
    ".....mmWWmm.....",
    "......mYYm......",
    "....mmmWWmmm....",
    "...mlmWWWWmlm...",
    "...mlWWWWWWlm...",
    "...mlWWWWW4lm...",
    "....mm4444mm....",
]
GULL_DOWN_0 = GULL_FRONT + [".....mY..mY.....", "....mYY..mYY...."]
GULL_DOWN_1 = bob(GULL_FRONT, ["......mY.mY.....", ".....mYY.mYY...."])
GULL_BACK = [
    E, E, E, E, E,
    "......mmmm......",
    ".....mWWWWm.....",
    ".....mWWWWm.....",
    "......mWWm......",
    "....mmmWWmmm....",
    "...mllllllllm...",
    "...mll4ll4llm...",
    "...mllllllllm...",
    "....mmWWWWmm....",
]
GULL_UP_0 = GULL_BACK + [".....mY..mY.....", "....mYY..mYY...."]
GULL_UP_1 = bob(GULL_BACK, ["......mY.mY.....", ".....mYY.mYY...."])
GULL_FLY = [                                    # facing east, wings up, wings down
    lift([E, E, E, E, E, E,
          "..m.....mmm.....",
          ".mlm...mWWWm....",
          ".mllm..mWmWYYm..",
          "..mllmmmWWWmm...",
          "...ml44WWWWm....",
          "....m4WWWW4m....",
          "...mmmWWW4m.....",
          "....mmm44m......",
          E, E], 3),
    lift([E, E, E, E, E, E,
          "........mmm.....",
          ".......mWWWm....",
          ".......mWmWYYm..",
          "...mmmmmWWWmm...",
          "..m4WWWWWWWm....",
          ".mWWWWWW4mm.....",
          "..mmll4lm.......",
          "....mllm........",
          "....mlm.........",
          E], 3),
]
GULL_WINGS_UP = [                               # standing, wings up, about to go
    E, E, E, E, E, E,
    "..m.....mmm.....",
    ".mlm...mWWWm....",
    ".mllm..mWmWYYm..",
    "..mllmmmWWWmm...",
    "...ml44WWWWm....",
    "....m4WWWW4m....",
    "...mmmWWW4m.....",
    "....mmm44m......",
    ".......mYm......",
    "......mYYm......",
]
GULL_TAKEOFF = [GULL_WINGS_UP, GULL_FLY[0], GULL_FLY[1]]


# ---- the crow: black, a grey beak, hops ------------------------------------------------------

CROW_SIDE = [                                   # facing west
    E, E, E, E, E, E,
    ".....mmm........",
    "....m1111m......",
    "..mm14111m......",
    ".m33m11111mm....",
    "..mmm111111lmm..",
    "....m1111111llm.",
    ".....m11111llm..",
    "......mm1mmmmm..",
]
CROW_LEFT_0 = CROW_SIDE + [".......m2m......", "......m22m......"]
CROW_LEFT_1 = lift(CROW_SIDE + [".......m2m......", E], 2)    # a hop
CROW_FRONT = [
    E, E, E, E, E,
    "......mmmm......",
    ".....m1111m.....",
    ".....m1411m.....",
    "......m33m......",
    ".....mm33mm.....",
    "....m111111m....",
    "...m1l1111l1m...",
    "...m11111111m...",
    "....mm1111mm....",
]
CROW_DOWN_0 = CROW_FRONT + [".....m2m.m2m....", "....m22m.m22m..."]
CROW_DOWN_1 = lift(CROW_FRONT + [".....m2m.m2m....", E], 2)
CROW_BACK = [
    E, E, E, E, E,
    "......mmmm......",
    ".....m1111m.....",
    ".....m1111m.....",
    "......m11m......",
    "....mm1111mm....",
    "...m1l1111l1m...",
    "...m11l11l11m...",
    "...m11111111m...",
    "....mm1111mm....",
]
CROW_UP_0 = CROW_BACK + [".....mm11mm.....", "......m22m......"]
CROW_UP_1 = lift(CROW_BACK + [".....mm11mm.....", E], 2)
CROW_FLY = [                                    # facing west, wings up, wings down
    lift([E, E, E, E, E,
          "..........mm....",
          ".....mmm.m1lm...",
          "....m1111m1lm...",
          "..mm14111m1m....",
          ".m33m11111mm....",
          "..mmm111111lmm..",
          "....m1111111llm.",
          ".....m11111llm..",
          "......mm1mmmmm..",
          E, E], 2),
    lift([E, E, E, E, E, E,
          ".....mmm........",
          "....m1111m......",
          "..mm14111m......",
          ".m33m11111mm....",
          "..mmm111111lmm..",
          "....m1111111llm.",
          "....mm11lmmmmm..",
          "....m1lm........",
          ".....mm.........",
          E], 2),
]
CROW_REACT = [CROW_LEFT_1, CROW_FLY[0], CROW_FLY[1]]


# ---- the crab: red, sideways only -----------------------------------------------------------

CRAB_A = [
    E, E, E, E, E, E, E, E, E,
    "...mm......mm...",
    "..mOom....moOm..",
    "..mom.mmmm.mom..",
    "...mmmOOOOmmm...",
    "....momoomom....",
    "...momoooomom...",
    "...m.mmmmmm.m...",
]
CRAB_B = CRAB_A[:13] + [                        # the legs between steps
    "....momoomom....",
    "..m.moooooom.m..",
    "....mmmmmmmm....",
]
CRAB_CLAWS = [                                  # claws up, open and shut
    [E, E, E, E, E, E,
     "..mm........mm..",
     ".mOom......moOm.",
     ".mom.m....m.mom.",
     "..mm.m....m.mm..",
     "......mmmm......",
     "....mmOOOOmm....",
     "....momoomom....",
     "...momoooomom...",
     "...m.mmmmmm.m...",
     E],
    [E, E, E, E, E, E,
     "..mm........mm..",
     ".mOOm......mOOm.",
     "..mm.m....m.mm..",
     ".....m....m.....",
     "......mmmm......",
     "....mmOOOOmm....",
     "....momoomom....",
     "...momoooomom...",
     "...m.mmmmmm.m...",
     E],
]
CRAB_REACT = [CRAB_CLAWS[0], CRAB_CLAWS[1], CRAB_CLAWS[0]]


# ---- the sheep: a woolly ewe, its face dark ----------------------------------------------------

SHEEP_SIDE = [                                  # facing west, head up
    E, E,
    ".mm.............",
    "m22mm...mm......",
    ".m333mmmWWmmm...",
    ".m3W22mWWW55Wm..",
    ".m3222mWW55555m.",
    ".m222m55455455m.",
    "..mmm555555545m.",
    "...mW554555555m.",
    "....m55555455m..",
    ".....m555554m...",
]
SHEEP_LEFT_0 = SHEEP_SIDE + ["......1m1mm1.1..", "......1.1..1.1..", "......m.m..m.m..", E]
SHEEP_LEFT_1 = SHEEP_SIDE + ["......1m1mm1.1..", ".....1..1.1..1..", ".....m..m.m..m..", E]
SHEEP_FRONT = [
    E, E, E,
    "....mmmmmmmm....",
    "...m55W5555Wm...",
    "..m5W5555555Wm..",
    ".mm555mmmm555mm.",
    "m22m5m2222m5m22m",
    ".mmm5m2W2Wm5mmm.",
    "...m5m2222m5m...",
    "...m55m22m55m...",
    "...m555mm555m...",
    "....m555555m....",
    ".....mmmmmm.....",
]
SHEEP_DOWN_0 = SHEEP_FRONT + [".....1m..m1.....", ".....m....m....."]
SHEEP_DOWN_1 = SHEEP_FRONT + ["......1..m1.....", "......m...m....."]
SHEEP_BACK = [
    E, E, E,
    "....mmmmmmmm....",
    "...m55W5555Wm...",
    "..m5W5555555Wm..",
    ".mm55555555555m.",
    "m22m55555555m22m",
    ".mmm55555555mmm.",
    "...m55555555m...",
    "...m55555555m...",
    "...m555mm555m...",
    "....m55mm55m....",
    ".....mmmmmm.....",
]
SHEEP_UP_0 = SHEEP_BACK + [".....1m..m1.....", ".....m....m....."]
SHEEP_UP_1 = SHEEP_BACK + ["......1..m1.....", "......m...m....."]
SHEEP_BLEAT = [SHEEP_LEFT_0, lift(SHEEP_LEFT_0), SHEEP_LEFT_0]   # a start as it bleats, head up

# ---- the goat: Saffa's brown nanny, horns swept back, green packs over her back ------------------

GOAT_SIDE = [                                   # facing west, head up
    E,
    "................",
    "................",
    "..3.44..........",
    "..m3m.........m.",
    ".mZmXzz......mXm",
    "mXZXXZmmmmmmmmXm",
    "XXzXXXXjjnjjjXm.",
    "mzzmmXXgIyIIgXm.",
    "....mmzgIyIIgXXm",
    "....mXmgIyIIgXm.",
    ".....mXggngggm..",
]
GOAT_LEFT_0 = GOAT_SIDE + ["......X.X..X.X..", "......z.z..z.z..", "......1.1..1.1..", E]
GOAT_LEFT_1 = GOAT_SIDE + ["......X.X..X.X..", ".....z...zz...z.", ".....1...11...1.", E]
GOAT_FRONT = [
    "................",
    "....m......m....",
    "...m4m....m4m...",
    "....m3mmmm3m....",
    "....mZZZZXXm....",
    "..mzXmZZZXmXzm..",
    "...mmZZZZXXmm...",
    "...jjmXzzXmjj...",
    "..mgImmXzmmIgm..",
    "..mgIZmzzmXIgm..",
    "..mgIZZmmXXIgm..",
    "..mgIXXXXXXIgm..",
    "..mggXXXXzzggm..",
    "..m..mmmmmm..m..",
]
GOAT_DOWN_0 = GOAT_FRONT + ["......z..z......", "......1..1......"]
GOAT_DOWN_1 = GOAT_FRONT + ["......z...z.....", "......1...1....."]
GOAT_BACK = [
    "................",
    "....m......m....",
    "...m4m....m4m...",
    "....m3mmmm3m....",
    "....mZZZZXXm....",
    "..mzXZZZZXXXzm..",
    "...mmmZZXXmmm...",
    "...jjnyyyynjj...",
    "..mgIZZZZXXIgm..",
    "..mgIZZZXXXIgm..",
    "..mgIXXXXXXIgm..",
    "..mgIXXXXXXIgm..",
    "..mggmXXXzmggm..",
    "..m...mXzm...m..",
]
GOAT_UP_0 = GOAT_BACK + ["......z..z......", "......1..1......"]
GOAT_UP_1 = GOAT_BACK + [".......z..z.....", ".......1..1....."]
GOAT_BLEAT = [GOAT_LEFT_0, lift(GOAT_LEFT_0), GOAT_LEFT_0]     # a start as she bleats, head up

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
        'gull': [('walk_down', (GULL_DOWN_0, GULL_DOWN_1)), ('walk_up', (GULL_UP_0, GULL_UP_1)),
                 ('walk_left', (mirror(GULL_RIGHT_0), mirror(GULL_RIGHT_1))), ('walk_right', (GULL_RIGHT_0, GULL_RIGHT_1)),
                 ('react', GULL_TAKEOFF), ('fly', GULL_FLY)],
        'crow': [('walk_down', (CROW_DOWN_0, CROW_DOWN_1)), ('walk_up', (CROW_UP_0, CROW_UP_1)),
                 ('walk_left', (CROW_LEFT_0, CROW_LEFT_1)), ('walk_right', (mirror(CROW_LEFT_0), mirror(CROW_LEFT_1))),
                 ('react', CROW_REACT), ('fly', CROW_FLY)],
        'crab': [('walk_left', (CRAB_A, CRAB_B)), ('walk_right', (CRAB_B, CRAB_A)), ('react', CRAB_REACT)],
        'sheep': [('walk_down', (SHEEP_DOWN_0, SHEEP_DOWN_1)), ('walk_up', (SHEEP_UP_0, SHEEP_UP_1)),
                  ('walk_left', (SHEEP_LEFT_0, SHEEP_LEFT_1)), ('walk_right', (mirror(SHEEP_LEFT_0), mirror(SHEEP_LEFT_1))),
                  ('react', SHEEP_BLEAT)],
        'goat': [('walk_down', (GOAT_DOWN_0, GOAT_DOWN_1)), ('walk_up', (GOAT_UP_0, GOAT_UP_1)),
                 ('walk_left', (GOAT_LEFT_0, GOAT_LEFT_1)), ('walk_right', (mirror(GOAT_LEFT_0), mirror(GOAT_LEFT_1))),
                 ('react', GOAT_BLEAT)],
    }[species]
    return [(f'{name}_{i}', [list(r) for r in check(f'{species} {name}_{i}', rows)])
            for name, poses in out for i, rows in enumerate(poses)]
