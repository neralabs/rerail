/**
 * The no-loss check of `rerail migrate`'s property tests (`losses.ts`) rejects reports that lie, and a report's folders
 * compare between two runs elsewhere (`comparable`).
 */
import { describe, expect, it } from "vitest";
import type { MigrationDocument } from "../../../src/engine/index.js";
import { comparable, losses } from "./losses.js";
import type { Tree } from "./trees.js";

describe("the no-loss oracle rejects lying reports", () => {
  const state = { root: "/repo", home: "/home", world: { ruleIds: ["kept"] }, homeWorld: { libraryRuleIds: [] } };
  const rows = { library_rules: [], rule_settings: [], rule_attachments: [], repositories: [], checkouts: [] };
  const before = { tree: { ".rerail/rules/kept.json": '{"id":"kept"}' }, home: {}, rows };
  const missing = { tree: {}, home: {}, rows };

  it.each(["keep", "move", "rewrite"] as const)("%s cannot excuse a missing rule or destination", outcome => {
    const lost = losses(state, before, missing, [{ kind: "rule", id: "kept", outcome, to: ".rerail/rules/kept.json", applied: true }]);
    expect(lost).toContain("rule kept was in a file and is in none, unreported");
    expect(lost.some(line => line.includes("destination does not hold its id"))).toBe(true);
  });

  it("checks a home destination's actual id, even when the database still holds the rule", () => {
    const database = { ...rows, library_rules: ['["kept"]'] };
    const after = { tree: {}, home: { "rules/kept.json": '{"id":"other"}' }, rows: database };
    const lost = losses(state, before, after, [{ kind: "rule", id: "kept", outcome: "move", to: "/home/rules/kept.json", applied: true }]);
    expect(lost.some(line => line.includes("destination does not hold its id"))).toBe(true);
  });

  it("redacts Windows backslash root and home paths inside comparable reports", () => {
    const first = { root: String.raw`D:\a\_temp\run-1\app`, home: String.raw`D:\a\_temp\run-1\home` };
    const second = { root: String.raw`D:\a\_temp\run-2\app`, home: String.raw`D:\a\_temp\run-2\home` };
    const doc = (where: typeof first): MigrationDocument => ({
      schema: "rerail.migrate/1",
      applied: true,
      repositoryFiles: true,
      home: where.home,
      repository: where.root,
      backup: `${where.home}\\backups\\migrate-1`,
      pending: false,
      repositoryPending: false,
      refused: [],
      steps: [{
        step: "configuration",
        title: "Configuration",
        scope: "repository",
        pending: true,
        lines: [`Saved in ${where.home}\\rules`],
        files: [{ path: `${where.root}\\.rerail\\rerail.json`, action: "write", diff: "" }],
        database: false,
        items: [],
        questions: [],
        applied: true,
        converged: true,
        result: [],
        waiting: null,
        stopped: null,
      }],
    });
    const rendered = comparable(doc(first), first);
    expect(rendered).toBe(comparable(doc(second), second));
    expect(rendered).not.toContain("run-1");
  });

  it.each(["row", "file"] as const)("checks symbolic home retention against the actual %s", location => {
    const home: Tree = location === "file" ? { "rules/kept.json": '{"id":"kept"}' } : {};
    const after = { tree: {}, home, rows: { ...rows, library_rules: location === "row" ? ['["kept"]'] : [] } };
    expect(losses(state, before, after, [{ kind: "rule", id: "kept", outcome: "keep", to: "home", applied: true }])).toEqual([]);
  });

  it("does not accept a repository-only rule as a home destination", () => {
    const after = { tree: before.tree, home: {}, rows };
    const lost = losses(state, before, after, [{ kind: "rule", id: "kept", outcome: "keep", to: "home", applied: true }]);
    expect(lost.some(line => line.includes("destination does not hold its id"))).toBe(true);
  });

  it("does not accept a home file as a database destination", () => {
    const after = { tree: {}, home: { "rules/kept.json": '{"id":"kept"}' }, rows };
    const lost = losses(state, before, after, [{ kind: "rule", id: "kept", outcome: "keep", to: "database", applied: true }]);
    expect(lost.some(line => line.includes("destination does not hold its id"))).toBe(true);
  });

  it("tracks rules already in the home and settings independently of a successful report", () => {
    const homeBefore = { tree: {}, home: { "rules/kept.json": '{"id":"kept"}' }, rows: { ...rows, rule_settings: ['["repo","rule","kept",0,"log"]'] } };
    const lost = losses(state, homeBefore, missing, [{ kind: "rule", id: "kept", outcome: "keep", applied: true }]);
    expect(lost).toContain("rule kept was in a file and is in none, unreported");
    expect(lost.some(line => line.startsWith("rule_settings lost "))).toBe(true);
  });

  it("only accepts an explicit refusal with a reason for absent data", () => {
    expect(losses(state, before, missing, [{ kind: "rule", id: "kept", outcome: "refuse", reason: "The engine cannot read it.", applied: false }])).toEqual([]);
    expect(losses(state, before, missing, [{ kind: "rule", id: "kept", outcome: "refuse", reason: "", applied: false }])).toContain("rule kept was in a file and is in none, unreported");
  });

  it.each([
    ["apps/admin console/.rerail/package.json", false],
    ["apps/admin console/package.json", true],
  ] as const)("checks the complete filename, including spaces: %s", (path, outside) => {
    const initial = { tree: { [path]: '{"version":"0.2.7"}' }, home: {}, rows };
    const after = { tree: { [path]: '{"version":"0.3.3"}' }, home: {}, rows };
    expect(losses(state, initial, after, []).some(line => line.startsWith("changed a file outside .rerail:"))).toBe(outside);
  });

  it("an unrelated refused file cannot excuse a removed pack", () => {
    const packed = { tree: { ".rerail/packs.json": '{"packs":[{"id":"react","version":"0.1.9"}]}' }, home: {}, rows };
    const unrelated = losses(state, packed, missing, [{ kind: "file", id: ".rerail/rules/broken.rerail", outcome: "refuse", reason: "Invalid syntax.", applied: false }]);
    expect(unrelated).toContain("pack react was listed and is not, unreported");
    expect(losses(state, packed, missing, [{ kind: "file", id: ".rerail/packs.json", outcome: "refuse", reason: "Invalid configuration.", applied: false }])).toEqual([]);
  });
});
