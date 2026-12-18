/**
 * The history's queries (decision 0801, item 6): a rule's figures (`ruleActivity`), the sessions with violations, and
 * the violation history's pages. Callers read the history through these, not through SQL of their own.
 */
import { and, sql, type SQL } from "drizzle-orm";
import { z } from "zod";
import type { RerailDatabase } from "../storage/database.js";
import { decodeCursor, encodeCursor } from "../storage/page-cursor.js";
import { auditCountsForRules, changeOrigin, countsForRules, countsForRulesText, countsForSessions, listedInHistory, tieFinding } from "../storage/audit-history.js";
import { isStoredItem, nameOnce } from "../storage/stored-list.js";
import type { CodeRuleViolation } from "../code-rule/code-rule.js";
import type { AuditAttribution, LogReason } from "./audit.js";
import { auditClaimants, audits, auditRuleSetRules, auditRuleSetUses, auditViolations, sessions } from "../storage/schema.js";
import { auditColumnPlace, scopedSessions, scopedOwner, paging, type AuditSource, type Repository } from "./audit-source.js";

/**
 * What one rule's audits in a time range say about it; absent evidence is zeros, never a guess. A violation is the
 * rule broken at one place in one checkout (`violationIdentity`, decision 0793): each counts once however many audits
 * found it, so a rule's figure is the length of its list less its unattributed rows. Unattributed audits
 * (`AuditAttribution`) stay out of every figure but `unattributedViolations`.
 */
export interface RuleActivityTotals {
  violations: number;
  sessions: number;
  lastSeenAt: number | null;
  /** Distinct audits in range whose compiled rule set included this rule; 0 means never evaluated. */
  audits: number;
  /** Of `violations`, those every audit in range recorded in Log mode, the coding agent never told: the mode at the time, not the rule's mode now. */
  loggedViolations: number;
  /** Violations unattributed audits in range recorded and no agent's audit in range found, each once as for `violations`, counted apart. */
  unattributedViolations: number;
}

export const VIOLATION_OUTCOMES = ["logged", "steered", "declined"] as const;

/** The runtime supplies the matching (auditId, ruleId) pairs from receipts and notes. */
export type ViolationHistoryOutcomeFilter =
  | { kind: "logged" }
  | { kind: "declined"; declined: SQL }
  | { kind: "steered"; declined: SQL; delivered: SQL };

export interface HistoryIds {
  readonly ruleId: string | null;
  readonly sessionId: string | null;
}

export interface ViolationHistoryQuery {
  outcomeFilter?: (repositoryId: Repository, ids: HistoryIds) => ViolationHistoryOutcomeFilter;
  /** Epoch milliseconds; audits started at or after this instant. `0` means every audit. */
  since: number;
  ruleId?: string;
  /** The session's own audits, and the ties it is a claimant of. */
  sessionId?: string;
  /** Restrict to violations recorded in this checkout (`workspace_root`). */
  checkout?: string;
  /**
   * Only the violations whose finding shown (`ViolationHistoryEntry`) has this attribution, so a violation an agent's
   * audit found is not unattributed; audits recorded before attribution have none.
   */
  attribution?: AuditAttribution;
  limit?: number;
  /** The previous page's `nextCursor`; the first page without one. */
  cursor?: string;
}

export type NormalizedHistoryQuery = Omit<ViolationHistoryQuery, keyof HistoryIds> & HistoryIds;

export const normalizeHistoryId = (id: string | undefined) => id?.trim() || null;

/**
 * One finding of a violation: an audit's record of it (an `audit_violations` row), with the audit's start (`at`) and
 * session (null for a tie or the repository's own audit).
 */
export interface ViolationFinding {
  auditId: string;
  ruleId: string | null;
  sessionId: string | null;
  at: number;
  /** The coding agent was not told of it: the audit ran in Log mode, or the rule was in Log mode then. */
  logged: boolean;
}

/**
 * One violation (`violationIdentity`, decision 0793) with the finding that shows it: the newest an agent's audit made,
 * else the newest (`at`, its audit's start; `host` its session's coding agent, which a violation the repository's own
 * audit recorded has not). `findings` holds every finding of it the query matches, oldest first.
 */
