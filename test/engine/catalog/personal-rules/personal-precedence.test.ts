import { mkdirSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  CheckoutCatalogs,
  clearPersonalCatalogCache,
  listRepositoryRules,
  openRerailDatabase,
  PERSONAL_CONFIG_SCHEMA,
  personalRulesDirectory,
  recordCheckout,
  setRuleSetting,
  setUpRepository,
  WORKTREE_PACK_ID,
  withPersonalRules,
  worktreeRuleCatalog,
  writePersonalConfig,
  type RerailDatabase,
} from "../../../../src/engine/index.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";
import { codeRule, testBundle } from "../../../support/rule-configuration-builders.js";

const dirs: string[] = [];
const dbs: RerailDatabase[] = [];
let priorPersonalEnv: string | undefined;

beforeEach(() => {
  priorPersonalEnv = process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES;
  process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES = "1";
});

afterEach(async () => {
  if (priorPersonalEnv === undefined) delete process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES;
  else process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES = priorPersonalEnv;
  clearPersonalCatalogCache();
  for (const db of dbs.splice(0)) db.$client.close();
  await Promise.all(dirs.splice(0).map(dir => removeFolder(dir)));
});

async function tempDir(prefix: string): Promise<string> {
  const dir = await mkdtemp(join(tmpdir(), prefix));
  dirs.push(dir);
  return dir;
}

describe("personal rules precedence, shadowed state, and CheckoutCatalogs composition", () => {
  it("gives .rerail/rules/ precedence over personal rules with the same id and surfaces shadowed state", async () => {
    const home = await tempDir("rerail-prec-home-");
    const repo = await tempDir("rerail-prec-repo-");
    const db = openRerailDatabase(join(home, "rerail.sqlite"));
    dbs.push(db);

    const checkout = recordCheckout(db, repo, "person");
    setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [] });

    // Both team `.rerail/rules/` and personal `~/.rerail/rules/` define `shared:no-print`.
    mkdirSync(join(repo, ".rerail", "rules"), { recursive: true });
    writeFileSync(join(repo, ".rerail", "rules", "team-no-print.json"), JSON.stringify({
      ...codeRule("shared:no-print", { mode: "steer", message: "Team rule message" }),
      title: "Team no print",
    }), "utf8");

    mkdirSync(personalRulesDirectory(home), { recursive: true });
    writeFileSync(join(personalRulesDirectory(home), "personal-no-print.json"), JSON.stringify({
      ...codeRule("shared:no-print", { mode: "log", message: "Personal rule message" }),
      title: "Personal no print",
    }), "utf8");
    writeFileSync(join(personalRulesDirectory(home), "personal-only.json"), JSON.stringify({
      ...codeRule("personal:only", { mode: "steer", message: "Personal only message" }),
      title: "Personal only",
    }), "utf8");

    const installed = testBundle();
    const catalog = withPersonalRules(worktreeRuleCatalog(installed, repo), home);

    const view = listRepositoryRules(db, catalog, checkout.repositoryKey, { checkoutPath: checkout.checkoutPath });
    const shared = view.rules.find(rule => rule.document.rule.id === "shared:no-print");
    expect(shared?.source).toEqual({ kind: "pack", id: WORKTREE_PACK_ID, packId: WORKTREE_PACK_ID });
    expect(shared?.mode).toBe("steer");
    expect(view.rules.some(rule => rule.document.rule.id === "personal:only" && rule.source.kind === "library_rule")).toBe(true);
    expect(view.shadowedPersonal).toEqual([{
      ruleId: "shared:no-print",
      title: "Personal no print",
      kind: "code",
      fileName: "personal-no-print.json",
      filePath: join(personalRulesDirectory(home), "personal-no-print.json"),
      folders: [""],
      shadowedBy: "worktree",
    }]);

    // Turning the worktree pack off lifts shadowing so the personal rule activates.
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: checkout.repositoryKey },
      folder: "",
      targetKind: "pack",
      targetId: WORKTREE_PACK_ID,
      on: false,
      mode: null,
      suppressions: null,
      config: null,
    });
    const worktreeOff = listRepositoryRules(db, catalog, checkout.repositoryKey, { checkoutPath: checkout.checkoutPath });
    expect(worktreeOff.shadowedPersonal).toEqual([]);
    const personalFallback = worktreeOff.rules.find(rule => rule.document.rule.id === "shared:no-print" && rule.source.kind === "library_rule");
    expect(personalFallback).toBeDefined();
    expect(personalFallback?.on).toBe(true);
  });

  it("applies rule_settings to personal rules and updates CheckoutCatalogs live when personal files change", async () => {
    const home = await tempDir("rerail-live-home-");
    const repo = await tempDir("rerail-live-repo-");
    const dbPath = join(home, "rerail.sqlite");
    const db = openRerailDatabase(dbPath);
    dbs.push(db);

    const checkout = recordCheckout(db, repo, "person");
    setUpTestRepository(repo, { packs: [] }, dbPath);

    mkdirSync(personalRulesDirectory(home), { recursive: true });
    writeFileSync(join(personalRulesDirectory(home), "p1.json"), JSON.stringify({
      ...codeRule("personal:p1", { mode: "steer" }),
      title: "Personal p1",
    }), "utf8");
    writePersonalConfig(home, {
      defaultLocation: "team",
      rules: {
        "personal:p1": { repositories: [checkout.repositoryKey], folders: ["src"], changedByAgent: true },
      },
      packs: [],
    });

    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: checkout.repositoryKey },
      folder: "",
      targetKind: "rule",
      targetId: "personal:p1",
      on: true,
      mode: "log",
      suppressions: null,
      config: null,
    });

    const catalogs = new CheckoutCatalogs(dbPath, { ruleCatalog: testBundle() });
    try {
      const version1 = catalogs.configurationVersion();
      const loaded1 = catalogs.catalog(checkout.checkoutPath);
      expect(loaded1.provenance()).toContainEqual(expect.objectContaining({ ruleId: "personal:p1" }));

      writeFileSync(join(personalRulesDirectory(home), "p2.json"), JSON.stringify({
        ...codeRule("personal:p2", { mode: "steer" }),
        title: "Personal p2",
      }), "utf8");

      expect(catalogs.configurationVersion()).not.toBe(version1);
      expect(loaded1.refresh()).toBe(true);
      expect(loaded1.provenance().map(rule => rule.ruleId).sort()).toEqual(["personal:p1", "personal:p2"]);
    } finally {
      catalogs.close();
    }
  });
});
