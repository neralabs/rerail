/**
 * Personal rules and local personal packs under `$RERAIL_HOME`: reads `$RERAIL_HOME/rules/` through the same
 * folder-pack loader as `<repo>/.rerail/rules/` (`worktree-pack.ts`) and local `packs[]` in `$RERAIL_HOME/config.json`
 * through the same pack loader as `.rerail/packs.json` (`packs-file.ts`).
 *
 * Hand-dropped `.rerail` / `.json` files in `$RERAIL_HOME/rules/` without a `config.json` entry apply to all
 * repositories (`"*"`) by default. Results are stamp-cached in bounded maps so unchanged hot-path hook events do
 * zero file reads or parses.
 */
import { createHash } from "node:crypto";
import { lstatSync, mkdirSync, readFileSync, unlinkSync, utimesSync, type Stats } from "node:fs";
import { lstat } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { eq } from "drizzle-orm";
import { personalRulesEnabled } from "../../experimental-features.js";
import { replaceFileSync } from "../../file-replace.js";
import { compareDeterministicStrings, ruleDocumentDigest, stableJsonText } from "../../stable-json.js";
import type { RerailDatabase } from "../../storage/database.js";
import { keepFolderPrivate, keepPrivate } from "../../storage/private-files.js";
import {
  defaultRerailHome,
  PERSONAL_CONFIG_FILE,
  PERSONAL_MIGRATION_STATE_FILE,
  PERSONAL_RULES_FOLDER,
} from "../../storage/rerail-home.js";
import { libraryRules, ruleCatalogIdentities, ruleSettings } from "../../storage/schema.js";
import { rerailRuleFolders, validateLibraryDocument, type RerailEdit } from "../rule-library.js";
import { ruleFilenameSlug } from "../migration/rule-migration.js";
import {
  declaredPackCatalog,
  folderPackId,
  repositoryPackLayout,
  type DeclaredPackDirectory,
  type RepositoryPack,
} from "../packs-file/packs-file.js";
import { declaredPackRuleConfigs } from "../packs-file/pack-config.js";
import { activeCoreVersion } from "../rule-catalog.js";
import {
  entryBudget,
  listRulesFolder,
  readRuleFileText,
  TooManyRuleEntriesError,
  unreadableEntryAt,
  type UnreadableEntry,
} from "../rule-documents.js";
import { libraryRuleDigest } from "../rule-library.js";
import { unreadablePackEntry } from "../rule-packs.js";
import { describePersonalRerail, storedRerailRuleOf, type StoredRerailRule } from "../rerail-rules/created-rerail-rule.js";
import { RERAIL_DOCUMENT_EXTENSION, type RerailDescriber } from "../rerail-rules/rerail-rule.js";
import type {
  PersonalCatalog,
  PersonalPackEntry,
  PersonalRuleEntry,
  RepositoryKey,
  RuleCatalog,
  RuleConfig,
  SkippedRulePack,
} from "../repository-model.js";
import { ruleKindOf, type RuleDocument } from "../rule-store.js";
import {
  fileStamp,
  folderStamps,
  folderStampsAsync,
  readFolderPack,
  ruleFilesIn,
  ruleIdOfText,
  TOO_MANY_ENTRIES_STAMP,
  type FolderPackIdentity,
  type RuleFile,
} from "../worktree-pack.js";
import {
  DEFAULT_PERSONAL_CONFIG,
  personalConfigStampAsync,
  personalConfigStampSync,
  readPersonalConfig,
  updatePersonalConfig,
  withPersonalConfigLockSync,
  type PersonalConfig,
  type PersonalPackConfig,
  type PersonalRuleConfig,
} from "./personal-config.js";

export const PERSONAL_PACK_ID = "personal";
export const PERSONAL_PUBLISHER = "personal";
export const MAX_CACHED_PERSONAL_CATALOGS = 32;

const PERSONAL_IDENTITY: FolderPackIdentity = {
  id: PERSONAL_PACK_ID,
  name: "Personal rules",
  publisher: PERSONAL_PUBLISHER,
  group: "Personal rules",
  covers: `Personal rules in ~/.rerail/${PERSONAL_RULES_FOLDER}.`,
  reason: `has personal rules in ${PERSONAL_RULES_FOLDER}`,
  folder: PERSONAL_RULES_FOLDER,
};

function lstatOrMissing(path: string): Stats | undefined {
  try {
    return lstatSync(path);
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    if (code === "ENOENT" || code === "ENOTDIR") return undefined;
    throw error;
  }
}

export function personalRulesDirectory(home: string = defaultRerailHome()): string {
  return join(home, PERSONAL_RULES_FOLDER);
}

export function personalMigrationStatePath(home: string = defaultRerailHome()): string {
  return join(home, PERSONAL_MIGRATION_STATE_FILE);
}

/** Whether the one-time SQLite -> filesystem personal-rules migration marker is present in `home`. */
export function isPersonalRulesMigrated(home: string = defaultRerailHome()): boolean {
  try {
    return lstatOrMissing(personalMigrationStatePath(home))?.isFile() === true;
  } catch {
    return false;
  }
}

/** Resolves the Rerail home folder for `databasePath`, or `undefined` for an in-memory SQLite database. */
export function personalHomeForDatabase(databasePath: string | undefined): string | undefined {
  if (databasePath === undefined || databasePath === "" || databasePath === ":memory:") return undefined;
  return dirname(resolve(databasePath));
}

function migrationMarkerStampSync(home: string): string {
  try {
    const info = lstatOrMissing(personalMigrationStatePath(home));
    return info === undefined ? "-" : fileStamp(info);
  } catch {
    return "err";
  }
}

async function migrationMarkerStampAsync(home: string): Promise<string> {
  try {
    const info = await lstat(personalMigrationStatePath(home));
    return fileStamp(info);
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    return code === "ENOENT" || code === "ENOTDIR" ? "" : "err";
  }
}

function pathStampSync(path: string): string {
  try {
    return fileStamp(lstatSync(path));
  } catch {
    return "-";
  }
}

function packFolderStampSync(directory: string): string {
  const budget = entryBudget();
  const entries = listRulesFolder(directory, budget);
  if (entries === undefined) return "-";
  const names = entries.map(entry => entry.name).filter(name => name.endsWith(".json") || name.endsWith(".rerail") || name === "rules" || name === "lib");
  return names.flatMap(name => name === "rules" || name === "lib"
    ? [`${name}\0${pathStampSync(join(directory, name))}`, ...folderStamps(join(directory, name), "", budget).map(entry => `${name}/${entry}`)]
    : [`${name}\0${pathStampSync(join(directory, name))}`]).join("\n");
}

