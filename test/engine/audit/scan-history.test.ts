import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, realpathSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { FindingSources, recordScanFindings, sourceSpanOf } from "../../../src/engine/audit/scan-history.js";
import type { CodeRuleViolation } from "../../../src/engine/code-rule/code-rule.js";
import { openRerailDatabase } from "../../../src/engine/index.js";
import { BUSY_TIMEOUT_MS } from "../../../src/engine/storage/database.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { createFileBeforeStateBasedHistory } from "../../support/storage/schema-before-state-based-history.js";

describe("sourceSpanOf", () => {
  it("counts columns in bytes and lines from 1, as a scan reports them", () => {
    const text = Buffer.from("# é\nx = 1\n  run(é)\n");
    const span = sourceSpanOf(text, { line: 3, column: 3 }, { line: 3, column: 10 });
    expect(span).toEqual({ startByte: 13, endByte: 20, startLine: 2, startColumn: 2, endLine: 2, endColumn: 9 });
    expect(text.subarray(span!.startByte, span!.endByte).toString()).toBe("run(é)");
    expect(sourceSpanOf(text, { line: 5, column: 1 }, { line: 5, column: 2 })).toBeUndefined();
  });
});

const roots: string[] = [];
afterEach(() => {
  for (const root of roots.splice(0)) removeFolderSync(root);
});

/** A Git checkout, and where its Rerail home's database goes. */
function checkout(): { root: string; databasePath: string } {
  const root = realpathSync.native(mkdtempSync(join(tmpdir(), "scan-history-")));
  roots.push(root);
  execFileSync("git", ["init", "--quiet", root]);
  return { root, databasePath: join(root, "rerail.sqlite") };
}

/** A finding on line `line` (0-based) of `a.py`. */
function violation(id: string, line: number): CodeRuleViolation {
  return {
    id, ruleId: "calls", clauseId: "C", code: "call", mode: "log", message: "call", path: "a.py",
    span: { startByte: 4 * line, endByte: 4 * line + 3, startLine: line, startColumn: 0, endLine: line, endColumn: 3 }, captures: {}, variables: {},
  };
}

/** A completed scan of `root` with the home's rules: one finding the branch introduced, one with no comparison. */
function scan(root: string, report: { status?: string; rulesSource?: { kind: string } | null; mergeBase?: { status: string } | null } = {}) {
  const audit = { workspaceRoot: root, scope: "touched-files" as const, mode: "log" as const, revision: 0, catalogRevision: null, ruleRevisions: [], paths: ["a.py"] };
  const introduced = { fingerprint: "f-introduced", introduced: true }, unknown = { fingerprint: "f-unknown" };
  const sources = new FindingSources();
  sources.remember(introduced, { audit, violation: violation("v1", 0) });
  sources.remember(unknown, { audit, violation: violation("v2", 1) });
  return {
    report: { status: "completed", rulesSource: { kind: "home" }, mergeBase: { status: "completed" }, ...report, violations: [introduced, unknown] },
    sources,
  };
}

describe("recordScanFindings", () => {
  it("records each audit of a scan as one the repository owns, a finding with no comparison as the merge base's", async () => {
    const { root, databasePath } = checkout();
    setUpTestRepository(root, {}, databasePath);
    const { report, sources } = scan(root);
    expect(await recordScanFindings(report, sources, databasePath, "state", "scan-1")).toBe(1);
    const database = openRerailDatabase(databasePath);
    try {
      expect(database.$client.prepare(`SELECT audit.origin, audit.session_id AS session, fact.fingerprint, fact.at_merge_base AS atMergeBase
        FROM audit_violations fact JOIN audits audit USING (audit_id) ORDER BY fact.ordinal`).all()).toEqual([
        { origin: "state", session: null, fingerprint: "f-introduced", atMergeBase: 0 },
        { origin: "state", session: null, fingerprint: "f-unknown", atMergeBase: 1 },
      ]);
    } finally {
      database.$client.close();
    }
  });

  // None of these opens the file: there is none.
  it.each([
    ["one that did not complete", { status: "failed" }],
    ["one whose comparison with the merge base failed", { mergeBase: { status: "failed" } }],
    ["one of other rules than the home's", { rulesSource: { kind: "ref" } }],
  ])("records nothing of %s", async (_, change) => {
    const { root, databasePath } = checkout();
    const { report, sources } = scan(root, change);
    expect(await recordScanFindings(report, sources, databasePath, "scan", "scan-1")).toBe(0);
  });

  it("records nothing of findings the scan put no source for", async () => {
    const { root, databasePath } = checkout();
    const { report } = scan(root);
    expect(await recordScanFindings(report, new FindingSources(), databasePath, "scan", "scan-1")).toBe(0);
  });

  it("records nothing in a file never set up, or for a checkout Rerail has no record of", async () => {
    const { root, databasePath } = checkout();
    writeFileSync(databasePath, "");
    const { report, sources } = scan(root);
    expect(await recordScanFindings(report, sources, databasePath, "scan", "scan-1")).toBe(0);
    // Untouched: no connection that writes was opened, which would have set its journal mode.
    expect(statSync(databasePath).size).toBe(0);
    expect(existsSync(`${databasePath}-wal`)).toBe(false);
    removeFolderSync(databasePath);
    openRerailDatabase(databasePath).$client.close();
    expect(await recordScanFindings(report, sources, databasePath, "scan", "scan-1")).toBe(0);
    const database = openRerailDatabase(databasePath);
    try {
      expect(database.$client.prepare("SELECT count(*) FROM audits").pluck().get()).toBe(0);
    } finally {
      database.$client.close();
    }
  });

  // The lock wait's worker never keeps a process alive: `rerail scan` and the daemon's scan at a session's end must not
  // end, or wait on, before the record is made or reported.
  it("throws, recording nothing, once another holds the write lock past what a record may wait", async () => {
    const { root, databasePath } = checkout();
    setUpTestRepository(root, {}, databasePath);
    const holder = new Database(databasePath);
    holder.exec("BEGIN IMMEDIATE");
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "performance"] });
    vi.spyOn(process.stderr, "write").mockReturnValue(true);
    try {
      const { report, sources } = scan(root);
      const recorded = expect(recordScanFindings(report, sources, databasePath, "scan", "scan-1")).rejects.toThrow(/1 of 1 audits were not written/u);
      await vi.advanceTimersByTimeAsync(BUSY_TIMEOUT_MS);
      await recorded;
    } finally {
      vi.useRealTimers();
      vi.restoreAllMocks();
      holder.exec("ROLLBACK");
      holder.close();
    }
    const database = openRerailDatabase(databasePath);
    try {
      expect(database.$client.prepare("SELECT count(*) FROM audits").pluck().get()).toBe(0);
    } finally {
      database.$client.close();
    }
  });

  it("changes nothing in a file an earlier build left, which the daemon's start upgrades", async () => {
    const { root, databasePath } = checkout();
    createFileBeforeStateBasedHistory(databasePath).close();
    const before = statSync(databasePath).mtimeMs;
    const { report, sources } = scan(root);
    await expect(recordScanFindings(report, sources, databasePath, "scan", "scan-1")).rejects.toThrow(/state-based-history/u);
    expect(statSync(databasePath).mtimeMs).toBe(before);
  });
});
