/**
 * Optional top-level repository configuration: `<repo>/.rerail/rerail.json` (Decision 0797 §2, Decision 0800). It
 * holds the range of Rerail core versions the repository's `.rerail/` folder needs (`core`) and, optionally, the packs
 * it runs (`packs`), whose entries are `.rerail/packs.json`'s, read by the same code (`parseDeclaredPacks`).
 *
 * Lives outside `.rerail/rules/` so older Rerails scanning `.rerail/rules/*.json` ignore it. Reuses the exact semver
 * `core` range evaluation installed packs use (`satisfiesCoreRange` / `isOlderThanCoreRange` in `rule-catalog.ts`), and
 * enforces bounded regular-file no-follow reads (`readRuleFileText` in `rule-documents.ts`).
 */
import type { Stats } from "node:fs";
import { lstat } from "node:fs/promises";
import { join } from "node:path";
import semver from "semver";
import { z } from "zod";
import { runningCoreVersion, isOlderThanCoreRange, satisfiesCoreRange } from "../rule-catalog.js";
import { readJsonDocument, readRuleFileText } from "../rule-documents.js";
import { ruleFileReads } from "../watch/rule-file-reads.js";
import { declaredPackEntriesSchema, PacksFileError, parseDeclaredPacks, pathProblem, type DeclaredPack } from "../packs-file/packs-file.js";

/** Where a repository declares the Rerail core versions its `.rerail/` folder needs, relative to its top level. */
export const REPOSITORY_MANIFEST_FILE = ".rerail/rerail.json";

/** A repository version manifest larger than this is refused unread. */
export const MAX_REPOSITORY_MANIFEST_BYTES = 16 * 1024;

/** Human-readable size cap for `.rerail/rerail.json`, matching {@link MAX_REPOSITORY_MANIFEST_BYTES}. */
export const REPOSITORY_MANIFEST_SIZE_LABEL = "16 KiB";

/** Maximum length of the `core` semver range string in `.rerail/rerail.json`. */
export const MAX_REPOSITORY_MANIFEST_CORE_LENGTH = 256;

/**
 * The first Rerail core release that reads `packs` and `configs` in `.rerail/rerail.json`: the release Decision 0800
 * ships in. 0.3.1 shipped without them, so this is 0.3.2; a merge after 0.3.2 is cut without this change must raise it
 * to the next release. A manifest that lists packs must exclude every release before it (`core` as `>=0.3.2-0`), so an
 * older one stops at the upgrade message instead of scanning without them (Decision 0800 §2).
 */
export const REPOSITORY_MANIFEST_PACKS_FLOOR = "0.3.2";

/** The `core` a manifest that lists packs is written with when it has none to keep: `>=0.3.2-0`, canary builds included. */
export const REPOSITORY_MANIFEST_PACKS_CORE = `>=${REPOSITORY_MANIFEST_PACKS_FLOOR}-0`;

/**
 * The release channels a repository's Rerail follows (Decision 0807): npm dist-tags that core and every one of
 * Rerail's packs publish under. `latest` and `next` carry releases only, `canary` a build of every change to `main`.
 */
export const RERAIL_CHANNELS = ["latest", "next", "canary"] as const;

export type RerailChannel = (typeof RERAIL_CHANNELS)[number];

/** The channel of a repository whose `.rerail/rerail.json` names none, or that has none. */
export const DEFAULT_RERAIL_CHANNEL: RerailChannel = "latest";

/** Whether `value` is one of {@link RERAIL_CHANNELS}. */
export const isRerailChannel = (value: string): value is RerailChannel => (RERAIL_CHANNELS as readonly string[]).includes(value);

/**
 * The first Rerail core release that reads `channel` and a published pack without `version` in `.rerail/rerail.json`
 * (Decision 0807). 0.3.2 was cut without them, so this is 0.3.3; a merge after 0.3.3 is cut without this change must
 * raise it to the next release. A manifest that uses either must exclude every release before it, so an older one
 * stops at the upgrade message instead of refusing a key it does not know, and an installer never installs a core that
 * cannot read the file it installed for.
 */
