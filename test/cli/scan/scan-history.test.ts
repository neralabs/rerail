import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { runAuditCommand } from "../../../src/cli/audit-cli.js";
import { runSessionEndScan } from "../../../src/cli/session-end-scan/session-end-scan.js";
import type { ScanReport } from "../../../src/cli/headless-scan.js";
import { openRerailDatabase, runRerailPolicies } from "../../../src/engine/index.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";

/** Called as a record starts waiting for the write lock. */
const lockWaits: Array<() => void> = [];
vi.mock("../../../src/engine/storage/write-lock-wait.js", async importOriginal => {
  const actual = await importOriginal<{ waitForWriteLock: (...args: unknown[]) => Promise<boolean> }>();
  return {
    ...actual,
    waitForWriteLock: (...args: unknown[]) => {
      const waiting = actual.waitForWriteLock(...args);
      for (const told of lockWaits.splice(0)) told();
      return waiting;
    },
  };
});

const roots: string[] = [];
afterEach(() => {
  lockWaits.splice(0);
  vi.unstubAllEnvs();
  for (const root of roots.splice(0)) removeFolderSync(root);
});

function git(cwd: string, ...args: string[]): string {
  return execFileSync("git", ["-c", "user.email=test@example.com", "-c", "user.name=Test", ...args], { cwd, encoding: "utf8" }).trim();
}

const CALLS = `#include "core.rerail"
.policy "calls" revision 1
.language python
.violation C(at: node) "call"
C(n) :- kind(n, "call").
`;

describe("rerail scan's history", () => {
  /** A checkout Rerail is started in, on a branch off `main` that changed `calls.py`, and its home. */
  function branch(): { root: string; databasePath: string } {
    const root = realpathSync.native(mkdtempSync(join(tmpdir(), "scan-history-")));
    roots.push(root);
    const home = join(root, ".home");
    mkdirSync(home);
    vi.stubEnv("RERAIL_HOME", home);
    vi.stubEnv("RERAIL_RR_LIB", resolve("docs/rule-syntax/lib"));
    git(root, "init", "--quiet", "--initial-branch=main");
    writeFileSync(join(root, ".gitignore"), ".home/\n");
    mkdirSync(join(root, ".rerail", "rules"), { recursive: true });
    writeFileSync(join(root, ".rerail", "rules", "calls.rerail"), CALLS);
    writeFileSync(join(root, "calls.py"), "# é\nrun()\n");
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "seed");
    git(root, "checkout", "--quiet", "-b", "feature");
    writeFileSync(join(root, "calls.py"), "# é, è\n\nrun()\n  stop(é)\n");
    const databasePath = join(home, "rerail.sqlite");
    setUpTestRepository(root, {}, databasePath);
    return { root, databasePath };
  }

  it("records a working tree's findings, each with its fingerprint and whether the merge base holds it, as the daemon's run places them", async () => {
    const { root, databasePath } = branch();
    let output = "";
    const stdout = { write: (value: string) => { output += value; return true; } };
    expect(await runAuditCommand("scan", ["--repo", root, "--json", "--no-send"], { home: join(root, ".home"), stdout })).toBe(0);
    const report = JSON.parse(output) as ScanReport;
    expect(report.violations.map(violation => [violation.start?.line, violation.introduced])).toEqual([[3, false], [4, true]]);

    const database = openRerailDatabase(databasePath);
    try {
      const rows = database.$client.prepare(`SELECT audit.origin, audit.session_id AS session, fact.rule_id AS rule, fact.violation_key AS key,
          fact.fingerprint, fact.at_merge_base AS atMergeBase
        FROM audit_violations fact JOIN audits audit USING (audit_id) ORDER BY fact.ordinal`).all();
      expect(rows).toEqual(report.violations.map(violation => ({
        origin: "scan", session: null, rule: "calls", key: expect.any(String), fingerprint: violation.fingerprint, atMergeBase: violation.introduced ? 0 : 1,
      })));
      // Decision 0793's identity: the daemon's run of the policy places each finding at the same clause, path, span and code.
      const run = await runRerailPolicies({ root, policies: [join(root, ".rerail", "rules", "calls.rerail")] });
      if (run.status !== "completed") throw new Error(JSON.stringify(run));
      const keys = run.findings.map(finding => [finding.clause, finding.path, JSON.stringify(finding.span), finding.code].join("\u001f"));
      expect((rows as { key: string }[]).map(row => row.key).sort()).toEqual(keys.sort());
    } finally {
      database.$client.close();
    }
  }, 120_000);

  // The daemon's scan at a session's end runs beside the daemon, which may hold the write lock as the scan records:
  // the lock is held from before the scan, and given back once the record waits for it.
  it("records the daemon's scan at a session's end as the working tree's state, waiting while another holds the write lock", async () => {
    const { root, databasePath } = branch();
    const holder = new Database(databasePath);
    holder.exec("BEGIN IMMEDIATE");
    const waiting = Promise.withResolvers<void>();
    lockWaits.push(() => waiting.resolve());
    const released = waiting.promise.then(() => holder.exec("COMMIT"));
    try {
      expect(await runSessionEndScan({ checkout: root, databasePath }, "test")).toBe(1);
    } finally {
      // A scan that failed before its record waited must not leave the holder waiting until the test's timeout.
      waiting.resolve();
      await released;
      holder.close();
    }
    const database = openRerailDatabase(databasePath);
    try {
      expect(database.$client.prepare(`SELECT audit.origin, audit.scope, fact.at_merge_base AS atMergeBase
        FROM audit_violations fact JOIN audits audit USING (audit_id) ORDER BY fact.ordinal`).all())
        .toEqual([{ origin: "state", scope: "touched-files", atMergeBase: 1 }, { origin: "state", scope: "touched-files", atMergeBase: 0 }]);
    } finally {
      database.$client.close();
    }
  }, 120_000);

  // With no default branch, nothing can be introduced: the daemon's scan at a session's end scans nothing.
  it("scans nothing at a session's end in a checkout with no default branch", async () => {
    const { root, databasePath } = branch();
    git(root, "branch", "--quiet", "-m", "main", "trunk");
    expect(await runSessionEndScan({ checkout: root, databasePath }, "test")).toBe(0);
    const database = openRerailDatabase(databasePath);
    try {
      expect(database.$client.prepare("SELECT count(*) FROM audits").pluck().get()).toBe(0);
    } finally {
      database.$client.close();
    }
  }, 120_000);

  // A scan of a revision reads no working tree; one of other rules than the home's could count rules a person turned off.
  it.each([
    ["a revision", ["--revision", "HEAD", "--analysis-scope", "history"]],
    ["the rules at a ref", ["--rules-ref", "main"]],
  ])("records nothing from a scan of %s", async (_, options) => {
    const { root, databasePath } = branch();
    git(root, "commit", "--quiet", "-am", "feature");
    const stdout = { write: () => true };
    expect(await runAuditCommand("scan", ["--repo", root, ...options, "--json", "--no-send"], { home: join(root, ".home"), stdout })).toBe(0);
    const database = openRerailDatabase(databasePath);
    try {
      expect(database.$client.prepare("SELECT count(*) FROM audits").pluck().get()).toBe(0);
    } finally {
      database.$client.close();
    }
  }, 120_000);
});
