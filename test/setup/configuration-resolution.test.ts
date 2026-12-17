import { describe, expect, it } from "vitest";
import type { PublishedPack, RerailChannel, TreeConfiguration } from "../../src/engine/index.js";
import { resolveConfiguration } from "../../src/setup/configuration-resolution.js";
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

/** Core as npm has it: 0.2.7 on latest, 0.3.2 on next, a canary of 0.3.3 on canary, and a newer release off every tag. */
const CORE: FakePackage = {
  tags: { latest: "0.2.7", next: "0.3.2", canary: "0.3.3-canary.4" },
  versions: { "0.2.7": undefined, "0.3.1": undefined, "0.3.2": undefined, "0.3.3-canary.1": undefined, "0.3.3-canary.4": undefined, "0.4.0": undefined },
};

/**
 * The react pack: its `canary` needs a core newer than any canary of 0.3.3, so on canary a 0.3.3 core takes the newest
 * canary build of the pack that admits it; no release of it admits core 0.4.0.
 */
const REACT: FakePackage = {
  tags: { latest: "0.2.2", next: "0.3.1", canary: "0.4.0-canary.1" },
  versions: {
    "0.2.2": ">=0.2.0 <0.3.0",
    "0.3.1": ">=0.3.1-0 <0.4.0-0",
    "0.3.2-canary.13": ">=0.3.2-0",
    "0.4.0-canary.1": ">=0.4.0-0",
  },
};

const REGISTRY = fakeRegistry({ "@neralabs/rerail": CORE, "@neralabs/rerail-pack-react": REACT, "@neralabs/rerail-pack-complexity": { tags: { latest: "0.1.9" }, versions: { "0.1.9": ">=0.3.0-0", "0.2.0": ">=0.3.3-0" } } });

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
  it.each([
    { channel: "latest" as const, range: ">=0.2.0", core: "0.2.7", react: "0.2.2" },
    { channel: "next" as const, range: "^0.3.1", core: "0.3.2", react: "0.3.1" },
    { channel: "canary" as const, range: "^0.3.3-0", core: "0.3.3-canary.4", react: "0.3.2-canary.13" },
  ])("gives exact versions on $channel: core from its tag or the newest it admits in range, each following pack for that core", async ({ channel, range, core, react }) => {
    const resolution = await resolveConfiguration(tree(range, channel, [published("react")]), REGISTRY);
    expect({ channel: resolution.channel, core: resolution.core, react: resolution.packs[0]?.version }).toEqual({ channel, core: { range, version: core }, react });
  });

  it("takes the pack's channel version when its core range admits the core, and keeps a pinned pack as written", async () => {
    const resolution = await resolveConfiguration(tree("^0.3.1", "next", [published("react"), published("complexity", "0.1.9")]), REGISTRY);
    expect(resolution).toEqual({
      schema: "rerail.resolve/1",
      channel: "next",
      core: { range: "^0.3.1", version: "0.3.2" },
      packs: [
        { id: "react", packageName: "@neralabs/rerail-pack-react", version: "0.3.1", pinned: false },
        { id: "complexity", packageName: "@neralabs/rerail-pack-complexity", version: "0.1.9", pinned: true },
      ],
      problems: [],
    });
  });

  it("is a problem, not a throw, when no version fits: a pack nothing admits the core in, a pin that excludes it, a core outside every tag, a package npm lacks", async () => {
    const latest = await resolveConfiguration(tree(">=0.3.1", "latest", [published("react"), published("complexity", "0.1.9")]), REGISTRY);
    expect(latest.packs.map(pack => pack.version)).toEqual([null, "0.1.9"]);
    expect(latest.problems).toEqual([{ file: ".rerail/rerail.json", message: ".rerail/rerail.json lists @neralabs/rerail-pack-react, and npm has no version of it on the latest channel for Rerail 0.4.0" }]);

    const pinned = await resolveConfiguration(tree("^0.3.1", "next", [published("complexity", "0.2.0")]), REGISTRY);
    expect(pinned.packs).toEqual([{ id: "complexity", packageName: "@neralabs/rerail-pack-complexity", version: null, pinned: true }]);
    expect(pinned.problems[0]?.message).toMatch(/^\.rerail\/rerail\.json pins @neralabs\/rerail-pack-complexity@0\.2\.0, which needs Rerail >=0\.3\.3-0, not 0\.3\.2/u);

    const noCore = await resolveConfiguration(tree(">=9.0.0", "next", [published("react")]), REGISTRY);
    expect(noCore).toMatchObject({ core: { range: ">=9.0.0", version: null }, packs: [{ version: null, pinned: false }] });
    expect(noCore.problems).toEqual([{ file: ".rerail/rerail.json", message: "npm has no version of @neralabs/rerail on the next channel that .rerail/rerail.json's core >=9.0.0 admits" }]);

    const missing = await resolveConfiguration(tree("^0.3.1", "next", [published("nope")]), REGISTRY);
    expect(missing.problems).toEqual([{ file: ".rerail/rerail.json", message: "npm cannot read @neralabs/rerail-pack-nope: it is not published, or the registry or token in ~/.npmrc refuses it" }]);
  });

  it("takes a default channel only when the file names none, and latest without either", async () => {
    const channels = await Promise.all([
      resolveConfiguration(tree("^0.3.3-0", undefined, []), REGISTRY, "canary"),
      resolveConfiguration(tree("^0.3.1", "next", []), REGISTRY, "canary"),
      resolveConfiguration(tree(undefined, undefined, []), REGISTRY),
    ]);
    expect(channels.map(({ channel, core }) => ({ channel, core }))).toEqual([
      { channel: "canary", core: { range: "^0.3.3-0", version: "0.3.3-canary.4" } },
      { channel: "next", core: { range: "^0.3.1", version: "0.3.2" } },
      { channel: "latest", core: { range: null, version: "0.2.7" } },
    ]);
  });

  it("resolves nothing for a configuration that cannot be read, with its problem", async () => {
    const unreadable: TreeConfiguration = { core: undefined, packs: undefined, problem: { kind: "manifest", file: ".rerail/rerail.json", message: ".rerail/rerail.json is invalid" }, watched: [] };
    expect(await resolveConfiguration(unreadable, REGISTRY)).toEqual({
      schema: "rerail.resolve/1", channel: "latest", core: { range: null, version: null }, packs: [],
      problems: [{ file: ".rerail/rerail.json", message: ".rerail/rerail.json is invalid" }],
    });
  });
});
