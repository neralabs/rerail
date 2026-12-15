/**
 * Machine-local user configuration at `$RERAIL_HOME/config.json` (`rerail.config/1`).
 *
 * Holds `defaultLocation` (`"team"` | `"personal"`, default `"team"`) and optional repository/folder targeting
 * for personal rules in `$RERAIL_HOME/rules/` and local personal packs under `$RERAIL_HOME`.
 * Forward-compatible: unknown top-level keys on `rerail.config/1` are ignored on read and preserved on write so
 * newer Rerail versions can add optional user settings without breaking older binaries.
 */
import { lstatSync, mkdirSync, type Stats } from "node:fs";
import { lstat } from "node:fs/promises";
import { dirname, join } from "node:path";
import { replaceFileSync } from "../../file-replace.js";
import { withHomeLockSync } from "../../native/file-lock.js";
import { keepFolderPrivate, keepPrivate } from "../../storage/private-files.js";
import { defaultRerailHome, PERSONAL_CONFIG_FILE } from "../../storage/rerail-home.js";
import { compareDeterministicStrings } from "../../stable-json.js";
import { normalizeFolder, type RepositoryKey, type RuleConfig } from "../repository-model.js";
import { readJsonDocument, readRuleFileText } from "../rule-documents.js";
import { declaredConfig, pathProblem } from "../packs-file/packs-file.js";

export const PERSONAL_CONFIG_SCHEMA = "rerail.config/1" as const;
export const MAX_PERSONAL_CONFIG_BYTES = 1024 * 1024;
export const RULE_LOCATIONS = ["team", "personal"] as const;
export type RuleLocation = (typeof RULE_LOCATIONS)[number];

export interface PersonalRuleConfig {
  /** Repository keys/aliases or `"*"` for all repositories; omitted defaults to `["*"]`, `[]` means unattached. */
  readonly repositories?: readonly string[];
  /** Repository-relative POSIX folders (`""` for whole repository); omitted defaults to `[""]`. */
  readonly folders?: readonly string[];
  /** Per-repository folder overrides used when one personal rule targets different folders in different repositories. */
  readonly repositoryFolders?: Readonly<Record<string, readonly string[]>>;
  /** Set when this personal rule is an edited copy of a By Rerail pack rule. */
  readonly copiedFromRuleId?: string;
  /** Set when a coding agent last wrote this rule, keeping secret-like files out of its scope. */
  readonly changedByAgent?: true;
  /** Optional explicit revision for conversation rules (whose JSON document does not carry a `revision` field). */
  readonly revision?: number;
}

export interface PersonalPackConfig {
  /** Pack folder path relative to `$RERAIL_HOME` (no symlinks, no `..`). */
  readonly path: string;
  readonly repositories?: readonly string[];
  readonly folders?: readonly string[];
  readonly config?: RuleConfig;
}

export interface PersonalConfig {
  readonly defaultLocation: RuleLocation;
  readonly rules: Readonly<Record<string, PersonalRuleConfig>>;
  readonly packs: readonly PersonalPackConfig[];
  /** Unrecognized top-level keys preserved verbatim across Rerail updates to `config.json`. */
  readonly extra?: Readonly<Record<string, unknown>>;
}

export const DEFAULT_PERSONAL_CONFIG: PersonalConfig = Object.freeze({
  defaultLocation: "team",
  rules: Object.freeze({}),
  packs: Object.freeze([]),
});

export class PersonalConfigError extends Error {
  override readonly name = "PersonalConfigError";
}

/** Raised when another Rerail process holds the `personal-config` lock past the wait budget. */
export class PersonalConfigBusyError extends Error {
  override readonly name = "PersonalConfigBusyError";
}

export type PersonalConfigRead =
  | { readonly ok: true; readonly present: boolean; readonly config: PersonalConfig; readonly path: string }
  | { readonly ok: false; readonly path: string; readonly reason: string };

