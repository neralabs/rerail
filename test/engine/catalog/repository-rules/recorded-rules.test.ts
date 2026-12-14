import { chmodSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { dirname, join } from "node:path";
import { describe, expect, it, vi } from "vitest";
vi.mock("../../../../src/engine/catalog/repository-rules/repository-manifest.js", { spy: true });
import { checkRepositoryManifest } from "../../../../src/engine/catalog/repository-rules/repository-manifest.js";
import { physicalPath } from "../../../../src/engine/catalog/checkout-control.js";
import { sessionRuleCatalog } from "../../../../src/engine/catalog/packs-file/checkout-packs.js";
import { lookupCheckoutAt, recordCheckout } from "../../../../src/engine/catalog/repository-registry.js";
import { repositoryIdentityLocation } from "../../../../src/engine/catalog/repository-identity.js";
import {
  checkoutRecordedRules,
  RecordedRuleCache,
  recordCheckoutRules,
  recordedRepositoryRules,
  recordedRuleFiles,
  recordEveryRepositoryRules,
  recordRepositoryRules,
  ruleFilesRecordedFor,
  SIBLING_READ_INTERVAL_MS,
  writeRuleIntoCheckout,
} from "../../../../src/engine/catalog/repository-rules/recorded-rules.js";
import { checkoutManifests, checkoutRuleFiles, checkouts } from "../../../../src/engine/storage/schema.js";
import { eq } from "drizzle-orm";
import { exportRulesDump, importRulesDump, type RulesDump } from "../../../../src/engine/catalog/rule-bootstrap.js";
import { loadCheckoutRuleSet, setUpRepository } from "../../../../src/engine/catalog/rule-configuration.js";
import {
  forgetCheckoutCatalog,
  MAX_CACHED_CATALOGS,
  recordedRuleCatalog,
  WORKTREE_PACK_ID,
  worktreeCatalogCacheSize,
  worktreeRuleCatalog,
  worktreeRuleOrigin,
} from "../../../../src/engine/catalog/worktree-pack.js";
import { openRerailDatabase, type RerailDatabase } from "../../../../src/engine/storage/database.js";
import { runProgram } from "../../../support/processes/run-program.js";
import { CheckoutCatalogs } from "../../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";
import { codeRule, RUNNING, temporaryDatabase, temporaryDirectory, testBundle } from "../../../support/rule-configuration-builders.js";
import { getLibraryRule, upsertLibraryRule } from "../../../../src/engine/catalog/rule-library.js";
import { symlinkOrSkip } from "../../../support/platform/links.js";

/** Reading `.rerail` rules starts the runner child; allow generous time on loaded machines. */
const CHILD_TIMEOUT = 120_000;

function git(cwd: string, ...args: string[]): string {
  return runProgram("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd }).trim();
}

/** A set-up repository whose main checkout is recorded, and a function that adds a linked worktree and records it. */
async function repository(db: RerailDatabase): Promise<{ readonly main: string; readonly addWorktree: (name: string) => string }> {
  const parent = physicalPath(await temporaryDirectory());
  const main = join(parent, "main");
  mkdirSync(main);
  git(main, "init", "--quiet", "-b", "main");
  writeFileSync(join(main, "README.md"), "# repo\n");
  git(main, "add", ".");
  git(main, "commit", "--quiet", "-m", "init");
  const { repositoryKey } = recordCheckout(db, main, "person");
  setUpRepository(db, repositoryKey, { packs: [] });
  return {
    main,
    addWorktree: name => {
      const path = join(parent, name);
      git(main, "worktree", "add", "--quiet", "-b", name, path);
      expect(recordCheckout(db, path, "person").repositoryKey).toBe(repositoryKey);
      return path;
    },
  };
}
function writeRule(checkout: string, name: string, text: string): void {
  const path = join(checkout, ".rerail", "rules", ...name.split("/"));
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text);
}

const jsonRule = (id: string, mode: "steer" | "log"): string => `${JSON.stringify(codeRule(id, { mode }))}\n`;

/** The rule `id` as the checkout at `path` runs it on `a.py`: its mode, or undefined where it does not run there. */
function modeIn(db: RerailDatabase, path: string, id: string): string | undefined {
  const installed = testBundle();
  const checkout = recordCheckout(db, path, "person");
  const catalog = sessionRuleCatalog(installed, path, recordedRuleFiles(db, installed, checkout));
  const rule = loadCheckoutRuleSet(db, catalog, checkout, RUNNING, []).rulesFor("a.py").find(found => found.document.rule.id === id);
  if (rule === undefined) return undefined;
  expect(rule.source).toMatchObject({ kind: "pack", id: WORKTREE_PACK_ID });
  return rule.mode;
}

describe("a repository's own rules in every checkout of it", () => {
  it("runs a rule left uncommitted in the main checkout in a worktree added after it, until its file is deleted", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    writeRule(main, "no-print.json", jsonRule("no-print", "steer"));
    const linked = addWorktree("linked");

    expect(modeIn(db, linked, "no-print")).toBe("steer");
    expect(modeIn(db, main, "no-print")).toBe("steer");

    rmSync(join(main, ".rerail", "rules", "no-print.json"));
    expect(modeIn(db, linked, "no-print")).toBeUndefined();
    expect(modeIn(db, main, "no-print")).toBeUndefined();
  });

  it("runs a checkout's own file over the main checkout's copy, and keeps a linked worktree's own rule in it alone", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const first = addWorktree("first");
    const second = addWorktree("second");
    writeRule(first, "no-print.json", jsonRule("no-print", "log"));
    writeRule(first, "no-input.json", jsonRule("no-input", "steer"));
    writeRule(main, "no-print.json", jsonRule("no-print", "steer"));

    expect(modeIn(db, first, "no-print")).toBe("log");
    expect(modeIn(db, second, "no-print")).toBe("steer");
    // A worktree's own rule is its branch's until it reaches a main checkout.
    expect(modeIn(db, first, "no-input")).toBe("steer");
    expect(modeIn(db, second, "no-input")).toBeUndefined();
    expect(modeIn(db, main, "no-input")).toBeUndefined();
  });

  it("keeps running the last copy that loaded while its file is broken, in the other checkouts only", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const linked = addWorktree("linked");
    writeRule(main, "no-print.json", jsonRule("no-print", "steer"));
    expect(modeIn(db, linked, "no-print")).toBe("steer");

    writeRule(main, "no-print.json", "{ not json");
    expect(modeIn(db, linked, "no-print")).toBe("steer");
    // Its own checkout leaves the broken file's rule out, as it did before rules were recorded.
    expect(modeIn(db, main, "no-print")).toBeUndefined();
    // Another change in the main checkout records it again whole: the broken file's last good copy stays.
    writeRule(main, "no-input.json", jsonRule("no-input", "log"));
    expect(modeIn(db, linked, "no-input")).toBe("log");
    expect(modeIn(db, linked, "no-print")).toBe("steer");
  });

  it("records a linked worktree's own rules for that checkout alone, and forgets them with the checkout", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const linked = addWorktree("linked");
    writeRule(linked, "no-input.json", jsonRule("no-input", "steer"));
    expect(modeIn(db, linked, "no-input")).toBe("steer");

    expect(checkoutRecordedRules(db, linked).map(rule => [rule.ruleId, rule.fileName])).toEqual([["no-input", "no-input.json"]]);
    expect(modeIn(db, main, "no-input")).toBeUndefined();
    const { repositoryKey } = recordCheckout(db, main, "person");
    expect(recordedRepositoryRules(db, repositoryKey)).toEqual([]);

    db.delete(checkouts).where(eq(checkouts.checkoutPath, linked)).run();
    expect(checkoutRecordedRules(db, linked)).toEqual([]);
  });

  it("drops a clone's rules once the clone is gone from disk", async () => {
    const remote = await bareRemote();
    const db = await temporaryDatabase();
    const kept = await cloneOn(db, remote, "kept");
    const gone = await cloneOn(db, remote, "gone");
    writeRule(gone.path, "no-input.json", jsonRule("no-input", "log"));
    expect(modeIn(db, kept.path, "no-input")).toBe("log");

    await removeFolder(gone.path);
    expect(modeIn(db, kept.path, "no-input")).toBeUndefined();
  });

  it("drops the old id everywhere once a file names another one", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const linked = addWorktree("linked");
    writeRule(main, "no-print.json", jsonRule("no-print", "steer"));
    expect(modeIn(db, linked, "no-print")).toBe("steer");

    writeRule(main, "no-print.json", jsonRule("no-console-print", "steer"));
    for (const checkout of [main, linked]) {
      expect(modeIn(db, checkout, "no-print")).toBeUndefined();
      expect(modeIn(db, checkout, "no-console-print")).toBe("steer");
    }
  });

  it("keeps what a checkout gave while its rules folder cannot be listed", async context => {
    if (process.platform === "win32" || process.getuid?.() === 0) context.skip("folder permissions do not refuse a listing here");
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const linked = addWorktree("linked");
    writeRule(main, "no-print.json", jsonRule("no-print", "steer"));
    expect(modeIn(db, linked, "no-print")).toBe("steer");

    const folder = join(main, ".rerail", "rules");
    chmodSync(folder, 0o000);
    try {
      expect(modeIn(db, linked, "no-print")).toBe("steer");
    } finally {
      chmodSync(folder, 0o755);
    }
  });

  it("runs a .rerail rule and the file it includes from beside it in another checkout", { timeout: CHILD_TIMEOUT }, async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    writeRule(main, "lib/named-call.rerail",
      '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name).\n');
    writeRule(main, "no-print.rerail", [
      '.policy "no-print-rr" revision 1',
      '.description "Use logging, not print."',
      ".language python",
      ".mode steer",
      '#include "lib/named-call.rerail"',
      '.violation P(at: node) code "P1" "no print"',
      'P(c) :- named_call(c, "print").',
      "",
    ].join("\n"));
    const linked = addWorktree("linked");

    expect(modeIn(db, linked, "no-print-rr")).toBe("steer");
  });

  it("reaches a session's checks in a worktree once another process records the rule from the main checkout", async () => {
    const parent = physicalPath(await temporaryDirectory());
    const main = join(parent, "main");
    const linked = join(parent, "linked");
    mkdirSync(main);
    git(main, "init", "--quiet", "-b", "main");
    git(main, "commit", "--quiet", "--allow-empty", "-m", "init");
    git(main, "worktree", "add", "--quiet", "-b", "linked", linked);
    const databasePath = join(parent, "rerail.sqlite");
    setUpTestRepository(main, {}, databasePath);
    const database = openRerailDatabase(databasePath);
    try {
      recordCheckout(database, linked, "person");
    } finally {
      database.$client.close();
    }
    const installed = testBundle();
    const session = new CheckoutCatalogs(databasePath, { ruleCatalog: installed });
    try {
      expect(session.catalog(linked).provenance().map(rule => rule.ruleId)).not.toContain("no-print");

      writeRule(main, "no-print.json", jsonRule("no-print", "steer"));
      const other = new CheckoutCatalogs(databasePath, { ruleCatalog: installed });
      try {
        other.catalog(main);
      } finally {
        other.close();
      }
      session.catalog(linked).refresh();
      expect(session.catalog(linked).provenance().map(rule => rule.ruleId)).toContain("no-print");
    } finally {
      session.close();
    }
  });
});

