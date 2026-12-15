import { randomUUID } from "node:crypto";
import { chmodSync, existsSync, readFileSync, statSync } from "node:fs";
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import Database from "better-sqlite3";
import { eq } from "drizzle-orm";
import { drizzle } from "drizzle-orm/better-sqlite3";
import { afterEach, describe, expect, it } from "vitest";
import { LazyReadonlyRerailDatabase, openRerailDatabase, openRerailDatabaseAsIs } from "../../../src/engine/storage/database.js";
import {
  RERAIL_BASELINE_SCHEMA_VERSION,
  RERAIL_MIGRATIONS,
  RERAIL_SCHEMA_VERSION,
  addColumn,
  type Migration,
} from "../../../src/engine/storage/migrations.js";
import { checkoutManifests, checkoutRuleFiles, checkouts, repositories, ruleSettings } from "../../../src/engine/storage/schema.js";
import { listRepositoryRules, loadRuleCatalog } from "../../../src/engine/index.js";
import { RERAIL_SCHEMA_STATEMENTS } from "../../../src/engine/storage/schema-sql.generated.js";
import { RERAIL_BASELINE_SCHEMA_STATEMENTS } from "../../../src/engine/storage/baseline-schema.js";
import { fixturesPath } from "../../support/oracles.js";
import { installPack, uninstallPack } from "../../support/installed-packs.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { runProgram } from "../../support/processes/run-program.js";
import { physicalPath } from "../../../src/engine/catalog/checkout-control.js";

const temporaryDirectories: string[] = [];

afterEach(async () => {
  await Promise.all(temporaryDirectories.splice(0).map(path => removeFolder(path)));
});

async function temporaryDatabase(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-baseline-"));
  temporaryDirectories.push(root);
  return join(root, "home", "rerail.sqlite");
}

