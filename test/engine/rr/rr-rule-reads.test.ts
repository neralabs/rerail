/**
 * How this process has the engine read `.rerail` rule files (`rr-rule-reads.ts`): a command waits for the engine, and
 * the daemon never does on its thread. The engine stalls on a rule file as its child never answers: a preload the
 * child inherits (`NODE_OPTIONS`) holds its main thread before it reads anything, as an engine that never ends a
 * file holds it, whatever the engine reads, so the describe's deadline ends it.
 */
import { mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { RrDescription } from "../../../src/engine/rr/rr-runner.js";
import type * as RuleReadsModule from "../../../src/engine/rr/rr-rule-reads.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

type RuleReads = typeof RuleReadsModule;

/** The describe's deadline in these tests: long enough for a child to start, short enough for the test. */
const DEADLINE_MS = 3_000;

let folder: string;

beforeEach(() => {
  folder = realpathSync(mkdtempSync(join(tmpdir(), "rr-rule-reads-")));
  vi.stubEnv("RERAIL_RR_DESCRIBE_DEADLINE_MS", String(DEADLINE_MS));
  // Each test with the module's state as a process starts with it: a command's, until it reads in the background.
  vi.resetModules();
});

afterEach(() => {
  vi.unstubAllEnvs();
  removeFolderSync(folder);
});

/**
 * A rule file the engine is stalled on: any file, read by a child held before it reads (the preload the child inherits
 * through `NODE_OPTIONS`, which leaves every other process alone).
 */
function stallingRule(): string {
  const preload = join(folder, "stall-rr-child.cjs");
  writeFileSync(preload, "if (process.argv.some(arg => /rr-child\\.[jt]s$/u.test(arg))) Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0);\n");
  vi.stubEnv("NODE_OPTIONS", [process.env.NODE_OPTIONS, `--require ${JSON.stringify(preload)}`].filter(Boolean).join(" "));
  const path = join(folder, "stalls.rerail");
  writeFileSync(path, '.policy "stalls" revision 1\n');
  return path;
}

/** The module afresh (`vi.resetModules`): its readings and whether it reads in the background are process-wide state. */
async function ruleReads(): Promise<RuleReads> {
  return await import("../../../src/engine/rr/rr-rule-reads.js");
}

/**
 * The longest the event loop went without running a 25 ms timer while `work` ran: a real timer, as what is measured is
 * whether this thread's own event loop kept turning while a child process held the engine.
 */
async function longestStall(work: () => Promise<unknown>): Promise<number> {
  let last = performance.now();
  let longest = 0;
  const timer = setInterval(() => {
    const now = performance.now();
    longest = Math.max(longest, now - last);
    last = now;
  }, 25);
  try {
    await work();
  } finally {
    clearInterval(timer);
  }
  return Math.max(longest, performance.now() - last);
}

describe("reading .rerail rule files", { timeout: 30_000 }, () => {
  it("in the daemon, answers a stalling rule file at once, keeps the event loop turning, and refuses it at the deadline", async () => {
    const reads = await ruleReads();
    reads.readRuleFilesInBackground();
    const path = stallingRule();
    const before = reads.ruleFilesGeneration();

    const started = performance.now();
    const [row] = reads.describeRuleFiles([path]);
    expect(row).toEqual({ path, ok: false, error: reads.READING_IN_BACKGROUND, beingRead: true });
    expect(reads.isBeingRead(row!)).toBe(true);
    expect(performance.now() - started).toBeLessThan(1_000);

    let rows: RrDescription[] = [];
    const stall = await longestStall(async () => {
      rows = await reads.withRuleFilesRead(() => reads.describeRuleFiles([path]));
    });
    // The read went on in a child for the whole deadline; this thread answered its timer throughout.
    expect(stall).toBeLessThan(1_000);
    expect(rows).toEqual([{ path, ok: false, error: expect.stringContaining(`within ${DEADLINE_MS} ms, the limit for reading rule files`) }]);
    expect(reads.ruleFilesGeneration()).toBeGreaterThan(before);

    // Refused for its bytes: not read again while they stay as they are.
    const again = performance.now();
    expect(await reads.withRuleFilesRead(() => reads.describeRuleFiles([path]))).toEqual(rows);
    expect(performance.now() - again).toBeLessThan(1_000);
  });

  it("in a command, waits for the engine at most the deadline, and reads a file it was stopped on no more", async () => {
    const reads = await ruleReads();
    const path = stallingRule();

    const started = performance.now();
    const [row] = reads.describeRuleFiles([path]);
    const waited = performance.now() - started;
    expect(row).toEqual({ path, ok: false, error: expect.stringContaining(`within ${DEADLINE_MS} ms`) });
    expect(waited).toBeGreaterThanOrEqual(DEADLINE_MS - 100);
    expect(waited).toBeLessThan(DEADLINE_MS + 10_000);

    // A catalog read again, as `rerail scan` reads one several times, costs the deadline once.
    const again = performance.now();
    expect(reads.describeRuleFiles([path])).toEqual([row]);
    expect(performance.now() - again).toBeLessThan(1_000);
  });
});