const KNOWN_TOP_KEYS = new Set(["schema", "defaultLocation", "rules", "packs"]);
const KNOWN_RULE_KEYS = new Set(["repositories", "folders", "repositoryFolders", "copiedFromRuleId", "changedByAgent", "revision"]);
const KNOWN_PACK_KEYS = new Set(["path", "repositories", "folders", "config"]);

/** Escapes ASCII/C1 control characters so malformed config strings cannot inject terminal escapes. */
function sanitizeMessage(text: string): string {
  return text.replace(/[\x00-\x1f\x7f-\x9f]/gu, char => `\\u${char.charCodeAt(0).toString(16).padStart(4, "0")}`);
}

function lstatOrMissing(path: string): Stats | undefined {
  try {
    return lstatSync(path);
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    if (code === "ENOENT" || code === "ENOTDIR") return undefined;
    throw error;
  }
}

export function personalConfigPath(home: string = defaultRerailHome()): string {
  return join(home, PERSONAL_CONFIG_FILE);
}

/** Cheap sync stamp of `$RERAIL_HOME/config.json` (`""` when absent); never follows symlinks. */
export function personalConfigStampSync(home: string = defaultRerailHome()): string {
  try {
    const info = lstatOrMissing(personalConfigPath(home));
    if (info === undefined) return "";
    return `${info.mtimeMs}:${info.size}:${info.mode}`;
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    return `err:${String(code ?? "err")}`;
  }
}

/** Cheap async stamp of `$RERAIL_HOME/config.json` (`""` when absent); never follows symlinks. */
export async function personalConfigStampAsync(home: string = defaultRerailHome()): Promise<string> {
  try {
    const info = await lstat(personalConfigPath(home));
    return `${info.mtimeMs}:${info.size}:${info.mode}`;
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    if (code === "ENOENT" || code === "ENOTDIR") return "";
    return `err:${String(code ?? "err")}`;
  }
}

function parseRepositories(value: unknown, at: string): readonly string[] | undefined {
  if (value === undefined) return undefined;
  if (!Array.isArray(value)) throw new PersonalConfigError(`${at}.repositories must be an array of repository keys or "*"`);
  const seen = new Set<string>();
  const result: string[] = [];
  for (let index = 0; index < value.length; index += 1) {
    const entry = value[index];
    if (typeof entry !== "string" || entry.trim() === "") {
      throw new PersonalConfigError(`${at}.repositories[${index}] must be a non-empty string`);
    }
    if (seen.has(entry)) throw new PersonalConfigError(`${at}.repositories lists ${JSON.stringify(entry)} twice`);
    seen.add(entry);
    result.push(entry);
  }
  return result;
}

function parseFolderList(value: unknown, at: string): readonly string[] {
  if (!Array.isArray(value) || value.length === 0) {
    throw new PersonalConfigError(`${at} must be a non-empty array of folders; omit it for the whole repository`);
  }
  const seen = new Set<string>();
  const result: string[] = [];
  for (let index = 0; index < value.length; index += 1) {
    const raw = value[index];
    if (typeof raw !== "string") throw new PersonalConfigError(`${at}[${index}] must be a string`);
    if (raw !== "") {
      const problem = pathProblem(raw);
      if (problem !== undefined) throw new PersonalConfigError(`${at}[${index}] ${JSON.stringify(raw)} ${problem}`);
    }
    const normalized = raw === "" ? "" : normalizeFolder(raw);
    if (seen.has(normalized)) throw new PersonalConfigError(`${at} lists ${JSON.stringify(normalized)} twice`);
    seen.add(normalized);
    result.push(normalized);
  }
  return result;
}

