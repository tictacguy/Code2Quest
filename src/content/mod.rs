//! Game content: loading every TOML file under `data/` and checking it.
//!
//! Content problems are startup errors with the file and a clear message. Nothing is silently
//! ignored: a missing sprite, an unknown item in a shop, a dialogue that jumps to a node that
//! does not exist, an action with a typo.

pub mod anim;
pub mod defs;
pub mod formulas;
pub mod nomads;
pub mod overlay;
pub mod script;

use crate::assets::Assets;
use crate::lang::Lang;
use crate::render::Art;
pub use anim::Anim;
pub use defs::*;
pub use formulas::Formulas;
pub use nomads::NomadsDef;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneDef {
    pub id: String,
    /// The node it opens with; or, in place of it, `talk`.
    #[serde(default)]
    pub start: Option<String>,
    /// The node it opens with as for someone talked to: the first entry whose conditions
    /// hold. With none holding, the scene shows nothing.
    #[serde(default)]
    pub talk: Vec<TalkEntry>,
    /// Shown before the first node when a new game opens with this scene.
    #[serde(default)]
    pub prelude: Option<Prelude>,
    pub nodes: BTreeMap<String, Node>,
}

impl SceneDef {
    /// The node it opens with, `holds` telling whether a list of conditions holds now.
    pub fn opening(&self, holds: impl Fn(&[String]) -> bool) -> Option<&str> {
        match &self.start {
            Some(start) => Some(start),
            None => self
                .talk
                .iter()
                .find(|e| holds(&e.when))
                .map(|e| e.node.as_str()),
        }
    }
}

/// What a new game shows before its opening scene, so the player can settle in: the screen
/// black for `black_ms`, then `lines` near the top, coming up over `text_in_ms`, staying
/// `text_ms` and going over `text_out_ms`, black again for `after_ms`, and the scene's first
/// frame coming out of black over `rise_ms`. Its words start once the frame is all there.
/// Any key or a click goes straight to that point. Loading a game never shows it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prelude {
    pub lines: Vec<String>,
    pub black_ms: u32,
    pub text_in_ms: u32,
    pub text_ms: u32,
    pub text_out_ms: u32,
    pub after_ms: u32,
    pub rise_ms: u32,
}

impl Prelude {
    /// How long it lasts in all, in milliseconds.
    pub fn total_ms(&self) -> u32 {
        self.black_ms
            .saturating_add(self.text_in_ms)
            .saturating_add(self.text_ms)
            .saturating_add(self.text_out_ms)
            .saturating_add(self.after_ms)
            .saturating_add(self.rise_ms)
    }
}

/// The longest a node may hold its frame with no words.
pub const HOLD_MAX_MS: u32 = 10_000;

/// The longest a prelude may last: it is there to settle in, not to wait through.
pub const PRELUDE_MAX_MS: u32 = 20_000;

/// A map with its grid resolved to tile indices.
#[derive(Clone, Debug)]
pub struct MapData {
    pub def: MapFile,
    pub width: i32,
    pub height: i32,
    pub tiles: Vec<usize>,
    /// For each of `def.patch_sets`, in order: the cells it changes and the tile each takes.
    pub sets: Vec<SetCells>,
}

/// The cells a patch set changes, each with the tile it takes.
pub type SetCells = Vec<((i32, i32), usize)>;

impl MapData {
    pub fn tile_at(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            None
        } else {
            Some(self.tiles[(y * self.width + x) as usize])
        }
    }

    /// The zone at a tile: the last one listed that covers it.
    pub fn zone_at(&self, x: i32, y: i32) -> Option<&Zone> {
        self.def.zones.iter().rev().find(|z| z.contains(x, y))
    }
}

#[derive(Clone, Debug, Default)]
pub struct Content {
    pub classes: Vec<ClassDef>,
    pub skills: BTreeMap<String, SkillDef>,
    pub runes: Vec<RuneDef>,
    pub unstable: Vec<UnstableCombo>,
    pub items: BTreeMap<String, ItemDef>,
    pub enemies: BTreeMap<String, EnemyDef>,
    pub encounters: BTreeMap<String, EncounterTable>,
    pub tiles: Vec<TileDef>,
    /// How tile sprites move, by sprite name (`[anim.<sprite>]` in tiles.toml).
    pub anims: BTreeMap<String, Anim>,
    pub tile_index: BTreeMap<String, usize>,
    /// Each door tile and its shut copy (see `lay`), appended to `tiles` after the file's own.
    pub shut: BTreeMap<usize, usize>,
    pub maps: BTreeMap<String, MapData>,
    pub npcs: BTreeMap<String, NpcDef>,
    pub companions: BTreeMap<String, CompanionDef>,
    pub quests: BTreeMap<String, QuestDef>,
    pub shops: BTreeMap<String, ShopDef>,
    pub scenes: BTreeMap<String, SceneDef>,
    pub backgrounds: Vec<Background>,
    pub appearances: Vec<Appearance>,
    pub lore: BTreeMap<String, LoreEntry>,
    pub factions: BTreeMap<String, FactionDef>,
    /// Regional events, in the order they are tried each day.
    pub world_events: Vec<WorldEventDef>,
    pub formulas: Formulas,
    pub start: StartDef,
    /// `data/save_moves.toml`: which layout the maps are in, and where saves made on an
    /// older one go.
    pub layout: Layout,
    /// Chapters in order, numbered from 1.
    pub chapters: Vec<ChapterDef>,
    /// Problems that do not stop the game, printed by `--check`.
    pub warnings: Vec<String>,
    /// The language the text was loaded in.
    pub lang: Lang,
    /// Texts the player reads that are still in English in this language.
    pub untranslated: usize,
    /// Places with a banner, by id, from `data/places.toml`.
    pub places: BTreeMap<String, PlaceDef>,
    /// What the party reads on examining a kind of tile, by tile id, from
    /// `data/examine.toml`. A sign at the very spot comes first.
    pub examine: BTreeMap<String, Vec<String>>,
    /// The widest and the tallest object sprite in pixels, worked out on loading: how far
    /// an object can reach into view from a tile outside it.
    pub object_size: (usize, usize),
    /// The travelling merchants, from `data/nomads.toml`, if there is one.
    pub nomads: Option<NomadsDef>,
}

/// The maps' layout. When a map is redrawn so that old positions no longer mean the same
/// place, `layout` goes up and each [`Move`] says where a party saved on the old layout lands.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    #[serde(default = "first_layout")]
    pub layout: u32,
    #[serde(default, rename = "move")]
    pub moves: Vec<Move>,
    /// A story begun again for whoever is past its beginning.
    #[serde(default)]
    pub restart: Option<Restart>,
}

fn first_layout() -> u32 {
    1
}

impl Default for Layout {
    fn default() -> Self {
        Layout {
            layout: first_layout(),
            moves: Vec::new(),
            restart: None,
        }
    }
}

/// A party saved inside `from` (x0, y0, x1, y1, inclusive) on `map`, on a layout before
/// `layout`, moves to `to` on the same map.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Move {
    pub map: String,
    pub from: [i32; 4],
    pub to: (i32, i32),
    /// The layout this move leads to; the file's own when not set.
    #[serde(default)]
    pub layout: Option<u32>,
}

/// A party saved on a layout before `layout`, anywhere but on the maps of `stay`, goes to
/// `to`, on any map, and wakes at `inn` after a defeat. What it has and has done is kept.
/// On a map that no longer exists, where it stood cannot tell: only its `ashore` flag does.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Restart {
    /// The layout this leads to, as a [`Move`]'s: once a save is on it, it stays put.
    pub layout: u32,
    pub stay: Vec<String>,
    /// The flag of whoever has left the maps of `stay`.
    pub ashore: String,
    pub to: (String, i32, i32),
    pub inn: (String, i32, i32),
    /// The scene that tells the player, when the game opens. Empty: none.
    #[serde(default)]
    pub scene: String,
    /// The hour it is there, the day after the save's.
    #[serde(default)]
    pub hour: Option<u8>,
    /// Flags to set.
    #[serde(default)]
    pub set: Vec<String>,
}

impl Layout {
    /// The layout a move leads to.
    pub fn of(&self, m: &Move) -> u32 {
        m.layout.unwrap_or(self.layout)
    }

    /// Where a place on `map` goes when the maps pass from the layout before `to` to `to`, if
    /// it moves. The first move that holds it is the only one: nobody moves twice in a step.
    pub fn moved(&self, to: u32, map: &str, (x, y): (i32, i32)) -> Option<(i32, i32)> {
        self.moves.iter().find_map(|m| {
            let [x0, y0, x1, y1] = m.from;
            (self.of(m) == to && m.map == map && (x0..=x1).contains(&x) && (y0..=y1).contains(&y))
                .then_some(m.to)
        })
    }

    /// Where a place on `map`, right on layout `since`, is on the maps of today.
    pub fn today(&self, since: u32, map: &str, at: (i32, i32)) -> (i32, i32) {
        (since + 1..=self.layout).fold(at, |at, l| self.moved(l, map, at).unwrap_or(at))
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartDef {
    pub map: String,
    pub pos: (i32, i32),
    pub scene: String,
    pub gold: u32,
    pub items: Vec<String>,
    /// Game time at the start, in minutes since day 1 00:00.
    pub minute: u32,
    /// The clock runs on the map only while this condition holds ("!flag:clock_still");
    /// time stands still otherwise. Empty: it always runs. Write it as a flag that holds
    /// time back, set by the opening and cleared later, rather than one that starts it: a
    /// save from before the condition existed has none of the story's flags, and must not
    /// find its clock stopped.
    #[serde(default)]
    pub clock: String,
    /// The hero puts on their class's clothes once this condition holds
    /// ("!flag:plain_clothes"), and wears the plain hero sprite before. Empty: from the start.
    /// Negative for the same reason as `clock`: older saves keep their class's clothes.
    #[serde(default)]
    pub outfits: String,
    /// Monsters leave gold only while this condition holds ("item:coin_pouch"); without it
    /// a won battle brings no gold and says nothing about gold. Empty: always.
    #[serde(default)]
    pub spoils_gold: String,
    /// The scene shown once, just before the first battle (random or the story's), with the
    /// flag `first_battle_seen`. The battle comes after it, as it was decided. Empty: none.
    #[serde(default)]
    pub first_battle: String,
    /// The scene shown once, after the party wakes from its first defeat, with the flag
    /// `first_defeat_seen`. Empty: none.
    #[serde(default)]
    pub first_defeat: String,
}

/// `data/tiles.toml`: the tiles, then how their sprites move.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TilesFile {
    #[serde(default)]
    tile: Vec<TileDef>,
    #[serde(default)]
    anim: BTreeMap<String, anim::AnimDef>,
}

#[derive(Deserialize)]
struct ListFile<T> {
    #[serde(
        default = "Vec::new",
        alias = "class",
        alias = "skill",
        alias = "rune",
        alias = "item",
        alias = "enemy",
        alias = "table",
        alias = "tile",
        alias = "npc",
        alias = "companion",
        alias = "quest",
        alias = "shop",
        alias = "scene",
        alias = "background",
        alias = "appearance",
        alias = "entry",
        alias = "unstable",
        alias = "faction",
        alias = "event",
        alias = "chapter"
    )]
    entries: Vec<T>,
}

/// The English file at `path` with its translation laid over it, as text to read; `None` to
/// read the English as it is. Counts the texts left in English.
fn translate(
    path: &str,
    english: &str,
    over: Option<&str>,
    prefix: &str,
    untranslated: &mut usize,
    errors: &mut Vec<String>,
) -> Option<String> {
    // A file that does not parse is reported when it is read.
    let mut base: toml::Value = toml::from_str(english).ok()?;
    let total = overlay::count_texts(&base);
    let Some(over) = over else {
        *untranslated += total;
        return None;
    };
    let over_path = format!("{prefix}{}", path.trim_start_matches("data/"));
    let over: toml::Value = match toml::from_str(over) {
        Ok(v) => v,
        Err(e) => {
            errors.push(format!("{over_path}: {e}"));
            *untranslated += total;
            return None;
        }
    };
    let done = overlay::apply(&mut base, over, &over_path, errors);
    *untranslated += total.saturating_sub(done);
    match toml::to_string(&base) {
        Ok(text) => Some(text),
        Err(e) => {
            errors.push(format!("{over_path}: {e}"));
            None
        }
    }
}

