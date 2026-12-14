import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { eq } from "drizzle-orm";
import { describe, expect, it, vi } from "vitest";
import { physicalPath } from "../../../../src/engine/catalog/checkout-control.js";
import { recordCheckout } from "../../../../src/engine/catalog/repository-registry.js";
import {
  clearBranchVisibilityCaches,
  filterRecordedRulesForCheckout,
  readHeadState,
} from "../../../../src/engine/catalog/repository-rules/branch-rule-visibility.js";
import { RecordedRuleCache, recordedRuleFiles, ruleFilesRecordedFor } from "../../../../src/engine/catalog/repository-rules/recorded-rules.js";
import { setUpRepository } from "../../../../src/engine/catalog/rule-configuration.js";
import { checkouts } from "../../../../src/engine/storage/schema.js";
import { GitUnavailableError, runGit, runGitBytes } from "../../../../src/engine/git.js";
import { runProgram } from "../../../support/processes/run-program.js";
import { codeRule, temporaryDatabase, temporaryDirectory, testBundle } from "../../../support/rule-configuration-builders.js";

vi.mock("../../../../src/engine/git.js", async importOriginal => {
  const actual = await importOriginal<typeof import("../../../../src/engine/git.js")>();
  return {
    ...actual,
    runGit: vi.fn(actual.runGit),
    runGitBytes: vi.fn(actual.runGitBytes),
  };
});

function git(cwd: string, ...args: string[]): string {
  return runProgram("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd }).trim();
}

function writeRule(checkout: string, name: string, id: string): void {
  const path = join(checkout, ".rerail", "rules", name);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, `${JSON.stringify(codeRule(id, { mode: "steer" }))}\n`);
}

function gitCallCount(): number {
  return vi.mocked(runGit).mock.calls.length + vi.mocked(runGitBytes).mock.calls.length;
}

