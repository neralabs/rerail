/**
 * Shared Vitest mock state and module factories for the `CodeRuleBridge` test suite (`test/engine/code-rule/bridge/`).
 *
 * Kept free of runtime imports of the mocked modules (`node:child_process`, `node:fs/promises`, `git.js`,
 * `git-head-reader.js`, `git-crlf-reader.js`, `walk-read-buffers.js`) so each test file's hoisted `vi.mock(...)`
 * factory can import this module without creating a circular mock dependency.
 */
import type * as ChildProcess from "node:child_process";
import type { BigIntStats, Dirent, Stats } from "node:fs";
import type * as FileSystem from "node:fs/promises";
import { basename, dirname } from "node:path";
import type { Writable } from "node:stream";
import { type MockInstance, vi } from "vitest";
import type * as WalkReads from "../../../../../src/engine/code-rule/walk-read-buffers.js";
import type * as CrlfReader from "../../../../../src/engine/git-crlf-reader.js";
import type * as HeadReader from "../../../../../src/engine/git-head-reader.js";
import type * as Git from "../../../../../src/engine/git.js";

export const discovery = {
  reads: new Map<string, Array<() => Promise<void>>>(),
  directories: new Map<string, Array<() => Promise<void>>>(),
  /** Run before an `lstat` of the path, the first one first: a test can make a path look gone to the walk. */
  lstats: new Map<string, Array<() => Promise<void>>>(),
  /** Run after an `lstat` of the path has what it answers, the first one first: a test can hold a walk's look at a file. */
  looks: new Map<string, Array<() => Promise<void>>>(),
  /** Run before an `access` of the path, the first one first: a test can make a path look as Windows shows one being deleted. */
  accesses: new Map<string, Array<() => Promise<void>>>(),
  /** How many lstats, folder listings, file reads and attribute looks the walks asked for, for the tests that pin what a walk costs. */
  calls: { lstat: 0, opendir: 0, read: 0, access: 0 },
  /** Every listing in name order, as Windows lists a folder, where Linux lists it in an order of its own. */
  inNameOrder: false,
  /** A file handle about to open there, before any byte is read. */
  opens: new Map<string, Array<() => Promise<void>>>(),
  /** The modified and change time `lstat` gives a file, as a copy that keeps its source's times leaves where no change time is kept. */
  stamps: new Map<string, number>(),
  /**
   * The device and file ids each `lstat` of the path gives in turn, the last for every `lstat` after it (`standIn`): two
   * NTFS file ids past 2^53 that give one number.
   */
  ids: new Map<string, Array<{ dev: bigint; ino: bigint }>>(),
  /** The device and file ids every `stat` of a handle opened at the path gives. */
  openedIds: new Map<string, { dev: bigint; ino: bigint }>(),
};

/**
 * The arguments of every Git process Rerail started without blocking, for the tests that pin what a pass costs, a Git
 * command (`failing`) that is made to fail, by an option Git does not know, while it is set, and one (`hanging`, by
 * every argument it holds) that runs until it is ended instead: `cat-file --batch` waits for revisions on an input
 * nothing writes to. The next command holding `throwsNext` throws as it starts, as a spawn Node cannot make (ENOMEM) does.
 */
export const asyncGitCalls = {
  args: [] as string[][],
  failing: undefined as string | undefined,
  hanging: undefined as readonly string[] | undefined,
  throwsNext: undefined as string | undefined,
  /** Runs before each such Git process starts, with its arguments: what another process does to the checkout meanwhile. */
  before: undefined as ((args: readonly string[]) => void) | undefined,
};

/** The stdin of each `cat-file --batch` or `--batch-check` Rerail started without blocking, with its form, its writes counted ({@link batchWrites}). */
const batchInputs: Array<{ readonly form: string; readonly write: MockInstance<Writable["write"]>; readonly end: MockInstance<Writable["end"]> }> = [];

/**
 * Each `cat-file --batch` or `--batch-check` Rerail started so far: the argument that names its form, and the questions
 * of each write to its stdin, one list a write, written as text or bytes, for the tests that bound what a walk asks.
 */
export function batchWrites(): Array<{ readonly form: string; readonly writes: string[][] }> {
  return batchInputs.map(({ form, write, end }) => ({
    form,
    writes: [...write.mock.calls, ...end.mock.calls].map(([chunk]) => chunk as unknown)
      .map(chunk => (chunk instanceof Uint8Array ? Buffer.from(chunk).toString("utf8") : chunk))
      .filter((chunk): chunk is string => typeof chunk === "string" && chunk !== "")
      .map(chunk => chunk.split("\n").slice(0, -1)),
  }));
}

