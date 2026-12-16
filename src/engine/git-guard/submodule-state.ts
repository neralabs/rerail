/**
 * Which submodules a `git diff --name-only` lists for a changed worktree, found without letting Git look into one.
 *
 * To tell whether a checked-out submodule's worktree changed, Git's diff starts `git status --porcelain=2` inside it.
 * That status reads the submodule's own config with nothing of Rerail's guard on it (`filter-drivers.ts`), so it
 * runs the submodule's filter drivers, and where a submodule is registered but not checked out, a writer of the
 * worktree alone can put a Git folder there for Git to look into. So Rerail runs such a diff with
 * `--ignore-submodules=dirty`, which still lists a submodule whose commit moved, and asks each checked-out submodule the
 * same question itself, through the guard: its config read in process, or listed and its drivers set where it may
 * define one, then its status. Git asks its
 * submodules one after another; Rerail asks them all at once, each one's questions in turn, so a checkout with many
 * submodules answers within the one time limit Git's own diff had. This module holds Git's rules (2.31 to 2.53) for
 * which submodules a diff looks into (`set_diffopt_flags_from_submodule_config` and `repo_diff_setup`; for the
 * submodules inside a submodule, `wt_status_collect_changes_worktree`) and for what makes a submodule changed
 * (`is_submodule_modified`): any entry its status lists.
 */
import {
  accessSync, closeSync, constants, existsSync, fstatSync, lstatSync, openSync, readFileSync, readlinkSync, readSync, realpathSync, statSync, type Stats,
} from "node:fs";
import { open } from "node:fs/promises";
import { dirname, join } from "node:path";
import { lastValue, type ListedEntry } from "./filter-drivers.js";
import {
  gitfileLine, type GitReads, type HeldRepository, listedKind, namedPath, repositoryCommon, runSync, type SyncGitReads,
} from "./git-folder.js";

/** How a diff treats a submodule's worktree: Git's `--ignore-submodules` values. */
export type SubmoduleIgnore = "none" | "untracked" | "dirty" | "all";
const IGNORE_VALUES: ReadonlySet<string> = new Set(["none", "untracked", "dirty", "all"]);

/** A Git question that failed, as `runGit` reports it. */
export interface GitFailure {
  readonly status: number | null;
  readonly stdout: string;
  readonly stderr: string;
  readonly error?: Error;
}

/** Where a repository's worktree is, as a question asked in it sees it. */
export interface Places {
  /** The worktree's top folder. */
  readonly top: string;
  /** The folder the question runs in, relative to the top: empty at the top, else ending in `/`. */
  readonly prefix: string;
}

/**
 * Stdout of `git <args>` run in a repository, or how it failed: past `most` bytes of stdout (by default the most a
 * guard's question takes) or past that default on stderr, with the error `code` `ENOBUFS`, as Node's `spawnSync` fails
 * such a start, and its `stream` the one Git printed past it.
 */
export type Ask = (args: readonly string[], most?: number) => Promise<string | GitFailure>;

/** A repository asked through the guard on Rerail's Git calls: each question runs with the drivers its config defines set. */
export interface GuardedRepository {
  readonly ask: Ask;
  /** The repository's config, every scope, as the guard listed it; none for one whose rules are never read. */
  readonly entries: readonly ListedEntry[];
  readonly places: Places;
}

/** The repository a diff runs in: its places and its config are asked only once its index is seen to record a submodule. */
export interface DiffRepository extends Omit<GuardedRepository, "places" | "entries"> {
  readonly place: () => Promise<Places | GitFailure>;
  /** Its config, every scope, as the guard listed it, or how listing it failed. */
  readonly listed: () => Promise<readonly ListedEntry[] | GitFailure>;
  /** The index file the diff reads, found in process ({@link worktreeIndex}); undefined when Git must be asked. */
  readonly index: string | undefined;
}

/**
 * What an opener answers for a submodule the guard cannot ask ({@link askableWithoutConfig}): a diff lists it as
 * changed, and no Git starts in it.
 */
export const UNASKED = "unasked";

/**
 * Opens the submodule checked out at `folder`, whose Git folder is `gitFolder` ({@link submoduleGitFolder}), through the
 * guard, as Git opens one for its status; how that failed instead, or {@link UNASKED}.
 */
export type SubmoduleOpener = (folder: string, gitFolder: string) => Promise<GuardedRepository | GitFailure | typeof UNASKED>;

/** A `git diff --name-only -z` this module answers for submodules. */
export interface NameDiff {
  /** Paths relative to the folder Git runs in, and only those below it (`--relative`). */
  readonly relative: boolean;
  /** The `--ignore-submodules` its options set, which overrides every config; undefined when they set none. */
  readonly ignore: SubmoduleIgnore | undefined;
  /** Whether its `--diff-filter` lets a changed entry (`M`) through. */
  readonly listsModified: boolean;
  /**
   * Whether, with `--relative`, it reads the rules of and looks into each submodule outside its folder too, and prints
   * none of them: a diff against a commit (`git diff <commit>`) on a Git before 2.56 ({@link looksOutsideFolder}).
   */
  readonly decidesOutside: boolean;
}

/**
 * Whether the Git that answered `git version` with `version` is one before 2.56, whose diff against a commit looks at
 * each entry outside the folder of a `--relative` diff before it leaves it out of what it prints; from 2.56 that diff
 * skips such an entry first (`oneway_diff`), as the diff of the worktree with the index does in each Git. False for a
 * version it cannot read.
 */
export function looksOutsideFolder(version: string): boolean {
  const match = /^git version (\d+)\.(\d+)/mu.exec(version);
  if (match === null) return false;
  const [major, minor] = [Number(match[1]), Number(match[2])];
  return major < 2 || (major === 2 && minor < 56);
}

/** The options of a diff: its arguments after `diff` and before `--`. */
function diffOptions(args: readonly string[]): readonly string[] {
  const end = args.indexOf("--");
  return args.slice(1, end < 0 ? undefined : end);
}

/**
 * `args` (from `diff` on) as a {@link NameDiff} run by a Git that `looksOutside` ({@link looksOutsideFolder}); undefined
 * for any other form: another output, a pathspec, or `--relative=<folder>`, which this module does not take apart.
 */
