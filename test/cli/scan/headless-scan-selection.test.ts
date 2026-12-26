/**
 * The headless scan (`rerail scan`, src/cli/headless-scan.ts): the checkout, paths and names a scan selects, and the
 * revisions, trees and objects it reads there. One of the files that share the scan's cases with
 * test/cli/headless-scan.test.ts, so that CI's shards run them side by side; what they build together is in
 * ./support/headless-scan.ts.
 */
import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { runAuditCommand, SCAN_VIOLATIONS_EXIT } from "../../../src/cli/audit-cli.js";
import { describeScan, type ScanReport } from "../../../src/cli/headless-scan.js";
import { loadNativeBinding } from "../../../src/engine/index.js";
import {
  checkout, fixtureParent, git, mkdirPrivate, needle, roots, scan, useScanSuite, writeRule,
} from "./support/headless-scan.js";

useScanSuite();

describe("headless rerail scan", () => {
  it.skipIf(process.platform === "win32")("preserves spaces in the checkout and in paths from a list", async () => {
    const sibling = checkout();
    const root = sibling + " ";
    const home = sibling + "-home";
    roots.push(root);
    git(sibling, "clone", "--quiet", sibling, root);
    writeFileSync(join(root, " lead.py"), "NEEDLE\n");
    git(root, "add", "--", " lead.py");
    git(root, "commit", "-qm", "distinct checkout");
    const list = join(root, "paths.txt");
    writeFileSync(list, " lead.py\r\nmissing.py\n");
    vi.stubEnv("RERAIL_HOME", home);
    try {
      for (const selection of [["--path", " lead.py", "--path", "missing.py"], ["--paths-from", list]]) {
        let output = "";
        const stdout = { write: (text: string) => { output += text; return true; } };
        const args = ["--repo", root, "--revision", "HEAD", "--analysis-scope", "spaces", "--json", "--no-send", "--fail-on-violations", ...selection];
        expect(await runAuditCommand("scan", args, { home, stdout })).toBe(SCAN_VIOLATIONS_EXIT);
        expect(JSON.parse(output)).toMatchObject({
          checkout: { path: root }, source: { commit: git(root, "rev-parse", "HEAD") }, paths: [" lead.py"],
          requestedPaths: [" lead.py", "missing.py"], skippedPaths: ["missing.py"], violations: [{ path: " lead.py" }],
        });
      }
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it.skipIf(process.platform === "win32")("preserves the permissions of an existing parent of the selected content store", async () => {
    const root = checkout();
    const privateParent = join(root, "private"), privateStore = join(privateParent, "scope.sqlite");
    mkdirPrivate(privateParent);
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", privateStore);
    try {
      const report = await scan(root, { revision: "HEAD", analysisScope: "permissions" });
      expect(report).toMatchObject({ status: "completed", summary: { violations: 1 }, cache: { publication: "published" } });
      expect(statSync(privateParent).mode & 0o7777).toBe(0o700);
      expect(statSync(privateStore).mode & 0o7777).toBe(0o600);
    } finally { vi.unstubAllEnvs(); }

    // Decision 0574: a mapped file and its folder are the user's alone (at most 0700; group/world bits refused, never repaired).
    for (const mode of [0o755, 0o1777]) {
      const parent = join(root, String(mode)), store = join(parent, "scope.sqlite");
      mkdirSync(parent);
      chmodSync(parent, mode);
      vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
      try {
        const report = await scan(root, { revision: "HEAD", analysisScope: "permissions" });
        expect(report).toMatchObject({ status: "completed", summary: { violations: 1 }, cache: { publication: "unavailable" } });
        expect(report.cacheWarnings).toEqual([expect.stringMatching(/decision 0574/u)]);
        expect(statSync(parent).mode & 0o7777).toBe(mode);
        expect(existsSync(store)).toBe(false);
      } finally { vi.unstubAllEnvs(); }
    }
  }, 30_000);

  it.skipIf(process.platform === "win32")("reports the original ref bytes when a packed branch has a replacement-character sibling", async () => {
    const root = checkout(), head = git(root, "rev-parse", "HEAD");
    git(root, "commit", "--allow-empty", "-qm", "other tip");
    const sibling = git(root, "rev-parse", "HEAD");
    const textName = "refs/heads/raw-�", rawName = Buffer.concat([Buffer.from("refs/heads/raw-"), Buffer.from([255])]);
    writeFileSync(join(root, ".git", "packed-refs"), Buffer.concat([Buffer.from(`${sibling} ${textName}\n${head} `), rawName, Buffer.from("\n")]));
    writeFileSync(join(root, ".git", "HEAD"), Buffer.concat([Buffer.from("ref: "), rawName, Buffer.from("\n")]));
    const report = await scan(root, { revision: "HEAD", analysisScope: "ref-bytes" });
    expect(report).toMatchObject({ status: "completed", checkout: { head, ref: null, refHex: rawName.toString("hex") }, source: { commit: head } });
    const reported = Buffer.from(report.checkout.refHex!, "hex");
    expect(execFileSync("git", ["cat-file", "--batch-check=%(objectname)"], {
      cwd: root, encoding: "utf8", input: Buffer.concat([reported, Buffer.from("\n")]),
    }).trim()).toBe(head);
    expect(git(root, "rev-parse", textName)).toBe(sibling);
    writeFileSync(join(root, ".git", "HEAD"), head + "\n");
    const detached = await scan(root, { revision: "HEAD", analysisScope: "ref-bytes" });
    expect(detached.checkout).toEqual({ path: root, head, ref: null });
  }, 30_000);

  it("selects a name starting with two dashes from the command line and a path list", async () => {
    const root = checkout(), home = root + "-home", path = "--alpha.py";
    writeFileSync(join(root, path), "NEEDLE\n");
    git(root, "add", "--", path);
    git(root, "commit", "-qm", "leading dashes");
    const list = join(root, "paths.txt");
    writeFileSync(list, path + "\n");
    const args = ["--repo", root, "--revision", "HEAD", "--analysis-scope", "literal", "--fail-on-violations", "--no-send", "--json"];
    for (const selection of [[`--path=${path}`], ["--paths-from", list]]) {
      let output = "";
      const stdout = { write: (text: string) => { output += text; return true; } };
      expect(await runAuditCommand("scan", [...args, ...selection], { home, stdout })).toBe(SCAN_VIOLATIONS_EXIT);
      expect(JSON.parse(output)).toMatchObject({ paths: [path], requestedPaths: [path], skippedPaths: [], violations: [{ path }] });
    }
    for (const missing of [["--path="], ["--path", "--json"]]) {
      await expect(runAuditCommand("scan", [...args, ...missing], { home })).rejects.toThrow("--path requires a value");
    }
  }, 30_000);

  it("rejects an invalid UTF-8 path list before it can select a replacement-character name", async () => {
    const root = checkout();
    writeFileSync(join(root, "f�.py"), "NEEDLE");
    const list = join(root, "paths.txt");
    writeFileSync(list, Buffer.concat([Buffer.from("a.py\r\nf"), Buffer.from([0xff]), Buffer.from(".py\n")]));
    await expect(runAuditCommand("scan", ["--repo", root, "--paths-from", list], { home: root + "-home" }))
      .rejects.toThrow(/paths\.txt line 2 contains an invalid UTF-8 path/u);
  });

  it("preserves distinct Git diff names when one name contains invalid UTF-8", async () => {
    const root = checkout();
    const valid = "f�.py";
    const invalid = Buffer.from([0x66, 0xff, 0x2e, 0x70, 0x79]);
    const blob = git(root, "rev-parse", "HEAD:a.py");
    writeFileSync(join(root, valid), "NEEDLE");
    const names = [Buffer.from(valid), invalid];
    execFileSync("git", ["update-index", "-z", "--index-info"], { cwd: root, input: Buffer.concat(
      names.flatMap(name => [Buffer.from(`100644 ${blob}\t`), name, Buffer.from([0])])) });
    execFileSync("git", ["update-index", "--skip-worktree", "-z", "--stdin"], { cwd: root, input: Buffer.concat(
      names.flatMap(name => [name, Buffer.from([0])])) });
    const report = await scan(root, { scope: "git-diff" });
    expect(report.paths).toEqual([valid]);
    expect(report.status).toBe("failed");
    expect(report.failures).toContainEqual(expect.objectContaining({ path: "[hex:66ff2e7079]", code: "source-incomplete", pathIdentity: { encoding: "hex", value: "66ff2e7079" } }));
    expect(report.violations.map(row => row.path)).toContain(valid);
  });

  it("returns JSON and RR findings without writing a scan or phase directory", () => {
    const root = checkout(), home = root + "-home";
    const tmp = join(home, "temp");
    mkdirPrivate(tmp, true);
    mkdirSync(join(root, "constants"));
    const sentinel = join(root, "constants", "keep.txt");
    writeFileSync(sentinel, "user file");
    writeFileSync(join(root, ".rerail/rules/policy.rerail"), `#include "core.rerail"
.policy "calls" revision 1
.language python
.decl label(s: symbol)
label("always").
label(s) :- file_line("a.py", _, s).
.violation C(at: node) "call"
C(n) :- label("always"), kind(n, "call").
`);
    writeFileSync(join(root, "a.py"), "NEEDLE()\n");
    git(root, "add", "a.py");
    git(root, "commit", "-qm", "two kinds of findings");
    const script = `
      import {watch} from "node:fs";
      import {runHeadlessScan} from "./src/cli/headless-scan.ts";
      const [repo, databasePath, temp] = process.argv.slice(2);
      process.chdir(repo);
      const created = new Set();
      const watcher = watch(temp, (_, name) => { if (name?.startsWith("rerail-scan-") || name?.startsWith("rerail-phase-")) created.add(name); });
      try {
        const report = await runHeadlessScan({ repo, databasePath, packs: [], scope: "repository", revision: "HEAD", analysisScope: "memory", version: "test" });
        await new Promise(done => setTimeout(done, 50));
        console.log(JSON.stringify({ created: [...created], status: report.status, rules: report.violations.map(v => v.ruleId).sort(), failures: report.failures }));
      } finally { watcher.close(); }`;
    const result = execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", root, join(home, "home.sqlite"), tmp], {
      input: script, encoding: "utf8", env: {
        ...process.env, TMPDIR: tmp, TMP: tmp, TEMP: tmp, RERAIL_RR_LIB: resolve("docs/rule-syntax/lib"), RERAIL_CONTENT_STORE_PATH: join(home, "content.sqlite"),
      },
    });
    expect(JSON.parse(result)).toEqual({ created: [], status: "completed", rules: ["calls", "needle"], failures: [] });
    expect(readFileSync(sentinel, "utf8")).toBe("user file");
  }, 45_000);

  it("scans a historical commit and tree with today's policy and historical paths", async () => {
    const root = checkout();
    const commit = git(root, "rev-parse", "HEAD");
    const tree = git(root, "rev-parse", "HEAD^{tree}");
    rmSync(join(root, "a.py"));
    writeRule(root, "needle.json", needle("current-policy", "NEEDLE"));
    writeFileSync(join(root, "new.py"), "x = NEEDLE\n");
    git(root, "add", "--", "a.py", "new.py", ".rerail/rules/needle.json");
    git(root, "commit", "--quiet", "-m", "today");
    const home = mkdtempSync(join(fixtureParent, "rerail-history-home-"));
    roots.push(home);
    const databasePath = join(home, "rerail.sqlite");

    const analysisScope = "history";
    await expect(scan(root, { revision: "HEAD~1", databasePath })).rejects.toThrow("--analysis-scope");
    const before = await scan(root, { revision: "HEAD~1", analysisScope, databasePath });
    expect(before.status, JSON.stringify(before.failures)).toBe("completed");
    expect(before).toMatchObject({
      source: { revision: "HEAD~1", commit, tree },
      checkout: { head: git(root, "rev-parse", "HEAD") },
      rulesSource: { kind: "worktree" },
      status: "completed",
      summary: { violations: 1, failures: 0 },
    });
    expect(before.rules.map(rule => rule.ruleId)).toEqual(["current-policy"]);
    expect(before.violations[0]).toMatchObject({ ruleId: "current-policy", path: "a.py", start: { line: 2, column: 7 } });
    const selected = await scan(root, { revision: tree, analysisScope, paths: ["a.py", "new.py"], databasePath });
    expect(selected.source).toEqual({ revision: tree, commit: null, tree });
    expect(selected.paths).toEqual(["a.py"]);
    expect(selected.violations).toEqual(before.violations);
    expect((await scan(root, { revision: commit, analysisScope, databasePath })).violations).toEqual(before.violations);
    vi.stubEnv("RERAIL_HOME", home);
    try {
      let output = "";
      const stdout = { write: (text: string) => { output += text; return true; } };
      expect(await runAuditCommand("scan", ["--repo", root, "--revision", "HEAD~1", "--analysis-scope", analysisScope, "--json", "--no-send"], { home, stdout })).toBe(0);
      expect(JSON.parse(output)).toMatchObject({ source: before.source, violations: before.violations });
    } finally {
      vi.unstubAllEnvs();
    }
    expect(git(root, "status", "--porcelain")).toBe("");
  }, 30_000);

  it("scans a bare repository with explicit policy from a ref", async () => {
    const root = checkout();
    const home = mkdtempSync(join(fixtureParent, "rerail-bare-home-"));
    roots.push(home);
    const bare = join(home, "repo.git");
    git(root, "clone", "--quiet", "--bare", ".", bare);
    const report = await scan(bare, { revision: "HEAD", analysisScope: "bare", rulesRef: "main", databasePath: join(home, "rerail.sqlite") });
    expect(report.status, JSON.stringify(report.failures)).toBe("completed");
    expect(report.source?.commit).toBe(git(root, "rev-parse", "HEAD"));
    expect(report.violations).toEqual([expect.objectContaining({ path: "a.py", ruleId: "needle" })]);
  });

  it.each(["revision", "filesystem"])("renders the current diagnostic text after a message-only edit on the %s provider", async provider => {
    const root = checkout();
    const policy = join(root, "wording.rerail");
    const options = provider === "revision" ? { revision: "HEAD", analysisScope: "wording" } : {};
    for (const word of ["first", "second", "first"]) {
      writeFileSync(policy, `#include "git.rerail"
.policy "wording" revision 1
.violation Seen(at: span, value: symbol) "${word} {value}"
Seen(@place("git", 1), "message") :- git_root_repo(_).
`);
      const report = await scan(root, { ...options, rr: [policy] });
      expect(report.status).toBe("completed");
      expect(report.violations.map(row => row.message)).toEqual([`${word} message`]);
    }
  });

  it("uses the current include and its matching policy digest after an edit and a revert", async () => {
    const root = checkout();
    const policy = join(root, "live.rerail");
    writeFileSync(policy, `
#include "core.rerail"
#include "live-message.rerail"
.policy "live" revision 1
.violation Message(at: span, text: symbol) "{text}"
Message(@place("policy", 1), t) :- live_message(t).
`);
    const run = async (message: string) => {
      writeFileSync(join(root, "live-message.rerail"), `.decl live_message(m: symbol)\nlive_message("${message}").\n`);
      const result = await scan(root, { revision: "HEAD", analysisScope: "live", rr: [policy] });
      expect(result.status, JSON.stringify(result.failures)).toBe("completed");
      expect(result.violations.map(v => v.message)).toEqual([message]);
      return result.rules[0]!.payloadHash;
    };
    const first = await run("first");
    expect(await run("second")).not.toBe(first);
    expect(await run("first")).toBe(first);
  });

  it("selects the whole revision when --path names the root", async () => {
    const root = checkout();
    const home = `${root}-home`;
    vi.stubEnv("RERAIL_HOME", home);
    try {
      for (const path of [".", "./"]) {
        let output = "";
        const stdout = { write: (text: string) => { output += text; return true; } };
        const result = await runAuditCommand("scan", [
          "--repo", root, "--revision", "HEAD", "--analysis-scope", "root", "--path", path,
          "--json", "--no-send", "--fail-on-violations",
        ], { home, stdout });
        expect(result).toBe(SCAN_VIOLATIONS_EXIT);
        expect(JSON.parse(output)).toMatchObject({
          paths: null, status: "completed", violations: [expect.objectContaining({ path: "a.py" })],
        });
      }
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("reports invalid UTF-8 in a JSON policy loaded from --rules-ref", async () => {
    const root = checkout();
    const path = ".rerail/rules/bad.json";
    const policy = JSON.stringify(needle("bad-utf8", "NEEDLE")).replace("No NEEDLE", "No ÿ NEEDLE");
    writeFileSync(join(root, path), Buffer.from(policy, "latin1"));
    git(root, "add", path);
    git(root, "commit", "-qm", "invalid policy encoding");
    const report = await scan(root, { revision: "HEAD~1", analysisScope: "encoding", rulesRef: "HEAD" });
    expect(report.status).toBe("failed");
    expect(report.failures).toEqual([expect.objectContaining({ path: `HEAD:${path}`, message: "Git JSON policy has invalid UTF-8" })]);
    expect(report.violations.map(finding => finding.ruleId)).toEqual(["needle"]);
  });

  it("places a shared subtree at both paths and applies the revision's ignore rules", async () => {
    const root = checkout();
    const source = readFileSync(join(root, "a.py"));
    for (const folder of ["left", "right", "generated", "node_modules"]) {
      mkdirSync(join(root, folder), { recursive: true });
      writeFileSync(join(root, folder, "shared.py"), source);
    }
    writeFileSync(join(root, ".rerailignore"), "generated/\n");
    git(root, "add", "-f", "--", ".rerailignore", "left/shared.py", "right/shared.py", "generated/shared.py", "node_modules/shared.py");
    git(root, "commit", "--quiet", "-m", "shared trees");
    writeFileSync(join(root, ".rerailignore"), "left/\n");
    const report = await scan(root, { revision: "HEAD", analysisScope: "tree-walk" });
    expect(report.status, JSON.stringify(report.failures)).toBe("completed");
    expect(report.violations.map(finding => finding.path)).toEqual(["a.py", "left/shared.py", "right/shared.py"]);
  });

  it("reads Git metadata through --rr without inventorying an unavailable subtree", async () => {
    const root = checkout();
    const missing = "1".repeat(40);
    const tree = execFileSync("git", ["mktree", "--missing"], {
      cwd: root, input: `040000 tree ${missing}\tunavailable\n`, encoding: "utf8",
    }).trim();
    const commit = git(root, "commit-tree", tree, "-m", "selected Git message");
    const policy = join(root, "message.rerail");
    writeFileSync(policy, `
#include "git.rerail"
.policy "commit-message" revision 1
git_object_request(r,c) :- git_source_commit(r,c).
.violation Message(at: span, subject: symbol) "{subject}"
Message(@place("commit", 1), subject) :- git_source_commit(r,c), git_subject(r,c,subject).
`);
    let output = "";
    const result = await runAuditCommand("scan", ["--repo", root, "--revision", commit, "--analysis-scope", "message", "--rr", policy, "--json", "--no-send"], {
      home: `${root}-home`, stdout: { write: (chunk: string) => { output += chunk; return true; } },
    });
    const report = JSON.parse(output) as ScanReport;
    expect(result, JSON.stringify(report.failures)).toBe(0);
    expect(report.source?.commit).toBe(commit);
    expect(report.violations).toEqual([expect.objectContaining({ ruleId: "commit-message", message: "selected Git message" })]);
    const missingRoot = execFileSync("git", ["hash-object", "-t", "commit", "-w", "--stdin"], {
      cwd: root, encoding: "utf8", input: `tree ${missing}\nauthor Test <test@example.com> 100 +0000\ncommitter Test <test@example.com> 100 +0000\n\nmessage with no tree\n`,
    }).trim();
    const metadata = await scan(root, { revision: missingRoot, analysisScope: "message", rr: [policy] });
    expect(metadata.status, JSON.stringify(metadata.failures)).toBe("completed");
    expect(metadata.violations.map(finding => finding.message)).toEqual(["message with no tree"]);
    rmSync(join(root, ".rerail/rules/needle.json"));
    writeFileSync(join(root, ".rerail/rules/message.rerail"), readFileSync(policy));
    const configured = await scan(root, { revision: missingRoot, analysisScope: "message" });
    expect(configured.status, JSON.stringify(configured.failures)).toBe("completed");
    expect(configured.violations.map(finding => finding.message)).toEqual(["message with no tree"]);
    writeFileSync(policy, `
#include "git.rerail"
.policy "resolve-head" revision 1
git_revision_request(r, "HEAD") :- git_root_repo(r).
.violation Resolved(at: span, oid: symbol) "{oid}"
Resolved(@place("commit", 1), oid) :- git_revision(_, "HEAD", oid).
`);
    for (let attempt = 0; attempt < 2; attempt++) {
      const result = await scan(root, { revision: missingRoot, analysisScope: "resolve", rr: [policy] });
      expect(result.status, JSON.stringify(result.failures)).toBe("completed");
      expect(result.violations.map(finding => finding.message)).toEqual([git(root, "rev-parse", "HEAD")]);
    }
  });

  it("resolves relative imports using package markers outside the selected revision paths", async () => {
    const root = checkout();
    mkdirSync(join(root, "pkg"));
    const paths = ["pkg/a.py", "pkg/b.py"];
    writeFileSync(join(root, paths[0]!), "from .b import helper\ndef caller():\n    helper()\n");
    writeFileSync(join(root, paths[1]!), "def helper():\n    pass\n");
    git(root, "add", "--", ...paths);
    git(root, "commit", "-qm", "loose modules");
    writeFileSync(join(root, "pkg/__init__.py"), "");
    git(root, "add", "pkg/__init__.py");
    git(root, "commit", "-qm", "package marker");
    const policy = join(root, "links.rerail");
    writeFileSync(policy, `#include "core.rerail"
#include "python/references.rerail"
.policy "links" revision 1
.language python
.violation Edge(at: node, via: symbol) "{via}"
Edge(n, via) :- reference_def(n, src), reference_edge(src, _, via).
`);
    for (const [revision, expected] of [["HEAD", ["pkg/a.py"]], ["HEAD~1", []], ["HEAD", ["pkg/a.py"]]] as const) {
      const result = await scan(root, { revision, paths, analysisScope: "package", rr: [policy] });
      expect(result.status, JSON.stringify(result.failures)).toBe("completed");
      expect(result.violations.map(finding => finding.path), `${revision}: ${JSON.stringify(result.violations)}`).toEqual(expected);
    }
  });

  it("skips unavailable Git subtrees excluded by ignore rules or paths", async () => {
    const root = checkout();
    const blob = git(root, "rev-parse", "HEAD:a.py");
    const makeTree = (entries: string) => execFileSync("git", ["mktree", "--missing"], {
      cwd: root, input: `100644 blob ${blob}\ta.py\n040000 tree ${"1".repeat(40)}\tunavailable\n${entries}`, encoding: "utf8",
    }).trim();
    writeFileSync(join(root, ".rerailignore"), "unavailable/\n!/docs/keep.py\n");
    const ignore = git(root, "hash-object", "-w", ".rerailignore");
    const ignored = await scan(root, { revision: makeTree(`100644 blob ${ignore}\t.rerailignore\n`), analysisScope: "ignore" });
    expect(ignored.status, JSON.stringify(ignored.failures)).toBe("completed");
    expect(ignored.violations.map(finding => finding.path)).toEqual(["a.py"]);
    const selected = await scan(root, { revision: makeTree(""), analysisScope: "path", paths: ["a.py"] });
    expect(selected.status, JSON.stringify(selected.failures)).toBe("completed");
    expect(selected.violations.map(finding => finding.path)).toEqual(["a.py"]);

    const leaf = execFileSync("git", ["mktree"], { cwd: root, input: `100644 blob ${blob}\ta.py\n`, encoding: "utf8" }).trim();
    const data = execFileSync("git", ["mktree", "--missing"], {
      cwd: root, input: `040000 tree ${"1".repeat(40)}\tunavailable\n040000 tree ${leaf}\ta\n`, encoding: "utf8",
    }).trim();
    writeFileSync(join(root, ".rerailignore"), "data/\n!/data/[ab]/a.py\n");
    const wildcardIgnore = git(root, "hash-object", "-w", ".rerailignore");
    const wildcard = await scan(root, { revision: makeTree(`100644 blob ${wildcardIgnore}\t.rerailignore\n040000 tree ${data}\tdata\n`), analysisScope: "ignore", paths: ["a.py", "data"] });
    expect(wildcard.status, JSON.stringify(wildcard.failures)).toBe("completed");
    expect(wildcard.violations.map(finding => finding.path)).toEqual(["a.py", "data/a/a.py"]);

    const missingA = execFileSync("git", ["mktree", "--missing"], {
      cwd: root, input: `040000 tree ${"1".repeat(40)}\ta\n`, encoding: "utf8",
    }).trim();
    for (const [include, exclude] of [
      ["/data/[ab]/a.py", "/data/[ab]/a.py"],
      ["/data/a/a.py", "/data/a/*.py"],
      ["/data/a/[ab].py", "/data/**/[[:alpha:]].py"],
    ]) {
      writeFileSync(join(root, ".rerailignore"), `/data/a/\n!${include}\n${exclude}\n`);
      const cancelledIgnore = git(root, "hash-object", "-w", ".rerailignore");
      const cancelled = await scan(root, {
        revision: makeTree(`100644 blob ${cancelledIgnore}\t.rerailignore\n040000 tree ${missingA}\tdata\n`),
        analysisScope: "ignore",
        paths: ["a.py", "data"],
      });
      expect(cancelled.status, JSON.stringify(cancelled.failures)).toBe("completed");
      expect(cancelled.violations.map(finding => finding.path)).toEqual(["a.py"]);
    }

    const twoFiles = execFileSync("git", ["mktree"], {
      cwd: root, input: `100644 blob ${blob}\ta.py\n100644 blob ${blob}\tb.py\n`, encoding: "utf8",
    }).trim();
    const partialData = execFileSync("git", ["mktree"], {
      cwd: root, input: `040000 tree ${twoFiles}\ta\n`, encoding: "utf8",
    }).trim();
    writeFileSync(join(root, ".rerailignore"), "/data/a/\n!/data/a/[ab].py\n/data/a/a.py\n");
    const partialIgnore = git(root, "hash-object", "-w", ".rerailignore");
    const partial = await scan(root, {
      revision: makeTree(`100644 blob ${partialIgnore}\t.rerailignore\n040000 tree ${partialData}\tdata\n`),
      analysisScope: "ignore",
      paths: ["a.py", "data"],
    });
    expect(partial.status, JSON.stringify(partial.failures)).toBe("completed");
    expect(partial.violations.map(finding => finding.path)).toEqual(["a.py", "data/a/b.py"]);
  });

  it("joins only the requested Git paths to their parsed documents across scans of the same tree", async () => {
    const root = checkout();
    const policy = join(root, "origins.rerail");
    cpSync(join(root, "a.py"), join(root, "copy.py"));
    git(root, "add", "--", "copy.py");
    git(root, "commit", "-qm", "same blob at two paths");
    const blob = git(root, "rev-parse", "HEAD:a.py");
    writeFileSync(policy, `#include "git/documents.rerail"
.language python
.policy "origins" revision 1
.violation Origin(at: span, view: symbol, blob: symbol, grammar: symbol, profile: symbol, parsed: symbol) "{view} {blob} {grammar} {profile} {parsed}"
Origin(@place(p,1), v, b, g, profile, cat("", t)) :- git_source_file(v, p, _, b), source_document(v, p, _, g, profile, t, _).
`);
    const read = async (paths: string[]) => {
      const report = await scan(root, { revision: "HEAD", analysisScope: "paths", paths, rr: [policy] });
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      return report.violations.filter(f => f.ruleId === "origins").map(f => ({ path: f.path ?? "", fields: f.message.split(" ") }))
        .sort((a, b) => a.path.localeCompare(b.path));
    };
    const both = await read(["a.py", "copy.py"]);
    expect(both.map(r => r.path)).toEqual(["a.py", "copy.py"]);
    expect(both[1]!.fields).toEqual(both[0]!.fields);
    const [view, id, grammar, profile, tape] = both[0]!.fields;
    expect([id, grammar]).toEqual([blob, "python"]);
    expect(view).toMatch(/^[a-f0-9]{64}$/u);
    expect(profile).toMatch(/.+\/[0-9]+$/u);
    expect(tape).toMatch(/^[a-f0-9]{64}$/u);
    const one = await read(["copy.py"]);
    expect(one.map(r => r.path)).toEqual(["copy.py"]);
    expect(one[0]!.fields[0]).not.toBe(view);
    expect(one[0]!.fields.slice(1)).toEqual(both[0]!.fields.slice(1));
    git(root, "repack", "-ad");
    expect(await read(["copy.py", "a.py"])).toEqual(both);
  }, 90_000);

  it("classifies oversized loose and packed Git blobs through the same scan policy as the filesystem", async () => {
    const root = checkout();
    const path = "unlisted.dat", file = join(root, path);
    const broad = { ...(needle("broad", "NEEDLE") as Record<string, unknown>), scope: { include: ["**/*"], exclude: [] } };
    writeRule(root, "broad.json", broad);
    const payload = Buffer.alloc(32_000_001, 65);
    payload[7999] = 0;
    writeFileSync(file, payload);
    git(root, "add", "--", path);
    git(root, "commit", "-qm", "oversized binary");
    const binary = git(root, "rev-parse", "HEAD");
    const binaryId = git(root, "rev-parse", "HEAD:" + path);
    const check = async (revision: string | undefined, failure?: string) => {
      const report = await scan(root, { ...(revision && { revision, analysisScope: "large" }), paths: [path, "a.py"] });
      expect(report.violations.some(v => v.ruleId === "broad" && v.path === "a.py"), JSON.stringify(report.failures)).toBe(true);
      expect(report.failures.map(f => [f.path, f.code]), JSON.stringify(report.failures)).toEqual(failure ? [[path, failure]] : []);
      expect(report.status).toBe(failure ? "failed" : "completed");
    };
    await check(undefined);
    payload[7999] = 65;
    writeFileSync(file, Buffer.concat([payload, Buffer.from("Z")]));
    git(root, "add", "--", path);
    git(root, "commit", "-qm", "oversized text");
    const text = git(root, "rev-parse", "HEAD");
    await check(binary);
    await check(text, "budget-exceeded");
    const object = join(root, ".git", "objects", binaryId.slice(0, 2), binaryId.slice(2));
    renameSync(object, object + ".offline");
    try {
      await check(binary, "source-incomplete");
    } finally { renameSync(object + ".offline", object); }
    // A one-blob pack keeps the revision, its tree, and the text witness readable when the blob stream fails.
    const packBase = join(root, ".git", "objects", "pack", "pack");
    const packId = execFileSync("git", ["pack-objects", packBase], { cwd: root, input: binaryId + "\n", encoding: "utf8" }).trim();
    const pack = packBase + "-" + packId + ".pack", saved = pack + ".original";
    renameSync(pack, saved);
    const damaged = readFileSync(saved);
    let stream = 12;
    do { stream++; } while ((damaged[stream - 1]! & 0x80) !== 0);
    damaged[stream] = 0;
    writeFileSync(pack, damaged);
    renameSync(object, object + ".offline");
    try {
      await check(binary, "source-incomplete");
    } finally {
      renameSync(object + ".offline", object);
      rmSync(pack);
      renameSync(saved, pack);
    }
    git(root, "repack", "-adf", "--window=50", "--depth=10");
    git(root, "prune-packed");
    expect(existsSync(object)).toBe(false);
    await check(binary);
    await check(text, "budget-exceeded");
  }, 120_000);

  it("reports typed commit locations beside a real file named git", async () => {
    const root = checkout();
    writeFileSync(join(root, "git"), "file witness\n");
    git(root, "add", "--", "git");
    git(root, "commit", "-qm", "file named git");
    const parent = git(root, "rev-parse", "HEAD");
    git(root, "commit", "--allow-empty", "-qm", "child");
    const child = git(root, "rev-parse", "HEAD");
    const policy = join(root, "locations.rerail");
    writeFileSync(policy, `#include "git.rerail"
.policy "locations" revision 1
.violation Seen(at: loc) "witness"
.decl candidate(repo: symbol, commit: symbol)
candidate(r,c) :- git_source_commit(r,c).
candidate(r,p) :- git_source_commit(r,c), git_parent(r,c,_,p).
Seen(@git_commit_location(r,c,"message")) :- candidate(r,c).
Seen(@git_commit_location(r,c)) :- git_source_commit(r,c).
Seen(@place("git",1)) :- file_line("git",1,"file witness").
`);
    const read = async (revision: string) => {
      const report = await scan(root, { revision, analysisScope: "typed", rr: [policy] });
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      return { rows: report.violations.filter(v => v.ruleId === "locations"), text: describeScan(report) };
    };
    const { rows, text } = await read(child);
    expect(rows).toHaveLength(4);
    expect(new Set(rows.map(v => v.fingerprint)).size).toBe(4);
    const file = rows.find(v => v.path === "git");
    expect(file?.start).toEqual({ line: 1, column: 1 });
    expect(file?.location).toBeUndefined();
    const commits = rows.filter(v => v.location);
    const repository = commits[0]?.location?.repository;
    expect(repository).toBeTruthy();
    for (const v of commits) {
      expect([v.path, v.start, v.end]).toEqual([null, null, null]);
      expect(v.location).toMatchObject({ kind: "git-commit", repository });
    }
    const match = (id: string, field: string | null) => commits.find(v => v.location?.commit === id && v.location.field === field);
    expect(match(child, null)).toBeDefined();
    expect(match(child, "message")).toBeDefined();
    expect(text).toContain(`commit ${parent} in ${repository} (message)`);
    expect(text).toContain("git:1:1");
    const earlier = await read(parent);
    expect(earlier.rows.find(v => v.location?.commit === parent && v.location.field === "message")?.fingerprint).toBe(match(parent, "message")?.fingerprint);
    const home = root + "-home";
    const result = spawnSync(process.execPath, ["--import", "tsx", "src/cli/cli.ts", "--rerail-managed-child", "scan",
      "--repo", root, "--revision", child, "--analysis-scope", "typed", "--rr", policy, "--no-send", "--fail-on-violations", "--json"], {
      env: { ...process.env, RERAIL_HOME: home, RERAIL_CONTENT_STORE_PATH: join(home, "store.sqlite") }, encoding: "utf8",
    });
    expect(result.status, result.stderr).toBe(SCAN_VIOLATIONS_EXIT);
    const json = JSON.parse(result.stdout) as ScanReport;
    expect(json.violations.filter(v => v.ruleId === "locations").map(v => v.fingerprint).sort()).toEqual(rows.map(v => v.fingerprint).sort());
  }, 60_000);

  it("checks for a readable root commit through bound metadata in revision policies", async () => {
    const root = checkout();
    const initial = git(root, "rev-parse", "HEAD");
    git(root, "commit", "--allow-empty", "-qm", "child");
    const policy = join(root, "roots.rerail");
    const missing = "1".repeat(40);
    writeFileSync(policy, `#include "git.rerail"
.policy "roots" revision 1
.decl candidate(repo: symbol, oid: symbol)
candidate(r, c) :- git_source_commit(r, c).
candidate(r, "${missing}") :- git_root_repo(r).
.violation Root(at: span, id: symbol) "{id}"
Root(@place("log",1), c) :- candidate(r, c), !git_parent(r, c, _, _).
`);
    for (const [revision, roots] of [[initial, [initial]], ["HEAD", []]] as const) {
      const report = await scan(root, { revision, analysisScope: "roots", rr: [policy] });
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      expect(report.violations.filter(v => v.ruleId === "roots").map(v => v.message)).toEqual(roots);
    }
  }, 60_000);

  it("reads binary object content from the selected revision through a rule handle", async () => {
    const root = checkout();
    const file = join(root, "example.bin"), policy = join(root, "signature.rerail");
    writeFileSync(file, Buffer.from([0, 255, 19, 37, 65]));
    git(root, "add", "--", "example.bin");
    git(root, "commit", "-qm", "binary signature");
    const oid = git(root, "rev-parse", "HEAD:example.bin");
    const example = readFileSync(resolve("docs/rule-syntax/git.md"), "utf8").split("```rr\n")
      .map(block => block.split("\n```")[0]!).find(block => block.includes(".output signature"))!;
    writeFileSync(policy, example + `
.policy "signature" revision 1
.violation Signature(at: span, bytes: symbol) "{bytes}"
Signature(@place("a.py",1), data) :- signature(data).
.violation Unavailable(at: span, object: symbol, reason: symbol) "{object} {reason}"
Unavailable(@place("a.py",1), id, why) :- git_content_error(_,id,why).
`);
    writeFileSync(file, "working copy");
    const check = async (expected: string) => {
      const report = await scan(root, { revision: "HEAD", analysisScope: "binary-signature", rr: [policy] });
      expect(report.violations.filter(f => f.ruleId === "signature").map(f => f.message), JSON.stringify(report.failures)).toEqual([expected]);
    };
    await check("00ff1325");
    const object = join(root, ".git", "objects", oid.slice(0, 2), oid.slice(2)), moved = object + ".offline";
    renameSync(object, moved);
    try { await check(oid + " missing"); } finally { renameSync(moved, object); }
    await check("00ff1325");
  }, 60_000);

  it("reports completeness for the requested tree and exposes failures for an incomplete walk", async () => {
    const root = checkout();
    const missing = "1".repeat(40);
    const tree = execFileSync("git", ["mktree", "--missing"], {
      cwd: root, input: `040000 tree ${missing}\tunavailable\n`, encoding: "utf8",
    }).trim();
    const policy = join(root, "walk.rerail");
    writeFileSync(policy, `
#include "git.rerail"
.policy "tree-walk" revision 1
git_tree_walk_request(r,t) :- git_source_tree(r,t).
.violation Complete(at: span) "complete tree"
Complete(@place("tree", 1)) :- git_tree_walk_complete(_, _).
.violation Unreadable(at: span, object: symbol) "unreadable tree {object}"
Unreadable(@place("tree", 1), o) :- git_tree_walk_error(_, _, o, _).
`);
    const broken = await scan(root, { revision: tree, analysisScope: "explicit-walk", rr: [policy] });
    expect(broken.status, JSON.stringify(broken.failures)).toBe("completed");
    expect(broken.violations.map(finding => finding.message)).toEqual([`unreadable tree ${missing}`]);
    const complete = await scan(root, { revision: "HEAD", analysisScope: "explicit-walk", rr: [policy] });
    expect(complete.status, JSON.stringify(complete.failures)).toBe("completed");
    expect(complete.violations.map(finding => finding.message)).toEqual(["complete tree"]);
    const rawDirectory = execFileSync("git", ["mktree", "-z", "--missing"], {
      cwd: root, input: Buffer.concat([Buffer.from(`040000 tree ${missing}\t`), Buffer.from([0xfc, 0])]), encoding: "utf8",
    }).trim();
    const raw = await scan(root, { revision: rawDirectory, analysisScope: "explicit-walk", rr: [policy] });
    expect(raw.violations.map(finding => finding.message).sort()).toEqual(
      [`unreadable tree ${rawDirectory}`, `unreadable tree ${missing}`].sort(),
    );
  }, 30_000);

  it("derives public directory placements only for readable trees while keeping errors on the frontier", async () => {
    const root = checkout(), head = git(root, "rev-parse", "HEAD"), missing = "1".repeat(40);
    const blob = git(root, "rev-parse", "HEAD:a.py");
    const leaf = execFileSync("git", ["mktree"], { cwd: root, input: `100644 blob ${blob}\ta.py\n`, encoding: "utf8" }).trim();
    const entries = [["absent", missing], ["left", leaf], ["right", leaf], ["wrong", head]];
    const tree = execFileSync("git", ["hash-object", "--literally", "-t", "tree", "-w", "--stdin"], {
      cwd: root, input: Buffer.concat(entries.flatMap(([name, id]) => [Buffer.from(`40000 ${name}\0`), Buffer.from(id!, "hex")])), encoding: "utf8",
    }).trim();
    const policy = join(root, "directories.rerail");
    writeFileSync(policy, `#include "git.rerail"
.policy "directories" revision 1
git_revision_request(r,"HEAD") :- git_root_repo(r).
git_tree_walk_request(r,t) :- git_source_tree(r,t).
git_tree_walk_request(r,c) :- git_revision(r,"HEAD",c).
.violation Directory(at: span, root: symbol, path: symbol) "{root}/{path}"
Directory(@place("git",1), root, p) :- git_tree_directory(_,root,p,_).
.violation Problem(at: span, root: symbol, id: symbol, reason: symbol) "{root}/{id} {reason}"
Problem(@place("git",1), root, id, reason) :- git_tree_walk_error(_,root,id,reason).
`);
    const result = await scan(root, { revision: tree, analysisScope: "directories", rr: [policy] });
    expect(result.status, JSON.stringify(result.failures)).toBe("completed");
    expect(result.violations.map(v => v.message).sort()).toEqual([
      `${tree}/`, `${tree}/left`, `${tree}/right`, `${tree}/${missing} missing`,
      `${tree}/${head} not-a-tree`, `${head}/${head} not-a-tree`,
    ].sort());
  });

  it("identifies duplicate tree entries and rejects malformed commit metadata at selection", async () => {
    const root = checkout();
    const blob = git(root, "rev-parse", "HEAD:a.py");
    const literal = (kind: string, input: Buffer | string) => execFileSync("git",
      ["hash-object", "-t", kind, "--literally", "-w", "--stdin"], { cwd: root, input, encoding: "utf8" }).trim();
    // Only one target contains NEEDLE. Choosing the clean entry would lose the finding.
    const clean = literal("blob", "x = 1\n");
    const duplicate = literal("tree", Buffer.concat([clean, blob].flatMap(id =>
      [Buffer.from("100644 same.py\0"), Buffer.from(id, "hex")])));
    const source = new (loadNativeBinding().GitRevisionSource)(root, duplicate, "malformed");
    expect(() => source.readDirectory(".")).toThrow(/duplicate entry.*same\.py/u);
    const tree = execFileSync("git", ["mktree"], { cwd: root, input: `040000 tree ${duplicate}\tbad\n`, encoding: "utf8" }).trim();
    const result = await scan(root, { revision: tree, analysisScope: "malformed" });
    expect(result).toMatchObject({ status: "failed", cache: { publication: "aborted" } });
    expect(result.failures).toContainEqual(expect.objectContaining({ path: "bad", message: expect.stringContaining(duplicate) }));
    const commit = literal("commit", `tree ${tree}\n\nmissing signatures\n`);
    await expect(scan(root, { revision: commit, analysisScope: "malformed" })).rejects.toThrow(`malformed Git commit ${commit}`);
    const engine = loadNativeBinding();
    const open = (revision: string) => new engine.GitRevisionSource(root, revision, "malformed");
    const tag = (id: string, kind: string) => literal("tag", `object ${id}\ntype ${kind}\ntag audit\ntagger Test <a@b> 123 +0000\n\nfixture\n`);
    const wrongTag = tag(tree, "commit");
    expect(() => open(tag(wrongTag, "tag"))).toThrow(/declares.*commit, found tree/u);
    expect(open(tag(tree, "tree")).tree).toBe(tree);
    expect(() => open(tag("1".repeat(40), "tree"))).toThrow(/11111111/u);
    for (const expression of [`${commit}^{tree}`, `${commit}:bad`]) {
      expect(() => open(expression)).toThrow(`malformed Git commit ${commit}`);
    }
    const unsorted = literal("tree", Buffer.concat(["z", "a"].flatMap(name => [Buffer.from(`100644 ${name}\0`), Buffer.from(blob, "hex")])));
    expect(() => open(unsorted).readDirectory(".")).toThrow(/entries out of order/u);
    const head = git(root, "rev-parse", "HEAD");
    const makeCommit = (tree: string, parent: string) => literal("commit",
      `tree ${tree}\nparent ${parent}\nauthor Test <a@b> 123 +0000\ncommitter Test <a@b> 123 +0000\n\nlinks\n`);
    const wrongRoot = makeCommit(head, head);
    for (const revision of [wrongRoot, tag(wrongRoot, "commit")]) {
      await expect(scan(root, { revision, analysisScope: "malformed" })).rejects.toThrow(/is commit, expected tree/u);
    }
    const singleEntry = (mode: string, id: string) => literal("tree", Buffer.concat([Buffer.from(`${mode} fake\0`), Buffer.from(id, "hex")]));
    const wrongLinks = [
      `${wrongRoot}^{tree}`, `${makeCommit(tree, tree)}^1`, `${makeCommit(tree, tree)}~1`,
      `${singleEntry("100644", tree)}:fake`, `${singleEntry("040000", head)}:fake/`, `${singleEntry("120000", tree)}:fake`,
    ];
    for (const expression of wrongLinks) expect(() => open(expression)).toThrow(/expected (tree|commit|blob)/u);
    expect(open(`${makeCommit(tree, head)}^1`).commit).toBe(head);
    expect(open(`${singleEntry("040000", tree)}:fake/`).tree).toBe(tree);
    const foreign = "1".repeat(40);
    const gitlink = `${singleEntry("160000", foreign)}:fake`;
    const errors = new Map([
      [`${commit}^{tree}`, "malformed-object"], [`${commit}:bad`, "malformed-object"],
      [`${wrongTag}^{}`, "wrong-object-kind"], [`${unsorted}:a`, "malformed-object"],
      ...wrongLinks.map(expr => [expr, "wrong-object-kind"] as const),
    ]);
    const policy = join(root, "navigation.rerail");
    writeFileSync(policy, `#include "git.rerail"
.policy "malformed-links" revision 1
.violation Error(at: span, exp: symbol, reason: symbol) "{exp} {reason}"
${[...errors.keys(), gitlink].map(expr => `git_revision_request(r, "${expr}") :- git_root_repo(r).`).join("\n")}
Error(@place("git", 1), e, reason) :- git_revision_error(_, e, reason).
.violation Found(at: span, oid: symbol) "foreign {oid}"
Found(@place("git", 1), oid) :- git_revision(_, "${gitlink}", oid).
`);
    const checked = await scan(root, { revision: "HEAD", analysisScope: "malformed", rr: [policy] });
    expect(checked.violations.map(row => row.message).sort()).toEqual([
      ...[...errors].map(([expr, reason]) => `${expr} ${reason}`), `foreign ${foreign}`,
    ].sort());
  });

  it("reads commit metadata with byte header names and returns dates independently of signature text", async () => {
    const root = checkout(), tree = git(root, "rev-parse", "HEAD^{tree}");
    const policy = join(root, "bytes.rerail");
    writeFileSync(policy, `#include "git.rerail"
.policy "commit-bytes" revision 1
git_object_request(r,c) :- git_source_commit(r,c).
.violation Field(at: span, value: symbol) "{value}"
Field(@place("name",1), s) :- git_source_commit(r,c), git_subject(r,c,s).
Field(@place("header",1), n) :- git_header(_,_,0,n,"6f6b").
Field(@place("raw-header",1), n) :- git_header_bytes(_,_,1,n,"76616c").
Field(@place("time",1), role) :- git_signature_time(_,_,role,123,9000).
Field(@place("raw-signature",1), role) :- git_signature_bytes(_,_,role,_).
`);
    for (const role of ["author", "committer"]) {
      const signature = (r: string) => Buffer.concat([Buffer.from(r + " "), r === role ? Buffer.from([0xfc]) : Buffer.from("Test"), Buffer.from(" <a@example.org> 123 +0230\n")]);
      const bytes = Buffer.concat([Buffer.from(`tree ${tree}\n`), signature("author"), signature("committer"),
        Buffer.from("normal ok\nx"), Buffer.from([0xff]), Buffer.from(" val\n\nbyte metadata\n")]);
      const commit = execFileSync("git", ["hash-object", "-t", "commit", "--literally", "-w", "--stdin"], { cwd: root, input: bytes, encoding: "utf8" }).trim();
      expect(git(root, "show", "-s", "--format=%s", commit)).toBe("byte metadata");
      expect(git(root, "show", "-s", "--format=%at %ct", commit)).toBe("123 123");
      git(root, "fsck", "--strict", "--no-reflogs", commit);
      for (const revision of [commit, `${commit}^{/byte metadata}`]) {
        const report = await scan(root, { revision, analysisScope: "bytes", rr: [policy] });
        expect(report.source).toMatchObject({ commit, tree });
        expect(report.status, JSON.stringify(report.failures)).toBe("completed");
        expect(report.violations.map(v => `${v.path} ${v.message}`).sort()).toEqual([
          "header normal", "name byte metadata", "raw-header 78ff", `raw-signature ${role}`, "time author", "time committer",
        ]);
      }
    }
  }, 30_000);

  it("requires a directory for explicit paths ending in a separator or slash dot on both providers", async () => {
    const root = checkout();
    mkdirSync(join(root, "src"));
    writeFileSync(join(root, "src/b.py"), "NEEDLE\n");
    git(root, "add", "src/b.py");
    git(root, "commit", "-qm", "directory");
    const source = new (loadNativeBinding().GitRevisionSource)(root, "HEAD", "paths");
    for (const path of ["a.py/", "a.py/."]) expect(source.containsPath(path)).toBe(false);
    for (const path of ["src/", "src/.", "./"]) expect(source.containsPath(path)).toBe(true);
    expect(source.containsPath("src/../a.py")).toBe(true);
    expect(source.readFile("src/../a.py", 100)).toEqual(source.readFile("a.py", 100));
    expect(source.readFile("src//b.py", 100)).toEqual(source.readFile("src/b.py", 100));
    expect(source.readDirectory("src/")).toEqual(source.readDirectory("src"));
    expect(source.readDirectory("./")).toEqual(source.readDirectory("."));
    expect(source.containsPath("../outside")).toBe(false);
    expect(() => source.readFile("../outside", 100)).toThrow();
    expect(() => source.readDirectory("../outside")).toThrow();
    expect(() => source.readFile("a.py/.", 100)).toThrow();
    expect(() => source.readDirectory("a.py/.")).toThrow();
    for (const limit of [-1, 1.9, 2 ** 32, NaN, Infinity]) {
      expect(() => source.readFile("a.py", limit)).toThrow(/byte limit/u);
    }
    expect(source.readFile("a.py", 0)).toBeNull();
    expect(source.readFile("a.py", 2 ** 32 - 1)).toEqual(readFileSync(join(root, "a.py")));
    for (const input of [{}, { revision: "HEAD", analysisScope: "paths" }]) {
      const paths = ["a.py/", "a.py/.", "src/"];
      const report = await scan(root, { ...input, paths });
      expect(report.status).toBe("completed");
      expect(report.requestedPaths).toEqual(paths);
      expect(report.skippedPaths).toEqual(["a.py/", "a.py/."]);
      expect(report.violations.map(row => row.path)).toEqual(["src/b.py"]);
    }
  }, 30_000);

  it("reports why each explicit Git path was skipped with the blocking entry mode", () => {
    const root = checkout(), home = root + "-home";
    const linkTarget = execFileSync("git", ["hash-object", "-w", "--stdin"], { cwd: root, input: "a.py", encoding: "utf8" }).trim();
    git(root, "update-index", "--add", "--cacheinfo", `120000,${linkTarget},alias.py`);
    git(root, "update-index", "--add", "--cacheinfo", `160000,${git(root, "rev-parse", "HEAD")},vendor`);
    const revision = git(root, "write-tree");
    const expected = [
      { path: "./alias.py", reason: "symlink", mode: 0o120000 },
      { path: "vendor", reason: "gitlink", mode: 0o160000 },
      { path: "absent.py", reason: "absent" },
      { path: "vendor/src.py", reason: "gitlink", mode: 0o160000 },
      { path: "alias.py/child", reason: "symlink", mode: 0o120000 },
      { path: "a.py/", reason: "not-directory", mode: 0o100644 },
      { path: "a.py/child", reason: "not-directory", mode: 0o100644 },
    ];
    const skippedPaths = expected.map(row => row.path);
    const paths = [...skippedPaths, "a.py"];
    const text = execFileSync(process.execPath, ["--import", "tsx", "src/cli/cli.ts", "--rerail-managed-child", "scan",
      "--repo", root, "--revision", revision, "--analysis-scope", "skips", "--json", "--no-send", ...paths.flatMap(path => ["--path", path])], {
      encoding: "utf8", env: { ...process.env, RERAIL_HOME: home, RERAIL_CONTENT_STORE_PATH: join(home, "store.sqlite") },
    });
    const report = JSON.parse(text);
    expect(report).toMatchObject({ status: "completed", failures: [], requestedPaths: paths, paths: ["a.py"], skippedPaths, violations: [{ path: "a.py" }] });
    expect(report.skippedPathDetails).toEqual(expected);
  }, 30_000);

  it("normalizes repository-relative selections before both lookup and rule evaluation", async () => {
    const root = checkout();
    mkdirSync(join(root, "src"));
    writeFileSync(join(root, "src/a.py"), "NEEDLE\n");
    git(root, "add", "--", "src/a.py");
    git(root, "commit", "-qm", "nested file");
    const paths = ["src/../src/a.py", "./src//a.py", "./src/absent", "src/a.py/."];
    for (const input of [{}, { revision: "HEAD", analysisScope: "paths" }]) {
      const report = await scan(root, { ...input, paths });
      expect(report.status).toBe("completed");
      expect(report.paths).toEqual(["src/a.py"]);
      expect(report.requestedPaths).toEqual(paths);
      expect(report.skippedPaths).toEqual(["./src/absent", "src/a.py/."]);
      expect(report.violations.map(v => v.path)).toEqual(["src/a.py"]);
      for (const outside of ["../outside", "src/../../outside", join(root, "src/a.py")]) {
        await expect(scan(root, { ...input, paths: [outside] })).rejects.toThrow(/repository-relative/u);
      }
    }
  });

  it("reports unreadable requested Git paths while scanning the paths it can read", async () => {
    const root = checkout();
    const blob = git(root, "rev-parse", "HEAD:a.py");
    const tree = execFileSync("git", ["mktree", "--missing"], {
      cwd: root, input: `100644 blob ${blob}\ta.py\n040000 tree ${"1".repeat(40)}\tgaps\n`, encoding: "utf8",
    }).trim();
    const report = await scan(root, {
      revision: tree, analysisScope: "paths", paths: ["a.py", "absent.py", "gaps/a.py"],
    });
    expect(report.status).toBe("failed");
    expect(report.skippedPaths).toEqual(["absent.py"]);
    expect(report.skippedPathDetails).toEqual([{ path: "absent.py", reason: "absent" }]);
    expect(report.violations.map(finding => finding.path)).toEqual(["a.py"]);
    expect(report.failures).toEqual([expect.objectContaining({ code: "adapter-error", path: "gaps/a.py" })]);
  });

  it("reports each placement of a missing subtree and keeps findings in readable files", async () => {
    const root = checkout();
    const blob = git(root, "rev-parse", "HEAD:a.py");
    const missing = "1".repeat(40);
    const tree = execFileSync("git", ["mktree", "--missing"], {
      cwd: root,
      input: `100644 blob ${blob}\ta.py\n040000 tree ${missing}\tfirst\n040000 tree ${missing}\tsecond\n`,
      encoding: "utf8",
    }).trim();
    const report = await scan(root, { revision: tree, analysisScope: "partial-tree" });
    expect(report.status).toBe("failed");
    expect(report.violations.map(finding => finding.path)).toEqual(["a.py"]);
    expect(report.failures.map(failure => [failure.path, failure.message])).toEqual([
      ["first", `cannot inventory Git tree ${missing}: missing`],
      ["second", `cannot inventory Git tree ${missing}: missing`],
    ]);
  });
});
