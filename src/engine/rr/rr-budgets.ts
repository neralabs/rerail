import { availableParallelism, totalmem } from "node:os";

/**
 * What a `.rerail` run's child process may take before the runner kills it, and whether it keeps a store. Each
 * default has its reason beside it and a `RERAIL_RR_*` override, read at each run.
 *
 * The figures below are the Django pack's (27 rules) with no store, on 16 threads, a full run each time: 15 s and
 * 0.8 GB on a 229-file project, 123 s and 4.7 GB on a 1,300-file one, 251 s and 7.7 GB on a 4,500-file one.
 *
 * The budgets are one child's. The runs over a whole checkout take one slot a process (`rr-run-slots.ts`): every
 * checkout's runs after edits and every audit's run take turns in it, one child at a time. Each checkout where a
 * session works may also keep a resident session child (`rr-session.ts`, decision 0727), which takes no slot: it lives
 * beside the slot's child, its threads and memory capped as a run's child's, its runs' deadlines its own. The resident
 * children of a process also share one memory budget, a child's cap (`rrMemoryBytes`, `ResidentMemory` in
 * `rr-checkout-session.ts`): past it, the least recently used session not checking is ended. So a process's `.rerail`
 * children hold about two caps at most, the machine's memory by default: the slot's child one, the resident ones one
 * together. A session checking is never ended, so while checks run the residents may hold more, each within its own
 * cap. Threads are not shared out: each child has half the cores, a resident child's threads work only while its
 * checkout's check runs, and cores shared past their count cost time, not memory. A headless `rerail scan` is a
 * process of its own, beside the daemon's, and keeps no resident child.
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
}

/**
 * 10 minutes. The JSON path stops a repository audit at 5 minutes (`AUDIT_MAX_DURATION_MS`), but a `.rerail` pack
 * reads the whole corpus in one run, and its cross-file rules are the costly part: the 4,500-file project's run took
 * 251 s on 16 threads and 274 s on 4. Ten minutes leaves room for that size on half a laptop's cores; a run past it
 * is a run no session waits for.
 */
const DEADLINE_MS = 10 * 60_000;

/**
 * 60 seconds, for reading rule files without running them (`describeRerailPolicies`). The catalog reads a pack's rules
 * in one synchronous call when it loads (`describeRerailPoliciesSync`), and the daemon answers nothing until it
 * returns (its sessions' hooks, the CLI's and the dashboard's requests wait), so an engine that hangs must not hold it
 * for a run's ten minutes. A pack is read cold once per pack version and engine build on a machine (decision 0724):
 * read again with its descriptions kept, any shipped pack takes under 0.2 s. Cold, on a 4-core Linux machine, the
 * Python pack's 538 rules took 7.7 s on 2 threads and 5.0 s on 4, and three such reads beside each other about 13 s
 * each; every other shipped pack takes under 5 s. CI's Windows runners read it about two to three times slower than
 * that, and a slower runner went past 30 s and left the whole pack out. A pack left out loses every rule in it until
 * the next load, which is worse than one slow first load, so the limit has room for a slow or busy machine. A run's
 * deadline (`RERAIL_RR_DEADLINE_MS`) never changes it: raising that for long runs would bring the long hold back.
 * `RERAIL_RR_DESCRIBE_DEADLINE_MS` replaces it.
 */
const DESCRIBE_DEADLINE_MS = 60_000;

/** The variable that replaces `DESCRIBE_DEADLINE_MS`. */
export const RR_DESCRIBE_DEADLINE = "RERAIL_RR_DESCRIBE_DEADLINE_MS";

/**
 * Half the cores, at least one. The run shares the machine with the person's editor, build and agent. With half the
 * cores the laptop stays usable and the engine still runs in parallel: the 4,500-file run took 274 s on 4 threads
 * against 251 s on 16.
 */
function defaultThreads(): number {
  return Math.max(1, Math.floor(availableParallelism() / 2));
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
  "RERAIL_RR_DEADLINE_MS", RR_DESCRIBE_DEADLINE, "RERAIL_RR_MEMORY_MB", "RERAIL_RR_THREADS", RR_STORE, "RERAIL_RR_QUIET_MS",
]);

/**
 * The budgets of a run: each `RERAIL_RR_*` variable that is set, else the caller's deadline (`deadlineMs`), else the
 * default. Throws for a variable that holds no value it takes.
 */
export function rrBudgets(deadlineMs?: number, environment: NodeJS.ProcessEnv = process.env): RrBudgets {
  return { deadlineMs: positive(environment, "RERAIL_RR_DEADLINE_MS") ?? Math.min(deadlineMs ?? DEADLINE_MS, MAX_OVERRIDE), ...childLimits(environment, defaultThreads()) };
}

/**
 * The budgets of reading rule files (`describeRerailPolicies`): a run's memory and store, with the describe's own
 * deadline, and every core by default. The read is a burst of seconds that the daemon waits for, once per pack version
 * and engine build (`DESCRIBE_DEADLINE_MS`), not a run beside the person's work: the Python pack's cold read took 5.0 s
 * on 4 threads against 7.7 s on 2. The runs' deadline is not read: a value it does not take fails runs, never the
 * catalog's reads.
 */
export function describeBudgets(environment: NodeJS.ProcessEnv = process.env): RrBudgets {
  return { deadlineMs: positive(environment, RR_DESCRIBE_DEADLINE) ?? DESCRIBE_DEADLINE_MS, ...childLimits(environment, availableParallelism()) };
}

/**
 * A child's memory cap, `RERAIL_RR_MEMORY_MB` where it is set, else half the physical memory: each run's child's and
 * each resident session child's, and the budget of a process's resident session children together (`ResidentMemory`),
 * so the residents together hold what one run's child may, beside the slot's child. Throws for a variable that holds
 * no value it takes.
 */
export function rrMemoryBytes(environment: NodeJS.ProcessEnv = process.env): number {
  const memoryMb = positive(environment, "RERAIL_RR_MEMORY_MB");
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
