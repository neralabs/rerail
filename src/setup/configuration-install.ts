/**
 * `rerail config install` (Decision 0807): installs exactly what a repository's configuration resolves to
 * (`resolveConfiguration`) into one folder: core through `NpmPackageRegistry.installVersion`, the install `rerail
 * update` runs (this machine's engine package held to the integrity core pins, the registry signatures checked), into
 * `<prefix>/core`; the published packs through `npmPackStore` into `<prefix>/packs`. No install script runs. Core is
 * staged beside its folder, verified, and swapped transactionally with a durable `.core-swap.json` record and backup
 * so an activation failure or interruption never discards both the working install and the staged replacement. Existing
 * same-version installs are verified for required components (`.bin/rerail`, CLI entrypoint, native engine package and
 * addon, pack manifests and rule documents) and repaired or explicitly refused when damaged. The packs lock of
 * `<prefix>` holds the whole install, so two runs into one folder take turns.
 */
import { createHash, randomUUID } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, join } from "node:path";
import { installedPackageName, installedPackDirectories, installedPacksPrefix } from "../engine/catalog/rule-catalog.js";
import { readRuleFileText } from "../engine/catalog/rule-documents.js";
import { listedDocumentPaths, rulePackFileSchema, unreadablePackEntry } from "../engine/catalog/rule-packs.js";
import type { ConfigurationProblem } from "../engine/catalog/repository-rules/tree-configuration.js";
import { removeScratch, removeWithRetry, renameWithRetry, replaceFile, type RemoveOptions, type RenameOptions } from "../engine/file-replace.js";
import { nativeEnginePackageName, nativePlatformSuffix, noEngineForSystem } from "../engine/native/native.js";
import { ENTRY_POINTS, RERAIL_PACKAGE_NAME } from "../engine/package-root.js";
import { CONFIG_INSTALLS_DIR } from "../engine/storage/rerail-home.js";
import type { Progress } from "../runtime/progress.js";
import type { Resolution } from "./configuration-resolution.js";
import { withPacksLock } from "./packs-lock.js";
import { fetchProblemReason, packSpec, type PackStore } from "./rule-pack-store.js";
import type { PackageRegistry } from "./updater.js";

/** The schema id of `rerail config install --json`'s document. */
export const INSTALL_SCHEMA = "rerail.install/1";

/** `rerail config install --json`'s document. */
export interface InstallDocument {
  readonly schema: typeof INSTALL_SCHEMA;
  /** The folder installed into; null when nothing was resolved to install. */
  readonly prefix: string | null;
  /** The installed core's `rerail`; null when the install did not succeed. */
  readonly bin: string | null;
  /** The npm prefix the published packs were installed into: `<prefix>/packs`. */
  readonly packsPrefix: string | null;
  readonly resolve: Resolution;
  /** The resolution's problems, then the install's. */
  readonly problems: readonly ConfigurationProblem[];
}

/** Optional seams for platform checks and fault injection at the activation boundary. */
export interface InstallResolutionOptions {
  readonly platform?: NodeJS.Platform;
  readonly architecture?: string;
  readonly musl?: boolean;
  readonly rename?: (from: string, to: string) => Promise<void>;
}

/** The folder in an install's prefix that holds core: an npm prefix of its own. */
const CORE_FOLDER = "core";

/** Durable transaction record written before swapping `<prefix>/core`, removed once the swap settles. */
export const CORE_SWAP_FILE = ".core-swap.json";

interface CoreSwapRecord {
  readonly version: string;
  readonly staging: string;
  readonly backup: string;
}

/**
 * How long a run waits for another run into the same prefix: one may be installing core, which npm may take up to 20
 * minutes to download (`NPM_INSTALL_TIMEOUT_MS`), and the packs after it.
 */
const INSTALL_LOCK_WAIT_MS = 25 * 60_000;

/** Whether `name`, in an install's prefix, is a core staging folder: a run's that failed or was killed, once none is running. */
const isCoreStaging = (name: string): boolean => name.startsWith(`.${CORE_FOLDER}.`) && name.endsWith(".staging");

/** Whether `name`, in an install's prefix, is a previous core folder moved aside during replacement. */
const isCoreBackup = (name: string): boolean => name.startsWith(`.${CORE_FOLDER}.`) && name.endsWith(".previous");

/** Whether `name` is a plain entry name inside `<prefix>` (no separators or traversal). */
const isSafeEntryName = (name: unknown): name is string =>
  typeof name === "string" && name !== "" && !name.includes("/") && !name.includes("\\") && name !== "." && name !== "..";

