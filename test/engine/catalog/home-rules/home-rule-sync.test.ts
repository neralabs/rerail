/**
 * The personal-rules sync on a real database and Rerail home: the first migration of every 0.2.x database rule into
 * files, each side's change carried to the other, conflicts kept, and a run stopped before any one of its writes
 * finishing on the next run with nothing written twice and nothing lost. The writer throws between synchronous calls.
 * These are model-level interruption boundaries, not process or power failures: they do not cover SQLite WAL/fsync
 * ordering, native-addon writes or concurrent writers that ignore the home lock. Atomic-writer races are tested separately.
 */
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { sql } from "drizzle-orm";
import { describe, expect, it } from "vitest";
import { applyHomeRulePlan, planHomeRuleSync, personalRulesIncompatibleWithReader, syncHomeRules, withHomeRulesLock, type HomeRulesWriter, type HomeRuleSyncOptions } from "../../../../src/engine/catalog/home-rules/home-rule-sync.js";
import { HOME_RULES_SCHEMA } from "../../../../src/engine/catalog/home-rules/home-rules-file.js";
import { createdRulesDirectory, readCreatedRerailRule, type StoredRerailRule } from "../../../../src/engine/catalog/rerail-rules/created-rerail-rule.js";
import { codeRuleSchema } from "../../../../src/engine/code-rule/code-rule-schema.js";
import type { EffectiveRule, RuleCatalog } from "../../../../src/engine/catalog/repository-model.js";
import { addAttachment, loadCheckoutRuleSet, setRuleSetting } from "../../../../src/engine/catalog/rule-configuration.js";
import { copyRerailRuleToLibrary, getLibraryRule, storeLibraryRule, upsertLibraryRule } from "../../../../src/engine/catalog/rule-library.js";
import { openSqliteDatabase, type RerailDatabase } from "../../../../src/engine/storage/database.js";
import { pendingMigrations } from "../../../../src/engine/migration/pending-migrations.js";
import { migrateRerailSource } from "../../../../src/engine/catalog/migration/rerail-source-migration.js";
import { libraryRules, ruleSettings } from "../../../../src/engine/storage/schema.js";
import { migrationWriter } from "../../../../src/engine/migration/upgrade-migration.js";
import { loadNativeBinding } from "../../../../src/engine/native/native.js";
import {
  addRepository,
  checkout,
  codeRule,
  conversation,
  OTHER_REPOSITORY,
  REPOSITORY,
  RUNNING,
  temporaryDirectory,
  temporaryDatabase,
  testBundle,
} from "../../../support/rule-configuration-builders.js";

/** Reading `.rerail` rules starts the runner child; allow generous time on loaded machines. */
const CHILD_TIMEOUT = 120_000;

class Stopped extends Error {}

/** Writes as the daemon does, but stops before write number `stopAt` (from 0), as a crash there would. */
function stoppingWriter(stopAt = Number.POSITIVE_INFINITY): HomeRulesWriter & { readonly count: () => number } {
  let index = 0;
  const before = (): void => {
    if (index === stopAt) throw new Stopped(`stopped before write ${index}`);
    index += 1;
  };
  return {
    write(path, text, validate) {
      if (existsSync(path) && readFileSync(path, "utf8") === text) return;
      before();
      validate?.();
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, text);
    },
    remove(path, validate) {
      if (!existsSync(path)) return;
      before();
      validate?.();
      rmSync(path);
    },
    database(_label, action) {
      before();
      return action();
    },
    count: () => index,
  };
}

interface Machine {
  readonly home: string;
  readonly db: RerailDatabase;
  readonly options: HomeRuleSyncOptions;
}

async function machine(): Promise<Machine> {
  const db = await temporaryDatabase();
  const home = dirname(db.$client.name);
  return { home, db, options: { home, installed: testBundle(), start: true } };
}

/**
 * A 0.2.x database's custom rules: a JSON code rule in one repository's subfolder, a conversation rule in two
 * repositories, an edited copy of a By Rerail rule, and a rule added to no repository.
 */
function seed({ db, options }: Machine): void {
  addRepository(db, REPOSITORY);
  addRepository(db, OTHER_REPOSITORY);
  upsertLibraryRule(db, options.installed, codeRule("local:no-print"), "code");
  addAttachment(db, { repositoryKey: REPOSITORY, folder: "web", sourceKind: "library_rule", sourceId: "local:no-print" });
  upsertLibraryRule(db, options.installed, conversation("local:schema-talk"), "conversation");
  addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "library_rule", sourceId: "local:schema-talk" });
  addAttachment(db, { repositoryKey: OTHER_REPOSITORY, folder: "", sourceKind: "library_rule", sourceId: "local:schema-talk" });
  upsertLibraryRule(db, options.installed, codeRule("loose-copy", { mode: "steer" }), "code", { copiedFromRuleId: "loose" });
  addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "library_rule", sourceId: "loose-copy" });
  upsertLibraryRule(db, options.installed, codeRule("local:lonely"), "code");
}

/** Every file of the home's rules, and every row the sync reads or writes, as text: equal states, equal snapshots. */
function snapshot({ home, db }: Machine): Record<string, unknown> {
  const files: Record<string, string> = {};
  const walk = (folder: string): void => {
    if (!existsSync(folder)) return;
    for (const name of readdirSync(folder)) {
      const path = join(folder, name);
      if (statSync(path).isDirectory()) walk(path);
      else files[relative(home, path)] = readFileSync(path, "utf8");
    }
  };
  for (const folder of ["rules", "rules-removed", "rules-conflicts"]) walk(join(home, folder));
  if (existsSync(join(home, "rules.json"))) files["rules.json"] = readFileSync(join(home, "rules.json"), "utf8");
  return {
    files,
    rows: db.all(sql`SELECT rule_id, kind, document_json, copied_from_rule_id FROM library_rules ORDER BY rule_id`),
    attachments: db.all(sql`SELECT repository_key, folder, source_id FROM rule_attachments WHERE source_kind = 'library_rule' ORDER BY 1, 2, 3`),
    records: db.all(sql`SELECT rule_id, file_name, helpers_json, text_digest, entry_digest, row_digest, pending_text_digest, runtime_document_json, runtime_source_document_json, runtime_source_hash, runtime_revision, requires_new_core FROM home_rule_records ORDER BY rule_id`),
  };
}

function runToEnd(m: Machine, options: HomeRuleSyncOptions = m.options): ReturnType<typeof syncHomeRules> {
  return syncHomeRules(m.db, options, stoppingWriter());
}

describe("syncHomeRules: the first migration", () => {
  it("writes every database rule as a file with where it runs, keeps every row, and is a no-op the second time", async () => {
    const m = await machine();
    seed(m);
    const rowsBefore = m.db.all(sql`SELECT rule_id, document_json, copied_from_rule_id FROM library_rules ORDER BY rule_id`);

    const { items, plan } = runToEnd(m);

    expect(plan.pending).toBe(false);
    expect(items.filter(item => item.kind === "rule").map(item => [item.id, item.outcome]).sort()).toEqual([
      ["local:lonely", "move"], ["local:no-print", "move"], ["local:schema-talk", "move"], ["loose-copy", "move"],
    ]);
    // Ids exactly as they were (0797 §3), each in its own file.
    expect(JSON.parse(readFileSync(join(m.home, "rules", "no-print.json"), "utf8")).id).toBe("local:no-print");
    expect(JSON.parse(readFileSync(join(m.home, "rules", "schema-talk.json"), "utf8")).id).toBe("local:schema-talk");
    expect(JSON.parse(readFileSync(join(m.home, "rules.json"), "utf8"))).toEqual({
      schema: HOME_RULES_SCHEMA,
      rules: {
        "local:lonely": { repositories: {} },
        "local:no-print": { repositories: { [REPOSITORY]: ["web"] } },
        "local:schema-talk": { repositories: { [OTHER_REPOSITORY]: [""], [REPOSITORY]: [""] } },
        "loose-copy": { repositories: { [REPOSITORY]: [""] }, copiedFrom: "loose" },
      },
    });
    // The rows are as they were: an earlier Rerail sharing the database runs them unchanged.
    expect(m.db.all(sql`SELECT rule_id, document_json, copied_from_rule_id FROM library_rules ORDER BY rule_id`)).toEqual(rowsBefore);

    const after = snapshot(m);
    expect(runToEnd(m).plan.pending).toBe(false);
    expect(snapshot(m)).toEqual(after);
  });

  it("a run stopped before any one of its writes finishes on the next run, to the state of a run never stopped", async () => {
    const clean = await machine();
    seed(clean);
    runToEnd(clean);
    const expected = snapshot(clean);
    const writes = stoppingWriter();
    // The number of writes a whole first migration makes; every one of them is a place to stop.
    const counting = await machine();
    seed(counting);
    syncHomeRules(counting.db, counting.options, writes);
    expect(writes.count()).toBeGreaterThan(3);

    for (let stopAt = 0; stopAt < writes.count(); stopAt += 1) {
      const m = await machine();
      seed(m);
      expect(() => syncHomeRules(m.db, m.options, stoppingWriter(stopAt)), `stop before write ${stopAt}`).toThrow(Stopped);
      runToEnd(m);
      expect(snapshot(m), `stop before write ${stopAt}`).toEqual(expected);
    }
  });

  it("leaves a home without rules.json alone when told not to start it (the daemon), and starts it otherwise", async () => {
    const m = await machine();
    seed(m);
    expect(syncHomeRules(m.db, { ...m.options, start: false }, stoppingWriter()).plan.pending).toBe(false);
    expect(existsSync(join(m.home, "rules.json"))).toBe(false);
    runToEnd(m);
    expect(existsSync(join(m.home, "rules.json"))).toBe(true);
  });
});

