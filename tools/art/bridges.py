"""Every bridge and jetty in one style: warm boards laid across the way, their ends staggered,
a dark edge, piles going down into the water, and a band of shadow on the water on the side
away from the light (light from the top left). 16x16 tiles, transparent where the water or the
ground under them shows.

  bridge_v, bridge_v_n, bridge_v_s   the Vale's river bridge (north-south), with a log rail
                                     each side; _n and _s are its ends on the banks
  bridge_h                           the same running east-west
  bridge_long_h, bridge_long_pier_h, bridge_long_w, bridge_long_e,
  bridge_long_v, bridge_long_pier_v, bridge_long_n, bridge_long_s
  ford                               flat stones across a river, to step over
                                     the long bridge over a wide river: the same decks on stone
                                     piers every few spans, and stone abutments on the banks
  dock                               Saltmere's pier (north-south), no rail; dock_shore uses it
  dock_h, dock_h_shore               Nell's jetty on the Thornwick pond (east-west), and its end
                                     on a stone abutment
  dock_rail, dock_rope               the jetty's hand rail (north) and roped piles (south),
                                     fence pieces: frames post n e s w
  plank_float                        loose boards floating on the water
  dock_old, dock_old_gap, dock_old_end   Saltmere's disused jetty (north-south): grey boards,
                                     some missing, piles leaning; a stretch fallen into the
                                     water; its broken end
  slipway, slipway_water             the boat shed's slipway: two runners on sleepers, down the
                                     sand and on under the water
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


def deck_v(g, y0, y1, left, right, seed=2, shadow=True, piles=True, ends=True, shade='a'):
    """Boards running east-west, one above the other, along a north-south deck; ends between
    left..left+1 and right-1..right, a dark edge, the shadow to the right in `shade` (the
    water's dark, or the sand's where the deck rests on the shore)."""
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
                    g[y][x] = shade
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


def dock(shore=False):
    """shore: the same where it rests on the sand, its shadow the sand's dark, not the water's."""
    g = grid(16, 16)
    deck_v(g, 0, 15, 1, 13, seed=6, shade='X' if shore else 'a')
    for y in (4, 12):                                               # piles showing at the sides
        g[y][0] = g[y + 1][0] = 'u'
        g[y][15] = g[y + 1][15] = 'u'
    return g


def dock_h():
    g = grid(16, 16)
    deck_h(g, 0, 15, 1, 11, seed=7, piles=(2, 10))
    return g



RING = ['..K..', '.454.', '4...2', '3...1', '2...1', '.121.']


def dock_h_rings():
    """The jetty's boards with two iron rings let into them near the front edge, to tie up boats."""
    g = dock_h()
    for x0, y0 in ((1, 5), (9, 5)):
        for y, r in enumerate(RING):
            for x, c in enumerate(r):
                if c != '.':
                    g[y0 + y][x0 + x] = c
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


def old_board(k, along, seed):
    """A board gone grey in the weather: silver on its lit edge, a split here and there."""
    if k == 0:
        return '4' if grain(along, k, seed) < 90 else '3'
    if k == 1:
        return 'z' if grain(along, k, seed) < 40 else '3'
    return '2'


def old_deck(g, gone=(), skew=0, seed=11, shade='a'):
    """Boards east-west along a north-south deck, as `deck_v`, but grey, loose and with the
    boards in `gone` (their index down the tile) missing: the water shows through. The shadow
    to the right in `shade`."""
    for y in range(16):
        i, k = divmod(y, 4)
        if i in gone:
            continue
        lo = 1 + jag(i, seed, (0, 1, 0, 2, 1))
        hi = 13 - jag(i, seed + 3, (0, 1, 2, 0)) + (skew if i % 2 else 0)
        for x in range(lo, hi + 1):
            g[y][x] = 'm' if k == 3 else old_board(k, x, seed + i)
        g[y][lo - 1] = 'm'
        if hi + 1 < 16:
            g[y][hi + 1] = 'm'
        for x in range(hi + 2, 16):
            if (x + y) % 2 == 0:
                g[y][x] = shade