fn parse_list<T: for<'de> Deserialize<'de>>(
    path: &str,
    text: &str,
    errors: &mut Vec<String>,
) -> Vec<T> {
    match toml::from_str::<ListFile<T>>(text) {
        Ok(f) => f.entries,
        Err(e) => {
            errors.push(format!("{path}: {e}"));
            Vec::new()
        }
    }
}

impl Content {
    /// The restart due to a party saved on `layout`, standing on `map` with these flags.
    pub fn restart_for(
        &self,
        layout: u32,
        map: &str,
        flags: &BTreeSet<String>,
    ) -> Option<&Restart> {
        self.layout.restart.as_ref().filter(|r| {
            layout < r.layout
                && if self.maps.contains_key(map) {
                    !r.stay.iter().any(|m| m == map)
                } else {
                    flags.contains(&r.ashore)
                }
        })
    }

    pub fn tile(&self, idx: usize) -> &TileDef {
        &self.tiles[idx]
    }

    /// A door: the cell a building or a tent is entered by, its anchor. An object, tall, that
    /// one walks onto, where no fight starts (a wood's trees are walked through, and fought
    /// in).
    pub fn is_door(&self, t: usize) -> bool {
        let d = self.tile(t);
        d.walk && d.tall && d.layer == Layer::Object && d.encounter <= 0.0
    }

    /// The tile laid at `at` on `map`. A door with no warp and no trigger on its cell leads
    /// nowhere: it is laid shut, the same tile and look but not walked on, and a sign on it is
    /// read from the cell in front. A warp or a trigger counts whatever its conditions, so a
    /// door that leads somewhere, or plays a scene when stepped on, stays open even while it
    /// is locked.
    pub fn lay(&self, map: &MapFile, at: (i32, i32), t: usize) -> usize {
        let used =
            map.warps.iter().any(|w| w.at == at) || map.triggers.iter().any(|g| g.at.contains(&at));
        match self.shut.get(&t) {
            Some(&shut) if !used => shut,
            _ => t,
        }
    }

    /// Whether the party can stand at (`x`, `y`) of a grid whose tiles `tile_at` gives. That is
    /// the tile's `walk`, except under a roof: only its top row (no roof above it) can be
    /// walked, as the way behind the house, and the rows below block, so a house is as deep
    /// as it looks. A door with no warp or trigger on its cell is laid shut (`lay`), so its `walk` is
    /// false. The one rule for the game and the reachability tests.
    pub fn walk_at(&self, tile_at: impl Fn(i32, i32) -> Option<usize>, x: i32, y: i32) -> bool {
        let Some(t) = tile_at(x, y) else {
            return false;
        };
        let roof = |t: usize| self.tile(t).autotile == Some(Autotile::Roof);
        self.tile(t).walk && !(roof(t) && tile_at(x, y - 1).is_some_and(roof))
    }

    /// Whether nothing stands between two cells next to each other: a tile with a side to
    /// enter by (`enter_from`) is joined to the cell on that side alone. Whether either can be
    /// stood on is `walk_at`'s to say.
    pub fn joined(
        &self,
        tile_at: impl Fn(i32, i32) -> Option<usize>,
        a: (i32, i32),
        b: (i32, i32),
    ) -> bool {
        let lets = |at: (i32, i32), other| {
            tile_at(at.0, at.1)
                .and_then(|t| self.tile(t).enter_from)
                .is_none_or(|side| side.of(at) == other)
        };
        lets(a, b) && lets(b, a)
    }

    /// The hero's recolour for a look: for each appearance part, in file order, the option
    /// `pick(part)` chooses among that part's options (0 is the default).
    pub fn look(&self, pick: impl Fn(&str) -> usize) -> Vec<(char, char)> {
        let mut parts: Vec<&str> = Vec::new();
        for a in &self.appearances {
            if !parts.contains(&a.part.as_str()) {
                parts.push(&a.part);
            }
        }
        parts
            .into_iter()
            .filter_map(|part| {
                self.appearances
                    .iter()
                    .filter(|a| a.part == part)
                    .nth(pick(part))
            })
            .flat_map(|a| a.recolor.iter().copied())
            .collect()
    }

    pub fn class(&self, id: &str) -> Option<&ClassDef> {
        self.classes.iter().find(|c| c.id == id)
    }

    pub fn rune(&self, id: &str) -> Option<&RuneDef> {
        self.runes.iter().find(|r| r.id == id)
    }

    pub fn item(&self, id: &str) -> &ItemDef {
        self.items
            .get(id)
            .unwrap_or_else(|| panic!("unknown item {id} (content was validated)"))
    }

    pub fn skill(&self, id: &str) -> &SkillDef {
        self.skills
            .get(id)
            .unwrap_or_else(|| panic!("unknown skill {id} (content was validated)"))
    }

    pub fn enemy(&self, id: &str) -> &EnemyDef {
        self.enemies
            .get(id)
            .unwrap_or_else(|| panic!("unknown enemy {id} (content was validated)"))
    }

    pub fn chapter(&self, number: u32) -> Option<&ChapterDef> {
        self.chapters.iter().find(|c| c.number == number)
    }

    /// The rare form of an enemy, if it has one.
    pub fn rare_form(&self, base: &str) -> Option<&EnemyDef> {
        self.enemies
            .values()
            .find(|e| e.rare_of.as_deref() == Some(base))
    }

    pub fn map(&self, id: &str) -> &MapData {
        self.maps
            .get(id)
            .unwrap_or_else(|| panic!("unknown map {id} (content was validated)"))
    }

    /// Load and validate all content, in English. `art` is used to check sprite references.
    pub fn load(assets: &Assets, art: &Art) -> Result<Content, Vec<String>> {
        Self::load_lang(assets, art, Lang::En)
    }

    /// Load and validate all content with its text in `lang`: each file under
    /// `data/lang/<code>/` is laid over its English file first (see [`overlay`]).
    pub fn load_lang(assets: &Assets, art: &Art, lang: Lang) -> Result<Content, Vec<String>> {
        let mut errors = Vec::new();
        let mut c = Content {
            lang,
            ..Content::default()
        };
        let prefix = format!("data/lang/{}/", lang.code());
        if lang != Lang::En {
            for (path, _) in assets.under(&prefix, ".toml") {
                let rel = &path[prefix.len()..];
                if rel != "ui.toml" && assets.get(&format!("data/{rel}")).is_none() {
                    errors.push(format!("{path}: there is no data/{rel} to translate"));
                }
            }
        }

        let mut raw_maps = Vec::new();
        let mut anims = BTreeMap::new();
        for (path, text) in assets.under("data/", ".toml") {
            if path.starts_with("data/lang/") {
                continue;
            }
            let name = path.trim_start_matches("data/");
            let translated;
            let text = match lang {
                Lang::En => text,
                _ => match translate(
                    path,
                    text,
                    assets.get(&format!("{prefix}{name}")),
                    &prefix,
                    &mut c.untranslated,
                    &mut errors,
                ) {
                    Some(t) => {
                        translated = t;
                        translated.as_str()
                    }
                    None => text,
                },
            };
            let folder = name.split('/').next().unwrap_or("");
            match (folder, name) {
                (_, "classes.toml") => {
                    c.classes
                        .extend(parse_list::<ClassDef>(path, text, &mut errors))
                }
                (_, "skills.toml") | (_, "spells.toml") => {
                    for s in parse_list::<SkillDef>(path, text, &mut errors) {
                        if c.skills.insert(s.id.clone(), s.clone()).is_some() {
                            errors.push(format!("{path}: skill {} defined twice", s.id));
                        }
                    }
                }
                (_, "runes.toml") => {
                    #[derive(Deserialize)]
                    #[serde(deny_unknown_fields)]
                    struct RuneFile {
                        rune: Vec<RuneDef>,
                        #[serde(default)]
                        unstable: Vec<UnstableCombo>,
                    }
                    match toml::from_str::<RuneFile>(text) {
                        Ok(f) => {
                            c.runes = f.rune;
                            c.unstable = f.unstable;
                        }
                        Err(e) => errors.push(format!("{path}: {e}")),
                    }
                }
                ("items", _) | (_, "items.toml") => {
                    for i in parse_list::<ItemDef>(path, text, &mut errors) {
                        if c.items.insert(i.id.clone(), i.clone()).is_some() {
                            errors.push(format!("{path}: item {} defined twice", i.id));
                        }
                    }
                }
                ("enemies", _) => {
                    for e in parse_list::<EnemyDef>(path, text, &mut errors) {
                        if c.enemies.insert(e.id.clone(), e.clone()).is_some() {
                            errors.push(format!("{path}: enemy {} defined twice", e.id));
                        }
                    }
                }
                (_, "encounters.toml") => {
                    for t in parse_list::<EncounterTable>(path, text, &mut errors) {
                        c.encounters.insert(t.id.clone(), t);
                    }
                }
                (_, "nomads.toml") => match toml::from_str::<NomadsDef>(text) {
                    Ok(n) => c.nomads = Some(n),
                    Err(e) => errors.push(format!("{path}: {e}")),
                },
                (_, "places.toml") => match toml::from_str::<BTreeMap<String, PlaceDef>>(text) {
                    Ok(p) => c.places = p,
                    Err(e) => errors.push(format!("{path}: {e}")),
                },
                (_, "examine.toml") => {
                    /// `[tiles.<id>]` with the `text` to show for that kind of tile.
                    #[derive(Deserialize)]
                    #[serde(deny_unknown_fields)]
                    struct ExamineFile {
                        #[serde(default)]
                        tiles: BTreeMap<String, Examine>,
                    }
                    #[derive(Deserialize)]
                    #[serde(deny_unknown_fields)]
                    struct Examine {
                        text: Vec<String>,
                    }
                    match toml::from_str::<ExamineFile>(text) {
                        Ok(f) => {
                            c.examine = f.tiles.into_iter().map(|(k, v)| (k, v.text)).collect();
                        }
                        Err(e) => errors.push(format!("{path}: {e}")),
                    }
                }
                (_, "tiles.toml") => match toml::from_str::<TilesFile>(text) {
                    Ok(f) => {
                        c.tiles.extend(f.tile);
                        anims.extend(f.anim);
                    }
                    Err(e) => errors.push(format!("{path}: {e}")),
                },
                ("maps", _) => match toml::from_str::<MapFile>(text) {
                    Ok(m) => raw_maps.push((path.to_string(), m)),
                    Err(e) => errors.push(format!("{path}: {e}")),
                },
                ("npcs", _) => {
                    for n in parse_list::<NpcDef>(path, text, &mut errors) {
                        if c.npcs.insert(n.id.clone(), n.clone()).is_some() {
                            errors.push(format!("{path}: npc {} defined twice", n.id));
                        }
                    }
                }
                (_, "companions.toml") => {
                    for p in parse_list::<CompanionDef>(path, text, &mut errors) {
                        c.companions.insert(p.id.clone(), p);
                    }
                }
                ("quests", _) | (_, "quests.toml") => {
                    for q in parse_list::<QuestDef>(path, text, &mut errors) {
                        c.quests.insert(q.id.clone(), q);
                    }
                }
                (_, "shops.toml") => {
                    for s in parse_list::<ShopDef>(path, text, &mut errors) {
                        c.shops.insert(s.id.clone(), s);
                    }
                }
                ("scenes", _) | (_, "scenes.toml") => {
                    for s in parse_list::<SceneDef>(path, text, &mut errors) {
                        if c.scenes.insert(s.id.clone(), s.clone()).is_some() {
                            errors.push(format!("{path}: scene {} defined twice", s.id));
                        }
                    }
                }
                (_, "backgrounds.toml") => c.backgrounds = parse_list(path, text, &mut errors),
                (_, "appearance.toml") => c.appearances = parse_list(path, text, &mut errors),
                ("lore", _) => {
                    for l in parse_list::<LoreEntry>(path, text, &mut errors) {
                        c.lore.insert(l.id.clone(), l);
                    }
                }
                (_, "factions.toml") => {
                    for f in parse_list::<FactionDef>(path, text, &mut errors) {
                        if c.factions.insert(f.id.clone(), f.clone()).is_some() {
                            errors.push(format!("{path}: faction {} defined twice", f.id));
                        }
                    }
                }
                (_, "events.toml") => c.world_events = parse_list(path, text, &mut errors),
                (_, "chapters.toml") => c.chapters = parse_list(path, text, &mut errors),
                (_, "formulas.toml") => match toml::from_str::<Formulas>(text) {
                    Ok(f) => c.formulas = f,
                    Err(e) => errors.push(format!("{path}: {e}")),
                },
                (_, "start.toml") => match toml::from_str::<StartDef>(text) {
                    Ok(s) => c.start = s,
                    Err(e) => errors.push(format!("{path}: {e}")),
                },
                (_, "save_moves.toml") => match toml::from_str::<Layout>(text) {
                    Ok(l) => c.layout = l,
                    Err(e) => errors.push(format!("{path}: {e}")),
                },
                _ => errors.push(format!("{path}: not a known content file")),
            }
        }

        for (i, t) in c.tiles.iter().enumerate() {
            if c.tile_index.insert(t.id.clone(), i).is_some() {
                errors.push(format!("data/tiles.toml: tile {} defined twice", t.id));
            }
        }
        let doors: Vec<usize> = (0..c.tiles.len()).filter(|&t| c.is_door(t)).collect();
        for door in doors {
            let shut = TileDef {
                walk: false,
                ..c.tiles[door].clone()
            };
            c.shut.insert(door, c.tiles.len());
            c.tiles.push(shut);
        }
        for (path, m) in raw_maps {
            match resolve_map(&c, m) {
                Ok(md) => {
                    if c.maps.insert(md.def.id.clone(), md).is_some() {
                        errors.push(format!("{path}: map id defined twice"));
                    }
                }
                Err(e) => errors.push(format!("{path}: {e}")),
            }
        }

        c.validate(art, &mut errors);
        c.anims = anim::resolve(&anims, &c.tiles, art, &mut errors);
        c.object_size = c.largest_object(art);
        c.warnings = c.appearance_warnings(art);
        c.warnings.extend(c.biome_warnings(art));
        if errors.is_empty() {
            Ok(c)
        } else {
            Err(errors)
        }
    }

