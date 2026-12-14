import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { physicalPath } from "../../../../src/engine/catalog/checkout-control.js";
import { recordCheckout } from "../../../../src/engine/catalog/repository-registry.js";
import {
  clearBranchVisibilityCaches,
  readHeadState,
} from "../../../../src/engine/catalog/repository-rules/branch-rule-visibility.js";
import { RecordedRuleCache } from "../../../../src/engine/catalog/repository-rules/recorded-rules.js";
import { setUpRepository } from "../../../../src/engine/catalog/rule-configuration.js";
import { runGit, runGitBytes } from "../../../../src/engine/git.js";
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
});
