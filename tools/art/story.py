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


# ---- figures ---------------------------------------------------------------------------------
# The people of the story frames. A figure is a stack of parts, back to front. Each part has a
# surface with real relief: a limb is a chain of spheres along a curve, a body or a garment is an
# outline that swells from its edge inward, and folds are ridges and hollows pressed into it. The
# scene's light falls on that relief, so one cloth shows three or four tones that turn with the
# body, and an edge burns only where it faces the light.


def curve(pts, closed=False, steps=6):
    """A smooth curve through `pts` (tuples of any length: extra values, such as a radius, are
    smoothed too). A point given twice in a row makes a corner."""
    n = len(pts)
    out = []
    for i in range(n if closed else n - 1):
        if closed:
            p = [pts[(i + k) % n] for k in (-1, 0, 1, 2)]
        else:
            p = [pts[min(n - 1, max(0, i + k))] for k in (-1, 0, 1, 2)]
        if p[1] == p[2]:
            continue
        for s in range(steps):
            t = s / steps
            out.append(tuple(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t
                                    + (3 * b - a - 3 * c + d) * t ** 3) for a, b, c, d in zip(*p)))
    if not closed:
        out.append(tuple(pts[-1]))
    return out


def near(pts, x, y):
    """The distance from (x, y) to a run of points, and how far along it (0..1) that is."""
    best, at = 1e9, 0.0
    for i in range(len(pts) - 1):
        ax, ay, bx, by = pts[i][0], pts[i][1], pts[i + 1][0], pts[i + 1][1]
        vx, vy = bx - ax, by - ay
        t = max(0.0, min(1.0, ((x - ax) * vx + (y - ay) * vy) / (vx * vx + vy * vy or 1)))
        d = math.hypot(x - ax - vx * t, y - ay - vy * t)
        if d < best:
            best, at = d, (i + t) / (len(pts) - 1)
    return best, at


def limb(pts):
    """The relief of a limb: `pts` are (x, y, radius) from its root to its end."""
    c = curve(pts, steps=5)
    c = [(x, y, max(0.4, r)) for x, y, r in c]
    out = {}
    for (ax, ay, ar), (bx, by, br) in zip(c, c[1:]):
        big, vx, vy = max(ar, br), bx - ax, by - ay
        for y in range(int(min(ay, by) - big), int(max(ay, by) + big) + 2):
            for x in range(int(min(ax, bx) - big), int(max(ax, bx) + big) + 2):
                t = max(0.0, min(1.0, ((x - ax) * vx + (y - ay) * vy) / (vx * vx + vy * vy or 1)))
                r = ar + (br - ar) * t
                d2 = (x - ax - vx * t) ** 2 + (y - ay - vy * t) ** 2
                if d2 <= r * r:
                    out[x, y] = max(out.get((x, y), 0), math.sqrt(r * r - d2))
    return out


def shape(pts, swell=8, flat=1.0):
    """The relief of an outline: it rises from the edge over `swell` pixels, times `flat`."""
    c = curve(pts, closed=True, steps=5)
    edge = c + c[:1]
    out = {}
    def row(y):
        def spans(x0, x1):
            for x in range(x0, x1):
                d = min(1.0, near(edge, x, y)[0] / swell)
                out[x, y] = math.sqrt(1 - (1 - d) ** 2) * swell * flat
        return spans
    for y in range(int(min(p[1] for p in c)), int(max(p[1] for p in c)) + 1):
        xs = sorted(ax + (y - ay) * (bx - ax) / (by - ay) for (ax, ay), (bx, by) in zip(edge, edge[1:])
                    if (ay <= y < by) or (by <= y < ay))
        for a, b in zip(xs[::2], xs[1::2]):
            row(y)(round(a), round(b))
    return out


# The hero's body, joint to joint, in pixels: the child of six or seven (five heads) and
# the hero grown (six and a half). A frame that needs another size scales the whole set, so the
# proportions never change; the joints come from `joint`, so a limb never stretches.
HERO_CHILD = dict(head=18.5, neck=2.5, torso=25.5, arm=14, fore=13, hand=5, thigh=19.2, shin=18.4)
HERO_GROWN = dict(head=12, neck=4, torso=21, arm=13.5, fore=12.5, hand=6, thigh=19.3, shin=19.3)


def joint(a, b, first, second, side):
    """The elbow or knee between `a` and `b` for two bones of fixed length; `side` (1 or -1) is
    the way it bends."""
    (ax, ay), (bx, by) = a, b
    d = math.hypot(bx - ax, by - ay)
    if not abs(first - second) < d <= first + second:
        raise ValueError(f'a limb of {first} + {second} cannot span {d:.1f}')
    along = (first * first - second * second + d * d) / (2 * d)
    off = math.sqrt(max(0, first * first - along * along)) * side
    ux, uy = (bx - ax) / d, (by - ay) / d
    return ax + ux * along - uy * off, ay + uy * along + ux * off


def jointed(a, j, b, radii):
    """The relief of an arm or a leg from `a` over the joint `j` to `b`: `radii` at the root, the
    middle of the first bone, the joint, the middle of the second and the end."""
    ra, rm, rj, rn, rb = radii
    mid = lambda p, q, t, r: (p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, r)
    out = limb([(*a, ra), mid(a, j, 0.45, rm), (*j, rj)])
    for k, v in limb([(*j, rj), mid(j, b, 0.35, rn), (*b, rb)]).items():
        out[k] = max(v, out.get(k, 0))
    return out


class Figure:
    """Parts painted back to front under one light. `light(x, y)` gives the direction to the light
    (x, y, z, the last toward us) and its strength there; `fill` is the soft light of the place."""

    def __init__(self, light, fill=(-0.4, -0.7, 0.6), ambient=0.2, soft=0.25):
        self.light, self.ambient, self.soft = light, ambient, soft
        n = math.hypot(*fill)
        self.fill = tuple(v / n for v in fill)
        self.px = {}                                                  # (x, y) -> [tone, ramp, normal]

    def part(self, relief, ramp, folds=(), cast=2, bias=0.0, line=0.0):
        """Paint `relief` with `ramp`, dark to light. Each fold is (points, width, height): a ridge,
        or a hollow when the height is negative, thinner toward its ends. `cast` is how far its
        shadow falls on the parts already there; `line` darkens them all round it, so a limb stays
        apart from a body of the same cloth."""
        h = dict(relief)
        for pts, width, high in folds:
            c = curve(pts, steps=5)
            x0, x1 = min(p[0] for p in c) - width * 2, max(p[0] for p in c) + width * 2
            y0, y1 = min(p[1] for p in c) - width * 2, max(p[1] for p in c) + width * 2
            for (x, y) in relief:
                if x0 <= x <= x1 and y0 <= y <= y1:
                    d, t = near(c, x, y)
                    w = width * (0.45 + 0.55 * math.sin(math.pi * min(1, t * 0.8 + 0.15)))
                    if d < 2.2 * w:
                        h[x, y] += high * math.exp(-(d / w) ** 2)
        shadow = set()
        lit = {}
        for (x, y) in relief:
            here = h[x, y]
            gx = (h.get((x + 1, y), min(0, here - 1.5)) - h.get((x - 1, y), min(0, here - 1.5))) / 2
            gy = (h.get((x, y + 1), min(0, here - 1.5)) - h.get((x, y - 1), min(0, here - 1.5))) / 2
            m = math.sqrt(gx * gx + gy * gy + 1)
            nx, ny, nz = -gx / m, -gy / m, 1 / m
            (lx, ly, lz), power = self.light(x, y)
            v = self.ambient + bias + self.soft * max(0, nx * self.fill[0] + ny * self.fill[1] + nz * self.fill[2]) \
                + power * max(0, nx * lx + ny * ly + nz * lz)
            lit[x, y] = [v, ramp, (nx, ny, nz)]
            q = math.hypot(lx, ly) or 1
            for k in range(1, cast + 1):
                s = (round(x - lx / q * k), round(y - ly / q * k))
                if s not in relief and s in self.px:
                    shadow.add(s)
        for s in shadow:
            self.px[s][0] -= 0.3
        if line:
            for (x, y) in {(x + dx, y + dy) for x, y in relief for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))}:
                if (x, y) not in relief and (x, y) in self.px:
                    self.px[x, y][0] = min(self.px[x, y][0], 0.62) - line
        self.px.update(lit)

    def dab(self, x, y, key):
        """One pixel by hand: an eye, a lip, a nail."""
        self.px[x, y] = [1.0, [key], (0, 0, 1)]

    def draw(self, g, back=None):
        """Put the figure on `g`. `back(x, y, normal, key)` may change an edge that light from
        behind catches."""
        for (x, y), (v, ramp, n) in self.px.items():
            i = int((v + (bayer(x, y) - 0.5) * 0.07) * len(ramp))
            c = ramp[max(0, min(len(ramp) - 1, i))]
            if back and any((x + dx, y + dy) not in self.px for dx, dy in ((1, 0), (-1, 0), (0, -1))):
                c = back(x, y, n, c)
            put(g, x, y, c)


# Cloth, hair and skin, dark to light; the last tone is the one the light burns.
GRAN_SHAWL = 'KpppPPPv6'
GRAN_DRESS = 'KKKuuuUUq'
GRAN_HAIR = '122334W'
GRAN_SKIN = 'ukkkssSSf'
HERO_TOP = 'mbbbBBBcq'
HERO_TOP_CANDLE = 'mbbbBBBBcq'
HERO_SKIN_DAWN = 'ukkksssSS'
HERO_LEGS = 'KmmbbQQQVq'
HERO_LEGS_DAWN = 'KmbQQVVq'
HERO_HAIR = 'KuuuUUnnq'
HERO_SKIN = 'ukkkssSSf'
HERO_BOOT = 'KKKuuUUnq'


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


def about(x, y, k=1.0, tip=0.0, face=1):
    """Maps points drawn round (0, 0) to a spot: scaled by `k`, turned by `tip` (clockwise), and
    mirrored when `face` is -1."""
    c, s = math.cos(tip) * k, math.sin(tip) * k
    return lambda dx, dy: (x + dx * face * c - dy * s, y + dx * face * s + dy * c)


def draw_arm(p, a, wrist, m, k, bend, cloth, skin, r=(5, 4.4, 3.7, 3.5, 2.6), reach=(0, 1), bias=0.0, line=0.0, bare=False,
             open_=True, over=False):
    """An arm from the shoulder `a` to `wrist`, the elbow bent toward `bend`, for a body `m` at the
    scale `k`: a sleeve to the wrist, or a short one with `bare`; then the hand, turned to `reach`,
    open or closed on something, over or under the cuff."""
    e = joint(a, wrist, m['arm'] * k, m['fore'] * k, bend)
    n = math.hypot(*reach)
    ux, uy = reach[0] / n * k, reach[1] / n * k
    wx, wy = wrist
    at = lambda f, s: (wx + ux * f - uy * s, wy + uy * f + ux * s)
    r = [v * k for v in r]
    def hand():
        p.part(limb([(*at(-0.6, 0), 2 * k), (*at(2.2, 0), 2.5 * k), (*at(3.6, 0), 2 * k)]), skin, bias=bias, line=line)
        for i in range(3):
            tip = (5.8 - abs(i - 0.7) * 0.7, (i - 1) * 1.7) if open_ else (4.2, (i - 1) * 1.5)
            p.part(limb([(*at(3, (i - 1) * 1.4), 1 * k), (*at(*tip), 0.8 * k)]), skin, cast=1, bias=bias)
        p.part(limb([(*at(1, -1.8), 1 * k), (*at(3.4, -3 if open_ else -2), 0.8 * k)]), skin, cast=1, bias=bias)
    if not over:
        hand()
    ex, ey = e
    nx, ny = (wx - ex) / (m['fore'] * k), (wy - ey) / (m['fore'] * k)      # along the forearm
    cuff = [((wx - nx * 1.6 * k - ny * r[4] * 1.3, wy - ny * 1.6 * k + nx * r[4] * 1.3),
             (wx - nx * 1.6 * k + ny * r[4] * 1.3, wy - ny * 1.6 * k - nx * r[4] * 1.3), )]
    if bare:
        p.part(jointed(a, e, wrist, [v * 0.72 for v in r]), skin, bias=bias, line=line)
        mid = (a[0] + (ex - a[0]) * 0.62, a[1] + (ey - a[1]) * 0.62)
        p.part(limb([(*a, r[0]), (*mid, r[1] * 1.12)]), cloth, bias=bias, line=line)
    else:
        ax, ay = (ex - a[0]) / (m['arm'] * k), (ey - a[1]) / (m['arm'] * k)
        ix, iy = nx - ax, ny - ay                                     # toward the inside of the elbow
        q = math.hypot(ix, iy) or 1
        ix, iy = ix / q * r[2], iy / q * r[2]
        p.part(jointed(a, e, (wx - nx * 0.8 * k, wy - ny * 0.8 * k), r), cloth,
               [([(ex + ix, ey + iy), (ex - ax * 2 * k - ix * 0.3, ey - ay * 2 * k - iy * 0.3)], 1 * k, -1.8 * k),
                ([(ex + ix, ey + iy), (ex + nx * 2.6 * k - ix * 0.2, ey + ny * 2.6 * k - iy * 0.2)], 0.9 * k, -1.5 * k),
                (list(cuff[0]), 0.7 * k, -1.2 * k)], bias=bias, line=line)
    if over:
        hand()
    return e


def draw_leg(p, a, ankle, m, k, bend, cloth, r=(7.2, 6.4, 5, 4.7, 3.4), bias=0.0, line=0.0):
    """A trouser leg from the hip `a` to `ankle`, the knee bent toward `bend`."""
    j = joint(a, ankle, m['thigh'] * k, m['shin'] * k, bend)
    r = [v * k for v in r]
    jx, jy = j
    x, y = ankle
    p.part(jointed(a, j, ankle, r), cloth,
           [([(jx - r[2], jy - 1.5 * k), (jx, jy + 0.6 * k), (jx + r[2], jy - 1.5 * k)], 1 * k, -1.6 * k),
            ([(jx - r[2] * 0.7, jy + 3 * k), (jx + r[2] * 0.6, jy + 3.4 * k)], 0.9 * k, -1.2 * k),
            ([(x - r[4], y - 3.4 * k), (x, y - 2 * k), (x + r[4], y - 3 * k)], 0.9 * k, -1.4 * k),
            ([(a[0] - 1.6 * k, a[1] + 6 * k), (jx - 1.4 * k, jy - 4 * k)], 1.3 * k, 1.2 * k)], bias=bias, line=line)
    return j


def boot_behind(p, x, y, k, out=0.0, ramp=None, bias=0.0):
    """A boot seen from behind, its sole on row `y`, the toe turned `out` pixels to a side."""
    p.part(shape([(x - 3.4 * k, y - 7.6 * k), (x + 3.4 * k, y - 7.6 * k), (x + 3.8 * k + max(0, out), y - 2.6 * k), (x + 4 * k + max(0, out), y),
                  (x + 4 * k + max(0, out), y), (x - 4 * k + min(0, out), y), (x - 4 * k + min(0, out), y), (x - 3.8 * k + min(0, out), y - 2.6 * k)], 3 * k),
           ramp or HERO_BOOT, [([(x - 4.4 * k, y - 1.8 * k), (x + 4.4 * k, y - 1.8 * k)], 0.7, -1.2)], bias=bias)


def head_behind(p, x, y, k, skin, hair, turn=0, tip=0.0, wind=0.0, curls=False):
    """A head from behind: the hair in locks from the crown, the nape; with `turn` -1 or 1 it looks a
    little to that side, and a cheek and an ear are seen. `wind` pushes the ends of the hair."""
    at = about(x, y, k, tip)
    s = turn or 1
    if turn:
        p.part(shape([at(s * 2, -5), at(s * 7.6, -3.4), at(s * 8.6, -0.6), at(s * 10, 1.8), at(s * 8.8, 3), at(s * 9, 5), at(s * 7.4, 7.8), at(s * 3.6, 8.6), at(0, 7)], 5 * k), skin)
    else:
        for d in (-1, 1):
            p.part(limb([(*at(d * 8.4, 0), 1.6 * k), (*at(d * 8, 2.6), 1.2 * k)]), skin)
    w = wind
    if curls:
        pts = [(9 * math.cos(a) * (1 + 0.09 * math.sin(a * 7)), 9.6 * math.sin(a) * (1 + 0.09 * math.sin(a * 7 + 1)) - 0.6) for a in [i * math.pi / 14 for i in range(28)]]
        if turn:
            pts = [(px if px * s < 5.4 else s * 5.4, py) for px, py in pts]
        r = random.Random(7)
        locks = []
        for _ in range(16):
            cx, cy = r.uniform(-7, 7), r.uniform(-7, 7)
            locks.append(([at(cx - 1.6, cy), at(cx, cy - 1.4), at(cx + 1.6, cy), at(cx, cy + 1.2)], 0.8 * k, -1.5 * k))
    else:
        pts = [(-8.6, -1), (-8.4, -5.6), (-5.6 + w, -8), (-4 + w, -10.4), (-1, -9.2), (2 + w, -10.8), (4.4, -8.8), (7.4 + w, -7.6), (7.8, -4.2),
               (9.2 + w, -1.4), (8, 2.6), (7 + w * 0.6, 6), (4.6, 6), (3.4 + w * 0.6, 8.8), (1, 7), (-1.4 + w * 0.6, 9), (-3.2, 6.6), (-6 + w * 0.6, 6.8), (-8, 2.6)]
        if turn:                                                      # the hair stops at the temple and behind the ear
            pts = [(px if px * s < 4.6 or py < -4 else s * (5.4 if py < 0 else 3.4), py) for px, py in pts]
        locks = [([at(0.6, -5.4), at(d * 0.6, -1), at(d + w * 0.4, 6)], 0.9 * k, -1.6 * k) for d in (-6.4, -3.6, -1, 1.8, 4.4)]
        locks += [([at(0.6, -5.4), at(-5, -5), at(-8, -1)], 0.8 * k, -1.3 * k), ([at(0.6, -5.4), at(5, -5.4), at(7.6, -2)], 0.8 * k, -1.3 * k)]
    p.part(shape([at(px, py) for px, py in pts], 6 * k), hair, locks)
    if turn:
        p.part(limb([(*at(s * 4.4, 0.6), 1.6 * k), (*at(s * 4.2, 3.2), 1.2 * k)]), skin, cast=1)


