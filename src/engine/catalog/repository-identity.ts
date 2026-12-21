import { isUtf8 } from "node:buffer";
import { createHash, randomUUID } from "node:crypto";
import {
  existsSync,
  chmodSync,
  closeSync,
  constants as fsConstants,
  fstatSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  readSync,
  statSync,
} from "node:fs";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { linkNewFileSync } from "../file-replace.js";
import { checkoutRealpath, physicalPath, storedForm, storedPath, withinCheckout } from "./checkout-control.js";
import { checkoutRecords } from "./checkouts/checkout-removal.js";
import {
  filePlacementInputs,
  forgetGoneConfigs,
  gitEntryFacts,
  isBareCommonDirectory,
  linkedWorktreeFromFiles,
  lookupEnvironment,
  placementInputs,
  realOf,
  searchedIn,
  searchStep,
  worktreeGitFolderGone,
  type PlacementInputs,
} from "./checkouts/git-placement.js";
import { foldersGitSearches } from "./checkouts/git-search.js";
import { forgetGoneSubmodules } from "./checkouts/declared-submodules.js";
import {
  forgetGoneRemotes,
  keepRemote,
  keptRemote,
  remoteSource,
  remoteSourceWithoutBlocking,
  type RemoteAddress,
  type RemoteSource,
} from "./checkouts/kept-remote.js";
import { type GitCouldNotAnswerError, LEGACY_ID_ARGS, LOCATE_ARGS, legacyIdAnswer, locateAnswer } from "./checkouts/git-locate.js";
import { openNoFollowSync } from "../no-follow.js";
import { GitUnavailableError, gitText, runGit, runGitAsync, runGitBytes, sharedRead, type GitReadOptions, type GitReads, type GitResult, type SharedRead } from "../git.js";
import type { RepositoryKey } from "./repository-model.js";

/** Where a checkout keeps its clone id, and which checkout it is. */
export interface RepositoryIdentityLocation {
  git: boolean;
  /** The checkout's top folder: the main checkout's, or a linked worktree's own. */
  workspaceRoot: string;
  identityPath: string;
  /**
   * False only for a linked worktree: one Git places, or one whose Git folder is gone
   * ({@link RepositoryIdentityLocation.gitFolderGone}). Any other folder outside Git is its own main checkout.
   */
  main: boolean;
  /** Set only outside Git, on a linked worktree whose Git folder was gone as this answer was read ({@link worktreeGitFolderGone}). */
  gitFolderGone?: true;
  /**
   * Set only outside Git, when the Git asked gave no answer (it could not start, ran past its time limit, was killed or
   * failed otherwise): the folder reads as outside Git for this ask alone, and whatever would record or keep an answer
   * from it refuses to ({@link resolveCloneId}, the map of which checkout owns a file).
   */
  unanswered?: GitCouldNotAnswerError;
}

function nonGitLocation(requested: string, gitFolderGone = false): RepositoryIdentityLocation {
  const location = { git: false, workspaceRoot: requested, identityPath: join(requested, ".rerail", "repository-id"), main: true };
  return gitFolderGone ? { ...location, main: false, gitFolderGone } : location;
}

/** The file in Git's common metadata directory that holds a clone's id, shared by every linked worktree. */
export const GIT_IDENTITY_FILE = "rerail-repository-id";

/**
 * Where `requested` is by Git's answer `result` ({@link locateAnswer}), or by the disk where no Git ran (`result`
 * undefined: Git would find none, `none`, or is not installed). Where Git ran and gave no answer it is outside Git for
 * this ask, carrying `locateAnswer`'s error ({@link RepositoryIdentityLocation.unanswered}); a read its owner stopped
 * (`signal` aborted) reads as outside Git with none, as before, and is kept by nothing.
 */
function locatedFrom(requested: string, result: GitResult | undefined, none: "outside" | "gone" | undefined, signal?: AbortSignal): RepositoryIdentityLocation {
  const stopped = signal?.aborted === true && result?.status !== 0;
  const answer = result === undefined || stopped ? undefined : locateAnswer(requested, result);
  if (answer?.kind === "placed") return gitLocation(requested, answer.printed);
  const outside = nonGitLocation(requested, none === "gone");
  return answer?.kind === "no-answer" ? { ...outside, unanswered: answer.error } : outside;
}

/**
 * Git's answers for the folders it took for their own checkout's top level, each kept while what Git read to give it,
 * the real paths it printed and whether Git takes the folders for the user's are unchanged
 * ({@link PlacementInputs.stamp}): a daemon asks after every registered worktree each time a repository starts, in every
 * session's runtime, and once a checkout is recorded every runtime asks again. Each holds the answer's common Git folder
 * in its {@link storedForm} too, read with the placement inputs ({@link forgetGone}).
 */
const heldTopLevels = new Map<string, HeldTopLevel>();
checkoutRecords(heldTopLevels);

/** Git's answer for a folder it took for its own checkout's top level, kept under that folder's placement inputs ({@link heldTopLevels}). */
interface HeldTopLevel {
  readonly stamp: string;
  readonly location: RepositoryIdentityLocation;
  readonly common: string;
}

/**
 * The common Git folders of the checkouts Git placed in this process, by real path, each with the identity the folder
 * had then ({@link folderIdentity}): Git read that repository's format and took its folders. A repository made later at
 * the same path is another folder, which Git has not placed.
 */
const gitPlacedCommons = new Map<string, string>();

/**
 * A folder's identity on its volume, or a file's: its file id, in `bigint`, which holds an NTFS file id whole, and when
 * it was made, so a folder removed and made again at its path is another one (Linux file systems give a freed file id
 * out again; NTFS keeps a name's creation time for a while after the name is removed). Undefined when it cannot be read.
 */
export function folderIdentity(folder: string): string | undefined {
  try {
    const stats = lstatSync(folder, { bigint: true });
    return `${stats.ino}:${stats.birthtimeNs}`;
  } catch {
    return undefined;
  }
}

/** Whether Git placed a checkout of the repository whose common Git folder is `common`, a real path, as it is now. */
function gitPlaced(common: string): boolean {
  const placed = gitPlacedCommons.get(common);
  return placed !== undefined && placed === folderIdentity(common);
}

/**
 * Where `workspace`'s clone id lives: {@link GIT_IDENTITY_FILE} in Git's common metadata directory, shared by every
 * linked worktree, or `.rerail/repository-id` outside Git (or when Git is not installed). A folder that holds a `.git`
 * entry is answered as Git last answered while what Git reads there is unchanged, a linked worktree of a repository
 * Git placed a checkout of is answered from its files ({@link linkedWorktreeFromFiles}), and a folder below a top level
 * answered so is answered as Git last answered for it while what Git's search reads up to that top level is unchanged
 * ({@link keptBelowTop}); every other folder, and every case those files do not decide, is asked of Git. Where the Git
 * asked gives no answer (it could not start, ran past its time limit, was killed or failed otherwise) the folder reads
 * as outside Git for this call, nothing is kept, and the answer carries the reason
 * ({@link RepositoryIdentityLocation.unanswered}), so the next call asks Git again.
 */
export function repositoryIdentityLocation(workspace: string): RepositoryIdentityLocation {
  return placed(resolve(workspace), false);
}

/**
 * {@link repositoryIdentityLocation} of `requested`. A kept answer serves while its stamp is unchanged, and for folders Git
 * does not take for the user's only when `lastAnswer` is set: Git takes those through `safe.directory`, so each placement
 * of one asks Git, and Git's last acceptance there serves the worktree registry until the next. The registry
 * (`lastAnswer`) also takes Git's acceptances of folders the files cannot describe ({@link keptForRegistry}); a placement
 * takes one only for a folder below a top level whose answer is held ({@link keptBelowTop}). A refusal is never kept:
 * the person may give their trust back at any time, and Git then lists the folder.
 */
function placed(requested: string, lastAnswer: boolean): RepositoryIdentityLocation {
  const kept = lastAnswer ? keptForRegistry(requested) : undefined;
  if (kept !== undefined) return kept;
  const inputs = placementInputs(requested);
  return inputs === undefined ? (keptBelowTop(requested) ?? acceptedByGit(requested)) : placedFromInputs(requested, inputs, lastAnswer);
}

/**
 * Git's acceptance of `requested`, a folder below a top level, kept for the worktree registry ({@link keepAcceptance}),
 * taken for a placement too while it stands and Git's search found nothing below that top level ({@link
 * standingBelowTop}), and the top level is placed as Git placed it, with the same common Git folder ({@link heldTop}).
 * Git's search up from the folder reads the folders the acceptance's stamp holds, then the top level's own files, under
 * which that top level's answer is held, its config among them: a config that names another folder as the work tree, or
 * makes the repository bare, moves them. Undefined where Git is to be asked.
 */
function keptBelowTop(requested: string): RepositoryIdentityLocation | undefined {
  const acceptance = standingBelowTop(requested);
  if (acceptance === undefined) return undefined;
  return heldTop(acceptance.location.workspaceRoot)?.common === acceptance.common ? { ...acceptance.location } : undefined;
}

