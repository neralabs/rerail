/**
 * A session's edits of one checkout checked by its `.rerail` rules at the edit itself (decision 0727): the edit's files
 * go to the checkout's resident session (`rr-checkout-session.ts`), whose run after the edit reads again only what
 * changed, and its findings steer in the edit's own answer when the run ends within the boundary's wait, as a JSON
 * rule's do. A run that ends later steers at the session's next boundary, as a late steer does. Each check is an audit
 * of its own (`ongoing`), with the shape of a run after edits' (`rr-edit-runs.ts`).
 *
 * What a check reports: the findings in the lines each file's edit wrote (in `touched-files` scope, the whole file),
 * and, as the native workspace reports a source an edit gave other facts, the findings the run has in files the check
 * did not write that the run before it read and did not have, where such a file was not written since that run
 * started and the run before ran the finding's rule (one that failed there left no findings): a cross-file rule's
 * finding the edit caused elsewhere.
 *
 * A file whose text on disk is not the text its edit wrote, before or after the run (another writer changed it), is
 * left to the runs after edits, which wait for this session's next write of it; so are a check's files when the
 * session is lost while it runs, unless the checkout was removed meanwhile (`rr-removed-checkout.ts`): then they go
 * nowhere. A check whose rules passed a budget over the checkout, or whose turn did not come within its wait (decision
 * 0781), records each rule as a coverage gap that says why, and its files go to no run after edits, which would read
 * the whole checkout cold too. A file the session could not read (another program held it) is recorded as a failure,
 * as the native check records it, and checked at the write or walk that reads it.
 */
import { statSync } from "node:fs";
import { resolve } from "node:path";
import { type AuditFailure, type AuditMode, type AuditOwner, type AuditRecorder, type AuditResult, type AuditScope, isCoverageGap } from "../audit/audit.js";
import { steers } from "../catalog/rule-mode.js";
import type { CodeRuleEdit, CodeRuleViolation } from "../code-rule/code-rule.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import { editViolations, type ReportBase } from "../code-rule/edit-findings/generated-lines.js";
import { deliverSteer, steerSourceOf, type SteerTarget } from "../code-rule/edit-findings/steer-publication.js";
import type { CheckoutRrSession, RrSessionCheck, RrSessionFindings } from "./rr-checkout-session.js";
import { asWritten, reportScope, type Gathered } from "./rr-edit-runs.js";
import { RerailOwedChecks } from "./rr-owed-checks.js";
import { ruleSetFingerprints } from "./rr-over-budget.js";
import { rrRunOptions, rrRunPolicies } from "./rr-runner.js";
import { unchangedRules } from "./rr-rule-files.js";
import { insideAny } from "./rr-rule-scope.js";
import { checkoutRemoved, removedCheckoutResult } from "./rr-removed-checkout.js";
import { rrFindingId, rrRunFailures, type RrStopped, rrStoppedFailures, rrViolations } from "./rr-violations.js";

/** What the session's checks of one checkout give its edit checks. */
export interface RerailEditChecksHost {
  readonly sessionId: string;
  readonly workspaceRoot: string;
  /** The checkout's active `.rerail` rules now. */
  readonly rules: () => readonly RerailRuleEntry[];
  /** The digest of the checkout's rules now, recorded with each audit. */
  readonly catalogRevision: () => string;
  readonly audits: AuditRecorder;
  readonly steerTarget: SteerTarget;
  /** Folders of the checkout that are checkouts of their own: findings there are theirs, not this checkout's. */
  readonly nestedCheckouts: () => readonly string[];
  readonly session: CheckoutRrSession;
  /** Hands files to the runs after edits: those this check cannot report. */
  readonly fallBack: (files: readonly Gathered[]) => void;
  /** Shared owner of unrun/owed checks for this checkout session; defaults to a lane-local instance in standalone tests. */
  readonly owed?: RerailOwedChecks | undefined;
}

/** One check: its files, whose change it is, the rules its run carries, and its audit. */
interface Check {
  readonly files: readonly Gathered[];
  readonly owner: AuditOwner;
  readonly rules: readonly RerailRuleEntry[];
  readonly changed: readonly AuditFailure[];
  readonly auditId: string | undefined;
}

