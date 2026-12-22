//! Saves in SQLite.
//!
//! One database file holds every slot (0 is the autosave). Each save is a single transaction
//! that replaces the slot's rows, with WAL journaling and full sync, so a crash or a killed
//! process leaves either the old save or the new one, never a mix. The schema is versioned
//! with `PRAGMA user_version` and upgraded by the migrations below, in a transaction. Backups
//! are copies of the whole file made with SQLite's online backup API; if the file fails its
//! integrity check at startup, the newest good backup is restored and the damaged file is kept
//! aside for inspection.

use super::{Recovered, SlotInfo, now};
use crate::content::script::QuestPhase;
use crate::game::state::{BestiaryEntry, NomadVisit, QuestState, SAVE_VERSION};
use crate::game::{Character, Dir, GameState, GameTime};
use crate::rng::Rng;
use crate::world::WorldState;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const AUTOSAVE: i64 = 0;
pub const SLOTS: i64 = 5;
const KEEP_BACKUPS: usize = 5;

/// Schema migrations, in order. Index n upgrades from user_version n to n+1.
const MIGRATIONS: &[&str] = &[
    // 0 -> 1: the first schema.
    r#"
    CREATE TABLE saves (
        slot INTEGER PRIMARY KEY,
        hero TEXT NOT NULL,
        level INTEGER NOT NULL,
        location TEXT NOT NULL,
        play_seconds INTEGER NOT NULL,
        game_minute INTEGER NOT NULL,
        saved_at INTEGER NOT NULL,
        state_version INTEGER NOT NULL,
        seed INTEGER NOT NULL
    );
    CREATE TABLE simulation_state (slot INTEGER PRIMARY KEY, core TEXT NOT NULL);
    CREATE TABLE characters (
        slot INTEGER NOT NULL, position INTEGER NOT NULL, id TEXT NOT NULL, name TEXT NOT NULL,
        class TEXT NOT NULL, sprite TEXT NOT NULL, level INTEGER NOT NULL, xp INTEGER NOT NULL,
        hp INTEGER NOT NULL, mp INTEGER NOT NULL, active_position INTEGER,
        base TEXT NOT NULL, equipment TEXT NOT NULL, statuses TEXT NOT NULL, skills TEXT NOT NULL, recolor TEXT NOT NULL,
        PRIMARY KEY (slot, id)
    );
    CREATE TABLE inventory (slot INTEGER NOT NULL, item TEXT NOT NULL, count INTEGER NOT NULL, PRIMARY KEY (slot, item));
    CREATE TABLE flags (slot INTEGER NOT NULL, flag TEXT NOT NULL, PRIMARY KEY (slot, flag));
    CREATE TABLE quests (slot INTEGER NOT NULL, quest TEXT NOT NULL, phase TEXT, started INTEGER NOT NULL, progress TEXT NOT NULL, PRIMARY KEY (slot, quest));
    CREATE TABLE dungeon_states (slot INTEGER NOT NULL, chest TEXT NOT NULL, PRIMARY KEY (slot, chest));
    CREATE TABLE runes (slot INTEGER NOT NULL, rune TEXT NOT NULL, PRIMARY KEY (slot, rune));
    CREATE TABLE codex_entries (slot INTEGER NOT NULL, entry TEXT NOT NULL, PRIMARY KEY (slot, entry));
    CREATE TABLE bestiary (slot INTEGER NOT NULL, enemy TEXT NOT NULL, data TEXT NOT NULL, PRIMARY KEY (slot, enemy));
    CREATE TABLE world_state (slot INTEGER PRIMARY KEY, data TEXT NOT NULL);
    CREATE TABLE ai_cache (key TEXT PRIMARY KEY, value TEXT NOT NULL, created INTEGER NOT NULL);
    "#,
    // 1 -> 2: the chapter, shown in the list of saves. Older saves are in chapter 1 until
    // `GameState::catch_up_chapters` says otherwise.
    r#"
    ALTER TABLE saves ADD COLUMN chapter INTEGER NOT NULL DEFAULT 1;
    "#,
];

pub fn schema_version() -> i64 {
    MIGRATIONS.len() as i64
}

