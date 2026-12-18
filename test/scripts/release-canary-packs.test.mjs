// The rule packs' `canary` builds (scripts/release/candidates/canary-packs.mjs and canary-proof.mjs): which packs a run
// of release-canary.yml publishes and at what version, from which commit each pack's change is read, the check of the
// packed packs against the canary core, and what the scan with the canary pair must show. No network.

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, describe, expect, it } from "vitest";
import { canaryVersion } from "../../scripts/release/candidates/canary-build.mjs";
import { main, planCanaryPack, readNextVersions } from "../../scripts/release/candidates/canary-packs.mjs";
import { proofExample, proofFailures } from "../../scripts/release/candidates/canary-proof.mjs";
import { CANARY_TAG, compareVersions, isCanaryBuildVersion, NPM_SERVE_WAIT_MS, publishRefusal } from "../../scripts/release/dist-tags.mjs";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

const scratch = mkdtempSync(join(tmpdir(), "release-canary-packs-"));
afterAll(() => removeFolderSync(scratch));

const name = (id) => `@neralabs/rerail-pack-${id}`;
const PUBLISHED = { latest: "0.2.3", next: "0.3.0" };

describe("planCanaryPack", () => {
  const pack = (fields) => ({ id: "a", name: name("a"), distTags: PUBLISHED, next: "0.3.1", changed: ["rules/x.json"], canaryNumber: 7, ...fields });

  it.each([
    ["a pack whose published files changed", "schedule", {}, "publish"],
    ["a pack with no commit to diff from", "schedule", { changed: null }, "publish"],
    ["a pack nothing it publishes changed in", "schedule", { changed: [] }, "skip"],
    ["any pack with a pending bump, by hand", "workflow_dispatch", { changed: [] }, "publish"],
    ["a pack no pending changeset bumps: the Release pull request's merge", "schedule", { next: undefined }, "skip"],
    ["a pack npm never had, which has no trusted publisher", "schedule", { distTags: {} }, "first"],
    ["a version older than the pack's canary", "schedule", { distTags: { ...PUBLISHED, canary: "0.3.1-canary.8" } }, "refused"],
    ["a version older than the pack's latest", "schedule", { distTags: { latest: "0.4.0" } }, "refused"],
  ])("%s: %s gives %s", (_, event, fields, kind) => {
    expect(planCanaryPack(pack(fields), { event }).kind).toBe(kind);
  });

  it("versions a pack <next>-canary.<N>: newer than its latest, next and earlier canary builds, older than its next release", () => {
    const { version } = planCanaryPack(pack({ distTags: { ...PUBLISHED, canary: "0.3.1-canary.6" } }), { event: "schedule" });
    expect(version).toBe("0.3.1-canary.7");
    expect(version).toBe(canaryVersion("0.3.1", 7));
    expect(isCanaryBuildVersion(version)).toBe(true);
    for (const older of ["0.2.3", "0.3.0", "0.3.1-canary.6", "0.3.0-canary.99"]) expect(compareVersions(version, older), older).toBeGreaterThan(0);
    expect(compareVersions(version, "0.3.1")).toBeLessThan(0);
    expect(publishRefusal(version, CANARY_TAG, { ...PUBLISHED, canary: "0.3.1-canary.6" })).toBeNull();
  });
});

/** A git checkout holding packs a, b (published) and p (private), each at 0.1.0 and tagged released there. */
function checkout() {
  const root = mkdtempSync(join(scratch, "repo-"));
  const git = (...args) => execFileSync("git", ["-c", "user.name=rerail", "-c", "user.email=rerail@localhost", "-c", "commit.gpgsign=false", ...args], { cwd: root, encoding: "utf8" }).trim();
  const write = (path, text) => {
    mkdirSync(join(root, path, ".."), { recursive: true });
    writeFileSync(join(root, path), text);
  };
  const manifest = (id, fields = {}) =>
    `${JSON.stringify({ name: name(id), version: "0.1.0", files: ["pack.json", "rules"], peerDependencies: { "@neralabs/rerail": ">=0.3.0-0" }, ...fields }, null, 2)}\n`;
  git("init", "--quiet");
  for (const id of ["a", "b", "p"]) {
    write(`packs/${id}/package.json`, manifest(id, id === "p" ? { private: true } : {}));
    write(`packs/${id}/pack.json`, "{}\n");
    write(`packs/${id}/rules/x.json`, "{}\n");
    write(`packs/${id}/CHANGELOG.md`, "# Changelog\n");
  }
  write("src/index.ts", "export const v = 1;\n");
  const commit = (message) => {
    git("add", "-A");
    git("commit", "--quiet", "-m", message);
    return git("rev-parse", "HEAD");
  };
  const first = commit("initial");
  for (const id of ["a", "b"]) git("tag", `${name(id)}@0.1.0`, first);
  return { root, git, write, manifest, commit, first };
}