export function nameDiff(args: readonly string[], looksOutside: boolean): NameDiff | undefined {
  if (!namesOnly(args)) return undefined;
  const options = diffOptions(args);
  return {
    relative: options.includes("--relative"), ignore: ignoreOption(options), listsModified: listsModified(options),
    decidesOutside: looksOutside && options.some(option => !option.startsWith("-")),
  };
}

/**
 * Whether `args` are a `git diff --name-only -z` that ends with `--`, so it names no path, with no `--relative=<folder>`,
 * and that compares the worktree ({@link readsWorktree}).
 */
function namesOnly(args: readonly string[]): boolean {
  if (args[0] !== "diff" || args.indexOf("--") !== args.length - 1) return false;
  const options = diffOptions(args);
  return ["--name-only", "-z"].every(option => options.includes(option)) && !options.some(option => option.startsWith("--relative=")) && readsWorktree(options);
}

/** A revision that names two commits: a range (`A..B`, `A...B`), or a commit and its parents (`A^!`, `A^@`, `A^-`). */
const TWO_COMMITS = /\.\.|\^[!@-]/u;

/**
 * Whether a diff with `options` compares the worktree: it names at most one revision, which is no range. A diff of
 * two commits, of a range, or of a merge base and a commit (`--merge-base A B`) compares two trees and reads no worktree.
 */
function readsWorktree(options: readonly string[]): boolean {
  const revisions = options.filter(option => !option.startsWith("-"));
  return revisions.length <= 1 && !revisions.some(revision => TWO_COMMITS.test(revision));
}

/** The `--ignore-submodules` `options` set last (a bare one is `all`); undefined without one or with a value Git refuses. */
function ignoreOption(options: readonly string[]): SubmoduleIgnore | undefined {
  const last = options.findLast(option => option === "--ignore-submodules" || option.startsWith("--ignore-submodules="));
  const value = last === "--ignore-submodules" ? "all" : last?.slice("--ignore-submodules=".length);
  return value !== undefined && IGNORE_VALUES.has(value) ? value as SubmoduleIgnore : undefined;
}

/** Whether the last `--diff-filter` of `options` lets `M` through: upper case letters choose, lower case ones leave out. */
function listsModified(options: readonly string[]): boolean {
  const filter = options.findLast(option => option.startsWith("--diff-filter="))?.slice("--diff-filter=".length);
  if (filter === undefined) return true;
  return !filter.includes("m") && (filter.includes("M") || !/[A-Z]/u.test(filter));
}

/** `args` with `--ignore-submodules=dirty` as their last option, so Git looks into no submodule's worktree. */
export function outsideSubmodules(args: readonly string[]): string[] {
  const end = args.indexOf("--");
  return end < 0 ? [...args, "--ignore-submodules=dirty"] : [...args.slice(0, end), "--ignore-submodules=dirty", ...args.slice(end)];
}

/**
 * The arguments that list a repository's whole index, each path from its top: `<tag> <mode> <object> <stage> TAB <path>
 * NUL`, the tag `H` for an entry marked neither assume-unchanged (a lower case tag) nor skip-worktree (`S`), as Git
 * reads the index for a diff. `--no-literal-pathspecs` keeps `:/` the top of the worktree where the environment sets
 * `GIT_LITERAL_PATHSPECS=1`, under which Git takes it for a file named `:/` and lists nothing.
 */
export const GITLINK_LISTING = ["--no-literal-pathspecs", "ls-files", "-z", "-v", "--stage", "--full-name", "--", ":/"] as const;

/** A gitlink's mode, 0160000, as every entry of an index file stores its mode: one big-endian word. */
const GITLINK_MODE = Buffer.from([0x00, 0x00, 0xe0, 0x00]);
/** The signature of a split index's `link` extension: the index's other entries are in the shared file it names. */
const SPLIT_INDEX_LINK = Buffer.from("link", "latin1");

/**
 * Whether the index file at `index` records no submodule, read in process so that no Git starts to list it: its bytes
 * hold no gitlink's mode word ({@link GITLINK_MODE}), so none of its entries is one, and no split index's `link`
 * signature. An index that holds those bytes anywhere, in a time, an object id or a path too, and one that is no file
 * that can be read whole ({@link fileBytes}) are left to Git's listing ({@link GITLINK_LISTING}), which then answers as before. It opens without
 * waiting, as {@link openedFile} does, so a pipe put there holds none of the process's threads.
 */
export async function recordsNoSubmodule(index: string): Promise<boolean> {
  const bytes = await fileBytes(index);
  return bytes !== undefined && !bytes.includes(GITLINK_MODE) && !bytes.includes(SPLIT_INDEX_LINK);
}

/**
 * The bytes of the file at `path`, opened without waiting; undefined when it is no file that can be read or close, or
 * the read gave fewer bytes than its stat: for a file of 512 KiB or less, Node's `readFile` ends at a read that gives
 * fewer than it asked for, which a mount (FUSE with direct_io, a network share) or a signal can give before the end,
 * where Git maps the whole file.
 */
async function fileBytes(path: string): Promise<Buffer | undefined> {
  const handle = await open(path, READ_WITHOUT_WAITING).catch(() => undefined);
  if (handle === undefined) return undefined;
  try {
    try {
      const stats = await handle.stat();
      if (!stats.isFile()) return undefined;
      const bytes = await handle.readFile();
      return bytes.length === stats.size ? bytes : undefined;
    } finally {
      await handle.close();
    }
  } catch {
    return undefined;
  }
}

/** The variables with which Git finds a repository's Git folder, worktree or index otherwise than from its folder. */
const PLACING_VARIABLES = ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR"] as const;

/** The index file a Git started in `folder` with the environment `env` reads: the `index` of {@link worktreeGitFolder}. */
export function worktreeIndex(folder: string, env: Readonly<Record<string, string | undefined>>): string | undefined {
  const gitFolder = worktreeGitFolder(folder, env);
  return gitFolder === undefined ? undefined : join(gitFolder, "index");
}

/**
 * The Git folder a Git started in `folder` with the environment `env` opens, found in process as Git's discovery finds
 * a worktree's: the Git folder of the first `.git` from `folder` up ({@link discoveredAt}), climbing the folder's path
 * with every link resolved, as Git climbs from `getcwd()` once `-C` changed into it. Undefined, so that Git is asked,
 * when `env` sets one of {@link PLACING_VARIABLES}, that path cannot be read, or the discovery meets a folder it does
 * not take as a worktree's.
 */
