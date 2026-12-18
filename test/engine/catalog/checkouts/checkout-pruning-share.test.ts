/**
 * A pruning pass over a checkout on a share that does not answer. The filesystem is faked under one folder, the share:
 * an asynchronous call there never answers, as a request to a share that is down can wait for the system's whole
 * timeout or for ever, and a blocking call there holds its thread {@link HANG_MS} before it fails. Git listing the
 * clone's worktrees, which looks at each one, takes as long. The tests count the calls that hold the thread rather than
 * time the thread: a busy runner can stall it for most of a second with no call held (867 ms in CI on Windows).
 */
import { execFileSync } from "node:child_process";
import type * as Fs from "node:fs";
import { mkdtempSync, realpathSync } from "node:fs";
import type * as FsPromises from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { afterEach, describe, expect, it, vi } from "vitest";
import type * as Git from "../../../../src/engine/git.js";
import { listRepositories, pruneCheckouts, recordCheckout, type UnansweredLooks } from "../../../../src/engine/catalog/repository-registry.js";
import { openRerailDatabase, type RerailDatabase } from "../../../../src/engine/storage/database.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

const HANG_MS = 1_000;
/**
 * How long a stopped pass may take to end once aborted. Blocking calls are already proven absent by `share.holds === 0`,
 * and an uncancelled async call on the share never resolves, so 2 s catches any leaked wait without flaking when a busy
 * Windows runner pauses the event loop for 300–900 ms.
 */
const HELD_BOUND_MS = 2_000;

/**
 * `lookedAt`: called as a filesystem call to the share begins waiting. `listed`: called as a Git worktree listing begins.
 * `holds`: how many calls held the thread.
 */
const share = vi.hoisted(() => ({
  root: "\0",
  waiting: 0,
  listings: 0,
  holds: 0,
  gitHangs: false,
  lookedAt: undefined as (() => void) | undefined,
  listed: undefined as (() => void) | undefined,
}));

function onShare(path: unknown): boolean {
  return String(path).startsWith(share.root);
}

/** Holds the thread {@link HANG_MS}, as a blocking call to a share that does not answer does. */
function holdThread(): void {
  share.holds += 1;
  const until = Date.now() + HANG_MS;
  while (Date.now() < until) { /* the thread is held */ }
}

/** {@link holdThread}, then the error a share that timed out gives. */
function holdThenFail(): never {
  holdThread();
  throw Object.assign(new Error("share does not answer"), { code: "ETIMEDOUT" });
}

vi.mock("node:fs/promises", async importOriginal => {
  const actual = await importOriginal<typeof FsPromises>();
  // Each call to the share takes one of the pool's threads and never gives it back.
  const unanswered = <A extends unknown[], R>(call: (path: unknown, ...rest: A) => Promise<R>) =>
    (path: unknown, ...rest: A): Promise<R> => {
      if (!onShare(path)) return call(path, ...rest);
      share.waiting += 1;
      share.lookedAt?.();
      return Promise.withResolvers<R>().promise;
    };
  return {
    ...actual,
    stat: unanswered(actual.stat as (path: unknown) => Promise<unknown>),
    readFile: unanswered(actual.readFile as (path: unknown, options?: unknown) => Promise<unknown>),
    realpath: unanswered(actual.realpath as (path: unknown) => Promise<unknown>),
  };
});

vi.mock("node:fs", async importOriginal => {
  const actual = await importOriginal<typeof Fs>();
  const held = <A extends unknown[], R>(call: (path: unknown, ...rest: A) => R) =>
    (path: unknown, ...rest: A): R => (onShare(path) ? holdThenFail() : call(path, ...rest));
  const realpathSync = Object.assign(held(actual.realpathSync as (path: unknown) => string), {
    native: held(actual.realpathSync.native as (path: unknown) => string),
  });
  return {
    ...actual,
    existsSync: (path: unknown): boolean => {
      if (!onShare(path)) return actual.existsSync(path as string);
      holdThread();
      return false;
    },
    statSync: held(actual.statSync as (path: unknown) => unknown),
    readFileSync: held(actual.readFileSync as (path: unknown, options?: unknown) => unknown),
    realpathSync,
  };
});

