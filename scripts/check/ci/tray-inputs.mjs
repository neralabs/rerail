#!/usr/bin/env node
// A hash of everything the release tray program (`scripts/build/release-tray.mjs`) is built from, so a CI native job
// whose tray inputs match a binary an earlier run built downloads it instead of installing Rust and compiling
// `rerail-tray` again (.github/actions/tray-artifact). The inputs, by their committed blob ids (`git ls-files --stage`):
//   - `tray/` (its manifest, Rust sources, and embedded icon assets), excluding unread Markdown (`unreadDoc`);
//   - any file a `tray/` Rust source embeds via `include_str!`/`include_bytes!`;
//   - the workspace lockfile and manifest, cargo config, pinned toolchain, checkout line ends, the tray build script,
//     the engine packages table, and this script itself.
//
//   node scripts/check/ci/tray-inputs.mjs           the hash (hex) on stdout
//   node scripts/check/ci/tray-inputs.mjs --list    the entries it hashes, one per line
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, posix, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { trackedBlobs, unreadDoc } from "./engine-inputs.mjs";

export const TRAY_ROOTS = ["tray/"];
export const TRAY_FILES = [
  "Cargo.lock",
  "Cargo.toml",
  ".cargo/config.toml",
  "rust-toolchain.toml",
  ".gitattributes",
  "scripts/build/release-tray.mjs",
  "scripts/release/engine/packages.mjs",
  "scripts/check/ci/tray-inputs.mjs",
];

const EMBED = /include_(?:str|bytes)!\s*\(\s*"([^"]+)"\s*\)/gu;

/** Tracked files `path`, a tray Rust source, embeds by a literal path. */
function embeds(root, path, blobs) {
  if (!path.endsWith(".rs")) return [];
  const found = [];
  for (const [, target] of readFileSync(`${root}/${path}`, "utf8").matchAll(EMBED)) {
    const embedded = posix.normalize(posix.join(posix.dirname(path), target));
    if (blobs.has(embedded)) found.push(embedded);
  }
  return found;
}

/** The tracked repository paths the tray program is built from. */
export function traySources(root, blobs = trackedBlobs(root)) {
  const paths = new Set(TRAY_FILES.filter((path) => blobs.has(path)));
  for (const path of blobs.keys()) {
    if (!TRAY_ROOTS.some((dir) => path.startsWith(dir))) continue;
    if (!unreadDoc(path)) paths.add(path);
    for (const embedded of embeds(root, path, blobs)) paths.add(embedded);
  }
  return { dirs: [...TRAY_ROOTS], paths };
}

/** The sorted `<blob> <path>` entries the tray hash covers. */
export function trayInputs(root, blobs = trackedBlobs(root)) {
  const { paths } = traySources(root, blobs);
  return [...paths].sort().map((path) => `${blobs.get(path)} ${path}`);
}

/** Deterministic SHA-256 hex digest of `trayInputs(root)`. */
export function trayHash(root, blobs = trackedBlobs(root)) {
  return createHash("sha256").update(trayInputs(root, blobs).join("\n")).digest("hex");
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const root = dirname(dirname(dirname(dirname(fileURLToPath(import.meta.url)))));
  const entries = trayInputs(root);
  if (process.argv.includes("--list")) console.log(entries.join("\n"));
  else console.log(createHash("sha256").update(entries.join("\n")).digest("hex"));
}
