import { createHash, randomUUID } from "node:crypto";
import { and, count, desc, eq, getTableColumns, getTableName, inArray, isNull, or, sql, type SQL } from "drizzle-orm";
import type { SQLiteColumn } from "drizzle-orm/sqlite-core";
import { z } from "zod";
import { LazyReadonlyRerailDatabase, openRerailDatabase, type RerailDatabase } from "../storage/database.js";
import { decodeCursor, encodeCursor } from "../storage/page-cursor.js";
import { flushRecordWrites, openRecordWriter, type RecordWriter } from "../storage/record-writes.js";
import { holdsTable } from "../storage/table-probe.js";
import { violationIdentity } from "../storage/audit-history.js";
import { isStoredItem, ITEMS, nameOnce, storedList, type StoredItem, type StoredListLog } from "../storage/stored-list.js";
import type { CodeRuleViolation } from "../code-rule/code-rule.js";
import { scrubValueBut } from "../secret-scrub.js";
import {
  blindFilePaths,
  RERAIL_RUN_CLAUSE,
  type AuditAttribution,
  type AuditFailure,
  type AuditRecorder,
  type AuditInput,
  type AuditRecord,
  type AuditResult,
  type AuditSummary,
  type AuditMode,
  type AuditOrigin,
  type AuditScope,
  type AuditStatus,
  type AuditRuleProvenance,
  type Claimant,
  type LogReason,
} from "./audit.js";
import type { AgentRef } from "../adapter-contract.js";
import type { RuleMode } from "../catalog/rule-mode.js";
import {
  repositoryAudits,
  auditClaimants,
  auditResultPages,
  auditUnlistedFailures,
  audits,
  auditRuleProvenances,
  auditRuleSetRules,
  auditRuleSetUses,
  auditViolations,
  checkouts,
  ruleViolationRollup,
  sessions,
  ownedByRepository,
  sessionsOfRepository,
  type AuditRow,
} from "../storage/schema.js";

/**
 * The values that identify a violation across audits (`violationKeySql`: clause, path, span, code), and its id, rule
 * and mode: `storedViolations` keeps them as they are, so history counts it as before, and so does a session ledger in
 * a finding a closed session owes, which the session reads back.
 */
export const VIOLATION_IDENTITY: ReadonlySet<keyof CodeRuleViolation> = new Set(
  ["id", "ruleId", "clauseId", "code", "mode", "path", "span"] satisfies Array<keyof CodeRuleViolation>,
);
/** The values that say which rule, clause, file and stage a failure is of, and why a file was blind. */
const FAILURE_IDENTITY: ReadonlySet<keyof AuditFailure> = new Set(
  ["ruleId", "clauseId", "code", "path", "stage", "blind"] satisfies Array<keyof AuditFailure>,
);

/**
 * Violations as the database keeps them: every string of each one scrubbed of secrets (`scrubValueBut`), under whatever
 * key, the message, captured variables and fix text among them, but what identifies it (`VIOLATION_IDENTITY`). The
 * scrub reads an item as a damaged file or a hand edit left it, so a text under a key it renamed or added is scrubbed
 * as the message is. Steers render the live violations, never these.
 */
export function storedViolations(violations: readonly CodeRuleViolation[]): CodeRuleViolation[] {
  return violations.map(violation => scrubValueBut(violation, VIOLATION_IDENTITY));
}

/** Failures as the database keeps them: every string of each one scrubbed of secrets but its `FAILURE_IDENTITY`. */
export function storedFailures(failures: readonly AuditFailure[]): AuditFailure[] {
  return failures.map(failure => scrubValueBut(failure, FAILURE_IDENTITY));
}

/**
 * Databases known to hold `audit_unlisted_failures`. A read-only open applies no DDL, so a file only an earlier build
 * wrote lacks the table: its audits list every failure they kept, and none is counted beyond them.
 */
const HOLDS_UNLISTED_TABLE = new WeakSet<RerailDatabase>();
function holdsUnlistedTable(database: RerailDatabase): boolean {
  if (HOLDS_UNLISTED_TABLE.has(database)) return true;
  const holds = holdsTable(database.$client, "audit_unlisted_failures");
  if (holds) HOLDS_UNLISTED_TABLE.add(database);
  return holds;
}
/**
 * How many failures an audit had beyond those it lists (`audit_unlisted_failures`), in a select from `audits`. Written
 * with table names: Drizzle renders a single-table select's columns without them, which would leave the subquery
 * comparing `audit_unlisted_failures.audit_id` with itself.
 */
function unlistedFailures(database: RerailDatabase): SQL<number> {
  return holdsUnlistedTable(database)
    ? sql<number>`coalesce((SELECT unlisted.count FROM audit_unlisted_failures unlisted
      WHERE unlisted.audit_id = audits.audit_id), 0)`
    : sql<number>`0`;
}
/**
 * An audit's rule provenance in a select from `audits`, as the text the database holds: the copy
 * `audit_rule_provenances` keeps, or the row's own for an audit an older build wrote. Written with table names, as
 * `unlistedFailures` is.
 */
function ruleProvenanceText(): SQL<string> {
  return sql<string>`coalesce((SELECT provenance.rule_provenance_json FROM audit_rule_provenances provenance
    WHERE provenance.provenance_id = audits.rule_provenance_id), audits.rule_provenance_json)`;
}

/**
 * The JSON lists an audit record reads from the database, in the order the failures that mark them come before the
 * audit's own: each one's column in `audits`, the clause id of the failure that marks it, its name in that failure and
 * in the log, whether that name is plural, and the JSON type of its items as SQLite names it (`json_each`'s `type`).
 */
const STORED_LISTS = {
  ruleRevisions: { column: audits.ruleRevisions, clauseId: "rule-revisions", name: "rule revisions", plural: true, item: "object" },
  ruleProvenance: { column: audits.ruleProvenance, clauseId: "rule-provenance", name: "rule provenance", plural: false, item: "object" },
  paths: { column: audits.paths, clauseId: "paths", name: "paths", plural: true, item: "text" },
  violations: { column: audits.violations, clauseId: "violations", name: "violations", plural: true, item: "object" },
  failures: { column: audits.failures, clauseId: "failures", name: "failures", plural: true, item: "object" },
} as const;
const LIST_NAMES = Object.keys(STORED_LISTS) as StoredList[];
type StoredList = keyof typeof STORED_LISTS;

/**
 * An `audits` row with each stored list as the text the database holds, which `record` parses (`readLists`), so one
 * audit's damaged text fails no page that holds it; and `unlistedFailures`.
 */
function auditColumns(database: RerailDatabase) {
  return {
    ...getTableColumns(audits),
    ruleRevisions: sql<string>`${audits.ruleRevisions}`, paths: sql<string>`${audits.paths}`,
    violations: sql<string>`${audits.violations}`, failures: sql<string>`${audits.failures}`,
    ruleProvenance: ruleProvenanceText(), unlistedFailureCount: unlistedFailures(database),
  };
}
/** An `audits` row as `auditColumns` selects it. */
type AuditReadRow = Omit<AuditRow, StoredList> & Record<StoredList, string> & { unlistedFailureCount: number };
/** The lists `record` reads from an `AuditReadRow`, each as its `AuditRecord` field holds it. */
type AuditLists = Pick<AuditRecord, StoredList>;

/** The code and stage of every failure `unreadable` makes; the enforcer's `spool` failures share them. */
const UNREADABLE = { code: "adapter-error", stage: "persistence" } as const;
/** The clause ids of the failures `unreadable` makes, one a list. */
const UNREADABLE_CLAUSES: ReadonlySet<string> = new Set(LIST_NAMES.map(list => STORED_LISTS[list].clauseId));
/**
 * The failure an audit lists before its own when the text the database holds for `list` is not a JSON array of its
 * items. A CHECK refuses text that is no JSON array for the rule provenance (in `audits` and in
 * `audit_rule_provenances`), the paths, the violations and the failures; none holds the rule revisions, which Rerail
 * only ever writes as an array, and none checks the items. Rerail writes only lists of its own items, so only a
 * damaged file or a hand edit leaves it.
 */
function unreadable(list: StoredList): AuditFailure {
  const { clauseId, name, plural, item } = STORED_LISTS[list];
  return {
    clauseId, ...UNREADABLE,
    message: `The audit's ${name} in the database ${plural ? "are" : "is"} not a JSON array of ${ITEMS[item]}, which only a damaged file or a hand edit leaves, so ${plural ? "they read" : "it reads"} as none.`,
  };
}

/**
 * Whether `failure` is one an audit record lists for a stored list it reads as none (`unreadable`): told by its code,
 * stage and clause id, never its message, which stays free to change.
 */
export function isUnreadableList(failure: AuditFailure): boolean {
  return failure.code === UNREADABLE.code && failure.stage === UNREADABLE.stage && UNREADABLE_CLAUSES.has(failure.clauseId);
}

/** The JSON array of `list`'s items `text` holds, as an audit record reads it, or why it holds none. */
export function parsedList(text: string, list: StoredList): unknown[] | string {
  return storedList(text, STORED_LISTS[list].item);
}

/** Where an audit record is read from: its database, and where the line that names a damaged list goes. */
interface AuditSource {
  readonly database: RerailDatabase;
  readonly log: StoredListLog;
}

/** The place an audit's stored `column` is named under (`nameOnce`), one for every page that reads it, so one line names it. */
function auditColumnPlace(auditId: string, column: string): string {
  return `audit ${auditId} ${column}`;
}

/**
 * The line that names `row`'s audit and where its damaged `list` text is, once for each such text, on the error output
 * of the reader that read it: `daemon.log` for the API and a coding agent's `audits_list`, the command's own error
 * output for `rerail support-bundle`. Every audit naming a damaged stored copy of a rule provenance reads it, so the
 * line names the copy's row.
 */
