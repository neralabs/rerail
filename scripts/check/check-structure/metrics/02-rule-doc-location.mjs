// #2 Rule documents (`rerail.policy/v1` and conversation rules) outside `packs/*/{rules,candidates}`.
//
// Predicate: every tracked JSON file whose top-level `format` is `rerail.policy/v1`, or that is shaped as a
// conversation rule (lib.mjs `isRuleDoc`), sits under `packs/<id>/rules/` (shipped) or `packs/<id>/candidates/`
// (scored, never shipped).
// Exemption `engine-test-inputs`: a rule document may also be an engine or host test input under
// `fixtures/` (`fixtures/<family>/compile/…`, `fixtures/host/…`): the input of a test, never shipped (#23)
// and never a second rule set. So no directory on its path below `fixtures/` may be named `rules`,
// `candidates`, `probes` or `policies`: those names mark rule sets, which belong in a pack. A benchmark or
// test that needs a pack's rule references the pack's document rather than copying it.
// Exemption `validator-inputs`: `fixtures/packs/**` holds pack-shaped inputs to the pack validator and the
// conformance runner; the pack format puts their rule documents in `rules/` (as #1 allows their pack.json).
// Exemption `pack-test-data`: under `packs/<id>/upstream/` a rule document is pack test data (a recorded corpus, or one
// in a publish request on its way to S3), never a rule set the engine loads.
// Exemption `kept-records` (the `.rerail` workbench and the design notes, kept in git as they are:
// docs/repository-structure.md, "Kept as they are"), each path with its reason in KEPT_RECORDS below, and the JSON
// originals of the shipped packs' `.rerail` rules, `docs/rule-syntax/packs/<pack>/originals/` (lib.mjs
// `isTranslationOriginal`): the rule documents the packs shipped before, kept for the translation suite's proof.

import { finding, isRuleDoc, isTranslationOriginal, sortFindings } from "../lib.mjs";

export const id = 2;
export const title = "Rule docs outside `packs/*/{rules,candidates}`";
export const target = "0";

const RULE_SET_DIRS = ["rules", "candidates", "probes", "policies"];

/** Exemption `kept-records`: a directory (ending in `/`) or file, and why its rule documents stay where they are. */
const KEPT_RECORDS = new Map([
  ["docs/rule-syntax/packs/python-main/source/", "main's 537 Python rules as the workbench translated them: the source of each `.rerail` rule beside it, never loaded as a rule set"],
  ["docs/rule-syntax/nested-routers.json", "the source rule of the workbench's nested-routers drafts beside it (nested-routers.b1.rerail, .b2.rerail)"],
]);

function isKeptRecord(path) {
  return isTranslationOriginal(path) || [...KEPT_RECORDS.keys()].some((kept) => (kept.endsWith("/") ? path.startsWith(kept) : path === kept));
}

function isTestInput(path) {
  if (path.startsWith("fixtures/packs/")) return true;
  if (!path.startsWith("fixtures/")) return false;
  return !path.split("/").slice(1, -1).some((segment) => RULE_SET_DIRS.includes(segment));
}

export function check(repo) {
  const findings = [];
  const dirs = new Set();
  for (const path of repo.files) {
    if (!isRuleDoc(repo, path)) continue;
    if (/^packs\/[^/]+\/(rules|candidates)\//.test(path) || isTestInput(path)) continue;
    if (/^packs\/[^/]+\/upstream\//.test(path) || isKeptRecord(path)) continue;
    const message = path.startsWith("fixtures/")
      ? "rule document in a fixtures rule-set directory (rules/, candidates/, probes/, policies/): rule sets belong in packs/<id>/"
      : "rule document outside packs/<id>/rules/, packs/<id>/candidates/ and fixtures/ test inputs";
    findings.push(finding(path, message));
    dirs.add(path.slice(0, path.lastIndexOf("/")));
  }
  return { actual: `${findings.length} in ${dirs.size} dirs`, findings: sortFindings(findings) };
}