    /// A rare form: what it stands in for, how often, and that it looks and fights like a
    /// better version of it.
    fn check_rare(&self, e: &EnemyDef, art: &Art, err: &mut impl FnMut(String)) {
        let Some(base_id) = &e.rare_of else {
            if e.rare_chance != 0.0 {
                err(format!("enemy {}: rare_chance without rare_of", e.id));
            }
            return;
        };
        if !(e.rare_chance > 0.0 && e.rare_chance <= 0.25) {
            err(format!(
                "enemy {}: rare_chance is above 0 and at most 0.25",
                e.id
            ));
        }
        let Some(base) = self.enemies.get(base_id) else {
            err(format!(
                "enemy {}: rare_of names unknown enemy {base_id}",
                e.id
            ));
            return;
        };
        if e.boss || base.boss {
            err(format!("enemy {}: bosses have no rare forms", e.id));
        }
        if base.rare_of.is_some() {
            err(format!(
                "enemy {}: rare_of names {base_id}, itself a rare form",
                e.id
            ));
        }
        let others = self
            .enemies
            .values()
            .filter(|o| o.rare_of.as_deref() == Some(base_id.as_str()))
            .count();
        if others > 1 && self.rare_form(base_id).is_some_and(|r| r.id == e.id) {
            err(format!("enemy {base_id} has more than one rare form"));
        }
        if e.level < base.level || e.hp < base.hp || e.xp < base.xp {
            err(format!(
                "enemy {}: a rare form has at least the level, hp and xp of {base_id}",
                e.id
            ));
        }
        if e.time.is_some() && e.window() != base.window() {
            err(format!(
                "enemy {}: a rare form is out when {base_id} is",
                e.id
            ));
        }
        if let (Some(r), Some(b)) = (art.sprite(&e.sprite), art.sprite(&base.sprite)) {
            if (r.width, r.height) != (b.width, b.height) {
                err(format!(
                    "enemy {}: sprite {} is {}x{}, not {}x{} as {}",
                    e.id, e.sprite, r.width, r.height, b.width, b.height, base.sprite
                ));
            }
            for f in b.frames.iter().map(|f| f.name.as_str()) {
                if r.frame(f).is_none() {
                    err(format!(
                        "enemy {}: sprite {} has no frame {f}, as {} has",
                        e.id, e.sprite, base.sprite
                    ));
                }
            }
        }
    }

    /// A boss's later forms: in order, each with its art and sensible numbers.
    fn check_phases(&self, e: &EnemyDef, art: &Art, err: &mut impl FnMut(String)) {
        if e.phases.is_empty() {
            return;
        }
        if !e.boss {
            err(format!("enemy {}: only bosses have phases", e.id));
        }
        let mut last = 1.0;
        let mut art_before = &e.sprite;
        for (n, p) in e.phases.iter().enumerate() {
            let at = format!("enemy {}: phase {}", e.id, n + 2);
            match (p.below != 0.0, p.alone) {
                (true, true) => err(format!("{at}: below and alone both set; keep one")),
                (false, false) => err(format!("{at}: it needs below or alone")),
                (false, true) => {}
                (true, false) => {
                    if !(p.below > 0.0 && p.below < last) {
                        err(format!(
                            "{at}: below is between 0 and 1, lower than the phase before"
                        ));
                    }
                    last = p.below;
                }
            }
            if !(1..=3).contains(&p.actions_per_round) {
                err(format!("{at}: actions_per_round is 1, 2 or 3"));
            }
            if !(0.0..=1.0).contains(&p.heal) {
                err(format!("{at}: heal is from 0 to 1"));
            }
            for a in &p.actions {
                if !matches!(a.skill.as_str(), "attack" | "defend" | "flee")
                    && !self.skills.contains_key(&a.skill)
                {
                    err(format!("{at}: unknown action {}", a.skill));
                }
            }
            // The same art as before has no change to play.
            if p.sprite.is_empty() || p.sprite == *art_before {
                continue;
            }
            art_before = &p.sprite;
            let Some(sp) = art.sprite(&p.sprite) else {
                err(format!("{at}: no sprite {}", p.sprite));
                continue;
            };
            if let Some(b) = art.sprite(&e.sprite)
                && (sp.width, sp.height) != (b.width, b.height)
            {
                err(format!(
                    "{at}: sprite {} is {}x{}, not {}x{} as {}",
                    p.sprite, sp.width, sp.height, b.width, b.height, e.sprite
                ));
            }
            let has = |f: &str| sp.frame(f).is_some();
            let mut missing: Vec<String> = ["idle_0", "idle_1", "hit"]
                .into_iter()
                .filter(|f| !has(f))
                .map(String::from)
                .collect();
            if !(has("act") || (has("act_0") && has("act_1"))) {
                missing.push("act (or act_0 and act_1)".into());
            }
            let steps = (0..).take_while(|i| has(&format!("transform_{i}"))).count();
            if steps < 4 {
                missing.push(format!("transform_{steps}"));
            }
            for f in missing {
                err(format!("{at}: sprite {} has no frame {f}", p.sprite));
            }
            if has("transform_8") {
                err(format!(
                    "{at}: sprite {} has more than 8 transform frames",
                    p.sprite
                ));
            }
        }
    }