function sayUnreadable({ database, log }: AuditSource, row: AuditReadRow, list: StoredList, why: string): void {
  const copy = list === "ruleProvenance" ? row.ruleProvenanceId : null;
  const { column, name, item } = STORED_LISTS[list];
  // The column and table names the schema gives, so the line names the place a person mends.
  const [where, place] = copy === null
    ? [auditColumnPlace(row.auditId, column.name), `the ${column.name} of its own row`]
    : [`copy ${copy}`, `${auditRuleProvenances.ruleProvenance.name} of ${getTableName(auditRuleProvenances)} row ${copy}, which every audit naming it reads,`];
  nameOnce(log, { file: database.$client.name, place: where }, `rerail: ${database.$client.name}: audit ${row.auditId} reads with no ${name}, and a failure `
    + `that says so: ${place} is not a JSON array of ${ITEMS[item]} (${why}).\n`);
}

/**
 * `row`'s stored lists, its failures after one for each list whose text is no JSON array of its items: such a list
 * reads as none, rather than failing every read of a page that holds the audit, and its failure and `sayUnreadable` say
 * so. Those failures come first, so the support bundle, which keeps an audit's first 100, keeps them; every other
 * reader of the record keeps every failure, and the session's summary only counts them.
 */
function readLists(source: AuditSource, row: AuditReadRow): AuditLists {
  const marks: AuditFailure[] = [];
  const read = (list: StoredList): unknown[] => {
    const parsed = parsedList(row[list], list);
    if (Array.isArray(parsed)) return parsed;
    sayUnreadable(source, row, list, parsed);
    marks.push(unreadable(list));
    return [];
  };
  // Read in `STORED_LISTS` order. Each JSON array is this daemon's own serialized list of what its field types.
  const ruleRevisions = read("ruleRevisions") as AuditLists["ruleRevisions"];
  const ruleProvenance = read("ruleProvenance") as AuditLists["ruleProvenance"];
  const paths = read("paths") as AuditLists["paths"];
  const violations = read("violations") as AuditLists["violations"];
  const failures = read("failures") as AuditLists["failures"];
  return { ruleRevisions, ruleProvenance, paths, violations, failures: [...marks, ...failures] };
}

/**
 * The id of `provenance` in `audit_rule_provenances`, stored first when no audit recorded it yet, so the audits of one
 * checkout's rules share one copy. Its key is the SHA-256 of its JSON text, as the daemon's move of older audits'
 * inline provenance keys it (`rule-provenance-move.ts`), so a later audit of the same rules names the copy the move
 * stored; a test of an upgraded file holds the two to that. For the caller's write transaction: no other writer can
 * store the same text between the lookup and the insert.
 */
function storedRuleProvenanceId(database: RerailDatabase, provenance: readonly AuditRuleProvenance[]): number {
  const json = JSON.stringify(provenance);
  const digest = createHash("sha256").update(json).digest("hex");
  const stored = database.select({ id: auditRuleProvenances.provenanceId }).from(auditRuleProvenances)
    .where(eq(auditRuleProvenances.digest, digest)).get();
  if (stored !== undefined) return stored.id;
  // The text the digest was taken of, rather than the column's JSON mode serializing the provenance again.
  const inserted = database.$client.prepare<[string, string]>("INSERT INTO audit_rule_provenances (digest, rule_provenance_json) VALUES (?, ?)")
    .run(digest, json);
  return Number(inserted.lastInsertRowid);
}

export interface AuditQuery {
  auditId?: string;
  sessionId?: string;
  status?: AuditStatus;
  scope?: AuditScope;
  mode?: AuditMode;
  origin?: AuditOrigin;
  limit?: number;
  offset?: number;
}

export interface AuditPage {
  audits: AuditRecord[];
  total: number;
}

export interface RepositoryAuditSummary {
  workspaceRoot: string;
  repositoryAudit: {
    sessionId: string;
    auditId: string | null;
    status: "running" | "completed" | "failed" | "interrupted";
    startedAt: number;
    finishedAt: number | null;
    error: string | null;
  } | null;
  audit: {
    auditId: string;
    scope: AuditScope;
    status: AuditStatus;
    startedAt: number;
    finishedAt: number | null;
    revision: number;
    catalogRevision: string | null;
    ruleRevisionCount: number;
    violationCount: number;
    /** Every failure the audit had, listed or not; `unlistedFailureCount` of them its list leaves out. */
    failureCount: number;
    unlistedFailureCount: number;
  } | null;
}

export interface RepositoryAuditQuery {
  workspaceRoot?: string;
  status?: "running" | "completed" | "failed" | "interrupted";
  limit?: number;
  offset?: number;
}

export interface RepositoryAuditEntryQuery {
  auditId: string;
  kind?: "violation" | "failure";
  /** The mode of the rule that produced a violation; failures never match. */
  mode?: RuleMode;
  code?: string;
  path?: string;
  q?: string;
  limit?: number;
  offset?: number;
  /**
   * Violations at these paths (as the audit records them) as a coding agent reads them: by rule and file only, once per
   * rule and path, with `message` and an empty code and clause. `code` and `q` match them, and the page orders and
   * counts them, as they read (`withheldViolation` in `code-rule.ts`).
   */
  withheld?: { readonly paths: readonly string[]; readonly message: string };
}

export interface RepositoryAuditEntry {
  kind: "violation" | "failure";
  payload: unknown;
}

export interface RepositoryAuditPage {
  repositories: RepositoryAuditSummary[];
  total: number;
}

export interface RepositoryAuditEntryPage {
  entries: RepositoryAuditEntry[];
  total: number;
}

/**
 * What one rule's audits in a time range say about it; absent evidence is zeros, never a guess. A violation is the
 * rule broken at one place in one checkout (`violationIdentity`, decision 0793): each counts once however many audits
 * found it, so a rule's figure is the length of its list. Unattributed audits (`AuditAttribution`) count as any other's
 * (#1617), and `unattributedViolations` says how many of the violations only they found.
 */
export interface RuleActivityTotals {
  violations: number;
  sessions: number;
  lastSeenAt: number | null;
  /** Distinct audits in range whose compiled rule set included this rule; 0 means never evaluated. */
  audits: number;
  /** Of `violations`, those every audit in range recorded in Log mode, the coding agent never told: the mode at the time, not the rule's mode now. */
  loggedViolations: number;
  /** Of `violations`, those only unattributed audits in range found, no agent's audit: changes no agent claimed, which steered no one. */
  unattributedViolations: number;
}

export const VIOLATION_OUTCOMES = ["logged", "steered", "declined"] as const;

/** The runtime supplies the matching (auditId, ruleId) pairs from receipts and notes. */
export type ViolationHistoryOutcomeFilter =
  | { kind: "logged" }
  | { kind: "declined"; declined: SQL }
  | { kind: "steered"; declined: SQL; delivered: SQL };

interface HistoryIds {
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

type NormalizedHistoryQuery = Omit<ViolationHistoryQuery, keyof HistoryIds> & HistoryIds;

const normalizeHistoryId = (id: string | undefined) => id?.trim() || null;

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
  /** Where the change the audit checked came from (`AuditRecord.origin`); `ongoing` for one recorded before sources were. */
  origin: AuditOrigin;
  /** The Git command that made it, where `origin` is `git` and Rerail could tell (`AuditRecord.gitOperation`). */
  gitOperation: string | null;
}

export interface ViolationHistoryPage {
  violations: ViolationHistoryEntry[];
  /** Every violation the query matches, on every page: each once, however many findings of it it matches. */
  total: number;
  /** Where the next page starts; `null` on the last page. */
  nextCursor: string | null;
}

/**
 * `repositoryIds`, where a method takes it, narrows that call to the runs of sessions recorded under those ids (a
 * repository key and the clone ids of its checkouts); it replaces a reader's own scope.
 */
export interface AuditReader {
  get(auditId: string): AuditRecord | undefined;
  list(query?: AuditQuery, repositoryIds?: readonly string[]): AuditPage;
  latestSummary(sessionId: string): AuditSummary | undefined;
  listRepositoryAudits(query?: RepositoryAuditQuery, repositoryIds?: readonly string[]): RepositoryAuditPage;
  listRepositoryAuditEntries(query: RepositoryAuditEntryQuery): RepositoryAuditEntryPage | undefined;
  ruleActivity(since: number, repositoryIds?: readonly string[], checkout?: string): Map<string, RuleActivityTotals>;
  listViolationHistory(query: ViolationHistoryQuery, repositoryIds?: readonly string[]): ViolationHistoryPage;
  /** The folder each audit of `auditIds` ran in, which its violations' paths are relative to; an unknown id has none. */
  workspaceRoots(auditIds: readonly string[]): Map<string, string>;
  /** The distinct paths of a repository audit's violations, as it records them; none for an unknown or unreadable one. */
  repositoryAuditViolationPaths(auditId: string): string[];
  /** The agents each audit of `auditIds` steered, in the order recorded; an id with none is absent. */
  claimants(auditIds: readonly string[]): Map<string, AgentRef[]>;
  /** Distinct sessions with a violation from an audit started at or after `since`. */
  sessionsWithViolations(since: number, repositoryIds?: readonly string[], checkout?: string): number;
}

/**
 * A repository's runs are the runs of its sessions and its own (an audit no session owns, `AuditOwner`); unscoped
 * (`undefined`) readers see every run.
 */
type Repository = string | readonly string[] | undefined;

function scopedSessions(column: SQLiteColumn | SQL, repositoryId: Repository): SQL {
  return repositoryId === undefined ? sql`1 = 1` : sql`${column} IN (${sessionsOfRepository(repositoryId)})`;
}

