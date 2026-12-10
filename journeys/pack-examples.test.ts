import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { sampleRules, shippedExamples } from "./support/pack-examples.js";

const example = (text: string) => ({ caught: { path: "src/a.ts", text: `bad ${text}` }, passes: { path: "src/a.ts", text: `good ${text}` } });

describe("the examples an installed pack ships", () => {
  let folder: string | undefined;
  afterEach(() => {
    if (folder !== undefined) rmSync(folder, { recursive: true, force: true });
    folder = undefined;
  });

  it("lists the rules that ship examples, in rule id order, and leaves out the rest", () => {
    folder = mkdtempSync(join(tmpdir(), "pack-examples-"));
    writeFileSync(join(folder, "pack.json"), JSON.stringify({ rules: [{ id: "b", examples: example("b") }, { id: "none" }, { id: "a", examples: example("a") }] }));
    expect(shippedExamples(folder)).toEqual([{ ruleId: "a", ...example("a") }, { ruleId: "b", ...example("b") }]);
  });

  it("keeps the other files an example reads across, and leaves out an example with no file", () => {
    folder = mkdtempSync(join(tmpdir(), "pack-examples-"));
    const withFile = { path: "lib/settings.py", text: "DEBUG = False\n" };
    const crossFile = { caught: { ...example("c").caught, with: [withFile] }, passes: { ...example("c").passes, with: [withFile] } };
    writeFileSync(join(folder, "pack.json"), JSON.stringify({ rules: [{ id: "c", examples: crossFile }, { id: "talk", examples: { caught: { text: "x" }, passes: { text: "y" } } }] }));
    expect(shippedExamples(folder)).toEqual([{ ruleId: "c", ...crossFile }]);
  });

  it("samples the first rules by rule id, whatever order they come in", () => {
    const rules = ["d", "b", "a", "c"].map((ruleId) => ({ ruleId }));
    expect(sampleRules(rules, 3)).toEqual([{ ruleId: "a" }, { ruleId: "b" }, { ruleId: "c" }]);
    expect(sampleRules(rules.slice(0, 2), 3)).toHaveLength(2);
    expect(rules.map((rule) => rule.ruleId)).toEqual(["d", "b", "a", "c"]);
  });
});
