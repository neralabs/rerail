/**
 * The walk of a repository's other worktrees, shared by every session that watches them. A shell write in another
 * worktree is seen only by walking it, and every session of the repository walked them all for itself: each kept an
 * observation of every file of every other worktree, so with sessions in many worktrees the daemon's memory, and the time
 * it spent walking, grew with the sessions times the worktrees times their files. Here one walk reads each worktree
 * once, for every session watching it, and keeps what it saw as a snapshot; each session takes from a walk only the
 * sources that changed since the snapshot it took last (`CodeRuleBridge`).
 *
 * A walk reads only the worktrees that may have changed since it last read them: each it has no read of, each a change
 * notice named or that cannot be watched (`WorktreeNotices`), each where something no notice tells of moved (its
 * `HEAD`, its index, the worktrees inside it, and what `WorktreeLook` looks at), and each whose last read is
 * `WORKTREE_FULL_WALK_MS` old. It hands each session what it saw of the others last time. Reading them all stat'ed
 * every file of every worktree on each walk: with 190 worktrees, about 5 s of the daemon's main thread a walk.
 */
import { channel } from "node:diagnostics_channel";
import { lstat } from "node:fs/promises";
import { join, sep } from "node:path";
import { FolderPlaces } from "../catalog/checkouts/folder-places.js";
import { watchRuleFiles } from "../catalog/watch/rule-file-reads.js";
import { fileStamp } from "../file-stamp.js";
import { gitFirstSightListing, GitReads, type FirstSightListing, type HeadListing } from "../git.js";
import { readGitHead } from "../git-head-reader.js";
import { CheckoutReaders } from "./attribution/checkout-reader.js";
import { RepositoryClaims } from "./attribution/claims.js";
import { CheckoutRegistrations } from "./attribution/registrations.js";
import type { ObservedSource, ScanError, SessionReaders, Source, SourceScan } from "./code-rule-bridge.js";
import { type ObservedFiles, shareObservation } from "./attribution/observation-strings.js";
import type { TreeWatch } from "./tree-watch.js";
import { lookMoved, type WalkFiles, type WorktreeLook, WorktreeLooks } from "./worktree-look.js";
import { SharedTreeWatch, WorktreeNotices, type WorktreeRead } from "./worktree-notices.js";

/**
 * The least time between two walks of the other worktrees that answer one session's asks, which take time per worktree
 * and nothing waits for; after a walk that took longer than this, the session waits as long as it took. So no session
 * keeps walks going more than half the time, as when each session walked them on its own. A look in parts (`TextRoom`)
 * counts as one walk: each part reads on after `#taken`, and the gap follows the last part, at least as long as the
 * whole look. Only there does one session hold back another's walk, for `TAKE_LIMIT_MS` a part at most.
 */
export const WORKTREE_WALK_GAP_MS = 5_000;

/**
 * The most bytes of text one walk keeps at once (`TextRoom`), over every worktree it reads. A walk keeps the text of each
 * file a session may take as an edit until every session has taken it, and sessions take every file of a worktree a
 * command added and committed in (#1914).
 */
const WALK_TEXT_BYTES = 64 * 1024 * 1024;

/**
 * How long the next part waits for each session's take behind other calls on a lane (`#taken`). The take's own
 * reads, Git checks and audits cost none of this time. A session still queued when time runs out keeps each part
 * it has not taken (`#deliver`), over the room if it must.
 */
const TAKE_WAIT_MS = 1_000;

/**
 * How long the next part waits for each session's take in all, its own work included (`#taken`): well past what the
 * reads, Git checks and audits of a full room take, so only a take that is stuck reaches it (`Watching.stuck`). The other
 * sessions' walks then go on.
 */
const TAKE_LIMIT_MS = 30_000;

/**
 * The room one walk has for the text it keeps (`WALK_TEXT_BYTES`), shared by its reads of every worktree. A read takes
 * room for a file before it reads one whose text it may keep, and gives back what it did not keep; a file that does not
 * fit is left to the next walk. It starts without a gap once each session this walk was for has taken it, spent
 * `TAKE_WAIT_MS` queued behind other calls or reached `TAKE_LIMIT_MS`. The first file always fits, so each walk reads on.
 */
export class TextRoom {
  readonly #bytes: number;
  #left: number;

  constructor(bytes: number) {
    this.#bytes = bytes;
    this.#left = bytes;
  }

