/**
 * Optional top-level repository version manifest: `<repo>/.rerail/rerail.json` (Decision 0797 §2).
 *
 * Lives beside `.rerail/packs.json` and outside `.rerail/rules/` so older Rerails scanning `.rerail/rules/*.json`
 * ignore it and `.rerail/packs.json` keeps its strict `rerail.packs/1` schema. Reuses the exact semver `core` range
 * evaluation installed packs use (`satisfiesCoreRange` / `isOlderThanCoreRange` in `rule-catalog.ts`), and enforces
 * bounded regular-file no-follow reads (`readRuleFileText` in `rule-documents.ts`).
 */
import { lstatSync, type Stats } from "node:fs";
import { lstat } from "node:fs/promises";
import { join } from "node:path";
import semver from "semver";
import { z } from "zod";
import { activeCoreVersion, isOlderThanCoreRange, satisfiesCoreRange } from "../rule-catalog.js";
import { MAX_RULE_FILE_BYTES, readJsonDocument, readRuleFileText } from "../rule-documents.js";

/** Where a repository declares its minimum Rerail version, relative to its top level. */
export const REPOSITORY_MANIFEST_FILE = ".rerail/rerail.json";

/** A repository version manifest larger than this is refused unread, as rule documents and packs files are. */
export const MAX_REPOSITORY_MANIFEST_BYTES = MAX_RULE_FILE_BYTES;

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
  };

/** Strict schema for `.rerail/rerail.json`: `{ "core": "<semver-range>" }`. */
const repositoryManifestSchema = z.object({
  core: z.string(),
}).strict();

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

/** Checks a previously validated `core` range against `coreVersion` (e.g. a main checkout's recorded manifest). */
export function checkRepositoryManifestRange(
  range: string,
  path: string,
  coreVersion: string = activeCoreVersion(),
): RepositoryManifestCheck {
  const trimmed = range.trim();
  if (trimmed === "" || semver.validRange(trimmed) === null) {
    return { ok: false, path, reason: `${REPOSITORY_MANIFEST_FILE} core must be a valid semver range` };
  }
  if (!satisfiesCoreRange(coreVersion, trimmed)) {
    return {
      ok: false,
      path,
      reason: manifestCoreRangeMessage(trimmed, coreVersion),
      unsatisfiedCore: { range: trimmed, current: coreVersion },
    };
  }
  return { ok: true, manifest: { core: trimmed } };
}

/**
 * Parses and checks `.rerail/rerail.json` `text` against `coreVersion`.
 *
 * Checks a valid string `core` range before rejecting unrecognized keys so a newer Rerail adding future manifest keys
 * alongside a higher `core` floor produces the clear upgrade message on older Rerails instead of a schema error.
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
    return { ok: false, path, reason: error instanceof Error ? error.message : String(error) };
  }
  if (typeof value === "object" && value !== null && !Array.isArray(value) && "core" in value && typeof value.core === "string") {
    const candidate = value.core.trim();
    if (candidate !== "" && semver.validRange(candidate) !== null && !satisfiesCoreRange(coreVersion, candidate)) {
      return {
        ok: false,
        path,
        reason: manifestCoreRangeMessage(candidate, coreVersion),
        unsatisfiedCore: { range: candidate, current: coreVersion },
      };
    }
  }
  const parsed = repositoryManifestSchema.safeParse(value);
  if (!parsed.success) {
    const issue = parsed.error.issues[0];
    const where = issue === undefined || issue.path.length === 0 ? "" : `${issue.path.map(String).join(".")}: `;
    return { ok: false, path, reason: `${label} is invalid: ${where}${issue?.message ?? "invalid"}` };
  }
  const core = parsed.data.core.trim();
  if (core === "" || semver.validRange(core) === null) {
    return { ok: false, path, reason: `${label} core must be a valid semver range` };
  }
  return checkRepositoryManifestRange(core, path, coreVersion);
}

/** The lstat of `path`, or undefined when nothing is there. */
function lstatOrMissing(path: string): Stats | undefined {
  try {
    return lstatSync(path);
  } catch (error) {
    if (error instanceof Error && "code" in error && (error.code === "ENOENT" || error.code === "ENOTDIR")) return undefined;
    throw error;
  }
}

/** Formats an unreadable/refused manifest error using `label` instead of repeating the full filesystem path. */
function unreadableReason(path: string, label: string, error: unknown): string {
  const code = error instanceof Error && "code" in error ? (error as NodeJS.ErrnoException).code : undefined;
  if (code === "ELOOP") return `${label} is a symbolic link`;
  const message = error instanceof Error ? error.message : String(error);
  if (message.startsWith(`${path} `)) return `${label}${message.slice(path.length)}`;
  return `${label} cannot be read: ${message}`;
}

/**
 * Reads and checks `<checkoutRoot>/.rerail/rerail.json` against `coreVersion` (default: `activeCoreVersion()`).
 * Absent file (or absent/symlinked `.rerail` directory, matching `.rerail/rules` and `.rerail/packs.json`) means no
 * version floor (`{ ok: true, manifest: undefined }`). Refuses symlinks, non-regular files, and files over 1 MiB.
 */
export function checkRepositoryManifest(
  checkoutRoot: string,
  coreVersion: string = activeCoreVersion(),
): RepositoryManifestCheck {
  const path = join(checkoutRoot, REPOSITORY_MANIFEST_FILE);
  let folder: Stats | undefined;
  try {
    folder = lstatOrMissing(join(checkoutRoot, ".rerail"));
  } catch (error) {
    return { ok: false, path, reason: unreadableReason(path, REPOSITORY_MANIFEST_FILE, error) };
  }
  if (folder === undefined || !folder.isDirectory()) return { ok: true, manifest: undefined };
  let file: Stats | undefined;
  try {
    file = lstatOrMissing(path);
  } catch (error) {
    return { ok: false, path, reason: unreadableReason(path, REPOSITORY_MANIFEST_FILE, error) };
  }
  if (file === undefined) return { ok: true, manifest: undefined };
  let text: string;
  try {
    text = readRuleFileText(path);
  } catch (error) {
    if (error instanceof Error && "code" in error && (error.code === "ENOENT" || error.code === "ENOTDIR")) {
      return { ok: true, manifest: undefined };
    }
    return { ok: false, path, reason: unreadableReason(path, REPOSITORY_MANIFEST_FILE, error) };
  }
  return checkRepositoryManifestText(text, path, coreVersion, REPOSITORY_MANIFEST_FILE);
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
