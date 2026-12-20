/**
 * The fast lane for file-local `.rerail` rules: a small fixed pool of 1-thread resident `RrSession` child processes
 * (`localWorkerCount`, `localWorkerBudgets`) that evaluate only the edited file(s) (`inputFiles`) outside
 * `PROCESS_SLOTS`.
 *
 * Unlike the cross-file repository session (`rr-repository-session.ts`), a file-local worker reads no whole checkout,
 * needs no cold first run, and never waits behind another checkout's or repository's whole-checkout warmup. Each
 * worker keeps compiled programs hot in `RrSession` and holds only the recently checked files in memory; it counts in
 * `PoolMemory` so total `.rerail` memory stays bounded, and is evicted only after idle cross-file sessions. A worker
 * that fails or is killed is dropped and replaced lazily on the next check without locking out later checks.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { localColdDeadlineMs, localWorkerBudgets, localWorkerCount } from "./rr-budgets.js";
import type { ResidentRrSession, StartResidentSession } from "./rr-checkout-session.js";
import { mib, told } from "./rr-repository-session.js";
import type { RrRunOutcome } from "./rr-runner.js";
import { LEFT_RUN, type LeftRunEnd, type PoolMember, type PoolMemory, type PoolPressure, PROCESS_SLOTS, type RrWaited } from "./rr-run-slots.js";
import { RrSession } from "./rr-session.js";

/** One file-local check request: the checkout root, the file-local policies taking `inputFiles`, and their options. */
export interface RrLocalRequest {
  readonly root: string;
  readonly policies: readonly string[];
  readonly options: Readonly<Record<string, Readonly<Record<string, unknown>>>>;
  readonly inputFiles: readonly string[];
  readonly signal?: AbortSignal | undefined;
  /** A shared run hit its budget. Give this check the full budget to itself. */
  readonly alone?: boolean;
  /** Shards only: interactive standalone rules, rules with libraries, then log checks. */
  readonly priority?: 0 | 1 | 2 | undefined;
}

/** How a file-local check ended in the pool: the runner's outcome, `left` if aborted, or `waited` past its wait. */
export type RrLocalOutcome = (RrRunOutcome & { readonly batched?: true; readonly cold?: true }) | LeftRunEnd | RrWaited;

/** Starts a 1-thread resident worker for file-local checks. */
const startLocalWorker: StartResidentSession = reported => new RrSession(localWorkerBudgets(), reported);

/** One resident 1-thread worker in the pool, counted in `PoolMemory`. */
class LocalWorker implements PoolMember {
  readonly session: ResidentRrSession;
  readonly #memory: PoolMemory;
  readonly #onEvict: (worker: LocalWorker) => void;
  readonly #hasQueued: () => boolean;
  busy = false;
  /** True while this worker is running a cold compile of a policy set not yet in `compiled`. */
  compiling = false;
  /** Compiled policy sets use the warm deadline. True marks a shard to keep across idle periods. */
  readonly compiled = new Map<string, boolean>();
  /** Which policy set the pool is compiling or has just finished on this worker. */
  lastPolicies = "";
  startedAt = 0;
  fastWarm = false;
  lastUsed = 0;

  constructor(
    start: StartResidentSession,
    memory: PoolMemory,
    hasQueued: () => boolean,
    onEvict: (worker: LocalWorker) => void,
  ) {
    this.#memory = memory;
    this.#hasQueued = hasQueued;
    this.#onEvict = onEvict;
    this.session = start(bytes => {
      if (this.live) this.#memory.measured(this, bytes);
    });
  }

  get live(): boolean {
    return this.session.lost === undefined;
  }

  /** Free to take a run now: no run holds it and its child is alive. */
  get idle(): boolean {
    return !this.busy && this.live;
  }

  get wanted(): boolean {
    return this.#hasQueued();
  }

  evict(pressure: PoolPressure): void {
    this.#onEvict(this);
    told(`file-local worker ended for memory: the .rerail children held ${mib(pressure.heldBytes)} MiB together (${pressure.children} children), past their budget of ${mib(pressure.budgetBytes)} MiB`);
    void this.session.close();
  }

  sweep(): void {
    // Checkout-level cleanup is handled via `RrLocalPool.forget(root)`.
  }
}

/** A session's queued edit keeps its turn after the audit's wait ends. Rebuild the check only at that turn. */
export interface RrLocalEdit {
  readonly owner: object;
  expired(waited: RrWaited): { run(): void; leave(): void };
}

