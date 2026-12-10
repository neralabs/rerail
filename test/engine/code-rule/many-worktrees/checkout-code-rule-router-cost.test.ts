import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";

/** Git processes Rerail started (`spawnSync`, `execFile` or `spawn`); the test's own `git` uses `execFileSync`. */
const gitProcesses = vi.hoisted(() => ({ started: 0 }));
vi.mock("node:child_process", async importOriginal => {
  const original = await importOriginal<typeof import("node:child_process")>();
  const counted = <F extends (file: string, ...rest: never[]) => unknown>(start: F): F => ((file: string, ...rest: never[]) => {
    if (/(^|[\\/])git(\.exe)?$/iu.test(file)) gitProcesses.started += 1;
    return start(file, ...rest);
  }) as F;
  return { ...original, spawnSync: counted(original.spawnSync), execFile: counted(original.execFile), spawn: counted(original.spawn) };
});

/**
 * The questions Rerail asked a folder about which clone is there (its clone id file read, its `.git` entry's identity
 * read), from outside the module that answers them.
 */
const folderQuestions = vi.hoisted(() => ({ asked: 0 }));
vi.mock("../../../../src/engine/catalog/repository-identity.js", async importOriginal => {
  const original = await importOriginal<typeof import("../../../../src/engine/catalog/repository-identity.js")>();
  return {
    ...original,
    readCloneIdAt: (identityPath: string) => {
      folderQuestions.asked += 1;
      return original.readCloneIdAt(identityPath);
    },
    folderIdentity: (folder: string) => {
      folderQuestions.asked += 1;
      return original.folderIdentity(folder);
    },
  };
});

import Database from "better-sqlite3";
import { CheckoutOwners } from "../../../../src/engine/catalog/checkout-owner.js";
import { recordCheckout } from "../../../../src/engine/catalog/repository-registry.js";
import { setRuleSetting } from "../../../../src/engine/catalog/rule-configuration.js";
import { CheckoutCodeRuleRouter } from "../../../../src/engine/code-rule/checkout-code-rule-router.js";
import { CheckoutCatalogs, startingCheckout } from "../../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { codeRuleSchema } from "../../../../src/engine/code-rule/code-rule-schema.js";
import { openRerailDatabase, type RerailDatabase } from "../../../../src/engine/storage/database.js";
import { setCheckoutStarted } from "../../../../src/runtime/index.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

const cleanups: Array<() => Promise<void>> = [];
afterEach(async () => {
  for (const cleanup of cleanups.splice(0).reverse()) await cleanup();
  failedRuns.splice(0);
});

/** The failed runs every router of this file recorded, each with the checkout whose lane recorded it. */
const failedRuns: Array<{ readonly root: string; readonly messages: readonly string[] }> = [];

/** Statements run on the connection `counting` names, prepared once or for one run. */
const statements = { counting: undefined as unknown, run: 0 };
{
  const probe = new Database(":memory:");
  const prototype = Object.getPrototypeOf(probe.prepare("SELECT 1")) as Record<string, (...parameters: unknown[]) => unknown>;
  probe.close();
  for (const method of ["run", "get", "all", "iterate"]) {
    const run = prototype[method]!;
    prototype[method] = function (this: { database: unknown }, ...parameters: unknown[]) {
      if (this.database === statements.counting) statements.run += 1;
      return run.apply(this, parameters);
    };
  }
}

function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd, stdio: "ignore" });
}

const RULE = codeRuleSchema.parse({
  format: "rerail.policy/v1", id: "test:needle", revision: 1, mode: "steer",
  scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{ id: "needle", violation: { code: "NEEDLE", anchor: "witness.span", message: "No NEEDLE" }, forbid: { regex: { pattern: "NEEDLE", source: "file.content" } } }],
});

/**
 * A session in a started repository's main checkout with `count` Git worktrees beside it, as a repository many agents
 * work in has. The session works in every worktree, as a call there registers each (`workingCheckout`), and the walk
 * of them asks the main checkout's lane, which holds the same rules. With `lanes` (the default) the session has a lane
 * open in each worktree too, as an edit there opens one; without, the walk's answers are all it has of them.
 */
