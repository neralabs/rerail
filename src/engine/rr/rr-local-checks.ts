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
import { type AuditFailure, type AuditMode, type AuditOwner, type AuditRecorder, type AuditResult, type AuditScope } from "../audit/audit.js";
import { steers } from "../catalog/rule-mode.js";
import type { CodeRuleEdit, CodeRuleViolation } from "../code-rule/code-rule.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import { editViolations, type ReportBase } from "../code-rule/edit-findings/generated-lines.js";
import { deliverSteer, steerSourceOf, type SteerTarget } from "../code-rule/edit-findings/steer-publication.js";
import { asWritten, reportScope, type Gathered } from "./rr-edit-runs.js";
import type { RrLocalOutcome, RrLocalPool } from "./rr-local-pool.js";
import { RerailOwedChecks } from "./rr-owed-checks.js";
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
  /** Shared owner of unrun/owed checks for this checkout session; defaults to a lane-local instance in standalone tests. */
  readonly owed?: RerailOwedChecks | undefined;
}

/** One in-flight file-local check. */
interface LocalCheck {
  readonly files: readonly Gathered[];
  readonly owner: AuditOwner;
  readonly rules: readonly RerailRuleEntry[];
  readonly changed: readonly AuditFailure[];
  readonly auditId: string | undefined;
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

export class RerailLocalChecks {
  readonly #host: RerailLocalChecksHost;
  readonly #owed: RerailOwedChecks;
  readonly #ownsOwed: boolean;
  readonly #unsubWorkerFree: (() => void) | undefined;
  /**
   * Per file (session edits only), the preimage of the oldest edit whose generated lines may not have reached the
   * agent: an unreported/discarded edit (`published: false`) or one whose steer was queued (`published: true`, reused
   * if the runtime reports `undelivered` on the next edit).
   */
  readonly #bases = new Map<string, { base: ReportBase; published: boolean }>();
  /** Per file (session edits only), the revision of the newest local check: an older check reports nothing for it. */
  readonly #newest = new Map<string, number>();
  /** Per file (repository edits only), the revision of the newest local check. */
  readonly #repoNewest = new Map<string, number>();
  /** Checks whose audit was started and not yet recorded as ended. */
  readonly #open = new Set<LocalCheck>();
  /** How long the last completed check's run took here; fallback when `quickWithin` is called without specific edits. */
  #lastWallMs = Infinity;
  #closed = false;