vi.mock("../../../../src/engine/git.js", async importOriginal => {
  const actual = await importOriginal<typeof Git>();
  // Git lists the clone's worktrees as it looks at each, the one on the share too.
  const listing = (args: readonly string[]): boolean => share.root !== "\0" && args[0] === "worktree" && args[1] === "list";
  return {
    ...actual,
    runGit: (cwd: string, args: readonly string[], options?: Git.RunGitOptions) => {
      if (listing(args)) holdThread();
      return actual.runGit(cwd, args, options);
    },
    runGitAsync: async (cwd: string, args: readonly string[], options?: Git.RunGitOptions & { input?: string }) => {
      if (listing(args)) {
        share.listings += 1;
        share.listed?.();
        // Git's own look at a worktree on the share never answers either, as when that worktree is not locked.
        if (share.gitHangs) return await Promise.withResolvers<never>().promise;
        await sleep(HANG_MS);
      }
      return await actual.runGitAsync(cwd, args, options);
    },
  };
});

const cleanups: Array<() => Promise<void> | void> = [];
afterEach(async () => {
  share.root = "\0";
  share.waiting = 0;
  share.listings = 0;
  share.holds = 0;
  share.gitHangs = false;
  share.lookedAt = undefined;
  share.listed = undefined;
  for (const cleanup of cleanups.splice(0).reverse()) await cleanup();
});

function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd, stdio: "ignore" });
}

/** A folder with a clone at `main`, its database, and a worktree of it at `gone` that Git removed. */
function cloneWithRemovedWorktree() {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-prune-share-")));
  cleanups.push(() => removeFolder(root));
  const main = join(root, "main");
  git(root, "init", "-q", "-b", "main", main);
  git(main, "commit", "-q", "--allow-empty", "-m", "base");
  const database = openRerailDatabase(join(root, "rerail.sqlite"));
  cleanups.push(() => { database.$client.close(); });
  const gone = join(root, "gone");
  git(main, "worktree", "add", "-q", "-b", "gone", gone);
  recordCheckout(database, main, "person");
  recordCheckout(database, gone, "person");
  git(main, "worktree", "remove", gone);
  const recorded = (): string[] => listRepositories(database).flatMap(repository => repository.checkouts.map(row => row.checkoutPath)).sort();
  return { root, main, gone, database, recorded };
}

async function settledWithin<T>(work: Promise<T>, ms: number): Promise<T | "still waiting"> {
  return await Promise.race([work, sleep(ms, "still waiting" as const)]);
}

/** Resolves as the next call to the share begins waiting. */
function nextLook(): Promise<void> {
  const { promise, resolve } = Promise.withResolvers<void>();
  share.lookedAt = resolve;
  return promise;
}

/** Resolves as the next Git worktree listing begins. */
function nextListing(): Promise<void> {
  const { promise, resolve } = Promise.withResolvers<void>();
  share.listed = resolve;
  return promise;
}

/**
 * `count` passes over `database`, as the daemon runs them, each given up once `giveUp` of it resolves; what they
 * forgot.
 */
async function passesGivingUp(
  database: RerailDatabase,
  count: number,
  giveUp: (pass: number) => Promise<unknown>,
): Promise<string[][]> {
  const unanswered: UnansweredLooks = { looking: undefined };
  const forgotten: string[][] = [];
  for (let pass = 0; pass < count; pass += 1) {
    const abort = new AbortController();
    const pruning = pruneCheckouts(database, { signal: abort.signal, unanswered });
    await giveUp(pass);
    abort.abort();
    forgotten.push(await pruning);
  }
  return forgotten;
}

