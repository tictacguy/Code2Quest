"""Title screen, stage 256x216: the new layers and a preview of the whole screen.

    python3 tools/art/title.py write              put the generated layers into title.sprite
    python3 tools/art/title.py check              fail if title.sprite differs from the generator
    python3 tools/art/title.py preview OUTDIR     the screen at 384x216 and 512x216 (and x5), as PNG

The hand-drawn layers (island, rune, cliff, moon...) stay as they are; this file only adds
what the taller stage needs: stars above the old sky, an original constellation, the near
sea, rocks in the foreground and islets on the horizon. Standard library only."""
import math
import os
import random
import re
import sys
import tomllib

import common
from common import PNoise, bayer, grid, ramp_pick, sprite_text

TITLE = 'assets/sprites/ui/title.sprite'
W = 256
TOP = 42          # rows of sky above the old stage (old y 0 is now y 42)
NEAR = 154        # where the old sea ends and the near sea starts


def speck(x, y, seed):
    """A fixed pseudo-random value in 0..1 for a pixel: scattered texture with no grid."""
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff


def twinkle_stars(h, seed, count, frames=3):
    """Ink sky with stars; every star has its own phase, so they twinkle at different times."""
    r = random.Random(seed)
    stars = [(r.randrange(W), r.randrange(h), r.random(), r.randrange(frames)) for _ in range(count)]
    out = []
    for f in range(frames):
        g = grid(W, h, 'K')
        for (x, y, size, phase) in stars:
            on = (f - phase) % frames
            if size > 0.93:                  # a big star: a small cross that flares
                c = 'W' if on == 0 else '5'
                g[y][x] = c
                if on == 0:
                    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        g[(y + dy) % h][(x + dx) % W] = '3'
            elif size > 0.6:
                g[y][x] = '5' if on == 0 else '4' if on == 1 else '3'
            else:
                g[y][x] = '3' if on != 2 else '2'
        out.append((f'f{f}', g))
    return out


def stars_high():
    """The sky above the old sky: ink, more stars, a faint band of the galaxy."""
    frames = twinkle_stars(TOP, 21, 70)
    band = PNoise(W, 32, 22)
    for _, g in frames:
        for y in range(TOP):
            for x in range(W):
                # a soft diagonal band of tiny stars that wraps sideways
                d = abs(((x + y * 2.2) % W) - 150) / 40
                if g[y][x] == 'K' and d < 1 and speck(x, y, 1) < 0.10 * (1 - d) + band(x, y) * 0.06:
                    g[y][x] = '2'
    return frames


# An original constellation: a quill pen, the tip down to the left, the vane up to the right.
QUILL = [(2, 36), (8, 30), (13, 25), (18, 19), (24, 13), (31, 7), (38, 2), (30, 15), (36, 10)]
QUILL_LINES = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (3, 7), (7, 8), (8, 6)]


