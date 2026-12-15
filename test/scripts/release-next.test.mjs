// Automatic `next` release candidates from main (scripts/release/candidates/next-build.mjs and
// scripts/release/dist-tags.mjs): version formatting, in-flight release race guard, plan branching, and CLI behavior.
// No network.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, describe, it } from "vitest";
import semver from "semver";
import { isNextBuildVersion, main, nextBuildVersion, planNextBuild } from "../../scripts/release/candidates/next-build.mjs";
import { nextInFlightRefusal, nextPublishRefusal, publishRefusal } from "../../scripts/release/dist-tags.mjs";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

const scratch = mkdtempSync(join(tmpdir(), "release-next-"));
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

async function runCli(root, argv, { env = {}, readDistTags = async () => ({ latest: "0.3.0", next: "0.3.0" }) } = {}) {
  const printed = [];
  const code = await main(argv, { root, env, print: (line) => printed.push(line), readDistTags });
  return { code, printed: printed.join("\n") };
}

describe("nextBuildVersion and isNextBuildVersion", () => {
  it("formats <nextCoreVersion>-next.<N>, strictly increasing and below the next plain release", () => {
    const first = nextBuildVersion("0.3.0", RELEASED, 101);
    const second = nextBuildVersion("0.3.0", RELEASED, "102");
    assert.equal(first, "0.3.1-next.101");
    assert.equal(second, "0.3.1-next.102");
    assert.ok(semver.gt(first, "0.3.0"));
    assert.ok(semver.lt(first, second));
    assert.ok(semver.lt(second, "0.3.1"));
    assert.equal(publishRefusal("0.3.1", "next", { latest: "0.3.0", next: second }), null);
  });

  it("uses the changelog's unreleased heading version when set", () => {
    assert.equal(nextBuildVersion("0.3.0", "# Changelog\n\n## 0.4.0 (unreleased)\n\nLead.\n", 7), "0.4.0-next.7");
  });

  it.each([0, -1, 1.5, NaN, "0", "01", "-5", "abc", "", undefined])("refuses invalid runNumber %j", (runNumber) => {
    assert.throws(() => nextBuildVersion("0.3.0", RELEASED, runNumber), /not a positive integer run number/u);
  });

  it("refuses a changelog unreleased heading that already carries a prerelease", () => {
    assert.throws(
      () => nextBuildVersion("0.3.0", "# Changelog\n\n## 0.3.1-beta.1 (unreleased)\n", 5),
      /not a plain X\.Y\.Z version/u,
    );
  });

  it.each([
    ["0.3.1-next.1", true],
    ["0.3.1-next.102", true],
    ["1.2.3-next.99999", true],
    ["0.3.1", false],
    ["0.3.1-next.0", false],
    ["0.3.1-next.01", false],
    ["0.3.1-next.1.2", false],
    ["0.3.1-beta.1", false],
    ["0.3.1-main.g7c883c3", false],
    ["v0.3.1-next.1", false],
    ["", false],
  ])("isNextBuildVersion(%j) is %s", (version, expected) => {
    assert.equal(isNextBuildVersion(version), expected);
  });
});

describe("nextInFlightRefusal and nextPublishRefusal", () => {
  it.each([
    ["next matches currentVersion", "0.3.0", { latest: "0.3.0", next: "0.3.0" }, false],
    ["next is ahead of currentVersion on an earlier next candidate", "0.3.0", { latest: "0.3.0", next: "0.3.1-next.42" }, false],
    ["next is unset", "0.3.0", { latest: "0.3.0" }, true],
    ["next trails currentVersion (plain release in flight)", "0.3.1", { latest: "0.3.0", next: "0.3.0" }, true],
    ["next holds prerelease of currentVersion (plain release in flight)", "0.3.1", { latest: "0.3.0", next: "0.3.1-next.42" }, true],
  ])("%s", (_label, current, distTags, refused) => {
    const result = nextInFlightRefusal(current, distTags);
    assert.equal(result !== null, refused);
  });

  it.each([
    ["allows moving forward on next", "0.3.1-next.43", "0.3.0", { latest: "0.3.0", next: "0.3.1-next.42" }, false],
    ["allows idempotent re-run of the same version", "0.3.1-next.42", "0.3.0", { latest: "0.3.0", next: "0.3.1-next.42" }, false],
    ["refuses when plain release is in flight", "0.3.2-next.43", "0.3.1", { latest: "0.3.0", next: "0.3.1-next.42" }, true],
    ["refuses when plain release shipped while building", "0.3.1-next.42", "0.3.0", { latest: "0.3.0", next: "0.3.1" }, true],
    ["refuses when a newer preview is already on next", "0.3.1-next.42", "0.3.0", { latest: "0.3.0", next: "0.3.1-next.99" }, true],
    ["refuses when latest is ahead", "0.3.1-next.42", "0.3.0", { latest: "0.4.0", next: "0.4.0" }, true],
  ])("nextPublishRefusal: %s", (_label, version, current, distTags, refused) => {
    assert.equal(nextPublishRefusal(version, current, distTags) !== null, refused);
  });
});