  constructor(host: RerailLocalChecksHost) {
    this.#host = host;
    this.#ownsOwed = host.owed === undefined;
    this.#owed = host.owed ?? new RerailOwedChecks(host.workspaceRoot);
    this.#owed.register("local", {
      isCurrent: (file, owner) => (owner === "session" ? this.#newest : this.#repoNewest).get(file.edit.path) === file.revision,
      canRecheckNow: () => this.#host.pool.hasFreeWorker ?? true,
      mayRetryLater: () => !this.#closed,
      quickAtTurnEnd: files => {
        if (this.#host.pool.hasCapacity === false) return false;
        const edits = files.map(file => file.edit);
        if (this.#host.pool.measuredWallMs === undefined) return this.#lastWallMs + QUICK_MARGIN_MS <= 1_000;
        return this.quickWithin(1_000, edits);
      },
      clearBase: (path, owner) => {
        if (owner === "session") this.#bases.delete(path);
      },
      batchKey: file => {
        const matching = this.#host.rules().filter(rule => isOn(rule) && takes(rule, file.edit.path));
        return `${file.scope}\0${JSON.stringify([rrRunPolicies(matching), rrRunOptions(matching)])}`;
      },
      recheck: (files, owner) => this.#runWritten(files, owner),
    });
    if (this.#ownsOwed) {
      this.#unsubWorkerFree = this.#host.pool.onWorkerFree?.(() => this.#owed.wake("local"));
    }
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
    if (owner === "session") {
      const mismatched = files.filter(file => !written.includes(file));
      if (mismatched.length > 0) this.#owed.owe("local", mismatched, owner, "disk-mismatch");
    }
    if (written.length === 0) return;
    await this.#runWritten(written, owner);
  }

  /**
   * Retries any session edits that were deferred because disk differed (`!asWritten`) and now match disk again;
   * returns the check promise only when it can finish promptly at turn end.
   */
  turnEnded(): Promise<void> | undefined {
    if (this.#closed || !this.#ownsOwed) return undefined;
    return this.#owed.recheckAtTurnEnd();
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
    this.#unsubWorkerFree?.();
    if (this.#ownsOwed) this.#owed.close();
    this.#bases.clear();
    for (const check of [...this.#open]) {
      check.controller.abort();
      this.#finish(check, { status: "interrupted" });
    }
  }

  async #runWritten(written: readonly Gathered[], owner: AuditOwner): Promise<void> {
    if (checkoutRemoved(this.#host.workspaceRoot)) {
      for (const file of written) {
        if (owner === "session") this.#bases.delete(file.edit.path);
        this.#owed.settled("local", file.edit.path, owner, Number.POSITIVE_INFINITY);
      }
      return;
    }
    const matching = this.#host.rules().filter(rule => isOn(rule) && written.some(file => takes(rule, file.edit.path)));
    if (matching.length === 0) return;
    const check = this.#begin(written, owner, matching);
    if (check.rules.length === 0) return this.#finish(check, { status: "failed", violations: [], failures: [...check.changed] });
    const outcome = await this.#host.pool.run({
      root: this.#host.workspaceRoot,
      policies: rrRunPolicies(check.rules),
      options: rrRunOptions(check.rules),
      inputFiles: written.map(file => file.edit.path),
      signal: check.controller.signal,
    });
    await this.#settle(check, outcome);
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

  #gathered(
    edit: CodeRuleEdit,
    revision: number,
    scope: AuditScope,
    mode: AuditMode,
    owner: AuditOwner,
    droppedPaths?: ReadonlySet<string>,
  ): Gathered {
    if (owner !== "session") {
      this.#repoNewest.set(edit.path, revision);
      this.#owed.settled("local", edit.path, owner, revision - 1);
      return { edit, base: edit, revision, scope, mode };
    }
    const dropped = droppedPaths !== undefined
      ? droppedPaths.has(edit.path)
      : (this.#host.steerTarget.delivery.undelivered?.(this.#host.sessionId, this.#host.steerTarget.presentPath(edit.path)) ?? false);
    const outstanding = this.#bases.get(edit.path);
    const base = outstanding !== undefined && (!outstanding.published || dropped) ? outstanding.base : edit;
    this.#bases.set(edit.path, { base, published: false });
    this.#newest.set(edit.path, revision);
    this.#owed.settled("local", edit.path, owner, revision - 1);
    return { edit, base, revision, scope, mode };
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

  async #settle(check: LocalCheck, outcome: RrLocalOutcome): Promise<void> {
    if (this.#closed) return;
    const newest = check.owner === "session" ? this.#newest : this.#repoNewest;
    const current = check.files.filter(file => newest.get(file.edit.path) === file.revision);
    if (leftRun(outcome)) {
      this.#finish(check, { status: current.length === 0 ? "superseded" : "interrupted" });
      if (current.length > 0 && !this.#closed) this.#owed.owe("local", current, check.owner, "aborted");
      return;
    }
    if (outcome.status !== "completed") {
      if (checkoutRemoved(this.#host.workspaceRoot)) {
        for (const file of current) {
          if (check.owner === "session") this.#bases.delete(file.edit.path);
          this.#owed.settled("local", file.edit.path, check.owner, Number.POSITIVE_INFINITY);
        }
        this.#finish(check, removedCheckoutResult(this.#host.workspaceRoot));
        return;
      }
      const failures = [...check.changed, ...rrStoppedFailures(outcome, check.rules)];
      // No lane closes an unrun check (queue expiry, worker kill, or worker failure) as completed: it is owed.
      const status = current.length === 0 ? "superseded" : "failed";
      this.#finish(check, { status, violations: [], failures });
      if (current.length > 0) this.#owed.owe("local", current, check.owner, outcome.status);
      return;
    }
    this.#lastWallMs = outcome.wallMs;
    const reported = current.filter(file => asWritten(this.#host.workspaceRoot, file));
    for (const file of reported) this.#owed.settled("local", file.edit.path, check.owner, file.revision);
    if (check.owner === "session") {
      const mismatched = current.filter(file => !reported.includes(file));
      if (mismatched.length > 0) this.#owed.owe("local", mismatched, check.owner, "disk-mismatch");
    }
    const found = rrViolations(outcome.findings, check.rules, path => !insideAny(this.#host.nestedCheckouts(), path));
    const violations = reported.flatMap(file => editViolations(reportScope(file), file.edit, found, file.base));
    const failures = [...check.changed, ...rrRunFailures(outcome.failures, check.rules)];
    const status = current.length === 0 ? "superseded" : failures.length > 0 ? "failed" : "completed";
    this.#finish(check, { status, violations, failures });
    const steeredPaths = new Set(
      violations.filter(violation => violation.path !== undefined && steers(violation.mode)).map(violation => violation.path!),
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

  async #steer(check: LocalCheck, files: readonly Gathered[], violations: readonly CodeRuleViolation[]): Promise<"queued" | "discarded" | "none"> {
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
    if (check.auditId !== undefined) this.#record(() => this.#host.audits.finish(check.auditId!, result));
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
