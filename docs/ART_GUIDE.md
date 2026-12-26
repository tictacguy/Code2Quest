# Art guide

All art in Code2Quest is made for this project and stored as text in `assets/sprites/*.sprite`. This guide is the contract between the artists and the engine: the names, sizes and frames below are what the game looks up.

## The look we want

16-bit era fantasy RPG pixel art: warm, readable, a bit storybook. The world is original. **Do not copy or trace anything from existing games:** no recognisable characters, monsters, logos, interface frames or tiles. People should recognise the genre, never a specific game.

## Palette

Only the colours in `assets/palette.toml` (one character per colour, `.` is transparent). Each ramp goes dark to light:

| Ramp | Keys | Use |
|---|---|---|
| ink | `K` | outer outlines of characters, monsters, props |
| stone | `1 2 3 4 5` | stone, metal, shadows, clouds |
| cream | `W` | brightest highlights, paper, eyes |
| red to fire | `r R o O` | cloth, blood, fire, roofs |
| gold | `y Y L` | gold, brass, light, straw |
| green | `g G h H` | foliage, grass |
| blue | `b B c C` | water, cloth, sky, ice |
| teal | `t T` | rune light, magic |
| purple | `p P v` | magic, night, shadow creatures |
| brown | `u U n` | wood, leather, earth, hair |
| skin | `k s S` | skin shadow, skin, skin light |

### Scenery materials and biomes

Tiles are drawn once, on material keys, and a map's biome decides what colour those keys take
on that map (`biome = "autumn"` in the map file, colours in `assets/palettes/autumn.toml`).
People, chests and the interface always keep the base colours. The values in `palette.toml`
are the summer look of the islands.

| Material | Keys | Use |
|---|---|---|
| line | `m l` (`line-ink`, `line-shade`) | outlines and shade of scenery, tinted, never black |
| foliage | `i I j J` (`foliage-1..4`) | grass, leaves, hedges |
| canopy | `7 8 9 0` (`canopy-1..4`) | tree crowns and bushes (`tree_a`, `tree_b`, `bush`, `bush_a` ... `bush_f`); the same greens as foliage in summer, apart so autumn can turn trees red while the grass stays, and so at night they keep a deep green of their own, darker than the grass in their shadows |
| water | `a A d D` (`water-1..4`) | sea and lakes, deep to spray |
| sand | `e E f` (`sand-1..3`) | beaches, dunes |
| soil | `z X Z` (`soil-1..3`) | paths, bare earth |
| clay | `M N q` (`clay-1..3`) | clay roof tiles, pots |
| slate | `Q V` (`slate-1..2`) | slate roofs |
| plaster | `x w` (`plaster-1..2`) | whitewashed walls |

A biome may also recolour `stone-1..5` (walls, rocks) and `umber oak tan` (wood), since on
tiles they mean the same material everywhere. By convention it leaves alone `K`, `W`, the
flower and accent colours (`r R o O y Y L P v`), skin (`k s S`) and `blush`: those belong to
people and small details. For the same reason animals are drawn on base keys, not on
materials, so a hen does not change colour with the roofs. Only their lines (`m l`) follow
the biome.

Animals (`animals.sprite`: `hen`, `cat`, `crab`, `gull`, `dog`, `crow`, `butterflies`, `fish`)
have several poses by day, `f0` to `f3`, and two frames for the night, `n0 n1`: asleep, or for
the crab dug into the sand. `butterflies` is a pair over a flower patch, walkable,
with an empty night frame so they are gone after dusk. `fish` goes on a water tile: `f0` is a
ripple, `f1` to `f4` the leap and the splash. Their `[anim]` tables in `data/tiles.toml` set the
order and the pauses; each animal starts at its own point, so no two move in step.

An animal whose tile has `moves` (the hen, the cat, the dog, the gull, the crow, the crab and the
`sheep` in `wilds.sprite`) also needs `walk_down_0 walk_down_1`, `walk_up_*`, `walk_left_*` and
`walk_right_*` (the crab, which scuttles, only left and right), `react_0` to `react_2` for when the
hero comes up, and, if it `flies`, `fly_0 fly_1`. `cargo run -- --check` names any frame that is
missing. `tools/art/walkers.py` draws them.

To see a biome, add `--biome ID` to any `c2q-art` command.

Biomes in use: `spring` (Thornwick). Tiles are moving onto the materials zone by zone. A tile
still drawn with `K` outlines or the old valley greens and blues (`g G h H`, `b B c C t`) keeps
those colours in every biome.

| State | Tiles |
|---|---|
| On materials (outline `m`, scenery keys, or stone and wood) | `grass`, `grass_flowers`, `path`, `sand`, `water`, `cobble`; `tree`, `forest`, `bush`; `roof_red`, `roof_blue` and their edges, `wall_wood`, `wall_stone`, `door`, `door_shut`, `window`, `lamp`; `well`, `hedge`, `flowerbed`, `pot`, `statue_l`, `statue_r`, `fence_h`, `fence_v`, the four signs, `barrel`, `crate`, `dock`, `dock_shore`, `washing`, `boat`, `flowerpot`, `plank_float`, `bridge_h`, `bridge_v`, `bridge_v_n`, `bridge_v_s`; the open world's `rune_stone_a`, `rune_stone_b`, `glowstones`, `lever_up`, `lever_down`, `mill_sluice_closed`, `mill_sluice_open`, `quarry_block`, `quarry_rubble`, `scribe_statue`, `ow_mill`, `drystone_h`, `drystone_v`, `apple_tree` |
| On base keys by choice | `field` (wheat stays golden), `reeds` (the greens of `grass_tall`, so the two join), the animals (see above) with `sheep` |
| The Vale and the overworld, to do | `grass_tall`, `pine`, `hill`, `mountain`, `rock`, `cliff`, `swamp`, `rapids`, `waterfall_top`, `waterfall`, `barge`, the `ow_*` icons |
| The weir, to do | `ow_weir`, `dwall_wet`, `dwall_wet_face`, `dfloor_wet`, `dwater`, `sluice_closed`, `sluice_open` |
| Dungeons, to do | `dfloor`, `dfloor_moss`, `dfloor_cracked`, `dwall`, `dwall_face`, `dwall_cracked`, `pillar`, `rune_pillar`, `torch`, `stairs_down`, `stairs_up`, `rubble`, `bones`, `sealed_door`, `sealed_door_open`, `pedestal`, `rune_plate` |
| Interiors (no biome, outline only) | `floor_wood`, `floor_stone`, `rug`, `counter`, `shelf`, `bookshelf`, `bed`, `table`, `chair`, `hearth`, `altar`, `pew` |
| Kept on the base palette by the engine | `chest_closed`, `chest_open` |
| Not used on any map | `fountain` |

## Rules

1. **Light comes from the top left.** Highlights on upper left edges, shadows on lower right.
2. **Outlines:** characters, monsters and props get a dark outline (`K`, or the darkest colour of the local ramp for a softer inside line). Use selective outlining: where the outline meets a lit area it can take a dark colour of that ramp. Ground tiles have **no** black outline.
3. **Cluster shading, no pillow shading.** Shade in clusters that follow the form and the light direction. Never draw a dark rim all round with a bright centre.
4. **Measured dithering.** Use it only on large smooth surfaces (sky, backdrops, big stone faces) and only as a 50% checker between two adjacent ramp colours. No noise.
5. **No orphan pixels or jaggies.** Lines step evenly (1-1-1, 2-2-2, 1-2-1…), no stray single pixels unless they are a deliberate highlight.
6. **Readability first.** Every sprite must read clearly at 1x on the in-game backgrounds. Characters need a clear silhouette and contrast against grass, stone floor and wooden floor.
7. **Tiles must tile.** Ground tiles repeat without visible seams or obvious grid patterns: vary detail positions, avoid features touching the edges unless they continue on the other side.
8. **Few colours per sprite.** Usually 3 to 4 colours per material and 8 to 14 colours in a whole sprite.

## File format

```text
# a comment
sprite oswin
size 16 16
frame down_0
......KKKK......
(16 rows of 16 keys)
frame right_0 = mirror left_0
```

`= mirror <frame>` flips an earlier frame horizontally, `= copy <frame>` repeats it. Several sprites can share one file.

## Tools

Build once with `cargo build --bin c2q-art`, then (no rebuild needed while editing, thanks to `C2Q_CONTENT_DIR=.`):

```sh
C2Q_CONTENT_DIR=. target/debug/c2q-art sheet --filter characters --bg grass   # contact sheet per file
C2Q_CONTENT_DIR=. target/debug/c2q-art compose docs/art-scenes/village.txt     # tiles and sprites together
C2Q_CONTENT_DIR=. target/debug/c2q-art screen village --night                 # a real screen at 22:00, lights on
C2Q_CONTENT_DIR=. target/debug/c2q-art map saltmere --scale 1                  # a whole map, as the game draws it
python3 tools/art/levels.py                                                   # the scarp placement rules, on a test island
```

PNGs go to `target/art/`. Look at them, fix, repeat. `cargo test` checks that every file parses and that the sprites below exist with the right sizes and frames.

The repository's social preview (`docs/images/social-preview.png`, 1280x640) is a scene too. After changing the logo or the title scene, render it again:

```sh
C2Q_CONTENT_DIR=. target/debug/c2q-art compose docs/art-scenes/social-preview.txt --scale 5 --out docs/images/social-preview.png
```

## What the game needs

Characters walk with `down_0 down_1 up_0 up_1 left_0 left_1 right_0 right_1` (right frames can mirror left ones). Optional: `{dir}_2` and `{dir}_3` for a four-step walk (a missing `_2` uses `_0`, a missing `_3` uses `_1`) and `{dir}_idle_0 {dir}_idle_1` for standing still. People can be any size: the engine stands them on the bottom edge of their tile, centred. Animated tiles use `f0 f1`; static tiles have one frame named `base`. Monsters use `idle_0 idle_1` (a subtle breathing or hovering motion) and optionally `act` (attacking pose).

### Tiles, 16x16 (`assets/sprites/tiles/`)

`terrain.sprite`: ground `grass` (v0-v3), `grass_tall`, `path`, `sand`, `field`, `water` and `swamp` (f0-f2). `water` is 128x128 so a wide sea does not show a grid: nothing in it may bunch, or the bunches come back every eight cells. Its dark strokes and its small waves both fill the sea evenly, each keeping its neighbours at a distance, never a dither, and the waves rise and fall in place, their turns of the loop dealt out so each frame's crests are as evenly spread. Objects: `tree_a`, `tree_b`, `tree_apple`, `pine_a`, `pine_b`, `bush`, `rock`, `stump`, `cliff`, `mountain`, `hill`, `bridge_h`, `bridge_v` and the two ends of `bridge_v`, `bridge_v_n` and `bridge_v_s`. For the edge of the wood (from `tools/art/thornwick.py`): ground `forest_floor` (64x64), the dark oak `tree_c`, `fern` and `thicket` (16x24). The fern lies flat on the ground, so it is inked only on its shaded side, below and to the right; a dark line all round made it read as a small W on the grass. For woods and clearings: the broadleaf trees `tree_d` (tall and narrow) and `tree_e` (low and broad), the pine `pine_c`, ground `canopy` (128x128, the roof of a wood seen from above) and `pond` (64x64, f0-f2). `bushes.sprite` (from `tools/art/bushes.py`): the low bushes `bush_a` ... `bush_f` for the edge of a wood. Flowery grass, forests and single trees are tiles in `data/tiles.toml` built from these (decals and alternative sprites).

`coast.sprite` (the shore, from `tools/art/coast.py`): ground `dune_grass` (64x64, sand held by grass); objects `marram` (a tuft of dune grass), `sea_pinks` (a cushion of pink flowers), `beach_rock` (a rock on the sand), `palm_a` to `palm_d` (78x72, 53 to 56 px tall: a coconut palm with six or seven broad fronds lit along their upper edge, on a trunk that leans and bends, in one long curve for `_a` and `_b` and in a swing for `_c` and `_d`, the second of each pair mirrored; the trunk stays lit from the west in all four, so alternate them freely), `sea_rock` and `sea_rock_b` (rocks standing in the sea, a ring of foam at the waterline), `driftwood` (one low log bleached by salt), `nest_eggs` and `nest_gull` (a gull's nest in a hollow of the sand, with eggs or with the gull sitting), `kite` (the children's kite lying on the sand, its tail curling away), `glint` and `glint_faint` (something small catching the light where a thing can be picked up: a tapered four-point star with no outline and no shadow, `f0` at rest and `f1 f2 f3` the twinkle, played by its `[anim]` table with each glint on its own time; `glint_faint` is every colour one step lower, for something half buried), and the surf `surf_a` to `surf_d` (the tile `scarp_surf`, see the scarps below).

