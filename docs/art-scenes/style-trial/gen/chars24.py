"""Characters, 16x24: big head, readable body, dot eyes, dark outline. Writes out24/<name>.txt"""
import os, sys
sys.path.insert(0, '../style')
from lib import sprite_text

H_DOWN = ["................", ".....KKKKKK.....", "...KKHHhhHHKK...", "..KHHhhhHHHHxK..",
          ".KHhhHHhhHHHHxK.", ".KHhHHHhHHHHxxK.", ".KHHSHHHHSHHxxK.", ".KHSSSSSSSSSSxK.",
          ".KHSSESSSSESSHK.", ".KxSSESSSSESSxK.", "..KsSSSSSSSSsK..", "...KKsSSSSsKK..."]
H_UP = ["................", ".....KKKKKK.....", "...KKHHhhHHKK...", "..KHHhhhHHHHxK..",
        ".KHhhHHhhHHHHxK.", ".KHhHHHhHHHHxxK.", ".KHHHhHHHhHHxxK.", ".KHHHHHHHHHHxxK.",
        ".KxHHHHHHHHHxxK.", ".KxxHHHHHHHHxxK.", "..KxxxxxxxxxxK..", "...KKkkkkkkKK..."]
H_LEFT = ["................", "......KKKKKK....", "....KKHHhhHHK...", "...KHhhhHHHHxK..",
          "..KHhhHHhhHHHxK.", "..KHhHHHhHHHxxK.", "..KHSSHHHhHHxxK.", ".KSSSSSHHHHHHxK.",
          ".KSESSSkHHHHHxK.", ".KSESSSkHHHHxxK.", "..KsSSSskHHxxK..", "...KKSSskKKKK..."]
B_DOWN = ["...KTTkkkkTTK...", "..KTtTTFFTTTDK..", ".KTtKtTTTTTKTDK.", ".KTtKtTTTTTKTDK.",
          ".KSsKbbbbbbKSsK.", "..KKKTTTTTDKKK..", "....KPPPPPPK....", "....KPPKKPPK....",
          "....KPPKKPPK....", "....KBBKKBBK....", "...KBBBKKBBBK...", "...KKKKKKKKKK..."]
B_DOWN1 = B_DOWN[:7] + ["....KPPKKPPK....", "....KPPKKBBK....", "....KBBKKBBBK...",
                        "...KBBBKKKKKK...", "...KKKKK........"]
B_UP = ["...KTTTTTTTTK...", "..KTtTTTTTTTDK..", ".KTtKTTTTTTKTDK.", ".KTtKTTTTTTKTDK.",
        ".KSsKbbbbbbKSsK.", "..KKKTTTTTDKKK..", "....KPPPPPPK....", "....KPPKKPPK....",
        "....KPPKKPPK....", "....KBBKKBBK....", "...KBBBKKBBBK...", "...KKKKKKKKKK..."]
B_UP1 = B_UP[:7] + B_DOWN1[7:]
B_LEFT = ["....KTkkTTK.....", "....KTtTTTDK....", "....KTKtTTDK....", "....KTKtTTDK....",
          "....KSKbbbbK....", "....KKTTTTDK....", ".....KPPPPK.....", ".....KPPPPK.....",
          ".....KPPPPK.....", ".....KBBBBK.....", "....KBBBBBK.....", "....KKKKKKK....."]
B_LEFT1 = ["....KTkkTTK.....", "....KTtTTTDK....", "...KTtKTTTDK....", "...KTKSTTTDK....",
           "....KKKbbbbK....", "....KKTTTTDK....", ".....KPPPPK.....", "....KPPKKPPK....",
           "...KPPK..KPPK...", "...KBBK..KBBK...", "..KBBBK.KBBBK...", "..KKKKK.KKKKK..."]
PARTS = {'down': (H_DOWN, B_DOWN, B_DOWN1), 'up': (H_UP, B_UP, B_UP1), 'left': (H_LEFT, B_LEFT, B_LEFT1)}


