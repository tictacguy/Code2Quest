"""The five bosses at 96x96, facing the party, and the arena each one is fought in.

Every boss has the frames the battle asks for: idle_0 and idle_1 (a breath), act_0 and act_1
(the attack, wind-up and strike), hit (the recoil), and final_0 and final_1 for the last phase,
when its life drops under a third. A last frame, act, repeats act_1 for the battle screen,
which asks for a single act frame. Each is one draw(pose, t) with pose in idle, act, hit, final
and t the beat (0 or 1). Arenas are bd_<boss id>: a 64x40 scene made 104 high like every
battle backdrop (see wilds.tall), repeated across the screen, one frame named base. Flat shading in bands, ink outlines (K), light from the top left."""
import math
import random

from common import sprite_text
from shapes import Canvas, layered
from wilds import OY, TALL, tall

BOSSES = 'assets/sprites/monsters/bosses.sprite'
RIVER = 'assets/sprites/monsters/river.sprite'
BACKDROPS = 'assets/sprites/ui/backdrops.sprite'
N = 96

POSES = (('idle_0', 'idle', 0), ('idle_1', 'idle', 1), ('act_0', 'act', 0), ('act_1', 'act', 1),
         ('hit', 'hit', 0), ('final_0', 'final', 0), ('final_1', 'final', 1),
         ('act', 'act', 1))     # the strike again, under the one name today's battle screen asks for


def frames(draw):
    return [(name, draw(pose, t).g) for name, pose, t in POSES]


def shifted(c, dx, dy):
    """The whole drawing moved, for the recoil of a hit."""
    out = Canvas(c.w, c.h)
    for y in range(c.h):
        for x in range(c.w):
            if c.g[y][x] != '.':
                out.put(x + dx, y + dy, c.g[y][x])
    return out


def sparks(c, pts, keys='LW', over=False):
    """Single bright pixels with a cross of glow, drawn on empty space (or over the body too)."""
    for x, y in pts:
        x, y = round(x), round(y)
        for dx, dy, k in ((0, 0, keys[-1]), (1, 0, keys[0]), (-1, 0, keys[0]), (0, 1, keys[0]), (0, -1, keys[0])):
            if over or c.get(x + dx, y + dy) == '.':
                c.put(x + dx, y + dy, k)


def eye(s, x, y, rows):
    s.rows(int(x), int(y), rows)


# ---------- Skarrow, King of Scrap: a fat mudscrap under a golden stew pot ----------
GOB = ['g', 'G', 'h', 'H']
CLOTH = ['u', 'U', 'n']
CLOAK = ['r', 'R', 'o']
POT = ['y', 'Y', 'L']
IRON = ['1', '2', '3', '4']
GLOW = ['t', 'T', 'C', 'W']


