/**
 * One `.rerail` run at a time per checkout, for the edits of every session working in it (plan decision 10). Each
 * session's checks of the checkout are an owner: it says it has work (`want`), and when a run starts it hands over
 * what it has gathered by then (`claim`).
 *
 * A run costs tens of seconds and gigabytes, so it does not start on the first write of a burst: it asks for its turn
 * (`rr-run-slots.ts`) once the checkout has had no further write for the quiet period, or at once when the agent's
 * turn ends (`flush`). Its owners hand over their edits only when that turn comes, so writes made while it waits for
 * the turn (behind a scan's run, say) join it, and a queued run is never run in a form newer edits made stale. Writes
 * made while it runs go to the next run. A run waits for its turn no longer than its deadline (decision 0781): where
 * it did not start by then, each owner waiting for it records its gathered edits as not checked (`missed`).
 */
import { resolve } from "node:path";
import { checkoutRecords } from "../catalog/checkouts/checkout-removal.js";
import { turnWaitMs } from "./rr-budgets.js";
import type { RrRun } from "./rr-runner.js";
import { LEFT_RUN, PROCESS_SLOTS, type RrRunEnd, type RrRunSlots, type RrWaited } from "./rr-run-slots.js";

/** What an owner hands a run as its turn comes: the policies its files need, and where the run's end goes. */
export interface RrClaim {
  /** The rule files to run (absolute). */
  readonly policies: readonly string[];
  /** The repository's option values, by rule file, for the rules it sets any for (`rrRunOptions`). */
  readonly options: Readonly<Record<string, Readonly<Record<string, unknown>>>>;
  /** Called once, with how the run ended; `left` when the owner left the run before it ended. */
  settle(end: RrRunEnd): void;
}

/** A session's checks of the checkout, as the queue sees them. */
export interface RrRunOwner {
  /** What the owner has gathered for a run starting now; undefined when it has nothing to run now. */
  claim(): RrClaim | undefined;
  /** The run it waited for did not start within its wait (`waited`): what it gathered is not run. */
  missed(waited: RrWaited): void;
}

/** When a queue's runs start and how long each may take. */
export interface RrRunTiming {
  readonly deadlineMs: number;
  /** How long the checkout must go without a write before a queued run starts. */
  readonly quietMs: number;
}

/** A run asked for: the claims its owners handed over when its turn came (none before), and what stops it. */
type Running = { readonly claims: Map<RrRunOwner, RrClaim>; readonly controller: AbortController; started: boolean };

/** The queue of the checkout at `root`, running each run with `run`. */
export class RrRunQueue {
  readonly #root: string;
  readonly #timing: RrRunTiming;
  readonly #slots: RrRunSlots;
  readonly #waiting = new Set<RrRunOwner>();
  #running: Running | undefined;
  #timer: NodeJS.Timeout | undefined;
  #lastWriteAt = 0;
  /** Set when the turn ended with work waiting: the next run starts without waiting for quiet. */
  #flushed = false;

  constructor(root: string, timing: RrRunTiming, slots: RrRunSlots = PROCESS_SLOTS) {
    this.#root = root;
    this.#timing = timing;
    this.#slots = slots;
  }

  /** `owner` wrote files it has gathered: it joins the next run, which starts once the checkout is quiet. */
  want(owner: RrRunOwner): void {
    this.#flushed = false;
    this.rejoin(owner);
  }

  /**
   * `owner` gathered again files a run did not check (a retry): it joins the next run as a write does, but a retry is
   * no write of the agent's, so a run the turn's end asked for (`flush`) still starts at once.
   */
  rejoin(owner: RrRunOwner): void {
    this.#waiting.add(owner);
    this.#lastWriteAt = performance.now();
    this.#schedule();
  }

  /** The agent's turn ended: a queued run starts now, or right after the one going on. */
  flush(): void {
    this.#flushed = true;
    this.#schedule();
  }