/**
 * Where `rerail config install` installs for the repository at `root` without `--prefix`: a folder of the Rerail home's
 * own for that repository, so two repositories never undo each other's packs.
 */
export const defaultInstallPrefix = (home: string, root: string): string =>
  join(home, CONFIG_INSTALLS_DIR, createHash("sha256").update(root).digest("hex").slice(0, 16));

/** The `rerail` npm links for the core installed in `prefix`. */
export const installedBin = (prefix: string, platform: NodeJS.Platform = process.platform): string =>
  join(prefix, CORE_FOLDER, "node_modules", ".bin", platform === "win32" ? "rerail.cmd" : "rerail");

function isRegularFile(path: string): boolean {
  try {
    return statSync(path).isFile();
  } catch {
    return false;
  }
}

function readJsonObject(path: string): Record<string, unknown> | undefined {
  try {
    const parsed = JSON.parse(readFileSync(path, "utf8")) as unknown;
    return typeof parsed === "object" && parsed !== null && !Array.isArray(parsed) ? parsed as Record<string, unknown> : undefined;
  } catch {
    return undefined;
  }
}

function readCoreVersion(coreDir: string): string | undefined {
  const manifest = readJsonObject(join(coreDir, "node_modules", ...RERAIL_PACKAGE_NAME.split("/"), "package.json"));
  return manifest?.name === RERAIL_PACKAGE_NAME && typeof manifest.version === "string" ? manifest.version : undefined;
}

/**
 * Why the core installed at `coreDir` is unusable for `version`, or undefined when its package manifest, CLI
 * entrypoint, `.bin/rerail` shim, and native engine package + addon are all present at `version`.
 */
export function coreInstallProblem(coreDir: string, version: string, options: InstallResolutionOptions = {}): string | undefined {
  const platform = options.platform ?? process.platform;
  const architecture = options.architecture ?? process.arch;
  const packageRoot = join(coreDir, "node_modules", ...RERAIL_PACKAGE_NAME.split("/"));
  const manifest = readJsonObject(join(packageRoot, "package.json"));
  if (manifest === undefined || manifest.name !== RERAIL_PACKAGE_NAME || manifest.version !== version) {
    const found = typeof manifest?.version === "string" ? manifest.version : undefined;
    return found === undefined
      ? `missing or unreadable ${RERAIL_PACKAGE_NAME}/package.json`
      : `${RERAIL_PACKAGE_NAME} is version ${found}, expected ${version}`;
  }
  const cliPath = join(packageRoot, ...ENTRY_POINTS.cli.split("/"));
  if (!isRegularFile(cliPath)) return `missing CLI entrypoint ${ENTRY_POINTS.cli}`;
  const binName = platform === "win32" ? "rerail.cmd" : "rerail";
  const binPath = join(coreDir, "node_modules", ".bin", binName);
  if (!isRegularFile(binPath)) return `missing executable .bin/${binName}`;
  const unsupported = noEngineForSystem(platform, architecture, options.musl);
  if (unsupported !== undefined) return unsupported;
  const enginePkg = nativeEnginePackageName(platform, architecture);
  const engineFile = `rerail_engine.${nativePlatformSuffix(platform, architecture)}.node`;
  const engineFolders = [
    join(packageRoot, "node_modules", ...enginePkg.split("/")),
    join(coreDir, "node_modules", ...enginePkg.split("/")),
  ];
  const engineFolder = engineFolders.find(folder => existsSync(join(folder, "package.json")));
  if (engineFolder === undefined) return `missing native engine package ${enginePkg}@${version}`;
  const engineManifest = readJsonObject(join(engineFolder, "package.json"));
  if (engineManifest === undefined || engineManifest.name !== enginePkg || engineManifest.version !== version) {
    const found = typeof engineManifest?.version === "string" ? engineManifest.version : undefined;
    return `native engine package ${enginePkg} is ${found ?? "unreadable"}, expected ${version}`;
  }
  if (!isRegularFile(join(engineFolder, engineFile))) return `missing native engine addon ${enginePkg}/${engineFile}`;
  return undefined;
}

/**
 * Why the installed pack `pack` in `<prefix>/packs` is unusable at `pack.version`, or undefined when it is recorded
 * in `<prefix>/packs/package.json`, its `package.json` matches name and version, its files are regular files inside
 * the pack folder, `pack.json` validates, and every rule document `pack.json` lists exists and is readable.
 */
