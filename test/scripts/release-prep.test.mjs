// scripts/release/prep/rules.mjs: the rules the release-prep run decides by (docs/release.md, "Release-prep pull
// request"): the watermark in the prep PR's description, the merged pull requests since it, whether a run has work,
// and the paths and package.json keys the agent may edit. scripts/release/prep/plan.mjs and push.mjs: the decisions the
// plan and push steps make. scripts/release/prep/edits.mjs: the edit set that reproduces the agent's commit on a
// rebuilt Release pull request.

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { changelogLead, changelogSection, firstChangelogSection } from "../../scripts/release/core.mjs";
import { applyEdits, deriveEdits, editSetDigest } from "../../scripts/release/prep/edits.mjs";
import { planRun } from "../../scripts/release/prep/plan.mjs";
import { changedEntries, commitMessage, conflictBody, prepBody, PUSH_REFSPEC, pushPlan, refusedBody, rejectedAsBehind, reviewerRemovalFields, staleBody, withNeedsYou } from "../../scripts/release/prep/push.mjs";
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

describe("pushPlan", () => {
  const same = () => "{}";
  /** A changed regular file, as `changedEntries` reads it. */
  const edit = (path, oldMode = "100644", newMode = "100644") => ({ path, oldMode, newMode });
  it("keeps allowed paths and restores the rest with a reason", () => {
    const plan = pushPlan({ changed: [edit("docs/a.md"), edit("src/b.ts")], readBefore: same, readAfter: same, startedFrom: { number: 7, state: "OPEN" } });
    expect(plan.keep).toEqual(["docs/a.md"]);
    expect(plan.restore).toEqual([{ path: "src/b.ts", reason: expect.stringMatching(/release prep/) }]);
  });
  it("restores a package.json whose version changed", () => {
    const plan = pushPlan({ changed: [edit("package.json")], readBefore: () => '{"version":"1.0.0"}', readAfter: () => '{"version":"1.0.1"}', startedFrom: { number: 7, state: "OPEN" } });
    expect(plan.restore[0].path).toBe("package.json");
  });
  it("pushes nothing when the prep PR it started from merged", () => {
    expect(pushPlan({ changed: [edit("docs/a.md")], readBefore: same, readAfter: same, startedFrom: { number: 7, state: "MERGED" } }).action).toBe("superseded");
  });
  it("has nothing to push with no changes", () => {
    expect(pushPlan({ changed: [], readBefore: same, readAfter: same, startedFrom: { number: null, state: null } }).action).toBe("nothing");
  });

  const input = { changed: [edit("docs/a.md")], readBefore: same, readAfter: same, startedFrom: { number: 7, state: "OPEN" }, base: "merge" };
  it("pushes the kept paths", () => {
    expect(pushPlan(input)).toEqual({ action: "push", keep: ["docs/a.md"], restore: [] });
  });
  it("pushes nothing when the prep PR it merged into was closed", () => {
    expect(pushPlan({ ...input, startedFrom: { number: 7, state: "CLOSED" } })).toEqual({ action: "superseded", keep: [], restore: [] });
  });
  it("is not superseded by the merged prep PR a fresh branch was started after", () => {
    expect(pushPlan({ ...input, base: "fresh", startedFrom: { number: 7, state: "MERGED" } }).action).toBe("push");
  });
  it("pushes to conclude a merge of main even when the run changed nothing", () => {
    expect(pushPlan({ ...input, changed: [], merging: true }).action).toBe("push");
  });
  it("has nothing to push when every change is restored", () => {
    expect(pushPlan({ ...input, changed: [edit("src/b.ts")] })).toMatchObject({ action: "nothing", keep: [] });
  });
  it("keeps a package.json whose keywords alone changed", () => {
    const plan = pushPlan({ ...input, changed: [edit("packs/php/package.json")], readBefore: () => '{"keywords":[]}', readAfter: () => '{"keywords":["php"]}' });
    expect(plan.keep).toEqual(["packs/php/package.json"]);
  });
  it("restores a package.json that is new, deleted or not JSON", () => {
    const reason = (readBefore, readAfter) => pushPlan({ ...input, changed: [edit("packs/x/package.json")], readBefore, readAfter }).restore[0]?.reason;
    expect(reason(() => null, () => "{}")).toMatch(/`packs\/x\/package.json` is new/);
    expect(reason(() => "{}", () => null)).toMatch(/`packs\/x\/package.json` was deleted/);
    expect(reason(() => "{}", () => "{")).toMatch(/JSON/);
  });
  it("restores a link, a submodule or an executable at a path it may edit, before reading it", () => {
    const unread = () => {
      throw new Error("read");
    };
    const plan = pushPlan({ ...input, readBefore: unread, readAfter: unread, changed: [edit("docs/x.md", "000000", "120000"), edit("docs/y.md", "000000", "160000"), edit("docs/a.md", "100644", "100755"), edit("package.json", "000000", "120000"), edit("docs/z.md", "120000", "100644")] });
    expect(plan.keep).toEqual([]);
    expect(plan.restore.map(({ path }) => path)).toEqual(["docs/x.md", "docs/y.md", "docs/a.md", "package.json", "docs/z.md"]);
    expect(plan.restore[0].reason).toBe("`docs/x.md` has mode 120000: release prep edits only regular files (100644)");
    expect(plan.restore[4].reason).toBe("`docs/z.md` had mode 120000: release prep edits only regular files (100644)");
  });
  it("restores a deleted link at a path it may edit", () => {
    expect(pushPlan({ ...input, changed: [edit("docs/x.md", "120000", "000000")] }).restore).toEqual([{ path: "docs/x.md", reason: "`docs/x.md` had mode 120000: release prep edits only regular files (100644)" }]);
  });
  it("is stale when the agent job's plan started from another base or prep pull request than this job's", () => {
    expect(pushPlan({ ...input, agent: { base: "merge", prep: "7" } }).action).toBe("push");
    expect(pushPlan({ ...input, agent: { base: "merge", prep: "6" } })).toEqual({ action: "stale", keep: [], restore: [] });
    expect(pushPlan({ ...input, base: "fresh", startedFrom: { number: 7, state: "MERGED" }, agent: { base: "merge", prep: "7" } }).action).toBe("stale");
    expect(pushPlan({ ...input, base: "fresh", startedFrom: { number: null, state: null }, agent: { base: "fresh", prep: "" } }).action).toBe("push");
    expect(pushPlan({ ...input, base: "fresh", startedFrom: { number: 7, state: "MERGED" }, agent: { base: "fresh", prep: "" } }).action).toBe("stale");
  });
  it("keeps a regular file added or deleted at a path it may edit", () => {
    expect(pushPlan({ ...input, changed: [edit("docs/new.md", "000000", "100644"), edit(".changelog/fixed-x.md", "100644", "000000")] }).keep).toEqual(["docs/new.md", ".changelog/fixed-x.md"]);
  });
});

