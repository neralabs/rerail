import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, cpSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Database from "better-sqlite3";
import * as fs from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("node:fs", { spy: true });
/** What every scan's router was handed to record and steer with, as the scan used them. */
const routed = vi.hoisted(() => ({ audits: [] as Array<{ origin: string | undefined; mode: string }>, steers: [] as unknown[] }));
vi.mock("../../src/engine/code-rule/checkout-code-rule-router.js", async () => {
  const original = await vi.importActual<typeof import("../../src/engine/code-rule/checkout-code-rule-router.js")>("../../src/engine/code-rule/checkout-code-rule-router.js");
  class RecordingRouter extends original.CheckoutCodeRuleRouter {
    constructor(options: ConstructorParameters<typeof original.CheckoutCodeRuleRouter>[0]) {
      const { audits, steerDelivery } = options;
      super({
        ...options,
        audits: { ...audits, start: input => { routed.audits.push({ origin: input.origin, mode: input.mode }); return audits.start(input); } },
        steerDelivery: { ...steerDelivery, requestSteer: async (...args) => { routed.steers.push(args); return steerDelivery.requestSteer(...args); } },
      });
    }
  }
  return { ...original, CheckoutCodeRuleRouter: RecordingRouter };
});
import { runAuditCommand, SCAN_VIOLATIONS_EXIT } from "../../src/cli/audit-cli.js";
import { describeScan, runHeadlessScan, staysInRulesFolder, type ScanReport } from "../../src/cli/headless-scan.js";
import { installPackDirectory, removeInstalledPacks, withOlderTokenRule } from "../support/installed-packs.js";
import { repositoryPath } from "../support/oracles.js";
import { honoursNoLazyFetch, partialCloneLacks } from "../support/partial-clone.js";
import { setUpTestRepository } from "../support/repository-rules.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";
import { withExperiments } from "../support/environment/experiments.js";

withExperiments("REMOTE_SINK");

const roots: string[] = [];
afterEach(() => {
  vi.mocked(fs.symlinkSync).mockRestore();
  for (const root of roots.splice(0)) removeFolderSync(root);
});

function git(cwd: string, ...args: string[]): string {
  return execFileSync("git", ["-c", "user.email=test@example.com", "-c", "user.name=Test", ...args], { cwd, encoding: "utf8" }).trim();
}

function needle(id: string, code: string, mode = "steer"): unknown {
  return {
    format: "rerail.policy/v1", id, revision: 1, mode, description: `Keep ${code} out of Python files.`,
    scope: { include: ["**/*.py"], exclude: [] },
    clauses: [{ id: "needle", violation: { code, anchor: "witness.span", message: `No ${code}` }, forbid: { regex: { pattern: code, source: "file.content" } } }],
  };
}

function writeRule(root: string, name: string, document: unknown): void {
  mkdirSync(join(root, ".rerail", "rules"), { recursive: true });
  writeFileSync(join(root, ".rerail", "rules", name), JSON.stringify(document));
}

/** A committed checkout on `main` with one NEEDLE rule and `a.py`, which breaks it on line 2. */
function checkout(): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-headless-scan-")));
  roots.push(root);
  git(root, "init", "--quiet", "--initial-branch=main");
  writeRule(root, "needle.json", needle("needle", "NEEDLE"));
  writeFileSync(join(root, "a.py"), "a = 1\n  x = NEEDLE\n");
  git(root, "add", "a.py", ".rerail/rules/needle.json");
  git(root, "commit", "--quiet", "-m", "seed");
  return root;
}

const scan = (repo: string, options: Partial<Parameters<typeof runHeadlessScan>[0]> = {}): Promise<ScanReport> =>
  runHeadlessScan({ repo, scope: "repository", packs: [], version: "0.0.0-test", databasePath: `${repo}-no-home.sqlite`, ...options });

/**
 * An older complexity pack in `copy` that ships `rule` alone, as a JSON rule testing a token parsed files now leave out
 * (`withOlderTokenRule`). The pack's other rules are left out: they are `.rerail` rules, which the scan reads from the
 * copy's new paths and runs over the checkout in child processes, 1 to 2 s on CI and past the 5 s limit on a busy
 * runner, while the cases that install it are about the one rule this Rerail does not run.
 */
function olderPackOnly(rule: string, copy: string): string {
  withOlderTokenRule(repositoryPath("packs", "complexity"), copy, rule);
  const manifest = join(copy, "pack.json");
  const pack = JSON.parse(readFileSync(manifest, "utf8")) as { rules: Array<{ id: string }> };
  writeFileSync(manifest, JSON.stringify({ ...pack, rules: pack.rules.filter(entry => entry.id === rule) }));
  return copy;
}