def mudscrap_king(pose, t):
    """The self-crowned king: a squat, fat mudscrap with long drooping ears and a grin of crooked
    teeth, a golden stew pot jammed on his head for a crown with the ladle still in it, a ragged red
    curtain for a cloak and the stolen Lantern Stone on a chain at his chest. He leans on a sceptre
    made from a bent toasting fork; in act he swings it over his head and bellows."""
    act, hit, final = pose == 'act', pose == 'hit', pose == 'final'
    b = t if pose in ('idle', 'final') else 0
    hd = (2 + 2 * t) if act else 0
    hy = 34 + b + hd

    def cloak(s):
        hem = [(86, 92), (80, 88), (74, 93), (66, 89), (58, 94), (50, 90), (42, 94), (34, 89), (26, 93),
               (18, 88), (10, 92)]
        s.poly([(22, 46 + b), (74, 46 + b)] + hem, CLOAK, bias=-.15)
        for x in (24, 40, 56, 72):
            s.line(x, 52 + b, x - 4 + (x - 48) * .15, 88, 'r')
        s.rows(16, 72, ['YY', 'yY'])                                             # a gilt patch
        s.rows(76, 64, ['YYY', 'yYy'])

    def legs(s):
        for x in (36, 60):
            s.poly([(x - 7, 76), (x + 7, 76), (x + 6, 88), (x - 6, 88)], GOB, bias=.05)
            s.ellipse(x + (1 if x > 48 else -1), 90, 10, 5, CLOTH, bias=-.1)       # big flat boots

    def body(s):
        s.ellipse(48, 66 + b, 25, 21, CLOTH, bias=.05)                           # the belly in a tunic
        s.ellipse(44, 61 + b, 11, 9, ['U', 'n', 'n'], bias=.4)                    # the light on it
        for (x, y, w, h) in ((32, 70, 8, 7), (56, 58, 7, 6)):                    # patches, stitched
            s.poly([(x, y + b), (x + w, y + b), (x + w, y + h + b), (x, y + h + b)], None, flat='X')
            for k in range(0, w, 2):
                s.put(x + k, y + b, 'u')
                s.put(x + k, y + h + b, 'u')
        s.line(26, 76 + b, 70, 76 + b, 'n', w=2)                                  # a rope belt
        s.line(26, 77 + b, 70, 77 + b, 'U')
        s.rows(64, 76 + b, ['nn', 'Un', '.n', '.U'])

    def stone(s):
        s.line(38, 46 + b, 48, 54 + b, '3')                                       # the chain
        s.line(58, 46 + b, 48, 54 + b, '3')
        r = 6 if final else 4
        s.ellipse(48, 59 + b, r, r + 1, GLOW, bias=.3 if final else 0)
        s.rows(46, 56 + b, ['WC', 'C.'])

    def arms(s):
        # the right fist on his hip
        s.poly([(70, 52 + b), (78, 54 + b), (82, 66 + b), (76, 70 + b)], GOB, bias=-.1)
        s.ellipse(78, 68 + b, 5.5, 5, GOB, bias=0)
        # the sceptre arm: planted by his side, or swung over his head
        if act and t == 0:
            hx, hyand = 14, 22
        elif act:
            hx, hyand = 17, 12
        else:
            hx, hyand = 16, 64 + b
        s.poly([(26, 50 + b), (32, 56 + b), (hx + 4, hyand + 2), (hx - 3, hyand - 1)], GOB, bias=.1)
        s.ellipse(hx, hyand, 5.5, 5, GOB, bias=.15)

    def sceptre(s):
        if act and t == 0:
            x0, y0, x1, y1 = 14, 30, 22, 2
        elif act:
            x0, y0, x1, y1 = 15, 22, 34, 3
        else:
            x0, y0, x1, y1 = 16, 93, 14, 34 + b
        s.line(x0, y0, x1, y1, 'U', w=3)
        s.line(x0 - 1, y0, x1 - 1, y1, 'n')
        # a fork head, bent: three tines from a crosspiece at the top end
        dx, dy = x1 - x0, y1 - y0
        ln = math.hypot(dx, dy)
        ux, uy = dx / ln, dy / ln
        px, py = -uy, ux
        for k in (-1, 0, 1):
            bx, by = x1 + px * k * 4, y1 + py * k * 4
            s.line(bx, by, bx + ux * 8 + (k == 1) * 2, by + uy * 8, '4', w=2)
        s.line(x1 - px * 5, y1 - py * 5, x1 + px * 5, y1 + py * 5, '3', w=2)

    def ears(s):
        for side in (-1, 1):
            base = 48 + side * 15
            tip = 48 + side * 44
            s.poly([(base, hy - 6), (tip, hy - 2 + (2 if hit else 0)), (base + side * 2, hy + 6)], GOB,
                   bias=.2 if side < 0 else -.05)
            s.poly([(base + side * 4, hy - 2), (tip - side * 8, hy - 1), (base + side * 4, hy + 3)], None, flat='g')

    def head(s):
        s.ellipse(48, hy, 19, 15, GOB, bias=.15)
        s.ellipse(48, hy + 9, 15, 7, GOB, bias=-.1)                               # the heavy jowls
        s.ellipse(48, hy + 4, 5, 4, ['G', 'h', 'H'], bias=.35)                    # a fat round nose
        s.put(46, hy + 6, 'g')
        s.put(50, hy + 6, 'g')

    def face(s):
        if hit:
            eye(s, 34, hy - 5, ['KK....', '..KKK.', 'KK....'])                     # squeezed shut
            eye(s, 56, hy - 5, ['....KK', '.KKK..', '....KK'])
        else:
            iris = 'o' if final else 'L'
            s.line(32, hy - 12 + (2 if act else 0), 44, hy - 9, 'g', w=2)         # heavy brows
            s.line(52, hy - 9, 64, hy - 12 + (2 if act else 0), 'g', w=2)
            i = iris
            for x in (34, 54):
                eye(s, x, hy - 7, ['.KKKKKK.', f'K{i}{i}{i}{i}{i}{i}K', f'K{i}{i}{i}KK{i}K', f'K{i}{i}{i}KK{i}K',
                                   '.KKKKKK.'])
        my = int(hy + 10)
        if act or final:
            s.ellipse(48, my + 3, 11, 5, ['r', 'r', 'R'], bias=-.3)               # bellowing
            s.rows(38, my, ['KKKKKKKKKKKKKKKKKKKKK', 'KWWK.KWK..KWWK.KWK.K', '.K.K......K...K..K..'])
            s.rows(39, my + 6, ['K.KWK..KWWK..KWK.K', '.KKKKKKKKKKKKKKKKK'])
        else:
            s.rows(36, my, ['KK....................KK', '.KKKKKKKKKKKKKKKKKKKKKK.',
                            '..KWWKKWKKKKKKWKKWWKWK..', '...KKK.KK.KK.KK.KKK.K...'])

    def crown(s):
        tilt = 4 if hit else 1
        top = hy - 12
        s.poly([(31, top + 1 + tilt), (65, top - 1 - tilt), (61, top - 17 - tilt), (35, top - 15 + tilt)], POT, bias=.2)
        s.line(31, top + tilt, 65, top - 2 - tilt, 'L')                           # the rim catching light
        s.line(33, top + 2 + tilt, 64, top - tilt, 'y')
        s.ellipse(48, top - 16, 13, 3, ['u', 'y', 'y'], bias=-.4)                 # the open top, stew-stained
        s.line(42, top - 10, 44, top - 4, 'y')                                    # dents
        s.line(55, top - 12, 56, top - 7, 'y')
        for side in (-1, 1):                                                      # the pot's handles
            x = 48 + side * 19
            s.rows(x - 2, int(top - 9 - side * tilt), ['.YY.', 'Y..Y', '.yy.'])
        s.line(52, top - 16, 60, top - 30 + tilt, '3', w=2)                       # the ladle still in it
        s.ellipse(61, top - 31 + tilt, 4, 3, IRON, bias=.2)

    parts = [cloak, legs, body, stone, ears, head, face, crown, arms, sceptre]
    c = layered(N, N, parts)
    if final:
        sparks(c, [(48 + 10 * math.cos(a + t * .4), 59 + 9 * math.sin(a + t * .4)) for a in (0, 1.6, 3.1, 4.7)],
               'TW', over=True)
    if act and t == 1:
        sparks(c, [(50, 8), (40, 2), (54, 12)], 'LW')
    if hit:
        c = shifted(c, 3, -2)
    return c


# ---------- Orrimund, Keeper of the First Leaf: a tower of stone tablets bound with bronze ----------
STONE = ['1', '2', '3', '4', '5']
BRONZE = ['y', 'Y', 'L']
RUNE = ['t', 'T', 'C', 'W']


