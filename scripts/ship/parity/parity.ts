// The parity checks: for each pack whose `.rerail` translations ship in place of its JSON originals, what the
// translation suite (translations.ts, which compares findings) does not compare, each rule both ways. The decisions are
// parity-model.ts's; this runs the engines. Where a pack's originals and translations are: parity-layout.ts.
//
//   node --import tsx scripts/ship/parity/parity.ts (--pack <pack> | --packs a,b | --all) [--checks a,b] [--corpora <dir>]
//       [--out <dir>] [--timeout 3600] [--record]          (npm run parity:check -- …)
//
// The checks (--checks, all by default):
//   conformance  the upstream suite (conformance/languages) scores the pack's rules once with the originals and once
//                with the translations (RunOptions `documents`), every fixture unit and judged sample a case
//                (`cases`): each case the original passes, the translation must pass.
//   messages     every finding both sides report at one place (rule, path, line, code, column), on the translation
//                suite's corpora (translation-corpora.ts) with no option set: the rendered messages equal.
//   fixes        the same pairs' fixes, each applied to its file: equal, the translation's alone, the original's alone,
//                or different. Each side's result where it has one is checked: it parses (no syntax error the file did
//                not have, by the conformance runner's syntax probes) and the side's rule, run on the fixed file, no
//                longer reports the finding's place. No upstream fixed output is recorded in the conformance data
//                (fixtures.expected.json holds findings only), so none is compared.
//   options      every option an original declares (`define.options`) is one its translation reads (`describeRr`),
//                and both sides run with each option alone at each of its values (parity-model.ts `configurations`)
//                find the same, on the pack's examples, the rule's own upstream fixtures and the real-code corpora.
//   metadata     each rule's mode, description and codes, the originals' catalog against the translations' (each a
//                pack directory read by the product's catalog, `readRuleCatalog`).
//   suppression  each port's suppression names per linter (`violation.suppress` against `suppress` lines, as set-up
//                reads them: lint-config `portsOf`).
//   lintConfig   set-up's reading (`readRepositoryLintConfig`) of two repositories' lint configs that name every
//                ported upstream rule, one turning each on with options that are not its defaults, one turning each off:
//                the same settings from both catalogs.
// Both sides run through the product's path: product-run.ts (--details, --options), with the `.rerail` runner's deadline
// at --timeout (RERAIL_RR_DEADLINE_MS), and the deadline for reading rule files too (RERAIL_RR_DESCRIBE_DEADLINE_MS, 30 s
// in the product) unless set: a pack of hundreds of rules takes longer than that to read on a small machine, which the
// checks do not judge (the time is the product's to bound).
//
// A tool-call rule matches a coding agent's calls, not files: the translation suite compares it on calls, so no check
// here runs it. It and a corpus the pack has none of (no examples, no upstream recording, a recording the lock does not
// pin) are the report's notes, not problems; an original with no translation and a corpus not prepared are problems.
//
// Each check's differences are gated by the pack's parity record, docs/rule-syntax/packs/<pack>/parity.json
// (parity-model.ts `gateCheck`): every one listed, `right: translation`, with the observation the run made. --record
// rewrites each check that ran into the record, a new entry `right: unknown`. Writes <out>/<pack>.parity.json and
// <out>/<pack>.parity.md (--out defaults to .rerail/parity/out); exits 1 when a pack fails a check, 2 when it cannot run.

import { execFile } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { parseArgs } from "node:util";
import { loadPack } from "../../../conformance/languages/pack.js";
import type { T4Report } from "../../../conformance/languages/report.js";
import { type SourceFile, syntaxErrors } from "../../../conformance/languages/runner.js";
import { evaluateShard, WorkerPool, type PlanOptions } from "../../../conformance/languages/shards.js";
import { type GatesManifest, parseGatesManifest } from "../../../conformance/languages/manifest.js";
import { CODE_RULE_LANGUAGE_FAMILIES, languageFor, loadNativeBinding, portsOf, readRepositoryLintConfig, readRuleCatalog, type RuleCatalog } from "../../../src/engine/index.js";
import { originalIds, originalPath, type PackLayout, packLayout, parityPacks, ROOT, translationFiles, translationTables } from "./parity-layout.js";
import {
  applyFix,
  type Check,
  type CheckReport,
  CHECKS,
  compareCases,
  type ConfigurationDifference,
  compareConfiguration,
  compareFixes,
  type Configuration,
  configurations,
  type DetailedFinding,
  detailedFinding,
  emptyFixCounts,
  emptyRecord,
  type FixCounts,
  type FixDifference,
  fixProblems,
  gateCheck,
  lintConfigDifferences,
  type LintSetting,
  messageDifferences,
  metadataDifferences,
  type OptionDeclaration,
  optionValues,
  optionCases,
  pairFindings,
  placeKey,
  type ParityRecord,
  ParityRecordError,
  type ParityReport,
  parseRecord,
  recordObservations,
  renderMarkdown,
  renderRecord,
  type RuleMetadata,
  suppressionDifferences,
  unreadOptions,
  upstreamConfigurations,
} from "./parity-model.js";
import { type Corpus, packCorpora, readJson, refuse, Refusal } from "../translation-corpora.js";
import { FIXTURES_CORPUS } from "../translations-model.js";

const PRODUCT_RUN = join(ROOT, "scripts", "ship", "product-run.ts");

interface Options {
  corpora: string;
  out: string;
  checks: readonly Check[];
  record: boolean;
  timeoutS: number;
}

/** One pack's run: its layout, the rules compared, where it works, and its sides' rules dirs. */
interface PackRun {
  pack: string;
  layout: PackLayout;
  /** The rules compared: the originals with a translation, but for the tool-call rules. */
  ids: string[];
  /** The tool-call rules, each with its `sample.source`: they match a coding agent's calls, not files. */
  calls: Map<string, string>;
  work: string;
  o: Options;
  /** Each rule's translation files. */
  translations: Map<string, string[]>;
}

// ---------------------------------------------------------------- rules dirs and product runs

type Side = "original" | "translation";
const SIDES: readonly Side[] = ["original", "translation"];

/**
 * A rules dir product-run.ts runs: `ids`' originals as `<id>.json`, or their translations, each document at the top,
 * with every table they include where it is in the translations directory (beside them, or in `lib/`).
 */
function writeRulesDir(run: PackRun, side: Side, ids: readonly string[], dest: string): string {
  rmSync(dest, { recursive: true, force: true });
  mkdirSync(dest, { recursive: true });
  if (side === "original") for (const id of ids) cpSync(originalPath(run.layout, id), join(dest, `${id}.json`));
  else {
    for (const id of ids) for (const file of run.translations.get(id) ?? []) cpSync(file, join(dest, relative(run.layout.translations, file)));
    for (const table of translationTables(run.layout)) cpSync(join(run.layout.translations, table), join(dest, table), { recursive: true });
  }
  return dest;
}

