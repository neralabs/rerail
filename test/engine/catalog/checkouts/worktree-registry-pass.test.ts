import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import { mkdtempSync, realpathSync, renameSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, sep } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CheckoutOwners } from "../../../../src/engine/catalog/checkout-owner.js";
import { CheckoutCodeRuleRouter } from "../../../../src/engine/code-rule/checkout-code-rule-router.js";
import { CheckoutCatalogs, startingCheckout } from "../../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { recordCheckout } from "../../../../src/engine/catalog/repository-registry.js";
import { openRerailDatabase } from "../../../../src/engine/storage/database.js";
import { codeRuleSchema } from "../../../../src/engine/code-rule/code-rule-schema.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";

// Every registry file read and every stored path resolved goes through these, so a test can count them.
vi.mock("node:fs", async importOriginal => {
  const actual = await importOriginal<typeof import("node:fs")>();
  const realpathSync = Object.assign(vi.fn(actual.realpathSync), { native: vi.fn(actual.realpathSync.native) });
  return { ...actual, readFileSync: vi.fn(actual.readFileSync), realpathSync };
});

const folders: string[] = [];
afterEach(() => {
  for (const folder of folders.splice(0)) removeFolderSync(folder);
});

function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", "-c", "commit.gpgsign=false", ...args], { cwd, stdio: "ignore" });
}

const RULE = codeRuleSchema.parse({
  format: "rerail.policy/v1", id: "test:needle", revision: 1, mode: "steer",
  scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{ id: "needle", violation: { code: "NEEDLE", anchor: "witness.span", message: "No NEEDLE" }, forbid: { regex: { pattern: "NEEDLE", source: "file.content" } } }],
});

/** A started, set-up clone's main checkout with `count` linked worktrees beside it, none of them recorded, and its catalogs. */
function startedClone(count: number) {
  const root = realpathSync.native(mkdtempSync(join(tmpdir(), "rerail-registry-pass-")));
  folders.push(root);
  const main = join(root, "main");
  fs.mkdirSync(main);
  git(main, "init", "--quiet", "-b", "main");
  git(main, "commit", "--quiet", "--allow-empty", "-m", "seed");
  const databasePath = join(root, "rerail.sqlite");
  setUpTestRepository(main, { library: [{ kind: "code", rule: RULE }] }, databasePath);
  const worktrees = Array.from({ length: count }, (_, index) => {
    const worktree = join(root, `w${index}`);
    git(main, "worktree", "add", "--quiet", "--no-checkout", "-b", `w${index}`, worktree);
    return worktree;
  });
  const catalogs = new CheckoutCatalogs(databasePath);
  return { root, main, databasePath, worktrees, catalogs, close: () => catalogs.close() };
}

/** A session's router in the clone's main checkout, open, as the runtime gives one to each session. */
async function sessionRouter(clone: { readonly main: string; readonly catalogs: CheckoutCatalogs }): Promise<CheckoutCodeRuleRouter> {
  const owners = new CheckoutOwners(() => clone.catalogs.recordedCheckoutsVersion());
  const router = new CheckoutCodeRuleRouter({
    sessionRoot: clone.main, startingCheckout: startingCheckout(owners, clone.main).checkoutRoot, owners, catalogs: clone.catalogs,
    steerDelivery: { requestSteer: async () => undefined },
    audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
  });
  await router.openWorkspace("session");
  return router;
}

/** The cases that add 8 to 16 worktrees with Git: on a busy Windows machine each add takes up to a second. */
const WORKTREES_TIMEOUT_MS = 120_000;

const registryReads = (): number => vi.mocked(fs.readFileSync).mock.calls
  .filter(([path]) => String(path).endsWith(`${sep}gitdir`)).length;
const realPaths = (paths: readonly string[]): number => vi.mocked(fs.realpathSync.native).mock.calls
  .filter(([path]) => paths.includes(String(path))).length;

