/**
 * Share 1 of the rerail pack's drafted-case suite (`test/cli/rerail-pack/support/rerail-pack-share.ts`), plus the
 * partition check ensuring every rule in `packs/rerail/pack.json` is tested in exactly one share file.
 */
import { readdirSync } from "node:fs";
import { dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { compareDeterministicStrings } from "../../../src/engine/index.js";
import { describeRerailPackShare, RERAIL_PACK_CASE_SHARES, rerailPackCaseFile, rerailPackCaseShare, rerailPackRules } from "./support/rerail-pack-share.js";

describe("rerail pack rules on their cases", () => {
  it("lists rules and partitions them across the share files, each once", () => {
    expect(rerailPackRules.length).toBeGreaterThan(0);
    const files = readdirSync(dirname(fileURLToPath(import.meta.url))).filter(entry => entry.endsWith(".test.ts"));
    const shares = files.map(file => rerailPackCaseShare(rerailPackCaseFile(new URL(file, import.meta.url).href)).map(rule => rule.id));
    expect(files.sort(compareDeterministicStrings)).toEqual(Array.from({ length: RERAIL_PACK_CASE_SHARES }, (_, at) => `share-${at + 1}.test.ts`).sort(compareDeterministicStrings));
    expect(shares.flat().sort(compareDeterministicStrings)).toEqual(rerailPackRules.map(rule => rule.id).sort(compareDeterministicStrings));
  });
});

describeRerailPackShare(rerailPackCaseFile(import.meta.url));
