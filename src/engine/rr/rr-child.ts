/**
 * The `.rerail` runner's child process (`rr-runner.ts`): `node rr-child.js <request file> <result file>`. It loads the
 * addon, answers the request with `describeRr` or `runRr`, writes the answer to the result file and exits. While it
 * runs it reports its resident memory to its parent, which kills it past its budget, and it ends itself when its
 * parent is gone. It runs in the checkout it reads.
 *
 * `node rr-child.js --session <directory>` is a repository's resident session child (`rr-session.ts`, decisions 0727,
 * 0790): it runs in `directory`, never in a checkout, opens an engine session with its store there and answers each run
 * its parent sends over the IPC channel as a run of that session (each run names the checkout it reads, one of the
 * repository's), until its parent is gone.
 */
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { Worker } from "node:worker_threads";
import { loadNativeBinding, type NativeRrSession, type RrRunRequest, type RrRunResult } from "../native/native.js";
import { SENSITIVE_FILE_NAMES, SENSITIVE_FOLDER_NAMES } from "../path-boundary.js";
import { defaultRerailHome } from "../storage/rerail-home.js";
import { isSampleName, type RrChildRequest, type RrChildResult, type RrMemoryReport, type RrSessionAnswer, type RrSessionRequest } from "./rr-messages.js";

/** How often the child reports its resident memory: often enough that a run growing by gigabytes a second is caught. */
const MEMORY_REPORT_MS = 200;

/**
 * `run` as the engine is given it: with the names of files that hold secrets, which no policy of the run reads. A
 * rule's message and fix can quote any file its run reads, whatever file its finding is at, so judging a finding by
 * its own path cannot keep a secret out of it; a file no run reads can.
 */
function engineRequest(run: RrRunRequest): string {
  return JSON.stringify({ ...run, secretNames: { files: SENSITIVE_FILE_NAMES, folders: SENSITIVE_FOLDER_NAMES } });
}

function openSession(directory: string): NativeRrSession {
  const Session = loadNativeBinding().RrSession;
  if (Session === undefined) throw new Error("this build of the engine keeps no .rerail session (it has no RrSession)");
  const session = new Session(directory);
  if (typeof session.retireOutput !== "function") throw new Error("this build of the engine cannot release .rerail outputs (it has no retireOutput)");
  return session;
}

/** No checkout input reaches a preparer. Each sample selects one dialect batch, with a fresh output of its own. */
async function prime(session: NativeRrSession, request: Pick<RrRunRequest, "policies" | "options" | "out">, samples: readonly string[]): Promise<RrRunResult> {
  const { policies, options = {}, out } = request;
  const root = join(out, "empty");
  mkdirSync(root);
  const run = async (inputFiles: string[], index: number): Promise<RrRunResult> => {
    const directory = join(out, String(index));
    mkdirSync(directory);
    const answer = await session.run(engineRequest({ root, out: directory, policies, options, inputFiles }));
    await session.retireOutput(directory);
    return JSON.parse(answer);
  };
  const empty = await run([], 0);
  for (const [index, name] of samples.entries()) {
    if (!isSampleName(name)) throw new Error("Invalid preparation file name");
    writeFileSync(join(root, name), "", { flag: "wx" });
    const result = await run([name], index + 1);
    if (result.failures.length > 0) return result;
  }
  return empty;
}

/** Preparation uses its own session. Only the closed store goes in the image folder. */
async function prepareOrAnswer(request: RrChildRequest): Promise<unknown> {
  if (request.kind !== "prepare") return answer(request);
  const store = join(dirname(request.out), "image", "store");
  mkdirSync(store, { recursive: true });
  const result = await prime(openSession(store), request, request.samples);
  return result.files === 0 && result.findings.length === 0 && result.failures.length === 0;
}

/** The addon's answer to `request`, parsed. */
async function answer(request: Exclude<RrChildRequest, { kind: "prepare" }>): Promise<unknown> {
  const runtime = loadNativeBinding().CodeRuleDslRuntime;
  if (request.kind === "describe") return JSON.parse(runtime.describeRr(JSON.stringify(request.paths)));
  return JSON.parse(await runtime.runRr(engineRequest(request.run)));
}

/** The process's peak resident memory so far (`maxRSS` is in kibibytes). */
function peakRssBytes(): number {
  return process.resourceUsage().maxRSS * 1024;
}

function reportMemory(): void {
  const report: RrMemoryReport = { rssBytes: process.memoryUsage.rss() };
  process.send?.(report);
}

/** The temporary directory the parent made for this child removed, and the child ended: nothing will read its answer. */
function end(directory: string): void {
  rmSync(directory, { recursive: true, force: true, maxRetries: 5 });
  process.kill(process.pid, "SIGKILL");
}

/**
 * Where the child was started with an IPC channel (`runRerailPolicies`): its memory reported now and every
 * `MEMORY_REPORT_MS`, and its end as soon as the channel closes, when the parent is gone (it was killed, and ran no
 * exit handler, which would have killed this child: `rr-child-process.ts`).
 */
function reportToParent(directory: string): void {
  if (process.send === undefined) return;
  reportMemory();
  setInterval(reportMemory, MEMORY_REPORT_MS).unref();
  process.once("disconnect", () => end(directory));
}

