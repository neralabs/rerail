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
import { localBurstWorkerCount, localWorkerBudgets, localWorkerCount } from "./rr-budgets.js";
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

/** How long an idle burst worker above the base resident limit stays open before closing. */
const IDLE_BURST_MS = 30_000;

/** One resident 1-thread worker in the pool, counted in `PoolMemory`. */
class LocalWorker implements PoolMember {
  readonly session: ResidentRrSession;
  readonly #memory: PoolMemory;
  readonly #onEvict: (worker: LocalWorker) => void;
  readonly #hasQueued: () => boolean;
  busy = false;
  /** The last policy key this worker ran, so matching checks prefer it for warm program caches. */
  lastPolicies = "";
  idleTimer: NodeJS.Timeout | undefined;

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

  clearIdleTimer(): void {
    if (this.idleTimer !== undefined) {
      clearTimeout(this.idleTimer);
      this.idleTimer = undefined;
    }
  }

  get live(): boolean {
    return this.session.lost === undefined;
  }

  get wanted(): boolean {
    return this.#hasQueued();
  }

  evict(pressure: PoolPressure): void {
    this.clearIdleTimer();
    this.#onEvict(this);
    told(`file-local worker ended for memory: the .rerail children held ${mib(pressure.heldBytes)} MiB together (${pressure.children} children), past their budget of ${mib(pressure.budgetBytes)} MiB`);
    void this.session.close();
  }

  sweep(): void {
    // Checkout-level cleanup is handled via `RrLocalPool.forget(root)`.
  }
}

/** Queue ownership and expiry retry hook for an edit check waiting in the local pool. */
export interface RrLocalEdit {
  readonly owner: object;
  readonly catalogRevision: string;
  expired(waited: RrWaited): () => Promise<void>;
}

/** A file-local check waiting for a free worker. */
interface QueuedLocal {
  request: RrLocalRequest;
  readonly edit: RrLocalEdit | undefined;
  retry?: () => Promise<void>;
  readonly policyKey: string;
  readonly resolve: (outcome: RrLocalOutcome | Promise<RrLocalOutcome>) => void;
  readonly cleanup: () => void;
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
  readonly #burstLimit: () => number;
  readonly #deadlineMs: () => number;
  readonly #workers: LocalWorker[] = [];
  readonly #queue: QueuedLocal[] = [];
  /** Last warm wall time (ms) measured per policy set, shared across all sessions and checkouts in this pool. */
  readonly #measured = new Map<string, number>();
  /** Checkouts share a warm-up by policy set, but only its starting checkout may run the second pass. */
  readonly #warming = new Map<string, { root: string; promise: Promise<void> }>();
  #holders = 0;

  constructor(
    start: StartResidentSession = startLocalWorker,
    memory: PoolMemory = PROCESS_SLOTS.memory,
    limit: () => number = localWorkerCount,
    deadlineMs: () => number = () => localWorkerBudgets().deadlineMs,
    burstLimit: () => number = limit === localWorkerCount ? localBurstWorkerCount : limit,
  ) {
    this.#start = start;
    this.#memory = memory;
    this.#limit = limit;
    this.#burstLimit = burstLimit;
    this.#deadlineMs = deadlineMs;
  }

