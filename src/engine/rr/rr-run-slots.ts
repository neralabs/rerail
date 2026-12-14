/**
 * The `.rerail` pool of this process: one queue and one memory budget for every `.rerail` child it holds (decision
 * 0727). Together they take half the machine: one child computes at a time, on half the cores, and the children
 * together hold half the memory.
 *
 * The queue: one turn at a time, whatever asked for it: a checkout's run after edits (`rr-run-queue.ts`), an audit's
 * run (`rr-audit-run.ts`), a check of a checkout's resident session (`rr-checkout-session.ts`), or runs of two
 * checkouts. Each child may take half the machine's threads, so two computing side by side would take all of them.
 * A check of a resident session that has run its rules (`check`) goes before every run that reads a checkout cold
 * (`run`): a check rereads only what an edit changed and ends in about a second, while a cold run of a large checkout
 * may hold the turn for its whole deadline, so a ready checkout's check never waits behind another checkout's cold
 * runs, only behind the turn going on (decision 0781). Turns of one kind go in the order they are asked for. A run is
 * made only when its turn comes (`RrTurn.start`), so what it carries is decided then, not when it asked; its deadline
 * counts from its child's start; and a run aborted before its turn starts no child.
 *
 * A turn may say how long it waits at most (`TurnAsk.waitMs`, its run's own deadline): one whose turn has not come by
 * then ends `waited` and starts no child, so every run asked for ends within its wait and its deadline.
 *
 * The memory (`PoolMemory`): the resident session children, which live between their turns (one per repository, which
 * all its checkouts share: `rr-repository-session.ts`, counted once), and the child of the turn going on, summed from
 * their memory reports. Past the budget the least recently used resident session no check waits for is ended, then
 * the next, and only then those a check waits for, until the rest fit or only the turn's child is left, which its own
 * cap (the same budget) bounds. Each turn that starts first lets go of the resident children's removed checkouts
 * (`PoolMember.sweep`).
 */
import { rrMemoryBytes } from "./rr-budgets.js";
import { type RrRun, type RrRunOutcome, runRerailPolicies } from "./rr-runner.js";

/** A run its owner left: no child ran for it, or the one that did gave it nothing. */
export interface LeftRunEnd {
  readonly status: "left";
}

/**
 * A turn that did not come within its wait (`TurnAsk.waitMs`): no child started for it. How long it waited, its
 * wait, and how many turns went on or waited ahead of it when it gave up.
 */
export interface RrWaited {
  readonly status: "waited";
  readonly waitedMs: number;
  readonly waitMs: number;
  readonly behind: number;
}

/** How a run ended for its owner: the runner's outcome, `left` when the owner left it, or `waited` (`RrWaited`). */
export type RrRunEnd = RrRunOutcome | LeftRunEnd | RrWaited;

/** A run its owner left: no child ran for it, or the one that did gave it nothing. */
export const LEFT_RUN: LeftRunEnd = { status: "left" };

/** The outcome of a turn with nothing left to run: nothing found, no child started. */
export const NOTHING_RUN: RrRunOutcome = { status: "completed", findings: [], failures: [], files: 0, wallMs: 0, peakRssBytes: 0 };

/** Whether `end` is that of a run its owner left, or whose child was stopped on purpose: no outcome of its rules. */
export function leftRun(end: RrRunEnd): end is LeftRunEnd | Extract<RrRunOutcome, { status: "killed" }> & { reason: "aborted" } {
  return end.status === "left" || (end.status === "killed" && end.reason === "aborted");
}

/**
 * Which turns go first: `check`, a check of a resident session after a completed run of the same rules, which reads
 * again only what changed; `run`, any run that reads a checkout cold (a session's first run, a run after edits, an
 * audit's run).
 */
export type TurnPriority = "check" | "run";

/** How a turn asks for its place: what stops it, which turns it goes before (`run` by default), and its longest wait. */
export interface TurnAsk {
  readonly signal?: AbortSignal | undefined;
  readonly priority?: TurnPriority | undefined;
  /** How long the turn waits for its start at most, from its ask; none: until it comes. */
  readonly waitMs?: number | undefined;
}

/** A run waiting for its turn: how it asks, and how to make it once its turn comes (undefined: nothing to run). */
export interface RrTurn extends TurnAsk {
  start(): RrRun | undefined;
}

/** How far the pool's children are past their memory budget when it ends one: what they held, the budget, and how many. */
export interface PoolPressure {
  readonly heldBytes: number;
  readonly budgetBytes: number;
  readonly children: number;
}

/** What the pool's memory budget needs of a child it counts: a repository's resident session, or the turn's child. */
export interface PoolMember {
  /** Whether its child lives: started, and neither lost nor closed. */
  readonly live: boolean;
  /** Whether it holds the pool's turn: its child computes, and is never ended for the budget. */
  readonly busy: boolean;
  /** Whether a check waits for its next run: it is ended for the budget only after every member none waits for. */
  readonly wanted: boolean;
  /** Ends its child, which the budget no longer counts, the pool's children being as `pressure` says. */
  evict(pressure: PoolPressure): void;
  /** A turn starts: a member lets go of its removed checkouts, and of its child with the last. */
  sweep(): void;
}