def constellation():
    w, h = 42, 40
    out = []
    for f in range(3):
        g = grid(w, h)
        for a, b in QUILL_LINES:
            (x0, y0), (x1, y1) = QUILL[a], QUILL[b]
            n = max(abs(x1 - x0), abs(y1 - y0))
            for i in range(2, n - 1, 2):         # a faint dotted line between the stars
                x, y = round(x0 + (x1 - x0) * i / n), round(y0 + (y1 - y0) * i / n)
                g[y][x] = 'b' if (i // 2 + f) % 3 else 'B'
        for i, (x, y) in enumerate(QUILL):
            bright = (i + f) % 3 == 0
            g[y][x] = 'W' if bright else 'C'
            if bright or i in (0, 6):
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    if 0 <= x + dx < w and 0 <= y + dy < h and g[y + dy][x + dx] == '.':
                        g[y + dy][x + dx] = 'T' if i == 0 else 'c'
        out.append((f'f{f}', g))
    return w, h, out


def sea_near():
    """The near sea, 62 rows: the wave dashes grow longer and further apart as they come
    closer, the nearest ones catch the moon. Three frames slide the waves, as on the far sea."""
    h = 216 - NEAR
    r = random.Random(31)
    rows = []                                 # (y, dashes) with a dash = (x, length, light)
    y = 1.0
    while y < h:
        t = y / h
        n = int(10 - t * 4)
        dashes = []
        for _ in range(n):
            ln = int(4 + t * 10 + r.random() * (4 + t * 8))
            dashes.append((r.randrange(W), ln, t > 0.45 and r.random() < 0.35))
        rows.append((int(y), dashes))
        y += 1.6 + t * 3.2
    out = []
    for f in range(3):
        g = grid(W, h, 'b')
        for (yy, dashes) in rows:
            t = yy / h
            step = 1 + int(t * 2)             # near waves move further each frame
            for (x, ln, light) in dashes:
                x0 = x + f * step * (1 if yy % 2 else -1)
                for i in range(ln):
                    g[yy][(x0 + i) % W] = 'B'
                if light:                     # a lit crest on top of the near waves
                    for i in range(1, ln - 1):
                        if yy > 0:
                            g[yy - 1][(x0 + i) % W] = 'c' if i % 3 else 'B'
        # troughs darken towards the viewer
        for yy in range(h):
            for x in range(W):
                if g[yy][x] == 'b' and speck(x, yy, 2) < (yy / h) ** 2 * 0.5:
                    g[yy][x] = 'K'
        out.append((f'f{f}', g))
    return out


def rocks():
    """Rocks in the foreground, 256x56, repeating: one mass across the seam (stage x 0 and 256)
    and a calm gap in the middle for the menu. The moon is on the right, so the tops and the
    right faces catch its light. Two small rocks stand in the water at the edges of the gap,
    with foam around them; f0..f3 move the foam."""
    w, h = W, 56
    # (centre x, top y, half width, bottom y): x may run past the edges, it wraps.
    # Listed back to front.
    boulders = [(-34, 4, 30, h), (238, 10, 26, h), (30, 12, 28, h), (8, 20, 22, h),
                (60, 26, 20, h), (212, 24, 22, h), (262, 26, 20, h),
                (86, 36, 10, 47), (172, 39, 9, 48)]
    lump = PNoise(W, 4, 41)
    tex = PNoise(W, 8, 42)
    owner = [[-1] * w for _ in range(h)]
    shape = {}
    for i, (cx, ty, hw, bot) in enumerate(boulders):
        for x in range(cx - hw, cx + hw + 1):
            u = (x - cx) / hw
            if abs(u) > 1:
                continue
            yt = ty + abs(u) ** 1.6 * (bot - ty) * 0.55 + (lump(x % W, i * 9) - 0.5) * 7
            yb = bot if bot >= h else bot - (1 - math.sqrt(1 - u * u)) * 3
            for y in range(max(0, int(yt)), min(h, int(yb))):
                owner[y][x % w] = i
                shape[(x % w, y)] = (u, (y - yt) / max(1, yb - yt), y - yt)
    frames = []
    for f in range(4):
        g = grid(w, h)
        for (x, y), (u, v, depth) in shape.items():
            i = owner[y][x]
            if shape.get((x, y)) is None:
                continue
            # light from the moon, up and to the right, on flat facets
            lit = u * 0.55 - v * 1.1 + (tex(x, y) - 0.5) * 0.9
            if depth < 1.2:
                c = '3' if u > 0.1 else '2'
            else:
                c = ramp_pick(lit, x, y, [-0.35, 0.1, 0.45], 'K12' + ('3' if u > 0.3 else '2'), 0.06)
            # the edge between a boulder and the one behind it
            for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1)):
                j = owner[ny][nx % w] if 0 <= ny < h else -1
                if j not in (-1, i) and j < i:
                    c = 'K'
            g[y][x] = c
        # moss on the tops
        for x in range(w):
            for y in range(h):
                if g[y][x] != '.':
                    if speck(x, y, 5) < 0.3:
                        g[y][x] = 'G' if speck(x, y, 6) < 0.6 else 'g'
                    break
        # foam around the two rocks in the water, and where the big ones meet the gap
        for i in (7, 8):
            cx, ty, hw, bot = boulders[i]
            for k in range(-hw - 3, hw + 4):
                x = (cx + k) % w
                ring = (k + f * 2) % 7
                y = bot - 1 + (1 if ring in (0, 1) else 0)
                if 0 <= y < h and g[y][x] == '.' and ring != 6:
                    g[y][x] = 'W' if ring < 3 else 'C'
                y2 = bot + 2 + (k + f) % 2
                if 0 <= y2 < h and g[y2][x] == '.' and (k + f) % 3 == 0:
                    g[y2][x] = 'c'
        for x in range(w):
            for side in (-1, 1):
                if owner[h - 1][x] in (-1, 7, 8) or owner[h - 1][(x + side) % w] != -1:
                    continue
                for k in range(8):                 # splashes up the face of the rock
                    y = h - 1 - k * 2 - (f + k) % 2
                    fx = (x + side * (1 + (k + f) % 3)) % w
                    if 0 <= y < h and g[y][fx] == '.' and (k + f) % 4 != 3:
                        g[y][fx] = 'W' if k < 3 else 'C' if k < 6 else 'c'
        frames.append((f'f{f}', g))
    return w, h, frames


def islets():
    """Low islets on the horizon, near the edges of the stage, so wide screens get more of them."""
    w, h = W, 10
    g = grid(w, h)
    for (x0, ln, ht) in ((222, 18, 5), (244, 7, 3), (2, 10, 4), (114, 6, 2)):
        for i in range(ln):
            u = (i - ln / 2) / (ln / 2)
            top = h - 2 - int(ht * (1 - u * u))
            for y in range(top, h - 1):
                g[y][(x0 + i) % w] = '1' if y == top and u < 0 else 'K'
        for i in range(-1, ln + 1):           # the sea line under them
            if bayer(i, 0) < 0.7:
                g[h - 1][(x0 + i) % w] = 'B'
    return w, h, [('base', g)]