  /** Whether a check asked now can start immediately on an idle or newly spawned worker without queuing. */
  get hasCapacity(): boolean {
    if (this.#queue.length > 0) return false;
    this.#pruneDead();
    if (this.#workers.some(worker => !worker.busy && worker.live)) return true;
    try {
      return this.#workers.length < Math.max(this.#limit(), this.#burstLimit());
    } catch {
      return false;
    }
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
    if (this.#queue.length > 0) return undefined;
    const acquired = this.#acquireWorker(policyKey, false);
    return "failed" in acquired ? undefined : acquired.worker;
  }

  /** Closes all workers and settles any queued requests as `left`. */
  async closeAll(): Promise<void> {
    this.#warming.clear();
    this.#measured.clear();
    while (this.#queue.length > 0) {
      const queued = this.#queue.shift()!;
      queued.cleanup();
      queued.resolve(LEFT_RUN);
    }
    const closing = this.#workers.splice(0, this.#workers.length);
    for (const worker of closing) {
      worker.clearIdleTimer();
      this.#memory.left(worker);
    }
    await Promise.all(closing.map(worker => worker.session.close()));
  }

  /**
   * Runs `request` on an idle local worker (starting one lazily up to `limit`), or queues it until one frees up,
   * bounded by its deadline. An edit can leave a retry in its place when its wait expires. Never waits on `PROCESS_SLOTS`.
   */
  run(request: RrLocalRequest, queuedEdit?: () => RrLocalEdit): Promise<RrLocalOutcome> {
    if (request.signal?.aborted === true) return Promise.resolve(LEFT_RUN);
    const policyKey = policySetKey(request.policies, request.options);
    const acquired = this.#acquireWorker(policyKey, true);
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
    const edit = queuedEdit?.();
    const entry: QueuedLocal = { request, edit, policyKey, resolve: outcome => { settled = true; resolve(outcome); }, cleanup };
    request.signal?.addEventListener("abort", onAbort, { once: true });
    timer = setTimeout(() => {
      const waitedMs = Math.round(performance.now() - askedAt);
      const behind = this.#workers.filter(w => w.busy).length + Math.max(0, this.#queue.indexOf(entry));
      const waited: RrWaited = { status: "waited", waitedMs, waitMs, behind };
      if (edit === undefined) finish(waited);
      else entry.retry = edit.expired(waited);
    }, waitMs);
    timer.unref();
    this.#enqueue(entry);
    return promise;
  }

  /** Replace pending revisions of the same files in place, keeping unrelated files of a batch in their original turn. */
  #enqueue(entry: QueuedLocal): void {
    if (entry.edit === undefined) {
      this.#queue.push(entry);
      return;
    }
    const paths = new Set(entry.request.inputFiles);
    let at = this.#queue.length;
    for (let i = this.#queue.length - 1; i >= 0; i -= 1) {
      const prior = this.#queue[i]!;
      if (prior.edit?.owner !== entry.edit.owner) continue;
      if (!this.#replaced(prior, entry, paths)) continue;
      prior.cleanup();
      prior.resolve(LEFT_RUN);
      this.#queue.splice(i, 1);
      at = i;
    }
    this.#queue.splice(at, 0, entry);
  }

  #replaced(prior: QueuedLocal, entry: QueuedLocal, paths: ReadonlySet<string>): boolean {
    if (prior.policyKey !== entry.policyKey || prior.edit?.catalogRevision !== entry.edit?.catalogRevision) return false;
    if (!prior.request.inputFiles.some(path => paths.has(path))) return false;
    const inputFiles = prior.request.inputFiles.filter(path => !paths.has(path));
    if (inputFiles.length === 0) return true;
    prior.request = { ...prior.request, inputFiles };
    return false;
  }

  /** Returns an idle worker (preferring one warm for `policyKey`), spawns one up to limit (or burst limit), or reports a start error when no busy worker exists. */
  #acquireWorker(policyKey: string, allowBurst: boolean): { worker: LocalWorker | undefined } | { failed: string } {
    this.#pruneDead();
    const matching = this.#workers.find(worker => !worker.busy && worker.live && worker.lastPolicies === policyKey);
    if (matching !== undefined) return { worker: matching };
    const idle = this.#workers.find(worker => !worker.busy && worker.live);
    if (idle !== undefined) return { worker: idle };
    let maxWorkers: number;
    try {
      const base = this.#limit();
      maxWorkers = allowBurst ? Math.max(base, this.#burstLimit()) : base;
    } catch (error) {
      return { failed: error instanceof Error ? error.message : String(error) };
    }
    if (this.#workers.length >= maxWorkers) return { worker: undefined };
    try {
      const worker = new LocalWorker(this.#start, this.#memory, () => this.#queue.length > 0, evicted => this.#removeWorker(evicted));
      this.#workers.push(worker);
      return { worker };
    } catch (error) {
      if (this.#workers.some(worker => worker.busy)) return { worker: undefined };
      return { failed: `the file-local .rerail worker could not start: ${error instanceof Error ? error.message : String(error)}` };
    }
  }

  /** Runs a single `request` on `worker`, retiring the worker if its child fails/dies, then dispatches queued checks. */
  async #execute(worker: LocalWorker, request: RrLocalRequest, policyKey: string): Promise<RrLocalOutcome> {
    if (request.signal?.aborted === true) return LEFT_RUN;
    let deadlineMs: number;
    try {
      deadlineMs = this.#deadlineMs();
    } catch (error) {
      return { status: "failed", message: error instanceof Error ? error.message : String(error) };
    }
    worker.clearIdleTimer();
    worker.busy = true;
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
      this.#drain();
      this.#scheduleIdleRetire(worker);
    }
  }

  /** Runs one or more queued requests sharing `(root, policyKey)` in one native call and partitions findings back to each caller. */
  async #executeBatch(worker: LocalWorker, batch: readonly QueuedLocal[], policyKey: string): Promise<void> {
    const active: QueuedLocal[] = [];
    for (const entry of batch) {
      if (entry.request.signal?.aborted === true) entry.resolve(LEFT_RUN);
      else active.push(entry);
    }
    if (active.length === 0) {
      this.#drain();
      this.#scheduleIdleRetire(worker);
      return;
    }
    const first = active[0]!.request;
    let deadlineMs: number;
    try {
      deadlineMs = this.#deadlineMs();
    } catch (error) {
      const failed: RrLocalOutcome = { status: "failed", message: error instanceof Error ? error.message : String(error) };
      for (const entry of active) entry.resolve(failed);
      return;
    }
    const inputFiles = [...new Set(active.flatMap(entry => entry.request.inputFiles))];
    worker.clearIdleTimer();
    worker.busy = true;
    worker.lastPolicies = policyKey;
    this.#memory.used(worker);
    let outcome: RrLocalOutcome;
    try {
      outcome = await worker.session.run(
        first.root,
        { policies: [...first.policies], options: { ...first.options }, inputFiles },
        deadlineMs,
      );
      if (outcome.status === "completed" && active.length === 1 && inputFiles.length > 0) this.#measured.set(policyKey, outcome.wallMs);
      if (outcome.status !== "completed" || !worker.live) {
        this.#removeWorker(worker);
        void worker.session.close();
      }
    } catch (error) {
      this.#removeWorker(worker);
      void worker.session.close();
      outcome = { status: "failed", message: error instanceof Error ? error.message : String(error) };
    } finally {
      worker.busy = false;
      this.#drain();
      this.#scheduleIdleRetire(worker);
    }
    for (const entry of active) {
      if (entry.request.signal?.aborted === true) {
        entry.resolve(LEFT_RUN);
      } else if (outcome.status !== "completed" || active.length === 1) {
        entry.resolve(outcome);
      } else {
        const own = new Set(entry.request.inputFiles.map(path => path.replaceAll("\\", "/")));
        entry.resolve({
          ...outcome,
          files: own.size,
          findings: outcome.findings.filter(finding => finding.path === null || own.has(finding.path.replaceAll("\\", "/"))),
          failures: outcome.failures,
        });
      }
    }
  }

  /** Starts queued checks while idle/available workers exist, batching queued checks that share root and policy set. */
  #drain(): void {
    while (this.#queue.length > 0) {
      const next = this.#queue[0]!;
      const acquired = this.#acquireWorker(next.policyKey, true);
      const turn = "failed" in acquired ? acquired : acquired.worker;
      if (turn === undefined) return;
      this.#queue.shift();
      next.cleanup();
      // A retry re-enters run synchronously. Its new audit owns the result, including any worker start error.
      if (next.retry !== undefined) {
        next.resolve(next.retry().then(() => LEFT_RUN));
        continue;
      }
      if ("failed" in turn) {
        next.resolve({ status: "failed", message: turn.failed });
        continue;
      }
      const batch: QueuedLocal[] = [next];
      for (let i = 0; i < this.#queue.length; ) {
        const candidate = this.#queue[i]!;
        if (candidate.retry === undefined && candidate.request.root === next.request.root && candidate.policyKey === next.policyKey) {
          this.#queue.splice(i, 1);
          candidate.cleanup();
          batch.push(candidate);
        } else {
          i += 1;
        }
      }
      void this.#executeBatch(turn, batch, next.policyKey);
    }
  }

  #safeBaseLimit(): number {
    try {
      return this.#limit();
    } catch {
      return 1;
    }
  }

