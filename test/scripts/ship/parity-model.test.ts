// scripts/ship/parity-model.ts: findings paired by place, their messages and fixes compared, a rule's options turned
// into configurations, metadata, suppression names and lint-config settings compared, conformance cases compared, and
// the gate of a pack's parity.json against a run. No engine runs here.

import { describe, expect, it } from "vitest";
import {
  applyFix,
  classifyFix,
  compareCases,
  compareConfiguration,
  compareFixes,
  configurations,
  type DetailedFinding,
  detailedFinding,
  emptyRecord,
  fixProblems,
  gateCheck,
  lintConfigDifferences,
  messageDifferences,
  metadataDifferences,
  NOT_EXPLAINED,
  optionCases,
  optionValues,
  pairFindings,
  PARITY_FORMAT,
  ParityRecordError,
  parseRecord,
  recordObservations,
  renderMarkdown,
  renderRecord,
  stableJson,
  suppressionDifferences,
  unreadOptions,
  upstreamConfigurations,
} from "../../../scripts/ship/parity/parity-model.js";

const finding = (over: Partial<DetailedFinding> = {}): DetailedFinding => ({ rule: "r", path: "a.js", line: 1, code: "C", column: 1, message: "m", fix: null, ...over });

describe("pairing findings", () => {
  it("reads a product-run --details row, a row without details as none", () => {
    expect(detailedFinding(["r", "a.js", 2, "C", 3, "msg", { startByte: 0, endByte: 1, text: "x" }])).toEqual({ rule: "r", path: "a.js", line: 2, code: "C", column: 3, message: "msg", fix: { startByte: 0, endByte: 1, text: "x" } });
    expect(detailedFinding(["r", "a.js", 2, "C", 3])).toEqual({ rule: "r", path: "a.js", line: 2, code: "C", column: 3, message: null, fix: null });
  });

  it("pairs findings at one place, alike ones first, and counts each side's own", () => {
    const original = [finding({ message: "x" }), finding({ message: "y" }), finding({ line: 2 })];
    const translation = [finding({ message: "y" }), finding({ message: "z" }), finding({ line: 3 })];
    const paired = pairFindings(original, translation);
    expect(paired.pairs.map(([o, t]) => [o.message, t.message])).toEqual([["y", "y"], ["x", "z"]]);
    expect(paired.originalOnly).toBe(1);
    expect(paired.translationOnly).toBe(1);
  });

  it("tells findings apart by column", () => {
    const paired = pairFindings([finding({ column: 1 })], [finding({ column: 2 })]);
    expect(paired.pairs).toEqual([]);
    expect([paired.originalOnly, paired.translationOnly]).toEqual([1, 1]);
  });

  it("lists the pairs whose messages differ", () => {
    const pairs = pairFindings([finding({ message: "a" }), finding({ line: 2, message: "b" })], [finding({ message: "a" }), finding({ line: 2, message: "c" })]).pairs;
    expect(messageDifferences(pairs)).toEqual([{ rule: "r", place: "a.js:2:1 C", original: "b", translation: "c" }]);
  });
});

describe("comparing fixes", () => {
  const source = Buffer.from("let x = 1;\n");

  it("applies a fix by byte offsets, and refuses one outside the file", () => {
    expect(applyFix(source, { startByte: 0, endByte: 3, text: "const" })?.toString()).toBe("const x = 1;\n");
    expect(applyFix(source, { startByte: 5, endByte: 99, text: "" })).toBeUndefined();
  });

  it("calls two fixes equal when they make the same file, whatever their spans", () => {
    const wide = { startByte: 0, endByte: 5, text: "const x" };
    const narrow = { startByte: 0, endByte: 3, text: "const" };
    expect(classifyFix(source, wide, narrow)).toBe("equal");
    expect(classifyFix(source, wide, { startByte: 0, endByte: 3, text: "var" })).toBe("different");
    expect(classifyFix(source, null, narrow)).toBe("translationOnly");
    expect(classifyFix(source, narrow, null)).toBe("originalOnly");
    expect(classifyFix(source, null, null)).toBe("none");
  });

  it("counts each rule's classes and lists the non-equal ones with their finding", () => {
    const fix = { startByte: 0, endByte: 3, text: "const" };
    const pairs: [DetailedFinding, DetailedFinding][] = [[finding({ fix }), finding({ fix })], [finding({ line: 2, fix }), finding({ line: 2 })]];
    const { counts, differences } = compareFixes("examples", pairs, new Map([["a.js", source]]));
    expect(counts.get("r")).toEqual({ none: 0, equal: 1, translationOnly: 0, originalOnly: 1, different: 0 });
    expect(differences).toEqual([{ rule: "r", corpus: "examples", place: "a.js:2:1 C", finding: { rule: "r", path: "a.js", line: 2, code: "C", column: 1 }, kind: "originalOnly", original: fix, translation: null }]);
  });

  it("finds a problem in a translation's result that does not parse or leaves its finding", () => {
    const base = { rule: "r", corpus: "c", place: "p", finding: { rule: "r", path: "a", line: 1, code: "C", column: 1 }, kind: "different" as const, original: null, translation: { startByte: 0, endByte: 0, text: "" } };
    expect(fixProblems([{ ...base, checked: { translation: { parses: true, findingGone: true } } }])).toEqual([]);
    expect(fixProblems([{ ...base, checked: { translation: { parses: false, findingGone: false } } }])).toEqual(["r: the translation's fix at c p does not parse and leaves the finding"]);
  });
});

