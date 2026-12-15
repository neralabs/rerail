import { existsSync } from "node:fs";
import { dirname, isAbsolute } from "node:path";
import { createInsertSchema, createSelectSchema } from "drizzle-zod";
import { eq } from "drizzle-orm";
import { z } from "zod";
import { buildSteer, SECRET_FILE_FINDING_MESSAGE, withheldViolation, type CodeRuleViolation, type CodeRuleViolationFix, type CodeRuleSourceSpan } from "../engine/code-rule/code-rule.js";
import { steerShell } from "../engine/code-rule/rerail-steer.js";
import { AUDIT_ATTRIBUTIONS, AUDIT_BLIND_REASONS, AUDIT_FAILURE_CODES, AUDIT_MODES, AUDIT_ORIGINS, AUDIT_SCOPES, AUDIT_STATUSES, LOG_REASONS, type AuditFailure } from "../engine/audit/audit.js";
import type { AuditQuery, RepositoryAuditEntryQuery, RepositoryAuditQuery, ViolationFinding, ViolationHistoryEntry, ViolationHistoryQuery } from "../engine/audit/audit-store.js";
import { checkoutRealpath, physicalPath, withinCheckout } from "../engine/catalog/checkout-control.js";
import { checkoutAcceptance, placedCheckout } from "../engine/catalog/repository-registry.js";
import { budgetStops } from "../engine/rr/rr-over-budget.js";
import { RERAIL_HOSTS, type AgentRef } from "../engine/adapter-contract.js";
import { internalTesting } from "../engine/internal-testing.js";
import { agentTranscriptPayload } from "../engine/transcript-boundary.js";
import { CHECKOUT_PATH_RESOLUTIONS, checkoutPathBoundary, sensitiveByName, type CheckoutPathBoundary } from "../engine/path-boundary.js";
import { audits, presentationPreferences, PRESENTATION_HOSTS, events, provenanceClaims, sessions, workLinks } from "../engine/storage/schema.js";
import { sessionHookFailures } from "../engine/storage/hook-records/hook-failures.js";
import { defaultRerailHome } from "../engine/storage/rerail-home.js";
import {
  auditControlsSchema,
  auditSettingsPatchSchema,
  repositoryAuditSchema,
  auditRequestInputSchema,
  auditRequestSchema,
} from "../engine/audit/audit-control-schema.js";
import { RULE_MODES } from "../engine/catalog/rule-mode.js";
import { rulePackListSchema } from "./rule-pack-contracts.js";
import { SESSION_EVENT_PAGE_LIMIT, type DeclineNote, type DeliveredViolations, type SessionHud, type StoredSessionSummary } from "../runtime/session-store.js";
import type { ApiCaller } from "../engine/catalog/repository-model.js";
import { ApiError, defineOperation, experimentalSummary, writtenWhenFree, type Operation, type RerailApiStores } from "./operation.js";
import { mergeAssistOperations } from "./merge-assist-operations.js";
import { activityRules, callerRepositoryKey, checkoutRuleCatalog, historyCheckout, historyScope, repositoryOperations, resolveTarget, turnedOffRuleCount, within } from "./repository-operations.js";
import { inactiveField, inactiveOf, targetShape } from "./repository-contracts.js";
import { VIOLATION_OUTCOMES } from "../engine/audit/audit-store.js";
import { violationOutcomeQuery } from "../runtime/session-store.js";
import { agentRefSchema, presentationDaemonSchema, presentationResponseSchema, sessionResponseSchema, sessionSummarySchema } from "./session-contracts.js";
import { ruleLanguages } from "../engine/rr/rr-rule-scope.js";

/** How many of a session's `source-discovery-gap` places `sessions_get` lists: what the dashboard shows of them. */
const DISCOVERY_GAP_PLACES = 20;

/** Query strings arrive as text; MCP arguments arrive typed. Accept both. */
const booleanParameter = z.union([z.boolean(), z.stringbool()]);
const countParameter = z.coerce.number().int().nonnegative();

export const eventRecordSchema = createSelectSchema(events)
  .omit({ payloadJson: true, payloadV8: true })
  .extend({ payload: z.unknown() });

export const workLinkRecordSchema = createSelectSchema(workLinks);
export const workLinkInputSchema = createInsertSchema(workLinks).pick({ kind: true, reference: true, url: true });

const ruleId = z.object({ id: z.string().min(1) });

const codeRuleSourceSpanSchema: z.ZodType<CodeRuleSourceSpan> = z.object({
  startByte: z.number().int(),
  endByte: z.number().int(),
  startLine: z.number().int(),
  startColumn: z.number().int(),
  endLine: z.number().int(),
  endColumn: z.number().int(),
}).strict();

const codeRuleViolationFixSchema: z.ZodType<CodeRuleViolationFix> = z.object({
  span: codeRuleSourceSpanSchema,
  text: z.string().describe("Replacement text for the span. A suggestion only; Rerail never applies it."),
}).strict();

const codeRuleViolationSchema: z.ZodType<CodeRuleViolation> = z.object({
  id: z.string(),
  ruleId: z.string(),
  clauseId: z.string(),
  code: z.string(),
  mode: z.enum(RULE_MODES),
  message: z.string(),
  path: z.string().optional(),
  span: codeRuleSourceSpanSchema.optional(),
  captures: z.record(z.string(), z.array(codeRuleSourceSpanSchema)),
  variables: z.record(z.string(), z.union([z.boolean(), z.number(), z.string()])),
  fix: codeRuleViolationFixSchema.optional(),
}).strict();

/**
 * A boundary for paths under `root` when it is an absolute folder whose real path lies inside `checkout` (anywhere,
 * with no `checkout`); else none.
 */
function boundaryInside(checkout: string | undefined, root: string): CheckoutPathBoundary | undefined {
  if (!isAbsolute(root)) return undefined;
  try {
    const real = checkoutRealpath(root);
    return checkout !== undefined && within(checkout, real) === undefined ? undefined : checkoutPathBoundary(real);
  } catch {
    // The folder is gone since its audit ran.
    return undefined;
  }
}

/**
 * Whether a finding's path is secret-like for a coding agent at work in `checkout`: by its name, or by where it leads
 * from `root`, the folder its audit ran in. The runtime keeps the path relative to that folder and its steer judged it
 * there, so from a session in `web`, `conf/config.py` with `web/conf` a link to `../.aws` is one. A folder outside
 * `checkout` (a worktree beside it, one a link leads out to, one gone or not recorded) is not read: its findings are
 * judged by name. With no `checkout` (a person's read), the folder is read wherever it is. One judge serves one answer:
 * it reads each folder's real path once and resolves at most CHECKOUT_PATH_RESOLUTIONS distinct paths across all its
 * folders, past which it judges by name.
 */
function recordedPathJudge(checkout: string | undefined): (root: string | undefined, path: string) => boolean {
  const boundaries = new Map<string, CheckoutPathBoundary | undefined>();
  const resolved = new Set<string>();
  const boundaryOf = (root: string | undefined): CheckoutPathBoundary | undefined => {
    if (root === undefined) return undefined;
    if (!boundaries.has(root)) boundaries.set(root, boundaryInside(checkout, root));
    return boundaries.get(root);
  };
  return (root, path) => {
    if (sensitiveByName(path)) return true;
    const boundary = boundaryOf(root);
    const key = `${root}\0${path}`;
    if (boundary === undefined || (!resolved.has(key) && resolved.size >= CHECKOUT_PATH_RESOLUTIONS)) return false;
    resolved.add(key);
    return boundary.sensitive(path);
  };
}

/**
 * Whether a violation's path is secret-like for `caller`, a coding agent, given the folder its audit ran in
 * ({@link recordedPathJudge}). Make one judge per answer.
 */
function agentPathJudge(caller: ApiCaller): (root: string | undefined, path: string) => boolean {
  if (caller.kind === "person") return () => false;
  // Defensive: every list calls historyScope first, which refuses an agent with no checkout.
  return caller.checkout === undefined ? (_root, path) => sensitiveByName(path) : recordedPathJudge(caller.checkout);
}

/**
 * Violations as `caller` may see them, each with the folder its audit ran in. A coding agent sees one in a secret-like
 * file ({@link agentPathJudge}) by rule and file only, as the in-session steer says it ({@link withheldViolation}):
 * the message may carry the file's text through the rule's metavariables, `variables` are that text, the fix is its
 * replacement, and its clause, code, span and id tell which clause fired where; a person reads them in the dashboard.
 * Make one view per answer.
 */
function violationView(caller: ApiCaller): (violation: CodeRuleViolation, root: string | undefined) => CodeRuleViolation {
  if (caller.kind === "person") return violation => violation;
  const sensitive = agentPathJudge(caller);
  return (violation, root) => violation.path === undefined || !sensitive(root, violation.path) ? violation : withheldViolation(violation);
}

/**
 * `violations` as `view` shows them (one of {@link violationView}'s), each withheld finding once per rule and file: as
 * the steer names them, so how many a rule has in a secret-like file tells nothing of what the file holds. A withheld
 * view is one `view` made anew ({@link withheldViolation}), under the one id of its rule and file.
 */
function viewedOnce<T>(items: readonly T[], view: (item: T) => { viewed: T; withheldId: string | undefined }): T[] {
  const seen = new Set<string>();
  return items.flatMap(item => {
    const { viewed, withheldId } = view(item);
    if (withheldId === undefined) return [viewed];
    if (seen.has(withheldId)) return [];
    seen.add(withheldId);
    return [viewed];
  });
}