export function worktreeGitFolder(folder: string, env: Readonly<Record<string, string | undefined>>): string | undefined {
  if (PLACING_VARIABLES.some(name => env[name] !== undefined)) return undefined;
  let at = physicalPath(folder);
  if (at === undefined) return undefined;
  let found = discoveredAt(at);
  while (found === undefined && dirname(at) !== at) {
    at = dirname(at);
    found = discoveredAt(at);
  }
  return typeof found === "string" ? found : undefined;
}

/**
 * `path` with every link in it resolved, as the system resolves it for Git: `realpath` on Linux and macOS, the final
 * path of the folder's handle on Windows, which also resolves a junction or a `subst` drive. Undefined when it cannot
 * be read.
 */
function physicalPath(path: string): string | undefined {
  try {
    return realpathSync.native(path);
  } catch {
    return undefined;
  }
}

/**
 * The folder a Git file names with `named` from the folder `base`, as Git finds it: {@link namedPath}, resolved by the
 * system ({@link physicalPath}, Git's `strbuf_realpath`), so on Linux and macOS each `..` goes up from where the links
 * before it lead; Windows folds each `..` into the path's text before it opens it, as it does for Git. Undefined when
 * that path cannot be read.
 */
function namedFolder(base: string, named: string): string | undefined {
  return physicalPath(namedPath(base, named));
}

/**
 * The common Git folder, by its real path, of the repository a Git started in `folder` opens ({@link worktreeGitFolder},
 * with no variable that places it); undefined where that Git folder is not found so.
 */
export function worktreeCommonFolder(folder: string): string | undefined {
  const gitFolder = worktreeGitFolder(folder, {});
  const held = gitFolder === undefined ? undefined : heldRepository(gitFolder);
  return held === undefined ? undefined : physicalPath(held.common);
}

/**
 * What Git's discovery finds at the folder `at`, read in process: the Git folder its `.git` names; null where Git is
 * to be asked, for a `.git` that holds no repository (Git would look further up) or a file Git rejects as one, or a
 * regular file that cannot be opened or read, each of which fails Git's discovery, or a folder that is a Git folder
 * itself; else undefined, and Git looks in the folder above.
 */
function discoveredAt(at: string): string | null | undefined {
  // The discovery reads no failure's message, which names the folder as it is here.
  const gitFolder = submoduleGitFolder(at, at);
  if (gitFolder !== undefined) return typeof gitFolder === "string" ? gitFolder : null;
  return holdsRepository(at) || statOf(join(at, ".git"))?.isFile() === true ? null : undefined;
}

/** The submodules a repository's index records, each path from its top, and whether its `.gitmodules` is in conflict. */
export interface Gitlinks {
  readonly paths: readonly string[];
  /**
   * Those marked assume-unchanged or skip-worktree: Git's diff, and the `git status` it runs in a submodule, look into
   * none of them (`run_diff_files`, `do_oneway_diff`).
   */
  readonly marked: ReadonlySet<string>;
  readonly gitmodulesUnmerged: boolean;
}

/** The {@link Gitlinks} of a {@link GITLINK_LISTING} output. */
export function readGitlinks(listing: string): Gitlinks {
  const entries = listing.split("\0").filter(entry => entry !== "").map(entry => {
    const tab = entry.indexOf("\t");
    const [tag, mode, , stage] = entry.slice(0, tab).split(" ");
    return { tag, mode, stage, path: entry.slice(tab + 1) };
  });
  const gitlinks = entries.filter(entry => entry.mode === "160000" && entry.stage === "0");
  return {
    paths: gitlinks.map(entry => entry.path),
    marked: new Set(gitlinks.filter(entry => entry.tag !== "H").map(entry => entry.path)),
    gitmodulesUnmerged: entries.some(entry => entry.path === ".gitmodules" && entry.stage !== "0"),
  };
}

/** What a repository's `.gitmodules` says of its submodules: each one's name by path, and the `ignore` each sets. */
export interface Gitmodules {
  readonly names: ReadonlyMap<string, string>;
  readonly ignores: ReadonlyMap<string, SubmoduleIgnore>;
}

/**
 * The {@link Gitmodules} of a `git config -z --list` output of `.gitmodules`. A name's last `path` holds, and an `ignore`
 * Git does not take is left out, as Git's submodule config leaves it.
 */
export function readGitmodules(listing: string): Gitmodules {
  const names = new Map<string, string>();
  const ignores = new Map<string, SubmoduleIgnore>();
  for (const entry of listing.split("\0")) {
    const match = /^submodule\.(.+)\.(path|ignore)\n(.*)$/su.exec(entry);
    if (match === null) continue;
    const [, name, key, value] = match as unknown as [string, string, string, string];
    if (key === "path") names.set(value, name);
    else if (IGNORE_VALUES.has(value)) ignores.set(name, value as SubmoduleIgnore);
  }
  return { names, ignores };
}

/** What decides how a diff in one repository treats each of its submodules. */
interface IgnoreRules {
  readonly entries: readonly ListedEntry[];
  readonly gitmodules: Gitmodules;
  /** How it treats a submodule its `.gitmodules` does not name. */
  readonly base: SubmoduleIgnore;
}

/**
 * How the diff treats the submodule at `path`: `submodule.<name>.ignore` from the config, else from `.gitmodules`, else
 * the base; undefined for a configured value Git refuses, which fails it.
 */
function submoduleIgnore(rules: IgnoreRules, path: string): SubmoduleIgnore | undefined {
  const name = rules.gitmodules.names.get(path);
  if (name === undefined) return rules.base;
  const configured = lastValue(rules.entries, `submodule.${name}.ignore`);
  if (configured !== undefined) return IGNORE_VALUES.has(configured) ? configured as SubmoduleIgnore : undefined;
  return rules.gitmodules.ignores.get(name) ?? rules.base;
}

/** `diff.ignoreSubmodules` as `entries` set it; null when unset, undefined for a value Git refuses. */
function configuredDiffIgnore(entries: readonly ListedEntry[]): SubmoduleIgnore | null | undefined {
  const value = lastValue(entries, "diff.ignoresubmodules");
  if (value === undefined) return null;
  return IGNORE_VALUES.has(value) ? value as SubmoduleIgnore : undefined;
}

