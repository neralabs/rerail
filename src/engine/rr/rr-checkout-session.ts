/**
 * A checkout's resident `.rerail` session as every session of this process working in the checkout shares it
 * (decision 0727). It opens when the checkout's rules load, and its first run reads the whole checkout then, in the
 * background; each check after an edit is a run of the same session, which reads again only what changed. Runs go one
 * at a time: the checks asked for while one runs share the next, which starts once it ends, so a run never reads the
 * checkout as it was before a check was asked for.
 *
 * Each run is of every active `.rerail` rule of the checkout, whichever files changed: the session keeps its work
 * under the program it ran, so a run of other rules would compute again what the last one kept.
 */
import { statSync } from "node:fs";
import { resolve } from "node:path";
import type { RrFinding } from "../native/native.js";
import { rrBudgets } from "./rr-budgets.js";
import { RrSession, type RrSessionRun } from "./rr-session.js";
import type { RrRunOutcome } from "./rr-runner.js";

/** What the checkout's runs need of its resident session (`RrSession`): a test gives a fake. */
export interface ResidentRrSession {
  readonly lost: string | undefined;
  run(run: RrSessionRun, deadlineMs: number): Promise<RrRunOutcome>;
  /** Kills its child; resolves once the child has exited. */
  close(): Promise<void>;
}

/** The resident session of the checkout at `root`, its child started now with the runner's budgets (`rrBudgets`). */
function startSession(root: string): ResidentRrSession {
  return new RrSession(root, rrBudgets());
}

/** The rules a run of the session carries: their files and the repository's option values (`rrRunPolicies`, `rrRunOptions`). */
export interface RrRuleSet {
  readonly policies: readonly string[];
  readonly options: Readonly<Record<string, Readonly<Record<string, unknown>>>>;
}

/**
 * A completed run's findings, the files it read, and when it started (epoch ms): a file it read and nothing wrote since
 * then was read as it is now.
 */
export interface RrSessionFindings {
  readonly findings: readonly RrFinding[];
  readonly paths: ReadonlySet<string>;
  readonly startedAt: number;
}

/**
 * A check's run: how it ended, and the completed run before it of the same rules (none for the first, and none after
 * the rules changed), which its changes are against.
 */
export interface RrSessionCheck {
  readonly outcome: RrRunOutcome;
  readonly before: RrSessionFindings | undefined;
}

/** The last completed run: its findings, and the rule set it carried (`ruleSetKey`). */
interface LastRun extends RrSessionFindings {
  readonly rules: string;
}

/**
 * How long a check's run may take: 5 minutes, as a run after edits may (`rr-edit-runs.ts`). Past it the session is
 * lost and the checkout's edits go back to runs with nothing kept. `RERAIL_RR_DEADLINE_MS` replaces it.
 */
const CHECK_DEADLINE_MS = 5 * 60_000;

/**
 * How much sooner than a boundary's wait the last check must have ended for the next to be waited for: 150 ms, for
 * what a check costs around its run (the hook's own work, reading the files, the steer) and for its run's spread from
 * check to check (the JavaScript pack's checks on a 600-file checkout: 0.73–0.78 s), so a pack whose checks end near
 * a hook's second is not waited for at one edit and left overdue at the next.
 */
const QUICK_MARGIN_MS = 150;

/** A run asked for and not started yet: the rules it will carry (the newest asked), and its end. */
interface Waiting {
  rules: RrRuleSet;
  readonly done: Promise<RrSessionCheck>;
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

export class CheckoutRrSession {
  readonly #root: string;
  readonly #open: (root: string) => ResidentRrSession;
  #session: ResidentRrSession | undefined;
  /** The checkout's folder as the session's child started (`folderIdentity`). */
  #folder: string | undefined;
  /** Why no session runs here: it could not start, or it was lost. */
  #lost: string | undefined;
  #holders = 0;
  /** The last completed run. */
  #last: LastRun | undefined;
  /** How long the last run took after an earlier one of the same rules: 0 until one has, since a first run is cold. */
  #lastWallMs = 0;
  /** Whether the session was lost to a run that failed (`#runFailed`): the next rules load starts another (`warm`). */
  #failed = false;
  /** The rule set the newest run asked for carries. */
  #asked: string | undefined;
  #waiting: Waiting | undefined;
  /** The last run asked for, settled once it has ended. */
  #tail: Promise<unknown> = Promise.resolve();

  constructor(root: string, start: (root: string) => ResidentRrSession = startSession) {
    this.#root = root;
    this.#open = start;
  }

  /** Why the checkout's edits are not checked in the session: it could not start or was lost. Undefined while it can run. */
  get lost(): string | undefined {
    return this.#lost ?? this.#session?.lost;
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
   * Whether a boundary that waits `waitMs` for an edit's checks (the host's cap) may wait for a check here: the session
   * is ready, and its last run after an earlier one of the same rules ended within that wait, `QUICK_MARGIN_MS` to
   * spare. A check that cannot end within it would cost the boundary its whole wait for nothing, and one left going
   * past a boundary's wait makes the session's later boundaries answer without waiting for any edit's check, JSON ones
   * included, until it ends.
   */
  quickWithin(waitMs: number): boolean {
    return this.ready && this.#lastWallMs + QUICK_MARGIN_MS <= waitMs;
  }

  /** One more session of this process works in the checkout. */
  hold(): void {
    this.#holders += 1;
  }

