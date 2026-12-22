"""Shared helpers: periodic noise, Bayer dither, sprite text, and writing blocks into .sprite files."""
import math
import os
import random
import re

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))

BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]


def bayer(x, y):
    return (BAYER[y % 4][x % 4] + 0.5) / 16


class PNoise:
    """Value noise that wraps with period P (in pixels), cells of size S."""

    def __init__(self, P, S, seed):
        self.P, self.S = P, S
        self.n = P // S
        r = random.Random(seed)
        self.v = [[r.random() for _ in range(self.n)] for _ in range(self.n)]

    def __call__(self, x, y):
        fx, fy = x / self.S, y / self.S
        ix, iy = math.floor(fx), math.floor(fy)
        tx, ty = fx - ix, fy - iy
        tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty)
        n = self.n
        a = self.v[iy % n][ix % n]
        b = self.v[iy % n][(ix + 1) % n]
        c = self.v[(iy + 1) % n][ix % n]
        d = self.v[(iy + 1) % n][(ix + 1) % n]
        return (a * (1 - tx) + b * tx) * (1 - ty) + (c * (1 - tx) + d * tx) * ty


def fbm(P, seed, scales=((16, .55), (8, .3), (4, .15))):
    ns = [(PNoise(P, s, seed + i), w) for i, (s, w) in enumerate(scales)]
    return lambda x, y: sum(n(x, y) * w for n, w in ns)


def ramp_pick(v, x, y, stops, keys, dither=0.035):
    """stops ascending thresholds, keys has len(stops)+1. Dithers near each threshold."""
    v = v + (bayer(x, y) - 0.5) * 2 * dither
    for i, s in enumerate(stops):
        if v < s:
            return keys[i]
    return keys[-1]


def grid(w, h, c='.'):
    return [[c] * w for _ in range(h)]


def frame_text(name, g):
    return f"frame {name}\n" + "\n".join("".join(r) for r in g) + "\n"


def sprite_text(name, w, h, frames, comment=None):
    s = ''
    if comment:
        s += ''.join(f"# {l}\n" for l in comment.split('\n'))
    s += f"sprite {name}\nsize {w} {h}\n"
    for fn, g in frames:
        assert len(g) == h and all(len(r) == w for r in g), (name, fn)
        s += frame_text(fn, g)
    return s


def stamp(g, x, y, rows, wrap=False):
    """Draw text rows ('.' transparent) at x,y."""
    H, W = len(g), len(g[0])
    for dy, row in enumerate(rows):
        for dx, c in enumerate(row):
            if c == '.':
                continue
            px, py = x + dx, y + dy
            if wrap:
                px, py = px % W, py % H
            if 0 <= px < W and 0 <= py < H:
                g[py][px] = c


def outline(g, key, inside=None):
    """Put `key` on transparent pixels touching a filled one (4-neighbour)."""
    H, W = len(g), len(g[0])
    out = [r[:] for r in g]
    for y in range(H):
        for x in range(W):
            if g[y][x] != '.':
                continue
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                nx, ny = x + dx, y + dy
                if 0 <= nx < W and 0 <= ny < H and g[ny][nx] not in ('.',):
                    out[y][x] = key
                    break
    return out


def replace_block(text, block):
    """Put a sprite block (with its comment lines) in place of the one with the same name, or append it."""
    block = block.rstrip('\n') + '\n'
    name = re.search(r'^sprite (\S+)$', block, re.M).group(1)
    pat = re.compile(r'(?:^#[^\n]*\n)*^sprite ' + re.escape(name) + r'\n(?:(?!#|sprite )[^\n]*\n)*', re.M)
    m = pat.search(text)
    if m:
        sep = '\n' if text[m.end():m.end() + 1] not in ('', '\n') else ''
        return text[:m.start()] + block + sep + text[m.end():]
    return text.rstrip('\n') + '\n\n' + block


def load_palette():
    """{key: (r, g, b)} from assets/palette.toml."""
    import tomllib
    with open(os.path.join(ROOT, 'assets', 'palette.toml'), 'rb') as fh:
        cols = tomllib.load(fh)['color']
    return {c['key']: tuple(int(c['hex'][i:i + 2], 16) for i in (1, 3, 5)) for c in cols}


def write_png(path, g, pal, scale=1):
    """A key grid as an RGBA PNG ('.' transparent), each pixel scale x scale. Standard library only."""
    import struct
    import zlib
    h, w = len(g), len(g[0])
    raw = bytearray()
    for row in g:
        line = bytearray()
        for c in row:
            px = bytes((0, 0, 0, 0)) if c == '.' else bytes(pal[c]) + b'\xff'
            line += px * scale
        for _ in range(scale):
            raw += b'\x00' + line

    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data) & 0xffffffff)
    with open(path, 'wb') as fh:
        fh.write(b'\x89PNG\r\n\x1a\n')
        fh.write(chunk(b'IHDR', struct.pack('>IIBBBBB', w * scale, h * scale, 8, 6, 0, 0, 0)))
        fh.write(chunk(b'IDAT', zlib.compress(bytes(raw), 9)))
        fh.write(chunk(b'IEND', b''))


# ---------- trees in the wind ----------
# Each tree keeps its frame at rest, `base`, and leans two ways: `w1` its upper crown a pixel
# downwind (to the right) and its very top two, `w2` a pixel back. Only the rows above `bend`
# move; the trunk, the foot and the lower crown stay put, so the shadow does too.
SWAY = (('base', 0), ('w1', 2), ('w2', -1))


def lean(g, bend, tip, k):
    """g with the rows above `bend` shifted k pixels sideways (at most one) and, when |k| is 2,
    the rows above `tip` one more. Pixels shifted off a row's end are an error."""
    out = [list(r) for r in g]
    W = len(g[0])
    for y in range(bend):
        dx = (k > 0) - (k < 0)
        if abs(k) == 2 and y < tip:
            dx *= 2
        if not dx:
            continue
        row = ['.'] * W
        for x, c in enumerate(g[y]):
            if c != '.':
                assert 0 <= x + dx < W, (y, x, dx)
                row[x + dx] = c
        out[y] = row
    return out


def sway(g, bend, tip, key=None):
    """The frames of a tree in the wind (see SWAY). With `key`, g is the tree before its
    outline and each frame is outlined afresh, so the shifted crown leaves no hole and no loose
    pixel; without it the outline is already in the rows and moves with them."""
    frames = []
    for name, k in SWAY:
        f = lean(g, bend, tip, k)
        if key:
            f = outline(f, key)
            if k:
                close_pinholes(f, bend, key)
        frames.append((name, f))
    return frames


def close_pinholes(g, bend, key):
    """Ink a transparent pixel in the rows down to `bend` that the ink walls in on all four sides:
    where a moved row meets a still one, two outlines can meet round a single empty pixel."""
    H, W = len(g), len(g[0])
    for y in range(1, min(bend + 1, H - 1)):
        for x in range(1, W - 1):
            if g[y][x] == '.' and all(g[y + dy][x + dx] == key for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                g[y][x] = key


def overlay(base, top):
    """Draw one key grid over another ('.' in top lets the base show)."""
    return [[t if t != '.' else b for b, t in zip(rb, rt)] for rb, rt in zip(base, top)]
