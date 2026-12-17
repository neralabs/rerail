// Automatic `canary` builds from main (scripts/release/candidates/canary-build.mjs and scripts/release/dist-tags.mjs):
// version formatting, numbering per version, independence from `next`, refusal guards, plan branching, and CLI behavior.
// No network.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, describe, it } from "vitest";
import semver from "semver";
import { CANARY_BUILD_PACKAGES, canaryAheadReason, canaryBuildVersion, main, nextCanaryNumber, planCanaryBuild, resolveCanaryDiffBase } from "../../scripts/release/candidates/canary-build.mjs";
import { CANARY_TAG, isCanaryBuildVersion, publishedFromOtherCommit, publishRefusal } from "../../scripts/release/dist-tags.mjs";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

const scratch = mkdtempSync(join(tmpdir(), "release-canary-"));
afterAll(() => removeFolderSync(scratch));

const RELEASED = "# Changelog\n\n## 0.3.0 (2026-12-10)\n\n- A change.\n";

function makeLock(version, extra = {}) {
  return `${JSON.stringify({
    name: "@neralabs/rerail",
    version,
    lockfileVersion: 3,
    packages: {
      "": { name: "@neralabs/rerail", version },
      "node_modules/semver": { version: "7.8.5" },
      ...extra,
    },
  }, null, 2)}\n`;
}

function makeGitCheckout(version, changelog = RELEASED) {
  const root = mkdtempSync(join(scratch, "repo-"));
  const git = (...args) => execFileSync(
    "git",
    ["-c", "user.name=rerail", "-c", "user.email=rerail@localhost", "-c", "commit.gpgsign=false", ...args],
    { cwd: root, encoding: "utf8" },
  );
  git("init", "--quiet");
  writeFileSync(join(root, "package.json"), `${JSON.stringify({ name: "@neralabs/rerail", version }, null, 2)}\n`);
  writeFileSync(join(root, "package-lock.json"), makeLock(version));
  writeFileSync(join(root, "CHANGELOG.md"), changelog);
  mkdirSync(join(root, "src"), { recursive: true });
  writeFileSync(join(root, "src", "index.ts"), "export const v = 1;\n");
  mkdirSync(join(root, "docs"), { recursive: true });
  writeFileSync(join(root, "docs", "notes.md"), "initial\n");
  git("add", "-A");
  git("commit", "--quiet", "-m", "initial");
  const commit = (message) => {
    git("add", "-A");
    git("commit", "--quiet", "-m", message);
    return git("rev-parse", "HEAD").trim();
  };
  return { root, head: () => git("rev-parse", "HEAD").trim(), commit };
}

function parseGithubOutput(text) {
  return Object.fromEntries(
    text.trim().split("\n").filter(Boolean).map((line) => {
      const eq = line.indexOf("=");
      return [line.slice(0, eq), line.slice(eq + 1)];
    }),
  );
}

async function runCli(
  root,
  argv,
  {
    env = {},
    readDistTags = async () => ({ latest: "0.3.0", next: "0.3.0" }),
    readPublishedManifest = async () => null,
    readPublishedVersions = async () => [],
  } = {},
) {
  const printed = [];
  const code = await main(argv, { root, env, print: (line) => printed.push(line), readDistTags, readPublishedManifest, readPublishedVersions });
  return { code, printed: printed.join("\n") };
}

