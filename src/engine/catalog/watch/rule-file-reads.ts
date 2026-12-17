/**
 * Whether a rule file, a pack or an include changed since a catalog last read it: the one answer every catalog's
 * freshness check asks (`loadRuleCatalog`, a checkout's own rules, the packs its `.rerail/packs.json` lists, the
 * `.rerail` files' digests). A check takes `WatchedRuleFiles.check()` and reuses a read while the engine's file-system
 * watch (`TreeWatch`) reports nothing about it. Every kept read names the folder its entry is
 * in, with the entry's name, and the folder and name of each symbolic link on its path, and is watched there before it
 * is read, so a change made after the read is reported and one made before it is in it.
 *
 * Where a watch can miss a change, nothing is kept and the read goes to the disk each time, so a catalog is read again
 * rather than served stale:
 * - a failed read or a digest that returned nothing: the next read can succeed without a change to any file. Only a
 *   missing entry can be kept, and only where the watch sees its creation. A broken link is itself present: the target
 *   can return without a change in the folder holding the link;
 * - a place the engine cannot watch (a network or remote file system, a WSL path, past Linux's watch budget, Windows
 *   with no oplock): `watch` is false, the read is not kept, and `seen` moves, so the check that read it runs again;
 * - a watch that ended (its folder, or one above it, deleted, renamed or replaced: a deleted and recreated folder) or
 *   lost its notices (an overflow, a Windows handle reopened): every read of that folder is dropped, and the folders
 *   and links are looked up again;
 * - a rename-over save, a deleted and recreated file: the watch is on the folder, never on the file, so the new entry
 *   under the same name is reported as the old one's change;
 * - a symbolic link on the path (a pack linked from a folder): the folder holding the link is watched for its name, so
 *   pointing it elsewhere drops the reads through it;
 * - a folder made, or a link pointed elsewhere, between a read's lookup of its folders and their watch: the folders are
 *   looked up again once watched, and a read whose folders moved is not kept;
 * - the Rerail home's top folder, and each folder above it: never watched, so a read placed there is not kept. Windows
 *   holds an oplock on a watched folder that every write to a file at its top breaks and waits on, and the home's top
 *   holds the database and the daemon's log; a watch above the home reports every write in it on Windows and macOS;
 * - a Windows notice that names an entry by its short (8.3) name, `RR-SAM~1.RER`: every read of its folder is dropped;
 * - Windows and macOS hand a change over on the engine's thread, which a `take` does not wait for: a check that starts
 *   before the thread has it reads the kept answer, and the next check after the thread has it reads again. Linux's
 *   `take` holds every change the kernel reported before it. A check that must see every write made before it (the
 *   edit guard's digests) takes `currentRuleFileReads`, which reads the disk where the take does not.
 *
 * On macOS a notice can spell a name in a different Unicode form. Matching folds case but does not normalise names,
 * so such a notice can leave a stale read in place.
 */
import { lstatSync, opendirSync, statSync, type Dir, type Dirent, type Stats } from "node:fs";
import { basename, dirname, isAbsolute, relative, resolve, sep } from "node:path";
import type { TreeNotice, TreeWatch } from "../../code-rule/tree-watch.js";
import { defaultRerailHome } from "../../storage/rerail-home.js";
import { checkoutRealpath, pathMissing } from "../checkout-control.js";

/** A folder's entries as a bounded read lists them: at most `limit`, and whether there were more. */
export interface FolderEntries {
  readonly entries: readonly Dirent[];
  readonly more: boolean;
}

/** The reads of one freshness check, each as the `node:fs` call it stands for, throwing what that call throws. */
export interface RuleFileReads {
  /**
   * The watch's count of changes when this check started. A later check whose `seen` is the same read the same answers:
   * nothing read through these reads changed, and no read went to a place no watch covers.
   */
  readonly seen: number;
  lstat(path: string): Stats;
  stat(path: string): Stats;
  /** The first `limit` entries of the folder at `path`, unsorted, and whether it holds more. */
  list(path: string, limit: number): FolderEntries;
  /**
   * `read(path)`, a pure read of the file at `path` (a digest). Its value is kept as the file's other reads are; an
   * undefined value, or a throw other than a missing entry's, is not, and the next check reads again.
   */
  derived<T>(kind: string, path: string, read: (path: string) => T): T;
}

/** What a read gave: its value, or what it threw. */
type Outcome = { readonly value: unknown } | { readonly error: unknown };

/** Where a change to an entry is reported: the physical folder watched, and the entry's name there (`*`: any). */
interface Place {
  readonly root: string;
  readonly name: string;
}

