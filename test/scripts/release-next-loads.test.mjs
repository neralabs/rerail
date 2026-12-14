// nextLoads and report in scripts/release/candidates/next-loads.mjs: every pack this repository publishes, at the
// version npm's `next` points at, loaded by the core on `next`, and a run that names each pack the core refuses.

import { describe, expect, it } from "vitest";
import { nextLoads, report } from "../../scripts/release/candidates/next-loads.mjs";

const packs = ["complexity", "typescript", "rerail"].map((id) => ({ id, name: `@neralabs/rerail-pack-${id}` }));
/** npm's `next`: complexity and typescript are on it, rerail has never been published. */
const NEXT = { "@neralabs/rerail-pack-complexity": "0.3.0", "@neralabs/rerail-pack-typescript": "0.2.2" };
const versionOf = (name) => NEXT[name];

describe("nextLoads", () => {
  it("loads each pack at its next version, and only reports a pack that has none", () => {
    const asked = [];
    const result = nextLoads(packs, {
      versionOf,
      refusalOf: (name, version) => {
        asked.push(`${name}@${version}`);
        return undefined;
      },
    });
    expect(asked).toEqual(["@neralabs/rerail-pack-complexity@0.3.0", "@neralabs/rerail-pack-typescript@0.2.2"]);
    expect(result).toEqual({
      loaded: ["@neralabs/rerail-pack-complexity@0.3.0", "@neralabs/rerail-pack-typescript@0.2.2"],
      refused: [],
      unpublished: ["@neralabs/rerail-pack-rerail"],
    });
  });

  it("goes on past a refused pack, so one run names every pack the core refuses", () => {
    const reason = "Rule pack complexity lists complexity-cyclomatic-rust, whose document the engine refuses";
    const result = nextLoads(packs, { versionOf, refusalOf: (name) => (name.endsWith("complexity") ? reason : undefined) });
    expect(result.refused).toEqual([{ name: "@neralabs/rerail-pack-complexity", version: "0.3.0", reason }]);
    expect(result.loaded).toEqual(["@neralabs/rerail-pack-typescript@0.2.2"]);
  });
});

describe("report", () => {
  it("is an error per refused pack naming the core, a notice per pack not on next, and the count", () => {
    const lines = report("0.2.7", {
      loaded: ["@neralabs/rerail-pack-typescript@0.2.2"],
      refused: [{ name: "@neralabs/rerail-pack-complexity", version: "0.3.0", reason: "its core range >=0.3.0 does not admit 0.2.7" }],
      unpublished: ["@neralabs/rerail-pack-rerail"],
    });
    expect(lines).toEqual([
      "::error title=@neralabs/rerail-pack-complexity@0.3.0 doesn't load::Core 0.2.7 on next refuses @neralabs/rerail-pack-complexity@0.3.0 on next: its core range >=0.3.0 does not admit 0.2.7",
      "::notice::@neralabs/rerail-pack-rerail has no version on next, so nothing loads it there",
      "Core 0.2.7 on next loads 1 of the 2 packs on next.",
    ]);
  });
});