/** `violation` in `view` for {@link viewedOnce}: the id it is withheld under, where `view` withholds it. */
function viewedViolation(view: (violation: CodeRuleViolation) => CodeRuleViolation, violation: CodeRuleViolation): { viewed: CodeRuleViolation; withheldId: string | undefined } {
  const viewed = view(violation);
  return { viewed, withheldId: viewed === violation ? undefined : viewed.id };
}

/**
 * Rule `id`'s declined violations as `rules_activity` reports them; zeros for a rule with none. None is also Log only:
 * a declined violation was recorded on Steer.
 */
function declinedOf(declined: ReadonlyMap<string, number>, id: string) {
  return { declinedViolations: declined.get(id) ?? 0, declinedLoggedViolations: 0 };
}

/**
 * Rule `id`'s delivered violations as `rules_activity` reports them, and the declined ones among them; zeros for a rule
 * with none, as for a conversation rule, which writes no audit for a receipt to deliver.
 */
function deliveredOf(delivered: ReadonlyMap<string, DeliveredViolations>, id: string) {
  const counts = delivered.get(id);
  return { deliveredViolations: counts?.delivered ?? 0, declinedDeliveredViolations: counts?.alsoDeclined ?? 0 };
}

/** A steer as `violations_list` names it: the audit that steered and the rule it steered on. */
const steerKey = (auditId: string, ruleId: string) => `${auditId}\u0000${ruleId}`;

/** The reasons of decline notes, oldest first, by the steer each declined. */
function declineReasonsBySteer(notes: ReadonlyArray<DeclineNote & { auditId: string }>): Map<string, string[]> {
  const reasons = new Map<string, string[]>();
  for (const note of notes) {
    const key = steerKey(note.auditId, note.ruleId);
    reasons.set(key, [...reasons.get(key) ?? [], note.reason]);
  }
  return reasons;
}

const auditFailureSchema: z.ZodType<AuditFailure> = z.object({
  ruleId: z.string().exactOptional(),
  clauseId: z.string(),
  code: z.enum(AUDIT_FAILURE_CODES),
  message: z.string(),
  path: z.string().optional(),
  stage: z.enum(["read", "parse", "evaluate", "scan", "scope", "persistence"]).optional(),
  blind: z.enum(AUDIT_BLIND_REASONS).optional(),
}).strict();

const attributionField = z.enum(AUDIT_ATTRIBUTIONS).nullable()
  .describe("Whose change the audit read: writer (one agent's, in claimants), tie (several agents claimed it; each was steered, all in claimants), unattributed (no agent claimed it; it steered no one and stays out of the rules' figures). Null for an audit recorded before Rerail attributed changes.");
const logReasonField = z.enum(LOG_REASONS).nullable()
  .describe("Why an audit in Log mode told no one: rule (its rules were on Log), approval (its rules await approval, so they only log), unattributed (no agent to steer), rewind (the change was rolled back). Null for a steer, or an audit recorded before Rerail kept the reason.");
const claimantsField = z.array(agentRefSchema).describe("The agents the audit's change is attributed to: one writer, or each agent of a tie; empty for an unattributed audit or one recorded before.");

// `ruleProvenance` is the audit's provenance wherever the database keeps it; the id of its stored copy stays inside.
export const auditRecordSchema = createSelectSchema(audits).omit({ ruleProvenanceId: true }).extend({
  sessionId: z.string().nullable().describe("The session the audit belongs to; null for an audit no session owns: an unattributed change, a tie (its sessions are in claimants), or a change in another worktree recorded before Rerail attributed changes."),
  repositoryId: z.string().nullable().describe("Of an audit no session owns, the repository's key; null for a session's."),
  recordedBy: z.string().nullable().describe("Of an audit no session owns, the session whose evaluator ran it; null for a session's."),
  attribution: attributionField,
  logReason: logReasonField,
  claimants: claimantsField,
  paths: z.array(z.string()),
  violations: z.array(codeRuleViolationSchema),
  failures: z.array(auditFailureSchema),
  failureCount: z.number().int().nonnegative().describe("Every failure the audit had: those `failures` lists, and those it leaves out."),
  unlistedFailureCount: z.number().int().nonnegative().describe("Failures past the listed ones (at most 20 besides blind files, scan stops and one per rule that ran out of work)."),
  blindFiles: z.array(z.string()),
  blindFileCount: z.number().int().nonnegative(),
  catalogRevision: z.string().nullable(),
  ruleRevisions: z.array(z.object({ ruleId: z.string(), revision: z.number().int() }).strict()),
});
export const auditControlsResponseSchema = auditControlsSchema.extend({
  repositoryAuditRecord: auditRecordSchema.extend({}).nullable(),
});

export const auditQuerySchema = z.object({
  auditId: z.string().min(1).optional(),
  sessionId: z.string().min(1).optional(),
  status: z.enum(AUDIT_STATUSES).optional(),
  scope: z.enum(AUDIT_SCOPES).optional(),
  mode: z.enum(AUDIT_MODES).optional().describe("Audit mode (steer, log), not the mode of the rules it ran."),
  origin: z.enum(AUDIT_ORIGINS).optional().describe("ongoing: a session's own edits; scan: one someone asked for, which the dashboard leaves out."),
  limit: countParameter.min(1).max(200).optional().describe("Maximum records to return; defaults to 50 and is capped at 200."),
  offset: countParameter.optional().describe("Number of matching records to skip; defaults to 0."),
}).strict();
const repositoryAuditQuerySchema = z.object({
  workspaceRoot: z.string().min(1).optional(),
  status: repositoryAuditSchema.shape.status.optional(),
  limit: countParameter.min(1).max(200).optional(),
  offset: countParameter.optional(),
}).strict();
const repositoryAuditSummarySchema = z.object({
  workspaceRoot: z.string(),
  repositoryAudit: repositoryAuditSchema.nullable(),
  audit: z.object({
    auditId: z.string(),
    scope: z.enum(AUDIT_SCOPES),
    status: z.enum(AUDIT_STATUSES),
    startedAt: z.number(),
    finishedAt: z.number().nullable(),
    revision: z.number().int().nonnegative(),
    catalogRevision: z.string().nullable(),
    ruleRevisionCount: z.number().int().nonnegative(),
    violationCount: z.number().int().nonnegative(),
    failureCount: z.number().int().nonnegative().describe("Every failure the audit had, listed or not."),
    unlistedFailureCount: z.number().int().nonnegative(),
  }).strict().nullable(),
}).strict();
const repositoryAuditEntryQuerySchema = z.object({
  kind: z.enum(["violation", "failure"]).optional(),
  mode: z.enum(RULE_MODES).optional().describe("Mode of the rule that produced a violation; failures never match."),
  code: z.string().optional(),
  path: z.string().optional(),
  q: z.string().optional(),
  limit: countParameter.min(1).max(200).optional(),
  offset: countParameter.optional(),
}).strict();
const repositoryAuditEntrySchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("violation"), violation: codeRuleViolationSchema }).strict(),
  z.object({ kind: z.literal("failure"), failure: auditFailureSchema }).strict(),
]);

/** `fields` without the ones that are undefined: a query takes an absent filter as no filter, never as `undefined`. */
function definedOnly<T extends object>(fields: { [K in keyof T]-?: T[K] | undefined }): T {
  return Object.fromEntries(Object.entries(fields).filter(([, value]) => value !== undefined)) as T;
}

function auditQuery(input: z.infer<typeof auditQuerySchema>): AuditQuery {
  const { auditId, sessionId, status, scope, mode, origin, limit, offset } = input;
  return definedOnly<AuditQuery>({ auditId, sessionId, status, scope, mode, origin, limit, offset });
}
function repositoryAuditQuery(input: z.infer<typeof repositoryAuditQuerySchema>): RepositoryAuditQuery {
  return {
    ...(input.workspaceRoot === undefined ? {} : { workspaceRoot: input.workspaceRoot }),
    ...(input.status === undefined ? {} : { status: input.status }),
    ...(input.limit === undefined ? {} : { limit: input.limit }),
    ...(input.offset === undefined ? {} : { offset: input.offset }),
  };
}
function repositoryAuditEntryQuery(
  input: z.infer<typeof repositoryAuditEntryQuerySchema> & { auditId: string },
): RepositoryAuditEntryQuery {
  return {
    auditId: input.auditId,
    ...(input.kind === undefined ? {} : { kind: input.kind }),
    ...(input.mode === undefined ? {} : { mode: input.mode }),
    ...(input.code === undefined ? {} : { code: input.code }),
    ...(input.path === undefined ? {} : { path: input.path }),
    ...(input.q === undefined ? {} : { q: input.q }),
    ...(input.limit === undefined ? {} : { limit: input.limit }),
    ...(input.offset === undefined ? {} : { offset: input.offset }),
  };
}
function auditControlsResponse(stores: RerailApiStores, sessionId: string, caller: ApiCaller): z.infer<typeof auditControlsResponseSchema> {
  const controls = stores.auditControls().getSettings(sessionId);
  const auditId = controls.repositoryAudit?.auditId;
  const record = auditId === null || auditId === undefined ? undefined : stores.audits.get(auditId);
  if (record === undefined) return { ...controls, repositoryAuditRecord: null };
  const view = violationView(caller);
  const violations = viewedOnce(record.violations, violation => viewedViolation(found => view(found, record.workspaceRoot), violation));
  return { ...controls, repositoryAuditRecord: { ...record, violations } };
}

/**
 * A page of a repository audit's entries as a coding agent may query them, one store page: its violations in a
 * secret-like file ({@link agentPathJudge}, over the audit's distinct paths) are read by the store as the agent reads
 * them, rule and file only and once per rule and file, before `code` and `q` match them and the page is ordered and
 * counted (`RepositoryAuditEntryQuery.withheld`), so neither a filter nor the count nor the order tells what a
 * withheld message or code holds; only the page's own entries are parsed.
 */