/** A watched folder: the names its reads depend on, and the keys of the reads kept under it. */
interface Root {
  readonly names: Set<string>;
  readonly keys: Set<string>;
}

/** A bound on the reads kept: past it every one is dropped, and each check reads again. */
const MAX_KEPT_READS = 65_536;

function outcomeOf(read: () => unknown): Outcome {
  try {
    return { value: read() };
  } catch (error) {
    return { error };
  }
}

/** A watch can report the creation of a missing entry, not the end of a read error. */
function canKeep(outcome: Outcome): boolean {
  if ("error" in outcome) return pathMissing(outcome.error);
  return outcome.value !== undefined;
}

function valueOf<T>(outcome: Outcome): T {
  if ("error" in outcome) throw outcome.error;
  return outcome.value as T;
}

/** The physical folder at `path`, or undefined when there is none. */
function physicalFolder(path: string): string | undefined {
  try {
    const real = checkoutRealpath(path);
    return statSync(real).isDirectory() ? real : undefined;
  } catch {
    return undefined;
  }
}

/**
 * `opendirSync(path)`. Node's error for it leaves the path out, where `readdirSync`'s names it: the path is added, so a
 * message built from it (a pack folder that cannot be listed) says which folder.
 */
function openFolder(path: string): Dir {
  try {
    return opendirSync(path);
  } catch (error) {
    if (error instanceof Error && !error.message.includes(path)) error.message = `${error.message} '${path}'`;
    throw error;
  }
}

function listFolder(path: string, limit: number): FolderEntries {
  const folder = openFolder(path);
  const entries: Dirent[] = [];
  try {
    for (let entry = folder.readSync(); entry !== null; entry = folder.readSync()) {
      if (entries.length === limit) return { entries, more: true };
      entries.push(entry);
    }
    return { entries, more: false };
  } finally {
    folder.closeSync();
  }
}

/** The first segment of a notice's path: the entry of the watched folder it is in (`""` for the folder itself). */
const entryOf = (path: string): string => path.split("/", 1)[0] ?? "";

/**
 * A Windows short (8.3) name: a base of two to eight characters ending in `~` and digits, and an extension of at most
 * three. Windows may name an entry by it in a notice, where it matches no name a read was kept under.
 */
const SHORT_NAME = /^(?=[^.]{2,8}(?:\.[^.]{1,3})?$)[^.]*~\d+(?:\.|$)/u;

/** Whether the folder `top` is `folder` or holds it, at any depth. */
function holds(top: string, folder: string): boolean {
  const path = relative(top, folder);
  return path === "" || (path !== ".." && !path.startsWith(`..${sep}`) && !isAbsolute(path));
}

/** Whether `left` and `right` name the same folders and names, in order. */
function samePlaces(left: readonly Place[], right: readonly Place[] | undefined): boolean {
  return right?.length === left.length && left.every((place, index) => place.root === right[index]?.root && place.name === right[index]?.name);
}

/** The reads of a check with no watch: each goes to the disk, and `seen` is new at every check. */
class DiskReads implements RuleFileReads {
  readonly seen: number;
  constructor(seen: number) {
    this.seen = seen;
  }
  lstat(path: string): Stats {
    return lstatSync(path);
  }
  stat(path: string): Stats {
    return statSync(path);
  }
  list(path: string, limit: number): FolderEntries {
    return listFolder(path, limit);
  }
  derived<T>(_kind: string, path: string, read: (path: string) => T): T {
    return read(path);
  }
}

/**
 * The count every `seen` is taken from: it moves at each change, in every watch and check of the process, so a `seen`
 * kept from one watch never matches another's.
 */
let changes = 0;
const nextChange = (): number => (changes += 1);

/**
 * The reads kept while the engine's watch reports nothing about them. One per process (`watchRuleFiles`); it watches
 * through a user of the daemon's shared watch, each folder a root of its own, with only that folder followed on Linux.
 */
export class WatchedRuleFiles {
  readonly #watch: TreeWatch;
  readonly #fold: (name: string) => string;
  /** The Rerail home's physical folder, folded as names are: no read watches it, nor a folder above it. */
  readonly #home: string;
  /** Whether a notice may name an entry by its short name (Windows). */
  readonly #shortNames: boolean;
  /**
   * Whether a kept read is as new as the disk when a check starts: the watch's take holds every change the system made
   * before it (Linux). Windows' and macOS' watches hand a change over later, on their own thread.
   */
  readonly keptIsCurrent: boolean;
  readonly #roots = new Map<string, Root>();
  readonly #kept = new Map<string, Outcome>();
  /** Each folder read in, with where its entries' changes are reported; undefined where no watch can cover them. */
  readonly #places = new Map<string, readonly Place[] | undefined>();
  #seen = nextChange();
  #closed = false;