function parseRuleEntry(value: unknown, ruleId: string): PersonalRuleConfig {
  const at = `rules[${JSON.stringify(ruleId)}]`;
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new PersonalConfigError(`${at} must be an object`);
  }
  const record = value as Record<string, unknown>;
  for (const key of Object.keys(record)) {
    if (!KNOWN_RULE_KEYS.has(key)) throw new PersonalConfigError(`${at} has unrecognized key ${JSON.stringify(key)}`);
  }
  const repositories = parseRepositories(record.repositories, at);
  const folders = record.folders === undefined ? undefined : parseFolderList(record.folders, `${at}.folders`);

  let repositoryFolders: Record<string, readonly string[]> | undefined;
  if (record.repositoryFolders !== undefined) {
    if (typeof record.repositoryFolders !== "object" || record.repositoryFolders === null || Array.isArray(record.repositoryFolders)) {
      throw new PersonalConfigError(`${at}.repositoryFolders must be an object mapping repository keys to folder lists`);
    }
    repositoryFolders = {};
    for (const [repoKey, rawFolders] of Object.entries(record.repositoryFolders as Record<string, unknown>)) {
      if (repoKey.trim() === "") throw new PersonalConfigError(`${at}.repositoryFolders keys must be non-empty strings`);
      repositoryFolders[repoKey] = parseFolderList(rawFolders, `${at}.repositoryFolders[${JSON.stringify(repoKey)}]`);
    }
  }

  let copiedFromRuleId: string | undefined;
  if (record.copiedFromRuleId !== undefined) {
    if (typeof record.copiedFromRuleId !== "string" || record.copiedFromRuleId.trim() === "") {
      throw new PersonalConfigError(`${at}.copiedFromRuleId must be a non-empty string`);
    }
    copiedFromRuleId = record.copiedFromRuleId;
  }

  let changedByAgent: true | undefined;
  if (record.changedByAgent !== undefined) {
    if (typeof record.changedByAgent !== "boolean") {
      throw new PersonalConfigError(`${at}.changedByAgent must be a boolean`);
    }
    if (record.changedByAgent) changedByAgent = true;
  }

  let revision: number | undefined;
  if (record.revision !== undefined) {
    if (typeof record.revision !== "number" || !Number.isInteger(record.revision) || record.revision < 1) {
      throw new PersonalConfigError(`${at}.revision must be a positive integer`);
    }
    revision = record.revision;
  }

  return {
    ...(repositories === undefined ? {} : { repositories }),
    ...(folders === undefined ? {} : { folders }),
    ...(repositoryFolders === undefined ? {} : { repositoryFolders }),
    ...(copiedFromRuleId === undefined ? {} : { copiedFromRuleId }),
    ...(changedByAgent === undefined ? {} : { changedByAgent }),
    ...(revision === undefined ? {} : { revision }),
  };
}

function parsePackEntry(value: unknown, index: number): PersonalPackConfig {
  const at = `packs[${index}]`;
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new PersonalConfigError(`${at} must be an object`);
  }
  const record = value as Record<string, unknown>;
  for (const key of Object.keys(record)) {
    if (!KNOWN_PACK_KEYS.has(key)) throw new PersonalConfigError(`${at} has unrecognized key ${JSON.stringify(key)}`);
  }
  if (typeof record.path !== "string") throw new PersonalConfigError(`${at}.path must be a string`);
  const problem = pathProblem(record.path);
  if (problem !== undefined) throw new PersonalConfigError(`${at}.path ${JSON.stringify(record.path)} ${problem}`);
  const repositories = parseRepositories(record.repositories, at);
  const folders = record.folders === undefined ? undefined : parseFolderList(record.folders, `${at}.folders`);
  let config: RuleConfig | undefined;
  try {
    config = declaredConfig(record.config, at);
  } catch (error) {
    throw new PersonalConfigError(error instanceof Error ? error.message : String(error));
  }
  return {
    path: record.path,
    ...(repositories === undefined ? {} : { repositories }),
    ...(folders === undefined ? {} : { folders }),
    ...(config === undefined ? {} : { config }),
  };
}