/** `scopedSessions` for a table whose rows a session or the repository owns (`audits` and the history derived from it). */
function scopedOwner(session: SQLiteColumn | SQL, repository: SQLiteColumn | SQL, repositoryId: Repository): SQL {
  if (repositoryId === undefined) return sql`1 = 1`;
  return sql`(${scopedSessions(session, repositoryId)} OR ${ownedByRepository(session, repository, repositoryId)})`;
}

/** The column each `AuditQuery` filter matches exactly. */
const EXACT_FILTER_COLUMNS = {
  auditId: audits.auditId, sessionId: audits.sessionId, status: audits.status,
  scope: audits.scope, mode: audits.mode, origin: audits.origin,
} as const;
const EXACT_FILTERS = Object.keys(EXACT_FILTER_COLUMNS) as Array<keyof typeof EXACT_FILTER_COLUMNS>;

function conditions(query: AuditQuery, repositoryId: Repository): SQL | undefined {
  return and(
    repositoryId === undefined ? undefined : scopedOwner(audits.sessionId, audits.repositoryId, repositoryId),
    ...EXACT_FILTERS.map(filter => (query[filter] === undefined ? undefined : eq(EXACT_FILTER_COLUMNS[filter], query[filter]))),
  );
}

function paging(query: Pick<AuditQuery, "limit" | "offset">): { limit: number; offset: number } {
  return {
    limit: Math.min(200, Math.max(1, Math.trunc(query.limit ?? 50))),
    offset: Math.max(0, Math.trunc(query.offset ?? 0)),
  };
}

/**
 * Where the change `input` checks came from, as recorded (`AuditInput.origin`): what its start says, else what its
 * attribution proves, else `unknown`. Never `ongoing`, which only audits recorded before sources were kept hold (#1617).
 * The Git operation only with a Git origin.
 */
function changeOrigin(input: AuditInput): { origin: AuditOrigin; gitOperation: string | null } {
  const origin = input.origin ?? (input.attribution === "writer" || input.attribution === "tie" ? "agent" : "unknown");
  return { origin, gitOperation: origin === "git" ? input.gitOperation ?? null : null };
}

function record(source: AuditSource, row: AuditReadRow, claimants: AgentRef[]): AuditRecord {
  const { ruleRevisions, ruleProvenance, paths, violations, failures } = readLists(source, row);
  const blindFiles = blindFilePaths(failures);
  return {
    auditId: row.auditId,
    sessionId: row.sessionId,
    repositoryId: row.repositoryId,
    recordedBy: row.recordedBy,
    attribution: row.attribution,
    logReason: row.logReason,
    gitOperation: row.gitOperation,
    claimants,
    workspaceRoot: row.workspaceRoot,
    scope: row.scope,
    mode: row.mode,
    origin: row.origin,
    revision: row.revision,
    catalogRevision: row.catalogRevision,
    ruleRevisions,
    ruleProvenance,
    paths,
    startedAt: row.startedAt,
    finishedAt: row.finishedAt,
    status: row.status,
    violations,
    failures,
    failureCount: failures.length + row.unlistedFailureCount,
    unlistedFailureCount: row.unlistedFailureCount,
    blindFiles,
    blindFileCount: blindFiles.length,
  };
}

/** The records of `rows`, each with its claimants and their evidence, read for all of them in one statement. */
function records(source: AuditSource, rows: readonly AuditReadRow[]): AuditRecord[] {
  const claimants = readClaimants(source.database, rows.map(row => row.auditId), true);
  return rows.map(row => record(source, row, claimants.get(row.auditId) ?? []));
}

/**
 * `AuditReader.claimants`: an `agent_id` of `''` is the session's own agent, which an `AgentRef` names with none. With
 * `evidence`, each claimant with what Rerail kept of why it claims the change (`Claimant`); absent for one recorded
 * before.
 */
function readClaimants(database: RerailDatabase, auditIds: readonly string[], evidence = false): Map<string, Claimant[]> {
  const claimants = new Map<string, Claimant[]>();
  if (auditIds.length === 0) return claimants;
  // The ids go in as one JSON array, as `workspaceRoots` passes them.
  const rows = database.select({
    auditId: auditClaimants.auditId, sessionId: auditClaimants.sessionId, agentId: auditClaimants.agentId,
    basis: auditClaimants.basis, toolCallId: auditClaimants.toolCallId,
  })
    .from(auditClaimants)
    .where(sql`${auditClaimants.auditId} IN (SELECT value FROM json_each(${JSON.stringify(auditIds)}))`)
    .orderBy(sql`rowid`)
    .all();
  for (const { auditId, sessionId, agentId, basis, toolCallId } of rows) {
    const claimant: Claimant = {
      sessionId,
      ...(agentId === "" ? {} : { agentId }),
      ...(evidence && basis !== null ? { basis } : {}),
      ...(evidence && toolCallId !== null ? { toolCallId } : {}),
    };
    const known = claimants.get(auditId);
    if (known === undefined) claimants.set(auditId, [claimant]);
    else known.push(claimant);
  }
  return claimants;
}

/**
 * The owner columns of `input`'s audit (`AuditOwner`). A session's: the writer's session for a `writer` attribution,
 * else `sessionId`'s; `recorded_by` names the session that runs it when that is another. The repository's, for a `tie`,
 * an `unattributed` change or owner `repository`: no session, the repository its checkout is recorded under, and the
 * session that runs it. Rerail records a worktree's checkout the first time a session looks at it, so the session
 * whose reader found the change has recorded it.
 */
function auditOwner(database: RerailDatabase, input: AuditInput): Pick<typeof audits.$inferInsert, "sessionId" | "repositoryId" | "recordedBy"> {
  const repositoryOwned = input.attribution === "tie" || input.attribution === "unattributed"
    || (input.attribution === undefined && input.owner === "repository");
  if (!repositoryOwned) {
    const sessionId = input.attribution === "writer" ? input.claimants?.[0]?.sessionId ?? input.sessionId : input.sessionId;
    return { sessionId, recordedBy: sessionId === input.sessionId ? null : input.sessionId };
  }
  const repository = database.select({ key: checkouts.repositoryKey }).from(checkouts).where(eq(checkouts.checkoutPath, input.workspaceRoot)).get();
  if (repository === undefined) throw new Error(`No repository is recorded for ${input.workspaceRoot}, so it cannot own an audit there`);
  return { sessionId: null, repositoryId: repository.key, recordedBy: input.sessionId };
}

/**
 * The `audit_claimants` rows of `input`'s audit, each agent once: those `claimants` names, or for a `writer` without
 * them `sessionId`'s own agent; none for an unattributed change.
 */
function claimantRows(auditId: string, input: AuditInput): Array<typeof auditClaimants.$inferInsert> {
  if (input.attribution === "unattributed") return [];
  const claimants: readonly Claimant[] = input.claimants ?? (input.attribution === "writer" ? [{ sessionId: input.sessionId }] : []);
  const rows = new Map(claimants.map(({ sessionId, agentId = "", basis = null, toolCallId = null }) =>
    [JSON.stringify([sessionId, agentId]), { auditId, sessionId, agentId, basis, toolCallId }]));
  return [...rows.values()];
}

function listAudits(source: AuditSource, query: AuditQuery = {}, repositoryId?: Repository): AuditPage {
  const { database } = source;
  const where = conditions(query, repositoryId);
  const { limit, offset } = paging(query);
  const total = database.select({ total: count() }).from(audits).where(where).get()!.total;
  const rows = database
    .select(auditColumns(database))
    .from(audits)
    .where(where)
    .orderBy(desc(audits.startedAt), desc(audits.auditId))
    .limit(limit)
    .offset(offset)
    .all();
  return { audits: records(source, rows), total };
}

/** `isOutOfWork` over one failure of `json_each`, in SQL. */
const OUT_OF_WORK = sql.raw(`(json_extract(value, '$.blind') IS NULL AND json_extract(value, '$.code') = 'budget-exceeded'
  AND json_extract(value, '$.ruleId') IS NOT NULL AND coalesce(json_extract(value, '$.stage'), '') NOT IN ('read', 'scan'))`);
/** `isCoverageGap` over one failure of `json_each`, in SQL. */
const COVERAGE_GAP = sql.raw(`(json_extract(value, '$.blind') = 'budget' OR (json_extract(value, '$.blind') IS NULL
  AND json_extract(value, '$.code') IN ('budget-exceeded', 'file-budget-exceeded') AND json_extract(value, '$.ruleId') IS NOT NULL
  AND coalesce(json_extract(value, '$.stage'), '') NOT IN ('read', 'scan')))`);
/** A rule the file's work stopped (`file-budget-exceeded`), over one failure of `json_each`, in SQL. */
const FILE_WORK_STOPPED = sql.raw(`(json_extract(value, '$.blind') IS NULL AND json_extract(value, '$.code') = 'file-budget-exceeded'
  AND json_extract(value, '$.ruleId') IS NOT NULL AND coalesce(json_extract(value, '$.stage'), '') NOT IN ('read', 'scan'))`);
/**
 * Of `OUT_OF_WORK`, a whole `.rerail` rule a budget kept from the checkout (`RERAIL_RUN_CLAUSE`, no path), over one
 * failure of `json_each`, in SQL.
 */
const OUT_OF_BUDGET = sql`(${OUT_OF_WORK} AND json_extract(value, '$.clauseId') = ${RERAIL_RUN_CLAUSE} AND json_extract(value, '$.path') IS NULL)`;

/**
 * How many items `text` holds when it is a JSON array whose items are each of JSON type `item`, as `parsedList` reads
 * it, else NULL, in SQL. Text that does not parse is never walked, so it fails no query. One walk of the rest tests and
 * counts its items: an array's items have integer keys, an object's members text keys, and a lone value none. Only text
 * with nothing to walk is read a third time, to tell `[]` from `{}`, since each read of a 2 MB list shows in the cost
 * of the session's summary.
 */
