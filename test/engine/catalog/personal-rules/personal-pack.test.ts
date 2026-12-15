import { mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  clearPersonalCatalogCache,
  loadPersonalCatalog,
  PERSONAL_CONFIG_SCHEMA,
  PERSONAL_PUBLISHER,
  personalConfigPath,
  personalRulesDirectory,
  personalRulesStampSync,
  withPersonalRules,
  writePersonalConfig,
} from "../../../../src/engine/index.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { codeRule, testBundle } from "../../../support/rule-configuration-builders.js";

const dirs: string[] = [];

afterEach(async () => {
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
});
