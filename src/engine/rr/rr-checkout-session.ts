/**
 * A checkout's resident `.rerail` session as every session of this process working in the checkout shares it
 * (decision 0727). It opens when the checkout's rules load, and its first run reads the whole checkout then, in the
 * background; each check after an edit is a run of the same session, which reads again only what changed. Runs go one
 * at a time: the checks asked for while one runs share the next, which starts once it ends, so a run never reads the
 * checkout as it was before a check was asked for.
 *
 * The session's child is the repository's (`rr-repository-session.ts`, decision 0790): every checkout of the
 * repository runs on it, each run naming its checkout, so a new worktree's first run reruns only what its files do not
 * share with the checkouts run before. What a check is judged by stays the checkout's own: its last run's findings,
 * its rule set, how long its checks take, and the checks waiting for its next run, which no other checkout's check
 * joins.
 *
 * Each run is of every active `.rerail` rule of the checkout, whichever files changed: the session keeps its work
 * under the program it ran, so a run of other rules would compute again what the last one kept.
 *
 * The session is part of the process's `.rerail` pool (`rr-run-slots.ts`): each of its runs takes a turn in the pool's
 * queue, a check after a completed run of its rules ahead of every run that reads a checkout cold, and its child counts
 * once, the repository's, in the pool's memory budget. Past that budget, the least recently used child that neither
 * holds the turn nor has a check waiting is ended first; a check waiting for an ended session starts it again at its
 * turn where what it held fits, else the checkout's edits go to the runs after edits until a rules load finds room for
 * it again.
 *
 * Every check ends within a bound (decision 0781): one whose run has not started within its wait (that run's own
 * deadline) ends `waited`, and one asked of a session that cannot run ends at once, saying why. A run killed at its
 * deadline or its memory cap turns its rule set off for the repository (decision 0796, `rr-over-budget.ts`): no
 * checkout of the repository runs the set until the person acts (raises the budget, changes the rules, or chooses Try
 * again in the dashboard), each check of it recorded as not checked, saying why and what to do. The person's setting
 * keeps the rules on throughout.
 */
import { statSync } from "node:fs";
import { resolve } from "node:path";
import type { RrFinding } from "../native/native.js";
import { rrBudgets, turnWaitMs } from "./rr-budgets.js";
import { type BudgetStop, blockingStop, clearStop, rememberStop, repositoryOf, skippedFor } from "./rr-over-budget.js";
import { mib, type RepositoryRrSession, type RepositoryRrUser, repositoryRrSession, told } from "./rr-repository-session.js";
import { type LeftRunEnd, type PoolMemory, PROCESS_SLOTS, type RrRunSlots, type RrWaited } from "./rr-run-slots.js";
import { checkoutRemoved } from "./rr-removed-checkout.js";
import { RrSession, type RrSessionRun } from "./rr-session.js";
import type { RrRunOutcome } from "./rr-runner.js";
import { budgetStopMessage } from "./rr-violations.js";

/** What the checkouts' runs need of their repository's resident session (`RrSession`): a test gives a fake. */
export interface ResidentRrSession {
  readonly lost: string | undefined;
  /** A run over the checkout at `root`. */
  run(root: string, run: RrSessionRun, deadlineMs: number): Promise<RrRunOutcome>;
  /** The checkout at `root` runs here no more: its outputs are removed. */
  forget(root: string): void;
  /** Kills its child; resolves once the child has exited. */
  close(): Promise<void>;
}

/** Starts a repository's resident session, whose child's memory reports go to `reported`. */
export type StartResidentSession = (reported: (rssBytes: number) => void) => ResidentRrSession;

/** A repository's resident session, its child started now with the runner's budgets (`rrBudgets`). */
const startSession: StartResidentSession = reported => new RrSession(rrBudgets(), reported);

/** The rules a run of the session carries: their files and the repository's option values (`rrRunPolicies`, `rrRunOptions`). */
export interface RrRuleSet {
  readonly policies: readonly string[];
  readonly options: Readonly<Record<string, Readonly<Record<string, unknown>>>>;
  /**
   * Each rule of the set by id, with what it is as the catalog read it (`ruleFingerprint`): the set's identity in a
   * budget stop, read before the run, so a file edited during it does not change which rules the stop holds.
   */
  readonly fingerprints: Readonly<Record<string, string>>;
}

/**
 * A completed run's findings, the policies it could not run (`failures`: each named by its file, or by none), the
 * files it read, and when it started (epoch ms): a file it read and nothing wrote since then was read as it is now.
 */
