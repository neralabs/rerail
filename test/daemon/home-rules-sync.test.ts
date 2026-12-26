import { existsSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { startHomeRulesSync } from "../../src/daemon/home-rules-sync.js";
import { loadRuleCatalog, getLibraryRule, upsertLibraryRule, openRerailDatabase } from "../../src/engine/index.js";
import { codeRule, temporaryDirectory } from "../support/rule-configuration-builders.js";

interface SyncHooks {
  inSync: boolean;
  beforeLock?: () => void;
  plan?: () => void;
  backup?: (kind: string, label?: string) => void;
  write?: (label: string) => void;
  completed?: () => void;
}
const hooks = vi.hoisted((): SyncHooks => ({ inSync: false }));

vi.mock("../../src/engine/catalog/home-rules/home-rule-sync.js", async () => {
  const actual = await vi.importActual<typeof import("../../src/engine/catalog/home-rules/home-rule-sync.js")>("../../src/engine/catalog/home-rules/home-rule-sync.js");
  return {
    ...actual,
    syncHomeRules(...args: Parameters<typeof actual.syncHomeRules>) {
      hooks.inSync = true;
      try {
        return actual.syncHomeRules(...args);
      } finally {
        hooks.inSync = false;
      }
    },
    async withHomeRulesLock(...args: Parameters<typeof actual.withHomeRulesLock>) {
      try {
        hooks.beforeLock?.();
        return await actual.withHomeRulesLock(...args);
      } finally {
        const completed = hooks.completed;
        if (completed !== undefined) setImmediate(completed);
      }
    },
  };
});
vi.mock("../../src/engine/catalog/worktree-pack.js", async () => {
  const actual = await vi.importActual<typeof import("../../src/engine/catalog/worktree-pack.js")>("../../src/engine/catalog/worktree-pack.js");
  return {
    ...actual,
    folderPackCatalog(...args: Parameters<typeof actual.folderPackCatalog>) {
      const result = actual.folderPackCatalog(...args);
      if (hooks.inSync) hooks.plan?.();
      return result;
    },
  };
});
vi.mock("../../src/engine/migration/upgrade-migration.js", async () => {
  const actual = await vi.importActual<typeof import("../../src/engine/migration/upgrade-migration.js")>("../../src/engine/migration/upgrade-migration.js");
  return {
    ...actual,
    migrationWriter(before?: Parameters<typeof actual.migrationWriter>[0], owner?: string) {
      const writer = actual.migrationWriter((write, index) => {
        before?.(write, index);
        hooks.backup?.(write.kind, write.kind === "database" ? write.label : undefined);
      }, owner);
      return {
        ...writer,
        database<T>(label: string, action: () => T): T {
          const result = writer.database(label, action);
          hooks.write?.(label);
          return result;
        },
      };
    },
  };
});

afterEach(() => {
  delete hooks.beforeLock;
  delete hooks.plan;
  delete hooks.backup;
  delete hooks.write;
  delete hooks.completed;
  vi.useRealTimers();
});

describe("the daemon's personal rules", () => {
  it.each([
    ["file", "plan"], ["file", "backup"], ["file", "write"],
    ["database", "plan"], ["database", "backup"], ["database", "write"],
  ] as const)("picks up a %s edit during %s on the next check, without another edit", async (source, phase) => {
    const home = await temporaryDirectory();
    const path = join(home, "rerail.sqlite");
    const db = openRerailDatabase(path);
    const log = vi.fn();
    try {
      upsertLibraryRule(db, loadRuleCatalog(home), codeRule("local:daemon"), "code");
      await startHomeRulesSync(path, { log }).stop();
      const file = join(home, "rules", "daemon.json");
      const legacy = db.$client.prepare("SELECT document_json FROM library_rules WHERE rule_id = ?").get("local:daemon");
      const save = (message: string): void => {
        const rule = codeRule("local:daemon", { message });
        if (source === "file") writeFileSync(file, JSON.stringify(rule));
        else upsertLibraryRule(db, loadRuleCatalog(home), rule, "code");
      };
      const saves = phase === "plan" ? ["Saved while planning"] : ["First concurrent save", "Second concurrent save", "Last concurrent save"];
      const expected = saves.at(-1)!;
      const nextSave = (): void => {
        const message = saves.shift();
        if (message !== undefined) save(message);
      };
      if (phase === "plan") hooks.plan = nextSave;
      if (phase === "backup") hooks.backup = (kind, label) => {
        if (kind === "database" && (source === "file" || label === "home rules: record the exports written")) nextSave();
      };
      if (phase === "write") hooks.write = label => {
        if (source === "file" || label === "home rules: record the exports written") nextSave();
      };
      const { promise: firstPass, resolve: completed } = Promise.withResolvers<void>();
      hooks.completed = completed;
      if (phase !== "plan") save("Starts this pass");
      vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
      const sync = startHomeRulesSync(path, { intervalMs: 10, log });
      try {
        await firstPass;
        await vi.advanceTimersByTimeAsync(10);
      } finally {
        await sync.stop();
      }
      expect(JSON.stringify(getLibraryRule(db, "local:daemon")?.document)).toContain(expected);
      expect(readFileSync(file, "utf8")).toContain(expected);
      if (source === "file") expect(db.$client.prepare("SELECT document_json FROM library_rules WHERE rule_id = ?").get("local:daemon")).toEqual(legacy);
      expect(readdirSync(join(home, "backups"))).toHaveLength(2);
      expect(log).not.toHaveBeenCalled();
    } finally {
      db.$client.close();
    }
  });

  it("does not retry or back up an unchanged failing input, but recovers when that input changes", async () => {
    const home = await temporaryDirectory();
    const path = join(home, "rerail.sqlite");
    const db = openRerailDatabase(path);
    const messages: string[] = [];
    let fail = true;
    let attempts = 0;
    const first = Promise.withResolvers<void>();
    hooks.completed = first.resolve;
    hooks.backup = kind => {
      if (kind === "write") {
        attempts += 1;
        if (fail) throw new Error("The test disk is full");
      }
    };
    try {
      upsertLibraryRule(db, loadRuleCatalog(home), codeRule("local:daemon"), "code");
      vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "Date"] });
      const sync = startHomeRulesSync(path, { intervalMs: 10, log: line => messages.push(line) });
      try {
        await first.promise;
        const unchanged = Promise.withResolvers<void>();
        hooks.completed = unchanged.resolve;
        await vi.advanceTimersByTimeAsync(10);
        await unchanged.promise;
        expect(attempts).toBe(1);
        fail = false;
        // The next check would come as the 20 ms wait after the failure ends; 1 ms back, it comes within it.
        vi.setSystemTime(Date.now() - 1);
        const changed = Promise.withResolvers<void>();
        hooks.completed = changed.resolve;
        upsertLibraryRule(db, loadRuleCatalog(home), codeRule("local:daemon", { message: "Changed after failure" }), "code");
        await vi.advanceTimersByTimeAsync(10);
        await changed.promise;
      } finally {
        await sync.stop();
      }
      expect(attempts).toBe(3); // One failed write, then rules.json and the changed rule file.
      expect(messages.filter(line => line.includes("The test disk is full"))).toHaveLength(1);
      expect(readdirSync(join(home, "backups"))).toHaveLength(1);
      expect(readFileSync(join(home, "rules", "daemon.json"), "utf8")).toContain("Changed after failure");
    } finally {
      db.$client.close();
    }
  });

  it("confirms deletion on a separate check even when the missing-file stamp is unchanged, then imports recreation", async () => {
    const home = await temporaryDirectory();
    const path = join(home, "rerail.sqlite");
    const db = openRerailDatabase(path);
    const log = vi.fn();
    try {
      upsertLibraryRule(db, loadRuleCatalog(home), codeRule("local:daemon"), "code");
      await startHomeRulesSync(path, { log }).stop();
      const file = join(home, "rules", "daemon.json");
      const first = Promise.withResolvers<void>();
      hooks.completed = first.resolve;
      vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
      const sync = startHomeRulesSync(path, { intervalMs: 10, log });
      try {
        await first.promise;
        rmSync(file);
        const missing = Promise.withResolvers<void>();
        hooks.completed = missing.resolve;
        await vi.advanceTimersByTimeAsync(10);
        await missing.promise;
        expect(getLibraryRule(db, "local:daemon")).toBeDefined();

        const confirmed = Promise.withResolvers<void>();
        hooks.completed = confirmed.resolve;
        await vi.advanceTimersByTimeAsync(10);
        await confirmed.promise;
        expect(getLibraryRule(db, "local:daemon")).toBeUndefined();

        writeFileSync(file, JSON.stringify(codeRule("local:daemon", { message: "Recreated" })));
        const recreated = Promise.withResolvers<void>();
        hooks.completed = recreated.resolve;
        await vi.advanceTimersByTimeAsync(10);
        await recreated.promise;
      } finally {
        await sync.stop();
      }
      expect(JSON.stringify(getLibraryRule(db, "local:daemon")?.document)).toContain("Recreated");
      expect(log).not.toHaveBeenCalled();
    } finally {
      db.$client.close();
    }
  });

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

  it("retries a thrown pass after bounded backoff, preserves pending missing-file confirmation, and deduplicates error logs", async () => {
    const home = await temporaryDirectory();
    const path = join(home, "rerail.sqlite");
    const db = openRerailDatabase(path);
    const messages: string[] = [];
    let fail = false;
    try {
      upsertLibraryRule(db, loadRuleCatalog(home), codeRule("local:daemon"), "code");
      await startHomeRulesSync(path, { log: line => messages.push(line) }).stop();
      const file = join(home, "rules", "daemon.json");
      vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "Date"] });
      const first = Promise.withResolvers<void>();
      hooks.completed = first.resolve;
      const sync = startHomeRulesSync(path, { intervalMs: 10, log: line => messages.push(line) });
      try {
        await first.promise;
        rmSync(file);
        const missing = Promise.withResolvers<void>();
        hooks.completed = missing.resolve;
        await vi.advanceTimersByTimeAsync(10);
        await missing.promise;
        expect(getLibraryRule(db, "local:daemon")).toBeDefined();

        // Fail the confirmation pass; confirmedMissing must survive and retry after backoff without another edit.
        fail = true;
        hooks.backup = kind => {
          if (kind === "database" && fail) throw new Error("Transient busy database");
        };
        const failed = Promise.withResolvers<void>();
        hooks.completed = failed.resolve;
        await vi.advanceTimersByTimeAsync(10);
        await failed.promise;
        expect(getLibraryRule(db, "local:daemon")).toBeDefined();

        // Next tick (10ms < 20ms backoff) does not retry yet; at 20ms backoff it retries and completes removal.
        fail = false;
        const backedOff = Promise.withResolvers<void>();
        hooks.completed = backedOff.resolve;
        await vi.advanceTimersByTimeAsync(10);
        await backedOff.promise;
        expect(getLibraryRule(db, "local:daemon")).toBeDefined();

        const retried = Promise.withResolvers<void>();
        hooks.completed = retried.resolve;
        await vi.advanceTimersByTimeAsync(10);
        await retried.promise;
        expect(getLibraryRule(db, "local:daemon")).toBeUndefined();
      } finally {
        await sync.stop();
      }
      expect(messages.filter(line => line.includes("Transient busy database"))).toHaveLength(1);
    } finally {
      db.$client.close();
    }
  });

  it("backs up each distinct overwritten file and rule-row state across multiple saves in one daemon run", async () => {
    const home = await temporaryDirectory();
    const path = join(home, "rerail.sqlite");
    const db = openRerailDatabase(path);
    const log = vi.fn();
    try {
      upsertLibraryRule(db, loadRuleCatalog(home), codeRule("local:daemon", { message: "Version A" }), "code");
      await startHomeRulesSync(path, { log }).stop();
      const file = join(home, "rules", "daemon.json");
      vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
      const first = Promise.withResolvers<void>();
      hooks.completed = first.resolve;
      const sync = startHomeRulesSync(path, { intervalMs: 10, log });
      try {
        await first.promise;
        // First DB update exports Version B over Version A; second DB update exports Version C over Version B.
        upsertLibraryRule(db, loadRuleCatalog(home), codeRule("local:daemon", { message: "Version B" }), "code");
        const exportedB = Promise.withResolvers<void>();
        hooks.completed = exportedB.resolve;
        await vi.advanceTimersByTimeAsync(10);
        await exportedB.promise;

        upsertLibraryRule(db, loadRuleCatalog(home), codeRule("local:daemon", { message: "Version C" }), "code");
        const exportedC = Promise.withResolvers<void>();
        hooks.completed = exportedC.resolve;
        await vi.advanceTimersByTimeAsync(10);
        await exportedC.promise;

        // File edit imports Version D over Version C's row in the same daemon run.
        writeFileSync(file, JSON.stringify(codeRule("local:daemon", { message: "Version D" })));
        const importedD = Promise.withResolvers<void>();
        hooks.completed = importedD.resolve;
        await vi.advanceTimersByTimeAsync(10);
        await importedD.promise;
      } finally {
        await sync.stop();
      }
      expect(readFileSync(file, "utf8")).toContain("Version D");
      expect(JSON.stringify(getLibraryRule(db, "local:daemon")?.document)).toContain("Version D");
      const folders = readdirSync(join(home, "backups")).map(name => join(home, "backups", name));
      expect(folders).toHaveLength(2);
      const runBackup = folders.find(folder => existsSync(join(folder, "personal-rules.json")))!;
      const manifest = JSON.parse(readFileSync(join(runBackup, "backup.json"), "utf8")) as {
        files: { original: string; copy: string | null }[];
        history?: { original: string; copy: string | null }[];
      };
      const firstFile = manifest.files.find(entry => entry.original === file)!;
      expect(readFileSync(join(runBackup, firstFile.copy!), "utf8")).toContain("Version A");
      const laterFile = manifest.history?.find(entry => entry.original === file);
      expect(laterFile?.copy).toBeTruthy();
      expect(readFileSync(join(runBackup, laterFile!.copy!), "utf8")).toContain("Version B");
      const savedRows = JSON.parse(readFileSync(join(runBackup, "personal-rules.json"), "utf8")) as Record<string, unknown[]>;
      expect(Array.isArray(savedRows["local:daemon"])).toBe(true);
      expect(JSON.stringify(savedRows["local:daemon"])).toContain("Version B");
      expect(JSON.stringify(savedRows["local:daemon"])).toContain("Version C");
      expect(log).not.toHaveBeenCalled();
    } finally {
      db.$client.close();
    }
  });

  it("backs off before taking the lock when a failure happens before the stamp check, then recovers", async () => {
    const home = await temporaryDirectory();
    const path = join(home, "rerail.sqlite");
    const db = openRerailDatabase(path);
    const messages: string[] = [];
    let lockCalls = 0;
    let fail = true;
    try {
      upsertLibraryRule(db, loadRuleCatalog(home), codeRule("local:daemon", { message: "Pre-stamp retry" }), "code");
      vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "Date"] });
      const firstFailed = Promise.withResolvers<void>();
      hooks.completed = firstFailed.resolve;
      hooks.beforeLock = () => {
        lockCalls += 1;
        if (fail) throw new Error("Lock unavailable before stamp");
      };
      const sync = startHomeRulesSync(path, { intervalMs: 10, log: line => messages.push(line) });
      try {
        await firstFailed.promise;
        expect(lockCalls).toBe(1);
        expect(existsSync(join(home, "rules", "daemon.json"))).toBe(false);

        // Next tick (10ms < 20ms backoff) must skip before taking the lock or reading the stamp.
        fail = false;
        await vi.advanceTimersByTimeAsync(10);
        expect(lockCalls).toBe(1);
        expect(existsSync(join(home, "rules", "daemon.json"))).toBe(false);

        // At 20ms backoff expires: next pass acquires the lock, syncs the rule, and clears backoff.
        const recovered = Promise.withResolvers<void>();
        hooks.completed = recovered.resolve;
        await vi.advanceTimersByTimeAsync(10);
        await recovered.promise;
        expect(lockCalls).toBe(2);
        expect(readFileSync(join(home, "rules", "daemon.json"), "utf8")).toContain("Pre-stamp retry");
      } finally {
        await sync.stop();
      }
      expect(messages.filter(line => line.includes("Lock unavailable before stamp"))).toHaveLength(1);
    } finally {
      db.$client.close();
    }
  });
});
