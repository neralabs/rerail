/**
 * The repositories and checkouts Rerail knows on this machine. A checkout is recorded once, under its
 * physical git top-level, and belongs to one repository: the repository of another checkout of the same clone, else
 * the one its `origin` (or sole) remote names, else a repository of its own keyed by its clone id.
 */
import { accessSync, constants as fsConstants, lstatSync, statSync } from "node:fs";
import { opendir, readFile, stat } from "node:fs/promises";
import { homedir } from "node:os";
import { basename, dirname, join, parse, resolve, sep } from "node:path";
import { and, eq, getTableColumns, inArray, isNotNull, ne, notInArray, sql } from "drizzle-orm";
import { earlierPhysicalPath, physicalPath, storedPath, storedPathAsync, withinCheckout } from "./checkout-control.js";
import type { RerailDatabase } from "../storage/database.js";
import { gitExecutable, GitUnavailableError, runGitAsync } from "../git.js";
import { mergeAssistExperimentEnabled } from "../experimental-features.js";
import { agentSession } from "../agent-session.js";
import type { CheckoutContext, CheckoutRecord, RepositoryKey, RepositoryRecord, RepositoryStatus } from "./repository-model.js";
import {
  directoryCloneId,
  folderIdentity,
  GIT_IDENTITY_FILE,
  folderMarkerCloneId,
  normalizeRemoteAddress,
  outsideGit,
  readCloneIdAt,
  readRemoteAnswer,
  remoteAnswerAwaited,
  repositoryFolderName,
  repositoryIdentityLocation,
  resolveCloneId,
  worktreeRegistry,
  WorktreeRegistryPass,
  type CloneIdRead,
  type RemoteAnswer,
  type RepositoryIdentityLocation,
} from "./repository-identity.js";
import { filePlacementInputs, fileText, placementInputs } from "./checkouts/git-placement.js";
import { foldersBelowTop, noneBecameRepository, type FolderBelowTop } from "./checkouts/folders-below-top.js";
import { configFilesText, includesAnother, remoteConfigFiles } from "./checkouts/kept-remote.js";
import { checkouts, mergeAssistState, repositories, ruleSettings } from "../storage/schema.js";
import { nameOnce, storedArray, storedItems, type StoredListLog } from "../storage/stored-list.js";
import { openRecordWriter, type RecordWriter } from "../storage/record-writes.js";
import { clearRecordedMemo, notifyCheckoutForgotten } from "./checkouts/checkout-catalog-eviction.js";
import { checkoutRecords, releaseCheckouts } from "./checkouts/checkout-removal.js";

type Reader = Pick<RerailDatabase, "select">;
type Writer = Pick<RerailDatabase, "select" | "insert" | "update" | "delete">;
/** A reader that knows its database file, which the line naming a repository whose aliases do not read names (`listedRow`). */
type FileReader = Reader & Pick<RerailDatabase, "$client">;

const CLONE_KEY_PREFIX = "clone:";

/** A remote-keyed repository is named after the remote's last path segment; a clone-keyed one keeps `folderName`. */
function displayNameFor(repositoryKey: RepositoryKey, folderName: string): string {
  return repositoryKey.startsWith(CLONE_KEY_PREFIX) ? folderName : repositoryKey.slice(repositoryKey.lastIndexOf("/") + 1);
}

/** The repository a scan of `workspace` reports when no catalog records it: the remote's, else its clone's own. */
export function standaloneRepository(workspace: string): { key: RepositoryKey; displayName: string } {
  const { cloneId, location } = resolveCloneId(workspace);
  const key = remoteKeyOf(location) ?? `${CLONE_KEY_PREFIX}${cloneId}`;
  return { key, displayName: displayNameFor(key, repositoryFolderName(location)) };
}

type RepositoryRow = typeof repositories.$inferSelect;

/** The contract's view of a row: a repository nobody started or stopped yet is off. */
function recordOf(row: RepositoryRow): RepositoryRecord {
  return { ...row, started: row.started === true };
}

/** The row `key` names, read as the list reads it (`storedRow`). */
function repositoryRow(db: FileReader, key: RepositoryKey): StoredRow | undefined {
  const row = db.select(LISTED_COLUMNS).from(repositories).where(eq(repositories.repositoryKey, key)).get();
  return row === undefined ? undefined : storedRow(row, db.$client.name);
}

/**
 * The repository `key` names: its own key, else the one that lists it as an alias. Each row is read as the list reads
 * it (`listedRow`): a repository whose aliases do not read is still found by its own key and matches no alias, rather
 * than failing the lookup of every checkout not recorded yet, and the list's line names it.
 */
function repositoryByKeyOrAlias(db: FileReader, key: RepositoryKey): StoredRow | undefined {
  return repositoryRow(db, key)
    ?? db.select(LISTED_COLUMNS).from(repositories).where(ne(repositories.aliases, [])).all()
      .map(row => storedRow(row, db.$client.name)).find(row => row.aliases.includes(key));
}

/**
 * The normalised key of the checkout's `origin` or sole remote; undefined without one or without git. A folder outside
 * Git ({@link outsideGit}) has no remote, so Git is not started to say so. A folder with no work tree that Git still
 * places in a repository, a bare repository or a folder inside a `.git`, is keyed by that repository's remote.
 */
function remoteKeyOf(location: RepositoryIdentityLocation): RepositoryKey | undefined {
  return remoteKeyAnswer(location).key;
}

/**
 * {@link remoteKeyOf}, whether Git answered every question it was asked for it, and whether a Git asked ran to its time
 * limit ({@link readRemoteAnswer}): a folder outside Git, for which no Git is asked, answered; where no Git is found,
 * none did.
 */
function remoteKeyAnswer(location: RepositoryIdentityLocation): { readonly key: RepositoryKey | undefined } & Omit<RemoteAnswer, "remote"> {
  if (!location.git && outsideGit(location.workspaceRoot)) return { key: undefined, answered: true, ranToLimit: false };
  try {
    const { remote, ...answer } = readRemoteAnswer(location.workspaceRoot);
    return { key: remote === undefined ? undefined : normalizeRemoteAddress(remote.url), ...answer };
  } catch (error) {
    if (error instanceof GitUnavailableError) return { key: undefined, answered: false, ranToLimit: false };
    throw error;
  }
}

function contextOf<C extends string | null>(
  location: RepositoryIdentityLocation,
  checkoutPath: string,
  repositoryKey: RepositoryKey,
  cloneId: C,
  main = location.main,
): CheckoutContext & { readonly cloneId: C } {
  const earlierCheckoutPath = earlierKeyOf(location, checkoutPath);
  return { checkoutPath, repositoryKey, cloneId, git: location.git, main, ...(earlierCheckoutPath === undefined ? {} : { earlierCheckoutPath }) };
}

/**
 * The key Rerail 0.1.4 and earlier recorded a folder outside git under on Windows, where it is not `checkoutPath`: the
 * JS realpath of the folder as the caller spelt it, which keeps a mapped or `subst` drive letter and the letter case
 * typed, where this build keys it by the spelling the disk stores. A git checkout is keyed by git's top level in both.
 * Undefined, never a throw, where that realpath fails ({@link earlierKeyAt}), so a record or lookup goes on under the
 * stored key alone.
 */
function earlierKeyOf(location: Pick<RepositoryIdentityLocation, "git" | "workspaceRoot">, checkoutPath: string): string | undefined {
  if (location.git || process.platform !== "win32" || location.workspaceRoot === checkoutPath) return undefined;
  const earlier = earlierKeyAt(location.workspaceRoot);
  return earlier === checkoutPath ? undefined : earlier;
}

/**
 * `checkout` as a caller that spelt its folder `spelling` finds it: with the key Rerail 0.1.4 and earlier recorded the
 * folder under for that spelling ({@link earlierKeyOf}) where it is another; `checkout` itself where the spelling does
 * not resolve.
 */
export function spelledCheckout(checkout: CheckoutContext | undefined, spelling: string): CheckoutContext | undefined {
  if (checkout === undefined) return undefined;
  const earlierCheckoutPath = earlierKeyOf({ git: checkout.git, workspaceRoot: spelling }, checkout.checkoutPath);
  return earlierCheckoutPath === undefined ? checkout : { ...checkout, earlierCheckoutPath };
}

/**
 * The keys {@link earlierPhysicalPath} gave folder spellings this process asked about, at most
 * {@link EARLIER_KEYS_HELD} of them. A daemon checks the start state of a session's folder on each of its events, so
 * the realpath runs once per spelling rather than once per event; a link in the path changed while this process runs
 * keeps the key it had.
 */
const earlierKeys = new Map<string, string>();

/**
 * The most spellings {@link earlierKeys} holds: a caller can send any spelling, and each new one past the bound drops
 * the one added first; a hit moves nothing. A daemon meets one or two per folder outside Git; a spelling dropped is
 * resolved again once, at the cost of one realpath.
 */
export const EARLIER_KEYS_HELD = 256;

/**
 * {@link earlierPhysicalPath} of `folder`, kept in {@link earlierKeys}; undefined where it throws. The earlier key is a
 * fallback, so a realpath that throws, for any reason, must never break the lookup under the stored key: the catch
 * gives no earlier key. No volume is known where the JS realpath throws and the native one, which forms the stored
 * key, works. A spelling that threw is not kept, so its next lookup tries again.
 */
function earlierKeyAt(folder: string): string | undefined {
  let key = earlierKeys.get(folder);
  if (key === undefined) {
    try {
      key = earlierPhysicalPath(folder);
    } catch {
      return undefined;
    }
    earlierKeys.set(folder, key);
    if (earlierKeys.size > EARLIER_KEYS_HELD) earlierKeys.delete(earlierKeys.keys().next().value!);
  }
  return key;
}

/** The most values one statement binds: SQLite refuses a statement with more than 32,766 variables (999 before 3.32). */
const PATHS_PER_STATEMENT = 500;

/** `values` in runs of at most {@link PATHS_PER_STATEMENT}, one run per statement; none for none. */
function statementRuns(values: readonly string[]): string[][] {
  const runs: string[][] = [];
  for (let start = 0; start < values.length; start += PATHS_PER_STATEMENT) runs.push(values.slice(start, start + PATHS_PER_STATEMENT));
  return runs;
}

/** A forgotten checkout's own rows go with it: its rule settings, and what Merge Assist found and scanned there. */
function deleteCheckoutSettings(db: Writer, checkoutPaths: readonly string[]): void {
  for (const paths of statementRuns(checkoutPaths)) {
    db.delete(ruleSettings).where(and(eq(ruleSettings.ownerKind, "checkout"), inArray(ruleSettings.ownerId, paths))).run();
  }
  // The keys `runtime/merge-assist/state.ts` keeps per checkout (`STATE_KEYS`).
  const keys = checkoutPaths.flatMap(path => [`conflicts:${path}`, `scan:${path}`, `scanning:${path}`, `unheard:${path}`]);
  for (const run of statementRuns(keys)) db.delete(mergeAssistState).where(inArray(mergeAssistState.key, run)).run();
}

/** The keys `runtime/merge-assist/state.ts` keeps per repository (`STATE_KEYS`): the person's settings, and `gh` readiness. */
const mergeAssistSettingsKey = (key: RepositoryKey): string => `settings:${key}`;
const mergeAssistGithubKey = (key: RepositoryKey): string => `github:${key}`;

/** A removed repository's own rows go with it: its rule settings, and its Merge Assist settings and `gh` readiness. */
function deleteRepositorySettings(db: Writer, key: RepositoryKey): void {
  db.delete(ruleSettings).where(and(eq(ruleSettings.ownerKind, "repository"), eq(ruleSettings.ownerId, key))).run();
  db.delete(mergeAssistState).where(inArray(mergeAssistState.key, [mergeAssistSettingsKey(key), mergeAssistGithubKey(key)])).run();
}

/**
 * Clone-keyed repositories whose remote each catalog already tried to adopt in this process (a process can hold
 * several catalogs); a clone with no remote is checked again.
 */
const adoptionChecked = new WeakMap<object, Set<RepositoryKey>>();

function adoptedIn(db: RerailDatabase): Set<RepositoryKey> {
  let checked = adoptionChecked.get(db);
  if (checked === undefined) adoptionChecked.set(db, checked = new Set());
  return checked;
}

/** Clone-keyed repositories an automatic recording left out of a known repository their remote names, each logged once. */
const adoptionDeferred = new Set<RepositoryKey>();

/**
 * Who records a checkout: `person`, an explicit action of the person's (`rerail start`, set-up, a CLI command run in a
 * terminal of their own); `automatic`, a recording no person asked for (a session's start, a hook, a tool call, a
 * worktree a session edits in, a CLI command a coding agent runs). An automatic recording never moves a recorded path to
 * another repository, nor accepts one into a repository Rerail knew: what is in the folder (its clone id file, its
 * remote) is the coding agent's to change, and only the person decides it belongs elsewhere.
 */
export type RecordedBy = "person" | "automatic";

/**
 * Who a CLI command records as ({@link RecordedBy}): the person in a terminal of their own, else, in a coding agent's
 * session ({@link agentSession}), an automatic recording, as the agent may run any command the person may.
 */
export function cliRecordedBy(env: NodeJS.ProcessEnv = process.env): RecordedBy {
  return agentSession(env) === undefined ? "person" : "automatic";
}

/**
 * Refuses a command recorded `by` an automatic recording ({@link RecordedBy}), a coding agent's, that would act on the
 * repository of `checkout` where no person accepted it there ({@link checkoutAccepted}): starting, stopping, setting up
 * or adding rules there would change a repository the folder only names, which the agent can set.
 */
export function refuseUnacceptedForAgent(db: Reader, checkout: Pick<CheckoutContext, "checkoutPath" | "repositoryKey">, by: RecordedBy): void {
  if (by === "automatic" && !checkoutAccepted(db, checkout)) {
    throw new Error(`Rerail checks nothing in ${checkout.checkoutPath} until a person accepts it into the repository its remote names, `
      + "so a coding agent changes nothing of that repository there: the person runs rerail start there, in a terminal of their own");
  }
}

/**
 * Record the checkout `workspace` is in, creating its clone id, repository and checkout rows as needed. A path
 * recorded for another clone id (a re-clone) is recorded again and loses its own settings. A clone-keyed repository
 * adopts the checkout's remote once per process. Given the database's record writer, `records`, a checkout recorded
 * with the same clone id is only seen again, which never waits for another process's write lock ({@link seenCheckout}),
 * but for that adoption: the first time a process sees a remote on a clone-keyed checkout, it writes on `db`, which
 * waits for the lock as before.
 *
 * Who records it, `by` ({@link RecordedBy}), every caller names: a person's recording accepts the checkout, so a caller
 * a person's own action does not drive passes `automatic`. Recorded automatically, a path whose recorded row its clone
 * id file no longer names (removed, or another clone's) is refused, its row and the folder left as they are: no clone id
 * is made there, and the error says why and that `rerail start` records it again; only a linked worktree an accepted
 * checkout of its clone lists in its Git registry takes such a path over ({@link refuseAutomaticRefile}). A new checkout
 * it records in a repository Rerail knew by what is in the folder alone is not accepted, and a new repository it makes
 * is keyed by the clone id, never by the remote ({@link recordCheckoutRow}). Nor does a clone-keyed repository adopt a
 * remote then: it stays as it is until the person records it.
 */
export function recordCheckout(
  db: RerailDatabase,
  workspace: string,
  by: RecordedBy,
  now = Date.now(),
  records?: RecordWriter,
): CheckoutContext & { readonly cloneId: string } {
  return recordListedCheckout(db, workspace, now, records, by, undefined);
}

/**
 * {@link recordCheckout}, given whether an accepted checkout of the clone lists the checkout in its Git registry where the
 * caller has read that already (`listed`), as {@link recordStartedWorktree} has, so the registry is not read again.
 */
