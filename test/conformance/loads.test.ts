import assert from "node:assert/strict";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "vitest";

import type { Engine } from "../../conformance/languages/checks/engine.js";
import { loadsGate, currentContract, loadAsBundled, PORT_OUT_OF_SCOPE, rerailLoadsGate, type RuleDocument } from "../../conformance/languages/checks/loads.js";
import type { RrDescription } from "../../src/engine/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const RAW = {
  format: "rerail.policy/v1",
  id: "eslint:no-eval",
  revision: 1,
  mode: "steer",
  clauses: [{ id: "c", define: { options: { callee: { type: "string", default: "foo" } } }, forbid: { ast: { language: "typescript", rule: { pattern: { $option: "callee", template: "{}()" } } } } }],
};
const RESOLVED = { ...RAW, clauses: [{ id: "c", forbid: { ast: { language: "typescript", rule: { pattern: "foo()" } } } }] };

function fakeEngine(inScope: (path: string) => boolean = () => true): Engine {
  return {
    rerail: {
      findDuplicateJsonKeys: () => [],
      codeRuleSchema: { safeParse: () => ({ success: true, data: RESOLVED }) },
      stableJsonText: (value: unknown) => JSON.stringify(value),
      loadPackRuleDocuments: () => [{ kind: "code", rule: { id: "eslint:no-eval" } }],
    },
    compile: () => ({ canonicalJson: JSON.stringify({ id: "eslint:no-eval" }), inScope }),
    describe: () => [],
  };
}

const document = (path: string, text: string): RuleDocument => ({ file: path.slice(path.lastIndexOf("/") + 1), path, text, bytes: text.length });

test("loads hands later gates the document as the engine evaluates it, with options resolved", async () => {
  const scratch = await mkdtemp(join(tmpdir(), "validation-compile-"));
  try {
    const result = loadsGate(fakeEngine(), document("packs/javascript/rules/no-eval.json", JSON.stringify(RAW)), "javascript-eslint", scratch, ["src/example.ts"]);
    assert.deepEqual(result.checks.filter((check) => !check.ok), []);
    assert.deepEqual(result.document, RAW);
    assert.deepEqual(result.resolved, RESOLVED);
  } finally {
    await removeFolder(scratch);
  }
});

test("loads fails a rule that does not apply to a file type gates.yaml declares upstream lints", async () => {
  const scratch = await mkdtemp(join(tmpdir(), "validation-compile-"));
  try {
    const engine = fakeEngine((path) => !path.endsWith(".pyi"));
    const result = loadsGate(engine, document("packs/python/rules/no-eval.json", JSON.stringify(RAW)), "python", scratch, ["src/example.py", "src/example.pyi"]);
    const inScope = result.checks.find((check) => check.id === "in-scope")!;
    assert.equal(inScope.ok, false);
    assert.match(inScope.detail, /^does not apply to src\/example\.pyi: gates\.yaml declares upstream lints that file type \(upstream\.lints\)/u);
  } finally {
    await removeFolder(scratch);
  }
});

test("a document rerail's bundled-rule loader rejects is named by its path in the pack, not in a temporary directory", async () => {
  const scratch = await mkdtemp(join(tmpdir(), "validation-compile-"));
  try {
    const engine = fakeEngine();
    // rerail's loader names the rejected file by absolute path.
    engine.rerail.loadPackRuleDocuments = (packs: readonly string[]) => {
      throw new Error(`${join(packs[0]!, "rules", "assert-used.json")} is neither a rerail.policy/v1 document nor a conversation rule: m`);
    };
    assert.throws(() => loadAsBundled(engine, scratch, "python-bandit", [document("packs/python/rules/assert-used.json", "{}")]), {
      message: "python-bandit/rules/assert-used.json is neither a rerail.policy/v1 document nor a conversation rule: m",
    });
  } finally {
    await removeFolder(scratch);
  }
});

const violation = (severity?: string) => ({ anchor: "witness.span", code: "C", message: "m", ...(severity === undefined ? {} : { severity }) });

test("only a document written for the current rule contract is current", () => {
  const onMain = { format: "rerail.policy/v1", id: "bandit:b101", revision: 2, mode: "log", clauses: [{ id: "c", forbid: {}, violation: violation() }] };
  assert.deepEqual(currentContract(onMain), { id: "current-contract", ok: true, detail: "written for the current rule contract (rerail.policy/v1 with clauses, each with a violation, and a rule mode)" });
  const before = { format: "earlier.policy/v1", id: "bandit:b101", revision: 2, checks: [{ id: "c", forbid: {}, finding: violation("warning") }] };
  const result = currentContract(before);
  assert.equal(result.ok, false);
  assert.match(result.detail, /format "earlier\.policy\/v1", checks instead of clauses, no rule mode$/u);
  assert.equal(currentContract({ ...onMain, clauses: [{ id: "c", forbid: {}, violation: violation("warning") }] }).ok, false);
});