`decals.sprite`: the small ground details listed under "Maps in layers".

`overworld.sprite`: map icons on a grass background, as on a classic world map: `ow_village`, `ow_ruins`, `ow_cave`, `ow_shrine`, `ow_signpost`, `ow_tower`, `ow_harbor`, `ow_weir`.

`dungeon.sprite`: `dfloor`, `dfloor_moss`, `dfloor_cracked`, `dwall` (top of a wall seen from above), `dwall_face` (front face of a wall), `dwall_cracked` (a face with a hairline crack: the secret wall, almost identical to `dwall_face`), `pillar`, `rune_pillar` (f0 f1, teal glow pulsing), `torch` (f0 f1, a torch on a wall face), `stairs_down`, `stairs_up`, `rubble`, `bones`, `sealed_door`, `sealed_door_open`, `pedestal` (stone altar holding a glowing page), `rune_plate` (f0 f1, a floor glyph).

`vale.sprite` (the wide Vale and its coast, from `tools/art/vale.py`), drawn whole and stood on the middle of their front row like the buildings, `block` on the rest of their foot, with `wall_shadow`:

| Tile | Sprite | Foot (across x back) | What it is |
|---|---|---|---|
| `wreck` | 112x96 | 6x3, 5 in front | a boat run aground, heeled over, its side stove in with the ribs bare, the red band of the family's boat, the mast broken, planks strewn beside it; the foot is the tiles the hull and planks cover, six on the back row and five on the two in front, and the open sand east of it walks; its own tile does not walk |
| `mountains_wide` | 208x144 | 13x5 | a massif for the edge of a map |
| `mountains` | 144x112 | 9x4 | the same |
| `mountains_small` | 80x72 | 5x3 | the same |

The mountains are drawn as the title's cliffs: far ridges pale and bluish with light snow on the highest tops, in front a ridge of dark stone split by cracks, lit edges, moss near the top, the light on the west side of every slope. Their foot rises and falls in long swells, never in even teeth, with no line of ink where it meets the ground, and grass grows up over its last pixels in tufts of uneven height; the tiles round them (`canopy`, rocks, hills) finish the join with the ground. Each comes in three variants, `v0 v1 v2`, the same light and different ridges; the engine picks one by place, so a chain of the same id does not repeat its skyline.

Rivers: `river` is fresh running water in the sea's own blue with a touch of green (64x64, f0-f2), a ground tile like the pond: it draws its own bank of mud on grass and sand, so it can bend in any shape a cell at a time. `river_mouth` goes where it meets the sea: the same water with broken foam, above both and with no bank, so it runs into each. `ford` (flat stones to step across) and the long bridge are floors over the river: east-west `bridge_long_w`, `bridge_long_h`, `bridge_long_pier_h` (over a stone pier, every few spans), `bridge_long_e`; north-south `bridge_long_n`, `bridge_long_v`, `bridge_long_pier_v`, `bridge_long_s`. The decks are those of `bridge_h` and `bridge_v`, the ends stone abutments.

`sand` and `grass` are 128x128 and keep their variation small, the darkest and lightest tones only as a light dither, so a wide beach or meadow shows no checks or patches repeating.

