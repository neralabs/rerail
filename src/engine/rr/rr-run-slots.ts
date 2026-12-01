/**
 * The `.rerail` pool of this process: one queue and one memory budget for every `.rerail` child it holds (decision
 * 0727). Together they take half the machine: one child computes at a time, on half the cores, and the children
 * together hold half the memory.
 *
 * The queue: one turn at a time, whatever asked for it: a checkout's run after edits (`rr-run-queue.ts`), an audit's
 * run (`rr-audit-run.ts`), a check of a checkout's resident session (`rr-checkout-session.ts`), or runs of two
 * checkouts. Each child may take half the machine's threads, so two computing side by side would take all of them.
 * Turns are taken in the order they are asked for. A run is made only when its turn comes (`RrTurn.start`), so what
 * it carries is decided then, not when it asked; its deadline counts from its child's start; and a run aborted before
 * its turn starts no child.
 *
 * The memory (`PoolMemory`): the resident session children, which live between their turns, and the child of the
 * turn going on, summed from their memory reports. Past the budget the least recently used resident session is
 * ended, then the next, until the rest fit or only the turn's child is left, which its own cap (the same budget)
 * bounds.
 */
import { rrMemoryBytes } from "./rr-budgets.js";
import { type RrRun, type RrRunOutcome, runRerailPolicies } from "./rr-runner.js";

/** How a run ended for its owner: the runner's outcome, or `left` when the owner left it before it ended or began. */
export type RrRunEnd = RrRunOutcome | { status: "left" };

/** A run its owner left: no child ran for it, or the one that did gave it nothing. */
export const LEFT_RUN: RrRunEnd = { status: "left" };

/** The outcome of a turn with nothing left to run: nothing found, no child started. */
export const NOTHING_RUN: RrRunOutcome = { status: "completed", findings: [], failures: [], files: 0, wallMs: 0, peakRssBytes: 0 };

/** Whether `end` is that of a run its owner left, or whose child was stopped on purpose: no outcome of its rules. */
export function leftRun(end: RrRunEnd): end is { status: "left" } | Extract<RrRunOutcome, { status: "killed" }> & { reason: "aborted" } {
  return end.status === "left" || (end.status === "killed" && end.reason === "aborted");
}

/** A run waiting for its turn: what stops it, and how to make it once its turn comes (undefined: nothing to run). */
export interface RrTurn {
  readonly signal?: AbortSignal | undefined;
  start(): RrRun | undefined;
}

/** What the pool's memory budget needs of a child it counts: a checkout's resident session, or the turn's child. */
export interface PoolMember {
  /** Whether its child lives: started, and neither lost nor closed. */
  readonly live: boolean;
  /** Whether it holds the pool's turn: its child computes, and is never ended for the budget. */
  readonly busy: boolean;
  /** Ends its child, which the budget no longer counts. */
  evict(): void;
}

/**
 * The memory budget of the pool's children together (`rrMemoryBytes`: half the physical memory, or
 * `RERAIL_RR_MEMORY_MB`). Each child's memory reports (every 200 ms) are summed, and when the sum passes the budget
 * the least recently used member not holding the turn is ended, then the next, until the rest fit or only the turn's
 * child is left.
 */
export class PoolMemory {
  readonly #budget: () => number;
  /** Each member's last reported memory, the least recently used first. */
  readonly #held = new Map<PoolMember, number>();

  constructor(budget: () => number = rrMemoryBytes) {
    this.#budget = budget;
  }

  /** `member` starts a run: it is the most recently used. */
  used(member: PoolMember): void {
    const bytes = this.#held.get(member) ?? 0;
    this.#held.delete(member);
    this.#held.set(member, bytes);
  }

  /** `member`'s child holds `bytes` now: past the budget, the least recently used members not busy are ended. */
  measured(member: PoolMember, bytes: number): void {
    this.#held.set(member, bytes);
    let over = this.#total() - this.#budget();
    for (const [held, heldBytes] of this.#held) {
      if (over <= 0) return;
      if (held.busy) continue;
      this.#held.delete(held);
      over -= heldBytes;
      held.evict();
    }
  }

  /** `member`'s child is gone: its memory no longer counts. */
  left(member: PoolMember): void {
    this.#held.delete(member);
  }

  /** Whether a child of `bytes` fits beside what the members' children hold now. */
  fits(bytes: number): boolean {
    return this.#total() + bytes <= this.#budget();
  }

  /** What the live members' children hold together; a member whose child is gone is dropped. */
  #total(): number {
    let total = 0;
    for (const [member, bytes] of this.#held) {
      if (member.live) total += bytes;
      else this.#held.delete(member);
    }
    return total;
  }
}

/** The pool's queue and memory: runs with `run`, one turn at a time, in the order they are asked for. */
export class RrRunSlots {
  readonly memory: PoolMemory;
  readonly #run: (run: RrRun) => Promise<RrRunOutcome>;
  /** The last turn asked for, settled once it has ended: the next waits for it. */
  #tail: Promise<unknown> = Promise.resolve();
  #pending = 0;

  constructor(run: (run: RrRun) => Promise<RrRunOutcome> = runRerailPolicies, memory: PoolMemory = new PoolMemory()) {
    this.#run = run;
    this.memory = memory;
  }

  /** How many turns go on or wait: none, and a turn asked for now starts at once. */
  get pending(): number {
    return this.#pending;
  }

  /**
   * `turn`'s run, made and started once every turn asked for before it has ended. A turn aborted before then settles
   * at once as `left` and starts no child; the turns behind it still wait for the turn ahead of it.
   */
  async run(turn: RrTurn): Promise<RrRunEnd> {
    if (turn.signal?.aborted === true) return LEFT_RUN;
    const { promise: aborted, resolve: abort } = Promise.withResolvers<RrRunEnd>();
    turn.signal?.addEventListener("abort", () => abort(LEFT_RUN), { once: true });
    return await Promise.race([this.take(() => this.#runTurn(turn)), aborted]);
  }

  /** `job` once every turn asked for before it has ended: the turns asked for after it wait for its end. */
  take<T>(job: () => Promise<T>): Promise<T> {
    this.#pending += 1;
    const taken = this.#tail.then(job).finally(() => {
      this.#pending -= 1;
    });
    this.#tail = taken.catch(() => undefined);
    return taken;
  }

  /** `turn`'s run, its turn come, its child counted in the pool's memory: none when it was aborted meanwhile or has nothing left to run. */
  async #runTurn(turn: RrTurn): Promise<RrRunEnd> {
    if (turn.signal?.aborted === true) return LEFT_RUN;
    const run = turn.start();
    if (run === undefined) return NOTHING_RUN;
    const child: PoolMember = { live: true, busy: true, evict: () => undefined };
    try {
      return await this.#run({ ...run, reported: bytes => this.memory.measured(child, bytes) });
    } finally {
      this.memory.left(child);
    }
  }
}

/** The pool of this process: every `.rerail` run of the process takes its turn here. */
export const PROCESS_SLOTS = new RrRunSlots();
