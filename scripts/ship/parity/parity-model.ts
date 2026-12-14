// The parity checks' decisions (scripts/ship/parity/parity.ts runs the engines): for a pack whose `.rerail` translations ship
// in place of its JSON originals, each rule compared on what the translation suite (translations.ts) does not compare.
// Findings both sides report are paired, then their messages and their fixes compared; a rule's options are compared by
// name and, configured, by findings; its metadata, its suppression comments and set-up's reading of a repository's lint
// config compared from the two catalogs; its upstream conformance cases compared. Every difference a check finds must
// be listed in the pack's parity record (docs/rule-syntax/packs/<pack>/parity.json) as right on the translation's side,
// with the run's observation it explains. Nothing here runs an engine or touches the file system.

/** The parity record's format: parity.json's `format`. */
export const PARITY_FORMAT = "rerail.translation-parity/v1";

/** What --record gives an entry nobody has explained yet. */
export const NOT_EXPLAINED = "recorded by the parity check, not yet explained";

/** The checks, in the order they run and report. */
export const CHECKS = ["conformance", "fixes", "options", "messages", "metadata", "suppression", "lintConfig"] as const;
export type Check = (typeof CHECKS)[number];

// ---------------------------------------------------------------- findings

/** A fix as a finding carries it: `text` replaces the bytes from `startByte` to `endByte` of the finding's file. */
export interface Fix {
  startByte: number;
  endByte: number;
  text: string;
}

/** A finding with its message and fix (product-run.ts --details). */
export interface DetailedFinding {
  rule: string;
  path: string;
  line: number;
  code: string;
  /** 1-based bytes into the line; 0 for none. */
  column: number;
  message: string | null;
  fix: Fix | null;
}

/** A product-run.ts --details row as a finding. */
export function detailedFinding(row: readonly unknown[]): DetailedFinding {
  const [rule, path, line, code, column, message, fix] = row as [string, string, number, string, number, string | null | undefined, Fix | null | undefined];
  return { rule, path, line, code, column, message: message ?? null, fix: fix ?? null };
}

/** A finding's place: rule, path, line, code and column. */
export const placeKey = (f: Pick<DetailedFinding, "rule" | "path" | "line" | "code" | "column">): string => `${f.rule}\u0000${f.path}\u0000${f.line}\u0000${f.code}\u0000${f.column}`;

/** A place as people read it: `path:line:column code`. */
export const shownPlace = (f: Pick<DetailedFinding, "path" | "line" | "code" | "column">): string => `${f.path}:${f.line}:${f.column} ${f.code}`;

/** A finding's message and fix as one text, to pair alike findings first. */
const detailKey = (f: DetailedFinding): string => JSON.stringify([f.message, f.fix]);

/** Findings both sides report at one place, paired: alike ones first, then the rest in order. */
export interface Pairing {
  pairs: [DetailedFinding, DetailedFinding][];
  /** Places only one side reports (the translation suite's comparison, translations.ts): not compared here. */
  originalOnly: number;
  translationOnly: number;
}

/** `findings` grouped by place. */
function byPlace(findings: readonly DetailedFinding[]): Map<string, DetailedFinding[]> {
  const out = new Map<string, DetailedFinding[]>();
  for (const f of findings) out.set(placeKey(f), [...(out.get(placeKey(f)) ?? []), f]);
  return out;
}

/** Two sides' findings at one place paired: those alike in message and fix first, then the others in the order given. */
function pairPlace(original: readonly DetailedFinding[], translation: readonly DetailedFinding[]): { pairs: [DetailedFinding, DetailedFinding][]; left: number; right: number } {
  const rest = [...translation];
  const pairs: [DetailedFinding, DetailedFinding][] = [];
  const unpaired: DetailedFinding[] = [];
  for (const o of original) {
    const at = rest.findIndex((t) => detailKey(t) === detailKey(o));
    if (at < 0) unpaired.push(o);
    else pairs.push([o, rest.splice(at, 1)[0]!]);
  }
  const n = Math.min(unpaired.length, rest.length);
  for (let i = 0; i < n; i += 1) pairs.push([unpaired[i]!, rest[i]!]);
  return { pairs, left: unpaired.length - n, right: rest.length - n };
}

