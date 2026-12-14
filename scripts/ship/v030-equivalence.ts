#!/usr/bin/env node
// Differential equivalence suite: compares Rerail 0.2.4 (main) engine + rules against Rerail 0.3.0 (HEAD) engine + rules
// across all 26 shipped rule packs (both JSON-ported packs and authored .rerail packs).
//
//   node --import tsx scripts/ship/v030-equivalence.ts \
//     --baseline <0.2.4 checkout> \
//     --candidate <HEAD checkout> \
//     --packs <a,b | all> \
//     --out <out dir> \
//     [--corpora <corpora dir>] \
//     [--ledger <docs/rule-syntax/v030-equivalence.json>] \
//     [--include-crlf] \
//     [--timeout-s 1800]
//
// For each pack, runs scripts/ship/product-run.ts --details on both baseline and candidate over:
//   1. `examples`       pack.json rules[].examples (caught + passes)
//   2. `inline-tests`   .fixture blocks extracted from the pack's .rerail files
//   3. `pulled`         pulled S3 test data under packs/<pack>/upstream/*/ (when present)
//   4. `real`           real-code corpus from --corpora (mapped per pack ecosystem, when present)
//   5. `crlf`           CRLF-converted copy of examples (when --include-crlf is set; probes decision 0612)
//
// Compares exact finding sets (rule, path, line, code) for every rule present in both baseline and candidate, plus
// column, message, and fix parity. Exits 0 iff there are 0 candidate compile/run failures and 0 unexplained finding diffs.

import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const HERE = dirname(fileURLToPath(import.meta.url));
const SELF = resolve(HERE, "..", "..");
const PRODUCT_RUN = join(HERE, "product-run.ts");

/** Ecosystem real-code corpus mapping covering all 26 published packs (13 in corpora.json + 13 authored packs). */
const PACK_REAL_CORPUS: Readonly<Record<string, string>> = {
  alembic: "samples-python",
  blade: "samples-blade",
  celery: "samples-python",
  complexity: "rerail-typescript",
  django: "samples-python",
  drf: "samples-python",
  fastapi: "samples-python",
  javascript: "rerail-typescript",
  next: "samples-next",
  node: "rerail-typescript",
  php: "samples-php",
  "postgres-migrations": "samples-sql",
  prisma: "samples-next",
  pydantic: "samples-python",
  pytest: "samples-python",
  python: "samples-python",
  "python-practice": "samples-python",
  "python-security": "samples-python",
  react: "samples-react",
  rerail: "rerail-repository",
  rust: "rerail-native",
  sql: "samples-sql",
  sqlalchemy: "samples-python",
  "tanstack-query": "samples-react",
  typescript: "rerail-typescript",
  vue: "samples-vue",
};

interface Fix {
  readonly span: { readonly startByte: number; readonly endByte: number; readonly startLine: number; readonly startColumn: number };
  readonly text: string;
}

/** product-run.ts --details row: [rule, path, line, code, column, message, fix] */
type DetailRow = [string, string, number, string, number, string?, (Fix | null)?];

interface ProductRunOutput {
  readonly files: number;
  readonly rules: number;
  readonly compiled: number;
  readonly compileErrors: readonly { readonly rule: string; readonly error: string }[];
  readonly findings: readonly DetailRow[];
  readonly failures: readonly { readonly rule: string; readonly code: string; readonly message: string }[];
  readonly loadMs: number;
  readonly compileMs: number;
  readonly evaluateMs: number;
}

interface FindingEntry {
  readonly rule: string;
  readonly path: string;
  readonly line: number;
  readonly code: string;
  readonly column: number;
  readonly message: string;
  readonly fixText: string | null;
}