/** product-run.ts's output. */
interface ProductRun {
  findings: unknown[][];
  failures: { rule: string; code: string; message: string }[];
  compileErrors: { rule: string; error: string }[];
}

let runs = 0;

/** One product-run.ts run with --details (and `extra`); its output, or why there is none. */
function productRun(run: PackRun, rulesDir: string, corpus: string, extra: readonly string[] = []): Promise<ProductRun | { error: string }> {
  runs += 1;
  const out = join(run.work, "runs", `${runs}.json`);
  const tmp = join(run.work, "runs", `${runs}.tmp`);
  mkdirSync(tmp, { recursive: true });
  const env = { ...process.env, SHIPBAR_ENGINE_TMPDIR: tmp, RERAIL_RR_DEADLINE_MS: String(run.o.timeoutS * 1000) };
  const args = ["--import", "tsx", PRODUCT_RUN, ROOT, corpus, out, rulesDir, "--details", ...extra];
  const { promise, resolve: done } = Promise.withResolvers<ProductRun | { error: string }>();
  execFile("node", args, { cwd: ROOT, env, timeout: run.o.timeoutS * 1000 + 60_000, maxBuffer: 1 << 26 }, (error, _stdout, stderr) => {
    rmSync(tmp, { recursive: true, force: true });
    if (error !== null || !existsSync(out)) return done({ error: `product-run.ts failed: ${(stderr || String(error)).trim().split("\n").slice(-3).join(" ")}` });
    const output = readJson<ProductRun>(out);
    rmSync(out);
    done(output);
  });
  return promise;
}

/** One side's run read: its findings of `ids` with their paths under `prefix`, its failures (each a text naming its rule), and the rules that do not compile, each with why. */
interface SideRead {
  findings: DetailedFinding[];
  failures: string[];
  refused: Map<string, string>;
}

function runFindings(output: ProductRun, ids: ReadonlySet<string>, prefix: string): SideRead {
  const findings = output.findings.map(detailedFinding).filter(f => ids.has(f.rule)).map(f => ({ ...f, path: `${prefix}${f.path}` }));
  const failures = output.failures.filter(f => ids.has(f.rule) && f.code !== "source-partial" && f.code !== "source-incomplete").map(f => `${f.rule}: ${f.code}: ${f.message}`);
  return { findings, failures, refused: new Map(output.compileErrors.filter(e => ids.has(e.rule)).map(e => [e.rule, e.error])) };
}

/** Both sides' findings on every directory of `corpora`, with the side and corpus of each failure. */
interface CorpusFindings {
  corpus: Corpus;
  original: DetailedFinding[];
  translation: DetailedFinding[];
}

/** Both sides run on every directory of each corpus with no option set; failures go to `failures`, by side and corpus. */
async function runCorpora(run: PackRun, corpora: readonly Corpus[], rulesDirs: Record<Side, string>, failures: string[]): Promise<CorpusFindings[]> {
  const ids = new Set(run.ids);
  const out: CorpusFindings[] = [];
  for (const corpus of corpora) {
    const found: CorpusFindings = { corpus, original: [], translation: [] };
    for (const { dir, prefix } of corpus.dirs) {
      for (const side of SIDES) {
        const output = await productRun(run, rulesDirs[side], dir);
        if ("error" in output) failures.push(`${side} on ${corpus.name}: ${output.error}`);
        else {
          const read = runFindings(output, ids, prefix);
          found[side].push(...read.findings);
          failures.push(...[...read.failures, ...[...read.refused].map(([rule, error]) => `${rule}: does not compile: ${error}`)].map(f => `${side} on ${corpus.name}: ${f}`));
        }
      }
    }
    out.push(found);
  }
  return out;
}

// ---------------------------------------------------------------- messages and fixes

/** A corpus file's bytes by its path as findings name it (the directory's prefix, then its path there). */
function corpusSources(corpus: Corpus, paths: ReadonlySet<string>): Map<string, Buffer> {
  const out = new Map<string, Buffer>();
  for (const { dir, prefix } of corpus.dirs) {
    for (const path of paths) if (path.startsWith(prefix) && existsSync(join(dir, path.slice(prefix.length)))) out.set(path, readFileSync(join(dir, path.slice(prefix.length))));
  }
  return out;
}

/**
 * Each rule's findings only one side reports at their place on one corpus, through the product's path: the
 * translation suite's comparison (`translations.ts`, through `run-policies`), listed beside the messages for evidence.
 */
function unpairedByRule(corpus: string, original: readonly DetailedFinding[], translation: readonly DetailedFinding[]): { corpus: string; rule: string; originalOnly: number; translationOnly: number; samples: string[] }[] {
  const rules = [...new Set([...original, ...translation].map(f => f.rule))].sort();
  return rules.flatMap(rule => {
    const d = compareConfiguration(original.filter(f => f.rule === rule), translation.filter(f => f.rule === rule));
    return d === undefined ? [] : [{ corpus, rule, ...d }];
  });
}

/** The messages check from both sides' findings; the findings only one side reports are counted and listed, not judged (the translation suite judges them). */
function messagesCheck(found: readonly CorpusFindings[], failures: readonly string[]): CheckReport {
  const observed: Record<string, Record<string, number>> = {};
  const detail: unknown[] = [];
  const table = { "paired findings": 0, "equal messages": 0, "different messages": 0, "rules differing": 0, "original only (not paired)": 0, "translation only (not paired)": 0 };
  for (const { corpus, original, translation } of found) {
    const { pairs, originalOnly, translationOnly } = pairFindings(original, translation);
    table["paired findings"] += pairs.length;
    table["original only (not paired)"] += originalOnly;
    table["translation only (not paired)"] += translationOnly;
    for (const d of messageDifferences(pairs)) {
      const byCorpus = (observed[d.rule] ??= {});
      byCorpus[corpus.name] = (byCorpus[corpus.name] ?? 0) + 1;
      detail.push({ corpus: corpus.name, ...d });
    }
    detail.push(...unpairedByRule(corpus.name, original, translation).map(unpaired => ({ unpaired })));
  }
  table["different messages"] = Object.values(observed).reduce((n, byCorpus) => n + Object.values(byCorpus).reduce((a, b) => a + b, 0), 0);
  table["equal messages"] = table["paired findings"] - table["different messages"];
  table["rules differing"] = Object.keys(observed).length;
  return { table, observed, detail, failures: [...failures], problems: [] };
}

/** One fix difference's files: the file before, and each side's result where it has a fix. */
interface FixFiles {
  difference: FixDifference;
  path: string;
  before: Buffer;
  after: Partial<Record<Side, Buffer>>;
}

/** The `n`th difference's file `source` as the syntax probes read it, at `<n>/<path>`; none for a file of no language. */
function probeFile(n: number, path: string, source: Buffer): SourceFile[] {
  const language = languageFor(path);
  return language === undefined ? [] : [{ path: `${n}/${path}`, language, source: source.toString("utf8") }];
}