function listLength(text: SQL | SQLiteColumn, item: StoredItem): SQL<number | null> {
  return sql<number | null>`(CASE WHEN NOT json_valid(${text}) THEN NULL ELSE (SELECT CASE
    WHEN count(*) = 0 THEN (CASE WHEN json_type(${text}) = 'array' THEN 0 END)
    WHEN max(entry.type <> ${item} OR typeof(entry.key) <> 'integer') THEN NULL ELSE count(*) END FROM json_each(${text}) entry) END)`;
}
/** 1 when `text` holds a JSON array whose items are each of JSON type `item`, as `parsedList` reads it, else 0, in SQL. */
function holdsList(text: SQL | SQLiteColumn, item: StoredItem): SQL<number> {
  return sql<number>`(${listLength(text, item)} IS NOT NULL)`;
}
/** The text an audit record reads `list` from, in a select from `audits`: the stored copy's for the rule provenance. */
function listText(list: StoredList): SQL | SQLiteColumn {
  return list === "ruleProvenance" ? ruleProvenanceText() : STORED_LISTS[list].column;
}
/**
 * How many of an audit's stored lists its record reads as none (`readLists`), the failures it lists for them, from
 * each list's test in SQL: 1 when it reads.
 */
function unreadableLists(held: Readonly<Record<StoredList, SQL>>): SQL<number> {
  return sql<number>`(${sql.join(LIST_NAMES.map(list => sql`(1 - ${held[list]})`), sql` + `)})`;
}

/**
 * Each stored list's length in a select from `audits`, as `listLength` tests it, under the list's name: NULL for a list
 * the record reads as none. A query tests each list once here and reads the result through `heldIn`.
 */
function listLengths(): SQL {
  return sql.join(LIST_NAMES.map(list => sql`${listLength(listText(list), STORED_LISTS[list].item)} AS ${sql.identifier(list)}`), sql`, `);
}
/** Each list's test in SQL (1 when it reads), from the `listLengths` of the row `alias` names. */
function heldIn(alias: string): Record<StoredList, SQL> {
  return Object.fromEntries(LIST_NAMES.map(list => [list, sql`(${sql.identifier(alias)}.${sql.identifier(list)} IS NOT NULL)`])) as Record<StoredList, SQL>;
}

/**
 * The session's latest audit's counts, each the audit record's: violations or failures that are no JSON array of
 * objects count as none, and each stored list that reads as none counts the failure its record lists, rather than
 * failing the session's page. It is read at every presentation request, so each list is tested once (`listLength`), in
 * a row SQLite makes once (`MATERIALIZED`) and the counts read; the one failure of an audit that lists exactly one is
 * read from that row's list too.
 */
function latestAuditSummary(database: RerailDatabase, sessionId: string): AuditSummary | undefined {
  const held = heldIn("latest");
  const failures = sql`(CASE WHEN failures IS NULL THEN '[]' ELSE failures_json END)`;
  const onlyOne = sql`failures = 1 AND ${unreadableLists(held)} + unlisted = 0`;
  const row = database.get<(Omit<AuditSummary, "onlyFailure"> & { onlyFailurePath: string | null; onlyFailureMessage: string | null }) | undefined>(sql`WITH latest AS MATERIALIZED (
      SELECT ${audits.workspaceRoot} AS workspaceRoot, ${audits.scope} AS scope, ${audits.mode} AS mode, ${audits.status} AS status,
        ${audits.failures} AS failures_json, ${unlistedFailures(database)} AS unlisted, ${listLengths()}
      FROM ${audits} WHERE ${audits.sessionId} = ${sessionId} ORDER BY ${audits.startedAt} DESC, ${audits.auditId} DESC LIMIT 1)
    SELECT workspaceRoot, scope, mode, status, coalesce(violations, 0) AS violationCount,
      coalesce(failures, 0) + ${unreadableLists(held)} + unlisted AS failureCount, unlisted AS unlistedFailureCount,
      (SELECT count(*) FROM json_each(${failures}) WHERE json_extract(value, '$.blind') IS NOT NULL) AS blindFileCount,
      (SELECT count(*) FROM json_each(${failures}) WHERE ${COVERAGE_GAP}) AS gapCount,
      (SELECT count(DISTINCT json_extract(value, '$.ruleId')) FROM json_each(${failures}) WHERE ${OUT_OF_WORK}) AS outOfWorkRuleCount,
      (SELECT count(DISTINCT json_extract(value, '$.ruleId')) FROM json_each(${failures}) WHERE ${OUT_OF_BUDGET}) AS outOfBudgetRuleCount,
      (SELECT count(DISTINCT json_extract(value, '$.ruleId')) FROM json_each(${failures}) WHERE ${FILE_WORK_STOPPED})
        AS fileWorkStoppedRuleCount,
      CASE WHEN ${onlyOne} AND json_type(${failures}, '$[0].path') = 'text' THEN json_extract(${failures}, '$[0].path') END AS onlyFailurePath,
      CASE WHEN ${onlyOne} AND json_type(${failures}, '$[0].message') = 'text' THEN json_extract(${failures}, '$[0].message') END
        AS onlyFailureMessage
    FROM latest`);
  if (row === undefined) return undefined;
  const { onlyFailurePath, onlyFailureMessage, ...summary } = row;
  return { ...summary, onlyFailure: onlyFailureMessage === null ? null : { path: onlyFailurePath, message: onlyFailureMessage } };
}

function listRepositoryAudits(
  database: RerailDatabase,
  query: RepositoryAuditQuery = {},
  repositoryId?: Repository,
): RepositoryAuditPage {
  const { limit, offset } = paging(query);
  const workspaceRoot = query.workspaceRoot ?? null;
  const status = query.status ?? null;
  // The page's filters, on its rows and in `lengths` on the repository audits they keep, so only the audits the page
  // lists have their lists tested.
  const keeps = (root: SQL, auditStatus: SQL) => sql`(${workspaceRoot} IS NULL OR ${root} = ${workspaceRoot}) AND (${status} IS NULL OR ${auditStatus} = ${status})`;
  // The audit's failures past those it lists; a file only older builds wrote has no such table.
  const unlisted = holdsUnlistedTable(database)
    ? sql`(SELECT ${auditUnlistedFailures.count} FROM ${auditUnlistedFailures} WHERE ${auditUnlistedFailures.auditId} = audit.audit_id)`
    : sql`NULL`;
  const rows = database.all<{
    workspaceRoot: string;
    repositoryAuditSessionId: string | null;
    repositoryAuditId: string | null;
    repositoryAuditStatus: NonNullable<RepositoryAuditSummary["repositoryAudit"]>["status"] | null;
    repositoryAuditStartedAt: number | null;
    repositoryAuditFinishedAt: number | null;
    repositoryAuditError: string | null;
    auditId: string | null;
    auditScope: AuditScope | null;
    auditStatus: AuditStatus | null;
    auditStartedAt: number | null;
    auditFinishedAt: number | null;
    revision: number | null;
    catalogRevision: string | null;
    ruleRevisionCount: number | null;
    violationCount: number | null;
    failureCount: number | null;
    unlistedFailureCount: number | null;
    total: number;
  }>(sql`
    WITH repositories AS (
      SELECT workspace_root FROM ${audits} WHERE ${scopedOwner(audits.sessionId, audits.repositoryId, repositoryId)}
      UNION
      SELECT workspace_root FROM ${repositoryAudits} WHERE ${scopedSessions(repositoryAudits.sessionId, repositoryId)}
    ),
    lengths AS MATERIALIZED (
      SELECT ${audits.auditId} AS audit_id, ${listLengths()} FROM ${audits}
      WHERE ${audits.auditId} IN (SELECT kept.audit_id FROM ${repositoryAudits} kept
        WHERE kept.workspace_root IN (SELECT workspace_root FROM repositories) AND ${keeps(sql`kept.workspace_root`, sql`kept.status`)})
    )
    SELECT
      repositories.workspace_root AS workspaceRoot,
      repositoryAudit.session_id AS repositoryAuditSessionId,
      repositoryAudit.audit_id AS repositoryAuditId,
      repositoryAudit.status AS repositoryAuditStatus,
      repositoryAudit.started_at AS repositoryAuditStartedAt,
      repositoryAudit.finished_at AS repositoryAuditFinishedAt,
      repositoryAudit.error AS repositoryAuditError,
      audit.scope AS auditScope,
      audit.audit_id AS auditId,
      audit.status AS auditStatus,
      audit.started_at AS auditStartedAt,
      audit.finished_at AS auditFinishedAt,
      audit.revision AS revision,
      audit.catalog_revision AS catalogRevision,
      coalesce(lengths.ruleRevisions, 0) AS ruleRevisionCount,
      coalesce(lengths.violations, 0) AS violationCount,
      coalesce(lengths.failures, 0) + ${unreadableLists(heldIn("lengths"))} + coalesce(${unlisted}, 0) AS failureCount,
      coalesce(${unlisted}, 0) AS unlistedFailureCount,
      count(*) OVER () AS total
    FROM repositories
    LEFT JOIN ${repositoryAudits} repositoryAudit ON repositoryAudit.workspace_root = repositories.workspace_root
    LEFT JOIN ${audits} audit ON audit.audit_id = repositoryAudit.audit_id
    LEFT JOIN lengths ON lengths.audit_id = audit.audit_id
    WHERE ${keeps(sql`repositories.workspace_root`, sql`repositoryAudit.status`)}
    ORDER BY repositories.workspace_root
    LIMIT ${limit} OFFSET ${offset}
  `);
  return {
    repositories: rows.map(row => ({
      workspaceRoot: row.workspaceRoot,
      repositoryAudit: row.repositoryAuditStatus === null ? null : {
        sessionId: row.repositoryAuditSessionId!,
        auditId: row.repositoryAuditId,
        status: row.repositoryAuditStatus,
        startedAt: row.repositoryAuditStartedAt!,
        finishedAt: row.repositoryAuditFinishedAt,
        error: row.repositoryAuditError,
      },
      audit: row.auditId === null || row.auditStatus === null ? null : {
        scope: row.auditScope!,
        auditId: row.auditId,
        status: row.auditStatus,
        startedAt: row.auditStartedAt!,
        finishedAt: row.auditFinishedAt,
        revision: row.revision!,
        catalogRevision: row.catalogRevision,
        ruleRevisionCount: row.ruleRevisionCount ?? 0,
        violationCount: row.violationCount ?? 0,
        failureCount: row.failureCount ?? 0,
        unlistedFailureCount: row.unlistedFailureCount ?? 0,
      },
    })),
    total: rows[0]?.total ?? 0,
  };
}

