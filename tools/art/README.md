# Art generators

Small Python scripts that draw some of the game's sprites from code: ground textures, buildings,
objects, animals, and the hero by class. The output is ordinary `.sprite` text, committed in
`assets/`, so the game never needs Python.

Requirements: Python 3.11 or newer, standard library only. Nothing here touches the network.

## Commands

Run from the root of the repository:

```
python3 tools/art/art.py write [GROUP...]    # write the generated sprites into assets/
python3 tools/art/art.py check [GROUP...]    # exit 1 if assets/ differs from the generators
python3 tools/art/art.py preview people OUT.png [--scale N]   # every person: front, back, side, step
python3 tools/art/art.py battle OUTDIR       # the vale battle field in layers, unit shadows, target ring
```

Groups: `terrain` (grass, path, sand, water), `objects` (roofs, walls, window, chimney, lamp,
trees, animals, washing line, boat, flower pot), `people` (the hero, the hero by class, the
companions and the villagers, in `assets/sprites/characters/`), `monsters` (the open world's
monsters and `greymane`), `bosses` (the five bosses and their arenas), `wilds` (the open world's
scenery tiles and battle backdrops, by day and by night), `backs` (the party from behind, for
battles before a boss), `interior` (furniture, stairs, the warm bath and carpets for the
houses), `thornwick` (the village's wood edge, cottage pieces, pen and jetty), `vale` (the wreck and the mountains), `buildings`
(Thornwick's buildings drawn whole), `bushes` (the low bushes for the edge of a wood) and `banners`
(place banners and emblems, in `assets/sprites/ui/`). With no
group, all of them.

The output is deterministic: every random choice comes from a fixed seed, so `write` run twice
gives the same files, and `check` after `write` passes. Run `check` before a pull request that
touches generated sprites. Sprites in `assets/` that no generator writes are drawn by hand and
are left alone.

`check` with no group also checks every map that has a `.levels` file beside it in
`data/maps/`: it places the scarp pieces again from the heights (`levels.py`) and fails, naming
the cells, if the map differs. `python3 tools/art/levels.py` checks the placement rules on a
small test island.

## Files

- `common.py`: periodic noise, Bayer dithering, sprite text, and `replace_block`, which swaps a
  sprite block (and the comment lines above it) inside a `.sprite` file.
- `terrain.py`: 64x64 ground textures that tile without a visible grid.
- `items.py`: the 16x16 item icons in `assets/sprites/ui/items.sprite`, a frame per item id and
  one per kind (group `items`).
- `objects.py`: structures, objects, trees and animals; `sprites()` lists each block with the file
  it goes into.
- `people.py`: every person at the world's scale, 16x18 in a 20x22 sprite: templates for heads,
  bodies and legs, and the cast (`CAST`) that dresses them. Companions and villagers also lie
  asleep (`sleep`).
- `interior.py`: indoor furniture in `town.sprite`: counters, shelves, stairs between floors, a
  bed with a sleeper, the warm bath and carpets laid in 3x3 blocks.
- `shapes.py`: a key grid with shaded ellipses and polygons in flat bands, lines, hand-drawn rows
  and outlines, and `layered`, which inks each part on its own sheet (in `K` or the ink you
  give) before stacking them.
- `monsters.py`: the open world's monsters, three frames each (`idle_0`, `idle_1`, `act`).
- `wilds.py`: rune stones, glowstones, the lever, the mill sluice, quarry stone and the scribe
  statue, with night frames where they shine; the marsh mill, the dry stone wall, reeds and
  sheep; and the backdrops of the downs, the marsh and the pastures, by day and by night.
- `thornwick.py`: Thornwick's edge of the wood (`forest_floor`, the oak `tree_c`, `fern`,
  `thicket`), its cottages (thatch and grey slate roofs, plaster between timbers, a window with
  flowers, an arched door), the woodpile, the shepherd's woven pen and Nell's jetty on the pond.
- `buildings.py`: Thornwick's buildings drawn whole (the tavern, the Warmwell, the forge, the
  shop, the elder's house, the farmhouse and three cottages), seen from above at three quarters
  (`roof3d`, `gable`, `underside`, the rules in docs/ART_GUIDE.md), day and night frames, and
  `plume`, smoke or steam that rises and fades in frames that loop.
- `banners.py`: the place banners (four kinds, each cut into left, middle and right frames) and
  the place emblems.
- `scarps.py`: the edges of raised ground in two skins, earth and rock; its header holds the
  placement rules.
- `levels.py`: those rules as code. `place(heights, skin)` returns the scarp piece for every cell
  of a map built on levels; `check_maps(root)` is what `check` runs. In a `.levels` file `1`-`9`
  are earth, `A`-`I` earth with tall faces, `a`-`i` rock.
- `coast.py`: the shore: dune grass, marram, sea pinks, rocks on the beach and in the sea,
  driftwood, nests, a kite and the surf under a cliff that stands in the sea.
- `bushes.py`: the six low bushes `bush_a` ... `bush_f` (20x16) in `bushes.sprite`, round lobes run
  together and lit from the top left, for the cells at the edge of a wood where a tree would hide a
  lamp, a person or a chest.
- `vale.py`: the wide Vale and its coast: the wreck and the mountains (three sizes, three
  variants each), drawn whole; rivers, their mouth and the sand and grass are in `terrain.py`,
  the ford and the long bridge in `bridges.py`.
- `battlefield.py`: the battle field trial, 384x216, in back, ground and front layers.
- `art.py`: the command line.

## Adding a sprite

Write a function that returns a grid (a list of rows, `.` for transparent), then add a line to
`sprites()` in the right module: the target file and `sprite_text(name, w, h, frames, comment)`.
Run `write`, look at it with `c2q-art sprite NAME`, then `check`.

## Adding a person

In `people.py` a person is a head, a body and legs drawn from templates with placeholder letters
(`h H I` hair, `k s S` skin, `c C D` cloth, `p P` trousers, `f F` boots, `g G` belt, `o O x` a
hood), plus overlays: pixels in sprite coordinates for a hat, a weapon or a pack, in front of the
body (`z >= 0`) or behind it (`z < 0`), per view.

```python
'baker': {
    'head': 'bun', 'body': 'robe',                      # short, long, bun, hood; tunic, robe, bare
    'keys': {'c': 'x', 'C': 'w', 'D': 'W'},             # placeholder -> palette key
    'over': [(1, 'down', rows_at(8, 17, ['wWWw', 'wwww']))],
},
```

Add the name to `FILES` (the `.sprite` file it goes in), run `write`, then look at it with
`preview people`. Every person gets the same frames: `down`, `up`, `left` `_0` `_1` `_3`,
`right` mirrored, and the idle breath. For the hero and the classes, keep `u U n` for hair,
`k s S` for skin and `b B c` for the player's colour only (`HERO` sets wood and boots to `r y`),
so the player's choices recolour nothing else. Villagers that `data/npcs/` recolours keep the
keys listed in `docs/ART_GUIDE.md`.
