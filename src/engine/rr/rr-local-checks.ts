/**
 * A session's edits of one checkout checked by its file-local `.rerail` rules (`rule.fileLocal === true`) in the fast
 * lane (`rr-local-pool.ts`): each check runs only the active file-local rules that take the edited file(s) over
 * `inputFiles: [editedPaths]`, with zero whole-checkout warmup, zero `PROCESS_SLOTS` serialization, and zero
 * `rr-over-budget` lockout from cross-file packs.
 *
 * Unlike `RerailEditChecks` (which checks the whole checkout), if a file changed on disk before or during a local
 * check (`!asWritten`), it keeps the oldest unreported preimage (`#bases`) so the newer edit's check reports the
 * combined lines — never spawning an uncached whole-checkout `rr-edit-runs` fallback.
 */
import { type AuditFailure, type AuditMode, type AuditOwner, type AuditRecorder, type AuditResult, type AuditScope, isCoverageGap } from "../audit/audit.js";
import { steers } from "../catalog/rule-mode.js";
import type { CodeRuleEdit, CodeRuleViolation } from "../code-rule/code-rule.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import { editViolations, type ReportBase } from "../code-rule/edit-findings/generated-lines.js";
import { deliverSteer, steerSourceOf, type SteerTarget } from "../code-rule/edit-findings/steer-publication.js";
import { asWritten, reportScope, type Gathered } from "./rr-edit-runs.js";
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
  readonly attempt: number;
}

/** Maximum automatic retries for transient worker failures or non-aborted kills without another write. */
const MAX_TRANSIENT_RETRIES = 1;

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

export class RerailLocalChecks {
  readonly #host: RerailLocalChecksHost;
  /** Per file (session edits only), the preimage of the oldest edit whose generated lines no local check has reported yet. */
  readonly #bases = new Map<string, ReportBase>();
  /** Per file (session edits only), the preimage of the last queued steering check, retained until delivered or superseded cleanly. */
  readonly #published = new Map<string, { readonly base: ReportBase; readonly revision: number }>();
  /** Per file (session edits only), the revision of the newest local check: an older check reports nothing for it. */
  readonly #newest = new Map<string, number>();
  /** Per file (repository edits only), the revision of the newest local check. */
  readonly #repoNewest = new Map<string, number>();
  /** Per file (session edits only), edits skipped because disk differed (`!asWritten`), retried on `turnEnded()`. */
  readonly #deferred = new Map<string, Gathered>();
  /** Checks still active or waiting in queue for retry. */
  readonly #open = new Set<LocalCheck>();
  /** How long the last completed check's run took here; fallback when `quickWithin` is called without specific edits. */
  #lastWallMs = Infinity;
  #closed = false;