describe("headless rerail scan", () => {
  it("scans a checkout with no daemon and no set-up, reporting 1-based positions with an exclusive end", async () => {
    const root = checkout();
    const report = await scan(root);
    expect(report).toMatchObject({
      schema: "rerail.scan/1",
      tool: { name: "rerail", version: "0.0.0-test" },
      checkout: { path: root, head: git(root, "rev-parse", "HEAD"), ref: "refs/heads/main" },
      scope: "repository",
      base: null,
      paths: null,
      rulesSource: { kind: "worktree" },
      status: "completed",
      summary: { violations: 1, failures: 0 },
    });
    expect(report.repository.key).toMatch(/^clone:/u);
    // Worktree rules are listed as they are set; what a scan finds is logged, whatever the rule's mode.
    expect(report.rules).toEqual([{ ruleId: "needle", payloadHash: expect.stringMatching(/^sha256:/u), mode: "steer", source: { kind: "pack", id: "worktree", packId: "worktree" } }]);
    expect(report.violations).toEqual([{
      ruleId: "needle", payloadHash: report.rules[0]!.payloadHash, mode: "log", code: "NEEDLE", clauseId: "needle", path: "a.py",
      start: { line: 2, column: 7 }, end: { line: 2, column: 13 }, message: "No NEEDLE", fingerprint: expect.stringMatching(/^[0-9a-f]{32}$/u),
    }]);
  });

  it("runs a rule set to Steer as a scan, in Log, and steers no one: no coding agent's tool call triggered it", async () => {
    const root = checkout();
    routed.audits.length = 0;
    routed.steers.length = 0;

    const report = await scan(root);

    expect(report.rules).toEqual([expect.objectContaining({ ruleId: "needle", mode: "steer" })]);
    expect(report.violations).toEqual([expect.objectContaining({ ruleId: "needle", mode: "log", path: "a.py" })]);
    expect(routed.audits).toEqual([{ origin: "scan", mode: "log" }]);
    expect(routed.steers).toEqual([]);
    expect(describeScan(report)).not.toMatch(/steer/iu);
  });

  it("keeps a finding's fingerprint when its line moves, and gives identical matches their own", async () => {
    const root = checkout();
    const before = (await scan(root)).violations[0]!.fingerprint;
    writeFileSync(join(root, "a.py"), "# moved\n\n\nx    =    NEEDLE\ny = NEEDLE\n");
    const after = (await scan(root)).violations.map(violation => violation.fingerprint);
    expect(after[0]).toBe(before);
    expect(new Set(after).size).toBe(2);
  });

  it("runs the rules at --rules-ref, not the working tree's", async () => {
    const root = checkout();
    git(root, "checkout", "--quiet", "-b", "feature");
    // The change under review weakens the rule and adds one of its own; neither may judge it.
    writeRule(root, "needle.json", needle("needle", "NOTHING_MATCHES"));
    writeRule(root, "extra.json", needle("extra", "x"));
    git(root, "add", "a.py", ".rerail/rules/needle.json");
    git(root, "commit", "--quiet", "-m", "weaken");
    const home = realpathSync(mkdtempSync(join(tmpdir(), "rerail-headless-home-")));
    roots.push(home);
    const databasePath = join(home, "rerail.sqlite");

    const report = await scan(root, { rulesRef: "main", databasePath });
    expect(report.rulesSource).toEqual({ kind: "ref", ref: "main" });
    expect(report.rules).toEqual([expect.objectContaining({ ruleId: "needle", mode: "steer", source: { kind: "ref", id: "needle", packId: null, ref: "main" } })]);
    expect(report.violations).toEqual([expect.objectContaining({ ruleId: "needle", mode: "log", path: "a.py" })]);
  });

  it("never writes the home's database: it scans with a read-only copy of its configuration, and refuses one it would have to upgrade", async () => {
    const root = checkout();
    const home = realpathSync(mkdtempSync(join(tmpdir(), "rerail-headless-home-")));
    roots.push(home);
    const databasePath = join(home, "rerail.sqlite");
    setUpTestRepository(root, {}, databasePath);
    const digest = (): string => createHash("sha256").update(readFileSync(databasePath)).digest("hex");
    const before = digest();
    chmodSync(databasePath, 0o444);
    const report = await scan(root, { databasePath });
    expect(report.rulesSource).toEqual({ kind: "home" });
    expect(report.violations).toHaveLength(1);
    expect(digest()).toBe(before);

    // A file this build would have to upgrade first is refused, not upgraded.
    const other = realpathSync(mkdtempSync(join(tmpdir(), "rerail-headless-home-")));
    roots.push(other);
    const olderPath = join(other, "rerail.sqlite");
    setUpTestRepository(root, {}, olderPath);
    const database = new Database(olderPath);
    const step = database.prepare("SELECT id FROM schema_migrations ORDER BY rowid DESC LIMIT 1").get() as { id: string };
    database.prepare("DELETE FROM schema_migrations WHERE id = ?").run(step.id);
    database.close();
    const olderDigest = (): string => createHash("sha256").update(readFileSync(olderPath)).digest("hex");
    const pending = olderDigest();
    await expect(scan(root, { databasePath: olderPath })).rejects.toThrow(/before (?:this Rerail can read it|it can be read)/u);
    expect(olderDigest()).toBe(pending);
  });

  it("loads the rules at --rules-ref as a checkout's own: a broken file or a repeated id is left out, with why, and the rest run", async () => {
    const root = checkout();
    writeRule(root, "a-broken.json", "{ not json");
    writeRule(root, "z-again.json", needle("needle", "OTHER"));
    git(root, "add", ".rerail/rules/a-broken.json", ".rerail/rules/z-again.json");
    git(root, "commit", "--quiet", "-m", "more rules");
    const report = await scan(root, { rulesRef: "HEAD" });
    expect(report.rules.map(rule => rule.ruleId)).toEqual(["needle"]);
    expect(report.violations).toEqual([expect.objectContaining({ ruleId: "needle", code: "NEEDLE" })]);
    expect(report.failures).toEqual(expect.arrayContaining([
      expect.objectContaining({ code: "rule-left-out", path: "HEAD:.rerail/rules/a-broken.json" }),
      expect.objectContaining({ code: "rule-left-out", path: "HEAD:.rerail/rules/z-again.json", message: expect.stringContaining("rule needle is already in needle.json") }),
    ]));
    expect(report.status).toBe("completed");
  });

  it("runs a checkout's .rerail rules with no resident session: a scan makes no edits for one to check", { timeout: 120_000 }, async () => {
    const root = checkout();
    writeFileSync(join(root, ".rerail", "rules", "no-print.rerail"), [
      '.policy "scan-no-print" revision 1', '.description "Use logging, not print."', ".language python", ".mode steer",
      '.scope include "**/*.py"', '.violation P(at: node) code "P1" "no print"',
      'P(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").', "",
    ].join("\n"));
    writeFileSync(join(root, "b.py"), "print(1)\n");
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "a .rerail rule");
    // The checkout's resident session, which the scan's own module imports: no other test seam names it.
    const { CheckoutRrSession } = await vi.importActual<typeof import("../../src/engine/rr/rr-checkout-session.js")>("../../src/engine/rr/rr-checkout-session.js");
    const warm = vi.spyOn(CheckoutRrSession.prototype, "warm");
    const check = vi.spyOn(CheckoutRrSession.prototype, "check");
    try {
      const report = await scan(root, { rulesRef: "HEAD" });
      expect(report.violations).toEqual(expect.arrayContaining([expect.objectContaining({ ruleId: "scan-no-print", code: "P1", path: "b.py" })]));
      expect([...warm.mock.calls, ...check.mock.calls]).toEqual([]);
    } finally {
      warm.mockRestore();
      check.mockRestore();
    }
  });

  it("runs a .rerail rule at --rules-ref with the files it includes from beside it, as a checkout's own", { timeout: 120_000 }, async () => {
    const root = checkout();
    mkdirSync(join(root, ".rerail", "rules", "lib"), { recursive: true });
    writeFileSync(join(root, ".rerail", "rules", "lib", "calls.rerail"), '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name).\n');
    writeFileSync(join(root, ".rerail", "rules", "no-print.rerail"), [
      '.policy "ref-no-print" revision 1', '.description "Use logging, not print."', ".language python", ".mode steer",
      '.scope include "**/*.py"', '#include "lib/calls.rerail"', '.violation P(at: node) code "P1" "no print"', 'P(c) :- named_call(c, "print").', "",
    ].join("\n"));
    writeFileSync(join(root, "b.py"), "print(1)\n");
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "a .rerail rule");

    const report = await scan(root, { rulesRef: "HEAD" });

    expect(report.rules.map(rule => rule.ruleId).sort()).toEqual(["needle", "ref-no-print"]);
    expect(report.violations).toEqual(expect.arrayContaining([expect.objectContaining({ ruleId: "ref-no-print", code: "P1", path: "b.py" })]));
    expect(report.failures).toEqual([]);

    // The same content runs at the ref as in the working tree, set as it is there, at the digest the worktree reports.
    const inTree = (await scan(root)).rules.find(rule => rule.ruleId === "ref-no-print");
    expect(report.rules.find(rule => rule.ruleId === "ref-no-print")).toMatchObject({ mode: "steer", payloadHash: inTree!.payloadHash });
    expect(report.violations).toEqual(expect.arrayContaining([expect.objectContaining({ ruleId: "ref-no-print", mode: "log", path: "b.py" })]));
  });

  it.each(["x.json", "lib/x.rerail", "lib/deeper/x.rerail"])("keeps the entry %s at --rules-ref, which stays in the rules folder", name => {
    expect(staysInRulesFolder(name)).toBe(true);
  });

  // Tested by name, on every platform: a `\` is a separator and `c:` a drive only on Windows.
  it.each(["..\\x.json", "c:x.json", "lib/..\\x.rerail", "lib/c:x.rerail", "../x.json", "lib/../../x.json", "./x.json", "lib//x.rerail"])(
    "leaves out the entry %s at --rules-ref, which would leave the rules folder on some platform or is no plain path",
    name => {
      expect(staysInRulesFolder(name)).toBe(false);
    },
  );

  // Git for Windows refuses such a name in its index ("Invalid path"), so this end-to-end case runs elsewhere only.
  it.skipIf(process.platform === "win32")("writes no entry at --rules-ref whose name holds a \\ or a :, which on Windows would leave the rules folder", async () => {
    const root = checkout();
    const blob = execFileSync("git", ["hash-object", "-w", "--stdin"], { cwd: root, input: "escaped", encoding: "utf8" }).trim();
    for (const name of ["..\\..\\escaped.json", "c:escaped.json"]) git(root, "update-index", "--add", "--cacheinfo", `100644,${blob},.rerail/rules/${name}`);
    git(root, "commit", "--quiet", "-m", "names that leave the folder on Windows");

    const report = await scan(root, { rulesRef: "HEAD" });

    expect(report.rules.map(rule => rule.ruleId)).toEqual(["needle"]);
    expect(report.failures).toEqual([]);
  });

  it("leaves out a symlink entry at --rules-ref, as a checkout's loader does, on a Windows that makes no symlinks", async () => {
    const root = checkout();
    const blob = execFileSync("git", ["hash-object", "-w", "--stdin"], { cwd: root, input: "needle.json", encoding: "utf8" }).trim();
    git(root, "update-index", "--add", "--cacheinfo", `120000,${blob},.rerail/rules/link.json`);
    git(root, "commit", "--quiet", "-m", "a link");
    vi.mocked(fs.symlinkSync).mockImplementation(() => {
      throw Object.assign(new Error("EPERM: operation not permitted, symlink"), { code: "EPERM" });
    });
    const report = await scan(root, { rulesRef: "HEAD" });
    expect(report.rules.map(rule => rule.ruleId)).toEqual(["needle"]);
    expect(report.failures).toEqual(expect.arrayContaining([
      expect.objectContaining({ code: "rule-left-out", path: "HEAD:.rerail/rules/link.json", message: expect.stringContaining("not a regular file") }),
    ]));
    expect(report.status).toBe("completed");
  });

  it("refuses a --pack that is not installed rather than scanning without it", async () => {
    const root = checkout();
    await expect(scan(root, { packs: ["@neralabs/rerail-pack-nope"] })).rejects.toThrow("--pack @neralabs/rerail-pack-nope is not installed");
  });

  it("refuses a --rules-ref that is not a commit rather than scanning with no rules", async () => {
    const root = checkout();
    await expect(scan(root, { rulesRef: "mian" })).rejects.toThrow("--rules-ref mian is not a commit");
  });

  it("scans only what changed since the merge base with --base, and only the paths asked for", async () => {
    const root = checkout();
    git(root, "checkout", "--quiet", "-b", "feature");
    writeFileSync(join(root, "b.py"), "NEEDLE\n");
    git(root, "add", "b.py");
    git(root, "commit", "--quiet", "-m", "b");
    writeFileSync(join(root, "c.py"), "NEEDLE\n");
    const diff = await scan(root, { scope: "git-diff", base: "main" });
    expect(diff.base).toEqual({ ref: "main", mergeBase: git(root, "rev-parse", "main") });
    expect(diff.paths).toEqual(["b.py", "c.py"]);
    expect(diff.violations.map(violation => violation.path).sort()).toEqual(["b.py", "c.py"]);

    const listed = await scan(root, { paths: ["./b.py", "gone.py"] });
    expect(listed.paths).toEqual(["b.py"]);
    expect(listed.violations.map(violation => violation.path)).toEqual(["b.py"]);
  });

  it.skipIf(!honoursNoLazyFetch())("lists an edited rename in a partial clone without the source's blob, and fetches nothing", async () => {
    const origin = checkout();
    mkdirSync(join(origin, "old"));
    writeFileSync(join(origin, "old", "before.py"), "a = 1\nb = 2\nc = 3\nx = NEEDLE\n");
    git(origin, "add", ".");
    git(origin, "commit", "--quiet", "-m", "old");
    git(origin, "config", "uploadpack.allowFilter", "true");
    const clone = `${origin}-clone`;
    roots.push(clone);
    // Sparse: only the top level and the rules are checked out, so old/before.py's blob is never fetched.
    git(origin, "clone", "--quiet", "--filter=blob:none", "--sparse", `file://${origin}`, clone);
    git(clone, "sparse-checkout", "set", ".rerail");
    const source = git(clone, "rev-parse", "HEAD:old/before.py");
    git(clone, "update-index", "--force-remove", "old/before.py");
    writeFileSync(join(clone, "after.py"), "a = 1\nb = 2\nc = 4\nx = NEEDLE\n");
    git(clone, "add", "after.py");

    const report = await scan(clone, { scope: "git-diff" });
    expect(report.status).toBe("completed");
    expect(report.paths).toEqual(["after.py"]);
    expect(report.violations.map(violation => violation.path)).toEqual(["after.py"]);
    expect(partialCloneLacks(clone, source)).toBe(true);
  });

  it("uses the Rerail home's configuration when Rerail is set up and started in the checkout", async () => {
    const root = checkout();
    const home = realpathSync(mkdtempSync(join(tmpdir(), "rerail-headless-home-")));
    roots.push(home);
    const databasePath = join(home, "rerail.sqlite");
    setUpTestRepository(root, {}, databasePath);
    const report = await scan(root, { databasePath });
    expect(report.rulesSource).toEqual({ kind: "home" });
    expect(report.violations).toHaveLength(1);
  });

  it.each([
    ["nested in the checkout, in a folder it excludes", (root: string) => join(root, ".claude", "worktrees", "probe")],
    ["outside the checkout", (root: string) => `${root}-probe`],
  ])("uses the Rerail home's configuration in a linked worktree %s that no session has recorded", async (_placement, place) => {
    const root = checkout();
    const home = realpathSync(mkdtempSync(join(tmpdir(), "rerail-headless-home-")));
    roots.push(home);
    const databasePath = join(home, "rerail.sqlite");
    setUpTestRepository(root, {}, databasePath);
    writeFileSync(join(root, ".git", "info", "exclude"), ".claude/worktrees/\n");
    const worktree = place(root);
    roots.push(worktree);
    git(root, "worktree", "add", "--quiet", "--detach", worktree, "main");
    const report = await scan(realpathSync(worktree), { databasePath });
    expect({ status: report.status, rulesSource: report.rulesSource, failures: report.failures }).toEqual({ status: "completed", rulesSource: { kind: "home" }, failures: [] });
    expect(report.violations).toHaveLength(1);
  });

  it("names the rules on that this Rerail does not run, neither failing the scan nor counting them as run", async () => {
    const root = checkout();
    const home = realpathSync(mkdtempSync(join(tmpdir(), "rerail-headless-home-")));
    roots.push(home);
    const rule = "complexity-cyclomatic-python";
    installPackDirectory(olderPackOnly(rule, join(home, "older-pack")), "complexity");
    try {
      const databasePath = join(home, "rerail.sqlite");
      setUpTestRepository(root, { packs: ["complexity"] }, databasePath);

      const report = await scan(root, { databasePath });

      const reason = expect.stringMatching(/^This Rerail no longer runs the rule as Function complexity \S+ writes it: it tests a token that parsed files now leave out\. The pack's next version runs it again\.$/u);
      expect({ status: report.status, failures: report.failures, notRun: report.notRun }).toEqual({ status: "completed", failures: [], notRun: [{ ruleId: rule, reason }] });
      expect(report.rules.map(({ ruleId }) => ruleId)).not.toContain(rule);
      expect(describeScan(report)).toContain(`\nnot run [${rule}]: This Rerail no longer runs the rule as Function complexity `);
    } finally {
      removeInstalledPacks();
    }
  });

  it("names the rules a submodule it audits has on that this Rerail does not run", async () => {
    const root = checkout();
    const submodule = checkout();
    git(root, "-c", "protocol.file.allow=always", "submodule", "add", "--quiet", submodule, "sub");
    git(root, "commit", "--quiet", "-m", "Add the submodule");
    const home = realpathSync(mkdtempSync(join(tmpdir(), "rerail-headless-home-")));
    roots.push(home);
    const rule = "complexity-cyclomatic-python";
    installPackDirectory(olderPackOnly(rule, join(home, "older-pack")), "complexity");
    try {
      const databasePath = join(home, "rerail.sqlite");
      setUpTestRepository(root, {}, databasePath);
      setUpTestRepository(join(root, "sub"), { packs: ["complexity"] }, databasePath);

      const report = await scan(root, { databasePath, paths: ["sub/a.py"] });

      expect({ status: report.status, notRun: report.notRun.map(({ ruleId }) => ruleId) }).toEqual({ status: "completed", notRun: [rule] });
    } finally {
      removeInstalledPacks();
    }
  });

  it("uses the Rerail home's configuration in a copy of a started checkout that no session has recorded", async () => {
    const root = checkout();
    const home = realpathSync(mkdtempSync(join(tmpdir(), "rerail-headless-home-")));
    roots.push(home);
    const databasePath = join(home, "rerail.sqlite");
    setUpTestRepository(root, {}, databasePath);
    // A copy with its `.git` keeps the clone id, so the home reads it as started, but Git's registry does not list it
    // and no session recorded it. The scan records it, as a session started in it would.
    const copy = `${root}-copy`;
    roots.push(copy);
    cpSync(root, copy, { recursive: true });
    const report = await scan(copy, { databasePath });
    expect({ status: report.status, rulesSource: report.rulesSource, failures: report.failures }).toEqual({ status: "completed", rulesSource: { kind: "home" }, failures: [] });
    expect(report.violations).toHaveLength(1);
  });

  describe("run by a coding agent", () => {
    afterEach(() => { vi.unstubAllEnvs(); });

    /** A started checkout set up in a home of its own: the checkout, and the home's database. */
    function startedInHome(): { root: string; databasePath: string } {
      const root = checkout();
      const home = realpathSync(mkdtempSync(join(tmpdir(), "rerail-headless-home-")));
      roots.push(home);
      const databasePath = join(home, "rerail.sqlite");
      setUpTestRepository(root, {}, databasePath);
      return { root, databasePath };
    }

    it("runs the home's rules in a checkout the home accepted, and in a worktree of it the home's records list", async () => {
      const { root, databasePath } = startedInHome();
      const worktree = `${root}-worktree`;
      roots.push(worktree);
      git(root, "worktree", "add", "--quiet", "--detach", worktree, "main");
      vi.stubEnv("CLAUDECODE", "1");
      for (const folder of [root, realpathSync(worktree)]) {
        const report = await scan(folder, { databasePath });
        expect({ status: report.status, rulesSource: report.rulesSource, failures: report.failures }, folder).toEqual({ status: "completed", rulesSource: { kind: "home" }, failures: [] });
        expect(report.violations, folder).toHaveLength(1);
      }
    });

    it("runs no rules in a copy of a started checkout no person accepted, and says a person runs rerail start there", async () => {
      const { root, databasePath } = startedInHome();
      const copy = `${root}-copy`;
      roots.push(copy);
      cpSync(root, copy, { recursive: true });
      vi.stubEnv("CLAUDECODE", "1");
      const report = await scan(copy, { databasePath });
      expect({ status: report.status, violations: report.violations, failures: report.failures }).toEqual({
        status: "failed",
        violations: [],
        failures: [{
          code: "checkout-not-audited",
          message: expect.stringMatching(/-copy was not audited, so no rules ran: no person accepted .+-copy into the repository it is recorded under, so Rerail checks nothing there until a person runs rerail start there, in a terminal of their own$/u),
          path: null, ruleId: null,
        }],
      });
      expect(report.failures[0]?.message).not.toContain("has no record of");
    });
  });

  it.each(["worktree", "home"] as const)(
    "names the submodule, not the checkout around it, when the only paths asked for are in a submodule Rerail has no record of (%s configuration)",
    async configuration => {
      const root = checkout();
      const submodule = checkout();
      git(root, "-c", "protocol.file.allow=always", "submodule", "add", "--quiet", submodule, "sub");
      git(root, "commit", "--quiet", "-m", "Add the submodule");
      let options: Partial<Parameters<typeof runHeadlessScan>[0]> = { paths: ["sub/a.py"] };
      if (configuration === "home") {
        const home = realpathSync(mkdtempSync(join(tmpdir(), "rerail-headless-home-")));
        roots.push(home);
        const databasePath = join(home, "rerail.sqlite");
        setUpTestRepository(root, {}, databasePath);
        options = { ...options, databasePath };
      }
      const report = await scan(root, options);
      // Checkout paths are matched by their ends: on Windows they may come back with forward slashes or short (8.3) names.
      expect({ status: report.status, rulesSource: report.rulesSource, rules: report.rules, failures: report.failures }).toEqual({
        status: "failed",
        rulesSource: null,
        rules: [],
        failures: [{ code: "checkout-not-audited", message: expect.stringMatching(/[\\/]sub was not audited, so no rules ran: Rerail has no record of .+[\\/]sub$/u), path: null, ruleId: null }],
      });
      expect(report.summary).toEqual({ violations: 0, failures: 1 });
    },
  );

  it("prints JSON and exits 3 on violations only with --fail-on-violations", async () => {
    const root = checkout();
    let output = "";
    const stdout = { write: (text: string) => { output += text; return true; } };
    expect(await runAuditCommand("scan", ["--repo", root, "--json"], { home: root, version: "1.2.3", stdout })).toBe(0);
    expect(JSON.parse(output)).toMatchObject({ schema: "rerail.scan/1", tool: { version: "1.2.3" }, skippedFolders: [] });
    expect(await runAuditCommand("scan", ["--repo", root, "--fail-on-violations"], { home: root, stdout })).toBe(SCAN_VIOLATIONS_EXIT);
    await expect(runAuditCommand("scan", ["--repo", root, "--base", "main"], { home: root, stdout })).rejects.toThrow("--base applies only to --scope git-diff");
  });

  it.each(["json", "rerail"] as const)(
    "completes %s-rule scans across git-diff, --path, and whole checkout when a changed file does not parse, reporting per-file gaps and exiting 3 with --fail-on-violations",
    { timeout: 120_000 },
    async kind => {
      const root = realpathSync(mkdtempSync(join(tmpdir(), `rerail-scan-unparseable-${kind}-`)));
      roots.push(root);
      git(root, "init", "--quiet", "--initial-branch=main");
      if (kind === "json") {
        writeRule(root, "no-console.json", {
          format: "rerail.policy/v1", id: "scan-no-console", revision: 1, mode: "steer",
          description: "Keep console out of JS files.",
          scope: { include: ["**/*.js"], exclude: [] },
          clauses: [{
            id: "console",
            violation: { code: "NO_CONSOLE", anchor: "witness.span", message: "No console" },
            forbid: { ast: { language: "typescript", rule: { kind: "identifier", resolves: { global: ["console"] } } } },
          }],
        });
      } else {
        mkdirSync(join(root, ".rerail", "rules"), { recursive: true });
        writeFileSync(join(root, ".rerail", "rules", "no-console.rerail"), [
          '.policy "scan-no-console" revision 1',
          '.description "Keep console out of JS files."',
          ".language typescript",
          ".mode steer",
          '.scope include "**/*.js"',
          '.violation C(at: node) code "NO_CONSOLE" "No console"',
          'C(n) :- kind(n, "identifier"), text(n, "console").',
          "",
        ].join("\n"));
      }
      git(root, "add", ".rerail");
      git(root, "commit", "--quiet", "-m", "rules");
      writeFileSync(join(root, "good.js"), "console.log(1);\n");
      writeFileSync(join(root, "broken.js"), "function ( {\n");

      const cases: Array<{ name: string; options: Partial<Parameters<typeof runHeadlessScan>[0]>; expectBroken: boolean }> = [
        { name: "git-diff (good + broken)", options: { scope: "git-diff" }, expectBroken: true },
        { name: "--path good.js broken.js", options: { scope: "repository", paths: ["good.js", "broken.js"] }, expectBroken: true },
        { name: "--path good.js only", options: { scope: "repository", paths: ["good.js"] }, expectBroken: false },
        { name: "whole checkout", options: { scope: "repository" }, expectBroken: true },
      ];
      for (const { name, options, expectBroken } of cases) {
        const report = await scan(root, options);
        expect(report.status, name).toBe("completed");
        expect(report.violations, name).toEqual([expect.objectContaining({ ruleId: "scan-no-console", path: "good.js" })]);
        if (expectBroken) {
          expect(report.failures, name).toEqual([
            expect.objectContaining({ path: "broken.js", code: "source-incomplete" }),
          ]);
        } else {
          expect(report.failures, name).toEqual([]);
        }
      }

      const stdout = { write: () => true };
      expect(await runAuditCommand("scan", ["--repo", root, "--scope", "git-diff", "--no-send"], { home: root, stdout })).toBe(0);
      expect(await runAuditCommand("scan", ["--repo", root, "--scope", "git-diff", "--fail-on-violations", "--no-send"], { home: root, stdout })).toBe(SCAN_VIOLATIONS_EXIT);
      expect(await runAuditCommand("scan", ["--repo", root, "--path", "good.js", "--path", "broken.js", "--fail-on-violations", "--no-send"], { home: root, stdout })).toBe(SCAN_VIOLATIONS_EXIT);
    },
  );

  it("still returns status failed with the failure message and exits 1 on a real engine error even with --fail-on-violations", async () => {
    const root = checkout();
    writeFileSync(join(root, "huge.py"), "NEEDLE\n".repeat(10_001));
    let output = "";
    const stdout = { write: (text: string) => { output += text; return true; } };
    expect(await runAuditCommand("scan", ["--repo", root, "--scope", "git-diff", "--json", "--fail-on-violations", "--no-send"], { home: root, stdout })).toBe(1);
    const report = JSON.parse(output) as ScanReport;
    expect(report.status).toBe("failed");
    expect(report.failures).toEqual([expect.objectContaining({ code: "witness-limit", path: "huge.py", message: expect.stringMatching(/\S/u) })]);
  });

  it("reports non-VCS folders skipped by the built-in ignore list, in JSON and text output", async () => {
    const root = checkout();
    writeFileSync(join(root, ".gitignore"), "node_modules/\n");
    mkdirSync(join(root, "node_modules", "pkg"), { recursive: true });
    writeFileSync(join(root, "node_modules", "pkg", "x.py"), "NEEDLE\n");
    for (const name of ["plan", "builder", "build", "target", "dist", "vendor", "coverage"]) {
      mkdirSync(join(root, "src", "pkg", name), { recursive: true });
      writeFileSync(join(root, "src", "pkg", name, "mod.py"), "NEEDLE\n");
    }
    // Nested ignored folders count under the outermost skipped folder the walk never enters.
    mkdirSync(join(root, "src", "pkg", "build", "nested", "target"), { recursive: true });
    writeFileSync(join(root, "src", "pkg", "build", "nested", "target", "extra.py"), "NEEDLE\n");
    git(root, "add", ".gitignore", "src");
    git(root, "commit", "--quiet", "-m", "add source packages including skipped folder names");

    const report = await scan(root);

    expect(report.status).toBe("completed");
    expect(report.failures).toEqual([]);
    expect(report.violations.map(violation => violation.path).sort()).toEqual(["a.py", "src/pkg/builder/mod.py", "src/pkg/plan/mod.py"]);
    expect(report.skippedFolders).toEqual([
      { path: "src/pkg/build", fileCount: 2, reason: "Rerail skips folders named build" },
      { path: "src/pkg/coverage", fileCount: 1, reason: "Rerail skips folders named coverage" },
      { path: "src/pkg/dist", fileCount: 1, reason: "Rerail skips folders named dist" },
      { path: "src/pkg/target", fileCount: 1, reason: "Rerail skips folders named target" },
      { path: "src/pkg/vendor", fileCount: 1, reason: "Rerail skips folders named vendor" },
    ]);
    const text = describeScan(report);
    expect(text).toContain("skipped folder src/pkg/build/ (2 files): Rerail skips folders named build");
    expect(text).toContain("skipped folder src/pkg/target/ (1 file): Rerail skips folders named target");
    expect(text).not.toContain(".rerail");
    expect(text).not.toContain("node_modules");

    // Passing a directory via --path reports skipped folders under it (including ./ and redundant-slash forms);
    // an explicitly passed ignored subfolder is scanned rather than skipped, and file-only scans do not walk unrelated folders.
    const dirScan = await scan(root, { paths: ["src/./pkg//"] });
    expect(dirScan.skippedFolders.map(({ path }) => path)).toEqual(["src/pkg/build", "src/pkg/coverage", "src/pkg/dist", "src/pkg/target", "src/pkg/vendor"]);
    const overlappingDirScan = await scan(root, { paths: ["src/pkg", "src/pkg/build"] });
    expect(overlappingDirScan.skippedFolders.map(({ path }) => path)).toEqual([
      "src/pkg/build/nested/target", "src/pkg/coverage", "src/pkg/dist", "src/pkg/target", "src/pkg/vendor",
    ]);
    const fileScan = await scan(root, { paths: ["a.py"] });
    expect(fileScan.skippedFolders).toEqual([]);
    expect(describeScan(fileScan)).not.toContain("skipped folder");

    // Text output caps skipped folders at 10 while preserving the full list in the report.
    const many = Array.from({ length: 12 }, (_, index) => ({
      path: `pkg-${String(index + 1).padStart(2, "0")}/build`,
      fileCount: 1,
      reason: "Rerail skips folders named build",
    }));
    const cappedLines = describeScan({ ...report, skippedFolders: many }).split("\n");
    expect(cappedLines.filter(line => line.startsWith("skipped folder "))).toHaveLength(10);
    expect(cappedLines).toContain("skipped folders: +2 more (pass --json to list all)");
  });

  it("reports skipped folders inside untracked nested Git repositories that the scan walks", async () => {
    const root = checkout();
    for (const folder of ["tools/lib", "vendor/lib"]) {
      const nested = join(root, ...folder.split("/"));
      mkdirSync(join(nested, "build"), { recursive: true });
      git(nested, "init", "--quiet", "--initial-branch=main");
      writeFileSync(join(nested, "t.py"), "NEEDLE\n");
      writeFileSync(join(nested, "build", "z.py"), "NEEDLE\n");
      git(nested, "add", ".");
      git(nested, "commit", "--quiet", "-m", "seed nested");
    }

    const full = await scan(root);
    expect(full.violations.map(violation => violation.path).sort()).toEqual(["a.py", "tools/lib/t.py"]);
    expect(full.skippedFolders).toEqual([
      { path: "tools/lib/build", fileCount: 1, reason: "Rerail skips folders named build" },
      { path: "vendor", fileCount: 1, reason: "Rerail skips folders named vendor" },
    ]);

    const explicitNested = await scan(root, { paths: ["vendor/lib"] });
    expect(explicitNested.violations.map(violation => violation.path)).toEqual(["vendor/lib/t.py"]);
    expect(explicitNested.skippedFolders).toEqual([
      { path: "vendor/lib/build", fileCount: 1, reason: "Rerail skips folders named build" },
    ]);
  });
});