  #scheduleIdleRetire(worker: LocalWorker): void {
    if (worker.busy || !worker.live || this.#queue.length > 0 || !this.#workers.includes(worker)) return;
    if (this.#workers.length <= this.#safeBaseLimit()) return;
    worker.clearIdleTimer();
    worker.idleTimer = setTimeout(() => {
      worker.idleTimer = undefined;
      if (worker.busy || this.#queue.length > 0 || !this.#workers.includes(worker)) return;
      if (this.#workers.length <= this.#safeBaseLimit()) return;
      this.#removeWorker(worker);
      void worker.session.close();
    }, IDLE_BURST_MS);
    worker.idleTimer.unref();
  }

  #removeWorker(worker: LocalWorker): void {
    worker.clearIdleTimer();
    const index = this.#workers.indexOf(worker);
    if (index !== -1) this.#workers.splice(index, 1);
    this.#memory.left(worker);
  }

  #pruneDead(): void {
    for (let i = this.#workers.length - 1; i >= 0; i -= 1) {
      const worker = this.#workers[i]!;
      if (!worker.busy && !worker.live) {
        worker.clearIdleTimer();
        this.#workers.splice(i, 1);
        this.#memory.left(worker);
      }
    }
  }
}

/** The daemon/process-wide fast-lane pool for file-local `.rerail` checks. */
export const LOCAL_POOL = new RrLocalPool();