function personalPackDirectory(home: string, pack: PersonalPackConfig): string {
  let at = home;
  for (const segment of pack.path.split("/")) {
    at = join(at, segment);
    const info = lstatOrMissing(at);
    if (info === undefined) throw new Error(`${PERSONAL_CONFIG_FILE} lists pack ${pack.path}, which does not exist under ${home}`);
    if (info.isSymbolicLink()) throw new Error(`${PERSONAL_CONFIG_FILE} lists pack ${pack.path}, whose path goes through a symbolic link`);
  }
  if (!lstatSync(at).isDirectory()) throw new Error(`${PERSONAL_CONFIG_FILE} lists pack ${pack.path}, which is not a folder`);
  let found: UnreadableEntry | undefined;
  try {
    const layout = repositoryPackLayout(at);
    const holdsItsRules = layout.kind === "rules" && layout.rules === at;
    found = unreadablePackEntry(at) ?? (holdsItsRules ? unreadableDocumentAt(at) : undefined);
  } catch (error) {
    if (error instanceof TooManyRuleEntriesError) throw new Error(`${PERSONAL_CONFIG_FILE} lists pack ${pack.path}, which ${error.message}`);
    throw error;
  }
  if (found?.problem === "is a symbolic link") throw new Error(`${PERSONAL_CONFIG_FILE} lists pack ${pack.path}, which holds a symbolic link at ${found.entry}`);
  if (found !== undefined) throw new Error(`${PERSONAL_CONFIG_FILE} lists pack ${pack.path}, which holds ${found.entry}, which ${found.problem}`);
  return at;
}

function unreadableDocumentAt(directory: string): UnreadableEntry | undefined {
  const budget = entryBudget();
  const names = (listRulesFolder(directory, budget) ?? []).map(entry => entry.name).filter(name => name.endsWith(".json") || name.endsWith(".rerail") || name === "lib");
  for (const name of names) {
    const found = unreadableEntryAt(directory, name, budget);
    if (found !== undefined) return found;
  }
  return undefined;
}

/**
 * Cheap sync stamp of `$RERAIL_HOME/config.json`, `$RERAIL_HOME/rules/`, and the migration marker.
 * Fast-paths to `""` with minimal `lstat` calls when all three are absent (zero directory reads or JSON parses).
 */
export function personalRulesStampSync(home: string = defaultRerailHome()): string {
  const configStamp = personalConfigStampSync(home);
  const markerStamp = migrationMarkerStampSync(home);
  const directory = personalRulesDirectory(home);
  let rulesInfo: Stats | undefined;
  try {
    rulesInfo = lstatOrMissing(directory);
  } catch {
    rulesInfo = undefined;
  }
  if (configStamp === "" && markerStamp === "-" && rulesInfo === undefined) return "";
  let rulesStamp = "-";
  if (rulesInfo !== undefined) {
    if (!rulesInfo.isDirectory()) {
      rulesStamp = `notdir:${fileStamp(rulesInfo)}`;
    } else {
      try {
        rulesStamp = folderStamps(directory).join("\n");
      } catch (error) {
        if (!(error instanceof TooManyRuleEntriesError)) throw error;
        rulesStamp = TOO_MANY_ENTRIES_STAMP;
      }
    }
  }
  return `${configStamp}\0${markerStamp}\0${rulesStamp}`;
}

/** Non-blocking stamp of `$RERAIL_HOME/config.json`, `$RERAIL_HOME/rules/`, and migration marker for SSE change streams. */
export async function personalRulesStampAsync(home: string = defaultRerailHome()): Promise<string> {
  const [configStamp, markerStamp] = await Promise.all([personalConfigStampAsync(home), migrationMarkerStampAsync(home)]);
  const directory = personalRulesDirectory(home);
  let rulesStamp = "";
  try {
    const info = await lstat(directory);
    if (info.isDirectory()) {
      rulesStamp = (await folderStampsAsync(directory)).join("\n");
    } else {
      rulesStamp = `notdir:${fileStamp(info)}`;
    }
  } catch (error) {
    if (error instanceof TooManyRuleEntriesError) rulesStamp = TOO_MANY_ENTRIES_STAMP;
  }
  if (configStamp === "" && markerStamp === "" && rulesStamp === "") return "";
  return `${configStamp}\0${markerStamp}\0${rulesStamp}`;
}

function includesStampOf(catalog: PersonalCatalog): string {
  const parts: string[] = [];
  for (const entry of catalog.rules.values()) {
    if (entry.document.kind !== "rerail") continue;
    for (const include of entry.document.rule.includes) {
      parts.push(`${include.path}\0${pathStampSync(include.path)}`);
    }
  }
  for (const pack of catalog.packs) {
    const dir = pack.pack.localSource?.path;
    if (dir !== undefined) parts.push(`pack\0${dir}\0${packFolderStampSync(dir)}`);
  }
  return parts.join("\n");
}

interface CachedPersonalCatalog {
  readonly stamp: string;
  readonly includesStamp: string;
  readonly coreVersion: string;
  readonly catalog: PersonalCatalog;
}

const personalCatalogCache = new Map<string, CachedPersonalCatalog>();

function lruGet<K, V>(map: Map<K, V>, key: K): V | undefined {
  const value = map.get(key);
  if (value !== undefined) {
    map.delete(key);
    map.set(key, value);
  }
  return value;
}

function lruSet<K, V>(map: Map<K, V>, key: K, value: V, limit: number): void {
  map.delete(key);
  map.set(key, value);
  while (map.size > limit) {
    const oldest = map.keys().next().value;
    if (oldest === undefined) break;
    map.delete(oldest);
  }
}

export function clearPersonalCatalogCache(home?: string): void {
  if (home === undefined) personalCatalogCache.clear();
  else personalCatalogCache.delete(resolve(home));
}

const EMPTY_INSTALLED_CATALOG: RuleCatalog = {
  documents: new Map(),
  packs: new Map(),
  packOf: new Map(),
  sources: new Map(),
  digest: "empty",
  skipped: [],
  notRun: new Map(),
};

