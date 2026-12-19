import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { eq } from "drizzle-orm";
import { describe, expect, it, vi } from "vitest";
import * as engine from "../../../../src/engine/git.js";
import { physicalPath } from "../../../../src/engine/catalog/checkout-control.js";
import { recordCheckout } from "../../../../src/engine/catalog/repository-registry.js";
import {
  createdRulesDirectory,
  readCreatedRerailRule,
  type StoredRerailRule,
} from "../../../../src/engine/catalog/rerail-rules/created-rerail-rule.js";
import {
  addAttachment,
  loadCheckoutRuleSet,
  setRuleSetting,
  setUpRepository,
} from "../../../../src/engine/catalog/rule-configuration.js";
import {
  copyRerailRuleToLibrary,
  getLibraryRule,
  storeLibraryRule,
  upsertLibraryRule,
} from "../../../../src/engine/catalog/rule-library.js";
import {
  checkoutBranchName,
  cleanMigratedLibraryRules,
  clearRetireMergedCache,
  defaultBranchHasRuleIds,
  defaultBranchRuleIds,
  findDefaultBranch,
  findMovableLibraryRules,
  formatDefaultBranchName,
  migrateLibraryRulesToCheckout,
  retireMergedLibraryRules,
  ruleFilenameSlug,
} from "../../../../src/engine/catalog/migration/rule-migration.js";
import { WORKTREE_PACK_ID, worktreeRuleCatalog, recordedRuleCatalog } from "../../../../src/engine/catalog/worktree-pack.js";
import { watchRuleFiles } from "../../../../src/engine/catalog/watch/rule-file-reads.js";
import { StampTreeWatch } from "../../code-rule/worktree-walks/support/stamp-tree-watch.js";
import { recordedRepositoryRules, recordedRuleFiles } from "../../../../src/engine/catalog/repository-rules/recorded-rules.js";
import type { RerailDatabase } from "../../../../src/engine/storage/database.js";
import {
  checkouts,
  libraryRules,
  ruleAttachments,
  ruleCatalogIdentities,
  ruleSettings,
} from "../../../../src/engine/storage/schema.js";
import { symlinkOrSkip } from "../../../support/platform/links.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { runProgram } from "../../../support/processes/run-program.js";
import {
  codeRule,
  conversation,
  RUNNING,
  temporaryDatabase,
  temporaryDirectory,
  testBundle,
} from "../../../support/rule-configuration-builders.js";

/** Reading `.rerail` rules starts the runner child; allow generous time on loaded machines. */
const CHILD_TIMEOUT = 120_000;