/** The two sides' findings paired place by place. */
export function pairFindings(original: readonly DetailedFinding[], translation: readonly DetailedFinding[]): Pairing {
  const o = byPlace(original);
  const t = byPlace(translation);
  const out: Pairing = { pairs: [], originalOnly: 0, translationOnly: 0 };
  for (const [place, found] of o) {
    const paired = pairPlace(found, t.get(place) ?? []);
    out.pairs.push(...paired.pairs);
    out.originalOnly += paired.left;
    out.translationOnly += paired.right;
  }
  for (const [place, found] of t) if (!o.has(place)) out.translationOnly += found.length;
  return out;
}

// ---------------------------------------------------------------- messages

/** A paired finding whose messages differ. */
export interface MessageDifference {
  rule: string;
  place: string;
  original: string | null;
  translation: string | null;
}

/** The pairs whose rendered messages differ. */
export function messageDifferences(pairs: readonly [DetailedFinding, DetailedFinding][]): MessageDifference[] {
  return pairs.filter(([o, t]) => o.message !== t.message).map(([o, t]) => ({ rule: o.rule, place: shownPlace(o), original: o.message, translation: t.message }));
}

// ---------------------------------------------------------------- fixes

/** How a pair's fixes compare: both none, the same text after each is applied, one side's alone, or different. */
export type FixClass = "none" | "equal" | "translationOnly" | "originalOnly" | "different";

/** `source` with `fix` applied (byte offsets); undefined when the fix's span is not within the file. */
export function applyFix(source: Buffer, fix: Fix): Buffer | undefined {
  if (fix.startByte < 0 || fix.endByte < fix.startByte || fix.endByte > source.length) return undefined;
  return Buffer.concat([source.subarray(0, fix.startByte), Buffer.from(fix.text, "utf8"), source.subarray(fix.endByte)]);
}

/** How the pair's fixes compare on `source`, the file they are in: two fixes are equal when they make the same file. */
export function classifyFix(source: Buffer, original: Fix | null, translation: Fix | null): FixClass {
  if (original === null) return translation === null ? "none" : "translationOnly";
  if (translation === null) return "originalOnly";
  const o = applyFix(source, original);
  const t = applyFix(source, translation);
  return o !== undefined && t !== undefined && o.equals(t) ? "equal" : "different";
}

/** A non-equal fix of a pair, with what was found of each side's result (parity.ts `verifyFixes`). */
export interface FixDifference {
  rule: string;
  /** The corpus and the finding's place, as people read it. */
  corpus: string;
  place: string;
  /** The original's finding the fixes are of. */
  finding: Pick<DetailedFinding, "rule" | "path" | "line" | "code" | "column">;
  kind: Exclude<FixClass, "none" | "equal">;
  original: Fix | null;
  translation: Fix | null;
  /** Each side's result where it has a fix: whether it parses (no new syntax error), and whether the rule no longer reports the finding there. */
  checked?: { original?: FixResult; translation?: FixResult };
}

/** What one side's fix makes of its file. */
export interface FixResult {
  /** The fixed file reads without a syntax error the file did not have before. */
  parses: boolean;
  /** The side's own rule, run on the fixed file, no longer reports the finding's place. */
  findingGone: boolean;
}

/** Counts of each fix class, by rule. */
export type FixCounts = Record<FixClass, number>;

export const emptyFixCounts = (): FixCounts => ({ none: 0, equal: 0, translationOnly: 0, originalOnly: 0, different: 0 });