export interface ViolationHistoryEntry {
  violation: CodeRuleViolation;
  sessionId: string | null;
  auditId: string;
  at: number;
  host: string | null;
  /** The coding agent was told of no finding of it: each was recorded in Log mode. */
  logged: boolean;
  findings: ViolationFinding[];
  /** The audit's attribution; null for one recorded before attribution. */
  attribution: AuditAttribution | null;
  /** Why the audit ran in Log mode; null for a Steer audit or one recorded before it. */
  logReason: LogReason | null;
}

export interface ViolationHistoryPage {
  violations: ViolationHistoryEntry[];
  /** Every violation the query matches, on every page: each once, however many findings of it it matches. */
  total: number;
  /** Where the next page starts; `null` on the last page. */
  nextCursor: string | null;
}

/**
 * Per-rule evidence from the audits in one time range, keyed by `ruleId` — which is the catalog
 * rule id byte-for-byte. Rules with no evidence at all are absent; the caller reconciles against
 * the catalog so that absence never has to be inferred from a missing row. Read from the audits'
 * facts (`audit-history.ts`), with no summary table: a rule's findings in range, in place order from
 * `audit_violations_place` alone, and the rule sets the audits in range compiled.
 *
 * A rule's violations are counted as decision 0793 ("What one violation is", docs/final-shape/decisions) defines
 * one: a rule broken at one place in one file in one checkout (`violationIdentity`). Only a person may change that
 * decision; a coding agent must not change this count to contradict it, and stops to ask a maintainer if a change
 * seems to need it. Every finding of a violation in range that counts (`countsForRules`) is one violation however
 * many audits recorded it, or sessions it was reported to; it is Log only when every such finding of it in range was.
 * Decision 0801 adds the findings a scan introduced on its branch, merged with agents' by that identity.
 *
 * A rule's sessions are those whose audits recorded one, and those that claimed a tie that did (`audit_claimants`; an
 * unattributed audit has no claimant): a tie belongs to no session, and each session that claimed it was steered for it.
 * In one repository's figures, both the tie and the session are that repository's. A scan's findings are no session's.
 *
 * Unattributed violations (audits recorded before decision 0801, of changes no agent claimed) are counted apart, by the
 * same identity: a place counts there only when every finding of it in range is unattributed and none counts.
 */
