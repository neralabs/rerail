/**
 * The pack validation contract (docs/pack-format.md): every packs/<id>/ directory passes checks 1 to 8, one test per
 * check, and reports each rule's status (test/engine/support/pack-suite.ts). This file validates the packs with no rule
 * written in `.rerail`; packs-rerail/share-<n>.test.ts validate the rest, so CI's shards can place them apart.
 *
 * The validator's own tests run it over the fixture packs in fixtures/packs/: `valid` passes, each negative
 * breaks one check of a copy of it, `exemplar`, for the test-only planned language, passes with its rule not supported
 * yet, and `empty`, whose ports are all candidates, passes with no rules.
 */
import { appendFileSync, cpSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it, vi } from "vitest";
import { z } from "zod";
import { dimensionsRangeFailure, heldOffRangeFailure, languageRangeFailure, packedFileFailures, rerailRangeFailure, ruleKeyRangeFailure, scorePortFixtures, statedCoreRangeFailure, textFailures, validatePack, type PackCheckName, type PackValidation } from "../../../conformance/pack-validation.js";
import { gatedToolPacks, readGatesManifest } from "../../../conformance/languages/manifest.js";
import { runPack } from "../../../conformance/languages/runner.js";
import type { PlanOptions } from "../../../conformance/languages/shards.js";
import { coreFloor, dimensionedRules, HELD_OFF_SINCE, heldOffRules, LANGUAGE_SINCE, raisedCoreRange, RERAIL_DOCUMENTS_SINCE, rerailRules, RULE_KEY_SINCE, shippedLanguages, shippedRuleKeys } from "../../../scripts/release/core.mjs";
import { compareDeterministicStrings } from "../../../src/engine/stable-json.js";
import { fixturesPath } from "../../support/oracles.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { describePacks, listedRules, PACKS, packs, RERAIL_PACK_FILES, rerailPackShare, rerailRuleCount, TIMEOUT } from "../support/pack-suite.js";

// The exemplar is a language only tests plan: the registry module lists it for this file, and the engine refuses it as a
// planned language (test/engine/support/exemplar-registry.ts, exemplar-engine.ts).
vi.mock("../../../src/engine/code-rule/code-rule-language-registry.generated.js", async () =>
  (await import("../support/exemplar-registry.js")).exemplarRegistryModule());
vi.mock("../../../src/engine/native/native.js", async importOriginal =>
  (await import("../support/exemplar-engine.js")).nativeRefusingExemplar(await importOriginal()));

const FIXTURES = fixturesPath("packs");

describePacks(packs.filter(id => rerailRuleCount(id) === 0));

describe("the packs with rules written in .rerail", () => {
  it("are validated, each once, by the files of packs-rerail/, one for each share", () => {
    const files = readdirSync(join(dirname(fileURLToPath(import.meta.url)), "packs-rerail"));
    const shares = Array.from({ length: RERAIL_PACK_FILES }, (_, at) => rerailPackShare(at + 1));
    expect(files.sort(compareDeterministicStrings)).toEqual(shares.map((_, at) => `share-${at + 1}.test.ts`).sort(compareDeterministicStrings));
    expect(shares.flat().sort(compareDeterministicStrings)).toEqual(packs.filter(id => rerailRuleCount(id) > 0));
  });
});

/**
 * Every rule document in `packs/<id>/`, shipped or candidate (any `rules/` directory outside `upstream/`), JSON or
 * `.rerail`, by pack-relative path. A `.rerail` table a pack's rules include sits in `rules/lib/`, outside them.
 */
function ruleDocuments(id: string): string[] {
  const directory = join(PACKS, id);
  return readdirSync(directory, { recursive: true, encoding: "utf8" })
    .map(file => file.split(sep).join("/"))
    .filter(file => (file.endsWith(".json") || file.endsWith(".rerail")) && !file.startsWith("upstream/") && file.split("/").at(-2) === "rules")
    .sort(compareDeterministicStrings);
}

/**
 * The id of the rule document `file` of pack `id` and the rule it belongs to: a JSON document's `id`; a `.rerail`
 * file's `.policy` name, whose rule is that name in the file's directory, so a rule's parts (`<id>.<part>.rerail`,
 * the same `.policy` name) are one rule with its document.
 */
function ruleOf(id: string, file: string): { ruleId: string; rule: string } {
  const text = readFileSync(join(PACKS, id, file), "utf8");
  if (file.endsWith(".json")) return { ruleId: z.object({ id: z.string() }).parse(JSON.parse(text)).id, rule: `packs/${id}/${file}` };
  const ruleId = /^\.policy "([^"]+)"/mu.exec(text)?.[1];
  if (ruleId === undefined) throw new Error(`packs/${id}/${file} has no .policy line`);
  return { ruleId, rule: `packs/${id}/${dirname(file)}/${ruleId}.rerail` };
}

describe("rule ids across packs", () => {
  it("gives every rule, shipped or candidate, an id no other document in any pack has", () => {
    const owners = new Map<string, Set<string>>();
    for (const id of packs) {
      for (const file of ruleDocuments(id)) {
        const { ruleId, rule } = ruleOf(id, file);
        owners.set(ruleId, (owners.get(ruleId) ?? new Set()).add(rule));
      }
    }
    expect([...owners].filter(([, rules]) => rules.size > 1).map(([ruleId, rules]) => [ruleId, [...rules]])).toEqual([]);
  });

  it("reads the document of every rule a pack.json lists", () => {
    const unread = packs.flatMap(id => {
      const read = new Set(ruleDocuments(id).map(file => ruleOf(id, file).ruleId));
      return listedRules(id).map(rule => rule.id).filter(ruleId => !read.has(ruleId)).map(ruleId => `packs/${id}: ${ruleId}`);
    });
    expect(unread).toEqual([]);
  });
});