/**
 * The failure entries a repository audit's entries page lists for the audit's stored lists its record reads as none,
 * the failures `unreadable` makes, in the columns of that page's `entries`: one row for each list `lists.<name>` holds
 * NULL for (`listLengths`).
 */
function unreadableEntries(): SQL {
  return sql.join(LIST_NAMES.map((list, index) => {
    const failure = unreadable(list);
    return sql`SELECT 'failure' AS kind, ${JSON.stringify(failure)} AS payload, ${-1 - index} AS ordinal, NULL AS mode, ${failure.code} AS code,
      NULL AS path, ${failure.message} AS message, NULL AS ruleId, ${failure.clauseId} AS clauseId FROM lists WHERE lists.${sql.identifier(list)} IS NULL`;
  }), sql` UNION ALL `);
}

/** The distinct paths of repository audit `auditId`'s violations; none where its violation list does not read. */
function repositoryAuditViolationPaths(database: RerailDatabase, auditId: string): string[] {
  const rows = database.all<{ path: string }>(sql`
    WITH lists AS MATERIALIZED (SELECT ${listLengths()} FROM ${audits} WHERE ${audits.auditId} = ${auditId})
    SELECT DISTINCT json_extract(violation.value, '$.path') AS path
    FROM ${audits} audit, lists, json_each(CASE WHEN lists.violations IS NULL THEN '[]' ELSE audit.violations_json END) violation
    WHERE audit.audit_id = ${auditId} AND json_extract(violation.value, '$.path') IS NOT NULL`);
  return rows.map(row => row.path);
}

/**
 * A repository audit's violations and failures, a page at a time. Each stored list is tested once (`listLengths`): one
 * its record reads as none lists no entry, where `json_each` would raise on it for the whole page, and the page lists the
 * failure the record lists for it instead (`unreadableEntries`).
 */
function listRepositoryAuditEntries(
  database: RerailDatabase,
  query: RepositoryAuditEntryQuery,
): RepositoryAuditEntryPage | undefined {
  const repositoryAudit = database.select({ auditId: repositoryAudits.auditId }).from(repositoryAudits)
    .where(eq(repositoryAudits.auditId, query.auditId)).get();
  if (repositoryAudit === undefined) return undefined;
  const { limit, offset } = paging(query);
  const kind = query.kind ?? null;
  const mode = query.mode ?? null;
  const code = query.code?.trim() || null;
  const path = query.path?.trim() || null;
  const text = query.q?.trim() || null;
  const withheldPaths = JSON.stringify(query.withheld?.paths ?? []);
  const withheldMessage = query.withheld?.message ?? "";
  // `viewed`: each entry as the query's reader reads it. A withheld violation reads as its rule and path only, and the
  // first of a rule's at a path stands for all of them (`shown`); every other entry is its own.
  const rows = database.all<{ kind: "violation" | "failure"; payload: string; total: number }>(sql`
    WITH lists AS MATERIALIZED (SELECT ${listLengths()} FROM ${audits} WHERE ${audits.auditId} = ${query.auditId}),
    withheld_paths AS MATERIALIZED (SELECT value AS path FROM json_each(${withheldPaths})),
    entries AS (
      SELECT
        'violation' AS kind,
        violation.value AS payload,
        violation.key AS ordinal,
        json_extract(violation.value, '$.mode') AS mode,
        json_extract(violation.value, '$.code') AS code,
        json_extract(violation.value, '$.path') AS path,
        json_extract(violation.value, '$.message') AS message,
        json_extract(violation.value, '$.ruleId') AS ruleId,
        json_extract(violation.value, '$.clauseId') AS clauseId
      FROM ${audits} audit, lists, json_each(CASE WHEN lists.violations IS NULL THEN '[]' ELSE audit.violations_json END) violation
      WHERE audit.audit_id = ${query.auditId}
      UNION ALL
      SELECT
        'failure' AS kind,
        failure.value AS payload,
        failure.key AS ordinal,
        NULL AS mode,
        json_extract(failure.value, '$.code') AS code,
        json_extract(failure.value, '$.path') AS path,
        json_extract(failure.value, '$.message') AS message,
        json_extract(failure.value, '$.ruleId') AS ruleId,
        json_extract(failure.value, '$.clauseId') AS clauseId
      FROM ${audits} audit, lists, json_each(CASE WHEN lists.failures IS NULL THEN '[]' ELSE audit.failures_json END) failure
      WHERE audit.audit_id = ${query.auditId}
      UNION ALL
      ${unreadableEntries()}
    ),
    judged AS (
      SELECT entries.*, (kind = 'violation' AND path IN (SELECT path FROM withheld_paths)) AS withheld FROM entries
    ),
    viewed AS (
      SELECT
        kind, payload, mode, path, ruleId,
        CASE WHEN withheld THEN '' ELSE code END AS code,
        CASE WHEN withheld THEN ${withheldMessage} ELSE message END AS message,
        CASE WHEN withheld THEN '' ELSE clauseId END AS clauseId,
        ROW_NUMBER() OVER (
          PARTITION BY CASE WHEN withheld THEN 'withheld' || char(31) || coalesce(ruleId, '') || char(31) || path ELSE kind || char(31) || ordinal END
          ORDER BY ordinal
        ) AS shown
      FROM judged
    )
    SELECT kind, payload, count(*) OVER () AS total
    FROM viewed
    WHERE shown = 1
      AND (${kind} IS NULL OR kind = ${kind})
      AND (${mode} IS NULL OR mode = ${mode})
      AND (${code} IS NULL OR code = ${code})
      AND (${path} IS NULL OR path LIKE '%' || ${path} || '%')
      AND (${text} IS NULL OR lower(
        coalesce(code, '') || ' ' || coalesce(path, '') || ' ' || coalesce(message, '') || ' ' ||
        coalesce(ruleId, '') || ' ' || coalesce(clauseId, '')
      ) LIKE '%' || lower(${text}) || '%')
    ORDER BY CASE kind WHEN 'violation' THEN 0 ELSE 1 END, code, path
    LIMIT ${limit} OFFSET ${offset}
  `);
  return {
    entries: rows.map(row => ({ kind: row.kind, payload: JSON.parse(row.payload) as unknown })),
    total: rows[0]?.total ?? 0,
  };
}

/**
 * Per-rule evidence from the audits in one time range, keyed by `ruleId` — which is the catalog
 * rule id byte-for-byte. Rules with no evidence at all are absent; the caller reconciles against
 * the catalog so that absence never has to be inferred from a missing row. Read from the derived
 * tables (`audit-history.ts`): a range `[since, now)` holds a violation exactly when its rollup row
 * was last seen at or after `since`, and an audit's rules are those of its rule set.
 *
 * A rule's violations are counted as decision 0793 ("What one violation is", docs/final-shape/decisions) defines
 * one: a rule broken at one place in one file in one checkout (`violationIdentity`). Only a person may change that
 * decision; a coding agent must not change this count to contradict it, and stops to ask a maintainer if a change
 * seems to need it. Every finding of a violation in range is one violation however many audits recorded it, or
 * sessions it was reported to; it is Log only when every finding of it in range was. The rollup rows in range drive
 * the read, each an `audit_violations_key` probe for its owner's findings; a session's findings and the repository's are
 * probed apart, each with `=` (`audit-history.ts`).
 *
 * A rule's sessions are those whose audits recorded one, and those that claimed a tie that did (`audit_claimants`; an
 * unattributed audit has no claimant): a tie belongs to no session, and each session that claimed it was steered for it.
 * In one repository's figures, both the tie and the session are that repository's.
 *
 * An unattributed audit's findings count as any other's (#1617), by the same identity: the repository's own check
 * records an unfixed violation again every time it runs, which adds no violation. Of them, `unattributedViolations`
 * holds those whose every finding in range is unattributed: one an agent's audit found too is that agent's.
 */