export function ruleActivity(database: RerailDatabase, since: number, repositoryId?: Repository, checkout?: string): Map<string, RuleActivityTotals> {
  const inCheckout = (alias: string) => (checkout === undefined ? sql`` : sql` AND ${sql.raw(`${alias}.workspace_root`)} = ${checkout}`);
  const usesJoin = checkout === undefined
    ? sql``
    : sql` JOIN ${audits} ON ${audits.auditId} = ${auditRuleSetUses.auditId} AND ${audits.workspaceRoot} = ${checkout}`;
  const rows = database.all<{
    ruleId: string;
    violations: number;
    sessions: number;
    lastSeenAt: number | null;
    audits: number;
    loggedViolations: number;
    unattributedViolations: number;
  }>(sql`
    WITH found AS MATERIALIZED (
      SELECT found.rule_id AS ruleId,
        max(${countsForRules("found")}) AS counted,
        min(CASE WHEN ${countsForRules("found")} THEN found.logged END) AS logged,
        coalesce(max(found.attribution = 'unattributed'), 0) AS unattributed,
        max(CASE WHEN ${countsForRules("found")} THEN found.started_at END) AS lastSeenAt
      FROM ${auditViolations} found INDEXED BY audit_violations_place
      WHERE found.rule_id IS NOT NULL AND found.started_at >= ${since}
        AND ${scopedOwner(sql`found.session_id`, sql`found.repository_id`, repositoryId)}${inCheckout("found")}
      GROUP BY found.rule_id, found.workspace_root, found.violation_key
    ),
    -- One row for each rule: its violations, those Log only (every counted finding logged), and the unattributed.
    violations AS (
      SELECT ruleId, sum(counted) AS violations, sum(counted AND logged = 1) AS loggedViolations,
        sum(NOT counted AND unattributed) AS unattributedViolations, max(lastSeenAt) AS lastSeenAt
      FROM found GROUP BY ruleId
    ),
    reached AS (
      SELECT own.rule_id AS ruleId, own.session_id AS sessionId
      FROM ${auditViolations} own INDEXED BY audit_violations_place
      WHERE own.rule_id IS NOT NULL AND own.session_id IS NOT NULL AND own.started_at >= ${since} AND ${countsForSessions("own")}
        AND ${scopedSessions(sql`own.session_id`, repositoryId)}${inCheckout("own")}
      UNION
      SELECT tied.rule_id, claim.session_id
      FROM ${auditViolations} tied INDEXED BY audit_violations_ties
      JOIN ${auditClaimants} claim ON claim.audit_id = tied.audit_id
      WHERE ${tieFinding("tied")} AND tied.rule_id IS NOT NULL AND tied.started_at >= ${since}
        AND ${scopedOwner(sql`tied.session_id`, sql`tied.repository_id`, repositoryId)} AND ${scopedSessions(sql`claim.session_id`, repositoryId)}${inCheckout("tied")}
    ),
    reach AS (
      SELECT ruleId, count(DISTINCT sessionId) AS sessions FROM reached GROUP BY ruleId
    ),
    uses AS (
      SELECT ${auditRuleSetUses.ruleSetId} AS ruleSetId, count(*) AS audits
      FROM ${auditRuleSetUses}${usesJoin}
      WHERE ${auditRuleSetUses.startedAt} >= ${since} AND ${auditCountsForRules("audit_rule_set_uses")}
        AND ${scopedOwner(auditRuleSetUses.sessionId, auditRuleSetUses.repositoryId, repositoryId)}
      GROUP BY ${auditRuleSetUses.ruleSetId}
    ),
    audited AS (
      SELECT ${auditRuleSetRules.ruleId} AS ruleId, sum(uses.audits) AS audits
      FROM uses JOIN ${auditRuleSetRules} ON ${auditRuleSetRules.ruleSetId} = uses.ruleSetId
      GROUP BY ${auditRuleSetRules.ruleId}
    ),
    measured AS (
      SELECT ruleId FROM violations WHERE violations > 0 OR unattributedViolations > 0
      UNION
      SELECT ruleId FROM audited
    )
    SELECT
      measured.ruleId AS ruleId,
      coalesce(violations.violations, 0) AS violations,
      coalesce(reach.sessions, 0) AS sessions,
      violations.lastSeenAt AS lastSeenAt,
      coalesce(audited.audits, 0) AS audits,
      coalesce(violations.loggedViolations, 0) AS loggedViolations,
      coalesce(violations.unattributedViolations, 0) AS unattributedViolations
    FROM measured
    LEFT JOIN violations ON violations.ruleId = measured.ruleId
    LEFT JOIN reach ON reach.ruleId = measured.ruleId
    LEFT JOIN audited ON audited.ruleId = measured.ruleId
  `);
  return new Map(rows.map(row => [row.ruleId, {
    violations: row.violations,
    sessions: row.sessions,
    lastSeenAt: row.lastSeenAt,
    audits: row.audits,
    loggedViolations: row.loggedViolations,
    unattributedViolations: row.unattributedViolations,
  }]));
}

/**
 * Distinct sessions with a violation from an audit started at or after `since`: of its own audits, or of a tie it
 * claimed (`audit_claimants`), as its row in `sessions_list` counts them. Its own are read by session and start; a
 * tie's through the ties' index. In one repository's count, both the tie and the session are that repository's.
 * Unattributed violations have no claimant, and a scan's belong to no session, so they count for no session.
 */