export function packInstallProblem(
  prefix: string,
  pack: { readonly id: string; readonly packageName: string; readonly version: string },
): string | undefined {
  const packsPrefix = installedPacksPrefix(prefix);
  const recorded = readJsonObject(join(packsPrefix, "package.json"));
  const deps = typeof recorded?.dependencies === "object" && recorded.dependencies !== null ? recorded.dependencies as Record<string, unknown> : undefined;
  if (deps === undefined || typeof deps[pack.packageName] !== "string") {
    return `not recorded in ${join(packsPrefix, "package.json")}`;
  }
  const packDir = join(packsPrefix, "node_modules", ...pack.packageName.split("/"));
  const manifest = readJsonObject(join(packDir, "package.json"));
  if (manifest === undefined || manifest.name !== pack.packageName || manifest.version !== pack.version) {
    const found = typeof manifest?.version === "string" ? manifest.version : undefined;
    return found === undefined
      ? `missing or unreadable ${pack.packageName}/package.json`
      : `${pack.packageName} is version ${found}, expected ${pack.version}`;
  }
  try {
    const unreadable = unreadablePackEntry(packDir);
    if (unreadable !== undefined) return `${unreadable.entry} ${unreadable.problem}`;
  } catch (error) {
    return reason(error);
  }
  const packJsonPath = join(packDir, "pack.json");
  if (!isRegularFile(packJsonPath)) return "missing pack.json";
  let packJson: unknown;
  try {
    packJson = JSON.parse(readRuleFileText(packJsonPath)) as unknown;
  } catch (error) {
    return `pack.json could not be read: ${reason(error)}`;
  }
  const parsed = rulePackFileSchema.safeParse(packJson);
  if (!parsed.success) {
    const issue = parsed.error.issues[0];
    return `pack.json ${issue?.path.join(".") ?? ""} ${issue?.message ?? "is invalid"}`.replace(/\s+/gu, " ");
  }
  if (parsed.data.id !== pack.id) return `pack.json id is ${parsed.data.id}, expected ${pack.id}`;
  for (const rule of parsed.data.rules) {
    for (const document of listedDocumentPaths(rule)) {
      const docPath = join(packDir, ...document.split("/"));
      if (!isRegularFile(docPath)) return `missing pack document ${document}`;
      try {
        const text = readRuleFileText(docPath);
        if (document.endsWith(".json")) JSON.parse(text);
      } catch (error) {
        return `unreadable pack document ${document}: ${reason(error)}`;
      }
    }
  }
  return undefined;
}

function readSwapRecord(prefix: string): CoreSwapRecord | undefined {
  const raw = readJsonObject(join(prefix, CORE_SWAP_FILE));
  if (raw === undefined) return undefined;
  if (typeof raw.version !== "string"
    || !isSafeEntryName(raw.staging) || !isCoreStaging(raw.staging)
    || !isSafeEntryName(raw.backup) || !isCoreBackup(raw.backup)) return undefined;
  return { version: raw.version, staging: raw.staging, backup: raw.backup };
}

function renameOptionsOf(options: InstallResolutionOptions): RenameOptions {
  return {
    ...(options.platform === undefined ? {} : { platform: options.platform }),
    ...(options.rename === undefined ? {} : { rename: options.rename }),
  };
}

function removeOptionsOf(options: InstallResolutionOptions): RemoveOptions {
  return options.platform === undefined ? {} : { platform: options.platform };
}

/**
 * Finishes or rolls back an interrupted core swap in `prefix` before checking or replacing `<prefix>/core`. Held under
 * the prefix lock, so no other install runs concurrently. Never discards both installs: if `<prefix>/core` is missing,
 * activation completes from the staged folder (or restores the backup when `desiredVersion` matches the backup or
 * staging is absent/incomplete), and leftovers are cleaned up only once `<prefix>/core` is settled.
 */
