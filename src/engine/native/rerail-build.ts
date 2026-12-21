import { existsSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, isAbsolute, join, relative, resolve, sep, win32 } from "node:path";
import { loadNativeBinding } from "./native.js";
import { defaultRerailHome, VERSIONS_DIR } from "../storage/rerail-home.js";
import { PACKAGE_ROOT, RERAIL_PACKAGE_NAME } from "../package-root.js";

/**
 * Which Rerail is running. `main` is the managed installation, loaded from
 * `<home>/versions/<version>/node_modules/@neralabs/rerail` (usually through `<home>/current`); it alone owns
 * the machine-wide content store. `dev` is any build running from a Git checkout (source, `dist/`, tests,
 * benchmarks, worktrees); it keeps a content store private to that checkout.
 */
export type RerailBuild =
  | { kind: "main"; home: string; version: string; packageRoot: string }
  | { kind: "dev"; packageRoot: string; checkout: string };

/** The managed installation whose real package root is `realPackageRoot`, if it is one. */
function managedBuild(
  realPackageRoot: string,
  environment: NodeJS.ProcessEnv,
): Extract<RerailBuild, { kind: "main" }> | undefined {
  const home = defaultRerailHome(environment);
  const versionsRoot = join(home, VERSIONS_DIR);
  if (!existsSync(versionsRoot)) return undefined;
  const [version, ...packagePath] = relative(realpathSync(versionsRoot), realPackageRoot).split(sep);
  // A dot prefix is a staging directory (`.<version>.<uuid>.staging`) or a path outside `versions/`.
  if (version === undefined || version === "" || version.startsWith(".")) return undefined;
  if (packagePath.join("/") !== `node_modules/${RERAIL_PACKAGE_NAME}`) return undefined;
  return { kind: "main", home, version, packageRoot: realPackageRoot };
}

/** What {@link resolveRerailBuild} throws for a package that is neither main nor dev, so has no content store of its own. */
export class NoContentStoreError extends Error {}

/**
 * Classifies the package at `packageRoot`. Main iff its real path is a version directory of the managed
 * Rerail home (`RERAIL_HOME`, default `~/.rerail`); otherwise dev iff it lives in a Git checkout (the nearest
 * ancestor holding `.git`, a directory or a worktree's file). Anything else has no content store of its own
 * ({@link NoContentStoreError}); a folder that cannot be read throws its own error.
 */
export function resolveRerailBuild(packageRoot: string, environment: NodeJS.ProcessEnv = process.env): RerailBuild {
  const realPackageRoot = realpathSync(packageRoot);
  const main = managedBuild(realPackageRoot, environment);
  if (main !== undefined) return main;
  for (let directory = realPackageRoot; ; directory = dirname(directory)) {
    if (existsSync(join(directory, ".git"))) return { kind: "dev", packageRoot: realPackageRoot, checkout: directory };
    if (dirname(directory) === directory) break;
  }
  throw new NoContentStoreError(
    `Rerail at ${realPackageRoot} is neither the managed installation under ` +
      `${join(defaultRerailHome(environment), VERSIONS_DIR)} nor in a Git checkout, so it has no content store`,
  );
}

let current: RerailBuild | undefined;

/** The running build, resolved once per process. */
export function currentRerailBuild(): RerailBuild {
  current ??= resolveRerailBuild(PACKAGE_ROOT);
  return current;
}

/**
 * Whether this process runs the managed installation. Unlike `currentRerailBuild`, it never throws: a package that
 * is neither main nor in a checkout (the updater's staging health check) is simply not main.
 */
export function isMainRerailBuild(): boolean {
  return managedBuild(realpathSync(PACKAGE_ROOT), process.env) !== undefined;
}

/**
 * The directory holding the machine-wide content store that only the main build opens: `~/.cache/rerail`, and on
 * Windows `AppData\Local\rerail` in the profile. A roaming profile copies everything under the profile folder but
 * `AppData\Local` at each sign-in and sign-out, so a store at `~/.cache` there slowed every sign-in, and of two
 * machines signed in at once, the last to sign out overwrote the other's SQLite files.
 */
export function mainContentStoreDirectory(home: string = homedir(), platform: NodeJS.Platform = process.platform): string {
  return platform === "win32" ? win32.join(home, "AppData", "Local", "rerail") : join(home, ".cache", "rerail");
}

/** Where releases before `mainContentStoreDirectory` moved it kept the Windows content store; the uninstall removes it. */
export function legacyWindowsContentStoreDirectory(home: string = homedir()): string {
  return win32.join(home, ".cache", "rerail");
}

/** Whether `storePath` lies in the machine-wide content store directory, which only the main daemon opens. */
export function isInMainContentStoreDirectory(storePath: string): boolean {
  const path = relative(resolve(mainContentStoreDirectory()), resolve(storePath));
  return path === "" || (path !== ".." && !path.startsWith(`..${sep}`) && !isAbsolute(path));
}

/** The content store `RERAIL_CONTENT_STORE_PATH` names, absolute, or undefined when it names none. */
export function contentStoreOverride(): string | undefined {
  const override = process.env.RERAIL_CONTENT_STORE_PATH;
  return override === undefined || override === "" ? undefined : resolve(override);
}

/**
 * What the engine writes beside a content store, as suffixes of its path: SQLite's `-wal`, `-shm` and `-journal`, the
 * locks its collection and upkeep take (`.collection.lock`, `.runs.lock`), the folders of segments that hold its
 * frames, its memo, its tapes and sources, its atoms' blocks and its kept facts (`.frames`, `.memo`, `.objects`,
 * `.atoms`, `.facts`: the engine's `segments::segment_bytes`), the folder of its runs' leases on their analysis scopes
 * (`.scopes`, `scope_lease`, decision 0547), and the file observer's own store beside it (`.files`, with SQLite's files
 * and its journal's cookies, `observe::store_beside`).
 */
export const CONTENT_STORE_SIDECARS = [
  "-wal", "-shm", "-journal", ".collection.lock", ".runs.lock",
  ".frames", ".memo", ".objects", ".atoms", ".facts", ".scopes",
  ".files", ".files-wal", ".files-shm", ".files-journal", ".files.cookies",
] as const;

/** The store at `store` and everything the engine writes beside it ({@link CONTENT_STORE_SIDECARS}), store first. */
export function contentStoreFiles(store: string): string[] {
  return [store, ...CONTENT_STORE_SIDECARS.map(suffix => `${store}${suffix}`)];
}

/**
 * The content store `build` (default: this process's) opens: the machine-wide one for main, `<checkout>/.rerail/`
 * for dev, so no two checkouts and no checkout and the managed installation share a store. The file name is the
 * native binary's (`content-v11.sqlite` at store floor 11), so a floor raise renames every store at once.
 * `RERAIL_CONTENT_STORE_PATH` overrides both (tests give each run its own file), and then no build is resolved.
 */
export function contentStorePath(build?: RerailBuild): string {
  const override = contentStoreOverride();
  if (override !== undefined) return override;
  const resolved = build ?? currentRerailBuild();
  const directory = resolved.kind === "main" ? mainContentStoreDirectory() : join(resolved.checkout, ".rerail");
  return join(directory, loadNativeBinding().contentStoreFileName());
}
