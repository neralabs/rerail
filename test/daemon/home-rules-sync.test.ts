import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { startHomeRulesSync } from "../../src/daemon/home-rules-sync.js";
import { loadRuleCatalog, getLibraryRule, upsertLibraryRule, openRerailDatabase } from "../../src/engine/index.js";
import { codeRule, temporaryDirectory } from "../support/rule-configuration-builders.js";

describe("the daemon's personal rules", () => {
  it("migrates once with a full backup, then preserves prior rule rows without copying session history on each save", async () => {
    const home = await temporaryDirectory();
    const path = join(home, "rerail.sqlite");
    const db = openRerailDatabase(path);
    const logs: string[] = [];
    try {
      upsertLibraryRule(db, loadRuleCatalog(home), codeRule("local:daemon"), "code");
      // stop joins the real first pass; no polling or real-clock interval wait.
      await startHomeRulesSync(path, { log: line => logs.push(line) }).stop();
      expect(logs).toEqual([]);
      const file = join(home, "rules", "daemon.json");
      expect(JSON.parse(readFileSync(file, "utf8")).id).toBe("local:daemon");
      if (process.platform !== "win32") {
        expect(statSync(file).mode & 0o777).toBe(0o600);
        expect(statSync(join(home, "rules.json")).mode & 0o777).toBe(0o600);
      }
      for (const message of ["First save", "Second save", "Third save"]) {
        writeFileSync(file, JSON.stringify(codeRule("local:daemon", { message })));
        await startHomeRulesSync(path, { log: line => logs.push(line) }).stop();
        expect(JSON.stringify(getLibraryRule(db, "local:daemon")?.document)).toContain(message);
      }
      const backups = readdirSync(join(home, "backups")).map(name => join(home, "backups", name));
      expect(backups.filter(folder => existsSync(join(folder, "rerail.sqlite")))).toHaveLength(1);
      const rowBackups = backups.filter(folder => existsSync(join(folder, "personal-rules.json")));
      expect(rowBackups).toHaveLength(3);
      expect(rowBackups.map(folder => readFileSync(join(folder, "personal-rules.json"), "utf8")).join("\n")).toContain("First save");
      expect(logs).toEqual([]);
    } finally {
      db.$client.close();
    }
  });
});