export interface RrSessionFindings {
  readonly findings: readonly RrFinding[];
  readonly failures: readonly { readonly policy: string | null; readonly message: string }[];
  readonly paths: ReadonlySet<string>;
  readonly startedAt: number;
}

/**
 * A check the session ran nothing for, and why (`message`): its rule set is turned off for the repository
 * (`overBudget`: a run of it over this checkout or another passed a budget), or the session was lost or let go.
 */
export interface RrUnrun {
  readonly status: "unrun";
  readonly overBudget: boolean;
  readonly message: string;
}

/** How a check's run ended: the runner's outcome, a turn not begun within its wait (`RrWaited`), or no run (`RrUnrun`). */
export type RrCheckOutcome = RrRunOutcome | RrWaited | RrUnrun;

/**
 * A check's run: how it ended, and the completed run before it of the same rules (none for the first, and none after
 * the rules changed), which its changes are against.
 */
export interface RrSessionCheck {
  readonly outcome: RrCheckOutcome;
  readonly before: RrSessionFindings | undefined;
}

/** The last completed run: its findings, and the rule set it carried (`ruleSetKey`). */
interface LastRun extends RrSessionFindings {
  readonly rules: string;
}

/**
 * How long a check's run may take: 5 minutes, as a run after edits may (`rr-edit-runs.ts`). Past it the session is
 * lost for its rules, as past any budget. `RERAIL_RR_DEADLINE_MS` replaces it.
 */
const CHECK_DEADLINE_MS = 5 * 60_000;

/**
 * How much sooner than a boundary's wait the last check must have ended for the next to be waited for: 150 ms, for
 * what a check costs around its run (the hook's own work, reading the files, the steer) and for its run's spread from
 * check to check (the JavaScript pack's checks on a 600-file checkout: 0.73–0.78 s), so a pack whose checks end near
 * a hook's second is not waited for at one edit and left overdue at the next.
 */
const QUICK_MARGIN_MS = 150;

/**
 * A run asked for and not started yet: the rules it will carry (the newest asked), when it was asked and how long it
 * waits at most (`turnWaitMs` of its run's deadline), and its end, which `settle` gives once.
 */
interface Waiting {
  rules: RrRuleSet;
  /** Changed root-relative paths for a warm incremental run; undefined forces a full corpus run. */
  changedFiles: Set<string> | undefined;
  readonly askedAt: number;
  readonly waitMs: number;
  readonly done: Promise<RrSessionCheck>;
  readonly settle: (check: RrSessionCheck) => void;
  /** Aborted once the check stops waiting: its wait passed, or the last session in the checkout let it go. */
  readonly controller: AbortController;
  timer: NodeJS.Timeout | undefined;
  /** Set once its turn has come: its run goes on, and its wait is over. */
  started: boolean;
  /**
   * Set at its turn: whether its run reads the checkout cold, with no completed run of its rules on the child it runs
   * on. A check queued after such a run reads cold all the same where that child was ended while it waited.
   */
  cold: boolean | undefined;
}

/** Why no session runs here, and, where a run of its rules passed a budget, that rule set. */
interface Lost {
  readonly why: string;
  readonly overBudget: RrRuleSet | undefined;
}

/**
 * Where no session runs here for a reason a later start may lift (`warm`, or a check's turn): a run that failed lost
 * it, a run passed a budget, or the pool's memory budget ended it (`evicted`). A session is not started again for the
 * rule set `except`: the rules whose run passed a budget here, until their stop ends (`stopped`, that set);
 * the rules a session started again for failed with again (an error the engine meets at every run would make each
 * rules load a cold run); and the rules a session started again for after an eviction was ended for again.
 */
interface Retry {
  readonly except: string | undefined;
  readonly evicted: boolean;
  readonly stopped?: RrRuleSet | undefined;
}

/** What identifies a rule set: a run of another set is a run of another program. */
function ruleSetKey(rules: RrRuleSet): string {
  return JSON.stringify([rules.policies, rules.options]);
}

/**
 * What tells the folder at `root` from another made at its path later (a checkout removed and cloned again, or a
 * worktree added where it was): its device, its file id and its birth. Undefined where nothing is there.
 */
function folderIdentity(root: string): string | undefined {
  try {
    const found = statSync(root, { bigint: true });
    return `${found.dev}:${found.ino}:${found.birthtimeNs}`;
  } catch {
    return undefined;
  }
}

