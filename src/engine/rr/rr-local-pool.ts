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
import type { AuditMode } from "../audit/audit.js";
import { localWorkerBudgets, localWorkerColdDeadlineMs, localWorkerCount } from "./rr-budgets.js";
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
  /** Content fingerprint of the policy files and their includes; distinguishes edited rules at the same paths. */
  readonly policyFingerprint?: string | undefined;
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
  /** Whether the run currently executing on this worker is compiling an uncached policy set cold. */
  cold = false;
  /** Policy-set keys (paths, options, and content fingerprint when supplied) this worker has completed a run for. */
  // not checkout-keyed: policy-set keys (policies + options + content fingerprint), shared across checkouts
  readonly compiledPolicies = new Set<string>();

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

/** A session's queued edit keeps its turn after the audit's wait ends. Rebuild the check only at that turn. */
export interface RrLocalEdit {
  /** The record the edit's check belongs to: a newer write of a file in the same record takes the older one's turn. */
  readonly owner: object;
  /** The kind of audit it records: a newer check takes only the turn of one of its own kind, so of its own key. */
  readonly mode: AuditMode;
  expired(waited: RrWaited): { run(): void; leave(): void };
}

/** A file-local check waiting for a free worker. */
interface QueuedLocal {
  request: RrLocalRequest;
  readonly edit: RrLocalEdit | undefined;
  /** Set once the edit's wait ended: the entry keeps its place, and this runs the edit's retry when its turn comes. */
  retry?: ReturnType<RrLocalEdit["expired"]>;
  readonly policyKey: string;
  readonly cold: boolean;
  readonly resolve: (outcome: RrLocalOutcome) => void;
  readonly cleanup: () => void;
}

