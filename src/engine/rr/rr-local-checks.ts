/**
 * A session's edits of one checkout checked by its file-local `.rerail` rules (`rule.fileLocal === true`) in the fast
 * lane (`rr-local-pool.ts`): each check runs only the active file-local rules that take the edited file(s) over
 * `inputFiles: [editedPaths]`, with zero whole-checkout warmup, zero `PROCESS_SLOTS` serialization, and zero
 * `rr-over-budget` lockout from cross-file packs.
 *
 * Unlike `RerailEditChecks` (which checks the whole checkout), if a file changed on disk before or during a local
 * check (`!asWritten`), it keeps the oldest unreported preimage (`OwedEdits`) so the newer edit's check reports the
 * combined lines — never spawning an uncached whole-checkout `rr-edit-runs` fallback.
 */
import { type AuditFailure, type AuditMode, type AuditOwner, type AuditRecorder, type AuditResult, type AuditScope } from "../audit/audit.js";
import type { CodeRuleEdit, CodeRuleViolation } from "../code-rule/code-rule.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import { editViolations } from "../code-rule/edit-findings/generated-lines.js";
import { steerByRevision, steerDropped, steerSourceOf, type SteerTarget } from "../code-rule/edit-findings/steer-publication.js";
import { asWritten, type OwedAttempt, OwedEdits, reportScope, steeringFiles, type Gathered } from "./rr-edit-runs.js";
import type { RrLocalEdit, RrLocalOutcome, RrLocalPool } from "./rr-local-pool.js";
import { checkoutRemoved, removedCheckoutResult } from "./rr-removed-checkout.js";
import { unchangedRules } from "./rr-rule-files.js";
import { insideAny, takes } from "./rr-rule-scope.js";
import { rrRunOptions, rrRunPolicies } from "./rr-runner.js";
import { leftRun } from "./rr-run-slots.js";
import { rrRunFailures, rrStoppedFailures, rrViolations } from "./rr-violations.js";

/** What the session's checks of one checkout give its file-local `.rerail` checks. */
export interface RerailLocalChecksHost {
  readonly sessionId: string;
  readonly workspaceRoot: string;
  /** The checkout's active file-local `.rerail` rules now. */
  readonly rules: () => readonly RerailRuleEntry[];
  /** The digest of the checkout's rules now, recorded with each audit. */
  readonly catalogRevision: () => string;
  readonly audits: AuditRecorder;
  readonly steerTarget: SteerTarget;
  /** Folders of the checkout that are checkouts of their own: findings there are theirs, not this checkout's. */
  readonly nestedCheckouts: () => readonly string[];
  readonly pool: RrLocalPool;
}

/** One in-flight file-local check. */
interface LocalCheck {
  readonly files: readonly Gathered[];
  readonly owner: AuditOwner;
  readonly rules: readonly RerailRuleEntry[];
  readonly changed: readonly AuditFailure[];
  auditId: string | undefined;
  readonly controller: AbortController;
}

/** How much sooner than a boundary's wait the last check must have ended for the next to be waited for (as `rr-checkout-session.ts`). */
const QUICK_MARGIN_MS = 150;

/** Whether `rule` is active in at least one folder of the checkout. */
function isOn(rule: RerailRuleEntry): boolean {
  return rule.placement.some(entry => entry.mode !== null);
}

/**
 * Whether `matching` includes every active file-local rule for each language present in `matching`: the engine
 * compiles one combined program per language, so when this holds, the warmed full-set run already built and measured
 * the exact language program(s) `matching` will run.
 */
function sameLanguageGroups(matching: readonly RerailRuleEntry[], active: readonly RerailRuleEntry[]): boolean {
  const languages = new Set(matching.flatMap(rule => rule.documents.map(document => document.language)));
  const matchingIds = new Set(matching.map(rule => rule.id));
  return active.every(rule => matchingIds.has(rule.id) || rule.documents.every(document => !languages.has(document.language)));
}

/** The lane name the runtime keeps the file-local checks' steers' drops under. */
const LOCAL_LANE = "rr-local";