/** Every table the generated DDL creates. */
const BASELINE_TABLES = RERAIL_SCHEMA_STATEMENTS
  .map(statement => /^CREATE TABLE IF NOT EXISTS `([^`]+)`/u.exec(statement)?.[1])
  .filter(name => name !== undefined)
  .sort();

interface Stamp {
  tables: string[];
  version: number;
}

function stampOf(path: string): Stamp {
  const database = new Database(path, { readonly: true });
  try {
    const tables = database.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'").pluck().all() as string[];
    return { tables: tables.sort(), version: database.pragma("user_version", { simple: true }) as number };
  } finally {
    database.close();
  }
}

/** Create a current file at `path`, then change it behind the schema. */
function stampedFile(path: string, statements: string): void {
  openRerailDatabase(path).$client.close();
  const database = new Database(path);
  try {
    database.exec(statements);
  } finally {
    database.close();
  }
}

/** The file's bytes with its WAL checkpointed in, so a refused open is seen to leave it untouched. */
function settledBytes(path: string): Buffer {
  const database = new Database(path);
  database.pragma("wal_checkpoint(TRUNCATE)");
  database.close();
  return readFileSync(path);
}

/** The refusal for a file that holds something other than a Rerail database. */
function unreadable(path: string, recorded: string): string {
  return `${path} is not a database this build can open (${recorded}; this build reads schema v${RERAIL_SCHEMA_VERSION}). `
    + "Move the file aside to start fresh.";
}

const newerRefusal = (path: string, version: number): string =>
  `${path} was written by a newer Rerail (schema v${version}); this Rerail supports schema v${RERAIL_SCHEMA_VERSION}. `
  + "Update Rerail to open it, or move the file aside to start fresh.";

/** Expect every open of `path` (writable, read-only, lazy) to be refused with `message`. */
function expectRefused(path: string, message: string): void {
  expect(() => openRerailDatabase(path)).toThrow(new Error(message));
  expect(() => openRerailDatabase(path, { readonly: true })).toThrow(new Error(message));
  const lazy = new LazyReadonlyRerailDatabase(path);
  expect(() => lazy.open()).toThrow(new Error(message));
  lazy.close();
}

describe("the baseline schema", () => {
  it("creates every table on a fresh path, stamps the schema version, and reopens without change", async () => {
    const path = await temporaryDatabase();
    openRerailDatabase(path).$client.close();
    const expected = { tables: BASELINE_TABLES, version: RERAIL_SCHEMA_VERSION };
    expect(stampOf(path)).toEqual(expected);

    openRerailDatabase(path).$client.close();
    expect(stampOf(path)).toEqual(expected);
  });

  it("initialises an existing empty file the same way", async () => {
    const path = await temporaryDatabase();
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, "");
    openRerailDatabase(path).$client.close();
    expect(stampOf(path)).toEqual({ tables: BASELINE_TABLES, version: RERAIL_SCHEMA_VERSION });
  });

  // A later Rerail that only adds tables keeps the schema version, so this build still opens its file.
  it("opens a file a later Rerail extended additively, writable or read-only, and keeps what it added", async () => {
    const path = await temporaryDatabase();
    stampedFile(path, "CREATE TABLE later_feature (id INTEGER PRIMARY KEY); INSERT INTO later_feature VALUES (1);");
    openRerailDatabase(path).$client.close();
    openRerailDatabase(path, { readonly: true }).$client.close();
    expect(stampOf(path)).toEqual({ tables: [...BASELINE_TABLES, "later_feature"].sort(), version: RERAIL_SCHEMA_VERSION });
  });

  it("lets an older Rerail open a database holding checkout_rule_files, cascade checkout and repository deletes, and upgrade from a pre-checkout_rule_files file", async () => {
    const path = await temporaryDatabase();
    const newer = openRerailDatabase(path);
    try {
      expect(newer.$client.pragma("user_version", { simple: true })).toBe(RERAIL_SCHEMA_VERSION);
      for (const key of ["remote:example/kept", "remote:example/dropped"]) {
        newer.insert(repositories).values({ repositoryKey: key, displayName: key, createdAt: 1, updatedAt: 1 }).run();
      }
      newer.insert(checkouts).values([
        { checkoutPath: "/kept/main", repositoryKey: "remote:example/kept", cloneId: "c1", accepted: true, main: true, createdAt: 1, lastSeenAt: 1 },
        { checkoutPath: "/kept/wt", repositoryKey: "remote:example/kept", cloneId: "c1", accepted: true, main: false, createdAt: 2, lastSeenAt: 2 },
        { checkoutPath: "/dropped/main", repositoryKey: "remote:example/dropped", cloneId: "c2", accepted: true, main: true, createdAt: 3, lastSeenAt: 3 },
      ]).run();
      const doc = { kind: "json" as const, text: '{"format":"rerail.policy/v1","id":"r1"}' };
      newer.insert(checkoutRuleFiles).values([
        { checkoutPath: "/kept/main", fileName: "r1.json", ruleId: "r1", document: doc, payloadHash: "sha256:1", recordedAt: 1 },
        { checkoutPath: "/kept/wt", fileName: "r2.json", ruleId: "r2", document: doc, payloadHash: "sha256:2", recordedAt: 2 },
        { checkoutPath: "/dropped/main", fileName: "r3.json", ruleId: "r3", document: doc, payloadHash: "sha256:3", recordedAt: 3 },
      ]).run();
      newer.insert(checkoutManifests).values([
        { checkoutPath: "/kept/main", coreRange: ">=0.4.0", recordedAt: 1 },
        { checkoutPath: "/kept/wt", coreRange: ">=0.4.0", recordedAt: 2 },
        { checkoutPath: "/dropped/main", coreRange: ">=0.4.0", recordedAt: 3 },
      ]).run();
    } finally {
      newer.$client.close();
    }

    // An older Rerail opens the file with PRAGMA foreign_keys = ON and knows nothing about checkout_rule_files or checkout_manifests:
    // its schema floor matches, its tables read and write normally, and deleting a checkout or repository cascades cleanly.
    const olderStatements = RERAIL_SCHEMA_STATEMENTS.filter(statement => !statement.includes("checkout_rule_files") && !statement.includes("checkout_manifests"));
    const older = openRerailDatabase(path);
    try {
      for (const statement of olderStatements) older.$client.exec(statement);
      older.insert(ruleSettings).values({ ownerKind: "repository", ownerId: "remote:example/kept", targetKind: "pack", targetId: "worktree", mode: "log", updatedAt: 10 }).run();
      older.delete(checkouts).where(eq(checkouts.checkoutPath, "/kept/wt")).run();
      older.delete(repositories).where(eq(repositories.repositoryKey, "remote:example/dropped")).run();
      expect(older.select({ path: checkouts.checkoutPath }).from(checkouts).all()).toEqual([{ path: "/kept/main" }]);
    } finally {
      older.$client.close();
    }
    openRerailDatabaseAsIs(path).$client.close();

    const reopened = openRerailDatabase(path, { readonly: true });
    try {
      expect(reopened.select({ path: checkoutRuleFiles.checkoutPath, ruleId: checkoutRuleFiles.ruleId }).from(checkoutRuleFiles).all())
        .toEqual([{ path: "/kept/main", ruleId: "r1" }]);
      expect(reopened.select({ path: checkoutManifests.checkoutPath, coreRange: checkoutManifests.coreRange }).from(checkoutManifests).all())
        .toEqual([{ path: "/kept/main", coreRange: ">=0.4.0" }]);
    } finally {
      reopened.$client.close();
    }

    // Upgrading an older database that predates checkout_rule_files and checkout_manifests adds both tables cleanly on writable
    // or read-only open without raising user_version, while openRerailDatabaseAsIs refuses without mutating the file.
    const prePath = await temporaryDatabase();
    stampedFile(prePath, "DROP TABLE checkout_rule_files; DROP TABLE checkout_manifests;");
    const beforeUpgrade = settledBytes(prePath);
    expect(() => openRerailDatabaseAsIs(prePath)).toThrow(/checkout_rule_files|checkout_manifests/u);
    expect(readFileSync(prePath)).toEqual(beforeUpgrade);

    const upgraded = openRerailDatabase(prePath, { readonly: true });
    try {
      expect(upgraded.select().from(checkoutRuleFiles).all()).toEqual([]);
      expect(upgraded.select().from(checkoutManifests).all()).toEqual([]);
    } finally {
      upgraded.$client.close();
    }
    expect(stampOf(prePath)).toEqual({ tables: BASELINE_TABLES, version: RERAIL_SCHEMA_VERSION });
  });

  it("refuses a file written by a newer Rerail, writable or read-only, and leaves it untouched", async () => {
    const path = await temporaryDatabase();
    const newer = RERAIL_SCHEMA_VERSION + 1;
    stampedFile(path, `PRAGMA user_version = ${newer}`);
    const before = settledBytes(path);
    expectRefused(path, `${path} was written by a newer Rerail (schema v${newer}); this Rerail supports schema v${RERAIL_SCHEMA_VERSION}. `
      + "Update Rerail to open it, or move the file aside to start fresh.");
    expect(readFileSync(path)).toEqual(before);
  });

  // Only a file with no table and no stamp is new: a stamp alone still says who wrote the file.
  it.each([
    { writer: "a newer Rerail", version: RERAIL_SCHEMA_VERSION + 1, refusal: newerRefusal },
    { writer: "other software", version: -1, refusal: (path: string) => unreadable(path, "no Rerail schema version") },
  ])("refuses a file stamped by $writer that holds no table, writable or read-only, and leaves it untouched", async ({ version, refusal }) => {
    const path = await temporaryDatabase();
    await mkdir(dirname(path), { recursive: true });
    const stamped = new Database(path);
    try {
      stamped.pragma(`user_version = ${version}`);
    } finally {
      stamped.close();
    }
    const before = settledBytes(path);
    expectRefused(path, refusal(path, version));
    expect(readFileSync(path)).toEqual(before);
    expect(stampOf(path)).toEqual({ tables: [], version });
  });

  it("refuses a file that has tables but no Rerail schema version, writable or read-only, and leaves it untouched", async () => {
    for (const version of [0, -1]) {
      const path = await temporaryDatabase();
      stampedFile(path, `PRAGMA user_version = ${version}`);
      const before = settledBytes(path);
      expectRefused(path, unreadable(path, "no Rerail schema version"));
      expect(readFileSync(path)).toEqual(before);
    }
  });

  it("refuses a file that is not SQLite at all with the same message and leaves its bytes and mode untouched", async () => {
    const path = await temporaryDatabase();
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, "plain text, not a database\n".repeat(200));
    chmodSync(path, 0o644);
    // The mode as the platform reports it: Windows keeps no permission bits and reports 0o666 for a writable file.
    const mode = statSync(path).mode;
    const before = readFileSync(path);
    expectRefused(path, unreadable(path, "not an SQLite database"));
    expect(readFileSync(path)).toEqual(before);
    expect(statSync(path).mode).toBe(mode);
  });

  // A file another program wrote keeps its rollback journal and mode: a writable open refuses it before it
  // would switch the journal to WAL or set the file mode a writer owns.
  it("refuses another program's rollback-journal SQLite file, writable or read-only, with its bytes, journal and mode untouched", async () => {
    const path = await temporaryDatabase();
    await mkdir(dirname(path), { recursive: true });
    const other = new Database(path);
    try {
      other.exec("CREATE TABLE notes (body TEXT); INSERT INTO notes VALUES ('kept');");
    } finally {
      other.close();
    }
    chmodSync(path, 0o644);
    const mode = statSync(path).mode;
    const before = readFileSync(path);
    expectRefused(path, unreadable(path, "no Rerail schema version"));
    expect(readFileSync(path)).toEqual(before);
    expect(statSync(path).mode).toBe(mode);
    expect(existsSync(`${path}-wal`)).toBe(false);
    const reopened = new Database(path, { readonly: true });
    try {
      expect(reopened.pragma("journal_mode", { simple: true })).toBe("delete");
    } finally {
      reopened.close();
    }
  });

  it("refuses a rule kind other than code or conversation in the library tables", async () => {
    const path = await temporaryDatabase();
    openRerailDatabase(path).$client.close();
    const database = new Database(path);
    try {
      database.exec(`
        INSERT INTO rule_catalog_identities (rule_id, kind) VALUES ('rule', 'code');
        INSERT INTO library_rules (rule_id, kind, document_json, revision, payload_hash, created_at, updated_at)
        VALUES ('rule', 'code', '{}', 1, 'digest', 0, 0);
      `);
      for (const table of ["library_rules", "rule_catalog_identities"]) {
        // The code rule kind's legacy kind name, the likeliest bad value.
        expect(() => database.exec(`UPDATE ${table} SET kind = 'file'`)).toThrow(`CHECK constraint failed: ${table}_kind`);
      }
      expect(database.prepare("SELECT kind FROM library_rules UNION ALL SELECT kind FROM rule_catalog_identities").pluck().all())
        .toEqual(["code", "code"]);
    } finally {
      database.close();
    }
  });

  it("reads a missing file lazily as nothing yet, and never creates it", async () => {
    const path = await temporaryDatabase();
    const lazy = new LazyReadonlyRerailDatabase(path);
    expect(lazy.open()).toBeUndefined();
    lazy.close();
    expect(() => readFileSync(path)).toThrow();
  });

  it("refuses a file stamped 2, from before the migration baseline, and leaves it untouched", async () => {
    const path = await temporaryDatabase();
    stampedFile(path, "PRAGMA user_version = 2");
    const before = settledBytes(path);
    expectRefused(path, unreadable(path, "schema v2, from a development build before the migration baseline"));
    expect(readFileSync(path)).toEqual(before);
  });

  /** A file 0.1.0-next.1 (main before the migration path) wrote at `path`, stamped 1, holding one session. */
  async function nextOneFile(path: string): Promise<void> {
    await mkdir(dirname(path), { recursive: true });
    const created = new Database(path);
    try {
      created.exec(readFileSync(fixturesPath("host", "database", "stamp-1-schema.sql"), "utf8"));
      created.exec("INSERT INTO sessions (session_id, host, cwd, started_at) VALUES ('kept', 'claude', '/work', 1)");
      created.pragma("user_version = 1");
    } finally {
      created.close();
    }
  }

  // Review of #49 (F1, user decision): 0.1.0-next.1 (main before the migration path) wrote files stamped 1 in the
  // baseline's shape without `schema_migrations`; Rerail adopts them at the baseline. Any other file stamped 1 (such
  // as 0.1.0-next.0's, whose tables differ) is still refused and left as it is.
  // A read-only open of such a file is refused while a step that raises the floor is pending (below), as this build's
  // `audit-origin-sources` is for any file from before it.
  it("adopts a file stamped 1 in 0.1.0-next.1's shape at the baseline, with its rows, in a writer", async () => {
    const path = await temporaryDatabase();
    await nextOneFile(path);
    const database = openRerailDatabase(path);
    try {
      expect(database.$client.prepare("SELECT session_id FROM sessions").pluck().all()).toEqual(["kept"]);
    } finally {
      database.$client.close();
    }
    expect(stampOf(path)).toEqual({ tables: BASELINE_TABLES, version: RERAIL_SCHEMA_VERSION });
    const reader = openRerailDatabase(path, { readonly: true });
    try {
      expect(reader.$client.prepare("SELECT session_id FROM sessions").pluck().all()).toEqual(["kept"]);
    } finally {
      reader.$client.close();
    }
  });

  // Self-review round 15: a read-only consumer adopts through a writable open, which would also run a pending step
  // that raises the floor; that is the writer's, as for a file at the baseline.
  it("leaves adopting a file stamped 1 to the writer while a step that raises the floor is pending", async () => {
    const path = await temporaryDatabase();
    await nextOneFile(path);
    const raising: Migration = { id: "raise-floor", floor: RERAIL_SCHEMA_VERSION + 1, up: () => {} };
    const migrations = [...RERAIL_MIGRATIONS, raising];
    expect(() => openRerailDatabase(path, { readonly: true, migrations })).toThrow(
      /needs upgrading for this Rerail before it can be read, which a command that only reads leaves to Rerail itself\. Start Rerail \(rerail daemon start\) to upgrade it; on a long history that can take a minute, and older Rerail versions cannot open it after\. Steps: .*raise-floor \(raises the floor\)\.$/u,
    );
    expect(stampOf(path).version).toBe(1);
  });

  it("refuses a file stamped 1 in any other shape, and leaves it untouched", async () => {
    const path = await temporaryDatabase();
    // A current file stamped 1 holds `schema_migrations`, which no file stamped 1 was written with.
    stampedFile(path, "PRAGMA user_version = 1");
    const before = settledBytes(path);
    expectRefused(path, unreadable(path, "schema v1 in a shape this build does not know, such as 0.1.0-next.0's"));
    expect(readFileSync(path)).toEqual(before);
  });
});

/** The ids `schema_migrations` records, and whether `rule_settings` has a `note` column. */
function migrationState(path: string): { recorded: string[]; note: boolean; version: number } {
  const database = new Database(path, { readonly: true });
  try {
    return {
      recorded: database.prepare("SELECT id FROM schema_migrations ORDER BY id").pluck().all() as string[],
      note: (database.prepare("SELECT name FROM pragma_table_info('rule_settings')").pluck().all() as string[]).includes("note"),
      version: database.pragma("user_version", { simple: true }) as number,
    };
  } finally {
    database.close();
  }
}

/** This build's own steps, then `extra`: a file the tests below make has run the first already. */
function steps(...extra: Migration[]): Migration[] {
  return [...RERAIL_MIGRATIONS, ...extra];
}

/** The ids a file records once this build's own steps and `noteStep` have run. */
const WITH_NOTE = [...RERAIL_MIGRATIONS.map(migration => migration.id), "add-rule-settings-note"].sort();
const WITHOUT_NOTE = RERAIL_MIGRATIONS.map(migration => migration.id).sort();

/** A step that adds `rule_settings.note`, counting its runs. */
function noteStep(runs: { count: number }, floor?: number): Migration {
  return {
    id: "add-rule-settings-note",
    ...(floor === undefined ? {} : { floor }),
    up(database) {
      runs.count += 1;
      addColumn(database, "rule_settings", "note", "text");
    },
  };
}

const SETTING_ROW = "INSERT INTO rule_settings (owner_kind, owner_id, folder, target_kind, target_id, \"on\", updated_at) VALUES ('repository', 'repo', '', 'rule', 'r', 1, 0)";

/** Every `CHECK (…)` clause of a CREATE TABLE statement, whitespace collapsed. */
function checksOf(statement: string): string[] {
  const checks: string[] = [];
  for (const match of statement.matchAll(/\bCHECK\s*\(/giu)) {
    let depth = 0;
    let end = match.index;
    for (let index = match.index + match[0].length - 1; index < statement.length; index += 1) {
      if (statement[index] === "(") depth += 1;
      if (statement[index] === ")" && --depth === 0) {
        end = index + 1;
        break;
      }
    }
    checks.push(statement.slice(match.index, end).replace(/\s+/gu, " "));
  }
  return checks.sort();
}

/**
 * A database's shape as its readers and writers meet it: each table's columns (as a set: a step appends a column a new
 * file may hold mid-table), CHECK constraints, foreign keys and unique or primary keys (with their columns), and its
 * index statements. Review of #49 (F12): columns and index statements alone missed a constraint a step should change.
 */
function shapeOf(path: string): Record<string, { columns: string[]; checks: string[]; foreignKeys: string[]; keys: string[]; indexes: string[] }> {
  const database = new Database(path, { readonly: true });
  try {
    const tables = database.prepare("SELECT name, sql FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name").all() as { name: string; sql: string }[];
    return Object.fromEntries(tables.map(({ name: table, sql }) => [table, {
      columns: (database.prepare("SELECT name || ' ' || type || ' ' || \"notnull\" || ' ' || ifnull(dflt_value, '') || ' ' || pk FROM pragma_table_info(?)").pluck().all(table) as string[]).sort(),
      checks: checksOf(sql),
      foreignKeys: (database.prepare("SELECT \"table\" || ' ' || \"from\" || ' ' || ifnull(\"to\", '') || ' ' || on_update || ' ' || on_delete FROM pragma_foreign_key_list(?)").pluck().all(table) as string[]).sort(),
      keys: (database.prepare("SELECT origin || ' ' || \"unique\" || ' ' || partial || ' ' || (SELECT group_concat(name, ',') FROM pragma_index_info(il.name)) FROM pragma_index_list(?) AS il WHERE origin <> 'c'").pluck().all(table) as string[]).sort(),
      indexes: (database.prepare("SELECT ifnull(sql, name) FROM sqlite_master WHERE type = 'index' AND tbl_name = ? ORDER BY name").pluck().all(table) as string[]),
    }]));
  } finally {
    database.close();
  }
}

/** A file created at the baseline schema, before any step, holding `statements`. */
async function baselineFile(statements = ""): Promise<string> {
  const path = await temporaryDatabase();
  await mkdir(dirname(path), { recursive: true });
  const created = new Database(path);
  try {
    for (const statement of RERAIL_BASELINE_SCHEMA_STATEMENTS) created.exec(statement);
    created.exec(statements);
    created.pragma(`user_version = ${RERAIL_BASELINE_SCHEMA_VERSION}`);
  } finally {
    created.close();
  }
  return path;
}

describe("the migration path", () => {
  // The guard on every schema change: `schema.ts` and `migrations.ts` must agree. A change to an existing table
  // without a step (or a step that does something else) leaves the migrated file unlike a new one.
  it("brings a file created at the baseline to the shape of a new file", async () => {
    const baseline = await baselineFile();
    openRerailDatabase(baseline).$client.close();
    const fresh = await temporaryDatabase();
    openRerailDatabase(fresh).$client.close();
    expect(shapeOf(baseline)).toEqual(shapeOf(fresh));
    expect(stampOf(baseline)).toEqual(stampOf(fresh));
  });

  // `audits-repository-owner` drops `audits.session_id`'s NOT NULL in place: rebuilding `audits` would cascade its
  // children away, and copying its rows held the open's write lock for 18 s on a 1.5 GB history.
  it("keeps a baseline file's audits and their result pages, and takes an audit with no session after it", async () => {
    const baseline = await baselineFile(`
      INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, revision, rule_revisions_json, rule_provenance_json,
        paths_json, started_at, status, violations_json, failures_json)
        VALUES ('kept', 's1', '/w', 'repository', 'log', 1, '[]', '[]', '[]', 1, 'running', '[{"ruleId":"r","clauseId":"c","path":"a.ts","code":"x"}]', '[]');
      INSERT INTO audit_result_pages (audit_id, page_index, violations_json, failures_json) VALUES ('kept', 0, '[]', '[]');
    `);
    openRerailDatabase(baseline).$client.close();
    const database = new Database(baseline);
    try {
      expect(database.prepare("SELECT audit_id, session_id, repository_id, recorded_by FROM audits").all())
        .toEqual([{ audit_id: "kept", session_id: "s1", repository_id: null, recorded_by: null }]);
      expect(database.prepare("SELECT audit_id, page_index FROM audit_result_pages").all()).toEqual([{ audit_id: "kept", page_index: 0 }]);
      expect(database.prepare("SELECT \"notnull\" FROM pragma_table_info('audits') WHERE name = 'session_id'").pluck().get()).toBe(0);
      expect(database.pragma("integrity_check", { simple: true })).toBe("ok");
      database.prepare(`INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, revision, rule_revisions_json,
        rule_provenance_json, paths_json, started_at, status, violations_json, failures_json, repository_id, recorded_by)
        VALUES ('owned', NULL, '/w', 'ai-output', 'log', 1, '[]', '[]', '[]', 2, 'completed', '[{"ruleId":"r","clauseId":"c","path":"a.ts","code":"x"}]', '[]', 'repo', 's1')`).run();
      expect(database.prepare("SELECT audit_id, session_id, repository_id FROM audit_violations ORDER BY audit_id").all()).toEqual([
        { audit_id: "kept", session_id: "s1", repository_id: null },
        { audit_id: "owned", session_id: null, repository_id: "repo" },
      ]);
    } finally {
      database.close();
    }
  });

  // Review of #49 (F12): the guard sees a constraint a step should have changed, not only columns and indexes.
  it("tells a table whose CHECK differs from a new file's apart", async () => {
    const path = await temporaryDatabase();
    openRerailDatabase(path).$client.close();
    const before = shapeOf(path);
    const changed = new Database(path);
    try {
      changed.exec("CREATE TABLE narrowed (kind text NOT NULL CHECK (kind IN ('a')))");
      changed.exec("DROP TABLE narrowed; CREATE TABLE narrowed (kind text NOT NULL CHECK (kind IN ('a', 'b')))");
    } finally {
      changed.close();
    }
    expect(shapeOf(path).narrowed?.checks).toEqual(["CHECK (kind IN ('a', 'b'))"]);
    expect(Object.values(before).some(table => table.checks.length > 0 || table.foreignKeys.length > 0)).toBe(true);
  });

  // Review of #49 (F16): a table or index the DDL alone adds (no step) is in place before a read-only open reads.
  it("adds a table or index of this build's DDL a file lacks before a read-only open reads it", async () => {
    const path = await temporaryDatabase();
    stampedFile(path, "DROP INDEX sessions_repository_started");
    openRerailDatabase(path, { readonly: true }).$client.close();
    const database = new Database(path, { readonly: true });
    try {
      expect(database.prepare("SELECT name FROM sqlite_master WHERE name = 'sessions_repository_started'").pluck().all()).toEqual(["sessions_repository_started"]);
    } finally {
      database.close();
    }
  });

  it("keeps a baseline file's rule settings and accepts a setting that sets only suppressions or config", async () => {
    const path = await baselineFile(`${SETTING_ROW};
      INSERT INTO rule_settings (owner_kind, owner_id, folder, target_kind, target_id, mode, updated_at) VALUES ('checkout', '/checkout', 'src', 'pack', 'p', 'log', 2)`);
    const database = openRerailDatabase(path);
    try {
      database.insert(ruleSettings).values({ ownerKind: "repository", ownerId: "repo", targetKind: "pack", targetId: "p", suppressions: "ignore", updatedAt: 3 }).run();
      database.insert(ruleSettings).values({ ownerKind: "repository", ownerId: "repo", targetKind: "rule", targetId: "q", config: { option: "type" }, updatedAt: 4 }).run();
      expect(() => database.insert(ruleSettings).values({ ownerKind: "repository", ownerId: "repo", targetKind: "rule", targetId: "empty", updatedAt: 5 }).run())
        .toThrow(/CHECK constraint failed: rule_settings_value/u);
      expect(database.select({
        ownerId: ruleSettings.ownerId,
        folder: ruleSettings.folder,
        targetId: ruleSettings.targetId,
        on: ruleSettings.on,
        mode: ruleSettings.mode,
        suppressions: ruleSettings.suppressions,
        config: ruleSettings.config,
      }).from(ruleSettings).orderBy(ruleSettings.updatedAt).all()).toEqual([
        { ownerId: "repo", folder: "", targetId: "r", on: true, mode: null, suppressions: null, config: null },
        { ownerId: "/checkout", folder: "src", targetId: "p", on: null, mode: "log", suppressions: null, config: null },
        { ownerId: "repo", folder: "", targetId: "p", on: null, mode: null, suppressions: "ignore", config: null },
        { ownerId: "repo", folder: "", targetId: "q", on: null, mode: null, suppressions: null, config: { option: "type" } },
      ]);
    } finally {
      database.$client.close();
    }
    expect(migrationState(path).recorded).toEqual(WITHOUT_NOTE);
  });

  // Review 1, finding 4: a database the migration path's baseline wrote (before rule_settings had suppressions and
  // config_json) read by this build's read-only consumers, such as set-up's summary and the status line's rule count.
  // `audit-origin-sources` raises the floor (#1617), so before this build's daemon or a command that writes has run the
  // steps, such a consumer is told to start Rerail, and the file is left as it was; after, it reads the rules.
  it("tells a read-only consumer of a baseline database to start Rerail first, then lists its rules once a writer has run", async () => {
    const path = await baselineFile(`
      INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES ('repo', 'repo', 0, 0);
      INSERT INTO rule_attachments (repository_key, folder, source_kind, source_id, created_at) VALUES ('repo', '', 'pack', 'complexity', 0);
      INSERT INTO rule_settings (owner_kind, owner_id, folder, target_kind, target_id, "on", updated_at) VALUES ('repository', 'repo', '', 'rule', 'complexity-cyclomatic-python', 0, 0)`);
    const before = settledBytes(path);
    expect(() => openRerailDatabase(path, { readonly: true }))
      .toThrow(/needs upgrading for this Rerail before it can be read, which a command that only reads leaves to Rerail itself\. Start Rerail \(rerail daemon start\) to upgrade it; on a long history that can take a minute, and older Rerail versions cannot open it after\. Steps: .*audit-origin-sources \(raises the floor\).*\.$/u);
    expect(readFileSync(path).equals(before)).toBe(true);
    openRerailDatabase(path).$client.close();
    installPack("complexity");
    const reader = openRerailDatabase(path, { readonly: true });
    try {
      const python = listRepositoryRules(reader, loadRuleCatalog(), "repo").rules.find(rule => rule.document.rule.id === "complexity-cyclomatic-python");
      expect(python).toMatchObject({ on: false, suppressions: "honour", config: null });
    } finally {
      reader.$client.close();
      uninstallPack("complexity");
    }
    expect(stampOf(path).version).toBe(RERAIL_SCHEMA_VERSION);
    expect(shapeOf(path)).toEqual(shapeOf(await (async () => {
      const fresh = await temporaryDatabase();
      openRerailDatabase(fresh).$client.close();
      return fresh;
    })()));
  });

  // Self-review: a reader that cannot write the baseline file used to get it in its old shape, and this build's rules
  // readers then failed on rule_settings columns it lacks. It is refused with the reason instead, and left untouched:
  // since `audit-origin-sources` raises the floor (#1617), that the steps wait for a writer, which says what keeps it
  // from writing the file when it runs.
  it("refuses a read-only open of a baseline database this process cannot upgrade, naming the steps and why", async () => {
    const path = await baselineFile(`
      INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES ('repo', 'repo', 0, 0);
      INSERT INTO rule_settings (owner_kind, owner_id, folder, target_kind, target_id, "on", updated_at) VALUES ('repository', 'repo', '', 'rule', 'complexity-cyclomatic-python', 0, 0)`);
    settledBytes(path);
    const before = readFileSync(path);
    chmodSync(path, 0o400);
    // Read-only as the platform reports it: 0o444 on Windows, which keeps a read-only flag and no permission bits.
    const mode = statSync(path).mode;
    try {
      // Twice: the first refusal must not change the file's mode so that the next reader upgrades it after all.
      for (let attempt = 0; attempt < 2; attempt += 1) {
        expect(() => listRepositoryRules(openRerailDatabase(path, { readonly: true }), loadRuleCatalog(), "repo"))
          .toThrow(/needs upgrading for this Rerail before it can be read, which a command that only reads leaves to Rerail itself\. Start Rerail \(rerail daemon start\) to upgrade it; on a long history that can take a minute, and older Rerail versions cannot open it after\. Steps: .*audit-origin-sources \(raises the floor\).*\.$/u);
        expect(statSync(path).mode).toBe(mode);
      }
    } finally {
      chmodSync(path, 0o600);
    }
    expect(readFileSync(path).equals(before)).toBe(true);
  });

  it("gives an existing file's rule settings an origin column, every row a person's, and keeps lint-config writes", async () => {
    const path = await temporaryDatabase();
    // A file from before the step: rule_settings without `origin`, the step not recorded.
    stampedFile(path, `${SETTING_ROW};
      ALTER TABLE rule_settings DROP COLUMN origin;
      DELETE FROM schema_migrations WHERE id = 'rule-settings-origin'`);
    const database = openRerailDatabase(path);
    try {
      database.insert(ruleSettings).values({ ownerKind: "repository", ownerId: "repo", targetKind: "rule", targetId: "q", on: false, origin: "lint-config", updatedAt: 1 }).run();
      expect(database.select({ targetId: ruleSettings.targetId, on: ruleSettings.on, origin: ruleSettings.origin }).from(ruleSettings).orderBy(ruleSettings.targetId).all()).toEqual([
        { targetId: "q", on: false, origin: "lint-config" },
        { targetId: "r", on: true, origin: null },
      ]);
    } finally {
      database.$client.close();
    }
    expect(migrationState(path).recorded).toEqual(WITHOUT_NOTE);
  });

  it("makes existing queued stops due and preserves deferred probes on upgrade", async () => {
    const path = await baselineFile(`
      CREATE TABLE analysis_scope_releases (id TEXT PRIMARY KEY NOT NULL, directory TEXT NOT NULL);
      INSERT INTO analysis_scope_releases VALUES ('prior-stop', 'checkout');
      CREATE TABLE analysis_scope_release_probes (release_id TEXT NOT NULL, directory TEXT NOT NULL, store TEXT NOT NULL, next_attempt_at INTEGER NOT NULL, PRIMARY KEY(release_id, store));
      INSERT INTO analysis_scope_release_probes VALUES ('older-stop', 'checkout', 'offline.sqlite', 123);
    `);
    const database = openRerailDatabase(path);
    try {
      expect(database.$client.prepare("SELECT * FROM analysis_scope_releases").all())
        .toEqual([{ id: "prior-stop", directory: "checkout", next_attempt_at: 0 }]);
      expect(database.$client.prepare("SELECT * FROM analysis_scope_release_probes").all()).toEqual([
        { release_id: "older-stop", directory: "checkout", store: "offline.sqlite", next_attempt_at: 123, attempts: 0, last_error: null },
      ]);
    } finally { database.$client.close(); }
  });

  it("takes an existing file's checkouts as a person's, and a checkout an older build records after it as no person's", async () => {
    const path = await temporaryDatabase();
    // A file from before the step: checkouts without `accepted` and `accepted_by_person`, the step not recorded.
    stampedFile(path, `
      INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES ('repo', 'repo', 0, 0);
      INSERT INTO checkouts (checkout_path, repository_key, clone_id, created_at, last_seen_at) VALUES ('/before', 'repo', 'a', 0, 0);
      ALTER TABLE checkouts DROP COLUMN accepted;
      ALTER TABLE checkouts DROP COLUMN accepted_by_person;
      DELETE FROM schema_migrations WHERE id = 'checkouts-accepted'`);
    openRerailDatabase(path).$client.close();
    // An older build sharing the file names neither column.
    const older = new Database(path);
    try {
      older.exec("INSERT INTO checkouts (checkout_path, repository_key, clone_id, created_at, last_seen_at) VALUES ('/after', 'repo', 'b', 1, 1)");
      expect(older.prepare("SELECT checkout_path AS path, accepted, accepted_by_person AS byPerson FROM checkouts ORDER BY checkout_path").all()).toEqual([
        { path: "/after", accepted: 0, byPerson: 0 },
        { path: "/before", accepted: 1, byPerson: 1 },
      ]);
    } finally {
      older.close();
    }
  });

  it("approves, at the content it has, every library rule a file held before approvals, and nothing added after", async () => {
    const path = await temporaryDatabase();
    // A file from before the step: library rules, no rule_approvals, the step not recorded.
    stampedFile(path, `
      DROP TABLE rule_approvals;
      DELETE FROM schema_migrations WHERE id = 'rule-approvals';
      INSERT INTO library_rules (rule_id, kind, document_json, revision, payload_hash, created_at, updated_at)
      VALUES ('mine', 'code', '{}', 1, 'sha256:mine', 0, 5);
    `);
    openRerailDatabase(path).$client.close();
    const database = new Database(path);
    try {
      database.exec("INSERT INTO library_rules (rule_id, kind, document_json, revision, payload_hash, created_at, updated_at) VALUES ('later', 'code', '{}', 1, 'sha256:later', 6, 6)");
    } finally {
      database.close();
    }
    openRerailDatabase(path).$client.close();
    const reader = new Database(path, { readonly: true });
    try {
      expect(reader.prepare("SELECT subject_kind, subject_id, digest, approved_at FROM rule_approvals").all())
        .toEqual([{ subject_kind: "rule", subject_id: "mine", digest: "sha256:mine", approved_at: 5 }]);
    } finally {
      reader.close();
    }
  });

  it("switches off, where it is added, the original of each copy still waiting for its first approval, and of no other", async () => {
    const path = await temporaryDatabase();
    // A file from before the step: in repo, `waiting` is a copy of `a` never approved, `stale` a copy of `b` approved
    // before it was made again, `approved` a copy of `c` approved since it was made, which turned `c` off at web and
    // which a person then turned on again; `own` is no copy.
    stampedFile(path, `
      DELETE FROM schema_migrations WHERE id = 'rule-approvals-retired';
      INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES ('repo', 'repo', 0, 0);
      INSERT INTO library_rules (rule_id, kind, document_json, revision, payload_hash, copied_from_rule_id, created_at, updated_at) VALUES
        ('waiting', 'code', '{}', 1, 'sha256:w', 'a', 10, 10), ('stale', 'code', '{}', 1, 'sha256:s', 'b', 10, 10),
        ('approved', 'code', '{}', 1, 'sha256:p', 'c', 10, 10), ('own', 'code', '{}', 1, 'sha256:o', NULL, 10, 10);
      INSERT INTO rule_approvals (subject_kind, subject_id, digest, approved_at) VALUES
        ('rule', 'stale', 'sha256:s', 5), ('rule', 'approved', 'sha256:p', 12), ('rule', 'own', 'sha256:o', 12);
      INSERT INTO rule_attachments (repository_key, folder, source_kind, source_id, created_at) VALUES
        ('repo', 'web', 'library_rule', 'waiting', 10), ('repo', 'api', 'library_rule', 'waiting', 10),
        ('repo', '', 'library_rule', 'stale', 10), ('repo', 'web', 'library_rule', 'approved', 10), ('repo', '', 'library_rule', 'own', 10);
      INSERT INTO rule_settings (owner_kind, owner_id, folder, target_kind, target_id, "on", mode, origin, updated_at) VALUES
        ('repository', 'repo', 'web', 'rule', 'c', 1, NULL, NULL, 13), ('repository', 'repo', 'web', 'rule', 'a', NULL, 'log', 'lint-config', 9);
    `);
    openRerailDatabase(path).$client.close();
    const reader = new Database(path, { readonly: true });
    try {
      // A person's setting: calibrating the lint config never turns the original back on.
      expect(reader.prepare(`SELECT folder, target_id AS targetId, "on", origin FROM rule_settings ORDER BY target_id, folder`).all()).toEqual([
        { folder: "api", targetId: "a", on: 0, origin: null },
        { folder: "web", targetId: "a", on: 0, origin: null },
        { folder: "", targetId: "b", on: 0, origin: null },
        { folder: "web", targetId: "c", on: 1, origin: null },
      ]);
      // The approvals stay, for an older build that shares the file.
      expect(reader.prepare("SELECT count(*) FROM rule_approvals").pluck().get()).toBe(3);
    } finally {
      reader.close();
    }
    expect(migrationState(path).recorded).toEqual(WITHOUT_NOTE);
  });

  it("runs a step an existing file has not run, keeps its rows, records the step, and runs nothing on reopening", async () => {
    const path = await temporaryDatabase();
    stampedFile(path, SETTING_ROW);
    const runs = { count: 0 };
    openRerailDatabase(path, { migrations: steps(noteStep(runs)) }).$client.close();
    openRerailDatabase(path, { migrations: steps(noteStep(runs)) }).$client.close();
    expect(runs.count).toBe(1);
    // An additive step leaves the floor where it was.
    expect(migrationState(path)).toEqual({ recorded: WITH_NOTE, note: true, version: RERAIL_SCHEMA_VERSION });
    const database = new Database(path, { readonly: true });
    try {
      expect(database.prepare("SELECT owner_id, note FROM rule_settings").all()).toEqual([{ owner_id: "repo", note: null }]);
    } finally {
      database.close();
    }
  });

  it("records every step of a new file as run without running one, at the floor they reach", async () => {
    const path = await temporaryDatabase();
    const runs = { count: 0 };
    openRerailDatabase(path, { migrations: steps(noteStep(runs, RERAIL_SCHEMA_VERSION + 1)) }).$client.close();
    expect(runs.count).toBe(0);
    expect(migrationState(path)).toEqual({ recorded: WITH_NOTE, note: false, version: RERAIL_SCHEMA_VERSION + 1 });
  });

  it("raises the floor for a step older builds would misread, so they refuse the file", async () => {
    const path = await temporaryDatabase();
    openRerailDatabase(path).$client.close();
    const raised = RERAIL_SCHEMA_VERSION + 1;
    openRerailDatabase(path, { migrations: steps(noteStep({ count: 0 }, raised)) }).$client.close();
    expect(migrationState(path)).toMatchObject({ note: true, version: raised });
    expectRefused(path, newerRefusal(path, raised));
  });

  it("leaves the file as it was when a step fails", async () => {
    const path = await temporaryDatabase();
    stampedFile(path, SETTING_ROW);
    const before = settledBytes(path);
    const failing: Migration = {
      id: "fails-halfway",
      up(database) {
        addColumn(database, "rule_settings", "note", "text");
        throw new Error("step failed");
      },
    };
    expect(() => openRerailDatabase(path, { migrations: steps(failing) })).toThrow("step failed");
    expect(settledBytes(path)).toEqual(before);
    expect(migrationState(path)).toEqual({ recorded: WITHOUT_NOTE, note: false, version: RERAIL_SCHEMA_VERSION });
  });

  // An older build reads and writes a file a newer build changed additively: Drizzle names every column it reads
  // and writes, and a step it does not know is no business of its own. This build is the older one here.
  it("lets an older build open, read and write a file a newer build migrated additively", async () => {
    const path = await temporaryDatabase();
    stampedFile(path, SETTING_ROW);
    openRerailDatabase(path, { migrations: steps(noteStep({ count: 0 })) }).$client.close();
    const older = openRerailDatabase(path);
    try {
      older.insert(ruleSettings).values({ ownerKind: "checkout", ownerId: "/checkout", targetKind: "pack", targetId: "p", mode: "log", updatedAt: 1 }).run();
      expect(older.select({ ownerId: ruleSettings.ownerId, mode: ruleSettings.mode }).from(ruleSettings).all()).toEqual([
        { ownerId: "repo", mode: null },
        { ownerId: "/checkout", mode: "log" },
      ]);
      expect(older.select().from(ruleSettings).all()).toHaveLength(2);
    } finally {
      older.$client.close();
    }
    openRerailDatabase(path, { readonly: true }).$client.close();
    expect(migrationState(path)).toEqual({ recorded: WITH_NOTE, note: true, version: RERAIL_SCHEMA_VERSION });
  });

  it("adds no column to a table the file does not have yet, which the DDL then creates whole", async () => {
    const path = await temporaryDatabase();
    stampedFile(path, "DROP TABLE rule_settings");
    openRerailDatabase(path, { migrations: steps(noteStep({ count: 0 })) }).$client.close();
    expect(migrationState(path)).toEqual({ recorded: WITH_NOTE, note: false, version: RERAIL_SCHEMA_VERSION });
    const reopened = drizzle(new Database(path, { readonly: true }));
    try {
      expect(reopened.select().from(ruleSettings).all()).toEqual([]);
    } finally {
      reopened.$client.close();
    }
  });

  // A new version's first command may only read (a hook, the status line, set-up's summary) while its readers already
  // query the new shape, so a read-only open runs the steps that keep the floor first.
  it("runs the steps that keep the floor before a read-only open, so its readers see the new shape", async () => {
    const path = await temporaryDatabase();
    stampedFile(path, SETTING_ROW);
    const runs = { count: 0 };
    const reader = openRerailDatabase(path, { readonly: true, migrations: steps(noteStep(runs)) });
    try {
      expect(reader.$client.prepare("SELECT owner_id, note FROM rule_settings").all()).toEqual([{ owner_id: "repo", note: null }]);
      expect(() => reader.$client.exec("DELETE FROM rule_settings")).toThrow(/readonly/u);
    } finally {
      reader.$client.close();
    }
    openRerailDatabase(path, { readonly: true, migrations: steps(noteStep(runs)) }).$client.close();
    expect(runs.count).toBe(1);
    expect(migrationState(path)).toEqual({ recorded: WITH_NOTE, note: true, version: RERAIL_SCHEMA_VERSION });
  });

  // Self-review: a reader that cannot write the file used to get it in its old shape, which this build's readers would
  // fail on; it is refused with the steps and the reason instead, and the file is left as it is.
  // Review of #49 (F5): a step that raises the floor is the writer's; a reader that skipped every step because one
  // raises it would then query a shape the file lacks, so a read-only open says what to do instead.
  it("leaves a step that raises the floor to the writer, also with an additive one pending, and refuses a read-only open of a file it cannot upgrade", async () => {
    for (const pending of [
      [noteStep({ count: 0 }, RERAIL_SCHEMA_VERSION + 1)],
      [noteStep({ count: 0 }), { id: "raise-floor", floor: RERAIL_SCHEMA_VERSION + 1, up: () => {} }],
    ]) {
      const raising = await temporaryDatabase();
      stampedFile(raising, SETTING_ROW);
      const named = pending.map(migration => (migration.floor === undefined ? migration.id : `${migration.id} (raises the floor)`)).join(", ");
      expect(() => openRerailDatabase(raising, { readonly: true, migrations: steps(...pending) })).toThrow(new Error(
        `${raising} needs upgrading for this Rerail before it can be read, which a command that only reads leaves to Rerail itself. `
          + "Start Rerail (rerail daemon start) to upgrade it; on a long history that can take a minute, and older Rerail versions "
          + `cannot open it after. Steps: ${named}.`,
      ));
      expect(migrationState(raising)).toEqual({ recorded: WITHOUT_NOTE, note: false, version: RERAIL_SCHEMA_VERSION });
    }

    const locked = await temporaryDatabase();
    stampedFile(locked, SETTING_ROW);
    settledBytes(locked);
    chmodSync(locked, 0o400);
    const lockedMode = statSync(locked).mode;
    try {
      // Twice: the first refusal must not change the file's mode so that the next reader upgrades it after all.
      for (let attempt = 0; attempt < 2; attempt += 1) {
        expect(() => openRerailDatabase(locked, { readonly: true, migrations: steps(noteStep({ count: 0 })) }))
          .toThrow(/needs this Rerail's schema steps \(add-rule-settings-note\) before it can be read, and this process cannot write it: .+\. Run a rerail command as the file's owner, or make it writable for this user\.$/u);
        expect(statSync(locked).mode).toBe(lockedMode);
      }
    } finally {
      chmodSync(locked, 0o600);
    }
    expect(migrationState(locked)).toEqual({ recorded: WITHOUT_NOTE, note: false, version: RERAIL_SCHEMA_VERSION });
  });

  // Review of #49 (F6): only a reader that may not write the file is told to fix permissions; any other failure of the
  // upgrading open is reported as itself.
  it("reports a failed upgrade before reading as itself, not as permissions", async () => {
    const path = await temporaryDatabase();
    stampedFile(path, SETTING_ROW);
    const failing: Migration = { id: "fails", up: () => { throw new Error("step failed"); } };
    expect(() => openRerailDatabase(path, { readonly: true, migrations: steps(failing) })).toThrow(new Error("step failed"));
    expect(migrationState(path)).toEqual({ recorded: WITHOUT_NOTE, note: false, version: RERAIL_SCHEMA_VERSION });
  });
});

describe("a writer's delete", () => {
  it("leaves nothing of the deleted row in the file once the connection has closed", async () => {
    const path = await temporaryDatabase();
    const secret = `distinctive-${randomUUID()}`;
    const insert = "INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES (?, ?, 0, 0)";
    const written = openRerailDatabase(path);
    written.$client.prepare(insert).run("kept", "kept");
    written.$client.prepare(insert).run("gone", secret);
    written.$client.close();
    expect(readFileSync(path).toString("latin1")).toContain(secret);

    const deleting = openRerailDatabase(path);
    deleting.$client.prepare("DELETE FROM repositories WHERE repository_key = 'gone'").run();
    deleting.$client.close();

    expect(readFileSync(path).toString("latin1")).not.toContain(secret);
  });
});

describe("checkouts-main and sessions-checkout-path migrations", () => {
  function git(cwd: string, ...args: string[]): string {
    return runProgram("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", "-c", "protocol.file.allow=always", ...args], { cwd }).trim();
  }

  it("marks regular repos, submodules, and --separate-git-dir clones as main = 1 and linked worktrees as main = 0", async () => {
    const path = await temporaryDatabase();
    const workspace = physicalPath(dirname(path));
    const subSource = join(workspace, "sub-src");
    await mkdir(subSource, { recursive: true });
    git(subSource, "init", "-q", "-b", "main");
    await writeFile(join(subSource, "sub.txt"), "sub\n");
    git(subSource, "add", ".");
    git(subSource, "commit", "-q", "-m", "sub");

    const mainRepo = join(workspace, "main-repo");
    await mkdir(mainRepo, { recursive: true });
    git(mainRepo, "init", "-q", "-b", "main");
    await writeFile(join(mainRepo, "README.md"), "# main\n");
    git(mainRepo, "add", ".");
    git(mainRepo, "commit", "-q", "-m", "init");
    git(mainRepo, "submodule", "add", "-q", subSource, "vendor/sub");
    git(mainRepo, "commit", "-q", "-m", "add submodule");
    const submodulePath = physicalPath(join(mainRepo, "vendor", "sub"));

    const linkedWt = join(workspace, "linked-wt");
    git(mainRepo, "worktree", "add", "-q", "-b", "wt", linkedWt);

    const separateWork = join(workspace, "separate-work");
    const separateGit = join(workspace, "separate.git");
    git(workspace, "init", "-q", `--separate-git-dir=${separateGit}`, separateWork);

    // Seed pre-migration DB where checkouts-main has not run yet and all rows have main = 0.
    stampedFile(path, `
      DELETE FROM schema_migrations WHERE id IN ('checkouts-main', 'sessions-checkout-path');
      INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES ('repo', 'repo', 0, 0);
      INSERT INTO checkouts (checkout_path, repository_key, clone_id, created_at, last_seen_at, accepted, accepted_by_person, main) VALUES
        ('${physicalPath(mainRepo)}', 'repo', 'c1', 0, 0, 1, 1, 0),
        ('${submodulePath}', 'repo', 'c2', 0, 0, 1, 1, 0),
        ('${physicalPath(separateWork)}', 'repo', 'c3', 0, 0, 1, 1, 0),
        ('${physicalPath(linkedWt)}', 'repo', 'c4', 0, 0, 1, 1, 0);
      INSERT INTO sessions (session_id, host, cwd, repository_id, started_at, checkout_path) VALUES
        ('s-root', 'codex', '${physicalPath(mainRepo)}', 'repo', 1, NULL),
        ('s-sub', 'codex', '${join(physicalPath(mainRepo), "vendor")}', 'repo', 2, NULL),
        ('s-sub2', 'codex', '${join(physicalPath(mainRepo), "vendor")}', 'repo', 3, NULL),
        ('s-wt', 'codex', '${physicalPath(linkedWt)}', 'repo', 4, NULL),
        ('s-unrecorded', 'codex', '${join(workspace, "unrecorded-later")}', 'repo', 5, NULL);
    `);

    openRerailDatabase(path).$client.close();
    const reader = new Database(path, { readonly: true });
    try {
      const mainFlags = Object.fromEntries(
        (reader.prepare("SELECT checkout_path, main FROM checkouts").all() as Array<{ checkout_path: string; main: number }>)
          .map(row => [row.checkout_path, row.main]),
      );
      expect(mainFlags[physicalPath(mainRepo)]).toBe(1);
      expect(mainFlags[submodulePath]).toBe(1);
      expect(mainFlags[physicalPath(separateWork)]).toBe(1);
      expect(mainFlags[physicalPath(linkedWt)]).toBe(0);

      const sessionPaths = Object.fromEntries(
        (reader.prepare("SELECT session_id, checkout_path FROM sessions").all() as Array<{ session_id: string; checkout_path: string | null }>)
          .map(row => [row.session_id, row.checkout_path]),
      );
      expect(sessionPaths["s-root"]).toBe(physicalPath(mainRepo));
      expect(sessionPaths["s-sub"]).toBe(physicalPath(mainRepo));
      expect(sessionPaths["s-sub2"]).toBe(physicalPath(mainRepo));
      expect(sessionPaths["s-wt"]).toBe(physicalPath(linkedWt));
      // Unmatched sessions persist canonical physicalPath(cwd) so sessionInCheckout matches once their checkout is recorded.
      expect(sessionPaths["s-unrecorded"]).toBe(physicalPath(join(workspace, "unrecorded-later")));
    } finally {
      reader.close();
    }
  });

  it("backfills checkouts-bare-main for person-accepted bare-clone worktrees preferring commonDir/HEAD without raising user_version", async () => {
    const path = await temporaryDatabase();
    const workspace = physicalPath(dirname(path));
    const seed = join(workspace, "seed");
    await mkdir(seed, { recursive: true });
    git(seed, "init", "-q", "-b", "main");
    await writeFile(join(seed, "README.md"), "# seed\n");
    git(seed, "add", ".");
    git(seed, "commit", "-q", "-m", "init");

    const bare = join(workspace, "bare.git");
    git(workspace, "clone", "-q", "--bare", seed, bare);
    const bwa = join(workspace, "bwa");
    const bwb = join(workspace, "bwb");
    git(bare, "worktree", "add", "-q", bwa, "main");
    git(bare, "worktree", "add", "-q", "-b", "feature", bwb);

    const autoBare = join(workspace, "auto-bare.git");
    git(workspace, "clone", "-q", "--bare", seed, autoBare);
    const autoWt = join(workspace, "auto-wt");
    git(autoBare, "worktree", "add", "-q", autoWt, "main");

    // Seed pre-migration DB where bwb was created earlier than bwa, and auto-wt was only accepted automatically.
    stampedFile(path, `
      DELETE FROM schema_migrations WHERE id = 'checkouts-bare-main';
      INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES ('bare-repo', 'bare-repo', 0, 0), ('auto-repo', 'auto-repo', 0, 0);
      INSERT INTO checkouts (checkout_path, repository_key, clone_id, created_at, last_seen_at, accepted, accepted_by_person, main) VALUES
        ('${physicalPath(bwb)}', 'bare-repo', 'c-bare', 1, 1, 1, 1, 0),
        ('${physicalPath(bwa)}', 'bare-repo', 'c-bare', 2, 2, 1, 1, 0),
        ('${physicalPath(autoWt)}', 'auto-repo', 'c-auto', 1, 1, 1, 0, 0);
    `);

    openRerailDatabase(path).$client.close();
    const reader = new Database(path, { readonly: true });
    try {
      expect(reader.pragma("user_version", { simple: true })).toBe(RERAIL_SCHEMA_VERSION);
      const mainFlags = Object.fromEntries(
        (reader.prepare("SELECT checkout_path, main FROM checkouts").all() as Array<{ checkout_path: string; main: number }>)
          .map(row => [row.checkout_path, row.main]),
      );
      expect(mainFlags[physicalPath(bwa)]).toBe(1);
      expect(mainFlags[physicalPath(bwb)]).toBe(0);
      // Automatic-only bare worktree must never be promoted.
      expect(mainFlags[physicalPath(autoWt)]).toBe(0);
    } finally {
      reader.close();
    }
  });
});

// #1617: an audit's `origin` says where its change came from. The step widens the column's CHECK in place, in either
// definition a file can hold: the one `audits-origin` added to a file from before origins, which the baseline test above
// migrates, and the one the DDL of a release with origins created a new file with, at the end of the table.
describe("audit-origin-sources migration", () => {
  const NARROW = `CHECK("audits"."origin" IN ('ongoing', 'scan'))`;
  const WIDE = `CHECK("audits"."origin" IN ('ongoing', 'scan', 'agent', 'git', 'rerail', 'unknown', 'none'))`;

  /** A file a release with origins created new, which has not run the step: its audits as `statements` seed them. */
  function releasedFile(path: string, definition: (stored: string) => string, statements = ""): void {
    stampedFile(path, "");
    const database = new Database(path);
    try {
      database.exec("DELETE FROM schema_migrations WHERE id = 'audit-origin-sources'; ALTER TABLE audits DROP COLUMN git_operation");
      const stored = database.prepare("SELECT sql FROM sqlite_schema WHERE type = 'table' AND name = 'audits'").pluck().get() as string;
      const version = database.pragma("schema_version", { simple: true }) as number;
      database.unsafeMode(true);
      database.pragma("writable_schema = ON");
      database.prepare("UPDATE sqlite_schema SET sql = ? WHERE type = 'table' AND name = 'audits'").run(definition(stored));
      database.pragma(`schema_version = ${version + 1}`);
      database.pragma("writable_schema = RESET");
      database.unsafeMode(false);
      database.pragma(`user_version = ${RERAIL_BASELINE_SCHEMA_VERSION}`);
      database.exec(statements);
    } finally {
      database.close();
    }
  }

  const audit = (id: string, origin: string): string => `INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, origin, revision,
    rule_revisions_json, rule_provenance_json, paths_json, started_at, status, violations_json, failures_json)
    VALUES ('${id}', 's1', '/w', 'touched-files', 'steer', '${origin}', 1, '[]', '[]', '[]', 1, 'completed', '[]', '[]');`;

  it("widens the CHECK of a file a release created, keeps every audit's origin, and raises the floor so that release refuses it", async () => {
    const path = await temporaryDatabase();
    releasedFile(path, stored => stored.replace(WIDE, NARROW), `INSERT INTO sessions (session_id, host, cwd, started_at) VALUES ('s1', 'claude', '/w', 1);
      ${audit("before", "ongoing")} ${audit("asked", "scan")}`);
    const narrowed = new Database(path);
    try {
      expect(() => narrowed.exec(audit("refused", "agent"))).toThrow(/CHECK constraint failed: audits_origin/u);
    } finally {
      narrowed.close();
    }

    const upgraded = openRerailDatabase(path);
    try {
      upgraded.$client.exec(audit("after", "agent"));
      expect(upgraded.$client.prepare("SELECT audit_id, origin FROM audits ORDER BY audit_id").all()).toEqual([
        { audit_id: "after", origin: "agent" }, { audit_id: "asked", origin: "scan" }, { audit_id: "before", origin: "ongoing" },
      ]);
    } finally {
      upgraded.$client.close();
    }
    expect(migrationState(path).version).toBe(RERAIL_SCHEMA_VERSION);
    expect(RERAIL_SCHEMA_VERSION).toBeGreaterThan(RERAIL_BASELINE_SCHEMA_VERSION);
    const fresh = await temporaryDatabase();
    openRerailDatabase(fresh).$client.close();
    expect(shapeOf(path).audits).toEqual(shapeOf(fresh).audits);
    // The release before it supports the baseline's schema version only.
    const released = RERAIL_MIGRATIONS.filter(migration => migration.id !== "audit-origin-sources");
    expect(() => openRerailDatabase(path, { migrations: released })).toThrow(new Error(
      `${path} was written by a newer Rerail (schema v${RERAIL_SCHEMA_VERSION}); this Rerail supports schema v${RERAIL_BASELINE_SCHEMA_VERSION}. `
        + "Update Rerail to open it, or move the file aside to start fresh.",
    ));
  });

  it("refuses an audits table whose origin CHECK it does not know, and leaves the file as it was", async () => {
    const path = await temporaryDatabase();
    releasedFile(path, stored => stored.replace(WIDE, `CHECK("audits"."origin" IN ('ongoing', 'scan', 'other'))`));
    const before = settledBytes(path);
    expect(() => openRerailDatabase(path)).toThrow(`audits does not define ${NARROW} once, so it cannot be widened to ${WIDE}`);
    expect(settledBytes(path)).toEqual(before);
  });
});
