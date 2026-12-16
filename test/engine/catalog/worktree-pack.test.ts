import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { mkdir, realpath, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { CheckoutOwners } from "../../../src/engine/catalog/checkout-owner.js";
import type { RuleCatalog } from "../../../src/engine/catalog/repository-model.js";
import { recordCheckout } from "../../../src/engine/catalog/repository-registry.js";
import { addAttachment, listRepositoryRules, loadCheckoutRuleSet, setRuleSetting } from "../../../src/engine/catalog/rule-configuration.js";
import { writeLibraryRule } from "../../../src/engine/catalog/rule-library.js";
import { WORKTREE_PACK_ID, worktreeRuleCatalog, worktreeRulesStamp } from "../../../src/engine/catalog/worktree-pack.js";
import type { RrDescription } from "../../../src/engine/rr/rr-runner.js";
import { READING_IN_BACKGROUND } from "../../../src/engine/rr/rr-rule-reads.js";
import type { AuditInput, AuditRecorder, AuditResult } from "../../../src/engine/audit/audit.js";
import { CheckoutCodeRuleRouter } from "../../../src/engine/code-rule/checkout-code-rule-router.js";
import { CheckoutCatalogs, startingCheckout } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { openRerailDatabase } from "../../../src/engine/storage/database.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import {
  addRepository,
  checkout,
  codeRule,
  REPOSITORY,
  RUNNING,
  temporaryDatabase,
  temporaryDirectory,
  testBundle,
} from "../../support/rule-configuration-builders.js";
import { symlinkOrSkip } from "../../support/platform/links.js";
import { runProgram } from "../../support/processes/run-program.js";

const cleanups: Array<() => Promise<void> | void> = [];
afterEach(async () => {
  for (const cleanup of cleanups.splice(0).reverse()) await cleanup();
});

/** A code rule forbidding `NEEDLE` in Python files, reporting `code`, as a person writes one into `.rerail/rules`. */
function needle(id: string, code: string, mode = "steer", message = `No ${code}`): unknown {
  return {
    format: "rerail.policy/v1", id, revision: 1, mode, description: `Keep ${code} out of Python files.`,
    scope: { include: ["**/*.py"], exclude: [] },
    clauses: [{ id: "needle", violation: { code, anchor: "witness.span", message }, forbid: { regex: { pattern: "NEEDLE", source: "file.content" } } }],
  };
}

/** A `.rerail` rule reporting each `print(...)` call in Python files, as a person writes one into `.rerail/rules`. */
function printRule(id: string, mode = "steer"): string {
  return [
    `.policy "${id}" revision 1`, '.description "Use logging, not print."', ".language python", `.mode ${mode}`, '.scope include "**/*.py"',
    '.violation P(at: node) code "P1" "no print"', 'P(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").', "",
  ].join("\n");
}

/** Reading a `.rerail` rule starts the runner's child, which reads core's library; on a loaded machine that takes seconds. */
const CHILD_TIMEOUT = 120_000;

/** Writes `files` (name → JSON value, or raw text) into `<root>/.rerail/rules`; returns the folder. */
function writeRules(root: string, files: Record<string, unknown>): string {
  const directory = join(root, ".rerail", "rules");
  mkdirSync(directory, { recursive: true });
  for (const [name, value] of Object.entries(files)) writeFileSync(join(directory, name), typeof value === "string" ? value : JSON.stringify(value));
  return directory;
}

