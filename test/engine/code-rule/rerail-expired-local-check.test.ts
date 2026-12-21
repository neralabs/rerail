import { mkdtemp, readFile, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";
import type { AuditAttributed, AuditInput, AuditRecorder, AuditResult } from "../../../src/engine/audit/audit.js";
import type { RuleSteerDelivery, SteerMetadata } from "../../../src/engine/code-rule/code-rule.js";
import type { CodeRuleDslCatalog, RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { bundledCodeRuleDslDirectory } from "../../../src/engine/code-rule/code-rule-compile.js";
import { NativeCodeRuleEnforcer } from "../../../src/engine/code-rule/code-rule-enforcer.js";
import { testCodeRuleCatalog } from "../../support/repository-rules.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { droppedSteers } from "../../support/steers.js";

/**
 * The checkout's only file-local worker: each run it is given waits until the case lets it end, then finds `assert` on
 * the first line of each file it was given.
 */
const worker = vi.hoisted(() => ({ gate: Promise.withResolvers<void>(), runs: [] as (readonly string[])[] }));

// The pool every session's file-local checks share, with that one worker, and a queue wait of 0 ms in place of the
// machine's: a check asked while the worker runs waits past its deadline at once.
vi.mock("../../../src/engine/rr/rr-local-pool.js", async importOriginal => {
  const actual = await importOriginal<typeof import("../../../src/engine/rr/rr-local-pool.js")>();
  const { PoolMemory } = await import("../../../src/engine/rr/rr-run-slots.js");
  const session = {
    lost: undefined,
    forget: () => undefined,
    close: async () => undefined,
    async run(_root: string, run: { readonly inputFiles?: readonly string[] }) {
      worker.runs.push(run.inputFiles ?? []);
      await worker.gate.promise;
      const findings = (run.inputFiles ?? []).map(path => ({
        policy: "no-assert", clause: "Assert", code: "assert", message: "avoid assert", path, line: 1,
        span: { startByte: 0, endByte: 8, startLine: 0, startColumn: 0, endLine: 0, endColumn: 8 }, tag: null, parameters: {}, fix: null,
      }));
      return { status: "completed" as const, files: findings.length, wallMs: 1, peakRssBytes: 1024, failures: [], findings };
    },
  };
  return { ...actual, LOCAL_POOL: new actual.RrLocalPool(() => session, new PoolMemory(), () => 1, () => 0) };
});

const roots: string[] = [];
afterEach(async () => {
  worker.gate = Promise.withResolvers<void>();
  worker.runs.length = 0;
  while (roots.length > 0) await removeFolder(roots.pop()!);
});

/** Who a write's change is attributed to, and why its text could not be read after it, where it could not. */
interface WriteBatch {
  readonly mode?: "log";
  readonly attributed?: AuditAttributed;
  readonly readError?: string;
}

/**
 * An enforcer of session `sessionId` in ai-output scope over a new checkout whose one `.rerail` rule is file-local, its
 * audits and steers recorded, and its writes of a file: each puts `generatedText` on disk, then reports the edit.
 */
async function rerailEnforcer(sessionId: string, delivery: Omit<RuleSteerDelivery, "requestSteer"> = {}) {
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-expired-local-")));
  roots.push(root);
  const capabilitiesPath = join(root, "capabilities.json");
  await writeFile(capabilitiesPath, await readFile(join(bundledCodeRuleDslDirectory(), "capabilities.json")));
  const json = testCodeRuleCatalog([], capabilitiesPath);
  const rule: RerailRuleEntry = {
    id: "no-assert", fileLocal: true, placement: [{ folder: "", mode: "steer" }], files: [], config: null,
    documents: [{ path: join(root, "no-assert.rerail"), scope: { include: ["**/*.py"], exclude: [], text: [] }, language: "python" }],
    provenance: { ruleId: "no-assert", revision: 1, payloadHash: "hash", source: { kind: "pack", id: "rr", packId: "rr" }, repositoryKey: "repository", checkoutPath: root, placement: [] },
  };
  const catalog: CodeRuleDslCatalog = {
    get status() { return json.status; },
    snapshot: () => ({ ...json.snapshot(), rerailRules: [rule] }),
    provenance: () => json.provenance(),
    quarantined: () => json.quarantined(),
    refresh: () => json.refresh(),
  };
  const audits: (AuditInput & { result?: AuditResult })[] = [];
  const recorder: AuditRecorder = {
    start: input => String(audits.push({ ...input })),
    finish: (auditId, result) => { audits[Number(auditId) - 1]!.result = result; },
    progress: () => undefined,
    interrupt: () => undefined,
  };
  const steers: (SteerMetadata | undefined)[] = [];
  const enforcer = new NativeCodeRuleEnforcer(catalog, {
    workspaceRoot: root, audits: recorder, scope: "ai-output", mode: "steer",
    steerDelivery: { ...delivery, requestSteer: async (_sessionId, _delivery, _content, metadata) => { steers.push(metadata); } },
  });
  await enforcer.openWorkspace(sessionId);
  const write = async (path: string, revision: number, generatedText: string, previousText = "", batch: WriteBatch = {}) => {
    await writeFile(join(root, path), generatedText);
    const edit = batch.readError === undefined ? { generatedText } : { readError: batch.readError };
    await enforcer.auditGeneratedEdits(sessionId, {
      revision, checkpoints: ["edit"], edits: [{ path, language: "python", previousText, ...edit }],
      ...(batch.mode === undefined ? {} : { mode: batch.mode }),
      ...(batch.attributed === undefined ? {} : { attributed: batch.attributed }),
    });
  };
  return { enforcer, audits, steers, write };
}

it("steers a .rerail finding of an edit whose file-local check outwaited the busy worker, with no other write of the file", async () => {
  const { enforcer, audits, steers, write } = await rerailEnforcer("expired-local");
  try {
    // b.py's check takes the worker; a.py's waits behind it past its deadline and its audit ends with that gap.
    await write("b.py", 1, "assert x\n");
    await write("a.py", 2, "assert x\n");
    await vi.waitFor(() => expect(audits.map(audit => [audit.paths, audit.result?.status])).toEqual([[["b.py"], undefined], [["a.py"], "completed"]]));
    worker.gate.resolve();
    await vi.waitFor(() => expect(steers.map(steer => [steer?.revision, steer?.scope, steer?.ruleIds])).toEqual([[1, ["b.py"], ["no-assert"]], [2, ["a.py"], ["no-assert"]]]));
    expect(worker.runs).toEqual([["b.py"], ["a.py"]]);
  } finally {
    worker.gate.resolve();
    await enforcer.close();
  }
});

// The agent's write of a.py steers; another agent's session writes the file, and the runtime drops that steer. Each
// event reads the rules before its own check. At the agent's next write of a.py that reading checks nothing: the write's
// own check reports the line and steers at its revision. A write whose text could not be read back runs no check, and a
// change no agent made is the repository's to check, so either leaves the dropped steer to that reading, which checks
// the line again and steers it at the file's revision then.
it.each([
  { write: "the agent's write", batch: {}, runs: 2 },
  { write: "the agent's write it could not read back", batch: { readError: "a.py is locked" }, runs: 2 },
  { write: "a change no agent made", batch: { attributed: { attribution: "unattributed" } }, runs: 3 },
  { write: "a log check without attribution", batch: { mode: "log" }, runs: 3 },
] as const)("checks a.py once per check owed at $write after its steer was dropped", async ({ batch, runs }) => {
  worker.gate.resolve();
  const drops = droppedSteers();
  const { enforcer, steers, write } = await rerailEnforcer("written-again", drops);
  try {
    await write("a.py", 1, "assert x\n");
    await vi.waitFor(() => expect(steers).toHaveLength(1));
    // The runtime advances the file's revision before the next batch reads the rules.
    const revision = 3;
    drops.drop(steers[0], revision);
    await write("a.py", revision, "assert x\ny = 2\n", "assert x\n", batch);
    const checked = Array.from({ length: runs }, () => ["a.py"]);
    await vi.waitFor(() => expect([steers.map(steer => steer?.revision), worker.runs]).toEqual([[1, 3], checked]));
  } finally {
    await enforcer.close();
  }
});
