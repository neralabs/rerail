import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { afterEach, describe, expect, it } from "vitest";

import { removeFolderSync } from "../support/platform/remove-folder.js";

import {
  type Check,
  type Edit,
  editChecks,
  firstCoverageGapMessage,
  hasCoverageGap,
  isCleanCompleted,
  verdicts,
} from "../../benchmark/perf/verdicts.js";
import type { AuditFailure } from "../../src/engine/index.js";
import { HOOK_EDIT_CHECK_MS } from "../../src/runtime/index.js";

const WORKTREE = "/tmp/wt/w0";
/** When the harness stopped waiting for checks: 45 s after the default edit's PostToolUse began. */
const DRAINED = 46_010;

function makeEdit(overrides: Partial<Edit> = {}): Edit {
  return {
    worktree: WORKTREE,
    path: "perf/s0/m0.py",
    preStart: 1_000,
    postStart: 1_010,
    postEnd: 1_100,
    postMs: 90,
    postOk: true,
    ...overrides,
  };
}

function makeCheck(overrides: Partial<Check> = {}): Check {
  return {
    workspaceRoot: WORKTREE,
    paths: ["perf/s0/m0.py"],
    started: 1_020,
    finished: 1_200,
    status: "completed",
    violations: [],
    failures: [],
    unlistedFailures: 0,
    ...overrides,
  };
}

const RERAIL_BUDGET_GAP: AuditFailure = {
  ruleId: "python/bandit-b307-eval",
  clauseId: "run",
  code: "budget-exceeded",
  message: "Not checked: the .rerail run waited 300 s for its turn behind 4 other .rerail runs and did not start.",
  stage: "evaluate",
};

