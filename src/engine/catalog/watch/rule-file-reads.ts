/**
 * Whether a rule file, a pack or an include changed since a catalog last read it: the one answer every catalog's
 * freshness check asks (`loadRuleCatalog`, a checkout's own rules, the packs its `.rerail/packs.json` lists, the
 * `.rerail` files' digests). A check reads through `RuleFileReads.check()`; each read is kept, and served again, while
 * the engine's file-system watch (`TreeWatch`) reports nothing about it. Every kept read names the folder its entry is
 * in, with the entry's name, and the folder and name of each symbolic link on its path, and is watched there before it
 * is read, so a change made after the read is reported and one made before it is in it.
 *
 * Where a watch can miss a change, nothing is kept and the read goes to the disk each time, so a catalog is read again
 * rather than served stale:
 * - a place the engine cannot watch (a network or remote file system, a WSL path, past Linux's watch budget, Windows
 *   with no oplock): `watch` is false, the read is not kept, and `seen` moves, so the check that read it runs again;
 * - a watch that ended (its folder, or one above it, deleted, renamed or replaced: a deleted and recreated folder) or
 *   lost its notices (an overflow, a Windows handle reopened): every read of that folder is dropped, and the folders
 *   and links are looked up again;
 * - a rename-over save, a deleted and recreated file: the watch is on the folder, never on the file, so the new entry
 *   under the same name is reported as the old one's change;
 * - a symbolic link on the path (a pack linked from a folder, `$RERAIL_HOME/current`): the folder holding the link is
 *   watched for its name, so pointing it elsewhere drops the reads through it;
 * - Windows and macOS hand a change over on the engine's thread, which a `take` does not wait for: a check that starts
 *   before the thread has it reads the kept answer, and the next check after the thread has it reads again. Linux's
 *   `take` holds every change the kernel reported before it.
 */
import { lstatSync, opendirSync, readFileSync, statSync, type Dir, type Dirent, type Stats } from "node:fs";
import { basename, dirname } from "node:path";
import type { TreeNotice, TreeWatch } from "../../code-rule/tree-watch.js";
import { checkoutRealpath } from "../checkout-control.js";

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
  readText(path: string): string;
  /** The first `limit` entries of the folder at `path`, unsorted, and whether it holds more. */
  list(path: string, limit: number): FolderEntries;
  /** `read(path)`, a pure read of the file at `path` (a digest), kept as the file's other reads are. */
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
  readText(path: string): string {
    return readFileSync(path, "utf8");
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
  readonly #roots = new Map<string, Root>();
  readonly #kept = new Map<string, Outcome>();
  /** Each folder read in, with where its entries' changes are reported; undefined where no watch can cover them. */
  readonly #places = new Map<string, readonly Place[] | undefined>();
  #seen = nextChange();
  #closed = false;

  constructor(watch: TreeWatch, platform: NodeJS.Platform = process.platform) {
    this.#watch = watch;
    // Windows' and macOS's file systems match names in any case: a notice may spell a name as the entry was made.
    this.#fold = platform === "win32" || platform === "darwin" ? name => name.toLowerCase() : name => name;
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
      readText: path => read(`text\0${path}`, () => this.#followedPlaces(path), () => readFileSync(path, "utf8")),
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
    const places = findPlaces();
    const watched = places !== undefined && places.every(place => this.#watchAt(place));
    const outcome = outcomeOf(run);
    if (watched) this.#keep(key, places, outcome);
    else this.#seen = nextChange();
    return valueOf<T>(outcome);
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

  /** Watches `place`'s folder (before its entry is read) and notes its name; false when it cannot be watched. */
  #watchAt(place: Place): boolean {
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
      return entry === "" || root.names.has(this.#fold(entry));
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
      return own;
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
    return above === folder ? undefined : this.#folderPlaces(above, basename(folder));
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

/** Reads that go to the disk each time, for a caller outside a freshness check (a command, a scan). */
export function diskRuleFileReads(): RuleFileReads {
  return new DiskReads(nextChange());
}

/** Keeps rule file reads while `watch` reports nothing about them, until the returned call lets go of it. */
export function watchRuleFiles(watch: TreeWatch, platform: NodeJS.Platform = process.platform): () => void {
  const previous = installed;
  const files = new WatchedRuleFiles(watch, platform);
  installed = files;
  return () => {
    files.close();
    if (installed === files) installed = previous;
  };
}
