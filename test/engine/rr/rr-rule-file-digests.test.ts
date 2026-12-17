/**
 * Every fingerprint of a `.rerail` rule's files (`ruleFileSha256`), as the daemon takes them on its thread to tell a
 * kept reading still holds (`keptRerailDescriber`), a run's rule unchanged (`unchangedRules`) and the installed packs
 * unchanged (`loadRuleCatalog`): a named pipe at an include's path, which a read would wait on for as long as nothing
 * writes to it, is no file it can read, and holds nothing up. POSIX only: Windows has no FIFO in its file system.
 */
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { keptRerailDescriber } from "../../../src/engine/catalog/rerail-rules/kept-rerail-descriptions.js";
import type { RerailDescription } from "../../../src/engine/catalog/rerail-rules/rerail-rule.js";
import { MAX_RULE_FILE_BYTES } from "../../../src/engine/catalog/rule-documents.js";
import { unchangedRules } from "../../../src/engine/rr/rr-rule-files.js";
import { ruleFileSha256 } from "../../../src/engine/rr/rr-rule-reads.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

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

  it("caches SHA-256 for racy-clean unchanged files and rehashes immediately when a second writer edits the file", () => {
    const rule = join(folder, "cached.rerail");
    writeFileSync(rule, '.policy "cached" revision 1\n');
    const past = new Date(Date.now() - 10_000);
    utimesSync(rule, past, past);

    const clock = vi.spyOn(Date, "now").mockReturnValue(Date.now() + 10_000);
    const first = ruleFileSha256(rule);
    expect(first).toMatch(/^[0-9a-f]{64}$/u);

    const hashProto = Object.getPrototypeOf(createHash("sha256")) as { update: (...args: unknown[]) => unknown };
    const updateSpy = vi.spyOn(hashProto, "update");
    try {
      expect(ruleFileSha256(rule)).toBe(first);
      expect(updateSpy).not.toHaveBeenCalled();

      // Both revisions are outside the race window. A same-length write must change the cache key.
      writeFileSync(rule, '.policy "cached" revision 2\n');
      const second = ruleFileSha256(rule);
      expect(second).toMatch(/^[0-9a-f]{64}$/u);
      expect(second).not.toBe(first);
      // Inside the race window even an unchanged stamp cannot justify reusing a digest.
      clock.mockReturnValue(past.getTime() + 10_000);
      updateSpy.mockClear();
      expect(ruleFileSha256(rule)).toBe(second);
      expect(updateSpy).toHaveBeenCalledOnce();
    } finally {
      clock.mockRestore();
      updateSpy.mockRestore();
    }
  });
});
