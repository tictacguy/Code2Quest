"""Scenery for the story frames, made the way the title screen is made (title.py): skies in
dithered bands, seas of wave dashes that grow toward the viewer, rocks as lit facets with ink
between them and moss on top, small things drawn pixel by pixel. Standard library only."""
import math
import random

from common import PNoise, bayer, grid, ramp_pick


def speck(x, y, seed):
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return (v ^ (v >> 16)) / 0xffffffff


def put(g, x, y, c):
    if 0 <= y < len(g) and 0 <= x < len(g[0]) and c != '.':
        g[y][x] = c


def sky(w, h, bands, seed=1):
    """A sky in bands from the top: [(rows, key)], each band dithered into the next."""
    g = grid(w, h)
    y0 = 0
    edges = []
    for rows, key in bands:
        edges.append((y0, y0 + rows, key))
        y0 += rows
    for i, (a, b, key) in enumerate(edges):
        nxt = edges[i + 1][2] if i + 1 < len(edges) else key
        for y in range(a, min(b, h)):
            t = (y - a) / max(1, b - a)
            for x in range(w):
                g[y][x] = nxt if bayer(x, y) < (t - 0.55) * 2.2 else key
    for y in range(y0, h):
        for x in range(w):
            g[y][x] = edges[-1][2]
    return g


def sun_glow(g, cx, cy, r, keys='LO6q'):
    """A low sun: a disc and rings of glow, dithered, over what is there."""
    for y in range(int(cy - r * 5), int(cy + r * 2)):
        for x in range(int(cx - r * 7), int(cx + r * 7)):
            d = math.hypot(x - cx, (y - cy) * 1.3) / r
            if d < 1:
                put(g, x, y, 'W' if d < 0.75 else keys[0])
            elif d < 5:
                ring = int((d - 1) / 1.3)
                if bayer(x, y) < 0.5 - (d - 1) * 0.12:
                    put(g, x, y, keys[min(ring, len(keys) - 1)])