/**
 * Parses `$RERAIL_HOME/config.json` text: checks `schema` first so unsupported future schemas get an upgrade message,
 * validates every known key strictly without duplicate JSON keys, and preserves unknown top-level keys on
 * `rerail.config/1` for forward compatibility.
 */
export function parsePersonalConfigText(text: string, label: string = PERSONAL_CONFIG_FILE): PersonalConfig {
  let raw: unknown;
  try {
    raw = readJsonDocument(label, text);
  } catch (error) {
    throw new PersonalConfigError(sanitizeMessage(error instanceof Error ? error.message : String(error)));
  }
  if (typeof raw !== "object" || raw === null || Array.isArray(raw)) {
    throw new PersonalConfigError(`${label} must be a JSON object`);
  }
  const record = raw as Record<string, unknown>;
  if (typeof record.schema !== "string") {
    throw new PersonalConfigError(`${label} must declare "schema": "${PERSONAL_CONFIG_SCHEMA}"`);
  }
  if (record.schema !== PERSONAL_CONFIG_SCHEMA) {
    throw new PersonalConfigError(
      sanitizeMessage(`${label} schema ${JSON.stringify(record.schema)} is not supported by this Rerail (expected "${PERSONAL_CONFIG_SCHEMA}"); run rerail update.`),
    );
  }

  let defaultLocation: RuleLocation = "team";
  if (record.defaultLocation !== undefined) {
    if (record.defaultLocation !== "team" && record.defaultLocation !== "personal") {
      throw new PersonalConfigError(`${label} defaultLocation must be "team" or "personal"`);
    }
    defaultLocation = record.defaultLocation;
  }

  const rules: Record<string, PersonalRuleConfig> = {};
  if (record.rules !== undefined) {
    if (typeof record.rules !== "object" || record.rules === null || Array.isArray(record.rules)) {
      throw new PersonalConfigError(`${label} rules must be an object mapping rule ids to targeting config`);
    }
    for (const [ruleId, entry] of Object.entries(record.rules as Record<string, unknown>)) {
      if (ruleId.trim() === "") throw new PersonalConfigError(`${label} rules keys must be non-empty rule ids`);
      try {
        rules[ruleId] = parseRuleEntry(entry, ruleId);
      } catch (error) {
        if (error instanceof PersonalConfigError) throw new PersonalConfigError(sanitizeMessage(`${label} ${error.message}`));
        throw error;
      }
    }
  }

  const packs: PersonalPackConfig[] = [];
  if (record.packs !== undefined) {
    if (!Array.isArray(record.packs)) throw new PersonalConfigError(`${label} packs must be an array`);
    const seenPaths = new Set<string>();
    for (let index = 0; index < record.packs.length; index += 1) {
      let pack: PersonalPackConfig;
      try {
        pack = parsePackEntry(record.packs[index], index);
      } catch (error) {
        if (error instanceof PersonalConfigError) throw new PersonalConfigError(sanitizeMessage(`${label} ${error.message}`));
        throw error;
      }
      if (seenPaths.has(pack.path)) {
        throw new PersonalConfigError(sanitizeMessage(`${label} packs lists ${JSON.stringify(pack.path)} twice`));
      }
      seenPaths.add(pack.path);
      packs.push(pack);
    }
  }

  const extra: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(record)) {
    if (!KNOWN_TOP_KEYS.has(key)) extra[key] = value;
  }

  return {
    defaultLocation,
    rules,
    packs,
    ...(Object.keys(extra).length > 0 ? { extra } : {}),
  };
}