test("loads fails a document written for an earlier contract and compiles it as written", async () => {
  const scratch = await mkdtemp(join(tmpdir(), "validation-compile-"));
  try {
    const { clauses, mode: _mode, ...rest } = RAW;
    const text = JSON.stringify({ ...rest, format: "earlier.policy/v1", checks: [{ ...clauses[0]!, finding: violation("warning") }] });
    const compiledTexts: string[] = [];
    const engine = fakeEngine();
    const compile = engine.compile;
    engine.compile = (source: string) => {
      compiledTexts.push(source);
      return compile(source);
    };
    const result = loadsGate(engine, document("packs/javascript/candidates/rules/no-eval.json", text), "javascript-eslint", scratch, ["src/example.ts"]);
    assert.deepEqual(result.checks.filter((check) => !check.ok).map((check) => check.id), ["current-contract"]);
    assert.equal(compiledTexts[0], text);
  } finally {
    await removeFolder(scratch);
  }
});

/** The engine's reading of a `.rerail` document: id, mode, language and scope as given, the rest empty. */
const reading = (path: string, id: string, over: Partial<Extract<RrDescription, { ok: true }>> = {}): RrDescription => ({
  path, ok: true, id, revision: 1, description: null, mode: "steer", language: "python",
  scope: { include: [], exclude: [], text: [], toolCalls: false, calls: null }, codes: ["C"], tests: 0, violations: [], options: [], listOptions: [], anyOption: false, runSettings: [], optionTakes: [], files: [],
  ...over,
});

test("a .rerail port loads when the engine reads every document of it, each of its id, and its run reads every linted path", () => {
  const engine = fakeEngine();
  engine.describe = (paths) => [reading(paths[0]!, "r"), reading(paths[1]!, "r", { language: null, scope: { include: [], exclude: [], text: ["**/*.sh"], toolCalls: false, calls: null } })];
  const checks = rerailLoadsGate(engine, "r", ["/p/rules/r.rerail", "/p/rules/r.shell.rerail"], ["src/a.py", "bin/run.sh"], PORT_OUT_OF_SCOPE);
  assert.deepEqual(checks.map((check) => [check.id, check.ok]), [["reads", true], ["identity", true], ["current-contract", true], ["in-scope", true]]);
});

test("a .rerail port in TypeScript reads a .tsx path: the tsx dialect is of TypeScript's ecma family", () => {
  const engine = fakeEngine();
  engine.describe = (paths) => [reading(paths[0]!, "r", { language: "typescript" })];
  const checks = rerailLoadsGate(engine, "r", ["/p/rules/r.rerail"], ["src/example.ts", "src/example.tsx", "src/example.js"], PORT_OUT_OF_SCOPE);
  assert.deepEqual(checks.find((check) => check.id === "in-scope"), { id: "in-scope", ok: true, detail: "applies to src/example.ts, src/example.tsx, src/example.js" });
});

test("a .rerail port fails loads on a document the engine refuses, another id, block mode, or a linted path its run does not read", () => {
  const engine = fakeEngine();
  engine.describe = (paths) => [{ path: paths[0]!, ok: false, error: "line 3: unknown relation" }];
  assert.deepEqual(rerailLoadsGate(engine, "r", ["/p/rules/r.rerail"], ["src/a.py"], PORT_OUT_OF_SCOPE), [{ id: "reads", ok: false, detail: "line 3: unknown relation" }]);
  engine.describe = (paths) => [reading(paths[0]!, "other", { mode: "block", scope: { include: ["src/**"], exclude: [], text: [], toolCalls: false, calls: null } })];
  const failed = rerailLoadsGate(engine, "r", ["/p/rules/r.rerail"], ["src/a.py", "lib/b.py", "src/c.rs"], PORT_OUT_OF_SCOPE).filter((check) => !check.ok);
  assert.deepEqual(failed.map((check) => check.id), ["identity", "current-contract", "in-scope"]);
  assert.match(failed[2]!.detail, /^does not apply to lib\/b\.py, src\/c\.rs: gates\.yaml declares/u);
});