describe("validatePack", () => {
  const temporary: string[] = [];
  afterEach(() => {
    for (const directory of temporary.splice(0)) removeFolderSync(directory);
  });

  /** A copy of fixture pack `name`, in a directory of that name, with `change` applied to it. */
  function changed(name: string, change: (directory: string) => void): string {
    const parent = mkdtempSync(join(tmpdir(), "rerail-packs-"));
    temporary.push(parent);
    const directory = join(parent, name);
    cpSync(join(FIXTURES, name), directory, { recursive: true });
    change(directory);
    return directory;
  }

  const writeJson = (path: string, value: unknown): void => writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`);
  const editJson = (path: string, edit: (value: Record<string, unknown>) => unknown): void =>
    writeJson(path, edit(z.record(z.string(), z.unknown()).parse(JSON.parse(readFileSync(path, "utf8")))));
  /** The fixture pack's licenses/examplelint/UPSTREAM.md, rewritten by `edit`. */
  const editUpstream = (directory: string, edit: (text: string) => string): void => {
    const path = join(directory, "licenses", "examplelint", "UPSTREAM.md");
    writeFileSync(path, edit(readFileSync(path, "utf8")));
  };

  /** pack.json with the `pass-statement` rule's listing replaced by `edit`'s result. */
  const editPassStatement = (directory: string, edit: (rule: Record<string, unknown>) => Record<string, unknown>): void =>
    editJson(join(directory, "pack.json"), pack => ({
      ...pack,
      rules: z
        .array(z.record(z.string(), z.unknown()))
        .parse(pack.rules)
        .map(rule => (rule.id === "pass-statement" ? edit(rule) : rule)),
    }));

  /**
   * A probe manifest, `candidates/probes/conformance.json`, as the root one with its one port given `id` and `policy`, and
   * that port's document, `candidates/probes/rules/probe-assert-used.json` (id `probe-assert-used`).
   */
  const writeProbes = (directory: string, port: { id: string; policy: string }): void => {
    const probes = join(directory, "candidates", "probes");
    mkdirSync(join(probes, "rules"), { recursive: true });
    writeJson(join(probes, "rules", "probe-assert-used.json"), {
      ...z.record(z.string(), z.unknown()).parse(JSON.parse(readFileSync(join(directory, "rules", "assert-used.json"), "utf8"))),
      id: "probe-assert-used",
    });
    const root = z.looseObject({ rules: z.array(z.record(z.string(), z.unknown())) }).parse(JSON.parse(readFileSync(join(directory, "conformance.json"), "utf8")));
    writeJson(join(probes, "conformance.json"), { ...root, pack: "valid-probes", rules: root.rules.map(rule => ({ ...rule, ...port })) });
  };

  const failing = (validation: PackValidation): Partial<Record<PackCheckName, string[]>> =>
    Object.fromEntries(Object.entries(validation.checks).filter(([, failures]) => failures.length > 0));

  /** The `assert-used` port's entry in conformance.json, rewritten by `edit`. */
  const editAssertUsedPort = (directory: string, edit: (port: Record<string, unknown>) => Record<string, unknown>): void =>
    editJson(join(directory, "conformance.json"), conformance => ({
      ...conformance,
      rules: z
        .array(z.record(z.string(), z.unknown()))
        .parse(conformance.rules)
        .map(port => (port.id === "assert-used" ? edit(port) : port)),
    }));

  /** `assert-used` back to a candidate (`candidates/rules/assert-used.json`, out of pack.json and the README), its port carrying `examples`. */
  const assertUsedCandidate =
    (examples: unknown) =>
    (directory: string): void => {
      mkdirSync(join(directory, "candidates", "rules"), { recursive: true });
      renameSync(join(directory, "rules", "assert-used.json"), join(directory, "candidates", "rules", "assert-used.json"));
      editJson(join(directory, "pack.json"), pack => ({ ...pack, rules: z.array(z.looseObject({ id: z.string() })).parse(pack.rules).filter(rule => rule.id !== "assert-used") }));
      const readme = join(directory, "README.md");
      writeFileSync(readme, readFileSync(readme, "utf8").replace(/^### `assert-used`\n[\s\S]*$/mu, ""));
      editAssertUsedPort(directory, port => ({ ...port, policy: "candidates/rules/assert-used.json", examples }));
    };
  /** `pass-statement` made an own rule (conformance.json `own`) whose clauses set `violation.suppress`, as a port moved into own would. */
  const ownSuppressingPassStatement = (directory: string): void => {
    editJson(join(directory, "conformance.json"), conformance => ({ ...conformance, own: ["pass-statement"] }));
    editJson(join(directory, "rules", "pass-statement.json"), document => ({
      ...document,
      clauses: z
        .array(z.looseObject({ violation: z.record(z.string(), z.unknown()) }))
        .parse(document.clauses)
        .map(clause => ({ ...clause, violation: { ...clause.violation, suppress: { noqa: { codes: ["PASS1"] } } } })),
    }));
  };
  const pair = (caught: string, passes: string): unknown => ({ caught: { path: "src/a.py", text: caught }, passes: { path: "src/a.py", text: passes } });

  it("passes a candidate's example pair in conformance.json, its caught example firing and its passes example silent", async () => {
    const validation = await validatePack(changed("valid", assertUsedCandidate(pair("assert x\n", "x = 1\n"))));
    expect(failing(validation)).toEqual({});
    expect(validation.rules).toEqual([{ id: "pass-statement", document: "rules/pass-statement.json", status: "ok" }]);
  });

  it("fails a shipped port that carries examples: they belong in pack.json", async () => {
    const validation = await validatePack(changed("valid", directory => editAssertUsedPort(directory, port => ({ ...port, examples: pair("assert x\n", "x = 1\n") }))));
    // conformance.json fails its schema, so the rule has no port entry either.
    expect(failing(validation)).toEqual({
      ports: ["conformance.json: conformance.json: ✖ assert-used: ships, so its examples belong in pack.json"],
      proof: ["assert-used: no examples and no port entry in conformance.json"],
    });
  });

  it("passes a valid pack, every rule ok", async () => {
    const validation = await validatePack(join(FIXTURES, "valid"));
    expect(failing(validation)).toEqual({});
    expect(validation.pass).toBe(true);
    expect(validation.rules).toEqual([
      { id: "assert-used", document: "rules/assert-used.json", status: "ok" },
      { id: "pass-statement", document: "rules/pass-statement.json", status: "ok" },
    ]);
  });

  // Check 5 reads the languages of the shipped documents only: a candidate is not published, so it holds no core back.
  describe("with a Java rule, core at the release that first reads Java", () => {
    const since = LANGUAGE_SINCE.get("java")!;
    const withJavaRule =
      (folder: string, range = ">=0.1.0-0") =>
      (directory: string): void => {
        mkdirSync(join(directory, folder), { recursive: true });
        writeJson(join(directory, folder, "java-rule.json"), { clauses: [{ forbid: { ast: { language: "java" } } }] });
        editJson(join(directory, "package.json"), manifest => ({ ...manifest, peerDependencies: { "@neralabs/rerail": range } }));
      };

    it("fails check 5 when the rule ships and the core range admits older cores", async () => {
      const validation = await validatePack(changed("valid", withJavaRule("rules")), { coreVersion: since });
      expect(validation.checks.package).toEqual([
        `package.json: the core range >=0.1.0-0 admits Rerail older than ${since}, which reads no java rule; raise it to >=${since}-0`,
      ]);
    });

    it("passes check 5 when the core range leaves older cores out", async () => {
      const validation = await validatePack(changed("valid", withJavaRule("rules", `>=${since}-0`)), { coreVersion: since });
      expect(validation.checks.package).toEqual([]);
    });

    it("passes check 5 when the rule is only a candidate", async () => {
      const validation = await validatePack(changed("valid", withJavaRule(join("candidates", "rules"))), { coreVersion: since });
      expect(validation.checks.package).toEqual([]);
    });
  });

  // As for a language: an ast rule key an older core does not read holds the pack's core range from that release on.
  describe("with a rule whose ast rule uses stored, core at the release that first reads it", () => {
    const since = RULE_KEY_SINCE.get("stored")!;
    const withStoredRule =
      (folder: string, range = ">=0.1.0-0") =>
      (directory: string): void => {
        mkdirSync(join(directory, folder), { recursive: true });
        writeJson(join(directory, folder, "stored-rule.json"), {
          clauses: [{ forbid: { ast: { language: "python", rule: { kind: "tuple", has: { regex: "^,$", stored: "the tape keeps the comma" } } } } }],
        });
        editJson(join(directory, "package.json"), manifest => ({ ...manifest, peerDependencies: { "@neralabs/rerail": range } }));
      };

    it("fails check 5 when the rule ships and the core range admits older cores", async () => {
      const validation = await validatePack(changed("valid", withStoredRule("rules")), { coreVersion: since });
      expect(validation.checks.package).toEqual([
        `package.json: the core range >=0.1.0-0 admits Rerail older than ${since}, which reads no ast rule using \`stored\`; raise it to >=${since}-0`,
      ]);
    });

    it("passes check 5 when the core range leaves older cores out", async () => {
      const validation = await validatePack(changed("valid", withStoredRule("rules", `>=${since}-0`)), { coreVersion: since });
      expect(validation.checks.package).toEqual([]);
    });

    it("passes check 5 when the rule is only a candidate", async () => {
      const validation = await validatePack(changed("valid", withStoredRule(join("candidates", "rules"))), { coreVersion: since });
      expect(validation.checks.package).toEqual([]);
    });
  });

  it("passes a pack for a planned language, its rules not supported yet and their examples skipped", async () => {
    const validation = await validatePack(join(FIXTURES, "exemplar"));
    expect(failing(validation)).toEqual({});
    expect(validation.rules).toEqual([
      { id: "no-identifier", document: "rules/no-identifier.json", status: "not-supported-yet", reason: "/clauses/0/forbid/ast/language: `exemplar` is not supported yet" },
    ]);
  });

  it("passes a pack that ships no rules while its ports are candidates", async () => {
    const validation = await validatePack(join(FIXTURES, "empty"));
    expect(failing(validation)).toEqual({});
    expect(validation.pass).toBe(true);
    expect(validation.rules).toEqual([]);
  });

  // The release's publish gate validates with `fixtures: false` and scores the fixtures apart with scorePortFixtures
  // (scripts/release/packs-pack.ts).
  describe("scorePortFixtures", () => {
    const noDivergences = (directory: string): void => writeFileSync(join(directory, "divergences.json"), "[]\n");
    const unexplained = 'assert-used (fixtures): 1 unexplained FP, first {"path":"asserts.py","line":5,"column":5}';

    it("scores check 4's fixtures with check 4's options, every port supported yet, no samples", async () => {
      const asked: PlanOptions[] = [];
      const failures = await scorePortFixtures(join(FIXTURES, "valid"), (loaded, options) => {
        asked.push(options);
        return runPack(loaded, options);
      });
      expect(failures).toEqual([]);
      expect(asked).toEqual([{ rules: ["assert-used"], fixtures: true, samples: false, date: expect.stringMatching(/^\d{4}-\d{2}-\d{2}$/u) }]);
    });

    it("reports the scoring failure check 4 reports, which validatePack without fixtures leaves out", async () => {
      const directory = changed("valid", noDivergences);
      expect(await scorePortFixtures(directory, runPack)).toEqual([unexplained]);
      expect(failing(await validatePack(directory))).toEqual({ ports: [unexplained] });
      expect(failing(await validatePack(directory, { fixtures: false }))).toEqual({});
    });

    it("scores nothing for a pack with no conformance.json", async () => {
      const score = vi.fn(runPack);
      expect(await scorePortFixtures(changed("valid", directory => rmSync(join(directory, "conformance.json"))), score)).toEqual([]);
      expect(score).not.toHaveBeenCalled();
    });
  });

  const cases: [string, (directory: string) => void, Partial<Record<PackCheckName, string[]>>][] = [
    [
      "a rule file pack.json does not list",
      directory => writeFileSync(join(directory, "rules", "extra.json"), readFileSync(join(directory, "rules", "pass-statement.json"))),
      { rules: ["rules/extra.json is not listed in pack.json"] },
    ],
    [
      "a missing document",
      directory => rmSync(join(directory, "rules", "pass-statement.json")),
      { rules: ["pass-statement: rules/pass-statement.json does not exist"] },
    ],
    [
      "a document whose id differs from the listing",
      directory => editJson(join(directory, "rules", "pass-statement.json"), document => ({ ...document, id: "pass" })),
      { rules: ["pass-statement: rules/pass-statement.json has id pass"] },
    ],
    [
      "a rule id that is not lowercase letters, digits and dashes",
      directory => {
        editPassStatement(directory, rule => ({ ...rule, id: "valid:pass-statement" }));
        editJson(join(directory, "rules", "pass-statement.json"), document => ({ ...document, id: "valid:pass-statement" }));
      },
      {
        rules: ["pack.json: ✖ must be lowercase letters, digits and dashes\n  → at rules[1].id"],
        proof: ["pack.json does not parse; see check 1"],
        examples: ["pack.json does not parse; see check 1"],
      },
    ],
    [
      "a document not named for its id",
      directory => {
        renameSync(join(directory, "rules", "pass-statement.json"), join(directory, "rules", "pass.json"));
        editPassStatement(directory, rule => ({ ...rule, document: "rules/pass.json" }));
      },
      { rules: ["pass-statement: its document is rules/pass.json; name it rules/pass-statement.json"] },
    ],
    [
      "a candidate not named for its id",
      directory => {
        mkdirSync(join(directory, "candidates", "rules"), { recursive: true });
        writeFileSync(join(directory, "candidates", "rules", "pass.json"), readFileSync(join(directory, "rules", "pass-statement.json")));
      },
      { rules: ["candidates/rules/pass.json: has id pass-statement; name it candidates/rules/pass-statement.json"] },
    ],
    [
      // An underscore, not a namespace colon (eslint:no-alert): a Windows file name cannot hold a colon, so that file
      // could not exist there, and the id must fail the check on every platform.
      "a candidate whose id is not lowercase letters, digits and dashes, though its file is named for it",
      directory => {
        mkdirSync(join(directory, "candidates", "rules"), { recursive: true });
        writeJson(join(directory, "candidates", "rules", "no_alert.json"), { format: "rerail.policy/v1", id: "no_alert", description: "Avoid alert().", clauses: [] });
      },
      { rules: ["candidates/rules/no_alert.json: id no_alert is not lowercase letters, digits and dashes"] },
    ],
    [
      "a candidate with no id",
      directory => {
        mkdirSync(join(directory, "candidates", "rules"), { recursive: true });
        writeJson(join(directory, "candidates", "rules", "no-pass.json"), { format: "rerail.policy/v1", description: "Remove pass statements.", clauses: [] });
      },
      { rules: ["candidates/rules/no-pass.json: has no id"] },
    ],
    [
      "a candidate in an older document format",
      directory => {
        mkdirSync(join(directory, "candidates", "rules"), { recursive: true });
        writeJson(join(directory, "candidates", "rules", "no-pass.json"), { format: "earlier.policy/v1", id: "no-pass", description: "Remove pass statements.", checks: [] });
      },
      { rules: ["candidates/rules/no-pass.json: format is earlier.policy/v1; a rule document is rerail.policy/v1 or a conversation rule"] },
    ],
    [
      "a candidate outside a rules/ directory",
      directory => {
        mkdirSync(join(directory, "candidates"));
        writeFileSync(join(directory, "candidates", "pass-statement.json"), readFileSync(join(directory, "rules", "pass-statement.json")));
      },
      { rules: ["candidates/pass-statement.json: a candidate is in a rules/ directory; move it to candidates/rules/pass-statement.json"] },
    ],
    [
      "a probe port whose id is not its document's",
      directory => writeProbes(directory, { id: "probe-assert", policy: "rules/probe-assert-used.json" }),
      { rules: ["candidates/probes/conformance.json: port probe-assert scores candidates/probes/rules/probe-assert-used.json, whose id is probe-assert-used"] },
    ],
    [
      "a probe port whose document does not exist",
      directory => writeProbes(directory, { id: "probe-gone", policy: "rules/probe-gone.json" }),
      { rules: ["candidates/probes/conformance.json: port probe-gone scores candidates/probes/rules/probe-gone.json, which does not exist"] },
    ],
    [
      "a probe port whose id is not lowercase letters, digits and dashes",
      directory => writeProbes(directory, { id: "probe:assert-used", policy: "rules/probe-assert-used.json" }),
      { rules: [expect.stringMatching(/^candidates\/probes\/conformance\.json: ✖ rule ids are lowercase kebab-case\n {2}→ at rules\[0\]\.id$/u)] },
    ],
    [
      "a probe manifest that is not JSON",
      directory => {
        writeProbes(directory, { id: "probe-assert-used", policy: "rules/probe-assert-used.json" });
        writeFileSync(join(directory, "candidates", "probes", "conformance.json"), "{\n");
      },
      { rules: [expect.stringMatching(/^candidates\/probes\/conformance\.json: is not JSON: /u)] },
    ],
    [
      "a port whose id is not its document's",
      directory => {
        for (const file of ["conformance.json", "divergences.json"]) {
          writeFileSync(join(directory, file), readFileSync(join(directory, file), "utf8").replaceAll('"assert-used"', '"examplelint-assert-used"'));
        }
      },
      { rules: ["conformance.json: port examplelint-assert-used scores rules/assert-used.json, whose id is assert-used"] },
    ],
    [
      "a rule with neither examples nor a port entry",
      directory => editPassStatement(directory, ({ examples: _examples, ...rule }) => rule),
      { proof: ["pass-statement: no examples and no port entry in conformance.json"] },
    ],
    [
      "an own rule conformance.json lists that pack.json does not ship",
      directory => editJson(join(directory, "conformance.json"), conformance => ({ ...conformance, own: ["gone-rule"] })),
      { proof: ["conformance.json lists own rule gone-rule, which pack.json does not ship"] },
    ],
    [
      "an own rule that also has a port entry",
      directory => editJson(join(directory, "conformance.json"), conformance => ({ ...conformance, own: ["assert-used"] })),
      {
        ports: ["conformance.json: conformance.json: ✖ assert-used is listed as an own rule and also has a port entry"],
        proof: ["assert-used: no examples and no port entry in conformance.json"],
      },
    ],
    [
      "an own rule whose document sets violation.suppress, as a port moved into own would",
      ownSuppressingPassStatement,
      { proof: [expect.stringMatching(/^pass-statement: /u)] },
    ],
    [
      "a caught example that does not fire",
      directory => editPassStatement(directory, rule => ({ ...rule, examples: { caught: { path: "src/a.py", text: "x = 1\n" }, passes: { path: "src/a.py", text: "x = 2\n" } } })),
      { examples: ["pass-statement: the caught example (src/a.py) produces no PASS violation"] },
    ],
    [
      "a passes example that fires",
      directory => editPassStatement(directory, rule => ({ ...rule, examples: { caught: { path: "src/a.py", text: "pass\n" }, passes: { path: "src/a.py", text: "pass\n" } } })),
      { examples: ["pass-statement: the passes example (src/a.py) produces PASS"] },
    ],
    [
      "a candidate's caught example that does not fire",
      assertUsedCandidate(pair("x = 1\n", "x = 2\n")),
      { examples: ["assert-used: the caught example (src/a.py) produces no EX101 violation"] },
    ],
    [
      "a candidate's passes example that fires",
      assertUsedCandidate(pair("assert x\n", "assert y\n")),
      { examples: ["assert-used: the passes example (src/a.py) produces EX101"] },
    ],
    [
      "a ported rule's violation the recording lacks, outside divergences.json",
      directory => writeFileSync(join(directory, "divergences.json"), "[]\n"),
      { ports: ['assert-used (fixtures): 1 unexplained FP, first {"path":"asserts.py","line":5,"column":5}'] },
    ],
    [
      "a stale divergence",
      directory => {
        const path = join(directory, "divergences.json");
        writeJson(path, [
          ...z.array(z.unknown()).parse(JSON.parse(readFileSync(path, "utf8"))),
          { rule: "assert-used", source: "fixtures", path: "asserts.py", line: 3, kind: "upstream-wrong", evidence: "documented when Rerail missed this assert" },
        ]);
      },
      { ports: ["assert-used: stale divergence asserts.py:3 (upstream-wrong) explains nothing"] },
    ],
    [
      "a declared capability with neither a ported rule nor an exemption",
      directory => editJson(join(directory, "conformance.json"), pack => ({ ...pack, capabilities: ["syntax", "scope"] })),
      { ports: ["capability scope: no ported rule exercises it and it has no exemption"] },
    ],
    [
      "dependencies in package.json",
      directory => editJson(join(directory, "package.json"), manifest => ({ ...manifest, dependencies: { "left-pad": "1.3.0" } })),
      { package: ["package.json: has dependencies (left-pad); a pack has none"] },
    ],
    [
      "a package.json with no repository",
      directory => editJson(join(directory, "package.json"), ({ repository: _repository, ...manifest }) => manifest),
      { package: ['package.json: repository is missing, not {"type":"git","url":"git+https://github.com/neralabs/rerail.git","directory":"packs/valid"}'] },
    ],
    [
      "a repository directory that is not packs/<id>",
      directory => editJson(join(directory, "package.json"), manifest => ({ ...manifest, repository: { type: "git", url: "git+https://github.com/neralabs/rerail.git", directory: "packs/other" } })),
      {
        package: [
          'package.json: repository is {"type":"git","url":"git+https://github.com/neralabs/rerail.git","directory":"packs/other"}, not {"type":"git","url":"git+https://github.com/neralabs/rerail.git","directory":"packs/valid"}',
        ],
      },
    ],
    [
      "a restricted package",
      directory => editJson(join(directory, "package.json"), manifest => ({ ...manifest, publishConfig: { access: "restricted" } })),
      { package: ["package.json: publishConfig.access is restricted; a published pack is public"] },
    ],
    [
      "a package.json with no publishConfig",
      directory => editJson(join(directory, "package.json"), ({ publishConfig: _publishConfig, ...manifest }) => manifest),
      { package: ["package.json: publishConfig.access is missing; a published pack is public"] },
    ],
    [
      "private: false in package.json",
      directory => editJson(join(directory, "package.json"), manifest => ({ ...manifest, private: false })),
      { package: ["package.json: private is false; omit private for a published pack, so there is one way to say it"] },
    ],
    [
      "upstream/ in package.json files",
      directory => editJson(join(directory, "package.json"), manifest => ({ ...manifest, files: [...z.array(z.string()).parse(manifest.files), "upstream"] })),
      { package: ["package.json: files entry upstream publishes upstream, which is validation material"] },
    ],
    [
      "a licence that disagrees with licenses/",
      directory => editJson(join(directory, "package.json"), manifest => ({ ...manifest, license: "Apache-2.0" })),
      { package: ['package.json: license "Apache-2.0" names Apache-2.0; the pack carries Apache-2.0, MIT (Apache-2.0 and what licenses/*/UPSTREAM.md records)'] },
    ],
    [
      "README rule details for a rule pack.json does not list",
      directory => appendFileSync(join(directory, "README.md"), "\n### `assert-false`\n\nA candidate's details.\n"),
      { package: ["README.md: Rule details describes assert-false, which pack.json does not list; a candidate's details go in candidates/README.md"] },
    ],
    [
      "a README rule details heading that names no rule",
      directory => appendFileSync(join(directory, "README.md"), "\n### Shared notes\n\nDetails for no one rule.\n"),
      { package: ['README.md: the Rule details heading "Shared notes" names no rule'] },
    ],
    [
      "candidates/README.md rule details for a rule pack.json lists",
      directory => {
        mkdirSync(join(directory, "candidates"));
        writeFileSync(join(directory, "candidates", "README.md"), "# valid, candidates\n\n## Rule details\n\n### `pass-statement`\n\nA shipped rule's details.\n");
      },
      { package: ["candidates/README.md: Rule details describes pass-statement, which pack.json lists; a shipped rule's details go in README.md"] },
    ],
    [
      "a copied file once its glob is removed",
      directory => editUpstream(directory, text => text.replace(/^\| `upstream\/examplelint\/fixtures\/\*\*`.*\n/mu, "")),
      { licences: ["upstream/examplelint/fixtures/asserts.py is under upstream/<tool>/ but no licenses/*/UPSTREAM.md pattern covers it (copied) and its tool's UPSTREAM.md does not list it (Rerail's)"] },
    ],
    [
      "a glob that matches no file",
      directory => editUpstream(directory, text => `${text}| \`upstream/examplelint/tests/**\` | \`tests/\` | verbatim |\n`),
      { licences: ["licenses/examplelint/UPSTREAM.md: `upstream/examplelint/tests/**` matches no copied file"] },
    ],
    [
      // As ruff's licenses/pylint/UPSTREAM.md refuses its fixtures/pylint/: the pack mirrors upstream's layout.
      "a file under a not-copied glob",
      directory => {
        editUpstream(directory, text => `${text}\n- Not copied: \`tests/pylint/\` as \`upstream/examplelint/fixtures/pylint/**\` — a copyleft project, GPL-2.0-or-later\n`);
        mkdirSync(join(directory, "upstream", "examplelint", "fixtures", "pylint"));
        writeFileSync(join(directory, "upstream", "examplelint", "fixtures", "pylint", "a.py"), "assert e\n");
      },
      { licences: ["upstream/examplelint/fixtures/pylint/a.py matches `upstream/examplelint/fixtures/pylint/**`, which licenses/examplelint/UPSTREAM.md lists as not copied (tests/pylint/)"] },
    ],
    [
      "a not-copied line with no pack-path glob",
      directory => editUpstream(directory, text => `${text}\n- Not copied: \`tests/pylint/\` — a copyleft project, GPL-2.0-or-later\n`),
      { licences: ['licenses/examplelint/UPSTREAM.md: "Not copied: `tests/pylint/`" names no pack-path glob (`… as `<glob>``)'] },
    ],
    [
      "a not-copied line spelled otherwise",
      directory => editUpstream(directory, text => `${text}\n* Not Copied: \`tests/pylint/\` as \`upstream/examplelint/fixtures/pylint/**\` — a copyleft project, GPL-2.0-or-later\n`),
      { licences: ['licenses/examplelint/UPSTREAM.md: "* Not Copied: `tests/pylint/` as `upstream/examplelint/fixtures/pylint/**` — a copyleft project, GPL-2.0-or-later" is not a `- Not copied: `<prefix>` as `<glob>`` line'] },
    ],
    [
      // clean.py is the tool's authored file, so only the copied asserts.py is judged.
      "equal-length longest globs that disagree on copy kind",
      directory => editUpstream(directory, text => `${text}| \`upstream/examplelint/f*xtures/**\` | \`tests/*.py\` | adapted |\n`),
      {
        licences: [
          "upstream/examplelint/fixtures/asserts.py is covered by equal-length globs that disagree: licenses/examplelint/UPSTREAM.md: `upstream/examplelint/fixtures/**`, MIT, verbatim; licenses/examplelint/UPSTREAM.md: `upstream/examplelint/f*xtures/**`, MIT, adapted",
        ],
      },
    ],
    [
      "a glob with more than two **",
      directory => editUpstream(directory, text => `${text}| \`upstream/**/examplelint/**/fixtures/**\` | \`tests/*.py\` | verbatim |\n`),
      { licences: ["licenses/examplelint/UPSTREAM.md: glob `upstream/**/examplelint/**/fixtures/**` holds 3 `**`; a glob may hold at most 2"] },
    ],
    [
      "an UPSTREAM.md with no Source row",
      directory => editUpstream(directory, text => text.replace(/^\| https:.*\n/mu, "")),
      { licences: ["licenses/examplelint/UPSTREAM.md: no Source row (| <repository URL> | <tag> | <commit> | <licence> |)"] },
    ],
    [
      "an UPSTREAM.md whose Source row is truncated",
      directory => editUpstream(directory, text => text.replace(/^\| https:.*\n/mu, "| https://example.com/examplelint | `v1.0.0` |\n")),
      { licences: ["licenses/examplelint/UPSTREAM.md: Source row https://example.com/examplelint lacks a 40-hex commit and a licence (| <repository URL> | <tag> | <commit> | <licence> |)"] },
    ],
    [
      "an UPSTREAM.md whose Source row has an empty tag and a short commit",
      directory => editUpstream(directory, text => text.replace("| `v1.0.0` | `0000000000000000000000000000000000000000` |", "|  | `0000000` |")),
      { licences: ["licenses/examplelint/UPSTREAM.md: Source row https://example.com/examplelint lacks a tag and a 40-hex commit (| <repository URL> | <tag> | <commit> | <licence> |)"] },
    ],
    [
      "an UPSTREAM.md whose only repository-URL row is outside its Source section",
      directory => editUpstream(directory, text => text.replace("## Source", "## Elsewhere")),
      { licences: ["licenses/examplelint/UPSTREAM.md: no Source row (| <repository URL> | <tag> | <commit> | <licence> |)"] },
    ],
    [
      "a License: line that ANDs a licence off the allowlist",
      directory => editUpstream(directory, text => text.replace("License: MIT;", "License: MIT AND GPL-3.0-only;")),
      {
        package: ['package.json: license "Apache-2.0 AND MIT" names Apache-2.0, MIT; the pack carries Apache-2.0, GPL-3.0-only, MIT (Apache-2.0 and what licenses/*/UPSTREAM.md records)'],
        licences: ["licenses/examplelint/UPSTREAM.md: MIT AND GPL-3.0-only is not on the repository licence allowlist"],
      },
    ],
    [
      "a malformed License: expression",
      directory => editUpstream(directory, text => text.replace("License: MIT;", "License: (MIT OR Apache-2.0;")),
      {
        package: ['package.json: license "Apache-2.0 AND MIT" names Apache-2.0, MIT; licenses/examplelint/UPSTREAM.md records (MIT OR Apache-2.0, which is no SPDX expression'],
        licences: ["licenses/examplelint/UPSTREAM.md: (MIT OR Apache-2.0 is no SPDX expression"],
      },
    ],
    [
      "an authored file the tool's UPSTREAM.md does not list, outside every glob",
      directory => {
        writeFileSync(join(directory, "upstream", "examplelint", "UPSTREAM.md"), "# examplelint: files Rerail wrote\n");
        editUpstream(directory, text => text.replace("`upstream/examplelint/fixtures/**`", "`upstream/examplelint/fixtures/asserts.py`"));
      },
      { licences: ["upstream/examplelint/fixtures/clean.py is under upstream/<tool>/ but no licenses/*/UPSTREAM.md pattern covers it (copied) and its tool's UPSTREAM.md does not list it (Rerail's)"] },
    ],
    [
      "a description that names its tool and holds code",
      directory => editJson(join(directory, "rules", "pass-statement.json"), document => ({ ...document, description: "Port of Ruff's `PIE790`." })),
      {
        text: [
          "rules/pass-statement.json: description names an upstream tool: Port of Ruff's `PIE790`.",
          "rules/pass-statement.json: description holds code (backticks): Port of Ruff's `PIE790`.",
        ],
      },
    ],
    [
      "a rule with no description",
      directory => editJson(join(directory, "rules", "pass-statement.json"), ({ description: _description, ...document }) => document),
      { text: ["rules/pass-statement.json: has no description"] },
    ],
  ];

  it.each(cases)("fails %s", async (_name, change, expected) => {
    const validation = await validatePack(changed("valid", change));
    expect(failing(validation)).toEqual(expected);
    expect(validation.pass).toBe(false);
  });

  it("gives an own rule whose caught example does not fire and whose document sets violation.suppress its example failure as its reason", async () => {
    const validation = await validatePack(
      changed("valid", directory => {
        ownSuppressingPassStatement(directory);
        editPassStatement(directory, rule => ({ ...rule, examples: { caught: { path: "src/a.py", text: "x = 1\n" }, passes: { path: "src/a.py", text: "x = 2\n" } } }));
      }),
    );
    const caught = "pass-statement: the caught example (src/a.py) produces no PASS violation";
    expect(failing(validation)).toEqual({ proof: [expect.stringMatching(/^pass-statement: an own rule /u)], examples: [caught] });
    expect(validation.rules.find(rule => rule.id === "pass-statement")).toEqual({ id: "pass-statement", document: "rules/pass-statement.json", status: "failed", reason: caught });
  });

  it.each([
    ["MIT OR Apache-2.0", "Apache-2.0 AND MIT"],
    ["GPL-3.0-only OR MIT", "Apache-2.0 AND MIT"],
    ["(MIT OR GPL-3.0-only) AND Apache-2.0", "Apache-2.0 AND MIT"],
  ])("passes License: %s with the package's %s: it elects an alternative of the OR", async (licence, packageLicence) => {
    const validation = await validatePack(
      changed("valid", directory => {
        editUpstream(directory, text => text.replace("License: MIT;", `License: ${licence};`));
        editJson(join(directory, "package.json"), manifest => ({ ...manifest, license: packageLicence }));
      }),
    );
    expect(failing(validation)).toEqual({});
    expect(validation.pass).toBe(true);
  });

  it("passes a pack with a publish request staged: check 6 judges pack data where a pull lays it, not under publish/", async () => {
    const validation = await validatePack(
      changed("valid", directory => {
        const publish = join(directory, "upstream", "examplelint", "publish");
        mkdirSync(join(publish, "tests"), { recursive: true });
        writeFileSync(join(publish, "tests", "staged.py"), "pass\n");
        mkdirSync(join(publish, "samples", "repo-src-a.py-0123456789ab", "src"), { recursive: true });
        writeFileSync(join(publish, "samples", "repo-src-a.py-0123456789ab", "src", "a.py"), "pass\n");
      }),
    );
    expect(failing(validation)).toEqual({});
    expect(validation.pass).toBe(true);
  });

  it("passes a private pack with no publishConfig: npm never publishes it", async () => {
    const validation = await validatePack(
      changed("valid", directory => editJson(join(directory, "package.json"), ({ publishConfig: _publishConfig, ...manifest }) => ({ ...manifest, private: true }))),
    );
    expect(failing(validation)).toEqual({});
    expect(validation.pass).toBe(true);
  });

  it("passes a rule whatever its message says: messages are left to review", async () => {
    const message = `NEVER keep this pass (pass-statement); Rerail flags it.${" Remove it.".repeat(20)}`;
    const validation = await validatePack(
      changed("valid", directory => editJson(join(directory, "rules", "pass-statement.json"), document => ({
        ...document,
        clauses: (document.clauses as { violation: object }[]).map(clause => ({ ...clause, violation: { ...clause.violation, message } })),
      }))),
    );
    expect(failing(validation)).toEqual({});
    expect(validation.pass).toBe(true);
    expect(validation.rules.find(rule => rule.id === "pass-statement")?.status).toBe("ok");
  });

  describe("conversation rules", () => {
    const pushRule = (regex: string): Record<string, unknown> => ({
      id: "no-fixtures-push",
      mode: "steer",
      match: { field: "input.command", regex },
      sample: { source: "tool:*", boundary: "tool-call" },
      action: { content: "Leave pack data to the pull request that publishes it." },
      repeat: { mode: "always" },
    });
    const commands = { caught: { text: "npm run fixtures:push" }, passes: { text: "npm run fixtures:pull" } };
    /** `valid` shipping the conversation rule `no-fixtures-push` with `regex` and `examples`. */
    const shipping =
      (regex: string, examples: unknown = commands) =>
      (directory: string): void => {
        writeJson(join(directory, "rules", "no-fixtures-push.json"), pushRule(regex));
        editJson(join(directory, "pack.json"), pack => ({
          ...pack,
          rules: [...z.array(z.unknown()).parse(pack.rules), { id: "no-fixtures-push", document: "rules/no-fixtures-push.json", title: "No fixtures push", group: "Valid", examples }],
        }));
      };

    it("passes a pack shipping a conversation rule whose caught command fires it and passes command does not", async () => {
      const validation = await validatePack(changed("valid", shipping("\\bnpm\\s+run\\s+fixtures:push\\b")));
      expect(failing(validation)).toEqual({});
      expect(validation.rules.find(rule => rule.id === "no-fixtures-push")).toEqual({ id: "no-fixtures-push", document: "rules/no-fixtures-push.json", status: "ok" });
    });

    it("passes a conversation rule as a candidate", async () => {
      const validation = await validatePack(
        changed("valid", directory => {
          mkdirSync(join(directory, "candidates", "rules"), { recursive: true });
          writeJson(join(directory, "candidates", "rules", "no-fixtures-push.json"), pushRule("fixtures:push"));
        }),
      );
      expect(failing(validation)).toEqual({});
    });

    it("fails a conversation rule whose pattern the engine refuses", async () => {
      const validation = await validatePack(changed("valid", shipping("(?<=npm )run fixtures:push")));
      expect(failing(validation).rules).toEqual([expect.stringMatching(/^no-fixtures-push: rules\/no-fixtures-push\.json has a pattern the engine refuses at match\.regex: /u)]);
      expect(validation.rules.find(rule => rule.id === "no-fixtures-push")?.status).toBe("failed");
    });

    it("fails a conversation rule that is not one", async () => {
      const validation = await validatePack(
        changed("valid", directory => {
          shipping("fixtures:push")(directory);
          editJson(join(directory, "rules", "no-fixtures-push.json"), rule => ({ ...rule, mode: "shout" }));
        }),
      );
      expect(failing(validation).rules).toEqual([expect.stringMatching(/^no-fixtures-push: rules\/no-fixtures-push\.json is not a valid conversation rule: rule\.mode /u)]);
    });

    it("fails a caught command the rule does not fire on, and a passes command it does", async () => {
      const validation = await validatePack(changed("valid", shipping("fixtures:push", { caught: commands.passes, passes: commands.caught })));
      expect(failing(validation)).toEqual({
        examples: [
          "no-fixtures-push: the caught example does not fire the rule: npm run fixtures:pull",
          "no-fixtures-push: the passes example fires the rule: npm run fixtures:push",
        ],
      });
    });
  });

  describe("rules written in .rerail", () => {
    const ASSERT = "rr-sample-assert";
    /** Rewrites the text of the pack's `.rerail` rule `id`. */
    const editRule = (id: string, edit: (text: string) => string) => (directory: string): void => {
      const path = join(directory, "rules", `${id}.rerail`);
      writeFileSync(path, edit(readFileSync(path, "utf8")));
    };
    /** Rewrites rule `id`'s entry in pack.json. */
    const editEntry = (id: string, edit: (rule: Record<string, unknown>) => Record<string, unknown>) => (directory: string): void =>
      editJson(join(directory, "pack.json"), pack => ({
        ...pack,
        rules: z.array(z.record(z.string(), z.unknown())).parse(pack.rules).map(rule => (rule.id === id ? edit(rule) : rule)),
      }));
    const examples = (caught: unknown, passes: unknown) => (rule: Record<string, unknown>): Record<string, unknown> => ({ ...rule, examples: { caught, passes } });
    const passes = { path: "src/a.py", text: "x = 1\n" };
    const unparsed = "pack.json does not parse; see check 1";

    it("passes a pack of .rerail rules, one including the pack's own library file under rules/, one reading another file, every rule ok", { timeout: TIMEOUT }, async () => {
      const validation = await validatePack(join(FIXTURES, "rr-sample"));
      expect(failing(validation)).toEqual({});
      expect(validation.rules.map(({ id, status }) => [id, status])).toEqual([[ASSERT, "ok"], ["rr-sample-print-call", "ok"], ["rr-sample-deprecated-call", "ok"]]);
    });

    const rerailCases: [string, (directory: string) => void, Partial<Record<PackCheckName, unknown[]>>][] = [
      [
        "a .rerail file in rules/ that no rule lists or includes",
        directory => writeFileSync(join(directory, "rules", "lib", "unused.rerail"), "// read by no rule\n"),
        { rules: ["rules/lib/unused.rerail is not listed in pack.json"] },
      ],
      [
        "a rule the engine refuses",
        editRule(ASSERT, text => text.replace('kind(a, "assert_statement")', "no_such_relation(a)")),
        { rules: [expect.stringMatching(/^rr-sample-assert: rules\/rr-sample-assert\.rerail is refused by the engine: \S/u)] },
      ],
      [
        "a library file whose one including rule the engine refuses: the rule is reported, the file is not",
        editRule("rr-sample-print-call", text => `${text}\n.decl rr_sample_refused(x: number)\nrr_sample_refused(x) :- no_such_relation(x).\n`),
        { rules: [expect.stringMatching(/^rr-sample-print-call: rules\/rr-sample-print-call\.rerail is refused by the engine: \S/u)] },
      ],
      [
        "a rule whose .policy id is not its entry's",
        editRule(ASSERT, text => text.replace('.policy "rr-sample-assert"', '.policy "rr-sample-other"')),
        { rules: ["rr-sample-assert: rules/rr-sample-assert.rerail has id rr-sample-other"] },
      ],
      [
        "a rule on block mode",
        editRule(ASSERT, text => text.replace(".mode steer", ".mode block")),
        { rules: ["rr-sample-assert: rules/rr-sample-assert.rerail cannot ship in a pack yet: block mode is not supported yet for a .rerail rule; use steer or log"] },
      ],
      [
        "a rule pack.json starts on block mode",
        editEntry(ASSERT, rule => ({ ...rule, mode: "block" })),
        { rules: ["rr-sample-assert: rules/rr-sample-assert.rerail cannot ship in a pack yet: block mode is not supported yet for a .rerail rule; use steer or log"] },
      ],
      [
        "a rule that sets suppress and ports no tool",
        editRule(ASSERT, text => text.replace('runs with -O."\n', 'runs with -O."\n    suppress nosec "B101"\n')),
        {
          proof: ["rr-sample-assert: a violation sets suppress, and the rule ports no tool: give it a port entry in conformance.json, or drop the suppress lines"],
          package: ["package.json: rerail.core is not set to a release version, and Rerail runs the fixes, linters' comments, tool calls and parts of rr-sample-assert from 0.2.3; set rerail.core to 0.2.3 or later"],
        },
      ],
      [
        "a rule that offers a fix, in a pack that states an older core",
        directory => {
          editRule(ASSERT, text => text.replace('runs with -O."\n', 'runs with -O."\n    fix use_raise "Raise instead"\n').replace('.test ', 'use_raise(a) => replace(a, `raise AssertionError()`).\n\n.test '))(directory);
          editJson(join(directory, "package.json"), manifest => ({ ...manifest, rerail: { core: "0.2.1" } }));
        },
        { package: ["package.json: rerail.core is 0.2.1, and Rerail runs the fixes, linters' comments, tool calls and parts of rr-sample-assert from 0.2.3; set rerail.core to 0.2.3 or later"] },
      ],
      [
        "a package.json whose rerail.core is no release version",
        directory => editJson(join(directory, "package.json"), manifest => ({ ...manifest, rerail: { core: "0.2" } })),
        { package: [expect.stringMatching(/^package\.json: rerail: .*must be a release version, <major>\.<minor>\.<patch>/su)] },
      ],
      [
        "a rule with no .test block",
        editRule(ASSERT, text => text.slice(0, text.indexOf(".test "))),
        { proof: ["rr-sample-assert: has no .test block; a rule written in .rerail that ports no tool proves itself with at least one"] },
      ],
      [
        "a rule with no examples",
        editEntry(ASSERT, ({ examples: _examples, ...rule }) => rule),
        { proof: [`rr-sample-assert: no examples and no port entry in conformance.json`] },
      ],
      [
        "a caught example the rule does not catch",
        editEntry(ASSERT, examples(passes, passes)),
        { examples: ["rr-sample-assert: the caught example (src/a.py) produces no A001 finding"] },
      ],
      [
        "a caught example whose only finding is in a file it is read with",
        editEntry(ASSERT, examples({ ...passes, with: [{ path: "src/b.py", text: "assert x\n" }] }, passes)),
        { examples: ["rr-sample-assert: the caught example (src/a.py) produces no A001 finding"] },
      ],
      [
        "a passes example the rule catches",
        editEntry(ASSERT, examples({ path: "src/a.py", text: "assert x\n" }, { path: "src/a.py", text: "assert y\n" })),
        { examples: ["rr-sample-assert: the passes example (src/a.py) produces A001"] },
      ],
      [
        "an example outside the rule's scope",
        editEntry(ASSERT, examples({ path: "src/a.js", text: "assert x\n" }, passes)),
        { examples: ["rr-sample-assert: the caught example's path src/a.js is outside the rule's scope"] },
      ],
      [
        "a .test block that fails",
        editRule(ASSERT, text => text.replace('.expect A001 at "app/views.py":2', '.expect A001 at "app/views.py":3')),
        { examples: [expect.stringMatching(/^rr-sample-assert: its \.test asserts_are_reported \(line \d+\) fails: \S/u)] },
      ],
      [
        "an example read with its own file",
        editEntry(ASSERT, examples({ path: "src/a.py", text: "assert x\n", with: [{ path: "./src/a.py", text: "x = 1\n" }] }, passes)),
        { rules: [expect.stringContaining("is the example's own path")], proof: [unparsed], examples: [unparsed] },
      ],
      [
        "an example read with a file outside its repository",
        editEntry(ASSERT, examples({ path: "src/a.py", text: "assert x\n", with: [{ path: "../b.py", text: "x = 1\n" }] }, passes)),
        { rules: [expect.stringContaining("must stay inside the example's repository")], proof: [unparsed], examples: [unparsed] },
      ],
      [
        "an example whose own file is outside its repository",
        editEntry(ASSERT, examples({ path: "../../a.py", text: "assert x\n" }, passes)),
        { rules: [expect.stringContaining("must stay inside the example's repository")], proof: [unparsed], examples: [unparsed] },
      ],
      [
        "a description with code in it",
        editRule(ASSERT, text => text.replace("instead of asserting", "instead of `assert`")),
        { text: ["rules/rr-sample-assert.rerail: description holds code (backticks): Raise an exception instead of `assert`, since Python strips asserts when it runs with optimization."] },
      ],
    ];

    it.each(rerailCases)("fails %s", { timeout: TIMEOUT }, async (_name, change, expected) => {
      const validation = await validatePack(changed("rr-sample", change));
      expect(failing(validation)).toEqual(expected);
      expect(validation.pass).toBe(false);
    });

    it("fails a JSON rule whose example names files to be read with", async () => {
      const validation = await validatePack(changed("valid", editEntry("pass-statement", examples(
        { path: "src/a.py", text: "def f():\n    pass\n", with: [{ path: "src/b.py", text: "x = 1\n" }] },
        { path: "src/a.py", text: "def f():\n    return 1\n" },
      ))));
      expect(failing(validation).rules).toEqual([expect.stringContaining("with is for a rule written in .rerail")]);
    });

    // Check 5 judges the core range at core's version: the repository's own unless a case passes one, which the Release
    // pull request moves when it bumps core. The fixture's range starts at RERAIL_DOCUMENTS_SINCE, so check 5 passes it
    // at any version; these cases pass the version on each side of that release, so a bump changes none of them.
    const refusal = `package.json: the core range >=0.1.0-0 admits Rerail older than ${RERAIL_DOCUMENTS_SINCE}, which reads no rule written in .rerail (rr-sample-assert, rr-sample-print-call, rr-sample-deprecated-call); raise it to >=${RERAIL_DOCUMENTS_SINCE}-0`;
    /** A copy of the fixture whose core range admits every core, as a pack's did before it shipped a .rerail rule. */
    const admittingOlderCores = (): string =>
      changed("rr-sample", directory => editJson(join(directory, "package.json"), manifest => ({ ...manifest, peerDependencies: { "@neralabs/rerail": ">=0.1.0-0" } })));
    const fixture = (): string => join(FIXTURES, "rr-sample");
    const coreRangeCases: [string, () => string, string, Partial<Record<PackCheckName, string[]>>][] = [
      ["passes a range admitting older cores while core is before the release that first reads .rerail rules", admittingOlderCores, "0.2.0", {}],
      ["fails that range once core is at that release", admittingOlderCores, RERAIL_DOCUMENTS_SINCE, { package: [refusal] }],
      ["fails it at a later release too", admittingOlderCores, "1.0.0", { package: [refusal] }],
      ["passes the fixture's own range at that release", fixture, RERAIL_DOCUMENTS_SINCE, {}],
      ["passes the fixture's own range at a later release", fixture, "1.0.0", {}],
    ];

    it.each(coreRangeCases)("check 5 %s", { timeout: TIMEOUT }, async (_name, directory, coreVersion, expected) => {
      expect(failing(await validatePack(directory(), { coreVersion }))).toEqual(expected);
    });
  });

  describe("check 8: text", () => {
    it("reads no sentence end in an abbreviation or quoted text, and no tool name in a quoted value", () => {
      const document = { description: "Use field init shorthand, e.g. Point { x } for Point { x: x }, not 'eslint' style.", clauses: [] };
      expect(textFailures("rules/x.json", JSON.stringify(document))).toEqual([]);
    });
  });

  describe("check 7: manifest", () => {
    it("fails a pack.json without match, as a manifest failure besides check 1's schema failure", async () => {
      const validation = await validatePack(changed("valid", directory => editJson(join(directory, "pack.json"), ({ match: _match, ...pack }) => pack)));
      expect(failing(validation)).toEqual({
        rules: ["pack.json: ✖ Invalid input: expected object, received undefined\n  → at match"],
        proof: ["pack.json does not parse; see check 1"],
        examples: ["pack.json does not parse; see check 1"],
        manifest: ["pack.json has no match: set-up could never recommend this pack"],
      });
    });

    it("fails a pack core's generated pack list does not name, when it must be listed", async () => {
      const validation = await validatePack(join(FIXTURES, "valid"), { listed: true });
      expect(failing(validation)).toEqual({ manifest: ["src/engine/catalog/pack-list.generated.ts does not list valid; run npm run generate:packs"] });
    });

    it("passes a private pack core's generated pack list leaves out, since set-up must not fetch it from npm", async () => {
      const validation = await validatePack(changed("valid", directory => editJson(join(directory, "package.json"), manifest => ({ ...manifest, private: true }))), { listed: true });
      expect(failing(validation).manifest).toBeUndefined();
    });

    it("fails a private pack core's generated pack list names", async () => {
      const directory = join(dirname(changed("valid", () => {})), "python");
      cpSync(join(FIXTURES, "valid"), directory, { recursive: true });
      editJson(join(directory, "package.json"), manifest => ({ ...manifest, private: true }));
      const validation = await validatePack(directory, { listed: true });
      expect(failing(validation).manifest).toEqual([
        "src/engine/catalog/pack-list.generated.ts lists python, which is private: set-up would fetch it from npm, where it is never published; run npm run generate:packs",
      ]);
    });
  });

  it("marks the rule a failure belongs to", async () => {
    const validation = await validatePack(
      changed("valid", directory => writeFileSync(join(directory, "divergences.json"), "[]\n")),
    );
    expect(validation.rules.map(({ id, status }) => ({ id, status }))).toEqual([
      { id: "assert-used", status: "failed" },
      { id: "pass-statement", status: "ok" },
    ]);
  });

  it("passes a pack whose ESLint port honours ESLint's suppression comments", async () => {
    const validation = await validatePack(join(FIXTURES, "eslint-port"));
    expect(failing(validation)).toEqual({});
    expect(validation.rules).toEqual([{ id: "no-debugger", document: "rules/no-debugger.json", status: "ok" }]);
  });

  /** The eslint-port pack with its port's `suppress` removed, scored on a fixture with no directive to honour. */
  const withoutSuppress = (directory: string): void => {
    editJson(join(directory, "rules", "no-debugger.json"), document => ({
      ...document,
      clauses: z
        .array(z.looseObject({ violation: z.record(z.string(), z.unknown()) }))
        .parse(document.clauses)
        .map(({ violation: { suppress: _suppress, ...violation }, ...clause }) => ({ ...clause, violation })),
    }));
    writeFileSync(join(directory, "upstream", "eslint", "fixtures", "debugger.js"), "debugger;\n");
  };
  const exempted = (directory: string): void =>
    editJson(join(directory, "conformance.json"), pack => ({ ...pack, suppressionExemptions: [{ rule: "no-debugger", reason: "recorded before the port modelled eslint-disable comments" }] }));

  it("fails an ESLint port whose violation does not suppress its upstream rule", async () => {
    const validation = await validatePack(changed("eslint-port", withoutSuppress));
    expect(failing(validation)).toEqual({
      ports: [
        "no-debugger: rules/no-debugger.json reports eslint's no-debugger without suppress.eslint.rules naming it (clause debugger-statement), so the comments that silence no-debugger are ignored; add it, or exempt the port in suppressionExemptions with a reason",
      ],
    });
    expect(validation.rules.map(({ id, status }) => ({ id, status }))).toEqual([{ id: "no-debugger", status: "failed" }]);
  });

  it("passes a port without suppress that conformance.json exempts with a reason", async () => {
    const validation = await validatePack(
      changed("eslint-port", directory => {
        withoutSuppress(directory);
        exempted(directory);
      }),
    );
    expect(failing(validation)).toEqual({});
  });

  it("fails a stale suppression exemption, for a port that suppresses its upstream rule", async () => {
    const validation = await validatePack(changed("eslint-port", exempted));
    expect(failing(validation)).toEqual({ ports: ["no-debugger: stale suppression exemption: every violation of rules/no-debugger.json names no-debugger in suppress.eslint.rules"] });
  });

  it("fails a port whose violation carries suppress.oxlint without suppress.eslint", async () => {
    const validation = await validatePack(
      changed("eslint-port", directory =>
        editJson(join(directory, "rules", "no-debugger.json"), document => ({
          ...document,
          clauses: z
            .array(z.looseObject({ violation: z.record(z.string(), z.unknown()) }))
            .parse(document.clauses)
            .map(clause => ({ ...clause, violation: { ...clause.violation, suppress: { oxlint: { rules: ["no-debugger"] } } } })),
        })),
      ),
    );
    expect(failing(validation)).toEqual({
      ports: [
        "no-debugger: rules/no-debugger.json reports eslint's no-debugger without suppress.eslint.rules naming it (clause debugger-statement), so the comments that silence no-debugger are ignored; add it, or exempt the port in suppressionExemptions with a reason",
        "no-debugger: rules/no-debugger.json carries suppress.eslint and suppress.oxlint on different violations (clause debugger-statement); Oxlint reads eslint-disable comments too, so both go on the same violations",
      ],
    });
  });

  it("fails a port whose suppress.eslint lacks the Biome rule the same as its ESLint rule, or that carries suppress.biome alone", async () => {
    const suppressing = (suppress: Record<string, unknown>) => (directory: string) =>
      editJson(join(directory, "rules", "no-debugger.json"), document => ({
        ...document,
        clauses: z
          .array(z.looseObject({ violation: z.record(z.string(), z.unknown()) }))
          .parse(document.clauses)
          .map(clause => ({ ...clause, violation: { ...clause.violation, suppress } })),
      }));
    const eslint = { rules: ["no-debugger"] };
    const oxlint = { rules: ["no-debugger"] };
    const missing = {
      ports: [
        "no-debugger: rules/no-debugger.json carries suppress.eslint without suppress.biome naming lint/suspicious/noDebugger (clause debugger-statement), the Biome 2.5.15 rule the same as the ESLint rule it names, so the biome-ignore comments that silence it are ignored; run scripts/generate/packs/biome-suppression.mjs",
      ],
    };
    expect(failing(await validatePack(changed("eslint-port", suppressing({ eslint, oxlint }))))).toEqual(missing);
    const otherRule = suppressing({ eslint, oxlint, biome: { rules: ["lint/suspicious/noConsole"] } });
    expect(failing(await validatePack(changed("eslint-port", otherRule)))).toEqual(missing);
    const alone = await validatePack(changed("eslint-port", suppressing({ biome: { rules: ["lint/suspicious/noDebugger"] } })));
    expect(failing(alone)).toEqual({
      ports: [
        // The fixture's eslint-disable comments no longer silence the port: its recording disagrees.
        'no-debugger (fixtures): 2 unexplained FP, first {"path":"debugger.js","line":2,"column":1}',
        "no-debugger: rules/no-debugger.json reports eslint's no-debugger without suppress.eslint.rules naming it (clause debugger-statement), so the comments that silence no-debugger are ignored; add it, or exempt the port in suppressionExemptions with a reason",
        "no-debugger: rules/no-debugger.json carries suppress.biome without suppress.eslint (clause debugger-statement); a port names the Biome rules the same as the ESLint rule it names",
      ],
    });
  });

  it("asks no suppress.biome of a port whose query language does not honour Biome's comments", async () => {
    // Vue's registry entry honours eslint alone: a Vue query, over the component's script program
    // too, refuses suppress.biome.
    const vue = (directory: string) =>
      editJson(join(directory, "rules", "no-debugger.json"), document => ({
        ...document,
        clauses: z
          .array(z.looseObject({ forbid: z.looseObject({ ast: z.looseObject({}) }), violation: z.record(z.string(), z.unknown()) }))
          .parse(document.clauses)
          .map(clause => ({
            ...clause,
            forbid: { ...clause.forbid, ast: { ...clause.forbid.ast, language: "vue", embedded: "script-block" } },
            violation: { ...clause.violation, suppress: { eslint: { rules: ["no-debugger"] } } },
          })),
      }));
    const validation = await validatePack(changed("eslint-port", vue));
    // The fixtures are .js files, which a Vue query does not read; nothing asks for suppress.biome.
    expect(failing(validation)).toEqual({
      ports: [
        'no-debugger (fixtures): 1 unexplained FN, first {"path":"debugger.js","line":1,"column":1}',
        "no-debugger (fixtures): 0 TP and no examples in pack.json; nothing shows it catches anything",
      ],
    });
  });
});

