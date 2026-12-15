import { existsSync, mkdirSync, readFileSync, symlinkSync, utimesSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  attachPersonalRuleInConfig,
  clearPersonalCatalogCache,
  createdRulesDirectory,
  loadPersonalCatalog,
  PERSONAL_CONFIG_SCHEMA,
  PERSONAL_PUBLISHER,
  personalConfigPath,
  personalRulesDirectory,
  personalRulesStampSync,
  readCreatedRerailRule,
  readPersonalConfig,
  withPersonalRules,
  writePersonalConfig,
  writePersonalRuleFile,
} from "../../../../src/engine/index.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { codeRule, testBundle } from "../../../support/rule-configuration-builders.js";

const dirs: string[] = [];
let priorPersonalEnv: string | undefined;

beforeEach(() => {
  priorPersonalEnv = process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES;
  process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES = "1";
});

afterEach(async () => {
  if (priorPersonalEnv === undefined) delete process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES;
  else process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES = priorPersonalEnv;
  clearPersonalCatalogCache();
  await Promise.all(dirs.splice(0).map(dir => removeFolder(dir)));
});

async function tempHome(): Promise<string> {
  const dir = await mkdtemp(join(tmpdir(), "rerail-personal-pack-"));
  dirs.push(dir);
  return dir;
}

const VALID_RR_RULE = [
  '.policy "personal:no-todo-rr" revision 1',
  '.engine "0.3.0"',
  '.language "typescript"',
  '.description "No TODO comments in personal rules"',
  '.mode steer',
  '.scope include "**/*.ts"',
  '.match "TODO" -> report "NO_TODO" "Remove TODO."',
  "",
].join("\n");

