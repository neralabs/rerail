// #19 Large binaries committed without LFS.
//
// Predicate: every tracked binary larger than 100 KB is stored with Git LFS, i.e. the last
// `.gitattributes` line whose pattern matches it sets `filter=lfs` (a later `-filter`, `!filter` or other
// `filter=` unsets it). A file is binary as lib.mjs's `isBinaryFile` says: a NUL byte in its first 8000
// bytes (git's own test) or a known binary extension. `.gitattributes` patterns follow gitattributes
// rules: without a `/` a pattern matches the basename at any depth; with one it is anchored to the
// directory of the `.gitattributes` file that declares it. Nested `.gitattributes` files apply below their
// directory and override the root's.
// A checkout without LFS content holds small text pointers in place of the binaries; those pass, and the
// rule still catches any binary committed outside LFS.
// Exemption `pack-data-waiting`: a binary in a tool-pack's publish request (`packs/<id>/upstream/<tool>/publish/`)
// is pack test data on its way to S3; #3 fails while any publish/ is tracked, so it cannot merge in git.
// Exemption `engine-layout`: the engine line's binaries ENGINE_LAYOUT lists by exact path, with their reasons, until
// their storage is settled with their owner in a follow-up.

import { basename, compare, dirname, finding, globToRegExp, isBinaryFile, sortFindings } from "../lib.mjs";

export const id = 19;
export const title = "Large binaries committed without LFS";
export const target = "0 (>100 KB)";

export const LIMIT_BYTES = 100 * 1024;

const PUBLISH_REQUEST = /^packs\/[^/]+\/upstream\/[^/]+\/publish\//;

/** Exemption `engine-layout`: a binary and why it is committed as it is. */
const ENGINE_LAYOUT = new Map([
  ["native/dictionaries/javascript-source.zdict", "a 110 KB zstd dictionary the tape16 lab reads (native/lab/tape16/src/v15.rs)"],
  ["native/dictionaries/javascript-tape.zdict", "a 110 KB zstd dictionary the tape16 lab reads (native/lab/tape16/src/v15.rs)"],
  ["native/dictionaries/python-source.zdict", "a 110 KB zstd dictionary the tape16 lab reads (native/lab/tape16/src/v15.rs)"],
  ["native/dictionaries/python-tape.zdict", "a 110 KB zstd dictionary the tape16 lab reads (native/lab/tape16/src/v15.rs)"],
  ["native/dictionaries/rust-source.zdict", "a 110 KB zstd dictionary the tape16 lab reads (native/lab/tape16/src/v15.rs)"],
  ["native/dictionaries/rust-tape.zdict", "a 110 KB zstd dictionary the tape16 lab reads (native/lab/tape16/src/v15.rs)"],
  ["native/dictionaries/typescript-source.zdict", "a 110 KB zstd dictionary the tape16 lab reads (native/lab/tape16/src/v15.rs)"],
  ["native/dictionaries/typescript-tape.zdict", "a 110 KB zstd dictionary the tape16 lab reads (native/lab/tape16/src/v15.rs)"],
  ["native/src/code_rule_dsl/logic/plan/golden/facts.sql.zst", "the planner tests' recorded facts (logic/plan/golden/generate.sh), zstd-compressed"],
  ["native/crates/kotlin_parser/kotlin.answers", "Bitlex grammar prover answers (decision 0414), kept as stored per .gitattributes"],
  ["native/crates/python_parser/python.answers", "Bitlex grammar prover answers (decision 0414), kept as stored per .gitattributes"],
  ["benchmark/parser-scaling-samples.jsonl.gz", "archived malformed-file scaling samples for benchmark/parser-scaling.json"],
]);

/** The `.gitattributes` rules in precedence order (root first; deeper files later, so they win). */
export function parseGitattributes(repo) {
  const files = repo.files
    .filter((path) => basename(path) === ".gitattributes")
    .sort((a, b) => a.split("/").length - b.split("/").length || compare(a, b));
  const rules = [];
  for (const file of files) {
    const base = dirname(file);
    for (const raw of repo.text(file).split("\n")) {
      const line = raw.trim();
      if (line === "" || line.startsWith("#")) continue;
      const [pattern, ...attributes] = line.split(/\s+/);
      let lfs = null;
      for (const attribute of attributes) {
        if (attribute === "filter=lfs") lfs = true;
        else if (attribute === "-filter" || attribute === "!filter" || attribute.startsWith("filter=")) lfs = false;
      }
      if (lfs === null) continue;
      const anchored = pattern.replace(/^\//, "").includes("/");
      const glob = pattern.replace(/^\//, "");
      rules.push({ base, anchored, regexp: globToRegExp(glob), lfs });
    }
  }
  return rules;
}

export function isLfs(rules, path) {
  let lfs = false;
  for (const rule of rules) {
    if (rule.base !== "" && !path.startsWith(`${rule.base}/`)) continue;
    const relative = rule.base === "" ? path : path.slice(rule.base.length + 1);
    const subject = rule.anchored ? relative : basename(relative);
    if (rule.regexp.test(subject)) lfs = rule.lfs;
  }
  return lfs;
}

export function check(repo) {
  const rules = parseGitattributes(repo);
  const findings = [];
  for (const path of repo.files) {
    const size = repo.size(path);
    if (size <= LIMIT_BYTES || PUBLISH_REQUEST.test(path) || ENGINE_LAYOUT.has(path)) continue;
    if (!isBinaryFile(repo, path)) continue;
    if (isLfs(rules, path)) continue;
    findings.push(finding(path, `${(size / 1024).toFixed(0)} KB binary not tracked by LFS in .gitattributes`));
  }
  return { actual: String(findings.length), findings: sortFindings(findings) };
}
