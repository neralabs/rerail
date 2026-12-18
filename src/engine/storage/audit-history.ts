import type { Statement } from "better-sqlite3";
import { sql, type SQL } from "drizzle-orm";
import { CHANGE_ORIGINS, SCAN_ORIGINS } from "../audit/audit.js";
import type { RerailDatabase } from "./database.js";
import { inList } from "./schema.js";
import { holdsTable } from "./table-probe.js";

/**
 * The audit history's facts (decision 0801): the rows `audit_violations` and `audit_rule_set_uses` hold for each audit,
 * and the definitions the history's queries share. The audit recorder (`SqliteAuditStore`) writes the rows in the
 * transaction that writes the audit (`recordFindings`, `recordRuleSetUse`), and an audit's rows go with it, whoever
 * deletes it (`audits_facts_delete`); no trigger derives them. A Rerail older than the schema step that dropped the triggers
 * (`state-based-history`, which raises the floor) cannot open the file, so every writer of `audits` is this code.
 *
 * Every audit gets rows, of any origin (`AuditOrigin`). Which rows a figure counts is a condition in the query that
 * reads them (`countsForRules`, `countsForSessions`), not a choice made when they are written: changing what counts
 * changes the query, never the stored rows.
 *
 * Each row carries its audit's owner: `session_id`, or with none the repository `repository_id` names (`schema.ts`).
 */

/**
 * The place of a violation within its rule: clause, path, span and code. An audit that records the same place twice
 * keeps one copy. The path is as the audit's folder has it, so one path in two worktrees is one key: a violation is the
 * key with its rule and checkout (`violationIdentity`, decision 0793). `json_extract` renders `span` as its JSON text,
 * the serialized form the key needs.
 */
export function violationKeySql(value: string): string {
  return `coalesce(json_extract(${value}, '$.clauseId'), '') || char(31)`
    + ` || coalesce(json_extract(${value}, '$.path'), '') || char(31)`
    + ` || coalesce(json_extract(${value}, '$.span'), '') || char(31)`
    + ` || coalesce(json_extract(${value}, '$.code'), '')`;
}

/**
 * One violation, as decision 0793 ("What one violation is", docs/final-shape/decisions) defines it: a rule broken at
 * one place in one file in one checkout. Only a person may change that decision; a coding agent must not change this
 * identity, or a count built on it, to contradict it. If a change seems to need it, stop and ask a maintainer.
 *
 * The identity is the rule, the checkout the finding's audit checked (`workspace_root`, the audit's) and the place
 * within it (`violation_key`: clause, path, span and code, `violationKeySql`). The span is kept, so two breaks of one
 * rule in one file stay two. A finding is one audit's record of a violation (an `audit_violations` row): checking the
 * place again, or reporting it to more sessions, adds a finding, never another violation. `violation` names an
 * `audit_violations` row; the few findings stored without a rule share an empty one.
 */
export function violationIdentity(violation: string): SQL {
  return sql.raw(`(coalesce(${violation}.rule_id, '') || char(30) || coalesce(${violation}.workspace_root, '') || char(30) || ${violation}.violation_key)`);
}

/**
 * Each of `audit`'s violations (`audit` names its row in `from`, which reads `json_each(<audit>.violations_json)` as
 * `violation`) where `where` holds: its `ordinal`, `rule_id` and `violation_key`, which `copy` of that (rule, key) in
 * the audit it is, `logged`, and a scan's `fingerprint` and `at_merge_base`. A violation is logged, the coding agent not
 * told, when the audit ran in Log mode, where it tells the agent nothing whatever its rules' modes, or when any copy's
 * rule was in Log mode. The audit's `mode` never changes after its insert. The history keeps the first copy of each;
 * the remote sink sends a scan's violations by the same rows.
 */
