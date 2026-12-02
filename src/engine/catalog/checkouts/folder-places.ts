/**
 * Where a checkout's top folder is on disk: the answer `physicalPath`, `storedPath` and `existsSync` give for it, kept
 * while the engine's tree watch shows that nothing moved it, so the checkouts sessions work in are not looked up on disk
 * at every walk of every session. Each look-up on Windows opens the folder to read its final path; at a few hundred
 * worktrees, listed again at each walk, those look-ups were a quarter of the daemon's busy time.
 *
 * The places watch each checkout a live session works in (`hold`, from `CheckoutRegistrations`), from its first
 * registration to its last release, and no other folder: that watch is the engine's watch of the checkout while a
 * session works there. An answer is kept only for a held folder, and only when it is exact to keep: on Linux and
 * Windows, where a move of a watched folder or of a folder above it is a notice before the next look-up (`TreeWatch`);
 * for a folder that exists; and when no link is on its way (its physical path is its path, letter case aside on
 * Windows), since a link, or a junction, swapped or retargeted above a folder moves nothing the watch follows; and on
 * Linux when the engine can watch every folder above it for its going, which it can only for a folder it may read. A
 * notice that the folder's watch ended or lost its notices forgets the answer, and the next look-up asks the disk again.
 * Every other path, and every path where no watch can be had, is asked of the disk at each look-up, as before.
 */
