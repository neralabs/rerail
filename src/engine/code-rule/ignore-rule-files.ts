import { readFile, stat } from "node:fs/promises";
import { basename, isAbsolute, relative, resolve, sep } from "node:path";
import { onCheckoutRemoval } from "../catalog/checkouts/checkout-removal.js";
import { gitExcludeFiles, gitIgnoreAndConfigFiles, GitReads } from "../git.js";

/**
 * A change to Git's ignore rules in a session that can make them ignore more. `ignoresMore` holds each pattern the file
 * gained and each negation (`!pattern`) it lost; `reordered` is set when the file holds a negation and its patterns
 * changed otherwise (an order, a duplicate, a removal), since Git's last matching pattern wins. `tool` when a finished
 * tool edit of the session named the file; `observed` when a look after a command or at a turn end found it changed,
 * whoever changed it.
 */
export interface IgnoreRulesChange {
  path: string;
  via: "tool" | "observed";
  ignoresMore: string[];
  reordered?: true;
}

/** What a look compares: the ignore files a finished tool edit named, and the `.gitignore` files a walk found changed. */
export interface IgnoreRuleCandidates {
  /** As a tool names them: relative to the session folder, or absolute; files that are no ignore files are left out. */
  named: readonly string[];
  /** `.gitignore` files relative to the session folder. */
  observed: readonly string[];
}

/** The patterns of an ignore file, in order (`patternsOf`). */
type Patterns = readonly string[];

/**
 * Git's ignore rules as a session can change them: every `.gitignore` a tool edit names or a walk finds, and the
 * exclude files no diff shows (`info/exclude`, `core.excludesFile`) of every checkout whose files the session's checks
 * judge. Each is compared by its patterns, so a comment, a blank line or a duplicate line changes nothing. The Git
 * configuration files that name `core.excludesFile` are watched too: once one changes, an excludes file it newly names
 * is compared from empty. Files are named relative to the session folder where they lie within it, else absolute.
 */
export class IgnoreRuleFiles {
  readonly #root: string;
  /** Files named by each checkout. Several checkouts can use the same file. */
  // checkout removal: #forget
  readonly #checkouts = new Map<string, { excludes: Set<string>; configs: readonly string[] }>();
  /** Checkouts whose `configFiles` were stamped while `core.excludesFile` timed out, retried on the next look. */
  // checkout removal: #forget
  readonly #pendingExcludes = new Set<string>();
  /** The watched exclude files, absolute: compared at every look. */
  // checkout removal: #forget
  readonly #excludeFiles = new Set<string>();
  /** Each watched Git configuration file, absolute, with its stamp at the last look (`null`: absent). */
  // checkout removal: #forget
  readonly #configStamps = new Map<string, string | null>();
  /** Each ignore file known, absolute, with its patterns when last read (none for a file absent or unreadable). */
  // checkout removal: #forget
  readonly #patterns = new Map<string, Patterns>();
  /** The look in progress, or the last one: looks run one at a time, so two never report one change twice. */
  #looking: Promise<unknown> = Promise.resolve();
  /** What Git is asked through, so the session's close can stop it and wait for it. */
  readonly #git: GitReads;

  /** Stop following removals when the session leaves its reader. */
  readonly close: () => void;

  private constructor(root: string, git: GitReads) {
    this.#root = root;
    this.#git = git;
    this.close = onCheckoutRemoval(removed => {
      // Queue after an unfinished look so its last read cannot put the file back.
      if (!removed(root)) this.#looking = this.#looking.then(() => this.#forget(removed));
    });
  }

