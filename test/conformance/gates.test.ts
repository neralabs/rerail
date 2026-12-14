/**
 * The folded gate (conformance/languages/gates.ts): every rule of a gated tool-pack through loads, compact and the
 * conformance checks, judged on the pack's conformance report and gates.yaml's declared facts; a pack's own rules
 * through loads and compact alone; and the summary and sticky comment built from them.
 */
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { COMMENT_MARKER, renderComment } from "../../conformance/languages/comment.js";
import { loadEngine } from "../../conformance/languages/checks/engine.js";
import { judgeDocuments, judgeOwnRules, judgeToolPack } from "../../conformance/languages/gates.js";
import { fixturesDirectory, fixturesExpectedPath, loadPack } from "../../conformance/languages/pack.js";
import { reportFailures, runPack } from "../../conformance/languages/runner.js";
import { summarize, ungatedRow } from "../../conformance/languages/summary.js";
import { fixturesPath } from "../support/oracles.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";

const GATES = (recommended: string) => `adapter: bandit
rerail:
  pack: valid
  project: examplelint
upstream:
  name: example/examplelint
  repository: https://github.com/example/examplelint
  commit: ${"a".repeat(40)}
  version: 1.0.0
  license: MIT
  recommended_configs: [default]
  runtime: examplelint-1.0.0
  lints: [".py"]
popularity:
  observed_on: 2026-10-06
  evidence: [a fake upstream]
rules:
  EX101:
    deprecated: null
    recommended: ${recommended}
`;

const UNGATED = { checks: [], notGated: [], pending: [] };

let root: string;
let pack: string;

beforeEach(() => {
  // The `valid` pack as a gated tool-pack: examplelint's EX101 ported as rules/assert-used.json; rules/pass-statement.json
  // ships with no conformance.json entry.
  root = mkdtempSync(join(tmpdir(), "rerail-gates-"));
  pack = join(root, "packs", "valid");
  cpSync(fixturesPath("packs", "valid"), pack, { recursive: true });
  writeFileSync(join(pack, "upstream", "examplelint", "gates.yaml"), GATES("{ config: default, options: [] }"));
});

afterEach(() => removeFolderSync(root));

const setUnits = (units: Record<string, { rules: string[] }>): void => {
  const path = join(pack, "upstream", "examplelint", "fixtures.expected.json");
  const expected = JSON.parse(readFileSync(path, "utf8")) as { source: Record<string, unknown> };
  writeFileSync(path, JSON.stringify({ ...expected, source: { ...expected.source, units } }));
};

async function judge() {
  const loaded = loadPack(pack);
  const report = await runPack(loaded, { fixtures: true, samples: false, date: "2026-01-01" });
  const verdict = judgeToolPack(root, loadEngine(), loaded, report, "examplelint");
  return { report, verdict, summary: summarize([{ pack: "valid", failures: reportFailures(report) }], [verdict], UNGATED) };
}

