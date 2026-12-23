/**
 * A repository's resident `.rerail` session (decisions 0727, 0790): one child process (`rr-child.ts --session`) that
 * keeps an engine session from run to run, so a run after an edit parses and evaluates only the files that changed and
 * reruns only the cross-file strata their changes reach. Each run names the checkout it reads: the engine keys what it
 * keeps of a file by its path in its checkout and its content, so a run over another worktree of the repository reuses
 * what the runs over the others kept for the files they share. Its runs go one at a time, in the order asked.
 *
 * The child is bounded as a run's child is (`rr-budgets.ts`): its threads, its resident memory, and each run's
 * deadline. Past one, or when it ends on its own, it is killed and the session is lost: every run waiting on it ends
 * `killed` or `failed`, and it runs nothing more (`lost` says why). Its owner falls back to runs with nothing kept.
 */
import { join } from "node:path";
import { removeWithRetry } from "../file-replace.js";
import type { RrRunRequest, RrRunResult } from "../native/native.js";
import type { RrBudgets } from "./rr-budgets.js";
import { type RrKillReason, startSessionChild, type StartedSessionChild } from "./rr-child-process.js";
import type { RrMemoryReport, RrSessionAnswer, RrSessionRequest } from "./rr-messages.js";
import type { RrRunOutcome } from "./rr-runner.js";
import { programSamples } from "./rr-rule-scope.js";
import type { LocalProgram } from "./programs/rr-pack-program.js";

/** Only a failed restore needs the rule scopes. They never go to the native runner. */
export type RrSessionRun = Omit<RrRunRequest, "root" | "out"> & {
  programKey?: string | { readonly resident: string } | null | undefined;
  programRules?: LocalProgram["rules"];
};

/** A whole-checkout run can keep its outputs while the rules and options stay the same. */
interface CheckoutOutput {
  readonly rules: string;
  readonly directory: string;
}

/** The most of the child's stderr kept for why it ended. */
const STDERR_TAIL = 4096;

/**
 * A run the session took, and the one deadline it was given from then: opening its program, preparing a private copy
 * and running its files share it, as one run compiled the program and checked the files within it before stored
 * programs.
 */
interface Asked {
  readonly startedAt: number;
  readonly deadlineMs: number;
}

/** What is left of `asked`'s deadline now. */
function leftOf(asked: Asked): number {
  return asked.startedAt + asked.deadlineMs - performance.now();
}

/** Losing the child ends either kind of request without an answer. */
interface Pending {
  readonly resolve: (answer: RrSessionAnswer | undefined) => void;
  readonly deadline: NodeJS.Timeout;
}

/** Whether a message from the child is a memory report. */
function isMemoryReport(message: unknown): message is RrMemoryReport {
  return typeof message === "object" && message !== null && "rssBytes" in message;
}

interface RrSessionIo {
  start?: typeof startSessionChild;
  removeOutput?: (path: string) => Promise<void>;
}

export class RrSession {
  readonly #budgets: RrBudgets;
  readonly #started: StartedSessionChild;
  readonly #removeOutput: (path: string) => Promise<void>;
  readonly #asked = new Map<number, Pending>();
  #next = 1;
  #peakRssBytes = 0;
  #stderr = "";
  #killed: RrKillReason | undefined;
  #lost: string | undefined;
  /** The last run asked for, settled once it has ended: the next is sent after it. */
  #tail: Promise<unknown> = Promise.resolve();
  readonly #outputs = new Map<string, CheckoutOutput>();
  #localOutput: { readonly root: string; readonly directory: string } | undefined;
  readonly #cleanOutputs: string[] = [];
  #outputsMade = 0;
  /** Settled once the child has ended, or failed to start. */
  readonly #exited: Promise<void>;
  /** Told each memory report of the child within its cap: what the resident sessions' shared budget reads. */
  readonly #reported: ((rssBytes: number) => void) | undefined;