/**
 * Git's acceptance of `requested` while the facts it was kept under stand ({@link keptForRegistry}), where Git's search
 * up from the folder passed nothing it reads before the top level ({@link searchedPastNothing}). Undefined otherwise,
 * and for an acceptance kept with no stamp.
 */
function standingBelowTop(requested: string): GitAcceptance | undefined {
  const acceptance = gitAcceptances.get(requested);
  if (acceptance?.stamp === undefined || !searchedPastNothing(requested, acceptance.searched)) return undefined;
  return keptForRegistry(requested) === undefined ? undefined : acceptance;
}

/**
 * Whether no folder Git's search passed on its way up from `requested` holds one of {@link GIT_MARKERS}, read now: the
 * folder itself and each of `searched`, the folders the acceptance's stamp holds, but the last, where the search ended.
 * The stamp does not read behind a `.git` link Git passes over, nor what makes a folder holding a `HEAD` a Git folder,
 * so `git init` through such a link moves Git's answer and no fact the stamp holds: a folder below one is asked of Git.
 */
function searchedPastNothing(requested: string, searched: readonly string[]): boolean {
  return [requested, ...searched.slice(0, -1)].every(holdsNoMarker);
}

/**
 * The answer held for the top level `workspaceRoot`, read by its physical path, the path a session's placement of its
 * checkout asks it by ({@link physicalTop}), while its placement inputs read now, none while a lookup variable is set,
 * are the ones it was held under and Git takes its folders for the user's ({@link heldFor}). Undefined otherwise.
 */
function heldTop(workspaceRoot: string): HeldTopLevel | undefined {
  const top = physicalTop(workspaceRoot);
  const inputs = top === undefined ? undefined : placementInputs(top);
  return inputs === undefined ? undefined : heldFor(inputs.folder, inputs, false);
}

/** The physical path of the top level `workspaceRoot`; undefined where its real path cannot be read now. */
function physicalTop(workspaceRoot: string): string | undefined {
  try {
    return physicalPath(workspaceRoot);
  } catch {
    // Such a top level is asked of Git, with the folder below it.
    return undefined;
  }
}

/** {@link placed} for a folder whose placement inputs were read: the kept answer, else the files' or Git's. */
function placedFromInputs(requested: string, inputs: PlacementInputs, lastAnswer: boolean): RepositoryIdentityLocation {
  return keptOrFromFiles(requested, inputs, lastAnswer) ?? settled(requested, inputs, locatedByGit(requested, true));
}

/** {@link placedFromInputs} where no Git is asked: the kept answer, else the files' answer, held; undefined when Git is to be asked. */
function keptOrFromFiles(requested: string, inputs: PlacementInputs, lastAnswer: boolean): RepositoryIdentityLocation | undefined {
  const held = heldFor(requested, inputs, lastAnswer);
  if (held !== undefined) return { ...held.location };
  const fromFiles = linkedLocation(inputs);
  return fromFiles === undefined ? undefined : settled(requested, inputs, { location: fromFiles, byGit: false, searched: [] });
}

/**
 * The answer held for `requested` while `inputs` are the ones it was held under, and Git takes the folders for the
 * user's or `lastAnswer` is set ({@link placed}); undefined otherwise.
 */
function heldFor(requested: string, inputs: PlacementInputs, lastAnswer: boolean): HeldTopLevel | undefined {
  const held = heldTopLevels.get(requested);
  return held?.stamp === inputs.stamp && (inputs.owned || lastAnswer) ? held : undefined;
}

/** `located`, held under `inputs` when it answers them ({@link holdTopLevel}). */
function settled(requested: string, inputs: PlacementInputs, located: Located): RepositoryIdentityLocation {
  holdTopLevel(requested, inputs, located);
  return { ...located.location };
}

/** The placements asking Git without blocking, by folder: two asks for one folder meanwhile share one Git process ({@link sharedRead}). */
const placingWithoutBlocking = new Map<string, SharedRead<RepositoryIdentityLocation>>();

/**
 * {@link repositoryIdentityLocation} of `workspace` without blocking the caller's thread: the same kept answers and
 * files, and where Git is to be asked, Git run as a process no thread waits on ({@link runGitAsync}), its answer kept
 * as {@link placed} keeps it, so the placements and the worktree registry after it find it. Undefined, with no Git
 * started, where no placement after it could take Git's answer ({@link keptForPlacements}). Once `options.signal` is
 * aborted it starts no Git, and an answer from a Git that did not run to its end is kept by nothing.
 */
export function placeWithoutBlocking(workspace: string, options: GitReadOptions = {}): Promise<RepositoryIdentityLocation | undefined> {
  const requested = resolve(workspace);
  const inputs = placementInputs(requested);
  if (!keptForPlacements(inputs)) return Promise.resolve(undefined);
  const known = inputs === undefined ? keptBelowTop(requested) : keptOrFromFiles(requested, inputs, false);
  if (known !== undefined) return Promise.resolve(known);
  const asking = sharedRead(placingWithoutBlocking, requested, options, async () => (inputs === undefined ? await acceptedWithoutBlocking(requested, options) : settled(requested, inputs, await locatedWithoutBlocking(requested, true, options))));
  return asking.then(location => (location === undefined ? undefined : { ...location }));
}

/**
 * Whether Git's placement of a folder with `inputs` could serve the asks after it: not while a lookup variable moves
 * Git's lookup, when each placement asks Git, and not for a folder another account owns, each of whose placements asks
 * Git. A folder whose files cannot describe it is placed by Git each time too, but for one below a top level whose
 * answer is held ({@link keptBelowTop}), and its answer still names the checkout above it, which the worktree registry
 * keeps ({@link acceptedByGit}).
 */
function keptForPlacements(inputs: PlacementInputs | undefined): boolean {
  return inputs === undefined ? lookupEnvironment() === undefined : inputs.owned;
}

/** {@link acceptedByGit} with Git run as a process no thread waits on, once a kept acceptance's top level is placed ({@link keptOnceTopPlaced}). */
async function acceptedWithoutBlocking(requested: string, options: GitReadOptions): Promise<RepositoryIdentityLocation> {
  const kept = await keptOnceTopPlaced(requested, options);
  if (kept !== undefined) return kept;
  heldTopLevels.delete(requested);
  const facts = ownFacts(requested);
  const located = await locatedWithoutBlocking(requested, false, options);
  keepAcceptance(requested, facts, located);
  return { ...located.location };
}

/**
 * {@link keptBelowTop} once the top level a standing acceptance of `requested` names is placed without blocking, where
 * that top level holds placement inputs: a session's first placements of a folder below its checkout's top level come
 * before the top level's own, which the session's placement makes next, so placing it first starts no Git the session
 * would not start. Undefined where no acceptance stands, and where Git is still to be asked once the top level is placed.
 */
async function keptOnceTopPlaced(requested: string, options: GitReadOptions): Promise<RepositoryIdentityLocation | undefined> {
  const acceptance = standingBelowTop(requested);
  const top = acceptance === undefined ? undefined : physicalTop(acceptance.location.workspaceRoot);
  if (top === undefined || placementInputs(top) === undefined) return undefined;
  // A top level that could not be placed leaves the folder to Git, which reports its own failure.
  await placeWithoutBlocking(top, options).catch(() => undefined);
  return keptBelowTop(requested);
}

/**
 * {@link locatedByGit} with Git run as a process no thread waits on; what Git's search reads is read before it runs.
 * Where Git would answer none ({@link gitFindsNone}), no Git starts, and a linked worktree whose Git folder is gone is
 * answered so, as on the caller's thread.
 */
async function locatedWithoutBlocking(requested: string, gitFolderThere: boolean, options: GitReadOptions): Promise<Located> {
  const searched = searchedUp(requested);
  const none = gitFindsNone(requested, gitFolderThere);
  const result = none === undefined ? await runGitAsync(requested, LOCATE_ARGS, { ...options, question: "locate-checkout" }).catch(noGitInstalled) : undefined;
  const location = locatedFrom(requested, result, none, options.signal);
  return { location, byGit: true, searched };
}

/** An answer for a folder, and whether Git gave it (else the folder's files did). */
interface Located {
  readonly location: RepositoryIdentityLocation;
  readonly byGit: boolean;
  /** For an answer Git gave, what Git's search reads in each folder it may walk, read before Git ran ({@link searchedUp}). */
  readonly searched: readonly Searched[];
}

/** Git's answer for `requested`; `gitFolderThere` as {@link gitFindsNone} takes it. */
function locatedByGit(requested: string, gitFolderThere: boolean): Located {
  const searched = searchedUp(requested);
  const none = gitFindsNone(requested, gitFolderThere);
  const result = none === undefined ? locateInGit(requested) : undefined;
  const location = locatedFrom(requested, result, none);
  return { location, byGit: true, searched };
}