async function recoverCoreSwap(prefix: string, desiredVersion: string, options: InstallResolutionOptions = {}): Promise<void> {
  const corePath = join(prefix, CORE_FOLDER);
  const swapPath = join(prefix, CORE_SWAP_FILE);
  const renameOptions = renameOptionsOf(options);
  const swap = readSwapRecord(prefix);
  if (swap !== undefined) {
    const stagingPath = join(prefix, swap.staging);
    const backupPath = join(prefix, swap.backup);
    if (!existsSync(corePath)) {
      const stagingReady = existsSync(stagingPath) && coreInstallProblem(stagingPath, swap.version, options) === undefined;
      const backupExists = existsSync(backupPath);
      const backupMatchesDesired = backupExists && coreInstallProblem(backupPath, desiredVersion, options) === undefined;
      if (backupMatchesDesired && swap.version !== desiredVersion) {
        await renameWithRetry(backupPath, corePath, renameOptions);
      } else if (stagingReady) {
        await renameWithRetry(stagingPath, corePath, renameOptions);
      } else if (backupExists) {
        await renameWithRetry(backupPath, corePath, renameOptions);
      } else if (existsSync(stagingPath)) {
        await renameWithRetry(stagingPath, corePath, renameOptions);
      }
    }
    await removeScratch(swapPath);
    await removeScratch(stagingPath);
    await removeScratch(backupPath);
  } else {
    if (!existsSync(corePath)) {
      const backups = readdirSync(prefix).filter(isCoreBackup);
      let newest: { path: string; mtimeMs: number } | undefined;
      for (const name of backups) {
        const path = join(prefix, name);
        try {
          const mtimeMs = statSync(path).mtimeMs;
          if (newest === undefined || mtimeMs > newest.mtimeMs) newest = { path, mtimeMs };
        } catch {
          // Skip unreadable entry.
        }
      }
      if (newest !== undefined) await renameWithRetry(newest.path, corePath, renameOptions);
    }
    await removeScratch(swapPath);
  }
  const leftovers = readdirSync(prefix).filter(name => isCoreStaging(name) || isCoreBackup(name));
  await Promise.all(leftovers.map(async name => await removeScratch(join(prefix, name))));
}

/**
 * Core `version` into `<prefix>/core`: installed and verified in a staging folder beside it, then swapped in
 * transactionally via `.core-swap.json` and a `.previous` backup of any existing core. A rename failure restores the
 * previous core; if rollback also fails, the transaction record, staging, and backup stay on disk for recovery on the
 * next invocation.
 */
async function installCore(
  core: PackageRegistry,
  version: string,
  prefix: string,
  progress: Progress,
  options: InstallResolutionOptions = {},
): Promise<void> {
  const corePath = join(prefix, CORE_FOLDER);
  const swapPath = join(prefix, CORE_SWAP_FILE);
  const renameOptions = renameOptionsOf(options);
  const staging = join(prefix, `.${CORE_FOLDER}.${randomUUID()}.staging`);
  const backup = join(prefix, `.${CORE_FOLDER}.${randomUUID()}.previous`);
  try {
    await core.installVersion(version, staging, progress);
    const problem = coreInstallProblem(staging, version, options);
    if (problem !== undefined) throw new Error(`staged ${RERAIL_PACKAGE_NAME}@${version} is incomplete (${problem})`);
  } catch (error) {
    await removeScratch(staging);
    throw error;
  }
  const record: CoreSwapRecord = { version, staging: basename(staging), backup: basename(backup) };
  try {
    await replaceFile(swapPath, `${JSON.stringify(record)}\n`, { mode: 0o600, ...(options.platform === undefined ? {} : { platform: options.platform }) });
  } catch (error) {
    await removeScratch(staging);
    throw error;
  }
  const hadCore = existsSync(corePath);
  let movedAside = false;
  try {
    if (hadCore) {
      await renameWithRetry(corePath, backup, renameOptions);
      movedAside = true;
    }
    await renameWithRetry(staging, corePath, renameOptions);
  } catch (error) {
    if (movedAside && !existsSync(corePath) && existsSync(backup)) {
      try {
        await renameWithRetry(backup, corePath, renameOptions);
      } catch (rollbackError) {
        throw new Error(
          `${reason(error)}; rollback of previous core also failed (${reason(rollbackError)}). Recovery state was preserved in ${prefix} for the next install.`,
          { cause: error },
        );
      }
    }
    if (existsSync(corePath) || !movedAside) {
      await removeScratch(swapPath);
      await removeScratch(staging);
    }
    throw error;
  }
  await removeScratch(swapPath);
  if (movedAside) await removeScratch(backup);
}

const reason = (error: unknown): string => error instanceof Error ? error.message : String(error);

/**
 * Installs `resolution` into `prefix`: core, unless that version is already there and passes integrity checks, and each
 * published pack into `<prefix>/packs` unless it is already there at its version and complete, removing the packs there
 * it no longer lists. `storeOf` gives the pack store for a Rerail home (`npmPackStore`), here `prefix`. A resolution
 * with problems installs nothing.
 */
