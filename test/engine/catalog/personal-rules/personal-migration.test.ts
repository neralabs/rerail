import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  addAttachment,
  clearPersonalCatalogCache,
  exportRulesDump,
  formatPersonalMigrationSummary,
  importRulesDump,
  libraryRules,
  listRepositoryRules,
  migratePersonalRulesIfNeeded,
  openRerailDatabase,
  PERSONAL_BACKUPS_FOLDER,
  personalMigrationStatePath,
  personalRulesDirectory,
  readPersonalConfig,
  readPersonalMigrationState,
  recordCheckout,
  removePersonalRuleFile,
  ruleAttachments,
  setRuleSetting,
  setUpRepository,
  upsertLibraryRule,
  withPersonalRules,
  type RerailDatabase,
} from "../../../../src/engine/index.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { codeRule, testBundle } from "../../../support/rule-configuration-builders.js";

const dirs: string[] = [];
const dbs: RerailDatabase[] = [];

afterEach(async () => {
  clearPersonalCatalogCache();
  for (const db of dbs.splice(0)) db.$client.close();
  await Promise.all(dirs.splice(0).map(dir => removeFolder(dir)));
});

async function tempDir(prefix: string): Promise<string> {
  const dir = await mkdtemp(join(tmpdir(), prefix));
  dirs.push(dir);
  return dir;
}

