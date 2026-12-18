import { mkdir, mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { SqliteAuditReader, SqliteAuditStore, type RuleActivityTotals, type ViolationHistoryQuery } from "../../../src/engine/audit/audit-store.js";
import type { AuditInput } from "../../../src/engine/audit/audit.js";
import type { CodeRuleViolation } from "../../../src/engine/code-rule/code-rule.js";
import { openRerailDatabase, resetRepositoryHistory, type RerailDatabase } from "../../../src/engine/storage/database.js";
import { RERAIL_BASELINE_SCHEMA_VERSION, RERAIL_MIGRATIONS, type Migration } from "../../../src/engine/storage/migrations.js";
import { RERAIL_BASELINE_SCHEMA_STATEMENTS } from "../../../src/engine/storage/baseline-schema.js";
import { SqliteSessionReader, SqliteSessionStore } from "../../../src/runtime/index.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { createFileBeforeStateBasedHistory } from "../../support/storage/schema-before-state-based-history.js";

const temporaryDirectories: string[] = [];

afterEach(async () => {
  await Promise.all(temporaryDirectories.splice(0).map(path => removeFolder(path)));
});

async function temporaryDatabase(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-audit-history-"));
  temporaryDirectories.push(root);
  const path = join(root, "home", "rerail.sqlite");
  await mkdir(dirname(path), { recursive: true });
  return path;
}

/** The stderr lines an open wrote that name a damaged row, without the upgrade's opening line. */
function damagedRowLines(stderr: { mock: { calls: unknown[][] } }): string[] {
  return stderr.mock.calls.map(([chunk]) => String(chunk)).filter(line => !line.startsWith("rerail: upgrading "));
}

/** Opens the file at `path` as a writer, with the lines the open wrote on this thread's stderr that name a damaged row. */
function openSaying(path: string): { database: RerailDatabase; said: string[] } {
  const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
  try {
    const database = openRerailDatabase(path);
    return { database, said: damagedRowLines(stderr) };
  } finally {
    stderr.mockRestore();
  }
}

/**
 * The lines an open of `path` wrote on this thread's stderr that name a damaged row, when a step right after this
 * build's `step` failed it. Failing there, it skips the later steps and the DDL, which a second whole upgrade would add
 * to the case's time.
 */
function saidByFailedOpen(path: string, step: string): string[] {
  const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
  try {
    const after = RERAIL_MIGRATIONS.findIndex(migration => migration.id === step) + 1;
    expect(after).toBeGreaterThan(0);
    const fails: Migration = { id: "a-later-step-fails", up() { throw new Error("a later step failed"); } };
    const migrations = [...RERAIL_MIGRATIONS.slice(0, after), fails, ...RERAIL_MIGRATIONS.slice(after)];
    expect(() => openRerailDatabase(path, { migrations })).toThrow("a later step failed");
    return damagedRowLines(stderr);
  } finally {
    stderr.mockRestore();
  }
}

/**
 * The limit of each damaged-row case, which upgrades a file and compares it with the oracle: 2 to 3.5 s on a Linux lab
 * host, and 5.8 s on one whose load reached 16, past vitest's 5 s default. Windows gives every case this limit.
 */
const UPGRADE_CASE_MS = 30_000;

/** The SQL for `column`'s text cut short by 2 characters, as a power cut or another program's write can leave it. */
const cutShort = (column: string): string => `substr(${column}, 1, length(${column}) - 2)`;

/** Sets `column` of the rows `where` names to the SQL `value`, with the CHECKs off for that one write, as damage writes it. */
function damage(client: Database.Database, { table, column, value, where }: { table: string; column: string; value: string; where: string }): void {
  client.pragma("ignore_check_constraints = ON");
  try {
    client.prepare(`UPDATE ${table} SET ${column} = ${value} WHERE ${where}`).run();
  } finally {
    client.pragma("ignore_check_constraints = OFF");
  }
}

/*
 * The oracle: history read straight from `audits`, the way it was before the recorded facts. A change's findings are
 * history; a scan's only where the scan's branch introduced them (`atMergeBase` false), and never a session's. Every
 * answer the facts give must equal it, however the audits were written and changed since.
 */
const KEY = (value: string): string => `coalesce(json_extract(${value}, '$.clauseId'), '') || char(31)
  || coalesce(json_extract(${value}, '$.path'), '') || char(31)
  || coalesce(json_extract(${value}, '$.span'), '') || char(31)
  || coalesce(json_extract(${value}, '$.code'), '')`;

/** The agent was not told: the audit ran in Log mode, or the violation's rule was in Log mode. */
const LOGGED = "(audit.mode = 'log' OR json_extract(violation.value, '$.mode') = 'log')";

/** An audit of a change: an agent's, Rerail's, or one recorded before decision 0801 (`CHANGE_ORIGINS`). */
const CHANGE = "audit.origin IN ('ongoing', 'agent', 'rerail')";

/** A finding a scan's branch introduced: the merge base holds no violation of its fingerprint. */
const INTRODUCED = "(audit.origin IN ('state', 'scan') AND json_extract(violation.value, '$.atMergeBase') = 0)";

/** A repository's audits: its sessions', and its own, which name no session (`AuditOwner`). */
const scopeSql = (repositories: readonly string[] | undefined): string => {
  if (repositories === undefined) return "1 = 1";
  const ids = repositories.map(id => `'${id}'`).join(", ");
  return `(audit.session_id IN (SELECT session_id FROM sessions WHERE repository_id IN (${ids}))
    OR (audit.session_id IS NULL AND audit.repository_id IN (${ids})))`;
};

/** A session of one of `repositories`, or any session without them. */
const sessionScopeSql = (repositories: readonly string[] | undefined, column: string): string => (repositories === undefined ? "1 = 1"
  : `${column} IN (SELECT session_id FROM sessions WHERE repository_id IN (${repositories.map(id => `'${id}'`).join(", ")}))`);

/** The sessions of the oracle's rows of changes: each own audit's, and each claimant of a tie that is a session of `repositories`. */
const sessionsOf = (rows: readonly HistoryRow[], repositories: readonly string[] | undefined): Set<string> => new Set(rows.filter(row => row.change).flatMap(row => (
  row.sessionId !== null ? [row.sessionId]
    : row.claimedBy!.filter(id => repositories === undefined || repositories.includes(SESSIONS.find(([session]) => session === id)![1])))));

/**
 * A violation is a rule broken at one place in one file in one checkout (decision 0793): `findings` holds one row for
 * each audit, rule and key, as `audit_violations` does, and a violation is each (rule, checkout, key) of them, Log only
 * when every finding of it in range was. A rule's sessions are its findings' sessions and the claimants of its ties.
 * Unattributed findings count for nothing but `unattributedViolations`, each violation once, and none an agent's audit
 * found in range.
 */
function oracleActivity(client: Database.Database, since: number, repositories?: readonly string[]): Map<string, RuleActivityTotals> {
  const rows = client.prepare(`
    WITH in_range AS (SELECT audit_id, session_id, started_at, mode, origin, violations_json, rule_revisions_json, attribution, workspace_root
      FROM audits audit WHERE started_at >= ? AND ${scopeSql(repositories)}),
    copies AS (
      SELECT json_extract(violation.value, '$.ruleId') AS ruleId, audit.workspace_root || char(30) || ${KEY("violation.value")} AS place,
        audit.audit_id AS auditId, audit.session_id AS sessionId, audit.started_at AS startedAt, audit.attribution AS attribution,
        ${CHANGE} AS change, ${INTRODUCED} AS introduced,
        row_number() OVER copies AS copy, max(${LOGGED}) OVER copies AS logged
      FROM in_range audit, json_each(audit.violations_json) violation
      WINDOW copies AS (PARTITION BY audit.audit_id, json_extract(violation.value, '$.ruleId'), ${KEY("violation.value")} ORDER BY violation.key
        ROWS BETWEEN UNBOUNDED PRECEDING AND UNBOUNDED FOLLOWING)),
    findings AS (SELECT * FROM copies WHERE copy = 1),
    counted AS (SELECT * FROM findings WHERE (change AND attribution IS NOT 'unattributed') OR introduced),
    violations AS (SELECT ruleId, count(*) AS violations, sum(logged) AS loggedViolations, max(lastSeenAt) AS lastSeenAt FROM (
      SELECT ruleId, min(logged) AS logged, max(startedAt) AS lastSeenAt FROM counted GROUP BY ruleId, place) GROUP BY ruleId),
    reach AS (SELECT ruleId, count(DISTINCT sessionId) AS sessions FROM (
      SELECT ruleId, sessionId FROM counted WHERE change
      UNION ALL
      SELECT counted.ruleId, claimant.session_id FROM counted JOIN audit_claimants claimant ON claimant.audit_id = counted.auditId
      WHERE counted.change AND counted.sessionId IS NULL AND ${sessionScopeSql(repositories, "claimant.session_id")}) GROUP BY ruleId),
    unattributed AS (SELECT ruleId, count(*) AS unattributedViolations FROM (
      SELECT ruleId, place FROM findings WHERE change AND attribution = 'unattributed' AND ruleId IS NOT NULL
      EXCEPT SELECT ruleId, place FROM counted) GROUP BY ruleId),
    audited AS (
      SELECT json_extract(revision.value, '$.ruleId') AS ruleId, count(DISTINCT audit.audit_id) AS audits
      FROM in_range audit, json_each(audit.rule_revisions_json) revision WHERE ${CHANGE} AND audit.attribution IS NOT 'unattributed' GROUP BY ruleId),
    measured AS (SELECT ruleId FROM violations UNION SELECT ruleId FROM unattributed UNION SELECT ruleId FROM audited)
    SELECT measured.ruleId AS ruleId, coalesce(violations.violations, 0) AS violations,
      coalesce(reach.sessions, 0) AS sessions, violations.lastSeenAt AS lastSeenAt,
      coalesce(audited.audits, 0) AS audits, coalesce(violations.loggedViolations, 0) AS loggedViolations,
      coalesce(unattributed.unattributedViolations, 0) AS unattributedViolations
    FROM measured LEFT JOIN violations ON violations.ruleId = measured.ruleId LEFT JOIN reach ON reach.ruleId = measured.ruleId
      LEFT JOIN unattributed ON unattributed.ruleId = measured.ruleId LEFT JOIN audited ON audited.ruleId = measured.ruleId
    WHERE measured.ruleId IS NOT NULL
  `).all(since) as Array<RuleActivityTotals & { ruleId: string }>;
  return new Map(rows.map(({ ruleId, ...totals }) => [ruleId, totals]));
}

interface HistoryRow {
  auditId: string;
  sessionId: string | null;
  at: number;
  ruleId: string | null;
  payload: string;
  logged: boolean;
  attribution: string | null;
  /** The oracle's alone: the sessions of the audit's claimants (`audit_claimants`), the violation and the finding's place. */
  claimedBy?: string[];
  /** The oracle's alone: whether the finding is of a change, which a session's history can hold. */
  change?: boolean;
  violation?: string;
  ordinal?: number;
}

/** Every finding in range: one for each audit, rule and key, the first copy's, as `audit_violations` keeps them. */
function oracleFindings(client: Database.Database, since: number, repositories?: readonly string[]): HistoryRow[] {
  return (client.prepare(`
    SELECT payload, auditId, sessionId, at, ruleId, logged, attribution, claimedBy, violation, ordinal, change FROM (
      SELECT violation.value AS payload, ${CHANGE} AS change, ${INTRODUCED} AS introduced, audit.audit_id AS auditId, audit.session_id AS sessionId, audit.started_at AS at,
        json_extract(violation.value, '$.ruleId') AS ruleId, audit.attribution AS attribution, violation.key AS ordinal,
        coalesce(json_extract(violation.value, '$.ruleId'), '') || char(30) || audit.workspace_root || char(30) || ${KEY("violation.value")} AS violation,
        (SELECT json_group_array(claimant.session_id) FROM audit_claimants claimant WHERE claimant.audit_id = audit.audit_id) AS claimedBy,
        row_number() OVER copies AS copy,
        max(${LOGGED}) OVER copies AS logged
      FROM audits audit, json_each(audit.violations_json) violation
      WHERE audit.started_at >= ? AND ${scopeSql(repositories)}
      WINDOW copies AS (PARTITION BY audit.audit_id, json_extract(violation.value, '$.ruleId'), ${KEY("violation.value")} ORDER BY violation.key
        ROWS BETWEEN UNBOUNDED PRECEDING AND UNBOUNDED FOLLOWING)
    ) WHERE copy = 1 AND (change OR introduced)
  `).all(since) as Array<Omit<HistoryRow, "logged" | "claimedBy" | "change"> & { logged: number; claimedBy: string; change: number }>)
    .map(row => ({ ...row, logged: row.logged === 1, claimedBy: JSON.parse(row.claimedBy) as string[], change: row.change === 1 }));
}

/**
 * Each violation of `findings`, once: shown by its newest finding an agent's audit made, else its newest, and Log only
 * when every finding of it was.
 */
function oracleViolations(findings: readonly HistoryRow[]): HistoryRow[] {
  const shownFirst = (a: HistoryRow, b: HistoryRow) => Number(a.attribution === "unattributed") - Number(b.attribution === "unattributed")
    || b.at - a.at || (a.auditId < b.auditId ? 1 : a.auditId > b.auditId ? -1 : 0) || a.ordinal! - b.ordinal!;
  const byViolation = Map.groupBy(findings, finding => finding.violation!);
  return [...byViolation.values()].map(group => ({ ...[...group].sort(shownFirst)[0]!, logged: group.every(finding => finding.logged) }));
}

/** The oracle's findings a session's history holds: its own changes', and those of the ties it is a claimant of. */
const historyOf = (rows: readonly HistoryRow[], sessionId: string): HistoryRow[] =>
  rows.filter(row => row.change! && (row.sessionId === sessionId || (row.sessionId === null && row.claimedBy!.includes(sessionId))));

/** Every page of the derived history, walked by cursor, as the oracle's rows. */
function pagedHistory(store: SqliteAuditStore, query: Omit<ViolationHistoryQuery, "limit" | "cursor">, repositories?: readonly string[]) {
  const rows: HistoryRow[] = [];
  const totals = new Set<number>();
  let cursor: string | undefined;
  for (;;) {
    const page = store.listViolationHistory({ ...query, limit: 7, ...(cursor === undefined ? {} : { cursor }) }, repositories);
    totals.add(page.total);
    rows.push(...page.violations.map(({ violation, auditId, sessionId, at, logged, attribution }) => ({
      auditId, sessionId, at, ruleId: violation.ruleId ?? null, payload: JSON.stringify(violation), logged, attribution,
    })));
    if (page.nextCursor === null) return { rows, totals };
    cursor = page.nextCursor;
  }
}

const rowKey = (row: HistoryRow): string => `${row.auditId}|${row.at}|${row.logged}|${row.attribution}|${JSON.stringify(JSON.parse(row.payload))}`;

/** Deterministic, so a failure reproduces. */
function random(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state * 1_103_515_245 + 12_345) % 2_147_483_648;
    return state / 2_147_483_648;
  };
}

