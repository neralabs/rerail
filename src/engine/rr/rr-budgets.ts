import { totalmem } from "node:os";
import { engineCores } from "./cpu-quota.js";

/**
 * What a `.rerail` run's child process may take before the runner kills it, and whether it keeps a store. Each
 * default has its reason beside it and a `RERAIL_RR_*` override, read at each run.
 *
 * The figures below are the Django pack's (27 rules) with no store, on 16 threads, a full run each time: 15 s and
 * 0.8 GB on a 229-file project, 123 s and 4.7 GB on a 1,300-file one, 251 s and 7.7 GB on a 4,500-file one.
 *
 * The budgets are one child's, and also the whole pool's (`rr-run-slots.ts`, decision 0727): every `.rerail` child
 * of a process together takes half the machine. Every run over a checkout takes a turn in the pool's one queue, one
 * child computing at a time: each checkout's runs after edits, each audit's run, and each check of a checkout's
 * resident session child (`rr-session.ts`), which lives between its turns. So the threads that work are one child's,
 * half the cores. The children's memory is summed against one cap (`rrMemoryBytes`, `PoolMemory`): past it, the least
 * recently used resident session not holding the turn is ended, and the turn's child is bounded by its own cap, the
 * same one. A run at a tool call (`rr-tool-calls.ts`) takes no turn and reads no file of the checkout. A headless
 * `rerail scan` is a process of its own, beside the daemon's, and keeps no resident child.
 */
export interface RrBudgets {
  /** Wall time, from the child's start. */
  deadlineMs: number;
  /** The engine's worker threads in the child (`RERAIL_THREADS`). */
  threads: number;
  /** The child's resident memory. */
  memoryBytes: number;
  /** Whether the child keeps the engine's store of the checkout it runs in (`RR_STORE`). */
  store: boolean;
  /** Whether the child runs below this process's priority, so the daemon and the hooks it answers go first. */
  givesWay?: boolean;
}

/**
 * 10 minutes. The JSON path stops a repository audit at 5 minutes (`AUDIT_MAX_DURATION_MS`), but a `.rerail` pack
 * reads the whole corpus in one run, and its cross-file rules are the costly part: the 4,500-file project's run took
 * 251 s on 16 threads and 274 s on 4. Ten minutes leaves room for that size on half a laptop's cores; a run past it
 * is a run no session waits for.
 */
const DEADLINE_MS = 10 * 60_000;

/**
 * 5 minutes, for reading rule files without running them (`describeRerailPolicies`). A command waits for the read
 * (`describeRerailPoliciesOutcomeSync`, `rerail scan`, `rerail packs add` and the rule commands among them), and a
 * session's rules being built wait for theirs, while the daemon's thread never does (`rr-rule-reads.ts`), so an engine
 * that hangs on a file must not hold either for a run's ten minutes; a file it was stopped on is not read again until
 * it changes. A pack is read cold once per pack version and engine build on a machine (decision 0771): read again with
 * its descriptions kept, any shipped pack takes under 0.2 s. A read stopped at the deadline keeps none of what it read,
 * so on a machine slower than the deadline the pack is never read, however often it is tried, and the Python pack's
 * cold read passes a minute on one thread (decision 0771 §8). A pack left out loses every rule in it until its files
 * change, which is worse than one slow first load, so the limit has room for a small, slow or busy machine. A run's
 * deadline (`RERAIL_RR_DEADLINE_MS`) never changes it: raising that for long runs would bring the long hold back.
 * `RERAIL_RR_DESCRIBE_DEADLINE_MS` replaces it.
 */
const DESCRIBE_DEADLINE_MS = 5 * 60_000;

/**
 * 60 seconds, for a warm file-local `.rerail` check (`rr-local-pool.ts`): once a worker has compiled the policy set,
 * single-file `inputFiles` runs take milliseconds to ~2 seconds, so a minute is far past normal runtime (matching
 * `ENGINE_CALL_DEADLINE_MS`) while still bounding a pathological rule.
 */
const LOCAL_CHECK_DEADLINE_MS = 60_000;

/**
 * 5 minutes, for a cold file-local `.rerail` compile (`rr-local-pool.ts`): a fresh 1-thread worker compiling a large
 * pack (such as the Python pack's 300+ file-local rules) passes 60 seconds on busy or small runners, just as cold rule
 * reads do (decision 0771 §8). Matching `DESCRIBE_DEADLINE_MS` lets the first compile finish so warm checks follow.
 */
const LOCAL_COLD_DEADLINE_MS = DESCRIBE_DEADLINE_MS;

/** Opening and waiting for an installer share the checkout's five-second opening budget. */
export const OPEN_WAIT_MS = 5_000;

/** The variable that replaces the file-local worker pool size (`localWorkerCount`). */
export const RR_LOCAL_WORKERS = "RERAIL_RR_LOCAL_WORKERS";

