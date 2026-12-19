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
import { editViolations, type ReportBase } from "../code-rule/edit-findings/generated-lines.js";
import { steerByRevision, steerDropped, steerSourceOf, type SteerTarget } from "../code-rule/edit-findings/steer-publication.js";
import { asWritten, type OwedAttempt, OwedEdits, type PerRuleBase, reportScope, steeringFiles, type Gathered } from "./rr-edit-runs.js";
import type { RrLocalEdit, RrLocalOutcome, RrLocalPool } from "./rr-local-pool.js";
import { checkoutRemoved, removedCheckoutResult } from "./rr-removed-checkout.js";
import { unchangedRules } from "./rr-rule-files.js";
import { canonicalLocalShards, type LocalRuleShard, matchingShards, type MatchedLocalShard } from "./rr-local-shards.js";
import { compileRuleTakes, insideAny, takes } from "./rr-rule-scope.js";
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
  finish: ((result: AuditResult) => void) | undefined;
  readonly program: Program;
  readonly runRules: readonly RerailRuleEntry[];
  readonly controller: AbortController;
}

/** How much sooner than a boundary's wait the last check must have ended for the next to be waited for (as `rr-checkout-session.ts`). */
export const QUICK_MARGIN_MS = 150;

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

/** Each program settles its own edits. A clean sibling cannot clear a retry or a dropped steer. */
interface Program {
  readonly owner: AuditOwner;
  readonly owed: OwedEdits;
  readonly ids: ReadonlySet<string> | undefined;
  readonly tier: 0 | 1 | undefined;
}

interface SplitLocalCheck {
  readonly waited: Promise<void> | undefined;
  readonly all: Promise<void>;
}

interface RuleView {
  readonly raw: readonly RerailRuleEntry[];
  readonly revision: string;
  readonly active: readonly RerailRuleEntry[];
  readonly shards: readonly LocalRuleShard[] | undefined;
  readonly takes: (path: string) => boolean;
}

type CheckPlan = { view: RuleView; wait: boolean } | { error: unknown };

interface Batch {
  readonly finish: (result: AuditResult) => void;
  readonly matching: readonly RerailRuleEntry[];
  readonly canonical: readonly RerailRuleEntry[];
}

/** Estimate including queue time must fit 430 ms. Allow an admitted check a spike up to 850 ms. */
export const SHARD_QUICK_ADMIT_MS = 580;
export const SHARD_QUICK_CAP_MS = 1_000 - QUICK_MARGIN_MS;

function waitWithin(work: Promise<void>[], capMs: number): Promise<void> {
  return new Promise<void>((resolve, reject) => {
    const timer = setTimeout(resolve, capMs);
    timer.unref();
    void Promise.all(work).then(() => resolve(), reject).finally(() => clearTimeout(timer));
  });
}

function joined(results: readonly AuditResult[]): AuditResult {
  const statuses = new Set(results.map(result => result.status));
  const status = statuses.has("failed") ? "failed" : statuses.has("interrupted") ? "interrupted"
    : statuses.has("completed") ? "completed" : "superseded";
  return { status, violations: results.flatMap(r => r.violations ?? []), failures: results.flatMap(r => r.failures ?? []) };
}

/** After a catalog change, siblings in one program can owe different lines of the same file. */
class MergedBase implements PerRuleBase {
  // Let any surviving line through the disk retry check. Reporting below uses each rule's actual preimage.
  readonly previousText = "";
  readonly inherited = new Map<string, ReportBase>();
  readonly #current: ReportBase;

  constructor(current: ReportBase) {
    this.#current = current;
  }

  forRule(id: string): ReportBase {
    return this.inherited.get(id) ?? this.#current;
  }

