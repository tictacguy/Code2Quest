/**
 * Step-by-step upgrades for stored data. A migration for version n turns raw data of version n
 * into raw data of version n + 1; validation always runs on the result, never on old shapes.
 */
export type Raw = Record<string, unknown>;
export type Migrations = Record<number, (data: Raw) => Raw>;

export class NewerVersionError extends Error {
  constructor(readonly found: number) {
    super(`made by a newer version (${found})`);
  }
}

export function migrate(data: Raw, from: number, to: number, migrations: Migrations): Raw {
  if (!Number.isInteger(from) || from < 1) throw new Error(`unknown version ${String(from)}`);
  if (from > to) throw new NewerVersionError(from);
  let current = data;
  for (let v = from; v < to; v++) {
    const step = migrations[v];
    if (!step) throw new Error(`no upgrade from version ${v}`);
    current = { ...step(current), version: v + 1 };
  }
  return current;
}