  /**
   * `owner` leaves: it joins no later run, and a run it is in settles its claim `left` now. The running child is
   * killed when no other owner is left in it; a run still waiting for its turn with no owner left waiting is dropped.
   */
  leave(owner: RrRunOwner): void {
    this.#waiting.delete(owner);
    const running = this.#running;
    if (running === undefined) return;
    if (!running.started) {
      if (this.#waiting.size === 0) running.controller.abort();
      return;
    }
    const claim = running.claims.get(owner);
    if (claim === undefined) return;
    running.claims.delete(owner);
    claim.settle(LEFT_RUN);
    if (running.claims.size === 0) running.controller.abort();
  }

  /** Sets the next run to start once quiet (or at once, flushed), unless one is going on or none is wanted. */
  #schedule(): void {
    clearTimeout(this.#timer);
    this.#timer = undefined;
    if (this.#running !== undefined || this.#waiting.size === 0) return;
    const wait = this.#flushed ? 0 : this.#lastWriteAt + this.#timing.quietMs - performance.now();
    this.#timer = setTimeout(() => this.#startNext(), Math.max(0, wait));
    this.#timer.unref();
  }

  /** Asks for a run's turn; its owners hand over their edits when the turn comes (`#request`). */
  #startNext(): void {
    this.#timer = undefined;
    this.#flushed = false;
    if (this.#waiting.size === 0) return;
    const running: Running = { claims: new Map(), controller: new AbortController(), started: false };
    this.#running = running;
    void this.#runOnce(running)
      .catch(error => report("a .rerail run after edits failed", error))
      .finally(() => {
        this.#running = undefined;
        this.#schedule();
      });
  }

  /**
   * What each waiting owner hands the run; an owner whose claim throws is left out of it, its error logged. They leave
   * the line first, so one that asks again as it claims (a retry of a check that could not start) joins the next run.
   */
  #claim(running: Running): void {
    const owners = [...this.#waiting];
    this.#waiting.clear();
    for (const owner of owners) {
      try {
        const claim = owner.claim();
        if (claim !== undefined) running.claims.set(owner, claim);
      } catch (error) {
        report("a session's edits could not join a .rerail run", error);
      }
    }
  }

  async #runOnce(running: Running): Promise<void> {
    const turn = { signal: running.controller.signal, waitMs: turnWaitMs(this.#timing.deadlineMs), start: () => this.#request(running) };
    const outcome = await this.#slots.run(turn).catch((error: unknown): RrRunEnd => ({ status: "failed", message: String(error) }));
    if (outcome.status === "waited") return this.#missed(outcome);
    // Each claim settles on its own: one that throws leaves the others' audits to finish.
    for (const claim of running.claims.values()) {
      try {
        claim.settle(outcome);
      } catch (error) {
        report("a .rerail run's outcome was not recorded", error);
      }
    }
  }

  /**
   * The run did not start within its wait: each owner waiting for it records what it gathered as not checked. They leave
   * the line first, so one that asks again as it is told (a retry) joins the next run.
   */
  #missed(waited: RrWaited): void {
    process.stderr.write(`rerail: .rerail: ${this.#root}: a run after edits waited ${Math.round(waited.waitedMs / 1000)} s behind ${waited.behind} .rerail runs, its whole wait of ${waited.waitMs} ms (its deadline): it was not run\n`);
    const owners = [...this.#waiting];
    this.#waiting.clear();
    for (const owner of owners) {
      try {
        owner.missed(waited);
      } catch (error) {
        report("a .rerail run's outcome was not recorded", error);
      }
    }
  }

  /** The run of what the waiting owners hand over now its turn has come; undefined when none has a policy to run. */
  #request(running: Running): RrRun | undefined {
    running.started = true;
    this.#claim(running);
    const claims = [...running.claims.values()];
    const policies = [...new Set(claims.flatMap(claim => claim.policies))].sort();
    if (policies.length === 0) return undefined;
    // Every session of the checkout reads one repository's settings, so a rule's values are the same in each claim.
    const options = Object.assign({}, ...claims.map(claim => claim.options)) as Record<string, Readonly<Record<string, unknown>>>;
    return { root: this.#root, policies, options, deadlineMs: this.#timing.deadlineMs, signal: running.controller.signal };
  }
}

/** Writes `what` and `error` to the daemon's log. */
function report(what: string, error: unknown): void {
  process.stderr.write(`rerail: ${what}: ${error instanceof Error ? error.message : String(error)}\n`);
}

const queues = new Map<string, RrRunQueue>();
// Drop the lookup, not the claims. Their owners still settle them through the queue they joined.
checkoutRecords(queues);

/**
 * The queue of the checkout at `root` in this process, made on first use with `timing`; every session of this process
 * working in the checkout shares it.
 */
export function rrRunQueue(root: string, timing: RrRunTiming): RrRunQueue {
  const key = resolve(root);
  let queue = queues.get(key);
  if (queue === undefined) {
    queue = new RrRunQueue(key, timing);
    queues.set(key, queue);
  }
  return queue;
}
