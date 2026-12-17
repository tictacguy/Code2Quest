import { describe, expect, it } from "vitest";
import { migrate, NewerVersionError, type Migrations } from "./migrate";
import { isFromNewerGame, loadProfile, PROFILE_VERSION, saveProfile, type Store } from "./profile";
import { parseSave, SAVE_VERSION, SaveError } from "./save";

const saveFixtures = import.meta.glob<{ default: unknown }>("../data/fixtures/save-v*.json", { eager: true });
const profileFixtures = import.meta.glob<{ default: unknown }>("../data/fixtures/profile-*.json", { eager: true });

function memoryStore(entries: Record<string, string> = {}): Store & { data: Map<string, string> } {
  const data = new Map(Object.entries(entries));
  return { data, getItem: (k) => data.get(k) ?? null, setItem: (k, v) => void data.set(k, v) };
}

describe("migrate", () => {
  const steps: Migrations = {
    1: (d) => ({ ...d, b: 1 }),
    2: (d) => ({ ...d, c: (d.b as number) + 1 }),
  };

  it("applies each step in order and stamps the version", () => {
    expect(migrate({ a: 0, version: 1 }, 1, 3, steps)).toEqual({ a: 0, b: 1, c: 2, version: 3 });
    expect(migrate({ a: 0, version: 3 }, 3, 3, steps)).toEqual({ a: 0, version: 3 });
  });

  it("refuses newer data, unknown versions and gaps", () => {
    expect(() => migrate({}, 4, 3, steps)).toThrow(NewerVersionError);
    expect(() => migrate({}, Number.NaN, 3, steps)).toThrow(/unknown version/);
    expect(() => migrate({}, 1, 3, { 1: (d) => d })).toThrow(/no upgrade from version 2/);
  });
});

describe("save versions", () => {
  it("has a frozen fixture for the current version", () => {
    const versions = Object.keys(saveFixtures).map((f) => Number(f.match(/save-v(\d+)\.json$/)![1]));
    expect(Math.max(...versions)).toBe(SAVE_VERSION);
  });

  it.each(Object.entries(saveFixtures))("still loads %s", (_, mod) => {
    const save = parseSave(mod.default);
    expect(save.version).toBe(SAVE_VERSION);
    expect(save.projects.length).toBeGreaterThan(0);
  });

  it("upgrades an old save through the migrations", () => {
    const v1 = Object.values(saveFixtures)[0].default;
    const save = parseSave(v1, { 1: (d) => ({ ...d, player: { name: "Upgraded" } }) }, 2);
    expect(save.player.name).toBe("Upgraded"); // the step really ran before validation
  });

  it("says so when a save comes from a newer game", () => {
    const newer = { ...(Object.values(saveFixtures)[0].default as object), version: SAVE_VERSION + 1 };
    expect(() => parseSave(newer)).toThrow(SaveError);
    expect(() => parseSave(newer)).toThrow(/newer Code2Quest/);
  });
});

describe("profile versions", () => {
  it.each(Object.entries(profileFixtures))("still loads %s without losing progress", (_, mod) => {
    const stored = mod.default as { id: string; sparks: number; credited: string[] };
    const store = memoryStore({ [`code2quest:v1:profile:${stored.id}`]: JSON.stringify(stored) });
    const profile = loadProfile(store, stored.id);
    expect(profile.version).toBe(PROFILE_VERSION);
    expect(profile.sparks).toBe(stored.sparks);
    expect(profile.credited).toEqual(stored.credited);
  });

  it("never overwrites progress written by a newer game", () => {
    const key = "code2quest:v1:profile:x";
    const newer = JSON.stringify({ version: PROFILE_VERSION + 1, id: "x", sparks: 999, shiny: true });
    const store = memoryStore({ [key]: newer });
    const profile = loadProfile(store, "x");
    expect(isFromNewerGame(profile)).toBe(true);
    profile.sparks = 1;
    saveProfile(store, profile);
    expect(store.data.get(key)).toBe(newer);

    // Same if another tab upgraded while this one was open with an older profile.
    const older = loadProfile(memoryStore(), "x");
    saveProfile(store, older);
    expect(store.data.get(key)).toBe(newer);
  });

  it("keeps a backup of an unreadable entry before starting over", () => {
    const store = memoryStore({ "code2quest:v1:profile:x": "{broken" });
    expect(loadProfile(store, "x").sparks).toBe(0);
    expect(store.data.get("code2quest:v1:profile-backup:x")).toBe("{broken");
  });
});
