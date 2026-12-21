// scripts/check/ci/job-inputs.mjs: cryptographic input hashes for CI jobs that skip when a trusted earlier run
// already passed (.github/actions/checked-marker). Every test proves both soundness (every real input invalidates
// the hash) and precision (unrelated edits keep the hash so the job skips).

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterAll, afterEach, describe, expect, it } from "vitest";
import {
  extractJobBlock,
  JOBS,
  jobInputs,
  jobInputsHash,
  markerNames,
  trackedBlobs,
  workspaceCrateDirs,
  workspaceMembers,
} from "../../../scripts/check/ci/job-inputs.mjs";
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

const SAMPLE_WORKFLOW = `name: CI
on: [push]
jobs:
  lint:
    runs-on: ubuntu-24.04
    steps:
      - run: npm run check
  rust-clippy:
    # comment ignored
    runs-on: ubuntu-24.04
    steps:
      - uses: ./.github/actions/rust-compile-cache
      - run: npm run check:native
      - uses: ./.github/actions/rust-compile-cache/save
  rust-wasm:
    runs-on: ubuntu-24.04
    steps:
      - uses: ./.github/actions/rust-compile-cache
      - run: cargo check --target wasm32-wasip1
  rust-tests-build:
    runs-on: ubuntu-24.04
    steps:
      - uses: ./.github/actions/rust-compile-cache
      - run: node scripts/check/ci/native-test-legs.mjs build
      - uses: ./.github/actions/rust-compile-cache/save
  rust:
    runs-on: ubuntu-24.04
    steps:
      - run: node scripts/check/ci/native-test-legs.mjs run
  rust-tests-passed:
    runs-on: ubuntu-24.04
    steps:
      - run: echo ok
  rust-macos:
    runs-on: macos-15
    steps:
      - run: cargo test -p rerail-tree-watch --lib
  rust-tray:
    runs-on: ubuntu-24.04
    steps:
      - run: cargo test -p rerail-tray --locked
  rust-windows:
    runs-on: windows-2025
    steps:
      - uses: ./.github/actions/rust-compile-cache
      - run: cargo test -p rerail-engine --lib
`;

