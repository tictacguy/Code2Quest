"""Every bridge and jetty in one style: warm boards laid across the way, their ends staggered,
a dark edge, piles going down into the water, and a band of shadow on the water on the side
away from the light (light from the top left). 16x16 tiles, transparent where the water or the
ground under them shows.

  bridge_v, bridge_v_n, bridge_v_s   the Vale's river bridge (north-south), with a log rail
                                     each side; _n and _s are its ends on the banks
  bridge_h                           the same running east-west
  dock                               Saltmere's pier (north-south), no rail; dock_shore uses it
  dock_h, dock_h_shore               Nell's jetty on the Thornwick pond (east-west), and its end
                                     on a stone abutment
  dock_rail, dock_rope               the jetty's hand rail (north) and roped piles (south),
                                     fence pieces: frames post n e s w
  plank_float                        loose boards floating on the water
Standard library only."""
import math

from common import grid, sprite_text

TERRAIN = 'assets/sprites/tiles/terrain.sprite'
TOWN = 'assets/sprites/tiles/town.sprite'
RIVER = 'assets/sprites/tiles/river.sprite'


def jag(i, seed, choices):
    """A fixed pick per board: where its end falls, so the ends are staggered but repeat."""
    v = (i * 2654435761 + seed * 40503) & 0xffff
    return choices[v % len(choices)]


def grain(x, y, seed):
    return ((x * 73 + y * 151 + seed * 29) * 2654435761 >> 7) & 0xff


def board(k, along, seed):
    """The colour of a pixel of a board, `k` across it (0 lit edge .. 2 shaded edge), `along` its
    length: warm tan, a sunlit edge, a darker grain fleck here and there."""
    if k == 0:
        return 'q' if grain(along, k, seed) < 70 else 'n'
    if k == 1:
        return 'U' if grain(along, k, seed) < 22 else 'n'
    return 'U'


def deck_h(g, x0, x1, top, bottom, seed=1, beam=True, shadow=True, piles=(2,)):
    """Boards running north-south side by side along an east-west deck, top ends between
    top..top+2, a beam face under the deck and the shadow under that."""
    for x in range(x0, x1 + 1):
        i, k = divmod(x, 4)
        t = top + jag(i, seed, (0, 1, 2, 1))
        b = bottom - jag(i, seed + 7, (0, 0, 1))
        for y in range(t, b + 1):
            g[y][x] = 'u' if k == 3 else board(k, y, seed + i)
        if t - 1 >= 0:
            g[t - 1][x] = 'm'
        for y in range(b + 1, bottom + 1):
            g[y][x] = 'U'
        if beam:
            g[bottom + 1][x] = 'U'
            g[bottom + 2][x] = 'u'
        if shadow:
            for y in range(bottom + 3, 16):
                if (x + y) % 2 == 0 or y == bottom + 3:
                    g[y][x] = 'a'
    for px in piles:
        for y in range(bottom + 1, 16):
            g[y][px], g[y][px + 1] = 'U', 'u'
        g[15][px - 1] = g[15][px + 2] = 'D'


def deck_v(g, y0, y1, left, right, seed=2, shadow=True, piles=True, ends=True):
    """Boards running east-west, one above the other, along a north-south deck; ends between
    left..left+1 and right-1..right, a dark edge, the shadow on the water to the right."""
    for y in range(y0, y1 + 1):
        i, k = divmod(y, 4)
        lo = left + jag(i, seed, (0, 1, 0, 1, 1)) if ends else left
        hi = right - jag(i, seed + 3, (0, 1, 1, 0)) if ends else right
        for x in range(lo, hi + 1):
            g[y][x] = 'u' if k == 3 else board(k, x, seed + i)
        if ends and lo - 1 >= 0:
            g[y][lo - 1] = 'm'
        if ends and hi + 1 < 16:
            g[y][hi + 1] = 'm'
        if shadow:
            for x in range(hi + 2, 16):
                if (x + y) % 2 == 0:
                    g[y][x] = 'a'
    if piles:
        for y in (y0 + 5, y0 + 6):
            if y <= y1:
                g[y][left - 1] = 'u'
                g[y][right + 1] = 'u'


