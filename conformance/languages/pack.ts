import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, matchesGlob, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { z } from "zod";
import { CODE_RULE_LANGUAGE_FAMILIES, compareDeterministicStrings, RULE_PACK_RULE_ID } from "../../src/engine/index.js";
import { repetitionExemptionSchema } from "./manifest.js";

export const HARNESS_DIRECTORY = dirname(fileURLToPath(import.meta.url));
export const RERAIL_ROOT = resolve(HARNESS_DIRECTORY, "..", "..");
/** Rule packs in their own packages (docs/pack-format.md); a ported pack holds its conformance pack as conformance.json. */
export const PACKS_ROOT = join(RERAIL_ROOT, "packs");
/** A conformance pack's manifest: `packs/<id>/conformance.json`, and the same in a pack's `candidates/` and probes. */
export const CONFORMANCE_FILE = "conformance.json";
/** Where `--write` puts reports: `.rerail/` is gitignored, so reports are never committed. */
export const REPORTS_DIRECTORY = join(RERAIL_ROOT, ".rerail", "reports");

/** The T4 bar: a supported pack ports at least this many upstream rules. */
export const MINIMUM_RULES = 12;

const nonEmpty = z.string().min(1);

const toolSchema = z.strictObject({ name: nonEmpty, version: nonEmpty });

/** A file a port's document reads: its path, which must be in the document's scope, and its content. */
const exampleSchema = z.strictObject({ path: nonEmpty, text: nonEmpty });

const ruleSchema = z.strictObject({
  /** The id of the document it ports (`policy`), in pack.json's style: see `RULE_PACK_RULE_ID`. */
  id: z.string().regex(RULE_PACK_RULE_ID, "rule ids are lowercase kebab-case"),
  upstream: z.strictObject({ tool: nonEmpty, rule: nonEmpty }),
  /** `rules/<id>.json` (shipped, gated) or `candidates/…` (scored, never gated), relative to the pack directory. */
  policy: nonEmpty,
  capabilities: z.array(nonEmpty).min(1),
  match: z.enum(["line", "line+column"]),
  /**
   * `path.matchesGlob` patterns over the tool's fixture paths: the rule is evaluated and scored only on the fixture
   * units they match, the tests its upstream configuration ran on (one rule option variant, say). Default: every
   * unit.
   */
  fixtures: z.array(nonEmpty).min(1).optional(),
  /**
   * The file types this port covers, when it covers fewer than its tool-pack (`gates.yaml`'s `upstream.lints`,
   * narrowed by `rerail.in_scope`): `loads`'s in-scope check then asks for these alone. A tool with one port per
   * language (lizard) names each port's own. Each must be one of the tool-pack's types (`declared-lints`).
   */
  lints: z.array(z.string().regex(/^(?:\.[a-z0-9]+)+$/u, "a file type such as .py or .blade.php")).min(1).optional(),
  /**
   * A candidate's example pair, which pack.json cannot hold while it does not list the rule: check 3 of the pack
   * validation contract runs it as it runs a shipped rule's. The pair moves to the rule's pack.json `examples` when it
   * ships, so a shipped port carries none.
   */
  examples: z.strictObject({ caught: exampleSchema, passes: exampleSchema }).optional(),
});
export type PackRule = z.infer<typeof ruleSchema>;

/** Whether `rule` is evaluated and scored on the fixture at `path` (see `fixtures`). */
export function coversFixture(rule: PackRule, path: string): boolean {
  return rule.fixtures === undefined || rule.fixtures.some(pattern => matchesGlob(path, pattern));
}

/** A port still being evaluated (`candidates/`): scored and reported, but its FPs, FNs and engine failures fail nothing. */
export function isCandidate(rule: PackRule): boolean {
  return !documentPath(rule.policy).startsWith("rules/");
}

/**
 * A declared capability no reference linter has a rule for that reads it like-for-like, so T4 cannot port one. It
 * counts as covered for T4's capability bar only with the evidence for that, and with T2 and T3 covering it.
 */
const exemptionSchema = z.strictObject({
  capability: nonEmpty,
  reason: z.string().trim().min(1),
  /** What was checked: each pinned linter's rules for the capability and why none reads it like-for-like. */
  evidence: z.string().trim().min(20),
  /** `T2: <oracle path or test>` and `T3: <benchmark or test>` entries; at least one of each. */
  coveredBy: z
    .array(z.string().regex(/^T[23]: \S/u, "each entry is `T2: <oracle>` or `T3: <benchmark>`"))
    .refine(entries => entries.some(entry => entry.startsWith("T2: ")) && entries.some(entry => entry.startsWith("T3: ")), "needs at least one T2 and one T3 entry"),
});
export type CapabilityExemption = z.infer<typeof exemptionSchema>;