def archive_warden(pose, t):
    """A tower of carved tablets on a plinth, bound with bronze: two pillar legs, a great slab of a
    chest written edge to edge with a rune seal at its heart, a block head with one rune eye, and two
    tablets for arms that float free of the body. In act the arm tablets rise and the writing lights;
    in the final phase the cracks burn with rune light and the pieces drift apart."""
    act, hit, final = pose == 'act', pose == 'hit', pose == 'final'
    b = t if pose in ('idle', 'final') else 0
    lift = (12 + 6 * t) if act else 0
    spread = 4 if final else 0
    lit = act or final

    def glyphs(s, x0, y0, x1, y1, key):
        for y in range(int(y0), int(y1), 4):
            x = x0
            k = 0
            while x < x1 - 2:
                w = 2 + (x * 3 + y * 5 + k) % 4
                s.line(x, y, min(x + w, x1 - 1), y, key)
                x += w + 2
                k += 1

    def plinth(s):
        s.poly([(10, 84), (86, 84), (90, 95), (6, 95)], STONE, bias=-.1)
        s.line(10, 84, 86, 84, '4')
        s.line(8, 89, 88, 89, '2')

    def legs(s):
        for x in (28, 58):
            s.poly([(x, 62), (x + 12, 62), (x + 13, 85), (x - 1, 85)], STONE, bias=0)
            s.line(x - 1, 72, x + 13, 72, 'Y', w=2)
            s.line(x - 1, 73, x + 13, 73, 'y')

    def chest(s):
        s.poly([(20, 32 + b), (76, 32 + b), (78, 66 + b), (18, 66 + b)], STONE, bias=.1)
        glyphs(s, 24, 38 + b, 72, 64 + b, 'T' if lit else '2')
        for x in (25, 69):                                                        # bronze straps
            s.line(x, 32 + b, x + (1 if x > 48 else -1), 66 + b, 'Y', w=3)
            s.line(x + 1, 32 + b, x + 1 + (1 if x > 48 else -1), 66 + b, 'y')
        s.line(19, 35 + b, 77, 35 + b, 'Y', w=2)
        s.ellipse(48, 51 + b, 10, 10, BRONZE, bias=.2)                            # the seal
        s.ellipse(48, 51 + b, 7, 7, RUNE if lit else ['t', 't', 'T'], bias=.1)
        s.rows(45, 48 + b, ['.WW.', 'W..W', 'W..W', '.WW.'] if lit else ['.TT.', 'T..T', 'T..T', '.TT.'])
        if final or hit:
            key = 'T' if final else '1'
            s.line(30, 34 + b, 36, 44 + b, key)
            s.line(36, 44 + b, 33, 52 + b, key)
            s.line(62, 56 + b, 70, 64 + b, key)
            s.line(56, 34 + b, 52, 40 + b, key)

    def head(s):
        y = 8 + b - (2 if act else 0)
        s.poly([(33, y), (63, y), (65, y + 24), (31, y + 24)], STONE, bias=.15)
        s.line(32, y + 3, 64, y + 3, 'Y', w=2)
        s.ellipse(48, y + 14, 9, 8, BRONZE, bias=.25)                              # the eye ring
        r = 7 if lit else 6
        s.ellipse(48, y + 14, r, r - 1, RUNE, bias=.35 if lit else .1)
        s.rows(46, y + 12, ['WWW', 'WCW', 'WWW'] if lit else ['.W.', 'WCW', '.W.'])
        if hit:
            s.poly([(38, y + 6), (58, y + 6), (58, y + 14), (38, y + 14)], STONE, bias=.2)   # the stone lid
            s.line(38, y + 14, 58, y + 14, 'K')
        if final:
            s.line(36, y + 2, 42, y + 9, 'T')
            s.line(60, y + 20, 64, y + 24, 'T')

    def tablet(s, cx, cy, tilt):
        w, h = 8, 15
        pts = [(-w, -h), (w, -h), (w, h), (-w, h)]
        ca, sa = math.cos(tilt), math.sin(tilt)
        pts = [(cx + x * ca - y * sa, cy + x * sa + y * ca) for x, y in pts]
        s.poly(pts, STONE, bias=.1)
        for k in range(-3, 4, 2):
            x0, y0 = cx + (-w + 3) * ca - k * 3 * sa, cy + (-w + 3) * sa + k * 3 * ca
            x1, y1 = cx + (w - 3) * ca - k * 3 * sa, cy + (w - 3) * sa + k * 3 * ca
            s.line(x0, y0, x1, y1, 'T' if lit else '2')
        s.line(pts[0][0], pts[0][1] + 4, pts[1][0], pts[1][1] + 4, 'Y', w=2)

    def arm_l(s):
        tablet(s, 9 - spread, 48 - lift + b * 2, -.25 if act else .08)

    def arm_r(s):
        tablet(s, 87 + spread, 48 - lift + b * 2, .25 if act else -.08)

    def bits(s):
        bob = 1 - 2 * t
        for (x, y) in ((9, 76), (88, 74), (86, 16), (12, 16)):
            s.ellipse(x + (spread if x > 48 else -spread), y + bob * (1 if x < 48 else -1), 3.5, 3, STONE, bias=.2)

    c = layered(N, N, [plinth, legs, chest, head, arm_l, arm_r, bits])
    for (x, y) in ((16, 30), (80, 30), (14, 64), (82, 64)):                        # rune light between the pieces
        if c.get(x, y + b) == '.':
            c.put(x, y + b, 'T' if lit or t else 't')
    if final:
        sparks(c, [(20 + 7 * t, 6), (76 - 7 * t, 4), (4, 40 - 4 * t), (92, 42 + 4 * t)], 'TW')
    if hit:
        c = shifted(c, 3, -2)
    return c


# ---------- Vaedris, Lantern of the Deep Roots: a hollow stump spirit ----------
BARK = ['u', 'U', 'n']
MOSS = ['g', 'G', 'h', 'H']
LAMP = ['y', 'Y', 'L', 'W']


