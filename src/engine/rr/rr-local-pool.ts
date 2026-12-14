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
import { localWorkerBudgets, localWorkerCount } from "./rr-budgets.js";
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
}

/** How a file-local check ended in the pool: the runner's outcome, `left` if aborted, or `waited` past its wait. */
export type RrLocalOutcome = RrRunOutcome | LeftRunEnd | RrWaited;

/** Starts a 1-thread resident worker for file-local checks. */
const startLocalWorker: StartResidentSession = reported => new RrSession(localWorkerBudgets(), reported);

/** One resident 1-thread worker in the pool, counted in `PoolMemory`. */
class LocalWorker implements PoolMember {
  readonly session: ResidentRrSession;
  readonly #memory: PoolMemory;
  readonly #onEvict: (worker: LocalWorker) => void;
  readonly #hasQueued: () => boolean;
  busy = false;
  /** Timestamp (`Date.now()`) when this worker became idle, or undefined while busy. */
  idleSince: number | undefined;
  /** The last policy key this worker ran, so matching checks prefer it for warm program caches. */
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

/** A file-local check waiting for a free worker. */
interface QueuedLocal {
  readonly request: RrLocalRequest;
  readonly policyKey: string;
  readonly resolve: (outcome: RrLocalOutcome) => void;
  readonly cleanup: () => void;
}

/** Stable key identifying a file-local policy set and its option values. */
function policySetKey(
  policies: readonly string[],
  options: Readonly<Record<string, Readonly<Record<string, unknown>>>>,
): string {
  return JSON.stringify([policies, options]);
}

/** Maximum queued same-(root, policyKey) entries combined into one batched local worker run. */
const MAX_LOCAL_BATCH_ENTRIES = 16;
/** How long idle surplus workers beyond base capacity stay alive before being reclaimed. */
const DEFAULT_IDLE_WORKER_MS = 60_000;
/** Base warm workers kept alive while the pool has holders. */
const BASE_WARM_WORKERS = 2;

/** Normalizes a relative file path to POSIX slashes for finding-to-request matching across platforms. */
function posixPath(path: string): string {
  return path.replaceAll("\\", "/");
}

/** Filters a batched completed outcome to the findings belonging to `inputFiles`. */
function outcomeForEntry(outcome: RrLocalOutcome, inputFiles: readonly string[]): RrLocalOutcome {
  if (outcome.status !== "completed") return outcome;
  const wanted = new Set(inputFiles.map(posixPath));
  return {
    ...outcome,
    files: inputFiles.length,
    findings: outcome.findings.filter(finding => wanted.has(posixPath(finding.path))),
  };
}

/** The pool of 1-thread resident workers for file-local `.rerail` checks. */
export class RrLocalPool {
  readonly #start: StartResidentSession;
  readonly #memory: PoolMemory;
  readonly #limit: () => number;
  readonly #deadlineMs: () => number;
  readonly #idleWorkerMs: number;
  readonly #workers: LocalWorker[] = [];
  readonly #queue: QueuedLocal[] = [];
  /** Last warm wall time (ms) measured per policy set, shared across all sessions and checkouts in this pool. */
  readonly #measured = new Map<string, number>();
  /** Checkouts share a warm-up by policy set, but only its starting checkout may run the second pass. */
  readonly #warming = new Map<string, { root: string; promise: Promise<void> }>();
  /** Listeners woken synchronously when a worker finishes, before `#drain` starts newer queued checks. */
  readonly #onWorkerFree = new Set<() => void>();
  /** Round-robin cursor across `#onWorkerFree` so no session starves another's owed retries under contention. */
  #wakeCursor = 0;
  #idleTimer: NodeJS.Timeout | undefined;
  #holders = 0;

  constructor(
    start: StartResidentSession = startLocalWorker,
    memory: PoolMemory = PROCESS_SLOTS.memory,
    limit: () => number = localWorkerCount,
    deadlineMs: () => number = () => localWorkerBudgets().deadlineMs,
    idleWorkerMs: number = DEFAULT_IDLE_WORKER_MS,
  ) {
    this.#start = start;
    this.#memory = memory;
    this.#limit = limit;
    this.#deadlineMs = deadlineMs;
    this.#idleWorkerMs = idleWorkerMs;
  }

