// scripts/release/prep/rules.mjs: the rules the release-prep run decides by (docs/release.md, "Release-prep pull
// request"): the watermark in the prep PR's description, the merged pull requests since it, whether a run has work,
// and the paths and package.json keys the agent may edit.

import { describe, expect, it } from "vitest";
import { mergedPullRequests, packageJsonRefusal, PREP_BRANCH, prepPathRefusal, prepTitle, readWatermark, RELEASE_BRANCH, runKind, withWatermark } from "../../scripts/release/prep/rules.mjs";

describe("watermark", () => {
  it("reads and rewrites the marker", () => {
    const sha = "a".repeat(40);
    expect(readWatermark(`text\n<!-- release-prep-through: ${sha} -->`)).toBe(sha);
    expect(readWatermark("no marker")).toBeNull();
    expect(readWatermark(withWatermark(withWatermark("x", "b".repeat(40)), sha))).toBe(sha);
    expect(withWatermark(withWatermark("x", sha), sha).match(/release-prep-through/g)).toHaveLength(1);
    expect(readWatermark(withWatermark("<!-- release-prep-through: " + "c".repeat(40) + " -->", "d".repeat(40)))).toBe("d".repeat(40));
  });

  it("writes the sha as it is, whatever it holds", () => {
    expect(withWatermark(withWatermark("x", "a".repeat(40)), "$&$1")).toContain("through: $&$1 -->");
  });
});

describe("mergedPullRequests", () => {
  it("takes squash merges and skips other commits", () => {
    const log = `${"1".repeat(40)}\tRules: a fix (#1201)\n${"2".repeat(40)}\tRelease (#1099)\n${"3".repeat(40)}\tlocal commit`;
    expect(mergedPullRequests(log).map((pr) => pr.number)).toEqual([1201, 1099]);
  });

  it("keeps the sha and the title without the number", () => {
    expect(mergedPullRequests(`${"1".repeat(40)}\tRules: a fix (#1201)\n`)).toEqual([{ sha: "1".repeat(40), number: 1201, title: "Rules: a fix" }]);
  });
});

describe("runKind", () => {
  it("skips when nothing merged, or only the prep and Release PRs merged", () => {
    expect(runKind({ merged: [], full: false, stableMoved: false })).toBe("skip");
    expect(runKind({ merged: [{ number: 1, head: PREP_BRANCH }, { number: 2, head: RELEASE_BRANCH }], full: false, stableMoved: false })).toBe("skip");
  });
  it("is full when asked or when stable moved, even with nothing merged", () => {
    expect(runKind({ merged: [], full: true, stableMoved: false })).toBe("full");
    expect(runKind({ merged: [], full: false, stableMoved: true })).toBe("full");
  });
  it("is incremental for any other merged PR", () => {
    expect(runKind({ merged: [{ number: 3, head: "ggiangi/x" }], full: false, stableMoved: false })).toBe("incremental");
  });
});

describe("prepPathRefusal", () => {
  it.each(["CHANGELOG.md", ".changelog/fixed-x.md", ".changeset/fixed-y.md", "packs/php/CHANGELOG.md", "README.md",
    "docs/release.md", "context7.json", "packs/php/README.md", "skills/rerail-create/SKILL.md",
    "plugins/claude/skills/install/SKILL.md", "package.json", "packs/php/package.json", "docs/a/b.md", "skills/a/b/c.md", "plugins/x/skills/y.md"])("allows %s", (path) => expect(prepPathRefusal(path)).toBeNull());
  it.each(["src/cli/cli.ts", "src/harness/rerail-commands.ts", ".github/workflows/ci.yml", "skills/x/script.mjs",
    "test/a.test.ts", "package-lock.json", "packs/php/rules/README.md", "packs/php/x/CHANGELOG.md", "plugins/claude/commands/x.md",
    "docs/rule-syntax/lib/core.rerail", "docs/images/x.png", ".changeset/config.json", ".changelog/a/b.md", "docs/../src/cli/cli.ts", "skills/../.github/x.md", "/docs/a.md"])("refuses %s", (path) => expect(prepPathRefusal(path)).toMatch(/release prep/));
  it("refuses a Markdown file under what core ships from docs/", () => expect(prepPathRefusal("docs/rule-syntax/lib/notes.md")).toMatch(/release prep/));
  it("names the path and where the rule is written", () => {
    expect(prepPathRefusal("src/a.ts")).toBe("`src/a.ts` is not a path release prep edits (docs/release.md, \"Release-prep pull request\")");
  });
});

describe("packageJsonRefusal", () => {
  const base = JSON.stringify({ name: "p", version: "1.0.0", keywords: ["a"] }, null, 2);
  it("allows keywords and repository only", () => {
    expect(packageJsonRefusal(base, JSON.stringify({ name: "p", version: "1.0.0", keywords: ["a", "b"], repository: "r" }, null, 2))).toBeNull();
    expect(packageJsonRefusal(base, JSON.stringify({ name: "p", version: "1.0.1", keywords: ["a"] }, null, 2))).toMatch(/version/);
  });
  it("names the first other key that differs, including one added or removed", () => {
    expect(packageJsonRefusal(base, JSON.stringify({ name: "p", version: "1.0.0", keywords: ["a"], scripts: {} }))).toMatch(/scripts/);
    expect(packageJsonRefusal(base, JSON.stringify({ version: "1.0.0", keywords: ["a"] }))).toMatch(/name/);
  });
});

it("titles the PR by version", () => expect(prepTitle("0.2.3")).toBe("Release prep: 0.2.3"));