/** Every pair's fix compared on its file (`sources`, by path; a pair in a file not given is skipped): counts by rule, and the non-equal ones. */
export function compareFixes(corpus: string, pairs: readonly [DetailedFinding, DetailedFinding][], sources: ReadonlyMap<string, Buffer>): { counts: Map<string, FixCounts>; differences: FixDifference[] } {
  const counts = new Map<string, FixCounts>();
  const differences: FixDifference[] = [];
  for (const [o, t] of pairs) {
    const source = sources.get(o.path);
    if (source === undefined) continue;
    const kind = classifyFix(source, o.fix, t.fix);
    const rule = counts.get(o.rule) ?? emptyFixCounts();
    rule[kind] += 1;
    counts.set(o.rule, rule);
    if (kind !== "none" && kind !== "equal") differences.push({ rule: o.rule, corpus, place: shownPlace(o), finding: { rule: o.rule, path: o.path, line: o.line, code: o.code, column: o.column }, kind, original: o.fix, translation: t.fix });
  }
  return { counts, differences };
}

/** Why a listed fix difference is still a problem: a translation's result that does not parse or does not remove its finding. */
export function fixProblems(differences: readonly FixDifference[]): string[] {
  return differences.flatMap((d) => {
    const t = d.checked?.translation;
    if (d.translation === null || t === undefined) return [];
    const why = [...(t.parses ? [] : ["does not parse"]), ...(t.findingGone ? [] : ["leaves the finding"])];
    return why.length === 0 ? [] : [`${d.rule}: the translation's fix at ${d.corpus} ${d.place} ${why.join(" and ")}`];
  });
}

// ---------------------------------------------------------------- options

/** An option a JSON original declares (`define.options`). */
export interface OptionDeclaration {
  type: string;
  items?: string;
  enum?: readonly unknown[];
  nullable?: boolean;
  default?: unknown;
}

/** One configuration a rule is run with: option values by name, and how people read it. */
export interface Configuration {
  label: string;
  values: Record<string, unknown>;
}

/** Each value a `$option` reference to `name` chooses by (`cases`' keys), anywhere in `document`. */
export function optionCases(document: unknown, name: string): string[] {
  const found = new Set<string>();
  const visit = (value: unknown): void => {
    if (Array.isArray(value)) value.forEach(visit);
    else if (typeof value === "object" && value !== null) {
      const object = value as Record<string, unknown>;
      if (object.$option === name && typeof object.cases === "object" && object.cases !== null) for (const key of Object.keys(object.cases)) found.add(key);
      Object.values(object).forEach(visit);
    }
  };
  visit(document);
  return [...found].sort();
}

/** A list option's values beside its default: none, and a few names that test code often holds. */
const LIST_VALUES: readonly unknown[][] = [[], ["foo", "log", "warn", "error"]];

/** An integer option's values beside its default: each side of it, and the small boundaries. */
function integerValues(fallback: unknown): unknown[] {
  const d = typeof fallback === "number" ? fallback : undefined;
  return [0, 1, 2, ...(d === undefined ? [] : [d - 1, d + 1])].filter((n) => n >= 0);
}

/** A text option's values: those `$option` references choose by, a pattern when its name says it is one, else none. */
function textValues(name: string, cases: readonly string[]): unknown[] {
  if (cases.length > 0) return [...cases];
  return /pattern|rgx|regex/iu.test(name) ? ["^foo", "^_"] : [];
}

