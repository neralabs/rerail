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
import { type AuditFailure, type AuditMode, type AuditOwner, type AuditRecorder, type AuditResult, type AuditScope, isCoverageGap, isSourceGap } from "../audit/audit.js";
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
import { rrRunFailures, rrSourceGapFailures, rrStoppedFailures, rrViolations } from "./rr-violations.js";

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
  /** Records the check's audit once; unset after (`#endAudit`). */
  finish: ((result: AuditResult) => void) | undefined;
  readonly controller: AbortController;
}

/** How much sooner than a boundary's wait the last check must have ended for the next to be waited for (as `rr-checkout-session.ts`). */
const QUICK_MARGIN_MS = 150;

/** The lane name the runtime keeps the file-local checks' steers' drops under. */
const LOCAL_LANE = "rr-local";

/** Content fingerprint of `rules`' files and includes so in-place rule edits invalidate pool warm state and cold budgets. */
function rrRunPolicyFingerprint(rules: readonly RerailRuleEntry[]): string {
  return JSON.stringify(rules.map(rule => rule.files.map(file => [file.path, file.sha256])));
}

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

export class RerailLocalChecks {
  readonly #host: RerailLocalChecksHost;
  /**
   * Per owner, the files' newest revisions, unreported preimages and owed checks: a repository edit never supersedes a
   * session check, and only the session's record asks the runtime which of its steers it dropped.
   */
  readonly #owed: Record<AuditOwner, OwedEdits>;
  /** Checks whose audit was started and not yet recorded as ended, and expired checks still holding their turn. */
  readonly #open = new Set<LocalCheck>();
  /** How long the last completed check's run took here; fallback when `quickWithin` is called without specific edits. */
  #lastWallMs = Infinity;
  #closed = false;