/** Runs `canary-packs.mjs plan` on `root` with npm and changesets as given: its exit code, outputs and printed lines. */
async function plan(root, { event = "schedule", core = "0.3.1-canary.7", distTags = {}, manifests = {}, versions = {}, next = { [name("a")]: "0.1.1", [name("b")]: "0.1.1" } } = {}) {
  const outputFile = join(mkdtempSync(join(scratch, "out-")), "output");
  writeFileSync(outputFile, "");
  const printed = [];
  const code = await main(["plan", "--event", event, "--core", core], {
    root,
    env: { GITHUB_OUTPUT: outputFile },
    print: (line) => printed.push(line),
    readDistTags: async (packageName) => distTags[packageName] ?? { latest: "0.1.0", next: "0.1.0" },
    readPublishedManifest: async (packageName, version) => manifests[`${packageName}@${version}`] ?? null,
    readPublishedVersions: async (packageName) => versions[packageName] ?? [],
    readNextVersions: () => new Map(Object.entries(next)),
  });
  const outputs = Object.fromEntries(readFileSync(outputFile, "utf8").trim().split("\n").map((line) => [line.slice(0, line.indexOf("=")), line.slice(line.indexOf("=") + 1)]));
  return { code, outputs, printed: printed.join("\n") };
}

describe("canary-packs.mjs plan", () => {
  it.each([
    ["a merge touching one pack's rules plans that pack alone", ({ write }) => write("packs/a/rules/x.json", '{ "changed": true }\n'), "a"],
    ["a merge touching no pack and no floor plans none", ({ write }) => write("src/index.ts", "export const v = 2;\n"), ""],
    ["a change to what a pack does not publish plans none", ({ write }) => write("packs/a/CHANGELOG.md", "# Changelog\n\n- more\n"), ""],
    ["a change to publishConfig alone plans none", ({ write, manifest }) => write("packs/a/package.json", manifest("a", { publishConfig: { access: "public" } })), ""],
    [
      "a floor raise, which changes every pack's core range, plans every published pack",
      ({ write, manifest }) => {
        for (const id of ["a", "b"]) write(`packs/${id}/package.json`, manifest(id, { peerDependencies: { "@neralabs/rerail": ">=0.3.1-0" } }));
        write("packs/p/package.json", manifest("p", { private: true, peerDependencies: { "@neralabs/rerail": ">=0.3.1-0" } }));
      },
      "a b",
    ],
  ])("%s", async (_, change, planned) => {
    const repo = checkout();
    change(repo);
    repo.commit("merge");
    const { code, outputs } = await plan(repo.root);
    expect(code).toBe(0);
    expect(outputs.packs).toBe(planned);
    expect(outputs.stamps).toBe(planned.split(" ").filter(Boolean).map((id) => `${id}=0.1.1-canary.1`).join(" "));
    // Named with no pack planned too: the downstream notification of a run publishing core alone reads it.
    expect(outputs.core).toBe("0.3.1-canary.7");
  });

  it("keeps a quiet night's selected core aligned with the pack gate after next overtakes the core canary", async () => {
    const repo = checkout();
    const result = await plan(repo.root, { core: "", next: {}, distTags: { "@neralabs/rerail": { canary: "0.3.3-canary.4", next: "0.3.3", latest: "0.2.7" } } });
    expect(result.code).toBe(0);
    expect(result.outputs.packs).toBe("");
    expect(result.outputs.core).toBe("0.3.3");
  });

  it("builds an unpublished release after its changesets were consumed, including the release's raised peer floor", async () => {
    const repo = checkout();
    repo.write("packs/a/package.json", repo.manifest("a", { version: "0.1.1", peerDependencies: { "@neralabs/rerail": ">=0.3.1-0" } }));
    repo.commit("Release version and floor");
    const unpublished = await plan(repo.root, { next: {} });
    expect(unpublished.outputs.stamps).toBe("a=0.1.1-canary.1");
    const published = await plan(repo.root, { next: {}, manifests: { [`${name("a")}@0.1.1`]: { version: "0.1.1" } } });
    expect(published.outputs.packs).toBe("");
  });

  it("diffs from the commit the pack's canary was packed from, so a merge whose run failed is picked up by the next run", async () => {
    const repo = checkout();
    repo.write("packs/a/rules/x.json", '{ "failed run": true }\n');
    const failed = repo.commit("a merge whose canary run failed");
    repo.write("packs/b/rules/x.json", '{ "changed": true }\n');
    repo.commit("the next merge");
    const canaryOf = (commit) => ({
      distTags: { [name("a")]: { latest: "0.1.0", canary: "0.1.1-canary.5" } },
      manifests: { [`${name("a")}@0.1.1-canary.5`]: { gitHead: commit } },
    });
    // a's canary is from the first commit: a changed since, in the merge whose run failed.
    expect((await plan(repo.root, canaryOf(repo.first))).outputs.packs).toBe("a b");
    // a's canary is from that merge itself: nothing a publishes changed since.
    expect((await plan(repo.root, canaryOf(failed))).outputs.packs).toBe("b");
    // A canary commit that is no ancestor, or from before the pack's current version, is passed over for its release tag.
    expect((await plan(repo.root, canaryOf("0".repeat(39) + "1"))).outputs.packs).toBe("a b");
  });

  it.each(["schedule", "workflow_dispatch"])("leaves out a pack whose canary build is of a later commit, on a %s re-run of an older run", async (event) => {
    const repo = checkout();
    repo.write("packs/a/rules/x.json", '{ "older": true }\n');
    repo.write("packs/b/rules/x.json", '{ "older": true }\n');
    const older = repo.commit("a merge whose run failed, re-run later");
    repo.write("packs/a/rules/x.json", '{ "newer": true }\n');
    const newer = repo.commit("a merge whose run published a's canary");
    const root = repo.root;
    const outputFile = join(mkdtempSync(join(scratch, "out-")), "output");
    writeFileSync(outputFile, "");
    const printed = [];
    const code = await main(["plan", "--event", event, "--after", older, "--core", "0.3.1-canary.7"], {
      root,
      env: { GITHUB_OUTPUT: outputFile },
      print: (line) => printed.push(line),
      readDistTags: async (packageName) => (packageName === name("a") ? { latest: "0.1.0", canary: "0.1.1-canary.3" } : { latest: "0.1.0" }),
      readPublishedManifest: async (packageName, version) => (packageName === name("a") && version === "0.1.1-canary.3" ? { version, gitHead: newer } : null),
      readPublishedVersions: async () => [],
      readNextVersions: () => new Map([[name("a"), "0.1.1"], [name("b"), "0.1.1"]]),
    });
    expect(code).toBe(0);
    expect(readFileSync(outputFile, "utf8")).toContain("packs=b\n");
    expect(printed.join("\n")).toContain(`${name("a")}: the canary build is of ${newer.slice(0, 12)}, a later commit than ${older.slice(0, 12)}`);
  });

  it("leaves out a pack npm never had with a notice and one no changeset bumps, and fails none of them", async () => {
    const repo = checkout();
    repo.write("packs/a/rules/x.json", '{ "changed": true }\n');
    repo.write("packs/b/rules/x.json", '{ "changed": true }\n');
    repo.commit("merge");
    const { code, outputs, printed } = await plan(repo.root, { distTags: { [name("a")]: {} }, next: { [name("a")]: "0.1.1" } });
    expect(code).toBe(0);
    expect(outputs.packs).toBe("");
    expect(printed).toContain(`::notice::${name("a")} has never been published`);
    expect(printed).toContain(`no pending changeset bumps ${name("b")}`);
  });

  it("numbers each pack's builds of its own next version, from 1 and past what npm has", async () => {
    const repo = checkout();
    repo.write("packs/a/rules/x.json", '{ "changed": true }\n');
    repo.write("packs/b/rules/x.json", '{ "changed": true }\n');
    repo.commit("merge");
    const { outputs } = await plan(repo.root, {
      event: "workflow_dispatch",
      distTags: { [name("a")]: { latest: "0.1.0", canary: "0.1.1-canary.4" }, [name("b")]: { latest: "0.1.0", canary: "0.1.0-canary.9" } },
      // npm lists a's 4th build, and serves a 5th its list does not show yet; b's builds are of 0.1.0, before its release.
      versions: { [name("a")]: ["0.1.0", "0.1.1-canary.4"], [name("b")]: ["0.1.0-canary.9", "0.1.0"] },
      manifests: { [`${name("a")}@0.1.1-canary.5`]: { version: "0.1.1-canary.5" } },
    });
    expect(outputs.stamps).toBe("a=0.1.1-canary.6 b=0.1.1-canary.1");
  });

  it("refuses a version that would move a pack's canary back, naming it, and plans the others", async () => {
    const repo = checkout();
    repo.write("packs/a/rules/x.json", '{ "changed": true }\n');
    repo.write("packs/b/rules/x.json", '{ "changed": true }\n');
    repo.commit("merge");
    // a's canary is a build of a later version than its pending changesets now give it.
    const { code, outputs, printed } = await plan(repo.root, { event: "workflow_dispatch", distTags: { [name("a")]: { latest: "0.1.0", canary: "0.2.0-canary.3" } } });
    expect(code).toBe(0);
    expect(outputs.packs).toBe("b");
    expect(outputs.refused).toBe(`${name("a")}@0.1.1-canary.1`);
    expect(printed).toContain(`::error title=Refused::${name("a")}@0.1.1-canary.1`);
  });

  it.each([
    ["the run's own core, when it publishes one", "0.3.2-canary.7", { latest: "0.2.7", next: "0.3.1", canary: "0.3.1-canary.2" }, "0.3.2-canary.7"],
    ["npm's newest: next, a release published since its canary", "", { latest: "0.2.7", next: "0.3.1", canary: "0.3.1-canary.2" }, "0.3.1"],
    ["npm's newest: canary, newer than next", "", { latest: "0.2.7", next: "0.3.0", canary: "0.3.1-canary.2" }, "0.3.1-canary.2"],
    ["npm's newest with no next: canary", "", { latest: "0.2.7", canary: "0.3.1-canary.2" }, "0.3.1-canary.2"],
    ["npm's newest with no next: latest, newer than canary", "", { latest: "0.3.1", canary: "0.3.1-canary.2" }, "0.3.1"],
    ["npm's only one: latest", "", { latest: "0.2.7" }, "0.2.7"],
  ])("ships the packs beside %s", async (_, runCore, coreTags, shipped) => {
    const repo = checkout();
    repo.write("packs/a/rules/x.json", '{ "changed": true }\n');
    repo.commit("merge");
    const distTags = { "@neralabs/rerail": coreTags };
    expect((await plan(repo.root, { core: runCore, distTags })).outputs).toMatchObject({ packs: "a", core: shipped });
    // With no pack planned either, the core stays named, for the downstream notification.
    expect((await plan(repo.root, { core: runCore, distTags, next: {} })).outputs).toMatchObject({ packs: "", core: shipped });
  });

  it("plans no pack when npm has no core for it to ship beside", async () => {
    const repo = checkout();
    repo.write("packs/a/rules/x.json", '{ "changed": true }\n');
    repo.commit("merge");
    const { outputs, printed } = await plan(repo.root, { core: "", distTags: { "@neralabs/rerail": {} } });
    expect(outputs).toMatchObject({ packs: "", core: "" });
    expect(printed).toContain("npm has no @neralabs/rerail for them to ship beside");
  });
});