function personalCatalogDigest(
  config: PersonalConfig,
  rules: ReadonlyMap<string, PersonalRuleEntry>,
  packs: readonly PersonalPackEntry[],
  skipped: readonly SkippedRulePack[],
  migrated: boolean,
  configError: string | null,
): string {
  const lines: string[] = [
    `default:${config.defaultLocation}`,
    `migrated:${migrated ? "1" : "0"}`,
    ...(configError === null ? [] : [`config-error:${configError}`]),
    ...[...rules.values()]
      .sort((a, b) => compareDeterministicStrings(a.ruleId, b.ruleId))
      .map(entry => [
        "rule",
        entry.ruleId,
        entry.fileName,
        entry.payloadHash,
        entry.repositories.join(","),
        entry.folders.join(","),
        stableJsonText(entry.repositoryFolders ?? null) ?? "null",
        entry.copiedFromRuleId ?? "",
        entry.changedByAgent ? "agent" : "person",
      ].join("\0")),
    ...packs.map(pack => [
      "pack",
      pack.pack.id,
      pack.pack.rules
        .map(rule => {
          const doc = pack.documents.get(rule.id);
          const hash = doc === undefined ? "missing" : doc.kind === "rerail" ? libraryRuleDigest(doc) : ruleDocumentDigest(doc);
          return `${rule.id}:${hash}`;
        })
        .join(","),
      pack.repositories.join(","),
      pack.folders.join(","),
      stableJsonText(pack.config ?? null) ?? "null",
    ].join("\0")),
    ...skipped.map(entry => `skip\0${entry.path}\0${entry.reason}`),
  ];
  return `sha256:${createHash("sha256").update(lines.join("\n")).digest("hex")}`;
}

function loadPersonalPacks(
  home: string,
  declared: readonly PersonalPackConfig[],
  skipped: SkippedRulePack[],
  coreVersion?: string,
): PersonalPackEntry[] {
  if (declared.length === 0) return [];
  const directories: Array<{ readonly packConfig: PersonalPackConfig; readonly entry: DeclaredPackDirectory }> = [];
  for (const packConfig of declared) {
    try {
      const directory = personalPackDirectory(home, packConfig);
      const repoPack: RepositoryPack = {
        kind: "repository",
        path: packConfig.path,
        ...(packConfig.folders === undefined ? {} : { folders: packConfig.folders }),
        ...(packConfig.config === undefined ? {} : { config: packConfig.config }),
      };
      directories.push({ packConfig, entry: { pack: repoPack, directory, checkoutPath: directory } });
    } catch (error) {
      skipped.push({
        path: join(home, ...packConfig.path.split("/")),
        packageName: null,
        version: null,
        reason: error instanceof Error ? error.message : String(error),
      });
    }
  }
  if (directories.length === 0) return [];
  const loaded = declaredPackCatalog(
    directories.map(item => item.entry),
    { coreVersion: coreVersion ?? activeCoreVersion(home), compile: true },
  );
  skipped.push(...loaded.skipped);
  const result: PersonalPackEntry[] = [];
  const seenIds = new Set<string>();
  for (const { packConfig, entry } of directories) {
    const pack = [...loaded.packs.values()].find(candidate => candidate.localSource?.path === entry.directory);
    if (pack === undefined) continue;
    const id = pack.id === PERSONAL_PACK_ID ? `personal-${folderPackId(packConfig.path)}` : pack.id;
    if (seenIds.has(id)) {
      skipped.push({
        path: entry.directory,
        packageName: null,
        version: null,
        reason: `personal pack id ${id} is already taken by another personal pack`,
      });
      continue;
    }
    let ruleConfigs: Map<string, RuleConfig> | undefined;
    if (packConfig.config !== undefined) {
      try {
        const resolved = declaredPackRuleConfigs(loaded, entry.pack, pack.id, PERSONAL_CONFIG_FILE);
        if (resolved.length > 0) ruleConfigs = new Map(resolved.map(item => [item.ruleId, item.config] as const));
      } catch (error) {
        skipped.push({
          path: entry.directory,
          packageName: null,
          version: null,
          reason: error instanceof Error ? error.message : String(error),
        });
        continue;
      }
    }
    seenIds.add(id);
    const docs = new Map<string, RuleDocument>();
    const sources = new Map<string, unknown>();
    const notRun = new Map<string, string>();
    for (const rule of pack.rules) {
      const doc = loaded.documents.get(rule.id);
      if (doc !== undefined) docs.set(rule.id, doc);
      if (loaded.sources.has(rule.id)) sources.set(rule.id, loaded.sources.get(rule.id));
      if (loaded.notRun.has(rule.id)) notRun.set(rule.id, loaded.notRun.get(rule.id)!);
    }
    result.push({
      pack: { ...pack, id, publisher: PERSONAL_PUBLISHER },
      documents: docs,
      sources,
      notRun,
      repositories: packConfig.repositories ?? ["*"],
      folders: packConfig.folders ?? [""],
      ...(packConfig.config === undefined ? {} : { config: packConfig.config }),
      ...(ruleConfigs === undefined ? {} : { ruleConfigs }),
    });
  }
  return result;
}

/**
 * Loads personal rules from `$RERAIL_HOME/rules/` and `$RERAIL_HOME/config.json` (plus any local personal packs),
 * cached by filesystem stamps so repeated calls on unchanged files perform no reads or parses.
 */
