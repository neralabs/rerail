import { describe, expect, it } from "vitest";
import type { PublishedPack, RerailChannel, TreeConfiguration } from "../../src/engine/index.js";
import { callerChannel, resolveConfiguration } from "../../src/setup/configuration-resolution.js";
import type { ResolutionRegistry, ViewedPack } from "../../src/setup/index.js";

/** A package on the fake registry: its dist-tags, and each version with the core range it names. */
interface FakePackage {
  readonly tags: Record<string, string>;
  readonly versions: Record<string, string | undefined>;
}

/** A registry serving `packages`, which refuses any other package as npm's 404 does. */
function fakeRegistry(packages: Record<string, FakePackage>): ResolutionRegistry {
  const found = (packageName: string): FakePackage => {
    const fake = packages[packageName];
    if (fake === undefined) throw new Error(`npm error code E404\nnpm error 404 Not Found - GET https://registry.npmjs.org/${packageName}`);
    return fake;
  };
  return {
    listing: async packageName => ({ distTags: new Map(Object.entries(found(packageName).tags)), versions: Object.keys(found(packageName).versions) }),
    viewed: async (packageName, versions) => {
      const fake = found(packageName);
      return new Map(versions.filter(version => version in fake.versions).map(version => [version, { version, coreRange: fake.versions[version] } satisfies ViewedPack]));
    },
  };
}

/** Core as npm has it: 0.2.7 on latest, 0.3.2 on next, a canary of 0.3.3 on canary. */
const CORE: FakePackage = {
  tags: { latest: "0.2.7", next: "0.3.2", canary: "0.3.3-canary.4" },
  versions: { "0.2.7": undefined, "0.3.2": undefined, "0.3.3-canary.4": undefined },
};

/** The react pack: a version on each channel for that channel's core; its canary needs core 0.3.3. */
const REACT: FakePackage = {
  tags: { latest: "0.2.2", next: "0.3.1", canary: "0.3.3-canary.1" },
  versions: { "0.2.2": ">=0.2.0 <0.3.0", "0.3.1": ">=0.3.1-0", "0.3.3-canary.1": ">=0.3.3-0" },
};

/** The complexity pack: on latest alone, at a version that needs core 0.3.3. */
const COMPLEXITY: FakePackage = { tags: { latest: "0.2.0" }, versions: { "0.1.9": ">=0.3.0-0", "0.2.0": ">=0.3.3-0" } };

const REGISTRY = fakeRegistry({ "@neralabs/rerail": CORE, "@neralabs/rerail-pack-react": REACT, "@neralabs/rerail-pack-complexity": COMPLEXITY });

const published = (id: string, version?: string): PublishedPack => ({ kind: "published", id, packageName: `@neralabs/rerail-pack-${id}`, ...(version === undefined ? {} : { version }) });

/** A tree's configuration as `treeConfiguration` reads it with `anyCore`: `core` and `channel` from the file, its packs from it. */
function tree(range: string | undefined, channel: RerailChannel | undefined, packs: readonly PublishedPack[]): TreeConfiguration {
  return {
    core: range === undefined ? undefined : { range, running: "0.3.3-canary.4", satisfied: true },
    ...(channel === undefined ? {} : { channel }),
    packs: { packs, file: ".rerail/rerail.json", label: ".rerail/rerail.json", fileOf: new Map(), files: [".rerail/rerail.json"] },
    watched: [],
  };
}

