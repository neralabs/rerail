import { execFileSync } from "node:child_process";
import Database from "better-sqlite3";
import { describe, expect, it, vi } from "vitest";
import { runRuleApproveCommand } from "../../../src/cli/index.js";
import { exportRulesDump, importRulesDump } from "../../../src/engine/catalog/rule-bootstrap.js";
import { approve, isApproved, ruleSubject } from "../../../src/engine/catalog/rule-approval.js";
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
  temporaryDirectory,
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

  /** `rerail rules approve broken good` where library rule broken's stored document is no JSON: its exit code and output. */
  async function approveBrokenAndGood(db: Awaited<ReturnType<typeof temporaryDatabase>>): Promise<{ code: number; printed: string }> {
    for (const id of ["broken", "good"]) upsertLibraryRule(db, ruleCatalog, codeRule(id), "code");
    // Its first byte changed, as a damaged file leaves it.
    const text = db.$client.prepare("SELECT document_json FROM library_rules WHERE rule_id = 'broken'").pluck().get() as string;
    db.$client.prepare("UPDATE library_rules SET document_json = ? WHERE rule_id = 'broken'").run(`[${text.slice(1)}`);
    const repo = await temporaryDirectory();
    execFileSync("git", ["init", "-q", "-b", "main"], { cwd: repo });
    let printed = "";
    const stdout = { write: (line: string) => { printed += line; } };
    const code = runRuleApproveCommand(["broken", "good", "--repo", repo], () => "usage", { stdout }, db.$client.name);
    return { code, printed };
  }

  it("rerail rules approve says a library rule whose stored document is no JSON runs nowhere, approves it not, and the others", async () => {
    const db = await temporaryDatabase();

    expect(await approveBrokenAndGood(db)).toEqual({
      code: 1,
      printed: expect.stringMatching(
        /^● broken has content that is no JSON object \(.+\), which only a damaged file or a hand edit leaves; it runs nowhere and is not approved\n● good \(code rule\) has this content:\n[^●]+● Approved rule good: .+\n$/u,
      ),
    });
    expect(db.$client.prepare("SELECT subject_id FROM rule_approvals ORDER BY subject_id").pluck().all()).toEqual(["good"]);
  });

  it("leaves a library rule rerail rules approve could not show waiting once its document is written again as it was", async () => {
    const db = await temporaryDatabase();
    await approveBrokenAndGood(db);

    const written = upsertLibraryRule(db, ruleCatalog, codeRule("broken"), "code");

    expect(isApproved(db, ruleSubject("broken", written.payloadHash))).toBe(false);
  });
});

