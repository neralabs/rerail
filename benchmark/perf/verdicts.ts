// Edit-check reading and verdict scoring shared by the daemon slice's suites (worktrees.ts, realistic.ts).
//
// In 0.2.5+, `.rerail` stops caused by a budget, a queue wait past the deadline, or a repository-wide over-budget
// lockout (decision 0781) record `status = "completed"` with `budget-exceeded` coverage-gap failures in `failures_json`
// (and `audit_unlisted_failures`). Counting only `status = "completed"` hides those unchecked edits as successes; this
// module reads every check's failures and treats coverage gaps as unchecked edits (`verdicts-coverage-gap`,
// `verdicts-missing`, and `verdicts-over-hook-budget`).

import { existsSync } from "node:fs";
import { isAbsolute, join, relative } from "node:path";
import { DatabaseSync } from "node:sqlite";

import { type AuditFailure, isCoverageGap } from "../../src/engine/index.js";
import { HOOK_EDIT_CHECK_MS } from "../../src/runtime/index.js";

export interface Edit {
  worktree: string;
  /** Relative to the worktree. */
  path: string;
  preStart: number;
  postStart: number;
  postEnd: number;
  postMs: number;
  postOk: boolean;
}

export interface Check {
  workspaceRoot: string;
  paths: string[];
  started: number;
  finished: number | null;
  status: string;
  /** As code-rule.ts CodeRuleViolation stores them; `startLine` counts from 0. */
  violations: { ruleId?: string; path?: string; span?: { startLine?: number } }[];
  failures: AuditFailure[];
  /** Count from `audit_unlisted_failures`, when present. */
  unlistedFailures: number;
}

export interface VerdictSummary {
  /**
   * Per-edit verdict latency in ms from PostToolUse start. An edit with no clean verdict (`missing`) counts until
   * `until`, when the harness stopped waiting, so a lost check never reads faster than a slow one.
   */
  ms: number[];
  /** Per-edit timestamp when a clean completed check first finished (or PostToolUse end if later), else null. */
  checked: (number | null)[];
  /** Edits with no clean completed check (failed PostToolUse, unfinished, failed, interrupted, or coverage-gap). */
  missing: number;
  /** Edits whose check completed with a budget, queue-wait, or over-budget coverage gap. */
  coverageGap: number;
  /** Edits whose check was interrupted (e.g., session closed or worktree removed while queued). */
  interrupted: number;
  /** Edits that missed the hook edit-check budget (`HOOK_EDIT_CHECK_MS`), including any missing verdict. */
  overHookBudget: number;
  /** Edits with no own check begun before the next edit of the same file. */
  unmatched: number;
}

export function query<T>(databasePath: string, sql: string, ...params: (string | number)[]): T[] {
  if (!existsSync(databasePath)) return [];
  const database = new DatabaseSync(databasePath, { readOnly: true });
  try {
    return database.prepare(sql).all(...params) as T[];
  } finally {
    database.close();
  }
}

function parseJsonArray<T>(text: unknown, context: string): T[] {
  if (text === null || text === undefined) return [];
  if (typeof text !== "string") throw new Error(`${context}: expected JSON array text, got ${typeof text}`);
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch (error) {
    throw new Error(`${context}: unreadable JSON (${error instanceof Error ? error.message : String(error)})`, { cause: error });
  }
  if (!Array.isArray(parsed)) throw new Error(`${context}: expected JSON array`);
  return parsed as T[];
}