it("pushes only the prep branch, never with force", () => {
  expect(PUSH_REFSPEC).toBe("HEAD:refs/heads/release-prep/main");
  const push = join(dirname(fileURLToPath(import.meta.url)), "../../scripts/release/prep/push.mjs");
  expect(readFileSync(push, "utf8")).not.toMatch(/--force|\+HEAD/);
});

it("names the commit after main's head", () => {
  expect(commitMessage("0123456789abcdef0123456789abcdef01234567")).toBe("Release prep through 0123456789");
});

describe("withNeedsYou", () => {
  it("adds the lines at the end of the section, before the next heading", () => {
    const body = "## Summary\n\nx\n\n## Needs you\n\n- a\n\n## Changes this run\n\n- c\n";
    expect(withNeedsYou(body, ["- b"])).toBe("## Summary\n\nx\n\n## Needs you\n\n- a\n- b\n\n## Changes this run\n\n- c\n");
  });
  it("adds the section before the markers when the body has none", () => {
    const body = "## Summary\n\nx\n\n<!-- release-prep-through: abc -->";
    expect(withNeedsYou(body, ["- b"])).toBe("## Summary\n\nx\n\n## Needs you\n\n- b\n\n<!-- release-prep-through: abc -->");
  });
  it("adds the section at the end of a body with no markers", () => {
    expect(withNeedsYou("x\n", ["- b"])).toBe("x\n\n## Needs you\n\n- b\n");
  });
  it("adds a line the section already holds only once", () => {
    const body = "## Needs you\n\n- b\n";
    expect(withNeedsYou(body, ["- b"])).toBe(body);
    expect(withNeedsYou("x", [])).toBe("x");
  });
});

