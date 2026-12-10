/**
 * `validatePack` tests for rules written in `.rerail`: valid pack, rule/proof/package checks and JSON-rule `with` refusal.
 */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { validatePack, type PackCheckName } from "../../../../conformance/pack-validation.js";
import { TIMEOUT } from "../../support/pack-suite.js";
import { ASSERT, editEntry, editJson, editRule, examples, failing, FIXTURES, fixturePackCopies } from "./support/rerail-pack-helpers.js";

vi.mock("../../../../src/engine/code-rule/code-rule-language-registry.generated.js", async () =>
  (await import("../../support/exemplar-registry.js")).exemplarRegistryModule());
vi.mock("../../../../src/engine/native/native.js", async importOriginal =>
  (await import("../../support/exemplar-engine.js")).nativeRefusingExemplar(await importOriginal()));

describe("validatePack", () => {
  const changed = fixturePackCopies();

  describe("rules written in .rerail", () => {
    it("passes a pack of .rerail rules, one including the pack's own library file under rules/, one reading another file, every rule ok", { timeout: TIMEOUT }, async () => {
      const validation = await validatePack(join(FIXTURES, "rr-sample"));
      expect(failing(validation)).toEqual({});
      expect(validation.rules.map(({ id, status }) => [id, status])).toEqual([[ASSERT, "ok"], ["rr-sample-print-call", "ok"], ["rr-sample-deprecated-call", "ok"]]);
    });

    const rerailCases: [string, (directory: string) => void, Partial<Record<PackCheckName, unknown[]>>][] = [
      [
        "a .rerail file in rules/ that no rule lists or includes",
        directory => writeFileSync(join(directory, "rules", "lib", "unused.rerail"), "// read by no rule\n"),
        { rules: ["rules/lib/unused.rerail is not listed in pack.json"] },
      ],
      [
        "a rule the engine refuses",
        editRule(ASSERT, text => text.replace('kind(a, "assert_statement")', "no_such_relation(a)")),
        { rules: [expect.stringMatching(/^rr-sample-assert: rules\/rr-sample-assert\.rerail is refused by the engine: \S/u)] },
      ],
      [
        "a library file whose one including rule the engine refuses: the rule is reported, the file is not",
        editRule("rr-sample-print-call", text => `${text}\n.decl rr_sample_refused(x: number)\nrr_sample_refused(x) :- no_such_relation(x).\n`),
        { rules: [expect.stringMatching(/^rr-sample-print-call: rules\/rr-sample-print-call\.rerail is refused by the engine: \S/u)] },
      ],
      [
        "a rule whose .policy id is not its entry's",
        editRule(ASSERT, text => text.replace('.policy "rr-sample-assert"', '.policy "rr-sample-other"')),
        { rules: ["rr-sample-assert: rules/rr-sample-assert.rerail has id rr-sample-other"] },
      ],
      [
        "a rule on block mode",
        editRule(ASSERT, text => text.replace(".mode steer", ".mode block")),
        { rules: ["rr-sample-assert: rules/rr-sample-assert.rerail cannot ship in a pack yet: block mode is not supported yet for a .rerail rule; use steer or log"] },
      ],
      [
        "a rule pack.json starts on block mode",
        editEntry(ASSERT, rule => ({ ...rule, mode: "block" })),
        { rules: ["rr-sample-assert: rules/rr-sample-assert.rerail cannot ship in a pack yet: block mode is not supported yet for a .rerail rule; use steer or log"] },
      ],
      [
        "a rule that sets suppress and ports no tool",
        editRule(ASSERT, text => text.replace('runs with -O."\n', 'runs with -O."\n    suppress nosec "B101"\n')),
        {
          proof: ["rr-sample-assert: a violation sets suppress, and the rule ports no tool: give it a port entry in conformance.json, or drop the suppress lines"],
          package: ["package.json: rerail.core is not set to a release version, and Rerail runs the fixes, linters' comments, tool calls and parts of rr-sample-assert from 0.2.3; set rerail.core to 0.2.3 or later"],
        },
      ],
      [
        "a rule that offers a fix, in a pack that states an older core",
        directory => {
          editRule(ASSERT, text => text.replace('runs with -O."\n', 'runs with -O."\n    fix use_raise "Raise instead"\n').replace('.test ', 'use_raise(a) => replace(a, `raise AssertionError()`).\n\n.test '))(directory);
          editJson(join(directory, "package.json"), manifest => ({ ...manifest, rerail: { core: "0.2.1" } }));
        },
        { package: ["package.json: rerail.core is 0.2.1, and Rerail runs the fixes, linters' comments, tool calls and parts of rr-sample-assert from 0.2.3; set rerail.core to 0.2.3 or later"] },
      ],
      [
        "a package.json whose rerail.core is no release version",
        directory => editJson(join(directory, "package.json"), manifest => ({ ...manifest, rerail: { core: "0.2" } })),
        { package: [expect.stringMatching(/^package\.json: rerail: .*must be a release version, <major>\.<minor>\.<patch>/su)] },
      ],
      [
        "a rule with no .test block",
        editRule(ASSERT, text => text.slice(0, text.indexOf(".test "))),
        { proof: ["rr-sample-assert: has no .test block; a rule written in .rerail that ports no tool proves itself with at least one"] },
      ],
      [
        "a rule with no examples",
        editEntry(ASSERT, ({ examples: _examples, ...rule }) => rule),
        { proof: ["rr-sample-assert: no examples and no port entry in conformance.json"] },
      ],
      [
        "a description with code in it",
        editRule(ASSERT, text => text.replace("instead of asserting", "instead of `assert`")),
        { text: ["rules/rr-sample-assert.rerail: description holds code (backticks): Raise an exception instead of `assert`, since Python strips asserts when it runs with optimization."] },
      ],
    ];

    it.each(rerailCases)("fails %s", { timeout: TIMEOUT }, async (_name, change, expected) => {
      const validation = await validatePack(changed("rr-sample", change));
      expect(failing(validation)).toEqual(expected);
      expect(validation.pass).toBe(false);
    });

    it("fails a JSON rule whose example names files to be read with", async () => {
      const validation = await validatePack(changed("valid", editEntry("pass-statement", examples(
        { path: "src/a.py", text: "def f():\n    pass\n", with: [{ path: "src/b.py", text: "x = 1\n" }] },
        { path: "src/a.py", text: "def f():\n    return 1\n" },
      ))));
      expect(failing(validation).rules).toEqual([expect.stringContaining("with is for a rule written in .rerail")]);
    });
  });
});