function recordListedCheckout(
  db: RerailDatabase, workspace: string, now: number, records: RecordWriter | undefined, by: RecordedBy, listed: boolean | undefined,
): CheckoutContext & { readonly cloneId: string } {
  const located = repositoryIdentityLocation(workspace);
  refuseUnboundedFolder(located);
  if (by === "automatic") refuseAutomaticRefile(db, located, listed);
  const { cloneId, location } = resolveCloneId(
    workspace,
    placed => refusedCheckoutCloneId(db, placed),
    placed => db.select({ cloneId: checkouts.cloneId }).from(checkouts).where(eq(checkouts.checkoutPath, physicalPath(placed.workspaceRoot))).get()?.cloneId,
  );
  const checkoutPath = physicalPath(location.workspaceRoot);
  const resolvedListed = listed ?? automaticListing(db, location, checkoutPath, cloneId, by);
  const regularMainPath = verifiedMainCheckout(db, location, checkoutPath, cloneId, by, resolvedListed);
  const barePlan = regularMainPath === undefined ? bareClonePrimaryPlan(db, location, checkoutPath, cloneId, by) : undefined;
  const verifiedMainPath = regularMainPath ?? (barePlan?.kind === "peer" ? barePlan.mainPath : undefined);
  const promoteSelfToMain = barePlan?.kind === "self";
  const staleMainPaths = barePlan?.staleMainPaths ?? [];
  const seen: SeenAt = {
    location,
    checkoutPath,
    cloneId,
    now,
    by,
    listed: resolvedListed,
    verifiedMainPath,
    promoteSelfToMain,
    staleMainPaths,
  };
  const repositoryKey = (records === undefined ? undefined : seenCheckout(db, records, seen))
    // `db` itself, not the transaction's handle, so a line `listedRow` writes names the file; both run on its one connection.
    ?? db.transaction(() => recordCheckoutRow(db, seen), { behavior: "immediate" });
  const recordedMain = by === "person"
    ? (location.main || promoteSelfToMain)
    : (db.select({ main: checkouts.main }).from(checkouts).where(eq(checkouts.checkoutPath, checkoutPath)).get()?.main ?? location.main);
  return adoptRemoteOnce(db, contextOf(location, checkoutPath, repositoryKey, cloneId, recordedMain), location, now, by);
}

/** Trimmed text of `HEAD` inside `gitFolder`, read directly from disk; undefined when absent or unreadable. */
function headFileText(gitFolder: string): string | undefined {
  const read = fileText(join(gitFolder, "HEAD"));
  return read === undefined || read === "none" ? undefined : read.text.trim();
}

/** Whether `path` currently exists on disk as a directory (without following a symlink). */
function isDirectoryOnDisk(path: string): boolean {
  try {
    return lstatSync(path).isDirectory();
  } catch {
    return false;
  }
}

/**
 * Primary-checkout plan for a linked worktree of a bare clone (`git clone --bare` + `git worktree add`).
 * Strictly person-authorized (`by === "person"`): an automatic recording from a coding agent never promotes a linked
 * worktree to `main = true`.
 *
 * When this bare clone has no accepted on-disk working checkout with `main = true`:
 * - prefers the listed on-disk worktree checked out on `commonDir/HEAD` (returning `self` when that is `checkoutPath`,
 *   or `peer` to auto-register that default-branch worktree, mirroring `verifiedMainCheckout`);
 * - otherwise promotes `checkoutPath` itself (`self`), returning any off-disk `main = true` rows of this clone in
 *   `staleMainPaths` so the write transaction demotes them cleanly.
 * When `checkoutPath` is already recorded with `main = true`, returns `self` so re-recording keeps it sticky even if
 * `worktreeRegistry` temporarily fails to answer.
 */
function bareClonePrimaryPlan(
  db: FileReader, location: RepositoryIdentityLocation, checkoutPath: string, cloneId: string, by: RecordedBy,
): { readonly kind: "self"; readonly staleMainPaths: readonly string[] } | { readonly kind: "peer"; readonly mainPath: string; readonly staleMainPaths: readonly string[] } | undefined {
  if (by !== "person" || !location.git || location.main) return undefined;
  const commonDir = physicalPath(dirname(location.identityPath));
  const existingMains = db.select({ checkoutPath: checkouts.checkoutPath }).from(checkouts)
    .where(and(eq(checkouts.cloneId, cloneId), eq(checkouts.accepted, true), eq(checkouts.main, true))).all()
    .filter(row => row.checkoutPath !== commonDir);
  const selfAlreadyMain = existingMains.some(row => row.checkoutPath === checkoutPath);
  const registry = worktreeRegistry(checkoutPath);
  if (registry === undefined) return selfAlreadyMain ? { kind: "self", staleMainPaths: [] } : undefined;
  if (!registry.bare || registry.commonDirectory !== commonDir) return undefined;
  const listedPaths: string[] = [];
  let listsSelf = false;
  for (const raw of registry.worktrees) {
    try {
      const path = storedPath(raw);
      if (path === checkoutPath) listsSelf = true;
      if (path !== commonDir) listedPaths.push(path);
    } catch {
      // Skip off-disk or unresolvable worktree entries.
    }
  }
  if (!listsSelf) return undefined;
  if (selfAlreadyMain) return { kind: "self", staleMainPaths: [] };
  if (existingMains.some(row => isDirectoryOnDisk(row.checkoutPath))) return undefined;
  const staleMainPaths = existingMains.map(row => row.checkoutPath);
  const bareHead = headFileText(commonDir);
  if (bareHead !== undefined && bareHead.startsWith("ref: ")) {
    const ownInputs = filePlacementInputs(checkoutPath);
    if (ownInputs !== undefined && headFileText(ownInputs.gitFolder) === bareHead) return { kind: "self", staleMainPaths };
    for (const candidate of listedPaths) {
      if (candidate === checkoutPath || !isDirectoryOnDisk(candidate)) continue;
      const inputs = filePlacementInputs(candidate);
      if (inputs === undefined || inputs.realCommon !== commonDir) continue;
      if (headFileText(inputs.gitFolder) === bareHead) return { kind: "peer", mainPath: candidate, staleMainPaths };
    }
  }
  return { kind: "self", staleMainPaths };
}

/**
 * When recording a linked worktree, resolves and verifies its clone's main checkout on disk (via Git's `commonDir` and
 * `WorktreeRegistryPass`, so a forged `.git` file cannot claim an unrelated repo) whenever that main checkout is not
 * already recorded as accepted and main for this clone. Auto-recording it keeps `main` automatically on (`started: null`,
 * inheriting the repository's start state) and spreads its `.rerail/rules/` without requiring a separate `rerail start`
 * inside `main`.
 */
function verifiedMainCheckout(
  db: FileReader, location: RepositoryIdentityLocation, checkoutPath: string, cloneId: string, by: RecordedBy, listed: boolean,
): string | undefined {
  if (!location.git || location.main) return undefined;
  if (by !== "person") {
    const worktreeRow = db.select({ cloneId: checkouts.cloneId, accepted: checkouts.accepted })
      .from(checkouts).where(eq(checkouts.checkoutPath, checkoutPath)).get();
    const willAccept = worktreeRow?.cloneId === cloneId ? worktreeRow.accepted : listed;
    if (!willAccept) return undefined;
  }
  const commonDir = physicalPath(dirname(location.identityPath));
  if (basename(commonDir) !== ".git") return undefined;
  const candidate = physicalPath(dirname(commonDir));
  if (candidate === checkoutPath) return undefined;
  const existing = db.select({ cloneId: checkouts.cloneId, accepted: checkouts.accepted, main: checkouts.main })
    .from(checkouts).where(eq(checkouts.checkoutPath, candidate)).get();
  if (existing !== undefined && (existing.cloneId !== cloneId || (existing.accepted && existing.main))) return undefined;
  try {
    if (!statSync(candidate).isDirectory()) return undefined;
  } catch {
    return undefined;
  }
  const mainLocation = repositoryIdentityLocation(candidate);
  if (!mainLocation.git || !mainLocation.main) return undefined;
  if (physicalPath(dirname(mainLocation.identityPath)) !== commonDir) return undefined;
  if (!new WorktreeRegistryPass().lists(candidate, commonDir, checkoutPath)) return undefined;
  return candidate;
}

/**
 * For an automatic recording of a path with no row of its clone yet, whether an accepted checkout of the clone lists
 * it in its Git registry ({@link listedByAcceptedPeer}): asked here, before the write transaction, as it may run Git.
 * False where it is not asked: a person's recording, a path recorded already for the clone, and a clone Rerail knows no
 * checkout or repository of, which joins no repository by its id and needs no answer.
 */
function automaticListing(db: FileReader, location: RepositoryIdentityLocation, checkoutPath: string, cloneId: string, by: RecordedBy): boolean {
  if (by === "person") return false;
  const recorded = db.select({ cloneId: checkouts.cloneId }).from(checkouts).where(eq(checkouts.checkoutPath, checkoutPath)).get();
  return recorded?.cloneId !== cloneId && cloneRepository(db, cloneId) !== undefined && listedByAcceptedPeer(db, location, checkoutPath, cloneId);
}

/**
 * Why an automatic recording leaves the row at `checkoutPath` as it is ({@link refuseAutomaticRefile}): the checkout
 * stays unrecorded for the caller, which runs no repository's rules there, until the person records it.
 */
export class AutomaticRecordingRefused extends Error {
  constructor(readonly checkoutPath: string) {
    super(`Rerail recorded ${checkoutPath} for another clone than its clone id file names now (the file was removed or replaced), `
      + "so it records it again only when you ask it to: run rerail start there, in a terminal of your own");
    this.name = "AutomaticRecordingRefused";
  }
}

/**
 * Refuses an automatic recording of `location`, read before anything is written, where a row not its own is at its path
 * ({@link isOwnRow}) and the recording would file the checkout in another repository Rerail knows, by the clone id its id
 * file names or by its remote ({@link refileTarget}): a removed or copied id file, or a remote, alone never moves a
 * recorded path to another known repository. A folder made a repository of its own (`git init` in a recorded plain
 * folder) records again into a new repository, or the one it was in; and a linked worktree an accepted checkout of its
 * clone lists in its Git registry ({@link listedByAcceptedPeer}) takes the path over, as Git itself records it.
 */
/**
 * The clone id recorded on disk at `location`: for a folder outside Git that also serves as a Git common directory (a
 * bare repository, matching `resolveCloneId` and `checkoutIdentity`), its shared Git identity file wins over its folder
 * marker.
 */
function readLocationCloneId(location: RepositoryIdentityLocation): CloneIdRead {
  if (!location.git) {
    const shared = readCloneIdAt(join(location.workspaceRoot, GIT_IDENTITY_FILE));
    if (shared.kind !== "absent") return shared;
  }
  return readCloneIdAt(location.identityPath);
}

function refuseAutomaticRefile(db: FileReader, location: RepositoryIdentityLocation, listed: boolean | undefined): void {
  const checkoutPath = physicalPath(location.workspaceRoot);
  const read = readLocationCloneId(location);
  const row = rowAt(db, location, checkoutPath, read);
  if (row === undefined || row.own) return;
  if (read.kind === "id" && (listed ?? listedByAcceptedPeer(db, location, checkoutPath, read.cloneId))) return;
  const target = refileTarget(db, location, read.kind === "id" ? read.cloneId : undefined);
  if (target !== undefined && target !== row.key) throw new AutomaticRecordingRefused(checkoutPath);
}

/**
 * The known repository a recording of `location` with clone id `cloneId` would join (a recorded checkout of the clone,
 * the repository keyed by its id, else the repository its remote names); undefined where it would make a new one.
 */
function refileTarget(db: FileReader, location: RepositoryIdentityLocation, cloneId: string | undefined): RepositoryKey | undefined {
  return (cloneId === undefined ? undefined : cloneRepository(db, cloneId)) ?? remoteRepository(db, location, () => remoteKeyOf(location));
}

/** A checkout as `recordCheckout` resolved it, when it was seen, who records it, and its {@link automaticListing}. */
interface SeenAt {
  readonly location: RepositoryIdentityLocation;
  readonly checkoutPath: string;
  readonly cloneId: string;
  readonly now: number;
  readonly by: RecordedBy;
  readonly listed: boolean;
  readonly verifiedMainPath: string | undefined;
  readonly promoteSelfToMain: boolean;
  readonly staleMainPaths: readonly string[];
}

/**
 * The repository of the checkout recorded at `checkoutPath` for `cloneId`, read as the database holds it now, with no
 * lock; its record (`recordCheckoutRow`, the statements of `recordCheckout`'s transaction, which here only move its
 * seen time) is a record write: made at once when the write lock is free, else kept until another process gives the
 * lock back, so a session's start in a checkout Rerail knows never waits for the lock on the daemon's thread. Made
 * later, it records the checkout again if it was forgotten meanwhile. Undefined, nothing written, for a checkout
 * recorded under another clone id or not at all, which takes the transaction: its repository comes from its write.
 */
function seenCheckout(db: FileReader, records: RecordWriter, seen: SeenAt): RepositoryKey | undefined {
  if (seen.verifiedMainPath !== undefined || seen.staleMainPaths.length > 0) return undefined;
  const recorded = db.select({ cloneId: checkouts.cloneId, repositoryKey: checkouts.repositoryKey, main: checkouts.main }).from(checkouts)
    .where(eq(checkouts.checkoutPath, seen.checkoutPath)).get();
  if (recorded?.cloneId !== seen.cloneId) return undefined;
  if (!recorded.main && (seen.promoteSelfToMain || (seen.location.git && seen.location.main))) return undefined;
  records.write(database => { recordCheckoutRow(database, seen); });
  return recorded.repositoryKey;
}

/**
 * The clone id recorded at a linked worktree whose Git folder is gone, as `location` was read
 * ({@link RepositoryIdentityLocation.gitFolderGone}): its main checkout was deleted or moved away, or Git pruned its
 * entry, and Git refuses it. That id cannot be read through Git, and the checkout recorded there still names it, as
 * {@link lookupCheckout} reads it; a new id would make the checkout a re-clone, and its repository, start state and
 * settings would go. Undefined in any other folder Git places in no repository, where the id file decides.
 */
function refusedCheckoutCloneId(db: Reader, location: RepositoryIdentityLocation): string | undefined {
  if (location.gitFolderGone !== true) return undefined;
  const checkoutPath = physicalPath(location.workspaceRoot);
  return db.select({ cloneId: checkouts.cloneId }).from(checkouts).where(eq(checkouts.checkoutPath, checkoutPath)).get()?.cloneId;
}

/** Outside git a folder is its own checkout; a filesystem root or the home folder would claim everything below it. */
function refuseUnboundedFolder(located: RepositoryIdentityLocation): void {
  if (located.git) return;
  const physical = physicalPath(located.workspaceRoot);
  if (physical === parse(physical).root || physical === physicalPath(homedir())) {
    // Git gave no answer: the folder may be a checkout (a home folder that is one), and Git's missing answer is why.
    if (located.unanswered !== undefined) throw located.unanswered;
    throw new Error(`${physical} is not a git checkout; Rerail won't treat a filesystem root or your home folder as one`);
  }
}

/** Demotes stale off-disk `main = true` rows of `cloneId` and clears their recorded-rule memos. */
function demoteStaleBareMains(tx: Writer & FileReader, cloneId: string, staleMainPaths: readonly string[]): void {
  if (staleMainPaths.length === 0) return;
  for (const run of statementRuns(staleMainPaths)) {
    tx.update(checkouts).set({ main: false })
      .where(and(eq(checkouts.cloneId, cloneId), inArray(checkouts.checkoutPath, run))).run();
  }
  for (const stale of staleMainPaths) clearRecordedMemo(tx.$client.name, stale);
}

