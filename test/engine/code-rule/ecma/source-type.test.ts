import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, realpath, unlink, utimes, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AuditInput, AuditRecorder, AuditResult, AuditScope } from "../../../../src/engine/audit/audit.js";
import type { CodeRuleEdit, RuleSteerDelivery } from "../../../../src/engine/code-rule/code-rule.js";
import { droppedSteers } from "../../../support/steers.js";
import { bundledCodeRuleDslDirectory } from "../../../../src/engine/code-rule/code-rule-compile.js";
import { languageFor, NativeCodeRuleEnforcer, sourceFactsCache, sourceFileFacts } from "../../../../src/engine/code-rule/code-rule-enforcer.js";
import { codeRuleSchema } from "../../../../src/engine/code-rule/code-rule-schema.js";
import type { CodeRule } from "../../../../src/engine/code-rule/code-rule-schema.js";
import { loadNativeBinding } from "../../../../src/engine/native/native.js";
import { ENGINE_CALL_DEADLINE_MS } from "../../../../src/engine/native/engine-call-deadline.js";
import { testCodeRuleCatalog } from "../../../support/repository-rules.js";
import { linkFolder } from "../../../support/platform/links.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

// What an ECMA file's nearest package.json gives it: the module system a query that leaves `languageOptions.sourceType`
// unset reads (its `type`), and what `file.package` and `file.jsxRuntime` read. Repository audits (native index and host
// walk), edits and stateless snapshots must all send the same facts, a snapshot holding the package.json files must
// derive them alike, and a changed manifest must change the next result.

const roots: string[] = [];
afterEach(async () => { await Promise.all(roots.splice(0).map(root => removeFolder(root))); });

async function directory(prefix: string): Promise<string> {
  const root = await realpath(await mkdtemp(join(tmpdir(), prefix)));
  roots.push(root);
  return root;
}

type Sources = Record<string, string>;

async function repository(git: boolean, sources: Sources): Promise<string> {
  const root = await directory("rerail-package-facts-");
  for (const [path, source] of Object.entries(sources)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), source);
  }
  if (git) {
    execFileSync("git", ["init", "--quiet"], { cwd: root });
    execFileSync("git", ["add", "--force", "--", ...Object.keys(sources)], { cwd: root });
    execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", "commit", "--quiet", "-m", "seed"], { cwd: root });
  }
  return root;
}

/** Violations per `path code`. */
function counted(violations: ReadonlyArray<{ path?: string | undefined; code: string }>): Record<string, number> {
  const counts: Record<string, number> = {};
  for (const violation of violations) {
    const key = `${violation.path ?? ""} ${violation.code}`;
    counts[key] = (counts[key] ?? 0) + 1;
  }
  return counts;
}

/**
 * An enforcer over `workspaceRoot` with `codeRule` (a function lets it change between edits; snapshots read the first),
 * edits audited in `scope` (touched-files by default), and the three ways a file reaches the engine. `sources` holds
 * what edits and snapshots send for each path; `ecmaPaths` are the files they send.
 */
async function enforcerFor(workspaceRoot: string, codeRule: CodeRule | (() => CodeRule), sources: Sources, scope?: AuditScope, delivery?: RuleSteerDelivery) {
  const current = typeof codeRule === "function" ? codeRule : () => codeRule;
  const home = await directory("rerail-package-facts-catalog-");
  const capabilitiesPath = join(home, "capabilities.json");
  await writeFile(capabilitiesPath, await readFile(join(bundledCodeRuleDslDirectory(), "capabilities.json")));
  const audits = new Map<string, AuditInput & { result?: AuditResult }>();
  const recorder: AuditRecorder = {
    start(input) { const auditId = `run-${audits.size + 1}`; audits.set(auditId, { ...input, paths: [...input.paths] }); return auditId; },
    finish(auditId, result) { audits.get(auditId)!.result = result; },
    progress(auditId, result) { audits.get(auditId)!.result = { status: "completed", ...result }; },
    interrupt() {},
  };
  /**
   * The steers the enforcer published (revision, sources they speak for, text), and the sources it revised. A revision
   * of a source drops the steers that speak for it, as the runtime drops queued ones, and hands back the other sources
   * they spoke for.
   */
  const steers: Array<{ revision: number | undefined; scope: readonly string[]; content: string }> = [];
  const revisions: Array<{ revision: number; paths: readonly string[] }> = [];
  const enforcer = new NativeCodeRuleEnforcer(testCodeRuleCatalog(() => [current()], capabilitiesPath), {
    workspaceRoot, audits: recorder, scope: scope ?? "touched-files",
    steerDelivery: delivery ?? {
      requestSteer: async (_session, _delivery, content, metadata) => {
        steers.push({ revision: metadata?.revision, scope: metadata?.scope ?? [], content });
        return undefined;
      },
      revised: (_session, revision, paths) => {
        revisions.push({ revision, paths: [...paths] });
        const dropped = steers.filter(steer => (steer.revision ?? 0) < revision && steer.scope.some(path => paths.includes(path)));
        steers.splice(0, steers.length, ...steers.filter(steer => !dropped.includes(steer)));
        return [...new Set(dropped.flatMap(steer => steer.scope))].filter(path => !paths.includes(path));
      },
    },
  });
  await enforcer.openWorkspace("package-facts");
  const ecmaPaths = Object.keys(sources).filter(path => ["javascript", "typescript", "tsx"].includes(languageFor(path) ?? ""));
  /** One log-only repository audit: violations per path and code, and the failures. */
  const audit = async () => {
    const [auditId] = await enforcer.audit("package-facts", { scope: "repository", mode: "log" });
    const result = audits.get(auditId!)?.result;
    return { status: result?.status, reported: counted(result?.violations ?? []), failures: result?.failures ?? [] };
  };
  /** The workspace's evaluation of `edits`, by default one that writes each ECMA file's source again. */
  let revision = 0;
  const edit = async (edits: CodeRuleEdit[] = ecmaPaths.map(path => ({ path, language: languageFor(path)!, generatedText: sources[path]! }))) => {
    const before = audits.size;
    revision += 1;
    await enforcer.auditGeneratedEdits("package-facts", { revision, checkpoints: ["edit"], edits });
    await enforcer.settle();
    const results = [...audits.values()].slice(before).map(entry => entry.result);
    expect(results.length).toBe(edits.length);
    expect(results.every(result => result?.status === "completed" && (result.failures ?? []).length === 0)).toBe(true);
    return counted(results.flatMap(result => result?.violations ?? []));
  };
  const compiled = loadNativeBinding().CodeRuleDslRuntime.compile(JSON.stringify(current()), "json", await readFile(capabilitiesPath, "utf8"));
  const evaluate = (files: ReadonlyArray<Record<string, unknown>>) => {
    const input = JSON.stringify({ format: "rerail.repository-snapshot/v1", revision: 0, facts: [], files });
    const result = JSON.parse(compiled.evaluate(input, "report")) as { violations: Array<{ path?: string; code: string }>; failures: unknown[] };
    expect(result.failures).toEqual([]);
    return counted(result.violations);
  };
  /** A stateless evaluation of every ECMA file with the facts the host sends. */
  const snapshot = async () =>
    evaluate(await Promise.all(ecmaPaths.map(async path => ({
      path,
      language: languageFor(path),
      source: sources[path]!,
      ...(await sourceFileFacts(workspaceRoot, path, languageFor(path)!, undefined, compiled.readsServerGraph())),
    }))));
  /**
   * A stateless evaluation of the same files without facts, beside the package.json, ignore and tsconfig.json files on
   * disk.
   */
  const derived = async () => {
    const manifests = await Promise.all(
      Object.keys(sources)
        .filter(path => /(?:^|\/)(?:package\.json|\.npmignore|\.gitignore|(?:ts|js)config[^/]*\.json)$/.test(path))
        .map(async path => ({ path, language: languageFor(path), source: await readFile(join(workspaceRoot, path), "utf8") })),
    );
    return evaluate([...manifests, ...ecmaPaths.map(path => ({ path, language: languageFor(path), source: sources[path]! }))]);
  };
  return {
    audit, edit, snapshot, derived, steers, revisions, enforcer, audits,
    /** How many audits the enforcer started. */
    auditCount: () => audits.size,
    /** The violations the audits started after the first `before` reported, per path and code. */
    reportedSince: (before: number) => counted([...audits.values()].slice(before).flatMap(entry => entry.result?.violations ?? [])),
    acceptsPath: (path: string) => enforcer.acceptsPath(path),
    close: () => enforcer.close(),
  };
}

async function timeOut(enforcer: NativeCodeRuleEnforcer, start: () => unknown) {
  const workspace = loadNativeBinding().CodeRuleDslWorkspace.prototype;
  const started = Promise.withResolvers<void>();
  const inline = vi.spyOn(workspace, "tryApply").mockReturnValueOnce(null);
  const pending = vi.spyOn(workspace, "applyBufferAsync").mockImplementationOnce(() => {
    started.resolve();
    return new Promise<string>(() => {});
  });
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
  try {
    await start();
    await Promise.race([started.promise, enforcer.settleGeneratedEdits()]);
    await vi.advanceTimersByTimeAsync(ENGINE_CALL_DEADLINE_MS);
  } finally {
    vi.useRealTimers();
    inline.mockRestore();
    pending.mockRestore();
  }
  await enforcer.settleGeneratedEdits();
}