    fn validate(&self, art: &Art, errors: &mut Vec<String>) {
        let mut err = |e: String| errors.push(e);
        for (id, p) in &self.places {
            let board = art.sprite("banners");
            for side in ["l", "m", "r"] {
                let frame = format!("{}_{side}", p.frame.key());
                if board.and_then(|b| b.frame(&frame)).is_none() {
                    err(format!(
                        "data/places.toml: {id}: no frame {frame} in the banners sprite"
                    ));
                }
            }
            if art
                .sprite("emblems")
                .and_then(|e| e.frame(&p.emblem))
                .is_none()
            {
                err(format!(
                    "data/places.toml: {id}: no emblem {} in the emblems sprite",
                    p.emblem
                ));
            }
        }
        for (id, m) in &self.maps {
            if let Some(p) = &m.def.place
                && !self.places.contains_key(p)
            {
                err(format!("map {id}: unknown place {p}"));
            }
            if let Some(n) = m.def.night_encounters
                && !(0.0..=4.0).contains(&n)
            {
                err(format!("map {id}: night_encounters must be from 0 to 4"));
            }
        }
        if let Some(n) = &self.nomads {
            n.validate(self, &mut err);
        }
        for (id, text) in &self.examine {
            if !self.tiles.iter().any(|t| &t.id == id) {
                err(format!("data/examine.toml: {id} is not a tile"));
            }
            if text.is_empty() || text.iter().any(|l| l.trim().is_empty()) {
                err(format!(
                    "data/examine.toml: {id} needs its text, with no empty line"
                ));
            }
        }
        let sprite = |name: &str| art.sprite(name).is_some();

        let mut class_ids = BTreeSet::new();
        for cl in &self.classes {
            if !class_ids.insert(&cl.id) {
                err(format!("class {} defined twice", cl.id));
            }
            for l in &cl.skills {
                match self.skills.get(&l.skill) {
                    None => err(format!("class {}: unknown skill {}", cl.id, l.skill)),
                    Some(sk) if sk.kind == SkillKind::StealGold => err(format!(
                        "class {}: {} steals gold, which only enemies do",
                        cl.id, l.skill
                    )),
                    Some(_) => {}
                }
            }
            for r in &cl.runes {
                if self.rune(r).is_none() {
                    err(format!("class {}: unknown rune {r}", cl.id));
                }
            }
            if let Some(name) = &cl.sprite {
                match art.sprite(name) {
                    None => err(format!("class {}: no sprite {name}", cl.id)),
                    Some(sp) => {
                        for f in PERSON_FRAMES {
                            if sp.frame(f).is_none() {
                                err(format!("class {}: sprite {name} has no frame {f}", cl.id));
                            }
                        }
                    }
                }
            }
            for g in &cl.starting_gear {
                if !self.items.contains_key(g) {
                    err(format!("class {}: unknown starting gear {g}", cl.id));
                }
            }
            if let Some(h) = &cl.hair {
                match self.appearances.iter().find(|a| a.id == *h) {
                    None => err(format!("class {}: unknown hair {h}", cl.id)),
                    Some(a) if a.part != "hair" => {
                        err(format!("class {}: {h} is not a hair colour", cl.id))
                    }
                    Some(_) => {}
                }
            }
        }
        for s in self.skills.values() {
            for r in &s.runes {
                if self.rune(r).is_none() {
                    err(format!("spell {}: unknown rune {r}", s.id));
                }
            }
        }
        for u in &self.unstable {
            for r in &u.runes {
                if self.rune(r).is_none() {
                    err(format!("unstable combination: unknown rune {r}"));
                }
            }
        }
        for i in self.items.values() {
            if let Some(f) = &i.follower {
                if !sprite(f) {
                    err(format!("item {}: no sprite {f} for its follower", i.id));
                }
                if i.slot.is_none() {
                    err(format!(
                        "item {}: a follower needs an item that is worn",
                        i.id
                    ));
                }
            }
            match i.kind {
                ItemKind::Weapon | ItemKind::Armor => {
                    if i.slot.is_none() || i.class.is_none() {
                        err(format!("item {}: equipment needs slot and class", i.id));
                    }
                }
                ItemKind::Consumable => {
                    if i.use_effect.is_none() {
                        err(format!("item {}: consumable needs a [use] block", i.id));
                    }
                }
                _ => {}
            }
            if let Some(steps) = i.use_effect.as_ref().and_then(|u| u.repel_steps) {
                if i.kind != ItemKind::Consumable {
                    err(format!(
                        "item {}: repel_steps is only for consumables",
                        i.id
                    ));
                }
                if steps == 0 {
                    err(format!("item {}: repel_steps is more than 0", i.id));
                }
            }
            if let Some((u, scene)) = i
                .use_effect
                .as_ref()
                .and_then(|u| Some((u, u.scene.as_ref()?)))
            {
                if !self.scenes.contains_key(scene) {
                    err(format!("item {}: unknown scene {scene}", i.id));
                }
                if i.kind != ItemKind::Key {
                    err(format!("item {}: a scene is only for key items", i.id));
                }
                let alone = ItemUse {
                    scene: u.scene.clone(),
                    ..ItemUse::default()
                };
                if *u != alone {
                    err(format!("item {}: scene goes with no other use", i.id));
                }
            }
            for c in i.description_when.iter().flat_map(|d| &d.when) {
                if let Err(e) = self.check_cond(c) {
                    err(format!("item {}: description_when: {e}", i.id));
                }
            }
            if i.hasten != 0 {
                if i.kind != ItemKind::Key {
                    err(format!("item {}: hasten is only for key items", i.id));
                }
                if !(2..=4).contains(&i.hasten) {
                    err(format!("item {}: hasten is 2, 3 or 4 times faster", i.id));
                }
            }
        }
        for e in self.enemies.values() {
            if !sprite(&e.sprite) {
                err(format!("enemy {}: no sprite {}", e.id, e.sprite));
            }
            for a in &e.actions {
                if !matches!(a.skill.as_str(), "attack" | "defend" | "flee")
                    && !self.skills.contains_key(&a.skill)
                {
                    err(format!("enemy {}: unknown action {}", e.id, a.skill));
                }
            }
            for d in &e.drops {
                if !self.items.contains_key(&d.item) {
                    err(format!("enemy {}: unknown drop {}", e.id, d.item));
                }
            }
            if let Some(s) = &e.steal
                && !self.items.contains_key(s)
            {
                err(format!("enemy {}: unknown steal item {s}", e.id));
            }
            if e.time.is_some() && e.night_only {
                err(format!(
                    "enemy {}: time and night_only both set; keep time",
                    e.id
                ));
            }
            self.check_rare(e, art, &mut err);
            self.check_phases(e, art, &mut err);
        }
        for t in self.encounters.values() {
            for g in &t.groups {
                for e in &g.enemies {
                    match self.enemies.get(e) {
                        None => err(format!("encounters {}: unknown enemy {e}", t.id)),
                        Some(d) if d.rare_of.is_some() => err(format!(
                            "encounters {}: {e} is a rare form; it comes in place of its base",
                            t.id
                        )),
                        Some(_) => {}
                    }
                }
            }
            if let Some(b) = &t.backdrop
                && !sprite(b)
            {
                err(format!("encounters {}: no backdrop sprite {b}", t.id));
            }
        }
        for t in &self.tiles {
            if !sprite(&t.sprite) {
                err(format!("tile {}: no sprite {}", t.id, t.sprite));
            }
            for a in &t.alt {
                if !sprite(a) {
                    err(format!("tile {}: no sprite {a}", t.id));
                }
            }
            if let Some(c) = &t.chimney
                && !sprite(c)
            {
                err(format!("tile {}: no chimney sprite {c}", t.id));
            }
            if t.enter_from.is_some() && !t.walk {
                err(format!("tile {}: enter_from without walk", t.id));
            }
            if art.palette.by_name(&t.color).is_none() {
                err(format!("tile {}: color: no colour {}", t.id, t.color));
            }
            if let Some(c) = &t.glow_color {
                if art.palette.by_name(c).is_none() {
                    err(format!("tile {}: glow_color: no colour {c}", t.id));
                }
                if t.glow.is_none() {
                    err(format!("tile {}: glow_color without glow", t.id));
                }
            }
            if let Some(l) = &t.leaves {
                if !sprite(l) {
                    err(format!("tile {}: no leaf sprite {l}", t.id));
                }
                if t.layer != Layer::Object {
                    err(format!(
                        "tile {}: leaves are only for objects (layer = \"object\")",
                        t.id
                    ));
                }
            }
            if let Some(f) = &t.forest {
                if t.layer != Layer::Ground {
                    err(format!(
                        "tile {}: a forest is only for ground (layer = \"ground\")",
                        t.id
                    ));
                }
                if f.trees.is_empty() {
                    err(format!("tile {}: a forest needs trees", t.id));
                }
                let bushes = f.low.iter().flat_map(|l| &l.bushes);
                for tree in f.trees.iter().chain(bushes).filter(|s| !sprite(s)) {
                    err(format!("tile {}: no tree sprite {tree}", t.id));
                }
                if let Some(l) = &f.low {
                    let known = |id: &String| self.tile_index.contains_key(id);
                    for id in l.ways.iter().chain(&l.hide).filter(|id| !known(id)) {
                        err(format!("tile {}: low bushes name no tile {id}", t.id));
                    }
                    if let Some(b) = &l.behind {
                        for s in b.skip.iter().filter(|s| !l.bushes.contains(s)) {
                            err(format!(
                                "tile {}: behind skips {s}, not one of the bushes",
                                t.id
                            ));
                        }
                        if l.bushes.iter().filter(|s| !b.skip.contains(s)).count() < 2 {
                            err(format!(
                                "tile {}: a bush behind needs two bushes to pick from",
                                t.id
                            ));
                        }
                    }
                }
                if f.north_edge.is_some_and(|(lo, hi)| lo > hi) {
                    err(format!("tile {}: north_edge goes lowest first", t.id));
                }
            }
            for (d, chance) in &t.decals {
                if !sprite(d) {
                    err(format!("tile {}: no decal sprite {d}", t.id));
                }
                if !(0.0..=1.0).contains(chance) {
                    err(format!("tile {}: decal chance {chance} is not 0..1", t.id));
                }
            }
            if let Some(g) = &t.ground {
                match self.tiles.iter().find(|x| x.id == *g) {
                    Some(x) if x.layer == Layer::Ground => {}
                    Some(_) => err(format!("tile {}: ground {g} is not a ground tile", t.id)),
                    None => err(format!("tile {}: unknown ground {g}", t.id)),
                }
            }
            // The frames each kind of autotiling looks up.
            let needs: &[&str] = match t.autotile {
                Some(Autotile::Roof) => &["tl", "t", "tr", "l", "c", "r", "bl", "b", "br"],
                Some(Autotile::Wall) => &["l", "c", "r"],
                Some(Autotile::Fence) => &["post", "n", "e", "s", "w"],
                _ => &[],
            };
            if let Some(sp) = art.sprite(&t.sprite) {
                for f in needs {
                    if sp.frame(f).is_none() {
                        err(format!(
                            "tile {}: sprite {} has no frame {f}",
                            t.id, t.sprite
                        ));
                    }
                }
                // A wall has every piece for the walls of a room, or none.
                if t.autotile == Some(Autotile::Wall) {
                    let missing: Vec<&str> = WALL_PIECES
                        .into_iter()
                        .filter(|f| sp.frame(f).is_none())
                        .collect();
                    if !missing.is_empty() && missing.len() < WALL_PIECES.len() {
                        err(format!(
                            "tile {}: sprite {} has some of the pieces for the walls of a room, not {}",
                            t.id,
                            t.sprite,
                            missing.join(" ")
                        ));
                    }
                }
                // Ground and floor textures wrap by world pixel, so any multiple of 16 up to 128.
                let wraps = |n: usize| n.is_multiple_of(16) && (16..=128).contains(&n);
                for (layer, what) in [(Layer::Ground, "ground"), (Layer::Floor, "floor")] {
                    if t.layer == layer && !(wraps(sp.width) && wraps(sp.height)) {
                        err(format!(
                            "tile {}: {what} sprites are a multiple of 16 pixels a side, up to 128",
                            t.id
                        ));
                    }
                }
            }
            if let Some(m) = &t.moves {
                if t.layer != Layer::Object {
                    err(format!("tile {}: only an object moves", t.id));
                }
                if !(1..=8).contains(&m.range) {
                    err(format!("tile {}: range {} is not 1 to 8", t.id, m.range));
                }
                for g in &m.on {
                    let known = self.tiles.iter().any(|x| {
                        x.layer == Layer::Ground && (x.id == *g || x.terrain.as_deref() == Some(g))
                    });
                    if !known {
                        err(format!("tile {}: unknown ground {g} in on", t.id));
                    }
                }
                let mut needs: Vec<String> = Vec::new();
                let ways: &[&str] = if m.gait == Gait::Scuttle {
                    &["left", "right"]
                } else {
                    &["down", "up", "left", "right"]
                };
                for w in ways {
                    needs.extend((0..2).map(|k| format!("walk_{w}_{k}")));
                }
                needs.extend((0..3).map(|k| format!("react_{k}")));
                if m.flies {
                    needs.extend((0..2).map(|k| format!("fly_{k}")));
                }
                match art.sprite(&t.sprite) {
                    Some(sp) => {
                        for f in needs.iter().filter(|f| sp.frame(f).is_none()) {
                            err(format!(
                                "tile {}: sprite {} has no frame {f} for moving",
                                t.id, t.sprite
                            ));
                        }
                    }
                    None => err(format!("tile {}: no sprite {}", t.id, t.sprite)),
                }
            }
            if t.layer == Layer::Floor && !t.walk {
                err(format!("tile {}: a floor is walked on (walk = true)", t.id));
            }
            if t.wall_shadow && t.layer != Layer::Object {
                err(format!(
                    "tile {}: wall_shadow is only for objects (layer = \"object\")",
                    t.id
                ));
            }
            if t.autotile.is_some() != (t.layer == Layer::Structure) {
                err(format!(
                    "tile {}: structures and only structures autotile",
                    t.id
                ));
            }
        }
        for p in self.companions.values() {
            if self.class(&p.class).is_none() {
                err(format!("companion {}: unknown class {}", p.id, p.class));
            }
            if !sprite(&p.sprite) {
                err(format!("companion {}: no sprite {}", p.id, p.sprite));
            }
            for g in &p.gear {
                if !self.items.contains_key(g) {
                    err(format!("companion {}: unknown gear {g}", p.id));
                }
            }
            for c in &p.locked_when {
                if let Err(e) = self.check_cond(c) {
                    err(format!("companion {}: locked_when: {e}", p.id));
                }
            }
            for c in p.description_when.iter().flat_map(|d| &d.when) {
                if let Err(e) = self.check_cond(c) {
                    err(format!("companion {}: description_when: {e}", p.id));
                }
            }
        }
        for s in self.shops.values() {
            let mut seen = BTreeSet::new();
            for i in &s.items {
                if !self.items.contains_key(i) {
                    err(format!("shop {}: unknown item {i}", s.id));
                }
                if !seen.insert(i) {
                    err(format!("shop {}: {i} is listed twice", s.id));
                }
            }
            if !s.on_leave.is_empty() && !self.npcs.contains_key(&s.keeper) {
                err(format!(
                    "shop {}: on_leave is said by its keeper, and {} is no npc",
                    s.id, s.keeper
                ));
            }
            if !(0.0..=0.9).contains(&s.night_discount) {
                err(format!(
                    "shop {}: night_discount must be from 0 to 0.9",
                    s.id
                ));
            }
            for (i, conds) in &s.when {
                if conds.is_empty() {
                    err(format!("shop {}: {i}: an empty when", s.id));
                }
                for c in conds {
                    if let Err(e) = self.check_cond(c) {
                        err(format!("shop {}: {i}: {e}", s.id));
                    }
                }
            }
        }
        for b in &self.backgrounds {
            if let Some(i) = &b.item
                && !self.items.contains_key(i)
            {
                err(format!("background {}: unknown item {i}", b.id));
            }
        }
        for q in self.quests.values() {
            for o in &q.objectives {
                if let Err(e) = self.check_objective(&o.done) {
                    err(format!("quest {}: {e}", q.id));
                }
            }
            for i in &q.reward.items {
                if !self.items.contains_key(i) {
                    err(format!("quest {}: unknown reward {i}", q.id));
                }
            }
            for a in &q.reward.actions {
                if let Err(e) = self.check_action(a, art) {
                    err(format!("quest {}: {e}", q.id));
                }
            }
            for w in &q.fail_when {
                if let Err(e) = self.check_cond(w) {
                    err(format!("quest {}: {e}", q.id));
                }
            }
        }
        for n in self.npcs.values() {
            if !sprite(&n.sprite) {
                err(format!("npc {}: no sprite {}", n.id, n.sprite));
            }
            if let Some(cid) = &n.companion
                && !self.companions.contains_key(cid)
            {
                err(format!("npc {}: unknown companion {cid}", n.id));
            }
            if let Some(f) = &n.faction
                && !self.factions.contains_key(f)
            {
                err(format!("npc {}: unknown faction {f}", n.id));
            }
            if n.talk.is_empty() {
                err(format!("npc {}: needs at least one talk entry", n.id));
            }
            for t in &n.talk {
                if !n.nodes.contains_key(&t.node) {
                    err(format!(
                        "npc {}: talk goes to missing node {}",
                        n.id, t.node
                    ));
                }
                for w in &t.when {
                    if let Err(e) = self.check_cond(w) {
                        err(format!("npc {}: {e}", n.id));
                    }
                }
            }
            for e in self.check_nodes(&n.nodes, art) {
                err(format!("npc {}: {e}", n.id));
            }
            for s in &n.schedule {
                if !self.maps.contains_key(&s.map) && !self.maps.is_empty() {
                    err(format!(
                        "npc {}: schedule map {} does not exist",
                        n.id, s.map
                    ));
                }
                if s.pose == Pose::Fallen {
                    err(format!(
                        "npc {}: fallen is for a place on a map, not a schedule",
                        n.id
                    ));
                }
            }
        }
        for s in self.scenes.values() {
            match (&s.start, s.talk.is_empty()) {
                (Some(_), false) => err(format!(
                    "scene {}: opens with start or with talk, not both",
                    s.id
                )),
                (None, true) => err(format!("scene {}: needs a start or a talk", s.id)),
                _ => {}
            }
            if let Some(start) = &s.start
                && !s.nodes.contains_key(start)
            {
                err(format!("scene {}: start node {start} missing", s.id));
            }
            for t in &s.talk {
                if !s.nodes.contains_key(&t.node) {
                    err(format!(
                        "scene {}: talk goes to missing node {}",
                        s.id, t.node
                    ));
                }
                for w in &t.when {
                    if let Err(e) = self.check_cond(w) {
                        err(format!("scene {}: {e}", s.id));
                    }
                }
            }
            for e in self.check_nodes(&s.nodes, art) {
                err(format!("scene {}: {e}", s.id));
            }
            if let Some(p) = &s.prelude {
                if p.lines.is_empty() || p.lines.iter().any(|l| l.trim().is_empty()) {
                    err(format!(
                        "scene {}: prelude: give it lines, none empty",
                        s.id
                    ));
                }
                if p.total_ms() > PRELUDE_MAX_MS {
                    err(format!(
                        "scene {}: prelude: {} ms in all, at most {PRELUDE_MAX_MS}",
                        s.id,
                        p.total_ms()
                    ));
                }
            }
        }
        for m in self.maps.values() {
            let id = &m.def.id;
            let in_bounds = |p: (i32, i32)| p.0 >= 0 && p.1 >= 0 && p.0 < m.width && p.1 < m.height;
            if let Some(enc) = &m.def.encounters
                && !self.encounters.contains_key(enc)
            {
                err(format!("map {id}: unknown encounter table {enc}"));
            }
            if m.def.generator.is_some() && !m.def.zones.is_empty() {
                err(format!("map {id}: a generated floor has no zones"));
            }
            let mut zone_ids = BTreeSet::new();
            for z in &m.def.zones {
                if !zone_ids.insert(&z.id) {
                    err(format!("map {id}: zone {} appears twice", z.id));
                }
                if z.name.trim().is_empty() {
                    err(format!("map {id}: zone {} has no name", z.id));
                }
                if let Some(enc) = &z.encounters
                    && !self.encounters.contains_key(enc)
                {
                    err(format!(
                        "map {id}: zone {}: unknown encounter table {enc}",
                        z.id
                    ));
                }
                if z.area.is_empty() {
                    err(format!("map {id}: zone {} covers nothing", z.id));
                }
                for &[x0, y0, x1, y1] in &z.area {
                    if x0 > x1 || y0 > y1 || !in_bounds((x0, y0)) || !in_bounds((x1, y1)) {
                        err(format!(
                            "map {id}: zone {}: [{x0}, {y0}, {x1}, {y1}] is not a rectangle \
                             inside the map, top-left corner first",
                            z.id
                        ));
                    }
                }
            }
            if m.def.generator.is_some() && !(m.def.levers.is_empty() && m.def.secrets.is_empty()) {
                err(format!(
                    "map {id}: a generated floor has its own cracked wall, no levers or secrets"
                ));
            }
            // Levers and secrets each want a tile of their own: Confirm finds one thing there.
            let mut taken: BTreeSet<(i32, i32)> = m.def.signs.iter().map(|x| x.at).collect();
            taken.extend(m.def.chests.iter().map(|c| c.at));
            let mut claim = |what: String, at: (i32, i32)| {
                if !in_bounds(at) {
                    err(format!("map {id}: {what} at {at:?} is outside the map"));
                } else if !taken.insert(at) {
                    err(format!(
                        "map {id}: {what} at {at:?} shares its tile with something else"
                    ));
                }
            };
            for l in &m.def.levers {
                claim(format!("lever {}", l.flag), l.at);
            }
            for sc in &m.def.secrets {
                claim(format!("secret {}", sc.id), sc.at);
            }
            let mut secret_ids = BTreeSet::new();
            for l in &m.def.levers {
                if l.flag.trim().is_empty() {
                    err(format!("map {id}: a lever at {:?} has no flag", l.at));
                }
                for t in [&l.off, &l.on] {
                    if !self.tile_index.contains_key(t) {
                        err(format!("map {id}: lever {}: unknown tile {t}", l.flag));
                    }
                }
                for c in &l.when {
                    if let Err(e) = self.check_cond(c) {
                        err(format!("map {id}: lever {}: {e}", l.flag));
                    }
                }
            }
            for sc in &m.def.secrets {
                if !secret_ids.insert(&sc.id) {
                    err(format!("map {id}: secret {} appears twice", sc.id));
                }
                if !self.tile_index.contains_key(&sc.tile) {
                    err(format!(
                        "map {id}: secret {}: unknown tile {}",
                        sc.id, sc.tile
                    ));
                }
                for c in &sc.when {
                    if let Err(e) = self.check_cond(c) {
                        err(format!("map {id}: secret {}: {e}", sc.id));
                    }
                }
            }
            if let Some(b) = &m.def.biome
                && !art.biomes.contains_key(b)
            {
                err(format!(
                    "map {id}: unknown biome {b} (no {}{b}.toml)",
                    crate::render::BIOMES
                ));
            }
            if m.def.generator.is_none() {
                for w in &m.def.warps {
                    if !in_bounds(w.at) {
                        err(format!("map {id}: warp at {:?} is outside the map", w.at));
                    }
                }
            }
            for w in &m.def.warps {
                for c in &w.when {
                    if let Err(e) = self.check_cond(c) {
                        err(format!("map {id}: warp at {:?}: {e}", w.at));
                    }
                }
            }
            if let Some(r) = &m.def.inn_return {
                let (to, x, y) = r.place(id);
                match self.maps.get(&to) {
                    None => err(format!("map {id}: inn_return on unknown map {to}")),
                    Some(t) => {
                        if t.def.generator.is_some() || !self.walk_at(|x, y| t.tile_at(x, y), x, y)
                        {
                            err(format!(
                                "map {id}: inn_return lands on a blocked tile {:?} in {to}",
                                (x, y)
                            ));
                        }
                    }
                }
            }
            let mut warps: Vec<&Warp> = m.def.warps.iter().collect();
            if let Some(exit) = &m.def.exit {
                warps.push(exit);
            }
            if let Some(g) = &m.def.generator {
                warps.push(&g.down);
                warps.push(&g.up);
            }
            for w in warps {
                if let Some(who) = &w.blocked_speaker {
                    if w.blocked.is_none() {
                        err(format!(
                            "map {id}: warp at {:?}: blocked_speaker goes with blocked",
                            w.at
                        ));
                    }
                    if !self.speaks(who) {
                        err(format!(
                            "map {id}: warp at {:?}: unknown blocked_speaker {who}",
                            w.at
                        ));
                    }
                }
                match self.maps.get(&w.to) {
                    None => err(format!("map {id}: warp to unknown map {}", w.to)),
                    Some(t) => {
                        if t.def.generator.is_none() {
                            let ok = self.walk_at(|x, y| t.tile_at(x, y), w.pos.0, w.pos.1);
                            if !ok {
                                err(format!(
                                    "map {id}: warp lands on a blocked tile {:?} in {}",
                                    w.pos, w.to
                                ));
                            }
                        }
                    }
                }
                for c in &w.when {
                    if let Err(e) = self.check_cond(c) {
                        err(format!("map {id}: {e}"));
                    }
                }
            }
            for p in &m.def.npcs {
                match self.npcs.get(&p.npc) {
                    None => err(format!("map {id}: unknown npc {}", p.npc)),
                    Some(n) if n.parked => err(format!(
                        "map {id}: npc {} is parked; a parked npc is placed on no map",
                        p.npc
                    )),
                    Some(_) => {}
                }
                if !in_bounds(p.at) && m.def.generator.is_none() {
                    err(format!("map {id}: npc {} outside the map", p.npc));
                }
                for c in &p.when {
                    if let Err(e) = self.check_cond(c) {
                        err(format!("map {id}: {e}"));
                    }
                }
                match p.pose {
                    Pose::Stand => {}
                    Pose::Sleep => err(format!(
                        "map {id}: npc {}: sleep is for a schedule, not a place on a map",
                        p.npc
                    )),
                    Pose::Fallen => {
                        if let Some(n) = self.npcs.get(&p.npc)
                            && art
                                .sprite(&n.sprite)
                                .and_then(|sp| sp.first_of(&["fallen"]))
                                .is_none()
                        {
                            err(format!(
                                "map {id}: npc {}: sprite {} has no fallen frame",
                                p.npc, n.sprite
                            ));
                        }
                    }
                }
            }
            for ch in &m.def.chests {
                if let Some(i) = &ch.item
                    && !self.items.contains_key(i)
                {
                    err(format!("map {id}: chest {} has unknown item {i}", ch.id));
                }
                for look in [&ch.look, &ch.look_open].into_iter().flatten() {
                    match self.tile_index.get(look) {
                        None => err(format!("map {id}: chest {}: unknown look {look}", ch.id)),
                        Some(&t) if art.sprite(&self.tiles[t].sprite).is_none() => err(format!(
                            "map {id}: chest {}: look {look} has no sprite",
                            ch.id
                        )),
                        Some(_) => {}
                    }
                }
                if ch.look_open.is_some() && ch.look.is_none() {
                    err(format!("map {id}: chest {}: look_open needs a look", ch.id));
                }
                for c in &ch.when {
                    if let Err(e) = self.check_cond(c) {
                        err(format!("map {id}: chest {}: {e}", ch.id));
                    }
                }
                if ch.breaks.is_some() {
                    // Once broken it is gone: nothing to hide it in, nothing left open.
                    if ch.hidden || ch.look_open.is_some() {
                        err(format!(
                            "map {id}: chest {}: one that breaks is neither hidden nor left open",
                            ch.id
                        ));
                    }
                    if let Some(sc) = &ch.scene
                        && !self.scenes.contains_key(sc)
                    {
                        err(format!("map {id}: chest {}: unknown scene {sc}", ch.id));
                    }
                } else if ch.scene.is_some() {
                    err(format!(
                        "map {id}: chest {}: a scene is only for one that breaks",
                        ch.id
                    ));
                }
            }
            for s in &m.def.signs {
                let at = s.at;
                if s.save_before && s.scene.is_none() {
                    err(format!(
                        "map {id}: sign at {at:?} has save_before but no scene to play"
                    ));
                }
                if !in_bounds(at) && m.def.generator.is_none() {
                    err(format!("map {id}: sign at {at:?} is outside the map"));
                }
                match &s.scene {
                    Some(sc) if !self.scenes.contains_key(sc) => {
                        err(format!("map {id}: sign at {at:?} plays unknown scene {sc}"))
                    }
                    None if s.text.is_empty() => {
                        err(format!("map {id}: sign at {at:?} needs a scene or a text"))
                    }
                    None if !s.when.is_empty() => err(format!(
                        "map {id}: sign at {at:?} has a condition but no scene to play"
                    )),
                    _ => {}
                }
                for c in &s.when {
                    if let Err(e) = self.check_cond(c) {
                        err(format!("map {id}: {e}"));
                    }
                }
            }
            for t in &m.def.triggers {
                if !self.scenes.contains_key(&t.scene) {
                    err(format!(
                        "map {id}: trigger {} plays unknown scene {}",
                        t.id, t.scene
                    ));
                }
                for c in &t.when {
                    if let Err(e) = self.check_cond(c) {
                        err(format!("map {id}: {e}"));
                    }
                }
            }
            for p in &m.def.patches {
                if !self.tile_index.contains_key(&p.tile) {
                    err(format!("map {id}: patch uses unknown tile {}", p.tile));
                }
                for c in &p.when {
                    if let Err(e) = self.check_cond(c) {
                        err(format!("map {id}: {e}"));
                    }
                }
            }
            let mut set_ids = BTreeSet::new();
            for set in &m.def.patch_sets {
                if !set_ids.insert(&set.id) {
                    err(format!("map {id}: patch set {} is there twice", set.id));
                }
                if set.when.is_empty() {
                    err(format!("map {id}: patch set {} has no when", set.id));
                }
                if m.def.generator.is_some() {
                    err(format!(
                        "map {id}: patch set {} needs a drawn map, not a generated one",
                        set.id
                    ));
                }
                for c in &set.when {
                    if let Err(e) = self.check_cond(c) {
                        err(format!("map {id}: patch set {}: {e}", set.id));
                    }
                }
            }
            if let Some(g) = &m.def.generator {
                for i in g.loot.iter().chain(&g.secret) {
                    if !self.items.contains_key(i) {
                        err(format!("map {id}: unknown loot {i}"));
                    }
                }
            }
        }
        if !self.maps.is_empty() {
            match self.maps.get(&self.start.map) {
                None => err(format!("start: unknown map {}", self.start.map)),
                Some(m) => {
                    if !self.walk_at(|x, y| m.tile_at(x, y), self.start.pos.0, self.start.pos.1) {
                        err("start: position is not walkable".into());
                    }
                }
            }
            if !self.scenes.contains_key(&self.start.scene) {
                err(format!("start: unknown scene {}", self.start.scene));
            }
            for (field, scene) in [
                ("first_battle", &self.start.first_battle),
                ("first_defeat", &self.start.first_defeat),
            ] {
                if !scene.is_empty() && !self.scenes.contains_key(scene) {
                    err(format!("start: {field}: unknown scene {scene}"));
                }
            }
            // The battle waits for this very scene to close.
            if let Some(sc) = self.scenes.get(&self.start.first_battle) {
                for (node, a) in node_actions(&sc.nodes) {
                    if matches!(script::parse_action(a), Ok(script::Action::Scene(_))) {
                        err(format!(
                            "start: first_battle: scene {}: node {node}: {a} would lose the battle",
                            sc.id
                        ));
                    }
                }
            }
        }
        for i in &self.start.items {
            if !self.items.contains_key(i) {
                err(format!("start: unknown item {i}"));
            }
        }
        for (field, cond) in [
            ("clock", &self.start.clock),
            ("outfits", &self.start.outfits),
            ("spoils_gold", &self.start.spoils_gold),
        ] {
            if !cond.is_empty()
                && let Err(e) = self.check_cond(cond)
            {
                err(format!("start: {field}: {e}"));
            }
        }
        let (lo, hi) = (self.formulas.escape_min, self.formulas.escape_max);
        if !(0.0 <= lo && lo <= hi && hi <= 1.0) {
            err(format!(
                "formulas: escape_min {lo} and escape_max {hi} must keep 0 <= min <= max <= 1"
            ));
        }
        if self.layout.layout < 1 {
            err("save_moves: layout starts at 1".into());
        }
        for m in &self.layout.moves {
            let to = self.layout.of(m);
            let at = format!("save_moves: move on {} from {:?}", m.map, m.from);
            if !(2..=self.layout.layout).contains(&to) {
                err(format!(
                    "{at}: layout {to} is not between 2 and the file's {}",
                    self.layout.layout
                ));
            }
            let [x0, y0, x1, y1] = m.from;
            if x0 > x1 || y0 > y1 {
                err(format!("{at}: the corners are the wrong way round"));
            }
            match self.maps.get(&m.map) {
                None => err(format!("{at}: unknown map")),
                Some(map) => {
                    // An older move lands on the map of its time: the later ones go on from there.
                    let (x, y) = self.layout.today(to, &m.map, m.to);
                    if !self.walk_at(|x, y| map.tile_at(x, y), x, y) {
                        err(format!("{at}: lands on {:?}, not a walkable tile", (x, y)));
                    }
                }
            }
        }
        if let Some(r) = &self.layout.restart {
            if !(2..=self.layout.layout).contains(&r.layout) {
                err(format!(
                    "save_moves: restart: layout {} is not between 2 and the file's {}",
                    r.layout, self.layout.layout
                ));
            }
            if !r.scene.is_empty() && !self.scenes.contains_key(&r.scene) {
                err(format!("save_moves: restart: unknown scene {}", r.scene));
            }
            if let Some(h) = r.hour.filter(|h| *h > 23) {
                err(format!(
                    "save_moves: restart: hour {h} is not between 0 and 23"
                ));
            }
            for m in &r.stay {
                if !self.maps.contains_key(m) {
                    err(format!("save_moves: restart: stay: unknown map {m}"));
                }
            }
            for (field, (map, x, y)) in [("to", &r.to), ("inn", &r.inn)] {
                let (x, y) = self.layout.today(r.layout, map, (*x, *y));
                match self.maps.get(map) {
                    None => err(format!("save_moves: restart: {field}: unknown map {map}")),
                    Some(m) if !self.walk_at(|x, y| m.tile_at(x, y), x, y) => err(format!(
                        "save_moves: restart: {field}: {map} ({x}, {y}) is not a walkable tile"
                    )),
                    Some(_) => {}
                }
            }
        }
        if let Some(t) = &art.title {
            for e in t.check(art) {
                err(e);
            }
        }
        if let Some(s) = &art.story {
            for e in s.check(art) {
                err(e);
            }
        }
        for (i, ch) in self.chapters.iter().enumerate() {
            let n = ch.number;
            if n as usize != i + 1 {
                err(format!(
                    "chapters: chapter {n} is number {} in the list; number them 1, 2, 3... in order",
                    i + 1
                ));
            }
            if n == 1 && ch.opening.is_some() {
                err("chapters: chapter 1 has no opening; start.toml opens the game".into());
            }
            if let Some(sc) = ch.opening.as_ref().and_then(|o| o.scene.as_ref())
                && !self.scenes.contains_key(sc)
            {
                err(format!("chapters: chapter {n} plays unknown scene {sc}"));
            }
            for c in &ch.done_when {
                if let Err(e) = self.check_cond(c) {
                    err(format!("chapters: chapter {n}: {e}"));
                }
            }
        }
        self.validate_world(&mut err);
        self.check_walking(&mut err);
        let looks = self
            .appearances
            .iter()
            .map(|a| ("appearance", &a.id, &a.recolor));
        let people = self.npcs.values().map(|n| ("npc", &n.id, &n.recolor));
        let foes = self.enemies.values().map(|e| ("enemy", &e.id, &e.recolor));
        for (what, id, recolor) in looks.chain(people).chain(foes) {
            for (from, to) in recolor {
                if art.palette.index(*from).is_none() || art.palette.index(*to).is_none() {
                    err(format!("{what} {id}: colour keys must be in the palette"));
                }
            }
        }
    }

