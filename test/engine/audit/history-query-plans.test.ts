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
// a large one. The same plans must hold on a file that has statistics, as one would after a person's `ANALYZE` or a
// `PRAGMA optimize`: there SQLite would plan otherwise but for the reads' `INDEXED BY` hints, so each read also runs
// on the fixture with the statistics of that million-finding file.

const directories: string[] = [];
afterEach(async () => {
  await Promise.all(directories.splice(0).map(path => removeFolder(path)));
});

const violation = (id: string, ruleId: string, path: string) => ({
  id, ruleId, clauseId: "clause", code: "forbidden-call", mode: "steer" as const, message: "forbidden call", path, captures: {}, variables: {},
});

/**
 * `sqlite_stat1` of the million-finding file (132,000 audits) when its reads were measured: `PRAGMA optimize` ran on
 * `main`'s schema, and the upgrade to decision 0801's left the statistics as they were, so `audit_violations_ties` has
 * none and `audit_violations_place` those of its narrower `main` form. Its table, index and statistics.
 */
const MILLION_FINDINGS_STATISTICS: ReadonlyArray<readonly [string, string, string]> = [
  ["audit_claimants", "audit_claimants_session", "105688 34 1"],
  ["audit_claimants", "sqlite_autoindex_audit_claimants_1", "105688 1 1 1"],
  ["audit_rule_set_rules", "sqlite_autoindex_audit_rule_set_rules_1", "3200 265 1"],
  ["audit_rule_set_uses", "audit_rule_set_uses_session_started", "98125 57 1 1"],
  ["audit_rule_set_uses", "audit_rule_set_uses_started", "98125 1 1"],
  ["audit_rule_set_uses", "sqlite_autoindex_audit_rule_set_uses_1", "98125 1"],
  ["audit_rule_sets", "audit_rule_sets_rule_revisions_json_unique", "12 1"],
  ["audit_violations", "audit_violations_audit_key", "1047810 9 1 1"],
  ["audit_violations", "audit_violations_place", "1047810 1852 265 6 1 1 1 1"],
  ["audit_violations", "audit_violations_repository_started", "313019 1852 9"],
  ["audit_violations", "audit_violations_rule_started", "1047810 1852 1"],
  ["audit_violations", "audit_violations_session_started", "1047810 371 9"],
  ["audit_violations", "audit_violations_started", "1047810 10"],
  ["audit_violations", "sqlite_autoindex_audit_violations_1", "1047810 9 1"],
  ["audits", "audits_mode", "132000 1852"],
  ["audits", "audits_repository_started", "39460 1852 1 1"],
  ["audits", "audits_rule_provenance", "132000 1852"],
  ["audits", "audits_scope", "132000 1852"],
  ["audits", "audits_session_started", "132000 57 1 1"],
  ["audits", "audits_status", "132000 1852"],
  ["audits", "sqlite_autoindex_audits_1", "132000 1"],
  ["repositories", "sqlite_autoindex_repositories_1", "3 1"],
];

/** A store with findings of two rules, in two sessions and two checkouts; with `statistics`, those of the large file. */
async function seeded(statistics: boolean): Promise<string> {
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
  if (statistics) {
    const file = new Database(path);
    try {
      file.exec("ANALYZE; DELETE FROM sqlite_stat1");
      const insert = file.prepare("INSERT INTO sqlite_stat1 (tbl, idx, stat) VALUES (?, ?, ?)");
      for (const row of MILLION_FINDINGS_STATISTICS) insert.run(...row);
    } finally {
      file.close();
    }
  }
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

describe.each([["without planner statistics", false], ["with a large file's planner statistics", true]])("the history's reads keep their indexes, %s", (_statistics, statistics) => {
  // Each step names the table's alias in the statement and the index it reads through, and whether that index covers
  // the read; not how SQLite searches the index, which statistics change (a skip-scan over `rule_id`, say).
  const covering = (alias: string, index: string) => `${alias} USING COVERING INDEX ${index}`;
  const through = (alias: string, index: string) => `${alias} USING INDEX ${index}`;
  const place = (alias: string) => covering(alias, "audit_violations_place");
  const ties = through("tied", "audit_violations_ties");
  const placeProbe = (alias: string) => through(alias, "audit_violations_place");
  it.each<[string, (reader: SqliteAuditReader) => unknown, string[]]>([
    ["a rule's figures, all time", reader => reader.ruleActivity(0), [place("found"), place("own"), ties]],
    ["a rule's figures in one checkout", reader => reader.ruleActivity(0, undefined, "/one"), [place("found"), place("own"), ties]],
    ["the sessions with violations", reader => reader.sessionsWithViolations(0), [
      through("violation", "audit_violations_session_started"), through("violation", "audit_violations_ties"),
    ]],
    ["the history's first page", reader => reader.listViolationHistory({ since: 0, limit: 50 }), [
      through("shown", "audit_violations_started"), placeProbe("better"), placeProbe("member"),
    ]],
    ["one rule's history", reader => reader.listViolationHistory({ since: 0, limit: 50, ruleId: "rule-a" }), [
      through("shown", "audit_violations_rule_started"), placeProbe("member"),
    ]],
    ["one session's history", reader => reader.listViolationHistory({ since: 0, limit: 50, sessionId: "session-a" }), [
      through("shown", "audit_violations_session_started"), placeProbe("member"),
    ]],
  ])("%s", async (_name, read, steps) => {
    const plans = plansOf(await seeded(statistics), read);
    expect(plans.length).toBeGreaterThan(0);
    const planned = plans.flatMap(plan => plan.split("; "));
    for (const step of steps) {
      const match = new RegExp(`^(SEARCH|SCAN) ${step}( |$)`, "u");
      expect(planned.some(each => match.test(each)), `${step} in\n${planned.join("\n")}`).toBe(true);
    }
  });
});