/** A folder Git's search walks, and what it holds there ({@link searchedIn}). */
interface Searched {
  readonly folder: string;
  readonly entries: string;
}

/**
 * What Git's search for a repository reads in each folder it walks up from `requested`'s real path, the folder Git
 * changes into, as far as Git's search goes: up to the first folder where it ends ({@link searchStep}), within the
 * ceilings and the device ({@link foldersGitSearches}); none when the real path cannot be read. Read before Git runs: a
 * folder that becomes a repository while Git runs, after Git passed it, then moves what the next ask reads.
 */
function searchedUp(requested: string): Searched[] {
  const real = realOf(requested);
  const searched: Searched[] = [];
  for (const folder of real === undefined ? [] : foldersGitSearches(real)) {
    const step = searchStep(folder);
    searched.push({ folder, entries: step.entries });
    if (step.ends) break;
  }
  return searched;
}

function linkedLocation(inputs: PlacementInputs): RepositoryIdentityLocation | undefined {
  const placed = linkedWorktreeFromFiles(inputs, gitPlaced);
  if (placed === undefined) return undefined;
  return { git: true, workspaceRoot: placed.top, identityPath: join(placed.commonDirectory, GIT_IDENTITY_FILE), main: false };
}

/**
 * Keeps `located` for `folder` under the stamp of `inputs`, read before it was placed, when it names the folder as its
 * own top level ({@link answersInputs}): what makes that so is read at the folder and the Git folders it names, all in
 * the stamp. Any other answer depends on the folders above too, and is not kept for placements; Git's acceptance naming
 * a folder above is kept for the worktree registry under the same stamp and what Git's search read in the folders up to
 * that one ({@link keepAcceptance}). For folders Git does
 * not take for the user's, whose answer depends on the `safe.directory` entries of the user's and the system's Git
 * config too, Git's acceptance is kept for the worktree registry alone ({@link placed}).
 */
function holdTopLevel(folder: string, inputs: PlacementInputs, located: Located): void {
  heldTopLevels.delete(folder);
  gitAcceptances.delete(folder);
  try {
    if (answersInputs(folder, inputs, located)) keepTopLevel(folder, inputs, located);
    else if (located.byGit && !namesItself(folder, located.location)) keepAcceptance(folder, inputs.stamp, located);
  } catch {
    // A folder whose real path cannot be read now is asked of Git again next time.
  }
}

/** Keeps `located`, an answer naming `folder` as its own top level, and when Git gave it, that Git placed its repository. */
function keepTopLevel(folder: string, inputs: PlacementInputs, located: Located): void {
  // The answer names the common Git folder the inputs name ({@link answersInputs}): its stored form is read there.
  heldTopLevels.set(folder, { stamp: inputs.stamp, location: located.location, common: inputs.realCommon });
  if (located.byGit) rememberGitPlaced(storedPath(dirname(located.location.identityPath)));
}

/**
 * Whether `located` names `folder` as its own top level, and is the answer `inputs` describe. An answer read from the
 * files is. Git reads the files again as it runs, so a file rewritten while Git ran and back before the next read
 * would keep Git's answer about the other text under this stamp: Git's answer is kept only when it names the common
 * Git folder the inputs name, as a main checkout exactly when they name no other.
 */
function answersInputs(folder: string, inputs: PlacementInputs, located: Located): boolean {
  return namesItself(folder, located.location) && (!located.byGit || namesInputsCommon(located.location, inputs));
}

/** Whether `location` is in Git and names `folder` as its own top level; false when a real path cannot be read. */
function namesItself(folder: string, location: RepositoryIdentityLocation): boolean {
  try {
    // As stored: on macOS a folder asked in another letter case is still the top level Git names in the stored case.
    return location.git && storedPath(location.workspaceRoot) === storedPath(folder);
  } catch {
    return false;
  }
}

function namesInputsCommon(location: RepositoryIdentityLocation, inputs: PlacementInputs): boolean {
  const main = inputs.linkedCommon === undefined;
  return storedPath(dirname(location.identityPath)) === inputs.realCommon && location.main === main;
}

function rememberGitPlaced(common: string): void {
  const identity = folderIdentity(common);
  if (identity !== undefined) gitPlacedCommons.set(common, identity);
}

/**
 * {@link repositoryIdentityLocation} without blocking: its one Git process runs off the thread, so a daemon goes on
 * answering hooks meanwhile. Once `signal` is aborted, that Git ends (or never starts) and the folder reads as outside
 * Git.
 */
export async function repositoryIdentityLocationAsync(workspace: string, signal?: AbortSignal): Promise<RepositoryIdentityLocation> {
  const requested = resolve(workspace);
  const none = gitFindsNone(requested);
  const result = none === undefined ? await runGitAsync(requested, LOCATE_ARGS, { signal, question: "locate-checkout" }).catch(noGitInstalled) : undefined;
  return locatedFrom(requested, result, none, signal);
}

/** Undefined when Git is not installed; any other failure is thrown again. */
function noGitInstalled(error: unknown): undefined {
  if (error instanceof GitUnavailableError) return undefined;
  throw error;
}

/** Git's top level, common directory and Git directory for `requested`; undefined when Git is not installed. */
function locateInGit(requested: string): ReturnType<typeof runGit> | undefined {
  try {
    return runGit(requested, LOCATE_ARGS, { question: "locate-checkout" });
  } catch (error) {
    return noGitInstalled(error);
  }
}

/**
 * Why Git, asked where `requested`'s repository is, would answer none, read from the disk without starting Git, so a
 * folder asked about on every hook event of a session working in it starts no Git process: `outside`, the folder is
 * outside Git ({@link outsideGit}) or has no entry for Git to enter; `gone`, it is a linked worktree whose Git folder
 * is gone, which Git refuses (exit 128) as it reads the worktree's `.git` file ({@link worktreeGitFolderGone}).
 * Returns undefined when Git must answer. With `gitFolderThere`, the placement inputs just found the Git folder,
 * so skip both the entry check and the check for a missing Git folder.
 */
function gitFindsNone(requested: string, gitFolderThere = false): "outside" | "gone" | undefined {
  if (outsideGit(requested)) return "outside";
  if (gitFolderThere) return undefined;
  if (!entryMayBeThere(requested)) return "outside";
  return worktreeGitFolderGone(requested) ? "gone" : undefined;
}

/**
 * What Git's search for a repository finds in a folder: a `.git` folder, file or link, or the `HEAD` every Git folder
 * holds (a bare repository, a folder inside a `.git`, a Git folder kept apart from its work tree).
 */
const GIT_MARKERS = [".git", "HEAD"];

/**
 * Whether Git, asked about `folder`, finds no repository, read from the disk without starting Git: no folder from
 * `folder` up to its root holds one of {@link GIT_MARKERS} (Rerail's Git never gets this process's `GIT_DIR`, which
 * `gitEnvironment` drops with every repository variable, so it leads that Git nowhere), by
 * the path as written and by its real path (Git searches up from the folder it changed into, and whether that folder's
 * name keeps a link's path or resolves it differs by system). False wherever the disk cannot tell: a folder that does
 * not resolve, an entry that cannot be read. So it skips Git only where Git has nothing to find; where a `.git` is there
 * and Git still answers no repository (another owner's, past `GIT_CEILING_DIRECTORIES`, an empty `.git` folder), Git is
 * asked as before.
 */
export function outsideGit(folder: string): boolean {
  const written = resolve(folder);
  let real: string;
  try {
    real = checkoutRealpath(written);
  } catch {
    return false;
  }
  return noMarkerUpFrom(written) && (real === written || noMarkerUpFrom(real));
}

/** Whether no folder from `start` up to its root holds one of {@link GIT_MARKERS}, or an entry that cannot be read. */
function noMarkerUpFrom(start: string): boolean {
  for (let current = start; ; current = dirname(current)) {
    if (!holdsNoMarker(current)) return false;
    if (dirname(current) === current) return true;
  }
}

/** Whether `folder` holds none of {@link GIT_MARKERS}; false where an entry cannot be read. */
function holdsNoMarker(folder: string): boolean {
  return !GIT_MARKERS.some(name => entryMayBeThere(join(folder, name)));
}

/** Whether `path` names an entry of any kind, a broken link included; true when it cannot be read either way. */
function entryMayBeThere(path: string): boolean {
  try {
    return lstatSync(path, { throwIfNoEntry: false }) !== undefined;
  } catch {
    return true;
  }
}

function gitLocation(requested: string, stdout: string): RepositoryIdentityLocation {
  const lines = stdout.replace(/\n$/u, "").split("\n");
  // A Unix directory name can contain newlines. Read each field separately in that case.
  const paths = lines.length === 3 ? lines : ["--show-toplevel", "--git-common-dir", "--git-dir"].map(flag => {
    const result = runGit(requested, ["rev-parse", "--path-format=absolute", flag], { question: "locate-checkout" });
    if (result.status !== 0) throw new Error(`could not resolve ${flag} for ${requested}`);
    return result.stdout.replace(/\n$/u, "");
  });
  const [top, commonDirectory, gitDirectory] = paths.map(path => resolve(path));
  if (top === undefined || commonDirectory === undefined || gitDirectory === undefined) {
    throw new Error(`could not resolve Git common directory for ${requested}`);
  }
  return { git: true, workspaceRoot: top, identityPath: join(commonDirectory, GIT_IDENTITY_FILE), main: commonDirectory === gitDirectory };
}

