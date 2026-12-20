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
import { defaultRerailHome } from "../storage/rerail-home.js";
import { checkGroups, localGroups, localProgram, pendingPreparation, prepareLocalProgram, useProgram, wholePackGroup } from "./programs/rr-pack-program.js";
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
  readonly changed: AuditFailure[];
  readonly auditId: string | undefined;
  readonly controller: AbortController;
}

/** How much sooner than a boundary's wait the last check must have ended for the next to be waited for (as `rr-checkout-session.ts`). */
export const QUICK_MARGIN_MS = 150;

/** Whether `rule` is active in at least one folder of the checkout. */
function isOn(rule: RerailRuleEntry): boolean {
  return rule.placement.some(entry => entry.mode !== null);
}

/**
 * The programs a checkout's sessions run its file-local rules in (`localGroups`), of those of `rules` on in some folder
 * whose files are unchanged: a session's opening asks the store for each one's key, so set-up and calibration prepare
 * the packs' ones from this too (`prepareCheckoutPrograms`), and the two cannot ask for different keys.
 */
export function activeLocalGroups(rules: readonly RerailRuleEntry[]): RerailRuleEntry[][] {
  return localGroups(unchangedRules(rules.filter(rule => rule.fileLocal === true && isOn(rule))).rules);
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

/** One audit and steer even when another pack fails. Attribute a stopped group only to its matching rules. */
function combined(check: LocalCheck, groups: readonly RerailRuleEntry[][], outcomes: RrLocalOutcome[]): RrLocalOutcome {
  if (outcomes.length === 1) return outcomes[0]!;
  const result: Extract<RrLocalOutcome, { status: "completed" }> = {
    status: "completed", findings: [], failures: [], files: check.files.length, wallMs: 0, peakRssBytes: 0,
  };
  for (const [index, outcome] of outcomes.entries()) {
    if (leftRun(outcome)) return outcome;
    if (outcome.status !== "completed") {
      check.changed.push(...rrStoppedFailures(outcome, groups[index]!.filter(rule => check.rules.includes(rule))));
      continue;
    }
    result.findings.push(...outcome.findings);
    result.failures.push(...outcome.failures);
    result.wallMs += outcome.wallMs;
    result.peakRssBytes += outcome.peakRssBytes;
  }
  return result;
}

export class RerailLocalChecks {
  readonly #host: RerailLocalChecksHost;
  /** Per file (session edits only), the preimage of the oldest edit whose generated lines no local check has reported yet. */
  readonly #bases = new Map<string, ReportBase>();
  /** Per file (session edits only), the revision of the newest local check: an older check reports nothing for it. */
  readonly #newest = new Map<string, number>();
  /** Per file (repository edits only), the revision of the newest local check. */
  readonly #repoNewest = new Map<string, number>();
  /** Per file (session edits only), edits skipped because disk differed (`!asWritten`), retried on `turnEnded()`. */
  readonly #deferred = new Map<string, Gathered>();
  /** Checks whose audit was started and not yet recorded as ended. */
  readonly #open = new Set<LocalCheck>();
  /** For each edit waiting for its programs' builds before its check begins, the call that records it as interrupted. */
  // not checkout-keyed: this session's edits of its one checkout, each gone when its wait ends or `close()` runs.
  readonly #waiting = new Set<() => void>();
  /** How long the last completed check's run took here; fallback when `quickWithin` is called without specific edits. */
  #lastWallMs = Infinity;
  #closed = false;
  /** The stored programs the last warm-up asked for: each image stays while this checkout's session is open. */
  #programs: (() => void)[] = [];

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
    const written = files.filter(file => asWritten(this.#host.workspaceRoot, file));
    if (owner === "session") {
      for (const file of files) {
        if (!written.includes(file)) this.#deferred.set(file.edit.path, file);
      }
    }
    if (written.length === 0) return;
    await this.#runWritten(written, owner);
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
    return this.#runWritten(ready, "session");
  }

  /**
   * Primes and measures the checkout's active file-local rule set in the shared pool (`RrLocalPool.warm`): deduplicated
   * across sessions and checkouts, reading no files, and never queuing behind busy workers.
   */
  warm(): Promise<void> {
    if (this.#closed || checkoutRemoved(this.#host.workspaceRoot)) return Promise.resolve();
    const groups = activeLocalGroups(this.#host.rules());
    this.#releasePrograms();
    return Promise.all(groups.map(group => this.#warmGroup(group))).then(() => undefined);
  }

  #releasePrograms(): void {
    for (const release of this.#programs.splice(0)) release();
  }

  async #warmGroup(group: readonly RerailRuleEntry[]): Promise<void> {
    const program = localProgram(group);
    if (wholePackGroup(group)) {
      const home = defaultRerailHome();
      this.#programs.push(useProgram(home, program));
      // On a miss the worker taking the edit prepares its own copy, never a different idle worker.
      if (!await prepareLocalProgram(home, program)) return;
    }
    if (!this.#closed) await this.#host.pool.warm({ root: this.#host.workspaceRoot, ...program, prepared: wholePackGroup(group) });
  }

  /**
   * Ends all open local checks, and those of edits still waiting for a build, immediately as `interrupted` while the
   * audit store is still open.
   */
  close(): void {
    this.#closed = true;
    this.#releasePrograms();
    this.#bases.clear();
    this.#deferred.clear();
    for (const interrupt of this.#waiting) interrupt();
    this.#waiting.clear();
    for (const check of [...this.#open]) {
      check.controller.abort();
      this.#finish(check, { status: "interrupted" });
    }
  }

  async #runWritten(written: readonly Gathered[], owner: AuditOwner): Promise<void> {
    if (checkoutRemoved(this.#host.workspaceRoot)) {
      if (owner === "session") {
        for (const file of written) {
          this.#bases.delete(file.edit.path);
          this.#deferred.delete(file.edit.path);
        }
      }
      return;
    }
    const active = this.#host.rules().filter(isOn);
    const matching = active.filter(rule => written.some(file => takes(rule, file.edit.path)));
    if (matching.length === 0) return;
    await this.#checkPrepared(written, owner, active, matching);
  }

  /**
   * Checks `written` against the groups of `matching` once their stored programs are prepared. When the session closes
   * while it waits, `close()` records the check as interrupted, as it does a check that began, and nothing runs.
   */
  async #checkPrepared(written: readonly Gathered[], owner: AuditOwner, active: readonly RerailRuleEntry[], matching: readonly RerailRuleEntry[]): Promise<void> {
    const groups = localGroups(active, matching);
    const builds = groups.flatMap(group => pendingPreparation(defaultRerailHome(), localProgram(group)) ?? []);
    const interrupt = () => this.#finish(this.#begin(written, owner, unchangedRules(matching)), { status: "interrupted" });
    if (builds.length > 0 && !await this.#waitForBuilds(builds, interrupt)) return;
    // Check the file digests after any wait, including policies present only to keep a batch stable.
    const verified = unchangedRules(groups.flat());
    const valid = new Set(verified.rules);
    const selected = new Set(matching.map(rule => rule.id));
    const check = this.#begin(written, owner, {
      rules: matching.filter(rule => valid.has(rule)), failures: verified.failures.filter(failure => selected.has(failure.ruleId!)),
    });
    if (check.rules.length === 0) return this.#finish(check, { status: "failed", violations: [], failures: check.changed });
    const ready = groups.flatMap(group => checkGroups(defaultRerailHome(), group.filter(rule => valid.has(rule))))
      .filter(({ rules }) => rules.some(rule => selected.has(rule.id)));
    const outcomes = await Promise.all(ready.map(({ rules, key }) => this.#runGroup(check, rules, key)));
    await this.#settle(check, combined(check, ready.map(part => part.rules), outcomes));
  }

  /** Waits for `builds` with `interrupt` where `close()` finds it; whether the session is still open after. */
  async #waitForBuilds(builds: readonly Promise<boolean>[], interrupt: () => void): Promise<boolean> {
    this.#waiting.add(interrupt);
    try {
      await Promise.all(builds);
    } finally {
      this.#waiting.delete(interrupt);
    }
    return !this.#closed;
  }

  async #runGroup(check: LocalCheck, rules: readonly RerailRuleEntry[], programKey: string | null | undefined): Promise<RrLocalOutcome> {
    const outcome = await this.#host.pool.run({
      root: this.#host.workspaceRoot, programKey,
      ...localProgram(rules),
      inputFiles: check.files.map(file => file.edit.path),
      signal: check.controller.signal,
    });
    if (outcome.status !== "completed" || outcome.failures.length === 0) return outcome;
    const outside = new Set(rrRunPolicies(rules.filter(rule => !check.rules.includes(rule))));
    return { ...outcome, failures: outcome.failures.filter(failure => failure.policy === null || !outside.has(failure.policy)) };
  }

  /**
   * The measured times of the groups `matching` runs in, added up as if they ran one after another, as one run of
   * them did before groups; unknown while a group has none.
   */
  #groupWallMs(active: readonly RerailRuleEntry[], matching: readonly RerailRuleEntry[]): number | undefined {
    const groups = localGroups(active, matching).flatMap(group => checkGroups(defaultRerailHome(), group));
    const times = groups.filter(({ rules }) => rules.some(rule => matching.includes(rule)))
      .map(({ rules }) => this.#host.pool.measuredWallMs?.(rrRunPolicies(rules), rrRunOptions(rules)));
    return times.every((time): time is number => time !== undefined) ? times.reduce((sum, time) => sum + time, 0) : undefined;
  }

  #estimatedWallMs(edits?: readonly CodeRuleEdit[]): number {
    if (edits === undefined || edits.length === 0) return this.#lastWallMs;
    const active = this.#host.rules().filter(isOn);
    const matching = active.filter(rule => edits.some(edit => takes(rule, edit.path)));
    if (matching.length === 0) return Infinity;
    const exact = this.#groupWallMs(active, matching);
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
    const check = this.#begin(files, owner, unchangedRules(matching));
    const failures = edits.map(edit => ({ clauseId: "source", code: "source-incomplete" as const, message: edit.readError!, path: edit.path, stage: "read" as const }));
    this.#finish(check, { status: "failed", violations: [], failures });
  }

  #gathered(edit: CodeRuleEdit, revision: number, scope: AuditScope, mode: AuditMode, owner: AuditOwner): Gathered {
    if (owner !== "session") {
      this.#repoNewest.set(edit.path, revision);
      return { edit, base: edit, revision, scope, mode };
    }
    const base = this.#bases.get(edit.path) ?? edit;
    this.#bases.set(edit.path, base);
    this.#newest.set(edit.path, revision);
    this.#deferred.delete(edit.path);
    return { edit, base, revision, scope, mode };
  }

  #begin(files: readonly Gathered[], owner: AuditOwner, { rules, failures }: ReturnType<typeof unchangedRules<RerailRuleEntry>>): LocalCheck {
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
      return;
    }
    if (outcome.status !== "completed") {
      if (checkoutRemoved(this.#host.workspaceRoot)) {
        if (check.owner === "session") {
          for (const file of current) {
            this.#bases.delete(file.edit.path);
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
      return;
    }
    this.#lastWallMs = outcome.wallMs;
    const reported = current.filter(file => asWritten(this.#host.workspaceRoot, file));
    if (check.owner === "session") {
      for (const file of reported) {
        this.#bases.delete(file.edit.path);
        this.#deferred.delete(file.edit.path);
      }
      for (const file of current) {
        if (!reported.includes(file)) this.#deferred.set(file.edit.path, file);
      }
    }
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