/**
 * A clone of `remote` on a machine of its own (`db`), recorded and set up there, whose origin is named by one hosted
 * address, as every clone of a repository on GitHub is: Rerail knows them as one repository.
 */
async function cloneOn(db: RerailDatabase, remote: string, name: string): Promise<{ readonly path: string; readonly repositoryKey: string }> {
  const path = join(physicalPath(await temporaryDirectory()), name);
  git(dirname(path), "clone", "--quiet", remote, path);
  git(path, "remote", "set-url", "origin", "https://github.com/acme/dumped-rules.git");
  const { repositoryKey } = recordCheckout(db, path, "person");
  setUpRepository(db, repositoryKey, { packs: [] });
  return { path, repositoryKey };
}

async function bareRemote(): Promise<string> {
  const parent = physicalPath(await temporaryDirectory());
  const seed = join(parent, "seed");
  mkdirSync(seed);
  git(parent, "init", "--quiet", "--bare", "-b", "main", "origin.git");
  git(seed, "init", "--quiet", "-b", "main");
  writeFileSync(join(seed, "README.md"), "# repo\n");
  git(seed, "add", ".");
  git(seed, "commit", "--quiet", "-m", "init");
  git(seed, "push", "--quiet", join(parent, "origin.git"), "main");
  return join(parent, "origin.git");
}

describe("a rules dump carries a repository's own rules", () => {
  it("exports uncommitted rules with the files that do not load named, and imports them into the main checkout, or onto this computer without one", { timeout: CHILD_TIMEOUT }, async () => {
    const remote = await bareRemote();
    const a = await temporaryDatabase();
    const source = await cloneOn(a, remote, "a");
    writeRule(source.path, "no-print.json", jsonRule("no-print", "steer"));
    writeRule(source.path, "lib/named-call.rerail",
      '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name).\n');
    writeRule(source.path, "no-input.rerail", [
      '.policy "no-input" revision 1',
      '.description "Read input through the CLI parser."',
      ".language python",
      ".mode log",
      '#include "lib/named-call.rerail"',
      '.violation P(at: node) code "P1" "no input"',
      'P(c) :- named_call(c, "input").',
      "",
    ].join("\n"));
    writeRule(source.path, "broken.json", "{ not json");

    const leftOut = recordEveryRepositoryRules(a, testBundle());
    expect(leftOut.map(file => file.path)).toEqual([join(source.path, ".rerail", "rules", "broken.json")]);
    const dump = JSON.parse(JSON.stringify(exportRulesDump(a))) as RulesDump;
    expect(dump.repositories[0]?.rules?.map(rule => [rule.ruleId, rule.fileName])).toEqual([["no-input", "no-input.rerail"], ["no-print", "no-print.json"]]);

    const b = await temporaryDatabase();
    const target = await cloneOn(b, remote, "b");
    expect(target.repositoryKey).toBe(source.repositoryKey);
    const imported = importRulesDump(b, testBundle(), dump);
    expect(imported.repositoryRules.written.map(rule => rule.ruleId)).toEqual(["no-input", "no-print"]);
    expect(readFileSync(join(target.path, ".rerail", "rules", "lib", "named-call.rerail"), "utf8")).toContain("named_call");
    expect(modeIn(b, target.path, "no-print")).toBe("steer");
    expect(modeIn(b, target.path, "no-input")).toBe("log");

    const c = await temporaryDatabase();
    expect(importRulesDump(c, testBundle(), dump).repositoryRules.onThisComputer.map(rule => rule.ruleId)).toEqual(["no-input", "no-print"]);
    expect(exportRulesDump(c).repositories[0]?.attachments).toEqual([
      { folder: "", sourceKind: "library_rule", sourceId: "no-input" },
      { folder: "", sourceKind: "library_rule", sourceId: "no-print" },
    ]);
  });
});