`town.sprite`: ground `cobble` (64x64, from `tools/art/terrain.py`), `floor_wood`, `floor_stone` (v0 v1); objects `barrel`, `crate`, `crates`, `pot`, `well`, `lamp` (f0 f1), `statue_l` and `statue_r` (from `tools/art/objects.py`), `fountain` (f0 f1), `flowerbed`, `hedge`, `bench`, `signpost`, `chest_closed`, `chest_open`, `counter`, `shelf`, `bookshelf`, `bed_head` and `bed` (the bed's two cells, and `bed_asleep_head` with `bed_asleep` for a sleeper with no person on it), `table`, `chair`, `hearth` (f0 f1), `altar`, `pew`, `rug`, `dock`; from `tools/art/thornwick.py`, `woodpile` (one cell), `woodpile_l` with `woodpile_r` (the pile under a board roof, side by side), `stump_axe`, and Nell's jetty: `dock_h` (a pier running east to west), `dock_h_shore` (its end on a stone abutment), `dock_rail` and `dock_rope` (fence pieces: a hand rail on the water north of the deck, roped piles on the water south of it).

`homes.sprite` (pieces for the homes of Thornwick, from `tools/art/homes.py`): `cradle_wood`, a cradle full of split logs; `table_great_n`, `_m`, `_s`, a table one cell wide and as long as you like (repeat `_m`); `bed_double_nw`, `_ne`, `_sw`, `_se`, a double bed, and `bed_double_worn_nw`, `_sw`, its west half sunk by one sleeper, used with the plain east half; three overlays for the low row of the back wall, 16x24: `wall_saw`, `blackboard` and `wall_portrait`; and `wardrobe_wall`, the oak wardrobe for the back wall. Also `oars_l` beside `oars_r` (16x40 each, four oars on a rail against the back wall) and `table_cups_l` beside `table_cups_r` (16x24 each, a low table with two used mugs).

`cottage.sprite` (from `tools/art/cottage.py`, drawn with the `homes` group) holds what changes with the story in Ommelda's house. On the wall's low row: `shelf_shells_l`, `_r` (twenty-one shells), `shelf_dust_l`, `_r` (their rounds in the dust), `shelf_shell_one_l`, `_r`; `wall_notches_two`, `wall_notches_gone` (one row and a paler patch), `wall_notches_one`. On the floor: the single beds `bed_nilo`, `bed_nilo_crumbs`, `bed_mira`, each under its `_head`; the tables `table_family`, `table_two_plates`, `table_three_plates`, `_n` over `_s`, for a rug; `bucket_sand` and the walkable trail spilt from it, `sand_trail_1` to `_6` from the bucket to the door, laid in that order: the last two lie over the carpet's south edge. For the other homes: `window_stars`, the window with starred curtains; the single bed `bed_patched_head` over `bed_patched`; `wall_saw_big_l` beside `wall_saw_big_r`, a saw for two over two cells of wall.

`trades.sprite` (from `tools/art/trades.py`). Wall overlays: `scythes` and `scythes_kept` (16x32, two scythes a cell; four and one in a row make ten, one of them bright), `wall_medal` (16x24) and `hat_rack_l` beside `hat_rack_r` (16x24 each, two hats of one kind, the right one worn through). Against the back wall, the last 8 rows empty: `stove` (16x40, lit, its pipe in the wall). In the room: `mannequin` (16x27), `mannequin_small` (16x20) and `table_cards_l` beside `table_cards_r` (16x24 each, a hand of cards face down at each end; seat the players left and right).

`rooms.sprite` (the insides of Thornwick's buildings, from `tools/art/rooms.py`). Every piece shows its top a step lighter, its front, and a darker side on the right, outlined in line ink (`m`) like the other interiors. Colours follow each building's front: oak and plaster for the tavern, pale stone and green copper for the Warmwell, rough sooty stone for the forge. Furniture that opens, a closed and an `_open` frame for loot: `dresser` (16x24, the top drawer pulled out, a cloth and a purse in it), `sideboard` (16x24, three plates on its rack; open, the doors wide on a jar, bread and folded cloths), `blanket_chest` (16x16, a painted chest; open, the lid up in dark oak over a folded blanket). The tavern: `bar_taps` (a `counter` piece with two brass taps, also `counter = true`), `keg_rack` (16x24), `stool`. The Warmwell: `bath_bench`, `wash_basin` (16x24), `cubbies` (16x24). The forge: `forge_hearth` (16x48, f0 f1 f2), `bellows` (24x16, so leave a free tile beside it), `quench_tub`, `weapon_rack` (16x24). For the big rooms: `armchair` (padded oak, facing down, for the tavern's hearth), `tavern_table_l` and `tavern_table_r` (one long table with tankards, a plate and a jug, the left piece first), `lute_stand` (16x24), `nightstand` (a candle and a note on it), `notice_board` (an overlay on `wall_timber_in`, like the window); in the forge `workbench_l` and `workbench_r` (one sooty bench, a vice and a hammer on the left, a bar of iron and tongs on the right), `coal_heap` (a shovel in it) and `grindstone` (16x24, a treadle and a trough under the stone). Walls and windows, and floors: see the tables below.

**Rooms in depth.** The tavern and the forge also have a set of pieces for rooms seen in three quarters, like the buildings outside. They follow these rules:

- **The walls.**
  - The back wall is two rows high: `wall_inn_top` (or `wall_forge_top`) on the top row and `wall_inn` (or `wall_forge`) on the row under it. The top row holds the ceiling's shadow and the wall plate or the soot; the low row holds the wainscot or the plinth, down to the floor.
  - The side walls are seen from above: `wall_inn_side_l` and `wall_inn_side_r`, with the top of the wall along the room's edge and the dark outside beyond it. They run the room's whole height, the two back rows included.
  - The front wall is low, so the room shows over it: `wall_inn_bottom`, with `wall_inn_corner_l` and `wall_inn_corner_r` at its two ends. The way out is a gap in the middle of it, a floor tile; its ends take their own frames by themselves.
  - The forge has the same set in stone, `wall_forge_*`.
- **Against the back wall.**
  - Anything that hangs on the back wall or stands in it is an overlay on the low row, never an object: an object there would take the wall's place, and the floor would show behind it. Overlays rise into the top row.
  - The overlays are the shelves `shelf_pantry` and `shelf_crockery` (16x32), `window_inn`, `wall_painting` and `wall_pans` (16x24), `hearth_inn` (16x32, its chimney breast up to the ceiling, f0 f1), and in the forge `wall_tongs` and `wall_weapons` (16x24).
  - Nothing stands on the floor under a window.
- **Along the other walls.**
  - On the side walls go `side_shelf_l` and `side_shelf_r` (16x24, low cabinets seen from above with things on top, each with a second look `_b` that the map picks by itself) and `keg_side_l` and `keg_side_r` (kegs lying with their heads to the room).
  - On the front wall goes `long_chest_l` with `long_chest_r`.
- **Seats.**
  - At the two ends of a table go `chair_side_r` on its left and `chair_side_l` on its right, each facing the table.
  - Behind the table, on the row above it, go the chairs facing down (`chair`). Never put a chair facing down beside a table.
  - `inn_table_l` and `inn_table_r` make one table with a deep top.
  - At the counter, `bar_stool` (16x24) stands on the row in front of it, its seat just under the counter's edge. Leave a tile between two stools.
- **Shadows.** Furniture sets `wall_shadow = true` in `data/tiles.toml`: its own shape falls on the floor, down and to the right. It never falls on other furniture.
- **The layout.**
  - Lay a room out in zones that touch, such as the counter with its shelves, the hearth with its rug, armchair and woodpile, the tables, and the store with its kegs, chests and sacks.
  - Fill corners with small groups (`sacks`, `basket`, `barrel`, `crate`, `woodpile`) rather than single pieces in open floor. A smaller room is better than empty floor.
  - No beds in a common room, and no rug running up to a wall.

**Rooms at the scale of the people.** Every interior is laid out to these rules, with the pieces from `tools/art/furnish.py` in `town.sprite`:

- **Sizes.** A chair takes one cell, a table two (`table_long_n` over `table_long_s`) or four (`table_sq_nw`, `_ne`, `_sw`, `_se`), a bed two (`bed_head` over `bed`). Pieces against the back wall stand on the first floor row and rise over the wall's face, their feet by the skirting (the last 8 rows of the sprite empty) and their shadow on the wall and the floor: `sideboard_tall`, and the low chests `dresser_tall` (a candle on it) and `dresser_low` (nothing on it). `shelf_pantry_floor` and `shelf_crockery_floor` are taller, on one cell too (the inn's shelves standing on the floor of a room whose wall is one row high). Never a bed or a table as small as a chair.
- **A rich house.** `parlour.sprite` (from `tools/art/parlour.py`), pieces against the back wall like `dresser_tall`, the last 8 rows empty: `console_l` beside `console_r` (16x32 each, a hall table with a low shelf, closed at the back, with an empty vase), `mirror_tall` (16x32, a standing mirror, clean, a thread of gold in its frame) and `toy_shelf` (16x40, a boat, a ball and two blocks, all in order). The vase stands a little over the wall: keep pictures off the two cells above the console.
- **The tavern and the bailiff's house.** `tavern.sprite` (from `tools/art/tavern.py`): `hearth_mugs_l`, `hearth_mugs_c`, `hearth_mugs_r` (16x32 each, overlays on the wall's low row: one wide hearth, seven mugs with a name carved on each along its mantel, the fire in the middle cell), `counter_register` (the bar's west end in place of `counter_l`, the guest book open on it), `nightstand_wall` (16x24, a bedside table against the back wall) and `table_great_c` (a middle cell of `table_great_m` with a candelabrum).
- **A room that is not a rectangle.** `room_dark` fills the outside, only above a wall or beside it: below one, the engine takes it for floor.
- **Against the back wall.** The tall pieces stand in a row on the first floor row, leaving part of the wall free; nothing stands under a window. Beds go there too, the headboard against the wall.
- **In the middle.** A rug with the table on it and the chairs set evenly round it. A free way runs from the door to the middle, a mat (`rug`) on the door's cell, a plant in each corner by the way out.
- **How much.** Five to eight things in a room, each where it is used: the bed in the bedroom, the sideboard in the kitchen, the counter and its shelves in the shop. One floor all over, one band of wall at the top.
- **The stairs.** `stair_up_{w,m,e}_{n,s}` is a flight of six steps three cells long and two deep along the back wall, rising east into the corner, a railing over its stringer; `stair_down_*` is the same opening going down into the dark. Their north row rises over the wall's face. The west column is the foot: both its cells are walked on and hold the warp.
- **At the mouth of the stairs.** Every flight, up or down, is entered from its first step, on the west. Beside it lies a red rug half a cell deep, in the right half of its cells, and as long as what it touches, to the pixel: the whole side of a flight up, as far as the floor goes, and the first step of one going down. So there is one drawing for each length: `stair_rug_up_n` over `stair_rug_up_s`, `stair_rug_down_n` over `stair_rug_down_s` (the lighthouse's too), and `stair_rug_round`, one cell, for the lighthouse's flight up. The cells of the rug never hold furniture and there is a free way to them. From each of them you step onto the flight: both west pieces have `enter_from = "left"` and a warp to the same place, and whoever comes back arrives on the lower cell. Under Grandpa's door the rug is `stair_rug`, as wide as the door. The room's floor shows on the rest of the cell. `rug` is for the way out of a house.
- **The lighthouse.** Its round rooms take `stair_round_w` and `stair_round_e`, a flight of four steps two cells long and one deep along the back wall, rising east into the curve of the wall; `stair_round_w` is the foot and holds the warp. The way down is `stair_down_round_{w,e}_{n,s}`, the opening of the stairs down two cells long, its foot on `stair_down_round_w_s`. `sea_chart` is a chart on a board leaning on the curved wall, one cell, not walked on. `table_long_broken_n` over `table_long_broken_s` is `table_long` after it gave way: split in the middle and fallen in, a leg snapped on the floor.
- **Under a table on a rug.** The ground under an object is the one most of its neighbours have, so a table in the middle of a rug would take a piece of the rug's edge. The tables and chairs that stand on a rug name their ground in `data/tiles.toml` instead: `table_sq_*` and `table_wares_*` (Pell's table of wares) on `carpet_c`, `table_long_n_rug` on `carpet_n` over `table_long_s_rug` on `carpet_c`, and `chair_side_r_rug` on `carpet_w` and `chair_side_l_rug` on `carpet_e` at the rug's two edges. On bare floor use `table_long_n`, `table_long_s`, `chair_side_r` and `chair_side_l`.

`grotto.sprite` (the sea cave on the Coast, from `tools/art/grotto.py`): ground `grotto_floor` (128x128, worn rock in broad plates), `grotto_rock` (64x64, the top of the walls), `grotto_face` (64x16, their front, crusted with shells; its top three rows stay dark, since they come out over the floor where a face ends), and `grotto_pool` (128x64, f0-f2, the water that gives light, in `t T D`). On a wall seen from above, the shells go on the side that meets the floor: `shells_w`, `_e`, `_n`, `_nw`, `_ne`, `_we`, `_nwe`, each with a second look `_b`. Every shell has its hinge in the rock and its mouth towards the room, whichever side its wall is on. No large shell in the pale stone keys: with a small one under it, it reads as a skull. `shell_niche` (112x24, the last 16 columns empty) is a shelf six cells long with twenty-three shells from the smallest to the largest: the fourth is a big orange one that belongs further right, where its place is empty; `shell_niche_set` is the same row with it back in its place; `stone_door_ajar` (48x32) is a stone door left ajar, with the wall on both sides. `shell_glint` (16x16, and `_b`) is a fallen shell with a little of the pool's teal in its mouth: it can be walked over, and a few of them, never in a row, lead the eye to the door. The niche, both ways, and the door take `block` on the other cells of their foot.

Three pieces for Thornwick: `dock_h_rings` (`town.sprite`, tile `dock_h_pond_rings`: the jetty's boards with two iron mooring rings each), `sheep_pen_gored` (`structures.sprite`: the pen's stake by the gap, with the marks of two horns, short and deep, side by side; the same frames as `sheep_pen`), and hay in `rooms.sprite`: `hay_l` beside `hay_r`, one round heap two cells wide, and `hay_low`, a little of it strewn on the floor, walked on.

`river.sprite` (chapter 2): ground `rapids` (f0-f2, white water in a gorge), `waterfall_top` and `waterfall` (f0-f2, a falling curtain that repeats down a column and sideways; the top tile is the lip); floor `plank_float` (planks lashed across two ropes, water shows between them); object `barge` (32x16, a flat river boat seen from above).

`weir.sprite` (chapter 2): `dwall_wet` and `dwall_wet_face` (the weir's wet wall, top and face, with a keeper's tally scratched into the face), `dfloor_wet` (v0-v2, flagstones with puddles), `dwater` (f0-f2, dark channel water), `sluice_closed` and `sluice_open` (an oak and iron gate in the wall, used like `sealed_door`).

`yard.sprite` (from `tools/art/yard.py`), small things around the houses of a village: `flowers_warm_a`, `flowers_warm_b` (red and gold) and `flowers_cool_a`, `flowers_cool_b` (violet and white), beds straight in the grass with no box and no outline, floors like the slabs, so that whoever walks through is drawn over them; put a few side by side, the two variants mixed, for a patch of any shape. `stepping_stones_a` and `stepping_stones_b`: two flat slabs each, floors, to lay down a column between a door and the road. `stones_small_a` (three stones) and `stones_small_b` (two), objects with no shadow of their own, not walked on.

`barn.sprite` (from `tools/art/barn.py`), what a barn keeps when its work has stopped: `sacks_web_l` beside `sacks_web_r`, two pairs of sacks with a cobweb strung between them.

`ebb.sprite` (the Drownway and its bank, from `tools/art/ebb.py`): `causeway_lamp_a` and `_b` (16x30, dark, hung with weed even on the dry road) and `causeway_lamp_drowned_a` and `_b` (16x24, the sea halfway up them, on `river`); the long bridge under water, `bridge_drowned_n`, `_v`, `_pier_v` and `_s` (16x16, on `river`), which take the place of `bridge_long_n`, `_v`, `_pier_v` and `_s` one for one; the cart, `ow_cart_l` and `ow_cart_r` (16x24 each, side by side), its shafts to the east; and `mule` (22x22, `f0` still, `f1` an ear, `f2` the tail, `n0 n1` asleep on her feet), to stand in the cell east of the shafts.

`yard.sprite` (from `tools/art/yard.py`), small things around the houses of a village: `flowers_warm_a`, `flowers_warm_b` (red and gold) and `flowers_cool_a`, `flowers_cool_b` (violet and white), beds straight in the grass with no box and no outline, floors like the slabs, so that whoever walks through is drawn over them; put a few side by side, the two variants mixed, for a patch of any shape. `stepping_stones_a` and `stepping_stones_b`: two flat slabs each, floors, to lay down a column between a door and the road. `stones_small_a` (three stones) and `stones_small_b` (two), objects with no shadow of their own, not walked on.

`wilds.sprite` (the open world, from `tools/art/wilds.py`): `rune_stone_a`, `rune_stone_b` and `glowstones` (night frames `n0 n1`), `lever_up`, `lever_down`, `mill_sluice_closed`, `mill_sluice_open`, `quarry_block`, `quarry_rubble`, `scribe_statue`; the landmark `ow_mill` (28x28, the marsh mill, its wheel on the east side in the race, so set it with the water to the east); `ow_village_big` (48x48, Thornwick from the Vale: five cottage roofs and the forge with its chimney, trees between them and the road in; it covers 3x3 cells, anchored on the middle of the front row, which is the way in and walkable, with `block` on the other eight); the wall piece `drystone` (see "Structures"); ground `reed_bed` (v0 v1); and `sheep` (`f0` head up, `f1` grazing, played by its `[anim]` table so each sheep keeps its own pace).

`hiding.sprite` (hiding places for Thornwick's secrets, from `tools/art/hiding.py`), each full, something waiting inside with a glint on it, and `_empty` once the player has taken it: `pot_old` (16x16, an old clay pot, chipped at the rim, moss on its shoulder, a cloth stuffed in its mouth), `tree_hollow` (56x64, 63 px tall: an old oak with `tree_c`'s lobes set high and round over a straight trunk about half as wide, short roots of different lengths, a hollow in the trunk and a pouch in it), `log_hollow` (16x16, a log lying on its side, its open end turned to the viewer, a pouch inside).

`saltmere.sprite` (the family's island, from `tools/art/saltmere.py`). Outside, the lighthouse and the boathouse are each drawn whole, at the hero's scale, and stood on their door tile like any object. Anyone north of the door's row is behind them. `lighthouse_door` is the tower as on the title (grey stone banded red, a railed gallery, the lit lantern, a red dome), 128x256 on a footing of rough stones. Its foot covers 7 tiles across and 3 rows back, with the door in the middle of the front row. `boathouse` (112x144) is a timber building with its gable to the sea, slates on the roof and the double doors open on the boat's bow. Its foot covers 7 tiles across and 4 rows back, with the doors in the middle of the front row; a `slipway` runs out of them. Both door tiles are walkable. `block`, an invisible object, goes on every other cell of their foot. Also here: the cliff under the ledge, `cliff_face` (the top course, the ledge's grass lipping over) and `cliff_foot` (the bottom course, rubble at its foot), ground 64x16 drawn like the story's rocks: the engine samples ground by world pixel, so a face of any width repeats only every 64 pixels; `cliff_end_w` and `cliff_end_e` (16x32 objects on the foot's tile, sand under them) round off its two ends; `cliff_stairs` (steps cut into the rock, repeating up the face), `cliff_side_w` and `cliff_side_e` (the ledge's edges where it runs north to south); `grave_gramps`, `shed_doors`, and the boat under its tarp in three pieces `boat_tarp_l`, `boat_tarp_c`, `boat_tarp_r`. Inside: `lh_hearth` (32x40, f0 f1 f2; its breast, mantel and fire stay inside its one cell, the chimney narrower above), `lh_hearth_out` (the same with the fire dead: burnt logs on ash, one frame, no glow), `wardrobe`, `wardrobe_open`, `sea_chest`, `dust_sheet` (16x24, an armchair under a dust sheet: a square back and arms in warm cream, folds in straight lines, its feet showing under the hem), the grandfather's door `door_gramps` and `door_gramps_broken` (overlays like `door`), and for the morning after `table_broken`, `chair_broken`, `crockery_broken`, and `covered_body` (24x18, a slate wool blanket laid straight over someone on the floor, seen from above; it blocks and casts no shadow).

`grave_gramps_shell` is the same grave with the striped shell left at its foot.

`shed.sprite` (the boathouse inside, from `tools/art/shed.py`): the back wall `shed_wall` with its top `shed_wall_top`, the portholes `shed_porthole` and a pair of oars `shed_oars_l` with `shed_oars_r`; the walls seen from above `shed_side_l` and `shed_side_r`, the low south wall `shed_bottom` and its corners `shed_corner_l` and `shed_corner_r`; `shed_void` for the dark outside the room.

`buildings.sprite` (Thornwick's buildings, from `tools/art/buildings.py`): each drawn whole at the hero's scale and stood on its door tile, like the boathouse. The door tile is walkable, `block` goes on every other cell of the foot, and anyone north of the door's row is behind the building. The door is in the middle of the front row.

| Sprite | Size | Foot (across x back) | What it is |
|---|---|---|---|
| `tavern` | 144x169 | 9x4 | the Barley & Bell: a red tile roof with a dormer and two chimneys, a jettied timber upper floor over stone, a veranda with tables and barrels, a brass bell with barley for a sign |
| `warmwell` | 176x195 | 11x4 | the bathhouse over the hot spring: dressed stone, a verdigris copper roof, a lantern breathing steam, arched windows, a porch of four columns over steps |
| `forge` | 112x167 | 7x3 | Brannock's forge: rough stone, slates, a big chimney with smoke, an open bay under a lean-to with the hearth, the anvil and the quench tub |
| `shop` | 112x117 | 7x3 | Pell's Provisions: thatch, plaster between timbers, striped awnings over two windows of goods, crates and a sack |
| `elder_house` | 112x145 | 7x3 | Elder Hal's house: stone below, plaster above, slates, a round study tower with a weathervane and a window of books |
| `farmhouse` | 144x115 | 9x3 | Dunstan's farmhouse: long and low, field stone, a deep thatch, a stable half-door with hay, bales and a cart wheel |
| `cottage_thatch` | 80x97 | 5x2 | plaster and timbers under thatch, a round green door, flower boxes |
| `cottage_slate` | 80x97 | 5x2 | field stone under slates, blue shutters and door, a bench and a rain barrel |
| `cottage_slate_b` | 80x97 | 5x2 | the same stone and slates told apart from `cottage_slate`: an arched red door, a wide three-pane window with red shutters, a small window with a flower box, the chimney at the east end, the rain barrel at the east corner |
| `cottage_tile` | 80x97 | 5x2 | plaster over stone under red tiles, a woodshed stacked with logs at the west end |
| `home_long` | 80x84 | 5x2 | a home: long and low, plaster and timbers under thatch, a small window either side of the door |
| `home_tall` | 48x104 | 3x2 | a home: narrow, two floors, field stone below and plaster above, a steep slate roof |
| `home_porch` | 48x90 | 3x2 | a home: small, plaster under red tiles, a little gabled hood over the door on two posts |

Volume: every building is seen from above at three quarters, and these rules make it read as a solid.

1. The roof is the biggest thing. Its front slope shows above the wall, from the ridge (capped, lit along its top) down to the eave, and takes half the building's height or more.
2. Thickness shows. The eave is an edge three or four pixels deep, lit on its top row and inked under it. A hipped roof's ends are sloping faces, the west one in the light and the east one in shade. Without a hip, the ends show a lit board at the west and a shaded edge at the east. A gable that faces us (a dormer, a porch) has its two roof bands running back from its edges. A chimney is a block with its east side in shade and a dark flue in its cap.
3. Shadows. The eave throws a shadow on the wall right under it, a sharp dark edge and then four rows that fade out. The building's shadow on the ground, to its east and along its foot, is cast by the engine: the tile has `wall_shadow = true`. Do not paint it in the sprite.
4. Outline. Roof, walls and anything that juts out are outlined in ink (`K`).

The same rules apply to Saltmere's `boathouse`. Buildings made of tiles (roof and wall pieces) stay as they are. Thornwick's houses are being redrawn whole, and the wall pieces also make the walls of rooms, where an eave's shadow at the top of every tile would draw stripes.

Day and night: every building with windows has day frames `f0..` and night frames `n0..`, played by its `[anim]` table. By day the windows are dark glass with the sky in them; from dusk to dawn they are lit. The tiles have `glow`, so after dark the engine draws them keeping lemon, gold and flame (`L Y O`) at their day colours and lights the ground at the door. Those three keys are therefore used only for light on these sprites: brass and straw take `Z X y` or `E e`, the copper roof is dark `t` with `T` only on its seams, since `T` (rune) never darkens. The forge's smoke and the Warmwell's steam rise in six frames that loop (`f0..f5`, and `n0..n5` for the Warmwell): puffs that swell, then shrink apart and fade into a half-tone at the top. The forge has no windows and no night frames: its hearth glows day and night.

`town.sprite` also has Saltmere's disused jetty and the boat shed's slipway, from `tools/art/bridges.py`. The jetty runs north to south like `dock`, in grey weathered boards with piles out of true. `dock_old` and `dock_old_shore` are floors (one board is missing and the water shows through). `dock_old_end` is its splintered end. `dock_old_gap` is an object on water where a stretch fell in: two leaning piles and a board hanging, so it cannot be crossed. `slipway` is a floor on the sand, two runners on sleepers. `slipway_water` is an object on water where the runners go on under the surface.

`scarps.sprite` (from `tools/art/scarps.py`) holds the edges of raised ground, for maps on more than one level. There is one set of pieces in two skins: `scarp_earth_*`, soil under grass, for meadows and hills, and `scarp_rock_*`, a cliff of brown earth with beds of dark rock, for headlands and sea cliffs. A level is a block of grass cells one height above the ground around it, and levels stack into tiers. An earth level has a face one row high, or two where it is marked tall; a rock level is always tall, with a face of two rows.
- `_s` is the face under a short level's south edge, a ground tile 64 wide on the row below the level. A tall level's face is `_s_tall` on the first row and `_s_low` on the second. The level's grass lips over its top.
- `_n`, `_w` and `_e` are rims on the level's own edge cells, and `_nw` and `_ne` are its outer corners. They are objects, transparent over the grass.
- `_in_nw` and `_in_ne` join two rims on a cell whose only lower neighbour is on that diagonal. `_sw_rim` and `_se_rim` are the south corners, and `_in_sw_rim` and `_in_se_rim` end the rim beside them. The `_in_` pieces are walkable.
- `_sw` and `_se` go over the face's end cells (`_sw_mid` and `_sw_low`, `_se_mid` and `_se_low` on a tall face), so an edge stepping one cell a row reads as one sloping face. Where that end stands on the edge of the level below and its side carries on down, the end takes `_w` or `_e` (`_sw_w`, `_se_e`, `_sw_low_w`, `_se_low_e`), so the lower rim runs on under the diagonal. `_in_sw` and `_in_se` go over a face cell that meets a level coming further south.
- On rock, `_sw2*` and `_se2*` are a gentle slope (one row down over two cells) and `_swv*` and `_sev*` a steep one (two rows down in one cell). The two letters after them say what each end of the slope meets, so its edge bends to come in along it: `h` a straight south edge, `v` a straight side, `d` a 45-degree corner or another slope (`_sw2hd_rim`, `_sevdd_b`). Their `_in_` pieces are the level's own cells beside the slope, where its rim spills over. `levels.py` uses them only where the map already has one in that run, as with stairs, so a coast is rounded only where it is asked to be. A gentle slope's foot over the sea takes `_low_a_sea` and `_low_b_sea`, with foam washing against it. A steep slope that runs down into a straight side gives that side's cells beside its face `_in_mid` and `_in_low`, so the face carries on into the side. One that rises from a side with a face beside it on the lower side (stairs, a south edge's face, another corner's face) takes `_a_face` and `_b_face`, so no ground shows between the two faces.
- `_w_mid` and `_e_mid` (rock) are a `_w` or `_e` rim whose neighbour on that side is the face of a corner jutting out above it (`_sw_mid`, `_se_mid`): the face fills the bite at the rim's edge, where a plain rim shows the ground.
- `_stairs`, `_stairs_l` and `_stairs_r` are steps cut into the face, one or two tiles wide; on a tall face the same piece goes on both rows. They are ground and walkable.
- `scarp_shade` (on grass) and `scarp_shade_sand` (lighter, on sand) are the shade a face casts on the row under it: walkable floors, only under the straight face, not under stairs or the sloping ends. The shade east of an `_e` rim is drawn by the engine: do not place `scarp_shade_e` or `scarp_shade_e_sand` by hand. `levels.py` no longer places them either; where an old map still has them they are walkable floors and draw nothing. Where a face stands in the sea, the row under it takes `scarp_surf` instead (`tools/art/coast.py`): foam and fallen boulders.

Everything else blocks. A level is at least two rows deep everywhere: a cell lower both above and below has no piece that can draw it. The rules for which piece goes where are written out in the header of `scarps.py`, and as code in `tools/art/levels.py`: `place(heights, skin)` takes a grid of heights and returns the piece for every cell, so a map is built from its heights rather than by hand. A map built that way keeps its heights beside it in `data/maps/<id>.levels`, one character a cell: `0` for the ground and the sea, `1` to `9` for a level of earth, `A` to `I` for a level of earth with tall faces (two rows, the `_tall`, `_mid` and `_low` pieces, like rock), `a` to `i` for a level of rock (`a` and `A` are 1). `python3 tools/art/art.py check` places the pieces again from that file and fails if the map has drifted. A map's legend key is always one character, chosen as in Legend keys below; `tests/map_legend.rs` checks it. `docs/art-scenes/saltmere.txt` (a headland in three steps of rock) and `docs/art-scenes/scarps-earth.txt` (earth levels, stairs and corners) were generated the same way.

Every floor of the lighthouse is the same round room, 9x7 tiles, a little wider than the tower outside. It is drawn as two big objects: `lh_<floor>_top` (144x32, the back of the round wall with its windows) on the tile (4, 1), and `lh_<floor>_low` (144x80, the wall's sides and its near band, cut away so the room shows) on the tile (4, 6). The floors are `living`, `sleep` and `attic`. A map cell holds one tile, so both pieces block, except `lh_living_low`, whose cell is the way out. They cast no shadow. `lh_void` goes under every other wall cell and outside the circle: it blocks and draws the floorboards (`floor_wood`), so the floor runs right up to the wall, and outside the circle the pieces cover it with black. The floor tile goes on the cells marked `.`:

```text
K#######K
#########
##.....##
#.......#
#.......#
##.....##
K###.###K
```

That is the living floor, with its way out at (4, 6). On `sleep` and `attic` the last row is all wall. `saltmere.walkable(floor)` gives the mask for each floor from the art.

`structures.sprite`: `roof_red`, `roof_blue`, `chimney`, `wall_wood`, `wall_stone`, `door`, `window`, `sign_inn`, `sign_weapons`, `sign_armor`, `sign_items`, `fence`; for Thornwick's cottages `roof_thatch`, `roof_slate`, `wall_plaster`, `window_flowers`, `door_round` and the pen's `sheep_pen` (see "Structures" below).

### The nomad merchants (`nomads.sprite`)

Everything for the two merchants who roam the Vale comes from `tools/art/nomads.py`, in two files: `tiles/nomads.sprite` for the tents, the camp and the goat, `characters/nomads.sprite` for the people and the firefly.

| Tile | Sprite | What it is |
|---|---|---|
| `ow_nomad_tent` | 24x24 | the tent as it shows on the Vale: a bell tent of undyed canvas with terracotta bands, a red pennant, a lamp in the door. It is a little taller than a person so it reads as a place to go in, and with its ink it is exactly as wide as its cell. No map writes it: the engine stands it where a merchant is. `glow` keeps the door lit after dark |
| `nomad_tent` | 48x40 | the round tent of the camp, seen from above at three quarters like the buildings: a cone of sewn panels under a red crown, a thick curved rim that shades the wall, a woven band, the door an arch with its flap rolled up and a lamp inside. Stood on its door cell like the `boathouse`, 3 cells across and 2 rows back, `block` on the other cells of its foot; `wall_shadow` and `glow` |
| `campfire` | 16x16, f0 f1 f2 | a ring of stones round crossed logs, the flames licking; `glow` |
| `nomad_rug` | 16x16 | a woven rug, a floor with no ground of its own, so the ground round it shows under the fringe |
| `nomad_crates` | 16x16 | two crates and a sack, the merchant's stock |
| `goat` | 16x16 | Saffa's goat, brown with green packs. Poses `f0`..`f3` (head up, grazing, an ear flicked, chewing), `n0 n1` asleep, and the walk and bleat from `tools/art/walkers.py`, like the sheep. It moves (`moves`, on grass, sand and the forest floor) |

On the tents and the fire, lemon, gold and flame (`L Y O`) are kept for flame and lamplight, since `glow` leaves them lit at night: rope and brass take `Z X y`.

`characters/nomads.sprite`: `saffa` (a terracotta kerchief over grey hair, an ochre shawl over a plum dress, a crook) and `ilvo` (a mustard bandana, a teal shirt under a leather apron, sooty hands, a copper pot at his hip), made like the people of `people.py` with its bodies and heads, 20x22, with the same frames. `firefly` is 6x6, `f0`..`f3`: a dark brown body, a pale wing a pixel wide on each side, a yellow-green tail light that pulses (light, lighter, light, half out). It has no glow of its own: the engine adds the light and the drift.

### Reedholm (`reedholm.sprite`)

The lake town's pieces come from `tools/art/reedholm.py`. Its walkways and quays use the boards of `dock` and `dock_h`, its keep the stone of the town's walls, and its rooms the furniture rules of "Rooms in depth".

- **Walkways on piles.** Straight runs are `dock` and `dock_h`. Where a walkway turns, it meets a square landing with its corners cut: `boardwalk_ne`, `boardwalk_nw`, `boardwalk_se`, `boardwalk_sw` (named for the two sides it opens on), and the branches `boardwalk_t_n`, `boardwalk_t_s`, `boardwalk_t_e`, `boardwalk_t_w` (named for the side the branch leaves on: `boardwalk_t_n` is open east, west and north, closed to the south). Every second tile of a straight run, and at every turn, show the piles: `boardwalk_h_post` and `boardwalk_v_post`. `boardwalk_jog_s` and `boardwalk_jog_e` bow the boards a little to break a long run. A side jetty ends in `jetty_end_s` or `jetty_end_e`, with a mooring post. Keep straight runs to two to four tiles between turns. All of these are floors over water (`ground = "water"`).
- **Stilt houses.** `stilt_house_tall` (48x112) and `stilt_house_low` (48x96) cover 3 cells across and 2 rows back; `stilt_house_long` (80x104) covers 5 across and 2 back. Each stands on its door cell in the middle of the front row, with `block` on the rest of its foot. The stairs come down to the cell under the door, where `stilt_landing_s` (or `_w`, `_e`, for the side the walkway arrives from) joins the walkway. Their night frame is `n0`, the windows lit with `glow`; `keep_gate` has one too.
- **The keep.** `keep_tower` and `keep_tower_b` (48 wide) stand in the water. `keep_gate` (48x96) stands on its walkable passage cell with `block` on the other cells of its 3x2 foot. The curtain wall is `keep_wall_h`, alternated with `keep_wall_h_b` (a buttress), and `keep_wall_v` for a wall running north to south.
- **The lake.** `lily_a`, `lily_b`, `lily_flower` and the reeds `reeds_dense_a`, `reeds_dense_b` are objects on the water. `notch_post_1` to `_3` are water level posts. `lake_sluice_closed` and `lake_sluice_open` (f0-f2, the water falling) are used like `mill_sluice_closed` and `mill_sluice_open`. The old quay is `dock_old_moss`, `dock_old_moss_end` (floors) and `dock_old_sunk_start`, `dock_old_sunk` and `dock_old_sunk_end` (objects): the wooden pier under the lake while it is high, read from above by its planks across, close together with a crack of water between. `_start` leaves the sand with a pile at each side; `dock_old_sunk` has three variants that differ only in their planks (one missing, shifted or askew), while the two faint beams run at the same place through every cell; `_end` is faintest, its last planks broken off short. A step darker than the lake and fading away from the shore, never light like a stepping stone, with `pier_plaque` and `pier_plaque_tip`; `ford_stone` and `ford_stone_b` are floors to step across. `lake_shrine` (48x60, a low open shrine on an islet, a reed roof on four thin pillars over a bowl of water) stands on the top of its steps, its door cell, with `block` on the rest of its 3x2 foot; its islet's rocks come down to the bottom row across all three cells.
- **The shore.** `boat_beached_l` and `boat_beached_r` (32x16, the bow to the named side), `net_rack` and `drying_rack` (16x32), `fish_basket`, and the stall `fish_stall_l` with `fish_stall_r`. Ground: `lakebed` (64x64, the bed where the water has drawn back) and `cobble_flooded` (64x64, f0-f2, the low square under a hand of water).
- **The hall.** The dais is a floor one row deep: `dais_l`, `dais_c`, `dais_r`. A cell holds one tile, so the `throne` (16x38) brings its own piece of dais: put it between `dais_l` and `dais_r`, in place of `dais_c`. The council table is `council_table_l`, `council_table_c`, `council_table_r`, with `chair_side_r` and `chair_side_l` at its ends. `banner_lake` and `banner_lake_b` are overlays on the back wall, like `wall_painting`. The fishmonger's counter is `fish_counter_l` with `fish_counter_r` (`counter = true`).
- **The drowned shrine.** `shrine_floor_water` (64x64, f0-f2) is a walkable floor under still water, `shrine_wall_waterline` a wall face like `dwall_wet_face` with the water at half its height, and `shrine_altar` (32x24) a low worn slab with a hollow of dark water in its top.
- **The square.** `lake_king_statue` (32x48, tall, one cell) is the lake king standing with a spear on a moulded plinth, the gold notch of the Stillness on its front, pale stone with moss and a shadow on the ground. It is not a pair like `statue_l` and `statue_r`.
- **Fishing from the docks.** `lakefolk_fisher_rod` (in `npcs.sprite`, from `tools/art/fisher.py`) is `lakefolk_fisher` with a rod, 52x26 so the rod reaches one cell to the side: the figure stands on her own cell as any person does. Face her west or east, toward the water: `left_idle` and `right_idle` fish, the float on the water one cell over, and the second beat tugs the tip and dips the float. Her other frames carry the rod; at night she sleeps like the others.

### The hall under the grotto (`lair.sprite`)

From `tools/art/lair.py`: the room of the battle scene `bs_archive_warden`, seen from above, on the floor and the walls of `dungeon.sprite`. One green only, `T`, for everything that shines there.

- **The far wall** is two rows: `lair_wall_top` over `lair_wall`. On its lower row stand `lair_column` (16x34), `lair_niche_a` and `lair_niche_b` (48x32) and `lair_wheel` (48x40), these three on the middle of three cells with `block` on the other two.
- **The way out.** `lair_door` (48x20) is the grotto's stone door from inside, in the near wall: the slab on the west, the gap on the east, as it stands from the grotto. `block` at the sides; its own cell walks.
- **The circle.** `lair_circle` (80x80, f0-f3, `glow`) is one ground texture, five cells by five. Ground is laid from the map's corner, so it is turned to start at column 5 and row 3: on another map, or elsewhere on this one, change `CX0` and `CY0`. `lair_circle_out` is the same cut with its light out.
- **On the floor:** `lair_mound` (48x40) and `lair_table` (48x22), three cells wide with `block` at the sides; `lair_basin` (48x24), a dry stone basin, the same foot, and `lair_bucket` (16x16), the well's bucket standing beside it; `lair_books_a` to `lair_books_c` (16x16), `lair_books_b` with a damp book on top; `lair_candles` (16x16, f0-f2, `glow`); `lair_column_broken` (16x28).

### Reedholm's keep, inside (`keep.sprite`)

The keep is one map of many rooms, built from `tools/art/keep.py`: grey stone below and dark timber above, rushes on the floor, real fire. Every wall is one cell thick and takes the `wall` autotile.

- **The walls.**
  - Where floor lies south of a wall, it shows its face: `wall_keep`, `wall_keep_b` and `wall_keep_c`, the plate on top, two dark planks, a sill beam and two courses of stone. The three cut their planks and stones in different places: mix them along a wall so no run repeats.
  - A wall running north to south shows only its top, a strip down the middle of the cell with the floor on either side: `wall_keep_v`. Below a door it starts with `wall_keep_v_top`; where floor lies south of it, it ends with `wall_keep_v_end`, the face of its end.
  - Where they meet: `wall_keep_tee` is a face with a north-south wall going on south from it; `wall_keep_tee_w` and `wall_keep_tee_e` are a north-south wall with a face joining it from the west or the east.
  - Round the outside: `wall_keep_side_l` and `wall_keep_side_r`, the dark outside beyond, and `wall_keep_side_l_tee`, `wall_keep_side_r_tee` where a face leaves them; the low south wall `wall_keep_bottom`, its corners `wall_keep_corner_l` and `wall_keep_corner_r`, and `wall_keep_bottom_tee` where a north-south wall meets it.
- **Openings.** These are walls you can walk through (`walk = true`), so the floor shows in their openings: `keep_door` (open, in a face), `keep_door_side` (open, in a north-south wall, the leaf swung into the east room), `keep_door_in` (the way out, in the south wall), the arch `keep_arch_l`, `keep_arch_c`, `keep_arch_r` and the great door `keep_gate_l`, `keep_gate_c`, `keep_gate_r`, both leaves open.
- **On a face**, as overlays: the windows `keep_window` and `keep_window_b` (two narrow lights), `keep_banner`, the fires `keep_hearth` (f0-f2) and `keep_oven` (f0 f1), `keep_pots`, the key board `keep_keys` and `keep_arms` (two swords crossed behind a round shield). The outer walls' windows are `keep_window_side_l` and `keep_window_side_r`, overlays that hold their whole piece of wall. All the windows go dark from dusk to dawn (`n0`).
- **The throne.** `keep_throne` (16x24) stands on `keep_dais_throne`, its `ground`, between `keep_dais_l` and `keep_dais_r`; `keep_dais_c` lengthens the dais. The dais is a ground, so the throne can stand on it, and its middle holds the chair's shadow, soft, painted on the boards: the throne casts no `wall_shadow`. (The old `throne` brings its own piece of dais in its sprite, so its `wall_shadow` falls as a rectangle.)
- **The long table** runs north to south, three cells wide: `keep_bench_w_*`, `keep_table_*` and `keep_bench_e_*`, each a `_head`, then `_mid` pieces, then a `_foot`. Mix `keep_table_mid`, `_mid_b` (bowls) and `_mid_c` (a loaf and a cup); no joint shows between the pieces.
- **The rush mat** is a ground three cells wide, laid north to south: `keep_mat_nw`, `keep_mat_n`, `keep_mat_ne` at its north end, `keep_mat_w`, `keep_mat_c`, `keep_mat_e` along it, `keep_mat_sw`, `keep_mat_s`, `keep_mat_se` at its south end.
- **Fire and light.** `keep_brazier` (16x24, `glow`) burns low by day (`d0 d1`) and high at night (`n0`-`n2`).
- **Pillars.** `keep_pillar` and `keep_pillar_b` (16x32) hold up the hall's beams: a shaft of the walls' dark timber on a foot of their grey stone, an oak cap on two curled brackets where a beam would rest. Each stands on its cell and rises one cell above. Mix the two, which differ in grain and knot. Their soft shadow is the usual one at the foot, with no `wall_shadow`.
- **Colour.** Rugs are floors, so the floor shows past their fringe; they have no outline and get no shadow. The long red rug `keep_runner_*` runs from the great door to the dais, three cells across: `keep_runner_nw`, `_n`, `_ne` at its north end, `keep_runner_w`, `_c`, `_e` repeated along it, `keep_runner_sw`, `_s`, `_se` at its south end. Small rugs: `keep_rug_hearth_l`/`_r` (ochre, for a hearth), `keep_rug_teal_nw`, `_ne`, `_sw`, `_se` (two by two, for the family's room), `keep_rug_study_l`/`_r` (dark red, for the study). On a face, as overlays, between the windows and never over them: the standards `keep_standard_a` (red and ochre) and `keep_standard_b` (teal and red), the hanging `keep_tapestry_l`, `_c`, `_r` (the lake and a boat, three cells), `keep_shields`, `keep_antlers`, and the map `keep_lakemap_l`/`_r` for the study. Objects: `keep_plant_a` (a bay tree in a stone urn) and `keep_plant_b` (a shrub in flower in a teal pot), both 16x24; `keep_table_mid_d` is a middle piece of the long table with a jug of flowers.
- **The rooms.** The kitchen's `keep_worktable_l` with `keep_worktable_r`; the guards' `keep_cot_head` over `keep_cot` (two cells, a dark oak frame, a red wool blanket); the castellan's `keep_strongbox`; the family's `keep_bed_head` over `keep_bed` (two cells, its headboard against the wall, pelts over its foot) and `keep_washstand`; Helka's `keep_loom_l` with `keep_loom_r` (32x32, a lake banner half woven) and `keep_basket`; the guards' rack `keep_rack_l` with `keep_rack_r` (32x24, a sword, an axe, a spear and a shield). Every bed stands with its head against a back wall and a free cell beside its head. Against the west wall, seen from above with no outline on the wall side: the bench `keep_bench_side_n` over `keep_bench_side_s` and the dresser `keep_dresser_side_n` over `keep_dresser_side_s`.

### Characters (`assets/sprites/characters/`)

Every person is drawn at one scale, the world's: a chibi 16 pixels wide and 18 tall with its outline, the head half the figure, the feet on the tile. Doors are a little taller than a person (a 12x20 leaf in a 16x24 sprite). Sprites are 20x22: the body sits in the middle 16 columns and the lower rows, and the spare columns and the rows above the head hold weapons and hats. Eyes are dots two pixels tall with no white; the upper pixel is `F` (`eye`), the same ink as `m` on a key of its own, so a skin choice can light it: the deep skin turns it to `W` and the eyes still read on dark skin. The outline is `m`, the indigo of the island's outlines, never `K`. Heads come from `tools/art/heads.py`: one face per view with a hair style drawn over it (spiky, crop, buzz, combed, bob, tied, topknot, bald, curly, braid, tail, pigtails, a bandana, a kerchief and several hoods). Profiles have no nose. Only a child is smaller (two pixels less body). All of them are generated by `tools/art/people.py`, which also gives each one the same frames: `down`, `up` and `left` `_0` `_1` `_3`, `right` mirrored, and `{dir}_idle_0` `_1` (the head and shoulders drop a pixel). Companions and villagers also get `sleep`, shown when their schedule has them asleep at their spot (`pose = "sleep"`): the head from the front view with the eyes shut, on the pillow of a `bed_head` (or `keep_bed_head`, `keep_cot_head`) cell, the sheet turned down over the chin as the bed's own, and a small z above the headboard. A sleeper stands on the head cell of a bed.

`hero.sprite`: `hero`, the hero of a class without its own sprite. The player can recolour the hero, so: hair uses only `u U n`, the player's colour only `b B c`, skin `k s S`; nothing else on the hero uses those keys (wood, boots and packs are `r` and `y`). The default look (the first option of each part in `data/appearance.toml`) turns `b B c` into the island's sea blue.

`classes.sprite`: the hero by class, with the same recolour rules: `hero_warrior` (plate and a greatsword on the back), `hero_mage` (hood, robe, a staff with a rune crystal), `hero_priest` (white robe, circlet, mace), `hero_thief` (grey cowl, a mask in the player's colour), `hero_merchant` (a tall pack), `hero_martial_artist` (headband with tails, bare arms, wrapped fists), `hero_ranger` (green hood, bow and quiver), `hero_paladin` (plate, a shield with a gold diamond). A class points at its sprite with `sprite = "..."` in `data/classes.toml`; without one the hero wears `hero`. `--check` warns when a class sprite has none of the colours an appearance choice replaces.

`party.sprite`: `oswin` (warrior, bald with a beard, steel cuirass, a red militia sash), `ilka` (thief, young and short, green hood, two fair braids, pouches), `maelis` (priest, cream and gold robe, an auburn braid, a small hand lantern), `corvin` (mage, violet robe, round spectacles, grey hair tied back), `mira` (thief, black hair in a high tail, a sleeveless leather jerkin over bare arms, an ember scarf, a knife sheathed at the hip).

`npcs.sprite`: `elder` (bald, white beard, brown robe, cane), `villager_m` with `_b` (curly), `_c` (bald, beard) and `_d` (spiky), `villager_f` (bun, dress and apron) with `_b` (long), `_c` (braid) and `_d` (bob), `child` with `_b` (pigtails) and `_c` (curly), `guard` (bronze helmet, spear, Thornwick green), `merchant` (red cap, moustache, a tall pack), `innkeeper` (bun, apron), `farmer` (straw hat, overalls), `bard` (feathered cap, lute), `nell` (the old ferrywoman of chapter 2: grey bun, teal shawl, a long barge pole), `tallyman` (the keeper of the weir: oak cap, moss-green oilskin, a belt of notched tally sticks); the boy's family on Saltmere, drawn as in the story frames: `gran` (long grey hair loose on her shoulders, a purple shawl over a dark dress), `mother` (auburn hair tied in a bun on top, a sea-green dress), `father` (dark curly hair, a beard, a dark brown jacket), each with a `fallen` frame for the morning after; and two people of Thornwick, `wynne` (the night watch: a dark blue hood and cloak, a lantern on a pole) and `brannock` (the smith: black hair and beard, bare arms, a leather apron, a hammer). These have their own colours and need no `recolor`. Six more people of Thornwick, also in colours of their own: `bucklara` (the armour seller: olive skin, black hair cut at the jaw, steel collar and shoulder plates, a tape measure round her neck), `dozzo` (the gate guard: a steel cap pushed back on sandy curls, a green and cream tabard, a spear with a red pennant), `scribbolo` (the archivist: bald with white tufts, gold spectacles, a quill behind his ear, a red book), `choppina` (the woodcutter: olive skin, a moss wool cap, a dark braid, a checked red shirt, an axe), `haybetta` (the farmer: a linen headcloth, a sea-green dress and sacking apron, a scythe) and `waddlo` (the carter at the Drownway: a felt hat with a daisy, a white moustache, a plum coat, a striped scarf). In bed they put hats and tools away (`bed` in `people.py`), and `skin` there gives a darker skin on every frame. Some villagers are recoloured per person in `data/npcs/` (`recolor`), so these keys stay as they are: hair `u U n` and skin `k s S` on every villager and child; `villager_m` shirt `M N q` and trousers `z X`; `villager_f` dress `p P v`; `guard` tunic `g G h`; `merchant` coat `B c C`.

Townsfolk of Thornwick in `npcs.sprite`, each with colours of their own: `nilo` (a child: black hair on end, an ember neckerchief, a big shell in his hand) and `ommelda` (his mother: black hair going grey in a bun, a blue dress, an apron, a wooden bowl), who share the black hair and the ember neckerchief (`o` and `O`, as on `mira`); `aldren` (the bailiff: grey hair combed back, a short beard, a long green coat, a gold chain of office); `grumbolt` (an old fisherman: a blue knitted cap, a great white beard, a mustard oilskin); `twinda` (long fair hair, a pale blue dress with little stars) and `twondo` (sandy hair, braces, a neckerchief of the same starred cloth); `burpina` (the innkeeper: red curls under a cream band, broad, a green dress, a foaming mug); `skrimpa` (the shopkeeper: brown hair up in a knot with a pencil through it, a plum dress, a shop apron with pockets, the ledger under her arm, keys at her belt; her recolor `k U`, `s n`, `S s` gives the darker skin).

### Monsters (`assets/sprites/monsters/`)

32x32 unless noted. Original designs, readable silhouettes, each with personality:

- `bramblehog`: a boar whose back is a mass of thorny bramble.
- `mire_wisp`: a drifting marsh light, a lantern-like flame with a sad little face and trailing wisps.
- `gloomcap`: a squat walking mushroom with drooping cap and spore puffs.
- `copperbeak`: a fierce bird with a metallic copper beak and ragged wings.
- `rust_sentinel`: a small suit of ancient armour animated by a teal rune in its chest, rust streaks.
- `inkling`: a shadow creature made of spilled ink with too many eyes, from the ruins' library.
- `gnawer`: a cellar rat the size of a dog, notched ears, yellow teeth.
- `thornwolf`: a lean wolf with bark-like fur and thorn spikes along the spine.
- `mudscrap`: a small scavenger goblin in a pot helmet, carrying a sack of stolen trinkets.
- The three story bosses are 128x128 and fight in two phases. They are sculpted in `tools/art/bossart.py` on the shading helpers of `tools/art/sculpt.py` (lit shapes with a rim, a specular spot and grain, so muscle, stone and bark read as such) and written by `tools/art/bosses.py` into `bosses.sprite`. Each is laid out on a 96 grid and drawn at 128, so it keeps its proportions at either size.
  - Phase one, `<id>`: `idle_0 idle_1` (a breath), `act_0 act_1` (wind-up and strike), `hit` (the recoil) and `act`, a copy of `act_1` for the battle screen, which asks for a single `act`.
  - Phase two, `<id>_p2`: the same `idle`, `act_0 act_1` and `hit`, plus `final_0 final_1` (under a third of life) and `transform_0` to `transform_5`, the change from one phase to the other. Each boss changes in its own way, with one bright frame in the middle: Skarrow's gem cracks and he swells, Orrimund's stones fly apart around a column of light, Vaedris's stump splits and she steps out of it.
  - No frame has a lit pixel in its top two rows, so nothing touches the banner over the stage.
- `mudscrap_king` (Skarrow): the goblins' king, a bucket for a crown, a pitchfork and a red cape, a stolen gem on his chest. In his second phase he drops the fork and the cape, the gem burns in his chest and his fists are stone.
- `archive_warden` (Orrimund): the region boss. A construct of rough stones and bronze bands with a teal rune eye. In his second phase the stones float apart around a column of light, the eye at the top.
- `rootmother` (Vaedris): a secret boss, an ancient hollow stump spirit with moss hair, glowing eyes and branch arms. In her second phase a pale figure with antlers and an amber heart stands out of the broken stump.
- Ulfrath, the weirmaw and Howlgrima stay 96x96 with the frames of phase one and `final_0 final_1`, drawn by `tools/art/bosses.py` into `bosses.sprite` and `river.sprite`.
- `greymane` (Ulfrath): the old pack leader of the downs, a grey wolf about to spring, a crest of bark-hard spines, a pale ruff, scars.
- `howlgrima`: an enormous she-wolf in tears, the thornwolf grown large: wide ears, pale thorns on the crown and shoulders, moss on the flanks. Her two pups use `thornwolf`.
- `weirmaw`: a giant stone-scaled eel bursting out of the weir's broken sluice.
- Each boss fights in its own arena, the battle scene `bs_<id>` in `scenes.sprite` (see below).

The open world's monsters, in `openworld.sprite`, are drawn by `tools/art/monsters.py`, with flat shading in bands:

- `crag_ram`: a ram of the high downs with heavy curled horns and a fleece like a cloud.
- `burrowtusk`: a badger-faced boar half out of its burrow, shovel tusks, earth flying in `act`.
- `stiltwader`: a marsh heron under a mantle of blue wings; an S-neck rises out of it and uncoils to strike.
- `mossback`: a great tortoise whose shell is a mossy hillock, a wide grey head with a dark hooked beak.
- `barkstag`: a stag of bark and root whose antlers are living branches.
- `stone_scribe`: the scribe statue (the tile `scribe_statue`) come alive: the same hood and book, the hood empty and dark with teal eyes, rune light in the cracks; in `act` it slams the book open.

The common foes of the shell grotto, in `foes.sprite`, are drawn by `tools/art/foes.py`, 32x32 with `idle_0 idle_1 act`:

- `nessalt`: a little heap of salt in the shape of a person, with no face.
- `shellvoid`: a shell that walks on the points of its own lip, empty inside.

### Effects, UI, logo (`assets/sprites/fx/`, `assets/sprites/ui/`)

- `fx.sprite`, 24x24, frames `f0 f1 f2`: `fx_slash`, `fx_fire`, `fx_water`, `fx_wind`, `fx_earth`, `fx_light`, `fx_dark`, `fx_heal`, `fx_buff`, `fx_debuff`.
- `fx.sprite` also holds `fx_leaf` (4x4, frames `f0`..`f3`, from `tools/art/objects.py`): a leaf blown off a tree, turning over as it goes (face up and lit, turning, edge on, the darker underside), a shade lighter than the crowns (`0` and `9`, the underside `8`) with its lit edge in `L` so it shows against the grass and the trees, inked on its lower right only. The engine draws it as a particle.
- `icons.sprite`, 8x8: `icon_coin`, `icon_heart`, `icon_page`, `icon_rune`, `icon_chest`, `icon_poison`, `icon_sleep`, `icon_silence`, `icon_stun`, `icon_burn`.
- `emotes.sprite`, 8x8 like the icons (from `tools/art/emotes.py`): speech bubbles over a head, an ink border, light inside and a short tail at the bottom middle. `emote_bang`, a red "!" for someone who has noticed the player.
- `items.sprite`: one sprite `items`, 16x16, with a frame per item id in `data/items` (a sword for `short_sword`, a flask for `fire_flask`) and a frame per kind for an item without its own: `type_weapon`, `type_body`, `type_head`, `type_shield`, `type_accessory`, `type_consumable`, `type_key`, `type_collectible`. Outline `m` like the interface icons. `tools/art/items.py` draws them; a new item needs a frame there.
- `banners.sprite` (from `tools/art/banners.py`): the place banner that drops in at the top of the screen when you enter a place. One sprite `banners`, 32x56 frames `<kind>_l`, `<kind>_m` and `<kind>_r` for `village` (a painted board with a gilt line, on chains), `dungeon` (a carved stone slab with a sunken panel and a rune in each end), `castle` (a cloth banner on a pole, gold trim, a dagged hem) and `wild` (two rough planks lashed with rope). The engine draws `_l`, then `_m` as many times as the name needs, then `_r`; `_m` repeats without a seam. The board is rows 16 to 55, room for an emblem and a line of text; the chains, cords or pole hang above it.
- `emblems.sprite` (from `tools/art/banners.py`): one sprite `emblems`, 32x32, a frame per place id, shown on the place banner: `thornwick` (a candle with a hawthorn sprig for a wick), `sunken_archive` (an open book half under water), `warren` (a crooked tin crown on a heap of mud, a broken spoon stuck in it), `hollow_wood` (a hollow log cradled by its roots), `saltmere` (a cube of salt over a wave, a gull) and `reedholm` (a round keep on its islet in the lake, a pennant on top, cattails on either side and a lily in flower).
- `logo.sprite`: `logo`, about 160x48: the wordmark "CODE2QUEST" with "THE ETERNAL CODEX" underneath and a small emblem (an open book with a glowing rune). Plus `logo_small`, about 80x24, for narrow screens.
- `bs_howlgrima` in `scenes.sprite` is one more boss arena: the old mill on its low rise by the river, by day. The other battle scenes are described below.
- `favicon.sprite`: `favicon` (32x32) and `favicon_small` (16x16), the teal 2 of the logo on a plum tile, for the web version. Opaque, no `.`. Render them with `c2q-art sprite favicon --scale 1 --out docs/images/favicon-32.png` and `c2q-art sprite favicon_small --scale 1 --out docs/images/favicon-16.png`.
- The battle scenes in `scenes.sprite` (`tools/art/scenes.py`) are whole pictures, 384x216, one per place and one per boss: `bs_vale`, `bs_night`, `bs_hills`, `bs_hills_night`, `bs_pasture`, `bs_pasture_night`, `bs_marsh`, `bs_marsh_night`, `bs_forest`, `bs_ruins`, `bs_warren`, `bs_grotto` (the shell grotto: walls set with shells, a green pool that lights the rock) and the arenas `bs_mudscrap_king`, `bs_archive_warden`, `bs_rootmother`, `bs_greymane`, `bs_weirmaw`. They are drawn like the vale field study: a sky, a far horizon, an open ground in the middle for the fight and a few things in the foreground. A battle plays over its scene, full screen; a boss always over its arena. In the arenas of the three story bosses the open ground and its shadow sit 18 pixels lower (`BOSS_DROP` in `scenes.py`), under the feet of a 128 boss. `backdrops.sprite` holds only `title_scene`, 160x64: night sky, a lone traveller on a cliff looking at a far island where a rune light rises.

## Maps in layers

Maps are drawn in four layers: ground, floors, structures, then objects and characters. The engine reads `layer` and the other fields below from `data/tiles.toml`; the art only has to follow the names, sizes, frames and anchors here.

### Legend keys

A legend key is one character, and so is every cell of a grid, the map's own and its patch sets'. Use only characters that look the same in any editor and font and cannot be taken for another key:

- **ASCII:** any printable character, and the space.
- **Greek letters that look like no Latin one:** `Γ Δ Θ Λ Ξ Π Σ Φ Ψ Ω β γ δ ζ η θ λ μ ξ π σ φ ψ ω`.
- **Latin-1 symbols:** `§ ¶ ¤ ± ÷ ° ¬ ¢ £ ¥ « »`.

Never use the Greek letters that pass for Latin ones (`ο α ε ι κ ν ρ τ υ χ`), nor `µ` (reads as `μ`), `×` (reads as `x`) or `¦` (reads as `|`), nor accented letters or Cyrillic: in a grid they read as another key, and a wrong tile hides in plain sight. `tests/map_legend.rs` checks every key and every grid character and names the file, line and column of a bad one.

### Landscape

A few rules keep the islands believable from above:

- **An edge takes the material of its ground.** Earth scarps in a meadow, rock only on a headland or over the sea, never stone on sand. A rock on the beach is `beach_rock`; a rock in the water is `sea_rock`. Where a cliff stands in the sea, the row under its face is surf.
- **A wood is a roof of leaves.** Paint the inside of a wood with `canopy`, which cannot be walked through, and stand single trees and pines along its edge so the trunks show where the wood begins. Mix the tree sprites; the `tree` and `pine` tiles already pick one per cell.
- **Low bushes where a tree would hide something.** A tree on the edge of a wood reaches three rows up and a column to each side. Where that would cover a lamp, a person's place, a sign or a chest, the cell takes low bushes (`bush_a` ... `bush_f`) instead: two per cell, one behind the other, offset like the trees so they overlap their neighbours and never form a row. No bush rises above the top of its own cell, and the one behind is never `bush_d`, the only one taller than 12 px. Two neighbours never show the same bush. Keep grass under them, not the dark floor of the wood, or the gaps between two rows of bushes read as a dark stripe. No berries or flowers on them: a bush must not look like something to pick up.
- **Still water is a pond.** Lilies and reeds grow on `pond` (and on swamp), never on the sea. A pond sits in a clearing, with grass around it.
- **Sand meets grass through dunes.** A band of `dune_grass` with a few tufts of `marram` between the beach and the meadow, `sea_pinks` on the grass near the shore.
- **Shore clutter is single and low.** One log of driftwood, one nest, a kite; no heaps or piles, which read as mounds from above.
- **Levels follow the rules.** Build raised ground from heights with `levels.py` and keep each level at least two rows deep.

To see a whole map as the game draws it, blending and all, use `c2q-art map ID`. A scene file is quicker for trying pieces side by side, but it lays tiles edge to edge without the blending between kinds of ground.

### Ground

Ground tiles are textures. Where two kinds of ground meet, the engine draws an organic, slightly irregular border on its own (no hand-made edge tiles needed), so:

- A ground sprite is 16, 32, 48 or 64 pixels a side and **must tile with itself and with all its own variants** in every direction. A 64x64 texture is sampled by world pixel, so no 16x16 grid shows. Nothing may touch an edge unless it continues on the opposite edge.
- Variants are frames `v0 v1 v2 v3` (as many as listed). The engine picks one per tile, so large areas never repeat. Variants share the same base colours and density; they differ in small details.
- No outlines, no shading that implies a tile border, no light/dark gradient across the tile.
- Water and swamp are animated: frames `f0 f1 f2`, each seamless. Keep motion small (a few highlight clusters drifting by 1 to 2 pixels). The engine adds foam where water meets land.

| Sprite | Frames | Notes |
|---|---|---|
| `grass` | one 128x128 texture | short meadow grass, mostly `G h`, few `H` highlights, rare `g` |
| `canopy` | one 128x128 texture | a wood seen from above: crowns of leaves in four greens, dark gaps between them; not walkable, and its edge over the grass is drawn in a dark line |
| `dune_grass` | one 64x64 texture | sand held by thin grass, between the beach and the meadow |
| `sand_damp` | one 64x64 texture | sand drying after the sea has left it, between dry `sand` and the wet `lakebed`, over both with no rim |
| `grass_tall` | v0 v1 | taller blades, darker and denser than grass: monsters lurk here |
| `forest_floor` | one 64x64 texture | under the trees: moss and loam, fallen leaves, twigs; darker and browner than grass, so the wood's edge reads where it meets the meadow |
| `reed_bed` | v0 v1 | the `reeds` tile: marsh grass on the greens of `grass_tall`, clumps of thin reeds with a shadow at the foot, some with a brown cattail |
| `path` | v0 v1 v2 | packed earth, `U n` with `u` specks |
| `sand` | v0 v1 v2 | pale sand, `n L` with `Y` grains |
| `cobble` | one 64x64 texture | light, warm village cobbles of irregular size, joints only a step darker than the stones, a few light grey stones; calm enough that people read on it |
| `field` | v0 | crop rows (barley), rows run horizontally and line up across tiles |
| `floor_wood` | v0 v1 | planks running horizontally, joints staggered |
| `floor_stone` | v0 v1 | large flagstones |
| `floor_tile` | one 32x32 texture | the Warmwell's floor: large pale slabs, one to a tile, in two soft shades; a small green diamond where four slabs meet, once in every two by two tiles |
| `floor_earth` | one 16x16 texture | the forge's beaten earth: small darker hollows, pale grit, a rare flake of iron |
| `dfloor` | v0 v1 v2 | dungeon floor (keep the current look, add variants) |
| `water` | f0 f1 f2 | the sea: calm blue with sparse deeper patches in a light dither, so a wide stretch shows no repeat; no lilies |
| `pond` | f0 f1 f2 | still water, lighter and greener than the sea, with a muddy bank; lilies and reeds as decals |
| `swamp` | f0 f1 f2 | murky green-brown water |

**Decals** (`decals.sprite`, transparent, at most 8x8): small details the engine scatters on ground, never across a border. `tuft_a tuft_b tuft_c`, `flowers_white flowers_yellow flowers_violet flowers_red`, `clover`, `pebbles_a pebbles_b`, `crack_a crack_b`, `moss`, `leaf`, `mushroom`, `shell`, `puddle`, `lily`, `reeds`. One frame `base` each.

### Floors

Floors lie flat on the ground and are walked on: `bridge_h`, `bridge_v`, `dock` and `plank_float` (16x16, walkable wood over water, opaque where the planks are). The engine draws them after the ground and before structures, objects and characters, so a character on a bridge is always on top of it. They get no shadow. A floor tile must have `walk = true`; its `ground` (usually water) is drawn underneath. A bridge ends on the bank, not at the water's edge: put `bridge_v_n` and `bridge_v_s` on the path tiles at either end of a `bridge_v`. Their planks reach onto the land and two posts mark where the bank begins, so no water shows between the bridge and the path.

### Objects

Objects stand on the ground and are drawn with transparency (`.` around them). The engine puts the right ground underneath (whatever surrounds the tile), a soft shadow at the base, and sorts objects and characters by their feet so a character can walk behind a tree.

- **Anchor:** the sprite's bottom row sits on the bottom row of its tile, centred horizontally. Objects can be wider or taller than 16 pixels and overlap the tiles around them (a tree's crown hangs over the tile above).
- **Feet on whole cells:** what rises above the tile may overhang, but the base, the two lowest drawn rows, stays on the object's own cells. It may reach at most 2 pixels onto a cell beside it, unless that cell is `block`, the rest of the object's foot. An object wider than one cell takes `block` on the cells its base covers, or is drawn in pieces of one cell each. `art.py check` fails on a base that spills (`tools/art/feet.py`); the Vale is not checked yet.
- The shadow is drawn by the engine: do not paint a shadow on the ground around an object.
- Outline objects like characters (rule 2).
- **Trees in the wind.** Every tree (`tree_a` to `tree_e`, `tree_apple`, `pine_a` to `pine_c`, `tree_hollow` and `tree_hollow_empty`, and the palms `palm_a` to `palm_d`) has, after `base`, two frames that lean: `w1` the upper crown a pixel to the right and its very top two, `w2` a pixel to the left (`common.sway`). Only the crown above a set row moves; the trunk, the foot and the lower crown stay as in `base`, so the shadow does not move. Every tree is generated and outlined afresh on each frame, with no hole and no loose pixel. The rows that move are set on the old 32x40 grid and scaled with the tree; the palms move their whole crown and the top of the trunk. A tree sprite never has variant frames (`v0`, `v1`...): its `[anim]` table would silence them; a wood that is not one tree repeated takes other sprites through its tile's `alt`.

| Sprite | Size | Notes |
|---|---|---|
| `tree_a`, `tree_b`, `tree_apple` | 52x64, 56x64, 52x64 | broadleaf trees, about 60 px tall (three heads above the hero), round full crowns on a trunk 6 px wide that parts into roots; `tree_b` has its lobes heaped to one side; `tree_apple` is the orchard tree, hung with red apples |
| `tree_c`, `tree_d`, `tree_e` | 56x64, 38x64, 58x64 | broadleaf trees for woods, 62, 62 and 52 px tall: `tree_c` a dark wide oak, `tree_d` tall and narrow, `tree_e` low and broad |
| `pine_a`, `pine_b`, `pine_c` | 40x64, 32x64, 40x64 | firs, 62 px tall, their tiers hanging lower toward the bough tips: `pine_a` four broad tiers, `pine_b` six slender ones, `pine_c` five |

The broadleaf trees and the firs come from `tree()` and `pine()` in `tools/art/objects.py`: crowns laid out as circles (or tiers) on the old 32x40 grid and drawn again at `TREE_S` (1.6), every pixel shaded and dithered at its own size; nothing is scaled up. `leafy()` draws such a tree at rest, so another generator can give it a different trunk (`tree_hollow`). The canvas is trimmed alike on both sides, so the trunk stays in the middle, and nothing may touch its sides or its top.
| `marram`, `sea_pinks`, `beach_rock`, `driftwood`, `nest_eggs`, `nest_gull`, `kite`, `glint`, `glint_faint` | 16x16 | the shore (see `coast.sprite`) |
| `sea_rock`, `sea_rock_b`, `surf_a` ... `surf_d` | 16x16 | objects on water: their tiles name `ground = "water"` |
| `wreck_mast` | 80x64 | an old ship in the sand, its mast snapped and a gull's nest on the stump; 5x2 cells, stood on the middle of its front row, `block` on the rest |
| `wreck_over` | 80x48 | a ship bottom up, its bow to the west; 4x2 cells, stood on the third of its front row, `block` on the rest |
| `grotto_mouth` | 48x40 | a hump of sea rock with a way in at its foot; 3 cells wide, walked into on the middle one, `block` on the two beside it |
| `bush` | 16x16 | |
| `bush_a` ... `bush_f` | 20x16 | low bushes for the edge of a wood, 18 px wide and 10 to 14 px tall, anchored bottom-centre: round, low and wide, two lobes, two tall dark leaves (`bush_d`), bumpy, a tuft |
| `rock` | 16x16 | |
| `stump` | 16x16 | |
| `mountain` | 32x32 | overworld peak |
| `hill` | 32x24 | |
| `cliff` | 16x16 | rock face (a wall of rock) |
| `ow_village`, `ow_ruins`, `ow_cave`, `ow_shrine`, `ow_signpost`, `ow_tower`, `ow_harbor`, `ow_weir`, `ow_mill` | up to 32x32 | overworld landmarks |
| `ow_village_big` | 48x48 | Thornwick on the Vale, over 3x3 cells: the anchor (middle of the front row) is the way in, the rest `block` |
| `barrel`, `crate`, `pot` | 16x16 | |
| `crates` | 16x24 | stacked crates |
| `well` | 24x28 | stone well with a little roof and a bucket |
| `lamp` | 16x32 | street lamp, frames `f0 f1` (flame flickers) |
| `statue_l`, `statue_r` | 16x48 each | the scribe on Thornwick's square: a hooded stone figure holding an open book on a stepped plinth, 32x48 drawn as two halves, one per tile, so it blocks two tiles and sits centred between them |
| `fountain` | 32x32 | frames `f0 f1` |
| `flowerbed`, `hedge` | 16x16 | |
| `bench` | 16x16 | |
| `signpost` | 16x20 | |
| interior: `counter`, `shelf`, `table`, `chair`, `bed`, `altar`, `pew`, `rug` | 16x16 | |
| interior: `bookshelf` | 16x24 | |
| interior: `hearth` | 16x24 | frames `f0 f1` |
| interior: `hearth_cold` | 16x24 | the same hearth with logs laid and never lit; one frame, no glow |
| interior: `counter_l`, `counter_r` | 16x16 | the ends of a counter run, with a stone top; tiles marked `counter = true`, like `counter` and `lectern`, so the player talks across them |
| interior: `shelf_bottles`, `shelf_tools`, `table_set`, `desk`, `anvil`, `lectern`, `towel_rack` | 16x16 | |
| interior: `cupboard`, `plant` | 16x24 | |
| interior: `stairs_wood_up`, `stairs_wood_down` | 16x32 and 16x16 | walkable; a warp on the tile leads to the other floor. Going up, a flight climbs into the wall row above to warm light at the top, with a rail on its right; going down, four light steps narrow and darken into the well between two rails. Not `stairs_up` and `stairs_down`, which are the dungeon's |
| interior: `bed_asleep` | 16x16 | someone asleep under the blanket, frames `f0 f1` (`[anim.bed_asleep]`, a slow breath) |
| interior: `bath_tl`, `bath_t`, `bath_tr` over `bath_bl`, `bath_b`, `bath_br` | 16x24 and 16x16 | a 3x2 stone basin of warm water, frames `f0 f1 f2`; steam rises from the top row and the rune of new growth is cut into `bath_b` |
| interior: `carpet_nw` ... `carpet_se` | 16x16 | a carpet laid as a 3x3 block like a roof: corners, edges and `carpet_c` repeated in the middle; walkable, drawn as ground |
| interior: `niche_lantern` | 16x16 | a wall overlay: a lantern in a niche, with a glow at night |
| interior: `dresser`, `sideboard` and their `_open` frames | 16x24 | furniture that opens, for loot: the open frame shows what is inside |
| interior: `blanket_chest`, `blanket_chest_open` | 16x16 | a painted chest; open, the lid up over a folded blanket |
| interior: `bar_taps` | 16x16 | a counter piece with two brass taps; `counter = true` |
| interior: `keg_rack`, `wash_basin`, `cubbies`, `weapon_rack`, `grindstone`, `lute_stand` | 16x24 | |
| interior: `stool`, `bath_bench`, `quench_tub` | 16x16 | |
| interior: `forge_hearth` | 16x48 | frames `f0 f1 f2` (`[anim.forge_hearth]`), glows; the hood rises through the two rows of the back wall above it to the ceiling, so put it against the back wall |
| interior: `bellows` | 24x16 | wider than a tile: leave a free tile on either side |

**Village pieces** (`village.sprite`, from `tools/art/village.py`):

- `tree_dark` and `tree_gold` are the round summer trees in a deep and in a yellowing green, the same four shapes. Plant them among `tree` so a clump is of mixed colours. They keep off the canopy keys, which turn rose at night, so the three stay apart at every hour.
- `garden_soil` is dug earth in low ridges, ground like `field`. `garden_cabbages`, `garden_turnips` and `garden_onions` grow on it and are walkable; `garden_canes`, beans on crossed canes, is not, and cells side by side join into one row. The plants bring the soil with them.
- `bush_low` plants by hand the low bushes of the edge of a wood; `stump` is a cut tree stump.

### Structures

Buildings are made of pieces the engine joins by looking at the neighbours (autotiling).

- **Roofs** `roof_red`, `roof_blue`: 16x16 frames `tl t tr l c r bl b br`. In a map a roof is a block of tiles; the top row uses `tl t tr`, the inner rows `l c r`, the bottom row (the eave that hangs over the wall) `bl b br`. Seen from the front and above: a pitched roof with volume. The ridge is along the top edge, slopes darken toward the eave, shingle rows are visible, the side edges show the roof's thickness, the eave casts a dark band at its very bottom. `t`, `c` and `b` must repeat horizontally without seams; `l` and `c` vertically too.
  Roofs are walkable; only walls, doors and windows block, and the roof hides whoever is behind the house.
- **Chimney** `chimney`: 16x24, drawn by the engine on some top-row roof tiles, its bottom 8 rows over the roof. `chimney_stone`, `chimney_brick` (with a clay pot) and `chimney_pipe` are the same size. A roof tile names its chimney with `chimney = "..."` in `data/tiles.toml`; every roof says `chimney` for now, until the map drawer reads the field.
- **Walls** `wall_wood`, `wall_stone`: 16x16 frames `l c r`. The front face of a house under the eave: a darker band at the top (eave shadow), a foundation course of stones at the bottom, timber framing on wood walls. `c` repeats horizontally.
- **Wall overlays** `door`, `window`, `sign_inn`, `sign_weapons`, `sign_armor`, `sign_items`: 16x16 (the door 16x24), transparent where the wall shows through. The engine draws the wall piece first, then the overlay, standing on the bottom of the tile, so the door rises 8 pixels into the wall row above. A door has a frame and a stone step; `door_shut` uses the same sprite but is not an entrance; a window has a frame, shutters and warm light; a sign hangs from a bracket.
- **Fences** `fence`: 16x16 frames `post n e s w`. `post` is the post in the middle; `n e s w` are the rails from the middle to each edge. The engine draws the post plus a rail toward every neighbouring fence tile. `sheep_pen` (woven hurdles between stakes), `dock_rail` and `dock_rope` follow the same frames.
- **Interior walls** `wall_timber_in` (plaster between dark timbers over an oak wainscot, for the tavern), `wall_ashlar` (pale dressed stone with a band of green tiles, for the Warmwell), `wall_rough` (rough stones, sootier toward the ceiling, for the forge): frames `l c r` like `wall_wood`. Their windows are overlays like `window`: `window_timber_in` (an oak casement of four lit panes over a sill) and `window_ashlar` (a narrow opening, round at the top, with a pale stone border and green tiles at its keystone and sill). The forge has no window.
- **Walls of a room** (`tools/art/walls.py`): `wall_wood`, `wall_stone` and `wall_ashlar` have twenty-eight more frames for the inside of a house. The back wall and the walls across a room show their face, `l c r`. The others are seen from above: a thin strip of one colour, lit on its west edge, between clean ink lines, and the dark outside beyond.
  - `side_l`, `side_r`: the outer walls. `side_l_tee`, `side_r_tee`: the same where a face leaves them.
  - `bottom`: the low south wall, its top and a narrow band of its outer face. `bottom_l` begins and `bottom_r` ends it beside a doorway, `corner_l` and `corner_r` join it to the sides, `bottom_tee` to a wall between two rooms.
  - `v`: a wall between two rooms, the floor on both sides (its edges are transparent). `v_top` is its free north end, `v_end` its south end with the face of the end; `tee`, `tee_l` and `tee_r` have a face joining it on both sides, on the left, on the right.
  - Where the back wall is two cells high it must read as one wall: the frames ending in `_up` (`l_up c_up r_up tee_up tee_l_up tee_r_up`) keep the cornice and have no footing, those in `_low` have the footing and no cornice.
  - A wall has all of them or none. A new material needs only its tones: see `WOOD` and `STONE` there.
- **Cottage pieces** `roof_thatch`, `roof_slate` (frames as the other roofs), `wall_plaster` (as the other walls), `window_flowers` (an overlay like `window`) and `door_round` (16x24, anchored like `door`).
- **Houses of other shapes** (`tools/art/houses.py`), all frames as the other roofs and walls:
  - `roof_red_gable`, `roof_blue_gable`, `roof_thatch_gable`, `roof_slate_gable`: a roof with its gable end to the front, the ridge down the middle. Set beside an ordinary roof it makes an L-shaped house. A gable is three tiles wide, `l c r`: its ridge is the middle tile, so a wider gable would repeat the peak and show a sawtooth.
  - `roof_shed` (shingle) and `roof_red_shed`: a single slope, for a lean-to against a bigger house.
  - `wall_timber`: a timber-framed upper floor. Put a row of it over a row of wall for two floors; `window_small` is its window, an overlay with shutters and no flower box.
  - `porch_l`, `porch_c`, `porch_r`: a porch on the ground row in front of a door, with a deck of boards. The short roof sits in the top half of the row above the door's wall row, under the eave and clear of the door. `porch_l` and `porch_r` are 32x48 objects: each holds a post and blocks the way, and reaches half a tile into the middle column to carry half the roof. `porch_c` is the middle of the deck, a 16x16 floor, so whoever walks to the door is drawn on top of it. Keep windows out of the porch's three columns.
- **Dry stone walls** `drystone` (tiles `drystone_h` and `drystone_v`): fence pieces, so they join each other and fences. Seen from the front, `e` and `w` are three courses of field stone, a cap with moss over two courses (rows 4 to 12), inked above and below; `n` and `s` are the top of the cap stones between two inked sides, for a wall that runs away from the viewer. Stones are laid by pixel inside the tile, so a run shows no seam. The post has no ink of its own: drawn on every piece, it would cut a run into blocks.