/**
 * The checkout row of `seen`, touched when it is there and written when not; a row of another clone id goes with its
 * settings, but for an automatic recording ({@link RecordedBy}), which leaves it and fails. A person's recording
 * accepts the row. An automatic one writes a new row accepted only where nothing in the folder alone placed it in a
 * repository Rerail knew: a new repository, which it keys by the clone id and never by the remote
 * ({@link remoteRepositoryCreated}), or a linked worktree an accepted checkout of its clone lists (`seen.listed`); its
 * remote, or a clone id no such checkout lists it under, which anyone there can set, leave it not accepted
 * ({@link checkouts}). A row written again in the repository it was in keeps its acceptance. A person's recording that
 * joins a repository Rerail knew by its remote takes back what recordings no person asked for accepted there
 * ({@link unacceptAutomaticClones}). Its repository; the caller forms the context after the write, outside its lock.
 */
function recordCheckoutRow(tx: Writer & FileReader, seen: SeenAt): RepositoryKey {
  const { location, checkoutPath, cloneId, now, by } = seen;
  const person = by === "person";
  const isMain = location.main || seen.promoteSelfToMain;
  const existing = tx.select().from(checkouts).where(eq(checkouts.checkoutPath, checkoutPath)).get();
  if (existing?.cloneId === cloneId) {
    // A person's recording sets `main` directly (keeping bare-clone primary promotion sticky via `promoteSelfToMain`);
    // an automatic recording may raise `false -> true` only when Git confirms a real main checkout (`location.git &&
    // location.main`), healing rows that were off-disk during migration or written by an older build without letting a
    // linked worktree promote itself by deleting `.git`.
    const promoteMain = !person && !existing.main && location.git && location.main;
    tx.update(checkouts)
      .set(person
        ? { lastSeenAt: now, accepted: true, acceptedByPerson: true, main: isMain }
        : promoteMain ? { lastSeenAt: now, main: true } : { lastSeenAt: now })
      .where(eq(checkouts.checkoutPath, checkoutPath)).run();
    if (person) demoteStaleBareMains(tx, cloneId, seen.staleMainPaths);
    if ((person || existing.accepted) && seen.verifiedMainPath !== undefined) {
      ensureMainCheckoutRow(tx, seen.verifiedMainPath, existing.repositoryKey, cloneId, now, person);
    }
    return existing.repositoryKey;
  }
  // A bare repository recorded under its own marker before its linked checkouts gave it their shared id: the same
  // checkout, its settings kept.
  if (existing && existing.cloneId !== cloneId && existing.cloneId === folderMarkerCloneId(location)) {
    const repositoryKey = cloneRepository(tx, cloneId) ?? existing.repositoryKey;
    tx.update(checkouts).set({ cloneId, repositoryKey, lastSeenAt: now }).where(eq(checkouts.checkoutPath, checkoutPath)).run();
    return repositoryKey;
  }
  if (existing !== undefined) {
    // Checked again in the write's lock, as `refuseAutomaticRefile` did before it.
    const target = by === "automatic" && !seen.listed ? refileTarget(tx, location, cloneId) : undefined;
    if (target !== undefined && target !== existing.repositoryKey) throw new AutomaticRecordingRefused(checkoutPath);
    deleteCheckoutSettings(tx, [checkoutPath]);
    tx.delete(checkouts).where(eq(checkouts.checkoutPath, checkoutPath)).run();
    clearRecordedMemo(tx.$client.name, checkoutPath);
  }
  // A clone joins its recorded checkouts, else the repository keyed by its clone id, else the one its remote names.
  const byClone = cloneRepository(tx, cloneId);
  const byRemote = byClone === undefined ? remoteRepositoryCreated(tx, location, cloneId, now, by) : undefined;
  const repositoryKey = byClone ?? byRemote!.key;
  // The path stays in the repository it was recorded in: what was accepted there stays so.
  const kept = existing?.repositoryKey === repositoryKey ? existing : undefined;
  const accepted = person || kept?.accepted === true || (byClone !== undefined ? seen.listed : !byRemote!.known);
  const acceptedByPerson = person || kept?.acceptedByPerson === true;
  tx.insert(checkouts).values({
    checkoutPath, repositoryKey, cloneId, started: null, createdAt: now, lastSeenAt: now, accepted, acceptedByPerson, main: isMain,
  }).run();
  clearRecordedMemo(tx.$client.name, checkoutPath);
  if (person) demoteStaleBareMains(tx, cloneId, seen.staleMainPaths);
  if (accepted && seen.verifiedMainPath !== undefined) {
    ensureMainCheckoutRow(tx, seen.verifiedMainPath, repositoryKey, cloneId, now, person);
  }
  if (person && byRemote?.known === true) unacceptAutomaticClones(tx, repositoryKey, cloneId);
  return repositoryKey;
}

/** Auto-records a verified main checkout for an accepted linked worktree so `main` inherits the repository's on/off state. */
function ensureMainCheckoutRow(
  tx: Writer & FileReader, mainPath: string, repositoryKey: RepositoryKey, cloneId: string, now: number, person: boolean,
): void {
  const existing = tx.select().from(checkouts).where(eq(checkouts.checkoutPath, mainPath)).get();
  if (existing === undefined) {
    tx.insert(checkouts).values({
      checkoutPath: mainPath, repositoryKey, cloneId, started: null, createdAt: now, lastSeenAt: now,
      accepted: true, acceptedByPerson: person, main: true,
    }).run();
    clearRecordedMemo(tx.$client.name, mainPath);
    return;
  }
  if (existing.cloneId === cloneId && existing.repositoryKey === repositoryKey) {
    tx.update(checkouts)
      .set({ lastSeenAt: now, main: true, accepted: true, ...(person ? { acceptedByPerson: true } : {}) })
      .where(eq(checkouts.checkoutPath, mainPath)).run();
  }
}

/**
 * Takes back the acceptance of the checkouts of repository `repositoryKey` that recordings no person asked for accepted,
 * for every clone but `cloneId` that no person recorded or accepted a checkout of there: a person's recording of clone
 * `cloneId` joins the repository by its remote, and a checkout a coding agent recorded first (its own clone-keyed
 * repository, later named by that remote) places no coding agent in it until a person accepts it.
 */
function unacceptAutomaticClones(tx: Writer, repositoryKey: RepositoryKey, cloneId: string): void {
  const personClones = tx.select({ cloneId: checkouts.cloneId }).from(checkouts)
    .where(and(eq(checkouts.repositoryKey, repositoryKey), eq(checkouts.acceptedByPerson, true)));
  tx.update(checkouts).set({ accepted: false })
    .where(and(
      eq(checkouts.repositoryKey, repositoryKey), ne(checkouts.cloneId, cloneId), eq(checkouts.accepted, true),
      eq(checkouts.acceptedByPerson, false), notInArray(checkouts.cloneId, personClones),
    )).run();
}

/** The repository of a recorded checkout of the clone, else the repository keyed by its clone id. */
function cloneRepository(db: FileReader, cloneId: string): RepositoryKey | undefined {
  return db.select({ key: checkouts.repositoryKey }).from(checkouts).where(eq(checkouts.cloneId, cloneId)).limit(1).get()?.key
    ?? repositoryByKeyOrAlias(db, `${CLONE_KEY_PREFIX}${cloneId}`)?.repositoryKey;
}

/**
 * The repository the checkout's remote names, created when none is known: keyed by the remote, else by the clone id;
 * `known` when Rerail knew it already. Recorded automatically ({@link RecordedBy}), a new repository is keyed by the
 * clone id though the checkout has a remote: a remote anyone in the folder can set names no repository until a person
 * records a checkout of it, so no coding agent claims a remote's key before the person's clone of it is recorded.
 */
function remoteRepositoryCreated(
  tx: Writer & FileReader, location: RepositoryIdentityLocation, cloneId: string, now: number, by: RecordedBy,
): { readonly key: RepositoryKey; readonly known: boolean } {
  const remoteKey = remoteKeyOf(location);
  const known = remoteKey === undefined ? undefined : repositoryByKeyOrAlias(tx, remoteKey)?.repositoryKey;
  if (known !== undefined) return { key: known, known: true };
  const repositoryKey = remoteKey !== undefined && by === "person" ? remoteKey : `${CLONE_KEY_PREFIX}${cloneId}`;
  tx.insert(repositories).values({
    repositoryKey, displayName: displayNameFor(repositoryKey, repositoryFolderName(location)), configuredAt: null, started: null, createdAt: now, updatedAt: now,
  }).run();
  return { key: repositoryKey, known: false };
}

/**
 * Marks the checkout recorded at `checkoutPath` accepted, as a person's action does ({@link checkouts}); false where no
 * checkout is recorded there.
 */
export function acceptCheckout(db: Writer, checkoutPath: string): boolean {
  return db.update(checkouts).set({ accepted: true, acceptedByPerson: true }).where(eq(checkouts.checkoutPath, checkoutPath))
    .returning({ path: checkouts.checkoutPath }).get() !== undefined;
}

/**
 * A clone-keyed repository adopts the checkout's remote once per process when a person records the checkout; "no
 * remote" is not remembered, so a remote added later is adopted. Recorded automatically ({@link RecordedBy}), it adopts
 * none: a remote anyone in the folder can set neither names a repository Rerail makes nor files the checkout under one
 * it knows. One naming a known repository is logged once; the repository stays as it is until the person records it.
 * Adopted into a known repository, the checkout's clone joins it by remote ({@link unacceptAutomaticClones}).
 */
function adoptRemoteOnce<C extends CheckoutContext & { readonly cloneId: string }>(
  db: RerailDatabase, context: C, location: RepositoryIdentityLocation, now: number, by: RecordedBy,
): C {
  if (!context.repositoryKey.startsWith(CLONE_KEY_PREFIX) || adoptedIn(db).has(context.repositoryKey)) return context;
  const remoteKey = remoteKeyOf(location);
  if (remoteKey === undefined) return context;
  const known = repositoryByKeyOrAlias(db, remoteKey)?.repositoryKey;
  if (by === "automatic") {
    if (known !== undefined && known !== context.repositoryKey && !adoptionDeferred.has(context.repositoryKey)) {
      adoptionDeferred.add(context.repositoryKey);
      process.stderr.write(`rerail: ${context.checkoutPath} stays in ${context.repositoryKey}: its remote names ${known}, which Rerail moves it to only when you run rerail start there\n`);
    }
    return context;
  }
  adoptRemote(db, context.repositoryKey, known ?? remoteKey, now);
  // Marked once it held: an adoption rolled back (a write refused) is tried again at the next record.
  adoptedIn(db).add(context.repositoryKey);
  const adopted = db.select({ key: checkouts.repositoryKey }).from(checkouts).where(eq(checkouts.checkoutPath, context.checkoutPath)).get();
  if (known !== undefined && known !== context.repositoryKey && adopted?.key === known) {
    db.transaction(tx => unacceptAutomaticClones(tx, known, context.cloneId), { behavior: "immediate" });
  }
  return { ...context, repositoryKey: adopted?.key ?? context.repositoryKey };
}

/**
 * Record the checkout at `root` (a physical top level, located at `location`, with no record yet) when it is a worktree
 * of a clone Rerail knows and Rerail runs there, so an edit a session makes in it is audited though no session started
 * there. Called from a path a tool call named, so only Git's own registry grants this: a recorded checkout of the clone
 * must share `root`'s common directory and list `root`, as `git worktree add` registers it there. A `.git` file anyone
 * can write names the same common directory and clone id and is not listed; a Git folder of its own with the clone id
 * copied in is another common directory. Another clone of the same remote shares neither. A copy of a checkout made with
 * its `.git` keeps the clone id but reads its own registry, so it neither grants nor refuses for the original. Git runs
 * only in a recorded checkout Rerail runs in; false when nothing was recorded.
 */
export function recordStartedWorktree(
  db: RerailDatabase,
  root: string,
  location: RepositoryIdentityLocation,
  registries: WorktreeRegistryPass = new WorktreeRegistryPass(),
): boolean {
  const read = readCloneIdAt(location.identityPath);
  if (!location.git || read.kind !== "id" || physicalPath(location.workspaceRoot) !== root) return false;
  const { cloneId } = read;
  const commonDirectory = physicalPath(dirname(location.identityPath));
  const recorded = db.select({ path: checkouts.checkoutPath, key: checkouts.repositoryKey, accepted: checkouts.accepted }).from(checkouts)
    .where(eq(checkouts.cloneId, cloneId)).all();
  // A gone folder lists nothing. A caller recording many worktrees passes one pass for all, which reads each registry once.
  // Only an accepted checkout's registry vouches for the worktree, so the recording below reads none again; the row at
  // `root` itself, a worktree of the clone added again at its path, vouches as before.
  const listed = recorded.some(peer => peer.accepted
    && checkoutStatus(db, contextOf(location, root, peer.key, cloneId)).started && registries.lists(peer.path, commonDirectory, root));
  if (listed) recordListedCheckout(db, root, Date.now(), undefined, "automatic", true);
  return listed;
}

/**
 * The checkout `workspace` is in, without writing anything or creating a clone id: its recorded row, else the
 * repository of a recorded checkout of the same clone, else the clone-keyed repository, else the repository its
 * remote names. A clone without an id file yet (a fresh clone) is still found by its remote, with `cloneId` null, so
 * a new clone of a started repository reads started. Undefined when git is unavailable or no repository is known.
 */
export function lookupCheckout(db: FileReader, workspace: string): CheckoutContext | undefined {
  try {
    gitExecutable();
  } catch (error) {
    if (error instanceof GitUnavailableError) return undefined;
    throw error;
  }
  const location = repositoryIdentityLocation(workspace);
  return placementAt(db, location, () => remoteKeyOf(location), readLocationCloneId(location))?.checkout;
}

/**
 * {@link lookupCheckout} at a location the caller read ({@link repositoryIdentityLocationAsync}, which runs its Git off
 * the thread): a checkout whose marker names its clone, recorded, is found with no Git process. One with no marker
 * reads its legacy id from Git's config, as {@link checkoutIdentity} does.
 */
export function lookupCheckoutAt(db: FileReader, location: RepositoryIdentityLocation): CheckoutContext | undefined {
  return placementAt(db, location, () => remoteKeyOf(location), readLocationCloneId(location))?.checkout;
}

/** Whether the current user can write into `path` (false for a read-only Git directory that cannot hold an id file). */
function isWritableDirectory(path: string): boolean {
  try {
    accessSync(path, fsConstants.W_OK);
    return true;
  } catch {
    return false;
  }
}

/**
 * What decided the repository {@link placementAt} gives a checkout: `row`, the row recorded at its path, its own
 * ({@link isOwnRow}); `clone`, a recorded checkout of the clone id read there, or the repository keyed by that id;
 * `remote`, the repository its remote names.
 */
type PlacedBy = "row" | "clone" | "remote";

/** A checkout {@link placementAt} gives, with what placed it, and whether a row is recorded at its path, its own or not. */
interface Placement {
  readonly checkout: CheckoutContext;
  readonly by: PlacedBy;
  readonly rowAtPath: boolean;
  /** Whether the row that placed it (`by` `row`) is accepted ({@link checkouts}' `accepted`); false for any other. */
  readonly accepted: boolean;
}

/**
 * The checkout {@link lookupCheckout} gives at `location`, given the clone id read at its identity path, and what placed
 * it; `remoteKey` gives the key of the checkout's remote, asked only for a checkout neither recorded nor of a recorded
 * clone.
 */
