/**
 * How this process has the engine read `.rerail` rule files (`describeRr`): in a child process each time
 * (`rr-runner.ts`), within the describe's deadline (`describeBudgets`). A command waits for the child: it has nothing
 * else to answer. The daemon answers every repository's hooks, its dashboard and its health probe on one thread, so it
 * never waits there for a child (`readRuleFilesInBackground`): a file it has no reading of yet is answered as being
 * read while a child reads it, and once that reading is in, `ruleFilesGeneration` moves on, and every catalog built
 * from rule files is read again (`loadRuleCatalog`). A caller that can wait, such as a session's rules being built,
 * waits for the readings its own read asked for and no others (`withRuleFilesRead`).
 *
 * The daemon's reads queue by the folder they read (`folderOf`: a checkout's rules, a pack's), one read at a time for
 * each, and `READS_AT_ONCE` children at a time in all: each child reads on every core, and a cold start asks for every
 * installed pack at once, which would push reads that each take seconds past their deadline. A folder whose reads run
 * to their deadline holds one child, never another folder's turn: a session in another checkout waits for its own
 * reads alone.
 *
 * A reading holds while the bytes of the files it came from stay as they were: a rule the engine read, those of the
 * rule file and of each file it includes; a rule it refused, those of the rule file. A file the engine was stopped on
 * (past the describe's deadline or memory) is not read again while its bytes, and those of the files read with it, stay
 * as they were, in a command too: one rule file costs the deadline once, not at every catalog read. In the daemon a
 * deadline stop may be the machine's load rather than the file, so it is read again after a pause
 * (`DEADLINE_RETRY_PAUSES_MS`), the stop answered meanwhile, before it is kept for good.
 *
 * Every file is fingerprinted here (`ruleFileSha256`) without waiting on it: a named pipe, or anything else that is not
 * a regular file of at most `MAX_RULE_FILE_BYTES`, has no fingerprint, so it never holds the daemon's thread.
 */
import { createHash } from "node:crypto";
import { closeSync, constants, fstatSync, openSync, readFileSync, type Stats } from "node:fs";
import { dirname, sep } from "node:path";
import { checkoutRecords } from "../catalog/checkouts/checkout-removal.js";
import { MAX_RULE_FILE_BYTES } from "../catalog/rule-documents.js";
import { diskRuleFileReads, type RuleFileReads } from "../catalog/watch/rule-file-reads.js";
import type { RrDescription } from "../native/native.js";
import { describeRerailPoliciesOutcome, describeRerailPoliciesOutcomeSync, type RrDescribed } from "./rr-runner.js";

/** The bytes of each file a reading came from, by path, as a SHA-256 in hex; undefined where the file could not be read. */
type Digests = ReadonlyMap<string, string | undefined>;

/** A file's reading, and the bytes it holds for. */
interface Reading {
  readonly row: RrDescription;
  readonly digests: Digests;
}

/** Why a file the daemon is reading in the background has no reading yet: a catalog leaves its rule out until it has. */
export const READING_IN_BACKGROUND = "Rerail is still reading this rule file; its rules apply once that read is done";

/**
 * The row of a file the daemon is reading in the background (`describeRuleFiles`): no refusal of the file, so a rule it
 * holds is left out as being read (`isBeingRead`), never as a broken rule, until the read lands.
 */
interface BeingRead {
  readonly path: string;
  readonly ok: false;
  readonly error: typeof READING_IN_BACKGROUND;
  readonly beingRead: true;
}

/** Whether `row` says its file is being read in the background rather than refused. */
export function isBeingRead(row: RrDescription): boolean {
  return !row.ok && "beingRead" in row && row.beingRead === true;
}

/** How many times `withRuleFilesRead` reads again after waiting: a file edited during each read is left as being read. */
const READ_ROUNDS = 3;

/** How many children read rule files for the daemon at once, each for another folder (`folderOf`). */
export const READS_AT_ONCE = 3;

/**
 * The pauses before the daemon reads again a batch the engine was stopped on at the describe's deadline, one per read
 * again: after the last, the stop is kept until the files change.
 */
export const DEADLINE_RETRY_PAUSES_MS: readonly number[] = [5_000, 30_000];