describe("a gated tool-pack's rules", () => {
  it("fail stays-silent without an own silent upstream unit or clean sample, and pass once the test data names one", async () => {
    const before = await judge();
    const rule = before.verdict.rules[0]!;
    expect(rule).toMatchObject({ id: "assert-used", location: "shipped", pass: false, stoppedAt: "conformance", failure: { check: "stays-silent" } });
    expect(before.summary.blocking).toContainEqual(expect.objectContaining({ pack: "valid/examplelint", rule: "assert-used", check: "stays-silent" }));
    // The report itself passes: stays-silent is the gate's alone.
    expect(reportFailures(before.report)).toEqual([]);

    setUnits({ "asserts.py": { rules: ["EX101"] }, "clean.py": { rules: ["EX101"] } });
    const after = await judge();
    expect(after.verdict.rules[0]).toMatchObject({ pass: true, stoppedAt: null, failure: null, defaultOn: true, on: true });
    expect(after.verdict.checks.map(check => [check.id, check.ok])).toEqual([["bundled-load", true], ["declared-pins", true], ["declared-lints", true], ["conformance-runs", true]]);
  });

  it("report a shipped document with no conformance.json entry as blocking, once", async () => {
    const { verdict, summary } = await judge();
    expect(verdict.unmapped).toEqual([{ file: "packs/valid/rules/pass-statement.json", location: "shipped" }]);
    expect(summary.blocking.filter(row => row.stoppedAt === "Mapping")).toEqual([
      { pack: "valid", rule: "packs/valid/rules/pass-statement.json", stoppedAt: "Mapping", check: "conformance-entry", why: "not mapped to an upstream rule: add its conformance.json entry" },
    ]);
  });

  it("leave a pack's own rule (conformance.json own) out of the unmapped documents and the tool-pack's rules, and still load it with the rest", async () => {
    const path = join(pack, "conformance.json");
    writeFileSync(path, JSON.stringify({ ...JSON.parse(readFileSync(path, "utf8")), own: ["pass-statement"] }));
    const { verdict, summary } = await judge();
    expect(verdict.unmapped).toEqual([]);
    expect(verdict.rules.map(rule => rule.id)).toEqual(["assert-used"]);
    expect(summary.blocking.filter(row => row.stoppedAt === "Mapping")).toEqual([]);
    expect(verdict.checks[0]).toMatchObject({ id: "bundled-load", ok: true, detail: expect.stringContaining("all 2 shipped document(s)") });
  });

  it("leave a pack's own rule written in .rerail out of the unmapped documents too", async () => {
    rmSync(join(pack, "rules", "pass-statement.json"));
    writeFileSync(join(pack, "rules", "pass-statement.rerail"), '.policy "pass-statement" revision 1\n.language python\n.mode steer\n.violation Pass(at: node) "No pass statements"\nPass(p) :- kind(p, "pass_statement").\n');
    const packJson = join(pack, "pack.json");
    const read = JSON.parse(readFileSync(packJson, "utf8")) as { rules: { id: string; document: string }[] };
    writeFileSync(packJson, JSON.stringify({ ...read, rules: read.rules.map(rule => (rule.id === "pass-statement" ? { ...rule, document: "rules/pass-statement.rerail" } : rule)) }));
    const path = join(pack, "conformance.json");
    writeFileSync(path, JSON.stringify({ ...JSON.parse(readFileSync(path, "utf8")), own: ["pass-statement"] }));
    const { verdict, summary } = await judge();
    expect(verdict.unmapped).toEqual([]);
    expect(summary.blocking.filter(row => row.stoppedAt === "Mapping")).toEqual([]);
  });

  it("take on or off from gates.yaml's declared facts, and list a shipped rule whose pack.json on disagrees", async () => {
    setUnits({ "clean.py": { rules: ["EX101"] } });
    writeFileSync(join(pack, "upstream", "examplelint", "gates.yaml"), GATES("null"));
    const { verdict, summary } = await judge();
    expect(verdict.rules[0]).toMatchObject({ pass: true, defaultOn: false, on: true });
    expect(summary.onOff).toEqual([expect.objectContaining({ pack: "valid/examplelint", rule: "assert-used", packJson: true, upstreamStatus: false })]);
  });

  it("fail every rule when the declared pins disagree with conformance.json", async () => {
    setUnits({ "clean.py": { rules: ["EX101"] } });
    writeFileSync(join(pack, "upstream", "examplelint", "gates.yaml"), GATES("{ config: default, options: [] }").replace("version: 1.0.0", "version: 1.0.1"));
    const { verdict } = await judge();
    expect(verdict.rules[0]).toMatchObject({ pass: false, stoppedAt: "tool-pack", failure: { check: "declared-pins" } });
  });

  it("ask a port to apply to the file types it declares, and fail every rule when one declares a type the tool does not lint", async () => {
    setUnits({ "clean.py": { rules: ["EX101"] } });
    writeFileSync(join(pack, "upstream", "examplelint", "gates.yaml"), GATES("{ config: default, options: [] }").replace('lints: [".py"]', 'lints: [".py", ".pyi"]'));
    const document = join(pack, "rules", "assert-used.json");
    writeFileSync(document, JSON.stringify({ ...JSON.parse(readFileSync(document, "utf8")), scope: { include: ["**/*.py"], exclude: [] } }));
    const portLints = (lints: string[]): void => {
      const path = join(pack, "conformance.json");
      const conformance = JSON.parse(readFileSync(path, "utf8")) as { rules: Record<string, unknown>[] };
      writeFileSync(path, JSON.stringify({ ...conformance, rules: conformance.rules.map(rule => ({ ...rule, lints })) }));
    };
    expect((await judge()).verdict.rules[0]).toMatchObject({ pass: false, stoppedAt: "loads", failure: { check: "in-scope" } });
    portLints([".py"]);
    expect((await judge()).verdict.rules[0]).toMatchObject({ pass: true });
    portLints([".py", ".rb"]);
    expect((await judge()).verdict.rules[0]).toMatchObject({ pass: false, stoppedAt: "tool-pack", failure: { check: "declared-lints", why: expect.stringContaining("assert-used .rb") } });
  });

  it("are a candidate's report only: a failing candidate blocks nothing, a passing one is ready to promote", async () => {
    mkdirSync(join(pack, "candidates", "rules"), { recursive: true });
    cpSync(join(pack, "rules", "assert-used.json"), join(pack, "candidates", "rules", "assert-used.json"));
    rmSync(join(pack, "rules", "assert-used.json"));
    const conformance = JSON.parse(readFileSync(join(pack, "conformance.json"), "utf8")) as { rules: { policy: string }[] };
    writeFileSync(join(pack, "conformance.json"), JSON.stringify({ ...conformance, rules: conformance.rules.map(rule => ({ ...rule, policy: "candidates/rules/assert-used.json" })) }));
    const failing = await judge();
    expect(failing.summary.blocking.filter(row => row.rule === "assert-used")).toEqual([]);
    expect(failing.summary.promotable).toEqual([]);
    setUnits({ "clean.py": { rules: ["EX101"] } });
    const passing = await judge();
    expect(passing.summary.promotable).toEqual([expect.objectContaining({ toolPack: "valid/examplelint", rule: "assert-used", upstreamRule: "EX101", startsOn: true })]);
    const comment = renderComment(passing.summary, { commit: "0123456789abcdef" });
    expect(comment.startsWith(`${COMMENT_MARKER}\n## Conformance: `)).toBe(true);
    expect(comment).toContain("🟢 1 candidate ready to promote");
  });

  it("score and judge a port written in .rerail as its JSON document, through the .rerail runner", async () => {
    setUnits({ "asserts.py": { rules: ["EX101"] }, "clean.py": { rules: ["EX101"] } });
    const json = await judge();
    rmSync(join(pack, "rules", "assert-used.json"));
    writeFileSync(join(pack, "rules", "assert-used.rerail"), [
      '.policy "assert-used" revision 1',
      '.description "Port of examplelint\'s EX101: every assert statement."',
      ".language python",
      ".mode steer",
      '.scope include "**/*"',
      '.violation EX101(at: node) code "EX101"',
      '    "Replace this assert statement with an explicit check."',
      'EX101(a) :- kind(a, "assert_statement").',
      "",
    ].join("\n"));
    for (const [file, key] of [["conformance.json", "policy"], ["pack.json", "document"]] as const) {
      const path = join(pack, file);
      const read = JSON.parse(readFileSync(path, "utf8")) as { rules: Record<string, unknown>[] };
      writeFileSync(path, JSON.stringify({ ...read, rules: read.rules.map(rule => (rule[key] === "rules/assert-used.json" ? { ...rule, [key]: "rules/assert-used.rerail" } : rule)) }));
    }
    const rerail = await judge();
    const row = (report: typeof json.report) => report.rules.map(({ rule, source, tp, fp, fn, engineFailures }) => ({ rule, source, tp, fp, fn, engineFailures }));
    expect(row(rerail.report)).toEqual(row(json.report));
    expect(rerail.report.errors).toEqual([]);
    expect(rerail.verdict.rules[0]).toMatchObject({ id: "assert-used", file: "packs/valid/rules/assert-used.rerail", pass: true, stoppedAt: null });
    expect(rerail.verdict.rules[0]!.gates.loads.map(check => check.id)).toEqual(["reads", "identity", "current-contract", "in-scope"]);
    expect(rerail.verdict.checks[0]).toMatchObject({ id: "bundled-load", ok: true });
  });
});