async function sessionWithWorktrees(count: number, lanes = true) {
  const base = await realpath(await mkdtemp(join(tmpdir(), "rerail-router-cost-")));
  cleanups.push(() => removeFolder(base));
  const main = join(base, "main");
  await mkdir(join(main, "api"), { recursive: true });
  await writeFile(join(main, "api", "x.py"), "x = 1\n");
  git(base, "init", "--quiet", "-b", "main", main);
  git(main, "add", ".");
  git(main, "commit", "--quiet", "-m", "seed");
  const databasePath = join(base, "rerail.sqlite");
  setUpTestRepository(main, { library: [{ kind: "code", rule: RULE }] }, databasePath);
  const worktrees: string[] = [];
  for (let index = 0; index < count; index += 1) {
    const worktree = join(base, "worktrees", `w${index}`);
    git(main, "worktree", "add", "--quiet", "--detach", worktree, "HEAD");
    worktrees.push(await realpath(worktree));
  }
  const catalogs = new CheckoutCatalogs(databasePath);
  const owners = new CheckoutOwners(() => catalogs.recordedCheckoutsVersion());
  const auditor = await openRouter(main, { owners, catalogs }, "session");
  cleanups.push(async () => {
    await auditor.close();
    catalogs.close();
  });
  // The first look-up of each worktree records it; the next one finds them recorded.
  for (let ask = 0; ask < 2; ask += 1) {
    expect(worktrees.map(worktree => auditor.workingCheckout(join(worktree, ".rerail-call-folder")))).toEqual(worktrees);
  }
  for (const worktree of worktrees) expect(auditor.acceptsPath(join(worktree, "api", "x.py"))).toBe(true);
  if (lanes) for (const worktree of worktrees) auditor.ignoredEdit(join(worktree, "api", "x.py"));
  return { base, main, databasePath, worktrees, catalogs, owners, auditor };
}

/** A session's router in `folder`, open, over `shared`: the runtime gives every session the same catalogs and owners. */
async function openRouter(
  folder: string,
  shared: { readonly owners: CheckoutOwners; readonly catalogs: CheckoutCatalogs },
  sessionId: string,
): Promise<CheckoutCodeRuleRouter> {
  const roots = new Map<string, string>();
  const auditor = new CheckoutCodeRuleRouter({
    sessionRoot: folder, startingCheckout: startingCheckout(shared.owners, folder).checkoutRoot, ...shared,
    steerDelivery: { requestSteer: async () => undefined },
    audits: {
      start: input => {
        const auditId = `audit-${roots.size}`;
        roots.set(auditId, input.workspaceRoot);
        return auditId;
      },
      finish: (auditId, result) => {
        if (result.status === "failed") failedRuns.push({ root: roots.get(auditId)!, messages: (result.failures ?? []).map(failure => failure.message) });
      },
      progress: () => undefined,
      interrupt: () => undefined,
    },
  });
  await auditor.openWorkspace(sessionId);
  return auditor;
}

/**
 * What `work` costs: the statements it runs on `database`'s connection, the Git processes it starts, and the questions
 * it asks folders about which clone is there (`folderQuestions`).
 */
async function cost(database: RerailDatabase, work: () => Promise<void> | void): Promise<{ statements: number; gitProcesses: number; folderQuestions: number }> {
  statements.counting = database.$client;
  statements.run = 0;
  const started = gitProcesses.started;
  const asked = folderQuestions.asked;
  try {
    await work();
  } finally {
    statements.counting = undefined;
  }
  return { statements: statements.run, gitProcesses: gitProcesses.started - started, folderQuestions: folderQuestions.asked - asked };
}

function withDatabase(databasePath: string, write: (database: RerailDatabase) => void): void {
  const database = openRerailDatabase(databasePath);
  try {
    write(database);
  } finally {
    database.$client.close();
  }
}

/** Turns the rule on or off in `checkout` by a setting of the checkout's own, as `rerail rules` does from another process. */
function turnRule(database: RerailDatabase, checkout: string, on: boolean): void {
  setRuleSetting(database, { owner: { kind: "checkout", checkoutPath: checkout }, folder: "", targetKind: "rule", targetId: RULE.id, on, mode: null });
}

/** A rule that only `worktree`'s own `.rerail/rules` holds, as a person writes one there. */
const OWN_RULE = "test:own";
async function writeOwnRule(worktree: string): Promise<void> {
  await mkdir(join(worktree, ".rerail", "rules"), { recursive: true });
  await writeFile(join(worktree, ".rerail", "rules", "own.json"), JSON.stringify({ ...RULE, id: OWN_RULE }));
}

