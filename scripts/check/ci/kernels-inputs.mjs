#!/usr/bin/env node
// A hash of everything a GPU kernels package (`rerail-engine kernels ship --package`) depends on, so a CI kernels job
// whose inputs match a package an earlier run shipped downloads it instead of installing GPU compilers and compiling
// kernels again (.github/actions/kernels-artifact). Covers:
//   - everything the engine binary is built from (`engineInputs` in scripts/check/ci/engine-inputs.mjs);
//   - tracked files under `scripts/release/kernels/`, `.github/actions/kernels-artifact/action.yml`, and this script;
//   - the `kernels:` job definition block of `.github/workflows/package.yml` (covering `kernels ship` command, flags,
//     and compiler/toolchain env without busting on unrelated `package.yml` edits);
//   - the kernels package name, runner image label, and GPU compiler toolchain specification.
//
//   node scripts/check/ci/kernels-inputs.mjs --package <pkg> --runner <runner> --toolchain <spec>
//   node scripts/check/ci/kernels-inputs.mjs --package <pkg> --runner <runner> --toolchain <spec> --list
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { engineInputs, trackedBlobs } from "./engine-inputs.mjs";

const KERNELS_FILES = [
  ".github/actions/kernels-artifact/action.yml",
  "scripts/check/ci/kernels-inputs.mjs",
];
const KERNELS_DIRS = ["scripts/release/kernels/"];
const PACKAGE_WORKFLOW = ".github/workflows/package.yml";

/**
 * Slices the `kernels:` job definition block deterministically from `.github/workflows/package.yml` (from the
 * `  kernels:` line up to the next sibling job or top-level key, trimming trailing blank/comment lines).
 */
export function extractKernelsJobBlock(workflowText) {
  const lines = workflowText.replace(/\r\n/gu, "\n").split("\n");
  const start = lines.findIndex((line) => /^  kernels:\s*(?:#.*)?$/u.test(line));
  if (start === -1) return null;
  let end = lines.length;
  for (let i = start + 1; i < lines.length; i++) {
    if (/^(?:[A-Za-z0-9_-]+:|  [A-Za-z0-9_-]+:)/u.test(lines[i])) {
      end = i;
      break;
    }
  }
  while (end > start + 1 && /^\s*(?:#.*)?$/u.test(lines[end - 1])) end--;
  return lines.slice(start, end).join("\n");
}

/** Parses CLI flags for kernels-inputs.mjs. */
export function parseArgs(argv) {
  const opts = { package: "", runner: "", toolchain: "", list: false };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === "--package") opts.package = argv[++i] ?? "";
    else if (arg === "--runner") opts.runner = argv[++i] ?? "";
    else if (arg === "--toolchain") opts.toolchain = argv[++i] ?? "";
    else if (arg === "--list") opts.list = true;
    else throw new Error(`kernels-inputs: unknown argument ${arg}`);
  }
  if (!opts.package) throw new Error("kernels-inputs: --package is required");
  if (!opts.runner) throw new Error("kernels-inputs: --runner is required");
  if (!opts.toolchain) throw new Error("kernels-inputs: --toolchain is required");
  return opts;
}

/**
 * The entries the hash covers: all engine inputs, tracked kernels packaging/action/hasher files, the SHA-256 of the
 * `kernels:` job block from `.github/workflows/package.yml`, and the kernels package, runner image, and compiler
 * toolchain identifiers.
 */
export function kernelsInputs(root, { package: pkg, runner, toolchain }, blobs = trackedBlobs(root)) {
  if (!pkg) throw new Error("kernels-inputs: --package is required");
  if (!runner) throw new Error("kernels-inputs: --runner is required");
  if (!toolchain) throw new Error("kernels-inputs: --toolchain is required");
  const extraPaths = new Set(KERNELS_FILES.filter((path) => blobs.has(path)));
  for (const path of blobs.keys()) {
    if (KERNELS_DIRS.some((dir) => path.startsWith(dir))) extraPaths.add(path);
  }
  const extraEntries = [...extraPaths].sort().map((path) => `${blobs.get(path)} ${path}`);
  const workflowEntries = [];
  if (blobs.has(PACKAGE_WORKFLOW)) {
    const block = extractKernelsJobBlock(readFileSync(`${root}/${PACKAGE_WORKFLOW}`, "utf8"));
    if (block !== null) {
      const blockHash = createHash("sha256").update(block).digest("hex");
      workflowEntries.push(`${blockHash} ${PACKAGE_WORKFLOW}#kernels`);
    }
  }
  return [
    ...engineInputs(root, blobs),
    ...extraEntries,
    ...workflowEntries,
    `${pkg} kernels#package`,
    `${runner} kernels#runner`,
    `${toolchain} kernels#toolchain`,
  ];
}

/** Deterministic SHA-256 hex digest of `kernelsInputs(root, opts)`. */
export function kernelsHash(root, opts, blobs = trackedBlobs(root)) {
  return createHash("sha256").update(kernelsInputs(root, opts, blobs).join("\n")).digest("hex");
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const root = dirname(dirname(dirname(dirname(fileURLToPath(import.meta.url)))));
  const opts = parseArgs(process.argv.slice(2));
  const entries = kernelsInputs(root, opts);
  if (opts.list) console.log(entries.join("\n"));
  else console.log(createHash("sha256").update(entries.join("\n")).digest("hex"));
}