function placementAt(
  db: FileReader,
  location: RepositoryIdentityLocation,
  remoteKey: () => RepositoryKey | undefined,
  read: CloneIdRead,
): Placement | undefined {
  const fileCloneId = read.kind === "id" ? read.cloneId : null;
  const checkoutPath = physicalPath(location.workspaceRoot);
  const recorded = rowAt(db, location, checkoutPath, read);
  const own = recorded?.own === true ? recorded : undefined;
  // A read-only Git checkout (or one moved away) has no id file; its directory-derived id still matches a known clone,
  // whereas a writable checkout with a recorded row whose id file was removed falls through to its remote.
  const commonDirectory = location.git ? dirname(location.identityPath) : undefined;
  const fallbackId = read.kind === "absent" && commonDirectory !== undefined && (recorded === undefined || !isWritableDirectory(commonDirectory))
    ? directoryCloneId(commonDirectory) ?? null
    : null;
  const lookupId = fileCloneId ?? fallbackId;
  const byClone = own === undefined && lookupId !== null ? cloneRepository(db, lookupId) : undefined;
  const [repositoryKey, by]: [RepositoryKey | undefined, PlacedBy] = own !== undefined ? [own.key, "row"]
    : byClone !== undefined ? [byClone, "clone"]
      : [remoteRepository(db, location, remoteKey), "remote"];
  if (repositoryKey === undefined) return undefined;
  const cloneId = fileCloneId ?? (by === "clone" ? fallbackId : null);
  return {
    checkout: withRefusal(contextOf(location, checkoutPath, repositoryKey, cloneId, own?.main ?? location.main), read, own?.cloneId),
    by, rowAtPath: recorded !== undefined, accepted: own?.accepted === true,
  };
}

/**
 * `context` with the words of the id file refusal `read` gives, where it gives one, and the clone id of the row
 * recorded at its path, `recordedCloneId`, where that row decided ({@link CheckoutContext.idRefused}).
 */
function withRefusal(context: CheckoutContext, read: CloneIdRead, recordedCloneId: string | undefined): CheckoutContext {
  if (read.kind !== "refused") return context;
  return { ...context, idRefused: read.reason, ...(recordedCloneId === undefined ? {} : { recordedCloneId }) };
}

/** The row recorded at `checkoutPath`, its repository, clone id, acceptance and main status, and whether it is the checkout's own ({@link isOwnRow}). */
function rowAt(db: Reader, location: RepositoryIdentityLocation, checkoutPath: string, read: CloneIdRead): { key: RepositoryKey; cloneId: string; accepted: boolean; main: boolean; own: boolean } | undefined {
  const recorded = db.select({ key: checkouts.repositoryKey, cloneId: checkouts.cloneId, accepted: checkouts.accepted, main: checkouts.main }).from(checkouts)
    .where(eq(checkouts.checkoutPath, checkoutPath)).get();
  return recorded === undefined ? undefined : { ...recorded, own: isOwnRow(recorded.cloneId, { location, id: read }) };
}

/**
 * Whether what Rerail recorded places the checkout of `placement`, never its remote or a clone id file alone: the row
 * recorded at its path, its own, and accepted; or, at a path with no row, an accepted recorded checkout of the clone
 * whose Git registry lists it ({@link listedByAcceptedPeer}). A path whose row its id file no longer names (removed, or
 * another clone's copied in) is placed by nothing; so is a folder whose `.git` file names another clone's Git folder,
 * or whose own Git folder holds a copied id, as no recorded checkout's registry lists it; and so is a checkout a
 * recording no person asked for filed by its remote or such a clone id, until a person accepts it.
 */
function recordedPlacement(db: Reader, placement: Placement, location: RepositoryIdentityLocation, read: CloneIdRead): boolean {
  if (placement.by === "row") return placement.accepted;
  if (placement.by === "remote" || placement.rowAtPath || read.kind !== "id") return false;
  return listedByAcceptedPeer(db, location, placement.checkout.checkoutPath, read.cloneId);
}

/**
 * Whether an accepted recorded checkout of clone `cloneId` lists `root`, a physical top level located at `location`, in
 * its Git registry, in the common Git folder `location`'s id file is in, as `git worktree add` registers a linked
 * worktree there ({@link WorktreeRegistryPass}): a clone id file alone, which anyone can copy, never does. False outside
 * Git.
 */
function listedByAcceptedPeer(db: Reader, location: RepositoryIdentityLocation, root: string, cloneId: string): boolean {
  if (!location.git) return false;
  const commonDirectory = physicalPath(dirname(location.identityPath));
  const registries = new WorktreeRegistryPass();
  return db.select({ path: checkouts.checkoutPath }).from(checkouts).where(and(eq(checkouts.cloneId, cloneId), eq(checkouts.accepted, true))).all()
    .some(peer => peer.path !== root && registries.lists(peer.path, commonDirectory, root));
}

/**
 * Whether the row recorded at a checkout's path with clone id `rowCloneId` is the checkout's own, the checkout being as
 * `placed` read it: its clone id is the one read there; a different id is a re-clone. An id file Rerail refuses names
 * no clone, neither another one nor a missing one, so the row stays the checkout's own: its rules go on being checked,
 * and each writer, which needs the id, fails with the refusal's words and records nothing new. Two folders have no id
 * this read can find and the row still names them: a linked worktree whose Git folder is gone, as
 * {@link refusedCheckoutCloneId} takes it when recording, and a folder whose Git gave no answer to where its repository
 * is ({@link RepositoryIdentityLocation.unanswered}), read as outside Git for that ask alone. Any other folder without
 * an id file was not recorded, since recording writes the id: a row at its path is a removed clone's, which
 * {@link recordCheckout} records over as a re-clone.
 */
export function isOwnRow(rowCloneId: string, placed: Pick<KeptLocation, "location" | "id">): boolean {
  const { location, id } = placed;
  if (id.kind === "id") return rowCloneId === id.cloneId;
  if (id.kind === "refused") return true;
  if (location.gitFolderGone === true || location.unanswered !== undefined) return true;
  if (location.git && !isWritableDirectory(dirname(location.identityPath))) {
    return directoryCloneId(dirname(location.identityPath)) === rowCloneId;
  }
  return false;
}

/**
 * The nearest physically enclosing plain folder recorded with a registration of its own: its row, and the `.rerail`
 * marker in it naming the same id.
 */
export function recordedPlainRoot(db: Reader, real: string): string | undefined {
  const ancestors = [real];
  for (let dir = real; dirname(dir) !== dir; dir = dirname(dir)) ancestors.push(dirname(dir));
  const rows = db.select({ path: checkouts.checkoutPath, id: checkouts.cloneId }).from(checkouts)
    .where(inArray(checkouts.checkoutPath, ancestors)).orderBy(sql`length(${checkouts.checkoutPath}) DESC`).all();
  return rows.find(row => {
    const directory = join(row.path, ".rerail");
    const read = readCloneIdAt(join(directory, "repository-id"));
    return read.kind === "id" && read.cloneId === row.id && lstatSync(directory, { throwIfNoEntry: false })?.isDirectory();
  })?.path;
}

/**
 * Whether `real` itself is a recorded plain folder outside Git with a registration of its own: its row, and the
 * `.rerail` marker in it naming the same id. Only inspects `real`, not its enclosing checkouts, so walking folders
 * beneath a recorded Git checkout does not probe the enclosing checkout's `.rerail` directory on every folder.
 */
export function recordedPlainRootAt(db: Reader, real: string): boolean {
  const row = db.select({ path: checkouts.checkoutPath, id: checkouts.cloneId }).from(checkouts)
    .where(eq(checkouts.checkoutPath, real)).get();
  if (row === undefined) return false;
  const directory = join(row.path, ".rerail");
  const read = readCloneIdAt(join(directory, "repository-id"));
  return read.kind === "id" && read.cloneId === row.id && lstatSync(directory, { throwIfNoEntry: false })?.isDirectory() === true;
}

/** The known repository the checkout's remote names (`remoteKey`); a folder outside git has none. */
function remoteRepository(db: FileReader, location: RepositoryIdentityLocation, remoteKey: () => RepositoryKey | undefined): RepositoryKey | undefined {
  if (!location.git) return undefined;
  const key = remoteKey();
  return key === undefined ? undefined : repositoryByKeyOrAlias(db, key)?.repositoryKey;
}

/**
 * A checkout's remote as the resolver keeps it: its key, undefined where it names none; the config files it is read
 * from ({@link remoteFilesOf}); and what they held just before Git was asked ({@link configFilesText}).
 */
interface KeptRemote {
  readonly key: RepositoryKey | undefined;
  readonly files: readonly string[];
  readonly text: string;
  /** False for a read whose Git ran to its time limit, kept with no key ({@link keptRemoteKey}). */
  readonly answered: boolean;
}

/**
 * A location the resolver or a session's rule checks (`CheckoutCatalogs`) read for a workspace, with what was there then:
 * the clone id at its identity path, the identity of its top level's `.git` ({@link folderIdentity}; undefined where it
 * could not be read), the folders Git's search passed between the workspace and that top level (`below`), and the
 * checkout's remote once the resolver read it ({@link keptRemoteKey}); a location read afresh
 * ({@link locationNow}) has none. Each workspace keeps its own, so a second folder of a checkout reads the remote at its
 * first read, which {@link readRemoteAnswer} answers from Git's kept answer while the clone's config files read the same.
 */
export interface KeptLocation {
  readonly location: RepositoryIdentityLocation;
  /** What the clone id file at its identity path gave: an id, no file, or a refusal. */
  readonly id: CloneIdRead;
  readonly gitEntry: string | undefined;
  /** The folders between the workspace and its top level ({@link foldersBelowTop}); undefined where they could not be read. */
  readonly below: readonly FolderBelowTop[] | undefined;
  remote?: KeptRemote;
}

/**
 * The config files `location`'s remotes are read from ({@link remoteConfigFiles}): its common Git folder's, and its own
 * Git folder's, which is the common one for a main checkout. A linked worktree's is found from its `.git` file with no
 * Git process ({@link placementInputs}); where Git's placement of it is not read from its files, the first alone.
 */
function remoteFilesOf(location: RepositoryIdentityLocation): readonly string[] {
  const common = dirname(location.identityPath);
  return remoteConfigFiles(common, location.main ? common : placementInputs(location.workspaceRoot)?.gitFolder);
}

/**
 * `kept`'s remote key, kept while the config files it is read from hold what they held when it was read
 * ({@link configFilesText}: their text, or what the file system says of one whose text cannot be read), so no Git
 * runs; `git remote set-url` rewrites the common `config`, and the next lookup reads the remote again
 * ({@link remoteKeyOf}). One that includes another file is read again at every lookup, as the included file's change
 * alone does not show in the text ({@link includesAnother}). A read whose Git gave no answer otherwise (it could not start, was killed or failed) is kept by
 * nothing, so the next lookup asks Git again. A read whose Git ran to its time limit is kept with no key, as that lookup
 * answered, until a fact says Git answers for the clone again ({@link servingRemote}), so a Git that keeps running to
 * its limit holds the daemon's thread once, not at every lookup; for a clone whose remote no answer of Git's is kept
 * for, which no such fact can reach, the next lookup asks Git again.
 */
function keptRemoteKey(kept: KeptLocation): RepositoryKey | undefined {
  const files = kept.remote?.files ?? remoteFilesOf(kept.location);
  // Read before Git is asked: a config written between the two reads as changed at the next lookup.
  const text = configFilesText(files);
  // A config that includes another file is read again each time: the included file's change alone is not in `text`.
  const serving = includesAnother(text) ? undefined : servingRemote(kept, text);
  if (serving !== undefined) return serving.key;
  const { key, answered, ranToLimit } = remoteKeyAnswer(kept.location);
  if (answered || ranToLimit) kept.remote = { key, files, text, answered };
  else delete kept.remote;
  return key;
}

/**
 * `kept`'s remote where it serves with no Git: read when the config files held `text`, what they hold now, and either
 * answered by Git or, where its Git ran to its time limit, while an answer of Git's for the clone's remote can be kept
 * and none is yet ({@link remoteAnswerAwaited}), as a session's open learns it off the thread or a recording reads it.
 */
function servingRemote(kept: KeptLocation, text: string): KeptRemote | undefined {
  const { remote } = kept;
  return remote?.text === text && (remote.answered || remoteAnswerAwaited(kept.location.workspaceRoot)) ? remote : undefined;
}

/**
 * Whether `kept` still places its workspace. No folder between the workspace and its top level may have become a place
 * where Git's search ends ({@link noneBecameRepository}): `git init` in a subfolder makes it a repository of its own. A
 * main checkout whose id file is in its own `.git` keeps it there, and the same id is the same clone. A linked
 * worktree's is in its clone's common Git folder, a submodule's in its parent's `.git/modules`, a `--separate-git-dir`
 * clone's in the folder it names, each of which outlives the working tree, and a folder without an id tells nothing by
 * it: for those the `.git` at the top level must be the same entry too, as a checkout made again at the path makes a
 * new one.
 */
export function stillPlaces(kept: KeptLocation): boolean {
  const { location } = kept;
  if (!sameRead(readLocationCloneId(location), kept.id) || !noneBecameRepository(kept.below)) return false;
  const ownGitFolder = join(location.workspaceRoot, ".git");
  if (location.main && kept.id.kind === "id" && dirname(location.identityPath) === ownGitFolder) return true;
  return folderIdentity(ownGitFolder) === kept.gitEntry;
}

/** Whether two reads of a clone id file gave the same: one id, no file both times, or one refusal. */
function sameRead(now: CloneIdRead, kept: CloneIdRead): boolean {
  if (now.kind === "id") return kept.kind === "id" && kept.cloneId === now.cloneId;
  return now.kind === "refused" ? kept.kind === "refused" && kept.reason === now.reason : kept.kind === "absent";
}

/**
 * `workspace`'s location read afresh, with the clone id there, the identity of its top level's `.git`, and the folders
 * between the two as Git's search reads them ({@link foldersBelowTop}).
 */
export function locationNow(workspace: string): KeptLocation {
  const location = repositoryIdentityLocation(workspace);
  const gitEntry = location.git ? folderIdentity(join(location.workspaceRoot, ".git")) : undefined;
  const below = location.git ? foldersBelowTop(workspace, location.workspaceRoot) : [];
  return { location, id: readLocationCloneId(location), gitEntry, below };
}

/** {@link locationNow}, kept in `located` when it is in Git. */
function locatedAfresh(located: Map<string, KeptLocation>, workspace: string): KeptLocation {
  const kept = locationNow(workspace);
  if (kept.location.git) located.set(workspace, kept);
  else located.delete(workspace);
  return kept;
}

/**
 * A `lookupCheckout` for many workspaces over one connection, as the daemon answers per request: each workspace's Git
 * location is kept while the clone there is the one it was read with ({@link stillPlaces}), and read afresh, its remote
 * too, once another checkout takes its path or a folder between the workspace and its top level becomes a repository of
 * its own; a folder outside Git is located again each time, so a later `git init` is seen. A checkout's remote is kept
 * while its repository's config files read the same and Git answered its read or ran to its time limit
 * ({@link keptRemoteKey}), so a remote changed in place names its repository at the next lookup. The database is read
 * on every call, so adoption and new records show at once.
 */
export function createCheckoutResolver(db: FileReader): (workspace: string) => CheckoutContext | undefined {
  const located = new Map<string, KeptLocation>();
  const place = (workspace: string): { placement: Placement; kept: KeptLocation } | undefined => {
    try {
      gitExecutable();
    } catch (error) {
      if (error instanceof GitUnavailableError) return undefined;
      throw error;
    }
    const known = located.get(workspace);
    const kept = known !== undefined && stillPlaces(known) ? known : locatedAfresh(located, workspace);
    const placement = placementAt(db, kept.location, () => keptRemoteKey(kept), kept.id);
    return placement === undefined ? undefined : { placement, kept };
  };
  const resolve = (workspace: string): CheckoutContext | undefined => place(workspace)?.placement.checkout;
  resolverLocations.set(resolve, located);
  resolverPlacements.set(resolve, workspace => {
    const placed = place(workspace);
    if (placed === undefined) return undefined;
    const { placement, kept } = placed;
    return { checkout: placement.checkout, recorded: recordedPlacement(db, placement, kept.location, kept.id), ownRow: placement.by === "row" };
  });
  return resolve;
}