export const REPOSITORY_MANIFEST_CHANNEL_FLOOR = "0.3.3";

/** The `core` that admits no release before {@link REPOSITORY_MANIFEST_CHANNEL_FLOOR}: `>=0.3.3-0`, canary builds included. */
export const REPOSITORY_MANIFEST_CHANNEL_CORE = `>=${REPOSITORY_MANIFEST_CHANNEL_FLOOR}-0`;

/** Validated contents of `.rerail/rerail.json`. */
export interface RepositoryManifest {
  readonly core: string;
  /** The channel it names; undefined without the key, which is {@link DEFAULT_RERAIL_CHANNEL}'s, or a deployment's default. */
  readonly channel?: RerailChannel;
  /** The packs it lists; undefined when it has no `packs` key, and so says nothing about packs. */
  readonly packs?: readonly DeclaredPack[];
  /** The folders whose own `.rerail/rerail.json` it references (Decision 0800 §9); undefined without the key. */
  readonly configs?: readonly string[];
}

/** A folder's own `.rerail/rerail.json`, which the file above it references in its `configs` (Decision 0800 §9). */
export interface ReferencedConfiguration {
  /** The packs it lists, with paths relative to its folder, as written. */
  readonly packs: readonly DeclaredPack[];
  /** The folders inside its folder whose own file it references in turn. */
  readonly configs: readonly string[];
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
    /** The valid `core` range the running Rerail satisfies, when the file was refused for something after it. */
    readonly core?: string;
    /** True when the manifest could not be read due to an OS I/O error (e.g. EACCES), not a parsed/refused file. */
    readonly unreadable?: true;
    /**
     * The file as read, when it was refused only for a `core` below {@link REPOSITORY_MANIFEST_CHANNEL_FLOOR}: what a
     * command that writes the file keeps, with `core` set to the floor.
     */
    readonly floored?: RepositoryManifest;
  };

/** Strict schema for `.rerail/rerail.json`: `{ "core": "<semver-range>", "channel"?: ..., "packs"?: [...], "configs"?: [...] }`. */
const repositoryManifestSchema = z.object({
  core: z.string().max(MAX_REPOSITORY_MANIFEST_CORE_LENGTH),
  channel: z.enum(RERAIL_CHANNELS).optional(),
  // Lazy: `packs-file.ts` reaches this module back through `worktree-pack.ts`, so the shape is read at the first parse.
  packs: z.lazy(() => declaredPackEntriesSchema).optional(),
  configs: z.array(z.string()).optional(),
}).strict();

/** Strict schema for a folder's own `.rerail/rerail.json`: `{ "packs": [...], "configs"?: [...] }`, and no `core`. */
const referencedConfigurationSchema = z.object({
  packs: z.lazy(() => declaredPackEntriesSchema),
  configs: z.array(z.string()).optional(),
}).strict();

/**
 * `configs`, each a folder inside the folder of the file `label` that lists it, as a `path` is (`pathProblem`), and
 * distinct. Throws `PacksFileError` naming `label` and the entry.
 */
function configFolders(configs: readonly string[], label: string): readonly string[] {
  return configs.map((folder, index) => {
    const problem = pathProblem(folder);
    if (problem !== undefined) throw new PacksFileError(`${label} configs[${index}] ${JSON.stringify(folder)} ${problem}`);
    if (configs.indexOf(folder) !== index) throw new PacksFileError(`${label} lists ${folder} in configs twice`);
    return folder;
  });
}

/**
 * Parses `text`, a folder's own `.rerail/rerail.json` that the file above it references, named `label` in messages.
 * It lists `packs` and may list `configs`; it has no `core`, since one Rerail runs the whole tree at the root's range.
 */