interface RuleCorpusDiff {
  readonly corpus: string;
  readonly rule: string;
  readonly baselineCount: number;
  readonly candidateCount: number;
  readonly onlyInBaseline: readonly FindingEntry[];
  readonly onlyInCandidate: readonly FindingEntry[];
  readonly columnDiffs: readonly { readonly path: string; readonly line: number; readonly code: string; readonly baselineCol: number; readonly candidateCol: number }[];
  readonly fixDiffs: readonly { readonly path: string; readonly line: number; readonly code: string; readonly baselineFix: string | null; readonly candidateFix: string | null }[];
}

interface CorpusSummary {
  readonly corpus: string;
  readonly files: number;
  readonly baselineRules: number;
  readonly candidateRules: number;
  readonly sharedRules: number;
  readonly baselineFindings: number;
  readonly candidateFindings: number;
  readonly baselineCompileErrors: readonly { readonly rule: string; readonly error: string }[];
  readonly candidateCompileErrors: readonly { readonly rule: string; readonly error: string }[];
  readonly baselineFailures: readonly { readonly rule: string; readonly code: string; readonly message: string }[];
  readonly candidateFailures: readonly { readonly rule: string; readonly code: string; readonly message: string }[];
  readonly findingDiffs: readonly RuleCorpusDiff[];
  readonly deepParityDiffs: readonly RuleCorpusDiff[];
}

interface PackEquivalenceReport {
  readonly schema: "rerail.v030-equivalence/v1";
  readonly pack: string;
  readonly sharedRules: readonly string[];
  readonly addedRules: readonly string[];
  readonly removedRules: readonly string[];
  readonly corpora: readonly CorpusSummary[];
  readonly unexplainedDiffs: number;
  readonly candidateErrors: number;
  readonly pass: boolean;
}

interface LedgerEntry {
  readonly pack: string;
  readonly rule: string;
  readonly corpus?: string;
  readonly reason: string;
}

interface EquivalenceLedger {
  readonly schema: "rerail.v030-equivalence-ledger/v1";
  readonly allowed: readonly LedgerEntry[];
}

function listPublishedPacks(root: string): string[] {
  const packsDir = join(root, "packs");
  return readdirSync(packsDir)
    .filter((id) => {
      const pkgPath = join(packsDir, id, "package.json");
      const packPath = join(packsDir, id, "pack.json");
      if (!existsSync(pkgPath) || !existsSync(packPath)) return false;
      const pkg = JSON.parse(readFileSync(pkgPath, "utf8")) as { private?: boolean };
      return pkg.private !== true;
    })
    .sort();
}

function packRuleIds(checkout: string, pack: string): string[] {
  const packPath = join(checkout, "packs", pack, "pack.json");
  if (!existsSync(packPath)) return [];
  const manifest = JSON.parse(readFileSync(packPath, "utf8")) as { rules?: readonly { readonly id: string }[] };
  return (manifest.rules ?? []).map((r) => r.id).sort();
}

function safeWrite(root: string, relPath: string, content: string): void {
  const cleaned = relPath.replace(/^\/+/u, "").replace(/\.\.(?:\/|$)/gu, "_/");
  const target = join(root, cleaned);
  mkdirSync(dirname(target), { recursive: true });
  writeFileSync(target, content);
}

/** Materialize pack.json rules[].examples (caught + passes) into disjoint subdirectories. */
function buildExamplesCorpus(checkout: string, pack: string, dir: string, crlf: boolean): number {
  const packPath = join(checkout, "packs", pack, "pack.json");
  if (!existsSync(packPath)) return 0;
  const manifest = JSON.parse(readFileSync(packPath, "utf8")) as {
    rules?: readonly {
      readonly id: string;
      readonly examples?: {
        readonly caught?: { readonly path?: string; readonly text?: string };
        readonly passes?: { readonly path?: string; readonly text?: string };
      };
    }[];
  };
  let count = 0;
  for (const rule of manifest.rules ?? []) {
    for (const kind of ["caught", "passes"] as const) {
      const ex = rule.examples?.[kind];
      if (ex?.path === undefined || ex.text === undefined) continue;
      const text = crlf ? ex.text.replace(/\r?\n/gu, "\r\n") : ex.text;
      safeWrite(join(dir, `${rule.id}__${kind}`), ex.path, text);
      count += 1;
    }
  }
  return count;
}