import { accessSync, constants, existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { physicalPath, storedPath } from "../checkout-control.js";

/** What the places need of the engine's tree watch (`TreeWatch`): watching a folder, and its notices. */
export interface PlaceWatch {
  watch(root: string, folders: readonly string[]): boolean;
  unwatch(root: string): void;
  take(): ReadonlyArray<{ readonly root: string; readonly lost: boolean; readonly ended: boolean }>;
}

export interface FolderPlacesOptions {
  /** A watch of the places' own; without one nothing is watched, and every answer is the disk's. */
  readonly watch?: PlaceWatch | undefined;
  readonly platform?: NodeJS.Platform;
}

export class FolderPlaces {
  readonly #watch: PlaceWatch | undefined;
  readonly #platform: NodeJS.Platform;
  /** Whether a held folder's answer may be kept: where a move of it is a notice before the next look-up (Linux, Windows). */
  readonly #keeps: boolean;
  /** By each checkout held (resolved), the stored path of the folder watched for it. */
  readonly #held = new Map<string, string>();
  /** By each path an answer is kept for (resolved), the stored path of the watched folder it names. */
  readonly #byPath = new Map<string, string>();
  /** By each watched folder (stored path), the paths kept for it. */
  readonly #paths = new Map<string, Set<string>>();
  /** Whether this stretch of synchronous work took the watch's notices already. */
  #taken = false;

  constructor(options: FolderPlacesOptions = {}) {
    this.#platform = options.platform ?? process.platform;
    this.#watch = options.watch;
    this.#keeps = this.#platform === "linux" || this.#platform === "win32";
  }

  /**
   * Watches the top folder of the checkout at `path`, which a session works in, until `release`; its answer is kept as
   * said above once the watch is up and the disk still gives it. A held folder whose watch ended is watched again.
   */
  hold(path: string): void {
    const watch = this.#watch;
    if (watch === undefined) return;
    this.#collect();
    const lexical = resolve(path);
    if (this.#held.has(lexical)) return;
    const stored = storedPath(lexical);
    if (!this.#watched(watch, stored)) return;
    this.#held.set(lexical, stored);
    if (this.#keeps) this.#keep(lexical, stored);
  }

  /** No session works in the checkout at `path` any more: its answer is forgotten and its watch let go. */
  release(path: string): void {
    const lexical = resolve(path);
    const stored = this.#held.get(lexical);
    if (stored === undefined) return;
    this.#held.delete(lexical);
    if ([...this.#held.values()].includes(stored)) return;
    this.#forget(stored);
    this.#watch!.unwatch(stored);
  }

  /** `physicalPath(path)`: a kept folder's own, else the disk's. */
  physical(path: string): string {
    const lexical = resolve(path);
    return this.#kept(lexical) ?? physicalPath(lexical);
  }

  /** `existsSync(path)`: true for a kept folder, else the disk's. */
  exists(path: string): boolean {
    return this.#kept(resolve(path)) !== undefined || existsSync(path);
  }

  /** The kept answer for `lexical`, after the notices that came since this stretch of work began. */
  #kept(lexical: string): string | undefined {
    if (!this.#keeps || this.#watch === undefined) return undefined;
    this.#collect();
    return this.#byPath.get(lexical);
  }

  /**
   * Takes the watch's notices once per stretch of synchronous work. A folder whose watch ended (it, or a folder above
   * it, moved, went or was renamed) is forgotten and held no more, until its next `hold`; one whose notices were lost
   * is looked up on disk again, as its watch still stands.
   */
  #collect(): void {
    if (this.#taken) return;
    this.#taken = true;
    queueMicrotask(() => {
      this.#taken = false;
    });
    for (const notice of this.#watch!.take()) {
      if (notice.ended) this.#ended(notice.root);
      else if (notice.lost) this.#lost(notice.root);
    }
  }

  /** The watch of `root` ended: nothing of it is kept or held. */
  #ended(root: string): void {
    this.#forget(root);
    for (const [lexical, stored] of [...this.#held]) if (stored === root) this.#held.delete(lexical);
    this.#watch!.unwatch(root);
  }

  /**
   * The notices of `root` were lost, so a move may have gone untold: each held path is looked up again under the watch,
   * and kept again only while its folder is there.
   */
  #lost(root: string): void {
    this.#forget(root);
    if (!this.#keeps || !existsSync(root)) return;
    for (const [lexical, stored] of this.#held) if (stored === root && storedPath(lexical) === stored) this.#keep(lexical, stored);
  }

  /** Keeps `stored` for `lexical`, a held folder watched now, when it is exact to: see the module's comment. */
  #keep(lexical: string, stored: string): void {
    if (!this.#linkFree(lexical, stored)) return;
    // The watch is up: a move from here on is a notice. One between the look-up and the watch shows on the disk now.
    if (storedPath(lexical) !== stored) return;
    const paths = this.#paths.get(stored) ?? new Set([stored]);
    paths.add(lexical);
    this.#paths.set(stored, paths);
    for (const path of paths) this.#byPath.set(path, stored);
  }

  /**
   * Whether `stored` exists and is watched now, so that a move of it or of a folder above it is a notice by the next
   * look-up. The engine's Linux watch follows each folder above a root for its going, and can follow only one it may
   * read: a root below a folder it may enter but not list is watched without it, and that folder's rename goes
   * unreported.
   */
  #watched(watch: PlaceWatch, stored: string): boolean {
    return existsSync(stored) && this.#aboveFollowed(stored) && watch.watch(stored, [""]);
  }

  /** Whether the engine follows every folder above `stored` up to the file system's root (`#watched`). */
  #aboveFollowed(stored: string): boolean {
    if (this.#platform !== "linux") return true;
    for (let above = dirname(stored); above !== dirname(above); above = dirname(above)) {
      if (!readable(above)) return false;
    }
    return true;
  }

  /** Whether no link lies on the way to `lexical`: it resolves to itself, letter case aside on Windows. */
  #linkFree(lexical: string, stored: string): boolean {
    if (this.#platform !== "win32") return lexical === stored;
    return lexical.length === stored.length && lexical.toUpperCase() === stored.toUpperCase();
  }

  /** Forgets the answers kept for the folder `root`. */
  #forget(root: string): void {
    const paths = this.#paths.get(root);
    if (paths === undefined) return;
    this.#paths.delete(root);
    for (const path of paths) this.#byPath.delete(path);
  }
}

/** Whether this process may list `folder`. */
function readable(folder: string): boolean {
  try {
    accessSync(folder, constants.R_OK);
    return true;
  } catch {
    return false;
  }
}