    /// Biome and night colours no tile shows: a key a biome or a night recolours that no tile
    /// sprite, alternative, decal or edge uses. People never take those colours, so only tiles
    /// count.
    fn biome_warnings(&self, art: &Art) -> Vec<String> {
        let mut used = BTreeSet::new();
        for t in &self.tiles {
            let names = std::iter::once(&t.sprite)
                .chain(&t.alt)
                .chain(t.decals.iter().map(|(d, _)| d));
            for sp in names.filter_map(|n| art.sprite(n)) {
                used.extend(
                    sp.frames
                        .iter()
                        .flat_map(|f| f.pixels.iter().flatten().copied()),
                );
            }
            used.extend(t.edge.and_then(|k| art.palette.index(k)));
        }
        let mut out = Vec::new();
        for (id, b) in &art.biomes {
            for k in &b.keys {
                if art.palette.index(*k).is_some_and(|i| !used.contains(&i)) {
                    out.push(format!("biome {id}: no tile uses key {k:?}"));
                }
            }
        }
        for ((hour, id), tone) in &art.tones {
            for (i, _) in &tone.keys {
                if !used.contains(i) {
                    let k = art.palette.key_of(*i);
                    out.push(format!("{} {id}: no tile uses key {k:?}", hour.name()));
                }
            }
        }
        out
    }

