/**
 * A call still running: when it started, on the filesystem's clock, whether it is a shell command's, whether it was
 * never begun on the evaluator (`unwatched`), and the files its effect names as written (`CallEffect` `edit`,
 * session-relative).
 */
interface RunningCall {
  readonly start: number;
  readonly command: boolean;
  readonly unwatched: boolean;
  readonly paths: readonly string[];
}

/** A finished tool call's run on the filesystem's clock, from just before it started to just after it ended. */
interface ToolCallWindow extends RunningCall {
  readonly end: number;
  /** `ToolCallWindows.ends` once the call ended. */
  readonly ended: number;
}

/** A call begun: whether it is a shell command's, whether it was answered while the evaluator opened, and the files it names. */
export interface CallBegun {
  readonly command?: boolean;
  readonly unwatched?: boolean;
  readonly paths?: readonly string[];
}

/** The most finished calls a reader keeps; past this the oldest go. */
export const MAX_FINISHED_CALLS = 1_000;

/**
 * When the tool calls of the sessions reading one folder ran, on the filesystem's clock (`CheckoutReader`). Who made a
 * change is the repository's claims' to say (`RepositoryClaims`); a reader asks these only whether a shell command may
 * be part way through a write as it reads (`commandSince`), and whether a call answered while its evaluator opened
 * named a file (`namedAt`). Each session names its calls with a prefix of its own, so one session's turn ends only its
 * own (`finishAll`).
 */
export class ToolCallWindows {
  /** Each call still running, by its id. */
  readonly #running = new Map<string, RunningCall>();
  /** The calls that ended, oldest first. */
  #finished: ToolCallWindow[] = [];
  #ends = 0;

  /**
   * How many calls have ended so far. A walk notes it as it starts (`commandSince`): unlike the filesystem's clock, it
   * orders a call's end and a walk's start that fall within one tick, or that the walk reads the clock after.
   */
  get ends(): number {
    return this.#ends;
  }

  /**
   * A call starts; one begun again (restored after a restart, or begun after it was answered unwatched) keeps its first
   * start. `command` marks a shell command's call (`CallEffect` `command`), whose writes no effect names. `unwatched`
   * marks a call answered while the evaluator opened, never begun on it: the files its effect names (`paths`) count for
   * `namedAt`.
   */
  begin(toolCallId: string, at: number, { command = false, unwatched = false, paths = [] }: CallBegun = {}): void {
    if (!this.#running.has(toolCallId)) this.#running.set(toolCallId, { start: at, command, unwatched, paths });
  }

  /** A call whose start was not seen opened no window, and adds none. Whether one ended. */
  finish(toolCallId: string, at: number): boolean {
    const call = this.#running.get(toolCallId);
    if (call === undefined) return false;
    this.#running.delete(toolCallId);
    this.#ends += 1;
    this.#finished.push({ ...call, end: at, ended: this.#ends });
    if (this.#finished.length > MAX_FINISHED_CALLS) this.#finished.shift();
    return true;
  }

  /**
   * Ends every call still running whose id starts with `prefix` (a session's own): no call runs at its turn's end, so one
   * still open was interrupted, and left open it would keep every later walk from reading what it may write. A command
   * left running in the background (`running`) goes on. Whether one ended.
   */
  finishAll(at: number, prefix: string, running: ReadonlySet<string> = new Set()): boolean {
    let ended = false;
    for (const toolCallId of [...this.#running.keys()]) {
      if (toolCallId.startsWith(prefix) && !running.has(toolCallId)) ended = this.finish(toolCallId, at) || ended;
    }
    return ended;
  }

  /**
   * Takes every call `other` holds, running or finished, as calls of these windows: a session that joins a reader brings
   * the calls answered while its evaluator opened. Each finished one is counted as ending now, so a walk already reading
   * leaves what it may have written to the walk after it.
   */
  takeFrom(other: ToolCallWindows): void {
    for (const [toolCallId, call] of other.#running) if (!this.#running.has(toolCallId)) this.#running.set(toolCallId, call);
    for (const window of other.#finished) {
      this.#ends += 1;
      this.#finished.push({ ...window, ended: this.#ends });
    }
    if (this.#finished.length > MAX_FINISHED_CALLS) this.#finished.splice(0, this.#finished.length - MAX_FINISHED_CALLS);
  }

  /**
   * Whether an `unwatched` call whose tool named `path` (`begin`'s `paths`) ran at `stamp`: a write then is taken as
   * that call's edit, as the session's walks take a write stamped while one of its calls ran.
   */
  namedAt(path: string, stamp: number): boolean {
    const named = (call: RunningCall): boolean => call.unwatched && call.paths.includes(path);
    for (const call of this.#running.values()) if (call.start <= stamp && named(call)) return true;
    return this.#finished.some(window => window.start <= stamp && window.end >= stamp && named(window));
  }

  /**
   * When the earliest of the shell commands still running as a walk began started, given what `ends` was then: those
   * that still run, and those that ended since. Undefined for none. A source such a command had begun by its stamp may
   * have been read part way through its writing.
   */
  commandSince(ends: number): number | undefined {
    let since: number | undefined;
    for (const call of [...this.#running.values(), ...this.#finished.filter(window => window.ended > ends)]) {
      if (call.command && (since === undefined || call.start < since)) since = call.start;
    }
    return since;
  }
}