describe("syncHomeRules: after the migration", () => {
  async function migrated(): Promise<Machine> {
    const m = await machine();
    seed(m);
    runToEnd(m);
    return m;
  }

  it("preserves historical attachment rows when an edited rule is explicitly kept personal", async () => {
    const m = await machine();
    seed(m);
    const historical = "2001-02-03T04:05:06.000Z";
    m.db.run(sql`UPDATE rule_attachments SET created_at = ${historical} WHERE source_kind = 'library_rule' AND source_id = 'local:no-print'`);
    runToEnd(m);
    const attachments = (): unknown[] => m.db.all(sql`SELECT * FROM rule_attachments
      WHERE source_kind = 'library_rule' AND source_id = 'local:no-print' ORDER BY repository_key, folder`);
    const before = attachments();
    expect(before).toMatchObject([{ source_id: "local:no-print", created_at: historical }]);

    writeFileSync(join(m.home, "rules", "no-print.json"), `${JSON.stringify(codeRule("local:no-print", { message: "Keep this personal edit" }), null, 2)}\n`);
    const path = join(m.home, "rules.json");
    const file = JSON.parse(readFileSync(path, "utf8"));
    file.rules["local:no-print"].personal = true;
    writeFileSync(path, JSON.stringify(file));

    const { items } = runToEnd(m);
    expect(items.find(item => item.id === "local:no-print")?.outcome).toBe("rewrite");
    expect(JSON.stringify(getLibraryRule(m.db, "local:no-print")!.document)).toContain("Keep this personal edit");
    expect(attachments()).toEqual(before);
    expect(runToEnd(m).plan.pending).toBe(false);
  });

  it("carries an edit of a rule's file and of its entry into the database, and its removal", async () => {
    const m = await migrated();
    const path = join(m.home, "rules", "no-print.json");
    writeFileSync(path, `${JSON.stringify({ ...codeRule("local:no-print", { message: "Use the logger" }) }, null, 2)}\n`);
    const file = JSON.parse(readFileSync(join(m.home, "rules.json"), "utf8"));
    file.rules["local:no-print"].repositories = { [OTHER_REPOSITORY]: ["api"] };
    writeFileSync(join(m.home, "rules.json"), JSON.stringify(file));

    const { items } = runToEnd(m);
    expect(items.find(item => item.id === "local:no-print")?.outcome).toBe("rewrite");
    const rule = getLibraryRule(m.db, "local:no-print")!;
    expect(JSON.stringify(rule.document)).toContain("Use the logger");
    expect(m.db.all(sql`SELECT repository_key, folder FROM rule_attachments WHERE source_id = 'local:no-print'`)).toEqual([{ repository_key: OTHER_REPOSITORY, folder: "api" }]);
    // A person's own layout of rules.json is left as they wrote it.
    expect(readFileSync(join(m.home, "rules.json"), "utf8")).toBe(JSON.stringify(file));

    rmSync(path);
    runToEnd(m);
    expect(getLibraryRule(m.db, "local:no-print")).toBeDefined();
    runToEnd(m, { ...m.options, confirmedMissing: new Set(["local:no-print"]) });
    expect(getLibraryRule(m.db, "local:no-print")).toBeUndefined();
    expect(runToEnd(m).plan.pending).toBe(false);
  });

  it("keeps the last copy that ran while a rule's file is broken, and takes the file once it is mended", async () => {
    const m = await migrated();
    const path = join(m.home, "rules", "no-print.json");
    const good = readFileSync(path, "utf8");
    const before = getLibraryRule(m.db, "local:no-print")!;
    writeFileSync(path, "{ not json");
    const { items } = runToEnd(m);
    expect(items.find(item => item.id === "local:no-print")).toMatchObject({ outcome: "refuse" });
    expect(getLibraryRule(m.db, "local:no-print")).toEqual(before);
    writeFileSync(path, good.replace("No print", "Mended"));
    runToEnd(m);
    expect(JSON.stringify(getLibraryRule(m.db, "local:no-print")!.document)).toContain("Mended");
  });

  describe("a downgrade to an earlier Rerail, which changes rows only, and back", () => {
    it("an edit, an addition and a removal made there reach the files", async () => {
      const m = await migrated();
      // As 0.2.7 writes: the rows alone.
      upsertLibraryRule(m.db, m.options.installed, codeRule("local:no-print", { message: "Edited on 0.2.7" }), "code");
      upsertLibraryRule(m.db, m.options.installed, codeRule("local:added-later"), "code");
      addAttachment(m.db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "library_rule", sourceId: "local:added-later" });
      m.db.delete(libraryRules).where(sql`rule_id = 'local:lonely'`).run();

      const { items } = runToEnd(m);
      expect(Object.fromEntries(items.filter(item => item.kind === "rule").map(item => [item.id, item.outcome]))).toMatchObject({
        "local:no-print": "rewrite",
        "local:added-later": "move",
        "local:lonely": "rewrite",
      });
      expect(readFileSync(join(m.home, "rules", "no-print.json"), "utf8")).toContain("Edited on 0.2.7");
      expect(existsSync(join(m.home, "rules", "added-later.json"))).toBe(true);
      // A file whose row was removed is kept for the person, never deleted outright.
      expect(existsSync(join(m.home, "rules", "lonely.json"))).toBe(false);
      expect(existsSync(join(m.home, "rules-removed", "lonely.json"))).toBe(true);
      expect(Object.keys(JSON.parse(readFileSync(join(m.home, "rules.json"), "utf8")).rules)).not.toContain("local:lonely");
      expect(runToEnd(m).plan.pending).toBe(false);
    });

    it("an edit there of a rule whose file was edited here too is a conflict that keeps both until a side is chosen", async () => {
      const m = await migrated();
      const path = join(m.home, "rules", "no-print.json");
      writeFileSync(path, `${JSON.stringify(codeRule("local:no-print", { message: "Edited in the file" }), null, 2)}\n`);
      upsertLibraryRule(m.db, m.options.installed, codeRule("local:no-print", { message: "Edited on 0.2.7" }), "code");

      const { items, plan } = runToEnd(m);
      expect(items.find(item => item.id === "local:no-print")).toMatchObject({ outcome: "refuse", fix: expect.stringContaining("keep:local:no-print=file") });
      expect(plan.pending).toBe(false);
      expect(readFileSync(path, "utf8")).toContain("Edited in the file");
      expect(JSON.stringify(getLibraryRule(m.db, "local:no-print")!.document)).toContain("Edited on 0.2.7");
      expect(readFileSync(join(m.home, "rules-conflicts", "no-print.json"), "utf8")).toContain("Edited on 0.2.7");

      runToEnd(m, { ...m.options, answers: new Map([["keep:local:no-print", "file"]]) });
      expect(JSON.stringify(getLibraryRule(m.db, "local:no-print")!.document)).toContain("Edited in the file");
      expect(runToEnd(m).plan.pending).toBe(false);
    });

    it("the database's side of a conflict can win instead", async () => {
      const m = await migrated();
      const path = join(m.home, "rules", "no-print.json");
      writeFileSync(path, `${JSON.stringify(codeRule("local:no-print", { message: "Edited in the file" }), null, 2)}\n`);
      upsertLibraryRule(m.db, m.options.installed, codeRule("local:no-print", { message: "Edited on 0.2.7" }), "code");
      runToEnd(m, { ...m.options, answers: new Map([["keep:local:no-print", "database"]]) });
      expect(readFileSync(path, "utf8")).toContain("Edited on 0.2.7");
      expect(runToEnd(m).plan.pending).toBe(false);
    });

    it("a run stopped before any write of carrying 0.2.7's changes finishes on the next run", async () => {
      const change = (m: Machine): void => {
        upsertLibraryRule(m.db, m.options.installed, codeRule("local:no-print", { message: "Edited on 0.2.7" }), "code");
        m.db.delete(libraryRules).where(sql`rule_id = 'local:lonely'`).run();
        upsertLibraryRule(m.db, m.options.installed, codeRule("local:added-later"), "code");
      };
      const clean = await migrated();
      change(clean);
      runToEnd(clean);
      const expected = snapshot(clean);
      const counting = await migrated();
      change(counting);
      const writes = stoppingWriter();
      syncHomeRules(counting.db, counting.options, writes);
      for (let stopAt = 0; stopAt < writes.count(); stopAt += 1) {
        const m = await migrated();
        change(m);
        expect(() => syncHomeRules(m.db, m.options, stoppingWriter(stopAt))).toThrow(Stopped);
        runToEnd(m);
        expect(snapshot(m), `stop before write ${stopAt}`).toEqual(expected);
      }
    });
  });

  it("refuses an id two files name, keeping the database's copy running", async () => {
    const m = await migrated();
    writeFileSync(join(m.home, "rules", "again.json"), `${JSON.stringify(codeRule("local:no-print", { message: "Second" }), null, 2)}\n`);
    const { items } = runToEnd(m);
    expect(items.find(item => item.id === "local:no-print")).toMatchObject({ outcome: "refuse", reason: expect.stringContaining("Two files") });
    expect(JSON.stringify(getLibraryRule(m.db, "local:no-print")!.document)).not.toContain("Second");
  });

  it("takes a new rule file as a new personal rule, and refuses one that takes a By Rerail rule's id", async () => {
    const m = await migrated();
    writeFileSync(join(m.home, "rules", "fresh.json"), `${JSON.stringify(codeRule("local:fresh"), null, 2)}\n`);
    writeFileSync(join(m.home, "rules", "taken.json"), `${JSON.stringify(codeRule("no-console"), null, 2)}\n`);
    const { items } = runToEnd(m);
    expect(getLibraryRule(m.db, "local:fresh")).toBeDefined();
    expect(items.find(item => item.id === "no-console")).toMatchObject({ outcome: "refuse" });
    expect(getLibraryRule(m.db, "no-console")).toBeUndefined();
  });

  it("keeps an entry's repository this machine does not know, and attaches the rule once it is recorded", async () => {
    const m = await migrated();
    const file = JSON.parse(readFileSync(join(m.home, "rules.json"), "utf8"));
    file.rules["local:lonely"].repositories = { "remote:example.com/elsewhere": [""] };
    writeFileSync(join(m.home, "rules.json"), `${JSON.stringify(file, null, 2)}\n`);
    runToEnd(m);
    expect(m.db.all(sql`SELECT repository_key FROM rule_attachments WHERE source_id = 'local:lonely'`)).toEqual([]);
    expect(JSON.parse(readFileSync(join(m.home, "rules.json"), "utf8")).rules["local:lonely"].repositories).toEqual({ "remote:example.com/elsewhere": [""] });
    addRepository(m.db, "remote:example.com/elsewhere");
    runToEnd(m);
    expect(m.db.all(sql`SELECT repository_key FROM rule_attachments WHERE source_id = 'local:lonely'`)).toEqual([{ repository_key: "remote:example.com/elsewhere" }]);
  });

  it("names a rule a repository's own .rerail/rules takes the id of: there the team's rule runs", async () => {
    const m = await migrated();
    const checkout = await temporaryDirectory();
    m.db.run(sql`INSERT INTO checkouts (checkout_path, repository_key, clone_id, created_at, last_seen_at, accepted, main) VALUES (${checkout}, ${REPOSITORY}, 'c', 1, 1, 1, 1)`);
    m.db.run(sql`INSERT INTO checkout_rule_files (checkout_path, file_name, rule_id, document_json, payload_hash, recorded_at) VALUES (${checkout}, 'no-print.json', 'local:no-print', '{}', 'h', 1)`);
    const { items } = runToEnd(m);
    expect(items.find(item => item.id === "local:no-print")?.reason).toContain(`${REPOSITORY} (.rerail/rules/no-print.json)`);
  });
});