/** Gives the worktree's own rule a config, which only a code rule by Rerail takes: every checkout it reaches skips the rule. */
function breakOwnRule(database: RerailDatabase, owner: Parameters<typeof setRuleSetting>[1]["owner"]): void {
  setRuleSetting(database, { owner, folder: "", targetKind: "rule", targetId: OWN_RULE, on: null, mode: null, config: { nope: "x" } });
}

/**
 * An edit in `worktree` audited to its end, which waits for its lane's newest rules to attach their storage: on Windows
 * a store still attaching when the test ends keeps its folder from being removed.
 */
async function auditEditIn(auditor: CheckoutCodeRuleRouter, worktree: string, revision: number): Promise<void> {
  await auditor.auditGeneratedEdits("session", { revision, checkpoints: ["edit"], edits: [{ path: join(worktree, "api", "x.py"), language: "python", generatedText: `x = ${revision}\n` }] });
  await auditor.settleGeneratedEdits();
}

/** The messages of the failed runs the lane of `root` recorded that say a rule is skipped. */
function skippedIn(root: string): string[] {
  return failedRuns.filter(run => run.root === root).flatMap(run => run.messages).filter(message => message.includes(" is skipped: "));
}

const SKIPPED = expect.stringMatching(/^policy rule test:own \(rerail\) is skipped: /u);