    /// The widest and the tallest sprite any object tile can show, its alternatives included.
    fn largest_object(&self, art: &Art) -> (usize, usize) {
        let objects = self
            .tiles
            .iter()
            .filter(|t| t.layer == Layer::Object)
            .flat_map(|t| std::iter::once(&t.sprite).chain(&t.alt))
            .filter_map(|name| art.sprite(name))
            .map(|sp| (sp.width, sp.height));
        // A wood's trees reach as far as they can stray: twice that across, as a tree can
        // stand off its cell's middle either way.
        let trees = self
            .tiles
            .iter()
            .filter_map(|t| t.forest.as_ref())
            .flat_map(|f| {
                let across = 2 * (f.shift.unsigned_abs() + f.jitter.0.unsigned_abs()) as usize;
                let down = f
                    .jitter
                    .1
                    .max(f.north_edge.map_or(0, |e| e.1))
                    .unsigned_abs() as usize;
                f.trees
                    .iter()
                    .filter_map(|name| art.sprite(name))
                    .map(move |sp| (sp.width + across, sp.height + down))
            });
        objects
            .chain(trees)
            .fold((0, 0), |(w, h), (sw, sh)| (w.max(sw), h.max(sh)))
    }

    /// Appearance choices that would change nothing on a class's hero sprite: none of the
    /// colours they replace are in it. Every hero sprite should use the same palette keys for
    /// hair, skin and clothes.
    fn appearance_warnings(&self, art: &Art) -> Vec<String> {
        let mut out = Vec::new();
        for cl in &self.classes {
            let name = cl.hero_sprite();
            let Some(sp) = art.sprite(name) else {
                continue;
            };
            let used: BTreeSet<u8> = sp
                .frames
                .iter()
                .flat_map(|f| f.pixels.iter().flatten().copied())
                .collect();
            for a in &self.appearances {
                let shown = a
                    .recolor
                    .iter()
                    .any(|(from, _)| art.palette.index(*from).is_some_and(|i| used.contains(&i)));
                if !a.recolor.is_empty() && !shown {
                    let keys: String = a.recolor.iter().map(|(from, _)| *from).collect();
                    out.push(format!(
                        "class {}: sprite {name} has none of the colours {keys:?} that {} {} \
                         replaces, so that choice changes nothing",
                        cl.id, a.part, a.id
                    ));
                }
            }
        }
        out
    }