export function sessionsWithViolations(database: RerailDatabase, since: number, repositoryId?: Repository, checkout?: string): number {
  const inCheckout = (alias: string) => (checkout === undefined ? sql`` : sql` AND ${sql.raw(`${alias}.workspace_root`)} = ${checkout}`);
  return database.all<{ sessions: number }>(sql`
    SELECT count(*) AS sessions FROM (
      SELECT violation.session_id AS session_id FROM ${auditViolations} violation
      WHERE violation.started_at >= ${since} AND violation.session_id IS NOT NULL AND ${countsForSessions("violation")}
        AND ${scopedSessions(sql`violation.session_id`, repositoryId)}${inCheckout("violation")}
      UNION
      SELECT claim.session_id FROM ${auditViolations} violation INDEXED BY audit_violations_ties
      JOIN ${auditClaimants} claim ON claim.audit_id = violation.audit_id
      WHERE ${tieFinding("violation")} AND violation.started_at >= ${since}
        AND ${scopedOwner(sql`violation.session_id`, sql`violation.repository_id`, repositoryId)}
        AND ${scopedSessions(sql`claim.session_id`, repositoryId)}${inCheckout("violation")}
    )
  `)[0]?.sessions ?? 0;
}

/** A history row's place in newest-first order: audit start, then audit id (both descending), then report order. */
export const historyCursorSchema = z.tuple([z.number().int(), z.string(), z.number().int().nonnegative()]);

/** A row of the history's page: its stored violation as JSON text, NULL where its audit's text does not parse. */
export interface HistoryRow {
  payload: string | null;
  auditId: string;
  ordinal: number;
  sessionId: string | null;
  at: number;
  host: string | null;
  logged: number;
  /** The violation's findings, oldest first, as a JSON array of `[auditId, ruleId, sessionId, at, logged]`. */
  findings: string;
  attribution: AuditAttribution | null;
  logReason: LogReason | null;
}

/**
 * The violation a history row reads: the JSON text of its audit's stored item at its place, when that is a JSON
 * object. None for a row whose audit's text does not parse (its payload NULL) or holds another JSON value there, or
 * no item at all.
 */
export function rowViolation(row: HistoryRow): CodeRuleViolation | undefined {
  if (row.payload === null) return undefined;
  const value: unknown = JSON.parse(row.payload); // `->` gives JSON text, never anything else
  // The payload is this daemon's own serialized violation, re-read from the audit that wrote it.
  return isStoredItem(value, "object") ? value as CodeRuleViolation : undefined;
}

/**
 * The entries of the history's `rows` whose stored violation reads (`rowViolation`). A row whose audit's text holds
 * none there is left out, and the line that names the audit goes to the log once, so one damaged audit costs its own
 * violations, never the page.
 */
export function readableHistory(source: AuditSource, rows: readonly HistoryRow[]): ViolationHistoryPage["violations"] {
  const entries: ViolationHistoryPage["violations"] = [];
  for (const row of rows) {
    const violation = rowViolation(row);
    if (violation === undefined) {
      sayHistoryLeftOut(source, row.auditId);
      continue;
    }
    entries.push({
      violation,
      sessionId: row.sessionId,
      auditId: row.auditId,
      at: row.at,
      host: row.host,
      logged: row.logged === 1,
      findings: (JSON.parse(row.findings) as Array<[string, string | null, string | null, number, number]>)
        .map(([auditId, ruleId, sessionId, at, logged]) => ({ auditId, ruleId, sessionId, at, logged: logged === 1 })),
      attribution: row.attribution,
      logReason: row.logReason,
    });
  }
  return entries;
}

/** The line that names an audit whose violations the history leaves out (`readableHistory`), once for each audit (`auditColumnPlace`). */
export function sayHistoryLeftOut({ database, log }: AuditSource, auditId: string): void {
  const file = database.$client.name;
  // The column name the schema gives, so the line names the place a person mends.
  const column = audits.violations.name;
  nameOnce(log, { file, place: auditColumnPlace(auditId, column) }, `rerail: ${file}: the violation history leaves out `
    + `violations of audit ${auditId}: the ${column} of its row holds no JSON object for them, which only a damaged file or a hand edit leaves.\n`);
}

/**
 * The findings `query` asks for, as a condition on `row`, an `audit_violations` row: its range, owner, rule and
 * session, not its attribution, which a violation takes from the finding it is shown by. A session's are its own
 * audits' and those of the ties it claimed (`audit_claimants`), which no session owns. `since` false leaves the range
 * out, for a row another term already holds within it.
 */
