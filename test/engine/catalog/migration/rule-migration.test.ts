import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { eq } from "drizzle-orm";
import { describe, expect, it } from "vitest";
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
  cleanMigratedLibraryRules,
  defaultBranchHasRuleIds,
  defaultBranchRuleIds,
  findDefaultBranch,
  findMovableLibraryRules,
  migrateLibraryRulesToCheckout,
  ruleFilenameSlug,
} from "../../../../src/engine/catalog/migration/rule-migration.js";
import { WORKTREE_PACK_ID, worktreeRuleCatalog } from "../../../../src/engine/catalog/worktree-pack.js";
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
      { checkoutPath: physicalPath(repoA), main: true, branch: "main", lastSeenAt: 1000, accepted: true },
      { checkoutPath: physicalPath(worktree2), main: false, branch: `detached at ${detachedShortSha}`, lastSeenAt: 3000, accepted: true },
      { checkoutPath: physicalPath(worktree1), main: false, branch: "feat/one", lastSeenAt: 2000, accepted: true },
    ]);
    expect(planA.recommendedCheckout).toEqual(planA.checkouts[0]);

    const planPlain = plans.find(p => p.repositoryKey === ctxPlain.repositoryKey)!;
    expect(planPlain.checkouts).toEqual([
      { checkoutPath: physicalPath(plainFolder), main: true, branch: null, lastSeenAt: 1500, accepted: true },
    ]);
    expect(planPlain.movable[0]?.alreadyOnDefaultBranch).toBeUndefined();

    // Filter by repositoryKey returns only that repository.
    const filtered = await findMovableLibraryRules(db, installed, { repositoryKey: ctxMain.repositoryKey });
    expect(filtered).toHaveLength(1);
    expect(filtered[0]!.repositoryKey).toBe(ctxMain.repositoryKey);
  });

  it("classifies copied-from-rerail and quarantined rules in skipped, and computes effectiveMode, effectiveOn, and repo presence", async () => {
    const db = await temporaryDatabase();
    const installed = testBundle();
    const repoDir = await initGitRepo({ remoteUrl: "https://github.com/acme/classified.git", branch: "main" });
    const ctx = recordCheckout(db, repoDir, "person");
    setUpRepository(db, ctx.repositoryKey, { packs: [{ packId: "lint", folder: "" }] });

    // Movable JSON code rule with repository-level mode/on overrides.
    upsertLibraryRule(db, installed, { ...codeRule("local:custom", { mode: "steer" }), title: "Custom Code" }, "code");
    addAttachment(db, { repositoryKey: ctx.repositoryKey, folder: "web", sourceKind: "library_rule", sourceId: "local:custom" });
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: ctx.repositoryKey },
      folder: "web",
      targetKind: "rule",
      targetId: "local:custom",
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
        effectiveOn: false,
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
        ruleId: "no-console-copy",
        reason: "copied-from-rerail",
        copiedFromRuleId: "no-console",
        detail: expect.stringMatching(/teammates.*both the original.*copy/iu) as string,
      },
    ]);

    // After writing into checkout (uncommitted), alreadyInRecommendedCheckout flips to true while alreadyOnDefaultBranch stays false.
    await migrateLibraryRulesToCheckout(db, installed, { repositoryKey: ctx.repositoryKey, checkoutPath: repoDir });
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
    expect(fromClone2.written).toHaveLength(1);
    expect(fromClone2.written[0]!.ruleId).toBe("local:r1");
    expect(existsSync(join(unrecordedClone2, ".rerail", "rules", "r1.json"))).toBe(true);

    // Unrecorded linked worktree of clone1 also succeeds.
    const fromWorktree = await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx1.repositoryKey,
      checkoutPath: unrecordedWorktree,
    });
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

  it("rolls back written files when worktreeRuleCatalog refuses the written rule (e.g. shadows an installed pack rule)", async () => {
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
    // Rolled back cleanly: file was removed.
    expect(existsSync(join(repoDir, ".rerail", "rules", "no-console.json"))).toBe(false);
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

describe("findDefaultBranch, defaultBranchRuleIds, and defaultBranchHasRuleIds", () => {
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

    // Repository-level setting for `local:migrated` that MUST be preserved after cleanup!
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: ctx.repositoryKey },
      folder: "",
      targetKind: "rule",
      targetId: "local:migrated",
      on: false,
      mode: "log",
    });

    // Migrate `local:migrated` into checkout on a feature branch (not merged to main yet).
    git(repoDir, "checkout", "--quiet", "-b", "feat/migrate");
    await migrateLibraryRulesToCheckout(db, installed, {
      repositoryKey: ctx.repositoryKey,
      checkoutPath: repoDir,
      ruleIds: ["local:migrated"],
    });

    // Without force: `local:migrated` waits for merge, `local:not-written` is notInRepo.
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
        detail: expect.stringMatching(/refs\/heads\/main.*--force/u) as string,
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
});
