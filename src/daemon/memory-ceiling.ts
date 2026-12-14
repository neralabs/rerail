/**
 * The daemon's resident-memory ceiling, as each `.rerail` child has its own (`rr-child-process.ts`). The engine parses
 * repository files in the daemon, on threads of its own, and what it takes there is outside V8's heap and its limit
 * (`heap-ceiling.ts`): a parser that never ends a file could take the machine's whole memory. A watch thread reads the
 * process's resident memory every `MEMORY_CHECK_MS`, as often as a child reports its own. Past the ceiling it tells the
 * daemon once (`onCeiling`), which restarts. The watch stops the process outright, saying why on stderr (daemon.log),
 * when the restart does not bring it back under the ceiling within the grace, or when it grows a quarter past the
 * ceiling first: a runaway parse takes more than a gigabyte a second, and would push the person's own work into swap
 * long before a graceful restart had closed everything. A thread of its own, so a main thread held in a synchronous call
 * cannot keep it from looking.
 *
 * The thread runs the code below and nothing else: no flag of this process and no environment, so no module
 * `NODE_OPTIONS` preloads is loaded into it (one that is gone by the time it starts would fail it).
 */
import { Worker } from "node:worker_threads";

/** How often the watch reads the resident memory: as often as a `.rerail` child reports its own. */
const MEMORY_CHECK_MS = 200;

/** How long a restart has, once past the ceiling, to close what the daemon holds before the watch stops it. */
const RESTART_GRACE_MS = 10_000;

/**
 * How far past the ceiling the watch stops the process without waiting for the restart: a quarter of the ceiling, and
 * at least `RUNAWAY_FLOOR_BYTES`, so a small ceiling leaves room for the restart's own allocations.
 */
const RUNAWAY_SHARE = 0.25;
const RUNAWAY_FLOOR_BYTES = 256 * 2 ** 20;

/** The watch thread's code (`watchResidentMemory`), CommonJS. */
const WATCH = `
const { parentPort, workerData } = require("node:worker_threads");
const { writeSync } = require("node:fs");
const mib = bytes => Math.round(bytes / 1048576);
const { ceiling, runaway, grace, every } = workerData;
let pastSince;
setInterval(() => {
  const rss = process.memoryUsage.rss();
  if (rss <= ceiling) {
    pastSince = undefined;
    return;
  }
  if (pastSince === undefined) {
    pastSince = Date.now();
    parentPort.postMessage(rss);
  }
  const why = rss > runaway ? "grew far past" : Date.now() - pastSince >= grace ? "stayed past" : undefined;
  if (why === undefined) return;
  writeSync(2, "rerail daemon: resident memory at " + mib(rss) + " MiB " + why + " its " + mib(ceiling) + " MiB ceiling before a restart could close it; stopped\\n");
  process.kill(process.pid, "SIGKILL");
}, every);
`;

export interface MemoryCeiling {
  ceilingBytes: number;
  /** Called once, the first time the resident memory is past `ceilingBytes`, with what it was: the daemon restarts. */
  onCeiling: (rssBytes: number) => void;
  /** How long after `onCeiling` the watch stops the process still past the ceiling; `RESTART_GRACE_MS` by default. */
  graceMs?: number;
  intervalMs?: number;
}

/**
 * Watches this process's resident memory against its ceiling (`MemoryCeiling`); returns what stops the watch. The
 * thread keeps no process alive. A watch that cannot start or fails says so on stderr, and the daemon serves on.
 */
export function watchResidentMemory({ ceilingBytes, onCeiling, graceMs = RESTART_GRACE_MS, intervalMs = MEMORY_CHECK_MS }: MemoryCeiling): () => void {
  const workerData = { ceiling: ceilingBytes, runaway: ceilingBytes + Math.max(Math.floor(ceilingBytes * RUNAWAY_SHARE), RUNAWAY_FLOOR_BYTES), grace: graceMs, every: intervalMs };
  const watch = new Worker(WATCH, { eval: true, workerData, execArgv: [], env: {} });
  watch.unref();
  watch.once("message", (rssBytes: number) => onCeiling(rssBytes));
  watch.on("error", error => {
    process.stderr.write(`rerail daemon: the memory ceiling's watch stopped: ${error instanceof Error ? error.message : String(error)}\n`);
  });
  return () => void watch.terminate();
}