  /**
   * A session that worked in the checkout ended; with the last, the session's child is killed and its state dropped,
   * and no run starts here again (a run asked for before ends failed). Resolves once that child has exited.
   */
  async release(): Promise<void> {
    this.#holders -= 1;
    if (this.#holders > 0) return;
    const session = this.#session;
    this.#session = undefined;
    this.#last = undefined;
    this.#failed = false;
    this.#lost = "the sessions that worked in the checkout ended";
    sessions.delete(this.#root);
    await session?.close();
  }

  /**
   * The checkout's rules are `rules` now: where the session's runs carry another set (or none yet), a run of them
   * starts in the background, so the next check finds them warm. Its findings go to no one. A session lost to a run
   * that failed starts again here. Resolves once the newest run asked for has ended, however it ended.
   */
  warm(rules: RrRuleSet): Promise<void> {
    if (rules.policies.length === 0) return Promise.resolve();
    if (this.#failed) this.#startAgain();
    if (this.#asked !== ruleSetKey(rules)) void this.check(rules).catch(() => undefined);
    return this.#tail.then(() => undefined);
  }

  /**
   * A run of `rules` that starts once the run going on (if any) ends: the run every check asked for meanwhile shares,
   * carrying the newest rules asked. Its outcome, with the completed run before it.
   */
  check(rules: RrRuleSet): Promise<RrSessionCheck> {
    this.#asked = ruleSetKey(rules);
    if (this.#waiting !== undefined) {
      this.#waiting.rules = rules;
      return this.#waiting.done;
    }
    const waiting: Waiting = { rules, done: this.#tail.then(() => this.#start(waiting)) };
    this.#waiting = waiting;
    this.#tail = waiting.done.catch(() => undefined);
    return waiting.done;
  }

  /** `waiting`'s run, its turn come: no later check joins it. */
  async #start(waiting: Waiting): Promise<RrSessionCheck> {
    if (this.#waiting === waiting) this.#waiting = undefined;
    this.#leaveReplaced();
    const rules = ruleSetKey(waiting.rules);
    // A run of another rule set is a run of another program: a finding the last run's rules did not have is no change
    // an edit made.
    const before = this.#last?.rules === rules ? this.#last : undefined;
    const startedAt = Date.now();
    const outcome = await this.#run(waiting.rules, before);
    if (outcome.status === "failed") this.#runFailed(outcome.message);
    if (outcome.status !== "completed") return { outcome, before };
    this.#last = { findings: outcome.findings, paths: new Set(outcome.paths ?? []), startedAt, rules };
    // A run of rules the session has not run reads every file cold for them: what a check costs is what a run after
    // it costs, unknown until one has run.
    this.#lastWallMs = before === undefined ? 0 : outcome.wallMs;
    return { outcome, before };
  }

  /**
   * A run in the session, which starts here on the first; a failed run when none can start. A run with no run of its
   * rules `before` it reads the whole checkout cold for them: it takes a scan's deadline; a run after one an edit's.
   */
  async #run(rules: RrRuleSet, before: LastRun | undefined): Promise<RrRunOutcome> {
    const session = this.#opened();
    if (session === undefined) return { status: "failed", message: this.#lost! };
    const deadlineMs = rrBudgets(before === undefined ? undefined : CHECK_DEADLINE_MS).deadlineMs;
    return await session.run({ policies: [...rules.policies], options: { ...rules.options } }, deadlineMs);
  }

  /**
   * A run ended `failed`. Where the session's child answered it (the engine's error, or a panic it contained), the
   * session's store may hold part of that run: the session is lost and its child killed, so the checkout's edits go
   * to the runs after edits, and the next rules load starts another (`warm`). A session lost already, or none started,
   * has nothing more to lose.
   */
  #runFailed(message: string): void {
    const session = this.#session;
    if (session === undefined || session.lost !== undefined) return;
    this.#session = undefined;
    this.#last = undefined;
    this.#lost = `a run of the .rerail session failed: ${message}`;
    this.#failed = true;
    void session.close();
  }

  /** The session lost to a run that failed starts again: its next run starts a new child, which reads cold. */
  #startAgain(): void {
    this.#failed = false;
    this.#lost = undefined;
    this.#asked = undefined;
    this.#lastWallMs = 0;
  }

  /**
   * Where the checkout's folder was removed, or replaced at its path, since the session's child started, that child's
   * session is of a checkout no longer there: it is closed, and this run starts another, which reads the folder there
   * now cold, with no run before it. A child left running would hold on to what it kept of the files that were there.
   */
  #leaveReplaced(): void {
    const session = this.#session;
    // A lost session stays lost while sessions hold it (`lost`), its folder replaced or not.
    if (session === undefined || session.lost !== undefined || folderIdentity(this.#root) === this.#folder) return;
    this.#session = undefined;
    this.#last = undefined;
    this.#lastWallMs = 0;
    void session.close();
  }

  /** The session, its child started on first use; undefined where it cannot start (the reason in `#lost`). */
  #opened(): ResidentRrSession | undefined {
    if (this.#lost !== undefined) return undefined;
    if (this.#session !== undefined) return this.#session;
    try {
      this.#folder = folderIdentity(this.#root);
      this.#session = this.#open(this.#root);
    } catch (error) {
      this.#lost = `the .rerail session could not start: ${error instanceof Error ? error.message : String(error)}`;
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