export function loadPersonalCatalog(
  home: string = defaultRerailHome(),
  options: { readonly describe?: RerailDescriber; readonly coreVersion?: string } = {},
): PersonalCatalog {
  const resolvedHome = resolve(home);
  const describe = options.describe ?? describePersonalRerail;
  const stamp = personalRulesStampSync(resolvedHome);
  const hasPacksHint = stamp !== "" && !stamp.startsWith("\0");
  const resolvedCore = hasPacksHint ? (options.coreVersion ?? "") : "";

  if (options.describe === undefined) {
    const cached = lruGet(personalCatalogCache, resolvedHome);
    if (
      cached !== undefined
      && cached.stamp === stamp
      && cached.coreVersion === resolvedCore
      && cached.includesStamp === includesStampOf(cached.catalog)
    ) {
      return cached.catalog;
    }
  }

  const migrated = isPersonalRulesMigrated(resolvedHome);
  if (stamp === "") {
    const empty: PersonalCatalog = {
      home: resolvedHome,
      defaultLocation: "team",
      rules: new Map(),
      packs: [],
      skipped: [],
      digest: personalCatalogDigest(DEFAULT_PERSONAL_CONFIG, new Map(), [], [], false, null),
      migrated: false,
      configError: null,
    };
    if (options.describe === undefined) {
      lruSet(personalCatalogCache, resolvedHome, { stamp, includesStamp: "", coreVersion: resolvedCore, catalog: empty }, MAX_CACHED_PERSONAL_CATALOGS);
    }
    return empty;
  }

  const skipped: SkippedRulePack[] = [];
  const configRead = readPersonalConfig(resolvedHome);
  if (!configRead.ok) {
    // When config.json is invalid, do not load personal rules so a broken repo filter never leaks rules into all repos.
    skipped.push({ path: configRead.path, packageName: null, version: null, reason: configRead.reason });
    const failed: PersonalCatalog = {
      home: resolvedHome,
      defaultLocation: "team",
      rules: new Map(),
      packs: [],
      skipped,
      digest: personalCatalogDigest(DEFAULT_PERSONAL_CONFIG, new Map(), [], skipped, migrated, configRead.reason),
      migrated,
      configError: configRead.reason,
    };
    if (options.describe === undefined) {
      lruSet(personalCatalogCache, resolvedHome, { stamp, includesStamp: "", coreVersion: resolvedCore, catalog: failed }, MAX_CACHED_PERSONAL_CATALOGS);
    }
    return failed;
  }

  const config = configRead.config;
  const directory = personalRulesDirectory(resolvedHome);
  const rulesMap = new Map<string, PersonalRuleEntry>();
  let rulesDirInfo: Stats | undefined;
  try {
    rulesDirInfo = lstatOrMissing(directory);
  } catch (error) {
    skipped.push({
      path: directory,
      packageName: null,
      version: null,
      reason: error instanceof Error ? error.message : String(error),
    });
  }

  if (rulesDirInfo !== undefined) {
    if (!rulesDirInfo.isDirectory()) {
      skipped.push({
        path: directory,
        packageName: null,
        version: null,
        reason: rulesDirInfo.isSymbolicLink() ? "is a symbolic link" : "is not a folder",
      });
    } else {
      let files: readonly RuleFile[] | undefined;
      let tooMany: string | undefined;
      try {
        files = ruleFilesIn(directory);
      } catch (error) {
        if (error instanceof TooManyRuleEntriesError) tooMany = `it ${error.message}`;
        else throw error;
      }
      if (tooMany !== undefined) {
        skipped.push({ path: directory, packageName: null, version: null, reason: tooMany });
      } else if (files !== undefined && files.length > 0) {
        // Reuse the exact worktree folder-pack loader (`allowInstalledIdCollision: true` so pre-existing personal rules
        // sharing a By Rerail id load and win over the pack rule).
        const read = readFolderPack(
          EMPTY_INSTALLED_CATALOG,
          directory,
          files,
          describe,
          PERSONAL_IDENTITY,
          undefined,
          { allowInstalledIdCollision: true },
        );
        skipped.push(...read.skipped);
        for (const [fileName, loaded] of read.loadedOwnFiles) {
          const ruleId = loaded.ruleId;
          const filePath = join(directory, fileName);
          const statInfo = lstatOrMissing(filePath);
          const mtimeMs = Math.round(statInfo?.mtimeMs ?? Date.now());
          const rawBirthMs = Math.round(statInfo?.birthtimeMs ?? mtimeMs);
          const birthtimeMs = rawBirthMs > 0 ? Math.min(rawBirthMs, mtimeMs) : mtimeMs;
          const entryConfig = config.rules[ruleId];
          const document = loaded.document;
          const revision = document.kind === "conversation" ? (entryConfig?.revision ?? 1) : document.rule.revision;
          const payloadHash = document.kind === "rerail" ? libraryRuleDigest(document) : ruleDocumentDigest(document);
          rulesMap.set(ruleId, {
            ruleId,
            document,
            fileName,
            filePath,
            repositories: entryConfig?.repositories ?? ["*"],
            folders: entryConfig?.folders ?? [""],
            ...(entryConfig?.repositoryFolders === undefined ? {} : { repositoryFolders: entryConfig.repositoryFolders }),
            copiedFromRuleId: entryConfig?.copiedFromRuleId ?? null,
            changedByAgent: entryConfig?.changedByAgent === true,
            revision,
            payloadHash,
            createdAt: birthtimeMs,
            updatedAt: mtimeMs,
          });
        }
      }
    }
  }

  const packs = loadPersonalPacks(resolvedHome, config.packs, skipped, options.coreVersion);
  const catalog: PersonalCatalog = {
    home: resolvedHome,
    defaultLocation: config.defaultLocation,
    rules: rulesMap,
    packs,
    skipped,
    digest: personalCatalogDigest(config, rulesMap, packs, skipped, migrated, null),
    migrated,
    configError: null,
  };
  if (options.describe === undefined) {
    lruSet(
      personalCatalogCache,
      resolvedHome,
      { stamp, includesStamp: includesStampOf(catalog), coreVersion: resolvedCore, catalog },
      MAX_CACHED_PERSONAL_CATALOGS,
    );
  }
  return catalog;
}

const composedCatalogs = new WeakMap<RuleCatalog, Map<string, WeakRef<RuleCatalog>>>();

/**
 * Attaches `$RERAIL_HOME` personal rules and packs to `catalog` without mutating `catalog.documents`, so team rules
 * in `<repo>/.rerail/rules/` are never rejected as colliding with personal rules. Deduplicated via weak pools.
 */
export function withPersonalRules(
  catalog: RuleCatalog,
  home: string = defaultRerailHome(),
  options: { readonly describe?: RerailDescriber; readonly coreVersion?: string } = {},
): RuleCatalog {
  if (!personalRulesEnabled()) return catalog;
  const personal = loadPersonalCatalog(home, options);
  const hasContent = personal.rules.size > 0 || personal.packs.length > 0 || personal.skipped.length > 0 || personal.migrated || personal.configError !== null;
  if (!hasContent && catalog.personal === undefined && personal.defaultLocation === "team") {
    return catalog;
  }
  let pool = composedCatalogs.get(catalog);
  if (pool === undefined) {
    pool = new Map();
    composedCatalogs.set(catalog, pool);
  } else if (pool.size > MAX_CACHED_PERSONAL_CATALOGS) {
    for (const [k, ref] of pool) if (ref.deref() === undefined) pool.delete(k);
  }
  const key = `${personal.home}\0${personal.digest}`;
  const existing = pool.get(key)?.deref();
  if (existing !== undefined) return existing;

  const digest = `sha256:${createHash("sha256").update(`${catalog.digest}\0personal\0${personal.digest}`).digest("hex")}`;
  const skipped = personal.skipped.length === 0 ? catalog.skipped : [...catalog.skipped, ...personal.skipped];
  const composed: RuleCatalog = {
    ...catalog,
    digest,
    skipped,
    personal,
  };
  pool.set(key, new WeakRef(composed));
  return composed;
}

