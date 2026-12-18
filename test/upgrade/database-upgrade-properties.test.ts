/**
 * Properties of the Rerail database's upgrade from 0.2.7 (`src/engine/storage/migrations.ts`) over homes drawn as 0.2.7
 * leaves them (`test/support/upgrade/homes.ts`), and of 0.2.7 reading the file after it. A failure names its seed;
 * `RERAIL_UPGRADE_SEEDS=<seed>-<seed>` runs that case alone, and the fuzz workflow runs many more.
 *
 * - No loss: every row of the rule and settings tables reads, by 0.2.7's columns, as it did.
 * - Idempotence: a second open changes no row and no part of the schema.
 * - A crash during the upgrade (a step that fails partway, after the steps before it ran), then an open: the file an
 *   uninterrupted open leaves.
 * - Downgrade: the file keeps 0.2.7's stamp; 0.2.7's DDL runs on it; 0.2.7 writes each of its tables, by its columns
 *   only, as its Drizzle does; and this build opens it again afterwards with those rows.
 */
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it } from "vitest";
import { openRerailDatabase, RERAIL_MIGRATIONS, type Migration } from "../../src/engine/index.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";
import { columns027, emptyDatabase027, filledDatabase027, rowsOf027, RULE_TABLES, type HomeRepository } from "../support/upgrade/homes.js";
import { random, upgradeSeeds, type Random } from "../support/upgrade/random.js";
import { MIGRATIONS_0_2_7, SCHEMA_0_2_7_STATEMENTS, USER_VERSION_0_2_7 } from "../support/upgrade/schema-0.2.7.generated.js";

const folders: string[] = [];
afterEach(() => {
  for (const folder of folders.splice(0)) removeFolderSync(folder);
});

function folder(): string {
  const made = mkdtempSync(join(tmpdir(), "rerail-upgrade-db-"));
  folders.push(made);
  return made;
}

/** The repositories a drawn home knows: one to three, each with one to three checkouts. */
function drawnRepositories(random: Random): HomeRepository[] {
  return Array.from({ length: random.int(1, 3) }, (_, index) => ({
    repositoryKey: random.chance(0.8) ? `remote:github.com/acme/repo-${index}` : `clone:${index}-${random.int(1, 1e6)}`,
    checkouts: Array.from({ length: random.int(1, 3) }, (_, at) => `/work/repo-${index}${at === 0 ? "" : `-wt${at}`}`),
    folders: random.subset(["web", "services/billing", "apps/admin console"], 0.5),
    ruleIds: Array.from({ length: random.int(0, 3) }, (_, at) => `team-rule-${index}-${at}`),
  }));
}

/** A 0.2.7 home's database for `seed`, at a new path. */
function drawnDatabase(seed: number): string {
  const path = join(folder(), "rerail.sqlite");
  emptyDatabase027(path);
  const draw = random(seed);
  filledDatabase027(draw, path, drawnRepositories(draw));
  return path;
}

/** Everything in the file a reader can tell apart: each table's and index's SQL, each row, the stamp; not when steps ran. */
function dump(path: string): Record<string, unknown> {
  const database = new Database(path, { readonly: true });
  try {
    const objects = database.prepare("SELECT type, name, sql FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%' ORDER BY type, name").all() as { type: string; name: string; sql: string | null }[];
    const rows = Object.fromEntries(objects.filter(object => object.type === "table").map(({ name }) => {
      const all = database.prepare(`SELECT * FROM "${name}"`).all() as Record<string, unknown>[];
      const kept = name === "schema_migrations" ? all.map(row => ({ ...row, applied_at: 0 })) : all;
      return [name, kept.map(row => JSON.stringify(row, (_key, value: unknown) => (Buffer.isBuffer(value) ? value.toString("hex") : value))).sort()];
    }));
    return { objects, rows, version: database.pragma("user_version", { simple: true }) };
  } finally {
    database.close();
  }
}

/** Opens `path` as this build's writer does, then closes it. */
function upgraded(path: string, migrations: readonly Migration[] = RERAIL_MIGRATIONS): void {
  openRerailDatabase(path, { migrations }).$client.close();
}

