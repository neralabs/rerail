#!/usr/bin/env node
// ci.yml's `audit` job checks the root package's production npm dependencies at moderate and up. It checks Rust
// dependencies in the tracked build lockfiles below. The unmaintained, unsound and yanked Rust warnings do not fail
// this job. Neither tool installs the dependencies it checks.
//
// Given a base revision, a report in the same lockfile at both revisions is a warning. A push to main fails on it,
// as does a pull request that brings it into another lockfile. Within one lockfile, changing a dependency's version
// or reaching it through a different parent does not make the same report new.
// An audit that cannot run (the registry or the advisory database unreachable, a lockfile it cannot read) fails, base
// or head: then nothing says what is new.
//
//   node scripts/check/ci/dependency-audit.mjs            fail on every finding (a push to main, a manual run)
//   node scripts/check/ci/dependency-audit.mjs <base>     fail on the findings <base>'s lockfiles do not have
//
// The fix is `npm audit fix --omit=dev` or `cargo update -p <crate>`; both tools print the advisory with the fix.
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// Check tracked lockfiles even under fixtures/, where maintainers build generators.
// List data-only copies by exact path so a new workspace is checked without a list edit.
const CARGO_LOCK_EXEMPT = new Set([
  "native/vendor/ast-grep-core-0.51.0/Cargo.lock", // Copied from upstream; the path patch resolves through the root lockfile.
  "native/vendor/tree-sitter-0.27.1/Cargo.lock", // Copied from upstream; the path patch resolves through the root lockfile.
  "native/vendor/cranelift-assembler-x64-meta-0.125.4/Cargo.lock", // Copied from upstream; the path patch resolves through the root lockfile.
  "native/vendor/cranelift-codegen-0.125.4/Cargo.lock", // Copied from upstream; the path patch resolves through the root lockfile.
  "native/vendor/cranelift-codegen-meta-0.125.4/Cargo.lock", // Copied from upstream; the path patch resolves through the root lockfile.
  "native/vendor/cranelift-native-0.125.4/Cargo.lock", // Copied from upstream; the path patch resolves through the root lockfile.
]);
const NPM_INPUTS = ["package.json", "package-lock.json"];

/** npm's severities the audit fails on (`--audit-level=moderate`). */
const NPM_SEVERITIES = new Set(["moderate", "high", "critical"]);

/**
 * The findings of `npm audit --json` (`{ key, text }`, `key` naming the package and the advisory): each advisory at a
 * failing severity, against the package it is reported on. A package's own severity is its worst advisory's, so each
 * advisory is judged by its own. The packages npm lists as depending on a vulnerable one are paths to its advisory, not
 * findings: the vulnerable package carries the advisory itself.
 */
export function npmFindings(report) {
  if (report.error !== undefined) throw new Error(`npm audit did not run: ${report.error.summary ?? JSON.stringify(report.error)}`);
  const findings = [];
  for (const [name, entry] of Object.entries(report.vulnerabilities ?? {})) {
    for (const via of entry.via ?? []) {
      if (typeof via === "string") continue;
      const severity = via.severity ?? entry.severity;
      if (!NPM_SEVERITIES.has(severity)) continue;
      findings.push({ key: `npm ${name} ${via.url ?? via.source}`, text: `npm: ${name} (${severity}) ${via.title ?? ""} ${via.url ?? ""}`.trim() });
    }
  }
  return findings;
}

/** The findings of `cargo-audit audit --json`: each crate and advisory it is vulnerable to. */
export function cargoFindings(report) {
  if (report.vulnerabilities === undefined) throw new Error("cargo-audit did not run: its report has no vulnerabilities field");
  return (report.vulnerabilities.list ?? []).map(({ advisory, package: crate }) => ({
    key: `cargo ${crate.name} ${advisory.id}`,
    text: `cargo: ${crate.name} ${crate.version} ${advisory.id} ${advisory.title ?? ""}`.trim(),
  }));
}

