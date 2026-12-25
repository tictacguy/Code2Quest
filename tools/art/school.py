"""The school of Thornwick, in the oak of the desk in saltmere.py (n U u, lit in S, outline m):

desk_dusty             a pupil's small desk nobody uses, its top grey with dust
desk_carved            the sixth one, clean, a crooked N cut in its top
desk_teacher_l, _r     the teacher's desk, two cells wide, the class register open on its west half
blackboard_fish        the blackboard of homes.py with the sum answered: a fish in chalk

Standard library only."""
import homes
from common import grid, sprite_text
from rooms import ink, put, rect, rows_at

OUT = 'assets/sprites/tiles/school.sprite'


def pupil(top):
    """A desk for one, 16x16; top(g) dresses its flat top, columns 1-12 of rows 4-9."""
    g = grid(16, 16)
    rect(g, 1, 3, 14, 9, 'n'); rect(g, 1, 3, 12, 3, 'S'); rect(g, 14, 3, 14, 9, 'U')
    rect(g, 1, 10, 13, 10, 'U'); rect(g, 1, 11, 13, 11, 'u'); rect(g, 14, 9, 14, 11, 'u')
    top(g)
    for x in (1, 13):
        rect(g, x, 12, x, 14, 'U'); rect(g, x + 1, 12, x + 1, 14, 'u')
    return ink(g)


def dust(g):
    for y in range(3, 10):
        for x in range(1, 14):
            if (x * 3 + y * 5) % 11 not in (0, 4) and not (y == 9 and x % 3):
                g[y][x] = '4' if y < 6 or (x + y) % 3 else '3'


def carved(g):
    rows_at(g, 4, 4, ['u....u', 'uu...u', 'u.u.u.', 'u..uu.', '.u..u.'])   # a crooked N


def teacher():
    """32x24: a wide desk seen from the class, a closed front, the register open on it."""
    g = grid(32, 24)
    rect(g, 1, 5, 30, 12, 'n'); rect(g, 1, 5, 28, 5, 'S'); rect(g, 30, 5, 30, 12, 'U')
    rect(g, 1, 13, 30, 13, 'S')
    rect(g, 2, 14, 29, 21, 'U'); rect(g, 29, 14, 29, 21, 'u'); rect(g, 2, 14, 29, 14, 'u')
    for x in (4, 13, 22):                                           # three panels
        rect(g, x, 16, x + 6, 19, 'u'); rect(g, x + 1, 17, x + 5, 19, 'n')
    rect(g, 2, 22, 29, 22, 'u')
    rows_at(g, 3, 5, ['.WWWWmWWWW.', 'WWWWWmWWWWW', 'W444WmW444W', 'WWWWWmWWWWW', 'W444WmW444W', '54444m44445'])   # the register
    rows_at(g, 19, 6, ['.mmm.', 'mBBBm', 'mbbbm', '.mmm.'])         # an inkwell
    rows_at(g, 25, 6, ['W..', '.W.', '..W'])                        # a stick of chalk
    return ink(g)


def blackboard_fish():
    g = homes.blackboard()
    rect(g, 8, 11, 13, 14, 'g'); rect(g, 13, 11, 13, 14, 'g')
    rows_at(g, 8, 11, ['.WW.W', 'W4WWW', '.WW.W'])
    return g


def sprites():
    one = lambda n, g, note: (OUT, sprite_text(n, len(g[0]), len(g), [('base', g)], note))
    t = teacher()
    return [one('desk_dusty', pupil(dust), "A pupil's small desk, grey with dust."),
            one('desk_carved', pupil(carved), "A pupil's small desk, clean, a crooked N cut in it."),
            one('desk_teacher_l', [r[:16] for r in t], "The teacher's desk, its west half: the class register open."),
            one('desk_teacher_r', [r[16:] for r in t], "The teacher's desk, its east half: an inkwell and a stick of chalk."),
            one('blackboard_fish', blackboard_fish(), 'The blackboard, two and two answered with a fish.')]