const MODES = [
  ["the native repository index (Git checkout)", true],
  ["the host's directory walk", false],
] as const;

describe("a JavaScript or TypeScript file's module system", () => {
  /** `require` as a declared global: CommonJS files only. */
  const CODE_RULE = codeRuleSchema.parse({
    format: "rerail.policy/v1", id: "source-type:require", revision: 1, mode: "steer",
    scope: { include: ["**/*"], exclude: [] },
    clauses: [{
      id: "require",
      violation: { code: "REQUIRE", anchor: "witness.span", message: "CommonJS require" },
      forbid: { ast: { language: "typescript", languageOptions: {}, rule: { kind: "identifier", resolves: { global: ["require"] } } } },
    }],
  });
  const SOURCES: Sources = {
    "package.json": "{}\n",
    "lib/plain.js": "module.exports = require('x');\n",
    "lib/esm.js": "import x from 'x';\nexport default require;\n",
    "lib/s.cjs": "exports.a = require('x');\n",
    "lib/m.mjs": "export const a = require;\n",
    "esm/package.json": '{ "type": "module" }\n',
    "esm/a.js": "module.exports = require('x');\n",
    // Node runs a .ts file as it runs a .js one, detecting after type stripping: a type-only import is no module syntax.
    "lib/plain.ts": "import type { A } from 'a';\nmodule.exports = require('x');\n",
    "lib/esm.ts": "import x from 'x';\nexport default require;\n",
    "esm/b.ts": "module.exports = require('x');\n",
    "lib/view.tsx": "export default require;\n",
  };
  /** The root manifest sets no `type`: `.js` and `.ts` files read their syntax. */
  const UNSET = { "lib/plain.js REQUIRE": 1, "lib/s.cjs REQUIRE": 1, "lib/plain.ts REQUIRE": 1 };
  /** The root manifest says `module`: only the `.cjs` file is CommonJS. */
  const MODULE = { "lib/s.cjs REQUIRE": 1 };

  it.each(["discarded", "failed"])("recovers the manifest edit's %s steer for another source without another write", async loss => {
    const sources = { "package.json": '{ "type": "module" }\n', "a.js": "module.exports = require('x');\n" };
    const root = await repository(false, sources);
    const drops = droppedSteers();
    const requestSteer = vi.fn<RuleSteerDelivery["requestSteer"]>().mockImplementationOnce(async (_s, _d, _text, meta) => {
      if (loss === "failed") throw new Error("send failed");
      drops.drop({ ...meta!, scope: ["a.js"] }, 3);
      return "discarded";
    });
    const { edit, enforcer, close } = await enforcerFor(root, CODE_RULE, sources, "ai-output", { ...drops, requestSteer });
    try {
      enforcer.updateSettings({ scope: "ai-output", mode: "log" });
      expect(await edit()).toEqual({});
      // The manifest's check owns the warning, not the earlier log-only edit of a.js.
      enforcer.updateSettings({ scope: "touched-files", mode: "steer" });
      const manifest = '{ "type": "commonjs" }\n';
      await writeFile(join(root, "package.json"), manifest);
      await enforcer.auditGeneratedEdits("package-facts", {
        revision: 2, checkpoints: ["edit"], edits: [{ path: "package.json", language: "json", generatedText: manifest }],
      });
      await enforcer.settle();
      if (loss === "discarded") await writeFile(join(root, "a.js"), `// moved\n${sources["a.js"]}`);
      enforcer.turnEnded();
      await enforcer.settle();
      const warning = (startLine: number) => ({ violations: [{ ruleId: "source-type:require", path: "a.js", span: { startLine } }] });
      expect(requestSteer.mock.calls.map(call => call[3])).toMatchObject([
        { revision: 2, generatedEdit: warning(0) },
        { revision: loss === "failed" ? 2 : 3, scope: expect.arrayContaining(["a.js"]), generatedEdit: warning(loss === "failed" ? 0 : 1) },
      ]);
    } finally { await close(); }
  });

  it("steers a repackaged source when the rules change during the manifest edit", async () => {
    const sources = {
      "package.json": '{ "type": "commonjs" }\n', "lib/package.json": '{ "type": "module" }\n',
      "lib/a.js": "module.exports = require('x');\n",
    };
    const root = await repository(false, sources);
    let rule: CodeRule = { ...CODE_RULE, mode: "log" };
    const { edit, snapshot, enforcer, steers, audits, close } = await enforcerFor(root, () => rule, sources);
    const apply = vi.spyOn(loadNativeBinding().CodeRuleDslWorkspace.prototype, "tryApply");
    try {
      expect(await edit()).toEqual({});
      // The source now inherits CommonJS from the parent package. Only a.js goes through tryApply.
      await unlink(join(root, "lib/package.json"));
      expect(await snapshot()).toEqual({ "lib/a.js REQUIRE": 1 });
      apply.mockImplementationOnce(() => {
        rule = { ...CODE_RULE, revision: 2 };
        enforcer.refreshCodeRules();
        return null;
      });
      await enforcer.auditGeneratedEdits("package-facts", {
        revision: 2, checkpoints: ["edit"], edits: [{ path: "lib/package.json", language: "json", deleted: true }],
      });
      await enforcer.settle();
      expect(steers).toMatchObject([{ revision: 2, scope: expect.arrayContaining(["lib/a.js"]) }]);
      expect([...audits.values()].at(-1)?.result?.violations).toMatchObject([{ path: "lib/a.js", code: "REQUIRE" }]);
      // A later rules change must not bring back an obligation the replacement already reported.
      rule = { ...CODE_RULE, revision: 3 };
      enforcer.refreshCodeRules();
      await enforcer.settle();
      await enforcer.auditGeneratedEdits("package-facts", {
        revision: 3, checkpoints: ["edit"], edits: [{ path: "lib/package.json", language: "json", deleted: true }],
      });
      await enforcer.settle();
      expect([...audits.values()].at(-1)?.result?.violations).toEqual([]);
    } finally {
      apply.mockRestore();
      await close();
    }
  });

  it.each(["reverses", "confirms"])("matches a fresh audit when a manifest edit %s a change read during replay", async action => {
    const manifest = '{ "type": "commonjs" }\n';
    const module = '{ "type": "module" }\n';
    const reverses = action === "reverses";
    const sources = { "package.json": reverses ? manifest : module, "a.js": "module.exports = require('x');\n" };
    const root = await repository(false, sources);
    let rule: CodeRule = { ...CODE_RULE, mode: "log" };
    const { edit, enforcer, audits, close } = await enforcerFor(root, () => rule, sources);
    try {
      expect(await edit()).toEqual(reverses ? { "a.js REQUIRE": 1 } : {});
      // Another writer changes the module system without a hook. Only the new workspace reads it.
      await writeFile(join(root, "package.json"), reverses ? module : manifest);
      rule = { ...CODE_RULE, revision: 2 };
      enforcer.refreshCodeRules();
      // Refresh prepares the replacement. A separate edit runs the replay before the manifest changes again.
      await writeFile(join(root, "b.js"), "1;\n");
      await edit([{ path: "b.js", language: "javascript", generatedText: "1;\n" }]);
      await writeFile(join(root, "package.json"), manifest);
      await edit([{ path: "package.json", language: "json", generatedText: manifest }]);
      const incremental = [...audits.values()].at(-1)?.result;
      const [full] = await enforcer.audit("package-facts", { scope: "repository", mode: "log" });
      const result = audits.get(full!)?.result;
      expect(result?.violations).toMatchObject([{ path: "a.js", code: "REQUIRE" }]);
      expect(incremental?.violations).toEqual(result?.violations);
    } finally { await close(); }
  });

  it("stops retrying an edit after its second deadline and records why", async () => {
    const sources = { "a.js": "const a = 1;\n" };
    const { enforcer, audits, close } = await enforcerFor(await repository(false, sources), CODE_RULE, sources);
    try {
      await enforcer.settle();
      const before = audits.size;
      await timeOut(enforcer, () => enforcer.auditGeneratedEdits("package-facts", {
        revision: 1, checkpoints: ["edit"], edits: [{ path: "a.js", language: "javascript", generatedText: sources["a.js"] }],
      }));
      await timeOut(enforcer, () => enforcer.refreshCodeRules());
      enforcer.turnEnded();
      enforcer.refreshCodeRules();
      await enforcer.settleGeneratedEdits();
      const message = expect.stringContaining(`within ${ENGINE_CALL_DEADLINE_MS / 1000} s`);
      expect([...audits.values()].slice(before).map(a => a.result)).toMatchObject([
        { status: "failed" }, { status: "failed", failures: [{ path: "a.js", message }] },
      ]);
    } finally { await close(); }
  });

  it("rechecks a timed-out edit with an unreported package.json change, like a fresh repository audit", async () => {
    const sources = { "package.json": '{ "type": "module" }\n', "a.js": "const a = 1;\n" };
    const root = await repository(false, sources);
    const { edit, enforcer, audits, close } = await enforcerFor(root, CODE_RULE, sources);
    const latest = () => [...audits.values()].at(-1)?.result;
    try {
      expect(await edit()).toEqual({});
      const generatedText = "module.exports = require('x');\n";
      await writeFile(join(root, "a.js"), generatedText);
      await timeOut(enforcer, () => enforcer.auditGeneratedEdits("package-facts", {
        revision: 2, checkpoints: ["edit"], edits: [{ path: "a.js", language: "javascript", generatedText }],
      }));
      expect(latest()?.status).toBe("failed");

      // Another writer changes the module system without a hook. Only the two changes together violate the rule.
      await writeFile(join(root, "package.json"), '{ "type": "commonjs" }\n');
      enforcer.refreshCodeRules();
      await enforcer.settleGeneratedEdits();
      const retried = latest();
      const [full] = await enforcer.audit("package-facts", { scope: "repository", mode: "log" });
      const result = audits.get(full!)?.result;
      expect(result?.violations).toMatchObject([{ path: "a.js", code: "REQUIRE" }]);
      expect(retried?.violations).toEqual(result?.violations);
    } finally { await close(); }
  });

  it.each(MODES)("follows its package.json type alike through %s, an edit and a snapshot, and follows a type change", async (_name, git) => {
    const root = await repository(git, SOURCES);
    const { audit, edit, snapshot, derived, close } = await enforcerFor(root, CODE_RULE, SOURCES);
    try {
      expect((await sourceFileFacts(root, "lib/plain.js", "javascript")).package).toMatchObject({ folder: "", type: "unset" });
      expect((await sourceFileFacts(root, "esm/a.js", "javascript")).package).toMatchObject({ folder: "esm", type: "module" });
      expect(await audit()).toEqual({ status: "completed", reported: UNSET, failures: [] });
      expect(await edit()).toEqual(UNSET);
      expect(await snapshot()).toEqual(UNSET);
      expect(await derived()).toEqual(UNSET);

      // The same sources under a manifest that now says `module`: every path re-reads the files below it.
      await writeFile(join(root, "package.json"), '{ "type": "module" }\n');
      expect(await audit()).toEqual({ status: "completed", reported: MODULE, failures: [] });
      expect(await edit()).toEqual(MODULE);
      expect(await snapshot()).toEqual(MODULE);
      expect(await derived()).toEqual(MODULE);
    } finally {
      await close();
    }
  });
});

