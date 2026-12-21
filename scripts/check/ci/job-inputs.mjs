#!/usr/bin/env node
// A cryptographic hash of everything a CI Rust job reads, so a job whose inputs match a trusted earlier run
// (scripts/check/ci/trusted-artifact.mjs) that already passed skips its work (.github/actions/checked-marker).
//
// Every entry is either a committed git blob id (`git ls-files --stage`: identical across Linux, macOS and Windows),
// an `absent` sentinel (so deleting a referenced file still changes the hash), a synthetic config slice
// (`package.json#scripts.check:native`), or the stripped YAML block(s) of the job itself in `.github/workflows/ci.yml`
// (so any change to the job's runner, env, flags, filters or steps invalidates older markers, while editing an
// unrelated job or comment does not).
//
//   node scripts/check/ci/job-inputs.mjs <job>              the sha256 hex digest on stdout
//   node scripts/check/ci/job-inputs.mjs <job> --list       the sorted entries it hashes, one per line
//   node scripts/check/ci/job-inputs.mjs <job> --scope ARG  marker name helper (with --marker [--variant V])
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, posix, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { LIST as RUSTFMT_LIST, listedFiles } from "../check-rustfmt.mjs";
import { engineSources, unreadDoc } from "./engine-inputs.mjs";
import { moduleFiles } from "./rust-selection.mjs";

const WORKFLOW = ".github/workflows/ci.yml";

/** Files every checked Rust job depends on, including the hashing and marker machinery itself. */
export const COMMON_FILES = [
  "Cargo.lock",
  "Cargo.toml",
  "rust-toolchain.toml",
  ".gitattributes",
  "scripts/check/check-rustfmt.mjs",
  "scripts/check/ci/download-artifact.mjs",
  "scripts/check/ci/job-inputs.mjs",
  "scripts/check/ci/engine-inputs.mjs",
  "scripts/check/ci/rust-selection.mjs",
  "scripts/check/ci/trusted-artifact.mjs",
  ".github/actions/checked-marker/action.yml",
];

/** Config files that change rustfmt or clippy behaviour anywhere in the workspace. */
const LINT_CONFIG_NAMES = new Set(["rustfmt.toml", ".rustfmt.toml", "clippy.toml", ".clippy.toml"]);
const CLIPPY_CONFIG_NAMES = new Set(["clippy.toml", ".clippy.toml"]);

/** Literal `include_str!`/`include_bytes!` embeds inside Rust sources. */
const EMBED = /include_(?:str|bytes)!\s*\(\s*"([^"]+)"\s*\)/gu;
/** TOML `path = "..."` / `path = '...'` dependency and patch entries. */
const PATH_KEY = /\bpath\s*=\s*(?:"([^"]+)"|'([^']+)')/gu;

/** Every tracked file's blob id, by repository-relative POSIX path. */
export function trackedBlobs(root) {
  const git = spawnSync("git", ["ls-files", "--stage", "-z"], { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 });
  if (git.status !== 0) throw new Error(`git ls-files failed: ${git.stderr}`);
  const blobs = new Map();
  for (const entry of git.stdout.split("\0")) {
    if (entry === "") continue;
    const tab = entry.indexOf("\t");
    blobs.set(entry.slice(tab + 1), entry.slice(0, tab).split(" ")[1]);
  }
  return blobs;
}

/** Strips `#` comments outside quoted strings on each line of TOML text. */
function stripTomlComments(text) {
  return text
    .split(/\r?\n/u)
    .map((line) => {
      let quote = null;
      for (let i = 0; i < line.length; i++) {
        const ch = line[i];
        if (quote === null) {
          if (ch === "#") return line.slice(0, i);
          if (ch === '"' || ch === "'") quote = ch;
        } else if (ch === "\\" && quote === '"') i++;
        else if (ch === quote) quote = null;
      }
      return line;
    })
    .join("\n");
}