/** Every language family's syntax probes: a fixed file of any language is read. */
const FAMILIES: readonly string[] = [...CODE_RULE_LANGUAGE_FAMILIES];

/**
 * One side's results checked: each written under `<work>/fixcheck/<side>/<n>/<path>` (`n` the difference's index), read
 * by the syntax probes, and run by the side's rule; into each difference's `checked`. `before` holds the syntax errors
 * of the files before any fix.
 */
async function verifySide(run: PackRun, side: Side, files: readonly FixFiles[], before: ReadonlyMap<string, unknown>, failures: string[]): Promise<void> {
  const root = join(run.work, "fixcheck", side);
  const mine = files.map((f, n) => [f, n] as const).filter(([f]) => f.after[side] !== undefined);
  if (mine.length === 0) return;
  for (const [f, n] of mine) {
    mkdirSync(dirname(join(root, String(n), f.path)), { recursive: true });
    writeFileSync(join(root, String(n), f.path), f.after[side]!);
  }
  const after = await syntaxErrors(FAMILIES, mine.flatMap(([f, n]) => probeFile(n, f.path, f.after[side]!)));
  const rules = [...new Set(mine.map(([f]) => f.difference.rule))];
  const output = await productRun(run, writeRulesDir(run, side, rules, join(run.work, "fixcheck-rules", side)), root);
  if ("error" in output) failures.push(`${side} on the fixed files: ${output.error}`);
  const findings = "error" in output ? undefined : new Set(output.findings.map(row => placeKey(detailedFinding(row))));
  for (const [f, n] of mine) {
    const at = `${n}/${f.path}`;
    const findingGone = findings !== undefined && !findings.has(placeKey({ ...f.difference.finding, path: at }));
    f.difference.checked = { ...f.difference.checked, [side]: { parses: !after.has(at) || before.has(at), findingGone } };
  }
}

/** Each side's results of the fix differences checked (`verifySide`): whether each parses and removes its finding. */
async function verifyFixes(run: PackRun, files: readonly FixFiles[], failures: string[]): Promise<void> {
  rmSync(join(run.work, "fixcheck"), { recursive: true, force: true });
  const before = await syntaxErrors(FAMILIES, files.flatMap((f, n) => probeFile(n, f.path, f.before)));
  for (const side of SIDES) await verifySide(run, side, files, before, failures);
}

/** `add`'s counts added into `into`'s, by rule. */
function addFixCounts(into: Map<string, FixCounts>, add: ReadonlyMap<string, FixCounts>): void {
  for (const [rule, counts] of add) {
    const sum = into.get(rule) ?? emptyFixCounts();
    for (const kind of Object.keys(sum) as (keyof FixCounts)[]) sum[kind] += counts[kind];
    into.set(rule, sum);
  }
}

/** A fix difference's files: the file before, and each side's result where it has a fix that applies. */
function fixFiles(difference: FixDifference, before: Buffer): FixFiles {
  const after: Partial<Record<Side, Buffer>> = {};
  for (const [side, fix] of [["original", difference.original], ["translation", difference.translation]] as const) {
    const applied = fix === null ? undefined : applyFix(before, fix);
    if (applied !== undefined) after[side] = applied;
  }
  return { difference, path: difference.finding.path, before, after };
}

/** The fixes check from both sides' findings: each pair's fixes compared, and each non-equal one's results checked. */
async function fixesCheck(run: PackRun, found: readonly CorpusFindings[], failures: string[]): Promise<CheckReport> {
  const counts = new Map<string, FixCounts>();
  const files: FixFiles[] = [];
  for (const { corpus, original, translation } of found) {
    const withFix = pairFindings(original, translation).pairs.filter(([o, t]) => o.fix !== null || t.fix !== null);
    const sources = corpusSources(corpus, new Set(withFix.map(([o]) => o.path)));
    const compared = compareFixes(corpus.name, withFix, sources);
    addFixCounts(counts, compared.counts);
    files.push(...compared.differences.map(difference => fixFiles(difference, sources.get(difference.finding.path)!)));
  }
  if (files.length > 0) await verifyFixes(run, files, failures);
  const differences = files.map(f => f.difference);
  const observed: Record<string, Record<string, number>> = {};
  for (const d of differences) {
    const byKind = (observed[d.rule] ??= {});
    byKind[`${d.corpus} ${d.kind}`] = (byKind[`${d.corpus} ${d.kind}`] ?? 0) + 1;
  }
  const total = (kind: keyof FixCounts): number => [...counts.values()].reduce((n, c) => n + c[kind], 0);
  const table = {
    "rules with a fix": [...counts.values()].filter(c => c.equal + c.translationOnly + c.originalOnly + c.different > 0).length,
    "findings with a fix": total("equal") + total("translationOnly") + total("originalOnly") + total("different"),
    equal: total("equal"),
    "translation only": total("translationOnly"),
    "original only": total("originalOnly"),
    different: total("different"),
  };
  return { table, observed, detail: differences, failures: [...failures], problems: fixProblems(differences) };
}

// ---------------------------------------------------------------- options

/** What the options checks read of a JSON original: its clauses' `define.options`. */
interface OptionsDocument {
  clauses?: { define?: { options?: Record<string, OptionDeclaration> } }[];
}

/** A JSON document's option declarations: every `define.options`, a later clause's over an earlier's. */
function declaredOptions(document: OptionsDocument): Record<string, OptionDeclaration> {
  return Object.assign({}, ...(document.clauses ?? []).map(clause => clause.define?.options ?? {}));
}

/** What the engine reads of a rule's translation files: the options its rules read, and whether it reads any name. */
function readOptions(files: readonly string[]): { options: string[]; anyOption: boolean; error?: string } {
  const rows = JSON.parse(loadNativeBinding().CodeRuleDslRuntime.describeRr(JSON.stringify(files))) as ({ ok: true; options: string[]; anyOption: boolean } | { ok: false; error: string })[];
  const refused = rows.find(row => !row.ok);
  if (refused !== undefined && !refused.ok) return { options: [], anyOption: false, error: refused.error };
  const read = rows as { options: string[]; anyOption: boolean }[];
  return { options: [...new Set(read.flatMap(row => row.options))].sort(), anyOption: read.some(row => row.anyOption) };
}

/** The upstream rule each rule ports (conformance.json), and its tool's recommended options (gates.yaml), where the pack has them. */
function upstreamOptions(pack: string): Map<string, { tool: string; rule: string; options: unknown[] }> {
  const out = new Map<string, { tool: string; rule: string; options: unknown[] }>();
  if (!existsSync(join(ROOT, "packs", pack, "conformance.json"))) return out;
  const loaded = loadPack(join(ROOT, "packs", pack));
  const manifests = new Map<string, GatesManifest | undefined>();
  for (const rule of loaded.pack.rules) {
    const { tool } = rule.upstream;
    if (!manifests.has(tool)) {
      const path = join(ROOT, "packs", pack, "upstream", tool, "gates.yaml");
      manifests.set(tool, existsSync(path) ? parseGatesManifest(readFileSync(path, "utf8"), path) : undefined);
    }
    const options = manifests.get(tool)?.rules[rule.upstream.rule]?.recommended?.options ?? [];
    out.set(rule.id, { ...rule.upstream, options });
  }
  return out;
}