/** A file-local check waiting for a free worker. */
interface QueuedLocal {
  request: RrLocalRequest;
  readonly edit: RrLocalEdit | undefined;
  retry?: ReturnType<RrLocalEdit["expired"]>;
  readonly policyKey: string;
  /** It waits for its rule set's warm-up to end (`#workerFor`), not for a busy worker. */
  readonly warmUp: boolean;
  readonly resolve: (outcome: RrLocalOutcome | Promise<RrLocalOutcome>) => void;
  readonly cleanup: () => void;
}

/** Workers the pool keeps once started; a surplus idle worker past these closes after `SURPLUS_IDLE_MS`. */
const KEPT_WORKERS = 2;

/**
 * How long no worker finishes before the pool closes its surplus idle workers: 60 s. A worker's cold start compiles
 * the pack's programs again, seconds of work, so a burst's workers outlive the pause between an agent's turns; once a
 * minute passes with no check ending, only spare copies give their memory back. PoolMemory can still evict any idle worker.
 */
const SURPLUS_IDLE_MS = 60_000;

/** The most queued checks of one checkout and rule set a worker runs together; each adds its files to the run. */
const BATCH_MOST = 16;

/** The most workers compiling a policy set cold at once, so bursts do not thrash every core and starve the daemon. */
const MAX_COLD_COMPILES = 3;

/** More than two copies of each shard can exhaust the memory held for other rule sets. */
const SHARD_COPIES = 2;

/** A cold compile at or above this wall time caps workers for that policy set at `MAX_COLD_COMPILES` once warm. */
const SLOW_COLD_MS = 10_000;

const DEFAULT_LOCAL_DEADLINE = (): number => localWorkerBudgets().deadlineMs;

function failureMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** A batched run's outcome as one of its checks sees it: the findings in that check's files, paths compared with `/`. */
function ownFindings(outcome: RrLocalOutcome, inputFiles: readonly string[], checks: number): RrLocalOutcome {
  if (outcome.status === "killed" && checks > 1) return { ...outcome, batched: true };
  if (outcome.status !== "completed") return outcome;
  const own = new Set(inputFiles.map(forwardSlashes));
  return { ...outcome, files: inputFiles.length, findings: outcome.findings.filter(finding => own.has(forwardSlashes(finding.path))) };
}

function forwardSlashes(path: string): string {
  return path.replaceAll("\\", "/");
}

/**
 * Whether a queued check at `queued` starts before one asked at `asked`: the queue starts the lowest priority first
 * (no priority counts as 1), and where `asked` is not given, every queued check counts as first.
 */
function startsFirst(queued: number | undefined, asked: number | undefined): boolean {
  return asked === undefined || (queued ?? 1) <= asked;
}

/** Stable key identifying a file-local policy set and its option values. */
function policySetKey(
  policies: readonly string[],
  options: Readonly<Record<string, Readonly<Record<string, unknown>>>>,
): string {
  return JSON.stringify([policies, options]);
}

/** The most one slower run raises a policy set's measured wall time before its 30% weight (`#recordMeasured`). */
export const MEASURE_UPWARD_STEP_CAP_MS = 250;

/** With at least three workers, leave half free for the edit and its hook. */
function tierLimit(limit: number, priority?: number): number {
  return priority !== undefined && priority > 0 && limit >= 3 ? Math.ceil(limit / 2) : limit;
}

/** The suffix selects the parser. Use ordinary calls and expressions without branching on a language. */
const PROBE = Array.from({ length: 16 }, (_, i) => `record(metric[${i}] + offset, ${i})`).join("\n");

/** The pool of 1-thread resident workers for file-local `.rerail` checks. */
export class RrLocalPool {
  readonly #start: StartResidentSession;
  readonly #memory: PoolMemory;
  readonly #limit: () => number;
  readonly #deadlineMs: () => number;
  readonly #coldDeadlineMs: () => number;
  readonly #workers: LocalWorker[] = [];
  readonly #queue: QueuedLocal[] = [];
  #sequence = 0;
  /** Last warm wall time (ms) measured per policy set, shared across all sessions and checkouts in this pool. */
  readonly #measured = new Map<string, number>();
  /** Cold-compile wall time (ms) measured per policy set, so slow packs reuse warm workers instead of spawning cold. */
  readonly #coldMs = new Map<string, number>();
  /** Checkouts share a warm-up by policy set, but only its starting checkout may run the second pass. */
  readonly #warming = new Map<string, { root: string; promise: Promise<void> }>();
  /** Lazily created synthetic probe workspace used to warm the native file evaluator without touching checkouts. */
  #probeDir: string | undefined;
  readonly #probeFiles = new Set<string>();
  #probeExitHook: (() => void) | undefined;
  /** Deferred warm-up waiters notified when a worker finishes and capacity opens for their priority tier. */
  readonly #capacityWaiters = new Set<{ readonly priority: number | undefined; readonly wake: () => void }>();
  readonly #useProbe: boolean;
  /** Closes the surplus idle workers once no worker has finished for `SURPLUS_IDLE_MS`. */
  #idle: NodeJS.Timeout | undefined;
  #holders = 0;
  /** True while `#drain` is synchronously firing a batch of expired retries so their `run()` calls queue together. */
  #batchInsertAt: number | undefined;