describe("file.package and file.jsxRuntime", () => {
  const program = (id: string, file: Record<string, unknown>) => ({
    id,
    violation: { code: id.toUpperCase(), anchor: "witness.span", message: id },
    forbid: { ast: { language: "typescript", file, rule: { kind: "program" } } },
  });
  const CODE_RULE = codeRuleSchema.parse({
    format: "rerail.policy/v1", id: "package-facts:conditions", revision: 1, mode: "steer",
    scope: { include: ["**/*"], exclude: [] },
    clauses: [
      program("bin", { package: { bin: true } }),
      program("node", { package: { nodeVersion: { subsetOf: ">=20" } } }),
      program("next", { package: { dependsOn: ["next"] } }),
      program("react", { jsxRuntime: ["react"] }),
    ],
  });
  const SOURCES: Sources = {
    "package.json": '{ "bin": "./cli.js", "engines": { "node": ">=18" }, "dependencies": { "react": "19" } }\n',
    "cli.js": "#!/usr/bin/env node\nexport {};\n",
    "lib/a.js": "export {};\n",
    "web/package.json": '{ "dependencies": { "next": "15" }, "engines": { "node": ">=22" } }\n',
    "web/page.jsx": "export default () => <div />;\n",
    "web/preact.jsx": "/** @jsxImportSource preact */\nexport default () => <div />;\n",
    // React and Preact both listed: the project configuration's jsxImportSource decides, here from a base in a sibling
    // directory (JSONC, a comment after a trailing comma).
    "mixed/package.json": '{ "dependencies": { "react": "19", "preact": "10" } }\n',
    "mixed/tsconfig.json": '{\n  "extends": "../config/tsconfig.base.json",\n}\n',
    "config/tsconfig.base.json": '{\n  "compilerOptions": { "jsx": "react-jsx", "jsxImportSource": "preact", /* Preact */ },\n}\n',
    "mixed/view.jsx": "export default () => <div />;\n",
  };
  const BEFORE = {
    "cli.js BIN": 1, "cli.js REACT": 1,
    "lib/a.js REACT": 1,
    "web/page.jsx NODE": 1, "web/page.jsx NEXT": 1, "web/page.jsx REACT": 1,
    "web/preact.jsx NODE": 1, "web/preact.jsx NEXT": 1,
  };
  /** The root manifest now names `lib/a.js` its bin, needs Node 20 and depends on Vue. */
  const AFTER = {
    "cli.js NODE": 1,
    "lib/a.js BIN": 1, "lib/a.js NODE": 1,
    "web/page.jsx NODE": 1, "web/page.jsx NEXT": 1, "web/page.jsx REACT": 1,
    "web/preact.jsx NODE": 1, "web/preact.jsx NEXT": 1,
  };

  it.each(MODES)("read the nearest package.json alike through %s, an edit and a snapshot, and follow its edits", async (_name, git) => {
    const root = await repository(git, SOURCES);
    const { audit, edit, snapshot, derived, close } = await enforcerFor(root, CODE_RULE, SOURCES);
    try {
      expect((await sourceFileFacts(root, "web/page.jsx", "javascript")).package).toEqual({
        folder: "web", type: "unset", bin: [], nodeVersion: ">=22", dependencies: ["next"], published: true,
      });
      expect(await audit()).toEqual({ status: "completed", reported: BEFORE, failures: [] });
      expect(await edit()).toEqual(BEFORE);
      expect(await snapshot()).toEqual(BEFORE);
      expect(await derived()).toEqual(BEFORE);

      await writeFile(join(root, "package.json"), '{ "bin": { "tool": "lib/a" }, "engines": { "node": ">=20" }, "dependencies": { "vue": "3" } }\n');
      expect(await audit()).toEqual({ status: "completed", reported: AFTER, failures: [] });
      expect(await edit()).toEqual(AFTER);
      expect(await snapshot()).toEqual(AFTER);
      expect(await derived()).toEqual(AFTER);

      // The base configuration's edit alone, outside the package it configures, resends the source whose runtime it
      // changes.
      const emotion = '{ "compilerOptions": { "jsx": "react-jsx", "jsxImportSource": "@emotion/react" } }\n';
      await writeFile(join(root, "config/tsconfig.base.json"), emotion);
      expect(await edit([{ path: "config/tsconfig.base.json", language: "json", generatedText: emotion }])).toEqual({ "mixed/view.jsx REACT": 1 });
      const emotionRuntime = { ...AFTER, "mixed/view.jsx REACT": 1 };
      expect(await audit()).toEqual({ status: "completed", reported: emotionRuntime, failures: [] });
      expect(await snapshot()).toEqual(emotionRuntime);
      expect(await derived()).toEqual(emotionRuntime);
    } finally {
      await close();
    }
  });
});

describe("file.package.published and file.package.private", () => {
  const program = (id: string, file: Record<string, unknown>) => ({
    id,
    violation: { code: id.toUpperCase(), anchor: "witness.span", message: id },
    forbid: { ast: { language: "typescript", file, rule: { kind: "program" } } },
  });
  const CODE_RULE = codeRuleSchema.parse({
    format: "rerail.policy/v1", id: "package-facts:publication", revision: 1, mode: "steer",
    scope: { include: ["**/*"], exclude: [] },
    clauses: [program("published", { package: { published: true } }), program("private", { package: { private: true } })],
  });
  const SOURCES: Sources = {
    "package.json": '{ "files": ["lib"], "private": true }\n',
    ".npmignore": "lib/test\n",
    "lib/a.js": "export {};\n",
    "lib/test/b.js": "export {};\n",
    "src/c.js": "export {};\n",
    // Without `files` or a `.npmignore`, the `.gitignore` decides.
    "pkg/package.json": "{}\n",
    "pkg/.gitignore": "dist\n",
    "pkg/index.js": "export {};\n",
    "pkg/dist/d.js": "export {};\n",
  };
  const BEFORE = {
    "lib/a.js PUBLISHED": 1, "lib/a.js PRIVATE": 1,
    "lib/test/b.js PRIVATE": 1,
    "src/c.js PRIVATE": 1,
    "pkg/index.js PUBLISHED": 1,
  };
  /** The `.npmignore` now leaves out `lib/a.js` rather than `lib/test`. */
  const AFTER = {
    "lib/a.js PRIVATE": 1,
    "lib/test/b.js PUBLISHED": 1, "lib/test/b.js PRIVATE": 1,
    "src/c.js PRIVATE": 1,
    "pkg/index.js PUBLISHED": 1,
  };

  it.each(MODES)("read the manifest and its ignore files alike through %s, an edit and a snapshot, and follow an ignore file's edit", async (_name, git) => {
    const root = await repository(git, SOURCES);
    const { audit, edit, snapshot, derived, acceptsPath, close } = await enforcerFor(root, CODE_RULE, SOURCES);
    try {
      expect((await sourceFileFacts(root, "lib/test/b.js", "javascript")).package).toMatchObject({ folder: "", private: true, published: false });
      expect((await sourceFileFacts(root, "pkg/index.js", "javascript")).package).toEqual({
        folder: "pkg", type: "unset", bin: [], dependencies: [], published: true,
      });
      expect(await audit()).toEqual({ status: "completed", reported: BEFORE, failures: [] });
      expect(await edit()).toEqual(BEFORE);
      expect(await snapshot()).toEqual(BEFORE);
      expect(await derived()).toEqual(BEFORE);

      // The ignore file's edit alone resends the sources whose publication it changes.
      expect(acceptsPath(".npmignore")).toBe(true);
      await writeFile(join(root, ".npmignore"), "lib/a.js\n");
      expect(await edit([{ path: ".npmignore", language: "text", generatedText: "lib/a.js\n" }])).toEqual({
        "lib/a.js PRIVATE": 1, "lib/test/b.js PUBLISHED": 1, "lib/test/b.js PRIVATE": 1,
      });
      expect(await audit()).toEqual({ status: "completed", reported: AFTER, failures: [] });
      expect(await edit()).toEqual(AFTER);
      expect(await snapshot()).toEqual(AFTER);
      expect(await derived()).toEqual(AFTER);
    } finally {
      await close();
    }
  });
});

