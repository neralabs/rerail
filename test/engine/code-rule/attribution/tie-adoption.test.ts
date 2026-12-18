/**
 * A tie's other claimant takes the tied text as its own in its evaluator (docs/attribution-registry.md, "Evaluators stay
 * per session"): the native workspace holds it from then on, so a rule that reads other files reads the tie's change,
 * not the text the session's own last edit of the file left there.
 */
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";
import { SqliteAuditStore } from "../../../../src/engine/audit/audit-store.js";
import type { SteerMetadata } from "../../../../src/engine/code-rule/code-rule.js";
import { bundledCodeRuleDslDirectory } from "../../../../src/engine/code-rule/code-rule-compile.js";
import { NativeCodeRuleEnforcer } from "../../../../src/engine/code-rule/code-rule-enforcer.js";
import { codeRuleSchema } from "../../../../src/engine/code-rule/code-rule-schema.js";
import { testCodeRuleCatalog } from "../../../support/repository-rules.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(async () => {
  for (const root of roots.splice(0)) await removeFolder(root);
});

/** At most one NEEDLE across the files under `api/`: whether a file breaks it depends on the others. */
const needleBudget = codeRuleSchema.parse({
  format: "rerail.policy/v1", id: "test:needle-budget", revision: 1, mode: "block",
  scope: { include: ["api/**/*.py"], exclude: [] },
  clauses: [{
    id: "budget", violation: { code: "BUDGET", anchor: "witness.span", message: "One NEEDLE at most" },
    budget: {
      query: { evidence: { as: "n", query: { ast: { language: "python", rule: { kind: "identifier", regex: "^NEEDLE$" } } }, project: { path: "file.path" } } },
      count: { lte: 1 },
    },
  }],
});

async function settled(enforcer: NativeCodeRuleEnforcer): Promise<void> {
  await expect.poll(() => enforcer.snapshotStatus().pending, { timeout: 15_000, interval: 10 }).toBe(false);
}

it("holds a tied file's text in the workspace, where a rule reading other files finds it at the session's next edit", { timeout: 60_000 }, async () => {
  const root = await mkdtemp(join(tmpdir(), "rerail-tie-adoption-"));
  roots.push(root);
  await mkdir(join(root, "api"));
  const capabilities = join(root, "capabilities.json");
  await writeFile(capabilities, await readFile(join(bundledCodeRuleDslDirectory(), "capabilities.json")));
  const audits = new SqliteAuditStore(join(root, "rerail.sqlite"));
  const requestSteer = vi.fn(async (_sessionId: string, _delivery: "steer", _content: string, _metadata?: SteerMetadata) => undefined);
  const enforcer = new NativeCodeRuleEnforcer(testCodeRuleCatalog([needleBudget], capabilities), { workspaceRoot: root, steerDelivery: { requestSteer }, audits });
  try {
    // The budget's finding sits on the first file holding a NEEDLE: the session's own, `a_own.py`.
    await writeFile(join(root, "api", "z_other.py"), "safe()\n");
    await writeFile(join(root, "api", "a_own.py"), "x = 1\n");
    await enforcer.openWorkspace("b");
    // The session's own edit of the file leaves its text in the workspace.
    await enforcer.auditGeneratedEdits("b", { revision: 1, checkpoints: ["edit"], edits: [{ path: "api/z_other.py", language: "python", previousText: "other = 1\n", generatedText: "safe()\n" }] });
    await settled(enforcer);
    // A tie's change of it, which another claimant's evaluator audited, is the session's own from now on.
    await writeFile(join(root, "api", "z_other.py"), "NEEDLE\n");
    await enforcer.adoptEdits("b", { revision: 2, edits: [{ path: "api/z_other.py", language: "python", previousText: "safe()\n", generatedText: "NEEDLE\n" }] });
    await settled(enforcer);
    await writeFile(join(root, "api", "a_own.py"), "NEEDLE\n");
    await enforcer.auditGeneratedEdits("b", { revision: 3, checkpoints: ["edit"], edits: [{ path: "api/a_own.py", language: "python", previousText: "x = 1\n", generatedText: "NEEDLE\n" }] });
    await settled(enforcer);
    const steered = requestSteer.mock.calls.flatMap(([, , , metadata]) => metadata?.generatedEdit?.violations ?? []);
    expect(steered.map(violation => `${violation.code}@${violation.path}`)).toEqual(["BUDGET@api/a_own.py"]);
    // Taking the tie's change audited nothing.
    expect(audits.list({}).audits.map(audit => audit.paths)).toEqual([["api/a_own.py"], ["api/z_other.py"]]);
  } finally {
    await enforcer.close();
    audits.close();
  }
});

/** No `print(…)` in a Python file: a rule of one file at a time. */
const noPrint = codeRuleSchema.parse({
  format: "rerail.policy/v1", id: "test:no-print", revision: 1, mode: "steer", scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{ id: "print", violation: { code: "P", anchor: "witness.span", message: "No print" }, forbid: { ast: { language: "python", rule: { pattern: "print($ARG)" } } } }],
});

// Decision 0801: a change no agent made is taken with no audit, as the bridge hands it, with no lines of the session's
// own (its text as both sides). Where the session's last steer for the file was dropped before it was heard, the next
// edit reports again from what the session was last told of: never from before the other writer's change.
it("takes another writer's change of a held file with no lines of the session's own, also where a steer for it was dropped", { timeout: 60_000 }, async () => {
  const root = await mkdtemp(join(tmpdir(), "rerail-unclaimed-adoption-"));
  roots.push(root);
  const capabilities = join(root, "capabilities.json");
  await writeFile(capabilities, await readFile(join(bundledCodeRuleDslDirectory(), "capabilities.json")));
  const audits = new SqliteAuditStore(join(root, "rerail.sqlite"));
  const requestSteer = vi.fn(async (_sessionId: string, _delivery: "steer", _content: string, _metadata?: SteerMetadata) => undefined);
  const enforcer = new NativeCodeRuleEnforcer(testCodeRuleCatalog([noPrint], capabilities), {
    workspaceRoot: root, steerDelivery: { requestSteer, undelivered: () => true }, audits,
  });
  try {
    await writeFile(join(root, "f.py"), "x = 1\n");
    await enforcer.openWorkspace("a");
    await enforcer.auditGeneratedEdits("a", { revision: 1, checkpoints: ["edit"], edits: [{ path: "f.py", language: "python", previousText: "", generatedText: "x = 1\n" }] });
    await settled(enforcer);
    // A person's edit: no agent's.
    await writeFile(join(root, "f.py"), "x = 1\nprint(1)\n");
    await enforcer.adoptEdits("a", { revision: 2, edits: [{ path: "f.py", language: "python", previousText: "x = 1\nprint(1)\n", generatedText: "x = 1\nprint(1)\n" }] });
    await settled(enforcer);
    await writeFile(join(root, "f.py"), "x = 1\nprint(1)\ny = 2\n");
    await enforcer.auditGeneratedEdits("a", { revision: 3, checkpoints: ["edit"], edits: [{ path: "f.py", language: "python", previousText: "x = 1\nprint(1)\n", generatedText: "x = 1\nprint(1)\ny = 2\n" }] });
    await settled(enforcer);
    expect(requestSteer.mock.calls.flatMap(([, , , metadata]) => metadata?.generatedEdit?.violations ?? [])).toEqual([]);
    // The person's change was audited by no one.
    expect(audits.list({}).audits).toHaveLength(2);
  } finally {
    await enforcer.close();
    audits.close();
  }
});