function ruleActivity(database: RerailDatabase, since: number, repositoryId?: Repository, checkout?: string): Map<string, RuleActivityTotals> {
  const inCheckout = (alias: string) => (checkout === undefined ? sql`` : sql` AND ${sql.raw(`${alias}.workspace_root`)} = ${checkout}`);
  const reachSource = checkout === undefined
    ? sql`SELECT ruleId, sessionId, lastSeenAt FROM seen UNION ALL SELECT ruleId, sessionId, NULL FROM claimed`
    : sql`SELECT ruleId, sessionId, startedAt AS lastSeenAt FROM recorded UNION ALL SELECT ruleId, sessionId, startedAt AS lastSeenAt FROM claimed`;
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
    WITH seen AS MATERIALIZED (
      SELECT
        ${ruleViolationRollup.ruleId} AS ruleId,
        ${ruleViolationRollup.violationKey} AS violationKey,
        ${ruleViolationRollup.sessionId} AS sessionId,
        ${ruleViolationRollup.repositoryId} AS repositoryId,
        ${ruleViolationRollup.lastSeenAt} AS lastSeenAt
      FROM ${ruleViolationRollup}
      WHERE ${ruleViolationRollup.lastSeenAt} >= ${since} AND ${scopedOwner(ruleViolationRollup.sessionId, ruleViolationRollup.repositoryId, repositoryId)}
    ),
    recorded AS MATERIALIZED (
      SELECT seen.ruleId AS ruleId, ${violationIdentity("violation")} AS violation, violation.logged AS logged,
        violation.session_id AS sessionId, violation.started_at AS startedAt, violation.attribution IS 'unattributed' AS unattributed
      FROM seen CROSS JOIN ${auditViolations} violation
        ON violation.session_id = seen.sessionId AND violation.rule_id = seen.ruleId
          AND violation.violation_key = seen.violationKey AND violation.started_at >= ${since}
      WHERE seen.sessionId IS NOT NULL${inCheckout("violation")}
      UNION ALL
      SELECT seen.ruleId, ${violationIdentity("violation")}, violation.logged, NULL, violation.started_at, violation.attribution IS 'unattributed'
      FROM seen CROSS JOIN ${auditViolations} violation
        ON violation.session_id IS NULL AND violation.rule_id = seen.ruleId
          AND violation.violation_key = seen.violationKey AND violation.started_at >= ${since}
      WHERE seen.sessionId IS NULL AND violation.repository_id = seen.repositoryId${inCheckout("violation")}
    ),
    -- One row for each violation: Log only when every finding of it in range was logged, unattributed when every one was.
    decided AS (
      SELECT ruleId, violation, min(logged) AS logged, min(unattributed) AS unattributed FROM recorded GROUP BY ruleId, violation
    ),
    violations AS (
      SELECT ruleId, count(*) AS violations, sum(logged) AS loggedViolations, sum(unattributed) AS unattributedViolations
      FROM decided GROUP BY ruleId
    ),
    -- Each session that claimed a tie found in range: read from the ties alone, as the rollup's rows of no session hold
    -- the repository's unattributed violations too, which no session claims.
    claimed AS (
      SELECT DISTINCT violation.rule_id AS ruleId, claim.session_id AS sessionId, violation.started_at AS startedAt
      FROM ${auditViolations} violation INDEXED BY audit_violations_tie
      JOIN ${auditClaimants} claim ON claim.audit_id = violation.audit_id
      WHERE violation.attribution = 'tie' AND violation.rule_id IS NOT NULL AND violation.started_at >= ${since}
        AND ${scopedOwner(sql`violation.session_id`, sql`violation.repository_id`, repositoryId)}
        AND ${scopedSessions(sql`claim.session_id`, repositoryId)}${inCheckout("violation")}
    ),
    reach AS (
      SELECT ruleId, count(DISTINCT sessionId) AS sessions, max(lastSeenAt) AS lastSeenAt
      FROM (${reachSource})
      GROUP BY ruleId
    ),
    uses AS (
      SELECT ${auditRuleSetUses.ruleSetId} AS ruleSetId, count(*) AS audits
      FROM ${auditRuleSetUses}${usesJoin}
      WHERE ${auditRuleSetUses.startedAt} >= ${since} AND ${scopedOwner(auditRuleSetUses.sessionId, auditRuleSetUses.repositoryId, repositoryId)}
      GROUP BY ${auditRuleSetUses.ruleSetId}
    ),
    audited AS (
      SELECT ${auditRuleSetRules.ruleId} AS ruleId, sum(uses.audits) AS audits
      FROM uses JOIN ${auditRuleSetRules} ON ${auditRuleSetRules.ruleSetId} = uses.ruleSetId
      GROUP BY ${auditRuleSetRules.ruleId}
    ),
    measured AS (
      SELECT ruleId FROM violations
      UNION
      SELECT ruleId FROM audited
    )
    SELECT
      measured.ruleId AS ruleId,
      coalesce(violations.violations, 0) AS violations,
      coalesce(reach.sessions, 0) AS sessions,
      reach.lastSeenAt AS lastSeenAt,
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
 * claimed (`audit_claimants`), as its row in `sessions_list` counts them. The rollup holds only violations that name a
 * rule, so the few stored without one are read from `audit_violations` (index on rule and start). A tie's violations
 * are read through its rollup rows, the repository's, each an `audit_violations_repository_key` probe; in one
 * repository's count, both the tie and the session are that repository's. Unattributed violations have no claimant, so
 * they count for no session.
 */
function sessionsWithViolations(database: RerailDatabase, since: number, repositoryId?: Repository, checkout?: string): number {
  if (checkout !== undefined) {
    return database.all<{ sessions: number }>(sql`
      SELECT count(*) AS sessions FROM (
        SELECT violation.session_id AS session_id FROM ${auditViolations} violation
        WHERE violation.started_at >= ${since} AND violation.workspace_root = ${checkout}
          AND violation.session_id IS NOT NULL AND ${scopedSessions(sql`violation.session_id`, repositoryId)}
        UNION
        SELECT claim.session_id FROM ${auditViolations} violation
        JOIN ${auditClaimants} claim ON claim.audit_id = violation.audit_id
        WHERE violation.started_at >= ${since} AND violation.workspace_root = ${checkout}
          AND violation.session_id IS NULL AND violation.attribution IS NOT 'unattributed'
          AND ${scopedOwner(sql`violation.session_id`, sql`violation.repository_id`, repositoryId)}
          AND ${scopedSessions(sql`claim.session_id`, repositoryId)}
      )
    `)[0]?.sessions ?? 0;
  }
  return database.all<{ sessions: number }>(sql`
    SELECT count(*) AS sessions FROM (
      SELECT ${ruleViolationRollup.sessionId} AS session_id FROM ${ruleViolationRollup}
      WHERE ${ruleViolationRollup.lastSeenAt} >= ${since} AND ${ruleViolationRollup.sessionId} IS NOT NULL
        AND ${scopedSessions(ruleViolationRollup.sessionId, repositoryId)}
      UNION
      SELECT ${auditViolations.sessionId} FROM ${auditViolations}
      WHERE ${auditViolations.ruleId} IS NULL AND ${auditViolations.startedAt} >= ${since} AND ${auditViolations.sessionId} IS NOT NULL
        AND ${scopedSessions(auditViolations.sessionId, repositoryId)}
      UNION
      SELECT claim.session_id FROM ${ruleViolationRollup} seen
      CROSS JOIN ${auditViolations} violation
        ON violation.session_id IS NULL AND violation.repository_id = seen.repository_id AND violation.rule_id = seen.rule_id
          AND violation.violation_key = seen.violation_key AND violation.started_at >= ${since}
      JOIN ${auditClaimants} claim ON claim.audit_id = violation.audit_id
      WHERE seen.last_seen_at >= ${since} AND seen.session_id IS NULL
        AND ${scopedOwner(sql`seen.session_id`, sql`seen.repository_id`, repositoryId)} AND ${scopedSessions(sql`claim.session_id`, repositoryId)}
    )
  `)[0]?.sessions ?? 0;
}

/** A history row's place in newest-first order: audit start, then audit id (both descending), then report order. */
const historyCursorSchema = z.tuple([z.number().int(), z.string(), z.number().int().nonnegative()]);

/** A row of the history's page: its stored violation as JSON text, NULL where its audit's text does not parse. */
interface HistoryRow {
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
  origin: AuditOrigin;
  gitOperation: string | null;
}

/**
 * The violation a history row reads: the JSON text of its audit's stored item at its place, when that is a JSON
 * object. None for a row whose audit's text does not parse (its payload NULL) or holds another JSON value there, or
 * no item at all.
 */
function rowViolation(row: HistoryRow): CodeRuleViolation | undefined {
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
function readableHistory(source: AuditSource, rows: readonly HistoryRow[]): ViolationHistoryPage["violations"] {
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
      origin: row.origin,
      gitOperation: row.gitOperation,
    });
  }
  return entries;
}

