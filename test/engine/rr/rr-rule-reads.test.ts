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

const runnerCalls = vi.hoisted(() => ({ async: 0, sync: 0 }));
vi.mock("../../../src/engine/rr/rr-runner.js", async importOriginal => {
  const actual = await importOriginal<typeof import("../../../src/engine/rr/rr-runner.js")>();
  return {
    ...actual,
    describeRerailPoliciesOutcome: (...args: Parameters<typeof actual.describeRerailPoliciesOutcome>) => {
      runnerCalls.async += 1;
      return actual.describeRerailPoliciesOutcome(...args);
    },
    describeRerailPoliciesOutcomeSync: (...args: Parameters<typeof actual.describeRerailPoliciesOutcomeSync>) => {
      runnerCalls.sync += 1;
      return actual.describeRerailPoliciesOutcomeSync(...args);
    },
  };
});

let folder: string;

beforeEach(() => {
  runnerCalls.async = 0;
  runnerCalls.sync = 0;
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
 * Counts how many 25 ms timer ticks ran on this thread while `work` awaited: 0 if `work` blocked the event loop
 * synchronously, and positive if the event loop kept turning while the child ran.
 */
async function countEventLoopTicks(work: () => Promise<unknown>): Promise<number> {
  let ticks = 0;
  const timer = setInterval(() => { ticks += 1; }, 25);
  try {
    await work();
  } finally {
    clearInterval(timer);
  }
  return ticks;
}

describe("reading .rerail rule files", { timeout: 30_000 }, () => {
  it("in the daemon, answers a stalling rule file at once, keeps the event loop turning, and refuses it at the deadline", async () => {
    const reads = await ruleReads();
    reads.readRuleFilesInBackground();
    const path = stallingRule();
    const before = reads.ruleFilesGeneration();

    const [row] = reads.describeRuleFiles([path]);
    expect(row).toEqual({ path, ok: false, error: reads.READING_IN_BACKGROUND, beingRead: true });
    expect(reads.isBeingRead(row!)).toBe(true);
    expect(runnerCalls).toEqual({ async: 1, sync: 0 });

    let rows: RrDescription[] = [];
    const ticks = await countEventLoopTicks(async () => {
      rows = await reads.withRuleFilesRead(() => reads.describeRuleFiles([path]));
    });
    // The read went on in a child for the whole deadline; this thread answered its timer throughout.
    expect(ticks).toBeGreaterThanOrEqual(5);
    expect(rows).toEqual([{ path, ok: false, error: expect.stringContaining(`within ${DEADLINE_MS} ms, the limit for reading rule files`) }]);
    const afterFirst = reads.ruleFilesGeneration();
    expect(afterFirst).toBeGreaterThan(before);
    expect(runnerCalls).toEqual({ async: 1, sync: 0 });

    // Refused for its bytes: not read again while they stay as they are.
    expect(await reads.withRuleFilesRead(() => reads.describeRuleFiles([path]))).toEqual(rows);
    expect(runnerCalls).toEqual({ async: 1, sync: 0 });
    expect(reads.ruleFilesGeneration()).toBe(afterFirst);
  });

  it("in a command, stops a stalling engine at the deadline, and reads a file it was stopped on no more", async () => {
    const reads = await ruleReads();
    const path = stallingRule();

    const started = performance.now();
    const [row] = reads.describeRuleFiles([path]);
    const waited = performance.now() - started;
    expect(row).toEqual({ path, ok: false, error: expect.stringContaining(`within ${DEADLINE_MS} ms`) });
    expect(waited).toBeGreaterThanOrEqual(DEADLINE_MS - 100);
    expect(runnerCalls).toEqual({ async: 0, sync: 1 });

    // A catalog read again, as `rerail scan` reads one several times, costs the deadline once (no second child spawn).
    expect(reads.describeRuleFiles([path])).toEqual([row]);
    expect(runnerCalls).toEqual({ async: 0, sync: 1 });
  });
});