describe("a read of the recorded checkouts that records many worktrees", () => {
  it("reads Git's registry once and resolves each listed worktree once, however many worktrees it records", () => {
    const perWorktree = (count: number): { readonly reads: number; readonly realPaths: number } => {
      const clone = startedClone(count);
      try {
        const reads = registryReads();
        const resolved = realPaths(clone.worktrees);
        const eligibility = clone.catalogs.refreshAll(clone.worktrees);
        expect([...eligibility.values()]).toEqual(clone.worktrees.map(() => "ok"));
        return { reads: registryReads() - reads, realPaths: (realPaths(clone.worktrees) - resolved) / count };
      } finally {
        clone.close();
      }
    };

    const few = perWorktree(8);
    const many = perWorktree(16);

    // One read of each registry file, where a read per worktree recorded read 64 and 256.
    expect([few.reads, many.reads]).toEqual([8, 16]);
    // The real paths of the listed worktrees per worktree recorded stay the same with twice the worktrees: a read per
    // worktree resolved the listed ones until it met its own, half of them on average.
    expect(many.realPaths - few.realPaths).toBeLessThan(1);
  }, WORKTREES_TIMEOUT_MS);

  it("reads it once for the worktree a session first works in, which it records, and not again for that worktree", async () => {
    const clone = startedClone(12);
    const router = await sessionRouter(clone);
    try {
      const [worktree] = clone.worktrees as [string];
      const reads = registryReads();

      expect(router.workingCheckout(join(worktree, ".rerail-call-folder"))).toBe(worktree);

      // One read of each registry file to record it.
      expect(registryReads() - reads).toBe(12);
      const recorded = registryReads();
      expect(router.workingCheckout(join(worktree, "api", "x.py"))).toBe(worktree);
      expect(registryReads() - recorded).toBe(0);
    } finally {
      await router.close();
      clone.close();
    }
  }, WORKTREES_TIMEOUT_MS);

  it("answers as a read per worktree at the next read: a worktree added, moved, removed or pruned since", () => {
    const clone = startedClone(2);
    try {
      const [first, second] = clone.worktrees as [string, string];
      expect([...clone.catalogs.refreshAll([first]).values()]).toEqual(["ok"]);

      const added = join(clone.root, "added");
      git(clone.main, "worktree", "add", "--quiet", "--no-checkout", "-b", "added", added);
      const moved = join(clone.root, "moved");
      git(clone.main, "worktree", "move", second, moved);
      const pruned = join(clone.root, "pruned");
      git(clone.main, "worktree", "add", "--quiet", "--no-checkout", "-b", "pruned", pruned);
      removeFolderSync(pruned);
      git(clone.main, "worktree", "prune");
      // The registry no longer lists the old path or the pruned one; a .git file naming the clone there is no worktree.
      for (const forged of [second, pruned]) {
        fs.mkdirSync(forged, { recursive: true });
        writeFileSync(join(forged, ".git"), `gitdir: ${join(clone.main, ".git")}\n`);
      }

      const eligibility = clone.catalogs.refreshAll([added, moved, second, pruned]);

      expect(Object.fromEntries(eligibility)).toEqual({ [added]: "ok", [moved]: "ok", [second]: "unrecorded", [pruned]: "unrecorded" });
    } finally {
      clone.close();
    }
  });

  it("records nothing for a listed worktree whose folder is gone, nor for a worktree of a clone not recorded", () => {
    const clone = startedClone(2);
    const other = startedClone(0);
    try {
      const [gone, kept] = clone.worktrees as [string, string];
      renameSync(gone, `${gone}-away`);
      const unrecordedMain = join(other.root, "unrecorded");
      fs.mkdirSync(unrecordedMain);
      git(unrecordedMain, "init", "--quiet", "-b", "main");
      git(unrecordedMain, "commit", "--quiet", "--allow-empty", "-m", "seed");
      const stray = join(other.root, "stray");
      git(unrecordedMain, "worktree", "add", "--quiet", "--no-checkout", "-b", "stray", stray);

      const eligibility = clone.catalogs.refreshAll([gone, kept, stray]);

      expect(Object.fromEntries(eligibility)).toEqual({ [gone]: "unrecorded", [kept]: "ok", [stray]: "unrecorded" });
    } finally {
      clone.close();
      other.close();
    }
  });

  it("takes a worktree another process recorded as recorded at the next read", () => {
    const clone = startedClone(1);
    try {
      const [worktree] = clone.worktrees as [string];
      expect(clone.catalogs.refresh(clone.main)).toBe("ok");
      const elsewhere = openRerailDatabase(clone.databasePath);
      try {
        recordCheckout(elsewhere, worktree, "person");
      } finally {
        elsewhere.$client.close();
      }
      const reads = registryReads();

      expect([...clone.catalogs.refreshAll([worktree]).values()]).toEqual(["ok"]);
      // Recorded already, so Git's registry is not asked for it.
      expect(registryReads() - reads).toBe(0);
    } finally {
      clone.close();
    }
  });
});
