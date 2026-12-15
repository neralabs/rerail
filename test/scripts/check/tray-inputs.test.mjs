// scripts/check/ci/tray-inputs.mjs: the files the release tray program is built from, whose SHA-256 digest keys
// `.github/actions/tray-artifact`.

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";
import { trayHash, trayInputs, traySources } from "../../../scripts/check/ci/tray-inputs.mjs";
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

const BASE = {
  "Cargo.lock": "# lock\n",
  "Cargo.toml": '[workspace]\nmembers = ["tray", "native"]\n',
  ".cargo/config.toml": "[build]\n",
  "rust-toolchain.toml": 'channel = "1.88.0"\n',
  ".gitattributes": "* text=auto\n",
  "scripts/build/release-tray.mjs": "// build tray\n",
  "scripts/release/engine/packages.mjs": "// packages\n",
  "scripts/check/ci/tray-inputs.mjs": "// hasher\n",
  "tray/Cargo.toml": '[package]\nname = "rerail-tray"\n',
  "tray/src/main.rs": 'const ICON: &[u8] = include_bytes!("../assets/icon.png");\n',
  "tray/assets/icon.png": "png",
  "tray/README.md": "# Tray\n",
  "native/src/lib.rs": "pub fn e() {}\n",
  "src/index.ts": "export const x = 1;\n",
};

function repository(files = {}) {
  const root = mkdtempSync(join(tmpdir(), "rerail-tray-inputs-"));
  roots.push(root);
  const all = { ...BASE, ...files };
  for (const [path, content] of Object.entries(all)) {
    mkdirSync(join(root, dirname(path)), { recursive: true });
    writeFileSync(join(root, path), content);
  }
  git(root, "init", "--quiet");
  git(root, "add", "--all");
  return root;
}

describe("traySources", () => {
  it("tracks tray/ and release-tray build inputs while excluding unread Markdown", () => {
    const { paths } = traySources(repository());
    expect([...paths].sort()).toEqual([
      ".cargo/config.toml",
      ".gitattributes",
      "Cargo.lock",
      "Cargo.toml",
      "rust-toolchain.toml",
      "scripts/build/release-tray.mjs",
      "scripts/check/ci/tray-inputs.mjs",
      "scripts/release/engine/packages.mjs",
      "tray/Cargo.toml",
      "tray/assets/icon.png",
      "tray/src/main.rs",
    ]);
  });

  it("includes Markdown embedded by a tray Rust source", () => {
    const { paths } = traySources(
      repository({
        "tray/src/main.rs": 'const DOC: &str = include_str!("../README.md");\n',
      }),
    );
    expect(paths.has("tray/README.md")).toBe(true);
  });

  it("covers this repository's tray crate and excludes tray/README.md", () => {
    const { paths } = traySources(ROOT);
    expect(paths.has("tray/Cargo.toml")).toBe(true);
    expect(paths.has("tray/src/main.rs")).toBe(true);
    expect(paths.has("tray/assets/icon.png")).toBe(true);
    expect(paths.has("scripts/build/release-tray.mjs")).toBe(true);
    expect(paths.has("scripts/release/engine/packages.mjs")).toBe(true);
    expect(paths.has("tray/README.md")).toBe(false);
    expect(paths.has("native/Cargo.toml")).toBe(false);
  });
});

describe("trayInputs and trayHash", () => {
  it("changes with tray sources or build config, and ignores tray/README.md, engine sources, and TypeScript", () => {
    const hashOf = (files) => trayHash(repository(files));
    const base = hashOf({});
    expect(base).toMatch(/^[0-9a-f]{64}$/u);
    expect(hashOf({ "tray/src/main.rs": "fn main() {}\n" })).not.toBe(base);
    expect(hashOf({ "tray/assets/icon.png": "png2" })).not.toBe(base);
    expect(hashOf({ "scripts/build/release-tray.mjs": "// updated\n" })).not.toBe(base);
    expect(hashOf({ "Cargo.lock": "# lock 2\n" })).not.toBe(base);
    expect(hashOf({ "scripts/check/ci/tray-inputs.mjs": "// hasher v2\n" })).not.toBe(base);
    expect(hashOf({ "tray/README.md": "# Changed docs\n", "native/src/lib.rs": "pub fn e() { 1 }\n", "src/index.ts": "export const x = 2;\n" })).toBe(base);
  });

  it("produces sorted entries and a sha256 hex digest on this repository", () => {
    const entries = trayInputs(ROOT);
    expect(entries.length).toBeGreaterThan(0);
    expect(entries.some((line) => line.endsWith(" tray/Cargo.toml"))).toBe(true);
    expect(trayHash(ROOT)).toMatch(/^[0-9a-f]{64}$/u);
  });
});