/** Extracts `[workspace]` `members` strings from root `Cargo.toml`, expanding any `*` globs against `blobs`. */
export function workspaceMembers(root, blobs) {
  const lines = stripTomlComments(readFileSync(`${root}/Cargo.toml`, "utf8")).split("\n");
  const sectionLines = [];
  let inWorkspace = false;
  for (const line of lines) {
    if (/^\s*\[workspace\]\s*$/u.test(line)) {
      inWorkspace = true;
      continue;
    }
    if (inWorkspace) {
      if (/^\s*\[/u.test(line)) break;
      sectionLines.push(line);
    }
  }
  if (!inWorkspace) return [];
  const membersMatch = /\bmembers\s*=\s*\[([\s\S]*?)\]/u.exec(sectionLines.join("\n"));
  if (membersMatch === null) throw new Error("Cargo.toml has [workspace] without a members list");
  const dirs = new Set();
  for (const [, basic, literal] of membersMatch[1].matchAll(/"([^"]+)"|'([^']+)'/gu)) {
    const pattern = (basic ?? literal).replace(/\/+$/u, "");
    if (pattern.includes("*")) {
      const re = new RegExp(`^${pattern.replace(/[.+^${}()|[\]\\]/gu, "\\$&").replaceAll("*", "[^/]*")}/Cargo\\.toml$`, "u");
      for (const path of blobs.keys()) if (re.test(path)) dirs.add(`${path.slice(0, -"/Cargo.toml".length)}/`);
    } else if (blobs.has(`${pattern}/Cargo.toml`)) {
      dirs.add(`${pattern}/`);
    } else {
      throw new Error(`Cargo.toml lists workspace member ${pattern}, but ${pattern}/Cargo.toml is not tracked`);
    }
  }
  if (dirs.size === 0) throw new Error("Cargo.toml [workspace].members matched no tracked crates");
  return [...dirs].sort();
}

/** Crate directories (`dir/`) a manifest names by `path` (dependencies of every kind and patches). */
function pathCrates(root, manifest, blobs) {
  const dir = posix.dirname(manifest);
  const crates = [];
  for (const [, basic, literal] of readFileSync(`${root}/${manifest}`, "utf8").matchAll(PATH_KEY)) {
    const crate = posix.normalize(posix.join(dir, basic ?? literal)).replace(/\/+$/u, "");
    if (blobs.has(`${crate}/Cargo.toml`)) crates.push(`${crate}/`);
  }
  return crates;
}

/** Transitively collects all crate directories reachable by `path` from `seedManifests`. */
function transitiveCrates(root, seedDirs, seedManifests, blobs) {
  const dirs = new Set(seedDirs);
  const manifests = seedManifests.filter((path) => blobs.has(path));
  for (let next = manifests.pop(); next !== undefined; next = manifests.pop()) {
    for (const crate of pathCrates(root, next, blobs)) {
      if (dirs.has(crate)) continue;
      dirs.add(crate);
      manifests.push(`${crate}Cargo.toml`);
    }
  }
  return [...dirs].sort();
}

/** Every crate directory in `[workspace].members`, workspace patches, and their transitive `path` dependencies. */
export function workspaceCrateDirs(root, blobs) {
  const members = workspaceMembers(root, blobs);
  const manifests = ["Cargo.toml", ...members.map((dir) => `${dir}Cargo.toml`)];
  return transitiveCrates(root, members, manifests, blobs);
}

/** Workspace `[patch.*]` crates reached by `path` from root `Cargo.toml`, transitively. */
function patchCrateDirs(root, blobs) {
  return transitiveCrates(root, [], ["Cargo.toml"], blobs);
}

/** Tracked files literally embedded by `path` via `include_str!`/`include_bytes!`. */
function embeds(root, path, blobs) {
  if (!path.endsWith(".rs")) return [];
  const found = [];
  for (const [, target] of readFileSync(`${root}/${path}`, "utf8").matchAll(EMBED)) {
    const embedded = posix.normalize(posix.join(posix.dirname(path), target));
    if (blobs.has(embedded)) found.push(embedded);
  }
  return found;
}

/** Adds every tracked file matching `predicate` to `paths`. */
function addMatching(blobs, paths, predicate) {
  for (const path of blobs.keys()) if (predicate(path)) paths.add(path);
}

/** Adds all tracked files under `prefixes` (directories ending with `/`) to `paths`. */
function addPrefixes(blobs, paths, prefixes) {
  addMatching(blobs, paths, (path) => prefixes.some((prefix) => path.startsWith(prefix)));
}

/** Adds non-unreadDoc files under `dirs` and any files their `.rs` sources embed. */
function addCrateDirs(root, blobs, paths, dirs) {
  for (const path of blobs.keys()) {
    if (!dirs.some((dir) => path.startsWith(dir))) continue;
    if (!unreadDoc(path)) paths.add(path);
    for (const embedded of embeds(root, path, blobs)) paths.add(embedded);
  }
}