function git(cwd: string, ...args: string[]): string {
  return runProgram("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd }).trim();
}

/** Initialize a git repo with an initial commit on `branch` (default `"main"`) and optional `origin` remote. */
async function initGitRepo(options: { branch?: string; remoteUrl?: string } = {}): Promise<string> {
  const dir = physicalPath(await temporaryDirectory());
  git(dir, "init", "--quiet", "-b", options.branch ?? "main");
  if (options.remoteUrl !== undefined) git(dir, "remote", "add", "origin", options.remoteUrl);
  await writeFile(join(dir, "README.md"), "# repo\n");
  git(dir, "add", ".");
  git(dir, "commit", "--quiet", "-m", "initial commit");
  return dir;
}

/** Create a bare remote repo and a cloned working tree with `refs/remotes/origin/HEAD` pointing at `branch`. */
async function initRepoWithOrigin(branch = "main"): Promise<{ readonly remote: string; readonly clone: string }> {
  const parent = physicalPath(await temporaryDirectory());
  const remote = join(parent, "origin.git");
  const seed = join(parent, "seed");
  const clone = join(parent, "clone");
  await mkdir(remote, { recursive: true });
  await mkdir(seed, { recursive: true });
  git(remote, "init", "--quiet", "--bare", "-b", branch);
  git(seed, "init", "--quiet", "-b", branch);
  await writeFile(join(seed, "README.md"), "# repo\n");
  git(seed, "add", ".");
  git(seed, "commit", "--quiet", "-m", "initial commit");
  git(seed, "remote", "add", "origin", remote);
  git(seed, "push", "--quiet", "-u", "origin", branch);
  git(parent, "clone", "--quiet", remote, clone);
  return { remote: physicalPath(remote), clone: physicalPath(clone) };
}

/** Build a valid `.rerail` rule for tests, with optional `.scope` lines and helper files. */
function makeRerailRule(options: {
  id: string;
  mode?: "steer" | "log";
  scopeLines?: readonly string[];
  includeHelper?: { readonly path: string; readonly text: string };
  inlineModeComment?: string;
}): StoredRerailRule {
  const lines = [
    `.policy ${JSON.stringify(options.id)} revision 1`,
    '.description "Use logging, not print."',
    ".language python",
    `.mode ${options.mode ?? "steer"}${options.inlineModeComment ? ` ${options.inlineModeComment}` : ""}`,
    ...(options.scopeLines ?? []),
    ...(options.includeHelper === undefined ? [] : [`#include ${JSON.stringify(options.includeHelper.path)}`]),
    '.violation P(at: node) code "P1" "no print"',
    options.includeHelper === undefined
      ? 'P(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").'
      : 'P(c) :- named_call(c, "print").',
    "",
  ];
  return {
    id: options.id,
    source: lines.join("\n"),
    files: options.includeHelper === undefined ? {} : { [options.includeHelper.path]: options.includeHelper.text },
  };
}

const HELPER_TEXT = '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name).\n';

/** Store a `.rerail` rule in `library_rules` via the real engine reader. */
function storeRerailInLibrary(db: RerailDatabase, stored: StoredRerailRule): void {
  const read = readCreatedRerailRule(createdRulesDirectory(db.$client.name), stored);
  if (!read.ok) throw new Error(`test .rerail rule failed to read: ${read.reason}`);
  storeLibraryRule(db, testBundle(), { kind: "rerail", rule: read.rule });
}

describe("ruleFilenameSlug", () => {
  it("strips local: prefix, lowercases, collapses invalid characters, trims dashes, and avoids Windows device names", () => {
    expect(ruleFilenameSlug("local:no-print")).toBe("no-print");
    expect(ruleFilenameSlug("LOCAL:My_Rule/v2")).toBe("my-rule-v2");
    expect(ruleFilenameSlug("  --Weird!!Name--  ")).toBe("weird-name");
    expect(ruleFilenameSlug("local:---")).toBe("rule");
    expect(ruleFilenameSlug("")).toBe("rule");
    expect(ruleFilenameSlug("local:CON")).toBe("con-rule");
    expect(ruleFilenameSlug("nul")).toBe("nul-rule");
    expect(ruleFilenameSlug("com1")).toBe("com1-rule");
  });
});

describe("findMovableLibraryRules", () => {
  it("returns empty when no library_rule attachments exist", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/empty.git" });
    const ctx = recordCheckout(db, repoDir, "person");
    setUpRepository(db, ctx.repositoryKey, { packs: [{ packId: "lint", folder: "" }] });
    upsertLibraryRule(db, installed, codeRule("unattached-rule"), "code");

    expect(await findMovableLibraryRules(db, installed)).toEqual([]);
  });

  it("groups per repository in deterministic order, sorts existing checkouts main-first then lastSeenAt desc, and detects git branches", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();

    const repoA = await initGitRepo({ remoteUrl: "https://github.com/acme/alpha.git", branch: "main" });
    const worktreeParent = physicalPath(await temporaryDirectory());
    const worktree1 = join(worktreeParent, "wt-older");
    const worktree2 = join(worktreeParent, "wt-newer");
    const worktreeGone = join(worktreeParent, "wt-gone");
    git(repoA, "worktree", "add", "--quiet", "-b", "feat/one", worktree1);
    git(repoA, "worktree", "add", "--quiet", "--detach", worktree2);
    git(repoA, "worktree", "add", "--quiet", "-b", "feat/gone", worktreeGone);
    const detachedShortSha = git(worktree2, "rev-parse", "--short", "HEAD");

    const ctxMain = recordCheckout(db, repoA, "person", 1000);
    recordCheckout(db, worktree1, "person", 2000);
    recordCheckout(db, worktree2, "person", 3000);
    recordCheckout(db, worktreeGone, "person", 4000);
    await removeFolder(worktreeGone);

    const plainFolder = physicalPath(await temporaryDirectory());
    const ctxPlain = recordCheckout(db, plainFolder, "person", 1500);

    upsertLibraryRule(db, installed, { ...codeRule("local:rule-a", { mode: "steer" }), title: "Rule A" }, "code");
    upsertLibraryRule(db, installed, { ...conversation("local:conv-b"), title: "Conv B" }, "conversation");
    addAttachment(db, { repositoryKey: ctxMain.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:rule-a" });
    addAttachment(db, { repositoryKey: ctxPlain.repositoryKey, folder: "sub", sourceKind: "library_rule", sourceId: "local:conv-b" });

    const plans = await findMovableLibraryRules(db, installed);
    expect(plans.map(p => p.repositoryKey)).toEqual([ctxMain.repositoryKey, ctxPlain.repositoryKey].sort());

    const planA = plans.find(p => p.repositoryKey === ctxMain.repositoryKey)!;
    expect(planA.displayName).toBe("alpha");
    expect(planA.checkouts).toEqual([
      { checkoutPath: physicalPath(repoA), main: true, branch: "main", lastSeenAt: 1000, accepted: true, dirty: false, inProgressGitOp: null },
      { checkoutPath: physicalPath(worktree2), main: false, branch: `detached at ${detachedShortSha}`, lastSeenAt: 3000, accepted: true, dirty: false, inProgressGitOp: null },
      { checkoutPath: physicalPath(worktree1), main: false, branch: "feat/one", lastSeenAt: 2000, accepted: true, dirty: false, inProgressGitOp: null },
    ]);
    expect(planA.recommendedCheckout).toEqual(planA.checkouts[0]);

    const planPlain = plans.find(p => p.repositoryKey === ctxPlain.repositoryKey)!;
    expect(planPlain.checkouts).toEqual([
      { checkoutPath: physicalPath(plainFolder), main: true, branch: null, lastSeenAt: 1500, accepted: true, dirty: false, inProgressGitOp: null },
    ]);
    expect(planPlain.movable[0]?.alreadyOnDefaultBranch).toBeUndefined();

    // Filter by repositoryKey returns only that repository.
    const filtered = await findMovableLibraryRules(db, installed, { repositoryKey: ctxMain.repositoryKey });
    expect(filtered).toHaveLength(1);
    expect(filtered[0]!.repositoryKey).toBe(ctxMain.repositoryKey);
  });

  it("does not recommend an unplaced worktree as the main checkout for migration", async ({ onTestFinished }) => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const main = await initGitRepo();
    const linked = join(physicalPath(await temporaryDirectory()), "linked");
    git(main, "worktree", "add", "--quiet", "--detach", linked);
    const { repositoryKey } = recordCheckout(db, main, "person", 1);
    recordCheckout(db, linked, "person", 2);
    upsertLibraryRule(db, installed, conversation("local:conv"), "conversation");
    addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:conv" });
    const { runGitAsync } = engine;
    const ask = vi.spyOn(engine, "runGitAsync").mockImplementation(async (cwd, args, options) => cwd === linked && args.includes("--show-toplevel")
      ? { status: 127, stdout: "", stderr: "loader failed" } : runGitAsync(cwd, args, options));
    onTestFinished(() => ask.mockRestore());
    const [plan] = await findMovableLibraryRules(db, installed);
    expect(plan?.recommendedCheckout?.checkoutPath).toBe(main);
  });

  it("detects dirty working trees and in-progress merge, rebase, and cherry-pick operations on checkouts", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();

    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/git-state.git", branch: "main" });
    await writeFile(join(repoDir, "shared.txt"), "base\n");
    git(repoDir, "add", "shared.txt");
    git(repoDir, "commit", "--quiet", "-m", "base file");

    // Create a conflicting branch `side` modifying `shared.txt`.
    git(repoDir, "checkout", "--quiet", "-b", "side");
    await writeFile(join(repoDir, "shared.txt"), "from side\n");
    git(repoDir, "commit", "--quiet", "-am", "side edit");
    const sideSha = git(repoDir, "rev-parse", "HEAD");

    // Diverge `main` on the same line.
    git(repoDir, "checkout", "--quiet", "main");
    await writeFile(join(repoDir, "shared.txt"), "from main\n");
    git(repoDir, "commit", "--quiet", "-am", "main edit");

    const wtParent = physicalPath(await temporaryDirectory());
    const dirtyWt = join(wtParent, "wt-dirty");
    const mergeWt = join(wtParent, "wt-merge");
    const rebaseWt = join(wtParent, "wt-rebase");
    const cherryWt = join(wtParent, "wt-cherry");
    git(repoDir, "worktree", "add", "--quiet", "-b", "wt/dirty", dirtyWt, "main");
    git(repoDir, "worktree", "add", "--quiet", "-b", "wt/merge", mergeWt, "main");
    git(repoDir, "worktree", "add", "--quiet", "-b", "wt/rebase", rebaseWt, "side");
    git(repoDir, "worktree", "add", "--quiet", "-b", "wt/cherry", cherryWt, "main");

    // Make dirtyWt dirty (untracked file).
    await writeFile(join(dirtyWt, "untracked.txt"), "draft\n");

    // Start conflicted merge in mergeWt.
    try { git(mergeWt, "merge", "side"); } catch { /* expected conflict */ }
    // Start conflicted rebase in rebaseWt.
    try { git(rebaseWt, "rebase", "main"); } catch { /* expected conflict */ }
    // Start conflicted cherry-pick in cherryWt.
    try { git(cherryWt, "cherry-pick", sideSha); } catch { /* expected conflict */ }

    const ctx = recordCheckout(db, repoDir, "person", 1000);
    recordCheckout(db, dirtyWt, "person", 2000);
    recordCheckout(db, mergeWt, "person", 3000);
    recordCheckout(db, rebaseWt, "person", 4000);
    recordCheckout(db, cherryWt, "person", 5000);

    upsertLibraryRule(db, installed, codeRule("local:state-rule", { mode: "steer" }), "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:state-rule" });

    const [plan] = await findMovableLibraryRules(db, installed, { repositoryKey: ctx.repositoryKey });
    const byPath = new Map(plan!.checkouts.map(c => [c.checkoutPath, c]));

    expect(byPath.get(physicalPath(repoDir))).toMatchObject({ dirty: false, inProgressGitOp: null });
    expect(byPath.get(physicalPath(dirtyWt))).toMatchObject({ dirty: true, inProgressGitOp: null });
    expect(byPath.get(physicalPath(mergeWt))).toMatchObject({ dirty: true, inProgressGitOp: "merge" });
    expect(byPath.get(physicalPath(rebaseWt))).toMatchObject({ dirty: true, inProgressGitOp: "rebase" });
    expect(byPath.get(physicalPath(cherryWt))).toMatchObject({ dirty: true, inProgressGitOp: "cherry-pick" });
  });

  it("classifies copied-from-rerail, quarantined, and turned-off rules in skipped, and computes effectiveMode, effectiveOn, and repo presence", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/classified.git", branch: "main" });
    const ctx = recordCheckout(db, repoDir, "person");
    setUpRepository(db, ctx.repositoryKey, { packs: [{ packId: "lint", folder: "" }] });

    // Movable JSON code rule with repository-level mode override (still turned on).
    upsertLibraryRule(db, installed, { ...codeRule("local:custom", { mode: "steer" }), title: "Custom Code" }, "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "web", sourceKind: "library_rule", sourceId: "local:custom" });
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: ctx.repositoryKey },
      folder: "web",
      targetKind: "rule",
      targetId: "local:custom",
      on: true,
      mode: "log",
    });

    // Turned-off JSON code rule -> must be skipped in discovery AND never written during migration.
    upsertLibraryRule(db, installed, { ...codeRule("local:disabled", { mode: "steer" }), title: "Disabled Code" }, "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "web", sourceKind: "library_rule", sourceId: "local:disabled" });
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: ctx.repositoryKey },
      folder: "web",
      targetKind: "rule",
      targetId: "local:disabled",
      on: false,
      mode: "log",
    });

    // Copied from By Rerail rule.
    copyRerailRuleToLibrary(db, installed, ctx.repositoryKey, "no-console", codeRule("ignored", { mode: "steer" }));

    // Quarantined library rule (invalid document).
    db.insert(libraryRules).values({
      ruleId: "local:broken",
      kind: "code",
      document: { kind: "code", rule: { id: "local:broken" } } as never,
      revision: 1,
      payloadHash: "sha256:bad",
      createdAt: 1,
      updatedAt: 1,
    }).run();
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:broken" });

    const [plan] = await findMovableLibraryRules(db, installed, { repositoryKey: ctx.repositoryKey });
    expect(plan!.movable).toEqual([
      {
        ruleId: "local:custom",
        kind: "code",
        format: "json",
        title: "Custom Code",
        folders: ["web"],
        effectiveMode: "log",
        effectiveOn: true,
        alreadyInRecommendedCheckout: false,
        alreadyOnDefaultBranch: false,
      },
    ]);
    expect(plan!.skipped).toEqual([
      {
        ruleId: "local:broken",
        reason: "quarantined",
        detail: expect.any(String) as string,
      },
      {
        ruleId: "local:disabled",
        reason: "turned-off",
        detail: expect.stringMatching(/turned off.*turn it on first/iu) as string,
      },
      {
        ruleId: "no-console-copy",
        reason: "copied-from-rerail",
        copiedFromRuleId: "no-console",
        detail: expect.stringMatching(/teammates.*both the original.*copy/iu) as string,
      },
    ]);

    // Migrating writes `local:custom` and skips `local:disabled` without writing its file to `.rerail/rules/`.
    const writeResult = await migrateLibraryRulesToCheckout(db, installed, { repositoryKey: ctx.repositoryKey, checkoutPath: repoDir });
    expect(writeResult.written.map(w => w.ruleId)).toEqual(["local:custom"]);
    expect(writeResult.skipped).toContainEqual({
      ruleId: "local:disabled",
      reason: "turned-off",
      detail: expect.stringMatching(/turned off.*turn it on first/iu) as string,
    });
    expect(existsSync(join(repoDir, ".rerail", "rules", "disabled.json"))).toBe(false);

    // After writing into checkout (uncommitted), alreadyInRecommendedCheckout flips to true while alreadyOnDefaultBranch stays false.
    const [afterWrite] = await findMovableLibraryRules(db, installed, { repositoryKey: ctx.repositoryKey });
    expect(afterWrite!.movable[0]).toMatchObject({
      ruleId: "local:custom",
      alreadyInRecommendedCheckout: true,
      alreadyOnDefaultBranch: false,
    });

    // After committing on main, alreadyOnDefaultBranch becomes true.
    git(repoDir, "add", ".rerail/rules");
    git(repoDir, "commit", "--quiet", "-m", "add migrated rules");
    const [afterCommit] = await findMovableLibraryRules(db, installed, { repositoryKey: ctx.repositoryKey });
    expect(afterCommit!.movable[0]).toMatchObject({
      ruleId: "local:custom",
      alreadyInRecommendedCheckout: true,
      alreadyOnDefaultBranch: true,
    });
  });
});