/** The variable that replaces `DESCRIBE_DEADLINE_MS`. */
export const RR_DESCRIBE_DEADLINE = "RERAIL_RR_DESCRIBE_DEADLINE_MS";

/**
 * Half the cores, at least one. The run shares the machine with the person's editor, build and agent. With half the
 * cores the laptop stays usable and the engine still runs in parallel: the 4,500-file run took 274 s on 4 threads
 * against 251 s on 16.
 */
function defaultThreads(): number {
  return Math.max(1, Math.floor(engineCores() / 2));
}

/**
 * Half the physical memory. The engine's own chunk budget does not bound a run, and a run larger than half the machine
 * would push the person's own work into swap long before it finished, so it is stopped there. On a 16 GB laptop the
 * limit is 8 GB: the 1,300-file project's run (4.7 GB) fits, and the 4,500-file one (7.2 GB on 4 threads) just fits.
 */
function defaultMemoryBytes(): number {
  return Math.floor(totalmem() / 2);
}

/**
 * No store, by default. With the engine's store, a repeat run on an unchanged checkout takes under half a second, and
 * a run after an edit of a 229-file project 3.4 s against 13 s. But on larger projects the store's run after an edit
 * costs more than a full run without it (184 s and 6.0 GB against 123 s and 4.7 GB on the 1,300-file project, 493 s
 * and 8.5 GB against 251 s and 7.7 GB on the 4,500-file one), and its first run peaks about 1.7 times higher. Memory
 * is the limit on a laptop, and sessions run after edits, so the child runs with no store. To revisit when the store's
 * cost after an edit is fixed. `RERAIL_RR_STORE=checkout` keeps the engine's store of the checkout the child runs in.
 */
const RR_STORE = "RERAIL_RR_STORE";

/**
 * The runner's own settings, which this process reads and its child never sees: the budgets here and the quiet period
 * of the runs after edits (`rr-edit-runs.ts`). The engine's own `RERAIL_RR_*` variables (`RERAIL_RR_LIB`, the library
 * the engine reads its includes from) do reach the child.
 */
export const RUNNER_SETTINGS: ReadonlySet<string> = new Set([
  "RERAIL_RR_DEADLINE_MS", RR_DESCRIBE_DEADLINE, "RERAIL_RR_MEMORY_MB", "RERAIL_RR_THREADS", RR_STORE, "RERAIL_RR_QUIET_MS", RR_LOCAL_WORKERS,
]);

/**
 * The budgets of a run: each `RERAIL_RR_*` variable that is set, else the caller's deadline (`deadlineMs`), else the
 * default. Throws for a variable that holds no value it takes.
 */
export function rrBudgets(deadlineMs?: number, environment: NodeJS.ProcessEnv = process.env): RrBudgets {
  return { deadlineMs: positive(environment, "RERAIL_RR_DEADLINE_MS") ?? Math.min(deadlineMs ?? DEADLINE_MS, MAX_OVERRIDE), ...childLimits(environment, defaultThreads()) };
}

/**
 * How long a run waits for its turn in the `.rerail` pool at most (`rr-run-slots.ts`, decision 0781): its own deadline
 * (`rrBudgets`, the caller's `deadlineMs` else the default), so a run asked for ends within twice its deadline. Where
 * `RERAIL_RR_DEADLINE_MS` holds no value it takes, the caller's deadline or the default: the run fails for it anyway.
 */
export function turnWaitMs(deadlineMs?: number, environment: NodeJS.ProcessEnv = process.env): number {
  try {
    return rrBudgets(deadlineMs, environment).deadlineMs;
  } catch {
    return Math.min(deadlineMs ?? DEADLINE_MS, MAX_OVERRIDE);
  }
}

/**
 * The budgets of reading rule files (`describeRerailPolicies`): a run's memory and store, with the describe's own
 * deadline, and every core by default. The read is a burst, once per pack version and engine build
 * (`DESCRIBE_DEADLINE_MS`), not a run beside the person's work: the more threads it has, the sooner it ends (decision
 * 0771 §7, §8). The runs' deadline is not read: a value it does not take fails runs, never the catalog's reads.
 */
export function describeBudgets(environment: NodeJS.ProcessEnv = process.env): RrBudgets {
  return { deadlineMs: positive(environment, RR_DESCRIBE_DEADLINE) ?? DESCRIBE_DEADLINE_MS, ...childLimits(environment, engineCores()) };
}

/**
 * How long one read of rule files may take (`describeBudgets`), for a caller that waits on reads: where
 * `RERAIL_RR_DESCRIBE_DEADLINE_MS` holds no value it takes, the default, since the read itself fails for it anyway.
 */
export function describeDeadlineMs(environment: NodeJS.ProcessEnv = process.env): number {
  try {
    return positive(environment, RR_DESCRIBE_DEADLINE) ?? DESCRIBE_DEADLINE_MS;
  } catch {
    return DESCRIBE_DEADLINE_MS;
  }
}

