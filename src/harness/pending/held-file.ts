import { basename, dirname } from "node:path";

/**
 * A kind of file a host's hooks keep for a session between its events, in `<host>-pending/` beside the session's held
 * steers (`pendingPath`), written whole as JSON. Every such file is read here, through {@link readHeldFile}: the check
 * `held-files` of `scripts/check/check-owned-builtins.mjs` refuses a hook's `JSON.parse` of a file's text anywhere else.
 */
export interface HeldFile<T> {
  /** What the file holds, as the hook failure log names it in brackets after its path: `steers held for ...`. */
  readonly holds: string;
  /** What a damaged file costs, the log's last words: `the steers it held are lost`. */
  readonly lost: string;
  /** The value the file's JSON holds, or undefined when it is not what Rerail writes there. */
  readonly decode: (value: unknown) => T | undefined;
  /**
   * What a damaged file reads as, written in its place, for a file whose being there says something on its own; with
   * none, a damaged file is removed and reads as no file.
   */
  readonly replacement?: () => T;
}

/** A held file that holds a list, `holds` and `lost` as {@link HeldFile} says. */
export function heldList(holds: string, lost: string): HeldFile<unknown[]> {
  return { holds, lost, decode: value => (Array.isArray(value) ? value : undefined) };
}

/** The host a held file's folder names (`<host>-pending`, `pendingPath`); undefined in any other folder. */
export function pendingHost(pendingFile: string): string | undefined {
  return /^(.+)-pending$/.exec(basename(dirname(pendingFile)))?.[1];
}

/** How a hook reads a held file ({@link readHeldFile}). */
export interface HeldRead {
  /**
   * False for a read that may run without the session's lock: a damaged file reads as what it reads as and is left as
   * it is, unnamed, for the session's next read under the lock, which names it and puts it right. Put right here, it
   * could be removed or written over just after a hook holding the lock wrote it again.
   */
  readonly repair?: boolean;
}

/**
 * What the held file at `path` holds, `file` saying what that is; undefined when there is no file. A symlink on the way
 * to it under `.rerail` is refused (`readLedgerFile`). A file that does not parse, or holds something else, as a hand
 * edit or a system crash right after its write can leave it, holds nothing the hook can trust, so the hook goes on and
 * only what the file held is lost. It reads as its replacement (`HeldFile.replacement`), or as no file, and is put
 * right (`putInPlace`) unless `read` says not to.
 */
export async function readHeldFile<T>(path: string, file: HeldFile<T>, event: string, read: HeldRead = {}): Promise<T | undefined> {
  const { readLedgerFile } = await import("../../engine/storage/ledger-paths.js");
  const text = await readLedgerFile(path, dirname(path));
  if (text === undefined) return undefined;
  const held = heldValue(text, file);
  if ("value" in held) return held.value;
  const value = file.replacement?.();
  if (read.repair !== false) await putInPlace(path, value, `Damaged file ${path} (${file.holds}) ${held.why}`, file.lost, event);
  return value;
}

/** The list the held file at `path` holds (`readHeldFile`, `read` saying how); none when there is no file or it is damaged. */
export async function readHeldList(path: string, file: HeldFile<unknown[]>, event: string, read?: HeldRead): Promise<unknown[]> {
  return (await readHeldFile(path, file, event, read)) ?? [];
}

/** What the held file `text` holds, `file` saying what that is, or why it holds nothing, in fixed words. */
export function heldValue<T>(text: string, file: HeldFile<T>): { value: T } | { why: string } {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text) as unknown;
  } catch {
    return { why: "is not valid JSON" };
  }
  const value = file.decode(parsed);
  return value === undefined ? { why: "is valid JSON but not in the format Rerail writes" } : { value };
}

/**
 * Puts the damaged held file at `path` right, `value` written whole and flushed in its place, or with none the file
 * removed (`removeWithRetry`, which waits out another program holding it on Windows), so no later hook meets it. It is
 * named in the hook failure log, which `rerail status` prints, for the hook `event`: `damage`, its path and fixed
 * words, never its text, since the parser's message quotes the characters around the damage; what Rerail did with it;
 * and `lost`. A removal or a write that still fails leaves the file, and the hook goes on: the line says so, and the
 * next hook that holds the session's lock and reads it names it again (`HeldRead.repair`).
 */
async function putInPlace(path: string, value: unknown, damage: string, lost: string, event: string): Promise<void> {
  const [{ removeWithRetry, replaceFile }, { recordHookFailure, thrownReason }] = await Promise.all([
    import("../../engine/file-replace.js"),
    import("../../engine/storage/hook-records/hook-failures.js"),
  ]);
  const action = value === undefined ? "remove" : "rewrite";
  let done = `Rerail ${action === "remove" ? "removed" : "rewrote"} it`;
  try {
    if (value === undefined) await removeWithRetry(path);
    else await replaceFile(path, JSON.stringify(value), { mode: 0o600 });
  } catch (error) {
    done = `Rerail could not ${action} it (${thrownReason(error)}), so the next hook reports it again`;
  }
  recordHookFailure({ host: pendingHost(path) ?? "unknown", event, reason: `${damage}. ${done}; ${lost}` });
}
