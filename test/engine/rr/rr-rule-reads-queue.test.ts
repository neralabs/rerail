/**
 * The daemon's background reads of rule files (`rr-rule-reads.ts`): queued, `READS_AT_ONCE` children at a time, and a
 * read the engine was stopped on at its deadline read again after a pause, since the machine's load may have stopped
 * it, before the stop is kept until the files change. The engine's describe is stood in for, each call answered when
 * the test says, so what runs at once and what is asked again is seen exactly.
 */
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { RrDescribed, RrDescription } from "../../../src/engine/rr/rr-runner.js";
import type * as RuleReadsModule from "../../../src/engine/rr/rr-rule-reads.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { runProgram } from "../../support/processes/run-program.js";
import { gitRepository } from "../../support/repository-setup.js";

/** Each describe the module under test started, with the answer the test gives it. */
const describes = vi.hoisted(() => [] as { paths: string[]; answer: (described: RrDescribed) => void }[]);

vi.mock("../../../src/engine/rr/rr-runner.js", async importOriginal => ({
  ...await importOriginal<object>(),
  describeRerailPoliciesOutcome: (paths: string[]) => {
    const { promise, resolve } = Promise.withResolvers<RrDescribed>();
    describes.push({ paths, answer: resolve });
    return promise;
  },
}));

let folder: string;

beforeEach(() => {
  folder = realpathSync(mkdtempSync(join(tmpdir(), "rr-rule-reads-queue-")));
  describes.splice(0);
  // The module's readings, queue and mode are process-wide: each test starts with them as a daemon starts.
  vi.resetModules();
});

afterEach(() => {
  vi.useRealTimers();
  removeFolderSync(folder);
});

/** The module afresh, reading in the background as the daemon does. */
async function daemonReads(): Promise<typeof RuleReadsModule> {
  const reads = await import("../../../src/engine/rr/rr-rule-reads.js");
  reads.readRuleFilesInBackground();
  return reads;
}

/** A rule file named `name`, in the folder `checkout` (a checkout's rules, say) of this test's folder, made where missing. */
function ruleFile(name: string, checkout = "rules"): string {
  mkdirSync(join(folder, checkout), { recursive: true });
  const path = join(folder, checkout, `${name}.rerail`);
  writeFileSync(path, `.policy "${name}" revision 1\n`);
  return path;
}

/** The engine's reading of the rule at `path`, as it states one it accepts. */
function reading(path: string, sha256: string): RrDescription {
  return {
    path, ok: true, id: "rule", revision: 1, description: null, mode: "log", language: null,
    scope: { include: [], exclude: [], text: [], toolCalls: false, calls: null },
    codes: [], tests: 0, violations: [], options: [], listOptions: [], anyOption: false, runSettings: [], optionTakes: [],
    files: [{ path, sha256 }],
  };
}

const STOPPED = "the engine did not finish reading it within 60000 ms";

/** Lets the module's promise chains run: an answer lands, and the next queued read starts (no timer is faked but setTimeout). */
async function settle(): Promise<void> {
  const { promise, resolve } = Promise.withResolvers<void>();
  setImmediate(resolve);
  await promise;
}