/**
 * Compiling a pack is a full program run, not a description or an edit. Keep the full run's safety cap. One that no
 * session has asked for runs beside the sessions, below their priority (`givesWay`).
 */
export function preparationBudgets(givesWay = true): RrBudgets {
  return { deadlineMs: DEADLINE_MS, ...childLimits(process.env, defaultThreads()), store: false, givesWay };
}

/**
 * The budgets of a file-local `.rerail` worker (`rr-local-pool.ts`): 1 engine thread (single-file checks never need
 * multi-core fan-out), no checkout store, the process's memory cap, and a 60 s deadline (`RERAIL_RR_DEADLINE_MS`
 * replaces it when set).
 */
export function localWorkerBudgets(environment: NodeJS.ProcessEnv = process.env): RrBudgets {
  return {
    deadlineMs: positive(environment, "RERAIL_RR_DEADLINE_MS") ?? LOCAL_CHECK_DEADLINE_MS,
    threads: 1,
    memoryBytes: rrMemoryBytes(environment),
    store: false,
  };
}

/**
 * The deadline of a cold file-local `.rerail` compile on a fresh 1-thread worker (`rr-local-pool.ts`), and of a check
 * queued behind one: 5 minutes (`LOCAL_COLD_DEADLINE_MS`), or `RERAIL_RR_DEADLINE_MS` when explicitly set.
 */
export function localWorkerColdDeadlineMs(environment: NodeJS.ProcessEnv = process.env): number {
  return positive(environment, "RERAIL_RR_DEADLINE_MS") ?? LOCAL_COLD_DEADLINE_MS;
}

/**
 * How many 1-thread file-local `.rerail` workers the pool keeps at most: `RERAIL_RR_LOCAL_WORKERS` when set, else a
 * quarter of the machine's cores clamped to 1..4, so concurrent agent edits run in parallel without taking more than
 * half the machine beside the cross-file index lane.
 */
export function localWorkerCount(environment: NodeJS.ProcessEnv = process.env): number {
  return positive(environment, RR_LOCAL_WORKERS) ?? Math.max(1, Math.min(4, Math.floor(engineCores() / 4)));
}

/**
 * A child's memory cap, `RERAIL_RR_MEMORY_MB` where it is set, else half the physical memory: each run's child's and
 * each resident session child's, and the budget of a process's `.rerail` children together (`PoolMemory`), so the
 * pool holds what one run's child may. Throws for a variable that holds no value it takes.
 */
export function rrMemoryBytes(environment: NodeJS.ProcessEnv = process.env): number {
  const memoryMb = positive(environment, "RERAIL_RR_MEMORY_MB");
  return memoryMb === undefined ? defaultMemoryBytes() : memoryMb * 1024 ** 2;
}

/**
 * The daemon's own resident-memory ceiling (`daemon/memory-ceiling.ts`), `RERAIL_DAEMON_MEMORY_MB` where it is set,
 * else half the physical memory, as a child's (`rrMemoryBytes`): the engine parses repository files in the daemon too,
 * and a parse past it would push the person's own work into swap as a run past a child's would. Throws for a variable
 * that holds no value it takes.
 */
export function daemonMemoryBytes(environment: NodeJS.ProcessEnv = process.env): number {
  const memoryMb = positive(environment, "RERAIL_DAEMON_MEMORY_MB");
  return memoryMb === undefined ? defaultMemoryBytes() : memoryMb * 1024 ** 2;
}

/** A child's threads, memory and store: each `RERAIL_RR_*` variable that is set, else the default (`threads`, the caller's). */
function childLimits(environment: NodeJS.ProcessEnv, threads: number): Omit<RrBudgets, "deadlineMs"> {
  return {
    threads: positive(environment, "RERAIL_RR_THREADS") ?? threads,
    memoryBytes: rrMemoryBytes(environment),
    store: keepsStore(environment),
  };
}

/** Whether `RR_STORE` asks for the checkout's store: `checkout`; `off` or unset, no store. */
function keepsStore(environment: NodeJS.ProcessEnv): boolean {
  const text = environment[RR_STORE];
  if (text === undefined || text === "" || text === "off") return false;
  if (text === "checkout") return true;
  throw new Error(`${RR_STORE} is ${JSON.stringify(text)}: it takes "off" or "checkout"`);
}

/** The largest value an override takes: Node runs a timer set for longer at once, so a deadline past it would end every run. */
const MAX_OVERRIDE = 2_147_483_647;

/** The whole number from 1 to `MAX_OVERRIDE` that `name` holds, or undefined when it is unset. */
function positive(environment: NodeJS.ProcessEnv, name: string): number | undefined {
  const text = environment[name];
  if (text === undefined || text === "") return undefined;
  const value = Number(text);
  if (!Number.isInteger(value) || value <= 0 || value > MAX_OVERRIDE) {
    throw new Error(`${name} is ${JSON.stringify(text)}: it takes a whole number from 1 to ${MAX_OVERRIDE}`);
  }
  return value;
}