const BASE_FILES = {
  "Cargo.toml": [
    "[workspace]",
    'members = ["native", "native/crates/tree_watch", "tray"] # comment',
    "",
    "[patch.crates-io]",
    'patched = { path = "native/vendor/patched" }',
    "",
  ].join("\n"),
  "Cargo.lock": "# lock\n",
  "rust-toolchain.toml": '[toolchain]\nchannel = "1.95.0"\n',
  ".cargo/config.toml": "[env]\n",
  ".gitattributes": "* text=auto\n",
  ".github/workflows/ci.yml": SAMPLE_WORKFLOW,
  ".github/actions/checked-marker/action.yml": "name: Checked marker\n",
  ".github/actions/lfs/action.yml": "name: LFS\n",
  ".github/actions/pack-test-data/action.yml": "name: Pack test data\n",
  ".github/actions/rust-compile-cache/action.yml": "name: Rust compile cache\n",
  ".github/actions/rust-compile-cache/save/action.yml": "name: Save compile cache\n",
  "package.json": JSON.stringify({
    name: "rerail",
    version: "0.2.4",
    scripts: {
      "check:native": "node scripts/check/check-rustfmt.mjs && cargo clippy --workspace --all-targets -- -D warnings",
      build: "tsc",
    },
  }),
  "native/Cargo.toml": '[package]\nname = "rerail-engine"\n',
  "native/src/lib.rs": 'const CORE: &str = include_str!("../../docs/rule-syntax/lib/core.rerail");\n',
  "native/src/panic_boundary.rs": "pub fn boundary() {}\n",
  "native/src/tree_watch/mod.rs": "mod fsevents;\n",
  "native/src/tree_watch/fsevents.rs": "pub fn watch() {}\n",
  "native/crates/tree_watch/Cargo.toml": '[package]\nname = "rerail-tree-watch"\n',
  "native/crates/tree_watch/src/lib.rs":
    '#[path = "../../../src/panic_boundary.rs"]\npub mod panic_boundary;\n#[path = "../../../src/tree_watch/mod.rs"]\npub mod tree_watch;\n',
  "native/vendor/patched/Cargo.toml": '[package]\nname = "patched"\n',
  "native/vendor/patched/src/lib.rs": "pub fn p() {}\n",
  "tray/Cargo.toml": '[package]\nname = "rerail-tray"\n',
  "tray/README.md": "# Tray\n",
  "tray/assets/icon.png": "PNG",
  "tray/src/main.rs": 'const ICON: &[u8] = include_bytes!("../assets/icon.png");\nfn main() {}\n',
  "languages/python.json": "{}\n",
  "fixtures/python/case.py": "x = 1\n",
  "docs/rule-syntax/lib/core.rerail": ".decl doc(n:node)\n",
  "docs/rule-syntax/lib/bootstrap.rerail": ".decl boot(n:node)\n",
  "docs/README.md": "# Docs\n",
  "packs/python/rules/rule.rerail": ".decl r(n:node)\n",
  "packs/python/upstream/ruff/test-data.lock": "sha256:abc\n",
  "conformance/case.ts": "export const x = 1;\n",
  "gate/data-layer/gate.json": "{}\n",
  "gate/executor-coverage/matrix.tsv": "a\tb\n",
  "scripts/check/check-rustfmt.mjs": "// rustfmt\n",
  "scripts/check/check-rustfmt/files.txt": "native/src/lib.rs\nscripts/profiling/extra.rs\n",
  "scripts/profiling/extra.rs": "fn extra() {}\n",
  "scripts/profiling/sql-report.mjs": "// report\n",
  "benchmark/sql-profile/report.mjs": "// bench\n",
  "scripts/check/ci/native-test-legs.mjs": "// legs\n",
  "scripts/check/ci/path-free-builds.mjs": "// path-free\n",
  "scripts/s3/pack-fixtures.mjs": "// s3\n",
  "src/engine/code-rule/code-rule-language-registry.generated.ts": "export const L = [];\n",
  "src/index.ts": "export const main = 1;\n",
};

/** Builds a temporary git repository holding `BASE_FILES` overlaid with `overrides` (`null` deletes a file). */
function repository(overrides = {}) {
  const root = mkdtempSync(join(tmpdir(), "rerail-job-inputs-"));
  roots.push(root);
  const files = { ...BASE_FILES, ...overrides };
  for (const [path, content] of Object.entries(files)) {
    if (content === null) continue;
    mkdirSync(join(root, dirname(path)), { recursive: true });
    writeFileSync(join(root, path), content);
  }
  git(root, "init", "--quiet");
  git(root, "add", "--all");
  return root;
}

describe("extractJobBlock", () => {
  it("strips comments and blank lines and normalizes CRLF", () => {
    const lf = extractJobBlock(SAMPLE_WORKFLOW, "rust-clippy");
    const crlf = extractJobBlock(SAMPLE_WORKFLOW.replaceAll("\n", "\r\n"), "rust-clippy");
    expect(lf).toBe(crlf);
    expect(lf).not.toContain("# comment ignored");
    expect(lf).toContain("npm run check:native");
    expect(lf).not.toContain("rust-wasm");
  });

  it("throws when the named job does not exist", () => {
    expect(() => extractJobBlock(SAMPLE_WORKFLOW, "no-such-job")).toThrow(/No no-such-job job/);
  });
});