/** The locations in Git each resolver keeps ({@link createCheckoutResolver}), by resolver, for {@link resolverPlaced}. */
const resolverLocations = new WeakMap<(workspace: string) => CheckoutContext | undefined, ReadonlyMap<string, KeptLocation>>();

/**
 * The location `resolver` keeps in Git for `workspace` while it still places it ({@link stillPlaces}), read with no Git;
 * undefined where it keeps none, as for a folder its last read found outside Git, and for a resolver it did not make.
 */
export function resolverPlaced(resolver: (workspace: string) => CheckoutContext | undefined, workspace: string): KeptLocation | undefined {
  const kept = resolverLocations.get(resolver)?.get(workspace);
  return kept !== undefined && stillPlaces(kept) ? kept : undefined;
}

/** A checkout a resolver gives, and whether what Rerail recorded places it ({@link recordedPlacement}), not its remote alone. */
export interface PlacedCheckout {
  readonly checkout: CheckoutContext;
  readonly recorded: boolean;
  /** Whether the row recorded at its path placed it, its own ({@link isOwnRow}), accepted or not: the row a person accepts. */
  readonly ownRow: boolean;
}

/** Each resolver's {@link placedCheckout}, by resolver ({@link createCheckoutResolver}). */
const resolverPlacements = new WeakMap<(workspace: string) => CheckoutContext | undefined, (workspace: string) => PlacedCheckout | undefined>();

/**
 * The checkout `resolver` gives `workspace`, and whether what Rerail recorded places it ({@link recordedPlacement}): a
 * coding agent is placed by that alone, never by a remote it can change. A resolver this module did not make says
 * nothing of how it placed a checkout, so none it gives is recorded.
 */
export function placedCheckout(resolver: (workspace: string) => CheckoutContext | undefined, workspace: string): PlacedCheckout | undefined {
  const place = resolverPlacements.get(resolver);
  if (place !== undefined) return place(workspace);
  const checkout = resolver(workspace);
  return checkout === undefined ? undefined : { checkout, recorded: false, ownRow: false };
}

/** `fromKey`'s settings become `toKey`'s, its Merge Assist settings too; its `gh` readiness is read again for `toKey`. */
function moveRepositorySettings(db: Writer, fromKey: RepositoryKey, toKey: RepositoryKey): void {
  db.update(ruleSettings).set({ ownerId: toKey })
    .where(and(eq(ruleSettings.ownerKind, "repository"), eq(ruleSettings.ownerId, fromKey))).run();
  db.update(mergeAssistState).set({ key: mergeAssistSettingsKey(toKey) }).where(eq(mergeAssistState.key, mergeAssistSettingsKey(fromKey))).run();
  db.delete(mergeAssistState).where(eq(mergeAssistState.key, mergeAssistGithubKey(fromKey))).run();
}

/** Started when either was; stopped when either was stopped and neither started; else still never set. */
function eitherStarted(left: boolean | null, right: boolean | null): boolean | null {
  if (left === true || right === true) return true;
  return left === false || right === false ? false : null;
}

/**
 * Move the repository `fromKey` to `toKey`, as when a clone-keyed repository's checkout gains a remote. When `toKey`
 * is new or not set up, `fromKey` becomes it: its configuration, settings and checkouts move, it is started when
 * either was, and `fromKey` stays as an alias; while either row's stored aliases hold no JSON array, nothing moves and
 * the repository stays under `fromKey`. When `toKey` is set up, only the checkouts move and `fromKey` is left unused.
 * A repository another process already adopted is left as it is.
 */
export function adoptRemote(db: RerailDatabase, fromKey: RepositoryKey, toKey: RepositoryKey, now = Date.now()): void {
  if (fromKey === toKey) return;
  db.transaction(tx => {
    // `db` itself, as `recordCheckout` passes it, so a line `listedRow` writes names the file.
    const source = repositoryRow(db, fromKey);
    // Another process adopted it first, moving its checkouts with it.
    if (source === undefined) return;
    const target = repositoryRow(db, toKey);
    if (target?.configuredAt != null) {
      tx.update(checkouts).set({ repositoryKey: toKey }).where(eq(checkouts.repositoryKey, fromKey)).run();
      return;
    }
    const aliases = aliasesAfter([source, target], [fromKey], toKey);
    // The move would rewrite one row's aliases and remove the other's: while either text holds no array, the repository
    // stays under its key, as it is, until a person mends the text; the lines `listedRow` wrote name the row.
    if (aliases === undefined) return;
    if (target !== undefined) {
      tx.update(checkouts).set({ repositoryKey: fromKey }).where(eq(checkouts.repositoryKey, toKey)).run();
      tx.delete(repositories).where(eq(repositories.repositoryKey, toKey)).run();
    }
    // What `toKey` holds gives way to `fromKey`'s, rows a repository removed before left under it included.
    deleteRepositorySettings(tx, toKey);
    tx.update(repositories)
      .set({
        repositoryKey: toKey,
        displayName: displayNameFor(toKey, source.displayName),
        aliases,
        started: eitherStarted(source.started, target?.started ?? null),
        updatedAt: now,
      })
      .where(eq(repositories.repositoryKey, fromKey)).run();
    moveRepositorySettings(tx, fromKey, toKey);
  }, { behavior: "immediate" });
  clearRecordedMemo(db.$client.name);
}

/**
 * Make the remote `address` resolve to the repository `key` (a rename, an ssh host alias, a mirror). A repository
 * already known by that address that is not set up gives its checkouts to `key` and is removed; one that is set up
 * is refused, as is the link while the stored aliases of `key` or of that repository hold no JSON array.
 */
export function linkAlias(db: RerailDatabase, key: RepositoryKey, address: string, now = Date.now()): RepositoryKey {
  const alias = normalizeRemoteAddress(address);
  if (alias === undefined) throw new Error(`${address} is not a remote address`);
  db.transaction(tx => {
    // `db` itself, as `recordCheckout` passes it, so a line `listedRow` writes names the file.
    const repository = repositoryRow(db, key);
    if (repository === undefined) throw new Error(`Unknown repository: ${key}`);
    if (alias === key || repository.aliases.includes(alias)) return;
    const aliases = aliasesAfter([repository], [alias, ...absorbAliasOwner(db, key, alias)], key);
    if (aliases === undefined) throw aliasesRefused(repository);
    tx.update(repositories).set({ aliases, updatedAt: now }).where(eq(repositories.repositoryKey, key)).run();
  }, { behavior: "immediate" });
  clearRecordedMemo(db.$client.name);
  return alias;
}

/**
 * Gives `key` the checkouts of the repository `alias` already names and removes that repository, returning the names it
 * went by, each item of its aliases as stored: its own key and aliases resolve to `key` too, so a fresh clone of its
 * remote joins `key`. One set up is refused, and one whose stored aliases hold no array, which the removal would lose.
 */
function absorbAliasOwner(tx: Writer & FileReader, key: RepositoryKey, alias: RepositoryKey): unknown[] {
  const other = repositoryByKeyOrAlias(tx, alias);
  if (other === undefined) return [];
  if (other.configuredAt !== null) throw new Error(`${alias} already belongs to the set-up repository ${other.repositoryKey}`);
  const names = storedAliasItems(other);
  if (names === undefined) throw aliasesRefused(other);
  tx.update(checkouts).set({ repositoryKey: key }).where(eq(checkouts.repositoryKey, other.repositoryKey)).run();
  deleteRepositorySettings(tx, other.repositoryKey);
  tx.delete(repositories).where(eq(repositories.repositoryKey, other.repositoryKey)).run();
  return [other.repositoryKey, ...names];
}

/** Why an alias is not added: `row`'s stored aliases hold no array, and adding it would write over that text. */
function aliasesRefused(row: StoredRow): Error {
  return new Error(`repository ${row.repositoryKey} takes no alias while the ${repositories.aliases.name} of its row is not a JSON array, `
    + "which only a damaged file or a hand edit leaves: mend that text first");
}

/**
 * A recorded checkout and its row's rowid. SQLite gives a row it records a rowid above every row the table holds, so
 * rowids keep the order checkouts were recorded in, whatever the clock said when each was.
 */
export interface RecordedCheckout extends CheckoutRecord {
  readonly rowid: number;
  readonly accepted: boolean;
  readonly main: boolean;
}

/** The columns of a checkout row, and its rowid. */
const recordedCheckoutColumns = { ...getTableColumns(checkouts), rowid: sql<number>`rowid` };

/** A checkout row that contains another checkout, and how long the key of the folder it names is ({@link listedFolderKey}). */
interface ContainingCheckout<Row = RecordedCheckout> {
  readonly row: Row;
  readonly folderLength: number;
}

/**
 * A checkout's containing checkouts, nearest first: the one whose folder's key is longer is nearer, since every folder
 * that holds the checkout is one of the folders above it. A row recorded unresolved (a `.` segment, a trailing
 * separator) counts as the folder it names, however long its spelling. Rows of one folder (two spellings, or letter
 * case on Windows) go in the order they were recorded, by rowid, the order SQLite reads a repository's checkouts in: so
 * the order never depends on the clock or on how a reader got its rows.
 */
function nearestFirst<Row extends Pick<RecordedCheckout, "rowid">>(containing: ReadonlyArray<ContainingCheckout<Row>>): Row[] {
  return [...containing].sort((left, right) => right.folderLength - left.folderLength || left.row.rowid - right.row.rowid).map(({ row }) => row);
}

/**
 * SQL predicate keeping every recorded checkout path that can contain `checkoutPath` (canonical ancestors and legacy
 * spellings with `.` segments, repeated separators, relative forms, or non-ASCII case variants on Windows), while
 * rejecting sibling worktrees in SQLite before rows are returned to JavaScript.
 */
function parentPathFilter(checkoutPath: string, pathSep: string = sep) {
  const target = resolve(checkoutPath);
  const targetWithSep = target.endsWith(pathSep) ? target : `${target}${pathSep}`;
  if (pathSep === "/") {
    return sql`((substr(${targetWithSep}, 1, length(${checkouts.checkoutPath})) = ${checkouts.checkoutPath} AND (substr(${checkouts.checkoutPath}, -1) = '/' OR substr(${targetWithSep}, length(${checkouts.checkoutPath}) + 1, 1) = '/')) OR substr(${checkouts.checkoutPath}, 1, 1) != '/' OR instr(${checkouts.checkoutPath}, '/.') > 0 OR instr(${checkouts.checkoutPath}, '//') > 0)`;
  }
  return sql`((lower(substr(${targetWithSep}, 1, length(${checkouts.checkoutPath}))) = lower(${checkouts.checkoutPath}) AND (substr(${checkouts.checkoutPath}, -1) = '\\' OR substr(${targetWithSep}, length(${checkouts.checkoutPath}) + 1, 1) = '\\')) OR substr(${checkouts.checkoutPath}, 2, 1) != ':' OR instr(${checkouts.checkoutPath}, '/') > 0 OR instr(${checkouts.checkoutPath}, '\\.') > 0 OR instr(${checkouts.checkoutPath}, '\\\\') > 0 OR ${checkouts.checkoutPath} GLOB '*[^ -~]*')`;
}

/** Containing checkouts of the same repository, optionally restricted to rows with an explicit on/off setting. */
function queryParentCheckouts(
  db: Reader,
  checkout: Pick<CheckoutContext, "checkoutPath" | "repositoryKey">,
  startedOnly: boolean,
): RecordedCheckout[] {
  const predicate = startedOnly
    ? and(eq(checkouts.repositoryKey, checkout.repositoryKey), ne(checkouts.checkoutPath, checkout.checkoutPath), isNotNull(checkouts.started), parentPathFilter(checkout.checkoutPath))
    : and(eq(checkouts.repositoryKey, checkout.repositoryKey), ne(checkouts.checkoutPath, checkout.checkoutPath), parentPathFilter(checkout.checkoutPath));
  const rows = db.select(recordedCheckoutColumns).from(checkouts)
    .where(predicate).all()
    .filter(row => withinCheckout(row.checkoutPath, checkout.checkoutPath));
  return nearestFirst(rows.map(row => ({ row, folderLength: listedFolderKey(row.checkoutPath).length })));
}

/** The recorded checkouts of the same repository whose folder contains `checkout`, nearest first; never itself. */
export function parentCheckouts(db: Reader, checkout: Pick<CheckoutContext, "checkoutPath" | "repositoryKey">): RecordedCheckout[] {
  return queryParentCheckouts(db, checkout, false);
}

/**
 * Whether Rerail runs in `checkout`: its own on/off, else the nearest containing checkout of its repository that
 * has one, else the repository's.
 */
export function checkoutStatus(db: Reader, checkout: CheckoutContext | undefined): RepositoryStatus {
  if (checkout === undefined) return { started: false, setUp: false, startedBy: "repository" };
  const repository = db.select({ started: repositories.started, configuredAt: repositories.configuredAt })
    .from(repositories).where(eq(repositories.repositoryKey, checkout.repositoryKey)).get();
  const own = ownStarted(db, checkout);
  return statusOf(repository, own, own === null ? queryParentCheckouts(db, checkout, true) : []);
}

/**
 * Whether anyone ever set up `checkout`'s repository or turned Rerail on or off where it would run: the checkout, a
 * containing checkout of its repository, or the repository has an on/off of its own, or the repository a set-up.
 * False for a checkout Rerail knows no repository of, and where every one of those is still null: nobody started
 * Rerail there, nor stopped it on purpose.
 */
export function startEverRecorded(db: Reader, checkout: CheckoutContext | undefined): boolean {
  if (checkout === undefined) return false;
  const repository = db.select({ started: repositories.started, configuredAt: repositories.configuredAt })
    .from(repositories).where(eq(repositories.repositoryKey, checkout.repositoryKey)).get();
  if (repository?.started != null || repository?.configuredAt != null) return true;
  return ownStarted(db, checkout) !== null || queryParentCheckouts(db, checkout, true).length > 0;
}

/**
 * Whether `checkout` is recorded at its path for its repository, and whether a person accepted it there:
 * `unaccepted` where a recording no person asked for filed it there by its remote or a clone id file alone
 * ({@link checkouts}' `accepted`), which Rerail checks nothing in until a person runs `rerail start` there; `unrecorded`
 * where no row for that repository is at its path.
 */
export function checkoutAcceptance(db: Reader, checkout: Pick<CheckoutContext, "checkoutPath" | "repositoryKey">): "accepted" | "unaccepted" | "unrecorded" {
  const row = db.select({ accepted: checkouts.accepted }).from(checkouts)
    .where(and(eq(checkouts.checkoutPath, checkout.checkoutPath), eq(checkouts.repositoryKey, checkout.repositoryKey))).get();
  return row === undefined ? "unrecorded" : row.accepted ? "accepted" : "unaccepted";
}

/** Whether a person accepted `checkout` into its repository, recorded there ({@link checkoutAcceptance}); false for one not recorded there. */
export function checkoutAccepted(db: Reader, checkout: Pick<CheckoutContext, "checkoutPath" | "repositoryKey">): boolean {
  return checkoutAcceptance(db, checkout) === "accepted";
}

/**
 * {@link checkoutStatus} as the person is shown it (the status line, the session-start note, the dashboard's start
 * state): a checkout recorded where no person accepted it into its repository ({@link checkoutAcceptance}) reads as not
 * set up, as no rule of that repository runs there; one not recorded yet reads as its repository, which the recording a
 * session's start makes decides. Set-up and start read {@link checkoutStatus}, which keeps the repository's.
 */
