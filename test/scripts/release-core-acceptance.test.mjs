// scripts/release/core.mjs: the core releases a pack is loaded by, the oldest release from which every release loads it,
// which the Release pull request raises the pack's core range to, and the release run's load of the packed pack by each
// published core its range admits.

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  acceptedFloor,
  admittedCores,
  canaryCoreRange,
  coreInstallSpecs,
  coreRefusals,
  newerFloor,
  PACK_LOADER,
  packedCoreRefusals,
  packedPackRefusals,
  packRuleDocuments,
  packToCheck,
  releasedCoreVersions,
  unpublishedFloorRefusal,
} from "../../scripts/release/core.mjs";
import { ENGINE_PACKAGES } from "../../scripts/release/engine/packages.mjs";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

const folders = [];
afterEach(() => {
  for (const folder of folders.splice(0)) removeFolderSync(folder);
});
const temporary = () => {
  const folder = mkdtempSync(join(tmpdir(), "rerail-core-acceptance-"));
  folders.push(folder);
  return folder;
};
const write = (path, text) => {
  mkdirSync(join(path, ".."), { recursive: true });
  writeFileSync(path, text);
};

describe("releasedCoreVersions", () => {
  it("lists each plain core version npm has that can check a rule (0.1.5 and later), oldest first", () => {
    const published = ["0.1.0-next.4", "0.1.0", "0.1.4", "0.2.0", "0.1.5", "0.2.1-next.1"];
    expect(releasedCoreVersions(published)).toEqual(["0.1.5", "0.2.0"]);
  });

  it("lists none before 0.1.5, which exported no validateCodeRule", () => {
    expect(releasedCoreVersions(["0.1.0", "0.1.4"])).toEqual([]);
  });
});

describe("acceptedFloor", () => {
  const refusing = (byVersion) => (version) => byVersion[version] ?? [];

  it("sets no floor when the oldest release checked accepts every rule: the older cores are the maps' to judge", () => {
    expect(acceptedFloor(["0.1.5", "0.2.0"], refusing({}), "0.2.0")).toEqual({ floor: undefined, refusals: [] });
  });

  it("is the oldest release from which every release accepts every rule, naming what each older one refuses", () => {
    expect(acceptedFloor(["0.1.5", "0.2.0"], refusing({ "0.1.5": ["eslint-max-params", "eslint-no-sequences"] }), "0.2.0")).toEqual({
      floor: "0.2.0",
      refusals: [{ version: "0.1.5", rules: ["eslint-max-params", "eslint-no-sequences"] }],
    });
  });

  it("is the core this release brings when no released core accepts the rules yet", () => {
    expect(acceptedFloor(["0.1.5"], refusing({ "0.1.5": ["eslint-max-params"] }), "0.2.0").floor).toBe("0.2.0");
  });

  it("is past every release when even the newest refuses and this release brings no newer core, so the pack is named not to merge", () => {
    expect(acceptedFloor(["0.1.5", "0.2.0"], refusing({ "0.2.0": ["regressed"] }), "0.2.0").floor).toBe("0.2.1");
  });
});

describe("newerFloor", () => {
  it("is the newer of two floors, either of which may be none", () => {
    expect(newerFloor("0.1.5", "0.2.0")).toBe("0.2.0");
    expect(newerFloor("0.2.0", undefined)).toBe("0.2.0");
    expect(newerFloor(undefined, "0.1.5")).toBe("0.1.5");
    expect(newerFloor(undefined, undefined)).toBeUndefined();
  });
});

describe("packRuleDocuments", () => {
  it("reads each code rule under rules/, nested ones by their path, and leaves out a conversation rule and a file that is not JSON", () => {
    const pack = temporary();
    write(join(pack, "rules", "a.json"), JSON.stringify({ format: "rerail.policy/v1", id: "a" }));
    write(join(pack, "rules", "group", "b.json"), JSON.stringify({ format: "rerail.policy/v1", id: "b" }));
    write(join(pack, "rules", "conversation.json"), JSON.stringify({ id: "talk", text: "Ask before deleting a branch." }));
    write(join(pack, "rules", "broken.json"), "{");
    write(join(pack, "rules", "notes.md"), "not a rule");
    expect(packRuleDocuments(pack)).toEqual({ a: { format: "rerail.policy/v1", id: "a" }, "group/b": { format: "rerail.policy/v1", id: "b" } });
  });
});