describe("CheckoutCodeRuleRouter in a repository with many worktrees", () => {
  /** An edit tool call as the runtime and the bridge drive the router: an event, its begin, its result, its finish. */
  async function editToolCall(auditor: CheckoutCodeRuleRouter, revision: number): Promise<void> {
    auditor.refreshCodeRules();
    auditor.refreshCodeRules();
    auditor.acceptsPath("api/x.py");
    auditor.refreshCodeRules();
    auditor.refreshCodeRules();
    auditor.ignoredEdit("api/x.py");
    auditor.ignoreRuleRoots();
    await auditor.auditGeneratedEdits("session", { revision, checkpoints: ["edit"], edits: [{ path: "api/x.py", language: "python", generatedText: "x = 2\n" }] });
    await auditor.settleGeneratedEdits();
  }

  it("costs one tool call the same statements, Git processes and questions of folders however many worktrees the session knows", async () => {
    const costOf = async (count: number, lanes: boolean) => {
      const { catalogs, auditor } = await sessionWithWorktrees(count, lanes);
      await editToolCall(auditor, 1);
      return await cost(catalogs.database, () => editToolCall(auditor, 2));
    };
    // Each worktree with a lane of its own, and each answered for by the main checkout's lane alone.
    for (const lanes of [true, false]) {
      const few = await costOf(1, lanes);
      expect(await costOf(6, lanes)).toEqual(few);
      // The checkout declares no submodules, so its ignore rules ask Git nothing.
      expect(few.gitProcesses).toBe(0);
      // Counted, so a mock that stopped counting fails here: a tool call asks five, with lanes or without.
      expect({ lanes, folderQuestions: few.folderQuestions }).toEqual({ lanes, folderQuestions: 5 });
    }
  }, 60_000);

  it("reads the session checkout's rules at every event, so what its catalog reports is current before any tool call", async () => {
    const { main, databasePath, catalogs, auditor } = await sessionWithWorktrees(1);
    const catalog = catalogs.catalog(main);
    expect(catalog.status.ruleCount).toBe(1);
    const repositoryKey = catalogs.checkout(main)!.repositoryKey;
    withDatabase(databasePath, database => {
      setRuleSetting(database, { owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: RULE.id, on: false, mode: null });
    });
    // An event with no tool call, as a message's end is: the runtime then reports the session's rule coverage from it.
    auditor.refreshCodeRules();
    expect(catalog.status.ruleCount).toBe(0);
  }, 60_000);

  it("reads the session checkout's own rules folder at every event, which changes no rule configuration", async () => {
    const { main, catalogs, auditor } = await sessionWithWorktrees(1);
    // A first event reads every lane's rules once, as the session's first event does.
    auditor.refreshCodeRules();
    const catalog = catalogs.catalog(main);
    const before = catalog.status.ruleCount;
    // A rule file written in the checkout's own `.rerail/rules` leaves the database as it was: only the read of the
    // session's own lane at the event picks it up.
    await writeOwnRule(main);
    auditor.refreshCodeRules();
    expect(catalog.status.ruleCount).toBe(before + 1);
    // The new rule's storage attaches after the read: on Windows a store still attaching keeps its folder at the end.
    await auditEditIn(auditor, main, 1);
  }, 60_000);

  it("reads a worktree's rules when its lane opens again, after events that did not use the lane before it closed", async () => {
    const { databasePath, worktrees: [worktree], auditor } = await sessionWithWorktrees(1);
    const path = join(worktree!, "api", "x.py");
    withDatabase(databasePath, database => turnRule(database, worktree!, false));
    auditor.refreshCodeRules();
    expect(auditor.acceptsPath(path)).toBe(false);
    withDatabase(databasePath, database => turnRule(database, worktree!, true));
    auditor.refreshCodeRules();
    auditor.refreshCodeRules();
    withDatabase(databasePath, database => setCheckoutStarted(database, recordCheckout(database, worktree!, "person"), false));
    auditor.refreshCodeRules();
    withDatabase(databasePath, database => setCheckoutStarted(database, recordCheckout(database, worktree!, "person"), true));
    auditor.refreshCodeRules();
    expect(auditor.acceptsPath(path)).toBe(true);
  }, 60_000);

  it("opens a lane with a worktree's rules as they are, though another session's lane read them before a change", async () => {
    const { main, databasePath, worktrees: [worktree], catalogs, owners, auditor } = await sessionWithWorktrees(1);
    withDatabase(databasePath, database => turnRule(database, worktree!, false));
    // The first session's event leaves its lane in the worktree as it was until it next uses it.
    auditor.refreshCodeRules();
    const second = await openRouter(main, { owners, catalogs }, "second");
    cleanups.push(() => second.close());
    second.refreshCodeRules();
    expect(second.acceptsPath(join(worktree!, "api", "x.py"))).toBe(false);
  }, 60_000);

  it("opens a lane with a worktree's own rules folder as it is, though another session's lane read it before a file was written there", async () => {
    const { main, worktrees: [worktree], catalogs, owners, auditor } = await sessionWithWorktrees(1);
    const path = join(worktree!, "api", "x.py");
    // The first session's lane in the worktree reads its rules, and an event of the session reads every lane's once.
    expect(auditor.acceptsPath(path)).toBe(true);
    auditor.refreshCodeRules();
    const catalog = catalogs.catalog(worktree!);
    const before = catalog.status.ruleCount;
    // A file in another checkout's `.rerail/rules` changes no rule configuration: the first session's event leaves its
    // lane there as it was until it next uses it.
    await writeOwnRule(worktree!);
    auditor.refreshCodeRules();
    expect(catalog.status.ruleCount).toBe(before);
    const second = await openRouter(main, { owners, catalogs }, "second");
    cleanups.push(() => second.close());
    second.refreshCodeRules();
    expect(second.acceptsPath(path)).toBe(true);
    expect(catalog.status.ruleCount).toBe(before + 1);
    // Each lane's newest rules attach their storage after the read: on Windows a store still attaching keeps its folder.
    await auditEditIn(auditor, worktree!, 1);
    await second.auditGeneratedEdits("second", { revision: 1, checkpoints: ["edit"], edits: [{ path, language: "python", generatedText: "x = 1\n" }] });
    await second.settleGeneratedEdits();
  }, 60_000);

  it("names a worktree Git creates again at its path, though the session looked it up while it was gone", async () => {
    const { base, main, worktrees: [worktree], auditor } = await sessionWithWorktrees(1);
    const probe = join(worktree!, ".rerail-call-folder");
    await removeFolder(worktree!);
    // Another worktree changes Git's registry, so a look-up while the worktree is gone asks it again.
    git(main, "worktree", "add", "--quiet", "--detach", join(base, "worktrees", "other"), "HEAD");
    auditor.refreshCodeRules();
    auditor.refreshOwners([probe]);
    auditor.workingCheckout(probe);
    // Over the entry Git still lists, `add -f` writes the same name and Git folder: the registry reads as it did.
    git(main, "worktree", "add", "--quiet", "-f", "--detach", worktree!, "HEAD");
    auditor.refreshCodeRules();
    auditor.refreshOwners([probe]);
    expect(auditor.workingCheckout(probe)).toBe(worktree);
    expect(auditor.acceptsPath(join(worktree!, "api", "x.py"))).toBe(true);
  }, 60_000);

  it("closes the lane of a worktree another process stops at the next event, and audits with a setting changed elsewhere", async () => {
    const { databasePath, worktrees: [stopped, turnedOff], auditor } = await sessionWithWorktrees(2);
    const needle = (worktree: string) => [{ path: join(worktree, "api", "x.py"), language: "python" as const, generatedText: "NEEDLE\n" }];
    await auditor.auditGeneratedEdits("session", { revision: 1, checkpoints: ["edit"], edits: needle(stopped!) });
    await auditor.settleGeneratedEdits();
    const steered = await auditor.auditGeneratedEdits("session", { revision: 2, checkpoints: ["edit"], edits: [] });
    expect(steered.violations.map(violation => violation.code)).toEqual(["NEEDLE"]);

    withDatabase(databasePath, database => {
      setCheckoutStarted(database, recordCheckout(database, stopped!, "person"), false);
      setRuleSetting(database, { owner: { kind: "checkout", checkoutPath: turnedOff! }, folder: "", targetKind: "rule", targetId: RULE.id, on: false, mode: null });
    });
    auditor.refreshCodeRules();

    await auditor.auditGeneratedEdits("session", { revision: 3, checkpoints: ["edit"], edits: needle(turnedOff!) });
    await auditor.settleGeneratedEdits();
    const next = await auditor.auditGeneratedEdits("session", { revision: 4, checkpoints: ["edit"], edits: [] });
    expect(next.violations).toEqual([]);
    expect(auditor.acceptsPath(join(stopped!, "api", "x.py"))).toBe(false);
    expect(auditor.acceptsPath("api/x.py")).toBe(true);
  }, 60_000);

  it("records a rule that a repository setting made elsewhere leaves unrunnable in a worktree at the next event, though no tool call uses that worktree", async () => {
    const { main, databasePath, worktrees: [worktree], catalogs, auditor } = await sessionWithWorktrees(1);
    await writeOwnRule(worktree!);
    auditor.refreshCodeRules();
    await auditEditIn(auditor, worktree!, 1);
    const repositoryKey = catalogs.checkout(main)!.repositoryKey;
    withDatabase(databasePath, database => breakOwnRule(database, { kind: "repository", repositoryKey }));
    // An event with no tool call, as a message's end is: nothing uses the worktree's lane.
    auditor.refreshCodeRules();
    expect(skippedIn(worktree!)).toEqual([SKIPPED]);
    // The main checkout runs the worktree's rule as recorded, so the repository's setting leaves it unrunnable there too.
    expect(skippedIn(main)).toEqual([SKIPPED]);
    await auditEditIn(auditor, worktree!, 2);
  }, 60_000);

  it("records a rule that a setting of another worktree's own leaves unrunnable there at the next event, and nowhere else", async () => {
    const { main, databasePath, worktrees: [worktree], auditor } = await sessionWithWorktrees(1);
    await writeOwnRule(worktree!);
    auditor.refreshCodeRules();
    await auditEditIn(auditor, worktree!, 1);
    withDatabase(databasePath, database => breakOwnRule(database, { kind: "checkout", checkoutPath: worktree! }));
    auditor.refreshCodeRules();
    expect(skippedIn(worktree!)).toEqual([SKIPPED]);
    expect(skippedIn(main)).toEqual([]);
    // Recorded once: the next events find nothing changed and read no other lane's rules.
    auditor.refreshCodeRules();
    auditor.refreshCodeRules();
    expect(skippedIn(worktree!)).toEqual([SKIPPED]);
    await auditEditIn(auditor, worktree!, 2);
  }, 60_000);

  it("records a rule that a rule file written in another worktree leaves unrunnable there when the session ends, though no walk or tool call used that worktree", async () => {
    const { databasePath, worktrees: [worktree], auditor } = await sessionWithWorktrees(1);
    // The worktree's own setting gives `test:own` a config it does not take, before any rule of that id exists there.
    withDatabase(databasePath, database => breakOwnRule(database, { kind: "checkout", checkoutPath: worktree! }));
    auditor.refreshCodeRules();
    await auditEditIn(auditor, worktree!, 1);
    expect(skippedIn(worktree!)).toEqual([]);
    // A person writes the rule into the worktree's `.rerail/rules`: a file, with no change in the database.
    await writeOwnRule(worktree!);
    auditor.refreshCodeRules();

    // The session ends, as the runtime ends one: its router is interrupted, then closed.
    auditor.interrupt();
    await auditor.close();
    expect(skippedIn(worktree!)).toEqual([SKIPPED]);
  }, 60_000);
});
