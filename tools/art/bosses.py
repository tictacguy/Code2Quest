"""The bosses, facing the party.

The three story bosses, Skarrow (mudscrap_king), Orrimund (archive_warden) and Vaedris
(rootmother), are 128x128 and sculpted in tools/art/bossart.py, each in two phases. Phase 1 is
`<id>`: idle_0 and idle_1 (a breath), act_0 and act_1 (the attack, wind-up and strike), act (the
strike again, under the one name the battle screen asks for) and hit (the recoil). Phase 2, below
half its life, is `<id>_p2`: the same frames without act, plus final_0 and final_1 (the last stand,
under a third of life) and transform_0..5, the change from phase 1, played once.

Ulfrath (greymane), Gorvelith (weirmaw) and Howlgrima stay at 96x96, drawn here: idle_0 and
idle_1, act_0 and act_1, hit, final_0 and final_1, and act. Each is one draw(pose, t) with pose in
idle, act, hit, final and t the beat (0 or 1). Howlgrima is sculpted (sculpt.py); the other two have
flat shading in bands and ink outlines (K). Light from the top left.
Every boss's arena is the battle scene bs_<boss id> (tools/art/scenes.py)."""
import math

from common import sprite_text
from sculpt import Sculpt, put, rows
from shapes import Canvas, layered

BOSSES = 'assets/sprites/monsters/bosses.sprite'
RIVER = 'assets/sprites/monsters/river.sprite'
N = 96

POSES = (('idle_0', 'idle', 0), ('idle_1', 'idle', 1), ('act_0', 'act', 0), ('act_1', 'act', 1),
         ('hit', 'hit', 0), ('final_0', 'final', 0), ('final_1', 'final', 1),
         ('act', 'act', 1))     # the strike again, under the one name today's battle screen asks for


def frames(draw):
    return [(name, getattr(d, 'g', d)) for name, d in ((name, draw(pose, t)) for name, pose, t in POSES)]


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
        for (x, y) in ((18, 14), (76, 12), (12, 26), (82, 24), (26, 6), (68, 5)):   # spray, clear of the top rows
            c.rows(x + t * (1 if x > 48 else -1), y - t * 2, ['CW', 'cC'])
    if final:
        sparks(c, [(30, 8 - 2 * t), (66, 6 + 2 * t), (14, 40), (84, 38)], 'oO')
    if hit:
        c = shifted(c, 3, -2)
    return c


# ---------- Howlgrima, the weeping she-wolf of the old mill ----------

