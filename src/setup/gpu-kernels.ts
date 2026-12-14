/**
 * The GPU kernels package this machine's GPU needs (decision 0651), installed into the Rerail home's own npm prefix
 * (`$RERAIL_HOME/kernels`) the way rule packs are: `npm install --prefix`, no install scripts, then the registry
 * signatures checked. Its version is exactly Rerail's, as a kernel's shipped key holds its text: a package of another
 * version would only miss.
 *
 * npm chooses a package by `os` and `cpu` alone and cannot tell a GPU, so the packages are no dependency of core: the
 * engine names the one the device needs (`kernelsPackage`), and set-up installs it on a first install and on every
 * update's refresh, where the GPU may have changed too. Without it Rerail runs as before, compiling each kernel the
 * first time it is used, so a package that does not install (offline, or a mirror without it) is said and set-up
 * goes on. `RERAIL_GPU_KERNELS_PACKAGE=0` turns the step off (an offline machine; the test suite).
 */
import { mkdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { removeWithRetry } from "../engine/file-replace.js";
import { installedKernelsPrefix } from "../engine/native/gpu-kernels.js";
import { loadNativeBinding } from "../engine/native/native.js";
import { auditSignatures, prefixInstallNpm, runNpm, type NpmRunner } from "../runtime/npm.js";

/** An install of a package of a few to 50 MB (decision 0651 §1) is stopped past this. */
const KERNELS_INSTALL_TIMEOUT_MS = 10 * 60_000;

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
    const reason = (error instanceof Error ? error.message : String(error)).split("\n")[0];
    return `GPU kernels: not installed (${reason}). Rerail compiles its GPU kernels the first time it uses them instead.`;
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

/**
 * Makes `home`'s kernels prefix hold `needed` at `version`, and nothing else: installs it where it is missing or of
 * another version, and empties the prefix where the GPU needs none (`needed` null). `needed` undefined, from an engine
 * built before the kernels packages, changes nothing. Returns the line to say, or undefined where nothing changed.
 * A failed install or signature check leaves the prefix empty and says so: never an error.
 */
export async function installGpuKernels(home: string, version: string, needed: string | null | undefined, runner: NpmRunner = runNpm): Promise<string | undefined> {
  if (needed === undefined) return undefined;
  const prefix = installedKernelsPrefix(home);
  const recorded = await recordedSpecs(prefix);
  if (needed === null) return recorded.length === 0 ? undefined : await removeKernels(prefix, recorded);
  const spec = `${needed}@${version}`;
  if (recorded.length === 1 && recorded[0] === spec) return undefined;
  return await installKernels(prefix, spec, runner);
}

/** Empties `prefix`, which holds `recorded`, where the GPU needs no package. */
async function removeKernels(prefix: string, recorded: readonly string[]): Promise<string> {
  await removeWithRetry(prefix);
  return `GPU kernels: removed ${recorded.join(", ")}, as this machine's GPU needs none of them`;
}

/** Installs `spec` alone into `prefix`, emptied first, and checks its signature; the line to say either way. */
async function installKernels(prefix: string, spec: string, runner: NpmRunner): Promise<string> {
  // A clean prefix each time: a package of another GPU or version goes with it.
  await removeWithRetry(prefix);
  await mkdir(prefix, { recursive: true, mode: 0o700 });
  try {
    await prefixInstallNpm(runner)(["install", "--prefix", prefix, "--ignore-scripts", "--omit=dev", "--no-audit", "--no-fund", "--save-exact", "--", spec], { timeoutMs: KERNELS_INSTALL_TIMEOUT_MS });
    const audited = await auditSignatures(prefix, runner);
    const unsigned = audited === "no-signing-keys" ? " (its registry publishes no signing keys, so its signature was not checked)" : "";
    return `GPU kernels: installed ${spec} for this machine's GPU${unsigned}`;
  } catch (error) {
    await removeWithRetry(prefix).catch(() => undefined);
    const reason = (error instanceof Error ? error.message : String(error)).split("\n")[0];
    return `GPU kernels: could not install ${spec} (${reason}). Rerail compiles its GPU kernels the first time it uses them instead.`;
  }
}
