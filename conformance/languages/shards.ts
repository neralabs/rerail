/**
 * The conformance check spread over processes and machines. Each pack's scoring is a list of jobs (`planPack`), which
 * any process making the same plan can run; a report is made from all their results, in order, so it is the report one
 * process running every job writes.
 *
 * `--check --shard <k>/<n>` runs shard k of n of every pack's jobs: within each source of each pack (its fixture units,
 * then its sample rules), the k-th of n runs of consecutive jobs of about equal weight. It writes the results under a
 * directory, one file per pack (`<pack>/<k>-of-<n>.bin`), so CI's shards each score a share of every pack on a machine of
 * their own. `--check --results <dir>` then makes every pack's report from the results all shards wrote, and judges the
 * gated tool-packs and the packs' own rules. A plain `--check` is both, as shard 1 of 1, into a temporary directory.
 *
 * On each machine the work goes to worker processes (worker.ts), one per core and per 5 GiB of memory (`WorkerPool`):
 * the engine evaluates one workspace at a time per process. A shard's jobs go out in chunks, as workers come free.
 */
import { fork, type ChildProcess } from "node:child_process";
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { availableParallelism, totalmem } from "node:os";
import { basename, join } from "node:path";
import { fileURLToPath } from "node:url";
import { deserialize, serialize } from "node:v8";
import type { DocumentGates, ToolPackVerdict } from "./gates.js";
import { gatedToolPacks } from "./manifest.js";
import { loadPack, RERAIL_ROOT } from "./pack.js";
import type { T4Report } from "./report.js";
import type { Job, JobResult, RunOptions } from "./runner.js";

/** The options every process plans with: a function (the samples-directory test seam) cannot travel. */
export type PlanOptions = Omit<RunOptions, "samplesDirectory">;

/**
 * What a worker is asked. `jobs` plans the pack, compiling its rules; `evaluate` runs jobs, planning the pack if this
 * worker has not, with the rules the `jobs` plan compiled (`compiles`), compiling each only when a job needs it.
 */
export type WorkerRequest =
  | { kind: "jobs"; directory: string; options: PlanOptions }
  | { kind: "evaluate"; directory: string; options: PlanOptions; compiles: string[]; jobs: number[] }
  | { kind: "report"; directory: string; options: PlanOptions; results: string }
  | { kind: "documents"; directory: string; tool: string }
  | { kind: "judge"; directory: string; report: T4Report; tool: string; documents: DocumentGates }
  | { kind: "own"; directory: string };

/** A worker's answer, of its request's `kind`, or the error that stopped it. */
export type WorkerResponse =
  | { kind: "jobs"; jobs: JobOutline[]; compiles: string[] }
  | { kind: "evaluate"; results: JobResult[] }
  | { kind: "report"; report: T4Report }
  | { kind: "documents"; documents: DocumentGates }
  | { kind: "judge"; verdict: ToolPackVerdict }
  | { kind: "error"; error: string };

/** A shard of the jobs: the `index`-th (1-based) of `count`. */
export interface Shard {
  index: number;
  count: number;
}

/** `<k>/<n>`, with 1 ≤ k ≤ n. */
export function parseShard(text: string): Shard {
  const match = /^(\d+)\/(\d+)$/u.exec(text);
  const shard = match === null ? undefined : { index: Number(match[1]), count: Number(match[2]) };
  if (shard === undefined || shard.count < 1 || shard.index < 1 || shard.index > shard.count) throw new Error(`--shard takes <k>/<n> with 1 ≤ k ≤ n, not ${text}`);
  return shard;
}

/** What the parent knows of a job, to share jobs out: everything but running it. */
export type JobOutline = Pick<Job, "source" | "weight" | "group">;

/**
 * Target slices per shard for a non-empty language `group` when that group dominates a source block: keeps duplicate
 * language compilation small while preventing a single large language group from overloading one shard.
 */
const GROUP_SLICES_PER_SHARD = 4;

interface JobSlice {
  pack: number;
  block: number;
  indices: number[];
  weight: number;
}

/**
 * Splits each pack's jobs into contiguous `source` blocks, grouped by `group` (groups in order of first appearance,
 * jobs in order within them), and assigns every job to one of `shard.count` shards by global longest-processing-time
 * (LPT) bin-packing across all packs:
 * - ungrouped jobs (`group === ""`: samples and `.rerail` fixture batches) are scheduled individually;
 * - grouped jobs (JSON fixture units with custom `languageOptions`) stay together when their group fits within a slice
 *   target, or split into contiguous chunks of about that target so duplicate language compilation stays low.
 * Returns, per pack and source block, the job indices assigned to `shard` in grouped order (`oneLanguage: true`).
 */