/** Whether `rule` is on in some folder of the checkout: the session's runs carry every such rule. */
function isOn(rule: RerailRuleEntry): boolean {
  return rule.placement.some(entry => entry.mode !== null);
}

/** Whether the file at `path` (relative to `root`) was not written since `since` (epoch ms): a missing one was not. */
function unwrittenSince(root: string, path: string, since: number): boolean {
  try {
    return statSync(resolve(root, path)).mtimeMs <= since;
  } catch {
    return false;
  }
}

/**
 * The ids of `rules` that a run which could not run the policies of `failures` ran: a rule none of whose files failed.
 * A rule that failed left no findings in that run, so its findings in a later run are no change an edit made. A failure
 * that names no policy, or a file of none of `rules`, may be any rule's: then none.
 */
function ranRules(failures: RrSessionFindings["failures"], rules: readonly RerailRuleEntry[]): ReadonlySet<string> {
  const byPath = new Map(rules.flatMap(rule => rule.documents.map(document => [document.path, rule.id] as const)));
  const failed = failures.map(failure => (failure.policy === null ? undefined : byPath.get(failure.policy)));
  if (failed.includes(undefined)) return new Set();
  return new Set(rules.map(rule => rule.id).filter(id => !failed.includes(id)));
}

export class RerailEditChecks {
  readonly #host: RerailEditChecksHost;
  readonly #owed: RerailOwedChecks;
  readonly #ownsOwed: boolean;
  /**
   * Per file (session edits only), the preimage of its oldest edit whose generated lines may not have reached the
   * agent: an unreported/discarded edit (`published: false`) or a queued steer (`published: true`, reused when the
   * runtime reports `undelivered` on the next edit).
   */
  readonly #bases = new Map<string, { base: ReportBase; published: boolean }>();
  /** Per file, the revision of its newest check: an older check of it reports nothing for it. */
  readonly #newest = new Map<string, number>();
  /** The checks whose audit was started and not yet recorded as ended. */
  readonly #open = new Set<Check>();
  #closed = false;

