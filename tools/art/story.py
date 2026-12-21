"""Story frames, stage 384x216 (x5 at 1920x1080), drawn like the title: one opaque scene per
frame and small layers that move over it (the sea, a flame, the green flash). The layers are
listed in assets/story.toml; the sprites go to assets/sprites/ui/story.sprite.

Keep what matters inside x 64..319; the narration box covers y 160..216, so the bottom of
every scene is calm. People are the game's own (people.py), so the family looks the same as
on the map. Standard library only."""
import math
import random

import film
import scenery
from common import PNoise, bayer, grid, ramp_pick, sprite_text

OUT = 'assets/sprites/ui/story.sprite'
TOML = 'assets/story.toml'
WHOLE_FILES = True                                                    # art.py writes both files whole
SW, SH = 384, 216
SEA_H = 128                                                           # every sea is this tall, from its horizon down


# ---- drawing helpers ---------------------------------------------------------------------

def speck(x, y, seed):
    """A fixed pseudo-random value in 0..1 for a pixel."""
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff


def put(g, x, y, c):
    if 0 <= y < len(g) and 0 <= x < len(g[0]) and c != '.':
        g[y][x] = c


def fill(g, x0, y0, x1, y1, c):
    """Fill x0..x1-1, y0..y1-1 with a key or with c(x, y)."""
    for y in range(max(0, y0), min(len(g), y1)):
        for x in range(max(0, x0), min(len(g[0]), x1)):
            put(g, x, y, c(x, y) if callable(c) else c)


def stamp(g, x, y, rows, keys=None):
    for dy, r in enumerate(rows):
        for dx, c in enumerate(r):
            if c != '.':
                put(g, x + dx, y + dy, keys.get(c, c) if keys else c)


def line(g, x0, y0, x1, y1, c):
    n = max(abs(x1 - x0), abs(y1 - y0), 1)
    for i in range(n + 1):
        put(g, round(x0 + (x1 - x0) * i / n), round(y0 + (y1 - y0) * i / n), c)


# ---- people --------------------------------------------------------------------------------


# ---- sea -------------------------------------------------------------------------------------


# ---- the frames ------------------------------------------------------------------------------
# Each builder returns (layers, sprites): layers as dicts for story.toml, sprites as
# (name, w, h, [(frame, grid)]).


def star_frames(w, h, seed, count, frames=3, sky='.'):
    """Stars that twinkle, each with its own phase, on a transparent (or given) sky."""
    r = random.Random(seed)
    stars = [(r.randrange(w), r.randrange(h), r.random(), r.randrange(frames)) for _ in range(count)]
    out = []
    for f in range(frames):
        g = grid(w, h, sky)
        for x, y, size, ph in stars:
            on = (f - ph) % frames
            if size > 0.94:
                g[y][x] = 'W' if on == 0 else '5'
                if on == 0:
                    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        put(g, x + dx, y + dy, '3')
            elif size > 0.6:
                g[y][x] = '5' if on == 0 else '4' if on == 1 else '3'
            else:
                g[y][x] = '3' if on != 2 else '2'
        out.append((f'f{f}', g))
    return out


def beam_turn(cx, cy, w, h, glass, n=16):
    """The lighthouse beam making a full turn, in `n` steps, as two layers in step: the half
    that points away from us goes behind the tower (it shortens, slips behind the lantern and is
    gone, then comes out on the other side); the half that points at us is drawn in front, swells
    to a flare as it faces us, and lights the lantern's glass. `glass` is the lantern's box
    (x0, y0, x1, y1), darkened while the lamp looks away."""
    back, front = [], []
    gx0, gy0, gx1, gy1 = glass
    for i in range(n):
        a = 2 * math.pi * i / n
        sx, cz = math.sin(a), math.cos(a)
        side = 1 if sx > 0 else -1
        length = int(150 * abs(sx)) + 6
        power = 0.55 + 0.45 * cz if cz > 0 else 0.35 + 0.4 * abs(sx)
        g = grid(w, h)
        if abs(sx) > 0.05:
            for d in range(1, length):
                half = 1 + d * 6 // max(60, length)
                fade = (1 - d / length) * power
                for dy in range(-half, half + 1):
                    x, y = cx + side * d, cy + dy
                    core = abs(dy) <= half // 3
                    if bayer(x, y) < fade * (0.9 if core else 0.45):
                        put(g, x, y, 'L' if core and d < length * 0.4 else 'Y' if core else 'y')
        lamp = grid(w, h)
        if cz > 0.6:                                                  # it faces us: a flare at the lantern
            r = 3 + 10 * (cz - 0.6) / 0.4
            for y in range(int(cy - r) - 1, int(cy + r) + 2):
                for x in range(int(cx - r * 1.6) - 1, int(cx + r * 1.6) + 2):
                    d = math.hypot((x - cx) / 1.6, y - cy) / r
                    if d < 1 and bayer(x, y) < (1 - d) * 0.9:
                        put(lamp, x, y, 'W' if d < 0.3 else 'L' if d < 0.6 else 'Y')
        elif cz < 0:                                                  # it looks away: the glass goes dim
            for y in range(gy0, gy1):
                for x in range(gx0, gx1):
                    if (x - cx) % 5 and bayer(x, y) < -cz * 0.9:
                        put(lamp, x, y, 'y' if math.hypot(x - cx, (y - cy) * 1.2) > 3 else 'Y')
        if cz > 0:
            for y in range(h):
                for x in range(w):
                    if g[y][x] != '.' and lamp[y][x] == '.':
                        lamp[y][x] = g[y][x]
            back.append((f'f{i}', grid(w, h)))
            front.append((f'f{i}', lamp))
        else:
            back.append((f'f{i}', g))
            front.append((f'f{i}', lamp))
    return back, front


def gull_frames(w=SW, h=40, seed=31, count=5, key='W', wing='4'):
    """A few gulls gliding, wings up and down in turn."""
    r = random.Random(seed)
    birds = [(r.randrange(w), r.randrange(4, h - 4), r.randrange(2)) for _ in range(count)]
    up = ['m...m', '.m.m.']
    flat = ['.....', 'mm.mm']
    out = []
    for f in range(2):
        g = grid(w, h)
        for x, y, ph in birds:
            shape = up if (f + ph) % 2 else flat
            stamp(g, x, y, shape)
            put(g, x + 2, y + 1, wing)
        out.append((f'f{f}', g))
    return out


# ---- the lighthouse in section ----------------------------------------------------------------
# A doll's-house cut through the lighthouse that is the family's home: the lantern on top, then
# the neglected attic, the floor where they sleep and the living room, on the rock in the sea.


def against_sun(g, warm_x, tones, rim='Oq', top=True, cold=None, depth=6):
    """Shade figures drawn in flat keys, one per part, lit by one warm light at column `warm_x`
    (the sun in front of them, or a candle beside them). `tones` maps each key to (inner, deep):
    deep fills the shape; the side toward the light burns with a two-pixel rim and turns to the
    inner tone over `depth` pixels, dithered; the top edge takes the rim too when `top` (a light
    in front), the far side a `cold` rim when given (a window or lightning behind them)."""
    h, w = len(g), len(g[0])
    out = [r[:] for r in g]
    def run(x, y, dx, dy, most):
        for k in range(most + 1):
            xx, yy = x + dx * (k + 1), y + dy * (k + 1)
            if not (0 <= xx < w and 0 <= yy < h) or g[yy][xx] == '.':
                return k
        return most + 1
    for y in range(h):
        for x in range(w):
            c = g[y][x]
            if c == '.':
                continue
            inner, deep = tones.get(c, (c, c))
            toward = 1 if warm_x > x else -1
            dw, dt, df = run(x, y, toward, 0, depth), run(x, y, 0, -1, 4), run(x, y, -toward, 0, 1)
            if dw == 0:
                o = rim[0] if speck(x, y, 5) < 0.75 else rim[1]
            elif dt == 0:
                o = (rim[0] if speck(x, y, 5) < 0.6 else rim[1]) if top else (cold or inner)
            elif dw == 1:
                o = rim[1] if speck(x, y, 6) < 0.55 else inner
            elif cold and df == 0:
                o = cold
            elif dw <= depth and bayer(x, y) < 1.05 - (dw - 1) / depth:
                o = inner
            elif dt <= 3 and bayer(x, y) < 0.8 - dt / 4:
                o = inner
            elif g[y - 1][x] != c and bayer(x, y) < 0.5:
                o = inner                                             # where one part meets another
            else:
                o = deep
            out[y][x] = o
    return out