def frames(over):
    out = []
    for d, (h, b0, b1) in PARTS.items():
        for i, b in enumerate((b0, b1)):
            rows = [list(r) for r in h + b]
            for (od, y, row) in over:
                if od == d or od == f'{d}{i}':
                    rows[y] = list(row)
            if i == 1:   # a one-pixel bob on the step
                rows = [list('.' * 16)] + rows[:11] + rows[11:12] + rows[12:]
                rows = rows[:12] + rows[13:]
            for r in rows:
                assert len(r) == 16, (d, ''.join(r))
            assert len(rows) == 24
            out.append((f'{d}_{i}', rows))
    return out


def paint(fr, cmap):
    return [(n, [[cmap.get(c, c) if c != '.' else '.' for c in r] for r in g]) for n, g in fr]


SKIN = dict(S='S', s='s', k='k', E='K')
CHARS = {
  'hero': (dict(SKIN, H='U', h='n', x='u', T='B', t='c', D='b', F='R', b='y', P='2', B='r'),
           [('down', 0, '.......K..K.....'), ('down', 1, '.....KKhKKhK....'), ('up', 0, '.......K..K.....'),
            ('up', 1, '.....KKhKKhK....'), ('left', 0, '........K..K....'), ('left', 1, '......KhKKhK....')],
           "hero: young traveller from a fishing island. 16x24, big head, dot eyes, dark outline\n"
           "recolour rule: hair u U n, tunic b B c, skin k s S"),
  'corvin': (dict(SKIN, H='3', h='4', x='2', T='P', t='v', D='p', F='Y', b='Y', P='P', B='u', G='C', R='2'),
             [('down', 8, ".KHSRGRSSRGRSHK."), ('down', 9, ".KxSRRRSSRRRSxK."),
              ('left', 8, ".KRGRSSkHHHHHxK."), ('left', 9, ".KRRRSSkHHHHxxK."),
              ('down', 10, "..KHSSSSSSSSHK.."), ('down', 11, "..KHKsSSSSsKHK.."),
              ('down0', 18, "....KTTTTTTK...."), ('down0', 19, "...KTTTTTTTDK..."),
              ('down0', 20, "...KTTTTTTTDK..."), ('down0', 21, "..KTTTTTTTTTDK.."),
              ('down0', 22, "..KKBBKKKKBBKK.."), ('down0', 23, "...KKK....KKK..."),
              ('up0', 18, "....KTTTTTTK...."), ('up0', 19, "...KTTTTTTTDK..."),
              ('up0', 20, "...KTTTTTTTDK..."), ('up0', 21, "..KTTTTTTTTTDK.."),
              ('up0', 22, "..KKBBKKKKBBKK.."), ('up0', 23, "...KKK....KKK...")],
             "corvin: scholar in a long violet robe, round glasses, grey hair"),
  'villager_f': (dict(SKIN, H='Y', h='L', x='y', T='P', t='v', D='p', F='W', b='W', A='W', a='4', P='P', B='u'),
                 [('down', 1, "......KKKK......"), ('down', 0, ".......KK......."),
                  ('up', 1, "......KKKK......"), ('up', 0, ".......KK......."),
                  ('down', 13, "..KTtAAAAAATDK.."), ('down', 14, ".KTtKAAAAAAKTDK."),
                  ('down', 15, ".KTtKAAAAAAKTDK."), ('down', 16, ".KSsKAAAAAaKSsK."),
                  ('down', 17, "..KKKAAAAAaKKK.."), ('down', 18, "....KTTTTTDK...."),
                  ('left', 16, "....KSKAAAAK...."), ('left', 17, "....KKAAAAaK....")],
                 "villager_f: woman in a dress and apron, hair up in a bun\nrecolour rule: hair y Y L, dress p P v"),
}

if __name__ == '__main__':
    os.makedirs('out24', exist_ok=True)
    for name, (cmap, over, comment) in CHARS.items():
        fr = paint(frames(over), cmap)
        t = sprite_text(name, 16, 24, fr, comment) + "frame right_0 = mirror left_0\nframe right_1 = mirror left_1\n"
        open(f'out24/{name}.txt', 'w').write(t)
    print('ok')