describe("a pruning pass over a share that does not answer", () => {
  it("holds no thread while Git lists the clone's worktrees and a worktree it names does not answer", async () => {
    const { root, main, database, recorded } = cloneWithRemovedWorktree();
    git(main, "worktree", "add", "-q", "-b", "away", join(root, "share", "away"));
    const before = recorded();
    share.root = join(root, "share");
    const looked = nextLook();
    const abort = new AbortController();

    const pass = pruneCheckouts(database, { signal: abort.signal });
    await looked;
    abort.abort();

    const forgotten = await settledWithin(pass, HELD_BOUND_MS);
    expect(share.holds).toBe(0);
    expect(forgotten).toEqual([]);
    // Git answered, and the pass then waited on the worktree it names on the share, one call at a time.
    expect(share.waiting).toBe(1);
    expect(recorded()).toEqual(before);
  }, 10_000);

  it("waits for one recorded folder on the share at a time, and ends at once when it is stopped", async () => {
    const { root, main, database, recorded } = cloneWithRemovedWorktree();
    for (const name of ["away", "other"]) {
      const folder = join(root, "share", name);
      git(main, "worktree", "add", "-q", "-b", name, folder);
      recordCheckout(database, folder, "person");
    }
    const before = recorded();
    share.root = join(root, "share");
    const looked = nextLook();
    const abort = new AbortController();

    const pass = pruneCheckouts(database, { signal: abort.signal });
    await looked;
    // Flush microtasks and I/O turns so a parallel pass over both recorded share folders would have started its second look.
    await new Promise<void>(resolve => setImmediate(() => setImmediate(resolve)));
    expect(share.waiting).toBe(1);
    abort.abort();

    const forgotten = await settledWithin(pass, HELD_BOUND_MS);
    expect(share.holds).toBe(0);
    expect(forgotten).toEqual([]);
    expect(recorded()).toEqual(before);
  }, 10_000);

  it("forgets the removed worktree once the share answers again", async () => {
    const { root, main, gone, database, recorded } = cloneWithRemovedWorktree();
    git(main, "worktree", "add", "-q", "-b", "away", join(root, "share", "away"));

    expect(await pruneCheckouts(database)).toEqual([gone]);
    expect(recorded()).toEqual([main]);
  }, 10_000);

  it("asks the share nothing more while an earlier pass waits on it, however many recorded checkouts sit on it", async () => {
    const { root, main, database, recorded } = cloneWithRemovedWorktree();
    for (const name of ["one", "two", "three"]) {
      const away = join(root, "share", name);
      git(main, "worktree", "add", "-q", "-b", name, away);
      recordCheckout(database, away, "person");
    }
    const before = recorded();
    share.root = join(root, "share");
    const looked = nextLook();

    // Pass 0 aborts once it reaches the share (however long earlier local stats took); later passes return at once
    // while `unanswered.looking` is held.
    const giveUp = (pass: number): Promise<unknown> => (pass === 0 ? looked : Promise.resolve());
    expect(await passesGivingUp(database, 4, giveUp)).toEqual([[], [], [], []]);
    expect(share.waiting).toBe(1);
    expect(recorded()).toEqual(before);
  }, 10_000);

  it("runs Git once, and looks once at a locked worktree it lists on the share, while an earlier pass waits on it", async () => {
    const { root, main, database, recorded } = cloneWithRemovedWorktree();
    // Git's documentation suggests locking a worktree on a share, and Git does not look at a locked worktree's folder.
    const away = join(root, "share", "away");
    git(main, "worktree", "add", "-q", "-b", "away", away);
    git(main, "worktree", "lock", away);
    const before = recorded();
    share.root = join(root, "share");
    const looked = nextLook();

    // The first pass is given up once Git has answered and the pass waits on the worktree Git names on the share,
    // however long Git took. A pass given up before Git answered ends its Git, and the next pass rightly runs Git
    // again: with a fixed wait of Git's 1 s and 300 ms more, a loaded Windows runner gave up the first pass that early.
    const giveUp = (pass: number): Promise<unknown> => (pass === 0 ? looked : Promise.resolve());
    expect(await passesGivingUp(database, 3, giveUp)).toEqual([[], [], []]);
    expect(share.listings).toBe(1);
    expect(share.waiting).toBe(1);
    expect(recorded()).toEqual(before);
  }, 15_000);

  it("leaves one Git waiting on the share, however many passes run while it does", async () => {
    const { root, database, recorded } = cloneWithRemovedWorktree();
    const before = recorded();
    share.root = join(root, "share");
    share.gitHangs = true;
    const listed = nextListing();

    // Pass 0 aborts once Git's worktree listing has started waiting; later passes return at once while it waits.
    const giveUp = (pass: number): Promise<unknown> => (pass === 0 ? listed : Promise.resolve());
    expect(await passesGivingUp(database, 4, giveUp)).toEqual([[], [], [], []]);
    expect(share.listings).toBe(1);
    expect(recorded()).toEqual(before);
  }, 10_000);
});
