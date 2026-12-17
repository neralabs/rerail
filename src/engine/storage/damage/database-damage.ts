import { existsSync, readFileSync, rmSync, statSync } from "node:fs";
import type Database from "better-sqlite3";
import { replaceFileSync } from "../../file-replace.js";

export const DATABASE_RECOVERY_ADVICE = "Pause coding agents, then run rerail daemon stop. Before trying recovery, keep the original database and any -wal and -shm files together. Work on a copy or restore a known-good backup. Restart the daemon to clear the warning if SQLite's quick check passes.";

/** The fallback observes the error and the command hook explains it. Each bundle has its own copy of this module. */
const FILES = Symbol.for("rerail.sqlite.damagedFiles");
const shared: typeof globalThis & { [FILES]?: WeakMap<Error, string> } = globalThis;
const files = shared[FILES] ??= new WeakMap<Error, string>();
const logged = new Map<string, string>();

export function databaseDamageLine(path: string): string {
  return `SQLite reported damage in ${path}`;
}

/** SQLite's error, whether returned directly or wrapped by the query layer. */
export function sqliteCorruption(error: unknown): Error | undefined {
  if (!(error instanceof Error)) return undefined;
  if (hasCorruptionCode(error)) return error;
  const { cause } = error;
  return cause instanceof Error && hasCorruptionCode(cause) ? cause : undefined;
}

function hasCorruptionCode(error: Error): boolean {
  if (!("code" in error)) return false;
  const { code } = error;
  return typeof code === "string" && (code === "SQLITE_CORRUPT" || code.startsWith("SQLITE_CORRUPT_"));
}

/** A replacement at the same path has its own history. Writes and WAL checkpoints keep this identity. */
function fileId(path: string): string | undefined {
  try {
    const { dev, ino, birthtimeNs } = statSync(path, { bigint: true });
    return `${dev}:${ino}:${birthtimeNs}`;
  } catch {
    return undefined;
  }
}

/** The record belongs beside the file: a hook may be the first reader, and the database itself may refuse writes. */
export function databaseDamageObserved(path: string): boolean {
  const record = `${path}.damage-reported`;
  if (!logged.has(path) && !existsSync(record)) return false;
  const id = fileId(path);
  return id !== undefined && (logged.get(path) === id || recorded(record, id));
}

/** An in-place restore keeps the file's identity. Only scan a reported file, once at daemon startup. */
export function recheckReportedDamage(client: Database.Database): void {
  const path = client.name;
  if (!databaseDamageObserved(path)) return;
  try {
    if (client.pragma("quick_check", { simple: true }) !== "ok") return;
    rmSync(`${path}.damage-reported`, { force: true });
    logged.delete(path);
  } catch {
    // Keep the warning if SQLite cannot finish the check or the directory refuses the removal.
  }
}

function recorded(record: string, id: string): boolean {
  try {
    return readFileSync(record, "utf8") === id;
  } catch {
    return false;
  }
}

/** A refusal on the engine socket or in a local hook names the file that actually failed. */
export function databaseFailure(error: unknown): string | undefined {
  const cause = sqliteCorruption(error);
  if (cause === undefined) return undefined;
  const path = files.get(cause);
  return path === undefined ? undefined : `${databaseDamageLine(path)}: ${cause.message}`;
}

export function reportDatabaseError(path: string, error: unknown): void {
  const cause = sqliteCorruption(error);
  if (cause === undefined || files.has(cause)) return;
  files.set(cause, path);
  const id = fileId(path);
  if (id !== undefined && logged.get(path) === id) return;
  process.stderr.write(`rerail: ${databaseDamageLine(path)}: ${cause.message}\n`);
  if (id !== undefined) rememberDamage(path, id);
}

function rememberDamage(path: string, id: string): void {
  logged.set(path, id);
  try {
    replaceFileSync(`${path}.damage-reported`, id, { mode: 0o600 });
  } catch {
    // A read-only directory cannot keep the report for another process. This one still knows.
  }
}