describe("a rules dump's import of a repository's own rules", () => {
  it("refuses, never replaces, a rule kept on this computer with the id, and adds one with the same content", async () => {
    const remote = await bareRemote();
    const a = await temporaryDatabase();
    const source = await cloneOn(a, remote, "a");
    writeRule(source.path, "no-print.json", jsonRule("no-print", "steer"));
    writeRule(source.path, "no-input.json", jsonRule("no-input", "log"));
    recordEveryRepositoryRules(a, testBundle());
    const dump = JSON.parse(JSON.stringify(exportRulesDump(a))) as RulesDump;

    const b = await temporaryDatabase();
    upsertLibraryRule(b, testBundle(), codeRule("no-print", { mode: "log", message: "mine" }), "code");
    upsertLibraryRule(b, testBundle(), codeRule("no-input", { mode: "log" }), "code");
    const { repositoryRules } = importRulesDump(b, testBundle(), dump);

    expect(repositoryRules.refused).toEqual([{ repositoryKey: source.repositoryKey, ruleId: "no-print", reason: "a rule kept on this computer already has the id no-print, with other content" }]);
    expect(repositoryRules.onThisComputer).toEqual([{ repositoryKey: source.repositoryKey, ruleId: "no-input" }]);
    expect(getLibraryRule(b, "no-print")?.document).toMatchObject({ rule: { mode: "log" } });
  });

  it("writes nothing through a link in the checkout's rules folder", { timeout: CHILD_TIMEOUT }, async context => {
    const remote = await bareRemote();
    const a = await temporaryDatabase();
    const source = await cloneOn(a, remote, "a");
    writeRule(source.path, "lib/named-call.rerail",
      '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name).\n');
    writeRule(source.path, "no-input.rerail", [
      '.policy "no-input" revision 1',
      '.description "Read input through the CLI parser."',
      ".language python",
      ".mode log",
      '#include "lib/named-call.rerail"',
      '.violation P(at: node) code "P1" "no input"',
      'P(c) :- named_call(c, "input").',
      "",
    ].join("\n"));
    recordEveryRepositoryRules(a, testBundle());
    const dump = JSON.parse(JSON.stringify(exportRulesDump(a))) as RulesDump;

    const b = await temporaryDatabase();
    const target = await cloneOn(b, remote, "b");
    const elsewhere = physicalPath(await temporaryDirectory());
    mkdirSync(join(target.path, ".rerail", "rules"), { recursive: true });
    symlinkOrSkip(context, elsewhere, join(target.path, ".rerail", "rules", "lib"), "dir");
    const { repositoryRules } = importRulesDump(b, testBundle(), dump);

    expect(repositoryRules.written).toEqual([]);
    expect(repositoryRules.refused).toEqual([{ repositoryKey: target.repositoryKey, ruleId: "no-input", reason: expect.stringContaining("is a symbolic link") }]);
    expect(readdirSync(elsewhere)).toEqual([]);
    expect(existsSync(join(target.path, ".rerail", "rules", "no-input.rerail"))).toBe(false);
  });
});

describe("upgrading and downgrading with recorded repository rules", () => {
  it("preserves a previously recorded row and leaves working-tree files untouched when a main checkout holds a future-format rule", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const linked = addWorktree("linked");
    writeRule(main, "no-print.json", jsonRule("no-print", "steer"));
    expect(modeIn(db, linked, "no-print")).toBe("steer");

    // A future Rerail format keeps the top-level "id" key so an older Rerail's rowStands preserves the last good row.
    const futureText = `${JSON.stringify({ format: "rerail.policy/v2", id: "no-print", revision: 2, mode: "steer" })}\n`;
    writeRule(main, "no-print.json", futureText);

    const installed = testBundle();
    const mainCheckout = recordCheckout(db, main, "person");
    const mainCatalog = sessionRuleCatalog(installed, main, recordedRuleFiles(db, installed, mainCheckout));
    expect(mainCatalog.skipped.map(entry => entry.path)).toContain(join(main, ".rerail", "rules", "no-print.json"));
    expect(modeIn(db, main, "no-print")).toBeUndefined();
    expect(modeIn(db, linked, "no-print")).toBe("steer");
    expect(checkoutRecordedRules(db, main).map(row => row.ruleId)).toEqual(["no-print"]);
    expect(readFileSync(join(main, ".rerail", "rules", "no-print.json"), "utf8")).toBe(futureText);
  });

  it("skips a stored copy from a newer Rerail under the main checkout's path while keeping other recorded rules running and the row intact", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const linked = addWorktree("linked");
    writeRule(main, "no-print.json", jsonRule("no-print", "steer"));
    const futureText = `${JSON.stringify({ format: "rerail.policy/v2", id: "future-only", revision: 1, mode: "steer" })}\n`;
    writeRule(main, "future-only.json", futureText);

    const { repositoryKey } = recordCheckout(db, main, "person");
    expect(repositoryKey).toBeTruthy();
    // Simulate a newer Rerail having recorded future-only.json in checkout_rule_files before a downgrade.
    db.insert(checkoutRuleFiles).values({
      checkoutPath: main,
      fileName: "future-only.json",
      ruleId: "future-only",
      document: { kind: "json", text: futureText },
      payloadHash: "sha256:future-v2",
      recordedAt: 1,
    }).run();

    const installed = testBundle();
    const linkedCheckout = recordCheckout(db, linked, "person");
    const linkedCatalog = sessionRuleCatalog(installed, linked, recordedRuleFiles(db, installed, linkedCheckout));
    expect(linkedCatalog.skipped.map(entry => entry.path)).toContain(join(main, ".rerail", "rules", "future-only.json"));
    expect(modeIn(db, linked, "no-print")).toBe("steer");
    expect(modeIn(db, linked, "future-only")).toBeUndefined();
    expect(checkoutRecordedRules(db, main).map(row => row.ruleId)).toEqual(["future-only", "no-print"]);
  });
});