/** A rule's options to compare: its declarations, what its translation reads, and its configurations. */
interface OptionRule {
  id: string;
  declared: string[];
  unread: string[];
  configurations: Configuration[];
  /** The rule's own upstream fixtures (`<fixtures>/<tool>/<upstream rule>`), where the recording has them by rule. */
  fixtures?: string;
}

/** The pack's rules with options, each with what is compared of them. */
function optionRules(run: PackRun, fixturesDir: string | undefined, failures: string[]): OptionRule[] {
  const upstream = upstreamOptions(run.pack);
  return run.ids.flatMap(id => {
    const document = readJson<OptionsDocument>(originalPath(run.layout, id));
    const declarations = declaredOptions(document);
    const declared = Object.keys(declarations).sort();
    if (declared.length === 0) return [];
    const read = readOptions(run.translations.get(id) ?? []);
    if (read.error !== undefined) failures.push(`${id}: the engine refuses its translation: ${read.error}`);
    const up = upstream.get(id);
    const own = up === undefined || fixturesDir === undefined ? undefined : join(fixturesDir, up.tool, up.rule);
    return [{
      id,
      declared,
      unread: unreadOptions(declared, read.options, read.anyOption),
      configurations: [...configurations(declarations, document), ...upstreamConfigurations(up?.options ?? [], declarations)],
      ...(own !== undefined && existsSync(own) ? { fixtures: own } : {}),
    }];
  });
}

/** The corpora one batch of configurations runs on: the pack's examples and real code, and its rules' own fixtures (copied together under `dest`), else every fixture. */
function batchCorpora(corpora: readonly Corpus[], rules: readonly OptionRule[], dest: string): Corpus[] {
  const fixtures = corpora.find(c => c.name === "fixtures");
  const others = corpora.filter(c => c.name !== "fixtures");
  if (fixtures === undefined) return [...others];
  if (rules.some(rule => rule.fixtures === undefined)) return [...corpora];
  const root = fixtures.dirs[0]!.dir;
  rmSync(dest, { recursive: true, force: true });
  for (const rule of rules) cpSync(rule.fixtures!, join(dest, relative(root, rule.fixtures!)), { recursive: true });
  return [...others, { name: "fixtures", dirs: [{ dir: dest, prefix: "" }], files: 0 }];
}

/** By rule, then configuration label, then corpus: how the sides' findings differ. */
type OptionDifferences = Map<string, Map<string, Map<string, ConfigurationDifference>>>;

/** `difference` added to the rule's at `label` on `corpus`. */
function addOptionDifference(found: OptionDifferences, rule: string, label: string, corpus: string, difference: ConfigurationDifference): void {
  const byLabel = found.get(rule) ?? new Map<string, Map<string, ConfigurationDifference>>();
  const byCorpus = byLabel.get(label) ?? new Map<string, ConfigurationDifference>();
  const was = byCorpus.get(corpus) ?? { originalOnly: 0, translationOnly: 0, samples: [] };
  byCorpus.set(corpus, { originalOnly: was.originalOnly + difference.originalOnly, translationOnly: was.translationOnly + difference.translationOnly, samples: [...new Set([...was.samples, ...difference.samples])].slice(0, 5), ...(difference.refused === undefined ? {} : { refused: difference.refused }) });
  byLabel.set(label, byCorpus);
  found.set(rule, byLabel);
}

/** One batch's run of both sides on one directory of a corpus with the batch's options; each side's read, none for a side whose run failed. */
async function batchDirectory(run: PackRun, rulesDirs: Record<Side, string>, optionsFile: string, ids: ReadonlySet<string>, at: { dir: string; prefix: string }, where: string, failures: string[]): Promise<Partial<Record<Side, SideRead>>> {
  const sides: Partial<Record<Side, SideRead>> = {};
  for (const side of SIDES) {
    const output = await productRun(run, rulesDirs[side], at.dir, ["--options", optionsFile]);
    if ("error" in output) {
      failures.push(`${side}, ${where}: ${output.error}`);
      continue;
    }
    sides[side] = runFindings(output, ids, at.prefix);
    failures.push(...sides[side].failures.map(f => `${side}, ${where}: ${f}`));
  }
  return sides;
}

/**
 * How one rule's configuration differs on one corpus directory: the side that refuses it where the other takes it (both
 * refusing it is no difference), else the findings compared as sets; undefined when they agree.
 */
function ruleDifference(rule: string, original: SideRead, translation: SideRead): ConfigurationDifference | undefined {
  const o = original.refused.get(rule);
  const t = translation.refused.get(rule);
  if (o !== undefined && t !== undefined) return undefined;
  if (o !== undefined) return { originalOnly: 0, translationOnly: 0, samples: [`the original refuses it: ${o}`], refused: "original" };
  if (t !== undefined) return { originalOnly: 0, translationOnly: 0, samples: [`the translation refuses it: ${t}`], refused: "translation" };
  return compareConfiguration(original.findings.filter(f => f.rule === rule), translation.findings.filter(f => f.rule === rule));
}

/** One batch: each rule of `rules` at its `k`th configuration, both sides on each corpus; differences into `found`. */
async function runBatch(run: PackRun, rules: readonly OptionRule[], k: number, corpora: readonly Corpus[], found: OptionDifferences, failures: string[]): Promise<void> {
  const dir = join(run.work, "options", String(k));
  const optionsFile = join(dir, "options.json");
  mkdirSync(dir, { recursive: true });
  writeFileSync(optionsFile, JSON.stringify(Object.fromEntries(rules.map(rule => [rule.id, rule.configurations[k]!.values]))));
  const ids = rules.map(rule => rule.id);
  const rulesDirs = { original: writeRulesDir(run, "original", ids, join(dir, "original")), translation: writeRulesDir(run, "translation", ids, join(dir, "translation")) };
  for (const corpus of batchCorpora(corpora, rules, join(dir, FIXTURES_CORPUS))) {
    for (const at of corpus.dirs) {
      const sides = await batchDirectory(run, rulesDirs, optionsFile, new Set(ids), at, `configuration ${k + 1}, on ${corpus.name}`, failures);
      if (sides.original === undefined || sides.translation === undefined) continue;
      for (const rule of rules) {
        const difference = ruleDifference(rule.id, sides.original, sides.translation);
        // A refusal is the configuration's, on every corpus: it is listed once.
        const where = difference?.refused === undefined ? corpus.name : "every corpus";
        if (difference !== undefined) addOptionDifference(found, rule.id, rule.configurations[k]!.label, where, difference);
      }
    }
  }
}