/**
 * Each common directory's Git registry, as `git worktree list` last gave it, and what the registry then held. Every
 * checkout of a repository reads the same registry, so a start that lists it from each session's checkout lists it once.
 */
const worktreeRegistries = new Map<string, WorktreeRegistry & { readonly contents: string }>();

export interface WorktreeRegistry {
  /** The common directory Git reads for the checkout that was asked, physical. */
  readonly commonDirectory: string;
  /** The main checkout and each linked worktree `git worktree add` made, as Git reports them. */
  readonly worktrees: readonly string[];
  /** Whether the common repository is bare (`git clone --bare`), from Git's first worktree-list stanza. */
  readonly bare: boolean;
}

/**
 * Each registered worktree's name and where it says it is: `git worktree add`, `remove`, `move` and `repair` all change
 * it. The `worktrees` folder's own time would miss the last two, which rewrite a file inside an entry.
 */
function registeredGitdirs(commonDirectory: string): [string, string][] | undefined {
  const folder = join(commonDirectory, "worktrees");
  let names: string[];
  try {
    names = readdirSync(folder);
  } catch (error) {
    return errorCode(error) === "ENOENT" ? [] : undefined;
  }
  const registrations: [string, string][] = [];
  for (const name of names.toSorted()) {
    try {
      const data = readFileSync(join(folder, name, "gitdir"));
      if (isUtf8(data)) registrations.push([name, data.toString("utf8").replace(/[\t\n\v\f\r ]+$/u, "")]);
    } catch (error) {
      if (errorCode(error) !== "ENOENT" && errorCode(error) !== "ENOTDIR") return undefined;
    }
  }
  return registrations;
}

/**
 * The registry of `checkout`, a recorded checkout: its own common directory and what Git lists there. Undefined when Git
 * cannot answer in it (it is gone, say). A `.git` file naming that directory is not listed, nor is a worktree moved
 * without `git worktree move` or `repair`. Git's answer is kept until the registry's contents change, so `.git` files a
 * repository plants cost Git one call, not one per file per tool call; only the recorded checkout decides what is kept,
 * never a folder asking to be listed. Read with `-z`, so a path holding a newline is one path; before Git 2.36, which
 * has no `-z` there, from the registry's own records ({@link listWorktrees}). A registry that cannot be read is no
 * answer: only a successful read establishes absence.
 */
export function worktreeRegistry(checkout: string): WorktreeRegistry | undefined {
  const registry = registryAsPlaced(checkout);
  if (registry !== ANOTHER_REGISTRY) return registry;
  // Git listed another repository's registry than the kept acceptance named: the checkout is placed again, by Git.
  gitAcceptances.delete(resolve(checkout));
  const again = registryAsPlaced(checkout);
  return again === ANOTHER_REGISTRY ? undefined : again;
}

/**
 * The registries of the recorded checkouts asked about many worktrees in one synchronous pass, such as a read of the
 * recorded checkouts that records each worktree of a started clone: each recorded checkout's registry is read once for
 * the pass ({@link worktreeRegistry}), and each worktree it lists is resolved to its stored path at most once, as far
 * as the questions need. A question per worktree read every registry file and resolved the listed worktrees again for
 * each one, so a pass over a repository's n worktrees cost n times n file reads and real paths. A pass answers what the
 * registry held at its first question: nothing else runs on the thread before its last one, and the next pass reads
 * the registry again, so a worktree added, moved, removed or pruned meanwhile is answered at the next use.
 */
export class WorktreeRegistryPass {
  readonly #listed = new Map<string, ListedWorktrees | undefined>();

  /** Whether the registry the recorded `checkout` reads is in `commonDirectory` and lists the worktree at `root`, a stored path. */
  lists(checkout: string, commonDirectory: string, root: string): boolean {
    const listed = this.#listedBy(checkout);
    return listed?.commonDirectory === commonDirectory && listed.has(root);
  }

  #listedBy(checkout: string): ListedWorktrees | undefined {
    if (!this.#listed.has(checkout)) {
      const registry = worktreeRegistry(checkout);
      this.#listed.set(checkout, registry === undefined ? undefined : new ListedWorktrees(registry));
    }
    return this.#listed.get(checkout);
  }
}

/** A registry's worktrees by stored path, each resolved once, in Git's order, until a question finds its answer. */
class ListedWorktrees {
  readonly commonDirectory: string;
  readonly #unresolved: string[];
  readonly #stored = new Set<string>();

  constructor(registry: WorktreeRegistry) {
    this.commonDirectory = registry.commonDirectory;
    this.#unresolved = registry.worktrees.toReversed();
  }

  has(root: string): boolean {
    while (!this.#stored.has(root)) {
      const next = this.#unresolved.pop();
      if (next === undefined) return false;
      this.#stored.add(storedPath(next));
    }
    return true;
  }
}

/** What {@link registryAsPlaced} gives when Git listed the registry of another common Git folder than the one placed. */
const ANOTHER_REGISTRY = Symbol("another registry");

/** {@link worktreeRegistry} of `checkout` as it is placed now, the kept acceptance included. */
function registryAsPlaced(checkout: string): WorktreeRegistry | undefined | typeof ANOTHER_REGISTRY {
  const place = registryPlace(checkout);
  if (place === undefined) return undefined;
  const { commonDirectory } = place;
  // Read before Git runs: a worktree added meanwhile changes it, and Git is asked again next time.
  const records = registeredGitdirs(commonDirectory);
  if (records === undefined) {
    forget(checkout, commonDirectory);
    return undefined;
  }
  const contents = JSON.stringify(records);
  const known = storedList(place, contents);
  if (known !== undefined) return known;
  const registry = listWorktrees(checkout, commonDirectory, records, contents);
  // A checkout where Git cannot answer keeps nothing: what is kept is bounded by what answers.
  if (registry === undefined) forget(checkout, commonDirectory);
  // Every checkout of the repository reads what is stored here, so only a list of this registry is.
  else if (!listsRegistryOf(registry)) return ANOTHER_REGISTRY;
  else keepList(place, registry);
  return registry;
}

/**
 * Stores Git's list of the registry `place` names. Once its contents moved since the last list stored (a worktree
 * added, removed, moved or pruned), what is kept for the repository's folders that are gone leaves ({@link forgetGone}).
 */
function keepList(place: RegistryPlace, registry: WorktreeRegistry & { readonly contents: string }): void {
  if (worktreeRegistries.get(place.commonDirectory)?.contents !== registry.contents) forgetGone(storedForm(place.commonDirectory));
  worktreeRegistries.set(place.commonDirectory, registry);
}

/**
 * Drops each answer kept for a folder whose answer names `common`, a common Git folder in its {@link storedForm}, once
 * the folder is gone, and the config facts kept for files in `common` that are gone: a removed worktree's answers, its
 * own and those of the folders in it, its remote and its submodules among them, leave with it, and a checkout that
 * stays keeps its own. Each answer is matched by
 * the stored form of its common Git folder, read when it was kept, since an answer Git printed and one read from the
 * files can spell that folder two ways (on macOS a letter case, on Windows a drive letter's case or an 8.3 short
 * name), and a config file's path is spelt from the folder as asked. No ask takes an answer kept for
 * a folder that is gone ({@link registryPlace}, {@link placed}), so none that leaves would have served again. One
 * existence check per answer kept for the repository, and none for another repository's: a share that stops answering
 * holds only the lists of its own repositories, whose folders Git's list reads too.
 */
function forgetGone(common: string): void {
  for (const kept of [heldTopLevels, gitAcceptances]) forgetGoneFrom(kept, common);
  forgetGoneRemotes(common);
  forgetGoneSubmodules(common);
  forgetGoneConfigs(common);
}

/** Drops from `kept` each answer whose common Git folder is `common` once its folder is gone ({@link forgetGone}). */
function forgetGoneFrom(kept: Map<string, { readonly common: string }>, common: string): void {
  for (const [folder, answer] of kept) if (answer.common === common && !existsSync(folder)) kept.delete(folder);
}

/** How many answers each map keeps, optionally just at or below one worktree, for tests of removal. */
export function keptAnswerCounts(root?: string): { readonly heldTopLevels: number; readonly gitAcceptances: number; readonly gitPlacedCommons: number } {
  const count = (answers: ReadonlyMap<string, unknown>): number => root === undefined ? answers.size : [...answers.keys()].filter(path => withinCheckout(root, path)).length;
  return { heldTopLevels: count(heldTopLevels), gitAcceptances: count(gitAcceptances), gitPlacedCommons: count(gitPlacedCommons) };
}