describe("branch-rule-visibility hot-path performance and packed-refs resolution", () => {
  it("runs zero Git subprocesses on steady-state RecordedRuleCache reads and updates immediately on branch commits or packed-refs", { timeout: 30_000 }, async () => {
    clearBranchVisibilityCaches();
    const db = await temporaryDatabase();
    const parent = physicalPath(await temporaryDirectory());
    const main = join(parent, "main");
    mkdirSync(main);
    git(main, "init", "--quiet", "-b", "main");
    writeFileSync(join(main, "README.md"), "# repo\n");
    writeRule(main, "committed.json", "local:committed");
    git(main, "add", ".");
    git(main, "commit", "--quiet", "-m", "init with rule");

    const linked = join(parent, "linked");
    git(main, "worktree", "add", "--quiet", "-b", "feat", linked);
    writeRule(main, "uncommitted.json", "local:uncommitted");

    const mainCtx = recordCheckout(db, main, "person");
    setUpRepository(db, mainCtx.repositoryKey, { packs: [] });
    const linkedCtx = recordCheckout(db, linked, "person");

    const installed = testBundle();
    let clock = 1_000;
    const cache = new RecordedRuleCache(db, () => clock);

    // First call warms the commit/blob caches once.
    const initial = cache.files(installed, linkedCtx);
    expect(initial.map(file => file.recorded?.ruleId)).toEqual(["local:uncommitted"]);

    // Steady-state calls (simulating repeated hook/audit events) must spawn ZERO Git processes.
    const beforeSteady = gitCallCount();
    for (let i = 0; i < 20; i += 1) {
      const again = cache.files(installed, linkedCtx);
      expect(again).toBe(initial);
    }
    expect(gitCallCount() - beforeSteady).toBe(0);

    // Pack all refs (`git pack-refs --all`), then commit `git rm` of the committed rule in linked:
    // pure-FS HEAD resolution reads packed-refs and immediately picks up the new HEAD commit.
    git(linked, "rm", "--quiet", ".rerail/rules/committed.json");
    git(linked, "commit", "--quiet", "-m", "drop committed rule");
    git(main, "pack-refs", "--all");

    const expectedLinkedHead = git(linked, "rev-parse", "HEAD");
    const beforePackedRead = gitCallCount();
    expect(readHeadState(linked)?.oid).toBe(expectedLinkedHead);
    expect(gitCallCount() - beforePackedRead).toBe(0);

    const afterDrop = cache.files(installed, linkedCtx);
    expect(afterDrop.map(file => file.recorded?.ruleId)).toEqual(["local:uncommitted"]);

    // Steady-state calls after the commit again spawn ZERO Git processes.
    const beforeSteadyAfter = gitCallCount();
    for (let i = 0; i < 10; i += 1) {
      expect(cache.files(installed, linkedCtx)).toBe(afterDrop);
    }
    expect(gitCallCount() - beforeSteadyAfter).toBe(0);
  });

  it("does not cache fail-open results when a transient Git failure occurs during visibility checks", { timeout: 30_000 }, async () => {
    clearBranchVisibilityCaches();
    const db = await temporaryDatabase();
    const parent = physicalPath(await temporaryDirectory());
    const main = join(parent, "main");
    mkdirSync(main);
    git(main, "init", "--quiet", "-b", "main");
    writeRule(main, "committed.json", "local:committed");
    git(main, "add", ".");
    git(main, "commit", "--quiet", "-m", "init with rule");

    const linked = join(parent, "drop");
    git(main, "worktree", "add", "--quiet", "-b", "drop", linked);
    git(linked, "rm", "--quiet", ".rerail/rules/committed.json");
    git(linked, "commit", "--quiet", "-m", "delete rule on branch");

    const mainCtx = recordCheckout(db, main, "person");
    setUpRepository(db, mainCtx.repositoryKey, { packs: [] });
    const linkedCtx = recordCheckout(db, linked, "person");
    const installed = testBundle();
    // Record main's rule in DB before simulating a transient Git failure on ls-tree.
    recordedRuleFiles(db, installed, mainCtx);
    const baseFiles = ruleFilesRecordedFor(db, mainCtx.repositoryKey);
    expect(baseFiles.map(file => file.recorded?.ruleId)).toEqual(["local:committed"]);

    clearBranchVisibilityCaches();
    const realRunGitBytes = vi.mocked(runGitBytes).getMockImplementation()!;
    vi.mocked(runGitBytes).mockImplementationOnce(() => ({
      status: 128,
      stdout: Buffer.alloc(0),
      stderr: "transient git failure",
    }));
    try {
      // Transient failure fails open for this call without poisoning filteredCheckoutCache.
      expect(filterRecordedRulesForCheckout(linkedCtx.checkoutPath, baseFiles).map(file => file.recorded?.ruleId))
        .toEqual(["local:committed"]);
    } finally {
      vi.mocked(runGitBytes).mockImplementation(realRunGitBytes);
    }

    // Once Git recovers, the very next call with the exact same baseFiles and HEAD suppresses the deleted rule.
    expect(filterRecordedRulesForCheckout(linkedCtx.checkoutPath, baseFiles)).toEqual([]);
  });

  it("caches permanent fail-open outcomes (oversized tree and GitUnavailableError) with zero Git spawns on subsequent reads", { timeout: 30_000 }, async () => {
    const db = await temporaryDatabase();
    const parent = physicalPath(await temporaryDirectory());
    const main = join(parent, "main");
    mkdirSync(main);
    git(main, "init", "--quiet", "-b", "main");
    writeRule(main, "committed.json", "local:committed");
    git(main, "add", ".");
    git(main, "commit", "--quiet", "-m", "init with rule");

    const linked = join(parent, "drop");
    git(main, "worktree", "add", "--quiet", "-b", "drop", linked);
    git(linked, "rm", "--quiet", ".rerail/rules/committed.json");
    git(linked, "commit", "--quiet", "-m", "delete rule on branch");

    const mainCtx = recordCheckout(db, main, "person");
    setUpRepository(db, mainCtx.repositoryKey, { packs: [] });
    const linkedCtx = recordCheckout(db, linked, "person");
    const installed = testBundle();
    recordedRuleFiles(db, installed, mainCtx);

    const realRunGitBytes = vi.mocked(runGitBytes).getMockImplementation()!;
    // Case A: ls-tree reports > MAX_TREE_ENTRIES (5,000) entries -> permanent fail-open, cached with zero repeat Git spawns.
    clearBranchVisibilityCaches();
    const oversizedTree = Buffer.from(
      Array.from({ length: 5_001 }, (_, i) => `100644 blob ${"a".repeat(40)} 10\t.rerail/rules/r${i}.json\0`).join(""),
      "utf8",
    );
    vi.mocked(runGitBytes).mockImplementation((cwd, args, options) => {
      if (args.includes("ls-tree")) return { status: 0, stdout: oversizedTree, stderr: "" };
      return realRunGitBytes(cwd, args, options);
    });
    try {
      const cache = new RecordedRuleCache(db, () => 1_000);
      const first = cache.files(installed, linkedCtx);
      expect(first.map(file => file.recorded?.ruleId)).toEqual(["local:committed"]);
      const afterFirst = gitCallCount();
      for (let i = 0; i < 5; i += 1) {
        expect(cache.files(installed, linkedCtx)).toBe(first);
      }
      expect(gitCallCount() - afterFirst).toBe(0);
    } finally {
      vi.mocked(runGitBytes).mockImplementation(realRunGitBytes);
    }

    // Case B: GitUnavailableError -> permanent fail-open, cached with zero repeat Git spawns.
    clearBranchVisibilityCaches();
    vi.mocked(runGitBytes).mockImplementation((cwd, args, options) => {
      if (args.includes("ls-tree")) throw new GitUnavailableError(["/usr/bin/git"]);
      return realRunGitBytes(cwd, args, options);
    });
    try {
      const cache = new RecordedRuleCache(db, () => 2_000);
      const first = cache.files(installed, linkedCtx);
      expect(first.map(file => file.recorded?.ruleId)).toEqual(["local:committed"]);
      const afterFirst = gitCallCount();
      for (let i = 0; i < 5; i += 1) {
        expect(cache.files(installed, linkedCtx)).toBe(first);
      }
      expect(gitCallCount() - afterFirst).toBe(0);
    } finally {
      vi.mocked(runGitBytes).mockImplementation(realRunGitBytes);
    }
  });

  it("preserves an existing bare-clone primary checkout when worktree listing transiently fails", { timeout: 30_000 }, async () => {
    const db = await temporaryDatabase();
    const parent = physicalPath(await temporaryDirectory());
    const seed = join(parent, "seed");
    mkdirSync(seed);
    git(seed, "init", "--quiet", "-b", "main");
    writeFileSync(join(seed, "README.md"), "# bare\n");
    git(seed, "add", ".");
    git(seed, "commit", "--quiet", "-m", "init");

    const bare = join(parent, "bare.git");
    git(parent, "clone", "--quiet", "--bare", seed, bare);
    const bwa = join(parent, "bwa");
    git(bare, "worktree", "add", "--quiet", bwa, "main");

    // Person records bwa first -> promoted to primary (main = true).
    expect(recordCheckout(db, bwa, "person").main).toBe(true);
    expect(db.select({ main: checkouts.main }).from(checkouts).where(eq(checkouts.checkoutPath, bwa)).get()).toEqual({ main: true });

    // Force worktree list cache miss by adding a second worktree, then simulate worktree list failing transiently.
    const bwb = join(parent, "bwb");
    git(bare, "worktree", "add", "--quiet", "-b", "feature", bwb);
    const realRunGitBytes = vi.mocked(runGitBytes).getMockImplementation()!;
    vi.mocked(runGitBytes).mockImplementation((cwd, args, options) => {
      if (args.includes("worktree") && args.includes("list")) {
        return { status: 128, stdout: Buffer.alloc(0), stderr: "transient worktree list failure" };
      }
      return realRunGitBytes(cwd, args, options);
    });
    try {
      expect(recordCheckout(db, bwa, "person").main).toBe(true);
      expect(db.select({ main: checkouts.main }).from(checkouts).where(eq(checkouts.checkoutPath, bwa)).get()).toEqual({ main: true });
    } finally {
      vi.mocked(runGitBytes).mockImplementation(realRunGitBytes);
    }
  });
});