export class RerailLocalChecks {
  readonly #host: RerailLocalChecksHost;
  readonly #owed: Record<AuditOwner, OwedEdits>;
  /** Checks we can still cancel, including retries waiting for a free worker. */
  readonly #open = new Set<LocalCheck>();
  /** The same edits keep their own turn even if the queue wait expires or the rules change. */
  readonly #alone = new WeakSet<Gathered>();
  /** How long the last completed check's run took here; fallback when `quickWithin` is called without specific edits. */
  #lastWallMs = Infinity;
  #closed = false;

  constructor(host: RerailLocalChecksHost) {
    this.#host = host;
    const dropped = (path: string, revision: number): number | undefined => steerDropped(host.steerTarget, path, revision, LOCAL_LANE);
    this.#owed = { session: new OwedEdits(host.workspaceRoot, dropped, true), repository: new OwedEdits(host.workspaceRoot) };
  }

  /**
   * Whether a boundary that waits `waitMs` may wait for a check of `edits` (or, when omitted, the checkout's last
   * check): uses the pool's recorded warm time for the exact matching policy set first, falling back to the pool's
   * warmed full file-local set only when every language present in `matching` runs the exact same rules `warm()`
   * compiled (so mixed-scope rules of one language never block a hook while compiling a new combined program), else
   * unknown (never quick) until a real check of that set completes.
   */
  quickWithin(waitMs: number, edits?: readonly CodeRuleEdit[]): boolean {
    return this.#estimatedWallMs(edits) + QUICK_MARGIN_MS <= waitMs;
  }

  /** Whether any active file-local `.rerail` rule takes `path` (relative to the checkout). */
  takes(path: string): boolean {
    return this.#host.rules().some(rule => isOn(rule) && takes(rule, path));
  }

