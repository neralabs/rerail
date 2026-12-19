/**
 * Filesystem fault points for the upgrade path's property tests. {@link crashes} counts intercepted synchronous
 * `node:fs` calls and throws {@link Crash} at one of them and at later intercepted calls, so intercepted cleanup
 * cannot keep writing. A failing write may put down a prefix of its text first.
 *
 * Only the sync calls in `CHANGES` and `openSync` reads inside `reads` (excluding `.git/` folders) are modelled. When
 * `reads` is non-empty, calls touching only paths outside `reads` or under `.git/` (and fd calls on file descriptors
 * opened outside `reads` or by unmodelled read-only opens) are not crash points and pass through even after a crash.
 * Completed calls are treated as durable and renames as atomic; async/native-addon writes, SQLite WAL, fsync ordering,
 * concurrent writers and real process kills or power loss are not modelled.
 *
 * The test file must spy on `node:fs` (`vi.mock("node:fs", { spy: true })`), so every module's imports of it are the
 * spies this replaces.
 */
import type * as Fs from "node:fs";
import { join } from "node:path";
import { vi, type MockInstance } from "vitest";
import { DEAD_PID } from "../processes/daemon-home.js";

/** What a run that died at a crash point throws, there and at every later change. */
export class Crash extends Error {
  override readonly name = "Crash";
}

/** The `node:fs` calls that change the file system. */
const CHANGES = [
  "appendFileSync",
  "copyFileSync",
  "cpSync",
  "fchmodSync",
  "chmodSync",
  "linkSync",
  "mkdirSync",
  "mkdtempSync",
  "openSync",
  "renameSync",
  "rmSync",
  "rmdirSync",
  "symlinkSync",
  "truncateSync",
  "unlinkSync",
  "writeFileSync",
  "writeSync",
] as const;

type Change = (typeof CHANGES)[number];

/** Whether an `openSync` only reads: no flag that writes, creates, truncates or appends. */
function opensToRead(args: readonly unknown[], constants: typeof Fs.constants): boolean {
  const flags = args[1];
  if (flags === undefined || flags === "r" || flags === "rs" || flags === "sr") return true;
  return typeof flags === "number" && (flags & (constants.O_WRONLY | constants.O_RDWR | constants.O_CREAT | constants.O_TRUNC | constants.O_APPEND)) === 0;
}

/** One run's crash points, by the call each was. */
export interface CrashRecord {
  readonly points: string[];
  /** Whether the run died. */
  readonly died: boolean;
}

/** Normalized POSIX-style path without trailing slash, for cross-platform root checks. */
const normalizedPath = (path: string): string => path.replaceAll("\\", "/").replace(/\/+$/u, "");

/** Whether `target` is inside one of `roots` and outside any `.git/` folder. */
function inRoots(target: unknown, roots: readonly string[]): boolean {
  if (typeof target !== "string") return false;
  const path = normalizedPath(target);
  return roots.some(root => {
    const base = normalizedPath(root);
    return (path === base || path.startsWith(`${base}/`)) && !path.includes("/.git/");
  });
}

const TWO_PATH_CHANGES = new Set<Change>(["copyFileSync", "cpSync", "linkSync", "renameSync", "symlinkSync"]);
const FD_CHANGES = new Set<Change>(["appendFileSync", "fchmodSync", "writeFileSync", "writeSync"]);

/**
 * Runs `run` with the file system changes of `fs` (the spied `node:fs`) counted, dying at point `at` (0-based) when
 * it is given; a read of a file under one of `reads` (outside `.git/`) is a point too. When `reads` is non-empty,
 * calls touching only paths outside `reads` or under `.git/` (such as the test runner's own ambient temp home, plus fd
 * operations on descriptors opened there) pass through uncounted even after a crash, so cold-vs-warm runner caches do
 * not shift crash indices. A write that dies with `partial` puts the first half of its text down first. Returns what
 * `run` returned (undefined when it died) and the points it passed.
 */
