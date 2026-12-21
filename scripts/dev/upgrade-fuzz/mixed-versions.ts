/**
 * Real npm 0.2.7 -> target migration -> target -> 0.2.7, in the same synthetic home and repository.
 * P6 compares every old-supported rule's findings or records its explicit owning refusal; no surviving-intersection
 * oracle. P8 compares compatible machine-only state, separately classifying consented repository incompatibility.
 * Every expected/observed rule has a verdict. Zero common rules fail unless the entire input is explicitly refused.
 *
 * node --import tsx scripts/dev/upgrade-fuzz/mixed-versions.ts --r027 <bin> --first N --count N [--out DIR] [--compatible|--semantic] [--target-root PREFIX]
 * `--semantic` audits unrestricted offline fixtures, retaining old silent skips as failures rather than comparisons.
 * `--compatible` uses a separately predefined 0.2.7-supported control corpus with exact positive/negative expectations.
 * `--repository-files` consents to repository migration; it does not excuse P6 semantic changes in running rules.
 * `--target-root` selects an installed, packaged target (npm prefix), with version checked against its package metadata.
 * Writes classifications to results.jsonl and keeps failed synthetic inputs/reports. A wholly refused corpus fails.
 */
import { execFileSync, spawnSync } from "node:child_process";
import { appendFileSync, cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { z } from "zod";
import type { ScanReport } from "../../../src/cli/index.js";
import { compatibleControl } from "../../../test/support/upgrade/compatible-controls.js";
import { random } from "../../../test/support/upgrade/random.js";
import { drawnRule } from "../../../test/support/upgrade/rule-documents.js";
import { readTree, treeChanges, writeTree } from "../../../test/support/upgrade/trees.js";
import { repositoryWorld, type RepositoryWorld } from "../../../test/support/upgrade/worlds.js";

const ROOT = resolve(import.meta.dirname, "..", "..", "..");
const { values } = parseArgs({ options: { r027: { type: "string" }, "target-root": { type: "string" }, first: { type: "string", default: "1" }, count: { type: "string", default: "20" }, out: { type: "string", default: join(ROOT, "tmp", "upgrade-mixed") }, semantic: { type: "boolean", default: false }, compatible: { type: "boolean", default: false }, "repository-files": { type: "boolean", default: false } } });
if (values.compatible && values.semantic) throw new Error("Choose --compatible controls or --semantic unrestricted fixtures, not both");
const corpus = values.compatible ? "compatible-027" : values.semantic ? "unrestricted-offline" : "unrestricted";
const r027 = values.r027 ?? join(process.env.HOME ?? "", "r027", "node_modules", ".bin", "rerail");
const out = resolve(values.out!);
mkdirSync(out, { recursive: true });
const targetRoot = values["target-root"] === undefined ? undefined : resolve(values["target-root"]);
const targetPackage = targetRoot === undefined ? ROOT : join(targetRoot, "node_modules/@neralabs/rerail");
const targetVersion = z.object({ version: z.string() }).parse(JSON.parse(readFileSync(join(targetPackage, "package.json"), "utf8"))).version;
const findingSchema = z.object({ ruleId: z.string(), code: z.string(), path: z.string(), start: z.object({ line: z.number() }).nullable().optional() });
const scanSchema = z.object({
  tool: z.object({ name: z.literal("rerail"), version: z.string() }),
  status: z.enum(["completed", "failed"]),
  rules: z.array(z.object({ ruleId: z.string() })).default([]),
  violations: z.array(findingSchema).default([]),
  failures: z.array(z.object({ ruleId: z.string().nullable().optional(), message: z.string() })).default([]),
  notRun: z.array(z.object({ ruleId: z.string(), reason: z.string() })).default([]),
});
const migrationSchema = z.object({ schema: z.literal("rerail.migrate/1"), refused: z.array(z.object({ id: z.string(), reason: z.string().optional() })) });
interface Refusal { readonly ruleId: string | null; readonly reason: string }
interface Scan {
  readonly exit: number | null;
  readonly signal: string | null;
  readonly status: ScanReport["status"] | null;
  readonly version: string | null;
  readonly findings: readonly z.infer<typeof findingSchema>[];
  readonly ran: readonly string[];
  readonly refusals: readonly Refusal[];
  readonly reportProblem: string | null;
  readonly output: string;
}
interface RuleRun { readonly state: "ran" | "refused" | "unexplained"; readonly findings: readonly string[]; readonly reasons: readonly string[] }
interface Comparison { readonly outcome: "compared" | "refused" | "not-supported" | "consented-incompatible" | "changed" | "unexplained"; readonly reasons?: readonly string[] }

/** Real CLI JSON boundary; a legacy fatal plain-text exit is an explicit whole-command refusal, never a comparison. */
function scan(command: readonly string[], root: string, home: string): Scan {
  const run = spawnSync("nice", ["-n", "19", ...command, "scan", "--json", "--no-send", "--repo", root], {
    cwd: root, encoding: "utf8", timeout: 600_000, maxBuffer: 256 * 1024 * 1024,
    // A development binding override belongs to the target, never to the actual npm 0.2.7 reader.
    env: { ...process.env, RERAIL_ENGINE_PATH: command[0] === r027 || targetRoot !== undefined ? undefined : process.env.RERAIL_ENGINE_PATH, RERAIL_HOME: home, RERAIL_AUTOSTART: "0", RERAIL_TRAY: "0", RERAIL_MODIFY_PATH: "0", RERAIL_DEVICE_SECRET_STORE: "file", RERAIL_GPU_KERNELS_PACKAGE: "0" },
  });
  const output = `${run.stdout}\n${run.stderr}`;
  let json: unknown;
  try { json = JSON.parse(run.stdout); } catch { /* 0.2.7 can refuse a command before its JSON reporter starts. */ }
  const parsed = json === undefined ? undefined : scanSchema.safeParse(json);
  const report = parsed?.success === true ? parsed.data : undefined;
  const refusals: Refusal[] = [
    ...(report?.failures ?? []).map(item => ({ ruleId: item.ruleId ?? null, reason: item.message })),
    ...(report?.notRun ?? []).map(item => ({ ruleId: item.ruleId, reason: item.reason })),
  ].filter(item => item.reason.trim().length > 0);
  if (json === undefined && run.status === 1 && output.trim().length > 0) refusals.push({ ruleId: null, reason: output.trim() });
  return {
    exit: run.status, signal: run.signal, status: report?.status ?? null, version: report?.tool.version ?? null,
    findings: report?.violations ?? [], ran: (report?.rules ?? []).map(rule => rule.ruleId).sort(), refusals,
    reportProblem: parsed?.success === false ? parsed.error.message : null, output,
  };
}

/** Exact rule identities, not substring matches in diagnostic prose. */
function ruleRun(scan: Scan, id: string): RuleRun {
  if (scan.ran.includes(id)) return { state: "ran", findings: scan.findings.filter(finding => finding.ruleId === id)
    .map(finding => JSON.stringify([finding.code, finding.path, finding.start?.line ?? null])).sort(), reasons: [] };
  const reasons = scan.refusals.filter(item => item.ruleId === id || (item.ruleId === null && scan.status !== "completed")).map(item => item.reason);
  return { state: reasons.length > 0 ? "refused" : "unexplained", findings: [], reasons };
}

function compareRule(before: RuleRun, after: RuleRun, owningRefusals: readonly string[], consentedChange?: string): Comparison {
  if (before.state !== "ran") return { outcome: before.state === "refused" ? "not-supported" : "unexplained" };
  if (after.state === "ran") {
    if (JSON.stringify(before.findings) === JSON.stringify(after.findings)) return { outcome: "compared" };
    return consentedChange === undefined ? { outcome: "changed" } : { outcome: "consented-incompatible", reasons: [consentedChange] };
  }
  const reasons = [...after.reasons, ...owningRefusals];
  if (reasons.length > 0) return { outcome: "refused", reasons };
  return consentedChange === undefined ? { outcome: "unexplained" } : { outcome: "consented-incompatible", reasons: [consentedChange] };
}

/** Code each generated rule finds and passes, placed where its language/scope reads it. */
function withCode(world: RepositoryWorld): Record<string, string | { link: string }> {
  const tree: Record<string, string | { link: string }> = { ...world.tree };
  for (const rules of [...world.packs.map(pack => pack.rules), world.ownRules]) {
    for (const rule of rules) {
      const extensions = rule.language === "python" ? ["py"] : rule.language === "javascript" ? ["js"] : ["ts", "tsx"];
      for (const folder of ["src", "lib", ...world.packs.map(pack => pack.path.slice(0, -"/.rerail".length) + "/src")]) {
        for (const extension of extensions) {
          tree[`${folder}/${rule.id}-caught.${extension}`] = rule.caught;
          tree[`${folder}/${rule.id}-passes.${extension}`] = rule.passes;
        }
      }
    }
  }
  return tree;
}
function git(root: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.email=t@example.com", "-c", "user.name=T", ...args], { cwd: root, stdio: "ignore" });
}

const branch = targetRoot === undefined ? ["node", "--import", import.meta.resolve("tsx"), join(ROOT, "src", "cli", "cli.ts")]
  : [join(targetRoot, "node_modules/.bin/rerail")];
const v027 = [r027];
let failed = 0;
let compared = 0;
let comparedFindings = 0;
let refusedInputs = 0;
for (let seed = Number(values.first); seed < Number(values.first) + Number(values.count); seed += 1) {
  const base = mkdtempSync(join(tmpdir(), `rerail-mixed-${seed}-`));
  const root = join(base, "app");
  mkdirSync(root);
  const control = values.compatible ? compatibleControl(seed) : undefined;
  let world = control?.world;
  if (world === undefined) {
    const draw = random(seed);
    world = repositoryWorld(draw, seed);
    if (values.semantic) {
      const rule = drawnRule(draw, `synthetic-rule-${seed}`);
      world = { seed, tree: { [`.rerail/rules/${rule.id}.rerail`]: `${rule.text.split("\n.test")[0]!.trimEnd()}\n` },
        packsEntries: undefined, packsBreak: undefined, manifest: undefined, packs: [], ownRules: [rule], ruleIds: [rule.id] };
    }
  }
  const home = join(base, "home");
  git(root, "init", "--quiet", "--initial-branch=main");
  git(root, "remote", "add", "origin", "https://github.com/acme/app.git");
  writeTree(root, control === undefined ? withCode(world) : world.tree);
  git(root, "add", "-A");
  git(root, "commit", "--quiet", "-m", "0.2.x");
  const problems: string[] = [];
  const before = scan(v027, root, home);
  const beforeTargetTree = readTree(root);
  const beforeBranch = scan(branch, root, home);
  const migrate = spawnSync("nice", ["-n", "19", ...branch, "migrate", "--apply", ...(values["repository-files"] ? ["--repository-files"] : []), "--json", "--repo", root], {
    cwd: root, encoding: "utf8", timeout: 600_000,
    env: { ...process.env, RERAIL_ENGINE_PATH: targetRoot === undefined ? process.env.RERAIL_ENGINE_PATH : undefined, RERAIL_HOME: home, RERAIL_AUTOSTART: "0", RERAIL_TRAY: "0", RERAIL_DEVICE_SECRET_STORE: "file", RERAIL_GPU_KERNELS_PACKAGE: "0" },
  });
  const migrated = readTree(root);
  const afterBranch = scan(branch, root, home);
  const after027 = scan(v027, root, home);
  for (const [reader, result, expectedVersion] of [["0.2.7 before", before, "0.2.7"], ["branch before", beforeBranch, targetVersion], ["branch after", afterBranch, targetVersion], ["0.2.7 after", after027, "0.2.7"]] as const) {
    if (result.status !== null && result.version !== expectedVersion) problems.push(`${reader}: expected actual ${expectedVersion}, got ${result.version}`);
    if (result.signal !== null || (result.exit !== 0 && result.exit !== 1)) problems.push(`${reader}: crashed (exit ${result.exit}, signal ${result.signal})`);
    if (result.exit === 0 && result.status === null) problems.push(`${reader}: successful scan did not produce a report`);
    if (result.reportProblem !== null) problems.push(`${reader}: malformed scan report: ${result.reportProblem}`);
    if (/\n\s+at .+:\d+:\d+\)?\n/u.test(result.output)) problems.push(`${reader}: printed a stack`);
  }
  if (migrate.signal !== null || (migrate.status !== 0 && migrate.status !== 1)) problems.push(`migration did not finish: ${migrate.error?.message ?? migrate.signal ?? migrate.status}`);
  let migrationRefusals: z.infer<typeof migrationSchema>["refused"] = [];
  try { migrationRefusals = migrationSchema.parse(JSON.parse(migrate.stdout)).refused; }
  catch { problems.push(`migration did not produce its report: ${migrate.stderr.trim().slice(0, 300)}`); }
  const repositoryChanges = treeChanges(beforeTargetTree, migrated);
  const touched = treeChanges(migrated, readTree(root)).filter(line => !line.includes(".rerail/sessions"));
  if (!values["repository-files"] && repositoryChanges.length > 0) problems.push("P7: target scan or machine-only migration changed the repository");
  if (touched.length > 0) problems.push(`P8: scans changed the repository: ${touched.slice(0, 5).join("; ")}`);
  if (after027.exit === 1 && after027.output.trim() === "") problems.push("P8: 0.2.7 failed without a message");
  const consentedChange = values["repository-files"] && repositoryChanges.length > 0
    ? `Explicit --repository-files changed ${repositoryChanges.join("; ")}; 0.2.7 repository-format compatibility is not promised` : undefined;
  const ids = [...new Set([...world.ruleIds, ...before.ran, ...beforeBranch.ran, ...afterBranch.ran, ...after027.ran])].sort();
  const classifications = ids.map(id => {
    const old = ruleRun(before, id);
    const targetBefore = ruleRun(beforeBranch, id);
    const target = ruleRun(afterBranch, id);
    const downgrade = ruleRun(after027, id);
    const owners = new Set([id, ".rerail/rerail.json"]);
    if (control !== undefined && control.expected.some(finding => finding.ruleId === id)) owners.add(control.file);
    if (world.ownRules.some(rule => rule.id === id)) owners.add(`.rerail/rules/${id}.rerail`);
    for (const pack of world.packs) if (pack.rules.some(rule => rule.id === id)) {
      owners.add(`${pack.path}/rules/${id}.rerail`);
      owners.add(`${pack.path}/rerail.json`);
    }
    const reasons = migrationRefusals.filter(item => owners.has(item.id) && (item.reason?.trim().length ?? 0) > 0).map(item => item.reason!);
    const p6 = compareRule(old, target, reasons);
    const targetParity = compareRule(targetBefore, target, reasons);
    const p8 = compareRule(old, downgrade, [], consentedChange);
    for (const [name, result] of [["P6 old->target", p6], ["P6 target->target", targetParity], ["P8 old->old", p8]] as const) {
      if (result.outcome === "changed" || result.outcome === "unexplained") problems.push(`${name}: ${id} ${result.outcome}`);
    }
    return { id, old, targetBefore, target, downgrade, p6, targetParity, p8 };
  });
  if (control !== undefined) {
    if (before.status !== "completed" || JSON.stringify(before.ran) !== JSON.stringify([...world.ruleIds].sort())) problems.push("Control: 0.2.7 did not load every intended rule");
    for (const id of world.ruleIds) {
      const classified = classifications.find(item => item.id === id)!;
      const expected = control.expected.filter(finding => finding.ruleId === id).map(finding => JSON.stringify([finding.code, finding.path, finding.line])).sort();
      if (JSON.stringify(classified.old.findings) !== JSON.stringify(expected)) problems.push(`Control: ${id} did not find exactly its planted positives (and no passing sample)`);
      if (classified.p6.outcome !== "compared" || classified.targetParity.outcome !== "compared") problems.push(`Control: ${id} did not complete both target comparisons`);
      if (!values["repository-files"] && classified.p8.outcome !== "compared") problems.push(`Control: ${id} did not complete the compatible-state old-after comparison`);
    }
  }
  const common = classifications.filter(item => item.p6.outcome === "compared");
  const entireInputRefused = classifications.length > 0 && (classifications.every(item => item.old.state === "refused")
    || classifications.every(item => item.old.state === "refused" || item.p6.outcome === "refused"));
  if (common.length === 0 && !entireInputRefused) problems.push("P6: zero common running rules without an explicit refusal of the entire input");
  if (common.length > 0) {
    compared += 1;
    const positive = common.reduce((count, item) => count + item.old.findings.length, 0);
    comparedFindings += positive;
    if (values.semantic && positive === 0) problems.push("P6: semantic input had no positive baseline finding");
  } else if (entireInputRefused) refusedInputs += 1;
  const line = { seed, corpus,
    control: control === undefined ? null : { format: control.format, file: control.file, coreRange: control.coreRange, expected: control.expected, passing: control.passing },
    repositoryFiles: values["repository-files"], repositoryChanges, packsBreak: world.packsBreak ?? null, packs: world.packs.length, rules: world.ruleIds.length,
    migrateExit: migrate.status, versions: { before: before.version, beforeBranch: beforeBranch.version, afterBranch: afterBranch.version, after027: after027.version },
    before: [before.exit, before.status, before.findings.length, before.ran.length], beforeBranch: [beforeBranch.exit, beforeBranch.status, beforeBranch.findings.length, beforeBranch.ran.length],
    afterBranch: [afterBranch.exit, afterBranch.status, afterBranch.findings.length, afterBranch.ran.length], after027: [after027.exit, after027.status, after027.findings.length, after027.ran.length],
    refusals: { before: before.refusals, beforeBranch: beforeBranch.refusals, afterBranch: afterBranch.refusals, after027: after027.refusals }, classifications, entireInputRefused, problems };
  appendFileSync(join(out, "results.jsonl"), `${JSON.stringify(line)}\n`);
  if (problems.length > 0) {
    failed += 1;
    const kept = join(out, `seed-${seed}`);
    mkdirSync(kept, { recursive: true });
    writeFileSync(join(kept, "world.json"), JSON.stringify(world.tree, null, 1));
    writeFileSync(join(kept, "runs.json"), JSON.stringify({ before, beforeBranch, migrate: { exit: migrate.status, stdout: migrate.stdout, stderr: migrate.stderr }, afterBranch, after027 }, null, 1));
    cpSync(root, join(kept, "migrated"), { recursive: true, filter: path => !path.includes("/.git/") });
    console.log(`${corpus} seed ${seed}: ${problems.join(" | ")}`);
  } else console.log(`${corpus} seed ${seed}: ok (${common.length} compared rules; entire input refused: ${entireInputRefused})`);
  rmSync(base, { recursive: true, force: true });
}
console.log(`${corpus}: ${failed} of ${values.count} seeds failed; ${compared} differential scans, ${comparedFindings} baseline findings; ${refusedInputs} explicitly refused inputs`);
process.exitCode = failed === 0 && compared > 0 && comparedFindings > 0 ? 0 : 1;