/** How a `git diff` with no `--ignore-submodules` treats a submodule `.gitmodules` does not name: untracked files left out. */
function diffBase(entries: readonly ListedEntry[]): SubmoduleIgnore | undefined {
  const configured = configuredDiffIgnore(entries);
  return configured === null ? "untracked" : configured;
}

/**
 * How the `git status` Git runs in a submodule treats the submodules inside it, for one that lists untracked files
 * (`untrackedShown`) or not.
 */
function statusBase(entries: readonly ListedEntry[], untrackedShown: boolean): SubmoduleIgnore | undefined {
  const configured = configuredDiffIgnore(entries);
  if (configured === undefined) return undefined;
  if (untrackedShown) return configured ?? "none";
  const base = configured ?? "untracked";
  return base === "none" ? "untracked" : base;
}

/** Whether a `git status` without `-uno` lists untracked files: `status.showUntrackedFiles` is not `no` or false. */
function showsUntracked(entries: readonly ListedEntry[]): boolean {
  const value = lastValue(entries, "status.showuntrackedfiles")?.toLowerCase();
  return value === undefined || !["no", "false", "off", "0", ""].includes(value);
}

/** What a `git status --porcelain=2 -z --ignore-submodules=dirty` lists of its own files, and of each submodule. */
interface StatusRead {
  /** Any entry that is not a submodule's. */
  own: boolean;
  /** Each submodule entry by path: whether its index differs from `HEAD`, and its worktree from the index. */
  readonly submodules: Map<string, { readonly staged: boolean; readonly moved: boolean }>;
}

/** The {@link StatusRead} of a status output. */
export function readStatus(output: string): StatusRead {
  const read: StatusRead = { own: false, submodules: new Map() };
  const tokens = output.split("\0");
  for (let at = 0; at < tokens.length; at += 1) {
    const token = tokens[at]!;
    // A rename's entry is followed by the path it had.
    if (token.startsWith("2 ")) at += 1;
    readEntry(read, token);
  }
  return read;
}

function readEntry(read: StatusRead, entry: string): void {
  if (entry === "") return;
  if (!entry.startsWith("1 ") || entry[5] !== "S") {
    read.own = true;
    return;
  }
  const fields = entry.split(" ");
  const changes = fields[1]!;
  read.submodules.set(fields.slice(8).join(" "), { staged: changes[0] !== ".", moved: changes[1] !== "." });
}

/** How far submodules inside submodules are followed; past it the call fails. */
const MAX_DEPTH = 16;

/** One submodule of a diff: its path from the repository's top, as the diff names it, and whether the diff prints it. */
interface Shown {
  readonly path: string;
  readonly name: string;
  readonly printed: boolean;
}

/**
 * The submodules of `paths` a diff decides on, each as it names it: with `--relative`, those below its folder, named
 * from there, and where it decides on those outside it ({@link NameDiff.decidesOutside}) the others too, unprinted.
 */
function shownSubmodules(paths: readonly string[], prefix: string, diff: NameDiff): Shown[] {
  if (!diff.relative) return paths.map(path => ({ path, name: path, printed: true }));
  const shown = paths.map(path => path.startsWith(prefix) ? { path, name: path.slice(prefix.length), printed: true } : { path, name: path, printed: false });
  return shown.filter(each => each.printed || diff.decidesOutside);
}

/** `.gitmodules` as Git reads it for submodule config: the worktree's file, else the index's, else `HEAD`'s. */
async function gitmodulesOf(repository: GuardedRepository): Promise<Gitmodules | GitFailure> {
  const file = join(repository.places.top, ".gitmodules");
  if (existsSync(file)) {
    const listed = await repository.ask(["config", "-z", "--list", "--file", file]);
    return typeof listed === "string" ? readGitmodules(listed) : listed;
  }
  const staged = await repository.ask(["config", "-z", "--list", "--blob", ":.gitmodules"]);
  const blob = typeof staged === "string" ? staged : await repository.ask(["config", "-z", "--list", "--blob", "HEAD:.gitmodules"]);
  return readGitmodules(typeof blob === "string" ? blob : "");
}

const NO_GITMODULES: Gitmodules = { names: new Map(), ignores: new Map() };

/**
 * How a diff in `repository` treats each submodule, given its base; how it fails for a base Git refuses. A
 * `.gitmodules` in conflict is not read, as Git reads none then (`repo_read_gitmodules`), so each submodule takes the
 * base, whatever its worktree file holds.
 */
async function ignoreRules(repository: GuardedRepository, gitlinks: Gitlinks, base: SubmoduleIgnore | undefined): Promise<IgnoreRules | GitFailure> {
  if (base === undefined) return refused("diff.ignoreSubmodules");
  const gitmodules = gitlinks.paths.length === 0 || gitlinks.gitmodulesUnmerged ? NO_GITMODULES : await gitmodulesOf(repository);
  return "names" in gitmodules ? { entries: repository.entries, gitmodules, base } : gitmodules;
}

/** The rules of a diff whose `--ignore-submodules` option overrides every config: `ignore` for each submodule. */
function overriding(repository: GuardedRepository, ignore: SubmoduleIgnore): IgnoreRules {
  return { entries: repository.entries, gitmodules: NO_GITMODULES, base: ignore };
}

function refused(what: string): GitFailure {
  return { status: 128, stdout: "", stderr: `fatal: bad --ignore-submodules argument in ${what}\n` };
}

function failed(error: Error): GitFailure {
  return { status: null, stdout: "", stderr: "", error };
}

/**
 * Git's `diff` stdout for `diff`, from `stdout`, its stdout with {@link outsideSubmodules} in `top`: each submodule the
 * diff looks into whose worktree changed added, and with no `--ignore-submodules` option, each the config tells it to
 * ignore whole left out. The names keep Git's order (byte order of the paths). How it failed instead when a submodule
 * cannot be asked, as Git's diff fails then. An index that records no submodule leaves `stdout` as it is: one whose
 * file is found and read in process ({@link recordsNoSubmodule}) starts no Git to list it.
 */
