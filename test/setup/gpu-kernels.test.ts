import { existsSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { installedKernelsDirectories, installedKernelsPrefix } from "../../src/engine/index.js";
import type { NpmRunner } from "../../src/runtime/index.js";
import { installGpuKernels, setUpGpuKernels } from "../../src/setup/gpu-kernels.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";

const homes: string[] = [];
afterEach(() => {
  for (const home of homes.splice(0)) removeFolderSync(home);
});

function temporaryHome(): string {
  const home = mkdtempSync(join(tmpdir(), "rerail-gpu-kernels-"));
  homes.push(home);
  return home;
}

/** Writes into `home`'s kernels prefix what npm leaves after installing `name@version`: its record, and the package with its `gpu/`. */
function installed(home: string, name: string, version: string): string {
  const prefix = installedKernelsPrefix(home);
  const directory = join(prefix, "node_modules", ...name.split("/"));
  mkdirSync(join(directory, "gpu", "apple7"), { recursive: true });
  writeFileSync(join(directory, "package.json"), JSON.stringify({ name, version }));
  writeFileSync(join(prefix, "package.json"), JSON.stringify({ dependencies: { [name]: version } }));
  return directory;
}

/** A fake npm in `home`: an install of a spec installs it, unless `fail` says otherwise; records each call. */
function fakeNpm(home: string, fail: { install?: string; audit?: string } = {}): { npm: NpmRunner; calls: string[][] } {
  const calls: string[][] = [];
  const npm: NpmRunner = async args => {
    calls.push([...args]);
    if (args[0] === "install") {
      if (fail.install !== undefined) throw new Error(fail.install);
      const spec = args.at(-1)!;
      const at = spec.lastIndexOf("@");
      installed(home, spec.slice(0, at), spec.slice(at + 1));
    }
    if (args[0] === "audit" && fail.audit !== undefined) throw new Error(fail.audit);
    return { stdout: "", stderr: "" };
  };
  return { npm, calls };
}

const METAL = "@neralabs/rerail-kernels-metal";

describe("the GPU kernels package (decision 0651)", () => {
  it("installs the package the GPU needs at Rerail's version, without its scripts, and checks its signature", async () => {
    const home = temporaryHome();
    const { npm, calls } = fakeNpm(home);
    expect(await installGpuKernels(home, "0.3.0", METAL, npm)).toBe(`GPU kernels: installed ${METAL}@0.3.0 for this machine's GPU`);
    const prefix = installedKernelsPrefix(home);
    expect(calls).toEqual([
      ["install", "--prefix", prefix, "--ignore-scripts", "--omit=dev", "--no-audit", "--no-fund", "--save-exact", "--", `${METAL}@0.3.0`],
      ["audit", "signatures", "--prefix", prefix],
    ]);
    expect(installedKernelsDirectories(home)).toEqual([join(prefix, "node_modules", "@neralabs", "rerail-kernels-metal")]);
  });

  it("leaves the package as it is when it is installed at Rerail's version", async () => {
    const home = temporaryHome();
    installed(home, METAL, "0.3.0");
    const { npm, calls } = fakeNpm(home);
    expect(await installGpuKernels(home, "0.3.0", METAL, npm)).toBeUndefined();
    expect(calls).toEqual([]);
  });

  it("replaces a package of another version, or of another GPU, with the one this version needs", async () => {
    const home = temporaryHome();
    const old = installed(home, "@neralabs/rerail-kernels-cuda-sm8-linux", "0.2.9");
    const { npm } = fakeNpm(home);
    expect(await installGpuKernels(home, "0.3.0", METAL, npm)).toContain(`installed ${METAL}@0.3.0`);
    expect(existsSync(old)).toBe(false);
  });

  it("removes the package where the GPU needs none, and does nothing for an engine that cannot tell", async () => {
    const home = temporaryHome();
    installed(home, METAL, "0.3.0");
    const { npm, calls } = fakeNpm(home);
    expect(await installGpuKernels(home, "0.3.0", undefined, npm)).toBeUndefined();
    expect(installedKernelsDirectories(home)).toHaveLength(1);
    expect(await installGpuKernels(home, "0.3.0", null, npm)).toBe(`GPU kernels: removed ${METAL}@0.3.0, as this machine's GPU needs none of them`);
    expect(existsSync(installedKernelsPrefix(home))).toBe(false);
    expect(await installGpuKernels(home, "0.3.0", null, npm)).toBeUndefined();
    expect(calls).toEqual([]);
  });

  it("says so and leaves nothing installed where npm or the signature check fails", async () => {
    for (const fail of [{ install: "npm error 404 Not Found\nmore" }, { audit: "npm error 1 package has an invalid registry signature" }]) {
      const home = temporaryHome();
      const { npm } = fakeNpm(home, fail);
      const line = await installGpuKernels(home, "0.3.0", METAL, npm);
      expect(line).toMatch(new RegExp(`^GPU kernels: could not install ${METAL}@0\\.3\\.0 \\(.+\\)\\. Rerail compiles its GPU kernels the first time it uses them instead\\.$`, "u"));
      expect(line).not.toContain("more");
      expect(installedKernelsDirectories(home)).toEqual([]);
    }
  });

  it("names to the engine only the kernels packages in the prefix that hold kernels", () => {
    const home = temporaryHome();
    expect(installedKernelsDirectories(home)).toEqual([]);
    const metal = installed(home, METAL, "0.3.0");
    mkdirSync(join(installedKernelsPrefix(home), "node_modules", "@neralabs", "rerail-kernels-empty"), { recursive: true });
    mkdirSync(join(installedKernelsPrefix(home), "node_modules", "@neralabs", "rerail-pack-node", "gpu"), { recursive: true });
    expect(installedKernelsDirectories(home)).toEqual([metal]);
  });

  it("is off under RERAIL_GPU_KERNELS_PACKAGE=0", async () => {
    expect(await setUpGpuKernels(temporaryHome(), "0.3.0", { RERAIL_GPU_KERNELS_PACKAGE: "0" })).toBeUndefined();
  });
});