/**
 * The memory budget of the pool's children together (`rrMemoryBytes`: half the physical memory, or
 * `RERAIL_RR_MEMORY_MB`). Each child's memory reports (every 200 ms) are summed, and when the sum passes the budget
 * the least recently used member that neither holds the turn nor is wanted by a check is ended, then the next, then
 * those a check waits for, until the rest fit or only the turn's child is left.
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

  /** `member`'s child holds `bytes` now: past the budget, members not busy are ended, those no check wants first. */
  measured(member: PoolMember, bytes: number): void {
    this.#held.set(member, bytes);
    const budgetBytes = this.#budget();
    const heldBytes = this.#total();
    let over = heldBytes - budgetBytes;
    if (over <= 0) return;
    const pressure: PoolPressure = { heldBytes, budgetBytes, children: this.#held.size };
    for (const wanted of [false, true]) {
      for (const [held, heldBytes] of [...this.#held]) {
        if (over <= 0) return;
        if (held.busy || held.wanted !== wanted) continue;
        this.#held.delete(held);
        over -= heldBytes;
        held.evict(pressure);
      }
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

  /** A turn starts: each member not holding it lets its child go where its checkout was removed. */
  sweep(): void {
    for (const member of [...this.#held.keys()]) if (!member.busy) member.sweep();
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

/** A turn asked for and not begun: which turns it goes before, and how to begin it. */
interface Queued {
  readonly priority: TurnPriority;
  begin(): void;
}

/** The pool's queue and memory: runs with `run`, one turn at a time, checks first, each kind in the order asked. */
export class RrRunSlots {
  readonly memory: PoolMemory;
  readonly #run: (run: RrRun) => Promise<RrRunOutcome>;
  readonly #maxConcurrent: number;
  readonly #queue: Queued[] = [];
  /** How many turns are running now. */
  #active = 0;

  constructor(run: (run: RrRun) => Promise<RrRunOutcome> = runRerailPolicies, memory: PoolMemory = new PoolMemory(), maxConcurrent = 1) {
    this.#run = run;
    this.memory = memory;
    this.#maxConcurrent = Math.max(1, Math.floor(maxConcurrent));
  }

  /** How many turns this pool runs at once. */
  get maxConcurrent(): number {
    return this.#maxConcurrent;
  }

  /** How many turns go on or wait: none, and a turn asked for now starts at once. */
  get pending(): number {
    return this.#queue.length + this.#active;
  }

  /** How many turns a turn of `priority` asked for now would start after: blocking active turns and those waiting before it. */
  ahead(priority: TurnPriority): number {
    const before = priority === "check" ? this.#queue.filter(queued => queued.priority === "check").length : this.#queue.length;
    const busyBlocking = Math.max(0, this.#active - (this.#maxConcurrent - 1));
    return before + busyBlocking;
  }

  /**
   * `turn`'s run, made and started once its turn comes. A turn aborted before then settles at once as `left` and starts
   * no child; one not begun within its wait settles `waited` and starts none either.
   */
  async run(turn: RrTurn): Promise<RrRunEnd> {
    if (turn.signal?.aborted === true) return LEFT_RUN;
    const { promise: aborted, resolve: abort } = Promise.withResolvers<RrRunEnd>();
    turn.signal?.addEventListener("abort", () => abort(LEFT_RUN), { once: true });
    return await Promise.race([this.take(() => this.#runTurn(turn), turn), aborted]);
  }

  /**
   * `job` once its turn comes: after the turn going on, the checks asked before it and, for a `run`, every turn asked
   * before it. The turns behind it wait for its end. Aborted before it begins it settles `left`, and not begun within
   * `ask.waitMs` it settles `waited`: `job` is not called.
   */
  take<T>(job: () => Promise<T>, ask: TurnAsk = {}): Promise<T | LeftRunEnd | RrWaited> {
    const { signal, priority = "run", waitMs } = ask;
    if (signal?.aborted === true) return Promise.resolve(LEFT_RUN);
    const { promise, resolve, reject } = Promise.withResolvers<T | LeftRunEnd | RrWaited>();
    const askedAt = performance.now();
    let timer: NodeJS.Timeout | undefined;
    const leave = (end: LeftRunEnd | RrWaited | undefined): void => {
      clearTimeout(timer);
      signal?.removeEventListener("abort", aborted);
      const index = this.#queue.indexOf(queued);
      if (index === -1) return;
      this.#queue.splice(index, 1);
      if (end !== undefined) resolve(end);
    };
    const aborted = (): void => leave(LEFT_RUN);
    const queued: Queued = {
      priority,
      begin: () => {
        leave(undefined);
        this.#active += 1;
        void Promise.resolve().then(job).finally(() => {
          this.#active -= 1;
          this.#next();
        }).then(resolve, reject);
      },
    };
    signal?.addEventListener("abort", aborted, { once: true });
    if (waitMs !== undefined) {
      timer = setTimeout(() => leave({ status: "waited", waitedMs: Math.round(performance.now() - askedAt), waitMs, behind: this.pending - 1 }), waitMs);
      timer.unref();
    }
    this.#queue.push(queued);
    this.#next();
    return promise;
  }

  /** Begins waiting turns while capacity remains: the first check waiting, else the first turn waiting. */
  #next(): void {
    while (this.#active < this.#maxConcurrent && this.#queue.length > 0) {
      const check = this.#queue.find(queued => queued.priority === "check");
      const queued = check ?? this.#queue[0]!;
      this.memory.sweep();
      queued.begin();
    }
  }

  /** `turn`'s run, its turn come, its child counted in the pool's memory: none when it was aborted meanwhile or has nothing left to run. */
  async #runTurn(turn: RrTurn): Promise<RrRunEnd> {
    if (turn.signal?.aborted === true) return LEFT_RUN;
    const run = turn.start();
    if (run === undefined) return NOTHING_RUN;
    const child: PoolMember = { live: true, busy: true, wanted: false, evict: () => undefined, sweep: () => undefined };
    try {
      return await this.#run({ ...run, reported: bytes => this.memory.measured(child, bytes) });
    } finally {
      this.memory.left(child);
    }
  }
}

/** The pool of this process: every `.rerail` run of the process takes its turn here. */
export const PROCESS_SLOTS = new RrRunSlots();
