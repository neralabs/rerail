/**
 * Real-process personal migration, actual npm 0.2.7 enforcement, and an old writer racing authored canonical text.
 * Synthetic fixture shared with the personal-rules slice: a known print call, not an arbitrary-input equivalence claim.
 * node --import tsx scripts/dev/upgrade-fuzz/personal-versions.ts --old-root ~/r027 [--target-root PREFIX] [--seed 1]
 */
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { pathToFileURL } from "node:url";
import { z } from "zod";
import type * as EngineModule from "../../../src/engine/index.js";

type Engine = typeof EngineModule;
type Reader = Pick<Engine, "openRerailDatabase" | "getLibraryRule" | "runRerailPolicies">;
const ROOT = resolve(import.meta.dirname, "../../..");
const { values } = parseArgs({ options: {
  "old-root": { type: "string", default: join(process.env.HOME ?? "", "r027") },
  "target-root": { type: "string" },
  seed: { type: "string", default: "1" },
} });
const seed = z.coerce.number().int().nonnegative().parse(values.seed);
const targetRoot = values["target-root"] === undefined ? undefined : resolve(values["target-root"]);
const targetPackage = targetRoot === undefined ? ROOT : join(targetRoot, "node_modules/@neralabs/rerail");
const targetVersion = z.object({ version: z.string() }).parse(JSON.parse(readFileSync(join(targetPackage, "package.json"), "utf8"))).version;
const targetCommand = targetRoot === undefined
  ? [process.execPath, "--import", import.meta.resolve("tsx"), join(ROOT, "src/cli/cli.ts")]
  : [join(targetRoot, "node_modules/.bin/rerail")];
if (targetRoot !== undefined) delete process.env.RERAIL_ENGINE_PATH;
const base = mkdtempSync(join(tmpdir(), "rerail-personal-versions-"));
const home = join(base, "home");
const repo = join(base, "repo");
const env = { ...process.env, RERAIL_HOME: home, RERAIL_AUTOSTART: "0", RERAIL_DEVICE_SECRET_STORE: "file", RERAIL_GPU_KERNELS_PACKAGE: "0", RERAIL_TRAY: "0", RERAIL_MODIFY_PATH: "0" };
Object.assign(process.env, env);
const reportSchema = z.object({
  schema: z.literal("rerail.migrate/1"), pending: z.boolean(), backup: z.string().nullable(),
  steps: z.array(z.object({ step: z.string(), pending: z.boolean(), applied: z.boolean() })),
  refused: z.array(z.object({ id: z.string(), reason: z.string().optional() })),
});
const sourceId = "local:smoke-source";
const legacy = [
  `.policy "${sourceId}" revision 1`, '.description "Use logging."', ".language python", ".mode steer",
  ".decl print_call(c: loc)", 'print_call(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").',
  '.violation P(at: loc) code "P1" "no print"', "P(c) :- print_call(c).", "",
].join("\n");
const raw = JSON.stringify({ kind: "rerail", rule: { id: sourceId, source: legacy, files: {} } });

/** The actual CLI boundary, with only the requested step and explicit answers. */
function migrate(only: string, flags: readonly string[] = []) {
  const run = spawnSync("nice", ["-n", "19", ...targetCommand,
    "migrate", "--apply", "--only", only, "--json", ...flags], { cwd: repo, env, encoding: "utf8", timeout: 120_000, maxBuffer: 8 * 1024 * 1024 });
  assert.equal(run.signal, null, run.stderr);
  assert.ifError(run.error);
  return { exit: run.status, document: reportSchema.parse(JSON.parse(run.stdout)) };
}

/** Actors run sequentially: the old module must resolve its own native package, not a target development override. */
async function withOldEngine<T>(read: () => T | Promise<T>): Promise<T> {
  const configured = process.env.RERAIL_ENGINE_PATH;
  if (configured === undefined) return await read();
  delete process.env.RERAIL_ENGINE_PATH;
  try {
    return await read();
  } finally {
    process.env.RERAIL_ENGINE_PATH = configured;
  }
}