describe("the daemon's background reads of rule files", () => {
  it("forget both finished and outstanding readings when Git prunes a worktree", async () => {
    const reads = await daemonReads();
    const { openRerailDatabase } = await import("../../../src/engine/storage/database.js");
    const { recordCheckout, pruneCheckouts } = await import("../../../src/engine/catalog/repository-registry.js");
    const main = gitRepository(join(folder, "main"));
    const root = join(folder, "linked");
    const git = (...args: string[]) => runProgram("git", ["worktree", ...args], { cwd: main });
    git("add", "-q", "--detach", root);
    const rules = (): string[] => ["ready", "pending"].map(name => ruleFile(name, join("linked", ".rerail", "rules")));
    const paths = rules();
    const rows = paths.map(path => reading(path, reads.ruleFileSha256(path)!));
    for (const path of paths) reads.describeRuleFiles([path]);
    describes[0]!.answer({ rows: [rows[0]!], stopped: null });
    await settle();
    expect(reads.describeRuleFiles(paths).map(reads.isBeingRead)).toEqual([false, true]);

    const db = openRerailDatabase(join(folder, "rerail.sqlite"));
    try {
      recordCheckout(db, main, "person");
      recordCheckout(db, root, "person");
      git("remove", "--force", root);
      expect(await pruneCheckouts(db)).toEqual([root]);
    } finally {
      db.$client.close();
    }
    describes[1]!.answer({ rows: [rows[1]!], stopped: null });
    await settle();
    git("add", "-q", "--detach", root);
    // Identical bytes would validate either of the previous checkout's readings.
    expect(reads.describeRuleFiles(rules()).map(reads.isBeingRead)).toEqual([true, true]);
  });

  it("run one read at a time for a folder, and READS_AT_ONCE in all, the next starting as one ends", async () => {
    const reads = await daemonReads();
    expect(reads.READS_AT_ONCE).toBe(3);
    const [a1, a2] = ["a1", "a2"].map(name => ruleFile(name, "a"));
    const [b, c, d] = ["b", "c", "d"].map(name => ruleFile(name, name));
    for (const path of [a1!, a2!, b!, c!, d!]) expect(reads.describeRuleFiles([path])).toEqual([{ path, ok: false, error: reads.READING_IN_BACKGROUND, beingRead: true }]);
    // One of folder a's, then b's and c's: d waits for a child, a2 for a1.
    expect(describes.map(({ paths: asked }) => asked)).toEqual([[a1], [b], [c]]);

    describes[0]!.answer({ rows: [reading(a1!, reads.ruleFileSha256(a1!)!)], stopped: null });
    await settle();
    // The child a1 had goes to a2, asked before d; d waits for a child again.
    expect(describes.map(({ paths: asked }) => asked)).toEqual([[a1], [b], [c], [a2]]);
    expect(reads.describeRuleFiles([a1!])).toEqual([reading(a1!, reads.ruleFileSha256(a1!)!)]);

    describes[1]!.answer({ rows: [reading(b!, reads.ruleFileSha256(b!)!)], stopped: null });
    await settle();
    expect(describes.map(({ paths: asked }) => asked)).toEqual([[a1], [b], [c], [a2], [d]]);
  });

  // A daemon restarted with two checkouts whose rule folders each read to the deadline, and a session in a third.
  it("start a folder's read at once while two other folders' reads run to their deadline and wait to read again", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout"] });
    const reads = await daemonReads();
    const slow = [ruleFile("x1", "slow-1"), ruleFile("x2", "slow-1"), ruleFile("y1", "slow-2"), ruleFile("y2", "slow-2")];
    for (const path of slow) reads.describeRuleFiles([path]);
    expect(describes.map(({ paths: asked }) => asked)).toEqual([[slow[0]], [slow[2]]]);

    const third = ruleFile("z", "third");
    reads.describeRuleFiles([third]);
    expect(describes.map(({ paths: asked }) => asked)).toEqual([[slow[0]], [slow[2]], [third]]);

    // Each slow read stops at its deadline: its folder's next read starts, and its read again queues behind that one.
    describes[0]!.answer({ rows: [{ path: slow[0]!, ok: false, error: STOPPED }], stopped: "deadline" });
    describes[1]!.answer({ rows: [{ path: slow[2]!, ok: false, error: STOPPED }], stopped: "deadline" });
    await settle();
    await vi.advanceTimersByTimeAsync(reads.DEADLINE_RETRY_PAUSES_MS[0]!);
    expect(describes.map(({ paths: asked }) => asked)).toEqual([[slow[0]], [slow[2]], [third], [slow[1]], [slow[3]]]);
    // The third folder's read is answered however long the others take.
    describes[2]!.answer({ rows: [reading(third, reads.ruleFileSha256(third)!)], stopped: null });
    await settle();
    expect(reads.describeRuleFiles([third])).toEqual([reading(third, reads.ruleFileSha256(third)!)]);
    // Its child is free, but each slow folder still reads one file at a time.
    expect(describes).toHaveLength(5);
  });

  it("read again, after a pause, a file the engine was stopped on at its deadline, answering the stop meanwhile", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout"] });
    const reads = await daemonReads();
    const path = ruleFile("slow");
    const sha256 = reads.ruleFileSha256(path)!;
    reads.describeRuleFiles([path]);
    describes[0]!.answer({ rows: [{ path, ok: false, error: STOPPED }], stopped: "deadline" });
    await settle();
    const generation = reads.ruleFilesGeneration();
    // The stop is answered at once while the pause runs, and no child reads the file.
    expect(reads.describeRuleFiles([path])).toEqual([{ path, ok: false, error: STOPPED }]);
    expect(describes).toHaveLength(1);

    await vi.advanceTimersByTimeAsync(reads.DEADLINE_RETRY_PAUSES_MS[0]!);
    expect(describes.map(({ paths: asked }) => asked)).toEqual([[path], [path]]);
    describes[1]!.answer({ rows: [reading(path, sha256)], stopped: null });
    await settle();
    expect(reads.ruleFilesGeneration()).toBeGreaterThan(generation);
    expect(reads.describeRuleFiles([path])).toEqual([reading(path, sha256)]);
  });

  it("keep a deadline stop once every pause is spent, until the file changes", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout"] });
    const reads = await daemonReads();
    const path = ruleFile("hangs");
    reads.describeRuleFiles([path]);
    for (const [attempt, pause] of [...reads.DEADLINE_RETRY_PAUSES_MS, 600_000].entries()) {
      describes[attempt]!.answer({ rows: [{ path, ok: false, error: STOPPED }], stopped: "deadline" });
      await settle();
      await vi.advanceTimersByTimeAsync(pause);
    }
    expect(describes).toHaveLength(reads.DEADLINE_RETRY_PAUSES_MS.length + 1);
    expect(reads.describeRuleFiles([path])).toEqual([{ path, ok: false, error: STOPPED }]);
    expect(describes).toHaveLength(reads.DEADLINE_RETRY_PAUSES_MS.length + 1);

    writeFileSync(path, '.policy "hangs" revision 2\n');
    expect(reads.describeRuleFiles([path])).toEqual([{ path, ok: false, error: reads.READING_IN_BACKGROUND, beingRead: true }]);
    expect(describes).toHaveLength(reads.DEADLINE_RETRY_PAUSES_MS.length + 2);
  });

  it("keep a memory stop at once: the same file read again would most likely take as much", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout"] });
    const reads = await daemonReads();
    const path = ruleFile("large");
    reads.describeRuleFiles([path]);
    describes[0]!.answer({ rows: [{ path, ok: false, error: "its memory passed" }], stopped: "memory" });
    await settle();
    await vi.advanceTimersByTimeAsync(600_000);
    expect(describes).toHaveLength(1);
  });
});