export function checkReferencedConfigurationText(
  text: string,
  label: string,
): { readonly ok: true; readonly configuration: ReferencedConfiguration } | { readonly ok: false; readonly reason: string } {
  let value: unknown;
  try {
    value = readJsonDocument(label, text);
  } catch (error) {
    return { ok: false, reason: sanitizeMessage(error instanceof Error ? error.message : String(error)) };
  }
  for (const key of ["core", "channel"]) {
    if (typeof value === "object" && value !== null && !Array.isArray(value) && key in value) {
      return { ok: false, reason: sanitizeMessage(`${label} has a ${key}, which only the repository's top-level ${REPOSITORY_MANIFEST_FILE} has: one Rerail runs the whole tree. Remove it.`) };
    }
  }
  const parsed = referencedConfigurationSchema.safeParse(value);
  if (!parsed.success) {
    const issue = parsed.error.issues[0];
    const where = issue === undefined || issue.path.length === 0 ? "" : `${issue.path.map(String).join(".")}: `;
    const unknown = issue?.code === "unrecognized_keys" && "keys" in issue && Array.isArray(issue.keys) ? `unrecognized key(s): ${issue.keys.map(key => JSON.stringify(String(key))).join(", ")}` : undefined;
    return { ok: false, reason: sanitizeMessage(`${label} is invalid: ${unknown ?? `${where}${issue?.message ?? "invalid"}`}`) };
  }
  try {
    return { ok: true, configuration: { packs: parseDeclaredPacks(parsed.data.packs, label, { following: true }), configs: configFolders(parsed.data.configs ?? [], label) } };
  } catch (error) {
    if (!(error instanceof PacksFileError)) throw error;
    return { ok: false, reason: sanitizeMessage(error.message) };
  }
}

/** Whether the valid semver `range` admits a Rerail release before {@link REPOSITORY_MANIFEST_PACKS_FLOOR} (prereleases included). */
export function admitsCoreBeforePacksFloor(range: string): boolean {
  return semver.intersects(range, `<${REPOSITORY_MANIFEST_PACKS_FLOOR}-0`, { includePrerelease: true });
}

/** Whether the valid semver `range` admits a Rerail release before {@link REPOSITORY_MANIFEST_CHANNEL_FLOOR} (prereleases included). */
export function admitsCoreBeforeChannelFloor(range: string): boolean {
  return semver.intersects(range, `<${REPOSITORY_MANIFEST_CHANNEL_FLOOR}-0`, { includePrerelease: true });
}

/**
 * Why a manifest whose `core` is `range` cannot use `what` (`channel`, or a pack without `version`, which `label`
 * lists), naming the `core` to write.
 */
export function channelFloorMessage(label: string, range: string, what: string): string {
  return `${label} ${what}, which Rerail reads from ${REPOSITORY_MANIFEST_CHANNEL_FLOOR}, but its core ${range} admits earlier releases, which would refuse it. Write "core": "${REPOSITORY_MANIFEST_CHANNEL_CORE}" in ${REPOSITORY_MANIFEST_FILE}.`;
}

/** What of Decision 0807 `channel` and `packs` use, as {@link channelFloorMessage} names it; undefined for neither. */
export function channelFloorUse(channel: RerailChannel | undefined, packs: readonly DeclaredPack[] | undefined): string | undefined {
  if (channel !== undefined) return `names a channel`;
  const following = packs?.find(pack => pack.kind === "published" && pack.version === undefined);
  return following?.kind === "published" ? `lists ${following.packageName} without a version` : undefined;
}

/** Why a manifest that lists packs (or `configs`, `what`) cannot keep `range`, naming the `core` to write. */
export function packsFloorMessage(label: string, range: string, what: "packs" | "configs" = "packs"): string {
  return `${label} lists ${what}, which Rerail reads there from ${REPOSITORY_MANIFEST_PACKS_FLOOR}, but its core ${range} admits earlier releases, which would scan without them. Write "core": "${REPOSITORY_MANIFEST_PACKS_CORE}".`;
}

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

