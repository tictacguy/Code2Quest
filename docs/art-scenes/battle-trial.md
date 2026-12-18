# Battle field trial (vale)

A look at the new battle scene, not wired into the game yet: `battle-trial/with-units@5.png`.
384x216 art pixels (x5 = 1920x1080), seen from above at three quarters, in four planes:

- the back: sky, far mountains and the sea veiled by haze, green hills, a far wood. Small, pale
  and flat, so it reads as distance;
- the enemies' clearing (feet around y 116), trodden earth with stones, footprints and grass
  coming in;
- the party's grass below (feet around y 184-192), darker and more saturated;
- the front, drawn over the units: a branch, dark bushes, a rock and tall grass cut by the edges.

Details shrink and fade towards the horizon. Trees, a fence, a fallen log with mushrooms and
stones each cast a soft cold shadow down and to the right: the light is warm, from the top left.

`battle-trial/shadows.sprite.txt` has the pieces the engine draws per unit: `shadow_party`
(16x5) and `shadow_enemy` (24x6), soft dithered ellipses, and `target_ring` (28x8, two frames),
the warm ring under the chosen target.

The layers (back, ground, front in two frames) are generated, not kept here:
`python3 tools/art/art.py battle OUTDIR`.