export async function withChangedSubmodules(stdout: string, diff: NameDiff, top: DiffRepository, open: SubmoduleOpener): Promise<string | GitFailure> {
  if (top.index !== undefined && await recordsNoSubmodule(top.index)) return stdout;
  const listing = await top.ask(GITLINK_LISTING);
  if (typeof listing !== "string") return listing;
  const gitlinks = readGitlinks(listing);
  if (gitlinks.paths.length === 0) return stdout;
  const guarded = await guardedTop(top);
  return "ask" in guarded ? await changedSubmodules(stdout, { diff, gitlinks, top: guarded, open }) : guarded;
}

/** `top` with its places and its config, asked once its index is seen to record a submodule; how asking failed instead. */
async function guardedTop({ ask, place, listed }: DiffRepository): Promise<GuardedRepository | GitFailure> {
  const places = await place();
  if (!("top" in places)) return places;
  const entries = await listed();
  return "stderr" in entries ? entries : { ask, places, entries };
}

/** What {@link changedSubmodules} decides from: the diff, the submodules its index records, its repository and the opener. */
interface DiffSubmodules {
  readonly diff: NameDiff;
  readonly gitlinks: Gitlinks;
  readonly top: GuardedRepository;
  readonly open: SubmoduleOpener;
}

/**
 * {@link withChangedSubmodules} once the index is seen to record submodules. Every submodule is asked at once; the
 * answer is the one Git's diff, which asks them in index order, gives: the first failure in that order, else the names.
 */
async function changedSubmodules(stdout: string, { diff, gitlinks, top, open }: DiffSubmodules): Promise<string | GitFailure> {
  const named = new Set(stdout.split("\0").filter(name => name !== ""));
  const decided = decidedSubmodules(gitlinks, named, top.places.prefix, diff);
  if (decided.length === 0) return stdout;
  const rules = await topRules(top, gitlinks, diff);
  if (!("base" in rules)) return rules;
  const state: DiffState = { named, changed: false, rules, diff, top, open };
  // One the diff does not print is decided in a state of its own, whose names are none and go nowhere.
  const failures = await Promise.all(decided.map(async shown => await submoduleChange(shown, shown.printed ? state : { ...state, named: new Set() })));
  return failures.find(failure => failure !== undefined) ?? (state.changed ? namesText(stdout, state.named) : stdout);
}

/**
 * The submodules of `gitlinks` a diff decides on ({@link shownSubmodules}): each one Git's diff looks into, and a marked
 * one ({@link Gitlinks.marked}) only where Git's diff in Rerail `named` it, as its commit changed, so that its rules may
 * leave it out, as they leave it out of Git's own diff. Git reads no rule of a marked one whose commit did not change,
 * nor of one outside the folder of a `--relative` diff but where it decides on those ({@link NameDiff.decidesOutside}),
 * so where the diff decides on none no rule is read; where it decides on those, they are read, and fail as Git's diff
 * fails. Not decided: a marked one outside the folder, whose commit change the diff does not print. A Git before 2.56
 * reads its rules once its commit changed, and fails where it cannot read them (a `.gitmodules` it cannot read); Rerail
 * answers there.
 */
function decidedSubmodules(gitlinks: Gitlinks, named: ReadonlySet<string>, prefix: string, diff: NameDiff): Shown[] {
  return shownSubmodules(gitlinks.paths, prefix, diff).filter(shown => !gitlinks.marked.has(shown.path) || (shown.printed && named.has(shown.name)));
}

/** How the diff treats each submodule: as its option says, else as the config and `.gitmodules` of `top` say. */
async function topRules(top: GuardedRepository, gitlinks: Gitlinks, diff: NameDiff): Promise<IgnoreRules | GitFailure> {
  return diff.ignore === undefined ? await ignoreRules(top, gitlinks, diffBase(top.entries)) : overriding(top, diff.ignore);
}

/**
 * `names` as `git diff --name-only -z` prints them: in byte order, each ended by NUL, and each name Git printed in
 * `stdout` as often as it printed it, as it prints a path in conflict once for each side against the worktree.
 */
function namesText(stdout: string, names: ReadonlySet<string>): string {
  const printed = stdout.split("\0").filter(name => name !== "");
  const kept = new Set(printed);
  const listed = [...printed.filter(name => names.has(name)), ...[...names].filter(name => !kept.has(name))];
  return listed.sort(byteOrder).map(name => `${name}\0`).join("");
}

/** What deciding one submodule of a diff reads and changes. */
interface DiffState {
  readonly named: Set<string>;
  /** Whether a name was added or left out. */
  changed: boolean;
  readonly rules: IgnoreRules;
  readonly diff: NameDiff;
  readonly top: GuardedRepository;
  readonly open: SubmoduleOpener;
}

/** Names or leaves out `shown` in `state.named` as Git's diff would; how it failed instead, else undefined. */
async function submoduleChange(shown: Shown, state: DiffState): Promise<GitFailure | undefined> {
  const ignore = submoduleIgnore(state.rules, shown.path);
  if (ignore === undefined) return refused(`submodule.${shown.path}.ignore`);
  if (ignore === "all") leaveOut(state, shown.name);
  if (!askedOf(state, shown.name, ignore)) return undefined;
  const changed = await submoduleChanged({ top: state.top.places.top, path: shown.path }, ignore === "untracked", state.open, MAX_DEPTH);
  if (typeof changed !== "boolean") return changed;
  if (changed) addName(state, shown.name);
  return undefined;
}

/** Whether the diff asks the submodule it names `name` about its worktree: not named already, looked into, and listable. */
function askedOf(state: DiffState, name: string, ignore: SubmoduleIgnore): boolean {
  return !state.named.has(name) && lookedInto(ignore) && state.diff.listsModified;
}

function leaveOut(state: DiffState, name: string): void {
  if (state.named.delete(name)) state.changed = true;
}

function addName(state: DiffState, name: string): void {
  state.named.add(name);
  state.changed = true;
}

function lookedInto(ignore: SubmoduleIgnore): boolean {
  return ignore === "none" || ignore === "untracked";
}

/** Orders names as Git's index does: by the bytes of their UTF-8 form. */
function byteOrder(left: string, right: string): number {
  return Buffer.compare(Buffer.from(left), Buffer.from(right));
}

/** A submodule of a repository: the repository's top folder, and the submodule's path from it, as its index names it. */
export interface SubmodulePlace {
  readonly top: string;
  readonly path: string;
}