// The Release pull request bumps core to the release that reads heldOff; from then a pack holding a rule off must leave
// older cores out, or they drop it whole as invalid. Before then this checkout's core has to keep loading it.
describe("heldOffRangeFailure", () => {
  const held = ["ruff-b009-get-attr-with-constant"];

  it.each([
    ["a core before the release that reads heldOff passes the old range", ">=0.1.0-0", held, "0.1.4", false],
    ["the release that reads it fails a range admitting older cores", ">=0.1.0-0", held, HELD_OFF_SINCE, true],
    ["a prerelease of it fails it too", ">=0.1.0-0", held, `${HELD_OFF_SINCE}-next.0`, true],
    ["a later release fails it too", ">=0.1.0-0", held, "1.0.0", true],
    ["a range starting at its prereleases passes", `>=${HELD_OFF_SINCE}-0`, held, HELD_OFF_SINCE, false],
    ["a range starting at the release passes", `>=${HELD_OFF_SINCE}`, held, HELD_OFF_SINCE, false],
    ["a pack holding no rule off passes", ">=0.1.0-0", [], HELD_OFF_SINCE, false],
  ])("%s", (_, range, heldOff, core, fails) => {
    expect(heldOffRangeFailure(range, heldOff, core) !== undefined).toBe(fails);
  });

  it("names the held-off rules and the range to raise to", () => {
    expect(heldOffRangeFailure(">=0.1.0-0", held, HELD_OFF_SINCE)).toBe(
      `package.json: the core range >=0.1.0-0 admits Rerail older than ${HELD_OFF_SINCE}, which refuses heldOff (ruff-b009-get-attr-with-constant); raise it to >=${HELD_OFF_SINCE}-0`,
    );
  });
});

