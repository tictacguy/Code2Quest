-- Frozen save database, schema version 1. Do not edit.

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
    
INSERT INTO saves VALUES (1, 'Ada', 1, 'Thornwick', 0, 5000, 1797550899, 1, 42);
INSERT INTO simulation_state VALUES (1, '{"rng":{"s":[6028924396394679739,7925322864266346087,15431272677639464590,17347515512166312459]},"gold":123,"map":"","x":0,"y":0,"facing":"down","time":5000,"steps":0,"encounter_meter":0.0,"last_inn":["",0,0]}');
INSERT INTO characters VALUES (1, 0, 'hero', 'Ada', 'fighter', 'guy', 1, 0, 58, 18, 0, '{"str":14,"dex":10,"con":12,"int":6,"wis":8,"luk":8}', '{"slots":{"weapon":"sword"}}', '[]', '["bash"]', '[]');
INSERT INTO inventory VALUES (1, 'herb', 3);
INSERT INTO flags VALUES (1, 'met_hal');
INSERT INTO quests VALUES (1, 'way_home', '"active"', 10, '{"find":1}');
INSERT INTO dungeon_states VALUES (1, 'archive:1:chest0');
INSERT INTO runes VALUES (1, 'ignis');
INSERT INTO world_state VALUES (1, '{"reputation":0,"npcs":{"hal":{"met":false,"talks":0,"toward_player":{"friendship":0.0,"trust":0.3,"respect":0.0,"fear":0.0,"rivalry":0.0,"affection":0.0,"hostility":0.0,"loyalty":0.0},"memories":[{"id":1,"minute":4000,"category":"player","text":"helped with the boars","source":"witnessed","confidence":1.0,"importance":0.6,"map":"thornwick"}]}},"next_memory":1}');