  constructor(
    start: StartResidentSession = startLocalWorker,
    memory: PoolMemory = PROCESS_SLOTS.memory,
    limit: () => number = localWorkerCount,
    deadlineMs: () => number = DEFAULT_LOCAL_DEADLINE,
    coldDeadlineMs?: () => number,
    useProbe = start === startLocalWorker,
  ) {
    this.#start = start;
    this.#useProbe = useProbe;
    this.#memory = memory;
    this.#limit = limit;
    this.#deadlineMs = deadlineMs;
    this.#coldDeadlineMs = coldDeadlineMs ?? (deadlineMs === DEFAULT_LOCAL_DEADLINE ? localColdDeadlineMs : deadlineMs);
  }

  /**
   * Whether a check asked now starts without waiting behind busy workers: on an idle or new worker, or, for the
   * checkout whose checks wait for their rule set's warm-up (`#workerFor`), on the warm-up's worker once it is warm.
   */
  get hasCapacity(): boolean {
    return this.hasCapacityFor();
  }

  hasCapacityFor(priority?: number): boolean {
    return !this.#queue.some(entry => !entry.warmUp && startsFirst(entry.request.priority, priority))
      && this.#canStart(undefined, priority);
  }

  /** Resolves once `hasCapacityFor(priority)` becomes true, the pool closes, or `signal` aborts. */
  waitForCapacity(signal?: AbortSignal, priority?: number): Promise<void> {
    if (signal?.aborted === true || this.hasCapacityFor(priority)) return Promise.resolve();
    return new Promise<void>(resolve => {
      const done = (): void => {
        this.#capacityWaiters.delete(waiter);
        signal?.removeEventListener("abort", done);
        resolve();
      };
      const waiter = { priority, wake: done };
      this.#capacityWaiters.add(waiter);
      signal?.addEventListener("abort", done, { once: true });
    });
  }

  #notifyCapacity(forceAll = false): void {
    for (const waiter of [...this.#capacityWaiters]) {
      if (forceAll || this.hasCapacityFor(waiter.priority)) waiter.wake();
    }
  }

