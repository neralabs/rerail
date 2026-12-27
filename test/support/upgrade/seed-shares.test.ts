/** The files that share `rerail migrate`'s seeded properties (`seed-shares.ts`) hold every seed once between their shares. */
import { readdirSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";
import { upgradeSeeds } from "./random.js";
import { CRASH, fileSeeds, NO_LOSS, type SharedProperty } from "./seed-shares.js";

const PROPERTIES = [NO_LOSS, CRASH];
const UPGRADE = new URL("../../upgrade/", import.meta.url);
/** The seeds each file of `property` runs, as each file asks for them by its own URL. */
const shares = (property: SharedProperty): number[][] => Array.from({ length: property.files }, (_, at) => fileSeeds(property, new URL(property.file(at + 1), UPGRADE).href));

afterEach(() => {
  vi.unstubAllEnvs();
});

describe("the files that share rerail migrate's seeded properties", () => {
  it("give each seed to one share, one file of test/upgrade/ for each share", () => {
    const files = readdirSync(UPGRADE).filter(file => /^migrate-properties-(crash-)?\d+\.test\.ts$/u.test(file));
    const named = PROPERTIES.flatMap(property => Array.from({ length: property.files }, (_, at) => property.file(at + 1)));
    expect(new Set(files)).toEqual(new Set(named));
    for (const property of PROPERTIES) expect(shares(property).flat().sort((a, b) => a - b)).toEqual(upgradeSeeds(property.seeds));
  });

  it("run a seed RERAIL_UPGRADE_SEEDS names alone, in one file", () => {
    vi.stubEnv("RERAIL_UPGRADE_SEEDS", "7-7");
    expect(shares(NO_LOSS)).toEqual([[], [7], []]);
    expect(shares(CRASH)).toEqual([[], [], [], [7]]);
  });

  it("refuse a file whose name is none of its property's files", () => {
    expect(() => fileSeeds(CRASH, new URL(NO_LOSS.file(1), UPGRADE).href)).toThrow("migrate-properties-1.test.ts is none of migrate-properties-crash-1.test.ts to migrate-properties-crash-4.test.ts, the files that share its suite");
  });
});
