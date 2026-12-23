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
 * The checkout's only file-local worker: each run it is given waits until the case lets it end, then finds each line
 * that starts with `assert` in each file it was given, as the file is on disk.
 */
const worker = vi.hoisted(() => ({ gate: Promise.withResolvers<void>(), runs: [] as (readonly string[])[] }));

// The pool every session's file-local checks share, with that one worker, and a queue wait of 0 ms in place of the
// machine's: a check asked while the worker runs waits past its deadline at once.
vi.mock("../../../src/engine/rr/rr-local-pool.js", async importOriginal => {
  const actual = await importOriginal<typeof import("../../../src/engine/rr/rr-local-pool.js")>();
  const { PoolMemory } = await import("../../../src/engine/rr/rr-run-slots.js");
  const { readFileSync } = await import("node:fs");
  const { join } = await import("node:path");
  const asserts = (root: string, path: string) => {
    let startByte = 0;
    return readFileSync(join(root, path), "utf8").split(/(?<=\n)/u).flatMap((line, startLine) => {
      const at = startByte;
      startByte += Buffer.byteLength(line);
      const endColumn = line.trimEnd().length;
      if (!line.startsWith("assert")) return [];
      return [{
        policy: "no-assert", clause: "Assert", code: "assert", message: "avoid assert", path, line: startLine + 1,
        span: { startByte: at, endByte: at + endColumn, startLine, startColumn: 0, endLine: startLine, endColumn }, tag: null, parameters: {}, fix: null,
      }];
    });
  };
  const session = {
    lost: undefined,
    forget: () => undefined,
    close: async () => undefined,
    async run(root: string, run: { readonly inputFiles?: readonly string[] }) {
      worker.runs.push(run.inputFiles ?? []);
      await worker.gate.promise;
      const findings = (run.inputFiles ?? []).flatMap(path => asserts(root, path));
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
  return { root, enforcer, audits, steers, write };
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

// Another session's evaluator checked a tie, `assert t` below the session's text, that this session took as its own at
// revision 2; that check's steer reached this session in the file-local lane. The session's next write, or another
// program's `import os` above, drops the steer before the agent hears it, or the agent hears it. An earlier steer of the
// session's, of `assert x`, may have reached the agent before the tie.
it.each([
  { after: "the session's next write drops its steer", heard: false, steered: [[3, [1, 2]]] },
  { after: "another program's change drops its steer", heard: false, steered: [[3, [2]]] },
  { after: "the agent hears its steer", heard: false, steered: [] },
  { after: "another program's change drops its steer", heard: true, steered: [[1, [1]], [3, [3]]] },
] as const)("says a tie's .rerail line once after $after, an earlier steer heard: $heard", async ({ after, heard, steered }) => {
  worker.gate.resolve();
  const drops = droppedSteers();
  const { root, enforcer, steers, write } = await rerailEnforcer("tied", drops);
  try {
    const before = heard ? "x = 1\nassert x\n" : "x = 1\n";
    if (heard) await write("a.py", 1, before, "x = 1\n");
    await enforcer.settleUnwaitedChecks();
    const tied = `${before}assert t\n`;
    await writeFile(join(root, "a.py"), tied);
    await enforcer.adoptEdits("tied", { revision: 2, edits: [{ path: "a.py", language: "python", previousText: before, generatedText: tied }] });
    // The tie's steer as this session's runtime holds it, dropped as the file's revision 3 comes.
    const tie = { revision: 2, scope: ["a.py"], lane: "rr-local" };
    if (after === "another program's change drops its steer") await writeFile(join(root, "a.py"), `import os\n${tied}`);
    if (after !== "the agent hears its steer") drops.drop(tie, 3);
    if (after === "the session's next write drops its steer") await write("a.py", 3, `${tied}assert y\n`, tied);
    enforcer.turnEnded();
    await enforcer.settleGeneratedEdits();
    await enforcer.settleUnwaitedChecks();
    expect(steers.map(steer => [steer?.revision, steer?.generatedEdit?.violations.map(item => item.span?.startLine)])).toEqual(steered);
  } finally {
    await enforcer.close();
  }
});