/** Reads and validates `$RERAIL_HOME/config.json`; absent file returns `DEFAULT_PERSONAL_CONFIG`. */
export function readPersonalConfig(home: string = defaultRerailHome()): PersonalConfigRead {
  const path = personalConfigPath(home);
  let info: Stats | undefined;
  try {
    info = lstatOrMissing(path);
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    return { ok: false, path, reason: sanitizeMessage(`${PERSONAL_CONFIG_FILE} cannot be read: ${message}`) };
  }
  if (info === undefined) {
    return { ok: true, present: false, config: DEFAULT_PERSONAL_CONFIG, path };
  }
  let text: string;
  try {
    text = readRuleFileText(path, MAX_PERSONAL_CONFIG_BYTES);
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    if (code === "ENOENT" || code === "ENOTDIR") {
      return { ok: true, present: false, config: DEFAULT_PERSONAL_CONFIG, path };
    }
    if (code === "ELOOP") {
      return { ok: false, path, reason: `${PERSONAL_CONFIG_FILE} is a symbolic link` };
    }
    const message = error instanceof Error ? error.message : String(error);
    const formatted = message.startsWith(`${path} `) ? `${PERSONAL_CONFIG_FILE}${message.slice(path.length)}` : `${PERSONAL_CONFIG_FILE} cannot be read: ${message}`;
    return { ok: false, path, reason: sanitizeMessage(formatted) };
  }
  try {
    return { ok: true, present: true, config: parsePersonalConfigText(text, PERSONAL_CONFIG_FILE), path };
  } catch (error) {
    return { ok: false, path, reason: sanitizeMessage(error instanceof Error ? error.message : String(error)) };
  }
}

export function defaultRuleLocation(home: string = defaultRerailHome()): RuleLocation {
  const read = readPersonalConfig(home);
  return read.ok ? read.config.defaultLocation : "team";
}

function serializeRuleEntry(entry: PersonalRuleConfig): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  if (entry.repositories !== undefined) out.repositories = [...entry.repositories];
  if (entry.folders !== undefined) out.folders = [...entry.folders];
  if (entry.repositoryFolders !== undefined && Object.keys(entry.repositoryFolders).length > 0) {
    const sorted: Record<string, readonly string[]> = {};
    for (const key of Object.keys(entry.repositoryFolders).sort(compareDeterministicStrings)) {
      sorted[key] = [...entry.repositoryFolders[key]!];
    }
    out.repositoryFolders = sorted;
  }
  if (entry.copiedFromRuleId !== undefined) out.copiedFromRuleId = entry.copiedFromRuleId;
  if (entry.changedByAgent === true) out.changedByAgent = true;
  if (entry.revision !== undefined && entry.revision !== 1) out.revision = entry.revision;
  return out;
}

export function serializePersonalConfig(config: PersonalConfig): string {
  const out: Record<string, unknown> = {
    schema: PERSONAL_CONFIG_SCHEMA,
    defaultLocation: config.defaultLocation,
  };
  const ruleKeys = Object.keys(config.rules).sort(compareDeterministicStrings);
  if (ruleKeys.length > 0) {
    const rules: Record<string, Record<string, unknown>> = {};
    for (const key of ruleKeys) rules[key] = serializeRuleEntry(config.rules[key]!);
    out.rules = rules;
  }
  if (config.packs.length > 0) {
    out.packs = config.packs.map(pack => ({
      path: pack.path,
      ...(pack.repositories === undefined ? {} : { repositories: [...pack.repositories] }),
      ...(pack.folders === undefined ? {} : { folders: [...pack.folders] }),
      ...(pack.config === undefined ? {} : { config: pack.config }),
    }));
  }
  if (config.extra !== undefined) {
    for (const key of Object.keys(config.extra).sort(compareDeterministicStrings)) {
      if (!KNOWN_TOP_KEYS.has(key)) out[key] = config.extra[key];
    }
  }
  return `${JSON.stringify(out, null, 2)}\n`;
}

/** Atomically writes `$RERAIL_HOME/config.json` with `0o600` permissions; refuses to follow symlinks. */
export function writePersonalConfig(home: string, config: PersonalConfig): void {
  const path = personalConfigPath(home);
  const existing = lstatOrMissing(path);
  if (existing !== undefined && existing.isSymbolicLink()) {
    throw new PersonalConfigError(`${PERSONAL_CONFIG_FILE} is a symbolic link`);
  }
  const parent = dirname(path);
  const created = mkdirSync(parent, { recursive: true, mode: 0o700 }) !== undefined;
  keepFolderPrivate(parent, { made: created });
  replaceFileSync(path, serializePersonalConfig(config), { mode: 0o600 });
  keepPrivate(path);
}