// A language core first reads in a later release is the same hazard as heldOff: an older core refuses the rule document
// and drops the pack whole, so from that release on the pack's core range leaves older cores out.
describe("languageRangeFailure", () => {
  const since = LANGUAGE_SINCE.get("java")!;

  it.each([
    ["a core before the release that reads Java passes the old range", ">=0.1.0-0", ["python", "java"], "0.1.4", false],
    ["the release that reads it fails a range admitting older cores", ">=0.1.0-0", ["python", "java"], since, true],
    ["a prerelease of it fails it too", ">=0.1.0-0", ["java"], `${since}-next.0`, true],
    ["a later release fails it too", ">=0.1.0-0", ["java"], "1.0.0", true],
    ["a range starting at its prereleases passes", `>=${since}-0`, ["java"], since, false],
    ["a range starting at the release passes", `>=${since}`, ["java"], since, false],
    ["a pack whose rules are all in languages every core reads passes", ">=0.1.0-0", ["python", "typescript", "vue"], since, false],
  ])("%s", (_, range, languages, core, fails) => {
    expect(languageRangeFailure(range, languages, core) !== undefined).toBe(fails);
  });

  it("names the language and the range to raise to", () => {
    expect(languageRangeFailure(">=0.1.0-0", ["java", "python"], since)).toBe(
      `package.json: the core range >=0.1.0-0 admits Rerail older than ${since}, which reads no java rule; raise it to >=${since}-0`,
    );
  });
});