/** Finds the filename directly inside `$RERAIL_HOME/rules/` that defines `ruleId`, or `undefined`. */
export function findPersonalRuleFileName(home: string, ruleId: string): string | undefined {
  const directory = personalRulesDirectory(home);
  const files = ruleFilesIn(directory);
  if (files === undefined) return undefined;
  for (const file of files) {
    if (!file.regular) continue;
    try {
      const catalog = loadPersonalCatalog(home);
      const loaded = catalog.rules.get(ruleId);
      if (loaded !== undefined) return loaded.fileName;
      break;
    } catch {
      break;
    }
  }
  // Fall back to scanning raw file ids so a broken file with the same id is still found and overwritten in place.
  for (const file of files) {
    if (!file.regular) continue;
    try {
      const text = readRuleFileTextOrMissing(file.path);
      if (text !== undefined && ruleIdOfText(file.name, text) === ruleId) return file.name;
    } catch {
      // Ignore unreadable files while scanning.
    }
  }
  return undefined;
}

function readRuleFileTextOrMissing(path: string): string | undefined {
  try {
    return readRuleFileText(path);
  } catch {
    return undefined;
  }
}

function ensurePersonalRulesDir(home: string): string {
  const directory = personalRulesDirectory(home);
  const existing = lstatOrMissing(directory);
  if (existing !== undefined) {
    if (existing.isSymbolicLink()) throw new Error(`Refusing to follow symbolic link at ${directory}`);
    if (!existing.isDirectory()) throw new Error(`${directory} exists and is not a folder`);
    keepFolderPrivate(directory);
    return directory;
  }
  const created = mkdirSync(directory, { recursive: true, mode: 0o700 }) !== undefined;
  keepFolderPrivate(directory, { made: created });
  return directory;
}

function choosePersonalFileName(directory: string, ruleId: string, ext: ".json" | ".rerail", existingFileName?: string): string {
  if (existingFileName !== undefined && existingFileName.endsWith(ext)) return existingFileName;
  const slug = ruleFilenameSlug(ruleId);
  for (let suffix = 1; ; suffix += 1) {
    const candidate = suffix === 1 ? `${slug}${ext}` : `${slug}-${suffix}${ext}`;
    if (lstatOrMissing(join(directory, candidate)) === undefined) return candidate;
  }
}

export interface WritePersonalRuleOptions {
  /** Override targeting in `config.json`; omitted keeps existing targeting (or defaults to `["*"]` for new rules). */
  readonly repositories?: readonly string[];
  readonly folders?: readonly string[];
  readonly repositoryFolders?: Readonly<Record<string, readonly string[]>>;
  /** Merge a single repository+folder attachment into the rule's targeting in `config.json`. */
  readonly attachRepository?: { readonly repositoryKey: RepositoryKey; readonly folder: string };
  readonly copiedFromRuleId?: string | null;
  readonly changedByAgent?: boolean;
  readonly revision?: number;
  /** Optional modification timestamp (ms since epoch) to preserve on the written rule file (used by migration/import). */
  readonly mtimeMs?: number;
  /** When `true`, do not touch `config.json` (used by batch migration that writes `config.json` before rule files). */
  readonly skipConfigUpdate?: boolean;
  /**
   * Rule IDs being updated together in one batch (e.g., `importRulesDump`), excluded when checking whether another
   * personal rule shares a helper file so a batch update of a shared helper succeeds cleanly. Callers passing
   * `replacingRuleIds` across a multi-rule batch are responsible for rolling back earlier writes if a later write in
   * the batch fails.
   */
  readonly replacingRuleIds?: ReadonlySet<string>;
  /** @internal Test hook invoked after rule/helper files are written and before finalizing, to exercise rollback. */
  readonly afterFileWrite?: () => void;
}

/**
 * Returns the relative helper paths currently included by `ruleId` in `$RERAIL_HOME/rules/` that are NOT included by any
 * other personal rule (excluding `replacingRuleIds`), so re-saving `ruleId` may update its own helper files in place.
 */
export function editablePersonalHelpers(
  home: string,
  ruleId: string,
  replacingRuleIds?: ReadonlySet<string>,
): ReadonlySet<string> {
  const catalog = loadPersonalCatalog(home);
  const existing = catalog.rules.get(ruleId);
  if (existing === undefined || existing.document.kind !== "rerail") return new Set();
  const otherHelpers = new Set<string>();
  for (const entry of catalog.rules.values()) {
    if (entry.ruleId === ruleId || replacingRuleIds?.has(entry.ruleId) === true || entry.document.kind !== "rerail") continue;
    for (const relPath of Object.keys(storedRerailRuleOf(entry.document.rule).files)) {
      otherHelpers.add(relPath);
    }
  }
  const editable = new Set<string>();
  for (const relPath of Object.keys(storedRerailRuleOf(existing.document.rule).files)) {
    if (!otherHelpers.has(relPath)) editable.add(relPath);
  }
  return editable;
}

/** Detects whether writing `files` into `rulesDir` would overwrite a helper file with different bytes or follow a symlink. */
export function helperConflict(
  rulesDir: string,
  files: Readonly<Record<string, string>>,
  options: { readonly allowOverwrite?: ReadonlySet<string> } = {},
): string | undefined {
  for (const [relPath, content] of Object.entries(files)) {
    const target = join(rulesDir, ...relPath.split("/"));
    const rel = relative(rulesDir, target);
    if (rel === "" || rel.startsWith("..") || rel.startsWith("/") || rel.includes("\\..")) {
      return `helper file ${relPath} escapes ${rulesDir}`;
    }
    const info = lstatOrMissing(target);
    if (info === undefined) continue;
    if (info.isSymbolicLink()) return `helper path ${relPath} is a symbolic link`;
    if (!info.isFile()) return `helper path ${relPath} is not a regular file`;
    if (options.allowOverwrite?.has(relPath) === true) continue;
    const existing = readFileSync(target, "utf8");
    if (existing !== content) return `helper file ${relPath} already exists with different content`;
  }
  return undefined;
}

export interface WrittenPersonalRule {
  readonly ruleId: string;
  readonly fileName: string;
  readonly filePath: string;
  readonly helperPaths: readonly string[];
}

/**
 * Writes a validated rule document (`.json` or `.rerail` with helper files) into `$RERAIL_HOME/rules/` atomically
 * (`0o600`), updating its targeting/metadata in `$RERAIL_HOME/config.json` unless `skipConfigUpdate` is true.
 */
