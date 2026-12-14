import { appendFileSync, cpSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import type * as FsModule from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { loadRuleCatalog, watchInstalledRuleCatalog } from "../../../../src/engine/catalog/rule-catalog.js";
import { setRuleSetting } from "../../../../src/engine/catalog/rule-configuration.js";
import { CheckoutCatalogs } from "../../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { openRerailDatabase } from "../../../../src/engine/storage/database.js";
import { ruleDocumentDigest } from "../../../../src/engine/stable-json.js";
import { installPackDirectory } from "../../../support/installed-packs.js";
import { fixturesPath } from "../../../support/oracles.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";

const fsCounts = vi.hoisted(() => ({
  readFileSync: 0,
  readdirSync: 0,
  statSync: 0,
  lstatSync: 0,
  counting: false,
}));

vi.mock("node:fs", async importOriginal => {
  const actual = await importOriginal<typeof FsModule>();
  const wrap = <T extends (...args: never[]) => unknown>(key: "readFileSync" | "readdirSync" | "statSync" | "lstatSync", fn: T): T =>
    ((...args: Parameters<T>) => {
      if (fsCounts.counting) fsCounts[key] += 1;
      return fn(...args);
    }) as T;
  return {
    ...actual,
    readFileSync: wrap("readFileSync", actual.readFileSync),
    readdirSync: wrap("readdirSync", actual.readdirSync),
    statSync: wrap("statSync", actual.statSync),
    lstatSync: wrap("lstatSync", actual.lstatSync),
  };
});

const SAMPLE = fixturesPath("packs", "rr-sample");
const LIBRARY = join("rules", "lib", "sample-calls.rerail");
const temporary: string[] = [];

afterEach(() => {
  fsCounts.counting = false;
  for (const directory of temporary.splice(0)) removeFolderSync(directory);
});

function samplePackCopy(): string {
  const parent = realpathSync(mkdtempSync(join(tmpdir(), "rerail-catalog-cache-")));
  temporary.push(parent);
  const directory = join(parent, "rr-sample");
  cpSync(SAMPLE, directory, { recursive: true });
  return directory;
}

describe("loadRuleCatalog cache and CheckoutCatalogs signature scope", { timeout: 120_000 }, () => {
  it("performs zero readFileSync and zero readdirSync calls on a warm cache hit while still seeing second-writer edits", () => {
    const installed = installPackDirectory(samplePackCopy(), "rr-sample");
    const home = process.env.RERAIL_HOME!;
    const first = loadRuleCatalog(home);
    expect(first.packs.has("rr-sample")).toBe(true);

    fsCounts.readFileSync = 0;
    fsCounts.readdirSync = 0;
    fsCounts.statSync = 0;
    fsCounts.counting = true;
    const hit = loadRuleCatalog(home);
    fsCounts.counting = false;

    expect(hit).toBe(first);
    expect(fsCounts.readFileSync).toBe(0);
    expect(fsCounts.readdirSync).toBe(0);

    // Second-writer edit to an included .rerail file invalidates immediately.
    appendFileSync(join(installed, LIBRARY), "// external edit\n");
    const afterEdit = loadRuleCatalog(home);
    expect(afterEdit).not.toBe(first);
    expect(ruleDocumentDigest(afterEdit.documents.get("rr-sample-print-call")!)).not.toBe(
      ruleDocumentDigest(first.documents.get("rr-sample-print-call")!),
    );

    // Second-writer change to packs/package.json (unrecording a pack) invalidates immediately.
    const packsManifest = join(home, "packs", "package.json");
    writeFileSync(packsManifest, JSON.stringify({ name: "rerail-installed-packs", private: true, dependencies: {} }));
    const afterUnrecord = loadRuleCatalog(home);
    expect(afterUnrecord).not.toBe(afterEdit);
    expect(afterUnrecord.packs.has("rr-sample")).toBe(false);
    expect(afterUnrecord.skipped.length).toBeGreaterThan(0);
  });

  it("memoizes consecutive checkout signature checks inside withinSignatureScope and invalidates on external database writes", async () => {
    installPackDirectory(samplePackCopy(), "rr-sample");
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-sig-scope-")));
    temporary.push(root);
    const databasePath = join(root, "rerail.sqlite");
    const repoKey = setUpTestRepository(root, { packs: ["rr-sample"] }, databasePath);
    const catalogs = new CheckoutCatalogs(databasePath);
    const external = openRerailDatabase(databasePath);
    try {
      const conversation = catalogs.conversationRules(root, "");
      const code = catalogs.catalog(root);
      // Warm once outside the scope.
      conversation.signature();
      code.refresh();

      fsCounts.statSync = 0;
      fsCounts.counting = true;
      const singleCallStats = await catalogs.withinSignatureScope(async () => {
        const firstSig = conversation.signature();
        const statsAfterFirst = fsCounts.statSync;
        const changed = code.refresh();
        const statsAfterSecond = fsCounts.statSync;
        const secondSig = conversation.signature();
        const statsAfterThird = fsCounts.statSync;
        expect(changed).toBe(false);
        expect(secondSig).toBe(firstSig);
        return { statsAfterFirst, statsAfterSecond, statsAfterThird };
      });
      fsCounts.counting = false;

      expect(singleCallStats.statsAfterFirst).toBeGreaterThan(0);
      expect(singleCallStats.statsAfterSecond).toBe(singleCallStats.statsAfterFirst);
      expect(singleCallStats.statsAfterThird).toBe(singleCallStats.statsAfterFirst);

      // Unrelated writes to sessions/events bump PRAGMA data_version but must not bust withinSignatureScope.
      await catalogs.withinSignatureScope(async () => {
        const before = conversation.signature();
        external.$client
          .prepare("INSERT INTO sessions (session_id, host, cwd, started_at) VALUES (?, 'claude-code', ?, 1)")
          .run("s-unrelated", root);
        external.$client
          .prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json) VALUES ('s-unrelated', 'ev-1', 'turn-end', 1, '{}')")
          .run();
        fsCounts.statSync = 0;
        fsCounts.counting = true;
        expect(code.refresh()).toBe(false);
        expect(conversation.signature()).toBe(before);
        fsCounts.counting = false;
        expect(fsCounts.statSync).toBe(0);
      });

      // External SQLite rule-configuration change inside a scope still invalidates immediately.
      await catalogs.withinSignatureScope(async () => {
        const before = conversation.signature();
        setRuleSetting(external, {
          owner: { kind: "repository", repositoryKey: repoKey },
          folder: "",
          targetKind: "rule",
          targetId: "rr-sample-assert",
          on: false,
          mode: null,
        });
        const after = conversation.signature();
        expect(after).not.toBe(before);
        expect(code.refresh()).toBe(true);
      });

      // Second-writer edit to .rerail/rules/ is detected immediately on the next scope.
      const rulesDir = join(root, ".rerail", "rules");
      mkdirSync(rulesDir, { recursive: true });
      writeFileSync(
        join(rulesDir, "local-test.json"),
        JSON.stringify({
          format: "rerail.policy/v1",
          id: "local:test",
          revision: 1,
          mode: "steer",
          description: "No debugger",
          scope: { include: ["**/*.ts"], exclude: [] },
          clauses: [
            {
              id: "no-debugger",
              violation: { code: "NO_DEBUGGER", anchor: "witness.span", message: "Remove debugger" },
              forbid: { regex: { pattern: "\\bdebugger\\b", source: "file.content" } },
            },
          ],
        }),
      );
      await catalogs.withinSignatureScope(async () => {
        expect(code.refresh()).toBe(true);
        expect(code.snapshot().codeRules.some(entry => entry.id === "local:test")).toBe(true);
      });
    } finally {
      external.$client.close();
      catalogs.close();
    }
  });

  it("performs zero statSync calls while watchInstalledRuleCatalog is clean and reloads on second-writer edits", async () => {
    const installed = installPackDirectory(samplePackCopy(), "rr-sample");
    const home = process.env.RERAIL_HOME!;
    const stop = watchInstalledRuleCatalog(home);
    try {
      const first = loadRuleCatalog(home);
      expect(first.packs.has("rr-sample")).toBe(true);

      fsCounts.statSync = 0;
      fsCounts.lstatSync = 0;
      fsCounts.readFileSync = 0;
      fsCounts.readdirSync = 0;
      fsCounts.counting = true;
      const hit = loadRuleCatalog(home);
      fsCounts.counting = false;

      expect(hit).toBe(first);
      expect(fsCounts.statSync).toBe(0);
      expect(fsCounts.lstatSync).toBe(0);
      expect(fsCounts.readFileSync).toBe(0);
      expect(fsCounts.readdirSync).toBe(0);

      // Unrelated writes inside RERAIL_HOME (e.g. rerail.sqlite-wal, daemon.log) must not dirty the catalog watcher.
      writeFileSync(join(home, "rerail.sqlite-wal"), "wal-frame\n");
      await new Promise(resolve => setTimeout(resolve, 40));
      fsCounts.statSync = 0;
      fsCounts.counting = true;
      expect(loadRuleCatalog(home)).toBe(first);
      fsCounts.counting = false;
      expect(fsCounts.statSync).toBe(0);

      // Second-writer edit to an included .rerail file invalidates the watcher and reloads the catalog.
      appendFileSync(join(installed, LIBRARY), "// watched external edit\n");
      await vi.waitFor(() => {
        const updated = loadRuleCatalog(home);
        expect(updated).not.toBe(first);
        expect(ruleDocumentDigest(updated.documents.get("rr-sample-print-call")!)).not.toBe(
          ruleDocumentDigest(first.documents.get("rr-sample-print-call")!),
        );
      }, { timeout: 3_000, interval: 20 });
    } finally {
      stop();
    }
  });
});
