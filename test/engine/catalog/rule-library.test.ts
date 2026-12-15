import Database from "better-sqlite3";
import { eq } from "drizzle-orm";
import { describe, expect, it, vi } from "vitest";
import { loadPersonalCatalog, personalHomeForDatabase } from "../../../src/engine/catalog/personal-rules/personal-pack.js";
import { exportRulesDump, importRulesDump } from "../../../src/engine/catalog/rule-bootstrap.js";
import {
  addAttachment,
  loadCheckoutRuleSet,
  setRuleSetting,
  setUpRepository,
} from "../../../src/engine/catalog/rule-configuration.js";
import {
  copyRerailRuleToLibrary,
  getLibraryRule,
  listLibraryRules,
  quarantinedLibraryRules,
  removeLibraryRule,
  upsertLibraryRule,
  writeLibraryRule,
} from "../../../src/engine/catalog/rule-library.js";
import { libraryRules, repositories, ruleAttachments, ruleSettings } from "../../../src/engine/storage/schema.js";
import {
  addRepository,
  checkout,
  conversation,
  codeRule,
  REPOSITORY,
  RUNNING,
  temporaryDatabase,
  testBundle,
} from "../../support/rule-configuration-builders.js";

const ruleCatalog = testBundle();
const CHECKOUT = "/work/app";

async function repositoryWithLintPack(folders: readonly string[]) {
  const db = await temporaryDatabase();
  addRepository(db, REPOSITORY);
  setUpRepository(db, REPOSITORY, { packs: folders.map(folder => ({ packId: "lint", folder })) });
  return db;
}

describe("library rules", () => {
  it("rejects a By Rerail rule id and keeps one kind per id", async () => {
    const db = await temporaryDatabase();
    expect(() => upsertLibraryRule(db, ruleCatalog, codeRule("no-console"), "code")).toThrow(/By Rerail rule id/u);

    upsertLibraryRule(db, ruleCatalog, codeRule("mine"), "code");
    expect(() => upsertLibraryRule(db, ruleCatalog, conversation("mine"), "conversation")).toThrow(/exists with kind code/u);
    expect(getLibraryRule(db, "mine")?.document.kind).toBe("code");
  });

  it("bumps a conversation rule's revision on each write and removes everything that points at a rule", async () => {
    const db = await repositoryWithLintPack([""]);
    upsertLibraryRule(db, ruleCatalog, conversation("chat"), "conversation");
    expect(upsertLibraryRule(db, ruleCatalog, conversation("chat"), "conversation").revision).toBe(2);
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "api", sourceKind: "library_rule", sourceId: "chat" });
    setRuleSetting(db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "api", targetKind: "rule", targetId: "chat", on: false, mode: null });

    expect(removeLibraryRule(db, "chat")).toBe(true);
    expect(db.select().from(ruleAttachments).all().map(row => row.sourceKind)).toEqual(["pack"]);
    expect(db.select().from(ruleSettings).all()).toEqual([]);
    upsertLibraryRule(db, ruleCatalog, codeRule("chat"), "code");
    expect(removeLibraryRule(db, "chat")).toBe(true);
    expect(removeLibraryRule(db, "chat")).toBe(false);
  });

  it("reports an unreadable row as quarantined and leaves it out of reads", async () => {
    const db = await temporaryDatabase();
    upsertLibraryRule(db, ruleCatalog, codeRule("good"), "code");
    db.insert(libraryRules).values({
      ruleId: "broken", kind: "code", document: { kind: "code", rule: { id: "broken" } } as never,
      revision: 1, payloadHash: "x", createdAt: 1, updatedAt: 1,
    }).run();

    expect(listLibraryRules(db).map(rule => rule.document.rule.id)).toEqual(["good"]);
    expect(quarantinedLibraryRules(db)).toEqual([expect.objectContaining({ ruleId: "broken", owner: "library" })]);
  });

  it("quarantines a row the schema accepts and the engine refuses, and refuses to export it", async () => {
    const db = await temporaryDatabase();
    upsertLibraryRule(db, ruleCatalog, codeRule("good"), "code");
    // Python has no `this`: the schema reads resolves.this as a shape, the engine refuses it for the language.
    const refused = {
      format: "rerail.policy/v1", id: "python-this", revision: 1, mode: "steer",
      clauses: [{
        id: "check",
        violation: { code: "TEST", anchor: "witness.span", message: "Test" },
        forbid: { ast: { language: "python", rule: { kind: "identifier", resolves: { this: "global" } } } },
      }],
    };
    db.insert(libraryRules).values({
      ruleId: "python-this", kind: "code", document: { kind: "code", rule: refused } as never,
      revision: 1, payloadHash: "x", createdAt: 1, updatedAt: 1,
    }).run();

    expect(listLibraryRules(db).map(rule => rule.document.rule.id)).toEqual(["good"]);
    expect(getLibraryRule(db, "python-this")).toBeUndefined();
    expect(quarantinedLibraryRules(db)).toEqual([{ ruleId: "python-this", kind: "code", owner: "library", reason: expect.stringMatching(/this/u) }]);
    expect(() => exportRulesDump(db)).toThrow(/cannot export 1 quarantined library rule/u);
  });

  it("quarantines a row whose stored document is no JSON, names it once, reads the others and lets a write mend it", async () => {
    const db = await temporaryDatabase();
    for (const id of ["good", "broken"]) upsertLibraryRule(db, ruleCatalog, codeRule(id), "code");
    upsertLibraryRule(db, ruleCatalog, conversation("chat"), "conversation");
    // Its first byte changed, as a damaged file leaves it.
    const text = db.$client.prepare("SELECT document_json FROM library_rules WHERE rule_id = 'broken'").pluck().get() as string;
    db.$client.prepare("UPDATE library_rules SET document_json = ? WHERE rule_id = 'broken'").run(`[${text.slice(1)}`);
    const log = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    try {
      expect(listLibraryRules(db).map(rule => rule.document.rule.id)).toEqual(["chat", "good"]);
      expect(getLibraryRule(db, "broken")).toBeUndefined();
      expect(quarantinedLibraryRules(db)).toEqual([{
        ruleId: "broken", kind: "code", owner: "library",
        reason: expect.stringMatching(/^its document in the database is no JSON object \(.+\), which only a damaged file or a hand edit leaves$/u),
      }]);
      expect(() => exportRulesDump(db)).toThrow(/cannot export 1 quarantined library rule/u);
      expect(log.mock.calls.map(([line]) => String(line))).toEqual([expect.stringMatching(
        /^rerail: .+rerail\.sqlite: library rule broken is quarantined and runs nowhere: the document_json of its row is no JSON object \(.+\)/u,
      )]);
    } finally {
      log.mockRestore();
    }

    upsertLibraryRule(db, ruleCatalog, codeRule("broken"), "code");
    expect(listLibraryRules(db).map(rule => rule.document.rule.id)).toEqual(["broken", "chat", "good"]);
    expect(quarantinedLibraryRules(db)).toEqual([]);
  });

});