describe("prepBody", () => {
  it("lists each restored path under Needs you and sets both markers", () => {
    const body = prepBody({ body: "## Summary\n\nx\n", restore: [{ path: "src/b.ts", reason: "why" }], head: "a".repeat(40), stable: "0.2.1" });
    expect(body).toContain("## Needs you\n\n- The run's edit to `src/b.ts` was dropped: why\n");
    expect(body).toContain(`<!-- release-prep-through: ${"a".repeat(40)} -->`);
    expect(body).toContain("<!-- release-prep-stable: 0.2.1 -->");
  });
  const head = "a".repeat(40);
  it("drops control characters other than tab, carriage return and newline", () => {
    expect(prepBody({ body: "a\u0000b\u0007c\td\r\ne\u001bf\u009bg", restore: [], head, stable: "0.2.1" })).toMatch(/^abc\td\r\nefg\n\n<!-- release-prep-through/u);
  });
  it("cuts a description longer than 60,000 characters and says so under Needs you", () => {
    const body = prepBody({ body: `## Summary\n\n${"word ".repeat(20).concat("\n").repeat(1000)}`, restore: [{ path: "src/b.ts", reason: "why" }], head, stable: "0.2.1" });
    expect(body.length).toBeLessThanOrEqual(60_000);
    expect(body).toContain("- The run's edit to `src/b.ts` was dropped: why\n- The description the run wrote was longer than 60000 characters, so it was cut\n");
    expect(body).toContain(`<!-- release-prep-through: ${head} -->`);
    expect(body.endsWith("<!-- release-prep-stable: 0.2.1 -->")).toBe(true);
  });
  it("closes a code block and drops a comment the cut leaves open", () => {
    const fenced = prepBody({ body: `\`\`\`\n${"x\n".repeat(40_000)}`, restore: [], head, stable: "0.2.1" });
    expect(fenced.match(/^```/gmu)).toHaveLength(2);
    const commented = prepBody({ body: `<!--\n${"x\n".repeat(40_000)}`, restore: [], head, stable: "0.2.1" });
    expect(commented.startsWith("## Needs you")).toBe(true);
  });
  it("lists dropped edits within a share of the limit, counting the rest", () => {
    const restore = Array.from({ length: 1000 }, (_, index) => ({ path: `src/${index}.ts`, reason: "r".repeat(100) }));
    const body = prepBody({ body: "x", restore, head, stable: "0.2.1" });
    expect(body.length).toBeLessThanOrEqual(60_000);
    expect(body).toMatch(/- \d+ more of the run's edits were dropped for the same kind of reason\n/u);
  });
});

describe("conflictBody", () => {
  const body = "## Needs you\n\n- a\n\n## Changes this run\n\n<!-- release-prep-through: abc -->\n\n<!-- release-prep-stable: 0.2.1 -->";
  it("names the conflicting files under Needs you, leaving the markers as they were", () => {
    const edited = conflictBody(body, ["docs/release.md", "CHANGELOG.md"]);
    expect(edited).toContain("- main conflicts with this branch in: `docs/release.md`, `CHANGELOG.md`; merge main into release-prep/main by hand\n\n## Changes");
    expect(edited.endsWith("<!-- release-prep-through: abc -->\n\n<!-- release-prep-stable: 0.2.1 -->")).toBe(true);
  });
  it("does not repeat the line on the next run", () => {
    expect(conflictBody(conflictBody(body, ["a.md"]), ["a.md"])).toBe(conflictBody(body, ["a.md"]));
  });
  it("does not repeat the line in a body GitHub returns with CRLF line endings", () => {
    const edited = conflictBody(body, ["a.md"]).replaceAll("\n", "\r\n");
    expect(conflictBody(edited, ["a.md"])).toBe(edited);
  });
});

describe("reviewerRemovalFields", () => {
  it("names each user by login and each team by its slug without the organization", () => {
    const requests = [{ __typename: "User", login: "a" }, { __typename: "Team", name: "reviewer", slug: "neralabs/reviewer" }];
    expect(reviewerRemovalFields(requests)).toEqual(["-f", "reviewers[]=a", "-f", "team_reviewers[]=reviewer"]);
    expect(reviewerRemovalFields([])).toEqual([]);
  });
  it("sends only the lists that have a reviewer in them", () => {
    expect(reviewerRemovalFields([{ __typename: "Team", name: "r", slug: "o/r" }])).toEqual(["-f", "team_reviewers[]=r"]);
  });
});

describe("changedEntries", () => {
  it("reads each path with its old and new mode from `git diff --raw -z` output", () => {
    const sha = "0".repeat(40);
    const raw = `:100644 100644 ${sha} ${sha} M\0docs/a.md\0:000000 120000 ${sha} ${sha} A\0docs/x y.md\0:100644 000000 ${sha} ${sha} D\0src/b.ts\0`;
    expect(changedEntries(raw)).toEqual([
      { path: "docs/a.md", oldMode: "100644", newMode: "100644" },
      { path: "docs/x y.md", oldMode: "000000", newMode: "120000" },
      { path: "src/b.ts", oldMode: "100644", newMode: "000000" },
    ]);
    expect(changedEntries("")).toEqual([]);
  });
  it("reads a path that starts with a colon", () => {
    const sha = "0".repeat(40);
    expect(changedEntries(`:100644 100644 ${sha} ${sha} M\0:odd.md\0:000000 100644 ${sha} ${sha} A\0docs/a.md\0`)).toEqual([
      { path: ":odd.md", oldMode: "100644", newMode: "100644" },
      { path: "docs/a.md", oldMode: "000000", newMode: "100644" },
    ]);
  });
});

it("says under Needs you that git refused the run's patch", () => {
  expect(refusedBody("x")).toBe("x\n\n## Needs you\n\n- git refused this run's patch\n");
});

describe("staleBody", () => {
  it("says under Needs you that the run's edits no longer apply, its markers as they were", () => {
    const body = "## Summary\n\nx\n\n<!-- release-prep-through: abc -->";
    expect(staleBody(body)).toBe("## Summary\n\nx\n\n## Needs you\n\n- This run's edits no longer apply; the next run redoes them\n\n<!-- release-prep-through: abc -->");
    expect(staleBody(staleBody(body))).toBe(staleBody(body));
  });
});

it("runs every git command with hooks and the file-system monitor off", () => {
  const push = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../scripts/release/prep/push.mjs"), "utf8");
  expect(push.match(/execFileSync\("git"/gu)).toEqual(['execFileSync("git"']);
  expect(push).toContain('execFileSync("git", [...GIT_HARDENING, ...args]');
  expect(push).toContain('const GIT_HARDENING = ["-c", "core.hooksPath=/dev/null", "-c", "core.fsmonitor=false"];');
});

describe("rejectedAsBehind", () => {
  it("is true when the branch moved on the remote", () => {
    expect(rejectedAsBehind(" ! [rejected]        HEAD -> release-prep/main (fetch first)\nerror: failed to push")).toBe(true);
    expect(rejectedAsBehind(" ! [rejected]        HEAD -> release-prep/main (non-fast-forward)")).toBe(true);
  });
  it("is false when the remote refused the push for another reason", () => {
    expect(rejectedAsBehind(" ! [remote rejected] HEAD -> release-prep/main (protected branch hook declined)")).toBe(false);
    expect(rejectedAsBehind("fatal: could not read from remote repository")).toBe(false);
  });
});

/** A file reader over `files` (path to text), null for a path it does not hold. */
const reader = (files) => (path) => files[path] ?? null;

/** Derives the edits that turn `before` into `after` and checks that applying them gives `after` exactly, none stale. */
function roundTrip(before, after, paths = Object.keys({ ...before, ...after })) {
  const edits = deriveEdits(reader(before), reader(after), paths);
  const { files, applied, stale } = applyEdits(reader(before), edits);
  expect(stale).toEqual([]);
  expect(applied).toHaveLength(edits.length);
  for (const path of paths) expect(files.has(path) ? files.get(path) : reader(before)(path)).toBe(reader(after)(path));
  return edits;
}

// The 0.2.2 section of the real CHANGELOG.md, as a Release commit writes it (no lead), and as the agent leaves it.
const REAL_SECTION = changelogSection(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../CHANGELOG.md"), "utf8"), "0.2.2");
const REAL_LEAD = changelogLead(REAL_SECTION);
const REAL_ENTRIES = REAL_SECTION.slice(REAL_SECTION.indexOf("### "));
const REAL_BULLETS = REAL_ENTRIES.split("\n").filter((line) => line.startsWith("- "));
const releaseCommit = (date, entries = REAL_ENTRIES) => `# Changelog\n\n## 0.2.2 (${date})\n\n${entries}\n\n## 0.2.1 (2026-11-24)\n\n- An older entry.\n`;
const EDITED_BULLETS = [REAL_BULLETS[0].replace("Rule packs can give", "A rule pack can give"), `${REAL_BULLETS[6]} Edited.`];
const withAgentEdits = (text, lead = `${REAL_LEAD}\n\n`) =>
  text
    .replace("## 0.2.2 (2026-11-25)\n\n", (heading) => `${heading}${lead}`)
    .replace(REAL_BULLETS[0], () => EDITED_BULLETS[0])
    .replace(REAL_BULLETS[6], () => EDITED_BULLETS[1]);

describe("applyEdits", () => {
  it("replaces text that occurs once, and returns only the files whose content changed", () => {
    const { files, applied, stale } = applyEdits(reader({ "a.md": "one\ntwo\n", "b.md": "same\n" }), [
      { path: "a.md", old: "two", new: "2" },
      { path: "b.md", old: "same", new: "same" },
    ]);
    expect([...files]).toEqual([["a.md", "one\n2\n"]]);
    expect(applied).toHaveLength(2);
    expect(stale).toEqual([]);
  });

  it("applies edits in order, a later one seeing an earlier one's text", () => {
    const edits = [{ path: "a.md", old: "one", new: "uno" }, { path: "a.md", old: "uno\n", new: "uno\ndos\n" }];
    expect(applyEdits(reader({ "a.md": "one\n" }), edits).files.get("a.md")).toBe("uno\ndos\n");
  });

  it("skips and reports an edit that does not apply, and applies the rest", () => {
    const edits = [
      { path: "a.md", old: "absent", new: "x" },
      { path: "a.md", old: "aa", new: "x" },
      { path: "gone.md", old: "a", new: "b" },
      { path: "gone.md", delete: true },
      { path: "a.md", create: "new\n" },
      { path: "a.md", old: "", new: "x" },
      { path: "a.md", old: "end" },
      { path: "a.md", old: "end", new: "fin" },
    ];
    const { files, applied, stale } = applyEdits(reader({ "a.md": "aaa end\n" }), edits);
    expect(stale).toEqual(edits.slice(0, 7));
    expect(applied).toEqual([edits[7]]);
    expect(files.get("a.md")).toBe("aaa fin\n");
  });

  it("creates and deletes files, leaving out a file that ends as it was", () => {
    const edits = [
      { path: "new.md", create: "fresh\n" },
      { path: "old.md", delete: true },
      { path: "tmp.md", create: "x" },
      { path: "tmp.md", delete: true },
      { path: "a.md", old: "a", new: "b" },
      { path: "a.md", old: "b", new: "a" },
    ];
    const { files, stale } = applyEdits(reader({ "old.md": "x\n", "a.md": "a" }), edits);
    expect(stale).toEqual([]);
    expect([...files]).toEqual([["new.md", "fresh\n"], ["old.md", null]]);
  });

  it("writes the new text as it is, replacement patterns included", () => {
    expect(applyEdits(reader({ "a.md": "x" }), [{ path: "a.md", old: "x", new: "$& $1 $$" }]).files.get("a.md")).toBe("$& $1 $$");
  });

  it("sets the lead of CHANGELOG.md's first section whatever its heading says", () => {
    const text = "# Changelog\n\n## 0.2.3 (2026-12-01)\n\nOld lead.\n\n### Added\n\n- x\n\n## 0.2.2 (2026-11-25)\n\nOlder lead.\n";
    const changed = applyEdits(reader({ "CHANGELOG.md": text }), [{ lead: "New lead.\n\nSecond paragraph." }]).files.get("CHANGELOG.md");
    expect(changed).toBe(text.replace("Old lead.", "New lead.\n\nSecond paragraph."));
    expect(changelogLead(firstChangelogSection(changed).body)).toBe("New lead.\n\nSecond paragraph.");
  });

  it("adds a lead to a section that opens with its entries, and an empty lead removes it", () => {
    const bare = "## 0.2.3 (2026-12-01)\n\n### Added\n\n- x\n";
    const led = "## 0.2.3 (2026-12-01)\n\nThe lead.\n\n### Added\n\n- x\n";
    expect(applyEdits(reader({ "CHANGELOG.md": bare }), [{ lead: "The lead." }]).files.get("CHANGELOG.md")).toBe(led);
    expect(applyEdits(reader({ "CHANGELOG.md": led }), [{ lead: "" }]).files.get("CHANGELOG.md")).toBe(bare);
    expect(applyEdits(reader({ "CHANGELOG.md": "## 0.2.3 (2026-12-01)\n- x\n" }), [{ lead: "L" }]).files.get("CHANGELOG.md")).toBe("## 0.2.3 (2026-12-01)\n\nL\n\n- x\n");
  });

  it("sets the lead of a section with no entries, leaving the next section alone", () => {
    expect(applyEdits(reader({ "CHANGELOG.md": "## Unreleased\n" }), [{ lead: "L" }]).files.get("CHANGELOG.md")).toBe("## Unreleased\n\nL\n");
    const text = "## 0.2.3 (2026-12-01)\n\nOld.\n\n## 0.2.2 (2026-11-25)\n\nKept.\n\n- y\n";
    expect(applyEdits(reader({ "CHANGELOG.md": text }), [{ lead: "New." }]).files.get("CHANGELOG.md")).toBe(text.replace("Old.", "New."));
  });

  it("finds a lead stale with no CHANGELOG.md or no section in it", () => {
    expect(applyEdits(reader({}), [{ lead: "L" }]).stale).toEqual([{ lead: "L" }]);
    expect(applyEdits(reader({ "CHANGELOG.md": "# Changelog\n" }), [{ lead: "L" }]).stale).toEqual([{ lead: "L" }]);
  });

  it("finds an edit of no known shape stale", () => {
    const edits = [{ path: "a.md" }, { path: "a.md", create: 3 }, { old: "a", new: "b" }, null];
    expect(applyEdits(reader({ "a.md": "a" }), edits).stale).toEqual(edits);
  });
});

describe("deriveEdits", () => {
  it("round-trips a real CHANGELOG section given a lead and two bullet edits, as a lead and one bullet line each", () => {
    const before = releaseCommit("2026-11-25");
    const edits = roundTrip({ "CHANGELOG.md": before }, { "CHANGELOG.md": withAgentEdits(before) });
    expect(edits).toEqual([
      { lead: REAL_LEAD },
      { path: "CHANGELOG.md", old: `${REAL_BULLETS[0]}\n`, new: `${EDITED_BULLETS[0]}\n` },
      { path: "CHANGELOG.md", old: `${REAL_BULLETS[6]}\n`, new: `${EDITED_BULLETS[1]}\n` },
    ]);
  });

  it("keeps the lead and the edits applying after a rebuild with a new heading date and an unrelated entry", () => {
    const before = releaseCommit("2026-11-25");
    const edits = deriveEdits(reader({ "CHANGELOG.md": before }), reader({ "CHANGELOG.md": withAgentEdits(before) }), ["CHANGELOG.md"]);
    const rebuilt = releaseCommit("2026-11-30", `${REAL_ENTRIES}\n- An entry merged since.`);
    const { files, stale } = applyEdits(reader({ "CHANGELOG.md": rebuilt }), edits);
    expect(stale).toEqual([]);
    const text = files.get("CHANGELOG.md");
    expect(firstChangelogSection(text).heading).toBe("0.2.2 (2026-11-30)");
    expect(changelogLead(firstChangelogSection(text).body)).toBe(REAL_LEAD);
    expect(text).toContain(EDITED_BULLETS[0]);
    expect(text).toContain(EDITED_BULLETS[1]);
    expect(text).toContain("- An entry merged since.");
  });

  it("finds an edit stale when a later change rewrote its anchor, and applies the rest", () => {
    const before = releaseCommit("2026-11-25");
    const edits = deriveEdits(reader({ "CHANGELOG.md": before }), reader({ "CHANGELOG.md": withAgentEdits(before) }), ["CHANGELOG.md"]);
    const rebuilt = before.replace(REAL_BULLETS[6], () => "- The entry, rewritten on main.");
    const { files, applied, stale } = applyEdits(reader({ "CHANGELOG.md": rebuilt }), edits);
    expect(stale).toEqual([edits[2]]);
    expect(applied).toEqual(edits.slice(0, 2));
    expect(files.get("CHANGELOG.md")).toContain(EDITED_BULLETS[0]);
    expect(changelogLead(firstChangelogSection(files.get("CHANGELOG.md")).body)).toBe(REAL_LEAD);
  });

  it("round-trips a lead spaced unlike the lead edit writes it, and a lead removed", () => {
    const before = releaseCommit("2026-11-25");
    roundTrip({ "CHANGELOG.md": before }, { "CHANGELOG.md": withAgentEdits(before, `\n${REAL_LEAD}\n\n\n`) });
    const led = withAgentEdits(before);
    expect(roundTrip({ "CHANGELOG.md": led }, { "CHANGELOG.md": before })[0]).toEqual({ lead: "" });
  });

  it("anchors an insertion on the adjacent unchanged line", () => {
    const edits = roundTrip({ "docs/a.md": "# T\n\nalpha\nbeta\n" }, { "docs/a.md": "# T\n\nalpha\nnew\nbeta\n" });
    expect(edits).toEqual([{ path: "docs/a.md", old: "alpha\n", new: "alpha\nnew\n" }]);
  });

  it("anchors an insertion between identical lines on enough lines to be unique", () => {
    const edits = roundTrip({ "docs/a.md": "x\n---\n---\ny\n" }, { "docs/a.md": "x\n---\nmid\n---\ny\n" });
    expect(edits).toEqual([{ path: "docs/a.md", old: "x\n---\n", new: "x\n---\nmid\n" }]);
  });

  it("anchors each edit on the text as the edits before it leave it", () => {
    roundTrip({ "docs/a.md": "- a\n- b\n- a\n- c\n" }, { "docs/a.md": "- a\n- b2\n- a\n- c2\n- a\n" });
    roundTrip({ "docs/a.md": "x\nx\nx\nx\n" }, { "docs/a.md": "x\ny\nx\nx\ny\nx\n" });
  });

  it("round-trips a created file and a deleted one", () => {
    const edits = roundTrip({ "docs/old.md": "gone\n", "docs/kept.md": "same\n" }, { "docs/new.md": "made\n", "docs/kept.md": "same\n" }, ["docs/old.md", "docs/new.md", "docs/kept.md"]);
    expect(edits).toEqual([{ path: "docs/old.md", delete: true }, { path: "docs/new.md", create: "made\n" }]);
  });

  it("round-trips a trailing newline added or removed, and an empty file filled or emptied", () => {
    roundTrip({ "docs/a.md": "one\ntwo" }, { "docs/a.md": "one\ntwo\n" });
    roundTrip({ "docs/a.md": "two\ntwo\n" }, { "docs/a.md": "two\ntwo" });
    roundTrip({ "docs/a.md": "" }, { "docs/a.md": "text\n" });
    roundTrip({ "docs/a.md": "text\n" }, { "docs/a.md": "" });
  });

  it("derives nothing for a path that did not change", () => {
    expect(deriveEdits(reader({ "a.md": "x" }), reader({ "a.md": "x" }), ["a.md", "absent.md"])).toEqual([]);
  });
});

describe("editSetDigest", () => {
  it("is the same whatever order an edit's keys are in, and changes with the edits' order", () => {
    const one = { path: "a.md", old: "x", new: "y" };
    const two = { lead: "L" };
    expect(editSetDigest([one, two])).toMatch(/^[0-9a-f]{64}$/u);
    expect(editSetDigest([{ new: "y", old: "x", path: "a.md" }, two])).toBe(editSetDigest([one, two]));
    expect(editSetDigest([two, one])).not.toBe(editSetDigest([one, two]));
    expect(editSetDigest({ b: [1, { d: 2, c: 3 }], a: null })).toBe(editSetDigest({ a: null, b: [1, { c: 3, d: 2 }] }));
  });
});