export function writePersonalRuleFile(
  home: string,
  document: RuleDocument,
  options: WritePersonalRuleOptions = {},
): WrittenPersonalRule {
  const resolvedHome = resolve(home);
  const runWrite = (): WrittenPersonalRule => {
    const directory = ensurePersonalRulesDir(resolvedHome);
    const ruleId = document.rule.id;
    const existingName = findPersonalRuleFileName(resolvedHome, ruleId);
    const ext: ".json" | ".rerail" = document.kind === "rerail" ? RERAIL_DOCUMENT_EXTENSION : ".json";
    const fileName = choosePersonalFileName(directory, ruleId, ext, existingName);
    const filePath = join(directory, fileName);
    const existingStat = lstatOrMissing(filePath);
    if (existingStat !== undefined && existingStat.isSymbolicLink()) {
      throw new Error(`Refusing to follow symbolic link at ${filePath}`);
    }

    const storedRerail: StoredRerailRule | undefined = document.kind === "rerail" ? storedRerailRuleOf(document.rule) : undefined;
    if (storedRerail !== undefined) {
      const allowOverwrite = editablePersonalHelpers(resolvedHome, ruleId, options.replacingRuleIds);
      const conflict = helperConflict(directory, storedRerail.files, { allowOverwrite });
      if (conflict !== undefined) throw new Error(conflict);
    }

    // Read any existing rule bytes BEFORE modifying `config.json` so a read error (`EACCES`, Windows sharing lock)
    // fails cleanly without leaving `config.json` mutated.
    const ruleFileExistedBefore = existingStat !== undefined && existingStat.isFile();
    const priorRuleBytes = ruleFileExistedBefore ? readFileSync(filePath, "utf8") : undefined;

    // Commit `config.json` BEFORE writing any new rule file so a partial failure or concurrent reader
    // never sees a repo-scoped or unattached rule file without its entry (which would default to "*").
    let priorConfigEntry: PersonalRuleConfig | undefined;
    let hadPriorConfigEntry = false;
    let configCommitted = false;
    if (!options.skipConfigUpdate) {
      updatePersonalConfig(resolvedHome, current => {
        hadPriorConfigEntry = Object.hasOwn(current.rules, ruleId);
        priorConfigEntry = current.rules[ruleId];
        const nextEntry = buildNextRuleConfig(priorConfigEntry, options, existingName !== undefined);
        const nextRules = { ...current.rules };
        if (isDefaultRuleConfig(nextEntry)) {
          delete nextRules[ruleId];
        } else {
          nextRules[ruleId] = nextEntry;
        }
        return { ...current, rules: nextRules };
      });
      configCommitted = true;
    }

    const helperPaths: string[] = [];
    const createdHelperPaths: string[] = [];
    const priorHelpers = new Map<string, string>();
    let ruleFileWritten = false;
    try {
      if (storedRerail !== undefined) {
        for (const [relPath, content] of Object.entries(storedRerail.files)) {
          const target = join(directory, ...relPath.split("/"));
          const helperDir = dirname(target);
          const targetInfo = lstatOrMissing(target);
          if (targetInfo === undefined) {
            createdHelperPaths.push(target);
          } else if (targetInfo.isFile() && !priorHelpers.has(target)) {
            priorHelpers.set(target, readFileSync(target, "utf8"));
          }
          const madeDir = mkdirSync(helperDir, { recursive: true, mode: 0o700 }) !== undefined;
          keepFolderPrivate(helperDir, { made: madeDir });
          replaceFileSync(target, content, { mode: 0o600 });
          keepPrivate(target);
          helperPaths.push(target);
        }
        replaceFileSync(filePath, storedRerail.source, { mode: 0o600 });
        ruleFileWritten = true;
      } else {
        replaceFileSync(filePath, `${JSON.stringify(document.rule, null, 2)}\n`, { mode: 0o600 });
        ruleFileWritten = true;
      }
      options.afterFileWrite?.();
      keepPrivate(filePath);
      if (options.mtimeMs !== undefined && Number.isFinite(options.mtimeMs) && options.mtimeMs > 0) {
        const at = new Date(options.mtimeMs);
        utimesSync(filePath, at, at);
      }
      if (document.kind === "rerail") {
        try {
          describePersonalRerail([filePath]);
        } catch {
          // Best-effort reading persistence so a fresh daemon does not wait on a background read.
        }
      }

      // If replacing a `.json` rule with a `.rerail` file (or vice versa), remove the superseded file with the old extension.
      if (existingName !== undefined && existingName !== fileName) {
        try {
          unlinkSync(join(directory, existingName));
        } catch {
          // Best-effort cleanup of old extension file.
        }
      }
    } catch (error) {
      const rollbackErrors: string[] = [];
      if (ruleFileWritten) {
        try {
          if (ruleFileExistedBefore && priorRuleBytes !== undefined) {
            replaceFileSync(filePath, priorRuleBytes, { mode: 0o600 });
            keepPrivate(filePath);
          } else {
            unlinkSync(filePath);
          }
        } catch (rollbackError) {
          if ((rollbackError as NodeJS.ErrnoException).code !== "ENOENT") {
            rollbackErrors.push(`restore ${fileName}: ${rollbackError instanceof Error ? rollbackError.message : String(rollbackError)}`);
          }
        }
      }
      for (const createdHelper of createdHelperPaths) {
        try {
          unlinkSync(createdHelper);
        } catch (rollbackError) {
          if ((rollbackError as NodeJS.ErrnoException).code !== "ENOENT") {
            rollbackErrors.push(`remove ${createdHelper}: ${rollbackError instanceof Error ? rollbackError.message : String(rollbackError)}`);
          }
        }
      }
      for (const [helperPath, bytes] of priorHelpers) {
        try {
          replaceFileSync(helperPath, bytes, { mode: 0o600 });
          keepPrivate(helperPath);
        } catch (rollbackError) {
          rollbackErrors.push(`restore ${helperPath}: ${rollbackError instanceof Error ? rollbackError.message : String(rollbackError)}`);
        }
      }
      if (configCommitted) {
        try {
          updatePersonalConfig(resolvedHome, current => {
            const restored = { ...current.rules };
            if (hadPriorConfigEntry && priorConfigEntry !== undefined) restored[ruleId] = priorConfigEntry;
            else delete restored[ruleId];
            return { ...current, rules: restored };
          });
        } catch (rollbackError) {
          rollbackErrors.push(`restore config.json: ${rollbackError instanceof Error ? rollbackError.message : String(rollbackError)}`);
        }
      }
      clearPersonalCatalogCache(resolvedHome);
      if (rollbackErrors.length > 0) {
        const base = error instanceof Error ? error.message : String(error);
        throw new Error(`${base} (rollback failed: ${rollbackErrors.join("; ")})`, { cause: error });
      }
      throw error;
    }

    clearPersonalCatalogCache(resolvedHome);
    return { ruleId, fileName, filePath, helperPaths };
  };
  return options.skipConfigUpdate ? runWrite() : withPersonalConfigLockSync(resolvedHome, runWrite);
}