/// Scalar parts of the state that don't deserve their own table.
#[derive(Serialize, Deserialize)]
struct Core {
    rng: Rng,
    gold: u32,
    map: String,
    x: i32,
    y: i32,
    facing: Dir,
    time: u64,
    steps: u64,
    encounter_meter: f64,
    last_inn: (String, i32, i32),
    #[serde(default = "first_chapter")]
    chapter: u32,
    #[serde(default = "first_chapter")]
    chapter_opened: u32,
    #[serde(default = "first_layout")]
    layout: u32,
    #[serde(default)]
    followed: Option<String>,
    #[serde(default)]
    repel_steps: u32,
    #[serde(default)]
    flag_expiry: BTreeMap<String, u64>,
    #[serde(default)]
    nomad_visit: Option<NomadVisit>,
}

/// Saves written before chapters were tracked.
fn first_chapter() -> u32 {
    1
}

/// Saves written before the maps' layout was counted.
fn first_layout() -> u32 {
    1
}

#[derive(Debug)]
pub enum SaveError {
    Db(rusqlite::Error),
    Data(String),
    TooNew(i64),
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveError::Db(e) => write!(f, "save database error: {e}"),
            SaveError::Data(e) => write!(f, "save data error: {e}"),
            SaveError::TooNew(v) => write!(
                f,
                "these saves come from a newer version of the game (schema {v})"
            ),
        }
    }
}

impl From<rusqlite::Error> for SaveError {
    fn from(e: rusqlite::Error) -> Self {
        SaveError::Db(e)
    }
}

fn json<T: Serialize>(v: &T) -> Result<String, SaveError> {
    serde_json::to_string(v).map_err(|e| SaveError::Data(e.to_string()))
}

fn unjson<T: for<'de> Deserialize<'de>>(s: &str) -> Result<T, SaveError> {
    serde_json::from_str(s).map_err(|e| SaveError::Data(e.to_string()))
}

pub struct Store {
    conn: Connection,
    path: Option<PathBuf>,
    /// Set when a damaged file was replaced by a backup at open time.
    pub recovered: Option<Recovered>,
    last_backup: u64,
}

impl Store {
    /// Open (or create) the save database in a folder, recovering from a backup if needed.
    pub fn open(dir: &Path) -> Result<Store, SaveError> {
        std::fs::create_dir_all(dir.join("backups")).map_err(|e| SaveError::Data(e.to_string()))?;
        let path = dir.join("saves.db");
        let mut recovered = None;
        if path.exists() && !Self::healthy(&path) {
            let aside = dir.join(format!("saves.db.damaged-{}", now()));
            let _ = std::fs::rename(&path, &aside);
            let _ = std::fs::remove_file(dir.join("saves.db-wal"));
            let _ = std::fs::remove_file(dir.join("saves.db-shm"));
            if let Some(b) = Self::backups(dir).into_iter().next_back() {
                std::fs::copy(&b, &path).map_err(|e| SaveError::Data(e.to_string()))?;
                recovered = Some(Recovered {
                    aside: aside.display().to_string(),
                    backup: Some(
                        b.file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default(),
                    ),
                });
            } else {
                recovered = Some(Recovered {
                    aside: aside.display().to_string(),
                    backup: None,
                });
            }
        }
        let conn = Connection::open(&path)?;
        let mut store = Store {
            conn,
            path: Some(path),
            recovered,
            last_backup: 0,
        };
        store.prepare()?;
        Ok(store)
    }

    /// An in-memory store for tests.
    pub fn memory() -> Result<Store, SaveError> {
        let mut store = Store {
            conn: Connection::open_in_memory()?,
            path: None,
            recovered: None,
            last_backup: 0,
        };
        store.prepare()?;
        Ok(store)
    }

    fn healthy(path: &Path) -> bool {
        let Ok(conn) = Connection::open(path) else {
            return false;
        };
        conn.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .map(|s| s == "ok")
            .unwrap_or(false)
    }

