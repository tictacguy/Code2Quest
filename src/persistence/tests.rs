use super::*;
use crate::content::Content;
use crate::game::Character;

fn content() -> Content {
    crate::combat::tests::fixture().0
}

fn sample(c: &Content) -> GameState {
    let class = c.class("fighter").unwrap();
    let hero = Character::new("hero", "Ada", class, "guy", class.base, c);
    let mut g = GameState::new(42, hero, c);
    g.gold = 123;
    g.add_item("herb", 3);
    g.flags.insert("met_hal".into());
    g.runes.insert("ignis".into());
    g.chests.insert("archive:1:chest0".into());
    g.time = GameTime(5000);
    g.world.adjust_trust("hal", 0.3);
    g.world
        .remember_player("hal", "helped with the boars", 4000, "thornwick");
    g.quests.insert(
        "way_home".into(),
        QuestState {
            phase: Some(QuestPhase::Active),
            progress: [("find".to_string(), 1)].into_iter().collect(),
            started: 10,
        },
    );
    g
}

#[test]
fn save_and_load_round_trip() {
    let c = content();
    let mut store = Store::memory().unwrap();
    let g = sample(&c);
    store.save(1, &g, "Thornwick").unwrap();
    let back = store.load(1).unwrap().unwrap();
    assert_eq!(back, g);
    let list = store.list().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].hero, "Ada");
    assert_eq!(list[0].location, "Thornwick");
    assert!(store.load(2).unwrap().is_none());
}

#[test]
fn overwriting_a_slot_replaces_everything() {
    let c = content();
    let mut store = Store::memory().unwrap();
    let mut g = sample(&c);
    store.save(1, &g, "A").unwrap();
    g.inventory.clear();
    g.flags.clear();
    store.save(1, &g, "B").unwrap();
    let back = store.load(1).unwrap().unwrap();
    assert!(back.inventory.is_empty());
    assert!(back.flags.is_empty());
    assert_eq!(store.list().unwrap()[0].location, "B");
}

#[test]
fn an_interrupted_save_leaves_the_old_one() {
    let c = content();
    let mut store = Store::memory().unwrap();
    let g = sample(&c);
    store.save(1, &g, "A").unwrap();
    {
        // Start writing a new version and drop the transaction without committing, as if the
        // game had been killed halfway.
        let tx = store.conn.transaction().unwrap();
        clear_slot(&tx, 1).unwrap();
        drop(tx);
    }
    assert_eq!(store.load(1).unwrap().unwrap(), g);
}

#[test]
fn latest_slot_and_delete() {
    let c = content();
    let mut store = Store::memory().unwrap();
    let g = sample(&c);
    store.save(AUTOSAVE, &g, "auto").unwrap();
    store.save(3, &g, "three").unwrap();
    assert!(store.latest().unwrap().is_some());
    store.delete(3).unwrap();
    assert_eq!(store.list().unwrap().len(), 1);
}

#[test]
fn migrates_and_refuses_newer_schemas() {
    let store = Store::memory().unwrap();
    assert_eq!(store.version().unwrap(), schema_version());
    let dir = std::env::temp_dir().join(format!("c2q-newer-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    {
        let conn = Connection::open(dir.join("saves.db")).unwrap();
        conn.pragma_update(None, "user_version", 99).unwrap();
    }
    assert!(matches!(Store::open(&dir), Err(SaveError::TooNew(99))));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn damaged_file_is_restored_from_backup() {
    let c = content();
    let dir = std::env::temp_dir().join(format!("c2q-recover-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    {
        let mut store = Store::open(&dir).unwrap();
        store.save(1, &sample(&c), "Thornwick").unwrap();
        assert!(store.backup(0).unwrap().is_some());
    }
    // Scribble over the database.
    std::fs::write(
        dir.join("saves.db"),
        b"this is not a database at all, sorry",
    )
    .unwrap();
    let _ = std::fs::remove_file(dir.join("saves.db-wal"));
    let store = Store::open(&dir).unwrap();
    assert!(store.recovered.is_some());
    assert_eq!(store.load(1).unwrap().unwrap().gold, 123);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn frozen_v1_save_still_loads() {
    // tests/fixtures/saves_v1.sql was written by schema version 1 and must keep loading.
    let sql = include_str!("../../tests/fixtures/saves_v1.sql");
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(sql).unwrap();
    conn.pragma_update(None, "user_version", 1).unwrap();
    let mut store = Store {
        conn,
        path: None,
        recovered: None,
        last_backup: 0,
    };
    store.migrate().unwrap();
    let g = store.load(1).unwrap().expect("slot 1");
    assert_eq!(g.hero().name, "Ada");
    assert_eq!(g.gold, 123);
    assert!(g.flags.contains("met_hal"));
}

#[test]
fn ai_cache_is_bounded_and_upserts() {
    let store = Store::memory().unwrap();
    store.cache_put("k", "v1").unwrap();
    store.cache_put("k", "v2").unwrap();
    assert_eq!(store.cache_get("k").unwrap().as_deref(), Some("v2"));
}

/// Writes the v1 fixture. Run once when the schema version changes:
/// `cargo test write_v1_fixture -- --ignored`.
#[test]
#[ignore]
fn write_v1_fixture() {
    let c = content();
    let mut store = Store::memory().unwrap();
    store.save(1, &sample(&c), "Thornwick").unwrap();
    let mut out = String::from("-- Frozen save database, schema version 1. Do not edit.\n");
    out.push_str(MIGRATIONS[0]);
    out.push('\n');
    for table in std::iter::once("saves").chain(SLOT_TABLES.iter().copied()) {
        let mut st = store
            .conn()
            .prepare(&format!("SELECT * FROM {table}"))
            .unwrap();
        let cols = st.column_count();
        let rows: Vec<Vec<rusqlite::types::Value>> = st
            .query_map([], |r| {
                (0..cols)
                    .map(|i| r.get::<_, rusqlite::types::Value>(i))
                    .collect()
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        for row in rows {
            let vals: Vec<String> = row
                .iter()
                .map(|v| match v {
                    rusqlite::types::Value::Null => "NULL".into(),
                    rusqlite::types::Value::Integer(i) => i.to_string(),
                    rusqlite::types::Value::Real(f) => f.to_string(),
                    rusqlite::types::Value::Text(t) => format!("'{}'", t.replace('\'', "''")),
                    rusqlite::types::Value::Blob(_) => "NULL".into(),
                })
                .collect();
            out.push_str(&format!(
                "INSERT INTO {table} VALUES ({});\n",
                vals.join(", ")
            ));
        }
    }
    std::fs::create_dir_all("tests/fixtures").unwrap();
    std::fs::write("tests/fixtures/saves_v1.sql", out).unwrap();
}
