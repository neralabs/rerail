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
import { localWorkerBudgets, localWorkerColdDeadlineMs, localWorkerCount } from "./rr-budgets.js";
import type { ResidentRrSession, StartResidentSession } from "./rr-checkout-session.js";
import type { LocalProgram } from "./programs/rr-pack-program.js";
import { mib, told } from "./rr-repository-session.js";
import type { RrRunOutcome } from "./rr-runner.js";
import { LEFT_RUN, type LeftRunEnd, type PoolMember, type PoolMemory, type PoolPressure, PROCESS_SLOTS, type RrWaited } from "./rr-run-slots.js";
import { RrSession, type RrSessionRun } from "./rr-session.js";

/** One file-local check request: the checkout root, the file-local policies taking `inputFiles`, and their options. */
export interface RrLocalRequest extends LocalProgram {
  readonly root: string;
  /** A key selects a private copy, opening it once. Null asks for preparation without a shared image. */
  readonly programKey?: string | null | undefined;
  /** Content fingerprint of the policy files and their includes; distinguishes edited rules at the same paths. */
  readonly policyFingerprint?: string | undefined;
  readonly inputFiles: readonly string[];
  readonly signal?: AbortSignal | undefined;
}

/** How a file-local check ended in the pool: the runner's outcome, `left` if aborted, or `waited` past its wait. */
export type RrLocalOutcome = RrRunOutcome | LeftRunEnd | RrWaited;

/** Starts a 1-thread resident worker for file-local checks. */
const startLocalWorker: StartResidentSession = reported => new RrSession(localWorkerBudgets(), reported);

/** Room for the four JavaScript packs even if each splits in two. PoolMemory also bounds their combined RSS. */
const PROGRAMS_PER_WORKER = 8;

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
  /** Policy-set keys this worker has checked files with: it holds in memory the program those files' runs read. */
  // not checkout-keyed: policy-set keys, shared across checkouts
  readonly checkedPolicies = new Set<string>();
  // not checkout-keyed: each program digest and split path names a private store until this worker exits.
  readonly programs = new Set<string>();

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
  }

  /** A worker runs one request at a time. A failed open retires it before another request can use that key. */
  run(request: RrLocalRequest, policyKey: string, deadlineMs: number): Promise<RrRunOutcome> {
    const key = this.#key(request.programKey, policyKey);
    this.busy = true;
    this.cold = !this.compiledPolicies.has(policyKey);
    this.#memory.used(this);
    const { policies, options, inputFiles } = request;
    const input = { policies: [...policies], options: { ...options }, inputFiles: [...inputFiles] };
    return this.session.run(request.root, { ...input, programKey: key, programRules: request.rules }, deadlineMs);
  }

  /**
   * The key the run sends: its store's where this worker opened that program, none where this worker compiled the
   * policy set with no key (a small program's, before it was stored), which it holds as main's worker does, so it
   * never opens the stored copy beside it.
   */
  #key(programKey: RrLocalRequest["programKey"], policyKey: string): RrSessionRun["programKey"] {
    if (typeof programKey !== "string") return programKey;
    if (this.programs.has(programKey)) return { resident: programKey };
    if (this.compiledPolicies.has(policyKey)) return undefined;
    this.programs.add(programKey);
    return programKey;
  }

  sweep(): void {
    // Checkout-level cleanup is handled via `RrLocalPool.forget(root)`.
  }
}

/** A file-local check waiting for a free worker. */
interface QueuedLocal {
  readonly request: RrLocalRequest;
  readonly policyKey: string;
  readonly cold: boolean;
  readonly resolve: (outcome: RrLocalOutcome) => void;
  readonly cleanup: () => void;
}

/**
 * The idle worker a request takes: one that checked files with its policy set, which holds the program in memory as
 * main's worker does after its first check; else one holding the program (opened, warmed or compiled with no key);
 * else one with room to open another. A warm-up that opened a stored program has read no file's part of it yet.
 */