export function historyMatching(query: NormalizedHistoryQuery, repositoryId: Repository, row: string, since = true): SQL {
  const column = (name: string) => sql.raw(`${row}.${name}`);
  const { ruleId, sessionId } = query;
  const checkout = query.checkout?.trim() || null;
  const claimed = sql`(${column("session_id")} IS NULL AND ${column("audit_id")} IN (
    SELECT ${auditClaimants.auditId} FROM ${auditClaimants} WHERE ${auditClaimants.sessionId} = ${sessionId}))`;
  return and(
    since ? sql`${column("started_at")} >= ${query.since}` : undefined,
    listedInHistory(row),
    scopedOwner(column("session_id"), column("repository_id"), repositoryId),
    ruleId === null ? undefined : sql`${column("rule_id")} = ${ruleId}`,
    checkout === null ? undefined : sql`${column("workspace_root")} = ${checkout}`,
    // A session's findings are its changes': a scan it ran found what the checkout holds, which no agent made.
    sessionId === null ? undefined : sql`(${column("session_id")} = ${sessionId} OR ${claimed}) AND ${changeOrigin(row)}`,
  ) ?? sql`1 = 1`;
}

/** `other` is a finding of `row`'s violation (`violationIdentity`): the same rule, checkout and key. */
export const samePlace = (other: string, row: string) =>
  sql.raw(`${other}.rule_id IS ${row}.rule_id AND ${other}.workspace_root IS ${row}.workspace_root AND ${other}.violation_key = ${row}.violation_key`);

/**
 * `newer` comes after `row` in the order findings are listed in, newest first: started later, then by audit and place.
 * Its first term bounds the `audit_violations_place` probe at `row`'s time.
 */
export const newerThan = (newer: string, row: string) => sql.raw(`(${newer}.started_at >= ${row}.started_at AND (${newer}.started_at > ${row}.started_at
  OR ${newer}.audit_id > ${row}.audit_id OR (${newer}.audit_id = ${row}.audit_id AND ${newer}.ordinal < ${row}.ordinal)))`);

/**
 * Whether `shown` is the finding its violation is shown by: of the violation's findings `query` matches, its newest an
 * agent's audit made, else its newest, so exactly one is. Two `audit_violations_place` probes: no finding as much an
 * agent's is newer, a seek from `shown`'s time on, which `shown` being in range keeps in range; and, for an unattributed
 * one, no agent's finding in range at all.
 */
export const shownFinding = (query: NormalizedHistoryQuery, repositoryId: Repository) => sql`NOT EXISTS (
  SELECT 1 FROM ${auditViolations} better INDEXED BY audit_violations_place
  WHERE ${samePlace("better", "shown")} AND ${newerThan("better", "shown")} AND ${sql.raw(`${countsForRulesText("better")} >= ${countsForRulesText("shown")}`)}
    AND ${historyMatching(query, repositoryId, "better", false)})
  AND (${sql.raw(countsForRulesText("shown"))} OR NOT EXISTS (
  SELECT 1 FROM ${auditViolations} better INDEXED BY audit_violations_place
  WHERE ${samePlace("better", "shown")} AND ${sql.raw(countsForRulesText("better"))} AND ${historyMatching(query, repositoryId, "better")}))`;

/** Whether any in-range finding of the shown violation meets `condition`. */
export const historyOutcomeHas = (query: NormalizedHistoryQuery, repositoryId: Repository, condition: SQL) => sql`EXISTS (
  SELECT 1 FROM ${auditViolations} outcome_member INDEXED BY audit_violations_place
  WHERE ${samePlace("outcome_member", "shown")} AND ${historyMatching(query, repositoryId, "outcome_member")}
    AND outcome_member.logged = 0 AND ${condition})`;