/** Extract `.fixture "path" ```...```` blocks from `.rerail` files in a pack's rules/. */
function buildInlineTestsCorpus(checkout: string, pack: string, dir: string): number {
  const rulesDir = join(checkout, "packs", pack, "rules");
  if (!existsSync(rulesDir)) return 0;
  let count = 0;
  const fixtureRe = /\.fixture\s+"([^"]+)"\s+(?:```([\s\S]*?)```|`([^`\n]*)`)/gu;
  for (const entry of readdirSync(rulesDir).sort()) {
    if (!entry.endsWith(".rerail")) continue;
    const text = readFileSync(join(rulesDir, entry), "utf8");
    const stem = entry.replace(/\.rerail$/u, "");
    let idx = 0;
    for (const match of text.matchAll(fixtureRe)) {
      const rel = match[1]!;
      const body = match[2] ?? match[3] ?? "";
      // Dedent fenced fixture body the same way testing.rs does.
      const lines = body.replace(/^\r?\n/u, "").split(/\r?\n/u);
      const indents = lines.filter((l) => l.trim().length > 0).map((l) => /^ */u.exec(l)![0].length);
      const minIndent = indents.length > 0 ? Math.min(...indents) : 0;
      const dedented = lines.map((l) => l.slice(minIndent)).join("\n");
      safeWrite(join(dir, `${stem}__t${idx}`), rel, dedented);
      idx += 1;
      count += 1;
    }
  }
  return count;
}

/** Collect pulled S3 test fixtures/authored cases if present under packs/<pack>/upstream/. */
function findPulledFixturesDir(checkout: string, pack: string, workDir: string): { dir: string; files: number } | null {
  const upstream = join(checkout, "packs", pack, "upstream");
  if (!existsSync(upstream)) return null;
  let copied = 0;
  const dest = join(workDir, "pulled");
  for (const tool of readdirSync(upstream).sort()) {
    const toolDir = join(upstream, tool);
    if (!statSync(toolDir).isDirectory()) continue;
    for (const sub of ["authored", "fixtures"]) {
      const src = join(toolDir, sub);
      if (!existsSync(src) || !statSync(src).isDirectory()) continue;
      const target = join(dest, `${tool}_${sub}`);
      mkdirSync(dirname(target), { recursive: true });
      cpSync(src, target, { recursive: true });
      copied += countFiles(target);
    }
  }
  return copied > 0 ? { dir: dest, files: copied } : null;
}

function countFiles(dir: string): number {
  let total = 0;
  const walk = (d: string): void => {
    for (const entry of readdirSync(d, { withFileTypes: true })) {
      const full = join(d, entry.name);
      if (entry.isDirectory()) walk(full);
      else if (entry.isFile()) total += 1;
    }
  };
  if (existsSync(dir)) walk(dir);
  return total;
}