export function violationCopiesSql(audit: string, from: string, where: string): string {
  const key = violationKeySql("violation.value");
  return `SELECT
        violation.key AS ordinal,
        json_extract(violation.value, '$.ruleId') AS rule_id,
        ${key} AS violation_key,
        row_number() OVER copies AS copy,
        ${audit}.mode = 'log' OR max(coalesce(json_extract(violation.value, '$.mode') = 'log', 0)) OVER copies AS logged,
        json_extract(violation.value, '$.fingerprint') AS fingerprint,
        json_extract(violation.value, '$.atMergeBase') AS at_merge_base
      FROM ${from}
      WHERE ${where}
      -- The whole partition: with ORDER BY alone the frame would end at the current row, and the first copy, the one
      -- kept, would see only its own rule's mode.
      WINDOW copies AS (PARTITION BY json_extract(violation.value, '$.ruleId'), ${key}
        ORDER BY violation.key ROWS BETWEEN UNBOUNDED PRECEDING AND UNBOUNDED FOLLOWING)`;
}

/** Whether `row`'s origin is one of `origins`, as SQL text. */
const originIn = (row: string, origins: readonly string[]): string => `${row}.origin IN (${inList(origins)})`;

/** Whether `row` is of a change an agent was attributed, as SQL text. */
const attributedChange = (row: string): string => `(${originIn(row, CHANGE_ORIGINS)} AND ${row}.attribution IS NOT 'unattributed')`;

/** Whether `row` is a scan's finding the branch introduced (`at_merge_base` false), as SQL text. */
const introducedByBranch = (row: string): string => `(${originIn(row, SCAN_ORIGINS)} AND ${row}.at_merge_base = 0)`;

/** Whether `row` (an audit, or a fact of one) is of a change: an agent's, Rerail's rollback of one, or an older audit's. */
export const changeOrigin = (row: string): SQL => sql.raw(originIn(row, CHANGE_ORIGINS));

/**
 * Whether the finding `row` (an `audit_violations` row) counts in a rule's and a repository's figures and lists. A change's
 * finding counts unless no agent claimed the change (`unattributed`, which only audits recorded before decision 0801
 * have); a scan's counts only when the branch introduced it (`at_merge_base` false), never when the merge base holds it
 * or nothing was compared (decision 0801's answers, 2026-12-17). Decision 0793's identity then makes every counted
 * finding of one place one violation, whoever's audit found it. As SQL text, for a condition built of others.
 */
export const countsForRulesText = (row: string): string => `(${attributedChange(row)} OR ${introducedByBranch(row)})`;

/** `countsForRulesText` as a condition. */
export const countsForRules = (row: string): SQL => sql.raw(countsForRulesText(row));

/**
 * Whether the finding `row` is in the violation history's lists at all: every change's, the unattributed ones included
 * (listed apart), and a scan's the branch introduced. A scan's finding the merge base holds, or one nothing was compared
 * for, is kept as a fact and listed nowhere.
 */
export const listedInHistory = (row: string): SQL => sql.raw(`(${originIn(row, CHANGE_ORIGINS)} OR ${introducedByBranch(row)})`);

/**
 * Whether the finding `row` counts in a session's figures: a change's that an agent was attributed. A scan's never does,
 * as no agent made what it found. A session holds its own audits' findings and those of the ties it claimed.
 */
export const countsForSessions = (row: string): SQL => sql.raw(attributedChange(row));

/** Whether `row` is a tie's finding: a change several agents claimed, which belongs to no session. */
export const tieFinding = (row: string): SQL => sql.raw(`${row}.attribution = 'tie'`);

/**
 * Whether the audit `row` (an audit, or its rule set's use) counts as an audit of its rules in a rule's figures: a
 * change's an agent was attributed, as on main. A scan checks its rules too, but it runs at each session's end and with
 * each `rerail scan`, so counting it would make the figure count scans, not agents' changes; the dashboard's figures
 * stay as they were.
 */
export const auditCountsForRules = (row: string): SQL => sql.raw(attributedChange(row));

/**
 * Each column of an `audit_violations` row: its name, the value `violationRows` gives it (`audit` the audit's row,
 * `entry` its finding's, `violationCopiesSql`), and its type in `temp.audit_findings`. Every statement that writes or
 * compares the rows names its columns from here.
 */
