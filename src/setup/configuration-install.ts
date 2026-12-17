/**
 * `rerail config install` (Decision 0807): installs exactly what a repository's configuration resolves to
 * (`resolveConfiguration`) into one folder, with the npm installs `rerail update` and `rerail packs update` already
 * run: core through `NpmPackageRegistry.installVersion` (this machine's engine package held to the integrity core pins,
 * the registry signatures checked), the published packs through `npmPackStore` into the folder's `packs/`. No install
 * script runs. What is there already at the resolved version is kept, so a run with nothing changed installs nothing.
 */
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { installedPackageName, installedPackDirectories, installedPacksPrefix } from "../engine/catalog/rule-catalog.js";
import type { ConfigurationProblem } from "../engine/catalog/repository-rules/tree-configuration.js";
import { RERAIL_PACKAGE_NAME } from "../engine/package-root.js";
import { VERSIONS_DIR } from "../engine/storage/rerail-home.js";
import type { Progress } from "../runtime/progress.js";
import type { Resolution } from "./configuration-resolution.js";
import { fetchProblemReason, installedPackVersion, packSpec, type PackStore } from "./rule-pack-store.js";
import type { PackageRegistry } from "./updater.js";

/** The schema id of `rerail config install --json`'s document. */
export const INSTALL_SCHEMA = "rerail.install/1";

/** `rerail config install --json`'s document. */
export interface InstallDocument {
  readonly schema: typeof INSTALL_SCHEMA;
  /** The folder core was installed into; null when nothing was resolved to install. */
  readonly prefix: string | null;
  /** The installed core's `rerail`; null when it was not installed. */
  readonly bin: string | null;
  /** The npm prefix the published packs were installed into: `<prefix>/packs`. */
  readonly packsPrefix: string | null;
  readonly resolve: Resolution;
  /** The resolution's problems, then the install's. */
  readonly problems: readonly ConfigurationProblem[];
}

/** Where `rerail config install` puts core `version` without `--prefix`: the Rerail home's folder for it, as `rerail update` installs it. */
export const defaultInstallPrefix = (home: string, version: string): string => join(home, VERSIONS_DIR, version);

/** The `rerail` npm links for core in `prefix`. */
export const installedBin = (prefix: string, platform: NodeJS.Platform = process.platform): string =>
  join(prefix, "node_modules", ".bin", platform === "win32" ? "rerail.cmd" : "rerail");

/** The version of core installed in `prefix`; undefined when none is. */
function installedCoreVersion(prefix: string): string | undefined {
  try {
    const manifest = JSON.parse(readFileSync(join(prefix, "node_modules", ...RERAIL_PACKAGE_NAME.split("/"), "package.json"), "utf8")) as { version?: unknown };
    return typeof manifest.version === "string" ? manifest.version : undefined;
  } catch {
    return undefined;
  }
}

/**
 * Installs `resolution` into `prefix`: core, unless that version is there, and each published pack into
 * `<prefix>/packs` unless it is there at its version, removing the packs there it no longer lists. `storeOf` gives the
 * pack store for a Rerail home (`npmPackStore`), here `prefix`. A resolution with problems installs nothing.
 */
export async function installResolution(
  resolution: Resolution, prefix: string, core: PackageRegistry, storeOf: (home: string) => PackStore, progress: Progress,
): Promise<InstallDocument> {
  const document = (installed: boolean, problems: readonly ConfigurationProblem[]): InstallDocument => ({
    schema: INSTALL_SCHEMA,
    prefix: resolution.core.version === null ? null : prefix,
    bin: installed ? installedBin(prefix) : null,
    packsPrefix: resolution.core.version === null ? null : installedPacksPrefix(prefix),
    resolve: resolution,
    problems,
  });
  const version = resolution.core.version;
  if (version === null || resolution.problems.length > 0) return document(false, resolution.problems);
  try {
    mkdirSync(prefix, { recursive: true, mode: 0o700 });
    if (installedCoreVersion(prefix) !== version) await core.installVersion(version, prefix, progress);
  } catch (error) {
    return document(false, [{ file: "", message: `${RERAIL_PACKAGE_NAME}@${version} was not installed into ${prefix}: ${error instanceof Error ? error.message : String(error)}` }]);
  }
  const packs = resolution.packs.map(pack => ({ ...pack, version: pack.version! }));
  const store = storeOf(prefix);
  const listed = new Set(packs.map(pack => pack.packageName));
  const stale = installedPackDirectories(prefix).map(installedPackageName).filter(name => !listed.has(name));
  const missing = packs.filter(pack => installedPackVersion(pack.packageName, prefix) !== pack.version);
  try {
    if (stale.length > 0) await progress.step(`Removing ${stale.join(", ")}`, async () => await store.remove(stale));
    if (missing.length > 0) await progress.step(`Installing ${missing.map(packSpec).join(", ")}`, async () => await store.install(missing.map(packSpec)));
  } catch (error) {
    const named = missing.map(pack => pack.packageName).join(", ") || stale.join(", ");
    return document(true, [{ file: "", message: `The packs were not installed into ${installedPacksPrefix(prefix)}: ${fetchProblemReason(named, error)}` }]);
  }
  return document(true, []);
}