  #forget(removed: (path: string) => boolean): void {
    for (const root of this.#checkouts.keys()) {
      if (removed(root)) {
        this.#checkouts.delete(root);
        this.#pendingExcludes.delete(root);
      }
    }
    const kept = [...this.#checkouts.values()];
    const excludes = new Set(kept.flatMap(files => [...files.excludes]));
    const configs = new Set(kept.flatMap(files => files.configs));
    dropFiles(this.#patterns, file => !excludes.has(file) && (this.#excludeFiles.has(file) || removed(file)));
    dropFiles(this.#excludeFiles, file => !excludes.has(file));
    dropFiles(this.#configStamps, file => !configs.has(file));
  }

  /**
   * The ignore rule files of the session folder `root` (physical) and of `checkouts`, as they are now. Git is asked about
   * them through `git`: once it is stopped, no Git starts, and an exclude file not yet found is not watched.
   */
  static async open(root: string, checkouts: readonly string[], git: GitReads = new GitReads()): Promise<IgnoreRuleFiles> {
    const files = new IgnoreRuleFiles(root, git);
    try {
      await files.#serially(() => files.#watch([root, ...checkouts]));
      return files;
    } catch (error) {
      files.close();
      throw error;
    }
  }

  /**
   * Takes what the ignore files among `paths` (as `IgnoreRuleCandidates.named`) hold now as their baseline: before a
   * tool edit writes them, or as a walk first finds them.
   */
  async remember(paths: readonly string[]): Promise<void> {
    await this.#serially(async () => {
      for (const file of this.#ignoreFiles(paths)) this.#patterns.set(file, await patternsOf(file));
    });
  }

  /**
   * What can have made Git's rules ignore more since the last look, now taken as seen: each ignore file `candidates`
   * names, then each watched exclude file, including one a changed configuration file now names. The exclude files of
   * `checkouts` not watched before are watched from now on, as they are.
   */
  async changes(candidates: IgnoreRuleCandidates, checkouts: readonly string[]): Promise<IgnoreRulesChange[]> {
    return await this.#serially(async () => {
      await this.#followConfiguration();
      const named = new Set(this.#ignoreFiles(candidates.named));
      const files = new Set([...named, ...this.#ignoreFiles(candidates.observed), ...this.#excludeFiles]);
      const changes: IgnoreRulesChange[] = [];
      for (const file of files) {
        const change = await this.#change(file, named.has(file) ? "tool" : "observed");
        if (change !== undefined) changes.push(change);
      }
      await this.#watch([...this.#pendingExcludes, ...checkouts]);
      return changes;
    });
  }

  /** Runs `work` after every look and baseline before it, so none sees another half done. */
  async #serially<T>(work: () => Promise<T>): Promise<T> {
    const run = this.#looking.then(work);
    this.#looking = run.catch(() => undefined);
    return await run;
  }

  /** How `file` can ignore more than at the last look, which it now holds as its baseline; undefined when it cannot. */
  async #change(file: string, via: IgnoreRulesChange["via"]): Promise<IgnoreRulesChange | undefined> {
    const before = this.#patterns.get(file) ?? [];
    const after = await patternsOf(file);
    this.#patterns.set(file, after);
    const { ignoresMore, reordered } = widening(before, after);
    if (ignoresMore.length === 0 && !reordered) return undefined;
    return { path: shownIgnoreFile(this.#root, file), via, ignoresMore, ...(reordered ? { reordered: true as const } : {}) };
  }

  /** The ignore files among `paths`, absolute: any `.gitignore`, and the watched exclude files. */
  #ignoreFiles(paths: readonly string[]): string[] {
    return paths.map(path => (isAbsolute(path) ? path : resolve(this.#root, path)))
      .filter(absolute => basename(absolute) === ".gitignore" || this.#excludeFiles.has(absolute));
  }

  /**
   * Once a watched configuration file changed, asks Git again which exclude files each watched checkout reads, and
   * watches one it newly names from empty: its patterns are all new to the session's rules.
   */
  async #followConfiguration(): Promise<void> {
    if (!(await this.#configurationChanged())) return;
    for (const [checkout, { excludes }] of this.#checkouts) {
      const files = await this.#git.run(signal => gitExcludeFiles(checkout, { signal }));
      if (files === undefined) continue;
      if (this.#pendingExcludes.delete(checkout)) {
        const [infoExclude, ...configured] = files;
        if (infoExclude !== undefined) {
          excludes.add(infoExclude);
          await this.#watchExcludeFile(infoExclude);
        }
        for (const file of configured) {
          excludes.add(file);
          this.#excludeFiles.add(file);
        }
      } else {
        for (const file of files) {
          excludes.add(file);
          this.#excludeFiles.add(file);
        }
      }
    }
  }

  /** Whether a watched configuration file changed since the last look; each now holds its new stamp. */
  async #configurationChanged(): Promise<boolean> {
    let changed = false;
    for (const [file, before] of this.#configStamps) {
      const after = await stampOf(file);
      if (after === before) continue;
      this.#configStamps.set(file, after);
      changed = true;
    }
    return changed;
  }

  /** Watches the exclude and configuration files of each of `checkouts` not watched yet, from what they hold now. */
  async #watch(checkouts: readonly string[]): Promise<void> {
    for (const checkout of new Set(checkouts)) {
      if (this.#checkouts.has(checkout) && !this.#pendingExcludes.has(checkout)) continue;
      const named = await this.#git.run(signal => gitIgnoreAndConfigFiles(checkout, { signal }));
      if (named === undefined) {
        if (!this.#checkouts.has(checkout)) this.#checkouts.set(checkout, { excludes: new Set(), configs: [] });
        continue;
      }
      const excludes = new Set(named.excludeFiles ?? []);
      if (named.excludeFiles === undefined) this.#pendingExcludes.add(checkout);
      else {
        this.#pendingExcludes.delete(checkout);
        for (const file of excludes) await this.#watchExcludeFile(file);
      }
      this.#checkouts.set(checkout, { excludes, configs: named.configFiles });
      for (const file of named.configFiles) {
        if (!this.#configStamps.has(file)) this.#configStamps.set(file, await stampOf(file));
      }
    }
  }

  /** Watches the exclude file `file` (absolute) from what it holds now, unless another checkout already shares it. */
  async #watchExcludeFile(file: string): Promise<void> {
    if (this.#excludeFiles.has(file)) return;
    this.#excludeFiles.add(file);
    this.#patterns.set(file, await patternsOf(file));
  }
}

/**
 * How the patterns `after` of an ignore file can ignore more than `before`: each pattern gained and each negation
 * lost, and, where either holds a negation, whether their order changed, since Git's last matching pattern wins (a
 * pattern added again after a negation re-ignores what it re-included). Without a negation, order and duplicates
 * change nothing.
 */
export function widening(before: Patterns, after: Patterns): { ignoresMore: string[]; reordered: boolean } {
  const had = new Set(before);
  const has = new Set(after);
  const ignoresMore = [
    ...[...has].filter(pattern => !pattern.startsWith("!") && !had.has(pattern)),
    ...[...had].filter(pattern => pattern.startsWith("!") && !has.has(pattern)),
  ];
  const negated = [...before, ...after].some(pattern => pattern.startsWith("!"));
  const reordered = negated && ignoresMore.length === 0 && before.join("\n") !== after.join("\n");
  return { ignoresMore, reordered };
}

function dropFiles(files: Set<string> | Map<string, unknown>, drop: (file: string) => boolean): void {
  for (const file of files.keys()) if (drop(file)) files.delete(file);
}

/** An ignore file as a session sees it: relative to its folder `root` where it lies within it, else absolute. */
export function shownIgnoreFile(root: string, absolute: string): string {
  const path = relative(root, absolute);
  return path === "" || path === ".." || path.startsWith(`..${sep}`) || isAbsolute(path) ? absolute : path.split(sep).join("/");
}

/**
 * The patterns of the ignore file `file`, in order, as Git reads them: each line without its unescaped trailing spaces,
 * but for blank lines and comments; none when it is absent or unreadable.
 */
async function patternsOf(file: string): Promise<Patterns> {
  let text: string;
  try {
    text = await readFile(file, "utf8");
  } catch {
    return [];
  }
  return text.split(/\r?\n/u).map(line => line.replace(/(?<!\\) +$/u, "")).filter(pattern => pattern !== "" && !pattern.startsWith("#"));
}

/** A configuration file's stamp (size, modification time, inode), or null when it is absent. */
async function stampOf(file: string): Promise<string | null> {
  try {
    const info = await stat(file);
    return `${info.size}:${info.mtimeMs}:${info.ino}`;
  } catch {
    return null;
  }
}
