import { describe, expect, it } from "vitest";
import { loadCatalog } from "../../../src/engine/catalog/load.js";
import { bench, profile } from "../../support/bench.js";

describe("catalog load", () => {
  it("loads the large catalog in under half a second", async () => {
    const { wallMs } = await bench(() => loadCatalog("fixtures/catalog/large"));
    expect(wallMs).toBeLessThan(500);
  });

  it("loads a cached catalog at least four times faster", async () => {
    const cold = await profile(() => loadCatalog("fixtures/catalog/large"));
    const warm = await profile(() => loadCatalog("fixtures/catalog/large"));
    expect(warm.wallMs * 4).toBeLessThan(cold.wallMs);
  });
});
