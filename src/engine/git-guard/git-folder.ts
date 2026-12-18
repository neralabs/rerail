/**
 * Git's rules for the Git folder a checkout's `.git` names and the common Git folder a Git folder belongs to, the one
 * `git rev-parse --git-common-dir` names (setup.c's `read_gitfile_gently`, `get_common_dir_noenv` and
 * `is_git_directory`, Git 2.31 to 2.53). Every reader in src/ of a `.git` file's `gitdir:` line or a `commondir` takes them
 * from here, which `npm run check:git-folder-rules` holds:
 *
 * - A `gitdir:` line and a `commondir` name a folder by their text joined to the folder they sit in, never cleaned
 *   first ({@link namedPath}); the system resolves the joined path, so on Linux and macOS a link is followed before the
 *   `..` after it, as Git's `strbuf_realpath` follows it.
 * - A `.git` folder, or a link to one, is the Git folder as written, and `commondir` is read in every Git folder.
 * - A folder is a Git folder only with a `HEAD` Git takes and an `objects` and a `refs` it can enter in its common
 *   folder.
 *
 * Each rule is a list of steps that asks for every read it makes ({@link GitReads}), so the daemon answers them without
 * blocking its thread ({@link DAEMON_READS}) and the Git call guard answers them at once with its own reads, through the
 * same rules.
 */
import type { Dirent } from "node:fs";
import { access, constants, type FileHandle, lstat, open, readlink, realpath, stat } from "node:fs/promises";
import { join, resolve } from "node:path";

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
type AsyncGitReads = { readonly [P in ReadKind]: (path: string) => Promise<GitReads[P]> };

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
async function runAsync<T>(steps: GitSteps<T>, reads: AsyncGitReads = DAEMON_READS): Promise<T> {
  let step = steps.next();
  while (step.done !== true) step = steps.next(await reads[step.value.read](step.value.path));
  return step.value;
}

/** A path Git takes as absolute (`is_absolute_path`): from the root, and on Windows from a drive (`C:`) too. */
const GIT_ABSOLUTE = process.platform === "win32" ? /^(?:[\\/]|[A-Za-z]:)/u : /^\//u;

/** The path a Git file's `named` names from the folder `base`, as Git joins it: `base/named` as text, or `named` when absolute. */
function namedPath(base: string, named: string): string {
  return GIT_ABSOLUTE.test(named) ? named : `${base}/${named}`;
}

/** The line ends Git takes off the end of a `.git` file's or a `commondir`'s text. */
const LINE_ENDS = /[\r\n]+$/u;
const commonName = (text: string): string => text.replace(LINE_ENDS, "");
const GITFILE_START = "gitdir: ";

/** How Git refuses a `.git` file's text, in its own words (`read_gitfile_error_die`). */
type GitfileFailure = "invalid gitfile format" | "no path in gitfile";

/**
 * The path a `.git` file's text names (`read_gitfile_gently`): after `gitdir: `, its line ends taken off; or how Git
 * refuses it: with no `gitdir: ` first, or no path after it.
 */
function gitfileLine(text: string): { readonly named: string } | { readonly failure: GitfileFailure } {
  if (!text.startsWith(GITFILE_START)) return { failure: "invalid gitfile format" };
  const named = text.slice(GITFILE_START.length).replace(LINE_ENDS, "");
  return named === "" ? { failure: "no path in gitfile" } : { named };
}

/** The path a `.git` file's text names ({@link gitfileLine}); none where Git refuses it, or where it could not be read. */
function gitfileNames(text: string | null | undefined): string | undefined {
  const line = typeof text === "string" ? gitfileLine(text) : undefined;
  return line !== undefined && "named" in line ? line.named : undefined;
}

/** The file of the Git folder `gitFolder` that names its common Git folder, when it is a linked worktree's. */
function commondirAt(gitFolder: string): string {
  return join(gitFolder, "commondir");
}

/** A submodule's repository, or Git's diagnostic with the path relative to the enclosing checkout. */
export function* gitfileRepository(folder: string, text: string, path: string): GitSteps<
  { readonly gitFolder: string } | { readonly failure: GitfileFailure } | { readonly refused: string }, RepositoryRead
