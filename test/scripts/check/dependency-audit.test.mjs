// scripts/check/ci/dependency-audit.mjs: a pull request's audit fails on the findings its base does not have, and an
// audit that did not run is never read as no findings.
import { execFileSync, spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { describe, expect, it } from "vitest";
import { cargoFindings, newFindings, npmFindings } from "../../../scripts/check/ci/dependency-audit.mjs";
import { removeFolderSync } from "../../support/platform/remove-folder.ts";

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

// Only the two network tools are replaced. The CLI, Git revisions and lockfiles on disk are real.
const auditTools = `
import childProcess from "node:child_process";
import { readFileSync } from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { resolve } from "node:path";
const spawn = childProcess.spawnSync;
const report = (file, status = 0) => ({ status, stdout: readFileSync(new URL(file, import.meta.url), "utf8") });
childProcess.spawnSync = (command, args, options) => {
  if (command === "npm") return report("./npm-clean.json");
  if (command !== "cargo-audit") return spawn(command, args, options);
  const lock = readFileSync(resolve(options?.cwd ?? process.cwd(), args[args.indexOf("--file") + 1]), "utf8");
  if (lock.includes('name = "reported-crate"')) return report("./cargo-reported.json", 1);
  if (lock.includes('name = "base-only-crate"')) return report("./cargo-base-only.json", 1);
  return report("./cargo-clean.json");
};
syncBuiltinESMExports();
`;

function auditCheckout(run) {
  const cwd = mkdtempSync(join(tmpdir(), "rerail-dependency-audit-"));
  const git = (...args) => execFileSync("git", ["-c", "user.name=Audit test", "-c", "user.email=test@example.invalid",
    "-c", "commit.gpgsign=false", "-c", `core.hooksPath=${join(cwd, "no-hooks")}`, ...args], { cwd, encoding: "utf8" }).trim();
  const write = (file, text) => {
    mkdirSync(join(cwd, dirname(file)), { recursive: true });
    writeFileSync(join(cwd, file), text);
  };
  try {
    const script = "scripts/check/ci/dependency-audit.mjs";
    git("init", "-q");
    cpSync(new URL("../../../scripts/check/ci/", import.meta.url), join(cwd, dirname(script)), { recursive: true });
    write("audit-tools.mjs", auditTools);
    write("npm-clean.json", JSON.stringify(npmReport({})));
    write("cargo-clean.json", JSON.stringify(cargoReport()));
    write("cargo-reported.json", JSON.stringify(cargoReport(["reported-crate", "1.0.0", "RUSTSEC-2099-0001"])));
    write("cargo-base-only.json", JSON.stringify(cargoReport(["base-only-crate", "1.0.0", "RUSTSEC-2099-0002"])));
    write("package.json", "{}");
    write("package-lock.json", "{}");
    write("Cargo.lock", "version = 4\n");
    run({
      write,
      reported: (path, crate = "reported-crate") => write(path, `version = 4\n[[package]]\nname = "${crate}"\nversion = "1.0.0"\n`),
      commit: () => {
        git("add", "-A");
        git("commit", "-qm", "audit inputs");
        return git("rev-parse", "HEAD");
      },
      audit: (...refs) => spawnSync(process.execPath, ["--import", "./audit-tools.mjs", script, ...refs], { cwd, encoding: "utf8" }),
    });
  } finally {
    removeFolderSync(cwd);
  }
}

const annotations = (stdout) => (stdout.match(/^::(?:error|warning)(?:::| )[^\r\n]*/gmu) ?? []).join("\n");

describe("the dependency audit CLI", () => {
  it("fails on a reported crate in a new build lockfile but skips vendor, fixtures and untracked files", () => {
    auditCheckout(({ reported, commit, audit }) => {
      reported("fixtures-tools/new tool/Cargo.lock");
      reported("native/vendor/upstream/Cargo.lock");
      reported("fixtures/example/Cargo.lock");
      commit();
      reported("untracked/Cargo.lock");

      const result = audit();
      expect(result.status, result.stderr || result.stdout).toBe(1);
      expect(result.stdout).toMatch(/::error::[^\n]*fixtures-tools\/new tool\/Cargo\.lock[^\n]*RUSTSEC-2099-0001/u);
      expect(annotations(result.stdout)).not.toMatch(/native\/vendor\/|fixtures\/example\/|untracked\//u);
    });
  });

  it("checks a build tool under fixtures but skips an inert upstream lockfile", () => {
    auditCheckout(({ reported, write, commit, audit }) => {
      const tool = "fixtures/tools/generator";
      const lockfile = `${tool}/Cargo.lock`;
      const inert = "native/vendor/ast-grep-core-0.51.0/Cargo.lock";
      write(`${tool}/Cargo.toml`, '[package]\nname = "generator"\nversion = "0.1.0"\n[workspace]\n');
      write(`${tool}/src/main.rs`, "fn main() {}\n");
      reported(lockfile);
      reported(inert);
      commit();

      const result = audit();
      expect(result.status, result.stderr || result.stdout).toBe(1);
      expect(annotations(result.stdout)).toContain(lockfile);
      expect(annotations(result.stdout)).not.toContain(inert);
    });
  });

  it("warns without failing an unrelated pull request when the tool lockfile has the same report at base", () => {
    auditCheckout(({ reported, write, commit, audit }) => {
      reported("tools/local/Cargo.lock");
      const base = commit();
      write("README.md", "An unrelated edit\n");
      commit();

      const result = audit(base);
      expect(result.status, result.stderr || result.stdout).toBe(0);
      expect(result.stdout).toMatch(/::warning::[^\n]*tools\/local\/Cargo\.lock[^\n]*RUSTSEC-2099-0001/u);
    });
  });

  it("fails for a report added to an existing build lockfile, not for a report only at base", () => {
    auditCheckout(({ reported, commit, audit }) => {
      const lockfile = "tools/local/Cargo.lock";
      reported(lockfile, "base-only-crate");
      const base = commit();
      reported(lockfile);
      commit();

      const result = audit(base);
      expect(result.status, result.stderr || result.stdout).toBe(1);
      expect(result.stdout).toMatch(/::error::[^\n]*tools\/local\/Cargo\.lock[^\n]*RUSTSEC-2099-0001/u);
      expect(annotations(result.stdout)).not.toContain("RUSTSEC-2099-0002");
    });
  });

  it("fails when a new build lockfile adds a report already present in another lockfile", () => {
    auditCheckout(({ reported, commit, audit }) => {
      reported("tools/old/Cargo.lock");
      const base = commit();
      reported("tools/new/Cargo.lock");
      commit();

      const result = audit(base);
      expect(result.status, result.stderr || result.stdout).toBe(1);
      expect(result.stdout).toMatch(/::error::[^\n]*tools\/new\/Cargo\.lock[^\n]*RUSTSEC-2099-0001/u);
      expect(result.stdout).toMatch(/::warning::[^\n]*tools\/old\/Cargo\.lock[^\n]*RUSTSEC-2099-0001/u);
    });
  });
});