/**
 * The list stored for the registry `place` names while its contents are `contents`. None for a checkout placed by an
 * acceptance kept with no stamp: no fact ends that acceptance, so Git lists the registry at each ask and
 * {@link listsRegistryOf} judges the list.
 */
function storedList(place: RegistryPlace, contents: string): WorktreeRegistry | undefined {
  const known = worktreeRegistries.get(place.commonDirectory);
  return known !== undefined && known.contents === contents && !place.unstamped ? known : undefined;
}

/**
 * Whether Git listed the registry of `registry.commonDirectory`, read from Git's own list: Git names a registry's main
 * worktree after its common Git folder, as that folder itself (a bare repository, a Git folder kept apart, a `.git`
 * link) or as the folder holding it as `.git`, whatever `core.worktree` says. A list Git gave of another repository's
 * registry, where an acceptance outlived Git's answer, names another main worktree.
 */
function listsRegistryOf(registry: WorktreeRegistry): boolean {
  const [main] = registry.worktrees;
  try {
    return main !== undefined && [main, join(main, ".git")].some(path => physicalPath(path) === registry.commonDirectory);
  } catch {
    return false;
  }
}

/** Drops the registry of `commonDirectory`, and the acceptance of `checkout` kept for it, once Git cannot list there. */
function forget(checkout: string, commonDirectory: string): void {
  worktreeRegistries.delete(commonDirectory);
  gitAcceptances.delete(resolve(checkout));
}

/** Where a checkout's registry is, and whether Git's acceptance that placed the checkout is kept with no stamp. */
interface RegistryPlace {
  /** The physical common directory Git reads for the checkout. */
  readonly commonDirectory: string;
  readonly unstamped: boolean;
}

/**
 * The physical common directory Git reads for `checkout` now; undefined when the folder is gone or not in Git. Placed at
 * every call, and a placement is kept only while what Git reads at the folder is unchanged: a recorded checkout's folder
 * can be removed and become another repository's checkout, the folder above it renamed, or its `.git` file rewritten to
 * name another repository, and the registry to read is then that repository's. A kept placement costs a few lstats,
 * reads of small files and two real paths. For folders another account owns, Git's last acceptance; for folders the
 * files cannot describe, and while the environment moves Git's lookup, Git's acceptance kept for the registry
 * ({@link keptForRegistry}). A folder that is gone keeps no acceptance, as the registry kept nothing for it before: one
 * made again at its path is asked of Git.
 */
function registryPlace(checkout: string): RegistryPlace | undefined {
  const requested = resolve(checkout);
  if (!existsSync(checkout)) {
    gitAcceptances.delete(requested);
    return undefined;
  }
  const location = placed(requested, true);
  return location.git ? { commonDirectory: physicalPath(dirname(location.identityPath)), unstamped: keptUnstamped(requested) } : undefined;
}

/**
 * Whether the acceptance that placed `requested` is kept with no stamp: one kept so is always taken ({@link
 * keptForRegistry}), so one there is the one in force.
 */
function keptUnstamped(requested: string): boolean {
  const kept = gitAcceptances.get(requested);
  return kept !== undefined && kept.stamp === undefined;
}

/**
 * Git's acceptances of recorded checkouts that the worktree registry, asked at every tool call, takes in place of asking
 * Git again: of folders the files cannot describe ({@link gitEntryFacts}), of every folder while the environment moves
 * Git's lookup, and of folders Git places in a repository above them. Each is kept under the facts of the folder's own
 * `.git` and what Git's search reads in each folder from it up to the top level Git named (`searched`, {@link
 * keepAcceptance}), or, when the folder's own facts cannot be read, with no stamp: the registry then has Git list it at
 * each ask ({@link storedList}). A refusal is not kept. Each holds the answer's common Git folder in its {@link
 * storedForm} too, read once Git answered ({@link forgetGone}). A placement of a folder below a top level whose answer
 * is held takes one too ({@link keptBelowTop}), and only reads it.
 */
const gitAcceptances = new Map<string, GitAcceptance>();
checkoutRecords(gitAcceptances);

/** Git's acceptance of a folder, kept for the worktree registry ({@link gitAcceptances}). */
interface GitAcceptance {
  readonly stamp: string | undefined;
  readonly searched: readonly string[];
  readonly location: RepositoryIdentityLocation;
  readonly common: string;
}

/** Git's acceptance of `requested` kept for the worktree registry while the facts it was kept under are unchanged. */
function keptForRegistry(requested: string): RepositoryIdentityLocation | undefined {
  const kept = gitAcceptances.get(requested);
  if (kept === undefined) return undefined;
  const now = stampOf(ownFacts(requested), kept.searched.map(searchedIn));
  return kept.stamp === undefined || kept.stamp === now ? { ...kept.location } : undefined;
}

/**
 * The facts of `requested`'s own `.git` a kept acceptance holds: its placement inputs read from the files ({@link
 * filePlacementInputs}), else the raw facts Git reads there ({@link gitEntryFacts}). Undefined when neither can be read.
 */
function ownFacts(requested: string): string | undefined {
  return filePlacementInputs(requested)?.stamp ?? gitEntryFacts(requested);
}

/**
 * A kept acceptance's stamp: `facts`, what Git's search reads in each folder it walked (`searched`), and the lookup
 * variables' values, which do not change while the process runs. Undefined when the facts could not be read.
 */
function stampOf(facts: string | undefined, searched: readonly string[]): string | undefined {
  return facts === undefined ? undefined : [facts, ...searched, lookupEnvironment() ?? ""].join("\n");
}

/**
 * Git's placement of `requested`, a folder the files cannot describe or one placed while the environment moves Git's
 * lookup, kept for the worktree registry under the facts read before Git ran.
 */
function acceptedByGit(requested: string): RepositoryIdentityLocation {
  heldTopLevels.delete(requested);
  const facts = ownFacts(requested);
  const located = locatedByGit(requested, false);
  keepAcceptance(requested, facts, located);
  return { ...located.location };
}

/**
 * Keeps Git's acceptance `located` of `requested` for the worktree registry under `facts`, the facts of the folder's own
 * `.git`, and what Git's search read in each folder from `requested` up to the top level Git named ({@link upToTop}),
 * all read before Git ran. One that names a folder above ends once the folder's own `.git` moves (`git init`, a clone or
 * a restore there makes one Git reads first), once a folder between becomes a repository (an empty `.git` folder there
 * filled in place included), and once the top level's own `.git` moves or, as a file, is rewritten in place. A refusal
 * is not kept.
 */
function keepAcceptance(requested: string, facts: string | undefined, located: Located): void {
  if (!located.location.git) {
    gitAcceptances.delete(requested);
    return;
  }
  const searched = upToTop(located.searched, located.location.workspaceRoot);
  const stamp = stampOf(facts, searched.map(folder => folder.entries));
  const common = storedForm(dirname(located.location.identityPath));
  gitAcceptances.set(requested, { stamp, searched: searched.map(folder => folder.folder), location: located.location, common });
}

/**
 * The folders of `searched` from the one asked up to `top`, the top level Git named; all of them, as far as Git's search
 * goes, when `top` is not among them (a `core.worktree` naming a folder elsewhere), since Git searched up from the
 * folder asked.
 */
function upToTop(searched: readonly Searched[], top: string): readonly Searched[] {
  const end = searched.findIndex(folder => folder.folder === top);
  return end === -1 ? searched : searched.slice(0, end + 1);
}

function listWorktrees(
  checkout: string,
  commonDirectory: string,
  registrations: readonly [string, string][],
  contents: string,
): WorktreeRegistry & { readonly contents: string } | undefined {
  return listed(commonDirectory, registrations, contents, runGitBytes(checkout, WORKTREE_LIST_ARGS, { question: "list-worktrees" }));
}

const WORKTREE_LIST_ARGS: readonly string[] = ["worktree", "list", "--porcelain", "-z"];

/**
 * The registry `git worktree list --porcelain -z` gave in `result`, its records `registrations`; undefined when Git did
 * not answer.
 */
function listed(
  commonDirectory: string,
  registrations: readonly [string, string][],
  contents: string,
  result: { readonly status: number | null; readonly stdout: Buffer },
): WorktreeRegistry & { readonly contents: string } | undefined {
  const { status, stdout } = result;
  if (status === 129) {
    // Before Git 2.36 the porcelain format has no path delimiter. Read Git's own path records.
    const main = basename(commonDirectory) === ".git" ? dirname(commonDirectory) : commonDirectory;
    const worktrees = [main];
    for (const [, gitdir] of registrations) {
      if (!gitdir) continue;
      // These versions of Git write an absolute path to the linked checkout's .git file.
      if (!isAbsolute(gitdir)) return undefined;
      worktrees.push(basename(gitdir) === ".git" ? dirname(gitdir) : gitdir);
    }
    return { commonDirectory, worktrees, bare: isBareCommonDirectory(commonDirectory), contents };
  }
  if (status !== 0) return undefined;
  const worktrees: string[] = [];
  let bare = false;
  let inFirstStanza = true;
  const prefix = Buffer.from("worktree ");
  const bareMarker = Buffer.from("bare");
  for (let start = 0; start < stdout.length;) {
    const end = stdout.indexOf(0, start);
    if (end < 0) return undefined;
    if (end === start) {
      inFirstStanza = false;
    } else if (inFirstStanza && stdout.subarray(start, end).equals(bareMarker)) {
      bare = true;
    } else if (stdout.subarray(start, start + prefix.length).equals(prefix)) {
      const path = stdout.subarray(start + prefix.length, end);
      if (isUtf8(path)) worktrees.push(path.toString("utf8"));
    }
    start = end + 1;
  }
  return { commonDirectory, worktrees, bare, contents };
}

