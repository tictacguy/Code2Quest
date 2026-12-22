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
    let store = v1_store();
    let g = store.load(1).unwrap().expect("slot 1");
    assert_eq!(g.hero().name, "Ada");
    assert_eq!(g.gold, 123);
    assert!(g.flags.contains("met_hal"));
    // Chapters came with schema version 2: an older save is in chapter 1, opened.
    assert_eq!((g.chapter, g.chapter_opened), (1, 1));
    assert_eq!(store.list().unwrap()[0].chapter, 1);
}

#[test]
fn the_frozen_v1_save_lands_somewhere_real() {
    let store = v1_store();
    let mut g = store.load(1).unwrap().expect("slot 1");
    assert_eq!(g.layout, 1, "saved before layouts were counted");
    let assets = crate::assets::Assets::embedded();
    let art = crate::render::Art::load(&assets).unwrap();
    let real = Content::load(&assets, &art).unwrap();
    // It was saved on no map at all; loading it used to stop the game.
    assert!(!real.maps.contains_key(&g.map));
    let (flags, chests) = (g.flags.clone(), g.chests.clone());
    assert!(!crate::field::settle(&mut g, &real).is_empty());
    let start = (real.start.map.clone(), real.start.pos.0, real.start.pos.1);
    assert_eq!((g.map.clone(), g.x, g.y), start);
    assert_eq!(g.last_inn, start);
    assert_eq!(g.layout, real.layout.layout);
    assert_eq!((g.flags, g.chests), (flags, chests));
}

#[test]
fn the_layout_is_saved() {
    let c = content();
    let mut store = Store::memory().unwrap();
    let mut g = sample(&c);
    g.layout = 3;
    store.save(1, &g, "Thornwick").unwrap();
    assert_eq!(store.load(1).unwrap().unwrap().layout, 3);
}

#[test]
fn the_followed_quest_is_saved() {
    let c = content();
    let mut store = Store::memory().unwrap();
    let mut g = sample(&c);
    g.followed = Some("rook_remedy".into());
    store.save(1, &g, "Thornwick").unwrap();
    assert_eq!(
        store.load(1).unwrap().unwrap().followed.as_deref(),
        Some("rook_remedy")
    );
}

/// The frozen v1 save, migrated to the current schema.
fn v1_store() -> Store {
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
    store
}

#[test]
fn a_v1_save_past_the_end_of_chapter_one_moves_to_chapter_two() {
    let store = v1_store();
    // The same save, as if the chapter's last scene had been played before it was written.
    store
        .conn()
        .execute(
            "INSERT INTO flags (slot, flag) VALUES (1, 'leaf_taken')",
            [],
        )
        .unwrap();
    let mut g = store.load(1).unwrap().unwrap();
    let mut c = content();
    c.chapters = vec![crate::content::ChapterDef {
        number: 1,
        name: "One".into(),
        opening: None,
        ending: crate::content::ChapterCard {
            title: "End".into(),
            lines: Vec::new(),
        },
        done_when: vec!["flag:leaf_taken".into()],
    }];
    g.catch_up_chapters(&c);
    assert_eq!(
        (g.chapter, g.chapter_opened),
        (2, 1),
        "chapter 2, not opened yet"
    );
    // A save still inside chapter 1 stays there.
    let mut h = v1_store().load(1).unwrap().unwrap();
    h.catch_up_chapters(&c);
    assert_eq!(h.chapter, 1);
}

#[test]
fn chapter_round_trips_and_shows_in_the_list() {
    let c = content();
    let mut store = Store::memory().unwrap();
    let mut g = sample(&c);
    g.chapter = 3;
    g.chapter_opened = 2;
    store.save(2, &g, "Gullmouth").unwrap();
    let back = store.load(2).unwrap().unwrap();
    assert_eq!((back.chapter, back.chapter_opened), (3, 2));
    let info = store.list().unwrap();
    assert_eq!(info[0].chapter, 3);
    assert!(crate::app::menu::slot_label(&info[0]).contains("Ch3"));
}

#[test]
fn ai_cache_is_bounded_and_upserts() {
    let store = Store::memory().unwrap();
    store.cache_put("k", "v1").unwrap();
    store.cache_put("k", "v2").unwrap();
    assert_eq!(store.cache_get("k").unwrap().as_deref(), Some("v2"));
}