// An ast rule key core first reads in a later release is the same hazard again: an older core refuses the rule document
// and drops the pack whole.
describe("ruleKeyRangeFailure", () => {
  const since = RULE_KEY_SINCE.get("stored")!;

  it.each([
    ["a core before the release that reads stored passes the old range", ">=0.1.0-0", ["stored"], "0.1.5", false],
    ["the release that reads it fails a range admitting older cores", ">=0.1.0-0", ["stored"], since, true],
    ["a prerelease of the release that reads filePath fails it too", ">=0.1.0-0", ["filePath"], `${RULE_KEY_SINCE.get("filePath")}-next.0`, true],
    ["a later release fails it too", ">=0.1.0-0", ["stored"], "1.0.0", true],
    ["a range starting at its prereleases passes", `>=${since}-0`, ["stored"], since, false],
    ["a range starting at the release passes", `>=${since}`, ["stored"], since, false],
    ["a pack whose ast rules use no key added since passes", ">=0.1.0-0", [], since, false],
  ])("%s", (_, range, ruleKeys, core, fails) => {
    expect(ruleKeyRangeFailure(range, ruleKeys, core) !== undefined).toBe(fails);
  });

  it("names the keys and the range to raise to", () => {
    expect(ruleKeyRangeFailure(">=0.1.0-0", ["filePath", "stored"], since)).toBe(
      `package.json: the core range >=0.1.0-0 admits Rerail older than ${since}, which reads no ast rule using \`filePath\` or \`stored\`; raise it to >=${since}-0`,
    );
  });
});

