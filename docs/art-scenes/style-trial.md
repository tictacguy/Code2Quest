# Style trial: Saltmere in summer

A test of a new look on one scene, the Saltmere square. Before and after, as the browser draws
them (`c2q-art walk --map saltmere --at 10,6 --frames 1 --size 160x45 --browser 2`):

- `style-trial/saltmere-before.png`, `style-trial/saltmere-after.png`, side by side in
  `style-trial/saltmere-before-after.png`
- at night (`--night`): `style-trial/saltmere-after-night.png`
- fixes after review (trees on their trunks, the dock leaving the beach):
  `style-trial/fix-trees-before-after.png`, `style-trial/fix-dock-before-after.png`
- one palette per biome: `style-trial/biome-palettes.png`
- characters (Wren, Corvin, the village woman): `style-trial/characters-before-after.png`,
  and on the map `style-trial/characters-in-game.png`

## What changed

- Ground is one 64x64 texture per terrain instead of 16x16 tiles, so no grid shows. Grass has
  sunlit and shaded patches with a Bayer dither between them and small tufts; the path has
  pebbles; sand is pale with wind ripples; the sea is teal with deeper patches, a faint web of
  light and small waves that drift.
- Outlines and shadows lean to indigo and violet (`summer-ink`, `summer-shade`) instead of
  near black.
- Roofs: clay barrel tiles and teal slate in staggered courses, with a ridge and an eave.
  Whitewashed walls on a stone footing, shutters, a flower box under the window.
- Round trees built from puffs, lit from the top left, violet underneath; one has lemons. The
  trunk runs up into the crown, so the crown sits on it.
- The lamp is a wooden post with a paper lantern, the only East Asian touch.
- Docks: `dock_shore` is the first plank, on sand instead of water, so no water shows where the
  dock leaves the beach.
- More life: hens, a sleeping cat, a gull, a crab, a washing line, flower pots, a rowboat. The
  animals and the washing have two frames (`f0`, `f1`).

## Characters

Wren, Corvin and the village woman (`villager_f`, Gran Ottilie in Saltmere) are redrawn as a
test. Still 16x16, because the engine places people by the top of their tile:

- A big head, 9 rows of 16, 12 pixels wide; the body takes the other 7.
- Eyes two pixels tall with a highlight and a coloured iris, pink cheeks (`blush`), a small mouth.
- No near-black outline: each part is outlined in its own darkest shade (hair, cloth, skin), so
  a recolour changes the outline with the part. Only the pupils stay ink.
- Walk frames step with alternate feet; the side view swings a hand.
- Corvin keeps his round glasses and grows his grey hair to the shoulders; the village woman has
  her hair up and an apron. The recolour rules of each sprite are unchanged.

### 16x24 (the direction chosen)

The next step makes people 16x24: a big head (12 rows), a body with readable arms and legs,
eyes as small dark dots (one pixel wide, two tall, no white), a clean dark outline and simple
two or three tone shading. Wren, Corvin and the village woman are drawn this way in
`style-trial/characters-16x24.sprite.txt` (the same sprite format; not loaded by the game yet,
since the engine still places people as 16x16). Sheet: `style-trial/characters-16x24.png`;
a mock-up on the Saltmere map: `style-trial/characters-16x24-on-map.png`. The 16x16 sprites in
the game keep dot eyes until the engine places people by their feet.

### The hero by class

The hero should show the class the player picked: silhouette, clothes, colours and a weapon that
stays visible while walking. First a Warrior, down view, at two sizes on the Saltmere square:
`style-trial/hero-warrior-sizes.png` (16x24 and 24x32), and the 24x32 one alone, enlarged:
`style-trial/hero-warrior-24x32.png`. Steel pauldrons and chest plate, a strap across the chest,
a greatsword on the back (hilt over the right shoulder, tip past the left knee), the player's
colour on the tabard, dot eyes. The sprite is built from layered parts (hair, face, armour,
cloth, weapon) with dark lines where a front part meets a back one, so other classes and poses
reuse the same pieces. Hair, skin and cloth keep the hero's recolour keys.

24x32 came out as tall as the street lamp, so a shorter 24x26 follows, next to the 24x32 in
`style-trial/hero-warrior-24x26.png`: about a tile and a half tall, like the 16x24 villagers,
but 24 wide so the pauldrons and the sword hilt still read.

Proportions as in 16-bit JRPGs on 16-pixel tiles: about a tile and a half tall, the body about
one tile wide, the head about a third of the height, and only the weapon reaching outside.
`style-trial/hero-warrior-genre.png` shows the 24x26 Warrior narrowed that way, next to the
wider one.

### All eight classes

The other seven classes use the same parts, front view only for now, no animation:
`style-trial/hero-classes.png` (enlarged) and `style-trial/hero-classes-on-map.png` (on the
square). Mage: hood and long robe in the player's colour, a staff with a rune crystal. Priest:
white robe with a stole, a mace, a thin circlet. Thief: a scarf up to the eyes, a dark cowl,
two daggers. Peddler: a tall pack with a rolled blanket, a purse. Brawler: a headband with
tails, wrapped fists, no armour. Ranger: green cloak and hood, a bow and a quiver on the back.
Paladin: light plate, a shield with a gold diamond, a sword at the hip.

The generators are in `tools/art/` (see its README): `python3 tools/art/art.py check` confirms
that the sprites in `assets/` match them.

## The palette

Summer adds 23 colours (keys `m l i I j J a A d D e E f z X Z M N q Q V w x`, names starting
with `summer-`). Wood, flame, gold and skin are shared with the rest of the game.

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

## Proposed zones and seasons

| Season | Zones |
|---|---|
| Summer | Saltmere and the islands, the coast, harbours |
| Spring | hills, farmland, villages of the vale, the river and the weir |
| Autumn | forests, marshes |
| Winter | mountains, the north |
| Ruins palette | ruins, crypts, dungeons, the sealed places |

## Open points for the engine

- The palette test expects 28 to 40 colours; with summer there are 56, and all five zones would
  be about 100. Sprites store colours as `u8`, so it fits, but a better long-term shape is one
  palette per zone that the map picks, with the same keys remapped, so a sprite drawn once works
  everywhere.
- Ground and floor sprites can now be 16, 32, 48 or 64 pixels a side (only on this branch).
- Characters taller than 16 (16x24 is common in 16-bit JRPGs) would need people anchored by
  their feet, as objects already are.
