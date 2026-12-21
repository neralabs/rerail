import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, unlinkSync, writeFileSync } from "node:fs";
import { rename as fsRename } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  CORE_SWAP_FILE,
  coreInstallProblem,
  installedBin,
  installResolution,
  packInstallProblem,
} from "../../src/setup/configuration-install.js";
import type { Resolution } from "../../src/setup/configuration-resolution.js";
import type { PackStore } from "../../src/setup/rule-pack-store.js";
import type { PackageRegistry } from "../../src/setup/updater.js";
import { ENTRY_POINTS, nativeEnginePackageName, nativePlatformSuffix } from "../../src/engine/index.js";
import type { Progress } from "../../src/runtime/index.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";

const NO_PROGRESS: Progress = { step: async (_label, work) => await work() };

const roots: string[] = [];
afterEach(() => {
  for (const root of roots.splice(0)) removeFolderSync(root);
});

function tempDir(prefix: string): string {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  roots.push(dir);
  return dir;
}

const CORE_PACKAGE = "@neralabs/rerail";
const ENGINE_PKG = nativeEnginePackageName();
const ENGINE_FILE = `rerail_engine.${nativePlatformSuffix()}.node`;
const BIN_NAME = process.platform === "win32" ? "rerail.cmd" : "rerail";

/** Writes a complete installed core at `coreDir` for `version`, omitting any named component for fault tests. */
function writeCore(
  coreDir: string,
  version: string,
  omit: ReadonlySet<"bin" | "cli" | "nativePkg" | "nativeAddon"> = new Set(),
): void {
  const pkgRoot = join(coreDir, "node_modules", ...CORE_PACKAGE.split("/"));
  mkdirSync(pkgRoot, { recursive: true });
  writeFileSync(join(pkgRoot, "package.json"), JSON.stringify({ name: CORE_PACKAGE, version }));
  if (!omit.has("cli")) {
    const cliPath = join(pkgRoot, ...ENTRY_POINTS.cli.split("/"));
    mkdirSync(join(cliPath, ".."), { recursive: true });
    writeFileSync(cliPath, `// cli ${version}\n`);
  }
  if (!omit.has("bin")) {
    const binDir = join(coreDir, "node_modules", ".bin");
    mkdirSync(binDir, { recursive: true });
    writeFileSync(join(binDir, BIN_NAME), `#!/bin/sh\n# ${version}\n`);
  }
  if (!omit.has("nativePkg")) {
    const engineDir = join(coreDir, "node_modules", ...ENGINE_PKG.split("/"));
    mkdirSync(engineDir, { recursive: true });
    writeFileSync(join(engineDir, "package.json"), JSON.stringify({ name: ENGINE_PKG, version }));
    if (!omit.has("nativeAddon")) {
      writeFileSync(join(engineDir, ENGINE_FILE), `addon-${version}`);
    }
  }
}

/** Writes a complete installed pack into `<prefix>/packs`, omitting any named component for fault tests. */
function writePack(
  prefix: string,
  id: string,
  version: string,
  omit: ReadonlySet<"packJson" | "ruleDoc"> = new Set(),
): void {
  const packageName = `@neralabs/rerail-pack-${id}`;
  const packsPrefix = join(prefix, "packs");
  const packDir = join(packsPrefix, "node_modules", ...packageName.split("/"));
  mkdirSync(packDir, { recursive: true });
  const manifestPath = join(packsPrefix, "package.json");
  const recorded = existsSync(manifestPath)
    ? (JSON.parse(readFileSync(manifestPath, "utf8")) as { dependencies?: Record<string, string> }).dependencies ?? {}
    : {};
  recorded[packageName] = version;
  writeFileSync(manifestPath, JSON.stringify({ dependencies: recorded }));
  writeFileSync(join(packDir, "package.json"), JSON.stringify({ name: packageName, version }));
  if (!omit.has("packJson")) {
    writeFileSync(join(packDir, "pack.json"), JSON.stringify({
      format: "rerail.rule-pack/v1",
      id,
      name: id,
      category: "framework",
      covers: "Test pack.",
      reason: "test",
      match: { any: [{ files: ["**/*.ts"], label: "ts" }] },
      rules: [{ id: `${id}-rule`, document: `rules/${id}-rule.json`, title: "Rule", group: id }],
    }));
  }
  if (!omit.has("ruleDoc")) {
    mkdirSync(join(packDir, "rules"), { recursive: true });
    writeFileSync(join(packDir, "rules", `${id}-rule.json`), JSON.stringify({
      format: "rerail.policy/v1",
      id: `${id}-rule`,
      revision: 1,
      mode: "steer",
      description: "Test rule.",
      scope: { include: ["**/*.ts"], exclude: [] },
      clauses: [{ id: "c1", violation: { code: "c1", anchor: "witness.span", message: "No" }, forbid: { regex: { pattern: "NOPE", source: "file.content" } } }],
    }));
  }
}