describe("readNextVersions", () => {
  // The real `changeset status`, its --output an absolute path in a scratch folder outside the repository.
  it("reads the version changesets give each pack a pending changeset bumps, and none for the rest", () => {
    const root = mkdtempSync(join(scratch, "changesets-"));
    const write = (path, text) => {
      mkdirSync(join(root, path, ".."), { recursive: true });
      writeFileSync(join(root, path), text);
    };
    // As the repository: npm workspaces, which changesets finds by the lockfile beside them.
    write("package.json", `${JSON.stringify({ name: "root", private: true, workspaces: ["packs/*"] })}\n`);
    write("package-lock.json", `${JSON.stringify({ lockfileVersion: 3 })}\n`);
    for (const id of ["a", "b"]) write(`packs/${id}/package.json`, `${JSON.stringify({ name: name(id), version: "0.3.1" })}\n`);
    write(".changeset/config.json", `${JSON.stringify({ changelog: false, commit: false, access: "public", baseBranch: "main" })}\n`);
    write(".changeset/a-changed.md", `---\n"${name("a")}": patch\n---\n\nA changed.\n`);
    const git = (...args) => execFileSync("git", ["-c", "user.name=rerail", "-c", "user.email=rerail@localhost", "-c", "commit.gpgsign=false", ...args], { cwd: root, stdio: "ignore" });
    git("init", "--quiet", "--initial-branch=main");
    git("add", "-A");
    git("commit", "--quiet", "-m", "pending changeset");
    expect(readNextVersions(root)).toEqual(new Map([[name("a"), "0.3.2"]]));
  });
});

