/**
 * The GPU kernels package this machine's GPU needs (decision 0651), installed into the Rerail home's own npm prefix
 * (`$RERAIL_HOME/kernels`) the way rule packs are: `npm install --prefix`, no install scripts, then the registry
 * signatures checked. Its version is exactly Rerail's, as a kernel's shipped key holds its text: a package of another
 * version would only miss.
 *
 * npm chooses a package by `os` and `cpu` alone and cannot tell a GPU, so the packages are no dependency of core: the
 * engine names the one the device needs (`kernelsPackage`), and set-up installs it on a first install and on every
 * update's refresh, where the GPU may have changed too, and on `rerail setup` run again. Without it Rerail runs as
 * before, compiling each kernel the first time it is used, so a package that does not install (offline, or a mirror
 * without it) is said and set-up goes on. `RERAIL_GPU_KERNELS_PACKAGE=0` turns the step off (an offline machine; the test suite).
 */
import { mkdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { removeWithRetry, renameWithRetry } from "../engine/file-replace.js";
import { withHomeLock } from "../engine/native/file-lock.js";
import { installedKernelsPrefix, KERNELS_ASIDE_DIR, KERNELS_STAGING_DIR } from "../engine/native/gpu-kernels.js";
import { loadNativeBinding } from "../engine/native/native.js";
import { auditSignatures, prefixInstallNpm, runNpm, type NpmRunner } from "../runtime/npm.js";

/** An install of a package of a few to 50 MB (decision 0651 §1) is stopped past this. */
const KERNELS_INSTALL_TIMEOUT_MS = 10 * 60_000;
/** What Rerail does without the package. */
const COMPILED_INSTEAD = "Rerail compiles its GPU kernels the first time it uses them instead.";

/**
 * Installs the GPU kernels package this machine's GPU needs for Rerail `version` into `home` ({@link installGpuKernels}),
 * as the engine of this process names it: the line to say, or undefined where nothing changed or the step is off. Never
 * throws: an engine that does not load or answer is a line too.
 */
export async function setUpGpuKernels(home: string, version: string, env: NodeJS.ProcessEnv = process.env): Promise<string | undefined> {
  if (env.RERAIL_GPU_KERNELS_PACKAGE === "0") return undefined;
  try {
    return await installGpuKernels(home, version, loadNativeBinding().kernelsPackage?.());
  } catch (error) {
    return `GPU kernels: not installed (${firstLine(error)}). ${COMPILED_INSTEAD}`;
  }
}

/** The package the prefix records, as `<name>@<version>` specs; none where it records nothing or cannot be read. */
async function recordedSpecs(prefix: string): Promise<string[]> {
  try {
    const manifest = JSON.parse(await readFile(join(prefix, "package.json"), "utf8")) as { dependencies?: Record<string, unknown> };
    return Object.entries(manifest.dependencies ?? {}).map(([name, version]) => `${name}@${String(version)}`);
  } catch {
    return [];
  }
}

/** The name of every kernels package: the engine's table's (`rerail_ukl::target::PACKAGES`). */
const KERNELS_PACKAGE_NAME = /^@neralabs\/rerail-kernels-[a-z0-9-]+$/u;
/** A release's version, as Rerail's own: `<major>.<minor>.<patch>`, then a pre-release such as `-next.1`. */
const RELEASE_VERSION = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/u;
/** How long to wait for another process installing the kernels package: its install, timeout and all. */
const KERNELS_LOCK_WAIT_MS = KERNELS_INSTALL_TIMEOUT_MS + 5 * 60_000;

/**
 * Makes `home`'s kernels prefix hold `needed` at `version`, and nothing else: installs it where it is missing or of
 * another version. `needed` null (no GPU of a shipped target, or a device that did not open) and undefined (an
 * engine built before the kernels packages) change nothing: a package of another GPU only misses, and a device that
 * failed to open this once still needs it. Returns the line to say, or undefined where nothing changed. A failed
 * install, signature check or swap leaves the prefix as it was and says so, as does another process holding the
 * install's lock past `lockWaitMs`: never an error.
 */
export async function installGpuKernels(
  home: string,
  version: string,
  needed: string | null | undefined,
  runner: NpmRunner = runNpm,
  { lockWaitMs = KERNELS_LOCK_WAIT_MS }: { readonly lockWaitMs?: number } = {},
): Promise<string | undefined> {
  if (needed === undefined || needed === null) return undefined;
  // What the engine and the update state name goes to npm as one spec: a name and a version, never a path or a URL.
  if (!KERNELS_PACKAGE_NAME.test(needed) || !RELEASE_VERSION.test(version)) {
    return `GPU kernels: not installed (${needed}@${version} is no kernels package at a release's version). ${COMPILED_INSTEAD}`;
  }
  const spec = `${needed}@${version}`;
  // One install at a time per home: two set-ups, or a set-up and an update, never replace the prefix under each other.
  try {
    return await withHomeLock(home, {
      name: KERNELS_LOCK,
      waitMs: lockWaitMs,
      busy: holder => new Error(`another Rerail process (${holder === undefined ? "starting" : `pid ${holder.pid}`}) is installing the GPU kernels package`),
    }, async () => {
      const recorded = await recordedSpecs(installedKernelsPrefix(home));
      return recorded.length === 1 && recorded[0] === spec ? undefined : await installKernels(home, spec, runner);
    });
  } catch (error) {
    return `GPU kernels: could not install ${spec} (${firstLine(error)}). ${COMPILED_INSTEAD}`;
  }
}

/** The home lock an install of the kernels package holds: `locks/kernels.lock`. */
export const KERNELS_LOCK = "kernels";

/**
 * Installs `spec` alone into a staging prefix beside `home`'s kernels prefix, checks its signature, and only then puts
 * it in the prefix's place: the prefix only ever holds a package whose signature was checked, so its record can be
 * trusted. The line to say either way.
 */
async function installKernels(home: string, spec: string, runner: NpmRunner): Promise<string> {
  const prefix = installedKernelsPrefix(home);
  const staging = join(home, KERNELS_STAGING_DIR);
  // One a run that was stopped left behind.
  await removeWithRetry(staging);
  await mkdir(staging, { recursive: true, mode: 0o700 });
  let unsigned = "";
  try {
    await prefixInstallNpm(runner)(["install", "--prefix", staging, "--ignore-scripts", "--omit=dev", "--no-audit", "--no-fund", "--save-exact", "--", spec], { timeoutMs: KERNELS_INSTALL_TIMEOUT_MS });
    if (await auditSignatures(staging, runner) === "no-signing-keys") unsigned = " (its registry publishes no signing keys, so its signature was not checked)";
  } catch (error) {
    const left = await removeWithRetry(staging).then(() => "", (removal: unknown) => ` ${staging} could not be removed (${firstLine(removal)}); the next set-up removes it.`);
    return `GPU kernels: could not install ${spec} (${firstLine(error)}). ${COMPILED_INSTEAD}${left}`;
  }
  await swapIntoPlace(staging, prefix, join(home, KERNELS_ASIDE_DIR));
  return `GPU kernels: installed ${spec} for this machine's GPU${unsigned}`;
}

/**
 * Puts `staging` in `prefix`'s place. The prefix is moved `aside` first and moved back where the swap fails, so a swap
 * that fails (a file Windows holds past the retries) keeps the package installed before; the package of another GPU
 * or version it held is removed only once the new one is in place. Throws where the swap fails.
 */
async function swapIntoPlace(staging: string, prefix: string, aside: string): Promise<void> {
  // One a swap that was stopped left behind.
  await removeWithRetry(aside);
  const moved = await renameWithRetry(prefix, aside).then(() => true, (error: unknown) => {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return false;
    throw error;
  });
  try {
    await renameWithRetry(staging, prefix);
  } catch (error) {
    if (moved) await renameWithRetry(aside, prefix);
    throw error;
  }
  // Best effort: the next swap removes what this one could not.
  await removeWithRetry(aside).catch(() => undefined);
}

/** An error's first line. */
function firstLine(error: unknown): string {
  return (error instanceof Error ? error.message : String(error)).split("\n")[0] ?? "";
}