describe("resolveConfiguration", () => {
  it("fills the channel slot in one order: the file's channel, then the caller's (--channel, then RERAIL_CHANNEL), then latest", async () => {
    expect([
      callerChannel("next", { RERAIL_CHANNEL: "canary" }),
      callerChannel(undefined, { RERAIL_CHANNEL: "canary" }),
      callerChannel(undefined, {}),
    ]).toEqual(["next", "canary", undefined]);
    expect(() => callerChannel(undefined, { RERAIL_CHANNEL: "beta" })).toThrow("RERAIL_CHANNEL takes latest, next, canary, not beta");
    const channels = await Promise.all([
      resolveConfiguration(tree(">=0.3.2", "next", []), REGISTRY, "canary"),
      resolveConfiguration(tree(">=0.3.2-0", undefined, []), REGISTRY, "canary"),
      resolveConfiguration(tree(undefined, undefined, []), REGISTRY),
    ]);
    expect(channels.map(({ channel, core, problems }) => ({ channel, version: core.version, problems }))).toEqual([
      { channel: "next", version: "0.3.2", problems: [] },
      { channel: "canary", version: "0.3.3-canary.4", problems: [] },
      { channel: "latest", version: "0.2.7", problems: [] },
    ]);
  });

  it("gives exact versions: core at its channel's version, a following pack at its own, a pinned pack as written", async () => {
    expect(await resolveConfiguration(tree("^0.3.3-0", "canary", [published("react"), published("complexity", "0.1.9")]), REGISTRY)).toEqual({
      schema: "rerail.resolve/1",
      channel: "canary",
      core: { range: "^0.3.3-0", version: "0.3.3-canary.4" },
      packs: [
        { id: "react", packageName: "@neralabs/rerail-pack-react", version: "0.3.3-canary.1", pinned: false },
        { id: "complexity", packageName: "@neralabs/rerail-pack-complexity", version: "0.1.9", pinned: true },
      ],
      problems: [],
    });
  });

  it("is an error, not another version, when the channel's core is one the file's core leaves out", async () => {
    expect(await resolveConfiguration(tree("^0.3.3-0", "next", [published("react")]), REGISTRY)).toEqual({
      schema: "rerail.resolve/1",
      channel: "next",
      core: { range: "^0.3.3-0", version: null },
      packs: [{ id: "react", packageName: "@neralabs/rerail-pack-react", version: null, pinned: false }],
      problems: [{ file: ".rerail/rerail.json", message: "The next channel is at 0.3.2, which this file's core (^0.3.3-0) doesn't admit. Change channel, or widen core." }],
    });
  });

  it("is an error naming the pack when its channel version needs another core, it has none on the channel, its pin excludes the core, or npm lacks it", async () => {
    const latest = await resolveConfiguration(tree(">=0.2.0", "latest", [published("complexity"), published("react", "0.3.1"), published("nope")]), REGISTRY);
    expect(latest.core.version).toBe("0.2.7");
    expect(latest.packs.map(pack => pack.version)).toEqual([null, null, null]);
    expect(latest.problems.map(problem => problem.message)).toEqual([
      ".rerail/rerail.json lists @neralabs/rerail-pack-complexity, whose latest version 0.2.0 needs Rerail >=0.3.3-0, not 0.2.7. Pin a version for 0.2.7, or change channel.",
      ".rerail/rerail.json pins @neralabs/rerail-pack-react@0.3.1, which needs Rerail >=0.3.1-0, not 0.2.7. Pin a version for 0.2.7, or leave \"version\" out for the channel's.",
      "npm cannot read @neralabs/rerail-pack-nope: it is not published, or the registry or token in ~/.npmrc refuses it",
    ]);
    const canary = await resolveConfiguration(tree("^0.3.3-0", "canary", [published("complexity")]), REGISTRY);
    expect(canary.problems.map(problem => problem.message)).toEqual([".rerail/rerail.json lists @neralabs/rerail-pack-complexity, which has no version on the canary channel. Pin a version, or change channel."]);
  });

  it("resolves nothing for a configuration that cannot be read, with its problem", async () => {
    const unreadable: TreeConfiguration = { core: undefined, packs: undefined, problem: { kind: "manifest", file: ".rerail/rerail.json", message: ".rerail/rerail.json is invalid" }, watched: [] };
    expect(await resolveConfiguration(unreadable, REGISTRY)).toEqual({
      schema: "rerail.resolve/1", channel: "latest", core: { range: null, version: null }, packs: [],
      problems: [{ file: ".rerail/rerail.json", message: ".rerail/rerail.json is invalid" }],
    });
  });
});
