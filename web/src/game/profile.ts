import { migrate, type Migrations } from "./migrate";
import type { ActivityDay, Save } from "./save";

/** Version of the profile kept in local storage. Entries written before versions existed count as 1. */
export const PROFILE_VERSION = 1;
export const PROFILE_MIGRATIONS: Migrations = {};

/** What the player has built up in the game. Kept in localStorage, one per save identity. */
export interface Profile {
  version: number;
  id: string;
  sparks: number;
  blade: number; // attack upgrades bought at the anvil
  ward: number; // health upgrades
  tonics: number; // potions banked from passing tests, taken on the next run
  credited: string[]; // days of activity already turned into rewards
  runs: number;
  wins: number;
  bestFloor: number;
}

export const MAX_UPGRADE = 5;
export const MAX_BANKED_TONICS = 5;
const BASE_HP = 24;
const BASE_ATK = 3;

export function newProfile(id: string): Profile {
  return { version: PROFILE_VERSION, id, sparks: 0, blade: 0, ward: 0, tonics: 0, credited: [], runs: 0, wins: 0, bestFloor: 0 };
}

export function profileId(save: Save): string {
  return `${save.source}:${save.player.name}`;
}

export function upgradeCost(level: number): number {
  return 40 * (level + 1);
}

export interface Ledger {
  days: number;
  commits: number;
  testDays: number;
  sparks: number;
  tonics: number;
}

/**
 * Sparks for one day of real work. Commits past the tenth count half, so spamming tiny commits
 * pays off less than steady work. Lines of code are deliberately not counted.
 */
export function daySparks(day: ActivityDay): number {
  const commits = Math.min(day.commits, 10) + Math.max(0, day.commits - 10) / 2;
  return Math.floor(commits * 3 + Math.min(day.files, 20) / 2 + day.prs_merged * 15 + day.issues_closed * 8);
}

/** Days with green tests (and no red ones) each give a tonic. */
export function dayTonic(day: ActivityDay): boolean {
  return day.tests_passed > 0 && day.tests_failed === 0;
}

/** The rewards still waiting in a save: each day is paid only once per profile. */
export function pendingLedger(profile: Profile, save: Save): Ledger {
  const credited = new Set(profile.credited);
  const ledger: Ledger = { days: 0, commits: 0, testDays: 0, sparks: 0, tonics: 0 };
  for (const day of save.activity) {
    if (credited.has(day.day) || (day.commits === 0 && day.tests_passed === 0 && !day.prs_merged && !day.issues_closed)) {
      continue;
    }
    credited.add(day.day);
    ledger.days++;
    ledger.commits += day.commits;
    ledger.sparks += daySparks(day);
    if (dayTonic(day)) ledger.testDays++;
  }
  ledger.tonics = Math.min(ledger.testDays, MAX_BANKED_TONICS - profile.tonics);
  return ledger;
}

export function claimLedger(profile: Profile, save: Save): Ledger {
  const ledger = pendingLedger(profile, save);
  const credited = new Set(profile.credited);
  for (const day of save.activity) credited.add(day.day);
  profile.credited = [...credited].sort();
  profile.sparks += ledger.sparks;
  profile.tonics += Math.max(0, ledger.tonics);
  return ledger;
}

function dayNumber(day: string): number {
  return Math.floor(Date.parse(`${day}T00:00:00Z`) / 86_400_000);
}

/**
 * Active days in the current streak, measured up to the day the save was made. Up to two days off
 * in a row don't break it, so weekends are free. The streak is over after three idle days.
 */
export function streak(save: Save): number {
  const today = dayNumber(save.generated);
  const active = [
    ...new Set(save.activity.filter((d) => d.commits > 0 || d.tests_passed > 0).map((d) => dayNumber(d.day))),
  ]
    .filter((d) => d <= today)
    .sort((a, b) => b - a);
  if (!active.length || today - active[0] > 2) return 0;
  let count = 1;
  for (let i = 1; i < active.length && active[i - 1] - active[i] <= 3; i++) count++;
  return count;
}

/** The campfire grows with the streak, one level every three active days, up to five. */
export function emberLevel(save: Save): number {
  return Math.min(5, Math.ceil(streak(save) / 3));
}

export function heroStats(profile: Profile, save: Save): { maxHp: number; atk: number } {
  return { maxHp: BASE_HP + profile.ward * 6 + emberLevel(save) * 2, atk: BASE_ATK + profile.blade };
}

const STORAGE_PREFIX = "code2quest:v1:";

export interface Store {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

/** True when this profile was written by a newer game: it is shown but never written back. */
export function isFromNewerGame(profile: Profile): boolean {
  return profile.version > PROFILE_VERSION;
}

function storedVersion(raw: string | null): number {
  try {
    const v = raw ? (JSON.parse(raw) as { version?: unknown }).version : undefined;
    return typeof v === "number" ? v : 1;
  } catch {
    return 1;
  }
}

export function loadProfile(store: Store, id: string): Profile {
  const key = `${STORAGE_PREFIX}profile:${id}`;
  let raw: string | null = null;
  try {
    raw = store.getItem(key);
    if (!raw) return newProfile(id);
    const parsed: unknown = JSON.parse(raw);
    if (typeof parsed !== "object" || parsed === null || Array.isArray(parsed)) throw new Error("not an object");
    const version = storedVersion(raw);
    if (version > PROFILE_VERSION) return { ...newProfile(id), version };
    const data = migrate(parsed as Record<string, unknown>, version, PROFILE_VERSION, PROFILE_MIGRATIONS) as Partial<Profile>;
    const num = (v: unknown, max: number) =>
      typeof v === "number" && Number.isFinite(v) ? Math.max(0, Math.min(Math.floor(v), max)) : 0;
    return {
      ...newProfile(id),
      sparks: num(data.sparks, 1e9),
      blade: num(data.blade, MAX_UPGRADE),
      ward: num(data.ward, MAX_UPGRADE),
      tonics: num(data.tonics, MAX_BANKED_TONICS),
      credited: Array.isArray(data.credited) ? data.credited.filter((d): d is string => typeof d === "string") : [],
      runs: num(data.runs, 1e9),
      wins: num(data.wins, 1e9),
      bestFloor: num(data.bestFloor, 99),
    };
  } catch {
    // Unreadable: keep a copy of what was there before starting over, so nothing is lost for good.
    try {
      if (raw) store.setItem(`${STORAGE_PREFIX}profile-backup:${id}`, raw);
    } catch {
      // storage unavailable
    }
    return newProfile(id);
  }
}

export function saveProfile(store: Store, profile: Profile): void {
  if (isFromNewerGame(profile)) return;
  try {
    const key = `${STORAGE_PREFIX}profile:${profile.id}`;
    // Another tab may have been updated to a newer game in the meantime: never downgrade its data.
    if (storedVersion(store.getItem(key)) > PROFILE_VERSION) return;
    store.setItem(key, JSON.stringify(profile));
  } catch {
    // Storage full or disabled (private mode): the game still plays, it just won't remember.
  }
}

export function loadValue(store: Store, key: string): string | null {
  try {
    return store.getItem(STORAGE_PREFIX + key);
  } catch {
    return null;
  }
}

export function storeValue(store: Store, key: string, value: string): void {
  try {
    store.setItem(STORAGE_PREFIX + key, value);
  } catch {
    // see saveProfile
  }
}