/** The edit checks (`ai-output` audits) begun at or after `since`, in order, with their violations and failures. */
export function editChecks(databasePath: string, since: number): Check[] {
  const rows = query<{
    audit_id: string;
    workspace_root: string;
    paths_json: string;
    started_at: number;
    finished_at: number | null;
    status: string;
    violations_json: string;
    failures_json: string;
  }>(
    databasePath,
    "SELECT audit_id, workspace_root, paths_json, started_at, finished_at, status, violations_json, failures_json FROM audits WHERE scope = 'ai-output' AND started_at >= ? ORDER BY started_at",
    since,
  );
  const violationPages = new Map<string, string[]>();
  const failurePages = new Map<string, string[]>();
  for (const page of query<{ audit_id: string; violations_json: string; failures_json: string }>(
    databasePath,
    "SELECT p.audit_id, p.violations_json, p.failures_json FROM audit_result_pages p JOIN audits a USING (audit_id) WHERE a.scope = 'ai-output' AND a.started_at >= ? ORDER BY p.page_index",
    since,
  )) {
    violationPages.set(page.audit_id, [...(violationPages.get(page.audit_id) ?? []), page.violations_json]);
    failurePages.set(page.audit_id, [...(failurePages.get(page.audit_id) ?? []), page.failures_json]);
  }
  const unlisted = new Map<string, number>();
  const hasUnlistedTable =
    query<{ name: string }>(databasePath, "SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'audit_unlisted_failures'").length > 0;
  if (hasUnlistedTable) {
    for (const row of query<{ audit_id: string; count: number }>(
      databasePath,
      "SELECT u.audit_id, u.count FROM audit_unlisted_failures u JOIN audits a USING (audit_id) WHERE a.scope = 'ai-output' AND a.started_at >= ?",
      since,
    )) {
      unlisted.set(row.audit_id, row.count);
    }
  }
  return rows.map((row) => ({
    workspaceRoot: row.workspace_root,
    paths: parseJsonArray<string>(row.paths_json, `audit ${row.audit_id} paths_json`),
    started: row.started_at,
    finished: row.finished_at,
    status: row.status,
    violations: [row.violations_json, ...(violationPages.get(row.audit_id) ?? [])].flatMap((json, index) =>
      parseJsonArray<Check["violations"][number]>(json, `audit ${row.audit_id} violations_json[${index}]`),
    ),
    failures: [row.failures_json, ...(failurePages.get(row.audit_id) ?? [])].flatMap((json, index) =>
      parseJsonArray<AuditFailure>(json, `audit ${row.audit_id} failures_json[${index}]`),
    ),
    unlistedFailures: unlisted.get(row.audit_id) ?? 0,
  }));
}

/** Whether `check` checked `edit`'s file. */
export function covers(check: Pick<Check, "workspaceRoot" | "paths">, edit: Pick<Edit, "worktree" | "path">): boolean {
  return check.workspaceRoot === edit.worktree && check.paths.some((path) => path === edit.path || path === join(edit.worktree, edit.path));
}

/** Whether `check` recorded any coverage gap (budget-exceeded, queue wait, over-budget lockout, or `blind: "budget"`). */
export function hasCoverageGap(check: Pick<Check, "failures">): boolean {
  return check.failures.some(isCoverageGap);
}

/** Whether `check` completed cleanly with no coverage gaps. */
export function isCleanCompleted(check: Pick<Check, "status" | "failures">): boolean {
  return check.status === "completed" && !hasCoverageGap(check);
}

/** The first coverage-gap failure message among `checks`, for diagnostic reporting. */
export function firstCoverageGapMessage(checks: readonly Check[]): string | undefined {
  for (const check of checks) {
    const gap = check.failures.find(isCoverageGap);
    if (gap !== undefined) return gap.message;
  }
  return undefined;
}

/**
 * Each edit's verdict as scripts/ship/waits.ts editVerdicts has it: its check (the first finished edit check of its
 * file begun after its PreToolUse and before the file's next edit), or its PostToolUse answer if that came later;
 * with no such check (unmatched: a later check took it), the answer. A check the daemon superseded (a newer edit of
 * the same file arrived while it was queued or running) hands the edit to the first non-superseded check of the file
 * begun after it, which checks the edit's content or a newer one. In ms from the PostToolUse's start.
 *
 * A check that ended `completed` with a coverage gap (`hasCoverageGap`: waited, deadline/memory kill, or over-budget
 * lockout) is NOT a clean verdict: it increments `coverageGap`, `missing`, and `overHookBudget`. A missing edit's latency
 * is `until` (the end of the drain) less its PostToolUse start, not the time its check was dropped.
 */
