/**
 * Which Git ignore rules hold for each checkout now, for every session of the daemon. A native matcher holds its
 * checkout's Git index, so the sessions' routers share one per checkout: each opening its own in every worktree it
 * audited held one index per worktree per session. A router that asks gets the shared matcher while the matcher says a
 * matcher opened now would read the rules it read (`sourcesUnchanged`: the engine reads the configuration again as
 * Git does, includes and conditions among it, and stamps the files it read whole), and a fresh one otherwise, which the
 * routers that ask after it share. Every holder reads the Git index again once its file changes, and the rules with
 * it, as a matcher opened then would read them. A router keeps the matcher it was given until it asks again, as a lane
 * of its opens where a lane of its own opened its own matcher. A router that asks under another owner of Git reads than
 * the one that opened the shared matcher (Git answered at last) gets one that owner opens, as a router's own open did.
 * Each shared matcher keeps the answers the walks learn through it, for every router's walks (`GitIgnoreAnswers`,
 * asked through a `look`), for as long as the matcher lives.
 */
import { GitIgnoreAnswers, GitIgnoreLook, type TrackedIndexPaths } from "./git-ignore-answers.js";
import { nativeGitAccess } from "./git-access.js";
import type { NativeGitAccess, NativeGitIgnoreMatcher } from "./native.js";

/** What opens a checkout's Git ignore rules: the process's owner of Git reads (`nativeGitAccess`). */
export type GitIgnoreOpener = Pick<NativeGitAccess, "openGitIgnoreMatcher">;

interface Shared {
  readonly root: string;
  readonly matcher: NativeGitIgnoreMatcher;
  /** The owner that opened it: a router that asks under another one gets a matcher that one opens. */
  readonly opener: GitIgnoreOpener;
  readonly users: Set<object>;
}

export class GitIgnoreMatchers {
  readonly #opener: () => GitIgnoreOpener;
  /** The matcher of each checkout a router that asks now gets, while its sources are unchanged. */
  readonly #current = new Map<string, Shared>();
  /** Every matcher a router holds: the current ones, and those a change left with the routers that took them. */
  readonly #held = new Set<Shared>();
  /** The checkouts whose matcher could not say whether what it read changed, said once each. */
  readonly #checkFailed = new Set<string>();
  /** The answers kept for each matcher opened here; they go with the matcher once nothing holds it. */
  readonly #answers = new WeakMap<NativeGitIgnoreMatcher, GitIgnoreAnswers>();

  constructor(opener: () => GitIgnoreOpener = () => nativeGitAccess()) {
    this.#opener = opener;
  }

  /**
   * `root`'s matcher for `user`: the shared one while it reads the rules a matcher opened now would, else one opened
   * now; null outside Git, asked again at each call. A failed open throws to each user that asks while none is open, as
   * a router's own open did. A user that asks again uses only the answer: it lets go of the matcher it held for `root`.
   */
  matcher(root: string, user: object): NativeGitIgnoreMatcher | null {
    const opener = this.#opener();
    const shared = this.#unchangedCurrent(root, opener) ?? this.#opened(root, opener);
    this.#letGo(user, held => held.root === root && held !== shared);
    if (shared === undefined) return null;
    shared.users.add(user);
    return shared.matcher;
  }

  /**
   * `root`'s current matcher while `opener` opened it and it reads the rules a matcher opened now would.
   */
  #unchangedCurrent(root: string, opener: GitIgnoreOpener): Shared | undefined {
    const current = this.#current.get(root);
    if (current === undefined || current.opener !== opener) return undefined;
    return this.#unchanged(current) ? current : undefined;
  }

  /**
   * Whether `shared` reads the rules a matcher opened now would. A check that fails reads as a change, and is said once
   * per checkout, as a failed open is: one that keeps failing gives each router a matcher of its own.
   */
  #unchanged(shared: Shared): boolean {
    try {
      return shared.matcher.sourcesUnchanged();
    } catch (error) {
      if (!this.#checkFailed.has(shared.root)) {
        this.#checkFailed.add(shared.root);
        const message = error instanceof Error ? error.message : String(error);
        process.stderr.write(`rerail: cannot tell whether Git ignore rules changed for ${shared.root}, so a router opens its own: ${message}\n`);
      }
      return false;
    }
  }

  /** A matcher `opener` opens now for `root`, current from now on; undefined outside Git. */
  #opened(root: string, opener: GitIgnoreOpener): Shared | undefined {
    const matcher = opener.openGitIgnoreMatcher(root);
    if (matcher === null) return undefined;
    const shared: Shared = { root, matcher, opener, users: new Set() };
    this.#current.set(root, shared);
    this.#held.add(shared);
    this.#answers.set(matcher, new GitIgnoreAnswers(root, matcher));
    return shared;
  }

  /** The questions of one walk: a matcher opened here answers by the answers kept for it, any other by itself. */
  look(tracked?: TrackedIndexPaths): GitIgnoreLook {
    return new GitIgnoreLook(matcher => this.#answers.get(matcher), tracked);
  }

  /** Ends `user`'s use of every matcher; one no user holds is dropped, and its index with it. */
  release(user: object): void {
    this.#letGo(user, () => true);
  }

  /** Ends `user`'s use of `root`'s matchers, as a router that drops its own does; one no user holds is dropped. */
  releaseRoot(user: object, root: string): void {
    this.#letGo(user, shared => shared.root === root);
  }

  /** Ends `user`'s use of each matcher `which` names; one no user holds is dropped. */
  #letGo(user: object, which: (shared: Shared) => boolean): void {
    for (const shared of [...this.#held].filter(which)) {
      shared.users.delete(user);
      if (shared.users.size > 0) continue;
      this.#held.delete(shared);
      if (this.#current.get(shared.root) === shared) this.#current.delete(shared.root);
    }
  }

  /** How many matchers routers hold now. */
  get size(): number {
    return this.#held.size;
  }
}