function isDefaultRuleConfig(entry: PersonalRuleConfig): boolean {
  const repos = entry.repositories;
  const isAllRepos = repos === undefined || (repos.length === 1 && repos[0] === "*");
  const isWholeRepo = entry.folders === undefined || (entry.folders.length === 1 && entry.folders[0] === "");
  const noRepoFolders = entry.repositoryFolders === undefined || Object.keys(entry.repositoryFolders).length === 0;
  return isAllRepos && isWholeRepo && noRepoFolders && entry.copiedFromRuleId === undefined && entry.changedByAgent !== true && (entry.revision === undefined || entry.revision === 1);
}

function buildNextRuleConfig(
  prior: PersonalRuleConfig | undefined,
  options: WritePersonalRuleOptions,
  existingFile = false,
): PersonalRuleConfig {
  let repositories: readonly string[] | undefined = options.repositories ?? prior?.repositories;
  let folders: readonly string[] | undefined = options.folders ?? prior?.folders;
  let repositoryFolders: Record<string, readonly string[]> | undefined = options.repositoryFolders !== undefined
    ? { ...options.repositoryFolders }
    : prior?.repositoryFolders !== undefined
      ? { ...prior.repositoryFolders }
      : undefined;

  if (options.attachRepository !== undefined) {
    const { repositoryKey, folder } = options.attachRepository;
    // An existing hand-dropped rule file without a config.json entry defaults to all repositories ("*").
    if (repositories === undefined && existingFile) {
      repositories = ["*"];
    }
    if (repositories === undefined) {
      repositories = [repositoryKey];
      if (folder !== "") folders = [folder];
    } else if (repositories.includes("*")) {
      // Keep "*" targeting intact; record a per-repo folder override when attaching a specific folder.
      if (folder !== "") {
        repositoryFolders = repositoryFolders ?? {};
        const existingFolders = repositoryFolders[repositoryKey] ?? [];
        const nextFolders = existingFolders.includes(folder) ? [...existingFolders] : [...existingFolders, folder].sort(compareDeterministicStrings);
        repositoryFolders[repositoryKey] = nextFolders;
      }
    } else {
      const nextRepos = repositories.includes(repositoryKey) ? [...repositories] : [...repositories, repositoryKey];
      repositories = nextRepos;
      const existingFolders = repositoryFolders?.[repositoryKey] ?? (prior?.repositories?.includes(repositoryKey) ? (folders ?? [""]) : []);
      const nextFolders = existingFolders.includes(folder) ? [...existingFolders] : [...existingFolders, folder].sort(compareDeterministicStrings);
      if (nextRepos.length === 1) {
        folders = nextFolders.length === 1 && nextFolders[0] === "" ? undefined : nextFolders;
        repositoryFolders = undefined;
      } else {
        repositoryFolders = repositoryFolders ?? {};
        for (const repo of nextRepos) {
          if (repositoryFolders[repo] === undefined) repositoryFolders[repo] = folders ?? [""];
        }
        repositoryFolders[repositoryKey] = nextFolders;
      }
    }
  }

  const copiedFromRuleId = options.copiedFromRuleId === undefined
    ? prior?.copiedFromRuleId
    : options.copiedFromRuleId ?? undefined;
  const changedByAgent = options.changedByAgent === undefined
    ? prior?.changedByAgent
    : options.changedByAgent
      ? true
      : undefined;

  const revision = options.revision !== undefined
    ? options.revision
    : prior?.revision;

  return {
    ...(repositories === undefined ? {} : { repositories }),
    ...(folders === undefined ? {} : { folders }),
    ...(repositoryFolders === undefined || Object.keys(repositoryFolders).length === 0 ? {} : { repositoryFolders }),
    ...(copiedFromRuleId === undefined ? {} : { copiedFromRuleId }),
    ...(changedByAgent === true ? { changedByAgent: true as const } : {}),
    ...(revision !== undefined && revision !== 1 ? { revision } : {}),
  };
}

/** Attaches an existing personal rule to `repositoryKey` at `folder` in `$RERAIL_HOME/config.json`. */
export function attachPersonalRuleInConfig(
  home: string,
  ruleId: string,
  repositoryKey: RepositoryKey,
  folder: string,
): void {
  const resolvedHome = resolve(home);
  updatePersonalConfig(resolvedHome, current => {
    const existingFile = findPersonalRuleFileName(resolvedHome, ruleId) !== undefined;
    const nextEntry = buildNextRuleConfig(current.rules[ruleId], { attachRepository: { repositoryKey, folder } }, existingFile);
    const nextRules = { ...current.rules };
    if (isDefaultRuleConfig(nextEntry)) delete nextRules[ruleId];
    else nextRules[ruleId] = nextEntry;
    return { ...current, rules: nextRules };
  });
  clearPersonalCatalogCache(resolvedHome);
}

/**
 * Detaches a personal rule from `repositoryKey` (at `folder`, or all folders if omitted) in `$RERAIL_HOME/config.json`.
 * Returns `true` if targeting changed.
 */