  constructor(host: RerailLocalChecksHost) {
    this.#host = host;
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
   * oldest preimage in `#bases` and stay deferred for retry on `turnEnded()` or the session's next write; repository
   * edits never read, clear, or supersede session tracking.
   */
  async check(edits: readonly CodeRuleEdit[], revision: number, scope: AuditScope, mode: AuditMode, owner: AuditOwner = "session"): Promise<void> {
    if (this.#closed) return;
    this.#recordUnread(edits.filter(edit => edit.readError !== undefined), { revision, scope, mode }, owner);
    const files = edits.filter(edit => edit.readError === undefined).map(edit => this.#gathered(edit, revision, scope, mode, owner));
    await this.#checkDisk(files, owner, 0);
  }

  /**
   * Retries any session edits that were deferred because disk differed (`!asWritten`) and now match disk again;
   * returns the check promise when any run started so `settleUnwaited` waits for it at turn end.
   */
  turnEnded(): Promise<void> | undefined {
    if (this.#closed || this.#deferred.size === 0) return undefined;
    const ready = [...this.#deferred.values()].filter(
      file => this.#newest.get(file.edit.path) === file.revision && asWritten(this.#host.workspaceRoot, file),
    );
    if (ready.length === 0) return undefined;
    for (const file of ready) this.#deferred.delete(file.edit.path);
    return this.#runWritten(ready, "session", 0);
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
    this.#bases.clear();
    this.#published.clear();
    this.#deferred.clear();
    for (const check of [...this.#open]) {
      check.controller.abort();
      this.#finish(check, { status: "interrupted" });
    }
  }

  /** At dispatch or retry time, re-check disk text so mismatched session edits stay deferred to `turnEnded`. */
  async #checkDisk(files: readonly Gathered[], owner: AuditOwner, attempt: number): Promise<void> {
    if (this.#closed || files.length === 0) return;
    const written = files.filter(file => asWritten(this.#host.workspaceRoot, file));
    if (owner === "session") {
      for (const file of files) {
        if (!written.includes(file)) this.#deferred.set(file.edit.path, file);
      }
    }
    if (written.length > 0) await this.#runWritten(written, owner, attempt);
  }

  async #runWritten(written: readonly Gathered[], owner: AuditOwner, attempt: number): Promise<void> {
    if (checkoutRemoved(this.#host.workspaceRoot)) {
      if (owner === "session") {
        for (const file of written) {
          this.#bases.delete(file.edit.path);
          this.#published.delete(file.edit.path);
          this.#deferred.delete(file.edit.path);
        }
      }
      return;
    }
    const matching = this.#host.rules().filter(rule => isOn(rule) && written.some(file => takes(rule, file.edit.path)));
    if (matching.length === 0) return;
    const check = this.#begin(written, owner, matching, attempt);
    if (check.rules.length === 0) return this.#finish(check, { status: "failed", violations: [], failures: [...check.changed] });
    const outcome = await this.#host.pool.run({
      root: this.#host.workspaceRoot,
      policies: rrRunPolicies(check.rules),
      options: rrRunOptions(check.rules),
      inputFiles: written.map(file => file.edit.path),
      signal: check.controller.signal,
    }, () => this.#queuedEdit(check));
    await this.#settle(check, outcome);
  }

  #queuedEdit(check: LocalCheck): RrLocalEdit {
    const owner = check.owner === "session" ? this.#newest : this.#repoNewest;
    const current = (): Gathered[] => check.files.filter(file => owner.get(file.edit.path) === file.revision);
    return {
      owner,
      catalogRevision: this.#host.catalogRevision(),
      expired: waited => {
        this.#endAudit(check, {
          status: current().length === 0 ? "superseded" : "failed",
          violations: [],
          failures: [...check.changed, ...rrStoppedFailures(waited, check.rules)],
        });
        return () => {
          this.#open.delete(check);
          return this.#checkDisk(current(), check.owner, check.attempt);
        };
      },
    };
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
    const check = this.#begin(files, owner, matching, 0);
    const failures = edits.map(edit => ({ clauseId: "source", code: "source-incomplete" as const, message: edit.readError!, path: edit.path, stage: "read" as const }));
    this.#finish(check, { status: "failed", violations: [], failures });
  }

  #gathered(edit: CodeRuleEdit, revision: number, scope: AuditScope, mode: AuditMode, owner: AuditOwner): Gathered {
    if (owner !== "session") {
      this.#repoNewest.set(edit.path, revision);
      return { edit, base: edit, revision, scope, mode };
    }
    let base = this.#bases.get(edit.path);
    if (base === undefined) {
      const published = this.#published.get(edit.path);
      base = published !== undefined && this.#wasDropped(edit.path, published.revision) ? published.base : edit;
      this.#published.delete(edit.path);
    }
    this.#bases.set(edit.path, base);
    this.#newest.set(edit.path, revision);
    this.#deferred.delete(edit.path);
    return { edit, base, revision, scope, mode };
  }

  #wasDropped(path: string, revision: number): boolean {
    const { delivery, sessionId, presentPath } = this.#host.steerTarget;
    const presented = presentPath(path);
    if (delivery.wasUndelivered !== undefined) return delivery.wasUndelivered(sessionId, presented, revision, "rr-local");
    return delivery.undelivered?.(sessionId, presented) ?? false;
  }

  #begin(files: readonly Gathered[], owner: AuditOwner, matching: readonly RerailRuleEntry[], attempt: number): LocalCheck {
    const { rules, failures } = unchangedRules(matching);
    const check: LocalCheck = {
      files,
      owner,
      rules,
      changed: failures,
      auditId: this.#startAudit(files, owner, rules),
      controller: new AbortController(),
      attempt,
    };
    this.#open.add(check);
    return check;
  }