def cloud_bank(w, h, seed, top='5', mid='4', under='3', lit=None, cover=0.55, scale=28):
    """Long clouds lying in bands, lit on top and darker under, like the title's: wraps sideways.
    `lit` is a key for the edges facing a low sun on the right."""
    n = PNoise(w, scale, seed)
    m = PNoise(w, scale // 3, seed + 1)
    g = grid(w, h)
    val = [[n(x, y * 3.2) * 0.7 + m(x, y * 3) * 0.3 - abs(y / h - 0.5) * 0.6 for x in range(w)] for y in range(h)]
    for y in range(h):
        for x in range(w):
            v = val[y][x]
            if v <= cover:
                continue
            above = val[y - 1][x] if y else 0
            below = val[y + 1][x] if y + 1 < h else 0
            c = mid
            if above <= cover or (above <= cover + 0.05 and bayer(x, y) < 0.5):
                c = top
            elif below <= cover or y > h * 0.62:
                c = under
            if lit and val[y][(x + 1) % w] <= cover and c != under:
                c = lit
            g[y][x] = c
    return g


def sea_dashes(w, h, seed, base, dash, crest, frames=3, glint=None, glint_keys='LO', far=None):
    """A sea seen toward the horizon, as on the title: rows of wave dashes, short and close far
    away, long and spread out near; the near crests catch the light. `glint` = (x, half width
    at the horizon, half width at the bottom) for the sun's path. `far` is a lighter key for
    the first rows (the haze on the horizon)."""
    r = random.Random(seed)
    rows = []
    y = 0.0
    while y < h:
        t = y / h
        n = int(w / 26 * (1.4 - t * 0.6))
        rows.append((int(y), [(r.randrange(w), int(2 + t * 12 + r.random() * (3 + t * 8)), t > 0.4 and r.random() < 0.4)
                              for _ in range(n)]))
        y += 1.0 + t * 3.4
    out = []
    for f in range(frames):
        g = grid(w, h, base)
        if far:
            for yy in range(min(4, h)):
                for x in range(w):
                    if bayer(x, yy) < 0.6 - yy * 0.15:
                        g[yy][x] = far
        for yy, dashes in rows:
            t = yy / h
            step = 1 + int(t * 2)
            for x, ln, light in dashes:
                x0 = x + f * step * (1 if yy % 2 else -1)
                for i in range(ln):
                    g[yy][(x0 + i) % w] = dash
                if light and yy:
                    for i in range(1, ln - 1):
                        g[yy - 1][(x0 + i) % w] = crest if i % 3 else dash
        if glint:
            gx, g0, g1 = glint
            for yy in range(h):
                t = yy / h
                half = g0 + (g1 - g0) * t
                for x in range(int(gx - half), int(gx + half) + 1):
                    if 0 <= x < w and speck(x // 2, yy, f + 40) > 0.62 + abs(x - gx) / max(1, half) * 0.3:
                        if (yy + f) % 2 == 0 or t > 0.5:
                            g[yy][x] = glint_keys[0] if speck(x, yy, f + 50) > 0.4 else glint_keys[1]
        out.append((f'f{f}', g))
    return out


def boulders(w, h, items, seed, light=(0.55, -1.1), ramp='m123', rim=None, moss='Gg', moss_rate=0.3):
    """Rocks like the title's: items are (centre x, top y, half width, bottom y), back to
    front. Facets lit from `light`, ink where a rock meets one behind it, moss on the tops, and
    `rim` on the edges that face the light."""
    lump = PNoise(max(64, w), 4, seed)
    tex = PNoise(max(64, w), 8, seed + 1)
    owner = [[-1] * w for _ in range(h)]
    shape = {}
    for i, (cx, ty, hw, bot) in enumerate(items):
        for x in range(cx - hw, cx + hw + 1):
            if not 0 <= x < w:
                continue
            u = (x - cx) / hw
            yt = ty + abs(u) ** 1.6 * (bot - ty) * 0.55 + (lump(x, i * 9) - 0.5) * 7
            for y in range(max(0, int(yt)), min(h, bot)):
                owner[y][x] = i
                shape[(x, y)] = (u, (y - yt) / max(1, bot - yt), y - yt)
    g = grid(w, h)
    for (x, y), (u, v, depth) in shape.items():
        i = owner[y][x]
        lit = u * light[0] + v * light[1] + (tex(x, y) - 0.5) * 0.9
        if depth < 1.2:
            c = ramp[3] if u * light[0] > 0.05 else ramp[2]
        else:
            c = ramp_pick(lit, x, y, [-0.35, 0.1, 0.45], ramp[0] + ramp[1] + ramp[2] + (ramp[3] if u * light[0] > 0.15 else ramp[2]), 0.06)
        for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1)):
            j = owner[ny][nx] if 0 <= ny < h and 0 <= nx < w else -1
            if j not in (-1, i) and j < i:
                c = ramp[0]
        g[y][x] = c
    if rim:
        sx = 1 if light[0] > 0 else -1
        for (x, y), (u, v, depth) in shape.items():
            nx = x + sx
            if (not 0 <= nx < w or owner[y][nx] == -1) and u * light[0] > 0.2 and speck(x, y, seed) < 0.8:
                g[y][x] = rim
    for x in range(w):
        for y in range(h):
            if g[y][x] != '.':
                if speck(x, y, seed + 5) < moss_rate:
                    g[y][x] = moss[0] if speck(x, y, seed + 6) < 0.6 else moss[1]
                break
    return g, owner


def sand(g, x0, x1, top_of, seed, keys='EeZ', wet='X', wet_rows=5, ripple='e'):
    """A beach from top_of(x) down: dry sand with grain and ripples, wet and darker by the
    water."""
    for x in range(x0, x1):
        t0 = top_of(x)
        for y in range(max(0, t0), len(g)):
            d = y - t0
            v = speck(x, y, seed)
            c = keys[0]
            if v > 0.93:
                c = keys[1]
            elif v < 0.03:
                c = keys[2]
            if d < wet_rows:
                c = wet if bayer(x, y) < 1 - d / wet_rows else c
            elif (x + int(4 * math.sin(y * 0.7 + x * 0.05))) % 23 == 0 and d > 8:
                c = ripple
            g[y][x] = c