  /** Whether a check asked now can start immediately on an idle or newly spawned worker without queuing. */
  get hasCapacity(): boolean {
    if (this.#queue.length > 0) return false;
    return this.hasFreeWorker;
  }

  /** Whether an idle live worker is free or a new one can spawn now (ignoring queued checks waiting behind owed work). */
  get hasFreeWorker(): boolean {
    this.#pruneDead();
    if (this.#workers.some(worker => !worker.busy && worker.live)) return true;
    try {
      return this.#workers.length < this.#limit();
    } catch {
      return false;
    }
  }

  /** Registers `listener` to run when a worker finishes, ahead of newer queued checks. Returns an unsubscribe callback. */
  onWorkerFree(listener: () => void): () => void {
    this.#onWorkerFree.add(listener);
    return () => {
      this.#onWorkerFree.delete(listener);
    };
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
   * pass to record its warm fixed cost (`#measured`). Shared across all sessions and checkouts: returns immediately
   * if this policy set is already measured, joins an in-flight warm-up for the same set, and never queues behind
   * busy workers (so warm-ups never contend with live edit checks or flip `hasCapacity` false).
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
      if (cold.status !== "completed" || !needed()) return;
      const second = this.#warmWorker(policyKey);
      if (second === undefined) return;
      const measured = await this.#execute(second, warmRequest, policyKey);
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
    clearTimeout(this.#idleTimer);
    this.#idleTimer = undefined;
    this.#warming.clear();
    this.#measured.clear();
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
   * Runs `request` on an idle local worker (starting one lazily up to `limit`), or queues it until one frees up,
   * bounded by its deadline. Never waits on `PROCESS_SLOTS`.
   */
  run(request: RrLocalRequest): Promise<RrLocalOutcome> {
    if (request.signal?.aborted === true) return Promise.resolve(LEFT_RUN);
    const policyKey = policySetKey(request.policies, request.options);
    const acquired = this.#acquireWorker(policyKey);
    if ("failed" in acquired) return Promise.resolve({ status: "failed", message: acquired.failed });
    if (acquired.worker !== undefined) return this.#execute(acquired.worker, request, policyKey);

    let waitMs: number;
    try {
      waitMs = this.#deadlineMs();
    } catch (error) {
      return Promise.resolve({ status: "failed", message: error instanceof Error ? error.message : String(error) });
    }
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
    };
    const entry: QueuedLocal = { request, policyKey, resolve: outcome => { settled = true; resolve(outcome); }, cleanup };
    request.signal?.addEventListener("abort", onAbort, { once: true });
    timer = setTimeout(() => {
      const waitedMs = Math.round(performance.now() - askedAt);
      const behind = this.#workers.filter(w => w.busy).length + Math.max(0, this.#queue.indexOf(entry));
      finish({ status: "waited", waitedMs, waitMs, behind });
    }, waitMs);
    timer.unref();
    this.#queue.push(entry);
    return promise;
  }

  /** Returns an idle worker (preferring one warm for `policyKey`), spawns one if under limit, or reports a start error when no busy worker exists. */
  #acquireWorker(policyKey: string): { worker: LocalWorker | undefined } | { failed: string } {
    this.#pruneDead();
    const matching = this.#workers.find(worker => !worker.busy && worker.live && worker.lastPolicies === policyKey);
    if (matching !== undefined) return { worker: matching };
    const idle = this.#workers.find(worker => !worker.busy && worker.live);
    if (idle !== undefined) return { worker: idle };
    let limit: number;
    try {
      limit = this.#limit();
    } catch (error) {
      return { failed: error instanceof Error ? error.message : String(error) };
    }
    if (this.#workers.length >= limit) return { worker: undefined };
    try {
      const worker = new LocalWorker(this.#start, this.#memory, () => this.#queue.length > 0, evicted => this.#removeWorker(evicted));
      this.#workers.push(worker);
      return { worker };
    } catch (error) {
      if (this.#workers.some(worker => worker.busy)) return { worker: undefined };
      return { failed: `the file-local .rerail worker could not start: ${error instanceof Error ? error.message : String(error)}` };
    }
  }

  /** Runs `request` on `worker`, retiring the worker if its child fails/dies, then dispatches the next queued check. */
  async #execute(worker: LocalWorker, request: RrLocalRequest, policyKey: string): Promise<RrLocalOutcome> {
    if (request.signal?.aborted === true) return LEFT_RUN;
    let deadlineMs: number;
    try {
      deadlineMs = this.#deadlineMs();
    } catch (error) {
      return { status: "failed", message: error instanceof Error ? error.message : String(error) };
    }
    worker.busy = true;
    worker.idleSince = undefined;
    worker.lastPolicies = policyKey;
    this.#memory.used(worker);
    try {
      const outcome = await worker.session.run(
        request.root,
        { policies: [...request.policies], options: { ...request.options }, inputFiles: [...request.inputFiles] },
        deadlineMs,
      );
      if (outcome.status === "completed" && request.inputFiles.length > 0) this.#measured.set(policyKey, outcome.wallMs);
      if (outcome.status !== "completed" || !worker.live) {
        this.#removeWorker(worker);
        void worker.session.close();
      }
      return outcome;
    } catch (error) {
      this.#removeWorker(worker);
      void worker.session.close();
      return { status: "failed", message: error instanceof Error ? error.message : String(error) };
    } finally {
      worker.busy = false;
      worker.idleSince = Date.now();
      this.#notifyWorkerFree();
      this.#drain();
      this.#scheduleIdleReclaim();
    }
  }

  /** Wakes owed-check owners synchronously in round-robin order while a freed worker can be taken ahead of newer queued checks. */
  #notifyWorkerFree(): void {
    const listeners = [...this.#onWorkerFree];
    if (listeners.length === 0) return;
    const start = this.#wakeCursor % listeners.length;
    for (let offset = 0; offset < listeners.length; offset += 1) {
      if (!this.hasFreeWorker) break;
      const index = (start + offset) % listeners.length;
      const listener = listeners[index]!;
      try {
        listener();
      } catch (error) {
        process.stderr.write(`rerail: a file-local worker-free listener failed: ${error instanceof Error ? error.message : String(error)}\n`);
      }
      if (!this.hasFreeWorker) {
        this.#wakeCursor = (index + 1) % listeners.length;
        break;
      }
    }
  }

  /** Starts queued checks while idle/available workers exist, batching queued checks that share `(root, policyKey)`. */
  #drain(): void {
    while (this.#queue.length > 0) {
      const next = this.#queue[0]!;
      const acquired = this.#acquireWorker(next.policyKey);
      if ("failed" in acquired) {
        this.#queue.shift();
        next.cleanup();
        next.resolve({ status: "failed", message: acquired.failed });
        continue;
      }
      if (acquired.worker === undefined) return;
      this.#queue.shift();
      next.cleanup();
      const batch: QueuedLocal[] = [next];
      for (let i = 0; i < this.#queue.length && batch.length < MAX_LOCAL_BATCH_ENTRIES; ) {
        const candidate = this.#queue[i]!;
        if (
          candidate.request.root === next.request.root
          && candidate.policyKey === next.policyKey
          && candidate.request.signal?.aborted !== true
        ) {
          this.#queue.splice(i, 1);
          candidate.cleanup();
          batch.push(candidate);
        } else {
          i += 1;
        }
      }
      if (batch.length === 1) {
        void this.#execute(acquired.worker, next.request, next.policyKey).then(next.resolve);
        continue;
      }
      const inputFiles = [...new Set(batch.flatMap(entry => entry.request.inputFiles))];
      const merged: RrLocalRequest = {
        root: next.request.root,
        policies: next.request.policies,
        options: next.request.options,
        inputFiles,
      };
      void this.#execute(acquired.worker, merged, next.policyKey).then(outcome => {
        for (const entry of batch) {
          entry.resolve(outcomeForEntry(outcome, entry.request.inputFiles));
        }
      });
    }
  }

  /** Schedules closing idle workers above base warm capacity after `#idleWorkerMs`. */
  #scheduleIdleReclaim(): void {
    clearTimeout(this.#idleTimer);
    this.#idleTimer = undefined;
    if (this.#idleWorkerMs <= 0) return;
    const base = Math.max(1, Math.min(BASE_WARM_WORKERS, this.#safeLimit()));
    if (this.#workers.length <= base) return;
    const idleWorkers = this.#workers
      .filter(worker => !worker.busy && worker.live && worker.idleSince !== undefined)
      .sort((a, b) => a.idleSince! - b.idleSince!);
    const surplus = Math.min(idleWorkers.length, this.#workers.length - base);
    if (surplus <= 0) return;
    const earliest = idleWorkers[0]!.idleSince! + this.#idleWorkerMs;
    const delayMs = Math.max(0, earliest - Date.now());
    this.#idleTimer = setTimeout(() => {
      this.#idleTimer = undefined;
      this.#reclaimIdleWorkers();
    }, delayMs);
    this.#idleTimer.unref();
  }

  /** Closes idle surplus workers that have been idle at least `#idleWorkerMs`, keeping the newest base workers warm. */
  #reclaimIdleWorkers(): void {
    this.#pruneDead();
    const base = Math.max(1, Math.min(BASE_WARM_WORKERS, this.#safeLimit()));
    if (this.#workers.length <= base) return;
    const now = Date.now();
    const expired = this.#workers
      .filter(worker => !worker.busy && worker.live && worker.idleSince !== undefined && now - worker.idleSince >= this.#idleWorkerMs)
      .sort((a, b) => a.idleSince! - b.idleSince!);
    let removable = this.#workers.length - base;
    for (const worker of expired) {
      if (removable <= 0) break;
      removable -= 1;
      this.#removeWorker(worker);
      void worker.session.close();
    }
    this.#scheduleIdleReclaim();
  }

  #safeLimit(): number {
    try {
      return this.#limit();
    } catch {
      return BASE_WARM_WORKERS;
    }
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