def folds(g, mask, lines, tones, warm_x, rim='Oq'):
    """Folds in cloth on a shaded figure: each line of points is a crease, dark, with a light
    pixel beside it on the side toward the light; `tones` maps a part's key to (dark, light),
    looked up under each pixel, so one crease can cross a patchwork.
    Only where `mask` (the flat figure) has one of the keys the line names, and never over the
    `rim` keys that against_sun laid on the edges."""
    creases = set()
    for keys, pts in lines:
        for (ax, ay), (bx, by) in zip(pts, pts[1:]):
            n = max(abs(bx - ax), abs(by - ay), 1)
            for k in range(int(n) + 1):
                x, y = int(round(ax + (bx - ax) * k / n)), int(round(ay + (by - ay) * k / n))
                if 0 <= y < len(g) and 0 <= x < len(g[0]) and mask[y][x] in keys and g[y][x] not in rim:
                    dark, light = tones.get(mask[y][x], tones[keys[0]])
                    if bayer(x, y) < 0.75:                            # a soft crease, not a seam
                        g[y][x] = dark
                        creases.add((x, y))
                    sx = x + (1 if warm_x > x else -1)
                    if mask[y][sx] in keys and g[y][sx] not in rim and (sx, y) not in creases:
                        g[y][sx] = light


def seated_back(g, cx, seat, s, cloth, hair, skin, style='crop', lean=0):
    """Someone sitting on the jetty's end, seen from behind, holding a rod out in front: hips,
    back, shoulders, the elbows out at the sides, the head. `s` is the scale (1 for the father)."""
    film.blob(g, cx, seat - 4 * s, 15 * s, 6 * s, cloth)                              # hips on the boards
    film.trunk(g, (int(seat - 34 * s), int(cx - 13 * s + lean), int(cx + 13 * s + lean)),
               (int(seat - 4 * s), int(cx - 15 * s), int(cx + 15 * s)), cloth)          # the back
    film.blob(g, cx + lean, seat - 33 * s, 15 * s, 6 * s, cloth)                        # the shoulders
    for side in (-1, 1):                                                              # elbows, the arms forward
        film.capsule(g, (cx + lean + side * 13 * s, seat - 32 * s), (cx + side * 16 * s, seat - 18 * s),
                     4.2 * s, 3.6 * s, cloth)
    film.capsule(g, (cx + lean, seat - 38 * s), (cx + lean, seat - 35 * s), 4.2 * s, 4.6 * s, skin)   # the neck
    hx, hy = cx + lean * 1.4, seat - 47 * s
    film.blob(g, hx, hy, 9 * s, 10 * s, hair)
    film.blob(g, hx - 9 * s, hy + 2 * s, 1.8 * s, 3 * s, skin)                        # ears
    film.blob(g, hx + 9 * s, hy + 2 * s, 1.8 * s, 3 * s, skin)
    if style == 'spiky':
        for dx, dy in ((-7, -6), (-4, -10), (0, -11), (4, -10), (7, -6), (9, -1)):
            film.poly(g, [(hx + (dx - 2) * s, hy - 4 * s), (hx + (dx + 1) * s, hy + (dy - 1) * s), (hx + (dx + 2) * s, hy - 3 * s)], hair[1])
    return (hx, hy)