def round_rocks(w, h, items, seed, light=(0.6, -0.8), ramp='m123', rim=None, moss=None):
    """Rocks as rounded domes with soft volumes, no flat facets or straight edges: items are
    (centre x, top y, half width, bottom y), back to front. Shaded as a ball lit from `light`,
    dithered between the steps of `ramp`; ink where a rock meets one behind it; `rim` on the
    edge that faces the light; a little moss on the tops if `moss`."""
    lump = PNoise(max(64, w), 16, seed)
    fine = PNoise(max(64, w), 6, seed + 1)
    ln = math.hypot(*light)
    lx, ly = light[0] / ln, light[1] / ln
    owner = [[-1] * w for _ in range(h)]
    norm = {}
    for i, (cx, ty, hw, bot) in enumerate(items):
        for x in range(cx - hw, cx + hw + 1):
            if not 0 <= x < w:
                continue
            u = (x - cx) / hw
            if abs(u) >= 1:
                continue
            top = bot - (bot - ty) * (1 - u * u) ** 0.55 + (lump(x, i * 7) - 0.5) * 6
            foot = bot - 5 * u * u * u * u * (1 if bot < h else 0) + (lump(x, i * 7 + 3) - 0.5) * 3
            for y in range(max(0, int(top)), min(h, int(foot))):
                v = (y - top) / max(1, bot - top)
                owner[y][x] = i
                ny = (y - bot) / max(1, bot - ty)                     # the dome's own normal
                norm[(x, y)] = (u * 0.9, ny, v)
    g = grid(w, h)
    for (x, y), (nx, ny, v) in norm.items():
        lit = nx * lx + ny * ly + (fine(x, y) - 0.5) * 0.25 - 0.15
        c = ramp_pick(lit, x, y, [-0.3, 0.05, 0.38], ramp, 0.07)
        i = owner[y][x]
        for ox, oy in ((-1, 0), (1, 0), (0, -1)):
            j = owner[y + oy][x + ox] if 0 <= y + oy < h and 0 <= x + ox < w else -1
            if j not in (-1, i) and j < i:
                c = ramp[0]
        g[y][x] = c
    if rim:
        sx = 1 if lx > 0 else -1
        for (x, y), (nx, ny, v) in norm.items():
            nxt = owner[y][x + sx] if 0 <= x + sx < w else -1
            up = owner[y - 1][x] if y > 0 else -1
            if (nxt == -1 and nx * sx > 0.35 and v < 0.6) or (up == -1 and nx * sx > 0.25 and v < 0.2):
                if speck(x, y, seed + 9) < 0.75:
                    g[y][x] = rim
    if moss:
        for x in range(w):
            for y in range(h):
                if g[y][x] != '.':
                    if speck(x, y, seed + 5) < 0.35:
                        g[y][x] = moss[0] if speck(x, y, seed + 6) < 0.5 else moss[1]
                    break
    return g, owner