  /** Takes room for a text of at most `bytes`; false, taking none, when they do not fit beside the text already kept. */
  take(bytes: number): boolean {
    if (bytes > this.#left && this.#left < this.#bytes) return false;
    this.#left -= bytes;
    return true;
  }

  /** Gives back room a read took (`take`) and kept no text in. */
  give(bytes: number): void {
    this.#left += bytes;
  }
}

/**
 * The clock the walks are paced by (`WORKTREE_WALK_GAP_MS`): the one the pause's own timer runs on, not the time of day,
 * so a pause counts what its timer counts. On Linux it stands still while the system is suspended, so a suspend inside a
 * walk adds nothing to the pause after it; on Windows and macOS it counts a sleep, as their timers do. On every system a
 * change of the time of day (a person setting the clock, a time sync after a resume) neither stretches a pause nor cuts
 * it short.
 */
function pacingNow(): number {
  return performance.now();
}

/**
 * `watcher`'s preparation for a walk, when it has one to make. A failure stays that session's: the walk every session
 * shares goes on, and the session walks with the checkouts it holds, as when its take fails.
 */
function preparation(watcher: WorktreeWatcher): Promise<void> | undefined {
  try {
    return watcher.prepare?.()?.catch(() => undefined);
  } catch {
    return undefined;
  }
}

/**
 * How long walks trust change notices for a worktree: a walk reads one whose last read began this long ago, and one is
 * timed for it though every session watching it is idle. A write no notice tells of (through a hard link, a memory
 * map, on Linux only one its program still holds, a file another program holds open on Windows, or one the system
 * lost without saying so) is found then.
 */
export const WORKTREE_FULL_WALK_MS = 600_000;

/**
 * How often walks take the change notices while they watch a worktree, between walks too. A notice comes some time
 * after its write (FSEvents holds them up to a tenth of a second, inotify and ReadDirectoryChangesW hand them over on a
 * thread of their own), so one may come just after a walk took the notices and decided not to read its worktree: the
 * walk it asks for then reads it, once each session watching it is past its gap.
 */
export const WORKTREE_NOTICE_MS = 250;

/**
 * The `node:diagnostics_channel` channel on which the walks count their reads, and the sessions the turns of their lanes
 * that apply what the walks found, for whoever measures the daemon: a load test subscribes through the inspector and
 * reads the end of the daemon's first pass over every worktree from it. Nothing is published while no one subscribes.
 */
const WORKTREE_WALK_EVENTS = "rerail:worktree-walks";

/** What the walks publish as each read of a worktree ends: whether it was the worktree's first, and whether it found a change. */
interface WorktreeReadEvent {
  readonly kind: "read";
  readonly first: boolean;
  readonly changed: boolean;
}

const walkEvents = channel(WORKTREE_WALK_EVENTS);

/** Tells whoever subscribes (`WORKTREE_WALK_EVENTS`) of a read that made `snapshot` where the walk held `previous`. */
function tellRead(previous: WorktreeSnapshot | undefined, snapshot: WorktreeSnapshot): void {
  if (walkEvents.hasSubscribers) walkEvents.publish({ kind: "read", first: previous === undefined, changed: snapshot !== previous } satisfies WorktreeReadEvent);
}

/** What a session publishes as one turn of its lane applies a walk's take: how many of the take's worktrees it holds. */
interface WorktreeTakeTurnEvent {
  readonly kind: "take-turn";
  readonly worktrees: number;
}

/** Tells whoever subscribes (`WORKTREE_WALK_EVENTS`) of a turn of a session's lane that applies `worktrees` worktrees of a take. */
export function tellTakeTurn(worktrees: number): void {
  if (walkEvents.hasSubscribers) walkEvents.publish({ kind: "take-turn", worktrees } satisfies WorktreeTakeTurnEvent);
}

/**
 * What one walk saw of a worktree, each source by its path in the worktree (`/`-separated). A snapshot never changes: a
 * walk that finds a change makes a new one and keeps the observation of every source it found unchanged, so a session
 * finds what changed since the snapshot it took last by comparing observations by identity.
 */
export interface WorktreeSnapshot {
  readonly sources: ReadonlyMap<string, ObservedSource>;
}

/** What one walk found in one worktree; paths are relative to the worktree, `""` for the worktree itself. */
export interface WorktreeFindings {
  readonly snapshot: WorktreeSnapshot;
  /** The text of each source whose text the walk read as changed since the last snapshot, or as first seen after a watching session opened. */
  readonly texts: ReadonlyMap<string, string>;
  /** The worktree's `HEAD` as the walk began; undefined when Git could not say. */
  readonly head: string | undefined;
  /** Its index's unmerged entries as the walk began (`gitUnmergedReader`); undefined when Git could not list them. */
  readonly unmerged: ReadonlyMap<string, string> | undefined;
  /** The checkouts that own the files the walk found, each one whose `.git` entry it passed (the worktree's own first). */
  readonly checkouts: ReadonlySet<string>;
  /** What Git said of the checkouts inside the worktree: `checkouts` but the worktree's own. */
  readonly inner: InnerCheckouts;
  /**
   * For each of `checkouts`, the files its Git lists as modified or untracked (`gitModifiedOrUntrackedPaths`), relative
   * to it: listed once for every session that takes the worktree for the first time in this walk, and only then
   * (`firstSeenIn`). Undefined for a checkout whose Git ran past its time limit: it did not say which files changed.
   */
  readonly listed: ReadonlyMap<string, readonly string[] | undefined>;
  /**
   * Listed with `listed`, for the worktree's own checkout: which files hold what `head` holds and which may differ
   * (`FirstSightListing.byHead`); absent where Git did not say, and where the first sight takes no file of the worktree
   * for Git to judge: none is stamped since the earliest session seeing it first opened (`listedFor`).
   */
  readonly byHead: ReadonlyMap<string, HeadListing>;
  /** Subtrees the walk could not read. */
  readonly failedRoots: ReadonlySet<string>;
  /**
   * What the read left out (`WorktreeRead.leftOut`): it read nothing at or below each of these paths, so the snapshot
   * says nothing of a file there.
   */
  readonly leftOut: ReadonlySet<string>;
  readonly errors: readonly ScanError[];
  /** The unlisted files it found too large to read, with their stamps. */
  readonly unread: ReadonlyMap<string, { readonly stamp: string; readonly readError: string }>;
  /**
   * The walk left files whose text it may keep to the next walk, for room (`TextRoom`): each session's first sight of the
   * worktree, and the `HEAD` and unmerged entries it keeps of the worktree's checkouts, wait for a read that leaves none.
   */
  readonly partial?: true | undefined;
}

/**
 * What Git said of the checkouts inside a worktree (a submodule there, or a repository of its own), each by its physical
 * path. Read for the walk that finds their files, as the worktree's own `HEAD` and entries are: one read before another
 * walk would be that walk's by the time this one looks.
 */
export interface InnerCheckouts {
  /** `HEAD` as the walk began, of each one a watching session holds a `HEAD` of (`WatcherWalk.heads`). */
  readonly heads: ReadonlyMap<string, string>;
  /**
   * The unmerged entries as the walk began (`gitUnmergedReader`), of each one the last read passed or a watching session
   * holds entries or a `HEAD` of (`WatcherWalk.unmerged`, `WatcherWalk.heads`).
   */
  readonly unmerged: ReadonlyMap<string, ReadonlyMap<string, string>>;
  /**
   * The unmerged entries as the read ended, of each one no read had passed: its snapshot, so a conflict that stops Git
   * there afterwards is new to the walk that follows it.
   */
  readonly passed: ReadonlyMap<string, ReadonlyMap<string, string>>;
}

/** What a walk found in each worktree it read, by the worktree's physical path, as of `observedAt`; or why it stopped. */
export type WorktreeWalk =
  | { readonly found: ReadonlyMap<string, WorktreeFindings>; readonly observedAt: number }
  | { readonly error: string };

/** What a walk asks the session it reads one worktree through. */
export interface WorktreeScan {
  /** The worktree, physical. */
  readonly root: string;
  /** The last snapshot's sources: one whose stamp holds is not read again. */
  readonly previous: ReadonlyMap<string, ObservedSource>;
  /** Keep the text of every source whose digest changed; without it, only of those stamped at or after `startedAt`. */
  readonly captureChanges: boolean;
  readonly startedAt: number;
  /** Subtrees the last read could not read: a source first seen under one keeps no text unless stamped since `startedAt`. */
  readonly baselineRoots: ReadonlySet<string>;
  /**
   * Whether the record of every session the read serves holds the EPERM gap of `path` (`WatcherWalk.holdsRefusal`): a
   * refusal there is a gap, and is not looked at again, so each read looks at those some session has not recorded yet.
   */
  readonly held: (path: string) => boolean;
  /**
   * The refusals the worktree's reads withdrew (`SourceWalk.withdrawn`), through whichever session read it: kept here,
   * by the walk, so a read through another session orders its looks by the same facts.
   */
  readonly withdrawn: Set<string>;
  /** Filesystem-clock reading taken as the walk began. */
  readonly observedAt: number;
  /**
   * Folders the walk leaves out: every worktree it reads and the checkout of every session taking part, so a worktree
   * reads the same whichever sessions take part.
   */
  readonly skip: ReadonlySet<string>;
  /** For a read of a worktree the walks never read, that shows sessions the worktree first: Git's listing of it (`FirstListing`). */
  readonly firstListing?: FirstListing | undefined;
  /** The walk's room for the text it keeps, shared by its reads of every worktree (`TextRoom`). */
  readonly textRoom?: TextRoom | undefined;
}

/**
 * Git's listing of a worktree's own checkout for the sessions a read shows the worktree first, asked before the read
 * takes the bytes of a file that may be a session's write, so the read keeps the text only of a file a session takes.
 * What comes between the two is not seen as before: an edit put back to `HEAD`'s text while Git lists goes unseen, and a
 * file a session's evaluator starts to hold after the ask (`firstSightTakes` is read then) is read again as it takes it.
 */
export interface FirstListing {
  /** When the earliest session seeing the worktree first opened: a file stamped since may be its write (`stampedSince`). */
  readonly since: number;
  /** Asks Git for the listing (`gitFirstSightListing`) at the first call, and waits for it. */
  ask(): Promise<void>;
  /**
   * Whether every session the read is for leaves the file at `path` (relative to the worktree) to its snapshot where the
   * read saw what Git judged: once asked, the listing names it as holding `HEAD`'s text (`HeadListing.atHead`), and no
   * session's first sight takes it whatever Git says (`WatcherWalk.firstSightTakes`).
   */
  leaves(path: string): boolean;
}

/** A read of one worktree: what it found, and what it walked into and left out, which notices are weighed against. */
export type WorktreeScanned = SourceScan & {
  readonly seen: WorktreeRead;
  /** Look up other checkout holders only when keeping the snapshot, after the scan's awaits. */
  readonly strings?: { readonly commonGit: string; readonly peers: () => Iterable<ObservedFiles> } | undefined;
};

/** A session's part in one walk, taken as the walk begins. */
export interface WatcherWalk {
  /** The worktrees the session watches, physical. */
  readonly worktrees: ReadonlySet<string>;
  /** The checkout the reader's folder is in, physical; undefined when none is. Every read leaves it out (`leftOut`). */
  readonly checkout: string | undefined;
  /** Those of `worktrees` the session takes for the first time, or had a subtree of it could not read. */
  readonly firstSight: ReadonlySet<string>;
  /** When the session opened, on the filesystem's clock. */
  readonly startedAt: number;
  /**
   * The checkouts inside its worktrees that it holds a `HEAD` of, physical: those a walk has found a change in. The walk
   * reads theirs as it begins (`InnerCheckouts.heads`); until one does, a checkout there starts no Git process for it.
   */
  readonly heads: ReadonlySet<string>;
  /**
   * The checkouts inside its worktrees that it holds unmerged entries of, physical. The walk reads theirs as it begins
   * even when it kept nothing of their worktree, so the entries a session holds never stay older than the walk.
   */
  readonly unmerged: ReadonlySet<string>;
  /**
   * Reads a worktree for the walk, asking this session which files it reads and which Git ignores; undefined when the
   * session closed meanwhile, and another watching session reads it instead.
   */
  scan(request: WorktreeScan): Promise<WorktreeScanned | undefined>;
  /**
   * Whether the session's record holds the EPERM gap of `path` in the worktree at `root` (physical; `path` relative to it,
   * `.` for it): a look spared there adds no place to the session's record.
   */
  holdsRefusal(root: string, path: string): boolean;
  /**
   * The files of the worktree at `root` (physical; each named relative to it) that the session's first sight of it takes
   * whatever Git's listing says of them; absent, every file. A read keeps the text of each (`FirstListing.leaves`).
   */
  firstSightTakes?(root: string): (path: string) => boolean;
  /**
   * Takes what the walk found. Never rejects: the session records its own failures. What it reads of the walk off its
   * own lane it reads through `inTurn`, so the sessions taking a walk read one after another.
   */
  take(walk: WorktreeWalk, inTurn: ReadTurn): Promise<void>;
}

/**
 * Runs `read` once every read handed out before it has ended (`WatcherWalk.take`). Sessions that joined a repository's
 * walk while its first walk read all take their first sight of every worktree when the next walk ends: read at once,
 * each finding every new worktree's checkout and building its rules, those reads held each other, and every session's
 * hooks, for seconds on Windows. A read waits for no lane and no take, only for the reads before it.
 */
export type ReadTurn = <T>(read: () => Promise<T>) => Promise<T>;

/** A session that watches the other checkouts it works in. */
export interface WorktreeWatcher {
  /** The filesystem's clock (`filesystemClock`). */
  clock(): Promise<number>;
  /**
   * Looks for released checkouts before taking the walk's starting state. One that throws or rejects fails no walk: the
   * session walks with the checkouts it holds (`preparation`).
   */
  prepare?(): Promise<void> | undefined;
  /** Called as each walk begins, before it reads anything; undefined once the session has closed or cannot say. */
  start(): WatcherWalk | undefined;
}

/** A session's watch of the shared walk. */
export interface WorktreeWatch {
  /** Drops index answers under a removed checkout even when a parent is still watched. */
  forgetIndexes(roots: ReadonlySet<string>): void;
  /** The owner's existing snapshots, shared by all its watches. */
  readonly peerSources: (root: string, commonGit: string) => Iterable<ObservedFiles>;
  /**
   * Asks for a walk, which reads the session's worktrees and those of every session sharing one with them. It starts
   * once the last walk that answered this session's asks has been over for the gap (`WORKTREE_WALK_GAP_MS`), whatever
   * walk another session had; one asked for while a walk runs starts as that walk ends, or once that gap is over, and
   * one asked for while a look in parts reads on takes part in its next part (`TextRoom`).
   */
  request(): void;
  /** The take queued work on a session's lane. `ahead` resolves when the last call ahead of it ends, even on failure. */
  queuedBehind(ahead: Promise<void>): void;
  /** Whether a walk the session asked for has yet to be taken. */
  pending(): boolean;
  /**
   * Starts at once a walk the session asked for that waits out its gap, and resolves once no walk it asked for is timed,
   * running, or still being taken.
   */
  settled(): Promise<void>;
  /**
   * Stops watching: no walk reads through the session or reaches it again. Once no session watches, it settles when
   * every Git the walk started has exited, so on Windows none holds a worktree after the last session ended.
   */
  close(): Promise<void>;
}

interface Watching {
  readonly watcher: WorktreeWatcher;
  /** Asked for a walk that has yet to begin. */
  requested: boolean;
  /** How many walks it asked for, and how many of those asks the walks it took answered. */
  asked: number;
  answered: number;
  /** When a walk may next begin for its asks, on `pacingNow`: the gap after the last walk that answered one (`WORKTREE_WALK_GAP_MS`). */
  nextWalkAt: number;
  /**
   * Taking walks, one after the other; those it has yet to take wait in `waiting`, the newest replacing an older one
   * that is no part of a look in parts (`Delivery.part`).
   */
  taking: Promise<void> | undefined;
  waiting: Delivery[];
  /**
   * Whether a part waited `TAKE_LIMIT_MS` for the walk it is taking. Until that take ends, no part waits for it, and each
   * newer walk replaces all that wait, parts too, so a session that stays stuck keeps two walks' texts at most from then
   * on. Its next take rereads each changed file whose text it lacks, as after any walk it missed.
   */
  stuck: boolean;
  /** Whether the last walk handed to it left files to the next for room (`partialRoots`). */
  leftForRoom: boolean;
  /** Its part in the walk it is taking now (`taking`): it takes that walk before any that begins meanwhile. */
  takingPart: WatcherWalk | undefined;
  /** Calls ahead of the take on a lane, if any. A take hands one share at a time, so it waits on only one lane. */
  ahead: Promise<void> | undefined;
  /** Counts time behind those calls while the next part waits for this session (`#taken`). */
  countWait: ((ahead: Promise<void>) => void) | undefined;
  /** The worktrees it watched as the last walk began. */
  worktrees: ReadonlySet<string>;
  closed: boolean;
}

/** A walk handed to a session to take (`Watching.waiting`). */
interface Delivery {
  readonly walk: WatcherWalk;
  readonly found: WorktreeWalk;
  readonly answers: number;
  /**
   * A part of a look in parts: its walk left files to the next for room, or read on after one that did. No later walk
   * holds its texts again, so a newer walk replaces it only for a session that is stuck (`#deliver`).
   */
  readonly part: boolean;
}

/** What the last read of a worktree found, kept to hand to sessions while nothing tells of a change there. */
interface Kept {
  readonly commonGit: string | undefined;
  readonly findings: Omit<WorktreeFindings, "texts" | "listed" | "byHead" | "inner" | "partial">;
  /** Whether the read left something to try again: a folder it could not list, a file it could not read, or files it left for room (`readAgain`). */
  readonly retry: boolean;
  /** The other worktrees and sessions' checkouts inside it that the read left out (`leftOut`), one per line. */
  readonly skipped: string;
  /** The look taken before the read; undefined for a worktree that was not watched, which every walk reads. */
  readonly look: WorktreeLook | undefined;
  /** When the read began (`Date.now()`). */
  readonly readAt: number;
  /** The files its index tracked though Git ignores them, as the read began (`gitTrackedIgnoredReader`). */
  readonly trackedIgnored: string | undefined;
}

/** What Git said of a worktree as a walk began: its `HEAD`, its index's unmerged entries and its force-added files. */
type CheckoutState = Pick<WorktreeFindings, "head" | "unmerged"> & Pick<Kept, "trackedIgnored">;

/** What a walk saw of a worktree before deciding whether to read it. */
type WorktreeState = CheckoutState & {
  readonly observedAt: number;
  readonly skipped: string;
  readonly look: WorktreeLook | undefined;
};

/** What a walk read once, before it decides on any worktree (`#read`), with the sessions it is for. */
interface WalkBegun {
  readonly checkouts: ReadonlyMap<string, CheckoutState>;
  /** For each worktree, what Git said of the checkouts inside it, but `passed` (`#readInner`). */
  readonly inner: ReadonlyMap<string, Omit<InnerCheckouts, "passed">>;
  readonly observedAt: number;
  /** The other worktrees and sessions' checkouts each read leaves out (`leftOut`). */
  readonly skip: ReadonlySet<string>;
  readonly files: WalkFiles;
  readonly walking: ReadonlyMap<Watching, WatcherWalk>;
  /** The worktrees whose checkouts' changed files the walk lists, each with when its earliest first seer opened (`firstSeenIn`). */
  readonly firstSeen: ReadonlyMap<string, number>;
  /** The walk's room for the text it keeps (`TextRoom`). */
  readonly room: TextRoom;
}

/**
 * Whether what no notice tells of moved since `kept` was read: the worktrees and sessions' checkouts inside it, what Git
 * says of it (`gitMovedSince`), or what its look saw.
 */
function movedSince(kept: Kept, state: WorktreeState): boolean {
  if (kept.skipped !== state.skipped || gitMovedSince(kept, state)) return true;
  return kept.look === undefined || state.look === undefined || lookMoved(kept.look, state.look);
}

/**
 * Whether `HEAD` moved, or the index changed what a read finds. Its readers hand back the same answer while the index
 * says the same, so a `git status` that rewrote the index to refresh its files' stat data moves nothing. Its unmerged
 * entries are a new map when a conflict began or ended; its force-added files are other text when a file Git ignores
 * became tracked, and a path the index tracks is never ignored, so a file the last read left out may count now. An index
 * that cannot be stamped is a new map each walk, and the worktree is read on every walk, as before notices.
 */
function gitMovedSince(kept: Kept, state: CheckoutState): boolean {
  return kept.findings.head !== state.head || kept.findings.unmerged !== state.unmerged || kept.trackedIgnored !== state.trackedIgnored;
}

const OBSERVED_FIELDS = ["language", "stamp", "digest", "readError", "errorOfFolder", "modifiedAt"] as const;

/** Whether two observations of a source say the same: a walk keeps the earlier, so sessions see no change. */
export function sameObservation(left: ObservedSource, right: ObservedSource): boolean {
  if (!OBSERVED_FIELDS.every(field => left[field] === right[field])) return false;
  // When a file was read is what tells a stamp from one written within the same clock tick; a file not read has none.
  return left.modifiedAt === undefined || left.observedAt === right.observedAt;
}

/** `source` without its text. */
function observed({ text: _text, deleted: _deleted, ...kept }: Source): ObservedSource {
  return kept;
}

/** The snapshot a walk's scan of a worktree makes: the last one when nothing changed, else one keeping each unchanged observation. */
function nextSnapshot(previous: WorktreeSnapshot | undefined, scan: WorktreeScanned): { snapshot: WorktreeSnapshot; texts: Map<string, string> } {
  const peers = scan.strings === undefined ? undefined : [...scan.strings.peers()];
  const sources = new Map<string, ObservedSource>();
  const texts = new Map<string, string>();
  for (const [path, source] of scan.sources) {
    if (source.text !== undefined) texts.set(path, source.text);
    const kept = keptObservation(previous?.sources.get(path), source, peers);
    sources.set(kept.path, kept);
  }
  return { snapshot: previous !== undefined && holdsAll(previous, sources) ? previous : { sources }, texts };
}

/** The earlier observation of a source when the walk found it the same, else the walk's own, without its text. */
function keptObservation(before: ObservedSource | undefined, source: Source, peers: readonly ObservedFiles[] | undefined): ObservedSource {
  if (before !== undefined && sameObservation(before, source)) return before;
  return peers === undefined ? observed(source) : shareObservation(source, before, peers);
}

/** Whether `snapshot` holds exactly these observations. */
function holdsAll(snapshot: WorktreeSnapshot, sources: ReadonlyMap<string, ObservedSource>): boolean {
  if (snapshot.sources.size !== sources.size) return false;
  for (const [path, source] of sources) if (snapshot.sources.get(path) !== source) return false;
  return true;
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/**
 * What every read of a walk leaves out: the worktrees it reads, which are read on their own, and the checkout of each
 * session taking part, which every other session watches. Each checkout of the repository is one or the other, so a
 * worktree around another reads the same whichever sessions take part: a session never sees a nested worktree's files
 * come and go from its snapshot as other sessions start and close.
 */
function leftOut(roots: ReadonlySet<string>, walks: Iterable<WatcherWalk>): Set<string> {
  const skip = new Set(roots);
  for (const walk of walks) if (walk.checkout !== undefined) skip.add(walk.checkout);
  return skip;
}

/** The innermost of `roots` that `path` lies inside; undefined when it lies in none. A worktree's read leaves out those inside it. */
function worktreeAround(roots: ReadonlySet<string>, path: string): string | undefined {
  let around: string | undefined;
  for (const root of roots) if (path.startsWith(`${root}${sep}`) && (around === undefined || root.length > around.length)) around = root;
  return around;
}

/** The folders of `skip` inside the worktree at `root`, one per line. */
function skippedIn(root: string, skip: ReadonlySet<string>): string {
  return [...skip].filter(folder => folder.startsWith(`${root}${sep}`)).sort().join("\n");
}

/**
 * Whether a read must be tried again: it gave up on a path it met (`SourceScan.gaveUp`: a folder it could not list, or a
 * path gone as it looked, which may have moved where it did not look), or a file's read failed (an error with no stamp).
 */
function retried(scan: SourceScan): boolean {
  if (scan.gaveUp === true) return true;
  for (const source of scan.sources.values()) if (source.readError !== undefined && source.stamp === undefined) return true;
  return false;
}

/** Whether the next walk reads a worktree again: the read left files for room (`SourceScan.partial`), or must be tried again (`retried`). */
function readAgain(scan: SourceScan): boolean {
  return scan.partial === true || retried(scan);
}

/** The worktrees a walk left files of to the next walk, for room (`WorktreeFindings.partial`). */
function partialRoots(walk: WorktreeWalk): Set<string> {
  if ("error" in walk) return new Set();
  return new Set([...walk.found].filter(([, findings]) => findings.partial === true).map(([root]) => root));
}

/** Remember a queue wait even if the walk has not left files for the next: a later part can find it still waiting. */
function queuedBehind(watching: Watching, ahead: Promise<void>): void {
  watching.ahead = ahead;
  watching.countWait?.(ahead);
  void ahead.then(() => { watching.ahead = undefined; });
}

/** What a walk's Git lists of a worktree's checkouts for a session's first sight of it (`WorktreeFindings`). */
type FirstSightListings = Pick<WorktreeFindings, "listed" | "byHead">;

/**
 * What Git lists as modified or untracked in each of `checkouts`, and in the worktree's own (`own`) which files hold
 * what `head` holds (`gitFirstSightListing`): `HEAD` is read for that checkout only.
 */
async function listChanged(own: OwnListing, checkouts: ReadonlySet<string>, head: string | undefined): Promise<FirstSightListings> {
  const listed = new Map<string, readonly string[] | undefined>();
  const byHead = new Map<string, HeadListing>();
  for (const checkout of checkouts) {
    const listing = await own.listingOf(checkout, head);
    listed.set(checkout, listing.changed);
    if (listing.byHead !== undefined) byHead.set(checkout, listing.byHead);
  }
  return { listed, byHead };
}

/**
 * The worktrees whose checkouts' changed files a walk lists (`WorktreeFindings.listed`): each one a session taking part
 * takes for the first time (`WatcherWalk.firstSight`), but where the walk that session is still taking shows it that
 * worktree first too. That walk listed it, and the session takes that walk before this one, which ends its first sight:
 * listing it again for each walk that began meanwhile started a Git process per worktree on every one of them. Should
 * that take not end it, the session lists the worktree itself as it takes this walk (`CodeRuleBridge`). Each maps to
 * the earliest a session seeing it first opened (`WatcherWalk.startedAt`): that session's first sight takes the most.
 */
function firstSeenIn(walking: ReadonlyMap<Watching, WatcherWalk>): Map<string, number> {
  const roots = new Map<string, number>();
  for (const [watching, walk] of walking) {
    for (const root of walk.firstSight) {
      if (watching.takingPart?.firstSight.has(root) !== true) roots.set(root, Math.min(roots.get(root) ?? Infinity, walk.startedAt));
    }
  }
  return roots;
}

/**
 * Whether `source` was stamped at or after `since`, when a session opened: a write that session may have made, which
 * its first sight of the source's worktree takes (`CodeRuleBridge.#firstSightPaths`). A source the walk did not read
 * has no stamp, and was not.
 */
export function stampedSince(source: Pick<ObservedSource, "modifiedAt">, since: number): boolean {
  return (source.modifiedAt ?? -Infinity) >= since;
}

/**
 * Whether the file at `absolute` still holds what a walk read as `source`, by the rule a walk keeps for its own reads
 * (`staleStamp` in `code-rule-bridge.ts`, Git's racy-index rule): it has the stamp the walk read, and the walk read a
 * stamp older than its own start (`ObservedSource.observedAt`). Both are read on the filesystem's clock, which stamps
 * files and advances in ticks, so a write since the walk began, even one in the tick the walk read the file in, has a
 * later stamp. Not where the file cannot be stamped now.
 */
async function readStill(absolute: string, source: ObservedSource): Promise<boolean> {
  const stamp = await lstat(absolute).then(fileStamp, () => undefined);
  return stamp === source.stamp && unwrittenSinceWalk(source);
}

/** Whether the walk read a stamp of `source` older than its own start (`ObservedSource.observedAt`): no write since it began. */
export function unwrittenSinceWalk(source: Pick<ObservedSource, "modifiedAt" | "observedAt">): boolean {
  return (source.modifiedAt ?? Infinity) < (source.observedAt ?? -Infinity);
}

/**
 * `listed` (`HeadListing`) without those of the files `stamped` (named relative to the worktree at `root`) that no
 * longer hold what the walk read (`readStill`). The walk reads a worktree's files before its Git lists them, so a file
 * the walk read and something then put back to `HEAD`'s text, as `git checkout -- <file>` or `git stash` do, is one Git
 * names as holding that text, though the walk read another. Checked once every listing has ended, which judged no
 * other text than the walk read in a file that still holds it.
 */
async function heldSinceRead(root: string, listed: HeadListing, stamped: ReadonlyArray<readonly [string, ObservedSource]>): Promise<HeadListing> {
  const atHead = new Set(listed.atHead);
  for (const [path, source] of stamped) if (!await readStill(join(root, path), source)) atHead.delete(path);
  return { notAtHead: listed.notAtHead, atHead };
}

/**
 * `WorktreeFindings.listed` and `byHead` of the worktree at `root` whose `HEAD` the walk read as `head` and whose
 * snapshot holds `sources`: listed when the walk shows a session it first (`firstSeen`), and `byHead` asked only where
 * that first sight takes a file for Git to judge: one stamped since the earliest session seeing it first opened
 * (`stampedSince`). Any other is its baseline, and a `.gitignore` it takes for its rules is no change unless stamped
 * since. A session that opens beside worktrees Git added before it takes none of their files, and the index's three
 * listings cost each of them, one worktree after another: on Windows 11, beside 104 worktrees, the walk that first
 * showed a new session the worktrees took 26 to 78 s. Of the files stamped since, `byHead` names as holding `HEAD`'s
 * text only those that still hold what the walk read (`OwnListing.held`); only the worktree's own checkout has one.
 */
async function listedFor(
  { own, head, sources }: { readonly own: OwnListing; readonly head: string | undefined; readonly sources: ReadonlyMap<string, ObservedSource> },
  firstSeen: ReadonlyMap<string, number>,
  checkouts: ReadonlySet<string>,
): Promise<FirstSightListings> {
  const since = firstSeen.get(own.root);
  if (since === undefined) return { listed: new Map(), byHead: new Map() };
  const stamped = [...sources].filter(([, source]) => stampedSince(source, since));
  const { listed, byHead } = await listChanged(own, checkouts, stamped.length > 0 ? head : undefined);
  const ownByHead = byHead.get(own.root);
  return { listed, byHead: ownByHead === undefined ? byHead : new Map([[own.root, await own.held(ownByHead, stamped)]]) };
}

/**
 * `listed` without those of the files `stamped` the walk read with a write since it began (`unwrittenSinceWalk`). Git
 * listed the checkout before the walk read any of them (`OwnListing.ask`), so a file with no write since the walk began
 * held then what the walk read, and Git judged that text.
 */
function unwrittenBeforeListing(listed: HeadListing, stamped: ReadonlyArray<readonly [string, ObservedSource]>): HeadListing {
  const atHead = new Set(listed.atHead);
  for (const [path, source] of stamped) if (!unwrittenSinceWalk(source)) atHead.delete(path);
  return { notAtHead: listed.notAtHead, atHead };
}

/**
 * The listings of the checkouts of the worktree at `root` (`gitFirstSightListing`), its own asked once: before the read
 * takes the bytes of its first file stamped since a session seeing it first opened, where the read may leave texts
 * (`firstListing`), else after the read, as `listedFor` asks it.
 */
class OwnListing {
  readonly root: string;
  readonly #git: GitReads;
  #asked: Promise<FirstSightListing> | undefined;

  constructor(git: GitReads, root: string) {
    this.#git = git;
    this.root = root;
  }

  /** The listing of `checkout`: of the worktree's own against `head`, unless the read asked it, else against none. */
  async listingOf(checkout: string, head: string | undefined): Promise<FirstSightListing> {
    if (checkout !== this.root) return await this.#list(checkout, undefined);
    return await (this.#asked ?? this.#list(checkout, head));
  }

  /** Asks the worktree's own listing against `head` as the read goes, once. */
  async ask(head: string): Promise<FirstSightListing> {
    return await (this.#asked ??= this.#list(this.root, head));
  }

  /**
   * `listed` without the files `stamped` whose text Git may not have judged as the walk read it: once the read asked the
   * listing, those it read with a write since the walk began (`unwrittenBeforeListing`); else those that no longer hold
   * what it read (`heldSinceRead`).
   */
  async held(listed: HeadListing, stamped: ReadonlyArray<readonly [string, ObservedSource]>): Promise<HeadListing> {
    return this.#asked === undefined ? await heldSinceRead(this.root, listed, stamped) : unwrittenBeforeListing(listed, stamped);
  }

  #list(checkout: string, head: string | undefined): Promise<FirstSightListing> {
    return this.#git.run(signal => gitFirstSightListing(checkout, head, { signal }));
  }
}

/**
 * The listing a read of the worktree of `own` asks for the first sights of `watchers` (`WorktreeScan.firstListing`), as
 * Git answers it against `head`: of the files it names as holding `HEAD`'s text, the read leaves the text of each that
 * no watcher's first sight takes whatever Git says (`WatcherWalk.firstSightTakes`), asked once Git answered.
 */
function firstListing(own: OwnListing, { head, since, watchers }: { readonly head: string; readonly since: number; readonly watchers: readonly WatcherWalk[] }): FirstListing {
  let atHead: ReadonlySet<string> | undefined;
  let takes: ReadonlyArray<(path: string) => boolean> = [];
  let asked: Promise<void> | undefined;
  const ask = async (): Promise<void> => {
    const { byHead } = await own.ask(head);
    takes = watchers.map(walk => walk.firstSightTakes?.(own.root) ?? (() => true));
    atHead = byHead?.atHead;
  };
  return { since, ask: async () => await (asked ??= ask()), leaves: path => atHead?.has(path) === true && !takes.some(taken => taken(path)) };
}

/**
 * The walks of a repository's other worktrees for every session that watches them: one per repository, shared by the
 * runtimes of an engine service (`RepositoryWorktreeWalks`), or one per session where nothing shares it. Each walk reads
 * each worktree that may have changed once, through one session watching it, and hands what it found, and what it
 * found last of the others, to every session watching them; it keeps the last findings of each worktree some session
 * watches, and drops them, and stops watching it, once none does.
 */
export class WorktreeWalks {
  readonly #gapMs: number;
  readonly #fullWalkMs: number;
  readonly #notices: WorktreeNotices;
  readonly #looks: WorktreeLooks;
  /** The most text one walk keeps at once (`WALK_TEXT_BYTES`). */
  readonly #textBytes: number;
  /** The time each session's take may spend queued before the next part reads on (`TAKE_WAIT_MS`). */
  readonly #takeWaitMs: number;
  /** The time each session's take may last in all before the next part reads on (`TAKE_LIMIT_MS`). */
  readonly #takeLimitMs: number;
  /** Every session watching, in the order they started: a worktree is read through the first that watches it. */
  readonly #watching: Watching[] = [];
  readonly #kept = new Map<string, Kept>();
  readonly #readPeers = this.#peerSources.bind(this);
  /** Worktrees a walk began to read and has not kept findings of: the next walk reads them whatever the notices say. */
  readonly #owed = new Set<string>();
  /**
   * The refusals each worktree's reads withdrew (`WorktreeScan.withdrawn`), by its path, dropped with what was kept of it
   * (`#forget`). A read begun while a session watched it can put back an empty set as the session closes, which no read
   * through a closed session fills (`WatcherWalk.scan`), until the next walk or close drops it.
   */
  readonly #withdrawn = new Map<string, Set<string>>();
  /**
   * Every Git the walks start, stopped once no session watches: a walk is never waited for, and on Windows a Git it left
   * running would hold a worktree after the last session ended. A new one serves the next session.
   */
  #git = new GitReads();
  /** The walk running or timed; undefined while no session asks for one. */
  #walk: Promise<void> | undefined;
  /** Starts the timed walk now, to answer an ask whose gap is over; undefined while no walk is timed. */
  #wake: (() => void) | undefined;
  /** Times the walk that reads the worktree whose last read is next due (`WORKTREE_FULL_WALK_MS`). */
  #reread: NodeJS.Timeout | undefined;
  /** Takes the notices every `WORKTREE_NOTICE_MS` while a session watches and a worktree is watched. */
  #pump: NodeJS.Timeout | undefined;
  /** Whether a walk is reading: it takes the notices itself, and asks for the walk they call for as it ends. */
  #walking = false;
  /** The last read of a take handed out, which the next one waits for (`#inTurn`). */
  #reads: Promise<void> = Promise.resolve();
  readonly #onWatching: ((watching: boolean) => void) | undefined;
  readonly #sessionWatch: (() => TreeWatch | undefined) | undefined;

  /**
   * `notices`: none by default, so every worktree is read on every walk; `RepositoryWorktreeWalks` gives each walk the
   * engine's. `looks`: what each walk looks at in a watched worktree (`WorktreeLooks`). `onWatching`: told `true` as a
   * first session starts watching, and `false` as the last stops. `sessionWatch`: a watch of a session folder through
   * the engine watch the notices come from, none by default (`sessionWatch()`). `textBytes`: the most text one walk keeps
   * at once, `WALK_TEXT_BYTES` by default. `takeWaitMs`: how long the next part waits for each session's take behind
   * other calls, `TAKE_WAIT_MS` by default. `takeLimitMs`: how long it waits for the take in all, `TAKE_LIMIT_MS` by
   * default.
   */
  constructor(options: {
    gapMs?: number;
    fullWalkMs?: number;
    notices?: WorktreeNotices;
    looks?: WorktreeLooks;
    onWatching?: (watching: boolean) => void;
    sessionWatch?: () => TreeWatch | undefined;
    textBytes?: number;
    takeWaitMs?: number;
    takeLimitMs?: number;
  } = {}) {
    this.#gapMs = options.gapMs ?? WORKTREE_WALK_GAP_MS;
    this.#fullWalkMs = options.fullWalkMs ?? WORKTREE_FULL_WALK_MS;
    this.#notices = options.notices ?? new WorktreeNotices();
    this.#looks = options.looks ?? new WorktreeLooks();
    this.#textBytes = options.textBytes ?? WALK_TEXT_BYTES;
    this.#takeWaitMs = options.takeWaitMs ?? TAKE_WAIT_MS;
    this.#takeLimitMs = options.takeLimitMs ?? TAKE_LIMIT_MS;
    this.#onWatching = options.onWatching;
    this.#sessionWatch = options.sessionWatch;
  }

  /** A watch of a session folder through the engine watch these walks take their notices from; undefined without one. */
  sessionWatch(): TreeWatch | undefined {
    return this.#sessionWatch?.();
  }

  watch(watcher: WorktreeWatcher): WorktreeWatch {
    const watching: Watching = {
      watcher, requested: false, asked: 0, answered: 0, nextWalkAt: 0, taking: undefined, waiting: [], stuck: false, leftForRoom: false,
      takingPart: undefined, ahead: undefined, countWait: undefined, worktrees: new Set(), closed: false,
    };
    this.#watching.push(watching);
    if (this.#watching.length === 1) this.#onWatching?.(true);
    return {
      peerSources: this.#readPeers,
      forgetIndexes: roots => this.#looks.forgetIndexes(roots),
      request: () => this.#request(watching),
      queuedBehind: ahead => queuedBehind(watching, ahead),
      pending: () => !watching.closed && watching.answered < watching.asked,
      settled: () => this.#settled(watching),
      close: () => this.#unwatch(watching),
    };
  }

  /** How many observations the snapshots hold, over every worktree a session watches. */
  observations(): number {
    let count = 0;
    for (const { findings } of this.#kept.values()) count += findings.snapshot.sources.size;
    return count;
  }

  /** Resolves once no walk is timed or running, whichever sessions it was for. */
  async idle(): Promise<void> {
    while (this.#walk !== undefined) await this.#walk.catch(() => undefined);
  }

  #request(watching: Watching): void {
    if (watching.closed) return;
    watching.requested = true;
    watching.asked += 1;
    this.#schedule();
  }

  /**
   * Times the next walk for the session asking whose gap ends first, or starts the timed one now when an ask's gap is
   * already over. A walk running is never joined: an ask made meanwhile is the next walk's.
   */
  #schedule(): void {
    const due = this.#dueAt();
    if (this.#walk !== undefined) {
      if (due !== undefined && due <= pacingNow()) this.#wake?.();
      return;
    }
    if (due === undefined) return;
    this.#walk = this.#walkWhenDue().finally(() => {
      this.#walk = undefined;
      this.#schedule();
    });
  }

  /** When the next walk may begin: the earliest a session asking for one may have it; undefined while none asks. */
  #dueAt(): number | undefined {
    let due: number | undefined;
    for (const watching of this.#watching) if (watching.requested) due = Math.min(due ?? Infinity, watching.nextWalkAt);
    return due;
  }

  /**
   * Waits until a session asking for a walk may have one, then walks, or looks in parts (`#look`); returns without one
   * once none is left asking. The walk starts when its timer fires, as timed: only a wake before it (an ask already due,
   * a session gone) times it again. However it ends, the reread and the notices are timed again.
   */
  async #walkWhenDue(): Promise<void> {
    try {
      for (let due = this.#dueAt(); due !== undefined && due > pacingNow(); due = this.#dueAt()) {
        if (!(await this.#sleep(due - pacingNow()))) break;
      }
      if (this.#dueAt() === undefined) return;
      const startedAt = pacingNow();
      const askers = new Set<Watching>();
      this.#walking = true;
      try {
        await this.#look(askers);
      } finally {
        this.#walking = false;
        const end = pacingNow();
        for (const watching of askers) watching.nextWalkAt = end + Math.max(this.#gapMs, end - startedAt);
        this.#askNoticed();
      }
    } finally {
      this.#armReread();
      this.#armPump();
    }
  }

  /**
   * Times a walk for when the oldest read kept of a watched worktree is `WORKTREE_FULL_WALK_MS` old, so the reread
   * comes though every session watching that worktree is idle. Walks that read every worktree (no period), and
   * worktrees no notice tells of, which every walk reads, need no timer.
   */
  #armReread(): void {
    clearTimeout(this.#reread);
    this.#reread = undefined;
    const trusted = this.#trusted();
    if (this.#fullWalkMs <= 0 || trusted.length === 0) return;
    const oldest = Math.min(...trusted.map(([, kept]) => kept.readAt));
    this.#reread = setTimeout(() => this.#rereadDue(), Math.max(0, oldest + this.#fullWalkMs - Date.now()));
    this.#reread.unref?.();
  }

  /** Each worktree kept whose read was taken while it was watched, so walks read it again only as notices say. */
  #trusted(): Array<[string, Kept]> {
    return [...this.#kept].filter(([, kept]) => kept.look !== undefined);
  }

  /** Has each session watching a worktree whose read is due take part in a walk, which it did not ask for. */
  #rereadDue(): void {
    this.#reread = undefined;
    const due = new Set(this.#trusted().filter(([, kept]) => this.#due(kept)).map(([root]) => root));
    for (const watching of this.#watching) if ([...watching.worktrees].some(root => due.has(root))) watching.requested = true;
    // The walk, or the one running, times the next reread as it ends.
    this.#schedule();
    // Fired before any read was due (a timer may fire a little early): time it again.
    if (this.#walk === undefined) this.#armReread();
  }

  #due(kept: Kept): boolean {
    return Date.now() - kept.readAt >= this.#fullWalkMs;
  }

  /** Takes the notices every `WORKTREE_NOTICE_MS` while a session watches and a worktree is watched, and stops once not. */
  #armPump(): void {
    const pumping = this.#watching.length > 0 && this.#notices.watchingAny();
    if (pumping && this.#pump === undefined) {
      this.#pump = setInterval(() => {
        this.#notices.collect();
        // A walk reading asks for what its notices call for as it ends.
        if (!this.#walking) this.#askNoticed();
        this.#armPump();
      }, WORKTREE_NOTICE_MS);
      this.#pump.unref?.();
    } else if (!pumping && this.#pump !== undefined) {
      clearInterval(this.#pump);
      this.#pump = undefined;
    }
  }

  /**
   * Has each session watching a worktree a notice counted in since its last read began take part in a walk, which it
   * did not ask for: the change reaches every session watching it, once each is past its gap.
   */
  #askNoticed(): void {
    const noticed = this.#notices.noticed();
    if (noticed.size === 0) return;
    for (const watching of this.#watching) if ([...watching.worktrees].some(root => noticed.has(root))) watching.requested = true;
    this.#schedule();
  }

  /** Waits `ms`, or until `#wake` is called; resolves whether it was woken first. */
  #sleep(ms: number): Promise<boolean> {
    return new Promise(done => {
      const timer = setTimeout(() => {
        this.#wake = undefined;
        done(false);
      }, ms);
      timer.unref?.();
      this.#wake = () => {
        clearTimeout(timer);
        this.#wake = undefined;
        done(true);
      };
    });
  }

  async #settled(watching: Watching): Promise<void> {
    while (!watching.closed && (watching.answered < watching.asked || watching.taking !== undefined)) {
      this.#walkNowFor(watching);
      await this.#walk?.catch(() => undefined);
      await watching.taking;
    }
  }

  /**
   * Starts now the walk `watching` asks for and its gap still holds back: the gap is the only wait of a timed walk, and
   * what settles a session waits for is what that walk finds, not the pacing. One running is not joined.
   */
  #walkNowFor(watching: Watching): void {
    if (!watching.requested) return;
    watching.nextWalkAt = Math.min(watching.nextWalkAt, pacingNow());
    this.#schedule();
  }

  async #unwatch(watching: Watching): Promise<void> {
    if (watching.closed) return;
    watching.closed = true;
    watching.requested = false;
    watching.waiting = [];
    this.#watching.splice(this.#watching.indexOf(watching), 1);
    this.#forget(this.#watching.map(other => other.worktrees));
    // A walk timed for its ask alone is called off; one timed for another session's waits on.
    this.#wake?.();
    if (this.#watching.length > 0) return;
    clearTimeout(this.#reread);
    this.#reread = undefined;
    this.#armPump();
    this.#onWatching?.(false);
    const git = this.#git;
    this.#git = new GitReads();
    await git.stop();
  }

  /** Drops what was kept of each worktree no session watches, and stops watching it. */
  #forget(watched: ReadonlyArray<ReadonlySet<string>>): void {
    const roots = new Set(watched.flatMap(worktrees => [...worktrees]));
    for (const held of [this.#kept, this.#owed, this.#withdrawn]) for (const root of held.keys()) if (!roots.has(root)) held.delete(root);
    this.#notices.retain(roots);
    this.#looks.retain(roots);
  }

  /**
   * One look: a walk, then each walk that reads on after one that left files to the next for room (`#readOnOnceTaken`),
   * with no gap between them. Its parts read each file once, as one walk with room for all would, so the gap after the
   * look counts them as one walk (`#walkWhenDue`). Adds the sessions that asked for any of them to `askers`.
   */
  async #look(askers: Set<Watching>): Promise<void> {
    let readOn: boolean;
    do readOn = await this.#walkOnce(askers);
    while (readOn);
  }

  /**
   * One walk, for every session asking and every session sharing a worktree with one; adds the sessions that asked to
   * `askers`. Whether the next walk reads on at once (`#readOnOnceTaken`).
   */
  async #walkOnce(askers: Set<Watching>): Promise<boolean> {
    // A request during checkout lookup belongs to the next walk, as one during a scan does.
    const requested = new Set(this.#watching.filter(watching => watching.requested));
    const answers = new Map(this.#watching.map(watching => [watching, watching.asked]));
    const preparing = [...answers.keys()].map(watching => preparation(watching.watcher)).filter(work => work !== undefined);
    if (preparing.length > 0) await Promise.all(preparing);
    const starts = this.#start(answers);
    this.#forget([...starts.values()].map(walk => walk.worktrees));
    for (const watching of [...starts.keys()].filter(started => requested.has(started))) askers.add(watching);
    const walking = this.#walkers(starts, requested);
    if (walking.size === 0) return false;
    const found = await this.#read(walking);
    const partial = partialRoots(found);
    for (const [watching, walk] of walking) this.#deliver(watching, { walk, found, answers: answers.get(watching)! }, partial.size > 0);
    return await this.#readOnOnceTaken(partial, walking);
  }

  /**
   * After a walk that left files of the worktrees `partial` to the next for room (`TextRoom`): asks the next walk for
   * every session watching one of them. Wait for each session this walk was for to let go of its texts, up to the
   * limit on time queued behind other calls (`#taken`). Whether the next walk reads on (`#look`): one
   * that finds no session asking, each having closed meanwhile, reads nothing and ends the look.
   */
  async #readOnOnceTaken(partial: ReadonlySet<string>, walking: ReadonlyMap<Watching, WatcherWalk>): Promise<boolean> {
    if (partial.size === 0) return false;
    for (const watching of this.#watching) if ([...watching.worktrees].some(root => partial.has(root))) this.#request(watching);
    await Promise.all([...walking.keys()].map(async watching => await this.#taken(watching)));
    return true;
  }

  /**
   * Wait out the take's own work, up to `TAKE_LIMIT_MS`. Only time queued behind another caller counts against this
   * part's shorter wait, across all the shares the take hands out. If a hook still holds the lane, read on and leave the
   * session its parts in order (`#deliver`). A walk still being taken after the whole limit is stuck, and is not waited
   * for again. A take that returns without reading, as a session closes, ends the wait at once.
   */
  async #taken(watching: Watching): Promise<void> {
    const { taking, takingPart, ahead } = watching;
    if (taking === undefined || watching.stuck) return;
    const expired = Promise.withResolvers<void>();
    const limit = setTimeout(() => {
      watching.stuck = watching.takingPart === takingPart;
      expired.resolve();
    }, this.#takeLimitMs);
    limit.unref?.();
    let left = this.#takeWaitMs;
    watching.countWait = previous => {
      const start = pacingNow();
      const timer = setTimeout(expired.resolve, Math.ceil(left));
      timer.unref?.();
      void previous.then(() => {
        clearTimeout(timer);
        left -= pacingNow() - start;
        if (left <= 0) expired.resolve();
      });
    };
    if (ahead !== undefined) watching.countWait(ahead);
    await Promise.race([taking, expired.promise]);
    clearTimeout(limit);
    watching.countWait = undefined;
  }

  /** Each open session's part in the walk beginning now; one that cannot say has its request dropped. */
  #start(answers: ReadonlyMap<Watching, number>): Map<Watching, WatcherWalk> {
    const starts = new Map<Watching, WatcherWalk>();
    for (const [watching, answered] of answers) {
      if (watching.closed) continue;
      let walk: WatcherWalk | undefined;
      try {
        walk = watching.watcher.start();
      } catch {
        walk = undefined;
      }
      if (watching.asked === answered) watching.requested = false;
      if (walk === undefined) watching.answered = answered;
      else {
        watching.worktrees = walk.worktrees;
        starts.set(watching, walk);
      }
    }
    return starts;
  }

  /**
   * The sessions this walk is for: each that asked for one, and each that watches a worktree one of them does, which
   * takes it too, so no session holds an older snapshot of a worktree than the walk has made. Each takes every
   * worktree it watches.
   */
  #walkers(starts: ReadonlyMap<Watching, WatcherWalk>, requested: ReadonlySet<Watching>): Map<Watching, WatcherWalk> {
    const asked = new Set<string>();
    for (const [watching, walk] of starts) if (requested.has(watching)) for (const root of walk.worktrees) asked.add(root);
    return new Map([...starts].filter(([watching, walk]) => requested.has(watching) || [...walk.worktrees].some(root => asked.has(root))));
  }

  /**
   * Reads each worktree the walk's sessions watch that may have changed, and hands on what was kept of each other. What
   * a read found is kept only of a worktree some session still watches: one whose sessions all closed meanwhile is not
   * held for nobody.
   */
  async #read(walking: ReadonlyMap<Watching, WatcherWalk>): Promise<WorktreeWalk> {
    const roots = new Set([...walking.values()].flatMap(walk => [...walk.worktrees]));
    // As the sessions named their first sights: against the walks they were taking as this one began.
    const firstSeen = firstSeenIn(walking);
    try {
      // Read before the walk, so a move or conflict the walk only partly saw is still one to the next.
      const checkouts = await this.#readCheckouts(roots);
      const inner = await this.#readInner(roots, walking);
      const observedAt = await [...walking.keys()][0]!.watcher.clock();
      const skip = leftOut(roots, walking.values());
      // Every notice the system queued before the walk began counts in it.
      this.#notices.collect();
      const begun: WalkBegun = { checkouts, inner, observedAt, skip, files: this.#looks.begin(), walking, firstSeen, room: new TextRoom(this.#textBytes) };
      const found = new Map<string, WorktreeFindings>();
      for (const root of roots) {
        // Every session watching it closed meanwhile: watching it now would hold it for nobody.
        if (!this.#watched(root)) continue;
        const findings = await this.#find(root, begun);
        if (findings !== undefined) found.set(root, findings);
      }
      return { found, observedAt };
    } catch (error) {
      return { error: errorMessage(error) };
    }
  }

  /**
   * What the walk finds of `root`: what was kept of it while no notice and nothing a notice cannot tell of says it may
   * have changed (`#mustRead`), else what a read of it finds now.
   */
  async #find(root: string, begun: WalkBegun): Promise<WorktreeFindings | undefined> {
    const kept = this.#kept.get(root);
    // Asked first, of every worktree: it starts the watch before a first read.
    const noticed = await this.#notices.changed(root);
    const look = await this.#lookAt(root, begun.files, kept);
    const state: WorktreeState = { ...begun.checkouts.get(root)!, observedAt: begun.observedAt, skipped: skippedIn(root, begun.skip), look };
    const findings = kept !== undefined && !noticed && !this.#mustRead(root, kept, state)
      ? await this.#keptFindings(root, kept, begun.firstSeen)
      : await this.#readAndKeep(root, begun, state);
    return findings === undefined ? undefined : { ...findings, inner: await this.#innerFound(root, findings.checkouts, begun.inner.get(root)!) };
  }

  /**
   * What Git says of the checkouts inside each of `roots` as the walk begins: the unmerged entries of each one its last
   * read passed or a session holds anything of, which cost a `stat` while its index file is as it was, and the `HEAD` of
   * each a session asks for (`WatcherWalk.heads`), which costs a Git process only once a file Git reads it from changed
   * (`readGitHead`). Those a session holds are read even when
   * nothing of their worktree was kept (a walk none of its sessions took part in dropped it), or the session would
   * take the walk against entries and a `HEAD` older than it. A checkout whose entries Git could not list is left out,
   * so the last entries a session took stay its snapshot.
   */
  async #readInner(roots: ReadonlySet<string>, walking: ReadonlyMap<Watching, WatcherWalk>): Promise<Map<string, Omit<InnerCheckouts, "passed">>> {
    const asked = new Set([...walking.values()].flatMap(walk => [...walk.heads]));
    const held = new Map<string, Set<string>>();
    for (const checkout of new Set([...walking.values()].flatMap(walk => [...walk.heads, ...walk.unmerged]))) {
      const root = roots.has(checkout) ? undefined : worktreeAround(roots, checkout);
      if (root !== undefined) held.set(root, (held.get(root) ?? new Set()).add(checkout));
    }
    const inner = new Map<string, Omit<InnerCheckouts, "passed">>();
    const git = this.#git;
    for (const root of roots) {
      const checkouts = new Set([...this.#kept.get(root)?.findings.checkouts ?? [], ...held.get(root) ?? []]);
      checkouts.delete(root);
      inner.set(root, await this.#readCheckoutsInside(git, checkouts, asked));
    }
    return inner;
  }

  /**
   * `#readInner` for one worktree's `checkouts`: the `HEAD` of each one in `asked`, read through the daemon's one HEAD
   * reader like every other walk's, and the unmerged entries of each. One whose `HEAD` names no commit is left out.
   */
  async #readCheckoutsInside(git: GitReads, checkouts: ReadonlySet<string>, asked: ReadonlySet<string>): Promise<Omit<InnerCheckouts, "passed">> {
    const heads = new Map<string, string>();
    const unmerged = new Map<string, ReadonlyMap<string, string>>();
    for (const checkout of checkouts) {
      if (asked.has(checkout)) {
        const head = await git.run(signal => readGitHead(checkout, { signal }));
        if (head === undefined) continue;
        heads.set(checkout, head);
      }
      const entries = await git.run(signal => this.#looks.readUnmerged(checkout, { signal }));
      if (entries !== undefined) unmerged.set(checkout, entries);
    }
    return { heads, unmerged };
  }

  /** `before`, with the unmerged entries now of each checkout inside `root` that `before` had none of: a read passed it first. */
  async #innerFound(root: string, checkouts: ReadonlySet<string>, before: Omit<InnerCheckouts, "passed">): Promise<InnerCheckouts> {
    const passed = new Map<string, ReadonlyMap<string, string>>();
    for (const checkout of checkouts) {
      if (checkout === root || before.unmerged.has(checkout)) continue;
      const entries = await this.#git.run(signal => this.#looks.readUnmerged(checkout, { signal }));
      if (entries !== undefined) passed.set(checkout, entries);
    }
    return { ...before, passed };
  }

  /** The look at a watched `root`; a worktree no notice can tell of is read on every walk: nothing it would look at decides that. */
  async #lookAt(root: string, files: WalkFiles, kept: Kept | undefined): Promise<WorktreeLook | undefined> {
    return this.#notices.watching(root) ? await this.#looks.look(this.#git, files, root, kept?.findings.checkouts ?? []) : undefined;
  }

  /**
   * Whether `root` is read though no notice named it: its last read did not finish, left something to try again or is
   * `WORKTREE_FULL_WALK_MS` old, or what no notice tells of moved (`movedSince`).
   */
  #mustRead(root: string, kept: Kept, state: WorktreeState): boolean {
    return this.#owed.has(root) || kept.retry || this.#due(kept) || movedSince(kept, state);
  }

  /** Reads `root` and keeps what the read found while a session watches it; undefined when no session could read it. */
  async #readAndKeep(root: string, begun: WalkBegun, state: WorktreeState): Promise<Omit<WorktreeFindings, "inner"> | undefined> {
    this.#owed.add(root);
    this.#notices.reading(root);
    const readAt = Date.now();
    const previous = this.#kept.get(root)?.findings.snapshot;
    const result = await this.#readWorktree(root, begun, state);
    if (result === undefined) return undefined;
    const { scan, listings } = result;
    // No await between taking strings from other holders and publishing this snapshot for them to use.
    const { snapshot, texts } = nextSnapshot(previous, scan);
    tellRead(previous, snapshot);
    const findings = {
      snapshot, head: state.head, unmerged: state.unmerged, checkouts: scan.checkouts,
      failedRoots: scan.failedRoots, leftOut: scan.seen.leftOut, errors: scan.errors, unread: scan.unread,
    };
    if (this.#watched(root)) {
      this.#kept.set(root, {
        commonGit: scan.strings?.commonGit, findings, retry: readAgain(scan), skipped: state.skipped, look: state.look, readAt, trackedIgnored: state.trackedIgnored,
      });
      this.#owed.delete(root);
    }
    return { ...findings, texts, partial: scan.partial, ...listings };
  }

  /** Observations still held for other linked checkouts of the same repository. */
  *#peerSources(root: string, commonGit: string): Iterable<ObservedFiles> {
    for (const [other, kept] of this.#kept) {
      if (other !== root && kept.commonGit === commonGit) yield kept.findings.snapshot.sources;
    }
  }