describe("copyRerailRuleToLibrary", () => {
  it("adds the copy wherever the original is present, and switches the original off there", async () => {
    const db = await repositoryWithLintPack(["web", "api"]);
    const edited = codeRule("ignored", { message: "No print, ever" });

    const copied = copyRerailRuleToLibrary(db, ruleCatalog, REPOSITORY, "no-console", edited);
    expect(copied.rule).toMatchObject({ copiedFromRuleId: "no-console", document: { rule: { id: "no-console-copy" } } });
    expect(copied.folders).toEqual(["api", "web"]);
    expect(copyRerailRuleToLibrary(db, ruleCatalog, REPOSITORY, "no-console", edited).rule.document.rule.id).toBe("no-console-copy-2");
    const rulesAt = () => loadCheckoutRuleSet(db, ruleCatalog, checkout(CHECKOUT), RUNNING, []).rulesFor("web/a.ts")
      .map(rule => [rule.document.rule.id, rule.source.kind, rule.on, rule.mode]);

    // Each copy runs as it is set, at once, and the original no longer runs beside it.
    expect(rulesAt()).toEqual([
      ["no-console", "pack", false, "steer"],
      ["no-console-copy", "library_rule", true, "block"],
      ["no-console-copy-2", "library_rule", true, "block"],
      ["no-var", "pack", false, "log"],
    ]);
    expect(loadCheckoutRuleSet(db, ruleCatalog, checkout(CHECKOUT), RUNNING, []).rulesFor("api/a.ts")[0]).toMatchObject({ document: { rule: { id: "no-console" } }, on: false });

    // Only making the copy switches it off: a person who turns the original back on keeps it on through later edits.
    setRuleSetting(db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "web", targetKind: "rule", targetId: "no-console", on: true, mode: null });
    upsertLibraryRule(db, ruleCatalog, codeRule("no-console-copy", { message: "No print, at all" }), "code");
    expect(rulesAt()[0]).toEqual(["no-console", "pack", true, "steer"]);
  });

  it("reads a .rerail copy before taking the write lock, and reads it again when another writer took its id meanwhile", async () => {
    const db = await repositoryWithLintPack([""]);
    const readUnder: string[] = [];
    const edited = (id: string) => {
      // Another writer, waiting not at all, gets the lock while the copy is read.
      const other = new Database(db.$client.name, { timeout: 0 });
      other.exec("BEGIN IMMEDIATE");
      other.exec("ROLLBACK");
      other.close();
      if (readUnder.push(id) === 1) upsertLibraryRule(db, ruleCatalog, codeRule(id), "code");
      return { kind: "code" as const, rule: codeRule(id, { message: "edited" }) };
    };

    const copied = copyRerailRuleToLibrary(db, ruleCatalog, REPOSITORY, "no-console", edited);

    expect(readUnder).toEqual(["no-console-copy", "no-console-copy-2"]);
    expect(copied.rule).toMatchObject({ copiedFromRuleId: "no-console", document: { rule: { id: "no-console-copy-2" } } });
    expect(getLibraryRule(db, "no-console-copy")?.copiedFromRuleId).toBeNull();
  });

  it("switches the original off with a person's setting, so calibrating the lint config never turns it back on", async () => {
    const db = await repositoryWithLintPack([""]);
    setRuleSetting(db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "", targetKind: "rule", targetId: "no-console", on: true, mode: "log", origin: "lint-config" });

    copyRerailRuleToLibrary(db, ruleCatalog, REPOSITORY, "no-console", codeRule("x", { message: "edited" }));

    expect(db.select({ on: ruleSettings.on, mode: ruleSettings.mode, origin: ruleSettings.origin }).from(ruleSettings)
      .where(eq(ruleSettings.targetId, "no-console")).all()).toEqual([{ on: false, mode: "log", origin: null }]);
  });

  it("leaves the original following the rule catalog", async () => {
    const db = await repositoryWithLintPack([""]);
    copyRerailRuleToLibrary(db, ruleCatalog, REPOSITORY, "no-console", codeRule("x", { message: "edited" }));

    const updated = testBundle({ noConsoleRevision: 2 });
    const original = loadCheckoutRuleSet(db, updated, checkout(CHECKOUT), RUNNING, []).rulesFor("a.ts")
      .find(rule => rule.document.rule.id === "no-console");
    expect(original).toMatchObject({ revision: 2, on: false, source: { kind: "pack" } });
  });

  it("lets a library rule win over a later bundled rule with its id", async () => {
    const db = await repositoryWithLintPack([]);
    writeLibraryRule(db, testBundle(), { kind: "code", rule: codeRule("shared", { mode: "log" }) });
    const later = testBundle();
    const withShared = { ...later, documents: new Map([...later.documents, ["shared", { kind: "code" as const, rule: codeRule("shared") }]]) };
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "rerail_rule", sourceId: "shared" });
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "lib", sourceKind: "library_rule", sourceId: "shared" });

    const rules = loadCheckoutRuleSet(db, withShared, checkout(CHECKOUT), RUNNING, []);
    expect(rules.unavailable).toEqual([{ sourceKind: "rerail_rule", sourceId: "shared", folder: "", reason: "conflicts-with-library" }]);
    expect(rules.rulesFor("a.ts")).toEqual([]);
    expect(rules.rulesFor("lib/a.ts").map(rule => [rule.source.kind, rule.mode])).toEqual([["library_rule", "log"]]);
  });
});

