import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  addAttachment,
  clearPersonalCatalogCache,
  createdRulesDirectory,
  exportRulesDump,
  formatPersonalMigrationFailure,
  formatPersonalMigrationSummary,
  importRulesDump,
  libraryRules,
  listRepositoryRules,
  migratePersonalRulesIfNeeded,
  openRerailDatabase,
  PERSONAL_BACKUPS_FOLDER,
  personalConfigPath,
  personalMigrationStatePath,
  personalRulesDirectory,
  readCreatedRerailRule,
  readPersonalConfig,
  readPersonalMigrationState,
  recordCheckout,
  removePersonalRuleFile,
  ruleAttachments,
  ruleSettings,
  setRuleSetting,
  setUpRepository,
  storeLibraryRule,
  updatePersonalConfig,
  upsertLibraryRule,
  withHomeLock,
  withPersonalRules,
  writePersonalRuleFile,
  type RerailDatabase,
} from "../../../../src/engine/index.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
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
    const summary = formatPersonalMigrationSummary(outcome);
    expect(summary).toContain("Migrated 3 personal rules");
    expect(summary).toContain("local:broken");
    if (outcome.status === "migrated") expect(summary).toContain(outcome.backupPath);

    // Preserving SQLite updatedAt as file mtime prevents migrated rules from looking newly edited.
    const dbUpdatedAt = (db.$client.prepare("SELECT updated_at AS updatedAt FROM library_rules WHERE rule_id = ?").get("local:unattached") as { updatedAt: number }).updatedAt;
    const migratedStat = statSync(join(personalRulesDirectory(home), "unattached.json"));
    expect(Math.abs(migratedStat.mtimeMs - dbUpdatedAt)).toBeLessThan(2000);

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

  it.each([
    "partial-write-failure-keeps-scope-and-retries",
    "helper-conflict-leaves-incomplete-until-resolved",
    "busy-lock-returns-failed",
    "invalid-config-blocks-before-backup",
    "repeated-failure-reuses-existing-backup",
  ] as const)("handles migration failure path: %s", async scenario => {
    const home = await tempDir(`rerail-mig-fail-${scenario}-`);
    const repoA = await tempDir("rerail-mig-fail-a-");
    const repoOther = await tempDir("rerail-mig-fail-other-");
    const dbPath = join(home, "rerail.sqlite");
    const db = openRerailDatabase(dbPath);
    dbs.push(db);

    const bundle = testBundle();
    const checkoutA = recordCheckout(db, repoA, "person");
    const checkoutOther = recordCheckout(db, repoOther, "person");
    setUpRepository(db, checkoutA.repositoryKey, { packs: [], rules: [] });
    setUpRepository(db, checkoutOther.repositoryKey, { packs: [], rules: [] });

    if (scenario === "partial-write-failure-keeps-scope-and-retries") {
      upsertLibraryRule(db, bundle, { ...codeRule("local:first", { mode: "steer" }), title: "First" }, "code");
      upsertLibraryRule(db, bundle, { ...codeRule("local:second", { mode: "steer" }), title: "Second" }, "code");
      addAttachment(db, { repositoryKey: checkoutA.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:first" });
      addAttachment(db, { repositoryKey: checkoutA.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:second" });

      let writes = 0;
      const failed = await migratePersonalRulesIfNeeded(home, {
        writeRuleFile: (h, doc, opts) => {
          writes += 1;
          if (writes === 2) throw new Error("simulated disk error on second file");
          return writePersonalRuleFile(h, doc, opts);
        },
      });
      expect(failed.status).toBe("failed");
      expect(existsSync(personalMigrationStatePath(home))).toBe(false);
      // Because config.json was committed BEFORE rule files, local:first MUST stay scoped to repoA and never widen to "*".
      const otherView = listRepositoryRules(db, withPersonalRules(bundle, home), checkoutOther.repositoryKey);
      expect(otherView.rules.some(rule => rule.document.rule.id === "local:first")).toBe(false);
      const aView = listRepositoryRules(db, withPersonalRules(bundle, home), checkoutA.repositoryKey);
      expect(aView.rules.some(rule => rule.document.rule.id === "local:first")).toBe(true);

      // F16 / F21: Even if a stale config.json entry survived a hard crash for the unwritten second rule (no file on
      // disk), a new SQLite attachment added before retry MUST overwrite that stale entry when migration retries.
      updatePersonalConfig(home, current => ({
        ...current,
        rules: { ...current.rules, "local:second": { repositories: [checkoutA.repositoryKey] } },
      }));
      expect(existsSync(join(personalRulesDirectory(home), "second.json"))).toBe(false);
      addAttachment(db, { repositoryKey: checkoutOther.repositoryKey, folder: "pkg", sourceKind: "library_rule", sourceId: "local:second" });

      const retried = await migratePersonalRulesIfNeeded(home);
      expect(retried.status).toBe("migrated");
      expect(existsSync(personalMigrationStatePath(home))).toBe(true);
      expect(existsSync(join(personalRulesDirectory(home), "second.json"))).toBe(true);
      const cfgAfter = readPersonalConfig(home);
      expect(cfgAfter.ok).toBe(true);
      if (cfgAfter.ok) {
        expect(cfgAfter.config.rules["local:second"]?.repositories).toEqual([checkoutA.repositoryKey, checkoutOther.repositoryKey].sort());
        expect(cfgAfter.config.rules["local:second"]?.repositoryFolders?.[checkoutOther.repositoryKey]).toEqual(["pkg"]);
      }
      return;
    }

    if (scenario === "helper-conflict-leaves-incomplete-until-resolved") {
      const lib = '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name).\n';
      const source = [
        '.policy "local:with-helper" revision 1',
        '.description "No print via helper"',
        ".language python",
        ".mode steer",
        '#include "lib/shared.rerail"',
        '.violation P(at: node) code "P1" "No print."',
        'P(c) :- named_call(c, "print").',
        "",
      ].join("\n");
      const read = readCreatedRerailRule(createdRulesDirectory(db.$client.name), {
        id: "local:with-helper",
        source,
        files: { "lib/shared.rerail": lib },
      });
      if (!read.ok) throw new Error(read.reason);
      storeLibraryRule(db, bundle, { kind: "rerail", rule: read.rule });
      addAttachment(db, { repositoryKey: checkoutA.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:with-helper" });

      mkdirSync(join(personalRulesDirectory(home), "lib"), { recursive: true });
      writeFileSync(join(personalRulesDirectory(home), "lib", "shared.rerail"), "// different helper content\n", "utf8");

      const blocked = await migratePersonalRulesIfNeeded(home);
      expect(blocked.status).toBe("failed");
      expect(existsSync(personalMigrationStatePath(home))).toBe(false);
      if (blocked.status === "failed") {
        expect(blocked.skipped).toEqual([expect.objectContaining({ ruleId: "local:with-helper" })]);
        const msg = formatPersonalMigrationFailure(blocked);
        expect(msg).toContain("local:with-helper:");
        expect(msg).toContain(blocked.backupPath ?? "");
      }

      // Resolving the helper file allows retry to complete.
      writeFileSync(join(personalRulesDirectory(home), "lib", "shared.rerail"), lib, "utf8");
      const retried = await migratePersonalRulesIfNeeded(home);
      expect(retried.status).toBe("migrated");
      expect(existsSync(personalMigrationStatePath(home))).toBe(true);
      return;
    }

    if (scenario === "busy-lock-returns-failed") {
      upsertLibraryRule(db, bundle, { ...codeRule("local:locked", { mode: "steer" }), title: "Locked" }, "code");
      const outcome = await withHomeLock(
        home,
        {
          name: "personal-rules-migration",
          busy: () => new Error("lock busy"),
          waitMs: 0,
          withoutEngine: "folder",
        },
        async () => await migratePersonalRulesIfNeeded(home, { lockWaitMs: 30 }),
      );
      expect(outcome.status).toBe("failed");
      expect(existsSync(personalMigrationStatePath(home))).toBe(false);
      return;
    }

    if (scenario === "invalid-config-blocks-before-backup") {
      upsertLibraryRule(db, bundle, { ...codeRule("local:bad-cfg", { mode: "steer" }), title: "Bad cfg" }, "code");
      writeFileSync(personalConfigPath(home), "{ broken json", "utf8");
      const outcome = await migratePersonalRulesIfNeeded(home);
      expect(outcome.status).toBe("failed");
      expect(existsSync(personalMigrationStatePath(home))).toBe(false);
      // Preflight catches invalid config.json before taking a backup.
      expect(existsSync(join(home, PERSONAL_BACKUPS_FOLDER))).toBe(false);
      return;
    }

    // repeated-failure-reuses-existing-backup
    upsertLibraryRule(db, bundle, { ...codeRule("local:retry-backup", { mode: "steer" }), title: "Retry backup" }, "code");
    const failWrite = (): never => {
      throw new Error("disk full");
    };
    const first = await migratePersonalRulesIfNeeded(home, { writeRuleFile: failWrite });
    const second = await migratePersonalRulesIfNeeded(home, { writeRuleFile: failWrite });
    expect(first.status).toBe("failed");
    expect(second.status).toBe("failed");
    const backups = readdirSync(join(home, PERSONAL_BACKUPS_FOLDER));
    expect(backups).toHaveLength(1);
    if (first.status === "failed" && second.status === "failed") {
      expect(second.backupPath).toBe(first.backupPath);
    }
  });

  it("refuses export on invalid config or skipped personal files, preserves unmigrated SQLite rules alongside hand-dropped files, and validates config before import DB writes", async () => {
    const home = await tempDir("rerail-export-guards-");
    const repo = await tempDir("rerail-export-guards-repo-");
    const db = openRerailDatabase(join(home, "rerail.sqlite"));
    dbs.push(db);
    const bundle = testBundle();
    const checkout = recordCheckout(db, repo, "person");
    setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [] });

    // Before migration, adding a personal file must NOT drop unmigrated SQLite library rules from export.
    upsertLibraryRule(db, bundle, { ...codeRule("sqlite:kept", { mode: "steer" }), title: "SQLite kept" }, "code");
    mkdirSync(personalRulesDirectory(home), { recursive: true });
    writeFileSync(join(personalRulesDirectory(home), "dropped.json"), JSON.stringify({
      ...codeRule("personal:dropped", { mode: "log" }),
      title: "Dropped personal",
    }), "utf8");
    const preMigrationDump = exportRulesDump(db);
    expect(preMigrationDump.library.map(entry => (entry.rule as { id: string }).id).sort()).toEqual(["personal:dropped", "sqlite:kept"]);

    // Skipped personal file refuses export.
    writeFileSync(join(personalRulesDirectory(home), "broken.json"), "{ invalid json", "utf8");
    clearPersonalCatalogCache(home);
    expect(() => exportRulesDump(db)).toThrow(/skipped personal rule/i);

    // Invalid config.json refuses export.
    writeFileSync(personalConfigPath(home), "{ broken", "utf8");
    clearPersonalCatalogCache(home);
    expect(() => exportRulesDump(db)).toThrow(/invalid personal config/i);

    // Invalid config.json also refuses importRulesDump BEFORE mutating SQLite repositories/settings.
    const targetHome = await tempDir("rerail-import-invalid-cfg-");
    const targetDb = openRerailDatabase(join(targetHome, "rerail.sqlite"));
    dbs.push(targetDb);
    writeFileSync(personalConfigPath(targetHome), "{ broken", "utf8");
    const dumpWithSetting = {
      ...preMigrationDump,
      repositories: [{
        ...preMigrationDump.repositories[0]!,
        settings: [{ folder: "", targetKind: "rule" as const, targetId: "sqlite:kept", on: false, mode: null }],
      }],
    };
    expect(() => importRulesDump(targetDb, bundle, dumpWithSetting)).toThrow(/valid JSON/i);
    expect(targetDb.select().from(ruleSettings).all()).toEqual([]);
  });

  it("keys backups on migration input digest, reuses across unrelated DB writes, prunes stale/incomplete backups (F17/F19), and treats missing library_rules table as nothing-to-migrate", async () => {
    const home = await tempDir("rerail-mig-incomplete-backup-");
    const repoA = await tempDir("rerail-mig-backup-repo-a-");
    const repoB = await tempDir("rerail-mig-backup-repo-b-");
    const db = openRerailDatabase(join(home, "rerail.sqlite"));
    dbs.push(db);
    const checkoutA = recordCheckout(db, repoA, "person");
    const checkoutB = recordCheckout(db, repoB, "person");
    upsertLibraryRule(db, testBundle(), { ...codeRule("local:fresh-backup", { mode: "steer" }), title: "Fresh backup" }, "code");

    // Simulate a crashed earlier backup containing rerail.sqlite but no backup-complete.json marker.
    const incompleteDir = join(home, PERSONAL_BACKUPS_FOLDER, "pre-personal-rules-migration-2026-01-01T00-00-00-000Z");
    mkdirSync(incompleteDir, { recursive: true });
    writeFileSync(join(incompleteDir, "rerail.sqlite"), "partial", "utf8");

    const failWrite = (): never => {
      throw new Error("simulated failure");
    };
    const first = await migratePersonalRulesIfNeeded(home, { writeRuleFile: failWrite, now: new Date("2026-01-02T00:00:00.000Z") });
    expect(first.status).toBe("failed");
    const firstBackup = first.status === "failed" ? first.backupPath! : "";
    expect(firstBackup).not.toBe(incompleteDir);
    expect(existsSync(incompleteDir)).toBe(false);
    expect(existsSync(join(firstBackup, "backup-complete.json"))).toBe(true);

    // Unrelated DB write + WAL checkpoint does NOT change migration inputDigest, so existing backup is reused.
    db.$client.prepare("INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES (?, ?, 1, 1)").run("remote:github.com/acme/unrelated", "unrelated");
    db.$client.pragma("wal_checkpoint(TRUNCATE)");
    const second = await migratePersonalRulesIfNeeded(home, { writeRuleFile: failWrite, now: new Date("2026-01-02T00:01:00.000Z") });
    expect(second.status).toBe("failed");
    if (second.status === "failed") expect(second.backupPath).toBe(firstBackup);

    // Changing rule_attachments (even uncheckpointed in WAL) changes inputDigest -> fresh backup; after 3 distinct
    // failed backups (firstBackup, secondBackup, thirdBackup), pruning keeps [firstBackup, thirdBackup] and drops the
    // middle backup so the original pre-migration snapshot is never deleted (B6).
    addAttachment(db, { repositoryKey: checkoutA.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:fresh-backup" });
    const third = await migratePersonalRulesIfNeeded(home, { writeRuleFile: failWrite, now: new Date("2026-01-02T00:02:00.000Z") });
    expect(third.status).toBe("failed");
    const secondBackup = third.status === "failed" ? third.backupPath! : "";
    expect(secondBackup).not.toBe(firstBackup);

    addAttachment(db, { repositoryKey: checkoutB.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:fresh-backup" });
    const fourth = await migratePersonalRulesIfNeeded(home, { writeRuleFile: failWrite, now: new Date("2026-01-02T00:03:00.000Z") });
    expect(fourth.status).toBe("failed");
    const thirdBackup = fourth.status === "failed" ? fourth.backupPath! : "";
    expect(thirdBackup).not.toBe(firstBackup);
    expect(thirdBackup).not.toBe(secondBackup);

    expect(existsSync(firstBackup)).toBe(true);
    expect(existsSync(secondBackup)).toBe(false);
    expect(existsSync(thirdBackup)).toBe(true);
    const remainingBackups = readdirSync(join(home, PERSONAL_BACKUPS_FOLDER)).sort();
    expect(remainingBackups).toEqual([basename(firstBackup), basename(thirdBackup)].sort());

    const final = await migratePersonalRulesIfNeeded(home, { now: new Date("2026-01-02T00:04:00.000Z") });
    expect(final.status).toBe("migrated");

    // An empty 0-byte rerail.sqlite lacking the library_rules table (as in CLI status tests) is a clean no-op.
    const minimalHome = await tempDir("rerail-mig-no-table-");
    writeFileSync(join(minimalHome, "rerail.sqlite"), "");
    const noTable = await migratePersonalRulesIfNeeded(minimalHome);
    expect(noTable).toEqual({ status: "nothing-to-migrate", migratedCount: 0, skipped: [] });
    expect(existsSync(personalMigrationStatePath(minimalHome))).toBe(false);
  });
});