/**
 * The listings of a checkout's changed files a test makes late: the next walk listing (`gitModifiedOrUntrackedPaths`, or
 * `gitFirstSightListing` in the walk of the other worktrees) of each checkout in `late`, and the next listing asked again (`gitModifiedOrUntrackedListing`) of each in `lateAgain`,
 * once per entry, answer as a Git still at work at its time limit does, and start no Git. While `held` is set, each
 * listing asked again waits for it first; each of the next ones asked again takes the first hold left in `next`, names
 * its checkout to it and waits for its release; each then waits `delayMs` before it asks Git. `calls` names each
 * listing asked for, in order: `walk <checkout>` or `again <checkout>`; `asked` holds each listing asked again, in
 * order, with when the bridge asked for it and when it answered (`performance.now()`).
 */
export const listings = {
  late: [] as string[],
  lateAgain: [] as string[],
  held: undefined as Promise<void> | undefined,
  calls: [] as string[],
  next: [] as Array<{ asked(checkout: string): void; released: Promise<void> }>,
  delayMs: 0,
  asked: [] as Array<{ checkout: string; asked: number; answered: number | undefined }>,
};

/**
 * The checkout of each read of Git's files that runs now, `HEAD`'s (`readGitHead`) or the line-ending settings'
 * (`readGitCrlfPaths`), and of each listing of its index (`gitUnmergedReader`, `gitTrackedIgnoredReader`). Each of the
 * first two reads the checkout's `.git` entry to find its Git folders, through an `lstat` before the open on Windows
 * (`openNoFollow`), and a `HEAD` read checks the entry's owner with one, as Git does; a listing looks there for a
 * repository first.
 */
export const gitFileReads = (() => {
  const reading: string[] = [];
  return {
    reading,
    async during<T>(checkout: string, read: () => Promise<T>): Promise<T> {
      reading.push(checkout);
      try {
        return await read();
      } finally {
        reading.splice(reading.indexOf(checkout), 1);
      }
    },
  };
})();

/** How many reads of a checkout's `HEAD` (`readGitHead`) have ended, whether from Git's files or by asking Git. */
export const headReads = { count: 0 };
/** For each path in it, the next file handles opened there call these, in turn, once closed (`readEnded`). */
export const closedReads = new Map<string, Array<() => void>>();
/** For each path in it, the times every `lstat` there reports in place of the file's own (`holdTimes`). */
export const heldTimes = new Map<string, { mtimeMs: number; ctimeMs: number; mtime: Date; ctime: Date }>();
/** How many of the next Git reads run, in Git's place, a program that stays until it is ended, as a Git still at work does. */
export const heldGit = { reads: 0, started: undefined as (() => void) | undefined };
/** How many of the files a walk read were made into text (`LentBytes.text`), for the tests that pin what a walk keeps. */
export const decodedReads = { count: 0 };
/** Each buffer a file read filled while `watching`, by `readFile` or a file handle's `read`, for what a walk allocates. */
export const readBuffers = { watching: false, seen: new Set<ArrayBufferLike>() };
/**
 * For each read of `readGitBlobGroups`, the bytes of each group it handed over, in order. While `bytes` is set, a group
 * holds that many before it is handed over, in place of its caller's bound; `asked` is the largest bound a caller gave.
 * Once a group's verdicts are made, the first of `between` runs, as another process that acts on the checkout before
 * Git answers the next group.
 */
export const blobGroups = { bytes: undefined as number | undefined, asked: 0, held: [] as number[][], between: [] as Array<() => void> };

/** The nanoseconds `lstat` with `bigint` gives for a time it gives without as `ms`: its whole seconds, then the rest. */
function nanosecondsOf(ms: number): bigint {
  const seconds = Math.floor(ms / 1_000);
  return BigInt(seconds) * 1_000_000_000n + BigInt(Math.round((ms - seconds * 1_000) * 1e6));
}

function timesAs(times: { mtimeMs: number; ctimeMs: number }, exact: boolean): object {
  if (!exact) return times;
  const mtimeNs = nanosecondsOf(times.mtimeMs);
  const ctimeNs = nanosecondsOf(times.ctimeMs);
  return { ...times, mtimeNs, ctimeNs, mtimeMs: mtimeNs / 1_000_000n, ctimeMs: ctimeNs / 1_000_000n };
}

function idsAs(id: { dev: bigint; ino: bigint }, exact: boolean): object {
  return exact ? id : { dev: Number(BigInt.asUintN(64, id.dev)), ino: Number(BigInt.asUintN(64, id.ino)) };
}