/** How often the watch thread looks for the parent. */
const PARENT_WATCH_MS = 1000;

/**
 * The watch thread's code: every `PARENT_WATCH_MS`, it looks for the parent, by signal 0 and, on Linux, by its state
 * (a parent killed and not reaped yet answers signal 0 as a zombie). Once it is gone, the temporary directory goes and
 * the child ends. A thread of its own, for a child with no IPC channel (`runChildSync`), whose main
 * thread the synchronous `describeRr` holds for as long as it runs.
 */
const PARENT_WATCH = `
const { workerData } = require("node:worker_threads");
const { readFileSync, rmSync } = require("node:fs");
function present() {
  try {
    process.kill(workerData.parent, 0);
  } catch {
    return false;
  }
  try {
    return !/^\\d+ \\(.*\\) Z/s.test(readFileSync("/proc/" + workerData.parent + "/stat", "utf8"));
  } catch {
    return true;
  }
}
setInterval(() => {
  if (present()) return;
  rmSync(workerData.directory, { recursive: true, force: true, maxRetries: 5 });
  process.kill(process.pid, "SIGKILL");
}, workerData.every);
`;

/** The watch thread started (`PARENT_WATCH`); `directory` is the temporary directory the parent made for this child. */
function endWithParent(directory: string): void {
  new Worker(PARENT_WATCH, { eval: true, workerData: { parent: process.ppid, directory, every: PARENT_WATCH_MS } }).unref();
}

/** Why `error` was thrown, in words. */
function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** A private preparation uses the same dialect samples as the shared program. */
async function runOrPrime(session: NativeRrSession, request: Extract<RrSessionRequest, { run: RrRunRequest }>): Promise<unknown> {
  if (request.samples !== undefined) return prime(session, request.run, request.samples);
  return JSON.parse(await session.run(engineRequest(request.run)));
}

/** The child creates the folder it writes to. Only the parent knows which other folders are free to remove. */
async function sessionAnswer(session: NativeRrSession, request: Exclude<RrSessionRequest, { openProgram: string }>): Promise<RrSessionAnswer> {
  try {
    if ("retireOutput" in request) {
      await session.retireOutput(request.retireOutput);
      return { id: request.id, ok: true, value: null };
    }
    mkdirSync(request.run.out, { recursive: true });
    return { id: request.id, ok: true, value: await runOrPrime(session, request) };
  } catch (error) {
    return { id: request.id, ok: false, message: messageOf(error) };
  }
}

/**
 * The resident session child: its session opened with its store in `directory`, and each run its parent sends answered
 * once it ends (the session runs them one after another). It never returns: the child ends when its parent is gone.
 */
async function serveSession(directory: string | undefined): Promise<never> {
  if (directory === undefined) throw new Error("usage: rr-child --session <directory>");
  reportToParent(directory);
  endWithParent(directory);
  // The pool bounds the number of private stores. All of them leave with this child.
  const programs = new Map<string, NativeRrSession>();
  let ordinary: NativeRrSession | undefined;
  let owner: NativeRrSession | undefined;
  // A request that throws is answered as failed, as `sessionAnswer` answers a failed run: the child and its stores stay.
  process.on("message", async (request: RrSessionRequest) => {
    try {
      if ("openProgram" in request) {
        // Loaded here alone: a describing child, started for each read of the rules, never opens a stored program.
        const { restoreImage } = await import("./programs/rr-program-image.js");
        const slot = join(directory, `store-${programs.size}`);
        const copy = await restoreImage(defaultRerailHome(), request.openProgram, slot);
        programs.set(request.openProgram, openSession(copy ?? slot));
        process.send?.({ id: request.id, ok: true, value: copy !== undefined });
        return;
      }
      // Opening the next store precedes retirement of the previous output. Only a run changes its owner.
      if ("run" in request) {
        owner = request.program === undefined ? ordinary ??= openSession(directory) : programs.get(request.program);
      }
      if (owner === undefined) throw new Error("No open .rerail session for this request");
      process.send?.(await sessionAnswer(owner, request));
    } catch (error) {
      process.send?.({ id: request.id, ok: false, message: messageOf(error) });
    }
  });
  return await new Promise<never>(() => {});
}

async function main(args: string[]): Promise<void> {
  // What the child and the engine in it write (the answer, a run's outputs, a session's store) holds source text and
  // findings: this user's alone, whatever umask the parent had.
  process.umask(0o077);
  if (args[0] === "--session") return await serveSession(args[1]);
  const [requestFile, resultFile] = args;
  if (requestFile === undefined || resultFile === undefined) throw new Error("usage: rr-child <request file> <result file>");
  reportToParent(dirname(requestFile));
  endWithParent(dirname(requestFile));
  const request = JSON.parse(readFileSync(requestFile, "utf8")) as RrChildRequest;
  const result: RrChildResult = await prepareOrAnswer(request).then(
    value => ({ ok: true, value, peakRssBytes: peakRssBytes() }),
    (error: unknown) => ({ ok: false, message: messageOf(error), peakRssBytes: peakRssBytes() }),
  );
  writeFileSync(resultFile, JSON.stringify(result));
}

main(process.argv.slice(2)).then(
  () => process.exit(0),
  (error: unknown) => {
    process.stderr.write(`${messageOf(error)}\n`);
    process.exit(1);
  },
);
