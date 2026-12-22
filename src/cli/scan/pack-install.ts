/** Stable, exact-version scan installations: separate from the home's mutable installed packs. */
import { createHash } from "node:crypto";
import { lstatSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { installedPacksPrefix } from "../../engine/catalog/rule-catalog.js";
import { compareDeterministicStrings } from "../../engine/stable-json.js";
import { withHomeLock } from "../../engine/native/file-lock.js";
import { defaultRerailHome, SCAN_PACKS_DIR } from "../../engine/storage/rerail-home.js";
import { PACKS_NPM_WAIT_MS } from "../../setup/packs-lock.js";
import { fetchProblemReason, type PackStore } from "../../setup/rule-pack-store.js";

const reason = (error: unknown): string => error instanceof Error ? error.message : String(error);

/** Never reuse a pre-created directory another account can populate or read. Windows ACLs are set by the home lock. */
function privateDirectory(path: string, what: string): void {
  const stats = lstatSync(path);
  if (!stats.isDirectory()) throw new Error(`${path} is not a regular ${what} directory`);
  if (process.platform !== "win32" && (stats.uid !== process.geteuid!() || (stats.mode & 0o077) !== 0)) {
    throw new Error(`${path} must be private to the current user (owned by that user, permissions 0700); choose a private RERAIL_HOME or fix its permissions.`);
  }
}

/** Only the store's install failure gets npm-specific wording; cache, lock and configuration errors keep their own cause. */
async function install(store: PackStore, specs: readonly string[]): Promise<void> {
  try {
    await store.install(specs, { preferOffline: true });
  } catch (error) {
    throw new Error(`npm could not install ${specs.join(", ")}: ${fetchProblemReason(specs.join(", "), error)}`, { cause: error });
  }
}

/** npm must have installed the requested package, not just something with the requested pack id. */
function checkVersions(home: string, specs: readonly string[]): void {
  for (const spec of specs) {
    const at = spec.lastIndexOf("@");
    const name = spec.slice(0, at);
    const version = spec.slice(at + 1);
    const file = join(installedPacksPrefix(home), "node_modules", ...name.split("/"), "package.json");
    if (!lstatSync(file).isFile()) throw new Error(`${spec}: the installed package.json is not a regular file`);
    const value: unknown = JSON.parse(readFileSync(file, "utf8"));
    if (typeof value !== "object" || value === null || !("name" in value) || value.name !== name || !("version" in value) || value.version !== version) {
      throw new Error(`${spec}: installed files do not match the requested package and version`);
    }
  }
}

/**
 * The home holding validated, exact npm `specs`. A source that promises immutable versions gets a private prefix
 * keyed by its registry authority and sorted specs. Only a completed install is reused, and its files are never
 * modified by another scan. An OS home lock serializes publication; a killed install has no completion
 * marker and is replaced before retry. Rule/catalog validation still runs on every scan.
 *
 * Entries and their lock files remain until uninstall or manual clearing: there is no automatic eviction. Clear
 * them only after scans using this home finish. Damaged completed entries fail with their exact removal path rather
 * than being rewritten underneath an active reader.
 *
 * Mutable stores have no stable source identity: their files stay in this scan's `scratch` instead.
 */
export async function installScanPacks(specs: readonly string[], scratch: string, storeOf: (home: string) => PackStore): Promise<string> {
  const temporary = join(scratch, "declared-packs");
  const store = storeOf(temporary);
  if (store.sourceIdentity === undefined) {
    await install(store, specs);
    return temporary;
  }
  const sorted = [...specs].sort(compareDeterministicStrings);
  const names = sorted.map(spec => spec.slice(0, spec.lastIndexOf("@")));
  const authority = await store.sourceIdentity(names);
  const key = createHash("sha256").update(JSON.stringify(["rerail.scan-packs/1", authority, sorted])).digest("hex");
  // A reserved, private folder even when RERAIL_HOME points at a shared parent such as HOME or TMPDIR.
  const cache = join(defaultRerailHome(), SCAN_PACKS_DIR);
  mkdirSync(cache, { recursive: true, mode: 0o700 });
  privateDirectory(cache, "scan-pack cache");
  const home = join(cache, key);
  // The lock also applies the home's private ACL on Windows, before any package bytes are installed.
  await withHomeLock(cache, {
    name: `packs-${key}`,
    waitMs: PACKS_NPM_WAIT_MS,
    busy: () => new Error("Another Rerail process is still installing these exact scan packs; try again once it is done."),
  }, async () => {
    mkdirSync(home, { recursive: true, mode: 0o700 });
    privateDirectory(home, "scan-pack installation");
    const complete = join(home, "complete");
    let published = false;
    try {
      if (!lstatSync(complete).isFile()) throw new Error(`${complete} is not a regular completion marker`);
      published = true;
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
    }
    if (!published) {
      // No reader can have used this prefix: publication follows a successful install and version check.
      rmSync(installedPacksPrefix(home), { recursive: true, force: true });
      await install(storeOf(home), sorted);
      checkVersions(home, sorted);
      writeFileSync(complete, "", { flag: "wx", mode: 0o600 });
    } else {
      try {
        checkVersions(home, sorted);
      } catch (error) {
        throw new Error(`Could not validate retained scan packs at ${home}: ${reason(error)}. After all scans using this Rerail home finish, remove ${home} and retry.`, { cause: error });
      }
    }
  });
  return home;
}