describe("a pack's own rules (conformance.json own)", () => {
  beforeEach(() => {
    const path = join(pack, "conformance.json");
    writeFileSync(path, JSON.stringify({ ...JSON.parse(readFileSync(path, "utf8")), own: ["pass-statement"] }));
  });

  const editPassStatement = (edit: (document: Record<string, unknown>) => Record<string, unknown>): void => {
    const path = join(pack, "rules", "pass-statement.json");
    writeFileSync(path, JSON.stringify(edit(JSON.parse(readFileSync(path, "utf8")) as Record<string, unknown>), null, 2));
  };

  const judgeOwn = () => {
    const verdict = judgeOwnRules(root, loadEngine(), loadPack(pack));
    return { verdict, summary: summarize([], [verdict], UNGATED) };
  };

  it("pass on loads and compact alone, judged apart from the tool-packs", () => {
    const { verdict, summary } = judgeOwn();
    expect(verdict).toMatchObject({ pack: "valid", tool: null, toolPack: "valid/own", checks: [], unmapped: [] });
    expect(verdict.rules).toEqual([
      expect.objectContaining({ id: "pass-statement", file: "packs/valid/rules/pass-statement.json", location: "shipped", upstreamRule: null, pass: true, stoppedAt: null, failure: null, on: true }),
    ]);
    expect(Object.keys(verdict.rules[0]!.gates)).toEqual(["loads", "compact"]);
    expect(summary).toMatchObject({ pass: true, shipped: { rules: 1, pass: 1 }, onOff: [] });
  });

  it("fail loads when the rule's scope leaves out a file its pack.json examples are in", () => {
    editPassStatement(document => ({ ...document, scope: { include: ["**/*.pyi"], exclude: [] } }));
    const { verdict, summary } = judgeOwn();
    expect(verdict.rules[0]).toMatchObject({ pass: false, stoppedAt: "loads", failure: { check: "in-scope" } });
    expect(summary.blocking).toEqual([expect.objectContaining({ pack: "valid/own", rule: "pass-statement", check: "in-scope" })]);
  });

  it("fail compact when the rule writes a product out case by case", () => {
    const cells = ["print", "open", "input", "eval", "exec"].flatMap(callee =>
      ["append", "extend", "insert", "remove", "update", "setdefault"].flatMap(method =>
        ["class_definition", "function_definition", "lambda", "for_statement", "with_statement"].map(enclosing => ({
          kind: "call",
          regex: `^${callee}\\(.*\\)\\.${method}\\b`,
          inside: { kind: enclosing, stopBy: "end" },
        })),
      ),
    );
    editPassStatement(document => ({
      ...document,
      clauses: [{ id: "pass-statement", forbid: { ast: { language: "python", rule: { any: [{ kind: "pass_statement" }, ...cells] } } }, violation: { anchor: "witness.span", code: "PASS", message: "Remove this pass statement." } }],
    }));
    const { verdict, summary } = judgeOwn();
    expect(verdict.rules[0]).toMatchObject({ pass: false, stoppedAt: "compact", failure: { check: "no-combinatorial-expansion" } });
    expect(summary.blocking).toEqual([expect.objectContaining({ pack: "valid/own", rule: "pass-statement", check: "no-combinatorial-expansion" })]);
  });
});

