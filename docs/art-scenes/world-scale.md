# People at the world's scale

Everyone who walks the map, the hero, the eight classes, the companions and the villagers, is
drawn at one size: a chibi 16 pixels wide and 18 tall with its outline, a little taller than a
door, with the head half the figure and the feet on the tile. The earlier hero by class was 24x26
and stood a head above everyone else; the villagers were 16x16 and looked like another game.

- Thornwick and Saltmere, today on the left, at the new scale on the right:
  `world-scale/thornwick-compare.png`, `world-scale/saltmere-compare.png`
  (`c2q-art walk --map thornwick --at 17,13` and `--map saltmere --at 10,6`, 1920x1080).
- The eight classes in every frame, with the default look: `world-scale/classes-small.png`
- Everyone, front, step, back, side and breath: `world-scale/people.png`
  (`python3 tools/art/art.py preview people OUT.png`).

## How they are drawn

- The sprite is 20x22. The body sits in the middle 16 columns and the lower rows; the two
  spare columns on each side and the rows above the head hold weapons and hats, so a staff,
  a spear or a straw hat can reach past the body. Only a child is smaller, by two pixels.
- Eyes are dots two pixels tall, with no white. Cheeks are `6`. The outline is `m`, the indigo
  of the island's outlines, so no one carries a black line.
- Frames: `down`, `up` and `left` `_0` (standing), `_1` and `_3` (one foot up), `right` mirrored,
  `{dir}_idle_0` and `_1` (head and shoulders drop a pixel).
- A class reads by its silhouette and one or two things: plate and a greatsword on the back
  (Warrior), hood and a staff with a rune crystal (Mage), white robe, circlet and mace
  (Priest), grey cowl and a mask (Thief), a tall pack (Merchant), headband with tails and bare
  arms (Martial artist), green hood, bow and quiver (Ranger), a shield with a gold diamond
  (Paladin).

## Colours

The hero keeps `u U n` for hair, `k s S` for skin and `b B c` for the player's colour, and
nothing else on the hero uses those keys: wood, boots and packs are `r` and `y`. In
`data/appearance.toml` the default Sea Blue turns `b B c` into the island's slate and sea
(`Q V d`), red and green use the island's clay and leaves, and black hair is `m` instead of
`K`. Villagers that `data/npcs/` recolours keep the keys those recolours expect (see
`docs/ART_GUIDE.md`).

Every sprite comes from `tools/art/people.py`; `python3 tools/art/art.py check` fails if the
files differ from it.