  /** What a walk hands on of a worktree it did not read: what was kept, no text, and Git's listing for a session's first sight. */
  async #keptFindings(root: string, kept: Kept, firstSeen: ReadonlyMap<string, number>): Promise<Omit<WorktreeFindings, "inner">> {
    const { head, snapshot, checkouts } = kept.findings;
    const listings = await listedFor({ own: new OwnListing(this.#git, root), head, sources: snapshot.sources }, firstSeen, checkouts);
    return { ...kept.findings, texts: new Map(), ...listings };
  }

  /** Whether an open session watched `root` as the last walk began. */
  #watched(root: string): boolean {
    return this.#watching.some(watching => watching.worktrees.has(root));
  }

  async #readCheckouts(roots: ReadonlySet<string>): Promise<Map<string, CheckoutState>> {
    const checkouts = new Map<string, CheckoutState>();
    const git = this.#git;
    for (const root of roots) {
      const head = await git.run(signal => readGitHead(root, { signal }));
      if (head === undefined) {
        checkouts.set(root, { head, unmerged: undefined, trackedIgnored: undefined });
        continue;
      }
      const unmerged = await git.run(signal => this.#looks.readUnmerged(root, { signal }));
      const trackedIgnored = await git.run(signal => this.#looks.readTrackedIgnored(root, { signal }));
      checkouts.set(root, { head, unmerged, trackedIgnored });
    }
    return checkouts;
  }

  /** One worktree, read through the first session watching it that stays open while it reads. */
  async #readWorktree(
    root: string,
    begun: WalkBegun,
    read: Pick<WorktreeFindings, "head" | "unmerged"> & { readonly observedAt: number },
  ): Promise<{ readonly listings: FirstSightListings; readonly scan: WorktreeScanned } | undefined> {
    const watchers = [...begun.walking.values()].filter(walk => walk.worktrees.has(root));
    const own = new OwnListing(this.#git, root);
    const request: WorktreeScan = {
      root,
      ...this.#lastRead(root),
      held: path => watchers.every(walk => walk.holdsRefusal(root, path)),
      withdrawn: this.#withdrawnIn(root),
      startedAt: Math.min(...watchers.map(walk => walk.startedAt)),
      observedAt: read.observedAt,
      skip: begun.skip,
      firstListing: this.#firstListing(own, begun, read.head, watchers),
      textRoom: begun.room,
    };
    for (const walk of watchers) {
      const scan = await walk.scan(request);
      if (scan === undefined) continue;
      this.#notices.read(root, scan.seen);
      const listings = await listedFor({ own, head: read.head, sources: scan.sources }, begun.firstSeen, scan.checkouts);
      return { listings, scan };
    }
    return undefined;
  }

  /**
   * The listing a read of the worktree of `own` asks for the sessions it shows the worktree first (`firstListing`): only
   * where the walk shows some the worktree first (`WalkBegun.firstSeen`), knows its `HEAD`, and never read it, so every
   * session watching it takes it by its first sight. Every file of a worktree Git added since a session opened is stamped
   * since: a read that kept each text until a listing made after it would hold the whole worktree's text at once.
   */
  #firstListing(own: OwnListing, begun: WalkBegun, head: string | undefined, watchers: readonly WatcherWalk[]): FirstListing | undefined {
    const since = begun.firstSeen.get(own.root);
    if (since === undefined || head === undefined || this.#kept.has(own.root)) return undefined;
    return firstListing(own, { head, since, watchers });
  }

  /** The refusals the reads of `root` withdrew (`WorktreeScan.withdrawn`): an empty set before its first read. */
  #withdrawnIn(root: string): Set<string> {
    const withdrawn = this.#withdrawn.get(root) ?? new Set<string>();
    this.#withdrawn.set(root, withdrawn);
    return withdrawn;
  }

  /** What a read of `root` asks with of what the last read kept (`WorktreeScan`): nothing for a first read. */
  #lastRead(root: string): Pick<WorktreeScan, "previous" | "captureChanges" | "baselineRoots"> {
    const kept = this.#kept.get(root)?.findings;
    if (kept === undefined) return { previous: new Map(), captureChanges: false, baselineRoots: new Set() };
    return { previous: kept.snapshot.sources, captureChanges: true, baselineRoots: kept.failedRoots };
  }