/**
 * {@link worktreeRegistry} of `checkout` learnt without blocking the caller's thread: the checkout placed
 * ({@link placeWithoutBlocking}) and Git's list read as a process no thread waits on, stored as the registry stores it
 * ({@link keepList}), so the registry after it starts no Git while the registry's contents stand. Nothing is learnt
 * where that placement is left to the calls after it, nor from a list of another repository's registry
 * ({@link listsRegistryOf}). A checkout placed by an acceptance kept with no stamp, whose list Git gives at each ask
 * ({@link storedList}), still has its listed worktrees placed from this list, as the registry stores it.
 */
export async function learnWorktreeRegistry(checkout: string, options: GitReadOptions = {}): Promise<WorktreeRegistry | undefined> {
  if (!existsSync(checkout) || (await placeWithoutBlocking(checkout, options))?.git !== true) return undefined;
  const place = registryPlace(checkout);
  if (place === undefined) return undefined;
  return await sharedRead(listingWithoutBlocking, place.commonDirectory, options, async () => await listedWithoutBlocking(checkout, place, options));
}

/** The lists of a registry read without blocking, by common directory: sessions opening together share one Git process ({@link sharedRead}). */
const listingWithoutBlocking = new Map<string, SharedRead<WorktreeRegistry | undefined>>();

async function listedWithoutBlocking(checkout: string, place: RegistryPlace, options: GitReadOptions): Promise<WorktreeRegistry | undefined> {
  // Read before Git runs, as the registry reads it.
  const records = registeredGitdirs(place.commonDirectory);
  if (records === undefined) return undefined;
  const contents = JSON.stringify(records);
  const known = storedList(place, contents);
  if (known !== undefined) return known;
  const answer = await runGitAsync(checkout, WORKTREE_LIST_ARGS, { ...options, keepBytes: true, question: "list-worktrees" });
  const registry = listed(place.commonDirectory, records, contents, { status: answer.status, stdout: answer.stdoutBytes ?? Buffer.alloc(0) });
  // A Git that did not answer, or listed another repository's registry, leaves the registry to the calls after it.
  if (registry === undefined || !listsRegistryOf(registry)) return undefined;
  keepList(place, registry);
  return registry;
}

/** The repository's own folder name: the main checkout's folder for a linked worktree, else the checkout's folder. */
export function repositoryFolderName(location: RepositoryIdentityLocation): string {
  const commonDirectory = dirname(location.identityPath);
  return location.git && basename(commonDirectory) === ".git" ? basename(dirname(commonDirectory)) : basename(location.workspaceRoot);
}

/** {@link repositoryFolderName} of the checkout `workspace` is in. */
export function repositoryName(workspace: string): string {
  return repositoryFolderName(repositoryIdentityLocation(workspace));
}

function errorCode(error: unknown): string | undefined {
  return typeof error === "object" && error !== null && "code" in error && typeof error.code === "string" ? error.code : undefined;
}

/**
 * The clone id `workspace` already has, without creating one: undefined before one is created, and for an id file
 * Rerail refuses, which names no clone. {@link readCloneIdAt} tells the two apart.
 */
export function readCloneId(workspace: string): string | undefined {
  const read = readCloneIdAt(repositoryIdentityLocation(workspace).identityPath);
  return read.kind === "id" ? read.cloneId : undefined;
}

/** {@link readCloneId}, but an id file Rerail refuses throws its words: for a command that must not take it for none. */
export function readCloneIdOrThrow(workspace: string): string | undefined {
  return readIdentityFile(repositoryIdentityLocation(workspace).identityPath);
}

/**
 * A clone id of the form ids were first written in, and `rerail.repository-id` config values: a short token of
 * letters, digits, `.`, `_`, `:` and `-`. Anything else is refused rather than trusted.
 */