describe("a package.json edit alone", () => {
  const program = (id: string, file?: Record<string, unknown>) => ({
    id,
    violation: { code: id.toUpperCase(), anchor: "witness.span", message: id },
    forbid: { ast: { language: "typescript", ...(file === undefined ? {} : { file }), rule: { kind: "program" } } },
  });
  /** JavaScript and TypeScript files only, so no code rule reads package.json itself. `PROGRAM` reports every evaluation of a file. */
  const CODE_RULE = codeRuleSchema.parse({
    format: "rerail.policy/v1", id: "package-facts:manifest-edit", revision: 1, mode: "steer",
    scope: { include: ["**/*.js", "**/*.ts"], exclude: [] },
    clauses: [
      {
        id: "require",
        violation: { code: "REQUIRE", anchor: "witness.span", message: "CommonJS require" },
        forbid: { ast: { language: "typescript", languageOptions: {}, rule: { kind: "identifier", resolves: { global: ["require"] } } } },
      },
      program("program"),
      program("bin", { package: { bin: true } }),
      program("node", { package: { nodeVersion: { subsetOf: ">=20" } } }),
      program("next", { package: { dependsOn: ["next"] } }),
    ],
  });
  const SOURCES: Sources = {
    "package.json": '{ "type": "commonjs" }\n',
    "lib/plain.js": "module.exports = require('x');\n",
    // A .ts file reads its package as a .js one does; its type-only import is stripped before Node's detection.
    "lib/typed.ts": "import type { A } from 'a';\nmodule.exports = require('x');\n",
  };
  /** `codes` reported on both files, and `BIN` on the bin target, lib/plain.js. */
  const both = (codes: string[], bin = false) => Object.fromEntries([
    ...codes.flatMap(code => [[`lib/plain.js ${code}`, 1], [`lib/typed.ts ${code}`, 1]]),
    ...(bin ? [["lib/plain.js BIN", 1]] : []),
  ]);

  it("refreshes the package of the sources applied below it, created, changed or deleted, without resending them", async () => {
    const root = await repository(false, SOURCES);
    const { edit, snapshot, acceptsPath, close } = await enforcerFor(root, CODE_RULE, SOURCES);
    /** Writes (or, with `undefined`, deletes) package.json and sends that edit alone: what its run reports. */
    const manifest = async (text: string | undefined) => {
      if (text === undefined) await unlink(join(root, "package.json"));
      else await writeFile(join(root, "package.json"), text);
      return edit([text === undefined
        ? { path: "package.json", language: "json", deleted: true }
        : { path: "package.json", language: "json", generatedText: text }]);
    };
    try {
      // Routed whatever the code rules' scopes, as are project configurations; another file outside them still is not.
      expect(acceptsPath("package.json")).toBe(true);
      expect(acceptsPath("lib/package.json")).toBe(true);
      expect(acceptsPath("tsconfig.json")).toBe(true);
      expect(acceptsPath("data/settings.json")).toBe(false);
      const steps: Array<[string | undefined, Record<string, number>]> = [
        ['{ "type": "module" }\n', both(["PROGRAM"])],
        ['{ "type": "module", "engines": { "node": ">=22" } }\n', both(["PROGRAM", "NODE"])],
        ['{ "type": "module", "engines": { "node": ">=22" }, "bin": "./lib/plain.js", "dependencies": { "next": "15" } }\n', both(["PROGRAM", "NODE", "NEXT"], true)],
        ['{ "type": "commonjs" }\n', both(["PROGRAM", "REQUIRE"])],
        // No `type`: Node's syntax detection reads both as CommonJS.
        ["{}\n", both(["PROGRAM", "REQUIRE"])],
        // Without a manifest a .js or .ts file is a module.
        [undefined, both(["PROGRAM"])],
        // eslint-plugin-n drops `.js` alone when it matches a bin target, so lib/typed.ts is none.
        ['{ "type": "commonjs", "bin": { "tool": "lib/plain" } }\n', both(["PROGRAM", "REQUIRE"], true)],
      ];
      expect(await edit()).toEqual(both(["PROGRAM", "REQUIRE"]));
      for (const [text, reported] of steps) {
        expect(await manifest(text), text ?? "deleted").toEqual(reported);
        // As a fresh evaluation with the facts on disk reads it.
        expect(await snapshot(), text ?? "deleted").toEqual(reported);
      }
      // A manifest edit that changes no source's package evaluates none of them again.
      expect(await manifest('{ "name": "renamed", "type": "commonjs", "bin": { "tool": "lib/plain" } }\n')).toEqual({});
      // The sources themselves, sent again, read the current manifest.
      expect(await edit()).toEqual(both(["PROGRAM", "REQUIRE"], true));
    } finally {
      await close();
    }
  });

  // A count across files makes a lane check a tool call's edit with the log edits queued ahead of it in one apply.
  const CROSS_FILE = codeRuleSchema.parse({
    format: "rerail.policy/v1", id: "package-facts:manifest-edit-together", revision: 1, mode: "steer",
    scope: { include: ["**/*.js", "**/*.ts"], exclude: [] },
    clauses: [...CODE_RULE.clauses, {
      id: "budget", violation: { code: "BUDGET", anchor: "witness.span", message: "Too many files" },
      budget: { query: { evidence: { as: "n", query: { ast: { language: "typescript", rule: { kind: "program" } } }, project: { path: "file.path" } } }, count: { lte: 100 } },
    }],
  });

  it("checks the steering edit alone when the log edit in its batch times out again", async () => {
    const sources = { "slow.js": "const x = 1;\n", "own.js": "const y = 2;\n" };
    const { enforcer, audits, steers, close } = await enforcerFor(await repository(false, sources), CROSS_FILE, sources);
    try {
      await timeOut(enforcer, async () => {
        await enforcer.auditGeneratedEdits("package-facts", {
          revision: 1, checkpoints: ["edit"], mode: "log", edits: [{ path: "slow.js", language: "javascript", generatedText: sources["slow.js"] }],
        });
        await enforcer.auditGeneratedEdits("package-facts", {
          revision: 2, checkpoints: ["edit"], edits: [{ path: "own.js", language: "javascript", generatedText: sources["own.js"] }],
        });
      });
      expect([...audits.values()].map(a => a.result?.status)).toEqual(["failed", "failed"]);
      await timeOut(enforcer, () => enforcer.refreshCodeRules());
      enforcer.turnEnded();
      await enforcer.settle();
      expect(steers).toMatchObject([{ revision: 2, scope: ["own.js"] }]);
      expect([...audits.values()].filter(a => a.paths.includes("own.js")).at(-1)?.result).toMatchObject({
        status: "completed", violations: [{ path: "own.js", code: "PROGRAM" }],
      });
      expect([...audits.values()].filter(a => a.paths.includes("slow.js")).map(a => a.result?.status)).toEqual(["failed", "failed"]);
    } finally { await close(); }
  });

  it("refreshes the sources below a walk's manifest edit checked in one engine call with a tool call's edit, where a rule counts across files", async () => {
    const root = await repository(false, SOURCES);
    const { edit, enforcer, auditCount, reportedSince, close } = await enforcerFor(root, CROSS_FILE, SOURCES);
    const manifest = '{ "type": "module" }\n';
    const applies = vi.spyOn(loadNativeBinding().CodeRuleDslWorkspace.prototype, "applyBufferAsync");
    try {
      expect(await edit()).toEqual(both(["PROGRAM", "REQUIRE"]));
      applies.mockClear();
      await writeFile(join(root, "package.json"), manifest);
      await writeFile(join(root, "lib/own.ts"), "export const own = 1;\n");
      const before = auditCount();
      // A walk's log edit of the manifest, then the session's own edit: checked together, in one engine call.
      await enforcer.auditGeneratedEdits("package-facts", {
        revision: 10, checkpoints: ["edit"], mode: "log", edits: [{ path: "package.json", language: "json", generatedText: manifest }],
      });
      await enforcer.auditGeneratedEdits("package-facts", {
        revision: 11, checkpoints: ["edit"], edits: [{ path: "lib/own.ts", language: "typescript", generatedText: "export const own = 1;\n" }],
      });
      await enforcer.settle();
      // The manifest's edit reports the sources it made modules, as a check of it alone does: no CommonJS require now.
      expect(reportedSince(before)).toEqual({ ...both(["PROGRAM"]), "lib/own.ts PROGRAM": 1 });
      // One engine call for the manifest, the sources it refreshed and the tool call's edit, not one per edit.
      expect(applies).toHaveBeenCalledTimes(1);
    } finally {
      applies.mockRestore();
      await close();
    }
  });

  it("leaves a source with its own edit in a walk's batch to that edit, when the batch is checked with a tool call's edit in one engine call", async () => {
    const root = await repository(false, SOURCES);
    const { edit, enforcer, auditCount, reportedSince, close } = await enforcerFor(root, CROSS_FILE, SOURCES);
    const manifest = '{ "type": "commonjs", "bin": "./lib/plain.js" }\n';
    try {
      expect(await edit()).toEqual(both(["PROGRAM", "REQUIRE"]));
      await writeFile(join(root, "package.json"), manifest);
      await writeFile(join(root, "lib/plain.js"), "exports.a = 1;\n");
      await writeFile(join(root, "lib/own.ts"), "export const own = 1;\n");
      const before = auditCount();
      // The walk found the manifest and lib/plain.js changed; the manifest gives lib/plain.js other facts, but its own
      // edit, in the same apply, is what the engine evaluates: its old text, which required, is not sent again.
      await enforcer.auditGeneratedEdits("package-facts", {
        revision: 10, checkpoints: ["edit"], mode: "log", edits: [
          { path: "package.json", language: "json", generatedText: manifest },
          { path: "lib/plain.js", language: "javascript", generatedText: "exports.a = 1;\n" },
        ],
      });
      await enforcer.auditGeneratedEdits("package-facts", {
        revision: 11, checkpoints: ["edit"], edits: [{ path: "lib/own.ts", language: "typescript", generatedText: "export const own = 1;\n" }],
      });
      await enforcer.settle();
      const reported = reportedSince(before);
      expect(reported["lib/plain.js BIN"]).toBe(1);
      expect(reported["lib/plain.js REQUIRE"]).toBeUndefined();
      expect(reported["lib/own.ts PROGRAM"]).toBe(1);
    } finally {
      await close();
    }
  });

  it("leaves a source with its own later edit in the same batch to that edit, not the manifest edit before it", async () => {
    const sources: Sources = { "package.json": '{ "type": "module" }\n', "lib/plain.js": "module.exports = require('x');\n" };
    const root = await repository(false, sources);
    const { edit, steers, revisions, close } = await enforcerFor(root, CODE_RULE, sources);
    try {
      expect(await edit([{ path: "lib/plain.js", language: "javascript", generatedText: sources["lib/plain.js"]! }])).toEqual({
        "lib/plain.js PROGRAM": 1,
      });
      // One batch: the manifest turns CommonJS, then the source drops its require. The manifest edit leaves the source to
      // its own queued edit, which reads the new facts: the steer published for the batch speaks for the source as it ends.
      await writeFile(join(root, "package.json"), '{ "type": "commonjs" }\n');
      await writeFile(join(root, "lib/plain.js"), "export {};\n");
      steers.length = 0;
      await edit([
        { path: "package.json", language: "json", generatedText: '{ "type": "commonjs" }\n' },
        { path: "lib/plain.js", language: "javascript", generatedText: "export {};\n" },
      ]);
      expect(steers.length).toBeGreaterThan(0);
      expect(steers.map(steer => steer.content).join("\n")).toContain("program");
      expect(steers.map(steer => steer.content).join("\n")).not.toContain("CommonJS require");
      expect(steers.flatMap(steer => steer.scope)).toContain("lib/plain.js");
      // The manifest's edit did not refresh the source, so it revised none.
      expect(revisions).toEqual([]);
    } finally {
      await close();
    }
  });

  it("sends a source again when the manifest edit that refreshed it is superseded before it publishes", async () => {
    const sources: Sources = { "package.json": '{ "type": "commonjs" }\n', "lib/plain.js": "module.exports = require('x');\n" };
    const root = await repository(false, sources);
    const { edit, revisions, enforcer, close } = await enforcerFor(root, CODE_RULE, sources);
    const prototype = loadNativeBinding().CodeRuleDslWorkspace.prototype;
    const applyBufferAsync = prototype.applyBufferAsync;
    try {
      expect(await edit([{ path: "lib/plain.js", language: "javascript", generatedText: sources["lib/plain.js"]! }])).toEqual({
        "lib/plain.js PROGRAM": 1,
        "lib/plain.js REQUIRE": 1,
      });
      // Revision 2 makes the package a module, which refreshes the source; revision 3 edits the manifest again while
      // revision 2's request is in flight, so revision 2 never publishes. Revision 3 leaves the facts as 2 set them.
      await writeFile(join(root, "package.json"), '{ "type": "module" }\n');
      let queued: Promise<unknown> | undefined;
      const spy = vi.spyOn(prototype, "applyBufferAsync").mockImplementation(function (this: unknown, ...args: unknown[]) {
        queued ??= enforcer.auditGeneratedEdits("package-facts", {
          revision: 3, checkpoints: ["edit"],
          edits: [{ path: "package.json", language: "json", generatedText: '{ "type": "module" }\n' }],
        });
        return Reflect.apply(applyBufferAsync, this, args);
      });
      await enforcer.auditGeneratedEdits("package-facts", {
        revision: 2, checkpoints: ["edit"],
        edits: [{ path: "package.json", language: "json", generatedText: '{ "type": "module" }\n' }],
      });
      await enforcer.settle();
      await queued;
      spy.mockRestore();
      await enforcer.settle();
      // The superseded revision reported nothing for the source, so revision 3 sends it again and reports it.
      expect(revisions).toContainEqual({ revision: 3, paths: ["lib/plain.js"] });
    } finally {
      vi.restoreAllMocks();
      await close();
    }
  });

  it("sends a source again when a superseded manifest edit is reverted, so it is evaluated with the reverted facts", async () => {
    const sources: Sources = { "package.json": '{ "type": "commonjs" }\n', "lib/plain.js": "module.exports = require('x');\n" };
    const root = await repository(false, sources);
    const { edit, revisions, enforcer, close } = await enforcerFor(root, CODE_RULE, sources);
    const prototype = loadNativeBinding().CodeRuleDslWorkspace.prototype;
    const applyBufferAsync = prototype.applyBufferAsync;
    try {
      expect(await edit([{ path: "lib/plain.js", language: "javascript", generatedText: sources["lib/plain.js"]! }])).toEqual({
        "lib/plain.js PROGRAM": 1,
        "lib/plain.js REQUIRE": 1,
      });
      // Revision 2 makes the package a module, which sends the source as one; revision 3, queued while revision 2's
      // request is in flight, turns it back to CommonJS, so revision 2 never publishes.
      await writeFile(join(root, "package.json"), '{ "type": "module" }\n');
      let queued: Promise<unknown> | undefined;
      const spy = vi.spyOn(prototype, "applyBufferAsync").mockImplementation(function (this: unknown, ...args: unknown[]) {
        queued ??= (async () => {
          await writeFile(join(root, "package.json"), sources["package.json"]!);
          await enforcer.auditGeneratedEdits("package-facts", {
            revision: 3, checkpoints: ["edit"],
            edits: [{ path: "package.json", language: "json", generatedText: sources["package.json"]! }],
          });
        })();
        return Reflect.apply(applyBufferAsync, this, args);
      });
      await enforcer.auditGeneratedEdits("package-facts", {
        revision: 2, checkpoints: ["edit"],
        edits: [{ path: "package.json", language: "json", generatedText: '{ "type": "module" }\n' }],
      });
      await enforcer.settle();
      await queued;
      spy.mockRestore();
      await enforcer.settle();
      // The workspace held the source as a module: revision 3 sends it again as CommonJS and reports it.
      expect(revisions).toContainEqual({ revision: 3, paths: ["lib/plain.js"] });
    } finally {
      vi.restoreAllMocks();
      await close();
    }
  });

  it("in ai-output scope leaves the findings and steers of the sources it repackages to their own edits while those stand", async () => {
    const sources: Sources = { "package.json": '{ "type": "commonjs" }\n', "lib/plain.js": "module.exports = require('x');\n" };
    const root = await repository(false, sources);
    const { edit, steers, revisions, close } = await enforcerFor(root, CODE_RULE, sources, "ai-output");
    try {
      expect(await edit([{ path: "lib/plain.js", language: "javascript", generatedText: sources["lib/plain.js"]! }])).toEqual({
        "lib/plain.js PROGRAM": 1,
        "lib/plain.js REQUIRE": 1,
      });
      expect(steers.map(steer => [steer.revision, steer.scope, steer.content.includes("CommonJS require")])).toEqual([
        [1, ["lib/plain.js"], true],
      ]);
      // A dependency the rules ignore gives the source another `package`, so the manifest edit sends it again. The
      // findings in the source's own generated lines are unchanged: they and the source's steer stand.
      const manifest = '{ "type": "commonjs", "dependencies": { "left-pad": "1" } }\n';
      await writeFile(join(root, "package.json"), manifest);
      expect(await edit([{ path: "package.json", language: "json", generatedText: manifest }])).toEqual({});
      expect(revisions).toEqual([]);
      expect(steers).toHaveLength(1);
    } finally {
      await close();
    }
  });

  it("in ai-output scope compares a repackaged source with its own lines' findings, not what a touched-files audit steered for the whole file", async () => {
    const before = "const a = require('a');\n";
    const after = `${before}const b = require('b');\n`;
    const sources: Sources = { "package.json": '{ "type": "commonjs" }\n', "lib/plain.js": after };
    const root = await repository(false, sources);
    const { edit, steers, revisions, enforcer, close } = await enforcerFor(root, CODE_RULE, sources, "ai-output");
    try {
      // The edit generated only the second line: the first line's require is not its own.
      expect(await edit([{ path: "lib/plain.js", language: "javascript", previousText: before, generatedText: after }])).toEqual({
        "lib/plain.js PROGRAM": 1,
        "lib/plain.js REQUIRE": 1,
      });
      // A touched-files audit steers every require in the file.
      await enforcer.audit("package-facts", { scope: "touched-files", mode: "steer", paths: ["lib/plain.js"] });
      expect(steers.map(steer => [steer.revision, steer.scope])).toEqual([[1, ["lib/plain.js"]], [1, ["lib/plain.js"]]]);
      // A dependency the rules ignore repackages the source; its own lines' findings are unchanged, so nothing is
      // revised and both steers stand.
      const manifest = '{ "type": "commonjs", "dependencies": { "left-pad": "1" } }\n';
      await writeFile(join(root, "package.json"), manifest);
      expect(await edit([{ path: "package.json", language: "json", generatedText: manifest }])).toEqual({});
      expect(revisions).toEqual([]);
      expect(steers).toHaveLength(2);
    } finally {
      await close();
    }
  });

  it("in ai-output scope reports again a repackaged source whose findings changed, so its stale steer is dropped", async () => {
    const sources: Sources = { "package.json": '{ "type": "commonjs" }\n', "lib/plain.js": "module.exports = require('x');\n" };
    const root = await repository(false, sources);
    const { edit, steers, revisions, close } = await enforcerFor(root, CODE_RULE, sources, "ai-output");
    try {
      expect(await edit([{ path: "lib/plain.js", language: "javascript", generatedText: sources["lib/plain.js"]! }])).toEqual({
        "lib/plain.js PROGRAM": 1,
        "lib/plain.js REQUIRE": 1,
      });
      // The manifest turns the source into a module, whose `require` is no CommonJS global: the source is reported again
      // at revision 2, its revision-1 steer is revised away, and revision 2's steer speaks for it without the require.
      const manifest = '{ "type": "module" }\n';
      await writeFile(join(root, "package.json"), manifest);
      expect(await edit([{ path: "package.json", language: "json", generatedText: manifest }])).toEqual({ "lib/plain.js PROGRAM": 1 });
      expect(revisions).toEqual([{ revision: 2, paths: ["lib/plain.js"] }]);
      expect(steers.map(steer => [steer.revision, steer.scope, steer.content.includes("CommonJS require")])).toEqual([
        [2, ["lib/plain.js", "package.json"], false],
      ]);
    } finally {
      await close();
    }
  });

  it("steers again the other sources of a steer that a manifest edit revised for one of them", async () => {
    const sources: Sources = {
      "a/package.json": '{ "type": "commonjs" }\n',
      "a/a.js": "module.exports = require('x');\n",
      "b/package.json": '{ "type": "commonjs" }\n',
      "b/b.js": "module.exports = require('x');\n",
    };
    const root = await repository(false, sources);
    const { edit, steers, revisions, close } = await enforcerFor(root, CODE_RULE, sources);
    try {
      // One batch, one steer for both sources.
      expect(await edit()).toEqual({ "a/a.js PROGRAM": 1, "a/a.js REQUIRE": 1, "b/b.js PROGRAM": 1, "b/b.js REQUIRE": 1 });
      expect(steers.map(steer => [steer.revision, steer.scope])).toEqual([[1, ["a/a.js", "b/b.js"]]]);
      // b's manifest revises b/b.js alone, which drops the shared steer: a/a.js's findings are steered again at the
      // revision they were reported at.
      await writeFile(join(root, "b/package.json"), '{ "type": "module" }\n');
      expect(await edit([{ path: "b/package.json", language: "json", generatedText: '{ "type": "module" }\n' }])).toEqual({
        "b/b.js PROGRAM": 1,
      });
      expect(revisions).toEqual([{ revision: 2, paths: ["b/b.js"] }]);
      expect(steers.map(steer => [steer.revision, steer.scope, steer.content.includes("CommonJS require")])).toEqual([
        [1, ["a/a.js"], true],
        [2, ["b/b.js", "b/package.json"], false],
      ]);
    } finally {
      await close();
    }
  });

  it("steers again, with what the audit found, the other sources of a touched-files audit's steer a manifest edit revised", async () => {
    const sources: Sources = {
      "a/package.json": '{ "type": "commonjs" }\n',
      "a/a.js": "export {};\n",
      "a/c.js": "exports.c = 1;\n",
      "b/package.json": '{ "type": "commonjs" }\n',
      "b/b.js": "module.exports = require('x');\n",
    };
    const root = await repository(false, sources);
    const { edit, steers, revisions, enforcer, close } = await enforcerFor(root, CODE_RULE, sources);
    try {
      // An edit gave a/a.js a require that its file on disk no longer has: those findings are older than the audit's.
      expect(await edit([
        { path: "a/a.js", language: "javascript", generatedText: "module.exports = require('x');\n" },
        { path: "b/b.js", language: "javascript", generatedText: sources["b/b.js"]! },
      ])).toEqual({ "a/a.js PROGRAM": 1, "a/a.js REQUIRE": 1, "b/b.js PROGRAM": 1, "b/b.js REQUIRE": 1 });
      steers.length = 0;
      // A steer-mode touched-files audit queues one steer for the three files it read, a/c.js never edited.
      await enforcer.audit("package-facts", { scope: "touched-files", mode: "steer", paths: ["a/a.js", "a/c.js", "b/b.js"] });
      expect(steers.map(steer => [steer.revision, steer.scope])).toEqual([[1, ["a/a.js", "a/c.js", "b/b.js"]]]);
      // b's manifest revises b/b.js, which drops the audit's steer: a/a.js and a/c.js are steered again with the audit's
      // findings, not a/a.js's older require.
      await writeFile(join(root, "b/package.json"), '{ "type": "module" }\n');
      expect(await edit([{ path: "b/package.json", language: "json", generatedText: '{ "type": "module" }\n' }])).toEqual({
        "b/b.js PROGRAM": 1,
      });
      expect(revisions).toEqual([{ revision: 2, paths: ["b/b.js"] }]);
      expect(steers.map(steer => [steer.revision, steer.scope, steer.content.includes("CommonJS require")])).toEqual([
        [1, ["a/a.js", "a/c.js"], false],
        [2, ["b/b.js", "b/package.json"], false],
      ]);
    } finally {
      await close();
    }
  });

  it("leaves a source whose own edit is still queued to that edit when a manifest edit queued after it runs first", async () => {
    const sources: Sources = { "package.json": '{ "type": "module" }\n', "lib/plain.js": "module.exports = require('x');\n" };
    const root = await repository(false, sources);
    const { edit, steers, revisions, enforcer, close } = await enforcerFor(root, CODE_RULE, sources);
    const prototype = loadNativeBinding().CodeRuleDslWorkspace.prototype;
    const applyBufferAsync = prototype.applyBufferAsync;
    const send = (revision: number, edit: CodeRuleEdit) =>
      enforcer.auditGeneratedEdits("package-facts", { revision, checkpoints: ["edit"], edits: [edit] });
    const manifest = '{ "type": "commonjs" }\n';
    try {
      expect(await edit([{ path: "lib/plain.js", language: "javascript", generatedText: sources["lib/plain.js"]! }])).toEqual({
        "lib/plain.js PROGRAM": 1,
      });
      steers.length = 0;
      // Revision 2 turns the package CommonJS and is held in flight while revisions 3 (the manifest), 4 (the source,
      // which drops its require) and 5 (the manifest again) queue. Revision 5 takes revision 3's place, ahead of 4.
      let release!: () => void;
      const held = new Promise<void>(resolve => { release = resolve; });
      let started!: () => void;
      const applying = new Promise<void>(resolve => { started = resolve; });
      vi.spyOn(prototype, "applyBufferAsync").mockImplementationOnce(async function (this: unknown, ...args: unknown[]) {
        started();
        await held;
        return Reflect.apply(applyBufferAsync, this, args);
      });
      await writeFile(join(root, "package.json"), manifest);
      await send(2, { path: "package.json", language: "json", generatedText: manifest });
      await applying;
      await send(3, { path: "package.json", language: "json", generatedText: manifest });
      await writeFile(join(root, "lib/plain.js"), "exports.a = 1;\n");
      await send(4, { path: "lib/plain.js", language: "javascript", generatedText: "exports.a = 1;\n" });
      await send(5, { path: "package.json", language: "json", generatedText: manifest });
      release();
      await enforcer.settle();
      // Revision 5 does not send the source's older text; revision 4 applies its new text under the CommonJS package.
      expect(steers.map(steer => [steer.revision, steer.scope, steer.content.includes("CommonJS require")])).toEqual([
        [4, ["lib/plain.js"], false],
      ]);
      expect(revisions).toEqual([]);
    } finally {
      vi.restoreAllMocks();
      await close();
    }
  });

  it("is routed only where a code rule reads manifests", async () => {
    const sources: Sources = { "package.json": '{ "type": "commonjs" }\n', "tool.py": "print(1)\n" };
    const root = await repository(false, sources);
    // Python files read no package.json: the scopes alone decide, so a manifest or project configuration edit starts
    // no audit.
    const python = codeRuleSchema.parse({
      format: "rerail.policy/v1", id: "package-facts:python", revision: 1, mode: "steer",
      scope: { include: ["**/*.py"], exclude: [] },
      clauses: [{
        id: "call",
        violation: { code: "CALL", anchor: "witness.span", message: "call" },
        forbid: { ast: { language: "python", rule: { kind: "call" } } },
      }],
    });
    const { acceptsPath, auditCount, enforcer, close } = await enforcerFor(root, python, sources);
    try {
      expect(acceptsPath("tool.py")).toBe(true);
      expect(acceptsPath("package.json")).toBe(false);
      expect(acceptsPath("lib/package.json")).toBe(false);
      expect(acceptsPath("tsconfig.json")).toBe(false);
      await enforcer.auditGeneratedEdits("package-facts", {
        revision: 1, checkpoints: ["edit"],
        edits: [{ path: "package.json", language: "json", generatedText: '{ "type": "module" }\n' }],
      });
      await enforcer.settle();
      expect(auditCount()).toBe(0);
    } finally {
      await close();
    }
    // An ECMA code rule reads them.
    const ecma = await enforcerFor(root, CODE_RULE, sources);
    try {
      expect(ecma.acceptsPath("package.json")).toBe(true);
      expect(ecma.acceptsPath("tsconfig.json")).toBe(true);
      expect(await ecma.edit([{ path: "package.json", language: "json", generatedText: '{ "type": "module" }\n' }])).toEqual({});
      expect(ecma.auditCount()).toBe(1);
    } finally {
      await ecma.close();
    }
  });

  it("is never read through a symlinked folder that leads outside the workspace", async () => {
    const sources: Sources = { "lib/plain.js": "module.exports = require('x');\n" };
    const root = await repository(false, sources);
    // The folder outside holds a CommonJS manifest naming `next`; read through `vendor`, it would give the source a
    // require finding and `NEXT`.
    const outside = await directory("rerail-package-facts-outside-");
    await writeFile(join(outside, "package.json"), '{ "type": "commonjs", "dependencies": { "next": "15" } }\n');
    await writeFile(join(outside, "x.js"), "module.exports = require('x');\n");
    linkFolder(outside, join(root, "vendor"));
    const binding = loadNativeBinding();
    const reads = [vi.spyOn(binding, "packageFacts"), vi.spyOn(binding, "nearestPackage"), vi.spyOn(binding, "serverGraphAsync")];
    const { edit, close } = await enforcerFor(root, CODE_RULE, sources);
    try {
      expect(await sourceFileFacts(root, "vendor/x.js", "javascript", undefined, true)).toEqual({});
      // Without a manifest a .js file is a module.
      expect(await edit([{ path: "vendor/x.js", language: "javascript", generatedText: "module.exports = require('x');\n" }])).toEqual({
        "vendor/x.js PROGRAM": 1,
      });
      expect(reads.flatMap(spy => spy.mock.calls).filter(call => call.some(argument => String(argument).includes("vendor")))).toEqual([]);
    } finally {
      vi.restoreAllMocks();
      await close();
    }
  });
});