describe("canary-packs.mjs check", () => {
  /** Runs `check` with npm serving the core from `servedAt` ms on (never when undefined), on a clock that only pauses move. */
  const check = (servedAt) => {
    let clock = 0;
    const printed = [];
    const naps = [];
    const checked = [];
    const run = main(["check", scratch, "--core", "0.3.1-canary.7"], {
      print: (line) => printed.push(line),
      readPublishedManifest: async () => (servedAt !== undefined && clock >= servedAt ? {} : null),
      sleep: async (ms) => {
        naps.push(ms);
        clock += ms;
      },
      now: () => clock,
      packedCoreRefusals: (folder, core) => {
        checked.push(clock);
        return [`${name("a")}@0.1.1-canary.7: core ${core} refuses r1 (${folder})`];
      },
    });
    return { run, printed, naps, checked };
  };

  it("waits for npm to serve the canary core, then fails naming each pack that core refuses", async () => {
    const { run, printed, naps, checked } = check(30_000);
    expect(await run).toBe(1);
    expect(naps).toEqual([30_000]);
    expect(checked).toEqual([30_000]);
    expect(printed[0]).toMatch(/^attempt 1: npm does not serve @neralabs\/rerail@0\.3\.1-canary\.7, /u);
    expect(printed.at(-1)).toBe(`::error::${name("a")}@0.1.1-canary.7: core 0.3.1-canary.7 refuses r1 (${scratch})`);
  });

  it("reads every 30 s for as long as the release's read-backs wait, and gives up only after that", async () => {
    // Served at the last reading within the wait: the check goes on.
    const late = check(NPM_SERVE_WAIT_MS);
    expect(await late.run).toBe(1);
    expect(late.checked).toEqual([NPM_SERVE_WAIT_MS]);
    // Never served: no core is loaded, and the run fails after the whole wait.
    const never = check(undefined);
    await expect(never.run).rejects.toThrow(`npm does not serve @neralabs/rerail@0.3.1-canary.7`);
    expect(never.naps.every((ms) => ms === 30_000)).toBe(true);
    expect(never.naps.reduce((sum, ms) => sum + ms, 0)).toBe(NPM_SERVE_WAIT_MS);
    expect(never.checked).toEqual([]);
  });
});

