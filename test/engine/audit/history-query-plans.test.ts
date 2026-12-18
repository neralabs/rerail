import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { SqliteAuditReader, SqliteAuditStore } from "../../../src/engine/audit/audit-store.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

// Decision 0801, item 6: each read a dashboard page waits on keeps the plan it was measured with (PR 1744, on a database
// of a million findings), so a lost index or a changed plan fails a test instead of slowing a page. The fixture has no
// planner statistics, as Rerail's files have none (it never runs `ANALYZE`): SQLite then plans a small file as it plans
// a large one.

const directories: string[] = [];
afterEach(async () => {
  await Promise.all(directories.splice(0).map(path => removeFolder(path)));
});

const violation = (id: string, ruleId: string, path: string) => ({
  id, ruleId, clauseId: "clause", code: "forbidden-call", mode: "steer" as const, message: "forbidden call", path, captures: {}, variables: {},
});

/** A store with findings of two rules, in two sessions and two checkouts. */
async function seeded(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-history-plans-"));
  directories.push(root);
  const path = join(root, ".rerail", "rerail.sqlite");
  const store = new SqliteAuditStore(path);
  for (const [index, sessionId] of ["session-a", "session-b"].entries()) {
    for (const workspaceRoot of ["/one", "/two"]) {
      const auditId = store.start({
        sessionId, workspaceRoot, scope: "touched-files", mode: "steer", revision: index, catalogRevision: null, ruleRevisions: [], paths: ["a.ts"],
      });
      store.finish(auditId, { status: "completed", violations: [violation(`${sessionId}-a`, "rule-a", "a.ts"), violation(`${sessionId}-b`, "rule-b", "b.ts")] });
    }
  }
  store.close();
  return path;
}

/** The query plan of each statement `read` runs that reads `audit_violations`, one string of its steps each. */
function plansOf(path: string, read: (reader: SqliteAuditReader) => unknown): string[] {
  const reader = new SqliteAuditReader(path);
  const probe = new Database(path, { readonly: true });
  const prototype = Object.getPrototypeOf(probe.prepare("SELECT 1")) as Database.Statement;
  const reads = [vi.spyOn(prototype, "all"), vi.spyOn(prototype, "get")];
  let statements: Array<{ source: string; params: unknown[] }> = [];
  try {
    read(reader);
    statements = reads.flatMap(spy => spy.mock.contexts.map((statement, index) => ({
      source: (statement as Database.Statement).source, params: spy.mock.calls[index]!,
    }))).filter(statement => statement.source.includes("audit_violations"));
  } finally {
    for (const spy of reads) spy.mockRestore();
    reader.close();
  }
  try {
    return statements.map(({ source, params }) => (probe.prepare(`EXPLAIN QUERY PLAN ${source}`).all(...params) as Array<{ detail: string }>)
      .map(step => step.detail).join("; "));
  } finally {
    probe.close();
  }
}

describe("the history's reads keep their indexes", () => {
  // Each step names the table's alias in the statement and the index it reads through.
  const place = (alias: string) => `SEARCH ${alias} USING COVERING INDEX audit_violations_place (rule_id>?)`;
  const ties = "SEARCH tied USING INDEX audit_violations_ties (rule_id>?)";
  const placeProbe = (alias: string) => `SEARCH ${alias} USING INDEX audit_violations_place (rule_id=? AND workspace_root=? AND violation_key=? AND started_at>?)`;
  it.each<[string, (reader: SqliteAuditReader) => unknown, string[]]>([
    ["a rule's figures, all time", reader => reader.ruleActivity(0), [place("found"), place("own"), ties]],
    ["a rule's figures in one checkout", reader => reader.ruleActivity(0, undefined, "/one"), [place("found"), place("own"), ties]],
    ["the sessions with violations", reader => reader.sessionsWithViolations(0), [
      "SEARCH violation USING INDEX audit_violations_session_started (session_id>?)", "SCAN violation USING INDEX audit_violations_ties",
    ]],
    ["the history's first page", reader => reader.listViolationHistory({ since: 0, limit: 50 }), [
      "SEARCH shown USING INDEX audit_violations_started (started_at>?)", placeProbe("better"), placeProbe("member"),
    ]],
    ["one rule's history", reader => reader.listViolationHistory({ since: 0, limit: 50, ruleId: "rule-a" }), [
      "SEARCH shown USING INDEX audit_violations_rule_started (rule_id=? AND started_at>?)", placeProbe("member"),
    ]],
    ["one session's history", reader => reader.listViolationHistory({ since: 0, limit: 50, sessionId: "session-a" }), [
      "SEARCH shown USING INDEX audit_violations_session_started", placeProbe("member"),
    ]],
  ])("%s", async (_name, read, steps) => {
    const plans = plansOf(await seeded(), read);
    expect(plans.length).toBeGreaterThan(0);
    for (const step of steps) expect(plans.some(plan => plan.includes(step)), `${step} in\n${plans.join("\n")}`).toBe(true);
  });
});