> {
  const line = gitfileLine(text);
  if ("failure" in line) return line;
  const gitFolder = yield* ask("real", namedPath(folder, line.named));
  if (gitFolder !== undefined && (yield* repositoryCommon(gitFolder)) !== undefined) return { gitFolder };
  return { refused: namedPath(path, line.named) };
}

/** The HEAD reader and catalog compare Git's spelling on Windows. Elsewhere Git takes the real path. */
function folderSpelling<T>(base: string, named: string, real: (path: string) => T): string | T {
  return process.platform === "win32" ? resolve(base, named) : real(namedPath(base, named));
}

/** The checkout's folders before validation. The HEAD reader supplies its own bounded, no-follow file reads. */
export async function checkoutLayout(folder: string, read: AsyncGitReads["text"]): Promise<
  { readonly gitDir: string; readonly commonDir: string } | undefined
> {
  const entry = join(folder, ".git");
  const text = await read(entry);
  const gitDir = text === null ? await directoryAt(entry) : await folderFromFile(folder, text);
  if (gitDir === undefined) return undefined;
  const commonDir = await layoutCommon(gitDir, await read(commondirAt(gitDir)));
  return commonDir === undefined ? undefined : { gitDir, commonDir };
}

async function layoutCommon(gitDir: string, text: GitReads["text"]): Promise<string | undefined> {
  if (text === null) return gitDir;
  const named = text === undefined ? undefined : commonName(text);
  return named ? await folderSpelling(gitDir, named, DAEMON_READS.real) : undefined;
}

async function directoryAt(path: string): Promise<string | undefined> {
  return await kindAt(path) === "folder" ? path : undefined;
}

async function folderFromFile(folder: string, text: string | undefined): Promise<string | undefined> {
  const named = gitfileNames(text);
  return named === undefined ? undefined : await folderSpelling(folder, named, DAEMON_READS.real);
}

type PlacementFile = { readonly text: string };
interface PlacementReads {
  readonly fileText: (path: string) => PlacementFile | "none" | undefined;
  readonly accepts: (path: string) => boolean;
  readonly writtenForm: (path: string) => "absolute" | "relative" | undefined;
  readonly real: SyncGitReads["real"];
}

/**
 * Resolve a `.git` file or a known spelling only in the two forms Git writes. Neither has `..` after a name.
 * A relative name starts at the checkout's real location. The target need not exist: the catalog checks for pruning.
 * Null means no name, undefined a spelling or location to leave to Git.
 */
export function gitFolderForPlacement(folder: string, file: PlacementFile | string, reads: PlacementReads): string | null | undefined {
  const named = typeof file === "string" ? file : gitfileNames(file.text);
  if (named === undefined || !reads.accepts(named)) return null;
  return placeWrittenFolder(folder, named, reads);
}

function placeWrittenFolder(folder: string, named: string, reads: PlacementReads): string | undefined {
  const form = reads.writtenForm(named);
  if (form === "absolute") return resolve(named);
  const real = form === "relative" ? reads.real(folder) : undefined;
  return real === undefined ? undefined : resolve(real, named);
}

/** Resolve the common folder and keep the same read for the catalog's stamp and raw placement facts. */
export function commonForPlacement(gitFolder: string, reads: PlacementReads) {
  const read = reads.fileText(commondirAt(gitFolder));
  const named = typeof read === "object" ? commonName(read.text) : undefined;
  const stamp = named !== undefined && reads.accepts(named) ? named : undefined;
  const linked = stamp === undefined ? undefined : folderSpelling(gitFolder, stamp, reads.real);
  return { read, linked, stamp };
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
  return yield* commonNamed(gitFolder, yield* ask("text", commondirAt(gitFolder)));
}

/**
 * {@link repositoryCommon} of `gitFolder` past its `HEAD`, its `commondir` holding `named`: null where it has none, so
 * `gitFolder` is its own common Git folder; undefined where it could not be read.
 */
