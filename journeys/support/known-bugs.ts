/**
 * Checks of bugs that are still open. A known bug's check asserts what the product documents, so that assertion fails
 * while the bug holds. `knownBug` registers it as a test that passes for exactly that failure, and fails once the bug is
 * fixed, so the fix is noticed and the check becomes a plain test.
 *
 * The body marks the bug's own assertion with `expectFixed`, after the steps that prove the bug's preconditions. Only
 * an assertion failure inside `expectFixed` counts as the bug: a body that fails anywhere before it (set-up, a daemon
 * that is down, an API whose shape changed) fails the test, with its own error, rather than passing as known.
 */
import { it } from "vitest";

/** Every issue a `knownBug` names; the coverage check prints the list. `knownBug` refuses an issue missing here. */
export const KNOWN_BUGS: readonly number[] = [557, 633, 732, 1440, 1483];

export interface KnownBugCheck {
  /**
   * Asserts what the bug breaks: `assertion` holds only `expect` calls on values the body already read, and runs at
   * once. Call it once, after the steps that show the bug can be seen. When the bug holds, it throws, ending the body.
   */
  expectFixed(assertion: () => void): void;
}

/** What `expectFixed` throws when the bug holds: the body ends there, and the check passes on it alone. */
class BugHolds extends Error {}

/** Whether `error` is a failed `expect` (Vitest's assertions throw an `AssertionError`). */
function isAssertionFailure(error: unknown): error is Error {
  return error instanceof Error && error.name === "AssertionError";
}

function isThenable(value: unknown): value is PromiseLike<unknown> {
  return value !== null && (typeof value === "object" || typeof value === "function") && typeof (value as { then?: unknown }).then === "function";
}

function describeError(error: unknown): string {
  return error instanceof Error ? `${error.name}: ${error.message}` : String(error);
}

/** One run of a known bug's check: where the body got to, and what that means once it ends. */
class KnownBugRun implements KnownBugCheck {
  #state: "not reached" | "holds" | "fixed" = "not reached";
  #holds: BugHolds | undefined;

  readonly label: string;

  constructor(label: string) {
    this.label = label;
  }

  expectFixed(assertion: () => void): void {
    if (this.#state !== "not reached") throw new Error(`${this.label}: expectFixed is called once, for the bug's one assertion`);
    let result: unknown;
    try {
      result = assertion();
    } catch (error) {
      this.#failed(error);
    }
    if (isThenable(result)) {
      Promise.resolve(result).catch(() => undefined);
      throw new Error(`${this.label}: the bug's assertion must be synchronous: read the values first, then assert them in expectFixed`);
    }
    this.#state = "fixed";
  }

  /** The bug's assertion threw `error`: the bug holds when it is an assertion failure; anything else is a fault of the check. */
  #failed(error: unknown): never {
    if (!isAssertionFailure(error)) {
      const name = error instanceof Error ? error.name : typeof error;
      throw new Error(`${this.label}: the bug's assertion threw ${name}, not an assertion failure: ${describeError(error)}`, { cause: error });
    }
    this.#state = "holds";
    this.#holds = new BugHolds(`${this.label} still holds: ${error.message}`, { cause: error });
    throw this.#holds;
  }

  /** Ends the run of a body that threw `error`: passes only on the bug's own assertion failure. */
  threw(error: unknown): void {
    if (this.#holds !== undefined && error === this.#holds) {
      console.warn(this.#holds.message.split("\n")[0]);
      return;
    }
    if (this.#state === "not reached") throw new Error(`${this.label}: failed before reaching the bug's assertion, so it says nothing about the bug: ${describeError(error)}`, { cause: error });
    throw error;
  }

  /** Ends the run of a body that returned: it never passes, since the bug's assertion failing ends the body. */
  returned(): never {
    if (this.#state === "fixed") throw new Error(`${this.label} no longer holds: its assertion passed. Make the check a plain test, and take the issue out of KNOWN_BUGS.`);
    if (this.#state === "holds") throw new Error(`${this.label}: the body caught the bug's assertion failure and went on; let expectFixed end it`);
    throw new Error(`${this.label}: the body never reached the bug's assertion (expectFixed)`);
  }
}

/**
 * The test function of a known bug's check, `label` naming it in each failure: it passes when `body` reaches
 * `expectFixed` and that assertion fails, and fails in every other case.
 */
export function knownBugTest(label: string, body: (bug: KnownBugCheck) => Promise<void>): () => Promise<void> {
  return async () => {
    const run = new KnownBugRun(label);
    try {
      await body(run);
    } catch (error) {
      run.threw(error);
      return;
    }
    run.returned();
  };
}

/**
 * Registers the check of open issue `issue` as `known bug #<issue>: <name>`, passing while the bug holds
 * ({@link knownBugTest}). `issue` must be in {@link KNOWN_BUGS}.
 *
 * A bug that only some candidates have gives `absent`: the reason this run's candidate does not have it (it predates
 * the change that brought the bug), or undefined when it does. The check is skipped with that reason, since on such a
 * candidate the bug's assertion passes and says nothing about the fix.
 */
export function knownBug(issue: number, name: string, body: (bug: KnownBugCheck) => Promise<void>, timeout?: number, absent?: () => Promise<string | undefined>): void {
  if (!KNOWN_BUGS.includes(issue)) throw new Error(`known bug #${issue}: ${issue} is not in KNOWN_BUGS`);
  const check = knownBugTest(`known bug #${issue}`, body);
  it(`known bug #${issue}: ${name}`, async (context) => {
    const reason = await absent?.();
    if (reason !== undefined) context.skip(reason);
    await check();
  }, timeout);
}

/**
 * Registers the check of a bug no issue records yet as `known bug, not filed yet: <name>`, guarded as a
 * {@link knownBug} is. Once the issue is filed, the check becomes a `knownBug` with its number.
 */
export function unfiledBug(name: string, body: (bug: KnownBugCheck) => Promise<void>, timeout?: number): void {
  it(`known bug, not filed yet: ${name}`, knownBugTest("the known bug", body), timeout);
}