def head_aside(p, x, y, k, skin, hair, face=1, tip=0.0, wind=0.0, eye='open'):
    """The hero grown, in profile: `face` 1 looks right; `wind` lifts the hair behind."""
    at = about(x, y, k, tip, face)
    p.part(shape([at(1, -5.6), at(5, -4.4), at(6.6, -2), at(6, -0.4), at(8.2, 1.8), at(6.4, 2.8), at(6.6, 4), at(5.2, 6.2), at(2.4, 6.8), at(-1.4, 4.4), at(-3, 1), at(-2, -4)], 5 * k), skin)
    w = wind
    p.part(shape([at(6.4, -3.6), at(7.6, -5.4), at(5.6, -5.8), at(5.4 - w * 0.3, -8), at(2, -7.2), at(-0.4 - w * 0.6, -9.2), at(-2.4, -6.8), at(-5.6 - w, -7.4), at(-5.6, -4.4), at(-7.6 - w * 1.2, -3),
                  at(-6, 0), at(-6.6 - w, 2.4), at(-4, 2.4), at(-3.4 - w * 0.4, 4.6), at(-1.6, 2.6), at(-1.2, 0.6), at(0.6, -0.4), at(1.4, -2.4), at(3.4, -4)], 4.5 * k), hair,
           [([at(-1, -5), at(-4, -2), at(-5 - w * 0.5, 2)], 0.8 * k, -1.4 * k), ([at(0, -5), at(-1, -2), at(-2, 1)], 0.8 * k, -1.4 * k),
            ([at(1, -6), at(4, -5.2), at(6, -4)], 0.8 * k, -1.3 * k), ([at(-1, -7), at(-4, -5.4), at(-6 - w, -4)], 0.8 * k, -1.2 * k)])
    p.part(limb([(*at(-0.6, 0.8), 1.2 * k), (*at(-0.4, 2.6), 0.9 * k)]), skin, cast=1)
    dark = {'open': 'K', 'shut': 'u'}[eye]
    spots = [(4, 0, dark), (4.8, 0, dark), (3.6, -1.6, 'U'), (4.6, -1.8, 'U'), (5.6, 4, 'k')]
    if eye == 'shut':
        spots = [(3.4, 0.6, dark), (4.2, 0.9, dark), (5, 0.6, dark), (3.6, -1.6, 'U'), (4.6, -1.8, 'U'), (5.6, 4, 'k')]
    for dx, dy, c in spots:
        X, Y = at(dx, dy)
        p.dab(round(X), round(Y), c)


def warm_edge(light, key='q', at=0.35):
    """For Figure.draw: the outline burns with `key` where it faces the light, and nowhere else."""
    def back(x, y, n, c):
        (lx, ly, _), _ = light(x, y)
        q = math.hypot(lx, ly) or 1
        return key if (n[0] * lx + n[1] * ly) / q > at else c
    return back


FATHER_COAT = 'KKuuUUzq'
JETTY_COAT = 'KKuuuuUU'
JETTY_HAIR = 'KKKKKuuu'
JETTY_SKIN = 'uuukkks'
JETTY_TOP = 'mmbbbbBB'
JETTY_CHILD_HAIR = 'KuuuuUU'


def fishing(light):
    """Father and boy on the jetty's end, both from behind: the father, a little turned to the boy,
    has laid a hand on his shoulder and holds his rod in the other; the boy sits up straight with
    his own. Returns the figure and the two hands on the rods."""
    p = Figure(light, fill=(0, -0.7, 0.7), ambient=0.16, soft=0.4)
    seat = 153
    big, k = HERO_GROWN, 1.36
    m, c = HERO_CHILD, 0.9
    # the boy
    p.part(shape([(217, 127), (225, 127), (230.4, 129.6), (232, 135), (231, 144), (232, seat), (232, seat), (211, seat), (211, seat), (211.6, 144), (210, 135), (211.8, 129.6)], 8, 0.7), JETTY_TOP,
           [([(221, 130), (220.6, 141)], 1.4, -0.7), ([(213, 146), (219, 149.4), (228, 148)], 1.3, -1)])
    p.part(limb([(221, 128, 3.7), (221, 123, 3.5)]), JETTY_SKIN)
    p.part(limb([(217, 127.6, 1.1), (221, 129, 1.3), (225, 127.6, 1.1)]), JETTY_TOP, bias=0.08)
    draw_arm(p, (213.4, 132), (208.6, 151), m, c * 0.92, 1, JETTY_TOP, JETTY_SKIN, r=(4, 3.7, 3.2, 3, 2.3), reach=(-0.2, 1), line=0.12)
    draw_arm(p, (228.8, 132), (240, 131), m, c, 1, JETTY_TOP, JETTY_SKIN, r=(4, 3.7, 3.2, 3, 2.3), reach=(0.3, -1), open_=False, line=0.12)
    head_behind(p, 221, 115.4, 0.94, JETTY_SKIN, JETTY_CHILD_HAIR, tip=-0.08)
    # the father
    p.part(shape([(172, 111), (184, 111), (191, 114.6), (195, 121), (194, 132), (193, 142), (195, 150), (194, seat), (194, seat), (162, seat), (162, seat), (161, 150), (163, 142), (161, 132),
                  (160.6, 121), (165, 114.6)], 11, 0.6), JETTY_COAT,
           [([(178, 116), (177.4, 138)], 1.8, -0.9), ([(164, 143), (173, 147), (184, 147), (192, 143)], 1.6, -1.4), ([(190, 124), (186, 134)], 1.6, -0.8)])
    p.part(limb([(179, 112, 5.2), (179.6, 106, 4.8)]), JETTY_SKIN)
    p.part(shape([(171, 111.6), (175, 108.4), (180, 109.6), (185, 108.4), (189, 111.6), (185, 114.6), (179, 115.6), (174, 114.6)], 4), JETTY_COAT, bias=0.08)        # the collar
    draw_arm(p, (165.4, 119.4), (148, 126), big, k, -1, JETTY_COAT, JETTY_SKIN, r=(5, 4.6, 3.9, 3.5, 2.5), reach=(-0.35, -1), open_=False, line=0.14)
    draw_arm(p, (190.6, 119.4), (209, 131.4), big, k * 0.8, 1, JETTY_COAT, JETTY_SKIN, r=(6.2, 5.6, 4.6, 4.1, 3), reach=(1, -0.12), line=0.2, over=True)     # on the boy's shoulder
    head_behind(p, 181, 98.4, 0.98, JETTY_SKIN, JETTY_HAIR, turn=1, tip=0.1, curls=True)
    return p, (147, 120), (241, 126)


CHILD_SHORTS = 'uUUzzzXX'
BEACH_TOP = 'mbbbBBBB'
BEACH_SKIN = 'ukkkssSS'
BEACH_HAIR = 'KuuuUUnn'


def kite_boy(light, x, sole, hand, f):
    """The boy flying the kite, from behind and a little turned to it: his weight on one straight
    leg, the other set aside, one arm up the string, the other loose along his side, his head
    lifted to follow it. `hand` is the fist on the string, `f` the gust in his shirt and hair."""
    k, m = 0.68, HERO_CHILD
    p = Figure(light, fill=(-0.1, -0.7, 0.7), ambient=0.24, soft=0.34)
    pull = (hand[0] - x - 14) * 0.3
    hx, hy = x, sole - 27.6
    nx, ny = x - 0.6 + pull, hy - m['torso'] * k
    for foot, a, bend in ((x + 6.4, (hx + 3, hy), -1), (x - 2.6, (hx - 2.8, hy), 1)):            # the free leg, then the one he stands on
        b = (foot, sole - 2.6)
        j = joint(a, b, m['thigh'] * k, m['shin'] * k, bend)
        p.part(limb([(foot - 0.6, sole - 2, 1.8), (foot + 1.6, sole - 1.2, 1.6), (foot + 3.6, sole - 0.7, 1.1)]), BEACH_SKIN)
        p.part(jointed(a, j, b, (3.8, 3.4, 2.5, 2.6, 1.6)), BEACH_SKIN, [([(j[0] - 1.6, j[1]), (j[0] + 1.6, j[1])], 0.6, -0.7)])
        mid = (a[0] + (j[0] - a[0]) * 0.84, a[1] + (j[1] - a[1]) * 0.84)
        p.part(limb([(*a, 4.6), (*mid, 4.2)]), CHILD_SHORTS, line=0.14)
    p.part(shape([(hx - 7, hy - 4), (hx + 7, hy - 4), (hx + 7.4, hy + 2), (hx + 4, hy + 4), (hx, hy + 4.6), (hx - 4, hy + 4), (hx - 7.4, hy + 2)], 5, 0.7), CHILD_SHORTS, [([(hx + 0.4, hy), (hx + 0.4, hy + 5)], 0.7, -1)])
    p.part(shape([(nx - 3, ny - 0.4), (nx + 3, ny - 0.4), (nx + 7.2, ny + 1.8), (nx + 7.6, ny + 6), (hx + 7, hy - 7), (hx + 7.4, hy - 1), (hx + 7, hy + 0.6), (hx, hy + 1.4), (hx - 7.4, hy + 0.8),
                  (hx - 8.4 - f, hy - 0.6), (hx - 7.4, hy - 6), (nx - 7.4, ny + 7), (nx - 7, ny + 2)], 6.5, 0.7), BEACH_TOP,
           [([(nx + 0.6, ny + 3), (nx + 0.8, ny + 12)], 1.1, -0.9), ([(nx + 6, ny + 6), (nx + 1, ny + 10)], 1, -0.9), ([(hx + 6, hy - 5), (hx - 1, hy - 2.6), (hx - 7, hy - 3)], 1.1, -1.1)], line=0.12)
    draw_arm(p, (nx - 6.2, ny + 3.8), (nx - 9.4, ny + 20.4), m, k, 1, BEACH_TOP, BEACH_SKIN, r=(4.4, 4.2, 3.6, 3.4, 2.7), reach=(0.1, 1), bare=True, line=0.14)      # loose along his side
    draw_arm(p, (nx + 5.8, ny + 3.4), (hand[0] - 1, hand[1] + 2.8), m, k * 1.02, 1, BEACH_TOP, BEACH_SKIN, r=(4.4, 4.2, 3.6, 3.4, 2.7), reach=(0.3, -1), bare=True, open_=False, line=0.14)
    p.part(limb([(nx, ny + 0.4, 2.8), (nx + 0.6, ny - 3, 2.6)]), BEACH_SKIN)
    p.part(limb([(nx - 3, ny + 0.4, 0.9), (nx, ny + 1.4, 1), (nx + 3.2, ny + 0.4, 0.9)]), BEACH_TOP, bias=0.08)
    head_behind(p, nx + 1.2, ny - 8, 0.74, BEACH_SKIN, BEACH_HAIR, turn=1, tip=-0.16, wind=-0.8 - f)
    return p


PYJAMA = '1l3xxwwW'
QUILT_BLUE = 'KmmbbbBBl'
QUILT_PLUM = 'KmppppPPv'
PILLOW = '1223345'
NIGHT_SKIN = 'ukkkssS'
NIGHT_HAIR = 'KKuuuUn'


def head_asleep(p, x, y, k, tip, skin, hair):
    """A sleeper's face toward us, a cheek on the pillow: drawn upright, then laid over by `tip`."""
    at = about(x, y, k, tip)
    p.part(shape([at(-7.6, -2), at(-8.4, -6), at(-5, -9.6), at(0, -10.8), at(5.4, -9.4), at(8.4, -5), at(8.2, 0), at(5, 2), at(-5, 2)], 6 * k), hair)                       # the hair behind
    p.part(limb([(*at(-7.4, 0.4), 1.5 * k), (*at(-7, 2.8), 1.1 * k)]), skin)                                              # an ear
    p.part(shape([at(-6.8, -5), at(0, -7), at(6.6, -5), at(7, 0), at(6.4, 3.6), at(3.4, 7.2), at(0.6, 8.2), at(-2.4, 7.2), at(-6, 3.6), at(-7, 0)], 7 * k, 0.8), skin, bias=0.06)
    p.part(limb([(*at(0.7, 0.4), 0.7 * k), (*at(0.9, 2.6), 1.1 * k)]), skin, cast=1, bias=0.05)                              # the nose
    p.part(shape([at(-7.6, 0.6), at(-8.8, -4), at(-6.6, -9), at(-1, -11.2), at(5, -10), at(8.6, -5.6), at(8.2, -0.6), at(6.6, -3), at(5.4, -4.6), at(3.8, -2.6), at(2, -5), at(-0.6, -3), at(-2.4, -5.2),
                  at(-4.4, -2.6), at(-5.6, -3.4)], 5 * k), hair,
           [([at(0, -10), at(-3, -7), at(-4.4, -3)], 0.8 * k, -1.2 * k), ([at(0, -10), at(1, -7), at(-0.4, -4)], 0.8 * k, -1.2 * k), ([at(1, -10), at(4, -7), at(4, -3.6)], 0.8 * k, -1.2 * k),
            ([at(-2, -10), at(-6, -7), at(-7.6, -2)], 0.8 * k, -1.2 * k), ([at(3, -9.6), at(7, -6), at(7.6, -2)], 0.8 * k, -1.2 * k)])
    for cx in (-2.9, 3.9):                                            # the eyes shut, the lashes a soft arc
        for i in range(9):
            t = i / 4 - 1
            X, Y = at(cx + t * 1.7, 1 + 0.75 * (1 - t * t))
            p.dab(round(X), round(Y), 'u')
    for i in range(7):                                                # the mouth at rest
        t = i / 3 - 1
        X, Y = at(0.8 + t * 1.5, 5 + 0.35 * (1 - t * t))
        p.dab(round(X), round(Y), 'k')


