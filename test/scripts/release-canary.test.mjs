// Automatic `canary` builds from main (scripts/release/candidates/canary-build.mjs and scripts/release/dist-tags.mjs):
// version formatting, independence from `next`, refusal guards, already-published skip, plan branching, and CLI behavior.
// No network.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, describe, it } from "vitest";
import semver from "semver";
import { canaryBuildVersion, main, planCanaryBuild, resolveCanaryDiffBase } from "../../scripts/release/candidates/canary-build.mjs";
import { CANARY_TAG, isCanaryBuildVersion, publishRefusal } from "../../scripts/release/dist-tags.mjs";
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
  return { root, head: () => git("rev-parse", "HEAD").trim(), commit, tag: (name) => git("tag", name) };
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
  } = {},
) {
  const printed = [];
  const code = await main(argv, { root, env, print: (line) => printed.push(line), readDistTags, readPublishedManifest });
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

  it.each([0, -1, 1.5, NaN, "0", "01", "-5", "abc", "", undefined])("refuses invalid runNumber %j", (runNumber) => {
    assert.throws(() => canaryBuildVersion("0.3.0", RELEASED, runNumber), /not a positive integer run number/u);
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

describe("planCanaryBuild", () => {
  const base = {
    event: "schedule",
    currentVersion: "0.3.0",
    changelog: RELEASED,
    runNumber: 42,
    distTags: { latest: "0.3.0", next: "0.3.0" },
    changedPaths: ["src/cli/cli.ts"],
  };

  it("publishes <next>-canary.<runNumber> for a scheduled run after a core change", () => {
    assert.deepEqual(planCanaryBuild(base), {
      publish: true,
      refused: false,
      version: "0.3.1-canary.42",
      reason: `publishing 0.3.1-canary.42 to ${CANARY_TAG}`,
    });
  });

  it("publishes a newer run number when canary already holds an earlier canary build", () => {
    const decision = planCanaryBuild({ ...base, runNumber: 43, distTags: { latest: "0.3.0", canary: "0.3.1-canary.42" } });
    assert.equal(decision.publish, true);
    assert.equal(decision.version, "0.3.1-canary.43");
  });

  it.each([
    ["next trails currentVersion (plain release in flight)", "0.3.1", { latest: "0.3.0", next: "0.3.0" }, "0.3.2-canary.42"],
    ["next is unset", "0.3.1", { latest: "0.3.0" }, "0.3.2-canary.42"],
    ["next holds an in-flight v0.3.1 awaiting promotion", "0.3.0", { latest: "0.3.0", next: "0.3.1" }, "0.3.1-canary.42"],
    ["next holds a newer preview than canary", "0.3.0", { latest: "0.3.0", next: "0.4.0-next.1" }, "0.3.1-canary.42"],
  ])("is not blocked by next state: %s", (_label, currentVersion, distTags, expectedVersion) => {
    const decision = planCanaryBuild({ ...base, currentVersion, distTags });
    assert.equal(decision.publish, true);
    assert.equal(decision.refused, false);
    assert.equal(decision.version, expectedVersion);
  });

  it("skips a scheduled run when only docs, tests, packs, or CI changed", () => {
    const decision = planCanaryBuild({
      ...base,
      changedPaths: ["docs/release.md", "test/scripts/main-build.test.mjs", "packs/python/pack.json", ".github/workflows/ci.yml"],
    });
    assert.equal(decision.publish, false);
    assert.equal(decision.refused, false);
    assert.match(decision.reason, /nothing core ships changed/u);
  });

  it("skips a scheduled run when package-lock.json only changed pack workspace entries", () => {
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

  it("skips cleanly when the planned version is already published on npm", () => {
    const decision = planCanaryBuild({
      ...base,
      distTags: { latest: "0.3.0", canary: "0.3.1-canary.42" },
      alreadyPublished: true,
    });
    assert.equal(decision.publish, false);
    assert.equal(decision.refused, false);
    assert.equal(decision.version, "0.3.1-canary.42");
    assert.match(decision.reason, /already published on npm/u);
  });

  it("workflow_dispatch bypasses the diff check while still enforcing publishRefusal", () => {
    const allowed = planCanaryBuild({
      event: "workflow_dispatch",
      currentVersion: "0.3.0",
      changedPaths: ["docs/release.md"],
      changelog: RELEASED,
      runNumber: 50,
      distTags: { latest: "0.3.0", next: "0.3.0" },
    });
    assert.equal(allowed.publish, true);
    assert.equal(allowed.version, "0.3.1-canary.50");

    const refused = planCanaryBuild({
      event: "workflow_dispatch",
      currentVersion: "0.3.0",
      changedPaths: ["docs/release.md"],
      changelog: RELEASED,
      runNumber: 50,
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
    const decision = planCanaryBuild({ ...base, runNumber: 42, distTags });
    assert.equal(decision.publish, false);
    assert.equal(decision.refused, true);
    assert.equal(decision.version, "0.3.1-canary.42");
    assert.match(decision.reason, pattern);
  });

  it("throws on an unsupported event", () => {
    for (const event of ["push", "pull_request"]) assert.throws(() => planCanaryBuild({ ...base, event }), new RegExp(`unsupported event ${event}`, "u"));
  });
});

describe("canary-build.mjs CLI", () => {
  const CANARY = "0.3.1-canary.10";
  // npm as a scheduled run reads it: `canary` holds CANARY, packed from `gitHead`, and the planned version is unpublished.
  const npmWithCanaryAt = (gitHead, distTags = {}) => ({
    readDistTags: async () => ({ latest: "0.3.0", canary: CANARY, ...distTags }),
    readPublishedManifest: async (_name, version) => (version === CANARY ? { version, gitHead } : null),
  });

  it("plans a scheduled run after a core change and writes publish, version, reason to GITHUB_OUTPUT and summary to GITHUB_STEP_SUMMARY", async () => {
    const repo = makeGitCheckout("0.3.0");
    const canaryCommit = repo.head();
    writeFileSync(join(repo.root, "src", "index.ts"), "export const v = 2;\n");
    const after = repo.commit("change core");
    const output = join(repo.root, "github-output");
    const summary = join(repo.root, "github-summary");
    writeFileSync(output, "");
    writeFileSync(summary, "");

    const { code, printed } = await runCli(
      repo.root,
      ["plan", "--event", "schedule", "--after", after, "--run-number", "12"],
      { env: { GITHUB_OUTPUT: output, GITHUB_STEP_SUMMARY: summary }, ...npmWithCanaryAt(canaryCommit) },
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

  it("skips a scheduled run when only docs changed since the canary build", async () => {
    const repo = makeGitCheckout("0.3.0");
    const canaryCommit = repo.head();
    writeFileSync(join(repo.root, "docs", "notes.md"), "updated\n");
    const after = repo.commit("docs only");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");

    const { code } = await runCli(repo.root, ["plan", "--event", "schedule", "--after", after, "--run-number", "13"], {
      env: { GITHUB_OUTPUT: output },
      ...npmWithCanaryAt(canaryCommit),
    });
    assert.equal(code, 0);
    const out = parseGithubOutput(readFileSync(output, "utf8"));
    assert.equal(out.publish, "false");
    assert.equal(out.version, "");
    assert.match(out.reason, /nothing core ships changed since the last canary build/u);
  });

  it("diffs against the published canary gitHead so a run after docs picks up an earlier core change whose run failed", async () => {
    const repo = makeGitCheckout("0.3.0");
    const commitA = repo.head();
    writeFileSync(join(repo.root, "src", "index.ts"), "export const v = 2;\n");
    const commitB = repo.commit("core change whose canary run failed");
    writeFileSync(join(repo.root, "docs", "notes.md"), "docs followup\n");
    const commitC = repo.commit("docs only");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");

    assert.equal(resolveCanaryDiffBase(repo.root, { canaryCommit: commitA, released: commitB, after: commitC, currentVersion: "0.3.0" }), commitA);

    const { code } = await runCli(repo.root, ["plan", "--event", "schedule", "--after", commitC, "--run-number", "20"], {
      env: { GITHUB_OUTPUT: output },
      ...npmWithCanaryAt(commitA),
    });
    assert.equal(code, 0);
    assert.deepEqual(parseGithubOutput(readFileSync(output, "utf8")), {
      publish: "true",
      version: "0.3.1-canary.20",
      reason: "publishing 0.3.1-canary.20 to canary",
    });
  });

  // The night after a Release pull request merge: the canary build predates the version bump, so the run diffs from the
  // release tag, and publishes only when something core ships changed after it.
  it("diffs from the release tag v<version>, never walking back across a Release PR version bump to the canary gitHead", async () => {
    const repo = makeGitCheckout("0.3.0");
    const commitA = repo.head();
    writeFileSync(join(repo.root, "src", "index.ts"), "export const v = 2;\n");
    repo.commit("core change before release");
    writeFileSync(join(repo.root, "package.json"), `${JSON.stringify({ name: "@neralabs/rerail", version: "0.3.1" }, null, 2)}\n`);
    writeFileSync(join(repo.root, "package-lock.json"), makeLock("0.3.1"));
    const releaseCommit = repo.commit("Release 0.3.1");
    repo.tag("v0.3.1");
    writeFileSync(join(repo.root, "docs", "notes.md"), "docs after release\n");
    const docsCommit = repo.commit("docs only after release");
    const output = join(repo.root, "github-output");
    const npm = npmWithCanaryAt(commitA, { next: "0.3.1" });

    assert.equal(resolveCanaryDiffBase(repo.root, { canaryCommit: commitA, released: releaseCommit, after: docsCommit, currentVersion: "0.3.1" }), releaseCommit);

    for (const [after, runNumber] of [[releaseCommit, "21"], [docsCommit, "22"]]) {
      writeFileSync(output, "");
      const { code } = await runCli(repo.root, ["plan", "--event", "schedule", "--after", after, "--run-number", runNumber], { env: { GITHUB_OUTPUT: output }, ...npm });
      assert.equal(code, 0);
      const out = parseGithubOutput(readFileSync(output, "utf8"));
      assert.equal(out.publish, "false", after);
      assert.match(out.reason, /nothing core ships changed/u);
    }

    writeFileSync(join(repo.root, "src", "index.ts"), "export const v = 3;\n");
    const coreCommit = repo.commit("core change after release");
    writeFileSync(output, "");
    const { code } = await runCli(repo.root, ["plan", "--event", "schedule", "--after", coreCommit, "--run-number", "23"], { env: { GITHUB_OUTPUT: output }, ...npm });
    assert.equal(code, 0);
    assert.equal(parseGithubOutput(readFileSync(output, "utf8")).version, "0.3.2-canary.23");
  });

  it("publishes a scheduled run with neither a canary build nor a release tag to diff from", async () => {
    const repo = makeGitCheckout("0.3.0");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");

    const { code, printed } = await runCli(repo.root, ["plan", "--event", "schedule", "--after", repo.head(), "--run-number", "16"], { env: { GITHUB_OUTPUT: output } });
    assert.equal(code, 0);
    assert.match(printed, /No commit to diff from/u);
    assert.deepEqual(parseGithubOutput(readFileSync(output, "utf8")), {
      publish: "true",
      version: "0.3.1-canary.16",
      reason: "publishing 0.3.1-canary.16 to canary",
    });
  });

  it("skips cleanly with exit 0 when readPublishedManifest reports the version already exists on npm", async () => {
    const repo = makeGitCheckout("0.3.0");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");

    const { code, printed } = await runCli(
      repo.root,
      ["plan", "--event", "workflow_dispatch", "--run-number", "15"],
      {
        env: { GITHUB_OUTPUT: output },
        readDistTags: async () => ({ latest: "0.3.0", canary: "0.3.1-canary.15" }),
        readPublishedManifest: async (name, version) => ({ name, version }),
      },
    );
    assert.equal(code, 0);
    assert.match(printed, /already published on npm/u);
    const out = parseGithubOutput(readFileSync(output, "utf8"));
    assert.equal(out.publish, "false");
    assert.equal(out.version, "");
    assert.match(out.reason, /already published on npm/u);
  });

  it("plans workflow_dispatch whatever changed since the canary build, and fails with exit 1 when publishRefusal triggers", async () => {
    const repo = makeGitCheckout("0.3.0");
    const canaryCommit = repo.head();
    writeFileSync(join(repo.root, "docs", "notes.md"), "docs only\n");
    const afterDocs = repo.commit("docs only");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");

    const okDocs = await runCli(
      repo.root,
      ["plan", "--event", "workflow_dispatch", "--after", afterDocs, "--run-number", "15"],
      { env: { GITHUB_OUTPUT: output }, ...npmWithCanaryAt(canaryCommit, { next: "0.3.1" }) },
    );
    assert.equal(okDocs.code, 0);
    assert.deepEqual(parseGithubOutput(readFileSync(output, "utf8")), {
      publish: "true",
      version: "0.3.1-canary.15",
      reason: "publishing 0.3.1-canary.15 to canary",
    });

    writeFileSync(join(repo.root, "package.json"), `${JSON.stringify({ name: "@neralabs/rerail", version: "0.3.1" }, null, 2)}\n`);
    const afterBump = repo.commit("version bump");
    writeFileSync(output, "");
    const okBump = await runCli(
      repo.root,
      ["plan", "--event", "workflow_dispatch", "--after", afterBump, "--run-number", "16"],
      { env: { GITHUB_OUTPUT: output }, ...npmWithCanaryAt(canaryCommit, { next: "0.3.1" }) },
    );
    assert.equal(okBump.code, 0);
    assert.deepEqual(parseGithubOutput(readFileSync(output, "utf8")), {
      publish: "true",
      version: "0.3.2-canary.16",
      reason: "publishing 0.3.2-canary.16 to canary",
    });

    writeFileSync(output, "");
    let checkedManifest = false;
    const refused = await runCli(
      repo.root,
      ["plan", "--event", "workflow_dispatch", "--run-number", "15"],
      {
        env: { GITHUB_OUTPUT: output },
        readDistTags: async () => ({ latest: "0.3.0", canary: "0.3.2-canary.99" }),
        readPublishedManifest: async () => {
          checkedManifest = true;
          return null;
        },
      },
    );
    assert.equal(refused.code, 1);
    assert.equal(checkedManifest, false);
    assert.match(refused.printed, /^::error::.*older than canary 0\.3\.2-canary\.99/u);
    const out = parseGithubOutput(readFileSync(output, "utf8"));
    assert.equal(out.publish, "false");
    assert.equal(out.version, "");
    assert.match(out.reason, /older than canary 0\.3\.2-canary\.99/u);
  });

  it("returns exit code 2 with usage on missing or invalid CLI arguments", async () => {
    const repo = makeGitCheckout("0.3.0");
    assert.equal((await runCli(repo.root, [])).code, 2);
    assert.equal((await runCli(repo.root, ["plan", "--event", "schedule", "--run-number", "0"])).code, 2);
    assert.match((await runCli(repo.root, ["plan", "--event", "push", "--run-number", "1"])).printed, /--event must be schedule or workflow_dispatch/u);
    assert.match((await runCli(repo.root, ["bogus"])).printed, /unknown command bogus\nusage:/u);
  });
});
