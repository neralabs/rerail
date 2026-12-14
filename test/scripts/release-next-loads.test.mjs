// nextLoads, scanFailure and report in scripts/release/candidates/next-loads.mjs: every pack this repository
// publishes, at the version npm's `next` points at, loaded by the core on `next`, and a run that names each pack the
// core refuses.

import { describe, expect, it } from "vitest";
import { nextLoads, report, scanFailure } from "../../scripts/release/candidates/next-loads.mjs";

const packs = ["complexity", "typescript", "rerail"].map((id) => ({ id, name: `@neralabs/rerail-pack-${id}` }));
/** npm's `next`: complexity and typescript are on it, rerail has never been published. */
const NEXT = { "@neralabs/rerail-pack-complexity": "0.3.0", "@neralabs/rerail-pack-typescript": "0.2.2" };
const versionOf = async (name) => NEXT[name];
const isServed = async () => true;

/** nextLoads with a core that refuses nothing, and the packs it was asked to load. */
async function loadAll(options = {}) {
  const asked = [];
  const result = await nextLoads(packs, {
    versionOf,
    isServed,
    refusalOf: (name, version) => {
      asked.push(`${name}@${version}`);
      return undefined;
    },
    ...options,
  });
  return { result, asked };
}

describe("nextLoads", () => {
  it("loads each pack at its next version, and only reports a pack that has none", async () => {
    const { result, asked } = await loadAll();
    expect(asked).toEqual(["@neralabs/rerail-pack-complexity@0.3.0", "@neralabs/rerail-pack-typescript@0.2.2"]);
    expect(result).toEqual({
      loaded: ["@neralabs/rerail-pack-complexity@0.3.0", "@neralabs/rerail-pack-typescript@0.2.2"],
      refused: [],
      unpublished: ["@neralabs/rerail-pack-rerail"],
      notServed: [],
    });
  });

  it("goes on past a refused pack, so one run names every pack the core refuses", async () => {
    const reason = "Rule pack complexity lists complexity-cyclomatic-rust, whose document the engine refuses";
    const result = await nextLoads(packs, { versionOf, isServed, refusalOf: (name) => (name.endsWith("complexity") ? reason : undefined) });
    expect(result.refused).toEqual([{ name: "@neralabs/rerail-pack-complexity", version: "0.3.0", reason }]);
    expect(result.loaded).toEqual(["@neralabs/rerail-pack-typescript@0.2.2"]);
  });

  it("leaves a version npm doesn't serve yet for the next run: never scanned, never counted refused", async () => {
    const { result, asked } = await loadAll({ isServed: async (name) => !name.endsWith("complexity") });
    expect(asked).toEqual(["@neralabs/rerail-pack-typescript@0.2.2"]);
    expect(result.notServed).toEqual(["@neralabs/rerail-pack-complexity@0.3.0"]);
    expect(result.refused).toEqual([]);
  });
});

describe("scanFailure", () => {
  it("is the failed report's failures when the scan printed one, else stderr without its prefix", () => {
    const stdout = JSON.stringify({ schema: "rerail.scan/1", status: "failed", failures: [{ message: "a" }, { message: "b" }] });
    expect(scanFailure({ stdout, stderr: "" })).toBe("a; b");
    expect(scanFailure({ stdout: "", stderr: "rerail: .rerail/packs.json lists packs that do not run\n" })).toBe(".rerail/packs.json lists packs that do not run");
    expect(scanFailure({ stdout: JSON.stringify({ failures: [] }), stderr: "rerail: refused" })).toBe("refused");
  });
});

describe("report", () => {
  it("is an error per refused pack naming the core, a notice per pack not checked, and the count", () => {
    const lines = report("0.2.7", {
      loaded: ["@neralabs/rerail-pack-typescript@0.2.2"],
      refused: [{ name: "@neralabs/rerail-pack-complexity", version: "0.3.0", reason: "its core range >=0.3.0 does not admit 0.2.7" }],
      unpublished: ["@neralabs/rerail-pack-rerail"],
      notServed: ["@neralabs/rerail-pack-vue@0.3.0"],
    });
    expect(lines).toEqual([
      "::error title=@neralabs/rerail-pack-complexity@0.3.0 doesn't load::Core 0.2.7 on next refuses @neralabs/rerail-pack-complexity@0.3.0 on next: its core range >=0.3.0 does not admit 0.2.7",
      "::notice::@neralabs/rerail-pack-rerail has no version on next, so nothing loads it there",
      "::notice::@neralabs/rerail-pack-vue@0.3.0 is on next but npm doesn't serve it yet, so the next run checks it",
      "Core 0.2.7 on next loads 1 of the 2 packs on next it checked.",
    ]);
  });

  it("keeps a multi-line reason in one annotation, so no line of it runs as a workflow command", () => {
    const [error] = report("0.2.7", { loaded: [], refused: [{ name: "p", version: "1.0.0", reason: "100% refused\n::add-mask::x\r" }], unpublished: [], notServed: [] });
    expect(error).toBe("::error title=p@1.0.0 doesn't load::Core 0.2.7 on next refuses p@1.0.0 on next: 100%25 refused%0A::add-mask::x%0D");
  });
});