/**
 * A port whose violations need not carry the suppression comment its upstream tool honours (conformance/pack-validation.ts,
 * check 4): `rule` is the port's `id`, `reason` why its document does not model the comment yet.
 */
const suppressionExemptionSchema = z.strictObject({ rule: nonEmpty, reason: z.string().trim().min(20) });
export type SuppressionExemption = z.infer<typeof suppressionExemptionSchema>;

/** An own rule's runs of one node kind along a nesting path, and why they are not copies, as gates.yaml's `repetition_exempt` is a port's. */
const ownRepetitionExemptionSchema = z.strictObject({ rule: nonEmpty, ...repetitionExemptionSchema.shape });

const familySchema = z.enum(CODE_RULE_LANGUAGE_FAMILIES);

export const packSchema = z
  .strictObject({
    pack: z.string().regex(/^[a-z0-9][a-z0-9-]*$/u),
    /**
     * The language family its ports are written in, or the families, for a pack whose ports span languages (the
     * complexity pack's one rule per language).
     */
    family: z.union([familySchema, z.array(familySchema).min(1)]),
    /** Every capability the pack declares; T4 needs a rule for each, T2 an oracle for each. */
    capabilities: z.array(nonEmpty).min(1),
    /** Declared capabilities T4 covers by exemption instead of a rule. */
    exemptCapabilities: z.array(exemptionSchema).default([]),
    /** Ports exempt from carrying their upstream tool's suppression comment, each with its reason. */
    suppressionExemptions: z.array(suppressionExemptionSchema).default([]),
    tools: z.array(toolSchema),
    rules: z.array(ruleSchema),
    /**
     * The pack's own rules: written for Rerail, with no upstream tool, so the gates judge them on `loads` and `compact`
     * alone (gates.ts, `judgeOwnRules`). Each must ship in pack.json with examples, which are their proof, and set no
     * `violation.suppress` (pack validation, check 2).
     */
    own: z.array(z.string().regex(RULE_PACK_RULE_ID, "rule ids are lowercase kebab-case")).default([]),
    /**
     * Own rules, by `rule`, with the `runs` of one node kind along a nesting path that compact's no-written-out-repetition
     * measures and the `reason` they are not copies written out: the check passes those runs, and fails the exemption
     * once it is stale.
     */
    repetitionExemptions: z.array(ownRepetitionExemptionSchema).default([]),
    /** Expected-findings directory, relative to the pack directory; default `upstream/` beside conformance.json. */
    oracles: nonEmpty.optional(),
  })
  .superRefine((pack, context) => {
    const issue = (message: string): void => context.addIssue({ code: "custom", message });
    const duplicates = (values: readonly string[]): string[] => values.filter((value, index) => values.indexOf(value) !== index);
    for (const id of duplicates(pack.rules.map(rule => rule.id))) issue(`duplicate rule id ${id}`);
    for (const name of duplicates(pack.tools.map(tool => tool.name))) issue(`duplicate tool ${name}`);
    for (const capability of duplicates(pack.capabilities)) issue(`duplicate capability ${capability}`);
    for (const family of duplicates(packFamilies(pack))) issue(`duplicate family ${family}`);
    for (const capability of duplicates(pack.exemptCapabilities.map(exemption => exemption.capability))) issue(`duplicate exemption for ${capability}`);
    const tools = new Set(pack.tools.map(tool => tool.name));
    const capabilities = new Set(pack.capabilities);
    for (const rule of pack.rules) {
      if (!tools.has(rule.upstream.tool)) issue(`${rule.id}: upstream tool ${rule.upstream.tool} is not in tools`);
      if (rule.examples !== undefined && !isCandidate(rule)) issue(`${rule.id}: ships, so its examples belong in pack.json`);
      for (const capability of rule.capabilities)
        if (!capabilities.has(capability)) issue(`${rule.id}: capability ${capability} is not declared by the pack`);
    }
    for (const { capability } of pack.exemptCapabilities)
      if (!capabilities.has(capability)) issue(`exemption for ${capability}, which the pack does not declare`);
    for (const rule of duplicates(pack.suppressionExemptions.map(exemption => exemption.rule))) issue(`duplicate suppression exemption for ${rule}`);
    const rules = new Set(pack.rules.map(rule => rule.id));
    for (const { rule } of pack.suppressionExemptions) if (!rules.has(rule)) issue(`suppression exemption for ${rule}, which is not a rule of the pack`);
    for (const id of duplicates(pack.own)) issue(`duplicate own rule ${id}`);
    for (const id of pack.own) if (rules.has(id)) issue(`${id} is listed as an own rule and also has a port entry`);
  })
  .superRefine((pack, context) => {
    const own = new Set(pack.own);
    const rules = pack.repetitionExemptions.map(exemption => exemption.rule);
    for (const rule of rules.filter((rule, index) => rules.indexOf(rule) !== index)) context.addIssue({ code: "custom", message: `duplicate repetition exemption for ${rule}` });
    for (const rule of rules) if (!own.has(rule)) context.addIssue({ code: "custom", message: `repetition exemption for ${rule}, which is not an own rule (a port's goes in its gates.yaml)` });
  });