/** The values option `name` is run with beside leaving it unset: its default set explicitly, then values its type and document give, each once and none equal to the default. */
export function optionValues(name: string, declaration: OptionDeclaration, cases: readonly string[]): unknown[] {
  const byType: Record<string, () => unknown[]> = {
    boolean: () => [true, false],
    integer: () => integerValues(declaration.default),
    number: () => integerValues(declaration.default),
    string: () => textValues(name, cases),
    array: () => [...LIST_VALUES, ...(Array.isArray(declaration.default) && declaration.default.length > 0 ? [declaration.default.slice(1)] : [])],
  };
  const candidates = declaration.enum !== undefined ? [...declaration.enum] : (byType[declaration.type]?.() ?? []);
  const seen = new Set<string>();
  const values = [...(declaration.default === undefined || declaration.default === null ? [] : [declaration.default]), ...candidates];
  return values.filter((value) => {
    const key = JSON.stringify(value);
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}

/** Each configuration a rule is run with: every option alone at each of its values (`optionValues`). */
export function configurations(declarations: Readonly<Record<string, OptionDeclaration>>, document: unknown): Configuration[] {
  return Object.entries(declarations).flatMap(([name, declaration]) =>
    optionValues(name, declaration, optionCases(document, name)).map((value) => ({ label: `${name}=${JSON.stringify(value)}`, values: { [name]: value } })),
  );
}

/** An upstream value as the option takes it: a text holding JSON (Ruff's `"[]"` in gates.yaml) read as that JSON. */
function upstreamValue(value: unknown): unknown {
  if (typeof value !== "string") return value;
  try {
    return JSON.parse(value) as unknown;
  } catch {
    return value;
  }
}

/**
 * The upstream tool's recommended options for the rule (gates.yaml `recommended.options`) as one configuration, by the
 * names the original declares: a positional value as `option` or `option2`, an object's keys by themselves (a nested
 * object's as `outer.inner`, a Ruff key without its `lint.` section). Values for names it does not declare are left
 * out; none when no value is left.
 */
export function upstreamConfigurations(options: readonly unknown[], declarations: Readonly<Record<string, OptionDeclaration>>): Configuration[] {
  const values: Record<string, unknown> = {};
  const set = (name: string, value: unknown): void => {
    if (Object.hasOwn(declarations, name)) values[name] = upstreamValue(value);
  };
  options.forEach((option, index) => {
    if (typeof option !== "object" || option === null || Array.isArray(option)) return set(index === 0 ? "option" : `option${index + 1}`, option);
    for (const [key, value] of Object.entries(option)) {
      const nested = typeof value === "object" && value !== null && !Array.isArray(value);
      if (nested) for (const [inner, innerValue] of Object.entries(value)) set(`${key}.${inner}`, innerValue);
      else set(key.replace(/^lint\./u, ""), value);
    }
  });
  return Object.keys(values).length === 0 ? [] : [{ label: `upstream ${stableJson(values)}`, values }];
}

/** The declared options the translation does not read: none when it reads any name (`anyOption`). */
export function unreadOptions(declared: readonly string[], read: readonly string[], anyOption: boolean): string[] {
  return anyOption ? [] : declared.filter((name) => !read.includes(name));
}

/** A finding's identity in an options comparison: as the translation suite compares them, column included. */
export const optionFindingKey = (f: Pick<DetailedFinding, "rule" | "path" | "line" | "code" | "column">): string => placeKey(f);

/** Each side's own findings of one configuration on one corpus: counts and a few samples. */
export interface ConfigurationDifference {
  originalOnly: number;
  translationOnly: number;
  samples: string[];
  /** The side that refuses the configuration (does not compile or run with it) where the other takes it. */
  refused?: "original" | "translation";
}

/** One configuration's findings compared as sets; undefined when they are the same. */
export function compareConfiguration(original: readonly DetailedFinding[], translation: readonly DetailedFinding[]): ConfigurationDifference | undefined {
  const o = new Map(original.map((f) => [optionFindingKey(f), f]));
  const t = new Map(translation.map((f) => [optionFindingKey(f), f]));
  const oOnly = [...o].filter(([key]) => !t.has(key)).map(([, f]) => `original only ${shownPlace(f)}`);
  const tOnly = [...t].filter(([key]) => !o.has(key)).map(([, f]) => `translation only ${shownPlace(f)}`);
  if (oOnly.length + tOnly.length === 0) return undefined;
  return { originalOnly: oOnly.length, translationOnly: tOnly.length, samples: [...oOnly, ...tOnly].slice(0, 5) };
}

// ---------------------------------------------------------------- metadata, suppression, lint config

/** What a rule states of itself that the product shows or acts on. */
export interface RuleMetadata {
  mode: string;
  description: string | null;
  codes: readonly string[];
}

/** The fields of the rule's metadata that differ, each with both sides' values. */
export function metadataDifferences(original: RuleMetadata, translation: RuleMetadata): Record<string, { original: unknown; translation: unknown }> {
  const out: Record<string, { original: unknown; translation: unknown }> = {};
  if (original.mode !== translation.mode) out.mode = { original: original.mode, translation: translation.mode };
  if ((original.description ?? "") !== (translation.description ?? "")) out.description = { original: original.description, translation: translation.description };
  const codes = (c: readonly string[]): string => [...new Set(c)].sort().join(" ");
  if (codes(original.codes) !== codes(translation.codes)) out.codes = { original: [...new Set(original.codes)].sort(), translation: [...new Set(translation.codes)].sort() };
  return out;
}

/** A port's suppression names per kind (linter-config.ts `Port.suppress`). */
export type SuppressNames = Readonly<Record<string, readonly string[]>>;

/** The kinds whose names differ as sets, each with both sides' names. */
export function suppressionDifferences(original: SuppressNames, translation: SuppressNames): Record<string, { original: string[]; translation: string[] }> {
  const out: Record<string, { original: string[]; translation: string[] }> = {};
  for (const kind of [...new Set([...Object.keys(original), ...Object.keys(translation)])].sort()) {
    const o = [...new Set(original[kind] ?? [])].sort();
    const t = [...new Set(translation[kind] ?? [])].sort();
    if (o.join("\u0000") !== t.join("\u0000")) out[kind] = { original: o, translation: t };
  }
  return out;
}

/** What set-up proposes for a rule from a repository's lint config, as compared: per folder, on or off, explicitly or not, and its options. */
export interface LintSetting {
  ruleId: string;
  folder: string;
  on: boolean | null;
  config: Readonly<Record<string, unknown>> | null;
  explicit: boolean;
}

/** A setting's comparable text: the rule's state in its folder. */
const settingText = (s: LintSetting): string => JSON.stringify([s.folder, s.on, s.explicit, s.config === null ? null : Object.entries(s.config).sort(([a], [b]) => a.localeCompare(b))]);

/** Each rule whose settings differ between the two catalogs' readings of one config, with both sides' settings. */
export function lintConfigDifferences(original: readonly LintSetting[], translation: readonly LintSetting[]): Record<string, { original: string[]; translation: string[] }> {
  const group = (settings: readonly LintSetting[]): Map<string, string[]> => {
    const out = new Map<string, string[]>();
    for (const s of settings) out.set(s.ruleId, [...(out.get(s.ruleId) ?? []), settingText(s)].sort());
    return out;
  };
  const o = group(original);
  const t = group(translation);
  const out: Record<string, { original: string[]; translation: string[] }> = {};
  for (const rule of [...new Set([...o.keys(), ...t.keys()])].sort()) {
    const a = o.get(rule) ?? [];
    const b = t.get(rule) ?? [];
    if (a.join("\n") !== b.join("\n")) out[rule] = { original: a, translation: b };
  }
  return out;
}

// ---------------------------------------------------------------- conformance

/** A rule's cases on one source of the conformance suite (report.ts `RuleRow.cases`), as each side scored them. */
export interface RuleCases {
  scored: number;
  failing: readonly string[];
}

/** One rule's cases both ways on one source: how many each passes, and those only one side fails. */
export interface CasesComparison {
  scored: number;
  originalPasses: number;
  translationPasses: number;
  /** Cases the original passes and the translation fails: each must be fixed or listed. */
  lost: string[];
  /** Cases the translation passes and the original fails. */
  gained: string[];
}

/** A rule's cases compared; a side that did not score the rule scores none and fails every case the other scored. */
export function compareCases(original: RuleCases | undefined, translation: RuleCases | undefined): CasesComparison {
  const scored = Math.max(original?.scored ?? 0, translation?.scored ?? 0);
  const oFail = new Set(original?.failing ?? []);
  const tFail = new Set(translation?.failing ?? []);
  const lostAll = original !== undefined && translation === undefined;
  return {
    scored,
    originalPasses: original === undefined ? 0 : original.scored - oFail.size,
    translationPasses: translation === undefined ? 0 : translation.scored - tFail.size,
    lost: lostAll ? [`all ${original.scored} case(s): the translation was not scored`] : [...tFail].filter((c) => !oFail.has(c)).sort(),
    gained: [...oFail].filter((c) => translation !== undefined && !tFail.has(c)).sort(),
  };
}

// ---------------------------------------------------------------- the parity record

/** Who is right about a difference; only `translation` passes the gate. */
export type Right = "translation" | "original" | "neither" | "unknown";
const RIGHTS: readonly Right[] = ["translation", "original", "neither", "unknown"];

/** A listed difference: who is right, why, with evidence, and the observation of the run it explains. */
export interface ParityEntry {
  right: Right;
  reason: string;
  observed: unknown;
}

/** docs/rule-syntax/packs/<pack>/parity.json: by check, by rule, each difference the pack's translations have from its originals. */
export interface ParityRecord {
  format: typeof PARITY_FORMAT;
  pack: string;
  differences: Record<Check, Record<string, ParityEntry>>;
}

export class ParityRecordError extends Error {}

export const emptyRecord = (pack: string): ParityRecord => ({ format: PARITY_FORMAT, pack, differences: Object.fromEntries(CHECKS.map((check) => [check, {}])) as ParityRecord["differences"] });

/** One check's entries read from the record's JSON. */
function checkEntries(check: string, value: unknown, fail: (why: string) => never): Record<string, ParityEntry> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return fail(`differences.${check} is not an object`);
  const out: Record<string, ParityEntry> = {};
  for (const [rule, entry] of Object.entries(value)) {
    const e = entry as Partial<ParityEntry> | null;
    if (e === null || typeof e !== "object" || typeof e.reason !== "string" || !RIGHTS.includes(e.right as Right) || !("observed" in e)) fail(`differences.${check}.${rule} is not { right, reason, observed }`);
    out[rule] = { right: e!.right!, reason: e!.reason!, observed: e!.observed };
  }
  return out;
}

/** A pack's parity record read from its JSON text; a ParityRecordError says why the text is not one. */
export function parseRecord(text: string, pack: string): ParityRecord {
  const fail = (why: string): never => {
    throw new ParityRecordError(`parity.json of ${pack}: ${why}`);
  };
  let d: Record<string, unknown>;
  try {
    d = JSON.parse(text) as Record<string, unknown>;
  } catch (error) {
    return fail(`not JSON: ${(error as Error).message}`);
  }
  if (d.format !== PARITY_FORMAT) fail(`format is ${JSON.stringify(d.format)}, not ${PARITY_FORMAT}`);
  if (d.pack !== pack) fail(`names pack ${JSON.stringify(d.pack)}`);
  const differences = (d.differences ?? {}) as Record<string, unknown>;
  const unknown = Object.keys(differences).filter((check) => !(CHECKS as readonly string[]).includes(check));
  if (unknown.length > 0) fail(`differences has no check ${unknown.join(", ")}`);
  const record = emptyRecord(pack);
  for (const check of CHECKS) if (differences[check] !== undefined) record.differences[check] = checkEntries(check, differences[check], fail);
  return record;
}

/** JSON with every object's keys sorted, so two observations compare by value. */
export function stableJson(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(stableJson).join(",")}]`;
  if (typeof value === "object" && value !== null) return `{${Object.entries(value).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)).map(([k, v]) => `${JSON.stringify(k)}:${stableJson(v)}`).join(",")}}`;
  return JSON.stringify(value) ?? "null";
}

/**
 * The gate of one check: each rule the run observed a difference of must be listed, right on the translation's side,
 * with the observation the run made; a listed rule the check ran and found no difference of is stale. `ran` is the
 * rules the check compared.
 */
export function gateCheck(check: Check, observed: ReadonlyMap<string, unknown>, record: ParityRecord, ran: ReadonlySet<string>): string[] {
  const entries = record.differences[check];
  const problems: string[] = [];
  for (const [rule, observation] of observed) {
    const entry = entries[rule];
    if (entry === undefined) problems.push(`${check} ${rule}: a difference not listed in parity.json`);
    else if (entry.right !== "translation") problems.push(`${check} ${rule}: listed as right: ${entry.right}`);
    else if (stableJson(entry.observed) !== stableJson(observation)) problems.push(`${check} ${rule}: the run observed ${stableJson(observation).slice(0, 300)}, parity.json lists ${stableJson(entry.observed).slice(0, 300)}`);
  }
  for (const rule of Object.keys(entries)) if (ran.has(rule) && !observed.has(rule)) problems.push(`${check} ${rule}: listed in parity.json, but the run found no difference`);
  return problems;
}

/** The record with one check's entries rewritten from the run: an entry kept where its observation still holds, a new one unexplained, a stale one dropped. */
export function recordObservations(record: ParityRecord, check: Check, observed: ReadonlyMap<string, unknown>, ran: ReadonlySet<string>): ParityRecord {
  const entries: Record<string, ParityEntry> = {};
  for (const [rule, entry] of Object.entries(record.differences[check])) if (!ran.has(rule)) entries[rule] = entry;
  for (const [rule, observation] of observed) {
    const kept = record.differences[check][rule];
    entries[rule] = kept !== undefined && stableJson(kept.observed) === stableJson(observation) ? kept : { right: "unknown", reason: NOT_EXPLAINED, observed: observation };
  }
  return { ...record, differences: { ...record.differences, [check]: Object.fromEntries(Object.entries(entries).sort(([a], [b]) => a.localeCompare(b))) } };
}

/** The record's JSON text: its checks in order, each check's rules sorted, empty checks left out. */
export function renderRecord(record: ParityRecord): string {
  const differences = Object.fromEntries(CHECKS.filter((check) => Object.keys(record.differences[check]).length > 0).map((check) => [check, record.differences[check]]));
  return `${JSON.stringify({ format: record.format, pack: record.pack, differences }, null, 2)}\n`;
}

// ---------------------------------------------------------------- the report

/** One check's outcome for a pack: its table row, what it observed by rule, and the gate's problems. */
export interface CheckReport {
  /** Counts for the pack's table, by column. */
  table: Record<string, number>;
  /** By rule, what the check observed of each difference (what parity.json lists). */
  observed: Record<string, unknown>;
  /** Detail for people: every difference, as the check found it. */
  detail: unknown[];
  /** Why the check could not compare something; it fails the check. */
  failures: string[];
  problems: string[];
}

/** A pack's parity report: each check that ran, and why a corpus the pack has none of was not compared (a note, not a problem). */
export interface ParityReport {
  pack: string;
  checks: Partial<Record<Check, CheckReport>>;
  notes: string[];
  failed: boolean;
}

/** A Markdown table: header, then rows. */
function table(header: readonly string[], rows: readonly (readonly (string | number)[])[]): string[] {
  return [`| ${header.join(" | ")} |`, `|${header.map(() => " --- ").join("|")}|`, ...rows.map((row) => `| ${row.join(" | ")} |`)];
}

/** A pack's report as Markdown: its notes, then each check's counts, then its problems and failures, then its differences. */
export function renderMarkdown(report: ParityReport): string {
  const lines = [`# Parity of ${report.pack}: ${report.failed ? "FAILS" : "passes"}`, ""];
  for (const note of report.notes) lines.push(`- note: not compared: ${note}`);
  if (report.notes.length > 0) lines.push("");
  for (const check of CHECKS) {
    const c = report.checks[check];
    if (c === undefined) continue;
    lines.push(`## ${check}`, "", ...table(Object.keys(c.table), [Object.values(c.table)]), "");
    for (const line of [...c.failures.map((f) => `- could not compare: ${f}`), ...c.problems.map((p) => `- problem: ${p}`)]) lines.push(line);
    if (c.failures.length + c.problems.length > 0) lines.push("");
    for (const [rule, observation] of Object.entries(c.observed)) lines.push(`- \`${rule}\`: ${stableJson(observation).slice(0, 600)}`);
    if (Object.keys(c.observed).length > 0) lines.push("");
  }
  return lines.join("\n");
}
