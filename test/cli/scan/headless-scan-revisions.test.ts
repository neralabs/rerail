/**
 * The headless scan (`rerail scan`, src/cli/headless-scan.ts): the Git revisions a scan resolves (refs, reflogs,
 * selectors, upstreams, replacements and the index), and the corrupt or missing objects it meets on the way. One of the
 * files that share the scan's cases with test/cli/headless-scan.test.ts, so that CI's shards run them side by side;
 * what they build together is in ./support/headless-scan.ts.
 */
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, cpSync, existsSync, mkdirSync, readFileSync, realpathSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { deflateSync } from "node:zlib";
import { describe, expect, it, vi } from "vitest";
import { type ScanReport } from "../../../src/cli/headless-scan.js";
import { loadNativeBinding } from "../../../src/engine/index.js";
import { queryContentStore } from "../../support/engine/content-store-query.js";
import { checkout, git, mkdirPrivate, scan, useScanSuite } from "./support/headless-scan.js";

useScanSuite();

describe("headless rerail scan", () => {
  it("publishes an implicit native batch only when its policies and required source reads succeed", async () => {
    const root = checkout(), home = root + "-home", store = join(home, "implicit.sqlite");
    mkdirPrivate(home);
    const engine = loadNativeBinding();
    const good = join(home, "good.rerail"), bad = join(home, "bad.rerail"), metadata = join(home, "metadata.rerail");
    writeFileSync(good, '#include "core.rerail"\n.policy "good" revision 1\n.language python\n.violation V(at: node) "found"\nV(n) :- kind(n,"identifier").\n');
    writeFileSync(bad, '#include "core.rerail"\n#include "python/references.rerail"\n.policy "bad" revision 1\n.language python\n.references {"unknownParameter":true}\n.violation V(at: node) "edge"\nV(n) :- reference_edge(n,_,_).\n');
    writeFileSync(metadata, '#include "git.rerail"\n.policy "metadata" revision 1\n.violation V(at:span) "tree"\nV(@place("git",1)) :- git_source_tree(_,_).\n');
    const evaluate = async (files: string[], view?: InstanceType<typeof engine.GitRevisionSource>) =>
      JSON.parse(await engine.scanRrPoliciesAsync({ paths: files, root, store, output: "" }, undefined, view));
    const manifests = (scope: string) => queryContentStore(store, "SELECT manifest_id FROM analysis_scope_manifest WHERE scope=? ORDER BY manifest_id", [scope]);
    const runs = (scope: string) => queryContentStore(store, "SELECT directory,tree,git_commit FROM analysis_scope_run WHERE scope=? ORDER BY acquisition", [scope]);
    for (const historical of [true, false]) {
      const view = historical ? new engine.GitRevisionSource(root, "HEAD", "autobatch") : undefined;
      const scope = historical ? "named:autobatch" : "cwd:" + root;
      await evaluate([good, bad], view);
      expect(manifests(scope)).toEqual([]);
      expect(runs(scope)).toEqual([]);
      await evaluate([metadata], view);
      expect(runs(scope)).toEqual([historical ? { directory: null, tree: view!.tree, git_commit: view!.commit } : { directory: root, tree: null, git_commit: null }]);
      const published = manifests(scope);
      expect(published.length).toBeGreaterThan(0);
      for (const files of [[good, bad], [bad, good]]) {
        const reports = await evaluate(files, view);
        expect(reports[files.indexOf(good)].diagnostics.length).toBeGreaterThan(0);
        expect(reports[files.indexOf(bad)].error).toContain("unknownParameter");
        expect(manifests(scope)).toEqual(published);
        expect(runs(scope)).toHaveLength(1);
      }
    }
    const blob = git(root, "rev-parse", "HEAD:a.py"), missing = "1".repeat(40);
    const tree = execFileSync("git", ["mktree", "--missing"], { cwd: root, encoding: "utf8",
      input: `100644 blob ${blob}\ta.py\n040000 tree ${missing}\tunreadable\n` }).trim();
    const partial = new engine.GitRevisionSource(root, tree, "partial-batch");
    expect((await evaluate([good], partial))[0].diagnostics.length).toBeGreaterThan(0);
    expect(partial.sourceFailures()).toContainEqual(expect.objectContaining({ path: "unreadable" }));
    expect(manifests("named:partial-batch")).toEqual([]);
    expect(runs("named:partial-batch")).toEqual([]);
    expect((await evaluate([metadata], partial))[0].diagnostics).toHaveLength(1);
    expect(runs("named:partial-batch")).toEqual([{ directory: null, tree, git_commit: null }]);
  }, 60_000);

  it("rechecks loose parent trees and clears repaired errors in a reused revision view", async () => {
    const root = checkout();
    mkdirSync(join(root, "src"));
    writeFileSync(join(root, "src/nested.py"), "nested()\n");
    writeFileSync(join(root, "plain.py"), "plain()\n");
    git(root, "add", "src/nested.py", "plain.py");
    git(root, "commit", "-qm", "two readable files");
    const home = `${root}-home`;
    mkdirPrivate(home);
    const policy = join(home, "calls.rerail");
    writeFileSync(policy, `
#include "core.rerail"
.policy "calls" revision 1
.language python
.violation Call(at: node) "call"
Call(n) :- kind(n, "call").
`);
    const engine = loadNativeBinding();
    const source = new engine.GitRevisionSource(root, "HEAD", "repair");
    const store = join(home, "content.sqlite");
    let sequence = 0;
    const evaluate = async (): Promise<string[]> => {
      const [report] = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [policy], root, store, output: join(home, `output-${sequence++}`) }, undefined, source));
      return report.diagnostics.map((finding: { path: string }) => finding.path).sort();
    };
    const corrupt = (revision: string, bad: string) => {
      const oid = git(root, "rev-parse", revision);
      const path = join(root, ".git", "objects", oid.slice(0, 2), oid.slice(2));
      const original = readFileSync(path);
      chmodSync(path, 0o644);
      writeFileSync(path, deflateSync(Buffer.from(bad)));
      return () => writeFileSync(path, original);
    };

    expect(await evaluate()).toEqual(["plain.py", "src/nested.py"]);
    const restoreTree = corrupt("HEAD:src", "tree 0\0");
    expect(() => source.readFile("src/nested.py", 100)).toThrow(/checksum/u);
    expect(await evaluate()).toEqual(["plain.py"]);
    expect(source.sourceFailures()).toEqual([expect.objectContaining({ path: "src" })]);
    restoreTree();
    expect(source.readDirectory("src")).toEqual([expect.objectContaining({ name: "nested.py" })]);
    expect(source.sourceFailures()).toEqual([]);
    expect(await evaluate()).toEqual(["plain.py", "src/nested.py"]);
    expect(source.sourceFailures()).toEqual([]);

    const restoreBlob = corrupt("HEAD:src/nested.py", "blob 1\0x");
    expect(await evaluate()).toEqual(["plain.py"]);
    expect(source.sourceFailures()).toEqual([expect.objectContaining({ path: "src/nested.py" })]);
    restoreBlob();
    expect(source.readFile("src/nested.py", 100)?.toString()).toBe("nested()\n");
    expect(source.sourceFailures()).toEqual([]);
    expect(await evaluate()).toEqual(["plain.py", "src/nested.py"]);
    expect(source.sourceFailures()).toEqual([]);
  });

  it.each(["commit", "tag"])("rejects a selected Git %s with a mismatched checksum", async kind => {
    const root = checkout();
    if (kind === "tag") git(root, "tag", "-am", "audit tag", "selected");
    const revision = kind === "tag" ? "selected" : "HEAD";
    const oid = git(root, "rev-parse", revision);
    const object = join(root, ".git", "objects", oid.slice(0, 2), oid.slice(2));
    expect((await scan(root, { revision, analysisScope: "selection" })).status).toBe("completed");
    const old = execFileSync("git", ["cat-file", kind, oid], { cwd: root });
    const body = Buffer.concat([old, Buffer.from("\nchanged message\n")]);
    rmSync(object);
    writeFileSync(object, deflateSync(Buffer.concat([Buffer.from(`${kind} ${body.length}\0`), body])));
    await expect(scan(root, { revision, analysisScope: "selection" })).rejects.toThrow(/Git object checksum failed/u);
  });

  it.skipIf(process.platform === "win32")("rechecks packed trees after corruption and restoration in the same revision view", () => {
    const root = checkout();
    mkdirSync(join(root, "src"));
    writeFileSync(join(root, "src", "nested.py"), "nested = 1\n");
    git(root, "add", "src");
    git(root, "commit", "-qm", "nested source");
    const tree = git(root, "rev-parse", "HEAD:src");
    const objects = join(root, ".git", "objects");
    const base = join(objects, "pack", "test-tree");
    const hash = execFileSync("git", ["pack-objects", base], { cwd: root, input: `${tree}\n`, encoding: "utf8" }).trim();
    const pack = `${base}-${hash}.pack`;
    const index = `${base}-${hash}.idx`;
    const row = git(root, "verify-pack", "-v", index).split("\n").find(line => line.startsWith(tree))!;
    const good = readFileSync(pack);
    let payload = Number(row.split(/\s+/u)[4]);
    while ((good[payload++]! & 128) !== 0) { /* Skip the entry header. */ }
    const broken = Buffer.from(good);
    broken[payload] = 0; // Invalid Zlib header.
    rmSync(join(objects, tree.slice(0, 2), tree.slice(2)));
    const source = new (loadNativeBinding().GitRevisionSource)(root, "HEAD", "warm-pack");
    const entries = [{ name: "nested.py", mode: 0o100644 }];
    expect(source.readDirectory("src")).toEqual(entries);

    chmodSync(pack, 0o644);
    writeFileSync(pack, broken);
    expect(() => source.readDirectory("src")).toThrow(/pack entry|decompress|checksum/iu);
    writeFileSync(`${pack}.replacement`, good);
    renameSync(`${pack}.replacement`, pack);
    expect(source.readDirectory("src")).toEqual(entries);
  });

  it.each(["loose", "packed"])("rejects revision expressions redirected by a corrupt %s object", async storage => {
    const root = checkout();
    const first = git(root, "rev-parse", "HEAD");
    const tree = git(root, "rev-parse", "HEAD^{tree}");
    const other = git(root, "commit-tree", tree, "-m", "unrelated root");
    git(root, "commit", "--allow-empty", "-qm", "current commit");
    git(root, "tag", "-am", "selects the first commit", "selected", first);
    const objects = join(root, ".git", "objects");
    const revisions = new Map([
      ["HEAD^", first], ["HEAD~1", first], ["selected^{}", first], ["HEAD^{tree}", tree],
      ["HEAD^{/seed}", first], ["HEAD:a.py", git(root, "rev-parse", "HEAD:a.py")],
    ]);
    const source = loadNativeBinding().GitRevisionSource;
    const policy = join(root, "expressions.rerail");
    writeFileSync(policy, `
#include "git.rerail"
.policy "expressions" revision 1
.violation Resolved(at: span, expression: symbol, oid: symbol) "{expression} {oid}"
.violation Unreadable(at: span, expression: symbol) "{expression}"
${[...revisions.keys()].map(expr => `git_revision_request(r, "${expr}") :- git_root_repo(r).`).join("\n")}
Resolved(@place("git", 1), e, o) :- git_revision(_, e, o).
Unreadable(@place("git", 1), e) :- git_revision_error(_, e, _).
`);
    const options = { revision: first, analysisScope: "expressions", rr: [policy] };
    const evaluate = async () => (await scan(root, options)).violations.map(finding => finding.message).sort();
    const resolved = [...revisions].map(([expr, oid]) => `${expr} ${oid}`).sort();
    expect(await evaluate()).toEqual(resolved);
    const replaced = (kind: string, revision: string) => {
      const oid = git(root, "rev-parse", revision);
      const old = execFileSync("git", ["cat-file", kind, oid], { cwd: root });
      const body = Buffer.from(old.toString().replace(first, other));
      expect(body.equals(old)).toBe(false);
      const loose = join(objects, oid.slice(0, 2), oid.slice(2));
      if (storage === "loose") {
        const saved = readFileSync(loose);
        chmodSync(loose, 0o644);
        writeFileSync(loose, deflateSync(Buffer.concat([Buffer.from(`${kind} ${body.length}\0`), body])));
        return () => writeFileSync(loose, saved);
      }
      const base = join(objects, "pack", `corrupt-${kind}`);
      const suffix = execFileSync("git", ["-c", "pack.compression=0", "pack-objects", base], {
        cwd: root, input: `${oid}\n`, encoding: "utf8",
      }).trim();
      const pack = `${base}-${suffix}.pack`;
      const row = git(root, "verify-pack", "-v", `${base}-${suffix}.idx`).split("\n")
        .find(line => line.startsWith(oid))!;
      const [, , , size, start] = row.split(/\s+/u).map(Number);
      const saved = readFileSync(pack);
      let payload = start!;
      while ((saved[payload++]! & 128) !== 0) { /* Skip the entry header. */ }
      const compressed = deflateSync(body, { level: 0 });
      expect(payload + compressed.length).toBe(start! + size!);
      const altered = Buffer.from(saved);
      compressed.copy(altered, payload);
      chmodSync(pack, 0o644);
      writeFileSync(pack, altered);
      rmSync(loose);
      return () => writeFileSync(pack, saved);
    };
    const restoreCommit = replaced("commit", "HEAD");
    const restoreTag = replaced("tag", "selected");
    for (const revision of revisions.keys()) {
      expect(() => new source(root, revision, "expressions")).toThrow(/Git object checksum failed/u);
    }
    expect(await evaluate()).toEqual([...revisions.keys()].sort());
    restoreTag();
    restoreCommit();
    expect(await evaluate()).toEqual(resolved);
  }, 30_000);

  it("matches Git's choice among equally recent message matches across refs and HEAD", async () => {
    const root = checkout(), tree = git(root, "rev-parse", "HEAD^{tree}");
    const ids = ["alpha", "beta", "gamma"].map(word => execFileSync("git", [
      "-c", "user.name=Test", "-c", "user.email=t@example.test", "commit-tree", tree, "-m", "tie " + word,
    ], {
      cwd: root, encoding: "utf8",
      env: { ...process.env, GIT_AUTHOR_DATE: "2025-03-03T00:00:00Z", GIT_COMMITTER_DATE: "2025-03-03T00:00:00Z" },
    }).trim());
    git(root, "branch", "a", ids[0]!);
    git(root, "branch", "b", ids[1]!);
    git(root, "tag", "latest-ref", ids[2]!);
    git(root, "pack-refs", "--all");
    const expressions = [":/tie", ":/tie (alpha|gamma)", ":/tie beta", "b^{/tie}"];
    const policy = join(root, "equal-time.rerail");
    writeFileSync(policy, `#include "git.rerail"
.policy "equal-time" revision 1
.violation Match(at: span, expression: symbol, object: symbol) "{expression} {object}"
${expressions.map(expr => `git_revision_request(r, ${JSON.stringify(expr)}) :- git_root_repo(r).`).join("\n")}
Match(@place("git",1), expr, object) :- git_revision(_,expr,object).
`);
    const Source = loadNativeBinding().GitRevisionSource;
    for (const head of ["b", ids[0]!]) {
      git(root, "checkout", "--quiet", head);
      const expected = expressions.map(expr => git(root, "rev-parse", "--verify", expr));
      expect(expressions.map(expr => new Source(root, expr, "tie").commit)).toEqual(expected);
      const report = await scan(root, { rr: [policy] });
      expect(report.failures).toEqual([]);
      expect(report.violations.map(row => row.message).sort()).toEqual(expressions.map((expr, i) => expr + " " + expected[i]).sort());
    }
  });

  it("resolves refs, IDs, reflogs and index entries through the same rule relation", async () => {
    const root = checkout();
    mkdirSync(join(root, "src"));
    writeFileSync(join(root, "src", "nested.py"), "nested = 1\n");
    git(root, "add", "src");
    git(root, "commit", "-qm", "second commit");
    git(root, "tag", "-am", "annotated release", "release");
    git(root, "pack-refs", "--all");
    git(root, "checkout", "--quiet", "--detach", "HEAD");
    const short = git(root, "rev-parse", "--short", "HEAD");
    const invalidExpressions = ["HEAD:./a.py/", `z-g${short}`, `release-1-g${short}-dirty`, `${short}-dirty`];
    const expressions = [
      short, "@", "main", "HEAD@{1}", "@{0}", "@{1}", "HEAD:src/", "HEAD^{/}", "release", "release^{}", ":a.py", ":./a.py",
      "HEAD:./src", ":/seed", "HEAD^{/^seed}", ":/^(seed|missing)", "HEAD^{/!-^second}", `release-1-g${short}`,
    ];
    const policy = join(root, "refs.rerail");
    writeFileSync(policy, `
#include "git.rerail"
.policy "refs" revision 1
.violation Resolved(at: span, expression: symbol, oid: symbol) "{expression} {oid}"
${[...expressions, ...invalidExpressions].map(expr => `git_revision_request(r, "${expr}") :- git_root_repo(r).`).join("\n")}
Resolved(@place("git", 1), e, o) :- git_revision(_, e, o).
`);
    const report = await scan(root, { rr: [policy] });
    expect(report.status).toBe("completed");
    expect(report.violations.map(finding => finding.message).sort()).toEqual(
      expressions.map(expr => `${expr} ${git(root, "rev-parse", "--verify", expr)}`).sort(),
    );
    for (const [revision, field] of [["HEAD:src/", "tree"], ["HEAD^{/}", "commit"], ["@{0}", "commit"], ["@{1}", "commit"]] as const) {
      const selected = await scan(root, { revision, analysisScope: "expressions" });
      expect(selected.source?.[field]).toBe(git(root, "rev-parse", "--verify", revision));
    }
    const nested = new (loadNativeBinding().GitRevisionSource)(join(root, "src"), "HEAD:./", "expressions");
    expect(nested.readFile("nested.py", 100)?.toString()).toBe("nested = 1\n");
    for (const [revision, field] of [["HEAD:./", "tree"], ["HEAD^{/^seed}", "commit"], [":/^seed", "commit"]] as const) {
      const selected = await scan(join(root, "src"), { revision, analysisScope: "expressions" });
      expect(selected.source?.[field]).toBe(git(join(root, "src"), "rev-parse", "--verify", revision));
    }
    const expected = git(root, "rev-parse", "main");
    writeFileSync(join(root, ".git/HEAD"), "1".repeat(40) + "\n");
    expect(git(root, "rev-parse", "--verify", ":/second")).toBe(expected);
    expect(new (loadNativeBinding().GitRevisionSource)(root, ":/second", "expressions").commit).toBe(expected);
  }, 30_000);

  it("resolves push selectors against the configured local tracking destinations", async () => {
    const root = checkout(), upstream = git(root, "rev-parse", "HEAD");
    git(root, "commit", "--allow-empty", "-qm", "fork tip");
    const fork = git(root, "rev-parse", "HEAD");
    for (const [remote, tip] of [["origin", upstream], ["fork", fork]] as const) {
      git(root, "remote", "add", remote, "../" + remote);
      git(root, "update-ref", `refs/remotes/${remote}/main`, tip);
    }
    git(root, "config", "branch.main.remote", "origin");
    git(root, "config", "branch.main.merge", "refs/heads/main");
    git(root, "config", "branch.main.pushRemote", "fork");
    const Source = loadNativeBinding().GitRevisionSource;
    const compare = (expr: string) => {
      const expected = spawnSync("git", ["rev-parse", "--verify", "--quiet", expr], { cwd: root, encoding: "utf8" });
      expect(expected.error).toBeUndefined();
      const read = () => new Source(root, expr, "push").commit;
      if (expected.status === 0) expect(read(), expr).toBe(expected.stdout.trim());
      else expect(read, expr).toThrow();
    };
    const query = join(root, "push.rerail");
    writeFileSync(query, `#include "git.rerail"
.policy "push" revision 1
.violation Seen(at: span, result: symbol) "{result}"
git_revision_request(r,"@{push}") :- git_root_repo(r).
Seen(@place("git",1),c) :- git_revision(_,"@{push}",c).
Seen(@place("git",1),reason) :- git_revision_error(_,"@{push}",reason).
`);
    for (const [mode, result] of [["simple", "invalid-revision"], ["current", fork], ["upstream", upstream]] as const) {
      git(root, "config", "push.default", mode);
      for (const expr of ["@{push}", "main@{push}", "@{upstream}"]) compare(expr);
      const report = await scan(root, { rr: [query] });
      expect(report.failures).toEqual([]);
      expect(report.violations.map(row => row.message)).toEqual([result]);
    }
    for (const mode of ["nothing", "matching"]) {
      git(root, "config", "push.default", mode);
      compare("@{push}");
    }
    git(root, "config", "push.default", "simple");
    git(root, "config", "branch.main.pushRemote", "origin");
    compare("@{push}");
    git(root, "config", "branch.main.pushRemote", "fork");
    git(root, "config", "remote.fork.push", "refs/heads/main:refs/heads/main");
    compare("@{push}");
    git(root, "config", "--unset", "remote.fork.push");
    git(root, "config", "remote.fork.mirror", "true");
    compare("@{push}");
  }, 30_000);

  it("resolves the first local upstream and validates push configuration when resolving revisions", async () => {
    const root = checkout(), home = root + "-home", engine = loadNativeBinding(), peer = git(root, "rev-parse", "HEAD");
    mkdirPrivate(home);
    git(root, "branch", "peer");
    git(root, "commit", "--allow-empty", "-qm", "main moved");
    const main = git(root, "rev-parse", "HEAD");
    git(root, "remote", "add", "origin", "../offline");
    git(root, "update-ref", "refs/remotes/origin/peer", main);
    git(root, "update-ref", "refs/remotes/origin/main", peer);
    git(root, "config", "push.default", "upstream");
    git(root, "config", "branch.main.remote", ".");
    git(root, "config", "branch.main.merge", "refs/heads/peer");
    git(root, "config", "--add", "branch.main.merge", "refs/heads/main");
    const pinned = new engine.GitRevisionSource(root, "HEAD", "tracking");
    const file = join(home, "upstream.rerail");
    writeFileSync(file, `#include "git.rerail"
.policy "upstream" revision 1
.violation Seen(at:span,e:symbol,c:symbol) "{e} {c}"
git_revision_request(r,"@{u}") :- git_root_repo(r).
git_revision_request(r,"@{push}") :- git_root_repo(r).
Seen(@place("git",1),e,c) :- git_revision(_,e,c).
Seen(@place("git",1),e,"error") :- git_revision_error(_,e,_).
`);
    const compare = async () => {
      const messages: string[] = [];
      for (const e of ["@{u}", "@{push}", "HEAD", "HEAD^{tree}"]) {
        const result = spawnSync("git", ["rev-parse", "--verify", e], { cwd: root, encoding: "utf8" });
        expect(result.error).toBeUndefined();
        const select = () => new engine.GitRevisionSource(root, e, "tracking");
        if (result.status === 0) {
          const source = select();
          expect(source.commit ?? source.tree, e).toBe(result.stdout.trim());
        } else { expect(select, e).toThrow(); }
        if (e.startsWith("@")) messages.push(e + " " + (result.status === 0 ? result.stdout.trim() : "error"));
      }
      const [report] = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [file], root, store: join(home, "store.sqlite"), output: "" }, undefined, pinned));
      expect(report.error).toBeUndefined();
      expect(report.diagnostics.map((d: {message: string}) => d.message).sort()).toEqual(messages.sort());
    };
    expect(git(root, "rev-parse", "@{u}")).toBe(peer);
    await compare();
    git(root, "config", "branch.main.remote", "origin");
    expect(git(root, "rev-parse", "@{u}")).toBe(main);
    await compare();
    git(root, "config", "push.default", "CURRENT");
    await compare();
    git(root, "config", "--add", "push.default", "simple");
    await compare();
    git(root, "config", "--replace-all", "push.default", "upstream");
    await compare();
  }, 30_000);

  it("compares previous-branch reflogs and ambiguous tree paths with Git", async () => {
    const root = checkout();
    mkdirSync(join(root, "src", "two..dots"), { recursive: true });
    writeFileSync(join(root, "src", "two..dots", "a.py"), "a = 1\n");
    git(root, "add", "src");
    git(root, "commit", "-qm", "tree paths");
    git(root, "checkout", "-qb", "other");
    git(root, "commit", "--allow-empty", "-qm", "other branch");
    const expressions = ["@{-1}@{0}", "@{-1}@{1}", "@{-1}@{0}^", "@{-1}@{0}@{0}",
      "HEAD:./src/..", "HEAD:./src/../", "HEAD:./absent/..", "HEAD:src/two..dots"];
    const expected = (cwd: string, expr: string): string | null => {
      const result = spawnSync("git", ["rev-parse", "--verify", "--quiet", expr], { cwd, encoding: "utf8" });
      expect(result.error).toBeUndefined();
      expect([0, 1, 128]).toContain(result.status);
      return result.status === 0 ? result.stdout.trim() : null;
    };
    const Source = loadNativeBinding().GitRevisionSource;
    const policy = join(root, "selectors.rerail");
    writeFileSync(policy, `
#include "git.rerail"
.policy "selectors" revision 1
.violation Selected(at: span, expression: symbol, result: symbol) "{expression} {result}"
${expressions.map(expr => `git_revision_request(r, "${expr}") :- git_root_repo(r).`).join("\n")}
Selected(@place("git", 1), e, o) :- git_revision(_, e, o).
Selected(@place("git", 1), e, "error") :- git_revision_error(_, e, _).
`);
    const check = async () => {
      const report = await scan(root, { rr: [policy] });
      expect(report.status).toBe("completed");
      expect(report.violations.map(v => v.message).sort()).toEqual(
        expressions.map(expr => `${expr} ${expected(root, expr) ?? "error"}`).sort(),
      );
      for (const cwd of [root, join(root, "src")]) {
        for (const expr of expressions) {
          const wanted = expected(cwd, expr);
          const select = () => new Source(root, expr, "selectors", cwd);
          if (wanted === null) expect(select, expr).toThrow();
          else {
            const view = select();
            expect(view.commit ?? view.tree, expr).toBe(wanted);
          }
        }
      }
    };
    expect(expected(root, "@{-1}@{0}")).toBe(git(root, "rev-parse", "main"));
    expect(expected(root, "HEAD:./src/..")).toBeNull();
    expect(expected(join(root, "src"), "HEAD:./src/..")).toBe(git(root, "rev-parse", "HEAD:src"));
    await check();
    git(root, "checkout", "--quiet", "--detach", "HEAD^");
    git(root, "checkout", "--quiet", "other");
    expect(expected(root, "@{-1}@{0}")).toBeNull();
    await check();
  }, 30_000);

  it("reads physical objects and explicitly addresses replacements in both interfaces", async () => {
    const root = checkout();
    const original = git(root, "rev-parse", "HEAD");
    writeFileSync(join(root, "a.py"), "clean = 1\n");
    git(root, "commit", "-qam", "replacement");
    const replacement = git(root, "rev-parse", "HEAD");
    git(root, "replace", original, replacement);
    const selector = `refs/replace/${original}`;
    const policy = join(root, "physical.rerail");
    writeFileSync(policy, `
#include "git.rerail"
.policy "physical" revision 1
.violation Message(at: span, expr: symbol, message: symbol) "{expr} {message}"
git_revision_request(r, "${original}") :- git_root_repo(r).
git_revision_request(r, "${selector}") :- git_root_repo(r).
git_object_request(r, o) :- git_revision(r, _, o).
Message(@place("git", 1), expr, msg) :- git_revision(r, expr, o), git_subject(r, o, msg).
`);
    const resolved = await scan(root, { revision: original, analysisScope: "replace", rr: [policy] });
    expect(resolved.violations.map(v => v.message).sort()).toEqual([`${original} seed`, `${selector} replacement`].sort());
    expect((await scan(root, { revision: original, analysisScope: "replace" })).violations.map(v => v.path)).toEqual(["a.py"]);
    expect((await scan(root, { revision: selector, analysisScope: "replace" })).violations).toEqual([]);
  });

  it("finds a commit past an unreadable blob tag and retracts a legacy answer for a damaged commit", async () => {
    const root = checkout();
    const first = git(root, "rev-parse", "HEAD");
    git(root, "commit", "--allow-empty", "-qm", "second");
    const blob = execFileSync("git", ["hash-object", "-w", "--stdin"], { cwd: root, input: "other", encoding: "utf8" }).trim();
    git(root, "tag", "unrelated", blob);
    const damage = (id: string) => {
      const file = join(root, ".git/objects", id.slice(0, 2), id.slice(2));
      const saved = readFileSync(file);
      chmodSync(file, 0o644);
      writeFileSync(file, deflateSync(Buffer.from("blob 1\0x")));
      return () => writeFileSync(file, saved);
    };
    const policy = join(root, "damage.rerail");
    writeFileSync(policy, `
#include "git.rerail"
.policy "damage" revision 1
.violation Found(at: span) "found"
.violation Commit(at: span) "commit"
.violation Broken(at: span, oid: symbol) "{oid}"
git_revision_request(r, ":/second") :- git_root_repo(r).
git_object_request(r, "${first}") :- git_root_repo(r).
git_object_request(r, "${blob}") :- git_root_repo(r).
Found(@place("git", 1)) :- git_revision(_, ":/second", _).
Commit(@place("git", 1)) :- git_root_repo(_), @git_commit("${first}") = 1.
Broken(@place("git", 1), o) :- git_object_error(_, o, "unreadable").
`);
    const evaluate = async () => (await scan(root, { rr: [policy], revision: "HEAD", analysisScope: "damage" })).violations.map(v => v.message).sort();
    expect(await evaluate()).toEqual(["commit", "found"]);
    const restoreTagTarget = damage(blob);
    expect(await evaluate()).toEqual([blob, "commit", "found"].sort());
    const selected = await scan(root, { revision: ":/second", analysisScope: "damage" });
    expect(selected.source?.commit).toBe(git(root, "rev-parse", "HEAD"));
    const restoreCommit = damage(first);
    expect(await evaluate()).toEqual([blob, first, "found"].sort());
    restoreTagTarget();
    restoreCommit();
    expect(await evaluate()).toEqual(["commit", "found"]);
  });

  it("continues a message search through readable history after a missing parent", () => {
    const root = checkout();
    const missing = "1".repeat(40);
    const tree = git(root, "rev-parse", "HEAD^{tree}");
    const signature = "Test <a@b> 2147483647 +0000";
    const broken = execFileSync("git", ["hash-object", "-w", "-t", "commit", "--stdin"], {
      cwd: root, input: `tree ${tree}\nparent ${missing}\nauthor ${signature}\ncommitter ${signature}\n\nincomplete\n`, encoding: "utf8",
    }).trim();
    git(root, "update-ref", "refs/heads/incomplete", broken);
    const open = (expr: string) => new (loadNativeBinding().GitRevisionSource)(root, expr, "history");
    expect(open(":/seed").commit).toBe(git(root, "rev-parse", "--verify", ":/seed"));
    expect(() => open(":/unmatched")).toThrow(missing);
  });

  it("matches Git on readable history when enumerating another loose ref fails", async () => {
    const root = checkout();
    writeFileSync(join(root, ".git/refs/heads/aaa-broken"), "invalid ref bytes\n");
    const expected = git(root, "rev-parse", "--verify", ":/seed");
    const open = (expression: string) => new (loadNativeBinding().GitRevisionSource)(root, expression, "ref-errors");
    expect(open(":/seed").commit).toBe(expected);
    expect(() => open(":/absent")).toThrow(/ref|reference/iu);
    const policy = join(root, "ref-errors.rerail");
    writeFileSync(policy, `#include "git.rerail"
.policy "ref-errors" revision 1
.violation Found(at: span, oid: symbol) "{oid}"
git_revision_request(r, ":/seed") :- git_root_repo(r).
Found(@place("git", 1), oid) :- git_revision(_, ":/seed", oid).
`);
    const report = await scan(root, { revision: expected, analysisScope: "ref-errors", rr: [policy] });
    expect(report.status).toBe("completed");
    expect(report.violations.map(v => v.message)).toEqual([expected]);
  });

  it("reports distinct revision error facts for missing names, wrong kinds and corruption", async () => {
    const root = checkout();
    const blob = git(root, "rev-parse", "HEAD:a.py");
    git(root, "tag", "-am", "corrupt policy tag", "broken");
    const tag = git(root, "rev-parse", "broken");
    const object = join(root, ".git", "objects", tag.slice(0, 2), tag.slice(2));
    chmodSync(object, 0o644);
    writeFileSync(object, deflateSync(Buffer.from("blob 4\0oops")));
    const literalTree = (bytes: Buffer) => execFileSync("git", ["hash-object", "--literally", "-w", "-t", "tree", "--stdin"], {
      cwd: root, input: bytes, encoding: "utf8",
    }).trim();
    const malformed = literalTree(Buffer.from("absent entry terminator"));
    const gitlink = literalTree(Buffer.concat([Buffer.from("160000 link\0"), Buffer.from(git(root, "rev-parse", "HEAD^{tree}"), "hex")]));
    const errors = new Map([
      [`${gitlink}:link/a.py`, "wrong-object-kind"],
      [`${malformed}:a.py`, "malformed-object"],
      ["mian", "missing-revision"],
      [`${blob}^{tree}`, "wrong-object-kind"],
      ["broken^{}", "corrupt-object"],
    ]);
    const policy = join(root, "revision-errors.rerail");
    writeFileSync(policy, `
#include "git.rerail"
.policy "revision-errors" revision 1
.violation Error(at: span, expression: symbol, reason: symbol) "{expression} {reason}"
${[...errors.keys()].map(expr => `git_revision_request(r, "${expr}") :- git_root_repo(r).`).join("\n")}
Error(@place("git", 1), e, k) :- git_revision_error(_, e, k).
`);
    const report = await scan(root, { rr: [policy] });
    expect(report.status).toBe("completed");
    expect(report.violations.map(finding => finding.message).sort()).toEqual(
      [...errors].map(([expr, reason]) => `${expr} ${reason}`).sort(),
    );
    await expect(scan(root, { rulesRef: "broken" })).rejects.toThrow(/--rules-ref broken.*Git object checksum failed/u);
  });

  it("uses Git byte names for selection before reporting names with invalid UTF-8", async () => {
    const root = checkout();
    const withByteName = (tree: string, suffix: string, blob: string): string => {
      const listed = execFileSync("git", ["ls-tree", "-z", tree], { cwd: root });
      const input = Buffer.concat([listed, Buffer.from(`100644 blob ${blob}\t`), Buffer.from([0xff]), Buffer.from(`${suffix}\0`)]);
      return execFileSync("git", ["mktree", "-z"], { cwd: root, input, encoding: "utf8" }).trim();
    };
    const blob = git(root, "rev-parse", "HEAD:a.py");
    const revision = withByteName("HEAD", ".py", blob);
    const options = { revision, analysisScope: "bytes" };
    const selected = await scan(root, { ...options, paths: ["a.py"] });
    expect(selected).toMatchObject({ status: "completed", paths: ["a.py"], failures: [] });
    expect(selected.violations.map(finding => finding.path)).toEqual(["a.py"]);

    const all = await scan(root, options);
    expect(all.status).toBe("failed");
    expect(all.violations.map(finding => finding.path)).toEqual(["a.py"]);
    expect(all.failures).toEqual([expect.objectContaining({ path: "[hex:ff2e7079]", message: "Git path has invalid UTF-8" })]);

    const mktree = (input: string) => execFileSync("git", ["mktree"], { cwd: root, input, encoding: "utf8" }).trim();
    const refWith = (suffix: string) => {
      const rules = withByteName("HEAD:.rerail/rules", suffix, blob);
      const rerail = mktree(`040000 tree ${rules}\trules\n`);
      const tree = mktree(`040000 tree ${rerail}\t.rerail\n100644 blob ${blob}\ta.py\n`);
      return git(root, "commit-tree", tree, "-m", "byte name near the policies");
    };
    const source = { revision: "HEAD", analysisScope: "bytes" };
    const unrelated = await scan(root, { ...source, rulesRef: refWith(".txt") });
    expect(unrelated).toMatchObject({ status: "completed", failures: [] });
    expect(unrelated.violations.map(finding => finding.path)).toEqual(["a.py"]);
    const selectedPolicy = await scan(root, { ...source, rulesRef: refWith(".rerail") });
    expect(selectedPolicy.status).toBe("failed");
    expect(selectedPolicy.violations.map(finding => finding.path)).toEqual(["a.py"]);
    const policyName = "ff" + Buffer.from(".rerail").toString("hex");
    expect(selectedPolicy.failures).toEqual([expect.objectContaining({
      path: expect.stringMatching(new RegExp(`\\.rerail/rules/\\[hex:${policyName}\\]$`, "u")),
      pathIdentity: { encoding: "hex", value: Buffer.from(".rerail/rules/").toString("hex") + policyName },
      message: "Git policy name has invalid UTF-8",
    })]);
  });

  it("joins Git findings and failures to distinct raw names with the same display path", async () => {
    const root = checkout(), name = "[hex:ff2e7079]", bytes = Buffer.from("ff2e7079", "hex");
    const blob = git(root, "rev-parse", "HEAD:a.py");
    const tree = (names: [string, Buffer][]) => execFileSync("git", ["mktree", "-z"], {
      cwd: root, input: Buffer.concat(names.flatMap(([header, path]) => [Buffer.from(header + "\t"), path, Buffer.of(0)])),
      encoding: "utf8",
    }).trim();
    const files: [string, Buffer][] = [[`100644 blob ${blob}`, Buffer.from(name)], [`100644 blob ${blob}`, bytes]];
    const directory = "nested";
    const revision = tree([...files, [`040000 tree ${tree(files)}`, Buffer.from(directory)], [`100644 blob ${blob}`, Buffer.from("a.py")]]);
    const rr = join(root, "paths.rerail");
    writeFileSync(rr, `#include "git.rerail"
.policy "paths" revision 1
.violation File(at: span) "text entry"
git_tree_walk_request(r, t) :- git_source_tree(r, t).
File(@place(p, 1)) :- git_source_tree(r, t), git_tree_file(r, t, p, _, _).
`);
    const parse = join(root, "parse.rerail");
    writeFileSync(parse, '.policy "parse" revision 1\n.language python\n.violation Id(at: node) "id"\nId(n) :- kind(n, "identifier").\n');
    const report = await scan(root, { revision, analysisScope: "names", rr: [rr, parse] });
    expect(report.status).toBe("failed");
    const engine = loadNativeBinding();
    const view = new engine.GitRevisionSource(root, revision, "names");
    const nativeReports = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [rr, parse], root, store: ":memory:", output: "" }, undefined, view));
    const nativeFailures = view.sourceFailures();
    for (const parent of ["", directory]) {
      const prefix = parent && parent + "/";
      const display = prefix + name;
      const matches = report.violations.filter(v => v.path === display);
      const failed = report.failures.filter(f => f.path === display);
      expect(matches.map(v => v.pathIdentity)).toEqual([{ encoding: "utf8", value: display }]);
      expect(failed.map(f => f.pathIdentity)).toEqual([{ encoding: "hex", value: Buffer.from(prefix).toString("hex") + bytes.toString("hex") }]);
      expect(nativeReports[0].diagnostics).toContainEqual(expect.objectContaining({ path: display, pathIdentity: matches[0]!.pathIdentity }));
      expect(nativeFailures).toContainEqual(expect.objectContaining({ path: display, pathIdentity: failed[0]!.pathIdentity }));
      const entries = view.readDirectory(parent || ".")!;
      for (const row of [...matches, ...failed]) {
        const { encoding, value } = row.pathIdentity!;
        const full = Buffer.from(value, encoding);
        const rawName = full.subarray(Buffer.byteLength(prefix));
        const found = entries.filter(entry => (entry.nameBytes ?? Buffer.from(entry.name!)).equals(rawName));
        expect(found).toHaveLength(1);
        expect(found[0]!.name ?? null).toBe(encoding === "hex" ? null : name);
      }
    }
  }, 30_000);

  it("joins Git history across worktrees and moves while resolving HEAD in the selected worktree", async () => {
    const root = checkout(), home = root + "-home", store = join(home, "history.sqlite"), databasePath = join(home, "rerail.sqlite");
    mkdirPrivate(home);
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    try {
      const linked = join(home, "linked"), moved = join(home, "moved"), backup = join(home, "restored");
      const seed = git(root, "rev-parse", "HEAD");
      expect((await scan(root, { revision: seed, analysisScope: "release", databasePath })).cache.publication).toBe("published");
      expect((await scan(root, { revision: seed, analysisScope: "older", databasePath })).cache.publication).toBe("published");
      const oldKey = "repo:" + createHash("sha256").update(realpathSync.native(join(root, ".git"))).digest("hex");
      // Reproduce the old row format in the test store, using a separate SQLite process.
      execFileSync(process.execPath, ["--input-type=module", "-e", `
        import Database from "better-sqlite3";
        const db = new Database(process.argv[1], { fileMustExist: true });
        try { db.prepare("UPDATE analysis_scope_run SET repository=? WHERE scope='named:older'").run(process.argv[2]); }
        finally { db.close(); }
      `, "--", store, oldKey]);
      const query = join(home, "identity.rerail");
      writeFileSync(query, `#include "git.rerail"
#include "analysis.rerail"
.policy "identities" revision 1
.violation Seen(at: span, label: symbol, value: symbol) "{label} {value}"
git_revision_request(r,"HEAD") :- git_root_repo(r).
Seen(@place("git",1),"history",c) :- git_root_repo(r), analysis_named_scope("release",s), analysis_scope_run(s,run), analysis_run_commit(run,r,c).
Seen(@place("git",1),"older",r) :- analysis_named_scope("older",s), analysis_scope_run(s,run), analysis_run_commit(run,r,_).
Seen(@place("git",1),"misattributed",c) :- git_root_repo(r), analysis_named_scope("older",s), analysis_scope_run(s,run), analysis_run_commit(run,r,c).
Seen(@place("git",1),"head",c) :- git_revision(_,"HEAD",c).
Seen(@place("git",1),"view",v) :- git_root_view(_,v).
`);
      const inspect = async (repo: string, expected: string[]) => {
        const result = await scan(repo, { revision: "HEAD", analysisScope: "lookup", rr: [query], databasePath });
        expect(result.failures).toEqual([]);
        const messages = result.violations.map(d => d.message);
        expect(messages.filter(m => !m.startsWith("view ")).sort()).toEqual([...expected, "older " + oldKey].sort());
        const views = messages.filter(m => m.startsWith("view "));
        expect(views).toHaveLength(1);
        return views[0]!;
      };
      const main = ["head " + seed, "history " + seed], originalView = await inspect(root, main);
      git(root, "worktree", "add", "--detach", linked, "HEAD");
      git(linked, "commit", "--allow-empty", "-qm", "linked head");
      expect(await inspect(linked, ["head " + git(linked, "rev-parse", "HEAD"), "history " + seed])).not.toBe(originalView);
      git(root, "worktree", "remove", linked);
      loadNativeBinding().retireUpkeepUnder?.(root);
      renameSync(root, moved);
      expect(await inspect(moved, main)).toBe(originalView);
      cpSync(moved, backup, { recursive: true });
      expect(await inspect(backup, main)).not.toBe(originalView);
      git(home, "clone", "--no-local", moved, root);
      expect(await inspect(root, ["head " + seed])).not.toBe(originalView);
    } finally { vi.unstubAllEnvs(); }
  }, 30_000);

  it.skipIf(process.platform === "win32")("rejects a replacement Git directory while an open view follows ref changes in its original checkout", async () => {
    const root = checkout(), other = checkout(), home = root + "-home";
    mkdirPrivate(home);
    const engine = loadNativeBinding(), view = new engine.GitRevisionSource(root, "HEAD", "live");
    const policy = join(home, "head.rerail");
    writeFileSync(policy, `#include "git.rerail"
.policy "head" revision 1
.violation Seen(at: span, value: symbol) "{value}"
git_revision_request(r,"HEAD") :- git_root_repo(r).
Seen(@place("git",1),c) :- git_revision(_,"HEAD",c).
`);
    const run = async () => JSON.parse(await engine.scanRrPoliciesAsync({ paths: [policy], root, store: join(home, "store.sqlite"), output: "" }, undefined, view))[0];
    git(root, "commit", "--allow-empty", "-qm", "same checkout, new HEAD");
    expect((await run()).diagnostics.map((d: {message: string}) => d.message)).toEqual([git(root, "rev-parse", "HEAD")]);
    git(other, "commit", "--allow-empty", "-qm", "replacement HEAD");
    const original = join(home, "original");
    renameSync(root, original);
    renameSync(other, root);
    const result = await run();
    expect(result.error).toMatch(/Git directory changed/u);
    expect(result.diagnostics ?? []).toEqual([]);
    renameSync(root, other);
    renameSync(original, root);
    expect((await run()).diagnostics.map((d: {message: string}) => d.message)).toEqual([git(root, "rev-parse", "HEAD")]);
  }, 30_000);

  it.skipIf(process.platform === "win32" || process.getuid?.() === 0)("keeps first-use read-only repository history across restart when its Git directory becomes writable", async () => {
    const root = checkout(), home = root + "-home", admin = join(root, ".git");
    const mode = statSync(admin).mode, marker = join(admin, "rerail-repository-id");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", join(home, "readonly.sqlite"));
    try {
      chmodSync(admin, 0o555);
      const first = await scan(root, { revision: "HEAD", analysisScope: "readonly" });
      expect(first.cache.publication).toBe("published");
      expect(first.violations.map(d => d.path)).toEqual(["a.py"]);
      expect(existsSync(marker)).toBe(false);
      chmodSync(admin, mode);
      const policy = join(home, "readonly.rerail");
      writeFileSync(policy, `#include "git.rerail"
#include "analysis.rerail"
.policy "known" revision 1
.violation Seen(at: span, c: symbol) "{c}"
Seen(@place("git",1),c) :- git_root_repo(r), analysis_named_scope("readonly",s), analysis_scope_run(s,run), analysis_run_commit(run,r,c).
`);
      const next: ScanReport = JSON.parse(execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-e", `
        const {runHeadlessScan} = await import(process.argv[1]);
        const [repo, policy, databasePath] = process.argv.slice(2);
        console.log(JSON.stringify(await runHeadlessScan({ repo, scope:"repository", packs:[], version:"test", databasePath,
          revision:"HEAD", analysisScope:"lookup", rr:[policy] })));
      `, new URL("../../../src/cli/headless-scan.ts", import.meta.url).href, root, policy, join(home, "rerail.sqlite")], { encoding: "utf8" }));
      expect(next.repository.key).toBe(first.repository.key);
      expect(next.violations.map(d => d.message)).toEqual([git(root, "rev-parse", "HEAD")]);
      expect(existsSync(marker)).toBe(true);
    } finally { chmodSync(admin, mode); vi.unstubAllEnvs(); }
  }, 30_000);

  it.skipIf(process.platform === "win32")("revalidates split-index tracking and preserves literal backslashes", async () => {
    const root = checkout();
    const name = "folder\\file.py";
    writeFileSync(join(root, name), "staged\n");
    git(root, "add", "--", name);
    git(root, "update-index", "--split-index");
    const shared = join(root, git(root, "rev-parse", "--shared-index-path"));
    const home = root + "-home";
    mkdirPrivate(home);
    const policy = join(home, "tracked.rerail");
    writeFileSync(policy, `#include "git.rerail"
.policy "tracked" revision 1
.violation Value(at: span, v: number) "{v}"
Value(@place("git",1), v) :- git_root_repo(_), v = @git_tracked(${JSON.stringify(name)}).
`);
    const engine = loadNativeBinding();
    let sequence = 0;
    const evaluate = async (store: string) => {
      const source = new engine.GitRevisionSource(root, "HEAD", "tracked");
      const [report] = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [policy], root, store, output: join(home, String(++sequence)) }, undefined, source));
      return report.diagnostics.map((row: { message: string }) => row.message);
    };
    const store = join(home, "tracked.sqlite");
    expect(await evaluate(store)).toEqual(["1"]);
    renameSync(shared, shared + ".away");
    expect(await evaluate(":memory:")).toEqual([]);
    expect(await evaluate(store)).toEqual([]);
    renameSync(shared + ".away", shared);
    expect(await evaluate(store)).toEqual(["1"]);
  }, 60_000);
});