export type Pack = z.infer<typeof packSchema>;

/** The language families of `pack`'s ports: its `family`, one or several. */
export function packFamilies(pack: Pick<Pack, "family">): readonly z.infer<typeof familySchema>[] {
  return typeof pack.family === "string" ? [pack.family] : pack.family;
}

const findingSchema = z.strictObject({
  rule: nonEmpty,
  /** Posix path relative to the fixtures directory. */
  path: nonEmpty,
  /** 1-based. */
  line: z.number().int().positive(),
  /** 1-based, in Unicode code points from the line's start (PHP_CodeSniffer's, ESLint's + 1). */
  column: z.number().int().positive().optional(),
});
export type UpstreamFinding = z.infer<typeof findingSchema>;

/**
 * One analysis unit, evaluated in its own workspace as the upstream rule test analyses it: a file, or several files
 * analysed together (a cross-file fixture). A `package.json` in a unit is no source: it gives the unit's ECMA sources
 * their nearest manifest.
 */
const unitSchema = z.union([nonEmpty, z.array(nonEmpty).min(1)]);

/** A unit's key in `source.units`: its path, or the first path of a multi-file unit. */
export function unitKey(unit: z.infer<typeof unitSchema>): string {
  return typeof unit === "string" ? unit : unit[0]!;
}

/**
 * The language upstream linted an ECMA unit under, beyond ESLint's flat-config defaults for its extension
 * (scripts/pack-data/eslint-expected.mjs `unitLanguage`): its `ecmaVersion`, `sourceType` and `parserOptions`, never
 * `globals`. The runner evaluates the unit under it (`inUnitLanguage` in runner.ts).
 */
const unitLanguageSchema = z
  .strictObject({
    ecmaVersion: z.union([z.literal("latest"), z.number().int().positive()]).optional(),
    sourceType: z.enum(["script", "module", "commonjs"]).optional(),
    parserOptions: z.record(z.string(), z.unknown()).optional(),
  })
  .refine(language => Object.keys(language).length > 0, "an empty languageOptions: leave it out");
export type UnitLanguage = z.infer<typeof unitLanguageSchema>;

/** Where a unit came from upstream. */
const unitOriginSchema = z.strictObject({
  /** The upstream rules (names as in `rules`) whose tests the unit was written from. */
  rules: z.array(nonEmpty).min(1),
  /**
   * A rename variant: the key of the unit it is a renamed copy of (identifiers and string and number literal
   * contents changed, `scripts/pack-data/rename/`), labelled by upstream like any unit.
   */
  renamedFrom: nonEmpty.optional(),
  /** The language upstream linted the unit under, where its test case set one (a rename variant's is its original's). */
  languageOptions: unitLanguageSchema.optional(),
});
export type UnitOrigin = z.infer<typeof unitOriginSchema>;

const fixtureSourceSchema = z
  .strictObject({
    kind: z.literal("fixtures"),
    /** Upstream repository URL `@` commit the fixture files were copied from. */
    origin: nonEmpty,
    /** Every upstream rule the run reported; each is scored over every unit. */
    rules: z.array(nonEmpty).min(1),
    files: z.array(unitSchema).min(1),
    /** Each unit's upstream origin, by `unitKey`; a unit without an entry (Rerail's own probes) has no known origin. */
    units: z.record(nonEmpty, unitOriginSchema).optional(),
  })
  .superRefine((source, context) => {
    const units = source.units ?? {};
    const keys = new Set(source.files.map(unitKey));
    const issue = (message: string): void => context.addIssue({ code: "custom", path: ["units"], message });
    for (const [key, origin] of Object.entries(units)) {
      if (!keys.has(key)) issue(`${key}: not a listed unit`);
      if (origin.renamedFrom === undefined) continue;
      const original = units[origin.renamedFrom];
      if (original === undefined || original.renamedFrom !== undefined) issue(`${key}: renamedFrom ${origin.renamedFrom} is not an original unit with an origin`);
      else if (JSON.stringify(original.languageOptions) !== JSON.stringify(origin.languageOptions)) issue(`${key}: its languageOptions differ from its original's, ${origin.renamedFrom}`);
    }
  });

export const expectedFindingsSchema = z.strictObject({
  tool: nonEmpty,
  version: nonEmpty,
  source: fixtureSourceSchema,
  findings: z.array(findingSchema),
});
export type ExpectedFindings = z.infer<typeof expectedFindingsSchema>;
export type FixtureExpectedFindings = ExpectedFindings & { source: z.infer<typeof fixtureSourceSchema> };

