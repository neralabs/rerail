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
  // DIAGNOSTIC (issue 1696, throwaway branch): every thread's stack of this process, twice, 5 s apart, before giving up.
  if (process.platform === "win32" && process.env.RERAIL_DIAG_DIR) {
    const { spawnSync } = await import("node:child_process");
    const { mkdirSync, writeFileSync, existsSync } = await import("node:fs");
    const { join } = await import("node:path");
    const dir = process.env.RERAIL_DIAG_DIR;
    mkdirSync(dir, { recursive: true });
    const cdb = ["C:\\Program Files (x86)\\Windows Kits\\10\\Debuggers\\x64\\cdb.exe", "C:\\Program Files\\Windows Kits\\10\\Debuggers\\x64\\cdb.exe"].find(existsSync);
    // cdb writes to a file (-logo) and reads nothing: with a pipe, cdb suspends this process, which then never drains
    // the pipe, and both wait. Symbols: the engine's PDB only, no symbol server.
    // `.sympath` would take the rest of the line, `q` with it: the symbol path is `-y`. A `q` on stdin ends cdb if the
    // commands do not, since this process is suspended while cdb runs and its own timeout cannot fire.
    const commands = `ld rerail_engine_win32_x64_msvc; !runaway 7; ~*k 80; lm m rerail*; q`;
    for (const pass of [1, 2]) {
      const at = `${process.pid}-${Date.now()}-${pass}`;
      const log = join(dir, `${at}.cdb.txt`);
      const result = cdb === undefined ? undefined : spawnSync(cdb, ["-pv", "-p", String(process.pid), "-y", process.env.RERAIL_DIAG_SYMBOLS ?? "", "-logo", log, "-c", commands], { stdio: ["pipe", "ignore", "ignore"], input: "q\nq\n", timeout: 120_000 });
      writeFileSync(join(dir, `${at}.txt`), `${what}\n${cdb ?? "no cdb"}\nstatus ${String(result?.status)} ${String(result?.error ?? "")}\n`);
      process.stderr.write(`rerail-diag: wrote ${at}.txt\n`);
      if (pass === 1) await new Promise(done => setTimeout(done, 5000));
    }
  }
  giveUp();
  const message = `the engine did not finish ${what} within ${Math.round(deadlineMs / 1000)} s, so it was stopped for this check; other repositories' checks go on`;
  log(`rerail: ${message}\n`);
  throw new EngineCallTimeout(message);
}
