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
import type { CodeRuleEdit, CodeRuleViolation } from "../code-rule/code-rule.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import { editViolations, type ReportBase } from "../code-rule/edit-findings/generated-lines.js";
import { deliverSteer, steerSourceOf, type SteerTarget } from "../code-rule/edit-findings/steer-publication.js";
import { asWritten, reportScope, type Gathered } from "./rr-edit-runs.js";
import type { RrLocalOutcome, RrLocalPool } from "./rr-local-pool.js";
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
  readonly auditId: string | undefined;
  readonly controller: AbortController;
}

/** How much sooner than a boundary's wait the last check must have ended for the next to be waited for (as `rr-checkout-session.ts`). */
const QUICK_MARGIN_MS = 150;

/** Whether `rule` is active in at least one folder of the checkout. */
function isOn(rule: RerailRuleEntry): boolean {
  return rule.placement.some(entry => entry.mode !== null);
}

export class RerailLocalChecks {
  readonly #host: RerailLocalChecksHost;
  /** Per file, the preimage of its oldest edit whose generated lines no local check has reported yet. */
  readonly #bases = new Map<string, ReportBase>();
  /** Per file, the revision of its newest local check: an older check reports nothing for it. */
  readonly #newest = new Map<string, number>();
  /** Checks whose audit was started and not yet recorded as ended. */
  readonly #open = new Set<LocalCheck>();
  /** In-flight warm/measurement runs started by `warm()`, aborted on re-warm or `close()`. */
  readonly #warming = new Set<AbortController>();
  /** How long the last completed check's run took; unknown (infinite) before the first, which is never quick. */
  #lastWallMs = Infinity;
  #closed = false;

  constructor(host: RerailLocalChecksHost) {
    this.#host = host;
  }

  /**
   * Whether a boundary that waits `waitMs` may wait for a check here: the last completed check ended within it,
   * `QUICK_MARGIN_MS` to spare, as `CheckoutRrSession.quickWithin` asks of the cross-file lane. A check a boundary
   * waits for that runs past the wait would make the session's later boundaries answer without waiting for any edit's
   * check (decision 0727 §5), so a check not known to be quick goes on unwaited and the turn's end waits for it.
   */
  quickWithin(waitMs: number): boolean {
    return this.#lastWallMs + QUICK_MARGIN_MS <= waitMs;
  }

  /** Whether any active file-local `.rerail` rule takes `path` (relative to the checkout). */
  takes(path: string): boolean {
    return this.#host.rules().some(rule => isOn(rule) && takes(rule, path));
  }