describe("workspaceMembers and workspaceCrateDirs", () => {
  it("parses workspace members and transitive path/patch crates", () => {
    const root = repository();
    const blobs = trackedBlobs(root);
    expect(workspaceMembers(root, blobs)).toEqual(["native/", "native/crates/tree_watch/", "tray/"]);
    expect(workspaceCrateDirs(root, blobs)).toEqual([
      "native/",
      "native/crates/tree_watch/",
      "native/vendor/patched/",
      "tray/",
    ]);
  });

  it("supports glob patterns in workspace members and throws on missing members", () => {
    const globRoot = repository({
      "Cargo.toml": '[workspace]\nmembers = ["native", "native/crates/*", "tray"]\n',
    });
    expect(workspaceMembers(globRoot, trackedBlobs(globRoot))).toEqual(["native/", "native/crates/tree_watch/", "tray/"]);

    const brokenRoot = repository({
      "Cargo.toml": '[workspace]\nmembers = ["native", "missing-crate"]\n',
    });
    expect(() => workspaceMembers(brokenRoot, trackedBlobs(brokenRoot))).toThrow(/missing-crate/);
  });
});

describe("markerNames", () => {
  const hash = "a".repeat(64);

  it("builds universal names with optional variant and leaves scoped empty for --workspace", () => {
    expect(markerNames("rust-clippy", hash)).toEqual({ universal: `rust-clippy-checked-${hash}`, scoped: undefined });
    expect(markerNames("rust-tray", hash, { variant: "macos-15" })).toEqual({
      universal: `rust-tray-macos-15-checked-${hash}`,
      scoped: undefined,
    });
    expect(markerNames("rust-tests", hash, { scope: "--workspace" })).toEqual({
      universal: `rust-tests-checked-${hash}`,
      scoped: undefined,
    });
  });

  it("derives deterministic scoped names for crate subsets", () => {
    const a = markerNames("rust-tests", hash, { scope: "-p rerail-tree-watch -p rerail-engine" });
    const b = markerNames("rust-tests", hash, { scope: "  -p  rerail-tree-watch   -p rerail-engine  " });
    const c = markerNames("rust-tests", hash, { scope: "-p rerail-tray" });
    expect(a.universal).toBe(`rust-tests-checked-${hash}`);
    expect(a.scoped).toBe(b.scoped);
    expect(a.scoped).toMatch(new RegExp(`^rust-tests-checked-${hash}-s[0-9a-f]{16}$`));
    expect(a.scoped).not.toBe(c.scoped);
  });
});