export function verdicts(edits: readonly Edit[], checks: readonly Check[], until: number, hookBudgetMs = HOOK_EDIT_CHECK_MS): VerdictSummary {
  const ms: number[] = [];
  const checked: (number | null)[] = [];
  let missing = 0;
  let coverageGap = 0;
  let interrupted = 0;
  let overHookBudget = 0;
  let unmatched = 0;
  edits.forEach((e, i) => {
    const next = edits.slice(i + 1).find((other) => other.worktree === e.worktree && other.path === e.path)?.preStart ?? Number.POSITIVE_INFINITY;
    const finished = checks.filter((c) => c.finished !== null && c.started >= e.preStart && covers(c, e));
    const cleanCompleted = finished.filter(isCleanCompleted);
    const own = finished.find((c) => c.started < next);
    const check = own?.status === "superseded" ? (finished.find((c) => c.started > own.started && c.status !== "superseded") ?? own) : own;
    const isGap = check !== undefined
      ? check.status === "completed" && hasCoverageGap(check)
      : cleanCompleted.length === 0 && finished.some((c) => c.status === "completed" && hasCoverageGap(c));
    const isInterrupted = check !== undefined
      ? check.status === "interrupted"
      : cleanCompleted.length === 0 && finished.some((c) => c.status === "interrupted");
    const isMissing = !e.postOk || cleanCompleted.length === 0 || (check !== undefined && !isCleanCompleted(check));
    if (isGap) coverageGap += 1;
    if (isInterrupted) interrupted += 1;
    if (isMissing) missing += 1;
    if (check === undefined) unmatched += 1;
    const answered = check === undefined || check.finished! <= e.postEnd ? e.postMs : check.finished! - e.postStart;
    const latencyMs = isMissing ? Math.max(answered, until - e.postStart) : answered;
    if (isMissing || latencyMs > hookBudgetMs) overHookBudget += 1;
    ms.push(latencyMs);
    checked.push(cleanCompleted.length === 0 ? null : Math.max(e.postEnd, Math.min(...cleanCompleted.map((c) => c.finished!))));
  });
  return { ms, checked, missing, coverageGap, interrupted, overHookBudget, unmatched };
}

/**
 * The (rule, path, line) findings the edit checks recorded, each once, as findingsHash lines: the path relative to its
 * worktree, its session's folder (`perf/s<k>/`) as `perf/s*` so the listing does not depend on how many sessions ran.
 * When `sessions > 0`, also checks whether every session's own listing matches session s0's.
 */
export function findingLines(
  checks: readonly Check[],
  worktrees: readonly string[],
  sessions: number,
): { lines: string[]; differs: string | null } {
  const bySession = new Map(Array.from({ length: sessions }, (_, k) => [`s${k}`, new Set<string>()]));
  const lines = new Set<string>();
  const worktreeSet = new Set(worktrees);
  for (const check of checks) {
    if (!worktreeSet.has(check.workspaceRoot)) continue;
    for (const v of check.violations) {
      const path = v.path === undefined ? "" : isAbsolute(v.path) ? relative(check.workspaceRoot, v.path) : v.path;
      const line = `${v.ruleId ?? ""}\t${path.replace(/^perf\/s\d+\//, "perf/s*/")}\t${v.span?.startLine ?? ""}`;
      lines.add(line);
      bySession.get(/^perf\/(s\d+)\//.exec(path)?.[1] ?? "")?.add(line);
    }
  }
  if (sessions <= 0) return { lines: [...lines], differs: null };
  const listings = [...bySession].map(([session, own]) => [session, [...own].sort().join("\n")] as const);
  const odd = listings.find(([, listing]) => listing !== listings[0]![1]);
  return { lines: [...lines], differs: odd === undefined ? null : `session ${odd[0]}'s findings differ from session ${listings[0]![0]}'s` };
}