function git(cwd: string, ...args: string[]): void {
  runProgram("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd });
}

describe("a worktree's own rules", () => {
  it("load as the worktree pack beside the installed packs, each document checked on its own", async context => {
    const root = await temporaryDirectory();
    const installed = testBundle();
    const directory = writeRules(root, {
      "a.json": needle("worktree-needle", "NEEDLE"),
      "b.json": needle("worktree-needle", "AGAIN"),
      "c.json": "{ not json",
      "d.json": { format: "rerail.policy/v1", id: "no-clauses", revision: 1, mode: "steer", clauses: [] },
      "e.json": needle("no-console", "CLASH"),
    });
    writeFileSync(join(directory, "notes.md"), "not a rule");

    const catalog = worktreeRuleCatalog(installed, root);

    expect(catalog.packs.get(WORKTREE_PACK_ID)).toMatchObject({
      publisher: "worktree", packageName: null,
      rules: [{ id: "worktree-needle", kind: "code", title: "Keep NEEDLE out of Python files.", mode: "steer", on: true }],
    });
    expect(catalog.packOf.get("worktree-needle")).toBe(WORKTREE_PACK_ID);
    // The installed packs are untouched.
    expect(catalog.packs.get("lint")).toBe(installed.packs.get("lint"));
    expect(catalog.documents.get("no-console")).toBe(installed.documents.get("no-console"));
    expect(catalog.digest).not.toBe(installed.digest);
    const skipped = [
      { file: "b.json", reason: "rule worktree-needle is already in a.json" },
      { file: "c.json", reason: expect.any(String) as string },
      { file: "d.json", reason: expect.stringMatching(/^clauses /u) as string },
      { file: "e.json", reason: "rule no-console is already in the installed pack lint" },
    ];
    const skippedFiles = (read: typeof catalog) => read.skipped.map(({ path, reason }) => ({ file: path.slice(directory.length + 1), reason }));
    expect(skippedFiles(catalog)).toEqual(skipped);

    // A link among the documents is skipped too; last, since a Windows machine that cannot make one skips the rest.
    symlinkOrSkip(context, join(directory, "a.json"), join(directory, "f.json"));
    expect(skippedFiles(worktreeRuleCatalog(installed, root))).toEqual([...skipped, { file: "f.json", reason: "it is not a regular file" }]);
  });

  it("are read again when a file changes, and leave the installed catalog itself when there are none", async () => {
    const root = await temporaryDirectory();
    const installed = testBundle();
    expect(worktreeRuleCatalog(installed, root)).toBe(installed);

    writeRules(root, { "a.json": needle("worktree-needle", "NEEDLE") });
    const first = worktreeRuleCatalog(installed, root);
    expect(worktreeRuleCatalog(installed, root)).toBe(first);

    writeRules(root, { "a.json": needle("worktree-needle", "NEEDLE", "log"), "b.json": needle("second", "SECOND") });
    const second = worktreeRuleCatalog(installed, root);
    expect(second.digest).not.toBe(first.digest);
    expect(second.packs.get(WORKTREE_PACK_ID)?.rules.map(rule => [rule.id, rule.mode])).toEqual([["worktree-needle", "log"], ["second", "steer"]]);
  });

  it("load a rule written in .rerail as the engine reads it, leave out one it refuses or one a pack's may not be, and are read again when it changes", { timeout: CHILD_TIMEOUT }, async () => {
    const root = await realpath(await temporaryDirectory());
    const installed = testBundle();
    const directory = writeRules(root, { "a.json": needle("worktree-needle", "NEEDLE") });
    const before = await worktreeRulesStamp(root);

    writeRules(root, {
      "local.rerail": printRule("worktree-no-print"),
      "on-block.rerail": printRule("worktree-on-block", "block"),
      "unread.rerail": "rule local\n",
    });
    const added = worktreeRuleCatalog(installed, root);
    expect(added.packs.get(WORKTREE_PACK_ID)?.rules).toEqual([
      expect.objectContaining({ id: "worktree-needle" }),
      { id: "worktree-no-print", kind: "code", title: "Use logging, not print.", group: "This repository's own rules", mode: "steer", on: true },
    ]);
    const local = added.documents.get("worktree-no-print");
    expect(local?.kind).toBe("rerail");
    expect(local?.kind === "rerail" && local.rule.path).toBe(join(directory, "local.rerail"));
    expect(added.skipped.map(({ path, reason }) => ({ file: path.slice(directory.length + 1), reason }))).toEqual([
      { file: "on-block.rerail", reason: "block mode is not supported yet for a .rerail rule; use steer or log" },
      { file: "unread.rerail", reason: expect.stringContaining("unread.rerail") as string },
    ]);
    const stamped = await worktreeRulesStamp(root);
    expect(stamped).not.toBe(before);

    // A size of its own, so the stamp moves however coarse the file system's times are.
    writeRules(root, { "local.rerail": printRule("worktree-no-print", "log") });
    const edited = worktreeRuleCatalog(installed, root);
    expect(edited).not.toBe(added);
    expect(edited.packs.get(WORKTREE_PACK_ID)?.rules.find(rule => rule.id === "worktree-no-print")?.mode).toBe("log");
    expect(await worktreeRulesStamp(root)).not.toBe(stamped);
  });

  it("carry the tags a rule's document gives, in JSON and in .rerail, and leave out one naming a tag Rerail does not know", { timeout: CHILD_TIMEOUT }, async () => {
    const root = await realpath(await temporaryDirectory());
    const tagged = (tags: string) => printRule("worktree-tagged").replace(".language python", `.tags ${tags}\n.language python`);
    const directory = writeRules(root, {
      "a.json": { ...needle("worktree-needle", "NEEDLE") as object, tags: ["secrets"] },
      "b.json": { ...needle("worktree-unknown-json", "UNKNOWN") as object, tags: ["style"] },
      "tagged.rerail": tagged('"logging", "error-handling"'),
      "unknown.rerail": tagged('"style"').replaceAll("worktree-tagged", "worktree-unknown"),
    });

    const catalog = worktreeRuleCatalog(testBundle(), root);

    expect(catalog.packs.get(WORKTREE_PACK_ID)?.rules.map(rule => [rule.id, rule.tags])).toEqual([
      ["worktree-needle", ["secrets"]],
      ["worktree-tagged", ["logging", "error-handling"]],
    ]);
    const document = catalog.documents.get("worktree-tagged");
    expect(document?.kind === "rerail" && document.rule.tags).toEqual(["logging", "error-handling"]);
    expect(catalog.skipped.map(({ path, reason }) => ({ file: path.slice(directory.length + 1), reason }))).toEqual([
      { file: "b.json", reason: expect.stringMatching(/^tags\.0 /u) as string },
      { file: "unknown.rerail", reason: expect.stringContaining(".tags names style, which Rerail does not know") as string },
    ]);
  });

  it("leave out a rule written in .rerail that includes a file outside its folder and core's library", async () => {
    const root = await realpath(await temporaryDirectory());
    const directory = writeRules(root, { "local.rerail": printRule("worktree-no-print") });
    // The engine refuses such an include already; this reading stands in for one it let through.
    const elsewhere = join(root, "elsewhere.rerail");
    const describe = (paths: readonly string[]): RrDescription[] => paths.map(path => ({
      path, ok: true, id: "worktree-no-print", revision: 1, description: "d", mode: "steer", language: "python",
      scope: { include: [], exclude: [], text: [], toolCalls: false, calls: null }, codes: [], tests: 0,
      violations: [], options: [], listOptions: [], anyOption: false, runSettings: [], optionTakes: [],
      files: [{ path, sha256: "0" }, { path: elsewhere, sha256: "1" }],
    }));

    const catalog = worktreeRuleCatalog(testBundle(), root, describe);

    expect(catalog.packs.get(WORKTREE_PACK_ID)).toBeUndefined();
    expect(catalog.skipped.map(({ path, reason }) => ({ file: path.slice(directory.length + 1), reason }))).toEqual([
      { file: "local.rerail", reason: `it includes ${elsewhere}, outside its own folder and core's .rerail library: put the file beside the rule, under a folder of its own such as lib/` },
    ]);
  });

  it("leave out a rule written in .rerail that the daemon is still reading as being read, not as broken", async () => {
    const root = await realpath(await temporaryDirectory());
    const directory = writeRules(root, { "local.rerail": printRule("worktree-no-print") });
    // The row the daemon answers for a file it reads off its thread (`describeRuleFiles`).
    const describe = (paths: readonly string[]): RrDescription[] => paths.map(path => {
      const row: RrDescription & { beingRead: true } = { path, ok: false, error: READING_IN_BACKGROUND, beingRead: true };
      return row;
    });

    const catalog = worktreeRuleCatalog(testBundle(), root, describe);

    expect(catalog.packs.get(WORKTREE_PACK_ID)).toBeUndefined();
    expect(catalog.skipped).toEqual([{ path: join(directory, "local.rerail"), packageName: null, version: null, reason: READING_IN_BACKGROUND, beingRead: true }]);
  });

  it("read a rule written in .rerail again when a file it includes from beside it changes", { timeout: CHILD_TIMEOUT }, async () => {
    const root = await realpath(await temporaryDirectory());
    const installed = testBundle();
    const directory = writeRules(root, { "local.rerail": printRule("worktree-no-print").replace(".violation", '#include "lib/extra.rerail"\n.violation') });
    mkdirSync(join(directory, "lib"));
    writeFileSync(join(directory, "lib", "extra.rerail"), ".decl extra_unused(n: node)\n");
    const first = worktreeRuleCatalog(installed, root);
    expect(first.packs.get(WORKTREE_PACK_ID)?.rules.map(rule => rule.id)).toEqual(["worktree-no-print"]);
    expect(worktreeRuleCatalog(installed, root)).toBe(first);

    writeFileSync(join(directory, "lib", "extra.rerail"), ".decl extra_unused(n: node)\n// edited\n");
    expect(worktreeRuleCatalog(installed, root)).not.toBe(first);
  });

  // In lib/, or directly beside the rule under a name the folder does not read as a rule.
  it.each(["lib/extra.rerail", "extra.dl"])("load a rule written in .rerail again once %s, which it includes and was missing, is back", { timeout: CHILD_TIMEOUT }, async included => {
    const root = await realpath(await temporaryDirectory());
    const installed = testBundle();
    const directory = writeRules(root, { "local.rerail": printRule("worktree-no-print").replace(".violation", `#include "${included}"\n.violation`) });
    const extra = join(directory, ...included.split("/"));
    mkdirSync(dirname(extra), { recursive: true });
    writeFileSync(extra, ".decl extra_unused(n: node)\n");
    const ruleIds = (catalog: RuleCatalog) => catalog.packs.get(WORKTREE_PACK_ID)?.rules.map(rule => rule.id) ?? [];
    expect(ruleIds(worktreeRuleCatalog(installed, root))).toEqual(["worktree-no-print"]);

    rmSync(extra);
    const missing = worktreeRuleCatalog(installed, root);
    expect(ruleIds(missing)).toEqual([]);
    expect(missing.skipped.map(entry => entry.path)).toEqual([join(directory, "local.rerail")]);

    // No rule file changed, and the rule left out names no file it includes: the restored file is what moves.
    writeFileSync(extra, ".decl extra_unused(n: node)\n");
    expect(ruleIds(worktreeRuleCatalog(installed, root))).toEqual(["worktree-no-print"]);
  });

  it("move the stamp the change stream reads when a file in a subfolder of the rules folder is added, changed or removed", async () => {
    const root = await realpath(await temporaryDirectory());
    const directory = writeRules(root, { "local.rerail": printRule("worktree-no-print") });
    const before = await worktreeRulesStamp(root);

    mkdirSync(join(directory, "lib"));
    writeFileSync(join(directory, "lib", "extra.rerail"), ".decl extra_unused(n: node)\n");
    const added = await worktreeRulesStamp(root);
    expect(added).not.toBe(before);

    // A size of its own, so the stamp moves however coarse the file system's times are.
    writeFileSync(join(directory, "lib", "extra.rerail"), ".decl extra_unused(n: node)\n// edited\n");
    const edited = await worktreeRulesStamp(root);
    expect(edited).not.toBe(added);

    rmSync(join(directory, "lib", "extra.rerail"));
    expect(await worktreeRulesStamp(root)).not.toBe(edited);
  });

  it("are present in their checkout for the whole checkout without an attachment, follow its settings, and nowhere else", async () => {
    const db = await temporaryDatabase();
    addRepository(db, REPOSITORY, 1);
    const own = await temporaryDirectory();
    const other = await temporaryDirectory();
    writeRules(own, { "a.json": needle("worktree-needle", "NEEDLE") });
    const installed: RuleCatalog = testBundle();

    const rulesIn = (root: string, path: string) => loadCheckoutRuleSet(db, worktreeRuleCatalog(installed, root), checkout(root), RUNNING, [])
      .rulesFor(path).map(rule => ({ id: rule.document.rule.id, on: rule.on, mode: rule.mode, source: rule.source }));
    const source = { kind: "pack", id: WORKTREE_PACK_ID, packId: WORKTREE_PACK_ID };

    // It runs as it is set, at once.
    expect(rulesIn(own, "deep/x.py")).toEqual([{ id: "worktree-needle", on: true, mode: "steer", source }]);
    expect(rulesIn(other, "deep/x.py")).toEqual([]);

    setRuleSetting(db, { owner: { kind: "checkout", checkoutPath: own }, folder: "", targetKind: "pack", targetId: WORKTREE_PACK_ID, on: false, mode: null });
    expect(rulesIn(own, "deep/x.py")).toMatchObject([{ id: "worktree-needle", on: false }]);
  });

  it("win over a library_rules row with the same id in checkouts that have them, while other checkouts fall back to the library", async () => {
    const db = await temporaryDatabase();
    addRepository(db, REPOSITORY, 1);
    const own = await temporaryDirectory();
    const other = await temporaryDirectory();
    const installed: RuleCatalog = testBundle();
    writeLibraryRule(db, installed, { kind: "code", rule: codeRule("migrated-rule", { mode: "block", message: "from library" }) });
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "web", sourceKind: "library_rule", sourceId: "migrated-rule" });
    writeRules(own, { "migrated-rule.json": needle("migrated-rule", "NEEDLE", "steer", "from worktree") });

    const ownCatalog = worktreeRuleCatalog(installed, own);
    const ownLoaded = loadCheckoutRuleSet(db, ownCatalog, checkout(own), RUNNING, []);
    expect(ownLoaded.unavailable).toEqual([]);
    const ownRules = ownLoaded.rulesFor("web/x.py");
    expect(ownRules).toHaveLength(1);
    expect(ownRules[0]).toMatchObject({
      source: { kind: "pack", id: WORKTREE_PACK_ID, packId: WORKTREE_PACK_ID },
      attachmentFolder: "",
      mode: "steer",
    });
    expect(ownRules[0]?.document.kind === "code" && ownRules[0].document.rule.clauses[0]?.violation?.message).toBe("from worktree");
    expect(listRepositoryRules(db, ownCatalog, REPOSITORY, { checkoutPath: own }).rules.map(rule => [rule.document.rule.id, rule.source.kind, rule.attachmentFolder]))
      .toEqual([["migrated-rule", "pack", ""]]);

    // A checkout without `.rerail/rules/` falls back to the library rule at its attached folder.
    const otherLoaded = loadCheckoutRuleSet(db, worktreeRuleCatalog(installed, other), checkout(other), RUNNING, []);
    expect(otherLoaded.unavailable).toEqual([]);
    expect(otherLoaded.rulesFor("api/x.py")).toEqual([]);
    expect(otherLoaded.rulesFor("web/x.py")).toHaveLength(1);
    expect(otherLoaded.rulesFor("web/x.py")[0]).toMatchObject({
      source: { kind: "library_rule", id: "migrated-rule", packId: null },
      attachmentFolder: "web",
      mode: "block",
    });
  });

  it("place a rule written in .rerail for the runner in the linked worktree that holds it only, and refuse options for it", { timeout: CHILD_TIMEOUT }, async () => {
    const root = await realpath(await temporaryDirectory());
    const databasePath = join(root, "rerail.sqlite");
    const main = join(root, "main");
    await mkdir(main, { recursive: true });
    await writeFile(join(main, "seed.py"), "seed\n");
    git(main, "init", "--quiet");
    git(main, "add", ".");
    git(main, "commit", "--quiet", "-m", "seed");
    git(main, "worktree", "add", "--quiet", "-b", "feature", join(root, "feature"));
    const feature = await realpath(join(root, "feature"));
    const repositoryKey = setUpTestRepository(main, {}, databasePath);
    const database = openRerailDatabase(databasePath);
    cleanups.push(() => { database.$client.close(); });
    recordCheckout(database, feature, "person");
    writeRules(feature, { "no-print.rerail": printRule("worktree-no-print") });
    const catalogs = new CheckoutCatalogs(databasePath);
    cleanups.push(() => catalogs.close());

    const placed = (checkoutRoot: string) => catalogs.catalog(checkoutRoot).snapshot().rerailRules.map(({ id, documents, placement }) => ({ id, path: documents[0]!.path, placement }));
    expect(placed(feature)).toEqual([{ id: "worktree-no-print", path: join(feature, ".rerail", "rules", "no-print.rerail"), placement: [{ folder: "", mode: "steer" }] }]);
    expect(placed(await realpath(main))).toEqual([]);

    setRuleSetting(database, { owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: "worktree-no-print", on: null, mode: null, config: { ceiling: 3 } });
    const catalog = catalogs.catalog(feature);
    catalog.refresh();
    expect(catalog.snapshot().rerailRules).toEqual([]);
    expect(catalog.quarantined()).toEqual([expect.objectContaining({
      ruleId: "worktree-no-print",
      reason: "The repository's config for this rule does not apply: config.ceiling: `ceiling` is not an option this rule reads",
    })]);
  });

  it("steer edits in the linked worktree that holds them, and not in the repository's main checkout", async () => {
    const root = await realpath(await temporaryDirectory());
    const databasePath = join(root, "rerail.sqlite");
    const main = join(root, "main");
    await mkdir(join(main, "api"), { recursive: true });
    await writeFile(join(main, "api", "seed.py"), "seed\n");
    git(main, "init", "--quiet");
    git(main, "add", ".");
    git(main, "commit", "--quiet", "-m", "seed");
    git(main, "worktree", "add", "--quiet", "-b", "feature", join(root, "feature"));
    const feature = await realpath(join(root, "feature"));
    // Set up with nothing added: only the worktree's own rules can run.
    setUpTestRepository(main, {}, databasePath);
    const database = openRerailDatabase(databasePath);
    recordCheckout(database, feature, "person");
    database.$client.close();
    writeRules(feature, { "needle.json": needle("worktree-needle", "NEEDLE") });

    const audits: Array<AuditInput & { result?: AuditResult }> = [];
    const recorder: AuditRecorder = {
      start(input) { audits.push({ ...input, paths: [...input.paths] }); return String(audits.length - 1); },
      finish(auditId, result) { audits[Number(auditId)]!.result = result; },
      progress(auditId, result) { audits[Number(auditId)]!.result = { status: "completed", ...result }; },
      interrupt() {},
    };
    const routerAt = (sessionRoot: string): CheckoutCodeRuleRouter => {
      const owners = new CheckoutOwners();
      const catalogs = new CheckoutCatalogs(databasePath);
      const router = new CheckoutCodeRuleRouter({
        sessionRoot, startingCheckout: startingCheckout(owners, sessionRoot).checkoutRoot, owners, catalogs,
        steerDelivery: { requestSteer: async () => undefined }, audits: recorder,
      });
      cleanups.push(async () => { await router.close(); catalogs.close(); });
      return router;
    };
    const edit = async (router: CheckoutCodeRuleRouter, sessionId: string, revision: number): Promise<void> => {
      await router.auditGeneratedEdits(sessionId, { revision, checkpoints: ["edit"], edits: [{ path: "api/x.py", language: "python", generatedText: "NEEDLE\n" }] });
      await router.settleGeneratedEdits();
    };
    const found = () => audits.flatMap(audit => (audit.result?.violations ?? []).map(violation => ({ checkout: audit.workspaceRoot, code: violation.code, mode: violation.mode })));

    const inFeature = routerAt(feature);
    await inFeature.openWorkspace("feature");
    await edit(inFeature, "feature", 1);
    const inMain = routerAt(await realpath(main));
    await inMain.openWorkspace("main");
    await edit(inMain, "main", 1);
    expect(found()).toEqual([{ checkout: feature, code: "NEEDLE", mode: "steer" }]);

    // An edit to the rule applies at the next edit, with nothing else touched.
    writeRules(feature, { "needle.json": needle("worktree-needle", "NEEDLE", "log", "Remove NEEDLE; it is deprecated") });
    audits.length = 0;
    await edit(inFeature, "feature", 2);
    expect(found()).toEqual([{ checkout: feature, code: "NEEDLE", mode: "log" }]);
  });

  it("gates .rerail/rules on .rerail/rerail.json and updates worktreeRulesStamp when the manifest changes", async () => {
    const root = await temporaryDirectory();
    const installed = testBundle();
    const manifestPath = join(root, ".rerail", "rerail.json");
    mkdirSync(join(root, ".rerail"), { recursive: true });

    // Manifest alone (even without .rerail/rules/) moves worktreeRulesStamp.
    expect(await worktreeRulesStamp(root)).toBe("");
    writeFileSync(manifestPath, JSON.stringify({ core: ">=99.0.0" }));
    const stampUnsatisfied = await worktreeRulesStamp(root);
    expect(stampUnsatisfied).not.toBe("");

    writeRules(root, { "a.json": needle("worktree-needle", "NEEDLE") });
    const gated = worktreeRuleCatalog(installed, root, undefined, [], "0.2.7");
    expect(gated.packs.has(WORKTREE_PACK_ID)).toBe(false);
    expect(gated.skipped).toEqual([
      {
        path: manifestPath,
        packageName: null,
        version: null,
        reason: "This repository needs Rerail >=99.0.0 (you have 0.2.7). Run rerail update.",
      },
    ]);

    // Malformed manifest also gates .rerail/rules with a clear reason.
    writeFileSync(manifestPath, "{ invalid");
    const stampMalformed = await worktreeRulesStamp(root);
    expect(stampMalformed).not.toBe(stampUnsatisfied);
    const malformed = worktreeRuleCatalog(installed, root, undefined, [], "0.2.7");
    expect(malformed.packs.has(WORKTREE_PACK_ID)).toBe(false);
    expect(malformed.skipped).toEqual([
      expect.objectContaining({ path: manifestPath, reason: expect.stringMatching(/^\.rerail\/rerail\.json is not valid JSON/u) }),
    ]);

    // Satisfied manifest lets .rerail/rules load normally.
    writeFileSync(manifestPath, JSON.stringify({ core: ">=0.2.0" }));
    const stampSatisfied = await worktreeRulesStamp(root);
    expect(stampSatisfied).not.toBe(stampMalformed);
    const loaded = worktreeRuleCatalog(installed, root, undefined, [], "0.2.7");
    expect(loaded.packs.get(WORKTREE_PACK_ID)?.rules.map(rule => rule.id)).toEqual(["worktree-needle"]);
    expect(loaded.skipped).toEqual([]);

    // Removing the manifest moves worktreeRulesStamp again and keeps rules loading.
    rmSync(manifestPath);
    expect(await worktreeRulesStamp(root)).not.toBe(stampSatisfied);
    expect(worktreeRuleCatalog(installed, root, undefined, [], "0.2.7").packs.has(WORKTREE_PACK_ID)).toBe(true);
  });
});
