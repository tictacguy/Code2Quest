"""Code2Quest art generators.

    python3 tools/art/art.py write [GROUP...]   write the generated sprites into assets/
    python3 tools/art/art.py check [GROUP...]   fail if assets/ differs from the generators
    python3 tools/art/art.py preview hero OUT.png [--scale N] [--back]   the eight classes (needs Pillow)
    python3 tools/art/art.py battle OUTDIR       the vale battle field, its foreground and the party's back views, as PNG

Groups: terrain, objects. Standard library only, except the preview.
"""
import os
import sys

import common
import objects
import terrain

GROUPS = {'terrain': terrain, 'objects': objects}


def generated(groups):
    """{file: text} with every generated block put in place."""
    out = {}
    for g in groups:
        for rel, block in GROUPS[g].sprites():
            path = os.path.join(common.ROOT, rel)
            if rel not in out:
                out[rel] = open(path).read() if os.path.exists(path) else ''
            out[rel] = common.replace_block(out[rel], block)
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


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    cmd, rest = argv[0], argv[1:]
    if cmd == 'battle' and len(rest) == 1:
        import battlefield
        pal = common.load_palette()
        os.makedirs(rest[0], exist_ok=True)
        field, front = battlefield.ground(), battlefield.foreground()
        # the demo party seen from behind, feet where the layout puts them
        import hero
        backs = hero.figures('up')
        party = [r[:] for r in field]
        for cid, (fx, fy) in (('warrior', (100, 190)), ('mage', (152, 184)), ('thief', (204, 186)), ('priest', (256, 192))):
            common.stamp(party, fx - 12, fy - 26, [''.join(r) for r in backs[cid]])
        for name, g in (('field', field), ('foreground', front), ('together', common.overlay(field, front)),
                        ('with-party', common.overlay(party, front))):
            common.write_png(os.path.join(rest[0], f'{name}.png'), g, pal)
            common.write_png(os.path.join(rest[0], f'{name}@5.png'), g, pal, 5)
        os.makedirs(os.path.join(rest[0], 'backs'), exist_ok=True)
        text = ''
        for cid, g in backs.items():
            common.write_png(os.path.join(rest[0], 'backs', f'{cid}.png'), g, pal)
            common.write_png(os.path.join(rest[0], 'backs', f'{cid}@8.png'), g, pal, 8)
            text += common.sprite_text(f'hero_{cid}', 24, 26, [('up_0', g)]) + '\n'
        open(os.path.join(rest[0], 'backs', 'backs.sprite.txt'), 'w').write(text)
        print('wrote', rest[0])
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