export function shownCheckoutStatus(db: Reader, checkout: CheckoutContext | undefined): RepositoryStatus {
  const status = checkoutStatus(db, checkout);
  return checkout !== undefined && status.setUp && checkoutAcceptance(db, checkout) === "unaccepted" ? { ...status, setUp: false } : status;
}

/**
 * The checkout's own on/off: its row's, else the one Rerail 0.1.4 saved on the row it recorded the folder under
 * ({@link CheckoutContext.earlierCheckoutPath}) for the same repository, so a start or stop saved here decides from then
 * on. Both rows are read in one statement: a checkout with neither costs one read, as one with a single key does.
 */
function ownStarted(db: Reader, checkout: CheckoutContext): boolean | null {
  const { checkoutPath, earlierCheckoutPath } = checkout;
  if (earlierCheckoutPath === undefined) return db.select({ started: checkouts.started }).from(checkouts).where(eq(checkouts.checkoutPath, checkoutPath)).get()?.started ?? null;
  const rows = db.select({ path: checkouts.checkoutPath, repositoryKey: checkouts.repositoryKey, started: checkouts.started }).from(checkouts)
    .where(inArray(checkouts.checkoutPath, [checkoutPath, earlierCheckoutPath])).all();
  const earlier = rows.find(row => row.path === earlierCheckoutPath && row.repositoryKey === checkout.repositoryKey);
  return rows.find(row => row.path === checkoutPath)?.started ?? earlier?.started ?? null;
}

/** The status a checkout's own on/off, its parents' (nearest first) and its repository's row give it. */
function statusOf(
  repository: { readonly started: boolean | null; readonly configuredAt: number | null } | undefined,
  own: boolean | null,
  parents: readonly Pick<CheckoutRecord, "started">[],
): RepositoryStatus {
  const setUp = repository?.configuredAt != null;
  if (own !== null) return { started: own, setUp, startedBy: "checkout" };
  const parent = parents.find(row => row.started !== null)?.started;
  if (parent != null) return { started: parent, setUp, startedBy: "parent" };
  return { started: repository?.started === true, setUp, startedBy: "repository" };
}

/** Whether audits of `checkout`'s repository leave out files Git ignores: its setting, on for a checkout not recorded. */
export function followsGitignore(db: Reader, checkout: Pick<CheckoutContext, "repositoryKey"> | undefined): boolean {
  if (checkout === undefined) return true;
  return db.select({ followGitignore: repositories.followGitignore }).from(repositories)
    .where(eq(repositories.repositoryKey, checkout.repositoryKey)).get()?.followGitignore ?? true;
}

/**
 * Whether Merge Assist is on for `repositoryKey`'s repository: its setting, off for a repository not recorded, and off
 * for every repository while the experiment is ({@link mergeAssistExperimentEnabled}), whatever a person saved.
 */
export function mergeAssistEnabled(db: Reader, repositoryKey: RepositoryKey): boolean {
  if (!mergeAssistExperimentEnabled()) return false;
  return db.select({ mergeAssist: repositories.mergeAssist }).from(repositories)
    .where(eq(repositories.repositoryKey, repositoryKey)).get()?.mergeAssist ?? false;
}

/** The recorded checkouts of the same repository inside `checkout`'s folder; never itself. */
export function nestedCheckouts(db: Reader, checkout: Pick<CheckoutContext, "checkoutPath" | "repositoryKey">): CheckoutRecord[] {
  return db.select().from(checkouts)
    .where(and(eq(checkouts.repositoryKey, checkout.repositoryKey), ne(checkouts.checkoutPath, checkout.checkoutPath))).all()
    .filter(row => withinCheckout(checkout.checkoutPath, row.checkoutPath));
}

export interface RepositoryListing extends RepositoryRecord {
  readonly checkouts: readonly RecordedCheckout[];
}

/**
 * A `repositories` row with `aliases_json` as the text the database holds, which `listedRow` parses, so one repository's
 * damaged text fails no page that lists repositories.
 */
const LISTED_COLUMNS = { ...getTableColumns(repositories), aliases: sql<string>`${repositories.aliases}` };
type ListedRow = Omit<RepositoryRow, "aliases"> & { aliases: string };

/**
 * `row` with its aliases parsed, rather than failing every page that lists repositories. Text that is no JSON array,
 * which only a damaged file or a hand edit leaves, reads as no aliases; an array reads without its items that are not
 * strings (a CHECK refuses text that is no JSON array, not such an item), so each costs itself, never the aliases
 * beside it. Either way the line that names the repository goes to `log` once, and never holds an item's text.
 */
function listedRow(row: ListedRow, file: string, log: StoredListLog): RepositoryRow {
  const aliases = storedItems(row.aliases, "text");
  // The column name the schema gives, so the line names the place a person mends.
  const column = repositories.aliases.name;
  const place = { file, place: `repository ${row.repositoryKey} ${column}` };
  if (typeof aliases === "string") {
    nameOnce(log, place, `rerail: ${file}: repository ${row.repositoryKey} reads with no aliases: the ${column} of its row is not `
      + `a JSON array (${aliases}), which only a damaged file or a hand edit leaves.\n`);
    return { ...row, aliases: [] };
  }
  if (aliases.left > 0) nameOnce(log, place, `rerail: ${file}: repository ${row.repositoryKey} reads without ${aliases.left} of the `
    + `${aliases.items.length + aliases.left} items of its aliases: the ${column} of its row holds no string there, which only a damaged file or a hand edit leaves.\n`);
  return { ...row, aliases: aliases.items as RepositoryKey[] }; // each item is a string: `storedItems` kept only those
}

/** A row as `listedRow` reads it, with the text its aliases are stored as, which a write extends (`aliasesAfter`). */
type StoredRow = RepositoryRow & { readonly storedAliases: string };

/** `row` as `listedRow` reads it, keeping the text its aliases are stored as. */
function storedRow(row: ListedRow, file: string, log: StoredListLog = process.stderr): StoredRow {
  return { ...listedRow(row, file, log), storedAliases: row.aliases };
}

/** The items of the array `row`'s aliases are stored as, one that is no string too; none for no row; undefined for text that holds no array. */
function storedAliasItems(row: StoredRow | undefined): unknown[] | undefined {
  const items = row === undefined ? [] : storedArray(row.storedAliases);
  return typeof items === "string" ? undefined : items;
}

/**
 * The aliases a write stores for the rows it merges into one: the items each row's aliases are stored as, in order,
 * then `added`, each name once and `key` left out, so the write keeps every item a row holds, one that is no string
 * too, and mends none. Undefined where a row's stored text holds no array: the write then leaves that text as it is.
 */
export function aliasesAfter(rows: readonly (StoredRow | undefined)[], added: readonly unknown[], key: RepositoryKey): RepositoryKey[] | undefined {
  const items = rows.map(storedAliasItems);
  // An item that is no string is kept as stored, though the column's type names strings.
  return items.includes(undefined) ? undefined : [...new Set([...items.flat(), ...added])].filter(name => name !== key) as RepositoryKey[];
}

/**
 * Every repository Rerail knows, with its recorded checkouts, ordered by name. `log`: where the line that names a
 * repository whose stored aliases do not read goes (`listedRow`): `daemon.log` for the daemon, a command's own error
 * output for a command that passes it.
 */
export function listRepositories(db: Reader & Pick<RerailDatabase, "$client">, log: StoredListLog = process.stderr): RepositoryListing[] {
  const byRepository = new Map<RepositoryKey, RecordedCheckout[]>();
  for (const row of db.select(recordedCheckoutColumns).from(checkouts).orderBy(checkouts.checkoutPath).all()) {
    byRepository.set(row.repositoryKey, [...(byRepository.get(row.repositoryKey) ?? []), row]);
  }
  return db.select(LISTED_COLUMNS).from(repositories).all()
    .map(row => listedRow(row, db.$client.name, log))
    .map(repository => ({ ...recordOf(repository), checkouts: byRepository.get(repository.repositoryKey) ?? [] }))
    .sort((left, right) => left.displayName.localeCompare(right.displayName) || left.repositoryKey.localeCompare(right.repositoryKey));
}

/**
 * Names of the set-up repositories Rerail is on in, as a whole or in one of their checkouts, ordered by name, leaving
 * out `except`: what set-up names when it says where Rerail is on, so a run outside a repository never claims nothing is.
 */
export function startedRepositoryNames(db: Reader & Pick<RerailDatabase, "$client">, except?: RepositoryKey): string[] {
  return listRepositories(db)
    .filter(known => known.repositoryKey !== except && known.configuredAt !== null
      && (known.started || known.checkouts.some(checkout => checkout.started === true)))
    .map(known => known.displayName);
}

/**
 * Every `repositories` row in key order, its aliases read as `listRepositories` reads them (`listedRow`), with the text
 * they are stored as, which a write extends (`aliasesAfter`).
 */
export function readableRepositoryRows(db: FileReader, log: StoredListLog = process.stderr): StoredRow[] {
  return db.select(LISTED_COLUMNS).from(repositories).orderBy(repositories.repositoryKey).all().map(row => storedRow(row, db.$client.name, log));
}

/** A checkout of a listed repository as {@link listedCheckoutStates} reads it. */
export interface ListedCheckoutState {
  /** {@link checkoutStatus} of the checkout. */
  readonly status: RepositoryStatus;
  /** The nearest recorded checkout of the repository whose folder holds it ({@link parentCheckouts}' first); null when none does. */
  readonly parentCheckoutPath: string | null;
}

/**
 * A folder as {@link withinCheckout} compares it: resolved, as path.relative resolves both sides, so a trailing
 * separator, a `.` segment or a share root without its separator names the folder it is in; and on Windows, where
 * path.relative ignores letter case, lower-cased.
 */
function listedFolderKey(path: string): string {
  return resolvedFolderKey(resolve(path));
}

/** {@link listedFolderKey} of a folder already resolved. */
function resolvedFolderKey(folder: string): string {
  return process.platform === "win32" ? folder.toLowerCase() : folder;
}

/** `path` resolved, and each folder above it, nearest first. */
function folderAndAbove(path: string): string[] {
  const resolved = resolve(path);
  const folders = [resolved];
  for (let folder = resolved; dirname(folder) !== folder; folder = dirname(folder)) folders.push(dirname(folder));
  return folders;
}

/**
 * {@link checkoutStatus} and the nearest parent of a checkout of `repository`, recorded or not, from its listing
 * ({@link listRepositories}) alone: the listing's rows at the checkout's folder and at each folder above it, nearest
 * first. It runs no statement, so a reader that asks after every checkout of the repository pays one read of the
 * listing and each checkout's folder depth, not a few statements and a read of every checkout per checkout.
 */
export function listedCheckoutStates(repository: RepositoryListing): (checkoutPath: string) => ListedCheckoutState {
  const byFolder = new Map<string, RecordedCheckout[]>();
  for (const row of repository.checkouts) {
    const key = listedFolderKey(row.checkoutPath);
    byFolder.set(key, [...(byFolder.get(key) ?? []), row]);
  }
  return checkoutPath => {
    const { own, parents } = listedRowsAt(byFolder, checkoutPath);
    return { status: statusOf(repository, own, parents), parentCheckoutPath: parents[0]?.checkoutPath ?? null };
  };
}

/**
 * The rows of `byFolder` (a listing's rows by {@link listedFolderKey}) at `checkoutPath`'s folder and at each folder
 * above it: the on/off of the row at `checkoutPath` itself, and the others as its parents, in parentCheckouts' order,
 * so a folder recorded under two spellings gives both readers the same parent.
 */
function listedRowsAt(
  byFolder: ReadonlyMap<string, readonly RecordedCheckout[]>,
  checkoutPath: string,
): { own: boolean | null; parents: RecordedCheckout[] } {
  let own: boolean | null = null;
  const parents: ContainingCheckout[] = [];
  // folderAndAbove resolves each folder once; its key is that folder's, so each folder above is resolved once.
  for (const folder of folderAndAbove(checkoutPath)) {
    const key = resolvedFolderKey(folder);
    for (const row of byFolder.get(key) ?? []) {
      if (row.checkoutPath === checkoutPath) own = row.started;
      else parents.push({ row, folderLength: key.length });
    }
  }
  return { own, parents: nearestFirst(parents) };
}

/** A recorded checkout as {@link RecordedCheckouts.read} reads it. */
export interface RecordedCheckoutStatus {
  readonly repositoryKey: RepositoryKey;
  readonly cloneId: string;
  /** Whether a person accepted it into its repository ({@link checkouts}' `accepted`); one not accepted runs none of its rules. */
  readonly accepted: boolean;
  /**
   * The accepted recorded checkouts of its repository whose folder holds it, nearest first, as `parentCheckouts` gives
   * them: one not accepted lends no start state or settings to the checkouts inside it.
   */
  readonly parents: readonly string[];
  /** `checkoutStatus` of the checkout. */
  readonly status: RepositoryStatus;
}

/**
 * The start state, set-up and parent checkouts of many recorded checkouts at once, and the recorded checkouts inside a
 * folder, over one connection: what a session that knows every worktree of its repository asks at every event and every
 * tool call. Each answer equals {@link checkoutStatus}, {@link parentCheckouts} and a read of every row with
 * `withinCheckout`, but a read costs one statement and the rows at the asked checkouts and at the folders above them,
 * however many checkouts are recorded.
 *
 * The rows that name a folder are found by the folder's key ({@link listedFolderKey}): every spelling a row was recorded
 * in that names it as `withinCheckout` compares paths (a `.` segment, a trailing separator, and on Windows letter case).
 * Which spellings are recorded is kept per version of the recorded checkouts ({@link recordedCheckoutsVersion}), which
 * changes whenever a row is written or removed; the state of each row is read again at every read.
 */
export interface RecordedCheckouts {
  /** A long-lived catalog follows removals until it calls the returned function on close. */
  followRemovals(): () => void;
  /** Each of `checkoutPaths` that has a row, with its state and parents, in one statement; a path with no row is left out. */
  read(checkoutPaths: readonly string[]): Map<string, RecordedCheckoutStatus>;
  /**
   * The recorded checkouts strictly inside `root`, at any depth, sorted: every row `withinCheckout(root, path)` takes
   * but the one at `root` itself. No statement runs while the recorded checkouts are as they were.
   */
  within(root: string): string[];
}

/** The recorded paths by the key of the folder each names, as of one version of the recorded checkouts. */
interface Spellings {
  readonly version: string;
  readonly byFolder: ReadonlyMap<string, readonly string[]>;
  /** Every folder key, sorted, for the range of keys inside a folder. */
  readonly keys: readonly string[];
}

/** The parameter of one read: the asked checkouts and every spelling recorded at their folders and above. */
interface Question {
  readonly asked: readonly string[];
  readonly version: string;
  readonly parameter: string;
}

/** Entries a cache of keys keeps before it starts again: more folders than a runtime asks after, and a bound on memory. */
const KEPT_KEYS = 8_192;

/** `cache`'s value for `path`, worked out by `work` and kept; the cache starts again once it holds {@link KEPT_KEYS}. */
function kept<V>(cache: Map<string, V>, path: string, work: (path: string) => V): V {
  let value = cache.get(path);
  if (value === undefined) {
    if (cache.size >= KEPT_KEYS) cache.clear();
    value = work(path);
    cache.set(path, value);
  }
  return value;
}

/** The first index in sorted `keys` whose key is `key` or sorts after it. */
function firstAtOrAfter(keys: readonly string[], key: string): number {
  let low = 0;
  let high = keys.length;
  while (low < high) {
    const middle = (low + high) >>> 1;
    if (keys[middle]! < key) low = middle + 1;
    else high = middle;
  }
  return low;
}