  rebased(rebase: (base: ReportBase) => ReportBase): MergedBase {
    const merged = new MergedBase(rebase(this.#current));
    for (const [id, base] of this.inherited) merged.inherited.set(id, rebase(base));
    return merged;
  }
}

function inherit(file: Gathered, prior: Program, base: ReportBase): Gathered {
  if (!prior.ids) return { ...file, base };
  const merged = file.base instanceof MergedBase ? file.base : new MergedBase(file.base);
  for (const id of prior.ids) merged.inherited.set(id, base instanceof MergedBase ? base.forRule(id) : base);
  return { ...file, base: merged };
}

function reportedViolations(file: Gathered, found: readonly CodeRuleViolation[]): CodeRuleViolation[] {
  const { base, edit, diskText } = file;
  const scope = reportScope(file);
  if (!(base instanceof MergedBase)) return editViolations(scope, edit, found, base, diskText);
  const groups = Map.groupBy(found.filter(v => v.path === edit.path), v => base.forRule(v.ruleId));
  return [...groups].flatMap(([before, violations]) => editViolations(scope, edit, violations, before, diskText));
}

function priorityOf(check: LocalCheck): 0 | 1 | 2 | undefined {
  if (check.program.tier === undefined) return undefined;
  return check.owner === "session" && check.files.some(file => file.mode !== "log") ? check.program.tier : 2;
}

export class RerailLocalChecks {
  readonly #host: RerailLocalChecksHost;
  readonly #programs = new Map<string, Program>();
  readonly #previous: Record<AuditOwner, Map<string, Program[]>> = { session: new Map(), repository: new Map() };
  readonly #closeController = new AbortController();
  #view: RuleView | undefined;
  /** Checks we can still cancel, including retries waiting for a free worker. */
  readonly #open = new Set<LocalCheck>();
  /** How long the last completed check's run took here; fallback when `quickWithin` is called without specific edits. */
  #lastWallMs = Infinity;
  #closed = false;

  constructor(host: RerailLocalChecksHost) {
    this.#host = host;
  }

  #program(owner: AuditOwner, shard?: LocalRuleShard): Program {
    const ids = shard?.rules.map(rule => rule.id);
    const key = JSON.stringify([owner, ids, shard?.tier]);
    const known = this.#programs.get(key);
    if (known !== undefined) return known;
    const host = this.#host;
    const dropped = (path: string, revision: number) => steerDropped(host.steerTarget, path, revision, LOCAL_LANE);
    const owed = owner === "session" ? new OwedEdits(host.workspaceRoot, dropped, true) : new OwedEdits(host.workspaceRoot);
    const program = { owner, owed, ids: ids && new Set(ids), tier: shard?.tier };
    this.#programs.set(key, program);
    return program;
  }

  #rules(): RuleView {
    const raw = this.#host.rules();
    const revision = this.#host.catalogRevision();
    if (this.#view?.raw === raw && this.#view.revision === revision) return this.#view;
    const active = raw.filter(isOn);
    this.#view = { raw, revision, active, shards: canonicalLocalShards(active), takes: compileRuleTakes(active) };
    return this.#view;
  }

  /**
   * Whether a boundary that waits `waitMs` may wait for a check of `edits` (or, when omitted, the checkout's last
   * check): for sharded rule sets, true when at least one matching canonical shard fits within `waitMs`; for small
   * unsharded sets, uses the exact matching policy set or warmed full-set measurement when same-language scopes agree.
   */
  quickWithin(waitMs: number, edits?: readonly CodeRuleEdit[]): boolean {
    if (edits !== undefined && edits.length > 0) {
      const { shards } = this.#rules();
      if (shards !== undefined) {
        const matched = matchingShards(shards, edits.map(edit => edit.path));
        return matched.some(entry => this.#shardQuickWithin(entry.shard, waitMs));
      }
    }
    return this.#estimatedWallMs(edits) + QUICK_MARGIN_MS <= waitMs;
  }

  takes(path: string): boolean {
    return this.#rules().takes(path);
  }

  #shardQuickWithin(shard: LocalRuleShard, waitMs: number): boolean {
    const wall = this.#host.pool.measuredWallMs?.(shard.policies, shard.options);
    if (wall === undefined) return false;
    const wait = this.#host.pool.estimatedWaitMs(shard.policies, shard.options);
    return wait + wall + QUICK_MARGIN_MS <= Math.min(waitMs, SHARD_QUICK_ADMIT_MS);
  }

  /**
   * Checks `edits` (each taken by some file-local rule) via `inputFiles` on the fast-lane pool; resolves once the
   * check is recorded and any steer is delivered. Session edits whose disk text differs (`!asWritten`) keep their
   * oldest preimage in `OwedEdits` and stay deferred for retry on `turnEnded()` or the session's next write. A
   * repository edit never supersedes a session check. Where it changed or deleted a file, that preimage, and that of
   * the session's last steer of the file, are projected onto the text it left: the session's lines it still holds, and
   * a formatter's rewrite of them, still report, and no line the other program added does.
   */
  async check(edits: readonly CodeRuleEdit[], revision: number, scope: AuditScope, mode: AuditMode, owner: AuditOwner = "session"): Promise<void> {
    await this.#schedule(edits, revision, scope, mode, owner, undefined).all;
  }

  /** The hook waits only for admitted checks. Turn end still sees all the work that can steer. */
  checkSplit(edits: readonly CodeRuleEdit[], revision: number, scope: AuditScope, mode: AuditMode, owner: AuditOwner, waitMs: number | undefined): SplitLocalCheck {
    if (this.#closed) return { waited: undefined, all: Promise.resolve() };
    const plan = this.#plan(edits, waitMs);
    if ("error" in plan || plan.view.shards) return this.#schedule(edits, revision, scope, mode, owner, waitMs, plan);
    const all = this.check(edits, revision, scope, mode, owner);
    return { waited: plan.wait ? all : undefined, all };
  }

  /** Admission can fail before the pool sees the edit. Let the owed attempt record and retry that failure. */
  #plan(edits: readonly CodeRuleEdit[], waitMs: number | undefined): CheckPlan {
    try {
      const view = this.#rules();
      const wait = !view.shards && waitMs !== undefined && this.#host.pool.hasCapacity && this.quickWithin(waitMs, edits);
      return { view, wait };
    } catch (error) {
      return { error };
    }
  }

  #schedule(edits: readonly CodeRuleEdit[], revision: number, scope: AuditScope, mode: AuditMode, owner: AuditOwner, waitMs: number | undefined, admission?: CheckPlan): SplitLocalCheck {
    if (this.#closed) return { waited: undefined, all: Promise.resolve() };
    const plan = admission ?? this.#plan(edits, waitMs);
    this.#recordUnread(edits.filter(edit => edit.readError !== undefined), { revision, scope, mode }, owner, plan);
    const files = edits.filter(edit => edit.readError === undefined).map(edit => ({ edit, base: edit, revision, scope, mode }));
    if (!files.length) return { waited: undefined, all: Promise.resolve() };
    if ("error" in plan) return this.#single(files, owner, plan);
    const { shards } = plan.view;
    if (shards === undefined) return this.#single(files, owner);
    return this.#split(files, owner, matchingShards(shards, files.map(file => file.edit.path)), waitMs);
  }

  #single(files: Gathered[], owner: AuditOwner, problem?: { error: unknown }): SplitLocalCheck {
    const program = this.#program(owner);
    const [written] = this.#prepare(files, owner, [program]);
    const all = written!.length ? this.#runWritten(written!, program, problem) : Promise.resolve();
    return { waited: undefined, all };
  }