export function detachPersonalRuleInConfig(
  home: string,
  ruleId: string,
  repositoryKey: RepositoryKey,
  folder?: string,
  aliases: readonly RepositoryKey[] = [],
): boolean {
  const resolvedHome = resolve(home);
  let changed = false;
  updatePersonalConfig(resolvedHome, current => {
    const prior = current.rules[ruleId];
    const repos = prior?.repositories ?? ["*"];
    const matchNames = new Set([repositoryKey, ...aliases]);
    if (repos.includes("*")) {
      // Wildcard rules cannot be detached from a single repo cleanly; remove the rule file or narrow `repositories`.
      return current;
    }
    const matched = repos.filter(repo => matchNames.has(repo));
    if (matched.length === 0) return current;

    const nextRepoFolders: Record<string, readonly string[]> = prior?.repositoryFolders ? { ...prior.repositoryFolders } : {};
    const remainingRepos: string[] = [];
    for (const repo of repos) {
      if (!matchNames.has(repo)) {
        remainingRepos.push(repo);
        continue;
      }
      if (folder === undefined) {
        delete nextRepoFolders[repo];
        changed = true;
        continue;
      }
      const currentFolders = nextRepoFolders[repo] ?? prior?.folders ?? [""];
      const filtered = currentFolders.filter(f => f !== folder);
      if (filtered.length !== currentFolders.length) changed = true;
      if (filtered.length > 0) {
        remainingRepos.push(repo);
        nextRepoFolders[repo] = filtered;
      } else {
        delete nextRepoFolders[repo];
      }
    }
    if (!changed) return current;

    const nextRules = { ...current.rules };
    const nextEntry: PersonalRuleConfig = {
      repositories: remainingRepos,
      ...(remainingRepos.length === 1 && nextRepoFolders[remainingRepos[0]!] !== undefined
        ? { folders: nextRepoFolders[remainingRepos[0]!] }
        : prior?.folders !== undefined && remainingRepos.length > 0
          ? { folders: prior.folders }
          : {}),
      ...(remainingRepos.length > 1 && Object.keys(nextRepoFolders).length > 0 ? { repositoryFolders: nextRepoFolders } : {}),
      ...(prior?.copiedFromRuleId === undefined ? {} : { copiedFromRuleId: prior.copiedFromRuleId }),
      ...(prior?.changedByAgent === true ? { changedByAgent: true as const } : {}),
    };
    nextRules[ruleId] = nextEntry;
    return { ...current, rules: nextRules };
  });
  if (changed) clearPersonalCatalogCache(resolvedHome);
  return changed;
}

/** Deletes a personal rule's file from `$RERAIL_HOME/rules/` and removes its entry from `$RERAIL_HOME/config.json`. */
export function removePersonalRuleFile(home: string, ruleId: string): boolean {
  const resolvedHome = resolve(home);
  const fileName = findPersonalRuleFileName(resolvedHome, ruleId);
  let removed = false;
  if (fileName !== undefined) {
    const filePath = join(personalRulesDirectory(resolvedHome), fileName);
    const info = lstatOrMissing(filePath);
    if (info !== undefined && !info.isSymbolicLink() && info.isFile()) {
      unlinkSync(filePath);
      removed = true;
    }
  }
  const configRead = readPersonalConfig(resolvedHome);
  if (configRead.ok && Object.hasOwn(configRead.config.rules, ruleId)) {
    updatePersonalConfig(resolvedHome, current => {
      const nextRules = { ...current.rules };
      delete nextRules[ruleId];
      return { ...current, rules: nextRules };
    });
    removed = true;
  }
  if (removed) clearPersonalCatalogCache(resolvedHome);
  return removed;
}

export interface CopiedPersonalRule {
  readonly entry: PersonalRuleEntry;
  readonly folders: readonly string[];
}

/**
 * Store an edited By Rerail rule as a personal copy in `$RERAIL_HOME/rules/` + `$RERAIL_HOME/config.json`,
 * switching the original By Rerail rule off at every folder where it is present in `repositoryKey`.
 */
export function copyRerailRuleToPersonal(
  db: RerailDatabase,
  home: string,
  ruleCatalog: RuleCatalog,
  repositoryKey: RepositoryKey,
  sourceId: string,
  edited: unknown,
  options: { readonly id?: string; readonly now?: number; readonly changedByAgent?: boolean } = {},
): CopiedPersonalRule {
  const original = ruleCatalog.documents.get(sourceId);
  if (original === undefined) throw new Error(`${sourceId} is not a By Rerail rule`);

  const resolvedHome = resolve(home);
  const personal = loadPersonalCatalog(resolvedHome);
  const taken = (candidate: string): boolean =>
    ruleCatalog.documents.has(candidate)
    || personal.rules.has(candidate)
    || (!personal.migrated && (
      db.select({ id: libraryRules.ruleId }).from(libraryRules).where(eq(libraryRules.ruleId, candidate)).get() !== undefined
      || db.select({ id: ruleCatalogIdentities.ruleId }).from(ruleCatalogIdentities).where(eq(ruleCatalogIdentities.ruleId, candidate)).get() !== undefined
    ));

  let copyId = options.id;
  if (copyId === undefined) {
    copyId = `${sourceId}-copy`;
    for (let suffix = 2; taken(copyId); suffix += 1) copyId = `${sourceId}-copy-${suffix}`;
  }

  const kind = ruleKindOf(original);
  let document: RuleDocument;
  if (typeof edited === "function") {
    if (kind !== "code") throw new Error(`${original.rule.id} is a ${kind} rule, and a rule written in .rerail is a code rule`);
    document = (edited as RerailEdit)(copyId);
  } else {
    if (original.kind === "rerail") throw new Error(`${original.rule.id} is written in .rerail: save your copy of its file with rerail rules add <file>.rerail`);
    if (typeof edited !== "object" || edited === null) throw new Error("the edited rule must be an object");
    document = validateLibraryDocument({ ...edited, id: copyId }, kind);
  }

  const folders = rerailRuleFolders(db, ruleCatalog, repositoryKey, sourceId);
  const now = options.now ?? Date.now();
  const targetFolders = folders.length > 0 ? folders : undefined;
  writePersonalRuleFile(resolvedHome, document, {
    repositories: folders.length > 0 ? [repositoryKey] : [],
    ...(targetFolders === undefined ? {} : { folders: targetFolders }),
    copiedFromRuleId: sourceId,
    ...(options.changedByAgent === true ? { changedByAgent: true } : {}),
  });

  if (folders.length > 0) {
    db.transaction(tx => {
      for (const folder of folders) {
        tx.insert(ruleSettings)
          .values({ ownerKind: "repository", ownerId: repositoryKey, folder, targetKind: "rule", targetId: sourceId, on: false, mode: null, origin: null, updatedAt: now })
          .onConflictDoUpdate({
            target: [ruleSettings.ownerKind, ruleSettings.ownerId, ruleSettings.folder, ruleSettings.targetKind, ruleSettings.targetId],
            set: { on: false, origin: null, updatedAt: now },
          })
          .run();
      }
    }, { behavior: "immediate" });
  }

  const reloaded = loadPersonalCatalog(resolvedHome).rules.get(copyId);
  if (reloaded === undefined) throw new Error(`personal rule copy ${copyId} could not be read back from ${personalRulesDirectory(resolvedHome)}`);
  return { entry: reloaded, folders };
}