const CLONE_ID = /^[A-Za-z0-9][A-Za-z0-9._:-]{0,99}$/;
/** The start of an id Rerail makes, `git:<uuid>` in Git and `<uuid>` outside it: `git:`, or a UUID's first group and its dash. */
const MADE_ID_START = /^(?:git:|[0-9a-f]{8}-)/iu;
/** An id Rerail makes, whole. */
const MADE_ID = /^(?:git:(?:[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|fs-[0-9a-f]{64})|[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})$/iu;
/** The forms of an id Rerail makes, filled with zeros: the rest of one completes the text of one cut short. */
const MADE_ID_FORMS = [
  "git:00000000-0000-0000-0000-000000000000",
  `git:fs-${"0".repeat(64)}`,
  "00000000-0000-0000-0000-000000000000",
] as const;
const MAX_IDENTITY_BYTES = 128;

/**
 * Whether `text`, an id file's text, holds a clone id: a token of the earlier form, unless it is an id Rerail made, cut
 * short. Every writer ends the id with a newline, so a text that ends with one was written whole and its token is an
 * id, `git:42` too. A text with none that the rest of a made id would complete, such as `git:42` or `deadbeef-0`, is
 * refused as cut short; `git:myproject` with none stays an id, since no made id starts so.
 */
function holdsCloneId(text: string): boolean {
  const token = text.trim();
  return CLONE_ID.test(token) && (text.endsWith("\n") || !isCutMadeId(token));
}

/** Whether `text` starts as an id Rerail makes, is not one whole, and the rest of either form makes it one. */
function isCutMadeId(text: string): boolean {
  if (!MADE_ID_START.test(text) || MADE_ID.test(text)) return false;
  return MADE_ID_FORMS.some(form => MADE_ID.test(text + form.slice(text.length)));
}

/**
 * What a clone's id file gives: its id; nothing, where no file is there yet (a clone never recorded, or one removed and
 * made again at its path); or a file Rerail refuses, with the words every reader and writer names it by: it names no
 * clone, and no missing one either.
 */
export type CloneIdRead =
  | { readonly kind: "id"; readonly cloneId: string }
  | { readonly kind: "absent" }
  | { readonly kind: "refused"; readonly reason: string };

const NO_ID_FILE: CloneIdRead = { kind: "absent" };
/** The open errors that mean no file is there: none at the path, or a folder on the way to it that is no folder. */
const NO_FILE_CODES: ReadonlySet<string> = new Set(["ENOENT", "ENOTDIR"]);
/** The open errors that mean the path is no regular file: a link (`ELOOP`, refused by {@link openNoFollowSync}), a folder. */
const NOT_A_FILE_CODES: ReadonlySet<string> = new Set(["ELOOP", "EISDIR"]);

/**
 * Why Rerail refuses the id file at `identityPath`, in the words status, the dashboard, a hook's failure and `rerail
 * start` all give: its text is no clone id, it is no regular file, or it could not be read (`code`, the system's).
 */
function refusal(identityPath: string, why: "malformed" | "not a file" | { readonly code: string }): CloneIdRead {
  if (why === "malformed") return { kind: "refused", reason: `malformed Rerail repository identity at ${identityPath}` };
  if (why === "not a file") return { kind: "refused", reason: `Rerail repository identity at ${identityPath} is not a regular file` };
  const cause = why.code === "EACCES" || why.code === "EPERM" ? "permission denied" : why.code;
  return { kind: "refused", reason: `Rerail repository identity at ${identityPath} cannot be read: ${cause}` };
}

/**
 * What `rerail status` and the dashboard tell the person of a refused id file (`reason`, {@link refusal}'s words): the
 * file, why, and what it costs until it holds the clone's id again; and that id, `recordedCloneId`, where the row
 * recorded at the checkout's path gives it, since nothing else Rerail prints does.
 */
export function idRefusedNotice(reason: string, recordedCloneId?: string): string {
  const recorded = recordedCloneId === undefined ? "" : ` This checkout was recorded with the id ${recordedCloneId}.`;
  return `Rerail cannot read this clone's id: ${reason}. Until that file holds the clone's id again, a session started here is neither checked nor recorded.${recorded}`;
}

/** A failed open of the id file, by its system `code`: no file there, a link or a folder as no regular file, else that code. */
function openRefusal(identityPath: string, code: string): CloneIdRead {
  if (NO_FILE_CODES.has(code)) return NO_ID_FILE;
  return NOT_A_FILE_CODES.has(code) ? refusal(identityPath, "not a file") : refusal(identityPath, { code });
}

/** The system's code of a failed open or read; an error with none is a fault in Rerail, not a refused file, and is thrown on. */
function systemCode(error: unknown): string {
  const code = errorCode(error);
  if (code === undefined) throw error;
  return code;
}

/**
 * The identity file at `identityPath`, read without following a symlink, only from a regular file, and at most
 * {@link MAX_IDENTITY_BYTES}: its id, no file, or a refusal ({@link CloneIdRead}).
 */
export function readCloneIdAt(identityPath: string): CloneIdRead {
  let descriptor: number;
  try {
    descriptor = openNoFollowSync(identityPath, fsConstants.O_RDONLY | (fsConstants.O_NONBLOCK ?? 0));
  } catch (error) {
    return openRefusal(identityPath, systemCode(error));
  }
  try {
    return idInFile(identityPath, descriptor);
  } catch (error) {
    return refusal(identityPath, { code: systemCode(error) });
  } finally {
    closeSync(descriptor);
  }
}

/** The clone id in the id file open at `descriptor`, refused where it is no regular file or holds no whole id ({@link holdsCloneId}). */
function idInFile(identityPath: string, descriptor: number): CloneIdRead {
  const stat = fstatSync(descriptor);
  if (!stat.isFile()) return refusal(identityPath, "not a file");
  if (stat.size > MAX_IDENTITY_BYTES) return refusal(identityPath, "malformed");
  const buffer = Buffer.alloc(MAX_IDENTITY_BYTES + 1);
  const length = readSync(descriptor, buffer, 0, buffer.length, 0);
  if (length > MAX_IDENTITY_BYTES) return refusal(identityPath, "malformed");
  const text = buffer.subarray(0, length).toString("utf8");
  return holdsCloneId(text) ? { kind: "id", cloneId: text.trim() } : refusal(identityPath, "malformed");
}

/** `read`'s id, undefined with no file; the refusal's words thrown, for a reader or writer that cannot go on without an id. */
function idOrThrow(read: CloneIdRead): string | undefined {
  if (read.kind === "refused") throw new Error(read.reason);
  return read.kind === "id" ? read.cloneId : undefined;
}

/** The id file's id, undefined when there is none; throws the refusal of one Rerail refuses ({@link readCloneIdAt}). */
function readIdentityFile(identityPath: string): string | undefined {
  return idOrThrow(readCloneIdAt(identityPath));
}

/**
 * The id a bare repository holds as a folder (`.rerail/repository-id` in it): Git places a bare repository nowhere
 * (`--show-toplevel` refuses), so Rerail records it as a folder, and a checkout whose common directory it is (a
 * linked worktree) takes that id, read from the file alone. A common directory of a checkout holds no `.rerail`.
 */
function bareFolderCloneId(commonDirectory: string): string | undefined {
  return readIdentityFile(join(commonDirectory, ".rerail", "repository-id"));
}

/**
 * The id a folder outside Git shares with the checkouts whose Git folder it is (a bare repository and its linked
 * worktrees): their identity file in it ({@link GIT_IDENTITY_FILE}), which wins over the folder's own marker, so the
 * bare repository and its worktrees are one clone whichever was recorded first. Undefined for every other folder.
 */
function sharedGitCloneId(location: RepositoryIdentityLocation): string | undefined {
  return location.git ? undefined : readIdentityFile(join(location.workspaceRoot, GIT_IDENTITY_FILE));
}

/** The marker of a folder outside Git, `.rerail/repository-id` (what it was recorded under before a shared id). */
export function folderMarkerCloneId(location: RepositoryIdentityLocation): string | undefined {
  return location.git ? undefined : readIdentityFile(location.identityPath);
}

/** Also used by the native reader before a clone has its first identity file. */
export function directoryCloneId(common: string): string | undefined {
  try {
    const stat = statSync(common, { bigint: true, throwIfNoEntry: false });
    if (!stat || !stat.ino || stat.birthtimeNs <= 0n) return undefined;
    return "git:fs-" + createHash("sha256").update(`rerail.git-directory/v1\0${stat.dev}/${stat.ino}/${stat.birthtimeNs}`).digest("hex");
  } catch {
    return undefined;
  }
}

/**
 * A marker is authoritative. Before publication, a stable Git identity can still match an existing catalog row. `strict`
 * (an id about to be written): the legacy id is Git's answer, and a Git that gave none throws `GitCouldNotAnswerError`
 * ({@link legacyIdAnswer}); else a Git that gave none reads as no legacy id.
 */
export function checkoutIdentity(location: RepositoryIdentityLocation, strict = false): { id: string | undefined; marked: boolean } {
  const marker = sharedGitCloneId(location) ?? readIdentityFile(location.identityPath);
  if (marker !== undefined || !location.git) return { id: marker, marked: marker !== undefined };
  const legacy = bareFolderCloneId(dirname(location.identityPath))
    ?? (strict ? legacyIdAnswer(location.workspaceRoot, runGit(location.workspaceRoot, LEGACY_ID_ARGS, { question: "read-config" })) : gitText(location.workspaceRoot, LEGACY_ID_ARGS, { question: "read-config" }));
  const id = legacy !== undefined && CLONE_ID.test(legacy) ? legacy : directoryCloneId(dirname(location.identityPath));
  return { id, marked: false };
}

/**
 * Publish complete identity bytes with an atomic no-clobber link ({@link linkNewFileSync}); `candidate` is asked only
 * when no id file is there. The bytes reach the disk before the link: a crash just after it would otherwise leave an
 * empty id file, which every reader refuses. Where another process made the id file first, its id is the clone's.
 */
function readOrCreateIdentity(identityPath: string, candidate: () => string): string {
  const existing = readIdentityFile(identityPath);
  if (existing !== undefined) return existing;
  // The newline ends every id written, so a reader takes a text that ends with one as written whole (holdsCloneId).
  linkNewFileSync(identityPath, `${candidate()}\n`, 0o600);
  const cloneId = readIdentityFile(identityPath);
  if (cloneId === undefined) throw new Error(`Rerail repository identity at ${identityPath} disappeared`);
  chmodSync(identityPath, 0o600);
  return cloneId;
}

/**
 * The clone id of a checkout in Git: the identity file's, else a stable one ({@link checkoutIdentity}: a legacy id, or
 * the common directory's own), else a new one. Git's config is read only while no identity file is there, since the
 * file wins once it is: so a repository's worktrees, which share one, start no Git process to be recorded. A Git that
 * gives no answer for the legacy id throws `GitCouldNotAnswerError` ({@link legacyIdAnswer}) and no id is written.
 * Where the file cannot be written (a read-only repository), the stable id stands.
 */
function gitCloneId(
  location: RepositoryIdentityLocation,
  replacedCloneId?: (location: RepositoryIdentityLocation) => string | undefined,
): string {
  const marker = sharedGitCloneId(location) ?? readIdentityFile(location.identityPath);
  if (marker !== undefined) return marker;
  const legacy = bareFolderCloneId(dirname(location.identityPath))
    ?? legacyIdAnswer(location.workspaceRoot, runGit(location.workspaceRoot, LEGACY_ID_ARGS, { question: "read-config" }));
  const configured = legacy !== undefined && CLONE_ID.test(legacy) ? legacy : undefined;
  const directory = configured === undefined ? directoryCloneId(dirname(location.identityPath)) : undefined;
  const stable = configured ?? directory;
  // When a recorded checkout's id file was removed and the folder is writable, mint a new clone id instead of reusing
  // its directory-derived id: otherwise re-recording treats the removed id file as the same clone.
  const candidate = configured ?? (directory !== undefined && directory !== replacedCloneId?.(location) ? directory : undefined);
  try {
    return readOrCreateIdentity(location.identityPath, () => candidate ?? `git:${randomUUID()}`);
  } catch (error) {
    if (stable && ["EACCES", "EPERM", "EROFS"].includes(errorCode(error) ?? "")) return readIdentityFile(location.identityPath) ?? stable;
    throw error;
  }
}

/**
 * `workspace`'s clone id, created on first use and stored atomically in Git's common metadata directory. Linked
 * worktrees share it; clones and forks receive a new one; a legacy `rerail.repository-id` Git config value is adopted
 * when it is a well-formed id. Folders outside Git use the same file contract under `.rerail`, which must not be a
 * symlink; there an id file not created yet takes the id `recordedIdAt` gives for the folder, where the caller holds
 * one, else a new one.
 */
export function resolveCloneId(
  workspace: string,
  recordedIdAt?: (location: RepositoryIdentityLocation) => string | undefined,
  replacedCloneId?: (location: RepositoryIdentityLocation) => string | undefined,
): { cloneId: string; location: RepositoryIdentityLocation } {
  const location = repositoryIdentityLocation(workspace);
  if (location.git) return { cloneId: gitCloneId(location, replacedCloneId), location };
  // No identity is made for a folder Git gave no answer for: it may be a checkout, and Git is asked again next time.
  if (location.unanswered !== undefined) throw location.unanswered;
  const shared = sharedGitCloneId(location);
  if (shared !== undefined) return { cloneId: shared, location };
  const directory = dirname(location.identityPath);
  // Created first, so two processes recording the same folder at once both succeed; whichever made it, it must be a
  // real directory, never a symlink (lstat).
  try {
    mkdirSync(directory, { mode: 0o700 });
  } catch (error) {
    if (errorCode(error) !== "EEXIST") throw error;
    if (!lstatSync(directory).isDirectory()) throw new Error(`${directory} is not a directory Rerail can keep its identity in`);
  }
  return { cloneId: readOrCreateIdentity(location.identityPath, () => recordedIdAt?.(location) ?? randomUUID()), location };
}

export type { RemoteAddress } from "./checkouts/kept-remote.js";

/**
 * The checkout's `origin` remote, else its only remote; undefined with no remote or several and no `origin`. Git's
 * answer, "no remote" included, is kept while the configuration it comes from reads the same ({@link remoteSource}),
 * so a remote added later is found, and recording every worktree of a clone with no remote asks Git once, not twice
 * per worktree. It is kept only while the engine's owner of its Git reads stands, or under `GIT_CONFIG_NOSYSTEM`:
 * before that, as in a process that has made no engine read, each call asks Git.
 */
export function readRemoteAddress(root: string): RemoteAddress | undefined {
  return readRemoteAnswer(root).remote;
}

/** A checkout's remote as {@link readRemoteAddress} reads it, and whether Git answered every question asked for it. */
export interface RemoteAnswer {
  readonly remote: RemoteAddress | undefined;
  /**
   * False where a Git asked gave no answer (it could not start, ran past its time limit, was killed or failed otherwise):
   * `remote` is then no answer of Git's, "no remote" included, and nothing keeps it.
   */
  readonly answered: boolean;
  /** True where the Git that gave no answer ran to its time limit. */
  readonly ranToLimit: boolean;
}

/** {@link readRemoteAddress}, saying whether Git answered ({@link RemoteAnswer}); a kept answer is one Git gave. */
export function readRemoteAnswer(root: string): RemoteAnswer {
  const source = remoteSource(root);
  const kept = keptRemote(source);
  if (kept !== undefined) return { remote: kept.remote, answered: true, ranToLimit: false };
  const answers: GitResult[] = [];
  // The read ends at the first ask Git gives no answer to: it is unanswered from then on, and the next ask would cost
  // another start, or wait as long again.
  for (let step = remoteStep(answers); "ask" in step && answers.every(answer => answer.status === 0); step = remoteStep(answers)) {
    answers.push(runGit(root, step.ask, { question: "read-remote" }));
  }
  return answeredRemote(source, answers);
}

/**
 * Whether an answer of Git's for `root`'s remote can be kept ({@link remoteSource}), as a session's open keeps one, and
 * none is kept yet ({@link keptRemote}): false once one is, and for a clone whose remote no answer of Git's is kept for.
 */
export function remoteAnswerAwaited(root: string): boolean {
  const source = remoteSource(root);
  return source !== undefined && keptRemote(source) === undefined;
}

/** Whether `error` ended a Git that ran past its time limit, which {@link runGit} gives as `spawnSync` does: `ETIMEDOUT`. */
function ranToLimit(error: unknown): boolean {
  return (error as NodeJS.ErrnoException | undefined)?.code === "ETIMEDOUT";
}

/** Whether Git, asked where `location`'s folder is, ran to its time limit ({@link RepositoryIdentityLocation.unanswered}). */
export function placementRanToLimit(location: RepositoryIdentityLocation): boolean {
  return ranToLimit(location.unanswered?.cause);
}

/** {@link readRemoteAddress} for `root` learnt without blocking the caller's thread, unless a kept answer stands. */
export async function learnRemoteAddress(root: string, options: GitReadOptions = {}): Promise<void> {
  const source = await remoteSourceWithoutBlocking(root, options);
  if (source === undefined || keptRemote(source) !== undefined) return;
  const answers: GitResult[] = [];
  // Each question depends on the answer before it.
  for (let step = remoteStep(answers); "ask" in step; step = remoteStep(answers)) answers.push(await runGitAsync(root, step.ask, { ...options, question: "read-remote" }));
  answeredRemote(source, answers);
}

/** The next Git question on the way to a checkout's remote, given the answers so far, or the remote they give. */
type RemoteStep = { readonly ask: readonly string[] } | { readonly remote: RemoteAddress | undefined };

/** Trimmed stdout of an answer Git gave, or undefined when it failed. */
function textOf(answer: GitResult): string | undefined {
  return answer.status === 0 ? answer.stdout.trim() : undefined;
}

/**
 * `origin`'s address (`ls-remote --get-url` gives the name back when no remote has it), else the address of the only
 * remote `git remote` lists.
 */
function remoteStep(answers: readonly GitResult[]): RemoteStep {
  const [origin, names, url] = answers;
  if (origin === undefined) return { ask: ["ls-remote", "--get-url", "origin"] };
  const originUrl = textOf(origin);
  if (originUrl !== undefined && originUrl !== "" && originUrl !== "origin") return { remote: { name: "origin", url: originUrl } };
  if (names === undefined) return { ask: ["remote"] };
  return soleRemoteStep(names, url);
}

function soleRemoteStep(names: GitResult, url: GitResult | undefined): RemoteStep {
  const remotes = (textOf(names) ?? "").split("\n").map(name => name.trim()).filter(name => name.length > 0);
  if (remotes.length !== 1) return { remote: undefined };
  const [name] = remotes as [string];
  if (url === undefined) return { ask: ["remote", "get-url", "--", name] };
  const address = textOf(url);
  return { remote: address === undefined || address === "" ? undefined : { name, url: address } };
}

/**
 * The remote the answers give, and whether Git answered every question: each of these asks Git answers with exit 0, its
 * "no remote" too (`ls-remote --get-url` gives the name back, `git remote` lists none). Kept under the source's facts
 * only when Git answered: a Git that failed answers no remote, as before, says so, and is asked again next time.
 */
function answeredRemote(source: RemoteSource | undefined, answers: readonly GitResult[]): RemoteAnswer {
  const step = remoteStep(answers);
  const remote = "remote" in step ? step.remote : undefined;
  const answered = answers.every(answer => answer.status === 0);
  if (source !== undefined && answered) keepRemote(source, remote);
  return { remote, answered, ranToLimit: answers.some(answer => ranToLimit(answer.error)) };
}
const SCHEME = /^[A-Za-z][A-Za-z0-9+.-]*:\/\//;
const SCP_FORM = /^(?:[^@/]+@)?([^:/]+):(.*)$/;

function splitAddress(address: string): { host: string; path: string } | undefined {
  return SCHEME.test(address) ? splitUrl(address) : splitScpForm(address);
}

/** A `scheme://[user@]host[:port]/path` address; a `file://` one is a local path. */
function splitUrl(address: string): { host: string; path: string } | undefined {
  if (/^file:\/\//i.test(address)) return undefined;
  const rest = address.replace(SCHEME, "");
  const slash = rest.indexOf("/");
  const authority = slash === -1 ? rest : rest.slice(0, slash);
  const host = authority.slice(authority.lastIndexOf("@") + 1).replace(/:\d*$/, "");
  return { host, path: slash === -1 ? "" : rest.slice(slash) };
}

/** A `[user@]host:path` address. */
function splitScpForm(address: string): { host: string; path: string } | undefined {
  const scp = SCP_FORM.exec(address);
  // A single-letter "host" is a Windows drive (`C:/repo`, `C:\repo`), which is a local path.
  if (scp === null || scp[1]!.length === 1) return undefined;
  return { host: scp[1]!, path: scp[2]! };
}

/**
 * `remote:<host>/<path>` for a Git remote address, so the ssh, scp and https forms of one repository agree:
 * scheme, `user@` and port dropped, `//` collapsed, trailing `/`, `.git`, `/` stripped, lowercased. A `file://`
 * or local path gives undefined. An ssh `Host` alias stays its own host.
 */
export function normalizeRemoteAddress(url: string): RepositoryKey | undefined {
  const parts = splitAddress(url.trim());
  if (parts === undefined) return undefined;
  const path = parts.path.replace(/\/{2,}/g, "/").replace(/^\//, "").replace(/\/$/, "").replace(/\.git$/i, "").replace(/\/$/, "");
  if (parts.host === "" || path === "") return undefined;
  return `remote:${parts.host}/${path}`.toLowerCase();
}

/** The repository key: the normalised remote address when there is one, else `clone:<clone id>`. */
export function repositoryKeyOf(remote: RemoteAddress | undefined, cloneId: string): RepositoryKey {
  return (remote === undefined ? undefined : normalizeRemoteAddress(remote.url)) ?? `clone:${cloneId}`;
}