export const DIVERGENCE_KINDS = ["upstream-wrong", "not-comparable", "rerail-unknown"] as const;
const divergenceSchema = z.strictObject({
  /** Pack rule id. */
  rule: nonEmpty,
  /** `fixtures` or `samples` (matched by a sample's evaluation path, `<sample-id>/<source.path>`); omitted, every source. */
  source: nonEmpty.optional(),
  path: nonEmpty,
  line: z.number().int().positive(),
  kind: z.enum(DIVERGENCE_KINDS),
  /** Why the two disagree, citing what was checked (runtime output, upstream source, issue links). */
  evidence: z.string().min(20),
});
export type Divergence = z.infer<typeof divergenceSchema>;
export const divergencesSchema = z.array(divergenceSchema);

/**
 * The rule pack beside a conformance pack (`pack.json`, docs/pack-format.md), read only for which documents carry
 * `examples` and which `.rerail` documents have parts; the pack's own validation (conformance/pack-validation.ts) checks
 * the rest.
 */
const rulePackExamplesSchema = z.object({ rules: z.array(z.object({ document: nonEmpty, parts: z.array(nonEmpty).optional(), examples: z.unknown().optional() })) });

export interface LoadedPack {
  pack: Pack;
  directory: string;
  /** Root of the per-tool expected findings: `<oracles>/<tool>/fixtures.expected.json`. */
  oraclesDirectory: string;
  divergences: Divergence[];
  /**
   * Documents (`rules/<id>.json`, `rules/<id>.rerail`) that pack.json lists with `examples`: a caught case the pack
   * checks prove fires, so the port has evidence it catches something even without a fixture TP. Empty without a
   * pack.json.
   */
  exampled: ReadonlySet<string>;
  /** The other documents (`parts`, decision 0721) pack.json lists for a `.rerail` rule, by its document; none without a pack.json. */
  parts: ReadonlyMap<string, readonly string[]>;
}

/** A rule document's path relative to its pack directory, as pack.json and a port's `policy` both spell it. */
export function documentPath(path: string): string {
  return path.replace(/^\.\//u, "");
}

function parseJson<T>(path: string, schema: z.ZodType<T>): T {
  const parsed = schema.safeParse(JSON.parse(readFileSync(path, "utf8")));
  if (!parsed.success) throw new Error(`${path}: ${z.prettifyError(parsed.error)}`);
  return parsed.data;
}

/** The conformance pack in `directory` (its conformance.json; expected findings under `upstream/` unless it sets `oracles`). */
export function loadPack(directory: string): LoadedPack {
  const pack = parseJson(join(directory, CONFORMANCE_FILE), packSchema);
  const divergencesPath = join(directory, "divergences.json");
  const divergences = existsSync(divergencesPath) ? parseJson(divergencesPath, divergencesSchema) : [];
  const ids = new Set(pack.rules.map(rule => rule.id));
  for (const divergence of divergences) {
    if (!ids.has(divergence.rule)) throw new Error(`${divergencesPath}: divergence names unknown rule ${divergence.rule}`);
  }
  const rulePackPath = join(directory, "pack.json");
  const listed = existsSync(rulePackPath) ? parseJson(rulePackPath, rulePackExamplesSchema).rules : [];
  return {
    pack,
    directory,
    oraclesDirectory: resolve(directory, pack.oracles ?? "upstream"),
    divergences,
    exampled: new Set(listed.filter(rule => rule.examples !== undefined).map(rule => documentPath(rule.document))),
    parts: new Map(listed.flatMap(rule => (rule.parts === undefined ? [] : [[documentPath(rule.document), rule.parts.map(documentPath)] as const]))),
  };
}

/** Every pack under packs/ whose rules this runner scores: a directory holding a conformance.json. Their tests are test/engine/catalog/packs.test.ts. */
export function listPortedPacks(): string[] {
  if (!existsSync(PACKS_ROOT)) return [];
  return readdirSync(PACKS_ROOT, { withFileTypes: true })
    .filter(entry => entry.isDirectory() && existsSync(join(PACKS_ROOT, entry.name, CONFORMANCE_FILE)))
    .map(entry => entry.name)
    .sort(compareDeterministicStrings);
}

export function fixturesExpectedPath(loaded: LoadedPack, tool: string): string {
  return join(loaded.oraclesDirectory, tool, "fixtures.expected.json");
}

export function fixturesDirectory(loaded: LoadedPack, tool: string): string {
  return join(loaded.oraclesDirectory, tool, "fixtures");
}

export function loadExpectedFindings(path: string): ExpectedFindings {
  return parseJson(path, expectedFindingsSchema);
}