def sprites():
    cw, ch, cfr = constellation()
    rw, rh, rfr = rocks()
    iw, ih, ifr = islets()
    return [
        sprite_text('title_stars_high', W, TOP, stars_high(),
                    'The sky above the old one: ink, stars and a faint band of the galaxy.\n'
                    'Repeats sideways. Stars twinkle over f0 f1 f2.'),
        sprite_text('title_constellation', cw, ch, cfr,
                    'An original constellation, a quill pen, its stars taking turns to shine. f0 f1 f2.'),
        sprite_text('title_islets', iw, ih, ifr, 'Low islets on the horizon. Repeats sideways.'),
        sprite_text('title_sea_near', W, 216 - NEAR, sea_near(),
                    'The near sea under the old one: longer waves, lit crests. Repeats sideways. f0 f1 f2.'),
        sprite_text('title_rocks', rw, rh, rfr,
                    'Rocks in the foreground, one mass across the edges of the stage and a calm gap in\n'
                    'the middle for the menu. Repeats sideways. f0..f3: the foam.'),
    ]


def generated():
    path = os.path.join(common.ROOT, TITLE)
    text = open(path).read()
    for block in sprites():
        text = common.replace_block(text, block)
    return text


# ---------- preview: draw the screen as the game will, from title.toml ----------

def parse_sprites(text):
    """{name: (w, h, {frame: rows})} from .sprite text."""
    out, cur, frame = {}, None, None
    for line in text.split('\n'):
        if line.startswith('#') or not line.strip():
            continue
        m = re.match(r'sprite (\S+)$', line)
        if m:
            cur = [0, 0, {}]
            out[m.group(1)] = cur
            continue
        m = re.match(r'size (\d+) (\d+)$', line)
        if m:
            cur[0], cur[1] = int(m.group(1)), int(m.group(2))
            continue
        m = re.match(r'frame (\S+)$', line)
        if m:
            frame = m.group(1)
            cur[2][frame] = []
            continue
        m = re.match(r'= mirror (\S+)$', line)
        if m:
            cur[2][frame] = [r[::-1] for r in cur[2][m.group(1)]]
            continue
        cur[2][frame].append(line)
    return out


def screen(cw, ch, tick_ms=0, menu=True):
    """The title at canvas cw x ch: the stage centred, repeating layers across, the logo on top."""
    spr = parse_sprites(open(os.path.join(common.ROOT, TITLE)).read())
    spr.update(parse_sprites(open(os.path.join(common.ROOT, 'assets/sprites/ui/logo.sprite')).read()))
    conf = tomllib.load(open(os.path.join(common.ROOT, 'assets/title.toml'), 'rb'))
    g = grid(cw, ch, 'K')
    ox, oy = (cw - W) // 2, (ch - 216) // 2

    def frame_of(name, layer):
        w, h, frames = spr[name]
        names = layer.get('frames') or list(frames)
        ms = layer.get('frame_ms', 0)
        i = (tick_ms // ms) % len(names) if ms else 0
        return frames[names[i]]

    def draw(rows, x, y, repeat=False):
        h, w = len(rows), len(rows[0])
        xs = [x] if not repeat else range(x - ((x + w) // w + 1) * w, cw + w, w)
        for sx in xs:
            for dy, row in enumerate(rows):
                py = y + dy
                if not 0 <= py < ch:
                    continue
                for dx, c in enumerate(row):
                    px = sx + dx
                    if c != '.' and 0 <= px < cw:
                        g[py][px] = c

    for layer in conf['layer']:
        rows = frame_of(layer['sprite'], layer)
        draw(rows, ox + layer.get('x', 0), oy + layer.get('y', 0), layer.get('repeat_x', False))
    logo = conf['logo']
    rows = spr[logo['sprite']][2]['base']
    draw(rows, ox + (W - len(rows[0])) // 2, oy + 22)       # top of the safe band
    if menu:                                   # where the menu box goes: 60x32, dimmed
        mx, my = ox + (W - 60) // 2, oy + 166
        for y in range(my, my + 32):
            for x in range(mx, mx + 60):
                edge = y in (my, my + 31) or x in (mx, mx + 59)
                g[y][x] = 'Y' if edge else ('K' if (x + y) % 2 else g[y][x])
    return g


def main(argv):
    cmd = argv[0] if argv else ''
    if cmd == 'write':
        text = generated()                     # read the file before opening it for writing
        with open(os.path.join(common.ROOT, TITLE), 'w') as fh:
            fh.write(text)
        return 0
    if cmd == 'check':
        same = open(os.path.join(common.ROOT, TITLE)).read() == generated()
        print('title.sprite matches the generator' if same else 'title.sprite differs from the generator')
        return 0 if same else 1
    if cmd == 'preview' and len(argv) == 2:
        pal = common.load_palette()
        os.makedirs(argv[1], exist_ok=True)
        for (cw, ch) in ((384, 216), (512, 216), (256, 192), (288, 180)):
            g = screen(cw, ch)
            common.write_png(os.path.join(argv[1], f'title-{cw}x{ch}.png'), g, pal)
            common.write_png(os.path.join(argv[1], f'title-{cw}x{ch}@5.png'), g, pal, 5)
        print('wrote', argv[1])
        return 0
    print(__doc__)
    return 2


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