def rootmother(pose, t):
    """The oldest thing in the Vale: a great hollow stump on spreading roots, moss for hair hanging
    down both sides, two lanterns burning in the hollows of her eyes, a round hollow of a mouth, and
    two branch arms with a little lantern hung from each. Not cruel: her brows are kind. In act the
    branches lift and the lanterns blaze; in the final phase the moss rises and fireflies gather."""
    act, hit, final = pose == 'act', pose == 'hit', pose == 'final'
    b = t if pose in ('idle', 'final') else 0
    up = (1 if act else 0) + (.5 if final else 0)
    blaze = act or final

    def roots(s):
        for (x0, x1, y1) in ((34, 2, 94), (40, 18, 95), (56, 78, 95), (62, 94, 93), (48, 48, 95)):
            s.poly([(x0 - 6, 80), (x0 + 6, 80), (x1 + 3, y1), (x1 - 3, y1)], BARK, bias=-.05)

    def trunk(s):
        top = [(22, 28), (27, 20), (33, 26), (39, 15), (45, 22), (52, 13), (58, 23), (64, 17), (69, 26), (74, 21),
               (76, 30)]
        s.poly([(20, 88), (76, 88), (73, 30)] + [(x, y + b) for x, y in reversed(top)], BARK, bias=.1)
        for x in range(26, 72, 6):                                                # the grain
            for y in range(34, 86, 2):
                s.put(x + math.sin(y / 6 + x) * 1.2, y, 'u')
        s.ellipse(48, 22 + b, 20, 5, ['u', 'u', 'U'], bias=-.3)                    # the hollow top

    def moss(s):
        lift = 8 if final else 0
        s.ellipse(48, 24 + b, 25, 6, MOSS, bias=.2)
        for side in (-1, 1):
            for k, ln in enumerate((30, 44, 24, 52, 36)):
                x0 = 48 + side * (8 + k * 4)
                x1 = 48 + side * (20 + k * 4 + lift)
                y1 = 26 + ln - lift + b
                s.line(x0, 26 + b, x1, y1, 'G', w=2)
                s.line(x0 - side, 27 + b, x1 - side, y1 - 2, 'h')
                s.rows(int(x1) - 1, int(y1) + 1, ['GG', '.g'])

    def face(s):
        for x in (37, 59):
            s.ellipse(x, 46 + b, 8, 7, ['K', 'u', 'u'], bias=-.6)                  # the hollows
            if hit:
                s.ellipse(x, 47 + b, 2.5, 2, ['y', 'Y'], bias=-.2)                  # dimmed
            else:
                r = 4.5 if blaze else 3.5
                s.ellipse(x, 47 + b, r, r + 1, LAMP, bias=.5 if blaze else .2)
            s.line(x - 8, 37 + b, x + 6, 36 + b + (1 if x > 48 else 0), 'n', w=2)  # soft brows
        mh = 9 if act else 6 + (2 if final else 0)
        s.ellipse(48, 68 + b, 6, mh, ['K', 'u', 'u'], bias=-.5)
        s.line(45, 59 + b, 51, 59 + b, 'n')

    def arms(s):
        for side in (-1, 1):
            sx, sy = 48 + side * 24, 56 + b
            ex, ey = 48 + side * 44, 46 - up * 30 + b
            s.line(sx, sy, ex, ey, 'U', w=5)
            s.line(sx, sy - 2, ex, ey - 2, 'n', w=2)
            mx, my = (sx + ex) / 2, (sy + ey) / 2
            s.line(mx, my, mx + side * 4, my - 10, 'U', w=2)                      # twigs
            s.line(ex, ey, ex + side * 2, ey - 8, 'U', w=2)
            s.line(ex, ey, ex - side * 6, ey - 6, 'u', w=2)
            for k in range(3):
                s.put(ex + side * (k - 1) * 2, ey - 9 - k, 'h')

    def lanterns(s):
        for side in (-1, 1):
            ex, ey = 48 + side * 40, 49 - up * 30 + b
            s.line(ex, ey - 4, ex, ey, '3')
            s.rows(int(ex) - 3, int(ey), ['.yYy.', 'y' + ('WLW' if blaze else 'LYL') + 'y', 'yLWLy' if blaze else 'yYLYy',
                                          '.yyy.'])

    def caps(s):
        for (x, y) in ((24, 84), (70, 82), (31, 88)):
            s.ellipse(x, y, 4, 2.5, ['r', 'R', 'o'], bias=.2)
            s.put(x - 1, y - 1, 'W')
            s.line(x, y + 2, x, y + 4, 'W')

    c = layered(N, N, [roots, trunk, moss, face, arms, lanterns, caps])
    if final:
        sparks(c, [(10 + 6 * t, 24), (84, 20 + 5 * t), (20, 66 - 4 * t), (78, 62), (50 - 6 * t, 4), (90, 80)], 'YL')
    if act and t == 1:
        sparks(c, [(6, 4), (90, 6), (14, 12), (82, 12)], 'YL')
    if hit:
        sparks(c, [(18, 40), (80, 44), (24, 60)], 'nU')
        c = shifted(c, 3, -2)
    return c


# ---------- Ulfrath, the old greymane: a pack leader of bark and grey fur ----------
FUR = ['1', '2', '3']
FAR = ['1', '1', '2']
RUFF = ['3', '4', '5']
SPINE = ['u', 'U', 'k']


def paw_leg(s, x0, y0, x1, y1, w):
    for k in range(int(abs(y1 - y0)) + 1):
        f = k / max(1, abs(y1 - y0))
        x, y = x0 + (x1 - x0) * f, y0 + (y1 - y0) * f
        for d in range(w):
            s.put(x - w / 2 + d + .5, y, '2' if d < w - 2 else '1')
        s.put(x - w / 2 + .5, y, '3')
    s.ellipse(x1, y1, w / 2 + 2, 3, FUR, bias=.1)
    for d in (-2, 1, 4):
        s.put(x1 + d - 1, y1 + 2, 'K')