export async function crashes<T>(
  fs: typeof Fs,
  run: () => Promise<T> | T,
  { at, partial = false, reads = [] }: { at?: number; partial?: boolean; reads?: readonly string[] } = {},
): Promise<{ result: T | undefined; record: CrashRecord }> {
  const actual = await vi.importActual<typeof Fs>("node:fs");
  const points: string[] = [];
  let died = false;
  const untrackedFds = new Set<number>();
  const spies: MockInstance[] = [];
  for (const name of CHANGES) {
    // The spied module's calls, typed loosely: each spy stands for one of `CHANGES`, whose arguments are passed through.
    const spy = vi.mocked(fs[name]) as unknown as MockInstance<(...args: unknown[]) => unknown>;
    const original = actual[name] as (...args: unknown[]) => unknown;
    spy.mockImplementation((...args: unknown[]) => {
      if (reads.length > 0) {
        if (FD_CHANGES.has(name) && typeof args[0] === "number" && untrackedFds.has(args[0])) {
          return original(...args);
        }
        const outside = typeof args[0] === "string" && !inRoots(args[0], reads) && !(TWO_PATH_CHANGES.has(name) && inRoots(args[1], reads));
        if (outside) {
          const result = original(...args);
          if (name === "openSync" && typeof result === "number") untrackedFds.add(result);
          return result;
        }
      }
      // A read changes nothing, so dying at it is dying at the next change; yet a read of the state's own files (not its
      // Git folder) is a moment between two changes no `node:fs` call marks (a database transaction), so it counts.
      if (name === "openSync" && opensToRead(args, actual.constants) && !inRoots(args[0], reads)) {
        const result = original(...args);
        if (typeof result === "number") untrackedFds.add(result);
        return result;
      }
      if (died) throw new Crash(`after the crash: ${name}`);
      const index = points.length;
      points.push(`${name}(${String(args[0])})`);
      if (at === index) {
        died = true;
        if (partial) writePart(name, args, original);
        throw new Crash(`crash at point ${index}: ${name}(${String(args[0])})`);
      }
      const result = original(...args);
      if (name === "openSync" && typeof result === "number") untrackedFds.delete(result);
      return result;
    });
    spies.push(spy);
  }
  try {
    const result = await run();
    return { result, record: { points, died } };
  } catch (error) {
    if (!died) throw error;
    return { result: undefined, record: { points, died } };
  } finally {
    for (const spy of spies) spy.mockRestore();
    if (died) for (const folder of reads) gone(actual, folder);
  }
}

/**
 * What a process that died leaves under `folder`, made to name a process that is gone, as a real death's does: this
 * test's process lives on, so each temporary file named by its pid (`<name>.<pid>.<uuid>.tmp`) is renamed to name
 * {@link DEAD_PID}, and each record holding `"pid":<its pid>` (an upgrade or lock record) names it instead.
 */
function gone(fs: typeof Fs, folder: string): void {
  for (const entry of fs.readdirSync(folder, { withFileTypes: true })) {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) {
      if (entry.name !== ".git") gone(fs, path);
      continue;
    }
    if (!entry.isFile()) continue;
    const renamed = entry.name.replace(new RegExp(`\\.${process.pid}\\.([0-9a-f-]{36})\\.tmp$`, "u"), `.${DEAD_PID}.$1.tmp`);
    if (renamed !== entry.name) fs.renameSync(path, join(folder, renamed));
    else if (fs.statSync(path).size < 4096) {
      const text = fs.readFileSync(path, "utf8");
      const named = text.replaceAll(`"pid":${process.pid}`, `"pid":${DEAD_PID}`);
      if (named !== text) fs.writeFileSync(path, named);
    }
  }
}

/** Puts the first half of a dying write's text down, as a write cut off before its sync can leave it. */
function writePart(name: Change, args: readonly unknown[], original: (...args: unknown[]) => unknown): void {
  if (name !== "writeFileSync" && name !== "writeSync" && name !== "appendFileSync") return;
  const data = args[1];
  if (typeof data !== "string" && !(data instanceof Uint8Array)) return;
  original(args[0], data.slice(0, Math.floor(data.length / 2)), ...args.slice(2));
}
