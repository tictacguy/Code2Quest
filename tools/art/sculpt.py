"""Sculpted sprites, for the bosses: a body built from rounded solids (balls and eggs, limbs that
taper, soft sheets for cloth), each lit per pixel from the top left and front, then put into a ramp
of several tones. Where one solid lies over another the one behind takes a shadow, so muscles,
folds and limbs read as volumes; a solid well in front gets an inner line of ink, and the whole
figure an outline. Detail and effects (glints, teeth, flames, smoke) go on the key grid after.

  s = Sculpt(128, 128)
  s.blob(64, 60, 20, 16, SKIN)                  an egg, its depth the smaller radius
  s.limb(30, 50, 9, 22, 80, 7, SKIN, z0=4)      a tapered limb from one point to another
  s.sheet(pts, CLOTH, z=-10)                    a cloth or plate, gently rounded
  g = s.render()                                the key grid, outlined in K

Standard library only."""
import math

LX, LY, LZ = -0.5, -0.66, 0.56
_n = math.sqrt(LX * LX + LY * LY + LZ * LZ)
LX, LY, LZ = LX / _n, LY / _n, LZ / _n
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]


class Sculpt:
    def __init__(self, w, h, k=1.0):
        """A canvas w x h. With `k` every shape's coordinates and sizes are multiplied by k, so a
        figure laid out for one size can be sculpted again, as finely, at another."""
        self.w, self.h, self.k = w, h, k
        self.z = [[-1e9] * w for _ in range(h)]
        self.n = [[None] * w for _ in range(h)]
        self.ramp = [[None] * w for _ in range(h)]
        self.part = [[0] * w for _ in range(h)]
        self.lift = [[0.0] * w for _ in range(h)]
        self.flat = [[False] * w for _ in range(h)]
        self.shine_at = [[0.0] * w for _ in range(h)]
        self.grain_at = [[0.0] * w for _ in range(h)]
        self.shine = 0.0     # how glossy the shapes given from now on are: a spot of light on each
        self.grain = 0.0     # how rough: flecks a tone up or down
        self.pid = 0
        self.flat_now = False

    def _set(self, x, y, z, n, ramp, lift=0.0):
        if 0 <= x < self.w and 0 <= y < self.h and z > self.z[y][x]:
            self.z[y][x], self.n[y][x], self.ramp[y][x] = z, n, ramp
            self.part[y][x], self.lift[y][x] = self.pid, lift
            self.flat[y][x] = self.flat_now
            self.shine_at[y][x], self.grain_at[y][x] = self.shine, self.grain

    def blob(self, cx, cy, rx, ry, ramp, z=0.0, rz=None, tilt=0.0, lift=0.0, cut=None):
        """An egg seen from the front, tilted by `tilt` radians. `cut(x, y)` False skips a pixel."""
        self.pid += 1
        k = self.k
        cx, cy, rx, ry, z = cx * k, cy * k, rx * k, ry * k, z * k
        rz = (rz if rz is not None else min(rx / k, ry / k)) * k
        if cut and k != 1:
            c0 = cut
            cut = lambda x, y: c0(x / k, y / k)
        ca, sa = math.cos(tilt), math.sin(tilt)
        r = max(rx, ry) + 1
        for y in range(int(cy - r), int(cy + r) + 1):
            for x in range(int(cx - r), int(cx + r) + 1):
                if cut and not cut(x, y):
                    continue
                dx, dy = x + .5 - cx, y + .5 - cy
                u, v = (dx * ca + dy * sa) / rx, (-dx * sa + dy * ca) / ry
                d = u * u + v * v
                if d > 1:
                    continue
                hgt = math.sqrt(1 - d)
                nx, ny, nz = u / rx, v / ry, hgt / rz
                nx, ny = nx * ca - ny * sa, nx * sa + ny * ca
                k = math.sqrt(nx * nx + ny * ny + nz * nz) or 1
                self._set(x, y, z + hgt * rz, (nx / k, ny / k, nz / k), ramp, lift)

    def limb(self, x0, y0, r0, x1, y1, r1, ramp, z0=0.0, z1=None, lift=0.0):
        """A tapered limb, round in section, from (x0, y0) radius r0 to (x1, y1) radius r1."""
        self.pid += 1
        z1 = z0 if z1 is None else z1
        k = self.k
        x0, y0, r0, x1, y1, r1, z0, z1 = x0 * k, y0 * k, r0 * k, x1 * k, y1 * k, r1 * k, z0 * k, z1 * k
        vx, vy = x1 - x0, y1 - y0
        ll = vx * vx + vy * vy or 1
        r = max(r0, r1) + 1
        for y in range(int(min(y0, y1) - r), int(max(y0, y1) + r) + 1):
            for x in range(int(min(x0, x1) - r), int(max(x0, x1) + r) + 1):
                px, py = x + .5 - x0, y + .5 - y0
                t = max(0.0, min(1.0, (px * vx + py * vy) / ll))
                ax, ay = x0 + vx * t, y0 + vy * t
                rr = r0 + (r1 - r0) * t
                dx, dy = x + .5 - ax, y + .5 - ay
                d2 = dx * dx + dy * dy
                if d2 > rr * rr:
                    continue
                hgt = math.sqrt(rr * rr - d2)
                k = rr or 1
                self._set(x, y, z0 + (z1 - z0) * t + hgt, (dx / k, dy / k, hgt / k), ramp, lift)

    def sheet(self, pts, ramp, z=0.0, bulge=0.5, lift=0.0, curve=0.0):
        """A flat shape (cloth, a plate, a tablet), rounded toward its middle by `bulge`; `curve`
        turns its face to the right (+) or the left (-), as a cloth falling round a body."""
        self.pid += 1
        pts = [(p[0] * self.k, p[1] * self.k) for p in pts]
        z, bulge = z * self.k, bulge
        xs, ys = [p[0] for p in pts], [p[1] for p in pts]
        cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
        sx, sy = max(1, (max(xs) - min(xs)) / 2), max(1, (max(ys) - min(ys)) / 2)
        for y in range(int(min(ys)), int(max(ys)) + 1):
            for x in range(int(min(xs)), int(max(xs)) + 1):
                if not inside(pts, x + .5, y + .5):
                    continue
                u, v = (x + .5 - cx) / sx, (y + .5 - cy) / sy
                nx, ny = u * bulge + curve, v * bulge * .6
                nz = 1.0
                k = math.sqrt(nx * nx + ny * ny + nz * nz)
                self._set(x, y, z + (1 - min(1, u * u)) * bulge * 4, (nx / k, ny / k, nz / k), ramp, lift)

    def slab(self, x0, y0, x1, y1, ramp, z=0.0, depth=4, tilt=0.0, lift=0.0, chip=0):
        """A block of stone seen from the front and a little above and to the left: its front face
        (x0, y0)-(x1, y1) turned by `tilt` radians, its top face `depth` deep, lit, and its right
        side in shade. `chip` knocks pixels off its corners. Returns the front face's corners."""
        kk = self.k
        x0, y0, x1, y1, z, depth, chip = x0 * kk, y0 * kk, x1 * kk, y1 * kk, z * kk, depth * kk, chip * kk
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        ca, sa = math.cos(tilt), math.sin(tilt)

        def rot(x, y):
            return (cx + (x - cx) * ca - (y - cy) * sa, cy + (x - cx) * sa + (y - cy) * ca)
        f = [rot(x0, y0), rot(x1, y0), rot(x1, y1), rot(x0, y1)]
        ox, oy = depth * .55, -depth * .8
        top = [f[0], f[1], (f[1][0] + ox, f[1][1] + oy), (f[0][0] + ox, f[0][1] + oy)]
        side = [f[1], (f[1][0] + ox, f[1][1] + oy), (f[2][0] + ox, f[2][1] + oy), f[2]]
        self.flat_now = True
        for pts, n, dz in ((top, (-.15, -.7, .7), -1), (side, (.85, -.1, .5), -1), (f, (-.12 * ca, .1, 1), 0)):
            self.pid += 1
            k = math.sqrt(sum(c * c for c in n))
            n = (n[0] / k, n[1] / k, n[2] / k)
            xs, ys = [p[0] for p in pts], [p[1] for p in pts]
            for y in range(int(min(ys)), int(max(ys)) + 1):
                for x in range(int(min(xs)), int(max(xs)) + 1):
                    if not inside(pts, x + .5, y + .5):
                        continue
                    bev = 0.0
                    if dz == 0:
                        if chip:
                            near = min(math.hypot(x + .5 - px, y + .5 - py) for px, py in f)
                            if near < chip * .8:
                                continue
                        rx, ry = x + .5 - cx, y + .5 - cy                   # back into the face's own frame
                        u, v = rx * ca + ry * sa + cx, -rx * sa + ry * ca + cy
                        if u - x0 < 1.5 or v - y0 < 1.5:
                            bev = .22                                       # the chiselled edge, lit
                        elif x1 - u < 1.5 or y1 - v < 1.5:
                            bev = -.2
                    self._set(x, y, z + dz, n, ramp, lift + bev)
        self.flat_now = False
        return f

    def solid(self, x0, y0, x1, y1, fn, ramp, lift=0.0, flat=False):
        """Any shape: `fn(x, y)` at a point of the layout gives None (outside) or (z, normal, lift),
        sampled over the box (x0, y0)-(x1, y1). Stones, bark, metal pots are built on this."""
        self.pid += 1
        k = self.k
        self.flat_now = flat
        for y in range(int(y0 * k) - 1, int(y1 * k) + 2):
            for x in range(int(x0 * k) - 1, int(x1 * k) + 2):
                r = fn((x + .5) / k, (y + .5) / k)
                if r is None:
                    continue
                z, n, lf = r
                m = math.sqrt(n[0] * n[0] + n[1] * n[1] + n[2] * n[2]) or 1
                self._set(x, y, z * k, (n[0] / m, n[1] / m, n[2] / m), ramp, lift + lf)
        self.flat_now = False

    def light(self, x, y):
        n = self.n[y][x]
        if n is None:
            return None
        d = n[0] * LX + n[1] * LY + n[2] * LZ
        rim = max(0.0, n[0] * .7 + n[1] * .1 - .45) * .5          # a little light back from the right
        v = max(0.0, d) ** 1.6
        spec = 0.0
        if self.shine_at[y][x]:
            hz = math.sqrt(LX * LX + LY * LY + (LZ + 1) ** 2)
            spec = max(0.0, (n[0] * LX + n[1] * LY + n[2] * (LZ + 1)) / hz) ** 18 * self.shine_at[y][x]
        return max(0.0, min(1.0, .06 + .94 * v + rim + spec + self.lift[y][x]))

    def render(self, ink='K', inner=7.0, crease=1.6):
        inner, crease = inner * self.k, crease * self.k
        g = [['.'] * self.w for _ in range(self.h)]
        for y in range(self.h):
            for x in range(self.w):
                ramp = self.ramp[y][x]
                if ramp is None:
                    continue
                v = self.light(x, y)
                shadow = 0
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1), (1, -1), (-1, -1)):
                    qx, qy = x + dx, y + dy
                    if 0 <= qx < self.w and 0 <= qy < self.h and self.part[qy][qx] != self.part[y][x]:
                        dz = self.z[qy][qx] - self.z[y][x]
                        if dz > crease:
                            shadow = max(shadow, 2 if dz > inner * .6 else 1.5)
                n = len(ramp) - 1
                gr = self.grain_at[y][x]
                if gr:
                    v2 = (x * 2246822519 + y * 3266489917) & 0xffffffff
                    v2 = ((v2 ^ (v2 >> 15)) * 668265263) & 0xffffffff
                    hsh = ((v2 ^ (v2 >> 13)) & 1023) / 1023
                    v += (1 / n if hsh > 1 - gr * .12 else -1 / n if hsh < gr * .12 else 0)
                if self.flat[y][x]:
                    v2 = (x * 374761393 + y * 668265263) & 0xffffffff
                    v2 = ((v2 ^ (v2 >> 13)) * 1274126177) & 0xffffffff
                    grain = ((v2 ^ (v2 >> 16)) & 1023) / 1023
                    k = v * n - shadow * .9 - (.8 if grain > .93 else 0)
                else:
                    k = v * n + (BAYER[y % 4][x % 4] / 16 - .5) * .22 - shadow * .9
                g[y][x] = ramp[max(0, min(n, int(k + .5)))]
        out = [r[:] for r in g]
        for y in range(self.h):
            for x in range(self.w):
                if g[y][x] == '.':
                    if any(0 <= x + dx < self.w and 0 <= y + dy < self.h and g[y + dy][x + dx] != '.'
                           for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                        out[y][x] = ink
                    continue
                for dx, dy in ((1, 0), (0, 1), (-1, 0), (0, -1)):         # a solid well in front: a line
                    qx, qy = x + dx, y + dy
                    if 0 <= qx < self.w and 0 <= qy < self.h and self.ramp[qy][qx] is not None \
                            and self.part[qy][qx] != self.part[y][x] and self.z[qy][qx] - self.z[y][x] > inner:
                        out[y][x] = ink
                        break
        return out


def rim(g, s, keys=None, d=(1.0, -0.35), cut=.25):
    """Light round the edge of the figure from one side, direction `d` (x right, y down): on the
    outermost pixels whose surface faces that way, `keys` (dim, bright) or, with None, the top of
    each pixel's own ramp. For the glow of fire or magic behind a boss, or the arena's lamps."""
    ln = math.hypot(*d)
    dx0, dy0 = d[0] / ln, d[1] / ln
    h, w = len(g), len(g[0])
    src = [r[:] for r in g]
    for y in range(h):
        for x in range(w):
            n = s.n[y][x]
            if n is None or src[y][x] == 'K':
                continue
            edge = any(not (0 <= x + ex < w and 0 <= y + ey < h) or s.ramp[y + ey][x + ex] is None
                       for ex, ey in ((1, 0), (-1, 0), (0, 1), (0, -1), (2, 0), (-2, 0), (0, -2)))
            if not edge:
                continue
            f = n[0] * dx0 + n[1] * dy0
            if f > cut:
                if keys is None:
                    g[y][x] = s.ramp[y][x][-1]
                else:
                    g[y][x] = keys[1] if f > .6 else keys[0]


def fist(s, x, y, r, ramp, z=0.0, down=False, side=1):
    """A clenched fist about r across: the back of the hand, four knuckles in a row along its top
    (or its bottom, `down`, when it is planted on the ground) and the thumb across the front."""
    s.blob(x, y, r, r * .85, ramp, z=z, rz=r * .8)
    ky = y + (r * .55 if down else -r * .55)
    for k in range(4):
        s.blob(x - r * .62 + k * r * .41, ky, r * .3, r * .28, ramp, z=z + r * .55, rz=r * .3)
    s.blob(x - side * r * .35, y + (-r * .1 if down else r * .3), r * .42, r * .26, ramp, z=z + r * .7, rz=r * .3,
           tilt=side * .4)


def arm(s, sx, sy, ex, ey, hx, hy, r, ramp, z=0.0, dz=(4, 8)):
    """A heavy arm from the shoulder (sx, sy) by the elbow (ex, ey) to the wrist (hx, hy): the
    deltoid, the biceps bulging on the upper arm, a forearm thicker toward the elbow."""
    s.limb(sx, sy, r, ex, ey, r * .82, ramp, z0=z, z1=z + dz[0])
    mx, my = sx + (ex - sx) * .55, sy + (ey - sy) * .55
    s.blob(mx, my, r * .75, r * .95, ramp, z=z + dz[0] * .5 + r * .25, rz=r * .6,
           tilt=math.atan2(ey - sy, ex - sx) + math.pi / 2)
    s.limb(ex, ey, r * .9, hx, hy, r * .72, ramp, z0=z + dz[0], z1=z + dz[1])
    fx, fy = ex + (hx - ex) * .3, ey + (hy - ey) * .3
    s.blob(fx, fy, r * .82, r * .9, ramp, z=z + dz[0] + r * .2, rz=r * .55,
           tilt=math.atan2(hy - ey, hx - ex) + math.pi / 2)


def _along(x0, y0, x1, y1, t):
    return x0 + (x1 - x0) * t, y0 + (y1 - y0) * t


def _ang(x0, y0, x1, y1):
    return math.atan2(y1 - y0, x1 - x0) + math.pi / 2


def brawn_arm(s, sx, sy, ex, ey, hx, hy, r, ramp, z=0.0, dz=(4, 8), side=1):
    """A heavy arm in masses, not a tube: the round deltoid over the shoulder, biceps in front and
    triceps behind on the upper arm, a knob of elbow, the forearm thick by the elbow and narrowing
    to the wrist. `side` is the side of the body it hangs from (-1 left, 1 right)."""
    ua, fa = _ang(sx, sy, ex, ey), _ang(ex, ey, hx, hy)
    ze, zh = z + dz[0], z + dz[1]
    s.limb(sx, sy, r * .8, ex, ey, r * .62, ramp, z0=z - 2, z1=ze - 2)                 # the core
    s.limb(ex, ey, r * .66, hx, hy, r * .5, ramp, z0=ze - 2, z1=zh - 2)
    tx, ty = _along(sx, sy, ex, ey, .55)
    nx, ny = math.cos(ua), math.sin(ua)
    s.blob(tx - nx * side * r * .3, ty - ny * side * r * .3, r * .62, r * .95, ramp, z=z + (ze - z) * .55 - 1,
           rz=r * .55, tilt=ua)                                                          # triceps
    bx, by = _along(sx, sy, ex, ey, .5)
    s.blob(bx + nx * side * r * .28, by + ny * side * r * .28, r * .72, r * 1.0, ramp, z=z + (ze - z) * .5 + r * .3,
           rz=r * .7, tilt=ua)                                                           # biceps
    s.blob(ex, ey, r * .55, r * .5, ramp, z=ze, rz=r * .45)                              # the elbow
    fx, fy = _along(ex, ey, hx, hy, .3)
    s.blob(fx, fy, r * .78, r * .95, ramp, z=ze + r * .25, rz=r * .6, tilt=fa)           # forearm
    gx, gy = _along(ex, ey, hx, hy, .7)
    s.blob(gx, gy, r * .55, r * .75, ramp, z=ze + (zh - ze) * .7, rz=r * .45, tilt=fa)
    s.blob(sx + side * r * .15, sy - r * .1, r * 1.05, r * .95, ramp, z=z + r * .35, rz=r * .8)   # deltoid


def brawn_torso(s, cx, cy, w, h, ramp, z=0.0, belly=1.0, rows_=True):
    """A heavy chest and belly in masses: the trapezius sloping to the neck, two broad pectorals,
    the belly (with its rows of muscle, `rows_`, or round and soft without), the obliques at the
    sides, the lats flaring behind."""
    for side in (-1, 1):
        s.blob(cx + side * w * .42, cy - h * .05, w * .26, h * .42, ramp, z=z - 3, rz=w * .22, tilt=side * .25)   # lats
        s.blob(cx + side * w * .28, cy - h * .42, w * .3, h * .14, ramp, z=z - 1, rz=h * .12, tilt=side * .5)    # traps
    bz = w * (.2 if rows_ else .3)
    s.blob(cx, cy + h * .25, w * .48 * belly, h * .42, ramp, z=z + 2, rz=bz)              # the belly under it all
    for side in (-1, 1):
        s.blob(cx + side * w * .24, cy - h * .16, w * .27, h * .22, ramp, z=z + 4 + bz * .4, rz=w * .14,
               tilt=-side * .15)                                                          # pectorals
        s.blob(cx + side * w * .38, cy + h * .22, w * .14, h * .26, ramp, z=z + 2 + bz * .5, rz=w * .1, tilt=side * .2)  # obliques
        if rows_:
            for row in range(3):
                s.blob(cx + side * w * .1, cy + h * (.12 + row * .14), w * .1, h * .075, ramp, z=z + 1 + bz - row * .4,
                       rz=w * .06)                                                        # the belly rows


def brawn_leg(s, hx, hy, kx, ky, ax, ay, r, ramp, z=0.0, foot=None):
    """A heavy leg: the thigh in two masses, the knee, the calf bulging behind the shin."""
    s.limb(hx, hy, r * .8, kx, ky, r * .6, ramp, z0=z - 2, z1=z)
    s.limb(kx, ky, r * .55, ax, ay, r * .45, ramp, z0=z, z1=z + 1)
    ta = _ang(hx, hy, kx, ky)
    tx, ty = _along(hx, hy, kx, ky, .45)
    s.blob(tx, ty, r * .85, r * 1.05, ramp, z=z + r * .2, rz=r * .65, tilt=ta)
    tx, ty = _along(hx, hy, kx, ky, .78)
    s.blob(tx - r * .2, ty, r * .5, r * .55, ramp, z=z + r * .45, rz=r * .4)
    s.blob(kx, ky, r * .5, r * .45, ramp, z=z + r * .5, rz=r * .4)
    cx, cy = _along(kx, ky, ax, ay, .35)
    s.blob(cx, cy, r * .62, r * .8, ramp, z=z + r * .2, rz=r * .5, tilt=_ang(kx, ky, ax, ay))
    if foot:
        s.blob(ax + foot[0], ay + foot[1], r * .9, r * .42, foot[2], z=z + r * .6, rz=r * .4)


def inside(pts, x, y):
    c = False
    j = len(pts) - 1
    for i in range(len(pts)):
        xi, yi = pts[i]
        xj, yj = pts[j]
        if (yi > y) != (yj > y) and x < (xj - xi) * (y - yi) / (yj - yi) + xi:
            c = not c
        j = i
    return c


def put(g, x, y, k):
    x, y = int(round(x)), int(round(y))
    if 0 <= y < len(g) and 0 <= x < len(g[0]) and k and k != '.':
        g[y][x] = k


def rows(g, x0, y0, rr):
    for dy, r in enumerate(rr):
        for dx, k in enumerate(r):
            put(g, x0 + dx, y0 + dy, k)


def over(g, k, keep='.'):
    """Pixels of key k only where the grid is still empty (for effects behind the figure)."""
    return lambda x, y: g[y][x] == keep


def flame(g, x0, y0, h, w, keys=('R', 'o', 'O', 'L', 'W'), seed=0, behind=True):
    """A licking flame rising from (x0, y0), h tall, w wide at the base, hot at the core."""
    for y in range(int(y0 - h), int(y0) + 1):
        t = max(0.0, min(1.0, (y0 - y) / h))
        half = w / 2 * (1 - t) ** .7 * (1 + .35 * math.sin(t * 9 + seed))
        cx = x0 + math.sin(t * 5 + seed) * w * .25 * t
        for x in range(int(cx - half - 1), int(cx + half) + 2):
            d = abs(x + .5 - cx) / max(.5, half)
            if d > 1:
                continue
            heat = (1 - d) * (1 - t * .7)
            k = keys[min(len(keys) - 1, int(heat * len(keys) * 1.1))]
            if 0 <= y < len(g) and 0 <= x < len(g[0]) and (not behind or g[y][x] == '.'):
                g[y][x] = k


def smoke(g, pts, keys=('2', '3', '4'), behind=True):
    """Soft puffs of smoke at (x, y, r) each, darker at the bottom."""
    for (cx, cy, r) in pts:
        for y in range(int(cy - r), int(cy + r) + 1):
            for x in range(int(cx - r), int(cx + r) + 1):
                d = ((x + .5 - cx) ** 2 + (y + .5 - cy) ** 2) / (r * r)
                if d > 1 or not (0 <= y < len(g) and 0 <= x < len(g[0])):
                    continue
                if behind and g[y][x] != '.' and g[y][x] not in keys:
                    continue
                lit = (cx - x) * .5 + (cy - y) * .7
                k = keys[2] if lit > r * .3 else keys[1] if lit > -r * .3 else keys[0]
                if d > .8 and BAYER[y % 4][x % 4] < 8:
                    continue
                g[y][x] = k


def aura(g, keys, r=2, behind=True):
    """A glow of `keys` (inner first) round the figure, r pixels out, broken by a dither at the edge."""
    h, w = len(g), len(g[0])
    src = [row[:] for row in g]
    for y in range(h):
        for x in range(w):
            if src[y][x] != '.':
                continue
            best = None
            for dy in range(-r, r + 1):
                for dx in range(-r, r + 1):
                    qx, qy = x + dx, y + dy
                    if 0 <= qx < w and 0 <= qy < h and src[qy][qx] not in ('.',) + tuple(keys):
                        d = abs(dx) + abs(dy)
                        if best is None or d < best:
                            best = d
            if best is not None and best <= r and (best < r or BAYER[y % 4][x % 4] < 8):
                g[y][x] = keys[min(len(keys) - 1, best - 1)]