/** A row of each rule table as 0.2.7 writes one next, by its columns only (a copy of one there, under a new key); why each refused one was refused. */
function writeAs027(path: string, seed: number): string[] {
  const database = new Database(path);
  database.pragma("foreign_keys = ON");
  const refused: string[] = [];
  try {
    for (const table of RULE_TABLES) {
      const columns = columns027(table);
      const row = database.prepare(`SELECT ${columns.map(column => `"${column}"`).join(", ")} FROM ${table} LIMIT 1`).get() as Record<string, unknown> | undefined;
      if (row === undefined) continue;
      // The same row under a new key, its foreign keys kept.
      const suffix = `-written-by-0.2.7-${seed}`;
      const keys: Record<string, Record<string, string>> = {
        repositories: { repository_key: `${String(row.repository_key)}${suffix}` },
        checkouts: { checkout_path: `${String(row.checkout_path)}${suffix}` },
        rule_catalog_identities: { rule_id: `${String(row.rule_id)}${suffix}` },
        library_rules: { rule_id: `${String(row.rule_id)}${suffix}` },
        rule_attachments: { source_id: `${String(row.source_id)}${suffix}` },
        rule_settings: { target_id: `${String(row.target_id)}${suffix}` },
        checkout_rule_files: { file_name: `${String(row.file_name)}${suffix}` },
        sessions: { session_id: `${String(row.session_id)}${suffix}` },
      };
      const copy = { ...row, ...keys[table] };
      try {
        database.prepare(`INSERT INTO ${table} (${columns.map(column => `"${column}"`).join(", ")}) VALUES (${columns.map(() => "?").join(", ")})`).run(...columns.map(column => copy[column]));
      } catch (error) {
        refused.push(`${table}: ${error instanceof Error ? error.message : String(error)}`);
      }
    }
  } finally {
    database.close();
  }
  return refused;
}

describe("the database's upgrade from 0.2.7 over drawn homes", () => {
  it.each(upgradeSeeds(30))("keeps every rule and setting row, is idempotent, and leaves a file 0.2.7 still reads and writes (seed %i)", seed => {
    const path = drawnDatabase(seed);
    const before = rowsOf027(path);
    upgraded(path);
    expect(rowsOf027(path), `seed ${seed}: rows 0.2.7 reads`).toEqual(before);
    const once = dump(path);
    upgraded(path);
    expect(dump(path), `seed ${seed}: a second open`).toEqual(once);

    // 0.2.7 opens it: its stamp check, its DDL, its writes.
    const database = new Database(path);
    try {
      expect(database.pragma("user_version", { simple: true }), `seed ${seed}: 0.2.7 refuses a file stamped above ${USER_VERSION_0_2_7}`).toBe(USER_VERSION_0_2_7);
      const failing = SCHEMA_0_2_7_STATEMENTS.flatMap(statement => {
        try {
          database.exec(statement);
          return [];
        } catch (error) {
          return [`${statement.slice(0, 80)}: ${error instanceof Error ? error.message : String(error)}`];
        }
      });
      expect(failing, `seed ${seed}: 0.2.7's DDL on the upgraded file`).toEqual([]);
    } finally {
      database.close();
    }
    expect(writeAs027(path, seed), `seed ${seed}: 0.2.7's writes`).toEqual([]);
    const written = rowsOf027(path);
    upgraded(path);
    expect(rowsOf027(path), `seed ${seed}: this build after 0.2.7 wrote`).toEqual(written);
  });

  it.each(upgradeSeeds(10))("leaves, after an upgrade that fails at any step and an open, the file an uninterrupted upgrade leaves (seed %i)", seed => {
    const clean = drawnDatabase(seed);
    upgraded(clean);
    const expected = dump(clean);
    const differing: string[] = [];
    // Steps recorded by 0.2.7 never run again; inject only at steps the upgrade actually executes.
    for (const step of RERAIL_MIGRATIONS.filter(migration => !MIGRATIONS_0_2_7.includes(migration.id))) {
      const path = drawnDatabase(seed);
      const failing = RERAIL_MIGRATIONS.map(migration => migration.id !== step.id ? migration : {
        ...migration,
        up(database, say) {
          migration.up(database, say);
          throw new Error(`crash after ${migration.id}`);
        },
      } satisfies Migration);
      try {
        upgraded(path, failing);
      } catch (error) {
        // A step 0.2.7 already ran does not run again, so its crash never comes.
        if (!(error instanceof Error) || !error.message.startsWith("crash after ")) throw error;
      }
      upgraded(path);
      const after = dump(path);
      if (JSON.stringify(after) !== JSON.stringify(expected)) differing.push(`a crash after ${step.id}`);
    }
    expect(differing, `seed ${seed}`).toEqual([]);
  });
});
