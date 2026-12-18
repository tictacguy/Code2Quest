"""Code2Quest art generators.

    python3 tools/art/art.py write [GROUP...]   write the generated sprites into assets/
    python3 tools/art/art.py check [GROUP...]   fail if assets/ differs from the generators
    python3 tools/art/art.py preview hero OUT.png [--scale N] [--back]   the eight classes (needs Pillow)
    python3 tools/art/art.py battle OUTDIR       the vale battle field, its foreground and the party's back views, as PNG

Groups: terrain, objects, classes. Standard library only, except the preview.
"""
import os
import sys

import common
import hero
import objects
import terrain

GROUPS = {'terrain': terrain, 'objects': objects, 'classes': hero}


def generated(groups):
    """{file: text} with every generated block put in place."""
    out = {}
    for g in groups:
        for rel, block in GROUPS[g].sprites():
            path = os.path.join(common.ROOT, rel)
            if rel not in out:
                out[rel] = open(path).read() if os.path.exists(path) else ''
            out[rel] = common.replace_block(out[rel], block).lstrip('\n')
    return out


def preview_hero(dest, scale, view='down'):
    import tomllib
    from PIL import Image, ImageDraw
    import hero
    pal = {c['key']: c['hex'] for c in tomllib.load(open(os.path.join(common.ROOT, 'assets/palette.toml'), 'rb'))['color']}
    figs = hero.figures(view)
    w = 24 * scale + 16
    img = Image.new('RGB', (w * 4 + 16, (26 * scale + 16) * 2 + 8), '#86b552')
    d = ImageDraw.Draw(img)
    for i, g in enumerate(figs.values()):
        ox, oy = 12 + (i % 4) * w, 8 + (i // 4) * (26 * scale + 16)
        for y, row in enumerate(g):
            for x, c in enumerate(row):
                if c != '.':
                    d.rectangle([ox + x * scale, oy + y * scale, ox + x * scale + scale - 1, oy + y * scale + scale - 1],
                                fill=pal[c])
    img.save(dest)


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
    import hero
    pal = common.load_palette()
    os.makedirs(out, exist_ok=True)
    back, ground = battlefield.back(), battlefield.ground()
    fronts = [battlefield.front(0), battlefield.front(1)]
    sh = battlefield.shadows()
    backs = hero.figures('up')
    scene = [r[:] for r in ground]
    enemy = first_frame('assets/sprites/monsters/vale.sprite', 'bramblehog')
    for fx in (146, 192, 238):
        if fx == 192:                                   # the chosen target
            common.stamp(scene, fx - 14, 116 - 5, [''.join(r) for r in battlefield.target_ring(0)])
        common.stamp(scene, fx - 12, 116 - 4, [''.join(r) for r in sh['shadow_enemy']])
        common.stamp(scene, fx - 16, 116 - 32, enemy)
    for cid, (fx, fy) in (('warrior', (100, 190)), ('mage', (152, 184)), ('thief', (204, 186)), ('priest', (256, 192))):
        common.stamp(scene, fx - 8, fy - 3, [''.join(r) for r in sh['shadow_party']])
        common.stamp(scene, fx - 12, fy - 26, [''.join(r) for r in backs[cid]])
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
        text += common.sprite_text(f'hero_{cid}', 24, 26, [('up_0', g)]) + '\n'
    open(os.path.join(out, 'backs', 'backs.sprite.txt'), 'w').write(text)
    print('wrote', out)


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    cmd, rest = argv[0], argv[1:]
    if cmd == 'battle' and len(rest) == 1:
        battle(rest[0])
        return 0
    if cmd == 'preview':
        if rest[:1] != ['hero'] or len(rest) < 2:
            print(__doc__)
            return 2
        scale = int(rest[rest.index('--scale') + 1]) if '--scale' in rest else 8
        preview_hero(rest[1], scale, 'up' if '--back' in rest else 'down')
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
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
