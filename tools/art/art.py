"""Code2Quest art generators.

    python3 tools/art/art.py write [GROUP...]   write the generated sprites into assets/
    python3 tools/art/art.py check [GROUP...]   fail if assets/ differs from the generators, or
                                                (with no group) a map's scarps from its .levels,
                                                or an object's base spilling off its cells (feet.py)
    python3 tools/art/art.py preview people OUT.png [--scale N]   every person: front, back, side, step
    python3 tools/art/art.py battle OUTDIR       the vale battle field, its foreground and the party's back views, as PNG

Groups: terrain, village, objects, people, monsters, bosses, items, wilds, yard, interior, rooms, thornwick, banners,
scenes, bridges, buildings, houses, saltmere, scarps, coast, story (assets/story.toml and the story frames), vale,
emotes, hiding, homes, keep, grotto, lair, foes, ebb, trades, parlour, school, barn, tavern. Standard library only.
"""
import os
import sys

import banners
import barn
import beasts
import bridges
import bushes
import buildings
import canals
import coast
import ebb
import bosses
import common
import emotes
import feet
import foes
import grotto
import hiding
import homes
import houses
import interior
import items
import keep
import lair
import levels
import monsters
import nomads
import objects
import parlour
import people
import rare
import reedholm
import rooms
import saltmere
import shed
import scarps
import vale
import village
import scenes
import school
import shortcuts
import story
import tavern
import terrain
import thornwick
import trades
import wilds
import yard

GROUPS = {'terrain': terrain, 'objects': objects, 'people': people, 'monsters': monsters, 'bosses': bosses,
          'village': village, 'items': items, 'wilds': wilds, 'yard': yard, 'interior': interior, 'thornwick': thornwick, 'shortcuts': shortcuts,
          'banners': banners, 'scenes': scenes, 'bridges': bridges, 'buildings': buildings, 'houses': houses,
          'saltmere': saltmere, 'shed': shed, 'scarps': scarps, 'vale': vale, 'coast': coast, 'story': story,
          'rooms': rooms, 'emotes': emotes, 'hiding': hiding, 'rare': rare,
          'beasts': beasts, 'foes': foes, 'nomads': nomads, 'reedholm': reedholm, 'keep': keep, 'bushes': bushes, 'canals': canals,
          'homes': homes, 'grotto': grotto, 'lair': lair, 'ebb': ebb,
          'trades': trades, 'parlour': parlour, 'village': village, 'yard': yard, 'school': school, 'barn': barn, 'tavern': tavern}


def generated(groups):
    """{file: text} with every generated block put in place."""
    out = {}
    for g in groups:
        whole = getattr(GROUPS[g], 'WHOLE_FILES', False)               # the group writes whole files
        for rel, block in GROUPS[g].sprites():
            if whole:
                out[rel] = block
                continue
            path = os.path.join(common.ROOT, rel)
            if rel not in out:
                out[rel] = open(path).read() if os.path.exists(path) else ''
            out[rel] = common.replace_block(out[rel], block).lstrip('\n')
    return out


def default_look():
    """The recolour pairs of the first appearance option of each part: the look a new hero has."""
    import tomllib
    with open(os.path.join(common.ROOT, 'data', 'appearance.toml'), 'rb') as fh:
        options = tomllib.load(fh)['appearance']
    first = {}
    for a in options:
        first.setdefault(a['part'], a)
    return {f: t for a in first.values() for f, t in a['recolor']}


def preview_people(dest, scale):
    """Every person, one row each: front standing and stepping, back, side, the other side and the
    breath. The hero's sprites wear the default look."""
    look = default_look()
    cols = ['down_0', 'down_1', 'up_0', 'left_0', 'left_1', 'right_0', 'down_idle_1']
    pal = dict(common.load_palette(), bg=(0x86, 0xb5, 0x52))
    w, h = people.W + 1, people.H + 1
    names = list(people.CAST)
    sheet = [['bg'] * (w * len(cols) + 1) for _ in range(h * len(names) + 1)]
    for j, name in enumerate(names):
        fr = people.frames(people.CAST[name])
        for i, col in enumerate(cols):
            g = people.mirror(fr['left_0']) if col == 'right_0' else fr[col]
            for y, row in enumerate(g):
                for x, c in enumerate(row):
                    if c != '.':
                        sheet[1 + j * h + y][1 + i * w + x] = look.get(c, c) if name.startswith('hero') else c
    common.write_png(dest, sheet, pal, scale)


def first_frame(path, name):
    """The first frame of a sprite in a .sprite file, as rows."""
    rows, inside, size = [], False, None
    for line in open(os.path.join(common.ROOT, path)):
        line = line.rstrip('\n')
        if line == f'sprite {name}':
            inside = True
        elif inside and line.startswith('size '):
            size = int(line.split()[2])
        elif inside and line.startswith('frame ') and rows:
            break
        elif inside and size and not line.startswith(('#', 'frame ')):
            rows.append(line)
            if len(rows) == size:
                break
    return rows