describe("canaryBuildVersion and isCanaryBuildVersion", () => {
  it("formats <nextCoreVersion>-canary.<N>, strictly increasing and below the next plain release", () => {
    const first = canaryBuildVersion("0.3.0", RELEASED, 101);
    const second = canaryBuildVersion("0.3.0", RELEASED, "102");
    assert.equal(first, "0.3.1-canary.101");
    assert.equal(second, "0.3.1-canary.102");
    assert.ok(semver.gt(first, "0.3.0"));
    assert.ok(semver.lt(first, second));
    assert.ok(semver.lt(second, "0.3.1"));
    assert.equal(publishRefusal("0.3.1", "next", { latest: "0.3.0", canary: second }), null);
  });

  it("uses the changelog's unreleased heading version when set", () => {
    assert.equal(canaryBuildVersion("0.3.0", "# Changelog\n\n## 0.4.0 (unreleased)\n\nLead.\n", 7), "0.4.0-canary.7");
  });

  it.each([0, -1, 1.5, NaN, "0", "01", "-5", "abc", "", undefined])("refuses invalid canary number %j", (number) => {
    assert.throws(() => canaryBuildVersion("0.3.0", RELEASED, number), /not a positive integer canary number/u);
  });

  it("refuses a changelog unreleased heading that already carries a prerelease", () => {
    assert.throws(
      () => canaryBuildVersion("0.3.0", "# Changelog\n\n## 0.3.1-beta.1 (unreleased)\n", 5),
      /not a plain X\.Y\.Z version/u,
    );
  });

  it.each([
    ["0.3.1-canary.1", true],
    ["0.3.1-canary.102", true],
    ["1.2.3-canary.99999", true],
    ["0.3.1", false],
    ["0.3.1-canary.0", false],
    ["0.3.1-canary.01", false],
    ["0.3.1-canary.1.2", false],
    ["0.3.1-next.1", false],
    ["0.3.1-beta.1", false],
    ["0.3.1-main.g7c883c3", false],
    ["v0.3.1-canary.1", false],
    ["", false],
  ])("isCanaryBuildVersion(%j) is %s", (version, expected) => {
    assert.equal(isCanaryBuildVersion(version), expected);
  });
});

describe("nextCanaryNumber", () => {
  const [engine] = CANARY_BUILD_PACKAGES;
  const CORE = "@neralabs/rerail";
  /** npm as `lists` (name -> versions) and `tags` (name -> dist-tags) give it, serving every listed version and `alsoServed`. */
  const npm = (lists, tags = {}, alsoServed = []) => ({
    readPublishedVersions: async (name) => lists[name] ?? [],
    readDistTags: async (name) => tags[name] ?? {},
    readPublishedManifest: async (name, version) => ((lists[name] ?? []).includes(version) || alsoServed.includes(`${name}@${version}`) ? { name, version } : null),
  });

  it("reads the six engine packages, which publish first, and core, which publishes last", () => {
    assert.equal(CANARY_BUILD_PACKAGES.length, 7);
    assert.equal(CANARY_BUILD_PACKAGES.at(-1), CORE);
    assert.ok(CANARY_BUILD_PACKAGES.slice(0, 6).every((name) => name.startsWith("@neralabs/rerail-engine-")));
  });

  it.each([
    ["a version's first build is 1", {}, {}, 1],
    ["the build after npm's highest of the version", { [CORE]: ["0.3.1", "0.3.2-canary.7", "0.3.2-canary.9", "0.3.2-canary.11"] }, {}, 12],
    ["the version after a release starts again from 1", { [CORE]: ["0.3.1-canary.2", "0.3.1"] }, { [CORE]: { latest: "0.3.1", canary: "0.3.1-canary.2" } }, 1],
    ["past a number an engine took in a run that never reached core", { [CORE]: ["0.3.2-canary.11"], [engine]: ["0.3.2-canary.11", "0.3.2-canary.12"] }, {}, 13],
    ["past core's canary dist-tag, which npm moves before the version list", { [CORE]: ["0.3.2-canary.11"] }, { [CORE]: { canary: "0.3.2-canary.14" } }, 15],
    ["past an engine's canary dist-tag, from a run that never reached core", { [CORE]: ["0.3.2-canary.11"] }, { [CORE]: { canary: "0.3.2-canary.11" }, [engine]: { canary: "0.3.2-canary.12" } }, 13],
    ["ignoring other versions' builds and what is no canary build", { [CORE]: ["0.3.1-canary.40", "0.3.2-next.9", "0.3.2-canary.01", "0.3.2-canary.3.1", "0.3.20-canary.8"] }, { [CORE]: { canary: "0.4.0-canary.2" } }, 1],
  ])("%s", async (_label, lists, tags, expected) => {
    assert.equal(await nextCanaryNumber("0.3.2", CANARY_BUILD_PACKAGES, npm(lists, tags)), expected);
  });

  it("moves past numbers npm already serves while its version list and dist-tags still trail them", async () => {
    const served = [`${engine}@0.3.2-canary.12`, `${CORE}@0.3.2-canary.13`];
    assert.equal(await nextCanaryNumber("0.3.2", CANARY_BUILD_PACKAGES, npm({ [CORE]: ["0.3.2-canary.11"] }, {}, served)), 14);
  });
});