def rocks_textured(w, h, items, seed, light=(0.6, -0.8), ramp='m1234', water_y=None, sun_keys='OL',
                   rim=None, cool=None, cracks=None, moss=True):
    """Rounded rocks with the title's texture: the dome's light broken into a few flat facets
    by noise, dithered between steps, joints dark where one rock meets another, cracks that
    catch a lit edge, grain, moss on the tops, and a wet foot that shines where `water_y(x)`
    (the waterline) is near. No outline: the edge is the darkest step. `rim` (keys, brightest
    first) is a thin warm edge on the side facing the light; `cool` maps a shade key to a colder
    one, used on the faces turned away. Returns (grid, owner)."""
    lump = PNoise(max(64, w), 16, seed)
    tex = PNoise(max(64, w), 8, seed + 1)
    ln = math.hypot(*light)
    lx, ly = light[0] / ln, light[1] / ln
    owner = [[-1] * w for _ in range(h)]
    info = {}
    for i, (cx, ty, hw, bot) in enumerate(items):
        for x in range(cx - hw, cx + hw + 1):
            if not 0 <= x < w:
                continue
            u = (x - cx) / hw
            if abs(u) >= 1:
                continue
            top = bot - (bot - ty) * (1 - u * u) ** 0.55 + (lump(x, i * 7) - 0.5) * 7
            foot = bot - 4 * u ** 4 * (1 if bot < h else 0) + (lump(x, i * 7 + 3) - 0.5) * 3
            for y in range(max(0, int(top)), min(h, int(foot))):
                owner[y][x] = i
                info[(x, y)] = (u * 0.9, (y - bot) / max(1, bot - ty), y - top, foot - y)
    g = grid(w, h)
    stops = [-0.42, -0.12, 0.18, 0.5]
    for (x, y), (nx, ny, depth, above_foot) in info.items():
        lit = nx * lx + ny * ly + (tex(x, y) - 0.5) * 0.75 - 0.3 - (0.08 if cool else 0)
        c = ramp_pick(lit, x, y, stops, ramp, 0.05)
        if depth < 1.5 and nx * lx > -0.2:
            c = ramp[min(len(ramp) - 1, ramp.index(c) + 1)]           # the lit lip on top
        v = speck(x, y, seed + 2)
        if v < 0.035:
            c = ramp[max(0, ramp.index(c) - 1)]                       # grain
        elif v > 0.975:
            c = ramp[min(len(ramp) - 1, ramp.index(c) + 1)]
        i = owner[y][x]
        for ox, oy in ((-1, 0), (1, 0), (0, -1)):
            j = owner[y + oy][x + ox] if 0 <= y + oy < h and 0 <= x + ox < w else -1
            if j not in (-1, i) and j < i:
                c = ramp[0]                                           # the joint
        g[y][x] = c
    r = random.Random(seed)
    for _ in range(len(items) * 3 if cracks is None else cracks):     # cracks
        x, y = r.choice(list(info))
        if info[(x, y)][2] < 3:
            continue
        dx = r.choice((-1, 1))
        for k in range(r.randrange(5, 13)):
            if (x, y) not in info:
                break
            g[y][x] = ramp[0]
            side = (x + (1 if lx > 0 else -1), y)
            if side in info and g[side[1]][side[0]] != ramp[0]:
                g[side[1]][side[0]] = ramp[min(len(ramp) - 1, ramp.index(g[side[1]][side[0]]) + 1)]
            y += 1
            x += dx if r.random() < 0.45 else 0
    for x in range(w if moss else 0):                                 # moss on the tops, more in shade
        col = [y for y in range(h) if (x, y) in info]
        if not col:
            continue
        y0 = col[0]
        n = info[(x, y0)][0]
        if speck(x, 0, seed + 4) < 0.55 - n * lx * 0.4:
            for k in range(1 + int(speck(x, 1, seed + 4) * 3)):
                if (x, y0 + k) in info:
                    g[y0 + k][x] = 'G' if k == 0 and speck(x, 2, seed) > 0.5 else 'g'
            if speck(x, 3, seed) > 0.7:
                put(g, x, y0 - 1, 'G')
    if water_y:                                                       # the wet foot, and the sun in it
        for (x, y), (nx, ny, depth, above_foot) in info.items():
            if above_foot < 7 and y > water_y(x) - 10:
                c = g[y][x]
                if c in ramp and bayer(x, y) < 0.6:
                    g[y][x] = ramp[max(0, ramp.index(c) - 1)]
                if nx * lx > 0.1 and speck(x, y, seed + 7) > 0.86:
                    g[y][x] = sun_keys[0] if speck(x, y, seed + 8) > 0.4 else sun_keys[1]
                elif rim and y % 3 == 0 and nx * lx > -0.2 and speck(x // 3, y, seed + 9) > 0.9 - nx * lx * 0.15:
                    g[y][x] = rim[-1]                                 # the sun's trail on wet stone
    if rim:                                                           # sun-facing faces warmed
        for (x, y), (nx, ny, depth, above_foot) in info.items():
            if g[y][x] == ramp[-1] and nx * lx > 0.3 and bayer(x, y) < 0.12 + (nx * lx - 0.3) * 0.5:
                g[y][x] = rim[-1]
    if cool:                                                          # colder in shade
        for (x, y), (nx, ny, depth, above_foot) in info.items():
            c = g[y][x]
            if c in cool and nx * lx < -0.05 and bayer(x, y) < 0.5 + min(0.4, -nx * lx):
                g[y][x] = cool[c]
    if rim:                                                           # the warm edge toward the sun
        sx = 1 if lx > 0 else -1
        for (x, y), (nx, ny, depth, above_foot) in info.items():
            facing = nx * lx
            if facing < 0.05 or g[y][x] in 'gG':
                continue
            edge = (x + sx, y) not in info or ((x, y - 1) not in info and facing > 0.3)
            if edge:
                g[y][x] = rim[0] if speck(x, y, seed + 10) > 0.25 else rim[-1]
                inner = (x - sx, y)
                if inner in info and g[y][x - sx] in ramp and facing > 0.25 and speck(x, y, seed + 11) > 0.5:
                    g[y][x - sx] = rim[-1]
    return g, owner
