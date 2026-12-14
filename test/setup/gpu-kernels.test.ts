import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { installedKernelsDirectories, installedKernelsPrefix, withHomeLock } from "../../src/engine/index.js";
import type { NpmRunner } from "../../src/runtime/index.js";
import { installGpuKernels, KERNELS_LOCK, setUpGpuKernels } from "../../src/setup/gpu-kernels.js";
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

/** Writes into `prefix` (`home`'s kernels prefix by default) what npm leaves after installing `name@version`: its record, and the package with its `gpu/`. */
function installed(home: string, name: string, version: string, prefix: string = installedKernelsPrefix(home)): string {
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
      installed(home, spec.slice(0, at), spec.slice(at + 1), args[args.indexOf("--prefix") + 1]);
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
    // Into a staging prefix, put in the prefix's place only once its signature is checked.
    const staging = `${prefix}.staging`;
    expect(calls).toEqual([
      ["install", "--prefix", staging, "--ignore-scripts", "--omit=dev", "--no-audit", "--no-fund", "--save-exact", "--", `${METAL}@0.3.0`],
      ["audit", "signatures", "--prefix", staging],
    ]);
    expect(installedKernelsDirectories(home)).toEqual([join(prefix, "node_modules", "@neralabs", "rerail-kernels-metal")]);
    expect(existsSync(staging)).toBe(false);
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

  it("keeps what is installed where the engine names no package: no GPU of a shipped target, a device that did not open, or an engine that cannot tell", async () => {
    const home = temporaryHome();
    const metal = installed(home, METAL, "0.3.0");
    const { npm, calls } = fakeNpm(home);
    for (const needed of [undefined, null]) expect(await installGpuKernels(home, "0.3.0", needed, npm)).toBeUndefined();
    expect(installedKernelsDirectories(home)).toEqual([metal]);
    expect(calls).toEqual([]);
  });

  it("says so and keeps what was installed where npm or the signature check fails", async () => {
    for (const fail of [{ install: "npm error 404 Not Found\nmore" }, { audit: "npm error 1 package has an invalid registry signature" }]) {
      const home = temporaryHome();
      const old = installed(home, METAL, "0.2.9");
      const { npm } = fakeNpm(home, fail);
      const line = await installGpuKernels(home, "0.3.0", METAL, npm);
      expect(line).toMatch(new RegExp(`^GPU kernels: could not install ${METAL}@0\\.3\\.0 \\(.+\\)\\. Rerail compiles its GPU kernels the first time it uses them instead\\.$`, "u"));
      expect(line).not.toContain("more");
      // The package whose check failed never reaches the prefix, so the next run checks it again.
      expect(installedKernelsDirectories(home)).toEqual([old]);
      expect(existsSync(`${installedKernelsPrefix(home)}.staging`)).toBe(false);
    }
  });

  it("removes a staging prefix a stopped run left before it installs", async () => {
    const home = temporaryHome();
    const left = installed(home, "@neralabs/rerail-kernels-cuda-sm8-linux", "0.3.0", `${installedKernelsPrefix(home)}.staging`);
    const { npm } = fakeNpm(home);
    expect(await installGpuKernels(home, "0.3.0", METAL, npm)).toContain(`installed ${METAL}@0.3.0`);
    expect(existsSync(left)).toBe(false);
    expect(installedKernelsDirectories(home)).toEqual([join(installedKernelsPrefix(home), "node_modules", "@neralabs", "rerail-kernels-metal")]);
  });

  it("removes what a stopped swap left aside, and leaves nothing aside once the new package is in place", async () => {
    const home = temporaryHome();
    const prefix = installedKernelsPrefix(home);
    installed(home, METAL, "0.2.9");
    const aside = installed(home, "@neralabs/rerail-kernels-cuda-sm8-linux", "0.2.8", `${prefix}.old`);
    const { npm } = fakeNpm(home);
    expect(await installGpuKernels(home, "0.3.0", METAL, npm)).toContain(`installed ${METAL}@0.3.0`);
    expect(existsSync(aside)).toBe(false);
    expect(existsSync(`${prefix}.old`)).toBe(false);
    expect(JSON.parse(readFileSync(join(prefix, "package.json"), "utf8"))).toEqual({ dependencies: { [METAL]: "0.3.0" } });
  });

  it("says another process is installing, runs no npm and keeps what is installed, while that process holds the lock", async () => {
    const home = temporaryHome();
    const old = installed(home, METAL, "0.2.9");
    const { npm, calls } = fakeNpm(home);
    const busy = (): Error => new Error("held by this test");
    const line = await withHomeLock(home, { name: KERNELS_LOCK, busy }, async () => await installGpuKernels(home, "0.3.0", METAL, npm, { lockWaitMs: 0 }));
    expect(line).toMatch(new RegExp(`^GPU kernels: could not install ${METAL}@0\\.3\\.0 \\(another Rerail process \\(pid \\d+\\) is installing the GPU kernels package\\)\\. Rerail compiles`, "u"));
    expect(calls).toEqual([]);
    expect(installedKernelsDirectories(home)).toEqual([old]);
  });

  it("installs nothing for a name that is no kernels package, or a version that is no release's", async () => {
    const home = temporaryHome();
    const { npm, calls } = fakeNpm(home);
    for (const [needed, version] of [["file:/tmp/x", "0.3.0"], ["@neralabs/rerail-pack-node", "0.3.0"], [METAL, "latest"], [METAL, "0.3.0 || git+https://example.com/x"]] as const) {
      expect(await installGpuKernels(home, version, needed, npm)).toBe(`GPU kernels: not installed (${needed}@${version} is no kernels package at a release's version). Rerail compiles its GPU kernels the first time it uses them instead.`);
    }
    expect(calls).toEqual([]);
    expect(await installGpuKernels(home, "0.3.0-next.1", METAL, npm)).toContain(`installed ${METAL}@0.3.0-next.1`);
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