// A pack whose .rerail rules need engine work newer than the release that first reads one states that core, rerail.core
// (decision 0720): the same hazard once core is at it.
describe("statedCoreRangeFailure", () => {
  it.each([
    ["a core before the stated one passes the old range", ">=0.2.1-0", "0.2.3", "0.2.2", false],
    ["the stated release fails a range admitting older cores", ">=0.2.1-0", "0.2.3", "0.2.3", true],
    ["a range starting at its prereleases passes", ">=0.2.3-0", "0.2.3", "0.2.4", false],
    ["a pack that states no core passes", ">=0.2.1-0", undefined, "0.2.4", false],
  ])("%s", (_, range, stated, core, fails) => {
    expect(statedCoreRangeFailure(range, stated, core) !== undefined).toBe(fails);
  });

  it("names the stated core and the range to raise to", () => {
    expect(statedCoreRangeFailure(">=0.2.1-0", "0.2.3", "0.2.3")).toBe(
      "package.json: the core range >=0.2.1-0 admits Rerail older than 0.2.3, which rerail.core says its rules need; raise it to >=0.2.3-0",
    );
  });
});

// The Release pull request raises a pack's core range with the same rule check 5 judges it by (scripts/release/core.mjs): the
// range it writes must pass both checks, for every pack an older core refuses.
describe("the core range the release writes", () => {
  const floors = packs.flatMap(id => {
    const directory = join(PACKS, id);
    const packJson: unknown = JSON.parse(readFileSync(join(directory, "pack.json"), "utf8"));
    const heldOff = heldOffRules(packJson);
    const languages = shippedLanguages(directory);
    const ruleKeys = shippedRuleKeys(directory);
    const rerail = rerailRules(packJson);
    const dimensioned = dimensionedRules(packJson);
    const floor = coreFloor(heldOff, languages, ruleKeys, rerail, dimensioned);
    return floor === undefined ? [] : [{ id, heldOff, languages, ruleKeys, rerail, dimensioned, floor }];
  });

  // Every pack that ships code rules ships them in .rerail, so each is due; none ships a JSON rule, so no ast rule key holds one back.
  it("is due for the packs holding a rule off, shipping a rule in a language or with an ast rule key added since, shipping a .rerail rule, or giving rules dimensions", () => {
    const shipping = [
      "alembic", "blade", "celery", "complexity", "django", "drf", "fastapi", "javascript", "next", "node", "php", "postgres-migrations", "prisma",
      "pydantic", "pytest", "python", "python-practice", "python-security", "react", "rerail", "rust", "sql", "sqlalchemy", "tanstack-query",
      "typescript", "vue",
    ];
    expect(floors.map(({ id }) => id)).toEqual(shipping);
    expect(floors.filter(({ rerail }) => rerail.length > 0).map(({ id }) => id)).toEqual(shipping);
    expect(floors.filter(({ ruleKeys }) => ruleKeys.length > 0).map(({ id, ruleKeys }) => [id, ruleKeys])).toEqual([]);
  });

  it.each(floors)("passes check 5's range checks for pack $id at the release that first loads it", ({ heldOff, languages, ruleKeys, rerail, dimensioned, floor }) => {
    const failures = (range: string): (string | undefined)[] => [
      heldOffRangeFailure(range, heldOff, floor),
      languageRangeFailure(range, languages, floor),
      ruleKeyRangeFailure(range, ruleKeys, floor),
      rerailRangeFailure(range, rerail, floor),
      dimensionsRangeFailure(range, dimensioned, floor),
    ];
    expect(failures(">=0.1.0-0").some(failure => failure !== undefined)).toBe(true);
    expect(failures(raisedCoreRange(floor))).toEqual([undefined, undefined, undefined, undefined, undefined]);
  });
});

