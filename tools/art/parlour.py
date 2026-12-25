"""Furniture for a rich, sober house: straight lines, the oak of sideboard_tall and dresser_tall
(n U u, lit in S, outline m, the light from the upper left), gold only in the details. All of it
stands against a back wall: the last 8 rows are empty, so that the feet are by the skirting, and
furnish.on_wall() lays its shadow on the wall.

console_l, console_r   a hall table with a low shelf, two cells wide: a vase with no flowers
mirror_tall            a standing mirror, clean, a thread of gold inside its frame
mirror_dusty           the same under dust, wiped only at the height of a face
toy_shelf              a child's shelf: a boat, a ball and two blocks, in order, never played with

Standard library only."""
from common import grid, sprite_text
from furnish import on_wall
from rooms import ink, put, rect, rows_at

OUT = 'assets/sprites/tiles/parlour.sprite'


def console():
    """The hall table, 32x32."""
    g = grid(32, 32)
    rect(g, 1, 7, 29, 10, 'n')                                      # the top, seen a little from above
    rect(g, 1, 11, 27, 11, 'S')                                     # its lit edge
    rect(g, 28, 7, 29, 11, 'U')
    rect(g, 2, 12, 27, 14, 'U'); rect(g, 2, 14, 27, 14, 'u')        # a shallow apron, one long drawer
    rect(g, 10, 12, 10, 13, 'u'); rect(g, 20, 12, 20, 13, 'u')
    put(g, 15, 13, 'Y')
    rect(g, 28, 12, 28, 14, 'u')
    rect(g, 4, 15, 26, 19, 'u')                                     # the back, in the shade between the legs
    rect(g, 4, 20, 26, 20, 'n'); rect(g, 4, 21, 26, 21, 'U')        # a low shelf, so that no floor shows behind
    rect(g, 4, 22, 26, 22, 'u')
    for x, c in ((2, 'n'), (27, 'U')):                              # thin legs
        rect(g, x, 15, x, 22, c); rect(g, x + 1, 15, x + 1, 22, 'u')
    g = ink(g)
    for y in range(9, 16):                                          # its shadow on the wall, as on_wall()
        put(g, 31, y, 'x' if y < 13 else '2')
    rows_at(g, 5, 0, ['.mmmm.', 'm5WW4m', '.m54m.', 'mWW54m', 'mW554m', 'mBcBBm', 'm5544m', '.m43m.', '.mmmm.'])   # the vase
    return g


def mirror():
    """The standing mirror, 16x32."""
    g = grid(16, 32)
    rect(g, 2, 1, 12, 20, 'U')
    rect(g, 2, 1, 12, 1, 'n'); rect(g, 2, 1, 2, 20, 'n'); rect(g, 12, 2, 12, 20, 'u')
    rect(g, 2, 20, 12, 20, 'u')
    rect(g, 3, 2, 11, 19, 'Y'); rect(g, 11, 3, 11, 19, 'y'); rect(g, 3, 19, 11, 19, 'y')   # the thread of gold
    for y in range(3, 19):                                          # the glass, a slant of light across it
        for x in range(4, 11):
            d = x + y
            g[y][x] = 'W' if d in (12, 13) else '5' if d in (11, 14, 17) else 'C' if d < 21 else 'c' if d > 26 else 'C'
    put(g, 3, 2, 'L')
    for x in (2, 3, 12, 13):                                        # its feet
        put(g, x, 21, 'U' if x < 8 else 'u')
    put(g, 1, 22, 'U'); put(g, 2, 22, 'u'); put(g, 12, 22, 'u'); put(g, 13, 22, 'u')
    return on_wall(g)


def mirror_dusty():
    """The same mirror under dust, wiped clean only at the height of a face."""
    g = mirror()
    for y in range(3, 19):
        for x in range(4, 11):
            d = ((x - 7) / 3.2) ** 2 + ((y - 8) / 3.4) ** 2
            if d > 1:
                g[y][x] = '4' if (x + 2 * y) % 5 else '3'
    return g


def toy_shelf():
    """The shelf of toys, 16x40."""
    g = grid(16, 40)
    rect(g, 1, 1, 13, 30, 'u')
    rect(g, 1, 1, 13, 3, 'n'); rect(g, 1, 4, 12, 4, 'S')            # the top and its lit edge
    rect(g, 1, 5, 1, 30, 'U'); rect(g, 12, 5, 12, 30, 'U')          # the sides
    rect(g, 13, 1, 13, 30, 'u')
    for y in (13, 21, 29):                                          # three shelves
        rect(g, 1, y, 12, y, 'n'); rect(g, 1, y + 1, 12, y + 1, 'U')
    rows_at(g, 3, 6, ['...W...', '..5W...', '.55WW..', '...n...', 'RRRRRRR', '.rRRRr.'])   # the boat
    rows_at(g, 4, 15, ['.oWWo.', 'oOWWoo', 'oOWWoR', 'ooWWoR', 'ooW4RR', '.RW4R.'])      # the ball, with a white band
    rows_at(g, 2, 25, ['LLLy', 'LYYy', 'LYYy', 'yyyy'])             # two blocks, apart
    rows_at(g, 8, 25, ['CCCB', 'CccB', 'CccB', 'BBBB'])
    return on_wall(g)


def sprites():
    c = console()
    one = lambda n, g, note: (OUT, sprite_text(n, 16, len(g), [('base', g)], note))
    return [one('console_l', [r[:16] for r in c], 'A hall table, its left half: a vase with no flowers.'),
            one('console_r', [r[16:] for r in c], 'A hall table, its right half: a bare top.'),
            one('mirror_tall', mirror(), 'A standing mirror with a thread of gold in its frame.'),
            one('mirror_dusty', mirror_dusty(), 'The standing mirror under dust, wiped at the height of a face.'),
            one('toy_shelf', toy_shelf(), 'A shelf of toys, all in order.')]