/**
 * Whether the submodule at `place` has a changed worktree as `is_submodule_modified` finds it: its `git status` lists
 * any entry, without untracked files when `untrackedLeftOut`. False when it is not checked out (no `.git`, one that is
 * neither a folder nor a regular file, or a `.git` file that cannot be opened or read, which Rerail meets only once
 * Git's own diff in Rerail read it, as that diff fails on one); how it failed when its `.git` names no repository or is
 * a file Git cannot read as one, as Git's diff fails then (for a `.git` file that names no repository, with the message
 * of Git before 2.56); true, with no Git started in it, when the guard cannot ask it ({@link UNASKED}).
 */
export async function submoduleChanged(place: SubmodulePlace, untrackedLeftOut: boolean, open: SubmoduleOpener, depth: number): Promise<boolean | GitFailure> {
  const folder = join(place.top, place.path);
  const gitFolder = submoduleGitFolder(folder, place.path);
  if (typeof gitFolder !== "string") return gitFolder ?? false;
  if (depth === 0) return failed(new Error(`Rerail follows submodules ${MAX_DEPTH} levels deep, and ${folder} is deeper`));
  const repository = await open(folder, gitFolder);
  if (repository === UNASKED) return true;
  return "ask" in repository ? await changedThroughGuard(repository, untrackedLeftOut, { open, depth }) : repository;
}

/** The most bytes of a `.git` file Git reads (`read_gitfile_gently`, 1 MiB): Git fails on a larger one, and so does Rerail. */
const MAX_GITFILE_BYTES = 1024 * 1024;

/**
 * The Git folder of the submodule checked out at `folder`, as `is_submodule_modified` finds it: `.git` when it is a
 * folder, else the folder a `.git` file's `gitdir: <path>` names, relative to `folder`. Undefined when there is no
 * `.git`, or it is neither a folder nor a regular file (a FIFO, a socket), which Git's diff never opens: the submodule
 * is not checked out, as Git's diff takes it. Undefined too when it went or cannot be opened or read, where Git's diff
 * fails instead ({@link gitfileText}): Rerail meets such a file only once Git's own diff in Rerail read it, and takes
 * the submodule as not checked out. How it failed for a `.git` file Git cannot read as one (it holds more than {@link MAX_GITFILE_BYTES}, no `gitdir:` or
 * no path), or a Git folder that holds no repository ({@link holdsRepository}), each of which fails Git's diff, with
 * Git's message (for a `.git` file that names no repository, the message of Git before 2.56), which names the
 * submodule by `path`, its path from its repository's top. Read once for each
 * question and never handed to Git as a file, so the guard's listing and the status after it open this one folder
 * whatever `.git` names by then.
 */
export function submoduleGitFolder(folder: string, path: string): string | GitFailure | undefined {
  const dotGit = join(folder, ".git");
  const stats = statOf(dotGit);
  if (stats?.isDirectory() === true) return holdsRepository(dotGit) ? dotGit : fatal(`'${path}/.git' not recognized as a git repository`);
  return stats?.isFile() === true ? namedGitFolder(folder, path, stats.size) : undefined;
}

/** Whether `gitFolder` holds a repository as Git's `is_git_directory` decides it, read in process ({@link heldRepository}). */
function holdsRepository(gitFolder: string): boolean {
  return heldRepository(gitFolder) !== undefined;
}

/**
 * `gitFolder`'s common directory, as Git's `get_common_dir` finds it, where it holds a repository, read in process by
 * the rules of git-folder.ts ({@link repositoryCommon}) with {@link GUARD_READS}.
 */
function heldRepository(gitFolder: string): HeldRepository | undefined {
  return runSync(repositoryCommon(gitFolder), GUARD_READS);
}

/**
 * The config file a Git started in the repository at `gitFolder` reads as the repository's own: `config` in its common
 * directory. Undefined when `gitFolder`, read again now, holds no repository ({@link holdsRepository}).
 */
export function repositoryConfig(gitFolder: string): string | undefined {
  const held = heldRepository(gitFolder);
  return held === undefined ? undefined : join(held.common, "config");
}

/**
 * The words a config file holds where it defines a filter driver (`[filter "x"]`, `[filter.x]`) or includes a file that
 * may (`[include]`, `[includeIf "..."]`): Git takes a section's name in any case, and a key only under its section.
 * They are matched anywhere in the text, not only at a line's start, since Git also opens a section after another one
 * on the same line. That costs a listing where the word stands in a key or value: a partial clone's config holds it in
 * `remote.<name>.partialclonefilter`, so a partial clone's config is still listed, as before the in-process reads.
 */
const DRIVER_SECTIONS = /filter|include/iu;
/** The most bytes of a repository's config file Rerail reads to see that it defines no driver; Git lists a larger one. */
const MAX_READ_CONFIG_BYTES = 64 * 1024;

/**
 * Whether the repository whose Git folder is `gitFolder` defines no filter driver in its own config, read in process
 * so that no Git starts to list it: its `config` ({@link repositoryConfig}) and its `config.worktree` are each absent
 * or hold no {@link DRIVER_SECTIONS} word. Its calls then need no driver set, as the guard sets none for a driver only
 * the person's config defines. False, so that Git lists the config, when `gitFolder` holds no repository now, or a
 * file cannot be read whole within {@link MAX_READ_CONFIG_BYTES}.
 */
export function definesNoDriver(gitFolder: string): boolean {
  const config = repositoryConfig(gitFolder);
  return config !== undefined && namesNoDriver(config) && namesNoDriver(join(gitFolder, "config.worktree"));
}

/** Whether the config file at `path` is absent, or holds no {@link DRIVER_SECTIONS} word. */
function namesNoDriver(path: string): boolean {
  const text = configText(path);
  return text !== undefined && !DRIVER_SECTIONS.test(text);
}

/**
 * The bytes of the config file at `path`, one byte to each character, and none when there is no file; undefined when
 * it is not a file, cannot be read, or holds more than {@link MAX_READ_CONFIG_BYTES}. It opens without waiting, so a
 * pipe put there holds no thread.
 */
function configText(path: string): string | undefined {
  const file = openedFile(path);
  if (typeof file !== "number") return file === "absent" ? "" : undefined;
  return readClosing(file, opened => readWithin(opened, MAX_READ_CONFIG_BYTES, fstatSync(opened).size, UNTIL_EMPTY)?.toString("latin1"));
}