describe("a Next app's server module graph (file.package.serverGraph)", () => {
  const program = (id: string, serverGraph: boolean) => ({
    id,
    violation: { code: id.toUpperCase(), anchor: "witness.span", message: id },
    forbid: { ast: { language: "typescript", file: { package: { serverGraph } }, rule: { kind: "program" } } },
  });
  const CODE_RULE = codeRuleSchema.parse({
    format: "rerail.policy/v1", id: "package-facts:server-graph", revision: 1, mode: "steer",
    scope: { include: ["**/*.ts", "**/*.tsx"], exclude: [] },
    clauses: [program("server", true), program("client", false)],
  });
  const CLIENT_WIDGET = "'use client';\nimport { useCounter } from './adapters/react';\nexport default function Widget() { return useCounter(); }\n";
  const sources = (): Sources => ({
    "package.json": '{ "dependencies": { "next": "16.0.0" } }\n',
    "tsconfig.json": '{\n  // the default alias\n  "compilerOptions": { "paths": { "@/*": ["./*"] } },\n}\n',
    "app/page.tsx": "import Widget from './widget';\nimport { useToggle } from '@/lib/toggle';\nimport './bridge';\nexport default function Page() { useToggle(); return <Widget />; }\n",
    "app/bridge/index.ts": "export * from '../shared/hook';\n",
    "app/shared/hook.ts": "export const hook = 1;\n",
    "app/widget.tsx": CLIENT_WIDGET,
    "app/adapters/react.ts": "import { useState } from 'react';\nexport const useCounter = () => useState(0)[0];\n",
    "lib/toggle.ts": "import { useReducer } from 'react';\nexport const useToggle = () => useReducer((on: boolean) => !on, false)[0];\n",
  });
  /** zechub: the module only a "use client" module imports is client code; the aliased one is the page's. */
  const ZECHUB = {
    "app/page.tsx SERVER": 1,
    "app/widget.tsx CLIENT": 1,
    "app/adapters/react.ts CLIENT": 1,
    "lib/toggle.ts SERVER": 1,
    "app/bridge/index.ts SERVER": 1,
    "app/shared/hook.ts SERVER": 1,
  };
  /** The widget without its directive: it and the module it imports join the server graph. */
  const SERVER = {
    "app/page.tsx SERVER": 1,
    "app/widget.tsx SERVER": 1,
    "app/adapters/react.ts SERVER": 1,
    "lib/toggle.ts SERVER": 1,
    "app/bridge/index.ts SERVER": 1,
    "app/shared/hook.ts SERVER": 1,
  };

  it.each(MODES)("is read alike through %s, an edit and a snapshot, and an edit that changes it resends the sources it moves", async (_name, git) => {
    const files = sources();
    const root = await repository(git, files);
    const { audit, edit, snapshot, derived, close } = await enforcerFor(root, CODE_RULE, files);
    try {
      expect(await audit()).toEqual({ status: "completed", reported: ZECHUB, failures: [] });
      expect(await edit()).toEqual(ZECHUB);
      expect(await snapshot()).toEqual(ZECHUB);
      expect(await derived()).toEqual(ZECHUB);

      // The widget's edit alone resends the module it imports, which was applied before.
      files["app/widget.tsx"] = CLIENT_WIDGET.replace("'use client';\n", "");
      await writeFile(join(root, "app/widget.tsx"), files["app/widget.tsx"]);
      expect(await edit([{ path: "app/widget.tsx", language: "tsx", generatedText: files["app/widget.tsx"] }])).toEqual({
        "app/widget.tsx SERVER": 1,
        "app/adapters/react.ts SERVER": 1,
      });
      expect(await audit()).toEqual({ status: "completed", reported: SERVER, failures: [] });
      expect(await snapshot()).toEqual(SERVER);
      expect(await derived()).toEqual(SERVER);

      // A nested package around the bridge is no edge: the hook beyond it, outside the new package, leaves the graph, and
      // the manifest's edit alone resends it.
      files["app/bridge/package.json"] = "{}\n";
      await writeFile(join(root, "app/bridge/package.json"), "{}\n");
      expect(await edit([{ path: "app/bridge/package.json", language: "json", generatedText: "{}\n" }])).toEqual({
        "app/shared/hook.ts CLIENT": 1,
      });
      const { "app/bridge/index.ts SERVER": _bridge, "app/shared/hook.ts SERVER": _hook, ...rest } = SERVER;
      const nested = { ...rest, "app/shared/hook.ts CLIENT": 1 };
      expect(await audit()).toEqual({ status: "completed", reported: nested, failures: [] });
      expect(await snapshot()).toEqual(nested);
      expect(await derived()).toEqual(nested);
    } finally {
      await close();
    }
  });

  it("keeps each source's membership through a catalog replacement, which reads each package's graph once", async () => {
    const files = sources();
    const root = await repository(false, files);
    let codeRule = CODE_RULE;
    const { edit, close } = await enforcerFor(root, () => codeRule, files);
    const walks = vi.spyOn(loadNativeBinding(), "serverGraphAsync");
    try {
      expect(await edit()).toEqual(ZECHUB);
      // A new revision replaces the workspace before the next edit: every applied source is applied again with facts
      // from one walk of the graph on disk, then the edit walks it once with its own text.
      codeRule = codeRuleSchema.parse({ ...CODE_RULE, revision: 2, clauses: [program("server_v2", true), program("client_v2", false)] });
      walks.mockClear();
      expect(await edit([{ path: "lib/toggle.ts", language: "typescript", generatedText: files["lib/toggle.ts"]! }])).toEqual({
        "lib/toggle.ts SERVER_V2": 1,
      });
      expect(walks.mock.calls.map(([, folder, overlayPath]) => [folder, overlayPath ?? null])).toEqual([["", null], ["", "lib/toggle.ts"]]);
      // The replacement sent the widget's import as client code, so the widget's edit that drops its directive resends it.
      files["app/widget.tsx"] = CLIENT_WIDGET.replace("'use client';\n", "");
      await writeFile(join(root, "app/widget.tsx"), files["app/widget.tsx"]);
      expect(await edit([{ path: "app/widget.tsx", language: "tsx", generatedText: files["app/widget.tsx"] }])).toEqual({
        "app/widget.tsx SERVER_V2": 1,
        "app/adapters/react.ts SERVER_V2": 1,
      });
    } finally {
      walks.mockRestore();
      await close();
    }
  });

  it("routes a source outside the code rule's scope whose imports move a source inside it", async () => {
    // The rule reads only app/shared; the page that reaches the hook there is outside its scope.
    const scoped = codeRuleSchema.parse({ ...CODE_RULE, id: "package-facts:server-graph-scoped", scope: { include: ["app/shared/**"], exclude: [] } });
    const files = sources();
    const root = await repository(false, files);
    const { edit, audit, acceptsPath, close } = await enforcerFor(root, scoped, files);
    try {
      // Graph inputs route whatever the scope: sources, and files whose folder may hide src/app.
      expect(acceptsPath("app/page.tsx")).toBe(true);
      expect(acceptsPath("app/styles.json")).toBe(true);
      expect(acceptsPath("data/settings.json")).toBe(false);
      expect(await edit([{ path: "app/shared/hook.ts", language: "typescript", generatedText: files["app/shared/hook.ts"]! }])).toEqual({
        "app/shared/hook.ts SERVER": 1,
      });
      // The page drops its import of the bridge: its edit is routed, and resends the hook it no longer reaches.
      files["app/page.tsx"] = files["app/page.tsx"]!.replace("import './bridge';\n", "");
      await writeFile(join(root, "app/page.tsx"), files["app/page.tsx"]);
      expect(await edit([{ path: "app/page.tsx", language: "tsx", generatedText: files["app/page.tsx"] }])).toEqual({
        "app/shared/hook.ts CLIENT": 1,
      });
      expect(await audit()).toEqual({ status: "completed", reported: { "app/shared/hook.ts CLIENT": 1 }, failures: [] });
    } finally {
      await close();
    }
  });

  it("gives the files of a package with no graph no membership, so neither value holds", async () => {
    const files = sources();
    const root = await repository(false, files);
    const { edit, snapshot, close } = await enforcerFor(root, CODE_RULE, files);
    // The binding has no graph for the package (an entry unreadable, or past the walk's bounds).
    const walks = vi.spyOn(loadNativeBinding(), "serverGraphAsync").mockResolvedValue(null);
    try {
      const cache = sourceFactsCache();
      for (const path of ["app/page.tsx", "app/widget.tsx"]) {
        const facts = await sourceFileFacts(root, path, "tsx", cache, true);
        expect(facts.package).toMatchObject({ folder: "", dependencies: ["next"] });
        expect(facts.package).not.toHaveProperty("serverGraph");
      }
      // One walk per package and cache, its absence cached too.
      expect(walks).toHaveBeenCalledOnce();
      expect(await edit()).toEqual({});
      expect(await snapshot()).toEqual({});
    } finally {
      walks.mockRestore();
      await close();
    }
  });

  it("never walks a package through a symlinked folder that leads outside the workspace", async () => {
    const files = sources();
    const root = await repository(false, { "package.json": "{}\n" });
    // A Next app outside, reached through `vendor`: its page would be in its server graph.
    const outside = await directory("rerail-package-facts-outside-");
    for (const [path, source] of Object.entries(files)) {
      await mkdir(dirname(join(outside, path)), { recursive: true });
      await writeFile(join(outside, path), source);
    }
    linkFolder(outside, join(root, "vendor"));
    const binding = loadNativeBinding();
    const reads = [vi.spyOn(binding, "packageFacts"), vi.spyOn(binding, "nearestPackage"), vi.spyOn(binding, "serverGraphAsync")];
    const { edit, close } = await enforcerFor(root, CODE_RULE, {});
    try {
      expect(await edit([{ path: "vendor/app/page.tsx", language: "tsx", generatedText: files["app/page.tsx"]! }])).toEqual({});
      expect(reads.flatMap(spy => spy.mock.calls).filter(call => call.some(argument => String(argument).includes("vendor")))).toEqual([]);
    } finally {
      vi.restoreAllMocks();
      await close();
    }
  });

  it("reuses PackageFactsReader across consecutive edits and invalidates immediately when a second writer edits or adds package.json", async () => {
    const manifestRule = codeRuleSchema.parse({
      format: "rerail.policy/v1",
      id: "test:package-type-require",
      revision: 1,
      mode: "steer",
      scope: { include: ["**/*.js"], exclude: [] },
      clauses: [
        {
          id: "require",
          violation: { code: "REQUIRE", anchor: "witness.span", message: "CommonJS require" },
          forbid: { ast: { language: "typescript", languageOptions: {}, rule: { kind: "identifier", resolves: { global: ["require"] } } } },
        },
      ],
    });
    const root = await repository(false, {
      "package.json": JSON.stringify({ name: "app", type: "commonjs" }) + "\n",
      "src/a.js": "const a = 1;\n",
    });
    const past = new Date(Date.now() - 10_000);
    await utimes(join(root, "package.json"), past, past);

    const binding = loadNativeBinding();
    const OriginalReader = binding.PackageFactsReader;
    let readerConstructs = 0;
    const SpyReader = class extends OriginalReader {
      constructor(r: string) {
        super(r);
        readerConstructs += 1;
      }
    };
    const clock = vi.spyOn(Date, "now").mockReturnValue(Date.now() + 10_000);
    const origDesc = Object.getOwnPropertyDescriptor(binding, "PackageFactsReader");
    Object.defineProperty(binding, "PackageFactsReader", { value: SpyReader, configurable: true, writable: true });
    const { edit, close } = await enforcerFor(root, manifestRule, {});
    try {
      for (let i = 0; i < 5; i += 1) {
        const res = await edit([{ path: `src/f${i}.js`, language: "javascript", generatedText: `module.exports = require("m${i}");\n` }]);
        expect(res).toEqual({ [`src/f${i}.js REQUIRE`]: 1 });
      }
      expect(readerConstructs).toBe(1);

      // Second writer switches root package.json to ESM -> next edit must rebuild reader and clear REQUIRE.
      await writeFile(join(root, "package.json"), JSON.stringify({ name: "app", type: "module" }) + "\n");
      const afterRootEdit = await edit([{ path: "src/f5.js", language: "javascript", generatedText: 'module.exports = require("m5");\n' }]);
      expect(afterRootEdit).toEqual({});
      expect(readerConstructs).toBeGreaterThanOrEqual(2);

      // Second writer creates a nested src/package.json back to commonjs -> next edit must rebuild reader and report REQUIRE.
      await writeFile(join(root, "src", "package.json"), JSON.stringify({ name: "sub", type: "commonjs" }) + "\n");
      const afterNestedAdd = await edit([{ path: "src/f6.js", language: "javascript", generatedText: 'module.exports = require("m6");\n' }]);
      expect(afterNestedAdd).toEqual({ "src/f6.js REQUIRE": 1 });
      expect(readerConstructs).toBeGreaterThanOrEqual(3);
    } finally {
      clock.mockRestore();
      if (origDesc) Object.defineProperty(binding, "PackageFactsReader", origDesc);
      await close();
    }
  });
});