/** The line that names an audit whose violations the history leaves out (`readableHistory`), once for each audit (`auditColumnPlace`). */
function sayHistoryLeftOut({ database, log }: AuditSource, auditId: string): void {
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
function historyMatching(query: NormalizedHistoryQuery, repositoryId: Repository, row: string, since = true): SQL {
  const column = (name: string) => sql.raw(`${row}.${name}`);
  const { ruleId, sessionId } = query;
  const checkout = query.checkout?.trim() || null;
  const claimed = sql`(${column("session_id")} IS NULL AND ${column("audit_id")} IN (
    SELECT ${auditClaimants.auditId} FROM ${auditClaimants} WHERE ${auditClaimants.sessionId} = ${sessionId}))`;
  return and(
    since ? sql`${column("started_at")} >= ${query.since}` : undefined,
    scopedOwner(column("session_id"), column("repository_id"), repositoryId),
    ruleId === null ? undefined : sql`${column("rule_id")} = ${ruleId}`,
    checkout === null ? undefined : sql`${column("workspace_root")} = ${checkout}`,
    sessionId === null ? undefined : sql`(${column("session_id")} = ${sessionId} OR ${claimed})`,
  ) ?? sql`1 = 1`;
}

/** `other` is a finding of `row`'s violation (`violationIdentity`): the same rule, checkout and key. */
const samePlace = (other: string, row: string) =>
  sql.raw(`${other}.rule_id IS ${row}.rule_id AND ${other}.workspace_root IS ${row}.workspace_root AND ${other}.violation_key = ${row}.violation_key`);

/** Whether `finding` is an agent's audit's, not an unattributed one's. */
const byAgent = (finding: string) => `(${finding}.attribution IS NOT 'unattributed')`;

/**
 * `newer` comes after `row` in the order findings are listed in, newest first: started later, then by audit and place.
 * Its first term bounds the `audit_violations_place` probe at `row`'s time.
 */
const newerThan = (newer: string, row: string) => sql.raw(`(${newer}.started_at >= ${row}.started_at AND (${newer}.started_at > ${row}.started_at
  OR ${newer}.audit_id > ${row}.audit_id OR (${newer}.audit_id = ${row}.audit_id AND ${newer}.ordinal < ${row}.ordinal)))`);

/**
 * Whether `shown` is the finding its violation is shown by: of the violation's findings `query` matches, its newest an
 * agent's audit made, else its newest, so exactly one is. Two `audit_violations_place` probes: no finding as much an
 * agent's is newer, a seek from `shown`'s time on, which `shown` being in range keeps in range; and, for an unattributed
 * one, no agent's finding in range at all.
 */
const shownFinding = (query: NormalizedHistoryQuery, repositoryId: Repository) => sql`NOT EXISTS (
  SELECT 1 FROM ${auditViolations} better INDEXED BY audit_violations_place
  WHERE ${samePlace("better", "shown")} AND ${newerThan("better", "shown")} AND ${sql.raw(`${byAgent("better")} >= ${byAgent("shown")}`)}
    AND ${historyMatching(query, repositoryId, "better", false)})
  AND (${sql.raw(byAgent("shown"))} OR NOT EXISTS (
  SELECT 1 FROM ${auditViolations} better INDEXED BY audit_violations_place
  WHERE ${samePlace("better", "shown")} AND ${sql.raw(byAgent("better"))} AND ${historyMatching(query, repositoryId, "better")}))`;

/** Whether any in-range finding of the shown violation meets `condition`. */
const historyOutcomeHas = (query: NormalizedHistoryQuery, repositoryId: Repository, condition: SQL) => sql`EXISTS (
  SELECT 1 FROM ${auditViolations} outcome_member INDEXED BY audit_violations_place
  WHERE ${samePlace("outcome_member", "shown")} AND ${historyMatching(query, repositoryId, "outcome_member")}
    AND outcome_member.logged = 0 AND ${condition})`;

/** Test the violation's outcome without changing which finding shows it or dropping any of its findings. */
function historyOutcomeMatching(query: NormalizedHistoryQuery, repositoryId: Repository): SQL {
  const filter = query.outcomeFilter?.(repositoryId, query);
  if (filter === undefined) return sql`1 = 1`;
  const attributed = sql.raw(byAgent("shown"));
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
function historyTotal(query: NormalizedHistoryQuery, repositoryId: Repository): SQL {
  const matching = sql`${historyMatching(query, repositoryId, "shown")} AND ${historyOutcomeMatching(query, repositoryId)}`;
  const walk = query.sessionId !== null ? sql`` : sql.raw("INDEXED BY audit_violations_place");
  if (query.attribution === undefined) {
    return sql`SELECT count(*) AS total FROM (SELECT DISTINCT shown.rule_id, shown.workspace_root, shown.violation_key
      FROM ${auditViolations} shown ${walk} WHERE ${matching})`;
  }
  // A violation is shown by an unattributed finding exactly when no agent's audit found it.
  if (query.attribution === "unattributed") {
    return sql`SELECT count(*) AS total FROM (SELECT 1 FROM ${auditViolations} shown ${walk} WHERE ${matching}
      GROUP BY shown.rule_id, shown.workspace_root, shown.violation_key HAVING max(shown.attribution IS NOT 'unattributed') = 0)`;
  }
  return sql`SELECT count(*) AS total FROM ${auditViolations} shown
    WHERE ${matching} AND shown.attribution = ${query.attribution} AND ${shownFinding(query, repositoryId)}`;
}

/**
 * The violations whose finding shown (the `shown` row: its `started_at`, `audit_id` and `ordinal`) comes after
 * `cursor`'s place in newest-first order, as a condition; every one without a cursor.
 */
function historyContinuing(cursor: string | undefined): SQL {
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
function historyWalk({ ruleId, sessionId }: HistoryIds): SQL {
  if (sessionId !== null) return sql``;
  return sql.raw(ruleId !== null ? "INDEXED BY audit_violations_rule_started" : "INDEXED BY audit_violations_started");
}

/**
 * The page of `rows`, read `limit` and one more: the first `limit` rows' readable entries (`readableHistory`), and a
 * cursor after the last of those rows, readable or not, when the one more exists.
 */
function historyPage(source: AuditSource, rows: readonly HistoryRow[], limit: number, total: number): ViolationHistoryPage {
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
function listViolationHistory(source: AuditSource, input: ViolationHistoryQuery, repositoryId?: Repository): ViolationHistoryPage {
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
      ${audits.origin} AS origin, ${audits.gitOperation} AS gitOperation,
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

function workspaceRoots(database: RerailDatabase, auditIds: readonly string[]): Map<string, string> {
  // The ids go in as one JSON array, so a page of any size is one statement with one bound value.
  const rows = database.select({ auditId: audits.auditId, workspaceRoot: audits.workspaceRoot }).from(audits)
    .where(sql`${audits.auditId} IN (SELECT value FROM json_each(${JSON.stringify(auditIds)}))`).all();
  return new Map(rows.map(row => [row.auditId, row.workspaceRoot]));
}

/**
 * Durable, local-only audit bookkeeping. It never emits session events. Every write goes through the database's record
 * writer (`openRecordWriter`): made at once, or, while another process holds the write lock, in order once it is given
 * back, never waiting on the caller's thread; its times are taken when it is asked for. Every read here is of what this
 * process recorded, so it makes the waiting writes first (`#recorded`).
 */
export class SqliteAuditStore implements AuditRecorder, AuditReader {
  readonly supportsResultPages = true;
  readonly path: string;
  readonly #database: RerailDatabase;
  readonly #ownsDatabase: boolean;
  readonly #records: RecordWriter;

  constructor(path: string, database?: RerailDatabase, ownership: "owned" | "borrowed" = "owned") {
    this.path = path;
    this.#ownsDatabase = database === undefined || ownership === "owned";
    this.#database = database ?? openRerailDatabase(path);
    this.#records = openRecordWriter(path);
  }

  start(input: AuditInput): string {
    const auditId = randomUUID();
    const provenance = input.ruleProvenance ?? [];
    const startedAt = Date.now();
    const claimants = claimantRows(auditId, input);
    // In one immediate transaction (`RecordWrite`): the owner and provenance lookups, the insert and its claimants take
    // the write lock together.
    this.#records.write(database => {
      database
        .insert(audits)
        .values({
          auditId: auditId,
          ...auditOwner(database, input),
          workspaceRoot: input.workspaceRoot,
          scope: input.scope,
          mode: input.mode,
          revision: input.revision,
          catalogRevision: input.catalogRevision,
          ruleRevisions: input.ruleRevisions,
          paths: input.paths,
          ruleProvenance: [],
          // Every audit names a stored copy, `[]` included (one row for all that ran no rules): an audit that names
          // none is one a Rerail older than `audit-rule-provenance-once` wrote, and the daemon's move of older audits'
          // provenance waits while such audits come (`rule-provenance-move.ts`).
          ruleProvenanceId: storedRuleProvenanceId(database, provenance),
          startedAt,
          finishedAt: null,
          status: "running",
          violations: [],
          failures: [],
          attribution: input.attribution ?? null,
          logReason: input.logReason ?? null,
          ...changeOrigin(input),
        })
        .run();
      if (claimants.length > 0) database.insert(auditClaimants).values(claimants).run();
    });
    return auditId;
  }
  appendResultPage(
    auditId: string,
    pageIndex: number,
    result: Pick<AuditResult, "violations" | "failures">,
  ): void {
    const violations = JSON.stringify(storedViolations(result.violations ?? []));
    const failures = JSON.stringify(storedFailures(result.failures ?? []));
    this.#records.write(database => database.$client
      .prepare(
        "INSERT INTO audit_result_pages(audit_id,page_index,violations_json,failures_json) " +
          "SELECT ?,?,?,? WHERE EXISTS (SELECT 1 FROM audits WHERE audit_id=? AND status='running') " +
          "ON CONFLICT(audit_id,page_index) DO UPDATE SET violations_json=excluded.violations_json,failures_json=excluded.failures_json",
      )
      .run(auditId, pageIndex, violations, failures, auditId), violations.length + failures.length);
  }

  finishResultPages(auditId: string, status: AuditStatus, unlistedFailureCount = 0): void {
    const finishedAt = Date.now();
    this.#records.write(database => {
      const finished = database.$client
        .prepare(
          "UPDATE audits SET status=?, finished_at=?, " +
            "violations_json=COALESCE((SELECT json_group_array(json(j.value)) FROM audit_result_pages p, json_each(p.violations_json) j WHERE p.audit_id=audits.audit_id ORDER BY p.page_index,j.key),'[]'), " +
            "failures_json=COALESCE((SELECT json_group_array(json(j.value)) FROM audit_result_pages p, json_each(p.failures_json) j WHERE p.audit_id=audits.audit_id ORDER BY p.page_index,j.key),'[]') " +
            "WHERE audit_id=? AND status='running'",
        )
        .run(status, finishedAt, auditId).changes > 0;
      if (finished) recordUnlisted(database, auditId, unlistedFailureCount);
      database.delete(auditResultPages).where(eq(auditResultPages.auditId, auditId)).run();
    });
  }

  progress(auditId: string, result: Pick<AuditResult, "violations" | "failures" | "unlistedFailureCount">): void {
    const violations = result.violations === undefined ? undefined : storedViolations(result.violations);
    const failures = result.failures === undefined ? undefined : storedFailures(result.failures);
    this.#records.write(database => {
      const running = database
        .update(audits)
        .set({ ...(violations === undefined ? {} : { violations }), ...(failures === undefined ? {} : { failures }) })
        .where(and(eq(audits.auditId, auditId), eq(audits.status, "running")))
        .run().changes > 0;
      if (running && failures !== undefined) recordUnlisted(database, auditId, result.unlistedFailureCount ?? 0);
    });
  }

  finish(auditId: string, result: AuditResult): void {
    const terminal = {
      status: result.status,
      violations: storedViolations(result.violations ?? []),
      failures: storedFailures(result.failures ?? []),
      finishedAt: Date.now(),
    };
    // Interruption and database reset may win a race with an evaluator's late
    // completion. Only the first terminal transition owns the persisted result.
    this.#records.write(database => {
      const finished = database
        .update(audits)
        .set(terminal)
        .where(and(eq(audits.auditId, auditId), eq(audits.status, "running")))
        .run().changes > 0;
      if (finished) recordUnlisted(database, auditId, result.unlistedFailureCount ?? 0);
    });
  }

  interrupt(sessionId: string): void {
    // What the session runs: its own audits, and those it runs for the repository or another session's change. A
    // writer audit another session runs for this one is that session's run, so this session's open leaves it be.
    const runs = or(and(eq(audits.sessionId, sessionId), isNull(audits.recordedBy)), eq(audits.recordedBy, sessionId));
    const running = and(eq(audits.status, "running"), runs);
    const finishedAt = Date.now();
    // Read first: an update takes the write lock even when it matches no row, and every evaluator's open asks this of a
    // session that mostly runs nothing. A start still waiting for the lock is no row yet, so the writer then writes.
    const idle = (): boolean => this.#database.select({ auditId: audits.auditId }).from(audits).where(running).limit(1).get() === undefined;
    this.#records.writeUnless(idle, database => database.update(audits).set({ status: "interrupted", finishedAt }).where(running).run());
  }

  get(auditId: string): AuditRecord | undefined {
    const database = this.#recorded();
    const row = database.select(auditColumns(database)).from(audits).where(eq(audits.auditId, auditId)).get();
    return row === undefined ? undefined : records({ database, log: process.stderr }, [row])[0];
  }
  list(query: AuditQuery = {}, repositoryIds?: readonly string[]): AuditPage {
    return listAudits({ database: this.#recorded(), log: process.stderr }, query, repositoryIds);
  }
  listRepositoryAudits(query: RepositoryAuditQuery = {}, repositoryIds?: readonly string[]): RepositoryAuditPage {
    return listRepositoryAudits(this.#recorded(), query, repositoryIds);
  }
  listRepositoryAuditEntries(query: RepositoryAuditEntryQuery): RepositoryAuditEntryPage | undefined {
    return listRepositoryAuditEntries(this.#recorded(), query);
  }
  repositoryAuditViolationPaths(auditId: string): string[] {
    return repositoryAuditViolationPaths(this.#recorded(), auditId);
  }
  ruleActivity(since: number, repositoryIds?: readonly string[], checkout?: string): Map<string, RuleActivityTotals> {
    return ruleActivity(this.#recorded(), since, repositoryIds, checkout);
  }
  listViolationHistory(query: ViolationHistoryQuery, repositoryIds?: readonly string[]): ViolationHistoryPage {
    return listViolationHistory({ database: this.#recorded(), log: process.stderr }, query, repositoryIds);
  }
  workspaceRoots(auditIds: readonly string[]): Map<string, string> {
    return workspaceRoots(this.#recorded(), auditIds);
  }
  claimants(auditIds: readonly string[]): Map<string, AgentRef[]> {
    return readClaimants(this.#recorded(), auditIds);
  }
  sessionsWithViolations(since: number, repositoryIds?: readonly string[], checkout?: string): number {
    return sessionsWithViolations(this.#recorded(), since, repositoryIds, checkout);
  }

  latestSummary(sessionId: string): AuditSummary | undefined {
    return latestAuditSummary(this.#recorded(), sessionId);
  }

  /**
   * The connection for a read of what this process recorded, its waiting writes made first: a scan's verdict reads the
   * audits it just made, which a holder of a moment in another process would otherwise hide.
   */
  #recorded(): RerailDatabase {
    flushRecordWrites(this.path);
    return this.#database;
  }

  close(): void {
    this.#records.close();
    if (this.#ownsDatabase) this.#database.$client.close();
  }
}

/** Keeps how many failures an audit had beyond those it lists, replacing what it kept before; none when it lists all. */
function recordUnlisted(database: RerailDatabase, auditId: string, count: number): void {
  database.delete(auditUnlistedFailures).where(eq(auditUnlistedFailures.auditId, auditId)).run();
  if (count > 0) database.insert(auditUnlistedFailures).values({ auditId, count }).run();
}

/**
 * Read-only audit view that remains empty until a writer has created the database. With a
 * `repositoryId` (or several), listings and aggregates cover only runs of those sessions; a run or
 * session addressed by its id is found whichever repository recorded it.
 */
export class SqliteAuditReader implements AuditReader {
  readonly path: string;
  readonly #database: LazyReadonlyRerailDatabase;
  readonly #repositoryId: Repository;
  readonly #log: AuditSource["log"];

  /** `log`: where the line that names an audit whose stored lists do not read goes (`sayUnreadable`). */
  constructor(path: string, { repositoryId, log = process.stderr }: { repositoryId?: string | readonly string[]; log?: AuditSource["log"] } = {}) {
    this.path = path;
    this.#repositoryId = repositoryId;
    this.#log = log;
    this.#database = new LazyReadonlyRerailDatabase(path);
  }

  get(auditId: string): AuditRecord | undefined {
    const database = this.#database.open();
    if (database === undefined) return undefined;
    const row = database.select(auditColumns(database)).from(audits).where(eq(audits.auditId, auditId)).get();
    return row === undefined ? undefined : records({ database, log: this.#log }, [row])[0];
  }
  list(query: AuditQuery = {}, repositoryIds?: readonly string[]): AuditPage {
    const database = this.#database.open();
    return database === undefined ? { audits: [], total: 0 } : listAudits({ database, log: this.#log }, query, repositoryIds ?? this.#repositoryId);
  }
  listRepositoryAudits(query: RepositoryAuditQuery = {}, repositoryIds?: readonly string[]): RepositoryAuditPage {
    const database = this.#database.open();
    return database === undefined
      ? { repositories: [], total: 0 }
      : listRepositoryAudits(database, query, repositoryIds ?? this.#repositoryId);
  }
  listRepositoryAuditEntries(query: RepositoryAuditEntryQuery): RepositoryAuditEntryPage | undefined {
    const database = this.#database.open();
    return database === undefined ? undefined : listRepositoryAuditEntries(database, query);
  }
  repositoryAuditViolationPaths(auditId: string): string[] {
    const database = this.#database.open();
    return database === undefined ? [] : repositoryAuditViolationPaths(database, auditId);
  }
  ruleActivity(since: number, repositoryIds?: readonly string[], checkout?: string): Map<string, RuleActivityTotals> {
    const database = this.#database.open();
    return database === undefined ? new Map() : ruleActivity(database, since, repositoryIds ?? this.#repositoryId, checkout);
  }
  listViolationHistory(query: ViolationHistoryQuery, repositoryIds?: readonly string[]): ViolationHistoryPage {
    // A malformed cursor is refused whether or not any history exists yet.
    if (query.cursor !== undefined) decodeCursor(query.cursor, historyCursorSchema);
    const database = this.#database.open();
    return database === undefined
      ? { violations: [], total: 0, nextCursor: null }
      : listViolationHistory({ database, log: this.#log }, query, repositoryIds ?? this.#repositoryId);
  }
  workspaceRoots(auditIds: readonly string[]): Map<string, string> {
    const database = this.#database.open();
    return database === undefined ? new Map() : workspaceRoots(database, auditIds);
  }
  claimants(auditIds: readonly string[]): Map<string, AgentRef[]> {
    const database = this.#database.open();
    return database === undefined ? new Map() : readClaimants(database, auditIds);
  }
  sessionsWithViolations(since: number, repositoryIds?: readonly string[], checkout?: string): number {
    const database = this.#database.open();
    return database === undefined ? 0 : sessionsWithViolations(database, since, repositoryIds ?? this.#repositoryId, checkout);
  }

  latestSummary(sessionId: string): AuditSummary | undefined {
    const database = this.#database.open();
    return database === undefined ? undefined : latestAuditSummary(database, sessionId);
  }

  /**
   * Of `auditIds`, those whose stored lists their records all read (`unreadableLists`), in one statement and with no list
   * parsed in JavaScript: each stored rule provenance copy they name is tested once, however many of them name it.
   */
  readableAudits(auditIds: readonly string[]): Set<string> {
    const ids = sql`(SELECT value FROM json_each(${JSON.stringify(auditIds)}))`;
    // A copy's test joined by its id, as `ruleProvenanceText` reads the copy; the audit's own text where it names none.
    const provenance = sql`coalesce(copies.held, ${holdsList(audits.ruleProvenance, "object")})`;
    const held = Object.fromEntries(LIST_NAMES.map(list => [
      list, list === "ruleProvenance" ? provenance : holdsList(listText(list), STORED_LISTS[list].item),
    ])) as Record<StoredList, SQL>;
    const rows = this.#database.open()?.all<{ auditId: string }>(sql`WITH copies AS MATERIALIZED (
        SELECT provenance_id, ${holdsList(sql`rule_provenance_json`, "object")} AS held FROM ${auditRuleProvenances}
        WHERE provenance_id IN (SELECT rule_provenance_id FROM ${audits} WHERE audit_id IN ${ids}))
      SELECT ${audits.auditId} AS auditId FROM ${audits} LEFT JOIN copies ON copies.provenance_id = ${audits.ruleProvenanceId}
      WHERE ${audits.auditId} IN ${ids} AND ${unreadableLists(held)} = 0`) ?? [];
    return new Set(rows.map(row => row.auditId));
  }

  close(): void {
    this.#database.close();
  }
}