/**
 * A document over the 15 KiB flag whose one query walks up three blocks: a run of `block` along one nesting path, each
 * step a different block. Trailing whitespace takes it over the flag without adding structure.
 */
function nestedBlocks(path: string): void {
  const document = JSON.parse(readFileSync(path, "utf8")) as { clauses: { forbid: { ast: { rule: Record<string, unknown> } } }[] };
  const query = document.clauses[0]!.forbid.ast;
  query.rule = { ...query.rule, inside: { kind: "block", stopBy: "end", inside: { kind: "block", stopBy: "end", inside: { kind: "block", stopBy: "end" } } } };
  writeFileSync(path, `${JSON.stringify(document, null, 2)}${" ".repeat(16 * 1024)}\n`);
}

const repetitionCheck = (checks: { id: string }[]) => checks.find(check => check.id === "no-written-out-repetition");
const REASON = "each step is the next enclosing block";
const RUNS = { block: 3 };

describe("a declared repetition exemption", () => {
  const editJson = (path: string, edit: (value: Record<string, unknown>) => Record<string, unknown>): void =>
    writeFileSync(path, JSON.stringify(edit(JSON.parse(readFileSync(path, "utf8")) as Record<string, unknown>)));
  const portCompact = () => judgeDocuments(root, loadEngine(), loadPack(pack), "examplelint").rules["packs/valid/rules/assert-used.json"]!.compact;

  it("passes a port's run with gates.yaml's repetition_exempt runs and reason, and fails it once the run is gone", () => {
    nestedBlocks(join(pack, "rules", "assert-used.json"));
    expect(repetitionCheck(portCompact())).toMatchObject({ ok: false });
    writeFileSync(join(pack, "upstream", "examplelint", "gates.yaml"), `${GATES("{ config: default, options: [] }")}    repetition_exempt: { runs: { block: 3 }, reason: ${REASON} }\n`);
    expect(repetitionCheck(portCompact())).toEqual({ id: "no-written-out-repetition", ok: true, detail: `exempt (${REASON}); the most times one node kind occurs along a single nesting path: 3 (limit 3); runs of 3 or more: block 3` });
    cpSync(fixturesPath("packs", "valid", "rules", "assert-used.json"), join(pack, "rules", "assert-used.json"));
    expect(repetitionCheck(portCompact())).toMatchObject({ ok: false, detail: expect.stringMatching(/^stale exemption \(each step is the next enclosing block\): \d+ bytes, under the 15360-byte flag/u) });
  });

  it("passes an own rule's run with conformance.json's repetitionExemptions runs and reason, and fails the rule once the run is gone", () => {
    const conformance = join(pack, "conformance.json");
    editJson(conformance, value => ({ ...value, own: ["pass-statement"], repetitionExemptions: [{ rule: "pass-statement", runs: RUNS, reason: REASON }] }));
    nestedBlocks(join(pack, "rules", "pass-statement.json"));
    const exempt = judgeOwnRules(root, loadEngine(), loadPack(pack)).rules[0]!;
    expect(exempt).toMatchObject({ pass: true });
    expect(repetitionCheck(exempt.gates.compact)).toMatchObject({ ok: true, detail: expect.stringContaining(`exempt (${REASON})`) });
    cpSync(fixturesPath("packs", "valid", "rules", "pass-statement.json"), join(pack, "rules", "pass-statement.json"));
    expect(judgeOwnRules(root, loadEngine(), loadPack(pack)).rules[0]).toMatchObject({ pass: false, stoppedAt: "compact", failure: { check: "no-written-out-repetition", why: expect.stringContaining("stale exemption") } });
  });

  it("is refused without a reason or runs, with a run under the limit, for a rule that is not an own rule, and twice for one rule", () => {
    const conformance = join(pack, "conformance.json");
    const exempting = (exemptions: unknown[]) => editJson(conformance, value => ({ ...value, own: ["pass-statement"], repetitionExemptions: exemptions }));
    for (const refused of [{ runs: RUNS, reason: "" }, { reason: REASON }, { runs: {}, reason: REASON }, { runs: { block: 2 }, reason: REASON }]) {
      exempting([{ rule: "pass-statement", ...refused }]);
      expect(() => loadPack(pack)).toThrow(/repetitionExemptions/u);
    }
    exempting([{ rule: "assert-used", runs: RUNS, reason: REASON }]);
    expect(() => loadPack(pack)).toThrow(/repetition exemption for assert-used, which is not an own rule/u);
    exempting([{ rule: "pass-statement", runs: RUNS, reason: REASON }, { rule: "pass-statement", runs: RUNS, reason: REASON }]);
    expect(() => loadPack(pack)).toThrow(/duplicate repetition exemption for pass-statement/u);
  });
});