/** Acquires the synchronous home lock around read-modify-write operations on `$RERAIL_HOME/config.json`. */
export function withPersonalConfigLockSync<T>(
  home: string,
  action: () => T,
  options: { readonly waitMs?: number } = {},
): T {
  return withHomeLockSync(
    home,
    {
      name: "personal-config",
      waitMs: options.waitMs ?? 5_000,
      withoutEngine: "folder",
      busy: () => new PersonalConfigBusyError("another Rerail process is updating config.json"),
    },
    action,
  );
}

/**
 * Reads, transforms, and atomically writes `$RERAIL_HOME/config.json`, preserving unknown top-level keys.
 * Holds the home's `personal-config` lock across read-modify-write so concurrent writers cannot clobber each other.
 * Throws `PersonalConfigError` if the existing `config.json` is invalid so Rerail never clobbers a broken hand-edit.
 */
export function updatePersonalConfig(
  home: string,
  updater: (current: PersonalConfig) => PersonalConfig,
): PersonalConfig {
  return withPersonalConfigLockSync(home, () => {
    const read = readPersonalConfig(home);
    if (!read.ok) throw new PersonalConfigError(read.reason);
    const next = updater(read.config);
    const merged: PersonalConfig = {
      defaultLocation: next.defaultLocation,
      rules: next.rules,
      packs: next.packs,
      ...(read.config.extra !== undefined && next.extra === undefined ? { extra: read.config.extra } : next.extra !== undefined ? { extra: next.extra } : {}),
    };
    writePersonalConfig(home, merged);
    return merged;
  });
}

/**
 * Resolves the repository-relative folders where a personal rule/pack targeting `target` applies in a repository
 * identified by `repositoryKey` and its `aliases`. Returns `undefined` when it does not apply to this repository.
 * Hand-dropped files without a `config.json` entry (`target === undefined`) apply to all repositories (`[""]`).
 */
export function resolvePersonalTargetFolders(
  target: Pick<PersonalRuleConfig, "repositories" | "folders" | "repositoryFolders"> | undefined,
  repositoryKey: RepositoryKey,
  aliases: readonly RepositoryKey[] = [],
): readonly string[] | undefined {
  if (target === undefined) return [""];
  const repositories = target.repositories ?? ["*"];
  if (repositories.length === 0) return undefined;
  const names = [repositoryKey, ...aliases];
  const matchedKeys = names.filter(name => repositories.includes(name));
  const wildcard = repositories.includes("*");
  if (!wildcard && matchedKeys.length === 0) return undefined;

  if (target.repositoryFolders !== undefined) {
    const collected = new Set<string>();
    let foundSpecific = false;
    for (const key of matchedKeys) {
      const folders = target.repositoryFolders[key];
      if (folders !== undefined) {
        foundSpecific = true;
        for (const folder of folders) collected.add(folder);
      }
    }
    if (foundSpecific) return [...collected].sort(compareDeterministicStrings);
  }
  return target.folders ?? [""];
}

/** Whether a personal rule/pack targeting `target` applies to `repositoryKey` (or any of its `aliases`). */
export function personalTargetMatchesRepository(
  target: Pick<PersonalRuleConfig, "repositories"> | undefined,
  repositoryKey: RepositoryKey,
  aliases: readonly RepositoryKey[] = [],
): boolean {
  const repositories = target?.repositories ?? ["*"];
  if (repositories.length === 0) return false;
  if (repositories.includes("*")) return true;
  return repositories.includes(repositoryKey) || aliases.some(alias => repositories.includes(alias));
}
