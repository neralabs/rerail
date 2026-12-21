import { chmodSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, symlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { installScanPacks } from "../../../src/cli/scan/pack-install.js";
import { installedPacksPrefix } from "../../../src/engine/index.js";
import { npmPackStore, type PackStore } from "../../../src/setup/index.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  for (const root of roots.splice(0)) removeFolderSync(root);
});
const NAME = "@example/rerail-pack-needles";
const ONE = `${NAME}@1.0.0`;
const TWO = `${NAME}@2.0.0`;

function fixture() {
  const root = mkdtempSync(join(tmpdir(), "scan-pack-install-"));
  roots.push(root);
  vi.stubEnv("RERAIL_HOME", join(root, "home"));
  const state = { authority: "registry-one", content: "ALPHA", offline: false };
  const storeOf = (home: string): PackStore => ({
    home,
    sourceIdentity: async () => state.authority,
    fetch: async () => ({ fetched: [], problems: [], release: async () => {} }),
    async install(specs) {
      if (state.offline) throw new Error("registry is offline");
      for (const spec of specs) {
        const at = spec.lastIndexOf("@");
        const name = spec.slice(0, at);
        const directory = join(installedPacksPrefix(home), "node_modules", ...name.split("/"));
        mkdirSync(join(directory, "rules"), { recursive: true });
        writeFileSync(join(directory, "package.json"), JSON.stringify({ name, version: spec.slice(at + 1) }));
        writeFileSync(join(directory, "rules", "value.txt"), state.content);
      }
    },
    remove: async () => {},
  });
  const scratch = (name: string) => {
    const path = join(root, name);
    mkdirSync(path, { recursive: true });
    return path;
  };
  const value = (home: string, name = NAME) => readFileSync(join(installedPacksPrefix(home), "node_modules", ...name.split("/"), "rules", "value.txt"), "utf8");
  return { root, state, storeOf, scratch, value };
}

