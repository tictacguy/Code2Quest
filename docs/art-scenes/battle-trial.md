# Battle field trial (vale)

A first look at the new battle layout, not wired into the game yet.

- `battle-trial/field.png`: the ground, 384x216 art pixels (x5 = 1920x1080). Sky and a far coast
  close the horizon, then a strip of sea, a beach and the meadow. Enemies stand on the trodden
  clearing (feet around y 116), the party on the grass below (feet around y 184-192).
- `battle-trial/foreground.png`: transparent layer drawn over the units, trees and bushes framing
  the bottom corners.
- `battle-trial/together.png`: both layers; `with-party.png` adds the demo party seen from behind.
- `battle-trial/backs/`: the back view (`up_0`, 24x26) of all eight classes, as PNG and as sprite text.

Everything is generated: `python3 tools/art/art.py battle docs/art-scenes/battle-trial`.
The field is 384 wide, more than the 256 px a sprite may have, so the engine needs to load it as
an image or in pieces.