describe("personal pack loader ($RERAIL_HOME/rules/ + config.json)", () => {
  it("loads hand-dropped .json and .rerail files with default all-repositories (*) targeting", async () => {
    const home = await tempHome();
    const rulesDir = personalRulesDirectory(home);
    mkdirSync(rulesDir, { recursive: true });
    writeFileSync(join(rulesDir, "no-print.json"), JSON.stringify({
      ...codeRule("personal:no-print", { mode: "steer" }),
      title: "No print calls",
    }), "utf8");
    writeFileSync(join(rulesDir, "no-todo.rerail"), VALID_RR_RULE, "utf8");

    const catalog = loadPersonalCatalog(home);
    expect(catalog.configError).toBeNull();
    expect(catalog.skipped).toEqual([]);
    expect([...catalog.rules.keys()].sort()).toEqual(["personal:no-print", "personal:no-todo-rr"]);

    const jsonEntry = catalog.rules.get("personal:no-print")!;
    expect(jsonEntry.repositories).toEqual(["*"]);
    expect(jsonEntry.folders).toEqual([""]);
    expect(jsonEntry.fileName).toBe("no-print.json");

    const rrEntry = catalog.rules.get("personal:no-todo-rr")!;
    expect(rrEntry.document.kind).toBe("rerail");
    expect(rrEntry.repositories).toEqual(["*"]);
    expect(rrEntry.folders).toEqual([""]);
  });

  it("narrows personal rule targeting via config.json and loads local personal packs[]", async () => {
    const home = await tempHome();
    const rulesDir = personalRulesDirectory(home);
    mkdirSync(rulesDir, { recursive: true });
    writeFileSync(join(rulesDir, "scoped.json"), JSON.stringify({
      ...codeRule("personal:scoped", { mode: "log" }),
      title: "Scoped rule",
    }), "utf8");

    const packDir = join(home, "custom-packs", "team-helper");
    mkdirSync(join(packDir, "rules"), { recursive: true });
    writeFileSync(join(packDir, "package.json"), JSON.stringify({
      name: "@personal/rerail-pack-team-helper",
      version: "0.1.0",
      license: "Apache-2.0",
      files: ["pack.json", "rules"],
      peerDependencies: { "@neralabs/rerail": ">=0.1.0-0" },
    }), "utf8");
    writeFileSync(join(packDir, "pack.json"), JSON.stringify({
      format: "rerail.rule-pack/v1",
      id: "team-helper",
      name: "Team Helper",
      category: "repository",
      covers: "Personal pack rules",
      reason: "Personal pack",
      honourSuppressionComments: true,
      match: { any: [{ files: ["**/*.ts"], label: "TypeScript" }] },
      rules: [{ id: "personal-extra-check", title: "Extra check", group: "General", mode: "steer", on: true, document: "rules/personal-extra-check.json" }],
    }), "utf8");
    writeFileSync(join(packDir, "rules", "personal-extra-check.json"), JSON.stringify({
      ...codeRule("personal-extra-check", { mode: "steer" }),
      title: "Extra check",
    }), "utf8");

    writePersonalConfig(home, {
      defaultLocation: "personal",
      rules: {
        "personal:scoped": { repositories: ["remote:github.com/acme/web"], folders: ["src"] },
      },
      packs: [
        { path: "custom-packs/team-helper", repositories: ["remote:github.com/acme/web"], folders: ["app"] },
      ],
    });

    const catalog = loadPersonalCatalog(home);
    expect(catalog.skipped).toEqual([]);
    expect(catalog.rules.get("personal:scoped")).toMatchObject({
      repositories: ["remote:github.com/acme/web"],
      folders: ["src"],
    });
    expect(catalog.packs).toHaveLength(1);
    expect(catalog.packs[0]!.pack.publisher).toBe(PERSONAL_PUBLISHER);
    expect(catalog.packs[0]!.repositories).toEqual(["remote:github.com/acme/web"]);
    expect(catalog.packs[0]!.folders).toEqual(["app"]);
  });

  it("refuses symlinked rule files and surfaces invalid config.json in skipped", async () => {
    const symlinkHome = await tempHome();
    const rulesDir = personalRulesDirectory(symlinkHome);
    mkdirSync(rulesDir, { recursive: true });
    const outside = join(symlinkHome, "outside.json");
    writeFileSync(outside, JSON.stringify({ ...codeRule("personal:sym", { mode: "steer" }), title: "Sym" }), "utf8");
    symlinkSync(outside, join(rulesDir, "sym.json"));

    const symCatalog = loadPersonalCatalog(symlinkHome);
    expect(symCatalog.rules.size).toBe(0);
    expect(symCatalog.skipped.some(entry => entry.reason.includes("not a regular file"))).toBe(true);

    // Invalid config.json fails closed (loads no personal rules) so scoped rules never accidentally widen to "*".
    const brokenHome = await tempHome();
    mkdirSync(personalRulesDirectory(brokenHome), { recursive: true });
    writeFileSync(join(personalRulesDirectory(brokenHome), "r.json"), JSON.stringify({
      ...codeRule("personal:r", { mode: "steer" }),
      title: "R",
    }), "utf8");
    writeFileSync(personalConfigPath(brokenHome), "{ broken json", "utf8");

    const brokenCatalog = loadPersonalCatalog(brokenHome);
    expect(brokenCatalog.rules.size).toBe(0);
    expect(brokenCatalog.configError).toMatch(/valid JSON/i);
    expect(brokenCatalog.skipped.some(entry => entry.path === personalConfigPath(brokenHome))).toBe(true);
  });

  it("returns the exact same cached personal catalog and composed RuleCatalog when stamps are unchanged", async () => {
    const home = await tempHome();
    const installed = testBundle();
    // Absent home short-circuits directly to `installed`.
    expect(personalRulesStampSync(home)).toBe("");
    expect(withPersonalRules(installed, home)).toBe(installed);

    const rulesDir = personalRulesDirectory(home);
    mkdirSync(rulesDir, { recursive: true });
    writeFileSync(join(rulesDir, "cached.json"), JSON.stringify({
      ...codeRule("personal:cached", { mode: "steer" }),
      title: "Cached rule",
    }), "utf8");

    const first = loadPersonalCatalog(home);
    const second = loadPersonalCatalog(home);
    expect(second).toBe(first);

    const composed1 = withPersonalRules(installed, home);
    const composed2 = withPersonalRules(installed, home);
    expect(composed2).toBe(composed1);
    expect(composed1.digest).not.toBe(installed.digest);
  });

  it("returns the catalog unchanged without reading ~/.rerail/ when RERAIL_EXPERIMENTAL_PERSONAL_RULES is unset", async () => {
    delete process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES;
    const home = await tempHome();
    const rulesDir = personalRulesDirectory(home);
    mkdirSync(rulesDir, { recursive: true });
    writeFileSync(join(rulesDir, "a.json"), JSON.stringify({
      ...codeRule("personal:a"),
      title: "Rule A",
    }), "utf8");
    writeFileSync(personalConfigPath(home), "{invalid json", "utf8");

    const installed = testBundle();
    const composed = withPersonalRules(installed, home);
    expect(composed).toBe(installed);
    expect(composed.skipped).toEqual(installed.skipped);
  });

  it("invalidates cached personal catalog and changes digest when editing a rule inside a personal pack", async () => {
    const home = await tempHome();
    const installed = testBundle();
    const packDir = join(home, "custom-packs", "live-pack");
    mkdirSync(join(packDir, "rules"), { recursive: true });
    writeFileSync(join(packDir, "package.json"), JSON.stringify({
      name: "@personal/rerail-pack-live-pack",
      version: "0.1.0",
      license: "Apache-2.0",
      files: ["pack.json", "rules"],
      peerDependencies: { "@neralabs/rerail": ">=0.1.0-0" },
    }), "utf8");
    writeFileSync(join(packDir, "pack.json"), JSON.stringify({
      format: "rerail.rule-pack/v1",
      id: "live-pack",
      name: "Live Pack",
      category: "repository",
      covers: "Live personal pack",
      reason: "Personal pack",
      honourSuppressionComments: true,
      match: { any: [{ files: ["**/*.ts"], label: "TypeScript" }] },
      rules: [{ id: "live-rule", title: "Live rule", group: "General", mode: "steer", on: true, document: "rules/live-rule.json" }],
    }), "utf8");
    const ruleFile = join(packDir, "rules", "live-rule.json");
    writeFileSync(ruleFile, JSON.stringify({
      ...codeRule("live-rule", { mode: "steer", message: "Original message" }),
      title: "Live rule",
    }), "utf8");
    writePersonalConfig(home, {
      defaultLocation: "team",
      rules: {},
      packs: [{ path: "custom-packs/live-pack", repositories: ["*"] }],
    });

    const before = withPersonalRules(installed, home);
    expect(before.personal?.packs[0]?.documents.get("live-rule")).toMatchObject({ rule: { clauses: [expect.objectContaining({ violation: expect.objectContaining({ message: "Original message" }) })] } });

    // Edit the pack rule file (advance mtime so stamp changes even within the same tick).
    writeFileSync(ruleFile, JSON.stringify({
      ...codeRule("live-rule", { mode: "log", message: "Updated message" }),
      title: "Live rule",
    }), "utf8");
    const future = new Date(Date.now() + 2000);
    utimesSync(ruleFile, future, future);

    const after = withPersonalRules(installed, home);
    expect(after.digest).not.toBe(before.digest);
    expect(after.personal?.packs[0]?.documents.get("live-rule")).toMatchObject({
      rule: { mode: "log", clauses: [expect.objectContaining({ violation: expect.objectContaining({ message: "Updated message" }) })] },
    });
  });

  it("keeps wildcard (*) repositories when attaching a folder to a hand-dropped personal rule", async () => {
    const home = await tempHome();
    const rulesDir = personalRulesDirectory(home);
    mkdirSync(rulesDir, { recursive: true });
    writeFileSync(join(rulesDir, "global.json"), JSON.stringify({
      ...codeRule("personal:global", { mode: "steer" }),
      title: "Global rule",
    }), "utf8");

    attachPersonalRuleInConfig(home, "personal:global", "remote:github.com/acme/web", "packages/app");
    const read = readPersonalConfig(home);
    expect(read.ok).toBe(true);
    if (read.ok) {
      expect(read.config.rules["personal:global"]).toMatchObject({
        repositories: ["*"],
        repositoryFolders: { "remote:github.com/acme/web": ["packages/app"] },
      });
    }
  });

  it("allows re-saving a personal .rerail rule with changed helper content (B4) while refusing another rule's conflicting helper (F11)", async () => {
    const home = await tempHome();
    const helperDir = createdRulesDirectory(join(home, "rerail.sqlite"));
    const lib1 = '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name).\n';
    const lib2 = '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name), name != "ok".\n';
    const makeRule = (id: string, lib: string) => {
      const read = readCreatedRerailRule(helperDir, {
        id,
        source: [
          `.policy "${id}" revision 1`,
          `.description "Rule ${id}"`,
          ".language python",
          ".mode steer",
          '#include "lib/shared.rerail"',
          '.violation P(at: node) code "P1" "No print."',
          'P(c) :- named_call(c, "print").',
          "",
        ].join("\n"),
        files: { "lib/shared.rerail": lib },
      });
      if (!read.ok) throw new Error(read.reason);
      return { kind: "rerail" as const, rule: read.rule };
    };

    writePersonalRuleFile(home, makeRule("personal:first-rr", lib1), { repositories: ["*"] });
    // B4: Re-saving the same rule id with updated helper content succeeds when no other rule shares that helper.
    writePersonalRuleFile(home, makeRule("personal:first-rr", lib2), { repositories: ["*"] });
    expect(readFileSync(join(personalRulesDirectory(home), "lib", "shared.rerail"), "utf8")).toBe(lib2);

    // F11: A different personal rule trying to overwrite that helper with different bytes is still refused.
    expect(() => writePersonalRuleFile(home, makeRule("personal:second-rr", lib1), { repositories: ["*"] }))
      .toThrow(/lib\/shared\.rerail.*different content/i);
    expect(readFileSync(join(personalRulesDirectory(home), "lib", "shared.rerail"), "utf8")).toBe(lib2);
  });

  it("rolls back config.json, existing rule file, overwritten helper, and newly created helper on post-write failure (F14/F21)", async () => {
    const home = await tempHome();
    const helperDir = createdRulesDirectory(join(home, "rerail.sqlite"));
    const lib1 = '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name).\n';
    const lib2 = '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name), name != "ok".\n';
    const extraLib = '.decl extra_flag(n: node)\nextra_flag(n) :- kind(n, "identifier").\n';

    const originalRead = readCreatedRerailRule(helperDir, {
      id: "personal:rollback-rr",
      source: [
        '.policy "personal:rollback-rr" revision 1',
        '.description "Original rr"',
        ".language python",
        ".mode steer",
        '#include "lib/existing.rerail"',
        '.violation P(at: node) code "P1" "Original"',
        'P(c) :- named_call(c, "print").',
        "",
      ].join("\n"),
      files: { "lib/existing.rerail": lib1 },
    });
    if (!originalRead.ok) throw new Error(originalRead.reason);
    const written = writePersonalRuleFile(home, { kind: "rerail", rule: originalRead.rule }, {
      repositories: ["remote:github.com/acme/repo-a"],
    });
    const originalRuleBytes = readFileSync(written.filePath, "utf8");

    const updatedRead = readCreatedRerailRule(helperDir, {
      id: "personal:rollback-rr",
      source: [
        '.policy "personal:rollback-rr" revision 2',
        '.description "Updated rr"',
        ".language python",
        ".mode log",
        '#include "lib/existing.rerail"',
        '#include "lib/added.rerail"',
        '.violation P(at: node) code "P1" "Updated"',
        'P(c) :- named_call(c, "print").',
        "",
      ].join("\n"),
      files: { "lib/existing.rerail": lib2, "lib/added.rerail": extraLib },
    });
    if (!updatedRead.ok) throw new Error(updatedRead.reason);

    expect(() =>
      writePersonalRuleFile(home, { kind: "rerail", rule: updatedRead.rule }, {
        repositories: ["remote:github.com/acme/repo-b"],
        afterFileWrite: () => {
          throw new Error("post-write failure");
        },
      }),
    ).toThrow("post-write failure");

    const configAfter = readPersonalConfig(home);
    expect(configAfter.ok).toBe(true);
    if (configAfter.ok) {
      expect(configAfter.config.rules["personal:rollback-rr"]?.repositories).toEqual(["remote:github.com/acme/repo-a"]);
    }
    expect(readFileSync(written.filePath, "utf8")).toBe(originalRuleBytes);
    expect(readFileSync(join(personalRulesDirectory(home), "lib", "existing.rerail"), "utf8")).toBe(lib1);
    expect(existsSync(join(personalRulesDirectory(home), "lib", "added.rerail"))).toBe(false);
  });
});