def old_pile(g, x, top, lean, ripple=True):
    """A pile out of the water, leaning by `lean` pixels over its height, a ripple at its foot
    (none on the sand)."""
    for y in range(top, 15):
        dx = round(lean * (15 - y) / max(1, 15 - top))
        for xx, c in ((x + dx, '2'), (x + dx + 1, 'm')):
            if 0 <= xx < 16:
                g[y][xx] = c
    if 0 <= x + round(lean) < 16:
        g[top][x + round(lean)] = '3'
    for xx in (x - 1, x + 2):
        if ripple and 0 <= xx < 16:
            g[15][xx] = 'D'


def dock_old(shore=False):
    """The disused jetty, north-south: grey boards, one gone, the piles out of true. shore: where
    it rests on the sand, the shadow the sand's dark and no ripples at the piles."""
    g = grid(16, 16)
    old_deck(g, gone=(2,), shade='X' if shore else 'a')
    old_pile(g, 0, 9, -0.6, ripple=not shore)
    old_pile(g, 14, 10, 0.8, ripple=not shore)
    return g


def dock_old_gap():
    """Where a stretch of it fell in: two piles leaning, a board hanging into the water from
    the one that held, another afloat."""
    g = grid(16, 16)
    old_pile(g, 2, 2, 1.5)
    old_pile(g, 12, 5, -1.2)
    for k in range(9):                                              # the hanging board, slanting down
        x, y = 3 + k, 1 + k // 2
        g[y][x], g[y + 1][x] = old_board(0, x, 3), old_board(1, x, 3)
        g[y + 2][x] = 'm'
    for x in range(5, 13):                                          # one afloat
        g[12][x] = old_board(0, x, 5)
        g[13][x] = 'm'
        if x % 2:
            g[14][x] = 'a'
    return g


def dock_old_end():
    """Its broken end: the last boards splintered off, a pile standing alone in front."""
    g = grid(16, 16)
    old_deck(g, gone=(2, 3), skew=-2)
    for x in range(2, 12):                                          # the splintered edge
        if (x * 5) % 3 == 0:
            g[8][x] = old_board(1, x, 7)
            if x % 2:
                g[9][x] = 'm'
    old_pile(g, 7, 11, 0.5)
    return g


def slipway(wet=False):
    """The boat shed's slipway, north-south: two oak runners on sleepers across, on sand; `wet`
    is its end going on under the water, the wood darker and fading into it."""
    g = grid(16, 16)
    for y in range(16):
        deep = wet and y > 6
        if y % 5 == 2:                                              # a sleeper across
            for x in range(1, 15):
                g[y][x] = 'u' if deep else ('U' if x % 6 else 'u')
                if y + 1 < 16 and not deep:
                    g[y + 1][x] = 'u'
        for x0 in (3, 11):                                          # the runners
            if deep and (y + x0) % 3 == 0:
                continue
            g[y][x0] = 'u' if deep else 'n'
            g[y][x0 + 1] = 'u' if deep else 'U'
            g[y][x0 + 2] = 'K' if deep else 'u'
    return g