    /// Factions and regional events.
    fn validate_world(&self, err: &mut impl FnMut(String)) {
        let in_range = |v: i32| (0..=100).contains(&v);
        let mut owner: BTreeMap<&str, &str> = BTreeMap::new();
        for f in self.factions.values() {
            if !in_range(f.resources) || !in_range(f.strength) {
                err(format!(
                    "faction {}: resources and strength run from 0 to 100",
                    f.id
                ));
            }
            for m in &f.territory {
                if !self.maps.contains_key(m) {
                    err(format!("faction {}: unknown map {m}", f.id));
                }
                if let Some(o) = owner.insert(m, &f.id) {
                    err(format!("faction {}: map {m} already belongs to {o}", f.id));
                }
            }
            for (other, v) in &f.relations {
                if !self.factions.contains_key(other) || other == &f.id {
                    err(format!("faction {}: bad relation to {other}", f.id));
                }
                if !(-100..=100).contains(v) {
                    err(format!("faction {}: relations run from -100 to 100", f.id));
                }
            }
            for e in f.foes.iter().chain(&f.leader_enemy) {
                if !self.enemies.contains_key(e) {
                    err(format!("faction {}: unknown enemy {e}", f.id));
                }
            }
        }
        let mut ids = BTreeSet::new();
        for e in &self.world_events {
            if !ids.insert(&e.id) {
                err(format!("event {} defined twice", e.id));
            }
            if !self.factions.contains_key(&e.faction) {
                err(format!("event {}: unknown faction {}", e.id, e.faction));
            }
            for f in e.resources.keys().chain(e.strength.keys()) {
                if !self.factions.contains_key(f) {
                    err(format!("event {}: unknown faction {f}", e.id));
                }
            }
            if !(0.0..=1.0).contains(&e.chance) || e.days == 0 {
                err(format!(
                    "event {}: chance runs from 0 to 1 and days from 1",
                    e.id
                ));
            }
            if !(0.5..=2.0).contains(&e.encounters) || !(0.5..=2.0).contains(&e.prices) {
                err(format!(
                    "event {}: encounters and prices run from 0.5 to 2",
                    e.id
                ));
            }
            for w in &e.when {
                if let Err(x) = self.check_cond(w) {
                    err(format!("event {}: {x}", e.id));
                }
            }
        }
    }

    /// Whether whoever gives the quest is parked: it can be neither taken nor handed in, so
    /// it is not shown, and waits in the save as it is.
    pub fn quest_parked(&self, quest: &str) -> bool {
        self.quests
            .get(quest)
            .and_then(|q| self.npcs.get(&q.giver))
            .is_some_and(|n| n.parked)
    }

    /// The faction holding a map, if any.
    pub fn faction_of_map(&self, map: &str) -> Option<&FactionDef> {
        self.factions
            .values()
            .find(|f| f.territory.iter().any(|m| m == map))
    }

    /// Whether a line can be said by `who`: the hero, a person, a companion or an enemy.
    fn speaks(&self, who: &str) -> bool {
        who == "hero"
            || self.npcs.contains_key(who)
            || self.companions.contains_key(who)
            || self.enemies.contains_key(who)
    }

    fn check_nodes(&self, nodes: &BTreeMap<String, Node>, art: &Art) -> Vec<String> {
        let mut out = Vec::new();
        for (name, node) in nodes {
            if node.say.is_empty()
                && node.choices.is_empty()
                && node.actions.is_empty()
                && node.go.is_none()
                && node.hold_ms.is_none()
            {
                out.push(format!("node {name} is empty"));
            }
            if let Some(who) = node.speaker.as_deref()
                && !who.is_empty()
                && !self.speaks(who)
            {
                out.push(format!("node {name}: unknown speaker {who}"));
            }
            if let Some(ms) = node.hold_ms
                && (node.frame.is_none()
                    || !node.say.is_empty()
                    || !(1..=HOLD_MAX_MS).contains(&ms))
            {
                out.push(format!(
                    "node {name}: hold_ms holds a frame with no words, for 1 to {HOLD_MAX_MS} ms"
                ));
            }
            if let Some(g) = &node.go
                && !nodes.contains_key(g)
            {
                out.push(format!("node {name} goes to missing node {g}"));
            }
            for w in &node.when {
                if let Err(e) = self.check_cond(w) {
                    out.push(format!("node {name}: {e}"));
                }
            }
            if let Some(f) = &node.frame
                && art.story.as_ref().and_then(|s| s.frame(f)).is_none()
            {
                out.push(format!(
                    "node {name}: unknown frame {f} in assets/story.toml"
                ));
            }
            if node.caption.is_some() && node.frame.is_none() {
                out.push(format!("node {name}: a caption needs a frame to sit on"));
            }
            if node.quiet && node.actions.is_empty() {
                out.push(format!("node {name}: quiet, with no actions to keep quiet"));
            }
            if let Some(e) = node.emote.as_deref()
                && e != "!"
            {
                out.push(format!(
                    "node {name}: emote {e:?} is not one there is; only \"!\""
                ));
            }
            for a in &node.actions {
                if let Err(e) = self.check_action(a, art) {
                    out.push(format!("node {name}: {e}"));
                }
            }
            for ch in &node.choices {
                if let Some(g) = &ch.go
                    && !nodes.contains_key(g)
                {
                    out.push(format!("node {name}: choice goes to missing node {g}"));
                }
                for a in &ch.actions {
                    if let Err(e) = self.check_action(a, art) {
                        out.push(format!("node {name}: {e}"));
                    }
                }
                for w in &ch.when {
                    if let Err(e) = self.check_cond(w) {
                        out.push(format!("node {name}: {e}"));
                    }
                }
            }
        }
        out
    }

    /// Scenes with people walking (`walk:`, `appear:`): they play from one map trigger, on a
    /// drawn map whose cells they can stand on and get to, with nothing in them that opens
    /// a screen or moves the party or the clock, and everyone in them has somewhere to be
    /// afterwards. Nowhere else may people be sent walking.
    fn check_walking(&self, err: &mut impl FnMut(String)) {
        use script::Action as A;
        for n in self.npcs.values() {
            for (node, _) in node_actions(&n.nodes).filter(|(_, a)| walks(a)) {
                err(format!(
                    "npc {}: node {node}: walk and appear play only in a scene",
                    n.id
                ));
            }
        }
        for q in self.quests.values() {
            if q.reward.actions.iter().any(|a| walks(a)) {
                err(format!(
                    "quest {}: walk and appear play only in a scene",
                    q.id
                ));
            }
        }
        // Where each scene is played from: the maps with a trigger for it, and how many
        // other ways there are to play it.
        let mut triggers: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut elsewhere: BTreeMap<String, usize> = BTreeMap::new();
        for m in self.maps.values() {
            for t in &m.def.triggers {
                triggers.entry(&t.scene).or_default().push(&m.def.id);
            }
            for sc in m.def.signs.iter().filter_map(|s| s.scene.as_deref()) {
                *elsewhere.entry(sc.to_string()).or_default() += 1;
            }
        }
        for sc in self
            .items
            .values()
            .filter_map(|i| i.use_effect.as_ref()?.scene.as_ref())
        {
            *elsewhere.entry(sc.clone()).or_default() += 1;
        }
        let openings = self
            .chapters
            .iter()
            .filter_map(|c| c.opening.as_ref()?.scene.as_deref());
        for sc in openings.chain([self.start.scene.as_str()]) {
            *elsewhere.entry(sc.to_string()).or_default() += 1;
        }
        let lists = self
            .npcs
            .values()
            .flat_map(|n| node_actions(&n.nodes).map(|(_, a)| a))
            .chain(
                self.scenes
                    .values()
                    .flat_map(|s| node_actions(&s.nodes).map(|(_, a)| a)),
            )
            .chain(
                self.quests
                    .values()
                    .flat_map(|q| q.reward.actions.iter().map(|a| a.as_str())),
            );
        for a in lists {
            if let Ok(A::Scene(sc)) = script::parse_action(a) {
                *elsewhere.entry(sc).or_default() += 1;
            }
        }
        for s in self.scenes.values().filter(|s| self.scene_walks(&s.id)) {
            let id = &s.id;
            let actions: Vec<(&str, &str, A)> = node_actions(&s.nodes)
                .filter_map(|(node, a)| Some((node, a, script::parse_action(a).ok()?)))
                .collect();
            for (node, text, a) in &actions {
                if matches!(
                    a,
                    A::Battle { .. }
                        | A::Warp(..)
                        | A::Scene(_)
                        | A::Shop(_)
                        | A::Inn(_)
                        | A::Chapel(_)
                        | A::Wake(_)
                        | A::Wait(_)
                        | A::Create(_)
                        | A::EndChapter(_)
                ) {
                    err(format!(
                        "scene {id}: node {node}: {text} is not allowed while people walk"
                    ));
                }
            }
            // Everyone in it needs somewhere to be once it is over.
            let mut actors: Vec<&str> = actions
                .iter()
                .filter_map(|(_, _, a)| match a {
                    A::Appear(n, ..) | A::Walk(n, _) => Some(n.as_str()),
                    _ => None,
                })
                .collect();
            actors.sort_unstable();
            actors.dedup();
            for n in actors.iter().filter(|n| self.npcs.contains_key(**n)) {
                let placed = self
                    .maps
                    .values()
                    .any(|m| m.def.npcs.iter().any(|p| p.npc == *n))
                    || self.npcs[*n].kept_schedule().next().is_some();
                if !placed {
                    err(format!(
                        "scene {id}: {n} has no story spot after the scene; they would vanish"
                    ));
                }
            }
            let maps = triggers.get(id.as_str()).map_or(&[][..], |v| v.as_slice());
            let [map] = maps else {
                err(format!(
                    "scene {id} has walk or appear; it plays only from one map trigger"
                ));
                continue;
            };
            if elsewhere.get(id.as_str()).is_some_and(|&k| k > 0) {
                err(format!(
                    "scene {id} has walk or appear; it plays only from one map trigger"
                ));
            }
            let m = &self.maps[*map];
            if m.def.generator.is_some() {
                err(format!(
                    "scene {id} plays on {map}, a generated floor; people walk only on drawn maps"
                ));
                continue;
            }
            let door = |at: (i32, i32)| m.def.warps.iter().any(|w| w.at == at);
            let ground = |at: (i32, i32)| {
                m.tile_at(at.0, at.1).is_some_and(|t| {
                    let d = self.tile(t);
                    d.walk && d.autotile != Some(Autotile::Roof)
                }) && !door(at)
                    && !m.def.chests.iter().any(|c| c.at == at)
            };
            let inside = |(x, y): (i32, i32)| x >= 0 && y >= 0 && x < m.width && y < m.height;
            // Where each of them starts: where they first appear, else their spot here.
            let mut starts: BTreeMap<&str, (i32, i32)> = BTreeMap::new();
            for (_, _, a) in &actions {
                if let A::Appear(n, x, y) = a {
                    starts.entry(n.as_str()).or_insert((*x, *y));
                }
            }
            for (_, _, a) in &actions {
                let (n, at, appear) = match a {
                    A::Appear(n, x, y) => (n, (*x, *y), true),
                    A::Walk(n, script::Spot::At(x, y)) => (n, (*x, *y), false),
                    A::Walk(n, script::Spot::Front { .. }) => (n, (-1, -1), false),
                    _ => continue,
                };
                let start = starts.get(n.as_str()).copied().or_else(|| {
                    m.def
                        .npcs
                        .iter()
                        .find(|p| &p.npc == n)
                        .map(|p| p.at)
                        .or_else(|| {
                            let d = self.npcs.get(n)?;
                            d.kept_schedule().find(|s| s.map == *map).map(|s| s.at)
                        })
                });
                let Some(start) = start else {
                    err(format!(
                        "scene {id}: {n} walks but never appears and has no spot on {map}"
                    ));
                    continue;
                };
                if at == (-1, -1) {
                    continue;
                }
                let (x, y) = at;
                if !inside(at) {
                    err(format!("scene {id}: cell ({x}, {y}) is outside {map}"));
                } else if !(ground(at) || appear && door(at)) {
                    err(format!(
                        "scene {id}: cell ({x}, {y}) is not walkable on {map}"
                    ));
                } else if !appear && !self.way(m, start, at) {
                    let (x0, y0) = start;
                    err(format!(
                        "scene {id}: walk to ({x}, {y}) has no way from ({x0}, {y0}) on {map}"
                    ));
                }
            }
        }
    }