def rails_v(g, y0, y1):
    """A log rail along each side of a north-south bridge: lit on its left, a dark edge outside,
    a post through it every half tile."""
    for y in range(y0, y1 + 1):
        g[y][0], g[y][1], g[y][2] = 'm', 'n', 'U'
        g[y][13], g[y][14], g[y][15] = 'n', 'U', 'm'
        if y % 8 == 4:
            g[y][1] = g[y][14] = 'u'


def bridge_v():
    g = grid(16, 16)
    deck_v(g, 0, 15, 3, 12, seed=4, shadow=False, piles=False, ends=False)
    rails_v(g, 0, 15)
    return g


def bridge_end(north):
    """Where the bridge meets the bank: the deck stops on a sill beam, the rails end on posts."""
    g = grid(16, 16)
    if north:
        deck_v(g, 7, 15, 3, 12, seed=4, shadow=False, piles=False, ends=False)
        rails_v(g, 7, 15)
        sill, posts = 6, range(3, 8)
    else:
        deck_v(g, 0, 8, 3, 12, seed=4, shadow=False, piles=False, ends=False)
        rails_v(g, 0, 8)
        sill, posts = 9, range(8, 13)
    for x in range(2, 14):
        g[sill][x] = 'u'
    for x in (1, 14):
        for y in posts:
            g[y][x - 1:x + 2] = list('mnu') if x < 8 else list('nUm')
        g[posts[0]][x - 1:x + 2] = list('mqm') if x < 8 else list('mqm')
    return g


def bridge_h():
    g = grid(16, 16)
    deck_h(g, 0, 15, 3, 10, seed=5, piles=(6,))
    for x in range(16):                                             # log rails along both sides
        g[1][x], g[2][x] = 'm', 'n'
        g[11][x] = 'U' if g[11][x] != 'u' else 'u'
    return g


def dock():
    g = grid(16, 16)
    deck_v(g, 0, 15, 1, 13, seed=6)
    for y in (4, 12):                                               # piles showing at the sides
        g[y][0] = g[y + 1][0] = 'u'
        g[y][15] = g[y + 1][15] = 'u'
    return g


def dock_h():
    g = grid(16, 16)
    deck_h(g, 0, 15, 1, 11, seed=7, piles=(2, 10))
    return g


def stones(g, x0, x1, y0, y1, seed):
    """A face of dressed stones, courses of 3 rows staggered, lit on top."""
    for cy in range(y0, y1 + 1, 3):
        off = (cy * 7 + seed) % 5
        for y in range(cy, min(cy + 3, y1 + 1)):
            for x in range(x0, x1 + 1):
                k = (x + off) % 5
                row = y - cy
                g[y][x] = '1' if k == 0 else ('4' if row == 0 else '3' if row == 1 else '2')
                if row == 0 and k == 1:
                    g[y][x] = '5'


