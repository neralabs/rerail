// The version of a build of main, which the release journeys test nightly (scripts/release/candidates/main-build.mjs):
// what `version` names for a commit, and what `stamp` writes. No network.

import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, describe, it } from "vitest";
import semver from "semver";
import { isMainBuildVersion, main, mainBuildVersion } from "../../scripts/release/candidates/main-build.mjs";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

const scratch = mkdtempSync(join(tmpdir(), "main-build-"));
afterAll(() => removeFolderSync(scratch));

const COMMIT = "7c883c3773aa0e1b6f0c1d2e3f405162738495a6";
const RELEASED = "# Changelog\n\n## 0.2.4 (2026-12-04)\n\n- A change.\n";

/** A checkout whose core is `version`, with `changelog` as its CHANGELOG.md. */
function checkout(version, changelog = RELEASED) {
  const root = mkdtempSync(join(scratch, "repo-"));
  writeFileSync(join(root, "package.json"), `${JSON.stringify({ name: "@neralabs/rerail", version, dependencies: {} }, null, 2)}\n`);
  writeFileSync(join(root, "package-lock.json"), `${JSON.stringify({ name: "@neralabs/rerail", version, packages: { "": { name: "@neralabs/rerail", version }, "node_modules/semver": { version: "7.8.5" } } }, null, 2)}\n`);
  writeFileSync(join(root, "CHANGELOG.md"), changelog);
  return root;
}

function run(root, argv, env = {}) {
  const printed = [];
  const code = main(argv, { root, env, print: (line) => printed.push(line) });
  return { code, printed: printed.join("\n") };
}

describe("the version of a build of main", () => {
  it("is a prerelease of core's next release, named for the commit", () => {
    assert.equal(mainBuildVersion("0.2.4", RELEASED, COMMIT), "0.2.5-main.g7c883c3");
    assert.equal(semver.valid("0.2.5-main.g7c883c3"), "0.2.5-main.g7c883c3");
  });

  it("takes the version the changelog's unreleased heading names, as the next release does", () => {
    assert.equal(mainBuildVersion("0.2.4", "# Changelog\n\n## 0.3.0 (unreleased)\n\nA lead.\n", COMMIT), "0.3.0-main.g7c883c3");
  });

  it("is newer than the release main names and every release before it, so an update moves to it", () => {
    const build = mainBuildVersion("0.2.4", RELEASED, COMMIT);
    for (const released of ["0.2.4", "0.2.4-next.2", "0.2.3", "0.1.4"]) assert.ok(semver.gt(build, released), released);
  });

  it("is admitted by a pack's core range written for the release it is a prerelease of, and for an earlier one", () => {
    const build = mainBuildVersion("0.2.4", RELEASED, COMMIT);
    // npm's own reading of a range, with no prereleases of other releases, and Rerail's, which includes them.
    assert.ok(semver.satisfies(build, ">=0.2.5-0"));
    assert.ok(semver.satisfies(build, ">=0.2.4-0", { includePrerelease: true }));
  });

  it("stays a valid version for a commit id that is all digits or starts with a zero", () => {
    for (const commit of ["0123456789abcdef0123456789abcdef01234567", "1234567890123456789012345678901234567890"]) {
      const build = mainBuildVersion("0.2.4", RELEASED, commit);
      assert.equal(semver.valid(build), build);
      assert.ok(isMainBuildVersion(build));
    }
  });

  it("refuses what is not a commit id", () => {
    assert.throws(() => mainBuildVersion("0.2.4", RELEASED, "main"), /main is not a commit id/u);
  });

  it("is told apart from a release and a release's preview", () => {
    assert.ok(isMainBuildVersion("0.2.5-main.g7c883c3"));
    for (const other of ["0.2.5", "0.2.5-next.1", "main", "v0.2.5-main.g7c883c3"]) assert.equal(isMainBuildVersion(other), false, other);
  });
});

describe("main-build.mjs", () => {
  it("prints the version of the checkout's build at a commit, and sets it as a step output", () => {
    const root = checkout("0.2.4");
    const output = join(root, "output");
    writeFileSync(output, "");
    const { code, printed } = run(root, ["version", "--commit", COMMIT], { GITHUB_OUTPUT: output });
    assert.equal(code, 0);
    assert.equal(printed, "0.2.5-main.g7c883c3");
    assert.equal(readFileSync(output, "utf8"), "version=0.2.5-main.g7c883c3\n");
  });

  it.each(["0.2.5-main.g7c883c3", "0.2.5-canary.42"])(
    "stamps %s into package.json and the lockfile's root entries, and nothing else",
    (version) => {
      const root = checkout("0.2.4");
      assert.equal(run(root, ["stamp", "--version", version]).code, 0);
      assert.deepEqual(JSON.parse(readFileSync(join(root, "package.json"), "utf8")), { name: "@neralabs/rerail", version, dependencies: {} });
      assert.deepEqual(JSON.parse(readFileSync(join(root, "package-lock.json"), "utf8")), {
        name: "@neralabs/rerail",
        version,
        packages: { "": { name: "@neralabs/rerail", version }, "node_modules/semver": { version: "7.8.5" } },
      });
    },
  );

  it("writes gitHead into package.json when stamp receives --commit, and refuses non-40-hex commits", () => {
    const root = checkout("0.2.4");
    assert.equal(run(root, ["stamp", "--version", "0.2.5-canary.42", "--commit", COMMIT]).code, 0);
    assert.deepEqual(JSON.parse(readFileSync(join(root, "package.json"), "utf8")), {
      name: "@neralabs/rerail",
      version: "0.2.5-canary.42",
      dependencies: {},
      gitHead: COMMIT,
    });

    const badRoot = checkout("0.2.4");
    const bad = run(badRoot, ["stamp", "--version", "0.2.5-canary.42", "--commit", "7c883c3"]);
    assert.equal(bad.code, 2);
    assert.match(bad.printed, /--commit must be a 40-character hexadecimal commit sha/u);
    assert.equal(JSON.parse(readFileSync(join(badRoot, "package.json"), "utf8")).version, "0.2.4");
  });

  it.each(["0.2.5", "0.2.5-beta.1", "0.2.5-next.1", "0.2.5-canary.0", "0.2.5-alpha.1"])(
    "stamps only a main or canary build version, refusing %s",
    (version) => {
      const root = checkout("0.2.4");
      const { code, printed } = run(root, ["stamp", "--version", version]);
      assert.equal(code, 2);
      assert.match(printed, new RegExp(`${version.replaceAll(".", "\\.")} is not the version of a build of main`, "u"));
      assert.equal(JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version, "0.2.4");
    },
  );

  it("answers a missing option or an unknown command with its usage", () => {
    const root = checkout("0.2.4");
    assert.equal(run(root, ["version"]).code, 2);
    assert.match(run(root, ["publish"]).printed, /unknown command publish\nusage:/u);
  });
});
