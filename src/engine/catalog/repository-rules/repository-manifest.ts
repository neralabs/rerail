/**
 * Optional top-level repository version manifest: `<repo>/.rerail/rerail.json` (Decision 0797 §2).
 *
 * Lives beside `.rerail/packs.json` and outside `.rerail/rules/` so older Rerails scanning `.rerail/rules/*.json`
 * ignore it and `.rerail/packs.json` keeps its strict `rerail.packs/1` schema. Reuses the exact semver `core` range
 * evaluation installed packs use (`satisfiesCoreRange` / `isOlderThanCoreRange` in `rule-catalog.ts`), and enforces
 * bounded regular-file no-follow reads (`readRuleFileText` in `rule-documents.ts`).
 */
import type { Stats } from "node:fs";
import { lstat } from "node:fs/promises";
import { join } from "node:path";
import semver from "semver";
import { z } from "zod";
import { activeCoreVersion, isOlderThanCoreRange, satisfiesCoreRange } from "../rule-catalog.js";
import { readJsonDocument, readRuleFileText } from "../rule-documents.js";
import { ruleFileReads } from "../watch/rule-file-reads.js";

/** Where a repository declares the Rerail core versions its `.rerail/` folder needs, relative to its top level. */
export const REPOSITORY_MANIFEST_FILE = ".rerail/rerail.json";

/** A repository version manifest larger than this is refused unread. */
export const MAX_REPOSITORY_MANIFEST_BYTES = 16 * 1024;

/** Human-readable size cap for `.rerail/rerail.json`, matching {@link MAX_REPOSITORY_MANIFEST_BYTES}. */
export const REPOSITORY_MANIFEST_SIZE_LABEL = "16 KiB";

/** Maximum length of the `core` semver range string in `.rerail/rerail.json`. */
export const MAX_REPOSITORY_MANIFEST_CORE_LENGTH = 256;

/** Validated contents of `.rerail/rerail.json`. */
export interface RepositoryManifest {
  readonly core: string;
}

/** A repository manifest that failed validation, could not be read, or excludes the running Rerail version. */
export class RepositoryManifestError extends Error {
  override readonly name = "RepositoryManifestError";
}

/** Outcome of checking a checkout's `.rerail/rerail.json` against a Rerail core version. */
export type RepositoryManifestCheck =
  | { readonly ok: true; readonly manifest: RepositoryManifest | undefined }
  | {
    readonly ok: false;
    readonly path: string;
    readonly reason: string;
    readonly unsatisfiedCore?: { readonly range: string; readonly current: string };
    /** True when the manifest could not be read due to an OS I/O error (e.g. EACCES), not a parsed/refused file. */
    readonly unreadable?: true;
  };

/** Strict schema for `.rerail/rerail.json`: `{ "core": "<semver-range>" }`. */
const repositoryManifestSchema = z.object({
  core: z.string().max(MAX_REPOSITORY_MANIFEST_CORE_LENGTH),
}).strict();

/** Escapes ASCII and C1 control characters so untrusted manifest content cannot inject newlines or terminal escapes. */
function sanitizeMessage(text: string): string {
  return text.replace(/[\x00-\x1f\x7f-\x9f]/gu, char => `\\u${char.charCodeAt(0).toString(16).padStart(4, "0")}`);
}

/** Actionable message when the running Rerail version `current` is outside `.rerail/rerail.json`'s `range`. */
export function manifestCoreRangeMessage(range: string, current: string): string {
  const base = `This repository needs Rerail ${range} (you have ${current}).`;
  return isOlderThanCoreRange(current, range) ? `${base} Run rerail update.` : base;
}

/** Whether `path` points to a `.rerail/rerail.json` manifest (POSIX or Windows separators). */
export function isRepositoryManifestPath(path: string): boolean {
  const slashed = path.replaceAll("\\", "/");
  return slashed === REPOSITORY_MANIFEST_FILE || slashed.endsWith(`/${REPOSITORY_MANIFEST_FILE}`);
}

