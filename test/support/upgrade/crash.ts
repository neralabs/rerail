/**
 * Crash points for the upgrade path's property tests. Every call that changes the file system is a point where the
 * process can die (a kill, a power cut, a full disk). {@link crashes} counts them in a run, and makes the run die at
 * one of them: the call there throws {@link Crash}, and so does every later one, so no cleanup a real death would skip
 * (a `finally` removing a temporary file) runs. A write that dies may have put part of its text down first, as a
 * write cut off before its sync can.
 *
 * The test file must spy on `node:fs` (`vi.mock("node:fs", { spy: true })`), so every module's imports of it are the
 * spies this replaces.
 */
import type * as Fs from "node:fs";
import { vi, type MockInstance } from "vitest";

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

/** An `openSync` that only reads changes nothing. */
function opensToRead(args: readonly unknown[], readOnly: number): boolean {
  const flags = args[1];
  return flags === undefined || flags === "r" || flags === "rs" || flags === "sr" || flags === readOnly;
}

/** One run's crash points, by the call each was. */
export interface CrashRecord {
  readonly points: string[];
  /** Whether the run died. */
  readonly died: boolean;
}

/**
 * Runs `run` with the file system changes of `fs` (the spied `node:fs`) counted, dying at point `at` (0-based) when
 * it is given. A write that dies with `partial` puts the first half of its text down first. Returns what `run`
 * returned (undefined when it died) and the points it passed.
 */
export async function crashes<T>(
  fs: typeof Fs,
  run: () => Promise<T> | T,
  { at, partial = false }: { at?: number; partial?: boolean } = {},
): Promise<{ result: T | undefined; record: CrashRecord }> {
  const actual = await vi.importActual<typeof Fs>("node:fs");
  const points: string[] = [];
  let died = false;
  const spies: MockInstance[] = [];
  for (const name of CHANGES) {
    // The spied module's calls, typed loosely: each spy stands for one of `CHANGES`, whose arguments are passed through.
    const spy = vi.mocked(fs[name]) as unknown as MockInstance<(...args: unknown[]) => unknown>;
    const original = actual[name] as (...args: unknown[]) => unknown;
    spy.mockImplementation((...args: unknown[]) => {
      if (name === "openSync" && opensToRead(args, actual.constants.O_RDONLY)) return original(...args);
      if (died) throw new Crash(`after the crash: ${name}`);
      const index = points.length;
      points.push(`${name}(${String(args[0])})`);
      if (at === index) {
        died = true;
        if (partial) writePart(name, args, original);
        throw new Crash(`crash at point ${index}: ${name}(${String(args[0])})`);
      }
      return original(...args);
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
  }
}

/** Puts the first half of a dying write's text down, as a write cut off before its sync can leave it. */
function writePart(name: Change, args: readonly unknown[], original: (...args: unknown[]) => unknown): void {
  if (name !== "writeFileSync" && name !== "writeSync" && name !== "appendFileSync") return;
  const data = args[1];
  if (typeof data !== "string" && !(data instanceof Uint8Array)) return;
  original(args[0], data.slice(0, Math.floor(data.length / 2)), ...args.slice(2));
}
