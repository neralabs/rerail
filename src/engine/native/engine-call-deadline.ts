/**
 * How long one engine call of a check may take before the check gives up on it. The engine checks one file at a time
 * across every workspace of the process (its CPU slot), so a call that never comes back (a parse that does not end)
 * would keep every other repository's checks waiting for as long as it runs. Past the deadline the check closes its
 * workspace, which frees the slot at once (the call's thread runs on, holding it no more), says so in the daemon's log,
 * and fails with `EngineCallTimeout`, which its audit records.
 *
 * A minute: an edit's check takes milliseconds, and a repository audit's batch (32 files or 1 MiB of source) or index
 * chunk takes seconds on a slow machine; a minute is far past either, and as long as a hook waits for a `.rerail`
 * rule file to be read (`DESCRIBE_DEADLINE_MS`).
 */
export const ENGINE_CALL_DEADLINE_MS = 60_000;

/** A check's engine call that ran past its deadline (`withinEngineDeadline`). */
export class EngineCallTimeout extends Error {
  override readonly name = "EngineCallTimeout";
}

const EXPIRED: unique symbol = Symbol("expired");

/**
 * `pending`, an engine call of a check (`what` names it), or, once `deadlineMs` passed without its answer, a rejection
 * with `EngineCallTimeout`, after `giveUp` (which closes the call's workspace) and a line in the log (`log`, the
 * daemon's stderr by default). A call answered after its deadline is ignored.
 */
export async function withinEngineDeadline<T>(
  pending: Promise<T>,
  { what, giveUp, deadlineMs = ENGINE_CALL_DEADLINE_MS, log = line => process.stderr.write(line) }: {
    what: string;
    giveUp: () => void;
    deadlineMs?: number;
    log?: (line: string) => void;
  },
): Promise<T> {
  const { promise: expired, resolve } = Promise.withResolvers<typeof EXPIRED>();
  const timer = setTimeout(() => resolve(EXPIRED), deadlineMs);
  let outcome: T | typeof EXPIRED;
  try {
    outcome = await Promise.race([pending, expired]);
  } finally {
    clearTimeout(timer);
  }
  if (outcome !== EXPIRED) return outcome;
  // Answered or failed later, nothing reads it: no unhandled rejection.
  pending.catch(() => undefined);
  giveUp();
  const message = `the engine did not finish ${what} within ${Math.round(deadlineMs / 1000)} s, so it was stopped for this check; other repositories' checks go on`;
  log(`rerail: ${message}\n`);
  throw new EngineCallTimeout(message);
}