/** Checks a `core` range string against `coreVersion` (e.g. a parsed manifest or a main checkout's recorded manifest). */
export function checkRepositoryManifestRange(
  range: string,
  path: string,
  coreVersion: string = activeCoreVersion(),
  label: string = REPOSITORY_MANIFEST_FILE,
): RepositoryManifestCheck {
  if (range.length > MAX_REPOSITORY_MANIFEST_CORE_LENGTH) {
    return {
      ok: false,
      path,
      reason: sanitizeMessage(`${label} core must be at most ${MAX_REPOSITORY_MANIFEST_CORE_LENGTH} characters`),
    };
  }
  const trimmed = range.trim();
  if (trimmed === "" || /[\x00-\x1f\x7f-\x9f]/u.test(trimmed) || semver.validRange(trimmed) === null) {
    return { ok: false, path, reason: sanitizeMessage(`${label} core must be a valid semver range`) };
  }
  if (!satisfiesCoreRange(coreVersion, trimmed)) {
    return {
      ok: false,
      path,
      reason: sanitizeMessage(manifestCoreRangeMessage(trimmed, coreVersion)),
      unsatisfiedCore: { range: trimmed, current: coreVersion },
    };
  }
  return { ok: true, manifest: { core: trimmed } };
}

/**
 * Parses and checks `.rerail/rerail.json` `text` against `coreVersion`.
 *
 * Checks a valid string `core` range before rejecting unrecognized keys so a newer Rerail adding future manifest keys
 * alongside a higher `core` range produces the clear upgrade message on older Rerails instead of a schema error.
 */
export function checkRepositoryManifestText(
  text: string,
  path: string,
  coreVersion: string = activeCoreVersion(),
  label: string = REPOSITORY_MANIFEST_FILE,
): RepositoryManifestCheck {
  let value: unknown;
  try {
    value = readJsonDocument(label, text);
  } catch (error) {
    return { ok: false, path, reason: sanitizeMessage(error instanceof Error ? error.message : String(error)) };
  }
  let coreCheck: RepositoryManifestCheck | undefined;
  if (typeof value === "object" && value !== null && !Array.isArray(value) && "core" in value && typeof value.core === "string") {
    coreCheck = checkRepositoryManifestRange(value.core, path, coreVersion, label);
    if (!coreCheck.ok && coreCheck.unsatisfiedCore !== undefined) return coreCheck;
  }
  const parsed = repositoryManifestSchema.safeParse(value);
  if (!parsed.success) {
    const issue = parsed.error.issues[0];
    if (issue?.code === "unrecognized_keys" && "keys" in issue && Array.isArray(issue.keys)) {
      const keys = issue.keys.map(key => JSON.stringify(String(key))).join(", ");
      return { ok: false, path, reason: sanitizeMessage(`${label} is invalid: unrecognized key(s): ${keys}`) };
    }
    const where = issue === undefined || issue.path.length === 0 ? "" : `${issue.path.map(String).join(".")}: `;
    return { ok: false, path, reason: sanitizeMessage(`${label} is invalid: ${where}${issue?.message ?? "invalid"}`) };
  }
  return coreCheck ?? checkRepositoryManifestRange(parsed.data.core, path, coreVersion, label);
}

/**
 * The lstat of `path`, or undefined when nothing is there. Read through the rule file reads (`ruleFileReads`), so in the
 * daemon its watch keeps the stamp a catalog compares and reports an edit of `.rerail/rerail.json` alone.
 */
function lstatOrMissing(path: string): Stats | undefined {
  try {
    return ruleFileReads().lstat(path);
  } catch (error) {
    if (error instanceof Error && "code" in error && (error.code === "ENOENT" || error.code === "ENOTDIR")) return undefined;
    throw error;
  }
}