    /// Whether a person can walk on the map as drawn (no patches, nobody about) from `from`
    /// to `to`: on the ground, off the roofs, past every chest and door.
    fn way(&self, m: &MapData, from: (i32, i32), to: (i32, i32)) -> bool {
        let open = |(x, y): (i32, i32)| {
            m.tile_at(x, y).is_some_and(|t| {
                let d = self.tile(t);
                d.walk && d.autotile != Some(Autotile::Roof)
            }) && !m.def.warps.iter().any(|w| w.at == (x, y))
                && !m.def.chests.iter().any(|c| c.at == (x, y))
        };
        let mut seen = BTreeSet::from([from]);
        let mut queue = std::collections::VecDeque::from([from]);
        while let Some((x, y)) = queue.pop_front() {
            if (x, y) == to {
                return true;
            }
            for next in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                let joined = self.joined(|x, y| m.tile_at(x, y), (x, y), next);
                if joined && (next == to || open(next)) && seen.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        false
    }

    /// Whether people walk in this scene (`walk:` or `appear:`), on the map under it.
    pub fn scene_walks(&self, id: &str) -> bool {
        self.scenes
            .get(id)
            .is_some_and(|s| node_actions(&s.nodes).any(|(_, a)| walks(a)))
    }

    /// Whether the opening scene lets the player make the hero (`create:` actions), so a new
    /// game starts with it rather than with the creator's screens.
    pub fn opening_creates_hero(&self) -> bool {
        self.scenes.get(&self.start.scene).is_some_and(|s| {
            s.nodes.values().any(|n| {
                n.actions
                    .iter()
                    .chain(n.choices.iter().flat_map(|c| &c.actions))
                    .any(|a| a.trim_start().starts_with("create:"))
            })
        })
    }

    pub fn check_cond(&self, text: &str) -> Result<(), String> {
        use script::Cond;
        fn check(c: &Content, cond: &Cond) -> Result<(), String> {
            match cond {
                Cond::Not(inner) => check(c, inner),
                Cond::Any(_, list) => list.iter().try_for_each(|inner| check(c, inner)),
                Cond::Quest(q, _) | Cond::Objective(q, _) if !c.quests.contains_key(q) => {
                    Err(format!("unknown quest {q}"))
                }
                Cond::Item(i, _) if !c.items.contains_key(i) => Err(format!("unknown item {i}")),
                Cond::Party(p) if !c.companions.contains_key(p) => {
                    Err(format!("unknown companion {p}"))
                }
                Cond::Place(p) if !c.places.contains_key(p) => Err(format!("unknown place {p}")),
                Cond::Trust(n, _) if !c.npcs.contains_key(n) && !c.companions.contains_key(n) => {
                    Err(format!("unknown npc {n}"))
                }
                Cond::Faction(f, _, _) | Cond::Standing(f, _) if !c.factions.contains_key(f) => {
                    Err(format!("unknown faction {f}"))
                }
                Cond::Event(e) if !c.world_events.iter().any(|w| &w.id == e) => {
                    Err(format!("unknown event {e}"))
                }
                _ => Ok(()),
            }
        }
        check(self, &script::parse_cond(text)?)
    }

    pub fn check_action(&self, text: &str, art: &Art) -> Result<(), String> {
        use script::Action as A;
        match script::parse_action(text)? {
            A::Give(i, _) | A::Take(i, _) if !self.items.contains_key(&i) => {
                Err(format!("unknown item {i}"))
            }
            A::QuestStart(q) | A::QuestDone(q) | A::QuestFail(q)
                if !self.quests.contains_key(&q) =>
            {
                Err(format!("unknown quest {q}"))
            }
            A::ObjectiveDone(q, o) => match self.quests.get(&q) {
                None => Err(format!("unknown quest {q}")),
                Some(qd) if !qd.objectives.iter().any(|x| x.id == o) => {
                    Err(format!("quest {q} has no objective {o}"))
                }
                _ => Ok(()),
            },
            A::Recruit(p) | A::Leave(p) if !self.companions.contains_key(&p) => {
                Err(format!("unknown companion {p}"))
            }
            A::Shop(s) if !self.shops.contains_key(&s) => Err(format!("unknown shop {s}")),
            A::Battle {
                enemies, backdrop, ..
            } => match enemies.iter().find(|e| !self.enemies.contains_key(*e)) {
                Some(e) => Err(format!("unknown enemy {e}")),
                None => match backdrop {
                    Some(b) if art.sprite(&b).is_none() => Err(format!("no backdrop sprite {b}")),
                    _ => Ok(()),
                },
            },
            A::Rune(r) if self.rune(&r).is_none() => Err(format!("unknown rune {r}")),
            A::Codex(l) if !self.lore.contains_key(&l) => Err(format!("unknown lore entry {l}")),
            A::Warp(m, _, _) | A::Respawn(m, _, _) if !self.maps.contains_key(&m) => {
                Err(format!("unknown map {m}"))
            }
            A::Scene(s) if !self.scenes.contains_key(&s) => Err(format!("unknown scene {s}")),
            A::EndChapter(n) if self.chapter(n).is_none() => Err(format!(
                "end_chapter:{n}: no chapter {n} in data/chapters.toml"
            )),
            A::Standing(f, _) if !self.factions.contains_key(&f) => {
                Err(format!("unknown faction {f}"))
            }
            A::EndEvent(e) if !self.world_events.iter().any(|w| w.id == e) => {
                Err(format!("unknown event {e}"))
            }
            A::Appear(n, ..) | A::Walk(n, _) if !self.npcs.contains_key(&n) => {
                Err(format!("unknown npc {n}"))
            }
            A::Trust(n, _) | A::Remember(n, _)
                if !self.npcs.contains_key(&n) && !self.companions.contains_key(&n) =>
            {
                Err(format!("unknown npc {n}"))
            }
            _ => Ok(()),
        }
    }

    fn check_objective(&self, text: &str) -> Result<(), String> {
        let (kind, id) = text
            .split_once(':')
            .ok_or_else(|| format!("bad objective {text:?}"))?;
        let ok = match kind {
            "flag" => true,
            "defeat" => self.enemies.contains_key(id),
            "item" => self.items.contains_key(id),
            "talk" => self.npcs.contains_key(id),
            "visit" => self.maps.contains_key(id),
            "recruit" => self.companions.contains_key(id),
            _ => return Err(format!("bad objective {text:?}")),
        };
        if ok {
            Ok(())
        } else {
            Err(format!("objective {text:?} refers to something unknown"))
        }
    }
}

fn resolve_map(c: &Content, m: MapFile) -> Result<MapData, String> {
    if let Some(g) = &m.generator {
        return Ok(MapData {
            width: g.width,
            height: g.height,
            tiles: Vec::new(),
            sets: Vec::new(),
            def: m,
        });
    }
    let mut legend = BTreeMap::new();
    for (k, v) in &m.legend {
        let mut chars = k.chars();
        let (Some(ch), None) = (chars.next(), chars.next()) else {
            return Err(format!("legend key {k:?} must be one character"));
        };
        let idx = *c
            .tile_index
            .get(v)
            .ok_or_else(|| format!("legend {k:?}: unknown tile {v}"))?;
        legend.insert(ch, idx);
    }
    let rows: Vec<&str> = m
        .grid
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::trim_end)
        .collect();
    let height = rows.len() as i32;
    let width = rows.first().map(|r| r.chars().count()).unwrap_or(0) as i32;
    if width == 0 || height == 0 {
        return Err("grid is empty".into());
    }
    let mut tiles = Vec::with_capacity((width * height) as usize);
    for (y, row) in rows.iter().enumerate() {
        if row.chars().count() as i32 != width {
            return Err(format!(
                "grid row {} has {} tiles, expected {width}",
                y + 1,
                row.chars().count()
            ));
        }
        for (x, ch) in row.chars().enumerate() {
            let t = *legend
                .get(&ch)
                .ok_or_else(|| format!("grid ({x},{y}): {ch:?} is not in the legend"))?;
            tiles.push(c.lay(&m, (x as i32, y as i32), t));
        }
    }
    let sets = m
        .patch_sets
        .iter()
        .map(|set| resolve_set(c, set, &m, width, height))
        .collect::<Result<_, _>>()?;
    Ok(MapData {
        def: m,
        width,
        height,
        tiles,
        sets,
    })
}

/// Every action in a set of dialogue nodes, with the node it is in: the node's own, then
/// its choices'.
fn node_actions(nodes: &BTreeMap<String, Node>) -> impl Iterator<Item = (&str, &str)> {
    nodes.iter().flat_map(|(name, n)| {
        n.actions
            .iter()
            .chain(n.choices.iter().flat_map(|c| &c.actions))
            .map(move |a| (name.as_str(), a.as_str()))
    })
}

/// Whether an action brings someone on or sends them walking.
fn walks(action: &str) -> bool {
    matches!(
        script::parse_action(action),
        Ok(script::Action::Appear(..) | script::Action::Walk(..))
    )
}

/// The cells a patch set changes, each with the tile it takes.
fn resolve_set(
    c: &Content,
    set: &PatchSet,
    map: &MapFile,
    width: i32,
    height: i32,
) -> Result<SetCells, String> {
    let name = &set.id;
    let mut legend = BTreeMap::new();
    for (k, v) in &set.legend {
        let mut chars = k.chars();
        let (Some(ch), None) = (chars.next(), chars.next()) else {
            return Err(format!(
                "patch set {name}: legend key {k:?} must be one character"
            ));
        };
        if ch == ' ' {
            return Err(format!(
                "patch set {name}: a space leaves the map as it is; it has no tile"
            ));
        }
        let idx = *c
            .tile_index
            .get(v)
            .ok_or_else(|| format!("patch set {name}: legend tile {v} unknown"))?;
        legend.insert(ch, idx);
    }
    let mut used = BTreeSet::new();
    let mut cells = Vec::new();
    for (dy, row) in set.rows().iter().enumerate() {
        for (dx, ch) in row.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            let idx = *legend
                .get(&ch)
                .ok_or_else(|| format!("patch set {name}: {ch:?} is not in its legend"))?;
            let at = (set.at.0 + dx as i32, set.at.1 + dy as i32);
            if at.0 < 0 || at.1 < 0 || at.0 >= width || at.1 >= height {
                return Err(format!("patch set {name}: the grid goes outside the map"));
            }
            used.insert(ch);
            cells.push((at, c.lay(map, at, idx)));
        }
    }
    if let Some(k) = legend.keys().find(|k| !used.contains(*k)) {
        return Err(format!("patch set {name}: legend key {k:?} unused"));
    }
    Ok(cells)
}