function agentAuditEntries(
  stores: RerailApiStores,
  input: z.infer<typeof repositoryAuditEntryQuerySchema> & { auditId: string },
  caller: ApiCaller,
): { entries: z.infer<typeof repositoryAuditEntrySchema>[]; total: number } | undefined {
  const sensitive = agentPathJudge(caller);
  const root = stores.audits.workspaceRoots([input.auditId]).get(input.auditId);
  const paths = stores.audits.repositoryAuditViolationPaths(input.auditId).filter(path => sensitive(root, path));
  const withheld = new Set(paths);
  const page = stores.audits.listRepositoryAuditEntries({ ...repositoryAuditEntryQuery(input), withheld: { paths, message: SECRET_FILE_FINDING_MESSAGE } });
  if (page === undefined) return undefined;
  return {
    entries: page.entries.map(entry => {
      if (entry.kind === "failure") return { kind: "failure" as const, failure: auditFailureSchema.parse(entry.payload) };
      const violation = codeRuleViolationSchema.parse(entry.payload);
      return { kind: "violation" as const, violation: violation.path !== undefined && withheld.has(violation.path) ? withheldViolation(violation) : violation };
    }),
    total: page.total,
  };
}


const sessionNotFound = (sessionId: string): ApiError => new ApiError(404, "session-not-found", `session ${sessionId} does not exist`);

/**
 * The session `sessionId` names, when `caller` may read it: a person any recorded session, a coding agent only one
 * recorded in its own repository ({@link historyScope}). Another repository's session reads as one that does not
 * exist, so session ids are no oracle across repositories.
 */
function readableSession(stores: RerailApiStores, caller: ApiCaller, sessionId: string): StoredSessionSummary | undefined {
  const ids = historyScope(stores, caller, undefined);
  const session = stores.reader.session(sessionId);
  if (ids === undefined) return session;
  return session?.repositoryId != null && ids.includes(session.repositoryId) ? session : undefined;
}

function requireSession(stores: RerailApiStores, caller: ApiCaller, sessionId: string): void {
  if (readableSession(stores, caller, sessionId) === undefined) throw sessionNotFound(sessionId);
}

/** A coding agent's call on a session it may not read answers as {@link requireSession}; a person's goes through as ever. */
function guardSession(stores: RerailApiStores, caller: ApiCaller, sessionId: string): void {
  if (caller.kind === "agent") requireSession(stores, caller, sessionId);
}

/**
 * Refuses a coding agent's claim on a file outside the repository it works in: a claim counts the claimed session's
 * agent among the writers of the file's changes, which an agent must not be for another repository's. Each path is
 * taken through its links to where it is; a file not written yet is looked up from its deepest folder that exists.
 */
function guardClaimedPaths(stores: RerailApiStores, caller: ApiCaller, paths: readonly string[]): void {
  if (caller.kind === "person") return;
  const own = callerRepositoryKey(stores, caller);
  const checkoutOf = stores.checkouts();
  for (const path of paths) {
    let folder = dirname(physicalPath(path));
    while (!existsSync(folder) && dirname(folder) !== folder) folder = dirname(folder);
    if (own === undefined || checkoutOf(folder)?.repositoryKey !== own) {
      throw new ApiError(403, "agent-not-permitted", `a coding agent claims only files of the repository it works in${own === undefined ? "" : `, ${own}`}; ${path} is not in it`);
    }
  }
}

function sessionResponse(stores: RerailApiStores, caller: ApiCaller, sessionId: string): z.infer<typeof sessionResponseSchema> | null {
  const session = readableSession(stores, caller, sessionId);
  return session === undefined ? null
    : { session, hud: withTurnedOff(stores, session, stores.reader.hud(sessionId)), audit: stores.audits.latestSummary(sessionId) ?? null };
}

/**
 * `hud` with the rules Rerail turned off for their budget (decision 0796) in `session`'s repository, as its checkout
 * holds them: counted apart, and out of the rules on, since on means running.
 */
function withTurnedOff(stores: RerailApiStores, session: StoredSessionSummary, hud: SessionHud): SessionHud {
  const repositoryId = session.repositoryId;
  // Nothing turned off, the common case: the session's checkout is not looked up.
  if (repositoryId === null || budgetStops().length === 0) return hud;
  const checkout = stores.checkouts()(session.cwd);
  const turnedOff = turnedOffRuleCount(stores, repositoryId, checkout?.repositoryKey === repositoryId ? checkout : undefined);
  if (turnedOff === 0) return hud;
  const activeRuleCount = hud.activeRuleCount === null ? null : Math.max(0, hud.activeRuleCount - turnedOff);
  return { ...hud, activeRuleCount, turnedOffRuleCount: turnedOff };
}

/**
 * How many of the session's events its coding agent's hooks could not hand to Rerail after its newest recorded event,
 * from the hook failure log in the Rerail home (`sessionHookFailures`): every one the log holds for a session with no
 * event recorded, whose id is its own. A session whose every hook fails, as when the daemon's Git refused every ask, so
 * shows that on its status line rather than the last footer it drew.
 */
function hookFailuresSinceRecorded(stores: RerailApiStores, sessionId: string): number {
  const newest = stores.reader.events(sessionId, { before: Number.MAX_SAFE_INTEGER, limit: 1 }).at(0)?.observedAt;
  return sessionHookFailures(defaultRerailHome(), sessionId, newest === undefined ? 0 : newest + 1);
}

const sessionId = z.object({ sessionId: z.string().min(1) });

/**
 * `operation` with the start state of the folder its `repository` names read also under `spelling`, the folder as a
 * Windows host spelt it ({@link RerailApiStores.repositoryState}); unchanged without one, or for any other folder.
 */
function readingSpelling(operation: Operation): Operation {
  return { ...operation, handler: (stores, input, caller) => operation.handler(spelledStores(stores, input), input, caller) };
}

/** `stores` whose start-state read of `repository` passes `spelling` on; `stores` itself where it is no absolute path. */
function spelledStores(stores: RerailApiStores, { repository, spelling }: { repository?: unknown; spelling?: unknown }): RerailApiStores {
  if (typeof spelling !== "string" || !isAbsolute(spelling)) return stores;
  const repositoryState = (workspace: string) => stores.repositoryState(workspace, workspace === repository ? spelling : undefined);
  return new Proxy(stores, { get: (target, key) => key === "repositoryState" ? repositoryState : boundTo(target, Reflect.get(target, key)) });
}

/** `value` called on `target`, as a property read of `target` gives it: stores keep private fields a proxy cannot reach. */
function boundTo(target: object, value: unknown): unknown {
  return typeof value === "function" ? (value as (...parameters: unknown[]) => unknown).bind(target) : value;
}

const repositoryFilter = {
  repository: z.string().min(1).optional().describe("Only this repository's history (its key or an alias); machine-wide without it. A coding agent reads only its own repository's."),
};
const checkoutHistoryFilter = {
  ...repositoryFilter,
  checkout: z.string().min(1).optional().describe("Only this checkout's history (its path); repository-wide without it. A coding agent reads only checkouts of its own repository."),
};

const sinceParameter = countParameter.describe("Epoch milliseconds; only activity at or after this instant is counted. 0 means since install.");
const PAGE_LIMIT = 50;
const pageLimitParameter = countParameter.min(1).max(200).optional()
  .describe(`Maximum rows to return; defaults to ${PAGE_LIMIT} and is capped at 200.`);
const cursorParameter = z.string().min(1).optional().describe("The `nextCursor` of the previous page; omit it for the first page.");
const nextCursorSchema = z.string().nullable().describe("Pass as `cursor` for the next page; null on the last page.");

/**
 * What the catalog knows about one rule's effect over a time range. Conversation rules never write an
 * audit, so they carry no evidence either way: `measured: false` says so rather than
 * reporting a zero that reads as "never triggered". A code rule kept
 * inactive (`inactive`) is not measured either: it is never evaluated. A conversation rule is inactive while the daemon
 * runs without conversation rules.
 */
const ruleActivitySchema = z.object({
  measured: z.boolean(),
  violations: z.number().int().nonnegative().describe("Violations of the rule in range: the rule broken at one place (path, clause, code and span) in one checkout, once however many audits or sessions found it, as `violations_list` lists them, so it is the length of the rule's list less its unattributed rows. Unattributed audits' are left out (unattributedViolations)."),
  sessions: z.number().int().nonnegative(),
  lastSeenAt: z.number().int().nullable(),
  audits: z.number().int().nonnegative().describe("Distinct audits in range that compiled this rule, so a zero violation count over a positive number of audits is evidence rather than silence. Unattributed audits are left out."),
  loggedViolations: z.number().int().nonnegative().describe("Of violations, those every audit in range recorded in Log mode at the time (whatever the rule's mode is now): the coding agent was never told."),
  declinedViolations: z.number().int().nonnegative().describe("Of violations, those of a steer the coding agent declined with `rerail feedback`. A steer with no note is not known to be followed: an agent can decline without recording why. A declined violation was recorded on Steer, so it is never in loggedViolations: Log only is loggedViolations, Declined these, and the rest were on Steer."),
  declinedLoggedViolations: z.number().int().nonnegative().describe("Of declinedViolations, those also in loggedViolations: none, as a declined violation was recorded on Steer."),
  deliveredViolations: z.number().int().nonnegative().describe("Of violations, those a steer reached the coding agent for (a receipt in its session's ledger names the rule and came at or after their audit finished); such a violation was recorded on Steer, so it is never in loggedViolations. Steered is these less declinedDeliveredViolations; the rest of those not in loggedViolations or declinedViolations were not sent."),
  declinedDeliveredViolations: z.number().int().nonnegative().describe("Of deliveredViolations, those also in declinedViolations. A note and a receipt each find their audit by time, apart, so a declined violation is not always a delivered one."),
  unattributedViolations: z.number().int().nonnegative().describe("Violations in range from unattributed audits: changes no agent claimed, which steered no one. Each once, as violations counts them, and none an agent's audit in range found too, so it is the length of the rule's list with attribution unattributed. Not part of violations or any figure above."),
  rerails: z.number().int().nonnegative().describe("Steers of the rule delivered in range: events, not violations, so one violation steered at three edits is three."),
  ...inactiveField,
  removed: z.literal(true).optional().describe("Set on a rule no longer among the rules reported (taken out of the repository, or no longer installed or in the library) that has violations in range: listed for its history, with nothing to turn off."),
}).strict();

