import { chmodSync, lstatSync, mkdirSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  defaultRuleLocation,
  PERSONAL_CONFIG_SCHEMA,
  PersonalConfigError,
  personalConfigPath,
  personalConfigStampAsync,
  personalConfigStampSync,
  readPersonalConfig,
  resolvePersonalTargetFolders,
  updatePersonalConfig,
  writePersonalConfig,
} from "../../../../src/engine/index.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

const dirs: string[] = [];

afterEach(async () => {
  await Promise.all(dirs.splice(0).map(dir => removeFolder(dir)));
});

async function tempHome(): Promise<string> {
  const dir = await mkdtemp(join(tmpdir(), "rerail-personal-config-"));
  dirs.push(dir);
  return dir;
}

describe("personal config ($RERAIL_HOME/config.json)", () => {
  it("defaults cleanly when config.json is absent", async () => {
    const home = await tempHome();
    const read = readPersonalConfig(home);
    expect(read).toMatchObject({
      ok: true,
      present: false,
      config: { defaultLocation: "team", rules: {}, packs: [] },
    });
    expect(defaultRuleLocation(home)).toBe("team");
    expect(personalConfigStampSync(home)).toBe("");
    expect(await personalConfigStampAsync(home)).toBe("");
  });

  it("reads and writes valid config.json and preserves unknown top-level keys", async () => {
    const home = await tempHome();
    const file = personalConfigPath(home);
    writeFileSync(file, JSON.stringify({
      schema: PERSONAL_CONFIG_SCHEMA,
      defaultLocation: "team",
      futureFeatureFlag: { enabled: true, tags: ["a", "b"] },
      rules: {
        "local:only-one": { repositories: ["remote:github.com/acme/app"], folders: ["src"] },
      },
      packs: [{ path: "my-packs/lint", repositories: ["*"], folders: ["packages/web"], config: { max: 5 } }],
    }, null, 2), "utf8");

    const updated = updatePersonalConfig(home, current => ({ ...current, defaultLocation: "personal" }));
    expect(updated.defaultLocation).toBe("personal");
    expect(defaultRuleLocation(home)).toBe("personal");

    const raw = JSON.parse(readFileSync(file, "utf8")) as Record<string, unknown>;
    expect(raw.defaultLocation).toBe("personal");
    expect(raw.futureFeatureFlag).toEqual({ enabled: true, tags: ["a", "b"] });
    expect(raw.rules).toEqual({ "local:only-one": { repositories: ["remote:github.com/acme/app"], folders: ["src"] } });

    if (process.platform !== "win32") {
      expect(lstatSync(file).mode & 0o777).toBe(0o600);
    }
  });

  it.each([
    ["missing schema", JSON.stringify({ defaultLocation: "team" }), /schema/i],
    ["future schema version", JSON.stringify({ schema: "rerail.config/2" }), /rerail update/i],
    ["invalid defaultLocation", JSON.stringify({ schema: PERSONAL_CONFIG_SCHEMA, defaultLocation: "global" }), /defaultLocation/i],
    ["duplicate keys", '{"schema":"rerail.config/1","defaultLocation":"team","defaultLocation":"personal"}', /duplicate/i],
    ["empty repository entry", JSON.stringify({ schema: PERSONAL_CONFIG_SCHEMA, rules: { r1: { repositories: [""] } } }), /repositories/i],
    ["traversal folder", JSON.stringify({ schema: PERSONAL_CONFIG_SCHEMA, rules: { r1: { repositories: ["*"], folders: ["../secret"] } } }), /folder/i],
    ["unknown rule field", JSON.stringify({ schema: PERSONAL_CONFIG_SCHEMA, rules: { r1: { unknown: true } } }), /unknown/i],
    ["pack traversal path", JSON.stringify({ schema: PERSONAL_CONFIG_SCHEMA, packs: [{ path: "../outside" }] }), /path/i],
    ["absolute pack path", JSON.stringify({ schema: PERSONAL_CONFIG_SCHEMA, packs: [{ path: "/etc/pack" }] }), /path/i],
    ["invalid JSON", "{ not valid json", /valid JSON/i],
  ])("rejects malformed config.json (%s)", async (_name, text, pattern) => {
    const home = await tempHome();
    writeFileSync(personalConfigPath(home), text, "utf8");

    const read = readPersonalConfig(home);
    expect(read.ok).toBe(false);
    if (!read.ok) expect(read.reason).toMatch(pattern);
    expect(() => updatePersonalConfig(home, current => current)).toThrow(PersonalConfigError);
  });

  it("refuses symlinked or oversized config.json", async () => {
    const home = await tempHome();
    const target = join(home, "outside.json");
    writeFileSync(target, JSON.stringify({ schema: PERSONAL_CONFIG_SCHEMA }), "utf8");
    symlinkSync(target, personalConfigPath(home));

    const symlinkRead = readPersonalConfig(home);
    expect(symlinkRead.ok).toBe(false);
    if (!symlinkRead.ok) expect(symlinkRead.reason).toMatch(/symbolic link/i);

    const bigHome = await tempHome();
    writeFileSync(personalConfigPath(bigHome), `{"schema":"rerail.config/1","pad":"${"x".repeat(1_100_000)}"}`, "utf8");
    const bigRead = readPersonalConfig(bigHome);
    expect(bigRead.ok).toBe(false);
    if (!bigRead.ok) expect(bigRead.reason).toMatch(/1 MiB/i);
  });

  it("resolves wildcard, repository-scoped, alias-matched, and per-repository folder targeting", () => {
    expect(resolvePersonalTargetFolders({ repositories: ["*"], folders: [""] }, "remote:github.com/acme/a", [])).toEqual([""]);
    expect(resolvePersonalTargetFolders({ repositories: ["remote:github.com/acme/a"], folders: ["web"] }, "remote:github.com/acme/b", ["remote:github.com/acme/a"])).toEqual(["web"]);
    expect(resolvePersonalTargetFolders({
      repositories: ["remote:github.com/acme/a", "remote:github.com/acme/b"],
      folders: [""],
      repositoryFolders: { "remote:github.com/acme/a": ["api"], "remote:github.com/acme/b": ["ui"] },
    }, "remote:github.com/acme/b", [])).toEqual(["ui"]);
    expect(resolvePersonalTargetFolders({ repositories: [], folders: [""] }, "remote:github.com/acme/a", [])).toBeUndefined();
  });

  it("changes sync and async stamps when config.json changes", async () => {
    const home = await tempHome();
    mkdirSync(home, { recursive: true });
    writePersonalConfig(home, { defaultLocation: "team", rules: {}, packs: [] });
    const firstSync = personalConfigStampSync(home);
    const firstAsync = await personalConfigStampAsync(home);
    expect(firstSync).not.toBe("");
    expect(firstSync).toBe(firstAsync);

    writePersonalConfig(home, { defaultLocation: "personal", rules: {}, packs: [] });
    const secondSync = personalConfigStampSync(home);
    expect(secondSync).not.toBe(firstSync);
    if (process.platform !== "win32") chmodSync(personalConfigPath(home), 0o600);
  });
});
