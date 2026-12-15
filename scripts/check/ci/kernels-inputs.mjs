#!/usr/bin/env node
// A hash of everything a GPU kernels package (`rerail-engine kernels ship --package`) depends on, so a CI kernels job
// whose inputs match a package an earlier run shipped downloads it instead of installing GPU compilers and compiling
// kernels again (.github/actions/kernels-artifact). Covers:
//   - everything the engine binary is built from (`engineInputs` in scripts/check/ci/engine-inputs.mjs);
//   - this script's own committed blob id;
//   - the kernels package name, runner image label, and GPU compiler toolchain specification.
//
//   node scripts/check/ci/kernels-inputs.mjs --package <pkg> --runner <runner> --toolchain <spec>
//   node scripts/check/ci/kernels-inputs.mjs --package <pkg> --runner <runner> --toolchain <spec> --list
import { createHash } from "node:crypto";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { engineInputs, trackedBlobs } from "./engine-inputs.mjs";

const SELF_PATH = "scripts/check/ci/kernels-inputs.mjs";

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
 * The entries the hash covers: all engine inputs, this hasher's blob id, and the kernels package, runner image, and
 * compiler toolchain identifiers.
 */
export function kernelsInputs(root, { package: pkg, runner, toolchain }, blobs = trackedBlobs(root)) {
  if (!pkg) throw new Error("kernels-inputs: --package is required");
  if (!runner) throw new Error("kernels-inputs: --runner is required");
  if (!toolchain) throw new Error("kernels-inputs: --toolchain is required");
  const selfEntry = blobs.has(SELF_PATH) ? [`${blobs.get(SELF_PATH)} ${SELF_PATH}`] : [];
  return [
    ...engineInputs(root, blobs),
    ...selfEntry,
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