describe("coreInstallSpecs", () => {
  it("installs a core from before the engine packages by itself: it carries its engines", () => {
    expect(coreInstallSpecs("0.1.5", "linux", "x64")).toEqual(["@neralabs/rerail@0.1.5"]);
    expect(coreInstallSpecs("0.2.0", "darwin", "arm64")).toEqual(["@neralabs/rerail@0.2.0"]);
  });

  // npm alone installs all six through core's shrinkwrap; the core-refusals job installs every released core.
  it("installs a core with engine packages without the six it pins, beside the one this machine loads, at core's version", () => {
    for (const { os, cpu, name } of ENGINE_PACKAGES) {
      expect(coreInstallSpecs("0.2.1", os, cpu), name).toEqual(["--omit=optional", "@neralabs/rerail@0.2.1", `${name}@0.2.1`]);
    }
  });

  it("refuses a machine Rerail has no engine for, where the core could not check a rule", () => {
    expect(() => coreInstallSpecs("0.2.1", "freebsd", "x64")).toThrow("no engine package for freebsd x64");
  });
});

/** A stand-in core `version` under a fresh $RERAIL_RELEASE_CORES: its validateCodeRule and pack loader, written as given. */
const standInCore = ({ validate, loader, version = "9.9.9" }) => {
  const cores = temporary();
  const core = join(cores, version, "node_modules", "@neralabs", "rerail");
  write(join(core, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version, type: "module", exports: { "./rules": "./rules.js" } }));
  write(join(core, "rules.js"), validate);
  write(join(cores, version, PACK_LOADER), loader);
  return cores;
};

/** Runs `run` with $RERAIL_RELEASE_CORES set to `cores`, restoring it after. */
const withCores = (cores, run) => {
  const previous = process.env.RERAIL_RELEASE_CORES;
  process.env.RERAIL_RELEASE_CORES = cores;
  try {
    return run();
  } finally {
    if (previous === undefined) delete process.env.RERAIL_RELEASE_CORES;
    else process.env.RERAIL_RELEASE_CORES = previous;
  }
};

// A loader that refuses a pack holding a file named `refuse` (its text the reason), and otherwise loads the rules its
// pack.json lists, less one when the pack holds a file named `drop`.
const LOADER = `
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
export function readRulePack(directory) {
  if (existsSync(join(directory, "refuse"))) throw new Error(readFileSync(join(directory, "refuse"), "utf8"));
  const rules = JSON.parse(readFileSync(join(directory, "pack.json"), "utf8")).rules;
  return { pack: { rules: existsSync(join(directory, "drop")) ? rules.slice(1) : rules } };
}
`;

/** A pack folder (`directory`, else a new one) whose pack.json lists `rules`, holding the files `extra` names too. */
const pack = (rules, extra = {}, directory = temporary()) => {
  write(join(directory, "pack.json"), JSON.stringify({ rules: rules.map((id) => ({ id, document: `rules/${id}.rerail` })) }));
  for (const [name, text] of Object.entries(extra)) write(join(directory, name), text);
  return directory;
};

describe("packToCheck", () => {
  it("hands a core the pack's folder, how many rules pack.json lists, and its JSON code rules", () => {
    const directory = pack(["a", "b"]);
    write(join(directory, "rules", "c.json"), JSON.stringify({ format: "rerail.policy/v1", id: "c" }));
    expect(packToCheck(directory)).toEqual({ directory, listed: 2, rules: { c: { format: "rerail.policy/v1", id: "c" } } });
  });
});

