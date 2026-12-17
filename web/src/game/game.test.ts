import { describe, expect, it } from "vitest";
import demo from "../data/demo-save.json";
import { bfs, FLOOR, generateMap } from "./dungeon";
import {
  claimLedger,
  daySparks,
  emberLevel,
  heroStats,
  loadProfile,
  newProfile,
  pendingLedger,
  saveProfile,
  streak,
  type Store,
} from "./profile";
import { Run } from "./run";
import { parseSave, SaveError, type Save } from "./save";
import { kindFor, planVault } from "./world";

const save = parseSave(demo);

function withActivity(days: [string, number][], generated: string): Save {
  return {
    ...save,
    generated,
    activity: days.map(([day, commits]) => ({
      day,
      commits,
      files: commits,
      tests_passed: 0,
      tests_failed: 0,
      prs_merged: 0,
      issues_closed: 0,
    })),
  };
}

describe("save parsing", () => {
  it("accepts the demo save", () => {
    expect(save.player.name).toBe("Wren");
    expect(save.projects.length).toBeGreaterThan(0);
  });

  it("rejects things that are not saves", () => {
    expect(() => parseSave(null)).toThrow(SaveError);
    expect(() => parseSave({ format: "other" })).toThrow(/not a Code2Quest save/);
    expect(() => parseSave({ ...demo, version: 2 })).toThrow(/newer Code2Quest/);
    expect(() => parseSave({ ...demo, version: "1" })).toThrow(/not supported/);
    expect(() => parseSave({ ...demo, projects: [] })).toThrow(/no projects/);
    expect(() => parseSave({ ...demo, activity: [{ day: "yesterday", commits: 1 }] })).toThrow(/date/);
    expect(() => parseSave({ ...demo, activity: [{ day: "2026-01-01", commits: -3 }] })).toThrow(/number/);
  });

  it("cleans and caps text and numbers", () => {
    const parsed = parseSave({
      ...demo,
      player: { name: "Ada\u0000\u001b[31m Lovelace with a very long name indeed" },
      projects: [{ name: "p", folders: [{ path: "x", functions: [{ name: "f", complexity: 500 }] }] }],
    });
    expect(parsed.player.name).not.toMatch(/[\u0000-\u001f]/);
    expect(parsed.player.name.length).toBeLessThanOrEqual(24);
    expect(parsed.projects[0].folders[0].functions[0].complexity).toBe(99);
  });
});

describe("vault plan", () => {
  it("puts the most complex function at the bottom as the boss", () => {
    const plan = planVault(save.projects[0], 1);
    expect(plan.floors).toHaveLength(3);
    expect(plan.boss.name).toBe("resolve_links");
    expect(plan.floors.flatMap((f) => f.foes).some((f) => f.name === "resolve_links")).toBe(false);
  });

  it("is deterministic for a seed", () => {
    expect(planVault(save.projects[0], 5)).toEqual(planVault(save.projects[0], 5));
  });

  it("still builds a vault from a project with no functions", () => {
    const plan = planVault({ name: "empty", languages: {}, folders: [] }, 3);
    expect(plan.floors.every((f) => f.foes.length > 0)).toBe(true);
    expect(plan.boss.name).toBe("empty_main");
  });

  it("maps complexity to foe kinds", () => {
    expect([kindFor(1), kindFor(5), kindFor(6), kindFor(10), kindFor(11)]).toEqual([
      "mite",
      "mite",
      "looper",
      "looper",
      "knot",
    ]);
  });
});

describe("dungeon", () => {
  it.each([1, 2, 3, 42, 99, 1234])("connects every floor tile (seed %i)", (seed) => {
    for (const arena of [false, true]) {
      const map = generateMap(seed, arena);
      const dist = bfs(map.tiles, map.w, map.h, map.start);
      for (let i = 0; i < map.tiles.length; i++) {
        if (map.tiles[i] === FLOOR) expect(dist[i]).toBeGreaterThanOrEqual(0);
      }
      expect(dist[map.exit.y * map.w + map.exit.x]).toBeGreaterThan(0);
    }
  });

  it("keeps a wall border", () => {
    const map = generateMap(7);
    for (let x = 0; x < map.w; x++) {
      expect(map.tiles[x]).toBe(0);
      expect(map.tiles[(map.h - 1) * map.w + x]).toBe(0);
    }
  });
});

