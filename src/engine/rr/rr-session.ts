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
import { removeScratch } from "../file-replace.js";
import type { RrRunRequest, RrRunResult } from "../native/native.js";
import type { RrBudgets } from "./rr-budgets.js";
import { type RrKillReason, startSessionChild, type StartedSessionChild } from "./rr-child-process.js";
import type { RrMemoryReport, RrSessionAnswer, RrSessionRequest } from "./rr-messages.js";
import type { RrRunOutcome } from "./rr-runner.js";

/** A run of the session: the request less its checkout, which the run names, and its outputs, which are the session's own. */
export type RrSessionRun = Omit<RrRunRequest, "root" | "out">;

/**
 * Where a checkout's runs write their outputs: the checkout's own directory (`out/<n>`), and in it the directory of
 * the rule set (`rules`) its last run carried (`out/<n>/<m>`).
 */
interface Outputs {
  readonly checkout: string;
  readonly rules: string;
  readonly directory: string;
}

/** The most of the child's stderr kept for why it ended. */
const STDERR_TAIL = 4096;

/** A run sent to the child and not answered yet, and the deadline it was given. */
interface Asked {
  readonly startedAt: number;
  readonly deadlineMs: number;
  readonly resolve: (outcome: RrRunOutcome) => void;
  readonly deadline: NodeJS.Timeout;
}

/** Whether a message from the child is a memory report. */
function isMemoryReport(message: unknown): message is RrMemoryReport {
  return typeof message === "object" && message !== null && "rssBytes" in message;
}

export class RrSession {
  readonly #budgets: RrBudgets;
  readonly #started: StartedSessionChild;
  readonly #asked = new Map<number, Asked>();
  #next = 1;
  #peakRssBytes = 0;
  #stderr = "";
  #killed: RrKillReason | undefined;
  #lost: string | undefined;
  /** The last run asked for, settled once it has ended: the next is sent after it. */
  #tail: Promise<unknown> = Promise.resolve();
  /**
   * Each checkout's outputs, by its root. The engine reads every outputs directory below the one a run is given, and a
   * run of other rules may fill fewer places than an earlier one did, whose outputs would then place its findings and
   * fixes by files as they were: a run of another rule set over a checkout writes in a directory of its own, and the
   * child removes the checkout's earlier ones, never another checkout's. A run of the same rules writes in the same
   * directory, over the outputs the checkout's last run left, as the engine does best. No two checkouts share one: each
   * one's outputs place its own files.
   */
  readonly #outputs = new Map<string, Outputs>();
  #outputsMade = 0;
  /** Settled once the child has ended, or failed to start. */
  readonly #exited: Promise<void>;
  /** Told each memory report of the child within its cap: what the resident sessions' shared budget reads. */
  readonly #reported: ((rssBytes: number) => void) | undefined;

  /**
   * A session, its child started now with `budgets`' threads, memory and store; each of its memory reports within
   * `budgets` goes to `reported`.
   */
  constructor(budgets: RrBudgets, reported?: (rssBytes: number) => void) {
    this.#budgets = budgets;
    this.#reported = reported;
    this.#started = startSessionChild(budgets);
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
   * The checkout at `root` runs here no more: its outputs are removed once the runs asked for before now have ended,
   * and a later run over it writes in a new directory.
   */
  forget(root: string): void {
    const outputs = this.#outputs.get(root);
    if (outputs === undefined) return;
    this.#outputs.delete(root);
    void this.#tail.then(() => removeScratch(outputs.checkout));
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
  #send(root: string, run: RrSessionRun, deadlineMs: number): Promise<RrRunOutcome> {
    if (this.#lost !== undefined) return Promise.resolve(this.#unsent(deadlineMs));
    const id = this.#next++;
    const request: RrSessionRequest = { id, run: { ...run, root, out: this.#outputsFor(root, run) } };
    const { promise, resolve } = Promise.withResolvers<RrRunOutcome>();
    const deadline = setTimeout(() => this.#kill("deadline"), deadlineMs);
    this.#asked.set(id, { startedAt: performance.now(), deadlineMs, resolve, deadline });
    this.#started.child.send(request, error => {
      if (error !== null && error !== undefined) this.#end(`the .rerail session process took no request: ${error.message}`);
    });
    return promise;
  }

  /**
   * The outputs directory of a run of `run`'s rules over the checkout at `root`: its last run's where they are the
   * same whole-checkout rule set, else a new one in the checkout's directory. Runs carrying `inputFiles` always get a
   * fresh directory (the child removes the previous one), so a check over fewer files never reads stale output files
   * an earlier single-file check left behind.
   */
  #outputsFor(root: string, run: RrSessionRun): string {
    const rules = JSON.stringify([run.policies, run.options ?? {}]);
    const outputs = this.#outputs.get(root);
    if (run.inputFiles === undefined && outputs?.rules === rules) return outputs.directory;
    const checkout = outputs?.checkout ?? join(this.#started.directory, "out", String(++this.#outputsMade));
    const directory = join(checkout, String(++this.#outputsMade));
    this.#outputs.set(root, { checkout, rules, directory });
    return directory;
  }

  /** A message from the child: a memory report, or the answer to a run. */
  #heard(message: unknown): void {
    if (isMemoryReport(message)) return this.#measured(message.rssBytes);
    const answer = message as RrSessionAnswer;
    const asked = this.#asked.get(answer.id);
    if (asked === undefined) return;
    this.#asked.delete(answer.id);
    clearTimeout(asked.deadline);
    asked.resolve(this.#outcome(answer, asked));
  }

  #measured(rssBytes: number): void {
    this.#peakRssBytes = Math.max(this.#peakRssBytes, rssBytes);
    if (rssBytes > this.#budgets.memoryBytes) return this.#kill("memory");
    this.#reported?.(rssBytes);
  }

  /** The outcome of a run the child answered. */
  #outcome(answer: RrSessionAnswer, asked: Asked): RrRunOutcome {
    if (!answer.ok) return { status: "failed", message: answer.message };
    const { findings, failures, sourceGaps, files, paths } = answer.value as RrRunResult;
    const wallMs = Math.round(performance.now() - asked.startedAt);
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
      asked.resolve(this.#lostOutcome(asked));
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