  async #settle(check: LocalCheck, outcome: RrLocalOutcome): Promise<void> {
    if (this.#closed) return;
    const newest = check.owner === "session" ? this.#newest : this.#repoNewest;
    const current = check.files.filter(file => newest.get(file.edit.path) === file.revision);
    if (leftRun(outcome)) {
      this.#finish(check, { status: current.length === 0 ? "superseded" : "interrupted" });
      return;
    }
    if (outcome.status !== "completed") {
      if (checkoutRemoved(this.#host.workspaceRoot)) {
        if (check.owner === "session") {
          for (const file of current) {
            this.#bases.delete(file.edit.path);
            this.#published.delete(file.edit.path);
            this.#deferred.delete(file.edit.path);
          }
        }
        this.#finish(check, removedCheckoutResult(this.#host.workspaceRoot));
        return;
      }
      const failures = [...check.changed, ...rrStoppedFailures(outcome, check.rules)];
      const gap = outcome.status === "waited" || (outcome.status === "killed" && outcome.reason !== "aborted");
      const status = current.length === 0 ? "superseded" : gap && failures.every(isCoverageGap) ? "completed" : "failed";
      this.#finish(check, { status, violations: [], failures });
      const retryable = outcome.status === "failed" || outcome.status === "waited" || (outcome.status === "killed" && outcome.reason !== "aborted");
      if (retryable && current.length > 0 && check.attempt < MAX_TRANSIENT_RETRIES) {
        await this.#checkDisk(current, check.owner, check.attempt + 1);
      }
      return;
    }
    this.#lastWallMs = outcome.wallMs;
    const reported = current.filter(file => asWritten(this.#host.workspaceRoot, file));
    const found = rrViolations(outcome.findings, check.rules, path => !insideAny(this.#host.nestedCheckouts(), path));
    const violations = reported.flatMap(file => editViolations(reportScope(file), file.edit, found, file.base));
    const failures = [...check.changed, ...rrRunFailures(outcome.failures, check.rules)];
    const status = current.length === 0 ? "superseded" : failures.length > 0 ? "failed" : "completed";
    this.#finish(check, { status, violations, failures });

    const steering = reported.filter(file => file.mode === "steer");
    const logged = new Set(reported.filter(file => file.mode !== "steer").map(file => file.edit.path));
    const steeredPaths = new Set(
      check.owner === "session" && steering.length > 0
        ? violations.filter(v => v.path !== undefined && !logged.has(v.path) && steers(v.mode)).map(v => v.path!)
        : [],
    );
    if (check.owner === "session") {
      for (const file of reported) {
        this.#deferred.delete(file.edit.path);
        if (!steeredPaths.has(file.edit.path)) {
          this.#bases.delete(file.edit.path);
          this.#published.delete(file.edit.path);
        }
      }
      for (const file of current) {
        if (!reported.includes(file)) this.#deferred.set(file.edit.path, file);
      }
    }

    const deliveries = await this.#steer(check, reported, violations);
    if (check.owner === "session" && !this.#closed) {
      for (const file of steering) {
        if (!steeredPaths.has(file.edit.path)) continue;
        if (this.#newest.get(file.edit.path) !== file.revision) continue;
        if (deliveries.get(file.revision) === "queued") {
          this.#published.set(file.edit.path, { base: file.base, revision: file.revision });
          this.#bases.delete(file.edit.path);
        }
      }
    }
  }

  async #steer(
    check: LocalCheck,
    files: readonly Gathered[],
    violations: readonly CodeRuleViolation[],
  ): Promise<Map<number, "queued" | "discarded" | "none" | "failed">> {
    const outcomes = new Map<number, "queued" | "discarded" | "none" | "failed">();
    const steering = files.filter(file => file.mode === "steer");
    const logged = new Set(files.filter(file => file.mode !== "steer").map(file => file.edit.path));
    const steered = violations.filter(violation => violation.path !== undefined && !logged.has(violation.path) && steers(violation.mode));
    if (check.owner !== "session" || steering.length === 0 || steered.length === 0) return outcomes;
    const sourceOf = steerSourceOf(check.rules.map(rule => rule.provenance));
    const byRevision = new Map<number, Gathered[]>();
    for (const file of steering) {
      if (!steered.some(v => v.path === file.edit.path)) continue;
      const group = byRevision.get(file.revision) ?? [];
      group.push(file);
      byRevision.set(file.revision, group);
    }
    for (const [revision, group] of [...byRevision.entries()].sort(([a], [b]) => a - b)) {
      const groupPaths = new Set(group.map(file => file.edit.path));
      const groupViolations = steered.filter(v => v.path !== undefined && groupPaths.has(v.path));
      if (groupViolations.length === 0) continue;
      const request = {
        revision,
        sourceScope: group.map(file => file.edit.path),
        violations: groupViolations,
        trigger: { kind: "edit" } as const,
        sourceOf,
        generatedEdit: true,
        lane: "rr-local",
      };
      try {
        outcomes.set(revision, await deliverSteer(this.#host.steerTarget, request));
      } catch (error: unknown) {
        process.stderr.write(`rerail: a .rerail steer was not delivered: ${error instanceof Error ? error.message : String(error)}\n`);
        outcomes.set(revision, "failed");
      }
    }
    return outcomes;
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

  /** Expiry ends the audit while leaving the queue entry abortable until its retry turn or close. */
  #endAudit(check: LocalCheck, result: AuditResult): void {
    const auditId = check.auditId;
    check.auditId = undefined;
    if (auditId !== undefined) this.#record(() => this.#host.audits.finish(auditId, result));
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