let background = false;
/** The readings kept, by path: in a command only those of files the engine was stopped on, in the daemon every one. */
const readings = new Map<string, Reading>();
checkoutRecords(readings);
/** The files being read in the background, each with the end of its read (it never rejects). */
const reading = new Map<string, Promise<void>>();
checkoutRecords(reading);
/**
 * The daemon's reads not started yet, by the folder they read (`folderOf`), each folder's oldest first; the folders in
 * the order their next read gets a turn. A folder whose read runs (`busy`) starts no other until it ends.
 */
const queued = new Map<string, (() => Promise<void>)[]>();
const busy = new Set<string>();
let running = 0;
let generation = 0;
/** The reads a read under `withRuleFilesRead` asked for, while it runs. */
let asked: Set<Promise<void>> | undefined;

/** A cached rule file digest, held while its stat stamp matches. */
interface CachedRuleDigest {
  readonly dev: number;
  readonly ino: number;
  readonly size: number;
  readonly mtimeMs: number;
  readonly ctimeMs: number;
  readonly digest: string;
}

/** Maximum number of rule file digests kept in memory. */
const MAX_CACHED_DIGESTS = 4096;

/** Margin beyond coarse filesystem timestamp ticks before trusting a file's stat stamp. */
const RACY_STAMP_MS = 2_000;

/**
 * Cached digests keyed by rule file path, in LRU order. This module is their one owner: `ruleFileSha256` ends an entry
 * when its file's stat stamp changes or the file cannot be read, and a removed checkout ends the entries of the rule
 * files inside it.
 */
const cachedDigests = new Map<string, CachedRuleDigest>();
checkoutRecords(cachedDigests);

function readableRule(info: Stats): boolean {
  return info.isFile() && info.size <= MAX_RULE_FILE_BYTES;
}

function stampMatches(cached: CachedRuleDigest, info: Stats): boolean {
  return (
    cached.dev === info.dev &&
    cached.ino === info.ino &&
    cached.size === info.size &&
    cached.mtimeMs === info.mtimeMs &&
    cached.ctimeMs === info.ctimeMs
  );
}

function stampSettled(info: Stats, readStartedAtMs: number): boolean {
  const cutoff = readStartedAtMs - RACY_STAMP_MS;
  return info.mtimeMs <= cutoff && info.ctimeMs <= cutoff;
}

function keepDigest(path: string, info: Stats, digest: string): void {
  cachedDigests.delete(path);
  if (cachedDigests.size >= MAX_CACHED_DIGESTS) {
    const oldest = cachedDigests.keys().next().value;
    if (oldest !== undefined) cachedDigests.delete(oldest);
  }
  cachedDigests.set(path, {
    dev: info.dev,
    ino: info.ino,
    size: info.size,
    mtimeMs: info.mtimeMs,
    ctimeMs: info.ctimeMs,
    digest,
  });
}

/**
 * The SHA-256 of the file at `path` in hex, or undefined when it cannot be read, is no regular file or is larger than
 * `MAX_RULE_FILE_BYTES`: opened without waiting and checked before it is read, so a named pipe at a rule file's path
 * or an include's never holds the calling thread. Unchanged settled regular files reuse their cached digest by stat
 * stamp (`dev`, `ino`, `size`, `mtimeMs`, `ctimeMs`, read through `diskRuleFileReads`) so repeat Edit/Write checks avoid
 * re-reading and re-hashing them.
 */
export function ruleFileSha256(path: string): string | undefined {
  const cached = cachedDigests.get(path);
  if (cached !== undefined) {
    try {
      const info = diskRuleFileReads().stat(path);
      if (!readableRule(info)) {
        cachedDigests.delete(path);
        return undefined;
      }
      if (stampMatches(cached, info)) {
        cachedDigests.delete(path);
        cachedDigests.set(path, cached);
        return cached.digest;
      }
      cachedDigests.delete(path);
    } catch {
      cachedDigests.delete(path);
      return undefined;
    }
  }
  return readRuleDigest(path);
}