describe("migrateLibraryRulesToCheckout", () => {
  it("verifies a newly written rule before macOS watch notices arrive", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo();
    const { repositoryKey } = recordCheckout(db, repoDir, "person");
    const rule = codeRule("local:read-your-write", { mode: "log" });
    upsertLibraryRule(db, installed, rule, "code");
    addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: rule.id });
    const watch = new StampTreeWatch();
    const release = watchRuleFiles(watch, "darwin");
    try {
      worktreeRuleCatalog(installed, repoDir);
      await watch.unnoticed(repoDir, async () => {
        const result = await migrateLibraryRulesToCheckout(db, installed, { repositoryKey, checkoutPath: repoDir });
        expect(result.failed).toEqual([]);
        expect(result.written.map(entry => entry.ruleId)).toEqual([rule.id]);
        expect(JSON.parse(readFileSync(join(repoDir, ".rerail", "rules", "read-your-write.json"), "utf8"))).toMatchObject({ id: rule.id, mode: "log" });
      });
    } finally {
      release();
    }
  });

  it("validates checkoutPath ownership and accepts unrecorded clones and linked worktrees of the same repository", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const remoteUrl = "https://github.com/acme/same-repo.git";
    const clone1 = await initGitRepo({ remoteUrl });
    const unrecordedClone2 = await initGitRepo({ remoteUrl });
    const worktreeParent = physicalPath(await temporaryDirectory());
    const unrecordedWorktree = join(worktreeParent, "wt-unrecorded");
    git(clone1, "worktree", "add", "--quiet", "-b", "feat/wt", unrecordedWorktree);
    const otherRepo = await initGitRepo({ remoteUrl: "https://github.com/acme/other.git" });

    const ctx1 = recordCheckout(db, clone1, "person");
    recordCheckout(db, otherRepo, "person");
    upsertLibraryRule(db, installed, codeRule("local:r1", { mode: "steer" }), "code");
    addAttachment(db, { repositoryKey: ctx1.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:r1" });

    // Non-existent path.
    await expect(migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx1.repositoryKey,
      checkoutPath: join(clone1, "does-not-exist"),
    })).rejects.toThrow(/does not exist/iu);

    // File instead of directory.
    await expect(migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx1.repositoryKey,
      checkoutPath: join(clone1, "README.md"),
    })).rejects.toThrow(/not a directory/iu);

    // Unknown repository key.
    await expect(migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: "remote:github.com/acme/unknown",
      checkoutPath: clone1,
    })).rejects.toThrow(/Unknown repository/iu);

    // Checkout belonging to a different repo.
    await expect(migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx1.repositoryKey,
      checkoutPath: otherRepo,
    })).rejects.toThrow(/belongs to repository/iu);

    // Unrecorded clone sharing the same remote succeeds.
    const fromClone2 = await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx1.repositoryKey,
      checkoutPath: unrecordedClone2,
    });
    expect(fromClone2.branch).toBe("main");
    expect(fromClone2.written).toHaveLength(1);
    expect(fromClone2.written[0]!.ruleId).toBe("local:r1");
    expect(existsSync(join(unrecordedClone2, ".rerail", "rules", "r1.json"))).toBe(true);

    // Unrecorded linked worktree of clone1 also succeeds and reports its feature branch.
    const fromWorktree = await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx1.repositoryKey,
      checkoutPath: unrecordedWorktree,
    });
    expect(fromWorktree.branch).toBe("feat/wt");
    expect(fromWorktree.written).toHaveLength(1);
    expect(existsSync(join(unrecordedWorktree, ".rerail", "rules", "r1.json"))).toBe(true);
  });

  it("refuses symbolic links for .rerail and .rerail/rules", async context => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/symlink.git" });
    const outside = physicalPath(await temporaryDirectory());
    const ctx = recordCheckout(db, repoDir, "person");

    upsertLibraryRule(db, installed, codeRule("local:r1", { mode: "steer" }), "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:r1" });

    symlinkOrSkip(context, outside, join(repoDir, ".rerail"));
    await expect(migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    })).rejects.toThrow(/symbolic link/iu);
  });

  it("migrates JSON code rules (mode baking + subfolder scope.include) and conversation rules (with subfolder warning), without modifying DB or git index", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/json-rules.git" });
    const ctx = recordCheckout(db, repoDir, "person");

    // Code rule without scope, attached at subfolders `web` and `api`, mode overridden to `log`.
    upsertLibraryRule(db, installed, codeRule("local:no-print-unscoped", { mode: "steer" }), "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "web", sourceKind: "library_rule", sourceId: "local:no-print-unscoped" });
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "api", sourceKind: "library_rule", sourceId: "local:no-print-unscoped" });
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: ctx.repositoryKey },
      folder: "",
      targetKind: "rule",
      targetId: "local:no-print-unscoped",
      on: null,
      mode: "log",
    });

    // Code rule WITH existing scope.include and scope.exclude, attached at subfolder `web`.
    upsertLibraryRule(db, installed, {
      ...codeRule("local:no-print-scoped", { mode: "steer" }),
      scope: { include: ["**/*.py", "web/special.py"], exclude: ["**/vendor/**"] },
    }, "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "web", sourceKind: "library_rule", sourceId: "local:no-print-scoped" });

    // Conversation rule attached at subfolder `web`.
    upsertLibraryRule(db, installed, conversation("local:chat-note"), "conversation");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "web", sourceKind: "library_rule", sourceId: "local:chat-note" });
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: ctx.repositoryKey },
      folder: "web",
      targetKind: "rule",
      targetId: "local:chat-note",
      on: null,
      mode: "log",
    });

    const result = await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });

    expect(result.failed).toEqual([]);
    expect(result.skipped).toEqual([]);
    expect(result.alreadyInRepo).toEqual([]);
    expect(result.written.map(w => [w.ruleId, w.relativePath, w.mode])).toEqual([
      ["local:chat-note", ".rerail/rules/chat-note.json", "log"],
      ["local:no-print-scoped", ".rerail/rules/no-print-scoped.json", "steer"],
      ["local:no-print-unscoped", ".rerail/rules/no-print-unscoped.json", "log"],
    ]);

    // Check pretty-printed JSON + trailing newline + subfolder scope.include.
    const unscopedRaw = readFileSync(join(repoDir, ".rerail/rules/no-print-unscoped.json"), "utf8");
    expect(unscopedRaw.endsWith("\n")).toBe(true);
    expect(JSON.parse(unscopedRaw)).toMatchObject({
      id: "local:no-print-unscoped",
      mode: "log",
      scope: { include: ["api/**", "web/**"], exclude: [] },
    });

    const scopedRaw = readFileSync(join(repoDir, ".rerail/rules/no-print-scoped.json"), "utf8");
    expect(JSON.parse(scopedRaw)).toMatchObject({
      id: "local:no-print-scoped",
      mode: "steer",
      scope: { include: ["web/**/*.py", "web/special.py"], exclude: ["**/vendor/**"] },
    });

    // Conversation rule baked mode and emitted subfolder warning.
    const chatWritten = result.written.find(w => w.ruleId === "local:chat-note")!;
    expect(chatWritten.warnings).toHaveLength(1);
    expect(chatWritten.warnings[0]).toMatch(/web/u);
    expect(JSON.parse(readFileSync(chatWritten.path, "utf8"))).toMatchObject({
      id: "local:chat-note",
      mode: "log",
    });

    // DB rows untouched, git has only untracked files (nothing staged/committed).
    expect(getLibraryRule(db, "local:no-print-unscoped")).toBeDefined();
    expect(db.select().from(ruleAttachments).where(eq(ruleAttachments.repositoryKey, ctx.repositoryKey)).all()).toHaveLength(4);
    const status = git(repoDir, "status", "--porcelain");
    expect(status).toContain("?? .rerail/");
    expect(status).not.toMatch(/^[AM]/mu);

    // Running again is idempotent: all rules go to alreadyInRepo.
    const second = await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    expect(second.written).toEqual([]);
    expect(second.alreadyInRepo).toEqual([
      { ruleId: "local:chat-note", relativePath: ".rerail/rules/chat-note.json" },
      { ruleId: "local:no-print-scoped", relativePath: ".rerail/rules/no-print-scoped.json" },
      { ruleId: "local:no-print-unscoped", relativePath: ".rerail/rules/no-print-unscoped.json" },
    ]);
  });

  it("never writes a second file under an id the checkout's .rerail/rules holds: identical, different, or broken", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/same-id.git" });
    const ctx = recordCheckout(db, repoDir, "person");
    const rules = join(repoDir, ".rerail", "rules");
    mkdirSync(rules, { recursive: true });
    for (const id of ["local:same", "local:differs", "local:broken"]) {
      upsertLibraryRule(db, installed, codeRule(id, { mode: "steer" }), "code");
      addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: id });
    }
    // Identical: what a move wrote before (a run cut short after its write, or one run twice).
    await migrateLibraryRulesToCheckout(db, installed, { repositoryKey: ctx.repositoryKey, checkoutPath: repoDir, ruleIds: ["local:same"] });
    writeFileSync(join(rules, "team-differs.json"), `${JSON.stringify(codeRule("local:differs", { mode: "steer", message: "The team's" }), null, 2)}\n`);
    // Names the id, does not load (a clause with no form).
    writeFileSync(join(rules, "broken.json"), JSON.stringify({ ...codeRule("local:broken"), clauses: [{ id: "x" }] }));

    // A dry run writes nothing and plans exactly what a run writes.
    const planned = await migrateLibraryRulesToCheckout(db, installed, { repositoryKey: ctx.repositoryKey, checkoutPath: repoDir, dryRun: true });
    const result = await migrateLibraryRulesToCheckout(db, installed, { repositoryKey: ctx.repositoryKey, checkoutPath: repoDir });
    expect(planned.alreadyInRepo).toEqual(result.alreadyInRepo);
    expect(planned.failed).toEqual(result.failed);

    expect(result.written).toEqual([]);
    expect(result.alreadyInRepo).toEqual([
      { ruleId: "local:differs", relativePath: ".rerail/rules/team-differs.json", differs: true },
      { ruleId: "local:same", relativePath: ".rerail/rules/same.json" },
    ]);
    expect(result.failed).toEqual([{ ruleId: "local:broken", reason: expect.stringMatching(/^\.rerail\/rules\/broken\.json names this rule and does not load/u) }]);
    expect(readdirSync(rules).sort()).toEqual(["broken.json", "same.json", "team-differs.json"]);
  });

  it("handles filename collisions with -2/-3 suffixes and respects options.ruleIds filtering", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/collisions.git" });
    const ctx = recordCheckout(db, repoDir, "person");

    // Pre-existing file occupying `my-rule.json` (another rule or unrelated file).
    mkdirSync(join(repoDir, ".rerail", "rules"), { recursive: true });
    writeFileSync(join(repoDir, ".rerail", "rules", "my-rule.json"), JSON.stringify(codeRule("other-rule", { mode: "steer" })));

    upsertLibraryRule(db, installed, codeRule("local:my-rule", { mode: "steer" }), "code");
    upsertLibraryRule(db, installed, codeRule("local:my_rule", { mode: "steer" }), "code");
    upsertLibraryRule(db, installed, codeRule("local:unattached", { mode: "steer" }), "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:my-rule" });
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:my_rule" });

    const result = await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
      ruleIds: ["local:my-rule", "local:my_rule", "local:unattached", "local:missing"],
    });

    expect(result.written.map(w => [w.ruleId, w.relativePath])).toEqual([
      ["local:my-rule", ".rerail/rules/my-rule-2.json"],
      ["local:my_rule", ".rerail/rules/my-rule-3.json"],
    ]);
    expect(result.failed).toEqual([
      { ruleId: "local:unattached", reason: expect.stringMatching(/not attached/iu) as string },
      { ruleId: "local:missing", reason: expect.stringMatching(/does not exist/iu) as string },
    ]);
  });

  it("refuses to write when git ignores the target rule file", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/ignored.git" });
    await writeFile(join(repoDir, ".gitignore"), ".rerail/\n");
    const ctx = recordCheckout(db, repoDir, "person");

    upsertLibraryRule(db, installed, codeRule("local:ignored-rule", { mode: "steer" }), "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:ignored-rule" });

    const result = await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });

    expect(result.written).toEqual([]);
    expect(result.failed).toEqual([
      { ruleId: "local:ignored-rule", reason: expect.stringMatching(/Git ignores/iu) as string },
    ]);
    expect(existsSync(join(repoDir, ".rerail", "rules", "ignored-rule.json"))).toBe(false);
  });

  it("rolls back written files and newly created empty .rerail/rules/ and .rerail/ directories on load failure", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/shadow.git" });
    const ctx = recordCheckout(db, repoDir, "person");

    // Store a library rule shadowing the installed pack's `no-console` rule.
    upsertLibraryRule(db, installed, codeRule("no-console", { mode: "steer" }), "code", { shadowBundled: true });
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "no-console" });

    const result = await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });

    expect(result.written).toEqual([]);
    expect(result.failed).toEqual([
      { ruleId: "no-console", reason: expect.stringMatching(/already in the installed pack/iu) as string },
    ]);
    // Rolled back cleanly: file AND newly created empty `.rerail/rules` and `.rerail` directories were removed.
    expect(existsSync(join(repoDir, ".rerail", "rules", "no-console.json"))).toBe(false);
    expect(existsSync(join(repoDir, ".rerail", "rules"))).toBe(false);
    expect(existsSync(join(repoDir, ".rerail"))).toBe(false);

    // When `.rerail/` already exists (e.g. holding `packs.json`), rollback removes `.rerail/rules/` but keeps `.rerail/`.
    mkdirSync(join(repoDir, ".rerail"), { recursive: true });
    writeFileSync(join(repoDir, ".rerail", "packs.json"), "{}\n");
    const withExistingDotRerail = await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    expect(withExistingDotRerail.failed).toHaveLength(1);
    expect(existsSync(join(repoDir, ".rerail", "rules"))).toBe(false);
    expect(existsSync(join(repoDir, ".rerail", "packs.json"))).toBe(true);
  });

  it("migrates .rerail rules with mode baking, subfolder .scope dirs / .scope report dirs, and helper files (reuse identical, refuse conflict)", { timeout: CHILD_TIMEOUT }, async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/rerail-rules.git" });
    const ctx = recordCheckout(db, repoDir, "person");

    // 1. `.rerail` rule without `.scope include`, attached at `web`, with helper file and mode override `steer` -> `log`.
    storeRerailInLibrary(db, makeRerailRule({
      id: "local:rr-dirs",
      mode: "steer",
      inlineModeComment: "// keep comment",
      includeHelper: { path: "lib/calls.rerail", text: HELPER_TEXT },
    }));
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "web", sourceKind: "library_rule", sourceId: "local:rr-dirs" });
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: ctx.repositoryKey },
      folder: "web",
      targetKind: "rule",
      targetId: "local:rr-dirs",
      on: null,
      mode: "log",
    });

    // 2. `.rerail` rule WITH existing `.scope include "**/*.py"`, attached at `api`, sharing identical `lib/calls.rerail`.
    storeRerailInLibrary(db, makeRerailRule({
      id: "local:rr-report-dirs",
      mode: "steer",
      scopeLines: ['.scope include "**/*.py"'],
      includeHelper: { path: "lib/calls.rerail", text: HELPER_TEXT },
    }));
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "api", sourceKind: "library_rule", sourceId: "local:rr-report-dirs" });

    // 3. `.rerail` rule with CONFLICTING `lib/calls.rerail` content -> must fail without clobbering!
    storeRerailInLibrary(db, makeRerailRule({
      id: "local:rr-conflict",
      mode: "steer",
      includeHelper: { path: "lib/calls.rerail", text: `${HELPER_TEXT}// different\n` },
    }));
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:rr-conflict" });

    // 4. `.rerail` rule with `block` mode setting -> warns and keeps `.mode steer`.
    storeRerailInLibrary(db, makeRerailRule({
      id: "local:rr-block-setting",
      mode: "steer",
    }));
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:rr-block-setting" });
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: ctx.repositoryKey },
      folder: "",
      targetKind: "rule",
      targetId: "local:rr-block-setting",
      on: null,
      mode: "block",
    });

    // Migrate 1, 2, 4 first, then 3 so `lib/calls.rerail` is already in place.
    const result = await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
      ruleIds: ["local:rr-dirs", "local:rr-report-dirs", "local:rr-conflict", "local:rr-block-setting"],
    });

    expect(result.written.map(w => w.ruleId)).toEqual(["local:rr-dirs", "local:rr-report-dirs", "local:rr-block-setting"]);
    expect(result.failed).toEqual([
      { ruleId: "local:rr-conflict", reason: expect.stringMatching(/different contents/iu) as string },
    ]);

    // Verify helper file was NOT clobbered.
    expect(readFileSync(join(repoDir, ".rerail", "rules", "lib", "calls.rerail"), "utf8")).toBe(HELPER_TEXT);

    // Verify `.mode` baking preserved comment and inserted `.scope dirs "web"`.
    const dirsText = readFileSync(join(repoDir, ".rerail", "rules", "rr-dirs.rerail"), "utf8");
    expect(dirsText).toContain(".mode log // keep comment");
    expect(dirsText).toContain('.scope dirs "web"');

    // Verify `.scope report dirs "api"` was inserted alongside `.scope include "**/*.py"`.
    const reportDirsText = readFileSync(join(repoDir, ".rerail", "rules", "rr-report-dirs.rerail"), "utf8");
    expect(reportDirsText).toContain('.scope include "**/*.py"');
    expect(reportDirsText).toContain('.scope report dirs "api"');

    // Verify `block` warning kept `.mode steer`.
    const blockWritten = result.written.find(w => w.ruleId === "local:rr-block-setting")!;
    expect(blockWritten.mode).toBe("steer");
    expect(blockWritten.warnings).toHaveLength(1);
    expect(blockWritten.warnings[0]).toMatch(/block/iu);

    // Verify all three written `.rerail` rules actually load cleanly in `worktreeRuleCatalog`!
    const loaded = worktreeRuleCatalog(installed, repoDir);
    expect(loaded.packOf.get("local:rr-dirs")).toBe(WORKTREE_PACK_ID);
    expect(loaded.packOf.get("local:rr-report-dirs")).toBe(WORKTREE_PACK_ID);
    expect(loaded.packOf.get("local:rr-block-setting")).toBe(WORKTREE_PACK_ID);
    const rrDirsDoc = loaded.documents.get("local:rr-dirs");
    expect(rrDirsDoc?.kind === "rerail" && rrDirsDoc.rule.mode).toBe("log");
    expect(rrDirsDoc?.kind === "rerail" && rrDirsDoc.rule.scope.include).toEqual(["web/**"]);

    // 5. `.rerail` rule that already has `.scope report dirs` emits a warning instead of duplicating it.
    storeRerailInLibrary(db, makeRerailRule({
      id: "local:rr-existing-report-dirs",
      mode: "steer",
      scopeLines: ['.scope report dirs "existing"'],
    }));
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "web", sourceKind: "library_rule", sourceId: "local:rr-existing-report-dirs" });
    const existingReportResult = await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
      ruleIds: ["local:rr-existing-report-dirs"],
    });
    expect(existingReportResult.written).toHaveLength(1);
    expect(existingReportResult.written[0]!.warnings[0]).toMatch(/already defines \.scope report dirs/iu);
    expect(readFileSync(existingReportResult.written[0]!.path, "utf8")).not.toContain('.scope report dirs "web"');

    // 6. `.rerail` rule whose helper path is git-ignored fails without writing rule or helper.
    const ignoredHelperRepo = await initGitRepo({ remoteUrl: "https://github.com/acme/ignored-helper.git" });
    await writeFile(join(ignoredHelperRepo, ".gitignore"), ".rerail/rules/lib/\n");
    const ignoredCtx = recordCheckout(db, ignoredHelperRepo, "person");
    addAttachment(db, { repositoryKey: ignoredCtx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:rr-dirs" });
    const ignoredHelperResult = await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ignoredCtx.repositoryKey,
      checkoutPath: ignoredHelperRepo,
    });
    expect(ignoredHelperResult.written).toEqual([]);
    expect(ignoredHelperResult.failed).toEqual([
      { ruleId: "local:rr-dirs", reason: expect.stringMatching(/Git ignores "\.rerail\/rules\/lib\/calls\.rerail"/u) as string },
    ]);
    expect(existsSync(join(ignoredHelperRepo, ".rerail", "rules", "rr-dirs.rerail"))).toBe(false);
    expect(existsSync(join(ignoredHelperRepo, ".rerail", "rules", "lib", "calls.rerail"))).toBe(false);
  });
});

