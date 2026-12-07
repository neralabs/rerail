// scripts/check/ci/dependency-audit.mjs: a pull request's audit fails on the findings its base does not have, and an
// audit that did not run is never read as no findings.
import { describe, expect, it } from "vitest";
import { cargoFindings, newFindings, npmFindings } from "../../../scripts/check/ci/dependency-audit.mjs";

/** `cargo-audit audit --json`'s report holding `found`, each `[crate, version, advisory]`. */
const cargoReport = (...found) => ({
  vulnerabilities: {
    found: found.length > 0,
    count: found.length,
    list: found.map(([name, version, id]) => ({ advisory: { id, title: `${id} title` }, package: { name, version } })),
  },
  warnings: { unmaintained: [{ advisory: { id: "RUSTSEC-2024-0436" }, package: { name: "paste", version: "1.0.15" } }] },
});

/** `npm audit --json`'s report holding `vulnerabilities`. */
const npmReport = (vulnerabilities) => ({ auditReportVersion: 2, vulnerabilities, metadata: {} });

describe("the dependency audit", () => {
  it("fails a pull request only on what its own lockfile brings, not on an advisory its base holds too", () => {
    const base = cargoFindings(cargoReport(["serde_json", "1.0.154", "RUSTSEC-2026-0650"]));
    const same = cargoFindings(cargoReport(["serde_json", "1.0.154", "RUSTSEC-2026-0650"]));
    const moved = cargoFindings(cargoReport(["serde_json", "1.0.155", "RUSTSEC-2026-0650"]));
    const added = cargoFindings(cargoReport(["serde_json", "1.0.154", "RUSTSEC-2026-0650"], ["curve25519-dalek", "4.1.2", "RUSTSEC-2026-0620"]));

    expect(newFindings(same, base)).toEqual([]);
    expect(newFindings(moved, base)).toEqual([]);
    expect(newFindings(added, base).map(finding => finding.key)).toEqual(["cargo curve25519-dalek RUSTSEC-2026-0620"]);
    expect(newFindings(added, []).length).toBe(2);
  });

  it("reads npm's findings as the advisories at moderate and up, on the packages they are reported against", () => {
    const findings = npmFindings(npmReport({
      minimatch: { severity: "high", via: [{ source: 1, url: "https://github.com/advisories/GHSA-1", title: "ReDoS", severity: "high" }] },
      "@scope/agent": { severity: "high", via: ["minimatch"] },
      "quiet-lib": { severity: "low", via: [{ source: 2, url: "https://github.com/advisories/GHSA-2", title: "minor", severity: "low" }] },
    }));
    expect(findings.map(finding => finding.key)).toEqual(["npm minimatch https://github.com/advisories/GHSA-1"]);
  });

  it("judges each npm advisory by its own severity, not by its package's worst one", () => {
    const findings = npmFindings(npmReport({
      tar: {
        severity: "high",
        via: [
          { source: 3, url: "https://github.com/advisories/GHSA-3", title: "path traversal", severity: "high" },
          { source: 4, url: "https://github.com/advisories/GHSA-4", title: "minor", severity: "low" },
        ],
      },
    }));
    expect(findings.map(finding => finding.key)).toEqual(["npm tar https://github.com/advisories/GHSA-3"]);
  });

  it("does not fail a pull request that only reaches a vulnerable npm package its base holds through another dependent", () => {
    const advisory = { source: 1, url: "https://github.com/advisories/GHSA-1", title: "ReDoS", severity: "high" };
    const head = npmFindings(npmReport({ minimatch: { severity: "high", via: [advisory] }, newparent: { severity: "high", via: ["minimatch"] } }));
    const base = npmFindings(npmReport({ minimatch: { severity: "high", via: [advisory] }, oldparent: { severity: "high", via: ["minimatch"] } }));
    expect(newFindings(head, base)).toEqual([]);
  });

  it("refuses a report that says the audit did not run, which would otherwise read as no findings", () => {
    expect(() => npmFindings({ error: { code: "ENOAUDIT", summary: "audit endpoint returned an error" } })).toThrow(/npm audit did not run: audit endpoint returned an error/u);
    expect(() => cargoFindings({ database: {} })).toThrow(/cargo-audit did not run/u);
  });
});
