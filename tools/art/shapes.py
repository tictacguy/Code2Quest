"""Shapes for drawing creatures and scenery from code: a key grid with shaded ellipses and
polygons, lines, hand-drawn rows and outlines. Light comes from the top left. Used by
monsters.py and wilds.py. Standard library only."""
import math


class Canvas:
    def __init__(self, w, h):
        self.w, self.h = w, h
        self.g = [['.'] * w for _ in range(h)]

    def put(self, x, y, c):
        x, y = int(round(x)), int(round(y))
        if 0 <= x < self.w and 0 <= y < self.h and c:
            self.g[y][x] = c

    def get(self, x, y):
        if 0 <= x < self.w and 0 <= y < self.h:
            return self.g[y][x]
        return '.'

    def shade(self, light, ramp):
        """light in about -1..1 -> a key from the ramp (dark to light), in flat bands."""
        t = max(0, min(len(ramp) - 1, (light + 1) / 2 * (len(ramp) - 1)))
        i = int(t)
        return ramp[i + 1 if t - i > .5 and i + 1 < len(ramp) else i]

    def ellipse(self, cx, cy, rx, ry, ramp, lx=-.55, ly=-.75, bias=0.0, mask=None):
        for y in range(self.h):
            for x in range(self.w):
                nx, ny = (x + .5 - cx) / rx, (y + .5 - cy) / ry
                d = nx * nx + ny * ny
                if d > 1:
                    continue
                if mask and not mask(x, y):
                    continue
                nz = math.sqrt(max(0, 1 - d))
                light = nx * lx + ny * ly + nz * .35 + bias
                self.put(x, y, self.shade(light, ramp))

    def poly(self, pts, ramp, lx=-.55, ly=-.75, bias=0.0, flat=None):
        xs = [p[0] for p in pts]
        ys = [p[1] for p in pts]
        cx, cy = sum(xs) / len(xs), sum(ys) / len(ys)
        sx = max(1, (max(xs) - min(xs)) / 2)
        sy = max(1, (max(ys) - min(ys)) / 2)
        for y in range(self.h):
            for x in range(self.w):
                if inside(pts, x + .5, y + .5):
                    if flat:
                        self.put(x, y, flat)
                        continue
                    nx, ny = (x + .5 - cx) / sx, (y + .5 - cy) / sy
                    self.put(x, y, self.shade(nx * lx + ny * ly + bias, ramp))

    def line(self, x0, y0, x1, y1, c, w=1):
        n = int(max(abs(x1 - x0), abs(y1 - y0)) * 2) + 1
        for k in range(n + 1):
            t = k / n
            x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
            for dx in range(w):
                for dy in range(w):
                    self.put(x + dx - (w - 1) / 2, y + dy - (w - 1) / 2, c)

    def rows(self, x, y, rows):
        """Stamp hand-drawn rows; '.' leaves what is there, ' ' too."""
        for j, r in enumerate(rows):
            for i, c in enumerate(r):
                if c not in '. ':
                    self.put(x + i, y + j, c)

    def outline(self, ink='K'):
        """Ink every empty pixel that touches a filled one (4 neighbours)."""
        g = self.g
        out = [row[:] for row in g]
        for y in range(self.h):
            for x in range(self.w):
                if g[y][x] != '.':
                    continue
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    if self.get(x + dx, y + dy) not in ('.', ink):
                        out[y][x] = ink
                        break
        self.g = out

    def text(self):
        return [''.join(r) for r in self.g]


def inside(pts, x, y):
    n = len(pts)
    c = False
    j = n - 1
    for i in range(n):
        xi, yi = pts[i]
        xj, yj = pts[j]
        if (yi > y) != (yj > y) and x < (xj - xi) * (y - yi) / (yj - yi) + xi:
            c = not c
        j = i
    return c


def layered(w, h, parts, ink='K'):
    """Draw each part on its own sheet, ink its outline, then stack the sheets back to front, so
    a near leg or a head gets a line where it crosses the body."""
    c = Canvas(w, h)
    for part in parts:
        s = Canvas(w, h)
        part(s)
        s.outline(ink)
        for y in range(h):
            for x in range(w):
                if s.g[y][x] != '.':
                    c.g[y][x] = s.g[y][x]
    return c
