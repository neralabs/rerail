import { mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import {
  canonicalLocalShards,
  matchingShards,
  SHARD_MAX_GROUPS,
  SHARD_MAX_RULES,
  SHARD_THRESHOLD,
  tier1GroupCap,
} from "../../../src/engine/rr/rr-local-shards.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const tempDirs: string[] = [];

afterEach(async () => {
  while (tempDirs.length > 0) await removeFolder(tempDirs.pop()!);
});

function tempDir(prefix: string): string {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  tempDirs.push(dir);
  return dir;
}

function makeRule(
  dir: string,
  id: string,
  options: {
    language?: string | null;
    include?: string[];
    exclude?: string[];
    includes?: string[];
  } = {},
): RerailRuleEntry {
  // An include named after a rule must not overwrite the policy or count as its own source.
  const policyPath = join(dir, `rule-${id}.rerail`);
  writeFileSync(policyPath, `.policy "${id}" revision 1\n`);
  const includeFiles = (options.includes ?? []).map(name => {
    const filePath = join(dir, name);
    writeFileSync(filePath, `// ${name}\n`);
    return { path: filePath, sha256: `sha:${name}` };
  });
  return {
    id,
    fileLocal: true,
    documents: [{
      path: policyPath,
      scope: { include: options.include ?? [], exclude: options.exclude ?? [], text: [] },
      language: options.language === undefined ? "python" : options.language,
    }],
    files: [{ path: policyPath, sha256: `sha:${id}` }, ...includeFiles],
    config: null,
    placement: [{ folder: "", mode: "steer" }],
    provenance: {
      ruleId: id,
      revision: 1,
      payloadHash: `h:${id}`,
      source: { kind: "pack", id: "python", packId: "python" },
      repositoryKey: "repo",
      checkoutPath: dir,
      placement: [],
    },
  };
}

describe("canonicalLocalShards", () => {
  it("leaves small rule sets unsharded up to SHARD_THRESHOLD", () => {
    const dir = tempDir("rr-shards-small-");
    const rules = Array.from({ length: SHARD_THRESHOLD }, (_, i) => makeRule(dir, `r-${i}`));
    expect(canonicalLocalShards(rules)).toBeUndefined();
  });

  it("partitions large rule sets into canonical shards by language, scope family, and include groups", () => {
    const dir = tempDir("rr-shards-large-");
    const core = "core.rerail";
    const rules: RerailRuleEntry[] = [
      // Tier 0 (only implicit common prelude core.rerail), including one rule with exclude tests/**
      makeRule(dir, "bandit-b101-assert-used", { exclude: ["tests/**"], includes: [core] }),
      makeRule(dir, "no-inc-other", { includes: [core] }),
      // One large shared #include group (30 rules) kept intact in one shard
      ...Array.from({ length: 30 }, (_, i) => makeRule(dir, `sec-${String(i).padStart(2, "0")}`, { includes: [core, "security.rerail"] })),
      // Sixteen distinct small #include groups (2 rules each = 32 rules): must split across shards by SHARD_MAX_GROUPS
      ...Array.from({ length: 16 }, (_, g) =>
        Array.from({ length: 2 }, (_, i) => makeRule(dir, `grp-${g}-${i}`, { includes: [core, `lib-${g}.rerail`] })),
      ).flat(),
      // .pyi-only rules: must separate into secondary scope family so .py edits never compile/run them
      ...Array.from({ length: 4 }, (_, i) => makeRule(dir, `pyi-${i}`, { include: ["**/*.pyi"], includes: [core, "typing.rerail"] })),
      // Another language rule: separated from Python shards
      makeRule(dir, "ts-complexity", { language: "typescript", includes: [core, "ecma.rerail"] }),
    ];

    const shards = canonicalLocalShards(rules);
    expect(shards).toBeDefined();

    // Conservation: every rule appears in exactly one shard.
    const allIds = shards!.flatMap(shard => shard.rules.map(rule => rule.id)).sort();
    expect(allIds).toEqual(rules.map(rule => rule.id).sort());

    // Tier 0 standalone shard comes first and holds both prelude-only Python rules (including exclude tests/**).
    expect(shards![0]!.tier).toBe(0);
    expect(shards![0]!.rules.map(r => r.id)).toEqual(["bandit-b101-assert-used", "no-inc-other"]);

    // Shared 30-rule security.rerail group stays intact in a single shard.
    const securityShards = shards!.filter(shard => shard.rules.some(r => r.id.startsWith("sec-")));
    expect(securityShards).toHaveLength(1);
    expect(securityShards[0]!.rules.filter(r => r.id.startsWith("sec-"))).toHaveLength(30);

    // Every shard obeys both SHARD_MAX_RULES and SHARD_MAX_GROUPS.
    for (const shard of shards!) {
      expect(shard.rules.length).toBeLessThanOrEqual(SHARD_MAX_RULES);
      const distinctIncludes = new Set(shard.rules.map(r => r.files.slice(r.documents.length).map(f => f.path).sort().join("\0")));
      expect(distinctIncludes.size).toBeLessThanOrEqual(SHARD_MAX_GROUPS);
    }

    // src/a.py and tests/test_a.py select the EXACT SAME canonical shard keys (zero cache thrash),
    // skip .pyi-only and typescript shards, while matching rules omit bandit-b101 for tests/test_a.py.
    const srcMatched = matchingShards(shards!, ["src/a.py"]);
    const testMatched = matchingShards(shards!, ["tests/test_a.py"]);
    expect(srcMatched.map(entry => entry.shard.key)).toEqual(testMatched.map(entry => entry.shard.key));
    expect(srcMatched.every(entry => !entry.shard.rules.some(r => r.id.startsWith("pyi-") || r.id === "ts-complexity"))).toBe(true);
    expect(srcMatched[0]!.matching.map(r => r.id)).toContain("bandit-b101-assert-used");
    expect(testMatched[0]!.matching.map(r => r.id)).not.toContain("bandit-b101-assert-used");

    // types/stub.pyi includes the .pyi-only shard too.
    const pyiMatched = matchingShards(shards!, ["types/stub.pyi"]);
    expect(pyiMatched.some(entry => entry.shard.rules.some(r => r.id.startsWith("pyi-")))).toBe(true);
  });

  it("caps distinct #include groups per shard to keep medium packs fast across workers without exploding large packs", () => {
    const dir = tempDir("rr-shards-groups-");
    // The medium pack spreads its 25 groups over more workers than filling each shard to the large-pack limit.
    const mediumRules: RerailRuleEntry[] = [
      ...Array.from({ length: 5 }, (_, i) => makeRule(dir, `t0-${i}`, { language: "typescript" })),
      ...Array.from({ length: 13 }, (_, i) => makeRule(dir, `g0-${i}`, { language: "typescript", includes: ["lib-0.rerail"] })),
      ...Array.from({ length: 7 }, (_, i) => makeRule(dir, `g1-${i}`, { language: "typescript", includes: ["lib-1.rerail"] })),
      ...Array.from({ length: 6 }, (_, i) => makeRule(dir, `g2-${i}`, { language: "typescript", includes: ["lib-2.rerail"] })),
      ...Array.from({ length: 4 }, (_, i) => makeRule(dir, `g3-${i}`, { language: "typescript", includes: ["lib-3.rerail"] })),
      ...Array.from({ length: 30 }, (_, i) => makeRule(dir, `solo-${i}`, { language: "typescript", includes: [`solo-${i % 21}.rerail`] })),
    ];
    const groupsOf = (shard: { readonly rules: readonly RerailRuleEntry[] }) =>
      new Set(shard.rules.map(r => r.files.slice(r.documents.length).map(f => f.path).sort().join("\0"))).size;
    const medTier1 = canonicalLocalShards(mediumRules)!.filter(s => s.tier === 1);
    expect(medTier1.length).toBeGreaterThan(Math.ceil(25 / SHARD_MAX_GROUPS));
    // Allow a different spread, but not more than ten cold compiles for this pack.
    expect(medTier1.length).toBeLessThanOrEqual(10);

    // Large 220-rule pack with 50 distinct #include groups in 217 rules (like Python): each shard takes at most the
    // module's cap of groups, and the pack needs no more shards than that cap and the rule cap force together.
    const largeRules: RerailRuleEntry[] = [
      ...Array.from({ length: 3 }, (_, i) => makeRule(dir, `pt0-${i}`)),
      ...Array.from({ length: 120 }, (_, i) => makeRule(dir, `big-${i}`, { includes: [`big-${i % 3}.rerail`] })),
      ...Array.from({ length: 97 }, (_, i) => makeRule(dir, `sm-${i}`, { includes: [`sm-${i % 47}.rerail`] })),
    ];
    const largeTier1 = canonicalLocalShards(largeRules)!.filter(s => s.tier === 1);
    expect(largeTier1.map(groupsOf).filter(groups => groups > tier1GroupCap(50, 217))).toEqual([]);
    expect(largeTier1.length).toBeLessThanOrEqual(Math.ceil(50 / tier1GroupCap(50, 217)) + Math.ceil(217 / SHARD_MAX_RULES));
  });
});