def dock_h_shore():
    """The landward end of the jetty: the boards rest on a stone abutment, its top in flags,
    its face toward the viewer in coursed stone."""
    g = grid(16, 16)
    deck_h(g, 0, 8, 1, 11, seed=7, shadow=False, piles=())
    for y in range(0, 12):
        for x in range(9, 16):
            edge = (x - 9) % 4 == 3 or y % 4 == 3
            g[y][x] = '2' if edge else ('5' if (x + y) % 9 == 0 else '4' if ((x - 9) // 4 + y // 4) % 3 else '3')
    for y in range(16):
        g[y][9] = 'm'
    for x in range(9, 16):
        g[0][x] = 'm'
    stones(g, 10, 15, 12, 15, 7)
    return g


def dock_rail():
    """North side of the jetty: posts on the deck's edge, a hand rail across their tops."""
    post = grid(16, 16)
    post[5][6:10] = list('mmmm')
    post[6][6:10] = list('mqnm')
    for y in range(7, 16):
        post[y][6:10] = list('mnUm')

    def rail(x0, x1):
        g = grid(16, 16)
        for x in range(x0, x1 + 1):
            g[6][x], g[7][x], g[8][x] = 'm', 'n', 'U'
            g[9][x] = 'm'
        return g
    return [('post', post), ('n', grid(16, 16)), ('e', rail(10, 15)), ('s', grid(16, 16)), ('w', rail(0, 5))]


def dock_rope():
    """South side, in the water: piles with a rope slung between them, ripples at their feet."""
    post = grid(16, 16)
    for y in range(0, 11):
        post[y][6:10] = list('mnUu')
        post[y][10] = 'm'
    post[0][6:11] = list('mmmmm')
    post[1][6:10] = list('mqnU')
    post[11][5:11] = list('DmmmmD')
    post[12][6:10] = list('aaaa')
    post[12][5] = post[12][10] = 'D'

    def rope(x0, x1):
        g = grid(16, 16)
        for x in range(x0, x1 + 1):
            t = (x - x0) / max(1, x1 - x0)
            near = t if x0 > 8 else 1 - t
            y = 2 + round(2 * math.sin(near * math.pi / 2))
            g[y][x] = 'Z'
            g[y + 1][x] = 'z'
        return g
    return [('post', post), ('n', grid(16, 16)), ('e', rope(11, 15)), ('s', grid(16, 16)), ('w', rope(0, 5))]


def plank_float():
    """Three loose boards afloat, staggered, each with its shadow on the water."""
    g = grid(16, 16)
    for (y, x0, x1) in ((2, 1, 12), (7, 4, 15), (12, 0, 10)):
        for x in range(x0, x1 + 1):
            g[y][x] = 'm'
            g[y + 1][x] = board(0, x, y)
            g[y + 2][x] = board(1, x, y)
            g[y + 3][x] = 'U'
            if y + 4 < 16 and (x + y) % 2 == 0:
                g[y + 4][x] = 'a'
        for yy in range(y, y + 4):
            g[yy][x0 - 1 if x0 else x0] = 'm'
            if x1 + 1 < 16:
                g[yy][x1 + 1] = 'm'
    return g


def sprites():
    return [
        (TERRAIN, sprite_text('bridge_h', 16, 16, [('base', bridge_h())], 'River bridge east-west: boards across, a log rail each side (tools/art/bridges.py).')),
        (TERRAIN, sprite_text('bridge_v', 16, 16, [('base', bridge_v())], 'River bridge north-south: boards across, a log rail each side.')),
        (TERRAIN, sprite_text('bridge_v_n', 16, 16, [('base', bridge_end(True))], 'Its north end on the bank: a sill beam, the rails end on posts.')),
        (TERRAIN, sprite_text('bridge_v_s', 16, 16, [('base', bridge_end(False))], 'Its south end on the bank.')),
        (TOWN, sprite_text('dock', 16, 16, [('base', dock())], 'A pier north-south: boards across, staggered ends, shadow on the water to the right.')),
        (TOWN, sprite_text('dock_h', 16, 16, [('base', dock_h())],
                           "Nell's jetty, east-west: boards across, a beam face, piles and shadow on the water below.")),
        (TOWN, sprite_text('dock_h_shore', 16, 16, [('base', dock_h_shore())],
                           'its landward end: the boards rest on a stone abutment')),
        (TOWN, sprite_text('dock_rail', 16, 16, dock_rail(),
                           'Hand rail on posts, north of dock_h: frames post n e s w, like fence.')),
        (TOWN, sprite_text('dock_rope', 16, 16, dock_rope(),
                           'Piles in the water south of dock_h, a rope slung between: frames as fence.')),
        (RIVER, sprite_text('plank_float', 16, 16, [('base', plank_float())], 'Loose boards afloat, each with its shadow.')),
    ]
