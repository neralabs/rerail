// scripts/check/ci/kernels-inputs.mjs: the inputs a GPU kernels package depends on (engine inputs, hasher script,
// package name, runner image, and GPU compiler toolchain), whose SHA-256 digest keys `.github/actions/kernels-artifact`.

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";
import { trackedBlobs } from "../../../scripts/check/ci/engine-inputs.mjs";
import { kernelsHash, kernelsInputs, parseArgs } from "../../../scripts/check/ci/kernels-inputs.mjs";
import { removeFolderSync } from "../../support/platform/remove-folder.ts";

const ROOT = fileURLToPath(new URL("../../..", import.meta.url));

/** Git with none of an enclosing hook's index or directory. */
const ENV = { ...process.env };
for (const key of ["GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE"]) delete ENV[key];
const git = (cwd, ...args) => execFileSync("git", args, { cwd, env: ENV, encoding: "utf8" });

const roots = [];
afterEach(() => {
  for (const root of roots.splice(0)) removeFolderSync(root);
});

const NAPI = { binaryName: "rerail_engine", targets: ["x86_64-unknown-linux-gnu"] };

function repository(files) {
  const root = mkdtempSync(join(tmpdir(), "rerail-kernels-inputs-"));
  roots.push(root);
  const all = {
    "package.json": JSON.stringify({ name: "x", napi: NAPI }),
    "package-lock.json": JSON.stringify({ packages: { "node_modules/@napi-rs/cli": { version: "3.0.0" } } }),
    "Cargo.toml": '[workspace]\nmembers = ["native"]\n',
    "native/Cargo.toml": '[package]\nname = "e"\n',
    "native/src/lib.rs": "pub fn k() {}\n",
    "scripts/check/ci/kernels-inputs.mjs": "// v1\n",
    "src/index.ts": "export const x = 1;\n",
    ...files,
  };
  for (const [path, content] of Object.entries(all)) {
    mkdirSync(join(root, dirname(path)), { recursive: true });
    writeFileSync(join(root, path), content);
  }
  git(root, "init", "--quiet");
  git(root, "add", "--all");
  return root;
}

describe("parseArgs", () => {
  it("parses required flags and --list, and rejects missing or unknown arguments", () => {
    expect(parseArgs(["--package", "metal", "--runner", "macos-15", "--toolchain", "metal:xcode26"])).toEqual({
      package: "metal",
      runner: "macos-15",
      toolchain: "metal:xcode26",
      list: false,
    });
    expect(parseArgs(["--package", "cuda-sm8-linux", "--runner", "ubuntu-24.04", "--toolchain", "cuda:nvrtc13+12.9", "--list"]).list).toBe(true);
    expect(() => parseArgs(["--runner", "macos-15", "--toolchain", "metal:xcode26"])).toThrow(/--package/);
    expect(() => parseArgs(["--package", "metal", "--toolchain", "metal:xcode26"])).toThrow(/--runner/);
    expect(() => parseArgs(["--package", "metal", "--runner", "macos-15"])).toThrow(/--toolchain/);
    expect(() => parseArgs(["--package", "metal", "--runner", "macos-15", "--toolchain", "metal:xcode26", "--bogus"])).toThrow(/unknown argument/);
  });
});

describe("kernelsInputs and kernelsHash", () => {
  const baseOpts = { package: "metal", runner: "macos-15", toolchain: "metal:xcode26" };

  it("changes with engine sources, the hasher script, package, runner, or toolchain, and ignores unrelated files", () => {
    const hashOf = (files, opts = baseOpts) => kernelsHash(repository(files), opts);
    const base = hashOf({});
    expect(base).toMatch(/^[0-9a-f]{64}$/u);
    expect(hashOf({ "native/src/lib.rs": "pub fn k() { /* changed */ }\n" })).not.toBe(base);
    expect(hashOf({ "scripts/check/ci/kernels-inputs.mjs": "// v2\n" })).not.toBe(base);
    expect(hashOf({}, { ...baseOpts, package: "cuda-sm7-linux" })).not.toBe(base);
    expect(hashOf({}, { ...baseOpts, runner: "ubuntu-24.04" })).not.toBe(base);
    expect(hashOf({}, { ...baseOpts, toolchain: "metal:xcode27" })).not.toBe(base);
    expect(hashOf({ "src/index.ts": "export const x = 2;\n", "native/README.md": "docs\n" })).toBe(base);
  });

  it("includes package, runner, toolchain, and engine inputs on this repository", { timeout: 30_000 }, () => {
    const blobs = trackedBlobs(ROOT);
    const entries = kernelsInputs(ROOT, baseOpts, blobs);
    expect(entries).toContain("metal kernels#package");
    expect(entries).toContain("macos-15 kernels#runner");
    expect(entries).toContain("metal:xcode26 kernels#toolchain");
    expect(entries.some((line) => line.endsWith(" native/Cargo.toml"))).toBe(true);
    expect(kernelsHash(ROOT, baseOpts, blobs)).toMatch(/^[0-9a-f]{64}$/u);
  });
});