/** What the record lists of a rule's options: the names its translation does not read, and each differing configuration's counts by corpus; undefined when nothing differs. */
function optionObservation(rule: OptionRule, found: OptionDifferences): unknown {
  const byLabel = found.get(rule.id);
  if (rule.unread.length === 0 && byLabel === undefined) return undefined;
  // The samples are for people (detail); the record lists the counts.
  const counts = byLabel === undefined ? undefined : Object.fromEntries([...byLabel].map(([label, byCorpus]) => [label, Object.fromEntries([...byCorpus].map(([corpus, d]) => [corpus, d.refused === undefined ? { originalOnly: d.originalOnly, translationOnly: d.translationOnly } : { refused: d.refused }]))]));
  return { ...(rule.unread.length > 0 ? { unread: rule.unread } : {}), ...(counts === undefined ? {} : { configurations: counts }) };
}

/** The options check: names, then every configuration both ways in batches (the `k`th of every rule together). */
async function optionsCheck(run: PackRun, corpora: readonly Corpus[], failures: string[]): Promise<CheckReport> {
  const fixtures = corpora.find(c => c.name === "fixtures")?.dirs[0]?.dir;
  const rules = optionRules(run, fixtures, failures);
  const found: OptionDifferences = new Map();
  const batches = Math.max(0, ...rules.map(rule => rule.configurations.length));
  for (let k = 0; k < batches; k += 1) await runBatch(run, rules.filter(rule => k < rule.configurations.length), k, corpora, found, failures);
  const observed = Object.fromEntries(rules.flatMap(rule => {
    const observation = optionObservation(rule, found);
    return observation === undefined ? [] : [[rule.id, observation] as const];
  }));
  const configurationsRun = rules.reduce((n, rule) => n + rule.configurations.length, 0);
  const differing = [...found.values()].reduce((n, byLabel) => n + byLabel.size, 0);
  const table = { "rules with options": rules.length, "options declared": rules.reduce((n, r) => n + r.declared.length, 0), "options not read": rules.reduce((n, r) => n + r.unread.length, 0), configurations: configurationsRun, "configurations equal": configurationsRun - differing, "configurations differing": differing };
  const detail = [...found].map(([rule, byLabel]) => ({ rule, configurations: Object.fromEntries([...byLabel].map(([label, byCorpus]) => [label, Object.fromEntries(byCorpus)])) }));
  return { table, observed, detail, failures: [...failures], problems: [] };
}

// ---------------------------------------------------------------- the two catalogs

/** pack.json's rules, as the synthesized packs rewrite them. */
interface PackJsonRule {
  id: string;
  document: string;
  parts?: string[];
  [key: string]: unknown;
}

/**
 * The pack as a directory the catalog reads (`readRuleCatalog`), its rules `side`'s: the originals (`rules/<id>.json`)
 * or the translations (`rules/<id>.rerail` with its parts, and the tables they include). Everything else of pack.json is
 * the pack's own.
 */
function synthesizedPack(run: PackRun, side: Side): string {
  const dest = join(run.work, "catalog", side, run.pack);
  rmSync(dest, { recursive: true, force: true });
  writeRulesDir(run, side, run.ids, join(dest, "rules"));
  if (existsSync(join(ROOT, "packs", run.pack, "package.json"))) cpSync(join(ROOT, "packs", run.pack, "package.json"), join(dest, "package.json"));
  const packJson = readJson<{ rules: PackJsonRule[] }>(join(ROOT, "packs", run.pack, "pack.json"));
  const ids = new Set(run.ids);
  const rules = packJson.rules.filter(rule => ids.has(rule.id)).map(rule => {
    const { parts: _parts, ...rest } = rule;
    if (side === "original") return { ...rest, document: `rules/${rule.id}.json` };
    const [first, ...parts] = (run.translations.get(rule.id) ?? []).map(file => `rules/${relative(run.layout.translations, file).split(sep).join("/")}`);
    return { ...rest, document: first, ...(parts.length === 0 ? {} : { parts }) };
  });
  writeFileSync(join(dest, "pack.json"), `${JSON.stringify({ ...packJson, rules }, null, 2)}\n`);
  return dest;
}

/** Both sides' catalogs of the pack; a pack the catalog skips is a failure. */
function catalogs(run: PackRun, failures: string[]): Partial<Record<Side, RuleCatalog>> {
  const out: Partial<Record<Side, RuleCatalog>> = {};
  for (const side of SIDES) {
    const catalog = readRuleCatalog([synthesizedPack(run, side)]);
    if (catalog.skipped.length > 0) failures.push(`the ${side}s' catalog skips the pack: ${catalog.skipped.map(s => s.reason).join("; ")}`);
    else out[side] = catalog;
  }
  return out;
}

/** A rule's metadata as a catalog read it, or undefined when it holds no such code rule. */
function metadataOf(catalog: RuleCatalog, id: string): RuleMetadata | undefined {
  const document = catalog.documents.get(id);
  if (document?.kind === "rerail") return { mode: document.rule.mode, description: document.rule.description, codes: document.rule.codes };
  if (document?.kind !== "code") return undefined;
  const codes = document.rule.clauses.flatMap(clause => (clause.violation === undefined ? [] : [clause.violation.code]));
  return { mode: document.rule.mode, description: document.rule.description ?? null, codes };
}

/** The metadata check: each rule's mode, description and codes, both catalogs. */
function metadataCheck(run: PackRun, both: Partial<Record<Side, RuleCatalog>>, failures: readonly string[]): CheckReport {
  const observed: Record<string, unknown> = {};
  const missing: string[] = [];
  for (const id of run.ids) {
    const o = both.original === undefined ? undefined : metadataOf(both.original, id);
    const t = both.translation === undefined ? undefined : metadataOf(both.translation, id);
    if (o === undefined || t === undefined) {
      missing.push(`${id}: not a code rule of the ${o === undefined ? "originals'" : "translations'"} catalog`);
      continue;
    }
    const differs = metadataDifferences(o, t);
    if (Object.keys(differs).length > 0) observed[id] = differs;
  }
  const byField = (field: string): number => Object.values(observed).filter(d => field in (d as object)).length;
  return { table: { rules: run.ids.length, equal: run.ids.length - Object.keys(observed).length - missing.length, "mode differs": byField("mode"), "description differs": byField("description"), "codes differ": byField("codes") }, observed, detail: [], failures: [...failures, ...missing], problems: [] };
}

