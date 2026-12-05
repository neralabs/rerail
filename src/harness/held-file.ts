import { rm } from "node:fs/promises";
import { basename, dirname } from "node:path";
import { replaceFile } from "../engine/file-replace.js";
import { readLedgerFile } from "../engine/storage/ledger-paths.js";
import { recordHookFailure } from "./hook-failures.js";

/**
 * A kind of file a host's hooks keep for a session between its events, in `<host>-pending/` beside the session's held
 * steers (`pendingPath`), written whole as JSON. Every such file is read here, through {@link readHeldFile}: the check
 * `held-files` of `scripts/check/check-owned-builtins.mjs` refuses a hook's `JSON.parse` of a file's text anywhere else.
 */
export interface HeldFile<T> {
  /** What the hook failure log says of the file after its path, as `where Rerail holds ...`. */
  readonly where: string;
  /** What Rerail writes there, as the log names a file that parses to something else: `the list`, `what`. */
  readonly shape: string;
  /** What a damaged file costs, the log's last words. */
  readonly lost: string;
  /** The value the file's JSON holds, or undefined when it is not what Rerail writes there. */
  readonly decode: (value: unknown) => T | undefined;
  /**
   * What a damaged file reads as, written in its place, for a file whose being there says something on its own; with
   * none, a damaged file is removed and reads as no file.
   */
  readonly replacement?: () => T;
}

/** A held file that holds a list, `where` and `lost` as {@link HeldFile} says. */
export function heldList(where: string, lost: string): HeldFile<unknown[]> {
  return { where, shape: "the list", lost, decode: value => (Array.isArray(value) ? value : undefined) };
}

/** The host a held file's folder names (`<host>-pending`, `pendingPath`); undefined in any other folder. */
export function pendingHost(pendingFile: string): string | undefined {
  return /^(.+)-pending$/.exec(basename(dirname(pendingFile)))?.[1];
}

/**
 * What the held file at `path` holds, `file` saying what that is; undefined when there is no file. A symlink on the way
 * to it under `.rerail` is refused (`readLedgerFile`). A file that does not parse, or holds something else, as a hand
 * edit or a system crash right after its write can leave it, holds nothing the hook can trust, so the hook goes on and
 * only what the file held is lost. It is named in the hook failure log, which `rerail status` prints, for the hook
 * `event`, by its path and fixed words, never its text: the parser's message quotes the characters around the damage.
 * Then it is removed, or replaced by what it reads as (`HeldFile.replacement`), so no later hook meets it.
 */
export async function readHeldFile<T>(path: string, file: HeldFile<T>, event: string): Promise<T | undefined> {
  const text = await readLedgerFile(path, dirname(path));
  if (text === undefined) return undefined;
  const held = heldValue(text, file);
  if ("value" in held) return held.value;
  recordHookFailure({ host: pendingHost(path) ?? "unknown", event, reason: `${path}, ${file.where}, ${held.why}: ${file.lost}` });
  return await putInPlace(path, file);
}

/** The list the held file at `path` holds (`readHeldFile`); none when there is no file or it is damaged. */
export async function readHeldList(path: string, file: HeldFile<unknown[]>, event: string): Promise<unknown[]> {
  return (await readHeldFile(path, file, event)) ?? [];
}

/** What the held file `text` holds, `file` saying what that is, or why it holds nothing, in fixed words. */
export function heldValue<T>(text: string, file: HeldFile<T>): { value: T } | { why: string } {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text) as unknown;
  } catch {
    return { why: "is no JSON" };
  }
  const value = file.decode(parsed);
  return value === undefined ? { why: `is not ${file.shape} Rerail writes there` } : { value };
}

/** Puts a damaged held file right: its replacement written whole and flushed, or the file removed. */
async function putInPlace<T>(path: string, file: HeldFile<T>): Promise<T | undefined> {
  if (file.replacement === undefined) {
    await rm(path, { force: true });
    return undefined;
  }
  const value = file.replacement();
  await replaceFile(path, JSON.stringify(value), { mode: 0o600 });
  return value;
}
