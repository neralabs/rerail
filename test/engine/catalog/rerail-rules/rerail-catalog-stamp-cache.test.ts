/**
 * Stamp caching in `loadRuleCatalog`: warm calls do not re-read `package.json` files, re-list installed pack
 * directories twice, or rebuild `.rerail` path sets, while any pack or `.rerail` file edit invalidates the cache
 * synchronously on the next call.
 */
import type * as FileSystem from "node:fs";
import { appendFileSync, cpSync, mkdtempSync, realpathSync, unlinkSync, utimesSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type * as RerailRule from "../../../../src/engine/catalog/rerail-rules/rerail-rule.js";
import { loadRuleCatalog } from "../../../../src/engine/catalog/rule-catalog.js";
import { ruleDocumentDigest } from "../../../../src/engine/stable-json.js";
import { installPackDirectory } from "../../../support/installed-packs.js";
import { fixturesPath } from "../../../support/oracles.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";

const probe = vi.hoisted(() => ({
  reads: 0,
  readdirs: 0,
  rerailRuleFilesCalls: 0,
}));

vi.mock("node:fs", async importOriginal => {
  const actual = await importOriginal<typeof FileSystem>();
  return {
    ...actual,
    readFileSync: ((...args: Parameters<typeof actual.readFileSync>) => {
      probe.reads += 1;
      return actual.readFileSync(...args);
    }) as typeof actual.readFileSync,
    readdirSync: ((...args: Parameters<typeof actual.readdirSync>) => {
      probe.readdirs += 1;
      return actual.readdirSync(...args);
    }) as typeof actual.readdirSync,
  };
});

vi.mock("../../../../src/engine/catalog/rerail-rules/rerail-rule.js", async importOriginal => {
  const actual = await importOriginal<typeof RerailRule>();
  return {
    ...actual,
    rerailRuleFiles: (rule: Parameters<typeof actual.rerailRuleFiles>[0]) => {
      probe.rerailRuleFilesCalls += 1;
      return actual.rerailRuleFiles(rule);
    },
  };
});

const SAMPLE = fixturesPath("packs", "rr-sample");
const LIBRARY = join("rules", "lib", "sample-calls.rerail");
const CHILD_TIMEOUT = 120_000;

const temporary: string[] = [];
afterEach(() => {
  for (const directory of temporary.splice(0)) removeFolderSync(directory);
});

function tempDir(prefix: string): string {
  const directory = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  temporary.push(directory);
  return directory;
}

describe("loadRuleCatalog stamp cache",{ timeout: CHILD_TIMEOUT }, () => {
  it("skips package.json reads, duplicate directory scans, and path-set rebuilds on warm hits while reloading synchronously on edits", () => {
    const home = tempDir("rerail-catalog-home-");
    const packCopy = join(tempDir("rerail-catalog-pack-"), "rr-sample");
    cpSync(SAMPLE, packCopy, { recursive: true });
    const installed = installPackDirectory(packCopy, "rr-sample", home);

    // Cold load populates the cache.
    const first = loadRuleCatalog(home);
    expect(first.packs.has("rr-sample")).toBe(true);

    // 10 warm calls with nothing changed must not re-read package.json files, must list pack directories at most
    // once per call (node_modules + @neralabs = 2 readdirSync calls, not 4), and must not call rerailRuleFiles.
    probe.reads = 0;
    probe.readdirs = 0;
    probe.rerailRuleFilesCalls = 0;
    for (let i = 0; i < 10; i += 1) {
      expect(loadRuleCatalog(home)).toBe(first);
    }
    expect(probe.reads).toBe(0);
    expect(probe.readdirs).toBeLessThanOrEqual(20);
    expect(probe.rerailRuleFilesCalls).toBe(0);

    // Editing an included .rerail file invalidates synchronously on the next call.
    appendFileSync(join(installed, LIBRARY), "// stamp cache edit\n");
    const afterEdit = loadRuleCatalog(home);
    expect(afterEdit).not.toBe(first);
    expect(ruleDocumentDigest(afterEdit.documents.get("rr-sample-print-call")!))
      .not.toBe(ruleDocumentDigest(first.documents.get("rr-sample-print-call")!));
    expect(loadRuleCatalog(home)).toBe(afterEdit);

    // Deleting a .rerail rule file invalidates synchronously on the next call.
    unlinkSync(join(installed, "rules", "rr-sample-assert.rerail"));
    const afterDelete = loadRuleCatalog(home);
    expect(afterDelete).not.toBe(afterEdit);
  });

  it("reloads a registry copy on an in-place edit of its .rerail files and on a pack update", () => {
    const home = tempDir("rerail-registry-home-");
    // npm unpacks registry releases into real directories. The test installer links even a versioned pack.
    const installed = installPackDirectory(SAMPLE, "rr-sample", home, "0.1.0");
    removeFolderSync(installed);
    cpSync(SAMPLE, installed, { recursive: true });

    const first = loadRuleCatalog(home);
    expect(first.packs.has("rr-sample")).toBe(true);

    probe.reads = 0;
    for (let i = 0; i < 10; i += 1) {
      expect(loadRuleCatalog(home)).toBe(first);
    }
    expect(probe.reads).toBe(0);

    // The catalog owns what it read from each rule file: an edit in place, with no package change, reads it again.
    appendFileSync(join(installed, LIBRARY), "// edited in place\n");
    const afterEdit = loadRuleCatalog(home);
    expect(ruleDocumentDigest(afterEdit.documents.get("rr-sample-print-call")!))
      .not.toBe(ruleDocumentDigest(first.documents.get("rr-sample-print-call")!));

    // Updating the pack's package.json (as npm install / rerail update does) reloads immediately.
    const pkgPath = join(installed, "package.json");
    const later = new Date(Date.now() + 2000);
    utimesSync(pkgPath, later, later);
    expect(loadRuleCatalog(home)).not.toBe(afterEdit);
  });
});