function readRuleDigest(path: string): string | undefined {
  let descriptor: number;
  try {
    descriptor = openSync(path, constants.O_RDONLY | (constants.O_NONBLOCK ?? 0));
  } catch {
    cachedDigests.delete(path);
    return undefined;
  }
  try {
    const readStartedAt = Date.now();
    const info = fstatSync(descriptor);
    if (!readableRule(info)) {
      cachedDigests.delete(path);
      return undefined;
    }
    const digest = createHash("sha256").update(readFileSync(descriptor)).digest("hex");
    if (stampSettled(info, readStartedAt)) keepDigest(path, info, digest);
    return digest;
  } catch {
    cachedDigests.delete(path);
    return undefined;
  } finally {
    closeSync(descriptor);
  }
}

/** {@link ruleFileSha256} through a freshness check's `reads`: kept while the daemon's watch reports no change to the file. */
export function ruleFileDigest(path: string, reads: RuleFileReads): string | undefined {
  return reads.derived("sha256", path, ruleFileSha256);
}

/** `ruleFileSha256`, each file read once per call however many readings name it. */
function digests(): (path: string) => string | undefined {
  const known = new Map<string, string | undefined>();
  return path => {
    if (!known.has(path)) known.set(path, ruleFileSha256(path));
    return known.get(path);
  };
}

/** The bytes `paths` hold now. */
function digestsOf(paths: readonly string[], digest: (path: string) => string | undefined): Digests {
  return new Map(paths.map(path => [path, digest(path)] as const));
}

/**
 * What `described`, a describe of `paths` begun when they held `before`, leaves kept: every row the engine was stopped
 * on, for the bytes of all of `paths`; in the daemon, each other row too, for the bytes of the rule file as
 * asked and, of a reading, of each file the engine read it from. Gives the readings kept for a stop, by path.
 */
function keep(paths: readonly string[], described: RrDescribed, before: Digests, owner?: Promise<void>): Map<string, Reading> {
  const stops = new Map<string, Reading>();
  paths.forEach((path, at) => {
    // A checkout removed during the read may already have a new read at the same path.
    if (owner !== undefined && reading.get(path) !== owner) return;
    const row: RrDescription = described.rows[at] ?? { path, ok: false, error: "the engine gave no reading of it" };
    if (described.stopped !== null) {
      const kept = { row, digests: before };
      readings.set(path, kept);
      stops.set(path, kept);
    } else if (owner !== undefined) {
      readings.set(path, { row, digests: new Map<string, string | undefined>([[path, before.get(path)], ...(row.ok ? row.files.map(file => [file.path, file.sha256] as const) : [])]) });
    }
  });
  return stops;
}

/** The deepest folder that holds every one of `paths`: the folder a read of them reads, the key it queues under. */
function folderOf(paths: readonly string[]): string {
  const [first, ...rest] = paths.map(path => dirname(path).split(sep));
  const common = rest.reduce((shared, segments) => {
    let length = 0;
    while (length < shared.length && shared[length] === segments[length]) length += 1;
    return shared.slice(0, length);
  }, first!);
  return common.join(sep);
}

/**
 * Starts the queued reads there is room for: one at a time for each folder, `READS_AT_ONCE` in all. Each folder that
 * starts one goes to the back of the line, so every folder waiting gets its turn before any gets a second.
 */
function startQueued(): void {
  for (const [folder, reads] of queued) {
    if (running >= READS_AT_ONCE) return;
    if (busy.has(folder)) continue;
    const read = reads.shift()!;
    queued.delete(folder);
    if (reads.length > 0) queued.set(folder, reads);
    running += 1;
    busy.add(folder);
    void read().finally(() => {
      running -= 1;
      busy.delete(folder);
      startQueued();
    });
  }
}

/**
 * After a deadline stop (`stops`, the readings kept for it): `paths` read again after the pause of `attempt`, those whose
 * kept stop still holds (none was read again meanwhile, nor did its files change); none after the last pause.
 */
function readAgainLater(paths: readonly string[], stops: ReadonlyMap<string, Reading>, attempt: number): void {
  const pause = DEADLINE_RETRY_PAUSES_MS[attempt - 1];
  if (pause === undefined) return;
  setTimeout(() => {
    const digest = digests();
    const again = paths.filter(path => {
      const kept = readings.get(path);
      return kept === stops.get(path) && !reading.has(path) && [...kept!.digests].every(([file, sha256]) => digest(file) === sha256);
    });
    if (again.length > 0) readInBackground(again, attempt + 1);
  }, pause).unref();
}