/**
 * Checks a `core` range string against `coreVersion` (e.g. a parsed manifest or a main checkout's recorded manifest).
 * `null` reads the range without checking it admits the running Rerail: `rerail config resolve` resolves a core the
 * file admits whichever Rerail asks.
 */
export function checkRepositoryManifestRange(
  range: string,
  path: string,
  coreVersion: string | null = runningCoreVersion(),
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
  if (coreVersion !== null && !satisfiesCoreRange(coreVersion, trimmed)) {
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
 * alongside a higher `core` range produces the clear upgrade message on older Rerails instead of a schema error. Then,
 * when the file lists `packs`, that `core` excludes every release before {@link REPOSITORY_MANIFEST_PACKS_FLOOR}, and
 * each entry is one `parseDeclaredPacks` accepts; when it names a `channel` or lists a pack without `version`, that
 * `core` excludes every release before {@link REPOSITORY_MANIFEST_CHANNEL_FLOOR}. `coreVersion` `null` reads the file
 * whichever Rerail runs (`checkRepositoryManifestRange`).
 */
export function checkRepositoryManifestText(
  text: string,
  path: string,
  coreVersion: string | null = runningCoreVersion(),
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
      return { ok: false, path, reason: sanitizeMessage(`${label} is invalid: unrecognized key(s): ${keys}`), ...satisfiedCore(coreCheck) };
    }
    const where = issue === undefined || issue.path.length === 0 ? "" : `${issue.path.map(String).join(".")}: `;
    return { ok: false, path, reason: sanitizeMessage(`${label} is invalid: ${where}${issue?.message ?? "invalid"}`), ...satisfiedCore(coreCheck) };
  }
  const checked = coreCheck ?? checkRepositoryManifestRange(parsed.data.core, path, coreVersion, label);
  const { channel, packs, configs } = parsed.data;
  if (!checked.ok || (packs === undefined && configs === undefined && channel === undefined)) return checked;
  const core = checked.manifest!.core;
  if ((packs !== undefined || configs !== undefined) && admitsCoreBeforePacksFloor(core)) {
    return { ok: false, path, reason: sanitizeMessage(packsFloorMessage(label, core, packs === undefined ? "configs" : "packs")), core };
  }
  let manifest: RepositoryManifest;
  try {
    manifest = {
      core,
      ...(channel === undefined ? {} : { channel }),
      ...(packs === undefined ? {} : { packs: parseDeclaredPacks(packs, label, { following: true }) }),
      ...(configs === undefined ? {} : { configs: configFolders(configs, label) }),
    };
  } catch (error) {
    if (!(error instanceof PacksFileError)) throw error;
    return { ok: false, path, reason: sanitizeMessage(error.message), core };
  }
  const uses = channelFloorUse(manifest.channel, manifest.packs);
  if (uses !== undefined && admitsCoreBeforeChannelFloor(core)) return { ok: false, path, reason: sanitizeMessage(channelFloorMessage(label, core, uses)), core, floored: manifest };
  return { ok: true, manifest };
}

/** `{ core }` of a `core` check the running Rerail satisfied, to carry on a refusal of the rest of the file. */
function satisfiedCore(check: RepositoryManifestCheck | undefined): { core?: string } {
  return check?.ok === true && check.manifest !== undefined ? { core: check.manifest.core } : {};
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
 * Reads and checks `<checkoutRoot>/.rerail/rerail.json` against `coreVersion` (default: `runningCoreVersion()`, resolved
 * lazily only when the manifest file is present). Absent file (or absent/symlinked `.rerail` directory, matching
 * `.rerail/rules` and `.rerail/packs.json`) means no version constraint (`{ ok: true, manifest: undefined }`). Refuses
 * symlinks, non-regular files, and files over 16 KiB.
 */
export function checkRepositoryManifest(
  checkoutRoot: string,
  coreVersion?: string | null,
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
  return checkRepositoryManifestText(text, path, coreVersion === undefined ? runningCoreVersion() : coreVersion, REPOSITORY_MANIFEST_FILE);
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