def asleep(light, b):
    """The hero asleep on his side, toward us: a cheek on the pillow, a hand by his face, the quilt
    up over his shoulder, his knees a little bent under it. `b` is how far his side has risen."""
    p = Figure(light, fill=(0.2, -0.9, 0.5), ambient=0.14, soft=0.34)
    p.part(shape([(236, 150), (239, 141), (250, 135), (268, 134), (286, 128), (304, 126), (315, 131), (317, 143), (316, 156), (300, 163), (258, 163), (240, 160)], 12, 0.8), PILLOW,
           [([(262, 156), (276, 158), (288, 154)], 2, -2.4), ([(302, 130), (298, 140), (302, 152)], 2, -2), ([(288, 134), (292, 144)], 2, -1.6)])
    p.part(limb([(236, 147 - b * 0.5, 7.4), (252, 146, 5.6)]), NIGHT_SKIN)                                                    # the neck
    p.part(limb([(238, 137 - b, 3), (243, 143 - b, 3.4), (245, 151, 3.2)]), PYJAMA, line=0.2)                                  # the collar of his pyjamas
    head_asleep(p, 266, 139.6, 1.42, 1.02, NIGHT_SKIN, NIGHT_HAIR)
    p.part(limb([(228, 160, 4.4), (240, 158, 3.9), (248, 156.6, 3.4)]), PYJAMA, [([(246, 153), (247.4, 160)], 0.8, -1.2)], line=0.3)       # a forearm out of the quilt, the hand on the pillow
    p.part(limb([(250, 156.2, 2.8), (254, 155.4, 3)]), NIGHT_SKIN, line=0.2)
    for i in range(4):
        p.part(limb([(255, 153.6 + i * 1.5, 1.1), (259.4 - abs(i - 1) * 0.6, 153.2 + i * 1.7, 1)]), NIGHT_SKIN, cast=1)
    # the quilt: feet, knees, the hip, the waist, the shoulder
    top = [(54, 157), (62, 151), (76, 148), (92, 147), (108, 144), (124, 140), (140, 134), (154, 128.4), (166, 126), (178, 127.6), (190, 130.6 - b * 0.5), (202, 131 - b), (214, 127.6 - b), (224, 125.4 - b), (232, 127.6 - b),
           (238, 134 - b), (240, 144)]
    q = shape(top + [(238, 156), (234, 163), (234, 163), (54, 163), (54, 163)], 16, 0.85)
    p.part(q, QUILT_BLUE,
           [([(168, 128), (150, 141), (126, 151), (112, 152)], 4, 2.6), ([(112, 152), (134, 157), (160, 160)], 3, 1.6), ([(170, 134), (156, 148), (140, 155)], 2.4, -2.2),
            ([(196, 133), (192, 146), (182, 158)], 2.4, -2.2), ([(212, 131 - b), (206, 146), (204, 160)], 2.2, -1.8), ([(226, 130 - b), (222, 144), (224, 158)], 2.6, 1.8), ([(96, 149), (90, 156), (88, 162)], 2, -1.6)], cast=3)
    for (x, y) in q:                                                  # patches that follow what lies under them
        lift = 0
        for (x0, y0), (x1, y1) in zip(top, top[1:]):
            if x0 <= x <= x1 and x1 > x0:
                lift = 163 - (y0 + (y1 - y0) * (x - x0) / (x1 - x0))
        v = (163 - y) / max(8, lift)
        u = x + (v - 0.5) * 5
        if (int(u // 13) + int(v * 2.99)) % 2:
            p.px[x, y][1] = QUILT_PLUM
        if abs(u % 13) < 1 and y % 2 or abs(v * 2.99 % 1) < 0.05 and x % 2:
            p.px[x, y][0] -= 0.12                                     # the stitches
    p.part(limb([(225, 126.6 - b, 2), (233, 129 - b, 2.8), (238.4, 136 - b, 3.1), (240, 145, 3.1), (237, 154, 3), (232, 162, 2.6)]), PILLOW, [([(236, 133 - b), (239.6, 144), (235, 157)], 0.8, -1)], cast=2, line=0.1)   # the sheet, turned down
    return p


HERO_TOP_DIM = 'KKKmmbbBq'
HERO_LEGS_DIM = 'KKKKmmbQq'
HERO_HAIR_DIM = 'KKKKuuUnq'
HERO_SKIN_DIM = 'KuuukkksO'


def in_the_doorway(light):
    """The hero stopped on the threshold, from behind: one foot ahead of the other, the head down
    toward the floor of the room, a hand up to his mouth, the other arm hanging."""
    k, m = 1.09, HERO_GROWN
    p = Figure(light, fill=(0.3, -0.7, 0.5), ambient=0.14, soft=0.24)
    x, sole = 112, 160
    hx, hy = x - 1, sole - 49.4
    nx, ny = x + 3, hy - m['torso'] * k - 3
    boot_behind(p, x + 7.6, sole - 3, k * 0.95, 3, HERO_LEGS_DIM.replace('Q', 'U').replace('b', 'u').replace('m', 'u'))
    draw_leg(p, (hx + 4.6, hy + 1), (x + 7.6, sole - 9), m, k * 0.97, -1, HERO_LEGS_DIM, bias=-0.04)
    boot_behind(p, x - 6.6, sole, k, -2, HERO_LEGS_DIM.replace('Q', 'U').replace('b', 'u').replace('m', 'u'))
    draw_leg(p, (hx - 4.4, hy + 1), (x - 6.6, sole - 7), m, k, 1, HERO_LEGS_DIM, line=0.2)
    draw_arm(p, (nx + 11, ny + 7), (nx + 12.6, ny - 2.4), m, k, 1, HERO_TOP_DIM, HERO_SKIN_DIM, reach=(-1, -0.7))                 # the hand at his mouth
    p.part(shape([(nx - 5, ny - 1), (nx + 5, ny - 1), (nx + 12, ny + 2.4), (nx + 15, ny + 9), (nx + 12.4, ny + 19), (hx + 11, hy - 5), (hx + 11.6, hy + 3), (hx + 10, hy + 6), (hx - 10, hy + 6), (hx - 11.4, hy + 3),
                  (hx - 11, hy - 6), (nx - 14, ny + 18), (nx - 15.4, ny + 9), (nx - 12, ny + 2.4)], 10), HERO_TOP_DIM,
           [([(nx + 11, ny + 8), (nx + 4, ny + 15), (nx - 4, ny + 17)], 1.6, -2.4), ([(nx + 11, ny + 16), (nx + 3, ny + 23), (hx - 8, hy - 6)], 1.6, -2.4), ([(nx, ny + 3), (nx - 1, ny + 14)], 1.8, -1.2),
            ([(hx + 10, hy - 4), (hx, hy), (hx - 10, hy - 2)], 1.5, -2)], line=0.12)
    draw_arm(p, (nx - 12, ny + 7), (nx - 16, ny + 34), m, k, 1, HERO_TOP_DIM, HERO_SKIN_DIM, reach=(0.1, 1), line=0.3)          # the other, hanging
    p.part(limb([(nx, ny + 1, 4.8), (nx + 2, ny - 4, 4)]), HERO_SKIN_DIM)
    p.part(limb([(nx - 5, ny + 0.6, 2.2), (nx + 0.6, ny + 2, 2.6), (nx + 6, ny + 0.4, 2.2)]), HERO_TOP_DIM)
    head_behind(p, nx + 4, ny - 9, 0.8, HERO_SKIN_DIM, HERO_HAIR_DIM, turn=1, tip=0.26)
    return p


WOOD_DIM = 'KKuuuUUnq'
GRAN_SHAWL_DIM = 'KKppppPPvq'
GRAN_DRESS_DIM = 'KKKKuuuUq'
GRAN_HAIR_DIM = '112233345q'
CHINA = '2xxxwwW'


def wreck(light):
    """What the hero sees, sober: the table on its side, a chair on its back, broken crockery; Gran
    lying on her side with her back to us, an arm out in the light; past the chair, a man's
    boots. No face."""
    p = Figure(light, fill=(0.2, -0.9, 0.4), ambient=0.13, soft=0.3)
    beam = lambda a, b, r, bias=0.0, line=0.15: p.part(limb([(*a, r), (*b, r)]), WOOD_DIM, bias=bias, line=line)
    # the table on its side: the legs behind, then the top on edge, facing us
    beam((198, 113), (226, 109), 1.9)
    p.part(shape([(152, 110), (152, 110), (200, 107), (200, 107), (204, 109), (204, 109), (204, 151), (204, 151), (200, 153), (200, 153), (152, 157), (152, 157)], 2.4), WOOD_DIM,
           [([(153, 121.4), (203, 118.6)], 0.7, -1.5), ([(153, 133), (203, 130.4)], 0.7, -1.5), ([(153, 145), (203, 142)], 0.7, -1.5), ([(199.6, 107), (199.6, 153)], 0.7, -1.1)], bias=-0.02)
    beam((200, 119), (222, 117), 1.9, 0.05)
    # the chair on its back by the wall: the back flat on the floor, the seat upright, the legs in the air
    for dx, dy, dim in ((5, -6, -0.2), (0, 0, -0.06)):
        beam((290 + dx, 143 + dy), (322 + dx, 144 + dy), 1.6, dim)     # a post of the back
        beam((290 + dx, 142 + dy), (274 + dx, 141 + dy), 1.5, dim)     # a back leg
        beam((290 + dx, 125 + dy), (273 + dx, 122 + dy), 1.5, dim)     # a front leg
    for x in (304, 312, 320):
        beam((x, 143.6), (x + 5, 138), 1.1, -0.12)
    p.part(shape([(288, 123), (288, 123), (294, 116.6), (294, 116.6), (295.6, 138), (295.6, 138), (290, 145), (290, 145)], 1.6), WOOD_DIM, bias=-0.08, line=0.2)
    # past it, a man's boots and shins; the rest of him is behind the jamb
    for dx, dy, dim in ((4, -5, -0.24), (0, 0, -0.14)):
        p.part(limb([(322 + dx, 157 + dy, 4.2), (338 + dx, 156 + dy, 5), (366, 155 + dy, 6)]), FATHER_COAT,
               [([(334 + dx, 151 + dy), (337 + dx, 161 + dy)], 1.2, -1.8), ([(344 + dx, 151 + dy), (346 + dx, 161 + dy)], 1.2, -1.6)], bias=dim, line=0.3)
        p.part(shape([(327 + dx, 152 + dy), (326 + dx, 161.4 + dy), (317 + dx, 162 + dy), (314.6 + dx, 159 + dy), (314 + dx, 149 + dy), (315 + dx, 146 + dy), (318.4 + dx, 146 + dy), (320 + dx, 151 + dy)], 3), WOOD_DIM,
               [([(317.6 + dx, 147 + dy), (317.8 + dx, 161 + dy)], 0.7, -1.3)], bias=dim, line=0.3)
    # Gran
    p.part(limb([(207, 153, 5.4), (222, 152, 7.4), (236, 151, 9), (246, 152, 7)]), GRAN_DRESS_DIM,
           [([(210, 148), (222, 150), (234, 146)], 1.4, -2), ([(212, 157), (226, 156), (240, 158)], 1.4, -2), ([(238, 143), (234, 152), (238, 160)], 1.6, -2.4)], bias=0.12)
    p.part(limb([(262, 151, 3.6), (274, 156, 3.1), (283, 158, 2.5)]), GRAN_DRESS_DIM, [([(273, 152), (274, 160)], 0.9, -1.3)])       # her arm, out in the light
    p.part(limb([(284, 158, 2.1), (287, 158.4, 2.3)]), HERO_SKIN)
    for d in (-1.4, 0, 1.3):
        p.part(limb([(288, 158.6 + d * 0.8, 0.9), (291.4 - abs(d) * 0.6, 159 + d, 0.7)]), HERO_SKIN, cast=0)
    p.part(shape([(240, 145), (247, 139), (256, 137), (264, 140), (269, 146), (268, 154), (260, 160), (249, 163), (243, 161), (239, 160), (237, 156), (237, 151)], 8), GRAN_SHAWL_DIM,
           [([(262, 141), (254, 149), (252, 160)], 1.5, -2.4), ([(256, 139), (247, 148), (244, 160)], 1.5, -2.4), ([(266, 146), (260, 153), (258, 160)], 1.4, -2), ([(249, 141), (243, 149)], 1.4, 1.6)], line=0.25)
    p.part(limb([(267, 149, 3.4), (272, 149, 3.2)]), HERO_SKIN, bias=-0.3)
    p.part(shape([(271, 147), (271, 141), (276, 137.6), (282, 138.6), (285.4, 143), (285, 149), (281, 153.4), (275, 153.6)], 6), GRAN_HAIR_DIM,
           [([(272, 144), (278, 141), (283, 142)], 0.9, -1.4), ([(272, 148), (278, 146), (284, 146)], 0.9, -1.4), ([(273, 151.4), (279, 150), (284, 150)], 0.9, -1.3)], line=0.25)
    p.part(limb([(284.6, 139, 3), (287, 137.6, 3.2)]), GRAN_HAIR_DIM, [([(284, 137), (287, 136), (289, 138)], 0.8, -1.1)], line=0.25)       # the bun
    for x, y, a in ((134, 157, 0), (145, 158, 1), (176, 158, 2), (294, 157, 1), (306, 154, 0)):                                # crockery in pieces
        p.part(shape([(x, y), (x, y), (x + 3 + a, y - 3), (x + 3 + a, y - 3), (x + 6 + a, y - 0.6), (x + 6 + a, y - 0.6), (x + 3, y + 1.6)], 2), CHINA)
    return p


HELM_TOP = 'mbbbBBBc'
HELM_HAIR = 'KuuuUUnn'
HELM_LEGS = 'KmbQQVV'


def helmsman(light, gy, flap, sheet, tiller):
    """The hero at the helm, in profile, sitting upright in the stern: the near arm back to the
    `tiller`, the far one ahead on the `sheet`, the face to the sun, the hair and the jumper blown
    back. `gy` is the gunwale."""
    k, m = 1.4, HERO_GROWN
    p = Figure(light, fill=(0.1, -0.8, 0.6), ambient=0.2, soft=0.36)
    hx, hy = 116, gy + 1
    nx, ny = hx, hy - m['torso'] * k - 1
    p.part(limb([(hx + 2, hy - 1, 8.4), (hx + 14, hy - 5, 7.6), (hx + 25, hy - 6, 6.2), (hx + 28, hy + 4, 5.8)]), HELM_LEGS, [([(hx + 19, hy - 1), (hx + 25, hy - 4)], 1.2, -1.4)])          # a thigh, the knee up
    draw_arm(p, (nx + 4, ny + 7.6), sheet, m, k, 1, HELM_TOP, HERO_SKIN_DAWN, r=(5, 4.5, 3.8, 3.4, 2.6), reach=(1, 0), bias=-0.08, open_=False, line=0.1)
    p.part(shape([(nx - 4, ny - 1), (nx + 4, ny - 1), (nx + 7.6, ny + 3), (nx + 9.4, ny + 10), (hx + 8.6, hy - 9), (hx + 9, hy + 3), (hx - 8, hy + 3), (hx - 8.4 - flap * 0.4, hy - 4), (nx - 8 - flap * 0.3, ny + 18),
                  (nx - 8.6, ny + 9), (nx - 7.4, ny + 2)], 9, 0.75), HELM_TOP,
           [([(hx + 9, hy - 8), (hx, hy - 5), (hx - 9, hy - 5)], 1.5, -1.6), ([(nx + 8, ny + 12), (nx + 3, ny + 17)], 1.4, -1.2)])
    p.part(limb([(nx, ny + 1, 5), (nx + 2, ny - 5, 4.6)]), HERO_SKIN_DAWN)
    p.part(limb([(nx - 5, ny + 0.6, 1.8), (nx, ny + 2.4, 2.1), (nx + 6, ny + 0.8, 1.8)]), HELM_TOP, bias=0.06)
    draw_arm(p, (nx - 4, ny + 7), tiller, m, k, -1, HELM_TOP, HERO_SKIN_DAWN, r=(5.4, 4.7, 3.9, 3.5, 2.6), reach=(-1, 0.3), line=0.3, bias=0.05, open_=False, over=True)
    head_aside(p, nx + 3.4, ny - 12, 1.36, HERO_SKIN_DAWN, HELM_HAIR, wind=2 + flap)
    return p


HERO_LEGS_DAY = 'KmmbQQQV'
BAG = 'KuuUUUnn'


def ashore(light, x, sole, f):
    """The hero just off the boat, walking up the sand: the near leg ahead and bent on the slope,
    the far one behind on its toes, the back a little bowed by the days at sea, the far hand on
    the strap of the bag, the near arm loose, the head lifted to the dune. `f` is the breeze."""
    m, legs = HERO_GROWN, HERO_LEGS_DAY
    p = Figure(light, fill=(0.1, -0.8, 0.6), ambient=0.22, soft=0.36)
    hx, hy = x, sole - 41.4
    nx, ny = hx + 4.6, hy - 20.5
    # the leg behind, the heel up
    bx, by = x - 12, sole - 6.4
    p.part(shape([(bx - 4.4, by - 1), (bx - 0.6, by - 3), (bx + 3.2, by - 1.4), (bx + 5, sole - 3.4), (bx + 8, sole - 1.4), (bx + 7, sole + 0.4), (bx + 3, sole), (bx - 3.6, by + 3)], 3), HERO_BOOT, bias=0.04)
    draw_leg(p, (hx - 0.6, hy + 1), (bx + 0.4, by - 1), m, 1, -1, legs, r=(6.6, 5.8, 4.4, 4.2, 3), bias=-0.09)
    # the far arm, up to the strap: its elbow shows ahead of the chest
    s, w = (nx + 3, ny + 7), (nx + 8.4, ny + 10.4)
    e = (nx + 11, ny + 18.6)
    p.part(jointed(s, e, w, (4.4, 4, 3.5, 3.2, 2.4)), HELM_TOP, bias=-0.08)
    # the leg ahead, the foot flat on higher sand
    fx, fy = x + 9.4, sole - 7
    p.part(shape([(fx - 3.8, fy - 1.6), (fx + 2.6, fy - 2), (fx + 5, fy + 1.4), (fx + 9.4, sole - 4.6), (fx + 9.6, sole - 2.2), (fx + 9.6, sole - 2.2), (fx - 4, sole - 1.6), (fx - 4, sole - 1.6)], 3), HERO_BOOT,
           [([(fx - 4, sole - 3.4), (fx + 9, sole - 3.6)], 0.6, -1)], bias=0.08)
    draw_leg(p, (hx + 0.6, hy + 1), (fx, fy - 1), m, 1, -1, legs, r=(7.2, 6.4, 4.9, 4.5, 3.2), line=0.2)
    # the body
    p.part(shape([(nx - 3.6, ny - 0.8), (nx + 3, ny - 0.6), (nx + 7, ny + 3), (nx + 8, ny + 9), (hx + 7.6, hy - 6), (hx + 7.4, hy + 2.4), (hx, hy + 3.6), (hx - 7.4, hy + 2.4), (hx - 8 - f * 0.8, hy - 3), (nx - 9.4, ny + 14),
                  (nx - 9.6, ny + 7), (nx - 7.4, ny + 1.4)], 8, 0.75), HELM_TOP,
           [([(hx + 6, hy - 5), (hx - 1, hy - 2.6), (hx - 7, hy - 2)], 1.2, -1.4), ([(nx + 6, ny + 10), (nx + 1, ny + 14)], 1.2, -1)], line=0.15)
    p.part(limb([(nx + 4.6, ny + 2, 1.1), (nx + 3, ny + 9, 1.1), (hx - 1, hy - 7, 1.1), (hx - 7.4, hy - 1, 1.1)]), BAG, line=0.25)     # the strap across him
    p.part(shape([(hx - 14, hy - 4), (hx - 4.4, hy - 3.4), (hx - 3.6, hy + 7), (hx - 5.4, hy + 9), (hx - 13.4, hy + 8.4), (hx - 15, hy + 6)], 4), BAG,
           [([(hx - 14.4, hy + 1), (hx - 9, hy + 3), (hx - 4, hy + 1.8)], 0.7, -1.6)], line=0.3)                                    # the bag, behind the hip
    p.part(limb([(nx + 7.6, ny + 11, 2.3), (nx + 5.4, ny + 9, 2.4)]), BEACH_SKIN, line=0.2)                                        # the far hand on the strap
    for i in range(3):
        p.part(limb([(nx + 5.4, ny + 7.6 + i * 1.5, 0.9), (nx + 3, ny + 8.2 + i * 1.5, 0.8)]), BEACH_SKIN, cast=1)
    # the near arm, loose
    draw_arm(p, (nx - 2.6, ny + 7), (nx - 6.8, ny + 31.4), m, 1, 1, HELM_TOP, BEACH_SKIN, r=(5, 4.4, 3.7, 3.4, 2.5), reach=(0.12, 1), line=0.3)
    # neck and head, lifted
    p.part(limb([(nx, ny + 1, 3.9), (nx + 2.4, ny - 4, 3.5)]), BEACH_SKIN)
    p.part(limb([(nx - 4, ny + 0.6, 1.4), (nx, ny + 1.8, 1.6), (nx + 4.4, ny + 0.4, 1.3)]), HELM_TOP, bias=0.06)
    head_aside(p, nx + 3, ny - 9, 1, BEACH_SKIN, BEACH_HAIR, tip=-0.2, wind=0.6 + f * 0.8)
    return p


def growing():
    """ST1, growing up: dawn at the end of the jetty, the father and the boy fishing side by
    side, seen from behind against the sun coming up out of the sea, the father's hand on the
    boy's shoulder. One light, the low sun in front of them: it
    catches the folds, the boards take its sheen, the mist lies on the water."""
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
    def low_sun(x, y):
        dx, dy = sun[0] - x, sun[1] - 6 - y
        d = math.hypot(dx, dy) or 1
        return (dx / d * 0.95, dy / d * 0.95, 0.12), 0.95
    people_ = grid(SW, SH)
    pair, rod_a, rod_b = fishing(low_sun)
    pair.draw(people_, warm_edge(low_sun))
    rods = []
    for f in range(4):                                                # the rods bob, the lines drift
        g = grid(SW, SH)
        bob = [0, 1, 2, 1][f]
        for (hx, hy), tip, water in ((rod_a, (96, 58 + bob), (84, hz + 34)), (rod_b, (282, 84 - bob), (296, hz + 28))):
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


def gran(light, reach):
    """Gran at the window, turned to the sea and to the boy: old and stooped, her weight on the
    hand that rests on the sill, the other arm pointing out. `reach` runs from 0, the arm at rest
    toward the horizon, to 1, raised at the lightning."""
    p = Figure(light, ambient=0.16, soft=0.24)
    ex, ey = 178 + 1 * reach, 97 - 6 * reach                          # elbow and wrist of the far arm
    wx, wy = 194 + 1 * reach, 84 - 16 * reach
    ux, uy = wx - ex, wy - ey
    n = math.hypot(ux, uy)
    ux, uy = ux / n, uy / n
    at = lambda f, s: (wx + ux * f - uy * s, wy + uy * f + ux * s)      # along the hand, and across it
    p.part(limb([(*at(-5, 0), 2.6), (*at(0, 0), 2.2), (*at(3, 0.3), 2.7)]), GRAN_SKIN)
    p.part(limb([(*at(2, 0.4), 2.7), (*at(5.5, 0.6), 3.0), (*at(7, 1.2), 2.4)]), GRAN_SKIN)     # the palm
    p.part(limb([(*at(6, -1.6), 1.3), (*at(10, -2), 1.1), (*at(14.5, -2.2), 0.8)]), GRAN_SKIN, cast=0)   # one finger out
    for k in range(3):                                                # the others curled under it
        p.part(limb([(*at(7.6 - k * 0.6, 0.2 + k * 1.5), 1.1), (*at(8.6 - k * 0.8, 0.8 + k * 1.5), 1.0)]), GRAN_SKIN, cast=1)
    p.part(limb([(*at(3, -2), 1.2), (*at(6.4, -3.8), 0.9)]), GRAN_SKIN, cast=1)                # the thumb
    # the sleeve, wide at the wrist and hanging from the forearm
    drop = 5 + 3 * reach
    p.part(shape([(160, 98), (ex - 3, ey - 5), (*at(-6, -3.4),), (*at(-4, -3.2),), (*at(-4, -3.2),), (*at(-4.5, 3.6),), (*at(-5, 4),),
                  (ex + 6, ey + drop + 1), (ex - 1, ey + drop + 3), (166, 116)], 5), GRAN_DRESS,
           [([(ex - 2, ey - 3), (ex + 1, ey + 3), (ex + 5, ey + 7)], 1.5, -2.2),
            ([(ex + 3, ey - 4), (ex + 6, ey + 1), (ex + 8, ey + 4)], 1.2, -1.6),
            ([(164, 104), (172, 104), (ex - 1, ey + 5)], 1.6, 1.8)])
    # the dress, heavy wool falling from the hips
    p.part(shape([(136, 118), (160, 116), (167, 126), (168, 142), (171, 168), (176, 196), (180, 222), (180, 222), (110, 222), (110, 222),
                  (115, 192), (123, 164), (129, 140)], 11), GRAN_DRESS,
           [([(161, 138), (160, 165), (164, 190), (168, 224)], 3.2, 3.5), ([(155, 142), (152, 170), (153, 196), (155, 224)], 2.8, -4),
            ([(146, 146), (143, 172), (141, 200), (140, 224)], 3.4, 3.6), ([(137, 148), (133, 172), (129, 200), (127, 224)], 2.6, -3.6),
            ([(166, 146), (167, 172), (173, 204), (175, 224)], 1.8, -2.4), ([(128, 160), (123, 186), (118, 222)], 2.4, 2.4)])
    # the neck, bent forward
    p.part(limb([(149, 100, 6), (153, 93, 5), (156, 86, 5)]), GRAN_SKIN, [([(151, 90), (155, 96)], 1, -1)])
    # the shawl round the stooped back, its corner hanging behind
    p.part(shape([(150, 92), (158, 97), (165, 101), (169, 110), (167, 121), (160, 132), (152, 143), (145, 155), (141, 163), (141, 163), (134, 150),
                  (128, 137), (124.6, 122), (126, 108), (133, 97), (142, 91)], 9), GRAN_SHAWL,
           [([(133, 100), (141, 107), (152, 109), (165, 107)], 1.6, -2.2), ([(127, 109), (136, 121), (149, 124), (163, 117)], 2, -3),
            ([(129, 104), (138, 114), (151, 116), (166, 112)], 1.8, 2), ([(126, 124), (133, 136), (144, 138), (156, 130)], 1.9, -2.6),
            ([(130, 138), (137, 148), (147, 147)], 1.6, -2), ([(126, 116), (134, 128), (147, 131), (160, 125)], 1.7, 1.8)])
    # the near arm under the shawl, down to the sill
    p.part(limb([(147, 118, 6), (149, 129, 5.6), (158, 134, 4.8), (168, 135, 3.8)]), GRAN_DRESS,
           [([(152, 128), (150, 136)], 1.1, -1.6), ([(156, 129), (157, 139)], 1, -1.4), ([(168, 131), (168, 139)], 0.8, -1.2)])
    p.part(limb([(170, 135, 2.4), (174, 136, 2.8), (178, 137.5, 1.8)]), GRAN_SKIN)
    for k in range(3):
        p.part(limb([(176, 135 + k * 1.6, 1.2), (180.5 - k * 0.7, 136.4 + k * 1.5, 1)]), GRAN_SKIN, cast=1)
    p.part(shape([(139, 97), (147, 98), (155, 105), (158, 116), (155, 127), (148, 133), (142, 130), (138, 120), (136, 108)], 8), GRAN_SHAWL,
           [([(142, 103), (150, 110), (153, 120), (150, 129)], 1.8, -2.4), ([(140, 112), (145, 120), (145, 128)], 1.7, -2.2),
            ([(146, 102), (153, 110), (155, 120)], 1.6, 1.7)])
    # the head: a face in profile, the chin up, the hair drawn back into a bun
    p.part(shape([(152, 66), (160, 65), (165, 69), (166, 73), (165.4, 75), (167.5, 78), (170, 81), (169, 82.6), (166.6, 82.8), (167.6, 84.6),
                  (166.4, 86), (167.2, 88), (165.6, 91), (161, 91.5), (155, 88.5), (150, 82), (148, 73)], 6), GRAN_SKIN,
           [([(162, 81), (160.6, 84), (161.6, 87.4)], 1.0, -1.2), ([(160, 77), (163, 78.4)], 1.0, -0.9), ([(158, 80), (155, 85)], 1.5, 1.0)])
    p.part(limb([(143, 74, 5), (141, 73, 5.6), (139.5, 74.5, 4.8)]), GRAN_HAIR,
           [([(144, 69), (139, 70), (136, 74), (138, 78)], 0.9, -1.4), ([(144, 73), (140, 73), (140, 77)], 0.9, -1.3)])
    p.part(shape([(164.5, 69), (161, 64), (154, 61.6), (147, 63.5), (143, 69), (143, 77), (147, 83.5), (151, 85), (152.6, 81), (153, 77),
                  (157, 74.5), (161, 71.5)], 6), GRAN_HAIR,
           [([(162, 67), (154, 66), (147, 70), (144, 74)], 0.9, -1.5), ([(161, 70), (154, 70), (148, 73), (144, 76)], 0.9, -1.5),
            ([(157, 73), (151, 75), (146, 78)], 0.9, -1.4), ([(158, 64), (151, 64), (145, 69)], 0.8, -1.2), ([(151, 83), (149, 79)], 0.9, -1.2)])
    p.part(limb([(152.6, 78.5, 1.6), (152.8, 81.5, 1.3)]), GRAN_SKIN, cast=1)                      # the ear
    for x, y, k in ((162, 75, 'u'), (163, 75, 'K'), (164, 75, 'u'), (162, 73, '3'), (163, 72, '4'), (164, 72, '4'), (166, 85, 'k'), (165, 85, 'k')):
        p.dab(x, y, k)                                                # eye, brow, mouth
    return p


def boy_at_window(light):
    """The boy on a stool, seen from behind and a little aside: up on his toes with both hands on
    the sill, his back straight, his face turned up to Gran."""
    m = HERO_CHILD
    p = Figure(light, ambient=0.18, soft=0.3)
    nx, ny = 253.4, 104.6                                             # the base of the neck; the hips are a torso below
    hx, hy = nx + 1.8, ny + m['torso']
    floor = 176
    for side in (-1, 1):                                              # his legs, the heels off the stool
        a, b = (hx + side * 4.4, hy + 0.6), (hx + side * 5.6 - 0.4, 168)
        k = joint(a, b, m['thigh'], m['shin'], 1)
        x, y = b
        p.part(shape([(x - 3.4, y), (x + 3.4, y), (x + 4, y + 3.6), (x + 3.2, floor), (x + 3.2, floor), (x - 5.6, floor), (x - 5.6, floor), (x - 5.4, floor - 2.6), (x - 4, y + 3.4)], 3.4), HERO_BOOT,
               [([(x - 4.6, floor - 2.4), (x, floor - 3), (x + 3.6, floor - 2.6)], 0.7, -1.2)], bias=0.08)
        p.part(jointed(a, k, (x, y - 0.4), (7.2, 6.8, 5.7, 5.6, 4.9)), HERO_LEGS,
               [([(k[0] - 5, k[1] - 2), (k[0], k[1] + 0.4), (k[0] + 5, k[1] - 1)], 1.1, -1.6), ([(k[0] - 4, k[1] + 2.6), (k[0] + 2, k[1] + 3)], 0.9, -1.2),
                ([(x - 5, y - 4.4), (x, y - 2.6), (x + 5, y - 4)], 1, -1.6), ([(x - 4, y - 8), (x + 2, y - 6.6)], 0.9, -1.1),
                ([(a[0] - 2, a[1] + 8), (a[0] - 1.6, a[1] + 16)], 1.4, 1.2)], bias=-0.06 if side < 0 else 0, line=0.22)
    p.part(shape([(hx - 10.4, hy - 4), (hx + 10.4, hy - 4), (hx + 11.4, hy + 4), (hx + 9.6, hy + 11), (hx + 2, hy + 10), (hx, hy + 12), (hx - 2, hy + 10), (hx - 9.6, hy + 11), (hx - 11, hy + 4)], 7), HERO_LEGS,
           [([(hx, hy + 1), (hx, hy + 12)], 1, -1.8), ([(hx - 9, hy + 9), (hx - 4, hy + 11)], 1, -1.2), ([(hx + 4, hy + 11), (hx + 9, hy + 9)], 1, -1.2)], bias=-0.04)
    for side in (-1, 1):                                              # his arms, out to the sill
        a, b = (nx + side * 8, ny + 5), (nx + side * 16.4, 133.6)
        e = joint(a, b, m['arm'], m['fore'], -side)
        x, y = b
        p.part(limb([(x, y, 2.2), (x + side * 0.4, y + 2, 2.5), (x + side * 0.2, y + 3.6, 1.7)]), HERO_SKIN)
        p.part(limb([(x - side * 1.6, y + 1.6, 1), (x - side * 2.8, y + 3.4, 0.8)]), HERO_SKIN, cast=0)     # the thumb
        p.part(jointed(a, e, (x, y - 1.4), (5.2, 4.9, 4.5, 4.5, 3.6)), HERO_TOP_CANDLE,
               [([(e[0] - 5, e[1] + 1), (e[0], e[1] - 0.4), (e[0] + 5, e[1] + 1)], 1.1, -1.7), ([(e[0] - 4, e[1] + 4), (e[0] + 3, e[1] + 3)], 0.9, -1.2),
                ([(x - 4, y - 4), (x + 4, y - 4)], 0.8, -1.4)])
    p.part(shape([(nx - 4, ny - 0.6), (nx + 4, ny - 0.6), (nx + 9, ny + 2), (nx + 10.6, ny + 7), (nx + 10.4, ny + 15), (hx + 11, hy - 3), (hx + 11.6, hy + 3), (hx + 10.4, hy + 5.4), (hx, hy + 6.6),
                  (hx - 10.4, hy + 5.4), (hx - 11.6, hy + 3), (hx - 11, hy - 3), (nx - 10.2, ny + 15), (nx - 10.6, ny + 7), (nx - 9, ny + 2)], 9), HERO_TOP_CANDLE,
           [([(nx - 9, ny + 10), (nx - 4, ny + 16), (nx + 3, ny + 17)], 1.4, -1.8), ([(nx + 9, ny + 11), (nx + 5, ny + 18), (nx - 1, ny + 21)], 1.4, -1.9),
            ([(hx - 10, hy - 3), (hx - 3, hy - 0.6), (hx + 6, hy - 2)], 1.4, -1.8), ([(nx + 0.6, ny + 3), (nx + 0.8, ny + 12)], 1.7, -1.1),
            ([(hx - 11, hy + 2.6), (hx, hy + 4), (hx + 11, hy + 2.6)], 0.7, -1.4)], bias=-0.1, line=0.2)
    # the head: three quarters to Gran and tipped up to her
    p.part(limb([(nx, ny + 0.6, 4.2), (nx - 0.6, ny - 4, 4)]), HERO_SKIN, cast=1)
    p.part(limb([(nx - 4, ny + 0.6, 1.2), (nx, ny + 2, 1.4), (nx + 4.2, ny + 0.6, 1.2)]), HERO_TOP_CANDLE, cast=1)       # the collar
    x, y, tip = nx - 1.2, ny - 11.8, 0.16
    c, s = math.cos(tip) * 1.06, math.sin(tip) * 1.06
    at = lambda dx, dy: (x + dx * c - dy * s, y + dx * s + dy * c)
    p.part(shape([at(-6.6, -6), at(-8.2, -1), at(-8.2, 1), at(-9.2, 2.6), at(-8.2, 3.8), at(-8, 6.4), at(-6, 8.8), at(-2, 9), at(2, 7.8), at(5, 4.6), at(5, 0), at(3, -6)], 6), HERO_SKIN, bias=0.02)
    p.part(shape([at(-8.6, -1.6), at(-9, -5), at(-7.4, -8), at(-4.6, -8.4), at(-2.4, -10.6), at(1, -9.6), at(4.4, -10), at(6, -7.6), at(8.8, -5.6), at(8.6, -2), at(9.6, 1.4), at(8, 3), at(7.4, 6.4), at(5.4, 6.4),
                  at(4, 8), at(3, 4), at(1.4, 2.4), at(1, -1), at(-1.6, -3), at(-3, -1.8), at(-5, -3.6), at(-6.4, -2.2)], 6), HERO_HAIR,
           [([at(2, -7), at(-3, -6), at(-6, -2.8)], 0.9, -1.5), ([at(2, -7), at(0, -4), at(-2.6, -2)], 0.9, -1.4), ([at(3, -7), at(3, -2), at(2.4, 3)], 0.9, -1.5),
            ([at(4, -7), at(6, -2), at(5.4, 5)], 0.9, -1.5), ([at(1, -8), at(-4, -8), at(-7.6, -4)], 0.8, -1.2)])
    p.part(limb([(*at(2.4, 0.8), 1.6), (*at(2.2, 3.4), 1.2)]), HERO_SKIN, cast=1)
    ex, ey = map(round, at(-3.4, 0.4))
    for dx, dy, k in ((0, 0, 'K'), (0, 1, 'K'), (-1, 0, 'K'), (-1, 1, 'W'), (-4, -1, 'K'), (-4, 0, 'u'), (0, -2, 'U'), (-1, -2, 'U'),
                      (1, 4, 'q'), (0, 4, 'q'), (-5, 2, 's'), (-3, 5, 'k'), (-4, 5, 'M')):
        p.dab(ex + dx, ey + dy, k)                                    # the eyes, a brow, a warm cheek, the mouth
    return p


REACH = 5                                                             # drawings of Gran's arm, rest to raised
# Her arm in time with the lightning: the flash layer turns in 3200 + 5 x 90 = 3650 ms, so 25 steps of
# 146 ms make the same turn. She lifts her arm just before the flash, points at it while it lasts,
# and lowers it as the next turn begins.
ARM_STEPS = ['f3', 'f2', 'f1'] + ['f0'] * 15 + ['f1', 'f2', 'f3', 'f4', 'f4', 'f4', 'f4']


def warning():
    """ST1, the warning. Night in the lighthouse, a storm on the sea: Gran, stooped over the hand
    she rests on the sill of the round room's big window, points out at the dark water and tells
    of the world beyond it; the boy, on a stool, up on his toes with both hands on the sill, looks up at
    her. Two lights: the candle on the sill between them warms the sides that face it
    and the stone round the window; the storm behind the glass gives the edges turned away from it
    a cold line, and now and then lightning lights the sea far off. Rain runs down the glass. Her
    face is in profile, the boy's in three quarters."""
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
    def candle(x, y):
        dx, dy = fx - x, fy - y
        d = math.hypot(dx, dy) or 1
        k = math.sqrt(1 + 0.16)
        return (dx / d / k, dy / d / k, 0.4 / k), max(0.2, 0.92 - d / 230)
    def storm_edge(x, y, n, c):
        """The storm behind the glass on an edge the candle does not reach."""
        away = (fx - x) * n[0] + (fy - y) * n[1] < 0
        if away and wx0 <= x < wx1 and y < wy1 and speck(x, y // 2, 66) < 0.8:
            return 'l' if c in 'KupPUkm12b' else c
        return c
    boy = boy_at_window(candle)
    people_frames = []
    for f in range(REACH):                                            # her arm, from rest to raised at the flash
        people_ = grid(SW, SH)
        sy = 176                                                      # the stool under the boy
        for x0_, x1_ in ((240, 236), (264, 268)):
            film.capsule(people_, (x0_, sy + 3), (x1_, sy + 19), 1.6, 1.8, 'UUu', (-1, 0))
        fill(people_, 236, sy + 11, 268, sy + 13, 'u')
        for x in range(233, 272):
            under = 244 <= x <= 264
            for y in range(sy, sy + 4):
                people_[y][x] = 'u' if y == sy + 3 or (under and y == sy) else 'n' if y == sy and x < 244 else 'U'
        gran(candle, f / (REACH - 1)).draw(people_, storm_edge)
        boy.draw(people_, storm_edge)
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


TEXT_ROW = 156                                                        # from here down the words are read


DUSK_CALM = {'L': 'P', 'O': 'P'}                                       # the sunrise on the water


def calm(frames, y, tones):
    """The water where the dialogue is read, without its lights: the keys of `tones` turn into the
    sea's own colour, thinning out over the eight rows before TEXT_ROW. `y` is the layer's row."""
    out = []
    for name, g in frames:
        g = [r[:] for r in g]
        for j, r in enumerate(g):
            deep = (y + j - TEXT_ROW + 8) / 8
            for x, c in enumerate(r):
                if c in tones and (deep >= 1 or bayer(x, j) < deep):
                    r[x] = tones[c]
        out.append((name, g))
    return out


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
    sea = calm(sea, hz, {'5': 'b', '4': 'b', 'l': 'B'})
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
    foam = calm(foam, 0, {'4': 'l', '3': 'B'})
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
    feet = by + 58                                                    # above the words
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
    for f in range(4):                                                # in step with the kite: the string tugs, the body gives
        b = grid(SW, SH)
        glow = lambda x, y: ((0.86, -0.3, 0.41), 0.6)
        kite_boy(glow, bx + 25, feet + 1, (bx + 38 + TUG[f][0], by + 5 + TUG[f][1]), f % 2).draw(b, warm_edge(glow))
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


def date():
    """ST4, the date. Close on Gran's logbook, open on the desk before dawn by a candle: the
    left page in her small hand, a space left between two entries, the right page begun with the day's date on its top line,
    and a water stain swallowed the year. An inkwell, the quill in it. The flame sways, its light
    breathes on the paper, motes drift through it. The writing is strokes, not letters, so the
    frame needs no language; the narration gives the date."""
    fx, fy = 336, 48                                                  # the candle's flame
    grain = PNoise(SW, 7, 21)
    desk = grid(SW, SH)
    for y in range(SH):                                               # the desk, oak, by one flame
        for x in range(SW):
            d = math.hypot(x - fx, (y - fy) * 1.15)
            g_ = grain(x * 0.25, y * 3)
            v = 1.0 - d / 230 + (g_ - 0.5) * 0.35
            c = ramp_pick(v, x, y, [0.15, 0.38, 0.62, 0.85], 'KuUnX', 0.06)
            if (y + int(g_ * 6)) % 37 == 0:
                c = 'K' if c in 'Ku' else 'u'                         # the seams between the boards
            desk[y][x] = c
    book = grid(SW, SH)                                               # the book: two pages bowed over the spine
    bx0, bx1, by0, by1, sp = 70, 300, 26, 168, 185
    for y in range(by0 - 3, by1 + 6):                                 # the cover under the pages, its edge showing
        for x in range(bx0 - 5, bx1 + 6):
            book[y][x] = 'r'
    for y in range(by0, by1):
        for x in range(bx0, bx1):
            bow = abs(x - sp) / (sp - bx0 if x < sp else bx1 - sp)    # 0 at the spine, 1 at the edge
            lift = int(4 * math.sin(bow * math.pi) ) if bow < 1 else 0
            if y < by0 + 4 - lift or y > by1 - 4 + lift // 2:
                continue
            d = math.hypot(x - fx, (y - fy) * 1.15)
            v = 1.15 - d / 260 - (0.35 if bow < 0.07 else 0.18 if bow < 0.14 else 0) + (speck(x // 3, y // 3, 22) - 0.5) * 0.08
            book[y][x] = ramp_pick(v, x, y, [0.35, 0.55, 0.75, 0.92], 'zXeEf', 0.05)
    for x in range(bx0 + 2, bx1 - 2):                                 # the page edges, stacked
        for k in range(3):
            y = by1 - 3 + k
            if book[y][x] != '.' and abs(x - sp) > 3:
                book[y][x] = 'X' if k % 2 == 0 else 'z'
    r = random.Random(23)
    def scribble(x0, x1, y, key, gaps=True):
        """A line of small handwriting: strokes, loops, the gaps between words. Blank where the
        date is shown over the book, with a margin for the large letters of a small window."""
        blank = 84 <= y <= 111
        x = x0
        while x < x1:
            word = r.randint(3, 11)
            for k in range(word):
                if x + k >= x1:
                    break
                h_ = r.choice((1, 1, 2, 2, 3))
                for dy in range(h_):
                    if not blank and book[y - dy][x + k] in 'zXeEf':
                        book[y - dy][x + k] = key
                if r.random() < 0.15 and not blank and book[y + 1][x + k] in 'zXeEf':
                    book[y + 1][x + k] = key                          # a tail below the line
            x += word + (r.randint(2, 4) if gaps else 1)
    for y in range(by0 + 14, by1 - 10, 7):                            # the left page, full
        scribble(bx0 + 12, sp - 10 - (r.randint(0, 20) if y > by1 - 22 else 0), y, 'u')
    for y in range(by0 + 32, by0 + 70, 7):                            # the right page, begun
        scribble(sp + 12, bx1 - 14 - (40 if y == by0 + 67 else 0), y, 'u')
    dy_ = by0 + 18                                                    # the date's line: day, month, year
    scribble(sp + 14, sp + 24, dy_, 'u', gaps=False)
    scribble(sp + 30, sp + 62, dy_, 'u', gaps=False)
    scribble(sp + 68, sp + 92, dy_, 'u', gaps=False)
    for x in range(sp + 12, bx1 - 16):                                # a rule under it
        if book[dy_ + 3][x] in 'zXeEf' and x % 2:
            book[dy_ + 3][x] = 'z'
    cx_, cy_ = sp + 80, dy_ - 1                                       # the water stain over the year
    for y in range(cy_ - 11, cy_ + 12):
        for x in range(cx_ - 18, cx_ + 19):
            e = math.hypot((x - cx_) / 16, (y - cy_) / 9) + (speck(x // 2, y // 2, 24) - 0.5) * 0.25
            if e < 1 and book[y][x] != '.':
                if e > 0.86:
                    book[y][x] = 'z'                                  # its dried rim
                elif book[y][x] == 'u':
                    book[y][x] = 'z' if bayer(x, y) < 0.6 else 'X'    # the ink run and gone pale
                elif bayer(x, y) < 0.35:
                    book[y][x] = 'X' if book[y][x] in 'Ef' else book[y][x]
    for y in range(by0 - 3, by1 + 6):                                 # the spine's crease
        if book[y][sp] != '.':
            book[y][sp] = 'z'; book[y][sp + 1] = 'X' if book[y][sp + 1] != '.' else '.'
    ink = grid(SW, SH)                                                # the inkwell and the quill
    ix, iy = 338, 150
    film.blob(ink, ix, iy, 12, 5, 'bbb')
    film.trunk(ink, (iy - 12, ix - 9, ix + 9), (iy, ix - 12, ix + 12), 'bbb')
    film.blob(ink, ix, iy - 13, 6, 2.5, 'mmm')
    for k in range(46):                                               # the feather, curving up and back
        t = k / 45
        x = ix - 2 - t * 30 + math.sin(t * 3) * 4
        y = iy - 14 - t * 40
        half = 0.6 + math.sin(t * math.pi) * 3.4
        for d in range(-int(half), int(half) + 1):
            put(ink, int(x + d * 0.8), int(y + d * 0.35), '4' if d > 0 else '3')
        put(ink, int(x), int(y), '2')
    candle = grid(SW, SH)                                             # the candle in its brass dish
    film.blob(candle, fx, fy + 44, 18, 5, 'YYY')
    film.blob(candle, fx, fy + 42, 14, 3.4, 'yyy')
    film.trunk(candle, (fy + 7, fx - 5, fx + 5), (fy + 42, fx - 5, fx + 5), 'www')
    for y in range(fy + 7, fy + 20):                                  # wax run down its side
        if speck(fx - 6, y, 25) > 0.4:
            candle[y][fx - 5] = 'W'
    things = grid(SW, SH)
    for g in (ink, candle):
        for y in range(SH):
            for x in range(SW):
                if g[y][x] != '.':
                    things[y][x] = g[y][x]
    mask = [r_[:] for r_ in things]
    things = against_sun(things, fx, {'b': ('B', 'b'), 'm': ('m', 'K'), 'Y': ('Y', 'y'), 'y': ('y', 'u'),
                                      'w': ('w', 'x'), '4': ('4', '3'), '3': ('3', '2'), '2': ('2', '1')},
                         rim='LO', top=True, depth=5)
    for y in range(SH):                                               # the shade of the book and the inkwell
        for x in range(SW):
            if book[y][x] == '.' and things[y][x] == '.':
                for d in range(2, 9):
                    sx_, sy_ = x - d, y - d // 2
                    if 0 <= sx_ < SW and 0 <= sy_ < SH and (book[sy_][sx_] != '.' or mask[sy_][sx_] in 'bm'):
                        desk[y][x] = {'X': 'n', 'n': 'U', 'U': 'u', 'u': 'K', 'K': 'K'}[desk[y][x]]
                        break
    for y in range(SH):
        for x in range(SW):
            if book[y][x] != '.':
                desk[y][x] = book[y][x]
            if things[y][x] != '.':
                desk[y][x] = things[y][x]
    flame = candle_flame()
    glow = []
    for f in range(4):                                                # its light, breathing on paper and wood
        g = grid(SW, SH)
        rr = 46 + (f % 2) * 5
        for y in range(max(0, fy - 70), min(SH, fy + 70)):
            for x in range(fx - 90, SW):
                d = math.hypot(x - fx, (y - fy) * 1.15) / rr
                c = desk[y][x]
                if d < 1 and bayer(x, y) < (1 - d) * 0.45 and c in 'zXeEunU':
                    g[y][x] = {'z': 'X', 'X': 'E', 'e': 'E', 'E': 'f', 'u': 'U', 'n': 'X', 'U': 'n'}.get(c, c)
        glow.append((f'f{f}', g))
    motes = []
    dust = [(r.uniform(-1, 1), r.uniform(0, 1), r.uniform(0.4, 1)) for _ in range(14)]
    for f in range(6):
        g = grid(SW, SH)
        for a, b_, s_ in dust:
            t = (b_ - f * 0.02 * s_) % 1
            x, y = int(fx + a * 50 + math.sin(f + a * 5) * 2), int(fy - 50 + t * 90)
            if 0 <= x < SW and 0 <= y < SH and math.hypot(x - fx, y - fy) < 55 and abs(x - fx) > 6:
                g[y][x] = 'L' if s_ > 0.7 else 'Y'
        motes.append((f'f{f}', g))
    layers = [dict(sprite='story_date_desk'),
              dict(sprite='story_date_glow', frame_ms=300),
              dict(sprite='story_date_flame', x=fx - 4, y=fy - 9, frame_ms=180),
              dict(sprite='story_date_dust', frame_ms=460)]
    sprites = [('story_date_desk', SW, SH, [('base', desk)]),
               ('story_date_glow', SW, SH, glow),
               ('story_date_flame', 9, 13, flame),
               ('story_date_dust', SW, SH, motes)]
    return layers, sprites


def bedroom():
    """ST8, the night. The boy's room high in the lighthouse, by moonlight: he sleeps on his
    side under the patchwork quilt, a cheek on the pillow, a hand by his face. Far out on the sea to
    the east a green light rises from the water, swells and fades; its glow comes in over the
    sill and crosses the quilt, and he sleeps on. The quilt is up over his shoulder,
    follows his body down to his feet and rises and falls with his breathing."""
    wx0, wy0, wx1, wy1 = 196, 14, 316, 98                             # the window's glass
    lx, ly = (wx0 + wx1) // 2, 56                                     # where the moonlight comes in
    hz = 64                                                           # the horizon in the glass
    mx, my, mr = 226, 30, 7                                           # the moon
    ex = 294                                                          # the green light, east
    wall = plaster_wall(SW, SH, lx, ly, 81, corners=((wx0 - 9, wy0 - 9, -1), (wx1 + 8, wy0 - 9, 1),
                                                      (wx0 - 15, wy1 + 12, -1)), ramp='K1ml3', reach=180)
    reveal = set()
    for y in range(wy0 - 9, wy1):                                     # the deep reveal round the glass
        for x in range(wx0 - 9, wx1 + 9):
            if wx0 <= x < wx1 and wy0 <= y:
                continue
            near = min(abs(x - wx0), abs(x - (wx1 - 1)), abs(y - wy0))
            v = 0.95 - near / 14 + (speck(x // 2, y // 2, 82) - 0.5) * 0.25
            if min(x - (wx0 - 9), (wx1 + 8) - x, y - (wy0 - 9)) < 2:
                v -= 0.4
            wall[y][x] = ramp_pick(v, x, y, [0.3, 0.55, 0.8], 'K1ml', 0.08)
            reveal.add((x, y))
    for y in range(wy1, wy1 + 12):                                    # the sill, moonlit on top, chipped
        for x in range(wx0 - 14, wx1 + 14):
            top = y < wy1 + 4 - (1 if speck(x // 3, 0, 83) > 0.8 else 0)
            v = (1.2 if top else 0.55) - abs(x - lx) / 190 + (speck(x, y, 84) - 0.5) * 0.25
            wall[y][x] = ramp_pick(v, x, y, [0.2, 0.42, 0.66, 0.92], 'K1ml3', 0.06)
            reveal.add((x, y))
        if y == wy1 + 11:
            for x in range(wx0 - 14, wx1 + 14):
                wall[y][x] = 'K'
    props = grid(SW, SH)                                              # a carved boat on a shelf
    for x in range(64, 150):
        props[86][x] = 'U'; props[87][x] = 'u'; props[88][x] = 'u'
    for x in (72, 140):
        for y in range(89, 95):
            props[y][x] = 'u'; props[y][x + 1] = 'u'
    film.poly(props, [(80, 78), (128, 78), (122, 85), (88, 85)], 'U')                 # the hull
    for x in range(81, 128):
        props[78][x] = 'n'
    for y in range(46, 78):                                           # the mast, two sails
        props[y][103] = 'U'
    film.poly(props, [(104, 48), (104, 75), (124, 75)], '4')
    film.poly(props, [(102, 54), (102, 75), (86, 75)], '4')
    pmask = [r[:] for r in props]
    props = against_sun(props, lx, {'U': ('U', 'u'), 'n': ('U', 'u'), 'u': ('u', 'K'), '4': ('3', '2')},
                        rim='3l', depth=5)
    folds(props, pmask, [('4', [(111, 58), (112, 72)]), ('4', [(95, 62), (94, 72)])],
          {'4': ('2', '3')}, lx, rim='3l')
    for y in range(SH):
        for x in range(SW):
            if props[y][x] != '.':
                wall[y][x] = props[y][x]
    view = grid(SW, SH)                                               # the night outside: sky and moon
    skyn = PNoise(SW, 30, 85)
    for y in range(wy0, hz):
        for x in range(wx0, wx1):
            dm = math.hypot(x - mx, y - my)
            v = (y - wy0) / (hz - wy0) * 0.45 + (skyn(x, y * 2) - 0.5) * 0.3 + max(0.0, 1 - dm / 30) * 0.55
            c = ramp_pick(v, x, y, [0.38, 0.66, 0.88], 'bBl3', 0.06)
            for cy_, x0_, x1_, seed in ((42, 200, 262, 1), (49, 232, 300, 2), (55, 204, 250, 3)):
                if abs(y - cy_) < 2 and x0_ < x < x1_ and speck(x // 4, y, 86 + seed) > 0.25:
                    c = '3' if y < cy_ else 'l'                       # thin clouds, lit from above
            if dm < mr:
                c = 'W' if math.hypot(x - mx + 2, y - my + 2) < mr - 3 else '5'
                if speck(x, y, 87) > 0.8 and dm < mr - 1.5:
                    c = '4'
            elif dm < mr + 1:
                c = '4'
            view[y][x] = c
    sea = scenery.sea_dashes(wx1 - wx0, wy1 - hz, 86, 'b', 'B', 'l', frames=3,
                             glint=(mx - wx0, 2, 9), glint_keys='54', far='B')
    stars = star_frames(wx1 - wx0, hz - wy0 - 3, 87, 30)
    for _, g in stars:
        for y in range(len(g)):
            for x in range(len(g[0])):
                if math.hypot(x + wx0 - mx, y + wy0 - my) < mr + 7 or view[y + wy0][x + wx0] in 'l3':
                    g[y][x] = '.'
    ks = (0, 1, 2, 3, 3, 2, 1)
    flash = []
    bx, by = ex - wx0, hz - wy0
    for i, k in enumerate(ks):                                        # the green light, out of the sea
        f = grid(wx1 - wx0, wy1 - wy0)
        r = random.Random(90 + i)
        if k:
            tall = (0, 8, 18, 30)[k]
            for y in range(wy1 - wy0):
                for x in range(wx1 - wx0):
                    dx, up = x - bx, by - y
                    if up >= 0:
                        if up < tall and abs(dx) <= k * 0.9 * (1 - up / tall) + 0.6:
                            f[y][x] = 'D' if abs(dx) < k * 0.35 and k > 1 else 'T'
                            continue
                        d = abs(dx) / (6 + k * 9)
                        if up < 1 + k and d < 1 and bayer(x, y) < (1 - d) * (0.3 + 0.2 * k) - up * 0.12:
                            f[y][x] = 'T' if d < 0.25 and k == 3 else 't'     # haze on the horizon
                    else:                                             # and its light on the water
                        down = -up
                        if down < 4 + k * 6 and abs(dx) <= k + (down // 3) % 2 and speck(x, y // 2, 88 + i) < 0.75 - down / (8 + k * 7):
                            f[y][x] = 'T' if down < 4 else 't'
            for _ in range(k * 3):
                put(f, bx + r.randint(-k * 3, k * 3), by - r.randint(2, tall + 6), 'D')
        flash.append((f'f{i}', f))
    frame_ = grid(SW, SH)                                             # oak mullions, a cross, dark against the night
    grain = PNoise(SW, 5, 91)
    for y in range(wy0, wy1):
        for x in range(wx0, wx1):
            vbar = abs(x - (wx0 + wx1) // 2) < 2
            hbar = abs(y - 52) < 2
            edge = x < wx0 + 3 or x >= wx1 - 3 or y < wy0 + 3
            if vbar or hbar or edge:
                v = 0.5 + (grain(x * (3 if hbar else 1), y * (1 if hbar else 3)) - 0.5) * 0.6
                c = ramp_pick(v, x, y, [0.45], 'Ku', 0.06)
                if (hbar and y == 50) or (edge and y == wy0 + 2 and not vbar):
                    c = 'm'                                           # a line of moonlight on the top edges
                frame_[y][x] = c

    fe, hem = 162, 194                                                # the quilt's front edge, its hem
    def moon(x, y):
        dx, dy = lx - x, 84 - y
        d = math.hypot(dx, dy * 1.4) or 1
        return (dx / d * 0.75, -0.62, 0.42), max(0.3, 0.95 - d / 260)
    beds = []
    for b in (0, 1):                                                  # out and in: he breathes
        g = grid(SW, SH)
        for y in range(118, 208):                                     # the posts and the rail, oak
            for x in (46, 47, 48, 49, 50, 318, 319, 320, 321, 322):
                if (x < 60 and y > 122) or x > 300:
                    g[y][x] = 'U'
        for x0_, y0_ in ((48, 120), (320, 116)):
            film.blob(g, x0_, y0_, 4, 3.5, 'UUU')
        for y in range(hem - 2, hem + 8):
            for x in range(50, 318):
                g[y][x] = 'U'
        for y in range(148, fe + 1):                                  # the sheet under the pillow
            for x in range(240, 318):
                g[y][x] = '4'
        for y in range(fe + 1, hem - 2):                              # its side, hanging down
            for x in range(52, 318):
                g[y][x] = 'b' if (x // 13 + (y - fe) // 11) % 2 else 'p'
                if (x % 13 == 0 or (y - fe) % 11 == 0) and (x + y) % 2:
                    g[y][x] = 'm'                                     # the quilting stitches
        for x in range(52, 318):
            g[hem - 3][x] = 'u'; g[hem - 4][x] = 'u'
        mask = [r[:] for r in g]
        g = against_sun(g, lx, {'B': ('B', 'b'), 'P': ('P', 'p'), 'b': ('b', 'b'), 'p': ('p', 'p'),
                                '4': ('3', '2'), 'n': ('u', 'u'), 'm': ('m', 'm'), 'U': ('U', 'u'), 'u': ('u', 'K'),
                                'w': ('w', 'x'), 'k': ('s', 'k')},
                        rim='3l', depth=8)
        creases = [('bp', [(x, fe + 2), (x + 2, hem - 5)]) for x in (82, 131, 177, 226, 281)]
        folds(g, mask, creases, {'B': ('b', 'B'), 'P': ('p', 'P'), 'b': ('K', 'B'), 'p': ('K', 'P'),
                                 'n': ('K', 'U'), '4': ('2', '3'), 'w': ('x', 'W')}, lx, rim='3l')
        asleep(moon, b).draw(g)
        beds.append((f'f{b}', g))
    for y in range(206, SH):                                          # the floor, boards in the dark
        for x in range(SW):
            wall[y][x] = 'K' if (x + (y - 206) * 3) % 23 and speck(x, y, 92) > 0.1 else '1'
    beam = []                                                         # the moonbeam in the air, dust drifting in it
    r = random.Random(94)
    motes = [(r.uniform(0, 1), r.uniform(0, 1), r.uniform(0.3, 1)) for _ in range(16)]
    def in_beam(x, y):
        t = (y - (wy1 + 4)) / (140 - (wy1 + 4))
        x0_ = wx0 + 6 + t * 30
        x1_ = wx1 - 4 + t * 20
        return 0 <= t <= 1 and x0_ <= x <= x1_, t
    for f in range(6):
        g = grid(SW, SH)
        for y in range(wy1 + 4, 141):
            for x in range(wx0, wx1 + 24):
                ok, t = in_beam(x, y)
                if ok and beds[0][1][y][x] == '.' and bayer(x, y) < 0.1 * (1 - t) + 0.02 and speck(x // 3, y // 5, 95) > 0.35:
                    g[y][x] = 'l'
        for mx_, my_, sp in motes:
            y = int(wy1 + 6 + ((my_ + f * sp * 0.03) % 1) * 34)
            x = int(wx0 + 10 + mx_ * 100 + (y - wy1) * 0.7 + math.sin(f + mx_ * 6) * 1.5)
            if in_beam(x, y)[0] and beds[0][1][y][x] == '.':
                g[y][x] = '3' if sp > 0.7 else 'l'
        beam.append((f'f{f}', g))
    wash = []                                                         # the green light, come in over the sill
    for i, k in enumerate(ks):
        g = grid(SW, SH)
        if k:
            for y in range(SH):
                for x in range(SW):
                    if wx0 <= x < wx1 and wy0 <= y < wy1:
                        continue
                    a, b_ = beds[0][1][y][x], beds[1][1][y][x]
                    if a != '.' and a != b_:
                        continue
                    if a != '.':
                        if a in 'bpmuK1':
                            continue                                  # only what the moon already lights
                        c, weight = a, 0.7
                    elif frame_[y][x] != '.':
                        c, weight = frame_[y][x], 0.9
                    else:
                        c, weight = wall[y][x], 0.85 if (x, y) in reveal else 0.0
                    if c == 'K':
                        continue
                    d = math.hypot(x - ex, (y - hz) * 1.1) / (100 + 45 * k)
                    if d < 1 and bayer(x, y) < (1 - d) * 0.32 * k * weight:
                        g[y][x] = 'T' if c in '345lUWBv' and d < 0.4 else 't'
        wash.append((f'f{i}', g))
    layers = [dict(sprite='story_night_wall'),
              dict(sprite='story_night_view'),
              dict(sprite='story_night_stars', x=wx0, y=wy0, frame_ms=700),
              dict(sprite='story_night_sea', x=wx0, y=hz, frame_ms=420),
              dict(sprite='story_night_flash', x=wx0, y=wy0, frame_ms=150, pause_ms=5600),
              dict(sprite='story_night_frame'),
              dict(sprite='story_night_bed', frame_ms=1700),
              dict(sprite='story_night_beam', frame_ms=520),
              dict(sprite='story_night_wash', frame_ms=150, pause_ms=5600)]
    sprites = [('story_night_wall', SW, SH, [('base', wall)]),
               ('story_night_view', SW, SH, [('base', view)]),
               ('story_night_stars', wx1 - wx0, hz - wy0 - 3, stars),
               ('story_night_sea', wx1 - wx0, wy1 - hz, sea),
               ('story_night_flash', wx1 - wx0, wy1 - wy0, flash),
               ('story_night_frame', SW, SH, [('base', frame_)]),
               ('story_night_bed', SW, SH, beds),
               ('story_night_beam', SW, SH, beam),
               ('story_night_wash', SW, SH, wash)]
    return layers, sprites


def morning():
    """ST9, the morning after. Sober. We stand behind the hero in the doorway of the round room,
    framed by the door posts, gouged; dawn comes in low through the cracked window across the
    room and lays a long patch of light on the boards. In it: the table on its side, a chair on
    its back, crockery in pieces, Gran on the floor seen from behind, her shawl, her hand out in
    the light; beyond the chair, a man's boots. Nothing graphic, no face on the floor. Dust drifts in the
    light, the torn curtain stirs in the draught; he does not move."""
    sx, sy = 292, 88                                                  # the low sun, in the window
    wx0, wy0, wx1, wy1 = 262, 30, 322, 104                            # the window
    fl = 128                                                          # where the wall meets the floor
    wall = plaster_wall(SW, SH, sx, sy - 10, 71, corners=((wx0 - 8, wy0 - 6, -1), (wx1 + 7, wy1 + 9, 1)),
                        ramp='KK12x', reach=150)
    for y in range(wy0 - 7, wy1 + 9):                                 # the reveal and the sill, warm in the light
        for x in range(wx0 - 7, wx1 + 7):
            if wx0 <= x < wx1 and wy0 <= y < wy1:
                continue
            v = 1.05 - math.hypot(x - sx, y - sy) / 130 + (speck(x // 2, y // 2, 72) - 0.5) * 0.25
            if y >= wy1 + 3:
                v -= 0.25
            wall[y][x] = ramp_pick(v, x, y, [0.25, 0.5, 0.78], 'K12x', 0.07)
    for y in range(wy0, wy1):                                         # dawn outside: sky, sun, the sea
        for x in range(wx0, wx1):
            if y < 92:
                v = (y - wy0) / (92 - wy0) + max(0.0, 1 - math.hypot(x - sx, (y - sy) * 1.5) / 26) * 0.5
                c = ramp_pick(v, x, y, [0.3, 0.6, 0.85, 1.05], 'PvqOL', 0.06)
                if math.hypot(x - sx, y - sy) < 5:
                    c = 'W' if math.hypot(x - sx, y - sy) < 3.5 else 'L'
            else:
                c = 'a' if speck(x // 3, y, 73) > 0.3 else 'A'
                if abs(x - sx) < 3 + (y - 92) // 2 and speck(x, y, 74) > 0.5:
                    c = 'L' if speck(x, y, 75) > 0.5 else 'O'
            wall[y][x] = c
    for y in range(wy0, wy1):                                         # the frame, a cross, the glass cracked
        for x in range(wx0, wx1):
            if abs(x - (wx0 + wx1) // 2) < 2 or abs(y - 66) < 2 or x < wx0 + 2 or x >= wx1 - 2 or y < wy0 + 2:
                wall[y][x] = 'u' if speck(x, y // 3, 76) > 0.3 else 'K'
    for a in (0.3, 1.2, 2.0, 2.9, 4.1, 5.3):                          # a star of cracks in the upper pane
        for k in range(3, 14):
            x, y = int(wx0 + 14 + math.cos(a) * k), int(wy0 + 18 + math.sin(a) * k * 0.9)
            if wx0 + 2 <= x < wx1 - 2 and wy0 + 2 <= y < 64 and abs(x - (wx0 + wx1) // 2) >= 2:
                wall[y][x] = '5'
    vx, vy = 192, 40                                                  # the floor, boards toward us
    for y in range(fl, SH):
        for x in range(SW):
            u = (x - vx) / (y - vy)
            board = math.floor(u * 9)
            seam = abs(u * 9 - round(u * 9)) < 0.05 + (y - fl) / 3000
            v = 0.75 - (y - fl) / 160 - abs(x - 220) / 500 + (speck(board, y // 6, 77) - 0.5) * 0.2
            c = 'K' if seam else ramp_pick(v, x, y, [0.25, 0.5], 'KuU', 0.06)
            wall[y][x] = c
    for x in range(SW):
        wall[fl][x] = 'K'
    def lit_floor(x, y):
        """The long patch the window lays on the floor."""
        if y < fl + 2:
            return 0.0
        t = (y - fl) / 40
        x0_, x1_ = wx0 - 10 - t * 120, wx1 - 6 - t * 70
        if not x0_ < x < x1_:
            return 0.0
        return max(0.0, 1 - t * 0.7) * min(1.0, (x - x0_) / 8, (x1_ - x) / 8)
    for y in range(fl + 1, SH):
        for x in range(SW):
            k = lit_floor(x, y)
            if k and bayer(x, y) < k * 0.85:
                wall[y][x] = {'K': 'u', 'u': 'n', 'U': 'X'}.get(wall[y][x], wall[y][x])
                if k > 0.6 and bayer(x, y) < (k - 0.6) and wall[y][x] == 'X':
                    wall[y][x] = 'Z'
    def dawn(x, y):
        dx, dy = sx - x, sy - y
        d = math.hypot(dx, dy) or 1
        return (dx / d * 0.93, dy / d * 0.93, 0.37), max(0.35, 1.0 - d / 330)
    things = grid(SW, SH)
    wreck(dawn).draw(things)
    mask = things
    for y in range(SH):                                               # their shade on the boards, away from the sun
        for x in range(SW):
            if things[y][x] == '.' and wall[y][x] in 'uUnXZ' and y > fl:
                for d in range(1, 14):
                    if 0 <= x + d < SW and mask[y - d // 4][x + d] != '.' and bayer(x, y) < 0.8 - d / 18:
                        wall[y][x] = {'u': 'K', 'U': 'u', 'n': 'U', 'X': 'n', 'Z': 'X'}[wall[y][x]]
                        break
    hero = grid(SW, SH)                                               # the hero in the doorway, from behind
    in_the_doorway(lambda x, y: ((0.95, 0.02, 0.31), 0.66)).draw(hero)   # the window reaches his right side
    door = grid(SW, SH)                                               # the door posts round us, gouged
    grain = PNoise(SW, 6, 79)
    for y in range(SH):
        for x in range(SW):
            post = x < 26 or x >= 358
            if not (post or y < 14):
                continue
            g_ = grain(x * 4, y * 0.35) if post and y >= 14 else grain(x * 0.35, y * 4)
            v = 0.3 + (g_ - 0.5) * 0.5
            inner = (x in (24, 25) or x in (358, 359)) and y >= 14 or (y in (12, 13) and 24 <= x < 360)
            if inner:
                v += 0.45 if x >= 358 else 0.25                       # the edges the room's light touches
            door[y][x] = ramp_pick(v, x, y, [0.35, 0.62], 'KuU', 0.05)
    for k in range(3):                                                # three gouges down the right post
        for y in range(64 + k * 5, 116 + k * 4):
            x = 359 + k * 4 + (y - 64) // 16
            door[y][x] = 'K'; door[y][x + 1] = 'n' if y % 3 else 'U'
    motes, curtain = [], []
    r = random.Random(80)
    dust = [(r.uniform(0, 1), r.uniform(0, 1), r.uniform(0.4, 1)) for _ in range(22)]
    for f in range(6):                                                # dust in the low light
        g = grid(SW, SH)
        for a, b_, sp in dust:
            t = (b_ + f * 0.025 * sp) % 1
            y = int(wy0 + 10 + t * 70 + a * 30)
            x = int(wx0 - 12 - (y - wy0) * 1.3 + a * 40 + math.sin(f + a * 7) * 1.5)
            if 0 <= x < SW and 0 <= y < SH and things[y][x] == '.' and hero[y][x] == '.':
                g[y][x] = 'L' if sp > 0.75 else 'O'
        motes.append((f'f{f}', g))
    for f in range(4):                                                # the torn curtain, stirring
        g = grid(SW, SH)
        for y in range(wy0 - 4, wy1 - 6):
            t = (y - wy0) / (wy1 - wy0)
            sway = math.sin(f * math.pi / 2 + t * 3) * t * 3
            width = 9 - t * 4 + (2 if speck(0, y // 3, 81) > 0.7 else 0)
            for x in range(int(wx0 - 4 + sway), int(wx0 - 4 + sway + width)):
                edge = x >= int(wx0 - 4 + sway + width) - 2
                g[y][x] = 'w' if edge else ('x' if (x + y // 4) % 3 else '2')
        curtain.append((f'f{f}', g))
    layers = [dict(sprite='story_morning_room'),
              dict(sprite='story_morning_curtain', frame_ms=420),
              dict(sprite='story_morning_things'),
              dict(sprite='story_morning_dust', frame_ms=480),
              dict(sprite='story_morning_hero'),
              dict(sprite='story_morning_door')]
    sprites = [('story_morning_room', SW, SH, [('base', wall)]),
               ('story_morning_curtain', SW, SH, curtain),
               ('story_morning_things', SW, SH, [('base', things)]),
               ('story_morning_dust', SW, SH, motes),
               ('story_morning_hero', SW, SH, [('base', hero)]),
               ('story_morning_door', SW, SH, [('base', door)])]
    return layers, sprites


def vgrad(g, y0, y1, keys, x0=0, x1=None, dither=0.05):
    """A vertical ramp through `keys`, dithered at each step."""
    x1 = len(g[0]) if x1 is None else x1
    stops = [(i + 1) / len(keys) for i in range(len(keys) - 1)]
    for y in range(y0, y1):
        v = (y - y0) / max(1, y1 - y0 - 1)
        for x in range(x0, x1):
            put(g, x, y, ramp_pick(v, x, y, stops, keys, dither))


def clouds(g, y0, y1, seed, keys='5W', shade='4', cover=0.56, scale=24):
    """Soft heaped clouds between y0 and y1, wrapping across the width."""
    n = PNoise(len(g[0]), scale, seed)
    m = PNoise(len(g[0]), scale // 3, seed + 1)
    for y in range(y0, y1):
        t = (y - y0) / max(1, y1 - y0)
        for x in range(len(g[0])):
            v = n(x, y * 2.2) * 0.75 + m(x, y * 2) * 0.25 - abs(t - 0.55) * 0.5
            if v > cover:
                top = n(x, (y - 2) * 2.2) * 0.75 + m(x, (y - 2) * 2) * 0.25 - abs(t - 0.6) * 0.5 <= cover
                c = keys[1] if top else keys[0]
                if v < cover + 0.03 and bayer(x, y) < 0.5:
                    c = shade
                elif t > 0.7 and v < cover + 0.08:
                    c = shade
                put(g, x, y, c)


def sea_frames(w, h, n, seed, deep='a', mid='A', light='d', glint='D', band=None):
    """A sea seen from above the horizon: streaks of light that thicken toward the viewer and
    slide sideways frame by frame, looping."""
    nz = PNoise(w, 16, seed)
    out = []
    for f in range(n):
        g = grid(w, h, deep)
        for y in range(h):
            t = y / max(1, h - 1)
            rowlen = 2 + int(t * 9)
            shift = f * w // (n * 8) * (1 if y % 2 else -1)
            for x in range(w):
                v = nz((x + shift) / (1 + t * 2), y * 3.1)
                s = speck((x + shift) // rowlen, y, seed)
                if v > 0.64 and s > 0.62 + t * 0.12:
                    g[y][x] = light if v > 0.7 and s > 0.85 else mid
                elif s > 0.97 - t * 0.04 and v > 0.45:
                    g[y][x] = mid
                if v > 0.74 and s > 0.93:
                    g[y][x] = glint
            if band and y < len(band):
                for x in range(w):
                    if g[y][x] == deep and bayer(x, y) < band[y]:
                        g[y][x] = mid
        out.append((f'f{f}', g))
    return out


DAWN = 'bBlvq6O'


DAY = 'BBcccCC'


def sky_sea(hz, keys=DAY, sea=('a', 'A', 'd', 'D'), seed=5):
    """The opaque back of an outdoor frame and its moving sea."""
    g = grid(SW, SH, sea[0])
    vgrad(g, 0, hz, keys, dither=0.06)
    for x in range(SW):
        put(g, x, hz - 1, keys[-1] if bayer(x, 0) < 0.5 else g[hz - 2][x])
    return g, sea_frames(SW, SEA_H, 3, 5, *sea)


def big_boat(g, x0, y0, length, mast=True, tilt=0.0):
    """Grandfather's boat side on, bow to the right, large; backlit from the right. The hull is
    the boathouse's: oak, a light gunwale and the red band under it."""
    def hull_y(x):
        u = (x - x0) / length
        return y0 + 2 + int(tilt * (x - x0))                          # the gunwale
    for x in range(x0, x0 + length):
        u = (x - x0) / length
        top = hull_y(x) - int(8 * max(0, u - 0.8) ** 1.5 * 6)          # the bow sweeps up
        depth = int(34 * math.sin(math.pi * min(1, 0.12 + u * 0.95)) ** 0.6)
        bottom = top + max(6, depth)
        for y in range(top, bottom):
            k = (y - top) % 7
            c = 'u' if k == 0 else 'U'
            if y - top < 2:
                c = 'X' if y == top else 'n'                          # the gunwale, catching the light
            elif y - top < 5:
                c = 'R' if y - top < 4 else 'r'                       # the red band, as in the boathouse
            if y > bottom - 4:
                c = 'u'
            put(g, x, y, c)
    if mast:
        mx = x0 + int(length * 0.55)
        fill(g, mx, y0 - 58, mx + 3, y0 + 2, 'u')
        fill(g, x0 + 30, y0 - 12, mx + 2, y0 - 9, 'u')                # the boom, the sail furled on it
        for x in range(x0 + 32, mx):
            for y in range(y0 - 17, y0 - 11):
                put(g, x, y, '4' if (x + y) % 5 else '3')
        line(g, mx + 1, y0 - 58, x0 + length - 4, y0 - 4, '1')       # a stay to the bow


def hull(g, x0, keel, length, depth=30, slope=0.0, sun=1, inside=5):
    """Grandfather's boat side on, bow to the right, with volume: four clinker strakes that run
    from the transom and close in at the stem, each with a dark lap under the one above; the
    gunwale cap catching the light, a shadow under its lip, the red band, the planks turning
    under into shade, the end toward the low sun warmer, and over the near gunwale the inside
    of the far side with its thwarts, `inside` pixels at most. Drawn level, then leaned by `slope` so the strakes stay
    clean. `keel` is the keel's y at the transom; the sun is to the right (`sun` 1) or the left
    (-1). Returns {x: (top, bottom)} for the water and the sand."""
    cols = {}
    for x in range(x0, x0 + length):
        u = (x - x0) / length
        lean = math.floor(slope * (x - x0) + 0.5)                   # whole pixels: no gaps between columns
        top = keel - depth + 3 * math.sin(math.pi * u) - 10 * max(0, (u - 0.72) / 0.28) ** 2
        bot = keel - (3 * (1 - u / 0.12) if u < 0.12 else 0)
        if u > 0.6:
            bot -= (bot - top - 2) * ((u - 0.6) / 0.4) ** 1.7          # the forefoot rising to the stem
        top, bot = round(top), round(bot)
        cols[x] = (top + lean, bot + lean)
        warm = max(0.0, (u if sun > 0 else 1 - u) - 0.5) / 0.5        # the end turned to the sun
        span = max(4, bot - top - 7)
        for j in range(bot - top + 1):
            y = top + j + lean
            if j == 0:
                c = 'O' if warm > 0.3 and speck(x, 0, 3) > 0.4 else 'n'   # the gunwale cap
            elif j == 1:
                c = 'U'
            elif j == 2:
                c = 'K'                                               # the shadow under its lip
            elif j <= 5:
                c = 'R' if j < 5 else 'r'
                if j == 3 and warm > 0.2 and bayer(x, j) < warm:
                    c = 'o'
            else:
                v = (j - 6) / span
                k = min(3, int(v * 4))
                first = int(k * span / 4) + 6 == j
                c = 'UUuu'[k]
                if k == 2 and bayer(x, j) < 0.5:
                    c = 'U'
                if k == 3 and bayer(x, j) < 0.4 + (v - 0.75) * 2:
                    c = 'K'                                           # turning under, into shade
                if c == 'U' and bayer(x, j) < warm * 0.8:
                    c = 'n'                                           # the low sun on the planks
                if first and k:
                    c = 'u' if k < 3 else 'K'                         # the lap of the strake above
                elif int((k + 1) * span / 4) + 5 == j and k < 2 and speck(x // 2, k, 9) > 0.5:
                    c = 'O' if warm > 0.5 else 'n'                    # a strake's lower edge, lit
                elif speck(x // 4, j, 11) > 0.985:
                    c = 'u'                                           # a nail, the grain
            put(g, x, y, c)
        if u < 0.012:
            for j in range(1, bot - top + 1):
                put(g, x, top + j + lean, 'u' if sun > 0 else 'n')   # the transom's edge
        if 0.03 < u < 0.97:                                           # the far side, inside, over the gunwale
            hi = int(inside * math.sin(math.pi * u) ** 0.7)
            for k in range(1, hi + 1):
                c = 'n' if k == hi else 'u' if k < hi - 1 else 'U'
                if k < hi and any(abs(u - t) < 0.018 for t in (0.3, 0.55)):
                    c = 'n' if k == hi - 1 else 'U'                   # a thwart
                put(g, x, top + lean - k, c)
    for y in range(SH):                                               # the stem's edge, lit or dark
        xs = [x for x, (t, b) in cols.items() if t <= y <= b and x > x0 + length * 0.6]
        if xs:
            put(g, max(xs), y, ('O' if speck(0, y, 4) > 0.3 else 'L') if sun > 0 else 'u')
    return cols


SLIP = 0.14                                                           # the slip's fall, per pixel


def pushing(light, at, stern, drive):
    """The hero putting the whole body into the boat: ankle, hips and shoulders in one line behind
    two almost straight arms, the palms flat on the transom at the height of the chest, the front
    knee driven under the body, the head low between the shoulders. `at(x)` is the top of the
    boards, `stern` the transom's (x, top), `drive` how far the hips have gone forward."""
    m = HERO_GROWN
    p = Figure(light, fill=(0.1, -0.9, 0.45), ambient=0.17, soft=0.42)
    bx, top = stern
    back = (64, at(64) - 3.6)                                         # the ankles stay where they are dug in
    foot, bone = 109, 17.5
    front = (foot, at(foot) - 4)
    sx, sy = 118.2 + drive, 89.6 + drive * 0.2                        # the shoulders lead, the hips stay on the line
    lx, ly = sx - 71, sy - at(71) + 4.4
    n = math.hypot(lx, ly)
    ux, uy = lx / n, ly / n
    hx, hy = sx - ux * m['torso'], sy - uy * m['torso']
    on = lambda f, s: (hx + ux * f + uy * s, hy + uy * f - ux * s)      # along the back from the hips, and out behind it
    # the far arm
    def arm(shoulder, wrist, bias, r, over=False):
        e = joint(shoulder, wrist, m['arm'], m['fore'], 1)
        wx, wy = wrist
        p.part(limb([(wx, wy, 1.9), (wx + 1.8, wy - 1, 2.1), (wx + 2.4, wy - (1.4 if over else 3.2), 1.8)]), HERO_SKIN_DAWN, bias=bias)   # the open palm
        if over:                                                      # the fingers over the gunwale
            for k in range(3):
                p.part(limb([(wx + 2.4, wy - 2.4 + k * 0.6, 1.1), (wx + 5.6 - k * 0.4, wy - 1.6 + k * 1.1, 0.9)]), HERO_SKIN_DAWN, cast=1, bias=bias)
        for k in range(0 if over else 3):                             # or up the wood
            p.part(limb([(wx + 1.4 + k * 1.1, wy - 3, 0.9), (wx + 1.6 + k * 1.1, wy - 6.4 + abs(k - 1) * 0.8, 0.7)]), HERO_SKIN_DAWN, cast=0, bias=bias)
        if not over:
            p.part(limb([(wx + 0.8, wy - 1.6, 1), (wx - 0.4, wy - 3.8, 0.8)]), HERO_SKIN_DAWN, cast=0, bias=bias)      # the thumb
        ax_, ay_ = (e[0] - shoulder[0]) / m['arm'], (e[1] - shoulder[1]) / m['arm']
        p.part(jointed(shoulder, e, (wx - 0.6, wy + 0.2), r), HERO_TOP,
               [([(e[0] - 4, e[1] + 1), (e[0], e[1] - 0.6), (e[0] + 3, e[1] - 4)], 1, -1.7), ([(e[0] - 2, e[1] + 4), (e[0] + 2, e[1] + 1)], 0.9, -1.2),
                ([(wx - 2.6, wy - 3), (wx - 2.6, wy + 3)], 0.7, -1.1), ([(shoulder[0] + ax_ * 6 - 3, shoulder[1] + ay_ * 6 + 1), (shoulder[0] + ax_ * 7 + 3, shoulder[1] + ay_ * 7 - 2)], 0.9, -1.2)], bias=bias, line=0.3)
    arm((sx - 0.4, sy - 3), (bx - 2.6, top + 0.2), -0.03, (4.4, 3.7, 3.1, 2.9, 2.2), over=True)
    # the front leg: the knee under the body, the foot flat
    a = (hx + 1, hy + 1)
    k = joint(a, front, bone, bone, -1)
    x, y = front
    p.part(shape([(x - 3.6, y - 1.4), (x + 2.4, y - 1.8), (x + 5, y + 1.4), (x + 8.6, at(x + 8) - 1), (x + 8.6, at(x + 8) + 1.4), (x - 3.6, at(x - 3) + 1.2)], 3), HERO_BOOT, bias=0.1)
    p.part(jointed(a, k, (x, y - 0.6), (6.6, 6, 4.7, 4.4, 3)), HERO_LEGS_DAWN,
           [([(k[0] - 6, k[1] + 3), (k[0] - 1, k[1]), (k[0] + 3, k[1] - 3)], 1, -1.4), ([(k[0] - 6, k[1] + 5), (k[0] - 1, k[1] + 4)], 0.9, -1.2), ([(x - 3, y - 4), (x + 4, y - 3.6)], 0.8, -1.1)], bias=-0.03)
    # the back leg, straight behind the push, on its toes
    a = (hx + 1.6, hy - 1.2)
    # a little longer than the far one: it is nearer, and the jumper's hem hides the top of it
    k = joint(a, back, m['thigh'] * 1.115, m['shin'] * 1.115, -1)
    x, y = back
    p.part(shape([(x - 5, y - 1.6), (x - 1, y - 3.4), (x + 3, y - 1), (x + 5, at(x + 5) - 2), (x + 7.6, at(x + 7) + 0.4), (x + 4, at(x + 4) + 1.6), (x, at(x) + 0.4), (x - 4.4, y + 2.4)], 3), HERO_BOOT,
           [([(x - 4, y + 1.6), (x + 1, at(x) - 0.8), (x + 6, at(x + 6) + 0.4)], 0.6, -1)], bias=0.36)
    p.part(jointed(a, k, (x, y - 0.6), (7.8, 6.6, 5, 4.9, 3.2)), HERO_LEGS_DAWN,
           [([(k[0] - 2, k[1] - 5), (k[0] - 1, k[1] - 1), (k[0] + 3, k[1] + 2)], 1.1, -1.9), ([(k[0] - 4, k[1] - 4), (k[0] - 3, k[1])], 0.9, -1.2), ([(k[0] + 1, k[1] + 4), (k[0] - 1, k[1] + 1)], 1.4, 1.6), ([(x + 0.4, y - 5), (x + 4, y - 1.4)], 0.8, -1.1),
            ([(hx + 4, hy + 7), (hx - 1, hy + 3), (hx - 6, hy + 1)], 1, -1.3)])
    # the back, one line with the leg, the jumper drawn from shoulder to hip
    p.part(shape([on(-5, 5.4), on(1, 7), on(9, 7), on(17, 8), on(22, 6.6), on(25.4, 2), on(24.6, -3), on(19, -7), on(10, -6.6), on(3, -6.4), on(-3, -6), on(-5.6, 0)], 7), HERO_TOP,
           [([on(20, -3), on(12, -1), on(3, 3)], 1.3, -1.9), ([on(17, -5.4), on(9, -4), on(1, -1)], 1.2, -1.7), ([on(20, 2), on(12, 3), on(5, 5)], 1.2, 1.4),
            ([on(-3.6, 6), on(-3, 0), on(-1.4, -6)], 0.8, -1.5)])
    # the head low between the shoulders, the face to the boat
    x, y = sx + 10.6, sy - 5.4
    p.part(limb([(sx + 2, sy - 2.6, 4), (x - 1.6, y + 1.6, 3.4)]), HERO_SKIN_DAWN)
    p.part(shape([(x + 1, y - 5.6), (x + 5, y - 4.4), (x + 6.6, y - 2), (x + 6, y - 0.4), (x + 8.2, y + 1.8), (x + 6.2, y + 2.8), (x + 6.2, y + 4), (x + 5, y + 6), (x + 2.4, y + 6.4), (x - 1.4, y + 4.4), (x - 3, y + 1),
                  (x - 2, y - 4)], 5), HERO_SKIN_DAWN)
    p.part(shape([(x + 6.4, y - 3.6), (x + 8, y - 5.6), (x + 5.6, y - 5.8), (x + 5.4, y - 8), (x + 2, y - 7.2), (x - 0.4, y - 9), (x - 2.4, y - 6.8), (x - 5.6, y - 7), (x - 5.6, y - 4), (x - 7.6, y - 2),
                  (x - 6, y + 0.4), (x - 6, y + 3), (x - 3.6, y + 2.6), (x - 2, y + 3.6), (x - 1.4, y + 0.8), (x + 0.6, y), (x + 1.4, y - 2.4), (x + 3.4, y - 4)], 4.5), HERO_HAIR,
           [([(x - 1, y - 5), (x - 4, y - 2), (x - 4.4, y + 2)], 0.8, -1.4), ([(x, y - 5), (x - 1, y - 2), (x - 2, y + 1)], 0.8, -1.4), ([(x + 1, y - 6), (x + 4, y - 5), (x + 6.4, y - 3)], 0.8, -1.3)])
    p.part(limb([(x - 0.6, y + 0.8, 1.2), (x - 0.4, y + 2.6, 0.9)]), HERO_SKIN_DAWN, cast=1)
    X, Y = round(x), round(y)
    for dx, dy, c in ((4, 0, 'K'), (5, 0, 'u'), (4, -1, 'k'), (5, -1, 'k'), (5, 4, 'k')):
        p.dab(X + dx, Y + dy, c)                                      # the eye, the brow drawn down, the mouth set
    arm((sx, sy + 0.4), (bx - 4, top + 8), 0, (5, 4.4, 3.6, 3.3, 2.5))
    return p


def launch():
    """ST11, the boat goes in. A side shot at dawn: the slip runs from the boathouse down the
    bank into the sea; the hero drives the whole body, from the toes to the palms, into the stern
    of his grandfather's boat, the stern still on the wet boards, the bow already in the water, the sun coming up ahead."""
    hz, sun = 84, (318, 84)
    g = grid(SW, SH, 'b')
    vgrad(g, 0, hz, 'pPvq6OL', dither=0.06)
    scenery.sun_glow(g, sun[0], sun[1] - 2, 12, keys='WLO6')
    sea = calm(sea_frames(SW, SEA_H, 3, 5, 'b', 'P', 'O', 'L'), hz, DUSK_CALM)
    glit = []
    for f in range(3):                                                # the sun's road on the water
        gl = grid(SW, SH - hz)
        for y in range(SH - hz):
            half = 5 + y // 2
            for x in range(sun[0] - half, sun[0] + half):
                if speck(x // 3, y, f + 20) > 0.74 and (y + f) % 2 == 0:
                    put(gl, x, y, 'L' if speck(x, y, f) > 0.5 else 'O')
        glit.append((f'f{f}', gl))
    slip = lambda x: 112 + SLIP * x                                   # the top of the boards
    wl = 136                                                          # the water's level
    xe = int((wl - 112) / SLIP)                                       # where the boards go under
    land = grid(SW, SH)
    back, _ = scenery.rocks_textured(SW, SH, [(26, 18, 46, 120), (70, 64, 26, 120), (96, 92, 20, 124)], 33,
                                     light=(0.85, -0.5), ramp='Km123', rim='Oq', cool=COOL)
    bank, _ = scenery.rocks_textured(SW, SH, [(30, 118, 52, SH), (98, 124, 40, 196), (150, 130, 34, 176),
                                              (188, 136, 22, 160), (60, 150, 34, SH), (126, 160, 22, 200)], 47,
                                     light=(0.85, -0.5), ramp='Km123', water_y=lambda x: wl + 4, rim='Oq', cool=COOL)
    for src in (back, bank):
        for y, r in enumerate(src):
            for x, c in enumerate(r):
                if c != '.':
                    land[y][x] = c
    for y in range(14, 124):                                          # the boathouse: weathered boards, the door open
        for x in range(0, 46):
            k = x % 6
            c = 'K' if k == 0 else 'U' if k == 5 and speck(x, y // 4, 6) > 0.3 else 'u'
            if speck(x // 6, y // 9, 7) > 0.85 and k:
                c = 'U'                                               # a knot, a lighter board
            if x > 40 and k and speck(x, y, 8) > 0.4:
                c = 'q' if speck(x, y, 9) > 0.5 else 'n'              # the corner the sun reaches
            if 6 <= x < 38 and y >= 64:
                c = 'u' if y < 67 or x < 8 else 'K'                   # the dark inside
            land[y][x] = c
    fill(land, 0, 10, 50, 15, 'u'); fill(land, 0, 9, 50, 10, 'n')     # the eave
    fill(land, 4, 60, 40, 64, 'U'); fill(land, 4, 60, 40, 61, 'n')    # the lintel
    for x in range(0, xe + 46):                                       # the slip: planks across, wet, the beam under
        t = int(slip(x))
        under = x >= xe
        for y in range(t, t + 9):
            d = y - t
            if d < 5:
                c = 'u' if x % 5 == 0 else ('n' if d == 0 else 'U')
                if d == 0 and x > 60 and speck(x, 0, 12) > 0.55:
                    c = 'q' if speck(x, 1, 12) > 0.4 else 'O'         # the sun on the wet boards
            else:
                c = 'K' if d > 6 else 'u'
            if under:
                fade = (x - xe) / 46
                if bayer(x, y) < 0.45 + fade * 0.55:
                    continue
                c = {'n': 'P', 'U': 'P', 'q': 'P', 'O': 'P'}.get(c, 'b')
            put(land, x, y, c)
        if x % 24 == 12 and not under:                                # posts down to the rocks
            for y in range(t + 9, min(SH, t + 30)):
                if land[y][x] in 'Km123mOq' or y < t + 14:
                    put(land, x, y, 'u'); put(land, x + 1, y, 'K')
    hero, splash = [], []
    for f, push in enumerate((0, 1, 2, 1)):
        h = grid(SW, SH)
        bx = 140 + push // 2
        cols = hull(h, bx, int(slip(bx)) - 1, 168, depth=30, slope=SLIP, sun=1)
        def dawn(x, y):                                               # the low sun ahead, a little behind the figure
            return (0.93, -0.1, 0.34), 0.72
        st, sb = cols[bx]
        h = film.ink(h, 'K')
        for foot, w in ((62, 5), (113, 9)):                           # the shadow of each boot on the wet boards
            for x in range(foot - w - 5, foot + w - 3):
                for y in range(round(slip(x)), round(slip(x)) + 3):
                    if bayer(x, y) < 1.1 - abs(x - foot + 4) / w * 0.5:
                        put(h, x, y, 'u' if y == round(slip(x)) else 'K')
        hero_ = pushing(dawn, slip, (bx, st), (0, 0.6, 1.2, 0.6)[f])
        man = grid(SW, SH)
        hero_.draw(man)
        man = film.ink(man, 'K')
        for y in range(SH):
            for x in range(SW):
                put(h, x, y, man[y][x])
        sp = grid(SW, SH)                                             # the water around the hull
        wet = [x for x, (t, b) in cols.items() if t <= wl < b]
        stem = max(wet)
        for x, (t, b) in cols.items():
            if b <= wl:
                continue
            for y in range(wl + 1, b + 1):                            # the hull under the water, dark
                h[y][x] = '.'
                if bayer(x, y) < 0.8 - (y - wl) * 0.07:
                    put(sp, x, y, 'p' if (y + f) % 3 else 'b')
            for d in range(1, min(24, wl - t + 1)):                   # its reflection, broken by the swell
                y = wl + d
                c = h[wl - d][x]
                if c == '.' or (y + f) % 5 == 0 or speck(x // 3, y, f + 30) < d * 0.03:
                    continue
                put(sp, x + (1 if (y // 2 + f) % 3 == 0 else 0), y, film.DIM.get(c, c) if d > 2 else 'K')
            put(sp, x, wl, 'P' if (x + f * 2) % 5 else 'q')            # the water against the planks
            if speck(x, f, 40) > 0.5:
                put(sp, x, wl - 1, 'L' if speck(x, f, 41) > 0.5 else 'O')   # the sun along the waterline
        for k in range(22):                                           # the wave the bow pushes ahead
            x = stem - 3 + k
            crest = wl - max(0, 4 - k // 2) + ((k + f) % 3 == 0)
            for y in range(crest, wl + 2):
                c = 'W' if y == crest or (k < 8 and bayer(x, y) < 0.6) else 'L' if k < 12 else 'O'
                if k > 14 and (k + f + y) % 3 == 0:
                    continue
                put(sp, x, y, c)
            put(sp, x + 1, wl + 2, 'O' if (k + f) % 3 else 'P')
        for ring in range(3):                                         # rings spreading on the swell
            r_ = 10 + ring * 11 + f * 3
            for a in range(-70, 71, 2):
                x = stem + int(r_ * math.cos(math.radians(a)))
                y = wl + 2 + int(r_ * 0.22 * math.sin(math.radians(a)))
                if y > wl and (a // 4 + ring) % 3 and x > stem:
                    put(sp, x, y, 'O' if ring == 0 else 'P')
        hero.append((f'f{f}', h))
        splash.append((f'f{f}', sp))
    cl = grid(SW, 60)
    clouds(cl, 6, 44, 25, keys='q6', shade='v', cover=0.64)
    layers = [dict(sprite='story_launch_sky'),
              dict(sprite='story_launch_clouds', y=4, repeat_x=True, drift=-3),
              dict(sprite='story_launch_sea', y=hz, repeat_x=True, frame_ms=600),
              dict(sprite='story_launch_glitter', y=hz, frame_ms=300),
              dict(sprite='story_launch_land'),
              dict(sprite='story_launch_hero', frame_ms=380),
              dict(sprite='story_launch_splash', frame_ms=380),
              dict(sprite='story_gulls', y=14, repeat_x=True, drift=6, frame_ms=240)]
    sprites = [('story_launch_sky', SW, SH, [('base', g)]),
               ('story_launch_clouds', SW, 60, [('base', cl)]),
               ('story_launch_sea', SW, SEA_H, sea),
               ('story_launch_glitter', SW, SH - hz, calm(glit, hz, DUSK_CALM)),
               ('story_launch_land', SW, SH, [('base', land)]),
               ('story_launch_splash', SW, SH, splash),
               ('story_launch_hero', SW, SH, hero),
               ('story_gulls', SW, 40, gull_frames())]
    return layers, sprites


def depart():
    """ST11, the departure: the boat under a small sail on the open sea, heading east into the
    sunrise; Saltmere small behind it, the lighthouse dark. The hero sits upright at the helm, a hand on the
    tiller and one on the sheet, his face to the sun."""
    hz = 104
    g, sea = sky_sea(hz, DAWN, seed=12)
    sun = (300, hz)
    disc = grid(SW, SH)
    for x in range(260, 340):
        for y in range(hz - 22, hz):
            d = math.hypot(x - sun[0], (y - sun[1]) * 1.2)
            if d < 20:
                put(disc, x, y, 'L' if d < 15 else 'O')
    glit = []
    for f in range(3):                                                 # the sun's path on the water
        gl = grid(SW, SH - hz)
        for y in range(SH - hz):
            half = 4 + y // 3
            for x in range(sun[0] - half, sun[0] + half):
                if speck(x // 3, y, f + 20) > 0.78 and (y + f) % 2 == 0:
                    put(gl, x, y, 'L' if speck(x, y, f) > 0.5 else 'O')
        glit.append((f'f{f}', gl))
    far = grid(SW, SH)                                                 # Saltmere far behind, to the west
    for x in range(10, 82):
        top = int(hz - 7 * math.exp(-((x - 44) / 20) ** 2))
        for y in range(top, hz + 1):
            put(far, x, y, 'p' if y > top else 'P')
    fill(far, 40, hz - 17, 43, hz - 7, '3'); fill(far, 39, hz - 19, 44, hz - 17, 'p')
    cl = grid(SW, 60)
    clouds(cl, 8, 46, 29, keys='vq', shade='P', cover=0.64)
    ride = []
    for f in range(4):
        b = grid(SW, SH)
        dy = (0, 1, 2, 1)[f]
        gy = 124 + dy                                                 # the gunwale
        mx = 214
        flap = (0, 2, 3, 1)[f]
        film.poly(b, [(mx, 18 + dy), (mx, gy - 14), (86 - flap, gy - 14)],   # the sail, lit through by the sun
                  lambda x, y: 'v' if (x - mx + y) % 19 == 0 else '6' if x > mx - 30 else 'q')
        fill(b, mx, 14 + dy, mx + 3, gy, 'u')                          # mast and boom
        fill(b, 80, gy - 15, mx + 2, gy - 12, 'u')
        line(b, mx + 1, 14 + dy, 334, gy - 6, '1')
        film.rim(b, 1, 0, 'L', only='6')
        fist, hand = (80, gy - 7), (151, gy - 22)                                          # the hand on the tiller, and the one on the sheet
        line(b, hand[0] + 3, hand[1], 172, gy - 13, 'u'); line(b, hand[0] + 3, hand[1], hand[0] - 2, gy, '4')
        line(b, 36, gy - 2, fist[0], fist[1] + 1, 'u'); line(b, 36, gy - 1, fist[0], fist[1] + 2, 'U')
        glow = lambda x, y: ((0.93, -0.12, 0.34), 0.62)
        helmsman(glow, gy, flap, hand, fist).draw(b, warm_edge(glow))
        big_boat(b, 40, gy - 2, 300, mast=False)
        for x in range(44, 336):                                      # the hull's reflection on the water
            col = [y for y in range(SH) if b[y][x] != '.']
            if not col:
                continue
            y0 = max(col) + 1
            for y in range(y0, min(SH, y0 + 10)):
                if (x + y + dy) % 3 and speck(x // 3, y, f + 40) > 0.25 + (y - y0) * 0.06:
                    b[y][x] = 'u' if y < y0 + 3 else 'b'
        for k in range(14):                                           # the wake behind
            put(b, 36 - k * 3, gy + 26 + (k % 2) + dy, 'W' if k < 4 else 'D')
            put(b, 38 - k * 3, gy + 28 - (k % 3), 'q')
        ride.append((f'f{f}', film.ink(b, 'K')))
    layers = [dict(sprite='story_depart_sky', repeat_x=True),
              dict(sprite='story_depart_sun'),
              dict(sprite='story_depart_clouds', y=8, repeat_x=True, drift=-3),
              dict(sprite='story_depart_sea', y=hz, repeat_x=True, frame_ms=600),
              dict(sprite='story_depart_glitter', y=hz, frame_ms=300),
              dict(sprite='story_depart_far'),
              dict(sprite='story_depart_boat', frame_ms=450),
              dict(sprite='story_gulls', y=30, repeat_x=True, drift=-8, frame_ms=220)]
    sprites = [('story_depart_sky', SW, SH, [('base', g)]),
               ('story_depart_sun', SW, SH, [('base', disc)]),
               ('story_depart_clouds', SW, 60, [('base', cl)]),
               ('story_depart_sea', SW, SEA_H, calm(sea_frames(SW, SEA_H, 3, 5, 'b', 'P', 'O', 'L'), hz, DUSK_CALM)),
               ('story_depart_glitter', SW, SH - hz, calm(glit, hz, DUSK_CALM)),
               ('story_depart_far', SW, SH, [('base', far)]),
               ('story_depart_boat', SW, SH, ride),
               ('story_gulls', SW, 40, gull_frames())]
    return layers, sprites


MORNING = 'BBccCCC55'


def arrival():
    """ST12, the arrival on the Coast, early in the morning after a night at sea. The Coast is
    the subject: a shore he has never seen, dunes and grass inland, an old wreck down the beach.
    The sun is low over the sea on the left, a haze on the water, shadows long on the sand. He
    walks up from his boat, pulled up with the sand heaped against it, a little bowed after days
    at sea, a hand on the strap of his grandfather's bag, his head lifted to the dune."""
    hz, sun = 84, (46, 76)
    g = grid(SW, SH, 'a')
    vgrad(g, 0, hz, MORNING, dither=0.06)
    for y in range(hz - 20, hz):                                      # the sky warm low by the sun
        for x in range(0, 150):
            d = math.hypot((x - sun[0]) / 3.5, (y - sun[1]) * 1.3)
            if d < 20 and speck(x // 3, y, 21) < 1.15 - d / 20:
                g[y][x] = '6' if d < 7 else 'q' if d < 13 else '5'
    for x in range(sun[0] - 9, sun[0] + 10):                          # the disc, just up
        for y in range(sun[1] - 9, hz):
            d = math.hypot(x - sun[0], y - sun[1])
            if d < 9:
                g[y][x] = 'W' if d < 7 else 'L'
    sea = sea_frames(SW, SEA_H, 3, 5)
    cl = grid(SW, 60)
    clouds(cl, 4, 50, 41)
    for y in range(len(cl)):                                          # their undersides warm on the sun's side
        for x in range(SW):
            warm = 1 - x / 250
            if cl[y][x] != '.' and warm > 0 and (y + 1 >= len(cl) or cl[y + 1][x] == '.' or cl[y][x] == '4'):
                if bayer(x, y) < warm * 1.3:
                    cl[y][x] = '6' if bayer(x, y) < warm * 0.7 else 'q'
    haze = grid(SW, SH)                                               # the morning haze on the water, in streaks
    hn = PNoise(SW, 24, 61)
    for y in range(hz, hz + 16):
        v = 1 - (y - hz) / 16
        for x in range(SW):
            if hn(x, y * 6) < v * 0.75:
                haze[y][x] = '5' if v > 0.75 else 'C'
    for y in range(hz, hz + 60):                                      # and the sun's road across it
        half = 3 + (y - hz) // 3
        for x in range(sun[0] - half, sun[0] + half):
            if speck(x // 2, y, 22) > 0.7 and y % 2 == 0:
                put(haze, x, y, 'W' if speck(x, y, 23) > 0.5 else 'L')
    land = grid(SW, SH)
    def shore(x):                                                     # the waterline running away from us
        return int(158 - x * 0.3) if x < 230 else hz + 1
    def dune(x):                                                      # its end runs down to the water's edge
        if x < 190:
            return SH
        return int(hz - 12 - (x - 230) * 0.16 + 4 * math.sin(x / 17) + max(0, 236 - x) * 0.62)
    r = random.Random(12)
    for x in range(SW):
        sy, dy = shore(x), dune(x)
        face = max(-3, min(3, dune(x - 2) - dune(x + 2)))     # > 0: the dune rises to the right, toward the sun
        for y in range(min(dy, hz), SH):
            v = speck(x, y, 4)
            if y < sy and y < dy:
                continue
            c = 'E'
            if v < 0.06:
                c = 'e'
            elif v > 0.95:
                c = 'f'
            elif 0.5 < v < 0.52:
                c = 'Z'
            if dy <= y < dy + 30:                                     # the dune: lit on the face to the sun
                k = y - dy
                lit = 0.55 + face * 0.12 - k * 0.025
                c = 'f' if bayer(x, y) < lit - 0.25 else c if bayer(x, y) < lit + 0.2 else 'Z'
                if (k + int(3 * math.sin(x / 11 + k / 9))) % 6 == 0 and speck(x // 3, y, 8) > 0.35:
                    c = 'Z'                                           # wind lines across it
                elif (k + 1 + int(3 * math.sin(x / 11 + (k + 1) / 9))) % 6 == 0 and speck(x // 3, y, 8) > 0.5:
                    c = 'f'
                if k > 24 and bayer(x, y) < (30 - k) / 12:
                    c = 'Z'                                           # its foot, a little in its own shade
            elif sy <= y < sy + 4 and dy > sy:
                c = 'X' if bayer(x, y) < 1 - (y - sy) / 5 else 'Z'    # wet sand by the water
            land[y][x] = c
        if x >= 214:
            for k in range(3):
                put(land, x, dy + k, 'h' if k == 0 or speck(x, k, 3) > 0.5 else 'G')   # marram on the crest
    for k in range(110):                                              # wind ripples, the lit side to the sun
        y = r.randrange(100, SH)
        x = r.randrange(SW)
        ln = 3 + (y - 100) // 14 + r.randrange(4)
        for i in range(ln):
            xx = (x + i) % SW
            if land[y][xx] in 'Eef':
                land[y][xx] = 'Z'
            if 0 < i < ln - 1 and land[y - 1][xx] in 'Ee':
                land[y - 1][xx] = 'f'
    def shadow(x, y, n=1):                                            # a pixel in shade, on sand
        if 0 <= x < SW and 0 <= y < SH and land[y][x] in 'Eef':
            land[y][x] = 'Z' if n == 1 else 'X'
        elif 0 <= x < SW and 0 <= y < SH and land[y][x] == 'Z':
            land[y][x] = 'X'
    tufts = [(r.randrange(226, SW), 0) for _ in range(16)] + [(r.randrange(150, 236), 1) for _ in range(7)]
    for tx, low in tufts:                                             # tufts of grass, their shadows to the right
        ty = (dune(tx) + 2 + r.randrange(14)) if not low else r.randrange(max(100, shore(tx) + 8), 150)
        if land[ty][tx] == '.':
            continue
        size = 5 + r.randrange(5) + (ty - 90) // 16
        for k in range(size * 3):
            shadow(tx + k // 2 + 2, ty + (k % 3) // 2)
        for b in range(-3, 4):
            lean = b * 0.6 + 1.2
            for i in range(size - abs(b)):
                put(land, int(tx + b + lean * i / size * 2), ty - i,
                    'H' if i == size - abs(b) - 1 else 'h' if b < 0 else 'G')
    for k in range(14):                                               # stones, lit on the left, shadow to the right
        sx_, sy_ = r.randrange(120, 300), r.randrange(130, 200)
        if land[sy_][sx_] not in 'EefZ' or sy_ < shore(sx_) + 6:
            continue
        w_ = 2 + r.randrange(3)
        for dx in range(-w_, w_ + 1):
            for dy_ in range(-w_ // 2 - 1, 1):
                if dx * dx / (w_ * w_) + dy_ * dy_ / ((w_ / 2 + 1) ** 2) <= 1:
                    put(land, sx_ + dx, sy_ + dy_, '4' if dx < 0 and dy_ < 0 else '3' if dx < w_ // 2 else '2')
        for k2 in range(w_ * 4):
            shadow(sx_ + w_ + 1 + k2 // 2, sy_ - (k2 % 2))
    wx, wy = 236, 132                                                 # the wreck down the beach: a hull heeled
    for x in range(wx, wx + 86):                                      # over, the red band along its side, ribs
        u = (x - wx) / 86                                             # bare where the planking is gone
        top = wy - int(22 * math.sin(math.pi * min(1, 0.1 + u * 0.95)) ** 0.7) - int(u * 6)
        for k in range(3, 3 + int((wy - top) * 1.1)):                 # its shadow, long, to the right
            shadow(x + k, wy + 1 - k // 6, 2 if k < 10 else 1)
        for y in range(top, wy + 1):
            c = 'X' if y == top else 'R' if y < top + 3 else 'U' if (y - top) % 5 else 'u'
            if 0.35 < u < 0.7 and y > top + 4 and y < wy - 3:
                c = 'u' if x % 6 < 4 else 'n'                         # the ribs inside
            if u < 0.08 and y > top:
                c = 'n' if (y - top) % 5 else 'U'                     # the end turned to the sun
            put(land, x, y, c)
        for k in range(2):
            put(land, x, wy + 1 + k, 'E' if speck(x, k, 5) > 0.5 else 'f')   # sand drifted against it
    for i in range(10):                                               # the broken mast, leaning
        put(land, wx + 40 - i, wy - 22 - i * 2, 'u'); put(land, wx + 41 - i, wy - 22 - i * 2, 'U')
    for k in range(30):
        shadow(210 + k // 2, 150 - k % 3, 2)                          # a crate washed up, and its shadow
    fill(land, 196, 140, 210, 150, 'U'); fill(land, 196, 140, 210, 142, 'n'); fill(land, 196, 142, 198, 150, 'n')
    line(land, 196, 149, 209, 142, 'u')
    for x, y in ((262, 150), (276, 156)):                             # gulls on the sand
        stamp(land, x, y, ['.mm.', 'mWWm', '.m4m'])
        for k in range(6):
            shadow(x + 4 + k, y + 2)
    cx, feet = 164, 159                                               # where he stands
    prints = [(108 + i * 5.6, 150 + i * 1 + (2 if i % 2 else -1)) for i in range(9)]
    for px, py in prints:                                             # his steps from the boat
        px, py = int(px), int(py)
        stamp(land, px - 1, py - 1, ['.ff..', 'zzXf.', '.zXXf', '..ff.'])   # a hollow: its wall toward the sun in shade
    for k in range(240):                                              # his shadow, long, to the right
        t = k / 240
        sxp = cx - 7 + t * 88
        half = 4 * (1 - t * 0.5) + (3 if 0.82 < t < 0.95 else 0)
        for dx in range(-int(half), int(half) + 1):
            shadow(int(sxp), int(feet + t * 9 + dx * 0.4), 2 if abs(dx) < half - 1 else 1)

    for x in range(cx + 6, cx + 26):                                  # and under the boot ahead, on higher sand
        for y in range(feet - 2, feet + 1):
            shadow(x, y, 2 if x < cx + 21 else 1)

    boat = grid(SW, SH)                                               # his boat, pulled up, the sand heaped on it
    cols = hull(boat, -40, 178, 156, depth=30, slope=-0.1, sun=-1, inside=9)
    boat = film.ink(boat, 'K')
    for x, (t, b) in cols.items():
        heap = max(b - 8 - int(3 * math.sin(x / 9)) - (4 if x < 40 else 0), t + (b - t) * 2 // 3)
        for y in range(heap, b + 4):
            k = y - heap
            c = 'f' if k == 0 else 'E' if k == 1 else 'Z' if bayer(x, y) < 0.55 - k * 0.04 else 'E'
            put(boat, x, y, c if speck(x, y, 6) > 0.06 else 'e')      # sand heaped by the tide against the planks
        put(boat, x, heap - 1, 'u' if boat[heap - 1][x] not in '.K' else boat[heap - 1][x])   # the wet line above it
        for k in range(4, 4 + (b - t) // 2):                          # its shadow on the sand to the right
            if x + k not in cols:
                shadow(x + k, b - k // 5, 2)
    bow_ = boat

    hero = []
    for f in range(2):
        h = grid(SW, SH)
        glow = lambda x, y: ((-0.88, -0.32, 0.35), 0.6)
        ashore(glow, cx, feet, f).draw(h, warm_edge(glow))
        hero.append((f'f{f}', h))
    surf = []
    for f in range(4):                                                # waves along the beach
        sg = grid(SW, SH)
        reach = (0, 2, 4, 2)[f]
        for x in range(230):
            sy = shore(x)
            if dune(x) <= sy:                                         # where the dune's end meets the sea
                dy = dune(x)
                put(sg, x, dy - 1 + reach // 2, 'W' if speck(x, f, 3) > 0.35 else 'D')
                put(sg, x, dy - 2 + reach // 2, 'd')
                continue
            for y in range(sy - 3, sy + reach):
                put(sg, x, y, 'd' if bayer(x, y) < 0.5 else 'A')
            put(sg, x, sy + reach, 'W' if speck(x, f, 3) > 0.3 else 'D')
            if abs(x - sun[0]) < 30 and speck(x, f, 5) > 0.6:
                put(sg, x, sy - 2, 'L')                               # the low sun in the wash
        surf.append((f'f{f}', sg))
    layers = [dict(sprite='story_arrival_sky'),
              dict(sprite='story_arrival_clouds', y=4, repeat_x=True, drift=-4),
              dict(sprite='story_arrival_sea', y=hz, repeat_x=True, frame_ms=600),
              dict(sprite='story_arrival_haze'),
              dict(sprite='story_arrival_land'),
              dict(sprite='story_arrival_surf', frame_ms=450),
              dict(sprite='story_arrival_bow'),
              dict(sprite='story_arrival_hero', frame_ms=380)]
    sprites = [('story_arrival_sky', SW, SH, [('base', g)]),
               ('story_arrival_clouds', SW, 60, [('base', cl)]),
               ('story_arrival_sea', SW, SEA_H, sea),
               ('story_arrival_haze', SW, SH, [('base', haze)]),
               ('story_arrival_land', SW, SH, [('base', land)]),
               ('story_arrival_surf', SW, SH, surf),
               ('story_arrival_bow', SW, SH, [('base', bow_)]),
               ('story_arrival_hero', SW, SH, hero)]
    return layers, sprites


FRAMES = [
    ('st1_birth', birth),
    ('st1_growing', growing),
    ('st1_beach', beach),
    ('st1_warning', warning),
    ('st4_date', date),
    ('st8_night', bedroom),
    ('st9_morning', morning),
    ('st11_launch', launch),
    ('st11_depart', depart),
    ('st12_arrival', arrival),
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