/**
 * `info`, what `lstat` gave for `path`, with what a case set there: the times `heldTimes` holds, else the stamp
 * `discovery.stamps` holds as both times, and the next ids `discovery.ids` holds. A read with `bigint` gets each time as
 * the nanoseconds that a read without it gives as those milliseconds, and the ids whole; any other read gets each id as
 * the number Node gives for it, which rounds an id past 2^53. Node fills a stat with `bigint` from signed 64-bit numbers
 * and one without from unsigned ones, so an id given here as negative, an id past 2^63, reaches the other as positive.
 */
function standIn<Info extends Stats | BigIntStats>(path: string, info: Info): Info {
  const at = discovery.stamps.get(path);
  const times = heldTimes.get(path) ?? (at === undefined ? undefined : { mtimeMs: at, ctimeMs: at });
  const ids = discovery.ids.get(path);
  const id = ids !== undefined && ids.length > 1 ? ids.shift() : ids?.[0];
  if (times === undefined && id === undefined) return info;
  const exact = typeof info.ino === "bigint";
  const standing = Object.create(Object.getPrototypeOf(info) as object) as Info;
  return Object.assign(standing, info, times === undefined ? {} : timesAs(times, exact), id === undefined ? {} : idsAs(id, exact));
}

export function mockGitHeadReader(actual: typeof HeadReader): typeof HeadReader {
  return {
    ...actual,
    readGitHead: async (...args: Parameters<typeof actual.readGitHead>) => {
      try {
        return await gitFileReads.during(args[0], () => actual.readGitHead(...args));
      } finally {
        headReads.count += 1;
      }
    },
  };
}

export function mockGitCrlfReader(actual: typeof CrlfReader): typeof CrlfReader {
  return {
    ...actual,
    readGitCrlfPaths: (...args: Parameters<typeof actual.readGitCrlfPaths>) => gitFileReads.during(args[0], () => actual.readGitCrlfPaths(...args)),
  };
}

export function mockChildProcess(actual: typeof ChildProcess) {
  // `git.ts` starts the Git of each read that does not block through `spawn`, with `-C <checkout>`; any other process
  // goes through unchanged.
  // The option Git does not know goes before a `--`, past which Git takes every argument for a path.
  const withUnknownOption = (args: readonly string[]): string[] => {
    const end = args.includes("--") ? args.indexOf("--") : args.length;
    return [...args.slice(0, end), "--no-such-option", ...args.slice(end)];
  };
  const spawn = (...call: Parameters<typeof actual.spawn>) => {
    if (Array.isArray(call[1]) && call[1].includes("-C")) {
      const args = call[1] as readonly string[];
      if (asyncGitCalls.throwsNext !== undefined && args.includes(asyncGitCalls.throwsNext)) {
        asyncGitCalls.throwsNext = undefined;
        throw new Error("spawn ENOMEM");
      }
      const fails = asyncGitCalls.failing !== undefined && args.includes(asyncGitCalls.failing);
      const hangs = asyncGitCalls.hanging?.every(part => args.includes(part)) === true;
      const forwarded = hangs ? [...args.slice(0, args.indexOf("-C") + 2), "cat-file", "--batch"] : fails ? withUnknownOption(args) : [...args];
      call[1] = forwarded;
      asyncGitCalls.args.push(forwarded);
      asyncGitCalls.before?.(forwarded);
      if (heldGit.reads > 0) {
        heldGit.reads -= 1;
        call[0] = process.execPath;
        call[1] = ["-e", "setTimeout(() => {}, 30_000)", "--", ...forwarded];
      }
    }
    return (actual.spawn as (...forwarded: unknown[]) => ReturnType<typeof actual.spawn>)(...call);
  };
  // `heldGit.started` is called once a held program has been started in Git's place, so a test waits for that start.
  const spawnTold = (...call: Parameters<typeof actual.spawn>) => {
    const held = heldGit.reads;
    const child = spawn(...call);
    if (heldGit.reads < held) heldGit.started?.();
    const form = Array.isArray(call[1]) ? (call[1] as readonly string[]).find(arg => arg.startsWith("--batch")) : undefined;
    if (form !== undefined && child.stdin !== null) batchInputs.push({ form, write: vi.spyOn(child.stdin, "write"), end: vi.spyOn(child.stdin, "end") });
    return child;
  };
  return { ...actual, spawn: spawnTold };
}