function resolution(coreVersion: string, packs: readonly { id: string; version: string }[] = []): Resolution {
  return {
    schema: "rerail.resolve/1",
    channel: "canary",
    core: { range: ">=0.3.2-0", version: coreVersion, from: "canary" },
    packs: packs.map(pack => ({
      id: pack.id,
      packageName: `@neralabs/rerail-pack-${pack.id}`,
      version: pack.version,
      pinned: false,
      from: "canary",
    })),
    problems: [],
  };
}

function fakeHarness(): {
  core: PackageRegistry;
  storeOf: (home: string) => PackStore;
  coreInstalls: string[];
  packInstalls: string[][];
  failCore: Error | undefined;
  failPacks: Error | undefined;
  omitCore: Set<"bin" | "cli" | "nativePkg" | "nativeAddon">;
  omitPack: Set<"packJson" | "ruleDoc">;
} {
  const coreInstalls: string[] = [];
  const packInstalls: string[][] = [];
  const state = {
    failCore: undefined as Error | undefined,
    failPacks: undefined as Error | undefined,
    omitCore: new Set<"bin" | "cli" | "nativePkg" | "nativeAddon">(),
    omitPack: new Set<"packJson" | "ruleDoc">(),
  };
  const core: PackageRegistry = {
    resolveVersion: async () => "0.3.3-canary.2",
    installVersion: async (version, stagingPrefix) => {
      coreInstalls.push(version);
      if (state.failCore !== undefined) throw state.failCore;
      writeCore(stagingPrefix, version, state.omitCore);
    },
  };
  const storeOf = (home: string): PackStore => ({
    home,
    fetch: async () => ({ fetched: [], problems: [], release: async () => {} }),
    install: async specs => {
      packInstalls.push([...specs]);
      if (state.failPacks !== undefined) throw state.failPacks;
      for (const spec of specs) {
        const at = spec.lastIndexOf("@");
        const name = spec.slice(0, at);
        const version = spec.slice(at + 1);
        const id = name.replace(/^@neralabs\/rerail-pack-/u, "");
        writePack(home, id, version, state.omitPack);
      }
    },
    remove: async names => {
      for (const name of names) removeFolderSync(join(home, "packs", "node_modules", ...name.split("/")));
    },
  });
  return {
    core,
    storeOf,
    coreInstalls,
    packInstalls,
    get failCore() { return state.failCore; },
    set failCore(value) { state.failCore = value; },
    get failPacks() { return state.failPacks; },
    set failPacks(value) { state.failPacks = value; },
    omitCore: state.omitCore,
    omitPack: state.omitPack,
  };
}

