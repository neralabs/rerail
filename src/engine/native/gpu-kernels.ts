import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { defaultRerailHome } from "../storage/rerail-home.js";

/**
 * The GPU kernels packages (decision 0651): npm packages of the fixed GPU kernels compiled ahead of time, one per
 * generation of GPUs and system, `@neralabs/rerail-kernels-<family>`. The engine's table names them
 * (`rerail_ukl::target::PACKAGES`) and the one this machine's GPU needs (`kernelsPackage`); set-up installs it
 * (`src/setup/gpu-kernels.ts`) and the engine's loader names its directory to the engine (`setShippedKernels`).
 */
export const GPU_KERNELS_SCOPE = "@neralabs";
export const GPU_KERNELS_PREFIX = "rerail-kernels-";

/** In the Rerail home: the npm prefix the GPU kernels package is installed into. */
export const INSTALLED_KERNELS_DIR = "kernels";
/** Beside the prefix in the Rerail home: the prefix an install builds before it takes the prefix's place. */
export const KERNELS_STAGING_DIR = `${INSTALLED_KERNELS_DIR}.staging`;
/** Beside the prefix in the Rerail home: the prefix an install moved aside while it puts the new one in place. */
export const KERNELS_ASIDE_DIR = `${INSTALLED_KERNELS_DIR}.old`;

/** The npm prefix the GPU kernels package is installed into: `$RERAIL_HOME/kernels`. */
export function installedKernelsPrefix(home: string = defaultRerailHome()): string {
  return join(home, INSTALLED_KERNELS_DIR);
}

/**
 * The directory of each GPU kernels package installed in `home`'s prefix that holds kernels (`gpu/`), by name. Set-up
 * keeps one there, of Rerail's version; one of another version is never wrong, its kernels only miss (their key holds
 * their text), so every one found is named to the engine. None where the prefix cannot be read: the engine then
 * compiles its kernels, as it does without the package.
 */
export function installedKernelsDirectories(home: string = defaultRerailHome()): string[] {
  const scope = join(installedKernelsPrefix(home), "node_modules", GPU_KERNELS_SCOPE);
  let names: string[];
  try {
    names = readdirSync(scope);
  } catch {
    return [];
  }
  return names
    .filter(name => name.startsWith(GPU_KERNELS_PREFIX))
    .sort()
    .map(name => join(scope, name))
    .filter(directory => existsSync(join(directory, "gpu")));
}
