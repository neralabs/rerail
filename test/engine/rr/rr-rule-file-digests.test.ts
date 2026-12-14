/**
 * Every fingerprint of a `.rerail` rule's files (`ruleFileSha256`), as the daemon takes them on its thread to tell a
 * kept reading still holds (`keptRerailDescriber`), a run's rule unchanged (`unchangedRules`) and the installed packs
 * unchanged (`loadRuleCatalog`): a named pipe at an include's path, which a read would wait on for as long as nothing
 * writes to it, is no file it can read, and holds nothing up. POSIX only: Windows has no FIFO in its file system.
 */
import { execFileSync } from "node:child_process";
import * as nodeFs from "node:fs";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { keptRerailDescriber } from "../../../src/engine/catalog/rerail-rules/kept-rerail-descriptions.js";
import { rerailRuleFiles, type RerailDescription } from "../../../src/engine/catalog/rerail-rules/rerail-rule.js";
import { loadRuleCatalog, watchInstalledRuleCatalog } from "../../../src/engine/catalog/rule-catalog.js";
import { MAX_RULE_FILE_BYTES } from "../../../src/engine/catalog/rule-documents.js";
import type { TreeNotice, TreeWatch } from "../../../src/engine/code-rule/tree-watch.js";
import { unchangedRules } from "../../../src/engine/rr/rr-rule-files.js";
import { ruleFileSha256 } from "../../../src/engine/rr/rr-rule-reads.js";
import { installPackDirectory } from "../../support/installed-packs.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

vi.mock("node:fs", { spy: true });

let folder: string;

beforeEach(() => {
  folder = realpathSync(mkdtempSync(join(tmpdir(), "rr-rule-file-digests-")));
});

afterEach(() => {
  removeFolderSync(folder);
});

/** A rule `a.rerail` that includes `lib/x.rerail`, read once; then `lib/x.rerail` replaced by a named pipe nothing writes to. */
function includeMadeAPipe(): { rule: string; include: string; files: { path: string; sha256: string }[] } {
  const rule = join(folder, "a.rerail");
  const include = join(folder, "lib", "x.rerail");
  mkdirSync(join(folder, "lib"));
  writeFileSync(rule, '.policy "a" revision 1\n#include "lib/x.rerail"\n');
  writeFileSync(include, ".decl x(c: node)\n");
  const files = [rule, include].map(path => ({ path, sha256: ruleFileSha256(path)! }));
  rmSync(include);
  execFileSync("mkfifo", [include]);
  return { rule, include, files };
}

describe.skipIf(process.platform === "win32")("a rule file's fingerprint", { timeout: 10_000 }, () => {
  it("is none for a named pipe, read without waiting on it, and for a file larger than a rule file may be", () => {
    const { rule, include } = includeMadeAPipe();
    expect(ruleFileSha256(rule)).toMatch(/^[0-9a-f]{64}$/u);
    expect(ruleFileSha256(include)).toBeUndefined();
    const large = join(folder, "large.rerail");
    writeFileSync(large, Buffer.alloc(MAX_RULE_FILE_BYTES + 1));
    expect(ruleFileSha256(large)).toBeUndefined();
  });

  it("tells a kept reading whose include became a named pipe changed, and reads the rule again", () => {
    const { rule, files } = includeMadeAPipe();
    const kept = new Map<string, RerailDescription>([[rule, { path: rule, files } as RerailDescription]]);
    const describe = vi.fn((paths: readonly string[]) => paths.map(path => ({ path, ok: false as const, error: "its include is no file" })));
    const rows = keptRerailDescriber(kept, () => undefined, describe)([rule]);
    expect(describe).toHaveBeenCalledWith([rule]);
    expect(rows).toEqual([{ path: rule, ok: false, error: "its include is no file" }]);
  });

  it("leaves a rule whose include became a named pipe out of a run, naming the include", () => {
    const { include, files } = includeMadeAPipe();
    const { rules, failures } = unchangedRules([{ id: "a", files }]);
    expect(rules).toEqual([]);
    expect(failures).toEqual([expect.objectContaining({ ruleId: "a", message: expect.stringContaining(include) })]);
  });
});

describe("watched installed rule file digests", { timeout: 10_000 }, () => {
  it("skips re-opening and hashing watched installed .rerail files until a catalog notice arrives, then detects the edit and keeps the catalog dirty", () => {
    const home = join(folder, "home");
    const copy = join(folder, "complexity-pack-src");
    cpSync(join(process.cwd(), "packs", "complexity"), copy, { recursive: true });
    const installedDir = installPackDirectory(copy, "complexity", home);

    const watchedRoots = new Set<string>();
    const pending: TreeNotice[] = [];
    const fakeWatch: TreeWatch = {
      watch(watchRoot) {
        watchedRoots.add(watchRoot);
        return true;
      },
      unwatch(watchRoot) {
        watchedRoots.delete(watchRoot);
      },
      take() {
        return pending.splice(0, pending.length);
      },
      close() {
        watchedRoots.clear();
      },
    };
    const release = watchInstalledRuleCatalog(home, fakeWatch);
    try {
      const catalog = loadRuleCatalog(home);
      const rerailEntries = [...catalog.documents.values()]
        .filter(doc => doc.kind === "rerail")
        .map(doc => ({ id: doc.rule.id, files: rerailRuleFiles(doc.rule) }));
      expect(rerailEntries.length).toBeGreaterThan(0);

      const openSpy = vi.mocked(nodeFs.openSync);
      openSpy.mockClear();
      const first = unchangedRules(rerailEntries);
      expect(first.failures).toEqual([]);
      expect(first.rules.length).toBe(rerailEntries.length);
      expect(openSpy).not.toHaveBeenCalled();

      // Unrelated WAL notice in home still avoids re-opening .rerail files.
      pending.push({
        root: realpathSync(home),
        changed: ["rerail.sqlite-wal"],
        renamed: [],
        lost: false,
        ended: false,
      });
      const afterWal = unchangedRules(rerailEntries);
      expect(afterWal.failures).toEqual([]);
      expect(openSpy).not.toHaveBeenCalled();

      // Edit one .rerail file and emit a notice for its directory -> unchangedRules immediately detects it
      // and loadRuleCatalog still reloads on the next call even though unchangedRules already took the notice.
      const ruleFile = join(installedDir, "rules", "complexity-cyclomatic-typescript.rerail");
      const ruleDir = realpathSync(join(installedDir, "rules"));
      writeFileSync(ruleFile, `${readFileSync(ruleFile, "utf8")}\n// edited while watched\n`);
      utimesSync(ruleFile, new Date(Date.now() + 5_000), new Date(Date.now() + 5_000));
      pending.push({
        root: ruleDir,
        changed: ["complexity-cyclomatic-typescript.rerail"],
        renamed: [],
        lost: false,
        ended: false,
      });

      const afterEdit = unchangedRules(rerailEntries);
      expect(afterEdit.failures.some(f => f.message.includes("complexity-cyclomatic-typescript.rerail"))).toBe(true);
      expect(loadRuleCatalog(home)).not.toBe(catalog);
    } finally {
      release();
    }
  });
});