def howlgrima(pose, t=0):
    """The thornwolf grown enormous, 96x96: grey, wide ears out to the sides, pale thorns on the crown
    and along the shoulders, moss on the flanks, ember eyes, and tears that run down as she breathes."""
    FUR = ['K', '1', '2', '3', '4']
    FAR = ['K', '1', '1', '2']
    MUZ = ['1', '2', '3', '4', '5']
    THORN = ['2', '3', '4', '5', 'W']
    MOSS = ['K', 'g', 'G', 'G', 'h']
    act, hit, final = pose == 'act', pose == 'hit', pose == 'final'
    b = t if pose in ('idle', 'final') else 0
    gape = {'idle': 0, 'hit': 3, 'act': 6 + 6 * t, 'final': 9 + b}[pose]
    hy = 41 + b + (5 * t if act else -3 if final else 0)
    k = 1.35 if final else 1.0
    s = Sculpt(96, 96); s.grain = .45
    s.blob(48, 54 + b, 31, 25, FAR, z=-20, rz=14)                                 # the back behind her
    for x, y, dx, dy in ((22, 40, -9, -13), (30, 33, -7, -17), (66, 33, 7, -17), (74, 40, 9, -13), (17, 50, -10, -7), (79, 50, 10, -7)):
        s.limb(x, y + b, 4.5, x + dx * k, y + b + dy * k, .6, THORN, z0=-14)
    s.blob(27, 60 + b, 14, 17, FUR, z=-6); s.blob(69, 60 + b, 14, 17, FUR, z=-6)  # shoulders
    for x, y, rx, ry in ((20, 51, 7, 4), (24, 58, 5, 3), (75, 50, 7, 4), (71, 57, 4, 3)):
        s.blob(x, y + b, rx, ry, MOSS, z=8, rz=2)
    s.blob(36, 78, 5, 8, FAR, z=-18); s.blob(60, 78, 5, 8, FAR, z=-18)            # hind legs, behind
    for x0, x1 in ((28, 25), (68, 71)):
        s.limb(x0, 64 + b, 9, x1, 84, 5.6, FUR, z0=0); s.blob(x1, 88.5, 8.6, 4.6, FUR, z=5)
    for x, y, dx, dy in ((38, 66, -3, 12), (44, 68, -1, 14), (52, 68, 1, 14), (58, 66, 3, 12), (33, 62, -4, 9), (63, 62, 4, 9)):
        s.limb(x, y + b, 5.5, x + dx, y + dy + b, .5, MUZ, z0=4)                  # ruff
    lay = 6 if hit or final else 0                                                # the ears, wide, laid flat in pain
    for q in (-1, 1):
        s.limb(48 + q * 15, hy - 5, 7, 48 + q * 35, hy - 15 + lay, .8, FUR, z0=9)
        s.limb(48 + q * 19, hy - 5, 3.6, 48 + q * 32, hy - 12.6 + lay, .4, ['1', 'r', 'k'], z0=15)
    s.blob(48, hy, 20, 17, FUR, z=12)
    for x, dx, l in ((36, -6, 17), (48, 0, 20), (60, 6, 17)):                      # the three thorns of the crown
        s.limb(x, hy - 12, 4.6, x + dx * k, hy - 13 - l * k * (.8 if act else .72), .6, THORN, z0=22)
    s.blob(37, hy + 7, 9, 8, FUR, z=18); s.blob(59, hy + 7, 9, 8, FUR, z=18)      # cheeks
    for q in (-1, 1):
        for y, l in ((8, 10), (13, 8)):
            s.limb(48 + q * 16, hy + y - 2, 4, 48 + q * (16 + l), hy + y + 5, .4, FUR, z0=16)
        s.limb(48 + q * 5, hy - 3, 3.4, 48 + q * 15, hy - (3 if act else 8), 2.4, FUR, z0=27)   # brows: raised at the middle when she grieves
    if not act:
        for q in (-1, 1): s.limb(48 + q * 4, hy - 8, 3, 48 + q * 15, hy - 3, 2.4, FUR, z0=28)
    if gape:
        s.limb(42, hy + 17 + gape, 4, 54, hy + 17 + gape, 4, MUZ, z0=21)
    s.limb(48, hy - 2, 5.5, 48, hy + 12, 8.6, MUZ, z0=24)                          # the muzzle, its pale bridge
    g = s.render()
    y = int(hy)
    if gape:                                                                      # the mouth
        for j in range(gape + 2):
            w = 8 - (j < 1) - (j > gape)
            for x in range(48 - w, 48 + w):
                put(g, x, y + 16 + j, 'R' if j > gape // 2 and abs(x - 47.5) < 5 else 'r')
            put(g, 47 - w, y + 16 + j, 'K'); put(g, 48 + w, y + 16 + j, 'K')
        for x in (41, 53):
            rows(g, x, y + 16, ['WW', 'WW', 'W.'] if x < 48 else ['WW', 'WW', '.W'])
        for x in (45, 50): put(g, x, y + 16, 'W')
        for x in (43, 52): rows(g, x, y + 16 + gape, ['W', 'W'])
    else:
        rows(g, 41, y + 17, ['K.....KK.....K', '.KKKKK..KKKKK.']); put(g, 43, y + 19, 'W'); put(g, 52, y + 19, 'W')
    rows(g, 43, y + 7, ['.KKKKKKKK.', 'KK44KKKKKK', 'KKKKKKKKKK', '.KKKKKKKK.', '...KKKK...'])
    if hit or final:
        l = ['K......', 'KKK..KK', '.KKKKK.', '..KKK..']
    else:
        l = ['..KKKK..', '.KOLLOK.', 'KooKLOKK', '.KoooK..', '..KKKK..'] if not act else ['KK......', 'KLKKK...', '.KOLLKK.', '..KooOOK', '...KKKK.']
    rows(g, 34, y - 1, l); rows(g, 62 - len(l[0]), y - 1, [r[::-1] for r in l])
    for q in (-1, 1):                                                             # tears over the cheeks, then falling
        for j in range(17):
            x = 48 + q * (10 + j // 5) - (q < 0)
            c = 'W' if (j + 3 * t) % 6 < 2 else 'C'
            put(g, x, y + 4 + j, c); put(g, x + q, y + 4 + j, 'C' if j % 5 else 'c')
    if hit:
        g = g[2:] + [['.'] * 96 for _ in range(2)]
        g = [['.', '.', '.'] + r[:-3] for r in g]
    return g


CAST = [
    (BOSSES, 'greymane', greymane,
     'Ulfrath, 96x96: the old pack leader facing the party, a crest of bark-hard spines, the head low,\n'
     'the teeth bared, one blind eye.'),
    (RIVER, 'weirmaw', weirmaw,
     "Gorvelith, 96x96: a giant eel with stone scales bursting out of the weir's broken sluice."),
    (BOSSES, 'howlgrima', howlgrima,
     'Howlgrima, 96x96: an enormous she-wolf facing the party, the thornwolf grown large, in tears.\n'
     'Her two pups are the thornwolf as it is.'),
]

STORY = {
    'mudscrap_king': ('Skarrow, King of Scrap, 128x128: a broad pot-bellied mudscrap under a dented golden stew pot,\n'
                      'a red curtain for a cloak, the stolen Lantern Stone at his chest, a bent toasting fork.',
                      'Skarrow, phase 2: the Lantern Stone sunk into his chest, swollen, on his knuckles, teal fire.'),
    'archive_warden': ('Orrimund, 128x128: a hunched colossus of hewn archive stones bound with bronze, one rune eye.',
                       'Orrimund, phase 2: its stones in a cloud round a column of rune-light and the great eye.'),
    'rootmother': ('Vaedris, 128x128: a hollow stump spirit in real bark, moss for hair, lanterns for eyes.',
                   'Vaedris, phase 2: the stump split open, the spirit of ash-grey roots with a heart of amber light.'),
}


def sprites():
    import bossart
    out = []
    for path, name, draw, note in CAST:
        out.append((path, sprite_text(name, N, N, frames(draw),
                                      note + '\nFrames: idle_0 idle_1, act_0 act_1, hit, final_0 final_1 (under a third of life).')))
    n = round(bossart.N * bossart.K128)
    for sid, fr in bossart.frames().items():
        base = sid[:-3] if sid.endswith('_p2') else sid
        note = STORY[base][1 if sid.endswith('_p2') else 0]
        note += ('\nFrames: idle_0 idle_1, act_0 act_1, hit, final_0 final_1 (under a third of life), transform_0..5.'
                 if sid.endswith('_p2') else '\nFrames: idle_0 idle_1, act_0 act_1, act, hit.')
        out.append((BOSSES, sprite_text(sid, n, n, fr, note)))
    return out