describe("the conformance report's errors", () => {
  it("fail only the tool-pack whose fixtures or samples they name; an error naming no tool fails every tool-pack", async () => {
    setUnits({ "clean.py": { rules: ["EX101"] } });
    const path = join(pack, "conformance.json");
    const conformance = JSON.parse(readFileSync(path, "utf8")) as { tools: unknown[] };
    writeFileSync(path, JSON.stringify({ ...conformance, tools: [...conformance.tools, { name: "otherlint", version: "1.0.0" }] }));
    const loaded = loadPack(pack);
    const report = await runPack(loaded, { fixtures: true, samples: false, date: "2026-01-01" });
    const runs = (errors: string[]) => judgeToolPack(root, loadEngine(), loaded, { ...report, errors }, "examplelint").checks.find(check => check.id === "conformance-runs");
    expect(runs(["samples otherlint: x-app-py-000000000000/app.py.labels.json: not JSON"])).toMatchObject({ ok: true });
    expect(runs(["fixtures otherlint: notes.txt is not a python source by the host's routing"])).toMatchObject({ ok: true });
    expect(runs(["samples examplelint: x-app-py-000000000000/app.py.labels.json: not JSON"])).toMatchObject({ ok: false });
    expect(runs(["stale exemption: capability syntax is covered by rule(s) assert-used"])).toMatchObject({ ok: false });
  });
});

