// scripts/check/ci/dependency-audit.mjs: a pull request's audit fails on the findings its base does not have, and an
// audit that did not run is never read as no findings.
// The CLI cases copy the standalone entry point into real Git checkouts and simulate only bare audit commands.
// npm always reports clean. Cargo reports one finding when the lockfile names reported-crate.
import childProcess from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, unlinkSync, writeFileSync } from "node:fs";
import { createRequire, syncBuiltinESMExports } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { describe, expect, it, vi } from "vitest";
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

const loadAudit = createRequire(import.meta.url);
const auditSource = new URL("../../../scripts/check/ci/dependency-audit.mjs", import.meta.url);

function auditTools(cargoFetches) {
  const spawnSync = childProcess.spawnSync;
  return (command, args, options) => {
    if (command === "git") return spawnSync(command, args, options);
    if (command === "npm") return { status: 0, stdout: JSON.stringify(npmReport({})) };
    if (command !== "cargo-audit") throw new Error(`Unexpected audit tool: ${command}`);
    cargoFetches.push(args.includes("--no-fetch") ? "no-fetch" : "fetch");
    const lockfile = args[args.indexOf("--file") + 1];
    const found = readFileSync(lockfile, "utf8").includes('name = "reported-crate"');
    const report = found ? cargoReport(["reported-crate", "1.0.0", "RUSTSEC-2099-0001"]) : cargoReport();
    return { status: Number(found), stdout: JSON.stringify(report) };
  };
}

function runAudit(cwd, refs) {
  const script = join(cwd, "scripts/check/ci/dependency-audit.mjs");
  mkdirSync(dirname(script), { recursive: true });
  copyFileSync(auditSource, script);
  const entry = realpathSync(script);
  const { argv, exitCode } = process;
  const cargoFetches = [];
  const run = auditTools(cargoFetches);
  const spawn = vi.spyOn(childProcess, "spawnSync").mockImplementation(run);
  const log = vi.spyOn(console, "log").mockImplementation(() => {});
  try {
    // The native loader runs the CLI guard with the path of this checkout, without starting Node again.
    syncBuiltinESMExports();
    process.argv = [process.execPath, entry, ...refs];
    process.exitCode = 0;
    expect(() => loadAudit(entry)).not.toThrow();
    return { status: process.exitCode, stdout: log.mock.calls.map(([line]) => line).join("\n"), cargoFetches };
  } finally {
    process.argv = argv;
    process.exitCode = exitCode;
    log.mockRestore();
    spawn.mockRestore();
    syncBuiltinESMExports();
  }
}

function auditCheckout(run) {
  const cwd = mkdtempSync(join(tmpdir(), "rerail-dependency-audit-"));
  const git = (...args) => childProcess.execFileSync("git", ["-c", "user.name=Audit test", "-c", "user.email=test@example.invalid",
    "-c", "commit.gpgsign=false", "-c", `core.hooksPath=${join(cwd, "no-hooks")}`, ...args], { cwd });
  const write = (file, text) => {
    mkdirSync(join(cwd, dirname(file)), { recursive: true });
    writeFileSync(join(cwd, file), text);
  };
  try {
    git("init", "-q");
    write("package.json", "{}");
    write("package-lock.json", "{}");
    write("Cargo.lock", "version = 4\n");
    run({
      write,
      reported: (path) => write(path, 'version = 4\n[[package]]\nname = "reported-crate"\nversion = "1.0.0"\n'),
      commit: () => {
        git("add", "-Af");
        git("commit", "-qm", "audit inputs");
      },
      remove: (file) => unlinkSync(join(cwd, file)),
      audit: (...refs) => runAudit(cwd, refs),
    });
  } finally {
    removeFolderSync(cwd);
  }
}

const reportText = "cargo: reported-crate 1.0.0 RUSTSEC-2099-0001 RUSTSEC-2099-0001 title";
const errorLine = (file) => `::error::"${file}": ${reportText}`;
const warningLine = (file) => `::warning::"${file}": ${reportText} (the base has it too: its fix belongs on main)`;

function expectAudit(result, status, ...expected) {
  expect(result.status, result.stdout).toBe(status);
  expect(result.stdout.split(/\r?\n/u).filter(line => line.startsWith("::"))).toEqual(expected);
}

function expectOneFetchFirst(result) {
  expect(result.cargoFetches[0]).toBe("fetch");
  expect(result.cargoFetches.filter(call => call === "fetch")).toHaveLength(1);
}

describe("the dependency audit CLI", () => {
  it("checks tracked build lockfiles without a base, except the upstream copies the root lockfile resolves", () => {
    auditCheckout(({ reported, commit, audit }) => {
      const generatorLockfile = "fixtures/tools/generator/Cargo.lock";
      const toolLockfile = "native/vendor/new tool/Cargo.lock";
      reported("Cargo.lock");
      reported(generatorLockfile);
      reported(toolLockfile);
      for (const copy of ["ast-grep-core-0.51.0", "tree-sitter-0.27.1", "cranelift-assembler-x64-meta-0.125.4", "cranelift-codegen-0.125.4", "cranelift-codegen-meta-0.125.4", "cranelift-native-0.125.4"]) {
        reported(`native/vendor/${copy}/Cargo.lock`);
      }
      commit();
      reported("untracked/Cargo.lock");

      expectAudit(audit(), 1, errorLine("Cargo.lock"), errorLine(generatorLockfile), errorLine(toolLockfile));
    });
  });

  it("warns on an inherited report and fails on the same report in two other lockfiles", () => {
    auditCheckout(({ reported, write, commit, audit }) => {
      const inherited = "tools/inherited/Cargo.lock";
      const existing = "tools/existing/Cargo.lock";
      const added = "tools/new/Cargo.lock";
      reported(inherited);
      write(existing, "version = 4\n");
      commit();
      reported(existing);
      reported(added);
      commit();

      expectAudit(audit("HEAD^"), 1, warningLine(inherited), errorLine(existing), errorLine(added));
    });
  });

  it("fetches the RustSec database once, on the first Cargo call across both revisions", () => {
    auditCheckout(({ write, commit, audit }) => {
      write("tools/local/Cargo.lock", "version = 4\n");
      commit();

      const result = audit("HEAD");
      expectAudit(result, 0);
      expectOneFetchFirst(result);
    });
  });

  it("fetches the RustSec database at the base when HEAD has no Cargo lockfiles", () => {
    auditCheckout(({ remove, commit, audit }) => {
      commit();
      remove("Cargo.lock");
      commit();

      const result = audit("HEAD^");
      expectAudit(result, 0);
      expectOneFetchFirst(result);
    });
  });
});