describe("copyRerailRuleToLibrary", () => {
  it("adds the copy wherever the original is present, and its first approval switches the original off there", async () => {
    const db = await repositoryWithLintPack(["web", "api"]);
    const edited = codeRule("ignored", { message: "No print, ever" });

    const copied = copyRerailRuleToLibrary(db, ruleCatalog, REPOSITORY, "no-console", edited);
    expect(copied.rule).toMatchObject({ copiedFromRuleId: "no-console", document: { rule: { id: "no-console-copy" } } });
    expect(copied.folders).toEqual(["api", "web"]);
    expect(copyRerailRuleToLibrary(db, ruleCatalog, REPOSITORY, "no-console", edited).rule.document.rule.id).toBe("no-console-copy-2");
    const rulesAt = () => loadCheckoutRuleSet(db, ruleCatalog, checkout(CHECKOUT), RUNNING, []).rulesFor("web/a.ts")
      .map(rule => [rule.document.rule.id, rule.source.kind, rule.on, rule.mode]);

    // Until a person approves a copy, it runs in Log and the original keeps running: writing a copy weakens nothing.
    expect(rulesAt()).toEqual([
      ["no-console", "pack", true, "steer"],
      ["no-console-copy", "library_rule", true, "log"],
      ["no-console-copy-2", "library_rule", true, "log"],
      ["no-var", "pack", false, "log"],
    ]);

    approve(db, ruleSubject("no-console-copy", copied.rule.payloadHash));
    expect(rulesAt()).toEqual([
      ["no-console", "pack", false, "steer"],
      ["no-console-copy", "library_rule", true, "block"],
      ["no-console-copy-2", "library_rule", true, "log"],
      ["no-var", "pack", false, "log"],
    ]);

    // Only the first approval switches it off: a person who turns the original back on keeps it on through later ones.
    setRuleSetting(db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "web", targetKind: "rule", targetId: "no-console", on: true, mode: null });
    const edit = upsertLibraryRule(db, ruleCatalog, codeRule("no-console-copy", { message: "No print, at all" }), "code");
    approve(db, ruleSubject("no-console-copy", edit.payloadHash));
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

  it("leaves the original following the rule catalog", async () => {
    const db = await repositoryWithLintPack([""]);
    const copied = copyRerailRuleToLibrary(db, ruleCatalog, REPOSITORY, "no-console", codeRule("x", { message: "edited" }));
    approve(db, ruleSubject(copied.rule.document.rule.id, copied.rule.payloadHash));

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
    // The builder's rules are on Block unless they name another mode. Approvals are this machine's: the imported rule
    // waits for one here.
    expect(importRulesDump(target, ruleCatalog, dump)).toEqual({ library: 1, repositories: 1, onBlock: ["mine"], approved: [], waiting: ["mine"] });

    expect(exportRulesDump(target, new Date(0)).repositories).toEqual(exportRulesDump(source, new Date(0)).repositories);
    expect(getLibraryRule(target, "mine")?.document).toEqual(getLibraryRule(source, "mine")?.document);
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

    expect(importRulesDump(source, withShared, dump)).toEqual({ library: 1, repositories: 0, onBlock: [], approved: [], waiting: ["shared"] });
    const target = await temporaryDatabase();
    expect(importRulesDump(target, withShared, dump)).toEqual({ library: 1, repositories: 0, onBlock: [], approved: [], waiting: ["shared"] });
    expect(getLibraryRule(target, "shared")?.document.rule.mode).toBe("steer");
  });

  it("approves each imported rule not approved here with approve, as rerail rules import --approve does", async () => {
    const source = await repositoryWithLintPack(["web"]);
    const mine = upsertLibraryRule(source, ruleCatalog, codeRule("mine"), "code");
    copyRerailRuleToLibrary(source, ruleCatalog, REPOSITORY, "no-console", codeRule("x", { message: "edited" }));
    const dump = JSON.parse(JSON.stringify(exportRulesDump(source))) as unknown;

    const target = await temporaryDatabase();
    expect(importRulesDump(target, ruleCatalog, dump, { approve: true })).toMatchObject({ approved: ["mine", "no-console-copy"], waiting: [] });
    expect(isApproved(target, ruleSubject("mine", mine.payloadHash))).toBe(true);
    // The copy's first approval switches its original off where the imported configuration adds the copy.
    const rules = loadCheckoutRuleSet(target, ruleCatalog, checkout(CHECKOUT), RUNNING, []).rulesFor("web/a.ts");
    expect(rules.map(rule => [rule.document.rule.id, rule.on])).toEqual([["no-console", false], ["no-console-copy", true], ["no-var", false]]);
    // Content approved already is not approved again.
    expect(importRulesDump(target, ruleCatalog, dump, { approve: true })).toMatchObject({ approved: [], waiting: [] });
  });

  it("imports a repository listed under one of this machine's aliases into the repository that holds the alias", async () => {
    const source = await repositoryWithLintPack(["web"]);
    const dump = JSON.parse(JSON.stringify(exportRulesDump(source))) as unknown;
    const target = await temporaryDatabase();
    addRepository(target, "remote:github.com/acme/app-renamed");
    target.update(repositories).set({ aliases: [REPOSITORY] }).run();

    expect(importRulesDump(target, ruleCatalog, dump)).toEqual({ library: 0, repositories: 1, onBlock: [], approved: [], waiting: [] });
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