describe("review invariants: security, auto-registered main, single-pass recording, cache invalidation and v2 import/export", () => {
  it("prevents a linked worktree from promoting itself to main by deleting its .git file", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const agent = addWorktree("agent");
    const other = addWorktree("other");
    writeRule(agent, "inject.json", jsonRule("inject", "steer"));
    expect(modeIn(db, agent, "inject")).toBe("steer");
    expect(modeIn(db, other, "inject")).toBeUndefined();
    expect(modeIn(db, main, "inject")).toBeUndefined();

    // Even if a coding agent removes .git in its linked worktree and rewrites the rule, checkouts.main stays false.
    rmSync(join(agent, ".git"), { force: true });
    writeRule(agent, "inject.json", jsonRule("inject", "log"));
    expect(modeIn(db, other, "inject")).toBeUndefined();
    expect(modeIn(db, main, "inject")).toBeUndefined();
    expect(db.select({ main: checkouts.main }).from(checkouts).where(eq(checkouts.checkoutPath, agent)).get()).toEqual({ main: false });
  });

  it("auto-registers a linked worktree's main checkout on first recording so main is on and its rules spread immediately", async () => {
    const db = await temporaryDatabase();
    const base = physicalPath(await temporaryDirectory());
    const main = join(base, "main");
    mkdirSync(main, { recursive: true });
    git(main, "init", "--quiet", "-b", "main");
    writeFileSync(join(main, "README.md"), "# repo\n");
    git(main, "add", ".");
    git(main, "commit", "--quiet", "-m", "init");
    const linked = join(base, "wt-first");
    git(main, "worktree", "add", "--quiet", "-b", "feat", linked);
    writeRule(main, "from-main.json", jsonRule("from-main", "steer"));

    // Start Rerail directly in the linked worktree without ever visiting main.
    const linkedCheckout = recordCheckout(db, linked, "person");
    setUpRepository(db, linkedCheckout.repositoryKey, { packs: [] });
    const mainRow = db.select({ main: checkouts.main, accepted: checkouts.accepted, started: checkouts.started })
      .from(checkouts).where(eq(checkouts.checkoutPath, main)).get();
    expect(mainRow).toEqual({ main: true, accepted: true, started: null });
    expect(modeIn(db, linked, "from-main")).toBe("steer");
  });

  it("persists the valid file's bytes when an earlier filename with the same rule id is schema-invalid", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const linked = addWorktree("linked");
    writeRule(main, "a-broken.json", JSON.stringify({ format: "rerail.policy/v1", id: "dup-id", clauses: "not-an-array" }));
    writeRule(main, "b-valid.json", jsonRule("dup-id", "steer"));

    expect(modeIn(db, main, "dup-id")).toBe("steer");
    expect(modeIn(db, linked, "dup-id")).toBe("steer");
    expect(checkoutRecordedRules(db, main).map(row => ({ fileName: row.fileName, ruleId: row.ruleId }))).toEqual([
      { fileName: "b-valid.json", ruleId: "dup-id" },
    ]);
  });

  it("does not fall back to main's copy when a worktree's own JSON rule file is broken mid-edit (unparseable)", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const linked = addWorktree("linked");
    writeRule(main, "no-print.json", jsonRule("no-print", "steer"));
    writeRule(linked, "no-print.json", jsonRule("no-print", "log"));
    expect(modeIn(db, linked, "no-print")).toBe("log");

    writeRule(linked, "no-print.json", '{ "id": "no-print", ');
    expect(modeIn(db, linked, "no-print")).toBeUndefined();
    expect(modeIn(db, main, "no-print")).toBe("steer");
  });

  it("invalidates RecordedRuleCache on the sibling interval when a contributing main clone is removed from disk", async () => {
    const remote = await bareRemote();
    const db = await temporaryDatabase();
    const first = await cloneOn(db, remote, "first");
    const second = await cloneOn(db, remote, "second");
    writeRule(second.path, "from-second.json", jsonRule("from-second", "steer"));

    let clock = 1_000;
    const cache = new RecordedRuleCache(db, () => clock);
    const installed = testBundle();
    const firstCtx = recordCheckout(db, first.path, "person");
    expect(cache.files(installed, firstCtx).map(f => f.name)).toEqual(["from-second.json"]);

    // Delete the second clone from disk; once the sibling interval elapses, RecordedRuleCache drops its rules.
    await removeFolder(second.path);
    clock += SIBLING_READ_INTERVAL_MS;
    expect(cache.files(installed, firstCtx)).toEqual([]);
  });

  it("reports omitted linked-worktree rules on export, writes dump v2 when rules exist, and supports keep-existing vs --replace on import", async () => {
    const remote = await bareRemote();
    const a = await temporaryDatabase();
    const source = await cloneOn(a, remote, "a");
    const linked = join(dirname(source.path), "wt-local");
    git(source.path, "worktree", "add", "--quiet", "-b", "wt", linked);
    recordCheckout(a, linked, "person");

    // Without any repository rules, dump stays v1.
    expect(exportRulesDump(a).version).toBe(1);

    writeRule(source.path, "shared.json", jsonRule("shared", "steer"));
    writeRule(linked, "local-only.json", jsonRule("local-only", "log"));
    const leftOut = recordEveryRepositoryRules(a, testBundle());
    expect(leftOut).toEqual([
      expect.objectContaining({
        path: join(linked, ".rerail", "rules", "local-only.json"),
        reason: expect.stringContaining("linked worktree rule local-only"),
      }),
    ]);

    const dump = JSON.parse(JSON.stringify(exportRulesDump(a))) as RulesDump;
    expect(dump.version).toBe(2);

    // Import into a target clone that already has a different version of shared.json:
    // default preserves the existing file in keptExisting; { replace: true } overwrites it.
    const b = await temporaryDatabase();
    const target = await cloneOn(b, remote, "b");
    writeRule(target.path, "shared.json", jsonRule("shared", "log"));
    const kept = importRulesDump(b, testBundle(), dump);
    expect(kept.repositoryRules.refused).toEqual([]);
    expect(kept.repositoryRules.keptExisting).toEqual([
      { repositoryKey: target.repositoryKey, ruleId: "shared", files: [join(target.path, ".rerail", "rules", "shared.json")] },
    ]);
    expect(modeIn(b, target.path, "shared")).toBe("log");

    const replaced = importRulesDump(b, testBundle(), dump, { replace: true });
    expect(replaced.repositoryRules.refused).toEqual([]);
    expect(replaced.repositoryRules.keptExisting).toEqual([]);
    expect(replaced.repositoryRules.written).toEqual([
      { repositoryKey: target.repositoryKey, ruleId: "shared", files: [join(target.path, ".rerail", "rules", "shared.json")] },
    ]);
    expect(modeIn(b, target.path, "shared")).toBe("steer");
  });

  it("does not fail on FK when reading rules for an unrecorded linked worktree or fresh clone of a known remote", async () => {
    const remote = await bareRemote();
    const db = await temporaryDatabase();
    const main = await cloneOn(db, remote, "main");
    writeRule(main.path, "committed.json", jsonRule("committed", "steer"));
    git(main.path, "add", ".");
    git(main.path, "commit", "--quiet", "-m", "add rule");

    // Linked worktree added after main was recorded — has NO row in `checkouts`.
    const unrecordedWt = join(dirname(main.path), "later-wt");
    git(main.path, "worktree", "add", "--quiet", "-b", "later", unrecordedWt);
    writeRule(unrecordedWt, "wt-only.json", jsonRule("wt-only", "log"));
    const wtContext = lookupCheckoutAt(db, repositoryIdentityLocation(unrecordedWt));
    expect(wtContext).toBeDefined();
    expect(() => recordedRuleFiles(db, testBundle(), wtContext!)).not.toThrow();
    const wtCatalog = sessionRuleCatalog(testBundle(), unrecordedWt, recordedRuleFiles(db, testBundle(), wtContext!));
    expect(wtCatalog.documents.has("committed")).toBe(true);
    expect(wtCatalog.documents.has("wt-only")).toBe(true);

    // Fresh clone of the same remote — placed by remote alone, NO row in `checkouts`.
    const freshClone = join(dirname(main.path), "fresh-clone");
    git(dirname(main.path), "clone", "--quiet", main.path, freshClone);
    git(freshClone, "remote", "set-url", "origin", git(main.path, "remote", "get-url", "origin"));
    const freshContext = lookupCheckoutAt(db, repositoryIdentityLocation(freshClone));
    expect(freshContext).toBeDefined();
    expect(() => recordedRuleFiles(db, testBundle(), freshContext!)).not.toThrow();
  });

  it("omits identical committed copies in linked worktrees from export left-out report, and reports differing overrides", async () => {
    const remote = await bareRemote();
    const db = await temporaryDatabase();
    const main = await cloneOn(db, remote, "main");
    writeRule(main.path, "shared.json", jsonRule("shared", "steer"));
    git(main.path, "add", ".");
    git(main.path, "commit", "--quiet", "-m", "add shared rule");

    const linked = join(dirname(main.path), "wt-same");
    git(main.path, "worktree", "add", "--quiet", "-b", "wt-same", linked);
    recordCheckout(db, linked, "person");

    // Identical committed copy in the linked worktree must NOT be reported as left out.
    expect(recordEveryRepositoryRules(db, testBundle())).toEqual([]);

    // Editing the linked worktree's copy makes it a local override that IS reported.
    writeRule(linked, "shared.json", jsonRule("shared", "log"));
    expect(recordEveryRepositoryRules(db, testBundle())).toEqual([
      expect.objectContaining({
        path: join(linked, ".rerail", "rules", "shared.json"),
        reason: expect.stringContaining("merge into a main checkout to export"),
      }),
    ]);
  });

  it("skips a newer-Rerail .rerail row cleanly in catalog reads without throwing or deleting the DB row", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const linked = addWorktree("wt-downgrade");
    writeRule(main, "good.json", jsonRule("good", "steer"));
    const mainContext = recordCheckout(db, main, "person");
    recordedRuleFiles(db, testBundle(), mainContext);

    // Simulate a newer Rerail writing a `.rerail` row with an extra field (`futureField`) rejected by `storedRerailRuleSchema`.
    db.$client.prepare(
      "INSERT INTO checkout_rule_files (checkout_path, file_name, rule_id, document_json, payload_hash, recorded_at) VALUES (?, ?, ?, ?, ?, ?)",
    ).run(
      main,
      "future.rerail",
      "future-rule",
      JSON.stringify({ kind: "rerail", stored: { id: "future-rule", source: ".policy \"future-rule\"\n", files: {}, futureField: 1 } }),
      "sha256:future",
      Date.now(),
    );

    const files = ruleFilesRecordedFor(db, mainContext.repositoryKey);
    const catalog = sessionRuleCatalog(testBundle(), linked, files);
    expect(catalog.documents.has("good")).toBe(true);
    expect(catalog.documents.has("future-rule")).toBe(false);
    expect(catalog.skipped).toEqual(expect.arrayContaining([
      expect.objectContaining({ path: join(main, ".rerail", "rules", "future.rerail") }),
    ]));
    // The DB row remains intact for when the user upgrades again.
    expect(db.select().from(checkoutRuleFiles).where(eq(checkoutRuleFiles.ruleId, "future-rule")).all()).toHaveLength(1);
  });

  it("rolls back overwritten helper files under --replace when a later target is refused", async () => {
    const dir = physicalPath(await temporaryDirectory());
    const helperPath = join(dir, ".rerail", "rules", "lib", "helper.rerail");
    mkdirSync(dirname(helperPath), { recursive: true });
    writeFileSync(helperPath, "// original helper\n");
    // Place a directory at the rule target path AFTER preflight cannot run or via a conflicting write:
    // Use a subdirectory at the rule target (which preflight catches) vs testing mid-loop refusal with a read-only parent:
    const ruleDir = join(dir, ".rerail", "rules");
    // To exercise mid-loop failure after helper overwrite, create a non-writable target file on POSIX (skip on Windows).
    const ruleTarget = join(ruleDir, "multi.rerail");
    writeFileSync(ruleTarget, "// original rule\n");
    if (process.platform !== "win32") {
      chmodSync(ruleTarget, 0o400);
      try {
        const result = writeRuleIntoCheckout(dir, {
          ruleId: "multi",
          fileName: "multi.rerail",
          document: {
            kind: "rerail",
            stored: { id: "multi", source: "// updated rule\n", files: { "lib/helper.rerail": "// updated helper\n" } },
          },
        }, { replace: true });
        expect("refused" in result).toBe(true);
        // Helper file must be restored to its original contents, not left half-written.
        expect(readFileSync(helperPath, "utf8")).toBe("// original helper\n");
      } finally {
        chmodSync(ruleTarget, 0o600);
      }
    }
  });

  it("deduplicates identical worktree rule catalogs across checkouts and bounds/prunes the catalog cache", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const wtA = addWorktree("dedup-a");
    const wtB = addWorktree("dedup-b");
    writeRule(main, "shared.json", jsonRule("shared", "steer"));
    const installed = testBundle();
    const mainContext = recordCheckout(db, main, "person");
    const recorded = recordedRuleFiles(db, installed, mainContext);

    // 1. Linked worktrees inheriting main's recorded rules (no own overrides) share the exact same RuleCatalog object
    // with each other AND with the repository-level recordedRuleCatalog.
    const catA = worktreeRuleCatalog(installed, wtA, undefined, recorded);
    const catB = worktreeRuleCatalog(installed, wtB, undefined, recorded);
    const catRepo = recordedRuleCatalog(installed, mainContext.repositoryKey, recorded);
    expect(catA).toBe(catB);
    expect(catA).toBe(catRepo);
    expect(worktreeRuleOrigin(catA, "shared")).toEqual({ kind: "main", checkoutPath: main });

    // 2. Checkouts holding identical own `.rerail/rules/` files share the exact same heavy Maps
    // (`documents`, `packs`, `packOf`, `sources`) while preserving distinct per-checkout `worktreeRuleOrigin`.
    writeRule(wtA, "shared.json", jsonRule("shared", "steer"));
    writeRule(wtB, "shared.json", jsonRule("shared", "steer"));
    const ownA = worktreeRuleCatalog(installed, wtA, undefined, recorded);
    const ownB = worktreeRuleCatalog(installed, wtB, undefined, recorded);
    expect(ownA).not.toBe(ownB);
    expect(ownA.documents).toBe(ownB.documents);
    expect(ownA.packs).toBe(ownB.packs);
    expect(ownA.packOf).toBe(ownB.packOf);
    expect(ownA.sources).toBe(ownB.sources);
    expect(worktreeRuleOrigin(ownA, "shared")).toEqual({ kind: "own", checkoutPath: wtA });
    expect(worktreeRuleOrigin(ownB, "shared")).toEqual({ kind: "own", checkoutPath: wtB });

    // 3. Cache size stays bounded at MAX_CACHED_CATALOGS across many ephemeral checkouts, and explicit forget evicts.
    const ephemeralParent = physicalPath(await temporaryDirectory());
    for (let i = 0; i < MAX_CACHED_CATALOGS + 10; i += 1) {
      const folder = join(ephemeralParent, `wt-${i}`);
      mkdirSync(folder);
      worktreeRuleCatalog(installed, folder, undefined, recorded);
    }
    expect(worktreeCatalogCacheSize()).toBeLessThanOrEqual(MAX_CACHED_CATALOGS);
    const last = join(ephemeralParent, `wt-${MAX_CACHED_CATALOGS + 9}`);
    const beforeForget = worktreeCatalogCacheSize();
    forgetCheckoutCatalog(last);
    expect(worktreeCatalogCacheSize()).toBe(beforeForget - 1);
  });

  it("re-records unchanged .rerail/rules/ when checkout_rule_files rows are deleted or modified underneath the memo", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const linked = addWorktree("f7-linked");
    writeRule(main, "no-print.json", jsonRule("no-print", "steer"));
    expect(modeIn(db, linked, "no-print")).toBe("steer");

    // Simulate another process or cascade wiping checkout_rule_files while the folder on disk is untouched.
    db.delete(checkoutRuleFiles).where(eq(checkoutRuleFiles.checkoutPath, main)).run();
    expect(checkoutRecordedRules(db, main)).toEqual([]);

    // Next read must re-record from main instead of short-circuiting on lastRecorded.
    expect(modeIn(db, linked, "no-print")).toBe("steer");
    expect(checkoutRecordedRules(db, main).map(row => row.ruleId)).toEqual(["no-print"]);
  });

  it("propagates a main checkout's unsatisfied .rerail/rerail.json to linked worktrees on older branches without deleting checkout_rule_files", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);
    const linked = addWorktree("older-branch");
    const installed = testBundle();
    const mainContext = recordCheckout(db, main, "person");
    const linkedContext = recordCheckout(db, linked, "person");

    // Seed main with a future-format rule row (simulating a newer Rerail having recorded it) plus an unsatisfied manifest.
    const futureText = `${JSON.stringify({ format: "rerail.policy/v2", id: "future-v2", revision: 1, mode: "steer" })}\n`;
    writeRule(main, "future-v2.json", futureText);
    db.insert(checkoutRuleFiles).values({
      checkoutPath: main,
      fileName: "future-v2.json",
      ruleId: "future-v2",
      document: { kind: "json", text: futureText },
      payloadHash: "sha256:future-v2",
      recordedAt: 1,
    }).run();
    const mainManifestPath = join(main, ".rerail", "rerail.json");
    writeFileSync(mainManifestPath, JSON.stringify({ core: ">=99.0.0" }));

    // Linked worktree has NO .rerail/rerail.json on disk, yet gets the single clear upgrade message instead of raw schema errors.
    const recorded = recordedRuleFiles(db, installed, linkedContext, "0.2.7");
    const linkedCatalog = sessionRuleCatalog(installed, linked, recorded, "0.2.7");
    expect(linkedCatalog.packs.has(WORKTREE_PACK_ID)).toBe(false);
    expect(linkedCatalog.skipped).toEqual([
      {
        path: mainManifestPath,
        packageName: null,
        version: null,
        reason: "This repository needs Rerail >=99.0.0 (you have 0.2.7). Run rerail update.",
      },
    ]);
    // Repository-level catalog (dashboard repository view) surfaces the same upgrade message.
    const repoCatalog = recordedRuleCatalog(installed, mainContext.repositoryKey, recorded);
    expect(repoCatalog.skipped).toEqual(linkedCatalog.skipped);

    // Main's manifest range is persisted additively in checkout_manifests, and existing checkout_rule_files rows are preserved.
    expect(db.select({ path: checkoutManifests.checkoutPath, coreRange: checkoutManifests.coreRange }).from(checkoutManifests).all())
      .toEqual([{ path: main, coreRange: ">=99.0.0" }]);
    expect(checkoutRecordedRules(db, main).map(row => row.ruleId)).toEqual(["future-v2"]);

    // Updating main's manifest to a satisfied range clears the gate and lets compatible rules load again.
    writeRule(main, "compat.json", jsonRule("compat", "steer"));
    rmSync(join(main, ".rerail", "rules", "future-v2.json"));
    writeFileSync(mainManifestPath, JSON.stringify({ core: ">=0.1.0" }));
    const afterUpdate = recordedRuleFiles(db, installed, linkedContext, "0.2.7");
    const updatedCatalog = sessionRuleCatalog(installed, linked, afterUpdate, "0.2.7");
    expect(updatedCatalog.packs.get(WORKTREE_PACK_ID)?.rules.map(rule => rule.id)).toEqual(["compat"]);
    expect(updatedCatalog.skipped).toEqual([]);
    expect(db.select({ coreRange: checkoutManifests.coreRange }).from(checkoutManifests).where(eq(checkoutManifests.checkoutPath, main)).get())
      .toEqual({ coreRange: ">=0.1.0" });

    // Removing main's manifest removes the checkout_manifests row.
    rmSync(mainManifestPath);
    recordedRuleFiles(db, installed, linkedContext, "0.2.7");
    expect(db.select().from(checkoutManifests).where(eq(checkoutManifests.checkoutPath, main)).all()).toEqual([]);

    // When main's manifest is deleted on disk while a stale checkout_manifests row remains (e.g. read-only DB),
    // the live on-disk check is final and immediately lifts the gate instead of staying stuck on the stale row.
    db.insert(checkoutManifests).values({ checkoutPath: main, coreRange: ">=99.0.0", recordedAt: 2 }).run();
    const readonlyDb = openRerailDatabase(db.$client.name, { readonly: true });
    try {
      const fromLiveDisk = ruleFilesRecordedFor(readonlyDb, mainContext.repositoryKey, "0.2.7");
      const liveCatalog = worktreeRuleCatalog(installed, linked, undefined, fromLiveDisk, "0.2.7");
      expect(liveCatalog.packs.get(WORKTREE_PACK_ID)?.rules.map(rule => rule.id)).toEqual(["compat"]);
      expect(liveCatalog.skipped).toEqual([]);
    } finally {
      readonlyDb.$client.close();
    }

    // RecordedRuleCache.files passes its resolved coreVersion through to ruleFilesRecordedFor.
    writeFileSync(mainManifestPath, JSON.stringify({ core: ">=0.3.0" }));
    const cache = new RecordedRuleCache(db);
    const cachedOld = cache.files(installed, linkedContext, "0.2.7");
    expect(cachedOld).toEqual([
      expect.objectContaining({
        path: mainManifestPath,
        manifestGate: true,
        problem: "This repository needs Rerail >=0.3.0 (you have 0.2.7). Run rerail update.",
      }),
    ]);

    // Only when disk cannot read main's manifest (OS I/O error such as EACCES) does ruleFilesRecordedFor fall back
    // to the stored checkout_manifests row so the upgrade message still surfaces.
    if (process.platform !== "win32" && process.getuid?.() !== 0) {
      db.insert(checkoutManifests).values({ checkoutPath: main, coreRange: ">=99.0.0", recordedAt: 3 })
        .onConflictDoUpdate({ target: checkoutManifests.checkoutPath, set: { coreRange: ">=99.0.0", recordedAt: 3 } }).run();
      chmodSync(mainManifestPath, 0o000);
      try {
        const fromFallback = ruleFilesRecordedFor(db, mainContext.repositoryKey, "0.2.7");
        const fallbackCatalog = worktreeRuleCatalog(installed, linked, undefined, fromFallback, "0.2.7");
        expect(fallbackCatalog.packs.has(WORKTREE_PACK_ID)).toBe(false);
        expect(fallbackCatalog.skipped).toEqual([
          expect.objectContaining({
            path: mainManifestPath,
            reason: "This repository needs Rerail >=99.0.0 (you have 0.2.7). Run rerail update.",
          }),
        ]);
      } finally {
        chmodSync(mainManifestPath, 0o600);
      }
    }
  });

  it("memoizes unchanged malformed .rerail/rerail.json in recordCheckout and recovers immediately when fixed", async () => {
    const db = await temporaryDatabase();
    const { main } = await repository(db);
    const installed = testBundle();
    const mainContext = recordCheckout(db, main, "person");
    writeRule(main, "compat.json", jsonRule("compat", "steer"));
    recordedRuleFiles(db, installed, mainContext, "0.2.7");
    expect(checkoutRecordedRules(db, main).map(row => row.ruleId)).toEqual(["compat"]);

    // Break .rerail/rerail.json: first recording checks the manifest and preserves existing rows.
    const manifestPath = join(main, ".rerail", "rerail.json");
    writeFileSync(manifestPath, "{ broken");
    vi.mocked(checkRepositoryManifest).mockClear();
    expect(recordRepositoryRules(db, installed, mainContext.repositoryKey, 1, "0.2.7")).toBe("unchanged");
    expect(vi.mocked(checkRepositoryManifest)).toHaveBeenCalled();

    // Repeated recordings while the malformed manifest is unchanged hit the recording memo without re-reading disk.
    vi.mocked(checkRepositoryManifest).mockClear();
    let now = 1_000;
    const cache = new RecordedRuleCache(db, () => now);
    expect(recordRepositoryRules(db, installed, mainContext.repositoryKey, 2, "0.2.7")).toBe("unchanged");
    expect(recordCheckoutRules(db, installed, mainContext, 3, "0.2.7")).toBe("unchanged");
    expect(vi.mocked(checkRepositoryManifest)).not.toHaveBeenCalled();
    expect(checkoutRecordedRules(db, main).map(row => row.ruleId)).toEqual(["compat"]);

    // Fixing .rerail/rerail.json invalidates the memo immediately and records new rules cleanly.
    writeFileSync(manifestPath, JSON.stringify({ core: ">=0.1.0" }));
    writeRule(main, "after-fix.json", jsonRule("after-fix", "steer"));
    now += SIBLING_READ_INTERVAL_MS + 1;
    const recovered = cache.files(installed, mainContext, "0.2.7");
    expect(vi.mocked(checkRepositoryManifest)).toHaveBeenCalled();
    expect(recovered.map(file => file.recorded?.ruleId).sort()).toEqual(["after-fix", "compat"]);
    expect(checkoutRecordedRules(db, main).map(row => row.ruleId).sort()).toEqual(["after-fix", "compat"]);
  });
});