  /**
   * Checks `edits` (each taken by some file-local rule) via `inputFiles` on the fast-lane pool; resolves once the
   * check is recorded and any steer is delivered. Session edits whose disk text differs (`!asWritten`) keep their
   * oldest preimage in `OwedEdits` and stay deferred for retry on `turnEnded()` or the session's next write; repository
   * edits never read, clear, or supersede session tracking.
   */
  async check(edits: readonly CodeRuleEdit[], revision: number, scope: AuditScope, mode: AuditMode, owner: AuditOwner = "session"): Promise<void> {
    if (this.#closed) return;
    this.#recordUnread(edits.filter(edit => edit.readError !== undefined), { revision, scope, mode }, owner);
    const files = edits.filter(edit => edit.readError === undefined).map(edit => this.#gathered(edit, revision, scope, mode, owner));
    await this.#checkDisk(files, owner);
  }

  /**
   * Retries any session or repository edits owed in `OwedEdits` (including deferred `!asWritten` mismatches,
   * failed retries, failed steers, and dropped/discarded steers); returns the session retry promise when any ran.
   */
  turnEnded(): Promise<void> | undefined {
    if (this.#closed) return undefined;
    const session = this.#owed.session.turnEnded();
    void this.#owed.repository.turnEnded();
    return session;
  }

  /** The catalog read the rules: an edit whose check waited for that reading, as a rule of it had changed, is checked now. */
  rulesChanged(): void {
    if (this.#closed) return;
    this.#owed.session.rulesChanged(this.#host.catalogRevision());
    this.#owed.repository.rulesChanged(this.#host.catalogRevision());
  }

  /**
   * Primes and measures the checkout's active file-local rule set in the shared pool (`RrLocalPool.warm`): deduplicated
   * across sessions and checkouts, reading no files, and never queuing behind busy workers.
   */
  warm(): Promise<void> {
    if (this.#closed || checkoutRemoved(this.#host.workspaceRoot)) return Promise.resolve();
    const { rules } = unchangedRules(this.#host.rules().filter(isOn));
    if (rules.length === 0) return Promise.resolve();
    return this.#host.pool.warm({
      root: this.#host.workspaceRoot,
      policies: rrRunPolicies(rules),
      options: rrRunOptions(rules),
    });
  }

  /** Ends all open local checks immediately as `interrupted` while the audit store is still open. */
  close(): void {
    this.#closed = true;
    this.#owed.session.close();
    this.#owed.repository.close();
    for (const check of [...this.#open]) {
      check.controller.abort();
      this.#finish(check, { status: "interrupted" });
    }
  }

  async #runWritten(written: readonly Gathered[], owner: AuditOwner): Promise<void> {
    if (this.#closed) return;
    let check: LocalCheck | undefined;
    const started = () => check ??= this.#begin(written, owner, []);
    await this.#owed[owner].runAttempt(written, {
      owner,
      finish: result => this.#finish(started(), result),
      finishExpired: result => this.#endAudit(started(), result),
      retry: files => this.#runWritten(files, owner),
      cleanup: () => this.#open.delete(started()),
    }, async attempt => {
      if (checkoutRemoved(this.#host.workspaceRoot)) return attempt.disabled();
      const matching = this.#host.rules().filter(rule => isOn(rule) && written.some(file => takes(rule, file.edit.path)));
      if (matching.length === 0) return attempt.disabled();
      check = this.#begin(written, owner, matching);
      await this.#run(check, attempt);
    });
  }

  async #run(check: LocalCheck, attempt: OwedAttempt): Promise<void> {
    if (this.#owed[check.owner].holds(check)) {
      attempt.awaitRules(this.#host.catalogRevision(), { status: "failed", violations: [], failures: [...check.changed] });
      return;
    }
    const outcome = await this.#host.pool.run({
      root: this.#host.workspaceRoot,
      policies: rrRunPolicies(check.rules),
      options: rrRunOptions(check.rules),
      inputFiles: check.files.map(file => file.edit.path),
      alone: check.files.some(file => this.#alone.has(file)),
      signal: check.controller.signal,
    }, () => this.#queuedEdit(check, attempt));
    if (outcome.status === "waited") {
      if (!attempt.settled) attempt.unrun([...check.changed, ...rrStoppedFailures(outcome, check.rules)], "waited");
      return;
    }
    await this.#settle(check, attempt, outcome);
  }

  #queuedEdit(check: LocalCheck, attempt: OwedAttempt): RrLocalEdit {
    const owner = this.#owed[check.owner];
    return {
      owner,
      expired: waited => {
        const failures = [...check.changed, ...rrStoppedFailures(waited, check.rules)];
        return attempt.expired(failures);
      },
    };
  }

  /** At the worker's turn, check the current rules and disk again. A mismatched session edit still belongs to turnEnded. */
  async #checkDisk(files: readonly Gathered[], owner: AuditOwner): Promise<void> {
    const written = files.filter(file => asWritten(this.#host.workspaceRoot, file));
    this.#defer(owner, files, written);
    if (written.length > 0) await this.#runWritten(written, owner);
  }

  #defer(owner: AuditOwner, files: readonly Gathered[], written: readonly Gathered[]): void {
    if (owner !== "session") return;
    const unwritten = files.filter(file => !written.includes(file));
    if (unwritten.length > 0) this.#owed.session.deferUnwritten(unwritten, ready => this.#runWritten(ready, "session"));
  }

  #estimatedWallMs(edits?: readonly CodeRuleEdit[]): number {
    if (edits === undefined || edits.length === 0) return this.#lastWallMs;
    const active = this.#host.rules().filter(isOn);
    const matching = active.filter(rule => edits.some(edit => takes(rule, edit.path)));
    if (matching.length === 0) return Infinity;
    const exact = this.#host.pool.measuredWallMs?.(rrRunPolicies(matching), rrRunOptions(matching));
    if (exact !== undefined) return exact;
    if (sameLanguageGroups(matching, active)) {
      const warmed = this.#host.pool.measuredWallMs?.(rrRunPolicies(active), rrRunOptions(active));
      if (warmed !== undefined) return warmed;
    }
    return Infinity;
  }

  #recordUnread(edits: readonly CodeRuleEdit[], at: Pick<Gathered, "revision" | "scope" | "mode">, owner: AuditOwner): void {
    if (edits.length === 0) return;
    const files = edits.map(edit => ({ edit, base: edit, ...at }));
    const matching = this.#host.rules().filter(rule => isOn(rule) && files.some(file => takes(rule, file.edit.path)));
    const check = this.#begin(files, owner, matching);
    const failures = edits.map(edit => ({ clauseId: "source", code: "source-incomplete" as const, message: edit.readError!, path: edit.path, stage: "read" as const }));
    this.#finish(check, { status: "failed", violations: [], failures });
  }

  #gathered(edit: CodeRuleEdit, revision: number, scope: AuditScope, mode: AuditMode, owner: AuditOwner): Gathered {
    return this.#owed[owner].note({ edit, base: edit, revision, scope, mode }, owner);
  }

  #begin(files: readonly Gathered[], owner: AuditOwner, matching: readonly RerailRuleEntry[]): LocalCheck {
    const { rules, failures } = unchangedRules(matching);
    const check: LocalCheck = {
      files,
      owner,
      rules,
      changed: failures,
      auditId: this.#startAudit(files, owner, rules),
      controller: new AbortController(),
    };
    this.#open.add(check);
    return check;
  }