/** Enforce the policy path returned by this version's actual library reader. */
async function enforce(reader: Reader, expectedSource: string | RegExp): Promise<number> {
  const db = reader.openRerailDatabase(join(home, "rerail.sqlite"));
  try {
    const rule = reader.getLibraryRule(db, sourceId);
    assert(rule !== undefined && rule.document.kind === "rerail");
    if (typeof expectedSource === "string") assert.equal(rule.document.rule.source, expectedSource);
    else assert.match(rule.document.rule.source, expectedSource);
    assert(reader.getLibraryRule(db, "local:smoke-json") !== undefined);
    const result = await reader.runRerailPolicies({ root: repo, policies: [rule.document.rule.path], inputFiles: ["src/a.py"] });
    assert.equal(result.status, "completed");
    assert.deepEqual(result.failures, []);
    assert.deepEqual(result.findings.map(finding => finding.code), ["P1"]);
    return result.findings.length;
  } finally {
    db.$client.close();
  }
}

try {
  mkdirSync(home);
  mkdirSync(join(repo, "src"), { recursive: true });
  writeFileSync(join(repo, "README.md"), "# synthetic\n");
  writeFileSync(join(repo, "src/a.py"), "print(1)\n");
  execFileSync("git", ["init", "--quiet", "--initial-branch=main"], { cwd: repo });
  execFileSync("git", ["add", "."], { cwd: repo });
  execFileSync("git", ["-c", "user.name=Synthetic", "-c", "user.email=synthetic@example.com", "commit", "--quiet", "-m", "synthetic"], { cwd: repo });
  // This loading-boundary test must install its isolated home before engine modules can bind default state.
  const engine: Engine = targetRoot === undefined ? await import("../../../src/engine/index.js")
    : await import(pathToFileURL(join(targetPackage, "dist/engine/index.js")).href);
  assert.equal(engine.runningCoreVersion(), targetVersion);
  // These stable reader/writer APIs are exercised against the pinned real release, not a mock implementation.
  const oldPackage = join(resolve(values["old-root"]!), "node_modules/@neralabs/rerail");
  assert.equal(z.object({ version: z.string() }).parse(JSON.parse(readFileSync(join(oldPackage, "package.json"), "utf8"))).version, "0.2.7");
  const old: Reader & Pick<Engine, "loadRuleCatalog" | "storeLibraryRule"> = await withOldEngine(() => import(pathToFileURL(join(oldPackage, "dist/engine/index.js")).href));
  const path = join(home, "rerail.sqlite");
  const db = engine.openRerailDatabase(path);
  let attachmentsBefore: unknown[];
  try {
    const installed = engine.loadRuleCatalog(home);
    const checkout = engine.recordCheckout(db, repo, "person");
    engine.setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });
    for (const id of ["local:smoke-json", sourceId]) {
      const rule = engine.codeRuleSchema.parse({ format: "rerail.policy/v1", id, revision: 1, mode: "steer", clauses: [{
        id: `${id}:check`, violation: { anchor: "witness.span", code: "FORBIDDEN_PRINT", message: "No print" },
        forbid: { regex: { pattern: "\\bprint\\(", source: "file.content" } },
      }] });
      engine.upsertLibraryRule(db, installed, rule, "code");
      engine.addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: id });
    }
    db.$client.prepare("UPDATE library_rules SET document_json = ? WHERE rule_id = ?").run(raw, sourceId);
    db.$client.prepare("UPDATE rule_attachments SET created_at = ? WHERE source_kind = 'library_rule'").run(1765000000000 + seed);
    attachmentsBefore = db.$client.prepare("SELECT * FROM rule_attachments ORDER BY repository_key, folder, source_kind, source_id").all();
  } finally {
    db.$client.close();
  }
  const first = migrate("personal-rules");
  assert.equal(first.exit, 0, JSON.stringify(first.document));
  assert.deepEqual(first.document.refused, []);
  assert.notEqual(first.document.backup, null);
  const again = migrate("personal-rules");
  assert.equal(again.exit, 0);
  assert.equal(again.document.pending, false);
  assert.equal(again.document.steps[0]?.applied, false);
  const migrated = engine.openRerailDatabase(path);
  try {
    assert.equal(z.object({ document_json: z.string() }).parse(migrated.$client.prepare("SELECT document_json FROM library_rules WHERE rule_id = ?").get(sourceId)).document_json, raw);
    assert.equal(migrated.$client.prepare("SELECT count(*) FROM library_rules").pluck().get(), 2);
    assert.deepEqual(migrated.$client.prepare("SELECT * FROM rule_attachments ORDER BY repository_key, folder, source_kind, source_id").all(), attachmentsBefore);
  } finally {
    migrated.$client.close();
  }
  const findings = [await enforce(engine, /\.engine "0\.3\.0"/u), await withOldEngine(() => enforce(old, legacy)), await enforce(engine, /\.engine "0\.3\.0"/u)];
  const canonicalPath = join(home, "rules", "smoke-source.rerail");
  const canonical = readFileSync(canonicalPath, "utf8");
  const authored = canonical.replace('"no print"', `"authored target B ${seed}"`);
  assert.notEqual(authored, canonical);
  writeFileSync(canonicalPath, authored);
  const authoredImport = migrate("personal-rules");
  assert.equal(authoredImport.exit, 0, JSON.stringify(authoredImport.document));
  assert.deepEqual(authoredImport.document.refused, []);
  const oldEdit = await withOldEngine(() => {
    const stale = old.openRerailDatabase(path);
    try {
      const rule = old.getLibraryRule(stale, sourceId);
      assert(rule !== undefined && rule.document.kind === "rerail");
      old.storeLibraryRule(stale, old.loadRuleCatalog(home), { kind: "rerail", rule: { ...rule.document.rule, source: legacy.replace('"no print"', `"legacy editor A2 ${seed}"`) } });
      return z.object({ document_json: z.string() }).parse(stale.$client.prepare("SELECT document_json FROM library_rules WHERE rule_id = ?").get(sourceId)).document_json;
    } finally {
      stale.$client.close();
    }
  });
  const conflict = migrate("personal-rules");
  assert.equal(conflict.exit, 1, JSON.stringify(conflict.document));
  assert(conflict.document.refused.some(item => item.id === sourceId && item.reason?.includes("never saw this file")));
  assert.equal(readFileSync(canonicalPath, "utf8"), authored);
  const resolved = migrate("personal-rules", ["--choose", `keep:${sourceId}=file`]);
  assert.equal(resolved.exit, 0, JSON.stringify(resolved.document));
  assert.deepEqual(resolved.document.refused, []);
  const finalDb = engine.openRerailDatabase(path);
  try {
    assert.equal(z.object({ document_json: z.string() }).parse(finalDb.$client.prepare("SELECT document_json FROM library_rules WHERE rule_id = ?").get(sourceId)).document_json, oldEdit);
    assert.deepEqual(finalDb.$client.prepare("SELECT * FROM rule_attachments ORDER BY repository_key, folder, source_kind, source_id").all(), attachmentsBefore);
    const rule = engine.getLibraryRule(finalDb, sourceId);
    assert(rule !== undefined && rule.document.kind === "rerail");
    assert.match(rule.document.rule.source, new RegExp(`authored target B ${seed}`, "u"));
  } finally {
    finalDb.$client.close();
  }
  mkdirSync(join(repo, ".rerail"), { recursive: true });
  const manifest = '{"core":">=0.3.2-0","channel":"next"}\n';
  writeFileSync(join(repo, ".rerail/rerail.json"), manifest);
  const refused = migrate("custom-rules", ["--repository-files", "--choose", "team:local:smoke-json=team", "--choose", `team:${sourceId}=team`]);
  assert.equal(refused.exit, 1, JSON.stringify(refused.document));
  assert.equal(refused.document.steps[0]?.pending, false);
  assert.equal(refused.document.steps[0]?.applied, false);
  assert(refused.document.refused.some(item => item.id === ".rerail/rerail.json"));
  assert.equal(readFileSync(join(repo, ".rerail/rerail.json"), "utf8"), manifest);
  assert.equal(existsSync(join(repo, ".rerail/rules")), false);
  console.log(JSON.stringify({ seed, targetVersion, findings, legacyBytesPreserved: true, authoredAndOldEditsPreserved: true, explicitConflictResolution: true, invalidManifestRefused: true }));
} finally {
  rmSync(base, { recursive: true, force: true });
}
