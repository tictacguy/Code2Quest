# Battle field trial (vale)

A look at the new battle scene, not wired into the game yet. 384x216 art pixels (x5 = 1920x1080),
seen from above at three quarters, in four planes and three layers:

- `battle-trial/back.png`: sky, far mountains and the sea veiled by haze, green hills, a far wood.
  Small, pale and flat, so it reads as distance.
- `battle-trial/ground.png` (includes the back): the meadow in perspective. Details shrink and fade
  towards the horizon and get bigger, darker and more saturated near the viewer. Enemies stand on
  the trodden clearing (feet around y 116), the party on the grass below (feet around y 184-192).
  Trees, a fence, a fallen log with mushrooms, stones, a path, flowers and tufts, each with a soft
  cold shadow down and to the right: the light is warm, from the top left.
- `battle-trial/front.png` and `front-f1.png`: transparent, drawn over the units. A branch, dark
  bushes, a rock and tall grass cut by the edges; the two frames move the grass, the leaves and two
  butterflies in the wind.
- `battle-trial/together.png`: ground and front. `with-units.png` and `with-units-f1.png` add the
  demo party from behind and three enemies, with their shadows.
- `battle-trial/shadows.sprite.txt`: `shadow_party` (16x5) and `shadow_enemy` (24x6), soft dithered
  ellipses for the engine to draw under every unit.
- `battle-trial/backs/`: the back view (`up_0`, 24x26) of all eight classes.

Everything is generated: `python3 tools/art/art.py battle docs/art-scenes/battle-trial`.
The field is 384 wide, more than the 256 px a sprite may have, so the engine needs to load it as
an image or in pieces.