  /** Hands `watching` a walk to take; `partial` when the walk left files to the next for room (`partialRoots`). */
  #deliver(watching: Watching, delivery: Omit<Delivery, "part">, partial: boolean): void {
    if (watching.closed) return;
    // A session still taking an earlier walk takes only the newest after it: what changed since its snapshot is all
    // there, but for the texts of each part of a look in parts, which no later walk reads again. A stuck session gives
    // those up too, and rereads them (`Watching.stuck`).
    if (watching.stuck) watching.waiting.length = 0;
    else if (watching.waiting.at(-1)?.part === false) watching.waiting.pop();
    watching.waiting.push({ ...delivery, part: partial || watching.leftForRoom });
    watching.leftForRoom = partial;
    watching.taking ??= this.#takeAll(watching);
  }

  async #takeAll(watching: Watching): Promise<void> {
    try {
      for (let next = watching.waiting.shift(); next !== undefined && !watching.closed; next = watching.waiting.shift()) {
        watching.takingPart = next.walk;
        await next.walk.take(next.found, read => this.#inTurn(read)).catch(() => undefined);
        watching.stuck = false;
        watching.answered = Math.max(watching.answered, next.answers);
      }
    } finally {
      watching.taking = undefined;
      watching.takingPart = undefined;
    }
  }

  /** The sessions' reads of the walks they take, one after another ({@link ReadTurn}). */
  #inTurn<T>(read: () => Promise<T>): Promise<T> {
    const turn = this.#reads.then(read);
    this.#reads = turn.then(() => undefined, () => undefined);
    return turn;
  }
}