  /**
   * Checks `edits` (each taken by some file-local rule) via `inputFiles` on the fast-lane pool; resolves once the
   * check is recorded and any steer is delivered.
   */
  async check(edits: readonly CodeRuleEdit[], revision: number, scope: AuditScope, mode: AuditMode, owner: AuditOwner = "session"): Promise<void> {
    if (this.#closed) return;
    this.#recordUnread(edits.filter(edit => edit.readError !== undefined), { revision, scope, mode }, owner);
    const files = edits.filter(edit => edit.readError === undefined).map(edit => this.#gathered(edit, revision, scope, mode));
    const written = files.filter(file => asWritten(this.#host.workspaceRoot, file));
    if (written.length === 0) return;
    if (checkoutRemoved(this.#host.workspaceRoot)) {
      for (const file of written) this.#bases.delete(file.edit.path);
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

  /**
   * Primes a local worker with the checkout's active file-local rules (`inputFiles: []`, reading no files) and runs a
   * second empty-input pass to measure the warm fixed cost per check (`#lastWallMs`), matching decision 0792 for the
   * cross-file lane so the first edit's `quickWithin` is known once `open()` (or `rulesChanged()`) completes. Resets
   * `#lastWallMs` first so a newly added slower rule set does not inherit an earlier fast set's timing, and never
   * overwrites a measurement recorded by a real edit check that completed meanwhile.
   */
  async warm(): Promise<void> {
    if (this.#closed || checkoutRemoved(this.#host.workspaceRoot)) return;
    for (const previous of [...this.#warming]) previous.abort();
    this.#lastWallMs = Infinity;
    const { rules } = unchangedRules(this.#host.rules().filter(isOn));
    if (rules.length === 0) return;
    const controller = new AbortController();
    this.#warming.add(controller);
    const request = {
      root: this.#host.workspaceRoot,
      policies: rrRunPolicies(rules),
      options: rrRunOptions(rules),
      inputFiles: [] as readonly string[],
      signal: controller.signal,
    };
    try {
      const cold = await this.#host.pool.run(request);
      if (this.#closed || controller.signal.aborted || cold.status !== "completed" || this.#lastWallMs !== Infinity) return;
      const measured = await this.#host.pool.run(request);
      if (this.#closed || controller.signal.aborted || measured.status !== "completed" || this.#lastWallMs !== Infinity) return;
      this.#lastWallMs = measured.wallMs;
    } finally {
      this.#warming.delete(controller);
    }
  }

  /** Ends all open local checks immediately as `interrupted` while the audit store is still open. */
  close(): void {
    this.#closed = true;
    this.#bases.clear();
    for (const controller of [...this.#warming]) controller.abort();
    this.#warming.clear();
    for (const check of [...this.#open]) {
      check.controller.abort();
      this.#finish(check, { status: "interrupted" });
    }
  }

  #recordUnread(edits: readonly CodeRuleEdit[], at: Pick<Gathered, "revision" | "scope" | "mode">, owner: AuditOwner): void {
    if (edits.length === 0) return;
    const files = edits.map(edit => ({ edit, base: edit, ...at }));
    const matching = this.#host.rules().filter(rule => isOn(rule) && files.some(file => takes(rule, file.edit.path)));
    const check = this.#begin(files, owner, matching);
    const failures = edits.map(edit => ({ clauseId: "source", code: "source-incomplete" as const, message: edit.readError!, path: edit.path, stage: "read" as const }));
    this.#finish(check, { status: "failed", violations: [], failures });
  }

  #gathered(edit: CodeRuleEdit, revision: number, scope: AuditScope, mode: AuditMode): Gathered {
    const base = this.#bases.get(edit.path) ?? edit;
    this.#bases.set(edit.path, base);
    this.#newest.set(edit.path, revision);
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
    const current = check.files.filter(file => this.#newest.get(file.edit.path) === file.revision);
    if (leftRun(outcome)) {
      this.#finish(check, { status: current.length === 0 ? "superseded" : "interrupted" });
      return;
    }
    if (outcome.status !== "completed") {
      if (checkoutRemoved(this.#host.workspaceRoot)) {
        for (const file of current) this.#bases.delete(file.edit.path);
        this.#finish(check, removedCheckoutResult(this.#host.workspaceRoot));
        return;
      }
      const failures = [...check.changed, ...rrStoppedFailures(outcome, check.rules)];
      const gap = outcome.status === "waited" || (outcome.status === "killed" && outcome.reason !== "aborted");
      const status = current.length === 0 ? "superseded" : gap && failures.every(isCoverageGap) ? "completed" : "failed";
      this.#finish(check, { status, violations: [], failures });
      return;
    }
    this.#lastWallMs = outcome.wallMs;
    const reported = current.filter(file => asWritten(this.#host.workspaceRoot, file));
    for (const file of reported) this.#bases.delete(file.edit.path);
    const found = rrViolations(outcome.findings, check.rules, path => !insideAny(this.#host.nestedCheckouts(), path));
    const violations = reported.flatMap(file => editViolations(reportScope(file), file.edit, found, file.base));
    const failures = [...check.changed, ...rrRunFailures(outcome.failures, check.rules)];
    const status = current.length === 0 ? "superseded" : failures.length > 0 ? "failed" : "completed";
    this.#finish(check, { status, violations, failures });
    await this.#steer(check, reported, violations);
  }

  async #steer(check: LocalCheck, files: readonly Gathered[], violations: readonly CodeRuleViolation[]): Promise<void> {
    const steering = files.filter(file => file.mode === "steer");
    const logged = new Set(files.filter(file => file.mode !== "steer").map(file => file.edit.path));
    const steered = violations.filter(violation => !logged.has(violation.path!));
    if (check.owner !== "session" || steering.length === 0 || steered.length === 0) return;
    const sourceOf = steerSourceOf(check.rules.map(rule => rule.provenance));
    const revision = Math.max(...steering.map(file => file.revision));
    const request = { revision, sourceScope: steering.map(file => file.edit.path), violations: steered, trigger: { kind: "edit" } as const, sourceOf, generatedEdit: true };
    await deliverSteer(this.#host.steerTarget, request).catch((error: unknown) => {
      process.stderr.write(`rerail: a .rerail steer was not delivered: ${error instanceof Error ? error.message : String(error)}\n`);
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