  #canStart(policyKey?: string, priority?: number): boolean {
    this.#pruneDead();
    const room = this.#room(priority);
    if (typeof room !== "number") return false;
    if (policyKey !== undefined) return this.#canUse(policyKey, priority, room);
    return !this.#coldBlocked() && (room > 0 || this.#workers.some(worker => worker.idle));
  }

  #canUse(policyKey: string, priority: number | undefined, room: number): boolean {
    if (this.#warmIdle(policyKey)) return true;
    if (this.#waitForWarm(policyKey, priority)) return false;
    return !this.#coldBlocked(policyKey) && (room > 0 || this.#workers.some(worker => worker.idle));
  }

  #warmIdle(key: string): LocalWorker | undefined {
    return this.#workers.find(worker => worker.idle && worker.compiled.has(key));
  }

  /** Free process slots, or no turn while this tier has used its quota. */
  #room(priority?: number): number | undefined | { failed: string } {
    try {
      const limit = this.#limit();
      if (this.#workers.filter(worker => worker.busy).length >= tierLimit(limit, priority)) return undefined;
      return limit - this.#workers.length;
    } catch (error) {
      return { failed: failureMessage(error) };
    }
  }

  /** Whether starting a cold compile for `policyKey` is blocked by the concurrent cold-compile cap or slow-pack warm cap. */
  #coldBlocked(policyKey?: string): boolean {
    const coldBusy = this.#workers.filter(worker => worker.compiling).length;
    if (coldBusy >= MAX_COLD_COMPILES) return true;
    if (policyKey === undefined) return false;
    const coldMs = this.#coldMs.get(policyKey);
    if (coldMs === undefined || coldMs < SLOW_COLD_MS) return false;
    return this.#copies(policyKey) >= MAX_COLD_COMPILES;
  }

  #copies(key: string): number {
    return this.#workers.filter(worker => worker.live &&
      (worker.compiled.has(key) || (worker.compiling && worker.lastPolicies === key))).length;
  }

  #waitForWarm(key: string, priority?: number): boolean {
    return priority !== undefined && this.#copies(key) > 0;
  }

  /** How many file-local checks are currently queued waiting for a worker. */
  get queued(): number {
    return this.#queue.length;
  }

  /** How many live workers the pool currently holds. */
  get workerCount(): number {
    return this.#workers.length;
  }

  /** One more checkout session uses this pool. */
  hold(): void {
    this.#holders += 1;
  }

  /** A checkout session ended; with the last holder, all workers are closed and queued checks settle `left`. */
  async release(): Promise<void> {
    this.#holders = Math.max(0, this.#holders - 1);
    if (this.#holders > 0) return;
    await this.closeAll();
  }

  /** Stop pending warm-ups before retiring this checkout's outputs on every live worker. */
  forget(root: string): void {
    for (const [key, pending] of this.#warming) {
      if (pending.root === root) this.#warming.delete(key);
    }
    for (const worker of this.#workers) {
      if (worker.live) worker.session.forget(root);
    }
  }

  /** Last warm wall time (ms) recorded for this exact policy set in the pool, if known. */
  measuredWallMs(
    policies: readonly string[],
    options: Readonly<Record<string, Readonly<Record<string, unknown>>>>,
  ): number | undefined {
    return this.#measured.get(policySetKey(policies, options));
  }

  /**
   * Updates the warm wall-time estimate for `policyKey`: drops immediately when a run is faster than the prior
   * estimate, and smooths upward spikes (30% weight, step-capped at `MEASURE_UPWARD_STEP_CAP_MS`) so a single
   * first-file JIT or CPU outlier does not evict a fast shard while persistently slow shards still converge upward.
   */
  #recordMeasured(policyKey: string, wallMs: number): void {
    const prev = this.#measured.get(policyKey);
    if (prev === undefined || wallMs <= prev) {
      this.#measured.set(policyKey, wallMs);
      return;
    }
    const bounded = Math.min(wallMs, prev + MEASURE_UPWARD_STEP_CAP_MS);
    this.#measured.set(policyKey, Math.round(prev * 0.7 + bounded * 0.3));
  }

  /** Remaining run time and queued work on workers that have already compiled these policies. */
  estimatedWaitMs(policies: RrLocalRequest["policies"], options: RrLocalRequest["options"]): number {
    const key = policySetKey(policies, options);
    if (this.#warming.has(key)) return Infinity;
    if (this.#warmIdle(key)) return 0;
    const busy = this.#workers.filter(worker => worker.busy && worker.live && worker.compiled.has(key));
    const own = this.#measured.get(key);
    if (!busy.length || own === undefined) return Infinity;
    const now = performance.now();
    const remaining = busy.map(worker => (this.#measured.get(worker.lastPolicies) ?? Infinity) - (now - worker.startedAt));
    const ahead = this.#queue.filter(entry => entry.policyKey === key && entry.retry === undefined).length;
    return Math.max(0, Math.min(...remaining)) + Math.floor(ahead / busy.length) * own;
  }

  /** Measure the second pass, after compiling the policies and parsing a disposable source when possible. */
  warm(request: Omit<RrLocalRequest, "inputFiles" | "signal"> & { readonly probeSuffix?: string | undefined }): Promise<void> {
    if (request.policies.length === 0) return Promise.resolve();
    const policyKey = policySetKey(request.policies, request.options);
    if (this.#isWarm(policyKey)) return Promise.resolve();
    const existing = this.#warming.get(policyKey);
    if (existing !== undefined) return existing.promise;
    const first = this.#warmWorker(policyKey, request.priority);
    if (first === undefined) return Promise.resolve();
    const probe = this.#probeTarget(request.probeSuffix);
    const warmRequest: RrLocalRequest = { ...request, root: probe?.root ?? request.root, inputFiles: probe ? [probe.relPath] : [] };
    // A close can remove this entry and a new checkout can start warming the same policies before a pass ends.
    const current = (): boolean => this.#warming.get(policyKey)?.promise === promise;
    const needed = (): boolean => current() && !this.#measured.has(policyKey);
    const promise: Promise<void> = (async () => {
      const cold = await this.#execute(first, warmRequest, policyKey, false);
      if (cold.status !== "completed" || !needed() || !first.idle) return;
      const measured = await this.#execute(first, warmRequest, policyKey, false);
      if (measured.status === "completed" && needed()) this.#measured.set(policyKey, measured.wallMs);
    })().finally(() => {
      if (probe !== undefined && first.live) first.session.forget(probe.root);
      if (current()) this.#warming.delete(policyKey);
    });
    this.#warming.set(policyKey, { root: request.root, promise });
    return promise;
  }

  #isWarm(key: string): boolean {
    return this.#measured.has(key) && this.#workers.some(worker => worker.live && worker.compiled.has(key));
  }

  #probeRoot(): string {
    if (this.#probeDir !== undefined) return this.#probeDir;
    const dir = mkdtempSync(join(tmpdir(), "rerail-warm-"));
    this.#probeDir = dir;
    const cleanup = (): void => {
      try { rmSync(dir, { recursive: true, force: true }); } catch { /* ignore on exit */ }
    };
    this.#probeExitHook = cleanup;
    process.once("exit", cleanup);
    return dir;
  }

  #probeTarget(suffix: string | undefined): { readonly root: string; readonly relPath: string } | undefined {
    if (!this.#useProbe || suffix === undefined || !/^\.[a-z0-9]+$/i.test(suffix)) return undefined;
    try {
      const root = this.#probeRoot();
      mkdirSync(join(root, "src"), { recursive: true });
      const relPath = `src/probe${suffix}`;
      if (!this.#probeFiles.has(relPath)) {
        writeFileSync(join(root, relPath), PROBE);
        this.#probeFiles.add(relPath);
      }
      return { root, relPath };
    } catch {
      return undefined;
    }
  }

  #cleanupProbe(): void {
    const dir = this.#probeDir;
    this.#probeDir = undefined;
    this.#probeFiles.clear();
    if (this.#probeExitHook !== undefined) {
      process.off("exit", this.#probeExitHook);
      this.#probeExitHook = undefined;
    }
    if (dir !== undefined) {
      try { rmSync(dir, { recursive: true, force: true }); } catch { /* ignore */ }
    }
  }

  #warmWorker(policyKey: string, priority?: number): LocalWorker | undefined {
    if (!this.hasCapacityFor(priority)) return undefined;
    const acquired = this.#acquireWorker(policyKey, priority);
    return "failed" in acquired ? undefined : acquired.worker;
  }

  /** Closes all workers and settles any queued requests as `left`. */
  async closeAll(): Promise<void> {
    clearTimeout(this.#idle);
    this.#warming.clear();
    this.#measured.clear();
    this.#coldMs.clear();
    while (this.#queue.length > 0) {
      const queued = this.#queue.shift()!;
      queued.cleanup();
      queued.resolve(LEFT_RUN);
    }
    this.#notifyCapacity(true);
    this.#cleanupProbe();
    const closing = this.#workers.splice(0, this.#workers.length);
    for (const worker of closing) this.#memory.left(worker);
    await Promise.all(closing.map(worker => worker.session.close()));
  }

  /**
   * Runs `request` on an idle local worker (starting one lazily up to `limit`, or waiting for its rule set's warm-up:
   * `#workerFor`), or queues it until one frees up, bounded by its deadline. An edit can leave a retry in its place.
   * Never waits on `PROCESS_SLOTS`.
   */
  run(request: RrLocalRequest, queuedEdit?: () => RrLocalEdit): Promise<RrLocalOutcome> {
    if (request.signal?.aborted === true) return Promise.resolve(LEFT_RUN);
    const policyKey = policySetKey(request.policies, request.options);
    let warmUp = false;
    if (this.#batchInsertAt === undefined) {
      const acquired = this.#workerFor(request.root, policyKey, request.priority);
      if ("failed" in acquired) return Promise.resolve({ status: "failed", message: acquired.failed });
      if (acquired.worker !== undefined) return this.#execute(acquired.worker, request, policyKey);
      warmUp = acquired.warmUp === true;
    }

    const waitMs = this.#deadline(false);
    if (typeof waitMs !== "number") return Promise.resolve(waitMs);
    const askedAt = performance.now();
    const { promise, resolve } = Promise.withResolvers<RrLocalOutcome>();
    let settled = false;
    let timer: NodeJS.Timeout | undefined;

    const finish = (outcome: RrLocalOutcome): void => {
      if (settled) return;
      settled = true;
      cleanup();
      const index = this.#queue.indexOf(entry);
      if (index !== -1) this.#queue.splice(index, 1);
      resolve(outcome);
    };
    const onAbort = (): void => finish(LEFT_RUN);
    const cleanup = (): void => {
      clearTimeout(timer);
      request.signal?.removeEventListener("abort", onAbort);
      entry.retry?.leave();
    };
    const edit = queuedEdit?.();
    const entry: QueuedLocal = { request, edit, policyKey, warmUp, resolve: outcome => { settled = true; resolve(outcome); }, cleanup };
    request.signal?.addEventListener("abort", onAbort, { once: true });
    timer = setTimeout(() => {
      const waitedMs = Math.round(performance.now() - askedAt);
      const behind = this.#workers.filter(w => w.busy).length + Math.max(0, this.#queue.indexOf(entry));
      const waited: RrWaited = { status: "waited", waitedMs, waitMs, behind };
      if (edit === undefined) finish(waited);
      else {
        entry.retry = edit.expired(waited);
        // Stop waits only for this attempt. Keep the abort listener until the queued turn leaves.
        resolve(waited);
      }
    }, waitMs);
    timer.unref();
    this.#enqueue(entry);
    return promise;
  }

  /** Replace pending revisions in place, leaving unrelated files of a batch in their original turn. */
  #enqueue(entry: QueuedLocal): void {
    const at = entry.edit === undefined ? this.#batchInsertAt ?? this.#queue.length : this.#replaceOlder(entry, entry.edit);
    this.#queue.splice(at, 0, entry);
    if (this.#batchInsertAt !== undefined) this.#batchInsertAt = at + 1;
    else this.#replicate(entry);
  }

  /** A fresh write takes the earliest turn it replaces. A retry keeps its batch's position. */
  #replaceOlder(entry: QueuedLocal, edit: RrLocalEdit): number {
    const paths = new Set(entry.request.inputFiles);
    let at = this.#batchInsertAt ?? this.#queue.length;
    for (let i = this.#queue.length - 1; i >= 0; i -= 1) {
      const prior = this.#queue[i]!;
      if (prior.edit?.owner !== edit.owner || !this.#replaced(prior, paths)) continue;
      prior.cleanup();
      prior.resolve(LEFT_RUN);
      this.#queue.splice(i, 1);
      if (this.#batchInsertAt === undefined) at = i;
      else if (i < at) at -= 1;
    }
    return at;
  }

  #replaced(prior: QueuedLocal, paths: ReadonlySet<string>): boolean {
    if (!prior.request.inputFiles.some(path => paths.has(path))) return false;
    const inputFiles = prior.request.inputFiles.filter(path => !paths.has(path));
    if (inputFiles.length === 0) return true;
    prior.request = { ...prior.request, inputFiles };
    return false;
  }

  /**
   * A worker for a check of `root` asked now, as `#acquireWorker` gives one, except while its rule set warms up and no
   * worker is idle: the check then waits for the warm-up's worker rather than start a cold one beside it, since that
   * worker is warm and free sooner than a new one has compiled the same programs. One checkout's checks wait for it
   * and run there together; a check of another checkout starts a worker of its own.
   */
  #workerFor(root: string, policyKey: string, priority?: number): { worker: LocalWorker | undefined; warmUp?: true } | { failed: string } {
    if (!this.#warming.has(policyKey) || this.#workers.some(worker => worker.idle)) return this.#acquireWorker(policyKey, priority);
    const taken = this.#queue.some(entry => entry.policyKey === policyKey && entry.request.root !== root);
    return taken ? this.#acquireWorker(policyKey, priority) : { worker: undefined, warmUp: true };
  }

  #acquireWorker(policyKey: string, priority?: number): { worker: LocalWorker | undefined } | { failed: string } {
    this.#pruneDead();
    const room = this.#room(priority);
    if (room === undefined) return { worker: undefined };
    if (typeof room !== "number") return room;
    const warm = this.#warmIdle(policyKey);
    if (warm !== undefined) return { worker: warm };
    if (this.#waitForWarm(policyKey, priority)) return { worker: undefined };
    if (this.#coldBlocked(policyKey)) return { worker: undefined };
    return this.#spread(room, priority);
  }

  /** Give distinct programs separate workers first, then share the least loaded one. */
  #spread(room: number, priority?: number): { worker: LocalWorker | undefined } | { failed: string } {
    const idle = this.#workers.filter(worker => worker.idle);
    const best = this.#preferred(idle, priority);
    if (room <= 0 || best?.compiled.size === 0) return { worker: best };
    const spawned = this.#spawn();
    if (best !== undefined && !("worker" in spawned && spawned.worker)) return { worker: best };
    return spawned;
  }

  #preferred(idle: LocalWorker[], priority?: number): LocalWorker | undefined {
    const background = priority !== undefined && priority > 0;
    const eligible = background ? idle.filter(worker => !worker.fastWarm) : idle;
    const candidates = eligible.length ? eligible : idle;
    return candidates.sort((a, b) => a.compiled.size - b.compiled.size || a.lastUsed - b.lastUsed)[0];
  }

  #spawn(): { worker: LocalWorker | undefined } | { failed: string } {
    try {
      const worker = new LocalWorker(this.#start, this.#memory, () => this.#queue.length > 0, evicted => this.#removeWorker(evicted));
      this.#workers.push(worker);
      return { worker };
    } catch (error) {
      if (this.#workers.some(worker => worker.busy)) return { worker: undefined };
      return { failed: `the file-local .rerail worker could not start: ${failureMessage(error)}` };
    }
  }

  #deadline(cold: boolean): number | { status: "failed"; message: string } {
    try {
      return cold ? this.#coldDeadlineMs() : this.#deadlineMs();
    } catch (error) {
      return { status: "failed", message: failureMessage(error) };
    }
  }

  /** Runs `request` on `worker`, retiring the worker if its child fails/dies, then dispatches the next queued check. */
  async #execute(worker: LocalWorker, request: RrLocalRequest, policyKey: string, measure = true): Promise<RrLocalOutcome> {
    if (request.signal?.aborted === true) return LEFT_RUN;
    const cold = !worker.compiled.has(policyKey);
    const deadlineMs = this.#deadline(cold);
    if (typeof deadlineMs !== "number") return deadlineMs;
    worker.busy = true;
    worker.compiling = cold;
    worker.lastPolicies = policyKey;
    worker.startedAt = performance.now();
    worker.lastUsed = ++this.#sequence;
    if (request.priority === 0) worker.fastWarm = true;
    this.#memory.used(worker);
    try {
      const outcome = await worker.session.run(
        request.root,
        { policies: [...request.policies], options: { ...request.options }, inputFiles: [...request.inputFiles] },
        deadlineMs,
      );
      return this.#finished(worker, outcome, measure && request.inputFiles.length > 0, request.priority !== undefined);
    } catch (error) {
      this.#removeWorker(worker);
      void worker.session.close();
      return { status: "failed", message: failureMessage(error) };
    } finally {
      worker.busy = false;
      worker.compiling = false;
      this.#drain();
    }
  }

  /** A warm-up compiles a rule set but tells us nothing about the time to check an edit. */
  #finished(worker: LocalWorker, outcome: RrRunOutcome, checkedFiles: boolean, shard: boolean): RrLocalOutcome {
    const key = worker.lastPolicies;
    if (outcome.status === "completed") {
      if (worker.compiling) this.#coldMs.set(key, outcome.wallMs);
      worker.compiled.set(key, shard || worker.compiled.get(key) === true);
      if (checkedFiles) this.#observe(worker, outcome.wallMs);
      if (worker.live) return outcome;
    }
    this.#removeWorker(worker);
    void worker.session.close();
    return this.#killedCold(worker, outcome);
  }

  #observe(worker: LocalWorker, wallMs: number): void {
    const key = worker.lastPolicies;
    if (!worker.compiling || !this.#measured.has(key)) this.#recordMeasured(key, wallMs);
  }

  #killedCold(worker: LocalWorker, outcome: RrRunOutcome): RrLocalOutcome {
    return outcome.status === "killed" && worker.compiling ? { ...outcome, cold: true } : outcome;
  }

  #holdsLastShard(worker: LocalWorker): boolean {
    for (const [key, shard] of worker.compiled) {
      if (!shard) continue;
      const another = this.#workers.find(other => other !== worker && other.live && other.compiled.get(key));
      if (!another) return true;
    }
    return false;
  }

  #armIdle(): void {
    clearTimeout(this.#idle);
    if (this.#workers.length <= KEPT_WORKERS) return;
    this.#idle = setTimeout(() => {
      const idle = this.#workers.filter(worker => worker.idle).sort((a, b) => a.lastUsed - b.lastUsed);
      for (const worker of idle) {
        if (this.#workers.length <= KEPT_WORKERS) break;
        if (this.#holdsLastShard(worker)) continue;
        this.#removeWorker(worker);
        void worker.session.close();
      }
    }, SURPLUS_IDLE_MS);
    this.#idle.unref();
  }

  /** Starts queued checks while idle/available workers exist, scanning past policy sets capped at warm workers. */
  #drain(): void {
    this.#armIdle();
    while (this.#queue.length > 0) {
      const turns = this.#queue.slice().sort((a, b) => this.#rank(a) - this.#rank(b));
      if (!turns.some(next => this.#startTurn(next))) break;
    }
    for (const entry of this.#queue) this.#replicate(entry);
    this.#notifyCapacity();
  }

  /** The edit stays queued. Either the busy worker or the new copy can take it first. */
  #replicate({ request, policyKey }: QueuedLocal): void {
    const { root, policies, options, priority } = request;
    if (priority === undefined || this.#warming.has(policyKey)) return;
    const copies = this.#copies(policyKey);
    if (!copies || copies >= SHARD_COPIES) return;
    const idle = this.#copyTarget(policyKey, priority);
    if (idle) void this.#execute(idle, { root, policies, options, priority, inputFiles: [] }, policyKey, false);
  }

  #copyTarget(key: string, priority: number): LocalWorker | undefined {
    if (typeof this.#room(priority) !== "number" || this.#coldBlocked(key)) return undefined;
    if (this.#warmIdle(key)) return undefined;
    return this.#preferred(this.#workers.filter(worker => worker.idle), priority);
  }

  #rank(entry: QueuedLocal): number {
    return (entry.request.priority ?? 1) * 2 + (this.#warmIdle(entry.policyKey) ? 0 : 1);
  }

  #startTurn(next: QueuedLocal): boolean {
    if (next.retry === undefined) return this.#startQueued(next);
    if (!this.#canStart(next.policyKey, next.request.priority)) return false;
    const expired = next.request.alone
      ? [next]
      : [next, ...this.#queue.filter(entry => entry !== next && this.#batchableExpired(entry, next)).slice(0, BATCH_MOST - 1)];
    this.#triggerRetries(expired, this.#queue.indexOf(next));
    return true;
  }

  /** Starts `next` with the queued checks of its checkout and rule set behind it in one worker run, each told its own findings. */
  #startQueued(next: QueuedLocal): boolean {
    const acquired = this.#acquireWorker(next.policyKey, next.request.priority);
    if ("failed" in acquired) {
      for (const entry of this.#takeBatch(next)) entry.resolve({ status: "failed", message: acquired.failed });
      return true;
    }
    const turn = acquired.worker;
    if (turn === undefined) return false;
    this.#fillBatch(next);
    const batch = this.#takeBatch(next);
    const { root, policies, options } = next.request;
    const ran = this.#execute(turn, { root, policies, options, priority: next.request.priority, inputFiles: [...new Set(batch.flatMap(entry => entry.request.inputFiles))] }, next.policyKey);
    for (const entry of batch) entry.resolve(ran.then(outcome => ownFindings(outcome, entry.request.inputFiles, batch.length)));
    return true;
  }

  /** Rebuild expired checks only when this worker has space for them. */
  #fillBatch(next: QueuedLocal): void {
    if (next.request.alone) return;
    const ready = this.#queue.filter(entry => entry === next || this.#batchable(entry, next)).length;
    if (ready >= BATCH_MOST) return;
    const expired = this.#queue.filter(entry => this.#batchableExpired(entry, next)).slice(0, BATCH_MOST - ready);
    if (expired.length > 0) this.#triggerRetries(expired, this.#queue.length);
  }

  /** Fires `expired` retries synchronously while deferring worker acquisition so their fresh checks batch together. */
  #triggerRetries(expired: readonly QueuedLocal[], insertAt: number): void {
    for (const entry of expired) {
      const index = this.#queue.indexOf(entry);
      if (index !== -1) this.#queue.splice(index, 1);
      entry.cleanup();
    }
    this.#batchInsertAt = Math.min(insertAt, this.#queue.length);
    try {
      for (const entry of expired) entry.retry!.run();
    } finally {
      this.#batchInsertAt = undefined;
    }
  }

  #batchable(entry: QueuedLocal, head: QueuedLocal): boolean {
    return !entry.request.alone && entry.retry === undefined && entry.request.root === head.request.root
      && entry.policyKey === head.policyKey && entry.request.signal?.aborted !== true;
  }

  #batchableExpired(entry: QueuedLocal, head: QueuedLocal): boolean {
    return !entry.request.alone && entry.retry !== undefined && entry.request.root === head.request.root
      && entry.policyKey === head.policyKey && entry.request.signal?.aborted !== true;
  }

  /** Takes `next` and, behind it, the queued checks of the same checkout and rule set that keep no expired turn. */
  #takeBatch(next: QueuedLocal): QueuedLocal[] {
    const batch = next.request.alone ? [next] : [next, ...this.#queue.filter(entry => entry !== next && this.#batchable(entry, next)).slice(0, BATCH_MOST - 1)];
    for (const entry of batch) {
      this.#queue.splice(this.#queue.indexOf(entry), 1);
      entry.cleanup();
    }
    return batch;
  }

  #removeWorker(worker: LocalWorker): void {
    const index = this.#workers.indexOf(worker);
    if (index !== -1) this.#workers.splice(index, 1);
    this.#memory.left(worker);
  }

  #pruneDead(): void {
    for (let i = this.#workers.length - 1; i >= 0; i -= 1) {
      const worker = this.#workers[i]!;
      if (!worker.busy && !worker.live) {
        this.#workers.splice(i, 1);
        this.#memory.left(worker);
      }
    }
  }
}

/** The daemon/process-wide fast-lane pool for file-local `.rerail` checks. */
export const LOCAL_POOL = new RrLocalPool();
