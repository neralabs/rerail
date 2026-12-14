import { accessSync, constants, existsSync, realpathSync, statSync } from "node:fs";
import { homedir, userInfo } from "node:os";
import { posix, win32 } from "node:path";

/** What Rerail looks for Git with: the system, the account's home, `PATH`, and the folder it runs in. */
export interface GitSearch {
  platform: NodeJS.Platform;
  home: string;
  /** The `PATH` value, undefined when unset. */
  path: string | undefined;
  /** The folder Rerail runs in, normally inside the repository a coding agent works on; undefined once deleted. */
  cwd: string | undefined;
}

/** What {@link trustedPathEntries} and {@link trustedProgramOnPath} ask of the disk; tests pass their own. */
export interface GitPathProbe {
  exists(path: string): boolean;
  /** The path with every symlink resolved, or the path itself when it cannot be resolved. */
  realpath(path: string): string;
}

/** Minimal executable check shared between Git discovery and trusted program lookup. */
export interface ExecutablePathProbe extends GitPathProbe {
  /** Whether `path` is a regular file (through symlinks) this process may execute, as a shell requires. */
  runnable(path: string): boolean;
}

/** What decides whether Rerail may run a program from a folder: the repository it runs in, and the platform's paths. */
export interface PathTrust {
  readonly windows: boolean;
  readonly paths: typeof posix;
  /**
   * The repository Rerail runs in by the path as written and with symlinks resolved, both sides: macOS's /var is
   * /private/var, and a link in the repository can point out of it. Empty outside any repository.
   */
  readonly repository: readonly string[];
  readonly probe: GitPathProbe;
}

let searchFolder: string | undefined;

/**
 * Has Git looked for as if Rerail ran in `folder` (undefined: the current folder again). The daemon runs in the Rerail
 * home, not the repository it serves, and calls this before its first Git call, so a `PATH` entry inside that repository
 * is still skipped and a home that is itself a Git repository (dotfiles) does not hide the person's own tools.
 */
export function searchGitFrom(folder: string | undefined): void {
  searchFolder = folder;
}

/**
 * The folder Git is looked for from: the one {@link searchGitFrom} named, else the current folder, or undefined when
 * that was deleted under the process (`process.cwd()` throws `ENOENT`).
 */
function currentFolder(): string | undefined {
  if (searchFolder !== undefined) return searchFolder;
  try {
    return process.cwd();
  } catch {
    return undefined;
  }
}

/**
 * The account's own home, not `HOME`: the install's health check runs Rerail with a scratch `HOME`, and it must find
 * the same Git as the person's sessions do. An account without a user database entry (a container's arbitrary uid)
 * falls back to `HOME`.
 */
export function accountHome(): string {
  try {
    return userInfo().homedir;
  } catch {
    return homedir();
  }
}

/** Where this process looks for Git from: the platform, the account's home, `PATH` and the folder it runs in. */
export function currentSearch(): GitSearch {
  return { platform: process.platform, home: accountHome(), path: process.env.PATH, cwd: currentFolder() };
}

/** Default filesystem probe for trusted PATH entries. */
export const pathMachine: ExecutablePathProbe = {
  exists: existsSync,
  runnable(path) {
    try {
      // Windows has no execute bit (X_OK checks existence there); a git.exe that is a file is what it runs.
      if (!statSync(path).isFile()) return false;
      accessSync(path, constants.X_OK);
      return true;
    } catch {
      return false;
    }
  },
  realpath(path) {
    try {
      return realpathSync.native(path);
    } catch {
      return path;
    }
  },
};

function within(folder: string, path: string, paths: typeof posix): boolean {
  const relative = paths.relative(folder, path);
  return relative === "" || (relative !== ".." && !relative.startsWith(`..${paths.sep}`) && !paths.isAbsolute(relative));
}

/** The nearest folder at or above `folder` that holds a `.git` entry, read from disk without running Git. */
function enclosingRepository(folder: string, paths: typeof posix, probe: GitPathProbe): string | undefined {
  for (let current = folder; ; current = paths.dirname(current)) {
    if (probe.exists(paths.join(current, ".git"))) return current;
    if (paths.dirname(current) === current) return undefined;
  }
}

export function gitTrust(search: GitSearch, probe: GitPathProbe): PathTrust {
  const windows = search.platform === "win32";
  const paths = windows ? win32 : posix;
  const repository = search.cwd === undefined ? undefined : enclosingRepository(paths.resolve(search.cwd), paths, probe);
  return { windows, paths, repository: repository === undefined ? [] : [repository, probe.realpath(repository)], probe };
}

/**
 * Whether Rerail may run a program from `folder`: an absolute folder outside every `node_modules`, and outside the
 * repository it runs in by its path and by its real path.
 */
export function trustedFolder(folder: string, { windows, paths, repository, probe }: PathTrust): boolean {
  if (!(windows ? /^(?:[A-Za-z]:[\\/]|\\\\)/.test(folder) : folder.startsWith("/"))) return false;
  if (folder.split(/[\\/]/).some(part => (windows ? part.toLowerCase() : part) === "node_modules")) return false;
  if (repository.length === 0) return true;
  const absolute = paths.resolve(folder);
  return ![absolute, probe.realpath(absolute)].some(form => repository.some(root => within(root, form, paths)));
}

/** The `PATH` entries Rerail may run a program from ({@link trustedFolder}), in order, as written; each is checked only when reached. */
export function* trustedEntries(search: GitSearch, trust: PathTrust): Generator<string> {
  if (search.path === undefined) return;
  for (const written of search.path.split(trust.windows ? ";" : ":")) {
    // Windows allows a quoted entry, which cmd.exe and CreateProcess unquote.
    const entry = trust.windows ? written.replace(/^"(.*)"$/, "$1") : written;
    if (trustedFolder(entry, trust)) yield entry;
  }
}

/** `program` (Git by default) on each `PATH` entry Rerail may run a program from, in order; each entry is resolved only when reached. */
export function* pathCandidates(search: GitSearch, trust: PathTrust, program = trust.windows ? "git.exe" : "git"): Generator<string> {
  for (const entry of trustedEntries(search, trust)) yield trust.paths.join(entry, program);
}

/**
 * The `PATH` entries Rerail may run a program from, by the trust Git's search applies ({@link trustedFolder}), in
 * order: the `PATH` to hand a program Rerail starts that itself looks for programs on `PATH` (as `xdg-open` does), so
 * none of those comes from the repository either. `search` overrides this process's own, as for
 * {@link trustedProgramOnPath}.
 */
export function trustedPathEntries(search: Partial<GitSearch> = {}, probe: GitPathProbe = pathMachine): string[] {
  const full = { ...currentSearch(), ...search };
  return [...trustedEntries(full, gitTrust(full, probe))];
}

/**
 * The first runnable `name` on a `PATH` entry Rerail may run a program from, by the trust Git's search applies
 * ({@link trustedFolder}): absolute, outside every `node_modules`, and outside the repository Rerail runs in; undefined
 * when there is none. For a program Rerail hands something private to, such as the browser opener. `search` overrides
 * this process's own (`PATH`, the platform, the folder it runs in).
 */
export function trustedProgramOnPath(name: string, search: Partial<GitSearch> = {}, probe: ExecutablePathProbe = pathMachine): string | undefined {
  const full = { ...currentSearch(), ...search };
  for (const candidate of pathCandidates(full, gitTrust(full, probe), name)) {
    if (probe.runnable(candidate)) return candidate;
  }
  return undefined;
}