  constructor(watch: TreeWatch, platform: NodeJS.Platform = process.platform, home: string = defaultRerailHome()) {
    this.#watch = watch;
    // Windows' and macOS's file systems match names in any case: a notice may spell a name as the entry was made.
    this.#fold = platform === "win32" || platform === "darwin" ? name => name.toLowerCase() : name => name;
    this.#home = this.#fold(physicalFolder(home) ?? resolve(home));
    this.#shortNames = platform === "win32";
    this.keptIsCurrent = platform === "linux";
  }

  /** Takes the watch's notices, then gives the reads of one check. */
  check(): RuleFileReads {
    if (this.#closed) return new DiskReads(nextChange());
    for (const notice of this.#watch.take()) this.#noticed(notice);
    const seen = this.#seen;
    const read = <T>(key: string, places: () => readonly Place[] | undefined, run: () => T): T => this.#read(key, places, run);
    return {
      seen,
      lstat: path => read(`lstat\0${path}`, () => this.#entryPlaces(path), () => lstatSync(path)),
      stat: path => read(`stat\0${path}`, () => this.#followedPlaces(path), () => statSync(path)),
      list: (path, limit) => read(`list\0${limit}\0${path}`, () => this.#folderPlaces(path, "*"), () => listFolder(path, limit)),
      derived: (kind, path, run) => read(`${kind}\0${path}`, () => this.#followedPlaces(path), () => run(path)),
    };
  }

  /** Lets go of every watch; later checks read the disk. */
  close(): void {
    if (this.#closed) return;
    this.#closed = true;
    this.#kept.clear();
    this.#roots.clear();
    this.#places.clear();
    this.#watch.close();
  }

  /** `run`'s outcome, kept under `key` when every place of it is watched; else read again and `seen` moves. */
  #read<T>(key: string, findPlaces: () => readonly Place[] | undefined, run: () => T): T {
    const kept = this.#kept.get(key);
    if (kept !== undefined) return valueOf<T>(kept);
    const places = this.#watchedPlaces(findPlaces);
    const outcome = outcomeOf(run);
    if (places !== undefined && canKeep(outcome)) this.#keep(key, places, outcome);
    else this.#seen = nextChange();
    return valueOf<T>(outcome);
  }

  /**
   * The places `findPlaces` gives, once each is watched and a lookup after the watches gives the same: a folder made, or
   * a link pointed elsewhere, between the first lookup and the watch it names is reported by no watch, and the second
   * lookup finds it. Undefined when a place cannot be watched or the two lookups differ.
   */
  #watchedPlaces(findPlaces: () => readonly Place[] | undefined): readonly Place[] | undefined {
    const places = findPlaces();
    if (places === undefined || !places.every(place => this.#watchAt(place))) return undefined;
    return samePlaces(places, findPlaces()) ? places : undefined;
  }

  /** Keeps `outcome` under each of `places`' folders; past the bound, drops every read instead, this one too. */
  #keep(key: string, places: readonly Place[], outcome: Outcome): void {
    if (this.#kept.size >= MAX_KEPT_READS) {
      this.#dropAll();
      return;
    }
    this.#kept.set(key, outcome);
    for (const place of places) this.#roots.get(place.root)?.keys.add(key);
  }

  /**
   * Watches `place`'s folder (before its entry is read) and notes its name; false when it cannot be watched, or is the
   * Rerail home's top folder or one above it.
   */
  #watchAt(place: Place): boolean {
    if (holds(this.#fold(place.root), this.#home)) return false;
    let root = this.#roots.get(place.root);
    if (root === undefined) {
      if (!this.#watch.watch(place.root, [""])) return false;
      root = { names: new Set(), keys: new Set() };
      this.#roots.set(place.root, root);
    }
    root.names.add(this.#fold(place.name));
    return true;
  }

  /** A notice drops the reads of its folder when it names an entry they depend on, or the watch lost or ended. */
  #noticed(notice: TreeNotice): void {
    const root = this.#roots.get(notice.root);
    if (root === undefined || !this.#touches(root, notice)) return;
    for (const key of root.keys) this.#kept.delete(key);
    root.keys.clear();
    if (notice.ended) this.#roots.delete(notice.root);
    // A link may point elsewhere now, or a folder stand in another's place: every folder is looked up again.
    this.#places.clear();
    this.#seen = nextChange();
  }

  #touches(root: Root, notice: TreeNotice): boolean {
    if (notice.ended || notice.lost || root.names.has("*")) return true;
    return [...notice.changed, ...notice.renamed].some(path => {
      const entry = entryOf(path);
      return entry === "" || root.names.has(this.#fold(entry)) || (this.#shortNames && SHORT_NAME.test(entry));
    });
  }

  /** Drops every read and lets go of every folder, so neither the reads nor the watches grow past the bound. */
  #dropAll(): void {
    for (const root of this.#roots.keys()) this.#watch.unwatch(root);
    this.#roots.clear();
    this.#kept.clear();
    this.#places.clear();
    this.#seen = nextChange();
  }

  /** Where a change to the entry at `path` itself (never what a link there points to) is reported. */
  #entryPlaces(path: string): readonly Place[] | undefined {
    return this.#folderPlaces(dirname(path), basename(path));
  }

  /** {@link entryPlaces}, and, when `path` is a symbolic link, where a change to the entry it points to is reported. */
  #followedPlaces(path: string): readonly Place[] | undefined {
    const own = this.#entryPlaces(path);
    let real: string;
    try {
      real = checkoutRealpath(path);
    } catch {
      return missingEntry(path) ? own : undefined;
    }
    if (real === path || own === undefined) return own;
    const target = this.#entryPlaces(real);
    return target === undefined ? undefined : [...own, ...target];
  }

  /**
   * Where a change to `name` in the folder at `folder` is reported: in the folder's physical place, and in the folder
   * holding each symbolic link on its path, for the link's name. A folder not there is watched in the nearest one above
   * it that is, for the name of the first missing one. Undefined when a link's folder cannot be found.
   */
  #folderPlaces(folder: string, name: string): readonly Place[] | undefined {
    const links = this.#linkPlaces(folder);
    if (links === undefined) return undefined;
    const physical = physicalFolder(folder);
    if (physical !== undefined) return [{ root: physical, name }, ...links];
    const above = dirname(folder);
    return above === folder || !missingEntry(folder) ? undefined : this.#folderPlaces(above, basename(folder));
  }

  /** The folder and name of each symbolic link on `folder`'s path, from its top; kept until a watch reports a change. */
  #linkPlaces(folder: string): readonly Place[] | undefined {
    if (this.#places.has(folder)) return this.#places.get(folder);
    const above = dirname(folder);
    const places = above === folder ? [] : this.#linksAbove(folder, above);
    this.#places.set(folder, places);
    return places;
  }

  #linksAbove(folder: string, above: string): readonly Place[] | undefined {
    const upper = this.#linkPlaces(above);
    if (upper === undefined || !isLink(folder)) return upper;
    // A link right under the top of the file system is the system's own (macOS's `/var`, `/tmp`): it never moves.
    if (dirname(above) === above) return upper;
    const holder = physicalFolder(above);
    return holder === undefined ? undefined : [...upper, { root: holder, name: basename(folder) }];
  }
}

/** Only climb past an absent entry. Unlike stat, lstat still sees a link whose target is missing. */
function missingEntry(path: string): boolean {
  try {
    lstatSync(path);
    return false;
  } catch (error) {
    return pathMissing(error);
  }
}

function isLink(path: string): boolean {
  try {
    return lstatSync(path).isSymbolicLink();
  } catch {
    return false;
  }
}

let installed: WatchedRuleFiles | undefined;

/**
 * The reads of one freshness check: through the daemon's watch when one is installed (`watchRuleFiles`), else from the
 * disk, with a `seen` no later check repeats.
 */
export function ruleFileReads(): RuleFileReads {
  return installed?.check() ?? diskRuleFileReads();
}

/**
 * The reads of a check that must see every write made before it (the edit guard's digests, `unchangedRules`): the kept
 * reads where the watch's take holds every change made before it (Linux), else the disk. On Windows and macOS a kept
 * read can be older than a write the watch has not handed over yet.
 */
export function currentRuleFileReads(): RuleFileReads {
  return installed?.keptIsCurrent === true ? installed.check() : diskRuleFileReads();
}

/** Reads that go to the disk each time, for a caller outside a freshness check (a command, a scan). */
export function diskRuleFileReads(): RuleFileReads {
  return new DiskReads(nextChange());
}

/**
 * Keeps rule file reads while `watch` reports nothing about them, until the returned call lets go of it. `home` is the
 * Rerail home, whose top folder no read watches.
 */
export function watchRuleFiles(watch: TreeWatch, platform: NodeJS.Platform = process.platform, home: string = defaultRerailHome()): () => void {
  const previous = installed;
  const files = new WatchedRuleFiles(watch, platform, home);
  installed = files;
  return () => {
    files.close();
    if (installed === files) installed = previous;
  };
}
