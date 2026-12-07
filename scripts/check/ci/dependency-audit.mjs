#!/usr/bin/env node
// ci.yml's `audit` job: known vulnerabilities in the dependencies the package ships. npm's advisories for the root
// package's production dependencies (moderate and up; development dependencies are Dependabot alerts' to report, not a
// gate), and RustSec's for the engine's crates (vulnerabilities; the unmaintained, unsound and yanked warnings are not
// findings). Both read the lockfiles alone and install nothing from them.
//
// Given a base revision (a pull request's base), it audits the base's lockfiles too, and fails only on a finding the
// base does not have: one the pull request's own lockfile change brings. A finding the base has too, an advisory
// published against what main already holds, is printed as a warning on every pull request and fails main's own run,
// where its fix belongs; it does not fail pull requests that did not cause it. A finding is a package and an advisory,
// whatever the version or the path to it: a pull request that moves a package between two versions an advisory covers,
// or reaches it through another dependent, adds nothing new.
// An audit that cannot run (the registry or the advisory database unreachable, a lockfile it cannot read) fails, base
// or head: then nothing says what is new.
//
//   node scripts/check/ci/dependency-audit.mjs            fail on every finding (a push to main, a manual run)
//   node scripts/check/ci/dependency-audit.mjs <base>     fail on the findings <base>'s lockfiles do not have
//
// The fix is `npm audit fix --omit=dev` or `cargo update -p <crate>`; both tools print the advisory with the fix.
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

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

/**
 * Every finding of the lockfiles in `dir` (package.json, package-lock.json and Cargo.lock there). Without `fetch`,
 * cargo-audit reads the advisory database an earlier audit fetched rather than fetching it again.
 */
function audit(dir, { fetch = true } = {}) {
  return [
    ...npmFindings(report("npm", ["audit", "--json", "--omit=dev", "--audit-level=moderate"], dir)),
    ...cargoFindings(report("cargo-audit", ["audit", "--json", ...(fetch ? [] : ["--no-fetch"]), "--file", join(dir, "Cargo.lock")], dir)),
  ];
}

/** The lockfiles of `revision` in a folder of their own: npm reads a lockfile with its package.json beside it. */
function checkedOut(root, revision) {
  const dir = mkdtempSync(join(tmpdir(), "rerail-audit-base-"));
  for (const file of ["package.json", "package-lock.json", "Cargo.lock"]) {
    const show = spawnSync("git", ["show", `${revision}:${file}`], { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 });
    if (show.status !== 0) throw new Error(`git show ${revision}:${file} failed: ${show.stderr.trim()}`);
    writeFileSync(join(dir, file), show.stdout);
  }
  return dir;
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const root = resolve(fileURLToPath(import.meta.url), "..", "..", "..", "..");
  const base = process.argv[2];
  const head = audit(root);
  let failing = head;
  if (base !== undefined) {
    const dir = checkedOut(root, base);
    try {
      // The base reads the advisory database head's audit just fetched: both lockfiles against the same revision of it.
      failing = newFindings(head, audit(dir, { fetch: false }));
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