export function shardPackJobs(packs: readonly (readonly JobOutline[])[], shard: Shard): number[][][] {
  const packBlocks = packs.map(jobs => {
    const blocks: number[][] = [];
    for (const [index, job] of jobs.entries()) {
      if (index === 0 || jobs[index - 1]!.source !== job.source) blocks.push([]);
      blocks.at(-1)!.push(index);
    }
    return blocks.map(block => {
      const groups = new Map<string, number[]>();
      for (const index of block) {
        const group = groups.get(jobs[index]!.group);
        if (group === undefined) groups.set(jobs[index]!.group, [index]);
        else group.push(index);
      }
      return { groups, grouped: [...groups.values()].flat() };
    });
  });

  const slices: JobSlice[] = [];
  for (const [pack, blocks] of packBlocks.entries()) {
    const jobs = packs[pack]!;
    for (const [block, { groups, grouped }] of blocks.entries()) {
      const blockTotal = grouped.reduce((sum, index) => sum + jobs[index]!.weight, 0);
      const sliceTarget = Math.max(1, blockTotal / (shard.count * GROUP_SLICES_PER_SHARD));
      for (const [groupName, indices] of groups) {
        if (groupName === "") {
          for (const index of indices) {
            slices.push({ pack, block, indices: [index], weight: jobs[index]!.weight });
          }
          continue;
        }
        let current: number[] = [];
        let weight = 0;
        for (const index of indices) {
          const itemWeight = jobs[index]!.weight;
          if (current.length > 0 && weight + itemWeight > sliceTarget) {
            slices.push({ pack, block, indices: current, weight });
            current = [];
            weight = 0;
          }
          current.push(index);
          weight += itemWeight;
        }
        if (current.length > 0) slices.push({ pack, block, indices: current, weight });
      }
    }
  }

  slices.sort((a, b) => b.weight - a.weight || a.pack - b.pack || a.block - b.block || a.indices[0]! - b.indices[0]!);

  const loads = Array.from({ length: shard.count }, () => 0);
  const counts = Array.from({ length: shard.count }, () => 0);
  const owned = packs.map((_, pack) => packBlocks[pack]!.map(() => new Set<number>()));
  const targetShard = shard.index - 1;
  for (const slice of slices) {
    let best = 0;
    for (let s = 1; s < shard.count; s += 1) {
      if (loads[s]! < loads[best]! || (loads[s] === loads[best] && counts[s]! < counts[best]!)) best = s;
    }
    loads[best]! += slice.weight;
    counts[best]! += slice.indices.length;
    if (best === targetShard) {
      const set = owned[slice.pack]![slice.block]!;
      for (const index of slice.indices) set.add(index);
    }
  }

  return packBlocks.map((blocks, pack) =>
    blocks.map(({ grouped }, block) => {
      const set = owned[pack]![block]!;
      return grouped.filter(index => set.has(index));
    }),
  );
}

/** The jobs of `shard` for a single pack (`shardPackJobs([jobs], shard)[0]`). */
export function shardJobs(jobs: readonly JobOutline[], shard: Shard): number[][] {
  return shardPackJobs([jobs], shard)[0]!;
}

interface ResultsFile {
  /** How many jobs the pack's plan has, so results from another plan are refused. */
  planned: number;
  jobs: number[];
  results: JobResult[];
}

export function writeResults(directory: string, pack: string, shard: Shard, planned: number, jobs: number[], results: JobResult[]): void {
  mkdirSync(join(directory, pack), { recursive: true });
  writeFileSync(join(directory, pack, `${shard.index}-of-${shard.count}.bin`), serialize({ planned, jobs, results } satisfies ResultsFile));
}