describe("configuration-install transactional core replacement (S4)", () => {
  it("preserves working V1 when moving existing core aside fails", async () => {
    const prefix = join(tempDir("rerail-s4-"), "prefix");
    const harness = fakeHarness();
    expect((await installResolution(resolution("0.3.2"), prefix, harness.core, harness.storeOf, NO_PROGRESS)).problems).toEqual([]);

    const corePath = join(prefix, "core");
    const failed = await installResolution(resolution("0.3.3-canary.2"), prefix, harness.core, harness.storeOf, NO_PROGRESS, {
      rename: async (from, to) => {
        if (from === corePath && to.endsWith(".previous")) throw Object.assign(new Error("EIO: move aside failed"), { code: "EIO" });
        await fsRename(from, to);
      },
    });
    expect(failed.bin).toBeNull();
    expect(failed.problems).toEqual([{ file: "", message: expect.stringContaining("EIO: move aside failed") }]);
    expect(coreInstallProblem(corePath, "0.3.2")).toBeUndefined();
    expect(readdirSync(prefix).filter(name => name.includes("core"))).toEqual(["core"]);
  });

  it("restores working V1 when activating staged V2 fails during rename", async () => {
    const prefix = join(tempDir("rerail-s4-"), "prefix");
    const harness = fakeHarness();
    expect((await installResolution(resolution("0.3.2"), prefix, harness.core, harness.storeOf, NO_PROGRESS)).problems).toEqual([]);

    const corePath = join(prefix, "core");
    const failed = await installResolution(resolution("0.3.3-canary.2"), prefix, harness.core, harness.storeOf, NO_PROGRESS, {
      rename: async (from, to) => {
        if (from.endsWith(".staging") && to === corePath) throw Object.assign(new Error("EIO: activation failed"), { code: "EIO" });
        await fsRename(from, to);
      },
    });
    expect(failed.bin).toBeNull();
    expect(failed.problems).toEqual([{ file: "", message: expect.stringContaining("EIO: activation failed") }]);
    expect(coreInstallProblem(corePath, "0.3.2")).toBeUndefined();
    expect(readdirSync(prefix).filter(name => name.includes("core"))).toEqual(["core"]);
  });

  it("never discards both V1 and staged V2 when activation and rollback both fail, and the next run finishes activation without redownloading", async () => {
    const prefix = join(tempDir("rerail-s4-"), "prefix");
    const harness = fakeHarness();
    expect((await installResolution(resolution("0.3.2"), prefix, harness.core, harness.storeOf, NO_PROGRESS)).problems).toEqual([]);

    const corePath = join(prefix, "core");
    const doubleFault = await installResolution(resolution("0.3.3-canary.2"), prefix, harness.core, harness.storeOf, NO_PROGRESS, {
      rename: async (from, to) => {
        if (to === corePath) throw Object.assign(new Error("EIO: rename failed"), { code: "EIO" });
        await fsRename(from, to);
      },
    });
    expect(doubleFault.bin).toBeNull();
    expect(doubleFault.problems).toEqual([{ file: "", message: expect.stringContaining("Recovery state was preserved") }]);
    // Both the durable record, the staged V2, and the V1 backup survive on disk.
    const entries = readdirSync(prefix);
    expect(entries).toContain(CORE_SWAP_FILE);
    expect(entries.some(name => name.endsWith(".staging"))).toBe(true);
    expect(entries.some(name => name.endsWith(".previous"))).toBe(true);

    harness.coreInstalls.length = 0;
    const recovered = await installResolution(resolution("0.3.3-canary.2"), prefix, harness.core, harness.storeOf, NO_PROGRESS);
    expect(recovered.problems).toEqual([]);
    expect(recovered.bin).toBe(installedBin(prefix));
    expect(harness.coreInstalls).toEqual([]);
    expect(coreInstallProblem(corePath, "0.3.3-canary.2")).toBeUndefined();
    expect(readdirSync(prefix).filter(name => name.includes("core"))).toEqual(["core"]);
  });

  it.each([
    { name: "finishes V2 activation when retrying V2", target: "0.3.3-canary.2" },
    { name: "restores V1 backup when reverting to V1", target: "0.3.2" },
  ])("recovers cleanly from a mid-swap interruption without redownloading ($name)", async ({ target }) => {
    const prefix = join(tempDir("rerail-s4-"), "prefix");
    const harness = fakeHarness();
    mkdirSync(prefix, { recursive: true });
    writeCore(join(prefix, ".core.old.previous"), "0.3.2");
    writeCore(join(prefix, ".core.new.staging"), "0.3.3-canary.2");
    writeFileSync(join(prefix, CORE_SWAP_FILE), JSON.stringify({ version: "0.3.3-canary.2", staging: ".core.new.staging", backup: ".core.old.previous" }));

    const recovered = await installResolution(resolution(target), prefix, harness.core, harness.storeOf, NO_PROGRESS);
    expect(recovered.problems).toEqual([]);
    expect(recovered.bin).toBe(installedBin(prefix));
    expect(harness.coreInstalls).toEqual([]);
    expect(coreInstallProblem(join(prefix, "core"), target)).toBeUndefined();
    expect(readdirSync(prefix).filter(name => name.includes("core"))).toEqual(["core"]);
  });

  it("ignores a damaged swap record whose entries are not core staging/backup names", async () => {
    const prefix = join(tempDir("rerail-n6-"), "prefix");
    const harness = fakeHarness();
    expect((await installResolution(resolution("0.3.2"), prefix, harness.core, harness.storeOf, NO_PROGRESS)).problems).toEqual([]);
    const packsDir = join(prefix, "packs");
    mkdirSync(packsDir, { recursive: true });
    writeFileSync(join(packsDir, "sentinel.txt"), "keep");
    writeFileSync(join(prefix, CORE_SWAP_FILE), JSON.stringify({ version: "0.3.2", staging: "packs", backup: "packs" }));

    expect((await installResolution(resolution("0.3.2"), prefix, harness.core, harness.storeOf, NO_PROGRESS)).problems).toEqual([]);
    expect(existsSync(join(packsDir, "sentinel.txt"))).toBe(true);
  });
});