describe("packedFileFailures", () => {
  const files = ["pack.json", "rules", "licenses", "LICENSE", "NOTICE", "README.md"];

  it("passes package.json and everything files publishes, nested directories included", () => {
    expect(packedFileFailures(files, ["package.json", "pack.json", "rules/a.json", "licenses/tool/UPSTREAM.md", "LICENSE", "NOTICE", "README.md"])).toEqual([]);
  });

  it("fails an entry files does not publish", () => {
    expect(packedFileFailures(files, ["pack.json", "CHANGELOG.md", "docs/notes.md"])).toEqual([
      "CHANGELOG.md: package.json files does not publish it",
      "docs/notes.md: package.json files does not publish it",
    ]);
  });

  it("passes a directory a pack adds to files, such as docs/", () => {
    expect(packedFileFailures([...files, "docs"], ["docs/notes.md"])).toEqual([]);
  });

  it("passes files under a folder a glob entry matches, which npm publishes whole", () => {
    expect(packedFileFailures(["pack.json", "rules/*"], ["pack.json", "rules/a.json", "rules/group/b.json"])).toEqual([]);
  });

  it("fails validation material even when files publishes it", () => {
    expect(packedFileFailures(["*", "upstream", "candidates"], ["conformance.json", "divergences.json", "upstream/tool/fixtures/a.py", "candidates/rules/x.json", "pack.json"])).toEqual([
      "candidates/rules/x.json: validation material, never published",
      "conformance.json: validation material, never published",
      "divergences.json: validation material, never published",
      "upstream/tool/fixtures/a.py: validation material, never published",
    ]);
  });
});

/** The pack that measures rather than ports a linter: it counts like lizard, so it claims no equivalence. */
const MEASURE_PACK = "complexity";

describe("a pack's covers line, the dashboard's description of it", () => {
  const ROOT = fileURLToPath(new URL("../../../", import.meta.url));
  const gated = Map.groupBy(gatedToolPacks(ROOT), ({ pack }) => pack);

  it.each([...gated.keys()])("for %s names every tool version it matches, and opens with the equivalence it claims", pack => {
    const covers = z.object({ covers: z.string() }).parse(JSON.parse(readFileSync(join(PACKS, pack, "pack.json"), "utf8"))).covers;
    const versions = gated.get(pack)!.map(({ tool }) => readGatesManifest(ROOT, pack, tool).upstream.version);
    expect(versions.filter(version => !covers.includes(version)), covers).toEqual([]);
    expect(covers.startsWith("Linter-equivalent to ")).toBe(pack !== MEASURE_PACK);
  });
});
