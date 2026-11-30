// scripts/release/prep/rules.mjs: the rules the release-prep run decides by (docs/release.md, "Release-prep pull
// request"): the watermark in the prep PR's description, the merged pull requests since it, whether a run has work,
// and the paths and package.json keys the agent may edit.

import { describe, expect, it } from "vitest";
import { planRun } from "../../scripts/release/prep/plan.mjs";
import { mergedPullRequests, packageJsonRefusal, PREP_BRANCH, prepPathRefusal, prepTitle, readStableMark, readWatermark, RELEASE_BRANCH, runKind, withStableMark, withWatermark } from "../../scripts/release/prep/rules.mjs";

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

describe("stable mark", () => {
  it("reads and rewrites the marker, keeping one", () => {
    expect(readStableMark("text\n<!-- release-prep-stable: 0.2.1 -->")).toBe("0.2.1");
    expect(readStableMark("no marker")).toBeNull();
    expect(readStableMark(withStableMark(withStableMark("x", "0.2.1"), "0.3.0-rc.1"))).toBe("0.3.0-rc.1");
    expect(withStableMark(withStableMark("x", "0.2.1"), "0.2.2").match(/release-prep-stable/g)).toHaveLength(1);
  });

  it("writes the version as it is, whatever it holds", () => {
    expect(withStableMark(withStableMark("x", "0.2.1"), "$&$1")).toContain("stable: $&$1 -->");
  });

  it("is independent of the watermark", () => {
    const body = withStableMark(withWatermark("x", "a".repeat(40)), "0.2.1");
    expect(readWatermark(body)).toBe("a".repeat(40));
    expect(readStableMark(body)).toBe("0.2.1");
  });
});

describe("planRun", () => {
  const log = `${"1".repeat(40)}\tRules: a fix (#1201)`;
  const heads = new Map([[1201, "ggiangi/a"]]);
  const base = { watermark: "0".repeat(40), head: "1".repeat(40), log, heads, full: false, stable: "0.2.1", lastStable: "0.2.1", conflicts: [] };

  it("lists the PRs since the watermark", () => {
    expect(planRun(base)).toMatchObject({ kind: "incremental", prs: [1201], since: "0".repeat(40), stable: "0.2.1", conflicts: [] });
  });

  it("is full when stable moved since the last run", () => {
    expect(planRun({ ...base, head: "0".repeat(40), log: "", heads: new Map(), stable: "0.2.3" }).kind).toBe("full");
  });

  it("is full with no watermark yet", () => {
    expect(planRun({ ...base, watermark: null, lastStable: null }).kind).toBe("full");
  });

  it("is full when asked", () => {
    expect(planRun({ ...base, log: "", heads: new Map(), full: true }).kind).toBe("full");
  });

  it("is full when the last stable is unknown", () => {
    expect(planRun({ ...base, lastStable: null }).kind).toBe("full");
  });

  it("skips when only the prep and Release pull requests merged", () => {
    const both = `${log}\n${"2".repeat(40)}\tRelease (#1202)\n${"3".repeat(40)}\tPrep (#1203)`;
    const result = planRun({ ...base, log: both, heads: new Map([[1201, PREP_BRANCH], [1202, RELEASE_BRANCH], [1203, PREP_BRANCH]]) });
    expect(result).toMatchObject({ kind: "skip", prs: [] });
  });

  it("stops on a merge conflict, naming the files", () => {
    expect(planRun({ ...base, conflicts: ["docs/release.md"] })).toMatchObject({ kind: "conflict", conflicts: ["docs/release.md"] });
  });

  it("lists only the ordinary pull request among a prep one and an ordinary one", () => {
    const both = `${log}\n${"3".repeat(40)}\tPrep (#1203)`;
    expect(planRun({ ...base, log: both, heads: new Map([[1201, "ggiangi/a"], [1203, PREP_BRANCH]]) })).toMatchObject({ kind: "incremental", prs: [1201] });
  });

  it("has no PRs and no since without a watermark", () => {
    expect(planRun({ ...base, watermark: null, lastStable: null, log: "", heads: new Map() })).toMatchObject({ since: "", prs: [] });
  });

  it("counts a fork's pull request named like the prep branch as ordinary", () => {
    expect(planRun({ ...base, heads: new Map([[1201, `fork:${PREP_BRANCH}`]]) })).toMatchObject({ kind: "incremental", prs: [1201] });
  });

  it("merges into an open prep pull request's branch and starts fresh otherwise", () => {
    const base_ = (startedFrom) => planRun({ ...base, startedFrom }).base;
    expect(base_({ number: 5, state: "OPEN" })).toBe("merge");
    expect(base_({ number: 5, state: "MERGED" })).toBe("fresh");
    expect(base_({ number: 5, state: "CLOSED" })).toBe("fresh");
    expect(base_(null)).toBe("fresh");
    expect(planRun({ ...base, log: "", heads: new Map(), startedFrom: { number: 5, state: "OPEN" } }).base).toBeNull();
  });

  it("does not report a conflict for a run that skips", () => {
    expect(planRun({ ...base, log: "", heads: new Map(), conflicts: ["docs/release.md"] }).kind).toBe("skip");
  });
});