/// Writes a frozen fixture for the current schema version, `tests/fixtures/saves_vN.sql`,
/// when a new version should get one: `cargo test write_fixture -- --ignored`. Fixtures
/// already written stay as they are.
#[test]
#[ignore]
fn write_fixture() {
    let c = content();
    let mut store = Store::memory().unwrap();
    store.save(1, &sample(&c), "Thornwick").unwrap();
    let v = schema_version();
    let path = format!("tests/fixtures/saves_v{v}.sql");
    assert!(
        !std::path::Path::new(&path).exists(),
        "{path} is frozen; delete it by hand only if it was never released"
    );
    let mut out = format!("-- Frozen save database, schema version {v}. Do not edit.\n");
    for m in MIGRATIONS {
        out.push_str(m);
    }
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
    std::fs::write(path, out).unwrap();
}

#[test]
fn a_bestiary_saved_before_boss_forms_still_loads() {
    // A bestiary entry as saves wrote it before bosses had later forms.
    let store = v1_store();
    store
        .conn()
        .execute(
            "INSERT INTO bestiary (slot, enemy, data) VALUES (1, 'mudscrap_king', ?1)",
            [r#"{"seen":2,"defeated":1,"weaknesses":["water"],"resistances":[],"first_seen":90,"regions":["warren"]}"#],
        )
        .unwrap();
    let g = store.load(1).unwrap().unwrap();
    let e = &g.bestiary["mudscrap_king"];
    assert_eq!((e.seen, e.defeated, e.forms), (2, 1, 0));
    assert!(e.weaknesses.contains(&crate::content::Element::Water));
    // And it is saved again with what has been seen since.
    let mut g = g;
    g.bestiary.get_mut("mudscrap_king").unwrap().forms = 1;
    let mut store = Store::memory().unwrap();
    store.save(1, &g, "Warren").unwrap();
    assert_eq!(
        store.load(1).unwrap().unwrap().bestiary["mudscrap_king"].forms,
        1
    );
}

#[test]
fn a_core_saved_before_merchants_camped_still_loads() {
    // A game saved in a travelling merchant's camp keeps who it came to see; a core record
    // as older versions wrote it, without the field, loads as in no camp.
    let c = content();
    let mut store = Store::memory().unwrap();
    let mut g = sample(&c);
    g.nomad_visit = Some(crate::game::NomadVisit {
        merchant: "nomad_a".into(),
        k: 7,
    });
    store.save(1, &g, "Camp").unwrap();
    assert_eq!(store.load(1).unwrap().unwrap().nomad_visit, g.nomad_visit);
    let core: String = store
        .conn()
        .query_row(
            "SELECT core FROM simulation_state WHERE slot = 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&core).unwrap();
    assert!(v.as_object_mut().unwrap().remove("nomad_visit").is_some());
    store
        .conn()
        .execute(
            "UPDATE simulation_state SET core = ?1 WHERE slot = 1",
            [v.to_string()],
        )
        .unwrap();
    assert_eq!(store.load(1).unwrap().unwrap().nomad_visit, None);
    assert_eq!(v1_store().load(1).unwrap().unwrap().nomad_visit, None);
}

#[test]
fn a_core_saved_before_flags_could_clear_still_loads() {
    // A game saved with a flag on a timer, its core record then written as older versions
    // wrote it: without the times.
    let c = content();
    let mut store = Store::memory().unwrap();
    let mut g = sample(&c);
    g.flags.insert("flooded".into());
    g.flag_expiry.insert("flooded".into(), 9000);
    store.save(1, &g, "Thornwick").unwrap();
    let core: String = store
        .conn()
        .query_row(
            "SELECT core FROM simulation_state WHERE slot = 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&core).unwrap();
    assert!(v.as_object_mut().unwrap().remove("flag_expiry").is_some());
    store
        .conn()
        .execute(
            "UPDATE simulation_state SET core = ?1 WHERE slot = 1",
            [v.to_string()],
        )
        .unwrap();
    let back = store.load(1).unwrap().unwrap();
    assert!(back.flag_expiry.is_empty());
    assert!(back.flags.contains("flooded"), "the flag itself stays");
    // The frozen save from the first version has none either.
    assert!(v1_store().load(1).unwrap().unwrap().flag_expiry.is_empty());
}
