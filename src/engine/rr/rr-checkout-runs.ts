/**
 * The `.rerail` runs of one session's checks of one checkout: the checks of its edits in the checkout's resident
 * session (`rr-edit-checks.ts`, decision 0727), the runs after its edits where that session is lost
 * (`rr-edit-runs.ts`), and the `.rerail` part of each audit it was asked for (`rr-audit-run.ts`). The checkout's
 * code-rule enforcer holds one, and tells it of its opening, edits, audits, rule changes and its end.
 */
import type { AuditMode, AuditOwner, AuditRecorder, AuditRuleProvenance, AuditScope } from "../audit/audit.js";
import type { CodeRuleEdit } from "../code-rule/code-rule.js";
import type { CodeRuleDslCatalog, RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import type { SteerTarget } from "../code-rule/edit-findings/steer-publication.js";
import { RrAuditRun, type RrAuditResults } from "./rr-audit-run.js";
import { type CheckoutRrSession, holdCheckoutRrSession } from "./rr-checkout-session.js";
import { RerailEditChecks } from "./rr-edit-checks.js";
import { editRunTiming, type Gathered, RerailEditRuns } from "./rr-edit-runs.js";
import { RerailLocalChecks } from "./rr-local-checks.js";
import { LOCAL_POOL, type RrLocalPool } from "./rr-local-pool.js";
import { type RrRunTiming, RrRunQueue, rrRunQueue } from "./rr-run-queue.js";
import { RrRunSlots } from "./rr-run-slots.js";
import { budgetStopNote } from "./rr-violations.js";

export interface CheckoutRerailHost {
  readonly sessionId: string;
  readonly workspaceRoot: string;
  readonly catalog: CodeRuleDslCatalog;
  readonly audits: AuditRecorder;
  readonly steerTarget: SteerTarget;
  /** Folders of the checkout that are checkouts of their own, judged in their own lanes. */
  readonly nestedCheckouts: () => readonly string[];
  /**
   * How long the session's boundaries wait for an edit's checks (its host's cap): a check is waited for where the
   * checkout's session ends one within it. Undefined for a session whose edits no boundary waits for (a headless scan
   * makes none): its checkout's rules open no resident session.
   */
  readonly editCheckWaitMs: number | undefined;
}

/** An audit's results as its native evaluation gave them: what the `.rerail` run's are added to. */
export interface StreamedAuditResults extends RrAuditResults {
  /** Whether the results went to the audit's pages (`AuditRecorder.appendResultPage`) rather than `violations`. */
  readonly paged: boolean;
  readonly pageCount: number;
  readonly violationCount: number;
}

/**
 * The checkout's queue of runs after edits. A `RERAIL_RR_QUIET_MS` that holds no positive whole number fails each of
 * its runs with the reason, as the runner's own `RERAIL_RR_*` overrides do.
 */
function editQueue(root: string): RrRunQueue {
  let timing: RrRunTiming;
  try {
    timing = editRunTiming();
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    return new RrRunQueue(root, { deadlineMs: 0, quietMs: 0 }, new RrRunSlots(async () => ({ status: "failed", message })));
  }
  return rrRunQueue(root, timing);
}

/**
 * How long the checkout's rules wait to open for the session's first run (`open`), and the check with nothing changed
 * that measures it: 5 seconds. The first run reads the whole checkout cold; on a small checkout both end well inside
 * this (the complexity pack over a 600-file checkout: 1.2 s on 2 threads, then 0.2 s), so an edit made once the rules
 * are open is checked warm and steered at its own answer. On a larger one (a TypeScript pack over the same checkout:
 * about 40 s) the opening waits no longer than this, and the edits made before the run ends are checked once it has,
 * their steers late. The opening waits only where the pool can start that run at once (decision 0792): behind another
 * run it could not end within this, as a check behind one could not end within a boundary's wait (`quickWithin`). A
 * hook host's tool call that needs the rules waits up to 20 s for them to open, inside the hook's 30 s
 * (`RULES_OPEN_WAIT_MS`), so the first edit of a session is checked once this wait has ended.
 */
const OPEN_WAIT_MS = 5_000;

/** Matches `QUICK_MARGIN_MS` in `rr-checkout-session.ts` and `rr-local-checks.ts`, which is for new checks, not checks already running. */
const UNWAITED_MARGIN_MS = 150;

interface UnwaitedLocalCheck {
  readonly done: Promise<void>;
  readonly edits: readonly CodeRuleEdit[] | undefined;
}

export class CheckoutRerailRuns {
  readonly #host: CheckoutRerailHost;
  readonly #session: CheckoutRrSession;
  readonly #localPool: RrLocalPool;
  readonly #local: RerailLocalChecks;
  readonly #checks: RerailEditChecks;
  readonly #edits: RerailEditRuns;
  readonly #audits = new Map<string, RrAuditRun>();
  /** The catalog version the session was last warmed with. */
  #warmed: string | undefined;
  /** The run of the rules their last change started, until a boundary takes it to wait for (`takeRulesWarming`). */
  #rulesWarming: Promise<void> | undefined;
  /** File-local checks of this session's edits that may steer and that no boundary waited for, until each ends. */
  readonly #unwaitedLocal = new Set<UnwaitedLocalCheck>();
  /** Cross-file checks of this session's edits that may steer and that no boundary waited for, until each ends. */
  readonly #unwaitedCross = new Set<Promise<void>>();
  /** The budget stops this session's agent was told of (`#tellBudgetStop`), each by its rules and since when. */
  readonly #toldStops = new Set<string>();

  constructor(host: CheckoutRerailHost, localPool: RrLocalPool = LOCAL_POOL) {
    this.#host = host;
    const allRules = (): readonly RerailRuleEntry[] => host.catalog.snapshot().rerailRules;
    const localRules = (): readonly RerailRuleEntry[] => allRules().filter(rule => rule.fileLocal === true);
    const crossRules = (): readonly RerailRuleEntry[] => allRules().filter(rule => rule.fileLocal !== true);
    const catalogRevision = (): string => host.catalog.status.version;
    this.#localPool = localPool;
    this.#localPool.hold();
    this.#local = new RerailLocalChecks({ ...host, rules: localRules, catalogRevision, pool: this.#localPool });
    this.#edits = new RerailEditRuns({ ...host, rules: crossRules, catalogRevision, queue: editQueue(host.workspaceRoot) });
    this.#session = holdCheckoutRrSession(host.workspaceRoot);
    this.#checks = new RerailEditChecks({
      ...host, rules: crossRules, catalogRevision, session: this.#session, fallBack: files => this.#fallBack(files),
    }, this.#edits.owed);
  }

  /**
   * A check of this session's edits ended: where the session's rules are stopped for the repository at a budget
   * (decision 0796), so the check did not run them, the session's agent is told, once per stop, which rules are on but
   * not running, why, until when, and that the person decides what fixes it.
   */
  #tellBudgetStop(): void {
    const stop = this.#session.budgetStop;
    if (stop === undefined) return;
    const key = `${stop.since}\0${stop.ruleIds.join("\0")}`;
    if (this.#toldStops.has(key)) return;
    this.#toldStops.add(key);
    this.#host.steerTarget.delivery.requestNote?.(this.#host.sessionId, budgetStopNote(stop));
  }

  /**
   * Hands `files` an edit check could not report to the runs after edits, unless the rules asked for now passed a
   * budget over a whole checkout (`CheckoutRrSession.overBudget`): such a run reads the whole checkout cold with them
   * too, under a shorter deadline. Their checks record why each rule is not checked.
   */
  #fallBack(files: readonly Gathered[]): void {
    if (!this.#session.overBudget) this.#edits.fallBack(files);
  }

  /** Whether one of the checkout's `.rerail` rules takes a write of `path` (relative to the checkout). */
  takes(path: string): boolean {
    return this.#local.takes(path) || this.#edits.takes(path);
  }

  /**
   * The checkout's rules have loaded: the checkout's session makes its first run of them now, in the background, and
   * then a check with nothing changed that measures what a check costs, so the first edit's check finds it warm and is
   * waited for where it is quick (`CheckoutRrSession.quickWithin`). Where the pool's turn is free (`turnFree`: no run
   * holds it or waits for it), resolves once both have ended, or after `OPEN_WAIT_MS`, whichever comes first; else at
   * once, as that run waits behind the others (decision 0792). The runs go on either way. A session whose edits no
   * boundary waits for opens none.
   */
  async open(): Promise<void> {
    // Read before the first run is asked for, which then takes the turn itself.
    const crossStartsNow = this.#session.turnFree;
    const localStartsNow = this.#localPool.hasCapacity;
    const warmed = this.#warm();
    if (warmed === undefined) return;
    const waited: Promise<void>[] = [];
    if (crossStartsNow && warmed.cross !== undefined) waited.push(warmed.cross);
    if (localStartsNow && warmed.local !== undefined) waited.push(warmed.local);
    if (waited.length === 0) return;
    const { promise: timeout, resolve } = Promise.withResolvers<void>();
    const timer = setTimeout(resolve, OPEN_WAIT_MS);
    timer.unref();
    await Promise.race([Promise.all(waited), timeout]);
    clearTimeout(timer);
  }

  /**
   * Checks the edits of a revision some rule takes: file-local `.rerail` rules run immediately on `inputFiles` in the
   * fast-lane pool (`RerailLocalChecks`), and cross-file `.rerail` rules run in the checkout's shared repository
   * session (`RerailEditChecks`, falling back to `RerailEditRuns` if the session is lost). Returns a promise to wait
   * for in the hook when either lane is expected to finish within the host's wait.
   */
  gather(edits: readonly CodeRuleEdit[], revision: number, scope: AuditScope, mode: AuditMode, owner: AuditOwner): Promise<void> | undefined {
    const waited: Promise<void>[] = [];
    const waitMs = this.#host.editCheckWaitMs;

    const localTaken = edits.filter(edit => this.#local.takes(edit.path));
    if (localTaken.length > 0) {
      // Read before `check` starts, which takes a worker synchronously when one is free.
      const free = this.#localPool.hasCapacity;
      const waitLocal = waitMs !== undefined && free && this.#local.quickWithin(waitMs, localTaken);
      const localCheck = this.#local.check(localTaken, revision, scope, mode, owner);
      if (waitLocal) waited.push(localCheck);
      // A turn's end waits only for a check that started at once: one queued behind busy workers steers at the next
      // event after it ends rather than holding the end of the turn.
      else this.#leaveUnwaitedLocal(localCheck, localTaken, owner === "session" && mode !== "log", free);
    }

    const crossTaken = edits.filter(edit => this.#edits.takes(edit.path));
    if (crossTaken.length > 0) {
      if (!this.#session.takesChecks) {
        if (owner === "session") this.#edits.gather(crossTaken, revision, scope, mode);
      } else {
        const waitCross = waitMs !== undefined && this.#session.quickWithin(waitMs);
        const settled = this.#session.ready && owner === "session" && mode !== "log";
        const checked = this.#checks.check(crossTaken, revision, scope, mode, owner);
        const crossCheck = owner === "session" ? checked.then(() => this.#tellBudgetStop()) : checked;
        if (waitCross) waited.push(crossCheck);
        else this.#leaveUnwaitedCross(crossCheck, settled);
      }
    }

    if (waited.length === 0) return undefined;
    if (waited.length === 1) return waited[0];
    return Promise.all(waited).then(() => undefined);
  }

  /** `check`, which no boundary waited for, wrapped so rejections are logged rather than unhandled. */
  #catchUnwaited(check: Promise<void>): Promise<void> {
    return check.catch((error: unknown) => {
      process.stderr.write(`rerail: a .rerail check failed: ${error instanceof Error ? error.message : String(error)}\n`);
    });
  }

  /**
   * A file-local `check` no boundary waits for, left to end; one a turn's end waits for (`settled`) is kept, with its
   * edits for `settleUnwaited`'s estimate, until it does, unless no worker took it at once (`started` false): it steers
   * at the next event after it ends.
   */
  #leaveUnwaitedLocal(check: Promise<void>, edits: readonly CodeRuleEdit[] | undefined, settled: boolean, started = true): void {
    const done = this.#catchUnwaited(check);
    if (!settled || !started) return;
    const entry: UnwaitedLocalCheck = { done, edits };
    this.#unwaitedLocal.add(entry);
    void done.then(() => this.#unwaitedLocal.delete(entry));
  }

  #leaveUnwaitedCross(check: Promise<void>, settled: boolean): void {
    const done = this.#catchUnwaited(check);
    if (!settled) return;
    this.#unwaitedCross.add(done);
    void done.then(() => this.#unwaitedCross.delete(done));
  }

  /**
   * Settles once the checks of this session's edits that may steer and that no boundary waited for, going on now, have
   * ended (never fails). When `budgetMs` is given, waits only for lanes whose measured run fits within that budget;
   * slower or cold checks keep running in the background and steer at the session's next event.
   */
  async settleUnwaited(budgetMs?: number): Promise<void> {
    if (budgetMs === undefined) {
      await Promise.all([
        ...[...this.#unwaitedLocal].map(entry => entry.done),
        ...this.#unwaitedCross,
      ]);
      return;
    }
    if (budgetMs <= 0) return;
    const waited: Promise<void>[] = [];
    const laneBudget = budgetMs + UNWAITED_MARGIN_MS;
    for (const entry of this.#unwaitedLocal) {
      if (this.#local.quickWithin(laneBudget, entry.edits)) waited.push(entry.done);
    }
    if (this.#unwaitedCross.size > 0 && this.#session.quickWithin(laneBudget)) {
      waited.push(...this.#unwaitedCross);
    }
    if (waited.length > 0) await Promise.all(waited);
  }

  /**
   * The checkout's rules were read again: a run after edits that carries rules since changed starts again, and where
   * the rules changed, or the session starts again (`CheckoutRrSession.startsAgain`), the session runs them in the
   * background, a run the boundary that read them may wait for (`takeRulesWarming`). The first rules the session warms
   * are opening's to wait for (`open`), not a boundary's. An edit whose check waited for this reading, as a rule of it
   * had changed since the catalog's last one, is checked again, after the warm-up asked for its worker.
   */
  rulesChanged(): void {
    this.#edits.rulesChanged();
    const changed = this.#warmed !== undefined;
    const warmed = this.#warm();
    this.#local.rulesChanged();
    this.#checks.rulesChanged();
    if (!changed || warmed === undefined) return;
    const runs = [warmed.cross, warmed.local].filter((run): run is Promise<void> => run !== undefined);
    if (runs.length > 0) this.#rulesWarming = runs.length === 1 ? runs[0] : Promise.all(runs).then(() => undefined);
  }

  /**
   * The run of the checkout's rules that their last change, or the session's start again, started (`rulesChanged`),
   * with the check that measures it, once: the boundary that read them waits for them within its own wait, as opening
   * waits for the first run (`OPEN_WAIT_MS`), so the edit after it finds them warm, and is waited for at its own
   * answer where that check ended within the host's wait (`CheckoutRrSession.quickWithin`). Undefined where nothing
   * started one since the last taken.
   */
  takeRulesWarming(): Promise<void> | undefined {
    const warming = this.#rulesWarming;
    this.#rulesWarming = undefined;
    return warming;
  }

  /**
   * The session warmed with the rules of the catalog's version now, unless it was with them already and is not to
   * start again (`CheckoutRrSession.startsAgain`: a run that failed lost it, or the `.rerail` pool's memory budget
   * ended it), or the session's edits are never waited for (it starts no resident session): that run's end; undefined
   * where none started.
   */
  #warm(): { cross?: Promise<void>; local?: Promise<void> } | undefined {
    const version = this.#host.catalog.status.version;
    if (this.#host.editCheckWaitMs === undefined) return undefined;
    const versionChanged = this.#warmed !== version;
    if (!versionChanged && !this.#session.startsAgain) return undefined;
    this.#warmed = version;
    const cross = this.#checks.warm();
    const local = versionChanged ? this.#local.warm() : undefined;
    return local === undefined ? { cross } : { cross, local };
  }

  /** The agent's turn ended: a run after edits waiting for quiet starts now, and deferred local edits retry if disk matches. */
  turnEnded(): void {
    this.#checks.turnEnded();
    this.#edits.turnEnded();
    const retried = this.#local.turnEnded();
    if (retried !== undefined) this.#leaveUnwaitedLocal(retried, undefined, true);
  }

  /**
   * Starts an audit with `start`, given the provenance of the `.rerail` rules it also runs, and starts their run beside
   * it: over `paths` (relative to the checkout) for a touched-files audit, over the whole checkout for a repository one.
   */
  beginAudit(
    scope: "repository" | "touched-files",
    paths: readonly string[],
    start: (provenance: readonly AuditRuleProvenance[]) => string | undefined,
  ): string | undefined {
    const run = new RrAuditRun({
      root: this.#host.workspaceRoot,
      rules: this.#host.catalog.snapshot().rerailRules,
      paths: scope === "repository" ? undefined : paths,
      nestedCheckouts: this.#host.nestedCheckouts(),
    });
    const auditId = start(run.provenance);
    if (auditId === undefined || run.empty) return auditId;
    this.#audits.set(auditId, run);
    run.start();
    return auditId;
  }

  /**
   * The audit's results with its `.rerail` run's, once that run has ended: a paged audit gets them as one more page
   * (`appendPage`), any other in its `violations`; both count their failures. The run stays this object's until it
   * ends, so `close()` stops it while the audit waits for it; the audit then ends interrupted (`RrAuditRun.results`
   * throws).
   */
  async withAuditResults<T extends StreamedAuditResults>(
    auditId: string | undefined,
    streamed: T,
    appendPage: (pageIndex: number, page: RrAuditResults) => void,
  ): Promise<T> {
    const run = auditId === undefined ? undefined : this.#audits.get(auditId);
    if (run === undefined) return streamed;
    let added: RrAuditResults;
    try {
      added = await run.results();
    } finally {
      this.#audits.delete(auditId!);
    }
    const failures = [...streamed.failures, ...added.failures];
    const violationCount = streamed.violationCount + added.violations.length;
    if (!streamed.paged) return { ...streamed, violations: [...streamed.violations, ...added.violations], failures, violationCount };
    appendPage(streamed.pageCount, added);
    return { ...streamed, failures, violationCount, pageCount: streamed.pageCount + 1 };
  }
  /** The audit ended without its results (it failed): its `.rerail` run is killed. */
  abandonAudit(auditId: string | undefined): void {
    if (auditId === undefined) return;
    this.#audits.get(auditId)?.abort();
    this.#audits.delete(auditId);
  }

  /**
   * The session's checks end: every run of theirs is left or killed, no audit of theirs is left running, and the
   * checkout's session is let go (with the last session working in the checkout, its child is killed). Resolves once
   * that child has exited.
   */
  async close(): Promise<void> {
    this.#local.close();
    this.#checks.close();
    this.#edits.close();
    for (const run of this.#audits.values()) run.abort();
    this.#audits.clear();
    this.#localPool.forget(this.#host.workspaceRoot);
    await Promise.all([this.#session.release(), this.#localPool.release()]);
  }
}