const VIOLATION_FIELDS: readonly { readonly column: string; readonly value: string; readonly type: string }[] = [
  { column: "audit_id", value: "audit.audit_id", type: "text NOT NULL" },
  { column: "ordinal", value: "entry.ordinal", type: "integer PRIMARY KEY" },
  { column: "session_id", value: "audit.session_id", type: "text" },
  { column: "started_at", value: "audit.started_at", type: "integer NOT NULL" },
  { column: "rule_id", value: "entry.rule_id", type: "text" },
  { column: "violation_key", value: "entry.violation_key", type: "text NOT NULL" },
  { column: "logged", value: "entry.logged", type: "integer NOT NULL" },
  { column: "repository_id", value: "audit.repository_id", type: "text" },
  { column: "attribution", value: "audit.attribution", type: "text" },
  { column: "workspace_root", value: "audit.workspace_root", type: "text" },
  { column: "origin", value: "audit.origin", type: "text NOT NULL" },
  {
    column: "rule_revision", type: "integer",
    value: `(SELECT json_extract(revision.value, '$.revision')
      FROM json_each(CASE WHEN json_valid(audit.rule_revisions_json) THEN audit.rule_revisions_json ELSE '[]' END) revision
      WHERE json_extract(revision.value, '$.ruleId') = entry.rule_id LIMIT 1)`,
  },
  { column: "fingerprint", value: "entry.fingerprint", type: "text" },
  { column: "at_merge_base", value: "entry.at_merge_base", type: "integer" },
];

/** The columns of `VIOLATION_FIELDS`, each prefixed with `row.` when `row` is given. */
const violationColumns = (row?: string): string => VIOLATION_FIELDS.map(({ column }) => row === undefined ? column : `${row}.${column}`).join(", ");

/**
 * The rows of audit `:audit` (`audit` in `from`) from its entries at ordinal `from` on, each (rule, key) once, at its
 * first copy (`violationCopiesSql`), with the audit's owner, attribution, origin and checkout, and its rule's revision.
 */
const violationRows = (from: string): string => `SELECT ${VIOLATION_FIELDS.map(({ column, value }) => `${value} AS ${column}`).join(",\n    ")}
    FROM audits audit, (
      ${violationCopiesSql("audit", "audits audit, json_each(audit.violations_json) violation", `audit.audit_id = :audit AND violation.key >= ${from}`)}
    ) entry
    WHERE audit.audit_id = :audit AND entry.copy = 1`;

/** A statement the recorder runs, and the parameters it takes. */
interface FactStatement {
  readonly text: string;
  readonly parameters: "none" | "audit" | "audit and from";
}

/**
 * The audit's rows computed again from what it records now, kept in `temp.audit_findings` (`FRESH_FINDINGS`, made once
 * on each connection): a row that is the same stays as it is, with its rowid, which orders findings of one moment
 * (`session-store.ts`), so a finish that repeats the last progress write changes nothing. A row no longer found goes;
 * one new is added.
 */
const FRESH_FINDINGS = `CREATE TEMP TABLE IF NOT EXISTS audit_findings (${VIOLATION_FIELDS.map(({ column, type }) => `${column} ${type}`).join(", ")})`;
const REPLACE_VIOLATIONS: readonly FactStatement[] = [
  { text: "DELETE FROM temp.audit_findings", parameters: "none" },
  { text: `INSERT INTO temp.audit_findings (${violationColumns()}) ${violationRows("0")}`, parameters: "audit" },
  {
    text: `DELETE FROM audit_violations WHERE audit_id = :audit AND NOT EXISTS (SELECT 1 FROM temp.audit_findings fresh
    WHERE ${VIOLATION_FIELDS.filter(({ column }) => column !== "audit_id").map(({ column }) => `fresh.${column} IS audit_violations.${column}`).join("\n      AND ")})`,
    parameters: "audit",
  },
  {
    text: `INSERT INTO audit_violations (${violationColumns()}) SELECT ${violationColumns("fresh")} FROM temp.audit_findings fresh
    WHERE NOT EXISTS (SELECT 1 FROM audit_violations kept WHERE kept.audit_id = :audit AND kept.ordinal = fresh.ordinal)`,
    parameters: "audit",
  },
  { text: "DELETE FROM temp.audit_findings", parameters: "none" },
];

/**
 * An append, as a running scan's cumulative `progress` writes are: only the entries from `:from` on are read. A (rule,
 * key) new to the audit gets its row; one the audit already has keeps its first copy, and becomes `logged` when a new
 * copy was in Log mode.
 */