/** Test the violation's outcome without changing which finding shows it or dropping any of its findings. */
export function historyOutcomeMatching(query: NormalizedHistoryQuery, repositoryId: Repository): SQL {
  const filter = query.outcomeFilter?.(repositoryId, query);
  if (filter === undefined) return sql`1 = 1`;
  const attributed = sql.raw(countsForRulesText("shown"));
  if (filter.kind === "logged") return sql`${attributed} AND NOT ${historyOutcomeHas(query, repositoryId, sql`1 = 1`)}`;
  const pair = sql`(outcome_member.audit_id, outcome_member.rule_id)`;
  const declined = historyOutcomeHas(query, repositoryId, sql`${pair} IN (${filter.declined})`);
  if (filter.kind === "declined") return sql`${attributed} AND ${declined}`;
  const delivered = historyOutcomeHas(query, repositoryId, sql`${pair} IN (${filter.delivered})`);
  return sql`${attributed} AND ${delivered} AND NOT ${declined}`;
}

/**
 * How many violations `query` matches, each once: the distinct places of its findings, read in place order from the
 * place index alone, or for a session's short history by session; with `attribution`, those whose finding shown has
 * it, as the page shows them.
 */
export function historyTotal(query: NormalizedHistoryQuery, repositoryId: Repository): SQL {
  const matching = sql`${historyMatching(query, repositoryId, "shown")} AND ${historyOutcomeMatching(query, repositoryId)}`;
  const walk = query.sessionId !== null ? sql`` : sql.raw("INDEXED BY audit_violations_place");
  if (query.attribution === undefined) {
    return sql`SELECT count(*) AS total FROM (SELECT DISTINCT shown.rule_id, shown.workspace_root, shown.violation_key
      FROM ${auditViolations} shown ${walk} WHERE ${matching})`;
  }
  // A violation is shown by an unattributed finding exactly when no agent's audit found it.
  if (query.attribution === "unattributed") {
    return sql`SELECT count(*) AS total FROM (SELECT 1 FROM ${auditViolations} shown ${walk} WHERE ${matching}
      GROUP BY shown.rule_id, shown.workspace_root, shown.violation_key HAVING max(${sql.raw(countsForRulesText("shown"))}) = 0)`;
  }
  return sql`SELECT count(*) AS total FROM ${auditViolations} shown
    WHERE ${matching} AND shown.attribution = ${query.attribution} AND ${shownFinding(query, repositoryId)}`;
}

/**
 * The violations whose finding shown (the `shown` row: its `started_at`, `audit_id` and `ordinal`) comes after
 * `cursor`'s place in newest-first order, as a condition; every one without a cursor.
 */
export function historyContinuing(cursor: string | undefined): SQL {
  if (cursor === undefined) return sql`1 = 1`;
  const after = decodeCursor(cursor, historyCursorSchema);
  return sql`(
    shown.started_at < ${after[0]}
    OR (shown.started_at = ${after[0]} AND (shown.audit_id < ${after[1]}
      OR (shown.audit_id = ${after[1]} AND shown.ordinal > ${after[2]})))
  )`;
}

/**
 * The index the page walks findings newest first by, so it stops at its last violation: by rule for a rule's, by time
 * for the whole history, where the owner test is one of two indexes and would read every finding before sorting.
 * A session's history is short, with a rule or not; the planner reads it by session.
 */
export function historyWalk({ ruleId, sessionId }: HistoryIds): SQL {
  if (sessionId !== null) return sql``;
  return sql.raw(ruleId !== null ? "INDEXED BY audit_violations_rule_started" : "INDEXED BY audit_violations_started");
}

/**
 * The page of `rows`, read `limit` and one more: the first `limit` rows' readable entries (`readableHistory`), and a
 * cursor after the last of those rows, readable or not, when the one more exists.
 */
export function historyPage(source: AuditSource, rows: readonly HistoryRow[], limit: number, total: number): ViolationHistoryPage {
  const shown = rows.slice(0, limit);
  const last = shown.at(-1);
  return {
    violations: readableHistory(source, shown),
    total,
    nextCursor: rows.length > limit && last !== undefined ? encodeCursor([last.at, last.auditId, last.ordinal]) : null,
  };
}