describe("findDefaultBranch, formatDefaultBranchName, defaultBranchRuleIds, and defaultBranchHasRuleIds", () => {
  it("formats full git refs into friendly branch labels", () => {
    expect(formatDefaultBranchName("refs/remotes/origin/main")).toBe("origin/main");
    expect(formatDefaultBranchName("refs/remotes/origin/develop")).toBe("origin/develop");
    expect(formatDefaultBranchName("refs/heads/main")).toBe("main");
    expect(formatDefaultBranchName("refs/heads/master")).toBe("master");
    expect(formatDefaultBranchName("main")).toBe("main");
  });

  it("prefers refs/remotes/origin/main over local refs/heads/main even without origin/HEAD", async () => {
    const { clone } = await initRepoWithOrigin("main");
    // Delete origin/HEAD so fallback order between refs/remotes/origin/main and refs/heads/main is exercised.
    git(clone, "symbolic-ref", "--delete", "refs/remotes/origin/HEAD");
    expect(await findDefaultBranch(clone)).toBe("refs/remotes/origin/main");

    // Commit a rule to local `main` without pushing to `origin`.
    mkdirSync(join(clone, ".rerail", "rules"), { recursive: true });
    writeFileSync(join(clone, ".rerail", "rules", "unpushed.json"), JSON.stringify(codeRule("local:unpushed", { mode: "steer" })));
    git(clone, "add", ".rerail");
    git(clone, "commit", "--quiet", "-m", "unpushed rule on local main");

    // Must read origin/main (not unpushed local main).
    const beforePush = await defaultBranchRuleIds(clone);
    expect(beforePush?.branch).toBe("refs/remotes/origin/main");
    expect([...beforePush!.ruleIds]).toEqual([]);

    git(clone, "push", "--quiet", "origin", "main");
    const afterPush = await defaultBranchRuleIds(clone);
    expect([...afterPush!.ruleIds]).toEqual(["local:unpushed"]);
  });
  it("resolves refs/remotes/origin/HEAD first, then falls back to main/master, and reads rule IDs purely from git", async () => {
    const { clone } = await initRepoWithOrigin("develop");
    expect(await findDefaultBranch(clone)).toBe("refs/remotes/origin/develop");

    // Commit a JSON rule, a `.rerail` rule, a helper under lib/, and a malformed JSON on develop and push to origin.
    mkdirSync(join(clone, ".rerail", "rules", "lib"), { recursive: true });
    writeFileSync(join(clone, ".rerail", "rules", "one.json"), JSON.stringify(codeRule("local:one", { mode: "steer" })));
    writeFileSync(join(clone, ".rerail", "rules", "two.rerail"), makeRerailRule({ id: "local:two" }).source);
    writeFileSync(join(clone, ".rerail", "rules", "lib", "helper.rerail"), '.policy "should-not-count" revision 1\n');
    writeFileSync(join(clone, ".rerail", "rules", "broken.json"), "{ invalid");
    git(clone, "add", ".rerail");
    git(clone, "commit", "--quiet", "-m", "add rules");
    git(clone, "push", "--quiet", "origin", "develop");

    // Switch checkout to a branch WITHOUT those files: defaultBranchRuleIds must still read from origin/develop without mutating checkout!
    git(clone, "checkout", "--quiet", "-b", "other", "HEAD~1");
    expect(existsSync(join(clone, ".rerail", "rules", "one.json"))).toBe(false);

    const read = await defaultBranchRuleIds(clone);
    expect(read?.branch).toBe("refs/remotes/origin/develop");
    expect([...read!.ruleIds].sort()).toEqual(["local:one", "local:two"]);

    const check = await defaultBranchHasRuleIds(clone, ["local:one", "local:missing"]);
    expect(check?.branch).toBe("refs/remotes/origin/develop");
    expect([...check!.present]).toEqual(["local:one"]);
    expect([...check!.missing]).toEqual(["local:missing"]);
    // Checkout remained untouched on branch `other`.
    expect(git(clone, "symbolic-ref", "--short", "HEAD")).toBe("other");
  });

  it("falls back to refs/heads/master when no origin/HEAD or main exists, and returns undefined when no default branch exists", async () => {
    const masterRepo = await initGitRepo({ branch: "master" });
    expect(await findDefaultBranch(masterRepo)).toBe("refs/heads/master");

    const customOnlyRepo = await initGitRepo({ branch: "trunk" });
    expect(await findDefaultBranch(customOnlyRepo)).toBeUndefined();
    expect(await defaultBranchRuleIds(customOnlyRepo)).toBeUndefined();

    const nonGit = physicalPath(await temporaryDirectory());
    expect(await findDefaultBranch(nonGit)).toBeUndefined();
  });
});