describe("the canary pair's proof scan", () => {
  const example = (fields = {}) => ({ id: "r", examples: { caught: { path: "src/a.py", text: "x\n" }, passes: { path: "src/a.py", text: "y\n" } }, ...fields });

  it("writes the example of the first rule that starts on and is caught in one file", () => {
    const rules = [
      example({ id: "off", on: false }),
      example({ id: "no-path", examples: { caught: { text: "x" }, passes: { text: "y" } } }),
      example({ id: "two-files", examples: { caught: { path: "a.py", text: "x", with: [{ path: "b.py", text: "y" }] }, passes: { path: "a.py", text: "y" } } }),
      { id: "no-examples" },
      example({ id: "caught" }),
    ];
    expect(proofExample({ rules })).toEqual({ rule: "caught", path: "src/a.py", text: "x\n" });
    expect(proofExample({ rules: rules.slice(0, 4) })).toBeUndefined();
  });

  const expected = { name: name("a"), version: "0.1.1-canary.7", rule: "r" };
  const ran = { packageName: name("a"), version: "0.1.1-canary.7", from: "npm" };
  it.each([
    ["the pack at its canary version from npm, with the finding", { packs: [ran], violations: [{ ruleId: "r" }] }, []],
    ["no such pack", { packs: [], violations: [{ ruleId: "r" }] }, [`the scan ran no ${name("a")}`]],
    ["another version", { packs: [{ ...ran, version: "0.1.0" }], violations: [{ ruleId: "r" }] }, [`the scan ran ${name("a")}@0.1.0 from npm, not 0.1.1-canary.7 from npm`]],
    ["a pack not from npm", { packs: [{ ...ran, from: "home" }], violations: [{ ruleId: "r" }] }, [`the scan ran ${name("a")}@0.1.1-canary.7 from home, not 0.1.1-canary.7 from npm`]],
    ["no finding", { packs: [ran], violations: [{ ruleId: "other" }] }, ["the scan reported no finding of r"]],
  ])("proves a scan reporting %s only when it shows both", (_, report, failures) => {
    expect(proofFailures(report, expected)).toEqual(failures);
  });
});