describe("syncHomeRules: .rerail rules", () => {
  const stored = (source: string): StoredRerailRule => ({
    id: "local:rr-print",
    source,
    files: { "lib/calls.rerail": '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name).\n' },
  });
  const SOURCE = [
    '.policy "local:rr-print" revision 1',
    '.description "Use logging, not print."',
    ".language python",
    ".mode steer",
    '#include "lib/calls.rerail"',
    '.violation P(at: node) code "P1" "no print"',
    'P(c) :- named_call(c, "print").',
    "",
  ].join("\n");

  it("writes the rule with the files it includes, ports its text through the converter and runs the ported text", async () => {
    const m = await machine();
    addRepository(m.db, REPOSITORY);
    const read = readCreatedRerailRule(createdRulesDirectory(m.db.$client.name), stored(SOURCE));
    if (!read.ok) throw new Error(read.reason);
    storeLibraryRule(m.db, m.options.installed, { kind: "rerail", rule: read.rule });
    addAttachment(m.db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "library_rule", sourceId: "local:rr-print" });
    const legacy = m.db.all<{ document_json: string }>(sql`SELECT document_json FROM library_rules WHERE rule_id = 'local:rr-print'`)[0]!.document_json;
    // A stand-in for the 0.2 → 0.3 port: one change, on one line.
    const convert = (source: string) => source.includes('"no print"')
      ? { source: source.replace('"no print"', '"no print()"'), changes: [{ line: 6, code: "test", description: "ported" }], gaps: [] }
      : { source, changes: [], gaps: [] };

    const { items, plan } = syncHomeRules(m.db, { ...m.options, convert }, stoppingWriter());
    expect(plan.pending).toBe(false);
    expect(readFileSync(join(m.home, "rules", "rr-print.rerail"), "utf8")).toContain('"no print()"');
    expect(existsSync(join(m.home, "rules", "lib", "calls.rerail"))).toBe(true);
    expect(items.find(item => item.id === "local:rr-print")?.outcome).not.toBe("refuse");
    const rule = getLibraryRule(m.db, "local:rr-print")!;
    expect(rule.document.kind === "rerail" && rule.document.rule.source).toContain('"no print()"');
    expect(m.db.all<{ document_json: string }>(sql`SELECT document_json FROM library_rules WHERE rule_id = 'local:rr-print'`)[0]!.document_json).toBe(legacy);
    expect(m.db.all<{ requires_new_core: number }>(sql`SELECT requires_new_core FROM home_rule_records WHERE rule_id = 'local:rr-print'`)[0]!.requires_new_core).toBe(0);
    expect(personalRulesIncompatibleWithReader(m.home, "legacy-database")).toEqual([]);
    expect(personalRulesIncompatibleWithReader(m.home, "modern-database")).toEqual(["local:rr-print"]);
    const helper = join(m.home, "rules", "lib", "calls.rerail");
    const helperText = readFileSync(helper, "utf8");
    writeFileSync(helper, `${helperText}// Not yet synced\n`);
    expect(personalRulesIncompatibleWithReader(m.home, "legacy-database")).toEqual(["local:rr-print"]);
    writeFileSync(helper, helperText);
    expect(personalRulesIncompatibleWithReader(m.home, "legacy-database")).toEqual([]);
    // A later target-only file edit updates the runtime projection, not the downgrade-readable payload.
    const path = join(m.home, "rules", "rr-print.rerail");
    writeFileSync(path, readFileSync(path, "utf8").replace('"no print()"', '"use logging()"'));
    runToEnd(m, { ...m.options, convert });
    expect(getLibraryRule(m.db, "local:rr-print")!.document).toMatchObject({ kind: "rerail", rule: { source: expect.stringContaining('"use logging()"') } });
    expect(m.db.all<{ document_json: string }>(sql`SELECT document_json FROM library_rules WHERE rule_id = 'local:rr-print'`)[0]!.document_json).toBe(legacy);
    expect(m.db.all<{ requires_new_core: number }>(sql`SELECT requires_new_core FROM home_rule_records WHERE rule_id = 'local:rr-print'`)[0]!.requires_new_core).toBe(1);

    // An arbitrary old binary can still edit its stale legacy A after the person authored canonical B.
    const oldEdit = JSON.parse(legacy);
    oldEdit.rule.source = oldEdit.rule.source.replace('"no print"', '"legacy edit"');
    const oldBytes = JSON.stringify(oldEdit);
    m.db.run(sql`UPDATE library_rules SET document_json = ${oldBytes}, payload_hash = 'sha256:old-edit' WHERE rule_id = 'local:rr-print'`);
    const conflicted = runToEnd(m, { ...m.options, convert });
    expect(conflicted.items.find(item => item.id === "local:rr-print")).toMatchObject({ outcome: "refuse", reason: expect.stringContaining("never saw this file") });
    expect(readFileSync(path, "utf8")).toContain('"use logging()"');
    expect(m.db.all<{ document_json: string }>(sql`SELECT document_json FROM library_rules WHERE rule_id = 'local:rr-print'`)[0]!.document_json).toBe(oldBytes);
    runToEnd(m, { ...m.options, convert, answers: new Map([["keep:local:rr-print", "file"]]) });
    expect(getLibraryRule(m.db, "local:rr-print")!.document).toMatchObject({ kind: "rerail", rule: { source: expect.stringContaining('"use logging()"') } });
    expect(m.db.all<{ document_json: string }>(sql`SELECT document_json FROM library_rules WHERE rule_id = 'local:rr-print'`)[0]!.document_json).toBe(oldBytes);
  }, CHILD_TIMEOUT);

  it("resumes each partial multi-helper export without losing bytes or duplicating ids", async () => {
    const setup = async () => {
      const m = await machine();
      const original = stored(SOURCE);
      const read = readCreatedRerailRule(createdRulesDirectory(m.db.$client.name), original);
      if (!read.ok) throw new Error(read.reason);
      storeLibraryRule(m.db, m.options.installed, { kind: "rerail", rule: read.rule });
      runToEnd(m);
      const changed = { ...original, source: `${SOURCE}// changed source\n`, files: { "lib/calls.rerail": `${original.files["lib/calls.rerail"]}// changed helper\n`, "lib/extra.rerail": "// another helper\n" } };
      m.db.run(sql`UPDATE library_rules SET document_json = ${JSON.stringify({ kind: "rerail", rule: changed })} WHERE rule_id = 'local:rr-print'`);
      return m;
    };
    const clean = await setup();
    const writes = stoppingWriter();
    syncHomeRules(clean.db, clean.options, writes);
    const expected = snapshot(clean);
    for (let stop = 0; stop < writes.count(); stop += 1) {
      const m = await setup();
      expect(() => syncHomeRules(m.db, m.options, stoppingWriter(stop))).toThrow(Stopped);
      expect(runToEnd(m).items.every(item => item.outcome !== "refuse")).toBe(true);
      expect(snapshot(m)).toEqual(expected);
    }
  }, CHILD_TIMEOUT);

  it.each([
    ["count", 'k = count : { src_line(d, _, _) }, k = 3', '    .expect V at "src/a.ts":1\n'],
    ["last", 'src_line(d, 4, _)', ""],
  ])("preserves and reports legacy %s semantics with a terminated three-line fixture", async (name, predicate, expected) => {
    const m = await machine();
    const id = `synthetic-${name}`;
    const source = [
      `.policy "${id}" revision 1`, '.description "Line boundary probe."', ".language typescript", ".mode steer",
      '.scope include "src/**/*.ts"', '.violation V(at: node) "line change"',
      `V(c) :- kind(c, "program"), docof(c, d), ${predicate}.`,
      ".test boundary exactly", '    .fixture "src/a.ts" ```', "        const a = 1;", "", "        const b = 2;", "    ```",
      `${expected}.end`, "",
    ].join("\n");
    upsertLibraryRule(m.db, m.options.installed, codeRule(id), "code");
    const original = JSON.stringify({ kind: "rerail", rule: { id, source, files: {} } });
    m.db.run(sql`UPDATE library_rules SET document_json = ${original} WHERE rule_id = ${id}`);
    const { items } = runToEnd(m, { ...m.options, convert: migrateRerailSource });
    expect(items.find(item => item.id === id)?.outcome).toBe("refuse");
    expect(readFileSync(join(m.home, "rules", `${id}.rerail`), "utf8")).toBe(source);
    expect(m.db.all<{ document_json: string }>(sql`SELECT document_json FROM library_rules WHERE rule_id = ${id}`)[0]!.document_json).toBe(original);
  }, CHILD_TIMEOUT);

  it("reports a semantic difference without stamping or rewriting the legacy rule", async () => {
    const m = await machine();
    const read = readCreatedRerailRule(createdRulesDirectory(m.db.$client.name), stored(SOURCE));
    if (!read.ok) throw new Error(read.reason);
    storeLibraryRule(m.db, m.options.installed, { kind: "rerail", rule: read.rule });
    const convert = (source: string) => ({ source: `.engine "0.3.0"\n${source}`, changes: [{ line: 1, code: "stamp", description: "stamp" }], gaps: [], differences: [{ line: 7, code: "semantics", reason: "last-line findings differ" }] });
    const { items } = syncHomeRules(m.db, { ...m.options, convert }, stoppingWriter());
    expect(readFileSync(join(m.home, "rules", "rr-print.rerail"), "utf8")).toBe(SOURCE);
    expect(items.find(item => item.id === "local:rr-print")).toMatchObject({ outcome: "refuse", reason: expect.stringContaining("last-line findings differ") });
  }, CHILD_TIMEOUT);

  it("writes a text the converter cannot port as it is and says so, never half ported", async () => {
    const m = await machine();
    const read = readCreatedRerailRule(createdRulesDirectory(m.db.$client.name), stored(SOURCE));
    if (!read.ok) throw new Error(read.reason);
    storeLibraryRule(m.db, m.options.installed, { kind: "rerail", rule: read.rule });
    const convert = (source: string) => ({ source: `${source}// half\n`, changes: [], gaps: [{ line: 7, code: "guest", reason: "guest() has no 0.3 form" }] });
    const { items } = syncHomeRules(m.db, { ...m.options, convert }, stoppingWriter());
    expect(readFileSync(join(m.home, "rules", "rr-print.rerail"), "utf8")).toBe(SOURCE);
    expect(items.find(item => item.id === "local:rr-print")).toMatchObject({ outcome: "refuse", reason: expect.stringContaining("guest() has no 0.3 form") });
  }, CHILD_TIMEOUT);
});

