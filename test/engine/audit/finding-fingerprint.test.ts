import { describe, expect, it } from "vitest";
import { distinctFingerprints, findingFingerprint, type FingerprintParts } from "../../../src/engine/audit/finding-fingerprint.js";

const parts: FingerprintParts = { ruleId: "acme:no-eval", path: "src/a.ts", clauseId: "call", code: "EVAL", matched: { text: "eval(input)" } };

describe("findingFingerprint (decision 0801)", () => {
  it("holds while whitespace changes, and changes with the rule, path, clause, code or text", () => {
    const fingerprint = findingFingerprint(parts);
    expect(fingerprint).toMatch(/^[0-9a-f]{32}$/u);
    expect(findingFingerprint({ ...parts, matched: { text: "  eval(\n\tinput)" } })).toBe(findingFingerprint({ ...parts, matched: { text: "eval( input)" } }));
    const { matched: _matched, ...textless } = parts;
    for (const changed of [
      { ...parts, ruleId: "acme:other" }, { ...parts, path: "src/b.ts" }, { ...parts, clauseId: "other" }, { ...parts, code: "OTHER" },
      { ...parts, matched: { text: "eval(other)" } }, { ...parts, matched: { digest: "eval(input)" } }, textless,
    ] satisfies FingerprintParts[]) expect(findingFingerprint(changed)).not.toBe(fingerprint);
  });

  it("gives identical findings of one scan their own fingerprint, in order", () => {
    const fingerprint = findingFingerprint(parts);
    const findings = distinctFingerprints([{ fingerprint }, { fingerprint }, { fingerprint: "other" }]);
    expect(findings[0]!.fingerprint).toBe(fingerprint);
    expect(new Set(findings.map(finding => finding.fingerprint)).size).toBe(3);
  });
});
