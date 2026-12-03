import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { processState, type ProcessSignal } from "../process-liveness.js";

/**
 * The record of a schema upgrade under way: `<database>.upgrading`, beside the file it upgrades. A writer that runs this
 * build's schema steps on a file writes it once it holds the file's write lock, and removes it as the transaction ends,
 * however it ends. The steps run in one transaction, which on a large history holds the lock for minutes (#1391), and
 * the process running them answers nothing meanwhile: a daemon upgrades the file in its start, before it listens or
 * records itself in daemon.json. The record is how everything else tells that wait from a daemon that is gone or a
 * write lock held for no reason: what a hook does with its event, and what `rerail status`, `rerail update` and a
 * command that waited for the lock say. It names the process, so one killed during the upgrade, which leaves the record,
 * is told by its pid. Its name is the database's with a suffix, so it is private as the file is (`keepFilesPrivate`)
 * and goes where the database goes.
 */
export interface SchemaUpgrade {
  /** The process running the steps. */
  readonly pid: number;
  /** When it took the write lock to run them, in epoch ms. */
  readonly since: number;
  /** What it changes, in a person's words: `this Rerail's schema steps (audit-attribution)`, say. */
  readonly what: string;
}

/** The record of an upgrade of the database at `path`. */
export function schemaUpgradeFile(path: string): string {
  return `${path}.upgrading`;
}

/**
 * Records that this process upgrades the database at `path` with `what`, and returns what removes the record. Both are
 * best-effort: the record only says what the upgrade is, so one that cannot be written is left out and the upgrade runs
 * all the same, and one that cannot be removed fails no upgrade (a reader passes over a record whose process is gone,
 * and the open that waited behind it finds the lock free).
 */
export function recordSchemaUpgrade(path: string, what: string): () => void {
  const file = schemaUpgradeFile(path);
  const upgrade: SchemaUpgrade = { pid: process.pid, since: Date.now(), what };
  try {
    writeFileSync(file, `${JSON.stringify(upgrade)}\n`, { mode: 0o600 });
  } catch {
    return () => undefined;
  }
  return () => {
    try {
      rmSync(file, { force: true });
    } catch {
      // Left for the next upgrade to replace; see above.
    }
  };
}

/**
 * The upgrade of the database at `path` that another process runs now, or undefined: none is recorded, the record does
 * not read, it is this process's own, or the process it names is gone (one killed during its upgrade leaves the record,
 * and its transaction rolled back), asked with `kill` (`processState`). A pid another process took since reads as
 * running, so a caller says what the record names only once the write lock is held, and acts on it only beside the
 * home's daemon in its start.
 */
export function schemaUpgradeUnderway(path: string, kill?: ProcessSignal): SchemaUpgrade | undefined {
  const upgrade = readUpgrade(schemaUpgradeFile(path));
  if (upgrade === undefined || upgrade.pid === process.pid) return undefined;
  return processState(upgrade.pid, kill) === "gone" ? undefined : upgrade;
}

/** The upgrade the record at `file` names, or undefined when there is none or it does not read as one. */
function readUpgrade(file: string): SchemaUpgrade | undefined {
  try {
    const { pid, since, what } = JSON.parse(readFileSync(file, "utf8")) as Partial<Record<keyof SchemaUpgrade, unknown>>;
    return validPid(pid) && typeof since === "number" && Number.isFinite(since) && typeof what === "string" ? { pid, since, what } : undefined;
  } catch {
    // No record, or JSON that is no object (null included).
    return undefined;
  }
}

/** A pid a record can name: signal 0 answers for 0 and below as for a process group. */
function validPid(pid: unknown): pid is number {
  return Number.isInteger(pid) && (pid as number) > 0;
}
