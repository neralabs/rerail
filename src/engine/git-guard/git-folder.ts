/**
 * Git's rules for the Git folder a checkout's `.git` names and the common Git folder a Git folder belongs to, the one
 * `git rev-parse --git-common-dir` names (setup.c's `read_gitfile_gently`, `get_common_dir_noenv` and
 * `is_git_directory`, Git 2.31 to 2.53). Every reader of a common Git folder in process takes them from here:
 *
 * - A `gitdir:` line and a `commondir` name a folder by their text joined to the folder they sit in, never cleaned
 *   first ({@link namedPath}); the system resolves the joined path, so on Linux and macOS a link is followed before the
 *   `..` after it, as Git's `strbuf_realpath` follows it.
 * - A `.git` folder, or a link to one, is the Git folder as written, and `commondir` is read in every Git folder.
 * - A folder is a Git folder only with a `HEAD` Git takes and an `objects` and a `refs` it can enter in its common
 *   folder.
 *
 * Each rule is a list of steps that asks for every read it makes ({@link GitReads}), so the daemon answers them without
 * blocking its thread ({@link FILE_READS}) and the Git call guard answers them at once with its own reads, through the
 * same rules.
 */
import type { Dirent } from "node:fs";
import { access, constants, lstat, open, readFile, readlink, realpath, stat } from "node:fs/promises";
import { join } from "node:path";

/** What is at a path, links followed: "absent" where nothing is; undefined where it cannot be read. */
export type EntryKind = "folder" | "file" | "other" | "absent" | undefined;

/** What each read a step asks for gives. */
export interface GitReads {
  readonly kind: EntryKind;
  /** A file's text; null where there is no file; undefined where it cannot be read. */
  readonly text: string | null | undefined;
  /** A `HEAD`: a link's target, or the file's first bytes (Git reads 255); undefined where it is neither. */
  readonly head: { readonly link: string } | { readonly text: string } | undefined;
  /** The path with every link in it resolved as the system resolves it for Git; undefined where it cannot be. */
  readonly real: string | undefined;
  /** Whether Git could enter the folder (`access(path, X_OK)`); on Windows, whether it is there. */
  readonly enter: boolean;
}

type ReadKind = keyof GitReads;
/** The reads a Git folder's own rules make ({@link repositoryCommon}): only a checkout's rules ask what its `.git` is. */
export type RepositoryRead = Exclude<ReadKind, "kind">;

type Read<K extends ReadKind> = { readonly [P in K]: { readonly read: P; readonly path: string } }[K];

/** A rule's steps: each read of the kinds `K` it asks for, answered by the reader of that kind, and its answer at the end. */
export type GitSteps<T, K extends ReadKind = ReadKind> = Generator<Read<K>, T, unknown>;

/** The reads of the kinds `K` a caller that cannot wait gives the rules. */
export type SyncGitReads<K extends ReadKind = ReadKind> = { readonly [P in K]: (path: string) => GitReads[P] };
/** The reads a caller that waits off its thread gives the rules. */
export type AsyncGitReads = { readonly [P in ReadKind]: (path: string) => Promise<GitReads[P]> };

function* ask<K extends ReadKind>(read: K, path: string): GitSteps<GitReads[K], K> {
  // `runSync` and `runAsync` answer each read with the reader its `read` names, so the answer is of that kind.
  return (yield { read, path } as Read<K>) as GitReads[K];
}

/** `steps` run to their answer, each read answered at once by `reads`. */
export function runSync<T, K extends ReadKind>(steps: GitSteps<T, K>, reads: SyncGitReads<K>): T {
  let step = steps.next();
  while (step.done !== true) step = steps.next(reads[step.value.read](step.value.path));
  return step.value;
}

/** `steps` run to their answer, each read answered by `reads` off the caller's thread. */
export async function runAsync<T>(steps: GitSteps<T>, reads: AsyncGitReads = FILE_READS): Promise<T> {
  let step = steps.next();
  while (step.done !== true) step = steps.next(await reads[step.value.read](step.value.path));
  return step.value;
}

/** A path Git takes as absolute (`is_absolute_path`): from the root, and on Windows from a drive (`C:`) too. */
const GIT_ABSOLUTE = process.platform === "win32" ? /^(?:[\\/]|[A-Za-z]:)/u : /^\//u;

/** The path a Git file's `named` names from the folder `base`, as Git joins it: `base/named` as text, or `named` when absolute. */
export function namedPath(base: string, named: string): string {
  return GIT_ABSOLUTE.test(named) ? named : `${base}/${named}`;
}

/** Whether Git takes a `HEAD` read as `head` (`validate_headref`): a link into `refs/`, `ref: refs/…`, or an object id first. */
function takesHead(head: GitReads["head"]): boolean {
  if (head === undefined) return false;
  return "link" in head ? head.link.startsWith("refs/") : /^ref:[ \t\n\r]*refs\//u.test(head.text) || /^[0-9a-fA-F]{40}/u.test(head.text);
}

/** A Git folder's common Git folder, and whether a `commondir` named it, as a linked worktree's Git folder's does. */
export interface HeldRepository {
  readonly common: string;
  readonly linked: boolean;
}

/**
 * The common Git folder of `gitFolder` where it holds a repository as Git's `is_git_directory` decides it: a `HEAD` Git
 * takes, then the folder its `commondir` names from it, else `gitFolder` as given, holding an `objects` and a `refs`
 * Git can enter. Undefined where it holds none, or a read fails.
 */