export class CheckoutRrSession implements RepositoryRrUser {
  readonly #root: string;
  readonly #open: StartResidentSession;
  readonly #slots: RrRunSlots;
  readonly #memory: PoolMemory;
  /** The repository's session the checkout uses, from its first run until it lets it go (`#leave`). */
  #repository: RepositoryRrSession | undefined;
  /** The repository's child the checkout's runs go to; none until the next run where it was ended. */
  #session: ResidentRrSession | undefined;
  /** The checkout's folder as the session's child started (`folderIdentity`). */
  #folder: string | undefined;
  /** Why no session runs here: it could not start, or it was lost. */
  #lost: Lost | undefined;
  #holders = 0;
  /** The last completed run. */
  #last: LastRun | undefined;
  /**
   * How long the last run after an earlier one of the same rules took: what a check costs. Unknown (infinite) after a
   * cold run, which reads every file and starts the engine and so says little of a check, until the run after it ends:
   * the check with nothing changed that the cold run starts (`#measure`), or an edit's.
   */
  #lastWallMs = Infinity;
  /** Whether a run of the session holds the pool's turn now. */
  #running = false;
  /** Where a later start may start the session again (`warm`, or a check's turn). */
  #retry: Retry | undefined;
  /** The rule set the session last started again for (`#startAgain`), until one of its runs completes. */
  #startedAgainFor: string | undefined;
  /** The rule set the session last started again for after the memory budget ended it: ended again, not again for it. */
  #startedAfterEviction: string | undefined;
  /** The rule set the newest run asked for carries, and that set. */
  #asked: string | undefined;
  #askedRules: RrRuleSet | undefined;
  #waiting: Waiting | undefined;
  /** Aborts the run waiting for the pool's turn, which is asked for and has not begun. */
  #queued: AbortController | undefined;
  /** The rule set whose run this checkout skipped as one stopped for the repository (`blockingStop`), told once per stop. */
  #toldSkipped: string | undefined;
  /** Root-relative paths modified outside a cross-file check since the last completed run. */
  readonly #dirty = new Set<string>();
  /** The last run asked for, settled once it has ended. */
  #tail: Promise<unknown> = Promise.resolve();

  constructor(root: string, start: StartResidentSession = startSession, slots: RrRunSlots = PROCESS_SLOTS) {
    this.#root = root;
    this.#open = start;
    this.#slots = slots;
    this.#memory = slots.memory;
  }

  /** The checkout's folder: the root its runs name. */
  get root(): string {
    return this.#root;
  }

  /** Why the checkout's edits are not checked in the session: it could not start or was lost. Undefined while it can run. */
  get lost(): string | undefined {
    return this.#lost?.why ?? this.#session?.lost;
  }

  /** Whether a run of the session holds the pool's turn: a child waiting for its turn may be ended for memory. */
  get busy(): boolean {
    return this.#running;
  }

  /** Whether a check waits for the session's next run: the memory budget ends its child only after those none waits for. */
  get wanted(): boolean {
    return this.#waiting !== undefined || this.#queued !== undefined;
  }

  /**
   * Whether the session has completed a run of the rules asked for now and is not lost: a check now reruns only what
   * changed since. While a run of rules it has not completed one of goes on (its first, or the first after the rules
   * changed), it is not: a check waits behind that cold run, which no boundary waits out.
   */
  get ready(): boolean {
    return this.#last !== undefined && this.#last.rules === this.#asked && this.lost === undefined;
  }

  /**
   * Whether the next load of the rules asked for now starts the session again (`warm`): a run that failed lost it, a
   * run of other rules passed a budget, or the pool's memory budget ended it, and what its child held fits in that
   * budget now.
   */
  get startsAgain(): boolean {
    return this.#startsAgainFor(this.#asked);
  }

  /**
   * Whether a check asked now is the session's to end: it can run, its rules passed a budget (it is recorded as not
   * checked), or its turn may start the session again (`Retry`). Else the checkout's edits go to the runs after edits.
   */
  get takesChecks(): boolean {
    return this.lost === undefined || this.#lost?.overBudget !== undefined || this.#retry !== undefined && this.#retry.except !== this.#asked;
  }

  /**
   * Whether the rules asked for now are turned off for the repository (decision 0796): a run of them over this
   * checkout or another passed a budget, and the person has not acted since. No run after edits carries them: it reads
   * the whole checkout cold too, under a shorter deadline.
   */
  get overBudget(): boolean {
    return this.budgetStop !== undefined;
  }