/** The suppression check: each port's names per linter, both catalogs (lint-config `portsOf`). */
function suppressionCheck(run: PackRun, both: Partial<Record<Side, RuleCatalog>>, failures: readonly string[]): CheckReport {
  if (both.original === undefined || both.translation === undefined) return { table: {}, observed: {}, detail: [], failures: [...failures], problems: [] };
  const original = new Map(portsOf(both.original, [run.pack]).map(port => [port.ruleId, port]));
  const translation = new Map(portsOf(both.translation, [run.pack]).map(port => [port.ruleId, port]));
  const observed: Record<string, unknown> = {};
  const missing = run.ids.filter(id => original.has(id) !== translation.has(id)).map(id => `${id}: a port on one side only`);
  for (const [id, port] of original) {
    const other = translation.get(id);
    if (other === undefined) continue;
    const differs = suppressionDifferences(port.suppress, other.suppress);
    if (Object.keys(differs).length > 0) observed[id] = differs;
  }
  const named = [...original.values()].filter(port => Object.values(port.suppress).some(names => names.length > 0)).length;
  return { table: { ports: original.size, "naming a linter": named, equal: original.size - Object.keys(observed).length, differing: Object.keys(observed).length }, observed, detail: [], failures: [...failures, ...missing], problems: [] };
}

// ---------------------------------------------------------------- lint configs

/** A JSON original's option values for a linter's config: each option at its first value other than its default (`optionValues`). */
function nonDefaultOptions(run: PackRun, id: string): Record<string, unknown> {
  const document = readJson<OptionsDocument>(originalPath(run.layout, id));
  return Object.fromEntries(Object.entries(declaredOptions(document)).flatMap(([name, declaration]) => {
    const value = optionValues(name, declaration, optionCases(document, name)).find(v => JSON.stringify(v) !== JSON.stringify(declaration.default));
    return value === undefined ? [] : [[name, value] as const];
  }));
}

/**
 * Option values as ESLint's options for a rule, the inverse of set-up's mapping (eslint-config.ts `eslintOptionsConfig`):
 * `option` and `option2` positional, then one object of the other names, `outer.inner` nested.
 */
function eslintOptions(values: Readonly<Record<string, unknown>>): unknown[] {
  const object: Record<string, Record<string, unknown> | unknown> = {};
  for (const [name, value] of Object.entries(values)) {
    if (name === "option" || name === "option2") continue;
    const dot = name.indexOf(".");
    if (dot < 0) object[name] = value;
    else object[name.slice(0, dot)] = { ...(object[name.slice(0, dot)] as Record<string, unknown> | undefined), [name.slice(dot + 1)]: value };
  }
  const head = "option2" in values ? [values.option ?? null, values.option2] : "option" in values ? [values.option] : [];
  return Object.keys(object).length === 0 ? head : [...head, object];
}

/** A linter's config file: its names (each with the rule it is a name of) on, with the rule's `options` where the linter takes ESLint's, or off. */
type ConfigWriter = (names: readonly (readonly [string, string])[], on: boolean, options: (rule: string) => unknown[]) => [file: string, text: string];

/** ESLint's rule entries, an oxlint config's too: each name on at `error` with the rule's options, or off. */
const eslintRules = (names: readonly (readonly [string, string])[], on: boolean, options: (rule: string) => unknown[]): Record<string, unknown> =>
  Object.fromEntries(names.map(([name, rule]) => [name, on ? ["error", ...options(rule)] : "off"]));

/** Biome's rules, `lint/<group>/<rule>` each in its group. */
function biomeRules(names: readonly (readonly [string, string])[], on: boolean): Record<string, Record<string, string>> {
  const groups: Record<string, Record<string, string>> = {};
  for (const [name] of names) {
    const [, group, rule] = name.split("/");
    if (group !== undefined && rule !== undefined) (groups[group] ??= {})[rule] = on ? "error" : "off";
  }
  return groups;
}

/** The config file each suppress kind's linter reads at a repository root, as each kind's names go in it. */
const CONFIG_WRITERS: Readonly<Record<string, ConfigWriter>> = {
  eslint: (names, on, options) => [".eslintrc.json", JSON.stringify({ root: true, rules: eslintRules(names, on, options) }, null, 2)],
  oxlint: (names, on, options) => [".oxlintrc.json", JSON.stringify({ rules: eslintRules(names, on, options) }, null, 2)],
  noqa: (names, on) => ["ruff.toml", `[lint]\n${on ? "select" : "ignore"} = [${names.map(([name]) => JSON.stringify(name)).join(", ")}]\n`],
  nosec: (names, on) => [".bandit", `[bandit]\n${on ? "tests" : "skips"} = ${names.map(([name]) => name).join(",")}\n`],
  sqlfluff: (names, on) => [".sqlfluff", `[sqlfluff]\n${on ? "rules" : "exclude_rules"} = ${names.map(([name]) => name).join(",")}\n`],
  clippy: (names, on) => ["Cargo.toml", `[package]\nname = "parity"\nversion = "0.1.0"\nedition = "2021"\n\n[lints.clippy]\n${names.map(([name]) => `${name.replace(/^clippy::/u, "")} = "${on ? "deny" : "allow"}"`).join("\n")}\n`],
  phpcs: (names, on) => ["phpcs.xml", `<?xml version="1.0"?>\n<ruleset name="parity">\n${names.map(([name]) => (on ? `  <rule ref="${name}"/>` : `  <rule ref="${name}"><severity>0</severity></rule>`)).join("\n")}\n</ruleset>\n`],
  psalm: (names, on) => ["psalm.xml", `<?xml version="1.0"?>\n<psalm errorLevel="1">\n  <issueHandlers>\n${names.map(([name]) => `    <${name} errorLevel="${on ? "error" : "suppress"}"/>`).join("\n")}\n  </issueHandlers>\n</psalm>\n`],
  phpstan: (names, on) => ["phpstan.neon", on ? "parameters:\n  level: max\n" : `parameters:\n  level: max\n  ignoreErrors:\n${names.map(([name]) => `    - identifier: ${name}`).join("\n")}\n`],
  biome: (names, on) => ["biome.json", JSON.stringify({ linter: { enabled: true, rules: biomeRules(names, on) } }, null, 2)],
};

/** Each linter's config file naming every name of `names` (by suppress kind, each with the rule it is a name of), on or off. */
function lintConfigFiles(names: ReadonlyMap<string, ReadonlyMap<string, string>>, on: boolean, options: (rule: string) => unknown[]): Record<string, string> {
  return Object.fromEntries([...names].flatMap(([kind, byName]) => {
    const writer = CONFIG_WRITERS[kind];
    return byName.size === 0 || writer === undefined ? [] : [writer([...byName], on, options)];
  }));
}

/** Each suppress kind's names the pack's ports honour (`portsOf`), each with the first rule that names it. */
function portNames(catalog: RuleCatalog, pack: string): Map<string, Map<string, string>> {
  const names = new Map<string, Map<string, string>>();
  for (const port of portsOf(catalog, [pack])) {
    for (const [kind, list] of Object.entries(port.suppress)) {
      const byName = names.get(kind) ?? new Map<string, string>();
      for (const name of list) if (!byName.has(name)) byName.set(name, port.ruleId);
      names.set(kind, byName);
    }
  }
  return names;
}