function* commonNamed(gitFolder: string, named: GitReads["text"]): GitSteps<HeldRepository | undefined, RepositoryRead> {
  if (named === undefined) return undefined;
  const common = named === null ? gitFolder : yield* ask("real", namedPath(gitFolder, commonName(named)));
  return common !== undefined && (yield* holdsObjects(common)) ? { common, linked: named !== null } : undefined;
}

/** Whether Git can enter an `objects` and a `refs` in the common Git folder `common`. */
function* holdsObjects(common: string): GitSteps<boolean, RepositoryRead> {
  return (yield* ask("enter", join(common, "objects"))) && (yield* ask("enter", join(common, "refs")));
}

/**
 * A checkout's own Git folder, its common Git folder by its real path, and whether it is a linked worktree's;
 * "absent" where there is no `.git`; "gone" where a `.git` file names a folder that is not there, as after
 * `git worktree prune`; "unknown" for any other `.git` Git takes for no repository, or that cannot be read.
 */
export type CheckoutGit = (HeldRepository & { readonly own: string }) | "absent" | "gone" | "unknown";

/** The Git folder a checkout's `.git` names, or what {@link CheckoutGit} says of a `.git` that names none. */
type NamedGitFolder = { readonly gitFolder: string } | Exclude<CheckoutGit, HeldRepository>;

/** {@link CheckoutGit} for the checkout at `folder`, its `.git` of the kind `known` where a listing already gave it. */
export function* checkoutGit(folder: string, known?: EntryKind): GitSteps<CheckoutGit> {
  const named = yield* checkoutGitFolder(folder, known);
  return typeof named === "object" ? yield* checkoutCommon(named.gitFolder) : named;
}

/**
 * The Git folder the `.git` of the checkout at `folder` names, its kind `known` where a listing already gave it: a
 * `.git` folder, or a link to one, as written; a `.git` file's by its real path.
 */
export function* checkoutGitFolder(folder: string, known?: EntryKind): GitSteps<NamedGitFolder> {
  const dotGit = join(folder, ".git");
  const kind = known ?? (yield* ask("kind", dotGit));
  if (kind === "folder") return { gitFolder: dotGit };
  if (kind === "file") return yield* gitfileFolder(folder, yield* ask("text", dotGit));
  return kind === "absent" ? "absent" : "unknown";
}

/** {@link checkoutGitFolder} for the checkout at `folder` whose `.git` file holds `text`. */
function* gitfileFolder(folder: string, text: GitReads["text"]): GitSteps<NamedGitFolder> {
  const named = gitfileNames(text);
  if (named === undefined) return "unknown";
  const gitFolder = yield* ask("real", namedPath(folder, named));
  if (gitFolder !== undefined) return { gitFolder };
  return (yield* ask("kind", namedPath(folder, named))) === "absent" ? "gone" : "unknown";
}

/**
 * The common Git folder of the checkout at `folder`, by its real path, where Git takes the checkout for a linked
 * worktree: its Git folder has a `commondir` and holds a repository ({@link repositoryCommon}); undefined for any other.
 * The `commondir` is read first, since a Git folder without one is its own common Git folder: one read settles a
 * repository nested in a walk.
 */
function* linkedCommon(folder: string, known?: EntryKind): GitSteps<string | undefined> {
  const named = yield* checkoutGitFolder(folder, known);
  if (typeof named !== "object") return undefined;
  const commondir = yield* ask("text", commondirAt(named.gitFolder));
  if (typeof commondir !== "string" || !takesHead(yield* ask("head", join(named.gitFolder, "HEAD")))) return undefined;
  return (yield* commonNamed(named.gitFolder, commondir))?.common;
}

/** {@link repositoryCommon} of a checkout's Git folder, its common Git folder by its real path. */
function* checkoutCommon(gitFolder: string): GitSteps<CheckoutGit> {
  const held = yield* repositoryCommon(gitFolder);
  const common = held === undefined ? undefined : yield* ask("real", held.common);
  return held === undefined || common === undefined ? "unknown" : { own: gitFolder, common, linked: held.linked };
}