describe("per-job soundness and precision", () => {
  // Reuse one temporary git repository across cases: creating 45 repos with `git init` + `git add` per file exceeds
  // Vitest's 30 s budget on Windows under parallel shard load. Each override mutates and restores only its touched path.
  let sharedRoot;
  const shared = () => {
    if (sharedRoot === undefined) {
      sharedRoot = mkdtempSync(join(tmpdir(), "rerail-job-inputs-shared-"));
      for (const [path, content] of Object.entries(BASE_FILES)) {
        mkdirSync(join(sharedRoot, dirname(path)), { recursive: true });
        writeFileSync(join(sharedRoot, path), content);
      }
      git(sharedRoot, "init", "--quiet");
      git(sharedRoot, "add", "--all");
    }
    return sharedRoot;
  };
  afterAll(() => {
    if (sharedRoot !== undefined) removeFolderSync(sharedRoot);
  });

  const hashOf = (job, overrides) => {
    const root = shared();
    if (!overrides) return jobInputsHash(root, job);
    const entries = Object.entries(overrides);
    try {
      for (const [path, content] of entries) {
        const full = join(root, path);
        if (content === null) {
          rmSync(full, { force: true });
          git(root, "rm", "--quiet", "--ignore-unmatch", "--", path);
        } else {
          mkdirSync(dirname(full), { recursive: true });
          writeFileSync(full, content);
          git(root, "add", "--", path);
        }
      }
      return jobInputsHash(root, job);
    } finally {
      for (const [path] of entries) {
        const full = join(root, path);
        if (Object.hasOwn(BASE_FILES, path)) {
          mkdirSync(dirname(full), { recursive: true });
          writeFileSync(full, BASE_FILES[path]);
          git(root, "add", "--", path);
        } else {
          rmSync(full, { force: true });
          git(root, "rm", "--quiet", "--ignore-unmatch", "--", path);
        }
      }
    }
  };

  it("rust-clippy tracks tray/, rustfmt list + listed external files, fixtures/, check:native, and ignores unrelated edits", () => {
    const base = hashOf("rust-clippy");
    expect(hashOf("rust-clippy", { "tray/src/main.rs": "fn main() { let _ = 1; }\n" })).not.toBe(base);
    expect(hashOf("rust-clippy", { "scripts/profiling/extra.rs": "fn extra() { let _ = 1; }\n" })).not.toBe(base);
    expect(hashOf("rust-clippy", { "scripts/profiling/extra.rs": null })).not.toBe(base);
    expect(hashOf("rust-clippy", { "scripts/check/check-rustfmt.mjs": "// changed\n" })).not.toBe(base);
    expect(hashOf("rust-clippy", { "scripts/check/check-rustfmt/files.txt": "native/src/lib.rs\n" })).not.toBe(base);
    expect(hashOf("rust-clippy", { "fixtures/python/case.py": "x = 2\n" })).not.toBe(base);
    expect(hashOf("rust-clippy", { "rustfmt.toml": "max_width = 100\n" })).not.toBe(base);
    expect(
      hashOf("rust-clippy", {
        "package.json": JSON.stringify({
          name: "rerail",
          version: "0.2.4",
          scripts: { "check:native": "cargo clippy --workspace", build: "tsc" },
        }),
      }),
    ).not.toBe(base);
    expect(
      hashOf("rust-clippy", {
        ".github/workflows/ci.yml": SAMPLE_WORKFLOW.replace("npm run check:native", "npm run check:native -- --verbose"),
      }),
    ).not.toBe(base);

    // Unrelated edits do not invalidate rust-clippy.
    expect(hashOf("rust-clippy", { "src/index.ts": "export const main = 2;\n" })).toBe(base);
    expect(hashOf("rust-clippy", { "docs/README.md": "# Changed\n" })).toBe(base);
    expect(hashOf("rust-clippy", { "packs/python/rules/rule.rerail": ".decl r(n:node) // edit\n" })).toBe(base);
    expect(
      hashOf("rust-clippy", {
        "package.json": JSON.stringify({
          name: "rerail",
          version: "9.9.9",
          scripts: {
            "check:native": "node scripts/check/check-rustfmt.mjs && cargo clippy --workspace --all-targets -- -D warnings",
            build: "esbuild",
          },
        }),
      }),
    ).toBe(base);
    expect(
      hashOf("rust-clippy", {
        ".github/workflows/ci.yml": SAMPLE_WORKFLOW.replace("npm run check\n", "npm run check:all\n"),
      }),
    ).toBe(base);
  });

  it("rust-windows tracks engine crates, fixtures/ and docs/rule-syntax/lib/ (bootstrap.rerail), and ignores tray/ and packs/", () => {
    const base = hashOf("rust-windows");
    expect(hashOf("rust-windows", { "docs/rule-syntax/lib/bootstrap.rerail": ".decl boot2(n:node)\n" })).not.toBe(base);
    expect(hashOf("rust-windows", { "fixtures/python/case.py": "x = 2\n" })).not.toBe(base);
    expect(hashOf("rust-windows", { "native/src/tree_watch/fsevents.rs": "pub fn watch2() {}\n" })).not.toBe(base);
    expect(hashOf("rust-windows", { "tray/src/main.rs": "fn main() { let _ = 1; }\n" })).toBe(base);
    expect(hashOf("rust-windows", { "packs/python/rules/rule.rerail": ".decl r2(n:node)\n" })).toBe(base);
    expect(hashOf("rust-windows", { "src/index.ts": "export const main = 2;\n" })).toBe(base);
  });

  it("rust-macos tracks rerail-tree-watch and its #[path]-mounted modules, and ignores other engine files", () => {
    const base = hashOf("rust-macos");
    expect(hashOf("rust-macos", { "native/src/tree_watch/fsevents.rs": "pub fn watch2() {}\n" })).not.toBe(base);
    expect(hashOf("rust-macos", { "native/src/panic_boundary.rs": "pub fn boundary2() {}\n" })).not.toBe(base);
    expect(hashOf("rust-macos", { "native/crates/tree_watch/Cargo.toml": '[package]\nname = "rerail-tree-watch"\nversion = "0.2.0"\n' })).not.toBe(base);
    expect(hashOf("rust-macos", { "native/vendor/patched/src/lib.rs": "pub fn p2() {}\n" })).not.toBe(base);
    expect(hashOf("rust-macos", { "native/src/lib.rs": "// unrelated engine change\n" })).toBe(base);
    expect(hashOf("rust-macos", { "tray/src/main.rs": "fn main() { let _ = 1; }\n" })).toBe(base);
    expect(hashOf("rust-macos", { "fixtures/python/case.py": "x = 2\n" })).toBe(base);
  });

  it("rust-tray tracks tray/ sources and embedded assets, ignores tray/README.md and native/src/", () => {
    const base = hashOf("rust-tray");
    expect(hashOf("rust-tray", { "tray/src/main.rs": "fn main() { let _ = 1; }\n" })).not.toBe(base);
    expect(hashOf("rust-tray", { "tray/assets/icon.png": "PNG2" })).not.toBe(base);
    expect(hashOf("rust-tray", { "clippy.toml": "msrv = \"1.95\"\n" })).not.toBe(base);
    expect(hashOf("rust-tray", { "tray/README.md": "# Updated\n" })).toBe(base);
    expect(hashOf("rust-tray", { "native/src/lib.rs": "// unrelated\n" })).toBe(base);
    expect(hashOf("rust-tray", { "fixtures/python/case.py": "x = 2\n" })).toBe(base);
  });

  it("rust-tests tracks all data roots, scripts, repo-wide .rerail/.json/.rs, tmp/, and all three workflow job blocks", () => {
    const base = hashOf("rust-tests");
    expect(hashOf("rust-tests", { "packs/python/upstream/ruff/test-data.lock": "sha256:def\n" })).not.toBe(base);
    expect(hashOf("rust-tests", { "gate/executor-coverage/matrix.tsv": "a\tc\n" })).not.toBe(base);
    expect(hashOf("rust-tests", { "scripts/profiling/sql-report.mjs": "// changed\n" })).not.toBe(base);
    expect(hashOf("rust-tests", { "benchmark/sql-profile/report.mjs": "// changed\n" })).not.toBe(base);
    expect(hashOf("rust-tests", { "scripts/check/ci/native-test-legs.mjs": "// changed\n" })).not.toBe(base);
    expect(hashOf("rust-tests", { "scripts/check/ci/path-free-builds.mjs": "// changed\n" })).not.toBe(base);
    expect(hashOf("rust-tests", { "other/any.rerail": ".decl x(n:node)\n" })).not.toBe(base);
    expect(hashOf("rust-tests", { "other/any.json": '{"a":1}\n' })).not.toBe(base);
    expect(hashOf("rust-tests", { "other/any.rs": "fn a() {}\n" })).not.toBe(base);
    expect(hashOf("rust-tests", { "tmp/accidental.txt": "bad\n" })).not.toBe(base);
    expect(
      hashOf("rust-tests", {
        ".github/workflows/ci.yml": SAMPLE_WORKFLOW.replace("native-test-legs.mjs run", "native-test-legs.mjs run --extra"),
      }),
    ).not.toBe(base);

    // Pure TS/doc edits outside data roots and unrelated CI jobs keep the rust-tests hash.
    expect(hashOf("rust-tests", { "src/index.ts": "export const main = 2;\n" })).toBe(base);
    expect(hashOf("rust-tests", { "docs/README.md": "# Changed\n" })).toBe(base);
    expect(
      hashOf("rust-tests", {
        ".github/workflows/ci.yml": SAMPLE_WORKFLOW.replace("npm run check\n", "npm run check:all\n"),
      }),
    ).toBe(base);
  });

  it("rust-tests-warm tracks workspace crates, fixtures, build scripts, and rust-tests-build only, ignoring non-Rust data and rust legs", () => {
    const base = hashOf("rust-tests-warm");
    expect(hashOf("rust-tests-warm", { "native/src/lib.rs": "pub fn changed() {}\n" })).not.toBe(base);
    expect(hashOf("rust-tests-warm", { "fixtures/python/case.py": "x = 2\n" })).not.toBe(base);
    expect(hashOf("rust-tests-warm", { "languages/python.json": '{"a":1}\n' })).not.toBe(base);
    expect(hashOf("rust-tests-warm", { "scripts/check/ci/native-test-legs.mjs": "// changed\n" })).not.toBe(base);
    expect(
      hashOf("rust-tests-warm", {
        ".github/workflows/ci.yml": SAMPLE_WORKFLOW.replace("native-test-legs.mjs build", "native-test-legs.mjs build --extra"),
      }),
    ).not.toBe(base);

    // Non-Rust edits (packs, arbitrary json/rerail, or rust leg runner steps) do not invalidate rust-tests-warm.
    expect(hashOf("rust-tests-warm", { "packs/python/rules/rule.rerail": ".decl r2(n:node)\n" })).toBe(base);
    expect(hashOf("rust-tests-warm", { "other/any.json": '{"a":1}\n' })).toBe(base);
    expect(hashOf("rust-tests-warm", { "other/any.rerail": ".decl x(n:node)\n" })).toBe(base);
    expect(hashOf("rust-tests-warm", { "src/index.ts": "export const main = 2;\n" })).toBe(base);
    expect(
      hashOf("rust-tests-warm", {
        ".github/workflows/ci.yml": SAMPLE_WORKFLOW.replace("native-test-legs.mjs run", "native-test-legs.mjs run --extra"),
      }),
    ).toBe(base);
  });

  it("tracks local actions referenced by job blocks (rust-compile-cache) and imported check-rustfmt.mjs across jobs", () => {
    for (const job of ["rust-tests", "rust-tests-warm", "rust-clippy", "rust-windows"]) {
      const base = hashOf(job);
      expect(hashOf(job, { ".github/actions/rust-compile-cache/action.yml": "name: Changed\n" })).not.toBe(base);
      expect(hashOf(job, { ".github/actions/rust-compile-cache/save/action.yml": "name: Changed save\n" })).not.toBe(base);
    }
    // Jobs that do not use rust-compile-cache ignore edits to it, while every job tracks check-rustfmt.mjs.
    expect(hashOf("rust-macos", { ".github/actions/rust-compile-cache/action.yml": "name: Changed\n" })).toBe(hashOf("rust-macos"));
    for (const job of Object.keys(JOBS)) {
      expect(hashOf(job, { "scripts/check/check-rustfmt.mjs": "// edited\n" })).not.toBe(hashOf(job));
    }
  });

  it("rust-tests detects a deleted file listed nowhere else", () => {
    const root = repository();
    const before = jobInputsHash(root, "rust-tests");
    rmSync(join(root, "gate/executor-coverage/matrix.tsv"));
    git(root, "add", "-u");
    expect(jobInputsHash(root, "rust-tests")).not.toBe(before);
  });
});

