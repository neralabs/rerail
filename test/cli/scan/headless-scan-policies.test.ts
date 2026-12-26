/**
 * The headless scan (`rerail scan`, src/cli/headless-scan.ts): policy catalogs and the policies inspected in them, the
 * .rerail policies a scan finds, and the language decisions it keeps. One of the files that share the scan's cases with
 * test/cli/headless-scan.test.ts, so that CI's shards run them side by side; what they build together is in
 * ./support/headless-scan.ts.
 */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readFileSync, realpathSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as fs from "node:fs";
import { describe, expect, it, vi } from "vitest";
import { runAuditCommand } from "../../../src/cli/audit-cli.js";
import { type ScanReport } from "../../../src/cli/headless-scan.js";
import { loadNativeBinding, openRerailDatabase, recordCheckout, scanContentStore } from "../../../src/engine/index.js";
import { queryContentStore } from "../../support/engine/content-store-query.js";
import {
  checkout, git, mkdirPrivate, needle, scan, useScanSuite, writeRule,
} from "./support/headless-scan.js";

useScanSuite();

describe("headless rerail scan", () => {
  it("applies a second language registry to a reused Git source", async () => {
    const root = checkout(), home = root + "-home";
    mkdirPrivate(home);
    const engine = loadNativeBinding(), policy = join(home, "languages.rerail");
    writeFileSync(policy, '#include "source-language.rerail"\n.policy "languages" revision 1\n.violation Language(at: span, l: symbol) "{l}"\nsource_language_request("a.py").\nLanguage(@place("a.py", 1), l) :- source_language("a.py", l).\n');
    const open = () => new engine.GitRevisionSource(root, "HEAD", "languages");
    let seq = 0;
    const read = async (source: ReturnType<typeof open>, language: string) => {
      source.setSourceLanguages(JSON.stringify({ names: {}, suffixes: { ".py": language } }));
      const [result] = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [policy], root, store: join(home, "lang.sqlite"), output: join(home, String(++seq)) }, undefined, source));
      return result.diagnostics.map((row: { message: string }) => row.message);
    };
    const view = open();
    expect(await read(view, "python")).toEqual(["python"]);
    expect(await read(view, "rust")).toEqual(["rust"]);
    expect(await read(open(), "rust")).toEqual(["rust"]);
  });

  it("publishes each policy under the current owner when two runs share one source view", async () => {
    const root = checkout(), home = root + "-home";
    mkdirPrivate(home);
    const engine = loadNativeBinding();
    const source = new engine.GitRevisionSource(root, "HEAD", "reuse");
    const store = join(home, "shared.sqlite");
    const manifests = () => queryContentStore<{ scope: string; manifest_id: number }>(store,
      "SELECT scope, manifest_id FROM analysis_scope_manifest ORDER BY manifest_id");
    let prior: number[] = [];
    for (const name of ["first", "second"]) {
      const policy = join(home, name + ".rerail");
      writeFileSync(policy, `#include "git.rerail"\n.policy "${name}" revision 1\n.violation Seen(at: span) "${name}"\nSeen(@place("git",1)) :- git_source_tree(_, _).\n`);
      const run = new engine.AnalysisScopeRun(store, "reuse", false, name, 0);
      expect(() => engine.scanRrPoliciesAsync({ paths: [policy], root, store: join(home, "other.sqlite"), output: "" }, run, source))
        .toThrow(/another content store/u);
      const [report] = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [policy], root, store, output: join(home, name) }, run, source));
      expect(report.diagnostics.map((row: { message: string }) => row.message)).toEqual([name]);
      expect(run.finish(true)).toBeNull();
      expect(() => engine.scanRrPoliciesAsync({ paths: [policy], root, store, output: "" }, run, source))
        .toThrow(/has finished/u);
      const rows = manifests();
      expect(rows.map(row => row.scope)).toEqual(rows.map(() => "named:reuse"));
      const ids = rows.map(row => row.manifest_id);
      expect(ids).toEqual(expect.arrayContaining(prior));
      expect(ids.length).toBeGreaterThan(prior.length);
      prior = ids;
    }
  }, 30_000);

  it("selects an inspected Git policy by repository and revision in either catalog load order", async () => {
    const root = checkout(), other = checkout(), home = root + "-home";
    mkdirPrivate(home);
    const engine = loadNativeBinding(), path = "policies/which.rerail", store = join(home, "versions.sqlite");
    mkdirSync(join(root, "policies"));
    const commitPolicy = (word: string) => {
      writeFileSync(join(root, path), `#include "git.rerail"\n.policy "which" revision 1\n.violation Seen(at: span) "${word}"\nSeen(@place("git",1)) :- git_source_commit(_, _).\n`);
      git(root, "add", path);
      git(root, "commit", "-qm", word);
      return git(root, "rev-parse", "HEAD");
    };
    const first = commitPolicy("one"), second = commitPolicy("two");
    git(other, "fetch", "-q", root, "main");
    const open = (id: string, repo = root) => new engine.GitRevisionSource(repo, id, "versions");
    const source = open(first);
    for (const order of [[first, second], [second, first]]) {
      const catalog = new engine.LoadedRrPolicies(store);
      const run = async (policySource?: typeof source, spelling = path, loaded = true) => JSON.parse(await engine.scanRrPoliciesAsync({ paths: [spelling], root, store, output: "" }, undefined, source, policySource, loaded ? catalog : undefined))[0];
      catalog.load(path, open(order[0]!));
      expect((await run()).diagnostics[0].message).toBe(order[0] === first ? "one" : "two");
      catalog.load("policies//which.rerail", open(order[1]!));
      for (const spelling of [path, "./policies//which.rerail", "policies/./which.rerail"]) {
        expect((await run(open(first), spelling)).diagnostics[0].message).toBe("one");
        expect((await run(open(second), spelling)).diagnostics[0].message).toBe("two");
      }
      for (const loaded of [true, false]) {
        expect((await run(open(first), path + "/.", loaded)).error).toContain("Expected a policy file");
        expect((await run(open(first), "../" + path, loaded)).error).toBeDefined();
      }
      expect((await run(open(first, other))).error).toMatch(/not loaded from the selected Git source/u);
      expect((await run()).error).toMatch(/select a policy source/u);
    }
  }, 30_000);

  it("reopens a verified Git policy graph in a fresh process across revisions and destination stores", async () => {
    const root = checkout(), home = root + "-home", policy = "policies/check.rerail", child = "policies/selected.rerail";
    mkdirPrivate(home);
    const library = join(home, "library");
    cpSync(process.env.RERAIL_RR_LIB ?? join(process.cwd(), "docs/rule-syntax/lib"), library, { recursive: true });
    mkdirSync(join(root, "policies"));
    writeFileSync(join(root, policy), '#include "selected.rerail"\n.policy "words" revision 1\n.violation Seen(at: span,w: symbol) "{w}"\nSeen(@place("a.py",1),w) :- selected_word(w).\n');
    const word = (text: string) => `.decl selected_word(w: symbol)\nselected_word("${text}").\n`;
    const commit = (message: string, ...files: string[]) => {
      git(root, "add", "--", ...files);
      git(root, "commit", "-qm", message);
      return git(root, "rev-parse", "HEAD");
    };
    writeFileSync(join(root, child), word("one"));
    const first = commit("policy", policy, child);
    writeFileSync(join(root, "elsewhere"), "irrelevant");
    const other = commit("unrelated", "elsewhere");
    writeFileSync(join(root, child), word("two"));
    const changed = commit("include", child);
    const script = `import { loadNativeBinding } from "./src/engine/native/native.ts";
const [root, policy, revision, store, destination, scope] = process.argv.slice(2);
const engine = loadNativeBinding(), view = new engine.GitRevisionSource(root, revision, scope), catalog = new engine.LoadedRrPolicies(store);
try {
  const inputs = JSON.parse(catalog.load(policy, view)).programInputs;
  const run = new engine.AnalysisScopeRun(destination, scope, false, "run-" + process.pid, 0);
  const [report] = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [policy], root, store: destination, output: "" }, run, view, view, catalog));
  if (report.error) throw Error(report.error);
  if (run.finish(true) != null) throw Error("Failed to publish the scope");
  console.log(JSON.stringify({ words: report.diagnostics.map(d => d.message), hashes: inputs.filter(f => f.sha256).map(f => f.sha256) }));
} catch (error) { console.log(JSON.stringify({ error: String(error) })); }`;
    let request = 0;
    const read = (revision: string, inspect = "inspect", execute = "execute", scope = "review") => {
      const profile = join(home, "profile-" + ++request);
      const result = JSON.parse(execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", root, policy,
        revision, join(home, inspect + ".sqlite"), join(home, execute + ".sqlite"), scope], {
        input: script, encoding: "utf8", env: { ...process.env, RERAIL_PROFILE: profile, RERAIL_RR_LIB: library },
      }));
      if (result.error) return result;
      const counters = readFileSync(join(profile, "profile.txt"), "utf8");
      return { ...result, compiles: Number(counters.match(/^\s*count\s+(\d+)\s+rr\.git_policy_compiles$/mu)?.[1] ?? 0),
        graphHits: Number(counters.match(/^\s*count\s+(\d+)\s+rr\.git_policy_graph_hits$/mu)?.[1] ?? 0) };
    };
    const expected = (text: string, compiles: number, graphHits: number) => ({
      words: [text], hashes: expect.arrayContaining([createHash("sha256").update(word(text)).digest("hex")]), compiles, graphHits,
    });
    expect(read(first)).toEqual(expected("one", 1, 0));
    expect(read(first)).toEqual(expected("one", 0, 1));
    expect(read(other, "execute", "execute")).toEqual(expected("one", 0, 1));
    expect(read(changed)).toEqual(expected("two", 1, 0));
    expect(read(first)).toEqual(expected("one", 0, 1));
    const blob = git(root, "rev-parse", first + ":" + child);
    const object = join(root, ".git", "objects", blob.slice(0, 2), blob.slice(2));
    renameSync(object, join(home, "removed-blob"));
    expect(read(first).error).toMatch(/selected\.rerail/u);
    renameSync(join(home, "removed-blob"), object);
    expect(read(first)).toEqual(expected("one", 0, 1));
    writeFileSync(join(library, "selected.rerail"), word("bundled"));
    expect(read(first)).toEqual(expected("bundled", 1, 0));
    rmSync(join(library, "selected.rerail"));
    expect(read(first)).toEqual(expected("one", 0, 0));
    expect(read(first, "execute", "execute", "second")).toEqual(expected("one", 0, 1));
    const engine = loadNativeBinding(), store = join(home, "execute.sqlite");
    engine.deleteAnalysisScope(store, "review", false);
    await engine.collectAnalysisCacheAsync(store);
    expect(read(first, "execute", "execute", "second")).toEqual(expected("one", 0, 1));
    engine.deleteAnalysisScope(store, "second", false);
    await engine.collectAnalysisCacheAsync(store);
    expect(read(first, "execute", "execute")).toEqual(expected("one", 1, 0));
  }, 90_000);

  it("runs the inspected policy after an include changes and refreshes it on the next inspection", async () => {
    const root = checkout(), home = root + "-home";
    mkdirPrivate(home);
    const engine = loadNativeBinding(), policy = join(home, "files.rerail"), include = join(home, "word.rerail");
    const catalog = new engine.LoadedRrPolicies(join(home, "inspection.sqlite"));
    const store = join(home, "execution.sqlite");
    const view = new engine.GitRevisionSource(root, "HEAD", "policy-edits");
    const word = (value: string) => `.decl ref_message(text: symbol)\nref_message("${value}").\n`;
    writeFileSync(policy, '#include "git.rerail"\n#include "word.rerail"\n.policy "words" revision 1\n.violation Seen(at: span, w: symbol) "{w}"\nSeen(@place("a.py", 1), w) :- git_source_commit(_, _), ref_message(w).\n');
    writeFileSync(include, word("one"));
    const inspect = () => JSON.parse(catalog.load(policy)).programInputs.find((input: { path: string }) => input.path === realpathSync.native(include))?.sha256;
    const run = async (pinned: boolean) => {
      const [report] = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [policy], root, store, output: "" }, undefined, view, undefined, pinned ? catalog : undefined));
      return report.diagnostics.map((row: { message: string }) => row.message);
    };
    expect(inspect()).toBe(createHash("sha256").update(word("one")).digest("hex"));
    writeFileSync(include, word("two"));
    expect(await run(true)).toEqual(["one"]);
    expect(await run(false)).toEqual(["two"]);
    expect(inspect()).toBe(createHash("sha256").update(word("two")).digest("hex"));
    expect(await run(true)).toEqual(["two"]);
  });

  it("uses the selected include library across catalogs and processes and preserves an inspected policy", () => {
    const root = checkout(), home = root + "-home", policy = join(home, "policy.rerail");
    mkdirPrivate(home);
    const library = process.env.RERAIL_RR_LIB ?? join(process.cwd(), "docs/rule-syntax/lib");
    for (const word of ["one", "two"]) {
      const dir = join(home, word);
      cpSync(library, dir, { recursive: true });
      writeFileSync(join(dir, "word.rerail"), `.decl ref_message(w: symbol)\nref_message("${word}").\n`);
    }
    writeFileSync(policy, '#include "word.rerail"\n.policy "words" revision 1\n.violation Seen(at: span,w: symbol) "{w}"\nSeen(@place("a.py",1),w) :- ref_message(w).\n');
    const script = `import { basename, join } from "node:path";
import { loadNativeBinding } from "./src/engine/native/native.ts";
const [root, home, policy, store, first, second] = process.argv.slice(2);
const engine = loadNativeBinding(), view = new engine.GitRevisionSource(root, "HEAD", "words");
const pinned = new engine.LoadedRrPolicies(store), next = new engine.LoadedRrPolicies(store);
function inspect(catalog, name) {
  process.env.RERAIL_RR_LIB = join(home, name);
  return JSON.parse(catalog.load(policy)).programInputs.find(row => basename(row.path) === "word.rerail" && row.sha256).path;
}
async function message(catalog) {
  const [run] = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [policy], root, store, output: "" }, undefined, view, undefined, catalog));
  if (run.error) throw Error(run.error);
  return run.diagnostics.map(row => row.message);
}
const result = [inspect(pinned, first), await message(pinned)];
if (second) result.push(inspect(next, second), await message(next), await message(pinned), inspect(pinned, second), await message(pinned));
console.log(JSON.stringify(result));`;
    const read = (store: string, ...names: string[]) => JSON.parse(execFileSync(process.execPath,
      ["--import", "tsx", "--input-type=module", "-", root, home, policy, store, ...names],
      { input: script, encoding: "utf8" }));
    for (const [a, b] of [["one", "two"], ["two", "one"]] as const) {
      const store = join(home, a + ".sqlite");
      const first = realpathSync.native(join(home, a, "word.rerail"));
      const second = realpathSync.native(join(home, b, "word.rerail"));
      expect(read(store, a)).toEqual([first, [a]]);
      expect(read(store, b)).toEqual([second, [b]]);
      expect(read(store, a, b)).toEqual([first, [a], second, [b], [a], second, [b]]);
    }
  }, 90_000);

  it("retains the inventory plans of a reused view after scope deletion and across stores", async () => {
    const root = checkout(), home = root + "-home";
    mkdirPrivate(home);
    const engine = loadNativeBinding(), policy = join(home, "files.rerail");
    writeFileSync(policy, `#include "core.rerail"
.policy "files" revision 1
.language python
.violation Seen(at: node) "identifier"
Seen(n) :- kind(n, "identifier").
`);
    const open = () => new engine.GitRevisionSource(root, "HEAD", "repeat");
    const view = open(), first = join(home, "first.sqlite"), other = join(home, "other.sqlite");
    const retained = (store: string, scope = "repeat") => queryContentStore<{ manifest_id: number }>(store,
      "SELECT manifest_id FROM analysis_scope_manifest WHERE scope=? ORDER BY manifest_id", ["named:" + scope]).map(row => row.manifest_id);
    const memoSpaces = (store: string) => queryContentStore<{ space: string }>(store,
      "SELECT DISTINCT hex(space) AS space FROM memo_entries ORDER BY space").map(row => row.space);
    const priming = join(home, "priming.sqlite");
    const inspected = new engine.LoadedRrPolicies(priming);
    inspected.load(policy);
    const evaluate = async (source: typeof view, store: string, publish: boolean, file = policy, scope = "repeat") => {
      const run = new engine.AnalysisScopeRun(store, scope, false, "test", 0);
      const loaded = store === first && file === policy ? inspected : undefined;
      const [report] = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [file], root, store, output: "" }, run, source, undefined, loaded));
      expect(report.diagnostics.length).toBeGreaterThan(0);
      expect(run.finish(publish)).toBeNull();
    };
    // A daemon can have already inspected these libraries for a different store.
    await evaluate(open(), priming, true);
    await evaluate(view, first, true);
    const baseline = retained(first);
    const baselineSpaces = new Set(memoSpaces(first));
    expect(baseline.length).toBeGreaterThan(2);
    expect(baselineSpaces.size).toBeGreaterThan(0);
    engine.deleteAnalysisScope(first, "repeat", false);
    await evaluate(view, first, false);
    expect(retained(first)).toEqual([]);
    await evaluate(view, first, true);
    expect(retained(first)).toEqual(baseline);
    await evaluate(view, other, true);
    const otherPlans = retained(other);
    expect(otherPlans).toHaveLength(baseline.length);
    expect(memoSpaces(other)).toHaveLength(baselineSpaces.size);
    engine.deleteAnalysisScope(other, "repeat", false);
    await evaluate(open(), other, true);
    expect(retained(other)).toEqual(otherPlans);
    const globalEntrySpaces = new Set([
      "rerail.prepared-space/v2", "rerail.part-space/v2", "rerail.plan-choices-space/v2", "rerail.kept-plans-space/v2",
      "rerail.memo_layer-space/v2", "rerail.phase0-graph-space/v2", "rerail.frame-space/v2", "rerail.combined-space/v2",
      "rerail.cost-models-space/v1", "rerail.slice-memo-space/v1", "rerail.compiled-plans-space/v1", "rerail.accel-models-space/v1",
      "rerail.corpus-statistics/v2", "rerail.corpus-runs/v1", "rerail.search-index/v1", "rerail.derivation/v1",
      "rerail.demand-estimates/v1", "rerail.prefilter/v1", "rerail.prefilter-vocabulary/v1",
    ].map(name => createHash("sha256").update(name).digest("hex").toUpperCase()));
    const keptSpaces = (store: string) => queryContentStore<{ space: string }>(store,
      "SELECT DISTINCT hex(space) AS space FROM facts_chain ORDER BY space")
      .map(row => row.space)
      .filter(space => !globalEntrySpaces.has(space));
    await engine.collectAnalysisCacheAsync(first);
    const baselineKept = new Set(keptSpaces(first));
    const control = join(home, "control.rerail");
    writeFileSync(control, readFileSync(policy, "utf8").replace('policy "files"', 'policy "control"').replace('kind(n, "identifier")', 'kind(n, "integer")'));
    await evaluate(open(), first, true, control, "release-only");
    const allKept = keptSpaces(first);
    const added = allKept.filter(space => !baselineKept.has(space));
    const shared = allKept.filter(space => baselineKept.has(space));
    const memoRows = (spaces: string[]) => queryContentStore<{ count: number }>(first,
      "SELECT count(*) AS count FROM facts_chain WHERE hex(space) IN (SELECT value FROM json_each(?))",
      [JSON.stringify(spaces)])[0]!.count;
    const addedBeforeDelete = memoRows(added);
    expect(addedBeforeDelete).toBeGreaterThan(0);
    expect(memoRows(shared)).toBeGreaterThan(0);
    engine.deleteAnalysisScope(first, "release-only", false);
    expect(memoRows(added)).toBe(addedBeforeDelete);
    for (let pass = 0; pass < 16 && (added.filter(space => memoRows([space]) === 0).length < 2 || retained(first).length !== baseline.length); pass++) {
      await engine.collectAnalysisCacheAsync(first);
    }
    // `control`'s exclusive per-plan spaces drop to 0 rows; any shared library `CHOICES` space lazily flushed on
    // `control` stays held by `"repeat"`'s live plan.
    const dropped = added.filter(space => memoRows([space]) === 0);
    expect(dropped.length).toBeGreaterThanOrEqual(2);
    expect(memoRows(shared)).toBeGreaterThan(0);
    expect(retained(first)).toEqual(baseline);
    const profile = join(home, "reopened");
    const count = execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", root, policy, first], {
      encoding: "utf8", env: { ...process.env, RERAIL_PROFILE: profile },
      input: `import { loadNativeBinding } from "./src/engine/native/native.ts";
        const [repo, policy, store] = process.argv.slice(2), engine = loadNativeBinding();
        const view = new engine.GitRevisionSource(repo, "HEAD", "repeat");
        const run = new engine.AnalysisScopeRun(store, "repeat", false, "reopened", 0);
        const [report] = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [policy], root: repo, store, output: "" }, run, view));
        if (run.finish(true) != null) throw Error("cache publication failed");
        console.log(report.diagnostics.length);`,
    });
    expect(Number(count)).toBeGreaterThan(0);
    const trace = readFileSync(join(profile, "profile.txt"), "utf8");
    expect(trace).toMatch(/^\s*count\s+[1-9]\d*\s+rr\.embedded_program_hits$/mu);
    const repeated = trace.split("\n")
      .filter(line => /^\s*count\s+[1-9]\d*\s+(rr\.embedded_program_compiles$|git\.tree_decodes$|source_tape\.(?:parses$|input\.))/u.test(line));
    expect(repeated).toEqual([]);
  }, 60_000);

  it("keeps findings from healthy policies in either order when a references setting fails", async () => {
    const root = checkout();
    const valid = join(root, "valid.rerail"), invalid = join(root, "invalid.rerail");
    writeFileSync(valid, '#include "git.rerail"\n.policy "good" revision 1\n.violation Seen(at: span) "found"\nSeen(@place("git", 1)) :- git_source_commit(_, _).\n');
    writeFileSync(invalid, '#include "core.rerail"\n#include "python/references.rerail"\n.policy "bad" revision 1\n.language python\n.references {"unknownParameter":true}\n.violation V(at: node) "edge"\nV(n) :- reference_edge(n,_,_).\n');
    for (const rr of [[valid, invalid], [invalid, valid]]) {
      const report = await scan(root, { revision: "HEAD", analysisScope: "partial-policies", rr });
      expect(report.status).toBe("failed");
      expect(report.violations.map(row => row.message)).toEqual(["found"]);
      expect(report.failures).toEqual([expect.objectContaining({ path: invalid, ruleId: "bad", message: expect.stringContaining("unknownParameter") })]);
    }
  }, 30_000);

  it("rejects duplicate explicit policy IDs and leaves no named ownership", async () => {
    const root = checkout();
    const databasePath = join(`${root}-home`, "rerail.sqlite");
    const policy = (message: string) => `#include "git.rerail"\n.policy "same" revision 1\n.violation Seen(at: span) "${message}"\nSeen(@place("tree", 1)) :- git_source_tree(_, _).\n`;
    const files = [join(root, "one.rerail"), join(root, "two.rerail")];
    files.forEach((file, index) => writeFileSync(file, policy(`message ${index}`)));
    const report = await scan(root, { revision: "HEAD", analysisScope: "duplicates", rr: files, databasePath });
    expect(report.status).toBe("failed");
    expect(report.failures[0]?.message).toContain("duplicate .rerail policy ID");
    expect(queryContentStore(scanContentStore(databasePath),
      "SELECT scope FROM analysis_scope_manifest WHERE scope = 'named:duplicates' OR scope LIKE 'pending:%'")).toEqual([]);
  });

  it("discovers worktree .rerail policies and reports their source spans", async () => {
    const root = checkout();
    const databasePath = join(`${root}-home`, "rerail.sqlite");
    const policy = join(root, ".rerail", "rules", "call.rerail");
    writeFileSync(policy, `#include "core.rerail"\n.policy "find-call" revision 1\n.mode block\n.language python\n.violation Call(at: node) "call"\nCall(n) :- kind(n, "call").\n`);
    writeFileSync(join(root, "f.py"), "x = f(1)\n");
    git(root, "add", "f.py");
    git(root, "commit", "-qm", "call fixture");
    const options = { revision: "HEAD", analysisScope: "catalog", databasePath };
    const before = await scan(root, options);
    expect(before.status, JSON.stringify(before.failures)).toBe("completed");
    expect(before.rules.find(row => row.ruleId === "find-call")).toMatchObject({ mode: "block" });
    const finding = before.violations.find(row => row.ruleId === "find-call");
    expect(finding).toMatchObject({ path: "f.py", start: { line: 1, column: 5 }, end: { line: 1, column: 9 }, mode: "log" });
    writeFileSync(join(root, "f.py"), "# moved\nx = f(1)\n");
    git(root, "add", "f.py");
    git(root, "commit", "-qm", "shift the call");
    const after = await scan(root, options);
    expect(after.status, JSON.stringify(after.failures)).toBe("completed");
    expect(after.rules.find(row => row.ruleId === "find-call")).toMatchObject({ mode: "block" });
    expect(after.violations.find(row => row.ruleId === "find-call")).toMatchObject({ start: { line: 2, column: 5 }, end: { line: 2, column: 9 }, mode: "log", fingerprint: finding!.fingerprint });
  });

  it("keeps --rules-ref policies, includes, and provenance pinned if the ref moves", async () => {
    const root = checkout();
    const databasePath = join(`${root}-home`, "rerail.sqlite");
    const policy = join(root, ".rerail/rules/ref.rerail");
    const include = join(root, ".rerail/rules/lib/ref-data.rerail");
    mkdirSync(join(root, ".rerail/rules/lib"));
    writeFileSync(policy, `#include "git.rerail"\n#include "lib/ref-data.rerail"\n.policy "ref-policy" revision 1\n.mode block\n.violation Seen(at: span, text: symbol) "{text}"\nSeen(@place("commit", 1), s) :- git_source_commit(_, _), ref_message(s).\n`);
    writeFileSync(include, '.decl ref_message(text: symbol)\nref_message("approved include").\n');
    git(root, "add", ".rerail/rules/ref.rerail", ".rerail/rules/lib/ref-data.rerail");
    git(root, "commit", "-qm", "approved policy");
    const approved = git(root, "rev-parse", "HEAD");
    writeFileSync(include, '.decl ref_message(text: symbol)\nref_message("new include").\n');
    git(root, "add", ".rerail/rules/lib/ref-data.rerail");
    git(root, "commit", "-qm", "changed include");
    const changed = git(root, "rev-parse", "HEAD");
    const options = { revision: "HEAD", analysisScope: "ref", databasePath };
    git(root, "branch", "review-rules", approved);
    const prototype = loadNativeBinding().CodeRuleDslWorkspace.prototype;
    const page = prototype.resultPageAsync;
    const move = vi.spyOn(prototype, "resultPageAsync").mockImplementationOnce(function (this: typeof prototype, ...args) {
      git(root, "update-ref", "refs/heads/review-rules", changed);
      return page.call(this, ...args);
    });
    let old: ScanReport;
    try {
      old = await scan(root, { ...options, rulesRef: "review-rules" });
      expect(move).toHaveBeenCalled();
    } finally { move.mockRestore(); }
    expect(old.status, JSON.stringify(old.failures)).toBe("completed");
    const provenance = { kind: "ref", ref: "review-rules", commit: approved };
    expect(old.rulesSource).toEqual(provenance);
    expect(old.rules).toEqual(expect.arrayContaining([
      expect.objectContaining({ ruleId: "needle", source: { ...provenance, id: "needle", packId: null } }),
      expect.objectContaining({ ruleId: "ref-policy", mode: "block", source: { ...provenance, id: ".rerail/rules/ref.rerail", packId: null } }),
    ]));
    expect(old.violations).toEqual(expect.arrayContaining([expect.objectContaining({ ruleId: "ref-policy", message: "approved include", mode: "log" })]));
    const current = await scan(root, { ...options, rulesRef: "review-rules" });
    expect(current.status, JSON.stringify(current.failures)).toBe("completed");
    expect(current.rulesSource).toEqual({ ...provenance, commit: changed });
    expect(current.violations).toEqual(expect.arrayContaining([expect.objectContaining({ ruleId: "ref-policy", message: "new include", mode: "log" })]));
  });

  it("fails the CLI when a selected .rerail policy cannot load", async () => {
    const root = checkout();
    rmSync(join(root, ".rerail/rules/needle.json"));
    writeFileSync(join(root, ".rerail/rules/broken.rerail"), '.policy "broken" revision 1\n');
    git(root, "add", ".rerail/rules/needle.json", ".rerail/rules/broken.rerail");
    git(root, "commit", "-qm", "broken policy");
    const home = `${root}-home`;
    vi.stubEnv("RERAIL_HOME", home);
    try {
      for (const rulesRef of [[], ["--rules-ref", "HEAD"]]) {
        let output = "";
        const exit = await runAuditCommand("scan", ["--repo", root, "--revision", "HEAD", "--analysis-scope", "ci", "--json", "--no-send", "--fail-on-violations", ...rulesRef], {
          home, stdout: { write: text => { output += text; return true; } },
        });
        expect(exit).toBe(1);
        expect(JSON.parse(output)).toMatchObject({ status: "failed", rules: [], failures: [expect.objectContaining({
          code: "adapter-error", path: expect.stringMatching(/broken\.rerail$/u), ruleId: "broken",
          message: expect.stringMatching(/^(?:\/|[A-Za-z]:\\).*broken\.rerail: no \.violation declarations/u),
        })] });
      }
    } finally { vi.unstubAllEnvs(); }
  });

  it("reports the registered repository for an explicit .rerail policy after the remote changes", async () => {
    const root = checkout();
    const databasePath = join(`${root}-home`, "rerail.sqlite");
    git(root, "remote", "add", "origin", "https://example.com/example/original.git");
    const db = openRerailDatabase(databasePath);
    const registered = recordCheckout(db, root, "person");
    db.$client.close();
    git(root, "remote", "set-url", "origin", "https://example.com/example/renamed.git");
    const policy = join(root, "commit.rerail");
    writeFileSync(policy, `#include "git.rerail"\n.policy "metadata" revision 1\n.violation Seen(at: span) "tree"\nSeen(@place("commit", 1)) :- git_source_tree(_, _).\n`);
    const before = readFileSync(databasePath);
    const report = await scan(root, { rr: [policy], revision: "HEAD", analysisScope: "identity", databasePath });
    expect(report.status).toBe("completed");
    expect(report.repository.key).toBe(registered.repositoryKey);
    expect(readFileSync(databasePath)).toEqual(before);
  });

  it("retains the evaluated span and fingerprint when the working file changes after evaluation", async () => {
    const root = checkout();
    const policy = join(root, "call.rerail");
    const file = join(root, "f.py");
    writeFileSync(policy, `#include "core.rerail"\n.policy "find-call" revision 1\n.language python\n.violation Call(at: node) "call"\nCall(n) :- kind(n, "call").\n`);
    writeFileSync(file, "x = f(1)\n");
    const baseline = await scan(root, { rr: [policy] });
    const binding = loadNativeBinding();
    const evaluate = binding.scanRrPoliciesAsync;
    const edit = vi.spyOn(binding, "scanRrPoliciesAsync").mockImplementation(async (...args) => {
      const result = await evaluate(...args);
      writeFileSync(file, "# changed after evaluation\nx = f(1)\n");
      return result;
    });
    try {
      const report = await scan(root, { rr: [policy] });
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      expect(report.violations[0]).toMatchObject({ path: "f.py", start: { line: 1, column: 5 }, end: { line: 1, column: 9 } });
      expect(report.violations).toEqual(baseline.violations);
    } finally { edit.mockRestore(); }
  });

  it("classifies the same revision file for configured and explicit .rerail policies", async () => {
    const root = checkout();
    writeFileSync(join(root, ".gitignore"), "ignored\n");
    git(root, "add", ".gitignore");
    git(root, "commit", "-qm", "named text file");
    const policy = join(root, ".rerail/rules/language.rerail");
    writeFileSync(policy, `#include "core.rerail"\n#include "source-language.rerail"\n.policy "language-label" revision 1\nsource_language_request(".gitignore").\n.violation Label(at: span, label: symbol) "{label}"\nLabel(@place(".gitignore", 1), g) :- source_language(".gitignore", g).\n`);
    const options = { revision: "HEAD", analysisScope: "registry" };
    const configured = await scan(root, options);
    const explicit = await scan(root, { ...options, rr: [policy] });
    const labels = (report: ScanReport) => report.violations.filter(row => row.ruleId === "language-label").map(row => row.message);
    expect(labels(configured)).toEqual(["text"]);
    expect(labels(explicit)).toEqual(labels(configured));
  });

  it("keeps excluded worktree names out of the durable language classifier", async () => {
    const root = checkout();
    const home = `${root}-home`;
    const store = join(home, "content.sqlite");
    const secret = "untracked-private-client-7db9.pem";
    const ignored = "ignored-private-client-1b07.py";
    writeFileSync(join(root, secret), "certificate");
    writeFileSync(join(root, ".gitignore"), "*.hidden.py\n");
    const ignoredPath = ignored.replace(".py", ".hidden.py");
    writeFileSync(join(root, ignoredPath), "NEEDLE");
    const document = { ...(needle("wide", "NEEDLE") as object), scope: { include: ["**/*"], exclude: [] } };
    writeRule(root, "needle.json", document);
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    try {
      const report = await scan(root);
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      expect(report.violations.map(v => v.path)).toContain("a.py");
      expect(report.violations.map(v => v.path)).not.toContain(ignoredPath);
      // What the store keeps on disk: its file and the folders beside it (its memo, its tapes and sources, its atoms'
      // blocks, its kept facts), every file in them.
      const filesOf = (path: string): string[] => !existsSync(path) ? []
        : statSync(path).isDirectory() ? fs.readdirSync(path).flatMap(name => filesOf(join(path, name))) : [path];
      const kept = [store, ...[".memo", ".objects", ".atoms", ".facts"].flatMap(suffix => filesOf(store + suffix))];
      expect(kept.some(path => path.startsWith(store + ".atoms")), "the atoms' blocks are on disk").toBe(true);
      for (const basename of [secret, ignoredPath]) {
        expect(kept.filter(path => readFileSync(path).includes(Buffer.from(basename))), basename).toEqual([]);
      }
    } finally { vi.unstubAllEnvs(); }
  });

  it("retains language decisions across inventory batches and process restarts", () => {
    const root = checkout();
    const home = `${root}-home`;
    mkdirPrivate(home);
    // More than two 4096-file batches. Only the Python file needs parsing.
    for (let i = 0; i < 8204; i++) writeFileSync(join(root, `unlisted-${i}.unlisted`), "");
    writeRule(root, "needle.json", {
      format: "rerail.policy/v1", id: "python", revision: 1, mode: "log", scope: { include: ["**/*"], exclude: [] },
      clauses: [{ id: "assignment", violation: { code: "ASSIGN", anchor: "witness.span", message: "assignment" },
        forbid: { ast: { language: "python", rule: { kind: "assignment" } } } }],
    });
    const evaluate = (state: string) => {
      const profile = join(home, state);
      const report: ScanReport = JSON.parse(execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", root, home], {
        encoding: "utf8", env: { ...process.env, RERAIL_PROFILE: profile, RERAIL_CONTENT_STORE_PATH: join(home, "content.sqlite") },
        input: `
          import { join } from "node:path";
          import { runHeadlessScan } from "./src/cli/headless-scan.ts";
          const [repo, home] = process.argv.slice(2);
          console.log(JSON.stringify(await runHeadlessScan({ repo, databasePath: join(home, "rerail.sqlite"), scope: "repository", packs: [], version: "test" })));
        `,
      }));
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      expect(report.violations.map(v => v.path)).toContain("a.py");
      return Number(readFileSync(join(profile, "profile.txt"), "utf8").match(/^\s*count\s+(\d+)\s+source_language\.evaluations$/mu)?.[1] ?? 0);
    };
    expect(evaluate("cold")).toBeGreaterThan(0);
    expect(evaluate("reopened")).toBe(0);
  }, 120_000);

  it("reopens the store after registry and parser version changes", () => {
    const root = checkout();
    const home = `${root}-home`;
    mkdirPrivate(home);
    const priorPaths = ["a.py", "c.py", "d.py", "e.py", "f.py"];
    for (const [i, path] of priorPaths.entries()) writeFileSync(join(root, path), `a = f(${i})\n`);
    writeFileSync(join(root, "b.sample"), "b = g(2)\n");
    git(root, "add", ...priorPaths, "b.sample");
    git(root, "commit", "-qm", "files for both registry versions");
    const store = join(home, "store.sqlite");
    writeFileSync(join(home, "policy.rerail"), `
#include "core.rerail"
#include "source-language.rerail"
.policy "source-version" revision 1
.language python
.violation Call(at: node) "call"
.violation LanguageKey(at: span, key: symbol) "{key}"
Call(n) :- kind(n, "call").
${[...priorPaths, "b.sample"].map(path => `source_language_request("${path}").`).join("\n")}
LanguageKey(@place(path, 1), k) :- source_language_key(path, k, _).
`);
    const script = `
      import { join } from "node:path";
      import { loadNativeBinding } from "./src/engine/native/native.ts";
      const [root, home, index, registry] = process.argv.slice(2);
      const engine = loadNativeBinding();
      const source = new engine.GitRevisionSource(root, "HEAD", "versions");
      source.setSourceLanguages(JSON.stringify({ names: {}, suffixes: JSON.parse(registry) }));
      const store = join(home, "store.sqlite");
      const run = new engine.AnalysisScopeRun(store, "versions", false, index, 0);
      const [report] = JSON.parse(await engine.scanRrPoliciesAsync({ paths: [join(home, "policy.rerail")], root, store, output: join(home, "out-" + index) }, run, source));
      const paths = report.diagnostics.filter(finding => finding.code === "Call").map(finding => finding.path).sort();
      const keys = Object.fromEntries(report.diagnostics.filter(finding => finding.code === "LanguageKey").map(finding => [finding.path, finding.message]));
      console.log(JSON.stringify({ paths, keys, warning: run.finish(true) }));
    `;
    const measure = (index: number, registry: Record<string, string>, grammar: string) => {
      const profile = join(home, `profile-${index}`);
      const output = execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", root, home, String(index), JSON.stringify(registry)], {
        input: script, encoding: "utf8", env: { ...process.env, RERAIL_PROFILE: profile, RERAIL_TEST_GRAMMAR_BUILD_ID: grammar.repeat(32) },
      });
      const { paths, keys, warning } = JSON.parse(output) as { paths: string[]; keys: Record<string, string>; warning: string | null };
      expect(warning).toBeNull();
      const counters = new Map([...readFileSync(join(profile, "profile.txt"), "utf8")
        .matchAll(/^\s*count\s+(\d+)\s+(source_(?:language|tape)\.[a-z]+)$/gmu)]
        .map(([, count, name]) => [name, Number(count)]));
      const tapes = queryContentStore<{ version: string; count: number }>(store,
        "SELECT printf('%015x', grammar_version) AS version, count(*) AS count FROM tape_objects GROUP BY grammar_version ORDER BY grammar_version");
      return { paths, keys, classifications: counters.get("source_language.evaluations") ?? 0,
        parses: counters.get("source_tape.parses") ?? 0, tapes };
    };
    const original = { ".py": "python" };
    const extended = { ...original, ".sample": "python" };
    const cold = measure(0, original, "a");
    const allPaths = [...priorPaths, "b.sample"].sort();
    expect(cold.paths).toEqual(priorPaths);
    expect(Object.keys(cold.keys).sort()).toEqual(allPaths);
    expect(cold.classifications).toBeGreaterThan(0);
    expect(cold.parses).toBeGreaterThan(0);
    expect(measure(1, original, "a")).toEqual({ ...cold, classifications: 0, parses: 0 });
    const relabeled = measure(2, extended, "a");
    expect(relabeled.paths).toEqual(allPaths);
    for (const path of priorPaths) expect(relabeled.keys[path]).toBe(cold.keys[path]);
    expect(relabeled.keys["b.sample"]).not.toBe(cold.keys["b.sample"]);
    expect(relabeled.classifications).toBeGreaterThan(0);
    expect(relabeled.parses).toBe(1);
    expect(relabeled.tapes[0]?.count).toBe(cold.tapes[0]!.count + 1);
    // Test hooks let a new process change the parser build ID without rebuilding the addon.
    if (cold.tapes[0]?.version === "a".repeat(15)) {
      const reparsed = measure(3, extended, "b");
      expect(reparsed.paths).toEqual(relabeled.paths);
      expect(reparsed.keys).toEqual(relabeled.keys);
      expect(reparsed.classifications).toBe(0);
      expect(reparsed.parses).toBe(allPaths.length);
      expect(reparsed.tapes).toEqual([...relabeled.tapes, { version: "b".repeat(15), count: allPaths.length }]);
    }
  }, 20_000);

  it("changes only the renamed file's grammar in both worktree and Git scans", async () => {
    const root = checkout();
    const home = `${root}-home`;
    const databasePath = join(home, "rerail.sqlite");
    const tapeRows = (store: string) => queryContentStore<{ tape_id: number; source_id: number; grammar_id: number }>(
      store, "SELECT tape_id, source_id, grammar_id FROM tape_objects",
    );
    const rule = (language: string, kind: string) => ({
      format: "rerail.policy/v1", id: `rename-${language}`, revision: 1, mode: "log",
      scope: { include: ["a.py", "a.json", "b.py"], exclude: [] },
      clauses: [{
        id: "dictionary", violation: { code: language.toUpperCase(), anchor: "witness.span", message: language },
        forbid: { ast: { language, rule: { kind } } },
      }],
    });
    writeRule(root, "rename-python.json", rule("python", "dictionary"));
    writeRule(root, "rename-json.json", rule("json", "object"));
    writeFileSync(join(root, "a.py"), '{"changed_extension": 1}\n');
    writeFileSync(join(root, "b.py"), '{"stable_extension": 2}\n');
    git(root, "add", "a.py", "b.py");
    git(root, "commit", "-qm", "Python files");
    const modes = ["worktree", "git"] as const;
    const evaluate = async (mode: typeof modes[number]) => {
      const store = join(home, `${mode}.sqlite`);
      vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
      const report = await scan(root, {
        databasePath,
        ...(mode === "git" ? { revision: "HEAD", analysisScope: "rename" } : {}),
      });
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      return {
        findings: report.violations.map(finding => [finding.path, finding.message]).sort(),
        tapes: tapeRows(store),
      };
    };
    try {
      const before = new Map<typeof modes[number], ReturnType<typeof tapeRows>>();
      for (const mode of modes) {
        const result = await evaluate(mode);
        expect(result.findings).toEqual([["a.py", "python"], ["b.py", "python"]]);
        before.set(mode, result.tapes);
      }
      git(root, "mv", "a.py", "a.json");
      git(root, "commit", "-qm", "rename to JSON");
      for (const mode of modes) {
        const result = await evaluate(mode);
        expect(result.findings).toEqual([["a.json", "json"], ["b.py", "python"]]);
        const previous = before.get(mode)!;
        const added = result.tapes.filter(tape => !previous.some(old => old.tape_id === tape.tape_id));
        expect(added).toHaveLength(1);
        expect(previous.some(old => old.source_id === added[0]!.source_id && old.grammar_id !== added[0]!.grammar_id)).toBe(true);
        expect(result.tapes.some(tape => previous.some(old => old.source_id !== added[0]!.source_id && old.tape_id === tape.tape_id)),
          JSON.stringify({ mode, previous, current: result.tapes })).toBe(true);
      }
    } finally { vi.unstubAllEnvs(); }
  }, 30_000);

  it("adopts a new worktree suffix while keeping tapes for the existing suffixes", () => {
    const root = checkout();
    const home = `${root}-home`;
    const store = join(home, "worktree.sqlite");
    writeRule(root, "needle.json", {
      format: "rerail.policy/v1", id: "suffixes", revision: 1, mode: "log",
      scope: { include: ["a.py", "b.sample"], exclude: [] },
      clauses: [{
        id: "call", violation: { code: "CALL", anchor: "witness.span", message: "call" },
        forbid: { ast: { language: "python", rule: { kind: "call" } } },
      }],
    });
    writeFileSync(join(root, "a.py"), "f(1)\n");
    writeFileSync(join(root, "b.sample"), "f(2)\n");
    git(root, "add", "a.py", "b.sample");
    git(root, "commit", "-qm", "two source suffixes");
    const script = `
      import { join } from "node:path";
      import { SOURCE_LANGUAGES } from "./src/engine/code-rule/code-rule-languages.ts";
      const [repo, home, extended] = process.argv.slice(2);
      if (extended === "yes") SOURCE_LANGUAGES.set(".sample", "python");
      const { runHeadlessScan } = await import("./src/cli/headless-scan.ts");
      console.log(JSON.stringify(await runHeadlessScan({
        repo, databasePath: join(home, "rerail.sqlite"), scope: "repository", packs: [], version: "test",
      })));
    `;
    const evaluate = (extended: string) => {
      const report = JSON.parse(execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-", root, home, extended], {
        input: script, encoding: "utf8", env: { ...process.env, RERAIL_CONTENT_STORE_PATH: store },
      })) as ScanReport;
      expect(report.status, JSON.stringify(report.failures)).toBe("completed");
      return {
        paths: report.violations.map(finding => finding.path),
        tapes: queryContentStore<{ tape_id: number }>(store, "SELECT tape_id FROM tape_objects ORDER BY tape_id").map(row => row.tape_id),
      };
    };
    const initial = evaluate("no");
    expect(initial.paths).toEqual(["a.py"]);
    expect(initial.tapes).toHaveLength(1);
    expect(evaluate("no")).toEqual(initial);
    const extended = evaluate("yes");
    expect(extended.paths).toEqual(["a.py", "b.sample"]);
    expect(extended.tapes).toHaveLength(2);
    expect(extended.tapes).toContain(initial.tapes[0]);
  }, 30_000);
});