export function mockFsPromises(actual: typeof FileSystem) {
  return {
    ...actual,
    readFile: async (...args: Parameters<typeof actual.readFile>) => {
      const contents = await actual.readFile(...args);
      if (readBuffers.watching && Buffer.isBuffer(contents)) readBuffers.seen.add(contents.buffer);
      return contents;
    },
    open: async (...args: Parameters<typeof actual.open>) => {
      await discovery.opens.get(String(args[0]))?.shift()?.();
      const handle = await actual.open(...args);
      const closed = closedReads.get(String(args[0]))?.shift();
      if (closed !== undefined) {
        const close = handle.close.bind(handle);
        handle.close = async () => {
          await close();
          closed();
        };
      }
      // A path in `discovery.openedIds` gives those ids to every `stat` of a handle opened there (`idsAs`).
      const opened = discovery.openedIds.get(String(args[0]));
      if (opened !== undefined) {
        const stat = handle.stat.bind(handle);
        handle.stat = (async (...options: Parameters<typeof stat>) => {
          const info = await stat(...options);
          return Object.assign(Object.create(Object.getPrototypeOf(info) as object) as typeof info, info, idsAs(opened, typeof info.ino === "bigint"));
        }) as typeof handle.stat;
      }
      if (!readBuffers.watching) return handle;
      // Every form of `read` passes through unchanged; only the buffer it fills is noted.
      const read = handle.read.bind(handle) as (...call: unknown[]) => ReturnType<typeof handle.read>;
      handle.read = ((...call: unknown[]) => {
        if (Buffer.isBuffer(call[0])) readBuffers.seen.add(call[0].buffer);
        return read(...call);
      }) as typeof handle.read;
      return handle;
    },
    opendir: async (...args: Parameters<typeof actual.opendir>) => {
      discovery.calls.opendir += 1;
      await discovery.directories.get(String(args[0]))?.shift()?.();
      const listing = await actual.opendir(...args);
      if (!discovery.inNameOrder) return listing;
      const entries: Dirent[] = [];
      for await (const entry of listing) entries.push(entry);
      entries.sort((left, right) => (left.name < right.name ? -1 : 1));
      return { async *[Symbol.asyncIterator]() { yield* entries; } } as unknown as Awaited<ReturnType<typeof actual.opendir>>;
    },
    access: async (...args: Parameters<typeof actual.access>) => {
      discovery.calls.access += 1;
      await discovery.accesses.get(String(args[0]))?.shift()?.();
      await actual.access(...args);
    },
    // Each call is counted, and first runs the hook a case set for its path in `discovery.lstats`, but for the `.git`
    // entry of a checkout a reader of Git's files reads meanwhile (`gitFileReads`): that reader's look, which on
    // Windows comes before it opens the entry, is no walk's look at it. A path in `heldTimes` reports
    // the earlier `lstat`'s times whole; one in `discovery.stamps` reports its stamp as both its modified and change
    // time. A path in both keeps its held times: a stamp sets only the two numbers, so it would leave `mtime` and
    // `ctime` disagreeing with them. No case sets both: each case sets one map, and the clean-up after each case empties
    // both. A path in `discovery.ids` gives its next ids (`standIn`).
    lstat: (async (...args: Parameters<typeof actual.lstat>) => {
      if (basename(String(args[0])) !== ".git" || !gitFileReads.reading.includes(dirname(String(args[0])))) {
        discovery.calls.lstat += 1;
        await discovery.lstats.get(String(args[0]))?.shift()?.();
      }
      const info = await actual.lstat(...args);
      await discovery.looks.get(String(args[0]))?.shift()?.();
      return standIn(String(args[0]), info);
    }) as typeof actual.lstat,
    // A test can make Windows hold a folder for a moment (holdRemovals).
    rm: vi.fn(actual.rm),
  };
}

export function mockWalkReadBuffers(actual: typeof WalkReads): typeof WalkReads {
  /** A walk's read held once its bytes are in and the file closed (`discovery.reads`), each copy made into text counted. */
  class HeldReadBuffers extends actual.WalkReadBuffers {
    override async lend<T>(absolute: string, size: number, use: (read: WalkReads.LentBytes) => Promise<T>): Promise<T> {
      discovery.calls.read += 1;
      return await super.lend(absolute, size, async read => {
        await discovery.reads.get(absolute)?.shift()?.();
        return await use({ bytes: read.bytes, text: () => countedText(read) });
      });
    }
  }
  function countedText(read: WalkReads.LentBytes): string {
    decodedReads.count += 1;
    return read.text();
  }
  return { ...actual, WalkReadBuffers: HeldReadBuffers };
}