  /** The stop of the rules asked for now (`overBudget`): why, since when and in which checkouts. */
  get budgetStop(): BudgetStop | undefined {
    const rules = this.#askedRules;
    if (rules === undefined || this.#last?.rules === this.#asked && this.lost === undefined) return undefined;
    return blockingStop(this.#root, rules);
  }

  /**
   * Whether a boundary that waits `waitMs` for an edit's checks (the host's cap) may wait for a check here: the session
   * is ready, no other run holds the pool's turn or waits for it ahead of a check, and its last run after an earlier
   * one of the same rules ended within that wait, `QUICK_MARGIN_MS` to spare. After a cold run (the first, or the
   * first of rules just changed) that is unknown, and unknown is not quick, until the check with nothing changed it
   * starts (`#measure`) has ended. A check that cannot end within it (one behind another checkout's run, an audit's or
   * a run after edits that holds the turn, for up to minutes) would cost the boundary its whole wait for nothing, and
   * one left going past a boundary's wait makes the session's later boundaries answer without waiting for any edit's
   * check, JSON ones included, until it ends.
   */
  quickWithin(waitMs: number): boolean {
    return this.ready && this.#slots.ahead("check") <= (this.#running ? 1 : 0) && this.#lastWallMs + QUICK_MARGIN_MS <= waitMs;
  }

  /**
   * Whether a run asked for now would take the pool's turn at once: no run holds it or waits for it. A checkout's
   * rules wait to open for their first run only then (decision 0792): behind another run, it could not end within
   * that wait.
   */
  get turnFree(): boolean {
    return this.#slots.pending < this.#slots.maxConcurrent;
  }

  /** Records root-relative paths changed in this checkout so the next warm incremental run sees them. */
  noteChanged(paths: readonly string[]): void {
    if (this.#last === undefined || paths.length === 0) return;
    for (const path of paths) {
      this.#dirty.add(path);
      this.#waiting?.changedFiles?.add(path);
    }
  }

  /** One more session of this process works in the checkout. */
  hold(): void {
    this.#holders += 1;
  }

  /**
   * A session that worked in the checkout ended; with the last, the checkout stops using the repository's session (its
   * child is killed where no other checkout uses it) and its state is dropped, a check waiting for its run ends at
   * once, run by none, and no run starts here again. Resolves once that child has exited.
   */
  async release(): Promise<void> {
    this.#holders -= 1;
    if (this.#holders > 0) return;
    this.#retry = undefined;
    this.#lost = { why: "the sessions that worked in the checkout ended", overBudget: undefined };
    const waiting = this.#waiting;
    this.#waiting = undefined;
    if (waiting !== undefined) this.#letGo(waiting);
    this.#queued?.abort();
    sessions.delete(this.#root);
    await this.#leave();
  }

  /**
   * The pool's memory budget ended `session`, the repository's child, which no run held the turn of. Where the
   * checkout ran on it, a check waiting for its turn, or a rules load, starts another where what it held fits again; a
   * session started again after an eviction and ended again is not started again for the same rules (`Retry`), which
   * is returned. Undefined where the checkout ran on another child.
   */
  evicted(session: ResidentRrSession): boolean | undefined {
    if (this.#session !== session) return undefined;
    this.#session = undefined;
    this.#last = undefined;
    this.#lost = { why: "the .rerail session was ended: the .rerail children of this process passed their memory budget together, and no check had used it for longest", overBudget: undefined };
    const again = this.#asked !== undefined && this.#startedAfterEviction === this.#asked;
    this.#retry = { except: again ? this.#asked : undefined, evicted: true };
    return again;
  }

  /**
   * `session`, the repository's child, was ended for another checkout's run, as `why` says. Where the checkout ran on
   * it, its next check or rules load starts another, which reads the checkout cold: nothing this checkout ran failed.
   */
  ended(session: ResidentRrSession, why: string): void {
    if (this.#session !== session) return;
    this.#session = undefined;
    this.#last = undefined;
    this.#lost = { why: `the .rerail session was ended: ${why}`, overBudget: undefined };
    this.#retry = { except: undefined, evicted: false };
  }

  /**
   * A turn starts: where the checkout was removed, it stops using the repository's session, whose child is let go
   * where no other checkout uses it; a later run there starts none.
   */
  sweep(): void {
    const repository = this.#repository;
    if (repository === undefined || this.#running || !checkoutRemoved(this.#root)) return;
    told(repository.users > 1
      ? `${this.#root}: the checkout was removed: it stops using its repository's session, which ${repository.users - 1} other checkouts use`
      : `${this.#root}: the checkout was removed: its session's child, which held ${mib(repository.size)} MiB at most, is let go`);
    void this.#leave();
  }

  /**
   * The checkout's rules are `rules` now: where the session's runs carry another set (or none yet), a run of them
   * starts in the background, so the next check finds them warm, and once it ends a check with nothing changed, which
   * measures what a check costs (`#measure`). Their findings go to no one. A session lost for a reason a start may
   * lift starts again here (`startsAgain`). Resolves once the newest run asked for, and the check it started, have
   * ended, however they ended.
   */
  warm(rules: RrRuleSet): Promise<void> {
    if (rules.policies.length === 0) return Promise.resolve();
    const key = ruleSetKey(rules);
    const again = this.#startsAgainFor(key);
    if (again) this.#startAgain(key);
    if (again || this.#asked !== key) void this.check(rules).catch(() => undefined);
    // A cold run that ends asks for its measuring check before it settles: the tail then is that check's.
    return this.#tail.then(() => this.#tail).then(() => undefined);
  }

  /**
   * A run of `rules` that starts once the run going on (if any) ends: the run every check asked for meanwhile shares,
   * carrying the newest rules asked. Its outcome, with the completed run before it, within its wait and its deadline:
   * a run not begun within its wait ends `waited`. When `changedFiles` is provided on a warm session, only those
   * root-relative paths (plus any dirty paths noted since the last run) are refreshed incrementally; omitting it
   * requests a full corpus listing.
   */
  check(rules: RrRuleSet, changedFiles?: readonly string[]): Promise<RrSessionCheck> {
    this.#asked = ruleSetKey(rules);
    this.#askedRules = rules;
    if (this.#waiting !== undefined) {
      this.#waiting.rules = rules;
      if (changedFiles === undefined) {
        this.#waiting.changedFiles = undefined;
      } else if (this.#waiting.changedFiles !== undefined) {
        for (const path of changedFiles) this.#waiting.changedFiles.add(path);
      }
      return this.#waiting.done;
    }
    const { promise: done, resolve: settle, reject } = Promise.withResolvers<RrSessionCheck>();
    const waitMs = turnWaitMs(this.#last?.rules === this.#asked ? CHECK_DEADLINE_MS : undefined);
    const waiting: Waiting = {
      rules,
      changedFiles: changedFiles === undefined ? undefined : new Set(changedFiles),
      askedAt: performance.now(),
      waitMs,
      done,
      settle,
      controller: new AbortController(),
      timer: undefined,
      started: false,
      cold: undefined,
    };
    waiting.timer = setTimeout(() => this.#waitedOut(waiting), waitMs);
    waiting.timer.unref();
    this.#waiting = waiting;
    const ran = this.#tail.then(() => this.#start(waiting));
    this.#tail = ran.catch(() => undefined);
    ran.then(settle, reject);
    return done;
  }

  /** `waiting`'s wait passed before its turn came: it stops waiting, ends `waited`, and no run starts for it. */
  #waitedOut(waiting: Waiting): void {
    if (waiting.started || waiting.controller.signal.aborted) return;
    waiting.controller.abort();
    if (this.#waiting === waiting) this.#waiting = undefined;
    const waitedMs = Math.round(performance.now() - waiting.askedAt);
    const behind = this.#slots.pending;
    told(`${this.#root}: a check waited ${Math.round(waitedMs / 1000)} s behind ${behind} .rerail runs, its whole wait of ${waiting.waitMs} ms (its run's deadline): it was not run`);
    waiting.settle({ outcome: { status: "waited", waitedMs, waitMs: waiting.waitMs, behind }, before: undefined });
  }

  /** `waiting` ends now, run by none: the last session in the checkout let it go. */
  #letGo(waiting: Waiting): void {
    waiting.controller.abort();
    clearTimeout(waiting.timer);
    waiting.settle({ outcome: { status: "unrun", overBudget: false, message: this.#lost!.why }, before: undefined });
  }

  /** `waiting`'s run, its session's run before it ended: no later check joins it. */
  async #start(waiting: Waiting): Promise<RrSessionCheck> {
    if (this.#waiting === waiting) this.#waiting = undefined;
    if (waiting.controller.signal.aborted) return { outcome: this.#stoppedWaiting(), before: undefined };
    this.#leaveReplaced();
    const rules = ruleSetKey(waiting.rules);
    // A run of another rule set is a run of another program: a finding the last run's rules did not have is no change
    // an edit made.
    const before = this.#last?.rules === rules ? this.#last : undefined;
    const unrun = this.#unrun(waiting.rules, rules, before);
    if (unrun !== undefined) {
      clearTimeout(waiting.timer);
      return { outcome: unrun, before };
    }
    const startedAt = Date.now();
    const outcome = await this.#run(waiting, before);
    if (outcome.status === "left") return { outcome: this.#stoppedWaiting(), before };
    if (outcome.status !== "completed") return { outcome, before };
    this.#last = { findings: outcome.findings, failures: outcome.failures, paths: new Set(outcome.paths ?? []), startedAt, rules };
    const cold = waiting.cold ?? before === undefined;
    this.#lastWallMs = cold ? Infinity : outcome.wallMs;
    this.#startedAgainFor = undefined;
    if (cold) this.#measure(waiting.rules);
    return { outcome, before };
  }

  /** The end of a check that stopped waiting before its turn (its wait passed, or it was let go), which ended it then. */
  #stoppedWaiting(): RrUnrun {
    return { status: "unrun", overBudget: false, message: this.lost ?? "the check stopped waiting for its turn" };
  }

  /**
   * Why a check of the rule set `rules` (`ruleSet`) runs nothing, ending at once without a turn; undefined where it
   * takes one. Its rules are turned off for the repository (`#skippedStopped`): a run of them here passed a budget,
   * or it would be the first run of them here while another checkout's stop holds. Or the session was lost for a
   * reason no start lifts for them.
   */
  #unrun(ruleSet: RrRuleSet, rules: string, before: LastRun | undefined): RrUnrun | undefined {
    const lost = this.lost;
    const stopped = this.#retry?.stopped !== undefined && this.#retry.except === rules;
    if (lost !== undefined && !stopped && (this.#retry === undefined || this.#retry.except === rules))
      return { status: "unrun", overBudget: false, message: lost };
    return before === undefined || stopped ? this.#skippedStopped(ruleSet, rules) : undefined;
  }

  /**
   * Where the rule set `rules` (`ruleSet`) is turned off for the repository (`blockingStop`: a run of it over this
   * checkout or another passed a budget), its run here is not made: asked for, and again at its turn, since a run
   * ahead of it may have stopped the set meanwhile. The check is recorded as not checked, saying why and what to do.
   * The daemon's log is told once per stop.
   */
  #skippedStopped(ruleSet: RrRuleSet, rules: string): RrUnrun | undefined {
    const stop = blockingStop(this.#root, ruleSet);
    if (stop === undefined) return undefined;
    skippedFor(this.#root, ruleSet);
    const message = budgetStopMessage(stop, this.#root);
    const toldKey = `${rules}\0${stop.since}`;
    if (this.#toldSkipped !== toldKey) {
      this.#toldSkipped = toldKey;
      told(`${this.#root}: the run of ${ruleSet.policies.length} rule files is not made here, and their checks are recorded as not checked: ${message}`);
    }
    return { status: "unrun", overBudget: true, message };
  }

  /**
   * The cold run of `rules` completed: a check with nothing changed starts after it, the cheapest warm check there is
   * (decision 0729: the Python pack's 2.84 s, the three TypeScript-tree packs' 0.79 s, milliseconds on a small
   * checkout), and its time is what the next edit's check is judged by (`quickWithin`). Where a check was asked for
   * meanwhile, its run measures instead. It takes its own turn in the pool's queue, behind any run asked for meanwhile.
   */
  #measure(rules: RrRuleSet): void {
    if (this.#waiting === undefined) void this.check(rules, []).catch(() => undefined);
  }

  /**
   * `waiting`'s run in the session, once the pool's turn comes: a check after a completed run of its rules (`before`)
   * goes before the runs that read a checkout cold. Left where `waiting` stops waiting before its turn. A check whose
   * child was ended while it waited keeps its place, and its turn runs it cold (`#turn`).
   */
  async #run(waiting: Waiting, before: LastRun | undefined): Promise<RrCheckOutcome | LeftRunEnd> {
    this.#queued = waiting.controller;
    try {
      return await this.#slots.take(() => this.#turn(waiting, before), { signal: waiting.controller.signal, priority: before === undefined ? "run" : "check" });
    } finally {
      if (this.#queued === waiting.controller) this.#queued = undefined;
    }
  }

  /**
   * `waiting`'s run, its turn come; the session starts then on the first, or starts again where it was lost for a
   * reason a start lifts (`Retry`) and what it held fits; else the check runs nothing. A run with no run of its rules
   * before it on the child it runs on (`before` is no longer the checkout's last run where that child was ended while
   * it waited) reads the whole checkout cold for them (however much the repository's session kept of the files other
   * checkouts share with it): it is a first run, skipped where another checkout's passed a budget, takes a scan's
   * deadline, and a kill of it is a first run's; a run after one takes an edit's. A checkout removed by then
   * (`checkoutRemoved`) starts no child, and stops using the repository's session: the run fails with nothing read.
   */
  async #turn(waiting: Waiting, before: LastRun | undefined): Promise<RrCheckOutcome> {
    waiting.started = true;
    clearTimeout(waiting.timer);
    if (checkoutRemoved(this.#root)) {
      this.#leaveReplaced();
      return { status: "failed", message: `${this.#root} was removed` };
    }
    const rules = ruleSetKey(waiting.rules);
    if (this.lost !== undefined) {
      if (!this.#startsAgainFor(rules)) return this.#skippedStopped(waiting.rules, rules) ?? { status: "unrun", overBudget: false, message: this.lost };
      this.#startAgain(rules);
    }
    const cold = before === undefined || this.#last !== before;
    waiting.cold = cold;
    const skipped = cold ? this.#skippedStopped(waiting.rules, rules) : undefined;
    if (skipped !== undefined) return skipped;
    const session = this.#opened();
    const repository = this.#repository;
    if (session === undefined || repository === undefined) return { status: "failed", message: this.lost! };
    const deadlineMs = rrBudgets(cold ? undefined : CHECK_DEADLINE_MS).deadlineMs;
    const incremental = !cold && waiting.changedFiles !== undefined;
    const carriedDirty = [...this.#dirty];
    this.#dirty.clear();
    const changedFiles = incremental ? [...new Set([...waiting.changedFiles!, ...carriedDirty])] : undefined;
    repository.used();
    this.#running = true;
    let outcome: RrRunOutcome;
    try {
      const request: RrSessionRun = {
        policies: [...waiting.rules.policies],
        options: { ...waiting.rules.options },
        ...(changedFiles === undefined ? {} : { changedFiles }),
      };
      outcome = await session.run(this.#root, request, deadlineMs);
    } finally {
      this.#running = false;
    }
    if (outcome.status !== "completed" && !cold) {
      for (const path of changedFiles ?? carriedDirty) this.#dirty.add(path);
    }
    // Within the turn, so the run the pool starts next, another checkout's on the same child included, already knows
    // the child was ended and these rules passed a budget.
    if (outcome.status === "killed" && outcome.reason !== "aborted") this.#overBudget(session, repository, waiting.rules, rules, outcome.reason, outcome, cold);
    // Only a cold run that completes shows the set fits: a check after a completed run here reads what changed.
    else if (outcome.status === "completed" && cold) this.#stopCleared(waiting.rules);
    if (outcome.status === "failed") this.#runFailed(session, repository, outcome.message, rules);
    return outcome;
  }

  /**
   * A run of the rule set `rules` on `session`, the repository's child, ended `failed`. Where the child answered it
   * (the engine's error, or a panic it contained), the session's store may hold part of that run: the child is killed,
   * and every checkout that ran on it starts another; here the session is lost, so the checkout's edits go to the runs
   * after edits, and the next start (a rules load, or a check's turn) starts another, unless this was a session
   * started again for the same rules (`Retry`). A child lost already has nothing more to lose.
   */
  #runFailed(session: ResidentRrSession, repository: RepositoryRrSession, message: string, rules: string): void {
    if (session.lost !== undefined) return;
    const why = `a run of the .rerail session failed: ${message}`;
    if (this.#session === session) {
      this.#session = undefined;
      this.#last = undefined;
      this.#lost = { why, overBudget: undefined };
      this.#retry = { except: this.#startedAgainFor === rules ? rules : undefined, evicted: false };
    }
    repository.ended(session, this, `its run over ${this.#root} failed: ${message}`);
  }

  /**
   * A run of the rule set `rules` (`ruleSet`) on `session`, the repository's child, was killed at its deadline or its
   * memory cap, as `outcome` says: the set is turned off for the repository (`rememberStop`, decision 0796) until the
   * person acts, so every check of it here and in the repository's other checkouts is recorded as not checked, saying
   * why and what to do, with no run after edits. The session is lost here for those rules until then; every other
   * checkout that ran on the child starts another. The person's setting keeps the rules on. The daemon's log is told
   * once.
   */
  #overBudget(session: ResidentRrSession, repository: RepositoryRrSession, ruleSet: RrRuleSet, rules: string, reason: "deadline" | "memory", outcome: Extract<RrRunOutcome, { status: "killed" }>, cold: boolean): void {
    const passed = reason === "deadline" ? `passed its deadline of ${outcome.budgets.deadlineMs} ms` : `passed its memory cap of ${mib(outcome.budgets.memoryBytes)} MiB`;
    const run = cold ? "first run" : "check";
    const { stop } = rememberStop(this.#root, ruleSet, reason, outcome.budgets, cold ? undefined : CHECK_DEADLINE_MS);
    if (this.#session === session) {
      this.#session = undefined;
      this.#last = undefined;
      this.#lost = { why: `the .rerail session's ${run} ${passed}`, overBudget: ruleSet };
      this.#retry = { except: rules, evicted: false, stopped: ruleSet };
    }
    repository.ended(session, this, `its ${run} over ${this.#root} ${passed}`);
    told(`${this.#root}: the session's ${run} of ${ruleSet.policies.length} rule files was stopped after ${Math.round(outcome.wallMs / 1000)} s: it ${passed}, holding ${mib(outcome.peakRssBytes)} MiB at most; Rerail turned these rules off in every checkout of the repository at ${stop.repository}, their checks recorded as not checked, until the budget is raised, the rules change or Try again is chosen in the dashboard`);
  }

  /** A cold run of `ruleSet` completed here: the set fits, so where it was stopped for the repository the stop ends, and the daemon's log is told. */
  #stopCleared(ruleSet: RrRuleSet): void {
    if (clearStop(this.#root, ruleSet)) told(`${this.#root}: a run of ${ruleSet.policies.length} rule files that had passed a budget completed: they are checked again in every checkout of the repository`);
  }

  /**
   * Whether a start of the rule set `rules` starts the session again (`startsAgain`): where it was lost, it may, and
   * the repository's child lives or what it held fits.
   */
  #startsAgainFor(rules: string | undefined): boolean {
    if (this.#retry === undefined) return false;
    // A set stopped for its budget starts again once the person ended its stop.
    const stopped = this.#retry.stopped;
    if (this.#retry.except === rules && (stopped === undefined || blockingStop(this.#root, stopped) !== undefined)) return false;
    const repository = this.#repository;
    return repository === undefined || repository.live || this.#memory.fits(repository.size);
  }

  /** The session starts again for the rule set `rules`: its next run goes to the repository's child, a new one where none lives. */
  #startAgain(rules: string): void {
    if (this.#retry?.evicted === true) this.#startedAfterEviction = rules;
    this.#retry = undefined;
    this.#startedAgainFor = rules;
    this.#lost = undefined;
  }

  /**
   * Where the checkout's folder was removed, or replaced at its path, since it started using the repository's session,
   * the checkout it ran is no longer there: it stops using the session, and this run, with no run before it, starts
   * again in the session of the repository the folder there now belongs to. Where no other checkout uses the child, it
   * is closed, and would else hold on to what it kept of the files that were there.
   */
  #leaveReplaced(): void {
    const session = this.#session;
    // A lost session stays lost while sessions hold it (`lost`), its folder replaced or not.
    if (session === undefined || session.lost !== undefined || folderIdentity(this.#root) === this.#folder) return;
    void this.#leave();
  }

  /**
   * The checkout stops using the repository's session: its last run is dropped, and the child is killed where no other
   * checkout uses it. Resolves once that child has exited.
   */
  async #leave(): Promise<void> {
    const repository = this.#repository;
    this.#repository = undefined;
    this.#session = undefined;
    this.#last = undefined;
    await repository?.leave(this);
  }

  /**
   * The repository's child, started where none lives (`RepositoryRrSession.open`); undefined where it cannot start
   * (the reason in `#lost`).
   */
  #opened(): ResidentRrSession | undefined {
    if (this.#lost !== undefined) return undefined;
    if (this.#session !== undefined) return this.#session;
    try {
      this.#folder = folderIdentity(this.#root);
      this.#repository ??= repositoryRrSession(this.#memory, repositoryOf(this.#root), this.#open);
      this.#session = this.#repository.open(this);
    } catch (error) {
      this.#lost = { why: `the .rerail session could not start: ${error instanceof Error ? error.message : String(error)}`, overBudget: undefined };
    }
    return this.#session;
  }
}

const sessions = new Map<string, CheckoutRrSession>();

/** The session of the checkout at `root` in this process, held for one more of its sessions (`release` lets go). */
export function holdCheckoutRrSession(root: string): CheckoutRrSession {
  const key = resolve(root);
  let session = sessions.get(key);
  if (session === undefined) {
    session = new CheckoutRrSession(key);
    sessions.set(key, session);
  }
  session.hold();
  return session;
}
