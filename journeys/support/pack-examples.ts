/**
 * What an installed pack says each of its rules catches and passes: the `examples` of its own `pack.json`, the oracle
 * of the generated pack journeys. A rule with no examples is not listed, so a new rule that ships examples is covered
 * with no change to a journey.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";

export interface ExampleFile {
  /** Relative to the repository the pack was added to. */
  path: string;
  text: string;
  /** The other files of the repository the rule reads across, written before the example (`docs/pack-format.md`, `examples`). */
  with?: Array<{ path: string; text: string }>;
}

export interface ShippedExample {
  ruleId: string;
  /** A file the rule reports. */
  caught: ExampleFile;
  /** The same rule's fix: the file at that path, written again, no longer has the finding. */
  passes: ExampleFile;
}

/**
 * The pack's rules that ship examples of code, in rule id order, read from `<installedPackDir>/pack.json`. A rule whose
 * examples have no `path` (a conversation rule's) steers on the session, not on a file, and is not listed.
 */
export function shippedExamples(installedPackDir: string): ShippedExample[] {
  const { rules } = JSON.parse(readFileSync(join(installedPackDir, "pack.json"), "utf8")) as {
    rules: Array<{ id: string; examples?: { caught: Partial<ExampleFile>; passes: Partial<ExampleFile> } }>;
  };
  return rules
    .flatMap((rule) => (rule.examples?.caught.path === undefined || rule.examples.passes.path === undefined ? [] : [{ ruleId: rule.id, caught: rule.examples.caught as ExampleFile, passes: rule.examples.passes as ExampleFile }]))
    .sort((a, b) => (a.ruleId < b.ruleId ? -1 : a.ruleId > b.ruleId ? 1 : 0));
}

/** The first `count` of `examples` by rule id: the same few rules in every run, whatever order the pack lists them in. */
export function sampleRules<T extends { ruleId: string }>(examples: T[], count: number): T[] {
  return [...examples].sort((a, b) => (a.ruleId < b.ruleId ? -1 : a.ruleId > b.ruleId ? 1 : 0)).slice(0, count);
}