type RuleActivity = z.infer<typeof ruleActivitySchema>;

/** What `rules_activity` reads for a range: each rule's audit totals, steer deliveries and declined violations. */
interface RuleActivityCounts {
  activity: ReturnType<RerailApiStores["audits"]["ruleActivity"]>;
  rerails: ReadonlyMap<string, number>;
  delivered: ReadonlyMap<string, DeliveredViolations>;
  declined: ReadonlyMap<string, number>;
}

/**
 * A catalog rule's activity. Every rule is reported, so a caller never has to infer absence from a missing key; a
 * conversation rule writes no audit (so nothing of it is steered or declined) and an inactive rule is never
 * evaluated, so neither is measured.
 */
function catalogRuleActivity(
  { id, kind, rule, notRun }: ReturnType<typeof activityRules>[number],
  counts: RuleActivityCounts,
): RuleActivity {
  const { inactive } = inactiveOf(kind, rule, notRun);
  const totals = kind === "conversation" ? undefined : counts.activity.get(id);
  return {
    measured: kind !== "conversation" && inactive === undefined,
    violations: totals?.violations ?? 0,
    sessions: totals?.sessions ?? 0,
    lastSeenAt: totals?.lastSeenAt ?? null,
    audits: totals?.audits ?? 0,
    loggedViolations: totals?.loggedViolations ?? 0,
    unattributedViolations: totals?.unattributedViolations ?? 0,
    ...declinedOf(counts.declined, id),
    ...deliveredOf(counts.delivered, id),
    rerails: kind === "conversation" ? 0 : counts.rerails.get(id) ?? 0,
    ...(inactive === undefined ? {} : { inactive }),
  };
}

/** A rule taken out since keeps its violations: History still lists it, marked removed, while it has some in range. */
function addRemovedRuleActivity(rules: Record<string, RuleActivity>, counts: RuleActivityCounts): void {
  for (const [id, totals] of counts.activity) {
    if (rules[id] !== undefined || (totals.violations === 0 && totals.unattributedViolations === 0)) continue;
    rules[id] = { measured: true, ...totals, ...declinedOf(counts.declined, id), ...deliveredOf(counts.delivered, id), rerails: counts.rerails.get(id) ?? 0, removed: true };
  }
}

/** `violations_list`'s query, with the filters its input leaves out left out. */
function violationHistoryQuery({ since, limit, cursor, ruleId, sessionId, checkout, attribution }: { [K in keyof ViolationHistoryQuery]: ViolationHistoryQuery[K] | undefined } & { since: number }): ViolationHistoryQuery {
  return {
    since,
    ...(limit === undefined ? {} : { limit }),
    ...(cursor === undefined ? {} : { cursor }),
    ...(ruleId === undefined ? {} : { ruleId }),
    ...(sessionId === undefined ? {} : { sessionId }),
    ...(checkout === undefined ? {} : { checkout }),
    ...(attribution === undefined ? {} : { attribution }),
  };
}

/**
 * The sessions a history read in `scope` may name, by id: each session recorded once. In one repository's history a
 * tie names that repository's sessions alone, as its figures count them: another repository's session that claimed it
 * too is that repository's to show, and its receipts and notes mark nothing here. Unscoped, every session is in scope.
 */
function scopedSessions(stores: RerailApiStores, scope: readonly string[] | undefined) {
  const recorded = new Map<string, StoredSessionSummary | undefined>();
  const sessionOf = (id: string) => {
    if (!recorded.has(id)) recorded.set(id, stores.reader.session(id));
    return recorded.get(id);
  };
  const inScope = (id: string) => {
    const repositoryId = sessionOf(id)?.repositoryId;
    return scope === undefined || (repositoryId != null && scope.includes(repositoryId));
  };
  return { hostOf: (id: string) => sessionOf(id)?.host ?? null, inScope };
}

/** The claimants of each of `auditIds` in scope (`inScope`), and how many sessions out of it claimed it too. */
function scopedClaimants(stores: RerailApiStores, auditIds: readonly string[], inScope: (sessionId: string) => boolean) {
  const claimed = stores.audits.claimants([...auditIds]);
  const claimants = new Map([...claimed].map(([auditId, agents]) => [auditId, agents.filter(agent => inScope(agent.sessionId))]));
  const elsewhere = (auditId: string) => new Set((claimed.get(auditId) ?? []).filter(agent => !inScope(agent.sessionId)).map(agent => agent.sessionId)).size;
  return { claimants, elsewhere };
}

/**
 * The sessions whose steers and notes mark a page of `violations_list`: a session's list marks what reached its own
 * agent (`sessionId`), as its row counts it; any other list, what reached an agent of each violation's session, or of
 * a session that claimed its tie (`claimants`), as the rule's figures count it.
 */
function steeredSessions(violations: ReadonlyArray<{ sessionId: string | null; auditId: string }>, claimants: ReadonlyMap<string, readonly AgentRef[]>, sessionId: string | undefined): string[] {
  if (sessionId !== undefined) return [sessionId];
  return [...new Set(violations.flatMap(v => (v.sessionId !== null ? [v.sessionId] : (claimants.get(v.auditId) ?? []).map(c => c.sessionId))))];
}

/** Which steers of `sessionIds` reached their agent, and the reasons their notes declined each with, by `steerKey`. */
function steerMarks(stores: RerailApiStores, sessionIds: readonly string[]) {
  const reasons = declineReasonsBySteer(stores.reader.placedDeclineNotes(sessionIds));
  const delivered = new Set(stores.reader.deliveredSteers(sessionIds).map(steer => steerKey(steer.auditId, steer.ruleId)));
  return { reasons, delivered };
}

/**
 * Each finding of a violation recorded on Steer (`findings`, oldest first), as `violations_list` lists its steers:
 * whether a steer of it reached the agent (`steers.delivered`), and the reasons the agent declined it with.
 */
function steersOf(findings: readonly ViolationFinding[], ruleId: string, steers: ReturnType<typeof steerMarks>) {
  return findings.filter(finding => !finding.logged).map(({ auditId, at }) => ({
    auditId, at, delivered: steers.delivered.has(steerKey(auditId, ruleId)), declinedReasons: steers.reasons.get(steerKey(auditId, ruleId)) ?? [],
  }));
}

/**
 * Whether a violation's path is secret-like in the steer `violations_list` shows of it, given the folder its audit
 * ran in: for a person, as the agent's steer judged it there, by the path's name or where it leads
 * (`checkoutPathBoundary`); for a coding agent, as its own view of the violation is judged ({@link agentPathJudge}).
 * Make one judge per answer.
 */
function steerPathJudge(caller: ApiCaller): (root: string | undefined, path: string) => boolean {
  return caller.kind === "person" ? recordedPathJudge(undefined) : agentPathJudge(caller);
}

/**
 * The steer the coding agent reads for `violation` alone, as an edit's check sends it (`buildSteer`), withholding a
 * file `sensitive` judges secret-like, in the shell of `host`, its session's coding agent, on this computer. A
 * violation seen on Log only is rendered as Steer would send it: Log only tells the agent nothing.
 */
function steerOf(violation: CodeRuleViolation, host: string | null, sensitive: (path: string) => boolean): string {
  const agent = RERAIL_HOSTS.find(known => known === host);
  const steered = violation.mode === "log" ? { ...violation, mode: "steer" as const } : violation;
  return buildSteer([steered], { kind: "edit" }, () => undefined, sensitive, steerShell(agent)).content;
}

/** A `violations_list` record of one violation (`ViolationHistoryEntry`), with what its steers and claimants say. */
function violationRecord(context: {
  view: ReturnType<typeof violationView>;
  steerSensitive: ReturnType<typeof steerPathJudge>;
  roots: ReadonlyMap<string, string>;
  steers: ReturnType<typeof steerMarks>;
  claimantsOf: (auditId: string) => Array<AgentRef & { host: string | null }>;
  elsewhere: (auditId: string) => number;
}) {
  return ({ violation: found, sessionId, auditId, at, host, logged, findings, attribution, logReason }: ViolationHistoryEntry) => {
    const root = context.roots.get(auditId);
    const viewed = context.view(found, root);
    const { id, ruleId, clauseId, code, mode, message, path, span, fix } = viewed;
    const steers = steersOf(findings, ruleId, context.steers);
    return {
      id, ruleId, clauseId, code, mode, message, steer: steerOf(viewed, host, file => context.steerSensitive(root, file)), path: path ?? null, span: span ?? null, fix: fix ?? null, sessionId, auditId,
      checkout: root ?? null, at, firstAt: findings[0]?.at ?? at, findings: findings.length, host, logged,
      delivered: steers.some(steer => steer.delivered), declinedReasons: steers.flatMap(steer => steer.declinedReasons), steers,
      attribution, logReason, claimants: context.claimantsOf(auditId), claimantsElsewhere: context.elsewhere(auditId),
    };
  };
}