describe("cleanMigratedLibraryRules", () => {
  it("blocks cleanup until merged to default branch unless force: true, and preserves rule_settings", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/clean.git", branch: "main" });
    const ctx = recordCheckout(db, repoDir, "person");
    setUpRepository(db, ctx.repositoryKey, { packs: [] });

    upsertLibraryRule(db, installed, codeRule("local:migrated", { mode: "steer" }), "code");
    upsertLibraryRule(db, installed, codeRule("local:not-written", { mode: "steer" }), "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:migrated" });
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:not-written" });

    // Repository-level setting for `local:migrated` (turned on while migrating, then turned off after migration)
    // that MUST be preserved after cleanup!
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: ctx.repositoryKey },
      folder: "",
      targetKind: "rule",
      targetId: "local:migrated",
      on: true,
      mode: "log",
    });

    // Migrate `local:migrated` into checkout on a feature branch (not merged to main yet).
    git(repoDir, "checkout", "--quiet", "-b", "feat/migrate");
    await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
      ruleIds: ["local:migrated"],
    });

    // Turn the rule off in settings after migrating to verify `on: false, mode: "log"` survives `--clean`.
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: ctx.repositoryKey },
      folder: "",
      targetKind: "rule",
      targetId: "local:migrated",
      on: false,
      mode: "log",
    });

    // Without force: `local:migrated` waits for merge (with friendly branch name `main`), `local:not-written` is notInRepo.
    const waiting = await cleanMigratedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    expect(waiting.defaultBranch).toBe("refs/heads/main");
    expect(waiting.cleaned).toEqual([]);
    expect(waiting.waitingForMerge).toEqual([
      {
        ruleId: "local:migrated",
        defaultBranch: "refs/heads/main",
        detail: expect.stringMatching(/not yet on main\..*--force to remove your local copy now/u) as string,
      },
    ]);
    expect(waiting.notInRepo).toEqual(["local:not-written"]);
    expect(getLibraryRule(db, "local:migrated")).toBeDefined();

    // Commit and merge to main -> cleanup succeeds without force!
    git(repoDir, "add", ".rerail/rules");
    git(repoDir, "commit", "--quiet", "-m", "migrate rule");
    git(repoDir, "checkout", "--quiet", "main");
    git(repoDir, "merge", "--quiet", "feat/migrate");

    const cleaned = await cleanMigratedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    expect(cleaned.cleaned).toEqual([{ ruleId: "local:migrated", removedFromLibrary: true }]);
    expect(cleaned.waitingForMerge).toEqual([]);
    expect(cleaned.notInRepo).toEqual(["local:not-written"]);

    // Library rule and catalog identity removed, attachment removed, other rule intact.
    expect(getLibraryRule(db, "local:migrated")).toBeUndefined();
    expect(db.select().from(ruleCatalogIdentities).where(eq(ruleCatalogIdentities.ruleId, "local:migrated")).get()).toBeUndefined();
    expect(getLibraryRule(db, "local:not-written")).toBeDefined();

    // CRITICAL: `rule_settings` for `local:migrated` MUST still exist and apply to the worktree rule!
    const keptSetting = db.select().from(ruleSettings).where(eq(ruleSettings.targetId, "local:migrated")).get();
    expect(keptSetting).toMatchObject({ on: false, mode: "log" });
    const ruleSet = loadCheckoutRuleSet(db, worktreeRuleCatalog(installed, repoDir), ctx, RUNNING, []);
    const effective = ruleSet.rulesFor("a.py").find(r => r.document.rule.id === "local:migrated");
    expect(effective).toMatchObject({ on: false, mode: "log", source: { kind: "pack", id: WORKTREE_PACK_ID } });
  });

  it("supports force: true when no default branch exists or before merge, and keeps library_rules while another repo attaches the rule", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoA = await initGitRepo({ remoteUrl: "https://github.com/acme/repo-a.git", branch: "trunk" });
    const repoB = await initGitRepo({ remoteUrl: "https://github.com/acme/repo-b.git", branch: "main" });
    const ctxA = recordCheckout(db, repoA, "person");
    const ctxB = recordCheckout(db, repoB, "person");

    upsertLibraryRule(db, installed, codeRule("local:shared", { mode: "steer" }), "code");
    addAttachment(db, { repositoryKey: ctxA.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:shared" });
    addAttachment(db, { repositoryKey: ctxB.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:shared" });

    // Write to repoA (which has no default branch `trunk`).
    await migrateLibraryRulesToCheckout(db, installed, { repositoryKey: ctxA.repositoryKey, checkoutPath: repoA });

    // Without force: waitingForMerge explains no default branch + --force.
    const noDefault = await cleanMigratedLibraryRules(db, installed, {
      repositoryKey: ctxA.repositoryKey,
      checkoutPath: repoA,
    });
    expect(noDefault.defaultBranch).toBeUndefined();
    expect(noDefault.cleaned).toEqual([]);
    expect(noDefault.waitingForMerge).toEqual([
      {
        ruleId: "local:shared",
        defaultBranch: undefined,
        detail: expect.stringMatching(/no default branch.*--force/iu) as string,
      },
    ]);

    // With force on repoA: removes repoA's attachment, keeps library_rules + identity because repoB still attaches it!
    const cleanA = await cleanMigratedLibraryRules(db, installed, {
      repositoryKey: ctxA.repositoryKey,
      checkoutPath: repoA,
      force: true,
    });
    expect(cleanA.cleaned).toEqual([{ ruleId: "local:shared", removedFromLibrary: false }]);
    expect(getLibraryRule(db, "local:shared")).toBeDefined();
    expect(db.select().from(ruleCatalogIdentities).where(eq(ruleCatalogIdentities.ruleId, "local:shared")).get()).toBeDefined();
    expect(db.select().from(ruleAttachments).where(eq(ruleAttachments.sourceId, "local:shared")).all().map(r => r.repositoryKey)).toEqual([ctxB.repositoryKey]);

    // Migrate + commit to repoB's main, then clean repoB: now zero attachments remain -> removes library_rules + identity!
    await migrateLibraryRulesToCheckout(db, installed, { repositoryKey: ctxB.repositoryKey, checkoutPath: repoB });
    git(repoB, "add", ".rerail/rules");
    git(repoB, "commit", "--quiet", "-m", "add shared rule");

    const cleanB = await cleanMigratedLibraryRules(db, installed, {
      repositoryKey: ctxB.repositoryKey,
      checkoutPath: repoB,
    });
    expect(cleanB.cleaned).toEqual([{ ruleId: "local:shared", removedFromLibrary: true }]);
    expect(getLibraryRule(db, "local:shared")).toBeUndefined();
    expect(db.select().from(ruleCatalogIdentities).where(eq(ruleCatalogIdentities.ruleId, "local:shared")).get()).toBeUndefined();

    // Ensure checkouts table wasn't touched.
    expect(db.select().from(checkouts).all()).toHaveLength(2);
  });

  it("uses friendly remote branch name and git fetch hint when unpushed on local main", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const { clone } = await initRepoWithOrigin("main");
    const ctx = recordCheckout(db, clone, "person");

    upsertLibraryRule(db, installed, codeRule("local:remote-wait", { mode: "steer" }), "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:remote-wait" });

    // Migrate and commit ONLY to local `main` (not pushed to `origin/main`).
    await migrateLibraryRulesToCheckout(db, installed, { repositoryKey: ctx.repositoryKey, checkoutPath: clone });
    git(clone, "add", ".rerail/rules");
    git(clone, "commit", "--quiet", "-m", "local commit not pushed");

    const beforePush = await cleanMigratedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: clone,
    });
    expect(beforePush.defaultBranch).toBe("refs/remotes/origin/main");
    expect(beforePush.cleaned).toEqual([]);
    expect(beforePush.waitingForMerge).toEqual([
      {
        ruleId: "local:remote-wait",
        defaultBranch: "refs/remotes/origin/main",
        detail: expect.stringMatching(/not yet on origin\/main\..*`git fetch`.*--force to remove your local copy now/u) as string,
      },
    ]);
    expect(getLibraryRule(db, "local:remote-wait")).toBeDefined();

    // Once pushed to origin/main, cleanup succeeds.
    git(clone, "push", "--quiet", "origin", "main");
    const afterPush = await cleanMigratedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: clone,
    });
    expect(afterPush.cleaned).toEqual([{ ruleId: "local:remote-wait", removedFromLibrary: true }]);
    expect(getLibraryRule(db, "local:remote-wait")).toBeUndefined();
  });

  it("refuses cleanup with diverged: true when default branch rule content differs from local copy, unless force: true", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/diverged.git", branch: "main" });
    const ctx = recordCheckout(db, repoDir, "person");

    upsertLibraryRule(db, installed, { ...codeRule("local:edited", { mode: "steer" }), title: "Local Version" }, "code");
    upsertLibraryRule(db, installed, { ...codeRule("local:unbaked", { mode: "steer" }), title: "Unbaked Manual Copy" }, "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:edited" });
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:unbaked" });
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: ctx.repositoryKey },
      folder: "",
      targetKind: "rule",
      targetId: "local:unbaked",
      on: null,
      mode: "log",
    });

    // Commit a DIFFERENT rule under the same ID `local:edited`, and an un-baked exact copy of `local:unbaked`.
    mkdirSync(join(repoDir, ".rerail", "rules"), { recursive: true });
    writeFileSync(
      join(repoDir, ".rerail", "rules", "edited.json"),
      JSON.stringify({ ...codeRule("local:edited", { mode: "steer" }), title: "Main Branch Different Version" }, null, 2),
    );
    writeFileSync(
      join(repoDir, ".rerail", "rules", "unbaked.json"),
      JSON.stringify({ ...codeRule("local:unbaked", { mode: "steer" }), title: "Unbaked Manual Copy" }, null, 2),
    );
    git(repoDir, "add", ".rerail/rules");
    git(repoDir, "commit", "--quiet", "-m", "commit diverged and unbaked rules");

    const result = await cleanMigratedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    // `local:unbaked` matches the raw un-baked library rule and cleans up; `local:edited` is refused as diverged!
    expect(result.cleaned).toEqual([{ ruleId: "local:unbaked", removedFromLibrary: true }]);
    expect(result.waitingForMerge).toEqual([
      {
        ruleId: "local:edited",
        defaultBranch: "refs/heads/main",
        diverged: true,
        detail: expect.stringMatching(/on main has different content.*--force/u) as string,
      },
    ]);
    expect(getLibraryRule(db, "local:edited")).toBeDefined();

    // `force: true` overrides divergence and cleans up `local:edited`.
    const forced = await cleanMigratedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
      force: true,
    });
    expect(forced.cleaned).toEqual([{ ruleId: "local:edited", removedFromLibrary: true }]);
    expect(getLibraryRule(db, "local:edited")).toBeUndefined();
  });

  it("validates .rerail rules and helper files on default branch before cleaning up", { timeout: CHILD_TIMEOUT }, async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/rr-clean.git", branch: "main" });
    const ctx = recordCheckout(db, repoDir, "person");

    storeRerailInLibrary(db, makeRerailRule({
      id: "local:rr-with-helper",
      mode: "steer",
      includeHelper: { path: "lib/calls.rerail", text: HELPER_TEXT },
    }));
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:rr-with-helper" });

    // Migrate into checkout (writes both `rr-with-helper.rerail` and `lib/calls.rerail`).
    await migrateLibraryRulesToCheckout(db, installed, { repositoryKey: ctx.repositoryKey, checkoutPath: repoDir });

    // Commit ONLY the `.rerail` file on `main` WITHOUT `lib/calls.rerail` -> fails `worktreeRuleCatalog` validation!
    git(repoDir, "add", ".rerail/rules/rr-with-helper.rerail");
    git(repoDir, "commit", "--quiet", "-m", "commit rule without helper");

    const missingHelper = await cleanMigratedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    expect(missingHelper.cleaned).toEqual([]);
    expect(missingHelper.waitingForMerge).toEqual([
      {
        ruleId: "local:rr-with-helper",
        defaultBranch: "refs/heads/main",
        detail: expect.stringMatching(/exists on main but failed to load.*helper files/iu) as string,
      },
    ]);
    expect(getLibraryRule(db, "local:rr-with-helper")).toBeDefined();

    // Commit a MODIFIED helper file on `main` -> loads cleanly, but helper content diverges!
    writeFileSync(join(repoDir, ".rerail", "rules", "lib", "calls.rerail"), `${HELPER_TEXT}// changed on main\n`);
    git(repoDir, "add", ".rerail/rules/lib/calls.rerail");
    git(repoDir, "commit", "--quiet", "-m", "commit modified helper");

    const divergedHelper = await cleanMigratedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    expect(divergedHelper.cleaned).toEqual([]);
    expect(divergedHelper.waitingForMerge).toEqual([
      {
        ruleId: "local:rr-with-helper",
        defaultBranch: "refs/heads/main",
        diverged: true,
        detail: expect.stringMatching(/on main has different content/u) as string,
      },
    ]);
    expect(getLibraryRule(db, "local:rr-with-helper")).toBeDefined();

    // Restore exact matching helper file on `main` -> cleanup succeeds!
    writeFileSync(join(repoDir, ".rerail", "rules", "lib", "calls.rerail"), HELPER_TEXT);
    git(repoDir, "add", ".rerail/rules/lib/calls.rerail");
    git(repoDir, "commit", "--quiet", "-m", "commit matching helper");

    const matching = await cleanMigratedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    expect(matching.cleaned).toEqual([{ ruleId: "local:rr-with-helper", removedFromLibrary: true }]);
    expect(matching.waitingForMerge).toEqual([]);
    expect(getLibraryRule(db, "local:rr-with-helper")).toBeUndefined();
  });

  it("refuses deletion inside the transaction when library_rules.payloadHash changes concurrently", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/concurrent-clean.git", branch: "main" });
    const ctx = recordCheckout(db, repoDir, "person");

    upsertLibraryRule(db, installed, codeRule("local:raced", { mode: "steer" }), "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:raced" });

    await migrateLibraryRulesToCheckout(db, installed, { repositoryKey: ctx.repositoryKey, checkoutPath: repoDir });
    git(repoDir, "add", ".rerail/rules");
    git(repoDir, "commit", "--quiet", "-m", "add rule");

    // Simulate a concurrent edit updating `library_rules.payloadHash` right before the cleanup transaction begins.
    const racingDb = new Proxy(db, {
      get(target, prop, receiver) {
        if (prop === "transaction") {
          return (...args: Parameters<typeof target.transaction>) => {
            target
              .update(libraryRules)
              .set({ payloadHash: "sha256:concurrently-edited" })
              .where(eq(libraryRules.ruleId, "local:raced"))
              .run();
            return target.transaction(...args);
          };
        }
        return Reflect.get(target, prop, receiver) as unknown;
      },
    });

    const result = await cleanMigratedLibraryRules(racingDb, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });

    expect(result.cleaned).toEqual([]);
    expect(result.waitingForMerge).toEqual([
      {
        ruleId: "local:raced",
        defaultBranch: "refs/heads/main",
        diverged: true,
        detail: expect.stringMatching(/changed in your local library/iu) as string,
      },
    ]);
    // Both the library rule and its attachment must remain untouched!
    expect(getLibraryRule(db, "local:raced")).toBeDefined();
    expect(db.select().from(ruleAttachments).where(eq(ruleAttachments.sourceId, "local:raced")).all()).toHaveLength(1);
  });
});

