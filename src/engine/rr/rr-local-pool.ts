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
  /** Policy sets this worker has already compiled, so later checks of them run warm under the shorter deadline. */
  readonly compiled = new Set<string>();
  /** Which policy set the pool is compiling or has just finished on this worker. */
  lastPolicies = "";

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
 * minute passes with no check ending, the burst is over and their memory goes back.
 */
const SURPLUS_IDLE_MS = 60_000;

/** The most queued checks of one checkout and rule set a worker runs together; each adds its files to the run. */
const BATCH_MOST = 16;

/** The most workers compiling a policy set cold at once, so bursts do not thrash every core and starve the daemon. */
const MAX_COLD_COMPILES = 3;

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

/** Stable key identifying a file-local policy set and its option values. */
function policySetKey(
  policies: readonly string[],
  options: Readonly<Record<string, Readonly<Record<string, unknown>>>>,
): string {
  return JSON.stringify([policies, options]);
}

/** The pool of 1-thread resident workers for file-local `.rerail` checks. */
export class RrLocalPool {
  readonly #start: StartResidentSession;
  readonly #memory: PoolMemory;
  readonly #limit: () => number;
  readonly #deadlineMs: () => number;
  readonly #coldDeadlineMs: () => number;
  readonly #workers: LocalWorker[] = [];
  readonly #queue: QueuedLocal[] = [];
  /** Last warm wall time (ms) measured per policy set, shared across all sessions and checkouts in this pool. */
  readonly #measured = new Map<string, number>();
  /** Cold-compile wall time (ms) measured per policy set, so slow packs reuse warm workers instead of spawning cold. */
  readonly #coldMs = new Map<string, number>();
  /** Checkouts share a warm-up by policy set, but only its starting checkout may run the second pass. */
  readonly #warming = new Map<string, { root: string; promise: Promise<void> }>();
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
  ) {
    this.#start = start;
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
    return this.#queue.every(entry => entry.warmUp) && this.#canStart();
  }

  #canStart(policyKey?: string): boolean {
    this.#pruneDead();
    const existing = this.#existingWorker(policyKey);
    if (existing !== undefined) return existing.worker !== undefined;
    return this.#room() === true;
  }

  /** A worker already warm for these rules needs no compile slot. Only an uncapped set can start one. */
  #existingWorker(policyKey?: string): { worker: LocalWorker | undefined } | undefined {
    const warm = this.#workers.find(worker => worker.idle && policyKey !== undefined && worker.compiled.has(policyKey));
    if (warm !== undefined) return { worker: warm };
    if (this.#coldBlocked(policyKey)) return { worker: undefined };
    const idle = this.#workers.find(worker => worker.idle);
    return idle === undefined ? undefined : { worker: idle };
  }

  #room(): boolean | { failed: string } {
    try {
      return this.#workers.length < this.#limit();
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
    const readyOrCompiling = this.#workers.filter(
      worker => worker.compiled.has(policyKey) || (worker.compiling && worker.lastPolicies === policyKey),
    ).length;
    return readyOrCompiling >= MAX_COLD_COMPILES;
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
   * Primes an idle/new worker for this policy set (`inputFiles: []`, reading no files) and runs a second empty-input
   * pass on it to record its warm fixed cost (`#measured`), unless checks that waited for the warm-up took the worker
   * first: their run records that cost. Shared across all sessions and checkouts: returns immediately if this policy
   * set is already measured, joins an in-flight warm-up for the same set, and never queues behind busy workers (so
   * warm-ups never contend with live edit checks or flip `hasCapacity` false).
   */
  warm(request: Omit<RrLocalRequest, "inputFiles" | "signal">): Promise<void> {
    if (request.policies.length === 0) return Promise.resolve();
    const policyKey = policySetKey(request.policies, request.options);
    if (this.#measured.has(policyKey)) return Promise.resolve();
    const existing = this.#warming.get(policyKey);
    if (existing !== undefined) return existing.promise;
    const first = this.#warmWorker(policyKey);
    if (first === undefined) return Promise.resolve();
    const warmRequest: RrLocalRequest = { ...request, inputFiles: [] };
    // A close can remove this entry and a new checkout can start warming the same policies before a pass ends.
    const current = (): boolean => this.#warming.get(policyKey)?.promise === promise;
    const needed = (): boolean => current() && !this.#measured.has(policyKey);
    const promise: Promise<void> = (async () => {
      const cold = await this.#execute(first, warmRequest, policyKey);
      if (cold.status !== "completed" || !needed() || !first.idle) return;
      const measured = await this.#execute(first, warmRequest, policyKey);
      if (measured.status === "completed" && needed()) this.#measured.set(policyKey, measured.wallMs);
    })().finally(() => {
      if (current()) this.#warming.delete(policyKey);
    });
    this.#warming.set(policyKey, { root: request.root, promise });
    return promise;
  }

  #warmWorker(policyKey: string): LocalWorker | undefined {
    if (!this.hasCapacity) return undefined;
    const acquired = this.#acquireWorker(policyKey);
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
      const acquired = this.#workerFor(request.root, policyKey);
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
  #workerFor(root: string, policyKey: string): { worker: LocalWorker | undefined; warmUp?: true } | { failed: string } {
    if (!this.#warming.has(policyKey) || this.#workers.some(worker => worker.idle)) return this.#acquireWorker(policyKey);
    const taken = this.#queue.some(entry => entry.policyKey === policyKey && entry.request.root !== root);
    return taken ? this.#acquireWorker(policyKey) : { worker: undefined, warmUp: true };
  }

  /** Returns an idle worker (preferring one warm for `policyKey`), spawns one if under limit and cold-compile cap, or reports a start error when no busy worker exists. */
  #acquireWorker(policyKey: string): { worker: LocalWorker | undefined } | { failed: string } {
    this.#pruneDead();
    const existing = this.#existingWorker(policyKey);
    if (existing !== undefined) return existing;
    const room = this.#room();
    if (typeof room !== "boolean") return room;
    if (!room) return { worker: undefined };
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
  async #execute(worker: LocalWorker, request: RrLocalRequest, policyKey: string): Promise<RrLocalOutcome> {
    if (request.signal?.aborted === true) return LEFT_RUN;
    const cold = !worker.compiled.has(policyKey);
    const deadlineMs = this.#deadline(cold);
    if (typeof deadlineMs !== "number") return deadlineMs;
    worker.busy = true;
    worker.compiling = cold;
    worker.lastPolicies = policyKey;
    this.#memory.used(worker);
    try {
      const outcome = await worker.session.run(
        request.root,
        { policies: [...request.policies], options: { ...request.options }, inputFiles: [...request.inputFiles] },
        deadlineMs,
      );
      return this.#finished(worker, outcome, request.inputFiles.length > 0);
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
  #finished(worker: LocalWorker, outcome: RrRunOutcome, checkedFiles: boolean): RrLocalOutcome {
    const key = worker.lastPolicies;
    if (outcome.status === "completed") {
      if (worker.compiling) this.#coldMs.set(key, outcome.wallMs);
      worker.compiled.add(key);
      if (checkedFiles) this.#measured.set(key, outcome.wallMs);
      if (worker.live) return outcome;
    }
    this.#removeWorker(worker);
    void worker.session.close();
    return this.#killedCold(worker, outcome);
  }

  #killedCold(worker: LocalWorker, outcome: RrRunOutcome): RrLocalOutcome {
    return outcome.status === "killed" && worker.compiling ? { ...outcome, cold: true } : outcome;
  }

  #armIdle(): void {
    clearTimeout(this.#idle);
    if (this.#workers.length <= KEPT_WORKERS) return;
    this.#idle = setTimeout(() => {
      const idle = this.#workers.filter(worker => !worker.busy);
      for (const worker of idle.slice(0, this.#workers.length - KEPT_WORKERS)) {
        this.#removeWorker(worker);
        void worker.session.close();
      }
    }, SURPLUS_IDLE_MS);
    this.#idle.unref();
  }

  /** Starts queued checks while idle/available workers exist, scanning past policy sets capped at warm workers. */
  #drain(): void {
    this.#armIdle();
    for (let i = 0; i < this.#queue.length; ) {
      const next = this.#queue[i]!;
      if (next.retry === undefined) {
        if (this.#startQueued(next)) {
          i = 0;
          continue;
        }
      } else if (this.#canStart(next.policyKey)) {
        const expired = next.request.alone
          ? [next]
          : this.#queue.filter(entry => entry === next || this.#batchableExpired(entry, next)).slice(0, BATCH_MOST);
        // Fresh checks enqueue at `i` together, then `#startQueued` acquires one worker for the whole batch.
        this.#triggerRetries(expired, i);
        i = 0;
        continue;
      }
      i += 1;
    }
  }

  /** Starts `next` with the queued checks of its checkout and rule set behind it in one worker run, each told its own findings. */
  #startQueued(next: QueuedLocal): boolean {
    const acquired = this.#acquireWorker(next.policyKey);
    if ("failed" in acquired) {
      for (const entry of this.#takeBatch(next)) entry.resolve({ status: "failed", message: acquired.failed });
      return true;
    }
    const turn = acquired.worker;
    if (turn === undefined) return false;
    this.#fillBatch(next);
    const batch = this.#takeBatch(next);
    const { root, policies, options } = next.request;
    const ran = this.#execute(turn, { root, policies, options, inputFiles: [...new Set(batch.flatMap(entry => entry.request.inputFiles))] }, next.policyKey);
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
    const batch = next.request.alone ? [next] : this.#queue.filter(entry => entry === next || this.#batchable(entry, next)).slice(0, BATCH_MOST);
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