describe("publishedFromOtherCommit", () => {
  const [mine, later] = ["a".repeat(40), "b".repeat(40)];

  it.each([
    ["this run's own build, from a re-run of its failed jobs", { gitHead: mine }, null],
    ["a later run's build at the number this run planned", { gitHead: later }, new RegExp(`built from ${later}, not from this run's ${mine}: a later run published this number first`, "u")],
    ["a build that records no commit", {}, /built from a commit it does not record/u],
  ])("%s", (_label, manifest, expected) => {
    const problem = publishedFromOtherCommit("@neralabs/rerail", "0.3.2-canary.12", manifest, mine);
    if (expected === null) assert.equal(problem, null);
    else assert.match(problem, expected);
  });
});

describe("planCanaryBuild", () => {
  const base = {
    event: "push",
    currentVersion: "0.3.0",
    beforeVersion: "0.3.0",
    changelog: RELEASED,
    canaryNumber: 42,
    distTags: { latest: "0.3.0", next: "0.3.0" },
    changedPaths: ["src/cli/cli.ts"],
  };

  it("publishes <next>-canary.<canaryNumber> for a core-changing push", () => {
    assert.deepEqual(planCanaryBuild(base), {
      publish: true,
      refused: false,
      version: "0.3.1-canary.42",
      reason: `publishing 0.3.1-canary.42 to ${CANARY_TAG}`,
    });
  });

  it("publishes a newer number when canary already holds an earlier canary build", () => {
    const decision = planCanaryBuild({ ...base, canaryNumber: 43, distTags: { latest: "0.3.0", canary: "0.3.1-canary.42" } });
    assert.equal(decision.publish, true);
    assert.equal(decision.version, "0.3.1-canary.43");
  });

  it.each([
    ["next trails currentVersion (plain release in flight)", "0.3.1", "0.3.1", { latest: "0.3.0", next: "0.3.0" }, "0.3.2-canary.42"],
    ["next is unset", "0.3.1", "0.3.1", { latest: "0.3.0" }, "0.3.2-canary.42"],
    ["next holds an in-flight v0.3.1 awaiting promotion", "0.3.0", "0.3.0", { latest: "0.3.0", next: "0.3.1" }, "0.3.1-canary.42"],
    ["next holds a newer preview than canary", "0.3.0", "0.3.0", { latest: "0.3.0", next: "0.4.0-next.1" }, "0.3.1-canary.42"],
  ])("is not blocked by next state: %s", (_label, beforeVersion, currentVersion, distTags, expectedVersion) => {
    const decision = planCanaryBuild({ ...base, beforeVersion, currentVersion, distTags });
    assert.equal(decision.publish, true);
    assert.equal(decision.refused, false);
    assert.equal(decision.version, expectedVersion);
  });

  it("skips a push touching only docs, tests, packs, or CI", () => {
    const decision = planCanaryBuild({
      ...base,
      changedPaths: ["docs/release.md", "test/scripts/main-build.test.mjs", "packs/python/pack.json", ".github/workflows/ci.yml"],
    });
    assert.equal(decision.publish, false);
    assert.equal(decision.refused, false);
    assert.match(decision.reason, /nothing core ships changed/u);
  });

  it("skips a push when package-lock.json only changed pack workspace entries", () => {
    const decision = planCanaryBuild({
      ...base,
      changedPaths: ["package-lock.json"],
      readLock: (ref) => makeLock("0.3.0", { "packs/python": { version: ref === "release" ? "0.1.0" : "0.1.1" } }),
    });
    assert.equal(decision.publish, false);
    assert.equal(decision.refused, false);
  });

  it("publishes when package-lock.json changed non-pack entries", () => {
    const decision = planCanaryBuild({
      ...base,
      changedPaths: ["package-lock.json"],
      readLock: (ref) => makeLock("0.3.0", { "node_modules/chalk": { version: ref === "release" ? "5.0.0" : "5.1.0" } }),
    });
    assert.equal(decision.publish, true);
    assert.equal(decision.version, "0.3.1-canary.42");
  });

  it("skips a Release PR merge push where package.json version changed", () => {
    const decision = planCanaryBuild({
      ...base,
      beforeVersion: "0.3.0",
      currentVersion: "0.3.1",
      changedPaths: ["package.json", "package-lock.json", "CHANGELOG.md", "src/index.ts"],
    });
    assert.equal(decision.publish, false);
    assert.equal(decision.refused, false);
    assert.match(decision.reason, /package\.json version changed \(0\.3\.0 -> 0\.3\.1\)/u);
  });

  it("workflow_dispatch bypasses diff and version-change skip checks while still enforcing publishRefusal", () => {
    const allowed = planCanaryBuild({
      event: "workflow_dispatch",
      currentVersion: "0.3.0",
      beforeVersion: "0.2.9",
      changedPaths: ["docs/release.md"],
      changelog: RELEASED,
      canaryNumber: 50,
      distTags: { latest: "0.3.0", next: "0.3.0" },
    });
    assert.equal(allowed.publish, true);
    assert.equal(allowed.version, "0.3.1-canary.50");

    const refused = planCanaryBuild({
      event: "workflow_dispatch",
      currentVersion: "0.3.0",
      beforeVersion: "0.2.9",
      changedPaths: ["docs/release.md"],
      changelog: RELEASED,
      canaryNumber: 50,
      distTags: { latest: "0.4.0", next: "0.4.0" },
    });
    assert.equal(refused.publish, false);
    assert.equal(refused.refused, true);
    assert.match(refused.reason, /older than latest 0\.4\.0/u);
  });

  it.each([
    ["canary is ahead of planned version", { latest: "0.3.0", canary: "0.3.1-canary.99" }, /older than canary 0\.3\.1-canary\.99/u],
    ["latest is ahead of planned version", { latest: "0.4.0", next: "0.4.0" }, /older than latest 0\.4\.0/u],
  ])("refuses when %s", (_label, distTags, pattern) => {
    const decision = planCanaryBuild({ ...base, canaryNumber: 42, distTags });
    assert.equal(decision.publish, false);
    assert.equal(decision.refused, true);
    assert.equal(decision.version, "0.3.1-canary.42");
    assert.match(decision.reason, pattern);
  });

  it("throws on an unsupported event", () => {
    assert.throws(() => planCanaryBuild({ ...base, event: "pull_request" }), /unsupported event pull_request/u);
  });
});