  /**
   * A session, its child started now with `budgets`' threads, memory and store; each of its memory reports within
   * `budgets` goes to `reported`.
   */
  constructor(budgets: RrBudgets, reported?: (rssBytes: number) => void, io: RrSessionIo = {}) {
    this.#budgets = budgets;
    this.#reported = reported;
    this.#started = (io.start ?? startSessionChild)(budgets);
    this.#removeOutput = io.removeOutput ?? removeWithRetry;
    const { child } = this.#started;
    const { promise: exited, resolve: exit } = Promise.withResolvers<void>();
    this.#exited = exited;
    child.on("message", (message: unknown) => this.#heard(message));
    child.stderr?.on("data", (chunk: Buffer) => {
      this.#stderr = (this.#stderr + chunk.toString("utf8")).slice(-STDERR_TAIL);
    });
    child.once("error", error => {
      this.#end(`the .rerail session process did not start: ${error.message}`);
      exit();
    });
    child.once("close", (code, signal) => {
      this.#end(this.#endedWhy(code, signal));
      exit();
    });
  }

  /** Why the session runs nothing more: its child was killed or ended. Undefined while it lives. */
  get lost(): string | undefined {
    return this.#lost;
  }

  /**
   * `run` over the checkout at `root` as a run of the session, once the runs asked for before it have ended, within
   * `deadlineMs` of its start: past it the child is killed and the session lost. A lost session runs nothing more: a
   * run asked of it fails at once, saying it did not run, or ends `killed` (`aborted`) where the session was closed.
   */
  async run(root: string, run: RrSessionRun, deadlineMs: number): Promise<RrRunOutcome> {
    const taken = this.#tail.then(() => this.#send(root, run, deadlineMs));
    this.#tail = taken.catch(() => undefined);
    return await taken;
  }

  /**
   * Retire the outputs for `root` after earlier runs end. Later runs use only clean directories.
   */
  forget(root: string): void {
    this.#tail = this.#tail.then(async () => {
      const output = this.#outputs.get(root);
      this.#outputs.delete(root);
      await this.#retireOutput(output?.directory);
      if (this.#localOutput?.root === root) {
        await this.#retireOutput(this.#localOutput.directory);
        this.#localOutput = undefined;
      }
    });
  }

  /**
   * Ends the session: its child is killed, and every run waiting on it, or asked of it later, ends `killed`
   * (`aborted`). Resolves once the child has exited and its directory is removed (or left, where it could not be).
   */
  async close(): Promise<void> {
    this.#kill("aborted");
    await this.#exited;
    await this.#started.removed;
  }

  /** `run` over the checkout at `root` sent to the child now, and its outcome once answered; a lost session's outcome at once. */
  async #send(root: string, run: RrSessionRun, deadlineMs: number): Promise<RrRunOutcome> {
    if (this.#lost !== undefined) return this.#unsent(deadlineMs);
    const asked = { startedAt: performance.now(), deadlineMs };
    const failure = run.programKey === undefined ? undefined : await this.#openProgram(root, run.programKey, run, asked);
    return failure ?? this.#runInput(root, run, asked);
  }

  // not checkout-keyed: each program digest names a private store until this worker exits. The pool bounds the stores.
  readonly #privateSamples = new Map<string, ReturnType<typeof programSamples>["take"]>();

  /** Copy a stored program, else prepare only what the edited files select, within the run's deadline (`asked`). */
  async #openProgram(root: string, key: Exclude<RrSessionRun["programKey"], undefined>, input: RrSessionRun, asked: Asked): Promise<RrRunOutcome | undefined> {
    const files = input.inputFiles ?? [];
    if (key !== null && typeof key === "object") return this.#prepareNext(root, input, key.resident, asked);
    if (key !== null) {
      const opened = await this.#restore(key, asked);
      if (opened !== false) return opened;
    }
    const { take } = programSamples(input.programRules ?? []);
    if (key !== null) this.#privateSamples.set(key, take);
    return this.#prepare(root, input, take(files), asked);
  }

  #prepareNext(root: string, input: RrSessionRun, key: string, asked: Asked): Promise<RrRunOutcome | undefined> | undefined {
    const samples = this.#privateSamples.get(key)?.(input.inputFiles ?? []) ?? [];
    if (samples.length > 0) return this.#prepare(root, input, samples, asked);
    return undefined;
  }

  async #prepare(root: string, input: RrSessionRun, samples: string[], asked: Asked): Promise<RrRunOutcome | undefined> {
    const empty = await this.#runInput(root, { ...input, inputFiles: [] }, asked, samples);
    // A policy error on an empty input cannot answer for the other policies on the edited files.
    return empty.status === "completed" ? undefined : empty;
  }

  /** A miss asks for private preparation. A lost worker cannot take the edit. */
  async #restore(key: string, asked: Asked): Promise<false | RrRunOutcome | undefined> {
    const opened = await this.#ask({ id: this.#next++, openProgram: key }, leftOf(asked));
    if (opened === undefined) return this.#lostOutcome(asked);
    if (!opened.ok) return { status: "failed", message: opened.message };
    return opened.value === true ? undefined : false;
  }

  /** A run's time counts from its own request, so the pool's measure of a check leaves out its program's preparation. */
  async #runInput(root: string, input: RrSessionRun, asked: Asked, samples?: readonly string[]): Promise<RrRunOutcome> {
    const out = await this.#outputsFor(root, input);
    if (this.#lost !== undefined) return this.#unsent(asked.deadlineMs);
    const startedAt = performance.now();
    const { programKey, programRules: _rules, ...run } = input;
    const program = typeof programKey === "string" ? programKey : programKey?.resident;
    const answer = await this.#ask({ id: this.#next++, run: { ...run, root, out }, program, samples }, leftOf(asked));
    if (answer === undefined) return this.#lostOutcome(asked);
    return this.#outcome(answer, startedAt);
  }

  #ask(request: RrSessionRequest, deadlineMs: number): Promise<RrSessionAnswer | undefined> {
    const { promise, resolve } = Promise.withResolvers<RrSessionAnswer | undefined>();
    const deadline = setTimeout(() => this.#kill("deadline"), deadlineMs);
    this.#asked.set(request.id, { resolve, deadline });
    this.#started.child.send(request, error => {
      if (error !== null && error !== undefined) this.#end(`the .rerail session process took no request: ${error.message}`);
    });
    return promise;
  }

  async #outputsFor(root: string, run: RrSessionRun): Promise<string> {
    if (run.inputFiles !== undefined) {
      const directory = this.#takeCleanOutput();
      await this.#retireOutput(this.#localOutput?.directory);
      this.#localOutput = { root, directory };
      return directory;
    }
    const rules = JSON.stringify([run.policies, run.options ?? {}]);
    const output = this.#outputs.get(root);
    if (output?.rules === rules) return output.directory;
    const directory = this.#takeCleanOutput();
    await this.#retireOutput(output?.directory);
    this.#outputs.set(root, { rules, directory });
    return directory;
  }

  /** A check never waits for a slot. If none is clean yet, give it a path the worker has never used. */
  #takeCleanOutput(): string {
    return this.#cleanOutputs.pop() ?? join(this.#started.directory, "out", String(++this.#outputsMade));
  }

  /** Order the release with runs. Only reuse waits for disk cleanup, which can take several retries. */
  async #retireOutput(directory: string | undefined): Promise<void> {
    if (directory === undefined || this.#lost !== undefined) return;
    const release = this.#ask({ id: this.#next++, retireOutput: directory }, this.#budgets.deadlineMs);
    void Promise.all([release, this.#removeOutput(directory)]).then(([answer]) => {
      if (answer?.ok) this.#cleanOutputs.push(directory);
    }, () => {
      // The old findings may still be there. Leave this path for session cleanup, not another check.
    });
    const answer = await release;
    if (answer?.ok === false) {
      // Only ending the child can free the records the engine kept.
      this.#end(`the .rerail session could not release an output: ${answer.message}`);
      this.#started.child.kill("SIGKILL");
    }
  }

  /** A message from the child: a memory report, or the answer to a run. */
  #heard(message: unknown): void {
    if (isMemoryReport(message)) return this.#measured(message.rssBytes);
    const answer = message as RrSessionAnswer;
    const asked = this.#asked.get(answer.id);
    if (asked === undefined) return;
    this.#asked.delete(answer.id);
    clearTimeout(asked.deadline);
    asked.resolve(answer);
  }

  #measured(rssBytes: number): void {
    this.#peakRssBytes = Math.max(this.#peakRssBytes, rssBytes);
    if (rssBytes > this.#budgets.memoryBytes) return this.#kill("memory");
    this.#reported?.(rssBytes);
  }

  /** The outcome of a run the child answered. */
  #outcome(answer: RrSessionAnswer, startedAt: number): RrRunOutcome {
    if (!answer.ok) return { status: "failed", message: answer.message };
    const { findings, failures, sourceGaps, files, paths } = answer.value as RrRunResult;
    const wallMs = Math.round(performance.now() - startedAt);
    return {
      status: "completed", findings, failures, ...(sourceGaps === undefined ? {} : { sourceGaps }), files, wallMs,
      peakRssBytes: this.#peakRssBytes, ...(paths === undefined ? {} : { paths }),
    };
  }

  /** The child killed for `reason`: the session is lost, and the runs waiting on it end `killed`. */
  #kill(reason: RrKillReason): void {
    if (this.#lost !== undefined) return;
    this.#killed = reason;
    this.#started.child.kill("SIGKILL");
    this.#end(`the .rerail session process was stopped (${reason})`);
  }

  /** Why the child ended, in words, where nothing killed it. */
  #endedWhy(code: number | null, signal: NodeJS.Signals | null): string {
    const stderr = this.#stderr.trim();
    return `the .rerail session process exited (${signal ?? `code ${code}`})${stderr === "" ? "" : `: ${stderr}`}`;
  }

  /** The session lost for `why`: each run waiting on it ends, `killed` where it was killed, else `failed`. */
  #end(why: string): void {
    this.#lost ??= why;
    for (const asked of this.#asked.values()) {
      clearTimeout(asked.deadline);
      asked.resolve(undefined);
    }
    this.#asked.clear();
  }

  /**
   * The outcome of `asked`, a run the lost session gives none: `killed` where it was killed, with the budgets it was
   * given (its own deadline), else `failed`.
   */
  #lostOutcome(asked: Asked): RrRunOutcome {
    const wallMs = Math.round(performance.now() - asked.startedAt);
    if (this.#killed === undefined) return { status: "failed", message: this.#lost! };
    return { status: "killed", reason: this.#killed, wallMs, peakRssBytes: this.#peakRssBytes, budgets: { ...this.#budgets, deadlineMs: asked.deadlineMs } };
  }

  /**
   * The outcome of a run of `deadlineMs` asked of the session once lost: none of its rules ran. A session closed on
   * purpose ends it `killed` (`aborted`), as it ends the runs it was given; any other says it did not run and why,
   * rather than passing on a budget an earlier run passed.
   */
  #unsent(deadlineMs: number): RrRunOutcome {
    if (this.#killed === "aborted") return { status: "killed", reason: "aborted", wallMs: 0, peakRssBytes: this.#peakRssBytes, budgets: { ...this.#budgets, deadlineMs } };
    return { status: "failed", message: `the run did not start: ${this.#lost!}` };
  }
}