describe("benchmark/perf/verdicts", () => {
  const dirs: string[] = [];

  afterEach(() => {
    for (const dir of dirs.splice(0)) removeFolderSync(dir);
  });

  it("treats .rerail budget/wait/over-budget coverage gaps as NOT clean completed", () => {
    const clean = makeCheck();
    expect(hasCoverageGap(clean)).toBe(false);
    expect(isCleanCompleted(clean)).toBe(true);

    const gap = makeCheck({ status: "completed", failures: [RERAIL_BUDGET_GAP] });
    expect(hasCoverageGap(gap)).toBe(true);
    expect(isCleanCompleted(gap)).toBe(false);
    expect(firstCoverageGapMessage([clean, gap])).toContain("waited 300 s");

    const blind = makeCheck({
      status: "completed",
      failures: [{ clauseId: "file", code: "budget-exceeded", message: "blind", path: "perf/s0/m0.py", blind: "budget" }],
    });
    expect(hasCoverageGap(blind)).toBe(true);
    expect(isCleanCompleted(blind)).toBe(false);

    // Unlisted failures alone may be ordinary non-gap failures past the 20-item list cap; keep as diagnostic only.
    const unlisted = makeCheck({ status: "completed", unlistedFailures: 3 });
    expect(hasCoverageGap(unlisted)).toBe(false);
    expect(isCleanCompleted(unlisted)).toBe(true);
    expect(firstCoverageGapMessage([unlisted])).toBeUndefined();
  });

  it("passes fast clean edits within HOOK_EDIT_CHECK_MS", () => {
    const edit = makeEdit({ postStart: 1_010, postEnd: 1_100, postMs: 90 });
    const check = makeCheck({ started: 1_020, finished: 1_250 });
    const summary = verdicts([edit], [check], DRAINED, HOOK_EDIT_CHECK_MS);
    expect(summary.missing).toBe(0);
    expect(summary.coverageGap).toBe(0);
    expect(summary.interrupted).toBe(0);
    expect(summary.overHookBudget).toBe(0);
    expect(summary.ms).toEqual([240]);
    expect(summary.checked).toEqual([1_250]);
  });

  it("counts slow clean checks exceeding HOOK_EDIT_CHECK_MS as overHookBudget", () => {
    const edit = makeEdit({ postStart: 1_010, postEnd: 2_010, postMs: 1_000 });
    const check = makeCheck({ started: 1_020, finished: 31_010 });
    const summary = verdicts([edit], [check], DRAINED, HOOK_EDIT_CHECK_MS);
    expect(summary.missing).toBe(0);
    expect(summary.coverageGap).toBe(0);
    expect(summary.interrupted).toBe(0);
    expect(summary.overHookBudget).toBe(1);
    expect(summary.ms).toEqual([30_000]);
  });

  it("flags completed checks with coverage gaps as coverageGap, missing, and overHookBudget", () => {
    const edit = makeEdit();
    const check = makeCheck({ status: "completed", finished: 1_150, failures: [RERAIL_BUDGET_GAP] });
    const summary = verdicts([edit], [check], DRAINED, HOOK_EDIT_CHECK_MS);
    expect(summary.coverageGap).toBe(1);
    expect(summary.missing).toBe(1);
    expect(summary.overHookBudget).toBe(1);
    expect(summary.interrupted).toBe(0);
    expect(summary.checked).toEqual([null]);
    // Dropped at 140 ms, but never checked: counts to the end of the drain.
    expect(summary.ms).toEqual([45_000]);
  });

  it("flags checks interrupted by session close or worktree removal", () => {
    const edit = makeEdit();
    const check = makeCheck({ status: "interrupted", finished: 1_300 });
    const summary = verdicts([edit], [check], DRAINED, HOOK_EDIT_CHECK_MS);
    expect(summary.interrupted).toBe(1);
    expect(summary.missing).toBe(1);
    expect(summary.coverageGap).toBe(0);
    expect(summary.overHookBudget).toBe(1);
    expect(summary.checked).toEqual([null]);
    expect(summary.ms).toEqual([45_000]);
  });

  it("follows superseded checks to the next non-superseded check", () => {
    const edit0 = makeEdit({ preStart: 1_000, postStart: 1_010, postEnd: 1_050, postMs: 40 });
    const edit1 = makeEdit({ preStart: 1_100, postStart: 1_110, postEnd: 1_150, postMs: 40 });
    const superseded = makeCheck({ started: 1_020, finished: 1_120, status: "superseded" });
    const clean = makeCheck({ started: 1_125, finished: 1_300, status: "completed" });
    const summary = verdicts([edit0, edit1], [superseded, clean], DRAINED, HOOK_EDIT_CHECK_MS);
    expect(summary.missing).toBe(0);
    expect(summary.coverageGap).toBe(0);
    expect(summary.overHookBudget).toBe(0);
    expect(summary.ms).toEqual([290, 190]);
  });

  it("reads failures_json, audit_result_pages.failures_json, and audit_unlisted_failures from SQLite", () => {
    const dir = mkdtempSync(join(tmpdir(), "perf-verdicts-"));
    dirs.push(dir);
    const dbPath = join(dir, "rerail.sqlite");
    const db = new DatabaseSync(dbPath);
    db.exec(`
      CREATE TABLE audits (
        audit_id TEXT PRIMARY KEY,
        workspace_root TEXT NOT NULL,
        scope TEXT NOT NULL,
        paths_json TEXT NOT NULL,
        started_at INTEGER NOT NULL,
        finished_at INTEGER,
        status TEXT NOT NULL,
        violations_json TEXT NOT NULL,
        failures_json TEXT NOT NULL
      );
      CREATE TABLE audit_result_pages (
        audit_id TEXT NOT NULL,
        page_index INTEGER NOT NULL,
        violations_json TEXT NOT NULL,
        failures_json TEXT NOT NULL
      );
      CREATE TABLE audit_unlisted_failures (
        audit_id TEXT PRIMARY KEY,
        count INTEGER NOT NULL
      );
    `);
    db.prepare(
      "INSERT INTO audits VALUES (?, ?, 'ai-output', ?, ?, ?, 'completed', '[]', ?)",
    ).run("a1", WORKTREE, JSON.stringify(["perf/s0/m0.py"]), 1_020, 1_200, JSON.stringify([RERAIL_BUDGET_GAP]));
    db.prepare(
      "INSERT INTO audits VALUES (?, ?, 'ai-output', ?, ?, ?, 'completed', '[]', '[]')",
    ).run("a2", WORKTREE, JSON.stringify(["perf/s0/m1.py"]), 1_050, 1_250);
    db.prepare("INSERT INTO audit_unlisted_failures VALUES ('a2', 2)").run();
    db.close();

    const loaded = editChecks(dbPath, 1_000);
    expect(loaded).toHaveLength(2);
    expect(hasCoverageGap(loaded[0]!)).toBe(true);
    expect(loaded[0]!.failures).toHaveLength(1);
    expect(hasCoverageGap(loaded[1]!)).toBe(false);
    expect(loaded[1]!.unlistedFailures).toBe(2);
  });

  it("throws with audit_id on unreadable or non-array failures_json instead of scoring as clean", () => {
    const dir = mkdtempSync(join(tmpdir(), "perf-verdicts-bad-"));
    dirs.push(dir);
    const dbPath = join(dir, "rerail.sqlite");
    const db = new DatabaseSync(dbPath);
    db.exec(`
      CREATE TABLE audits (
        audit_id TEXT PRIMARY KEY,
        workspace_root TEXT NOT NULL,
        scope TEXT NOT NULL,
        paths_json TEXT NOT NULL,
        started_at INTEGER NOT NULL,
        finished_at INTEGER,
        status TEXT NOT NULL,
        violations_json TEXT NOT NULL,
        failures_json TEXT NOT NULL
      );
      CREATE TABLE audit_result_pages (
        audit_id TEXT NOT NULL,
        page_index INTEGER NOT NULL,
        violations_json TEXT NOT NULL,
        failures_json TEXT NOT NULL
      );
    `);
    db.prepare(
      "INSERT INTO audits VALUES (?, ?, 'ai-output', ?, ?, ?, 'completed', '[]', ?)",
    ).run("audit-corrupt-1", WORKTREE, JSON.stringify(["perf/s0/m0.py"]), 1_020, 1_200, "{not-valid-json");
    db.close();

    expect(() => editChecks(dbPath, 1_000)).toThrow(/audit-corrupt-1/);
  });
});