describe("rules dump", () => {
  it("round-trips the library and repository configuration, keeping this machine's start state", async () => {
    const source = await repositoryWithLintPack(["web"]);
    upsertLibraryRule(source, ruleCatalog, codeRule("mine"), "code");
    addAttachment(source, { repositoryKey: REPOSITORY, folder: "api", sourceKind: "library_rule", sourceId: "mine" });
    setRuleSetting(source, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "web", targetKind: "pack", targetId: "lint", on: null, mode: "log" });
    setRuleSetting(source, { owner: { kind: "checkout", checkoutPath: CHECKOUT }, folder: "", targetKind: "pack", targetId: "lint", on: false, mode: null });
    const dump = JSON.parse(JSON.stringify(exportRulesDump(source))) as unknown;

    const target = await temporaryDatabase();
    addRepository(target, REPOSITORY);
    target.update(repositories).set({ started: true }).run();
    addAttachment(target, { repositoryKey: REPOSITORY, folder: "", sourceKind: "rerail_rule", sourceId: "loose" });
    // The builder's rules are on Block unless they name another mode.
    expect(importRulesDump(target, ruleCatalog, dump)).toMatchObject({ library: 1, repositories: 1, onBlock: ["mine"] });

    expect(exportRulesDump(target, new Date(0)).repositories).toEqual(exportRulesDump(source, new Date(0)).repositories);
    expect(loadPersonalCatalog(personalHomeForDatabase(target.$client.name)!).rules.get("mine")?.document).toEqual(getLibraryRule(source, "mine")?.document);
    expect(target.select().from(repositories).get()?.started).toBe(true);
    expect(target.select().from(ruleSettings).all().map(row => row.ownerKind)).toEqual(["repository"]);
  });

  it("round-trips suppressions and config, writes neither when unset, and imports a setting from a dump that predates them", async () => {
    const source = await repositoryWithLintPack(["web"]);
    const owner = { kind: "repository" as const, repositoryKey: REPOSITORY };
    setRuleSetting(source, { owner, folder: "web", targetKind: "pack", targetId: "lint", on: null, mode: null, suppressions: "ignore" });
    setRuleSetting(source, { owner, folder: "", targetKind: "rule", targetId: "no-console", on: null, mode: "log", config: { word: "alert" } });
    const exported = exportRulesDump(source, new Date(0));
    expect(exported.repositories[0]!.settings).toEqual([
      { folder: "", targetKind: "rule", targetId: "no-console", on: null, mode: "log", config: { word: "alert" } },
      { folder: "web", targetKind: "pack", targetId: "lint", on: null, mode: null, suppressions: "ignore" },
    ]);

    const target = await temporaryDatabase();
    importRulesDump(target, ruleCatalog, JSON.parse(JSON.stringify(exported)) as unknown);
    expect(exportRulesDump(target, new Date(0)).repositories).toEqual(exported.repositories);

    const older = { ...exported, repositories: [{ ...exported.repositories[0]!, settings: [{ folder: "web", targetKind: "pack", targetId: "lint", on: false, mode: null }] }] };
    importRulesDump(target, ruleCatalog, JSON.parse(JSON.stringify(older)) as unknown);
    expect(target.select({ suppressions: ruleSettings.suppressions, config: ruleSettings.config, on: ruleSettings.on }).from(ruleSettings).all())
      .toEqual([{ suppressions: null, config: null, on: false }]);
  });

  it("keeps a library rule that a later release bundles editable, and round-trips it through a dump", async () => {
    const source = await temporaryDatabase();
    writeLibraryRule(source, testBundle(), { kind: "code", rule: codeRule("shared", { mode: "log" }) });
    const later = testBundle();
    const withShared = { ...later, documents: new Map([...later.documents, ["shared", { kind: "code" as const, rule: codeRule("shared") }]]) };
    expect(upsertLibraryRule(source, withShared, codeRule("shared", { mode: "steer" }), "code").document.rule.mode).toBe("steer");
    const dump = JSON.parse(JSON.stringify(exportRulesDump(source))) as unknown;

    expect(importRulesDump(source, withShared, dump)).toMatchObject({ library: 1, repositories: 0, onBlock: [] });
    const target = await temporaryDatabase();
    expect(importRulesDump(target, withShared, dump)).toMatchObject({ library: 1, repositories: 0, onBlock: [] });
    expect(loadPersonalCatalog(personalHomeForDatabase(target.$client.name)!).rules.get("shared")?.document.rule.mode).toBe("steer");
  });

  it("switches off the original of a copy a dump adds where the dump sets no on for it there, as an older Rerail's dump of a copy still waiting", async () => {
    const source = await repositoryWithLintPack(["web"]);
    copyRerailRuleToLibrary(source, ruleCatalog, REPOSITORY, "no-console", codeRule("x", { message: "edited" }));
    type Setting = { targetKind: string; targetId: string; folder: string; on: boolean | null; mode: string | null; origin?: string };
    const dump = JSON.parse(JSON.stringify(exportRulesDump(source))) as { repositories: Array<{ settings: Setting[] }> };
    // An older Rerail left the copy waiting for its first approval, with the original still on: the dump has no off for
    // it, only the mode the lint config gave it.
    const settings = dump.repositories[0]!.settings;
    dump.repositories[0]!.settings = [
      ...settings.filter(setting => setting.targetId !== "no-console"),
      { targetKind: "rule", targetId: "no-console", folder: "web", on: null, mode: "log", origin: "lint-config" },
    ];
    const onAt = (db: Awaited<ReturnType<typeof temporaryDatabase>>) => loadCheckoutRuleSet(db, ruleCatalog, checkout(CHECKOUT), RUNNING, [])
      .rulesFor("web/a.ts").map(rule => [rule.document.rule.id, rule.on]);

    const target = await temporaryDatabase();
    importRulesDump(target, ruleCatalog, dump);
    expect(onAt(target)).toEqual([["no-console", false], ["no-console-copy", true], ["no-var", false]]);
    // A person's setting: calibrating the lint config never turns the original back on.
    expect(target.select({ on: ruleSettings.on, mode: ruleSettings.mode, origin: ruleSettings.origin }).from(ruleSettings)
      .where(eq(ruleSettings.targetId, "no-console")).all()).toEqual([{ on: false, mode: "log", origin: null }]);

    // A dump that turns the original on there keeps it on.
    dump.repositories[0]!.settings = [...settings.filter(setting => setting.targetId !== "no-console"),
      { targetKind: "rule", targetId: "no-console", folder: "web", on: true, mode: null }];
    const kept = await temporaryDatabase();
    importRulesDump(kept, ruleCatalog, dump);
    expect(onAt(kept)).toEqual([["no-console", true], ["no-console-copy", true], ["no-var", false]]);
  });

  it("imports a repository listed under one of this machine's aliases into the repository that holds the alias", async () => {
    const source = await repositoryWithLintPack(["web"]);
    const dump = JSON.parse(JSON.stringify(exportRulesDump(source))) as unknown;
    const target = await temporaryDatabase();
    addRepository(target, "remote:github.com/acme/app-renamed");
    target.update(repositories).set({ aliases: [REPOSITORY] }).run();

    expect(importRulesDump(target, ruleCatalog, dump)).toMatchObject({ library: 0, repositories: 1, onBlock: [] });
    expect(target.select({ key: repositories.repositoryKey, aliases: repositories.aliases }).from(repositories).all())
      .toEqual([{ key: "remote:github.com/acme/app-renamed", aliases: [REPOSITORY] }]);
    expect(target.select({ key: ruleAttachments.repositoryKey, folder: ruleAttachments.folder }).from(ruleAttachments).all())
      .toEqual([{ key: "remote:github.com/acme/app-renamed", folder: "web" }]);
  });

  it("names what the dump puts on Block, library rules and repository settings, each once", async () => {
    const source = await repositoryWithLintPack(["web"]);
    upsertLibraryRule(source, ruleCatalog, codeRule("mine", { mode: "block" }), "code");
    upsertLibraryRule(source, ruleCatalog, codeRule("calm", { mode: "steer" }), "code");
    const owner = { kind: "repository" as const, repositoryKey: REPOSITORY };
    setRuleSetting(source, { owner, folder: "web", targetKind: "pack", targetId: "lint", on: null, mode: "block" });
    setRuleSetting(source, { owner, folder: "", targetKind: "rule", targetId: "mine", on: null, mode: "block" });
    const dump = JSON.parse(JSON.stringify(exportRulesDump(source))) as unknown;

    const report = importRulesDump(await temporaryDatabase(), ruleCatalog, dump);

    expect([...report.onBlock].sort()).toEqual(["mine", "pack lint"]);
  });
  it("imports nothing when a code rule does not compile", async () => {
    const db = await temporaryDatabase();
    const broken = { ...codeRule("broken"), clauses: [{ ...codeRule("broken").clauses[0], forbid: { regex: { pattern: "(", source: "file.content" } } }] };
    const dump = {
      version: 1,
      exportedAt: "now",
      library: [
        { kind: "code", rule: codeRule("fine"), revision: 1, copiedFromRuleId: null, createdAt: 1, updatedAt: 1 },
        { kind: "code", rule: broken, revision: 1, copiedFromRuleId: null, createdAt: 1, updatedAt: 1 },
      ],
      repositories: [],
    };
    expect(() => importRulesDump(db, ruleCatalog, dump)).toThrow();
    expect(listLibraryRules(db)).toEqual([]);
  });

  it("rejects a dump of another version", async () => {
    const db = await temporaryDatabase();
    expect(() => importRulesDump(db, ruleCatalog, { version: 5, exportedAt: "now", rules: [] })).toThrow(/v5 rules dump can't be imported/u);
  });
});