describe("checkoutBranchName", () => {
  it("resolves named branch, detached HEAD, and null outside git or for missing directories", async () => {
    const repoDir = await initGitRepo({ branch: "main" });
    expect(await checkoutBranchName(repoDir)).toBe("main");

    git(repoDir, "checkout", "--quiet", "-b", "feat/branch-helper");
    expect(await checkoutBranchName(repoDir)).toBe("feat/branch-helper");

    const sha = git(repoDir, "rev-parse", "--short", "HEAD");
    git(repoDir, "checkout", "--quiet", "--detach");
    expect(await checkoutBranchName(repoDir)).toBe(`detached at ${sha}`);

    const plainDir = physicalPath(await temporaryDirectory());
    expect(await checkoutBranchName(plainDir)).toBeNull();
    expect(await checkoutBranchName(join(plainDir, "does-not-exist"))).toBeNull();
  });
});

describe("retireMergedLibraryRules", () => {
  it("returns [] when no movable local rules exist or none overlap .rerail/rules/", async () => {
    clearRetireMergedCache();
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/retire-fast-paths.git", branch: "main" });
    const ctx = recordCheckout(db, repoDir, "person");
    setUpRepository(db, ctx.repositoryKey, { packs: [{ packId: "lint", folder: "" }] });

    // No attached library rules -> returns [] immediately.
    expect(await retireMergedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    })).toEqual([]);

    // Only a copied-from-rerail rule attached -> excluded by fast-path 1.
    copyRerailRuleToLibrary(db, installed, ctx.repositoryKey, "no-console", codeRule("ignored", { mode: "steer" }));
    expect(await retireMergedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    })).toEqual([]);

    // Movable local rule attached, but NOT present in `.rerail/rules/` -> excluded by fast-path 2.
    upsertLibraryRule(db, installed, codeRule("local:only-in-db", { mode: "steer" }), "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:only-in-db" });
    expect(await retireMergedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    })).toEqual([]);
    expect(getLibraryRule(db, "local:only-in-db")).toBeDefined();
  });

  it("stays idle before commit to default branch, retires automatically once identical copy is committed, and preserves rule_settings", async () => {
    clearRetireMergedCache();
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/retire-auto.git", branch: "main" });
    const ctx = recordCheckout(db, repoDir, "person");
    setUpRepository(db, ctx.repositoryKey, { packs: [] });

    upsertLibraryRule(db, installed, codeRule("local:auto-retire", { mode: "steer" }), "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:auto-retire" });
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: ctx.repositoryKey },
      folder: "",
      targetKind: "rule",
      targetId: "local:auto-retire",
      on: true,
      mode: "log",
    });

    const linked = join(await temporaryDirectory(), "linked");
    git(repoDir, "worktree", "add", "--quiet", "--detach", linked);
    const linkedContext = recordCheckout(db, physicalPath(linked), "person");
    // Migrate into checkout on a feature branch (uncommitted / not yet on default branch `main`).
    git(repoDir, "checkout", "--quiet", "-b", "feat/retire");
    const migrated = await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    expect(migrated.branch).toBe("feat/retire");
    expect(migrated.written).toHaveLength(1);

    // Before committing to default branch: returns [] and leaves DB untouched.
    const beforeCommit = await retireMergedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    expect(beforeCommit).toEqual([]);
    expect(getLibraryRule(db, "local:auto-retire")).toBeDefined();
    expect(db.select().from(ruleAttachments).where(eq(ruleAttachments.sourceId, "local:auto-retire")).all()).toHaveLength(1);

    // Commit and merge to default branch `main`.
    git(repoDir, "add", ".rerail/rules");
    git(repoDir, "commit", "--quiet", "-m", "add migrated rule");
    git(repoDir, "checkout", "--quiet", "main");
    git(repoDir, "merge", "--quiet", "feat/retire");

    // Default branch SHA changed -> cache misses and automatically retires the local copy!
    const retired = await retireMergedLibraryRules(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    expect(retired).toEqual([{ ruleId: "local:auto-retire", removedFromLibrary: false }]);
    expect(getLibraryRule(db, "local:auto-retire")).toBeDefined();
    expect(db.select().from(ruleCatalogIdentities).where(eq(ruleCatalogIdentities.ruleId, "local:auto-retire")).get()).toBeDefined();
    expect(db.select().from(ruleAttachments).where(eq(ruleAttachments.sourceId, "local:auto-retire")).all()).toEqual([]);
    expect(recordedRepositoryRules(db, ctx.repositoryKey).map(rule => rule.ruleId)).toContain("local:auto-retire");
    const linkedCatalog = recordedRuleCatalog(installed, ctx.repositoryKey, recordedRuleFiles(db, installed, { repositoryKey: ctx.repositoryKey }));
    expect(loadCheckoutRuleSet(db, linkedCatalog, linkedContext, RUNNING, []).rulesFor("a.py").some(rule => rule.document.rule.id === "local:auto-retire")).toBe(true);

    // `rule_settings` must be preserved and apply to the `.rerail/rules/` copy!
    const keptSetting = db.select().from(ruleSettings).where(eq(ruleSettings.targetId, "local:auto-retire")).get();
    expect(keptSetting).toMatchObject({ on: true, mode: "log" });
    const ruleSet = loadCheckoutRuleSet(db, worktreeRuleCatalog(installed, repoDir), ctx, RUNNING, []);
    const effective = ruleSet.rulesFor("a.py").find(r => r.document.rule.id === "local:auto-retire");
    expect(effective).toMatchObject({ on: true, mode: "log", source: { kind: "pack", id: WORKTREE_PACK_ID } });
  });

  it("does not retire diverged copies on default branch and caches repeat calls at the same commit", async () => {
    clearRetireMergedCache();
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/retire-cache.git", branch: "main" });
    const ctx = recordCheckout(db, repoDir, "person");

    upsertLibraryRule(db, installed, { ...codeRule("local:diverged", { mode: "steer" }), title: "Local Copy" }, "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:diverged" });

    // Commit a diverged copy with the same ID on `main`.
    mkdirSync(join(repoDir, ".rerail", "rules"), { recursive: true });
    writeFileSync(
      join(repoDir, ".rerail", "rules", "diverged.json"),
      JSON.stringify({ ...codeRule("local:diverged", { mode: "steer" }), title: "Different Main Copy" }, null, 2),
    );
    git(repoDir, "add", ".rerail/rules");
    git(repoDir, "commit", "--quiet", "-m", "commit diverged rule");

    // Wrap `db.select` to count queries so we can prove the second call hits the memoization cache
    // without re-running `cleanMigratedLibraryRules`.
    let selectCalls = 0;
    const countedDb = new Proxy(db, {
      get(target, prop, receiver) {
        if (prop === "select") {
          return (...args: Parameters<typeof target.select>) => {
            selectCalls += 1;
            return target.select(...args);
          };
        }
        return Reflect.get(target, prop, receiver) as unknown;
      },
    });

    // First call: cache miss -> runs `cleanMigratedLibraryRules` (multiple queries), refuses diverged copy, caches result.
    selectCalls = 0;
    const first = await retireMergedLibraryRules(countedDb, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    expect(first).toEqual([]);
    expect(selectCalls).toBeGreaterThan(1);
    expect(getLibraryRule(db, "local:diverged")).toBeDefined();

    // Second call at the exact same default-branch commit + payloadHash: hits cache -> only 1 DB query (fast-path 1)!
    selectCalls = 0;
    const second = await retireMergedLibraryRules(countedDb, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    expect(second).toEqual([]);
    expect(selectCalls).toBe(1);
    expect(getLibraryRule(db, "local:diverged")).toBeDefined();

    // Clearing the cache forces a re-check on the next call.
    clearRetireMergedCache();
    selectCalls = 0;
    const afterClear = await retireMergedLibraryRules(countedDb, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
    });
    expect(afterClear).toEqual([]);
    expect(selectCalls).toBeGreaterThan(1);
  });
});