    fn backups(dir: &Path) -> Vec<PathBuf> {
        let mut list: Vec<PathBuf> = std::fs::read_dir(dir.join("backups"))
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|e| e == "db"))
                    .collect()
            })
            .unwrap_or_default();
        list.sort();
        list
    }

    fn prepare(&mut self) -> Result<(), SaveError> {
        self.conn.pragma_update(None, "journal_mode", "WAL")?;
        self.conn.pragma_update(None, "synchronous", "FULL")?;
        self.conn.pragma_update(None, "foreign_keys", "ON")?;
        self.migrate()
    }

    pub fn version(&self) -> Result<i64, SaveError> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))?)
    }

    fn migrate(&mut self) -> Result<(), SaveError> {
        let current = self.version()?;
        if current > schema_version() {
            return Err(SaveError::TooNew(current));
        }
        for v in current..schema_version() {
            let tx = self.conn.transaction()?;
            tx.execute_batch(MIGRATIONS[v as usize])?;
            tx.pragma_update(None, "user_version", v + 1)?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<SlotInfo>, SaveError> {
        let mut stmt = self
            .conn
            .prepare("SELECT slot, hero, level, location, play_seconds, game_minute, saved_at, chapter FROM saves ORDER BY slot")?;
        let rows = stmt.query_map([], |r| {
            Ok(SlotInfo {
                slot: r.get(0)?,
                hero: r.get(1)?,
                level: r.get::<_, i64>(2)? as u32,
                location: r.get(3)?,
                play_seconds: r.get::<_, i64>(4)? as u64,
                game_minute: r.get::<_, i64>(5)? as u64,
                saved_at: r.get::<_, i64>(6)? as u64,
                chapter: r.get::<_, i64>(7)? as u32,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// The most recently written slot, for "Continue".
    pub fn latest(&self) -> Result<Option<SlotInfo>, SaveError> {
        Ok(self
            .list()?
            .into_iter()
            .max_by_key(|s| (s.saved_at, s.slot)))
    }

    pub fn save(&mut self, slot: i64, g: &GameState, location: &str) -> Result<(), SaveError> {
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        write_slot(&tx, slot, g, location)?;
        tx.commit()?;
        Ok(())
    }

    pub fn load(&self, slot: i64) -> Result<Option<GameState>, SaveError> {
        read_slot(&self.conn, slot)
    }

    pub fn delete(&mut self, slot: i64) -> Result<(), SaveError> {
        let tx = self.conn.transaction()?;
        clear_slot(&tx, slot)?;
        tx.execute("DELETE FROM saves WHERE slot = ?1", [slot])?;
        tx.commit()?;
        Ok(())
    }

    /// Copy the database to `backups/` (at most every `min_gap` seconds), keeping the newest few.
    pub fn backup(&mut self, min_gap: u64) -> Result<Option<PathBuf>, SaveError> {
        let Some(path) = &self.path else {
            return Ok(None);
        };
        let t = now();
        if t.saturating_sub(self.last_backup) < min_gap {
            return Ok(None);
        }
        let dir = path.parent().unwrap().join("backups");
        let target = dir.join(format!("saves-{t}.db"));
        let mut dst = Connection::open(&target)?;
        {
            let backup = rusqlite::backup::Backup::new(&self.conn, &mut dst)?;
            backup.run_to_completion(64, std::time::Duration::from_millis(0), None)?;
        }
        self.last_backup = t;
        let list = Self::backups(path.parent().unwrap());
        if list.len() > KEEP_BACKUPS {
            for old in &list[..list.len() - KEEP_BACKUPS] {
                let _ = std::fs::remove_file(old);
            }
        }
        Ok(Some(target))
    }

    pub fn cache_get(&self, key: &str) -> Result<Option<String>, SaveError> {
        Ok(self
            .conn
            .query_row("SELECT value FROM ai_cache WHERE key = ?1", [key], |r| {
                r.get(0)
            })
            .optional()?)
    }

    pub fn cache_put(&self, key: &str, value: &str) -> Result<(), SaveError> {
        self.conn.execute(
            "INSERT INTO ai_cache (key, value, created) VALUES (?1, ?2, ?3) ON CONFLICT(key) DO UPDATE SET value = ?2, created = ?3",
            params![key, value, now() as i64],
        )?;
        self.conn.execute(
            "DELETE FROM ai_cache WHERE key NOT IN (SELECT key FROM ai_cache ORDER BY created DESC LIMIT 2000)",
            [],
        )?;
        Ok(())
    }

    #[cfg(test)]
    pub fn conn(&self) -> &Connection {
        &self.conn
    }
}

const SLOT_TABLES: &[&str] = &[
    "simulation_state",
    "characters",
    "inventory",
    "flags",
    "quests",
    "dungeon_states",
    "runes",
    "codex_entries",
    "bestiary",
    "world_state",
];

fn clear_slot(tx: &Transaction, slot: i64) -> Result<(), SaveError> {
    for t in SLOT_TABLES {
        tx.execute(&format!("DELETE FROM {t} WHERE slot = ?1"), [slot])?;
    }
    Ok(())
}

fn write_slot(tx: &Transaction, slot: i64, g: &GameState, location: &str) -> Result<(), SaveError> {
    clear_slot(tx, slot)?;
    tx.execute(
        "INSERT INTO saves (slot, hero, level, location, play_seconds, game_minute, saved_at, state_version, seed, chapter)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT(slot) DO UPDATE SET hero=?2, level=?3, location=?4, play_seconds=?5, game_minute=?6, saved_at=?7, state_version=?8, seed=?9, chapter=?10",
        params![
            slot,
            g.hero().name,
            g.hero().level,
            location,
            g.play_seconds as i64,
            g.time.0 as i64,
            now() as i64,
            g.version,
            g.seed as i64,
            g.chapter
        ],
    )?;
    let core = Core {
        rng: g.rng.clone(),
        gold: g.gold,
        map: g.map.clone(),
        x: g.x,
        y: g.y,
        facing: g.facing,
        time: g.time.0,
        steps: g.steps,
        encounter_meter: g.encounter_meter,
        last_inn: g.last_inn.clone(),
        chapter: g.chapter,
        chapter_opened: g.chapter_opened,
        layout: g.layout,
        followed: g.followed.clone(),
        repel_steps: g.repel_steps,
        flag_expiry: g.flag_expiry.clone(),
        nomad_visit: g.nomad_visit.clone(),
    };
    tx.execute(
        "INSERT INTO simulation_state (slot, core) VALUES (?1, ?2)",
        params![slot, json(&core)?],
    )?;
    for (pos, c) in g.party.iter().enumerate() {
        let active = g.active.iter().position(|a| *a == c.id).map(|p| p as i64);
        tx.execute(
            "INSERT INTO characters (slot, position, id, name, class, sprite, level, xp, hp, mp, active_position, base, equipment, statuses, skills, recolor)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                slot,
                pos as i64,
                c.id,
                c.name,
                c.class,
                c.sprite,
                c.level,
                c.xp as i64,
                c.hp,
                c.mp,
                active,
                json(&c.base)?,
                json(&c.equipment)?,
                json(&c.statuses)?,
                json(&c.skills)?,
                json(&c.recolor)?
            ],
        )?;
    }
    for (item, n) in &g.inventory {
        tx.execute(
            "INSERT INTO inventory (slot, item, count) VALUES (?1, ?2, ?3)",
            params![slot, item, n],
        )?;
    }
    for f in &g.flags {
        tx.execute(
            "INSERT INTO flags (slot, flag) VALUES (?1, ?2)",
            params![slot, f],
        )?;
    }
    for (q, st) in &g.quests {
        let phase = st.phase.map(|p| json(&p)).transpose()?;
        tx.execute(
            "INSERT INTO quests (slot, quest, phase, started, progress) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![slot, q, phase, st.started as i64, json(&st.progress)?],
        )?;
    }
    for c in &g.chests {
        tx.execute(
            "INSERT INTO dungeon_states (slot, chest) VALUES (?1, ?2)",
            params![slot, c],
        )?;
    }
    for r in &g.runes {
        tx.execute(
            "INSERT INTO runes (slot, rune) VALUES (?1, ?2)",
            params![slot, r],
        )?;
    }
    for l in &g.lore {
        tx.execute(
            "INSERT INTO codex_entries (slot, entry) VALUES (?1, ?2)",
            params![slot, l],
        )?;
    }
    for (e, b) in &g.bestiary {
        tx.execute(
            "INSERT INTO bestiary (slot, enemy, data) VALUES (?1, ?2, ?3)",
            params![slot, e, json(b)?],
        )?;
    }
    tx.execute(
        "INSERT INTO world_state (slot, data) VALUES (?1, ?2)",
        params![slot, json(&g.world)?],
    )?;
    Ok(())
}

fn read_slot(conn: &Connection, slot: i64) -> Result<Option<GameState>, SaveError> {
    let head: Option<(i64, i64)> = conn
        .query_row(
            "SELECT state_version, seed FROM saves WHERE slot = ?1",
            [slot],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let Some((version, seed)) = head else {
        return Ok(None);
    };
    if version > i64::from(SAVE_VERSION) {
        return Err(SaveError::TooNew(version));
    }
    let core: Core = unjson(&conn.query_row(
        "SELECT core FROM simulation_state WHERE slot = ?1",
        [slot],
        |r| r.get::<_, String>(0),
    )?)?;

    let mut stmt = conn.prepare(
        "SELECT id, name, class, sprite, level, xp, hp, mp, active_position, base, equipment, statuses, skills, recolor
         FROM characters WHERE slot = ?1 ORDER BY position",
    )?;
    let mut party = Vec::new();
    let mut active: Vec<(i64, String)> = Vec::new();
    let rows = stmt.query_map([slot], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, i64>(4)?,
            r.get::<_, i64>(5)?,
            r.get::<_, i64>(6)?,
            r.get::<_, i64>(7)?,
            r.get::<_, Option<i64>>(8)?,
            r.get::<_, String>(9)?,
            r.get::<_, String>(10)?,
            r.get::<_, String>(11)?,
            r.get::<_, String>(12)?,
            r.get::<_, String>(13)?,
        ))
    })?;
    for row in rows {
        let (
            id,
            name,
            class,
            sprite,
            level,
            xp,
            hp,
            mp,
            apos,
            base,
            equipment,
            statuses,
            skills,
            recolor,
        ) = row?;
        if let Some(p) = apos {
            active.push((p, id.clone()));
        }
        party.push(Character {
            id,
            name,
            class,
            sprite,
            recolor: unjson(&recolor)?,
            level: level as u32,
            xp: xp as u64,
            base: unjson(&base)?,
            hp: hp as i32,
            mp: mp as i32,
            equipment: unjson(&equipment)?,
            statuses: unjson(&statuses)?,
            skills: unjson(&skills)?,
        });
    }
    if party.is_empty() {
        return Err(SaveError::Data("the save has no party".into()));
    }
    active.sort();

    let strings = |sql: &str| -> Result<Vec<String>, SaveError> {
        let mut st = conn.prepare(sql)?;
        let v = st
            .query_map([slot], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(v)
    };
    let mut inventory = std::collections::BTreeMap::new();
    {
        let mut st = conn.prepare("SELECT item, count FROM inventory WHERE slot = ?1")?;
        for row in st.query_map([slot], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })? {
            let (i, n) = row?;
            inventory.insert(i, n.clamp(0, 99) as u32);
        }
    }
    let mut quests = std::collections::BTreeMap::new();
    {
        let mut st =
            conn.prepare("SELECT quest, phase, started, progress FROM quests WHERE slot = ?1")?;
        for row in st.query_map([slot], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
            ))
        })? {
            let (q, phase, started, progress) = row?;
            let phase: Option<QuestPhase> = phase.map(|p| unjson(&p)).transpose()?;
            quests.insert(
                q,
                QuestState {
                    phase,
                    progress: unjson(&progress)?,
                    started: started as u64,
                },
            );
        }
    }
    let mut bestiary = std::collections::BTreeMap::new();
    {
        let mut st = conn.prepare("SELECT enemy, data FROM bestiary WHERE slot = ?1")?;
        for row in st.query_map([slot], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })? {
            let (e, d) = row?;
            bestiary.insert(e, unjson::<BestiaryEntry>(&d)?);
        }
    }
    let world: WorldState = conn
        .query_row(
            "SELECT data FROM world_state WHERE slot = ?1",
            [slot],
            |r| r.get::<_, String>(0),
        )
        .optional()?
        .map(|s| unjson(&s))
        .transpose()?
        .unwrap_or_default();
    let play_seconds: i64 = conn.query_row(
        "SELECT play_seconds FROM saves WHERE slot = ?1",
        [slot],
        |r| r.get(0),
    )?;

    Ok(Some(GameState {
        version: SAVE_VERSION,
        seed: seed as u64,
        rng: core.rng,
        party,
        active: active.into_iter().map(|(_, id)| id).collect(),
        inventory,
        gold: core.gold,
        map: core.map,
        x: core.x,
        y: core.y,
        facing: core.facing,
        flags: strings("SELECT flag FROM flags WHERE slot = ?1")?
            .into_iter()
            .collect(),
        quests,
        chests: strings("SELECT chest FROM dungeon_states WHERE slot = ?1")?
            .into_iter()
            .collect(),
        runes: strings("SELECT rune FROM runes WHERE slot = ?1")?
            .into_iter()
            .collect(),
        lore: strings("SELECT entry FROM codex_entries WHERE slot = ?1")?
            .into_iter()
            .collect(),
        bestiary,
        time: GameTime(core.time),
        steps: core.steps,
        encounter_meter: core.encounter_meter,
        last_inn: core.last_inn,
        play_seconds: play_seconds as u64,
        chapter: core.chapter,
        chapter_opened: core.chapter_opened,
        layout: core.layout,
        followed: core.followed,
        repel_steps: core.repel_steps,
        flag_expiry: core.flag_expiry,
        nomad_visit: core.nomad_visit,
        world,
        pending: Vec::new(),
        messages: Vec::new(),
    }))
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
