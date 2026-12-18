# Art generators

Small Python scripts that draw some of the game's sprites from code: ground textures, buildings,
objects, animals, and the hero by class. The output is ordinary `.sprite` text, committed in
`assets/`, so the game never needs Python.

Requirements: Python 3.11 or newer, standard library only. `preview` also needs Pillow
(tested with Pillow 12.3 on Python 3.14). Nothing here touches the network.

## Commands

Run from the root of the repository:

```
python3 tools/art/art.py write [GROUP...]    # write the generated sprites into assets/
python3 tools/art/art.py check [GROUP...]    # exit 1 if assets/ differs from the generators
python3 tools/art/art.py preview hero OUT.png [--scale N] [--back]   # the eight classes, enlarged
python3 tools/art/art.py battle OUTDIR       # the vale battle field in layers, unit shadows, target ring
```

Groups: `terrain` (grass, path, sand, water), `objects` (roofs, walls, window, chimney, lamp,
trees, animals, washing line, boat, flower pot) and `classes` (the hero's game sprite per class,
in `assets/sprites/characters/classes.sprite`). With no group, all of them.

The output is deterministic: every random choice comes from a fixed seed, so `write` run twice
gives the same files, and `check` after `write` passes. Run `check` before a pull request that
touches generated sprites. Sprites in `assets/` that no generator writes are drawn by hand and
are left alone.

## Files

- `common.py`: periodic noise, Bayer dithering, sprite text, and `replace_block`, which swaps a
  sprite block (and the comment lines above it) inside a `.sprite` file.
- `terrain.py`: 64x64 ground textures that tile without a visible grid.
- `objects.py`: structures, objects, trees and animals; `sprites()` lists each block with the file
  it goes into.
- `hero.py`: the hero as layered parts, 24x26: front and back views of every class, and the
  Warrior's full game sprite (walk, idle, side view).
- `battlefield.py`: the battle field trial, 384x216, in back, ground and front layers.
- `art.py`: the command line.

## Adding a sprite

Write a function that returns a grid (a list of rows, `.` for transparent), then add a line to
`sprites()` in the right module: the target file and `sprite_text(name, w, h, frames, comment)`.
Run `write`, look at it with `c2q-art sprite NAME`, then `check`.

## Adding a class or a pose

In `hero.py` a figure is a stack of parts. Each part is a set of spans on the left half,
mirrored to the right, with a depth (`z`) and a colour ramp from `RAMPS`:

```python
f = Fig(24, 26)
legs(f)                                              # shared lower body
f.spans('robe', 5, 'cloth', [(y, 8, 11) for y in range(10, 22)])
head(f)                                              # neck, face, hair
finish(f)                                            # inner lines, eyes
return f.outer()                                     # outer outline
```

`f.fill()` takes any list of pixels for things that are not mirrored (a weapon, a bag). Inner
lines appear where a part with a higher `z` touches one with a lower `z`; list pairs that should
not get a line in `finish(f, extra)`. Add the new function to `CLASSES`.

A pose is the same figure with parts moved: write it as a function of the frame (for example the
legs' spans for each step of the walk) and give it a frame name the engine knows (`down_0`..`down_3`,
`down_idle_0`, `attack`, `hurt`, `ko`). Hair, skin and cloth keep the hero's recolour keys
(`u U n`, `k s S`, `b B c`), so the player's choices still apply.