describe("options", () => {
  const document = { clauses: [{ define: { options: { style: { type: "string" } } } }, { forbid: { $option: "style", cases: { always: {}, never: {} } } }] };

  it("finds the values a $option reference chooses by", () => {
    expect(optionCases(document, "style")).toEqual(["always", "never"]);
    expect(optionCases(document, "other")).toEqual([]);
  });

  it("gives each type its values: the default first, then others, none twice", () => {
    expect(optionValues("flag", { type: "boolean", default: false }, [])).toEqual([false, true]);
    expect(optionValues("max", { type: "integer", default: 3 }, [])).toEqual([3, 0, 1, 2, 4]);
    expect(optionValues("mode", { type: "string", enum: ["a", "b"], default: "a" }, [])).toEqual(["a", "b"]);
    expect(optionValues("style", { type: "string" }, ["always", "never"])).toEqual(["always", "never"]);
    expect(optionValues("ignorePattern", { type: "string" }, [])).toEqual(["^foo", "^_"]);
    expect(optionValues("label", { type: "string" }, [])).toEqual([]);
    expect(optionValues("allow", { type: "array", items: "string", default: [] }, [])).toEqual([[], ["foo", "log", "warn", "error"]]);
  });

  it("runs each option alone at each value", () => {
    expect(configurations({ flag: { type: "boolean", default: false } }, {}).map(c => c.label)).toEqual(["flag=false", "flag=true"]);
  });

  it("reads upstream options by the names the original declares", () => {
    const declarations = { option: { type: "string" }, max: { type: "integer" }, "flake8-bugbear.extend-immutable-calls": { type: "array" } };
    expect(upstreamConfigurations(["always", { max: 2, other: 1 }], declarations)).toEqual([{ label: 'upstream {"max":2,"option":"always"}', values: { option: "always", max: 2 } }]);
    expect(upstreamConfigurations([{ "lint.flake8-bugbear.extend-immutable-calls": "[]" }], declarations)[0]!.values).toEqual({ "flake8-bugbear.extend-immutable-calls": [] });
    expect(upstreamConfigurations([], declarations)).toEqual([]);
  });

  it("lists declared options the translation does not read, none when it reads any name", () => {
    expect(unreadOptions(["a", "b"], ["a"], false)).toEqual(["b"]);
    expect(unreadOptions(["a", "b"], [], true)).toEqual([]);
  });

  it("compares one configuration's findings as sets", () => {
    expect(compareConfiguration([finding()], [finding({ message: "other" })])).toBeUndefined();
    expect(compareConfiguration([finding()], [finding({ line: 2 })])).toEqual({ originalOnly: 1, translationOnly: 1, samples: ["original only a.js:1:1 C", "translation only a.js:2:1 C"] });
  });
});

describe("metadata, suppression and lint config", () => {
  it("lists the metadata fields that differ, codes as sets", () => {
    expect(metadataDifferences({ mode: "steer", description: "d", codes: ["a", "b"] }, { mode: "steer", description: "d", codes: ["b", "a", "a"] })).toEqual({});
    expect(metadataDifferences({ mode: "steer", description: null, codes: ["a"] }, { mode: "log", description: "", codes: ["b"] })).toEqual({ mode: { original: "steer", translation: "log" }, codes: { original: ["a"], translation: ["b"] } });
  });

  it("lists the suppression kinds whose names differ as sets", () => {
    expect(suppressionDifferences({ eslint: ["a", "b"], noqa: [] }, { eslint: ["b", "a"] })).toEqual({});
    expect(suppressionDifferences({ eslint: ["a"] }, { eslint: ["a"], oxlint: ["a"] })).toEqual({ oxlint: { original: [], translation: ["a"] } });
  });

  it("lists the rules whose lint-config settings differ", () => {
    const setting = { ruleId: "r", folder: "", on: true, config: { b: 1, a: 2 }, explicit: true };
    expect(lintConfigDifferences([setting], [{ ...setting, config: { a: 2, b: 1 } }])).toEqual({});
    const differs = lintConfigDifferences([setting], [{ ...setting, config: null }]);
    expect(Object.keys(differs)).toEqual(["r"]);
  });
});