def greymane(pose, t):
    """Facing the party, ready to spring: one mass of shoulder behind the lowered head, a crest of
    bark-hard spines along the back, a pale ruff under the jaw, short heavy forelegs planted apart.
    A long muzzle comes at you with the black nose at its tip and the teeth bared under it; one eye
    amber, the other blind under a scar. In act the head drops and the jaws open; in the final phase
    the hackles stand and the old wounds open red."""
    act, hit, final = pose == 'act', pose == 'hit', pose == 'final'
    b = t if pose in ('idle', 'final') else 0
    hd = (6 + 3 * t) if act else 0
    cx, cy = 48, 36 + b + hd
    bristle = 1.4 if final else 1

    def body(s):
        s.ellipse(48, 50 + b, 35, 22, FAR, bias=-.1)
        s.ellipse(48, 68 + b, 24, 12, FAR, bias=-.2)
        for k in range(15):
            f = k / 14
            x = 15 + f * 66
            top = 50 + b - 22 * max(0, 1 - ((x - 48) / 35) ** 2) ** .5
            h = (6 + (k % 2) * 5 + 3 * (1 - abs(f - .5) * 2)) * bristle
            s.poly([(x - 3.5, top + 5), (x + 3.5, top + 5), (x + (x - 48) * .15, top - h)], SPINE, bias=.15)
        scar = 'R' if final else 'r'
        s.line(66, 40 + b, 72, 52 + b, scar, w=2)
        s.line(72, 38 + b, 76, 48 + b, scar, w=2)

    def forelegs(s):
        paw_leg(s, 34, 68 + b, 30, 90, 12)
        paw_leg(s, 62, 68 + b, 66, 90, 12)

    def ruff(s):
        s.ellipse(48, 68 + b, 19, 9, RUFF, bias=.05)
        for x in range(34, 64, 6):
            s.poly([(x - 4, 72 + b), (x + 4, 72 + b), (x + .5, 82 + b - abs(x - 48) * .3)], RUFF, bias=0)

    def head(s):
        s.poly([(cx - 15, cy - 4), (cx - 14, cy - 26), (cx - 4, cy - 10)], FUR, bias=.25)
        s.poly([(cx + 4, cy - 10), (cx + 14, cy - 26), (cx + 15, cy - 4)], FUR, bias=.05)
        s.poly([(cx - 12, cy - 7), (cx - 12, cy - 20), (cx - 7, cy - 10)], None, flat='k')
        s.poly([(cx + 7, cy - 10), (cx + 12, cy - 20), (cx + 12, cy - 7)], None, flat='k')
        s.ellipse(cx, cy, 17, 13, FUR, bias=.2)
        s.line(cx - 14, cy - 6, cx - 4, cy - 1, '1', w=2)
        s.line(cx + 4, cy - 1, cx + 14, cy - 6, '1', w=2)
        if hit:
            s.rows(cx - 12, int(cy - 2), ['KKKKK', '.KKK.'])
        else:
            i = 'o' if final else 'O'
            s.rows(cx - 12, int(cy - 3), ['.KKKK.', f'K{i}{i}{i}KK', f'K{i}{i}KKK', '.KKKK.'])
        s.rows(cx + 6, int(cy - 3), ['.KKKK.', 'K5554K', 'K4443K', '.KKKK.'])
        s.line(cx + 8, cy - 10, cx + 12, cy + 4, 'R' if final else 'r', w=2)

    def muzzle(s):
        s.poly([(cx - 10, cy + 2), (cx + 10, cy + 2), (cx + 8, cy + 20), (cx - 8, cy + 20)], ['2', '3', '4'], bias=.15)
        s.line(cx - 1, cy + 2, cx - 1, cy + 7, '4', w=2)
        s.rows(cx - 6, int(cy + 8), ['..KKKKKKK...', '.K33KKKKKK..', 'KK3KKKKKKKK.', 'KKKKKKKKKKKK',
                                     '.KKKKKKKKKK.', '..KKKKKKKK..'])
        my = int(cy + 20)
        if act or final:
            s.rows(cx - 11, my, ['KWWKKWKKWKKWKKWKKWWKK.', 'KWKrrrrrrrrrrrrrrrrKWK', 'KrrrRRRRRRRRRRRRRRrrrK',
                                 'KrrRRRRRRRRRRRRRRRRrrK', 'KWKrrrrrrrrrrrrrrrrKWK', 'KWWKKWKKWKKWKKWKKWWKK.',
                                 '.KKKKKKKKKKKKKKKKKKKK.'])
        else:
            s.rows(cx - 9, my, ['KWWrrrrrrrrrrrrWWK', 'KWKKWKKWKKWKKWKWWK', '.KKKKKKKKKKKKKKKK.'])

    c = layered(N, N, [body, forelegs, ruff, head, muzzle])
    if hit:
        c = shifted(c, 3, -2)
    return c


# ---------- Gorvelith, the weirmaw: a giant stone-scaled eel bursting out of a broken sluice ----------
SCALE = ['1', '2', '3', '4']
POST = ['444444', '333333', '211111', '433322', '433322', '433322', '211111', '422233', '422233', '422233']
FOAM = 'BccWcCcBWccCWcBcCWccBcWCcc'


def sluice(c, t):
    for x0 in (8, 80):
        c.rows(x0 - 2, 28, ['..K..K..K.', '.KgKKgKKgK', 'KghggGhggK'])
        for y in range(31, 95):
            c.rows(x0 - 1, y, [POST[(y - 31) % len(POST)] + POST[(y - 31) % len(POST)][:2]])
    for y in range(42, 94):                                       # the split boards
        for x in list(range(16, 24)) + list(range(72, 80)):
            if y > 42 + (x * 7) % 7:
                c.put(x, y, 'u' if x in (20, 75) else 'U' if x in (23, 72) else 'n')
    for y in range(68, 95):                                       # the water between the posts
        for x in range(16, 80):
            if y >= 68 + (x * 5 + 3 + t * 2) % 4:
                c.put(x, y, FOAM[(x * 3 + y * 7 + t * 5) % len(FOAM)])


def weirmaw(pose, t):
    """The weir's guardian: a giant eel with stone scales bursting out of a broken sluice between
    two mossy posts, facing the party. A broad flat head with a crest of stone spines, small hot
    eyes, teeth like the dam's grate, lichen and an old chain on the body. In act the jaws open and
    spray flies; in the final phase the stone scales crack and glow like coals."""
    act, hit, final = pose == 'act', pose == 'hit', pose == 'final'
    b = t if pose in ('idle', 'final') else 0
    hy = 26 + b + ((3 + 2 * t) if act else 0)

    def nx(y):
        f = (82 - y) / 50
        return 48 + math.sin(f * math.pi) * 6

    def neck(s):
        for k in range(90):
            f = k / 89
            y = 86 - f * 52 + b * f
            s.ellipse(nx(y), y, 14 - f * 4.5, 4.5, SCALE, bias=-.05)
        for row, y in enumerate(range(42 + b, 82, 5)):
            w = 14 - (86 - y) / 52 * 4.5
            for x in range(int(nx(y) - w + 3 + (row % 2) * 3), int(nx(y) + w - 3), 6):
                s.rows(x, y, ['.333', '1...', '.111'] if not final else ['.ooo', 'r...', '.rrr'])
        for x, y in ((-6, 50), (5, 57), (-7, 67), (6, 74)):
            s.rows(int(nx(y) + x), y + b, ['GGh', 'hhg'])
        for k in range(14):
            y = 72 - k * 1.6 + b
            s.ellipse(nx(y) - 10 + k * 1.6, y, 1.2, 1.2, ['y', 'U', 'U'], bias=.2 if k % 2 else -.4)

    def head(s):
        for k, x in enumerate((28, 38, 48, 58, 68)):
            h = 14 - abs(k - 2) * 3
            s.poly([(x - 3, hy - 9), (x + 3, hy - 9), (x + (k - 2) * 2, hy - 9 - h)], ['1', '2', '3'], bias=.1)
        s.ellipse(48, hy + 8, 19, 7, SCALE, bias=-.3)
        s.ellipse(48, hy, 25, 13, SCALE, bias=.1)
        s.ellipse(48, hy - 4, 15, 5, ['2', '3', '4'], bias=.3)
        for side in (-1, 1):
            ex = 48 + side * 13
            if hit:
                s.rows(int(ex) - 2, int(hy - 3), ['KKKKK', '.KKK.'])
            else:
                hot = 'W' if final else 'O'
                s.rows(int(ex) - 2, int(hy - 3), ['.ooo.', f'oO{hot}Oo', 'oOKOo', '.ooo.'])
            s.line(ex - 5, hy - 6, ex + 5, hy - 6 + side, '1', w=2)
        for x, y in ((26, hy + 2), (68, hy), (34, hy - 9)):
            s.rows(x, int(y), ['GGh', 'hg.'])
        top = int(hy + 5)
        if act:
            s.ellipse(48, top + 5, 18, 7 + t, ['r', 'r', 'R'], bias=-.3)
            for x in range(31, 66, 3):
                s.line(x, top - 1, x, top + 2, '5', w=2)
                s.line(x, top + 9 + t, x, top + 12 + t, '5', w=2)
        else:
            s.line(28, top, 68, top, 'K', w=2)
            for x in range(30, 67, 3):
                s.line(x, top - 2, x, top + 2, '5')

    c = Canvas(N, N)
    sluice(c, t)
    c.outline()
    top = layered(N, N, [neck, head])
    for y in range(N):
        for x in range(N):
            if top.g[y][x] != '.' and not (y >= 80 and 16 <= x < 80 and top.g[y][x] in 'K1234'):
                c.g[y][x] = top.g[y][x]
    for y in range(80, 95):
        for x in range(16, 80):
            if (x * 5 + y + t) % 4 == 0 and c.g[y][x] in '1234':
                c.g[y][x] = FOAM[(x + y) % len(FOAM)]
    if act:
        for (x, y) in ((18, 14), (76, 12), (12, 26), (82, 24), (26, 4), (68, 3)):
            c.rows(x + t * (1 if x > 48 else -1), y - t * 2, ['CW', 'cC'])
    if final:
        sparks(c, [(30, 8 - 2 * t), (66, 6 + 2 * t), (14, 40), (84, 38)], 'oO')
    if hit:
        c = shifted(c, 3, -2)
    return c


