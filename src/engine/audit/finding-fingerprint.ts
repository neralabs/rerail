/**
 * A finding's fingerprint (decision 0801, item 4): the key that recognizes one finding across scans and revisions while
 * lines above it move or its whitespace changes. It is the rule, the path, the clause, the code and a digest of the
 * matched text with whitespace runs collapsed, never its line numbers; SARIF calls it a fingerprint
 * (`partialFingerprints`). One definition serves `rerail scan` and the working-tree scans the daemon runs, so their
 * findings compare.
 */

import { createHash } from "node:crypto";

const hash = (parts: readonly string[]): string => createHash("sha256").update(parts.join("\0")).digest("hex").slice(0, 32);

/** The parts of a finding its fingerprint is made of. */
export interface FingerprintParts {
  ruleId: string;
  path: string;
  clauseId: string;
  code: string;
  /**
   * What stands for the matched text: the engine's digest of the rule, the path and the matched text (`scan_fingerprints.rs`),
   * or the text itself. Absent for a finding with no text, which the rest of its parts stand for alone.
   */
  matched?: { digest: string } | { text: string };
}

/** The fingerprint of the finding `parts` describe: 32 hex characters. */
export function findingFingerprint({ ruleId, path, clauseId, code, matched }: FingerprintParts): string {
  // A digest and a text are prefixed apart, so one match fingerprinted from each gives two fingerprints. A scan takes the
  // engine's digest for a JSON rule's finding and the text for a `.rerail` policy's, at both ends of its comparison; any
  // other code that fingerprints a finding (a daemon's own audit, say) must take the same form for the same rule.
  const text = matched === undefined ? "" : "digest" in matched ? `digest:${matched.digest}` : `text:${matched.text.replace(/\s+/gu, " ").trim()}`;
  return hash([ruleId, path, clauseId, code, text]);
}

/**
 * Gives each finding of one scan its own fingerprint: identical matches of one rule in one file share their parts, so
 * the second and later, in the order given, hash their ordinal too. A file with one copy of a match at the merge base and
 * two now has one copy at the merge base and one introduced.
 */
export function distinctFingerprints<Finding extends { fingerprint: string }>(findings: Finding[]): Finding[] {
  const seen = new Map<string, number>();
  for (const finding of findings) {
    const count = seen.get(finding.fingerprint) ?? 0;
    seen.set(finding.fingerprint, count + 1);
    if (count > 0) finding.fingerprint = hash([finding.fingerprint, String(count)]);
  }
  return findings;
}