/**
 * Violations newest first, each once (`violationIdentity`, decision 0793): the findings the query matches, grouped by
 * the violation they are of, each shown by its newest finding an agent's audit made, else its newest (`shownFinding`),
 * with every finding of it oldest first. The findings are read newest first and one is kept when it is the finding its
 * violation is shown by, so a page reads only as far as its last violation, however long the history. Pages continue
 * from `cursor`, the place of the last violation's finding shown; only the shown findings read their payload from
 * `audits.violations_json`. A violation whose shown finding does not read is left out (`readableHistory`); the cursor
 * and the total still count it, so a readable violation's page, place and total are those it has with every audit
 * readable.
 */
export function listViolationHistory(source: AuditSource, input: ViolationHistoryQuery, repositoryId?: Repository): ViolationHistoryPage {
  const query: NormalizedHistoryQuery = {
    ...input, ruleId: normalizeHistoryId(input.ruleId), sessionId: normalizeHistoryId(input.sessionId),
  };
  const { database } = source;
  const { limit } = paging(query);
  const attribution = query.attribution === undefined ? sql`1 = 1` : sql`shown.attribution = ${query.attribution}`;
  // The page and its total from one snapshot, so a commit between them cannot make them disagree. Each audit on the
  // page has its text tested once (`held`), and only a text that parses is read at each row's place, with `->`, the one
  // JSON call a row makes on it: `json_extract` raises on text that does not parse, and each further call on a row
  // costs another pass over the audit's text, a page of a 2 MB list twice its time.
  const { rows, total } = database.transaction(() => ({
    rows: database.all<HistoryRow>(sql`
    WITH page AS MATERIALIZED (
      SELECT shown.audit_id, shown.ordinal, shown.session_id, shown.started_at, shown.attribution,
        shown.rule_id, shown.workspace_root, shown.violation_key
      FROM ${auditViolations} shown ${historyWalk(query)}
      WHERE ${historyMatching(query, repositoryId, "shown")} AND ${attribution} AND ${historyContinuing(query.cursor)}
        AND ${shownFinding(query, repositoryId)} AND ${historyOutcomeMatching(query, repositoryId)}
      ORDER BY shown.started_at DESC, shown.audit_id DESC, shown.ordinal
      LIMIT ${limit + 1}
    ),
    -- Each page violation's findings, one place probe each.
    members AS MATERIALIZED (
      SELECT page.audit_id AS page_audit, page.ordinal AS page_ordinal, member.audit_id, member.ordinal, member.rule_id,
        member.session_id, member.started_at, member.logged
      FROM page CROSS JOIN ${auditViolations} member INDEXED BY audit_violations_place ON ${samePlace("member", "page")}
      WHERE ${historyMatching(query, repositoryId, "member")}
    ),
    held AS MATERIALIZED (
      SELECT ${audits.auditId} AS audit_id, json_valid(${audits.violations}) AS readable FROM ${audits}
      WHERE ${audits.auditId} IN (SELECT audit_id FROM page)
    )
    SELECT
      (CASE WHEN held.readable THEN ${audits.violations} -> ('$[' || page.ordinal || ']') END) AS payload,
      page.audit_id AS auditId, page.ordinal AS ordinal, page.session_id AS sessionId, page.started_at AS at,
      ${sessions.host} AS host, page.attribution AS attribution, ${audits.logReason} AS logReason,
      (SELECT min(each.logged) FROM members each WHERE each.page_audit = page.audit_id AND each.page_ordinal = page.ordinal) AS logged,
      (SELECT json_group_array(json_array(each.audit_id, each.rule_id, each.session_id, each.started_at, each.logged))
        FROM (SELECT * FROM members each WHERE each.page_audit = page.audit_id AND each.page_ordinal = page.ordinal
          ORDER BY each.started_at, each.audit_id, each.ordinal) each) AS findings
    FROM page
    JOIN held ON held.audit_id = page.audit_id
    JOIN ${audits} ON ${audits.auditId} = page.audit_id
    LEFT JOIN ${sessions} ON ${sessions.sessionId} = page.session_id
    ORDER BY page.started_at DESC, page.audit_id DESC, page.ordinal
  `),
    total: database.all<{ total: number }>(historyTotal(query, repositoryId))[0]?.total ?? 0,
  }));
  return historyPage(source, rows, limit, total);
}