/**
 * What `read` gives of the open file `file`, which it then closes; undefined when the read or the close fails, so a
 * file whose close fails is one that cannot be read and Git is asked, as before the in-process reads.
 */
function readClosing<T>(file: number, read: (file: number) => T): T | undefined {
  try {
    try {
      return read(file);
    } finally {
      closeSync(file);
    }
  } catch {
    return undefined;
  }
}

/** How Rerail opens a file of a Git folder to read it: without waiting (Windows has no O_NONBLOCK, and no pipe in a folder). */
const READ_WITHOUT_WAITING = constants.O_RDONLY | (constants.O_NONBLOCK ?? 0);

/**
 * The file at `path` opened to read, without waiting: a pipe a writer put there opens at once and, as no file, is not
 * read, so it holds no thread, where Git's own read of it would wait to the call's time limit. "absent" when there is
 * nothing at `path`, else undefined when it cannot be opened or is not a file.
 */
function openedFile(path: string): number | "absent" | undefined {
  let file: number;
  try {
    file = openSync(path, READ_WITHOUT_WAITING);
  } catch (error) {
    return (error as NodeJS.ErrnoException).code === "ENOENT" ? "absent" : undefined;
  }
  // Not a file: it is closed, and a close that fails changes nothing.
  return isFile(file) ? file : readClosing(file, () => undefined);
}

function isFile(file: number): boolean {
  try {
    return fstatSync(file).isFile();
  } catch {
    return false;
  }
}

/**
 * Whether a file may hold more after a read of it gave `got` of the `wanted` bytes it asked for, `read` bytes in all of
 * a file whose stat gave `size`.
 */
type MoreToRead = (got: number, wanted: number, read: number, size: number) => boolean;

/**
 * A config file is read until a read gives nothing: a mount (FUSE with direct_io, a network share) or a signal may cut
 * a read short before the end, and a driver section after the cut would go unseen.
 */
const UNTIL_EMPTY: MoreToRead = got => got > 0;

/**
 * A `.git` file is read as Git reads it (`read_in_full` of the size its stat gave): on after a read cut short, until a
 * read gives nothing or, once that size is read, fewer bytes than it asked for, so a file of that size takes one read.
 */
const UNTIL_SIZE: MoreToRead = (got, wanted, read, size) => got > 0 && (got === wanted || read < size);

/**
 * The bytes of the open file `file` to its end, read until `more` says it holds no more; undefined past `most`. The
 * buffer is sized from `size`, the file's size by its stat, at most `most` and one byte, and grows to that bound where
 * the file holds more by the read, so one that grew or was put in its place after its stat is still read to its end.
 */
function readWithin(file: number, most: number, size: number, more: MoreToRead): Buffer | undefined {
  let bytes = Buffer.alloc(Math.min(size, most) + 1);
  let read = 0;
  let wanted: number;
  let got: number;
  do {
    if (read === bytes.length) bytes = Buffer.concat([bytes], most + 1);
    wanted = bytes.length - read;
    got = readSync(file, bytes, read, wanted, null);
    read += got;
  } while (more(got, wanted, read, size) && read <= most);
  return read > most ? undefined : bytes.subarray(0, read);
}

/**
 * The reads the guard gives the rules of git-folder.ts, each at once, a file opened without waiting
 * ({@link openedFile}): a `commondir` that is not there names none, one that cannot be read fails the read.
 */
export const GUARD_READS: SyncGitReads = {
  // Follow a .git link. The synchronous readers need no distinction between a missing entry and an unreadable one.
  kind: path => listedKind(statOf(path)),
  text: path => (existsSync(path) ? textOf(path) : null),
  head: headOf,
  real: physicalPath,
  enter: enterable,
};

/** The `HEAD` at `path` as Git reads it (`validate_headref`): a link's target, or the file's first bytes ({@link headText}). */
function headOf(path: string): GitReads["head"] {
  const link = lstatOf(path)?.isSymbolicLink() === true ? linkOf(path) ?? "" : undefined;
  if (link !== undefined) return { link };
  const text = headText(path);
  return text === undefined ? undefined : { text };
}

/**
 * The first bytes of `path`, as many as Git reads of a `HEAD` (255), read on after a read cut short until a read gives
 * nothing, as Git's `read_in_full` reads; undefined when it is no file that can be read.
 */
function headText(path: string): string | undefined {
  const file = openedFile(path);
  if (typeof file !== "number") return undefined;
  return readClosing(file, opened => {
    const head = Buffer.alloc(255);
    let read = 0;
    let got: number;
    do {
      got = readSync(opened, head, read, head.length - read, null);
      read += got;
    } while (got > 0 && read < head.length);
    return head.toString("latin1", 0, read);
  });
}

/** Whether Git could enter `path` (`access(path, X_OK)`); on Windows, whether it is there. */
function enterable(path: string): boolean {
  try {
    accessSync(path, constants.X_OK);
    return true;
  } catch {
    return false;
  }
}

function lstatOf(path: string): Stats | undefined {
  try {
    return lstatSync(path);
  } catch {
    return undefined;
  }
}

function linkOf(path: string): string | undefined {
  try {
    return readlinkSync(path);
  } catch {
    return undefined;
  }
}

/**
 * The Git folder the `.git` file of `size` bytes by its stat in `folder` names from there ({@link namedFolder});
 * undefined when it is none by the read ({@link gitfileText}), and how it failed for one Git cannot read as a `.git`
 * file (too large, no `gitdir:` or no path), or that names a folder that holds no repository, with Git's message
 * (`read_gitfile_error_die`), for the last the message of Git before 2.56: it names the file `<path>/.git`, `path` the
 * submodule's path from its repository's top, and the folder named from there, as Git's diff joins them from the index.
 */
function namedGitFolder(folder: string, path: string, size: number): string | GitFailure | undefined {
  const dotGit = `${path}/.git`;
  const text = gitfileText(join(folder, ".git"), size, dotGit);
  if (typeof text !== "string") return text;
  const line = gitfileLine(text);
  if ("failure" in line) return fatal(`${line.failure}: ${dotGit}`);
  const { named } = line;
  const gitFolder = namedFolder(folder, named);
  return gitFolder !== undefined && holdsRepository(gitFolder) ? gitFolder : notARepository(namedPath(path, named));
}

