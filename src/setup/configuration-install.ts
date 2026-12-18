/**
 * `rerail config install` (Decision 0807): installs exactly what a repository's configuration resolves to
 * (`resolveConfiguration`) into one folder: core through `NpmPackageRegistry.installVersion`, the install `rerail
 * update` runs (this machine's engine package held to the integrity core pins, the registry signatures checked), into
 * `<prefix>/core`; the published packs through `npmPackStore` into `<prefix>/packs`. No install script runs. Core is
 * staged beside its folder and moved in only once its install and its checks pass, so a failed one is never taken for
 * an installed one. What is there already at the resolved version is kept, so a run with nothing changed installs
 * nothing. The packs lock of `<prefix>` holds the whole install, so two runs into one folder take turns.
 */
import { createHash, randomUUID } from "node:crypto";
import { mkdirSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { installedPackageName, installedPackDirectories, installedPacksPrefix } from "../engine/catalog/rule-catalog.js";
import type { ConfigurationProblem } from "../engine/catalog/repository-rules/tree-configuration.js";
import { removeScratch, removeWithRetry, renameWithRetry } from "../engine/file-replace.js";
import { RERAIL_PACKAGE_NAME } from "../engine/package-root.js";
import { CONFIG_INSTALLS_DIR } from "../engine/storage/rerail-home.js";
import type { Progress } from "../runtime/progress.js";
import type { Resolution } from "./configuration-resolution.js";
import { withPacksLock } from "./packs-lock.js";
import { fetchProblemReason, installedPackVersion, packSpec, type PackStore } from "./rule-pack-store.js";
import type { PackageRegistry } from "./updater.js";

/** The schema id of `rerail config install --json`'s document. */
export const INSTALL_SCHEMA = "rerail.install/1";

/** `rerail config install --json`'s document. */
export interface InstallDocument {
  readonly schema: typeof INSTALL_SCHEMA;
  /** The folder installed into; null when nothing was resolved to install. */
  readonly prefix: string | null;
  /** The installed core's `rerail`; null when it was not installed. */
  readonly bin: string | null;
  /** The npm prefix the published packs were installed into: `<prefix>/packs`. */
  readonly packsPrefix: string | null;
  readonly resolve: Resolution;
  /** The resolution's problems, then the install's. */
  readonly problems: readonly ConfigurationProblem[];
}

/** The folder in an install's prefix that holds core: an npm prefix of its own. */
const CORE_FOLDER = "core";

/**
 * How long a run waits for another run into the same prefix: one may be installing core, which npm may take up to 20
 * minutes to download (`NPM_INSTALL_TIMEOUT_MS`), and the packs after it.
 */
const INSTALL_LOCK_WAIT_MS = 25 * 60_000;

/** Whether `name`, in an install's prefix, is a core staging folder: a run's that failed or was killed, once none is running. */
const isCoreStaging = (name: string): boolean => name.startsWith(`.${CORE_FOLDER}.`) && name.endsWith(".staging");

/**
 * Where `rerail config install` installs for the repository at `root` without `--prefix`: a folder of the Rerail home's
 * own for that repository, so two repositories never undo each other's packs.
 */
export const defaultInstallPrefix = (home: string, root: string): string =>
  join(home, CONFIG_INSTALLS_DIR, createHash("sha256").update(root).digest("hex").slice(0, 16));

/** The `rerail` npm links for the core installed in `prefix`. */
export const installedBin = (prefix: string, platform: NodeJS.Platform = process.platform): string =>
  join(prefix, CORE_FOLDER, "node_modules", ".bin", platform === "win32" ? "rerail.cmd" : "rerail");

/** The version of core installed in `prefix`; undefined when none is. */
function installedCoreVersion(prefix: string): string | undefined {
  try {
    const manifest = JSON.parse(readFileSync(join(prefix, CORE_FOLDER, "node_modules", ...RERAIL_PACKAGE_NAME.split("/"), "package.json"), "utf8")) as { version?: unknown };
    return typeof manifest.version === "string" ? manifest.version : undefined;
  } catch {
    return undefined;
  }
}

/**
 * Core `version` into `<prefix>/core`: installed into a staging folder beside it, which replaces the folder only once
 * `installVersion` and its checks pass, and is removed whatever fails.
 */
async function installCore(core: PackageRegistry, version: string, prefix: string, progress: Progress): Promise<void> {
  // The lock is held: a staging folder here is one a run left that failed or was killed.
  await Promise.all(readdirSync(prefix).filter(isCoreStaging).map(async name => await removeScratch(join(prefix, name))));
  const staging = join(prefix, `.${CORE_FOLDER}.${randomUUID()}.staging`);
  try {
    await core.installVersion(version, staging, progress);
    await removeWithRetry(join(prefix, CORE_FOLDER));
    await renameWithRetry(staging, join(prefix, CORE_FOLDER));
  } finally {
    await removeScratch(staging);
  }
}

const reason = (error: unknown): string => error instanceof Error ? error.message : String(error);

/**
 * Installs `resolution` into `prefix`: core, unless that version is there, and each published pack into
 * `<prefix>/packs` unless it is there at its version, removing the packs there it no longer lists. `storeOf` gives the
 * pack store for a Rerail home (`npmPackStore`), here `prefix`. A resolution with problems installs nothing.
 */
export async function installResolution(
  resolution: Resolution, prefix: string, core: PackageRegistry, storeOf: (home: string) => PackStore, progress: Progress,
): Promise<InstallDocument> {
  const version = resolution.core.version;
  const document = (installed: boolean, problems: readonly ConfigurationProblem[]): InstallDocument => ({
    schema: INSTALL_SCHEMA,
    prefix: version === null ? null : prefix,
    bin: installed ? installedBin(prefix) : null,
    packsPrefix: version === null ? null : installedPacksPrefix(prefix),
    resolve: resolution,
    problems,
  });
  if (version === null || resolution.problems.length > 0) return document(false, resolution.problems);
  const notInstalled = (error: unknown): InstallDocument =>
    document(false, [{ file: "", message: `${RERAIL_PACKAGE_NAME}@${version} was not installed into ${prefix}: ${reason(error)}` }]);
  const installLocked = async (): Promise<InstallDocument> => {
    try {
      if (installedCoreVersion(prefix) !== version) await installCore(core, version, prefix, progress);
    } catch (error) {
      return notInstalled(error);
    }
    const packs = resolution.packs.map(pack => ({ ...pack, version: pack.version! }));
    const listed = new Set(packs.map(pack => pack.packageName));
    let store: PackStore;
    let stale: string[];
    let missing: typeof packs;
    try {
      store = storeOf(prefix);
      stale = installedPackDirectories(prefix).map(installedPackageName).filter(name => !listed.has(name));
      missing = packs.filter(pack => installedPackVersion(pack.packageName, prefix) !== pack.version);
    } catch (error) {
      return document(true, [{ file: "", message: `The packs in ${installedPacksPrefix(prefix)} could not be read: ${reason(error)}` }]);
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
        await progress.step(`Installing ${missing.map(packSpec).join(", ")}`, async () => await store.install(missing.map(packSpec)));
      } catch (error) {
        const named = missing.map(packSpec).join(", ");
        problems.push({ file: "", message: `${named} ${missing.length === 1 ? "was" : "were"} not installed into ${installedPacksPrefix(prefix)}: ${fetchProblemReason(named, error)}` });
      }
    }
    return document(true, problems);
  };
  try {
    mkdirSync(prefix, { recursive: true, mode: 0o700 });
    return await withPacksLock(prefix, installLocked, { waitMs: INSTALL_LOCK_WAIT_MS });
  } catch (error) {
    return document(false, [{ file: "", message: `Nothing was installed into ${prefix}: the folder, or its install lock, could not be taken: ${reason(error)}` }]);
  }
}
