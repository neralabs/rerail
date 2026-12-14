import { chmodSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  checkRepositoryManifest,
  checkRepositoryManifestRange,
  checkRepositoryManifestText,
  MAX_REPOSITORY_MANIFEST_BYTES,
  MAX_REPOSITORY_MANIFEST_CORE_LENGTH,
  REPOSITORY_MANIFEST_FILE,
  repositoryManifestStamp,
  repositoryManifestStampAsync,
} from "../../../../src/engine/catalog/repository-rules/repository-manifest.js";
import { symlinkOrSkip } from "../../../support/platform/links.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";
import { temporaryDirectory } from "../../../support/rule-configuration-builders.js";

const dirs: string[] = [];
afterEach(() => {
  for (const dir of dirs.splice(0)) removeFolderSync(dir);
});

async function tempCheckout(): Promise<string> {
  const root = await temporaryDirectory();
  dirs.push(root);
  return root;
}

function writeManifest(root: string, content: unknown): string {
  const path = join(root, REPOSITORY_MANIFEST_FILE);
  mkdirSync(join(root, ".rerail"), { recursive: true });
  writeFileSync(path, typeof content === "string" ? content : JSON.stringify(content));
  return path;
}

describe(".rerail/rerail.json repository version manifest", () => {
  it("treats an absent manifest or absent .rerail folder as no version floor", async () => {
    const root = await tempCheckout();
    expect(checkRepositoryManifest(root, "0.2.7")).toEqual({ ok: true, manifest: undefined });
    expect(repositoryManifestStamp(root)).toBe("-");
    expect(await repositoryManifestStampAsync(root)).toBe("");

    mkdirSync(join(root, ".rerail"), { recursive: true });
    expect(checkRepositoryManifest(root, "0.2.7")).toEqual({ ok: true, manifest: undefined });
    expect(repositoryManifestStamp(root)).toBe("-");
    expect(await repositoryManifestStampAsync(root)).toBe("");
  });

  it.each([
    { core: ">=0.2.0", current: "0.2.7" },
    { core: "^0.2.0", current: "0.2.7" },
    { core: ">=0.2.7", current: "0.2.7" },
    { core: ">=0.2.0-0", current: "0.2.7-next.1" },
    { core: " >=0.2.0 ", current: "0.2.7" },
  ])("accepts core range $core on Rerail $current", ({ core, current }) => {
    const result = checkRepositoryManifestText(JSON.stringify({ core }), "/repo/.rerail/rerail.json", current);
    expect(result).toEqual({ ok: true, manifest: { core: core.trim() } });
  });

  it.each([
    {
      core: ">=0.4.0",
      current: "0.2.7",
      reason: "This repository needs Rerail >=0.4.0 (you have 0.2.7). Run rerail update.",
    },
    {
      core: "^0.4.0",
      current: "0.2.7",
      reason: "This repository needs Rerail ^0.4.0 (you have 0.2.7). Run rerail update.",
    },
    {
      core: ">=0.4.0",
      current: "0.4.0-next.0",
      reason: "This repository needs Rerail >=0.4.0 (you have 0.4.0-next.0). Run rerail update.",
    },
    {
      core: "<0.2.0",
      current: "0.2.7",
      reason: "This repository needs Rerail <0.2.0 (you have 0.2.7).",
    },
  ])("reports an actionable range failure for $core on Rerail $current", ({ core, current, reason }) => {
    const result = checkRepositoryManifestText(JSON.stringify({ core }), "/repo/.rerail/rerail.json", current);
    expect(result).toEqual({
      ok: false,
      path: "/repo/.rerail/rerail.json",
      reason,
      unsatisfiedCore: { range: core, current },
    });
    expect(checkRepositoryManifestRange(core, "/repo/.rerail/rerail.json", current)).toEqual(result);
  });

  it("reports the core upgrade message before rejecting future unknown keys", () => {
    const text = JSON.stringify({ core: ">=0.9.0", futureOption: true });
    expect(checkRepositoryManifestText(text, "/repo/.rerail/rerail.json", "0.2.7")).toEqual({
      ok: false,
      path: "/repo/.rerail/rerail.json",
      reason: "This repository needs Rerail >=0.9.0 (you have 0.2.7). Run rerail update.",
      unsatisfiedCore: { range: ">=0.9.0", current: "0.2.7" },
    });
  });

  it.each([
    { label: "invalid JSON without quoting file content", text: "{ secret_token_123", pattern: /^\.rerail\/rerail\.json is not valid JSON/u, forbid: "secret_token_123" },
    { label: "duplicate keys", text: '{"core":">=0.1.0","core":">=0.2.0"}', pattern: /duplicate key/iu },
    { label: "missing core", text: "{}", pattern: /^\.rerail\/rerail\.json is invalid:/u },
    { label: "empty core", text: '{"core":""}', pattern: /valid semver range/u },
    { label: "whitespace-only core", text: '{"core":"   "}', pattern: /valid semver range/u },
    { label: "non-semver core", text: '{"core":"not-a-range"}', pattern: /valid semver range/u },
    { label: "core with control characters", text: JSON.stringify({ core: ">=0.4.0\n<1.0.0" }), pattern: /valid semver range/u },
    { label: "oversized core string", text: JSON.stringify({ core: `>=${"0.".repeat(MAX_REPOSITORY_MANIFEST_CORE_LENGTH)}1` }), pattern: /^\.rerail\/rerail\.json is invalid:/u },
    { label: "oversized core string with extra key", text: JSON.stringify({ core: `${" ".repeat(MAX_REPOSITORY_MANIFEST_CORE_LENGTH + 1)}>=0.4.0`, extra: true }), pattern: /^\.rerail\/rerail\.json is invalid:/u },
    { label: "unknown extra key when core is satisfied", text: '{"core":">=0.1.0","extra":true}', pattern: /^\.rerail\/rerail\.json is invalid: unrecognized key\(s\): "extra"$/u },
    { label: "non-object JSON", text: '["0.1.0"]', pattern: /^\.rerail\/rerail\.json is invalid:/u },
  ])("rejects malformed manifest: $label", ({ text, pattern, forbid }) => {
    const result = checkRepositoryManifestText(text, "/repo/.rerail/rerail.json", "0.2.7");
    expect(result.ok).toBe(false);
    if (!result.ok) {
      expect(result.reason).toMatch(pattern);
      expect(result.unsatisfiedCore).toBeUndefined();
      if (forbid !== undefined) expect(result.reason).not.toContain(forbid);
    }
  });

  it("escapes control characters and terminal escapes in unrecognized keys and preserves custom labels", () => {
    const maliciousKey = "\x1b[31mfake\nline\r";
    const result = checkRepositoryManifestText(
      JSON.stringify({ core: ">=0.1.0", [maliciousKey]: true }),
      "HEAD:.rerail/rerail.json",
      "0.2.7",
      "HEAD:.rerail/rerail.json",
    );
    expect(result.ok).toBe(false);
    if (!result.ok) {
      expect(result.reason).not.toMatch(/[\x00-\x1f\x7f]/u);
      expect(result.reason).toContain('HEAD:.rerail/rerail.json is invalid: unrecognized key(s): "\\u001b[31mfake\\nline\\r"');
    }

    const badRange = checkRepositoryManifestText(
      JSON.stringify({ core: "not-a-range" }),
      "HEAD:.rerail/rerail.json",
      "0.2.7",
      "HEAD:.rerail/rerail.json",
    );
    expect(badRange).toEqual({
      ok: false,
      path: "HEAD:.rerail/rerail.json",
      reason: "HEAD:.rerail/rerail.json core must be a valid semver range",
    });
  });

  it("refuses non-regular files, oversized files, and unreadable files cleanly", async () => {
    const dirRoot = await tempCheckout();
    const dirPath = join(dirRoot, REPOSITORY_MANIFEST_FILE);
    mkdirSync(dirPath, { recursive: true });
    const dirResult = checkRepositoryManifest(dirRoot, "0.2.7");
    expect(dirResult).toEqual({ ok: false, path: dirPath, reason: ".rerail/rerail.json is not a regular file" });

    const bigRoot = await tempCheckout();
    const bigPath = writeManifest(bigRoot, `{"core":"${" ".repeat(MAX_REPOSITORY_MANIFEST_BYTES + 16)}"}`);
    const bigResult = checkRepositoryManifest(bigRoot, "0.2.7");
    expect(bigResult).toEqual({ ok: false, path: bigPath, reason: ".rerail/rerail.json is larger than 16 KiB" });

    if (process.platform !== "win32" && process.getuid?.() !== 0) {
      const unreadableRoot = await tempCheckout();
      const unreadablePath = writeManifest(unreadableRoot, { core: ">=0.1.0" });
      chmodSync(unreadablePath, 0o000);
      try {
        const result = checkRepositoryManifest(unreadableRoot, "0.2.7");
        expect(result.ok).toBe(false);
        if (!result.ok) expect(result.reason).toMatch(/^\.rerail\/rerail\.json cannot be read:/u);
      } finally {
        chmodSync(unreadablePath, 0o600);
      }
    }
  });

  it("refuses a symlinked .rerail/rerail.json and ignores a symlinked .rerail folder", async context => {
    const root = await tempCheckout();
    const outside = join(root, "outside.json");
    writeFileSync(outside, JSON.stringify({ core: ">=0.1.0" }));
    mkdirSync(join(root, ".rerail"), { recursive: true });
    const linkPath = join(root, REPOSITORY_MANIFEST_FILE);
    symlinkOrSkip(context, outside, linkPath);
    expect(checkRepositoryManifest(root, "0.2.7")).toEqual({
      ok: false,
      path: linkPath,
      reason: ".rerail/rerail.json is a symbolic link",
    });

    const symlinkDirRoot = await tempCheckout();
    const targetDir = join(symlinkDirRoot, "real-rerail");
    mkdirSync(targetDir, { recursive: true });
    writeFileSync(join(targetDir, "rerail.json"), JSON.stringify({ core: ">=99.0.0" }));
    symlinkOrSkip(context, targetDir, join(symlinkDirRoot, ".rerail"));
    expect(checkRepositoryManifest(symlinkDirRoot, "0.2.7")).toEqual({ ok: true, manifest: undefined });
  });
});