# ---------- arenas: 64x40, repeating across the screen ----------
W, H = 64, 40
TAU = 2 * math.pi


def wave(x, parts, w=W):
    return sum(a * math.sin(TAU * k * x / w + p) for k, a, p in parts)


def band(c, y0, y1, k1, k2=None):
    for y in range(y0, y1):
        for x in range(c.w):
            c.put(x, y, k2 if k2 and (x + y) % 2 else k1)


def floor(c, y0, keys, seams):
    """A floor in rows of flagstones or planks: keys per row band, seams every so many columns."""
    for y in range(y0, H):
        f = (y - y0) / (H - y0)
        k = keys[min(len(keys) - 1, int(f * len(keys)))]
        for x in range(W):
            c.put(x, y, k)
    for i, y in enumerate(range(y0, H, 4)):
        for x in range(W):
            c.put(x, y, seams)
        for x in range((i * 7) % 11, W, 11 + i):
            for yy in range(y + 1, min(H, y + 4)):
                c.put(x, yy, seams)


def bd_mudscrap_king():
    """The Mudscraps' throne room in the warren: an earth cave propped with stolen boards, heaps of
    scrap against the walls, pots and pans hung up like trophies, torches, a muddy floor."""
    c = Canvas(W, H)
    band(c, 0, 26, 'u')
    for x in range(W):                                             # the cave wall, lumpy earth
        for y in range(0, 26):
            if (x * 5 + y * 3) % 13 == 0 or (x * 11 + y * 7) % 29 == 0:
                c.put(x, y, 'U')
    for x0 in (0, 32):                                             # propping boards and a lintel
        for y in range(2, 26):
            c.put(x0 + 2, y, 'n')
            c.put(x0 + 3, y, 'U')
        c.line(x0, 3, x0 + 31, 2, 'U', w=2)
        c.line(x0, 2, x0 + 31, 1, 'n')
    for (x, y, k) in ((8, 6, 'Y'), (14, 9, '3'), (22, 5, '4'), (42, 7, 'Y'), (50, 4, '3'), (56, 9, 'Y')):
        c.ellipse(x, y + 2, 2.5, 2.5, ['y', 'Y', 'L'] if k == 'Y' else ['2', '3', '4'])    # hung pots and pans
        c.line(x, y - 2, x, y, '2')
    for x0 in (18, 48):                                            # torches
        c.line(x0, 12, x0, 18, 'U')
        c.rows(x0 - 1, 9, ['.O.', 'OLO', 'oOo'])
    for x in range(W):                                             # heaps of scrap along the foot of the wall
        h = round(22 + wave(x, [(3, 1.6, .5), (5, 1.0, 1.1), (7, .6, 0)]))
        for y in range(h, 27):
            c.put(x, y, '2' if (x + y) % 3 else '3')
        c.put(x, h, '4' if x % 4 else 'Y')
    band(c, 27, H, 'U')
    for y in range(27, H):                                         # mud, darker puddles
        for x in range(W):
            if (x * 3 + y * 7) % 17 < 3:
                c.put(x, y, 'u')
            elif (x * 13 + y * 5) % 23 == 0:
                c.put(x, y, 'n')
    for x in range(W):
        c.put(x, 26, 'u')
        c.put(x, 39, 'u')
    return c