/**
 * One `WorktreeWalks` per repository, for the sessions of an engine service's runtimes or of one runtime. Sessions of
 * one repository share its walk; sessions of two repositories never share one, so a slow walk of one repository's
 * worktrees never holds back what another repository's sessions record. Every walk takes its notices from one engine
 * watch (`treeWatch`), which `close` releases; without one, every walk reads every worktree.
 */
export class RepositoryWorktreeWalks {
  readonly #options: { gapMs?: number; fullWalkMs?: number };
  readonly #treeWatch: SharedTreeWatch | undefined;
  /** Lets go of the rule file reads kept through this watch (`watchRuleFiles`), when it keeps them. */
  readonly #releaseRuleFiles: (() => void) | undefined;
  /**
   * Where each checkout's top folder is on disk, for every session of every repository: kept while the watch shows
   * nothing moved it (`FolderPlaces`), through a user of the watch of its own, which watches each registered checkout.
   */
  readonly places: FolderPlaces;
  /** The checkouts each live session works in (`CheckoutRegistrations`), each watched by `places` while registered. */
  readonly registrations: CheckoutRegistrations;
  /**
   * The reader of each folder sessions start in, shared by the sessions there whichever runtime serves them, and the
   * changes they handed (`CheckoutReaders`): a checkout one reads, no walk of the other worktrees reads.
   */
  readonly readers: SessionReaders = new CheckoutReaders();
  /**
   * By repository, the walk its sessions watch, dropped once none does: nothing of an idle walk is worth keeping, and
   * a folder the catalog does not know is a repository of its own.
   */
  readonly #walks = new Map<string, WorktreeWalks>();
  /**
   * By repository, the calls of its agents (`RepositoryClaims`). Kept while the daemon runs, as a session's walk may
   * weigh another session's call after the walk of the other worktrees was dropped; each holds a bounded set.
   */
  readonly #claims = new Map<string, RepositoryClaims>();