describe("an edited copy of a By Rerail rule that does not run (spec B9.2)", () => {
  it("keeps settings edited by a legacy daemon during a planned file deletion", async () => {
    const m = await machine();
    seed(m);
    runToEnd(m);
    rmSync(join(m.home, "rules", "no-print.json"));
    const plan = planHomeRuleSync(m.db, { ...m.options, confirmedMissing: new Set(["local:no-print"]) });
    const direct = stoppingWriter();
    const items = applyHomeRulePlan(m.db, m.options, plan, {
      ...direct,
      database(label, run) {
        if (label.includes("whose file was removed")) {
          m.db.insert(ruleSettings).values({ ownerKind: "repository", ownerId: REPOSITORY, folder: "", targetKind: "rule", targetId: "local:no-print", on: false, mode: "log", updatedAt: 2 }).run();
        }
        return direct.database(label, run);
      },
    });
    expect(items.find(item => item.id === "local:no-print")?.outcome).toBe("refuse");
    expect(getLibraryRule(m.db, "local:no-print")).toBeDefined();
    expect(m.db.select().from(ruleSettings).all()).toMatchObject([{ on: false, mode: "log" }]);
  });

  it("scopes original recovery to the copy's replacement locations and leaves unrelated overrides untouched", async () => {
    const m = await machine();
    addRepository(m.db, REPOSITORY, 1);
    addRepository(m.db, OTHER_REPOSITORY, 1);
    for (const folder of ["", "web", "calibrated"]) {
      addAttachment(m.db, { repositoryKey: REPOSITORY, folder, sourceKind: "rerail_rule", sourceId: "loose" });
    }
    for (const folder of ["", "web"]) {
      addAttachment(m.db, { repositoryKey: OTHER_REPOSITORY, folder, sourceKind: "rerail_rule", sourceId: "loose" });
    }
    addAttachment(m.db, { repositoryKey: OTHER_REPOSITORY, folder: "", sourceKind: "rerail_rule", sourceId: "no-console" });

    upsertLibraryRule(m.db, m.options.installed, codeRule("loose-copy"), "code", { copiedFromRuleId: "loose" });
    addAttachment(m.db, { repositoryKey: REPOSITORY, folder: "web", sourceKind: "library_rule", sourceId: "loose-copy" });
    addAttachment(m.db, { repositoryKey: REPOSITORY, folder: "calibrated", sourceKind: "library_rule", sourceId: "loose-copy" });
    // An unattached copy has no proven replacement location and must never claim unrelated off settings.
    upsertLibraryRule(m.db, m.options.installed, codeRule("no-console-copy"), "code", { copiedFromRuleId: "no-console" });

    // Replacement setting in A at copy's attachment folder, plus unrelated overrides in A and B.
    setRuleSetting(m.db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "web", targetKind: "rule", targetId: "loose", on: false, mode: null });
    setRuleSetting(m.db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "calibrated", targetKind: "rule", targetId: "loose", on: false, mode: null, origin: "lint-config" });
    setRuleSetting(m.db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "", targetKind: "rule", targetId: "loose", on: false, mode: null });
    setRuleSetting(m.db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "web/legacy", targetKind: "rule", targetId: "loose", on: false, mode: null });
    setRuleSetting(m.db, { owner: { kind: "checkout", checkoutPath: "/work/a-off" }, folder: "web", targetKind: "rule", targetId: "loose", on: false, mode: null });
    setRuleSetting(m.db, { owner: { kind: "repository", repositoryKey: OTHER_REPOSITORY }, folder: "", targetKind: "rule", targetId: "loose", on: false, mode: null });
    setRuleSetting(m.db, { owner: { kind: "repository", repositoryKey: OTHER_REPOSITORY }, folder: "web", targetKind: "rule", targetId: "loose", on: false, mode: null });
    setRuleSetting(m.db, { owner: { kind: "checkout", checkoutPath: "/work/b" }, folder: "web", targetKind: "rule", targetId: "loose", on: false, mode: null });
    setRuleSetting(m.db, { owner: { kind: "repository", repositoryKey: OTHER_REPOSITORY }, folder: "", targetKind: "rule", targetId: "no-console", on: false, mode: null });

    // What a 0.2 copy whose text this Rerail refuses reads as: a row that does not read.
    m.db.run(sql`UPDATE library_rules SET document_json = json_set(document_json, '$.rule.clauses', json('[]')) WHERE rule_id IN ('loose-copy', 'no-console-copy')`);

    const unrelatedSettings = () => m.db.select().from(ruleSettings).all()
      .filter(row => !(row.ownerKind === "repository" && row.ownerId === REPOSITORY && row.folder === "web" && row.targetId === "loose"))
      .sort((a, b) => `${a.ownerKind}\0${a.ownerId}\0${a.folder}\0${a.targetId}`.localeCompare(`${b.ownerKind}\0${b.ownerId}\0${b.folder}\0${b.targetId}`));
    const unrelatedBefore = unrelatedSettings();

    const before = runToEnd(m);
    expect(before.items.filter(item => item.kind === "setting")).toEqual([
      expect.objectContaining({ id: `loose@${REPOSITORY}/web`, outcome: "refuse", fix: expect.stringContaining("original:loose-copy=on") }),
    ]);

    const recovered = runToEnd(m, {
      ...m.options,
      answers: new Map([["original:loose-copy", "on"], ["original:no-console-copy", "on"]]),
    });
    expect(recovered.items.filter(item => item.kind === "setting")).toEqual([
      expect.objectContaining({ id: `loose@${REPOSITORY}/web`, outcome: "rewrite" }),
    ]);
    expect(unrelatedSettings()).toEqual(unrelatedBefore);

    const ruleAt = (repo: string, checkoutPath: string, path: string, id: string): EffectiveRule | undefined =>
      loadCheckoutRuleSet(m.db, m.options.installed, checkout(checkoutPath, repo), RUNNING, [])
        .rulesFor(path).find(rule => rule.document.rule.id === id);

    // Recovered in A's replacement folder, while A's unrelated folders, lint-config setting, checkout override, and all of B stay off.
    expect(ruleAt(REPOSITORY, "/work/a", "web/app.ts", "loose")?.on).toBe(true);
    expect(ruleAt(REPOSITORY, "/work/a", "api/app.ts", "loose")?.on).toBe(false);
    expect(ruleAt(REPOSITORY, "/work/a", "web/legacy/old.ts", "loose")?.on).toBe(false);
    expect(ruleAt(REPOSITORY, "/work/a", "calibrated/app.ts", "loose")?.on).toBe(false);
    expect(ruleAt(REPOSITORY, "/work/a-off", "web/app.ts", "loose")?.on).toBe(false);
    expect(ruleAt(OTHER_REPOSITORY, "/work/b-other", "api/app.ts", "loose")?.on).toBe(false);
    expect(ruleAt(OTHER_REPOSITORY, "/work/b-other", "web/app.ts", "loose")?.on).toBe(false);
    expect(ruleAt(OTHER_REPOSITORY, "/work/b", "web/app.ts", "loose")?.on).toBe(false);
    expect(ruleAt(OTHER_REPOSITORY, "/work/b", "api/app.ts", "no-console")?.on).toBe(false);

    // Subsequent sync is a converged no-op with no setting refusals.
    const after = runToEnd(m);
    expect(after.plan.pending).toBe(false);
    expect(after.items.filter(item => item.kind === "setting")).toEqual([]);
  });

  it.each([
    {
      name: "default-off pack rule with no mode/suppressions/config override (former delete path)",
      originalId: "no-var",
      copyId: "no-var-copy",
      setup(db: RerailDatabase, catalog: RuleCatalog) {
        addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "pack", sourceId: "lint" });
        addAttachment(db, { repositoryKey: OTHER_REPOSITORY, folder: "", sourceKind: "pack", sourceId: "lint" });
        setRuleSetting(db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "", targetKind: "rule", targetId: "no-var", on: true, mode: null });
        copyRerailRuleToLibrary(db, catalog, REPOSITORY, "no-var", codeRule("no-var-copy"), { id: "no-var-copy" });
      },
      affectedPath: "src/a.ts",
      expected: { on: true, mode: "log", suppressions: "honour", config: null },
      checkUnrelated(ruleAt: (repo: string, path: string, id: string) => EffectiveRule | undefined) {
        expect(ruleAt(OTHER_REPOSITORY, "src/a.ts", "no-var")?.on).toBe(false);
      },
    },
    {
      name: "default-off pack rule preserves mode, suppressions, config, and unrelated repository",
      originalId: "opt-rule",
      copyId: "opt-rule-copy",
      setup(db: RerailDatabase, catalog: RuleCatalog) {
        addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "pack", sourceId: "lint" });
        addAttachment(db, { repositoryKey: OTHER_REPOSITORY, folder: "", sourceKind: "pack", sourceId: "lint" });
        setRuleSetting(db, {
          owner: { kind: "repository", repositoryKey: REPOSITORY },
          folder: "",
          targetKind: "rule",
          targetId: "opt-rule",
          on: true,
          mode: "steer",
          suppressions: "ignore",
          config: { word: "alert", message: "No alert" },
        });
        setRuleSetting(db, {
          owner: { kind: "repository", repositoryKey: OTHER_REPOSITORY },
          folder: "",
          targetKind: "rule",
          targetId: "opt-rule",
          on: false,
          mode: null,
        });
        copyRerailRuleToLibrary(db, catalog, REPOSITORY, "opt-rule", codeRule("opt-rule-copy"), { id: "opt-rule-copy" });
      },
      affectedPath: "src/a.ts",
      expected: { on: true, mode: "steer", suppressions: "ignore", config: { word: "alert", message: "No alert" }, configError: null },
      checkUnrelated(ruleAt: (repo: string, path: string, id: string) => EffectiveRule | undefined) {
        const recovered = ruleAt(REPOSITORY, "src/a.ts", "opt-rule");
        expect(recovered?.document.kind === "code" ? recovered.document.rule.clauses.find(c => c.id === "opt-rule:check") : undefined)
          .toMatchObject({ forbid: { regex: { pattern: "\\balert\\(" } }, violation: { message: "No alert" } });
        expect(ruleAt(OTHER_REPOSITORY, "src/a.ts", "opt-rule")?.on).toBe(false);
      },
    },
    {
      name: "inherited-off pack setting (parent and same folder) enables the original without turning the pack on",
      originalId: "no-console",
      copyId: "no-console-copy",
      setup(db: RerailDatabase, catalog: RuleCatalog) {
        addAttachment(db, { repositoryKey: REPOSITORY, folder: "web", sourceKind: "pack", sourceId: "lint" });
        addAttachment(db, { repositoryKey: REPOSITORY, folder: "api", sourceKind: "pack", sourceId: "lint" });
        setRuleSetting(db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "", targetKind: "pack", targetId: "lint", on: false, mode: null });
        setRuleSetting(db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "web", targetKind: "pack", targetId: "lint", on: false, mode: null });
        setRuleSetting(db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "web", targetKind: "rule", targetId: "no-console", on: false, mode: "block", suppressions: "ignore" });
        upsertLibraryRule(db, catalog, codeRule("no-console-copy"), "code", { copiedFromRuleId: "no-console" });
        addAttachment(db, { repositoryKey: REPOSITORY, folder: "web", sourceKind: "library_rule", sourceId: "no-console-copy" });
      },
      affectedPath: "web/a.ts",
      expected: { on: true, mode: "block", suppressions: "ignore" },
      checkUnrelated(ruleAt: (repo: string, path: string, id: string) => EffectiveRule | undefined) {
        expect(ruleAt(REPOSITORY, "api/a.ts", "no-console")?.on).toBe(false);
        expect(ruleAt(REPOSITORY, "web/a.ts", "no-var")?.on).toBe(false);
      },
    },
    {
      name: "inherited-off parent-folder rule setting enables only the copy's attachment folder",
      originalId: "no-console",
      copyId: "no-console-copy",
      setup(db: RerailDatabase, catalog: RuleCatalog) {
        addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "pack", sourceId: "lint" });
        addAttachment(db, { repositoryKey: REPOSITORY, folder: "web", sourceKind: "pack", sourceId: "lint" });
        setRuleSetting(db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "", targetKind: "rule", targetId: "no-console", on: false, mode: null });
        setRuleSetting(db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "web", targetKind: "rule", targetId: "no-console", on: false, mode: "block", suppressions: "ignore" });
        upsertLibraryRule(db, catalog, codeRule("no-console-copy"), "code", { copiedFromRuleId: "no-console" });
        addAttachment(db, { repositoryKey: REPOSITORY, folder: "web", sourceKind: "library_rule", sourceId: "no-console-copy" });
      },
      affectedPath: "web/a.ts",
      expected: { on: true, mode: "block", suppressions: "ignore" },
      checkUnrelated(ruleAt: (repo: string, path: string, id: string) => EffectiveRule | undefined) {
        expect(ruleAt(REPOSITORY, "api/a.ts", "no-console")?.on).toBe(false);
      },
    },
  ])("original:<copy>=on resolves to effective on:true for $name", async ({ originalId, copyId, setup, affectedPath, expected, checkUnrelated }) => {
    const m = await machine();
    const configurableSource = {
      format: "rerail.policy/v1",
      id: "opt-rule",
      revision: 1,
      mode: "block",
      clauses: [
        { id: "options", define: { options: { word: { type: "string", default: "print" }, message: { type: "string", default: "No print" } } } },
        {
          id: "opt-rule:check",
          violation: { anchor: "witness.span", code: "FORBIDDEN_WORD", message: { $option: "message" } },
          forbid: { regex: { pattern: { $option: "word", template: "\\b{}\\(" }, source: "file.content" } },
        },
      ],
    };
    const baseLint = m.options.installed.packs.get("lint")!;
    const catalog: RuleCatalog = {
      ...m.options.installed,
      documents: new Map([...m.options.installed.documents, ["opt-rule", { kind: "code", rule: codeRuleSchema.parse(configurableSource) }]]),
      sources: new Map([...m.options.installed.sources, ["opt-rule", configurableSource]]),
      packs: new Map([["lint", { ...baseLint, rules: [...baseLint.rules, { id: "opt-rule", kind: "code", title: "Opt rule", group: "Lint", mode: "log", on: false }] }]]),
      packOf: new Map([...m.options.installed.packOf, ["opt-rule", "lint"]]),
    };
    const options = { ...m.options, installed: catalog };
    addRepository(m.db, REPOSITORY, 1);
    addRepository(m.db, OTHER_REPOSITORY, 1);
    setup(m.db, catalog);
    m.db.run(sql`UPDATE library_rules SET document_json = json_set(document_json, '$.rule.clauses', json('[]')) WHERE rule_id = ${copyId}`);

    const ruleAt = (repo: string, path: string, id: string): EffectiveRule | undefined =>
      loadCheckoutRuleSet(m.db, catalog, checkout(`/work/${repo}`, repo), RUNNING, [])
        .rulesFor(path).find(rule => rule.document.rule.id === id);

    expect(ruleAt(REPOSITORY, affectedPath, originalId)?.on).toBe(false);

    const { items } = runToEnd(m, { ...options, answers: new Map([[`original:${copyId}`, "on"]]) });
    expect(items.some(item => item.kind === "setting" && item.outcome === "rewrite")).toBe(true);
    expect(ruleAt(REPOSITORY, affectedPath, originalId)).toMatchObject(expected);
    checkUnrelated(ruleAt);
  });
});