  constructor(host: RerailLocalChecksHost) {
    this.#host = host;
    const dropped = (path: string, revision: number) => steerDropped(host.steerTarget, path, revision, LOCAL_LANE);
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
   * oldest preimage in `OwedEdits` and stay owed for retry on `turnEnded()` or the session's next write. A
   * repository edit never supersedes a session check. Where another program changed a file, however the session heard
   * of it, the session's next write of the file measures its lines from the text that program left (`OwedEdits.note`):
   * the session's lines it still holds, and a formatter's rewrite of them, still report, and no line it added does.
   */
  async check(edits: readonly CodeRuleEdit[], revision: number, scope: AuditScope, mode: AuditMode, owner: AuditOwner = "session"): Promise<void> {
    if (this.#closed) return;
    this.#recordUnread(edits.filter(edit => edit.readError !== undefined), { revision, scope, mode }, owner);
    const files = edits.filter(edit => edit.readError === undefined).map(edit => ({ edit, base: edit, revision, scope, mode }));
    const onDisk = files.map(file => asWritten(this.#host.workspaceRoot, file));
    const noted = files.map(file => this.#owed[owner].note(file, owner));
    if (owner === "session") this.#owed.session.deferUnwritten(noted.filter((_, i) => !onDisk[i]), ready => this.#runWritten(ready, owner));
    const written = noted.filter((_, i) => onDisk[i]);
    if (written.length > 0) await this.#runWritten(written, owner);
  }

  /**
   * Retries the session and repository edits owed in `OwedEdits` (deferred `!asWritten` mismatches, failed retries,
   * failed steers, and dropped or discarded steers); returns the session's retries when any started.
   */
  turnEnded(): Promise<void> | undefined {
    if (this.#closed) return undefined;
    void this.#owed.repository.turnEnded();
    return this.#owed.session.turnEnded();
  }

  /** The session took `edits`, a tie's change, as its own at `revision`: its record holds that check's steer (`OwedEdits.adopt`). */
  adopt(edits: readonly CodeRuleEdit[], revision: number, scope: AuditScope, mode: AuditMode): void {
    for (const edit of edits.filter(edit => this.takes(edit.path)))
      this.#owed.session.adopt({ edit, base: edit, revision, scope, mode }, files => this.#runWritten(files, "session"));
  }

  /** The session wrote `paths`: its record keeps a dropped steer's preimage of them for that write (`OwedEdits.claim`). */
  writing(paths: readonly string[]): void {
    for (const path of paths) this.#owed.session.claim(path);
  }

  /** The catalog read the rules: a check that waited for that reading, as a rule of it had changed, runs now. */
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
      policyFingerprint: rrRunPolicyFingerprint(rules),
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

  /** Checks `written` as one attempt of its record (`OwedEdits.runAttempt`), which owes them again if it ends unrun. */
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
      check = this.#currentCheck(written, owner);
      if (check === undefined) return attempt.disabled();
      await this.#run(check, attempt);
    });
  }

  /** The check of `written` under the rules now; none where the checkout was removed or no rule takes them. */
  #currentCheck(written: readonly Gathered[], owner: AuditOwner): LocalCheck | undefined {
    if (checkoutRemoved(this.#host.workspaceRoot)) return undefined;
    const matching = this.#host.rules().filter(rule => isOn(rule) && written.some(file => takes(rule, file.edit.path)));
    if (matching.length === 0) return undefined;
    return this.#begin(written, owner, matching);
  }

  /**
   * Runs `check` in the pool, unless a rule of it changed since the catalog read it: it then waits for the catalog's
   * next reading (`OwedEdits.holds`). A check that waits out its queue deadline keeps its turn there (`#queuedEdit`).
   */
  async #run(check: LocalCheck, attempt: OwedAttempt): Promise<void> {
    if (this.#owed[check.owner].holds(check)) {
      attempt.awaitRules(this.#host.catalogRevision(), { status: "failed", violations: [], failures: [...check.changed] });
      return;
    }
    const outcome = await this.#host.pool.run({
      root: this.#host.workspaceRoot,
      policies: rrRunPolicies(check.rules),
      options: rrRunOptions(check.rules),
      policyFingerprint: rrRunPolicyFingerprint(check.rules),
      inputFiles: check.files.map(file => file.edit.path),
      signal: check.controller.signal,
    }, () => this.#queuedEdit(check, attempt));
    if (outcome.status === "waited") {
      if (!attempt.settled) attempt.unrun([...check.changed, ...rrStoppedFailures(outcome, check.rules)], "waited");
      return;
    }
    await this.#settle(check, attempt, outcome);
  }

  /** The queued check's edit: its deadline records the gap now, and its retry runs at the turn it kept. */
  #queuedEdit(check: LocalCheck, attempt: OwedAttempt): RrLocalEdit {
    return {
      owner: this.#owed[check.owner],
      // A check's files come from one write or one attempt, so they share one mode.
      mode: check.files[0]!.mode,
      expired: waited => attempt.expired([...check.changed, ...rrStoppedFailures(waited, check.rules)]),
    };
  }

  #estimatedWallMs(edits?: readonly CodeRuleEdit[]): number {
    if (edits === undefined || edits.length === 0) return this.#lastWallMs;
    const active = this.#host.rules().filter(isOn);
    const matching = active.filter(rule => edits.some(edit => takes(rule, edit.path)));
    if (matching.length === 0) return Infinity;
    const exact = this.#host.pool.measuredWallMs?.(rrRunPolicies(matching), rrRunOptions(matching), rrRunPolicyFingerprint(matching));
    if (exact !== undefined) return exact;
    if (sameLanguageGroups(matching, active)) {
      const warmed = this.#host.pool.measuredWallMs?.(rrRunPolicies(active), rrRunOptions(active), rrRunPolicyFingerprint(active));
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

  #begin(files: readonly Gathered[], owner: AuditOwner, matching: readonly RerailRuleEntry[]): LocalCheck {
    const { rules, failures } = unchangedRules(matching);
    const check: LocalCheck = {
      files,
      owner,
      rules,
      changed: failures,
      finish: this.#finishAudit(files, owner, rules),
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
    this.#unrun(check, attempt, outcome);
  }

  /** A budget kill is final (decision 0781 section 5); a check that waited or failed is checked again. */
  #unrun(check: LocalCheck, attempt: OwedAttempt, outcome: Exclude<RrLocalOutcome, { status: "left" | "completed" }>): void {
    const failures = [...check.changed, ...rrStoppedFailures(outcome, check.rules)];
    attempt.unrun(failures, outcome.status === "killed" ? "stop" : outcome.status);
  }

  async #report(check: LocalCheck, attempt: OwedAttempt, current: Gathered[], outcome: Extract<RrLocalOutcome, { status: "completed" }>): Promise<void> {
    this.#lastWallMs = outcome.wallMs;
    const reported = current.filter(file => asWritten(this.#host.workspaceRoot, file));
    const found = rrViolations(outcome.findings, check.rules, path => !insideAny(this.#host.nestedCheckouts(), path));
    const violations = reported.flatMap(file => editViolations(reportScope(file), file.edit, found, file.base, file.diskText));
    const steering = check.owner === "session" ? steeringFiles(reported, violations) : [];
    const reportedPaths = new Set(reported.map(file => file.edit.path));
    const failures = [
      ...check.changed,
      ...rrRunFailures(outcome.failures, check.rules),
      ...rrSourceGapFailures(outcome.sourceGaps, path => reportedPaths.has(path)),
    ];
    const status = current.length === 0 ? "superseded" : failures.some(item => !isCoverageGap(item) && !isSourceGap(item)) ? "failed" : "completed";
    attempt.complete(
      { status, violations, failures },
      {
        forget: reported.filter(file => !steering.includes(file)),
        defer: current.filter(file => !reported.includes(file)),
      },
    );
    if (steering.length > 0) await this.#steer(check, steering, violations);
  }

  /** The steering findings of `steering`, one background steer per revision; delivery outcomes feed `OwedEdits`. */
  async #steer(check: LocalCheck, steering: readonly Gathered[], violations: readonly CodeRuleViolation[]): Promise<void> {
    const sourceOf = steerSourceOf(check.rules.map(rule => rule.provenance));
    const delivery = await steerByRevision(this.#host.steerTarget, steering, violations, { sourceOf, lane: LOCAL_LANE });
    this.#owed[check.owner].sent(steering, delivery, files => this.#runWritten(files, check.owner));
  }

  /** Starts `files`' audit now and returns what records its end. */
  #finishAudit(files: readonly Gathered[], owner: AuditOwner, rules: readonly RerailRuleEntry[]): (result: AuditResult) => void {
    const id = this.#startAudit(files, owner, rules);
    return result => {
      if (id !== undefined) this.#record(() => this.#host.audits.finish(id, result));
    };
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
    const finish = check.finish;
    check.finish = undefined;
    finish?.(result);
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