def battle(out):
    """The vale battle field in its three layers, the unit shadows, and the whole scene with
    the demo party from behind and three enemies."""
    import battlefield
    pal = common.load_palette()
    os.makedirs(out, exist_ok=True)
    back, ground = battlefield.back(), battlefield.ground()
    fronts = [battlefield.front(0), battlefield.front(1)]
    sh = battlefield.shadows()
    backs = {cid: people.frames(people.CAST[f'hero_{cid}'])['up_0']
             for cid in ('warrior', 'mage', 'thief', 'priest', 'merchant', 'martial_artist', 'ranger', 'paladin')}
    scene = [r[:] for r in ground]
    enemy = first_frame('assets/sprites/monsters/vale.sprite', 'bramblehog')
    for fx in (146, 192, 238):
        if fx == 192:                                   # the chosen target
            common.stamp(scene, fx - 14, 116 - 5, [''.join(r) for r in battlefield.target_ring(0)])
        common.stamp(scene, fx - 12, 116 - 4, [''.join(r) for r in sh['shadow_enemy']])
        common.stamp(scene, fx - 16, 116 - 32, enemy)
    for cid, (fx, fy) in (('warrior', (100, 190)), ('mage', (152, 184)), ('thief', (204, 186)), ('priest', (256, 192))):
        common.stamp(scene, fx - 8, fy - 3, [''.join(r) for r in sh['shadow_party']])
        common.stamp(scene, fx - people.W // 2, fy - people.H + 1, backs[cid])
    layers = [('back', back), ('ground', ground), ('front', fronts[0]), ('front-f1', fronts[1]),
              ('together', common.overlay(ground, fronts[0])), ('with-units', common.overlay(scene, fronts[0])),
              ('with-units-f1', common.overlay(scene, fronts[1]))]
    for name, g in layers:
        common.write_png(os.path.join(out, f'{name}.png'), g, pal)
        common.write_png(os.path.join(out, f'{name}@5.png'), g, pal, 5)
    text = ''
    for name, g in sh.items():
        common.write_png(os.path.join(out, f'{name}@8.png'), g, pal, 8)
        text += common.sprite_text(name, len(g[0]), len(g), [('base', g)]) + '\n'
    rings = [battlefield.target_ring(0), battlefield.target_ring(1)]
    common.write_png(os.path.join(out, 'target_ring@8.png'), rings[0] + [['.'] * 28] + rings[1], pal, 8)
    text += common.sprite_text('target_ring', 28, 8, [('f0', rings[0]), ('f1', rings[1])]) + '\n'
    open(os.path.join(out, 'shadows.sprite.txt'), 'w').write(text)
    os.makedirs(os.path.join(out, 'backs'), exist_ok=True)
    text = ''
    for cid, g in backs.items():
        common.write_png(os.path.join(out, 'backs', f'{cid}.png'), g, pal)
        common.write_png(os.path.join(out, 'backs', f'{cid}@8.png'), g, pal, 8)
        text += common.sprite_text(f'hero_{cid}', people.W, people.H, [('up_0', g)]) + '\n'
    open(os.path.join(out, 'backs', 'backs.sprite.txt'), 'w').write(text)
    print('wrote', out)


# Monsters, bosses included, leave their top rows empty, so nothing is cut flat by the top of
# the sprite.


def monster_margin():
    """'file sprite frame' for every monster frame with a filled pixel in its top monsters.TOP rows."""
    bad = []
    folder = os.path.join(common.ROOT, 'assets', 'sprites', 'monsters')
    for fname in sorted(os.listdir(folder)):
        if not fname.endswith('.sprite'):
            continue
        sprite = frame = None
        row = 0
        for line in open(os.path.join(folder, fname)):
            line = line.rstrip('\n')
            if line.startswith('sprite '):
                sprite, frame = line.split()[1], None
            elif line.startswith('frame '):
                frame = None if ' = ' in line else line.split()[1]  # a mirror or copy of a frame already read
                row = 0
            elif frame and line and not line.startswith(('#', 'size ')):
                if row < monsters.TOP and line.strip('.'):
                    bad.append(f'{fname} {sprite} {frame}')
                    frame = None
                row += 1
    return bad


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    cmd, rest = argv[0], argv[1:]
    if cmd == 'battle' and len(rest) == 1:
        battle(rest[0])
        return 0
    if cmd == 'preview':
        if rest[:1] != ['people'] or len(rest) < 2:
            print(__doc__)
            return 2
        scale = int(rest[rest.index('--scale') + 1]) if '--scale' in rest else 4
        preview_people(rest[1], scale)
        return 0
    groups = rest or list(GROUPS)
    bad = [g for g in groups if g not in GROUPS]
    if bad or cmd not in ('write', 'check'):
        print(__doc__)
        return 2
    files = generated(groups)
    changed = []
    for rel, text in sorted(files.items()):
        path = os.path.join(common.ROOT, rel)
        old = open(path).read() if os.path.exists(path) else None
        if old != text:
            changed.append(rel)
            if cmd == 'write':
                open(path, 'w').write(text)
    for rel in changed:
        print(('wrote ' if cmd == 'write' else 'differs from the generators: ') + rel)
    if cmd == 'check' and changed:
        return 1
    if not changed:
        print('assets match the generators')
    if cmd == 'check':
        tight = monster_margin()
        for line in tight:
            print(f'touches the top {monsters.TOP} rows: {line}')
        if tight:
            return 1
    if cmd == 'check' and not rest:
        drift = levels.check_maps(common.ROOT)
        for line in drift:
            print(line)
        spills, notes = feet.check(common.ROOT)
        for line in spills + notes:
            print(line)
        if drift or spills:
            return 1
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