/** The kind given by a listing or a stat. A link in a listing needs a stat, since Git follows it. */
export function listedKind(entry: Pick<Dirent, "isDirectory" | "isFile"> | undefined): EntryKind {
  if (entry?.isDirectory() === true) return "folder";
  return entry?.isFile() === true ? "file" : undefined;
}

/** {@link checkoutGit} of the checkout at `folder`, read off the caller's thread. */
export async function checkoutGitFolders(folder: string, known?: EntryKind): Promise<CheckoutGit> {
  return await runAsync(checkoutGit(folder, known));
}

/** {@link linkedCommon} of the checkout at `folder`, read off the caller's thread. */
export async function linkedWorktreeCommon(folder: string, known?: EntryKind): Promise<string | undefined> {
  return await runAsync(linkedCommon(folder, known));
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

/** How the daemon opens a file to read it: without waiting (Windows has no O_NONBLOCK), so a pipe put there holds no thread. */
const READ_WITHOUT_WAITING = constants.O_RDONLY | (constants.O_NONBLOCK ?? 0);

/** The bytes Git reads of a `HEAD` (`validate_headref`). */
const HEAD_BYTES = 255;

/**
 * The most the daemon reads of a `.git` file or a `commondir`: 1 MiB, Git's own bound on a `.git` file (setup.c's
 * `max_file_size`: a larger one is "too large to be a .git file"). A `commondir` Git writes holds one path, so one past
 * it reads as one that cannot be read, and the walk, which reads one in every Git folder it meets, holds no more.
 */
const TEXT_BYTES = 1 << 20;

/**
 * The bytes of the regular file at `path`, as many as `length` takes of its size (none where it gives undefined): what
 * is there is read by one `stat` first, a link followed, so a pipe or a device is never opened, and a `.git` file whose
 * kind a listing gave costs no `lstat`. Null where nothing is there; undefined where it is no regular file, or cannot
 * be read whole.
 */
async function fileStart(path: string, length: (size: number) => number | undefined): Promise<Buffer | null | undefined> {
  const found = await stat(path).catch(absentOr);
  if (typeof found !== "object") return found === "absent" ? null : undefined;
  if (!found.isFile()) return undefined;
  const handle = await open(path, READ_WITHOUT_WAITING).catch(() => undefined);
  return handle === undefined ? undefined : await readStart(handle, length);
}

/** {@link fileStart} of the file open at `handle`, which it closes; a pipe put there after the check is not read. */
async function readStart(handle: FileHandle, length: (size: number) => number | undefined): Promise<Buffer | undefined> {
  try {
    const stats = await handle.stat();
    const wanted = stats.isFile() ? length(stats.size) : undefined;
    if (wanted === undefined) return undefined;
    const { bytesRead, buffer } = await handle.read(Buffer.alloc(wanted), 0, wanted, 0);
    return bytesRead === wanted ? buffer : undefined;
  } catch {
    return undefined;
  } finally {
    await handle.close().catch(() => undefined);
  }
}

/** The text of the `.git` file or `commondir` at `path` ({@link fileStart}); none past {@link TEXT_BYTES}. */
async function textAt(path: string): Promise<GitReads["text"]> {
  const bytes = await fileStart(path, size => (size > TEXT_BYTES ? undefined : size));
  return bytes ? bytes.toString("utf8") : bytes;
}

/** The `HEAD` at `path`: its link's target, or the first {@link HEAD_BYTES} bytes of the file ({@link fileStart}). */
async function headAt(path: string): Promise<GitReads["head"]> {
  const link = await readlink(path).catch(() => undefined);
  if (link !== undefined) return { link };
  const bytes = await fileStart(path, size => Math.min(size, HEAD_BYTES));
  return bytes ? { text: bytes.toString("latin1") } : undefined;
}

/** The daemon's reads: each waits off its thread, so a share that does not answer holds one pool thread. */
const DAEMON_READS: AsyncGitReads = {
  kind: kindAt,
  text: textAt,
  head: headAt,
  real: async path => await realpath(path).catch(() => undefined),
  enter: async path => await access(path, constants.X_OK).then(() => true, () => false),
};
