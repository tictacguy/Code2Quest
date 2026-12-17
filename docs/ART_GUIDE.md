# Art guide

All art in Code2Quest is made for this project and stored as text in `assets/sprites/*.sprite`. This guide is the contract between the artists and the engine: the names, sizes and frames below are what the game looks up.

## The look we want

16-bit era fantasy JRPG pixel art. Imagine a well-made SNES-era RPG, not a phone game: warm, readable, a bit storybook. The world is original. **Do not copy or trace anything from existing games.** No blob-shaped smiling slime, no recognisable characters, monsters, logos, interface frames or tiles from Dragon Quest, Final Fantasy, Chrono Trigger, Zelda, Pokémon or any other game. People should recognise the genre, never a specific game.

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
```

PNGs go to `target/art/`. Look at them, fix, repeat. `cargo test` checks that every file parses and that the sprites below exist with the right sizes and frames.

## What the game needs

Characters walk with `down_0 down_1 up_0 up_1 left_0 left_1 right_0 right_1` (right frames can mirror left ones). Animated tiles use `f0 f1`; static tiles have one frame named `base`. Monsters use `idle_0 idle_1` (a subtle breathing or hovering motion) and optionally `act` (attacking pose).

### Tiles, 16x16 (`assets/sprites/tiles/`)

`terrain.sprite`: `grass`, `grass_flowers`, `grass_tall` (where monsters lurk), `path`, `sand`, `water` (f0 f1), `bridge_h`, `bridge_v`, `tree` (one tree on grass), `forest` (dense canopy, tiles seamlessly), `pine`, `mountain`, `hill`, `rock`, `bush`, `cliff`, `field` (crops), `swamp`.

`overworld.sprite`: map icons on a grass background, as on a classic world map: `ow_village`, `ow_ruins`, `ow_cave`, `ow_shrine`, `ow_signpost`, `ow_tower`, `ow_harbor`.

`dungeon.sprite`: `dfloor`, `dfloor_moss`, `dfloor_cracked`, `dwall` (top of a wall seen from above), `dwall_face` (front face of a wall), `dwall_cracked` (a face with a hairline crack: the secret wall, almost identical to `dwall_face`), `pillar`, `rune_pillar` (f0 f1, teal glow pulsing), `torch` (f0 f1, a torch on a wall face), `stairs_down`, `stairs_up`, `rubble`, `bones`, `sealed_door`, `sealed_door_open`, `pedestal` (stone altar holding a glowing page), `rune_plate` (f0 f1, a floor glyph).

`town.sprite`: `cobble`, `floor_wood`, `floor_stone`, `rug`, `wall_stone`, `wall_wood`, `roof_red`, `roof_blue`, `roof_red_edge`, `roof_blue_edge` (bottom row of a roof with eaves), `door`, `window`, `counter`, `shelf`, `bookshelf`, `bed`, `table`, `chair`, `barrel`, `crate`, `pot`, `well`, `fence_h`, `fence_v`, `hedge`, `flowerbed`, `lamp` (f0 f1), `hearth` (f0 f1), `fountain` (f0 f1), `statue` (a hooded stone figure holding a book), `altar`, `pew`, `sign_inn`, `sign_weapons`, `sign_armor`, `sign_items`, `chest_closed`, `chest_open`, `dock`.

### Characters, 16x16 (`assets/sprites/characters/`)

`hero.sprite`: `hero`. The player can recolour the hero, so: hair uses only `u U n`, tunic uses only `b B c`, belt and boots use only `y` and `1 2`, skin `k s S`, outline `K`, nothing else on the hero uses those ramps.

`party.sprite`: `oswin` (warrior, fifties, broad, grey beard, dented steel cuirass and a red militia sash), `ilka` (thief, young, short, green hood, lots of pouches), `maelis` (priest, tall, cream and gold robe, a small hand lantern), `corvin` (mage, lanky scholar, plum coat, round spectacles, a satchel of books).

`npcs.sprite`: `elder`, `villager_m`, `villager_f`, `child`, `guard` (spear, Thornwick colours: green and bronze), `merchant`, `innkeeper` (apron), `farmer` (straw hat), `bard` (lute).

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
- `rootmother` (48x48): a secret boss, an ancient hollow stump spirit with moss hair and glowing eyes.
- `archive_warden` (64x64): the region boss. A towering construct of stone tablets and bronze, a single teal rune eye, carved with glyphs; `idle_0 idle_1 act`.

### Effects, UI, logo (`assets/sprites/fx/`, `assets/sprites/ui/`)

- `fx.sprite`, 24x24, frames `f0 f1 f2`: `fx_slash`, `fx_fire`, `fx_water`, `fx_wind`, `fx_earth`, `fx_light`, `fx_dark`, `fx_heal`, `fx_buff`, `fx_debuff`.
- `icons.sprite`, 8x8: `icon_coin`, `icon_heart`, `icon_page`, `icon_rune`, `icon_chest`, `icon_poison`, `icon_sleep`, `icon_silence`, `icon_stun`, `icon_burn`.
- `logo.sprite`: `logo`, about 160x48: the wordmark "CODE2QUEST" with "THE ETERNAL CODEX" underneath and a small emblem (an open book with a glowing rune). Plus `logo_small`, about 80x24, for small terminals.
- `backdrops.sprite`: battle backdrops 64x40 that tile horizontally: `bd_vale` (meadow under a sky), `bd_forest`, `bd_ruins` (dim stone hall with rune light), `bd_night`. And `title_scene`, 160x64: night sky, a lone traveller on a cliff looking at a far island where a rune light rises.
