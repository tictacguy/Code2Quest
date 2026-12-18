"""Biome palette board: colour strips plus a ground tile per biome, from the summer generators."""
from PIL import Image, ImageDraw, ImageFont
import ground

SUMMER = dict(m='#2a2c46', l='#535a8a', i='#2f5d4e', I='#4f8c4f', j='#86b552', J='#c4d86a', a='#1f5f78', A='#2b8a97',
              d='#4fb7ac', D='#a6e3d0', e='#bfa274', E='#e2cf98', f='#f4e7bf', z='#85654a', X='#b38f63', Z='#d4b585',
              M='#8e4a3e', N='#c56b4f', q='#e8996b', Q='#2d5568', V='#3f8189', w='#f1e6cc', x='#c7b597')
BIOMES = [
    ('Summer: islands, coast (Saltmere)', [SUMMER[k] for k in 'mliIjJaAdDeEfzXZMNqQVwx'],
     [('grass', None), ('sand', None), ('water', None)]),
    ('Spring: hills, farmland, the vale',
     ['#2b2d3f', '#5b6a95', '#2e5f43', '#4f9a52', '#8cc65e', '#d3e88a', '#b0607a', '#e59ab0', '#f6d3dc',
      '#8a6a52', '#a88a68', '#cdb391', '#3f86b0', '#7cc0d8', '#6a7fb3', '#efe6d2'],
     [('grass', {'i': '#2e5f43', 'I': '#4f9a52', 'j': '#8cc65e', 'J': '#d3e88a', 'f': '#f6d3dc'})]),
    ('Autumn: forest, marsh',
     ['#2c2233', '#5e4870', '#3e4a2e', '#6b7a3a', '#9a8a3e', '#b8903c', '#d9a446', '#ecc97a', '#b05a32',
      '#8a3530', '#5a3b2c', '#3d5a52', '#6f8f74'],
     [('grass', {'i': '#3e4a2e', 'I': '#6b7a3a', 'j': '#b8903c', 'J': '#d9a446', 'f': '#ecc97a'})]),
    ('Winter: mountains, the north',
     ['#222a3d', '#4c5f8c', '#7f9fc6', '#b9cbe0', '#e6eef5', '#f8fbff', '#1f4a48', '#3c6e62', '#5d6478',
      '#8c93a6', '#6a4a3a', '#f0b45a'],
     [('grass', {'i': '#7f9fc6', 'I': '#b9cbe0', 'j': '#e6eef5', 'J': '#f8fbff', 'f': '#f8fbff'})]),
    ('Ruins and crypts: cold stone, moss, magic light',
     ['#1a1b2a', '#2b3145', '#4a5266', '#78829a', '#a9b2c4', '#2f4a3a', '#4f7a4e', '#86a865', '#1f5c6a',
      '#3fb8b0', '#a5f0e0', '#7a5ab0'],
     [('grass', {'i': '#2b3145', 'I': '#4a5266', 'j': '#2f4a3a', 'J': '#4f7a4e', 'f': '#86a865'})]),
]
S = 3            # pixel scale
TILE = 64 * S
SW, SH = 30, 60  # swatch size
pad = 24
rowh = TILE + 50
W = pad * 2 + 23 * SW + 40 + 3 * (TILE + 12)
img = Image.new('RGB', (W, pad + rowh * len(BIOMES)), '#14101c')
dr = ImageDraw.Draw(img)
try:
    font = ImageFont.truetype('/System/Library/Fonts/Menlo.ttc', 20)
except Exception:
    font = ImageFont.load_default()
tiles = {'grass': ground.grass(), 'sand': ground.sand(), 'water': ground.water()[0][1]}
for r, (name, cols, gs) in enumerate(BIOMES):
    y0 = pad + r * rowh
    dr.text((pad, y0), f'{name}  ({len(cols)} colours)', fill='#fbf6e9', font=font)
    for i, c in enumerate(cols):
        dr.rectangle([pad + i * SW, y0 + 36, pad + (i + 1) * SW - 2, y0 + 36 + SH], fill=c)
    tx = pad + 23 * SW + 40
    for k, (tname, remap) in enumerate(gs):
        g = tiles[tname]
        pal = dict(SUMMER)
        if remap:
            pal.update(remap)
        for y in range(64):
            for x in range(64):
                c = pal.get(g[y][x], '#ff00ff')
                X0, Y0 = tx + k * (TILE + 12) + x * S, y0 + 36 + y * S
                dr.rectangle([X0, Y0, X0 + S - 1, Y0 + S - 1], fill=c)
img.save('biomes.png')
print(img.size)