describe("issue #1613: bare-clone layouts and committed branch deletions/renames", () => {
  async function bareCloneWithWorktrees(): Promise<{
    readonly parent: string;
    readonly bare: string;
    readonly bwa: string;
    readonly bwb: string;
  }> {
    const parent = physicalPath(await temporaryDirectory());
    const seed = join(parent, "seed");
    mkdirSync(seed);
    git(seed, "init", "--quiet", "-b", "main");
    writeFileSync(join(seed, "README.md"), "# bare demo\n");
    git(seed, "add", ".");
    git(seed, "commit", "--quiet", "-m", "init");

    const bare = join(parent, "bare.git");
    git(parent, "clone", "--quiet", "--bare", seed, bare);
    git(bare, "remote", "set-url", "origin", "https://example.com/acme/bare.git");
    const bwa = join(parent, "bwa");
    const bwb = join(parent, "bwb");
    git(bare, "worktree", "add", "--quiet", bwa, "main");
    git(bare, "worktree", "add", "--quiet", "-b", "feature", bwb);
    return { parent, bare, bwa, bwb };
  }

  it("promotes a person-started primary worktree in a bare clone, spreads uncommitted rules to siblings, and blocks automatic self-promotion (case 1)", async () => {
    const db = await temporaryDatabase();
    const { parent, bare, bwa, bwb } = await bareCloneWithWorktrees();

    // Person starts Rerail in bwa (on bare.git/HEAD) then bwb (feature): bwa becomes primary (main = true), bwb stays false.
    const ctxA = recordCheckout(db, bwa, "person");
    setUpRepository(db, ctxA.repositoryKey, { packs: [] });
    const ctxB = recordCheckout(db, bwb, "person");
    expect(ctxA.main).toBe(true);
    expect(ctxB.main).toBe(false);
    expect(db.select({ main: checkouts.main }).from(checkouts).where(eq(checkouts.checkoutPath, bwa)).get()).toEqual({ main: true });
    expect(db.select({ main: checkouts.main }).from(checkouts).where(eq(checkouts.checkoutPath, bwb)).get()).toEqual({ main: false });

    // Re-recording bwa by person keeps main = true sticky (never resets to location.main === false).
    expect(recordCheckout(db, bwa, "person").main).toBe(true);
    expect(db.select({ main: checkouts.main }).from(checkouts).where(eq(checkouts.checkoutPath, bwa)).get()).toEqual({ main: true });

    // Uncommitted rule in bwa spreads to bwb; uncommitted rule in bwb stays local to bwb.
    writeRule(bwa, "no-console-log.json", jsonRule("local:no-console-log", "steer"));
    writeRule(bwb, "bwb-only.json", jsonRule("local:bwb-only", "log"));
    expect(modeIn(db, bwa, "local:no-console-log")).toBe("steer");
    expect(modeIn(db, bwb, "local:no-console-log")).toBe("steer");
    expect(modeIn(db, bwb, "local:bwb-only")).toBe("log");
    expect(modeIn(db, bwa, "local:bwb-only")).toBeUndefined();

    // Export finds bwa as main checkout and omits bwb-only; import writes back into a fresh bare clone's primary worktree.
    const leftOut = recordEveryRepositoryRules(db, testBundle());
    expect(leftOut).toEqual([expect.objectContaining({ path: join(bwb, ".rerail", "rules", "bwb-only.json") })]);
    const dump = JSON.parse(JSON.stringify(exportRulesDump(db))) as RulesDump;
    expect(dump.repositories[0]?.rules?.map(r => r.ruleId)).toEqual(["local:no-console-log"]);

    // Starting in a feature worktree first auto-registers the bare.git/HEAD worktree (bwa) as primary.
    const dbPeer = await temporaryDatabase();
    const peerCtx = recordCheckout(dbPeer, bwb, "person");
    setUpRepository(dbPeer, peerCtx.repositoryKey, { packs: [] });
    expect(peerCtx.main).toBe(false);
    expect(dbPeer.select({ main: checkouts.main, accepted: checkouts.accepted }).from(checkouts)
      .where(eq(checkouts.checkoutPath, bwa)).get()).toEqual({ main: true, accepted: true });
    expect(modeIn(dbPeer, bwb, "local:no-console-log")).toBe("steer");

    // Fallback when primary worktree is removed: next person start promotes remaining worktree and demotes the stale off-disk primary row.
    git(bare, "worktree", "remove", "--force", bwa);
    const bwc = join(parent, "bwc");
    git(bare, "worktree", "add", "--quiet", "-b", "other", bwc);
    const promoted = recordCheckout(db, bwb, "person");
    expect(promoted.main).toBe(true);
    expect(db.select({ main: checkouts.main }).from(checkouts).where(eq(checkouts.checkoutPath, bwa)).get()).toEqual({ main: false });
    expect(db.select({ main: checkouts.main }).from(checkouts).where(eq(checkouts.checkoutPath, bwb)).get()).toEqual({ main: true });
    expect(modeIn(db, bwc, "local:bwb-only")).toBe("log");

    // Threat-model guard: automatic recording in a bare clone NEVER promotes any worktree to main = true.
    const dbAuto = await temporaryDatabase();
    const autoBase = await bareCloneWithWorktrees();
    const autoA = recordCheckout(dbAuto, autoBase.bwa, "automatic");
    setUpRepository(dbAuto, autoA.repositoryKey, { packs: [] });
    const autoB = recordCheckout(dbAuto, autoBase.bwb, "automatic");
    expect(autoA.main).toBe(false);
    expect(autoB.main).toBe(false);
    writeRule(autoBase.bwa, "agent-inject.json", jsonRule("local:agent-inject", "steer"));
    const installed = testBundle();
    const catalogB = sessionRuleCatalog(installed, autoBase.bwb, recordedRuleFiles(dbAuto, installed, autoB));
    expect(catalogB.documents.has("local:agent-inject")).toBe(false);
    // Deleting .git (even while keeping the clone id via .rerail/repository-id) never promotes a bare worktree.
    rmSync(join(autoBase.bwa, ".git"), { force: true });
    mkdirSync(join(autoBase.bwa, ".rerail"), { recursive: true });
    writeFileSync(join(autoBase.bwa, ".rerail", "repository-id"), `${autoA.cloneId}\n`);
    expect(recordCheckout(dbAuto, autoBase.bwa, "automatic").main).toBe(false);
    expect(dbAuto.select({ main: checkouts.main }).from(checkouts).where(eq(checkouts.checkoutPath, autoBase.bwa)).get()).toEqual({ main: false });
    expect(sessionRuleCatalog(installed, autoBase.bwb, recordedRuleFiles(dbAuto, installed, autoB)).documents.has("local:agent-inject")).toBe(false);
  });

  it("suppresses committed rules deleted or renamed on a worktree branch while still spreading uncommitted and newly committed main rules (case 2)", async () => {
    const db = await temporaryDatabase();
    const { main, addWorktree } = await repository(db);

    // Commit no-console-log.json on main before branching.
    writeRule(main, "no-console-log.json", jsonRule("local:no-console-log", "steer"));
    git(main, "add", ".rerail/rules/no-console-log.json");
    git(main, "commit", "--quiet", "-m", "add no-console-log rule");

    // Worktree `drop`: branches off and deletes the committed rule (`git rm` + commit).
    const drop = addWorktree("drop");
    git(drop, "rm", "--quiet", ".rerail/rules/no-console-log.json");
    git(drop, "commit", "--quiet", "-m", "delete the rule on this branch");

    // Worktree `renamed`: branches off, renames the file and changes rule id + commits.
    const renamed = addWorktree("renamed");
    git(renamed, "rm", "--quiet", ".rerail/rules/no-console-log.json");
    writeRule(renamed, "no-console.json", jsonRule("local:no-console", "steer"));
    git(renamed, "add", ".rerail/rules/no-console.json");
    git(renamed, "commit", "--quiet", "-m", "rename rule and id");

    // Worktree `local-del`: deletes the committed rule uncommitted (`git rm` without commit).
    const localDel = addWorktree("local-del");
    git(localDel, "rm", "--quiet", ".rerail/rules/no-console-log.json");

    // Main ALSO adds: (a) a newly committed rule AFTER the worktrees branched off, and (b) an uncommitted rule.
    writeRule(main, "newly-committed.json", jsonRule("local:newly-committed", "steer"));
    git(main, "add", ".rerail/rules/newly-committed.json");
    git(main, "commit", "--quiet", "-m", "add newly-committed rule on main");
    writeRule(main, "uncommitted-main.json", jsonRule("local:uncommitted-main", "log"));

    // Main runs all three of its rules.
    expect(modeIn(db, main, "local:no-console-log")).toBe("steer");
    expect(modeIn(db, main, "local:newly-committed")).toBe("steer");
    expect(modeIn(db, main, "local:uncommitted-main")).toBe("log");

    // `drop` is NOT steered by the deleted rule, while uncommitted AND newly committed main rules DO spread!
    expect(modeIn(db, drop, "local:no-console-log")).toBeUndefined();
    expect(modeIn(db, drop, "local:newly-committed")).toBe("steer");
    expect(modeIn(db, drop, "local:uncommitted-main")).toBe("log");

    // `renamed` does NOT run the old id from main, runs its renamed id, and receives uncommitted + newly committed rules.
    expect(modeIn(db, renamed, "local:no-console-log")).toBeUndefined();
    expect(modeIn(db, renamed, "local:no-console")).toBe("steer");
    expect(modeIn(db, renamed, "local:newly-committed")).toBe("steer");
    expect(modeIn(db, renamed, "local:uncommitted-main")).toBe("log");

    // `local-del` (uncommitted `git rm`) is NOT steered by main's copy, while still receiving uncommitted + newly committed rules.
    expect(modeIn(db, localDel, "local:no-console-log")).toBeUndefined();
    expect(modeIn(db, localDel, "local:newly-committed")).toBe("steer");
    expect(modeIn(db, localDel, "local:uncommitted-main")).toBe("log");
  });

  it("suppresses a committed rule deleted in a separate clone even when main has unpushed local commits", async () => {
    const remote = await bareRemote();
    const db = await temporaryDatabase();
    const main = await cloneOn(db, remote, "clone-main");
    writeRule(main.path, "no-console-log.json", jsonRule("local:no-console-log", "steer"));
    git(main.path, "add", ".rerail/rules/no-console-log.json");
    git(main.path, "commit", "--quiet", "-m", "commit rule");
    git(main.path, "push", "--quiet", remote, "main");

    // Second separate clone branches off after the rule commit and deletes it.
    const other = await cloneOn(db, remote, "clone-other");
    git(other.path, "checkout", "--quiet", "-b", "drop-rule");
    git(other.path, "rm", "--quiet", ".rerail/rules/no-console-log.json");
    git(other.path, "commit", "--quiet", "-m", "delete rule in separate clone");

    // Main adds an UNPUSHED commit (so main's HEAD is unknown to other's object store) plus an uncommitted rule.
    writeFileSync(join(main.path, "unpushed.txt"), "local\n");
    git(main.path, "add", "unpushed.txt");
    git(main.path, "commit", "--quiet", "-m", "unpushed main commit");
    writeRule(main.path, "uncommitted.json", jsonRule("local:uncommitted", "log"));

    expect(modeIn(db, other.path, "local:no-console-log")).toBeUndefined();
    expect(modeIn(db, other.path, "local:uncommitted")).toBe("log");
  });

  it("clears the recorded-rule memo on re-insert after an external checkout deletion cascades checkout_rule_files", async () => {
    const db = await temporaryDatabase();
    const { main } = await repository(db);
    const mainCtx = recordCheckout(db, main, "person");
    writeRule(main, "local.json", jsonRule("local:reinsert-check", "steer"));
    const installed = testBundle();
    let clock = 1_000;
    const cache = new RecordedRuleCache(db, () => clock);
    // Warm both the in-process memo and `#siblingsReadAt` for `main`.
    cache.files(installed, mainCtx);
    expect(db.select().from(checkoutRuleFiles).where(eq(checkoutRuleFiles.checkoutPath, main)).all()).toHaveLength(1);

    // Simulate another process deleting the checkout row directly in SQLite (cascading `checkout_rule_files`).
    db.$client.prepare("DELETE FROM checkouts WHERE checkout_path = ?").run(main);
    expect(db.select().from(checkoutRuleFiles).where(eq(checkoutRuleFiles.checkoutPath, main)).all()).toEqual([]);

    // Re-inserting via `recordCheckout` must clear the stale memo so the fast-path `RecordedRuleCache` read
    // (still within `SIBLING_READ_INTERVAL_MS`) immediately repopulates `checkout_rule_files`.
    const reinserted = recordCheckout(db, main, "person");
    clock += 500;
    cache.files(installed, reinserted);
    expect(db.select().from(checkoutRuleFiles).where(eq(checkoutRuleFiles.checkoutPath, main)).all()
      .map(row => row.ruleId)).toEqual(["local:reinsert-check"]);
  });
});