/**
 * The keys of `spellings` that name `rootKey`'s folder or one inside it: one range of the sorted keys for the inside,
 * which holds the folder's own key too when that ends with a separator (a filesystem or share root).
 */
function keysWithin(spellings: Spellings, rootKey: string): string[] {
  const { keys } = spellings;
  const inside = rootKey.endsWith(sep) ? rootKey : `${rootKey}${sep}`;
  const found = inside !== rootKey && keys[firstAtOrAfter(keys, rootKey)] === rootKey ? [rootKey] : [];
  for (let index = firstAtOrAfter(keys, inside); index < keys.length && keys[index]!.startsWith(inside); index += 1) found.push(keys[index]!);
  return found;
}

/** The rows at the paths a JSON array names, with each one's rowid, acceptance and its repository's start state and set-up. */
function rowsStatement(db: Reader) {
  return db.select({
    checkoutPath: checkouts.checkoutPath,
    repositoryKey: checkouts.repositoryKey,
    cloneId: checkouts.cloneId,
    started: checkouts.started,
    accepted: checkouts.accepted,
    rowid: sql<number>`${checkouts}.rowid`,
    repositoryStarted: repositories.started,
    configuredAt: repositories.configuredAt,
  }).from(checkouts)
    .leftJoin(repositories, eq(repositories.repositoryKey, checkouts.repositoryKey))
    .where(sql`${checkouts.checkoutPath} IN (SELECT value FROM json_each(${sql.placeholder("paths")}))`)
    .prepare();
}

type StateRow = ReturnType<ReturnType<typeof rowsStatement>["all"]>[number];

/** Every recorded path. */
function pathsStatement(db: Reader) {
  return db.select({ checkoutPath: checkouts.checkoutPath }).from(checkouts).prepare();
}

/** The status and parents of the checkout at `path` from the rows read, `keys` being its folder's key and those above it. */
function stateOf(path: string, keys: readonly string[], spellings: Spellings, rows: ReadonlyMap<string, StateRow>): RecordedCheckoutStatus | undefined {
  const own = rows.get(path);
  if (own === undefined) return undefined;
  const containing: Array<{ readonly row: StateRow; readonly folderLength: number }> = [];
  for (const key of keys) {
    for (const spelling of spellings.byFolder.get(key) ?? []) {
      const row = spelling === path ? undefined : rows.get(spelling);
      if (row?.repositoryKey === own.repositoryKey && row.accepted) containing.push({ row, folderLength: key.length });
    }
  }
  const parents = nearestFirst(containing);
  return {
    repositoryKey: own.repositoryKey,
    cloneId: own.cloneId,
    accepted: own.accepted,
    parents: parents.map(row => row.checkoutPath),
    status: statusOf({ started: own.repositoryStarted, configuredAt: own.configuredAt }, own.started, parents),
  };
}

class CheckoutsReader implements RecordedCheckouts {
  readonly #version: () => string;
  readonly #paths: ReturnType<typeof pathsStatement>;
  readonly #rowsAt: ReturnType<typeof rowsStatement>;
  /** Each recorded path's folder key, kept across versions: a recorded path never changes its spelling. */
  readonly #folderKeys = new Map<string, string>();
  /** Each asked checkout's folder key and those of the folders above it, nearest first. */
  readonly #keysAbove = new Map<string, readonly string[]>();
  #spellings: Spellings | undefined;
  #last: Question | undefined;

  constructor(db: Reader) {
    this.#version = recordedCheckoutsVersionReader(db);
    this.#paths = pathsStatement(db);
    this.#rowsAt = rowsStatement(db);
  }