describe("conformance cases", () => {
  it("counts each side's passes and lists the cases only one side fails", () => {
    expect(compareCases({ scored: 4, failing: ["a", "b"] }, { scored: 4, failing: ["b", "c"] })).toEqual({ scored: 4, originalPasses: 2, translationPasses: 2, lost: ["c"], gained: ["a"] });
  });

  it("loses every case of a rule the translation did not score", () => {
    expect(compareCases({ scored: 3, failing: [] }, undefined).lost).toEqual(["all 3 case(s): the translation was not scored"]);
  });
});

describe("the parity record", () => {
  const record = (entries: Record<string, { right: string; reason: string; observed: unknown }>): string =>
    JSON.stringify({ format: PARITY_FORMAT, pack: "p", differences: { messages: entries } });

  it("reads a record and refuses one that is not", () => {
    expect(parseRecord(record({ r: { right: "translation", reason: "why", observed: 1 } }), "p").differences.messages).toEqual({ r: { right: "translation", reason: "why", observed: 1 } });
    expect(() => parseRecord(record({ r: { right: "maybe", reason: "why", observed: 1 } }), "p")).toThrow(ParityRecordError);
    expect(() => parseRecord(JSON.stringify({ format: PARITY_FORMAT, pack: "q", differences: {} }), "p")).toThrow(/names pack/);
    expect(() => parseRecord(JSON.stringify({ format: PARITY_FORMAT, pack: "p", differences: { other: {} } }), "p")).toThrow(/no check other/);
  });

  it("passes a difference listed right on the translation's side with the run's observation", () => {
    const r = parseRecord(record({ r: { right: "translation", reason: "why", observed: { examples: 1 } } }), "p");
    expect(gateCheck("messages", new Map([["r", { examples: 1 }]]), r, new Set(["r"]))).toEqual([]);
  });

  it("fails a difference not listed, listed for the original, or listed with another observation, and a stale entry", () => {
    const r = parseRecord(record({ a: { right: "original", reason: "w", observed: 1 }, b: { right: "translation", reason: "w", observed: 1 }, c: { right: "translation", reason: "w", observed: 1 } }), "p");
    const problems = gateCheck("messages", new Map<string, unknown>([["a", 1], ["b", 2], ["d", 1]]), r, new Set(["a", "b", "c", "d"]));
    expect(problems).toEqual([
      "messages a: listed as right: original",
      "messages b: the run observed 2, parity.json lists 1",
      "messages d: a difference not listed in parity.json",
      "messages c: listed in parity.json, but the run found no difference",
    ]);
  });

  it("records a run's observations: kept where they hold, new ones unexplained, stale ones dropped", () => {
    const r = parseRecord(record({ a: { right: "translation", reason: "kept", observed: 1 }, b: { right: "translation", reason: "stale", observed: 1 }, out: { right: "translation", reason: "not run", observed: 1 } }), "p");
    const next = recordObservations(r, "messages", new Map<string, unknown>([["a", 1], ["c", 2]]), new Set(["a", "b", "c"]));
    expect(next.differences.messages).toEqual({ a: { right: "translation", reason: "kept", observed: 1 }, c: { right: "unknown", reason: NOT_EXPLAINED, observed: 2 }, out: { right: "translation", reason: "not run", observed: 1 } });
    expect(JSON.parse(renderRecord(next)).differences).toEqual({ messages: next.differences.messages });
    expect(JSON.parse(renderRecord(emptyRecord("p")))).toEqual({ format: PARITY_FORMAT, pack: "p", differences: {} });
  });

  it("compares observations by value, keys in any order", () => {
    expect(stableJson({ b: [1, { d: 1, c: 2 }], a: null })).toBe('{"a":null,"b":[1,{"c":2,"d":1}]}');
  });

  it("renders a report's checks as Markdown tables", () => {
    const md = renderMarkdown({ pack: "p", failed: true, notes: [], checks: { messages: { table: { paired: 2, different: 1 }, observed: { r: { examples: 1 } }, detail: [], failures: [], problems: ["messages r: a difference not listed in parity.json"] } } });
    expect(md).toContain("# Parity of p: FAILS");
    expect(md).toContain("| paired | different |");
    expect(md).toContain("| 2 | 1 |");
    expect(md).toContain("- problem: messages r: a difference not listed in parity.json");
  });

  it("renders a corpus the pack has none of as a note, the pack passing", () => {
    const md = renderMarkdown({ pack: "p", failed: false, notes: ["the pack's examples hold no file"], checks: { messages: { table: { paired: 0 }, observed: {}, detail: [], failures: [], problems: [] } } });
    expect(md).toContain("# Parity of p: passes");
    expect(md).toContain("- note: not compared: the pack's examples hold no file");
    expect(md).not.toContain("- problem:");
  });
});