export async function installResolution(
  resolution: Resolution,
  prefix: string,
  core: PackageRegistry,
  storeOf: (home: string) => PackStore,
  progress: Progress,
  options: InstallResolutionOptions = {},
): Promise<InstallDocument> {
  const version = resolution.core.version;
  const document = (installed: boolean, problems: readonly ConfigurationProblem[]): InstallDocument => ({
    schema: INSTALL_SCHEMA,
    prefix: version === null ? null : prefix,
    bin: installed ? installedBin(prefix, options.platform) : null,
    packsPrefix: version === null ? null : installedPacksPrefix(prefix),
    resolve: resolution,
    problems,
  });
  if (version === null || resolution.problems.length > 0) return document(false, resolution.problems);
  const notInstalled = (error: unknown): InstallDocument =>
    document(false, [{ file: "", message: `${RERAIL_PACKAGE_NAME}@${version} was not installed into ${prefix}: ${reason(error)}` }]);
  const installLocked = async (): Promise<InstallDocument> => {
    const corePath = join(prefix, CORE_FOLDER);
    try {
      await recoverCoreSwap(prefix, version, options);
    } catch (error) {
      return notInstalled(error);
    }
    const existingCoreProblem = existsSync(corePath) ? coreInstallProblem(corePath, version, options) : undefined;
    if (!existsSync(corePath) || existingCoreProblem !== undefined) {
      try {
        await installCore(core, version, prefix, progress, options);
      } catch (error) {
        const sameVersionDamage = existingCoreProblem !== undefined && readCoreVersion(corePath) === version
          ? `existing install was incomplete (${existingCoreProblem}) and could not be repaired: `
          : "";
        return document(false, [{ file: "", message: `${RERAIL_PACKAGE_NAME}@${version} was not installed into ${prefix}: ${sameVersionDamage}${reason(error)}` }]);
      }
    }
    const packs = resolution.packs.map(pack => ({ ...pack, version: pack.version! }));
    const listed = new Set(packs.map(pack => pack.packageName));
    let store: PackStore;
    let stale: string[];
    let missing: typeof packs;
    const damagedReasons = new Map<string, string>();
    try {
      store = storeOf(prefix);
      stale = installedPackDirectories(prefix).map(installedPackageName).filter(name => !listed.has(name));
      missing = [];
      for (const pack of packs) {
        const problem = packInstallProblem(prefix, pack);
        if (problem !== undefined) {
          missing.push(pack);
          if (existsSync(join(installedPacksPrefix(prefix), "node_modules", ...pack.packageName.split("/")))) {
            damagedReasons.set(pack.packageName, problem);
          }
        }
      }
    } catch (error) {
      return document(false, [{ file: "", message: `The packs in ${installedPacksPrefix(prefix)} could not be read: ${reason(error)}` }]);
    }
    const problems: ConfigurationProblem[] = [];
    if (stale.length > 0) {
      try {
        await progress.step(`Removing ${stale.join(", ")}`, async () => await store.remove(stale));
      } catch (error) {
        problems.push({ file: "", message: `${stale.join(", ")} ${stale.length === 1 ? "was" : "were"} not removed from ${installedPacksPrefix(prefix)}: ${reason(error)}` });
      }
    }
    if (missing.length > 0) {
      try {
        for (const name of damagedReasons.keys()) {
          await removeWithRetry(join(installedPacksPrefix(prefix), "node_modules", ...name.split("/")), removeOptionsOf(options));
        }
        await progress.step(`Installing ${missing.map(packSpec).join(", ")}`, async () => await store.install(missing.map(packSpec)));
      } catch (error) {
        const named = missing.map(packSpec).join(", ");
        const damageNote = damagedReasons.size === 0
          ? ""
          : ` (repair needed: ${[...damagedReasons.entries()].map(([name, why]) => `${name}: ${why}`).join("; ")})`;
        problems.push({ file: "", message: `${named} ${missing.length === 1 ? "was" : "were"} not installed into ${installedPacksPrefix(prefix)}: ${fetchProblemReason(named, error)}${damageNote}` });
      }
    }
    if (problems.length === 0) {
      for (const pack of packs) {
        const problem = packInstallProblem(prefix, pack);
        if (problem !== undefined) {
          problems.push({ file: "", message: `${packSpec(pack)} in ${installedPacksPrefix(prefix)} is incomplete: ${problem}` });
        }
      }
    }
    return document(problems.length === 0, problems);
  };
  try {
    mkdirSync(prefix, { recursive: true, mode: 0o700 });
    return await withPacksLock(prefix, installLocked, { waitMs: INSTALL_LOCK_WAIT_MS });
  } catch (error) {
    return document(false, [{ file: "", message: `Nothing was installed into ${prefix}: the folder, or its install lock, could not be taken: ${reason(error)}` }]);
  }
}
