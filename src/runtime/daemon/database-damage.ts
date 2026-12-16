import { DATABASE_CORRUPT } from "../event-protocol.js";

export const DATABASE_RECOVERY_ADVICE = "Pause coding agents, then run rerail daemon stop. Before trying recovery, keep the original database and any -wal and -shm files together. Work on a copy or restore a known-good backup.";

export function databaseDamageLine(path: string): string {
  return `SQLite reported damage in ${path}`;
}

/** One report per file for this engine service, never a reason to refuse a later read. */
export class DatabaseDamage {
  readonly #reported = new Set<string>();

  observed(path: string): boolean {
    return this.#reported.has(path);
  }

  report(path: string, error: unknown): Error | undefined {
    const corruption = sqliteCorruption(error);
    if (corruption === undefined) return undefined;
    const refusal = new EventDatabaseCorruption(path, corruption);
    if (!this.#reported.has(path)) {
      this.#reported.add(path);
      process.stderr.write(`rerail: ${refusal.message}\n`);
    }
    return refusal;
  }
}

class EventDatabaseCorruption extends Error {
  readonly code = DATABASE_CORRUPT;

  constructor(path: string, cause: Error) {
    super(`${databaseDamageLine(path)}: ${cause.message}`, { cause });
  }
}

/** The SQLite error itself, whether the query layer returned it directly or wrapped it. */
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