/**
 * Adds a single crate's complete closure: its directory, transitive `path` dependencies, workspace `[patch.*]`
 * crates, every file reached through `mod`/`#[path]`/`include*!` from its `.rs` sources, and literal embeds.
 */
function addCrateClosure(root, blobs, paths, crateDir) {
  const patches = patchCrateDirs(root, blobs);
  const dirs = transitiveCrates(root, [crateDir, ...patches], [`${crateDir}Cargo.toml`, ...patches.map((d) => `${d}Cargo.toml`)], blobs);
  addCrateDirs(root, blobs, paths, dirs);
  const modCache = new Map();
  for (const path of [...paths]) {
    if (!path.endsWith(".rs") || !path.startsWith(crateDir)) continue;
    for (const abs of moduleFiles(resolve(root, path), modCache)) {
      const rel = relative(root, abs).split(sep).join("/");
      if (blobs.has(rel)) {
        paths.add(rel);
        for (const embedded of embeds(root, rel, blobs)) paths.add(embedded);
      }
    }
  }
}

/**
 * Extracts a job's YAML block from `workflowText` (`jobs.<jobName>`), with comment-only and blank lines stripped
 * and CRLF normalized to LF. Throws when the job is missing so a renamed job never silently hashes empty.
 */
export function extractJobBlock(workflowText, jobName) {
  const lines = workflowText.replace(/\r\n/gu, "\n").split("\n");
  const startPattern = new RegExp(`^  ${jobName.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&")}:(?:\\s|$)`, "u");
  let inJobs = false;
  let collecting = false;
  const collected = [];
  for (const line of lines) {
    if (!inJobs) {
      if (/^jobs:\s*$/u.test(line)) inJobs = true;
      continue;
    }
    if (!collecting) {
      if (/^[A-Za-z0-9_-]+:/u.test(line)) break;
      if (startPattern.test(line)) {
        collecting = true;
        collected.push(line);
      }
      continue;
    }
    if (/^[A-Za-z0-9_-]+:/u.test(line) || /^  [A-Za-z0-9_-]+:/u.test(line)) break;
    collected.push(line);
  }
  const stripped = collected.filter((line) => !/^\s*(#|$)/u.test(line));
  if (stripped.length === 0) throw new Error(`No ${jobName} job in ${WORKFLOW} to hash`);
  return stripped.join("\n");
}

/** Local composite action roots (`.github/actions/<name>/`) referenced via `uses:` in `blockText`. */
export function localActionDirs(blockText) {
  const dirs = new Set();
  for (const [, dir] of blockText.matchAll(/\buses:\s*['"]?\.\/(\.github\/actions\/[A-Za-z0-9._-]+)/gu)) {
    dirs.add(`${dir}/`);
  }
  return [...dirs].sort();
}

/** Synthetic hash entries and referenced local action dirs for one or more job blocks in `.github/workflows/ci.yml`. */
function jobBlockInfo(root, jobNames) {
  const workflowText = readFileSync(`${root}/${WORKFLOW}`, "utf8");
  const actionDirs = new Set();
  const entries = jobNames.map((name) => {
    const block = extractJobBlock(workflowText, name);
    for (const dir of localActionDirs(block)) actionDirs.add(dir);
    const digest = createHash("sha256").update(block).digest("hex");
    return `${digest} ${WORKFLOW}#${name}`;
  });
  return { entries, actionDirs: [...actionDirs].sort() };
}

/** Shared base set of paths for any job: COMMON_FILES (when tracked) and `.cargo/`. */
function basePaths(blobs) {
  const paths = new Set(COMMON_FILES.filter((path) => blobs.has(path)));
  addPrefixes(blobs, paths, [".cargo/"]);
  return paths;
}

/** Formats tracked `paths` (sorted) and optional `extra` synthetic entries into hash input lines. */
function formatEntries(blobs, paths, extra = []) {
  return [
    ...[...paths].sort().map((path) => `${blobs.get(path) ?? "absent"} ${path}`),
    ...extra,
  ];
}

/** Job definitions: each returns `{ jobs: string[], collect(root, blobs) -> { paths, extra } }`. */
export const JOBS = {
  "rust-wasm": {
    jobs: ["rust-wasm"],
    collect(root, blobs) {
      const paths = basePaths(blobs);
      for (const path of engineSources(root, blobs).paths) paths.add(path);
      addPrefixes(blobs, paths, [".github/actions/lfs/"]);
      return { paths, extra: [] };
    },
  },
  "rust-windows": {
    jobs: ["rust-windows"],
    collect(root, blobs) {
      const paths = basePaths(blobs);
      for (const path of engineSources(root, blobs).paths) paths.add(path);
      // fixtures/: `oracle!` embeds fixtures at compile time in `#[cfg(test)]`.
      // docs/rule-syntax/lib/: `the_canonical_library_joins_with_a_slash_as_bootstrap_joins_it` reads `core.rerail` and `bootstrap.rerail`.
      addPrefixes(blobs, paths, [".github/actions/lfs/", "fixtures/", "docs/rule-syntax/lib/"]);
      return { paths, extra: [] };
    },
  },
  "rust-clippy": {
    jobs: ["rust-clippy"],
    collect(root, blobs) {
      const paths = basePaths(blobs);
      const dirs = workspaceCrateDirs(root, blobs);
      addCrateDirs(root, blobs, paths, [...dirs, "languages/"]);
      addPrefixes(blobs, paths, [".github/actions/lfs/", "fixtures/"]);
      addMatching(blobs, paths, (path) => LINT_CONFIG_NAMES.has(posix.basename(path)));
      paths.add("scripts/check/check-rustfmt.mjs");
      paths.add("scripts/check/check-windows-rust.mjs");
      paths.add(RUSTFMT_LIST);
      // Every file scripts/check/check-rustfmt/files.txt names (including files outside workspace crates);
      // a missing file stays in `paths` and formats as `absent <path>`, so deleting a listed file invalidates the hash.
      if (blobs.has(RUSTFMT_LIST)) {
        for (const listed of listedFiles(readFileSync(`${root}/${RUSTFMT_LIST}`, "utf8"))) paths.add(listed);
      }
      const pkg = JSON.parse(readFileSync(`${root}/package.json`, "utf8"));
      const checkNative = pkg.scripts?.["check:native"] ?? "absent";
      return { paths, extra: [`${JSON.stringify(checkNative)} package.json#scripts.check:native`] };
    },
  },
  "rust-macos": {
    jobs: ["rust-macos"],
    collect(root, blobs) {
      const paths = basePaths(blobs);
      addCrateClosure(root, blobs, paths, "native/crates/tree_watch/");
      return { paths, extra: [] };
    },
  },
  "rust-tray": {
    jobs: ["rust-tray"],
    collect(root, blobs) {
      const paths = basePaths(blobs);
      addCrateClosure(root, blobs, paths, "tray/");
      addMatching(blobs, paths, (path) => CLIPPY_CONFIG_NAMES.has(posix.basename(path)));
      return { paths, extra: [] };
    },
  },
  "rust-tests": {
    jobs: ["rust-tests-build", "rust", "rust-tests-passed"],
    collect(root, blobs) {
      const paths = basePaths(blobs);
      const dirs = workspaceCrateDirs(root, blobs);
      addCrateDirs(root, blobs, paths, dirs);
      // Runtime data roots, scripts invoked by the jobs or tests, and actions they run:
      // - fixtures/, packs/, conformance/, languages/, docs/rule-syntax/, gate/: test inputs & pack test-data locks
      // - scripts/profiling/sql-report.mjs + benchmark/sql-profile/: spawned by sql_executor::tests::profiling
      // - scripts/check/ci/{native-test-legs,path-free-builds}.mjs, scripts/s3/, .github/actions/{lfs,pack-test-data}/
      // - .config/nextest.toml: the known flakes the legs retry once
      // - src/engine/code-rule/code-rule-language-registry.generated.ts: language registry parity
      // - tmp/: git_workspace::tests::discovers_current_repository_without_a_git_process asserts no tracked tmp/ file
      addPrefixes(blobs, paths, [
        ".github/actions/lfs/",
        ".github/actions/pack-test-data/",
        "fixtures/",
        "packs/",
        "conformance/",
        "languages/",
        "docs/rule-syntax/",
        "gate/",
        "scripts/s3/",
        "benchmark/sql-profile/",
        "tmp/",
      ]);
      for (const single of [
        "src/engine/code-rule/code-rule-language-registry.generated.ts",
        ".config/nextest.toml",
        "scripts/check/ci/native-test-legs.mjs",
        "scripts/check/ci/path-free-builds.mjs",
        "scripts/profiling/sql-report.mjs",
      ]) {
        if (blobs.has(single)) paths.add(single);
      }
      // Repo-wide walks:
      // - `*.rerail` and `*.json`: walked by tape/tests.rs, rr_parser, rr_syntax, parser_tests, rr_aot, simdjson
      // - `*.rs`: scanned repo-wide by scripts/check/ci/path-free-builds.mjs
      addMatching(blobs, paths, (path) => path.endsWith(".rerail") || path.endsWith(".json") || path.endsWith(".rs"));
      return { paths, extra: [] };
    },
  },
  // Warm-build freshness marker for `rust-tests-build` on `main-warm-only` pushes (`rust` legs and `rust-tests-passed`
  // skipped): tracks only the inputs that affect compiling the workspace test binaries and sccache store, never
  // uploading under `rust-tests-checked-*` so PRs never skip Rust tests based on a warm build alone.
  "rust-tests-warm": {
    jobs: ["rust-tests-build"],
    collect(root, blobs) {
      const paths = basePaths(blobs);
      const dirs = workspaceCrateDirs(root, blobs);
      addCrateDirs(root, blobs, paths, dirs);
      // fixtures/: `oracle!` embeds fixtures at compile time in `#[cfg(test)]`.
      // languages/: read by native/build.rs.
      addPrefixes(blobs, paths, [".github/actions/lfs/", "languages/", "fixtures/"]);
      for (const single of ["scripts/check/ci/native-test-legs.mjs", "scripts/check/ci/path-free-builds.mjs"]) {
        if (blobs.has(single)) paths.add(single);
      }
      return { paths, extra: [] };
    },
  },
};

/** The sorted input entries that `jobInputsHash(root, job)` hashes for `job`. */
export function jobInputs(root, job) {
  const spec = JOBS[job];
  if (spec === undefined) throw new Error(`Unknown job ${job}; expected one of ${Object.keys(JOBS).join(", ")}`);
  const blobs = trackedBlobs(root);
  const { paths, extra } = spec.collect(root, blobs);
  const { entries, actionDirs } = jobBlockInfo(root, spec.jobs);
  addPrefixes(blobs, paths, actionDirs);
  return formatEntries(blobs, paths, [...extra, ...entries]);
}

/** The sha256 hex digest of `job`'s inputs in `root`. */
export function jobInputsHash(root, job) {
  return createHash("sha256").update(jobInputs(root, job).join("\n")).digest("hex");
}

/**
 * Canonical marker artifact names for `job` (with optional `variant`, e.g. matrix OS, and optional `scope`, e.g.
 * `rust-cargo-args`). `universal` matches any full run; `scoped` is defined only when `scope` is a strict subset
 * (non-empty and not `--workspace`), so a subset run can reuse a universal pass or an identical subset pass, and
 * uploads only its own scoped marker.
 */
export function markerNames(job, hash, { variant = "", scope = "" } = {}) {
  const prefix = variant ? `${job}-${variant}` : job;
  const universal = `${prefix}-checked-${hash}`;
  const normalizedScope = scope.trim().split(/\s+/u).filter(Boolean).join(" ");
  if (normalizedScope === "" || normalizedScope === "--workspace") {
    return { universal, scoped: undefined };
  }
  const scopeHash = createHash("sha256").update(normalizedScope).digest("hex").slice(0, 16);
  return { universal, scoped: `${universal}-s${scopeHash}` };
}

function parseCli(argv) {
  const opts = { job: undefined, list: false, marker: false, variant: "", scope: "" };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === "--list") opts.list = true;
    else if (arg === "--marker") opts.marker = true;
    else if (arg === "--variant") opts.variant = argv[++i] ?? "";
    else if (arg === "--scope") opts.scope = argv[++i] ?? "";
    else if (!arg.startsWith("--") && opts.job === undefined) opts.job = arg;
    else throw new Error(`Unknown argument: ${arg}`);
  }
  if (opts.job === undefined) throw new Error(`Usage: job-inputs.mjs <job> [--list | --marker [--variant V] [--scope S]]`);
  return opts;
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const opts = parseCli(process.argv.slice(2));
  const root = dirname(dirname(dirname(dirname(fileURLToPath(import.meta.url)))));
  if (opts.list) {
    console.log(jobInputs(root, opts.job).join("\n"));
  } else {
    const hash = jobInputsHash(root, opts.job);
    if (opts.marker) {
      const { universal, scoped } = markerNames(opts.job, hash, { variant: opts.variant, scope: opts.scope });
      console.log(JSON.stringify({ hash, universal, scoped: scoped ?? "" }));
    } else {
      console.log(hash);
    }
  }
}
