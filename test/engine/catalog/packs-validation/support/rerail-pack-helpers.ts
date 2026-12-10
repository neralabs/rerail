/**
 * Shared fixture pack copy/edit helpers for the `.rerail` `validatePack` tests (`test/engine/catalog/packs-validation/`).
 */
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach } from "vitest";
import { z } from "zod";
import type { PackCheckName, PackValidation } from "../../../../../conformance/pack-validation.js";
import { fixturesPath } from "../../../../support/oracles.js";
import { removeFolderSync } from "../../../../support/platform/remove-folder.js";

export const FIXTURES = fixturesPath("packs");
export const ASSERT = "rr-sample-assert";
export const PASSES = { path: "src/a.py", text: "x = 1\n" };
export const UNPARSED = "pack.json does not parse; see check 1";

export const writeJson = (path: string, value: unknown): void => writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`);
export const editJson = (path: string, edit: (value: Record<string, unknown>) => unknown): void =>
  writeJson(path, edit(z.record(z.string(), z.unknown()).parse(JSON.parse(readFileSync(path, "utf8")))));

/** Rewrites the text of the pack's `.rerail` rule `id`. */
export const editRule = (id: string, edit: (text: string) => string) => (directory: string): void => {
  const path = join(directory, "rules", `${id}.rerail`);
  writeFileSync(path, edit(readFileSync(path, "utf8")));
};

/** Rewrites rule `id`'s entry in pack.json. */
export const editEntry = (id: string, edit: (rule: Record<string, unknown>) => Record<string, unknown>) => (directory: string): void =>
  editJson(join(directory, "pack.json"), pack => ({
    ...pack,
    rules: z.array(z.record(z.string(), z.unknown())).parse(pack.rules).map(rule => (rule.id === id ? edit(rule) : rule)),
  }));

export const examples = (caught: unknown, passes: unknown) => (rule: Record<string, unknown>): Record<string, unknown> => ({ ...rule, examples: { caught, passes } });

export const failing = (validation: PackValidation): Partial<Record<PackCheckName, string[]>> =>
  Object.fromEntries(Object.entries(validation.checks).filter(([, failures]) => failures.length > 0));

/** Registers `afterEach` clean-up and returns a `changed(name, change)` factory for temporary fixture pack copies. */
export function fixturePackCopies(): (name: string, change: (directory: string) => void) => string {
  const temporary: string[] = [];
  afterEach(() => {
    for (const directory of temporary.splice(0)) removeFolderSync(directory);
  });
  return (name, change) => {
    const parent = mkdtempSync(join(tmpdir(), "rerail-packs-"));
    temporary.push(parent);
    const directory = join(parent, name);
    cpSync(join(FIXTURES, name), directory, { recursive: true });
    change(directory);
    return directory;
  };
}