describe("syncHomeRules: preserving concurrent and pre-existing work", () => {
  it("resumes an explicit database choice after stale legacy edits conflict with an authored canonical projection", async () => {
    const setup = async () => {
      const m = await machine();
      seed(m);
      runToEnd(m);
      writeFileSync(join(m.home, "rules", "no-print.json"), JSON.stringify(codeRule("local:no-print", { message: "Authored canonical B" })));
      runToEnd(m);
      upsertLibraryRule(m.db, m.options.installed, codeRule("local:no-print", { message: "Legacy A2 never saw B" }), "code");
      expect(runToEnd(m).items.find(item => item.id === "local:no-print")?.outcome).toBe("refuse");
      return m;
    };
    const clean = await setup();
    const options = { ...clean.options, answers: new Map([["keep:local:no-print", "database"]]) };
    const writes = stoppingWriter();
    expect(syncHomeRules(clean.db, options, writes).items.every(item => item.outcome !== "refuse")).toBe(true);
    expect(readFileSync(join(clean.home, "rules", "no-print.json"), "utf8")).toContain("Legacy A2 never saw B");
    const expected = snapshot(clean);
    for (let stop = 0; stop < writes.count(); stop += 1) {
      const m = await setup();
      const choice = { ...m.options, answers: options.answers };
      expect(() => syncHomeRules(m.db, choice, stoppingWriter(stop))).toThrow(Stopped);
      // Before the first journal write the choice was not recorded; after it pending recovery carries it.
      const resumed = runToEnd(m, stop === 0 ? choice : m.options);
      expect(resumed.items.every(item => item.outcome !== "refuse")).toBe(true);
      expect(snapshot(m)).toEqual(expected);
      expect(getLibraryRule(m.db, "local:no-print")!.document).toMatchObject({ kind: "code", rule: { clauses: expect.arrayContaining([expect.objectContaining({ violation: expect.objectContaining({ message: "Legacy A2 never saw B" }) })]) } });
    }
  });

  it("does not adopt an unrelated rules folder on first activation without explicit consent", async () => {
    const m = await machine();
    seed(m);
    mkdirSync(join(m.home, "rules"));
    const path = join(m.home, "rules", "other.json");
    const text = JSON.stringify(codeRule("local:other"));
    writeFileSync(path, text);
    const result = runToEnd(m);
    expect(result.plan.blocked).toContain("home-rules=adopt");
    expect(readFileSync(path, "utf8")).toBe(text);
    expect(existsSync(join(m.home, "rules.json"))).toBe(false);
    expect(getLibraryRule(m.db, "local:other")).toBeUndefined();
    runToEnd(m, { ...m.options, answers: new Map([["home-rules", "adopt"]]) });
    expect(getLibraryRule(m.db, "local:other")).toBeDefined();
  });

  it("keeps a stray entry that disagrees with the row through every interrupted write", async () => {
    const clean = await machine();
    seed(clean);
    const config = JSON.stringify({ schema: HOME_RULES_SCHEMA, rules: { "local:no-print": { repositories: { [OTHER_REPOSITORY]: ["private"] } } } });
    writeFileSync(join(clean.home, "rules.json"), config);
    const writes = stoppingWriter();
    const expectedResult = syncHomeRules(clean.db, clean.options, writes);
    expect(expectedResult.items.find(item => item.id === "local:no-print")?.outcome).toBe("refuse");
    const expected = snapshot(clean);
    for (let stop = 0; stop < writes.count(); stop += 1) {
      const m = await machine();
      seed(m);
      writeFileSync(join(m.home, "rules.json"), config);
      expect(() => syncHomeRules(m.db, m.options, stoppingWriter(stop))).toThrow(Stopped);
      runToEnd(m);
      expect(snapshot(m)).toEqual(expected);
      expect(m.db.all(sql`SELECT repository_key, folder FROM rule_attachments WHERE source_id = 'local:no-print'`)).toEqual([{ repository_key: REPOSITORY, folder: "web" }]);
    }
  });

  it.each(["edit", "delete"] as const)("does not overwrite a legacy daemon's concurrent row or attachment change during a file %s", async action => {
    const m = await machine();
    seed(m);
    runToEnd(m);
    const path = join(m.home, "rules", "no-print.json");
    if (action === "delete") rmSync(path);
    else writeFileSync(path, JSON.stringify(codeRule("local:no-print", { message: "File edit" })));
    const plan = planHomeRuleSync(m.db, { ...m.options, confirmedMissing: new Set(["local:no-print"]) });
    let raced = false;
    const direct = stoppingWriter();
    const items = applyHomeRulePlan(m.db, m.options, plan, {
      ...direct,
      database(label, run) {
        if (!raced && (label.includes("from its file") || label.includes("whose file was removed"))) {
          raced = true;
          upsertLibraryRule(m.db, m.options.installed, codeRule("local:no-print", { message: "Concurrent 0.2.7 edit" }), "code");
          addAttachment(m.db, { repositoryKey: OTHER_REPOSITORY, folder: "api", sourceKind: "library_rule", sourceId: "local:no-print" });
        }
        return direct.database(label, run);
      },
    });
    expect(raced).toBe(true);
    expect(items.find(item => item.id === "local:no-print")?.outcome).toBe("refuse");
    expect(JSON.stringify(getLibraryRule(m.db, "local:no-print")?.document)).toContain("Concurrent 0.2.7 edit");
    expect(m.db.all(sql`SELECT repository_key FROM rule_attachments WHERE source_id = 'local:no-print' ORDER BY repository_key`)).toHaveLength(2);
    expect(existsSync(path)).toBe(action !== "delete");
  });

  it.each(["file", "folder"] as const)("preserves attachments and settings while a %s is moved aside and recreated", async what => {
    const m = await machine();
    seed(m);
    m.db.insert(ruleSettings).values({
      ownerKind: "repository", ownerId: REPOSITORY, folder: "web", targetKind: "rule", targetId: "local:no-print", mode: "log", updatedAt: 1,
    }).run();
    runToEnd(m);
    const before = snapshot(m);
    const settings = m.db.select().from(ruleSettings).all();
    const path = join(m.home, "rules", ...(what === "file" ? ["no-print.json"] : []));
    const aside = join(m.home, `aside-${what}`);
    renameSync(path, aside);

    runToEnd(m);
    expect(m.db.all(sql`SELECT rule_id FROM library_rules`)).toHaveLength(4);
    expect(m.db.select().from(ruleSettings).all()).toEqual(settings);
    renameSync(aside, path);
    runToEnd(m);

    expect(snapshot(m)).toEqual(before);
    expect(m.db.select().from(ruleSettings).all()).toEqual(settings);
  });

  it("rechecks an absent rule after backup and preserves its metadata when the file reappears", async () => {
    const m = await machine();
    seed(m);
    runToEnd(m);
    const before = snapshot(m);
    const path = join(m.home, "rules", "no-print.json");
    const text = readFileSync(path, "utf8");
    rmSync(path);
    const plan = planHomeRuleSync(m.db, { ...m.options, confirmedMissing: new Set(["local:no-print"]) });
    const direct = stoppingWriter();
    let recreated = false;
    applyHomeRulePlan(m.db, m.options, plan, {
      ...direct,
      database(label, action) {
        if (label.includes("whose file was removed")) {
          writeFileSync(path, text);
          recreated = true;
        }
        return direct.database(label, action);
      },
    });
    expect(recreated).toBe(true);
    expect(snapshot(m)).toEqual(before);
  });

  it("removes a persistently absent rule only after confirmation, retaining its settings on recreation", async () => {
    const m = await machine();
    seed(m);
    m.db.insert(ruleSettings).values({
      ownerKind: "repository", ownerId: REPOSITORY, folder: "web", targetKind: "rule", targetId: "local:no-print", mode: "log", updatedAt: 1,
    }).run();
    runToEnd(m);
    const settings = m.db.select().from(ruleSettings).all();
    const attachments = m.db.all(sql`SELECT * FROM rule_attachments WHERE source_id = 'local:no-print'`);
    const config = readFileSync(join(m.home, "rules.json"), "utf8");
    const path = join(m.home, "rules", "no-print.json");
    const text = readFileSync(path, "utf8");
    rmSync(path);
    const first = runToEnd(m);
    expect(first.plan.states.find(state => state.id === "local:no-print")?.decision).toBe("missing");
    expect(getLibraryRule(m.db, "local:no-print")).toBeDefined();

    runToEnd(m, { ...m.options, confirmedMissing: new Set(["local:no-print"]) });
    expect(getLibraryRule(m.db, "local:no-print")).toBeUndefined();
    expect(m.db.select().from(ruleSettings).all()).toEqual(settings);
    expect(m.db.all(sql`SELECT * FROM rule_attachments WHERE source_id = 'local:no-print'`)).toEqual(attachments);
    expect(readFileSync(join(m.home, "rules.json"), "utf8")).toBe(config);

    writeFileSync(path, text);
    runToEnd(m);
    expect(getLibraryRule(m.db, "local:no-print")).toBeDefined();
    expect(m.db.select().from(ruleSettings).all()).toEqual(settings);
    expect(m.db.all(sql`SELECT * FROM rule_attachments WHERE source_id = 'local:no-print'`)).toEqual(attachments);
  });

  it("preserves rows when the rules folder cannot be listed", async () => {
    const m = await machine();
    seed(m);
    runToEnd(m);
    renameSync(join(m.home, "rules"), join(m.home, "saved-rules"));
    writeFileSync(join(m.home, "rules"), "not a directory");
    expect(runToEnd(m).items.every(item => item.outcome === "keep")).toBe(true);
    expect(m.db.all(sql`SELECT rule_id FROM library_rules`)).toHaveLength(4);
    expect(readFileSync(join(m.home, "rules"), "utf8")).toBe("not a directory");
  });

  it("preserves a file edited after export planning, before the atomic write", async () => {
    const m = await machine();
    seed(m);
    runToEnd(m);
    upsertLibraryRule(m.db, m.options.installed, codeRule("local:no-print", { message: "Database edit" }), "code");
    const path = join(m.home, "rules", "no-print.json");
    const plan = planHomeRuleSync(m.db, m.options);
    const writer = migrationWriter(write => {
      if (write.kind === "write" && write.path === path) writeFileSync(path, JSON.stringify(codeRule("local:no-print", { message: "Concurrent file edit" })));
    }, m.home);
    expect(() => applyHomeRulePlan(m.db, m.options, plan, writer)).toThrow("changed after the sync was planned");
    expect(readFileSync(path, "utf8")).toContain("Concurrent file edit");
    expect(JSON.stringify(getLibraryRule(m.db, "local:no-print")?.document)).toContain("Database edit");
    expect(runToEnd(m).items.find(item => item.id === "local:no-print")?.outcome).toBe("refuse");
  });
});