const RULES = ["rule-a", "rule-b", "rule-c", "rule-d"] as const;
const REPOSITORY_A = "remote:example/a";
const REPOSITORY_B = "remote:example/b";
const SESSIONS = [["s1", REPOSITORY_A], ["s2", REPOSITORY_A], ["s3", REPOSITORY_B]] as const;
/** A checkout of each repository, which owns the audits recorded for it that no session made. */
const CHECKOUTS = [["/wa", REPOSITORY_A], ["/wb", REPOSITORY_B]] as const;

/** Violations drawn from a small pool, so audits repeat each other and themselves; some carry no rule id. */
function violations(next: () => number): CodeRuleViolation[] {
  return Array.from({ length: Math.floor(next() * 6) }, () => {
    const index = Math.floor(next() * 8);
    const ruleId = index === 7 ? undefined : RULES[index % RULES.length]!;
    return {
      id: `violation-${index}-${Math.floor(next() * 3)}`,
      ...(ruleId === undefined ? {} : { ruleId }),
      clauseId: "clause",
      code: index % 2 === 0 ? "even" : "odd",
      mode: next() < 0.3 ? "log" : "steer",
      message: "message",
      path: `src/file-${index % 3}.ts`,
      span: { startByte: index, endByte: index + 1, startLine: 1, startColumn: index, endLine: 1, endColumn: index + 1 },
      captures: {},
      variables: {},
    } as CodeRuleViolation;
  });
}

/** An audit's own mode: in Log mode it tells the agent nothing, whatever its rules' modes. */
const auditMode = (next: () => number): "steer" | "log" => (next() < 0.25 ? "log" : "steer");

const revisions = (next: () => number) => RULES.filter(() => next() < 0.6).map(ruleId => ({ ruleId, revision: 1 }));

/** The tied agents of the audits a tie owns: two sessions' own agents, or a session's and another's subagent. */
const TIES = [[{ sessionId: "s1" }, { sessionId: "s2", agentId: "task" }], [{ sessionId: "s2" }, { sessionId: "s3" }]] as const;

/**
 * An audit's attribution: of a session's change, none (as before attribution) or its writer's, which may be another
 * session's agent; of one no session owns, none, a tie, or unattributed.
 */
function attributionOf(next: () => number, repositoryOwned: boolean): Pick<AuditInput, "attribution" | "claimants" | "logReason"> {
  const pick = next();
  if (!repositoryOwned) {
    if (pick < 0.6) return {};
    const writer = SESSIONS[Math.floor(next() * SESSIONS.length)]![0];
    return { attribution: "writer", claimants: [next() < 0.5 ? { sessionId: writer } : { sessionId: writer, agentId: "task" }] };
  }
  if (pick < 0.33) return {};
  if (pick < 0.66) return { attribution: "tie", claimants: TIES[Math.floor(next() * TIES.length)]! };
  return { attribution: "unattributed", logReason: "unattributed" };
}

/** A scan's findings: each compared with the merge base or not, and found there or introduced. */
const compared = (next: () => number, found: CodeRuleViolation[]): CodeRuleViolation[] => found.map(violation => {
  const pick = next();
  return pick < 0.2 ? violation : { ...violation, atMergeBase: pick < 0.55 };
});

/**
 * Audits written every way history gets written: this build's store (start, progress, finish, paged results,
 * interruption, a scan's cumulative progress), at starts out of order. Some are scans (`origin`): one asked for, or a
 * working-tree scan, whose findings count only where its branch introduced them and in no session's history. Some the
 * repository owns (`AuditOwner`), run by a session but in no session's history; none with `sessionsOnly`. A change's
 * audit carries an attribution or none (`attributionOf`); a scan's none.
 */