def growing():
    """ST1, growing up: dawn at the end of the jetty, the father and the boy fishing side by
    side, seen from behind against the sun coming up out of the sea. One light, the low sun in
    front of them: they are dark shapes with a warm rim, the boards catch its sheen, the mist
    lies on the water. No face is seen."""
    hz = 104
    sun = (206, hz - 1)
    sky_g = scenery.sky(SW, hz + 2, [(10, 'b'), (32, 'l'), (22, '6'), (16, 'q'), (12, 'O'), (12, 'L')])
    scenery.sun_glow(sky_g, sun[0], sun[1], 9)
    for y in range(hz, hz + 2):
        for x in range(SW):
            sky_g[y][x] = 'L'
    high = scenery.cloud_bank(SW, 20, 71, top='6', mid='v', under='l', lit='q', cover=0.58, scale=42)
    low = scenery.cloud_bank(SW, 12, 72, top='q', mid='6', under='v', lit='L', cover=0.55, scale=30)
    sea = scenery.sea_dashes(SW, SH - hz, 13, 'l', '2', '6', glint=(sun[0], 5, 70), far='q')
    mist = grid(SW, 14)
    mn = PNoise(SW, 30, 77)
    for y in range(14):
        for x in range(SW):
            if bayer(x, y) < (mn(x, y * 3) - 0.35) * (1 - abs(y - 6) / 8) * 1.4:
                mist[y][x] = '6' if y < 6 else 'v'
    deck = grid(SW, SH)
    end_y, near_y = 150, SH + 30
    tex = PNoise(SW, 6, 19)
    for y in range(end_y, SH):                                        # the jetty running out under us
        t = (y - end_y) / (near_y - end_y)
        half = 44 + t * 160
        x0, x1 = int(192 - half), int(192 + half)
        board = int(math.log(1 + (y - end_y) * 0.35) * 5)
        for x in range(max(0, x0), min(SW, x1)):
            u = (x - 192) / half
            v = 0.55 - abs(u) * 0.25 + (tex(x * 2, y * 0.4) - 0.5) * 0.35 - t * 0.5
            c = ramp_pick(v, x, y, [0.1, 0.35, 0.6], 'uUzn', 0.05)
            if abs(u) < 0.22 - t * 0.1 and speck(x // 4, y, 31) > 0.7 and c in 'zn':
                c = 'Z' if t < 0.25 else 'n'                          # the sun's sheen along the wet boards
            deck[y][x] = c
        nxt = int(math.log(1 + (y + 1 - end_y) * 0.35) * 5)
        if nxt != board:                                              # the gaps between boards
            for x in range(max(0, x0), min(SW, x1)):
                deck[y][x] = 'u'
        for x in (x0, x0 + 1, x1 - 2, x1 - 1):                        # the side beams
            if 0 <= x < SW:
                deck[y][x] = 'u'
    for y in range(end_y, end_y + 4):                                 # the jetty's end, its edge lit
        for x in range(148, 237):
            deck[y][x] = 'n' if y == end_y else deck[y][x]
    for px in (150, 233):                                             # the two end posts, a rope between
        for y in range(end_y - 14, end_y + 6):
            for x in range(px - 3, px + 3):
                deck[y][x] = 'u' if x < px - 1 else 'U' if x < px + 2 else 'n'
        deck[end_y - 15][px - 2] = 'U'; deck[end_y - 15][px - 1] = 'n'
    people_ = grid(SW, SH)
    fh = seated_back(people_, 178, end_y + 2, 1.0, 'zzz', 'UUU', 'kkk', lean=-1)
    film.blob(people_, 177, end_y - 34, 9, 3.2, 'XXX')                # his collar, turned up
    bh = seated_back(people_, 216, end_y + 2, 0.7, 'bbb', 'nnn', 'sss', 'spiky', lean=1)
    mask = [r[:] for r in people_]
    people_ = against_sun(people_, sun[0], {'z': ('U', 'u'), 'X': ('z', 'U'), 'U': ('u', 'K'), 'k': ('k', 'u'),
                                            'b': ('B', 'b'), 'n': ('U', 'u'), 's': ('k', 'U')})
    folds(people_, mask, [('z', [(177, 121), (177, 134), (178, 147)]),                 # the jacket's back seam
                          ('z', [(168, 123), (165, 131), (167, 141)]),                 # over the shoulder blades
                          ('z', [(188, 123), (191, 132), (189, 142)]),
                          ('z', [(165, 147), (171, 144), (178, 147), (184, 144), (191, 147)]),   # bunched at the waist
                          ('z', [(161, 127), (159, 134)]), ('z', [(195, 127), (197, 134)]),     # the elbows bent
                          ('U', [(171, 97), (169, 104)]), ('U', [(176, 95), (175, 104)]),       # his hair, combed by the wind
                          ('U', [(181, 95), (183, 103)]), ('U', [(185, 98), (187, 105)]),
                          ('b', [(216, 131), (216, 140), (217, 148)]),                 # the boy's shirt
                          ('b', [(209, 133), (207, 141)]), ('b', [(223, 133), (225, 141)]),
                          ('n', [(213, 111), (212, 117)]), ('n', [(219, 110), (221, 116)])],
          {'z': ('K', 'U'), 'U': ('K', 'u'), 'b': ('K', 'B'), 'n': ('u', 'U')}, sun[0])
    rods = []
    for f in range(4):                                                # the rods bob, the lines drift
        g = grid(SW, SH)
        bob = [0, 1, 2, 1][f]
        for (hx, hy), tip, water in (((166, end_y - 22), (96, 58 + bob), (84, hz + 34)),
                                     ((226, end_y - 16), (282, 84 - bob), (296, hz + 28))):
            n = 60
            for i in range(n + 1):
                t = i / n
                x = hx + (tip[0] - hx) * t
                y = hy + (tip[1] - hy) * t - math.sin(t * math.pi) * 3 + t * t * bob * 2
                put(g, int(x), int(y), 'u' if t < 0.5 else 'U')
            for i in range(41):
                t = i / 40
                x = tip[0] + (water[0] - tip[0]) * t + math.sin(t * math.pi) * (2 + f % 2)
                y = tip[1] + (water[1] - tip[1]) * t
                if i % 2 == 0:
                    put(g, int(x), int(y), '6')
            put(g, water[0], water[1] - 1 + (f % 2), 'R'); put(g, water[0], water[1] - 2 + (f % 2), 'W')   # the float
            for k in range(2 + f % 2):                                # its rings
                put(g, water[0] - 3 - k * 2, water[1] + 1, 'q'); put(g, water[0] + 3 + k * 2, water[1] + 1, 'q')
        rods.append((f'f{f}', g))
    layers = [dict(sprite='story_growing_sky'),
              dict(sprite='story_growing_high', y=14, repeat_x=True, drift=-2),
              dict(sprite='story_growing_low', y=70, repeat_x=True, drift=-4),
              dict(sprite='story_growing_sea', y=hz, frame_ms=650),
              dict(sprite='story_growing_mist', y=hz - 4, repeat_x=True, drift=3),
              dict(sprite='story_growing_gulls', y=30, repeat_x=True, drift=6, frame_ms=240),
              dict(sprite='story_growing_rods', frame_ms=500),
              dict(sprite='story_growing_deck'),
              dict(sprite='story_growing_people')]
    sprites = [('story_growing_sky', SW, hz + 2, [('base', sky_g)]),
               ('story_growing_high', SW, 20, [('base', high)]),
               ('story_growing_low', SW, 12, [('base', low)]),
               ('story_growing_sea', SW, SH - hz, sea),
               ('story_growing_mist', SW, 14, [('base', mist)]),
               ('story_growing_gulls', SW, 40, gull_frames(seed=37, count=3, key='l', wing='b')),
               ('story_growing_rods', SW, SH, rods),
               ('story_growing_deck', SW, SH, [('base', deck)]),
               ('story_growing_people', SW, SH, [('base', people_)])]
    return layers, sprites


def lightning(w, h, x0, seed):
    """A flash far off over the sea: the frames before it are empty (the pause holds f0)."""
    r = random.Random(seed)
    pts = [(x0, 30)]
    while pts[-1][1] < h - 2:
        x, y = pts[-1]
        pts.append((x + r.randint(-4, 4), y + r.randint(3, 7)))
    frames = [('f0', grid(w, h))]
    for f, (bolt, glow) in enumerate(((True, 0.25), (False, 0.12), (True, 0.18), (False, 0.0))):
        g = grid(w, h)
        for y in range(10, h):
            for x in range(x0 - 60, x0 + 60):
                d = math.hypot(x - x0, (y - h) * 1.6) / 70
                if bayer(x, y) < glow * (1 - d):
                    put(g, x, y, 'l')
        if bolt:
            for (ax, ay), (bx, by) in zip(pts, pts[1:]):
                line(g, ax, ay, bx, by, '5')
        frames.append((f'f{f + 1}', g))
    return frames


def candle_flame(w=9, h=13):
    """A big candle flame swaying, for close shots."""
    out = []
    for f, lean in enumerate((0, 1, 0, -1)):
        g = grid(w, h)
        cx = w // 2
        for y in range(h):
            t = y / (h - 1)                                           # 0 at the tip
            half = 3.4 * math.sin(math.pi * min(1, t * 1.15)) ** 0.8
            off = lean * (1 - t) * 1.6
            for x in range(w):
                d = abs(x - cx - off)
                if d <= half:
                    put(g, x, y, 'W' if d < half * 0.35 and t > 0.45 else 'L' if d < half * 0.7 else 'Y' if t < 0.8 else 'O')
        put(g, cx, h - 1, 'm')
        out.append((f'f{f}', g))
    return out


def plaster_wall(w, h, fx, fy, seed, corners=(), ramp='KuUzX', reach=260):
    """The round tower's inner wall by one candle at (fx, fy): old lime plaster, darker toward
    the frame's edges as the wall curves away and falling off into the dark away from the flame;
    fine grain, a faint mottling and hairline cracks running from `corners`. `ramp` runs from
    dark to light (warm for a candle, cold for the moon); `reach` is how far the light carries."""
    mott = PNoise(w, 14, seed)
    out = grid(w, h)
    for y in range(h):
        for x in range(w):
            d = math.hypot(x - fx, (y - fy) * 1.2)
            curve = ((x - w / 2) / (w / 2)) ** 2
            v = 1.0 - d / reach - curve * 0.3 + (mott(x, y) - 0.5) * 0.1 + (speck(x, y, seed) - 0.5) * 0.05
            out[y][x] = ramp_pick(v, x, y, [0.12, 0.38, 0.62, 0.86], ramp, 0.06)
    darker = {k: ramp[max(i - 1, 0)] for i, k in enumerate(ramp)}
    lighter = {k: ramp[min(i + 1, len(ramp) - 1)] for i, k in enumerate(ramp)}
    r = random.Random(seed)
    for cx, cy, dx in corners:                                        # hairline cracks
        for _ in range(2):
            x, y = cx, cy
            for k in range(r.randrange(14, 30)):
                if not (0 <= x < w - 1 and 0 <= y < h):
                    break
                out[y][x] = darker[out[y][x]]
                if k % 2:
                    out[y][x + 1] = lighter[out[y][x + 1]]
                y += 1 if r.random() < 0.6 else 0
                x += dx if r.random() < 0.7 else -dx
    return out


ARM = [(-1.5 * k, -3 * k) for k in range(5)]                         # Gran's elbow and hand, rest to raised
# Her arm in time with the lightning: the flash layer turns in 3200 + 5 x 90 = 3650 ms, so 25 steps of
# 146 ms make the same turn. She lifts her arm just before the flash, points at it while it lasts,
# and lowers it as the next turn begins.
ARM_STEPS = ['f3', 'f2', 'f1'] + ['f0'] * 15 + ['f1', 'f2', 'f3', 'f4', 'f4', 'f4', 'f4']


def warning():
    """ST1, the warning. Night in the lighthouse, a storm on the sea: Gran stands at the big
    window of the round room and points out at the dark water, telling of the world beyond it;
    the boy kneels on the bench beside her and looks where she points. Both are seen from
    behind. Two lights: the candle on the sill between them warms the sides that face it and the
    stone round the window; the storm behind the glass gives their outline a cold edge, and now
    and then lightning lights the sea far off. Rain runs down the glass. No face is seen."""
    fx, fy = 206, 132                                                 # the candle flame
    wx0, wy0, wx1, wy1 = 112, 18, 300, 138                            # the window's glass
    def in_window(x, y):
        return wx0 - 4 < x < wx1 + 4 and wy0 - 4 < y < wy1 + 14
    wall = plaster_wall(SW, SH, fx, fy, 51, corners=((wx0 - 9, wy0 - 9, -1), (wx1 + 8, wy0 - 9, 1), (wx0 - 16, wy1 + 13, -1)))
    for y in range(wy0 - 9, wy1 + 2):                                 # the deep reveal, smooth worn stone
        for x in range(wx0 - 9, wx1 + 9):
            if wx0 <= x < wx1 and wy0 <= y < wy1:
                continue
            d = math.hypot(x - fx, (y - fy) * 1.25)
            inset = min(x - (wx0 - 9), (wx1 + 9) - x, y - (wy0 - 9))
            v = 1.4 - d / 90 + (speck(x // 2, y // 2, 12) - 0.5) * 0.3 - (0.35 if inset < 2 else 0)
            wall[y][x] = ramp_pick(v, x, y, [0.25, 0.65, 1.05], 'KuUz', 0.08)
    for y in range(wy1, wy1 + 14):                                    # the stone sill, its edge chipped
        for x in range(wx0 - 16, wx1 + 16):
            d = math.hypot(x - fx, (y - fy) * 1.25)
            top = y < wy1 + 4 - (1 if speck(x // 3, 0, 14) > 0.8 else 0)
            v = (1.6 if top else 1.0) - d / 110 + (speck(x, y, 15) - 0.5) * 0.25
            wall[y][x] = ramp_pick(v, x, y, [0.2, 0.6, 1.0, 1.35], 'KuUzX', 0.06)
        if y == wy1 + 13:
            for x in range(wx0 - 16, wx1 + 16):
                wall[y][x] = 'K'
    for y in range(196, SH):                                          # the floor, boards toward us
        for x in range(SW):
            d = math.hypot(x - fx, (y - fy) * 1.4)
            v = 0.9 - d / 170 + (speck(x // 9, y, 17) - 0.5) * 0.2
            c = ramp_pick(v, x, y, [0.2, 0.5], 'KuU', 0.06)
            if (x - 192) * 12 // (y - 150) % 26 == 0:
                c = 'K'
            wall[y][x] = 'K' if y == 196 else c
    cx_, cy_ = 52, 74                                                 # a coil of rope on a peg, in the shade
    for y in range(cy_ - 20, cy_ + 22):
        for x in range(cx_ - 16, cx_ + 17):
            e = math.hypot((x - cx_) / 13, (y - cy_) / 18)
            if 0.72 < e < 1.0:
                a = math.atan2(y - cy_, x - cx_)
                twist = (a * 9 + e * 6) % 1.0
                lit = x > cx_ + 4
                wall[y][x] = ('U' if twist < 0.45 else 'u') if lit else ('u' if twist < 0.45 else 'K')
    for y in range(cy_ - 26, cy_ - 17):
        wall[y][cx_] = 'u'; wall[y][cx_ + 1] = 'U'
    for y in range(cy_ + 16, cy_ + 34):                               # its loose end
        x = cx_ + 6 + int(2 * math.sin(y / 4))
        wall[y][x] = 'u'; wall[y][x + 1] = 'U' if y % 3 else 'u'
    for x in range(318, 362):                                         # a shelf, a cold lantern on it
        wall[96][x] = 'U'; wall[97][x] = 'u'; wall[98][x] = 'K'
    lx_, ly_ = 336, 95
    for y in range(ly_ - 18, ly_):
        for x in range(lx_ - 6, lx_ + 7):
            u = (x - lx_) / 6
            if y < ly_ - 15 or y > ly_ - 3 or abs(u) > 0.7:
                c = 'U' if u < -0.3 else 'u'                          # the tin frame
            else:
                c = 'b' if speck(x, y, 16) > 0.2 else 'l'             # dark glass
            wall[y][x] = c
    for y in range(ly_ - 24, ly_ - 18):                               # its ring
        for x in range(lx_ - 3, lx_ + 4):
            if abs(math.hypot(x - lx_, (y - (ly_ - 21)) * 1.2) - 2.6) < 0.8:
                wall[y][x] = 'U' if x < lx_ else 'u'
    hz = 84                                                           # the storm outside, its horizon
    view = grid(SW, SH)
    sky_n = PNoise(SW, 26, 33)
    for y in range(wy0, wy1):
        for x in range(wx0, wx1):
            if y < hz:
                v = sky_n(x, y * 2.2) + (y - wy0) / 140
                view[y][x] = ramp_pick(v, x, y, [0.5, 0.72, 0.9], 'bBl3', 0.06)
            else:
                view[y][x] = 'b'
    sea = scenery.sea_dashes(wx1 - wx0, wy1 - hz, 35, 'b', 'B', '4', far='l')
    r = random.Random(57)
    drops = [(r.randrange(wx0 + 2, wx1 - 2), r.randrange(wy0, wy1), r.randrange(1, 4)) for _ in range(46)]
    storm = []
    for f, (_, sg) in enumerate(sea):
        g = grid(SW, SH)
        for y in range(wy1 - hz):
            for x in range(wx1 - wx0):
                g[hz + y][wx0 + x] = sg[y][x]
        for y in range(wy0, wy1):                                     # fine rain beyond the glass
            for x in range(wx0, wx1):
                if speck(x, (y + f * 4) // 3, 90) > 0.985 or (speck(x, (y + f * 4 - 1) // 3, 90) > 0.985 and y % 3):
                    g[y][x] = 'l' if y < hz else '3'
        storm.append((f'f{f}', g))
    running = []
    for f in range(4):                                                # drops running down the glass, with trails
        g = grid(SW, SH)
        for x, y0, v in drops:
            y = wy0 + (y0 - wy0 + f * v * 3) % (wy1 - wy0 - 3)
            for k in range(1, 3 + v * 2):
                if y - k > wy0 and bayer(x, y - k) < 0.6 - k * 0.08:
                    put(g, x, y - k, 'l')
            put(g, x, y, '3'); put(g, x, y + 1, 'b'); put(g, x - 1, y, 'l')
        running.append((f'f{f}', g))
    flash = lightning(wx1 - wx0, hz - wy0 + 6, 120, 44)
    flash = [(n, [['.'] * wx0 + row + ['.'] * (SW - wx1) for row in g]) for n, g in flash]
    frame_ = grid(SW, SH)
    grain = PNoise(SW, 5, 61)
    for y in range(wy0, wy1):                                         # oak mullions, a cross, worn
        for x in range(wx0, wx1):
            wob = (speck(0, y // 3, 62) > 0.8) - (speck(1, x // 3, 63) > 0.85)
            vbar = abs(x - (wx0 + wx1) // 2) < 2 + (wob > 0)
            hbar = abs(y - 70) < 2 + (wob < 0)
            edge = x < wx0 + 3 or x >= wx1 - 3 or y < wy0 + 3
            if vbar or hbar or edge:
                d = math.hypot(x - fx, (y - fy) * 1.25)
                v = 1.3 - d / 95 + (grain(x * (3 if hbar else 1), y * (1 if hbar else 3)) - 0.5) * 0.5
                c = ramp_pick(v, x, y, [0.25, 0.7, 1.05], 'KuUn', 0.06)
                if speck(x, y, 64) > 0.96:
                    c = 'n' if d < 90 else 'U'                        # nicks and scratches in the wood
                frame_[y][x] = c
    for y in range(fy + 3, wy1 + 1):                                  # the candle, wax run down it
        for x in range(fx - 2, fx + 3):
            frame_[y][x] = 'w' if x < fx + 1 else 'x'
        if y > fy + 6 and speck(fx - 3, y, 65) > 0.5:
            frame_[y][fx - 3] = 'w'
    flame = candle_flame()
    glow = []
    for f in range(4):                                                # its light on the glass, breathing
        g = grid(SW, SH)
        for y in range(fy - 26, fy + 10):
            for x in range(fx - 34, fx + 34):
                d = math.hypot(x - fx, (y - fy + 6) * 1.2)
                if wx0 <= x < wx1 and wy0 <= y < wy1 and d < 22 + f % 2 * 2 and speck(x, y, 70 + f) < 0.3 - d / 80:
                    g[y][x] = 'y' if d > 8 else 'Y'
        glow.append((f'f{f}', g))
    people_frames = []
    for f in range(len(ARM)):                                         # her arm, from rest to raised at the flash
        e1, e2 = ARM[f]
        people_ = grid(SW, SH)
        gx, gy = 150, 74                                                  # Gran's head
        film.trunk(people_, (gy + 22, gx - 24, gx + 20), (SH, gx - 33, gx + 28), 'uuu')       # the dark dress
        film.blob(people_, gx - 2, gy + 22, 25, 11, 'PPP')                                     # the shawl on round shoulders
        film.poly(people_, [(gx - 29, gy + 24), (gx + 23, gy + 24), (gx + 4, gy + 74), (gx - 3, gy + 76)], 'P')
        film.capsule(people_, (gx + 17, gy + 24), (gx + 32, gy + 10 + e1), 6.2, 5.2, 'uuu')        # upper arm, the elbow
        film.capsule(people_, (gx + 32, gy + 10 + e1), (gx + 43, gy - 7 + e2), 5, 3.8, 'uuu')            # forearm in its sleeve
        film.capsule(people_, (gx + 43, gy - 7 + e2), (gx + 46, gy - 11 + e2), 3, 2.6, 'kkk')            # the wrist
        film.blob(people_, gx + 48, gy - 13 + e2, 3.4, 3, 'kkk')                                    # the hand
        film.capsule(people_, (gx + 50, gy - 15 + e2), (gx + 56, gy - 22 + e2 + e1), 1.3, 1.1, 'kkk')         # the finger, pointing
        film.capsule(people_, (gx + 46, gy - 15 + e2), (gx + 47, gy - 19 + e2), 1.1, 1, 'kkk')           # the thumb
        film.capsule(people_, (gx, gy + 8), (gx + 1, gy + 15), 5, 6, 'kkk')                   # the neck
        film.blob(people_, gx, gy, 11, 12, '444')                                              # her grey hair
        film.blob(people_, gx + 1, gy - 11, 6.5, 5.5, '444')                                   # the bun
        bxh, byh = 252, 98                                                # the boy's head
        sy = byh + 77                                                 # the stool he stands on
        for y in range(sy, sy + 4):
            for x in range(bxh - 15, bxh + 16):
                people_[y][x] = 'U'
        for x0_, x1_ in ((bxh - 12, bxh - 15), (bxh + 12, bxh + 15)):
            film.capsule(people_, (x0_, sy + 3), (x1_, sy + 19), 1.6, 1.8, 'UUU')
        for side, lift in ((-1, 0), (1, -2)):                         # his legs in trousers, one heel up on tiptoe
            film.capsule(people_, (bxh + side * 5, byh + 44), (bxh + side * 6, byh + 59), 6.6, 5.6, 'QQQ')
            film.capsule(people_, (bxh + side * 6, byh + 59), (bxh + side * 6.5, byh + 71 + lift), 5.4, 4.6, 'QQQ')
            film.blob(people_, bxh + side * 7, byh + 74 + lift, 5.2, 3, 'uuu')               # his shoes
        film.trunk(people_, (byh + 13, bxh - 13, bxh + 13), (byh + 40, bxh - 13, bxh + 13), 'bbb')  # his back, his jumper
        film.trunk(people_, (byh + 40, bxh - 13, bxh + 13), (byh + 48, bxh - 12, bxh + 12), 'QQQ')  # trousers at the hips
        film.blob(people_, bxh, byh + 14, 14, 6, 'bbb')
        for side in (-1, 1):                                                                   # his arms to the sill
            film.capsule(people_, (bxh + side * 12, byh + 16), (bxh + side * 16, byh + 36), 4, 3.4, 'bbb')
        film.capsule(people_, (bxh, byh + 7), (bxh, byh + 12), 3.6, 4, 'kkk')
        film.blob(people_, bxh, byh, 9, 10, 'nnn')
        for dx, dy in ((-7, -6), (-4, -10), (0, -11), (4, -10), (7, -6), (9, -1)):
            film.poly(people_, [(bxh + dx - 2, byh - 4), (bxh + dx + 1, byh + dy - 1), (bxh + dx + 2, byh - 3)], 'n')
        film.blob(people_, bxh - 9, byh + 2, 1.8, 3, 'kkk'); film.blob(people_, bxh + 9, byh + 2, 1.8, 3, 'kkk')
        mask = [row[:] for row in people_]
        people_ = against_sun(people_, fx, {'P': ('P', 'p'), 'v': ('P', 'p'), 'u': ('u', 'K'), 'k': ('k', 'u'),
                                            '4': ('3', '2'), 'b': ('B', 'b'), 'n': ('U', 'u'), 'm': ('l', 'm'), 'U': ('U', 'u'), 'Q': ('Q', 'b')}, top=False, cold='l')
        folds(people_, mask, [('P', [(gx - 20, gy + 26), (gx - 12, gy + 44), (gx - 4, gy + 66)]),       # the shawl, drawn to its point
                              ('P', [(gx - 6, gy + 25), (gx - 2, gy + 46), (gx + 1, gy + 68)]),
                              ('P', [(gx + 10, gy + 26), (gx + 8, gy + 44), (gx + 4, gy + 64)]),
                              ('P', [(gx - 26, gy + 18), (gx - 14, gy + 14), (gx + 2, gy + 13)]),
                              ('u', [(gx - 24, gy + 90), (gx - 26, gy + 130)]), ('u', [(gx - 10, gy + 84), (gx - 11, gy + 140)]),
                              ('u', [(gx + 8, gy + 82), (gx + 10, gy + 140)]), ('u', [(gx + 20, gy + 92), (gx + 24, gy + 140)]),
                              ('u', [(gx + 28, gy + 12 + e1), (gx + 33, gy + 7 + e1)]),                      # the sleeve at the elbow
                              ('4', [(gx - 6, gy + 6), (gx - 3, gy - 8)]), ('4', [(gx, gy + 7), (gx + 1, gy - 9)]),
                              ('4', [(gx + 6, gy + 6), (gx + 4, gy - 8)]),                          # combed up to the bun
                              ('b', [(bxh, byh + 14), (bxh, byh + 44)]), ('b', [(bxh - 8, byh + 18), (bxh - 9, byh + 36)]),
                              ('b', [(bxh + 8, byh + 18), (bxh + 10, byh + 36)]),
                              ('Q', [(bxh, byh + 46), (bxh, byh + 52)]),                       # the seam between the legs
                              ('Q', [(bxh - 9, byh + 57), (bxh - 4, byh + 59)]), ('Q', [(bxh + 4, byh + 57), (bxh + 9, byh + 58)]),   # creases at the knees
                              ('n', [(bxh - 3, byh - 6), (bxh - 4, byh + 4)]), ('n', [(bxh + 3, byh - 6), (bxh + 4, byh + 4)])],
              {'P': ('K', 'P'), 'u': ('K', 'u'), '4': ('2', '4'), 'b': ('K', 'B'), 'n': ('u', 'U'), 'm': ('K', 'l'), 'Q': ('K', 'l')}, fx)
        for k in range(20):                                                # the fringe, thread by thread
            x = gx - 28 + k * 2.6
            y = (gy + 25 + (x - (gx - 29)) * 50 / 33) if x < gx + 4 else (gy + 74 - (x - (gx + 4)) * 50 / 19)
            for d in range(2 + (k % 3)):
                if people_[int(y) + 2 + d][int(x)] in 'uK':
                    people_[int(y) + 2 + d][int(x)] = 'P' if d == 0 else 'p'
        people_frames.append((f'f{f}', people_))
    layers = [dict(sprite='story_warning_wall'),
              dict(sprite='story_warning_view'),
              dict(sprite='story_warning_flash', frame_ms=90, pause_ms=3200),
              dict(sprite='story_warning_storm', frame_ms=260),
              dict(sprite='story_warning_drops', frame_ms=330),
              dict(sprite='story_warning_glow', frame_ms=300),
              dict(sprite='story_warning_frame'),
              dict(sprite='story_warning_flame', x=fx - 4, y=fy - 9, frame_ms=180),
              dict(sprite='story_warning_people', frames=ARM_STEPS, frame_ms=146)]
    sprites = [('story_warning_wall', SW, SH, [('base', wall)]),
               ('story_warning_view', SW, SH, [('base', view)]),
               ('story_warning_flash', SW, len(flash[0][1]), flash),
               ('story_warning_storm', SW, SH, storm),
               ('story_warning_drops', SW, SH, running),
               ('story_warning_glow', SW, SH, glow),
               ('story_warning_frame', SW, SH, [('base', frame_)]),
               ('story_warning_flame', 9, 13, flame),
               ('story_warning_people', SW, SH, people_frames)]
    return layers, sprites


def shore(x, base, amp=8, k=70):
    return int(base + amp * math.sin(x / k))


def seat(rows):
    return rows[:-4]


TUG = [(0, 0), (1, -1), (2, -1), (1, 0)]                               # the hand, pulled by the kite string


def boy_back(f, light=(0.7, -0.5), tug=(0, 0)):
    """The boy from behind at medium size (about 60 rows), his right arm up holding a kite
    string, his hair and shirt moving in the wind. Lit by a low sun on the right. Keys: hair
    u U n, skin k s S, shirt b B c (the player's)."""
    g = grid(48, 66)
    cx, hy = 22, 14
    skin, cloth, hair = ('S', 's', 'k'), ('c', 'B', 'b'), ('n', 'U', 'u')
    shorts = ('X', 'z', 'U')
    film.capsule(g, (cx - 4, hy + 36), (cx - 5, hy + 49), 3, 2.5, skin, light)   # legs
    film.capsule(g, (cx + 4, hy + 36), (cx + 6, hy + 49), 3, 2.5, skin, light)
    for fx_, d in ((cx - 5, -1), (cx + 6, 1)):                        # feet in the sand
        film.blob(g, fx_ + d, hy + 50, 3, 1.6, skin, light)
    film.trunk(g, (hy + 28, cx - 9, cx + 9), (hy + 38, cx - 10, cx + 10), shorts, light)
    for y in range(hy + 33, hy + 39):                                 # the gap between the legs
        put(g, cx, y, 'u')
    film.capsule(g, (cx - 8, hy + 12), (cx - 11, hy + 24), 3, 2.5, cloth, light)  # the arm at his side
    film.capsule(g, (cx - 11, hy + 24), (cx - 11, hy + 31), 2.2, 2, skin, light)
    film.blob(g, cx - 11, hy + 32, 2.2, 2.2, skin, light)
    film.trunk(g, (hy + 10, cx - 9, cx + 9), (hy + 30, cx - 9, cx + 9), cloth, light)
    film.blob(g, cx, hy + 13, 10, 4, cloth, light, clip=lambda x, y: y < hy + 14)
    for y in range(hy + 16, hy + 29, 4):                              # folds, and the shirt lifting
        put(g, cx - 3 + (y // 4) % 3, y, 'b'); put(g, cx - 2 + (y // 4) % 3, y + 1, 'b')
    for y in range(hy + 18, hy + 30):
        put(g, cx + 9 + f + (1 if y > hy + 24 else 0), y, 'B')
    ex, ey = cx + 13 + tug[0] / 2, hy + 3 + tug[1] / 2                # the arm up, the elbow following the hand halfway
    hx, hy_ = cx + 16 + tug[0], hy - 7 + tug[1]
    film.capsule(g, (cx + 8, hy + 12), (ex, ey), 3, 2.6, cloth, light)
    film.capsule(g, (ex, ey), (hx, hy_), 2.4, 2.1, skin, light)
    film.blob(g, hx, hy_ - 2, 2.4, 2.6, skin, light)
    film.capsule(g, (cx, hy + 7), (cx, hy + 10), 2.6, 2.8, skin, light)          # neck
    film.blob(g, cx - 7, hy + 1, 1.5, 2.5, skin, light)                # ears
    film.blob(g, cx + 7, hy + 1, 1.5, 2.5, skin, light)
    film.blob(g, cx, hy - 1, 7, 7.5, hair, light)                      # the back of his head
    tips = [(-6, -6), (-3, -9), (0, -10), (3, -9), (6, -7), (8, -3)]
    for i, (dx, dy) in enumerate(tips):                               # spikes, combed by the wind
        film.poly(g, [(cx + dx - 2, hy - 4), (cx + dx + 2 + f, hy + dy - 1), (cx + dx + 2, hy - 3)], 'U' if dx < 2 else 'n')
    for dx in (-5, -2, 1, 4):                                         # down the nape
        film.poly(g, [(cx + dx - 1, hy + 4), (cx + dx + 1, hy + 8), (cx + dx + 2, hy + 4)], 'u' if dx < 0 else 'U')
    return backlit(g)


FAMILY = [('S', 's', 'k'), ('c', 'B', 'b'), ('n', 'U', 'u'), ('X', 'z', 'U')]


def backlit(g):
    """A figure against a low sun on the right, with no outline: the edge toward the sun burns
    gold and the pixel inside it takes the lightest step of its colour; the edge away from the
    sun takes the darkest step, so the shape reads on the sand without an ink line."""
    h, w = len(g), len(g[0])
    out = [r[:] for r in g]
    def fam(c):
        return next((f for f in FAMILY if c in f), None)
    for y in range(h):
        for x in range(w):
            c = g[y][x]
            f = fam(c)
            if not f:
                continue
            right = x + 1 >= w or g[y][x + 1] == '.'
            left = x == 0 or g[y][x - 1] == '.'
            up = y == 0 or g[y - 1][x] == '.'
            if right or (up and x > 0 and g[y - 1][x - 1] == '.' and bayer(x, y) < 0.5):
                out[y][x] = 'O' if speck(x, y, 3) < 0.8 else 'q'
            elif x + 2 < w and g[y][x + 2] == '.':
                out[y][x] = f[0]
            elif left:
                out[y][x] = f[2]
    return out


MOON_COOL = {'2': 'm', '1': 'b'}


def tower_night(g, cx, top, base, seed=5):
    """Saltmere's lighthouse as on the title (grey stone banded red, a railed gallery, the lit
    lantern, a red dome), large, under a moon on the upper left: lit on the left, cold blue-violet
    on the right, no outline. `top` is the dome's tip, `base` where the tower meets the rock.
    Returns the lantern's centre and the lit window's box."""
    tex = PNoise(64, 6, seed)
    shaft = top + 26                                                  # the gallery's floor
    stone, red = '4321', 'RRrp'
    for y in range(shaft, base + 1):
        t = (y - shaft) / (base - shaft)
        half = 9 + t * 7
        band = ((y - shaft - 4) // 12) % 2 == 0 and y < base - 8
        ramp = red if band else stone
        for x in range(int(cx - half), int(cx + half) + 1):
            u = (x - cx) / half
            lit = -u * 0.9 + (tex(x, y * 1.6) - 0.5) * 0.5 - t * 0.25
            k = 0 if lit > 0.45 else 1 if lit > 0.0 else 2 if lit > -0.5 else 3
            if bayer(x, y) < 0.35 and 0 < k < 3 and abs(lit - (0.45, 0.0, -0.5)[k - 1]) < 0.12:
                k -= 1
            c = ramp[k]
            if (y - shaft) % 6 == 5 and bayer(x, y) < 0.5:              # the courses, a soft step darker
                c = ramp[min(3, k + 1)]
            if u > 0.55 and c in MOON_COOL and bayer(x, y) < 0.6:
                c = MOON_COOL[c]
            if u < -0.86 and not band and y % 2:                      # the moon's edge on the stone
                c = '5'
            put(g, x, y, c)
    for x in range(cx - 13, cx + 14):                                 # the gallery: a ledge and a rail
        u = (x - cx) / 13
        put(g, x, shaft, '3' if u < -0.3 else '2' if u < 0.4 else '1')
        put(g, x, shaft - 1, '4' if u < -0.3 else '3' if u < 0.4 else 'm')
        put(g, x, shaft + 1, 'm')
        if x % 3 == 0:
            for y in range(shaft - 5, shaft - 1):
                put(g, x, y, '2' if u < 0 else 'm')
        put(g, x, shaft - 5, '3' if u < 0 else '1')
    lx, ly = cx, shaft - 11                                           # the lantern, lit from inside
    for y in range(shaft - 17, shaft - 5):
        for x in range(cx - 7, cx + 8):
            d = math.hypot(x - lx, (y - ly) * 1.2)
            c = 'W' if d < 2.5 else 'L' if d < 5 else 'Y'
            if (x - cx) % 5 == 0:
                c = '1' if x < cx + 3 else 'm'                         # the mullions
            put(g, x, y, c)
    for i, y in enumerate(range(top, shaft - 17)):                    # the dome, red, a ball on top
        half = int(1 + (y - top) * 8 / (shaft - 17 - top))
        for x in range(cx - half, cx + half + 1):
            u = (x - cx) / max(1, half)
            c = 'R' if u < -0.3 else 'r' if u < 0.5 else 'p'
            if y >= shaft - 19:
                c = 'o' if u < 0.2 else 'R'                           # the lantern lights its rim
            put(g, x, y, c)
    put(g, cx, top - 1, '2'); put(g, cx, top - 2, '3')
    win = (cx - 3, base - 30, 5, 7)                                   # the low window, the birth room
    for y in range(shaft + 18, shaft + 23):                           # a dark window higher up
        for x in range(cx - 1, cx + 2):
            put(g, x, y, '1' if x < cx + 1 else 'm')
    return (lx, ly), win


def birth():
    """ST1, the birth: a night on Saltmere. The lighthouse, as on the title, stands large on its
    rock, its beam turning; one low window is warm, where the boy is being born. The moon on the
    upper left lights everything: rock and stone cold, warm only at the window and the lantern."""
    hz = 118
    moon = (98, 40)
    sky_g = scenery.sky(SW, hz + 2, [(30, 'K'), (38, 'b'), (36, 'B'), (16, 'l')])
    for y in range(moon[1] - 30, moon[1] + 30):                       # the moon's halo, faint
        for x in range(moon[0] - 30, moon[0] + 30):
            d = math.hypot(x - moon[0], y - moon[1])
            if 10 < d < 26 and bayer(x, y) < 0.3 - (d - 10) / 55 and speck(x, y, 13) > 0.25:
                put(sky_g, x, y, 'l' if d < 16 else 'B')
    for y in range(moon[1] - 10, moon[1] + 11):
        for x in range(moon[0] - 10, moon[0] + 11):
            d = math.hypot(x - moon[0], y - moon[1])
            if d < 9.5:
                c = '5' if d < 8.5 else '4'
                v = speck(x // 2, y // 2, 12)
                if v > 0.72 and d < 7:
                    c = '4'
                if x - moon[0] > 4 and d > 6 and bayer(x, y) < 0.5:
                    c = '4'
                put(sky_g, x, y, 'W' if c == '5' and x - moon[0] < -3 and y < moon[1] else c)
    stars = star_frames(SW, hz - 6, 41, 150)
    for _, g in stars:                                                # none on the moon or its halo
        for y in range(len(g)):
            for x in range(SW):
                if math.hypot(x - moon[0], y - moon[1]) < 24:
                    g[y][x] = '.'
    cloud = scenery.cloud_bank(SW, 16, 47, top='3', mid='l', under='b', cover=0.6, scale=44)
    sea = scenery.sea_dashes(SW, SH - hz, 9, 'b', 'B', 'l', glint=(moon[0], 2, 30), glint_keys='54', far='l')
    cx, base = 250, 112
    land = grid(SW, SH)
    items = [(250, 98, 66, 152), (188, 122, 40, 154), (310, 114, 44, 154), (350, 134, 24, 152), (150, 138, 20, 152)]
    rock, owner = scenery.rocks_textured(SW, SH, items, 91, light=(-0.6, -0.8), ramp='Km123',
                                         water_y=lambda x: 150, sun_keys='54', rim='43', cool=MOON_COOL)
    for y in range(SH):
        for x in range(SW):
            if rock[y][x] != '.':
                land[y][x] = rock[y][x]
    lantern, (wx, wy, ww, wh) = tower_night(land, cx, 10, base)
    front = [(cx - 15, base - 7, 13, base + 12), (cx + 13, base - 5, 15, base + 12), (cx - 1, base - 2, 9, base + 12)]
    fr, _ = scenery.rocks_textured(SW, SH, front, 93, light=(-0.6, -0.8), ramp='Km123', rim='43', cool=MOON_COOL,
                                   cracks=2)
    for y in range(SH):                                               # the rock rises round the tower's foot
        for x in range(SW):
            if fr[y][x] != '.':
                land[y][x] = fr[y][x]
    for y in range(base - 8, base + 6):                               # its shade on the rock, to the right
        for x in range(cx + 10, cx + 34):
            if land[y][x] in '123' and bayer(x, y) < 0.55 - (x - cx - 10) / 50:
                land[y][x] = {'3': '2', '2': '1', '1': 'm'}[land[y][x]]
    glow = []                                                         # the warm window, breathing
    for f in range(3):
        g = grid(SW, SH)
        for y in range(wy - 7, wy + wh + 7):
            for x in range(wx - 8, wx + ww + 8):
                d = math.hypot(x - (wx + ww / 2), (y - (wy + wh / 2)) * 0.9)
                if land[y][x] in '1234mRrpb' and d < 8 + f and speck(x, y, 60 + f) < 0.55 - d / 16:
                    g[y][x] = 'Y' if d < 5 else 'y'
        for y in range(wy, wy + wh):
            for x in range(wx, wx + ww):
                g[y][x] = 'L' if (x, y) != (wx + 2, wy + 3) else 'W'
                if x == wx or y == wy:
                    g[y][x] = 'Y'
        g[wy + 3][wx + 2] = 'W' if f != 1 else 'L'
        for x in range(wx, wx + ww):
            g[wy + wh][x] = 'y'                                       # the sill
        glow.append((f'f{f}', g))
    foam = []
    for f in range(3):
        g = grid(SW, SH)
        for x in range(SW):
            col = [y for y in range(140, SH) if owner[y][x] != -1]
            if not col:
                continue
            fy = col[-1] + 1
            for k in range(3):
                y = fy + k
                if y < SH and speck(x // 2 + f * 3, y, 77) > 0.45 + k * 0.18:
                    g[y][x] = '4' if k == 0 and speck(x, f, 78) > 0.4 else '3'
        foam.append((f'f{f}', g))
    beam, beam_front = beam_turn(lantern[0], lantern[1], SW, SH, (cx - 7, lantern[1] - 6, cx + 8, lantern[1] + 6))
    layers = [dict(sprite='story_birth_sky'),
              dict(sprite='story_birth_stars', frame_ms=700),
              dict(sprite='story_birth_cloud', y=34, repeat_x=True, drift=-2),
              dict(sprite='story_birth_sea', y=hz, frame_ms=650),
              dict(sprite='story_birth_beam', frame_ms=210),
              dict(sprite='story_birth_land'),
              dict(sprite='story_birth_beam_front', frame_ms=210),
              dict(sprite='story_birth_window', frame_ms=500),
              dict(sprite='story_birth_foam', frame_ms=520)]
    sprites = [('story_birth_sky', SW, hz + 2, [('base', sky_g)]),
               ('story_birth_stars', SW, hz - 6, stars),
               ('story_birth_cloud', SW, 16, [('base', cloud)]),
               ('story_birth_sea', SW, SH - hz, sea),
               ('story_birth_beam', SW, SH, beam),
               ('story_birth_land', SW, SH, [('base', land)]),
               ('story_birth_beam_front', SW, SH, beam_front),
               ('story_birth_window', SW, SH, glow),
               ('story_birth_foam', SW, SH, foam)]
    return layers, sprites


COOL = {"2": "m", "1": "b"}       # rock shade turned colder, toward the title's blue-violet


def beach():
    """ST1, the beach: the boy's carefree days. Late afternoon, the sun low over the sea on the
    right; the boy flies a kite on the sand, rocks run out into the water on the left. One light
    for everything (the low sun on the right), shadows long to the left, no outlines."""
    hz = 98
    sun = (296, hz - 5)
    sky_g = scenery.sky(SW, hz + 2, [(16, 'b'), (20, 'B'), (20, 'c'), (16, 'C'), (10, 'q'), (8, 'O'), (10, 'L')])
    fill(sky_g, 0, hz, SW, hz + 2, 'L')
    scenery.sun_glow(sky_g, sun[0], sun[1], 6)
    high = scenery.cloud_bank(SW, 22, 61, top='5', mid='4', under='v', lit='q', cover=0.56, scale=40)
    low = scenery.cloud_bank(SW, 16, 62, top='q', mid='6', under='v', lit='L', cover=0.5, scale=32)
    sea = scenery.sea_dashes(SW, SH - hz, 7, 'a', 'A', 'd', glint=(sun[0], 4, 50), far='d')

    def shore(x):
        return int(132 + 4 * math.sin(x / 46))
    land = grid(SW, SH)
    for x in range(SW):                                               # sand: grain in four tones
        t0 = shore(x)
        for y in range(t0, SH):
            v = speck(x, y, 4)
            c = 'E'
            if v < 0.07:
                c = 'e'
            elif v > 0.955:
                c = 'f' if x > 120 else 'e'
            elif 0.5 < v < 0.52:
                c = 'Z'
            d = y - t0
            if d < 7:                                                 # wet sand, darker by the water
                c = 'X' if bayer(x, y) < 1 - d / 7 else ('Z' if v < 0.3 else c)
            land[y][x] = c
    r = random.Random(17)
    for k in range(90):                                               # wind ripples, short dashes
        y = r.randrange(shore(0) + 10, SH)
        x = r.randrange(SW)
        ln = 3 + (y - 140) // 7 + r.randrange(4)
        for i in range(ln):
            xx = (x + i) % SW
            if land[y][xx] in 'Eef':
                land[y][xx] = 'Z'
            if 0 < i < ln - 1 and land[y - 1][xx] in 'Ee':
                land[y - 1][xx] = 'f'                                 # the ripple's lit side
    for y in range(178, SH):                                          # the near sand in shade
        for x in range(SW):
            if land[y][x] in 'Eef' and bayer(x, y) < (y - 178) / 60:
                land[y][x] = 'Z'
    for x in range(sun[0] - 54, sun[0] + 54):                         # the sun in the wet sand
        for y in range(shore(x), shore(x) + 7):
            if land[y][x] == 'X' and speck(x // 2, y, 14) > 0.8 - (1 - abs(x - sun[0]) / 54) * 0.3:
                land[y][x] = 'L' if speck(x, y, 15) > 0.5 else 'O'
    bx, by = 176, 100                                                 # the boy's sprite, top left
    feet = by + 64
    for i in range(10):                                               # his footprints, from the bottom left
        t = i / 9
        fx_ = int(bx + 22 - 6 - (1 - t) * 150)
        fy_ = int(feet + (1 - t) * 50) + (2 if i % 2 else -1)
        if fy_ >= SH or fx_ < 0:
            continue
        size = 1 + int((1 - t) * 2)
        for dx in range(-size, size + 1):
            for dy in range(0, size):
                if land[fy_ + dy][fx_ + dx] in 'EefZ':
                    land[fy_ + dy][fx_ + dx] = 'X' if dy < size - 1 or dx < 0 else 'Z'
        put(land, fx_ + size + 1, fy_, 'f')                           # the sun catches the far rim

    out_rocks = [(46, 90, 58, 150), (100, 108, 40, 150), (6, 98, 30, 152), (132, 122, 22, 146),
                 (70, 120, 34, 158), (24, 128, 26, 160), (156, 132, 12, 144)]
    near_rocks = [(374, 166, 32, SH), (344, 184, 22, SH), (10, 182, 28, SH), (40, 198, 18, SH)]
    head, _ = scenery.rocks_textured(SW, SH, out_rocks, 71, ramp='Km123', water_y=shore, rim='Oq', cool=COOL)
    for x in range(SW):                                               # their shadows, to the left
        col = [y for y in range(SH) if head[y][x] != '.']
        if col:
            for y in range(col[-1] + 1, col[-1] + 4):
                if y < SH and land[y][x] in 'EefZ' and bayer(x, y) < 0.8 - (y - col[-1]) * 0.2:
                    land[y][x] = 'X'
    for y, row in enumerate(head):
        for x, c in enumerate(row):
            if c != '.':
                land[y][x] = c
    rocks, _ = scenery.rocks_textured(SW, SH, near_rocks, 81, ramp='Km123', rim='Oq', cool=COOL)

    foam = []
    for f in range(4):                                                # the shore: a sheet of water, lace of foam
        fg = grid(SW, SH)
        reach = (0, 2, 4, 2)[f]
        back = (0, 1, 2, 1)[(f + 1) % 4]
        for x in range(SW):
            sy = shore(x)
            if head[sy][x] != '.':
                continue
            for y in range(sy - 2, sy + reach):                       # water sliding up the sand
                if bayer(x, y) < 0.55 - (y - sy) * 0.08 and head[y][x] == '.':
                    put(fg, x, y, 'd' if (x + y) % 3 else 'D')
            lace = (x + f * 3 + int(3 * math.sin(x / 7))) % 13
            if lace < 9 and head[sy + reach][x] == '.':
                put(fg, x, sy + reach, 'W' if lace < 5 else 'D')
            if (x + f * 5) % 9 < 4 and head[sy - 3 - back][x] == '.':
                put(fg, x, sy - 3 - back, 'D')                        # a second line, further out
            if (x * 7 + f) % 17 == 0:
                put(fg, x, sy + reach + 1, 'd')                       # bubbles left behind
        foam.append((f'f{f}', fg))
    shadow = grid(SW, SH)                                             # the boy's shadow, long, to the left
    for y in range(feet - 2, feet + 2):
        for x in range(bx - 34, bx + 22):
            if bayer(x, y) < 0.6 - abs(y - feet) * 0.15 and land[y][x] in 'EefZ':
                put(shadow, x, y, 'X' if land[y][x] == 'Z' else 'Z')
    boy = []
    for f in range(4):                                                # in step with the kite: the string tugs, the arm follows
        b = grid(SW, SH)
        for y, row in enumerate(boy_back(f % 2, tug=TUG[f])):
            for x, c in enumerate(row):
                if c != '.':
                    put(b, bx + x, by + y, c)
        boy.append((f'f{f}', b))
    kite = []
    for f in range(4):
        hand = (bx + 22 + 16 + TUG[f][0], by + 14 - 9 + TUG[f][1])
        k = grid(SW, SH)
        ox, oy = [(0, 0), (2, -2), (4, 0), (2, 2)][f]
        kx, ky = 256 + ox, 30 + oy
        film.poly(k, [(kx, ky - 11), (kx + 8, ky - 1), (kx, ky + 11), (kx - 8, ky - 1)],
                  lambda x, y: ('r' if y < ky - 1 else 'R') if x < kx else ('o' if y < ky - 1 else 'O'))
        for x in range(kx - 8, kx + 9):                               # the edge toward the sun burns gold
            for y in range(ky - 12, ky + 12):
                if k[y][x] != '.' and (x + 1 > kx + 8 or k[y][x + 1] == '.') and x >= kx:
                    k[y][x] = 'L'
                elif k[y][x] != '.' and (k[y][x - 1] == '.') and x < kx:
                    k[y][x] = 'r'
        line(k, kx, ky - 10, kx, ky + 10, 'U'); line(k, kx - 7, ky - 1, kx + 7, ky - 1, 'U')
        for i in range(26):                                           # the tail and its bows
            tx = kx - int(i * 0.8) + int(2 * math.sin(i / 3 + f * 1.6))
            ty = ky + 12 + i
            put(k, tx, ty, '4')
            if i % 6 == 4:
                put(k, tx - 1, ty, 'R'); put(k, tx + 1, ty, 'O')
        for i in range(81):                                           # the string, sagging a little
            t = i / 80
            x = hand[0] + (kx - hand[0]) * t
            y = hand[1] + (ky + 11 - hand[1]) * t + 7 * math.sin(math.pi * t)
            put(k, int(x), int(y), '5' if i % 3 else 'q')
        kite.append((f'f{f}', k))
    layers = [dict(sprite='story_beach_sky'),
              dict(sprite='story_beach_high', y=16, repeat_x=True, drift=-1),
              dict(sprite='story_beach_low', y=72, repeat_x=True, drift=-3),
              dict(sprite='story_beach_sea', y=hz, frame_ms=600),
              dict(sprite='story_beach_land'),
              dict(sprite='story_beach_foam', frame_ms=420),
              dict(sprite='story_gulls', y=40, repeat_x=True, drift=7, frame_ms=220),
              dict(sprite='story_beach_shadow'),
              dict(sprite='story_beach_kite', frame_ms=260),
              dict(sprite='story_beach_boy', frame_ms=260),
              dict(sprite='story_beach_rocks')]
    sprites = [('story_beach_sky', SW, hz + 2, [('base', sky_g)]),
               ('story_beach_high', SW, 22, [('base', high)]),
               ('story_beach_low', SW, 16, [('base', low)]),
               ('story_beach_sea', SW, SH - hz, sea),
               ('story_beach_land', SW, SH, [('base', land)]),
               ('story_beach_foam', SW, SH, foam),
               ('story_gulls', SW, 40, gull_frames()),
               ('story_beach_shadow', SW, SH, [('base', shadow)]),
               ('story_beach_kite', SW, SH, kite),
               ('story_beach_boy', SW, SH, boy),
               ('story_beach_rocks', SW, SH, [('base', rocks)])]
    return layers, sprites


FRAMES = [
    ('st1_birth', birth),
    ('st1_growing', growing),
    ('st1_beach', beach),
    ('st1_warning', warning),
]


def periodic(frames, w):
    """The narrowest width that repeats every frame exactly (for layers that tile)."""
    for p in (4, 8, 16, 32, 64, 128):
        if w % p == 0 and all(r[x] == r[x % p] for _, g in frames for r in g for x in range(w)):
            return p
    return w


def bbox(frames):
    xs, ys = [], []
    for _, g in frames:
        for y, r in enumerate(g):
            for x, c in enumerate(r):
                if c != '.':
                    xs.append(x); ys.append(y)
    return (min(xs), min(ys), max(xs) + 1, max(ys) + 1) if xs else (0, 0, 1, 1)


def build():
    """story.toml text and the sprite file text. Sprites are cut to what they draw, layers that
    tile are cut to their period, and identical sprites are written once."""
    toml = [HEADER]
    texts = []
    done = {}                                                         # content -> sprite name
    for fid, fn in FRAMES:
        layers, sprites = fn()
        book = {name: (w, h, frames) for name, w, h, frames in sprites}
        toml.append(f'\n[[frame]]\nid = "{fid}"\n')
        for l in layers:
            w, h, frames = book[l['sprite']]
            l = dict(l)
            if l.get('repeat_x'):
                p = periodic(frames, w)
                frames = [(n, [r[:p] for r in g]) for n, g in frames]
                w = p
                if any(c == '.' for _, g in frames for r in g for c in r):
                    _, y0, _, y1 = bbox(frames)
                    frames = [(n, g[y0:y1]) for n, g in frames]
                    l['y'] = l.get('y', 0) + y0
                    h = y1 - y0
            elif any(c == '.' for _, g in frames for r in g for c in r):
                x0, y0, x1, y1 = bbox(frames)
                frames = [(n, [r[x0:x1] for r in g[y0:y1]]) for n, g in frames]
                l['x'] = l.get('x', 0) + x0
                l['y'] = l.get('y', 0) + y0
                w, h = x1 - x0, y1 - y0
            key = repr(frames)
            if key in done:
                l['sprite'] = done[key]
            else:
                name = l['sprite']
                while name in done.values():
                    name += '_b'
                done[key] = name
                l['sprite'] = name
                texts.append(sprite_text(name, w, h, frames))
            toml.append('\n[[frame.layer]]\n')
            for k in ('sprite', 'x', 'y', 'repeat_x', 'drift', 'frames', 'frame_ms', 'pause_ms'):
                if k in l and not (k in ('x', 'y') and l[k] == 0):
                    v = l[k]
                    v = 'true' if v is True else f'"{v}"' if isinstance(v, str) else \
                        '[' + ', '.join(f'"{s}"' for s in v) + ']' if isinstance(v, list) else v
                    toml.append(f'{k} = {v}\n')
    sprite_file = ('# Generated by tools/art/story.py: the story frames, stage 384x216. Change the\n'
                   '# generator, then run art.py write.\n\n' + '\n'.join(texts))
    return ''.join(toml), sprite_file


HEADER = '''# The story's frames: still scenes that move a little, shown between the parts of the game
# that are played, with the narration under them. Generated by tools/art/story.py.
#
# The stage is 384x216 pixels, five times smaller than a 1920x1080 screen, and is drawn like
# the title (assets/title.toml): centred, at a whole zoom, cut evenly at the sides on narrower
# screens. Keep what matters inside x 64..319. The narration box covers about y 160..216, so
# the bottom of every scene stays calm.
#
# [[frame]]         one scene.
#   id              its name, used by the story.
#   [[frame.layer]] drawn in file order, back to front, with the fields of the title's layers:
#     sprite, x, y, repeat_x, drift, frames, frame_ms, pause_ms (see assets/title.toml).
#     parallax has no effect here, since a frame has no intro.
#
# Sprites are in assets/sprites/ui/story.sprite. People are the game's own and are drawn in
# their usual colours.
'''


def sprites():
    toml, sprite_file = build()
    return [(TOML, toml), (OUT, sprite_file)]


def compose_frame(fid, t=0, width=SW):
    """The frame drawn `t` ms in, on a canvas `width` wide, as the game draws it (for previews)."""
    fn = dict(FRAMES)[fid]
    layers, sprites = fn()
    book = {name: dict(frames) for name, w, h, frames in sprites}
    first = next(iter(book[layers[0]['sprite']].values()))
    cv = grid(width, SH, first[0][0])
    sx = (width - SW) // 2
    for l in layers:
        frames = book[l['sprite']]
        names = l.get('frames') or list(frames)
        ms, pause = l.get('frame_ms', 0), l.get('pause_ms', 0)
        name = names[0]
        if ms and len(names) > 1:
            pos = t % (pause + ms * len(names))
            if pos >= pause:
                name = names[min(len(names) - 1, (pos - pause) // ms)]
        g = frames[name]
        w = len(g[0])
        if l.get('repeat_x'):
            moved = math.floor(l.get('drift', 0) * t / 1000)
            xs = range((sx + l.get('x', 0) + moved) % w - w, width, w)
        else:
            xs = [sx + l.get('x', 0)]
        for x0 in xs:
            for y, r in enumerate(g):
                for x, c in enumerate(r):
                    if c != '.':
                        put(cv, x0 + x, l.get('y', 0) + y, c)
    return cv


if __name__ == '__main__':
    import sys
    import common
    out = sys.argv[1]
    ids = sys.argv[2:] or [f for f, _ in FRAMES]
    pal = common.load_palette()
    for fid in ids:
        common.write_png(f'{out}/{fid}.png', compose_frame(fid, 0, 448), pal, 3)
        print(f'{out}/{fid}.png')
