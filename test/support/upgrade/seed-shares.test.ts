/** The files that share `rerail migrate`'s seeded properties (`seed-shares.ts`) run every seed once between them. */
import { readdirSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";
import { upgradeSeeds } from "./random.js";
import { CRASH, NO_LOSS, seedShare, type SharedProperty } from "./seed-shares.js";

const PROPERTIES = [NO_LOSS, CRASH];
const shares = (property: SharedProperty): number[][] => Array.from({ length: property.files }, (_, at) => seedShare(property, at + 1));

afterEach(() => {
  vi.unstubAllEnvs();
});

describe("the files that share rerail migrate's seeded properties", () => {
  it("run each seed once, one file of test/upgrade/ for each share", () => {
    const files = readdirSync(new URL("../../upgrade/", import.meta.url)).filter(file => /^migrate-properties-(crash-)?\d+\.test\.ts$/u.test(file));
    const named = PROPERTIES.flatMap(property => Array.from({ length: property.files }, (_, at) => property.file(at + 1)));
    expect(new Set(files)).toEqual(new Set(named));
    for (const property of PROPERTIES) expect(shares(property).flat().sort((a, b) => a - b)).toEqual(upgradeSeeds(property.seeds));
  });

  it("run a seed RERAIL_UPGRADE_SEEDS names alone, in one file", () => {
    vi.stubEnv("RERAIL_UPGRADE_SEEDS", "7-7");
    expect(shares(NO_LOSS)).toEqual([[], [7], []]);
    expect(shares(CRASH)).toEqual([[], [7]]);
  });
});