describe("a pack's families", () => {
  it("score fixtures in every family the pack names, and refuse one of another family", async () => {
    const loaded = loadPack(pack);
    writeFileSync(join(fixturesDirectory(loaded, "examplelint"), "clean.js"), "export const total = 1;\n");
    const expectedPath = fixturesExpectedPath(loaded, "examplelint");
    const expected = JSON.parse(readFileSync(expectedPath, "utf8")) as { source: { files: string[] } };
    writeFileSync(expectedPath, JSON.stringify({ ...expected, source: { ...expected.source, files: [...expected.source.files, "clean.js"] } }));
    const errors = async () => (await runPack(loadPack(pack), { fixtures: true, samples: false, date: "2026-01-01" })).errors;
    expect(await errors()).toContain("fixtures examplelint: clean.js is not a python source by the host's routing");
    const path = join(pack, "conformance.json");
    writeFileSync(path, JSON.stringify({ ...JSON.parse(readFileSync(path, "utf8")), family: ["python", "ecma"] }));
    expect(await errors()).toEqual([]);
  });
});

describe("the summary", () => {
  it("keeps a report failure line of a shipped rule the gate passed, so a red job never reads green", async () => {
    setUnits({ "clean.py": { rules: ["EX101"] } });
    const { verdict } = await judge();
    expect(verdict.rules[0]).toMatchObject({ id: "assert-used", pass: true });
    const line = `assert-used (fixtures): 1 unexplained FP on rename variants, first {"path":"renamed/asserts.py","line":5,"column":5}`;
    const summary = summarize([{ pack: "valid", failures: [line] }], [verdict], UNGATED);
    expect(summary.blocking).toContainEqual({ pack: "valid", rule: "-", stoppedAt: "Conformance", check: "report", why: line });
    expect(summary.pass).toBe(false);
    expect(renderComment(summary)).not.toContain("Nothing blocks.");
  });

  it("puts a shrinks check's list path in the why, not the Pack column", () => {
    const detail = "1 entr(ies) the base lacks (plain/b): the list may only shrink";
    expect(ungatedRow({ id: "shrinks:conformance/languages/ungated-rules.json", ok: false, detail })).toEqual({
      pack: "-", rule: "-", stoppedAt: "Not gated / pending", check: "shrinks", why: `conformance/languages/ungated-rules.json: ${detail}`,
    });
    expect(ungatedRow({ id: "pending:plain/lintx", ok: false, detail: "x" })).toMatchObject({ pack: "plain/lintx", check: "pending" });
  });
});