export function* repositoryCommon(gitFolder: string): GitSteps<HeldRepository | undefined, RepositoryRead> {
  if (!takesHead(yield* ask("head", join(gitFolder, "HEAD")))) return undefined;
  const named = yield* ask("text", join(gitFolder, "commondir"));
  if (named === undefined) return undefined;
  const common = named === null ? gitFolder : yield* ask("real", namedPath(gitFolder, named.replace(/[\r\n]+$/u, "")));
  return common !== undefined && (yield* holdsObjects(common)) ? { common, linked: named !== null } : undefined;
}

/** Whether Git can enter an `objects` and a `refs` in the common Git folder `common`. */
function* holdsObjects(common: string): GitSteps<boolean, RepositoryRead> {
  return (yield* ask("enter", join(common, "objects"))) && (yield* ask("enter", join(common, "refs")));
}

/**
 * What the `.git` of a checkout gives: its common Git folder by its real path, and whether it is a linked worktree's;
 * "absent" where there is no `.git`; "gone" where a `.git` file names a folder that is not there, as after
 * `git worktree prune`; "unknown" for any other `.git` Git takes for no repository, or that cannot be read.
 */
export type CheckoutGit = HeldRepository | "absent" | "gone" | "unknown";

/** The path a `.git` file's text names (`read_gitfile_gently`): after `gitdir: `, its line ends taken off; none if empty. */
function gitfileNames(text: GitReads["text"]): string | undefined {
  if (typeof text !== "string" || !text.startsWith("gitdir: ")) return undefined;
  const named = text.slice("gitdir: ".length).replace(/[\r\n]+$/u, "");
  return named === "" ? undefined : named;
}

/** {@link CheckoutGit} for the checkout at `folder`, its `.git` of the kind `known` where a listing already gave it. */
export function* checkoutGit(folder: string, known?: EntryKind): GitSteps<CheckoutGit> {
  const dotGit = join(folder, ".git");
  const kind = known ?? (yield* ask("kind", dotGit));
  if (kind === "folder") return yield* checkoutCommon(dotGit);
  if (kind === "file") return yield* gitfileCommon(folder, yield* ask("text", dotGit));
  return kind === "absent" ? "absent" : "unknown";
}

/** {@link CheckoutGit} for the checkout at `folder` whose `.git` file holds `text`. */
function* gitfileCommon(folder: string, text: GitReads["text"]): GitSteps<CheckoutGit> {
  const named = gitfileNames(text);
  if (named === undefined) return "unknown";
  const gitFolder = yield* ask("real", namedPath(folder, named));
  if (gitFolder !== undefined) return yield* checkoutCommon(gitFolder);
  return (yield* ask("kind", namedPath(folder, named))) === "absent" ? "gone" : "unknown";
}

/** {@link repositoryCommon} of a checkout's Git folder, its common Git folder by its real path. */
function* checkoutCommon(gitFolder: string): GitSteps<CheckoutGit> {
  const held = yield* repositoryCommon(gitFolder);
  const common = held === undefined ? undefined : yield* ask("real", held.common);
  return held === undefined || common === undefined ? "unknown" : { common, linked: held.linked };
}

/** The kind a listing's `entry` gives without a read: a link's is read, since Git follows it. */
export function listedKind(entry: Dirent | undefined): EntryKind {
  if (entry?.isDirectory() === true) return "folder";
  return entry?.isFile() === true ? "file" : undefined;
}

/** {@link checkoutGit} of the checkout at `folder`, read off the caller's thread. */
export async function checkoutGitFolders(folder: string, known?: EntryKind): Promise<CheckoutGit> {
  return await runAsync(checkoutGit(folder, known));
}

/** What a failed read's error says of its path: nothing there, or no answer. */
function absentOr(error: unknown): EntryKind {
  const code = error instanceof Error && "code" in error ? error.code : undefined;
  return code === "ENOENT" || code === "ENOTDIR" ? "absent" : undefined;
}

/** What is at `path`, read with `lstat` first and a link followed, as Git's `stat` follows it. */
async function kindAt(path: string): Promise<EntryKind> {
  try {
    const entry = await lstat(path);
    const target = entry.isSymbolicLink() ? await stat(path) : entry;
    return target.isDirectory() ? "folder" : target.isFile() ? "file" : "other";
  } catch (error) {
    return absentOr(error);
  }
}

/** How the daemon opens a `HEAD` to read it: without waiting (Windows has no O_NONBLOCK), so a pipe holds no thread. */
const READ_WITHOUT_WAITING = constants.O_RDONLY | (constants.O_NONBLOCK ?? 0);

/** The `HEAD` at `path`: its link's target, or the first 255 bytes of the file. */
async function headAt(path: string): Promise<GitReads["head"]> {
  const link = await readlink(path).catch(() => undefined);
  if (link !== undefined) return { link };
  const handle = await open(path, READ_WITHOUT_WAITING).catch(() => undefined);
  if (handle === undefined) return undefined;
  try {
    if (!(await handle.stat()).isFile()) return undefined;
    const { bytesRead, buffer } = await handle.read(Buffer.alloc(255), 0, 255, 0);
    return { text: buffer.toString("latin1", 0, bytesRead) };
  } catch {
    return undefined;
  } finally {
    await handle.close().catch(() => undefined);
  }
}

/** The daemon's reads: each waits off its thread, so a share that does not answer holds one pool thread. */
export const FILE_READS: AsyncGitReads = {
  kind: kindAt,
  text: async path => await readFile(path, "utf8").catch((error: unknown) => (absentOr(error) === "absent" ? null : undefined)),
  head: headAt,
  real: async path => await realpath(path).catch(() => undefined),
  enter: async path => await access(path, constants.X_OK).then(() => true, () => false),
};