function writeHistory(path: string, seed: number, { sessionsOnly = false } = {}): void {
  const next = random(seed);
  const store = new SqliteAuditStore(path);
  vi.useFakeTimers({ toFake: ["Date"] });
  try {
    for (let index = 0; index < 60; index += 1) {
      const sessionId = SESSIONS[Math.floor(next() * SESSIONS.length)]![0];
      const way = Math.floor(next() * 5);
      const repository = !sessionsOnly && next() < 0.3 ? CHECKOUTS[Math.floor(next() * CHECKOUTS.length)]![0] : undefined;
      const pick = next();
      const origin = way === 0 ? "state" : pick < 0.2 ? "scan" : "ongoing";
      const found = origin === "ongoing" ? violations : (from: () => number) => compared(from, violations(from));
      vi.setSystemTime(Math.floor(next() * 10_000));
      const auditId = store.start({
        // A session's audits check its checkout or a worktree of it: the same place in each is two violations.
        sessionId, ...(repository === undefined ? { workspaceRoot: next() < 0.3 ? "/w2" : "/w" } : { owner: "repository", workspaceRoot: repository }),
        scope: "repository", mode: auditMode(next), origin,
        revision: 1, catalogRevision: null, ruleRevisions: revisions(next), paths: [], ruleProvenance: [],
        ...(origin === "ongoing" ? attributionOf(next, repository !== undefined) : {}),
      });
      if (way === 0 || way === 1) {
        store.progress(auditId, { violations: found(next) });
        store.finish(auditId, { status: next() < 0.2 ? "interrupted" : "completed", violations: found(next), failures: [] });
      } else if (way === 2) {
        store.appendResultPage(auditId, 0, { violations: found(next), failures: [] });
        store.appendResultPage(auditId, 1, { violations: found(next), failures: [] });
        store.finishResultPages(auditId, "completed");
      } else if (way === 3) {
        // A scan: each progress write repeats everything so far and adds more, copies of earlier entries included.
        let soFar: CodeRuleViolation[] = [];
        for (let chunk = 0; chunk < 4; chunk += 1) {
          soFar = [...soFar, ...found(next)];
          store.progress(auditId, { violations: soFar });
        }
        store.finish(auditId, { status: "completed", violations: soFar, failures: [] });
      } else {
        // Left running: its progress so far is history too.
        store.progress(auditId, { violations: found(next) });
      }
    }
  } finally {
    vi.useRealTimers();
    store.close();
  }
}

/**
 * Audits as a build before decision 0801 wrote them, by plain SQL into the file `client` holds, whose triggers derived
 * the history: an insert, then appends and replacements of its violations as progress and finish wrote them. Some
 * are scans; some the repository owns, unless `sessionsOnly`; some carry an attribution (`attributionOf`).
 */
function writeOlderHistory(client: Database.Database, seed: number, { sessionsOnly = false } = {}): void {
  const next = random(seed);
  const insert = client.prepare(`INSERT INTO audits (audit_id, session_id, repository_id, recorded_by, workspace_root, scope, mode, origin,
    revision, catalog_revision, rule_revisions_json, rule_provenance_json, paths_json, started_at, finished_at, status, violations_json,
    failures_json, attribution, log_reason)
    VALUES (?, ?, ?, ?, ?, 'repository', ?, ?, 1, NULL, ?, '[]', '[]', ?, NULL, 'completed', ?, '[]', ?, ?)`);
  const claim = client.prepare("INSERT INTO audit_claimants (audit_id, session_id, agent_id) VALUES (?, ?, ?)");
  const update = client.prepare("UPDATE audits SET violations_json = ? WHERE audit_id = ?");
  for (let index = 0; index < 60; index += 1) {
    const auditId = `older-${index}`;
    const sessionId = SESSIONS[Math.floor(next() * SESSIONS.length)]![0];
    const repository = !sessionsOnly && next() < 0.3 ? CHECKOUTS[Math.floor(next() * CHECKOUTS.length)]! : undefined;
    const origin = next() < 0.2 ? "scan" : "ongoing";
    const { attribution = null, claimants = [], logReason = null } = origin === "ongoing" ? attributionOf(next, repository !== undefined) : {};
    let soFar = violations(next);
    insert.run(auditId, repository === undefined ? sessionId : null, repository?.[1] ?? null, repository === undefined ? null : sessionId,
      repository?.[0] ?? (next() < 0.3 ? "/w2" : "/w"), auditMode(next), origin, JSON.stringify(revisions(next)), Math.floor(next() * 10_000),
      JSON.stringify(soFar), attribution, logReason);
    for (const claimant of claimants) claim.run(auditId, claimant.sessionId, claimant.agentId ?? "");
    const way = Math.floor(next() * 3);
    if (way === 1) {
      for (let chunk = 0; chunk < 3; chunk += 1) {
        soFar = [...soFar, ...violations(next)];
        update.run(JSON.stringify(soFar), auditId);
      }
    } else if (way === 2) update.run(JSON.stringify(violations(next)), auditId);
  }
}

function expectMatchesOracle(path: string, client: Database.Database): void {
  const store = new SqliteAuditStore(path);
  try {
    for (const repositories of [undefined, [REPOSITORY_A], [REPOSITORY_B], []] as const) {
      for (const since of [0, 2_500, 9_000, 20_000]) {
        expect(store.ruleActivity(since, repositories), `activity since ${since} in ${repositories}`).toEqual(oracleActivity(client, since, repositories));
        const findings = oracleFindings(client, since, repositories);
        const expected = oracleViolations(findings);
        const { rows, totals } = pagedHistory(store, { since }, repositories);
        expect([...totals]).toEqual([expected.length]);
        expect(rows.map(rowKey).sort()).toEqual(expected.map(rowKey).sort());
        expect(new Set(rows.map(rowKey)).size).toBe(rows.length);
        expect(rows.map(row => row.at)).toEqual(rows.map(row => row.at).sort((a, b) => b - a));
        // A tie's violations count for each session that claimed it; the repository's own, for none.
        expect(store.sessionsWithViolations(since, repositories)).toBe(sessionsOf(findings, repositories).size);
        for (const ruleId of ["rule-a", "rule-d"]) {
          expect(pagedHistory(store, { since, ruleId }, repositories).rows.map(rowKey).sort())
            .toEqual(oracleViolations(findings.filter(row => row.ruleId === ruleId)).map(rowKey).sort());
        }
        for (const sessionId of ["s1", "s2"]) {
          expect(pagedHistory(store, { since, sessionId }, repositories).rows.map(rowKey).sort(), `history of ${sessionId}`)
            .toEqual(oracleViolations(historyOf(findings, sessionId)).map(rowKey).sort());
        }
        for (const attribution of ["tie", "unattributed"] as const) {
          const { rows: attributed, totals: attributedTotals } = pagedHistory(store, { since, attribution }, repositories);
          const matching = expected.filter(row => row.attribution === attribution);
          expect([...attributedTotals]).toEqual([matching.length]);
          expect(attributed.map(rowKey).sort()).toEqual(matching.map(rowKey).sort());
        }
      }
    }
  } finally {
    store.close();
  }
}

/** Records `CHECKOUTS` under their repositories, as a session's first look at them does. */
function recordCheckouts(client: Database.Database): void {
  for (const [checkout, repository] of CHECKOUTS) {
    client.prepare("INSERT OR IGNORE INTO repositories (repository_key, display_name, created_at, updated_at) VALUES (?, ?, 1, 1)").run(repository, repository);
    client.prepare("INSERT INTO checkouts (checkout_path, repository_key, clone_id, created_at, last_seen_at, accepted) VALUES (?, ?, ?, 1, 1, 1)")
      .run(checkout, repository, `clone-${checkout}`);
  }
}

function openSessions(path: string): void {
  const database = openRerailDatabase(path);
  try {
    recordCheckouts(database.$client);
  } finally {
    database.$client.close();
  }
  const sessions = new SqliteSessionStore(path);
  try {
    for (const [sessionId, repository] of SESSIONS) sessions.openSession({ host: "codex", sessionId, cwd: "/w" }, 1, repository);
    for (const [sessionId] of SESSIONS) sessions.closeSession(sessionId, 2);
  } finally {
    sessions.close();
  }
}

/** The triggers a file holds once upgraded: none derives the history (decision 0801). */
const TRIGGERS = ["audits_rule_provenance_delete"];

/**
 * The file at `path` as a build before decision 0801 left it (`createFileBeforeStateBasedHistory`), with `SESSIONS` and
 * `CHECKOUTS` recorded as that build recorded them, and a connection to it.
 */
function olderFile(path: string): Database.Database {
  const client = createFileBeforeStateBasedHistory(path);
  recordCheckouts(client);
  for (const [sessionId, repository] of SESSIONS) {
    client.prepare("INSERT INTO sessions (session_id, host, cwd, repository_id, started_at, ended_at) VALUES (?, 'codex', '/w', ?, 1, 2)").run(sessionId, repository);
  }
  return client;
}

/** Deletes an audit with its facts, as every writer that deletes one does (`deleteAuditFacts`). */
function deleteAudit(client: Database.Database, auditId: string): void {
  for (const table of ["audit_violations", "audit_rule_set_uses", "audits"]) client.prepare(`DELETE FROM ${table} WHERE audit_id = ?`).run(auditId);
}

/** The triggers `client`'s file holds, by name. */
const triggersOf = (client: Database.Database): unknown[] => client.prepare("SELECT name FROM sqlite_master WHERE type = 'trigger' ORDER BY name").pluck().all();