const violationRecordSchema = z.object({
  id: z.string(),
  ruleId: z.string(),
  clauseId: z.string(),
  code: z.string(),
  mode: z.enum(RULE_MODES),
  message: z.string(),
  steer: z.string().describe("What the coding agent is told of this violation, built by the code that builds the steers it reads: an edit's steer of this violation alone (\"Rerail found 1 problem in your last edit:\", the violation's line, any suggested fix, then what the agent may do), its command written for `host`'s shell on this computer. A steer the agent got may name other violations of the same edit too. In a file that holds secrets by its name, or by where it leads from the checkout its audit checked, the message, fix and line are withheld, as the agent's steer withholds them. A violation seen on Log only was not sent to the agent: this is what Steer would have sent. Since 0.3.1."),
  path: z.string().nullable(),
  span: codeRuleSourceSpanSchema.nullable(),
  fix: codeRuleViolationFixSchema.nullable(),
  sessionId: z.string().nullable().describe("The session whose work the violation is in; null for one of an audit no session owns: an unattributed change, a tie (its sessions are in claimants), or a change in another worktree recorded before Rerail attributed changes."),
  auditId: z.string(),
  checkout: z.string().nullable().describe("The folder the audit that reported the violation checked, a checkout or worktree of its repository, which `path` is relative to; null when its audit is not recorded."),
  at: z.number().int().describe("Start time of the audit of the finding shown: the newest finding an agent's audit made, else the newest."),
  firstAt: z.number().int().describe("Start time of the audit of the violation's oldest finding in range."),
  findings: z.number().int().positive().describe("How many audits in range found the violation (its findings): checking it again adds a finding, never another violation."),
  host: z.string().nullable().describe("The coding agent of the violation's session; null when the session is not recorded, or there is none."),
  logged: z.boolean().describe("Rerail recorded every finding of the violation without telling the coding agent: each audit ran in Log mode, or the rule was in Log mode then. `mode` is the rule's mode alone."),
  delivered: z.boolean().describe("A steer of the violation reached the coding agent: of one of its `steers`. A steer of a finding reached it when a steer of its rule reached the agent after its audit finished: the session's ledger holds a receipt naming the rule, recorded at or after the audit's finish. A receipt keeps no audit, so it counts for every audit of the rule that had finished, one whose steer a newer edit of its file dropped included. For a tie, a receipt of any session that claimed it counts, or only the listed session's when the list is of one session. False for a logged violation; for one with no such receipt: Rerail dropped its steer (a newer edit of its file, or the session's end) or has yet to send it; and for an unattributed one or one of a change in another worktree recorded before attribution, which had no coding agent to steer."),
  declinedReasons: z.array(z.string()).describe("The reasons the coding agent recorded with `rerail feedback` for declining any steer of the violation (its `steers`), oldest first; empty when no note declined one, and always for a logged violation."),
  steers: z.array(z.object({
    auditId: z.string(),
    at: z.number().int().describe("Start time of the finding's audit."),
    delivered: z.boolean().describe("A steer of this finding reached the coding agent, as `delivered` says."),
    declinedReasons: z.array(z.string()).describe("The reasons the agent declined this finding's steer with, oldest first."),
  }).strict()).describe("Each finding of the violation recorded on Steer, oldest first: one steer of it, whether it reached the agent, and what the agent declined it with."),
  attribution: attributionField,
  logReason: logReasonField,
  claimants: z.array(agentRefSchema.extend({
    host: z.string().nullable().describe("The claimant session's coding agent; null when the session is not recorded."),
  }).strict()).describe("The agents the audit's change is attributed to, each with its session's coding agent: one writer, or each agent of a tie; empty for an unattributed audit or one recorded before. With `repository`, that repository's sessions' agents alone."),
  claimantsElsewhere: z.number().int().nonnegative().describe("With `repository`, how many sessions of other repositories claimed the audit's change too, which `claimants` leaves out; 0 without it."),
}).strict();

const repositoryPathSchema = z.string().refine(value => value === "" || isAbsolute(value), "Repository must be an absolute path or empty for the database default.");
export const presentationPreferenceSchema = createSelectSchema(presentationPreferences).extend({
  repository: repositoryPathSchema,
}).strict();
const presentationPreferenceKeySchema = presentationPreferenceSchema.pick({ repository: true, host: true });

const codingAgentSchema = z.object({
  id: z.enum(RERAIL_HOSTS),
  name: z.string(),
  found: z.boolean().describe("The coding agent's config folder exists on this computer."),
  connected: z.boolean().describe("Rerail's hooks and commands are in place for it."),
  problem: z.string().nullable().describe("Why the connection could not be checked, such as a config file that is not valid JSON."),
  rerailData: z.object({
    access: z.enum(["kept-out", "file-tools", "open"]).describe("kept-out: neither its commands nor its file tools can read Rerail's data; file-tools: its file tools cannot, its shell commands can; open: nothing keeps it out."),
    why: z.string().describe("One sentence for a person saying why."),
    fix: z.string().nullable().describe("One sentence for a person saying what they can do on this computer to keep the rest of its tools out too; null when Rerail knows of nothing."),
  }).strict().describe("Whether this coding agent's own tools can read Rerail's data (the Rerail home and the content cache), as far as its configuration on this computer shows. Rerail never changes it."),
}).strict();