/**
 * Reads `paths` in a child, off this thread, once their folder's turn comes (`startQueued`): each is answered as being
 * read until it lands, then kept (`keep`), and `ruleFilesGeneration` moves on so every catalog read from them is read
 * again. `attempt` counts the reads of a batch the engine was stopped on at its deadline (`readAgainLater`), which
 * queues at the back of its own folder's reads.
 */
function readInBackground(paths: readonly string[], attempt = 1): void {
  const { promise: done, resolve } = Promise.withResolvers<void>();
  for (const path of paths) reading.set(path, done);
  const folder = folderOf(paths);
  queued.set(folder, [...(queued.get(folder) ?? []), async () => {
    try {
      // A checkout can disappear while this read waits for its turn.
      const current = paths.filter(path => reading.get(path) === done);
      if (current.length === 0) return;
      const before = digestsOf(current, digests());
      const described = await describeRerailPoliciesOutcome(current);
      const stops = keep(current, described, before, done);
      if (described.stopped === "deadline" && stops.size > 0) readAgainLater([...stops.keys()], stops, attempt);
    } catch (error) {
      // A child that could not be started at all (no folder for it) keeps nothing: the next read of the files tries again.
      process.stderr.write(`rerail: could not read ${paths.length === 1 ? paths[0] : `${paths.length} rule files`}: ${error instanceof Error ? error.message : String(error)}\n`);
    } finally {
      for (const path of paths) if (reading.get(path) === done) reading.delete(path);
      generation += 1;
      resolve();
    }
  }]);
  startQueued();
}

/**
 * From now on this process reads rule files off its thread, as the daemon does: `describeRuleFiles` never waits for a
 * child. A command never calls it.
 */
export function readRuleFilesInBackground(): void {
  background = true;
}

/** Moves on each time a background read lands: a catalog read from rule files before then is read again. */
export function ruleFilesGeneration(): number {
  return generation;
}

/**
 * What each of `paths` states of itself (`describeRr`), one row per path in the order given: a kept reading where its
 * files are unchanged; else, in a command, the engine's answer, waited for; in the daemon, a row saying it is being read
 * (`isBeingRead`), its read queued unless it is already being read.
 */
export function describeRuleFiles(paths: readonly string[]): RrDescription[] {
  const digest = digests();
  const found = new Map<string, RrDescription>();
  for (const path of paths) {
    const kept = readings.get(path);
    if (kept !== undefined && [...kept.digests].every(([file, sha256]) => digest(file) === sha256)) found.set(path, kept.row);
  }
  const missing = [...new Set(paths.filter(path => !found.has(path)))];
  if (missing.length > 0 && !background) {
    const before = digestsOf(missing, digest);
    const described = describeRerailPoliciesOutcomeSync(missing);
    keep(missing, described, before);
    missing.forEach((path, at) => found.set(path, described.rows[at] ?? { path, ok: false, error: "the engine gave no reading of it" }));
  } else if (missing.length > 0) {
    const unread = missing.filter(path => !reading.has(path));
    if (unread.length > 0) readInBackground(unread);
    for (const path of missing) {
      asked?.add(reading.get(path)!);
      const row: BeingRead = { path, ok: false, error: READING_IN_BACKGROUND, beingRead: true };
      found.set(path, row);
    }
  }
  return paths.map(path => found.get(path)!);
}

/**
 * `read()`, run again once the background reads it asked for have landed, until it asks for none (at most
 * `READ_ROUNDS` times): what it gives then was read from every rule file's reading. Waits for no other read, so a rule
 * file of another repository that the engine is slow on holds up nothing here. In a command it runs `read` once.
 */
export async function withRuleFilesRead<T>(read: () => T): Promise<T> {
  for (let round = 1; ; round += 1) {
    const outer = asked;
    const mine = new Set<Promise<void>>();
    asked = mine;
    let value: T;
    try {
      value = read();
    } finally {
      asked = outer;
    }
    if (mine.size === 0 || round === READ_ROUNDS) return value;
    await Promise.all(mine);
  }
}