/** One repository's lint configs (every name on with options, or off) written under `root` and read with each side's catalog: each side's settings. */
function readLintConfigs(run: PackRun, both: Record<Side, RuleCatalog>, names: ReadonlyMap<string, ReadonlyMap<string, string>>, on: boolean): Record<Side, LintSetting[]> {
  const root = join(run.work, "lint-config", on ? "on" : "off");
  rmSync(root, { recursive: true, force: true });
  mkdirSync(root, { recursive: true });
  for (const [file, text] of Object.entries(lintConfigFiles(names, on, rule => eslintOptions(nonDefaultOptions(run, rule))))) writeFileSync(join(root, file), text);
  return { original: [...readRepositoryLintConfig(root, both.original, [run.pack]).settings], translation: [...readRepositoryLintConfig(root, both.translation, [run.pack]).settings] };
}

/** The lint config check: two repositories' configs (every ported name on with options, then off) read with both catalogs. */
function lintConfigCheck(run: PackRun, both: Partial<Record<Side, RuleCatalog>>, failures: readonly string[]): CheckReport {
  if (both.original === undefined || both.translation === undefined) return { table: {}, observed: {}, detail: [], failures: [...failures], problems: [] };
  const catalogs = { original: both.original, translation: both.translation };
  const names = portNames(both.original, run.pack);
  const observed: Record<string, Record<string, unknown>> = {};
  const table: Record<string, number> = {};
  for (const [state, on] of [["on", true], ["off", false]] as const) {
    const read = readLintConfigs(run, catalogs, names, on);
    for (const [rule, d] of Object.entries(lintConfigDifferences(read.original, read.translation))) (observed[rule] ??= {})[state] = d;
    table[`settings (${state})`] = read.original.length;
    table[`explicit (${state})`] = read.original.filter(s => s.explicit).length;
    table[`with options (${state})`] = read.original.filter(s => s.config !== null).length;
  }
  table["rules differing"] = Object.keys(observed).length;
  return { table, observed, detail: [], failures: [...failures], problems: [] };
}

// ---------------------------------------------------------------- conformance

/** The pack scored by the conformance suite with each side's documents, every row with its cases. */
async function conformanceReports(run: PackRun): Promise<Record<Side, T4Report>> {
  const directory = join(ROOT, "packs", run.pack);
  const loaded = loadPack(directory);
  const documents: Record<Side, Record<string, string[]>> = { original: {}, translation: {} };
  for (const rule of loaded.pack.rules) {
    if (!run.ids.includes(rule.id)) continue;
    documents.original[rule.id] = [originalPath(run.layout, rule.id)];
    documents.translation[rule.id] = run.translations.get(rule.id) ?? [];
  }
  const pool = new WorkerPool();
  try {
    const out: Partial<Record<Side, T4Report>> = {};
    for (const side of SIDES) {
      const options: PlanOptions = { fixtures: true, samples: true, date: new Date().toISOString().slice(0, 10), documents: documents[side], cases: true };
      const results = join(run.work, "conformance", side);
      rmSync(results, { recursive: true, force: true });
      await evaluateShard(pool, [directory], options, { index: 1, count: 1 }, results);
      out[side] = await pool.report(directory, options, results);
      writeFileSync(join(run.o.out, `${run.pack}.conformance.${side}.json`), `${JSON.stringify(out[side])}\n`);
    }
    return out as Record<Side, T4Report>;
  } finally {
    pool.close();
  }
}

/** The conformance check: each rule's cases, fixtures and samples, the originals' against the translations'. */
async function conformanceCheck(run: PackRun): Promise<CheckReport> {
  if (!existsSync(join(ROOT, "packs", run.pack, "conformance.json"))) return { table: { rules: 0 }, observed: {}, detail: ["the pack has no conformance.json: no upstream cases"], failures: [], problems: [] };
  const reports = await conformanceReports(run);
  const rowsOf = (report: T4Report) => new Map(report.rules.map(row => [`${row.rule}\u0000${row.source}`, row]));
  const o = rowsOf(reports.original);
  const t = rowsOf(reports.translation);
  const observed: Record<string, Record<string, string[]>> = {};
  const table = { rules: new Set([...o.values()].map(row => row.rule)).size, cases: 0, "original passes": 0, "translation passes": 0, "original passes, translation fails": 0, "translation passes, original fails": 0 };
  for (const key of new Set([...o.keys(), ...t.keys()])) {
    const [rule, source] = key.split("\u0000") as [string, string];
    const compared = compareCases(o.get(key)?.cases, t.get(key)?.cases);
    table.cases += compared.scored;
    table["original passes"] += compared.originalPasses;
    table["translation passes"] += compared.translationPasses;
    table["original passes, translation fails"] += compared.lost.length;
    table["translation passes, original fails"] += compared.gained.length;
    if (compared.lost.length > 0) (observed[rule] ??= {})[source] = compared.lost;
  }
  const tp = (report: T4Report): number => report.rules.reduce((n, row) => n + row.tp, 0);
  Object.assign(table, { "original TP": tp(reports.original), "translation TP": tp(reports.translation) });
  const errors = (side: Side): string[] => reports[side].errors.map(e => `${side}: ${e}`);
  return { table, observed, detail: [{ originalErrors: reports.original.errors, translationErrors: reports.translation.errors }], failures: [], problems: [...errors("translation").filter(e => !reports.original.errors.includes(e.slice("translation: ".length)))] };
}

// ---------------------------------------------------------------- a pack

/** The pack's parity record, or an empty one where it has none; one that is not a record refuses the run. */
function readRecord(pack: string): { record: ParityRecord; path: string } {
  const path = join(ROOT, "docs", "rule-syntax", "packs", pack, "parity.json");
  if (!existsSync(path)) return { record: emptyRecord(pack), path };
  try {
    return { record: parseRecord(readFileSync(path, "utf8"), pack), path };
  } catch (error) {
    if (error instanceof ParityRecordError) refuse(error.message);
    throw error;
  }
}

/** Each check that runs on the findings with no option set (messages, fixes), from one pair of runs over the corpora. */
async function findingsChecks(run: PackRun, corpora: readonly Corpus[], rulesDirs: Record<Side, string>): Promise<Partial<Record<Check, CheckReport>>> {
  const failures: string[] = [];
  const found = await runCorpora(run, corpora, rulesDirs, failures);
  const out: Partial<Record<Check, CheckReport>> = {};
  if (run.o.checks.includes("messages")) out.messages = messagesCheck(found, failures);
  if (run.o.checks.includes("fixes")) out.fixes = await fixesCheck(run, found, [...failures]);
  return out;
}

/** The checks that read the two catalogs (metadata, suppression, lintConfig). */
function catalogChecks(run: PackRun): Partial<Record<Check, CheckReport>> {
  const failures: string[] = [];
  const both = catalogs(run, failures);
  const out: Partial<Record<Check, CheckReport>> = {};
  if (run.o.checks.includes("metadata")) out.metadata = metadataCheck(run, both, failures);
  if (run.o.checks.includes("suppression")) out.suppression = suppressionCheck(run, both, failures);
  if (run.o.checks.includes("lintConfig")) out.lintConfig = lintConfigCheck(run, both, failures);
  return out;
}

