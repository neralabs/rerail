/**
 * The file-local pool checks only edited paths. Each check selects whole programs so it can open the stores
 * prepared for this checkout, but only rules that take the edits contribute findings and failures. Local checks
 * need no whole-checkout warmup and do not share `PROCESS_SLOTS` or `rr-over-budget` with cross-file packs.
 *
 * Unlike `RerailEditChecks` (which checks the whole checkout), if a file changed on disk before or during a local
 * check (`!asWritten`), it keeps the oldest unreported preimage (`#bases`) so the newer edit's check reports the
 * combined lines — never spawning an uncached whole-checkout `rr-edit-runs` fallback.
 */
import { type AuditFailure, type AuditMode, type AuditOwner, type AuditRecorder, type AuditResult, type AuditScope, isCoverageGap, isSourceGap } from "../audit/audit.js";
import type { CodeRuleEdit, CodeRuleViolation } from "../code-rule/code-rule.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import { editViolations, type ReportBase } from "../code-rule/edit-findings/generated-lines.js";
import { deliverSteer, steerSourceOf, type SteerTarget } from "../code-rule/edit-findings/steer-publication.js";
import { asWritten, reportScope, type Gathered } from "./rr-edit-runs.js";
import type { RrLocalOutcome, RrLocalPool } from "./rr-local-pool.js";
import { defaultRerailHome } from "../storage/rerail-home.js";
import { buildingOther, buildYields, checkGroups, groupProgram, largeProgram, localGroups, localProgram, prepareLocalProgram, useProgram, waitedFor, type CheckPart, type LocalProgram } from "./programs/rr-pack-program.js";
import { checkoutRemoved, removedCheckoutResult } from "./rr-removed-checkout.js";
import { unchangedRules } from "./rr-rule-files.js";
import { insideAny, takes } from "./rr-rule-scope.js";
import { rrRunOptions, rrRunPolicies, type RrSourceGap } from "./rr-runner.js";
import { leftRun } from "./rr-run-slots.js";
import { rrRunFailures, rrSourceGapFailures, rrStoppedFailures, rrViolations, type RrStopped } from "./rr-violations.js";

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

/** A session's edit as its check takes it. */
interface LocalFile extends Gathered {
  /** Per rule whose part stopped at an earlier check of the file, the preimage its unreported lines start from. */
  readonly owed?: ReadonlyMap<string, ReportBase> | undefined;
}

/** One in-flight file-local check. */
interface LocalCheck {
  readonly files: readonly LocalFile[];
  readonly owner: AuditOwner;
  readonly rules: readonly RerailRuleEntry[];
  readonly changed: AuditFailure[];
  readonly auditId: string | undefined;
  readonly controller: AbortController;
}

/** How much sooner than a boundary's wait the last check must have ended for the next to be waited for (as `rr-checkout-session.ts`). */
export const QUICK_MARGIN_MS = 150;

/** Content fingerprint of `rules`' files and includes so in-place rule edits invalidate pool warm state and cold budgets. */
function rrRunPolicyFingerprint(rules: readonly RerailRuleEntry[]): string {
  return JSON.stringify(rules.map(rule => rule.files.map(file => [file.path, file.sha256])));
}

/** Whether `rule` is active in at least one folder of the checkout. */
function isOn(rule: RerailRuleEntry): boolean {
  return rule.placement.some(entry => entry.mode !== null);
}

/**
 * The programs a checkout's sessions run its file-local rules in (`localGroups`), of those of `rules` on in some folder
 * whose files are unchanged: a session's opening asks the store for each one's key, so set-up and calibration prepare
 * the packs' ones from this too (`prepareRequestedPrograms`), and the two cannot ask for different keys.
 */
export function activeLocalGroups(rules: readonly RerailRuleEntry[]): RerailRuleEntry[][] {
  return localGroups(unchangedRules(rules.filter(rule => rule.fileLocal === true && isOn(rule))).rules);
}

/**
 * One audit and steer even when another pack fails. Attribute a stopped group only to its matching rules: `stopped`,
 * whose lines the file's next check reports.
 */