describe("configuration-install same-version integrity verification (S5)", () => {
  const V2 = resolution("0.3.3-canary.2", [{ id: "react", version: "0.3.3-canary.1" }]);

  it.each([
    {
      name: ".bin/rerail executable",
      kind: "core" as const,
      damage: (prefix: string) => unlinkSync(installedBin(prefix)),
      expectedReason: `.bin/${BIN_NAME}`,
    },
    {
      name: "CLI entrypoint",
      kind: "core" as const,
      damage: (prefix: string) => unlinkSync(join(prefix, "core", "node_modules", ...CORE_PACKAGE.split("/"), ...ENTRY_POINTS.cli.split("/"))),
      expectedReason: ENTRY_POINTS.cli,
    },
    {
      name: "native engine package",
      kind: "core" as const,
      damage: (prefix: string) => removeFolderSync(join(prefix, "core", "node_modules", ...ENGINE_PKG.split("/"))),
      expectedReason: ENGINE_PKG,
    },
    {
      name: "native engine addon binary",
      kind: "core" as const,
      damage: (prefix: string) => unlinkSync(join(prefix, "core", "node_modules", ...ENGINE_PKG.split("/"), ENGINE_FILE)),
      expectedReason: ENGINE_FILE,
    },
    {
      name: "pack manifest (pack.json)",
      kind: "pack" as const,
      damage: (prefix: string) => unlinkSync(join(prefix, "packs", "node_modules", "@neralabs", "rerail-pack-react", "pack.json")),
      expectedReason: "pack.json",
    },
    {
      name: "pack rule document",
      kind: "pack" as const,
      damage: (prefix: string) => unlinkSync(join(prefix, "packs", "node_modules", "@neralabs", "rerail-pack-react", "rules", "react-rule.json")),
      expectedReason: "rules/react-rule.json",
    },
  ])("detects missing $name on same-version reuse, refuses when unrepairable, and repairs when installable", async ({ kind, damage, expectedReason }) => {
    const prefix = join(tempDir("rerail-s5-"), "prefix");
    const harness = fakeHarness();
    const initial = await installResolution(V2, prefix, harness.core, harness.storeOf, NO_PROGRESS);
    expect(initial.problems).toEqual([]);
    expect(initial.bin).toBe(installedBin(prefix));

    // Damage the single component without changing package.json.version.
    damage(prefix);
    harness.coreInstalls.length = 0;
    harness.packInstalls.length = 0;

    // When offline / repair fails, never return success metadata; name the missing component.
    if (kind === "core") harness.failCore = new Error("ENOTFOUND registry.npmjs.org");
    else harness.failPacks = new Error("ENOTFOUND registry.npmjs.org");
    const refused = await installResolution(V2, prefix, harness.core, harness.storeOf, NO_PROGRESS);
    expect(refused.bin).toBeNull();
    expect(refused.problems).toHaveLength(1);
    expect(refused.problems[0]!.message).toContain(expectedReason);

    // When installable, re-running automatically repairs the broken component and succeeds.
    harness.failCore = undefined;
    harness.failPacks = undefined;
    harness.coreInstalls.length = 0;
    harness.packInstalls.length = 0;
    const repaired = await installResolution(V2, prefix, harness.core, harness.storeOf, NO_PROGRESS);
    expect(repaired.problems).toEqual([]);
    expect(repaired.bin).toBe(installedBin(prefix));
    expect(harness.coreInstalls).toEqual(kind === "core" ? ["0.3.3-canary.2"] : []);
    expect(harness.packInstalls).toEqual(kind === "pack" ? [["@neralabs/rerail-pack-react@0.3.3-canary.1"]] : []);
    expect(coreInstallProblem(join(prefix, "core"), "0.3.3-canary.2")).toBeUndefined();
    expect(packInstallProblem(prefix, { id: "react", packageName: "@neralabs/rerail-pack-react", version: "0.3.3-canary.1" })).toBeUndefined();
  });

  it("refuses a newly staged core or pack that is still missing a required component after installation", async () => {
    const prefix = join(tempDir("rerail-s5-incomplete-"), "prefix");
    const harness = fakeHarness();
    // Install working V1 first; a broken V2 staging must never replace it.
    expect((await installResolution(resolution("0.3.2"), prefix, harness.core, harness.storeOf, NO_PROGRESS)).problems).toEqual([]);
    harness.omitCore.add("cli");
    const brokenCore = await installResolution(V2, prefix, harness.core, harness.storeOf, NO_PROGRESS);
    expect(brokenCore.bin).toBeNull();
    expect(brokenCore.problems).toEqual([{ file: "", message: expect.stringContaining(ENTRY_POINTS.cli) }]);
    expect(coreInstallProblem(join(prefix, "core"), "0.3.2")).toBeUndefined();

    // Fix core, break pack rule document during install.
    harness.omitCore.clear();
    harness.omitPack.add("ruleDoc");
    const brokenPack = await installResolution(V2, prefix, harness.core, harness.storeOf, NO_PROGRESS);
    expect(brokenPack.bin).toBeNull();
    expect(brokenPack.problems).toEqual([{ file: "", message: expect.stringContaining("rules/react-rule.json") }]);
  });
});
