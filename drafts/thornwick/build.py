"""Thornwick grows east: build the new grid from main's, keeping every old coordinate."""
import re
import sys
import tomllib

SRC = sys.argv[1]
OUT = sys.argv[2]
text = open(SRC).read()
d = tomllib.loads(text)
old = d["grid"].strip("\n").split("\n")
W0, H = len(old[0]), len(old)
assert (W0, H) == (34, 26)

# The new east quarter, x = 33..49 (17 columns). Column 33 replaces the old border.
EAST = [
    "TTTTTTTTTTTTTTTTT",  # 0
    "TFmmYmTTGTTFTTYTT",  # 1
    "TmmmmmeFTTYmmmTTT",  # 2
    "Tmpmmmmm.tmmmmFTT",  # 3
    "TSSSSSSS..mmpmmGT",  # 4  Ada and Kit: slate roof x34-40
    "TzzzzzzzmmmmmmmFT",  # 5
    "TPPPPPPPmm.mmmmTT",  # 6
    "TPvPnPvP...e.mmYT",  # 7  door (37,7)
    ".:::::::::::....T",  # 8  the main street runs on east
    "......:.....,..mT",  # 9
    ".p....:.QQQQQQQmT",  # 10 Rook: thatch x41-47
    "......:.qqqqqqqeT",  # 11
    "..,...:.PPPPPPPFT",  # 12
    "......::::::n:PmT",  # 13 placeholder row, fixed below
    "..............mFT",  # 14
    "..,...........mTT",  # 15
    "::::::::::::....T",  # 16 the lane to the fields runs on east
    ".QQQQQQQ..:QQQQQT",  # 17 Dunstan's farmhouse: thatch x34-40
    ".qqqqqqq..:qqqqqT",  # 18 Hesper: thatch x44-48 (roof)
    ".PPPPPPP..:PPPPPT",  # 19
    ".PvP+PvP..:PvnvPT",  # 20 farm door (37,20), a plain door; Hesper door (46,20)
    "....:.....::::.mT",  # 21
    "..=====!..e...mFT",  # 22 sheep pen
    "..!....!.mmm.mYTT",  # 23
    "..=====!.mFmmmTTT",  # 24
    "TTTTTTTTTTTTTTTTT",  # 25
]
# Rook's house walls and door: x41-47, door (44,13), lane row 13 from x39 to the door.
EAST[13] = "......:.PvPnPvPmT"
EAST[14] = "......:....:...FT"
EAST[12] = "..,...:.PPPPPPPFT"
for i, r in enumerate(EAST):
    assert len(r) == 17, (i, len(r), r)

# Keep the NE nook enclosed: the old border column stays trees on rows 0-7.
grid = []
for y in range(H):
    row = old[y][:33] + EAST[y]
    if y <= 7:
        row = old[y][:33] + "T" + EAST[y][1:]
    grid.append(row)

# The forest edge in the old part, only on tiles nothing depends on.
soft = {
    (1, 10): "m", (1, 11): "e", (1, 16): "m", (1, 17): "m", (2, 17): "e",
    (1, 1): "m", (2, 1): "m", (3, 1): "e", (12, 1): "m", (13, 1): "e", (19, 1): "m", (20, 1): "m",
    (1, 24): "m", (2, 24): "e", (20, 24): "m", (21, 24): "m", (22, 24): "e", (27, 24): "m", (28, 24): "m",
    (30, 24): "e", (31, 24): "m", (32, 24): "m", (32, 23): "e", (32, 9): "m", (32, 10): "e",
}
locked = {(8, 9), (13, 11), (19, 12), (15, 24), (18, 24), (10, 20), (20, 17), (25, 17), (27, 20), (22, 20), (16, 8), (16, 23), (17, 23),
          (25, 15)}  # the cottage door from ART's interiors PR
for (x, y), ch in soft.items():
    assert (x, y) not in locked
    assert grid[y][x] in ".,", (x, y, grid[y][x])
    grid[y] = grid[y][:x] + ch + grid[y][x + 1:]

# Nell's dock, ART's long version: a planked jetty on row 21 with a rail on the north side
# and mooring rope on the south. The pond keeps its sandy shore: making all of x2-6, y19-23
# water would put water straight against the grass on the west side.
before = {(x, y): grid[y][x] for x in range(1, 10) for y in range(18, 25)}
pond = {(x, 21): "d" for x in range(4, 7)}
pond.update({(x, 20): "h" for x in range(4, 7)})
pond.update({(x, 22): "j" for x in range(4, 7)})
pond.update({(7, 21): "D", (8, 21): ":", (9, 21): ":", (7, 20): "s", (7, 22): "s"})
for (x, y), ch in pond.items():
    assert (x, y) not in locked
    grid[y] = grid[y][:x] + ch + grid[y][x + 1:]
for k in sorted(before):
    if before[k] != grid[k[1]][k[0]]:
        print("pond", k, before[k], "->", grid[k[1]][k[0]], file=sys.stderr)

legend_new = {
    "F": "forest", "G": "forest_b", "Y": "pine", "y": "pine_b", "e": "fern", "t": "thicket",
    "m": "forest_floor", "p": "woodpile", "=": "sheep_pen_h", "!": "sheep_pen_v",
    "Q": "roof_thatch", "q": "roof_thatch_edge", "S": "roof_slate", "z": "roof_slate_edge",
    "P": "wall_plaster", "v": "window_flowers", "n": "door_round",
    "h": "dock_rail", "j": "dock_rope",
}
for k in legend_new:
    assert f'"{k}" =' not in text, k
# The old jetty letters now draw ART's planks running east to west.
text = text.replace('"d" = "dock"\n', '"d" = "dock_h"\n').replace('"D" = "dock_shore"\n', '"D" = "dock_h_shore"\n')
assert '"d" = "dock_h"' in text and '"D" = "dock_h_shore"' in text
new_grid = "\n".join(grid)
out = re.sub(r"grid = '''\n.*?'''", lambda m: "grid = '''\n" + new_grid + "\n'''", text, flags=re.S)
leg = "".join(f'"{k}" = "{v}"\n' for k, v in sorted(legend_new.items()))
out = out.replace("[legend]\n", "[legend]\n" + leg, 1)
open(OUT, "w").write(out)
for y, r in enumerate(grid):
    print(f"{y:2} {r}")