function combined(check: LocalCheck, groups: readonly RerailRuleEntry[][], outcomes: RrLocalOutcome[]): Settled {
  const stopped: RerailRuleEntry[] = [];
  if (outcomes.length === 1) return { outcome: outcomes[0]!, stopped };
  const result: Extract<RrLocalOutcome, { status: "completed" }> = {
    status: "completed", findings: [], failures: [], files: check.files.length, wallMs: 0, peakRssBytes: 0,
  };
  const gaps = new Map<string, RrSourceGap>();
  for (const [index, outcome] of outcomes.entries()) {
    if (leftRun(outcome)) return { outcome, stopped };
    if (outcome.status !== "completed") {
      const rules = groups[index]!.filter(rule => check.rules.includes(rule));
      check.changed.push(...rrStoppedFailures(outcome, rules));
      stopped.push(...rules);
      continue;
    }
    result.findings.push(...outcome.findings);
    result.failures.push(...outcome.failures);
    keepSourceGaps(gaps, outcome.sourceGaps);
    result.wallMs += outcome.wallMs;
    result.peakRssBytes += outcome.peakRssBytes;
  }
  return { outcome: { ...result, sourceGaps: [...gaps.values()] }, stopped };
}

/** A check's outcome, its parts' as one, and the rules of each part that stopped while another completed. */
interface Settled {
  readonly outcome: RrLocalOutcome;
  readonly stopped: readonly RerailRuleEntry[];
}

/** How a check whose run stopped ends: a gap in its coverage where the run was stopped or waited out, else a failure. */
function stoppedStatus(outcome: RrStopped, failures: readonly AuditFailure[], superseded: boolean): AuditResult["status"] {
  if (superseded) return "superseded";
  const gap = outcome.status === "waited" || (outcome.status === "killed" && outcome.reason !== "aborted");
  return gap && failures.every(isCoverageGap) ? "completed" : "failed";
}

/**
 * `file`'s violations among `found`: those of a rule `file.owed` names in the lines since that rule's own preimage,
 * the others' in the lines since `file.base`.
 */
function fileViolations(file: LocalFile, found: readonly CodeRuleViolation[]): CodeRuleViolation[] {
  const owed = file.owed ?? new Map<string, ReportBase>();
  const reported = new Set(editViolations(reportScope(file), file.edit, found.filter(violation => !owed.has(violation.ruleId)), file.base));
  for (const [ruleId, base] of owed) {
    for (const violation of editViolations(reportScope(file), file.edit, found.filter(item => item.ruleId === ruleId), base)) reported.add(violation);
  }
  return found.filter(violation => reported.has(violation));
}

/**
 * Each file a group could not parse, once across the groups: every group reads the same file, and a read that stopped
 * (`source-incomplete`) stands over one that kept part of it, as an audit's parts keep them (`rr-audit-run.ts`).
 */
function keepSourceGaps(kept: Map<string, RrSourceGap>, gaps: readonly RrSourceGap[] | undefined): void {
  for (const gap of gaps ?? []) {
    if (kept.get(gap.path)?.code !== "source-incomplete") kept.set(gap.path, gap);
  }
}

