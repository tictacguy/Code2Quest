# Chapter checklist

Every chapter is measured against the same list before it is called finished. The numbers are minimums. A chapter can go over them; it should not go under them without a written reason in this file.

An **area** is one named place on the way through a chapter: a town with its interiors, an overworld region with its small sites, or a dungeon with all its floors. Chapter 1 has five: Saltmere, Thornwick, Thornwick Vale, the Mudscrap Warren and the Sunken Archive. A prologue area like Saltmere only has to meet A3, with one piece of lore.

## Per area

| # | Item | Town | Overworld | Dungeon | Counts as |
|---|---|---|---|---|---|
| A1 | Secrets | 2 | 3 | 3 | a hidden chest, a passage behind a wall, a cracked wall, a path that opens with a rune or a companion. Not a chest in plain sight. |
| A2 | Rare finds | 1 | 1 | 2 | an item no shop sells, found in the area (chest, secret, rare drop, reward). |
| A3 | Lore to find | 2 | 2 | 2 | a sign, inscription, book or carving that tells something about the world or adds a Codex entry, and that the main path does not force on you. All areas, prologue included: 1. |
| A4 | People who change | 75% | - | - | share of the area's NPCs with at least one line that depends on story progress, a quest, an event or what they remember. |
| A5 | People with a day | 50% | - | - | share of the area's NPCs with a schedule or lines that change with the time of day. |
| A6 | Its own mechanic | 1 | 1 | 1 | something that plays differently here: night only, darkness, generated floors, tides, a puzzle, a gate that needs a rune. |
| A7 | Map events | - | 1 | - | a regional event that changes something you can see on the map (someone appears, a path is blocked), not only prices and lines. |

## Per chapter

| # | Item | Minimum | Counts as |
|---|---|---|---|
| C1 | Side quests | 6 | quests outside the main story. Bounties count once, however often they repeat. |
| C2 | Side quests with a choice | 2 | the player picks between outcomes that differ in reward, standing, trust or what people say later. "Yes" and "not now" is not a choice. |
| C3 | Optional boss | 1 | a boss the story does not require. |
| C4 | Rare enemy | 1 | an enemy with a low encounter weight or a narrow window (night, event, one spot), with a drop you cannot get elsewhere. |
| C5 | Activities | 2 | something to do that is not fighting or fetching: a riddle, a game, a race, fishing, a performance. |
| C6 | Collectible set with tiers | 1 | a set of things to find with rewards at three or more thresholds, not only at the end. |
| C7 | Codex entries | 10 | of which at least 4 come only from exploring or optional content. |
| C8 | Map events | 3 | regional events across the chapter that pass A7. |
| C9 | Companion moments | 1 per companion | a scene, quest or choice where a companion's likes, dislikes or past matter. |
| C10 | Reward balance | checked | see below. |

## Reward balance

A chapter passes C10 when:

- `tests/content.rs` holds a fair-fight test for every boss, at the level the party is expected to have when it meets it;
- every chest, hidden or not, can be reached from the start of the game (checked by a test);
- no single find before the chapter's last boss is worth more than the gold from that boss, unless it is a quest reward;
- gear found in an area is no more than one tier above what the nearest shop sells;
- every Codex entry, rune and item the chapter refers to exists (checked by `--check` and `tests/content.rs`).

## Chapter 1 today

Measured on main at 20b9eb2, 2026-12-18.