export const operations: readonly Operation[] = [
  defineOperation({
    id: "presentation_preferences_list",
    method: "GET",
    path: "/api/presentation-preferences",
    summary: "List this database's presentation preferences, including database, repository, and harness defaults. A coding agent sees the database's defaults and the preferences of folders in the repository it works in.",
    output: z.object({ preferences: z.array(presentationPreferenceSchema) }),
    handler: (stores, _input, caller) => {
      const preferences = stores.preferences().list();
      if (caller.kind === "person") return { preferences };
      // A preference names a folder of the person's: an agent sees only those in its own repository, never another's
      // paths. A folder that is gone is no checkout of any.
      const own = callerRepositoryKey(stores, caller);
      const checkoutOf = stores.checkouts();
      return {
        preferences: preferences.filter(({ repository }) =>
          repository === "" || (own !== undefined && existsSync(repository) && checkoutOf(repository)?.repositoryKey === own)),
      };
    },
  }),
  defineOperation({
    id: "presentation_preferences_upsert",
    method: "PUT",
    path: "/api/presentation-preferences",
    summary: "Set compact or silent presentation for a repository and harness. Empty keys select database-local defaults; enforcement is unchanged. People only: the status line is the person's.",
    body: presentationPreferenceSchema,
    output: z.object({ preference: presentationPreferenceSchema }),
    handler: (stores, input, caller) => {
      if (caller.kind === "agent") throw new ApiError(403, "agent-not-permitted", "only a person can show or hide their status line, in the dashboard's Settings");
      return { preference: stores.preferences().upsert(input) };
    },
  }),
  defineOperation({
    id: "presentation_preferences_remove",
    method: "DELETE",
    path: "/api/presentation-preferences",
    summary: "Remove a presentation override so the next matching database-local default applies. People only.",
    query: presentationPreferenceKeySchema,
    output: z.object({ removed: z.number().int().nonnegative() }),
    handler: (stores, input, caller) => {
      if (caller.kind === "agent") throw new ApiError(403, "agent-not-permitted", "only a person can show or hide their status line, in the dashboard's Settings");
      return { removed: stores.preferences().remove(input.repository, input.host) };
    },
  }),
  readingSpelling(defineOperation({
    id: "presentation_get",
    method: "GET",
    path: "/api/presentation",
    summary: "Resolve repository+harness, repository, harness, database, then compact presentation; optionally read exact-session status without running an audit.",
    query: z.object({
      repository: z.string().min(1).refine(isAbsolute, "Repository must be an absolute path."),
      host: z.enum(PRESENTATION_HOSTS).exclude([""]),
      sessionId: z.string().min(1).optional().describe("Exact session for passive daemon health and compact status."),
      onDemand: booleanParameter.optional().describe("Read session status even when ambient presentation is silent."),
      spelling: z.string().optional().describe("On Windows, `repository` as the host spelt it, where that differs: read only for a start or stop Rerail 0.1.4 saved under it."),
    }).strict(),
    output: presentationResponseSchema,
    handler: (stores, input, caller) => {
      let session = input.sessionId === undefined ? null : sessionResponse(stores, caller, input.sessionId);
      let repository = input.repository;
      // A coding agent asks about presence where it works: its repository, or a checkout inside its own that what Rerail
      // recorded places, never one only its remote or a copied clone id places.
      if (caller.kind === "agent") {
        const own = callerRepositoryKey(stores, caller);
        const placed = placedCheckout(stores.checkouts(), repository);
        const checkout = placed?.checkout;
        const inside = caller.checkout !== undefined && placed?.recorded === true && within(caller.checkout, placed.checkout.checkoutPath) !== undefined;
        if (own === undefined || (!inside && checkout?.repositoryKey !== own)) {
          throw new ApiError(403, "agent-not-permitted", `a coding agent reads only in the repository it works in${own === undefined ? "" : `, ${own}`}`);
        }
      }
      if (session !== null) {
        try {
          // A host may report a directory below its launch root; presence and identity follow the session's canonical cwd.
          const cwd = checkoutRealpath(session.session.cwd);
          if (session.session.host !== input.host || !withinCheckout(cwd, checkoutRealpath(input.repository))) session = null;
          else repository = cwd;
        } catch { session = null; }
      }
      const presence = stores.preferences().effective(repository, input.host);
      const repositoryState = stores.repositoryState(repository);
      const checkout = stores.checkouts()(repository);
      const scope = checkout === undefined ? null : { repositoryKey: checkout.repositoryKey, checkoutPath: checkout.checkoutPath };
      // A checkout a coding agent's session recorded by its remote alone reads as not set up; its note says why.
      const unaccepted = checkout !== undefined && repositoryState === "not-set-up" && checkoutAcceptance(stores.database(), checkout) === "unaccepted" ? { accepted: false as const } : {};
      if (input.sessionId === undefined) return { presence, repositoryState, scope, ...unaccepted };
      const daemon = presentationDaemonSchema.parse(stores.health());
      if (presence === "silent" && !input.onDemand) return { presence, repositoryState, scope, ...unaccepted, context: { daemon, session: null } };
      const hookFailures = hookFailuresSinceRecorded(stores, input.sessionId);
      return { presence, repositoryState, scope, ...unaccepted, context: { daemon, session, ...(hookFailures === 0 ? {} : { hookFailures }) } };
    },
  })),
  defineOperation({
    id: "rules_activity",
    method: "GET",
    path: "/api/rules/activity",
    summary: "Report what each rule actually caught since a given time: violations (the rule broken at one place in one checkout, once however many audits found it), sessions, last sighting, how many audits evaluated it, and how many steering deliveries it drove. Violations of changes no agent claimed are counted apart, in `unattributedViolations`. A rule taken out of the repository is listed, with `removed: true`, while it has violations in range. Use it to find rules worth disabling or rules that never fire.",
    query: z.object({ since: sinceParameter, ...checkoutHistoryFilter }).strict(),
    output: z.object({
      since: z.number().int().nonnegative(),
      rules: z.record(z.string(), ruleActivitySchema),
      sessions: z.object({
        started: z.number().int().nonnegative().describe("Sessions that started at or after `since`."),
        active: z.number().int().nonnegative().describe("Sessions active at or after `since`: an event, else the end, else the start, at or after it. A session started before `since` and still running counts, as it does in `withViolations`."),
        withViolations: z.number().int().nonnegative().describe("Distinct sessions with a violation reported at or after `since`, in any mode."),
        steers: z.number().int().nonnegative().describe("Steers that reached a coding agent at or after `since`, as the sessions' status lines count them: events, not violations, so one violation steered at three edits is three."),
      }),
    }),
    handler: (stores, input, caller) => {
      const ids = historyScope(stores, caller, input.repository);
      const checkout = historyCheckout(stores, caller, input.checkout);
      const counts: RuleActivityCounts = {
        activity: stores.audits.ruleActivity(input.since, ids, checkout),
        rerails: stores.reader.steersByRule(input.since, ids, checkout),
        delivered: stores.reader.deliveredByRule(input.since, ids, checkout),
        declined: stores.reader.declinedByRule(input.since, ids, checkout),
      };
      const rules: Record<string, RuleActivity> = {};
      // A coding agent's rules are its own repository's, as its counts are: never the machine's whole library.
      for (const entry of activityRules(stores, callerRepositoryKey(stores, caller) ?? input.repository, checkout)) {
        rules[entry.id] = catalogRuleActivity(entry, counts);
      }
      addRemovedRuleActivity(rules, counts);
      return {
        since: input.since,
        rules,
        sessions: {
          started: stores.reader.sessionCount(input.since, ids, checkout),
          active: stores.reader.activeSessionCount(input.since, ids, checkout),
          withViolations: stores.audits.sessionsWithViolations(input.since, ids, checkout),
          steers: stores.reader.steerCount(input.since, ids, checkout),
        },
      };
    },
  }),
  defineOperation({
    id: "rule_packs_list",
    method: "GET",
    path: "/api/rule-packs",
    summary: "List every rule pack installed on this machine: what it covers, its version, its npm package and publisher (rerail, or a third party Rerail has not reviewed) and its rules, each with a title, a group, the mode it starts in and, where its pack or its document gives them, its dimensions (risk, layer, severity, hazard) and tags, the languages each pack is for, and every installed pack left out with the reason. With a checkout (an MCP call defaults to the calling agent's), that checkout's own rules in .rerail/rules are listed too, as the pack worktree (publisher worktree), with those its repository's main checkouts hold, each pack its .rerail/packs.json keeps in the repository is marked with its path (repositoryPath), and every rule document there left out with the reason; with a repository and no checkout, the rules recorded from its main checkouts' .rerail/rules, as the pack worktree. Add a pack to a repository with repository_attachments_set.",
    query: z.object({ ...targetShape }).strict(),
    output: rulePackListSchema,
    handler: (stores, input, caller) => {
      // A checkout or repository named is one Rerail has seen, and a coding agent's only one it may read
      // (`resolveTarget`); the calling agent's adds its own rules only when it is one. A repository alone lists the rules
      // its main checkouts' `.rerail/rules` hold, as `repository_rules_get` reads them, so the dashboard's repository view
      // files them under the pack worktree.
      const named = input.checkout !== undefined || input.repository !== undefined ? resolveTarget(stores, input, caller, false) : undefined;
      const checkout = named !== undefined ? named.checkout
        : caller.kind === "agent" && caller.checkout !== undefined ? stores.checkouts()(caller.checkout) : undefined;
      const catalog = checkoutRuleCatalog(stores, checkout, named?.repository.repositoryKey);
      return {
        // Where a pack installed from disk came from is named by its kind; the path stays on this computer's CLI.
        packs: [...catalog.packs.values()].map(pack => {
          const { match: _match, localSource, checkoutFolders: _folders, listedPath, rules, ...rest } = pack;
          return {
            ...rest,
            ...(localSource === undefined ? {} : { installedFrom: localSource.kind }),
            ...(listedPath === undefined ? {} : { repositoryPath: listedPath }),
            // A pack.json from before the field, or a folder without one, says none: its rules' languages stand in.
            languages: pack.languages.length > 0 ? [...pack.languages]
              : [...new Set(rules.flatMap(rule => { const document = catalog.documents.get(rule.id); return document === undefined ? [] : ruleLanguages(document); }))],
            rules: rules.map(({ tags, ...rule }) => ({
              ...rule, ...(tags === undefined ? {} : { tags: [...tags] }), ...inactiveOf(rule.kind, catalog.documents.get(rule.id)?.rule, catalog.notRun.get(rule.id)),
            })),
          };
        }),
        skipped: [...catalog.skipped],
      };
    },
  }),
  defineOperation({
    id: "coding_agents_list",
    method: "GET",
    path: "/api/coding-agents",
    summary: "List the coding agents Rerail works with: whether each is on this computer, whether Rerail is connected to it, and whether its tools can read Rerail's data. Changes nothing.",
    output: z.object({ agents: z.array(codingAgentSchema) }),
    handler: async (stores) => {
      const agents = stores.codingAgents();
      if (agents === undefined) {
        throw new ApiError(503, "coding-agents-unavailable", "this daemon was started without the coding agent check");
      }
      return { agents: await agents };
    },
  }),
  defineOperation({
    id: "audit_settings_get",
    method: "GET",
    path: "/api/sessions/{sessionId}/audit-settings",
    summary: "Fetch ongoing audit defaults and the first repository audit for one session's canonical workspace.",
    params: sessionId,
    output: auditControlsResponseSchema,
    handler: (stores, input, caller) => {
      requireSession(stores, caller, input.sessionId);
      return auditControlsResponse(stores, input.sessionId, caller);
    },
  }),
  defineOperation({
    id: "audit_settings_update",
    method: "PATCH",
    path: "/api/sessions/{sessionId}/audit-settings",
    summary: "Update ongoing audit defaults for one session's canonical workspace. People only (rerail settings): they outlast the session, so a coding agent could otherwise stop its checkout's later sessions, the person's included, from being steered.",
    params: sessionId,
    body: auditSettingsPatchSchema,
    output: auditControlsResponseSchema,
    handler: async (stores, input, caller) => {
      if (caller.kind === "agent") {
        throw new ApiError(403, "agent-not-permitted", "only a person changes a checkout's ongoing audit settings, with rerail settings --session <id>");
      }
      requireSession(stores, caller, input.sessionId);
      const { sessionId, ...patch } = input;
      const controls = stores.auditControls();
      // Merged over the settings as the database holds them once the write lock is free, and saved in that transaction.
      await writtenWhenFree(stores, database => controls.updateSettings(sessionId, patch, database));
      return auditControlsResponse(stores, sessionId, caller);
    },
  }),
  defineOperation({
    id: "audit_requests_create",
    method: "POST",
    path: "/api/sessions/{sessionId}/audit-requests",
    experiment: "REPOSITORY_SCAN",
    summary: internalTesting(experimentalSummary("REPOSITORY_SCAN", "Queue an explicit audit for one session. Touched-file audits require paths.")),
    params: sessionId,
    body: auditRequestInputSchema,
    output: auditRequestSchema,
    handler: async (stores, input, caller) => {
      requireSession(stores, caller, input.sessionId);
      const { sessionId, ...request } = input;
      const created = await stores.auditControls().requestAudit(sessionId, request);
      // A session the daemon suspended while it was quiet keeps its owner, so its scan queues; it opens again to run it
      // now, as an open session would. The answer does not wait for that: it reads the session's ledger back.
      if (created.status === "queued") stores.resumeSession?.(sessionId);
      return created;
    },
  }),
  defineOperation({
    id: "audit_requests_list",
    method: "GET",
    path: "/api/sessions/{sessionId}/audit-requests",
    experiment: "REPOSITORY_SCAN",
    summary: internalTesting(experimentalSummary("REPOSITORY_SCAN", "List explicit audit requests and the ids of the audits each one produced for one session.")),
    params: sessionId,
    output: z.object({ auditRequests: z.array(auditRequestSchema) }),
    handler: (stores, input, caller) => {
      requireSession(stores, caller, input.sessionId);
      return { auditRequests: stores.auditControls().listAuditRequests(input.sessionId) };
    },
  }),
  defineOperation({
    id: "repository_audits_list",
    method: "GET",
    path: "/api/repository-audits",
    experiment: "REPOSITORY_SCAN",
    summary: internalTesting(experimentalSummary("REPOSITORY_SCAN", "List one full repository audit baseline per historically scanned repository.")),
    query: repositoryAuditQuerySchema.extend(repositoryFilter),
    output: z.object({
      repositories: z.array(repositoryAuditSummarySchema),
      total: z.number().int().nonnegative(),
    }),
    handler: (stores, input, caller) => stores.audits.listRepositoryAudits(repositoryAuditQuery(input), historyScope(stores, caller, input.repository)),
  }),
  defineOperation({
    id: "repository_audit_entries_list",
    method: "GET",
    path: "/api/repository-audits/{auditId}/entries",
    experiment: "REPOSITORY_SCAN",
    summary: internalTesting(experimentalSummary("REPOSITORY_SCAN", "Query paginated violations and failures from one repository audit baseline.")),
    params: z.object({ auditId: z.string().min(1) }),
    query: repositoryAuditEntryQuerySchema,
    output: z.object({
      entries: z.array(repositoryAuditEntrySchema),
      total: z.number().int().nonnegative(),
    }),
    handler: (stores, input, caller) => {
      const ids = historyScope(stores, caller, undefined);
      // Another repository's audit reads as one that does not exist, as its sessions do.
      const readable = ids === undefined || stores.audits.list({ auditId: input.auditId, limit: 1 }, ids).total > 0;
      const missing = new ApiError(404, "repository-audit-not-found", `repository audit ${input.auditId} does not exist`);
      if (!readable) throw missing;
      if (caller.kind === "agent") {
        const viewed = agentAuditEntries(stores, input, caller);
        if (viewed === undefined) throw missing;
        return viewed;
      }
      const page = stores.audits.listRepositoryAuditEntries(repositoryAuditEntryQuery(input));
      if (page === undefined) throw missing;
      return {
        entries: page.entries.map(entry => entry.kind === "violation"
          ? { kind: "violation" as const, violation: codeRuleViolationSchema.parse(entry.payload) }
          : { kind: "failure" as const, failure: auditFailureSchema.parse(entry.payload) }),
        total: page.total,
      };
    },
  }),
  defineOperation({
    id: "audits_list",
    method: "GET",
    path: "/api/audits",
    summary: "List durable audit history, filtered independently by session, status, scope, or mode.",
    query: auditQuerySchema.extend(repositoryFilter),
    output: z.object({ audits: z.array(auditRecordSchema), total: z.number().int().nonnegative() }),
    handler: (stores, input, caller) => {
      const page = stores.audits.list(auditQuery(input), historyScope(stores, caller, input.repository));
      if (caller.kind === "person") return page;
      const view = violationView(caller);
      return {
        ...page,
        audits: page.audits.map(audit => ({
          ...audit,
          violations: viewedOnce(audit.violations, violation => viewedViolation(found => view(found, audit.workspaceRoot), violation)),
        })),
      };
    },
  }),
  defineOperation({
    id: "violations_list",
    method: "GET",
    path: "/api/violations",
    summary: "List individual violations newest first, optionally for one rule, one session, one checkout or one attribution, with the session and audit that reported each and whose change the audit read. Use it to read what a rule actually flagged rather than how often.",
    query: z.object({
      since: sinceParameter,
      limit: pageLimitParameter,
      cursor: cursorParameter,
      ruleId: z.string().min(1).optional().describe("Restrict to one rule id."),
      sessionId: z.string().min(1).optional().describe("Restrict to one session: its own audits, and the ties it is a claimant of."),
      attribution: z.enum(AUDIT_ATTRIBUTIONS).optional().describe("Restrict to audits of this attribution; unattributed lists what the rules' figures leave out."),
      outcome: z.enum(VIOLATION_OUTCOMES).optional().describe("Restrict to Log only, Steered but not declined, or Declined. Omit for every outcome."),
      ...checkoutHistoryFilter,
    }).strict(),
    output: z.object({ total: z.number().int().nonnegative(), violations: z.array(violationRecordSchema), nextCursor: nextCursorSchema }),
    handler: (stores, input, caller) => {
      const scope = historyScope(stores, caller, input.repository);
      const checkout = historyCheckout(stores, caller, input.checkout);
      const sessionId = input.sessionId?.trim() || undefined;
      const page = stores.audits.listViolationHistory({ ...violationHistoryQuery({ ...input, sessionId, checkout }), ...violationOutcomeQuery(input) }, scope);
      const findings = page.violations.flatMap(entry => entry.findings);
      const shown = [...new Set(page.violations.map(entry => entry.auditId))];
      const { hostOf, inScope } = scopedSessions(stores, scope);
      const { claimants, elsewhere } = scopedClaimants(stores, [...new Set(findings.map(finding => finding.auditId))], inScope);
      // A session of another repository marks nothing here either, when the read names it.
      const sessionIds = sessionId !== undefined && !inScope(sessionId) ? [] : steeredSessions(findings, claimants, sessionId);
      const record = violationRecord({
        view: violationView(caller),
        steerSensitive: steerPathJudge(caller),
        roots: stores.audits.workspaceRoots(shown),
        steers: steerMarks(stores, sessionIds),
        claimantsOf: auditId => (claimants.get(auditId) ?? []).map(claimant => ({ ...claimant, host: hostOf(claimant.sessionId) })),
        elsewhere,
      });
      return {
        total: page.total,
        violations: page.violations.map(record),
        nextCursor: page.nextCursor,
      };
    },
  }),
  defineOperation({
    id: "sessions_list",
    method: "GET",
    path: "/api/sessions",
    summary: "List recorded harness sessions most recently active first (by their newest event, else their end, else their start), a page at a time, with their event and violation counts, optionally only those active since a given time or in one checkout.",
    query: z.object({
      since: sinceParameter.optional().describe("Epoch milliseconds; only sessions active at or after this instant: their newest event, else their end, else their start. A session started earlier and still running is included."),
      limit: pageLimitParameter,
      cursor: cursorParameter,
      ...checkoutHistoryFilter,
    }).strict(),
    output: z.object({
      sessions: z.array(sessionSummarySchema.extend({
        violationCount: z.number().int().nonnegative().describe("Violations in the session's history, as `violations_list` with its `sessionId` counts them: a rule broken at one place in one file in one checkout is one, however many of the session's audits found it."),
        steers: z.number().int().nonnegative().describe("Steers that reached the session's coding agent, as its status line counts them: one for each rule a steer named. Steers are events, so one unfixed violation steered at three edits is three, and steers can outnumber violations."),
        steeredViolations: z.number().int().nonnegative().describe("Of violationCount, those an audit recorded on Steer (steered, or blocked)."),
        deliveredViolations: z.number().int().nonnegative().describe("Of steeredViolations, those a steer reached the coding agent for, as `violations_list` marks them `delivered`: the rest were dropped or are yet to be sent."),
        declinedViolations: z.number().int().nonnegative().describe("Of steeredViolations, those the coding agent declined a steer of, as `sessions_get` counts them in `declined`."),
        declinedDeliveredViolations: z.number().int().nonnegative().describe("Of declinedViolations, those also in deliveredViolations. A note and a receipt each find their audit by time, apart, so a declined violation is not always a delivered one."),
        sharedViolations: z.number().int().nonnegative().describe("Of violationCount, the shared ones: found in a change another session's edits were in too (attribution tie), they count in each such session, so sessions' counts can add up to more than the repository's, which counts them once."),
        lastEventAt: z.number().int().nullable().describe("Epoch milliseconds the session's newest event was observed; null when it has none."),
      })),
      total: z.number().int().nonnegative(),
      nextCursor: nextCursorSchema,
    }),
    handler: (stores, input, caller) => {
      const scope = historyScope(stores, caller, input.repository);
      const checkout = historyCheckout(stores, caller, input.checkout);
      return stores.reader.sessionPage({
        limit: input.limit ?? PAGE_LIMIT,
        ...(input.since === undefined ? {} : { since: input.since }),
        ...(input.cursor === undefined ? {} : { cursor: input.cursor }),
        ...(checkout === undefined ? {} : { checkout }),
      }, scope);
    },
  }),
  defineOperation({
    id: "sessions_get",
    method: "GET",
    path: "/api/sessions/{sessionId}",
    summary: "Fetch one session with rule coverage, steering handoffs, compact audit status, and what its transcript says it missed.",
    params: sessionId,
    query: z.object({ ...repositoryFilter }).strict(),
    output: sessionResponseSchema.extend({
      gaps: z.object({
        droppedEvents: z.number().int().nonnegative().describe("Events the coding agent never delivered, from its `events-dropped` records."),
        lostEvents: z.number().int().nonnegative().describe("Events Rerail recorded whose records a power cut or an operating system crash took, from the `events-lost` records the session's next open writes: its ledger keeps each event's id, kind and time, never its content."),
        uncheckedBoundaries: z.number().int().nonnegative().describe("Boundaries that answered before the session's shell-write check finished."),
        codeRulesPendingBoundaries: z.number().int().nonnegative().describe("Boundaries that answered before the session's code rules were running."),
        ignoredEdits: z.number().int().nonnegative().describe("Tool edits of files no rule checked because Git ignores them (`ignored-edit` events name each file and the ignore file, line and pattern)."),
        ignoreRuleChanges: z.number().int().nonnegative().describe("Changes to Git's ignore rules seen during the session that can make them ignore more: a pattern added, a negation (`!pattern`) removed, or, in a file with a negation, its patterns reordered or repeated. Each `ignore-rules-changed` event names the file and those patterns; comments, blank lines and duplicates in a file without a negation are not changes."),
        discoveryGaps: z.number().int().nonnegative().describe(`Places the session's shell-write check could not fully check, in the session's folder or the repository's other worktrees: a folder or file Rerail cannot read; a file over 1,000,000 bytes that a rule would read; a source or text file holding binary data, such as UTF-16 text; a walk that fails; another worktree whose first read found a file changed since the session opened that Git did not write and no rule checked, under the code \`UNCHECKED_FIRST_READ\`. Shell writes in such a place went unchecked. Each place is counted once in the session, by its path and its error's code, however many boundaries met it, across a reopened session and a daemon restart; its \`source-discovery-gap\` event holds the path, the reason and the first boundary, and is withheld from coding agents. The check records at most a bound of places in one session; this counts the places recorded, and \`discoveryGapsMore\` says whether it met more.`),
        discoveryGapsMore: z.boolean().describe("Whether the shell-write check met more places it could not fully check than the session's record takes: `discoveryGaps` counts those recorded, the first it met, and one more record says the rest went unrecorded."),
        discoveryGapPlaces: z.array(z.object({
          path: z.string().optional().describe("The place as the session folder names it (`.` for the folder itself, `../other/src` in another worktree); absent when a walk failed whole."),
          reason: z.string().describe("Why the check could not fully check it, as the walk was told."),
          boundary: z.string().describe("The boundary that first met it."),
          observedAt: z.number().int().describe("Epoch milliseconds it was first met."),
        })).max(DISCOVERY_GAP_PLACES).optional().describe(`The first ${DISCOVERY_GAP_PLACES} places \`discoveryGaps\` counts, in the order the session met them. A person's only: a coding agent gets none, as it gets no \`source-discovery-gap\` payload.`),
      }).describe("Over the whole transcript, however much of it a reader has loaded."),
      declined: z.object({
        violations: z.number().int().nonnegative().describe("Steered violations of a declined steer: its audit's violations of the rule, each counted once. With `repository`, a shared violation (attribution tie) counts only when that repository recorded it, as `sessions_list` counts it."),
        notes: z.array(z.object({
          ruleId: z.string(),
          reason: z.string().describe("The one line the coding agent gave the person for not following the steer."),
          recordedAt: z.number().int(),
          auditId: z.string().nullable().describe("The audit whose steer it declined: the latest in the session to steer the rule's violations and finish by the last steer of the rule that reached the agent at or before the note, or by the note's own time when no receipt names the rule; null when none did."),
        })).describe("Oldest first."),
      }).describe("Steers the coding agent declined, from the notes it recorded with `rerail feedback`. A steer with no note is not known to be followed: an agent can decline without recording why."),
    }),
    handler: (stores, input, caller) => {
      const response = sessionResponse(stores, caller, input.sessionId);
      if (response === null) throw sessionNotFound(input.sessionId);
      const places = caller.kind === "person" ? { discoveryGapPlaces: [...stores.reader.discoveryGaps(input.sessionId, DISCOVERY_GAP_PLACES)] } : {};
      const declined = stores.reader.declines(input.sessionId, historyScope(stores, caller, input.repository));
      return { ...response, gaps: { ...stores.reader.gaps(input.sessionId), ...places }, declined };
    },
  }),
  defineOperation({
    id: "session_events",
    method: "GET",
    path: "/api/sessions/{sessionId}/events",
    summary: `Page through one session's transcript events in sequence order, at most ${SESSION_EVENT_PAGE_LIMIT} per page: forward from \`after\`, or backward from \`before\` (the latest page is before a sequence past the end). A coding agent gets every tool output withheld, the input of a call that names a hidden or secret-like path, and the payload of an event kind Rerail does not know.`,
    params: sessionId,
    query: z.object({
      after: countParameter.optional().describe("Return events with a sequence strictly greater than this value."),
      before: countParameter.optional().describe("Return the last page of events with a sequence strictly less than this value."),
      limit: countParameter.optional(),
    }),
    output: z.object({
      events: z.array(eventRecordSchema),
      nextAfter: z.number().int().nonnegative(),
      pageLimit: z.literal(SESSION_EVENT_PAGE_LIMIT),
    }),
    handler: (stores, input, caller) => {
      guardSession(stores, caller, input.sessionId);
      const page = stores.reader.events(input.sessionId, {
        ...(input.after === undefined ? {} : { after: input.after }),
        ...(input.before === undefined ? {} : { before: input.before }),
        ...(input.limit === undefined ? {} : { limit: input.limit }),
      });
      const last = page.at(-1);
      // A call's paths are judged in the session's folder too, where a file that links to a secret counts as one.
      const cwd = caller.kind === "person" ? undefined : stores.reader.session(input.sessionId)?.cwd;
      return {
        events: caller.kind === "person" ? [...page] : page.map(event => ({ ...event, payload: agentTranscriptPayload(event.kind, event.payload, cwd) })),
        nextAfter: last === undefined ? input.after ?? 0 : last.sequence,
        pageLimit: SESSION_EVENT_PAGE_LIMIT as typeof SESSION_EVENT_PAGE_LIMIT,
      };
    },
  }),
  defineOperation({
    id: "work_links_list",
    method: "GET",
    path: "/api/sessions/{sessionId}/work-links",
    summary: "List the external references (branch, pull request, ticket) linked to a session.",
    params: sessionId,
    output: z.object({ workLinks: z.array(workLinkRecordSchema) }),
    handler: (stores, input, caller) => {
      guardSession(stores, caller, input.sessionId);
      return { workLinks: [...stores.reader.workLinks(input.sessionId)] };
    },
  }),
  defineOperation({
    id: "work_links_add",
    method: "PUT",
    path: "/api/sessions/{sessionId}/work-links",
    summary: "Link a session to an external reference. Re-linking the same kind and reference updates its url.",
    params: sessionId,
    body: workLinkInputSchema,
    output: z.object({ workLinks: z.array(workLinkRecordSchema) }),
    handler: (stores, input, caller) => {
      guardSession(stores, caller, input.sessionId);
      const store = stores.sessionStore();
      store.linkWork({
        sessionId: input.sessionId,
        kind: input.kind,
        reference: input.reference,
        ...(input.url === undefined || input.url === null ? {} : { url: input.url }),
      });
      return { workLinks: [...store.workLinks(input.sessionId)] };
    },
  }),
  defineOperation({
    id: "provenance_claims_add",
    method: "PUT",
    path: "/api/provenance/claims",
    summary: "Record that an agent wrote the given files, for a program that writes for it (a code generator, a formatter daemon, a dev server): a change to one of them from a minute before the claim on, until `until` when given, counts that agent among the agents that may have made it, where the file is in the claimed session's repository. It adds a claimant and never takes a change away from the agent whose edit tool or command named the file. A coding agent may claim only files of its own repository.",
    body: z.object({
      sessionId: z.string().min(1).describe("The session the files are claimed for; a coding agent may name only a session of its own repository."),
      agentId: z.string().min(1).optional().describe("The subagent that wrote them; absent for the session's own agent."),
      paths: z.array(z.string().min(1).refine(isAbsolute, "Each path must be absolute.")).min(1),
      until: countParameter.optional().describe("Epoch milliseconds the claim ends; without it, it has no end of its own."),
    }).strict(),
    output: z.object({ claims: z.number().int().nonnegative().describe("Claims recorded: one per distinct path.") }),
    handler: async (stores, input, caller) => {
      guardSession(stores, caller, input.sessionId);
      const paths = [...new Set(input.paths)];
      guardClaimedPaths(stores, caller, paths);
      const now = Date.now();
      const rows = paths.map(path => ({
        sessionId: input.sessionId, agentId: input.agentId ?? "", path, fromAt: now, untilAt: input.until ?? null, source: "api", createdAt: now,
      }));
      await writtenWhenFree(stores, database => database.insert(provenanceClaims).values(rows).run());
      return { claims: rows.length };
    },
  }),
  defineOperation({
    id: "provenance_dispatch",
    method: "PUT",
    path: "/api/provenance/dispatch",
    summary: "Record the agent that started a session (its lineage), for a launcher that does not pass RERAIL_SESSION_ID on. Lineage adds no claims: it labels the session in history and, from the session's next start or reopen (after idle suspension or a daemon restart), tells an orchestrator that reached into its worker's checkout from the worker that works there. A session open now goes on without it until it reopens.",
    body: z.object({
      sessionId: z.string().min(1).describe("The session that was started."),
      by: agentRefSchema.describe("The agent that started it."),
    }).strict(),
    output: z.object({ sessionId: z.string(), dispatchedBy: agentRefSchema }),
    handler: async (stores, input, caller) => {
      requireSession(stores, caller, input.sessionId);
      guardSession(stores, caller, input.by.sessionId);
      if (input.by.sessionId === input.sessionId && input.by.agentId === undefined) {
        throw new ApiError(400, "dispatch-self", "a session's own agent did not start that session");
      }
      const by = { sessionId: input.by.sessionId, ...(input.by.agentId === undefined ? {} : { agentId: input.by.agentId }) };
      await writtenWhenFree(stores, database => database.update(sessions)
        .set({ dispatchedBySessionId: by.sessionId, dispatchedByAgentId: by.agentId ?? null })
        .where(eq(sessions.sessionId, input.sessionId)).run());
      return { sessionId: input.sessionId, dispatchedBy: by };
    },
  }),
  ...repositoryOperations,
  ...mergeAssistOperations,
];

/** The flat argument object an MCP tool takes: path params, query, and body merged. */
export function operationInputShape(operation: Operation): z.ZodRawShape {
  return { ...operation.params?.shape, ...operation.query?.shape, ...operation.body?.shape };
}
