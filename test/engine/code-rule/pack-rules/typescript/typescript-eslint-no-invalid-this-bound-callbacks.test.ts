/**
 * typescript-eslint-no-invalid-this (packs/typescript/) on a `function` passed as a call or `new` argument. Upstream
 * reports `this` there, as ESLint's isDefaultThisBinding treats the callee as calling it without a receiver, but
 * Mocha (tests, hooks), Cypress (commands, queries) and many libraries (nock replies, mongoose query helpers) bind
 * `this` for such callbacks. The port reports the same places with the same code; there its message says to keep the
 * `function` and declare `this` as its first parameter (which upstream and the port accept), or else pass the value in
 * as a parameter, instead of saying that `this` is undefined. Every other report keeps the rule's general message, and
 * a callback that declares `this` is not reported.
 *
 * Each case is a whole file; the test asserts the reported lines (1-based) and which message each carries.
 */
import { describe, expect, it } from "vitest";
import { readRuleCatalog } from "../../../../../src/engine/catalog/rule-catalog.js";
import { configureBundledCodeRule } from "../../../../../src/engine/catalog/rule-config.js";
import type { RuleConfig } from "../../../../../src/engine/catalog/repository-model.js";
import { repositoryPath } from "../../../../support/oracles.js";
import { PACK_RULE_TIMEOUT, packRuleFindings, startOf } from "../../../../support/pack-rerail-rule.js";

const RULE_ID = "typescript-eslint-no-invalid-this";
const CODE = "@typescript-eslint/no-invalid-this";
const catalog = readRuleCatalog([repositoryPath("packs", "typescript")]);

/** `config`, once the catalog takes it as a repository's setting for the rule. */
function checked(config: RuleConfig): RuleConfig {
  const configured = configureBundledCodeRule(catalog, RULE_ID, config);
  if (!configured.ok) throw new Error(configured.reason);
  return config;
}

type Steer = "callback" | "general";

/**
 * What the rule reports in a TypeScript test module, with option values `config` (none: its defaults): the line
 * (1-based) and which message, sorted by line.
 */
async function reported(source: string, config?: RuleConfig): Promise<[number, Steer][]> {
  const files = [{ path: "test/toolbox.test.ts", source }];
  const findings = await packRuleFindings("typescript", RULE_ID, files, config === undefined ? undefined : checked(config));
  return findings
    .map(finding => {
      expect(finding.code).toBe(CODE);
      return [startOf(finding)[0], steer(finding.message)] as [number, Steer];
    })
    .sort((a, b) => a[0] - b[0]);
}

/** The callback message keeps the `function`, names the `this` parameter and never calls `this` undefined outright. */
function steer(message: string): Steer {
  if (message.includes("this: ") && message.includes("arrow function") && !message.includes("which is undefined here")) return "callback";
  expect(message).toBe("Pass the value in as a parameter instead of using `this`, which is undefined here.");
  return "general";
}

/** A `function` passed as an argument: reported where upstream reports it, with the callback message. */
const CALLBACKS: ReadonlyArray<[string, string, [number, Steer][]]> = [
  [
    "Mocha suite, test and hook (the issue's repro)",
    [
      "suite('toolbox', function () {",
      "  test('x', function () { this.toolbox.render(); });",
      "});",
      "before(async function () { if (cond) this.skip(); });",
      "",
    ].join("\n"),
    [[2, "callback"], [4, "callback"]],
  ],
  [
    "Cypress query (the issue's repro)",
    [
      "Commands.addQuery('contains', function contains(filter: string, text: string) {",
      "  return { type: this.hasPreviouslyLinkedCommand() ? 'child' : 'parent' };",
      "});",
      "",
    ].join("\n"),
    [[2, "callback"]],
  ],
  [
    "the same shape under unrelated names",
    ["register('k', function () { return this.value; });", "scope.on('x', async function* () { yield this.next; });", ""].join("\n"),
    [[1, "callback"], [2, "callback"]],
  ],
  [
    "a `new` argument",
    ["new SyntheticModule(['x'], function () {", "  this.setExport('x', 1);", "});", ""].join("\n"),
    [[2, "callback"]],
  ],
  [
    "a nested arrow function inside the callback",
    ["it('x', function () {", "  [1].forEach(() => this.skip());", "});", ""].join("\n"),
    [[2, "callback"]],
  ],
  ["`map` without `thisArg` inside a method", "class C { m() { return [1].map(function () { return this; }); } }\n", [[1, "callback"]]],
  [
    "a computed key of a method or field inside the callback",
    ["it('x', function () {", "  const o = { [this.key]() {} };", "  class C { [this.key] = 1; }", "});", ""].join("\n"),
    [[2, "callback"], [3, "callback"]],
  ],
];

/** Neighbours that keep their answer: the general message where `this` is not in a callback argument, silence where valid. */
const NEIGHBOURS: ReadonlyArray<[string, string, [number, Steer][]]> = [
  ["a function declaration", "function plain() { return this; }\n", [[1, "general"]]],
  ["module top level", "export const x = this;\n", [[1, "general"]]],
  ["a function expression assigned to a variable", "const f = function () { return this; };\n", [[1, "general"]]],
  ["a computed key of a method inside a function declaration", "function plain() { return { [this.key]() {} }; }\n", [[1, "general"]]],
  ["a function returned from an arrow inside a call argument", "run(() => { function g() { return this; } return g; });\n", [[1, "general"]]],
  ["a callback that declares `this`", "test('x', function (this: Mocha.Context) { this.skip(); });\n", []],
  ["an arrow function callback (lexical `this` at the top level)", "test('x', () => this.skip());\n", [[1, "general"]]],
  ["a callback with `thisArg`", "[1].map(function () { return this.y; }, ctx);\n", []],
  ["a capitalised function passed as an argument (a constructor)", "wrap(function Foo() { this.a = 1; });\n", []],
];

describe(RULE_ID, { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each(CALLBACKS)("steers %s to declare `this`", async (_name, source, expected) => {
    expect(await reported(source)).toEqual(expected);
  });

  it.each(NEIGHBOURS)("keeps its answer on %s", async (_name, source, expected) => {
    expect(await reported(source)).toEqual(expected);
  });

  it("with capIsConstructor off, steers a capitalised callback and keeps the general message elsewhere", async () => {
    const source = "wrap(function Foo() { this.a = 1; });\nfunction Bar() { this.b = 1; }\n";
    expect(await reported(source, { capIsConstructor: false })).toEqual([[1, "callback"], [2, "general"]]);
  });
});
