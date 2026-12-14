import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { outsideSecretPaths, runningLibraryRule, SECRET_PATH_GLOBS } from "../../../src/engine/catalog/agent-rule-scope.js";
import type { LibraryRule } from "../../../src/engine/catalog/repository-model.js";
import type { CodeRule } from "../../../src/engine/code-rule/code-rule-schema.js";
import { loadNativeBinding } from "../../../src/engine/native/native.js";
import { sensitiveByName } from "../../../src/engine/path-boundary.js";

const binding = loadNativeBinding();
const capabilities = readFileSync(new URL("../../../native/src/code_rule_dsl/capabilities.json", import.meta.url), "utf8");

/** A rule with a finding at every file its scope reads, read or not (a `file` query). */
const everyFile: CodeRule = {
  format: "rerail.policy/v1", id: "agent-probe", revision: 1, mode: "steer",
  clauses: [{ id: "here", violation: { code: "HERE", anchor: "witness.span", message: "here" }, forbid: { file: {} } }],
} as CodeRule;

function libraryRule(rule: CodeRule, changedByAgent: boolean): LibraryRule {
  return { document: { kind: "code", rule }, revision: 1, payloadHash: "sha256:x", copiedFromRuleId: null, createdAt: 1, updatedAt: 1, changedByAgent };
}

/** The paths of `paths` the rule as `rule` runs reports a finding at. */
function reported(rule: LibraryRule, paths: readonly string[]): string[] {
  const document = runningLibraryRule(rule).document;
  if (document.kind !== "code") throw new Error("a code rule");
  const compiled = binding.CodeRuleDslRuntime.compile(JSON.stringify(document.rule), "json", capabilities);
  const result = JSON.parse(compiled.evaluate(JSON.stringify({
    format: "rerail.repository-snapshot/v1", revision: 0, facts: [],
    files: paths.map(path => ({ path, language: "json", source: "{}\n" })),
  }), "report")) as { failures: unknown[]; violations: Array<{ path: string }> };
  expect(result.failures).toEqual([]);
  return result.violations.map(violation => violation.path).sort();
}

const PATHS = [
  "package.json", "src/settings.json", "keyboard.json", "config/app.json",
  "config/serviceaccount.json", "config/Service-Account-CI.JSON", "gcp-key.json", "deploy/SECRETS.json",
  "config/client_secret.json", "credentials.json", "home/.AWS/config.json", "ops/.ssh/known.json", "auth.json",
];

describe("a library rule a coding agent wrote", () => {
  it("runs on no file named like one holding secrets, judged as sensitiveByName judges a path", () => {
    expect(reported(libraryRule(everyFile, true), PATHS)).toEqual(PATHS.filter(path => !sensitiveByName(path)).sort());
    expect(PATHS.filter(path => sensitiveByName(path)).length).toBeGreaterThan(5);
  });

  it("keeps its own scope, less those files", () => {
    const scoped = { ...everyFile, scope: { include: ["config/**"], exclude: ["config/app.json"] } } as CodeRule;
    const running = runningLibraryRule(libraryRule(scoped, true)).document.rule as CodeRule;
    expect(running.scope).toEqual({ include: ["config/**"], exclude: ["config/app.json", ...SECRET_PATH_GLOBS] });
    expect(reported(libraryRule(scoped, true), PATHS)).toEqual([]);
  });

  it("is a person's rule again once a person writes it: it runs where its scope says", () => {
    const person = libraryRule(everyFile, false);
    expect(runningLibraryRule(person)).toBe(person);
    expect(reported(person, PATHS)).toEqual([...PATHS].sort());
  });

  it("runs as one rule in every catalog that reads it, as a checkout's own rule does", () => {
    const document = { kind: "code" as const, rule: everyFile };
    expect(outsideSecretPaths(document).rule).toBe(outsideSecretPaths(document).rule);
    expect(outsideSecretPaths(document).rule).toBe(runningLibraryRule(libraryRule(everyFile, true)).document.rule);
  });
});