  /** Only these keys outlive a database version. A missing folder need not mean its row has gone. */
  followRemovals(): () => void {
    const stopFolders = checkoutRecords(this.#folderKeys);
    const stopAncestors = checkoutRecords(this.#keysAbove);
    return () => {
      stopFolders();
      stopAncestors();
    };
  }

  read(checkoutPaths: readonly string[]): Map<string, RecordedCheckoutStatus> {
    const known = this.#current();
    const rows = new Map(this.#rowsAt.all({ paths: this.#question(checkoutPaths, known).parameter }).map(row => [row.checkoutPath, row]));
    const read = new Map<string, RecordedCheckoutStatus>();
    for (const path of checkoutPaths) {
      const state = stateOf(path, this.#keysOf(path), known, rows);
      if (state !== undefined) read.set(path, state);
    }
    return read;
  }

  within(root: string): string[] {
    const known = this.#current();
    return keysWithin(known, kept(this.#folderKeys, root, listedFolderKey))
      .flatMap(key => known.byFolder.get(key) ?? [])
      .filter(path => path !== root)
      .sort();
  }

  /** The recorded spellings as of now: read again only when the recorded checkouts' version moved. */
  #current(): Spellings {
    const version = this.#version();
    if (this.#spellings?.version === version) return this.#spellings;
    const byFolder = new Map<string, string[]>();
    for (const { checkoutPath } of this.#paths.all()) {
      const key = kept(this.#folderKeys, checkoutPath, listedFolderKey);
      byFolder.set(key, [...(byFolder.get(key) ?? []), checkoutPath]);
    }
    this.#spellings = { version, byFolder, keys: [...byFolder.keys()].sort() };
    return this.#spellings;
  }

  #keysOf(path: string): readonly string[] {
    return kept(this.#keysAbove, path, asked => folderAndAbove(asked).map(resolvedFolderKey));
  }

  /** The last question when it asked the same checkouts at the same version, else a new one. */
  #question(asked: readonly string[], known: Spellings): Question {
    const last = this.#last;
    if (last !== undefined && asksAgain(last, asked, known.version)) return last;
    const read = new Set(asked);
    for (const path of asked) {
      for (const key of this.#keysOf(path)) for (const spelling of known.byFolder.get(key) ?? []) read.add(spelling);
    }
    this.#last = { asked: [...asked], version: known.version, parameter: JSON.stringify([...read]) };
    return this.#last;
  }
}

/** Whether `last` asked the same checkouts, in the same order, at `version`. */
function asksAgain(last: Question, asked: readonly string[], version: string): boolean {
  return last.version === version && last.asked.length === asked.length && last.asked.every((path, index) => path === asked[index]);
}

/** {@link RecordedCheckouts} over `db`, its statements prepared once. */
export function recordedCheckoutsReader(db: Reader): RecordedCheckouts {
  return new CheckoutsReader(db);
}

/**
 * Every repository id a repository's sessions may be recorded under: its key, its aliases, and its checkouts' clone
 * ids (rows recorded before sessions carried the repository key). History reads, `rerail reset` and the dashboard's
 * reset all use exactly these.
 */
export function repositoryHistoryIds(repository: RepositoryListing): string[] {
  return [...new Set([repository.repositoryKey, ...repository.aliases, ...repository.checkouts.map(row => row.cloneId)])];
}

/**
 * What one pass learns of a recorded checkout from its folder, without running Git:
 * - `{ commonDirectory }`: a checkout of the clone whose common Git folder that is ({@link gitEntry}), which stays;
 * - `unlisted`: no checkout's top level now, as its folder, its `.git` entry or the Git folder that entry names is gone,
 *   which stays only while the registry of its clone names it ({@link unlistedByTheirClones});
 * - `unknown`: off disk as far as Rerail can tell, as the folder does not answer, its drive may not be mounted
 *   ({@link folderPresent}, {@link gitEntry}) or its `.git` entry can't be read, which stays with every checkout of its
 *   clone.
 */
type OnDisk = { readonly commonDirectory: string } | "unlisted" | "unknown";

interface LookedAt {
  readonly path: string;
  readonly cloneId: string;
  readonly onDisk: OnDisk;
}

/** What one pass keeps while it looks at the recorded checkouts. */
interface Pass {
  /** Once aborted, the pass looks at nothing more and Git is ended. */
  readonly signal: AbortSignal | undefined;
  /** The checkouts recorded when the pass began, as {@link listingKey}s ({@link insideCheckout}). */
  readonly recorded: ReadonlySet<string>;
  /** Whether a folder gone from each folder was removed, for each clone ({@link removedFrom}). */
  readonly removed: Map<string, Promise<boolean>>;
  /** What `git worktree list` names, for each common Git folder ({@link worktreesListedIn}). */
  readonly listings: Map<string, ReadonlySet<string> | undefined>;
  /** The recorded checkouts whose folder was not there when the pass looked ({@link forgetCheckouts}). */
  readonly missing: Set<string>;
}

/**
 * What the `.git` entry at the top of `checkoutPath`, a recorded checkout of clone `cloneId`, makes it, read as Git
 * reads it: a checkout of its clone while the entry names a Git folder that is there; no checkout's top level once the
 * entry, or the Git folder it names, is gone, as after `git worktree prune`; unknown where the entry can't be read,
 * since Git can't read it either. A folder there without its entry decides as the nearest folder above a gone one does
 * ({@link holdsRemovedFolders}): a drive mounted at a copy of the clone's own folder leaves that folder empty once it
 * is unplugged, and the copy may come back.
 */
async function gitEntry(checkoutPath: string, cloneId: string, pass: Pass): Promise<OnDisk> {
  const named = await namedGitFolder(checkoutPath);
  if (named === "missing") return (await holdsRemovedFolders(checkoutPath, cloneId, pass)) ? "unlisted" : "unknown";
  return named === "unknown" ? "unknown" : await gitFolderClone(named.gitFolder);
}

/**
 * The Git folder the `.git` entry at the top of `folder` names, read as Git reads it: `missing` where `folder` has no
 * entry, `unknown` where it can't be read.
 */
async function namedGitFolder(folder: string): Promise<{ readonly gitFolder: string } | "missing" | "unknown"> {
  const entry = join(folder, ".git");
  try {
    // A `.git` file holds `gitdir: <path>`, relative to the checkout or absolute; Git refuses any other.
    const named = (await stat(entry)).isDirectory() ? entry : /^gitdir: (.+)/u.exec(await readFile(entry, "utf8"))?.[1]?.trim();
    return named === undefined ? "unknown" : { gitFolder: resolve(folder, named) };
  } catch (error) {
    return missing(error) ? "missing" : "unknown";
  }
}

/**
 * The clone of a Git folder a `.git` entry names, by its common Git folder: the one a linked worktree's names in
 * `commondir`, else the folder itself (a clone's own, a submodule's, a `--separate-git-dir` clone's), whose
 * `git worktree list` names the Git folder and not the checkout. `unlisted` once the folder is gone.
 */
async function gitFolderClone(gitFolder: string): Promise<OnDisk> {
  try {
    if (!(await stat(gitFolder)).isDirectory()) return "unknown";
  } catch (error) {
    return missing(error) ? "unlisted" : "unknown";
  }
  let commonDirectory = gitFolder;
  try {
    commonDirectory = resolve(gitFolder, (await readFile(join(gitFolder, "commondir"), "utf8")).trim());
  } catch (error) {
    if (!missing(error)) return "unknown";
  }
  return { commonDirectory: await storedPathOrAsGiven(commonDirectory) };
}

/**
 * The paths of `looked` that are no checkout's top level and that the registry of their clone does not name, as Git
 * leaves them after `git worktree remove`, `prune` or `move`. Git runs in a checkout of the clone that is on disk, once
 * per clone. Where none is, or Git gives no answer, the clone's checkouts stay. So do those of a clone whose checkouts
 * on disk read more than one common Git folder: a copy made with its `.git` keeps the clone id but registers its own
 * worktrees, so neither registry speaks for the other's. A clone with a checkout off disk (`unknown`) keeps them all
 * too, as that checkout may be such a copy on a drive that is unplugged. The checkout Git runs in stays, so the clone
 * keeps a recorded checkout and the sessions recorded under its id stay in its repository's history
 * ({@link repositoryHistoryIds}).
 */
async function unlistedByTheirClones(looked: readonly LookedAt[], pass: Pass): Promise<string[]> {
  const clones = cloneFolders(looked);
  const gone: string[] = [];
  for (const row of looked) {
    if (pass.signal?.aborted === true) return [];
    if (row.onDisk === "unlisted" && !(await listedInClone(row.path, clones.get(row.cloneId), pass))) gone.push(row.path);
  }
  return gone;
}

/**
 * Each clone's common Git folders read from its checkouts on disk, each with the first of those checkouts; none for a
 * clone with a checkout off disk, whose common Git folder no pass can read.
 */
function cloneFolders(looked: readonly LookedAt[]): Map<string, Map<string, string>> {
  const clones = new Map<string, Map<string, string>>();
  for (const { path, cloneId, onDisk } of looked) {
    if (typeof onDisk !== "object") continue;
    const folders = clones.get(cloneId) ?? new Map<string, string>();
    if (!folders.has(onDisk.commonDirectory)) folders.set(onDisk.commonDirectory, path);
    clones.set(cloneId, folders);
  }
  for (const { cloneId, onDisk } of looked) if (onDisk === "unknown") clones.delete(cloneId);
  return clones;
}

/**
 * Whether `path` may still be a checkout of the clone whose common Git folders on disk are `folders`, each with a
 * checkout in it; the pass keeps each folder's answer.
 */
async function listedInClone(path: string, folders: ReadonlyMap<string, string> | undefined, pass: Pass): Promise<boolean> {
  const only = folders?.size === 1 ? [...folders][0] : undefined;
  if (only === undefined) return true;
  const [commonDirectory, checkout] = only;
  const { listings } = pass;
  if (!listings.has(commonDirectory)) listings.set(commonDirectory, await worktreesListedIn(checkout, commonDirectory, pass.signal));
  const listed = listings.get(commonDirectory);
  return listed === undefined || listed.has(listingKey(path));
}

/** Windows and macOS find one folder under names that differ in letter case, as Git may have registered it. */
const NAMES_FOLD_CASE = process.platform === "win32" || process.platform === "darwin";

/** `path` as a pass matches it against a listing: without letter case where the filesystem ignores it. */
function listingKey(path: string): string {
  return NAMES_FOLD_CASE ? path.toLowerCase() : path;
}

/**
 * The checkouts `git worktree list` names when run in `checkout`, a checkout of the clone whose common Git folder is
 * `commonDirectory`, as {@link listingKey}s of Rerail's stored paths. Undefined when Git can't answer, `signal` aborts,
 * or Git can't name the clone's own checkout: Git names it as the folder holding a common `.git` folder, so for a
 * submodule or a `--separate-git-dir` clone, whose Git folder lives elsewhere, it names the Git folder, and that
 * checkout may be any folder the listing leaves out.
 */
async function worktreesListedIn(checkout: string, commonDirectory: string, signal: AbortSignal | undefined): Promise<ReadonlySet<string> | undefined> {
  const porcelain = await worktreeList(checkout, signal);
  if (porcelain === undefined) return undefined;
  const { paths, bare } = worktreeEntries(porcelain);
  const listed = await storedPaths(paths, signal);
  if (listed === undefined) return undefined;
  return !bare && listed[0] === commonDirectory ? undefined : new Set(listed.map(listingKey));
}

/**
 * {@link storedPathOrAsGiven} of each of `paths`, one at a time, as the folders are looked at: a share that does not
 * answer holds one pool thread. Undefined once `signal` aborts.
 */
async function storedPaths(paths: readonly string[], signal: AbortSignal | undefined): Promise<string[] | undefined> {
  const stored: string[] = [];
  for (const path of paths) {
    if (signal?.aborted === true) return undefined;
    stored.push(await storedPathOrAsGiven(path));
  }
  return stored;
}

/**
 * What `git worktree list --porcelain` prints when run in `checkout`; undefined when Git fails or is not there, or
 * `signal` ends it.
 */
async function worktreeList(checkout: string, signal: AbortSignal | undefined): Promise<string | undefined> {
  let result;
  try {
    // Git looks at each worktree it lists; one on a share that does not answer holds Git until its timeout, not Rerail.
    result = await runGitAsync(checkout, ["worktree", "list", "--porcelain"], { signal });
  } catch (error) {
    if (error instanceof GitUnavailableError) return undefined;
    throw error;
  }
  return result.status === 0 ? result.stdout : undefined;
}

/**
 * The worktree paths a `git worktree list --porcelain` listing names, in its order, and whether its first entry is a
 * bare clone's: the first entry is the clone's own checkout, or its Git folder with a `bare` line when it has none.
 */
function worktreeEntries(porcelain: string): { readonly paths: string[]; readonly bare: boolean } {
  const lines = porcelain.split("\n");
  const paths = lines.filter(line => line.startsWith("worktree ")).map(line => line.slice("worktree ".length));
  const end = lines.indexOf("");
  return { paths, bare: (end === -1 ? lines : lines.slice(0, end)).includes("bare") };
}

/**
 * {@link storedPathAsync}, or `path` as given where the filesystem can't resolve it: Git still lists a worktree on a
 * drive that is not mounted, or on a share that is down, and its root has no stored spelling to read.
 */
async function storedPathOrAsGiven(path: string): Promise<string> {
  try {
    return await storedPathAsync(path);
  } catch {
    return resolve(path);
  }
}

/**
 * Whether a folder is at `path`, a recorded checkout of clone `cloneId`: false where the filesystem says nothing is and
 * the folder was removed, undefined where it gives no answer (a network share that is down, a folder Rerail may not
 * read) or the folder may be on a drive that is not mounted ({@link removedFrom}). Asked without blocking, so a share
 * that does not answer holds a pool thread and not the caller's.
 */
async function folderPresent(path: string, cloneId: string, pass: Pass): Promise<boolean | undefined> {
  const present = await pathPresent(path);
  if (present !== false) return present;
  return (await removedFrom(dirname(path), cloneId, pass)) ? false : undefined;
}

/**
 * The folders drives mount in by default: `/Volumes` on macOS; `/mnt`, `/media`, a folder in `/media` and a user's
 * folder in `/run/media` on Linux. Windows mounts a drive at a letter of its own.
 */
const MOUNT_FOLDERS: Partial<Record<NodeJS.Platform, RegExp>> = {
  darwin: /^\/Volumes$/u,
  linux: /^\/(?:mnt|media|media\/[^/]+|run\/media\/[^/]+)$/u,
};

/**
 * Whether a folder gone from `folder`, a recorded checkout of clone `cloneId` or a folder above one, was removed, as the
 * nearest folder at or above `folder` that is there tells. An unplugged drive takes every folder on it, and leaves the
 * folder its mount point was in. So it may be off disk where no folder up to the root answers (Windows answers for a
 * drive letter nothing is mounted at as for a deleted folder), and where the nearest one is a folder drives mount in
 * ({@link MOUNT_FOLDERS}) or empty outside every checkout of the clone and every recorded checkout, as a mount point is
 * once its drive is unmounted ({@link holdsRemovedFolders}). Read that way, a gone checkout is kept wrongly at worst,
 * where reading it as removed could forget the settings of one that comes back. The pass keeps each clone's answer for
 * each folder.
 */
async function removedFrom(folder: string, cloneId: string, pass: Pass): Promise<boolean> {
  const key = `${cloneId}\n${folder}`;
  let answer = pass.removed.get(key);
  if (answer === undefined) {
    answer = nearestFolderRemoved(folder, cloneId, pass);
    pass.removed.set(key, answer);
  }
  return await answer;
}

/** {@link removedFrom}, asked of the filesystem: `folder` decides when it is there, else the folder above it. */
async function nearestFolderRemoved(folder: string, cloneId: string, pass: Pass): Promise<boolean> {
  const present = await pathPresent(folder);
  if (present === true) return await holdsRemovedFolders(folder, cloneId, pass);
  return present === false && dirname(folder) !== folder && (await removedFrom(dirname(folder), cloneId, pass));
}

/**
 * Whether `folder`, there, is one a folder of clone `cloneId` gone from it was removed from: not a folder drives mount
 * in, and not empty unless it sits inside a checkout ({@link insideCheckout}). A mount point practically never sits
 * inside one, while a folder of worktrees such as `<checkout>/.worktrees` does, and is left empty once Git removes the
 * last of them.
 */
async function holdsRemovedFolders(folder: string, cloneId: string, pass: Pass): Promise<boolean> {
  if (MOUNT_FOLDERS[process.platform]?.test(folder) === true) return false;
  return (await holdsAnything(folder)) || (await insideCheckout(folder, cloneId, pass));
}

/**
 * Whether a folder above `folder` is a checkout the pass found recorded, or a checkout of clone `cloneId`, as the
 * clone's own checkout around `<checkout>/.worktrees` is though no session started in it. Any `.git` entry above it
 * would not do: a repository of dotfiles at a home folder would put every mount point under it inside a checkout.
 */
async function insideCheckout(folder: string, cloneId: string, pass: Pass): Promise<boolean> {
  for (let ancestor = dirname(folder); ; ancestor = dirname(ancestor)) {
    if (pass.recorded.has(listingKey(ancestor)) || (await checkoutOfClone(ancestor, cloneId))) return true;
    if (dirname(ancestor) === ancestor) return false;
  }
}

/** Whether `folder` is a checkout of clone `cloneId`: its `.git` entry leads to a common Git folder holding that id. */
async function checkoutOfClone(folder: string, cloneId: string): Promise<boolean> {
  const named = await namedGitFolder(folder);
  const clone = typeof named === "object" ? await gitFolderClone(named.gitFolder) : undefined;
  if (typeof clone !== "object") return false;
  const id = await readFile(join(clone.commonDirectory, GIT_IDENTITY_FILE), "utf8").catch(() => undefined);
  return id?.trim() === cloneId;
}

/** Whether `folder` holds an entry, read one entry deep; false where it can't be read. */
async function holdsAnything(folder: string): Promise<boolean> {
  try {
    const entries = await opendir(folder);
    try {
      return (await entries.read()) !== null;
    } finally {
      await entries.close();
    }
  } catch {
    return false;
  }
}

async function pathPresent(path: string): Promise<boolean | undefined> {
  try {
    await stat(path);
    return true;
  } catch (error) {
    return missing(error) ? false : undefined;
  }
}

/** Whether a filesystem call failed because nothing is at the path: ENOENT, or ENOTDIR where a part of it is a file. */
function missing(error: unknown): boolean {
  const code = error instanceof Error && "code" in error ? error.code : undefined;
  return code === "ENOENT" || code === "ENOTDIR";
}

export interface PruneCheckoutsOptions {
  /** When the pass began: a checkout recorded or seen again since then stays. */
  readonly now?: number;
  /** Once aborted, the pass forgets nothing and ends at once, even while the filesystem has not answered it. */
  readonly signal?: AbortSignal;
  /**
   * Kept across passes: what an earlier pass asked of the filesystem or Git and was not answered when it ended. A pass
   * looks at nothing while it waits, so a share that does not answer holds one pool thread, or one Git, however many
   * recorded checkouts or listed worktrees sit on it and however many passes give up on it.
   */
  readonly unanswered?: UnansweredLooks;
}

/** The looks of a pass that ended before the filesystem or Git answered them, while they still wait. */
export interface UnansweredLooks {
  looking: Promise<unknown> | undefined;
}

/**
 * Forget the recorded checkouts Git no longer takes for checkouts of their clone ({@link unlistedByTheirClones}), with
 * their own settings, and return their paths. A checkout Git can't answer for stays, whatever became of its folder: a
 * clone's own checkout while its `.git` entry is there, a folder renamed away, one on a drive that is not mounted or a
 * share that is down, a clone with no checkout on disk. So a checkout that comes back has its start state and
 * settings. Nothing in the pass blocks its caller: every filesystem call and Git run of a pass waits for the one before
 * it, without blocking, and Git runs as a child process, once per clone with a checkout to decide. A pass that ends
 * first leaves the call it waited on in `unanswered`, and no pass looks at anything until it is answered, so a share
 * that does not answer holds one pool thread or one Git. A checkout recorded or seen again since `now` stays, as when a
 * session starts in a worktree made again at a removed one's path while the others are looked at.
 */
export async function pruneCheckouts(
  db: RerailDatabase,
  { now = Date.now(), signal, unanswered = { looking: undefined } }: PruneCheckoutsOptions = {},
): Promise<string[]> {
  if (unanswered.looking !== undefined) return [];
  const rows = db.select({ path: checkouts.checkoutPath, cloneId: checkouts.cloneId }).from(checkouts).all();
  const looking = goneCheckouts(rows, signal);
  unanswered.looking = looking;
  const answered = (): void => { unanswered.looking = undefined; };
  void looking.then(answered, answered);
  const looked = await unlessAborted(looking, signal);
  if (looked === undefined || looked.gone.length === 0 || !await seenTimesMade(db.$client.name, signal)) return [];
  const forgotten = db.transaction(tx => forgetCheckouts(tx, looked, now), { behavior: "immediate" });
  releaseCheckouts(forgotten, "pruned");
  for (const path of forgotten) {
    notifyCheckoutForgotten(path);
    clearRecordedMemo(db.$client.name, path);
  }
  return forgotten;
}

/**
 * True once this process's record writes to the database at `path` are made, waiting off the thread while another
 * process holds the write lock; false once `signal` aborts first. A session that starts in a checkout meanwhile keeps
 * its seen time waiting there ({@link recordCheckout}): the forget after this reads it, so a worktree made again at a
 * removed one's path while the pass looked stays.
 */
async function seenTimesMade(path: string, signal: AbortSignal | undefined): Promise<boolean> {
  const records = openRecordWriter(path);
  try {
    await unlessAborted(records.settled(), signal);
  } finally {
    records.close();
  }
  return signal?.aborted !== true;
}

/** {@link unlistedByTheirClones} of `rows`, their folders looked at one by one; none once `signal` aborts. */
async function goneCheckouts(rows: ReadonlyArray<{ readonly path: string; readonly cloneId: string }>, signal: AbortSignal | undefined): Promise<GoneCheckouts> {
  const pass: Pass = { signal, recorded: new Set(rows.map(row => listingKey(row.path))), removed: new Map(), listings: new Map(), missing: new Set() };
  const looked: LookedAt[] = [];
  for (const row of rows) {
    if (signal?.aborted === true) return { gone: [], missing: pass.missing };
    looked.push({ ...row, onDisk: await onDiskOf(row, pass) });
  }
  return { gone: await unlistedByTheirClones(looked, pass), missing: pass.missing };
}

/** The checkouts a pass found gone, and those of them whose folder was not there ({@link Pass.missing}). */
interface GoneCheckouts {
  readonly gone: readonly string[];
  readonly missing: ReadonlySet<string>;
}

/**
 * What `work` gives, or undefined as soon as `signal` aborts. A filesystem call on a share that does not answer can
 * take the system's whole timeout, or never end, and a stopping daemon must not wait for it. `work` checks the signal
 * before each recorded checkout and each listed worktree it looks at, and Git ends with it, so once aborted it asks
 * at most what is left of the checkout in hand.
 */
async function unlessAborted<T>(work: Promise<T>, signal: AbortSignal | undefined): Promise<T | undefined> {
  if (signal === undefined) return await work;
  const { promise: aborted, resolve: settle } = Promise.withResolvers<undefined>();
  const onAbort = (): void => settle(undefined);
  signal.addEventListener("abort", onAbort, { once: true });
  if (signal.aborted) settle(undefined);
  try {
    return await Promise.race([work, aborted]);
  } finally {
    signal.removeEventListener("abort", onAbort);
  }
}

async function onDiskOf({ path, cloneId }: { readonly path: string; readonly cloneId: string }, pass: Pass): Promise<OnDisk> {
  const present = await folderPresent(path, cloneId, pass);
  if (present === undefined) return "unknown";
  if (!present) pass.missing.add(path);
  return present ? await gitEntry(path, cloneId, pass) : "unlisted";
}

/**
 * Forget those of `gone` not recorded or seen again since `now`, with their own settings, and return their paths. A
 * checkout whose folder was missing when the pass looked and is there again (renamed back since) stays, to be looked at
 * by the next pass: one look at a folder whose filesystem answered that pass, under the write lock, so that a session
 * recording it waits for the answer.
 */
function forgetCheckouts(tx: Writer, { gone, missing }: GoneCheckouts, now: number): string[] {
  const forgotten = statementRuns(gone)
    .flatMap(paths => tx.select({ path: checkouts.checkoutPath, lastSeenAt: checkouts.lastSeenAt }).from(checkouts)
      .where(inArray(checkouts.checkoutPath, paths)).all())
    .filter(row => row.lastSeenAt < now && !(missing.has(row.path) && lstatSync(row.path, { throwIfNoEntry: false }) !== undefined))
    .map(row => row.path);
  deleteCheckoutSettings(tx, forgotten);
  for (const paths of statementRuns(forgotten)) tx.delete(checkouts).where(inArray(checkouts.checkoutPath, paths)).run();
  return forgotten;
}

/**
 * Changes whenever a checkout is recorded, re-recorded under another identity or removed: the count, the newest row
 * and the newest record time, and the sums of the paths' lengths and of the record times, so a row written after the
 * newest one was removed changes it though SQLite gives it that row's rowid and the clock stood at or before that
 * row's time. Caches of which checkout holds a folder, and of which spellings are recorded, are forgotten when it
 * changes.
 */
export function recordedCheckoutsVersion(db: Pick<RerailDatabase, "select">): string {
  return recordedCheckoutsVersionQuery(db).get()?.version ?? EMPTY_RECORDED_CHECKOUTS;
}

/**
 * {@link recordedCheckoutsVersion} for a connection that asks on every lookup, as a source walk does for each file: the
 * statement is prepared once, where each one-off read prepared it again.
 */
export function recordedCheckoutsVersionReader(db: Pick<RerailDatabase, "select"> & Partial<Pick<RerailDatabase, "$client">>): () => string {
  const query = recordedCheckoutsVersionQuery(db).prepare();
  if (db.$client === undefined) return () => query.get()?.version ?? EMPTY_RECORDED_CHECKOUTS;
  // Each owner look-up asks this, a few hundred times a walk at a few hundred worktrees, and the query reads every row:
  // it runs again only once a write reached the database.
  const commits = commitMark(db.$client);
  let mark = "";
  let version: string | undefined;
  return () => {
    const now = commits();
    if (version === undefined || now !== mark) {
      mark = now;
      version = query.get()?.version ?? EMPTY_RECORDED_CHECKOUTS;
    }
    return version;
  };
}

/**
 * A text that changes whenever a write reaches the database: SQLite's `data_version`, which another connection's commit
 * changes, and `total_changes()`, which counts this connection's own. While it holds, every table reads the same. One
 * statement, as the version query it stands in front of is.
 */
function commitMark(client: RerailDatabase["$client"]): () => string {
  const mark = client.prepare("SELECT (SELECT data_version FROM pragma_data_version()) || ':' || total_changes()").pluck();
  return () => String(mark.get());
}

const EMPTY_RECORDED_CHECKOUTS = "0:0:0";

/** A text that changes whenever a checkout is recorded, forgotten or accepted: the caches over the rows read again then. */
function recordedCheckoutsVersionQuery(db: Pick<RerailDatabase, "select">) {
  return db.select({
    version: sql<string>`count(*) || ':' || coalesce(max(rowid), 0) || ':' || coalesce(max(${checkouts.createdAt}), 0)
      || ':' || total(length(${checkouts.checkoutPath})) || ':' || total(${checkouts.createdAt}) || ':' || total(${checkouts.accepted})`,
  }).from(checkouts);
}
