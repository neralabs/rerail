/**
 * The personal-rules sync on a real database and Rerail home: the first migration of every 0.2.x database rule into
 * files, each side's change carried to the other, conflicts kept, and a run stopped before any one of its writes
 * finishing on the next run with nothing written twice and nothing lost. The writer here throws before its Nth write,
 * which is where a crash between two writes leaves the files and the database (each write itself is atomic).
 */
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { sql } from "drizzle-orm";
import { describe, expect, it } from "vitest";
import { syncHomeRules, withHomeRulesLock, type HomeRulesWriter, type HomeRuleSyncOptions } from "../../../../src/engine/catalog/home-rules/home-rule-sync.js";
import { HOME_RULES_SCHEMA } from "../../../../src/engine/catalog/home-rules/home-rules-file.js";
import { createdRulesDirectory, readCreatedRerailRule, type StoredRerailRule } from "../../../../src/engine/catalog/rerail-rules/created-rerail-rule.js";
import { addAttachment } from "../../../../src/engine/catalog/rule-configuration.js";
import { getLibraryRule, storeLibraryRule, upsertLibraryRule } from "../../../../src/engine/catalog/rule-library.js";
import { openRerailDatabase, type RerailDatabase } from "../../../../src/engine/storage/database.js";
import { libraryRules, ruleSettings } from "../../../../src/engine/storage/schema.js";
import {
  addRepository,
  codeRule,
  conversation,
  OTHER_REPOSITORY,
  REPOSITORY,
  temporaryDirectory,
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
    write(path, text) {
      if (existsSync(path) && readFileSync(path, "utf8") === text) return;
      before();
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, text);
    },
    remove(path) {
      if (!existsSync(path)) return;
      before();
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
  const home = await temporaryDirectory();
  const db = openRerailDatabase(join(home, "rerail.sqlite"));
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
    records: db.all(sql`SELECT rule_id, file_name, helpers_json, text_digest, entry_digest, row_digest, pending_text_digest FROM home_rule_records ORDER BY rule_id`),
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
  it("names the original it switched off, and turns the original back on when asked", async () => {
    const m = await machine();
    addRepository(m.db, REPOSITORY);
    upsertLibraryRule(m.db, m.options.installed, codeRule("loose-copy"), "code", { copiedFromRuleId: "loose" });
    m.db.insert(ruleSettings).values({ ownerKind: "repository", ownerId: REPOSITORY, folder: "", targetKind: "rule", targetId: "loose", on: false, updatedAt: 1 }).run();
    // What a 0.2 copy whose text this Rerail refuses reads as: a row that does not read.
    m.db.run(sql`UPDATE library_rules SET document_json = json_set(document_json, '$.rule.clauses', json('[]')) WHERE rule_id = 'loose-copy'`);

    const { items } = runToEnd(m);
    expect(items.find(item => item.kind === "setting")).toMatchObject({ id: `loose@${REPOSITORY}`, outcome: "refuse", fix: expect.stringContaining("original:loose-copy=on") });

    runToEnd(m, { ...m.options, answers: new Map([["original:loose-copy", "on"]]) });
    expect(m.db.select().from(ruleSettings).all()).toEqual([]);
  });
});

describe("withHomeRulesLock", () => {
  it("lets one sync of a home run at a time", async () => {
    const home = await temporaryDirectory();
    const order: string[] = [];
    const { promise: held, resolve: release } = Promise.withResolvers<void>();
    const first = withHomeRulesLock(home, async () => {
      order.push("first in");
      await held;
      order.push("first out");
    });
    await new Promise(resolve => setImmediate(resolve));
    const second = withHomeRulesLock(home, async () => {
      order.push("second in");
    });
    await new Promise(resolve => setImmediate(resolve));
    expect(order).toEqual(["first in"]);
    release();
    await Promise.all([first, second]);
    expect(order).toEqual(["first in", "first out", "second in"]);
  });
});