describe("coreRefusals", () => {
  it("hands a released core every document as written, multi-byte text across stdin's chunks included, and returns the ids it refuses", () => {
    // A stand-in core that accepts a document only when its text arrived intact.
    const cores = standInCore({ validate: 'export const validateCodeRule = (document) => ({ ok: document.text === "é".repeat(200000) && document.refuse !== true });\n', loader: LOADER });
    const text = "é".repeat(200000);
    const python = { ...packToCheck(pack([])), rules: { kept: { text }, refused: { text, refuse: true } } };
    const react = { ...packToCheck(pack([])), rules: { other: { text } } };
    expect(withCores(cores, () => coreRefusals("9.9.9", { python, react }))).toEqual({ python: ["refused"], react: [] });
  });

  it("loads each pack with the core's own pack loader, and says why when it refuses the pack or drops a rule pack.json lists", () => {
    const cores = standInCore({ validate: "export const validateCodeRule = () => ({ ok: true });\n", loader: LOADER });
    const packs = {
      loads: packToCheck(pack(["a", "b"])),
      refused: packToCheck(pack(["a"], { refuse: "relation compiled is read by the rule for memoized and not declared" })),
      dropped: packToCheck(pack(["a", "b"], { drop: "" })),
    };
    expect(withCores(cores, () => coreRefusals("9.9.9", packs))).toEqual({
      loads: [],
      refused: ["the pack: relation compiled is read by the rule for memoized and not declared"],
      dropped: ["the pack: it loads 1 of the 2 rules pack.json lists"],
    });
  });
});