/** Of `ids`, the tool-call rules (`sample.boundary: "tool-call"`), each with its `sample.source`: their examples are calls, not files. */
function toolCallRules(layout: PackLayout, ids: readonly string[]): Map<string, string> {
  return new Map(ids.flatMap(id => {
    const sample = readJson<{ sample?: { source?: string; boundary?: string } }>(originalPath(layout, id)).sample;
    return sample?.boundary === "tool-call" ? [[id, sample.source ?? ""] as const] : [];
  }));
}

/** Every check --checks names, run on the pack; `notes` gets why a corpus the pack has none of is not compared. */
async function runChecks(run: PackRun, notes: string[]): Promise<Partial<Record<Check, CheckReport>>> {
  const checks: Partial<Record<Check, CheckReport>> = {};
  const wants = (...names: Check[]): boolean => names.some(name => run.o.checks.includes(name));
  if (wants("conformance")) checks.conformance = await conformanceCheck(run);
  const needsCorpora = wants("messages", "fixes", "options");
  const { corpora, incomplete } = needsCorpora ? packCorpora(run.pack, run.o.corpora, run.work, notes, run.calls) : { corpora: [], incomplete: {} };
  const notCompared = Object.entries(incomplete).map(([corpus, why]) => `not compared on ${corpus}: ${why}`);
  if (wants("messages", "fixes")) {
    const rulesDirs = { original: writeRulesDir(run, "original", run.ids, join(run.work, "rules", "original")), translation: writeRulesDir(run, "translation", run.ids, join(run.work, "rules", "translation")) };
    Object.assign(checks, await findingsChecks(run, corpora, rulesDirs));
  }
  if (wants("options")) checks.options = await optionsCheck(run, corpora, []);
  for (const check of ["messages", "fixes", "options"] as const) checks[check]?.failures.push(...notCompared);
  Object.assign(checks, wants("metadata", "suppression", "lintConfig") ? catalogChecks(run) : {});
  return checks;
}

/** One pack: its rules compared both ways by each check, each gated by its parity record; its report written to --out. */
async function checkPack(pack: string, o: Options): Promise<ParityReport> {
  const layout = packLayout(ROOT, pack);
  const translations = translationFiles(layout);
  const untranslated: string[] = [];
  const translated = originalIds(layout).filter(id => {
    if (!translations.has(id)) untranslated.push(`not compared: ${id}: no translation`);
    return translations.has(id);
  });
  const calls = toolCallRules(layout, translated);
  const ids = translated.filter(id => !calls.has(id));
  const notes = [...calls.keys()].map(id => `${id}: a tool-call rule, compared on its calls by the translation suite (translations.ts)`);
  const work = join(o.out, "work", pack);
  rmSync(work, { recursive: true, force: true });
  mkdirSync(work, { recursive: true });
  const run: PackRun = { pack, layout, ids, calls, work, o, translations };
  const checks = await runChecks(run, notes);
  let { record, path } = readRecord(pack);
  const ran = new Set(ids);
  for (const check of CHECKS) {
    const c = checks[check];
    if (c === undefined) continue;
    const observed = new Map(Object.entries(c.observed));
    if (o.record) record = recordObservations(record, check, observed, ran);
    c.problems.push(...gateCheck(check, observed, record, ran), ...c.failures, ...untranslated);
  }
  if (o.record) writeFileSync(path, renderRecord(record));
  const report: ParityReport = { pack, checks, notes, failed: Object.values(checks).some(c => c.problems.length > 0) };
  writeFileSync(join(o.out, `${pack}.parity.json`), `${JSON.stringify(report, null, 1)}\n`);
  writeFileSync(join(o.out, `${pack}.parity.md`), renderMarkdown(report));
  rmSync(work, { recursive: true, force: true });
  return report;
}

// ---------------------------------------------------------------- the command

const ARGUMENTS = {
  options: {
    pack: { type: "string" },
    packs: { type: "string" },
    all: { type: "boolean", default: false },
    checks: { type: "string" },
    corpora: { type: "string" },
    out: { type: "string" },
    timeout: { type: "string" },
    record: { type: "boolean", default: false },
  },
} as const;

/** The packs the command line names, each refused unless it has originals and translations to compare. */
function chosenPacks(values: { pack?: string; packs?: string; all?: boolean }): string[] {
  const available = parityPacks(ROOT);
  const chosen = [values.pack !== undefined, values.packs !== undefined, values.all === true].filter(Boolean).length;
  if (chosen !== 1) refuse("name the packs: --pack <pack>, --packs a,b or --all");
  const packs = values.all === true ? available : (values.pack ?? values.packs!).split(",").map(p => p.trim());
  const unknown = packs.find(p => !available.includes(p));
  if (unknown !== undefined) refuse(`${unknown} has no originals and translations to compare (those that do: ${available.join(", ")})`);
  return packs;
}

/** The checks --checks names, each refused unless it is one; every check without it. */
function chosenChecks(text: string | undefined): Check[] {
  if (text === undefined) return [...CHECKS];
  const named = text.split(",").map(c => c.trim());
  const unknown = named.find(c => !(CHECKS as readonly string[]).includes(c));
  if (unknown !== undefined) refuse(`no check ${unknown} (the checks: ${CHECKS.join(", ")})`);
  return named as Check[];
}

async function main(): Promise<number> {
  const { values } = parseArgs(ARGUMENTS);
  const timeoutS = Number(values.timeout ?? "3600");
  if (!Number.isInteger(timeoutS) || timeoutS < 1) refuse("--timeout takes whole seconds above 0");
  process.env.RERAIL_RR_DESCRIBE_DEADLINE_MS ??= String(timeoutS * 1000);
  const out = resolve(values.out ?? join(ROOT, ".rerail", "parity", "out"));
  mkdirSync(out, { recursive: true });
  const o: Options = { corpora: resolve(values.corpora ?? join(ROOT, ".rerail", "translations", "corpora")), out, checks: chosenChecks(values.checks), record: values.record, timeoutS };
  let failed = false;
  for (const pack of chosenPacks(values)) {
    const started = performance.now();
    const report = await checkPack(pack, o);
    failed ||= report.failed;
    const problems = Object.values(report.checks).reduce((n, c) => n + c.problems.length, 0);
    console.log(`parity: ${pack} ${report.failed ? `FAILS (${problems} problem(s))` : "passes"} in ${Math.round((performance.now() - started) / 1000)} s; ${join(out, `${pack}.parity.md`)}`);
  }
  return failed ? 1 : 0;
}

try {
  process.exitCode = await main();
} catch (error) {
  if (!(error instanceof Refusal)) throw error;
  console.error(`parity: ${error.message}`);
  process.exitCode = 2;
}