export function mockGit(actual: typeof Git): typeof Git {
  /** Takes `checkout` out of `list` once, and says whether it was there. */
  const taken = (list: string[], checkout: string): boolean => {
    const at = list.indexOf(checkout);
    if (at >= 0) list.splice(at, 1);
    return at >= 0;
  };
  /** `read`, with the checkout of each of its listings named in `gitFileReads` while it runs. */
  const markedReader = <T>(read: Git.GitIndexReader<T>): Git.GitIndexReader<T> => Object.assign(
    (...args: Parameters<typeof read>) => gitFileReads.during(args[0], () => read(...args)),
    { retain: (roots: ReadonlySet<string>) => read.retain(roots), forget: (roots: ReadonlySet<string>) => read.forget(roots) },
  );
  return {
    ...actual,
    gitUnmergedReader: () => markedReader(actual.gitUnmergedReader()),
    gitTrackedIgnoredReader: () => markedReader(actual.gitTrackedIgnoredReader()),
    gitModifiedOrUntrackedPaths: async (checkout: string, options?: Git.GitReadOptions) => {
      listings.calls.push(`walk ${checkout}`);
      return taken(listings.late, checkout) ? undefined : await actual.gitModifiedOrUntrackedPaths(checkout, options);
    },
    gitFirstSightListing: async (checkout: string, head: string | undefined, options?: Git.GitReadOptions): Promise<Git.FirstSightListing> => {
      listings.calls.push(`walk ${checkout}`);
      return taken(listings.late, checkout) ? { changed: undefined, byHead: undefined } : await actual.gitFirstSightListing(checkout, head, options);
    },
    gitModifiedOrUntrackedListing: async (checkout: string, options?: Git.GitReadOptions): Promise<Git.ChangedPathsListing> => {
      listings.calls.push(`again ${checkout}`);
      const asked = { checkout, asked: performance.now(), answered: undefined as number | undefined };
      listings.asked.push(asked);
      try {
        const next = listings.next.shift();
        next?.asked(checkout);
        await next?.released;
        await listings.held;
        if (listings.delayMs > 0) await new Promise(resolve => setTimeout(resolve, listings.delayMs));
        return taken(listings.lateAgain, checkout) ? { ended: "timed-out" } : await actual.gitModifiedOrUntrackedListing(checkout, options);
      } finally {
        asked.answered = performance.now();
      }
    },
    readGitBlobGroups: (cwd, changes, take, options) => {
      const held: number[] = [];
      blobGroups.held.push(held);
      blobGroups.asked = Math.max(blobGroups.asked, options.groupBytes);
      return actual.readGitBlobGroups(cwd, changes, (group, answered) => {
        const blobs = new Map(group);
        held.push(blobBytes(blobs));
        take(blobs, answered);
        // The group is lent only for the call. A bridge that saves its map or its blobs to judge later finds neither.
        for (const blob of blobs.values()) blob.fill(0);
        blobs.clear();
        blobGroups.between.shift()?.();
      }, { ...options, groupBytes: blobGroups.bytes ?? options.groupBytes });
    },
  };
}

function blobBytes(blobs: ReadonlyMap<string, Buffer>): number {
  return [...blobs.values()].reduce((sum, blob) => sum + blob.length, 0);
}

export function resetBridgeMocks(): void {
  asyncGitCalls.hanging = undefined;
  asyncGitCalls.failing = undefined;
  asyncGitCalls.throwsNext = undefined;
  listings.late.length = 0;
  listings.lateAgain.length = 0;
  listings.held = undefined;
  listings.next.length = 0;
  listings.delayMs = 0;
  listings.asked.length = 0;
  listings.calls.length = 0;
  closedReads.clear();
  heldTimes.clear();
  discovery.reads.clear();
  discovery.directories.clear();
  discovery.lstats.clear();
  discovery.looks.clear();
  discovery.accesses.clear();
  discovery.calls = { lstat: 0, opendir: 0, read: 0, access: 0 };
  discovery.inNameOrder = false;
  discovery.opens.clear();
  discovery.stamps.clear();
  discovery.ids.clear();
  discovery.openedIds.clear();
  heldGit.reads = 0;
  heldGit.started = undefined;
  asyncGitCalls.before = undefined;
  batchInputs.length = 0;
  readBuffers.watching = false;
  readBuffers.seen.clear();
  blobGroups.bytes = undefined;
  blobGroups.asked = 0;
  blobGroups.held.length = 0;
  blobGroups.between.length = 0;
}