/** Formats an unreadable/refused manifest error using `label` instead of repeating the full filesystem path. */
function unreadableFailure(path: string, label: string, error: unknown): Extract<RepositoryManifestCheck, { readonly ok: false }> {
  const code = error instanceof Error && "code" in error ? (error as NodeJS.ErrnoException).code : undefined;
  if (code === "ELOOP") return { ok: false, path, reason: sanitizeMessage(`${label} is a symbolic link`) };
  const refused = error instanceof Error && error.name === "RefusedRuleFileError";
  const message = error instanceof Error ? error.message : String(error);
  const formatted = message.startsWith(`${path} `) ? `${label}${message.slice(path.length)}` : `${label} cannot be read: ${message}`;
  return refused
    ? { ok: false, path, reason: sanitizeMessage(formatted) }
    : { ok: false, path, reason: sanitizeMessage(formatted), unreadable: true };
}

/**
 * Reads and checks `<checkoutRoot>/.rerail/rerail.json` against `coreVersion` (default: `activeCoreVersion()`, resolved
 * lazily only when the manifest file is present). Absent file (or absent/symlinked `.rerail` directory, matching
 * `.rerail/rules` and `.rerail/packs.json`) means no version constraint (`{ ok: true, manifest: undefined }`). Refuses
 * symlinks, non-regular files, and files over 16 KiB.
 */
export function checkRepositoryManifest(
  checkoutRoot: string,
  coreVersion?: string,
): RepositoryManifestCheck {
  const path = join(checkoutRoot, REPOSITORY_MANIFEST_FILE);
  let folder: Stats | undefined;
  try {
    folder = lstatOrMissing(join(checkoutRoot, ".rerail"));
  } catch (error) {
    return unreadableFailure(path, REPOSITORY_MANIFEST_FILE, error);
  }
  if (folder === undefined || !folder.isDirectory()) return { ok: true, manifest: undefined };
  let file: Stats | undefined;
  try {
    file = lstatOrMissing(path);
  } catch (error) {
    return unreadableFailure(path, REPOSITORY_MANIFEST_FILE, error);
  }
  if (file === undefined) return { ok: true, manifest: undefined };
  let text: string;
  try {
    text = readRuleFileText(path, MAX_REPOSITORY_MANIFEST_BYTES);
  } catch (error) {
    if (error instanceof Error && "code" in error && (error.code === "ENOENT" || error.code === "ENOTDIR")) {
      return { ok: true, manifest: undefined };
    }
    return unreadableFailure(path, REPOSITORY_MANIFEST_FILE, error);
  }
  return checkRepositoryManifestText(text, path, coreVersion ?? activeCoreVersion(), REPOSITORY_MANIFEST_FILE);
}

/** Cheap sync stamp of `<checkoutRoot>/.rerail/rerail.json` (`-` when absent); never follows symlinks. */
export function repositoryManifestStamp(checkoutRoot: string): string {
  try {
    const folder = lstatOrMissing(join(checkoutRoot, ".rerail"));
    if (folder === undefined || !folder.isDirectory()) return "-";
    const file = lstatOrMissing(join(checkoutRoot, REPOSITORY_MANIFEST_FILE));
    if (file === undefined) return "-";
    return `${file.mtimeMs}:${file.size}:${file.mode}`;
  } catch (error) {
    const code = error instanceof Error && "code" in error ? String((error as NodeJS.ErrnoException).code ?? "err") : "err";
    return `err:${code}`;
  }
}

/** Cheap non-blocking stamp of `<checkoutRoot>/.rerail/rerail.json` (`""` when absent); never follows symlinks. */
export async function repositoryManifestStampAsync(checkoutRoot: string): Promise<string> {
  try {
    if (!(await lstat(join(checkoutRoot, ".rerail"))).isDirectory()) return "";
  } catch (error) {
    const code = error instanceof Error && "code" in error ? (error as NodeJS.ErrnoException).code : undefined;
    if (code === "ENOENT" || code === "ENOTDIR") return "";
    return `err:${String(code ?? "err")}`;
  }
  try {
    const file = await lstat(join(checkoutRoot, REPOSITORY_MANIFEST_FILE));
    return `${file.mtimeMs}:${file.size}:${file.mode}`;
  } catch (error) {
    const code = error instanceof Error && "code" in error ? (error as NodeJS.ErrnoException).code : undefined;
    if (code === "ENOENT" || code === "ENOTDIR") return "";
    return `err:${String(code ?? "err")}`;
  }
}