/** Every job's result for `pack` from the shard files under `directory`, in job order; each job must have exactly one. */
export function readResults(directory: string, pack: string, planned: number): JobResult[] {
  const results: (JobResult | undefined)[] = Array.from({ length: planned });
  const files = readdirSync(join(directory, pack)).filter(file => file.endsWith(".bin")).sort();
  for (const file of files) {
    const read = deserialize(readFileSync(join(directory, pack, file))) as ResultsFile;
    if (read.planned !== planned) throw new Error(`${pack}/${file}: results of a plan of ${read.planned} job(s); this one has ${planned}`);
    for (const [at, index] of read.jobs.entries()) {
      if (results[index] !== undefined) throw new Error(`${pack}/${file}: job ${index} has results from another shard too`);
      results[index] = read.results[at];
    }
  }
  const missing = results.findIndex(result => result === undefined);
  if (missing !== -1) throw new Error(`${pack}: no shard under ${directory} has results for job ${missing} of ${planned}`);
  return results as JobResult[];
}

const WORKER = fileURLToPath(new URL("./worker.ts", import.meta.url));

interface Pending {
  request: WorkerRequest;
  resolve(response: WorkerResponse): void;
  reject(error: Error): void;
}

/**
 * The memory one worker is given: a worker can hold a few gigabytes of compiled rules (the node pack's builtins rule
 * alone compiles to about one), and a machine that pages runs slower than one with a worker fewer.
 */
const WORKER_MEMORY = 5 * 1024 ** 3;

/**
 * What a pool is given: its worker count, how long one request may take before the pool fails (none by default), and
 * the script each worker runs (worker.ts; a test gives one of its own).
 */
export interface WorkerPoolOptions {
  size?: number;
  requestLimitMs?: number;
  worker?: string;
}

/**
 * Worker processes, one per core and per `WORKER_MEMORY` of the machine's memory, each running one request at a time;
 * requests wait in order for a free one, which takes the first for a pack it has planned already, if any, since
 * planning a pack compiles its rules. The first failure (a worker's error, a worker that exits, or a request past
 * `requestLimitMs`) fails every request not answered yet, and stops the workers. A worker that never answers otherwise
 * holds its caller until something outside stops it, with nothing said of what it was doing.
 */
export class WorkerPool {
  readonly #idle: ChildProcess[] = [];
  readonly #children: ChildProcess[] = [];
  readonly #busy = new Map<ChildProcess, Pending>();
  readonly #limits = new Map<ChildProcess, NodeJS.Timeout>();
  readonly #planned = new Map<ChildProcess, Set<string>>();
  readonly #waiting: Pending[] = [];
  readonly #requestLimitMs: number | undefined;
  #failure: Error | undefined;
  #closed = false;
  readonly size: number;