describe("personalRulesIncompatibleWithReader", () => {
  it("allows mechanical rollback only for legacy readers and protects edits before the next sync", async () => {
    const m = await machine();
    seed(m);
    runToEnd(m);
    const ids = ["local:lonely", "local:no-print", "local:schema-talk", "loose-copy"];
    expect(personalRulesIncompatibleWithReader(m.home, "home-files-v1")).toEqual([]);
    expect(personalRulesIncompatibleWithReader(m.home, "legacy-database")).toEqual([]);
    expect(personalRulesIncompatibleWithReader(m.home, "modern-database")).toEqual(ids);

    writeFileSync(join(m.home, "rules", "no-print.json"), JSON.stringify(codeRule("local:no-print", { message: "Not synced yet" })));
    expect(personalRulesIncompatibleWithReader(m.home, "legacy-database")).toEqual(["local:no-print"]);
    const path = join(m.home, "rules.json");
    const config = JSON.parse(readFileSync(path, "utf8"));
    config.rules["local:lonely"].repositories = { [REPOSITORY]: ["api"] };
    writeFileSync(path, JSON.stringify(config));
    expect(personalRulesIncompatibleWithReader(m.home, "legacy-database")).toEqual(["local:lonely", "local:no-print"]);
    m.db.run(sql`DELETE FROM library_rules WHERE rule_id = 'local:schema-talk'`);
    expect(personalRulesIncompatibleWithReader(m.home, "legacy-database")).toEqual(["local:lonely", "local:no-print", "local:schema-talk"]);
    m.db.run(sql`UPDATE library_rules SET document_json = json_set(document_json, '$.rule.revision', 2) WHERE rule_id = 'loose-copy'`);
    expect(personalRulesIncompatibleWithReader(m.home, "legacy-database")).toEqual(ids);
  });

  it("names unsynchronized files even when no database or ownership marker exists", async () => {
    const home = await temporaryDirectory();
    mkdirSync(join(home, "rules"));
    writeFileSync(join(home, "rules", "new.json"), JSON.stringify(codeRule("local:new")));
    expect(personalRulesIncompatibleWithReader(home, "legacy-database")).toEqual(["local:new"]);
    expect(personalRulesIncompatibleWithReader(home, "modern-database")).toEqual(["local:new"]);
    expect(personalRulesIncompatibleWithReader(home, "home-files-v1")).toEqual([]);
    expect(existsSync(join(home, "rerail.sqlite"))).toBe(false);
  });

  it("reads a legacy schema while another connection's additive table is uncommitted, without upgrading it", async () => {
    const m = await machine();
    seed(m);
    m.db.run(sql`DROP TABLE home_rule_records`);
    m.db.$client.exec("BEGIN; CREATE TABLE home_rule_records (uncommitted TEXT)");
    try {
      expect(personalRulesIncompatibleWithReader(m.home, "legacy-database")).toEqual([]);
      const reader = openSqliteDatabase(m.db.$client.name, { readonly: true });
      try {
        expect(getLibraryRule(reader, "local:no-print")).toBeDefined();
        expect(planHomeRuleSync(reader, m.options).states).toHaveLength(4);
        expect(reader.all(sql`SELECT name FROM sqlite_master WHERE name = 'home_rule_records'`)).toEqual([]);
      } finally {
        reader.$client.close();
      }
    } finally {
      m.db.$client.exec("ROLLBACK");
    }
    expect(m.db.all(sql`SELECT name FROM sqlite_master WHERE name = 'home_rule_records'`)).toEqual([]);
  });

  it("does not upgrade or write a database whose creator has not committed any table", async () => {
    const home = await temporaryDirectory();
    const path = join(home, "rerail.sqlite");
    const creator = openSqliteDatabase(path);
    creator.$client.exec("BEGIN; CREATE TABLE library_rules (rule_id TEXT)");
    try {
      expect(pendingMigrations({ home, repository: undefined, coreVersion: "0.3.0" })).toEqual([]);
      expect(personalRulesIncompatibleWithReader(home, "legacy-database")).toEqual([]);
      expect(personalRulesIncompatibleWithReader(home, "modern-database")).toEqual([]);
      const observer = openSqliteDatabase(path, { readonly: true });
      try {
        expect(observer.all(sql`SELECT name FROM sqlite_master`)).toEqual([]);
      } finally {
        observer.$client.close();
      }
      expect(creator.$client.inTransaction).toBe(true);
    } finally {
      creator.$client.exec("ROLLBACK");
      creator.$client.close();
    }
  });

  it("reads absent and unmigrated homes without upgrading, then names authored edits including JSON", async () => {
    const home = await temporaryDirectory();
    expect(personalRulesIncompatibleWithReader(home, "legacy-database")).toEqual([]);
    const m = await machine();
    seed(m);
    runToEnd(m);
    expect(personalRulesIncompatibleWithReader(m.home, "legacy-database")).toEqual([]);
    const path = join(m.home, "rules", "no-print.json");
    writeFileSync(path, JSON.stringify(codeRule("local:no-print", { message: "Authored edit" })));
    runToEnd(m);
    expect(personalRulesIncompatibleWithReader(m.home, "legacy-database")).toEqual(["local:no-print"]);
    expect(m.db.all<{ document_json: string }>(sql`SELECT document_json FROM library_rules WHERE rule_id = 'local:no-print'`)[0]!.document_json).not.toContain("Authored edit");
  });

  it("clears the kind lock on confirmed file removal so the same id can be recreated as another kind", async () => {
    const m = await machine();
    upsertLibraryRule(m.db, m.options.installed, conversation("local:reuse-kind"), "conversation");
    runToEnd(m);
    const jsonFile = join(m.home, "rules", "reuse-kind.json");
    expect(existsSync(jsonFile)).toBe(true);
    rmSync(jsonFile);
    const first = syncHomeRules(m.db, m.options, migrationWriter(undefined, m.home));
    expect(first.plan.states.find(state => state.id === "local:reuse-kind")?.decision).toBe("missing");
    const confirmed = syncHomeRules(m.db, { ...m.options, confirmedMissing: new Set(["local:reuse-kind"]) }, migrationWriter(undefined, m.home));
    expect(confirmed.items.filter(item => item.outcome === "refuse")).toEqual([]);
    expect(getLibraryRule(m.db, "local:reuse-kind")).toBeUndefined();

    writeFileSync(join(m.home, "rules", "reuse-kind.json"), JSON.stringify(codeRule("local:reuse-kind", { message: "Now a code rule" })));
    const recreated = syncHomeRules(m.db, m.options, migrationWriter(undefined, m.home));
    expect(recreated.items.filter(item => item.outcome === "refuse")).toEqual([]);
    expect(getLibraryRule(m.db, "local:reuse-kind")?.document.kind).toBe("code");
  });
});

describe("withHomeRulesLock", () => {
  it("lets one sync of a home run at a time", async () => {
    const home = await temporaryDirectory();
    const order: string[] = [];
    const { promise: held, resolve: release } = Promise.withResolvers<void>();
    const { promise: entered, resolve: enter } = Promise.withResolvers<void>();
    const first = withHomeRulesLock(home, async () => {
      order.push("first in");
      enter();
      await held;
      order.push("first out");
    });
    await entered;
    // An immediate OS acquisition proves contention without assuming how many event-loop turns acquisition takes.
    const contender = await loadNativeBinding().lockExclusive(join(home, "locks", "home-rules.lock"), 0);
    try {
      expect(contender).toBeNull();
    } finally {
      contender?.release();
      release();
    }
    await first;
    const second = withHomeRulesLock(home, async () => {
      order.push("second in");
    });
    await second;
    expect(order).toEqual(["first in", "first out", "second in"]);
  });
});
