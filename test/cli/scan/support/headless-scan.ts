/**
 * What the headless scan's test files (test/cli/headless-scan.test.ts and test/cli/scan/headless-scan-*.test.ts) build
 * their cases from: a committed checkout with one rule, the scan over it, and the folders each case leaves, removed
 * after it.
 */
import { execFileSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterAll, afterEach, inject, vi } from "vitest";
import { runHeadlessScan, type ScanReport } from "../../../../src/cli/headless-scan.js";
import { loadNativeBinding } from "../../../../src/engine/index.js";
import { queryContentStore } from "../../../support/engine/content-store-query.js";
import { withExperiments } from "../../../support/environment/experiments.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";

const windowsStoreRoot = process.platform === "win32" ? inject("windowsStoreRoot") : undefined;
export const fixtureParent = windowsStoreRoot ?? tmpdir();
/** The folders a case made, removed after it. */
export const roots: string[] = [];

/** Sets up the calling test file as every file of the scan's cases runs: called once, at its top level. */
export function useScanSuite(): void {
  withExperiments("REMOTE_SINK");
  // Under 4-way CI shard contention, spawning git + scanning a checkout takes 2-8 s; a 5 s timeout aborts mid-scan while
  // afterEach deletes the folder, stalling later tests on the content store.
  vi.setConfig({ testTimeout: 120_000, hookTimeout: 60_000 });
  afterEach(() => {
    for (const root of roots.splice(0)) {
      loadNativeBinding().retireUpkeepUnder?.(root);
      // The Windows runner removes these fixtures after the workers close their SQLite handles.
      if (windowsStoreRoot === undefined) removeFolderSync(root);
    }
  });
  const suiteStore = process.env.RERAIL_CONTENT_STORE_PATH;
  afterAll(() => {
    if (suiteStore) loadNativeBinding().retireUpkeepUnder?.(dirname(suiteStore));
  });
}

export function git(cwd: string, ...args: string[]): string {
  return execFileSync("git", ["-c", "user.email=test@example.com", "-c", "user.name=Test", ...args], { cwd, encoding: "utf8" }).trim();
}

export function needle(id: string, code: string, mode = "steer"): unknown {
  return {
    format: "rerail.policy/v1", id, revision: 1, mode, description: `Keep ${code} out of Python files.`,
    scope: { include: ["**/*.py"], exclude: [] },
    clauses: [{ id: "needle", violation: { code, anchor: "witness.span", message: `No ${code}` }, forbid: { regex: { pattern: code, source: "file.content" } } }],
  };
}

export function mkdirPrivate(path: string, recursive = false): void {
  mkdirSync(path, { recursive, mode: 0o700 });
  if (process.platform !== "win32") chmodSync(path, 0o700);
}

export function writeRule(root: string, name: string, document: unknown): void {
  mkdirSync(join(root, ".rerail", "rules"), { recursive: true });
  writeFileSync(join(root, ".rerail", "rules", name), JSON.stringify(document));
}

/** A committed checkout on `main` with one NEEDLE rule and `a.py`, which breaks it on line 2. */
export function checkout(): string {
  const root = realpathSync.native(mkdtempSync(join(fixtureParent, "rhs-")));
  roots.push(root, `${root}-home`);
  git(root, "init", "--quiet", "--initial-branch=main");
  writeRule(root, "needle.json", needle("needle", "NEEDLE"));
  writeFileSync(join(root, "a.py"), "a = 1\n  x = NEEDLE\n");
  git(root, "add", "a.py", ".rerail/rules/needle.json");
  git(root, "commit", "--quiet", "-m", "seed");
  return root;
}

export const scan = (repo: string, options: Partial<Parameters<typeof runHeadlessScan>[0]> = {}): Promise<ScanReport> =>
  runHeadlessScan({ repo, scope: "repository", packs: [], version: "0.0.0-test", databasePath: join(`${repo}-home`, "rerail.sqlite"), ...options });

export const directoryOwnerCount = (store: string): number | undefined =>
  queryContentStore<{ count: number }>(store, "SELECT count(*) AS count FROM analysis_scope_workspace_snapshot")[0]?.count;