/** The findings of `head` that `base` does not have, by key. */
export function newFindings(head, base) {
  const held = new Set(base.map(finding => finding.key));
  return head.filter(finding => !held.has(finding.key));
}

/** A tool's JSON report from its stdout; its exit status says only whether it found something. */
function report(command, args, cwd) {
  const run = spawnSync(command, args, { cwd, encoding: "utf8", maxBuffer: 1 << 28 });
  if (run.error !== undefined) throw new Error(`${command} did not start: ${run.error.message}`);
  try {
    return JSON.parse(run.stdout);
  } catch {
    throw new Error(`${command} ${args.join(" ")} wrote no report (exit ${run.status}): ${run.stderr.trim().slice(0, 2000)}`);
  }
}

function gitOutput(root, args) {
  const run = spawnSync("git", args, { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 });
  if (run.status !== 0) throw new Error(`git ${args.join(" ")} failed: ${run.error?.message ?? run.stderr.trim()}`);
  return run.stdout;
}

function cargoLockfiles(root, revision) {
  return gitOutput(root, ["ls-tree", "-rz", "--name-only", revision]).split("\0").filter(file =>
    (file === "Cargo.lock" || file.endsWith("/Cargo.lock"))
    && !CARGO_LOCK_EXEMPT.has(file),
  );
}

function auditCargoLockfile(dir, file, fetch) {
  const args = ["audit", "--json", ...(fetch ? [] : ["--no-fetch"]), "--file", join(dir, file)];
  return cargoFindings(report("cargo-audit", args, dir)).map(finding => ({
    key: `${file}\0${finding.key}`,
    text: `${JSON.stringify(file)}: ${finding.text}`,
  }));
}

/** Fetch the RustSec database once, then use it for the rest of head and all of base. */
function audit(dir, lockfiles, { fetch = true } = {}) {
  return [
    ...npmFindings(report("npm", ["audit", "--json", "--omit=dev", "--audit-level=moderate"], dir)),
    ...lockfiles.flatMap((file, index) => auditCargoLockfile(dir, file, fetch && index === 0)),
  ];
}

/** npm reads its lockfile with package.json beside it. Cargo reports keep their repository-relative paths. */
function copyBaseFiles(root, revision, dir, lockfiles) {
  for (const file of [...NPM_INPUTS, ...lockfiles]) {
    const content = gitOutput(root, ["show", `${revision}:${file}`]);
    const target = join(dir, file);
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, content);
  }
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const root = resolve(fileURLToPath(import.meta.url), "..", "..", "..", "..");
  const base = process.argv[2];
  const headLockfiles = cargoLockfiles(root, "HEAD");
  const head = audit(root, headLockfiles);
  console.log(`dependency audit: checked ${headLockfiles.length} Cargo.lock file(s) at HEAD`);
  let failing = head;
  if (base !== undefined) {
    const baseLockfiles = cargoLockfiles(root, base);
    const dir = mkdtempSync(join(tmpdir(), "rerail-audit-base-"));
    try {
      copyBaseFiles(root, base, dir, baseLockfiles);
      failing = newFindings(head, audit(dir, baseLockfiles, { fetch: headLockfiles.length === 0 }));
      console.log(`dependency audit: checked ${baseLockfiles.length} Cargo.lock file(s) at the base`);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
    for (const finding of head) {
      if (!failing.includes(finding)) console.log(`::warning::${finding.text} (the base has it too: its fix belongs on main)`);
    }
  }
  for (const finding of failing) console.log(`::error::${finding.text}`);
  console.log(
    failing.length === 0
      ? `dependency audit: ${head.length === 0 ? "no findings" : `${head.length} finding(s), each one the base has too`}`
      : `dependency audit: ${failing.length} finding(s)${base === undefined ? "" : ` the base (${base}) does not have`}; fix with npm audit fix --omit=dev or cargo update -p <crate>`,
  );
  if (failing.length > 0) process.exitCode = 1;
}
