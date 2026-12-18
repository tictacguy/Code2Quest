# Game design

Code2Quest: The Eternal Codex is a turn-based fantasy RPG in the classic console tradition: a small party, a world map, towns with inns and shops, dungeons, menus and turn-based battles. It is played in the terminal with pixel art. On top of the classic loop, the people of the world remember what you do, talk about it and change how they treat you.

The full product spec is long and ambitious. This file says what the game is today, how it maps to the spec and what is still to come.

## The story so far

At dawn a column of teal light rises from the sea off Saltmere, a fishing island far to the west, and the sky fills with runes. The hero is standing on the dock. The light takes them and they wake in a barley field in Thornwick Vale, a farming valley that has never seen the sea.

Chapter 1 is about finding out what happened and earning a place in the Vale:

- **Saltmere**, the prologue: the dock, the surge.
- **Thornwick**, the village: Elder Hal, the inn (The Barley & Bell), Pell's Provisions and Brannock's Forge, the Chapel of the Lantern.
- **Thornwick Vale**, the overworld, with the Hollow Wood and its Rootmother.
- **Mudscrap Warren**, a goblin den ruled by Pot-King Grubb, where Ilka is held.
- **The Sunken Archive**, three generated floors and a vault, guarded by the Archive Warden.

Quests: The Sunken Archive and The Lantern Stone (main story), Thorns in the Barley, The Tidewright's Pages, A Remedy for Rook, The Fallen Crate and Wolves at the Fold.

## The hero and the party

The player picks a name, a look, a background (Dockhand, Netmender, Lamplighter, Beachcomber, Storyteller) and a class. Four companions can join: Oswin (warrior), Ilka (thief), Maelis (priest) and Corvin (mage). Each has a short biography, a personality, likes and dislikes.

### Classes

The eight classes of the spec (section 4.2), all defined in `data/classes.toml` with attributes, growth, gear, skills and magic access:

| Spec (4.2) | In game | Role |
|---|---|---|
| Warrior | Warrior | Front line |
| Mage | Mage | Rune weaver |
| Priest | Priest | Healer |
| Thief | Thief | Quick hands |
| Merchant | **Peddler** | Fortune's friend |
| Martial Artist | **Brawler** | Bare-handed striker |
| Ranger | Ranger | Archer and scout |
| Paladin | Paladin | Shield of the faithful |

Merchant and Martial Artist were renamed so the cast reads as its own and not as a copy of any existing game. Their ids in the data and in saves are still `merchant` and `martial_artist`.

## Battles

Turn-based, front view. The player picks a command for each member (attack, skill, rune magic, item, defend, flee), then the round plays out in order of speed with a little randomness. Enemies have elements, resistances and simple tactics weighed by their temperament: healers patch up the most hurt ally, supporters strengthen the group, a lone and badly hurt opportunist runs. Enemies that run take their loot with them.

Bosses adapt. During a fight they count what the party keeps doing (one element, one healer, a lot of defending) and may adopt one counter at a time, with a duration and a cooldown. Every change is announced in the battle log so the player can read it and change plan.

## Rune magic

Magic is written, not learned from a list. There are twelve First Runes (IGNIS, AQUA, VENTUS, TERRA, VITA, MORT, LUX, UMBRA, FORTIS, MUTATIO, TEMPUS and ANIMA); the party finds them in the story and in the world. A spell is one rune or a pair of them: IGNIS alone is a spark, IGNIS with FORTIS is a stronger flame, VITA with AQUA mends over time. Which spells a character can cast depends on the runes the party knows and on the class.

## The living world

- **Time.** Days have dawn, day, dusk and night, a seven-day week and four seasons. Nights are dark, lit by lamps, windows and the party's lantern, and NPCs follow daily schedules.
- **Memory.** NPCs remember what the player did that concerns them, when and where. Important memories decide how they greet you and what they say about you.
- **Gossip.** Each day, news spreads from NPCs who know something to those they talk to, so a deed in one corner of the village reaches the inn a day later.
- **Trust and reputation.** Each NPC has a trust value; the party has a standing in each place. Dialogue can depend on both.
- **Companions.** Companions approve or disapprove of choices according to their personality and comment on them. They talk among themselves after a rest.
- **Chronicle.** Important deeds are written in the chronicle, which the player can read in the menu.

## The optional model

With a local model running (Ollama with `qwen2.5:3b` by default), NPCs get extra lines of small talk, short reactions when a quest touching them ends, a summary of what they think of the player in the People page, tales in the chronicle and banter between companions. The model only adds text. Without it, every one of those places shows written lines, and the game is complete. See `ARCHITECTURE.md` for how this is kept safe and non-blocking.

## Status against the spec roadmap

| Phase | Status |
|---|---|
| 0. Foundation | Done: renderer, input, content loading and checks, saves with migrations, deterministic random numbers, CI. |
| 1. Playable classic RPG | Done: creation, Chapter 1 maps, towns, shops, inns, chapels, battles, levels, gear, dungeons, save and load. |
| 2. World and NPCs | Done: personalities, schedules, memories, trust, gossip, reputation, companion approval, chronicle. |
| 3. Local model | Done: Ollama provider, orchestrator, five tasks, validation, cache, fallbacks, settings screen. |
| 4. Living world | Partly done. See below. |
| 5. Advanced systems | Partly done. See below. |
| 6. Complete world | Not started: only Chapter 1 exists. |
| 7. Polish and release | Not started. |

### Phase 4, living world

Done: NPC schedules, persistent memories, information spreading through gossip, relationships that change with events, world history in the chronicle, legends told by the model when it is available.

To do: faction simulation, regional events, offline simulation (the world moving on while the game is closed).

### Phase 5, advanced systems

Done: rune combinations, rune discovery through the story, procedural dungeon floors that persist (same seed, same floor, opened chests stay open), adaptive bosses, a bestiary that fills in as you fight, companion approval and banter.

To do: dynamic quests generated from the world state, sentient artifacts, deeper companion autonomy (companions acting on their own goals).

## Not in the game, on purpose

- No copied names, monsters, spells, music, maps or interface from any existing game. The genre should be recognizable; no single game should be.
- No online features and no telemetry.
- The model never changes game state, prices, rewards, quest outcomes or combat.