def bd_archive_warden():
    """The sunken hall of the archive: stone shelves of tablets in arches, rune light in the seams,
    water lying over the flagstones and catching the glow."""
    c = Canvas(W, H)
    band(c, 0, 30, '1')
    for x0 in (0, 32):                                             # two arches per tile
        for y in range(3, 30):
            for x in (x0 + 1, x0 + 2, x0 + 3, x0 + 29, x0 + 30, x0 + 31):
                c.put(x, y, '2' if x in (x0 + 3, x0 + 29) else '3')
        c.ellipse(x0 + 16, 8, 13, 6, ['2', '3'], mask=lambda x, y: y <= 8)
        c.ellipse(x0 + 16, 9, 11, 5, ['1', '1'], mask=lambda x, y: y <= 9)
        for row, y in enumerate(range(10, 28, 5)):                 # shelves of tablets in the arch
            c.line(x0 + 5, y + 4, x0 + 27, y + 4, '3')
            for k, x in enumerate(range(x0 + 6, x0 + 27, 3)):
                h = 3 + (k + row) % 2
                for yy in range(y + 4 - h, y + 4):
                    c.put(x, yy, '4' if (k + row) % 3 else '2')
                    c.put(x + 1, yy, '3')
        c.put(x0 + 16, 4, 'T')
        c.rows(x0 + 15, 3, ['.T.', 'TCT', '.T.'])
    for y in range(0, 30, 6):                                      # rune light in the seams of the walls
        c.put((y * 7) % 64, y, 'T')
    band(c, 30, H, '2')
    for y in range(30, H):
        for x in range(W):
            if (y - 30) % 3 == 0 or (x + (y // 3) * 5) % 9 == 0:
                c.put(x, y, '1')
    for y in range(33, H):                                         # water over the floor
        for x in range(W):
            if (x * 5 + y * 3) % 7 < 2:
                c.put(x, y, 'a' if (x + y) % 2 else 'A')
            if (x * 9 + y * 11) % 31 == 0:
                c.put(x, y, 'T')
    return c


def bd_rootmother():
    """The heart of the Hollow Wood: a wall of great roots in the dark, moss hanging from them,
    small lanterns hung among the roots, fireflies, a floor of moss and leaf litter."""
    c = Canvas(W, H)
    band(c, 0, 30, 'g')
    for y in range(0, 30):                                         # the dark between the roots
        for x in range(W):
            if (x + y) % 2 and y < 12:
                c.put(x, y, 'b')
    for (x0, lean, w) in ((4, 3, 4), (15, -2, 5), (27, 4, 3), (38, -3, 5), (50, 2, 4), (60, -1, 3)):
        for y in range(0, 31):
            x = x0 + lean * math.sin(y / 9)
            for d in range(w):
                c.put(x + d, y, 'u' if d == w - 1 else 'U' if d else 'n')
        for y in range(2, 14, 3):                                  # moss down the root
            c.put(x0 + lean * math.sin(y / 9) + w, y, 'G')
            c.put(x0 + lean * math.sin(y / 9) + w, y + 1, 'h')
    for (x, y) in ((10, 12), (33, 8), (45, 16), (56, 10)):         # lanterns among the roots
        c.line(x, y - 4, x, y - 1, '3')
        c.rows(x - 1, y, ['yYy', 'YLY', 'yWy', '.y.'])
    for (x, y) in ((6, 20), (22, 6), (30, 22), (42, 4), (52, 24), (62, 14), (18, 26)):
        c.put(x, y, 'L')
    band(c, 30, H, 'G')
    for y in range(30, H):                                         # moss and leaf litter
        for x in range(W):
            if (x * 7 + y * 3) % 11 == 0:
                c.put(x, y, 'h')
            elif (x * 5 + y * 9) % 13 == 0:
                c.put(x, y, 'U')
            elif (x * 3 + y * 13) % 19 == 0:
                c.put(x, y, 'g')
    for x in range(W):
        c.put(x, 30, 'g')
    return c


DUSK_W = 256     # the high pasture is one screen wide, so its rocks and peaks do not repeat on screen


def bd_greymane():
    """The high pasture at dusk: a violet sky going amber at the horizon, the first stars, the far
    downs dark against it, grey rocks and long grass where the pack leader waits."""
    w = DUSK_W
    rnd = random.Random(7)
    c = Canvas(w, H)
    for y, (k1, k2) in enumerate([('p', None)] * 4 + [('p', 'P')] * 3 + [('P', None)] * 4 + [('P', 'R')] * 2
                                 + [('R', 'o')] * 2 + [('o', 'O')] * 2 + [('O', None)] * 3):
        band(c, y, y + 1, k1, k2)
    for _ in range(24):
        x, y = rnd.randrange(w), rnd.randrange(10)
        c.put(x, y, 'v' if y > 5 else 'W')
    far = [(3, 2.2, .4), (5, 1.3, 1.6), (11, .7, .2), (1, 1.5, 2.6)]
    for x in range(w):                                             # far downs and a few peaks, dark on the light
        peak = sum(max(0, 6 - abs(x - px) * .45) for px in (52, 168, 214))
        h = round(17 + wave(x, far, w) - peak)
        for y in range(max(0, h), 26):
            c.put(x, y, 'b')
    for x in range(w):
        h = round(23 + wave(x, [(4, 1.6, 2.2), (9, 1.0, .3), (17, .4, 1)], w))
        for y in range(h, 30):
            c.put(x, y, 'g')
        c.put(x, h, 'G')
    rocks = Canvas(w, H)
    for pts in ([(4, 31), (7, 24), (13, 22), (17, 26), (18, 31)], [(20, 31), (22, 28), (25, 31)],
                [(70, 31), (73, 26), (78, 25), (81, 31)],
                [(130, 31), (133, 22), (139, 19), (146, 21), (150, 26), (152, 31)], [(154, 31), (156, 28), (160, 31)],
                [(200, 31), (202, 27), (206, 27), (208, 31)], [(236, 31), (240, 25), (247, 24), (251, 31)]):
        rocks.poly(pts, ['1', '2', '3'], lx=-.2, ly=-.4, bias=-.25)
    rocks.line(140, 21, 141, 29, '1')
    rocks.outline('K')
    for y in range(H):
        for x in range(w):
            if rocks.g[y][x] != '.':
                c.g[y][x] = rocks.g[y][x]
    band(c, 30, H, 'G')
    for x in range(w):                                             # long grass, lit amber at the tips
        for k in range(3):
            if rnd.random() < .18:
                hgt = 3 + rnd.randrange(4)
                y0 = 30 + k * 3
                c.line(x, y0 + hgt, x, y0, 'h')
                c.put(x, y0, 'o' if rnd.random() < .5 else 'O')
    for y in range(31, H):
        for x in range(w):
            if rnd.random() < .08:
                c.put(x, y, 'g')
    return c


def bd_weirmaw():
    """The weir: a stone dam across the back with water roaring over its lip in white sheets, spray
    hanging in the air, the churned pool in front."""
    c = Canvas(W, H)
    band(c, 0, 6, 'B')
    band(c, 6, 10, 'B', 'c')
    band(c, 10, 14, 'c')
    for x in range(W):                                             # the dam wall in courses of stone
        for y in range(14, 30):
            c.put(x, y, '2' if (y - 14) % 4 == 0 or (x + (y // 4) * 6) % 12 == 0 else '3')
    for x in range(W):
        c.put(x, 13, '4')
        c.put(x, 14, '5')
    for x0 in range(0, W, 16):                                     # sheets of water pouring over
        for x in range(x0 + 3, x0 + 12):
            for y in range(14, 30):
                if (x * 3 + y) % 5:
                    c.put(x, y, 'C' if (x + y) % 3 else 'W')
                else:
                    c.put(x, y, 'c')
        c.put(x0 + 14, 18, 'G')
        c.put(x0 + 14, 19, 'h')
    for (x, y) in ((6, 9), (19, 7), (33, 10), (47, 8), (58, 11), (26, 12), (52, 4)):
        c.put(x, y, 'W')
        c.put(x + 1, y, 'C')
    band(c, 30, H, 'B')
    for y in range(30, H):                                         # the churned pool
        for x in range(W):
            if y < 33 and (x + y) % 2:
                c.put(x, y, 'W')
            elif (x * 5 + y * 3) % 7 == 0:
                c.put(x, y, 'c')
            elif (x * 7 + y * 11) % 17 == 0:
                c.put(x, y, 'C')
    return c


# ---------- the arenas made 104 high: what lies above each scene ----------
def above_warren(c):
    """The cave goes up into the dark: earth with lumps, a second level of props, hanging roots."""
    for y in range(OY):
        for x in range(W):
            k = 'K' if y < 6 or (y < 12 and (x + y) % 2) else 'u'
            if k == 'u' and ((x * 5 + y * 3) % 13 == 0 or (x * 11 + y * 7) % 29 == 0):
                k = 'U'
            c.put(x, y, k)
    for x0 in (0, 32):
        for y in range(22, OY):
            c.put(x0 + 2, y, 'n')
            c.put(x0 + 3, y, 'U')
        c.line(x0, 22, x0 + 31, 21, 'U', w=2)
        c.line(x0, 21, x0 + 31, 20, 'n')
    for (x, y0, n) in ((12, 12, 7), (27, 14, 5), (45, 12, 9), (58, 13, 4)):
        for k in range(n):
            c.put(x + (k % 3 == 2), y0 + k, 'U')
    for (x, y) in ((16, 34), (48, 30)):                            # more pans hung on the upper props
        c.ellipse(x, y + 2, 2.5, 2.5, ['2', '3', '4'])
        c.line(x, y - 2, x, y, '2')


def above_archive(c):
    """The hall rises into a vault of dark stone, ribbed, with rune light in the seams."""
    for y in range(OY):
        for x in range(W):
            c.put(x, y, '2' if (y % 6 == 0 or (x + (y // 6) * 8) % 16 == 0) else '1')
    for x0 in (0, 32):
        c.ellipse(x0 + 16, OY + 4, 17, 30, ['2', '3'], mask=lambda x, y: y < OY)
        c.ellipse(x0 + 16, OY + 4, 14, 27, ['1', '1'], mask=lambda x, y: y < OY)
        for y in range(8, OY):
            for x in (x0 + 1, x0 + 31):
                c.put(x, y, '3')
    for (x, y) in ((8, 20), (24, 12), (40, 26), (56, 16), (16, 36), (48, 40)):
        c.put(x, y, 'T')


def above_hollow(c):
    """The roots climb out of sight in the dark of the Hollow Wood, lanterns hung high among them."""
    for y in range(OY):
        for x in range(W):
            c.put(x, y, 'b' if y < 20 or (x + y) % 2 else 'g')
    for (x0, lean, w) in ((4, 3, 4), (15, -2, 5), (27, 4, 3), (38, -3, 5), (50, 2, 4), (60, -1, 3)):
        for y in range(0, OY):
            x = x0 + lean * math.sin((y - OY) / 9)
            for d in range(w):
                c.put(x + d, y, 'u' if d == w - 1 else 'U' if d else 'n')
    for (x, y) in ((22, 26), (52, 34)):
        c.line(x, y - 4, x, y - 1, '3')
        c.rows(x - 1, y, ['yYy', 'YLY', 'yWy', '.y.'])
    for (x, y) in ((10, 10), (34, 18), (46, 6), (60, 28), (6, 38), (30, 42)):
        c.put(x, y, 'L')


def above_dusk(c):
    """Night coming down over the high pasture: indigo to plum, the first stars."""
    rnd = random.Random(11)
    for y in range(OY):
        for x in range(c.w):
            k1, k2 = ('b', None) if y < 18 else ('b', 'p') if y < 30 else ('p', None)
            c.put(x, y, k2 if k2 and (x + y) % 2 else k1)
    for _ in range(c.w // 6):
        x, y = rnd.randrange(c.w), rnd.randrange(OY - 2)
        c.put(x, y, 'W' if rnd.random() < .6 else 'C')


def tall_arena(name):
    arena = {'mudscrap_king': bd_mudscrap_king, 'archive_warden': bd_archive_warden, 'rootmother': bd_rootmother,
             'greymane': bd_greymane, 'weirmaw': bd_weirmaw}[name]()
    if name == 'weirmaw':
        return tall(arena, [('b', None), ('b', 'B'), ('B', None), ('B', None)], [(8, 30, 8), (40, 38, 6)])
    above = {'mudscrap_king': above_warren, 'archive_warden': above_archive, 'rootmother': above_hollow,
             'greymane': above_dusk}[name]
    return tall(arena, above=above)


CAST = [
    (BOSSES, 'mudscrap_king', mudscrap_king, bd_mudscrap_king,
     'Skarrow, King of Scrap, 96x96: a fat mudscrap under a golden stew pot, a red curtain for a cloak,\n'
     'the stolen Lantern Stone at his chest and a toasting fork for a sceptre.'),
    (BOSSES, 'archive_warden', archive_warden, bd_archive_warden,
     'Orrimund, 96x96: a tower of tablets bound with bronze, one rune eye, two floating tablet arms.'),
    (BOSSES, 'rootmother', rootmother, bd_rootmother,
     'Vaedris, 96x96: a hollow stump spirit with moss for hair, lanterns in her eyes and on her branches.'),
    (BOSSES, 'greymane', greymane, bd_greymane,
     'Ulfrath, 96x96: the old pack leader facing the party, a crest of bark-hard spines, the head low,\n'
     'the teeth bared, one blind eye.'),
    (RIVER, 'weirmaw', weirmaw, bd_weirmaw,
     "Gorvelith, 96x96: a giant eel with stone scales bursting out of the weir's broken sluice."),
]


def sprites():
    out = []
    for path, name, draw, arena, note in CAST:
        out.append((path, sprite_text(name, N, N, frames(draw),
                                      note + '\nFrames: idle_0 idle_1, act_0 act_1, hit, final_0 final_1 (under a third of life).')))
        bd = tall_arena(name)
        out.append((BACKDROPS, sprite_text(f'bd_{name}', bd.w, TALL, [('base', bd.g)],
                                           f'the arena of {name}: ' + arena.__doc__.split(':', 1)[1].strip().split('.')[0])))
    return out
