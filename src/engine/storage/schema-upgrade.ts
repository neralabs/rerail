import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { processState, type ProcessSignal } from "../process/process-state.js";

/**
 * The record of a schema upgrade under way: `<database>.upgrading`, beside the file. A writer running schema steps
 * writes it once it holds the write lock and removes it when the transaction ends. On a large history the upgrade holds
 * the lock for minutes, and a daemon runs it in its start, before it answers anything (#1391). The record lets hooks
 * and commands tell that wait from a daemon that is gone. Its pid tells a record left by a killed process.
 */
export interface SchemaUpgrade {
  /** The process running the steps. */
  readonly pid: number;
  /** When it took the write lock, in epoch ms. */
  readonly since: number;
  /** What it changes, e.g. `this Rerail's schema steps (audit-attribution)`. */
  readonly what: string;
}

/** The record of an upgrade of the database at `path`. */
export function schemaUpgradeFile(path: string): string {
  return `${path}.upgrading`;
}

/**
 * Records that this process upgrades the database at `path` with `what`, and returns what removes the record. Both
 * are best-effort: a failure to write or remove the record never fails the upgrade.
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
      // Readers skip a record whose process is gone.
    }
  };
}

/**
 * The upgrade of the database at `path` another process runs now, or undefined when there is no valid record, it is
 * this process's own, or its process is gone. A reused pid reads as running, so callers trust the record only while
 * the write lock is held, and act on it only for the home's daemon in its start.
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

/** A pid above 0: signal 0 treats 0 and below as process groups. */
function validPid(pid: unknown): pid is number {
  return Number.isInteger(pid) && (pid as number) > 0;
}
