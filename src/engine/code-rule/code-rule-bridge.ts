import { createHash, randomBytes } from "node:crypto";
import { type BigIntStats, constants, type Dirent, statSync } from "node:fs";
import { access, type FileHandle, lstat, mkdtemp, open, opendir, realpath, stat, unlink } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { setImmediate as nextTurn } from "node:timers/promises";
import type {
  AuditorCloseOptions,
  CodeRuleEdit,
  CodeRuleEditBatch,
  CodeRuleAuditor,
  CodeRuleResponse,
  CodeRuleCheckpoint,
  AuditSettings,
  CodeRuleSourceLanguage,
  IgnoredEditMatch,
  SteerMetadata,
  WalkView,
} from "./code-rule.js";
import { type AgentRef, type CallEffect, UNKNOWN_EFFECT, writtenFiles } from "../adapter-contract.js";
import { appendToGroup } from "./code-rule.js";
import type { AuditAttributed, AuditMode } from "../audit/audit.js";
import { fileStamp, stampTime } from "../file-stamp.js";
import {
  gitBranchTips,
  gitStashCommits,
  gitCommitsBetween,
  gitHead,
  gitModifiedOrUntrackedListing,
  gitModifiedOrUntrackedPaths,
  gitHeldAtTips,
  GitReads,
  gitUnmergedReader,
  withGitSearch,
  headMovedOnlyByCommits,
  readGitBlobGroups,
  readGitBlobIds,
  type ChangedPathsListing,
  type CrlfRule,
  type HeadListing,
} from "../git.js";
import { readGitCrlfPaths } from "../git-crlf-reader.js";
import { readGitHead } from "../git-head-reader.js";
import { checkoutGitFolders, linkedWorktreeCommon, listedKind } from "../git-guard/git-folder.js";
import type { RewoundPaths } from "./rerail-steer.js";
import { compareDeterministicStrings } from "../stable-json.js";
import { removeScratch, renameWithRetry } from "../file-replace.js";
import { blobIds, heldAs, textAs } from "./line-endings.js";
import { openNoFollow } from "../no-follow.js";
import { sourceLanguageOfPath, UNLISTED_TEXT_LANGUAGE } from "./code-rule-languages.js";
import { IGNORED_DIRECTORIES } from "./ignored-directories.js";
import { binaryPrefix } from "./binary-prefix.js";
import { sensitiveByName } from "../path-boundary.js";
import { ledgerPreimage, type Preimage } from "./tool-result/ledger-preimage.js";
export { ledgerPreimage, type Preimage };
import { IgnoreRuleFiles, type IgnoreRulesChange, shownIgnoreFile } from "./ignore-rule-files.js";
import type { TreeWatch } from "./tree-watch.js";
import { pathMissing as vanished, withinCheckout } from "../catalog/checkout-control.js";
import { onCheckoutRemoval, releaseCheckouts } from "../catalog/checkouts/checkout-removal.js";
import { leftOutOn, type LinkedFiles, type NoticedRead, SessionNotices, type SessionReads, type WorktreeRead } from "./worktree-notices.js";
import { WorktreeLooks } from "./worktree-look.js";
import { type ObservedFiles, shareObservation } from "./attribution/observation-strings.js";
import { CheckoutReaders, type CheckoutReader } from "./attribution/checkout-reader.js";
import { FolderPaths, folderAuditor } from "./attribution/folder-auditor.js";
import { type CallOutcome, type ClaimingCall, RepositoryClaims } from "./attribution/claims.js";
import { commandReach, stashesApplied } from "./attribution/command-reach.js";
import { ownCheckouts, type SessionCheckouts } from "./attribution/registrations.js";
import { ToolCallWindows } from "./tool-call-windows.js";
import { capturedOtherThanMade, placesBeforeWrite, type ReportedPreimage, reportedText, textBeforeWrite, unprovenCaptureBefore } from "./tool-result/reported-preimage.js";
import { type LentBytes, WalkReadBuffers } from "./walk-read-buffers.js";
import {
  type FirstListing, type ReadTurn, stampedSince, tellTakeTurn, type TextRoom, unwrittenSinceWalk, type WatcherWalk, WORKTREE_FULL_WALK_MS, type WorktreeFindings,
  type WorktreeScan,
  type WorktreeScanned, type WorktreeSnapshot, WorktreeView, type WorktreeWalk, WorktreeWalks, type WorktreeWatch,
} from "./worktree-walks.js";

export { WORKTREE_WALK_GAP_MS } from "./worktree-walks.js";

/**
 * A name looked up in a call's folder to find the checkout that owns the folder (`#checkoutsOf`), as a file there would
 * be found: no file need have it.
 */
const CALL_FOLDER_PROBE = ".rerail-call-folder";
/** The name of the ignore files a walk observes whatever Git says of them. */
const GITIGNORE = ".gitignore";
const MAX_SOURCE_BYTES = 1_000_000;
/** The read error of a file past `MAX_SOURCE_BYTES`, never read whole. */
const OVERSIZE_ERROR = `Source exceeds ${MAX_SOURCE_BYTES} byte policy limit`;
/** The most source text the session keeps as later preimages (`#texts`); the least recently changed goes first. */
const MAX_SESSION_TEXT_BYTES = 64 * 1024 * 1024;
/**
 * The most of that the text of sources first seen with changes Git does not hold may take (`first-sight`): every
 * session holds it from its start, so it is kept smaller; a source past it falls back to Git.
 */
const FIRST_SIGHT_TEXT_BYTES = 8 * 1024 * 1024;
/** Paths observed per wave; on network or virtualised mounts each lstat/read is a round trip, so latency, not bandwidth, bounds the walk. */
const OBSERVATION_CONCURRENCY = 16;
/**
 * How many listings asked again (`#startListingAgain`) hold a slot to ask Git at once, and how long one holds its slot
 * at most before the next listing asked takes it: until Git answers, or `LISTING_AGAIN_WAIT_MS`. The slots are each
 * session's own (one bridge per session), so every count here holds in each session. Git lists a checkout in
 * milliseconds, so no more than `LISTINGS_AGAIN_AT_ONCE` run at once in each session while each answers in time, and a
 * slow one keeps the rest waiting no more than a second. Four slots list 72 late checkouts within the second or two
 * before an agent's next tool call on a busy Windows machine, where one or two do not. When every listing is slow, four
 * more start each second, so up to about 44 run at once in each session until Git's 10 s limit ends the first.
 */
const LISTINGS_AGAIN_AT_ONCE = 4;
const LISTING_AGAIN_WAIT_MS = 1_000;
/** All return probes share this wait. A share that never answers must not stop the repository's walk. */
export const RETURN_WAIT_MS = 1_000;

/**
 * What `begin` takes in place of preimages for a call no one saw start, which may have run already (its hook left it
 * while the daemon did not read, or gave up waiting): it captures nothing, as what its files hold now may be what it
 * wrote. Its "before" is then rebuilt from its own text edits only where that is certain (`certainEdit`); the rules
 * read the whole text it left everywhere else (`#readToolEdit`).
 */
export const UNSEEN_START = "unseen-start";

export interface Source {
  readonly path: string;
  readonly language: CodeRuleSourceLanguage;
  readonly text?: string;
  readonly deleted?: boolean;
  readonly readError?: string;
  /** Its read error is that of a folder above it, which the walk could not list (`failFolder`), not its own. */
  readonly errorOfFolder?: true;
  readonly stamp?: string;
  readonly digest?: string;
  readonly modifiedAt?: number;
  /** Filesystem-clock reading taken before the walk that produced this observation. */
  readonly observedAt?: number;
  /**
   * The file is named like one holding secrets where it really is, from the checkout that owns it, however `path`
   * spells it: a link to a folder on the way (`conf/config.py`, `conf` a link to `.aws`) or a Windows short name
   * (`AWS~1/config.py`) may lead there.
   */
  readonly secretTarget?: true;
}
export type ObservedSource = Omit<Source, "text" | "deleted">;
/** Baseline observations keyed by workspace directory, shared so later sessions reuse digests of unchanged sources. */
export type SourceObservationCache = Map<string, ReadonlyMap<string, ObservedSource>>;
/**
 * Where a session's source walks stood when its runtime suspended it (`CodeRuleBridge.walkResume`), for the walks of the
 * session's next open to go on from: what was written since `since` is judged as the open session's next walk would have
 * judged it, so another writer's change made while the session was suspended is recorded, not taken as the baseline.
 */
export interface SessionWalkResume {
  /** Filesystem-clock reading: the earlier start of the last finished walks of the session folder and of the other worktrees. */
  readonly since: number;
  /** Each source whose text the evaluator held as the session's (`HELD_BY_EVALUATOR`), as last observed; undefined when gone. */
  readonly held: ReadonlyMap<string, ObservedSource | undefined>;
  /**
   * What the walks last saw of Git (`SourceDiscovery.heads`, `unmerged` and `passedCheckouts`): one `HEAD` and the
   * unmerged entries per checkout, so the first walk's Git verdicts compare with what was there before the suspension,
   * as the open session's next walk would.
   */
  readonly gitSeen: WalkedGit;
}
/** A walk's snapshot of Git, by checkout root (`SessionWalkResume.gitSeen`). */
export interface WalkedGit {
  readonly heads: ReadonlyMap<string, string>;
  readonly unmerged: ReadonlyMap<string, ReadonlyMap<string, string>>;
  readonly passedCheckouts: ReadonlySet<string>;
}
/** What a session opened fresh has seen of Git: nothing yet. */
const NO_GIT_SEEN: WalkedGit = { heads: new Map(), unmerged: new Map(), passedCheckouts: new Set() };
/**
 * A file the auditor may read: `unlisted` when no language lists it, so it is read as `UNLISTED_TEXT_LANGUAGE` and,
 * being binary (a NUL byte in its first bytes, `binaryPrefix`, tested before it is read whole) or no regular file, is
 * no source at all and skipped without a read error.
 */
interface SourceLocation {
  readonly absolute: string;
  readonly path: string;
  readonly language: CodeRuleSourceLanguage;
  readonly unlisted: boolean;
}
/** Where `path` is read from and with which label: its listed one, else `UNLISTED_TEXT_LANGUAGE`. */
function sourceLocation(absolute: string, path: string): SourceLocation {
  const language = sourceLanguageOfPath(path);
  return { absolute, path, language: language ?? UNLISTED_TEXT_LANGUAGE, unlisted: language === undefined };
}
/**
 * `source` without its text or deletion mark. A source that carries neither is already an observation and needs no copy.
 * A walk can keep the same observation from this checkout's earlier walk or the runtime's shared baseline.
 */
function observation(source: Source): ObservedSource {
  if (!("text" in source) && !("deleted" in source)) return source;
  const { text: _text, deleted: _deleted, ...observed } = source;
  return observed;
}
interface PendingEdit {
  readonly paths: readonly string[];
  readonly preimages: ReadonlyMap<string, Preimage>;
  /** The text edits its input asks for (`inputTextEdits`), which give a "before" its start did not capture. */
  readonly textEdits?: readonly TextEdit[] | undefined;
  /** The subagent whose call it is; absent for the session's own agent. */
  readonly agentId?: string | undefined;
}

/** A tool call the session's ledger holds open as the session opens, with what it captured as it began. */
export interface HeldCall {
  readonly toolCallId: string;
  readonly paths: readonly string[];
  readonly preimages: Readonly<Record<string, Preimage>>;
}
/**
 * A finished edit `rewind` may still roll back: the revision its finish audited, and each path's digest after it (none
 * when absent). `fromCapture` when finish read every file against the call's own capture or its very text
 * (`readAsCaptured`): an edit read otherwise, against what the tool's result says the file held or over the whole
 * file, has a capture that may hold the tool's write, as when the call reached Rerail only after the tool ran. Written
 * back, it would undo only what changed the file since and say the edit was rolled back, so such an edit is never
 * rolled back.
 */
interface RewindableEdit {
  readonly revision: number;
  readonly preimages: ReadonlyMap<string, Preimage>;
  readonly after: ReadonlyMap<string, string | undefined>;
  readonly fromCapture: boolean;
}
/**
 * What `finish` takes besides the call: whether `rewind` may roll its edit back, what its result says the files it
 * wrote held, and whether no result came at all (`interrupted`: the call is finished as its result would be, but no
 * result checked what it wrote).
 */
interface FinishOptions {
  readonly rewindable?: boolean;
  readonly reported?: readonly ReportedPreimage[] | undefined;
  readonly interrupted?: boolean;
}
/** A source as a preimage (`textPreimage` for its text). Undefined when it is none. */
function preimageOf(source: Source): Preimage | undefined {
  if (source.text !== undefined) return textPreimage(source, source.text);
  if (source.readError !== undefined) return { readError: source.readError };
  return source.deleted === true ? {} : undefined;
}
/**
 * `source`'s `text` as a preimage: a file named like one holding secrets as spelled keeps only its digest and size; one
 * named so only where it really is (`secretTarget`) keeps its text for the session, marked so the ledger keeps only its
 * digest and size too (`ledgerPreimage`).
 */
function textPreimage(source: Source, text: string): Preimage {
  if (sensitiveByName(source.path)) return { withheld: { sha256: source.digest!, bytes: Buffer.byteLength(text) } };
  return source.secretTarget === true ? { text, secretTarget: true } : { text };
}
function holdsSecrets(source: Source): boolean {
  return source.secretTarget === true || sensitiveByName(source.path);
}
/**
 * `source`, read at its spelled path, marked `secretTarget` when `real`, where it really is from the checkout that owns
 * it, is named like a file holding secrets.
 */
function judgedWhereItLeads(source: Source | undefined, real: string): Source | undefined {
  return source === undefined || !sensitiveByName(real) ? source : { ...source, secretTarget: true };
}
/**
 * What a tool's result says `source` held, as its edit is read against it: a file named like one holding secrets, as
 * spelled or where it really is (`holdsSecrets`), keeps only its digest and size, so its edit is read over the whole
 * file, as a direct edit of it is. An edit read against what a result says is never rolled back (`RewindableEdit`), so
 * the session needs no copy of that text.
 */
function keptPreimage(source: Source, preimage: Preimage): Preimage {
  if (preimage.text === undefined || !holdsSecrets(source)) return preimage;
  return { withheld: { sha256: sha256(preimage.text), bytes: Buffer.byteLength(preimage.text) } };
}
/**
 * The digest a secret-like file had before a tool edit whose start kept no copy of it, which finds the text again where
 * this session or Git holds it.
 */
function withheldPrior(edit: CodeRuleEdit, preimage: Preimage): string | undefined {
  return edit.generatedText === undefined ? undefined : preimage.withheld?.sha256;
}
/**
 * `edit`, of a call that captured nothing of its file as it began (its hook left it while the daemon did not read, or
 * the ledger held nothing), with the text the call was made on as its "before", where that text is certain; undefined
 * anywhere else, so the rules read the whole text it left and tell every finding of the file: more than the call's own
 * lines where some are not its own, never fewer. The text is certain only where each of these holds:
 * - the call's input names its text edits (`inputTextEdits`): an Edit or MultiEdit, not a Write, whose earlier text
 *   nothing in its input gives;
 * - undoing them in the text it left, the last first, finds each new text, which is not empty, exactly once (at every
 *   place, for an edit of every place), the one place each edit can have been made (`undoTextEdits`);
 * - making them again on the text that gives, as the tool makes them, finds each old text, which is not empty (an Edit
 *   with an empty one created its file), exactly once (at every place, for an edit of every place) and gives back
 *   exactly the text the call left;
 * - that text is what the session last saw of the file (`sight`, its SHA-256 digest).
 * Then the file held that text when the session last looked, and holds it now with this call's edits and nothing else,
 * so no other write came between: neither another program's nor another call the same hold left, whose change the
 * text left would hold besides (a later call that wrote the same text again included). A file the session first saw
 * after the call wrote it fails the last condition, as what it saw already holds the call's edits. One write gets past
 * them: for an edit of every place, another program's write of the same new text over an older line, which undoing
 * every place takes back too, so that line is told as the call's: one line more, never fewer.
 */
function certainEdit(edit: CodeRuleEdit, textEdits: readonly TextEdit[] | undefined, sight: string | undefined): CodeRuleEdit | undefined {
  if (edit.generatedText === undefined || textEdits === undefined || sight === undefined) return undefined;
  const previousText = undoTextEdits(edit.generatedText, textEdits);
  if (previousText === undefined || sha256(previousText) !== sight) return undefined;
  const { previousReadError: _uncaptured, ...rest } = edit;
  return { ...rest, previousText };
}
/**
 * What a call's edits are read against (`#readToolEdit`): what its start captured, the text edits its input asks for
 * (`inputTextEdits`), and what its result says the files it wrote held before. `notFromCapture` collects each source
 * whose edit was read against anything but the call's own capture, which `rewind` never rolls back.
 */
interface EditPreimages {
  readonly captured: ReadonlyMap<string, Preimage>;
  readonly textEdits: readonly TextEdit[] | undefined;
  readonly reported: readonly ReportedPreimage[];
  readonly notFromCapture: Set<string>;
}
/** What the tool's result reports of the source at `path` before the call, when it reports that source. */
function reportedFor(preimages: EditPreimages, path: string): ReportedPreimage | undefined {
  return preimages.reported.find(reported => reported.path === path);
}
/**
 * `edit`, of a call whose start captured nothing of its file, with the text it was made on as its "before" where that is
 * certain (`certainEdit`), else as read, over the whole text it left. A rebuilt "before" is no capture of the call's,
 * so the source joins `notFromCapture`.
 */
function editWithoutCapture(edit: CodeRuleEdit, preimages: EditPreimages, sight: string | undefined): CodeRuleEdit {
  const certain = certainEdit(edit, preimages.textEdits, sight);
  if (certain === undefined) return edit;
  preimages.notFromCapture.add(edit.path);
  return certain;
}
/**
 * What Git decided about a change: it was Git's (`keptAs` when the text it left is held by neither the index nor `HEAD`:
 * a stopped merge wrote it, or it was restored from a branch), or the text Git's move proves it was changed from.
 */
interface GitVerdict {
  readonly previousText?: string;
  readonly keptAs?: "git";
}
/** What Git holds for a walk's changes in one checkout, as one reading of its verdicts finds it (`#gitVerdicts`). */
interface GitBlobs {
  /** The blobs a verdict can read (`gitRevisions`) of each change in the group whose verdicts are made now (`readGitView`). */
  readonly blobs: ReadonlyMap<string, Buffer>;
  /** `HEAD` now. */
  readonly head: string;
  /** `HEAD` moved since the last walk... */
  readonly moved: boolean;
  /** ...only by commits, which write no file. */
  readonly committed: boolean;
  /** `HEAD` as the last walk saw it, when it moved since. */
  readonly before: string | undefined;
  /**
   * In a later part of a look in parts, where more than commits moved `HEAD` since the last walk: the `HEAD` the look's
   * first part read, when only commits moved it since then (`headOfFirstPart`). A file holding a blob one of those
   * commits brought, or missing one they removed, is the committer's, as the walk after one walk of the whole worktree
   * would judge it.
   */
  readonly firstPart: string | undefined;
  /** The changes whose blobs a checkout writes with CRLF line breaks, each with the rule it writes them by (`gitCrlfPaths`). */
  readonly crlf: ReadonlyMap<string, CrlfRule>;
  /** The index's unmerged entries now (`gitUnmergedReader`); undefined when Git could not list them. */
  readonly unmerged: ReadonlyMap<string, string> | undefined;
  /** Those entries as the last walk saw them; undefined when no walk has read them yet. */
  readonly unmergedBefore: ReadonlyMap<string, string> | undefined;
}
interface GitView extends GitBlobs {
  /** A merge, rebase or cherry-pick stopped on a conflict, having not moved `HEAD` for its work so far. */
  readonly stopped: boolean;
}
/** What a reading knows of a checkout's Git before it reads a blob: `HEAD`, how it moved, the unmerged entries. */
type GitState = Omit<GitBlobs, "blobs" | "crlf">;
/** What a reading's verdicts are made against but the blobs, which come a group at a time (`readGitView`). */
type GitReadingView = Omit<GitBlobs, "blobs">;
/** Which blobs a reading asks of each change (`gitRevisions`): the index's too once a merge is known stopped. */
type BlobAsk = Pick<GitState, "committed" | "before" | "firstPart"> & { readonly index: boolean };
/** A change's verdict, from a view that holds its blobs; undefined where it has none (`#gitVerdict`). */
type VerdictOf = (view: GitView, change: CheckoutEdit) => GitVerdict | undefined;
/**
 * Verdicts and preimages use only blobs small enough to match a source. Once a group reaches 8 MiB,
 * `readGitBlobGroups` keeps the rest of that file's blobs with it, then starts a new group.
 */
const GIT_BLOB_LIMITS = { maxBlobBytes: MAX_SOURCE_BYTES, groupBytes: 8 * 1024 * 1024 };
/**
 * A reading of `checkout`'s Git for `named`, its changes there, with their verdicts (`verdictOf`), made from each group
 * of blobs as Git answers it. The index's blobs are read only while a merge is stopped: where the entries cannot say
 * before the read (`stoppedByEntries`), the verdicts are made as for no stop, and where the blobs show a conflict wrote
 * a change (`conflictedByGit`), Git is read again with them, as one reading, and the conflicts that read shows choose
 * between its verdicts as stopped or not.
 */
async function readGitView(
  discovery: SourceDiscovery,
  checkout: string,
  named: readonly CheckoutEdit[],
  verdictOf: VerdictOf,
): Promise<VerdictReading | undefined> {
  // Each group's verdicts read the line endings, so they are known before the first blob.
  const [state, crlf] = await Promise.all([
    readGitState(discovery, checkout),
    discovery.git.run(signal => readGitCrlfPaths(checkout, named.map(({ path }) => path), { signal })),
  ]);
  if (state === undefined) return undefined;
  const view = { ...state, crlf };
  const known = stoppedByEntries(state);
  const first = await groupVerdicts(discovery, checkout, named, { view, index: known === true, stops: [known ?? false], verdictOf });
  if (known !== undefined || !first.conflicted) return { view, verdicts: first.verdicts[0]! };
  // The first read's verdicts go before the second's are made, so a reading never holds two sets of them.
  first.verdicts[0]!.clear();
  const again = await groupVerdicts(discovery, checkout, named, { view, index: true, stops: [false, true], verdictOf });
  return { view, verdicts: again.verdicts[again.conflicted ? 1 : 0]! };
}
/** What one read of a reading asks of Git and how its verdicts are made (`groupVerdicts`): a set of them for each of `stops`. */
interface GroupAsk {
  readonly view: GitReadingView;
  readonly index: boolean;
  readonly stops: readonly boolean[];
  readonly verdictOf: VerdictOf;
}
/** The verdicts of a read for each of its stops, and whether a conflict wrote one of its changes (`conflictedByGit`). */
interface GroupVerdicts {
  readonly verdicts: Array<Map<string, GitVerdict>>;
  conflicted: boolean;
}
/**
 * The blobs `ask` names of each of `named` (`gitRevisions`), by one `git cat-file --batch`, and their verdicts, made
 * from each group of them as it is read (`readGitBlobGroups`), so a reading holds one group's blobs at a time.
 */
async function groupVerdicts(discovery: SourceDiscovery, checkout: string, named: readonly CheckoutEdit[], ask: GroupAsk): Promise<GroupVerdicts> {
  const made: GroupVerdicts = { verdicts: ask.stops.map(() => new Map<string, GitVerdict>()), conflicted: false };
  let from = 0;
  const take = (blobs: ReadonlyMap<string, Buffer>, answered: number): void => {
    const views = ask.stops.map(stopped => ({ ...ask.view, blobs, stopped }));
    for (const change of named.slice(from, answered)) addVerdicts(made, views, change, ask.verdictOf);
    from = answered;
  };
  const blobAsk = { ...ask.view, index: ask.index };
  const revisions = named.map(({ path }) => gitRevisions(path, blobAsk));
  await discovery.git.run(signal => readGitBlobGroups(checkout, revisions, take, { ...GIT_BLOB_LIMITS, signal }));
  return made;
}
/** Puts `change`'s verdict from each of `views` in the set of the same stop, and notes whether a conflict wrote it. */
function addVerdicts(made: GroupVerdicts, views: readonly GitView[], change: CheckoutEdit, verdictOf: VerdictOf): void {
  made.conflicted ||= conflictedByGit(views[0]!, change.path, change.prior);
  views.forEach((view, at) => {
    const verdict = verdictOf(view, change);
    if (verdict !== undefined) made.verdicts[at]!.set(change.edit.path, verdict);
  });
}
async function readGitState(discovery: SourceDiscovery, checkout: string): Promise<GitState | undefined> {
  const { git } = discovery;
  const head = await git.run(signal => readGitHead(checkout, { signal }));
  if (head === undefined) return undefined;
  const from = discovery.heads.get(checkout);
  const unmerged = await readUnmergedView(discovery, checkout);
  const moved = from !== head;
  const committed = moved && await git.run(signal => headMovedOnlyByCommits(checkout, from, { signal }));
  const before = from === head ? undefined : from;
  const firstPart = await headOfFirstPart(discovery, checkout, { head, committed });
  return { head, moved, committed, before, firstPart, ...unmerged };
}
/**
 * `GitBlobs.firstPart`: in a later part of a look in parts (`SourceDiscovery.lookHeads`) that finds `HEAD` moved by more
 * than commits since the last walk, the `HEAD` the look's first part read, when only commits moved it since; Git is
 * asked only when `HEAD` moved since that part.
 */
async function headOfFirstPart(discovery: SourceDiscovery, checkout: string, { head, committed }: Pick<GitState, "head" | "committed">): Promise<string | undefined> {
  const first = discovery.lookHeads.get(checkout);
  if (committed || first === undefined || first === head) return undefined;
  return await discovery.git.run(signal => headMovedOnlyByCommits(checkout, first, { signal })) ? first : undefined;
}
/**
 * A checkout's unmerged entries now (`SourceDiscovery.readUnmerged`), read through the session's Git reads, which `close`
 * stops and waits out as it does every other Git a walk starts.
 */
function unmergedNow(discovery: SourceDiscovery, checkout: string): Promise<ReadonlyMap<string, string> | undefined> {
  return discovery.git.run(signal => discovery.readUnmerged(checkout, { signal }));
}
/** Puts `root`'s unmerged entries now in `unmerged`; a checkout whose entries Git could not list is left out. */
async function readEntriesInto(discovery: SourceDiscovery, root: string, unmerged: Map<string, ReadonlyMap<string, string>>): Promise<void> {
  const entries = await unmergedNow(discovery, root);
  if (entries !== undefined) unmerged.set(root, entries);
}
/**
 * Each of `roots`, checkouts whose `HEAD` the session keeps, whose `.git` entry stands. A read of one whose entry is
 * absent asks Git, one Git after another inside the walk a shell command's result waits for, and Git finds no checkout
 * there: a checkout deleted inside the session folder, one whose `.git` was moved aside for a while, or a worktree
 * removed while the session was suspended, whose `HEAD` it carried over (`SessionWalkResume.gitSeen`). Its `HEAD` and
 * unmerged entries stay as the last walk read them, as a failed read leaves them, so a checkout whose entry comes back
 * is read against them again.
 */
async function standingCheckouts(roots: readonly string[]): Promise<string[]> {
  const standing: string[] = [];
  for (const root of roots) if (!(await gitEntryAbsent(root))) standing.push(root);
  return standing;
}
/** Whether no `.git` entry stands at `root`, nor a folder holding one; a look that fails otherwise leaves it standing. */
async function gitEntryAbsent(root: string): Promise<boolean> {
  try {
    await lstat(join(root, ".git"));
    return false;
  } catch (error) {
    return hasErrorCode(error, "ENOENT") || hasErrorCode(error, "ENOTDIR");
  }
}
/** `HEAD` of each of `roots` that names a commit, with its unmerged entries put in `unmerged`. */
async function readHeads(discovery: SourceDiscovery, roots: Iterable<string>, unmerged: Map<string, ReadonlyMap<string, string>>): Promise<Map<string, string>> {
  const heads = new Map<string, string>();
  for (const root of roots) {
    const head = await discovery.git.run(signal => readGitHead(root, { signal }));
    if (head === undefined) continue;
    heads.set(root, head);
    await readEntriesInto(discovery, root, unmerged);
  }
  return heads;
}
/** A checkout's unmerged entries now and as the last walk saw them (`keepFirstSnapshot` takes the first ones). */
async function readUnmergedView(discovery: SourceDiscovery, checkout: string): Promise<Pick<GitBlobs, "unmerged" | "unmergedBefore">> {
  const unmerged = await unmergedNow(discovery, checkout);
  return { unmerged, unmergedBefore: discovery.unmerged.get(checkout) };
}
/**
 * Where no walk has taken a checkout's snapshot yet, makes it the `HEAD` and unmerged entries the standing reading of
 * its Git verdicts read. Only that reading leaves one, so each reading of a walk is judged from what the last walk saw,
 * never from an earlier reading's.
 */
function keepFirstSnapshot(discovery: SourceDiscovery, checkout: string, view: GitReadingView): void {
  if (!discovery.heads.has(checkout)) discovery.heads.set(checkout, view.head);
  if (!discovery.unmerged.has(checkout) && view.unmerged !== undefined) discovery.unmerged.set(checkout, view.unmerged);
}
/**
 * Whether a merge, rebase or cherry-pick stopped on a conflict since the last walk: the unmerged entries changed. A
 * modify/delete conflict can leave its file as it was, so the walk's changes need not name what stopped Git. Undefined
 * with no entries to compare (Git could not list them, or no walk has read this checkout's yet, so a conflict older
 * than the session would read as new): the changes that a conflict wrote are then all there is to go by
 * (`conflictedByGit`).
 */
function stoppedByEntries({ unmerged, unmergedBefore }: Pick<GitState, "unmerged" | "unmergedBefore">): boolean | undefined {
  if (unmerged === undefined || unmergedBefore === undefined) return undefined;
  return [...unmerged].some(([path, entries]) => unmergedBefore.get(path) !== entries);
}
/**
 * The commits that moved `HEAD` since the last walk: none when something else moved it, but those since the first part
 * of a look in parts read it where only commits did (`GitBlobs.firstPart`); undefined when Git cannot list them.
 */
async function commitsMade(git: GitReads, checkout: string, view: GitReadingView): Promise<string[] | undefined> {
  if (!view.committed && view.firstPart === undefined) return [];
  const since = view.committed ? view.before : view.firstPart;
  const commits = since === undefined ? [view.head] : await git.run(signal => gitCommitsBetween(checkout, since, view.head, { signal }));
  return commits.length === 0 ? undefined : commits;
}
/** A walk's change in one checkout: its path there and, when its text was not captured, the digest it had before. */
interface CheckoutEdit {
  readonly edit: CodeRuleEdit;
  readonly path: string;
  readonly prior: string | undefined;
}
/** One reading of a checkout's Git verdicts (`#gitVerdicts`), and the view of Git it was made from. */
interface VerdictReading {
  readonly verdicts: Map<string, GitVerdict>;
  readonly view: GitReadingView;
}
/**
 * How many readings of a checkout's Git verdicts a walk makes at most, while each finds a change Git's and `HEAD` moved
 * as it was read: a command that commits as the first reading is made is read through by the second. A `HEAD` that
 * moves through all of them belongs to a command still committing, or a rebase at work, which no reading holds for.
 */
const GIT_VERDICT_READS = 3;
/** How many applied stashes' commits a session keeps (`CodeRuleBridge.#appliedStashes`): a call applies one or two. */
const MAX_APPLIED_STASHES = 16;
/** Whether a reading takes a change for Git's: one with no text Git's move proves it was changed from. */
function findsGitWrite(verdicts: ReadonlyMap<string, GitVerdict>): boolean {
  return [...verdicts.values()].some(verdict => verdict.previousText === undefined);
}
/**
 * Whether `checkout`'s `HEAD` still names `head`, asked of Git itself through the session's Git reads, not of its files
 * (`readGitHead`): only a reading that takes a change for Git's asks, so a commit made meanwhile is Git's to name.
 */
async function headStill(discovery: SourceDiscovery, checkout: string, head: string): Promise<boolean> {
  return await discovery.git.run(signal => gitHead(checkout, { signal })) === head;
}
/**
 * The revisions of `path` whose blobs a reading's verdicts can read: the index's only while a merge is stopped
 * (`ask.index`); both conflict stages, which hold a blob only for a path the index has unmerged, so asking costs a line
 * of Git's output for any other; `HEAD`'s unless only commits moved it; when `HEAD` moved, its blob at `before`; and its
 * blob at `firstPart` where a later part of a look in parts has one.
 */
function gitRevisions(path: string, ask: BlobAsk): string[] {
  const revisions = ask.index ? [`:./${path}`] : [];
  revisions.push(`:2:./${path}`, `:3:./${path}`);
  if (!ask.committed) revisions.push(`HEAD:./${path}`);
  if (ask.before !== undefined) revisions.push(`${ask.before}:./${path}`);
  if (ask.firstPart !== undefined) revisions.push(`${ask.firstPart}:./${path}`);
  return revisions;
}
/** Whether a file at `path` whose bytes have `digest` holds the blob `revision` names, in either form (`heldAs`). */
function holdsBlob(view: GitBlobs, path: string, revision: string, digest: string): boolean {
  const blob = view.blobs.get(revision);
  return blob !== undefined && heldAs(blob, digest, view.crlf.get(path)) !== undefined;
}
function heldBefore(view: GitBlobs, path: string, digest: string): boolean {
  return view.before !== undefined && holdsBlob(view, path, `${view.before}:./${path}`, digest);
}
/**
 * A file stays unmerged after the agent edits it: Git wrote it only if it changed from what Git started the merge on,
 * and only in the walk its unmerged entries changed in. A later change to it is the session's, even to the blob of its side.
 */
function conflictedByGit(view: GitBlobs, path: string, prior: string | undefined): boolean {
  if (!view.blobs.has(`:2:./${path}`) && !view.blobs.has(`:3:./${path}`)) return false;
  if (conflictSeenBefore(view, path)) return false;
  return prior === undefined || holdsBlob(view, path, `:2:./${path}`, prior) || heldBefore(view, path, prior);
}
/** `path` has the unmerged entries the last walk saw: the conflict was there before this walk's changes. */
function conflictSeenBefore(view: GitBlobs, path: string): boolean {
  const entries = view.unmerged?.get(path);
  return entries !== undefined && view.unmergedBefore?.get(path) === entries;
}
/**
 * A file a move left absent from `HEAD` was removed by it, unless a commit since the first part of a look in parts did
 * (`GitBlobs.firstPart`); while a merge is stopped, so was one the index no longer has.
 */
function removedByGit(view: GitView, path: string): boolean {
  return (view.moved && !view.committed && !view.blobs.has(`HEAD:./${path}`) && !atFirstPart(view, path))
    || (view.stopped && !view.blobs.has(`:./${path}`));
}
/** Whether `HEAD` as the first part of a look in parts read it (`GitBlobs.firstPart`) held a file at `path`. */
function atFirstPart(view: GitBlobs, path: string): boolean {
  return view.firstPart !== undefined && view.blobs.has(`${view.firstPart}:./${path}`);
}
/**
 * A file holding `HEAD`'s blob, unless only commits moved `HEAD`, or a commit since the first part of a look in parts
 * brought it (`GitBlobs.firstPart`); while a merge is stopped, one holding its index blob.
 */
function holdsGitBlob(view: GitView, path: string, after: string): boolean {
  return (!view.committed && holdsBlob(view, path, `HEAD:./${path}`, after) && heldAtFirstPart(view, path, after))
    || (view.stopped && holdsBlob(view, path, `:./${path}`, after));
}
/** Whether the file held its blob as the first part of a look in parts read `HEAD` too, where one did (`GitBlobs.firstPart`). */
function heldAtFirstPart(view: GitBlobs, path: string, after: string): boolean {
  return view.firstPart === undefined || holdsBlob(view, path, `${view.firstPart}:./${path}`, after);
}
/**
 * When the file held its blob at `before`, measure the edit from the text Git put there, in the file's line breaks.
 * A commit since the first part can make the edit itself `HEAD`'s text. Use that part's blob instead. When only
 * commits moved `HEAD` since `before`, `gitRevisions` asks for neither blob and the edit starts at `before`.
 */
function movedFromText(view: GitBlobs, path: string, prior: string | undefined): GitVerdict | undefined {
  if (view.before === undefined) return undefined;
  const before = view.blobs.get(`${view.before}:./${path}`);
  const form = heldAs(before, prior, view.crlf.get(path));
  if (form === undefined) return undefined;
  const previous = view.blobs.get(`${view.firstPart ?? "HEAD"}:./${path}`) ?? before;
  return previous === undefined ? undefined : { previousText: textAs(previous, form) };
}
/** The read error of a file too large to be a source or holding binary data, found once it was read. */
const NOT_TEXT_ERROR = "Source exceeds its byte budget or contains binary data";
/** What a walk observes of every file it looks at, before any read. */
type StampedSource = Pick<Source, "path" | "language"> & { readonly stamp: string; readonly observedAt: number; readonly modifiedAt: number };
function knownDigest(previous: ObservedSource | undefined): Pick<Source, "digest"> {
  return previous?.digest === undefined ? {} : { digest: previous.digest };
}
/** A file observed without a read: an unlisted binary one, with no read error, or one too large to be a source. Undefined to read it. */
async function unreadFile(location: SourceLocation, info: FoundEntry): Promise<Pick<Source, "readError"> | undefined> {
  if (location.unlisted && await binaryPrefix(location.absolute)) return {};
  return info.size > MAX_SOURCE_BYTES ? { readError: OVERSIZE_ERROR } : undefined;
}
/**
 * What a walk observes, unread, of a file a shell command may be writing (`LeftToCommand`): the digest or the read
 * error the session last saw, so a place no walk could read stays one while the command runs. A listed file too large
 * to be a source has that error by its size alone, and a session hears of it at once (`recordReadError`). An unlisted
 * one has it only if it had it before: its first bytes say whether it is a source at all (`unreadFile`), and the pass
 * after the command reads them. A file no longer too large loses it, and so does one whose error was its folder's
 * (`Source.errorOfFolder`): the walk that found the file listed that folder.
 */
function leftUnread(location: SourceLocation, info: FoundEntry, previous: ObservedSource | undefined): Pick<Source, "digest" | "readError"> {
  const known = previous?.errorOfFolder === true ? undefined : previous?.readError;
  if (info.size > MAX_SOURCE_BYTES && (!location.unlisted || known === OVERSIZE_ERROR)) return { readError: OVERSIZE_ERROR };
  return known === undefined || known === OVERSIZE_ERROR ? knownDigest(previous) : { ...knownDigest(previous), readError: known };
}
/** A read file that is no source text: nothing, for an unlisted binary one, else a read error. Undefined for text. */
function nonText(location: SourceLocation, source: Buffer): Pick<Source, "readError"> | undefined {
  if (location.unlisted && source.includes(0)) return {};
  return source.length > MAX_SOURCE_BYTES || source.includes(0) ? { readError: NOT_TEXT_ERROR } : undefined;
}
/** The latest stamp of a file a walk read, which a shell may have written while it read. */
async function modifiedSince(absolute: string, modifiedAt: number): Promise<number> {
  const after = await lstat(absolute);
  return Math.max(modifiedAt, after.mtimeMs, after.ctimeMs);
}
/**
 * The stamp a walk gives what it read: what the file was stamped when the walk looked at it, or, where a shell may have
 * written it while the read was pending, its stamp after the read. A baseline walk takes the later one, so it does not
 * take bytes written meanwhile as the baseline. So does a walk that finds a command of the session it holds sources back
 * for as its read ends (`#toolChanges`): the command may have begun after the walk looked, and be part way through what
 * the walk read. With none, none the walk holds sources back for began before the bytes were read. The original `stamp`
 * is kept either way, so the next walk reads the file again. A file such a walk cannot stamp after its read (gone, as
 * when the command emptied and then removed it) is stamped now, so the command holds it back too. So is one whose times
 * after the read do not date the bytes it read (`undated`, `undatedRead`). A baseline walk gives such a read no stamp
 * and keeps what was seen of the file before (`baselineStamp`).
 */
async function stampOfRead(walk: SourceWalk, absolute: string, modifiedAt: number, undated: (at: number) => boolean): Promise<number | undefined> {
  if (!walk.captureChanges) return baselineStamp(walk, await modifiedSince(absolute, modifiedAt), undated);
  if (walk.commandRuns?.() !== true) return modifiedAt;
  const after = await modifiedSince(absolute, modifiedAt).catch(() => undefined);
  return after === undefined || undated(after) ? Math.max(modifiedAt, await filesystemClock()) : after;
}
/**
 * A baseline walk's stamp of what it read: the file's times after the read, `after`; none where a command of the session
 * runs and those times do not date the bytes (`undated`). The walk then keeps what was seen of the file before
 * (`#readObservedFile`): what the session saw before a quiet spell, or what the folder's shared observations hold. It
 * cannot hold the file back as a later walk does (`#toolChanges`) where the session has seen nothing of its own.
 */
function baselineStamp(walk: SourceWalk, after: number, undated: (at: number) => boolean): number | undefined {
  return walk.commandRuns?.() === true && undated(after) ? undefined : after;
}
/**
 * Whether a walk read other bytes than `previous`, the observation of the file it compares with (the session's last, or
 * in a baseline walk the folder's shared one), though the file's times, `at`, have not moved past that observation's.
 * Those times do not say when the bytes were written: a file system can show a change before it stamps it, as Linux
 * empties a file it truncates before it gives the file its new times.
 */
function undatedRead(previous: ObservedSource | undefined, bytes: Buffer, at: number): boolean {
  return previous?.stamp !== undefined && at <= stampTime(previous.stamp) && previous.digest !== sha256(bytes);
}
/**
 * A text file as a walk observes it, with its text only when it may be an edit (`#discoveredEdit`): its digest is not
 * the one observed before, and it was stamped since the session's start (`changedSinceStart`), or the walk captures
 * changes and this is no first sight of a baseline (`firstSightIsBaseline`). A walk reads every file it holds no digest
 * for, such as each file of a worktree it walks first, and text of those would be a string per file that nothing reads.
 */
function observedText(walk: SourceWalk, stamped: StampedSource, previous: ObservedSource | undefined, read: LentBytes): Source {
  const digest = sha256(read.bytes);
  const changed = previous?.digest !== digest && mayKeepText(walk, stamped, previous);
  return { ...stamped, digest, ...(changed ? { text: read.text() } : {}) };
}
/**
 * Whether a walk keeps the text of a file whose digest is new to it (`observedText`): one stamped since the session's
 * start, or one a walk that captures changes sees that is no first sight of a baseline.
 */
function mayKeepText(walk: SourceWalk, stamped: StampedSource, previous: ObservedSource | undefined): boolean {
  return changedSinceStart(walk.discovery, stamped) || (walk.captureChanges && !firstSightIsBaseline(walk, stamped.path, previous));
}
/**
 * Reads a file through `lend` within another worktree's room for text (`SourceWalk.textRoom`): a file whose text the walk
 * may keep (`mayKeepText`, by its stamp before the read) takes room for its size first, and one that does not fit is not
 * read at all: the walk keeps what it saw of the file before and leaves the file to the next walk (`SourceScan.partial`),
 * whose read every session judges, as a file written before a walk's read is. What a read kept no text in goes back.
 */
async function lendInRoom(
  walk: SourceWalk,
  { stamped, previous, size }: { readonly stamped: StampedSource; readonly previous: ObservedSource | undefined; readonly size: number },
  lend: () => Promise<Source | undefined>,
): Promise<Source | undefined> {
  const room = walk.textRoom;
  if (room === undefined || !mayKeepText(walk, stamped, previous)) return await lend();
  if (!room.take(size)) return leftForRoom(walk, previous);
  let kept = false;
  try {
    const source = await lend();
    kept = source?.text !== undefined;
    return source;
  } finally {
    if (!kept) room.give(size);
  }
}
/** What a walk keeps of a file it leaves to the next walk for room (`lendInRoom`): what it saw before, none for a new file. */
function leftForRoom(walk: SourceWalk, previous: ObservedSource | undefined): ObservedSource | undefined {
  walk.scan.partial = true;
  return previous;
}
/**
 * `observedText`, but with no text of a file the walk's first listing leaves to every session's snapshot
 * (`FirstListing.leaves`) and that the walk read with no write since it began (`unwrittenSinceWalk`): Git listed the
 * worktree before the walk read the file, so it judged the text the walk read.
 */
function readText(walk: SourceWalk, stamped: StampedSource, previous: ObservedSource | undefined, read: LentBytes): Source {
  if (walk.firstListing?.leaves(stamped.path) === true && unwrittenSinceWalk(stamped)) return { ...stamped, digest: sha256(read.bytes) };
  return observedText(walk, stamped, previous, read);
}
/**
 * Waits, before the walk reads a file stamped at `modifiedAt` since the earliest session seeing its worktree first
 * opened, for Git's listing of the worktree (`FirstListing.ask`), so the read knows whether to keep its text (`readText`).
 */
async function listedBeforeRead(walk: SourceWalk, modifiedAt: number): Promise<void> {
  const listing = walk.firstListing;
  if (listing !== undefined && stampedSince({ modifiedAt }, listing.since)) await listing.ask();
}
/**
 * The walk sees `path` for the first time under one of its `baselineRoots`, so `#discoveredEdit` takes it as a baseline
 * unless it was stamped since the session's start (`changedSinceStart`).
 */
function firstSightIsBaseline(walk: SourceWalk, path: string, previous: ObservedSource | undefined): boolean {
  return previous === undefined && underBaselineRoot(walk.baselineRoots, path);
}
/**
 * A file too large to read, whatever its language, is unread, reported once per stamp (`newlyUnread`): no edit stands
 * for it (`uncapturedEdit`), so no audit fails for it, and the walk's other files are checked. Any other read error is
 * the walk's. A file seen before in a folder the walk could not list keeps the folder's error (`failFolder`), and the
 * folder's gap stands for it: the walk's gaps are the same whether or not a walk saw the folder's files before.
 */
function recordReadError(scan: SourceScan, source: Source): void {
  if (source.readError === undefined || underBaselineRoot(scan.failedRoots, source.path)) return;
  if (unreadOversize(source)) scan.unread.set(source.path, { stamp: source.stamp, readError: source.readError });
  else scan.errors.push({ path: source.path, readError: source.readError });
}
function unreadOversize(source: Source): source is Source & { readonly stamp: string } {
  return source.readError === OVERSIZE_ERROR && source.stamp !== undefined;
}
/**
 * The walk gave up on a path it met (`SourceScan.gaveUp`), whether its failure is a place or not: the one way a walk
 * says it did not see every file.
 */
function gaveUpOn(scan: SourceScan): void {
  scan.gaveUp = true;
}
/** A folder the walk could not read: its first sight next time is a baseline, and each source seen under it keeps the error. */
function failFolder(walk: SourceWalk, path: string, readError: string): void {
  const { previousSources, scan } = walk;
  scan.errors.push({ path, readError });
  scan.failedRoots.add(path);
  gaveUpOn(scan);
  const failed = new Set([path]);
  for (const [sourcePath, source] of previousSources)
    if (underBaselineRoot(failed, sourcePath)) scan.sources.set(sourcePath, { path: sourcePath, language: source.language, readError, errorOfFolder: true });
}
/** Whether the tool call left the source as its preimage: the same text, or a secret-like file's same digest. */
function unchangedSince(source: Source, preimage: Preimage | undefined): boolean {
  return preimage?.withheld === undefined ? preimage?.text === source.text : preimage.withheld.sha256 === source.digest;
}
/** Why a tool edit whose call may have come after the tool wrote is checked over its whole file (`editPreimage`). */
const UNREBUILT_PREIMAGE = "The tool's result no longer fits the file, so what it held before the tool ran is unknown";
/**
 * The preimage a tool edit of `source` is read against: the call's own capture, or, where the result shows that capture
 * holds what the tool wrote (the call reached Rerail only after the tool ran), what the tool's result says the file
 * held. That capture is the file as it is now, or one the file changed from since (`changedSinceWrite`).
 */
function editPreimage(source: Source, captured: Preimage | undefined, reported: ReportedPreimage | undefined): Preimage | undefined {
  if (reported === undefined || captured === undefined) return captured;
  return unchangedSince(source, captured) ? unchangedSinceWrite(source, captured, reported) : changedSinceWrite(source, captured, reported);
}
/**
 * What the file held before a tool whose call captured the file as it is now, as the tool's result says: that capture
 * holds what the tool wrote, unless the file was put back before the result. Where the result gives no text that fits
 * the file (`reportedText`), the capture is kept where it is the file before the tool (`placesBeforeWrite`): the file
 * was put back, and the edit changed nothing. Otherwise what the file held is unknown: the edit is read as one whose
 * earlier text could not be read, so it is checked over its whole file rather than read as no change.
 */
function unchangedSinceWrite(source: Source, captured: Preimage, reported: ReportedPreimage): Preimage {
  const preimage = reportedText(reported, source.text);
  if (preimage !== undefined) return keptPreimage(source, preimage);
  return captured.text !== undefined && placesBeforeWrite(reported, captured.text) ? captured : { readError: UNREBUILT_PREIMAGE };
}
/**
 * The preimage of an edit whose file changed since its call's capture: the text the result's line diff rebuilds from
 * that capture where the diff fits it, which only a capture taken after the tool wrote does (`textBeforeWrite`), with
 * whatever changed the file since (a formatter, the next edit), as an edit whose call came on time is read. Otherwise
 * the capture, where the line diff places it before the tool (`placesBeforeWrite`), as it places every on-time capture,
 * or where the tool made a file the call read with other text than the tool wrote (`capturedOtherThanMade`).
 * Otherwise, the capture not being the file before the tool, what the result says the file held
 * (`unprovenCaptureBefore`): nothing, for a file the tool made; the text the tool replaced; or the text the diff
 * rebuilds from the capture, which then holds the tool's lines where the diff places them. A result that says none of
 * these shows nothing about the capture, which another writer between the call and the tool may have left as it is, so
 * the edit is read against it, as an edit whose result says nothing is.
 */
function changedSinceWrite(source: Source, captured: Preimage, reported: ReportedPreimage): Preimage {
  const text = captured.text;
  if (text === undefined) return captured;
  const before = textBeforeWrite(reported, text, source.text);
  if (before !== undefined) return keptPreimage(source, before);
  if (placesBeforeWrite(reported, text) || capturedOtherThanMade(reported, text)) return captured;
  const said = unprovenCaptureBefore(reported, text, source.text);
  return said === undefined ? captured : keptPreimage(source, said);
}
/**
 * Whether an edit read against `preimage` was read against what its call captured: that capture, or its very text, as
 * what an on-time Edit's result says the file held is, so `rewind` may write the capture back.
 */
function readAsCaptured(preimage: Preimage | undefined, captured: Preimage | undefined): boolean {
  return preimage === captured || (preimage?.text !== undefined && preimage.text === captured?.text);
}
function absentThroughout(source: Source, preimage: Preimage | undefined): boolean {
  return source.deleted === true && preimage !== undefined && preimage.text === undefined && preimage.readError === undefined;
}
/** What a tool edit's source was before it, as far as its preimage says. */
function previousOf(preimage: Preimage | undefined): Pick<CodeRuleEdit, "previousText" | "previousReadError"> {
  if (preimage === undefined) return { previousReadError: "Original source was not captured for this tool call" };
  if (preimage.withheld !== undefined) return { previousReadError: "Rerail keeps no copy of a file holding secrets" };
  return { ...(preimage.text === undefined ? {} : { previousText: preimage.text }), ...(preimage.readError === undefined ? {} : { previousReadError: preimage.readError }) };
}
/** `absolute` opened without following a final symlink; undefined when it is one. */
async function openSource(absolute: string): Promise<FileHandle | undefined> {
  try {
    return await openNoFollow(absolute, constants.O_RDONLY);
  } catch (error) {
    if (hasErrorCode(error, "ELOOP")) return undefined;
    throw error;
  }
}
/**
 * What one `lstat` through the thread pool finds at `absolute`: a regular file, no entry ("gone"), or anything else (a
 * link, a folder, a failure other than a missing entry), which only a read as `openSource` opens can judge.
 */
async function entryAt(absolute: string): Promise<"file" | "gone" | "other"> {
  try {
    return (await lstat(absolute)).isFile() ? "file" : "other";
  } catch (error) {
    return hasErrorCode(error, "ENOENT") ? "gone" : "other";
  }
}
/**
 * The text of the file at `absolute` while its bytes have `digest`, else undefined: what a session held of a source
 * before its runtime suspended it. Read as `openSource` opens a file, and only a regular file of a source's size; the
 * digest proves the bytes are the ones a walk observed in place.
 */
async function textWithDigest(absolute: string, digest: string): Promise<string | undefined> {
  const handle = await openedOrNone(absolute);
  if (handle === undefined) return undefined;
  try {
    const info = await handle.stat();
    if (!info.isFile() || info.size > MAX_SOURCE_BYTES) return undefined;
    const bytes = await handle.readFile();
    return sha256(bytes) === digest ? bytes.toString("utf8") : undefined;
  } catch {
    return undefined;
  } finally {
    await handle.close();
  }
}
/** `path` as walks name it: its real path, or for one not there yet its folder's real path and its name. */
async function physicalPath(path: string): Promise<string> {
  const absolute = resolve(path);
  return await realpath(absolute).catch(async () => join(await realpath(dirname(absolute)).catch(() => dirname(absolute)), basename(absolute)));
}
/** `openSource`, undefined for a file it cannot open (gone, or no longer the session's to read). */
async function openedOrNone(absolute: string): Promise<FileHandle | undefined> {
  try {
    return await openSource(absolute);
  } catch {
    return undefined;
  }
}
/** The opened file as a source: none for an unlisted binary one, a read error for one too large or binary. */
async function readOpenedSource(handle: FileHandle, location: SourceLocation, info: FoundEntry): Promise<Source | undefined> {
  if (location.unlisted && await binaryPrefix(handle)) return undefined;
  if (info.size > MAX_SOURCE_BYTES) return { path: location.path, language: location.language, readError: OVERSIZE_ERROR };
  return textSource(location, info, await handle.readFile());
}
function textSource(location: SourceLocation, info: FoundEntry, source: Buffer): Source | undefined {
  const content = nonText(location, source);
  if (content === undefined)
    return { path: location.path, language: location.language, text: source.toString("utf8"), stamp: fileStamp(info), digest: sha256(source) };
  return content.readError === undefined ? undefined : { path: location.path, language: location.language, readError: content.readError };
}
/** A file `rewind` puts back: where it is, what it held before the edit, and what it holds now. */
interface RollbackTarget {
  readonly location: SourceLocation;
  readonly preimage: Preimage;
  readonly current: Source;
}
/** Whether a steer over `scope` may roll the edit back: the scope lies within its captured paths, and each preimage was read. */
function coversScope(preimages: ReadonlyMap<string, Preimage>, scope: readonly string[]): boolean {
  return scope.length > 0 && scope.every(path => preimages.has(path)) && [...preimages.values()].every(preimage => preimage.readError === undefined);
}
/** The file holds what the edit left: it was read, with the digest the edit's finish saw (none when absent). */
function holdsEditText(current: Source | undefined, digestAfter: string | undefined): current is Source {
  return current !== undefined && current.readError === undefined && current.digest === digestAfter;
}
/** The paths `rewind` put back, and the revision that audited them back (in `log` mode). */
export interface RewoundEdit extends RewoundPaths {
  readonly revision: number;
}

/** Which boundary asked for a discovery pass; a stronger request absorbs weaker ones queued behind the same walk. */
type DiscoveryCheckpoint = "edit" | "turn" | "final";
const DISCOVERY_PRIORITY: Readonly<Record<DiscoveryCheckpoint, number>> = { edit: 0, turn: 1, final: 2 };
function strongerCheckpoint(checkpoint: DiscoveryCheckpoint, other: DiscoveryCheckpoint | undefined): DiscoveryCheckpoint {
  return other !== undefined && DISCOVERY_PRIORITY[other] > DISCOVERY_PRIORITY[checkpoint] ? other : checkpoint;
}
function discoveryCheckpoints(checkpoint: DiscoveryCheckpoint): CodeRuleCheckpoint[] {
  return checkpoint === "edit" ? ["edit", "function"] : [checkpoint];
}

/**
 * What the reader took last from the walk of the repository's other worktrees (`#scheduleWorktreeWalk`), which the
 * readers of the sessions watching them share and which is kept apart from the reader's own folder's.
 */
interface WorktreeDiscovery {
  /** The other worktrees, relative to the reader's folder. */
  roots: ReadonlySet<string>;
  /** Those whose first walk is still to finish: as with `SourceDiscovery.baselineRoots`, what it finds is a baseline. */
  readonly fresh: Set<string>;
  /**
   * Those of `fresh` a take has read and has yet to apply (`#applyTake`): a walk that starts meanwhile does not list them
   * for the session as first sights, since their part makes them known before that walk's take reads them. One whose
   * part did not run is a first sight again for the walks after, and the take that finds it still fresh lists it.
   */
  readonly taking: Set<string>;
  /** Subtrees the last walk could not read: what it first finds there is a baseline too. */
  baselineRoots: Set<string>;
  /** A stalled filesystem call keeps its slot, not the walk. No walk starts a second one for the same folder. */
  readonly probing: Set<string>;
  /** The session's watch of the shared walk, from its first request on. */
  watch: WorktreeWatch | undefined;
  /** What the last walk could not check, reported at each boundary as the session walk's `gaps` are. */
  gaps: readonly WalkGap[];
  /** The files the last walk found too large to read, as `SourceDiscovery.unread`. */
  unread: ReadonlyMap<string, { readonly stamp: string; readonly readError: string }>;
  /** Filesystem-clock reading taken as the last finished walk began; undefined until one finishes. */
  walkedFrom: number | undefined;
  /** A mark of each of `roots`, made new each time the session walks one it did not walk before (`#syncWorktrees`). */
  readonly listed: Map<string, symbol>;
  /**
   * By worktree, a place the record takes (`walkGaps`): its first read found a change no rule checked
   * (`#uncheckedFirstRead`). One the session no longer walks leaves it (`#forgetWorktrees`).
   */
  readonly unchecked: Map<string, WalkGap>;
}

/**
 * Why a worktree is in `WorktreeDiscovery.unchecked`, and what a person runs to check it. Its code keys the place
 * (`reasonKind`), so other words for it are the same place on the session's record.
 */
const UNCHECKED_BEFORE_FIRST_READ =
  "UNCHECKED_FIRST_READ: Files changed here before Rerail first read this worktree were not checked; `rerail scan --repo <this worktree> --scope git-diff` checks them";

function worktreeDiscovery(): WorktreeDiscovery {
  return {
    roots: new Set(), fresh: new Set(), taking: new Set(), baselineRoots: new Set(), watch: undefined, gaps: [], unread: new Map(),
    walkedFrom: undefined,
    probing: new Set(),
    listed: new Map(),
    unchecked: new Map(),
  };
}

/** What a session holds, as a walk of the other worktrees begins, to take what it finds. */
interface WorktreeStart {
  /** `WorktreeDiscovery.roots` as the walk began. */
  readonly worktrees: ReadonlySet<string>;
  /** `WorktreeDiscovery.listed` as the walk began. */
  readonly listed: ReadonlyMap<string, symbol>;
  readonly versions: ReadonlyMap<string, number>;
  /** `ToolCallWindows.ends` as the walk began. */
  readonly callsEnded: number;
}

/** A walk of the other worktrees as this session takes it: what changed since its snapshots, read off the lane. */
interface WorktreeTake {
  readonly walk: WalkStart;
  readonly scan: SourceScan;
  /** The snapshot of each worktree the walk read, by its path relative to the session folder. */
  readonly snapshots: ReadonlyMap<string, WorktreeSnapshot>;
  /**
   * Sources the take leaves to the next walk, each with what the session saw of it before: one the session could not
   * read now, one it never saw and found gone, and one a shell command of the session may still be writing.
   */
  readonly views: ReadonlyMap<string, ObservedSource | undefined>;
}

/** The paths of `next` whose observation is not `base`'s: new, changed or gone. */
function changedPaths(base: WorktreeSnapshot | undefined, next: WorktreeSnapshot): string[] {
  if (base === next) return [];
  const changed: string[] = [];
  for (const [path, source] of next.sources) if (base?.sources.get(path) !== source) changed.push(path);
  if (base !== undefined) for (const path of base.sources.keys()) if (!next.sources.has(path)) changed.push(path);
  return changed;
}

/** `path` in the worktree at `worktree` (both session-relative paths but `path`, relative to the worktree; `""` for it). */
function inWorktree(worktree: string, path: string): string {
  return path === "" ? worktree : `${worktree}/${path}`;
}

/** What a walk found of `path` (session-relative, in `worktree`), named as the session names it, with any text the walk kept. */
function takenSource(worktree: string, findings: WorktreeFindings, path: string): Source | undefined {
  const key = path.slice(worktree.length + 1);
  const found = findings.snapshot.sources.get(key);
  if (found === undefined) return undefined;
  const text = findings.texts.get(key);
  return text === undefined ? { ...found, path } : { ...found, path, text };
}

/** Puts into `scan` what a walk of `worktree` could not check where the session takes it, named as the session names it. */
function takeGaps(worktree: string, findings: WorktreeFindings, scan: SourceScan, takes: (path: string) => boolean): void {
  for (const failed of findings.failedRoots) if (takes(failed)) scan.failedRoots.add(inWorktree(worktree, failed));
  scan.errors.push(...takenErrors(worktree, findings.errors, takes));
  for (const [path, unread] of findings.unread) if (takes(path)) scan.unread.set(inWorktree(worktree, path), unread);
}
/**
 * The errors of a walk of `worktree` the session takes, named as the session names them, each with all it holds: an EPERM
 * the shared walk had no room to look at again stays unrecorded (`ScanError.unrecorded`) until a later read looks at it, as
 * in the session folder.
 */
function takenErrors(worktree: string, errors: readonly ScanError[], takes: (path: string) => boolean): ScanError[] {
  return errors.filter(error => takes(error.path)).map(error => ({ ...error, path: inWorktree(worktree, error.path) }));
}

/**
 * Puts into `taken` the heads and unmerged entries a walk read of the worktree at `root` and of the checkouts inside it,
 * and the unmerged entries of the checkouts it passed (`SourceScan.unmerged`), by physical root.
 */
function takeCheckouts(
  root: string,
  findings: WorktreeFindings,
  taken: { readonly heads: Map<string, string>; readonly unmerged: Map<string, ReadonlyMap<string, string>>; readonly passed: SourceScan["unmerged"] },
): void {
  if (findings.head !== undefined) taken.heads.set(root, findings.head);
  if (findings.unmerged !== undefined) taken.unmerged.set(root, findings.unmerged);
  for (const [checkout, head] of findings.inner.heads) taken.heads.set(checkout, head);
  for (const [checkout, entries] of findings.inner.unmerged) taken.unmerged.set(checkout, entries);
  for (const [checkout, entries] of findings.inner.passed) taken.passed.set(checkout, entries);
}

/**
 * Puts into `listed` (`WalkStart.listedAtFirstSight`) what the walk first showing a session a worktree listed of its
 * own checkout (`WorktreeFindings.byHead`), where Git said it. Git lists an unmerged path as modified, so a conflict is
 * among the files read.
 */
function takeFirstSightListings(findings: WorktreeFindings, listed: Map<string, HeadListing>): void {
  for (const [checkout, byHead] of findings.byHead) listed.set(checkout, byHead);
}

/**
 * Whether a file of the worktree at `root` (physical), named relative to it, holds Git's own text by the listings of
 * the walk that first shows it to a session (`WorktreeFindings.byHead`): a file of the worktree's own checkout that Git
 * names, by the name the walk found, as holding what `HEAD` holds (`HeadListing.atHead`), that the walk read, and whose
 * text the evaluator does not hold as the session's (`held`). `#firstSightVerdicts` gives such a file that verdict
 * without Git, and `#sortUnownedWrite` then drops it, so it changes nothing the session holds, and its first sight
 * leaves it to the snapshot rather than take it as a change. A file Git does not name so is taken, as at a first sight
 * with no listing: one Git ignores, which a session not following `.gitignore` reads, and one under another name than
 * the index's. A file in `held` is taken: Git can remove a worktree the session edited in and add one at its path
 * again, and the first sight's `log` audit of the file replaces the text the evaluator holds. None is where the
 * listings did not print, or in a checkout inside the worktree, whose files Git's reading judges.
 */
function heldByGitAtFirstSight(root: string, findings: WorktreeFindings, held: ReadonlySet<string>): (path: string, source: ObservedSource) => boolean {
  const listed = findings.byHead.get(root);
  if (listed === undefined) return () => false;
  const inner = [...findings.checkouts].filter(checkout => checkout !== root).map(checkout => relative(root, checkout).split(sep).join("/"));
  return (path, source) => source.readError === undefined && listed.atHead.has(path) && !held.has(path)
    && !inner.some(folder => path === folder || path.startsWith(`${folder}/`));
}

/**
 * Whether `edit`, of the file at `path` in its checkout, is one the walk's listings (`listed`) say Git wrote: a file
 * Git names as holding what `HEAD` holds (`HeadListing.atHead`). A deletion of a path they name nowhere is of one
 * neither the index nor `HEAD` has, which a reading with no `HEAD` known before takes for Git's too (`removedByGit`).
 * Where the session knows a `HEAD` of the checkout (`headKnown`), as a session its runtime suspended carries over
 * (`SessionWalkResume.gitSeen`), a deletion goes to Git's reading, which judges it against that `HEAD`; a worktree Git
 * stopped listing took its `HEAD` with it (`#forgetWorktrees`). So does a file with a read error, which has no verdict
 * of Git's.
 */
function listedUnchanged(edit: CodeRuleEdit, path: string, listed: HeadListing, headKnown: boolean): boolean {
  if (edit.readError !== undefined) return false;
  if (edit.deleted !== true) return listed.atHead.has(path);
  return !headKnown && !listed.notAtHead.has(path) && !listed.atHead.has(path);
}

/**
 * Puts what the session reads now of a changed source the walk kept no text of (`#reread`) into `scan`, and into `kept`
 * a source it leaves to the next walk: one it cannot read now, with what it saw before, and one it never saw and finds gone.
 */
function takeReread(path: string, read: Source | "gone" | "unread", walk: WalkStart, scan: SourceScan, kept: Map<string, ObservedSource | undefined>): void {
  if (typeof read !== "string") scan.sources.set(path, read);
  else scan.sources.delete(path);
  if (read === "unread") kept.set(path, walk.previous.get(path));
  else if (read === "gone" && !walk.previous.has(path)) kept.set(path, undefined);
}

/**
 * Whether a look leaves a source to a shell command whatever a read of it finds (`#toolChanges`): one the session saw
 * before (`before`) that a command still running as the look began, or one that ended since, had begun by when the
 * source last changed (`current`'s stamp; at any time, for a source with no stamp), `commandSince` being when the
 * earliest such command began (`ToolCallWindows.commandSince`). The command may be part way through writing it.
 */
type LeftToCommand = (before: ObservedSource | undefined, current?: Pick<Source, "modifiedAt">) => boolean;
function leftToCommand(commandSince: number | undefined): LeftToCommand {
  return (before, current) => commandSince !== undefined && before !== undefined
    && (current?.modifiedAt === undefined || commandSince <= current.modifiedAt);
}

/**
 * `read`, a file changed again since a walk found it as `found`, stamped when it last changed, as its own times say:
 * who wrote it is asked of that time, as a walk reading it now would ask, not of the time of the change the walk found.
 * The times come from the open file's stat before its text is read, so a write between the two keeps the earlier time
 * (#1973).
 */
function stampedAsRead(read: Source, found: Source): Source {
  const modifiedAt = read.stamp === undefined ? found.modifiedAt : stampTime(read.stamp);
  const { observedAt } = found;
  return { ...read, ...(modifiedAt === undefined ? {} : { modifiedAt }), ...(observedAt === undefined ? {} : { observedAt }) };
}

/**
 * Which paths of the worktree at `root` (relative to it) a session in `folder` takes from the shared walk: every one, but
 * in a worktree around the folder, none in the folder on the way to it. The session names those files from its folder
 * (`../x.py`), a path under no worktree's, and no walk records a change there; the snapshot names them from the worktree
 * (`../../../a/x.py`), which would be a second name for a file the session's tool calls name the first way.
 */
function takenFrom(root: string, folder: string): (path: string) => boolean {
  const inside = relative(root, folder);
  if (inside === "" || inside === ".." || inside.startsWith(`..${sep}`) || isAbsolute(inside)) return () => true;
  const aside = inside.split(sep)[0]!;
  return path => path !== aside && !path.startsWith(`${aside}/`);
}

/** The innermost of `roots` (session-relative) that holds `path`; each folder above it is looked up once. */
function rootHolding(roots: ReadonlySet<string>, path: string): string | undefined {
  for (let slash = path.lastIndexOf("/"); slash > 0; slash = path.lastIndexOf("/", slash - 1)) {
    const root = path.slice(0, slash);
    if (roots.has(root)) return root;
  }
  return undefined;
}

/** The one of `roots` (session-relative) that `path` is, else the innermost that holds it. */
function heldBy(roots: ReadonlySet<string>, path: string): string | undefined {
  return roots.has(path) ? path : rootHolding(roots, path);
}

/** The entries of `map` by the worktree `holder` names for each key (none: left out), in one pass. */
function splitBy<V>(map: ReadonlyMap<string, V>, holder: (key: string) => string | undefined): Map<string, Map<string, V>> {
  const split = new Map<string, Map<string, V>>();
  for (const [key, value] of map) {
    const worktree = holder(key);
    if (worktree === undefined) continue;
    const part = split.get(worktree) ?? new Map<string, V>();
    split.set(worktree, part.set(key, value));
  }
  return split;
}

/** `set` split as `splitBy` splits a map. */
function splitSetBy(set: ReadonlySet<string>, holder: (key: string) => string | undefined): Map<string, Set<string>> {
  return new Map([...splitBy(new Map([...set].map(key => [key, key])), holder)].map(([worktree, part]) => [worktree, new Set(part.keys())]));
}

/** A take's entries by the worktree that holds each (`takeParts`), each map and set split once. */
type TakeSplit = ReturnType<typeof splitTake>;

function splitTake({ walk, scan, views }: WorktreeTake, path: (key: string) => string | undefined, checkout: (key: string) => string | undefined) {
  return {
    previous: splitBy(walk.previous, path), heads: splitBy(walk.heads, checkout), unmerged: splitBy(walk.unmerged, checkout),
    sources: splitBy(scan.sources, path), failedRoots: splitSetBy(scan.failedRoots, path), firstSeen: splitBy(scan.firstSeen, path),
    checkouts: splitSetBy(scan.checkouts, checkout), passed: splitBy(scan.unmerged, checkout), lateListings: splitBy(scan.lateListings, checkout),
    views: splitBy(views, path),
  };
}

/** A worktree of a take with the snapshot the walk took of it. */
type Walked = readonly [worktree: string, snapshot: WorktreeSnapshot];

/**
 * `take` as the parts a session applies on its lane one turn each (`#applyTake`): a part of its own for each worktree
 * with something to audit, and one part for all those with nothing to audit (`quiet`), placed where the first of them
 * comes; in order, the worktree around the session folder first when the take holds it, then the walk's order. A walk
 * that found a few worktrees changed among many costs the session a turn for each of those and one for the rest. A
 * part holds its worktrees' sources, snapshots and checkouts (`named` gives a
 * checkout's session-relative path, `taken` the snapshot the session took last of a worktree); the take's errors and
 * unread files are the walk's as a whole, so every part reports them as the whole take does. Each entry is looked at
 * once, so the split costs the size of the take, whatever the number of worktrees.
 */
function takeParts(
  take: WorktreeTake,
  named: (checkout: string) => string,
  taken: (worktree: string) => WorktreeSnapshot | undefined,
): WorktreeTake[] {
  if (take.snapshots.size <= 1) return [take];
  const roots = new Set(take.snapshots.keys());
  const split = splitTake(take, key => heldBy(roots, key), key => heldBy(roots, named(key)));
  const around = (worktree: string): boolean => worktree.split("/").every(segment => segment === "..");
  const walked = [...take.snapshots];
  const ordered = [...walked.filter(([worktree]) => around(worktree)), ...walked.filter(([worktree]) => !around(worktree))];
  return partsOf(ordered, ([worktree, snapshot]) => taken(worktree) === snapshot && quiet(split, worktree)).map(part => takePart(take, part, split));
}

/**
 * Whether the part of `worktree` has nothing to audit: no source changed or seen otherwise by the session, none seen
 * before, no first-seen text, no listing to ask again. With the snapshot the session took last
 * (`takeParts`), applying it moves only what the session holds of the worktree's Git state and gaps.
 */
function quiet(split: TakeSplit, worktree: string): boolean {
  return [split.sources, split.previous, split.firstSeen, split.lateListings].every(parts => !parts.has(worktree));
}

/** `ordered` as parts: one for each entry `still` refuses, and one for all it accepts, where the first of those is. */
function partsOf(ordered: readonly Walked[], still: (walked: Walked) => boolean): Walked[][] {
  const parts: Walked[][] = [];
  let together: Walked[] | undefined;
  for (const walked of ordered) {
    if (!still(walked)) parts.push([walked]);
    else if (together === undefined) parts.push((together = [walked]));
    else together.push(walked);
  }
  return parts;
}

function takePart({ walk, scan }: WorktreeTake, walked: readonly Walked[], split: TakeSplit): WorktreeTake {
  const worktrees = walked.map(([worktree]) => worktree);
  const of = <V>(parts: ReadonlyMap<string, Map<string, V>>): Map<string, V> => new Map(worktrees.flatMap(worktree => [...(parts.get(worktree) ?? [])]));
  const ofSet = (parts: ReadonlyMap<string, Set<string>>): Set<string> => new Set(worktrees.flatMap(worktree => [...(parts.get(worktree) ?? [])]));
  return {
    walk: { ...walk, worktrees: new Set(worktrees), previous: of(split.previous), heads: of(split.heads), unmerged: of(split.unmerged) },
    scan: {
      ...scan, sources: of(split.sources), failedRoots: ofSet(split.failedRoots), firstSeen: of(split.firstSeen),
      checkouts: ofSet(split.checkouts), unmerged: of(split.passed), lateListings: of(split.lateListings),
    },
    snapshots: new Map(walked),
    views: of(split.views),
  };
}

/**
 * What a checkout's reader holds (`CheckoutReader`, docs/attribution-registry.md C5): one for every session that starts
 * in its folder, made by the first and dropped as the last leaves. The sessions share its tree of what was last read
 * (`observed`, with `view` of the other worktrees), its notices, its view of Git and its first sight; each keeps its own
 * evaluator, its tool calls' captures, and the texts its next edits are measured from.
 */
interface SourceDiscovery {
  /**
   * Filesystem-clock reading taken before the walk; files stamped at or after it may hold this session's shell writes.
   * A session opened again after its runtime suspended it starts where its walks stood then (`SessionWalkResume.since`).
   */
  readonly startedAt: number;
  /** Filesystem-clock reading taken as the session folder's last finished walk began; `startedAt` until one finishes. */
  walkedFrom: number;
  readonly root: string;
  /** The physical Git directory shared by this checkout and its linked worktrees. */
  readonly commonGit: string | undefined;
  /** Set once the last session reading the folder left it. */
  cancelled: boolean;
  /** Resolves once every requested pass has run; undefined while no walk is in flight. */
  idle: Promise<void> | undefined;
  baselineComplete: boolean;
  /** The strongest checkpoint asked for since the last pass began, which labels what it finds. */
  requested: DiscoveryCheckpoint | undefined;
  /** Whether a turn or final checkpoint asked for the next pass to read the whole folder. */
  wholeAsked: boolean;
  /** A whole read is planned but has not started scanning sources, so a checkpoint may still share it. */
  wholePreparing: boolean;
  /** What was last observed of each source of the folder, and of each elsewhere a tool call of a session read. */
  readonly observed: Map<string, ObservedSource>;
  /** The other worktrees as the shared walk last showed them to the reader. */
  readonly view: WorktreeView;
  readonly versions: Map<string, number>;
  /** Refcount of in-flight rollback writes (`#whileRewinding`) per reader-relative path so concurrent walks skip them. */
  readonly rewinding: Map<string, number>;
  /** Subtrees whose first successful observation must still be a baseline. */
  baselineRoots: Set<string>;
  /** The refusals the session folder's walks withdrew (`SourceWalk.withdrawn`): the session's own, gone with it. */
  readonly withdrawn: Set<string>;
  /**
   * The texts the next boundary puts once in `checkpoint`'s answer (`newlyLate`), which the daemon does not read, of
   * each checkout whose Git did not list its changed files in time: each text once, so a later late walk of a checkout
   * does not hide that its listing asked again failed or ran late.
   */
  readonly late: Set<string>;
  /**
   * The checkouts a listing asked again off the walks' path (`#listLateAgain`) is waiting for, running or queued, each
   * with the sources it may keep the first-sight text of, by path.
   */
  readonly askingAgain: Map<string, Map<string, Source>>;
  /** Each listing asked again that has not finished, with its reads and keeps of first-sight texts (`settleListingsAgain`). */
  readonly listingsAgain: Set<Promise<void>>;
  /** The slots listings asked again take to ask Git (`LISTINGS_AGAIN_AT_ONCE`), and those waiting for one. */
  readonly listingSlots: Slots;
  readonly worktrees: WorktreeDiscovery;
  /** What the session folder's last walk could not check, or why that walk failed whole. */
  gaps: readonly WalkGap[];
  /** A boundary answered while the current walk was running; closing before it finishes says so again. */
  pendingReported: boolean;
  /**
   * The files the last walk found too large to read, by path, with their stamps. Each is reported as not checked at one
   * boundary only while its stamp holds (`reported`), not at every turn: no rule can read it at any turn.
   */
  unread: ReadonlyMap<string, { readonly stamp: string; readonly readError: string }>;
  /** The stamp each file in `unread` was last reported with this session. */
  readonly reported: Map<string, string>;
  /** Each checkout's `HEAD` when the last walk that finished began, by its root: what the next walk's changes followed. */
  readonly heads: Map<string, string>;
  /**
   * Each checkout's `HEAD` as the first part of a look in parts the session took began (`WalkStart.partial`), by its
   * root, until a part reads its worktree whole: `heads` keeps the one before the look meanwhile (`heldWhole`).
   */
  readonly lookHeads: Map<string, string>;
  /**
   * Every Git read the session's walks and ignore rules start, which `close` stops and waits out: a walk is never waited
   * for, and on Windows a Git it left running would hold the checkout after the session ended.
   */
  readonly git: GitReads;
  /** Each checkout's unmerged entries (`readUnmerged`) when that walk began: a conflict they hold is not the next walk's. */
  readonly unmerged: Map<string, ReadonlyMap<string, string>>;
  /** The checkouts whose `.git` the session folder's last walk passed (`SourceScan.checkouts`): those inside it, and its own. */
  passedCheckouts: ReadonlySet<string>;
  /**
   * Reads a checkout's unmerged entries now. Every pass asks, so a Git process runs only if its index file changed; each
   * read goes through `git` (`unmergedNow`).
   */
  readonly readUnmerged: ReturnType<typeof gitUnmergedReader>;
  /** Stops listening for checkout removals once the last member leaves this reader. */
  readonly stopFollowingRemovals: () => void;
  /**
   * When the tool calls of the sessions reading the folder ran, each call named by its session's prefix
   * (`CodeRuleBridge.#callKey`): a shell command still running as a walk reads may be part way through a write.
   */
  readonly toolCalls: ToolCallWindows;
  /** The session folder's change notices: which paths a pass for a command's result reads, when not every file. */
  readonly notices: SessionNotices;
  /** The files that tell Git what to ignore beyond the session folder's `.gitignore` files, read at each pass. */
  readonly ignoreFiles: WorktreeLooks;
  /**
   * Whether a shell command of the session ran while the session folder's first walk read it, or ended since it began:
   * that walk keeps what was seen before of a file the command may have been part way through writing (`stampOfRead`)
   * and names none of them, so the pass after reads the whole folder. A later pass names what it left
   * (`leftToCommands`).
   */
  commandDuringPass: boolean;
  /** By path (relative to the folder), the notes waiting for their file to be quiet (`QuietNote`). */
  readonly quiet: Map<string, QuietNote>;
  /** How many passes of the reader's folder have begun: a quiet note waits for one begun after it (`QuietNote.afterPass`). */
  passes: number;
}

/**
 * Samples the clock file timestamps are stamped with. `Date.now()` is not that clock: on Linux file stamps
 * advance per scheduler tick and lag it, so a write made right after session start carries an earlier mtime,
 * while on macOS stamps carry sub-millisecond precision that `Date.now()` truncates away.
 */
export async function filesystemClock(): Promise<number> {
  try {
    const probe = await mkdtemp(join(tmpdir(), "rerail-clock-"));
    try {
      const info = await lstat(probe);
      return Math.min(info.mtimeMs, info.ctimeMs);
    } finally {
      // Retried while Windows holds the folder, then left in the temp directory: a failed removal must not throw the
      // sample away for `Date.now()`, the clock this function exists to avoid.
      await removeScratch(probe);
    }
  } catch {
    return Date.now();
  }
}

/**
 * One entry a walk could not check, so shell writes there went unchecked: its path as the session folder names it (`.` for
 * the folder itself), absent when the walk failed whole, and why.
 */
interface WalkGap {
  readonly path?: string;
  readonly reason: string;
  /**
   * Said by the checkpoint but not yet a place for the record (`#tellGaps`): an EPERM the walk had no room to look at
   * again (past the first `MAX_LOOKED_AGAIN` in path order, those an earlier walk withdrew last: `judgeRefusals`), which a
   * later walk looks at, or a whole walk a path being removed made fail.
   */
  readonly unrecorded?: true;
}
/**
 * A path that refused the walk with EPERM, looked at once more by `lookedAgain` before its failure is a gap: Windows refuses
 * a path while its delete is pending, and always when the user is denied it.
 */
interface Refusal {
  /** The failure's path as the walk's errors name it (`ScanError.path`). */
  readonly path: string;
  /** The path the refusal named: the one examined, or a child whose real path its folder's listing asked for. */
  readonly refused: string;
  /** `refused` is the path examined, so a look again that finds it gone finds the failure's path gone. */
  readonly examined: boolean;
  /** What the walk's lstat found at `refused` before the refusal, when it found it there. */
  readonly before?: EntryId;
}
/** What a look again at a refused path finds: still there (a denial), gone, going (its delete pending), or another entry than the walk found. */
type LookedAgain = "there" | "gone" | "going" | "changed";
/** Something a walk could not read, at its path (`""` for the folder the walk started at). */
export interface ScanError {
  readonly path: string;
  readonly readError: string;
  /** Its EPERM was past the first `MAX_LOOKED_AGAIN` the walk looked at again (`settleRefusals`): `WalkGap.unrecorded`. */
  readonly unrecorded?: true;
}
export interface SourceScan {
  readonly sources: Map<string, Source>;
  /** The folders the walk could not list: a first sight under one next time is a baseline (`firstSightIsBaseline`). */
  readonly failedRoots: Set<string>;
  /**
   * The walk gave up on a path it met (`gaveUpOn`): a folder it could not list, or a path gone when it examined it or
   * looked at it again, which may have moved where the walk did not look. Whether a place is recorded for it or not, the
   * walk did not see every file, and another worktree's read is tried again.
   */
  gaveUp?: true;
  /** Another worktree's read left files whose text it may keep to the next walk, for room (`lendInRoom`). */
  partial?: true;
  readonly errors: ScanError[];
  /** Files too large to read, by path (`SourceDiscovery.unread`); left out of `errors`. */
  readonly unread: Map<string, { readonly stamp: string; readonly readError: string }>;
  /**
   * The text of each source the walk saw first that its checkout's Git may not hold, read again after the scan, by path
   * (`#readFirstSeenTexts`): the preimage of the session's next shell write to it, which no blob could give.
   */
  readonly firstSeen: Map<string, { readonly text: string; readonly digest: string }>;
  /** The checkout that owns each folder the walk passed a `.git` entry in: a checkout inside the session folder, or inside another worktree, is found here. */
  readonly checkouts: Set<string>;
  /** The unmerged entries of each of `checkouts` that no walk had read, read after the scan (`#readPassedCheckouts`). */
  readonly unmerged: Map<string, ReadonlyMap<string, string>>;
  /** For a read of another worktree (`#scanWorktree`): what it walked into and what it left out, which a notice is weighed against. */
  readonly seen?: { readonly folders: Set<string>; readonly leftOut: Set<string> };
  /**
   * The checkouts whose Git did not list their changed files in time (`#firstSeenModifiedOrUntracked`,
   * `#firstSeenInWorktrees`), each with the sources the walk saw first there, by path.
   */
  readonly lateListings: Map<string, ReadonlyMap<string, Source>>;
  /**
   * Each file observed that has another name (a hard link): a write through a name outside the session folder is told
   * by no change notice of it, so a pass of noticed paths reads these too (`SessionNotices`). Absent: not noted, as in
   * a walk of another worktree.
   */
  readonly linked?: LinkedFiles;
}
function emptyScan(): SourceScan {
  return {
    sources: new Map(), failedRoots: new Set(), errors: [], unread: new Map(), firstSeen: new Map(), checkouts: new Set(), unmerged: new Map(),
    lateListings: new Map(),
  };
}
/** What first-sight texts are taken against (`takeFirstSeen`): the sources as a walk saw them, and the texts taken so far. */
interface FirstSightTake {
  readonly sources: ReadonlyMap<string, Source>;
  readonly firstSeen: SourceScan["firstSeen"];
}
/**
 * Where a text `CodeRuleBridge` keeps came from: an edit the session made, text Git wrote that neither the index nor
 * `HEAD` holds, another writer's change in the session folder, or a walk's first sight of a source Git may not hold,
 * which is no change of the session's.
 */
type TextOrigin = "edit" | "git" | "other-writer" | "first-sight";
/** Whether the evaluator holds a text of that origin as the session's: what it last audited of the source. */
const HELD_BY_EVALUATOR: Readonly<Record<TextOrigin, boolean>> = { edit: true, git: true, "other-writer": false, "first-sight": false };
/**
 * What a traversal reads against: the folder its paths are relative to, when the session opened (a file stamped since
 * has its text kept), and whether it was called off.
 */
type WalkScope = Pick<SourceDiscovery, "root" | "startedAt" | "cancelled">;
/** One traversal of the workspace: what it compares against, when it started, and what it has found so far. */
interface SourceWalk {
  readonly discovery: WalkScope;
  /** The checkout that owns the `.git` entry at a path the walk names (`SourceScan.checkouts`); undefined for none. */
  readonly checkoutOf: (path: string) => string | undefined;
  readonly observedAt: number;
  readonly previousSources: ReadonlyMap<string, ObservedSource>;
  readonly captureChanges: boolean;
  /**
   * Whether a shell command of the session runs, or ended since the walk began (`ToolCallWindows.commandSince`); the
   * other worktrees' walks ask nothing.
   */
  readonly commandRuns?: () => boolean;
  /**
   * Whether the walk leaves a file it finds changed to a shell command, asked before it reads the file: the session
   * folder's walk asks its pass's (`WalkStart.commandSince`); the other worktrees' walks leave nothing.
   */
  readonly leftToCommand: LeftToCommand;
  /**
   * Where a source the walk has no observation of is a baseline, as the walk began: the subtrees the last walk could not
   * read (`firstSightIsBaseline`). What a walk keeps no text of under them is what `#discoveredEdit` then takes as one.
   */
  readonly baselineRoots: ReadonlySet<string>;
  /** The buffers the walk reads files into: one per read it runs at once, not one per file. */
  readonly buffers: WalkReadBuffers;
  readonly scan: SourceScan;
  readonly stack: string[];
  /** Where the walk starts: a folder reached again from another is not walked twice. */
  readonly roots: ReadonlySet<string>;
  /**
   * The common Git folder (physical) of the checkout the walk starts in, read at the first ask: a linked worktree of the
   * same repository below the start is a checkout of its own, which the walk leaves out (`linkedWorktreeOf`).
   */
  readonly gitCommon: () => Promise<string | undefined>;
  /** The root's `.git` entry, from the listing the walk already reads. */
  readonly rootGitEntry?: (entry: Dirent | undefined) => void;
  /** What the walk asks of each file and folder it finds: the auditor's `walkView` for this walk, or the auditor. */
  readonly view: WalkView;
  /**
   * Whether the record holds the EPERM gap of a path (`#holdsRefusal`), or for another worktree's walk the record of every
   * session it serves (`WorktreeScan.held`): a refusal there is a gap, and is not looked at again.
   */
  readonly held: (path: string) => boolean;
  /**
   * The refusals the walk met (`noteRefusal`): the first `MAX_LOOKED_AGAIN` in path order, those an earlier walk withdrew
   * last (`judgeRefusals`), are looked at once its other paths are done.
   */
  refusals?: Refusal[];
  /**
   * The refusals earlier walks of this folder looked at again and found no denial, that each walk since met and had no
   * room to look at: the session folder's walks' (`SourceDiscovery.withdrawn`), or for another worktree the reads of it
   * through any session (`WorktreeScan.withdrawn`). The walk looks at them after the others (`judgeRefusals`) and keeps
   * this up to date.
   */
  readonly withdrawn: Set<string>;
  /** For another worktree's read, Git's listing for the sessions it shows the worktree first (`WorktreeScan.firstListing`). */
  readonly firstListing?: FirstListing | undefined;
  /** For another worktree's read, the walk's room for the text it keeps (`WorktreeScan.textRoom`). */
  readonly textRoom?: TextRoom | undefined;
}
/** What a walk of `SourceDiscovery` compares its scan with, all read before it started. */
interface WalkStart {
  /** The session folder's walk, else the walk of the other worktrees. */
  readonly inSession: boolean;
  /** The number of the session folder's pass (`SourceDiscovery.passes`); none for the walk of the other worktrees. */
  readonly pass?: number;
  /** The session folder's first walk: what it finds is a baseline. */
  readonly baseline: boolean;
  readonly checkpoint: DiscoveryCheckpoint;
  /** `WorktreeDiscovery.roots` as the walk started. */
  readonly worktrees: ReadonlySet<string>;
  /** `WorktreeDiscovery.listed` as the walk of the other worktrees began (`walkHeld`); none for the session folder's. */
  readonly listed?: ReadonlyMap<string, symbol>;
  readonly previous: ReadonlyMap<string, ObservedSource>;
  readonly versions: ReadonlyMap<string, number>;
  readonly heads: ReadonlyMap<string, string>;
  readonly unmerged: ReadonlyMap<string, ReadonlyMap<string, string>>;
  /**
   * In a take of the other worktrees' walk, by checkout (physical), what its Git listed when the walk first showed the
   * session that checkout's worktree (`takeFirstSightListings`): the files that held what `HEAD` held as the walk began,
   * and those that may differ.
   */
  readonly listedAtFirstSight?: ReadonlyMap<string, HeadListing>;
  /**
   * In a take of the other worktrees' walk, the worktrees (session-relative) whose read left files to the next walk for
   * room (`WorktreeFindings.partial`): the take ends no first sight of one (`firstSightsEnded`), and keeps no `HEAD` or
   * unmerged entries of its checkouts (`heldWhole`), so each part is judged as one reading of the whole worktree would be.
   */
  readonly partial?: ReadonlySet<string>;
  /**
   * `ToolCallWindows.ends` as the walk started: a command that ended since may have been writing what the walk read
   * (`ToolCallWindows.commandSince`).
   */
  readonly callsEnded: number;
  /**
   * When the earliest shell command running as the look began started (`ToolCallWindows.commandSince`), decided then,
   * before the look reads any source: every reader of the look leaves to it each source it may be writing whatever a
   * read finds (`leftToCommand`), and the look's apply leaves the same, and what a command begun later may be writing
   * (`commandSinceApplied`). Undefined for none, and on a baseline pass, whose reads keep their own rule (`stampOfRead`).
   */
  readonly commandSince: number | undefined;
  /** Filesystem-clock reading taken as the walk started. */
  readonly observedAt: number;
  /** The session folder's paths this pass read, when it read only those change notices named (`SessionNotices`). */
  readonly noticed?: ReadonlyMap<string, NoticedRead>;
  /**
   * The auditor's view the session folder's walk asked of what it found (`SourceWalk.view`), made as it starts, which
   * groups the walk's paths by checkout too (`#byOwningCheckout`). None for the walk of the other worktrees, which one
   * session's view reads for every session watching them (`#scanWorktree`).
   */
  readonly view?: WalkView | undefined;
}
/** A worktree whose walk a session takes: its root (physical), its path as the session names it, and what the walk found. */
interface TakenWorktree {
  readonly root: string;
  readonly worktree: string;
  readonly findings: WorktreeFindings;
  readonly scan: SourceScan;
}
/** A change Git wrote (`#gitVerdicts`), or another writer's, with how its text is kept: as Git's or another writer's, or not at all. */
interface GitWrite {
  readonly edit: CodeRuleEdit;
  readonly keptAs: "git" | "other-writer" | undefined;
}
/**
 * A walk's changes as Git's verdicts sort them (`#separateGitWrites`): those Git did not write, for the repository's
 * claims to attribute; those Git wrote; and the digest each uncaptured change had before.
 */
interface SortedWrites {
  readonly unwritten: CodeRuleEdit[];
  readonly byGit: GitWrite[];
  readonly uncaptured: Map<string, string>;
}
/**
 * Sorts one checkout's changes by Git's verdicts: one Git did not write stays to be attributed (`unwritten`), with the
 * text Git's move proves it was changed from when there is one; one Git wrote goes to `byGit`.
 */
function sortByVerdicts(group: readonly CodeRuleEdit[], verdicts: ReadonlyMap<string, GitVerdict>, sorted: SortedWrites): void {
  for (const edit of group) {
    const verdict = verdicts.get(edit.path);
    if (verdict === undefined) sorted.unwritten.push(edit);
    else if (verdict.previousText === undefined) sorted.byGit.push({ edit, keptAs: verdict.keptAs });
    else {
      sorted.uncaptured.delete(edit.path);
      sorted.unwritten.push({ ...withoutUncaptured(edit), previousText: verdict.previousText });
    }
  }
}
/** What a change was made from, as an audit measures it: its text before, or why that is unknown. */
type MadeFrom = Pick<CodeRuleEdit, "previousText" | "previousReadError">;
function reportBase(edit: MadeFrom): MadeFrom {
  return {
    ...(edit.previousText === undefined ? {} : { previousText: edit.previousText }),
    ...(edit.previousReadError === undefined ? {} : { previousReadError: edit.previousReadError }),
  };
}
/** `edit` made from `base`, where one is known. */
function withBase(edit: CodeRuleEdit, base: MadeFrom | undefined): CodeRuleEdit {
  if (base === undefined) return edit;
  const { previousText: _text, previousReadError: _error, ...rest } = edit;
  return { ...rest, ...base };
}
/** The changes a walk audits in one session's evaluator alike: each attributed to the same agents (`#handWalkEdits`). */
interface HandedAudit {
  readonly edits: CodeRuleEdit[];
  readonly attributed: AuditAttributed;
  /** `log` for a change no agent claims, which steers no one; the session's own mode otherwise. */
  readonly mode: AuditMode | undefined;
  /** The session's revision once audited: a tie's other claimants take the change from that audit. */
  revision: number | undefined;
  /** By path (relative to the reader's folder), what the audit measured each change from, once it began. */
  preimages?: ReadonlyMap<string, MadeFrom>;
}
/** A change another evaluator audits, to a file a session reads or holds the text of; `unclaimed` when no agent made it. */
interface RefreshedEdit {
  readonly edit: CodeRuleEdit;
  readonly unclaimed: boolean;
}
/** What a walk hands one session (`#handWalkEdits`), its paths relative to the reader's folder. */
interface HandedShare {
  /** By the agents they are attributed to: the changes this session's evaluator audits. */
  readonly audits: Map<string, HandedAudit>;
  /** A tie's changes another claimant's evaluator audits (`by`), which this session takes as its own. */
  readonly adopted: Array<{ readonly edit: CodeRuleEdit; readonly by: string; readonly audit: HandedAudit }>;
  /** Changes another evaluator audits, to a file this session reads or holds the text of (`#refreshHanded`). */
  readonly refreshed: RefreshedEdit[];
  /** Changes claimed by agents whose sessions no reader holds, those no agent claims at a worktree's first read, and Git's (`#sortUnownedWrite`). */
  readonly unowned: GitWrite[];
}
/**
 * A change no agent claims, to a file agents wrote (docs/attribution-registry.md, C18): each of `to` hears of it as a
 * note once the file is quiet, its digest still `digest` at the first pass of the reader's folder begun after the note
 * was made (`afterPass`, the passes begun by then), whichever walk found the change.
 */
interface QuietNote {
  readonly digest: string | undefined;
  readonly afterPass: number;
  readonly to: readonly AgentRef[];
}
/** The readers of every checkout a live session works in (`CheckoutReaders`), each the sessions reading one folder share. */
export type SessionReaders = CheckoutReaders<SourceDiscovery, CodeRuleBridge>;
/**
 * A session an audit's steer speaks for that no reader holds (`CodeRuleBridge.steerTied`): the steer's files
 * (absolute), and the session's agents it is for (undefined for the session's own agent).
 */
export interface UnheldClaimant {
  readonly files: readonly string[];
  readonly agents: readonly (string | undefined)[];
}
/**
 * What the Git of `checkout` lists as modified or untracked: as the walk listed it, else listed now; undefined when it
 * ran past its time limit.
 */
async function listedChanges(discovery: SourceDiscovery, findings: WorktreeFindings, checkout: string): Promise<readonly string[] | undefined> {
  return findings.listed.has(checkout)
    ? findings.listed.get(checkout)
    : await discovery.git.run(signal => gitModifiedOrUntrackedPaths(checkout, { signal }));
}
/**
 * Each walk answers for what it covers: a path a tool wrote elsewhere is never observed missing here. A worktree that
 * came or went while a walk ran is not the session walk's, and the worktree walk answers only for the worktrees Git
 * listed for the whole walk (`walkHeld`).
 */
function walkAnswersFor(discovery: SourceDiscovery, walk: WalkStart, path: string): boolean {
  const walked = rootHolding(walk.worktrees, path);
  if (!walk.inSession) return walked !== undefined && walkHeld(discovery, walk, walked);
  return walked === undefined && !underBaselineRoot(discovery.worktrees.roots, path) && path !== ".." && !path.startsWith("../");
}
/** What a pass of noticed paths reads (`SessionNotices.begin`). */
type NoticedReads = Extract<SessionReads, { readonly whole: false }>;
/** The paths a walk weighs: each it or the walk before found, or only those a pass of noticed paths read. */
function walkedPaths(walk: WalkStart, current: ReadonlyMap<string, Source>): Iterable<string> {
  return walk.noticed?.keys() ?? new Set([...walk.previous.keys(), ...current.keys()]);
}
/**
 * Whether a pass reads the whole session folder whatever its notices say: when a turn's or a final checkpoint's end
 * asked (`wholeAsked`), which so finds within the turn a write no notice told of; and until a walk finished with
 * nothing it could not read or check, which only a whole walk reads again; and after a first walk a shell command of
 * the session ran through (`commandDuringPass`), which may have kept a file's earlier view without naming it. A
 * command's result reads whole too once the last whole walk began more than `WORKTREE_FULL_WALK_MS` ago
 * (`SessionNotices`), so in a long turn such a write is found at the first command result past that, read when the
 * result arrives: no timer runs for it.
 */
function readsWholeFolder(discovery: SourceDiscovery, wholeAsked: boolean): boolean {
  if (wholeAsked || !discovery.baselineComplete || discovery.commandDuringPass) return true;
  return discovery.gaps.length > 0 || discovery.baselineRoots.size > 0;
}

/**
 * Asks for one more pass after a baseline walk, unless one is asked for already: it reconciles changes to
 * already-observed files made during the initial traversal, as whole as the baseline was asked to be (`wholeAsked`).
 */
function passAfterBaseline(discovery: SourceDiscovery, walk: WalkStart, checkpoint: DiscoveryCheckpoint, wholeAsked: boolean): void {
  if (!walk.baseline || discovery.requested !== undefined) return;
  discovery.requested = checkpoint;
  discovery.wholeAsked = wholeAsked;
}
/**
 * When the earliest shell command a look leaves sources to as it is applied began: the earlier of the one its readers
 * left sources to as it began (`WalkStart.commandSince`), even once the windows hold nothing of it (they keep the last
 * `MAX_FINISHED_CALLS` calls that ended, and it may have ended since), and of the earliest the windows hold now. That
 * one may have begun during the look, or before it in a session that joined the folder since (`ToolCallWindows.takeFrom`).
 */
function commandSinceApplied(discovery: SourceDiscovery, walk: WalkStart): number | undefined {
  const now = discovery.toolCalls.commandSince(walk.callsEnded);
  if (walk.commandSince === undefined || now === undefined) return walk.commandSince ?? now;
  return Math.min(walk.commandSince, now);
}
/**
 * The paths a pass left to the pass after because a shell command of the session that began by `commandSince` ran
 * through it (`#toolChanges`): each the session saw before whose stamp the command may have written, gone ones
 * included. The pass took their notices, so the pass after reads them again by name (`SessionNotices.readAgain`), and
 * the writer's own result checks them without a walk of the whole folder.
 */
function leftToCommands(walk: WalkStart, scan: SourceScan, commandSince: number | undefined): string[] {
  if (commandSince === undefined) return [];
  const left = leftToCommand(commandSince);
  return [...walkedPaths(walk, scan.sources)].filter(path => left(walk.previous.get(path), scan.sources.get(path)));
}
/**
 * `unread` with each of `noticed` as a pass of those paths found it (`found`); the rest as the last walk found them. A
 * path the pass read is taken out, so one the last walk left unread for its size and the pass found readable or gone is
 * no longer listed.
 */
export function unreadAfter(unread: SourceDiscovery["unread"], noticed: ReadonlyMap<string, unknown>, found: SourceScan["unread"]): SourceDiscovery["unread"] {
  const after = new Map([...unread].filter(([path]) => !noticed.has(path)));
  for (const [path, entry] of found) after.set(path, entry);
  return after;
}
/**
 * The digest a changed source was observed with before, when the walk found it changed and could not read what it was;
 * none for a source the walk takes as a baseline (`baselinePath`), which has no earlier observation to trust.
 */
function uncapturedDigest(edit: CodeRuleEdit, before: ObservedSource | undefined, baselinePath: boolean): string | undefined {
  if (baselinePath || edit.previousReadError === undefined || edit.generatedText === undefined) return undefined;
  return before?.digest;
}
/** A first observation made after the session started may hold its shell writes, and is not a trustworthy preimage. */
function changedSinceStart(discovery: Pick<SourceDiscovery, "startedAt">, after: Source | undefined): boolean {
  return after !== undefined && stampedSince(after, discovery.startedAt);
}
/** A linked worktree's `.git` is a file, and no more a source than the folder would be. */
function neverWalked(entry: Dirent): boolean {
  return entry.isSymbolicLink() || entry.name === ".git" || (entry.isDirectory() && IGNORED_DIRECTORIES.has(entry.name));
}
/**
 * A stamp only proves a file unchanged when it is older than the observation it is compared with:
 * a same-size rewrite within the same filesystem-clock tick leaves the stamp identical (git's racy-index rule).
 */
function staleStamp(previous: ObservedSource | undefined, stamp: string, modifiedAt: number): boolean {
  return previous?.stamp === stamp && previous.observedAt !== undefined && modifiedAt < previous.observedAt;
}

function sameSource(left: ObservedSource | undefined, right: Source | undefined): boolean {
  return left?.digest === right?.digest && left?.readError === right?.readError;
}
function emptyResponse(revision: number): CodeRuleResponse {
  return { revision, disposition: "continue", violations: [], failures: [] };
}
/** The session folder's walk is running after a boundary stopped waiting for it. */
function sessionWalkAbandoned(discovery: SourceDiscovery): boolean {
  return discovery.idle !== undefined && discovery.pendingReported;
}
/** A worktree walk a boundary asked for has yet to be taken, and there are worktrees for it to check. */
function worktreeWalkAbandoned(discovery: SourceDiscovery): boolean {
  return discovery.worktrees.watch?.pending() === true && discovery.worktrees.roots.size > 0;
}
/** Each of `unread` this session has not yet reported at its stamp, now marked reported. */
function newlyUnread(discovery: SourceDiscovery, unread: SourceDiscovery["unread"]): WalkGap[] {
  const gaps: WalkGap[] = [];
  for (const [path, { stamp, readError }] of unread) {
    if (discovery.reported.get(path) === stamp) continue;
    discovery.reported.set(path, stamp);
    gaps.push({ path, reason: readError });
  }
  return gaps;
}
/** Each of `unread` as a gap. */
function unreadGaps(unread: SourceDiscovery["unread"]): WalkGap[] {
  return [...unread].map(([path, { readError }]) => ({ path, reason: readError }));
}
/** The texts of `SourceDiscovery.late` for the boundary's `checkpoint` answer, each put there once. */
function newlyLate(discovery: SourceDiscovery): string[] {
  const errors = [...discovery.late];
  discovery.late.clear();
  return errors;
}
/**
 * What a boundary's `checkpoint` answer holds of a checkout whose Git did not list its changed files in time, first and
 * after the listing asked again; and after a listing asked again that failed. The daemon does not read that answer.
 */
const LATE_LISTING = "Git did not list the checkout's changed files in time";
const KEPT_NO_FIRST_SIGHT = "a shell edit to a file changed there before the session is checked against Git's text of it, or whole";
const LATE_AGAIN = `${LATE_LISTING} again: ${KEPT_NO_FIRST_SIGHT}`;
const FAILED_AGAIN = `Git could not list the checkout's changed files when asked again: ${KEPT_NO_FIRST_SIGHT}`;
function lateListing(discovery: SourceDiscovery, checkout: string, message: string): string {
  return `${sessionPath(discovery.root, checkout) || "."}: ${message}`;
}
/**
 * A timer that calls `resolve` after `ms`, or none when `ms` is not finite: such a wait (`discoveryWaitMs: Infinity`) ends
 * only with what it waits for, where Node would fire a timer past 2^31 - 1 ms after 1 ms.
 */
function waitTimer(ms: number, resolve: () => void): NodeJS.Timeout | undefined {
  return Number.isFinite(ms) ? setTimeout(resolve, ms) : undefined;
}
/** Resolves once `answered` has settled or `ms` have passed, whichever comes first. */
function settledOrAfter(answered: Promise<unknown>, ms: number): Promise<void> {
  return new Promise(resolve => {
    const timer = setTimeout(resolve, ms);
    const settle = (): void => {
      clearTimeout(timer);
      resolve();
    };
    answered.then(settle, settle);
  });
}
/** Slots for tasks that run at once: how many are free, and the tasks waiting for one, in the order they asked. */
interface Slots {
  free: number;
  readonly waiting: Array<() => void>;
}
/** Resolves once a slot of `slots` is the caller's: at once while one is free, else when one is handed on to it. */
function slotTaken(slots: Slots): Promise<void> {
  if (slots.free === 0) return new Promise(resolve => { slots.waiting.push(resolve); });
  slots.free -= 1;
  return Promise.resolve();
}
/** Hands the caller's slot in `slots` on to the task that has waited longest, or frees it. */
function slotHandedOn(slots: Slots): void {
  const next = slots.waiting.shift();
  if (next === undefined) slots.free += 1;
  else next();
}
/** The sources `scan` found at `paths`, by path. */
function sourcesAt(scan: SourceScan, paths: readonly string[]): Map<string, Source> {
  const sources = new Map<string, Source>();
  for (const path of paths) {
    const source = scan.sources.get(path);
    if (source !== undefined) sources.set(path, source);
  }
  return sources;
}
/**
 * `gaps` in path order: walks list their gaps in the order their reads finish, which differs from walk to walk. Gaps of one
 * path keep the order they were found in.
 */
function byPath(gaps: WalkGap[]): WalkGap[] {
  return gaps.sort((left, right) => compareDeterministicStrings(left.path ?? "", right.path ?? ""));
}
/**
 * Every place the last walks of the session folder and of the other worktrees could not check, each file too large to
 * read among them, and each worktree marked unchecked, in path order: what the record takes (`#tellGaps`), at
 * every checkpoint until it holds it.
 */
function walkGaps(discovery: SourceDiscovery): WalkGap[] {
  return byPath([...discovery.gaps, ...worktreeGaps(discovery), ...unreadGaps(discovery.unread), ...unreadGaps(discovery.worktrees.unread)]);
}
/** The places the other worktrees' walks could not check: those the last walk met, and each worktree marked unchecked. */
function worktreeGaps(discovery: SourceDiscovery): WalkGap[] {
  return [...discovery.worktrees.gaps, ...discovery.worktrees.unchecked.values()];
}
/**
 * What a checkpoint says the walks could not check (`discoveryGap`): `walkGaps`, but each file too large to read
 * only at the first checkpoint that meets it at its stamp (`newlyUnread`).
 */
function saidGaps(discovery: SourceDiscovery): WalkGap[] {
  const gaps = [...discovery.gaps, ...worktreeGaps(discovery)];
  for (const unread of [discovery.unread, discovery.worktrees.unread]) gaps.push(...newlyUnread(discovery, unread));
  return byPath(gaps);
}
/**
 * A checkpoint's `source-incomplete` text: `gaps` (`saidGaps`) joined, then each text of `SourceDiscovery.late`
 * (`newlyLate`), which is said and not recorded; else whether the session folder's walk is still to finish.
 */
function discoveryGap(discovery: SourceDiscovery, gaps: readonly WalkGap[]): string | undefined {
  const said = [...gaps.map(gap => (gap.path === undefined ? gap.reason : `${gap.path}: ${gap.reason}`)), ...newlyLate(discovery)];
  if (said.length > 0) return said.join("; ");
  if (!discovery.baselineComplete) return "Initial source discovery is still pending";
  return discovery.idle === undefined ? undefined : "Source reconciliation is still pending";
}
/**
 * What the session folder's path `path` (at `absolute`) is now, for a pass of noticed paths: "gone" when the whole walk
 * would not find it; undefined when only a whole walk reads it: a folder now, a path that cannot be looked at, or a file
 * a change notice named (`how`: "stamp-and-spelling") spelled otherwise than the folder holds it, as a volume that
 * ignores case finds `m.py` as `M.py`, and Windows a file by its short name; the whole walk finds such a file under its
 * own name. A linked file no notice named is spelled as a walk found it, which its stamp alone answers ("stamp").
 */
async function noticedEntry(absolute: string, path: string, how: NoticedRead): Promise<FoundEntry | "gone" | undefined> {
  const info = await lookAt(absolute).catch(goneOrUnknown);
  if (info === "gone" || info === undefined) return info;
  if (info.isDirectory()) return undefined;
  return how === "stamp" ? info : await asSpelled(absolute, path, info);
}
/** `info`, unless it is of a file the folder holds under another spelling than `path` (`spelledAsHeld`). */
async function asSpelled(absolute: string, path: string, info: FoundEntry): Promise<FoundEntry | undefined> {
  return !info.isFile() || (await spelledAsHeld(absolute, path)) ? info : undefined;
}
function goneOrUnknown(error: unknown): "gone" | undefined {
  return vanished(error) ? "gone" : undefined;
}
/** Whether the session folder's file `path` (at `absolute`) is spelled as its folders hold it: `realpath` gives each name as held. */
async function spelledAsHeld(absolute: string, path: string): Promise<boolean> {
  const held = await realpath(absolute).catch(() => undefined);
  return held !== undefined && held.endsWith(sep + path.split("/").join(sep));
}
/**
 * The most gaps one bridge tells `onDiscoveryGaps` of. Past it, one more gap says the walks could not check more than that
 * (`UNTOLD_GAPS`): a tree of unreadable files records a bounded number of rows.
 */
export const MAX_TOLD_GAPS = 1_000;
/**
 * The most gaps one checkpoint tells, in path order; later checkpoints tell the next ones. Writing 1,000 rows held a
 * turn end 90 to 160 ms past main's on Windows; 100 hold it a few.
 */
export const MAX_TOLD_AT_ONCE = 100;
const UNTOLD_GAPS = `The walks could not check more than ${MAX_TOLD_GAPS} places; the rest are not recorded`;
/**
 * What tells one gap from another (`DiscoveryGap.key`): its path (`""` for a walk that failed whole) and its reason's
 * kind, the code that opens a filesystem error's text (`EACCES: permission denied, opendir '…'`) or Rerail's own
 * (`UNCHECKED_FIRST_READ: Files changed here…`), else the reason whole, as for a file too large to read.
 */
function gapKey(path: string | undefined, kind: string): string {
  return JSON.stringify([path ?? "", kind]);
}
function reasonKind(reason: string): string {
  return /^([A-Z][A-Z0-9_]*): /u.exec(reason)?.[1] ?? reason;
}
/** The key of the gap past `MAX_TOLD_GAPS` (`UNTOLD_GAPS`): once the record holds it, it holds all it will. */
const UNTOLD_KEY = gapKey(undefined, UNTOLD_GAPS);
/** `gap` as the bridge tells it (`gapKey`). */
function toldGap(boundary: DiscoveryGap["boundary"], { path, reason }: WalkGap): DiscoveryGap {
  return { boundary, ...(path === undefined ? {} : { path }), reason, key: gapKey(path, reasonKind(reason)) };
}
function untoldGaps(boundary: DiscoveryGap["boundary"]): DiscoveryGap {
  return { boundary, reason: UNTOLD_GAPS, key: UNTOLD_KEY, more: true };
}
function hasErrorCode(error: unknown, code: string): boolean {
  return error instanceof Error && "code" in error && error.code === code;
}
/** One lookup at walk admission. A refusal to look at the folder does not prove it is gone. */
function worktreeFolder(checkout: string): "present" | "gone" | "unavailable" {
  try {
    return statSync(checkout).isDirectory() ? "present" : "gone";
  } catch (error) {
    return vanished(error) ? "gone" : "unavailable";
  }
}

/**
 * A path a folder's listing named that was gone when the walk examined it: nothing is left there to check, so it is no
 * gap, as a read finds a file gone (`#failedSourceRead`). It may have moved where the walk did not look, so the walk gave
 * up on it (`gaveUpOn`). A path the walk starts at stays a gap when it cannot be read.
 */
function goneWhenExamined(walk: SourceWalk, absolute: string, error: unknown): boolean {
  return vanished(error) && !walk.roots.has(absolute);
}
/**
 * The most refusals one walk looks at again, as many as a checkpoint records (`MAX_TOLD_AT_ONCE`), the first in path order,
 * those an earlier walk withdrew last (`judgeRefusals`): the rest are said and left to later walks to look at, so a tree of
 * 10,000 denied files costs a walk at most that many looks more, and the record keeps the same places on every system.
 */
const MAX_LOOKED_AGAIN = MAX_TOLD_AT_ONCE;
/** The path an error names, when it names one. */
function refusedPath(error: unknown): string | undefined {
  const path: unknown = error instanceof Error && "path" in error ? error.path : undefined;
  return typeof path === "string" ? path : undefined;
}
/**
 * Keeps the walk's failure of `absolute` (`#recordObservationFailure`) to look at again once its other paths are done
 * (`judgeRefusals`) when it refused with EPERM, as Windows refuses a path whose delete is pending and one the user is
 * denied. Not a path the walk starts at that refused itself, which stays a gap, nor one held a gap (`SourceWalk.held`).
 */
function noteRefusal(walk: SourceWalk, absolute: string, error: unknown, before: EntryId | undefined): void {
  if (!hasErrorCode(error, "EPERM")) return;
  const refused = refusedPath(error) ?? absolute;
  const path = walkPath(walk, absolute);
  if (startRefused(walk, absolute, refused) || walk.held(path || ".")) return;
  (walk.refusals ??= []).push(refusalOf(path, absolute, refused, before));
}
/** A path the walk starts at refused it itself, not a child its listing asked about. */
function startRefused(walk: SourceWalk, absolute: string, refused: string): boolean {
  return refused === absolute && walk.roots.has(absolute);
}
/** What the walk's lstat found (`before`) names `absolute`: it tells whether `refused` is still that entry only when it is `absolute`. */
function refusalOf(path: string, absolute: string, refused: string, before: EntryId | undefined): Refusal {
  const examined = refused === absolute;
  return { path, refused, examined, ...(examined && before !== undefined ? { before } : {}) };
}
/**
 * What a look at `refusal.refused` finds, reading nothing of it: gone, or going (its delete pending); there as the walk
 * found it, a denial; or another entry (a path removed and made again). Its attributes (`access`) tell a denial from a
 * delete: on Windows 11 they are refused with EPERM while a delete of the path is pending, one that is not POSIX or whose
 * deleting handle is still open, and given for a path the user is denied to anyone who may list its folder, as the walk
 * did to find it. Its lstat answers in both cases, and the error's code is EPERM in both.
 */
async function lookedAgain({ refused, before }: Refusal): Promise<LookedAgain> {
  const attributes = await access(refused).then(() => undefined, (error: unknown) => ({ error }));
  if (attributes !== undefined) return withoutAttributes(attributes.error);
  return before === undefined ? "there" : await sameEntryNow(refused, before);
}
/** What a look whose attributes were refused finds: gone, going, else there (as Linux refuses a path beneath a folder it may not search). */
function withoutAttributes(error: unknown): LookedAgain {
  if (vanished(error)) return "gone";
  return deletePending(error) ? "going" : "there";
}
/**
 * Windows refuses the attributes of a path whose delete is pending with EPERM (its STATUS_DELETE_PENDING reaches Node as
 * EPERM), where it gives those of a path the user is denied. Linux and macOS never answer an existence check (`access`
 * with F_OK) with EPERM. Windows also refuses with EPERM a path beneath a folder the user is denied, which a walk meets
 * only when the folder is denied between its listing and the look: that folder is the gap at the next walk.
 */
function deletePending(error: unknown): boolean {
  return hasErrorCode(error, "EPERM");
}
/** What an lstat of `path` finds against what the walk's lstat found (`before`). */
async function sameEntryNow(path: string, before: EntryId): Promise<LookedAgain> {
  const now = await lstat(path, { bigint: true }).then(info => ({ info }), (error: unknown) => ({ error }));
  if ("error" in now) return vanished(now.error) ? "gone" : "there";
  return sameEntry(before, now.info) ? "there" : "changed";
}
function sameEntry(before: EntryId, now: EntryId): boolean {
  return before.dev === now.dev && before.ino === now.ino;
}
/** An entry's device and file ids whole, as `lstat` with `bigint` gives them. */
type EntryId = Pick<BigIntStats, "dev" | "ino">;
const NS_PER_S = 1_000_000_000n;
/**
 * What a walk's lstat, or the stat of a file a tool's read opened, found: the numbers its readers take, each as a stat
 * without `bigint` gives it, so its stamp (`fileStamp`) is the same, and its ids whole (`exact`). An NTFS file id passes
 * 2^53, where a number holds only some of the values, so two files' ids can give one number: only the ids whole tell a
 * file removed and made again from the one found (`sameEntry`).
 */
class FoundEntry {
  readonly exact: BigIntStats;
  readonly dev: number;
  readonly ino: number;
  readonly nlink: number;
  readonly size: number;
  readonly mtimeMs: number;
  readonly ctimeMs: number;
  constructor(exact: BigIntStats) {
    this.exact = exact;
    this.dev = unsignedOf(exact.dev);
    this.ino = unsignedOf(exact.ino);
    this.nlink = unsignedOf(exact.nlink);
    this.size = unsignedOf(exact.size);
    this.mtimeMs = msOf(exact.mtimeNs);
    this.ctimeMs = msOf(exact.ctimeNs);
  }
  isFile(): boolean {
    return this.exact.isFile();
  }
  isDirectory(): boolean {
    return this.exact.isDirectory();
  }
  isSymbolicLink(): boolean {
    return this.exact.isSymbolicLink();
  }
}
/**
 * A field of a `bigint` stat as a stat without `bigint` gives it. Node fills the one from signed 64-bit numbers and the
 * other from unsigned ones, so an id past 2^63, as an NTFS file id whose sequence number passes 32,767, is negative in
 * the one and positive in the other.
 */
function unsignedOf(value: bigint): number {
  return Number(BigInt.asUintN(64, value));
}
/** What a walk's lstat finds at `absolute`. */
async function lookAt(absolute: string): Promise<FoundEntry> {
  return new FoundEntry(await lstat(absolute, { bigint: true }));
}
/**
 * A time in nanoseconds in milliseconds as `lstat` without `bigint` gives it: its whole seconds' milliseconds plus the
 * nanoseconds past them, from 0 to 999,999,999 for a time before 1970 too.
 */
function msOf(ns: bigint): number {
  const past = ((ns % NS_PER_S) + NS_PER_S) % NS_PER_S;
  return Number((ns - past) / NS_PER_S) * 1_000 + Number(past) / 1e6;
}
/**
 * Looks again at the first `MAX_LOOKED_AGAIN` refusals of `walk` (`noteRefusal`) in path order, those an earlier walk
 * withdrew last (`SourceWalk.withdrawn`), at once: no listing is made and no path walked again. One there is a denial,
 * and its failure a gap; any other is no gap (`withdrawn`), and a path examined that is gone is absent from the walk
 * (`absentAfterAll`). One whose delete is pending keeps what the walk held of it until a walk finds it gone, as a read
 * that fails does. The rest are said but not recorded at this walk (`Judged.unconfirmed`). So files whose deletes stay
 * pending fill the looks of one walk, not of every walk: a denial no earlier walk withdrew, past N of them, is recorded
 * by the walk numbered (N + 1) / `MAX_LOOKED_AGAIN` rounded up, the second for 101 of them. A walk that met no refusal
 * keeps none of those an earlier walk withdrew (`keepWithdrawn`).
 */
async function judgeRefusals(walk: SourceWalk): Promise<Judged> {
  const judged: Judged = { withdrawn: new Set(), unconfirmed: new Set() };
  const { refusals } = walk;
  if (walk.discovery.cancelled) return judged;
  if (refusals === undefined) {
    walk.withdrawn.clear();
    return judged;
  }
  const withdrawnBefore = ({ path }: Refusal): number => Number(walk.withdrawn.has(path));
  refusals.sort((left, right) => withdrawnBefore(left) - withdrawnBefore(right) || compareDeterministicStrings(left.path, right.path));
  for (const { path } of refusals.splice(MAX_LOOKED_AGAIN)) judged.unconfirmed.add(path);
  const looks = await Promise.all(refusals.map(lookedAgain));
  refusals.forEach((refusal, index) => notDenied(walk, judged, refusal, looks[index]));
  keepWithdrawn(walk.withdrawn, judged);
  return judged;
}
/** Keeps of `withdrawn` the refusals this walk met and had no room to look at, and adds those it withdrew. */
function keepWithdrawn(withdrawn: Set<string>, { withdrawn: now, unconfirmed }: Judged): void {
  for (const path of withdrawn) if (!unconfirmed.has(path)) withdrawn.delete(path);
  for (const path of now) withdrawn.add(path);
}
/** What `judgeRefusals` found of a walk's refusals, by the failure's path (`ScanError.path`). */
interface Judged {
  /** The failures a look again found no denial: no gap. */
  readonly withdrawn: Set<string>;
  /** The failures whose EPERM the walk had no room to look at again: said, not recorded (`ScanError.unrecorded`). */
  readonly unconfirmed: Set<string>;
}
function notDenied(walk: SourceWalk, judged: Judged, { path, examined }: Refusal, looked: LookedAgain | undefined): void {
  if (looked === "there") return;
  judged.withdrawn.add(path);
  if (looked === "gone" && examined) absentAfterAll(walk, path);
}
/**
 * Takes back the walk's failure of `path`, which was gone when looked at again: a file's read error, or a folder's
 * (`failFolder`) and what it set for each source seen in it before, which then reads as deleted, as when the walk's
 * lstat finds it gone. It costs what the failure did. As for a path gone when examined, the walk gave up on it.
 */
function absentAfterAll(walk: SourceWalk, path: string): void {
  const { scan } = walk;
  gaveUpOn(scan);
  scan.sources.delete(path);
  if (!scan.failedRoots.delete(path)) return;
  const gone = new Set([path]);
  for (const sourcePath of walk.previousSources.keys()) if (underBaselineRoot(gone, sourcePath)) scan.sources.delete(sourcePath);
}
/**
 * Settles the walk's errors by what its refusals' judgement found: none for a failure a look again found no denial
 * (`withdrawn`), and those whose EPERM it had no room to look at again marked unrecorded (`unconfirmed`).
 */
function settleRefusals(scan: SourceScan, { withdrawn, unconfirmed }: Judged): void {
  const kept = scan.errors.filter(error => !withdrawn.has(error.path));
  scan.errors.splice(0, scan.errors.length, ...kept.map((error): ScanError => (unconfirmed.has(error.path) ? { ...error, unrecorded: true } : error)));
}
/** A walk's errors as its places, in path order, each named as the session folder names it (`.` for the folder itself). */
function scanGaps(errors: readonly ScanError[]): WalkGap[] {
  return byPath(errors.map(({ path, readError, unrecorded }): WalkGap => ({ path: path || ".", reason: readError, ...(unrecorded ? { unrecorded } : {}) })));
}
/**
 * Whether a listed name may be the `.git` entry a lookup of its folder finds. Compared in upper case: Windows and macOS
 * find `.GIT` as `.git`, and elsewhere such a name costs a lookup that finds none.
 */
function mayBeGitEntry(name: string): boolean {
  return name.toUpperCase() === ".GIT";
}

/**
 * Every entry of `listing`, the folder `folder`'s, read whole, the walk's view told whether one may be its `.git`
 * (`WalkView.folderListed`) before the walk asks about any; none once the walk is cancelled.
 */
async function wholeListing(walk: SourceWalk, folder: string, listing: AsyncIterable<Dirent>): Promise<Dirent[]> {
  const entries: Dirent[] = [];
  for await (const entry of listing) {
    if (walk.discovery.cancelled) return [];
    entries.push(entry);
  }
  const git = entries.find(entry => mayBeGitEntry(entry.name));
  walk.view.folderListed?.(folder, git !== undefined);
  if (folder === "") walk.rootGitEntry?.(git);
  return entries;
}

/**
 * Whether the folder at `absolute`, listed as `entries`, is the top folder of a linked worktree of the repository whose
 * common Git folder `common` gives: its `.git` names a Git folder whose `commondir` names that common Git folder, as Git
 * reads them ({@link linkedWorktreeCommon}). A repository's own Git folder and a submodule's have no `commondir`, which
 * one read settles, and another repository's worktree names another common Git folder: each is walked as before.
 */
export async function linkedWorktreeOf(absolute: string, entries: readonly Dirent[], common: () => Promise<string | undefined>): Promise<boolean> {
  const listed = entries.find(entry => entry.name === ".git");
  if (listed === undefined) return false;
  const linked = await linkedWorktreeCommon(absolute, listedKind(listed));
  return linked !== undefined && linked === await common();
}

/** `read`, run at the first call and kept for the calls after. */
function once<T>(read: () => Promise<T>): () => Promise<T> {
  let kept: Promise<T> | undefined;
  return () => (kept ??= read());
}

/**
 * The physical common Git folder of the checkout at `top`, the one `git rev-parse --git-common-dir` names
 * ({@link checkoutGitFolders}); undefined where Git finds no repository there. Uses the root listing's entry type when
 * the walk has already read it.
 */
export async function gitCommonFolder(top: string, listed?: Dirent): Promise<string | undefined> {
  // A case variant in the listing may be a different entry on a case-sensitive volume.
  const found = await checkoutGitFolders(top, listed?.name === ".git" ? listedKind(listed) : undefined);
  return typeof found === "object" ? found.common : undefined;
}

/**
 * Whether Git ignores the folder `child` a listing named. One removed as the walk asks (its owner's lookup `vanished`) is
 * left to its own examination, which finds it gone (`goneWhenExamined`): it never fails the folder that listed it.
 */
function ignoredFolder(walk: SourceWalk, child: string): boolean {
  try {
    return walk.view.ignoresPath?.(walkPath(walk, child), true) === true;
  } catch (error) {
    if (vanished(error)) return false;
    throw error;
  }
}
/** Whether `checkout` is still a Git checkout: its `.git` entry is there. A look that fails otherwise says nothing of it. */
async function stillACheckout(checkout: string): Promise<boolean> {
  try {
    await lstat(join(checkout, ".git"));
    return true;
  } catch (error) {
    return !hasErrorCode(error, "ENOENT") && !hasErrorCode(error, "ENOTDIR");
  }
}
function sha256(data: string | Buffer): string {
  return createHash("sha256").update(data).digest("hex");
}
/** Whether `path`, an absolute path, is `folder` or lies below it. */
function withinFolder(folder: string, path: string): boolean {
  return path === folder || path.startsWith(`${folder}${sep}`);
}
/** The nearest folder above `path` that exists: where a placement of a path a call names, maybe not made yet, starts. */
async function existingFolderAbove(path: string): Promise<string> {
  let folder = dirname(path);
  while (dirname(folder) !== folder && !(await access(folder).then(() => true, () => false))) folder = dirname(folder);
  return folder;
}
/** `edit` without the reason its preimage was unknown, once one is known. */
function withoutUncaptured({ previousReadError: _uncaptured, ...rest }: CodeRuleEdit): CodeRuleEdit {
  return rest;
}
/** Recording what a boundary found is best-effort: a record that throws is logged, and the boundary goes on. Whether it recorded. */
function reportBestEffort(report: () => void): boolean {
  try {
    report();
    return true;
  } catch (error) {
    process.stderr.write(`rerail: policy execution recording failed: ${errorMessage(error)}\n`);
    return false;
  }
}
/**
 * Whether the session folder's walk first sees `path` already written since the session started, on the filesystem's
 * clock: it may be the session's own write, so it is no baseline. A worktree's first walk never says so, since
 * `git worktree add` writes every file as the worktree appears; nor does a file that cannot be read.
 */
async function writtenThisSession(discovery: SourceDiscovery, walk: WalkStart, path: string): Promise<boolean> {
  if (!walk.inSession) return false;
  try {
    const info = await lstat(resolve(discovery.root, path));
    return Math.max(info.mtimeMs, info.ctimeMs) >= discovery.startedAt;
  } catch {
    return false;
  }
}
/** When the file at `absolute` was last written, on the filesystem's clock, as a walk reads its stamp; undefined when it cannot be read. */
async function writtenAt(absolute: string): Promise<number | undefined> {
  const info = await lstat(absolute).catch(() => undefined);
  return info === undefined ? undefined : Math.max(info.mtimeMs, info.ctimeMs);
}
/** The stamp of the nearest folder under `root` that holds, or held, `path`, on the filesystem's clock; undefined only when `root` itself cannot be read. */
async function folderStamp(root: string, path: string): Promise<number | undefined> {
  for (let folder = dirname(path); ; folder = dirname(folder)) {
    try {
      const info = await lstat(resolve(root, folder));
      return Math.max(info.mtimeMs, info.ctimeMs);
    } catch {
      if (folder === dirname(folder)) return undefined;
    }
  }
}
function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
/**
 * Whether the other worktrees' walk finds the files of the checkout at `root`: it is one of them, or lies inside one (a
 * submodule there, or a repository of its own). Told as `walkAnswersFor` tells a file's walk, by its path from the
 * session folder: a worktree around the session folder does not take the session's checkout, nor one inside its folder.
 */
function inWorktrees(discovery: SourceDiscovery, root: string): boolean {
  return withinRoots(discovery.worktrees.roots, sessionPath(discovery.root, root));
}
/** Whether `path` is one of `roots` or lies below one. */
function withinRoots(roots: ReadonlySet<string>, path: string): boolean {
  return roots.has(path) || underBaselineRoot(roots, path);
}
/** Lets go of the `HEAD` and unmerged entries the walks kept of each checkout that is, or lies inside, one of `worktrees`. */
function forgetSnapshots(discovery: SourceDiscovery, worktrees: ReadonlySet<string>): void {
  for (const snapshots of [discovery.heads, discovery.lookHeads, discovery.unmerged]) {
    for (const root of [...snapshots.keys()]) if (withinRoots(worktrees, sessionPath(discovery.root, root))) snapshots.delete(root);
  }
}
/**
 * Whether `walk` keeps what it read of the Git of the checkout at `root` as what the next walk is judged from. The
 * session folder's walk keeps all it read. The walk of the other worktrees keeps only what it read of a checkout in one
 * of its worktrees that the session walked for the whole walk and that it read whole (`heldWhole`).
 */
function walkKeeps(discovery: SourceDiscovery, walk: WalkStart, root: string): boolean {
  if (walk.inSession) return true;
  const worktree = walkedWorktree(discovery, walk, root);
  return worktree !== undefined && heldWhole(discovery, walk, worktree);
}
/** The worktree of the walk of the other worktrees `walk` (session-relative) that is, or holds, the checkout at `root`. */
function walkedWorktree(discovery: SourceDiscovery, walk: WalkStart, root: string): string | undefined {
  const path = sessionPath(discovery.root, root);
  return walk.worktrees.has(path) ? path : rootHolding(walk.worktrees, path);
}
/**
 * Whether `walk`, a part of a look in parts, read the checkout at `root` in a worktree it left files of to the next walk
 * (`WalkStart.partial`) and that the session walked for the whole walk (`walkHeld`).
 */
function partOfLook(discovery: SourceDiscovery, walk: WalkStart, root: string): boolean {
  const worktree = walk.inSession ? undefined : walkedWorktree(discovery, walk, root);
  return worktree !== undefined && walk.partial?.has(worktree) === true && walkHeld(discovery, walk, worktree);
}
/**
 * `walkHeld`, for a worktree whose read left no file to the next walk (`WalkStart.partial`): the later parts are judged
 * from the `HEAD` and unmerged entries the first was, as one reading of the whole worktree would judge them. A part's
 * reading that kept them would read `HEAD` as unmoved in the next, and take a file a command wrote and committed, which
 * holds `HEAD`'s blob, for Git's.
 */
function heldWhole(discovery: SourceDiscovery, walk: WalkStart, worktree: string): boolean {
  return walk.partial?.has(worktree) !== true && walkHeld(discovery, walk, worktree);
}
/** The worktrees whose first sight the take of `walk` ends: each the session walked for the whole walk, read whole (`WalkStart.partial`). */
function firstSightsEnded(walk: WalkStart, gone: ReadonlySet<string>): string[] {
  return [...walk.worktrees].filter(worktree => !gone.has(worktree) && walk.partial?.has(worktree) !== true);
}
/** The worktrees of `found` (each physical) whose read left files to the next walk (`WorktreeFindings.partial`), as `root`'s session names them. */
function partialWorktrees(root: string, found: ReadonlyMap<string, WorktreeFindings>): Set<string> {
  return new Set([...found].filter(([, findings]) => findings.partial === true).map(([worktree]) => sessionPath(root, worktree)));
}
/**
 * Whether the session walked `worktree`, one of the worktrees `walk` of the other worktrees read, for the whole walk: it
 * holds the mark it held of it as the walk began (`WorktreeDiscovery.listed`). One the session stopped walking
 * meanwhile, even for a while, was let go of (`#forgetWorktrees`), and one it walks again at its path is new to it.
 */
function walkHeld(discovery: SourceDiscovery, walk: WalkStart, worktree: string): boolean {
  return discovery.worktrees.listed.get(worktree) === walk.listed?.get(worktree);
}
/** The worktrees `walk` of the other worktrees read that the session did not walk for the whole walk (`walkHeld`). */
function walkLost(discovery: SourceDiscovery, walk: WalkStart): Set<string> {
  return new Set([...walk.worktrees].filter(worktree => !walk.inSession && !walkHeld(discovery, walk, worktree)));
}
/** Keeps the `HEAD` and unmerged entries a walk read, those it keeps (`walkKeeps`), as what the next walk is judged from. */
function keepWalkedGit(discovery: SourceDiscovery, walk: WalkStart, scan: SourceScan): void {
  const keeps = (root: string): boolean => walkKeeps(discovery, walk, root);
  keepEach(discovery.heads, walk.heads, keeps);
  keepEach(discovery.unmerged, walk.unmerged, keeps);
  // Kept after the audit: a checkout this walk was the first to pass is judged as one no walk has read (`stoppedByEntries`).
  keepEach(discovery.unmerged, scan.unmerged, root => keeps(root) && !discovery.unmerged.has(root));
  keepLookHeads(discovery, walk);
}
/**
 * Keeps the `HEAD` the first part of a look in parts read of each checkout it read in part (`partOfLook`), which the
 * later parts are judged by (`GitBlobs.firstPart`), and lets go of it once a walk of the other worktrees keeps the
 * checkout's `HEAD` (`walkKeeps`), whether or not Git said what `HEAD` was then.
 */
function keepLookHeads(discovery: SourceDiscovery, walk: WalkStart): void {
  for (const root of [...discovery.lookHeads.keys()]) if (endsLook(discovery, walk, root)) discovery.lookHeads.delete(root);
  for (const [root, head] of walk.heads) if (partOfLook(discovery, walk, root)) discovery.lookHeads.set(root, discovery.lookHeads.get(root) ?? head);
}
/** Whether `walk` is one of the other worktrees that keeps what it read of the checkout at `root` (`walkKeeps`). */
function endsLook(discovery: SourceDiscovery, walk: WalkStart, root: string): boolean {
  return !walk.inSession && walkKeeps(discovery, walk, root);
}
/** Puts into `into` each entry of `from` whose root `keep` takes. */
function keepEach<T>(into: Map<string, T>, from: ReadonlyMap<string, T>, keep: (root: string) => boolean): void {
  for (const [root, value] of from) if (keep(root)) into.set(root, value);
}
/**
 * Whether `path` lies below one of `roots` (`""` holds every path). Each folder above `path` is looked up in `roots`, so
 * a walk that asks this of every file costs the depth of the file, not the number of the repository's worktrees.
 */
function underBaselineRoot(roots: ReadonlySet<string>, path: string): boolean {
  if (roots.size === 0) return false;
  if (roots.has("")) return true;
  for (let slash = path.indexOf("/"); slash >= 0; slash = path.indexOf("/", slash + 1)) {
    if (roots.has(path.slice(0, slash))) return true;
  }
  return false;
}
/**
 * Whether the session folder's own walk covers `path`: inside the folder, and in none of the other `worktrees`. A path
 * that leads out of the folder is told apart by its first segment, before any worktree is looked up.
 */
function inSessionFolder(worktrees: ReadonlySet<string>, path: string): boolean {
  return path !== ".." && !path.startsWith("../") && !underBaselineRoot(worktrees, path);
}
/** `absolute` relative to the walk's root (the session folder), `/`-separated, as the auditor names paths. */
function sessionPath(root: string, absolute: string): string {
  return relative(root, absolute).split(sep).join("/");
}
/**
 * `sessionPath` of a path `walk` reached: the walk joins each name a listing gives to the path of its folder, from its
 * root, so the part after the root and a separator is the path, and no `relative` resolves both paths again for each
 * file. A path that does not start so (none the walk builds) is worked out by `sessionPath`.
 */
function walkPath(walk: SourceWalk, absolute: string): string {
  const { root } = walk.discovery;
  if (absolute === root) return "";
  const prefix = root.endsWith(sep) ? root : `${root}${sep}`;
  if (!absolute.startsWith(prefix)) return sessionPath(root, absolute);
  const below = absolute.slice(prefix.length);
  return ownString(sep === "/" ? below : below.replaceAll(sep, "/"));
}
/** Copy the text without keeping the backing string of a V8 slice. A separator replacement with no matches does not copy. */
function ownString(text: string): string {
  return [text.slice(0, 1), text.slice(1)].join("");
}
/** `configuredPath` (as a tool names it) relative to the session folder `root`, `/`-separated; undefined for the folder itself or another drive. */
function sessionRelativePath(root: string, configuredPath: string): string | undefined {
  const path = sessionPath(root, isAbsolute(configuredPath) ? configuredPath : resolve(root, configuredPath));
  return path === "" || isAbsolute(path) ? undefined : path;
}
/**
 * Each of `paths` as the walks of the session folder `root` (a real path) name it. A host may name a file through a
 * link above the checkout (`/tmp/…` for `/private/tmp/…`): a path outside `root` is named through the real path of its
 * topmost linked folder. A link below that, such as one inside a checkout, stays as the tool named it, as a path in
 * `root` does.
 */
async function throughLinks(root: string, paths: readonly string[]): Promise<string[]> {
  return await Promise.all(paths.map(async path => {
    if (!isAbsolute(path) || !sessionPath(root, path).startsWith("..")) return path;
    const parts = path.split(sep);
    for (let count = 2; count < parts.length; count++) {
      const folder = parts.slice(0, count).join(sep);
      const real = await realpath(folder).catch(() => undefined);
      if (real === undefined) return path;
      if (real !== folder) return join(real, ...parts.slice(count));
    }
    return path;
  }));
}
/** Why an edit of a source changed while the session's first walk was still to take it is read over its whole file. */
const CHANGED_IN_INITIAL_DISCOVERY = "Source changed during initial discovery without a captured preimage";
function uncapturedPreimage(baselinePath: boolean, before: ObservedSource | undefined): Pick<CodeRuleEdit, "previousReadError"> {
  if (baselinePath) return { previousReadError: CHANGED_IN_INITIAL_DISCOVERY };
  if (before === undefined) return {};
  return { previousReadError: "Source changed outside a tool with a captured preimage" };
}
/**
 * The edit a walk found of `path`, now `after`: its text, or its read error, which fails the edit's audit. A file too
 * large to read gives none: the walk's unread place stands for it (`recordReadError`), so a generated file past the
 * limit fails no audit of every rule.
 */
function uncapturedEdit(
  path: string,
  after: Source,
  preimage: Pick<CodeRuleEdit, "previousReadError">,
): CodeRuleEdit | undefined {
  if (after.readError === OVERSIZE_ERROR) return undefined;
  if (after.readError !== undefined) return { path, language: after.language, ...preimage, readError: after.readError };
  if (after.text !== undefined) return { path, language: after.language, ...preimage, generatedText: after.text };
  return undefined;
}
/** Puts in `scan.firstSeen` each of `sources` still holding the digest the scan observed; the bytes it took. */
function takeFirstSeen(scan: FirstSightTake, sources: ReadonlyArray<Source | undefined>): number {
  let bytes = 0;
  for (const source of sources) {
    const digest = source === undefined ? undefined : scan.sources.get(source.path)?.digest;
    if (source?.text === undefined || digest === undefined || source.digest !== digest) continue;
    scan.firstSeen.set(source.path, { text: source.text, digest });
    bytes += Buffer.byteLength(source.text);
  }
  return bytes;
}

/**
 * The digests `uncaptured` holds for `edits`. A walk's map also holds those of the changes it took for Git's, or dropped
 * with a worktree being removed (`#separateGitWrites`): no edit needs their preimages, so no Git is read for them.
 */
function batchDigests(edits: readonly CodeRuleEdit[], uncaptured: ReadonlyMap<string, string>): Map<string, string> {
  const digests = new Map<string, string>();
  for (const { path } of edits) {
    const digest = uncaptured.get(path);
    if (digest !== undefined) digests.set(path, digest);
  }
  return digests;
}

/**
 * Puts in `recovered` each of `paths` (owned by `checkout`) whose Git index or `HEAD` blob has the digest `uncaptured`
 * names for it.
 */
async function recoverFromGit(
  discovery: SourceDiscovery,
  checkout: string,
  paths: readonly string[],
  uncaptured: ReadonlyMap<string, string>,
  recovered: Map<string, string>,
): Promise<void> {
  const named = paths.map(path => {
    const inCheckout = sessionPath(checkout, resolve(discovery.root, path));
    return { path, inCheckout, revisions: [`:./${inCheckout}`, `HEAD:./${inCheckout}`] };
  });
  const crlf = await discovery.git.run(signal => readGitCrlfPaths(checkout, named.map(({ inCheckout }) => inCheckout), { signal }));
  let from = 0;
  const take = (blobs: ReadonlyMap<string, Buffer>, answered: number): void => {
    for (const { path, inCheckout, revisions } of named.slice(from, answered)) {
      const digest = uncaptured.get(path);
      for (const revision of revisions) {
        const blob = blobs.get(revision);
        const form = heldAs(blob, digest, crlf.get(inCheckout));
        if (blob === undefined || form === undefined) continue;
        // Keep only the matching text, with the line breaks the file had before the edit.
        recovered.set(path, textAs(blob, form));
        break;
      }
    }
    from = answered;
  };
  const revisions = named.map(file => file.revisions);
  await discovery.git.run(signal => readGitBlobGroups(checkout, revisions, take, { ...GIT_BLOB_LIMITS, signal }));
}

/**
 * A text edit as an Edit tool call asks for it, and each edit of a MultiEdit call: `oldString` replaced by `newString`
 * once, or at every place it is with `replaceAll`.
 */
export interface TextEdit {
  readonly oldString: string;
  readonly newString: string;
  readonly replaceAll: boolean;
}

/**
 * The text edits a tool call's input asks for, in the order they are made: an Edit's one (`old_string`, `new_string`,
 * `replace_all`) or a MultiEdit's `edits`. Undefined when it asks for none, as a Write does, or a field is not of its kind.
 */
export function inputTextEdits(input: unknown): readonly TextEdit[] | undefined {
  if (!isRecord(input)) return undefined;
  const items: readonly unknown[] = Array.isArray(input.edits) ? input.edits : [input];
  const edits = items.map(textEditOf);
  return edits.length > 0 && edits.every(isTextEdit) ? edits : undefined;
}

/**
 * The text `edits` were made on, from the text they left: each one undone, the last first, by putting its old string
 * back where its new string is, then checked by making them again on it as the tool makes them, which must give back
 * `text`. Undefined where the place is not known exactly (a new string that is empty, or one the text holds other than
 * once, or not at all for an edit made at every place, as a later edit or another writer changed it there), or where the
 * tool could not have made the edits on the text undoing gives (an empty old string, which creates a file, or one that
 * text holds other than once). In a text with CRLF line breaks the edits' lines are matched with CRLF, as an editor
 * that keeps a file's line breaks writes them.
 */
export function undoTextEdits(text: string, edits: readonly TextEdit[]): string | undefined {
  const matched = text.includes("\r\n") ? edits.map(withCrlf) : edits;
  const undone = matched.reduceRight<string | undefined>((current, edit) => (current === undefined ? undefined : undoTextEdit(current, edit)), text);
  if (undone === undefined) return undefined;
  const redone = matched.reduce<string | undefined>((current, edit) => (current === undefined ? undefined : madeOnce(current, edit)), undone);
  return redone === text ? undone : undefined;
}

function undoTextEdit(text: string, edit: TextEdit): string | undefined {
  return replacedOnce(text, edit.newString, edit.oldString, edit.replaceAll);
}

/** `edit` made on `text` as the tool makes it: its old string replaced once, where the text holds it once, or at every place. */
function madeOnce(text: string, edit: TextEdit): string | undefined {
  return replacedOnce(text, edit.oldString, edit.newString, edit.replaceAll);
}

/** `text` with `from` replaced by `to` where it holds `from` exactly once, or at every place it holds it with `everywhere`. */
function replacedOnce(text: string, from: string, to: string, everywhere: boolean): string | undefined {
  const at = text.indexOf(from);
  if (from === "" || at < 0) return undefined;
  if (everywhere) return text.split(from).join(to);
  if (text.includes(from, at + 1)) return undefined;
  return text.slice(0, at) + to + text.slice(at + from.length);
}

function withCrlf(edit: TextEdit): TextEdit {
  return { ...edit, oldString: crlf(edit.oldString), newString: crlf(edit.newString) };
}

function crlf(text: string): string {
  return text.replace(/\r?\n/gu, "\r\n");
}

function textEditOf(value: unknown): TextEdit | undefined {
  if (!isRecord(value)) return undefined;
  const { old_string: oldString, new_string: newString, replace_all: replaceAll = false } = value;
  if (typeof oldString !== "string" || typeof newString !== "string" || typeof replaceAll !== "boolean") return undefined;
  return { oldString, newString, replaceAll };
}

function isTextEdit(edit: TextEdit | undefined): edit is TextEdit {
  return edit !== undefined;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

/**
 * What `begin` and `finish` check of a call at the call's own result, given what it does (`CallEffect`): an edit
 * names the files it writes, whose text `begin` captures (`edit`), and a command's result reconciles the workspace
 * (`command`). Any other call only opens a window (`unwatchedCall` opens the same one), and what it wrote is the next
 * walk's (undefined).
 */
export function checkAtResult(effect: CallEffect): "edit" | "command" | undefined {
  if (writtenFiles(effect).length > 0) return "edit";
  return effect.kind === "command" ? "command" : undefined;
}

/**
 * How long a turn checkpoint or a command result waits for its pass of the session folder's walk before answering with
 * what it has. The work goes on, and what it finds is audited and delivered at a later boundary; waiting longer would
 * hold the session's event lane past the host's per-event timeout. A command result's pass reads only the paths the
 * folder's change notices named (`SessionNotices`) and ends well inside this; a pass of the whole folder (the first, a
 * turn's end, the first result more than ten minutes after the last whole walk began, one the notices cannot vouch
 * for) in a large checkout, or a read on a disk that stalls, can reach it. A reopened session's first event waits as
 * long at most for the texts its suspension held (`heldTextsRead`).
 */
export const BOUNDARY_DISCOVERY_WAIT_MS = 10_000;

/**
 * A boundary answered while a source walk was still running: its shell writes are checked later, or never for `close`,
 * which a worktree walk still due also makes pending.
 */
export type DiscoveryPendingBoundary = "turn" | "final" | "command" | "close";

/**
 * One place the walks a checkpoint answered after could not fully check: a folder or file the last walk of the session
 * folder or of the other worktrees could not read, a file too large to read, or another worktree whose first
 * read found a change no rule checked (`WorktreeDiscovery.unchecked`), where shell writes went unchecked. The
 * checkpoint's `source-incomplete` failure joins each as `path: reason`.
 */
export interface DiscoveryGap {
  readonly boundary: Extract<CodeRuleCheckpoint, "turn" | "final">;
  /** The place as the session folder names it (`src/locked`, `.` for the folder, `../other/src` in another worktree); absent when the walk failed whole. */
  readonly path?: string;
  /** Why, as the walk was told: `EACCES: permission denied, opendir '…'`, `Source exceeds 1000000 byte policy limit`. */
  readonly reason: string;
  /**
   * What tells this gap from another, whatever walk met it and in whatever order: its path and its reason's kind (the
   * error code, else the reason). The same key is the same gap, though its reason's text may differ (`opendir`, `open`).
   */
  readonly key: string;
  /**
   * The one gap past `MAX_TOLD_GAPS`: no place, it says the walks met more places than the session's record takes, and
   * none of them is told.
   */
  readonly more?: true;
}

/** A place the session's record holds (`recordedDiscoveryGaps`): its path and why, as `onDiscoveryGaps` was told them. */
export interface RecordedDiscoveryGap {
  readonly path?: string | undefined;
  readonly reason: string;
}

/**
 * A finished tool edit of a file no rule checked because Git ignores it (`CodeRuleAuditor.ignoredEdit`): the file as
 * the session folder names it, and the pattern that ignores it, with its file (as `shownIgnoreFile` names one) and line.
 */
export type IgnoredEdit = Omit<IgnoredEditMatch, "source"> & { path: string; source?: string };

/** Captures only changed source snapshots; the startup snapshot is discovery state, never evaluator input. */
export class CodeRuleBridge {
  readonly #cwd: string;
  /**
   * The top folder of the checkout the session works in (`readerRoot`), whose reader it reads through: the paths the
   * bridge keeps are relative to it. Its folder by default.
   */
  readonly #readerRoot: string;
  /** The session's folder below `#readerRoot`, which turns the bridge's paths into the session's (`FolderPaths`). */
  readonly #folderPaths = new FolderPaths();
  /** The session's folder (physical), as its workspace opened; within `#readerRoot`. */
  #folder: string | undefined;
  /** The session's auditor, which names files as the session does. */
  readonly #ownAuditor: CodeRuleAuditor;
  /** `#ownAuditor` asked with the bridge's paths (`folderAuditor`), for a session opened in a folder inside its checkout. */
  readonly #folderAuditor: CodeRuleAuditor;
  readonly #onRevision: ((sessionId: string, revision: number, paths: readonly string[]) => void) | undefined;
  readonly #observations: SourceObservationCache | undefined;
  readonly #pending = new Map<string, PendingEdit>();
  /** Finished edits kept rewindable by their tool call, from `finish` until `release`. */
  readonly #rewindable = new Map<string, RewindableEdit>();
  /** Command tool calls whose results must reconcile shell writes. */
  readonly #commands = new Set<string>();
  /**
   * Until the session joins its folder's reader: what it observed of the sources it held before its runtime suspended
   * it (`#holdResumed`), which a reader it opens starts from. Once it reads, the reader's tree (`SourceDiscovery.observed`).
   */
  #detached: { readonly observed: Map<string, ObservedSource>; readonly view: WorktreeView } = { observed: new Map(), view: new WorktreeView() };
  /** The readers of every checkout a live session works in (`readers`), else this session's own. */
  readonly #readers: SessionReaders;
  /** The reader of the session folder this session shares, while its workspace is open. */
  #reader: CheckoutReader<SourceDiscovery, CodeRuleBridge> | undefined;
  /** Names the session's calls in its reader's `ToolCallWindows`, which the sessions sharing the reader write together. */
  readonly #callPrefix = `${randomBytes(6).toString("hex")}\0`;
  /**
   * For each path (session-relative) the session took as its own from a tie another session's evaluator audited
   * (`#adoptHanded`): that audit's session and revision, and the session's own revision of it, which a steer that audit
   * sends the session goes at (`steerTied`).
   */
  readonly #adopted = new Map<string, { readonly session: string; readonly revision: number; readonly own: number }>();
  /** Hands the session a steer a tie's audit in another session's evaluator found for it (`steerTied`). */
  readonly #onTiedSteer: ((content: string, metadata: SteerMetadata) => Promise<unknown>) | undefined;
  /** Tells the session's agent of a change no agent made to a file it wrote, once the file is quiet (`onChangedFile`). */
  readonly #onChangedFile: ((path: string, agentId: string | undefined) => void) | undefined;
  /** The walk of the other worktrees this session shares with others (`worktreeWalks`), else its own, made on first use. */
  #worktreeWalks: WorktreeWalks | (() => WorktreeWalks) | undefined;
  readonly #sessionWatch: (() => TreeWatch | undefined) | undefined;
  /** The calls of every agent of the repository (`claims`), else this session's own, made on first use. */
  #claims: RepositoryClaims | (() => RepositoryClaims) | undefined;
  /** The checkouts the session works in (`checkouts`): its calls register them, and its walk of other checkouts reads them. */
  readonly #checkouts: SessionCheckouts;
  // checkout removal: #forgetPrunedReturns keeps a temporary absence distinct from Git pruning.
  readonly #releasedCheckouts = new Map<string, symbol>();
  /** Places a folder a call reaches outside the session's checkouts before its checkout is looked up (`placeReached`). */
  readonly #placeReached: ((folder: string) => Promise<unknown>) | undefined;
  /** The agents programs declared wrote a file (`declaredWriters`): by absolute path and stamp. */
  readonly #declaredWriters: ((path: string, stamp: number) => readonly AgentRef[]) | undefined;
  /** The agent that started the session (`AdapterSession.dispatchedBy`), for the repository's claims. */
  readonly #dispatchedBy: AgentRef | undefined;
  /** The subagent each call still open was made by (undefined for the session's own agent), until it finishes. */
  readonly #callAgents = new Map<string, string | undefined>();
  /** The claims of the repository owning a checkout (`claimsOfCheckout`), where a call that reaches it is recorded too. */
  readonly #claimsOfCheckout: ((checkout: string) => RepositoryClaims | undefined) | undefined;
  /** For each call still open, the other repositories' claims it is recorded in too (`#claimElsewhere`). */
  readonly #elsewhereCalls = new Map<string, readonly RepositoryClaims[]>();
  /** Every other repository's claims a call of the session was recorded in: its interrupts and its release reach them. */
  readonly #elsewhere = new Set<RepositoryClaims>();
  /** The calls begun before the session was known, with how each ended, until `openWorkspace` names it (`#beginClaim`). */
  readonly #earlyCalls = new Map<string, { readonly at: number; readonly call: ClaimingCall; readonly agentId: string | undefined; end: { at: number; outcome: CallOutcome } | undefined }>();
  /**
   * For each path (session-relative), the agents the latest audit of its change speaks for (`agentsOf`): the session's
   * own, and for a tie its evaluator audited, every claimant's, each steered by that audit (`tiedWith`).
   */
  readonly #agentsOfPath = new Map<string, readonly AgentRef[]>();
  /** The commands the session left running in the background (`CallEffect` `background`), until `backgroundEnded`. */
  readonly #background = new Set<string>();
  /**
   * The commits of the stashes the session's calls applied (`git stash pop`, `git stash apply`), read as each call began,
   * before it dropped the entry: what a file then holds from one is the stash's, not the agent's (`#restoredFromBranches`).
   * The newest `MAX_APPLIED_STASHES`.
   */
  readonly #appliedStashes: string[] = [];
  /**
   * The text each source this session changed was last seen with: the preimage of its next change made without one
   * captured, once its digest proves it (`#recoverPreimages`). The baseline is not kept, but for a source a walk first
   * sees with text Git may not hold (`#keepFirstSeenTexts`), which no other preimage could give; that text is no change
   * of the session's (`first-sight`), and takes at most `FIRST_SIGHT_TEXT_BYTES`. At most `MAX_SESSION_TEXT_BYTES` of
   * them are kept, the least recently changed evicted first: an evicted source falls back to Git.
   */
  readonly #texts = new Map<string, { text: string; bytes: number; origin: TextOrigin }>();
  #textBytes = 0;
  /**
   * The sources the evaluator held as the session's before its runtime suspended it (`SessionWalkResume.held`), whose
   * text the session's new evaluator never saw: the first walk compares each with what was observed of it then, though
   * that walk is a baseline, and a change another writer makes to one is recorded as it was before the suspension, until
   * the source's text is next kept or dropped. Their text, where it is unchanged, is kept too (`#restoreHeldTexts`).
   * Also holds the names an auditor without `forgetCheckout` still holds after the bridge releases a checkout.
   */
  // checkout removal: #clearHeldNames drops relative source names when the evaluator lets go.
  readonly #heldNames = new Set<string>();
  /** Where the first `openWorkspace` goes on from, for a session its runtime suspended; taken once. */
  #resume: SessionWalkResume | undefined;
  /** The calls the session's ledger held open as it opened, which the first `openWorkspace` claims (`#claimHeldCalls`). */
  #heldCalls: readonly HeldCall[];
  /** Settles once the first `openWorkspace` has read back the held sources' text (`#restoreHeldTexts`), or found none to. */
  readonly #heldTexts = Promise.withResolvers<void>();
  /** The calls the runtime answered while the evaluator opened (`unwatchedCall`), until the workspace opens and takes them. */
  #unwatched = new ToolCallWindows();
  #lastResponse = emptyResponse(0);
  #sessionId: string | undefined;
  /**
   * The session its calls are claimed for in the repository's claims before `openWorkspace` names it (`sessionId`):
   * undefined where the bridge was not told, or once it has closed, and its calls made before an open then wait for it
   * (`#earlyCalls`).
   */
  #claimant: string | undefined;
  #revision = 0;
  #queue: Promise<void> = Promise.resolve();
  /** Calls on this session's lane, including the one running. */
  #queued = 0;
  #discovery: SourceDiscovery | undefined;
  /** The reader state a `close` is leaving, so a second `close` meanwhile does nothing. */
  #closing: SourceDiscovery | undefined;
  readonly #discoveryWaitMs: number;
  readonly #onDiscoveryPending: ((boundary: DiscoveryPendingBoundary) => void) | undefined;
  readonly #onDiscoveryGaps: ((gaps: readonly DiscoveryGap[]) => void) | undefined;
  readonly #recordedDiscoveryGaps: ((sessionId: string, limit: number) => Iterable<RecordedDiscoveryGap>) | undefined;
  /**
   * The key of each gap the session's record holds: those it held as the workspace opened (`recordedDiscoveryGaps`), and
   * each told to `onDiscoveryGaps` since, once the call returned (`#tellGaps`).
   */
  readonly #toldGaps = new Set<string>();
  readonly #onIgnoredEdit: ((edit: IgnoredEdit) => void) | undefined;
  readonly #onIgnoreRulesChanged: ((change: IgnoreRulesChange) => void) | undefined;
  /**
   * The session's ignore rule files, read as it opens while `onIgnoreRulesChanged` is told of their changes. The open
   * never waits for them; the session's first tool call does, so what they hold before it runs is the baseline.
   */
  #ignoreRules: Promise<IgnoreRuleFiles | undefined> = Promise.resolve(undefined);
  /** The `.gitignore` files walks found new, changed or gone since the last look at the ignore rules, session-relative. */
  readonly #walkedIgnoreChanges = new Set<string>();
  readonly #worktreeWalkGapMs: number | undefined;
  /** The most of `#texts` first-sight text may take (`FIRST_SIGHT_TEXT_BYTES`), and how much it takes now. */
  readonly #firstSightTextBytes: number;
  #firstSightBytes = 0;
  /** The most `#texts` may take (`MAX_SESSION_TEXT_BYTES`). */
  readonly #sessionTextBytes: number;
  /** `eventTime` of the bridge's options. */
  readonly #eventTime: (() => number | undefined) | undefined;
  /** Rerail's own state the session's runtime keeps (`rerailState`), as given. */
  readonly #rerailStateGiven: readonly string[];
  /** `#rerailStateGiven` physical, as walks name what they find; read as the workspace opens. */
  #rerailState: readonly string[] = [];

  /** The auditor, asked with the bridge's paths: the session's own where it opened at the top of its reader's folder. */
  get #auditor(): CodeRuleAuditor {
    return this.#folderPaths.same ? this.#ownAuditor : this.#folderAuditor;
  }

  /** The reader's tree of what was last observed (`SourceDiscovery.observed`); the session's own until it reads. */
  get #observed(): Map<string, ObservedSource> {
    return (this.#discovery ?? this.#detached).observed;
  }

  /** The reader's view of the other worktrees (`SourceDiscovery.view`); the session's own until it reads. */
  get #worktreeView(): WorktreeView {
    return (this.#discovery ?? this.#detached).view;
  }

  constructor(
    cwd: string,
    auditor: CodeRuleAuditor,
    options: {
      onRevision?(sessionId: string, revision: number, paths: readonly string[]): void;
      observations?: SourceObservationCache;
      /**
       * How long a boundary waits for a source walk; `BOUNDARY_DISCOVERY_WAIT_MS` by default. `Infinity` waits for the
       * walk however long it takes.
       */
      discoveryWaitMs?: number;
      /** Told when a boundary answers, or the bridge closes, while a source walk is still running. */
      onDiscoveryPending?(boundary: DiscoveryPendingBoundary): void;
      /**
       * Told of the gaps of the walks (`DiscoveryGap`) a checkpoint answers with that the session's record does not hold,
       * each once per key, at most `MAX_TOLD_GAPS` of them in the session and `MAX_TOLD_AT_ONCE` a checkpoint, in one
       * call, so they can be written together; a call that throws is made again at the next checkpoint. A walk still to
       * finish is `onDiscoveryPending`'s.
       */
      onDiscoveryGaps?(gaps: readonly DiscoveryGap[]): void;
      /**
       * The first `limit` gaps the record of `sessionId` holds, as `onDiscoveryGaps` was told them, read as the workspace
       * opens: the session's bound and its once per place hold across a reopened session and a daemon restart. Without
       * it, they hold while the bridge serves the session.
       */
      recordedDiscoveryGaps?(sessionId: string, limit: number): Iterable<RecordedDiscoveryGap>;
      /** Told of each file a finished tool edit wrote that no rule checked because Git ignores it. */
      onIgnoredEdit?(edit: IgnoredEdit): void;
      /** Told when the session changes Git's ignore rules; without it they are not watched. */
      onIgnoreRulesChanged?(change: IgnoreRulesChange): void;
      /** `WORKTREE_WALK_GAP_MS` by default, for the bridge's own walk of the other worktrees. */
      worktreeWalkGapMs?: number;
      /**
       * The walk of the other worktrees the bridge shares with the other sessions of its repository, in its runtime or
       * engine service; one of its own otherwise. Shared, each worktree is walked and held once however many sessions
       * watch it.
       */
      worktreeWalks?: WorktreeWalks | (() => WorktreeWalks);
      /** Supplies the session folder's watch. If omitted, use the watch offered by `worktreeWalks`. */
      sessionWatch?: () => TreeWatch | undefined;
      /**
       * The calls of every agent of the bridge's repository, in its runtime or engine service; its own otherwise. Shared,
       * a session takes a change only where the repository's claims give it to the session (`RepositoryClaims`).
       */
      claims?: RepositoryClaims | (() => RepositoryClaims);
      /**
       * The calls of every agent of the repository whose checkout has its top folder at `checkout` (absolute), as the
       * sessions reading that checkout hold them; undefined where no repository is known for it. A call that reaches a
       * checkout of another repository is recorded in its claims too, as its reader weighs those; one where none is
       * known, in none there.
       */
      claimsOfCheckout?: (checkout: string) => RepositoryClaims | undefined;
      /**
       * The checkouts the session works in (`CheckoutRegistrations`), shared with its runtime, which registers the one
       * it starts in and lets go of them all as it closes; the bridge's own otherwise. Each call registers the checkout
       * of its folder and of each file an edit tool names, and the walk of other checkouts reads those registered.
       */
      checkouts?: SessionCheckouts;
      /**
       * Learns off the daemon's thread what the first look-up of `folder`, which a call reaches outside the session's
       * registered checkouts, asks Git (`placeReached`); nothing is placed without it.
       */
      placeReached?: (folder: string) => Promise<unknown>;
      /**
       * The agents a program declared wrote the file at `path` (absolute) as of `stamp` (`rerail provenance claim`): each
       * claims it as a call of its running in its home would (`RepositoryClaims.claimsOn`).
       */
      declaredWriters?: (path: string, stamp: number) => readonly AgentRef[];
      /** The agent that started the session (its lineage): it claims nothing by presence beside the session. */
      dispatchedBy?: AgentRef | undefined;
      /**
       * The session the bridge opens for, which `openWorkspace` names. Given, a call made while the evaluator still
       * opens is claimed for it in the repository's claims at once: another session's reader then attributes the call's
       * writes to a session still opening, and its steer is owed to it (`steerTied`), where without it that reader
       * could find the change before `openWorkspace` registers the call, and record it as no agent's.
       */
      sessionId?: string;
      /** `FIRST_SIGHT_TEXT_BYTES` by default. */
      firstSightTextBytes?: number;
      /** `MAX_SESSION_TEXT_BYTES` by default. */
      sessionTextBytes?: number;
      /** Where the session's walks stood when its runtime suspended it: its first walk goes on from there, not from a baseline. */
      resume?: SessionWalkResume;
      /**
       * The calls the session's ledger holds open as it opens: the first walk leaves their files to each call's own check,
       * as it leaves a begun call's, so an edit one made while the session was closed is not read as another writer's.
       */
      heldCalls?: readonly HeldCall[];
      /**
       * When the event the session is checking happened, where it is checked after it happened (a hook left it while the
       * daemon did not read): a tool call's run is then read from those times, not from the clock as it is checked, so
       * what the call wrote is the session's own. Undefined, or returning undefined, reads the filesystem's clock.
       */
      eventTime?: () => number | undefined;
      /**
       * The readers of every checkout a live session works in, which the runtimes of the daemon share
       * (`RepositoryWorktreeWalks.readers`); the bridge's own otherwise. Sessions that start in one folder read it through
       * one reader, and a change any reader finds is handed to the sessions it is attributed to.
       */
      readers?: SessionReaders;
      /**
       * Hands the session a steer a tie's audit found in another session's evaluator, for the change it took as its own
       * (`steerTied`), at its own revision and with its paths as it names them.
       */
      onTiedSteer?: (content: string, metadata: SteerMetadata) => Promise<unknown>;
      /**
       * Tells the session's agent `agentId` (its own when undefined) that `path`, a file it wrote, as the session names it,
       * was changed by no agent's call, once the file is quiet (docs/attribution-registry.md, C18).
       */
      onChangedFile?: (path: string, agentId: string | undefined) => void;
      /**
       * Rerail's own state (absolute): the folder of the sessions' records, the database and its journal files. No
       * walk reads it, wherever it is kept, so no change of it is anyone's change.
       */
      rerailState?: readonly string[];
      /**
       * The top folder of the checkout the session works in: the session reads through that checkout's reader, as every
       * session there does, whatever folder of it the session opened in (docs/attribution-registry.md, C5). The
       * session's folder by default.
       */
      readerRoot?: string;
    } = {},
  ) {
    this.#cwd = resolve(cwd);
    this.#readerRoot = resolve(options.readerRoot ?? cwd);
    this.#ownAuditor = auditor;
    this.#folderAuditor = folderAuditor(auditor, this.#folderPaths);
    this.#onRevision = options.onRevision;
    this.#observations = options.observations;
    this.#resume = options.resume;
    this.#heldCalls = options.heldCalls ?? [];
    this.#eventTime = options.eventTime;
    // A session opened fresh has no text to read back before its first event is answered.
    if (options.resume === undefined) this.#heldTexts.resolve();
    this.#discoveryWaitMs = options.discoveryWaitMs ?? BOUNDARY_DISCOVERY_WAIT_MS;
    this.#onDiscoveryPending = options.onDiscoveryPending;
    this.#onDiscoveryGaps = options.onDiscoveryGaps;
    this.#recordedDiscoveryGaps = options.recordedDiscoveryGaps;
    this.#onIgnoredEdit = options.onIgnoredEdit;
    this.#onIgnoreRulesChanged = options.onIgnoreRulesChanged;
    this.#worktreeWalkGapMs = options.worktreeWalkGapMs;
    this.#worktreeWalks = options.worktreeWalks;
    this.#sessionWatch = options.sessionWatch;
    this.#claims = options.claims;
    this.#claimsOfCheckout = options.claimsOfCheckout;
    this.#checkouts = options.checkouts ?? ownCheckouts();
    this.#placeReached = options.placeReached;
    this.#declaredWriters = options.declaredWriters;
    this.#dispatchedBy = options.dispatchedBy;
    this.#claimant = options.sessionId;
    this.#firstSightTextBytes = options.firstSightTextBytes ?? FIRST_SIGHT_TEXT_BYTES;
    this.#sessionTextBytes = options.sessionTextBytes ?? MAX_SESSION_TEXT_BYTES;
    this.#readers = options.readers ?? new CheckoutReaders();
    this.#onTiedSteer = options.onTiedSteer;
    this.#onChangedFile = options.onChangedFile;
    this.#rerailStateGiven = options.rerailState ?? [];
  }

  /**
   * Resolves once the evaluator is open. The session reads its folder through the reader the sessions there share
   * (`CheckoutReader`): the first makes it, and its baseline walk runs behind the open, delaying only the next checkpoint
   * or command result; one that joins takes the folder as the reader last read it, and lists nothing.
   */
  async openWorkspace(sessionId: string): Promise<void> {
    await this.#enqueue(async () => {
      const startedAt = await filesystemClock();
      const left = this.#leaveReader(startedAt);
      this.#closing = undefined;
      if (this.#sessionId !== undefined) {
        this.#sessionId = undefined;
        this.#forgetClaims();
        await this.#auditor.close();
      }
      this.#forgetSession();
      await left;
      const { root, folder, held, from } = await this.#openEvaluator(sessionId, startedAt);
      this.#sessionId = sessionId;
      // The session works where it started: its calls in that checkout outrank those of agents that reached in.
      this.#sharedClaims().home({ sessionId }, folder);
      if (this.#dispatchedBy !== undefined) this.#sharedClaims().dispatched(sessionId, this.#dispatchedBy);
      this.#claimEarlyCalls(root);
      this.#revision = 0;
      this.#lastResponse = emptyResponse(0);
      this.#readToldGaps(sessionId);
      const reading = this.#readers.at(root)?.members[0];
      const { reader, opened } = this.#readers.join(root, this, () => this.#newReading(root, from));
      this.#detached = { observed: new Map(), view: new WorktreeView() };
      this.#reader = reader;
      this.#readers.enter(sessionId, this);
      // After the auditor opens, so it can name the checkouts whose ignore rules apply.
      this.#ignoreRules = this.#openIgnoreRules(root, reader.state.git);
      if (!opened) {
        reader.state.toolCalls.takeFrom(this.#unwatched);
        if (reading !== undefined) this.#takeFirstSightTexts(reading);
      }
      this.#unwatched = new ToolCallWindows();
      // Before the first walk can start, which would otherwise read a held call's edit as another writer's change.
      this.#claimHeldCalls();
      this.#discovery = reader.state;
      if (!opened && held !== undefined) await this.#replayHanded(reader.state, held, sessionId);
      // The lowest priority: whichever boundary first waits on the baseline labels what it finds.
      if (opened) void this.#requestDiscovery(reader.state, "edit");
    });
  }

  /**
   * The folder (physical) of the reader the session reads through: the top of its checkout (`readerRoot`), which holds
   * `folder`, the session's own (physical); `folder` itself where the checkout's top does not hold it.
   */
  async #readerFolder(folder: string): Promise<string> {
    const root = await realpath(this.#readerRoot).catch(() => folder);
    const inside = relative(root, folder);
    return inside.startsWith("..") || isAbsolute(inside) ? folder : root;
  }

  /** `#readerFolder` of the session's folder as it is now; undefined where that folder cannot be resolved. */
  async #readerFolderNow(): Promise<string | undefined> {
    const folder = await realpath(this.#cwd).catch(() => undefined);
    return folder === undefined ? undefined : await this.#readerFolder(folder);
  }

  /**
   * What the reader the session joins handed while its runtime had it suspended, for each file the session held then
   * (`SessionWalkResume.held`): the session takes the text the change left, as its agents' own where their claim decided
   * it (its audit ran then, recorded for them), else as another writer's, so its next shell edit of the file is measured
   * from it. Nothing is audited again. A change the reader has not read yet comes with its next pass, which hands it to
   * the session as to every session reading the folder.
   */
  async #replayHanded(discovery: SourceDiscovery, held: SessionWalkResume["held"], sessionId: string): Promise<void> {
    for (const [path, before] of held) {
      const now = this.#observedSource(path);
      if (now?.digest === before?.digest) continue;
      const absolute = resolve(discovery.root, path);
      const text = now?.digest === undefined ? undefined : await textWithDigest(absolute, now.digest);
      if (text === undefined) {
        this.#forgetText(path);
        continue;
      }
      const last = this.#readers.lastHanded(absolute);
      const agents = last?.after === now?.digest ? (last?.agents ?? []).filter(agent => agent.sessionId === sessionId) : [];
      if (agents.length > 0) this.#agentsOfPath.set(path, agents);
      this.#rememberText(path, text, agents.length > 0 ? "edit" : "other-writer");
    }
  }

  /**
   * What a reader of the folder at `root` holds as the first session there opens it: nothing read yet, from where `from`
   * says the session's walks stood, with what it observed of the sources it held before a suspension.
   */
  #newReading(root: string, from: Pick<SessionWalkResume, "since" | "gitSeen"> & { readonly commonGit: string | undefined }): SourceDiscovery {
    const discovery: SourceDiscovery = {
      startedAt: from.since, walkedFrom: from.since, root, commonGit: from.commonGit, cancelled: false, idle: undefined, baselineComplete: false, requested: undefined,
      wholeAsked: false, wholePreparing: false, observed: this.#resumedObservations(root, from.commonGit), view: this.#detached.view,
      versions: new Map(), rewinding: new Map(), baselineRoots: new Set(), withdrawn: new Set(), worktrees: worktreeDiscovery(), gaps: [], unread: new Map(), reported: new Map(), pendingReported: false,
      heads: new Map(from.gitSeen.heads), lookHeads: new Map(), git: new GitReads(), unmerged: new Map(from.gitSeen.unmerged), passedCheckouts: new Set(from.gitSeen.passedCheckouts),
      readUnmerged: gitUnmergedReader(), toolCalls: this.#unwatched,
      late: new Set(), askingAgain: new Map(), listingsAgain: new Set(), listingSlots: { free: LISTINGS_AGAIN_AT_ONCE, waiting: [] },
      // A write no notice tells of is found by a whole walk at the first command result ten minutes after the last
      // one began; the other worktrees reread on a timer of the same length.
      notices: new SessionNotices(root, { fullWalkMs: WORKTREE_FULL_WALK_MS }),
      ignoreFiles: new WorktreeLooks(),
      commandDuringPass: false,
      quiet: new Map(),
      passes: 0,
      stopFollowingRemovals: onCheckoutRemoval((removed, reason) => {
        const reading = this.#readingOf(discovery);
        if (reading === undefined) return;
        reading.#releaseRemovedWorktrees(discovery, removed);
        // A walk may have unregistered the checkout already, or this pruning pass just did.
        if (reason === "pruned") reading.#forgetPrunedReturns(discovery, removed);
      }),
    };
    return discovery;
  }

  /** Share the saved strings when the reader joins, after any peer that opened during the evaluator's wait. */
  #resumedObservations(root: string, commonGit: string | undefined): Map<string, ObservedSource> {
    const saved = this.#detached.observed;
    if (saved.size === 0 || commonGit === undefined) return saved;
    const peers = [...this.#peerSources(root, commonGit)];
    if (peers.length === 0) return saved;
    const observed = new Map<string, ObservedSource>();
    for (const source of saved.values()) {
      const shared = shareObservation(source, undefined, peers);
      observed.set(shared.path, shared);
    }
    return observed;
  }

  /**
   * Leaves the reader of the session folder, as the session closes or opens again; its calls end with it. The last
   * session to leave stops the reader's walks, its notices, its watch of the other worktrees and its Git, which the
   * returned promise waits out. One that leaves while a walk runs through it has the next session read the folder
   * whole again (`#runDiscovery`): that walk took the notices and is dropped.
   */
  #leaveReader(at: number): Promise<void> {
    const reader = this.#reader;
    const discovery = this.#discovery;
    this.#reader = undefined;
    this.#discovery = undefined;
    if (this.#sessionId !== undefined) this.#readers.exit(this.#sessionId, this);
    if (reader === undefined || discovery === undefined) return Promise.resolve();
    discovery.toolCalls.finishAll(at, this.#callPrefix);
    const reading = reader.members[0] === this;
    if (!this.#readers.leave(reader, this)) {
      if (reading && discovery.idle !== undefined) this.#askWhole(discovery);
      return Promise.resolve();
    }
    discovery.cancelled = true;
    discovery.stopFollowingRemovals();
    discovery.notices.close();
    const unwatched = discovery.worktrees.watch?.close();
    return (async () => {
      // The walk itself is never waited for, but every Git it or the ignore rules started is: on Windows one still
      // running would keep the checkout from being removed or renamed once the session has ended.
      await discovery.git.stop();
      await unwatched;
    })();
  }

  /** Forgets what the session itself held: its calls' captures, its texts, and the agents its audits spoke for. */
  #forgetSession(): void {
    void this.#ignoreRules.then(files => files?.close());
    this.#ignoreRules = Promise.resolve(undefined);
    this.#pending.clear();
    this.#rewindable.clear();
    this.#commands.clear();
    this.#appliedStashes.length = 0;
    this.#agentsOfPath.clear();
    this.#adopted.clear();
    this.#releasedCheckouts.clear();
    this.#background.clear();
    this.#detached = { observed: new Map(), view: new WorktreeView() };
    this.#texts.clear();
    this.#heldNames.clear();
    this.#textBytes = 0;
    this.#firstSightBytes = 0;
  }

  /**
   * Keeps the first-sight texts `reading`, a session already reading the folder, keeps (`#keepFirstSeenTexts`), while
   * this session's budget holds them: its first shell write to such a file is measured from what was there before.
   */
  #takeFirstSightTexts(reading: CodeRuleBridge): void {
    for (const [path, { text, origin }] of reading.#texts) {
      if (origin !== "first-sight" || this.#texts.has(path)) continue;
      if (this.#firstSightBytes + Buffer.byteLength(text) <= this.#firstSightTextBytes) this.#rememberText(path, text, "first-sight");
    }
  }

  /**
   * Places the session's folder and opens the evaluator for `sessionId`, which takes seconds (the storage attach, the
   * checkout's first `.rerail` run). The calls claimed for the session meanwhile (`sessionId` option) are let go in the
   * repository's claims where it fails, as a session's close lets them go: a call left running there would be the window
   * of every later change.
   */
  async #openEvaluator(sessionId: string, startedAt: number) {
    try {
      const folder = await realpath(this.#cwd);
      const root = await this.#readerFolder(folder);
      this.#folderPaths.place(sessionPath(root, folder));
      this.#folder = folder;
      this.#rerailState = await Promise.all(this.#rerailStateGiven.map(physicalPath));
      const held = this.#resume?.held;
      // Before the evaluator opens, which takes seconds: a shell write the agent makes meanwhile finds the text it left.
      const resume = await this.#takeResume(root, startedAt);
      const from = { ...resume, commonGit: await gitCommonFolder(root) };
      await this.#auditor.openWorkspace(sessionId);
      return { root, folder, held, from };
    } catch (error) {
      this.#releaseClaims(await this.#toolCallClock());
      throw error;
    }
  }

  /**
   * Where the session's walks start: `now` with no Git seen, or for a session its runtime suspended, where they stood
   * then and what they saw of Git, with each source the evaluator held kept as last observed, so the first walk compares
   * it as the open session's next walk would have, and finds it changed or gone. The text of each such source still as
   * observed is read back (`#restoreHeldTexts`), and `heldTextsRead` settles once it is.
   */
  async #takeResume(root: string, now: number): Promise<Pick<SessionWalkResume, "since" | "gitSeen">> {
    const resume = this.#resume;
    this.#resume = undefined;
    try {
      if (resume === undefined) return { since: now, gitSeen: NO_GIT_SEEN };
      this.#holdResumed(resume.held);
      await this.#restoreHeldTexts(root, resume.held);
      return { since: Math.min(now, resume.since), gitSeen: resume.gitSeen };
    } finally {
      this.#heldTexts.resolve();
    }
  }

  /**
   * Holds the files each call the ledger held open captured as pending (`heldCalls`), as `begin` does, so walks leave
   * them to the call's check: `begin` again with these preimages, then `finish`, which reads the edit once, as the
   * call's. Taken once, by the first `openWorkspace`.
   */
  #claimHeldCalls(): void {
    const calls = this.#heldCalls;
    this.#heldCalls = [];
    for (const call of calls) {
      this.#pending.set(call.toolCallId, { paths: [...call.paths], preimages: new Map(Object.entries(call.preimages)) });
    }
  }

  /** Counts each source of `held` as the evaluator's, observed as it was last (`#heldNames`). */
  #holdResumed(held: SessionWalkResume["held"]): void {
    for (const [path, observed] of held) {
      this.#heldNames.add(path);
      if (observed !== undefined) this.#observed.set(path, observed);
    }
  }

  /** Settles once the rules the auditor builds ahead of any call as the session opens are built (`rulesBuiltAhead`). */
  async rulesBuiltAhead(): Promise<void> {
    await this.#auditor.rulesBuiltAhead?.();
  }

  /**
   * Settles once the first `openWorkspace` has read back the text of the sources the session held before its runtime
   * suspended it (`#restoreHeldTexts`), which waits for no rule to compile; at once for a session opened fresh, and at
   * the latest after `#discoveryWaitMs`. The runtime answers a reopened session's first event after it, so the agent's
   * next command, which may rewrite such a source, is measured from the text the agent left there.
   */
  async heldTextsRead(): Promise<void> {
    const bound = Promise.withResolvers<void>();
    const timer = waitTimer(this.#discoveryWaitMs, bound.resolve);
    try {
      await Promise.race([this.#heldTexts.promise, bound.promise]);
    } finally {
      clearTimeout(timer);
    }
  }

  /**
   * Keeps the text of each source the evaluator held before the suspension whose bytes still have the digest last
   * observed: the text the open session kept, from which its next shell write to the source is measured. The suspension
   * keeps no text, so a suspended session holds none in memory; one changed or gone meanwhile is left to the first walk,
   * which records the change.
   */
  async #restoreHeldTexts(root: string, held: SessionWalkResume["held"]): Promise<void> {
    const digests: [path: string, digest: string][] = [];
    for (const [path, observed] of held) if (observed?.digest !== undefined) digests.push([path, observed.digest]);
    while (digests.length > 0) {
      const wave = digests.splice(0, OBSERVATION_CONCURRENCY);
      const texts = await Promise.all(wave.map(([path, digest]) => textWithDigest(resolve(root, path), digest)));
      wave.forEach(([path], index) => this.#keepHeldText(path, texts[index]));
    }
  }

  /**
   * Keeps `text` as the session's own text of `path`. The path stays among `#heldNames`, so the first walk compares the
   * source with what was observed of it before the suspension, though that walk is a baseline.
   */
  #keepHeldText(path: string, text: string | undefined): void {
    if (text === undefined) return;
    this.#rememberText(path, text, "edit");
    this.#heldNames.add(path);
  }

  /**
   * Where the session's walks stand (`SessionWalkResume`), for its runtime to suspend it; undefined while the workspace is
   * not open. Read in turn with the walks' changes, so none lands in it half applied.
   */
  walkResume(): Promise<SessionWalkResume | undefined> {
    return this.#enqueue(() => Promise.resolve(this.#walkResumeNow()));
  }

  #walkResumeNow(): SessionWalkResume | undefined {
    const discovery = this.#discovery;
    if (discovery === undefined || discovery.cancelled) return undefined;
    const held = new Map<string, ObservedSource | undefined>();
    for (const path of this.#heldPaths()) held.set(path, this.#observedSource(path));
    const { heads, unmerged, passedCheckouts } = discovery;
    return {
      since: Math.min(discovery.walkedFrom, discovery.worktrees.walkedFrom ?? discovery.walkedFrom),
      held,
      gitSeen: { heads: new Map(heads), unmerged: new Map(unmerged), passedCheckouts: new Set(passedCheckouts) },
    };
  }

  /** The sources whose text the evaluator holds as the session's (`#heldByEvaluator`). */
  #heldPaths(): string[] {
    return [...this.#heldNames, ...[...this.#texts].filter(([, entry]) => HELD_BY_EVALUATOR[entry.origin]).map(([path]) => path)];
  }

  /**
   * The files of `worktree` (relative to the reader's folder) whose text the evaluator of a session reading the folder
   * holds as its own (`#heldPaths`), named relative to it: one set a worktree, so a first sight of 100,000 files looks
   * up each in it rather than in `#texts`.
   */
  #heldIn(discovery: SourceDiscovery, worktree: string): Set<string> {
    const prefix = `${worktree}/`;
    const held = this.#membersOf(discovery).flatMap(member => member.#heldPaths());
    return new Set(held.filter(path => path.startsWith(prefix)).map(path => path.slice(prefix.length)));
  }

  /** Whether the evaluator holds `path`'s text as the session's: one it audited, or one it held before a suspension. */
  #heldByEvaluator(path: string): boolean {
    const held = this.#texts.get(path);
    return (held !== undefined && HELD_BY_EVALUATOR[held.origin]) || this.#heldNames.has(path);
  }

  /**
   * A call as it starts: `effect` is what it does, as its adapter read it; `input` is its tool input, read only for the
   * text edits it asks for (`inputTextEdits`). `cwd` is the folder it runs in, as its adapter named it; `agentId` the
   * subagent that made it, absent for the session's own agent.
   */
  async begin(
    toolCallId: string,
    effect: CallEffect,
    input: unknown,
    restoredPreimages?: Readonly<Record<string, Preimage>> | typeof UNSEEN_START,
    cwd?: string,
    agentId?: string,
  ): Promise<Readonly<Record<string, Preimage>>> {
    const discovery = this.#requireDiscovery();
    // The call's start is read first, so the look at its folder below cannot move it later.
    const at = await this.#toolCallClock();
    const paths = await throughLinks(discovery.root, writtenFiles(effect));
    const named = paths.flatMap(path => sessionRelativePath(discovery.root, path) ?? []);
    const call = await this.#claimingCall(discovery.root, effect, cwd);
    discovery.toolCalls.begin(this.#callKey(toolCallId), at, { command: effect.kind === "command", paths: named });
    this.#beginClaim(toolCallId, at, call, agentId);
    // A placement refused (the runtime is stopping) leaves the other repositories' look-ups out too: they would ask Git.
    if (await this.#registerWorked(discovery.root, [...(cwd === undefined ? [] : [cwd]), ...call.folders], call.named)) {
      this.#claimElsewhere(discovery.root, toolCallId, at, call);
    }
    this.refreshCodeRules();
    this.#auditor.refreshOwners?.(paths);
    // The rules of a checkout no lane opened yet compile off the daemon's thread, before the capture asks for them.
    if (paths.length > 0) await this.#auditor.prepareRules?.(paths);
    // What the ignore files a tool is about to write hold now is the baseline its edit is compared with; one that may
    // have run already keeps the last look's, as what they hold now may be what it wrote.
    if (restoredPreimages !== UNSEEN_START) await this.#rememberIgnoreFiles(paths);
    const check = checkAtResult(effect);
    if (check === "command") this.#commands.add(toolCallId);
    if (effect.kind === "command" && effect.background) this.#background.add(toolCallId);
    if (effect.kind === "command") await this.#noteAppliedStashes(discovery, effect, cwd ?? this.#folder ?? discovery.root);
    if (check !== "edit") return {};
    return await this.#enqueue(async () => {
      this.#assertDiscovery(discovery);
      const preimages = await this.#preimagesAtBegin(discovery, paths, restoredPreimages);
      for (const path of preimages.keys()) this.#touchSource(discovery, path);
      this.#pending.set(toolCallId, { paths, preimages, textEdits: inputTextEdits(input), agentId });
      return Object.fromEntries(preimages);
    });
  }

  /** A call's preimages as it begins: read now, the ledger's for a restored call, or none for one no one saw start. */
  async #preimagesAtBegin(
    discovery: SourceDiscovery,
    paths: readonly string[],
    restoredPreimages: Readonly<Record<string, Preimage>> | typeof UNSEEN_START | undefined,
  ): Promise<ReadonlyMap<string, Preimage>> {
    if (restoredPreimages === undefined) return await this.#capturePreimages(discovery, paths);
    return new Map(restoredPreimages === UNSEEN_START ? [] : Object.entries(restoredPreimages));
  }

  /**
   * A call the runtime answered without code rules while the evaluator was still opening: never begun, so nothing of it
   * is captured, but what it writes is the session's own. Its window is taken by the workspace as it opens, so the walk
   * credits what was stamped while it ran; its result reconciles nothing, and what it wrote is the next walk's. A coding
   * agent whose edit tool may run with no hook (`ProvenanceCapabilities.editsHooked`) opens one for each turn the same
   * way, as such writes are seen by no call. `effect` is what the call does, none for a turn's window; the files it
   * writes are the window's, so a later call's capture of one of them knows it holds an edit no walk has checked yet
   * (`#unobservedOpeningEdit`). `cwd` is the folder it runs in, as its adapter named it. `since` is when the runtime took
   * the call up, where that was before now: a call that waited for the rules while its hook gave up, so its tool may
   * have written before the call went on. Its window opens then, now without it.
   */
  async unwatchedCall(
    toolCallId: string,
    call: {
      readonly effect?: CallEffect | undefined;
      readonly input?: unknown;
      readonly cwd?: string | undefined;
      readonly agentId?: string | undefined;
      readonly since?: number | undefined;
    } = {},
  ): Promise<void> {
    const at = call.since ?? await this.#toolCallClock();
    const { effect } = call;
    const named = effect === undefined ? [] : await this.#sessionPaths(writtenFiles(effect));
    const root = this.#discovery?.root ?? await this.#readerFolderNow() ?? resolve(this.#cwd);
    const claiming = await this.#claimingCall(root, effect ?? UNKNOWN_EFFECT, call.cwd);
    (this.#discovery?.toolCalls ?? this.#unwatched).begin(this.#callKey(toolCallId), at, { command: effect?.kind === "command", unwatched: true, paths: named });
    this.#beginClaim(toolCallId, at, claiming, call.agentId);
    if (await this.#registerWorked(root, [...(call.cwd === undefined ? [] : [call.cwd]), ...claiming.folders], claiming.named)) {
      this.#claimElsewhere(root, toolCallId, at, claiming);
    }
  }

  /**
   * Registers the call with the repository's claims, as the agent that made it. One made before the session is known
   * (answered while its evaluator opened) waits for `openWorkspace` to name it (`#claimEarlyCalls`): the claims are what
   * attributes its writes.
   */
  #beginClaim(toolCallId: string, at: number, call: ClaimingCall, agentId: string | undefined): void {
    if (this.#claimingSession() === undefined) {
      this.#earlyCalls.set(toolCallId, { at, call, agentId, end: undefined });
      return;
    }
    this.#callAgents.set(toolCallId, agentId);
    this.#sharedClaims().begin(this.#agent(agentId), toolCallId, at, call);
  }

  /**
   * Records the call `toolCallId`, begun in the repository's claims at `at` (`#beginClaim`), in the claims of each other
   * repository whose checkout it reaches: that of a folder it runs in, a file it writes by name, or one an edit tool
   * names. The reader of that checkout weighs those claims, not this session's. Asked once `#registerWorked` placed
   * what the call reached, so each folder's checkout is the one it is now; a call that ended meanwhile is left out, and
   * one made before the session was known is recorded as `openWorkspace` names it (`#claimEarlyCalls`).
   */
  #claimElsewhere(root: string, toolCallId: string, at: number, call: ClaimingCall): void {
    const claimsOf = this.#claimsOfCheckout;
    if (claimsOf === undefined || this.#claimingSession() === undefined || !this.#callAgents.has(toolCallId)) return;
    const checkouts = new Set([
      ...call.folders.map(folder => this.#checkoutOfFolder(root, folder)),
      ...[...call.targets, ...call.named].flatMap(file => this.#owningCheckout(root, sessionPath(root, file)) ?? []),
    ]);
    const own = this.#sharedClaims();
    const elsewhere = [...new Set([...checkouts].flatMap(checkout => claimsOf(checkout) ?? []))].filter(claims => claims !== own);
    if (elsewhere.length === 0) return;
    const agent = this.#agent(this.#callAgents.get(toolCallId));
    for (const claims of elsewhere) {
      claims.begin(agent, toolCallId, at, call);
      this.#elsewhere.add(claims);
    }
    this.#elsewhereCalls.set(toolCallId, elsewhere);
  }

  /** Ends the call in the repository's claims, and each other it is recorded in, with `outcome`, as the agent that made it. */
  #finishClaim(toolCallId: string, at: number, outcome: CallOutcome): void {
    if (this.#claimingSession() === undefined) {
      const early = this.#earlyCalls.get(toolCallId);
      if (early !== undefined) early.end = { at, outcome };
      return;
    }
    const agent = this.#agent(this.#callAgents.get(toolCallId));
    this.#callAgents.delete(toolCallId);
    for (const claims of [this.#sharedClaims(), ...this.#elsewhereCalls.get(toolCallId) ?? []]) claims.finish(agent, toolCallId, at, outcome);
    this.#elsewhereCalls.delete(toolCallId);
  }

  /**
   * The session's calls still running end at `at`, interrupted, in the repository's claims and each other they are
   * recorded in, but those of `running` (`RepositoryClaims.interrupt`).
   */
  #interruptClaims(at: number, running: ReadonlySet<string> = new Set()): void {
    const session = this.#claimingSession();
    if (session === undefined) return;
    for (const claims of [this.#sharedClaims(), ...this.#elsewhere]) claims.interrupt(session, at, running);
    for (const toolCallId of [...this.#elsewhereCalls.keys()]) if (!running.has(toolCallId)) this.#elsewhereCalls.delete(toolCallId);
  }

  /**
   * Registers with the repository's claims each call made before the session was known, as `openWorkspace` names it,
   * and with those of each other repository it reached from `root`, the reader's folder.
   */
  #claimEarlyCalls(root: string): void {
    const early = [...this.#earlyCalls];
    this.#earlyCalls.clear();
    for (const [toolCallId, { at, call, agentId, end }] of early) {
      this.#beginClaim(toolCallId, at, call, agentId);
      this.#claimElsewhere(root, toolCallId, at, call);
      if (end !== undefined) this.#finishClaim(toolCallId, end.at, end.outcome);
    }
  }

  /** This session's agent `agentId`: a subagent, or with none the session's own. */
  #agent(agentId: string | undefined): AgentRef {
    return { sessionId: this.#claimingSession()!, ...(agentId === undefined ? {} : { agentId }) };
  }

  /**
   * The session the bridge's calls are claimed for: the open one, else the one it was built for while it opens
   * (`#claimant`); undefined where neither is known yet, and calls then wait for the open (`#earlyCalls`).
   */
  #claimingSession(): string | undefined {
    return this.#sessionId ?? this.#claimant;
  }

  /**
   * The session's calls end at `at`, interrupted, and the session leaves the repository's claims and each other its
   * calls reached: at its close, or where its evaluator could not open.
   */
  #releaseClaims(at: number): void {
    const session = this.#claimingSession();
    if (session === undefined) return;
    this.#interruptClaims(at);
    for (const claims of [this.#sharedClaims(), ...this.#elsewhere]) claims.release(session, at);
    this.#elsewhere.clear();
    this.#forgetClaims();
  }

  /** Forgets the agents and other repositories of the session's calls (`#callAgents`, `#elsewhereCalls`). */
  #forgetClaims(): void {
    this.#callAgents.clear();
    this.#elsewhereCalls.clear();
  }

  /**
   * A subagent of the session began, working in `cwd`: its calls in that checkout outrank calls that reached in, and the
   * session works there too.
   */
  async agentStarted(agentId: string, cwd: string | undefined): Promise<void> {
    if (this.#sessionId === undefined) return;
    const folder = cwd === undefined ? this.#discovery?.root : await realpath(cwd).catch(() => resolve(cwd));
    if (folder === undefined) return;
    this.#sharedClaims().home(this.#agent(agentId), folder);
    if (this.#discovery !== undefined) await this.#registerWorked(this.#discovery.root, [folder], []);
  }

  /**
   * Registers the checkouts a call works in (`checkouts`, docs/attribution-registry.md C2): that of each of `folders`,
   * where it runs by the folder its hook names, or where a leading `cd`, `pushd` or `git -C` moves its command, and that
   * of each of `files` (absolute) an edit tool names. A place outside every checkout registered is placed first
   * (`placeReached`), so its look-up starts no Git the daemon waits on; a placement refused (its runtime is stopping)
   * leaves the look-ups out, as they would ask Git on the daemon's thread, and answers false. Only a checkout that may
   * run rules is registered (`workingCheckout`), and asking records a started clone's worktree (`recordStartedWorktree`).
   */
  async #registerWorked(root: string, folders: readonly string[], files: readonly string[]): Promise<boolean> {
    const auditor = this.#auditor;
    if (auditor.workingCheckout === undefined || folders.length + files.length === 0) return true;
    const real = await Promise.all(folders.map(folder => realpath(folder).catch(() => resolve(folder))));
    // A folder is looked up as a file in it would be: a checkout's top folder is its own, not its parent's.
    const asked = [...new Set([...real.map(folder => join(folder, CALL_FOLDER_PROBE)), ...files])];
    const registered = [...this.#checkouts.registered()];
    const reached = asked.filter(path => !registered.some(checkout => withinFolder(checkout, path)));
    const place = this.#placeReached;
    if (place !== undefined) {
      const placed = await Promise.allSettled(reached.map(async path => await place(await existingFolderAbove(path))));
      if (placed.some(result => result.status === "rejected")) return false;
    }
    // A folder looked up while plain may be a checkout's by now (`git worktree add` since): its answer is asked again.
    auditor.refreshOwners?.(reached);
    const before = this.#checkouts.registered().size;
    for (const path of asked) {
      const checkout = auditor.workingCheckout(sessionPath(root, path));
      if (checkout !== undefined) this.#checkouts.register(checkout);
    }
    // A checkout new to the session is one of its walk's from now: the call that reached it ran there, so no walk of
    // the session folder answers that call for it before the first read of it takes the call's writes as its own.
    const discovery = this.#discovery;
    const added = this.#checkouts.registered().size > before;
    if (added && discovery !== undefined && !this.#abandoned(discovery)) this.#syncWorktrees(discovery);
    return true;
  }

  /**
   * The agents of the session (undefined for its own) whose changes the latest audits of `paths` (session-relative)
   * came from: the agent whose call's result checked an edit, or that the repository's claims gave a walk's change to.
   * Empty where none of the paths has one, as for an audit not of an agent's change.
   */
  agentsOf(paths: readonly string[]): readonly (string | undefined)[] {
    const agents = paths.flatMap(path => this.#agentsOfPath.get(this.#folderPaths.toReader(path)) ?? []).filter(agent => agent.sessionId === this.#sessionId);
    return [...new Set(agents.map(agent => agent.agentId))];
  }

  /**
   * The other sessions an audit this session's evaluator ran in `paths` (session-relative) steers: each that took a
   * tie's change as its own (`#adoptHanded`), steered at its own revision through its own runtime, and each claimant no
   * reader held as the change was handed (`steerTied`).
   */
  tiedWith(paths: readonly string[]): readonly string[] {
    const sessions = paths.flatMap(path => this.#agentsOfPath.get(this.#folderPaths.toReader(path)) ?? []).map(agent => agent.sessionId);
    return [...new Set(sessions)].filter(session => session !== this.#sessionId);
  }

  /**
   * Hands `sessionId`, which an audit this session's evaluator ran claims too (`tiedWith`), the steer that audit found:
   * `metadata` names this session's revision and paths, which the other session takes at its own (`#takeTiedSteer`).
   * Nothing where it took a newer change of those paths since. For a session no reader holds (suspended, ended, or
   * still opening): the steer's files (absolute) and that session's agents the audit spoke for, which its runtime may
   * keep for it (undefined where an open session was handed it).
   */
  async steerTied(sessionId: string, content: string, metadata: SteerMetadata): Promise<UnheldClaimant | undefined> {
    const from = this.#sessionId;
    const root = this.#discovery?.root;
    if (from === undefined || root === undefined) return undefined;
    const named = metadata.scope.map(path => this.#folderPaths.toReader(path));
    const scope = named.map(path => resolve(root, path));
    const tied = this.#readers.session(sessionId);
    if (tied !== undefined) {
      await tied.#takeTiedSteer(from, scope, content, metadata);
      return undefined;
    }
    const agents = named.flatMap(path => this.#agentsOfPath.get(path) ?? []).filter(agent => agent.sessionId === sessionId);
    return { files: scope, agents: [...new Set(agents.map(agent => agent.agentId))] };
  }

  /**
   * A steer the evaluator of `from` found for a tie this session took as its own (`#adoptHanded`): steered at the revision
   * the session took each of `scope` (absolute) at, with its paths as the session names them, while every one is still
   * the change that audit checked.
   */
  async #takeTiedSteer(from: string, scope: readonly string[], content: string, metadata: SteerMetadata): Promise<void> {
    const root = this.#discovery?.root;
    if (root === undefined || this.#onTiedSteer === undefined) return;
    const paths = scope.map(path => sessionPath(root, path));
    const taken = paths.map(path => this.#adopted.get(path));
    if (taken.some(adopted => adopted === undefined || adopted.session !== from || adopted.revision !== metadata.revision)) return;
    const revision = Math.max(...taken.map(adopted => adopted!.own));
    await this.#onTiedSteer(content, { ...metadata, revision, scope: paths.map(path => this.#folderPaths.toSession(path)) });
  }

  /**
   * Asks for a whole walk of the session folder and a walk of the other worktrees, as a turn's end does, and resolves
   * once both are taken; no call ends: a subagent's stop waits for what its last calls wrote this way.
   */
  async awaitWalks(): Promise<void> {
    const discovery = this.#requireDiscovery();
    await this.#awaitDiscovery(discovery, "turn", "turn");
    await this.settleWorktreeWalk();
  }

  /**
   * Reads the commits of each stash the command `effect` applies (`stashesApplied`), run from `folder`, before the
   * command drops the entry: `#restoredFromBranches` takes what a file then holds from one for the stash's. A stash Git
   * cannot name is left out, and its files stay the session's.
   */
  async #noteAppliedStashes(discovery: SourceDiscovery, effect: Extract<CallEffect, { kind: "command" }>, folder: string): Promise<void> {
    for (const { ref, folder: at } of stashesApplied(effect.command, effect.shell, folder)) {
      const commits = await discovery.git.run(signal => gitStashCommits(at, ref, { signal })).catch(() => []);
      for (const commit of commits) if (!this.#appliedStashes.includes(commit)) this.#appliedStashes.push(commit);
    }
    this.#appliedStashes.splice(0, Math.max(0, this.#appliedStashes.length - MAX_APPLIED_STASHES));
  }

  /**
   * What a call may write, for the repository's claims (`RepositoryClaims`). A command runs where its hook says, or
   * where a leading `cd` moves it (`commandReach`); one whose hook names no folder and that moves nowhere runs in its
   * agent's home, so it names no folder. Paths outside `root` are read through links (`/tmp` is `/private/tmp` on
   * macOS), as a walk names the changes they are matched with.
   */
  async #claimingCall(root: string, effect: CallEffect, cwd: string | undefined): Promise<ClaimingCall> {
    const folder = cwd === undefined ? undefined : await realpath(cwd).catch(() => resolve(cwd));
    const none = { named: [], targets: [], folders: [] };
    switch (effect.kind) {
      case "edit":
        return { ...none, kind: "edit", named: await throughLinks(root, effect.files.map(file => resolve(root, file))) };
      case "command": {
        // A command whose hook names no folder runs where the session does, not at the top of its checkout.
        const start = folder ?? this.#folder ?? root;
        const reach = commandReach(effect.command, effect.shell, start);
        const moved = folder !== undefined || reach.folders.some(at => at !== start);
        const [targets, folders] = await Promise.all([throughLinks(root, reach.targets), moved ? throughLinks(root, reach.folders) : []]);
        return { ...none, kind: "command", targets, folders };
      }
      case "other":
        return { ...none, kind: "other", folders: folder === undefined ? [] : [folder] };
      default:
        return { ...none, kind: effect.kind };
    }
  }

  /**
   * The checkout (absolute root) holding `folder` (absolute), as the session's auditor names it now: the folder itself
   * where no checkout owns it. A folder is looked up as a file in it would be, as a change's checkout is: a checkout's
   * top folder is its own, not its parent's.
   */
  #checkoutOfFolder(root: string, folder: string): string {
    return this.#owningCheckout(root, sessionPath(root, join(folder, CALL_FOLDER_PROBE))) ?? folder;
  }

  /** Where a tool call starts or ends on the filesystem's clock: when its event happened, or now (`eventTime`). */
  async #toolCallClock(): Promise<number> {
    return this.#eventTime?.() ?? await filesystemClock();
  }

  /**
   * `configuredPaths` as the session names its sources, whatever the auditor reads, which it cannot say before it opens;
   * none where the session's folder cannot be resolved.
   */
  async #sessionPaths(configuredPaths: readonly string[]): Promise<string[]> {
    const root = await this.#readerFolderNow();
    if (root === undefined) return [];
    return (await throughLinks(root, configuredPaths)).flatMap(path => sessionRelativePath(root, path) ?? []);
  }

  /** Ends the window `unwatchedCall` opened for the call, at its result. */
  async unwatchedResult(toolCallId: string): Promise<void> {
    const at = await this.#toolCallClock();
    (this.#discovery?.toolCalls ?? this.#unwatched).finish(this.#callKey(toolCallId), at);
    // No result checked what it wrote while the evaluator opened: it names no write (`#checkWhenOpen` checks it later).
    this.#finishClaim(toolCallId, at, "interrupted");
  }

  /** `toolCallId` as the reader's windows name it: the session's calls apart from the other sessions reading the folder. */
  #callKey(toolCallId: string): string {
    return `${this.#callPrefix}${toolCallId}`;
  }

  /**
   * A failed command may still have written files, so command results reconcile regardless of `failed`. With
   * `rewindable` the call's own captures are kept for `rewind` until `release`. `reported` is what the tool's result
   * says the files it wrote held before (`ReportedPreimage`): each file's edit is read against the entry for it where
   * the call's own capture already holds the write, as it does when the call reached Rerail only after the tool ran.
   * Such an edit is never rolled back (`RewindableEdit`), so a rewind of it leaves the file as it is.
   */
  async finish(toolCallId: string, failed = false, options: FinishOptions = {}): Promise<readonly CodeRuleResponse[]> {
    const discovery = this.#requireDiscovery();
    const at = await this.#toolCallClock();
    // A command left running in the background goes on after its result: it ends at `backgroundEnded`.
    if (!this.#background.has(toolCallId)) {
      discovery.toolCalls.finish(this.#callKey(toolCallId), at);
      this.#finishClaim(toolCallId, at, options.interrupted === true ? "interrupted" : failed ? "failed" : "ok");
    }
    if (this.#commands.delete(toolCallId)) {
      const responses = await this.#reconcile(discovery);
      await this.#noteIgnoreRules([]);
      return responses;
    }
    return await this.#enqueue(() => withGitSearch(() => this.#finishEdit(discovery, toolCallId, failed, options)));
  }

  /** The queued part of `finish` for a call that edits files: its edits read against their preimages and audited. */
  async #finishEdit(discovery: SourceDiscovery, toolCallId: string, failed: boolean, options: FinishOptions): Promise<readonly CodeRuleResponse[]> {
    this.#assertDiscovery(discovery);
    const pending = this.#pending.get(toolCallId);
    if (pending === undefined || failed) {
      this.#pending.delete(toolCallId);
      return [];
    }
    const { edits, uncaptured, notFromCapture } = await this.#handFinished(discovery, pending, options.reported)
      .finally(() => this.#pending.delete(toolCallId));
    if (edits.length === 0) return [];
    // Kept before the audit starts, so a steer its evaluation publishes finds it.
    if (options.rewindable === true) {
      const after = new Map([...pending.preimages.keys()].map(path => [path, this.#observedSource(path)?.digest]));
      this.#rewindable.set(toolCallId, { revision: this.#revision + 1, preimages: pending.preimages, after, fromCapture: notFromCapture.size === 0 });
    }
    const writer = [this.#agent(pending.agentId)];
    return [await this.#auditEdits(discovery, edits, ["edit", "function"], uncaptured, undefined, { attribution: "writer", claimants: writer })];
  }

  /**
   * Reads a finished call's edits (`#readEdits`) and marks them handed while the call is still pending, so its files
   * stay out of every walk until then (`#toolChanges`): a walk that read them in between would find the call ended,
   * take the edit for a change no result checked, and have it audited a second time.
   */
  async #handFinished(discovery: SourceDiscovery, pending: PendingEdit, reported: readonly ReportedPreimage[] | undefined) {
    this.refreshCodeRules();
    this.#auditor.refreshOwners?.(pending.paths);
    this.#reportIgnoredEdits(discovery.root, pending.paths);
    await this.#noteIgnoreRules(pending.paths);
    const read = await this.#readEdits(discovery, pending, reported);
    const writer = [this.#agent(pending.agentId)];
    for (const edit of read.edits) this.#agentsOfPath.set(edit.path, writer);
    // Checked here, by its own result: no reader hands the change again, whichever reads its file.
    this.#markHanded(discovery.root, read.edits);
    return read;
  }

  /** Ends the window in which `rewind` may roll the call's edit back. */
  release(toolCallId: string): void {
    this.#rewindable.delete(toolCallId);
  }

  /**
   * Finishes calls begun whose result will not come, as that result would: the person refused the call and the host
   * sent no result, or the result was lost while the daemon was down. Each edit is checked against what its call
   * captured, so a refused call is checked for nothing and what a call did write is checked as its result would have
   * it. A pending call's paths are kept out of every source walk; from here on walks check them again. A command's
   * writes are left to the next walk.
   */
  async finishUnanswered(toolCallIds: readonly string[]): Promise<void> {
    for (const toolCallId of toolCallIds) this.#commands.delete(toolCallId);
    for (const toolCallId of toolCallIds) await this.finish(toolCallId, false, { interrupted: true });
  }

  /** Whether a steer at `revision` over `scope` is the check of the call's finished edit, from `finish` until `release`. */
  checks(toolCallId: string, revision: number, scope: readonly string[]): boolean {
    const rewindable = this.#rewindable.get(toolCallId);
    return rewindable !== undefined && rewindable.revision === revision
      && scope.length > 0 && scope.every(path => rewindable.preimages.has(this.#folderPaths.toReader(path)));
  }

  /**
   * The SHA-256 of `path` (relative to the session's folder, `/`-separated) as this session last observed it, by a walk,
   * a tool call's finish or the snapshot of the worktree holding it (`#observedSource`); undefined when it has observed
   * no file there.
   */
  observedDigest(path: string): string | undefined {
    return this.#observedSource(this.#folderPaths.toReader(path))?.digest;
  }

  /**
   * Rolls a finished, still rewindable edit back to its captured preimages, every file or none: a file that did not
   * exist is deleted. Only for a steer at the revision its finish audited whose `scope` lies within the captured
   * paths, while every preimage was read, every file still holds what the edit left, and no other call begun and
   * unfinished, or still rewindable, covers any of them (rolling back over its write would undo it). Each file is
   * replaced whole, so a failed write leaves it as it was; when putting already rolled-back files back fails too, those
   * files stay rolled back and are reported. The rollback is observed as Rerail's own write, so no walk reports it as an
   * uncaptured edit, nor what a file held while it was written or put back after a failure, and audited in `log` mode,
   * so the evaluator holds the restored source without a steer for it; that audit failing is logged, never a reason to
   * lose what was rolled back. Undefined when nothing was rolled back.
   */
  async rewind(toolCallId: string, revision: number, scope: readonly string[]): Promise<RewoundEdit | undefined> {
    const rewindable = this.#takeRewindable(toolCallId, revision, scope.map(path => this.#folderPaths.toReader(path)));
    if (rewindable === undefined) return undefined;
    const discovery = this.#discovery;
    if (discovery === undefined || discovery.cancelled) return undefined;
    return await this.#enqueue(async () => await this.#rollBack(discovery, toolCallId, rewindable));
  }

  /**
   * The call's edit, out of the window `rewind` may roll it back in, when a steer at `revision` over `scope` may: the edit
   * was read against its captures (`RewindableEdit`), the scope lies within its captured paths and each preimage was
   * read. One holding secrets has no copy to put back, and throws.
   */
  #takeRewindable(toolCallId: string, revision: number, scope: readonly string[]): RewindableEdit | undefined {
    const rewindable = this.#rewindable.get(toolCallId);
    if (rewindable === undefined || rewindable.revision !== revision) return undefined;
    this.#rewindable.delete(toolCallId);
    if (!rewindable.fromCapture || !coversScope(rewindable.preimages, scope)) return undefined;
    const secret = [...rewindable.preimages].find(([, preimage]) => preimage.withheld !== undefined);
    if (secret !== undefined)
      throw new Error(`${secret[0]} holds secrets, by its name or its text, so Rerail kept no copy of it to put back; the edit stays as it is`);
    return rewindable;
  }

  async #rollBack(discovery: SourceDiscovery, toolCallId: string, { preimages, after }: RewindableEdit): Promise<RewoundEdit | undefined> {
    if (this.#abandoned(discovery) || this.#shared(toolCallId, preimages.keys())) return undefined;
    const root = discovery.root;
    const targets = await this.#rollbackTargets(root, preimages, after);
    if (targets === undefined) return undefined;
    // A walk that reads a file while Rerail writes it leaves it alone, and one that began before the writes ended
    // leaves it to the next walk (`#toolChanges`), which reads it as the rollback left it: put back, or holding the
    // edit's text again where putting another file back failed. A walk that took the text a file held in between for
    // another writer's change would audit it at a newer revision, which drops the steer of the edit.
    const paths = targets.map(target => target.location.path);
    return await this.#whileRewinding(discovery, paths, async () => {
      const written = await this.#writeRollback(toolCallId, targets);
      if (written === undefined) return undefined;
      await this.#auditRollback(discovery, toolCallId, root, written);
      return {
        revision: this.#revision,
        restored: written.filter(target => target.preimage.text !== undefined).map(target => this.#folderPaths.toSession(target.location.path)),
        deleted: written.filter(target => target.preimage.text === undefined).map(target => this.#folderPaths.toSession(target.location.path)),
      };
    });
  }

  /**
   * Brackets rollback writes (including undo on failure and rollback audit) with `discovery.rewinding` and
   * `#touchSource` bumps so no concurrent background walk observes transient disk states as uncaptured edits.
   */
  async #whileRewinding<T>(discovery: SourceDiscovery, paths: readonly string[], work: () => Promise<T>): Promise<T> {
    for (const path of paths) {
      discovery.rewinding.set(path, (discovery.rewinding.get(path) ?? 0) + 1);
      this.#touchSource(discovery, path);
    }
    try {
      return await work();
    } finally {
      for (const path of paths) {
        this.#touchSource(discovery, path);
        const remaining = (discovery.rewinding.get(path) ?? 1) - 1;
        if (remaining <= 0) discovery.rewinding.delete(path);
        else discovery.rewinding.set(path, remaining);
      }
    }
  }

  /** Each file to put back, or undefined when one may not be: unread, no longer what the edit left, or in a folder outside its checkout. */
  async #rollbackTargets(
    root: string,
    preimages: ReadonlyMap<string, Preimage>,
    after: ReadonlyMap<string, string | undefined>,
  ): Promise<RollbackTarget[] | undefined> {
    const targets: RollbackTarget[] = [];
    for (const [path, preimage] of preimages) {
      const target = await this.#rollbackTarget(root, path, preimage, after.get(path));
      if (target === undefined) return undefined;
      targets.push(target);
    }
    return targets;
  }

  async #rollbackTarget(root: string, path: string, preimage: Preimage, digestAfter: string | undefined): Promise<RollbackTarget | undefined> {
    const location = this.#sourceLocation(root, path);
    const current = await this.#readSource(root, path);
    if (location === undefined || !holdsEditText(current, digestAfter)) return undefined;
    return await this.#mayRecreate(root, location, preimage, current) ? { location, preimage, current } : undefined;
  }

  /** A file the edit deleted is created again only in a folder of the checkout that owns it. */
  async #mayRecreate(root: string, location: SourceLocation, preimage: Preimage, current: Source): Promise<boolean> {
    return current.deleted !== true || preimage.text === undefined || await this.#ownsFolder(root, location);
  }

  /**
   * Puts each target back, every file or none: when a write fails, what was already put back takes the edit's text again.
   * The files that stay rolled back, as putting them back failed too, or undefined when none did.
   */
  async #writeRollback(toolCallId: string, targets: readonly RollbackTarget[]): Promise<RollbackTarget[] | undefined> {
    const written: RollbackTarget[] = [];
    try {
      for (const target of targets.filter(target => target.current.text !== target.preimage.text)) {
        await this.#writeSource(target.location, target.preimage.text);
        written.push(target);
      }
      return written;
    } catch (error) {
      const stuck = await this.#undoRollback(toolCallId, written, error);
      return stuck.length === 0 ? undefined : stuck;
    }
  }

  async #undoRollback(toolCallId: string, written: readonly RollbackTarget[], error: unknown): Promise<RollbackTarget[]> {
    const stuck: RollbackTarget[] = [];
    let undoError: unknown;
    for (const target of written) {
      await this.#writeSource(target.location, target.current.text).catch((failure: unknown) => {
        stuck.push(target);
        undoError ??= failure;
      });
    }
    const kept = stuck.length === 0 ? "" : `; ${stuck.map(target => target.location.path).join(", ")} stay rolled back: ${errorMessage(undoError)}`;
    process.stderr.write(`rerail: could not roll back tool call ${toolCallId}: ${errorMessage(error)}${kept}\n`);
    return stuck;
  }

  /** The rollback is audited in `log` mode; that failing is logged, never a reason to lose what was rolled back. */
  async #auditRollback(discovery: SourceDiscovery, toolCallId: string, root: string, written: readonly RollbackTarget[]): Promise<void> {
    try {
      const edits = await this.#rolledBackEdits(discovery, root, written);
      // Every rolled-back file has its preimage (the edit's text), so nothing is left to recover. Rerail's own write: no
      // reader hands it as a change.
      this.#markHanded(discovery.root, edits);
      if (edits.length > 0) await this.#auditEdits(discovery, edits, ["edit", "function"], new Map(), "log");
    } catch (error) {
      process.stderr.write(`rerail: could not audit the rollback of tool call ${toolCallId}: ${errorMessage(error)}\n`);
    }
  }

  /** Each rolled-back file as Rerail's own write, from the edit's text: no walk reports it as an uncaptured edit. */
  async #rolledBackEdits(discovery: SourceDiscovery, root: string, written: readonly RollbackTarget[]): Promise<CodeRuleEdit[]> {
    const edits: CodeRuleEdit[] = [];
    for (const { location, current } of written) {
      const source = await this.#readSource(root, location.path);
      if (source === undefined) continue;
      this.#updateObservedSource(source);
      const edit = this.#editFromToolSource(source, current.text === undefined ? {} : { text: current.text });
      if (edit !== undefined) edits.push(edit);
    }
    return edits;
  }

  /** Whether a call other than `toolCallId`, begun and unfinished or still rewindable, covers any of `paths`. */
  #shared(toolCallId: string, paths: Iterable<string>): boolean {
    const others = [...this.#pending, ...this.#rewindable].flatMap(([id, edit]) => (id === toolCallId ? [] : [edit.preimages]));
    for (const path of paths) if (others.some(preimages => preimages.has(path))) return true;
    return false;
  }

  /** Whether the folder a file is to be created in lies in the checkout that owns the file. */
  async #ownsFolder(root: string, location: SourceLocation): Promise<boolean> {
    const owner = this.#owningCheckout(root, location.path);
    if (owner === undefined) return false;
    const folder = await realpath(dirname(location.absolute)).catch(() => undefined);
    return folder !== undefined && withinFolder(owner, folder);
  }

  /**
   * Replaces the file whole with `text`, written to a temporary file beside it and renamed over it, so a failed write
   * leaves the file as it was; a symlink or other non-regular file there is refused, never followed or replaced. An
   * existing file keeps its permissions. Without text the file is removed.
   */
  async #writeSource(location: SourceLocation, text: string | undefined): Promise<void> {
    if (text === undefined) {
      await unlink(location.absolute).catch((error: unknown) => {
        if (!hasErrorCode(error, "ENOENT")) throw error;
      });
      return;
    }
    const existing = await lstat(location.absolute).catch((error: unknown) => {
      if (error instanceof Error && "code" in error && error.code === "ENOENT") return undefined;
      throw error;
    });
    if (existing !== undefined && !existing.isFile()) throw new Error(`${location.path} is not a regular file`);
    const temporary = join(dirname(location.absolute), `.${basename(location.absolute)}.rerail-${randomBytes(6).toString("hex")}.tmp`);
    // A new file under a random name: O_CREAT with O_EXCL refuses a name that exists, which POSIX says includes a
    // symbolic link, so O_NOFOLLOW (which Windows lacks) would add nothing.
    const handle = await open(temporary, constants.O_WRONLY | constants.O_CREAT | constants.O_EXCL, 0o666);
    try {
      try {
        if (existing !== undefined) await handle.chmod(existing.mode & 0o7777);
        await handle.writeFile(text, "utf8");
      } finally {
        await handle.close();
      }
      // Retried on Windows while an editor, language server or scanner holds the file; a read-only file is replaced too.
      await renameWithRetry(temporary, location.absolute);
    } catch (error) {
      await unlink(temporary).catch(() => undefined);
      throw error;
    }
  }

  /**
   * Resolves after every requested walk has run, so the checkpoint's violations are delivered with this boundary; a walk
   * that outlasts the boundary's wait is reported pending, and what it finds reaches a later boundary.
   */
  async checkpoint(checkpoint: Extract<CodeRuleCheckpoint, "turn" | "final">): Promise<CodeRuleResponse> {
    const discovery = this.#requireDiscovery();
    const at = await this.#toolCallClock();
    discovery.toolCalls.finishAll(at, this.#callPrefix, new Set([...this.#background].map(id => this.#callKey(id))));
    // A call still open at the turn's end was interrupted: its result never checked it, so it names no write.
    this.#interruptClaims(at, this.#background);
    await this.#awaitDiscovery(discovery, checkpoint, checkpoint);
    await this.#noteIgnoreRules([]);
    // Once the edits queued so far reached the auditor, runs waiting for their checkout to go quiet start now.
    void this.#queue.then(() => this.#auditor.turnEnded?.());
    this.#assertDiscovery(discovery);
    return this.#discoveryResponse(discovery, checkpoint);
  }

  /**
   * A command the session left running in the background ended, or with no `toolCallId` every one it left running did:
   * from now on its writes are no longer the session's own.
   */
  async backgroundEnded(toolCallId?: string): Promise<void> {
    const discovery = this.#discovery;
    if (discovery === undefined) return;
    const at = await this.#toolCallClock();
    for (const id of toolCallId === undefined ? [...this.#background] : this.#background.has(toolCallId) ? [toolCallId] : []) {
      this.#background.delete(id);
      discovery.toolCalls.finish(this.#callKey(id), at);
      this.#finishClaim(id, at, "ok");
    }
  }

  async #reconcile(discovery: SourceDiscovery): Promise<readonly CodeRuleResponse[]> {
    const revision = this.#revision;
    this.refreshCodeRules();
    await this.#awaitDiscovery(discovery, "edit", "command");
    this.#assertDiscovery(discovery);
    return this.#revision === revision ? [] : [this.#lastResponse];
  }
  /** The auditor's `settleGeneratedEdits` once the bridge's queued work is done; with `steering`, the edits that may steer. */
  async settleGeneratedEdits(only?: "steering"): Promise<void> {
    this.#requireSession();
    await this.#queue;
    if (this.#auditor.settleGeneratedEdits !== undefined) {
      await this.#auditor.settleGeneratedEdits(only);
    } else {
      await this.#auditor.settle?.();
    }
  }

  /** The auditor's `settleUnwaitedChecks` once the bridge's queued work is done. */
  async settleUnwaitedChecks(): Promise<void> {
    this.#requireSession();
    await this.#queue;
    await this.#auditor.settleUnwaitedChecks?.();
  }

  /** The auditor's `settleRulesWarming`: the run of the rules this boundary's refresh started (`refreshCodeRules`). */
  async settleRulesWarming(): Promise<void> {
    await this.#auditor.settleRulesWarming?.();
  }

  /** Whether its wait for the edits that may steer waits for a walk's `log` edits too (the auditor's `steeringWaitsForLog`). */
  steeringWaitsForLog(): boolean {
    return this.#auditor.steeringWaitsForLog?.() === true;
  }

  async settle(): Promise<void> {
    this.#requireSession();
    await this.#queue;
    await this.#auditor.settle?.();
  }

  refreshCodeRules(): void {
    this.#auditor.refreshCodeRules?.(this.#registeredCheckouts(this.#reader?.members));
  }

  /** A shared walk asks one session's auditor about the checkouts of every session reading the folder. */
  #registeredCheckouts(members: readonly CodeRuleBridge[] = [this]): ReadonlySet<string> {
    if (members.length === 1) return members[0]!.#checkouts.registered();
    return new Set(members.flatMap(member => [...member.#checkouts.registered()]));
  }

  updateSettings(settings: Required<AuditSettings>): void {
    this.#auditor.updateSettings?.(settings);
  }

  async audit(input: Parameters<NonNullable<CodeRuleAuditor["audit"]>>[1]): Promise<readonly string[]> {
    const discovery = this.#requireDiscovery();
    const sessionId = this.#requireSession();
    if (this.#auditor.audit === undefined) throw new Error("Policy evaluator does not support scans");
    // Serialize the launch with edits, not the repository traversal with subsequent tool events.
    const { work } = await this.#enqueue(async () => {
      this.#assertDiscovery(discovery);
      return { work: this.#auditor.audit!(sessionId, input) };
    });
    return await work;
  }
  interrupt(options?: AuditorCloseOptions): void {
    this.#auditor.interrupt?.(options);
  }


  async close(options?: AuditorCloseOptions): Promise<void> {
    const discovery = this.#discovery;
    const reader = this.#reader;
    if (discovery === undefined || reader === undefined || discovery.cancelled || this.#closing === discovery) return;
    this.#closing = discovery;
    let unwatched: Promise<void> | undefined;
    if (reader.members.length === 1) {
      // The last session reading the folder: no session joins it from now on, and it stops. Cancelled before reporting
      // and before joining the operation queue: neither the report nor a blocked filesystem read may keep the walk going.
      this.#readers.drop(reader);
      discovery.cancelled = true;
      // A walk a boundary already gave up on is abandoned here: what it had not reached is never checked. No boundary
      // waits for the worktree walk, so one still due is always such a walk.
      if (sessionWalkAbandoned(discovery) || worktreeWalkAbandoned(discovery)) this.#reportDiscoveryPending("close");
      // No walk of the other worktrees reads through this session, or reaches it, any more.
      unwatched = discovery.worktrees.watch?.close();
      discovery.notices.close();
    }
    await this.#enqueue(async () => {
      if (this.#discovery !== discovery) return;
      if (discovery.cancelled) this.#shareOwnObservations(discovery);
      const at = await this.#toolCallClock();
      if (this.#sessionId !== undefined) this.#releaseClaims(at);
      // A call that reaches the closed session would begin a claim no close ends.
      this.#claimant = undefined;
      const left = this.#leaveReader(at);
      this.#sessionId = undefined;
      this.#forgetSession();
      await left;
      await unwatched;
      await this.#auditor.close(options);
    });
  }

  /**
   * Keeps only the session folder's own sources in the observations later sessions there start from. The other
   * worktrees' sources, and files tool calls wrote outside the folder, stay in them only while a session walks them:
   * the runtime keeps a folder's observations as long as it serves the folder, so with them every folder a session had
   * closed in held an observation of every file of every worktree, and the daemon's heap grew with those folders times
   * the files of all the repository's worktrees.
   */
  #shareOwnObservations(discovery: SourceDiscovery): void {
    const shared = this.#observations?.get(discovery.root);
    if (shared === undefined) return;
    // On the event loop, which every session's hooks wait on: no copy of the whole map before the filter.
    const own = new Map<string, ObservedSource>();
    for (const [path, source] of shared) if (inSessionFolder(discovery.worktrees.roots, path)) own.set(path, source);
    this.#observations?.set(discovery.root, own);
  }

  /**
   * Each source's text as the call begins, its preimage, which the session takes as what it observed of the source. A
   * source holding an edit made while the evaluator opened that no walk has checked yet (`#unobservedOpeningEdit`) gives
   * no text to read the call's edit against: the edit is read over its whole file, as the evaluator's first walk reads a
   * change it finds, so the earlier edit's lines are checked once, here, rather than taken as the source's earlier
   * state and never checked.
   */
  async #capturePreimages(discovery: SourceDiscovery, paths: readonly string[]): Promise<ReadonlyMap<string, Preimage>> {
    const root = discovery.root;
    const preimages = new Map<string, Preimage>();
    for (const configuredPath of [...paths].sort(compareDeterministicStrings)) {
      const source = await this.#readSource(root, configuredPath);
      if (source === undefined) continue;
      const preimage = await this.#unobservedOpeningEdit(discovery, source) ? { readError: CHANGED_IN_INITIAL_DISCOVERY } : preimageOf(source);
      this.#updateObservedSource(source);
      if (preimage !== undefined) preimages.set(source.path, preimage);
    }
    return preimages;
  }

  /**
   * Whether `source` holds an edit of a call answered while the evaluator opened, never begun, that no walk or call of
   * the session has observed: the call named the file and ran when it was last written (`ToolCallWindows.namedAt`), and
   * the session holds no observation of it. The evaluator's first walk would find the file changed during initial
   * discovery and check it whole; a capture taken as the file's earlier state would leave that walk nothing to find.
   */
  async #unobservedOpeningEdit(discovery: SourceDiscovery, source: Source): Promise<boolean> {
    if (this.#observedSource(source.path) !== undefined) return false;
    const stamp = await writtenAt(resolve(discovery.root, source.path));
    return stamp !== undefined && discovery.toolCalls.namedAt(source.path, stamp);
  }

  /**
   * The tool call's edits, each read against its preimage (`editPreimage`): the call's own, or the one its result
   * reports for its file. And the digest each secret-like source had before it, of which its start kept no copy, and
   * the sources whose edit was read against anything but the call's own capture.
   */
  async #readEdits(
    discovery: SourceDiscovery,
    pending: PendingEdit,
    reported: readonly ReportedPreimage[] | undefined,
  ): Promise<{ edits: CodeRuleEdit[]; uncaptured: Map<string, string>; notFromCapture: Set<string> }> {
    const root = discovery.root;
    const edits: CodeRuleEdit[] = [];
    const uncaptured = new Map<string, string>();
    const preimages: EditPreimages = {
      captured: pending.preimages, textEdits: pending.textEdits, reported: this.#locatedReports(root, reported ?? []), notFromCapture: new Set<string>(),
    };
    for (const configuredPath of [...pending.paths].sort(compareDeterministicStrings)) {
      const edit = await this.#readToolEdit(discovery, root, configuredPath, preimages, uncaptured);
      if (edit !== undefined) edits.push(edit);
    }
    return { edits, uncaptured, notFromCapture: preimages.notFromCapture };
  }

  /** Each of `reported` with its path as the session names its sources; one naming none the auditor takes is dropped. */
  #locatedReports(root: string, reported: readonly ReportedPreimage[]): ReportedPreimage[] {
    return reported.flatMap(entry => {
      const path = this.#sourceLocation(root, entry.path)?.path;
      return path === undefined ? [] : [{ ...entry, path }];
    });
  }

  /**
   * The edit of the source at `configuredPath`, read against its preimage (`editPreimage`): the call's own capture, or
   * what the tool's result reports for that source. Where its start captured nothing of the file, its "before" is the
   * text it was made on where that is certain (`certainEdit`), so the rules read the call's own lines; anywhere else
   * they read the whole text it left. A source whose edit is read against anything but its capture's text joins
   * `notFromCapture`. What the session last saw of the file is taken before reading it moves that sight on.
   */
  async #readToolEdit(
    discovery: SourceDiscovery,
    root: string,
    configuredPath: string,
    preimages: EditPreimages,
    uncaptured: Map<string, string>,
  ): Promise<CodeRuleEdit | undefined> {
    const source = await this.#readSource(root, configuredPath);
    if (source === undefined) return undefined;
    this.#touchSource(discovery, source.path);
    const captured = preimages.captured.get(source.path);
    const preimage = editPreimage(source, captured, reportedFor(preimages, source.path));
    if (!readAsCaptured(preimage, captured)) preimages.notFromCapture.add(source.path);
    const sight = this.#observedSource(source.path)?.digest;
    const edit = this.#readEdit(source, preimage);
    if (edit === undefined) return undefined;
    if (preimage === undefined) return editWithoutCapture(edit, preimages, sight);
    const prior = withheldPrior(edit, preimage);
    if (prior !== undefined) uncaptured.set(edit.path, prior);
    return edit;
  }

  /**
   * Queues a pass of the reader `discovery` for `checkpoint`, of the whole folder with `whole`, and resolves once the
   * reader is idle, i.e. every pass requested so far has run. A pass runs through the session reading the folder then
   * (`#runDiscovery`), whichever session asked: asks that come while one is running are the next pass's, together.
   */
  #requestDiscovery(discovery: SourceDiscovery, checkpoint: DiscoveryCheckpoint, whole = false): Promise<void> {
    if (discovery.cancelled) return Promise.resolve();
    discovery.requested = strongerCheckpoint(checkpoint, discovery.requested);
    if (whole) discovery.wholeAsked = true;
    // The traversal never occupies #queue. Only completed snapshots join ordered tool revisions.
    discovery.idle ??= this.#runDiscovery(discovery);
    return discovery.idle;
  }

  /**
   * Requested walks, waited for at most `#discoveryWaitMs`; one that outlasts it is reported pending at `boundary`. The
   * reader of the session folder walks, and so does the reader of each other checkout the session works in where
   * another session's reader reads it (`#otherReaders`): a call that ran there is checked at its result, at the
   * session's own boundary. A turn or final checkpoint needs a whole scan that has not started yet: even an in-flight
   * scan may have already listed a folder whose permissions have changed.
   */
  async #awaitDiscovery(
    discovery: SourceDiscovery,
    checkpoint: DiscoveryCheckpoint,
    boundary: Exclude<DiscoveryPendingBoundary, "close">,
  ): Promise<void> {
    const budget = Promise.withResolvers<boolean>();
    const timer = waitTimer(this.#discoveryWaitMs, () => budget.resolve(false));
    const asked = (reader: SourceDiscovery): Promise<void> =>
      this.#requestDiscovery(reader, checkpoint, checkpoint !== "edit" && !reader.wholePreparing);
    try {
      const walks = Promise.all([discovery, ...this.#otherReaders(discovery)].map(asked));
      const walked = await Promise.race([walks.then(() => true), budget.promise]);
      if (!walked && !discovery.cancelled) {
        discovery.pendingReported = true;
        this.#reportDiscoveryPending(boundary);
      }
    } finally {
      clearTimeout(timer);
    }
  }

  /**
   * The readers of the other checkouts the session works in (`checkouts`) that another session's reader reads: their
   * walks of the other worktrees leave those checkouts to them (`#syncWorktrees`).
   */
  #otherReaders(discovery: SourceDiscovery): SourceDiscovery[] {
    const others: SourceDiscovery[] = [];
    for (const checkout of this.#checkouts.registered()) {
      const reader = this.#readers.at(checkout)?.state;
      if (reader !== undefined && reader !== discovery && !reader.cancelled) others.push(reader);
    }
    return others;
  }

  /**
   * Has the pass after the one running read the folder whole: the session it ran through left, and what it took of the
   * notices is gone with it.
   */
  #askWhole(discovery: SourceDiscovery): void {
    discovery.requested = strongerCheckpoint("edit", discovery.requested);
    discovery.wholeAsked = true;
  }

  /** Recording a boundary that answered before its shell-write check is best-effort: it never fails the boundary. */
  #reportDiscoveryPending(boundary: DiscoveryPendingBoundary): void {
    reportBestEffort(() => this.#onDiscoveryPending?.(boundary));
  }

  /**
   * Tells `onDiscoveryGaps` the first `MAX_TOLD_AT_ONCE` of the walks' gaps (`walkGaps`) the record does not hold
   * (`#untold`), in one call, best-effort too: it never fails the checkpoint. A gap is held once the call returned; when
   * it throws, the next checkpoint tells the same gaps again, so a database that refuses writes costs one failed write
   * and one log line a boundary, and loses nothing. Nothing is done once the record holds all it will (`UNTOLD_KEY`).
   */
  #tellGaps(boundary: DiscoveryGap["boundary"], discovery: SourceDiscovery): void {
    const record = this.#onDiscoveryGaps;
    if (record === undefined || this.#toldGaps.has(UNTOLD_KEY)) return;
    const untold = this.#untoldOf(boundary, walkGaps(discovery));
    if (untold.size === 0 || !reportBestEffort(() => record([...untold.values()]))) return;
    for (const key of untold.keys()) this.#toldGaps.add(key);
  }

  /** The first `MAX_TOLD_AT_ONCE` of `gaps` not yet told (`#untold`), by key; none the walk could not yet judge (`WalkGap.unrecorded`). */
  #untoldOf(boundary: DiscoveryGap["boundary"], gaps: readonly WalkGap[]): Map<string, DiscoveryGap> {
    const untold = new Map<string, DiscoveryGap>();
    for (const gap of gaps) {
      if (untold.size === MAX_TOLD_AT_ONCE) break;
      const told = gap.unrecorded === true ? undefined : this.#untold(toldGap(boundary, this.#namedGap(gap)), untold);
      if (told !== undefined) untold.set(told.key, told);
    }
    return untold;
  }

  /** `gap` with its place as the session names it. */
  #namedGap(gap: WalkGap): WalkGap {
    return gap.path === undefined || this.#folderPaths.same ? gap : { ...gap, path: this.#folderPaths.toSession(gap.path) };
  }

  /**
   * Starts what the record of `sessionId` holds over (`recordedDiscoveryGaps`): the record's bound and its once per place
   * are the session's, whatever bridge or daemon serves it. A record that cannot be read starts empty, as a new one does.
   */
  #readToldGaps(sessionId: string): void {
    this.#toldGaps.clear();
    try {
      for (const gap of this.#recordedDiscoveryGaps?.(sessionId, MAX_TOLD_GAPS + 1) ?? []) this.#toldGaps.add(gapKey(gap.path, reasonKind(gap.reason)));
    } catch (error) {
      process.stderr.write(`rerail: reading the places a session's record holds failed: ${errorMessage(error)}\n`);
    }
  }

  /**
   * The session folder's ignore rule files and its checkouts' as they are when it opens, while their changes are reported;
   * Git is asked about them through the session's reads, `git`.
   */
  async #openIgnoreRules(root: string, git: GitReads): Promise<IgnoreRuleFiles | undefined> {
    if (this.#onIgnoreRulesChanged === undefined) return undefined;
    try {
      return await IgnoreRuleFiles.open(root, this.#auditor.ignoreRuleRoots?.() ?? [], git);
    } catch (error) {
      process.stderr.write(`rerail: cannot read Git's ignore rule files for ${root}: ${errorMessage(error)}\n`);
      return undefined;
    }
  }

  /**
   * Reports what made Git's ignore rules ignore more since the last look: each ignore file a finished tool edit's
   * `paths` name, each `.gitignore` a walk found changed, then each exclude file. Best-effort: it never fails the boundary.
   */
  async #noteIgnoreRules(paths: readonly string[]): Promise<void> {
    const files = await this.#ignoreRules;
    const report = this.#onIgnoreRulesChanged;
    if (files === undefined || report === undefined) return;
    const observed = [...this.#walkedIgnoreChanges];
    this.#walkedIgnoreChanges.clear();
    let changes: IgnoreRulesChange[];
    try {
      changes = await files.changes({ named: paths, observed }, this.#auditor.ignoreRuleRoots?.() ?? []);
    } catch (error) {
      process.stderr.write(`rerail: cannot read Git's ignore rule files: ${errorMessage(error)}\n`);
      return;
    }
    for (const change of changes) reportBestEffort(() => report({ ...change, path: this.#folderPaths.toSession(change.path) }));
  }

  /** Takes what the ignore files among a tool edit's `paths` hold before it runs as their baseline; best-effort. */
  async #rememberIgnoreFiles(paths: readonly string[]): Promise<void> {
    const files = await this.#ignoreRules;
    if (files === undefined || paths.length === 0) return;
    await files.remember(paths).catch((error: unknown) => {
      process.stderr.write(`rerail: cannot read Git's ignore rule files: ${errorMessage(error)}\n`);
    });
  }

  /**
   * Hands a walk's `.gitignore` files to the session's ignore rule files: one a walk first sees (its baseline, a
   * worktree's first walk) is remembered as it is, and one new, changed or gone since the walk before is looked at by
   * the next boundary. A `.gitignore` Git ignores is walked too, so one that ignores itself (`*`) is seen.
   */
  async #noteWalkedIgnoreFiles(discovery: SourceDiscovery, walk: WalkStart, current: ReadonlyMap<string, Source>): Promise<void> {
    if (this.#onIgnoreRulesChanged === undefined) return;
    const first: string[] = [];
    for (const path of walkedPaths(walk, current)) {
      const seen = this.#walkedIgnoreFile(discovery, walk, current, path);
      if (seen === undefined) continue;
      if (seen === "first" && !(await writtenThisSession(discovery, walk, path))) first.push(path);
      else this.#walkedIgnoreChanges.add(path);
    }
    await this.#rememberIgnoreFiles(first);
  }

  /** How the walk saw `path`, when it is a `.gitignore` the walk answers for: for the first time, or changed since. */
  #walkedIgnoreFile(discovery: SourceDiscovery, walk: WalkStart, current: ReadonlyMap<string, Source>, path: string): "first" | "changed" | undefined {
    if (basename(path) !== GITIGNORE || !walkAnswersFor(discovery, walk, path)) return undefined;
    const before = walk.previous.get(path);
    if (this.#baselinePath(discovery, path, before, walk.baseline)) return "first";
    return before?.stamp === current.get(path)?.stamp ? undefined : "changed";
  }

  /** Reports each file of a finished tool edit that no rule checked because Git ignores it; best-effort, file by file. */
  #reportIgnoredEdits(root: string, paths: readonly string[]): void {
    const report = this.#onIgnoredEdit;
    if (report === undefined) return;
    for (const configuredPath of [...paths].sort(compareDeterministicStrings)) {
      reportBestEffort(() => {
        const edit = this.#ignoredEditOf(root, configuredPath);
        if (edit !== undefined) report(edit);
      });
    }
  }

  /**
   * A tool edit's `configuredPath` when no rule checked it because Git ignores it, named as the session names its files;
   * undefined when it was checked, or no rule reads it.
   */
  #ignoredEditOf(root: string, configuredPath: string): IgnoredEdit | undefined {
    const path = sessionRelativePath(root, configuredPath);
    const match = path === undefined ? undefined : this.#auditor.ignoredEdit?.(path);
    if (path === undefined || match === undefined) return undefined;
    const source = match.source ?? undefined;
    const folder = resolve(root, this.#folderPaths.toReader("."));
    return { path: this.#folderPaths.toSession(path), line: match.line, pattern: match.pattern, ...(source === undefined ? {} : { source: shownIgnoreFile(folder, source) }) };
  }

  /** Runs the passes asked for, each through the session reading the folder as it begins (`#readingOf`). */
  async #runDiscovery(discovery: SourceDiscovery): Promise<void> {
    try {
      for (let reading = this.#readingOf(discovery); reading !== undefined && !discovery.cancelled && discovery.requested !== undefined; reading = this.#readingOf(discovery)) {
        try {
          await reading.#discoveryPass(discovery);
        } catch (error) {
          await reading.#recordDiscoveryError(discovery, error);
        }
      }
    } finally {
      discovery.idle = undefined;
      discovery.pendingReported = false;
      const reading = this.#readingOf(discovery);
      if (reading !== undefined) reading.#scheduleWorktreeWalk(discovery);
    }
  }

  /**
   * The session the reader `discovery` reads through: the first of those sharing it still open, whose auditor names the
   * files a walk reads. Undefined once every one left.
   */
  #readingOf(discovery: SourceDiscovery): CodeRuleBridge | undefined {
    const reader = this.#readers.at(discovery.root);
    return reader?.state === discovery ? reader.members[0] : undefined;
  }

  async #recordDiscoveryError(discovery: SourceDiscovery, error: unknown): Promise<void> {
    const gaps = await this.#failedWalkGaps(error);
    if (this.#discovery === discovery && !discovery.cancelled) discovery.gaps = gaps;
  }

  /**
   * The gap of a walk that failed whole with `error`. One that failed on an EPERM naming a path is looked at again
   * (`lookedAgain`), unless the record holds such a gap (`#holdsRefusal`): when the path is gone or its delete pending, it
   * was being removed, and the gap is said but never recorded.
   */
  async #failedWalkGaps(error: unknown): Promise<readonly WalkGap[]> {
    const gap: WalkGap = { reason: errorMessage(error) };
    const refused = refusedPath(error);
    if (refused === undefined || !hasErrorCode(error, "EPERM") || this.#holdsRefusal(undefined)) return [gap];
    return (await lookedAgain({ path: "", refused, examined: false })) === "there" ? [gap] : [{ ...gap, unrecorded: true }];
  }

  /**
   * Whether the record holds the EPERM gap of `path` (a walk that failed whole when it is undefined), or holds all it will
   * (`UNTOLD_KEY`): a refusal there is a gap, as the record already says, and is not looked at again.
   */
  #holdsRefusal(path: string | undefined): boolean {
    return this.#toldGaps.has(UNTOLD_KEY) || this.#toldGaps.has(gapKey(path, "EPERM"));
  }

  /**
   * The other checkouts the sessions reading the folder work in as they are now (`checkouts`), each relative to the
   * folder in `WorktreeDiscovery.roots`. A reached checkout whose folder is gone is released, even if another reader
   * owns its walk. Of the remaining checkouts, this walk reads those that may run rules and have no reader of their
   * own. One first seen now is a baseline but for what changed since the session opened, which Git's verdicts judge.
   * One gone took its files with it, and none of them is an edit.
   */
  #syncWorktrees(discovery: SourceDiscovery): readonly string[] {
    const worktrees = this.#worktreesForWalk(discovery);
    const current = new Set(worktrees.map(worktree => sessionPath(discovery.root, worktree)));
    const { roots, fresh, listed } = discovery.worktrees;
    for (const worktree of current) {
      if (roots.has(worktree)) continue;
      fresh.add(worktree);
      listed.set(worktree, Symbol(worktree));
    }
    const removed = new Set([...discovery.worktrees.roots].filter(worktree => !current.has(worktree)));
    if (removed.size > 0) this.#forgetWorktrees(discovery, removed);
    discovery.worktrees.roots = current;
    return worktrees;
  }

  #worktreeCandidates(discovery: SourceDiscovery): string[] {
    const { root } = discovery;
    const registered = this.#registeredCheckouts(this.#membersOf(discovery));
    if (registered.size === 0) return [];
    const own = this.#owningCheckout(root, "");
    return [...registered].filter(checkout => checkout !== root && checkout !== own);
  }

  #readsReachedCheckout(root: string, checkout: string): boolean {
    if (this.#readers.reads(checkout)) return false;
    return this.#auditor.workingCheckout?.(sessionPath(root, join(checkout, CALL_FOLDER_PROBE))) === checkout;
  }

  #worktreesForWalk(discovery: SourceDiscovery): string[] {
    const { root } = discovery;
    const worktrees: string[] = [];
    const gone = new Set<string>();
    for (const checkout of this.#worktreeCandidates(discovery)) {
      const state = worktreeFolder(checkout);
      if (state === "gone") gone.add(checkout);
      if (state === "present" && this.#readsReachedCheckout(root, checkout)) worktrees.push(checkout);
    }
    if (gone.size > 0) releaseCheckouts(gone, "missing");
    return worktrees;
  }

  #releasedForWalk(discovery: SourceDiscovery): Map<string, Array<readonly [CodeRuleBridge, symbol]>> {
    const released = new Map<string, Array<readonly [CodeRuleBridge, symbol]>>();
    for (const member of this.#membersOf(discovery)) {
      if (member.#releasedCheckouts.size === 0) continue;
      const registered = member.#checkouts.registered();
      for (const [checkout, release] of member.#releasedCheckouts) {
        // A call may already have reached the returned checkout.
        if (registered.has(checkout)) member.#releasedCheckouts.delete(checkout);
        else appendToGroup(released, checkout, [member, release]);
      }
    }
    return released;
  }

  /** Check only the released paths. A late answer can neither register a checkout nor start another probe. */
  async #restoreCheckouts(discovery: SourceDiscovery): Promise<void> {
    const released = this.#releasedForWalk(discovery);
    const candidates = released.entries();
    const { probing } = discovery.worktrees;
    let ended = false;
    const done = (): boolean => ended || this.#abandoned(discovery);
    const probe = async (): Promise<void> => {
      for (const [checkout, holders] of candidates) {
        if (done()) return;
        if (probing.has(checkout)) continue;
        probing.add(checkout);
        try {
          if (await this.#placeReturned(checkout, done) && !done()) this.#restoreCheckout(discovery, checkout, holders);
        } finally {
          probing.delete(checkout);
        }
      }
    };
    const length = Math.min(released.size, OBSERVATION_CONCURRENCY - probing.size);
    const probes = Promise.all(Array.from({ length }, probe)).catch(error => {
      if (!done()) discovery.worktrees.gaps = [{ reason: errorMessage(error) }];
    });
    await settledOrAfter(probes, RETURN_WAIT_MS);
    ended = true;
  }

  async #placeReturned(checkout: string, done: () => boolean): Promise<boolean> {
    try {
      if (!(await stat(checkout)).isDirectory() || done()) return false;
      await this.#placeReached?.(checkout);
      return true;
    } catch {
      return false;
    }
  }

  #restoreCheckout(discovery: SourceDiscovery, checkout: string, released: ReadonlyArray<readonly [CodeRuleBridge, symbol]>): void {
    const probe = sessionPath(discovery.root, join(checkout, CALL_FOLDER_PROBE));
    this.#auditor.refreshOwners?.([probe]);
    if (this.#auditor.workingCheckout?.(probe) !== checkout) return;
    for (const [member, release] of released) member.#registerReturned(checkout, release);
  }

  #registerReturned(checkout: string, release: symbol): void {
    if (this.#closing !== undefined || this.#releasedCheckouts.get(checkout) !== release) return;
    this.#checkouts.register(checkout);
    this.#releasedCheckouts.delete(checkout);
  }

  #forgetPrunedReturns(discovery: SourceDiscovery, removed: (path: string) => boolean): void {
    for (const member of this.#membersOf(discovery)) {
      const released = member.#releasedCheckouts;
      for (const root of released.keys()) if (removed(root)) released.delete(root);
    }
  }

  /** Git can prune between walks. Invalidate the listing now so an outstanding walk cannot hand back old files. */
  #releaseRemovedWorktrees(discovery: SourceDiscovery, removed: (path: string) => boolean): void {
    const registered = this.#registeredCheckouts(this.#membersOf(discovery));
    const gone = new Set([...registered].filter(root => removed(root) && !withinCheckout(root, discovery.root)));
    if (gone.size === 0) return;
    const contains = (path: string): boolean => removed(resolve(discovery.root, path));
    const walked = new Set([...discovery.worktrees.roots].filter(contains));
    if (walked.size > 0) {
      this.#forgetWorktrees(discovery, walked);
      discovery.worktrees.roots = new Set([...discovery.worktrees.roots].filter(path => !walked.has(path)));
    }
    this.#forgetReached(discovery, gone, contains);
  }

  #forgetReached(discovery: SourceDiscovery, gone: ReadonlySet<string>, contains: (path: string) => boolean): void {
    for (const member of this.#membersOf(discovery)) member.#releaseCheckouts(gone, contains);
    for (const paths of [discovery.observed, discovery.versions, discovery.heads, discovery.unmerged]) {
      for (const path of paths.keys()) if (contains(path)) paths.delete(path);
    }
    discovery.passedCheckouts = new Set([...discovery.passedCheckouts].filter(path => !contains(path)));
    this.#readers.forgetHanded(contains);
    discovery.readUnmerged.forget(gone);
    discovery.worktrees.watch?.forgetIndexes(gone);
  }

  #releaseCheckouts(gone: ReadonlySet<string>, contains: (path: string) => boolean): void {
    this.#releaseRegistrations(gone);
    for (const paths of [this.#agentsOfPath, this.#adopted]) {
      for (const path of paths.keys()) if (contains(path)) paths.delete(path);
    }
    this.#forgetRemovedTexts(contains);
  }

  #releaseRegistrations(gone: ReadonlySet<string>): void {
    const registered = this.#checkouts.registered();
    for (const checkout of gone) {
      if (this.#checkouts.unregister !== undefined && registered.has(checkout)) {
        this.#releasedCheckouts.set(checkout, Symbol());
        this.#checkouts.unregister(checkout);
      }
      this.#ownAuditor.forgetCheckout?.(checkout);
    }
  }

  #clearHeldNames(contains: (path: string) => boolean): void {
    for (const path of this.#heldNames) if (contains(path)) this.#heldNames.delete(path);
  }

  #forgetRemovedTexts(contains: (path: string) => boolean): void {
    // An auditor without checkout release still holds the file. Keep its name, not its text, for a replacement log.
    const forgets = this.#ownAuditor.forgetCheckout !== undefined;
    if (forgets) this.#clearHeldNames(contains);
    for (const [path, entry] of this.#texts) {
      if (!contains(path)) continue;
      if (!forgets && HELD_BY_EVALUATOR[entry.origin]) this.#heldNames.add(path);
      this.#dropText(path, entry);
    }
  }

  /**
   * Lets go of the checkouts the session no longer walks (gone, or no longer running rules), and of the checkouts inside
   * them: their files, their marks, and the `HEAD` and unmerged entries the walks kept of them. The session folder's
   * walk reads every kept `HEAD` outside the worktrees (`#readCheckouts`), and one whose checkout is gone asks Git, one
   * Git start at a time, inside the walk a shell command's result waits for. A walk that began before takes nothing it
   * read of one, even when a checkout stands at its path again by then (`walkHeld`).
   */
  #forgetWorktrees(discovery: SourceDiscovery, removed: ReadonlySet<string>): void {
    const { fresh, listed, unchecked } = discovery.worktrees;
    for (const worktree of removed) {
      fresh.delete(worktree);
      listed.delete(worktree);
      unchecked.delete(worktree);
    }
    for (const path of this.#observed.keys()) if (underBaselineRoot(removed, path)) this.#observed.delete(path);
    forgetSnapshots(discovery, removed);
    this.#worktreeView.forget(removed);
  }

  /**
   * Asks for a walk of the other worktrees, behind the reader's own walk and never in its way: a command does not wait
   * for it, and what it finds steers the agent it is attributed to at a later answer (`#handWalkEdits`). The walk is
   * shared with every reader watching those worktrees (`WorktreeWalks`). A boundary that comes before the next walk is
   * due sets a timer rather than dropping it, and one that comes while a walk runs has it walk again after, so the last
   * write of a turn is still seen.
   */
  #scheduleWorktreeWalk(discovery: SourceDiscovery): void {
    if (discovery.cancelled || this.#auditor.workingCheckout === undefined) return;
    discovery.worktrees.watch ??= this.#watchWorktrees(discovery);
    discovery.worktrees.watch.request();
  }

  /** The session's watch of the shared walk of other worktrees. */
  #watchWorktrees(discovery: SourceDiscovery): WorktreeWatch {
    // Through the session reading the folder as each walk begins: the one that made the watch may have left.
    return this.#sharedWorktreeWalks().watch({
      clock: filesystemClock,
      prepare: () => {
        const reading = this.#readingOf(discovery);
        return reading === undefined ? undefined : reading.#prepareWorktreeWalk(discovery);
      },
      start: () => {
        const reading = this.#readingOf(discovery);
        return reading === undefined ? undefined : reading.#startWorktreeWalk(discovery);
      },
    });
  }

  #watchSessionFolder(discovery: SourceDiscovery): void {
    const walks = this.#worktreeWalks;
    // Borrow the fallback watch without keeping the scanner. It can retire before the session joins the shared walk.
    const watch = this.#sessionWatch !== undefined
      ? this.#sessionWatch()
      : (typeof walks === "function" ? walks() : walks)?.sessionWatch();
    discovery.notices.use(watch);
  }

  #sharedWorktreeWalks(): WorktreeWalks {
    // A walk given as a function is taken now, at the first walk, so the repository's walk this session joins is the one
    // its other sessions watch then, not one dropped since the session opened.
    if (typeof this.#worktreeWalks === "function") this.#worktreeWalks = this.#worktreeWalks();
    this.#worktreeWalks ??= new WorktreeWalks(this.#worktreeWalkGapMs === undefined ? {} : { gapMs: this.#worktreeWalkGapMs });
    return this.#worktreeWalks;
  }

  #sharedClaims(): RepositoryClaims {
    if (typeof this.#claims === "function") this.#claims = this.#claims();
    this.#claims ??= new RepositoryClaims();
    return this.#claims;
  }

  #prepareWorktreeWalk(discovery: SourceDiscovery): Promise<void> | undefined {
    if (this.#abandoned(discovery) || !this.#membersOf(discovery).some(member => member.#releasedCheckouts.size > 0)) return undefined;
    return this.#restoreCheckouts(discovery);
  }

  /**
   * The session's part in a walk of the other checkouts it works in as it begins: the checkouts it watches now, and what
   * it takes the walk's findings against. Undefined once the session has closed, or when they cannot be told.
   */
  #startWorktreeWalk(discovery: SourceDiscovery): WatcherWalk | undefined {
    if (this.#abandoned(discovery)) return undefined;
    let worktrees: readonly string[];
    try {
      worktrees = this.#syncWorktrees(discovery);
    } catch (error) {
      discovery.worktrees.gaps = [{ reason: errorMessage(error) }];
      return undefined;
    }
    const start: WorktreeStart = {
      worktrees: new Set(discovery.worktrees.roots), listed: new Map(discovery.worktrees.listed), versions: new Map(discovery.versions),
      callsEnded: discovery.toolCalls.ends,
    };
    const rules = { current: false };
    return {
      worktrees: new Set(worktrees),
      checkout: this.#owningCheckout(discovery.root, ""),
      firstSight: new Set(worktrees.filter(worktree => this.#firstSightAtStart(discovery, sessionPath(discovery.root, worktree)))),
      startedAt: discovery.startedAt,
      heads: new Set([...discovery.heads.keys()].filter(root => inWorktrees(discovery, root))),
      unmerged: new Set([...discovery.unmerged.keys()].filter(root => inWorktrees(discovery, root))),
      scan: request => this.#scanWorktree(discovery, request, rules),
      holdsRefusal: (root, path) => this.#holdsRefusal(inWorktree(sessionPath(discovery.root, root), path === "." ? "" : path)),
      firstSightTakes: root => this.#firstSightTakes(discovery, root),
      take: (walk, inTurn) => this.#takeWorktreeWalk(discovery, { start, walk, inTurn }),
    };
  }

  /**
   * Waits for the session folder's walk in flight, if any, and every pass a boundary asked for meanwhile, however long
   * they outlast the boundary's wait: what the walk met is then on the session.
   */
  async settleWalk(): Promise<void> {
    await this.#discovery?.idle;
  }

  /**
   * Waits for the worktree walk in flight or timed, if any, any walk a boundary asked for meanwhile, and their taking; a
   * walk this session asked for that waits out its gap starts at once (`WorktreeWatch.settled`).
   */
  async settleWorktreeWalk(): Promise<void> {
    await this.#discovery?.worktrees.watch?.settled();
  }

  async #discoveryPass(discovery: SourceDiscovery): Promise<void> {
    const checkpoint = discovery.requested!;
    const wholeAsked = discovery.wholeAsked;
    discovery.requested = undefined;
    discovery.wholeAsked = false;
    try {
      await withGitSearch(() => this.#walkSources(discovery, checkpoint, wholeAsked));
    } finally {
      discovery.wholePreparing = false;
    }
  }

  /**
   * One walk of the reader's folder; the walk of the other checkouts its sessions work in is shared
   * (`#scheduleWorktreeWalk`), and neither changes what the other owns. A pass for a command's result reads only the
   * paths the folder's change notices named since the last pass when they vouch for the rest (`SessionNotices`); a
   * pass a turn's end asked whole (`wholeAsked`), and every one the notices cannot vouch for, reads the whole folder.
   */
  async #walkSources(discovery: SourceDiscovery, checkpoint: DiscoveryCheckpoint, wholeAsked: boolean): Promise<void> {
    const whole = readsWholeFolder(discovery, wholeAsked);
    // Start the watch with the baseline so its follow-up pass can confirm the Linux folder watches before a command result needs them.
    this.#watchSessionFolder(discovery);
    // Read beside the walk, as the pass begins: Git names the files once a session, so a whole pass, the session's
    // first among them, never waits for it; one that may read by notices waits, for files Git has named.
    const ignores = discovery.ignoreFiles.ignoresOf(discovery.git, discovery.root);
    // Taken before the walk: a write made from here on is a notice for the next pass.
    const reads = discovery.notices.begin(whole, whole ? undefined : await ignores);
    discovery.wholePreparing = reads.whole;
    const worktrees = this.#syncWorktrees(discovery);
    const start: WalkStart = {
      inSession: true, pass: ++discovery.passes, baseline: !discovery.baselineComplete, checkpoint, worktrees: new Set(discovery.worktrees.roots),
      previous: new Map(this.#observed), versions: new Map(discovery.versions),
      // Read before the walk, so a move or conflict the walk only partly saw is still one to the next.
      ...await this.#readCheckouts(discovery),
      callsEnded: discovery.toolCalls.ends,
      commandSince: discovery.baselineComplete ? discovery.toolCalls.commandSince(discovery.toolCalls.ends) : undefined,
      observedAt: await filesystemClock(),
    };
    discovery.wholePreparing = false;
    const { walk, scan, seen } = await this.#scanPass(discovery, start, worktrees, reads);
    if (this.#abandoned(discovery)) return;
    await this.#applyWalk(discovery, walk, scan);
    // Only once applied: a pass whose audit failed leaves the next to read whole, which finds its changes again.
    discovery.notices.ended(seen, { linked: reads.linked, files: scan.sources.size }, await ignores);
    passAfterBaseline(discovery, walk, checkpoint, wholeAsked);
  }

  #abandoned(discovery: SourceDiscovery): boolean {
    return discovery.cancelled || this.#discovery !== discovery;
  }

  /**
   * The scan of a pass: of the paths `reads` names, else, or when one of them is a folder now, of the whole folder,
   * with what the whole walk walked into and left out (`seen`), which the next notices are weighed against. Each
   * traversal asks a view of its own, which the walk it returns keeps (`WalkStart.view`).
   */
  async #scanPass(
    discovery: SourceDiscovery,
    walk: WalkStart,
    worktrees: readonly string[],
    reads: SessionReads,
  ): Promise<{ walk: WalkStart; scan: SourceScan; seen?: WorktreeRead }> {
    if (!reads.whole) {
      const noticing: WalkStart = { ...walk, view: this.#auditor.walkView?.(discovery.root) };
      const noticed = await this.#scanNoticed(discovery, noticing, reads);
      if (noticed !== undefined) return { walk: { ...noticing, noticed: reads.paths }, scan: noticed };
      // The whole walk notes each linked file again: counted twice, they could reach the bound they are under.
      reads.linked.restart();
    }
    const whole: WalkStart = { ...walk, view: this.#auditor.walkView?.(discovery.root) };
    const scan = await this.#scanSources(discovery, whole, worktrees, reads.linked);
    return { walk: whole, scan, seen: scan.seen };
  }

  async #scanSources(
    discovery: SourceDiscovery,
    walk: WalkStart,
    worktrees: readonly string[],
    linked: LinkedFiles,
  ): Promise<SourceScan & { readonly seen: WorktreeRead }> {
    // An earlier session's baseline of this workspace lets unchanged sources skip the read.
    const seed = walk.baseline ? this.#observations?.get(discovery.root) : undefined;
    const scan = { ...emptyScan(), linked, seen: { folders: new Set<string>(), leftOut: new Set<string>() } };
    await this.#observeSources({
      ...this.#sessionTraversal(discovery, walk, scan),
      previousSources: seed === undefined ? walk.previous : new Map([...seed, ...walk.previous]),
      stack: [discovery.root], roots: new Set([discovery.root, ...worktrees]),
    });
    // Read off the lane, as the scan is, so tool calls are not held up behind it.
    await this.#readFirstSeenTexts(discovery, walk, scan);
    await this.#readPassedCheckouts(discovery, walk, scan);
    return scan;
  }

  /**
   * A traversal of the session folder for `walk` into `scan`, from no folder yet. A pass of noticed paths reads each
   * file as the whole walk does, so a file a shell command of the session may be writing as it is read gets the same
   * stamp in both (`stampOfRead`).
   */
  #sessionTraversal(discovery: SourceDiscovery, walk: WalkStart, scan: SourceScan): SourceWalk {
    return {
      discovery, checkoutOf: path => this.#owningCheckout(discovery.root, path), observedAt: walk.observedAt,
      previousSources: walk.previous,
      captureChanges: !walk.baseline,
      commandRuns: () => discovery.toolCalls.commandSince(walk.callsEnded) !== undefined,
      leftToCommand: leftToCommand(walk.commandSince),
      baselineRoots: discovery.baselineRoots,
      buffers: new WalkReadBuffers(MAX_SOURCE_BYTES + 1),
      scan,
      stack: [], roots: new Set([discovery.root]),
      gitCommon: once(() => gitCommonFolder(this.#owningCheckout(discovery.root, "") ?? discovery.root)),
      view: walk.view ?? this.#auditor,
      held: path => this.#holdsRefusal(path),
      withdrawn: discovery.withdrawn,
    };
  }

  /**
   * Reads only the paths of `reads`, which the session folder's change notices named since the last pass and the linked
   * files (`SessionNotices`), each as the whole walk reads a file: every other file is as the last pass saw it.
   * Undefined when one of them is a folder now or cannot be looked at, which only a whole walk reads.
   */
  async #scanNoticed(discovery: SourceDiscovery, walk: WalkStart, reads: NoticedReads): Promise<SourceScan | undefined> {
    const traversal = this.#sessionTraversal(discovery, walk, { ...emptyScan(), linked: reads.linked });
    if (!(await this.#readNoticedPaths(discovery, walk, traversal, reads))) return undefined;
    const { scan } = traversal;
    for (const source of scan.sources.values()) recordReadError(scan, source);
    await this.#readFirstSeenTexts(discovery, walk, scan);
    return scan;
  }

  /**
   * Reads each path of `reads` this session folder's walk answers for, in waves as the whole walk reads files
   * (`#observeSources`); false when one of them only a whole walk reads.
   */
  async #readNoticedPaths(discovery: SourceDiscovery, walk: WalkStart, traversal: SourceWalk, reads: NoticedReads): Promise<boolean> {
    const answered = [...reads.paths].filter(([path]) => walkAnswersFor(discovery, walk, path));
    while (!discovery.cancelled && answered.length > 0) {
      const wave = answered.splice(-OBSERVATION_CONCURRENCY);
      const read = await Promise.all(wave.map(async ([path, how]) => await this.#readNoticed(traversal, path, how)));
      if (read.includes(false)) return false;
    }
    // A folder that failed, or one found where a file was, is the whole walk's to read; so is a file that refused its
    // read with EPERM, which only a whole walk looks at again (`judgeRefusals`).
    return traversal.stack.length === 0 && traversal.scan.failedRoots.size === 0 && traversal.refusals === undefined;
  }

  /**
   * Reads `path` (session-relative) as the whole walk reads a file it finds, from the one look that found it
   * (`noticedEntry`, which looks at it as `how` says); false when only a whole walk reads it.
   */
  async #readNoticed(walk: SourceWalk, path: string, how: NoticedRead): Promise<boolean> {
    const absolute = resolve(walk.discovery.root, path);
    // Never there for the whole walk either.
    if (this.#keptByRerail(absolute)) return true;
    const entry = await noticedEntry(absolute, path, how);
    // Gone, as the whole walk would not find it: an edit when the last pass saw it.
    if (entry === "gone") return true;
    if (entry === undefined) return false;
    await this.#observeFound(walk, absolute, entry);
    return true;
  }

  /**
   * Reads another worktree for the shared walk (`WorktreeWalks`), asking this session's auditor which files to read and
   * which Git ignores, as the session would name them. Paths are relative to the worktree, so every session watching it
   * takes the same snapshot; undefined when this session closed while it read. The session's rules are refreshed once
   * per walk, before its first read (`rules`): every session watching takes what it reads, and its rules, as of its
   * last event, may predate a rule another session's event already applies. The worktree's rules are built off the
   * daemon's thread before the read asks which files they read (`prepareRules`): a call into it may still be compiling
   * them there, and the read's first question would otherwise compile them again on the thread.
   */
  async #scanWorktree(discovery: SourceDiscovery, request: WorktreeScan, rules: { current: boolean }): Promise<WorktreeScanned | undefined> {
    if (this.#abandoned(discovery)) return undefined;
    if (!rules.current) {
      rules.current = true;
      this.refreshCodeRules();
    }
    await this.#auditor.prepareRules?.([join(request.root, CALL_FOLDER_PROBE)]);
    if (this.#abandoned(discovery)) return undefined;
    const prefix = sessionPath(discovery.root, request.root);
    const named = (path: string): string => (path === "" ? prefix : `${prefix}/${path}`);
    const asked: WalkView = this.#auditor.walkView?.(request.root) ?? this.#auditor;
    const view: WalkView = {
      acceptsPath: path => asked.acceptsPath(named(path)),
      ignoresPath: (path, directory) => asked.ignoresPath?.(named(path), directory) === true,
      folderListed: (path, holdsGitEntry) => asked.folderListed?.(named(path), holdsGitEntry),
    };
    const abandoned = (): boolean => this.#abandoned(discovery);
    const scope: WalkScope = { root: request.root, startedAt: request.startedAt, get cancelled() { return abandoned(); } };
    const seen = { folders: new Set<string>(), leftOut: new Set<string>() };
    let gitEntry: Dirent | undefined;
    const gitCommon = once(() => gitCommonFolder(request.root, gitEntry));
    const scan = await this.#observeSources({
      discovery: scope, checkoutOf: path => this.#owningCheckout(discovery.root, named(path)), view,
      observedAt: request.observedAt, previousSources: request.previous, captureChanges: request.captureChanges,
      // It reads for every session watching the worktree: each one's take asks its own rule (`WalkStart.commandSince`).
      leftToCommand: leftToCommand(undefined),
      baselineRoots: request.baselineRoots, buffers: new WalkReadBuffers(MAX_SOURCE_BYTES + 1),
      scan: { ...emptyScan(), seen }, stack: [request.root], roots: request.skip,
      gitCommon,
      rootGitEntry: entry => { gitEntry = entry; },
      // Its findings serve every session watching the worktree, so only the records of them all spare a refusal its look.
      held: request.held,
      withdrawn: request.withdrawn,
      firstListing: request.firstListing,
      textRoom: request.textRoom,
    });
    // The lookup identifies string peers. #checkoutStands checks .git after Git answers so the files of a removed
    // worktree don't count as edits.
    const commonGit = gitEntry === undefined ? undefined : await gitCommon();
    return abandoned() ? undefined : { ...scan, seen, strings: this.#worktreeStringPeers(request.root, commonGit) };
  }

  #worktreeStringPeers(root: string, commonGit: string | undefined) {
    return commonGit === undefined ? undefined : { commonGit, peers: () => this.#peerSources(root, commonGit) };
  }

  /**
   * Takes a walk of the other worktrees: what changed since the snapshots the session took last is read off the lane,
   * in the walk's turn for it (`ReadTurn`), then audited and kept on it, as the session folder's walk is. What fails is
   * the walk's error, reported at each boundary.
   */
  async #takeWorktreeWalk(
    discovery: SourceDiscovery,
    { start, walk, inTurn }: { readonly start: WorktreeStart; readonly walk: WorktreeWalk; readonly inTurn: ReadTurn },
  ): Promise<void> {
    if (this.#abandoned(discovery)) return;
    if ("error" in walk) {
      discovery.worktrees.gaps = [{ reason: walk.error }];
      return;
    }
    try {
      const take = await inTurn(() => this.#readTake(discovery, start, walk));
      if (take !== undefined) await this.#applyTake(discovery, take);
    } catch (error) {
      const gaps = await this.#failedWalkGaps(error);
      if (!this.#abandoned(discovery)) discovery.worktrees.gaps = gaps;
    }
  }

  /**
   * What a walk found that the session has yet to take (`#worktreeTake`), read in the walk's turn for it while the
   * session is still open as the turn comes: one closed while it waited reads nothing. The worktrees it shows the session
   * first are no first sights for a walk that starts while it is applied (`WorktreeDiscovery.taking`).
   */
  async #readTake(
    discovery: SourceDiscovery,
    start: WorktreeStart,
    { found, observedAt }: { readonly found: ReadonlyMap<string, WorktreeFindings>; readonly observedAt: number },
  ): Promise<WorktreeTake | undefined> {
    if (this.#abandoned(discovery)) return undefined;
    const take = await this.#worktreeTake(discovery, start, found, observedAt);
    for (const worktree of take.snapshots.keys()) if (discovery.worktrees.fresh.has(worktree)) discovery.worktrees.taking.add(worktree);
    return take;
  }

  /**
   * Audits and keeps a take on the session's lane in parts (`takeParts`): one for each worktree with something to audit,
   * so a hook of the session waits for at most one worktree's audit however many worktrees the take holds (a first sight
   * hands it every one), and one for all the worktrees with nothing to audit, so a later walk that found little changed
   * costs few turns. A part that fails leaves the parts after it to the next walk, as the whole take was.
   */
  async #applyTake(discovery: SourceDiscovery, take: WorktreeTake): Promise<void> {
    const parts = takeParts(take, checkout => sessionPath(discovery.root, checkout), worktree => this.#worktreeView.snapshot(worktree));
    try {
      for (const [index, part] of parts.entries()) {
        if (this.#abandoned(discovery)) return;
        const place = { begins: index === 0 ? take.walk.worktrees : undefined, last: index === parts.length - 1 };
        await this.#applyTakePart(discovery, part, place);
      }
    } finally {
      // Applied, or a first sight again for the walks that start from now on: its part did not run.
      for (const worktree of take.snapshots.keys()) discovery.worktrees.taking.delete(worktree);
    }
  }

  /**
   * One part of a take (`#applyTake`). The first lists the worktrees again (a worktree removed while its walk ran took
   * its files with it: the files the walk missed are no deletions) and lets go of the unread subtrees of worktrees the
   * walk did not read; the last keeps the session's observations for the next session in its folder, once a take.
   */
  async #applyTakePart(
    discovery: SourceDiscovery,
    part: WorktreeTake,
    { begins, last }: { readonly begins: ReadonlySet<string> | undefined; readonly last: boolean },
  ): Promise<void> {
    if (this.#abandoned(discovery)) return;
    tellTakeTurn(part.snapshots.size);
    if (begins !== undefined) this.#beginTake(discovery, begins);
    await withGitSearch(() => this.#applyWalk(discovery, this.#takeSnapshots(discovery, part), part.scan));
    if (last) this.#observations?.set(discovery.root, new Map(this.#observed));
  }

  #beginTake(discovery: SourceDiscovery, walked: ReadonlySet<string>): void {
    this.#syncWorktrees(discovery);
    const left = discovery.worktrees.baselineRoots;
    discovery.worktrees.baselineRoots = new Set([...left].filter(root => heldBy(walked, root) !== undefined));
  }

  /** Whether a walk starting now may show the session a source of `worktree` first (`#mayFirstSee`), but for one a read take holds (`taking`). */
  #firstSightAtStart(discovery: SourceDiscovery, worktree: string): boolean {
    return !discovery.worktrees.taking.has(worktree) && this.#mayFirstSee(discovery, worktree);
  }

  /**
   * What a walk found that this session has yet to take, read off the lane: in each worktree it had taken a snapshot of,
   * the sources whose observation changed and those its own tool calls saw otherwise; in one new to it, the sources
   * that may say something on first sight (`#firstSightPaths`), every other being its baseline as it is.
   */
  async #worktreeTake(
    discovery: SourceDiscovery,
    start: WorktreeStart,
    found: ReadonlyMap<string, WorktreeFindings>,
    observedAt: number,
  ): Promise<WorktreeTake> {
    const previous = new Map<string, ObservedSource>();
    const leftOut = new Map<string, ObservedSource>();
    const scan = emptyScan();
    const snapshots = new Map<string, WorktreeSnapshot>();
    const heads = new Map<string, string>();
    const unmerged = new Map<string, ReadonlyMap<string, string>>();
    const listedAtFirstSight = new Map<string, HeadListing>();
    const kept = this.#keptWorktreePaths(start.worktrees);
    for (const [root, findings] of found) {
      const worktree = sessionPath(discovery.root, root);
      if (!start.worktrees.has(worktree)) continue;
      snapshots.set(worktree, findings.snapshot);
      takeCheckouts(root, findings, { heads, unmerged, passed: scan.unmerged });
      if (discovery.worktrees.fresh.has(worktree)) takeFirstSightListings(findings, listedAtFirstSight);
      this.#takeFindings(discovery, { root, worktree }, findings, kept.get(worktree) ?? [], { previous, scan, leftOut });
    }
    const commandSince = discovery.toolCalls.commandSince(start.callsEnded);
    const gone = await this.#lookLeftOut(discovery, leftToCommand(commandSince), leftOut, previous);
    const walk: WalkStart = {
      inSession: false, baseline: false, checkpoint: "edit", worktrees: new Set(snapshots.keys()), previous, versions: start.versions,
      heads, unmerged, callsEnded: start.callsEnded, commandSince, observedAt, listed: start.listed, listedAtFirstSight,
      partial: partialWorktrees(discovery.root, found),
    };
    const views = await this.#readTakenTexts(discovery, walk, scan, found);
    // Not this take's: the reader keeps what it saw of them (`#takeSnapshots`).
    for (const path of views.keys()) previous.delete(path);
    // Found gone (`#lookLeftOut`): compared as any source gone is, with no read to ask again.
    gone.forEach((before, path) => previous.set(path, before));
    return { walk, scan, snapshots, views };
  }

  /** The paths under each of `worktrees` (session-relative) where the session's own view differs from its snapshot. */
  #keptWorktreePaths(worktrees: ReadonlySet<string>): Map<string, string[]> {
    const kept = new Map<string, string[]>();
    const keep = (path: string): void => {
      const worktree = rootHolding(worktrees, path);
      if (worktree !== undefined) kept.set(worktree, [...(kept.get(worktree) ?? []), path]);
    };
    for (const path of this.#observed.keys()) keep(path);
    for (const worktree of worktrees) for (const path of this.#worktreeView.hidden(worktree)) keep(path);
    return kept;
  }

  /**
   * Puts into `taken` what this session takes of the findings in the worktree at `root` (physical; `worktree` as the
   * session names it), named as the session names them.
   */
  #takeFindings(
    discovery: SourceDiscovery,
    { root, worktree }: { readonly root: string; readonly worktree: string },
    findings: WorktreeFindings,
    kept: readonly string[],
    taken: { readonly previous: Map<string, ObservedSource>; readonly scan: SourceScan; readonly leftOut: Map<string, ObservedSource> },
  ): void {
    const next = findings.snapshot;
    const takes = takenFrom(root, discovery.root);
    const paths = discovery.worktrees.fresh.has(worktree)
      ? this.#firstSightPaths(discovery, next, heldByGitAtFirstSight(root, findings, this.#heldIn(discovery, worktree)))
      : changedPaths(this.#worktreeView.snapshot(worktree), next);
    for (const path of new Set([...paths.filter(takes).map(path => inWorktree(worktree, path)), ...kept])) {
      const before = this.#observedSource(path);
      // A source the session saw itself under what the read left out (a folder Git ignores, one no walk enters, a link)
      // is none of the read's: the walk asks only whether it is gone (`#lookLeftOut`).
      if (before !== undefined) (this.#seenLeftOut(findings, worktree, path) ? taken.leftOut : taken.previous).set(path, before);
      const after = takenSource(worktree, findings, path);
      if (after !== undefined) taken.scan.sources.set(path, after);
    }
    takeGaps(worktree, findings, taken.scan, takes);
  }

  /** Whether the session saw `path` itself (`#observed`) and the read of `worktree` left out the path or a folder on its way. */
  #seenLeftOut(findings: WorktreeFindings, worktree: string, path: string): boolean {
    return this.#observed.has(path) && leftOutOn(findings.leftOut, path.slice(worktree.length + 1));
  }

  /**
   * Asks one `lstat` through the thread pool of each source of `leftOut`, the sources the session saw that the read left
   * out, in waves as the walk reads files, until the walk is abandoned; none of one the take leaves to a shell command
   * whatever the disk says (`left`). A regular file there stays as the session saw it, out of the walk; one the `lstat`
   * cannot judge (`entryAt`) goes into `previous`, for the read `#keepSeenStill` makes of each source the snapshot
   * lacks. Returns those found gone.
   */
  async #lookLeftOut(
    discovery: SourceDiscovery,
    left: LeftToCommand,
    leftOut: ReadonlyMap<string, ObservedSource>,
    previous: Map<string, ObservedSource>,
  ): Promise<Map<string, ObservedSource>> {
    const gone = new Map<string, ObservedSource>();
    const asked = [...leftOut].filter(([, before]) => !left(before));
    while (asked.length > 0 && !this.#abandoned(discovery)) {
      const wave = asked.splice(0, OBSERVATION_CONCURRENCY);
      const entries = await Promise.all(wave.map(([path]) => entryAt(join(discovery.root, path))));
      wave.forEach(([path, before], index) => {
        if (entries[index] !== "file") (entries[index] === "gone" ? gone : previous).set(path, before);
      });
    }
    return gone;
  }

  /**
   * The sources of a worktree new to the session that its first walk may say something of: those stamped since the
   * session opened, which may be its writes, but those the walk's listings say hold Git's own text and of which the
   * session holds nothing (`heldByGit`), and the `.gitignore` files, whose rules it remembers. Every other is a
   * baseline the snapshot holds as it is; a source
   * Git lists as changed is read for its text (`#readTakenTexts`). Every file of a worktree Git added while the session
   * ran is stamped since it opened, and each one taken is judged on the daemon's thread as the take is applied.
   */
  #firstSightPaths(discovery: SourceDiscovery, snapshot: WorktreeSnapshot, heldByGit: (path: string, source: ObservedSource) => boolean): string[] {
    const taken = (path: string, source: ObservedSource): boolean => this.#takesIgnoreFile(path)
      || (stampedSince(source, discovery.startedAt) && !heldByGit(path, source));
    const paths: string[] = [];
    for (const [path, source] of snapshot.sources) if (taken(path, source)) paths.push(path);
    return paths;
  }

  /** Whether a first sight takes `path` as a `.gitignore`, whose rules the session remembers where it keeps them (`#firstSightPaths`). */
  #takesIgnoreFile(path: string): boolean {
    return this.#onIgnoreRulesChanged !== undefined && basename(path) === GITIGNORE;
  }

  /**
   * The files of the worktree at `root` (physical; each named relative to it) that this session's first sight takes
   * whatever Git's listing says of them (`WatcherWalk.firstSightTakes`): a `.gitignore` it keeps the rules of
   * (`#takesIgnoreFile`), and each file whose text the evaluator holds as the session's (`#heldIn`,
   * `heldByGitAtFirstSight`).
   */
  #firstSightTakes(discovery: SourceDiscovery, root: string): (path: string) => boolean {
    const held = this.#heldIn(discovery, sessionPath(discovery.root, root));
    return path => this.#takesIgnoreFile(path) || held.has(path);
  }

  /**
   * Reads, off the lane, the text of each changed source the walk kept none of for this session (its snapshot was older
   * than the walk's last, or a tool call saw the source otherwise), as the session reads it now (`#reread`), and the
   * first-sight text of each source new to the session that its checkout's Git lists as changed, taken only while the
   * source holds the digest observed. A source the session saw that the walk's snapshot lacks is gone only if it is gone
   * now: a walk that did not read its worktree (the notice of the write came after the walk took the notices) hands on
   * a snapshot from before the session's tool call made it. Returns the sources it leaves to the next walk, with what
   * it saw of each before (`WorktreeTake.views`).
   */
  async #readTakenTexts(
    discovery: SourceDiscovery,
    walk: WalkStart,
    scan: SourceScan,
    found: ReadonlyMap<string, WorktreeFindings>,
  ): Promise<Map<string, ObservedSource | undefined>> {
    const kept = new Map<string, ObservedSource | undefined>();
    if (!await this.#keepSeenStill(discovery, walk, scan, kept) || !await this.#rereadMissingTexts(discovery, walk, scan, kept)) return kept;
    const listed = await this.#firstSeenInWorktrees(discovery, walk, scan, found);
    // A first sight Git lists puts the walk's observation back; the next walk shows these instead.
    for (const path of kept.keys()) scan.sources.delete(path);
    await this.#takeFirstSeenTexts(discovery, listed, scan);
    return kept;
  }

  /**
   * Puts into `kept` each source the session saw itself that the walk's snapshot lacks (its last snapshot held it) and
   * a read finds still there, with what the session saw of it; each one the take leaves to a shell command whatever a
   * read finds (`WalkStart.commandSince`), without a read. Returns false once the discovery is abandoned.
   */
  async #keepSeenStill(discovery: SourceDiscovery, walk: WalkStart, scan: SourceScan, kept: Map<string, ObservedSource | undefined>): Promise<boolean> {
    const left = leftToCommand(walk.commandSince);
    for (const [path, before] of walk.previous) {
      // Only what the session saw itself: one its last snapshot held and this one lacks, a later read found gone.
      if (scan.sources.has(path) || !this.#observed.has(path)) continue;
      if (this.#abandoned(discovery)) return false;
      if (await this.#stillThere(discovery.root, path, left(before))) kept.set(path, before);
    }
    return true;
  }

  /**
   * Whether the walk keeps `path` as still there: with `unasked`, it does; else whether a read finds a file there, which
   * a read of a path the session does not read never does.
   */
  async #stillThere(root: string, path: string, unasked: boolean): Promise<boolean> {
    if (unasked) return true;
    const read = await this.#readSource(root, path);
    return read !== undefined && read.deleted !== true;
  }

  /**
   * Rereads each source of `scan` the walk kept no text of (`#textMissing`) as the session reads it now (`takeReread`).
   * One the take leaves to a shell command whatever a read finds (`WalkStart.commandSince`) goes into `kept` unread,
   * with what the session saw of it: the read would cost two owner lookups on the daemon's thread at every walk the
   * command spans. Returns false once the discovery is abandoned.
   */
  async #rereadMissingTexts(discovery: SourceDiscovery, walk: WalkStart, scan: SourceScan, kept: Map<string, ObservedSource | undefined>): Promise<boolean> {
    const left = leftToCommand(walk.commandSince);
    for (const [path, after] of scan.sources) {
      if (this.#abandoned(discovery)) return false;
      if (!this.#textMissing(discovery, walk, after)) continue;
      const before = walk.previous.get(path);
      if (left(before, after)) kept.set(path, before);
      else takeReread(path, await this.#reread(discovery, after), walk, scan, kept);
    }
    return true;
  }

  /**
   * A changed source the walk kept no text of, as the session reads it now: with its text while it holds the digest the
   * walk observed. A file changed again since the walk read it is taken as the session reads it, as the session's own
   * walk would have read it, so the change is recorded now, from what the session saw last, with its text; `gone` once
   * the file is. Without the text, a later walk would record the next change from a digest the session holds no text
   * of. A file the session cannot read now (another process holds it) is `unread`: the next walk takes it, from what
   * the session saw last. A file the session does not read stays as the walk found it.
   */
  async #reread(discovery: SourceDiscovery, after: Source): Promise<Source | "gone" | "unread"> {
    const read = await this.#readSource(discovery.root, after.path);
    if (read === undefined) return after;
    if (read.deleted === true) return "gone";
    if (read.readError !== undefined) return "unread";
    if (read.digest === after.digest) return read.text === undefined ? after : { ...after, text: read.text };
    return stampedAsRead(read, after);
  }

  /** Whether the walk found `after` changed, or first saw it changed since the session opened, and kept no text of it. */
  #textMissing(discovery: SourceDiscovery, walk: WalkStart, after: Source): boolean {
    if (after.text !== undefined || after.digest === undefined || after.readError !== undefined) return false;
    const before = walk.previous.get(after.path);
    if (before?.digest === after.digest) return false;
    return !this.#baselinePath(discovery, after.path, before, false) || changedSinceStart(discovery, after);
  }

  /**
   * The sources the walk is the first to show the session, in a worktree new to it or under a subtree it could not read
   * before, that the Git of the checkout owning them lists as modified or untracked. The walk listed them once for every
   * session first taking the worktree (`WorktreeFindings.listed`); a worktree it did not list for this session is listed
   * here: one the session had not named as the walk began, or one an earlier walk it was still taking then showed it
   * first, where that take did not end its first sight. One the session had not taken is added to `scan.sources` from
   * the snapshot, so its text is checked against the digest observed. A checkout whose Git ran past its time limit lists
   * none: what the walk shows the session first there goes in `scan.lateListings`, for a listing asked again once the
   * walk is applied (`#listLateAgain`), as for the session folder's walk (`#firstSeenModifiedOrUntracked`).
   */
  async #firstSeenInWorktrees(discovery: SourceDiscovery, walk: WalkStart, scan: SourceScan, found: ReadonlyMap<string, WorktreeFindings>): Promise<string[]> {
    const listed: string[] = [];
    for (const [root, findings] of found) {
      const worktree = sessionPath(discovery.root, root);
      if (!walk.worktrees.has(worktree) || !this.#mayFirstSee(discovery, worktree)) continue;
      if (!await this.#firstSeenInCheckouts(discovery, walk, { root, worktree, findings, scan }, listed)) return listed;
    }
    return listed;
  }

  /**
   * Puts into `taken.scan` and `listed` what the walk is the first to show the session in each checkout of the worktree
   * at `taken.root` that its Git lists as changed; a checkout that lists none puts what it shows first in
   * `scan.lateListings` (`#lateFirstSeen`). Returns false once the discovery is abandoned.
   */
  async #firstSeenInCheckouts(discovery: SourceDiscovery, walk: WalkStart, taken: TakenWorktree, listed: string[]): Promise<boolean> {
    for (const checkout of taken.findings.checkouts) {
      if (this.#abandoned(discovery)) return false;
      const changed = await listedChanges(discovery, taken.findings, checkout);
      if (changed === undefined) {
        taken.scan.lateListings.set(checkout, this.#lateFirstSeen(discovery, walk, taken, checkout));
        continue;
      }
      const firstSeen = this.#firstSeenOf(discovery, walk, taken, changed.map(path => sessionPath(discovery.root, resolve(checkout, path))));
      for (const [path, source] of firstSeen) taken.scan.sources.set(path, source);
      listed.push(...firstSeen.keys());
    }
    return true;
  }

  /** What the walk is the first to show the session of the sources `checkout` owns in the worktree, for a checkout whose Git listed none. */
  #lateFirstSeen(discovery: SourceDiscovery, walk: WalkStart, taken: TakenWorktree, checkout: string): Map<string, Source> {
    const owned = [...taken.findings.snapshot.sources.keys()].filter(takenFrom(taken.root, discovery.root)).map(path => inWorktree(taken.worktree, path));
    return this.#firstSeenOf(discovery, walk, taken, owned.filter(path => this.#owningCheckout(discovery.root, path) === checkout));
  }

  /** Of `paths` (session-relative), those in `worktree` that the walk is the first to show the session, as it found them. */
  #firstSeenOf(
    discovery: SourceDiscovery,
    walk: WalkStart,
    { worktree, findings, scan }: { worktree: string; findings: WorktreeFindings; scan: SourceScan },
    paths: readonly string[],
  ): Map<string, Source> {
    const firstSeen = new Map<string, Source>();
    for (const path of paths) {
      if (rootHolding(walk.worktrees, path) !== worktree || !this.#firstSeen(discovery, walk, path)) continue;
      const source = scan.sources.get(path) ?? takenSource(worktree, findings, path);
      if (source !== undefined) firstSeen.set(path, source);
    }
    return firstSeen;
  }

  /** Whether a walk may show the session a source of `worktree` for the first time: it is new to the session, or had a subtree unread. */
  #mayFirstSee(discovery: SourceDiscovery, worktree: string): boolean {
    if (discovery.worktrees.fresh.has(worktree)) return true;
    return [...discovery.worktrees.baselineRoots].some(failed => failed === worktree || failed.startsWith(`${worktree}/`));
  }

  /**
   * Moves the reader's view of each worktree the walk read to the walk's snapshot. A source a tool call touched while
   * the walk ran is not the walk's to answer for, nor one a shell command may still be writing (`#toolChanges`): it
   * keeps what the reader saw of it before (`#keepToolView`). So does one the take leaves to the next walk
   * (`WorktreeTake.views`).
   */
  #takeSnapshots(discovery: SourceDiscovery, take: WorktreeTake): WalkStart {
    for (const [worktree, snapshot] of take.snapshots) if (walkHeld(discovery, take.walk, worktree)) this.#worktreeView.take(worktree, snapshot);
    const toolChanged = this.#toolChanges(discovery, take.walk);
    for (const path of new Set([...take.walk.previous.keys(), ...take.scan.sources.keys()])) {
      if (toolChanged(path, take.scan.sources.get(path))) this.#keepToolView(path, take.walk.previous.get(path));
    }
    for (const [path, before] of take.views) this.#keepToolView(path, before);
    return take.walk;
  }

  /** Keeps `before`, what the reader saw of `path` before this walk, unless it holds a view of its own of it. */
  #keepToolView(path: string, before: ObservedSource | undefined): void {
    if (this.#observed.has(path) || this.#worktreeView.isHidden(path)) return;
    if (before === undefined) this.#unobserve(path);
    else this.#keepObservation(before);
  }

  /**
   * Hands on what a finished scan found, then makes it the walk's new baseline. Off every session's lane: each session's
   * part goes on its own (`#handWalkEdits`), so two readers handing each other's sessions a change never wait on each
   * other's lane.
   */
  async #applyWalk(discovery: SourceDiscovery, walk: WalkStart, scan: SourceScan): Promise<void> {
    if (this.#abandoned(discovery)) return;
    const uncaptured = new Map<string, string>();
    const edits = this.#discoverEdits(discovery, walk, scan.sources, uncaptured);
    const members = this.#membersOf(discovery);
    for (const member of members) await member.#noteWalkedIgnoreFiles(discovery, walk, scan.sources);
    this.#tellQuietFiles(discovery, walk, edits);
    await this.#handWalkEdits(discovery, walk, edits, uncaptured);
    for (const member of members) member.#keepFirstSeenTexts(scan.firstSeen);
    keepWalkedGit(discovery, walk, scan);
    if (!walk.inSession) {
      // A take keeps the reader's observations once, after its last part (`#applyTakePart`).
      this.#finishWorktreeWalk(discovery, walk, scan);
      return;
    }
    this.#finishSessionWalk(discovery, walk, scan);
    this.#observations?.set(discovery.root, new Map(this.#observed));
  }

  /** The sessions reading the folder of `discovery`, in the order they joined; this one alone once it left. */
  #membersOf(discovery: SourceDiscovery): readonly CodeRuleBridge[] {
    const reader = this.#readers.at(discovery.root);
    return reader?.state === discovery ? reader.members : [this];
  }

  /**
   * Hands each change a walk found once (docs/attribution-registry.md, "Attribution order"). Git's writes and first
   * sight are judged first (`#separateGitWrites`); each change left that no reader or tool result handed before
   * (`CheckoutReaders.hand`) is attributed once by the repository's claims (`#attribute`), and then:
   *
   * - one agent's change is audited by its session's evaluator, in the session's mode, recorded as the `writer`'s;
   * - a tie is audited once, by its first claimant's evaluator, recorded as a `tie` with every claimant; each other
   *   claimant's evaluator takes the text as its own (`#adoptHanded`), and is steered by that audit (`steerTied`);
   * - a change no agent claims is audited once, in `log` mode, by the evaluator of the first session reading the folder,
   *   recorded as `unattributed` for the repository; it steers no one, and the agents that wrote the file hear of it once
   *   it is quiet (`#awaitQuiet`);
   * - every other session reading the folder, or holding the file's text, takes the change without an audit
   *   (`#refreshHanded`);
   * - a change claimed only by agents whose sessions no reader holds (suspended, ended, or still opening) is audited
   *   once, as a writer's or a tie, by the evaluator of the first session reading the folder, in that session's mode, and
   *   recorded for its claimants: it steers none of the sessions reading the folder, and its steer is owed to each
   *   claimant's session its runtime can still give it to (`steerTied`);
   * - one no open session's agent claims at a worktree's first read (its baseline, `#uncheckedFirstRead`), and one Git
   *   wrote, are another writer's to each session reading the folder, audited in `log` mode only where its evaluator
   *   holds the session's text (`#sortUnownedWrite`).
   *
   * The audits go first, so a tie's other claimants take its change at the revision its audit had. Each session's part
   * runs on its own lane. One that fails puts back what the reader saw of its changes, and the next walk hands them again.
   */
  async #handWalkEdits(discovery: SourceDiscovery, walk: WalkStart, edits: readonly CodeRuleEdit[], uncaptured: Map<string, string>): Promise<void> {
    const { unwritten, byGit } = await this.#separateGitWrites(discovery, walk, edits, uncaptured);
    const checkpoints = discoveryCheckpoints(strongerCheckpoint(walk.checkpoint, discovery.requested));
    const members = this.#membersOf(discovery);
    const shares = new Map<CodeRuleBridge, HandedShare>();
    const share = (target: CodeRuleBridge): HandedShare => {
      let found = shares.get(target);
      if (found === undefined) shares.set(target, (found = { audits: new Map(), adopted: [], refreshed: [], unowned: [] }));
      return found;
    };
    for (const sorted of byGit) for (const member of members) share(member).unowned.push(sorted);
    // A walk's changes share a few folders: each folder's checkout is asked of the disk once for them all.
    const checkouts = new Map<string, string>();
    for (const edit of unwritten) {
      const agents = await this.#attribute(discovery, walk, edit, uncaptured, checkouts);
      if (agents === undefined) continue;
      const claimants = this.#liveSessions(agents);
      const unclaimed = agents.length === 0;
      // A change no agent claims, stamped no later than the tick the session's reading began, is the checkout's first
      // sight (C17): a clock coarser than the writes (Linux's) gives a file written just before the session that stamp.
      const stamp = this.#observedSource(edit.path)?.modifiedAt;
      const firstSight = unclaimed && edit.previousReadError === CHANGED_IN_INITIAL_DISCOVERY && stamp !== undefined && stamp <= discovery.startedAt;
      // A claimant open elsewhere, whose reader this one does not share, is handed the change by its own reader.
      const elsewhere = claimants.length === 0 && agents.some(agent => this.#sharedClaims().live(agent.sessionId));
      if (claimants.length === 0 && (this.#uncheckedFirstRead(discovery, walk, edit.path) || firstSight || elsewhere)) {
        for (const member of members) share(member).unowned.push({ edit, keptAs: "other-writer" });
        continue;
      }
      const holders = this.#holders(discovery, edit.path, members);
      if (unclaimed) this.#awaitQuiet(discovery, edit.path, holders);
      const attributed: AuditAttributed = unclaimed
        ? { attribution: "unattributed", logReason: "unattributed" }
        : { attribution: agents.length > 1 ? "tie" : "writer", claimants: agents };
      const [first = members[0]!, ...others] = claimants;
      const key = JSON.stringify(agents);
      const audits = share(first).audits;
      const audit = audits.get(key) ?? { edits: [], attributed, mode: unclaimed ? "log" : undefined, revision: undefined };
      audits.set(key, audit);
      audit.edits.push(edit);
      for (const other of others) share(other).adopted.push({ edit, by: first.#sessionId!, audit });
      for (const holder of holders) if (holder !== first && !claimants.includes(holder)) share(holder).refreshed.push({ edit, unclaimed });
    }
    let failure: unknown;
    const run = async (target: CodeRuleBridge, handed: readonly CodeRuleEdit[], work: () => Promise<void>): Promise<void> => {
      try {
        // The target owns the lane, but it is the reader's take that waits for it.
        await target.#enqueue(work, walk.inSession ? undefined : discovery.worktrees.watch);
      } catch (error) {
        failure ??= error;
        // A rejected evaluator submission is not an observation we have enforced: the next walk finds these again.
        this.#restoreObservations(discovery, walk, handed);
        for (const edit of handed) this.#readers.unhand(resolve(discovery.root, edit.path));
      }
    };
    for (const [target, { audits }] of shares) {
      for (const audit of audits.values()) await run(target, audit.edits, async () => { audit.revision = await target.#auditHanded(discovery.root, audit, uncaptured, checkpoints); });
    }
    for (const [target, part] of shares) await run(target, part.unowned.map(({ edit }) => edit), () => target.#takeShare(discovery.root, part, checkpoints));
    if (failure !== undefined) throw failure;
  }

  /**
   * Who the change `edit` is attributed to, decided once (`RepositoryClaims.claimsOn`); undefined where a reader, or the
   * edit tool's result that checked it, handed it already (`CheckoutReaders.hand`). It is stamped when the walk observed
   * it, or for a file gone when its folder was (removing an entry stamps the folder; a later change there moves the
   * stamp on); with no stamp to go by, a call that ran at some point since the walk that last saw the file began claims
   * it. A file a program declared an agent wrote claims it for that agent too (`declaredWriters`).
   */
  async #attribute(
    discovery: SourceDiscovery, walk: WalkStart, edit: CodeRuleEdit, uncaptured: ReadonlyMap<string, string>, checkouts: Map<string, string>,
  ): Promise<readonly AgentRef[] | undefined> {
    const checkoutOf = (folder: string): string => {
      let checkout = checkouts.get(folder);
      if (checkout === undefined) checkouts.set(folder, checkout = this.#checkoutOfFolder(discovery.root, folder));
      return checkout;
    };
    const path = resolve(discovery.root, edit.path);
    const observed = this.#observedSource(edit.path);
    const stamp = observed?.modifiedAt ?? (edit.deleted === true ? await folderStamp(discovery.root, edit.path) : undefined);
    // A file is in its folder's checkout: a checkout's top is a folder, never a file.
    const checkout = checkoutOf(dirname(path));
    if (!this.#readers.hand({ checkout, path, stamp, before: uncaptured.get(edit.path), after: observed?.digest })) return undefined;
    const since = walk.previous.get(edit.path)?.observedAt ?? discovery.startedAt;
    const change = stamp === undefined ? { path, checkout, stamp: walk.observedAt, since } : { path, checkout, stamp };
    const declared = stamp === undefined ? [] : this.#declaredWriters?.(path, stamp) ?? [];
    const { agents } = this.#sharedClaims().claimsOn(change, checkoutOf, declared);
    this.#readers.attributed(path, agents);
    return agents;
  }

  /** The open sessions of `agents`, each once, in the order the claims gave them. */
  #liveSessions(agents: readonly AgentRef[]): CodeRuleBridge[] {
    const sessions: CodeRuleBridge[] = [];
    for (const { sessionId } of agents) {
      const session = this.#readers.session(sessionId);
      if (session !== undefined && !sessions.includes(session)) sessions.push(session);
    }
    return sessions;
  }

  /**
   * The sessions a change at `path` (relative to the reader's folder) reaches: each reading the folder that opened where
   * the file is (a session opened in a folder inside the checkout takes what changes in that folder), and each other
   * open session holding text of the file, whose next shell edit of it is measured from that text.
   */
  #holders(discovery: SourceDiscovery, path: string, members: readonly CodeRuleBridge[]): CodeRuleBridge[] {
    const absolute = resolve(discovery.root, path);
    const holders = members.filter(member => member.#folder === undefined || absolute === member.#folder || absolute.startsWith(`${member.#folder}${sep}`));
    for (const session of this.#readers.sessions()) {
      const root = session.#discovery?.root;
      if (root !== undefined && !holders.includes(session) && session.#texts.has(sessionPath(root, absolute))) holders.push(session);
    }
    return holders;
  }

  /**
   * Keeps a note of a change no agent claims at `path` (relative to the reader's folder) for each agent of `holders`
   * that wrote the file (`#wroteLast`), until the reader's next pass of its folder finds it quiet (`#tellQuietFiles`).
   * A note waiting for the file's change before is replaced: the file has not been quiet.
   */
  #awaitQuiet(discovery: SourceDiscovery, path: string, holders: readonly CodeRuleBridge[]): void {
    const absolute = resolve(discovery.root, path);
    const to = holders.flatMap(holder => holder.#wroteLast(absolute));
    if (to.length === 0) discovery.quiet.delete(path);
    else discovery.quiet.set(path, { digest: this.#observedSource(path)?.digest, afterPass: discovery.passes, to });
  }

  /**
   * The agents of this session whose change of `absolute` its evaluator audited last (`#agentsOfPath`): an agent's
   * change of the file since, by another session or a tie it did not share, takes it from them; one no agent made does not.
   */
  #wroteLast(absolute: string): AgentRef[] {
    const root = this.#discovery?.root;
    if (root === undefined) return [];
    return (this.#agentsOfPath.get(sessionPath(root, absolute)) ?? []).filter(agent => agent.sessionId === this.#sessionId);
  }

  /**
   * Tells the agents each note waits for (`QuietNote`) of its file once a pass of the reader's folder begun after the
   * note was made, this one, finds it quiet: not among `edits`, and still holding the digest the change left, as the
   * reader last observed it. A file in another checkout is as the walk of the other checkouts last read it, which runs
   * behind each pass, so the note comes as soon as for a file of the folder, not with that checkout's next walk. A file
   * changed again, by anyone, has not been quiet, and its note goes: a change no agent claims among `edits` keeps a new
   * one.
   */
  #tellQuietFiles(discovery: SourceDiscovery, walk: WalkStart, edits: readonly CodeRuleEdit[]): void {
    const pass = walk.pass;
    if (pass === undefined || discovery.quiet.size === 0) return;
    const changed = new Set(edits.map(edit => edit.path));
    for (const [path, note] of discovery.quiet) {
      if (note.afterPass >= pass) continue;
      discovery.quiet.delete(path);
      if (changed.has(path) || this.#observedSource(path)?.digest !== note.digest) continue;
      const absolute = resolve(discovery.root, path);
      for (const { sessionId, agentId } of note.to) {
        const session = this.#readers.session(sessionId);
        if (session !== undefined) session.#tellChanged(absolute, agentId);
      }
    }
  }

  /** Tells the session's agent `agentId` that `absolute`, a file it wrote, was changed by no agent's call (`onChangedFile`). */
  #tellChanged(absolute: string, agentId: string | undefined): void {
    const root = this.#discovery?.root;
    if (root !== undefined) this.#onChangedFile?.(this.#folderPaths.toSession(sessionPath(root, absolute)), agentId);
  }

  /** Tells the runtime the session's `paths` are at `revision` (`onRevision`), as the session names them. */
  #revised(sessionId: string, revision: number, paths: readonly string[]): void {
    this.#onRevision?.(sessionId, revision, this.#folderPaths.same ? paths : paths.map(path => this.#folderPaths.toSession(path)));
  }

  /**
   * Asks a pass of each reader where a note to this session waits for its file to be quiet (`QuietNote`), after a
   * boundary has answered: the note rides a later one, as a person still editing the file changes it meanwhile.
   */
  lookAgainForQuietFiles(): void {
    const discovery = this.#discovery;
    const sessionId = this.#sessionId;
    if (discovery === undefined || sessionId === undefined) return;
    for (const reader of [discovery, ...this.#otherReaders(discovery)]) {
      const waiting = [...reader.quiet.values()].some(note => note.to.some(agent => agent.sessionId === sessionId));
      if (waiting) void this.#requestDiscovery(reader, "edit").catch(() => undefined);
    }
  }

  /**
   * Audits the changes of `audit`, found by the reader of `from` (paths relative to it), as this session's: their
   * agents' changes, recorded with who they are attributed to, and for a tie steering every claimant; or a change no
   * agent claims, which leaves the file to the agents that wrote it last. Returns the revision the session audited them
   * at; undefined once it closed.
   */
  async #auditHanded(from: string, audit: HandedAudit, uncaptured: ReadonlyMap<string, string>, checkpoints: CodeRuleCheckpoint[]): Promise<number | undefined> {
    const discovery = this.#discovery;
    if (discovery === undefined) return undefined;
    const named = (path: string): string => (from === discovery.root ? path : sessionPath(discovery.root, resolve(from, path)));
    const edits = audit.edits.map(edit => ({ ...edit, path: named(edit.path) }));
    const digests = new Map(audit.edits.flatMap(edit => {
      const digest = uncaptured.get(edit.path);
      return digest === undefined ? [] : [[named(edit.path), digest] as const];
    }));
    for (const edit of edits) {
      // The audit speaks for every claimant: this session's agents, and for a tie those of the sessions it steers too.
      if (audit.attributed.attribution !== "unattributed") this.#agentsOfPath.set(edit.path, audit.attributed.claimants ?? []);
      this.#adopted.delete(edit.path);
    }
    await this.#auditEdits(discovery, edits, checkpoints, digests, audit.mode, audit.attributed, recovered => {
      // What each change was made from, as the audit measured it: a tie's other claimants measure their next edit so.
      audit.preimages = new Map(audit.edits.map((edit, index) => [edit.path, reportBase(recovered[index] ?? edit)]));
    });
    return this.#revision;
  }

  /** The rest of what a walk of the reader of `from` hands this session (`HandedShare`), on its lane. */
  async #takeShare(from: string, share: HandedShare, checkpoints: CodeRuleCheckpoint[]): Promise<void> {
    const discovery = this.#discovery;
    if (discovery === undefined) return;
    const named = (edit: CodeRuleEdit): CodeRuleEdit => (from === discovery.root ? edit : { ...edit, path: sessionPath(discovery.root, resolve(from, edit.path)) });
    await this.#adoptHanded(share.adopted.map(adopted => ({ ...adopted, edit: named(withBase(adopted.edit, adopted.audit.preimages?.get(adopted.edit.path))) })));
    this.#refreshHanded(share.refreshed.map(({ edit, unclaimed }) => ({ edit: named(edit), unclaimed })));
    const notOwn: CodeRuleEdit[] = [];
    for (const { edit, keptAs } of share.unowned) this.#sortUnownedWrite(named(edit), keptAs, notOwn);
    if (notOwn.length > 0) await this.#auditEdits(discovery, notOwn, checkpoints, new Map(), "log");
  }

  /**
   * Takes as this session's own each change of a tie whose audit ran in its first claimant's evaluator: its text is the
   * session's, from which its next shell edit is measured, at a revision of its own (`onRevision`), which drops what it
   * had queued for the files; that audit's steer reaches the session at this revision (`steerTied`). Its evaluator takes
   * the changes too (`CodeRuleAuditor.adoptEdits`), made from what that audit measured them from, so its next edit of
   * each file is measured from the tied text. Nothing is audited.
   */
  async #adoptHanded(adopted: ReadonlyArray<{ readonly edit: CodeRuleEdit; readonly by: string; readonly audit: HandedAudit }>): Promise<void> {
    const sessionId = this.#sessionId;
    if (sessionId === undefined || adopted.length === 0) return;
    const edits = adopted.map(({ edit }) => edit);
    this.#keepAuditedTexts(edits);
    const paths = edits.map(edit => edit.path).sort(compareDeterministicStrings);
    this.#revision += 1;
    const revision = this.#revision;
    this.#revised(sessionId, revision, paths);
    for (const { edit, by, audit } of adopted) {
      this.#agentsOfPath.set(edit.path, (audit.attributed.claimants ?? []).filter(agent => agent.sessionId === sessionId));
      if (audit.revision !== undefined) this.#adopted.set(edit.path, { session: by, revision: audit.revision, own: revision });
    }
    await this.#auditor.adoptEdits?.(sessionId, { revision, edits });
  }

  /**
   * Takes each of `edits`, a change another session's evaluator audits, as another writer's: its text is kept for the
   * session's next shell edit of the file, and where the evaluator held the session's text, the session's revision moves
   * on, which drops the steers it had queued for the file. Nothing is audited: that audit is the change's only one. Only
   * another agent's change takes the file from the agents that wrote it (`#wroteLast`).
   */
  #refreshHanded(edits: readonly RefreshedEdit[]): void {
    const sessionId = this.#sessionId;
    if (sessionId === undefined) return;
    const revised: string[] = [];
    for (const { edit, unclaimed } of edits) {
      if (this.#heldByEvaluator(edit.path)) revised.push(edit.path);
      if (!unclaimed) this.#agentsOfPath.delete(edit.path);
      this.#adopted.delete(edit.path);
      if (edit.generatedText !== undefined) this.#rememberText(edit.path, edit.generatedText, "other-writer");
      else if (edit.readError === undefined) this.#forgetText(edit.path);
    }
    if (revised.length === 0) return;
    this.#revision += 1;
    this.#revised(sessionId, this.#revision, revised.sort(compareDeterministicStrings));
  }

  /**
   * Puts back what `walk` had observed of `edits`, but in a worktree Git did not list for the whole walk of the other
   * worktrees (`walkHeld`): one removed took its files with it (`#forgetWorktrees`), and one listed again is new.
   */
  #restoreObservations(discovery: SourceDiscovery, walk: WalkStart, edits: readonly CodeRuleEdit[]): void {
    const gone = walkLost(discovery, walk);
    for (const edit of edits.filter(edit => !underBaselineRoot(gone, edit.path))) {
      const before = walk.previous.get(edit.path);
      if (before === undefined) this.#unobserve(edit.path);
      else this.#observe(before);
    }
  }

  #finishSessionWalk(discovery: SourceDiscovery, walk: WalkStart, scan: SourceScan): void {
    discovery.baselineComplete = true;
    discovery.gaps = scanGaps(scan.errors);
    const commandSince = discovery.toolCalls.commandSince(walk.callsEnded);
    discovery.commandDuringPass = walk.baseline && commandSince !== undefined;
    discovery.notices.readAgain(leftToCommands(walk, scan, commandSinceApplied(discovery, walk)));
    if (walk.noticed === undefined) this.#finishWholeWalk(discovery, walk, scan);
    else discovery.unread = unreadAfter(discovery.unread, walk.noticed, scan.unread);
    this.#listLateAgain(discovery, scan.lateListings);
  }

  /**
   * What only a walk of the whole folder answers: where a session opened again goes on from (`walkedFrom`), so a write
   * no notice told of before a pass of noticed paths is still judged, and the subtrees and files it could not read.
   */
  #finishWholeWalk(discovery: SourceDiscovery, walk: WalkStart, scan: SourceScan): void {
    discovery.walkedFrom = walk.observedAt;
    discovery.baselineRoots = scan.failedRoots;
    discovery.unread = scan.unread;
    discovery.passedCheckouts = scan.checkouts;
  }

  /** The other worktree that holds `path` (session-relative), or is it; undefined for one in the session's own checkout. */
  #worktreeHolding(discovery: SourceDiscovery, path: string | undefined): string | undefined {
    if (path === undefined) return undefined;
    return discovery.worktrees.roots.has(path) ? path : rootHolding(discovery.worktrees.roots, path);
  }

  #finishWorktreeWalk(discovery: SourceDiscovery, walk: WalkStart, scan: SourceScan): void {
    const worktrees = discovery.worktrees;
    worktrees.walkedFrom = walk.observedAt;
    // A worktree the session walks again at its path since the walk began is new to it: its first walk is to come.
    const gone = new Set([...walk.worktrees].filter(worktree => !walkHeld(discovery, walk, worktree)));
    for (const worktree of firstSightsEnded(walk, gone)) worktrees.fresh.delete(worktree);
    // A part of a take (`#applyTake`) replaces the unread subtrees of its own worktree, a worktree nested in it aside;
    // the others' wait for their parts.
    const others = [...worktrees.baselineRoots].filter(root => !walk.worktrees.has(heldBy(worktrees.roots, root) ?? ""));
    worktrees.baselineRoots = new Set([...others, ...scan.failedRoots]);
    // `git worktree remove` takes the worktree's folder before Git stops listing it, so a walk that began with it listed
    // can find the folder gone, or its delete pending, which fails the walk there. A worktree Git did not list for the
    // whole walk (`#applyWalk`) took its folders and files with it: nothing the walk could not read there is a place.
    const stays = (path: string): boolean => !gone.has(path) && !underBaselineRoot(gone, path);
    worktrees.gaps = scanGaps(scan.errors.filter(error => stays(error.path)));
    worktrees.unread = new Map([...scan.unread].filter(([path]) => stays(path)));
    this.#listLateAgain(discovery, scan.lateListings);
  }

  /**
   * Asks Git once more which files changed in each of `late`'s checkouts, whose listing ran past its time limit for the
   * walk just applied, off every walk's path: no walk or boundary waits for it, so what that walk and the next find is
   * checked at the boundary each reaches. Each checkout's listing asks Git once it holds one of `LISTINGS_AGAIN_AT_ONCE`
   * slots, in the order asked, and hands its slot on once Git has answered or has run `LISTING_AGAIN_WAIT_MS`: the load
   * that made them late meets no more than that many more Gits at once from this session while each answers in time,
   * and a slow one keeps the rest waiting no longer than that. Each checkout's text goes once into the next boundary's
   * `checkpoint` answer (`newlyLate`), which the daemon does not read. `late` holds the sources the walk saw first in
   * each, whose first-sight text it could not keep; a listing asked again that has not answered yet, running or waiting
   * its turn, takes them on.
   */
  #listLateAgain(discovery: SourceDiscovery, late: SourceScan["lateListings"]): void {
    for (const [checkout, seen] of late) {
      discovery.late.add(lateListing(discovery, checkout, LATE_LISTING));
      const asking = discovery.askingAgain.get(checkout);
      if (asking === undefined) this.#startListingAgain(discovery, checkout, new Map(seen));
      else for (const [path, source] of seen) asking.set(path, source);
    }
  }

  #startListingAgain(discovery: SourceDiscovery, checkout: string, seen: Map<string, Source>): void {
    discovery.askingAgain.set(checkout, seen);
    const done = this.#gitListingInSlot(discovery, checkout)
      .then(answer => this.#takeListedAgain(discovery, checkout, seen, answer))
      .catch((error: unknown) => {
        process.stderr.write(`rerail: cannot read the files ${checkout} listed again: ${errorMessage(error)}\n`);
      })
      .finally(() => discovery.listingsAgain.delete(done));
    discovery.listingsAgain.add(done);
  }

  /**
   * Lists `checkout` again once it holds a slot to ask Git. Only Git holds the slot: it goes to the next listing once Git
   * has answered or has run `LISTING_AGAIN_WAIT_MS`, so reading and keeping the files it lists run beside the next.
   * A listing whose session closed before it got its slot hands the slot on at once and asks Git nothing, answering as
   * a read the session's close stopped does: the close waits for the bridge's queue before it stops the session's Git
   * reads, and an audit can hold that queue for seconds.
   */
  async #gitListingInSlot(discovery: SourceDiscovery, checkout: string): Promise<ChangedPathsListing> {
    await slotTaken(discovery.listingSlots);
    if (this.#abandoned(discovery)) {
      slotHandedOn(discovery.listingSlots);
      return { ended: "timed-out" };
    }
    const listing = this.#gitListingAgain(discovery, checkout);
    void settledOrAfter(listing, LISTING_AGAIN_WAIT_MS).then(() => { slotHandedOn(discovery.listingSlots); });
    return await listing;
  }

  /** Lists `checkout`'s changed files once more, through the session's Git reads, which its close stops; a throw is a failed listing. */
  async #gitListingAgain(discovery: SourceDiscovery, checkout: string): Promise<ChangedPathsListing> {
    return await discovery.git.run(signal => gitModifiedOrUntrackedListing(checkout, { signal }))
      .catch((error: unknown): ChangedPathsListing => {
        process.stderr.write(`rerail: cannot list the changed files of ${checkout} again: ${errorMessage(error)}\n`);
        return { ended: "failed" };
      });
  }

  /**
   * Keeps the first-sight text of each of `seen` that `listing`, of `checkout` asked again, lists and that is still as
   * the late walk saw it and as the session last observed it (`#keepFirstSeenTexts`). A second late listing is the last,
   * as is one that fails or throws: its text goes once into the next `checkpoint` answer, which the daemon does not
   * read, and the checkout's files changed before the session keep no first-sight text. Either way the checkout is no
   * longer waited for, so its next late listing is asked again.
   */
  async #takeListedAgain(discovery: SourceDiscovery, checkout: string, seen: ReadonlyMap<string, Source>, listing: ChangedPathsListing): Promise<void> {
    discovery.askingAgain.delete(checkout);
    if (this.#abandoned(discovery)) return;
    if (listing.ended !== "printed") {
      discovery.late.add(lateListing(discovery, checkout, listing.ended === "failed" ? FAILED_AGAIN : LATE_AGAIN));
      return;
    }
    const listed = listing.paths.map(path => sessionPath(discovery.root, resolve(checkout, path))).filter(path => seen.has(path));
    const taking: FirstSightTake = { sources: seen, firstSeen: new Map() };
    await this.#takeFirstSeenTexts(discovery, listed, taking);
    await this.#enqueue(async () => {
      if (!this.#abandoned(discovery)) for (const member of this.#membersOf(discovery)) member.#keepFirstSeenTexts(taking.firstSeen);
    });
  }

  /** Waits for each listing asked again off the walks' path (`#listLateAgain`), and any asked for meanwhile. */
  async settleListingsAgain(): Promise<void> {
    const discovery = this.#discovery;
    while (discovery !== undefined && discovery.listingsAgain.size > 0) await Promise.all(discovery.listingsAgain);
  }

  /**
   * The changes the walk found, in path order; `uncaptured` receives the digest each changed source was observed with
   * before. A path gives one change at most, so sorting the changes gives the order a sort of every path would, and a
   * walk of n files that finds k changes compares about k log k paths, not n log n.
   */
  #discoverEdits(discovery: SourceDiscovery, walk: WalkStart, current: ReadonlyMap<string, Source>, uncaptured: Map<string, string>): CodeRuleEdit[] {
    const toolChanged = this.#toolChanges(discovery, walk);
    const edits: CodeRuleEdit[] = [];
    for (const path of walkedPaths(walk, current)) {
      if (!walkAnswersFor(discovery, walk, path) || toolChanged(path, current.get(path))) continue;
      const previous = walk.previous.get(path);
      const edit = this.#discoveredEdit(discovery, path, previous, current.get(path), walk.baseline);
      if (edit === undefined) continue;
      edits.push(edit);
      // A source held before a suspension was observed before this walk, though the walk is a baseline (`#baselinePath`).
      const before = uncapturedDigest(edit, previous, this.#baselinePath(discovery, path, previous, walk.baseline));
      if (before !== undefined) uncaptured.set(path, before);
    }
    return edits.sort((left, right) => compareDeterministicStrings(left.path, right.path));
  }

  /**
   * Whether `walk` leaves the change it found to a source, `current` as it found it, to a tool call's result. A
   * begin/finish after scan launch wins even when its bytes happen to match the old snapshot. So does a shell command
   * still running as the walk began, even one that ended since, if it had begun by the time the source last changed (at
   * any time, for a source with no stamp: one gone, or one the walk failed to stat or read): it may have been part way
   * through writing the source as the walk read it. A walk that took it would audit a half-written file as the
   * session's edit, and the command's result would measure the rest of its change from that. That holds only of a
   * source the session has observed; the walk at the command's result, or the next one, takes the change whole, from
   * what the session saw before.
   */
  #toolChanges(discovery: SourceDiscovery, walk: WalkStart): (path: string, current: Source | undefined) => boolean {
    const pendingPaths = this.#pendingPaths();
    const left = leftToCommand(commandSinceApplied(discovery, walk));
    return (path, current) => discovery.versions.get(path) !== walk.versions.get(path) || pendingPaths.has(path)
      || discovery.rewinding.has(path) || left(walk.previous.get(path), current);
  }

  /** The paths a tool call in progress has captured: its finish, not a walk, reports them (a rollback's are `rewinding`). */
  #pendingPaths(): Set<string> {
    const paths = new Set<string>();
    for (const pending of this.#pending.values())
      for (const path of pending.preimages.keys()) paths.add(path);
    return paths;
  }

  /**
   * `HEAD` and the unmerged entries of the session folder's checkout and of every other checkout a walk has found a
   * change in, but for the other worktrees and the checkouts inside them (`inWorktrees`), whose shared walk reads theirs
   * (`WorktreeWalks`, `InnerCheckouts`). No other walk reads a checkout: a move or a conflict read before the walk that
   * does not find its files would be the last walk's by the time the one that does looks.
   * Each is read at the checkout that owns its files, as `#gitVerdicts` asks for it: a session opened in a subfolder
   * reads the checkout around it, whose unmerged paths Git lists from its top folder.
   * Read on every pass, not only one that finds changes: a modify/delete conflict can stop a merge without changing a
   * file, and the next pass must still know that conflict was there before the edit it finds. So a checkout inside the
   * session folder that no walk has found a change in has its entries read too, and not its `HEAD`: the entries cost a
   * `stat` while its index file is as it was, where `HEAD` costs a Git process. A checkout whose entries Git could not
   * list is left out of `unmerged`, so the last entries read stay its snapshot.
   */
  async #readCheckouts(discovery: SourceDiscovery): Promise<Pick<WalkStart, "heads" | "unmerged">> {
    const unmerged = new Map<string, ReadonlyMap<string, string>>();
    const others = await standingCheckouts([...discovery.heads.keys()].filter(known => !inWorktrees(discovery, known)));
    // When no checkout owns the session folder, no change in it is asked about.
    const session = this.#owningCheckout(discovery.root, "");
    const withHead = new Set(session === undefined ? others : [session, ...others]);
    const heads = await readHeads(discovery, withHead, unmerged);
    // A kept checkout left out for its absent `.git` entry has no entries read either: Git would find no checkout there.
    for (const root of discovery.passedCheckouts) if (root !== session && !discovery.heads.has(root) && !inWorktrees(discovery, root)) await readEntriesInto(discovery, root, unmerged);
    return { heads, unmerged };
  }

  /**
   * Puts in `scan.unmerged` the unmerged entries of each checkout the session folder's walk passed that no walk has read:
   * one inside the session folder, which nothing named before the walk. Once the walk is applied they are its snapshot,
   * so a conflict that stops Git there afterwards is new to the walk that follows it.
   */
  async #readPassedCheckouts(discovery: SourceDiscovery, walk: WalkStart, scan: SourceScan): Promise<void> {
    if (!walk.inSession) return;
    for (const checkout of scan.checkouts) {
      if (discovery.cancelled) return;
      if (walk.unmerged.has(checkout) || discovery.unmerged.has(checkout)) continue;
      const entries = await unmergedNow(discovery, checkout);
      if (entries !== undefined) scan.unmerged.set(checkout, entries);
    }
  }

  /**
   * Splits a walk's changes into those Git did not write, for the repository's claims to attribute (`unwritten`), and
   * Git's (`#gitVerdicts`), whoever ran the Git command, each with the text Git left where it is to be kept (`byGit`).
   * The walk of the other worktrees drops every change of a checkout in a worktree it may show the reader first
   * (`#mayFirstSee`), or in one it knew where it finds a file gone, whose `.git` entry is gone once its Git has been read
   * (`#checkoutStands`).
   */
  async #separateGitWrites(
    discovery: SourceDiscovery,
    walk: WalkStart,
    edits: readonly CodeRuleEdit[],
    uncaptured: Map<string, string>,
  ): Promise<Pick<SortedWrites, "unwritten" | "byGit">> {
    const sorted: SortedWrites = { unwritten: [], byGit: [], uncaptured };
    const { owned, unowned } = this.#byOwningCheckout(discovery.root, edits, edit => edit.path, walk);
    sorted.unwritten.push(...unowned);
    for (const [checkout, group] of owned) {
      const listed = walk.listedAtFirstSight?.get(checkout);
      const verdicts = listed === undefined
        ? await this.#gitVerdicts(discovery, walk, checkout, group, uncaptured)
        : await this.#firstSightVerdicts(discovery, walk, { checkout, listed }, group, uncaptured);
      if (await this.#checkoutStands(discovery, walk, checkout, group)) sortByVerdicts(group, verdicts, sorted);
    }
    return sorted;
  }

  /**
   * Whether `checkout` is still the checkout whose Git gave the walk its verdicts, given its changes `group`. In another
   * worktree only Git's verdicts tell Git's own files from writes: at the walk's first sight of it, every file stamped
   * since the session opened (`#firstSightPaths`); in one it knew, each file it saw there that is gone. `git worktree
   * remove` deletes the worktree's files, its `.git` entry among them, before Git stops listing the worktree, and a Git
   * started there once the entry is gone reads no checkout, or the one around the worktree, so each of those files
   * would be taken for a write. There the entry is looked for once Git has answered: still there, Git read this
   * checkout; gone, the worktree is being removed or was, its files went with it, as a worktree gone before the walk is
   * applied took its own (`#syncWorktrees`), and none of them is an edit. The removal deletes a folder's entries in the
   * order the file system lists them, so the entry may still be there at the look while the removal goes on: the files
   * it deleted before then are deletions Git's verdicts judge, as a person's are. A walk that finds only writes in a
   * worktree it knew, as it does on most walks, looks for nothing.
   */
  async #checkoutStands(discovery: SourceDiscovery, walk: WalkStart, checkout: string, group: readonly CodeRuleEdit[]): Promise<boolean> {
    if (walk.inSession) return true;
    const named = sessionPath(discovery.root, checkout);
    const worktree = walk.worktrees.has(named) ? named : rootHolding(walk.worktrees, named);
    if (worktree === undefined) return true;
    const mayBeRemoved = this.#mayFirstSee(discovery, worktree) || group.some(edit => edit.deleted === true);
    return !mayBeRemoved || await stillACheckout(checkout);
  }

  /**
   * Whether `path` is in a worktree the walk of the other worktrees reads for the first time, where a change Git did not
   * write that no open session's agent claims is no change (`#handWalkEdits`): the first read is the worktree's
   * baseline, and cannot tell who wrote it. The record is marked with the worktree, as no rule checked it.
   */
  #uncheckedFirstRead(discovery: SourceDiscovery, walk: WalkStart, path: string): boolean {
    const worktree = this.#otherWorktreeOf(discovery, walk, path);
    if (worktree === undefined || !discovery.worktrees.fresh.has(worktree)) return false;
    discovery.worktrees.unchecked.set(worktree, { path: worktree, reason: UNCHECKED_BEFORE_FIRST_READ });
    return true;
  }

  /** The other worktree, as the session names it, holding `path`, which a walk of the other worktrees found; none for the session folder's walk. */
  #otherWorktreeOf(discovery: SourceDiscovery, walk: WalkStart, path: string): string | undefined {
    return walk.inSession ? undefined : this.#worktreeHolding(discovery, path);
  }

  /**
   * A write the session's evaluator does not audit for an agent (`HandedShare.unowned`) is audited only for a source
   * the evaluator holds the session's text of: one it edited, or one Git wrote over. Text another writer left, or a
   * first sight, is no change of the session's, so the evaluator never held it. With `keptAs` (another writer's, or
   * Git's text neither the index nor `HEAD` holds) its text is kept for the session's next edit of the source.
   */
  #sortUnownedWrite(edit: CodeRuleEdit, keptAs: "git" | "other-writer" | undefined, notOwn: CodeRuleEdit[]): void {
    if (this.#heldByEvaluator(edit.path))
      notOwn.push(edit.generatedText === undefined ? edit : { ...withoutUncaptured(edit), previousText: edit.generatedText });
    // The next shell edit measures from the text left, which neither the index nor `HEAD` may hold.
    else if (keptAs !== undefined && edit.generatedText !== undefined) this.#rememberText(edit.path, edit.generatedText, keptAs);
  }

  /**
   * `#gitVerdicts` of the changes in `checkout` that a walk first showing the session its worktree found there. A file
   * its Git then named as holding what `HEAD` held (`listed`, `WalkStart.listedAtFirstSight`), whose newest move was no
   * commit, holds Git's own text, as a reading of `HEAD`'s blob would find with no move of `HEAD` known before
   * (`#heldByGit`). It is judged so without asking Git, in the queue a shell command's result waits on. The changes that
   * reach it are the files Git does not name so, those with a read error, the `.gitignore` files, and those the session
   * observed, hid or holds the text of there (`#keptWorktreePaths`, `#heldIn`), a deletion among them: a first sight
   * leaves every other file of the checkout to the snapshot (`heldByGitAtFirstSight`). Those not judged so are read as
   * before (`listedUnchanged`).
   */
  async #firstSightVerdicts(
    discovery: SourceDiscovery,
    walk: WalkStart,
    { checkout, listed }: { readonly checkout: string; readonly listed: HeadListing },
    group: readonly CodeRuleEdit[],
    uncaptured: ReadonlyMap<string, string>,
  ): Promise<Map<string, GitVerdict>> {
    const headKnown = discovery.heads.has(checkout);
    const unchanged = new Set(group.filter(edit => listedUnchanged(edit, sessionPath(checkout, resolve(discovery.root, edit.path)), listed, headKnown)));
    const asked = group.filter(edit => !unchanged.has(edit));
    const verdicts = asked.length === 0 ? new Map<string, GitVerdict>() : await this.#gitVerdicts(discovery, walk, checkout, asked, uncaptured);
    for (const edit of unchanged) verdicts.set(edit.path, {});
    return verdicts;
  }

  /**
   * Which of a checkout's changes Git wrote, and for the rest the text Git's move proves each was changed from.
   *
   * Git wrote a file that now holds exactly `HEAD`'s blob, unless only commits moved `HEAD` since the last walk: a commit
   * writes no file, so that file was written by something else and then committed, and stays the session's (measured
   * from the tree before the commit). `HEAD` not having moved, the file holding its blob adds nothing to what is
   * committed (`git restore`, `git stash`). A file a move left absent from `HEAD` was removed by it. A merge, rebase or
   * cherry-pick stopped on a conflict has not moved `HEAD` for its work so far: a file it just made unmerged is Git's, and
   * in the same walk so is one that holds its index blob or that the index no longer has. A later change to a file with
   * the same unmerged entries as the last walk is no longer Git's stop, even when the file held the blob of its side
   * before it. A file holds a blob in the CRLF line breaks as well where the repository's settings have a checkout write
   * them (`gitCrlfPaths`, `line-endings.ts`); other filters' bytes never match, and stay the session's.
   * Of the rest, a file restored from a branch is Git's too (`#restoredFromBranches`).
   *
   * The verdicts hold for one `HEAD`, and Git is read in several processes, `HEAD` first. A command that writes files
   * and commits them can commit in between: `HEAD` then reads as unmoved while the files hold the blob of its new
   * commit, which `HEAD` and the branch have by the next read, so they would read as Git's and none would be checked. So
   * a reading that finds a change Git's stands only once `HEAD` still names what it read, and Git is read again while it
   * does not (`#settledReading`). When `HEAD` moves through every reading, the first one stands, as one reading would.
   */
  async #gitVerdicts(
    discovery: SourceDiscovery,
    walk: WalkStart,
    checkout: string,
    edits: readonly CodeRuleEdit[],
    uncaptured: ReadonlyMap<string, string>,
  ): Promise<Map<string, GitVerdict>> {
    const named = edits.map(edit => ({ edit, path: sessionPath(checkout, resolve(discovery.root, edit.path)), prior: uncaptured.get(edit.path) }));
    const first = await this.#readGitVerdicts(discovery, checkout, named);
    if (first === undefined) return new Map();
    const standing = await this.#settledReading(discovery, checkout, named, first) ?? first;
    // A re-sync outside the queue (a session folder walk's, or the next walk's as it starts) can let go of the checkout's
    // worktree while Git is read here: what Git said is then no snapshot the session keeps of it (`walkKeeps`).
    if (walkKeeps(discovery, walk, checkout)) keepFirstSnapshot(discovery, checkout, standing.view);
    return standing.verdicts;
  }

  /**
   * The first reading of the verdicts, from `first` on, that holds for one `HEAD`: one that finds no change Git's, or
   * whose `HEAD` has not moved since it was read. Undefined when none does in `GIT_VERDICT_READS`, or Git cannot say, and
   * once the session closes: the walk's step holds the queue that the close waits on, so a reading made then would hold
   * up the close, and the first reading stands, as one reading would.
   */
  async #settledReading(
    discovery: SourceDiscovery,
    checkout: string,
    named: readonly CheckoutEdit[],
    first: VerdictReading,
  ): Promise<VerdictReading | undefined> {
    let reading: VerdictReading | undefined = first;
    for (let reads = 1; reading !== undefined; reads += 1) {
      if (!findsGitWrite(reading.verdicts) || await headStill(discovery, checkout, reading.view.head)) return reading;
      if (reads === GIT_VERDICT_READS || discovery.cancelled) return undefined;
      reading = await this.#readGitVerdicts(discovery, checkout, named);
    }
    return undefined;
  }

  /** One reading of `#gitVerdicts`, from Git as it is now; undefined where Git cannot say. */
  async #readGitVerdicts(discovery: SourceDiscovery, checkout: string, named: readonly CheckoutEdit[]): Promise<VerdictReading | undefined> {
    const reading = await readGitView(discovery, checkout, named, (view, { edit, path, prior }) =>
      edit.readError === undefined ? this.#gitVerdict(view, edit, path, prior) : undefined);
    if (reading === undefined) return undefined;
    await this.#addRestoredVerdicts(discovery.git, checkout, reading.view, named, reading.verdicts);
    return reading;
  }

  /** Of the changes Git has not explained, those restored from a branch are Git's, their text kept for the next edit. */
  async #addRestoredVerdicts(
    git: GitReads,
    checkout: string,
    view: GitReadingView,
    named: ReadonlyArray<{ edit: CodeRuleEdit; path: string }>,
    verdicts: Map<string, GitVerdict>,
  ): Promise<void> {
    const unexplained = named.filter(({ edit }) => !verdicts.has(edit.path) && edit.readError === undefined && edit.generatedText !== undefined);
    if (unexplained.length === 0) return;
    for (const path of await this.#restoredFromBranches(git, checkout, view, unexplained)) verdicts.set(path, { keptAs: "git" });
  }

  #gitVerdict(view: GitView, edit: CodeRuleEdit, path: string, prior: string | undefined): GitVerdict | undefined {
    if (conflictedByGit(view, path, prior)) return { keptAs: "git" };
    if (this.#heldByGit(view, edit, path)) return {};
    return movedFromText(view, path, prior);
  }

  #heldByGit(view: GitView, edit: CodeRuleEdit, path: string): boolean {
    if (edit.deleted === true) return removedByGit(view, path);
    const after = this.#observedSource(edit.path)?.digest;
    return after !== undefined && holdsGitBlob(view, path, after);
  }

  /**
   * The changes that now hold exactly the blob a branch or remote-tracking branch has at their path: restored from it
   * (`git show origin/main:f > f`, `git checkout main -- f`, `git restore --source main f`), not written. A branch whose
   * tip is one of the commits made since the last walk (`commitsMade`) is left out, so a file written, committed and pushed
   * in one command stays an edit; when Git cannot list them, nothing is restored. Text that is not valid UTF-8 never matches, and
   * stays the session's. A stash a call of the session applied (`git stash pop`, `git stash apply`, `#appliedStashes`)
   * counts as such a branch: what it restores was stashed before, not written by the agent.
   *
   * Each file's blob id is computed here, and only text the repository already holds as an object is looked for in the
   * branches: new text, which most edits write, costs one `cat-file --batch-check` and no branch is read. Text with CRLF
   * line breaks is also looked for as the LF text a checkout wrote it from, where the repository's settings have a
   * checkout write CRLF.
   */
  async #restoredFromBranches(
    git: GitReads,
    checkout: string,
    view: GitReadingView,
    named: ReadonlyArray<{ edit: CodeRuleEdit; path: string }>,
  ): Promise<string[]> {
    // Git names a blob by the SHA-1, or in a SHA-256 repository the SHA-256, of its header and bytes; `HEAD`'s id says which.
    const algorithm = view.head.length === 64 ? "sha256" : "sha1";
    const ids = new Map(named.map(({ edit, path }) => [edit.path, blobIds(edit.generatedText!, algorithm, view.crlf.get(path))]));
    const known = await git.run(signal => readGitBlobIds(checkout, [...new Set([...ids.values()].flat())], { signal }));
    const candidates = named.filter(({ edit }) => ids.get(edit.path)!.some(id => known.has(id)));
    if (candidates.length === 0) return [];
    const excluded = await commitsMade(git, checkout, view);
    if (excluded === undefined) return [];
    const branches = (await git.run(signal => gitBranchTips(checkout, { signal }))).filter(({ commit }) => !excluded.includes(commit));
    const tips = [...branches, ...this.#appliedStashes.map(commit => ({ commit }))];
    if (tips.length === 0) return [];
    const files = candidates.map(({ edit, path }) => ({ edit, path, ids: ids.get(edit.path)! }));
    return (await git.run(signal => gitHeldAtTips(checkout, tips, files, { signal }))).map(({ edit }) => edit.path);
  }

  #discoveredEdit(
    discovery: SourceDiscovery,
    path: string,
    before: ObservedSource | undefined,
    after: Source | undefined,
    baseline: boolean,
  ): CodeRuleEdit | undefined {
    const baselinePath = this.#baselinePath(discovery, path, before, baseline);
    // A first observation made after a shell write is not a trustworthy preimage.
    // Preserve it as an uncaptured change, never as newly generated source.
    if ((baselinePath && !changedSinceStart(discovery, after)) || sameSource(before, after)) {
      this.#keepFound(path, after, baselinePath);
      return undefined;
    }
    if (after === undefined) return this.#deletedEdit(path, before);
    this.#observe(after);
    return uncapturedEdit(path, after, uncapturedPreimage(baselinePath, before));
  }

  /**
   * Keeps what a walk found of `path` that is no edit: `after` as the session's observation. A file gone that the
   * session never read (no digest: no rule reads it) is no edit either, and is forgotten as a read file gone is
   * (`#deletedEdit`): kept, it would stay for the session's life, and each walk of its worktree would ask the disk after
   * it. A baseline's gone file stays as it was.
   */
  #keepFound(path: string, after: Source | undefined, baselinePath: boolean): void {
    if (after !== undefined) this.#observe(after);
    else if (!baselinePath) this.#unobserve(path);
  }

  /** Keep a source the reader observed, sharing its strings if it is new to the reader. */
  #observe(source: Source): void {
    this.#keepObservation(this.#readerObservation(source));
  }

  /** Key an observation by its own path. In another worktree, keep it only where it differs from the held snapshot. */
  #keepObservation(observed: ObservedSource): void {
    this.#worktreeView.unhide(observed.path);
    if (this.#worktreeView.holds(observed.path, observed)) this.#observed.delete(observed.path);
    else this.#observed.set(observed.path, observed);
  }

  #readerObservation(source: Source): ObservedSource {
    const discovery = this.#discovery;
    if (discovery?.commonGit === undefined) return observation(source);
    const earlier = discovery.observed.get(source.path);
    const cached = earlier === undefined ? this.#observations?.get(discovery.root)?.get(source.path) : undefined;
    return shareObservation(source, earlier, this.#peerSources(discovery.root, discovery.commonGit), cached);
  }

  /** Read through the existing holders. The lookup takes no ownership of any observation map. */
  *#peerSources(root: string, commonGit: string | undefined): Iterable<ObservedFiles> {
    if (commonGit === undefined) return;
    for (const reader of this.#readers.active()) {
      if (reader.root !== root && reader.state.commonGit === commonGit) yield reader.state.observed;
    }
    for (const peers of this.#walkPeers()) yield* peers(root, commonGit);
  }

  *#walkPeers(): Iterable<WorktreeWatch["peerSources"]> {
    const seen = new Set<WorktreeWatch["peerSources"]>();
    for (const { state } of this.#readers.active()) {
      const peers = state.worktrees.watch?.peerSources;
      if (peers === undefined || seen.has(peers)) continue;
      seen.add(peers);
      yield peers;
    }
  }

  /**
   * The walk is a baseline, but for a source the evaluator held before a suspension (`#heldNames`), or it first sees
   * `path` under a subtree a walk could not read or in a worktree whose first walk is still to finish.
   */
  #baselinePath(discovery: SourceDiscovery, path: string, before: ObservedSource | undefined, baseline: boolean): boolean {
    // A source held before a suspension is compared with what was last observed of it, as a walk of the open session would.
    if (baseline) return !this.#heldNames.has(path);
    return before === undefined
      && [discovery.baselineRoots, discovery.worktrees.baselineRoots, discovery.worktrees.fresh].some(roots => underBaselineRoot(roots, path));
  }

  #deletedEdit(path: string, before: ObservedSource | undefined): CodeRuleEdit | undefined {
    this.#unobserve(path);
    if (before === undefined) return undefined;
    return { path, language: before.language, previousReadError: "Source was deleted without a captured preimage", deleted: true };
  }

  async #observeSources(walk: SourceWalk): Promise<SourceScan> {
    const { scan } = walk;
    await this.#observeStack(walk);
    const judged = await judgeRefusals(walk);
    for (const source of scan.sources.values()) recordReadError(scan, source);
    settleRefusals(scan, judged);
    return scan;
  }

  async #observeStack(walk: SourceWalk): Promise<void> {
    const { discovery, stack } = walk;
    while (!discovery.cancelled && stack.length > 0) {
      const wave = stack.splice(-OBSERVATION_CONCURRENCY);
      await Promise.all(wave.map(absolute => this.#observePath(walk, absolute)));
    }
  }

  async #observePath(walk: SourceWalk, absolute: string): Promise<void> {
    let info: FoundEntry;
    try {
      info = await lookAt(absolute);
    } catch (error) {
      this.#observationFailed(walk, absolute, error, undefined);
      return;
    }
    await this.#observeFound(walk, absolute, info);
  }

  /**
   * Observes what a pass of noticed paths found at `absolute` by its own look (`noticedEntry`), as `#observePath` does
   * what the walk finds; a failure to read it is the walk's to record.
   */
  async #observeFound(walk: SourceWalk, absolute: string, info: FoundEntry): Promise<void> {
    try {
      await this.#observeEntry(walk, absolute, info);
    } catch (error) {
      this.#observationFailed(walk, absolute, error, info);
    }
  }

  /**
   * What the walk keeps of its failure to look at or read `absolute` (`info`: what its lstat found, when it answered):
   * nothing for a path gone when examined, which the walk gave up on (`goneWhenExamined`); else the failure, and an
   * EPERM refusal to look at again (`noteRefusal`). A whole walk and a pass of noticed paths keep the same.
   */
  #observationFailed(walk: SourceWalk, absolute: string, error: unknown, info: FoundEntry | undefined): void {
    if (walk.discovery.cancelled) return;
    if (goneWhenExamined(walk, absolute, error)) {
      gaveUpOn(walk.scan);
      return;
    }
    this.#recordObservationFailure(walk, absolute, error, info?.isFile() === true);
    noteRefusal(walk, absolute, error, info?.exact);
  }

  async #observeEntry(walk: SourceWalk, absolute: string, info: FoundEntry): Promise<void> {
    if (walk.discovery.cancelled || info.isSymbolicLink()) return;
    if (info.isDirectory()) await this.#expandDirectory(walk, absolute);
    else if (info.isFile()) await this.#observeRegularFile(walk, absolute, info);
  }

  /**
   * Folders Git ignores (when the session follows `.gitignore`) are never entered, so nothing below them is observed.
   * A folder's `.git` is not entered either, and marks the checkout that owns the folder's files (`SourceScan.checkouts`).
   * The listing is read whole first, so the view learns whether it names a `.git` entry before any of its entries is
   * asked about (`WalkView.folderListed`). A linked worktree of the same repository below where the walk starts is a
   * checkout of its own, left out: a walk reads it only from its own top folder, once a session works there
   * (`CheckoutRegistrations`).
   */
  async #expandDirectory(walk: SourceWalk, absolute: string): Promise<void> {
    const listing = await opendir(absolute);
    const seen = walk.scan.seen;
    const folder = walkPath(walk, absolute);
    const entries = await wholeListing(walk, folder, listing);
    if (folder !== "" && await linkedWorktreeOf(absolute, entries, walk.gitCommon)) {
      seen?.leftOut.add(folder);
      return;
    }
    seen?.folders.add(folder);
    for (const entry of entries) {
      if (walk.discovery.cancelled) return;
      if (entry.name === ".git") this.#noteCheckout(walk, join(absolute, entry.name));
      else if (this.#walksInto(walk, absolute, entry)) walk.stack.push(join(absolute, entry.name));
      else seen?.leftOut.add(walkPath(walk, join(absolute, entry.name)));
    }
  }

  /**
   * Asks for the owner of the `.git` entry, not of its folder: it is owned as the files beside it are. One removed as the
   * walk asks (`vanished`) marks no checkout, and never fails the folder that listed it. The walk never enters the entry,
   * and each other entry the listing named is examined, so a folder moved as the walk lists it is found there
   * (`goneWhenExamined`).
   */
  #noteCheckout(walk: SourceWalk, gitEntry: string): void {
    let checkout: string | undefined;
    try {
      checkout = walk.checkoutOf(walkPath(walk, gitEntry));
    } catch (error) {
      if (vanished(error)) return;
      throw error;
    }
    if (checkout !== undefined) walk.scan.checkouts.add(checkout);
  }

  /** A folder another walk starts at is not walked twice, and Rerail's own state is never walked (`#keptByRerail`). */
  #walksInto(walk: SourceWalk, absolute: string, entry: Dirent): boolean {
    if (neverWalked(entry)) return false;
    const child = join(absolute, entry.name);
    if (this.#keptByRerail(child)) return false;
    if (!entry.isDirectory()) return entry.isFile();
    return !walk.roots.has(child) && !ignoredFolder(walk, child);
  }

  /**
   * Whether `absolute` is Rerail's own state, or inside it, as any session reading the folder names it (`rerailState`):
   * its records and database change at every event, and are no one's change.
   */
  #keptByRerail(absolute: string): boolean {
    for (const member of this.#reader?.members ?? [this])
      if (member.#rerailState.some(kept => absolute === kept || absolute.startsWith(`${kept}${sep}`))) return true;
    return false;
  }

  /**
   * A file Git ignores is not observed at all: no baseline entry, so no later read or edit of it is audited. A
   * `.gitignore` is observed by its stamp whatever Git says of it, since it decides what is ignored.
   */
  async #observeRegularFile(walk: SourceWalk, absolute: string, info: FoundEntry): Promise<void> {
    const path = walkPath(walk, absolute);
    if (basename(path) === GITIGNORE || !walk.view.ignoresPath?.(path, false)) await this.#observeFile(walk, sourceLocation(absolute, path), info);
    else walk.scan.seen?.leftOut.add(path);
  }

  /** Observes a file, noting it when it has another name (`SourceScan.linked`). */
  async #observeFile(walk: SourceWalk, location: SourceLocation, info: FoundEntry): Promise<void> {
    if (info.nlink > 1) walk.scan.linked?.note(location.path);
    const observed = await this.#observedFile(walk, location, info);
    if (observed !== undefined) walk.scan.sources.set(location.path, observed);
  }

  /**
   * What the walk observes of a file; undefined once the walk is cancelled. A file the auditor does not read keeps the
   * digest it had, and one whose stamp holds keeps its observation. An unlisted binary file is observed without a read,
   * nor a read error, so it is not read again while its stamp holds. Nothing is read of one a shell command may be
   * writing (`leftUnread`).
   */
  async #observedFile(walk: SourceWalk, location: SourceLocation, info: FoundEntry): Promise<Source | undefined> {
    const stamped = { path: location.path, language: location.language, stamp: fileStamp(info), observedAt: walk.observedAt };
    const previous = walk.previousSources.get(location.path);

    const modifiedAt = Math.max(info.mtimeMs, info.ctimeMs);
    if (staleStamp(previous, stamped.stamp, modifiedAt)) return previous;
    if (!walk.view.acceptsPath(location.path)) return { ...stamped, ...knownDigest(previous) };
    // Set aside unread, as the apply would set aside whatever a read found: by its stamp, the pass after reads it by name
    // (`leftToCommands`).
    if (walk.leftToCommand(previous, { modifiedAt })) return { ...stamped, modifiedAt, ...leftUnread(location, info, previous) };
    await listedBeforeRead(walk, modifiedAt);
    const unread = await unreadFile(location, info);
    if (unread !== undefined) return { ...stamped, modifiedAt, ...unread };
    return await lendInRoom(walk, { stamped: { ...stamped, modifiedAt }, previous, size: info.size }, async () => await walk.buffers.lend(
      location.absolute, info.size, async read => await this.#readObservedFile(walk, location, { ...stamped, modifiedAt }, previous, read),
    ));
  }

  async #readObservedFile(
    walk: SourceWalk,
    location: SourceLocation,
    stamped: StampedSource,
    previous: ObservedSource | undefined,
    read: LentBytes,
  ): Promise<Source | undefined> {
    if (walk.discovery.cancelled) return undefined;
    const modifiedAt = await stampOfRead(walk, location.absolute, stamped.modifiedAt, at => undatedRead(previous, read.bytes, at));
    if (walk.discovery.cancelled) return undefined;
    // A baseline walk keeps what was seen of a file a command may be writing, and leaves the file to the walk after.
    if (modifiedAt === undefined) return previous;
    const content = nonText(location, read.bytes);
    return content === undefined ? readText(walk, { ...stamped, modifiedAt }, previous, read) : { ...stamped, modifiedAt, ...content };
  }

  /** `file` when the path is known to be a file: an unlisted one fails as a source, not as a folder walked. */
  #recordObservationFailure(walk: SourceWalk, absolute: string, error: unknown, file: boolean): void {
    const path = walkPath(walk, absolute);
    const language = sourceLanguageOfPath(path) ?? (file ? UNLISTED_TEXT_LANGUAGE : undefined);
    const readError = errorMessage(error);
    if (language === undefined) failFolder(walk, path, readError);
    else walk.scan.sources.set(path, { path, language, readError });
  }

  #readEdit(source: Source, preimage: Preimage | undefined): CodeRuleEdit | undefined {
    if (source.text !== undefined && unchangedSince(source, preimage)) {
      this.#observe(source);
      return undefined;
    }
    // Absent before the call and after it, as a path the input named that is no file: nothing was edited.
    if (absentThroughout(source, preimage)) return undefined;
    const edit = this.#editFromToolSource(source, preimage);
    this.#updateObservedSource(source);
    return edit;
  }

  #editFromToolSource(source: Source, preimage: Preimage | undefined): CodeRuleEdit | undefined {
    const edit = { path: source.path, language: source.language, ...previousOf(preimage) };
    if (source.text !== undefined) return { ...edit, generatedText: source.text };
    if (source.deleted === true) return { ...edit, deleted: true };
    return source.readError === undefined ? undefined : { ...edit, readError: source.readError };
  }

  #updateObservedSource(source: Source): void {
    if (source.readError !== undefined) return;
    if (source.deleted) this.#unobserve(source.path);
    else this.#observe(source);
  }

  /** What the session last observed of `path`: its own observation, else the snapshot of the worktree holding it. */
  #observedSource(path: string): ObservedSource | undefined {
    return this.#observed.get(path) ?? this.#worktreeView.get(path);
  }

  /** Forgets `path`, gone; in another worktree, it is marked gone where the snapshot the session took holds it. */
  #unobserve(path: string): void {
    this.#observed.delete(path);
    this.#worktreeView.hide(path);
  }

  async #readSource(root: string, configuredPath: string): Promise<Source | undefined> {
    const location = this.#sourceLocation(root, configuredPath);
    if (location === undefined) return undefined;
    try {
      return await this.#readLocatedSource(root, location);
    } catch (error) {
      return this.#failedSourceRead(location, error);
    }
  }

  /** Paths outside the session folder are kept, keyed relative to it (`../sibling/x.ts`); the auditor decides. */
  #sourceLocation(root: string, configuredPath: string): SourceLocation | undefined {
    const path = sessionRelativePath(root, configuredPath);
    if (path === undefined || !this.#auditor.acceptsPath(path)) return undefined;
    return sourceLocation(resolve(root, configuredPath), path);
  }

  /**
   * Reads the file through one descriptor opened without following a final symlink. Its real path must stay inside
   * the checkout that owns it (the session folder for an auditor that judges one folder), and still name the file
   * that was opened, so a folder swapped for a symlink mid-read cannot bring outside bytes in. A file the auditor
   * finds no owner for is not read, and an unlisted path that is no regular file, or a binary one, is no source. The
   * file is judged by where it really is as well as by its spelled path (`judgedWhereItLeads`), as the auditor judges it.
   */
  async #readLocatedSource(root: string, location: SourceLocation): Promise<Source | undefined> {
    const handle = await openSource(location.absolute);
    if (handle === undefined) return undefined;
    try {
      const info = new FoundEntry(await handle.stat({ bigint: true }));
      if (!info.isFile()) return location.unlisted ? undefined : { path: location.path, language: location.language, readError: "Source is not a regular file" };
      const real = await this.#realPathInPlace(root, location, info);
      return real === undefined ? undefined : judgedWhereItLeads(await readOpenedSource(handle, location, info), real);
    } finally {
      await handle.close();
    }
  }

  /**
   * The file's real path, `/`-separated from the checkout that owns it, when it stays inside that checkout and still
   * names the file that was opened; undefined otherwise.
   */
  async #realPathInPlace(root: string, location: SourceLocation, info: FoundEntry): Promise<string | undefined> {
    const owner = this.#owningCheckout(root, location.path);
    if (owner === undefined) return undefined;
    const canonical = await realpath(location.absolute);
    if (!withinFolder(owner, canonical)) return undefined;
    const named = await lstat(canonical, { bigint: true });
    return sameEntry(named, info.exact) ? relative(owner, canonical).split(sep).join("/") : undefined;
  }

  #failedSourceRead(location: SourceLocation, error: unknown): Source {
    if (hasErrorCode(error, "ENOENT")) return { path: location.path, language: location.language, deleted: true };
    return { path: location.path, language: location.language, readError: errorMessage(error) };
  }

  /**
   * Audits `captured` at the session's next revision, each made from the preimage `#recoverPreimages` gives it, which
   * `recovered` is told of before the audit begins.
   */
  async #auditEdits(
    discovery: SourceDiscovery,
    captured: CodeRuleEditBatch["edits"],
    checkpoints: CodeRuleCheckpoint[],
    uncaptured: ReadonlyMap<string, string>,
    mode?: AuditMode,
    attributed?: AuditAttributed,
    recovered?: (edits: CodeRuleEditBatch["edits"]) => void,
  ): Promise<CodeRuleResponse> {
    const sessionId = this.#requireSession();
    const edits = await this.#recoverPreimages(discovery, captured, uncaptured);
    recovered?.(edits);
    this.#keepAuditedTexts(edits);
    const paths = edits.map(edit => edit.path).sort(compareDeterministicStrings);
    this.#revision += 1;
    this.#revised(sessionId, this.#revision, paths);
    this.#lastResponse = await this.#auditor.auditGeneratedEdits(sessionId, {
      revision: this.#revision, checkpoints, edits, ...(mode === undefined ? {} : { mode }), ...(attributed === undefined ? {} : { attributed }),
    });
    return this.#lastResponse;
  }

  /**
   * Keeps the text each edit about to be audited leaves, as the evaluator will hold it: the session's edit. The
   * evaluator keeps the text it held of a file it could not read, so the session keeps it too.
   */
  #keepAuditedTexts(edits: CodeRuleEditBatch["edits"]): void {
    for (const edit of edits) {
      if (edit.readError !== undefined) continue;
      this.#forgetText(edit.path);
      if (edit.generatedText !== undefined) this.#rememberText(edit.path, edit.generatedText, "edit");
    }
  }

  /**
   * Gives each edit `uncaptured` names (made with no preimage captured: a shell write, a tool call whose start was not
   * seen) the source it changed, where that is known exactly: the text this session last saw the file with, else its
   * Git index or `HEAD` blob, each taken only when its SHA-256 is the digest observed before the change. Any other
   * keeps its `previousReadError`, so the generated lines stay unknown rather than guessed.
   */
  async #recoverPreimages(
    discovery: SourceDiscovery,
    edits: CodeRuleEditBatch["edits"],
    uncaptured: ReadonlyMap<string, string>,
  ): Promise<CodeRuleEditBatch["edits"]> {
    if (uncaptured.size === 0) return edits;
    const recovered = new Map<string, string>();
    const unresolved = this.#recoverFromTexts(batchDigests(edits, uncaptured), recovered);
    for (const [checkout, paths] of this.#byOwningCheckout(discovery.root, unresolved, path => path).owned)
      await recoverFromGit(discovery, checkout, paths, uncaptured, recovered);
    return edits.map(edit => {
      const previousText = recovered.get(edit.path);
      if (previousText === undefined) return edit;
      const { previousReadError: _uncaptured, ...rest } = edit;
      return { ...rest, previousText };
    });
  }

  /** Puts in `recovered` each source this session last saw with the digest `uncaptured` names; the rest it returns. */
  #recoverFromTexts(uncaptured: ReadonlyMap<string, string>, recovered: Map<string, string>): string[] {
    const unresolved: string[] = [];
    for (const [path, digest] of uncaptured) {
      const text = this.#texts.get(path)?.text;
      if (text !== undefined && createHash("sha256").update(text).digest("hex") === digest) recovered.set(path, text);
      else unresolved.push(path);
    }
    return unresolved;
  }

  /**
   * `items` by the checkout that owns each one's path, whose Git holds its blobs (a worktree in the session's folder is
   * not the session's checkout); `unowned` has those no checkout owns, which no lane audits. A group holds its items in
   * the order of `items`, and the groups come in the order of their first item. The paths of a walk (`walked`) are files
   * it found, which are no symbolic links, or files the session took before, which the router accepts only where a link
   * stays in its folder's checkout (`acceptsPath`): the checkout of each is its folder's, as the view that walk asked
   * gives it (`WalkStart.view`), else a view made here, which looks each folder up once. Any other path is looked up
   * whole.
   */
  #byOwningCheckout<T>(
    root: string,
    items: readonly T[],
    pathOf: (item: T) => string,
    walked?: WalkStart,
  ): { owned: Map<string, T[]>; unowned: T[] } {
    const owned = new Map<string, T[]>();
    const unowned: T[] = [];
    const checkoutOf = walked === undefined ? (path: string) => this.#owningCheckout(root, path) : this.#walkedCheckoutOf(root, walked.view);
    for (const item of items) {
      const checkout = checkoutOf(pathOf(item));
      if (checkout === undefined) unowned.push(item);
      else appendToGroup(owned, checkout, item);
    }
    return { owned, unowned };
  }

  /**
   * `#owningCheckout` of the paths a walk found, through `asked`, the view the walk asked, else a view of the auditor
   * that looks each folder up once. An auditor that judges one folder owns every path at the session folder, whatever
   * its view says, as it does a path it is named.
   */
  #walkedCheckoutOf(root: string, asked: WalkView | undefined): (path: string) => string | undefined {
    if (this.#auditor.sourceRoot === undefined) return () => root;
    const view = asked ?? this.#auditor.walkView?.();
    return view?.sourceRoot === undefined ? path => this.#owningCheckout(root, path) : path => view.sourceRoot?.(path);
  }

  /** The checkout that owns `path`: the session folder for an auditor that judges one folder. */
  #owningCheckout(root: string, path: string): string | undefined {
    return this.#auditor.sourceRoot === undefined ? root : this.#auditor.sourceRoot(path);
  }

  /**
   * Puts in `scan.firstSeen` the text of each source the walk saw first, in the session folder or a worktree new to it,
   * that its checkout's index may not hold (`gitModifiedOrUntrackedPaths`): changed before the session, neither its
   * index nor its `HEAD` blob is the preimage of the session's next shell write to it.
   */
  async #readFirstSeenTexts(discovery: SourceDiscovery, walk: WalkStart, scan: SourceScan): Promise<void> {
    await this.#takeFirstSeenTexts(discovery, await this.#firstSeenModifiedOrUntracked(discovery, walk, scan), scan);
  }

  /**
   * Reads each of `listed` again, while the session's first-sight budget lasts, and puts in `taking.firstSeen` each that
   * still has the digest `taking.sources` holds for it.
   */
  async #takeFirstSeenTexts(discovery: SourceDiscovery, listed: string[], taking: FirstSightTake): Promise<void> {
    let bytes = this.#firstSightBytes;
    while (listed.length > 0 && bytes < this.#firstSightTextBytes && !this.#abandoned(discovery)) {
      const wave = listed.splice(0, OBSERVATION_CONCURRENCY);
      bytes += takeFirstSeen(taking, await Promise.all(await this.#startReads(discovery.root, wave)));
    }
  }

  /**
   * Starts a read of each of `paths`, giving the thread back after each start. A read first finds its file's checkout,
   * which builds that checkout's rules the first time the session asks of it: a take of many worktrees new to a session
   * built a wave's worth at once, and other sessions' hooks waited seconds for the thread.
   */
  async #startReads(root: string, paths: readonly string[]): Promise<Array<Promise<Source | undefined>>> {
    const reads: Array<Promise<Source | undefined>> = [];
    for (const path of paths) {
      const read = this.#readSource(root, path);
      // Handled where the reads are awaited together; this keeps a failure from counting as unhandled meanwhile.
      read.catch(() => undefined);
      reads.push(read);
      await nextTurn();
    }
    return reads;
  }

  /**
   * The sources `walk` saw first that their checkout's Git lists as modified or untracked. A checkout whose Git ran past
   * its time limit lists none: the walk goes on, and puts what it saw first there in `scan.lateListings`, for a listing
   * asked again once the walk is applied (`#listLateAgain`). Had the walk taken it as listing none, each such file
   * would be measured whole at the session's next shell write to it; had it waited for a second listing, or failed,
   * what it found would be checked at a later boundary.
   */
  async #firstSeenModifiedOrUntracked(discovery: SourceDiscovery, walk: WalkStart, scan: SourceScan): Promise<string[]> {
    const firstSeen = [...scan.sources.keys()].filter(path => this.#firstSeen(discovery, walk, path));
    const listed: string[] = [];
    for (const [checkout, paths] of this.#byOwningCheckout(discovery.root, firstSeen, path => path, walk).owned) {
      const seen = new Set(paths);
      const changed = await discovery.git.run(signal => gitModifiedOrUntrackedPaths(checkout, { signal }));
      if (changed === undefined) {
        scan.lateListings.set(checkout, sourcesAt(scan, paths));
        continue;
      }
      for (const path of changed) {
        const inSession = sessionPath(discovery.root, resolve(checkout, path));
        if (seen.has(inSession)) listed.push(inSession);
      }
    }
    return listed;
  }

  /** The walk is the first to see `path` (`#baselinePath`), which it answers for, and the session holds no text for it. */
  #firstSeen(discovery: SourceDiscovery, walk: WalkStart, path: string): boolean {
    if (this.#texts.has(path) || !walkAnswersFor(discovery, walk, path)) return false;
    return this.#baselinePath(discovery, path, walk.previous.get(path), walk.baseline);
  }

  /**
   * Keeps each of a walk's `firstSeen` texts (no change of the session's) that the session holds no text for, while it
   * is still what the session last observed of the source and the session's first-sight budget holds it.
   */
  #keepFirstSeenTexts(firstSeen: SourceScan["firstSeen"]): void {
    for (const [path, { text, digest }] of firstSeen) {
      if (this.#firstSightBytes + Buffer.byteLength(text) > this.#firstSightTextBytes) continue;
      if (!this.#texts.has(path) && this.#observedSource(path)?.digest === digest) this.#rememberText(path, text, "first-sight");
    }
  }

  /** Keeps `text`, from `origin`, as the source's latest; past `MAX_SESSION_TEXT_BYTES`, the least recently changed go. */
  #rememberText(path: string, text: string, origin: TextOrigin): void {
    this.#forgetText(path);
    const bytes = Buffer.byteLength(text);
    this.#texts.set(path, { text, bytes, origin });
    this.#textBytes += bytes;
    if (origin === "first-sight") this.#firstSightBytes += bytes;
    for (const [oldest] of this.#texts) {
      if (this.#textBytes <= this.#sessionTextBytes) break;
      this.#forgetText(oldest);
    }
  }

  #forgetText(path: string): void {
    this.#heldNames.delete(path);
    const entry = this.#texts.get(path);
    if (entry !== undefined) this.#dropText(path, entry);
  }

  #dropText(path: string, entry: { bytes: number; origin: TextOrigin }): void {
    this.#texts.delete(path);
    this.#textBytes -= entry.bytes;
    if (entry.origin === "first-sight") this.#firstSightBytes -= entry.bytes;
  }

  /**
   * Marks each of `edits` (relative to `root`), checked by the session's own tool result or written by Rerail, as handed
   * as it is now: a reader that finds it changed hands it to no one (`CheckoutReaders.hand`).
   */
  #markHanded(root: string, edits: readonly CodeRuleEdit[]): void {
    for (const edit of edits) {
      const path = resolve(root, edit.path);
      const observed = this.#observedSource(edit.path);
      const checkout = this.#checkoutOfFolder(root, dirname(path));
      this.#readers.hand({ checkout, path, stamp: observed?.modifiedAt, before: undefined, after: observed?.digest });
    }
  }

  #touchSource(discovery: SourceDiscovery, path: string): void {
    discovery.versions.set(path, (discovery.versions.get(path) ?? 0) + 1);
  }

  #requireDiscovery(): SourceDiscovery {
    const discovery = this.#discovery;
    if (discovery === undefined || discovery.cancelled) throw new Error("Policy workspace is not open");
    return discovery;
  }

  #assertDiscovery(discovery: SourceDiscovery): void {
    if (this.#discovery !== discovery) throw new Error("Policy workspace is not open");
  }

  /**
   * The walks' gaps as a `source-incomplete` failure on the last response (`saidGaps`); the last response alone when there
   * are none. Each gap the walks found is told to `onDiscoveryGaps` too, as its own gap, until the record holds it
   * (`#tellGaps`), whether or not the text says it again; a walk still to finish is none.
   */
  #discoveryResponse(discovery: SourceDiscovery, boundary: DiscoveryGap["boundary"]): CodeRuleResponse {
    this.#tellGaps(boundary, discovery);
    const message = discoveryGap(discovery, saidGaps(discovery).map(gap => this.#namedGap(gap)));
    if (message === undefined) return this.#lastResponse;
    return {
      ...this.#lastResponse,
      failures: [...this.#lastResponse.failures, {
        clauseId: "source-discovery", code: "source-incomplete", message, stage: "scan",
      }],
    };
  }

  /**
   * `gap` when the session's record holds no gap of its key (`#toldGaps`), nor is about to (`telling`); past
   * `MAX_TOLD_GAPS` gaps, the one that says the rest go untold (`untoldGaps`), until it is told. A gap that heals and
   * comes back is not told again.
   */
  #untold(gap: DiscoveryGap, telling: ReadonlyMap<string, DiscoveryGap>): DiscoveryGap | undefined {
    if (this.#toldGaps.has(gap.key) || telling.has(gap.key)) return undefined;
    const told = this.#toldGaps.size + telling.size < MAX_TOLD_GAPS ? gap : untoldGaps(gap.boundary);
    return this.#toldGaps.has(told.key) ? undefined : told;
  }

  #requireSession(): string {
    if (this.#sessionId === undefined) throw new Error("Policy workspace is not open");
    return this.#sessionId;
  }

  async #enqueue<T>(operation: () => Promise<T>, take?: WorktreeWatch): Promise<T> {
    if (this.#queued > 0) take?.queuedBehind(this.#queue);
    this.#queued++;
    const pending = this.#queue.then(operation, operation);
    const done = (): void => { this.#queued--; };
    this.#queue = pending.then(done, done);
    return await pending;
  }
}