| # | Item | Saltmere | Thornwick | Vale | Warren | Archive |
|---|---|---|---|---|---|---|
| A1 | Secrets | 0 | 2 (Hal's bookshelf, Kit's hedge gap) | 2 (moss stone, the tonic in the rocks) | 1 (the crawlway) | 3 (cracked wall on each generated floor) |
| A2 | Rare finds | 0 | 2 (Tidewright's compass, Bitterroot Charm: quest rewards) | 1 (Rootheart) | 2 (Stingblade, Kettle Lid) | 1 (Ember Brand; the Kindling Feather is sold by Quill) |
| A3 | Lore to find | 0 | 1 (the statue) | 2 (watchtower sign, wayside shrine) | 1 (TERRA carving, on the main path) | 0 (floor texts only) |
| A4 | People who change | 2/3 | 11/16 (69%) | - | - | - |
| A5 | People with a day | 0/3 | 9/16 (56%) | - | - | - |
| A6 | Own mechanic | yes (prologue) | yes (schedules, shops) | yes (night boss, moss stone) | yes (darkness, the latch) | yes (generated floors, adaptive boss) |
| A7 | Map events | - | - | 0 | - | - |

| # | Item | Chapter 1 | Short by |
|---|---|---|---|
| C1 | Side quests | 5 + 3 bounties = 6 | 0 |
| C2 | With a choice | 0 | 2 |
| C3 | Optional boss | 1 (Vaedris) | 0 |
| C4 | Rare enemy | 0 | 1 |
| C5 | Activities | 0 | 2 |
| C6 | Tiered collectibles | 0 (the six pages pay only at the end) | 1 |
| C7 | Codex entries | 12, of which 1 only from optional content (Vaedris) | 3 from exploring |
| C8 | Map events | 0 | 3 |
| C9 | Companion moments | Oswin, Ilka, Maelis, Corvin: 1 each | 0 |
| C10 | Reward balance | boss fight tests 3 of 3 (Skarrow at level 5-6, Orrimund at 9, Vaedris at 12); chest reachability and value checks no | tests to add |

Gaps by area: Saltmere needs a secret and a piece of lore. Thornwick needs one more piece of lore and one more NPC who reacts to progress (12 of 16 makes 75%). The Vale needs one more secret and a visible map event. The Warren needs two secrets and a piece of lore off the main path. The Archive needs lore to find and one more rare find. The Vale and Thornwick count the Hollow Wood and the interiors as part of them.

## Map layout

Every area, and every new place in it, is laid out by the same rules before it goes in. How the pieces are drawn and set (ground, objects, scarps, roofs) is in the [art guide](ART_GUIDE.md#maps-in-layers); this is about where things go.

- **Height only where it means something.** A town or an island is mostly one level. A rise needs a reason: a headland under a lighthouse, a hill with a view, the bank of a river. Each change of level has steps or a ramp where people would really climb it, and nowhere else.
- **An edge is made of what the ground is made of.** Earth and grass in a meadow, rock on a headland or a sea cliff. Sand never gets a stone edge: a beach climbs gently into the grass, with tufts and the odd boulder.
- **Natural shapes.** Coasts, woods and clearings are irregular, with coves, points and bites taken out. Nothing round, nothing mirrored, no places set out one on each side.
- **Buildings to scale.** A door is a door for someone the hero's size, and a lighthouse or a tavern is big next to them. Every public building looks like what it is, not like a house with a sign on it.
- **Woods, not empty fields.** Open grass is a clearing inside something. Use thick wood with paths through it, clearings and a pond or a stream. Trees stand close along the paths so they frame the way.
- **Paths that lead somewhere.** Real paths join the places people use, and hedges or fences mark them where the ground would. Steps sit where a path changes level.
- **Every object has a reason.** Flowers grow along paths, by doors, round a garden or a grave. Crates sit by a shed, rocks lie on a shore or a slope. Nothing is scattered just to fill space, and no shapeless brown heaps.
- **What does not fit goes.** If a piece looks out of place next to its neighbours, take it out rather than explain it.

A map is shown whole before it is merged, next to the title screen, with a list of its places and where they are.

## Biomes and seasons

Every region keeps its own climate all year. The calendar (Thaw, Bloom, Harvest, Frost) is only a calendar: it never changes how a map looks. A new map takes the climate of the region it belongs to, and a new region picks one from the list below.

### Maps today

| Map | Biome | Season and look |
|---|---|---|
| saltmere | Fishing island | Summer: pale sand, turquoise sea, low dawn light |
| thornwick | Country village | Late spring: tall barley turning gold, hedges in flower |
| inn, shop, chapel, hal_house | Village interiors | Neutral, warm lamp and hearth light |
| vale | Hills and farmland | Late spring on the fields and pasture; the woods and marsh towards the Hollow may lean towards autumn |
| rootmother_hollow | Old wood and marsh | Autumn all year: rust leaves, moss, low mist |
| warren | Goblin burrow | Neutral and earthy, moss |
| archive_gate | Ruin in the open, north of the river | Early autumn: grey stone, red ivy |
| archive_1, archive_2, archive_3, archive_vault | Ruins and crypts | Cold, moss, still water, teal and gold rune light |
| narrows | Gorge in the eastern mountains | Winter on the heights: snow on the peaks, late autumn on the valley floor, falls that never freeze |
| tallyweir_1, tallyweir_2, tallyweir_3 | Scribes' dam | Wet stone, cold, green light |
| hermit_cave | Cave behind the falls | Neutral, old smoke, cold |

The story runs from the summer sea in the west to the spring farmland, north and east to the autumn wood and the ruins, and into the first winter in the Narrows. Chapter 2 comes down to the summer sea again, in the east.

### Biomes for later chapters

| Biome | Chapter | Look |
|---|---|---|
| Salt coast and Gullmouth | 2 | Summer sea, white salt pans, wooden piers, a teal fog bank offshore |
| The Brinecut | 2 | Salt caves: white and pink crystal, dripping water, damp cold |
| The Ninefathom Light | 2 | Half-drowned lighthouse, barnacles and weed; a lantern room where the light and the dust hang still |
| Northern highlands | 3 | Deep winter: snow-heavy pines, a frozen lake, the third archive under the ice |
| The turning wood | 3 | A wood tied to MUTATIO where the season changes from one stretch to the next |
| The hot south (optional) | later | Red canyons, volcanic ground and hot springs, tied to IGNIS |