  constructor(host: RerailEditChecksHost) {
    this.#host = host;
    this.#ownsOwed = host.owed === undefined;
    this.#owed = host.owed ?? new RerailOwedChecks(host.workspaceRoot);
    this.#owed.register("cross", {
      isCurrent: file => this.#newest.get(file.edit.path) === file.revision,
      canRecheckNow: () => !this.#closed && !this.#host.session.overBudget && (!this.#host.session.takesChecks || this.#host.session.turnFree),
      mayRetryLater: () => !this.#closed && !this.#host.session.overBudget,
      quickAtTurnEnd: () => false,
      clearBase: path => {
        this.#bases.delete(path);
      },
      recheck: (files, owner) => {
        if (!this.#host.session.takesChecks) {
          this.#handOver(files, owner);
          return Promise.resolve();
        }
        return this.#runWritten(files, owner);
      },
    });
  }

  /**
   * Checks the files of `edits` (each taken by some rule) in the session; resolves once the check is recorded and its
   * steer, if any, delivered. Files whose text on disk is not their edit's go to the runs after edits at once. A
   * change no session made (`owner` `repository`) is recorded as the repository's and steers no one, and only the
   * session's own files go to the runs after edits, as they run only for a session.
   */
  async check(
    edits: readonly CodeRuleEdit[],
    revision: number,
    scope: AuditScope,
    mode: AuditMode,
    owner: AuditOwner = "session",
    droppedPaths?: ReadonlySet<string>,
  ): Promise<void> {
    if (this.#closed) return;
    this.#recordUnread(edits.filter(edit => edit.readError !== undefined), { revision, scope, mode }, owner);
    const files = edits.filter(edit => edit.readError === undefined).map(edit => this.#gathered(edit, revision, scope, mode, owner, droppedPaths));
    const written = files.filter(file => asWritten(this.#host.workspaceRoot, file));
    this.#handOver(files.filter(file => !written.includes(file)), owner);
    if (written.length === 0) return;
    await this.#runWritten(written, owner);
  }

  async #runWritten(written: readonly Gathered[], owner: AuditOwner): Promise<void> {
    if (this.#closed) return;
    if (checkoutRemoved(this.#host.workspaceRoot)) {
      for (const file of written) {
        this.#bases.delete(file.edit.path);
        this.#owed.settled("cross", file.edit.path, owner, Number.POSITIVE_INFINITY);
      }
      return;
    }
    const check = this.#begin(written, owner);
    if (check.rules.length === 0) return this.#finish(check, { status: "failed", violations: [], failures: [...check.changed] });
    const ran = await this.#host.session.check({ policies: rrRunPolicies(check.rules), options: rrRunOptions(check.rules), fingerprints: ruleSetFingerprints(check.rules) });
    await this.#settle(check, ran);
  }

  /** The files of `edits` the session could not read, each recorded as a failure to read it, none run. */
  #recordUnread(edits: readonly CodeRuleEdit[], at: Pick<Gathered, "revision" | "scope" | "mode">, owner: AuditOwner): void {
    if (edits.length === 0) return;
    const check = this.#begin(edits.map(edit => ({ edit, base: edit, ...at })), owner);
    const failures = edits.map(edit => ({ clauseId: "source", code: "source-incomplete" as const, message: edit.readError!, path: edit.path, stage: "read" as const }));
    this.#finish(check, { status: "failed", violations: [], failures });
  }

  /**
   * Runs the rules a check carries now in the session, in the background, so the next check finds them warm; resolves
   * once that run, and the check that measures it (`CheckoutRrSession.warm`), have ended.
   */
  warm(): Promise<void> {
    const { rules } = unchangedRules(this.#host.rules().filter(isOn));
    return this.#host.session.warm({ policies: rrRunPolicies(rules), options: rrRunOptions(rules), fingerprints: ruleSetFingerprints(rules) });
  }

  /**
   * The session ends: no later check runs, and each check going on is recorded `interrupted` now, while the audit
   * store is open, and records nothing more when its run ends.
   */
  close(): void {
    this.#closed = true;
    if (this.#ownsOwed) this.#owed.close();
    this.#bases.clear();
    for (const check of [...this.#open]) this.#finish(check, { status: "interrupted" });
  }

  /** `edit` as a check's file: it reports what was written since the oldest edit whose steer may not have reached the agent. */
  #gathered(
    edit: CodeRuleEdit,
    revision: number,
    scope: AuditScope,
    mode: AuditMode,
    owner: AuditOwner,
    droppedPaths?: ReadonlySet<string>,
  ): Gathered {
    this.#newest.set(edit.path, revision);
    this.#owed.settled("cross", edit.path, owner, revision - 1);
    if (owner !== "session") return { edit, base: edit, revision, scope, mode };
    const dropped = droppedPaths !== undefined
      ? droppedPaths.has(edit.path)
      : (this.#host.steerTarget.delivery.undelivered?.(this.#host.sessionId, this.#host.steerTarget.presentPath(edit.path)) ?? false);
    const outstanding = this.#bases.get(edit.path);
    const base = outstanding !== undefined && (!outstanding.published || dropped) ? outstanding.base : edit;
    this.#bases.set(edit.path, { base, published: false });
    return { edit, base, revision, scope, mode };
  }

  /**
   * `files` no check reports: a session's go to the runs after edits, which report their lines from here on; the
   * repository's go nowhere, as no run after edits is the repository's.
   */
  #handOver(files: readonly Gathered[], owner: AuditOwner): void {
    for (const file of files) this.#bases.delete(file.edit.path);
    if (owner === "session") this.#host.fallBack(files);
  }

  /** The check of `files`, its audit started: every active rule, less those whose files changed since the catalog read them. */
  #begin(files: readonly Gathered[], owner: AuditOwner): Check {
    const { rules, failures } = unchangedRules(this.#host.rules().filter(isOn));
    const check = { files, owner, rules, changed: failures, auditId: this.#startAudit(files, owner, rules) };
    this.#open.add(check);
    return check;
  }

  /**
   * Records how `check`'s run ended and steers its findings. A file a newer check has taken reports there; one that
   * changed on disk while the run read it goes to the runs after edits.
   */
  async #settle(check: Check, ran: RrSessionCheck): Promise<void> {
    if (this.#closed) return;
    const current = check.files.filter(file => this.#newest.get(file.edit.path) === file.revision);
    if (ran.outcome.status !== "completed")
      return checkoutRemoved(this.#host.workspaceRoot) ? this.#removed(check, current) : this.#unchecked(check, current, ran.outcome);
    const reported = current.filter(file => asWritten(this.#host.workspaceRoot, file));
    this.#handOver(current.filter(file => !reported.includes(file)), check.owner);
    for (const file of reported) this.#owed.settled("cross", file.edit.path, check.owner, file.revision);
    const found = rrViolations(ran.outcome.findings, check.rules, path => !insideAny(this.#host.nestedCheckouts(), path));
    const own = reported.flatMap(file => editViolations(reportScope(file), file.edit, found, file.base));
    const violations = [...own, ...this.#causedElsewhere(check, found, ran.before)];
    const failures = [...check.changed, ...rrRunFailures(ran.outcome.failures, check.rules)];
    const status = current.length === 0 ? "superseded" : failures.length > 0 ? "failed" : "completed";
    this.#finish(check, { status, violations, failures });
    const steeredPaths = new Set(
      own.filter(violation => violation.path !== undefined && steers(violation.mode)).map(violation => violation.path!),
    );
    if (check.owner === "session") {
      for (const file of reported) {
        const hasSteerable = file.mode === "steer" && !file.edit.deleted && steeredPaths.has(file.edit.path);
        if (!hasSteerable && this.#newest.get(file.edit.path) === file.revision) this.#bases.delete(file.edit.path);
      }
    }
    const steerOutcome = await this.#steer(check, reported, violations);
    if (this.#closed || check.owner !== "session") return;
    for (const file of reported) {
      const hasSteerable = file.mode === "steer" && !file.edit.deleted && steeredPaths.has(file.edit.path);
      if (hasSteerable && this.#newest.get(file.edit.path) === file.revision) {
        this.#bases.set(file.edit.path, { base: file.base, published: steerOutcome === "queued" });
      }
    }
  }

  /**
   * The check's run gave no findings, and the checkout is still there. Where its rules are out of budget here (its run
   * passed its deadline or memory cap, or a run of them did before, here or as the first over another checkout of the
   * repository) or its turn did not come within its wait, each rule is a coverage gap and the check completes: its
   * files go to no run after edits, which would read the whole checkout cold too, and a file whose wait passed keeps
   * its oldest unreported edit, so the next check of it reports its lines. Else the session was lost or let go: its
   * files still current go to the runs after edits, and the check fails, saying why its rules did not run.
   */
  #unchecked(check: Check, current: readonly Gathered[], outcome: RrStopped): void {
    const failures = [...check.changed, ...rrStoppedFailures(outcome, check.rules)];
    if (outcome.status === "waited") {
      // No lane closes an unrun turn-wait expiry as completed: keep bases and hand the edit to the owed-checks owner.
      const status = current.length === 0 ? "superseded" : "failed";
      this.#finish(check, { status, violations: [], failures });
      if (current.length > 0) this.#owed.owe("cross", current, check.owner, "waited");
      return;
    }
    if (outcome.status === "killed" && outcome.reason === "aborted") {
      const status = current.length === 0 ? "superseded" : "interrupted";
      if (!this.#closed && this.#host.session.takesChecks && !this.#host.session.overBudget) {
        this.#finish(check, { status, violations: [], failures });
        if (current.length > 0) this.#owed.owe("cross", current, check.owner, "aborted");
        return;
      }
      this.#handOver(current, check.owner);
      this.#finish(check, { status, violations: [], failures });
      return;
    }
    const budgetStop = (outcome.status === "unrun" && outcome.overBudget) || (outcome.status === "killed" && outcome.reason !== "aborted");
    if (!budgetStop) {
      this.#handOver(current, check.owner);
      this.#finish(check, { status: "failed", violations: [], failures });
      return;
    }
    for (const file of current) {
      this.#bases.delete(file.edit.path);
      this.#owed.settled("cross", file.edit.path, check.owner, Number.POSITIVE_INFINITY);
    }
    const status = current.length === 0 ? "superseded" : failures.every(isCoverageGap) ? "completed" : "failed";
    this.#finish(check, { status, violations: [], failures });
  }

  /**
   * The check's run gave no findings, and the checkout was removed by then (a finished agent's worktree): its files
   * go nowhere, as nothing is left there to check, and the check ends `interrupted`, saying the checkout was removed.
   */
  #removed(check: Check, current: readonly Gathered[]): void {
    for (const file of current) {
      this.#bases.delete(file.edit.path);
      this.#owed.settled("cross", file.edit.path, check.owner, Number.POSITIVE_INFINITY);
    }
    this.#finish(check, removedCheckoutResult(this.#host.workspaceRoot));
  }

  /**
   * The findings of `found` in files the check did not write that the run `before` it read and did not have, in files
   * not written since that run started, by rules that run ran (`ranRules`): what the check's edits caused there. None
   * after the session's first run.
   */
  #causedElsewhere(check: Check, found: readonly CodeRuleViolation[], before: RrSessionFindings | undefined): CodeRuleViolation[] {
    if (before === undefined) return [];
    const own = new Set(check.files.map(file => file.edit.path));
    const known = new Set(before.findings.map(rrFindingId));
    const ran = ranRules(before.failures, check.rules);
    return found.filter(({ id, ruleId, path }) =>
      ran.has(ruleId) && !own.has(path!) && before.paths.has(path!) && !known.has(id) && unwrittenSince(this.#host.workspaceRoot, path!, before.startedAt));
  }

  /**
   * The steering findings of the check, as one steer at its newest revision: those of the files whose edit steers, and
   * those it caused elsewhere where one of its files' edits steers. A file whose edit only logs steers nothing.
   */
  async #steer(check: Check, files: readonly Gathered[], violations: readonly CodeRuleViolation[]): Promise<"queued" | "discarded" | "none"> {
    const steering = files.filter(file => file.mode === "steer");
    const logged = new Set(files.filter(file => file.mode !== "steer").map(file => file.edit.path));
    const steered = violations.filter(violation => !logged.has(violation.path!));
    if (check.owner !== "session" || steering.length === 0 || steered.length === 0) return "none";
    const sourceOf = steerSourceOf(check.rules.map(rule => rule.provenance));
    const revision = Math.max(...steering.map(file => file.revision));
    const request = { revision, sourceScope: steering.map(file => file.edit.path), violations: steered, trigger: { kind: "edit" } as const, sourceOf, generatedEdit: true };
    return await deliverSteer(this.#host.steerTarget, request).catch((error: unknown): "discarded" => {
      process.stderr.write(`rerail: a .rerail steer was not delivered: ${error instanceof Error ? error.message : String(error)}\n`);
      return "discarded";
    });
  }

  /** The audit of a check, started as it is asked for: whose change it is, the rules its run carries and its files. */
  #startAudit(files: readonly Gathered[], owner: AuditOwner, rules: readonly RerailRuleEntry[]): string | undefined {
    return this.#record(() => this.#host.audits.start({
      sessionId: this.#host.sessionId,
      owner,
      workspaceRoot: this.#host.workspaceRoot,
      scope: files.at(-1)!.scope,
      mode: files.some(file => file.mode === "steer") ? "steer" : "log",
      revision: Math.max(...files.map(file => file.revision)),
      catalogRevision: this.#host.catalogRevision(),
      ruleRevisions: rules.map(rule => ({ ruleId: rule.id, revision: rule.provenance.revision })),
      paths: files.map(file => file.edit.path),
      ruleProvenance: rules.map(rule => rule.provenance),
    }));
  }

  /** Records how `check` ended, once: a check recorded already (`interrupted` as the session's checks ended) records nothing more. */
  #finish(check: Check, result: AuditResult): void {
    if (!this.#open.delete(check)) return;
    if (check.auditId !== undefined) this.#record(() => this.#host.audits.finish(check.auditId!, result));
  }

  /** Records through the audit store; a store that fails (closed with the daemon) costs the record, never the session. */
  #record<T>(operation: () => T): T | undefined {
    try {
      return operation();
    } catch (error) {
      process.stderr.write(`rerail: a .rerail check was not recorded: ${error instanceof Error ? error.message : String(error)}\n`);
      return undefined;
    }
  }
}