describe("recorded audit history", () => {
  it.each([1, 2, 3, 4, 5, 6])("answers activity and history as reading every audit would (seed %i)", async (seed) => {
    const path = await temporaryDatabase();
    const database = openRerailDatabase(path);
    try {
      openSessions(path);
      writeHistory(path, seed);
      expectMatchesOracle(path, database.$client);

      // `rerail reset` deletes one repository's audits, and their facts with them.
      resetRepositoryHistory(path, REPOSITORY_A);
      expectMatchesOracle(path, database.$client);
      for (const table of ["audit_violations", "audit_rule_set_uses"]) {
        expect(database.$client.prepare(`SELECT count(*) AS n FROM ${table} WHERE session_id IN ('s1', 's2')`).get(), table).toEqual({ n: 0 });
        expect(database.$client.prepare(`SELECT count(*) AS n FROM ${table} WHERE session_id IS NULL AND repository_id = ?`).get(REPOSITORY_A), table).toEqual({ n: 0 });
      }
      // Repository B's own audits stay, with their facts.
      expect((database.$client.prepare("SELECT count(*) AS n FROM audits WHERE session_id IS NULL AND repository_id = ?").get(REPOSITORY_B) as { n: number }).n).toBeGreaterThan(0);
    } finally {
      database.$client.close();
    }
  });

  // A violation reported twice in one audit, steered then logged, is logged: the copy kept is the first, but every copy's mode counts.
  it.each(["in one write", "appended by a later progress write"])("counts a violation as logged when a later copy in the same audit was logged (%s)", async (how) => {
    const path = await temporaryDatabase();
    const database = openRerailDatabase(path);
    const store = new SqliteAuditStore(path);
    try {
      openSessions(path);
      const auditId = store.start({
        sessionId: "s1", workspaceRoot: "/w", scope: "repository", mode: "steer", revision: 1, catalogRevision: null,
        ruleRevisions: [{ ruleId: "rule-a", revision: 1 }], paths: [],
      });
      const copy = (mode: "steer" | "log", id: string) => ({
        id, ruleId: "rule-a", clauseId: "clause", code: "even", mode, message: "m", path: "src/a.ts", captures: {}, variables: {},
      }) as CodeRuleViolation;
      if (how === "in one write") store.finish(auditId, { status: "completed", violations: [copy("steer", "first"), copy("log", "second")], failures: [] });
      else {
        store.progress(auditId, { violations: [copy("steer", "first")] });
        store.progress(auditId, { violations: [copy("steer", "first"), copy("log", "second")] });
      }
      expect(store.ruleActivity(0).get("rule-a")).toMatchObject({ violations: 1, loggedViolations: 1 });
      expect(store.ruleActivity(0)).toEqual(oracleActivity(database.$client, 0));
      // The first copy is the one history shows.
      expect(store.listViolationHistory({ since: 0 }).violations.map(entry => entry.violation.id)).toEqual(["first"]);
    } finally {
      store.close();
      database.$client.close();
    }
  });

  // Decision 0801: a working-tree scan records every finding as a fact; the rule's figures count those the branch
  // introduced, merged with the changes' by decision 0793's identity, and no session's history holds any.
  it("counts a working-tree scan's findings its branch introduced, and keeps the others as facts no figure counts", async () => {
    const path = await temporaryDatabase();
    const database = openRerailDatabase(path);
    const store = new SqliteAuditStore(path);
    try {
      openSessions(path);
      const found = (file: string, atMergeBase?: boolean): CodeRuleViolation => ({
        id: file, ruleId: "rule-a", clauseId: "c", code: "X", mode: "steer", message: "m", path: file, captures: {}, variables: {},
        ...(atMergeBase === undefined ? {} : { atMergeBase }),
      }) as CodeRuleViolation;
      const changed = store.start({ sessionId: "s1", workspaceRoot: "/w", scope: "touched-files", mode: "steer", origin: "agent",
        attribution: "writer", claimants: [{ sessionId: "s1" }], revision: 1, catalogRevision: null, ruleRevisions: [{ ruleId: "rule-a", revision: 1 }], paths: [] });
      store.finish(changed, { status: "completed", violations: [found("a.ts")], failures: [] });
      const scanned = store.start({ sessionId: "s1", workspaceRoot: "/w", scope: "repository", mode: "log", origin: "state",
        revision: 1, catalogRevision: null, ruleRevisions: [{ ruleId: "rule-a", revision: 1 }], paths: [] });
      store.progress(scanned, { violations: [found("a.ts", false), found("b.ts", false)] });
      const rowids = database.$client.prepare("SELECT rowid FROM audit_violations WHERE audit_id = ? ORDER BY ordinal").pluck();
      const held = rowids.all(scanned);
      // The finish writes the whole list again: the rows it held already stay as they were, rowid included, which orders
      // findings of one moment (`session-store.ts`).
      store.finish(scanned, { status: "completed", violations: [found("a.ts", false), found("b.ts", false), found("c.ts", true), found("d.ts")], failures: [] });
      expect(rowids.all(scanned).slice(0, 2)).toEqual(held);

      // Every finding is a fact, with its origin and what the comparison said.
      expect(database.$client.prepare("SELECT origin, at_merge_base, rule_revision FROM audit_violations WHERE audit_id = ? ORDER BY ordinal")
        .raw().all(scanned)).toEqual([["state", 0, 1], ["state", 0, 1], ["state", 1, 1], ["state", null, 1]]);
      // a.ts, the agent's and found by the scan, is one violation; b.ts the scan's alone; c.ts and d.ts count nowhere.
      expect(store.ruleActivity(0).get("rule-a")).toMatchObject({ violations: 2, sessions: 1, audits: 1 });
      expect(store.listViolationHistory({ since: 0 }).violations.map(entry => entry.violation.path).sort()).toEqual(["a.ts", "b.ts"]);
      expect(store.listViolationHistory({ since: 0, sessionId: "s1" }).violations.map(entry => entry.auditId)).toEqual([changed]);
      expect(store.sessionsWithViolations(0)).toBe(1);
      expectMatchesOracle(path, database.$client);
    } finally {
      store.close();
      database.$client.close();
    }
  });

  /** A violation of `ruleId` at `path`: one rule and path are one violation key, whichever audit records it. */
  const flagged = (ruleId: string, path: string): CodeRuleViolation => ({
    id: `${ruleId}:${path}`, ruleId, clauseId: "clause", code: "X", mode: "steer", message: "m", path, captures: {}, variables: {},
  }) as CodeRuleViolation;

  /** A finished audit of rule-a and rule-b in `input`'s checkout ("/w" unless given) that reported `found`. */
  function audited(store: SqliteAuditStore, input: Partial<AuditInput> & Pick<AuditInput, "sessionId" | "mode">, found: CodeRuleViolation[]): string {
    const auditId = store.start({
      workspaceRoot: "/w", scope: "touched-files", revision: 1, catalogRevision: null, paths: [],
      ruleRevisions: [{ ruleId: "rule-a", revision: 1 }, { ruleId: "rule-b", revision: 1 }], ...input,
    });
    store.finish(auditId, { status: "completed", violations: found, failures: [] });
    return auditId;
  }

  // #1031, #1426, decision 0793: one session was steered for a line, and another session's audit recorded the same
  // line in Log mode. That is one violation, found twice: it was steered, so it never reads as Log only, and checking
  // it again adds none. The same line in another checkout, or another line, is another violation.
  it("counts a place one session was steered for and another logged as one violation, and another checkout's or line's apart", async () => {
    const path = await temporaryDatabase();
    const database = openRerailDatabase(path);
    const store = new SqliteAuditStore(path);
    const reader = new SqliteSessionReader(path);
    try {
      openSessions(path);
      audited(store, { sessionId: "s1", mode: "steer" }, [flagged("rule-a", "a.ts")]);
      audited(store, { sessionId: "s2", mode: "log" }, [flagged("rule-a", "a.ts")]);
      expect(store.ruleActivity(0).get("rule-a")).toMatchObject({ violations: 1, loggedViolations: 0, sessions: 2 });
      expect(store.ruleActivity(0)).toEqual(oracleActivity(database.$client, 0));
      expect(store.listViolationHistory({ since: 0, ruleId: "rule-a" })).toMatchObject({ total: 1, violations: [{ logged: false }] });

      // The same line checked again in the same session is the same violation; the history row holds every finding.
      audited(store, { sessionId: "s1", mode: "steer" }, [flagged("rule-a", "a.ts")]);
      expect(store.ruleActivity(0).get("rule-a")).toMatchObject({ violations: 1, loggedViolations: 0 });
      expect(store.listViolationHistory({ since: 0, ruleId: "rule-a" }).violations[0]?.findings).toHaveLength(3);

      // Another line, logged only, and the same line in another checkout are two more.
      audited(store, { sessionId: "s2", mode: "log" }, [flagged("rule-a", "b.ts")]);
      audited(store, { sessionId: "s2", mode: "log", workspaceRoot: "/w2" }, [flagged("rule-a", "a.ts")]);
      expect(store.ruleActivity(0).get("rule-a")).toMatchObject({ violations: 3, loggedViolations: 2 });
      expect(store.listViolationHistory({ since: 0, ruleId: "rule-a" }).total).toBe(3);

      // s1 declines its latest steer: the violation it was steered for is declined, and it was never Log only.
      database.$client.prepare(`INSERT INTO steer_feedback (id, rule_id, session_id, repository_id, reason, rerail_version, recorded_at)
        VALUES ('note', 'rule-a', 's1', ?, 'not this time', '0', ?)`).run(REPOSITORY_A, Date.now() + 1_000);
      expect(reader.declinedByRule(0)).toEqual(new Map([["rule-a", 1]]));
      expectMatchesOracle(path, database.$client);
    } finally {
      reader.close();
      store.close();
      database.$client.close();
    }
  });

  // Decision 0793's examples: checks again, more sessions and more checks with no agent add no violation; another
  // checkout, another span or another rule is another one.
  it("counts one violation per rule, place and checkout, however many checks and sessions find it", async () => {
    const path = await temporaryDatabase();
    const database = openRerailDatabase(path);
    const store = new SqliteAuditStore(path);
    const reader = new SqliteSessionReader(path);
    try {
      openSessions(path);
      const sessions = new SqliteSessionStore(path);
      try {
        sessions.openSession({ host: "codex", sessionId: "s4", cwd: "/w" }, 1, REPOSITORY_A);
      } finally {
        sessions.close();
      }
      const at = (line: number): CodeRuleViolation => ({
        ...flagged("rule-a", "foo.bar.ts"), span: { startByte: line * 10, endByte: line * 10 + 5, startLine: line, startColumn: 1, endLine: line, endColumn: 6 },
      });
      // One agent's checks at 10:31, 10:32 and 10:33 find the same place.
      for (let check = 0; check < 3; check += 1) audited(store, { sessionId: "s1", mode: "steer" }, [at(1)]);
      expect(store.ruleActivity(0).get("rule-a")).toMatchObject({ violations: 1, sessions: 1 });
      // Sessions s2 and s4 find it too: still one in the rule's figures, and one in each session's row.
      audited(store, { sessionId: "s2", mode: "steer" }, [at(1)]);
      audited(store, { sessionId: "s4", mode: "steer" }, [at(1)]);
      expect(store.ruleActivity(0).get("rule-a")).toMatchObject({ violations: 1, sessions: 3 });
      const rows = reader.sessionPage({ limit: 10 }).sessions;
      for (const sessionId of ["s1", "s2", "s4"]) {
        expect(rows.find(row => row.sessionId === sessionId), sessionId).toMatchObject({ violationCount: 1, steeredViolations: 1 });
      }
      // The history lists it once, with each of its five findings.
      const history = store.listViolationHistory({ since: 0, ruleId: "rule-a" });
      expect([history.total, history.violations[0]?.findings.length]).toEqual([1, 5]);

      // The same place in another checkout, and the rule broken at another span of the file, are two more.
      audited(store, { sessionId: "s1", mode: "steer", workspaceRoot: "/w2" }, [at(1)]);
      audited(store, { sessionId: "s1", mode: "steer" }, [at(2)]);
      expect(store.ruleActivity(0).get("rule-a")).toMatchObject({ violations: 3 });

      // Checks no agent made, three times over one place, are one unattributed violation.
      for (let check = 0; check < 3; check += 1) {
        audited(store, {
          sessionId: "s1", mode: "log", workspaceRoot: "/wa", attribution: "unattributed", logReason: "unattributed", claimants: [{ sessionId: "s1" }],
        }, [at(7)]);
      }
      expect(store.ruleActivity(0).get("rule-a")).toMatchObject({ violations: 3, unattributedViolations: 1 });
      expect(store.ruleActivity(0)).toEqual(oracleActivity(database.$client, 0));
      expectMatchesOracle(path, database.$client);
    } finally {
      reader.close();
      store.close();
      database.$client.close();
    }
  });

  it("lists an unattributed change's violations apart, and leaves them and its audit out of the rule's figures", async () => {
    const path = await temporaryDatabase();
    const database = openRerailDatabase(path);
    const store = new SqliteAuditStore(path);
    try {
      openSessions(path);
      const unattributed = audited(store, {
        sessionId: "s1", mode: "log", workspaceRoot: "/wa", attribution: "unattributed", logReason: "unattributed",
        claimants: [{ sessionId: "s1" }],
      }, [flagged("rule-a", "a.ts"), flagged("rule-b", "b.ts")]);
      const own = audited(store, { sessionId: "s1", mode: "steer", attribution: "writer" }, [flagged("rule-a", "c.ts")]);

      // The repository's, recorded by the session whose reader found it; it steered no one.
      expect(store.get(unattributed)).toMatchObject({
        sessionId: null, repositoryId: REPOSITORY_A, recordedBy: "s1", attribution: "unattributed", logReason: "unattributed", claimants: [],
      });
      expect(store.get(own)).toMatchObject({ sessionId: "s1", recordedBy: null, attribution: "writer", logReason: null, claimants: [{ sessionId: "s1" }] });
      const rule = (totals: Partial<RuleActivityTotals>): RuleActivityTotals => ({
        violations: 0, loggedViolations: 0, sessions: 0, lastSeenAt: null, audits: 0, unattributedViolations: 0, ...totals,
      });
      const activity = new Map([
        ["rule-a", rule({ violations: 1, sessions: 1, lastSeenAt: expect.any(Number) as number, audits: 1, unattributedViolations: 1 })],
        ["rule-b", rule({ unattributedViolations: 1, audits: 1 })],
      ]);
      expect(store.ruleActivity(0)).toEqual(activity);
      expect(store.ruleActivity(0, [REPOSITORY_A])).toEqual(activity);
      expect(store.ruleActivity(0, [REPOSITORY_B])).toEqual(new Map());

      // Listed, labelled, and found by their attribution; in no session's history.
      expect(store.listViolationHistory({ since: 0 }).violations.map(({ auditId, sessionId, attribution, logReason, violation }) =>
        [auditId === unattributed, sessionId, attribution, logReason, violation.path]).sort()).toEqual([
        [false, "s1", "writer", null, "c.ts"],
        [true, null, "unattributed", "unattributed", "a.ts"],
        [true, null, "unattributed", "unattributed", "b.ts"],
      ]);
      expect(store.listViolationHistory({ since: 0, attribution: "unattributed" }).total).toBe(2);
      expect(store.listViolationHistory({ since: 0, attribution: "writer" }).total).toBe(1);
      expect(store.listViolationHistory({ since: 0, sessionId: "s1" }).violations.map(entry => entry.auditId)).toEqual([own]);
      expect(store.sessionsWithViolations(0)).toBe(1);
      expectMatchesOracle(path, database.$client);
    } finally {
      store.close();
      database.$client.close();
    }
  });

  // A session of one repository can claim a tie recorded in another. In one repository's figures, both the tie and
  // the session are that repository's: delivered and declined count it where violations do, so neither exceeds them.
  it("counts a tie another repository recorded in none of a claiming session's repository's figures", async () => {
    const path = await temporaryDatabase();
    const database = openRerailDatabase(path);
    const store = new SqliteAuditStore(path);
    const reader = new SqliteSessionReader(path);
    const sessions = new SqliteSessionStore(path);
    try {
      openSessions(path);
      audited(store, {
        sessionId: "s3", mode: "steer", workspaceRoot: "/wb", attribution: "tie", claimants: [{ sessionId: "s1" }, { sessionId: "s3" }],
      }, [flagged("rule-a", "a.ts")]);
      for (const sessionId of ["s1", "s3"]) sessions.recordSteer({ host: "codex", sessionId, cwd: "/w" }, `${sessionId}-steer`, ["rule-a"]);
      database.$client.prepare(`INSERT INTO steer_feedback (id, rule_id, session_id, repository_id, reason, rerail_version, recorded_at)
        VALUES ('note', 'rule-a', 's1', ?, 'not this time', '0', ?)`).run(REPOSITORY_A, Date.now() + 1_000);

      expect(store.ruleActivity(0, [REPOSITORY_A]).get("rule-a")).toBeUndefined();
      expect(reader.deliveredByRule(0, [REPOSITORY_A])).toEqual(new Map());
      expect(reader.declinedByRule(0, [REPOSITORY_A])).toEqual(new Map());
      // Repository B's own figures count it once, delivered by B's session; A's session's note is A's.
      expect(store.ruleActivity(0, [REPOSITORY_B]).get("rule-a")).toMatchObject({ violations: 1 });
      expect(reader.deliveredByRule(0, [REPOSITORY_B])).toEqual(new Map([["rule-a", { delivered: 1, alsoDeclined: 0 }]]));
      expect(reader.declinedByRule(0, [REPOSITORY_B])).toEqual(new Map());
      // Unscoped, it is one violation, delivered and declined.
      expect(reader.deliveredByRule(0)).toEqual(new Map([["rule-a", { delivered: 1, alsoDeclined: 1 }]]));
      expect(reader.declinedByRule(0)).toEqual(new Map([["rule-a", 1]]));
    } finally {
      sessions.close();
      reader.close();
      store.close();
      database.$client.close();
    }
  });

  it("records a tie under no session with a claimant row per tied agent, in each claimant's history, and a writer under its own session", async () => {
    const path = await temporaryDatabase();
    const database = openRerailDatabase(path);
    const store = new SqliteAuditStore(path);
    const reader = new SqliteAuditReader(path);
    try {
      openSessions(path);
      const tied = [{ sessionId: "s1" }, { sessionId: "s2", agentId: "task" }];
      const tie = audited(store, { sessionId: "s2", mode: "steer", workspaceRoot: "/wa", attribution: "tie", claimants: tied }, [flagged("rule-a", "a.ts")]);
      expect(store.get(tie)).toMatchObject({ sessionId: null, repositoryId: REPOSITORY_A, recordedBy: "s2", attribution: "tie", claimants: tied });
      expect(database.$client.prepare("SELECT session_id, agent_id FROM audit_claimants WHERE audit_id = ? ORDER BY session_id").all(tie))
        .toEqual([{ session_id: "s1", agent_id: "" }, { session_id: "s2", agent_id: "task" }]);
      expect(store.claimants([tie, "unknown"])).toEqual(new Map([[tie, tied]]));
      expect(reader.claimants([tie])).toEqual(new Map([[tie, tied]]));
      for (const sessionId of ["s1", "s2"]) {
        expect(store.listViolationHistory({ since: 0, sessionId }).violations.map(({ auditId, sessionId: owner, attribution }) => [auditId, owner, attribution]))
          .toEqual([[tie, null, "tie"]]);
      }
      expect(store.listViolationHistory({ since: 0, sessionId: "s3" }).total).toBe(0);
      // Each tied agent was steered: it counts once, as steered, under no session, and reaches both claimants' sessions.
      expect(store.ruleActivity(0).get("rule-a")).toMatchObject({ violations: 1, loggedViolations: 0, sessions: 2, audits: 1, unattributedViolations: 0 });

      // A writer that is another session's subagent owns the audit with its session; the session whose reader runs it
      // records it, and marks it interrupted when it was left running.
      const written = store.start({
        sessionId: "s1", workspaceRoot: "/w", scope: "touched-files", mode: "steer", revision: 1, catalogRevision: null, ruleRevisions: [], paths: [],
        attribution: "writer", claimants: [{ sessionId: "s3", agentId: "worker" }],
      });
      expect(store.get(written)).toMatchObject({ sessionId: "s3", recordedBy: "s1", claimants: [{ sessionId: "s3", agentId: "worker" }] });
      store.interrupt("s1");
      expect(store.get(written)?.status).toBe("interrupted");
      expectMatchesOracle(path, database.$client);

      // The claimants go with their audit.
      resetRepositoryHistory(path, REPOSITORY_A);
      expect(database.$client.prepare("SELECT audit_id FROM audit_claimants").pluck().all()).toEqual([written]);
    } finally {
      reader.close();
      store.close();
      database.$client.close();
    }
  });

  // A power cut or another program's write can leave an audit's paths cut short, which its CHECK refuses on a write:
  // the step's mark changes only the attribution, so that audit is marked too, and the file opens.
  it("marks unattributed the ongoing audits a file holds that no session owns, and repairs what was derived from them", async () => {
    const path = await temporaryDatabase();
    const client = olderFile(path);
    try {
      // Audits as the build before `audit-attribution` wrote them: none has an attribution.
      const write = client.prepare(`INSERT INTO audits (audit_id, session_id, repository_id, recorded_by, workspace_root, scope, mode, origin,
        revision, catalog_revision, rule_revisions_json, rule_provenance_json, paths_json, started_at, finished_at, status, violations_json, failures_json)
        VALUES (?, ?, ?, ?, '/wa', 'touched-files', ?, ?, 1, NULL, '[{"ruleId":"rule-a","revision":1}]', '[]', '["a.ts"]', ?, NULL, 'completed', ?, '[]')`);
      write.run("walked", null, REPOSITORY_A, "s1", "log", "ongoing", 100, JSON.stringify([flagged("rule-a", "a.ts")]));
      write.run("damaged", null, REPOSITORY_A, "s1", "log", "ongoing", 150, JSON.stringify([flagged("rule-a", "d.ts")]));
      write.run("scanned", null, REPOSITORY_A, "s1", "log", "scan", 160, JSON.stringify([flagged("rule-a", "e.ts")]));
      write.run("own", "s1", null, null, "steer", "ongoing", 200, JSON.stringify([flagged("rule-a", "a.ts")]));
      damage(client, { table: "audits", column: "paths_json", value: cutShort("paths_json"), where: "audit_id = 'damaged'" });
      client.prepare("DELETE FROM schema_migrations WHERE id = 'audit-attribution'").run();
    } finally {
      client.close();
    }

    const { database, said } = openSaying(path);
    try {
      const opened = database.$client;
      expect(said).toEqual([]);
      expect(opened.prepare("SELECT audit_id, attribution FROM audits ORDER BY audit_id").all()).toEqual([
        { audit_id: "damaged", attribution: "unattributed" },
        { audit_id: "own", attribution: null },
        { audit_id: "scanned", attribution: null },
        { audit_id: "walked", attribution: "unattributed" },
      ]);
      expect(opened.prepare("SELECT audit_id, attribution FROM audit_violations ORDER BY audit_id").all()).toEqual([
        { audit_id: "damaged", attribution: "unattributed" },
        { audit_id: "own", attribution: null },
        { audit_id: "walked", attribution: "unattributed" },
      ]);
      expect(opened.prepare("SELECT audit_id FROM audit_rule_set_uses ORDER BY audit_id").pluck().all()).toEqual(["own"]);
      // The steps after it dropped the triggers that derived the history.
      expect(triggersOf(opened)).toEqual(TRIGGERS);
      // The store opens a record writer of its own beside the database it is given; closing it closes both, so the
      // folder's removal finds no file held on Windows.
      const store = new SqliteAuditStore(path, database);
      try {
        // The walked a.ts is the place the session's own audit found in that checkout, so only d.ts is unattributed.
        expect(store.ruleActivity(0).get("rule-a")).toMatchObject({ violations: 1, loggedViolations: 0, audits: 1, unattributedViolations: 1 });
        deleteAudit(opened, "damaged");
        expectMatchesOracle(path, opened);
      } finally {
        store.close();
      }
    } finally {
      database.$client.close();
    }
  }, UPGRADE_CASE_MS);

  // #1034: before attribution each open session audited the other worktrees of its repository in Log as its own, so a
  // Steer rule read as mostly Log only. Those audits are another checkout's than the session's: a sibling worktree, and
  // one nested under the session's folder, which a path prefix would take for the session's own.
  it("moves to the repository, unattributed, a session's Log audits of other worktrees, so they are no Log only violations of a Steer rule", async () => {
    const path = await temporaryDatabase();
    const client = olderFile(path);
    try {
      for (const checkout of ["/wa-sibling", "/wa/.claude/worktrees/nested"]) {
        client.prepare("INSERT INTO checkouts (checkout_path, repository_key, clone_id, created_at, last_seen_at, accepted) VALUES (?, ?, 'clone-/wa', 1, 1, 1)").run(checkout, REPOSITORY_A);
      }
      client.prepare("INSERT INTO sessions (session_id, host, cwd, checkout_path, repository_id, started_at) VALUES ('home', 'claude-code', '/wa/pkg', '/wa', ?, 1)").run(REPOSITORY_A);
      // Audits as the build before `audit-attribution` wrote them: each the session's own, none with an attribution.
      const write = client.prepare(`INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, origin, revision, catalog_revision,
        rule_revisions_json, rule_provenance_json, paths_json, started_at, finished_at, status, violations_json, failures_json)
        VALUES (?, 'home', ?, 'touched-files', ?, 'ongoing', 1, NULL, '[{"ruleId":"rule-a","revision":1}]', '[]', '["a.ts"]', ?, NULL, 'completed', ?, '[]')`);
      const flagged = (file: string) => JSON.stringify([{ id: file, ruleId: "rule-a", clauseId: "c", code: "X", mode: "steer", message: "m", path: file, captures: {}, variables: {} }]);
      write.run("own-steer", "/wa", "steer", 100, flagged("a.ts"));
      write.run("own-log", "/wa", "log", 110, flagged("a.ts"));
      write.run("sibling", "/wa-sibling", "log", 120, flagged("b.ts"));
      write.run("nested", "/wa/.claude/worktrees/nested", "log", 130, flagged("c.ts"));
      write.run("sibling-steer", "/wa-sibling", "steer", 140, flagged("e.ts"));
      client.prepare("DELETE FROM schema_migrations WHERE id = 'audit-attribution'").run();
    } finally {
      client.close();
    }

    const { database, said } = openSaying(path);
    try {
      const opened = database.$client;
      expect(said).toEqual([]);
      expect(opened.prepare("SELECT audit_id, session_id, repository_id, recorded_by, attribution, log_reason FROM audits WHERE audit_id IN ('own-steer', 'own-log', 'sibling', 'nested', 'sibling-steer') ORDER BY audit_id").all()).toEqual([
        { audit_id: "nested", session_id: null, repository_id: REPOSITORY_A, recorded_by: "home", attribution: "unattributed", log_reason: "unattributed" },
        { audit_id: "own-log", session_id: "home", repository_id: null, recorded_by: null, attribution: null, log_reason: null },
        { audit_id: "own-steer", session_id: "home", repository_id: null, recorded_by: null, attribution: null, log_reason: null },
        { audit_id: "sibling", session_id: null, repository_id: REPOSITORY_A, recorded_by: "home", attribution: "unattributed", log_reason: "unattributed" },
        { audit_id: "sibling-steer", session_id: "home", repository_id: null, recorded_by: null, attribution: null, log_reason: null },
      ]);
      // Each moved audit's findings moved with it.
      expect(opened.prepare(`SELECT count(*) AS n FROM audit_violations JOIN audits USING (audit_id)
        WHERE audit_violations.session_id IS NOT audits.session_id OR audit_violations.attribution IS NOT audits.attribution`).get()).toEqual({ n: 0 });
      const store = new SqliteAuditStore(path, database);
      try {
        // The session's own two: a.ts, steered and then found again by its own audit in Log mode, and e.ts steered.
        expect(store.ruleActivity(0).get("rule-a")).toMatchObject({ violations: 2, loggedViolations: 0, unattributedViolations: 2 });
        expectMatchesOracle(path, opened);
      } finally {
        store.close();
      }
    } finally {
      database.$client.close();
    }
  }, UPGRADE_CASE_MS);

  it("counts a session whose only violations name no rule among the sessions with violations", async () => {
    const path = await temporaryDatabase();
    const database = openRerailDatabase(path);
    const store = new SqliteAuditStore(path);
    try {
      openSessions(path);
      const auditId = store.start({
        sessionId: "s3", workspaceRoot: "/w", scope: "repository", mode: "steer", revision: 1, catalogRevision: null, ruleRevisions: [], paths: [],
      });
      store.finish(auditId, { status: "completed", violations: [{ id: "no-rule", clauseId: "c", code: "X", mode: "steer", message: "m", captures: {}, variables: {} } as unknown as CodeRuleViolation], failures: [] });

      expect(store.sessionsWithViolations(0)).toBe(1);
      expect(store.sessionsWithViolations(0, [REPOSITORY_B])).toBe(1);
      expect(store.sessionsWithViolations(0, [REPOSITORY_A])).toBe(0);
      expect(store.listViolationHistory({ since: 0, sessionId: "s3" }).total).toBe(1);
    } finally {
      store.close();
      database.$client.close();
    }
  });

  it("repairs the history of a file whose triggers left out the audit's mode, and drops those triggers", async () => {
    const path = await temporaryDatabase();
    const client = olderFile(path);
    try {
      // The file as the build before `audit-violations-logged-by-audit-mode` left it: its triggers read each
      // violation's rule mode alone, and it has not run the step, nor `audit-attribution` after it, which gives the
      // rollup its latest steered sightings.
      for (const { name, sql } of client.prepare("SELECT name, sql FROM sqlite_master WHERE type = 'trigger'").all() as Array<{ name: string; sql: string }>) {
        if (!sql.includes("NEW.mode = 'log' OR ")) continue;
        client.exec(`DROP TRIGGER \`${name}\`; ${sql.replaceAll("NEW.mode = 'log' OR ", "")}`);
      }
      writeOlderHistory(client, 7, { sessionsOnly: true });
      client.prepare("DELETE FROM schema_migrations WHERE id IN ('audit-violations-logged-by-audit-mode', 'audit-attribution')").run();
      // The older triggers derived some violations of Log-mode audits as steered: the case to repair.
      expect(client.prepare(`SELECT count(*) AS n FROM audit_violations violation JOIN audits audit USING (audit_id)
        WHERE audit.mode = 'log' AND violation.logged = 0`).get()).not.toEqual({ n: 0 });
    } finally {
      client.close();
    }

    const database = openRerailDatabase(path);
    try {
      // The steps dropped the older triggers, and created none that derives the history.
      expect(triggersOf(database.$client)).toEqual(TRIGGERS);
      expectMatchesOracle(path, database.$client);
    } finally {
      database.$client.close();
    }
  });

  // Decision 0801's step widens the CHECK on `audits.origin` in place: an upgraded file takes the new origins.
  it("takes every origin of decision 0801 in a file upgraded from the build before it", async () => {
    const path = await temporaryDatabase();
    olderFile(path).close();
    const database = openRerailDatabase(path);
    try {
      const insert = database.$client.prepare(`INSERT INTO audits (audit_id, workspace_root, scope, mode, origin, revision, rule_provenance_json, paths_json,
        started_at, status, violations_json, failures_json, repository_id) VALUES (?, '/w', 'touched-files', 'log', ?, 1, '[]', '[]', 1, 'completed', '[]', '[]', ?)`);
      for (const origin of ["ongoing", "agent", "rerail", "state", "scan", "none"]) insert.run(`audit-${origin}`, origin, REPOSITORY_A);
      expect(database.$client.prepare("SELECT origin FROM audits WHERE audit_id LIKE 'audit-%' ORDER BY rowid").pluck().all())
        .toEqual(["ongoing", "agent", "rerail", "state", "scan", "none"]);
    } finally {
      database.$client.close();
    }
  });

  // A CHECK the step does not find as it expects (another spelling of it) fails the step, which rolls back, rather than
  // stamp a file whose CHECK still refuses the new origins.
  it("leaves a file at its version when its CHECK on the audit's origin is not the one the step widens", async () => {
    const path = await temporaryDatabase();
    const client = olderFile(path);
    const version = client.pragma("user_version", { simple: true });
    try {
      const stored = client.prepare("SELECT sql FROM sqlite_schema WHERE type = 'table' AND name = 'audits'").pluck().get() as string;
      expect(stored).toContain(`IN ('ongoing', 'scan')`);
      const schemaVersion = client.pragma("schema_version", { simple: true }) as number;
      client.unsafeMode(true);
      client.pragma("writable_schema = ON");
      client.prepare("UPDATE sqlite_schema SET sql = ? WHERE type = 'table' AND name = 'audits'").run(stored.replace(`IN ('ongoing', 'scan')`, `IN ('ongoing','scan')`));
      client.pragma(`schema_version = ${schemaVersion + 1}`);
      client.pragma("writable_schema = RESET");
      client.unsafeMode(false);
    } finally {
      client.close();
    }
    expect(() => openRerailDatabase(path).$client.close()).toThrow(/holds neither/u);
    const after = new Database(path, { readonly: true });
    try {
      expect(after.pragma("user_version", { simple: true })).toBe(version);
    } finally {
      after.close();
    }
  });

  // A scan finds what the checkout already holds: none of it is the session's violation, nor a run of its rules.
  it("leaves a scan's violations and rules out of the session's history, and keeps them on the scan", async () => {
    const path = await temporaryDatabase();
    const database = openRerailDatabase(path);
    const store = new SqliteAuditStore(path);
    try {
      openSessions(path);
      const found = (ruleId: string) => ({
        id: ruleId, ruleId, clauseId: "clause", code: "even", mode: "steer", message: "m", path: "src/a.ts", captures: {}, variables: {},
      }) as CodeRuleViolation;
      const ongoing = store.start({
        sessionId: "s1", workspaceRoot: "/w", scope: "touched-files", mode: "steer", revision: 1, catalogRevision: null,
        ruleRevisions: [{ ruleId: "rule-a", revision: 1 }], paths: ["src/a.ts"],
      });
      store.finish(ongoing, { status: "completed", violations: [found("rule-a")], failures: [] });
      const scan = store.start({
        sessionId: "s1", workspaceRoot: "/w", scope: "repository", mode: "log", origin: "scan", revision: 1, catalogRevision: null,
        ruleRevisions: [{ ruleId: "rule-a", revision: 1 }, { ruleId: "rule-b", revision: 1 }], paths: [],
      });
      store.progress(scan, { violations: [found("rule-b")] });
      store.finish(scan, { status: "completed", violations: [found("rule-b"), found("rule-a")], failures: [] });

      expect(store.listViolationHistory({ since: 0 }).violations.map(entry => [entry.auditId, entry.violation.ruleId])).toEqual([[ongoing, "rule-a"]]);
      expect(store.ruleActivity(0)).toEqual(new Map([["rule-a", {
        violations: 1, loggedViolations: 0, sessions: 1, lastSeenAt: expect.any(Number), audits: 1, unattributedViolations: 0,
      }]]));
      expect(store.sessionsWithViolations(0)).toBe(1);
      const reader = new SqliteSessionReader(path);
      try {
        expect(reader.sessionPage({ limit: 10 }).sessions.find(session => session.sessionId === "s1"))
          .toMatchObject({ violationCount: 1, steeredViolations: 1 });
      } finally {
        reader.close();
      }
      expectMatchesOracle(path, database.$client);
      // `rerail scan` still reads what the scan found.
      expect(store.get(ongoing)?.origin).toBe("ongoing");
      expect(store.get(scan)).toMatchObject({ origin: "scan", violations: [{ ruleId: "rule-b" }, { ruleId: "rule-a" }] });
    } finally {
      store.close();
      database.$client.close();
    }
  });

  // A power cut or another program's write can leave a scan request's audit ids cut short, or another JSON value, which
  // the CHECK on the column refuses on a write: the step leaves that request out, so the audits it names stay the
  // session's history, as before the step, and names it; the file opens.
  it.each([
    ["every scan request's audit ids read", undefined],
    ["one scan request's audit ids are cut short", cutShort("audit_ids_json")],
    ["one scan request's audit ids are a JSON object", "json_object('id', json_extract(audit_ids_json, '$[0]'))"],
  ] as const)("marks the scans a file recorded before audits had an origin, and takes them out of its history (%s)", async (_, damaged) => {
    const path = await temporaryDatabase();
    const client = olderFile(path);
    const triggers = () => client.prepare("SELECT name, sql FROM sqlite_master WHERE type = 'trigger' ORDER BY name").all();
    const current = triggers();
    let requested: string[] = [];
    let repositoryAudit = "";
    let unread: string[] = [];
    try {
      // The file as the build before `audits-origin` left it: its triggers derive history from every audit, and it has
      // not run the step, nor `audit-attribution` after it.
      for (const { name, sql } of current as Array<{ name: string; sql: string }>) {
        if (!sql.includes(".origin = 'ongoing'")) continue;
        client.exec(`DROP TRIGGER \`${name}\`; ${sql.replaceAll(/ AND (NEW|OLD)\.origin = 'ongoing'/gu, "").replaceAll(/WHERE (NEW|OLD)\.origin = 'ongoing'\s+AND /gu, "WHERE ")}`);
      }
      expect(triggers()).not.toEqual(current);
      writeOlderHistory(client, 8, { sessionsOnly: true });
      client.prepare("UPDATE audits SET origin = 'ongoing'").run();
      // Scans it recorded: two by `rerail scan --session` and the first repository audit, whichever held violations; and
      // two more a second request names, whose stored audit ids a damaged write changed.
      const withViolations = client.prepare("SELECT audit_id FROM audits WHERE json_array_length(violations_json) > 0 ORDER BY audit_id LIMIT 5")
        .pluck().all() as string[];
      requested = withViolations.slice(0, 2);
      repositoryAudit = withViolations[2]!;
      unread = withViolations.slice(3, 5);
      const request = client.prepare(`INSERT INTO audit_requests (id, session_id, workspace_root, scope, mode, paths_json, status, created_at, audit_ids_json)
        VALUES (?, 's1', '/w', 'repository', 'log', '[]', 'completed', 1, ?)`);
      request.run("request", JSON.stringify(requested));
      if (damaged !== undefined) {
        request.run("damaged", JSON.stringify(unread));
        damage(client, { table: "audit_requests", column: "audit_ids_json", value: damaged, where: "id = 'damaged'" });
      }
      client.prepare(`INSERT INTO repository_audits (workspace_root, session_id, audit_id, status, started_at)
        VALUES ('/w', 's1', ?, 'completed', 1)`).run(repositoryAudit);
      client.prepare("DELETE FROM schema_migrations WHERE id IN ('audits-origin', 'audit-attribution')").run();
      // The older triggers derived the scans' violations: the case to repair.
      expect(client.prepare("SELECT count(*) AS n FROM audit_violations WHERE audit_id IN (?, ?, ?)").get(...requested, repositoryAudit)).not.toEqual({ n: 0 });
    } finally {
      client.close();
    }

    // An open that fails after the step leaves it unrecorded, so it names nothing; the next open runs the step again.
    expect(saidByFailedOpen(path, "audits-origin")).toEqual([]);
    const { database, said } = openSaying(path);
    try {
      expect(database.$client.prepare("SELECT audit_id FROM audits WHERE origin = 'scan' ORDER BY audit_id").pluck().all())
        .toEqual([...requested, repositoryAudit].sort());
      expect(database.$client.prepare("SELECT origin FROM audits WHERE audit_id IN (?, ?)").pluck().all(...unread)).toEqual(["ongoing", "ongoing"]);
      expect(database.$client.prepare("SELECT count(*) AS n FROM schema_migrations WHERE id = 'audits-origin'").get()).toEqual({ n: 1 });
      // The open names the request it left out, once: the file, the request and its session, and the column to mend.
      expect(said.map(line => [line.startsWith(`rerail: ${path}: `), line.includes(" scan request damaged of session s1: the audit_ids_json ")]))
        .toEqual(damaged === undefined ? [] : [[true, true]]);
      // The steps dropped the older triggers, and created none that derives the history.
      expect(triggersOf(database.$client)).toEqual(TRIGGERS);
      // The scans' findings the older triggers derived are gone: a scan recorded before decision 0801 has none.
      expect(database.$client.prepare("SELECT count(*) AS n FROM audit_violations JOIN audits USING (audit_id) WHERE audits.origin = 'scan'").get()).toEqual({ n: 0 });
      expectMatchesOracle(path, database.$client);
    } finally {
      database.$client.close();
    }
  }, UPGRADE_CASE_MS);

  // A file from before `audit-violations-checkout` holds no checkout on its derived violations: the step copies each
  // from its audit, so the same place in two checkouts stays two violations, and the recorder writes it from then on.
  it("gives each violation a file already holds its audit's checkout when it is upgraded, then keeps it current", async () => {
    const path = await temporaryDatabase();
    const client = olderFile(path);
    const triggers = () => client.prepare("SELECT name, sql FROM sqlite_master WHERE type = 'trigger' ORDER BY name").all();
    const current = triggers();
    try {
      writeOlderHistory(client, 11);
      // The file as the build before the step left it: no checkout column, nor the index on it, and its triggers, which
      // carry no checkout and which this build's DDL would keep had the step not dropped them.
      for (const { name } of current as Array<{ name: string }>) client.exec(`DROP TRIGGER \`${name}\``);
      client.exec(`DROP INDEX audit_violations_place;
        ALTER TABLE audit_violations DROP COLUMN workspace_root; ALTER TABLE audit_violations_staging DROP COLUMN workspace_root`);
      for (const { sql } of current as Array<{ sql: string }>) {
        client.exec(sql.replaceAll(/,\s*(?:NEW\.|kept\.|staged\.)?workspace_root/gu, "").replaceAll(" AND staged.workspace_root IS audit_violations.workspace_root", ""));
      }
      expect(triggers()).not.toEqual(current);
      client.prepare("DELETE FROM schema_migrations WHERE id = 'audit-violations-checkout'").run();
      // Some places were found in more than one checkout: the case the copied checkout keeps apart.
      expect(client.prepare(`SELECT count(*) FROM (SELECT 1 FROM audit_violations JOIN audits USING (audit_id)
        GROUP BY rule_id, violation_key HAVING count(DISTINCT audits.workspace_root) > 1)`).pluck().get()).toBeGreaterThan(0);
    } finally {
      client.close();
    }

    const { database } = openSaying(path);
    try {
      const unlike = database.$client.prepare(`SELECT count(*) AS n FROM audit_violations JOIN audits USING (audit_id)
        WHERE audit_violations.workspace_root IS NOT audits.workspace_root`);
      expect(unlike.get()).toEqual({ n: 0 });
      expect(triggersOf(database.$client)).toEqual(TRIGGERS);
      expectMatchesOracle(path, database.$client);
      const store = new SqliteAuditStore(path);
      try {
        for (const workspaceRoot of ["/w", "/w2"]) audited(store, { sessionId: "s1", mode: "steer", workspaceRoot }, [flagged("rule-a", "upgraded.ts")]);
      } finally {
        store.close();
      }
      expect(database.$client.prepare("SELECT workspace_root FROM audit_violations WHERE violation_key LIKE '%upgraded.ts%' ORDER BY workspace_root")
        .pluck().all()).toEqual(["/w", "/w2"]);
      expect(unlike.get()).toEqual({ n: 0 });
      expectMatchesOracle(path, database.$client);
    } finally {
      database.$client.close();
    }
  }, UPGRADE_CASE_MS);

  // A power cut or another program's write can leave an audit's stored list cut short (the CHECK on its violations
  // refuses that on a write; none holds its rule revisions), or with an item that is no object (no CHECK reads the
  // items): the backfill leaves out what of that audit does not read, names a list it left out, and the file opens.
  it.each([
    ["every audit's lists read", undefined, undefined],
    ["one audit's violations are cut short", { violations_json: cutShort("violations_json") }, "violations_json"],
    ["one audit's rule revisions are cut short", { rule_revisions_json: cutShort("rule_revisions_json") }, "rule_revisions_json"],
    // No step reads an audit's paths, but adding `audits.origin` with its CHECK makes SQLite check every row.
    ["one audit's paths are cut short", { paths_json: cutShort("paths_json") }, undefined],
    ["one audit's violations and rule revisions each end with a string", {
      violations_json: "json_insert(violations_json, '$[#]', 'no violation')", rule_revisions_json: "json_insert(rule_revisions_json, '$[#]', 'no revision')",
    }, undefined],
  ] as const)("fills the history from the audits a file already holds when it is upgraded, then records it (%s)", async (_, damaged, named) => {
    const path = await temporaryDatabase();
    let damagedAudit = "";
    let undamaged = { violations_json: "", rule_revisions_json: "" };
    const created = new Database(path);
    try {
      for (const statement of RERAIL_BASELINE_SCHEMA_STATEMENTS) created.exec(statement);
      created.pragma(`user_version = ${RERAIL_BASELINE_SCHEMA_VERSION}`);
    } finally {
      created.close();
    }
    const baseline = new Database(path);
    try {
      for (const [sessionId, repository] of SESSIONS) {
        baseline.prepare("INSERT INTO sessions (session_id, host, cwd, repository_id, started_at, ended_at) VALUES (?, 'codex', '/w', ?, 1, 2)")
          .run(sessionId, repository);
      }
      // Audits only an older Rerail wrote: the file has no derived tables or triggers yet.
      for (let index = 0; index < 40; index += 1) {
        const next = random(index + 10);
        baseline.prepare(`INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, revision, catalog_revision,
          rule_revisions_json, rule_provenance_json, paths_json, started_at, finished_at, status, violations_json, failures_json)
          VALUES (?, ?, '/w', 'touched-files', ?, 1, NULL, ?, '[]', '[]', ?, NULL, 'completed', ?, '[]')`)
          .run(`before-${index}`, SESSIONS[index % SESSIONS.length]![0], auditMode(next), JSON.stringify(revisions(next)), Math.floor(next() * 10_000), JSON.stringify(violations(next)));
      }
      // Scans among them: the upgrade fills history from every audit, then takes these out with no rollup trigger yet.
      baseline.prepare(`INSERT INTO audit_requests (id, session_id, workspace_root, scope, mode, paths_json, status, created_at, audit_ids_json)
        VALUES ('request', 's1', '/w', 'repository', 'log', '[]', 'completed', 1, '["before-0","before-3"]')`).run();
      baseline.prepare("INSERT INTO repository_audits (workspace_root, session_id, audit_id, status, started_at) VALUES ('/w', 's2', 'before-4', 'completed', 1)").run();
      // An ongoing audit with violations and rules is the one damaged.
      damagedAudit = baseline.prepare(`SELECT audit_id FROM audits WHERE audit_id NOT IN ('before-0', 'before-3', 'before-4')
        AND json_array_length(violations_json) > 0 AND json_array_length(rule_revisions_json) > 0 ORDER BY audit_id LIMIT 1`).pluck().get() as string;
      // Seeds that gave no such audit would damage none, and the case would test nothing.
      expect(damagedAudit).toMatch(/^before-\d+$/u);
      undamaged = baseline.prepare("SELECT violations_json, rule_revisions_json FROM audits WHERE audit_id = ?").get(damagedAudit) as typeof undamaged;
      for (const [column, value] of Object.entries(damaged ?? {})) damage(baseline, { table: "audits", column, value, where: `audit_id = '${damagedAudit}'` });
    } finally {
      baseline.close();
    }

    expect(saidByFailedOpen(path, "audit-history-derived-tables")).toEqual([]);
    const { database, said } = openSaying(path);
    try {
      expect(database.$client.prepare("SELECT audit_id FROM audits WHERE origin = 'scan' ORDER BY audit_id").pluck().all())
        .toEqual(["before-0", "before-3", "before-4"]);
      // The open names the list it left out, once: the file, the audit, and the column to mend.
      expect(said.map(line => [line.startsWith(`rerail: ${path}: `), line.includes(` ${damagedAudit}: the ${named} of its audits row `)]))
        .toEqual(named === undefined ? [] : [[true, true]]);
      // The writer the open returns checks every later write.
      expect(database.$client.pragma("ignore_check_constraints", { simple: true })).toBe(0);
      // What the damaged audit gave: nothing of the list the open named, and each distinct item of a list it did not, so
      // an item that is no object costs only itself.
      const read = (query: string, value: string): unknown[] => database.$client.prepare(query).all(value);
      expect(read("SELECT rule_id, violation_key FROM audit_violations WHERE audit_id = ? ORDER BY 1, 2", damagedAudit))
        .toEqual(named === "violations_json" ? [] : read(`SELECT DISTINCT json_extract(value, '$.ruleId') AS rule_id, ${KEY("value")} AS violation_key
          FROM json_each(?) ORDER BY 1, 2`, undamaged.violations_json));
      expect(read("SELECT rule_id FROM audit_rule_set_uses JOIN audit_rule_set_rules USING (rule_set_id) WHERE audit_id = ? ORDER BY 1", damagedAudit))
        .toEqual(named === "rule_revisions_json" ? [] : read("SELECT json_extract(value, '$.ruleId') AS rule_id FROM json_each(?) ORDER BY 1", undamaged.rule_revisions_json));
      // The oracle reads every audit's lists whole, so the damaged audit goes first, with what was derived from it: every
      // other audit's history is what reading every audit gives.
      if (damaged !== undefined) deleteAudit(database.$client, damagedAudit);
      expectMatchesOracle(path, database.$client);
      // Upgraded, the file takes audits the repository owns too.
      recordCheckouts(database.$client);
      writeHistory(path, 4);
      expectMatchesOracle(path, database.$client);
    } finally {
      database.$client.close();
    }
  }, UPGRADE_CASE_MS);
});