  async #settle(check: LocalCheck, attempt: OwedAttempt, outcome: RrLocalOutcome): Promise<void> {
    if (this.#closed) {
      attempt.terminal({ status: "interrupted" });
      return;
    }
    const current = attempt.current();
    if (leftRun(outcome)) {
      attempt.interrupted(current.length === 0 ? "superseded" : "interrupted", current.length > 0);
      return;
    }
    if (outcome.status === "completed") return this.#report(check, attempt, current, outcome);
    if (checkoutRemoved(this.#host.workspaceRoot)) {
      attempt.terminal(removedCheckoutResult(this.#host.workspaceRoot), true);
      return;
    }
    this.#unrun(check, attempt, current, outcome);
  }

  /**
   * Only a check killed alone on a warm worker (or already retried solo) has spent its own budget.
   * A killed batch owes each check a separate run, and a check killed during a worker's cold compile gets one retry.
   */
  #unrun(check: LocalCheck, attempt: OwedAttempt, current: readonly Gathered[], outcome: Exclude<RrLocalOutcome, { status: "left" | "completed" }>): void {
    const failures = [...check.changed, ...rrStoppedFailures(outcome, check.rules)];
    if (outcome.status !== "killed") return attempt.unrun(failures, outcome.status);
    const fresh = outcome.cold && !current.some(file => this.#alone.has(file));
    if (!outcome.batched && !fresh) return attempt.unrun(failures, "stop");
    current.forEach(file => this.#alone.add(file));
    attempt.unrun(failures, outcome.batched ? "split" : "failed");
  }

  async #report(check: LocalCheck, attempt: OwedAttempt, current: Gathered[], outcome: Extract<RrLocalOutcome, { status: "completed" }>): Promise<void> {
    this.#lastWallMs = outcome.wallMs;
    const reported = current.filter(file => asWritten(this.#host.workspaceRoot, file));
    const found = rrViolations(outcome.findings, check.rules, path => !insideAny(this.#host.nestedCheckouts(), path));
    const violations = reported.flatMap(file => editViolations(reportScope(file), file.edit, found, file.base, file.diskText));
    const steering = check.owner === "session" ? steeringFiles(reported, violations) : [];
    const failures = [...check.changed, ...rrRunFailures(outcome.failures, check.rules)];
    const status = current.length === 0 ? "superseded" : failures.length > 0 ? "failed" : "completed";
    attempt.complete(
      { status, violations, failures },
      {
        forget: reported.filter(file => !steering.includes(file)),
        defer: current.filter(file => !reported.includes(file)),
      },
    );
    if (steering.length > 0) await this.#steer(check, steering, violations);
  }

  /** The steering findings of `steering`, one background steer per revision; delivery outcomes feed OwedEdits. */
  async #steer(check: LocalCheck, steering: readonly Gathered[], violations: readonly CodeRuleViolation[]): Promise<void> {
    const sourceOf = steerSourceOf(check.rules.map(rule => rule.provenance));
    const delivery = await steerByRevision(this.#host.steerTarget, steering, violations, { sourceOf, lane: LOCAL_LANE });
    this.#owed.session.sent(steering, delivery, files => this.#runWritten(files, "session"));
  }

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

  #finish(check: LocalCheck, result: AuditResult): void {
    if (!this.#open.delete(check)) return;
    this.#endAudit(check, result);
  }

  /** Expiry ends the audit but leaves the queue entry abortable until its turn or close. */
  #endAudit(check: LocalCheck, result: AuditResult): void {
    const id = check.auditId;
    check.auditId = undefined;
    if (id !== undefined) this.#record(() => this.#host.audits.finish(id, result));
  }

  #record<T>(operation: () => T): T | undefined {
    try {
      return operation();
    } catch (error) {
      process.stderr.write(`rerail: a .rerail check was not recorded: ${error instanceof Error ? error.message : String(error)}\n`);
      return undefined;
    }
  }
}