describe("planNextBuild", () => {
  const base = {
    event: "push",
    currentVersion: "0.3.0",
    beforeVersion: "0.3.0",
    changelog: RELEASED,
    runNumber: 42,
    distTags: { latest: "0.3.0", next: "0.3.0" },
    changedPaths: ["src/cli/cli.ts"],
  };

  it("publishes <next>-next.<runNumber> for a core-changing push when next >= current", () => {
    assert.deepEqual(planNextBuild(base), {
      publish: true,
      refused: false,
      version: "0.3.1-next.42",
      reason: "publishing 0.3.1-next.42 to next",
    });
  });

  it("publishes a newer run number when next already holds an earlier next candidate", () => {
    const decision = planNextBuild({ ...base, runNumber: 43, distTags: { latest: "0.3.0", next: "0.3.1-next.42" } });
    assert.equal(decision.publish, true);
    assert.equal(decision.version, "0.3.1-next.43");
  });

  it("skips a push touching only docs, tests, packs, or CI", () => {
    const decision = planNextBuild({
      ...base,
      changedPaths: ["docs/release.md", "test/scripts/main-build.test.mjs", "packs/python/pack.json", ".github/workflows/ci.yml"],
    });
    assert.equal(decision.publish, false);
    assert.equal(decision.refused, false);
    assert.match(decision.reason, /nothing core ships changed/u);
  });

  it("skips a push when package-lock.json only changed pack workspace entries", () => {
    const decision = planNextBuild({
      ...base,
      changedPaths: ["package-lock.json"],
      readLock: (ref) => makeLock("0.3.0", { "packs/python": { version: ref === "release" ? "0.1.0" : "0.1.1" } }),
    });
    assert.equal(decision.publish, false);
    assert.equal(decision.refused, false);
  });

  it("publishes when package-lock.json changed non-pack entries", () => {
    const decision = planNextBuild({
      ...base,
      changedPaths: ["package-lock.json"],
      readLock: (ref) => makeLock("0.3.0", { "node_modules/chalk": { version: ref === "release" ? "5.0.0" : "5.1.0" } }),
    });
    assert.equal(decision.publish, true);
    assert.equal(decision.version, "0.3.1-next.42");
  });

  it("skips a Release PR merge push where package.json version changed", () => {
    const decision = planNextBuild({
      ...base,
      beforeVersion: "0.3.0",
      currentVersion: "0.3.1",
      changedPaths: ["package.json", "package-lock.json", "CHANGELOG.md", "src/index.ts"],
    });
    assert.equal(decision.publish, false);
    assert.equal(decision.refused, false);
    assert.match(decision.reason, /package\.json version changed \(0\.3\.0 -> 0\.3\.1\)/u);
  });

  it.each([
    ["next trails currentVersion", { latest: "0.3.0", next: "0.3.1-next.41" }],
    ["next is missing", { latest: "0.3.0" }],
  ])("skips a push when plain release is in flight (%s)", (_label, distTags) => {
    const decision = planNextBuild({ ...base, beforeVersion: "0.3.1", currentVersion: "0.3.1", distTags });
    assert.equal(decision.publish, false);
    assert.equal(decision.refused, false);
    assert.match(decision.reason, /has not reached npm's next dist-tag yet/u);
  });

  it("workflow_dispatch bypasses diff checks while still enforcing the in-flight guard", () => {
    const allowed = planNextBuild({
      event: "workflow_dispatch",
      currentVersion: "0.3.0",
      changelog: RELEASED,
      runNumber: 50,
      distTags: { latest: "0.3.0", next: "0.3.0" },
    });
    assert.equal(allowed.publish, true);
    assert.equal(allowed.version, "0.3.1-next.50");

    const waiting = planNextBuild({
      event: "workflow_dispatch",
      currentVersion: "0.3.1",
      changelog: RELEASED,
      runNumber: 51,
      distTags: { latest: "0.3.0", next: "0.3.1-next.50" },
    });
    assert.equal(waiting.publish, false);
    assert.equal(waiting.refused, false);
    assert.match(waiting.reason, /has not reached npm's next dist-tag yet/u);
  });

  it("refuses when next is already ahead of the computed version", () => {
    const decision = planNextBuild({
      ...base,
      runNumber: 42,
      distTags: { latest: "0.3.0", next: "0.3.1-next.99" },
    });
    assert.equal(decision.publish, false);
    assert.equal(decision.refused, true);
    assert.equal(decision.version, "0.3.1-next.42");
    assert.match(decision.reason, /older than next 0\.3\.1-next\.99/u);
  });

  it("throws on an unsupported event", () => {
    assert.throws(() => planNextBuild({ ...base, event: "pull_request" }), /unsupported event pull_request/u);
  });
});

describe("next-build.mjs CLI", () => {
  it("plans a core-changing push and writes GITHUB_OUTPUT and GITHUB_STEP_SUMMARY", async () => {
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
      ["plan", "--event", "push", "--before", before, "--after", after, "--run-number", "12"],
      { env: { GITHUB_OUTPUT: output, GITHUB_STEP_SUMMARY: summary } },
    );
    assert.equal(code, 0);
    assert.match(printed, /Publishing 0\.3\.1-next\.12 to next/u);
    assert.equal(readFileSync(output, "utf8"), "publish=true\nversion=0.3.1-next.12\n");
    assert.match(readFileSync(summary, "utf8"), /Publishing `@neralabs\/rerail@0\.3\.1-next\.12` under `next`/u);
  });

  it("skips a docs-only push without querying npm", async () => {
    const repo = makeGitCheckout("0.3.0");
    const before = repo.head();
    writeFileSync(join(repo.root, "docs", "notes.md"), "updated\n");
    const after = repo.commit("docs only");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");
    let queriedNpm = false;

    const { code } = await runCli(
      repo.root,
      ["plan", "--event", "push", "--before", before, "--after", after, "--run-number", "13"],
      {
        env: { GITHUB_OUTPUT: output },
        readDistTags: async () => {
          queriedNpm = true;
          return { latest: "0.3.0", next: "0.3.0" };
        },
      },
    );
    assert.equal(code, 0);
    assert.equal(queriedNpm, false);
    assert.equal(readFileSync(output, "utf8"), "publish=false\n");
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
      ["plan", "--event", "push", "--before", before, "--after", after, "--run-number", "14"],
      {
        env: { GITHUB_OUTPUT: output },
        readDistTags: async () => {
          queriedNpm = true;
          return { latest: "0.3.0", next: "0.3.0" };
        },
      },
    );
    assert.equal(code, 0);
    assert.equal(queriedNpm, false);
    assert.match(printed, /package\.json version changed/u);
    assert.equal(readFileSync(output, "utf8"), "publish=false\n");
  });

  it("plans workflow_dispatch without a before SHA and fails with exit 1 when publishRefusal triggers", async () => {
    const repo = makeGitCheckout("0.3.0");
    const output = join(repo.root, "github-output");
    writeFileSync(output, "");

    const ok = await runCli(
      repo.root,
      ["plan", "--event", "workflow_dispatch", "--before", "", "--after", repo.head(), "--run-number", "15"],
      { env: { GITHUB_OUTPUT: output }, readDistTags: async () => ({ latest: "0.3.0", next: "0.3.0" }) },
    );
    assert.equal(ok.code, 0);
    assert.equal(readFileSync(output, "utf8"), "publish=true\nversion=0.3.1-next.15\n");

    writeFileSync(output, "");
    const refused = await runCli(
      repo.root,
      ["plan", "--event", "workflow_dispatch", "--run-number", "15"],
      { env: { GITHUB_OUTPUT: output }, readDistTags: async () => ({ latest: "0.3.0", next: "0.3.1-next.99" }) },
    );
    assert.equal(refused.code, 1);
    assert.match(refused.printed, /^::error::.*older than next 0\.3\.1-next\.99/u);
    assert.equal(readFileSync(output, "utf8"), "publish=false\n");
  });

  it("returns exit code 2 with usage on missing or invalid CLI arguments", async () => {
    const repo = makeGitCheckout("0.3.0");
    assert.equal((await runCli(repo.root, [])).code, 2);
    assert.equal((await runCli(repo.root, ["plan", "--event", "push", "--run-number", "0"])).code, 2);
    assert.match((await runCli(repo.root, ["bogus"])).printed, /unknown command bogus\nusage:/u);
  });
});