function preferredWorker(idle: readonly LocalWorker[], policyKey: string, key: string | undefined): LocalWorker | undefined {
  return idle.find(worker => worker.checkedPolicies.has(policyKey))
    ?? idle.find(worker => worker.compiledPolicies.has(policyKey))
    ?? idle.find(worker => key === undefined || worker.programs.size < PROGRAMS_PER_WORKER);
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
  /** A worker frees its slot immediately, but shutdown owns it until its child and folder are gone. */
  // not checkout-keyed: the closes of retired workers, each removed once it ends.
  readonly #retiring = new Set<Promise<void>>();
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

  /** Do not queue one half of a cold program behind the other on a single worker. */
  get canDivide(): boolean {
    try {
      return this.#limit() > 1;
    } catch {
      return false; // Let worker acquisition report a bad limit as a check failure.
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

  /** Whether a live worker checked files with this policy set: it holds the program in memory (`preferredWorker`). */
  holds(program: Pick<RrLocalRequest, "policies" | "options" | "policyFingerprint">): boolean {
    const policyKey = policySetKey(program.policies, program.options, program.policyFingerprint);
    return this.#workers.some(worker => worker.live && worker.checkedPolicies.has(policyKey));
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
    const first = this.#warmWorker(policyKey, request.programKey);
    if (first === undefined) return Promise.resolve();
    const warmRequest: RrLocalRequest = { ...request, inputFiles: [] };
    // A close can remove this entry and a new checkout can start warming the same policies before a pass ends.
    const current = (): boolean => this.#warming.get(policyKey)?.promise === promise;
    const needed = (): boolean => current() && !this.#measured.has(policyKey);
    const promise: Promise<void> = (async () => {
      const cold = await this.#execute(first, warmRequest, policyKey);
      if (cold.status !== "completed" || !needed()) return;
      const second = this.#warmWorker(policyKey, request.programKey);
      if (second === undefined) return;
      const measured = await this.#execute(second, warmRequest, policyKey);
      if (measured.status === "completed" && needed()) this.#measured.set(policyKey, measured.wallMs);
    })().finally(() => {
      if (current()) this.#warming.delete(policyKey);
    });
    this.#warming.set(policyKey, { root: request.root, promise });
    return promise;
  }

  #warmWorker(policyKey: string, key: RrLocalRequest["programKey"]): LocalWorker | undefined {
    if (!this.hasCapacity) return undefined;
    const acquired = this.#acquireWorker(policyKey, key ?? undefined);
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
    for (const worker of [...this.#workers]) this.#removeWorker(worker);
    await Promise.all(this.#retiring);
  }

  /**
   * Runs `request` on an idle local worker (starting one lazily up to `limit`), or queues it until one frees up,
   * bounded by its deadline. Never waits on `PROCESS_SLOTS`.
   */
  run(request: RrLocalRequest): Promise<RrLocalOutcome> {
    if (request.signal?.aborted === true) return Promise.resolve(LEFT_RUN);
    const policyKey = policySetKey(request.policies, request.options, request.policyFingerprint);
    const acquired = this.#forEdit(request, policyKey);
    if ("failed" in acquired) return Promise.resolve({ status: "failed", message: acquired.failed });
    if (acquired.worker !== undefined) return this.#execute(acquired.worker, request, policyKey);

    const isCold = !this.#workers.some(worker => worker.live && worker.compiledPolicies.has(policyKey));
    let waitMs: number;
    try {
      const waitingOnCold = isCold
        || this.#workers.some(worker => worker.busy && worker.cold)
        || this.#queue.some(queued => queued.cold);
      waitMs = waitingOnCold ? this.#coldDeadlineMs() : this.#deadlineMs();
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
    const entry: QueuedLocal = { request, policyKey, cold: isCold, resolve: outcome => { settled = true; resolve(outcome); }, cleanup };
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

  /**
   * The worker for an edit (`#acquireWorker`), or none while every worker that checked files with its policy set runs
   * a warm check: such a worker holds the program in memory, so the edit waits for it rather than another worker
   * opening or preparing a copy. A worker compiling cold is not waited for.
   */
  #forEdit(request: RrLocalRequest, policyKey: string): { worker: LocalWorker | undefined } | { failed: string } {
    const holders = this.#workers.filter(worker => worker.live && worker.checkedPolicies.has(policyKey));
    if (holders.length > 0 && holders.every(worker => worker.busy && !worker.cold)) return { worker: undefined };
    return this.#acquireWorker(policyKey, request.programKey ?? undefined);
  }

  /** The preferred idle worker (`preferredWorker`), else a new one up to the limit. */
  #acquireWorker(policyKey: string, key?: string): { worker: LocalWorker | undefined } | { failed: string } {
    this.#pruneDead();
    const idle = this.#workers.filter(worker => !worker.busy);
    const taken = preferredWorker(idle, policyKey, key);
    if (taken !== undefined) return { worker: taken };
    try {
      if (this.#workers.length >= this.#limit()) {
        if (idle[0] === undefined) return { worker: undefined };
        // Native sessions close on process exit. Recycle a full worker only when the pool has no spare slot.
        this.#removeWorker(idle[0]);
      }
    } catch (error) {
      return { failed: error instanceof Error ? error.message : String(error) };
    }
    return this.#spawn();
  }

  #spawn(): { worker: LocalWorker | undefined } | { failed: string } {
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
    try {
      const deadlineMs = worker.compiledPolicies.has(policyKey) ? this.#deadlineMs() : this.#coldDeadlineMs();
      const outcome = await worker.run(request, policyKey, deadlineMs);
      this.#finished(worker, outcome, policyKey, request.inputFiles.length > 0);
      return outcome;
    } catch (error) {
      // Reading the deadline can fail before this worker takes the request.
      if (worker.busy) this.#removeWorker(worker);
      return { status: "failed", message: error instanceof Error ? error.message : String(error) };
    } finally {
      if (worker.busy) {
        worker.busy = false;
        worker.cold = false;
        this.#drain();
      }
    }
  }

  #finished(worker: LocalWorker, outcome: RrRunOutcome, policyKey: string, checkedFiles: boolean): void {
    if (outcome.status === "completed") {
      worker.compiledPolicies.add(policyKey);
      if (checkedFiles) {
        worker.checkedPolicies.add(policyKey);
        this.#measured.set(policyKey, outcome.wallMs);
      }
    }
    if (outcome.status !== "completed" || !worker.live) this.#removeWorker(worker);
  }

  /** Starts queued checks while idle/available workers exist; one waiting for its program's busy worker lets later ones start. */
  #drain(): void {
    for (let at = 0; at < this.#queue.length;) {
      const next = this.#queue[at]!;
      const acquired = this.#forEdit(next.request, next.policyKey);
      if ("failed" in acquired) {
        this.#queue.splice(at, 1);
        next.cleanup();
        next.resolve({ status: "failed", message: acquired.failed });
      } else if (acquired.worker === undefined) {
        at += 1;
      } else {
        this.#queue.splice(at, 1);
        next.cleanup();
        void this.#execute(acquired.worker, next.request, next.policyKey).then(next.resolve);
      }
    }
  }

  #removeWorker(worker: LocalWorker): void {
    const index = this.#workers.indexOf(worker);
    if (index === -1) return;
    this.#workers.splice(index, 1);
    this.#memory.left(worker);
    const closed = worker.session.close();
    this.#retiring.add(closed);
    const done = (): void => { this.#retiring.delete(closed); };
    void closed.then(done, done);
  }

  #pruneDead(): void {
    for (let i = this.#workers.length - 1; i >= 0; i -= 1) {
      const worker = this.#workers[i]!;
      if (!worker.busy && !worker.live) this.#removeWorker(worker);
    }
  }
}

/** The daemon/process-wide fast-lane pool for file-local `.rerail` checks. */
export const LOCAL_POOL = new RrLocalPool();