def abutment(g, x0, x1, y0, y1):
    """A bank's stone abutment seen from above: flags on top, ink round them."""
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            edge = (x - x0) % 4 == 3 or (y - y0) % 4 == 3
            g[y][x] = '2' if edge else ('5' if (x + y) % 9 == 0 else '4' if ((x - x0) // 4 + (y - y0) // 4) % 3 else '3')


def bridge_long_h(pier=False):
    """The long bridge over a wide river, running east-west: the deck of bridge_h on stone. With
    pier, a stone pier stands under it, its cutwater in the water and its caps up through the
    rails."""
    g = bridge_h()
    if pier:
        for x in range(4, 12):                                    # the pier under the deck, in the water
            for y in range(12, 16):
                g[y][x] = '1' if x in (4, 11) else '4' if y == 12 else '3' if x < 8 else '2'
        for x in range(5, 11):
            g[15][x] = 'D' if x % 2 else '2'                       # water breaking on it
        for y in (0, 1, 2, 11):                                    # its caps through the rails
            for x in range(5, 11):
                g[y][x] = 'm' if x in (5, 10) else '5' if y < 2 else '4' if y == 2 else '3'
    return g


def bridge_long_end_h(west):
    """An end of the east-west long bridge on its bank: the deck rests on a stone abutment, the
    rails end on stone posts."""
    g = bridge_h()
    lo, hi = (0, 6) if west else (9, 15)
    abutment(g, lo, hi, 0, 12)
    for y in range(0, 13):
        g[y][hi + 1 if west else lo - 1] = 'm'
    for x in range(lo, hi + 1):
        g[13][x] = '3'; g[14][x] = '2'; g[15][x] = '1'             # the abutment's face, in shade below
    return g


def bridge_long_v(pier=False):
    """The long bridge running north-south: the deck of bridge_v. With pier, stone blocks take
    the place of the rails over a pier."""
    g = bridge_v()
    if pier:
        for y in range(4, 12):
            for (a, b) in ((0, 3), (12, 15)):
                for x in range(a, b + 1):
                    g[y][x] = 'm' if x in (a, b) or y in (4, 11) else '5' if y < 6 else '4' if x < 8 else '3'
    return g


def bridge_long_end_v(north):
    """An end of the north-south long bridge: the deck runs onto a stone abutment."""
    g = bridge_v()
    lo, hi = (0, 6) if north else (9, 15)
    for y in range(lo, hi + 1):
        for x in range(16):
            edge = x % 4 == 3 or (y - lo) % 4 == 3
            g[y][x] = '2' if edge else '5' if (x + y) % 9 == 0 else '4' if (x // 4 + (y - lo) // 4) % 3 else '3'
    for x in range(16):
        g[hi + 1 if north else lo - 1][x] = 'm'
    if not north:
        for x in range(16):
            g[15][x] = '2'
    return g


def ford():
    """A ford: flat stones across running water, close enough to step from one to the next; the
    water shows between them."""
    g = grid(16, 16)
    for (cx, cy, rx, ry) in ((3, 4, 3, 2.2), (10, 3, 3.5, 2.2), (6, 9, 3.5, 2.4), (13, 10, 2.6, 2),
                             (2, 13, 2.4, 1.8), (9, 14, 3.2, 1.8)):
        for y in range(16):
            for x in range(16):
                d = ((x + 0.5 - cx) / rx) ** 2 + ((y + 0.5 - cy) / ry) ** 2
                if d <= 1:
                    up = y + 0.5 < cy - ry * 0.2
                    g[y][x] = 'm' if d > 0.75 else '5' if up and x < cx else '4' if up else '3'
        for x in range(int(cx - rx) + 1, int(cx + rx)):            # the wet foot of the stone
            y = int(cy + ry) + 1
            if 0 <= y < 16 and 0 <= x < 16 and g[y][x] == '.':
                g[y][x] = 'D' if x % 2 else 'd'
    return g


def sprites():
    return [
        (TERRAIN, sprite_text('bridge_h', 16, 16, [('base', bridge_h())], 'River bridge east-west: boards across, a log rail each side (tools/art/bridges.py).')),
        (TERRAIN, sprite_text('bridge_v', 16, 16, [('base', bridge_v())], 'River bridge north-south: boards across, a log rail each side.')),
        (TERRAIN, sprite_text('bridge_v_n', 16, 16, [('base', bridge_end(True))], 'Its north end on the bank: a sill beam, the rails end on posts.')),
        (TERRAIN, sprite_text('bridge_v_s', 16, 16, [('base', bridge_end(False))], 'Its south end on the bank.')),
        (TERRAIN, sprite_text('ford', 16, 16, [('base', ford())], 'A ford: flat stones across a river, the water between them.')),
        (TERRAIN, sprite_text('bridge_long_h', 16, 16, [('base', bridge_long_h())],
                              'The long bridge over a wide river, east-west: the deck of bridge_h.')),
        (TERRAIN, sprite_text('bridge_long_pier_h', 16, 16, [('base', bridge_long_h(True))],
                              'Its span over a stone pier: a cutwater in the water, caps through the rails.')),
        (TERRAIN, sprite_text('bridge_long_w', 16, 16, [('base', bridge_long_end_h(True))], 'Its west end on a stone abutment.')),
        (TERRAIN, sprite_text('bridge_long_e', 16, 16, [('base', bridge_long_end_h(False))], 'Its east end on a stone abutment.')),
        (TERRAIN, sprite_text('bridge_long_v', 16, 16, [('base', bridge_long_v())],
                              'The long bridge north-south: the deck of bridge_v.')),
        (TERRAIN, sprite_text('bridge_long_pier_v', 16, 16, [('base', bridge_long_v(True))],
                              'Its span over a stone pier: stone blocks in place of the rails.')),
        (TERRAIN, sprite_text('bridge_long_n', 16, 16, [('base', bridge_long_end_v(True))], 'Its north end on a stone abutment.')),
        (TERRAIN, sprite_text('bridge_long_s', 16, 16, [('base', bridge_long_end_v(False))], 'Its south end on a stone abutment.')),
        (TOWN, sprite_text('dock', 16, 16, [('base', dock())], 'A pier north-south: boards across, staggered ends, shadow on the water to the right.')),
        (TOWN, sprite_text('dock_shore', 16, 16, [('base', dock(shore=True))], 'The same pier where it rests on the sand: its shadow on the sand.')),
        (TOWN, sprite_text('dock_h', 16, 16, [('base', dock_h())],
                           "Nell's jetty, east-west: boards across, a beam face, piles and shadow on the water below.")),
        (TOWN, sprite_text('dock_h_rings', 16, 16, [('base', dock_h_rings())],
                           'The same boards with two iron mooring rings.')),
        (TOWN, sprite_text('dock_h_shore', 16, 16, [('base', dock_h_shore())],
                           'its landward end: the boards rest on a stone abutment')),
        (TOWN, sprite_text('dock_rail', 16, 16, dock_rail(),
                           'Hand rail on posts, north of dock_h: frames post n e s w, like fence.')),
        (TOWN, sprite_text('dock_rope', 16, 16, dock_rope(),
                           'Piles in the water south of dock_h, a rope slung between: frames as fence.')),
        (RIVER, sprite_text('plank_float', 16, 16, [('base', plank_float())], 'Loose boards afloat, each with its shadow.')),
        (TOWN, sprite_text('dock_old', 16, 16, [('base', dock_old())], "Saltmere's disused jetty, north-south: grey boards, one missing, piles out of true.")),
        (TOWN, sprite_text('dock_old_shore', 16, 16, [('base', dock_old(shore=True))], 'Its end on the sand: the shadow on the sand, no ripples.')),
        (TOWN, sprite_text('dock_old_gap', 16, 16, [('base', dock_old_gap())], 'A stretch of it fallen into the water: leaning piles, a board hanging, one afloat.')),
        (TOWN, sprite_text('dock_old_end', 16, 16, [('base', dock_old_end())], 'Its broken end, splintered, a pile alone in front.')),
        (TOWN, sprite_text('slipway', 16, 16, [('base', slipway())], "The boat shed's slipway on the sand: two runners on sleepers.")),
        (TOWN, sprite_text('slipway_water', 16, 16, [('base', slipway(True))], 'Its end going on under the water.')),
    ]