describe("exact published packs retained for scans", () => {
  it("keeps rule files at the same path after the first scan ends, even when the registry is offline", async () => {
    const f = fixture();
    const first = await installScanPacks([ONE], f.scratch("head"), f.storeOf);
    removeFolderSync(join(f.root, "head"));
    f.state.offline = true;
    const base = await installScanPacks([ONE], f.scratch("base"), f.storeOf);
    expect(base).toBe(first);
    expect(f.value(base)).toBe("ALPHA");
  });

  it("never substitutes another version or another registry's bytes", async () => {
    const f = fixture();
    const first = await installScanPacks([ONE], f.scratch("one"), f.storeOf);
    f.state.content = "BETA";
    const second = await installScanPacks([TWO], f.scratch("two"), f.storeOf);
    f.state.authority = "registry-two";
    f.state.content = "OTHER";
    const other = await installScanPacks([ONE], f.scratch("other"), f.storeOf);
    expect(f.value(first)).toBe("ALPHA");
    expect(f.value(second)).toBe("BETA");
    expect(f.value(other)).toBe("OTHER");
    expect(new Set([first, second, other]).size).toBe(3);
  });

  it("reuses the same immutable set regardless of declaration order", async () => {
    const f = fixture();
    const extra = "rerail-pack-other@1.0.0";
    const first = await installScanPacks([ONE, extra], f.scratch("one"), f.storeOf);
    f.state.offline = true;
    const second = await installScanPacks([extra, ONE], f.scratch("two"), f.storeOf);
    expect(second).toBe(first);
    expect(f.value(second, "rerail-pack-other")).toBe("ALPHA");
  });

  it("discards a failed install's partial files before retrying", async () => {
    const f = fixture();
    let failed = false;
    const partial = (home: string): PackStore => {
      const store = f.storeOf(home);
      return { ...store, async install(specs, options) {
        await store.install(specs, options);
        if (!failed) {
          failed = true;
          writeFileSync(join(installedPacksPrefix(home), "partial.txt"), "not a published rule");
          throw new Error("download interrupted");
        }
      } };
    };
    await expect(installScanPacks([ONE], f.scratch("one"), partial)).rejects.toThrow("download interrupted");
    const retried = await installScanPacks([ONE], f.scratch("two"), partial);
    expect(f.value(retried)).toBe("ALPHA");
    expect(() => readFileSync(join(installedPacksPrefix(retried), "partial.txt"))).toThrow(/ENOENT/u);
  });

  it("does not publish a package installed at the wrong version", async () => {
    const f = fixture();
    const wrong = (home: string): PackStore => {
      const store = f.storeOf(home);
      return { ...store, install: async () => store.install([TWO]) };
    };
    await expect(installScanPacks([ONE], f.scratch("wrong"), wrong)).rejects.toThrow("requested package and version");
    const fixed = await installScanPacks([ONE], f.scratch("fixed"), f.storeOf);
    expect(JSON.parse(readFileSync(join(installedPacksPrefix(fixed), "node_modules", NAME, "package.json"), "utf8")).version).toBe("1.0.0");
    expect(f.value(fixed)).toBe("ALPHA");
  });

  it("lets concurrent scans read only the completed installation", async () => {
    const f = fixture();
    const started = Promise.withResolvers<void>();
    const release = Promise.withResolvers<void>();
    let installing = false;
    const held = (home: string): PackStore => {
      const store = f.storeOf(home);
      return { ...store, async install(specs, options) {
        if (installing) throw new Error("concurrent mutation of the installation");
        installing = true;
        started.resolve();
        await release.promise;
        await store.install(specs, options);
      } };
    };
    const first = installScanPacks([ONE], f.scratch("one"), held);
    await started.promise;
    const second = installScanPacks([ONE], f.scratch("two"), held);
    release.resolve();
    const [head, base] = await Promise.all([first, second]);
    expect(head).toBe(base);
    expect(f.value(head)).toBe("ALPHA");
    expect(f.value(base)).toBe("ALPHA");
  });

  it.skipIf(process.platform === "win32")("refuses a linked completion marker without changing a published installation", async () => {
    const f = fixture();
    const home = await installScanPacks([ONE], f.scratch("one"), f.storeOf);
    const target = join(f.root, "marker");
    writeFileSync(target, "someone else's file");
    unlinkSync(join(home, "complete"));
    symlinkSync(target, join(home, "complete"));
    await expect(installScanPacks([ONE], f.scratch("two"), f.storeOf)).rejects.toThrow("regular completion marker");
    expect(f.value(home)).toBe("ALPHA");
    expect(readFileSync(target, "utf8")).toBe("someone else's file");
  });

  it("refuses a linked cache directory before installing outside its private root", async () => {
    const f = fixture();
    const outside = f.scratch("outside");
    writeFileSync(join(outside, "mine.txt"), "not a scan pack");
    mkdirSync(join(f.root, "home"), { recursive: true });
    symlinkSync(outside, join(f.root, "home", "rerail-scan-packs"), "junction");
    await expect(installScanPacks([ONE], f.scratch("scan"), f.storeOf)).rejects.toThrow("regular scan-pack cache directory");
    expect(readdirSync(outside)).toEqual(["mine.txt"]);
    expect(readFileSync(join(outside, "mine.txt"), "utf8")).toBe("not a scan pack");
  });

  it("names a damaged completed installation without mutating an active reader's files", async () => {
    const f = fixture();
    const home = await installScanPacks([ONE], f.scratch("one"), f.storeOf);
    unlinkSync(join(installedPacksPrefix(home), "node_modules", NAME, "package.json"));
    f.state.offline = true;
    await expect(installScanPacks([ONE], f.scratch("two"), f.storeOf)).rejects.toThrow(`remove ${home} and retry`);
    expect(f.value(home)).toBe("ALPHA");
  });

  it.skipIf(process.platform === "win32").each(["cache", "entry"] as const)("refuses an existing %s directory accessible by other users", async target => {
    const f = fixture();
    const home = await installScanPacks([ONE], f.scratch("one"), f.storeOf);
    chmodSync(target === "cache" ? dirname(home) : home, 0o777);
    await expect(installScanPacks([ONE], f.scratch("two"), f.storeOf)).rejects.toThrow("private to the current user");
    expect(f.value(home)).toBe("ALPHA");
  });

  it.skipIf(process.platform === "win32")("refuses a cache another account owns", async () => {
    const f = fixture();
    const home = await installScanPacks([ONE], f.scratch("one"), f.storeOf);
    vi.spyOn(process, "geteuid").mockReturnValue(process.geteuid!() + 1);
    await expect(installScanPacks([ONE], f.scratch("two"), f.storeOf)).rejects.toThrow("private to the current user");
    expect(f.value(home)).toBe("ALPHA");
  });

  it("reads mutable stores anew for each scan", async () => {
    const f = fixture();
    const mutable = (home: string): PackStore => {
      const { sourceIdentity: _identity, ...store } = f.storeOf(home);
      return store;
    };
    const first = await installScanPacks([ONE], f.scratch("one"), mutable);
    f.state.content = "EDITED";
    const second = await installScanPacks([ONE], f.scratch("two"), mutable);
    expect(f.value(first)).toBe("ALPHA");
    expect(f.value(second)).toBe("EDITED");
  });
});

describe("npm scan-pack authority", () => {
  it("includes scoped registry configuration, without recording its URLs in the identity", async () => {
    let registry = "https://first.example/";
    const source = npmPackStore("unused", async args => ({ stdout: args.includes("@example:registry") ? registry : "https://default.example/", stderr: "" }));
    const first = await source.sourceIdentity!([NAME]);
    registry = "https://second.example/";
    const second = await source.sourceIdentity!([NAME]);
    expect(first).toMatch(/^[a-f0-9]{64}$/u);
    expect(second).not.toBe(first);
  });

  it("does not let declaration order change the authority of the same scopes", async () => {
    const source = npmPackStore("unused", async args => ({ stdout: args.join("\n"), stderr: "" }));
    expect(await source.sourceIdentity!([NAME, "@another/rerail-pack-other", "rerail-pack-free"]))
      .toBe(await source.sourceIdentity!(["rerail-pack-free", "@another/rerail-pack-other", NAME]));
  });
});
