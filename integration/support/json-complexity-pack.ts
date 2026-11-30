import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fixturesPath } from "../../test/support/oracles.js";

/** The complexity pack's Python rule. */
const COMPLEXITY_PYTHON_RULE = "complexity-cyclomatic-python";

/**
 * A copy at `folder` of this checkout's complexity pack, same package, holding only its Python rule, written as a JSON
 * code rule (the rule as it was before the pack shipped `.rerail`, fixtures/host/code-rule-dsl/). A JSON rule is
 * checked at the edit's own result, so the hook's answer to the edit carries its steer; a `.rerail` rule's run goes on
 * after the edit and steers at a later boundary.
 */
export function jsonComplexityPack(folder: string): string {
  const complexity = resolve("packs", "complexity");
  const document = `rules/${COMPLEXITY_PYTHON_RULE}.json`;
  mkdirSync(join(folder, "rules"), { recursive: true });
  copyFileSync(join(complexity, "package.json"), join(folder, "package.json"));
  copyFileSync(fixturesPath("host", "code-rule-dsl", `${COMPLEXITY_PYTHON_RULE}.json`), join(folder, document));
  const pack = JSON.parse(readFileSync(join(complexity, "pack.json"), "utf8")) as { rules: { id: string }[] };
  const rules = pack.rules.filter(rule => rule.id === COMPLEXITY_PYTHON_RULE).map(rule => ({ ...rule, document }));
  writeFileSync(join(folder, "pack.json"), JSON.stringify({ ...pack, rules }, null, 2));
  return folder;
}