describe("canary-build.mjs CLI", () => {
  it("plans a core-changing push and writes publish, version, reason to GITHUB_OUTPUT and summary to GITHUB_STEP_SUMMARY", async () => {
    const repo = makeGitCheckout("0.3.0");
    const before = repo.head();
    writeFileSync(join(repo.root, "src", "index.ts"), "export const v = 2;\n");
    const after = repo.commit("change core");
    const output = join(repo.root, "github-output");
    const summary = join(repo.root, "github-summary");
    writeFileSync(output, "");
    writeFileSync(summary, "");

    const { code, printed } = await runCli(
      repo.root,
      ["plan", "--event", "push", "--before", before, "--after", after],
      {
        env: { GITHUB_OUTPUT: output, GITHUB_STEP_SUMMARY: summary },
        readPublishedVersions: async (name) => (name === "@neralabs/rerail" ? ["0.3.0", "0.3.1-canary.11"] : []),
      },
    );
    assert.equal(code, 0);
    assert.match(printed, /Publishing 0\.3\.1-canary\.12 to canary/u);
    assert.deepEqual(parseGithubOutput(readFileSync(output, "utf8")), {
      publish: "true",
      version: "0.3.1-canary.12",
      reason: "publishing 0.3.1-canary.12 to canary",
    });
    assert.match(readFileSync(summary, "utf8"), /Publishing `@neralabs\/rerail@0\.3\.1-canary\.12` under `canary`/u);
  });

  it("skips a docs-only push when no prior canary commit has pending core changes", async () => {
    const repo = makeGitCheckout("0.3.0");
    const before = repo.head();
    writeFileSync(join(repo.root, "docs", "notes.md"), "updated\n");
    const after = repo.commit("docs only");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");
    let readManifest = false;

    const { code } = await runCli(
      repo.root,
      ["plan", "--event", "push", "--before", before, "--after", after],
      {
        env: { GITHUB_OUTPUT: output },
        readDistTags: async () => ({ latest: "0.3.0" }),
        readPublishedManifest: async () => {
          readManifest = true;
          return null;
        },
      },
    );
    assert.equal(code, 0);
    assert.equal(readManifest, false);
    const out = parseGithubOutput(readFileSync(output, "utf8"));
    assert.equal(out.publish, "false");
    assert.equal(out.version, "");
    assert.match(out.reason, /nothing core ships changed/u);
  });

  it("diffs against the published canary gitHead so a docs-only push picks up a previously cancelled core push", async () => {
    const repo = makeGitCheckout("0.3.0");
    const commitA = repo.head();
    writeFileSync(join(repo.root, "src", "index.ts"), "export const v = 2;\n");
    const commitB = repo.commit("core change whose canary run failed");
    writeFileSync(join(repo.root, "docs", "notes.md"), "docs followup\n");
    const commitC = repo.commit("docs only");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");

    assert.equal(
      resolveCanaryDiffBase(repo.root, { canaryCommit: commitA, before: commitB, after: commitC, currentVersion: "0.3.0" }),
      commitA,
    );

    const { code } = await runCli(
      repo.root,
      ["plan", "--event", "push", "--before", commitB, "--after", commitC],
      {
        env: { GITHUB_OUTPUT: output },
        readDistTags: async () => ({ latest: "0.3.0", canary: "0.3.1-canary.10" }),
        readPublishedManifest: async (_name, version) => (version === "0.3.1-canary.10" ? { version, gitHead: commitA } : null),
      },
    );
    assert.equal(code, 0);
    assert.deepEqual(parseGithubOutput(readFileSync(output, "utf8")), {
      publish: "true",
      version: "0.3.1-canary.11",
      reason: "publishing 0.3.1-canary.11 to canary",
    });
  });

  it("skips a re-run of a push whose build is already the canary build, which names its commit as gitHead", async () => {
    const repo = makeGitCheckout("0.3.0");
    const before = repo.head();
    writeFileSync(join(repo.root, "src", "index.ts"), "export const v = 2;\n");
    const after = repo.commit("core change, published as 0.3.1-canary.3");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");

    const { code } = await runCli(
      repo.root,
      ["plan", "--event", "push", "--before", before, "--after", after],
      {
        env: { GITHUB_OUTPUT: output },
        readDistTags: async () => ({ latest: "0.3.0", canary: "0.3.1-canary.3" }),
        readPublishedManifest: async (_name, version) => (version === "0.3.1-canary.3" ? { version, gitHead: after } : null),
      },
    );
    assert.equal(code, 0);
    const out = parseGithubOutput(readFileSync(output, "utf8"));
    assert.equal(out.publish, "false");
    assert.match(out.reason, /nothing core ships changed/u);
  });

  it.each(["push", "workflow_dispatch"])("skips a %s re-run of an older run once a later commit's build is the canary build", async (event) => {
    const repo = makeGitCheckout("0.3.0");
    const before = repo.head();
    writeFileSync(join(repo.root, "src", "index.ts"), "export const v = 2;\n");
    const older = repo.commit("core change whose run failed, re-run later");
    writeFileSync(join(repo.root, "src", "index.ts"), "export const v = 3;\n");
    const newer = repo.commit("core change published as 0.3.1-canary.12");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");

    assert.equal(canaryAheadReason(repo.root, newer, newer), null);
    assert.equal(canaryAheadReason(repo.root, before, older), null);
    assert.equal(canaryAheadReason(repo.root, "not a commit", older), null);
    assert.equal(canaryAheadReason(repo.root, "f".repeat(40), older), null);
    assert.match(canaryAheadReason(repo.root, newer, older), /a later commit than/u);

    const { code } = await runCli(
      repo.root,
      ["plan", "--event", event, "--before", before, "--after", older],
      {
        env: { GITHUB_OUTPUT: output },
        readDistTags: async () => ({ latest: "0.3.0", canary: "0.3.1-canary.12" }),
        readPublishedManifest: async (_name, version) => (version === "0.3.1-canary.12" ? { version, gitHead: newer } : null),
      },
    );
    assert.equal(code, 0);
    const out = parseGithubOutput(readFileSync(output, "utf8"));
    assert.equal(out.publish, "false");
    assert.match(out.reason, new RegExp(`canary build is of ${newer.slice(0, 12)}, a later commit than ${older.slice(0, 12)}`, "u"));
  });

  it("does not walk back across a Release PR version bump when resolving canary gitHead", async () => {
    const repo = makeGitCheckout("0.3.0");
    const commitA = repo.head();
    writeFileSync(join(repo.root, "src", "index.ts"), "export const v = 2;\n");
    repo.commit("core change before release");
    writeFileSync(join(repo.root, "package.json"), `${JSON.stringify({ name: "@neralabs/rerail", version: "0.3.1" }, null, 2)}\n`);
    writeFileSync(join(repo.root, "package-lock.json"), makeLock("0.3.1"));
    const releaseCommit = repo.commit("Release 0.3.1");
    writeFileSync(join(repo.root, "docs", "notes.md"), "docs after release\n");
    const docsCommit = repo.commit("docs only after release");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");

    assert.equal(
      resolveCanaryDiffBase(repo.root, { canaryCommit: commitA, before: releaseCommit, after: docsCommit, currentVersion: "0.3.1" }),
      releaseCommit,
    );

    const { code } = await runCli(
      repo.root,
      ["plan", "--event", "push", "--before", releaseCommit, "--after", docsCommit],
      {
        env: { GITHUB_OUTPUT: output },
        readDistTags: async () => ({ latest: "0.3.0", next: "0.3.1", canary: "0.3.1-canary.10" }),
        readPublishedManifest: async (_name, version) => (version === "0.3.1-canary.10" ? { version, gitHead: commitA } : null),
      },
    );
    assert.equal(code, 0);
    const out = parseGithubOutput(readFileSync(output, "utf8"));
    assert.equal(out.publish, "false");
    assert.equal(out.version, "");
    assert.match(out.reason, /nothing core ships changed/u);
  });

  it("publishes on push when --before is the all-zero SHA", async () => {
    const repo = makeGitCheckout("0.3.0");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");

    const { code } = await runCli(
      repo.root,
      ["plan", "--event", "push", "--before", "0".repeat(40), "--after", repo.head()],
      { env: { GITHUB_OUTPUT: output } },
    );
    assert.equal(code, 0);
    assert.deepEqual(parseGithubOutput(readFileSync(output, "utf8")), {
      publish: "true",
      version: "0.3.1-canary.1",
      reason: "publishing 0.3.1-canary.1 to canary",
    });
  });

  it("skips a Release PR version bump push without querying npm", async () => {
    const repo = makeGitCheckout("0.3.0");
    const before = repo.head();
    writeFileSync(join(repo.root, "package.json"), `${JSON.stringify({ name: "@neralabs/rerail", version: "0.3.1" }, null, 2)}\n`);
    writeFileSync(join(repo.root, "src", "index.ts"), "export const v = 3;\n");
    const after = repo.commit("Release");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");
    let queriedNpm = false;

    const { code, printed } = await runCli(
      repo.root,
      ["plan", "--event", "push", "--before", before, "--after", after],
      {
        env: { GITHUB_OUTPUT: output },
        readDistTags: async () => {
          queriedNpm = true;
          return { latest: "0.3.0" };
        },
      },
    );
    assert.equal(code, 0);
    assert.equal(queriedNpm, false);
    assert.match(printed, /package\.json version changed/u);
    const out = parseGithubOutput(readFileSync(output, "utf8"));
    assert.equal(out.publish, "false");
    assert.equal(out.version, "");
    assert.match(out.reason, /package\.json version changed/u);
  });

  it("plans a number no package of the build has on npm, past one served before npm lists it", async () => {
    const repo = makeGitCheckout("0.3.0");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");
    const [engine] = CANARY_BUILD_PACKAGES;

    const { code } = await runCli(
      repo.root,
      ["plan", "--event", "workflow_dispatch"],
      {
        env: { GITHUB_OUTPUT: output },
        readDistTags: async () => ({ latest: "0.3.0", canary: "0.3.1-canary.4" }),
        readPublishedVersions: async () => ["0.3.1-canary.4"],
        readPublishedManifest: async (name, version) => (version === "0.3.1-canary.4" || (name === engine && version === "0.3.1-canary.5") ? { name, version } : null),
      },
    );
    assert.equal(code, 0);
    assert.equal(parseGithubOutput(readFileSync(output, "utf8")).version, "0.3.1-canary.6");
  });

  it("plans workflow_dispatch even with a docs-only or version-bump --before SHA, and fails with exit 1 when publishRefusal triggers", async () => {
    const repo = makeGitCheckout("0.3.0");
    const beforeDocs = repo.head();
    writeFileSync(join(repo.root, "docs", "notes.md"), "docs only\n");
    const afterDocs = repo.commit("docs only");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");

    const okDocs = await runCli(
      repo.root,
      ["plan", "--event", "workflow_dispatch", "--before", beforeDocs, "--after", afterDocs],
      { env: { GITHUB_OUTPUT: output }, readDistTags: async () => ({ latest: "0.3.0", next: "0.3.1" }) },
    );
    assert.equal(okDocs.code, 0);
    assert.deepEqual(parseGithubOutput(readFileSync(output, "utf8")), {
      publish: "true",
      version: "0.3.1-canary.1",
      reason: "publishing 0.3.1-canary.1 to canary",
    });

    writeFileSync(join(repo.root, "package.json"), `${JSON.stringify({ name: "@neralabs/rerail", version: "0.3.1" }, null, 2)}\n`);
    const afterBump = repo.commit("version bump");
    writeFileSync(output, "");
    const okBump = await runCli(
      repo.root,
      ["plan", "--event", "workflow_dispatch", "--before", afterDocs, "--after", afterBump],
      { env: { GITHUB_OUTPUT: output }, readDistTags: async () => ({ latest: "0.3.0", next: "0.3.1" }) },
    );
    assert.equal(okBump.code, 0);
    assert.deepEqual(parseGithubOutput(readFileSync(output, "utf8")), {
      publish: "true",
      version: "0.3.2-canary.1",
      reason: "publishing 0.3.2-canary.1 to canary",
    });

    writeFileSync(output, "");
    const refused = await runCli(
      repo.root,
      ["plan", "--event", "workflow_dispatch"],
      { env: { GITHUB_OUTPUT: output }, readDistTags: async () => ({ latest: "0.3.0", canary: "0.4.0-canary.2" }) },
    );
    assert.equal(refused.code, 1);
    assert.match(refused.printed, /^::error::.*0\.3\.2-canary\.1 is older than canary 0\.4\.0-canary\.2/u);
    const out = parseGithubOutput(readFileSync(output, "utf8"));
    assert.equal(out.publish, "false");
    assert.equal(out.version, "");
    assert.match(out.reason, /older than canary 0\.4\.0-canary\.2/u);
  });

  it("returns exit code 2 with usage on missing or invalid CLI arguments", async () => {
    const repo = makeGitCheckout("0.3.0");
    assert.equal((await runCli(repo.root, [])).code, 2);
    // The run number no longer names a build: the flag is refused, not ignored.
    assert.equal((await runCli(repo.root, ["plan", "--event", "push", "--run-number", "7"])).code, 2);
    assert.match((await runCli(repo.root, ["bogus"])).printed, /unknown command bogus\nusage:/u);
  });
});