  constructor(options: { gapMs?: number; fullWalkMs?: number; treeWatch?: TreeWatch | undefined; keepRuleFileReads?: boolean } = {}) {
    const { treeWatch, keepRuleFileReads, ...walks } = options;
    this.#options = walks;
    this.#treeWatch = treeWatch === undefined ? undefined : new SharedTreeWatch(treeWatch);
    this.places = new FolderPlaces({ watch: this.#treeWatch?.user({ flagsOnly: true }) });
    this.registrations = new CheckoutRegistrations(this.places);
    this.#releaseRuleFiles = keepRuleFileReads === true && this.#treeWatch !== undefined ? watchRuleFiles(this.#treeWatch.user()) : undefined;
  }

  /** A session folder's watch shares the engine watch without looking up a repository walk. */
  sessionWatch(): TreeWatch | undefined {
    return this.#treeWatch?.user();
  }

  /** The walk of the repository `repository` names, the same for every checkout of it (its clone id). */
  of(repository: string): WorktreeWalks {
    const known = this.#walks.get(repository);
    if (known !== undefined) return known;
    const walks: WorktreeWalks = new WorktreeWalks({
      ...this.#options,
      notices: new WorktreeNotices({ treeWatch: this.#treeWatch?.user() }),
      sessionWatch: () => this.sessionWatch(),
      // A session handed this walk before it was dropped brings it back while no other took its place.
      onWatching: watching => {
        if (!watching && this.#walks.get(repository) === walks) this.#walks.delete(repository);
        else if (watching && !this.#walks.has(repository)) this.#walks.set(repository, walks);
      },
    });
    this.#walks.set(repository, walks);
    return walks;
  }

  /** The calls of the agents of the repository `repository` names (its clone id), the same for every checkout of it. */
  claimsOf(repository: string): RepositoryClaims {
    let claims = this.#claims.get(repository);
    if (claims === undefined) this.#claims.set(repository, (claims = new RepositoryClaims()));
    return claims;
  }

  /** Releases the engine watch and every handle it holds; the sessions, closed first, have let go of their worktrees. */
  close(): void {
    this.#releaseRuleFiles?.();
    this.#treeWatch?.close();
  }
}

/**
 * A session's view of the other worktrees: the snapshot of each it took last from the shared walk, and the sources it saw
 * gone since though that snapshot holds them. Where the session saw a source otherwise, it keeps that observation itself
 * (`CodeRuleBridge`), until a snapshot it takes agrees with it.
 */
export class WorktreeView {
  /** By the worktree's path relative to the session folder (`/`-separated). */
  readonly #snapshots = new Map<string, WorktreeSnapshot>();
  readonly #gone = new Set<string>();

  /** The snapshot taken of the worktree at `root` (relative to the session folder). */
  snapshot(root: string): WorktreeSnapshot | undefined {
    return this.#snapshots.get(root);
  }

  /** The innermost worktree taken that holds `path`, and the path in it; undefined outside them. */
  locate(path: string): { readonly root: string; readonly key: string; readonly snapshot: WorktreeSnapshot } | undefined {
    if (this.#snapshots.size === 0) return undefined;
    for (let slash = path.lastIndexOf("/"); slash > 0; slash = path.lastIndexOf("/", slash - 1)) {
      const root = path.slice(0, slash);
      const snapshot = this.#snapshots.get(root);
      if (snapshot !== undefined) return { root, key: path.slice(slash + 1), snapshot };
    }
    return undefined;
  }

  /** What the snapshot taken holds of `path`, as the session names it, unless the session saw it gone since. */
  get(path: string): ObservedSource | undefined {
    const source = this.#held(path);
    return source === undefined || this.#gone.has(path) ? undefined : { ...source, path };
  }

  /** Whether the snapshot taken holds `source` at `path` as it is, and the session has not seen it gone. */
  holds(path: string, source: ObservedSource): boolean {
    const held = this.#held(path);
    return held !== undefined && !this.#gone.has(path) && sameObservation(held, source);
  }

  /** Marks `path` gone where the snapshot taken holds it; a path no snapshot holds needs no mark. */
  hide(path: string): void {
    if (this.#held(path) !== undefined) this.#gone.add(path);
  }

  unhide(path: string): void {
    this.#gone.delete(path);
  }

  isHidden(path: string): boolean {
    return this.#gone.has(path);
  }

  /** The paths under the worktree at `root` that the session saw gone. */
  hidden(root: string): string[] {
    return [...this.#gone].filter(path => path.startsWith(`${root}/`));
  }

  take(root: string, snapshot: WorktreeSnapshot): void {
    this.#snapshots.set(root, snapshot);
    // A mark the new snapshot no longer needs goes: the source is gone from it too.
    for (const path of this.hidden(root)) if (this.#held(path) === undefined) this.#gone.delete(path);
  }

  /** Drops the worktrees at `roots`, which took their files with them. */
  forget(roots: ReadonlySet<string>): void {
    for (const root of roots) this.#snapshots.delete(root);
    for (const path of this.#gone) if ([...roots].some(root => path.startsWith(`${root}/`))) this.#gone.delete(path);
  }

  clear(): void {
    this.#snapshots.clear();
    this.#gone.clear();
  }

  #held(path: string): ObservedSource | undefined {
    const located = this.locate(path);
    return located?.snapshot.sources.get(located.key);
  }
}