describe("run", () => {
  const plan = planVault(save.projects[0], 11);

  it("places the hero, foes and loot on floor tiles", () => {
    const run = new Run(plan, 11, { maxHp: 24, atk: 3, potions: 1 });
    const { map } = run.floor;
    for (const p of [run.hero, ...run.floor.actors, ...run.floor.items]) {
      expect(map.tiles[p.y * map.w + p.x]).toBe(FLOOR);
    }
    expect(run.floor.actors.length).toBe(plan.floors[0].foes.length);
  });

  it("drinks a tonic only when it helps", () => {
    const run = new Run(plan, 11, { maxHp: 24, atk: 3, potions: 1 });
    expect(run.act({ type: "potion" })).toEqual([{ type: "bump" }]);
    run.hero.hp = 5;
    const events = run.act({ type: "potion" });
    expect(events[0]).toEqual({ type: "potion", healed: 12 });
    expect(run.potions).toBe(0);
  });

  it("does not walk into walls", () => {
    const run = new Run(plan, 11, { maxHp: 24, atk: 3, potions: 0 });
    const { map } = run.floor;
    for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
      if (map.tiles[(run.hero.y + dy) * map.w + run.hero.x + dx] !== FLOOR) {
        const before = { x: run.hero.x, y: run.hero.y, turn: run.turn };
        expect(run.act({ type: "move", dx, dy })).toEqual([{ type: "bump" }]);
        expect({ x: run.hero.x, y: run.hero.y, turn: run.turn }).toEqual(before);
      }
    }
  });

  it("kills a foe by bumping into it", () => {
    const run = new Run(plan, 11, { maxHp: 24, atk: 50, potions: 0 });
    const foe = run.floor.actors[0];
    foe.x = run.hero.x + 1;
    foe.y = run.hero.y;
    run.floor.map.tiles[foe.y * run.floor.map.w + foe.x] = FLOOR;
    const events = run.act({ type: "move", dx: 1, dy: 0 });
    expect(events.map((e) => e.type)).toContain("kill");
    expect(run.floor.actors).not.toContain(foe);
    expect(run.kills).toBe(1);
  });

  it("descends by the stairs and wins by beating the boss", () => {
    const run = new Run(plan, 11, { maxHp: 24, atk: 500, potions: 0 });
    for (let i = 0; i < 2; i++) {
      const stairs = run.floor.stairs!;
      run.hero.x = stairs.x - 1;
      run.hero.y = stairs.y;
      run.floor.map.tiles[stairs.y * run.floor.map.w + stairs.x - 1] = FLOOR;
      run.floor.actors = [];
      expect(run.act({ type: "move", dx: 1, dy: 0 }).map((e) => e.type)).toContain("stairs");
      expect(run.floor.index).toBe(i + 1);
    }
    expect(run.isLastFloor).toBe(true);
    const boss = run.floor.actors.find((a) => a.kind === "boss")!;
    expect(boss.name).toBe("resolve_links");
    run.floor.actors = [boss];
    run.hero.x = boss.x - 1;
    run.hero.y = boss.y;
    const events = run.act({ type: "move", dx: 1, dy: 0 });
    expect(events.map((e) => e.type)).toContain("victory");
    expect(run.state).toBe("won");
  });

  it("ends the run when the hero falls", () => {
    const run = new Run(plan, 11, { maxHp: 1, atk: 0, potions: 0 });
    const foe = run.floor.actors[0];
    foe.awake = true;
    foe.x = run.hero.x + 1;
    foe.y = run.hero.y;
    run.floor.map.tiles[foe.y * run.floor.map.w + foe.x] = FLOOR;
    const events = run.act({ type: "wait" });
    expect(events.map((e) => e.type)).toContain("death");
    expect(run.state).toBe("dead");
    expect(run.act({ type: "wait" })).toEqual([]);
  });

  it("is balanced so upgrades matter (simple bot)", () => {
    // A rough balance check: a hero with a couple of upgrades and walking straight at things should
    // usually clear the vault; a bare hero should not always make it.
    const outcome = (atk: number, maxHp: number, seed: number) => {
      const p = planVault(save.projects[0], seed);
      const run = new Run(p, seed, { maxHp, atk, potions: 2 });
      for (let t = 0; t < 3000 && run.state === "playing"; t++) {
        if (run.hero.hp < run.hero.maxHp / 3 && run.potions > 0) {
          run.act({ type: "potion" });
          continue;
        }
        const { map } = run.floor;
        const target = run.floor.actors.find((a) => a.awake) ?? run.floor.actors[0] ?? run.floor.stairs;
        if (!target) break;
        const dist = bfs(map.tiles, map.w, map.h, target);
        let move = { dx: 0, dy: 0 };
        let best = dist[run.hero.y * map.w + run.hero.x];
        for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
          const d = dist[(run.hero.y + dy) * map.w + run.hero.x + dx];
          if (d >= 0 && d < best) {
            best = d;
            move = { dx, dy };
          }
        }
        run.act(move.dx || move.dy ? { type: "move", ...move } : { type: "wait" });
      }
      return run.state;
    };
    const seeds = Array.from({ length: 20 }, (_, i) => i + 1);
    const wins = (atk: number, maxHp: number) => seeds.filter((s) => outcome(atk, maxHp, s) === "won").length;
    expect(wins(3, 24)).toBeLessThan(10); // a fresh hero needs upgrades
    expect(wins(5, 36)).toBeGreaterThanOrEqual(6); // two of each makes it a fair fight
    expect(wins(8, 54)).toBeGreaterThanOrEqual(16); // fully upgraded should rarely fall
  });
});