function runProduct(checkout: string, corpusDir: string, rulesDir: string, outFile: string, timeoutS: number): ProductRunOutput {
  const tmp = mkdtempSync(join(tmpdir(), "rerail-v030-eq-"));
  try {
    const res = spawnSync(
      process.execPath,
      ["--import", "tsx", PRODUCT_RUN, checkout, corpusDir, outFile, rulesDir, "--details"],
      {
        cwd: SELF,
        env: {
          ...process.env,
          RERAIL_RR_LIB: join(checkout, "docs", "rule-syntax", "lib"),
          RERAIL_RR_MEMORY_MB: process.env.RERAIL_RR_MEMORY_MB ?? "10240",
          RERAIL_RR_DEADLINE_MS: process.env.RERAIL_RR_DEADLINE_MS ?? "1800000",
          SHIPBAR_ENGINE_TMPDIR: tmp,
          RERAIL_TAPE_CACHE: "off",
        },
        timeout: timeoutS * 1000,
        maxBuffer: 1 << 28,
        encoding: "utf8",
      },
    );
    if (res.status !== 0 || !existsSync(outFile)) {
      throw new Error(`product-run failed (${checkout}, exit ${res.status}):\n${res.stderr || res.stdout}`);
    }
    return JSON.parse(readFileSync(outFile, "utf8")) as ProductRunOutput;
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
}

/** Run product-run, optionally chunking rule files into batches of at most `chunkRules` rules (preserving lib/ and multi-part policies). */
function runProductChunked(
  checkout: string,
  corpusDir: string,
  rulesDir: string,
  outFile: string,
  timeoutS: number,
  chunkRules: number,
  workDir: string,
): ProductRunOutput {
  if (chunkRules <= 0) return runProduct(checkout, corpusDir, rulesDir, outFile, timeoutS);
  const entries = readdirSync(rulesDir, { withFileTypes: true });
  const ruleFiles = entries.filter((e) => e.isFile() && (e.name.endsWith(".rerail") || e.name.endsWith(".json"))).map((e) => e.name).sort();
  // Group `<id>.<part>.rerail` with `<id>.rerail` / `<id>.json` by base stem before first `.`.
  const groups = new Map<string, string[]>();
  for (const name of ruleFiles) {
    const stem = name.split(".")[0]!;
    (groups.get(stem) ?? (groups.set(stem, []), groups.get(stem)!)).push(name);
  }
  const groupList = [...groups.values()];
  if (groupList.length <= chunkRules) return runProduct(checkout, corpusDir, rulesDir, outFile, timeoutS);

  const supportEntries = entries.filter((e) => !(e.isFile() && (e.name.endsWith(".rerail") || e.name.endsWith(".json"))));
  let files = 0;
  let rules = 0;
  let compiled = 0;
  let loadMs = 0;
  let compileMs = 0;
  let evaluateMs = 0;
  const compileErrors: { readonly rule: string; readonly error: string }[] = [];
  const findings: DetailRow[] = [];
  const failures: { readonly rule: string; readonly code: string; readonly message: string }[] = [];

  for (let i = 0; i < groupList.length; i += chunkRules) {
    const slice = groupList.slice(i, i + chunkRules);
    const chunkIdx = Math.floor(i / chunkRules);
    const chunkDir = mkdtempSync(join(workDir, `chunk-${chunkIdx}-`));
    try {
      for (const sup of supportEntries) {
        cpSync(join(rulesDir, sup.name), join(chunkDir, sup.name), { recursive: true });
      }
      for (const group of slice) {
        for (const name of group) {
          cpSync(join(rulesDir, name), join(chunkDir, name));
        }
      }
      const chunkOut = `${outFile}.chunk${chunkIdx}.json`;
      const res = runProduct(checkout, corpusDir, chunkDir, chunkOut, timeoutS);
      files = res.files;
      rules += res.rules;
      compiled += res.compiled;
      loadMs += res.loadMs;
      compileMs += res.compileMs;
      evaluateMs += res.evaluateMs;
      compileErrors.push(...res.compileErrors);
      findings.push(...res.findings);
      failures.push(...res.failures);
    } finally {
      rmSync(chunkDir, { recursive: true, force: true });
    }
  }
  return { files, rules, compiled, compileErrors, findings, failures, loadMs, compileMs, evaluateMs };
}

function listFiles(dir: string): string[] {
  const out: string[] = [];
  const walk = (d: string): void => {
    for (const entry of readdirSync(d, { withFileTypes: true })) {
      const full = join(d, entry.name);
      if (entry.isDirectory()) walk(full);
      else if (entry.isFile()) out.push(relative(dir, full));
    }
  };
  if (existsSync(dir)) walk(dir);
  return out.sort();
}

/** Run product-run, optionally chunking corpus files (for per-file packs with 10k+ pulled fixtures) and/or rules. */
function runProductWithChunking(
  checkout: string,
  corpusDir: string,
  rulesDir: string,
  outFile: string,
  timeoutS: number,
  chunkRules: number,
  chunkFiles: number,
  workDir: string,
): ProductRunOutput {
  if (chunkFiles <= 0) {
    return runProductChunked(checkout, corpusDir, rulesDir, outFile, timeoutS, chunkRules, workDir);
  }
  const allFiles = listFiles(corpusDir);
  if (allFiles.length <= chunkFiles) {
    return runProductChunked(checkout, corpusDir, rulesDir, outFile, timeoutS, chunkRules, workDir);
  }
  let files = 0;
  let rules = 0;
  let compiled = 0;
  let loadMs = 0;
  let compileMs = 0;
  let evaluateMs = 0;
  const compileErrors: { readonly rule: string; readonly error: string }[] = [];
  const findings: DetailRow[] = [];
  const failures: { readonly rule: string; readonly code: string; readonly message: string }[] = [];
  const seenCompileErr = new Set<string>();

  for (let i = 0; i < allFiles.length; i += chunkFiles) {
    const slice = allFiles.slice(i, i + chunkFiles);
    const batchIdx = Math.floor(i / chunkFiles);
    const batchDir = mkdtempSync(join(workDir, `fbatch-${batchIdx}-`));
    try {
      for (const rel of slice) {
        const dst = join(batchDir, rel);
        mkdirSync(dirname(dst), { recursive: true });
        cpSync(join(corpusDir, rel), dst);
      }
      const batchOut = `${outFile}.fb${batchIdx}.json`;
      const res = runProductChunked(checkout, batchDir, rulesDir, batchOut, timeoutS, chunkRules, workDir);
      files += res.files;
      rules = res.rules;
      compiled = res.compiled;
      loadMs += res.loadMs;
      compileMs += res.compileMs;
      evaluateMs += res.evaluateMs;
      for (const err of res.compileErrors) {
        const key = `${err.rule}\0${err.error}`;
        if (!seenCompileErr.has(key)) {
          seenCompileErr.add(key);
          compileErrors.push(err);
        }
      }
      findings.push(...res.findings);
      failures.push(...res.failures);
    } finally {
      rmSync(batchDir, { recursive: true, force: true });
    }
  }
  return { files, rules, compiled, compileErrors, findings, failures, loadMs, compileMs, evaluateMs };
}

/** Find an `_git` template repository inside pulled fixtures (e.g. postgres-migrations) and materialize it as `.git`. */
function buildPulledGitCorpus(pulledDir: string, workDir: string): { dir: string; files: number } | null {
  for (const sub of readdirSync(pulledDir).sort()) {
    const subPath = join(pulledDir, sub);
    if (!statSync(subPath).isDirectory()) continue;
    const gitTemplate = join(subPath, "_git");
    if (existsSync(gitTemplate) && statSync(gitTemplate).isDirectory()) {
      const dest = join(workDir, "pulled-git");
      cpSync(subPath, dest, { recursive: true });
      cpSync(gitTemplate, join(dest, ".git"), { recursive: true });
      rmSync(join(dest, "_git"), { recursive: true, force: true });
      return { dir: dest, files: countFiles(dest) };
    }
  }
  return null;
}

function toEntry(row: DetailRow): FindingEntry {
  return {
    rule: row[0],
    path: row[1],
    line: row[2],
    code: row[3],
    column: row[4],
    message: typeof row[5] === "string" ? row[5] : "",
    fixText: row[6] && typeof row[6] === "object" ? row[6].text : null,
  };
}

function keyOf(e: FindingEntry): string {
  return `${e.path}\0${e.line}\0${e.code}`;
}

function compareSide(
  corpus: string,
  shared: ReadonlySet<string>,
  base: ProductRunOutput,
  cand: ProductRunOutput,
): { findingDiffs: RuleCorpusDiff[]; deepParityDiffs: RuleCorpusDiff[] } {
  const byRule = (rows: readonly DetailRow[]): Map<string, FindingEntry[]> => {
    const map = new Map<string, FindingEntry[]>();
    for (const row of rows) {
      const entry = toEntry(row);
      if (!shared.has(entry.rule)) continue;
      let list = map.get(entry.rule);
      if (list === undefined) {
        list = [];
        map.set(entry.rule, list);
      }
      list.push(entry);
    }
    return map;
  };

  const baseMap = byRule(base.findings);
  const candMap = byRule(cand.findings);
  const allRules = [...new Set([...baseMap.keys(), ...candMap.keys()])].sort();

  const findingDiffs: RuleCorpusDiff[] = [];
  const deepParityDiffs: RuleCorpusDiff[] = [];

  for (const rule of allRules) {
    const bList = baseMap.get(rule) ?? [];
    const cList = candMap.get(rule) ?? [];

    const bByKey = new Map<string, FindingEntry[]>();
    for (const e of bList) {
      const k = keyOf(e);
      (bByKey.get(k) ?? (bByKey.set(k, []), bByKey.get(k)!)).push(e);
    }
    const cByKey = new Map<string, FindingEntry[]>();
    for (const e of cList) {
      const k = keyOf(e);
      (cByKey.get(k) ?? (cByKey.set(k, []), cByKey.get(k)!)).push(e);
    }

    const onlyInBaseline: FindingEntry[] = [];
    const onlyInCandidate: FindingEntry[] = [];
    const columnDiffs: { path: string; line: number; code: string; baselineCol: number; candidateCol: number }[] = [];
    const fixDiffs: { path: string; line: number; code: string; baselineFix: string | null; candidateFix: string | null }[] = [];

    const keys = [...new Set([...bByKey.keys(), ...cByKey.keys()])].sort();
    for (const k of keys) {
      const bs = [...(bByKey.get(k) ?? [])].sort((a, b) => a.column - b.column);
      const cs = [...(cByKey.get(k) ?? [])].sort((a, b) => a.column - b.column);
      const paired = Math.min(bs.length, cs.length);
      for (let i = 0; i < paired; i += 1) {
        const b = bs[i]!;
        const c = cs[i]!;
        if (b.column !== c.column) {
          columnDiffs.push({ path: b.path, line: b.line, code: b.code, baselineCol: b.column, candidateCol: c.column });
        }
        if (b.fixText !== c.fixText) {
          fixDiffs.push({ path: b.path, line: b.line, code: b.code, baselineFix: b.fixText, candidateFix: c.fixText });
        }
      }
      for (let i = paired; i < bs.length; i += 1) onlyInBaseline.push(bs[i]!);
      for (let i = paired; i < cs.length; i += 1) onlyInCandidate.push(cs[i]!);
    }

    const diff: RuleCorpusDiff = {
      corpus,
      rule,
      baselineCount: bList.length,
      candidateCount: cList.length,
      onlyInBaseline,
      onlyInCandidate,
      columnDiffs,
      fixDiffs,
    };
    if (onlyInBaseline.length > 0 || onlyInCandidate.length > 0) {
      findingDiffs.push(diff);
    } else if (columnDiffs.length > 0 || fixDiffs.length > 0) {
      deepParityDiffs.push(diff);
    }
  }
  return { findingDiffs, deepParityDiffs };
}

function isAllowedByLedger(ledger: EquivalenceLedger | null, pack: string, corpus: string, rule: string): boolean {
  if (ledger === null) return false;
  return ledger.allowed.some((entry) => entry.pack === pack && entry.rule === rule && (entry.corpus === undefined || entry.corpus === corpus));
}

function main(): void {
  const { values } = parseArgs({
    options: {
      baseline: { type: "string" },
      candidate: { type: "string", default: SELF },
      packs: { type: "string", default: "all" },
      out: { type: "string" },
      corpora: { type: "string" },
      ledger: { type: "string" },
      "include-crlf": { type: "boolean", default: false },
      "timeout-s": { type: "string", default: "1800" },
      "chunk-rules": { type: "string", default: "0" },
      "chunk-files": { type: "string", default: "0" },
    },
  });

  if (values.baseline === undefined || values.out === undefined) {
    console.error("usage: v030-equivalence.ts --baseline <dir> --out <dir> [--candidate <dir>] [--packs a,b|all] [--corpora <dir>] [--ledger <file>] [--include-crlf] [--chunk-rules N] [--chunk-files N]");
    process.exit(2);
  }

  const baseline = resolve(values.baseline);
  const candidate = resolve(values.candidate);
  const outDir = resolve(values.out);
  const corporaRoot = values.corpora !== undefined ? resolve(values.corpora) : null;
  const timeoutS = Number(values["timeout-s"]);
  const chunkRules = Number(values["chunk-rules"]);
  const chunkFiles = Number(values["chunk-files"]);
  const includeCrlf = values["include-crlf"];
  const ledger: EquivalenceLedger | null =
    values.ledger !== undefined && existsSync(values.ledger)
      ? (JSON.parse(readFileSync(values.ledger, "utf8")) as EquivalenceLedger)
      : null;

  mkdirSync(outDir, { recursive: true });
  const packs = values.packs === "all"
    ? listPublishedPacks(candidate)
    : values.packs.split(",").map((p) => p.trim()).filter(Boolean);

  let totalUnexplained = 0;
  let totalCandidateErrors = 0;
  const summaries: PackEquivalenceReport[] = [];

  for (const pack of packs) {
    const baseRulesDir = join(baseline, "packs", pack, "rules");
    const candRulesDir = join(candidate, "packs", pack, "rules");
    if (!existsSync(baseRulesDir) || !existsSync(candRulesDir)) {
      console.log(`[skip] ${pack}: missing rules dir on ${!existsSync(baseRulesDir) ? "baseline" : "candidate"}`);
      continue;
    }

    const baseIds = new Set(packRuleIds(baseline, pack));
    const candIds = new Set(packRuleIds(candidate, pack));
    const sharedRules = [...baseIds].filter((id) => candIds.has(id)).sort();
    const sharedSet = new Set(sharedRules);
    const addedRules = [...candIds].filter((id) => !baseIds.has(id)).sort();
    const removedRules = [...baseIds].filter((id) => !candIds.has(id)).sort();

    const workDir = mkdtempSync(join(tmpdir(), `rerail-eq-${pack}-`));
    const corporaToRun: { name: string; dir: string; files: number }[] = [];

    try {
      const exDir = join(workDir, "examples");
      const exFiles = buildExamplesCorpus(baseline, pack, exDir, false);
      if (exFiles > 0) corporaToRun.push({ name: "examples", dir: exDir, files: exFiles });

      const inlineDir = join(workDir, "inline-tests");
      const inlineFiles = buildInlineTestsCorpus(baseline, pack, inlineDir);
      if (inlineFiles > 0) corporaToRun.push({ name: "inline-tests", dir: inlineDir, files: inlineFiles });

      if (includeCrlf && exFiles > 0) {
        const crlfDir = join(workDir, "crlf");
        buildExamplesCorpus(baseline, pack, crlfDir, true);
        corporaToRun.push({ name: "crlf", dir: crlfDir, files: exFiles });
      }

      const pulled = findPulledFixturesDir(candidate, pack, workDir) ?? findPulledFixturesDir(baseline, pack, workDir);
      if (pulled !== null) {
        corporaToRun.push({ name: "pulled", dir: pulled.dir, files: pulled.files });
        const pulledGit = buildPulledGitCorpus(pulled.dir, workDir);
        if (pulledGit !== null) corporaToRun.push({ name: "pulled-git", dir: pulledGit.dir, files: pulledGit.files });
      }

      if (corporaRoot !== null) {
        const mapped = PACK_REAL_CORPUS[pack];
        if (mapped !== undefined) {
          const realDir = join(corporaRoot, "real", mapped);
          if (existsSync(realDir)) {
            corporaToRun.push({ name: `real:${mapped}`, dir: realDir, files: countFiles(realDir) });
          }
        }
      }

      const corpusResults: CorpusSummary[] = [];
      let packUnexplained = 0;
      let packCandidateErrors = 0;

      for (const corpus of corporaToRun) {
        console.log(`[eq] ${pack} / ${corpus.name} (${corpus.files} files, ${sharedRules.length} shared rules)...`);
        const baseOut = join(workDir, `${corpus.name.replace(/[:/]/gu, "_")}.base.json`);
        const candOut = join(workDir, `${corpus.name.replace(/[:/]/gu, "_")}.cand.json`);
        const baseRes = runProductWithChunking(baseline, corpus.dir, baseRulesDir, baseOut, timeoutS, chunkRules, chunkFiles, workDir);
        const candRes = runProductWithChunking(candidate, corpus.dir, candRulesDir, candOut, timeoutS, chunkRules, chunkFiles, workDir);
        const { findingDiffs, deepParityDiffs } = compareSide(corpus.name, sharedSet, baseRes, candRes);

        const unexplained = findingDiffs.filter((d) => !isAllowedByLedger(ledger, pack, corpus.name, d.rule));
        packUnexplained += unexplained.length;
        packCandidateErrors += candRes.compileErrors.length + candRes.failures.length;

        corpusResults.push({
          corpus: corpus.name,
          files: corpus.files,
          baselineRules: baseRes.rules,
          candidateRules: candRes.rules,
          sharedRules: sharedRules.length,
          baselineFindings: baseRes.findings.length,
          candidateFindings: candRes.findings.length,
          baselineCompileErrors: baseRes.compileErrors,
          candidateCompileErrors: candRes.compileErrors,
          baselineFailures: baseRes.failures,
          candidateFailures: candRes.failures,
          findingDiffs,
          deepParityDiffs,
        });
        console.log(
          `     base=${baseRes.findings.length} cand=${candRes.findings.length} findingDiffs=${findingDiffs.length} (unexplained=${unexplained.length}) deepDiffs=${deepParityDiffs.length} candErrs=${candRes.compileErrors.length + candRes.failures.length}`,
        );
      }

      const report: PackEquivalenceReport = {
        schema: "rerail.v030-equivalence/v1",
        pack,
        sharedRules,
        addedRules,
        removedRules,
        corpora: corpusResults,
        unexplainedDiffs: packUnexplained,
        candidateErrors: packCandidateErrors,
        pass: packUnexplained === 0 && packCandidateErrors === 0,
      };
      writeFileSync(join(outDir, `${pack}.json`), `${JSON.stringify(report, null, 2)}\n`);
      summaries.push(report);
      totalUnexplained += packUnexplained;
      totalCandidateErrors += packCandidateErrors;
    } finally {
      rmSync(workDir, { recursive: true, force: true });
    }
  }

  console.log("\n=== v0.2.4 vs v0.3.0 Equivalence Summary ===");
  for (const s of summaries) {
    console.log(
      `${s.pass ? "PASS" : "FAIL"}  ${s.pack.padEnd(22)} shared=${String(s.sharedRules.length).padStart(3)}  unexplained=${s.unexplainedDiffs}  candErrors=${s.candidateErrors}`,
    );
  }
  console.log(`\nTotal: ${summaries.filter((s) => s.pass).length}/${summaries.length} packs PASS, ${totalUnexplained} unexplained diffs, ${totalCandidateErrors} candidate errors`);
  if (totalUnexplained > 0 || totalCandidateErrors > 0) process.exit(1);
}

main();