describe("the pack loader released cores are asked for", () => {
  // Every release from 0.1.0 builds src/engine/catalog/rule-packs.ts to dist/engine/catalog/rule-packs.js with
  // readRulePack(directory) returning { pack }, and coreRefusals imports it by that path from each released core: a
  // core that moved or changed it would stop every Release pull request and pack release until coreRefusals follows.
  it("is readRulePack(directory), returning { pack }, at the path the build gives src/engine/catalog/rule-packs.ts", () => {
    const build = JSON.parse(readFileSync("tsconfig.build.json", "utf8")).compilerOptions;
    expect(PACK_LOADER).toBe(`node_modules/@neralabs/rerail/${build.outDir}/engine/catalog/rule-packs.js`);
    expect(build.rootDir).toBe("src");
    const source = readFileSync("src/engine/catalog/rule-packs.ts", "utf8");
    expect(source).toMatch(/^export function readRulePack\(directory: string\b/mu);
    expect(source).toMatch(/^export interface LoadedRulePack \{\s*readonly pack: RulePack;/mu);
  });
});

describe("admittedCores", () => {
  it("lists the published cores from 0.1.5 a core range admits, oldest first", () => {
    const published = ["0.1.4", "0.1.5", "0.2.1", "0.2.3", "0.2.4-next.0"];
    expect(admittedCores(">=0.2.3-0", published)).toEqual(["0.2.3"]);
    expect(admittedCores(">=0.1.0-0", published)).toEqual(["0.1.5", "0.2.1", "0.2.3"]);
    expect(admittedCores(">=0.2.4-0", published)).toEqual([]);
  });
});

describe("unpublishedFloorRefusal", () => {
  const published = ["0.2.1", "0.2.3"];
  const untagged = () => undefined;

  it("passes a range whose oldest core is on npm, which loads it itself, without asking where any tag is", () => {
    expect(unpublishedFloorRefusal(">=0.2.3-0", published, { coreVersion: "0.2.4", commit: "c", tagCommitOf: () => expect.unreachable() })).toBeNull();
  });

  it("passes a floor not on npm yet on the commit that releases it: core's version here, its tag not made or on this commit", () => {
    expect(unpublishedFloorRefusal(">=0.2.4-0", published, { coreVersion: "0.2.4", commit: "c", tagCommitOf: untagged })).toBeNull();
    expect(unpublishedFloorRefusal(">=0.2.4-0", published, { coreVersion: "0.2.4", commit: "c", tagCommitOf: () => "c" })).toBeNull();
  });

  it("refuses a floor not on npm when this commit holds another core, or is not the one its tag releases", () => {
    expect(unpublishedFloorRefusal(">=0.2.4-0", published, { coreVersion: "0.2.3", commit: "c", tagCommitOf: untagged })).toBe(
      "its core range >=0.2.4-0 admits core 0.2.4, which is not on npm, and this commit holds core 0.2.3, so no core 0.2.4 can be checked to load it",
    );
    expect(unpublishedFloorRefusal(">=0.2.4-0", published, { coreVersion: "0.2.4", commit: "c", tagCommitOf: () => "t" })).toBe(
      "core 0.2.4 is tagged at t, not this commit, and is not on npm yet, so nothing checks that it loads the pack: run again once core 0.2.4 is published",
    );
  });
});

/** A folder as packs-pack.ts leaves it: one tarball per pack (package/ inside) and manifest.json naming them. */
const packed = (packs) => {
  const folder = temporary();
  const manifest = packs.map(({ id, range, rules, extra }) => {
    const source = temporary();
    const directory = pack(rules, extra, join(source, "package"));
    write(join(directory, "package.json"), JSON.stringify({ name: `@neralabs/rerail-pack-${id}`, version: "1.0.0", peerDependencies: { "@neralabs/rerail": range } }));
    const file = `neralabs-rerail-pack-${id}-1.0.0.tgz`;
    // No path for tar: GNU tar on Windows reads a drive letter's colon as a remote host.
    writeFileSync(join(folder, file), execFileSync("tar", ["-czf", "-", "package"], { cwd: source }));
    return { id, name: `@neralabs/rerail-pack-${id}`, version: "1.0.0", file };
  });
  write(join(folder, "manifest.json"), JSON.stringify(manifest));
  return folder;
};

describe("packedPackRefusals", () => {
  const cores = () => standInCore({ validate: "export const validateCodeRule = () => ({ ok: true });\n", loader: LOADER });
  const context = { commit: "c", coreVersion: "9.9.10", published: ["9.9.9"], tagCommitOf: () => undefined };

  it("passes a tarball every published core its range admits loads, and fails one such a core refuses, naming both", () => {
    const folder = packed([
      { id: "loads", range: ">=9.9.9-0", rules: ["a"] },
      { id: "react", range: ">=9.9.9-0", rules: ["a"], extra: { refuse: "relation compiled is read by the rule for memoized and not declared" } },
    ]);
    expect(withCores(cores(), () => packedPackRefusals(folder, context))).toEqual([
      "@neralabs/rerail-pack-react@1.0.0: core 9.9.9, which its core range >=9.9.9-0 admits, refuses the pack: relation compiled is read by the rule for memoized and not declared",
    ]);
  });

  it("loads nothing for a range no published core is in, and passes it only on the commit that releases its floor", () => {
    const folder = packed([{ id: "react", range: ">=9.9.10-0", rules: ["a"], extra: { refuse: "never asked" } }]);
    expect(withCores(cores(), () => packedPackRefusals(folder, context))).toEqual([]);
    expect(withCores(cores(), () => packedPackRefusals(folder, { ...context, coreVersion: "9.9.9" }))).toEqual([
      "@neralabs/rerail-pack-react@1.0.0: its core range >=9.9.10-0 admits core 9.9.10, which is not on npm, and this commit holds core 9.9.9, so no core 9.9.10 can be checked to load it",
    ]);
  });

  it("loads a pack canary build's widened core range as it loads the range it was widened from", () => {
    const widened = canaryCoreRange(">=9.9.9-0", "9.9.10-canary.1");
    expect(widened).toBe(">=9.9.9-0 || >=9.9.10-0");
    const refusing = { rules: ["a"], extra: { refuse: "relation compiled is read by the rule for memoized and not declared" } };
    for (const range of [">=9.9.9-0", widened]) {
      expect(withCores(cores(), () => packedPackRefusals(packed([{ id: "loads", range, rules: ["a"] }]), context)), range).toEqual([]);
      expect(withCores(cores(), () => packedPackRefusals(packed([{ id: "react", range, ...refusing }]), context)), range).toEqual([
        `@neralabs/rerail-pack-react@1.0.0: core 9.9.9, which its core range ${range} admits, refuses the pack: relation compiled is read by the rule for memoized and not declared`,
      ]);
    }
  });
});

describe("packedCoreRefusals", () => {
  const core = "9.9.10-canary.1";
  const cores = () => standInCore({ validate: "export const validateCodeRule = () => ({ ok: true });\n", loader: LOADER, version: core });

  it.each([
    ["the range a pack canary build ships with beside it", canaryCoreRange(">=9.9.9-0", core), []],
    ["a range npm admits it under already, left as it is", canaryCoreRange(">=9.9.10-0", core), []],
    [
      "a range even Rerail refuses it under, left as it is and reported",
      canaryCoreRange(">=9.9.11-0", core),
      [`@neralabs/rerail-pack-a@1.0.0: its core range >=9.9.11-0 does not admit core ${core}`],
    ],
  ])("a canary core: %s", (_, range, refusals) => {
    expect(withCores(cores(), () => packedCoreRefusals(packed([{ id: "a", range, rules: ["a"] }]), core))).toEqual(refusals);
  });
});