describe("rewards", () => {
  it("pays each day once", () => {
    const profile = newProfile("t");
    const first = claimLedger(profile, save);
    expect(first.days).toBeGreaterThan(0);
    expect(profile.sparks).toBe(first.sparks);
    expect(pendingLedger(profile, save).days).toBe(0);
    expect(claimLedger(profile, save).sparks).toBe(0);
  });

  it("counts commits past ten at half value and ignores lines", () => {
    const base = { day: "2026-01-01", files: 0, tests_passed: 0, tests_failed: 0, prs_merged: 0, issues_closed: 0 };
    expect(daySparks({ ...base, commits: 10 })).toBe(30);
    expect(daySparks({ ...base, commits: 20 })).toBe(45);
    expect(daySparks({ ...base, commits: 1, files: 1000 })).toBe(13);
  });

  it("caps banked tonics", () => {
    const profile = newProfile("t");
    claimLedger(profile, save);
    expect(profile.tonics).toBeLessThanOrEqual(5);
  });

  it("keeps the streak over a weekend and drops it after three idle days", () => {
    const fridayToMonday = withActivity([["2026-12-10", 1], ["2026-12-11", 1], ["2026-12-14", 1]], "2026-12-14");
    expect(streak(fridayToMonday)).toBe(3);
    const longBreak = withActivity([["2026-12-01", 1], ["2026-12-05", 1]], "2026-12-05");
    expect(streak(longBreak)).toBe(1);
    expect(streak(withActivity([["2026-12-01", 1]], "2026-12-10"))).toBe(0);
    expect(emberLevel(withActivity([], "2026-12-10"))).toBe(0);
  });

  it("turns upgrades and the campfire into stats", () => {
    const profile = { ...newProfile("t"), blade: 2, ward: 1 };
    const stats = heroStats(profile, withActivity([], "2026-12-10"));
    expect(stats).toEqual({ maxHp: 30, atk: 5 });
  });

  it("survives broken storage", () => {
    const memory = new Map<string, string>();
    const store: Store = { getItem: (k) => memory.get(k) ?? null, setItem: (k, v) => void memory.set(k, v) };
    const profile = { ...newProfile("x"), sparks: 12, blade: 1 };
    saveProfile(store, profile);
    expect(loadProfile(store, "x")).toEqual(profile);
    memory.set("code2quest:v1:profile:x", "{not json");
    expect(loadProfile(store, "x")).toEqual(newProfile("x"));
    memory.set("code2quest:v1:profile:x", JSON.stringify({ sparks: -5, blade: 99 }));
    expect(loadProfile(store, "x")).toMatchObject({ sparks: 0, blade: 5 });
    const broken: Store = {
      getItem: () => {
        throw new Error("denied");
      },
      setItem: () => {
        throw new Error("denied");
      },
    };
    expect(loadProfile(broken, "x")).toEqual(newProfile("x"));
    expect(() => saveProfile(broken, profile)).not.toThrow();
  });
});