function statOf(path: string): Stats | undefined {
  try {
    return statSync(path);
  } catch {
    return undefined;
  }
}

/**
 * The text of the `.git` file at `path`, of `size` bytes by its stat, read from the file opened ({@link openedFile}) to
 * at most {@link MAX_GITFILE_BYTES}, so a file put in its place after its stat is not read past that; how Git's diff
 * fails when it holds more, naming it `dotGit`. Undefined when it went, is no regular file by then, or cannot be opened or read. Git's diff opens a
 * submodule's `.git` to find its commit before it asks the submodule, and a `.git` it cannot open or read fails that
 * diff, Rerail's included, with Git's message; so Rerail meets one only where it became so after Git's diff read it.
 */
function gitfileText(path: string, size: number, dotGit: string): string | GitFailure | undefined {
  const file = openedFile(path);
  if (typeof file !== "number") return undefined;
  return readClosing(file, opened => readWithin(opened, MAX_GITFILE_BYTES, size, UNTIL_SIZE)?.toString("utf8") ?? fatal(`too large to be a .git file: '${dotGit}'`));
}

/** The text of the file at `path`, opened without waiting ({@link openedFile}); undefined when it is no file that can be read. */
function textOf(path: string): string | undefined {
  const file = openedFile(path);
  return typeof file === "number" ? readClosing(file, opened => readFileSync(opened, "utf8")) : undefined;
}

/** How a question fails in `gitFolder`, which holds no repository, as Git fails it. */
export function notARepository(gitFolder: string): GitFailure {
  return fatal(`not a git repository: ${gitFolder}`);
}

/** A question that fails as Git fails when it dies with `message`. */
function fatal(message: string): GitFailure {
  return { status: 128, stdout: "", stderr: `fatal: ${message}\n` };
}

/**
 * The most of a submodule's status Rerail reads: 64 KiB holds hundreds of entries. Git's diff lists a submodule whose
 * own status lists any entry, and Rerail's status lists more than that one only for submodules inside it that their
 * rules leave out (`ignore = all`), so a status past it is taken as changed: Git leaves the submodule out then only
 * where some hundreds of those were all that status listed.
 */
const STATUS_MOST_BYTES = 64 * 1024;

/**
 * Whether `failure` is a question's that printed past the most its asker takes ({@link Ask}) to its standard output:
 * past the cap on its error stream it listed nothing more, and fails as any question does.
 */
function pastMost(failure: GitFailure): boolean {
  const error = failure.error as (NodeJS.ErrnoException & { stream?: string }) | undefined;
  return error?.code === "ENOBUFS" && error.stream === "stdout";
}

/**
 * {@link submoduleChanged} for a submodule opened through the guard: its status, then the submodules inside it. The
 * status finds no renames: a partial clone fails rename detection on a blob it does not hold, as Rerail fetches none,
 * and a rename makes the submodule changed as surely as the deletion and addition it is listed as instead. A status
 * that prints past {@link STATUS_MOST_BYTES} lists entries, and the submodule is changed ({@link pastMost}).
 */
async function changedThroughGuard(
  repository: GuardedRepository, untrackedLeftOut: boolean, deeper: { open: SubmoduleOpener; depth: number },
): Promise<boolean | GitFailure> {
  const status = await repository.ask(["status", "--porcelain=2", "-z", "--no-renames", "--ignore-submodules=dirty", ...(untrackedLeftOut ? ["-uno"] : [])], STATUS_MOST_BYTES);
  if (typeof status !== "string") return pastMost(status) || status;
  const read = readStatus(status);
  // A submodule inside whose index differs from HEAD is listed whatever its rules: Git compares the index with HEAD so.
  return read.own || [...read.submodules.values()].some(entry => entry.staged) || await nestedChanged(repository, read, untrackedLeftOut, deeper);
}

/**
 * Whether a submodule inside `repository` makes it changed, as the `git status` Git runs in `repository` finds them: by
 * its own `ignore` rules, its base set by `diff.ignoreSubmodules` and whether that status lists untracked files.
 */
async function nestedChanged(
  repository: GuardedRepository, read: StatusRead, untrackedLeftOut: boolean, deeper: { open: SubmoduleOpener; depth: number },
): Promise<boolean | GitFailure> {
  const listing = await repository.ask(GITLINK_LISTING);
  if (typeof listing !== "string") return listing;
  const gitlinks = readGitlinks(listing);
  // That status looks into no marked submodule, and the ones whose index differs from HEAD made it changed already.
  const paths = gitlinks.paths.filter(path => !gitlinks.marked.has(path));
  if (paths.length === 0) return false;
  const rules = await ignoreRules(repository, gitlinks, statusBase(repository.entries, !untrackedLeftOut && showsUntracked(repository.entries)));
  if (!("base" in rules)) return rules;
  return await firstChanged(paths, { repository, read, rules, ...deeper });
}

/**
 * Whether any submodule at `paths` inside `nested.repository` makes it changed; how asking one failed instead. All are
 * asked at once, and the answer is the first in order that is not false, as Git's status, which asks them in turn, finds.
 */
async function firstChanged(paths: readonly string[], nested: Nested): Promise<boolean | GitFailure> {
  const answers = await Promise.all(paths.map(async path => await nestedSubmoduleChanged(path, nested)));
  return answers.find(changed => changed !== false) ?? false;
}

/** One submodule inside another, and what decides whether it changed. */
interface Nested {
  readonly repository: GuardedRepository;
  readonly read: StatusRead;
  readonly rules: IgnoreRules;
  readonly open: SubmoduleOpener;
  readonly depth: number;
}

/** Whether the submodule at `path` in `nested.repository` makes it changed; how asking it failed instead. */
async function nestedSubmoduleChanged(path: string, nested: Nested): Promise<boolean | GitFailure> {
  const ignore = submoduleIgnore(nested.rules, path);
  if (ignore === undefined) return refused(`submodule.${path}.ignore`);
  if (ignore === "all") return false;
  if (nested.read.submodules.get(path)?.moved === true) return true;
  if (!lookedInto(ignore)) return false;
  return await submoduleChanged({ top: nested.repository.places.top, path }, ignore === "untracked", nested.open, nested.depth - 1);
}