/** Stable key identifying a file-local policy set, its option values, and its content fingerprint when supplied. */
function policySetKey(
  policies: readonly string[],
  options: Readonly<Record<string, Readonly<Record<string, unknown>>>>,
  policyFingerprint?: string,
): string {
  return policyFingerprint === undefined
    ? JSON.stringify([policies, options])
    : JSON.stringify([policies, options, policyFingerprint]);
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
  /** Checkouts share a warm-up by policy set, but only its starting checkout may run the second pass. */
  readonly #warming = new Map<string, { root: string; promise: Promise<void> }>();
  /** While an expired edit's retry starts (`#retryAt`), where in the queue a check it asks for waits. */
  #insertAt: number | undefined;
  #holders = 0;

  constructor(
    start: StartResidentSession = startLocalWorker,
    memory: PoolMemory = PROCESS_SLOTS.memory,
    limit: () => number = localWorkerCount,
    deadlineMs?: () => number,
    coldDeadlineMs?: () => number,
  ) {
    this.#start = start;
    this.#memory = memory;
    this.#limit = limit;
    this.#deadlineMs = deadlineMs ?? (() => localWorkerBudgets().deadlineMs);
    this.#coldDeadlineMs = coldDeadlineMs ?? deadlineMs ?? (() => localWorkerColdDeadlineMs());
  }

  /** Whether a check asked now can start immediately on an idle or newly spawned worker without queuing. */
  get hasCapacity(): boolean {
    if (this.#queue.length > 0) return false;
    this.#pruneDead();
    if (this.#workers.some(worker => !worker.busy && worker.live)) return true;
    try {
      return this.#workers.length < this.#limit();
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
    policyFingerprint?: string,
  ): number | undefined {
    return this.#measured.get(policySetKey(policies, options, policyFingerprint));
  }

  /**
   * Primes an idle/new worker for this policy set (`inputFiles: []`, reading no files) and runs a second empty-input
   * pass to record its warm fixed cost (`#measured`). Shared across all sessions and checkouts: returns immediately
   * if this policy set is already measured, joins an in-flight warm-up for the same set, and never queues behind
   * busy workers (so warm-ups never contend with live edit checks or flip `hasCapacity` false).
   */
  warm(request: Omit<RrLocalRequest, "inputFiles" | "signal">): Promise<void> {
    if (request.policies.length === 0) return Promise.resolve();
    const policyKey = policySetKey(request.policies, request.options, request.policyFingerprint);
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
   * bounded by its deadline. An edit's check (`queuedEdit`) that waits out its deadline keeps its place in the queue,
   * and its retry runs there. Never waits on `PROCESS_SLOTS`.
   */
  run(request: RrLocalRequest, queuedEdit?: () => RrLocalEdit): Promise<RrLocalOutcome> {
    if (request.signal?.aborted === true) return Promise.resolve(LEFT_RUN);
    const policyKey = policySetKey(request.policies, request.options, request.policyFingerprint);
    const acquired = this.#acquireWorker(policyKey);
    if ("failed" in acquired) return Promise.resolve({ status: "failed", message: acquired.failed });
    if (acquired.worker !== undefined) return this.#execute(acquired.worker, request, policyKey);

    const isCold = !this.#workers.some(worker => worker.live && worker.compiledPolicies.has(policyKey));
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
    const entry: QueuedLocal = { request, edit, policyKey, cold: isCold, resolve: outcome => { settled = true; resolve(outcome); }, cleanup };
    // An edit's check can take an older check's turn or a retry's (`#enqueue`): it waits on a cold compile only where
    // one runs, or waits ahead of that turn.
    this.#enqueue(entry);
    let waitMs: number;
    try {
      const waitingOnCold = isCold
        || this.#workers.some(worker => worker.busy && worker.cold)
        || this.#queue.slice(0, this.#queue.indexOf(entry)).some(queued => queued.cold);
      waitMs = waitingOnCold ? this.#coldDeadlineMs() : this.#deadlineMs();
    } catch (error) {
      finish({ status: "failed", message: error instanceof Error ? error.message : String(error) });
      return promise;
    }
    request.signal?.addEventListener("abort", onAbort, { once: true });
    timer = setTimeout(() => {
      const waitedMs = Math.round(performance.now() - askedAt);
      const behind = this.#workers.filter(w => w.busy).length + Math.max(0, this.#queue.indexOf(entry));
      const waited: RrWaited = { status: "waited", waitedMs, waitMs, behind };
      if (edit === undefined) finish(waited);
      else {
        entry.retry = edit.expired(waited);
        // Only this attempt stops waiting: the abort listener stays until the entry leaves the queue.
        resolve(waited);
      }
    }, waitMs);
    timer.unref();
    return promise;
  }

  /**
   * Queues `entry` at an expired edit's turn while its retry starts (`#insertAt`), else last, or, for an edit, at the
   * earliest turn of the older checks of its files it replaces.
   */
  #enqueue(entry: QueuedLocal): void {
    if (this.#insertAt !== undefined) {
      this.#queue.splice(this.#insertAt, 0, entry);
      this.#insertAt += 1;
      return;
    }
    const at = entry.edit === undefined ? this.#queue.length : this.#replaceOlder(entry, entry.edit);
    this.#queue.splice(at, 0, entry);
  }

  /**
   * Removes the queued checks of the same record and kind that only `entry`'s files hold, and gives the place `entry`
   * takes: a log audit's check never takes a write's, nor a write's a log audit's.
   */
  #replaceOlder(entry: QueuedLocal, edit: RrLocalEdit): number {
    const paths = new Set(entry.request.inputFiles);
    let at = this.#queue.length;
    for (let i = this.#queue.length - 1; i >= 0; i -= 1) {
      const prior = this.#queue[i]!;
      if (prior.edit?.owner !== edit.owner || prior.edit.mode !== edit.mode || !this.#replaced(prior, paths)) continue;
      prior.cleanup();
      prior.resolve(LEFT_RUN);
      this.#queue.splice(i, 1);
      at = i;
    }
    return at;
  }

  /** Whether a newer write of `paths` replaces `prior` whole; one that also holds other files keeps only those. */
  #replaced(prior: QueuedLocal, paths: ReadonlySet<string>): boolean {
    if (!prior.request.inputFiles.some(path => paths.has(path))) return false;
    const inputFiles = prior.request.inputFiles.filter(path => !paths.has(path));
    if (inputFiles.length === 0) return true;
    prior.request = { ...prior.request, inputFiles };
    return false;
  }

  /** Returns an idle worker (preferring one warm for `policyKey`), spawns one if under limit, or reports a start error when no busy worker exists. */
  #acquireWorker(policyKey: string): { worker: LocalWorker | undefined } | { failed: string } {
    this.#pruneDead();
    const matching = this.#workers.find(worker => !worker.busy && worker.live && worker.compiledPolicies.has(policyKey));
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
    const isCold = !worker.compiledPolicies.has(policyKey);
    let deadlineMs: number;
    try {
      deadlineMs = isCold ? this.#coldDeadlineMs() : this.#deadlineMs();
    } catch (error) {
      return { status: "failed", message: error instanceof Error ? error.message : String(error) };
    }
    worker.busy = true;
    worker.cold = isCold;
    this.#memory.used(worker);
    try {
      const outcome = await worker.session.run(
        request.root,
        { policies: [...request.policies], options: { ...request.options }, inputFiles: [...request.inputFiles] },
        deadlineMs,
      );
      if (outcome.status === "completed") {
        worker.compiledPolicies.add(policyKey);
        if (request.inputFiles.length > 0) this.#measured.set(policyKey, outcome.wallMs);
      }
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
      worker.cold = false;
      this.#drain();
    }
  }

  /**
   * Starts queued checks while idle/available workers exist. An expired edit's turn starts its retry instead
   * (`#retryAt`).
   */
  #drain(): void {
    while (this.#queue.length > 0) {
      const next = this.#queue[0]!;
      if (next.retry !== undefined) {
        this.#retryAt(next);
        continue;
      }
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
      void this.#execute(acquired.worker, next.request, next.policyKey).then(next.resolve);
    }
  }

  /**
   * Takes the expired edit at the head of the queue out and starts its retry, which asks for its check before this
   * returns: the check takes a worker as any other does (`#drain` runs as one frees), records a worker that cannot
   * start, or waits first in line.
   */
  #retryAt(expired: QueuedLocal): void {
    this.#queue.shift();
    expired.cleanup();
    this.#insertAt = 0;
    try {
      expired.retry!.run();
    } finally {
      this.#insertAt = undefined;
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
