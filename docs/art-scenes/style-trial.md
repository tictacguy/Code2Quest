# Style trial: Saltmere in summer, and the hero by class

A new look tried on one scene, the Saltmere square, and a hero sprite for each class.

- Saltmere before and after, as the browser draws it: `style-trial/saltmere-before-after.png`,
  and at night: `style-trial/saltmere-after-night.png`
  (`c2q-art walk --map saltmere --at 10,6 --frames 1 --size 160x45`, with `--night`).
- One palette per biome, a proposal: `style-trial/biome-palettes.png`
- Wren, Corvin and the village woman at 16x16: `style-trial/characters-16x16.png`
- The eight classes: `style-trial/hero-classes.png`, and on the square:
  `style-trial/hero-classes-on-map.png`
- The Warrior's game sprite, every frame: `style-trial/hero-warrior-frames.png`, and in Thornwick:
  `style-trial/warrior-in-game.png`
- All eight game sprites, standing, walking and breathing: `style-trial/hero-classes-frames.png`,
  and walking about the square: `style-trial/classes-walking-on-map.png`

## What changed on the map

- Ground is one 64x64 texture per terrain instead of 16x16 tiles, so no grid shows. Grass has
  sunlit and shaded patches with a dither between them and small tufts; the path has pebbles;
  sand is pale with wind ripples; the sea is teal with deeper patches and small waves that drift.
- Outlines and shadows lean to indigo and violet (`summer-ink`, `summer-shade`) instead of
  near black.
- Roofs: clay barrel tiles and teal slate in staggered courses, with a ridge and an eave.
  Whitewashed walls on a stone footing, shutters, a flower box under the window.
- Round trees built from puffs, lit from the top left, violet underneath; the trunk runs up into
  the crown.
- The lamp is a wooden post with a paper lantern.
- `dock_shore` is the first plank of a dock, on sand instead of water, so no water shows where
  the dock leaves the beach.
- More life: hens, a sleeping cat, a gull, a crab, a washing line, flower pots, a rowboat. The
  animals and the washing have two frames (`f0`, `f1`).

## Characters

Wren, Corvin and the village woman stay 16x16 with a big head, dot eyes and pink cheeks
(`blush`). Each part is outlined in its own darkest shade, so a recolour changes the outline
with the part. Their recolour rules are unchanged.

## The hero by class

The hero shows the class the player picked: silhouette, clothes, colours and a weapon that stays
visible while walking. Each class is 24x26, about a tile and a half tall with the body one tile
wide, as in 16-bit JRPGs on 16-pixel tiles. Only the weapon reaches outside.

- Warrior: steel pauldrons and chest plate, a strap across the chest, a greatsword on the back.
- Mage: hood and long robe in the player's colour, a staff with a rune crystal.
- Priest: white robe with a stole, a mace, a thin circlet.
- Thief: a scarf up to the eyes, a dark cowl, two daggers.
- Merchant: a tall pack with a rolled blanket, a purse.
- Martial artist: a headband with tails, wrapped fists, no armour.
- Ranger: green cloak and hood, a bow and a quiver on the back.
- Paladin: light plate, a shield with a gold diamond, a sword at the hip.

The figures are built from layered parts (hair, face, armour, cloth, weapon), with a dark line
where a front part meets a back one and light from the top left. Hair (`u U n`), skin (`k s S`)
and cloth (`b B c`) keep the hero's recolour keys, so the appearance choices still apply.

Each class has a game sprite in `assets/sprites/characters/classes.sprite`: `hero_warrior`,
`hero_mage`, `hero_priest`, `hero_thief`, `hero_merchant`, `hero_martial_artist`, `hero_ranger`
and `hero_paladin`. They share one set of frames:

- `down`, `up` and `left` frames `_0` (standing), `_1` and `_3` (one foot up, the other arm
  forward); `_2` is left to the engine, which uses `_0`. `right` mirrors `left`.
- `{dir}_idle_0` and `_1`: the upper body drops a pixel as the hero breathes out.
- Walking, legs, arms, hands and the hem of a robe move on each side separately, so every
  class walks the same way and the weapon stays where it is.
- Seen from the side, the Warrior's sword hangs on the back with its hilt over the shoulder;
  the mage and the priest hold the staff or the mace in front, the ranger shows the quiver.

A class uses its sprite once `sprite = "hero_<class>"` is set for it in `data/classes.toml`.

## The palette

Summer adds 23 colours (keys `m l i I j J a A d D e E f z X Z M N q Q V w x`, names starting
with `summer-`) and `blush`. Wood, flame, gold and skin are shared with the rest of the game.

Rules for every zone:

1. 12 to 24 colours, all chosen for that zone, no more than four steps per material.
2. One dark for outlines and one shade colour, both tinted (indigo, violet, blue), never black.
3. Few saturated colours: they go to small things the eye should find (fruit, flowers, lantern,
   roofs).
4. Light from the top left. Every ramp has a lit step, and shade turns cool.
5. Ground: big, soft patches of two or three tones with a dither between them, then small marks
   (tufts, pebbles, ripples). Each texture tiles at 64.
6. It has to hold up under the night tint and the weather: the lightest step is never pure
   white, and the darkest steps differ in hue, not just in value.

How it extends (see `biome-palettes.png`):

- Spring, hills and farmland: fresh greens, pink blossom, blue water, grey blue slate (16).
- Autumn, forest and marsh: moss, ochre, amber, rust, dark bark, a dull green marsh water (13).
- Winter, mountains and the north: snow in blue greys, dark pine, cold rock, one warm window
  light (12).
- Ruins and crypts: cold stone, moss, teal magic light and a violet rune colour (12).

Each region keeps one season: Saltmere summer, Thornwick and the vale spring, the Hollow autumn,
the Narrows winter, the Archive its ruins palette.

## Generators

The textures, objects and class sprites are made by the scripts in `tools/art/` (see its
README). `python3 tools/art/art.py check` confirms that the sprites in `assets/` match them.