describe("on this repository", () => {
  it("computes valid hashes for every configured job with expected real inputs", { timeout: 60_000 }, () => {
    const entriesByJob = new Map();
    for (const job of Object.keys(JOBS)) {
      const entries = jobInputs(ROOT, job);
      entriesByJob.set(job, entries);
      expect(jobInputsHash(ROOT, job)).toMatch(/^[0-9a-f]{64}$/);
    }

    const listPaths = (job) => new Set(entriesByJob.get(job).map((line) => line.split(" ").at(-1)));

    const windows = listPaths("rust-windows");
    expect(windows.has("docs/rule-syntax/lib/bootstrap.rerail")).toBe(true);
    expect(windows.has("docs/rule-syntax/lib/core.rerail")).toBe(true);
    expect(windows.has(".github/actions/rust-compile-cache/action.yml")).toBe(true);
    expect(windows.has(".github/actions/rust-compile-cache/save/action.yml")).toBe(true);
    expect([...windows].some((p) => p.startsWith("fixtures/"))).toBe(true);
    expect(windows.has("tray/Cargo.toml")).toBe(false);

    const clippy = listPaths("rust-clippy");
    expect(clippy.has("tray/Cargo.toml")).toBe(true);
    expect(clippy.has("tray/assets/icon.png")).toBe(true);
    expect(clippy.has("scripts/check/check-rustfmt.mjs")).toBe(true);
    expect(clippy.has("scripts/check/check-rustfmt/files.txt")).toBe(true);
    expect(clippy.has("scripts/profiling/reachability/src/code_rule_dsl.rs")).toBe(true);
    expect(clippy.has("package.json#scripts.check:native")).toBe(true);
    expect(clippy.has(".github/actions/rust-compile-cache/action.yml")).toBe(true);
    expect(clippy.has(".github/actions/rust-compile-cache/save/action.yml")).toBe(true);

    const macos = listPaths("rust-macos");
    expect(macos.has("native/crates/tree_watch/Cargo.toml")).toBe(true);
    expect(macos.has("native/crates/tree_watch/src/tree_watch/fsevents.rs")).toBe(true);
    expect(macos.has("native/crates/tree_watch/src/panic_boundary.rs")).toBe(true);
    expect(macos.has("native/src/lib.rs")).toBe(false);

    const tray = listPaths("rust-tray");
    expect(tray.has("tray/Cargo.toml")).toBe(true);
    expect(tray.has("tray/src/main.rs")).toBe(true);
    expect(tray.has("tray/assets/icon.png")).toBe(true);
    expect(tray.has("tray/README.md")).toBe(false);
    expect(tray.has("native/src/lib.rs")).toBe(false);

    const tests = listPaths("rust-tests");
    expect(tests.has("gate/executor-coverage/matrix.tsv")).toBe(true);
    expect(tests.has("scripts/profiling/sql-report.mjs")).toBe(true);
    expect(tests.has("benchmark/sql-profile/report.mjs")).toBe(true);
    expect(tests.has("scripts/check/ci/native-test-legs.mjs")).toBe(true);
    expect(tests.has("scripts/check/ci/path-free-builds.mjs")).toBe(true);
    expect(tests.has("packs/python/upstream/ruff/test-data.lock")).toBe(true);
    expect(tests.has(".github/actions/rust-compile-cache/action.yml")).toBe(true);
    expect(tests.has(".github/actions/rust-compile-cache/save/action.yml")).toBe(true);
    expect(tests.has(".github/workflows/ci.yml#rust-tests-build")).toBe(true);
    expect(tests.has(".github/workflows/ci.yml#rust")).toBe(true);
    expect(tests.has(".github/workflows/ci.yml#rust-tests-passed")).toBe(true);

    const testsWarm = listPaths("rust-tests-warm");
    expect(testsWarm.has("scripts/check/ci/native-test-legs.mjs")).toBe(true);
    expect(testsWarm.has(".github/actions/rust-compile-cache/action.yml")).toBe(true);
    expect(testsWarm.has(".github/actions/rust-compile-cache/save/action.yml")).toBe(true);
    expect(testsWarm.has(".github/workflows/ci.yml#rust-tests-build")).toBe(true);
    expect(testsWarm.has(".github/workflows/ci.yml#rust")).toBe(false);
    expect(testsWarm.has("packs/python/upstream/ruff/test-data.lock")).toBe(false);
  });
});
