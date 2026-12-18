import { chmodSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { parsePacksFile } from "../../../../src/engine/catalog/packs-file/packs-file.js";
import {
  checkReferencedConfigurationText,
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

  describe("packs", () => {
    const PATH = "/repo/.rerail/rerail.json";
    const ENTRIES = [
      { id: "complexity", version: "0.1.9", config: { ceiling: 50 } },
      { id: "@acme/rerail-pack-sql", version: "1.2.0", folders: ["web", "admin"] },
      { path: "packs/rerail" },
    ];

    it("reads the entries as .rerail/packs.json reads the same entries, in their order", () => {
      const result = checkRepositoryManifestText(JSON.stringify({ core: ">=0.3.2-0", packs: ENTRIES }), PATH, "0.3.2");
      expect(result).toEqual({ ok: true, manifest: { core: ">=0.3.2-0", packs: parsePacksFile(JSON.stringify({ schema: "rerail.packs/1", packs: ENTRIES })) } });
    });

    it("reads \"packs\": [] as declaring no packs, and a file without the key as saying nothing of them", () => {
      expect(checkRepositoryManifestText('{"core":">=0.3.2-0","packs":[]}', PATH, "0.3.2")).toEqual({ ok: true, manifest: { core: ">=0.3.2-0", packs: [] } });
      const without = checkRepositoryManifestText('{"core":">=0.3.0"}', PATH, "0.3.2");
      expect(without.ok && without.manifest !== undefined && !("packs" in without.manifest)).toBe(true);
    });

    it.each([
      { label: "a version that is not exact", packs: [{ id: "complexity", version: "^0.1.9" }], reason: /^\.rerail\/rerail\.json packs\[0\]\.version must be one exact version/u },
      { label: "a key the format does not define", packs: [{ path: "packs/rerail", mode: "steer" }], reason: /^\.rerail\/rerail\.json packs\[0\] must have "id", and optionally "version", for a published pack/u },
      { label: "a pack named twice", packs: [{ id: "complexity", version: "0.1.9" }, { id: "complexity", version: "0.1.8" }], reason: /^\.rerail\/rerail\.json lists @neralabs\/rerail-pack-complexity twice$/u },
      { label: "a path outside the repository", packs: [{ path: "../elsewhere" }], reason: /^\.rerail\/rerail\.json packs\[0\]\.path "\.\.\/elsewhere" must name a folder inside the repository/u },
      { label: "a list that is not one", packs: { path: "packs/rerail" }, reason: /^\.rerail\/rerail\.json is invalid: packs: /u },
    ])("refuses the file for $label, naming the entry", ({ packs, reason }) => {
      const result = checkRepositoryManifestText(JSON.stringify({ core: ">=0.3.2-0", packs }), PATH, "0.3.2");
      expect(result).toMatchObject({ ok: false, path: PATH, reason: expect.stringMatching(reason), core: ">=0.3.2-0" });
    });

    it.each([">=0.3.1", "^0.3.0", "*", ">=0.2.0 <1.0.0", ">=0.3.2-alpha.0 || >=0.2.0"])("refuses core %s with packs, which admits a release before 0.3.2, naming the core to write", core => {
      expect(checkRepositoryManifestText(JSON.stringify({ core, packs: [] }), PATH, "0.3.2")).toEqual({
        ok: false,
        path: PATH,
        reason: `.rerail/rerail.json lists packs, which Rerail reads there from 0.3.2, but its core ${core} admits earlier releases, which would scan without them. Write "core": ">=0.3.2-0".`,
        core,
      });
    });

    it.each([">=0.3.2-0", ">=0.3.2", ">=0.3.2-0 <1.0.0", ">=0.4.0-0 <1.0.0"])("accepts core %s with packs, which admits no release before 0.3.2", core => {
      expect(checkRepositoryManifestText(JSON.stringify({ core, packs: [] }), PATH, "0.4.0")).toEqual({ ok: true, manifest: { core, packs: [] } });
    });

    it.each([
      { current: "0.3.0", core: ">=0.3.2-0", reason: "This repository needs Rerail >=0.3.2-0 (you have 0.3.0). Run rerail update." },
      // 0.3.1 shipped before the manifest could list packs: it knows the manifest, and stops at its core.
      { current: "0.3.1", core: ">=0.3.2-0", reason: "This repository needs Rerail >=0.3.2-0 (you have 0.3.1). Run rerail update." },
      { current: "0.3.1", core: ">=9.0.0", reason: "This repository needs Rerail >=9.0.0 (you have 0.3.1). Run rerail update." },
    ])("answers Rerail $current outside $core with the upgrade message before reading packs", ({ current, core, reason }) => {
      const text = JSON.stringify({ core, packs: [{ unread: true }], later: "a key of a later release" });
      expect(checkRepositoryManifestText(text, PATH, current)).toEqual({ ok: false, path: PATH, reason, unsatisfiedCore: { range: core, current } });
    });

    it("refuses a pack without a version in .rerail/packs.json, which releases that need one read", () => {
      expect(() => parsePacksFile(JSON.stringify({ schema: "rerail.packs/1", packs: [{ id: "react" }] }))).toThrow(/^\.rerail\/packs\.json packs\[0\] must have "id" and "version" for a published pack/u);
    });

    it("refuses a file that lists packs past 16 KiB unread", async () => {
      const root = await tempCheckout();
      const packs = Array.from({ length: 1000 }, (_, index) => ({ path: `packs/pack-${index}` }));
      const path = writeManifest(root, { core: ">=0.3.2-0", packs });
      expect(checkRepositoryManifest(root, "0.3.2")).toEqual({ ok: false, path, reason: ".rerail/rerail.json is larger than 16 KiB" });
    });
  });

  describe("channel (Decision 0807)", () => {
    const PATH = "/repo/.rerail/rerail.json";

    it("reads a channel, and a published pack without a version as one that follows it, under a core that admits no release before 0.3.3", () => {
      expect(checkRepositoryManifestText(JSON.stringify({ core: ">=0.3.3-0", channel: "canary", packs: [{ id: "react" }, { id: "complexity", version: "0.1.9" }] }), PATH, "0.3.3")).toEqual({
        ok: true,
        manifest: {
          core: ">=0.3.3-0",
          channel: "canary",
          packs: [
            { kind: "published", id: "react", packageName: "@neralabs/rerail-pack-react" },
            { kind: "published", id: "complexity", packageName: "@neralabs/rerail-pack-complexity", version: "0.1.9" },
          ],
        },
      });
    });

    it.each([
      { what: "a channel", file: { core: "^0.3.2-0", channel: "next" }, uses: "names a channel" },
      { what: "a pack without a version", file: { core: ">=0.3.2-0", packs: [{ id: "react" }] }, uses: "lists @neralabs/rerail-pack-react without a version" },
    ])("refuses $what under a core that admits a release before 0.3.3, naming the core to write", ({ file, uses }) => {
      expect(checkRepositoryManifestText(JSON.stringify(file), PATH, "0.3.2")).toEqual({
        ok: false,
        path: PATH,
        reason: `.rerail/rerail.json ${uses}, which Rerail reads from 0.3.3, but its core ${file.core} admits earlier releases, which would refuse it. Write "core": ">=0.3.3-0" in .rerail/rerail.json.`,
        core: file.core,
        floored: expect.objectContaining({ core: file.core }),
      });
    });

    it("answers 0.3.2 with the upgrade message for a file whose core excludes it, before reading the channel", () => {
      expect(checkRepositoryManifestText(JSON.stringify({ core: ">=0.3.3-0", channel: "canary" }), PATH, "0.3.2")).toMatchObject({ ok: false, reason: "This repository needs Rerail >=0.3.3-0 (you have 0.3.2). Run rerail update." });
    });

    it("reads the file whichever Rerail runs when asked to (null), as config resolve does", () => {
      expect(checkRepositoryManifestText(JSON.stringify({ core: ">=9.0.0-0", channel: "next" }), PATH, null)).toEqual({ ok: true, manifest: { core: ">=9.0.0-0", channel: "next" } });
    });

    it("refuses a channel that is not one, and a channel in a folder's own file", () => {
      expect(checkRepositoryManifestText(JSON.stringify({ core: ">=0.3.3-0", channel: "beta" }), PATH, "0.3.3")).toMatchObject({ ok: false, reason: expect.stringMatching(/^\.rerail\/rerail\.json is invalid: channel: /u) });
      expect(checkReferencedConfigurationText(JSON.stringify({ channel: "next", packs: [] }), "web/.rerail/rerail.json")).toEqual({
        ok: false,
        reason: "web/.rerail/rerail.json has a channel, which only the repository's top-level .rerail/rerail.json has: one Rerail runs the whole tree. Remove it.",
      });
    });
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
