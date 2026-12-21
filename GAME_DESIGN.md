# Game design

Code2Quest: The Eternal Codex is a turn-based fantasy RPG in the classic console tradition: a small party, a world map, towns with inns and shops, dungeons, menus and turn-based battles. It is played in the terminal with pixel art. On top of the classic loop, the people of the world remember what you do, talk about it and change how they treat you.

The full product spec is long and ambitious. This file says what the game is today, how it maps to the spec and what is still to come.

## The story so far

Saltmere is a grey island far out in the western sea, with one lighthouse and one family. The hero grows up there with Mum, Dad and Gran, twenty-five years after Grandpa, Jonas Merrow, was lost. One night a green light comes to the island, and in the morning the hero is the only one left. They take Grandpa's boat, the one they were never to touch, and row east until they reach Thornwick Vale, a farming valley that has never seen the sea.

Chapter 1 is about finding out what became of Grandpa and earning a place in the Vale:

- **Saltmere**, the prologue: the lighthouse, the night, Grandpa's boat.
- **Thornwick**, the village: Elder Hal, the inn (The Barley & Bell), Pell's Provisions and Brannock's Forge, the Chapel of the Lantern.
- **Thornwick Vale**, the overworld, with the Hollow Wood and Vaedris, Lantern of the Deep Roots.
- **Mudscrap Warren**, a goblin den ruled by Skarrow, King of Scrap, where Ilka is held.
- **The Sunken Archive**, three generated floors and a vault, guarded by Orrimund, Keeper of the First Leaf.

Quests: The Sunken Archive and The Lantern Stone (main story), Thorns in the Barley, The Tidewright's Pages, A Remedy for Rook, The Fallen Crate and Wolves at the Fold.

## Main menu

The main menu follows section 23 of the spec: New Game, Continue, Load Game, Settings, AI Configuration, Credits, Exit. **Continue** appears only when a save exists; it loads the most recent one and the cursor starts on it. On a first run there is nothing to continue, so the menu starts at New Game.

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

Bosses marked as adaptive (in Chapter 1, Orrimund) change their tactics. During a fight they count what the party keeps doing (one element, one healer, a lot of defending) and may adopt one counter at a time, with a duration and a cooldown. Every change is announced in the battle log so the player can read it and change plan.

## Rune magic

Magic is written, not learned from a list. There are twelve First Runes (IGNIS, AQUA, VENTUS, TERRA, VITA, MORT, LUX, UMBRA, FORTIS, MUTATIO, TEMPUS and ANIMA); the party finds them in the story and in the world. A spell is one rune or a pair of them: IGNIS alone is a spark, IGNIS with FORTIS is a stronger flame, VITA with AQUA mends over time. Which spells a character can cast depends on the runes the party knows and on the class.

## The living world

- **Time.** Days have dawn, day, dusk and night, a seven-day week and four seasons. Nights outdoors take cool night colours, lit by lamps and windows; in caves and ruins the party's lantern lights the way, and NPCs follow daily schedules.
- **Memory.** NPCs remember what the player did that concerns them, when and where. Important memories decide how they greet you and what they say about you.
- **Gossip.** Each day, news spreads from NPCs who know something to those they talk to, so a deed in one corner of the village reaches the inn a day later.
- **Trust and reputation.** Each NPC has a trust value; the party has a standing in each place. Dialogue can depend on both.
- **Companions.** Companions approve or disapprove of choices according to their personality and comment on them. They talk among themselves after a rest.
- **Chronicle.** Important deeds are written in the chronicle, which the player can read in the menu.
- **Factions.** Thornwick, the Chapel of the Lantern, the Collegium, Saltmere and the Mudscrap warband each have a leader, a goal, land, stores and strength. Every day they make and use stores, friends trade, and strength follows stores. Each one regards the party in its own way: finishing a quest for one of its people raises that standing, failing lowers it. Defeat a warband's leader and the warband breaks up for good. The World page in the menu shows how each faction is doing and what it thinks of you.
- **Regional events.** Each day at most one event may start, from `data/events.toml`: a raid on the barley stores, a wolf pack on the pasture, a blight, a trader's caravan, a vigil at the chapel. Events change faction stores, make battles more frequent on that land and move prices. Two people hear the news first; gossip does the rest, and people bring it up when you talk to them.
- **Economy.** Shops price goods by their keeper's faction: low stores make goods dear, full stores make them cheap, events push prices up or down, and good standing gets you a discount. Travelling traders keep list prices. The shop window says when prices are up or down.
- **Bounties.** Some events come with a bounty, offered by the person they affect while the event lasts: break up the raiders, scatter the pack, bring bitterroot for the blight. Finishing a bounty ends the event early and raises your standing. Bounties come back when their event does.
- **While you are away.** When you load a save, the valley moves on by one game day for every eight hours of real time, up to a limit you choose in Settings (off, 1, 3 or 7 days, default 3). Gossip spreads, factions trade and events come and go; your party does not change.

## The optional model

With a local model running (Ollama with `qwen2.5:3b` by default), NPCs get extra lines of small talk, short reactions when a quest touching them ends, a summary of what they think of the player in the People page, tales in the chronicle and banter between companions. The model only adds text. Without it, every one of those places shows written lines, and the game is complete. See `ARCHITECTURE.md` for how this is kept safe and non-blocking.

## Status against the spec roadmap

| Phase | Status |
|---|---|
| 0. Foundation | Done: renderer, input, content loading and checks, saves with migrations, deterministic random numbers, CI. |
| 1. Playable classic RPG | Done: creation, Chapter 1 maps, towns, shops, inns, chapels, battles, levels, gear, dungeons, save and load. |
| 2. World and NPCs | Done: personalities, schedules, memories, trust, gossip, reputation, companion approval, chronicle. |
| 3. Local model | Done: Ollama provider, orchestrator, five tasks, validation, cache, fallbacks, settings screen. |
| 4. Living world | Mostly done. See below. |
| 5. Advanced systems | Partly done. See below. |
| 6. Complete world | Not started: only Chapter 1 exists. |
| 7. Polish and release | Not started. |

### Phase 4, living world

Done: NPC schedules, persistent memories, information spreading through gossip, relationships that change with events, a daily faction simulation (stores, strength, trade, standing, a warband that breaks up when its leader falls), regional events with consequences, prices that follow them, world history in the chronicle, legends told by the model when it is available, and bounded offline progression.

To do: diplomacy between factions (alliances, wars, changes of leadership, factions splitting or taking land), caravans and trade routes between towns, and a world larger than one valley to simulate at regional and background level.

### Phase 5, advanced systems

Done: rune combinations, rune discovery through the story, procedural dungeon floors that persist (same seed, same floor, opened chests stay open), an adaptive boss (the system takes any boss marked `adaptive`), a bestiary that fills in as you fight, companion approval and banter.

Also done: bounties, quests that the world raises through its events and that can end them.

To do: quests generated from scratch out of the world state, sentient artifacts, deeper companion autonomy (companions acting on their own goals).

## Not in the game, on purpose

- No copied names, monsters, spells, music, maps or interface from any existing game. The genre should be recognizable; no single game should be.
- No online features and no telemetry.
- The model never changes game state, prices, rewards, quest outcomes or combat.