describe("personal rules migration (SQLite library_rules → $RERAIL_HOME/rules/ + config.json)", () => {
  it("records completion marker without creating backups/ when SQLite has 0 library_rules rows", async () => {
    const home = await tempDir("rerail-mig-empty-");
    const db = openRerailDatabase(join(home, "rerail.sqlite"));
    dbs.push(db);

    const outcome = await migratePersonalRulesIfNeeded(home);
    expect(outcome.status).toBe("nothing-to-migrate");
    expect(formatPersonalMigrationSummary(outcome)).toBeUndefined();
    expect(existsSync(personalMigrationStatePath(home))).toBe(true);
    expect(existsSync(join(home, PERSONAL_BACKUPS_FOLDER))).toBe(false);
    expect(readPersonalMigrationState(home)?.migratedRules).toBe(0);

    const again = await migratePersonalRulesIfNeeded(home);
    expect(again.status).toBe("already-migrated");
  });

  it("backs up SQLite, migrates rules with targeting/metadata, preserves archived rows, and prevents double-running", async () => {
    const home = await tempDir("rerail-mig-full-");
    const repoA = await tempDir("rerail-mig-repo-a-");
    const repoB = await tempDir("rerail-mig-repo-b-");
    const dbPath = join(home, "rerail.sqlite");
    const db = openRerailDatabase(dbPath);
    dbs.push(db);

    const bundle = testBundle();
    const checkoutA = recordCheckout(db, repoA, "person");
    const checkoutB = recordCheckout(db, repoB, "person");
    setUpRepository(db, checkoutA.repositoryKey, { packs: [], rules: [] });
    setUpRepository(db, checkoutB.repositoryKey, { packs: [], rules: [] });

    upsertLibraryRule(db, bundle, { ...codeRule("local:multi-folder", { mode: "steer" }), title: "Multi folder" }, "code", { changedByAgent: true });
    addAttachment(db, { repositoryKey: checkoutA.repositoryKey, folder: "api", sourceKind: "library_rule", sourceId: "local:multi-folder" });
    addAttachment(db, { repositoryKey: checkoutB.repositoryKey, folder: "web", sourceKind: "library_rule", sourceId: "local:multi-folder" });
    setRuleSetting(db, {
      owner: { kind: "repository", repositoryKey: checkoutA.repositoryKey },
      folder: "api",
      targetKind: "rule",
      targetId: "local:multi-folder",
      on: true,
      mode: "log",
      suppressions: null,
      config: null,
    });

    upsertLibraryRule(db, bundle, { ...codeRule("local:unattached", { mode: "log" }), title: "Unattached" }, "code");
    upsertLibraryRule(db, bundle, { ...codeRule("no-console-copy", { mode: "steer" }), title: "Copied rule" }, "code", { copiedFromRuleId: "no-console" });
    addAttachment(db, { repositoryKey: checkoutA.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "no-console-copy" });

    // Quarantined row with invalid JSON document should be skipped, not abort migration.
    db.$client.prepare(
      "INSERT INTO library_rules (rule_id, kind, document_json, revision, payload_hash, copied_from_rule_id, created_at, updated_at, changed_by_agent) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    ).run("local:broken", "code", "{ not json", 1, "sha256:broken", null, 1, 1, 0);

    const outcome = await migratePersonalRulesIfNeeded(home);
    expect(outcome.status).toBe("migrated");
    if (outcome.status === "migrated") {
      expect(outcome.migratedCount).toBe(3);
      expect(outcome.skipped.map(item => item.ruleId)).toEqual(["local:broken"]);
      expect(outcome.backupPath).toBeDefined();
      expect(existsSync(join(outcome.backupPath, "rerail.sqlite"))).toBe(true);
    }
    expect(formatPersonalMigrationSummary(outcome)).toContain("Migrated 3 personal rules");

    // Legacy SQLite rows stay archived in place for rollback.
    expect((db.$client.prepare("SELECT COUNT(*) AS count FROM library_rules").get() as { count: number }).count).toBe(4);
    expect(db.select().from(ruleAttachments).all()).toHaveLength(3);

    // Config captures per-repo folders, unattached rule, copiedFromRuleId, and changedByAgent.
    const configRead = readPersonalConfig(home);
    expect(configRead.ok).toBe(true);
    if (configRead.ok) {
      expect(configRead.config.rules["local:multi-folder"]).toMatchObject({
        repositories: [checkoutA.repositoryKey, checkoutB.repositoryKey].sort(),
        repositoryFolders: {
          [checkoutA.repositoryKey]: ["api"],
          [checkoutB.repositoryKey]: ["web"],
        },
        changedByAgent: true,
      });
      expect(configRead.config.rules["local:unattached"]).toMatchObject({ repositories: [] });
      expect(configRead.config.rules["no-console-copy"]).toMatchObject({
        repositories: [checkoutA.repositoryKey],
        copiedFromRuleId: "no-console",
      });
    }

    // Runtime loads migrated rules ONCE from filesystem and preserves rule_settings.
    const catalog = withPersonalRules(bundle, home);
    const viewA = listRepositoryRules(db, catalog, checkoutA.repositoryKey);
    const multiA = viewA.rules.filter(rule => rule.document.rule.id === "local:multi-folder");
    expect(multiA).toHaveLength(1);
    expect(multiA[0]!.attachmentFolder).toBe("api");
    expect(multiA[0]!.mode).toBe("log");

    // Removing the personal file does NOT resurrect the archived SQLite row.
    expect(removePersonalRuleFile(home, "local:multi-folder")).toBe(true);
    const afterRemove = listRepositoryRules(db, withPersonalRules(bundle, home), checkoutA.repositoryKey);
    expect(afterRemove.rules.some(rule => rule.document.rule.id === "local:multi-folder")).toBe(false);

    // Re-running migration is a strict no-op.
    const second = await migratePersonalRulesIfNeeded(home);
    expect(second.status).toBe("already-migrated");
  });

  it("round-trips personal rules, wildcard targeting, and defaultLocation via exportRulesDump / importRulesDump", async () => {
    const home1 = await tempDir("rerail-export-home1-");
    const home2 = await tempDir("rerail-export-home2-");
    const repo = await tempDir("rerail-export-repo-");
    const db1 = openRerailDatabase(join(home1, "rerail.sqlite"));
    const db2 = openRerailDatabase(join(home2, "rerail.sqlite"));
    dbs.push(db1, db2);

    const bundle = testBundle();
    const checkout = recordCheckout(db1, repo, "person");
    setUpRepository(db1, checkout.repositoryKey, { packs: [], rules: [] });

    mkdirSync(personalRulesDirectory(home1), { recursive: true });
    writeFileSync(join(personalRulesDirectory(home1), "global.json"), JSON.stringify({
      ...codeRule("personal:global", { mode: "steer" }),
      title: "Global personal rule",
    }), "utf8");
    writeFileSync(join(home1, "config.json"), JSON.stringify({
      schema: "rerail.config/1",
      defaultLocation: "personal",
      rules: {},
      packs: [],
    }), "utf8");

    const dump = exportRulesDump(db1, new Date());
    expect(dump.personal?.defaultLocation).toBe("personal");
    expect(dump.personal?.rules?.["personal:global"]?.repositories).toEqual(["*"]);

    importRulesDump(db2, bundle, dump);
    const importedConfig = readPersonalConfig(home2);
    expect(importedConfig.ok).toBe(true);
    if (importedConfig.ok) {
      expect(importedConfig.config.defaultLocation).toBe("personal");
    }
    const files = readdirSync(personalRulesDirectory(home2));
    expect(files.some(name => name.endsWith(".json") && readFileSync(join(personalRulesDirectory(home2), name), "utf8").includes("personal:global"))).toBe(true);
  });
});