const APPEND_VIOLATIONS: readonly FactStatement[] = [
  {
    text: `UPDATE audit_violations SET logged = 1 WHERE audit_id = :audit AND logged = 0 AND EXISTS (
    SELECT 1 FROM (${violationRows(":from")}) added
    WHERE added.logged = 1 AND added.rule_id IS audit_violations.rule_id AND added.violation_key = audit_violations.violation_key)`,
    parameters: "audit and from",
  },
  {
    text: `INSERT INTO audit_violations (${violationColumns()})
    SELECT ${violationColumns("added")} FROM (${violationRows(":from")}) added
    WHERE NOT EXISTS (SELECT 1 FROM audit_violations kept INDEXED BY audit_violations_audit_key
      WHERE kept.audit_id = :audit AND kept.rule_id IS added.rule_id AND kept.violation_key = added.violation_key)`,
    parameters: "audit and from",
  },
];

/** Each connection's statements, prepared once, and its `temp.audit_findings`: the recorder runs them with every audit it writes. */
const prepared = new WeakMap<object, Map<string, Statement>>();

function statement(database: RerailDatabase, text: string): Statement {
  let statements = prepared.get(database.$client);
  if (statements === undefined) {
    // A temporary table is the connection's own: made with its first statement, before any statement that reads it.
    database.$client.exec(FRESH_FINDINGS);
    prepared.set(database.$client, (statements = new Map()));
  }
  let found = statements.get(text);
  if (found === undefined) statements.set(text, (found = database.$client.prepare(text)));
  return found;
}

/** Runs `facts` in order for audit `audit`, entries from `from` on where a statement reads them. */
function runFacts(database: RerailDatabase, facts: readonly FactStatement[], audit: string | Buffer, from?: number): void {
  for (const { text, parameters } of facts) {
    const run = statement(database, text);
    if (parameters === "none") run.run();
    else if (parameters === "audit") run.run({ audit });
    else run.run({ audit, from });
  }
}

/**
 * Writes the `audit_violations` rows of audit `auditId` from what it records now, inside the caller's write
 * transaction. `appendedFrom`: the audit held that many entries before this write, and the write only added entries
 * after them (`onlyAppends`), so only those are read (`APPEND_VIOLATIONS`); otherwise every row is computed again.
 */
export function recordFindings(database: RerailDatabase, auditId: string | Buffer, appendedFrom?: number): void {
  // A list a power cut or another program's write left unreadable names no finding: the facts recorded from it before stay.
  const readable = statement(database, "SELECT json_valid(violations_json) FROM audits WHERE audit_id = ?").pluck().get(auditId);
  if (readable !== 1) return;
  if (appendedFrom === undefined || appendedFrom === 0) runFacts(database, REPLACE_VIOLATIONS, auditId);
  else runFacts(database, APPEND_VIOLATIONS, auditId, appendedFrom);
}

/**
 * How many entries audit `auditId` held, when `next`, a JSON array's text, only appends to them; undefined otherwise.
 * JSON values delimit themselves, so when the old array's text, less its closing bracket, begins the new one before a
 * comma, the new array begins with the old entries, unchanged. Asked of SQLite, so the stored text never leaves it.
 */
export function onlyAppends(database: RerailDatabase, auditId: string, next: string): number | undefined {
  const row = statement(database, `SELECT CASE WHEN json_valid(violations_json) THEN json_array_length(violations_json) END AS held,
      json_valid(violations_json) AND length(:next) > length(violations_json) AND (violations_json = '[]' OR substr(:next, 1, length(violations_json)) = substr(violations_json, 1, length(violations_json) - 1) || ',') AS appended
    FROM audits WHERE audit_id = :audit`).get({ next, audit: auditId }) as { held: number; appended: number } | undefined;
  return row?.appended === 1 ? row.held : undefined;
}

/**
 * Records the rule set audit `auditId` compiled (`audit_rule_set_uses`), creating the set and its members unless they
 * exist, inside the caller's write transaction: one row for every audit, with its owner, start, origin and attribution.
 */