  constructor({ size = Math.max(1, Math.min(availableParallelism(), Math.floor(totalmem() / WORKER_MEMORY))), requestLimitMs, worker = WORKER }: WorkerPoolOptions = {}) {
    this.size = size;
    this.#requestLimitMs = requestLimitMs;
    for (let index = 0; index < size; index += 1) {
      // `--expose-gc`: a worker collects after each request (worker.ts).
      const child = fork(worker, { execArgv: [...process.execArgv, "--expose-gc"], serialization: "advanced" });
      child.on("message", (response: WorkerResponse) => {
        if (this.#closed) return;
        clearTimeout(this.#limits.get(child));
        this.#limits.delete(child);
        const pending = this.#busy.get(child);
        this.#busy.delete(child);
        this.#idle.push(child);
        if (response.kind !== "error") pending?.resolve(response);
        else {
          const error = new Error(response.error);
          pending?.reject(error);
          this.#fail(error);
        }
        this.#next();
      });
      child.once("exit", (code, signal) => this.#fail(new Error(`a conformance worker exited with ${signal ?? code}`)));
      this.#children.push(child);
      this.#planned.set(child, new Set());
      this.#idle.push(child);
    }
  }

  /** The pack's jobs, and the rules that compile (`PackPlan.compiles`). */
  async jobs(directory: string, options: PlanOptions): Promise<{ jobs: JobOutline[]; compiles: string[] }> {
    const response = await this.#run({ kind: "jobs", directory, options });
    if (response.kind !== "jobs") throw unexpected(response);
    return { jobs: response.jobs, compiles: response.compiles };
  }

  async evaluate(directory: string, options: PlanOptions, compiles: string[], jobs: number[]): Promise<JobResult[]> {
    const response = await this.#run({ kind: "evaluate", directory, options, compiles, jobs });
    if (response.kind !== "evaluate") throw unexpected(response);
    return response.results;
  }

  /** The pack's report, from the results every shard wrote under `results`. */
  async report(directory: string, options: PlanOptions, results: string): Promise<T4Report> {
    const response = await this.#run({ kind: "report", directory, options, results });
    if (response.kind !== "report") throw unexpected(response);
    return response.report;
  }

  /** The gates of the tool-pack's documents alone (`judgeDocuments`), which need no report. */
  async documents(directory: string, tool: string): Promise<DocumentGates> {
    const response = await this.#run({ kind: "documents", directory, tool });
    if (response.kind !== "documents") throw unexpected(response);
    return response.documents;
  }

  async judge(directory: string, report: T4Report, tool: string, documents: DocumentGates): Promise<ToolPackVerdict> {
    const response = await this.#run({ kind: "judge", directory, report, tool, documents });
    if (response.kind !== "judge") throw unexpected(response);
    return response.verdict;
  }

  /** The verdict on the pack's own rules (`judgeOwnRules`), which need no report. */
  async own(directory: string): Promise<ToolPackVerdict> {
    const response = await this.#run({ kind: "own", directory });
    if (response.kind !== "judge") throw unexpected(response);
    return response.verdict;
  }

  /**
   * Lets the idle workers exit, and stops a worker still on a request: one that never answers may never end either, and
   * its time limit, which would have stopped it, is cleared with the rest. A request still out or still waiting gets no
   * answer; after close() no request goes to a worker and no time limit is set, and a request asked fails.
   */
  close(): void {
    this.#closed = true;
    this.#clearLimits();
    for (const child of this.#children) {
      child.removeAllListeners("exit");
      child.removeAllListeners("message");
      if (this.#busy.has(child)) child.kill();
      else if (child.connected) child.disconnect();
    }
    this.#waiting.length = 0;
    this.#idle.length = 0;
    this.#busy.clear();
  }

  /** Stops every request's time limit: a limit left set keeps the process alive until it ends. */
  #clearLimits(): void {
    for (const limit of this.#limits.values()) clearTimeout(limit);
    this.#limits.clear();
  }

  #run(request: WorkerRequest): Promise<WorkerResponse> {
    const { promise, resolve, reject } = Promise.withResolvers<WorkerResponse>();
    if (this.#closed) reject(new Error("the conformance worker pool is closed"));
    else if (this.#failure !== undefined) reject(this.#failure);
    else {
      this.#waiting.push({ request, resolve, reject });
      this.#next();
    }
    return promise;
  }

  /**
   * A free worker takes the first plan asked for, since jobs wait on it; else the first request for a pack it has
   * planned; else the first.
   */
  #next(): void {
    while (!this.#closed && this.#failure === undefined && this.#idle.length > 0 && this.#waiting.length > 0) {
      const child = this.#idle.pop()!;
      const planned = this.#planned.get(child)!;
      const plan = this.#waiting.findIndex(({ request }) => request.kind === "jobs");
      const index = plan !== -1 ? plan : this.#waiting.findIndex(({ request }) => planned.has(request.directory));
      const [pending] = this.#waiting.splice(Math.max(0, index), 1);
      planned.add(pending!.request.directory);
      this.#busy.set(child, pending!);
      if (this.#requestLimitMs !== undefined) {
        const limit = this.#requestLimitMs;
        this.#limits.set(child, setTimeout(() => this.#fail(new Error(`a conformance worker (pid ${child.pid}) did not answer ${describeRequest(pending!.request)} in ${limit / 60_000} minute(s)`)), limit));
      }
      child.send(pending!.request);
    }
  }

  #fail(error: Error): void {
    if (this.#failure !== undefined) return;
    this.#failure = error;
    this.#clearLimits();
    for (const { reject } of [...this.#busy.values(), ...this.#waiting.splice(0)]) reject(error);
    this.#busy.clear();
    for (const child of this.#children) {
      child.removeAllListeners("exit");
      child.kill();
    }
  }
}

/** A request as an error names it: its kind and pack, and an evaluation's jobs. */
function describeRequest(request: WorkerRequest): string {
  const pack = basename(request.directory);
  return request.kind === "evaluate" ? `evaluate ${pack} jobs ${request.jobs.join(", ")}` : `${request.kind} ${pack}`;
}

function unexpected(response: WorkerResponse): Error {
  return new Error(`a conformance worker answered ${response.kind}, not what it was asked`);
}

/** One evaluation chunk scheduled onto a worker within a shard. */
export interface EvalChunk {
  pack: number;
  jobs: number[];
  weight: number;
}

/**
 * Cuts each pack's assigned blocks into contiguous chunks of ~`blockWeight / (4 * poolSize)` (preserving language
 * group adjacency within each chunk) and orders chunks heaviest-first across all packs so slow chunks start first.
 */
export function orderEvaluationChunks(
  packs: readonly (readonly JobOutline[])[],
  assignments: readonly (readonly (readonly number[])[])[],
  poolSize: number,
): EvalChunk[] {
  const chunks: EvalChunk[] = [];
  for (const [pack, blocks] of assignments.entries()) {
    const jobs = packs[pack]!;
    for (const block of blocks) {
      if (block.length === 0) continue;
      const target = block.reduce((sum, index) => sum + jobs[index]!.weight, 0) / (4 * poolSize);
      let current: number[] = [];
      let weight = 0;
      for (const index of block) {
        if (current.length > 0 && weight >= target) {
          chunks.push({ pack, jobs: current, weight });
          current = [];
          weight = 0;
        }
        current.push(index);
        weight += jobs[index]!.weight;
      }
      if (current.length > 0) chunks.push({ pack, jobs: current, weight });
    }
  }
  return chunks.sort((a, b) => b.weight - a.weight || a.pack - b.pack || a.jobs[0]! - b.jobs[0]!);
}

/**
 * Runs `shard` of every pack's jobs on `pool` and writes their results under `directory`; resolves to how many jobs it
 * ran. All packs are planned first (the pool already prioritizes `jobs` requests ahead of `evaluate`), assigned globally
 * across shards via `shardPackJobs`, and dispatched heaviest-chunk-first across the pool's workers.
 */
export async function evaluateShard(pool: WorkerPool, directories: readonly string[], options: PlanOptions, shard: Shard, directory: string): Promise<number> {
  const plans = await Promise.all(
    directories.map(async packDirectory => ({
      packDirectory,
      ...(await pool.jobs(packDirectory, options)),
    })),
  );
  const assignments = shardPackJobs(plans.map(plan => plan.jobs), shard);
  const ordered = orderEvaluationChunks(plans.map(plan => plan.jobs), assignments, pool.size);

  const byPack = plans.map(() => [] as { jobs: number[]; results: Promise<JobResult[]> }[]);
  for (const chunk of ordered) {
    const plan = plans[chunk.pack]!;
    const results = pool.evaluate(plan.packDirectory, options, plan.compiles, chunk.jobs);
    results.catch(() => undefined);
    byPack[chunk.pack]!.push({ jobs: chunk.jobs, results });
  }

  const counts = await Promise.all(
    plans.map(async (plan, packIndex) => {
      const entries = byPack[packIndex]!;
      const evaluated = await Promise.all(entries.map(entry => entry.results));
      const jobIndices = entries.flatMap(entry => entry.jobs);
      writeResults(directory, loadPack(plan.packDirectory).pack.pack, shard, plan.jobs.length, jobIndices, evaluated.flat());
      return jobIndices.length;
    }),
  );
  return counts.reduce((sum, count) => sum + count, 0);
}

/**
 * Each pack's report from the results under `results`, and the verdicts of its gated tool-packs, in path order, then
 * the verdict on its own rules when it has any. The tool-packs' document gates and the own rules' verdict are asked
 * for with the reports, so they are made while the reports are.
 */
export function reportPacks(
  pool: WorkerPool,
  directories: readonly string[],
  options: PlanOptions,
  results: string,
): { report: Promise<T4Report>; verdicts: Promise<ToolPackVerdict[]> }[] {
  const gated = gatedToolPacks(RERAIL_ROOT);
  return directories.map(packDirectory => {
    const { pack } = loadPack(packDirectory);
    const report = pool.report(packDirectory, options, results);
    const verdicts = Promise.all([
      ...gated
        .filter(entry => entry.pack === pack.pack)
        .map(async ({ tool }) => {
          const documents = pool.documents(packDirectory, tool);
          documents.catch(() => undefined);
          return pool.judge(packDirectory, await report, tool, await documents);
        }),
      ...(pack.own.length === 0 ? [] : [pool.own(packDirectory)]),
    ]);
    // Each is awaited in its turn; one failing meanwhile is not left unhandled.
    report.catch(() => undefined);
    verdicts.catch(() => undefined);
    return { report, verdicts };
  });
}
