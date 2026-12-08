// scripts/check/ci/dependency-audit.mjs: a pull request's audit fails on the findings its base does not have, and an
// audit that did not run is never read as no findings.
import { execFileSync, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { cargoFindings, newFindings, npmFindings } from "../../../scripts/check/ci/dependency-audit.mjs";
import { linkFolder } from "../../support/platform/links.ts";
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

// Redirect the two audit commands to a real child process. Windows cannot start a script by bare name without a shell.
const auditToolPreload = `
import childProcess from "node:child_process";
import { syncBuiltinESMExports } from "node:module";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
const fixture = fileURLToPath(new URL("./audit-tool.mjs", import.meta.url));
const tools = new Set(["npm", "cargo-audit"]);
const redirect = (run) => (command, ...params) => {
  if (!tools.has(command)) return run(command, ...params);
  const [args, ...options] = params;
  return run(process.execPath, [fixture, command, ...args], ...options);
};
for (const method of ["spawn", "spawnSync", "execFile", "execFileSync"]) {
  const run = childProcess[method];
  childProcess[method] = redirect(run);
  if (run[promisify.custom]) childProcess[method][promisify.custom] = redirect(run[promisify.custom]);
}
syncBuiltinESMExports();
`;

const auditTool = `
import { appendFileSync, readFileSync } from "node:fs";
const [tool, ...args] = process.argv.slice(2);
if (!args.includes("audit")) {
  process.stderr.write("Expected the audit subcommand\\n");
  process.exit(2);
}

function lockfile(args) {
  const split = args.indexOf("--file");
  if (split !== -1) return args[split + 1];
  const prefix = "--file=";
  return args.find(arg => arg.startsWith(prefix))?.slice(prefix.length) ?? "Cargo.lock";
}

if (tool === "cargo-audit") {
  appendFileSync(new URL("cargo-fetch.log", import.meta.url), args.includes("--no-fetch") ? "no-fetch\\n" : "fetch\\n");
}
const found = tool === "cargo-audit" && readFileSync(lockfile(args), "utf8").includes('name = "reported-crate"');
const report = tool === "npm" ? "npm-clean.json" : found ? "cargo-reported.json" : "cargo-clean.json";
process.stdout.write(args.includes("--json") ? readFileSync(new URL(report, import.meta.url), "utf8") : "Audit summary\\n");
process.exitCode = Number(found);
`;

function auditCheckout(run) {
  const cwd = mkdtempSync(join(tmpdir(), "rerail-dependency-audit-"));
  const git = (...args) => execFileSync("git", ["-c", "user.name=Audit test", "-c", "user.email=test@example.invalid",
    "-c", "commit.gpgsign=false", "-c", `core.hooksPath=${join(cwd, "no-hooks")}`, ...args], { cwd, encoding: "utf8" }).trim();
  const inputs = new Set();
  const write = (file, text) => {
    mkdirSync(join(cwd, dirname(file)), { recursive: true });
    writeFileSync(join(cwd, file), text);
    inputs.add(file);
  };
  try {
    const script = "scripts/check/ci/dependency-audit.mjs";
    git("init", "-q");
    // Keep relative helpers reachable without copying scripts into every checkout.
    linkFolder(fileURLToPath(new URL("../../../scripts/", import.meta.url)), join(cwd, "scripts"));
    write("audit-tool-preload.mjs", auditToolPreload);
    write("audit-tool.mjs", auditTool);
    write("npm-clean.json", JSON.stringify(npmReport({})));
    write("cargo-clean.json", JSON.stringify(cargoReport()));
    write("cargo-reported.json", JSON.stringify(cargoReport(["reported-crate", "1.0.0", "RUSTSEC-2099-0001"])));
    write("package.json", "{}");
    write("package-lock.json", "{}");
    write("Cargo.lock", "version = 4\n");
    run({
      write,
      reported: (path) => write(path, 'version = 4\n[[package]]\nname = "reported-crate"\nversion = "1.0.0"\n'),
      commit: () => {
        git("add", "-f", "--", ...inputs);
        git("commit", "-qm", "audit inputs");
        return git("rev-parse", "HEAD");
      },
      remove: (file) => {
        git("rm", "--", file);
        inputs.delete(file);
      },
      audit: (...refs) => {
        const fetchLog = join(cwd, "cargo-fetch.log");
        writeFileSync(fetchLog, "");
        // Let the CLI and its helpers resolve their own paths inside this checkout.
        const result = spawnSync(process.execPath, [
          "--preserve-symlinks", "--preserve-symlinks-main", "--import", "./audit-tool-preload.mjs", script, ...refs,
        ], { cwd, encoding: "utf8" });
        const cargoFetches = readFileSync(fetchLog, "utf8").split("\n").filter(Boolean);
        return { ...result, cargoFetches };
      },
    });
  } finally {
    removeFolderSync(cwd);
  }
}

function annotationMatches(match, severity, file) {
  const [, level, props = "", message] = match;
  const messagePath = new RegExp(`(?:^|[\\s"])${RegExp.escape(file)}(?=[:\\s"]|$)`, "u");
  const hasFile = props.split(",").includes(`file=${file}`) || messagePath.test(message);
  return level === severity && hasFile && /\bRUSTSEC-2099-0001\b/u.test(message);
}

function expectAudit(result, status, ...expected) {
  expect(result.status, result.stderr || result.stdout).toBe(status);
  const annotations = [...result.stdout.matchAll(/^::(error|warning)(?: ([^\r\n]*?))?::([^\r\n]*)$/gmu)];
  expect(annotations).toHaveLength(expected.length);
  for (const [severity, file] of expected) {
    expect(annotations.some(match => annotationMatches(match, severity, file)), result.stdout).toBe(true);
  }
}

describe("the dependency audit CLI", () => {
  it("fails for a report in the root lockfile", () => {
    auditCheckout(({ reported, commit, audit }) => {
      reported("Cargo.lock");
      commit();

      expectAudit(audit(), 1, ["error", "Cargo.lock"]);
    });
  });

  it("checks a new tracked build lockfile but ignores untracked files", () => {
    auditCheckout(({ reported, commit, audit }) => {
      const lockfile = "native/vendor/new tool/Cargo.lock";
      reported(lockfile);
      commit();
      reported("untracked/Cargo.lock");

      const result = audit();
      expectAudit(result, 1, ["error", lockfile]);
      expect(result.cargoFetches).toEqual(["fetch", "no-fetch"]);
    });
  });

  it("checks a build tool under fixtures but skips inert upstream lockfiles", () => {
    auditCheckout(({ reported, write, commit, audit }) => {
      const tool = "fixtures/tools/generator";
      const lockfile = `${tool}/Cargo.lock`;
      write(`${tool}/Cargo.toml`, '[package]\nname = "generator"\nversion = "0.1.0"\n[workspace]\n');
      write(`${tool}/src/main.rs`, "fn main() {}\n");
      reported(lockfile);
      reported("native/vendor/ast-grep-core-0.51.0/Cargo.lock");
      reported("native/vendor/tree-sitter-0.27.1/Cargo.lock");
      commit();

      expectAudit(audit(), 1, ["error", lockfile]);
    });
  });

  it("warns without failing an unrelated pull request when the tool lockfile has the same report at base", () => {
    auditCheckout(({ reported, write, commit, audit }) => {
      reported("tools/local/Cargo.lock");
      const base = commit();
      write("README.md", "An unrelated edit\n");
      commit();

      const result = audit(base);
      expectAudit(result, 0, ["warning", "tools/local/Cargo.lock"]);
      expect(result.cargoFetches).toEqual(["fetch", "no-fetch", "no-fetch", "no-fetch"]);
    });
  });

  it("fetches the advisory database at the base when HEAD has no Cargo lockfiles", () => {
    auditCheckout(({ remove, commit, audit }) => {
      const base = commit();
      remove("Cargo.lock");
      commit();

      const result = audit(base);
      expectAudit(result, 0);
      expect(result.cargoFetches).toEqual(["fetch"]);
    });
  });

  it("fails for a report added to an existing build lockfile", () => {
    auditCheckout(({ reported, write, commit, audit }) => {
      const lockfile = "tools/local/Cargo.lock";
      write(lockfile, "version = 4\n");
      const base = commit();
      reported(lockfile);
      commit();

      expectAudit(audit(base), 1, ["error", lockfile]);
    });
  });

  it("passes when a pull request only removes a report from an existing build lockfile", () => {
    auditCheckout(({ reported, write, commit, audit }) => {
      const lockfile = "tools/local/Cargo.lock";
      reported(lockfile);
      const base = commit();
      write(lockfile, "version = 4\n");
      commit();

      expectAudit(audit(base), 0);
    });
  });

  it("fails when a new build lockfile adds a report already present in another lockfile", () => {
    auditCheckout(({ reported, commit, audit }) => {
      reported("tools/old/Cargo.lock");
      const base = commit();
      reported("tools/new/Cargo.lock");
      commit();

      expectAudit(audit(base), 1, ["error", "tools/new/Cargo.lock"], ["warning", "tools/old/Cargo.lock"]);
    });
  });
});