export class RerailLocalChecks {
  readonly #host: RerailLocalChecksHost;
  /** Per file (session edits only), the preimage of the oldest edit whose generated lines no local check has reported yet. */
  readonly #bases = new Map<string, ReportBase>();
  /** Per file (session edits only), per rule whose part stopped while another reported, the preimage it reports from. */
  // not checkout-keyed: this checkout's file paths, then rule ids; a file's entry goes once a check reports it whole.
  readonly #owed = new Map<string, ReadonlyMap<string, ReportBase>>();
  /** Per file (session edits only), the revision of the newest local check: an older check reports nothing for it. */
  readonly #newest = new Map<string, number>();
  /** Per file (repository edits only), the revision of the newest local check. */
  readonly #repoNewest = new Map<string, number>();
  /** Per file (session edits only), edits skipped because disk differed (`!asWritten`), retried on `turnEnded()`. */
  readonly #deferred = new Map<string, Gathered>();
  /** Checks whose audit was started and not yet recorded as ended. */
  readonly #open = new Set<LocalCheck>();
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
   * check). Each selected program must have a measurement, even when only some rules in it take the edit.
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

  async #warmGroup(group: RerailRuleEntry[]): Promise<void> {
    const program = groupProgram(this.#host.workspaceRoot, group);
    const home = defaultRerailHome();
    this.#programs.push(useProgram(home, program));
    if (!largeProgram(group)) return this.#warmSmall(home, group, program);
    const build = prepareLocalProgram(home, program);
    // The opening waits for the program's build where an edit would (`#waits`): never behind another program's build.
    if (this.#waits(home, group, program)) await this.#waitFor(home, program, build);
    await this.#warmParts(home, group);
  }

  /**
   * A small program warms as main's does: where nothing is stored, its worker compiles it with no key (`checkGroups`).
   * Its build is asked for once the warm-up has ended, failed or not, the session closed or not, so no child compiles
   * it beside the worker and the sessions after open the stored copy.
   */
  async #warmSmall(home: string, group: RerailRuleEntry[], program: LocalProgram): Promise<void> {
    try {
      await this.#warmParts(home, group);
    } finally {
      void prepareLocalProgram(home, program);
    }
  }

  /**
   * Measure every program for the first hook's wait, stored or not, so a quick pack's first edit is waited for in its
   * own hook. A worker given a key that finds no stored copy prepares its own, which the edit then runs in; one given
   * none compiles the program as main's does and holds it for the edits (`RrLocalPool`).
   */
  async #warmParts(home: string, group: RerailRuleEntry[]): Promise<void> {
    for (const { key, rules } of checkGroups(home, group)) {
      if (this.#closed) return;
      const policyFingerprint = rrRunPolicyFingerprint(rules);
      await this.#host.pool.warm({ root: this.#host.workspaceRoot, ...localProgram(rules), policyFingerprint, programKey: key });
    }
  }

  /**
   * Ends all open local checks immediately as `interrupted` while the audit store is still open. A shared build the
   * session asked for goes on: it belongs to the home's line in this process (`prepareLocalProgram`), not to the session.
   */
  close(): void {
    this.#closed = true;
    this.#releasePrograms();
    this.#bases.clear();
    this.#deferred.clear();
    for (const check of [...this.#open]) {
      check.controller.abort();
      this.#finish(check, { status: "interrupted" });
    }
  }

  async #runWritten(written: readonly Gathered[], owner: AuditOwner): Promise<void> {
    if (checkoutRemoved(this.#host.workspaceRoot)) {
      if (owner === "session") this.#forget(written);
      return;
    }
    const active = this.#host.rules().filter(isOn);
    const matching = active.filter(rule => written.some(file => takes(rule, file.edit.path)));
    if (matching.length === 0) return;
    await this.#checkPrepared(written, owner, active, matching);
  }

  /**
   * Each large program's shared build is asked for, and waited for where it is the one running (`#shared`), before a
   * worker opens the program under the file's deadline. A program not stored by then, its worker compiles itself.
   */
  async #checkPrepared(written: readonly Gathered[], owner: AuditOwner, active: readonly RerailRuleEntry[], matching: readonly RerailRuleEntry[]): Promise<void> {
    const groups = localGroups(active, matching);
    // Check the file digests, including policies present only to keep a batch stable.
    const verified = unchangedRules(groups.flat());
    const valid = new Set(verified.rules);
    const selected = new Set(matching.map(rule => rule.id));
    const check = this.#begin(written, owner, {
      rules: matching.filter(rule => valid.has(rule)), failures: verified.failures.filter(failure => selected.has(failure.ruleId!)),
    });
    if (check.rules.length === 0) return this.#finish(check, { status: "failed", violations: [], failures: check.changed });
    const home = defaultRerailHome();
    const programs = groups.map(group => group.filter(rule => valid.has(rule)));
    await Promise.all(programs.map(group => this.#shared(home, group)));
    const ready = programs.flatMap(group => this.#parts(home, group))
      .filter(({ rules }) => rules.some(rule => selected.has(rule.id)));
    const outcomes = await Promise.all(ready.map(({ rules, key }) => this.#runGroup(check, rules, key)));
    await this.#settle(check, combined(check, ready.map(part => part.rules), outcomes));
  }

  #forget(files: readonly Gathered[]): void {
    for (const file of files) {
      this.#bases.delete(file.edit.path);
      this.#deferred.delete(file.edit.path);
    }
  }

  /**
   * The shared build of `group`'s program (`prepareLocalProgram`: joined where it runs, started where the line is
   * empty), for an edit to wait for where it waits (`#waits`). An edit asks for no small program's build: the warm-up's
   * end does (`#warmSmall`), and its worker compiles the program meanwhile, as main's does.
   */
  #shared(home: string, group: readonly RerailRuleEntry[]): Promise<boolean> | undefined {
    if (!largeProgram(group)) return undefined;
    const program = groupProgram(this.#host.workspaceRoot, group);
    const build = prepareLocalProgram(home, program);
    return this.#waits(home, group, program) ? this.#waitFor(home, program, build) : undefined;
  }

  /**
   * Whether an opening or an edit waits for a large `group`'s shared build. Not behind another program's build
   * (`buildingOther`), as the daemon prepares one program at a time: its own build stays in line for later sessions,
   * and its worker prepares a copy now. Nor for one workers hold (`#held`), nor a build whose child gives way
   * (`buildYields`), which its worker beats by preparing its own copy at the daemon's priority.
   */
  #waits(home: string, group: readonly RerailRuleEntry[], program: LocalProgram): boolean {
    return !buildingOther(home, program) && !this.#held(home, group) && !buildYields(home, program);
  }

  /**
   * `build`, which an opening or an edit waits for: its child, not started yet, runs at the daemon's priority
   * (`waitedFor`). A build nobody waits for, a small program's included, gives way to the sessions.
   */
  #waitFor(home: string, program: LocalProgram, build: Promise<boolean>): Promise<boolean> {
    waitedFor(home, program);
    return build;
  }

  /**
   * Whether workers checked files with each part `group`'s program runs in (`#parts`), and so hold it in memory: they
   * serve the edit, as main's do, and the stored program is for a process that has none.
   */
  #held(home: string, group: readonly RerailRuleEntry[]): boolean {
    return this.#parts(home, [...group]).every(({ rules }) => this.#holds(rules));
  }

  /** The parts an edit runs `group`'s program in (`checkGroups`): the halves workers hold, while they hold both. */
  #parts(home: string, group: RerailRuleEntry[]): CheckPart[] {
    return checkGroups(home, group, this.#host.pool.canDivide, rules => this.#holds(rules));
  }

  /** Whether a worker checked files with `rules`' program and so holds it in memory (`RrLocalPool.holds`). */
  #holds(rules: readonly RerailRuleEntry[]): boolean {
    return this.#host.pool.holds?.({ ...localProgram(rules), policyFingerprint: rrRunPolicyFingerprint(rules) }) === true;
  }

  async #runGroup(check: LocalCheck, rules: readonly RerailRuleEntry[], programKey: CheckPart["key"]): Promise<RrLocalOutcome> {
    const outcome = await this.#host.pool.run({
      root: this.#host.workspaceRoot, programKey,
      ...localProgram(rules), policyFingerprint: rrRunPolicyFingerprint(rules),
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
    const groups = localGroups(active, matching).flatMap(group => this.#parts(defaultRerailHome(), group));
    const times = groups.filter(({ rules }) => rules.some(rule => matching.includes(rule)))
      .map(({ rules }) => this.#host.pool.measuredWallMs?.(rrRunPolicies(rules), rrRunOptions(rules), rrRunPolicyFingerprint(rules)));
    return times.every((time): time is number => time !== undefined) ? times.reduce((sum, time) => sum + time, 0) : undefined;
  }

  #estimatedWallMs(edits?: readonly CodeRuleEdit[]): number {
    if (edits === undefined || edits.length === 0) return this.#lastWallMs;
    const active = this.#host.rules().filter(isOn);
    const matching = active.filter(rule => edits.some(edit => takes(rule, edit.path)));
    if (matching.length === 0) return Infinity;
    return this.#groupWallMs(active, matching) ?? Infinity;
  }

  #recordUnread(edits: readonly CodeRuleEdit[], at: Pick<Gathered, "revision" | "scope" | "mode">, owner: AuditOwner): void {
    if (edits.length === 0) return;
    const files = edits.map(edit => ({ edit, base: edit, ...at }));
    const matching = this.#host.rules().filter(rule => isOn(rule) && files.some(file => takes(rule, file.edit.path)));
    const check = this.#begin(files, owner, unchangedRules(matching));
    const failures = edits.map(edit => ({ clauseId: "source", code: "source-incomplete" as const, message: edit.readError!, path: edit.path, stage: "read" as const }));
    this.#finish(check, { status: "failed", violations: [], failures });
  }

  #gathered(edit: CodeRuleEdit, revision: number, scope: AuditScope, mode: AuditMode, owner: AuditOwner): LocalFile {
    if (owner !== "session") {
      this.#repoNewest.set(edit.path, revision);
      return { edit, base: edit, revision, scope, mode };
    }
    const base = this.#bases.get(edit.path) ?? edit;
    this.#bases.set(edit.path, base);
    this.#newest.set(edit.path, revision);
    this.#deferred.delete(edit.path);
    return { edit, base, revision, scope, mode, owed: this.#owed.get(edit.path) };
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

  /**
   * The one place that decides whether `check` checked its edits whole: with a part `stopped`, the completed parts'
   * findings are reported now, and the stopped rules' lines at the file's next check (`#owe`).
   */
  async #settle(check: LocalCheck, { outcome, stopped }: Settled): Promise<void> {
    if (this.#closed) return;
    const newest = check.owner === "session" ? this.#newest : this.#repoNewest;
    const current = check.files.filter(file => newest.get(file.edit.path) === file.revision);
    if (outcome.status !== "completed") return this.#stopped(check, outcome, current);
    if (stopped.length === 0) this.#lastWallMs = outcome.wallMs;
    else if (this.#removedUnder(check, current)) return;
    await this.#report(check, outcome, current, stopped);
  }

  #stopped(check: LocalCheck, outcome: Exclude<RrLocalOutcome, { status: "completed" }>, current: readonly LocalFile[]): void {
    if (leftRun(outcome)) return this.#finish(check, { status: current.length === 0 ? "superseded" : "interrupted" });
    if (this.#removedUnder(check, current)) return;
    const failures = [...check.changed, ...rrStoppedFailures(outcome, check.rules)];
    this.#finish(check, { status: stoppedStatus(outcome, failures, current.length === 0), violations: [], failures });
  }

  /** Whether the checkout was removed under `check`, which then ends as nothing checked, its files' preimages dropped. */
  #removedUnder(check: LocalCheck, current: readonly LocalFile[]): boolean {
    if (!checkoutRemoved(this.#host.workspaceRoot)) return false;
    if (check.owner === "session") this.#forget(current);
    this.#finish(check, removedCheckoutResult(this.#host.workspaceRoot));
    return true;
  }

  async #report(check: LocalCheck, outcome: Extract<RrLocalOutcome, { status: "completed" }>, current: readonly LocalFile[], stopped: readonly RerailRuleEntry[]): Promise<void> {
    const reported = current.filter(file => asWritten(this.#host.workspaceRoot, file));
    if (check.owner === "session") this.#track(current, reported, stopped);
    const found = rrViolations(outcome.findings, check.rules, path => !insideAny(this.#host.nestedCheckouts(), path));
    const violations = reported.flatMap(file => fileViolations(file, found));
    const reportedPaths = new Set(reported.map(file => file.edit.path));
    const failures = [
      ...check.changed,
      ...rrRunFailures(outcome.failures, check.rules),
      ...rrSourceGapFailures(outcome.sourceGaps, path => reportedPaths.has(path)),
    ];
    const status = current.length === 0 ? "superseded" : failures.some(item => !isCoverageGap(item) && !isSourceGap(item)) ? "failed" : "completed";
    this.#finish(check, { status, violations, failures });
    await this.#steer(check, reported, violations);
  }

  #track(current: readonly LocalFile[], reported: readonly LocalFile[], stopped: readonly RerailRuleEntry[]): void {
    this.#forget(reported);
    for (const file of reported) this.#owe(file, stopped);
    for (const file of current) {
      if (!reported.includes(file)) this.#deferred.set(file.edit.path, file);
    }
  }

  /** The `stopped` rules of a check that reported `file` keep the preimage they report from; the other rules owe none. */
  #owe(file: LocalFile, stopped: readonly RerailRuleEntry[]): void {
    const owed = new Map(stopped.map(rule => [rule.id, file.owed?.get(rule.id) ?? file.base] as const));
    if (owed.size === 0) this.#owed.delete(file.edit.path);
    else this.#owed.set(file.edit.path, owed);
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
