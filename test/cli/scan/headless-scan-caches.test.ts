/**
 * The headless scan (`rerail scan`, src/cli/headless-scan.ts): what the durable cache keeps across scans: cold tree
 * facts and tapes, reference links, verified trees, and a tree rechecked after corruption. One of the files that share
 * the scan's cases with test/cli/headless-scan.test.ts, so that CI's shards run them side by side; what they build
 * together is in ./support/headless-scan.ts.
 */
import { execFileSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { deflateSync } from "node:zlib";
import { describe, expect, it, vi } from "vitest";
import { type ScanReport } from "../../../src/cli/headless-scan.js";
import { analysisScopeHome, loadNativeBinding, scanContentStore } from "../../../src/engine/index.js";
import { queryContentStore } from "../../support/engine/content-store-query.js";
import {
  checkout, fixtureParent, git, mkdirPrivate, roots, scan, useScanSuite,
} from "./support/headless-scan.js";

useScanSuite();

/**
 * What a scan's policy programs did, read from its profile (`RERAIL_PROFILE`'s profile.txt): the files whose per-file
 * part they ran again instead of reading it from the per-file memo (decision 0052), and the strata of their cross-file
 * part that ran (`run`), and of those reached, the ones derived again instead of maintained from deltas or kept
 * (`again`, decision 0077; a relation with facts of its own is read again whether or not a stratum runs, 0364 R3).
 * A reference graph is rules (decision 0483): a file's references are its per-file part, and their links its cross
 * part. The profile names each run by the policies its program declares (`policy <id>`); the scan's other programs
 * (its phases, Git's inventory) are not counted; with `policy`, only its runs are.
 */
function policyWork(trace: string, policy?: string): { files: number; run: number; again: number } {
  const named = policy === undefined ? "[^:]+" : policy.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
  const times = (repeat: string | undefined) => Number(repeat ?? 1);
  let files = 0, run = 0, again = 0;
  for (const [, read, of, repeat] of trace.matchAll(new RegExp(String.raw`^\s*- policy ${named}: (\d+) of (\d+) files read from the memo;.*?(?:\(x(\d+)\))?$`, "gmu"))) {
    files += (Number(of) - Number(read)) * times(repeat);
  }
  for (const [, ran, derived, repeat] of trace.matchAll(new RegExp(String.raw`^\s*- policy ${named}: (\d+) of \d+ strata run \(.*?; (\d+) derived again\).*?(?:\(x(\d+)\))?$`, "gmu"))) {
    run += Number(ran) * times(repeat);
    again += Number(derived) * times(repeat);
  }
  return { files, run, again };
}

/** Per-file memo misses in staged library phases (e.g. `python/references_w.rerail`, decision 0737). */
function stagedFiles(trace: string): number {
  const times = (repeat: string | undefined) => Number(repeat ?? 1);
  let files = 0;
  for (const [, read, of, repeat] of trace.matchAll(/^\s*- staged_[0-9a-f]+: (\d+) of (\d+) files read from the memo;.*?(?:\(x(\d+)\))?$/gmu)) {
    files += (Number(of) - Number(read)) * times(repeat);
  }
  return files;
}

describe("headless rerail scan", () => {
  it("shares cold tree facts and one tape for multiple placements of the same blob", () => {
    const root = checkout();
    const home = `${root}-home`;
    mkdirPrivate(home);
    for (const path of ["src", "copy", "ignored"]) {
      mkdirSync(join(root, path));
      writeFileSync(join(root, path, "call.py"), path === "ignored" ? "x = g(9)\n" : "x = f(1)\n");
    }
    writeFileSync(join(root, ".rerailignore"), "ignored/\n");
    git(root, "add", ".rerailignore", "src/call.py", "copy/call.py", "ignored/call.py");
    git(root, "commit", "-qm", "source and ignored tree");
    const policy = join(home, "walk.rerail");
    writeFileSync(policy, `
#include "git.rerail"
.policy "walk-source" revision 1
.language python
.violation Call(at: node) "call"
Call(n) :- kind(n, "call").
.violation Seen(at: span) "file in the tree"
git_tree_walk_request(r, t) :- git_source_tree(r, t).
Seen(@place(p, 1)) :- git_tree_file(_, _, p, _, _), git_tree_walk_complete(_, _).
`);
    const script = `
      import { join } from "node:path";
      import { runHeadlessScan } from "./src/cli/headless-scan.ts";
      const [repo, home, policy] = process.argv.slice(2);
      const report = await runHeadlessScan({
        repo, databasePath: join(home, "rerail.sqlite"), rr: [policy], revision: "HEAD",
        analysisScope: "walk", scope: "repository", packs: [], version: "test",
      });
      console.log(JSON.stringify(report));
    `;
    const measure = (directory: string) => {
      const runHome = join(home, directory);
      const profile = join(runHome, "profile");
      const report = JSON.parse(execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", root, runHome, policy], {
        input: script, encoding: "utf8",
        env: { ...process.env, RERAIL_PROFILE: profile, RERAIL_CONTENT_STORE_PATH: join(runHome, "content.sqlite") },
      })) as ScanReport;
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      expect(report.violations.filter(row => row.code === "Call").map(row => row.path).sort()).toEqual(["copy/call.py", "src/call.py"]);
      expect(report.violations).toContainEqual(expect.objectContaining({ code: "Seen", path: "ignored/call.py" }));
      const uniqueSubtrees = new Set(git(root, "ls-tree", "-d", "-r", "HEAD").split("\n").map(row => row.split(/\s+/u)[2]));
      const trace = readFileSync(join(profile, "profile.txt"), "utf8");
      expect(Number(trace.match(/^\s*count\s+(\d+)\s+git\.tree_decodes$/mu)?.[1])).toBe(1 + uniqueSubtrees.size);
      // The source files' tapes: the scan's profile also counts phase 0's parse of the policy's own texts.
      return [...trace.matchAll(/^\s*count\s+(\d+)\s+source_tape\.input\.[a-z]+\.python\.[0-9a-f]{64}$/gmu)].reduce((sum, [, n]) => sum + Number(n), 0);
    };
    const shared = measure("shared");
    writeFileSync(join(root, "copy/call.py"), "x = f(2)\n");
    git(root, "add", "copy/call.py");
    git(root, "commit", "-qm", "separate blobs for both placements");
    expect(measure("distinct")).toBe(shared + 1);
  }, 30_000);

  it("reuses reference bindings until the sibling setting changes, and links the sibling a decorator matches", () => {
    const root = checkout(), home = root + "-home";
    mkdirPrivate(home);
    writeFileSync(join(root, "tasks.py"), "class Jobs:\n    @task\n    def run_one(self):\n        pass\n    def do_one(self):\n        pass\n");
    writeFileSync(join(root, "other.py"), "def unrelated():\n    pass\n");
    git(root, "add", "tasks.py", "other.py");
    git(root, "commit", "-qm", "decorated method and sibling");
    const policy = join(home, "links.rerail");
    const evaluate = (decorator: string, phase: string) => {
      const settings = { siblingLinks: [{ decorator, name: { replace: "^run_", by: "do_" } }] };
      writeFileSync(policy, `#include "core.rerail"\n#include "python/references.rerail"\n.policy "links" revision 1\n.language python\n.references ${JSON.stringify(settings)}\n.violation Linked(at: node) "sibling"\nLinked(n) :- reference_def(n, src), reference_edge(src, _, "sibling").\n`);
      const profile = join(home, phase);
      const script = 'import {runHeadlessScan} from "./src/cli/headless-scan.ts"; const [repo,rr,databasePath] = process.argv.slice(2); console.log(JSON.stringify(await runHeadlessScan({repo,rr:[rr],databasePath,scope:"repository",revision:"HEAD",analysisScope:"links",packs:[],version:"test"})));';
      const report = JSON.parse(execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", root, policy, join(home, "home.sqlite")], {
        input: script, encoding: "utf8", env: {
          ...process.env, RERAIL_PROFILE: profile, RERAIL_SHIPPED_IMAGES: "off", RERAIL_CONTENT_STORE_PATH: join(home, "store.sqlite"),
        },
      })) as ScanReport;
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      const trace = readFileSync(join(profile, "profile.txt"), "utf8");
      if (phase === "cold") expect(trace).toMatch(/^\s*count\s+[1-9]\d*\s+rr\.embedded_program_compiles$/mu);
      if (phase === "warm") {
        expect(trace).toMatch(/^\s*count\s+[1-9]\d*\s+rr\.embedded_program_hits$/mu);
        expect(trace).not.toMatch(/^\s*count\s+[1-9]\d*\s+(rr\.embedded_program_compiles|source_tape\.parses)$/mu);
      }
      return [report.violations.map(v => v.path), { ...policyWork(trace), files: stagedFiles(trace) }];
    };
    // Every file's references derived.
    expect(evaluate("never", "cold")).toEqual([[], expect.objectContaining({ files: 3 })]);
    // Nothing changed: no file's references derived again, and no stratum of the links run.
    expect(evaluate("never", "warm")).toEqual([[], expect.objectContaining({ files: 0, run: 0 })]);
    // The setting is facts the file-local rules read as the run's constants (decision 0483 §3, t50 step 1): a new
    // setting is a new per-file part, every file's references derived again, whether or not a decorator matches.
    expect(evaluate("absent", "unused")).toEqual([[], expect.objectContaining({ files: 3 })]);
    expect(evaluate("task", "matched")).toEqual([["tasks.py"], expect.objectContaining({ files: 3 })]);
  }, 90_000);

  it("shares verified trees in either policy order and reuses independent reference links across revisions", () => {
    const root = realpathSync(mkdtempSync(join(fixtureParent, "rerail-tree-order-")));
    roots.push(root);
    git(root, "init", "-q");
    for (const name of ["other", "src"]) {
      mkdirSync(join(root, name));
      writeFileSync(join(root, name, "__init__.py"), "# package\n");
      writeFileSync(join(root, name, "a.py"), "from .b import helper\n\ndef caller():\n    helper()\n");
      writeFileSync(join(root, name, "b.py"), "def helper():\n    pass\n");
    }
    writeFileSync(join(root, "src/independent.py"), "from .local import another\n\ndef separate():\n    another()\n");
    writeFileSync(join(root, "src/local.py"), "def another():\n    pass\n");
    writeFileSync(join(root, ".rerailignore"), "ignored/\n");
    git(root, "add", "other", "src", ".rerailignore");
    git(root, "commit", "-qm", "source");
    const firstRevision = git(root, "rev-parse", "HEAD");
    const walk = join(root, "walk.rerail");
    writeFileSync(walk, `
#include "git.rerail"
.policy "walk" revision 1
.violation Seen(at: span) "tree file"
git_tree_walk_request(r, t) :- git_source_tree(r, t).
Seen(@place(p, 1)) :- git_tree_file(_, _, p, _, _), p != ".rerailignore", p != "src/__init__.py", p != "other/__init__.py".
`);
    const references = join(root, "references.rerail");
    writeFileSync(references, `
#include "core.rerail"
#include "python/references.rerail"
.policy "references" revision 1
.language python
.violation Referenced(at: node) "reference"
Referenced(n) :- reference_def(n, src), reference_edge(src, _, _).
`);
    const script = `
      import { runHeadlessScan } from "./src/cli/headless-scan.ts";
      const [repo, databasePath, revision, ...rr] = process.argv.slice(2);
      console.log(JSON.stringify(await runHeadlessScan({
        repo, databasePath, rr, revision, analysisScope: "order",
        scope: "repository", packs: [], version: "test",
      })));
    `;
    const evaluate = (caseName: string, paths: string[], state: string, revision = "HEAD") => {
      const home = join(root, caseName);
      const profile = join(home, `profile-${state}`);
      const report = JSON.parse(execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", root, join(home, "home.sqlite"), revision, ...paths], {
        input: script, encoding: "utf8",
        env: { ...process.env, RERAIL_PROFILE: profile, RERAIL_CONTENT_STORE_PATH: join(home, "content.sqlite") },
      })) as ScanReport;
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      expect(report.violations.filter(finding => finding.code === "Seen").map(finding => finding.path).sort())
        .toEqual(["other/a.py", "other/b.py", "src/a.py", "src/b.py", "src/independent.py", "src/local.py"]);
      expect(report.violations.filter(finding => finding.code === "Referenced").map(finding => finding.path).sort())
        .toEqual(state === "removed" || state === "independent" ? ["other/a.py", "src/independent.py"]
          : ["other/a.py", "src/a.py", "src/independent.py"]);
      const trace = readFileSync(join(profile, "profile.txt"), "utf8");
      const counters = new Map([...trace.matchAll(/^\s*count\s+(\d+)\s+([a-z._]+)$/gmu)].map(([, count, name]) => [name, Number(count)]));
      if (state !== "revisited") expect(counters.get("git.tree_decodes") ?? 0).toBe(["warm", "settings", "revisited"].includes(state) ? 0 : state === "cold" ? 3 : 2);
      expect(counters.get("source_ast.parses") ?? 0).toBe(0);
      // `python/references.rerail` runs in a staged phase with per-file memoization: warm/revisited runs read every
      // file from the memo (`0`), single-file edits (`removed`, `independent`, `restored`) re-run only the edited file
      // (`1`), and cold/settings runs summarize all 8 files. The policy's own per-file rules read unchanged files from
      // the memo: 7 of 8 on an independent edit (`src/local.py`), and 6 of 8 when `src/b.py` changes `src/a.py`'s
      // `reference_edge`.
      const work = policyWork(trace, "references");
      expect(stagedFiles(trace), state).toBe(
        state === "cold" || state === "settings" ? 8
          : ["warm", "revisited"].includes(state) ? 0
            : 1,
      );
      expect(work.files, state).toBe(
        state === "cold" || state === "settings" ? 8
          : ["warm", "revisited"].includes(state) ? 0
            : state === "independent" ? 1 : 2,
      );
      // Nothing changed: no stratum of the links runs. A file changed: the links are maintained from it, none derived again.
      if (state === "warm") expect(work.run, state).toBe(0);
      if (["removed", "independent", "restored"].includes(state)) expect(work.again, state).toBe(0);
    };
    evaluate("walk-first", [walk, references], "cold");
    evaluate("references-first", [references, walk], "cold");
    evaluate("references-first", [references, walk], "warm");
    const originalPolicy = readFileSync(references, "utf8");
    writeFileSync(references, originalPolicy.replace(".language python", '.language python\n.references {"constructorFields":{"fieldToParameter":{"replace":"^state_","by":""}}}'));
    evaluate("references-first", [references, walk], "settings");
    writeFileSync(references, originalPolicy);
    writeFileSync(join(root, "src/b.py"), "def replacement():\n    pass\n");
    git(root, "add", "src/b.py");
    git(root, "commit", "-qm", "change the target file");
    evaluate("references-first", [references, walk], "removed");
    writeFileSync(join(root, "src/local.py"), "def another():\n    return 1\n");
    git(root, "add", "src/local.py");
    git(root, "commit", "-qm", "change an independent definition in the same package");
    evaluate("references-first", [references, walk], "independent");
    writeFileSync(join(root, "src/b.py"), "def helper():\n    return 42\n");
    git(root, "add", "src/b.py");
    git(root, "commit", "-qm", "bind the name again");
    evaluate("references-first", [references, walk], "restored");
    evaluate("references-first", [references, walk], "revisited", firstRevision);
    const store = join(root, "references-first/content.sqlite");
    // What the named scope owns: the manifests it holds, whose kept facts (decision 0401) live while one does.
    const owned = () => queryContentStore<{ n: number }>(store,
      "SELECT count(DISTINCT manifest_id) AS n FROM analysis_scope_manifest WHERE scope='named:order'")[0]!.n;
    expect(owned()).toBeGreaterThan(0);
    loadNativeBinding().deleteAnalysisScope(store, "order", false);
    expect(owned()).toBe(0);
  }, 120_000);

  it("refreshes the field link that consulted a changed constructor mapping", async () => {
    const root = checkout();
    const policy = join(root, "constructor.rerail");
    writeFileSync(join(root, "a.py"), [
      "class DB:", "    def read(self): pass",
      "class Client:", "    def __init__(self, dependency: DB): pass",
      "    def run(self): return self.state_dependency.read()", "",
    ].join("\n"));
    git(root, "commit", "-qam", "constructor field");
    const evaluate = async (fields: boolean) => {
      writeFileSync(policy, `
#include "core.rerail"
#include "python/references.rerail"
.policy "constructor" revision 1
.language python
${fields ? '.references {"constructorFields":{"fieldToParameter":{"replace":"^state_","by":""}}}' : ""}
.decl def_body(s: symbol, body: symbol)
def_body(s, body) :- reference_def(n, s), node_text(n, body).
.violation Field(at: node) "field resolves"
Field(n) :- reference_def(n, src), reference_edge(src, dst, "field"), def_body(dst, body), contains("def read", body).
`);
      const report = await scan(root, { revision: "HEAD", analysisScope: "fields", rr: [policy] });
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      return report.violations.map(v => v.message);
    };
    expect(await evaluate(false)).toEqual([]);
    expect(await evaluate(true)).toEqual(["field resolves"]);
    expect(await evaluate(false)).toEqual([]);
  });

  it("reuses an inherited method link across unrelated edits and invalidates its absent override", () => {
    const root = realpathSync(mkdtempSync(join(fixtureParent, "rerail-method-link-")));
    roots.push(root);
    git(root, "init", "-q");
    mkdirSync(join(root, "pkg"));
    writeFileSync(join(root, "pkg/__init__.py"), "# package\n");
    const service = [
      "class Base:", "    def hook(self):", "        return 'base'",
      "", "class Derived(Base):", "    def call(self):", "        self.hook()", "",
    ].join("\n");
    writeFileSync(join(root, "pkg/service.py"), service);
    writeFileSync(join(root, "pkg/other.py"), "def unrelated():\n    pass\n");
    const commit = (message: string) => {
      git(root, "add", "pkg");
      git(root, "commit", "-qm", message);
    };
    commit("inherited method");
    const policy = join(root, "method.rerail");
    writeFileSync(policy, `
#include "core.rerail"
#include "python/references.rerail"
.policy "method" revision 1
.language python
.decl def_return(s: symbol, body: symbol)
def_return(s, body) :- reference_def(n, s), field(n, "body", b), child(b, r, _), kind(r, "return_statement"), node_text(r, body).
.violation Method(at: node, target: symbol) "{target}"
Method(n, body) :- reference_def(n, src), reference_edge(src, dst, "self"), def_return(dst, body).
`);
    const script = `
      import { runHeadlessScan } from "./src/cli/headless-scan.ts";
      const [repo, databasePath, policy] = process.argv.slice(2);
      console.log(JSON.stringify(await runHeadlessScan({
        repo, databasePath, rr: [policy], revision: "HEAD", analysisScope: "methods",
        scope: "repository", packs: [], version: "test",
      })));
    `;
    const evaluate = (state: string, result: string) => {
      const home = join(root, "home");
      const profile = join(home, state);
      const report = JSON.parse(execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", root, join(home, "home.sqlite"), policy], {
        input: script, encoding: "utf8",
        env: { ...process.env, RERAIL_PROFILE: profile, RERAIL_CONTENT_STORE_PATH: join(home, "content.sqlite") },
      })) as ScanReport;
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      expect(report.violations).toHaveLength(1);
      expect(report.violations[0]!.message).toContain(`return '${result}'`);
      return policyWork(readFileSync(join(profile, "profile.txt"), "utf8"));
    };
    // Every file's references are derived, and every link.
    expect(evaluate("cold", "base")).toMatchObject({ files: 3 });
    // Nothing changed: no file's references derived again, and no stratum of the links run.
    expect(evaluate("warm", "base")).toMatchObject({ files: 0, run: 0 });
    // An unrelated definition renamed: that file's references alone, and the links maintained from it, the method's
    // link kept.
    writeFileSync(join(root, "pkg/other.py"), "def renamed():\n    pass\n");
    commit("unrelated definition renamed");
    expect(evaluate("renamed", "base")).toMatchObject({ files: 1, again: 0 });
    // The override added: that file's references, and the links maintained from them, the method's link moved to it.
    writeFileSync(join(root, "pkg/service.py"), `${service}\n    def hook(self):\n        return 'override'\n`);
    commit("add the prioritized override");
    expect(evaluate("override", "override")).toMatchObject({ files: 1, again: 0 });
  }, 90_000);

  it.each(["loose", "packed"])("rechecks a %s tree after corruption and restoration with the same cache", (representation) => {
    const root = checkout();
    const home = `${root}-home`;
    mkdirPrivate(home);
    mkdirSync(join(root, "src"));
    writeFileSync(join(root, "src/a.py"), "x = 1\n");
    git(root, "add", "src/a.py");
    git(root, "commit", "-qm", "nested source");
    const object = git(root, "rev-parse", "HEAD:src");
    const objects = join(root, ".git/objects");
    const loose = join(objects, object.slice(0, 2), object.slice(2));
    let target = loose;
    let offset = 0;
    if (representation === "packed") {
      const base = join(objects, "pack/verification");
      const suffix = execFileSync("git", ["pack-objects", base], { cwd: root, input: `${object}\n`, encoding: "utf8" }).trim();
      const index = `${base}-${suffix}.idx`;
      target = `${base}-${suffix}.pack`;
      const row = git(root, "verify-pack", "-v", index).split("\n").find(line => line.startsWith(object))!;
      const [, , , size, start] = row.split(/\s+/u);
      offset = Number(start) + Math.floor(Number(size) / 2);
      rmSync(loose);
    }
    const policy = join(home, "walk.rerail");
    writeFileSync(policy, `
#include "git.rerail"
.policy "walk" revision 1
.violation Complete(at: span) "complete"
.violation Unreadable(at: span, reason: symbol) "{reason}"
git_tree_walk_request(r, t) :- git_source_tree(r, t).
Complete(@place("tree", 1)) :- git_tree_walk_complete(_, _).
Unreadable(@place("tree", 1), why) :- git_tree_walk_error(_, _, _, why).
`);
    const script = `
      import { join } from "node:path";
      import { runHeadlessScan } from "./src/cli/headless-scan.ts";
      const [repo, home, policy] = process.argv.slice(2);
      const report = await runHeadlessScan({
        repo, databasePath: join(home, "rerail.sqlite"), rr: [policy], revision: "HEAD",
        analysisScope: "readability", scope: "repository", packs: [], version: "test",
      });
      console.log(JSON.stringify(report.violations.map(({ code, message }) => [code, message])));
    `;
    const evaluate = (profile?: string) => JSON.parse(execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", root, home, policy], {
      input: script, encoding: "utf8",
      env: { ...process.env, RERAIL_CONTENT_STORE_PATH: join(home, "readability.sqlite"), ...(profile === undefined ? {} : { RERAIL_PROFILE: profile }) },
    }));
    const original = readFileSync(target);
    expect(evaluate()).toEqual([["Complete", "complete"]]);
    const unrelated = git(root, "rev-parse", "HEAD:a.py");
    const base = join(objects, "pack/unrelated");
    const suffix = execFileSync("git", ["pack-objects", base], { cwd: root, input: `${unrelated}\n`, encoding: "utf8" }).trim();
    for (const state of ["created", "touched", "multi-index"]) {
      if (state === "multi-index") git(root, "multi-pack-index", "write");
      if (state === "touched") utimesSync(`${base}-${suffix}.pack`, new Date(), new Date());
      const profile = join(home, `unrelated-pack-${state}`);
      expect(evaluate(profile)).toEqual([["Complete", "complete"]]);
      const decodes = readFileSync(join(profile, "profile.txt"), "utf8").match(/^\s*count\s+(\d+)\s+git\.tree_decodes$/mu)?.[1];
      expect(Number(decodes ?? 0)).toBe(0);
    }
    const corrupted = Buffer.from(original);
    corrupted[offset] = corrupted[offset]! ^ 0xff;
    chmodSync(target, 0o644);
    writeFileSync(target, corrupted);
    expect(evaluate()).toEqual([["Unreadable", "unreadable"]]);
    writeFileSync(target, original);
    expect(evaluate()).toEqual([["Complete", "complete"]]);
  }, 30_000);

  it("gives edited policy programs separate cache keys in the same policy set", async () => {
    const root = checkout();
    const databasePath = join(`${root}-home`, "rerail.sqlite");
    const policy = join(root, "body.rerail");
    const scope = `cwd:${analysisScopeHome(databasePath)}:${root}`;
    const manifests = () => queryContentStore<{ manifest_id: number }>(scanContentStore(databasePath),
      "SELECT manifest_id FROM analysis_scope_manifest WHERE scope = ? ORDER BY manifest_id", [scope]).map(row => row.manifest_id);
    const run = async (body: string) => {
      writeFileSync(policy, `.policy "same-set" revision 1\n.decl marker(value: symbol)\nmarker("${body}").\n.violation Seen(at: span, value: symbol) "{value}"\nSeen(@place("result", 1), value) :- marker(value).\n`);
      const report = await scan(root, { databasePath, rr: [policy] });
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      expect(report.violations.map(finding => finding.message)).toEqual([body]);
    };
    await run("before");
    const beforeManifests = manifests();
    expect(beforeManifests.length).toBeGreaterThan(0);
    await run("after");
    const afterManifests = manifests();
    expect(afterManifests.length).toBeGreaterThan(beforeManifests.length);
    await run("before");
    expect(manifests()).toEqual(afterManifests);
  });

  it.each(["configured", "rr"])("reports a corrupt selected blob and keeps other %s findings", async policy => {
    const root = checkout();
    const home = `${root}-home`;
    mkdirPrivate(home);
    writeFileSync(join(root, "b.py"), "b = NEEDLE\n");
    git(root, "add", "b.py");
    git(root, "commit", "-qm", "second source");
    const rr = join(home, "source.rerail");
    writeFileSync(rr, `
.policy "source" revision 1
.language python
.violation Needle(at: node) "needle"
Needle(n) :- kind(n, "identifier"), text(n, "NEEDLE").
`);
    const oid = git(root, "rev-parse", "HEAD:b.py");
    const loose = join(root, ".git", "objects", oid.slice(0, 2), oid.slice(2));
    const original = readFileSync(loose);
    const run = (paths?: string[]) => scan(root, {
      databasePath: join(home, "rerail.sqlite"), revision: "HEAD", analysisScope: "source-objects",
      ...(paths === undefined ? {} : { paths }), ...(policy === "rr" ? { rr: [rr] } : {}),
    });
    const allPaths = ["a.py", "b.py"];
    const findings = (report: ScanReport) => report.violations.map(finding => finding.path).sort();
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", join(home, "content.sqlite"));
    try {
      const cold = await run();
      expect(cold.status, JSON.stringify(cold.failures)).toBe("completed");
      expect(findings(cold)).toEqual(allPaths);
      rmSync(loose);
      const corrupt = Buffer.from("b = BROKEN\n");
      writeFileSync(loose, deflateSync(Buffer.concat([Buffer.from(`blob ${corrupt.length}\0`), corrupt])));
      const warm = await run();
      expect(warm.status).toBe("failed");
      expect(warm.failures).toEqual([expect.objectContaining({ path: "b.py", message: expect.stringMatching(/unreadable|checksum/iu) })]);
      expect(findings(warm)).toEqual(["a.py"]);
      const selected = await run(["a.py"]);
      expect(selected.status, JSON.stringify(selected.failures)).toBe("completed");
      expect(findings(selected)).toEqual(["a.py"]);
      writeFileSync(loose, original);
      const restored = await run();
      expect(restored.status, JSON.stringify(restored.failures)).toBe("completed");
      expect(findings(restored)).toEqual(allPaths);
    } finally {
      vi.unstubAllEnvs();
    }
  }, 30_000);

  it("updates renamed files, package modules and ignores in a shared revision cache", async () => {
    const root = checkout();
    const nested = join(root, "src", "shop");
    mkdirSync(nested, { recursive: true });
    writeFileSync(join(nested, "entry.py"), "answer = 42\n");
    git(root, "add", "src/shop/entry.py");
    git(root, "commit", "-qm", "source before package");
    const policy = join(root, "package.rerail");
    writeFileSync(policy, `#include "core.rerail"\n.policy "module" revision 1\n.language python\n.violation Found(at: span, module: symbol) "{module}"\nFound(@place(p, 1), m) :- doc(_, p, m), contains("src/shop/", p).\n`);
    const options = { revision: "HEAD", analysisScope: "changing-tree", rr: [policy] };
    const before = await scan(root, options);
    expect(before.status, JSON.stringify(before.failures)).toBe("completed");
    expect(before.violations.map(row => [row.path, row.message])).toEqual([["src/shop/entry.py", "src.shop.entry"]]);
    git(root, "mv", "src/shop/entry.py", "src/shop/renamed.py");
    writeFileSync(join(nested, "__init__.py"), "");
    writeFileSync(join(root, ".rerailignore"), "src/shop/\n!/src/shop/renamed.py\n");
    git(root, "add", ".rerailignore", "src/shop/__init__.py");
    git(root, "commit", "-qm", "rename and add package marker");
    const after = await scan(root, options);
    expect(after.status, JSON.stringify(after.failures)).toBe("completed");
    expect(after.violations.map(row => [row.path, row.message])).toEqual([["src/shop/renamed.py", "shop.renamed"]]);
  });
});