  /** On a catalog reshuffle transfer an unreported base to the new programs that inherited the rule. */
  #move(file: Gathered, owner: AuditOwner, programs: Program[]): Gathered {
    const previous = this.#previous[owner].get(file.edit.path) ?? [];
    let moved = file;
    for (const prior of previous) {
      if (programs.includes(prior)) continue;
      const noted = prior.owed.note(file, owner);
      prior.owed.supersede(file.edit.path);
      if (noted.base !== file.base) moved = inherit(moved, prior, noted.base);
    }
    this.#previous[owner].set(file.edit.path, programs);
    return moved;
  }

  #prepare(files: Gathered[], owner: AuditOwner, programs: Program[]): Gathered[][] {
    if (owner !== "session") this.#rebaseSession(files);
    const moved = files.map(file => this.#move(file, owner, programs));
    const onDisk = files.map(file => asWritten(this.#host.workspaceRoot, file));
    return programs.map(program => {
      const noted = moved.map(file => program.owed.note(file, owner));
      const written = noted.filter((_, i) => onDisk[i]);
      if (owner === "session") program.owed.deferUnwritten(noted.filter((_, i) => !onDisk[i]), ready => this.#runWritten(ready, program));
      return written;
    });
  }

  /**
   * Another program changed or deleted `files`: in each session program, the file's kept preimage and that of its last
   * steer are projected onto the text that program left (`OwedEdits.projectPreimages`), so a later check of the file
   * reports the session's lines there, a formatter's rewrite of them included, and none that program added.
   */
  #rebaseSession(files: readonly Gathered[]): void {
    const changed = files.filter(file => file.edit.deleted === true || file.edit.generatedText !== file.edit.previousText);
    if (changed.length === 0) return;
    for (const program of this.#programs.values()) if (program.owner === "session") program.owed.projectPreimages(changed);
  }

  #split(files: Gathered[], owner: AuditOwner, matched: readonly MatchedLocalShard[], waitMs?: number): SplitLocalCheck {
    const programs = matched.map(entry => this.#program(owner, entry.shard));
    const written = this.#prepare(files, owner, programs);
    if (!written[0]?.length || checkoutRemoved(this.#host.workspaceRoot)) return { waited: undefined, all: Promise.resolve() };
    const finish = this.#groupAudit(written[0], owner, matched);
    const quick: Promise<void>[] = [];
    const runs = matched.map(({ shard, matching }, i) => {
      const admitted = waitMs !== undefined && this.#shardQuickWithin(shard, waitMs);
      const run = this.#runWritten(written[i]!, programs[i]!, { finish, matching, canonical: shard.rules });
      if (admitted) quick.push(run);
      return run;
    });
    const all = Promise.all(runs).then(() => undefined);
    const waited = quick.length ? waitWithin(quick, Math.min(waitMs!, SHARD_QUICK_CAP_MS)) : undefined;
    return { waited, all };
  }

  #groupAudit(files: Gathered[], owner: AuditOwner, matched: readonly MatchedLocalShard[]): (result: AuditResult) => void {
    const id = this.#startAudit(files, owner, matched.flatMap(entry => entry.matching));
    const results: AuditResult[] = [];
    return result => {
      results.push(result);
      if (id !== undefined && results.length === matched.length) this.#record(() => this.#host.audits.finish(id, joined(results)));
    };
  }

  /**
   * Retries any session or repository edits owed in `OwedEdits` (including deferred `!asWritten` mismatches,
   * failed retries, failed steers, and dropped/discarded steers); returns the session retry promise when any ran.
   */
  turnEnded(): Promise<void> | undefined {
    if (this.#closed) return undefined;
    const pending: Promise<void>[] = [];
    for (const { owner, owed } of this.#programs.values()) {
      const started = owed.turnEnded();
      if (owner === "session" && started) pending.push(started);
    }
    return pending.length ? Promise.all(pending).then(() => undefined) : undefined;
  }

  rulesChanged(): void {
    if (this.#closed) return;
    this.#view = undefined;
    for (const program of this.#programs.values()) program.owed.rulesChanged(this.#host.catalogRevision());
  }

  async warm(): Promise<void> {
    if (this.#closed || checkoutRemoved(this.#host.workspaceRoot)) return;
    const { active, shards } = this.#rules();
    if (shards === undefined) {
      const { rules } = unchangedRules(active);
      if (rules.length === 0) return;
      await this.#host.pool.warm({ root: this.#host.workspaceRoot, policies: rrRunPolicies(rules), options: rrRunOptions(rules) });
      return;
    }
    const tier0 = shards.filter(shard => shard.tier === 0);
    const tier1 = shards.filter(shard => shard.tier > 0 && !shard.key.includes("|secondary:") && shard.rules.length > 1);
    await this.#warmShards(tier0, 0);
    await this.#warmShards(tier1, 1);
  }

  async #waitForRoom(priority: number): Promise<void> {
    const { pool } = this.#host;
    while (!this.#closed && !pool.hasCapacityFor(priority)) {
      await pool.waitForCapacity(this.#closeController.signal, priority);
    }
  }

  async #warmShards(shards: readonly LocalRuleShard[], priority: 0 | 1): Promise<void> {
    const { pool, workspaceRoot } = this.#host;
    const started: Promise<void>[] = [];
    for (const shard of shards) {
      if (!pool.hasCapacityFor(priority)) await this.#waitForRoom(priority);
      if (this.#closed || checkoutRemoved(workspaceRoot)) break;
      if (unchangedRules(shard.rules).failures.length) continue;
      const { policies, options, probeSuffix } = shard;
      started.push(pool.warm({ root: workspaceRoot, policies, options, probeSuffix, priority }));
    }
    await Promise.all(started);
  }

  /** Ends all open local checks immediately as `interrupted` while the audit store is still open. */
  close(): void {
    this.#closed = true;
    this.#closeController.abort();
    for (const program of this.#programs.values()) program.owed.close();
    for (const check of [...this.#open]) {
      check.controller.abort();
      this.#finish(check, { status: "interrupted" });
    }
  }

  async #runWritten(written: readonly Gathered[], program: Program, initial?: Batch | { error: unknown }): Promise<void> {
    if (this.#closed) return;
    let check: LocalCheck | undefined;
    const started = () => check ??= this.#begin(written, program, []);
    await program.owed.runAttempt(written, {
      owner: program.owner,
      finish: result => this.#finish(started(), result),
      finishExpired: result => this.#endAudit(started(), result),
      retry: files => this.#runWritten(files, program),
      cleanup: () => this.#open.delete(started()),
    }, async attempt => {
      if (initial && "error" in initial) throw initial.error;
      if (initial) check = this.#begin(written, program, initial.matching, initial.finish, initial.canonical);
      else check = this.#currentCheck(written, program);
      if (!check) return attempt.disabled();
      await this.#run(check, attempt);
    });
  }

  #currentCheck(written: readonly Gathered[], program: Program): LocalCheck | undefined {
    if (checkoutRemoved(this.#host.workspaceRoot)) return undefined;
    const active = this.#host.rules().filter(rule => isOn(rule) && (!program.ids || program.ids.has(rule.id)));
    const matching = active.filter(rule => written.some(file => takes(rule, file.edit.path)));
    if (!matching.length) return undefined;
    return this.#begin(written, program, matching, undefined, program.ids ? active : matching);
  }

  async #run(check: LocalCheck, attempt: OwedAttempt): Promise<void> {
    if (check.program.owed.holds(check)) {
      attempt.awaitRules(this.#host.catalogRevision(), { status: "failed", violations: [], failures: [...check.changed] });
      return;
    }
    const outcome = await this.#host.pool.run({
      root: this.#host.workspaceRoot,
      policies: rrRunPolicies(check.runRules),
      options: rrRunOptions(check.runRules),
      priority: priorityOf(check),
      inputFiles: check.files.map(file => file.edit.path),
      alone: check.files.some(file => file.alone),
      signal: check.controller.signal,
    }, () => this.#queuedEdit(check, attempt));
    if (outcome.status === "waited") {
      if (!attempt.settled) attempt.unrun([...check.changed, ...rrStoppedFailures(outcome, check.rules)], "waited");
      return;
    }
    await this.#settle(check, attempt, outcome);
  }

  #queuedEdit(check: LocalCheck, attempt: OwedAttempt): RrLocalEdit {
    const owner = check.program.owed;
    return {
      owner,
      expired: waited => {
        const failures = [...check.changed, ...rrStoppedFailures(waited, check.rules)];
        return attempt.expired(failures);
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

  #recordUnread(edits: readonly CodeRuleEdit[], at: Pick<Gathered, "revision" | "scope" | "mode">, owner: AuditOwner, plan: CheckPlan): void {
    if (edits.length === 0) return;
    const files = edits.map(edit => ({ edit, base: edit, ...at }));
    const active = "view" in plan ? plan.view.active : [];
    const matching = active.filter(rule => files.some(file => takes(rule, file.edit.path)));
    const check = this.#begin(files, this.#program(owner), matching);
    const failures = edits.map(edit => ({ clauseId: "source", code: "source-incomplete" as const, message: edit.readError!, path: edit.path, stage: "read" as const }));
    this.#finish(check, { status: "failed", violations: [], failures });
  }

  #begin(files: readonly Gathered[], program: Program, matching: readonly RerailRuleEntry[], finish?: (result: AuditResult) => void, canonical = matching): LocalCheck {
    const { rules: runRules, failures } = unchangedRules(canonical);
    const ids = new Set(matching.map(rule => rule.id));
    const rules = runRules.filter(rule => ids.has(rule.id));
    const changed = failures.filter(failure => failure.ruleId !== undefined && ids.has(failure.ruleId));
    const owner = program.owner;
    const check: LocalCheck = {
      files, owner, program, rules, changed, runRules,
      finish: finish ?? this.#finishAudit(files, owner, rules),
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
    const fresh = outcome.cold && !current.some(file => file.alone);
    if (!outcome.batched && !fresh) return attempt.unrun(failures, "stop");
    current.forEach(file => { file.alone = true; });
    attempt.unrun(failures, outcome.batched ? "split" : "failed");
  }

  async #report(check: LocalCheck, attempt: OwedAttempt, current: Gathered[], outcome: Extract<RrLocalOutcome, { status: "completed" }>): Promise<void> {
    this.#lastWallMs = outcome.wallMs;
    const reported = current.filter(file => asWritten(this.#host.workspaceRoot, file));
    const found = rrViolations(outcome.findings, check.rules, path => !insideAny(this.#host.nestedCheckouts(), path));
    const violations = reported.flatMap(file => reportedViolations(file, found));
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
    check.program.owed.sent(steering, delivery, files => this.#runWritten(files, check.program));
  }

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
