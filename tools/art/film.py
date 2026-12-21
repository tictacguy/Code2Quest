"""Large figures for the story frames, drawn like film shots: limbs as shaded capsules, bodies as
shaded blobs, heads from portraits.py at any scale, so a face in a close-up is the same face as
in the portrait. Light comes from the upper left unless a shot says otherwise.
Standard library only."""
import math

import portraits
from common import bayer, grid

PEOPLE = portraits.PEOPLE
LIGHT = (-0.6, -0.8)


def put(g, x, y, c):
    if 0 <= y < len(g) and 0 <= x < len(g[0]) and c != '.':
        g[y][x] = c


def shade(nx, ny, x, y, ramp, light=LIGHT):
    """One of ramp (lit, mid, dark) for a surface facing (nx, ny), dithered at the edges."""
    d = nx * light[0] + ny * light[1]
    b = (bayer(x, y) - 0.5) * 0.3
    if d > 0.42 + b:
        return ramp[0]
    if d < -0.3 + b:
        return ramp[2]
    return ramp[1]


def capsule(g, a, b, ra, rb, ramp, light=LIGHT):
    """A limb from a to b, radius ra at a and rb at b."""
    (ax, ay), (bx, by) = a, b
    vx, vy = bx - ax, by - ay
    l2 = vx * vx + vy * vy or 1
    big = max(ra, rb)
    for y in range(int(min(ay, by) - big) - 1, int(max(ay, by) + big) + 2):
        for x in range(int(min(ax, bx) - big) - 1, int(max(ax, bx) + big) + 2):
            t = max(0.0, min(1.0, ((x - ax) * vx + (y - ay) * vy) / l2))
            dx, dy = x - (ax + vx * t), y - (ay + vy * t)
            r = ra + (rb - ra) * t
            dist = math.hypot(dx, dy)
            if dist <= r:
                n = dist / r if r else 0
                put(g, x, y, shade(dx / dist * n if dist else 0, dy / dist * n if dist else 0, x, y, ramp, light))


def blob(g, cx, cy, rx, ry, ramp, light=LIGHT, clip=None):
    """A shaded ellipse; clip(x, y) -> False leaves a pixel out."""
    for y in range(int(cy - ry) - 1, int(cy + ry) + 2):
        for x in range(int(cx - rx) - 1, int(cx + rx) + 2):
            u, v = (x - cx) / rx, (y - cy) / ry
            if u * u + v * v <= 1 and (clip is None or clip(x, y)):
                put(g, x, y, shade(u, v, x, y, ramp, light))


def trunk(g, top, bottom, ramp, light=LIGHT):
    """A body from rows of (y, x_left, x_right): `top` and `bottom` are two such rows, filled
    between and shaded across."""
    (y0, l0, r0), (y1, l1, r1) = top, bottom
    for y in range(y0, y1 + 1):
        t = (y - y0) / max(1, y1 - y0)
        left, right = l0 + (l1 - l0) * t, r0 + (r1 - r0) * t
        mid, half = (left + right) / 2, max(1, (right - left) / 2)
        for x in range(int(left), int(right) + 1):
            put(g, x, y, shade((x - mid) / half, -0.2, x, y, ramp, light))


def poly(g, pts, c):
    """Fill a polygon (scanline, even-odd) with a key or c(x, y)."""
    ys = [p[1] for p in pts]
    for y in range(int(min(ys)), int(max(ys)) + 1):
        xs = []
        for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
            if (y0 <= y < y1) or (y1 <= y < y0):
                xs.append(x0 + (y - y0) * (x1 - x0) / (y1 - y0))
        xs.sort()
        for a, b in zip(xs[::2], xs[1::2]):
            for x in range(int(round(a)), int(round(b))):
                put(g, x, y, c(x, y) if callable(c) else c)


def head(g, cx, hy, who, s, eyes=None, mouth=None, turn=0.0):
    portraits.head(g, cx, hy, PEOPLE[who], s, eyes, mouth, turn)


def ink(g, key='m'):
    return portraits.ink(g, key)


def rim(g, dx, dy, key, only=None):
    """Light the edge of a figure that faces (dx, dy): a drawn pixel whose neighbour that way is
    empty takes `key`. `only` limits it to pixels of those keys."""
    h, w = len(g), len(g[0])
    out = [r[:] for r in g]
    for y in range(h):
        for x in range(w):
            c = g[y][x]
            if c != '.' and (only is None or c in only):
                nx, ny = x + dx, y + dy
                if not (0 <= nx < w and 0 <= ny < h) or g[ny][nx] == '.':
                    out[y][x] = key
    return out


def silhouette(g, key, keep=''):
    return [[c if c == '.' or c in keep else key for c in r] for r in g]


def tint(g, keymap, where=None):
    """Swap keys, everywhere or where(x, y) holds: light falling on part of a picture."""
    return [[keymap.get(c, c) if where is None or where(x, y) else c for x, c in enumerate(r)]
            for y, r in enumerate(g)]


def layer(w=384, h=216):
    return grid(w, h)


def mirror(g):
    return [r[::-1] for r in g]


DIM = {'W': '5', '5': '4', '4': '3', '3': '2', '2': '1', '1': 'm', 'm': 'K', 'S': 's', 's': 'k', 'k': 'u',
       '6': 'k', 'v': 'P', 'P': 'p', 'p': 'm', 'R': 'r', 'r': 'u', 'o': 'R', 'O': 'o', 'c': 'B', 'B': 'b',
       'b': 'm', 'n': 'U', 'U': 'u', 'u': 'K', 'X': 'z', 'z': 'U', 'Z': 'X', 'q': 'N', 'N': 'M', 'M': 'r',
       'L': 'Y', 'Y': 'y', 'y': 'u', 'x': 'X', 'w': 'x', 'C': 'c', 'l': 'b', 'E': 'e', 'e': 'z', 'f': 'E',
       'a': 'b', 'A': 'a', 'd': 'A', 'D': 'd', 'h': 'G', 'H': 'h', 'G': 'g', 'g': 'm', 't': 'm', 'T': 't'}


def falloff(g, cx, cy, steps):
    """Light from one point, a candle: past each radius in `steps` the picture is a step darker,
    dithered across the edge."""
    out = [r[:] for r in g]
    for y, r in enumerate(g):
        for x, c in enumerate(r):
            if c == '.':
                continue
            d = math.hypot(x - cx, (y - cy) * 1.15) + (bayer(x, y) - 0.5) * 14
            for rad in steps:
                if d > rad:
                    c = DIM.get(c, c)
            out[y][x] = c
    return out


# A step darker inside the player's own colour families (hair u U n, skin k s S, clothes b B c),
# so a hero dimmed for the night still takes the player's colours.
HERO_DIM = {'n': 'U', 'U': 'u', 'c': 'B', 'B': 'b', 'W': '4'}