export function recordRuleSetUse(database: RerailDatabase, auditId: string): void {
  const audit = statement(database, "SELECT rule_revisions_json AS list FROM audits WHERE audit_id = ?").get(auditId) as { list: string } | undefined;
  if (audit === undefined) return;
  statement(database, "INSERT INTO audit_rule_sets (rule_revisions_json) SELECT :list WHERE NOT EXISTS (SELECT 1 FROM audit_rule_sets WHERE rule_revisions_json = :list)").run({ list: audit.list });
  statement(database, `INSERT INTO audit_rule_set_rules (rule_set_id, rule_id)
    SELECT DISTINCT rule_set.rule_set_id, json_extract(revision.value, '$.ruleId')
    FROM audit_rule_sets rule_set, json_each(rule_set.rule_revisions_json) revision
    WHERE rule_set.rule_revisions_json = :list AND json_valid(rule_set.rule_revisions_json)
      AND json_extract(revision.value, '$.ruleId') IS NOT NULL
      AND NOT EXISTS (SELECT 1 FROM audit_rule_set_rules member WHERE member.rule_set_id = rule_set.rule_set_id)`).run({ list: audit.list });
  statement(database, "DELETE FROM audit_rule_set_uses WHERE audit_id = ?").run(auditId);
  statement(database, `INSERT INTO audit_rule_set_uses (audit_id, session_id, started_at, rule_set_id, repository_id, origin, attribution)
    SELECT audit.audit_id, audit.session_id, audit.started_at, rule_set.rule_set_id, audit.repository_id, audit.origin, audit.attribution
    FROM audits audit JOIN audit_rule_sets rule_set ON rule_set.rule_revisions_json = audit.rule_revisions_json
    WHERE audit.audit_id = ?`).run(auditId);
}

/**
 * Writes every fact of audit `auditId` again from what it records now: its rule set's use and its findings. For a
 * writer that changed an audit's row itself, as `rerail scrub` and tests that date an audit do; the recorder writes
 * each fact when it writes the audit.
 */
export function recordAuditFacts(database: RerailDatabase, auditId: string): void {
  recordRuleSetUse(database, auditId);
  recordFindings(database, auditId);
}

/** Applied, in order, after the tables on every open; a build that changes one drops it in a migration step first. */
export const AUDIT_TRIGGER_STATEMENTS: readonly string[] = [
  // An audit's facts go with it, whoever deletes it: `rerail reset`, a session's history, scrub's statement. It derives
  // no row; the recorder writes every one (decision 0801).
  `CREATE TRIGGER IF NOT EXISTS \`audits_facts_delete\` AFTER DELETE ON \`audits\`
  BEGIN
  DELETE FROM audit_violations WHERE audit_id = OLD.audit_id;
  DELETE FROM audit_rule_set_uses WHERE audit_id = OLD.audit_id;
  END`,
  // A stored rule provenance goes with the last audit that names it, so `rerail reset` leaves none of a repository's
  // behind, whichever build deletes the audits.
  `CREATE TRIGGER IF NOT EXISTS \`audits_rule_provenance_delete\` AFTER DELETE ON \`audits\`
  WHEN OLD.rule_provenance_id IS NOT NULL
  BEGIN
  DELETE FROM audit_rule_provenances WHERE provenance_id = OLD.rule_provenance_id
    AND NOT EXISTS (SELECT 1 FROM audits WHERE rule_provenance_id = OLD.rule_provenance_id);
  END`,
];

/** The schema step that made the recorder the writer of an audit's facts and dropped the triggers that derived them. */
export const STATE_BASED_HISTORY_STEP = "state-based-history";

/**
 * Whether the file at `client` has run {@link STATE_BASED_HISTORY_STEP}, so the recorder writes its facts (decision
 * 0801): one an earlier build left, which a read-only open does not upgrade, or one never set up, has not.
 */
export function recordsAuditFacts(client: RerailDatabase["$client"]): boolean {
  return holdsTable(client, "schema_migrations")
    && client.prepare("SELECT 1 FROM schema_migrations WHERE id = ?").get(STATE_BASED_HISTORY_STEP) !== undefined;
}

/** The triggers that derived the audit history until decision 0801 (`state-based-history` drops them). */
export const DROPPED_HISTORY_TRIGGERS = [
  "audit_violations_rollup_insert",
  "audit_violations_rollup_delete",
  "audits_history_insert",
  "audits_history_violations_append",
  "audits_history_violations_update",
  "audits_history_rule_set_update",
  "audits_history_delete",
] as const;
