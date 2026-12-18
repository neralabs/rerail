/**
 * Stamp-keyed digest caching in `ruleFileSha256`: unchanged rule files are not opened, read, or re-hashed on every
 * Edit/Write check, while any content, metadata, inode, type, or racy same-tick write invalidates the cached digest.
 */
import { createHash } from "node:crypto";
import type * as FileSystem from "node:fs";
import { mkdirSync, mkdtempSync, realpathSync, renameSync, rmSync, statSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { releaseCheckouts } from "../../../src/engine/catalog/checkouts/checkout-removal.js";
import { MAX_RULE_FILE_BYTES } from "../../../src/engine/catalog/rule-documents.js";
import { unchangedRules } from "../../../src/engine/rr/rr-rule-files.js";
import { ruleFileSha256 } from "../../../src/engine/rr/rr-rule-reads.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

type StatOverride = Partial<Pick<FileSystem.Stats, "dev" | "ino" | "size" | "mtimeMs" | "ctimeMs">>;

const probe = vi.hoisted(() => ({
  opens: 0,
  reads: 0,
  overridePath: undefined as string | undefined,
  overrideStat: undefined as StatOverride | undefined,
}));

vi.mock("node:fs", async importOriginal => {
  const actual = await importOriginal<typeof FileSystem>();
  return {
    ...actual,
    openSync: ((...args: Parameters<typeof actual.openSync>) => {
      probe.opens += 1;
      return actual.openSync(...args);
    }) as typeof actual.openSync,
    readFileSync: ((...args: Parameters<typeof actual.readFileSync>) => {
      probe.reads += 1;
      return actual.readFileSync(...args);
    }) as typeof actual.readFileSync,
    statSync: ((...args: Parameters<typeof actual.statSync>) => {
      const result = actual.statSync(...args);
      if (
        probe.overridePath !== undefined &&
        probe.overrideStat !== undefined &&
        args[0] === probe.overridePath &&
        result !== undefined &&
        typeof result.size === "number"
      ) {
        const overridden = Object.create(Object.getPrototypeOf(result) as object) as FileSystem.Stats;
        Object.assign(overridden, result, probe.overrideStat);
        return overridden;
      }
      return result;
    }) as typeof actual.statSync,
  };
});

function sha256(text: string): string {
  return createHash("sha256").update(text).digest("hex");
}

let folder: string;

beforeEach(() => {
  folder = realpathSync(mkdtempSync(join(tmpdir(), "rr-rule-stamp-cache-")));
  probe.opens = 0;
  probe.reads = 0;
  probe.overridePath = undefined;
  probe.overrideStat = undefined;
});

afterEach(() => {
  vi.useRealTimers();
  probe.overridePath = undefined;
  probe.overrideStat = undefined;
  removeFolderSync(folder);
});

describe("ruleFileSha256 stamp cache", () => {
  it("skips opening and reading an unchanged aged rule file on repeat checks", () => {
    const file = join(folder, "rule.rerail");
    const text = '.policy "a" revision 1\n';
    writeFileSync(file, text);

    // Advance fake Date past the racy-timestamp window so the file's timestamps are settled.
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(Date.now() + 10_000);

    probe.opens = 0;
    probe.reads = 0;
    const first = ruleFileSha256(file);
    expect(first).toBe(sha256(text));
    expect([probe.opens, probe.reads]).toEqual([1, 1]);

    // Repeat calls read the file zero times and return the same digest.
    expect(ruleFileSha256(file)).toBe(first);
    expect(ruleFileSha256(file)).toBe(first);
    expect([probe.opens, probe.reads]).toEqual([1, 1]);
  });

  it("avoids re-reading unchanged rule files across repeated unchangedRules checks", () => {
    const files: { path: string; sha256: string }[] = [];
    for (let index = 0; index < 10; index += 1) {
      const path = join(folder, `rule-${index}.rerail`);
      const text = `.policy "r${index}" revision 1\n`;
      writeFileSync(path, text);
      files.push({ path, sha256: sha256(text) });
    }
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(Date.now() + 10_000);

    probe.opens = 0;
    probe.reads = 0;
    for (let check = 0; check < 20; check += 1) {
      const result = unchangedRules([{ id: "pack-rule", files }]);
      expect(result.rules).toHaveLength(1);
      expect(result.failures).toEqual([]);
    }
    expect([probe.opens, probe.reads]).toEqual([10, 10]);
  });

  it("re-hashes a file modified within the racy-timestamp window even when stat stays identical", () => {
    const file = join(folder, "racy.rerail");
    writeFileSync(file, "aaaa");
    const firstStat = statSync(file);
    expect(ruleFileSha256(file)).toBe(sha256("aaaa"));

    // Simulate a same-tick overwrite whose stat fields (including mtimeMs and ctimeMs) remain identical.
    writeFileSync(file, "bbbb");
    probe.overridePath = file;
    probe.overrideStat = {
      dev: firstStat.dev,
      ino: firstStat.ino,
      size: firstStat.size,
      mtimeMs: firstStat.mtimeMs,
      ctimeMs: firstStat.ctimeMs,
    };
    expect(ruleFileSha256(file)).toBe(sha256("bbbb"));
  });

  it("re-hashes when content grows, changes at a later time, or swaps inode with matching mtime", () => {
    const file = join(folder, "edited.rerail");
    writeFileSync(file, "aaaa");
    const originalStat = statSync(file);

    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(Date.now() + 10_000);
    expect(ruleFileSha256(file)).toBe(sha256("aaaa"));

    // Different size invalidates cache.
    writeFileSync(file, "aaaaaa");
    expect(ruleFileSha256(file)).toBe(sha256("aaaaaa"));

    // Atomic replacement (new inode, same size, identical mtime) invalidates cache.
    const staged = join(folder, "staged.rerail");
    writeFileSync(staged, "bbbbbb");
    utimesSync(staged, originalStat.atime, originalStat.mtime);
    renameSync(staged, file);
    expect(ruleFileSha256(file)).toBe(sha256("bbbbbb"));
  });

  it.each(["dev", "ino", "size", "mtimeMs", "ctimeMs"] as const)(
    "invalidates the cached digest when only %s changes in stat",
    field => {
      const file = join(folder, `field-${field}.rerail`);
      writeFileSync(file, "rule-body");
      vi.useFakeTimers({ toFake: ["Date"] });
      vi.setSystemTime(Date.now() + 10_000);

      expect(ruleFileSha256(file)).toBe(sha256("rule-body"));
      const before = statSync(file);
      probe.opens = 0;
      probe.reads = 0;

      // Baseline hit: zero reads.
      expect(ruleFileSha256(file)).toBe(sha256("rule-body"));
      expect([probe.opens, probe.reads]).toEqual([0, 0]);

      // Mutate only the single field under test: cache must miss and re-read.
      probe.overridePath = file;
      probe.overrideStat = { [field]: before[field] + 1 };
      expect(ruleFileSha256(file)).toBe(sha256("rule-body"));
      expect([probe.opens, probe.reads]).toEqual([1, 1]);
    },
  );

  it("returns undefined and drops the cached digest when a cached file is deleted, becomes a directory, or exceeds MAX_RULE_FILE_BYTES", () => {
    const file = join(folder, "vanish.rerail");
    writeFileSync(file, "body");
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(Date.now() + 10_000);
    expect(ruleFileSha256(file)).toBe(sha256("body"));

    // Deleted file returns undefined.
    rmSync(file);
    expect(ruleFileSha256(file)).toBeUndefined();

    // Directory replacing a cached file returns undefined without opening it.
    writeFileSync(file, "before-dir");
    vi.setSystemTime(Date.now() + 10_000);
    expect(ruleFileSha256(file)).toBe(sha256("before-dir"));
    rmSync(file);
    mkdirSync(file);
    probe.opens = 0;
    expect(ruleFileSha256(file)).toBeUndefined();
    expect(probe.opens).toBe(0);
    removeFolderSync(file);

    // Oversized file replacing a cached file returns undefined without opening it.
    writeFileSync(file, "small");
    vi.setSystemTime(Date.now() + 10_000);
    expect(ruleFileSha256(file)).toBe(sha256("small"));
    writeFileSync(file, Buffer.alloc(MAX_RULE_FILE_BYTES + 1));
    probe.opens = 0;
    expect(ruleFileSha256(file)).toBeUndefined();
    expect(probe.opens).toBe(0);
  });

  it("drops the digests of a removed checkout's rule files and keeps the others", () => {
    const inside = join(folder, "checkout", "rule.rerail");
    const outside = join(folder, "other.rerail");
    mkdirSync(join(folder, "checkout"));
    writeFileSync(inside, '.policy "a" revision 1\n');
    writeFileSync(outside, '.policy "b" revision 1\n');
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(Date.now() + 10_000);
    ruleFileSha256(inside);
    ruleFileSha256(outside);
    probe.opens = 0;
    releaseCheckouts([join(folder, "checkout")], "missing");
    ruleFileSha256(inside);
    ruleFileSha256(outside);
    // Only the removed checkout's file is opened again.
    expect(probe.opens).toBe(1);
  });
});
