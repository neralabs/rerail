// scripts/release/prep/rules.mjs: the rules the release-prep run decides by (docs/release.md, "Release pull
// request"): which commits on the Release pull request are the Release and agent commits, the status comment's
// markers, the merged pull requests a run checks, the kind of run, and the paths and package.json keys the agent may
// edit. scripts/release/prep/plan.mjs and export.mjs (state.mjs): the decisions the plan and export steps make.
// scripts/release/prep/edits.mjs: the edit set that reproduces the agent's commit on a rebuilt Release pull request.
// scripts/release/prep/apply.mjs: the release-prep skill's applier of one subagent's edit set, whole or not at all.

import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { changelogLead, changelogSection, firstChangelogSection } from "../../scripts/release/core.mjs";
import { applySet } from "../../scripts/release/prep/apply.mjs";
import { addsRepeatedHeading, applyEdits, deriveEdits, knownEdit, publishedEdits, pushSet, runDigest } from "../../scripts/release/prep/edits.mjs";
import { behindShown, droppedPublishedNotes, entriesChecked, entriesLine, recordedWatermark, runResult, statusText } from "../../scripts/release/prep/state.mjs";
import { editablePath, readTaskFile, releasePrepTask } from "../../scripts/release/prep/task-file.mjs";
import { SHIPPED_FROM_NOT_SHIPPED } from "../../scripts/release/core-paths.mjs";
import { dispatchAsks, entriesBehind, firstReleaseTag, linkOnTheWay, localOrigin, localSince, npmViewResult, planRun, previousOnStable, previousRefusals, previousRun, releasePull, runFolders, runStart, taskPlan } from "../../scripts/release/prep/plan.mjs";
import { prsComplete } from "../../scripts/release/prep/export.mjs";
import { removeFolderSync } from "../support/platform/remove-folder.ts";
import { guardRefusal } from "../../scripts/release/prep/guard.mjs";
import {
  agentCommitSubject,
  COMMITS_FORMAT,
  editSetRefusals,
  HAND_EDIT_NOTE,
  mergedPullRequests,
  packageJsonRefusal,
  planKind,
  PREP_BOT,
  prepPathRefusal,
  readDigest,
  readEntriesMark,
  readPullMark,
  readStableMark,
  readWatermark,
  RELEASE_BOT,
  RELEASE_BRANCH,
  releaseCommits,
  relevantPath,
  relevantPullRequests,
  STATUS_HEADER,
  statusComment,
  withDigest,
  withEntriesMark,
  withPullMark,
  withStableMark,
  withWatermark,
} from "../../scripts/release/prep/rules.mjs";

const here = dirname(fileURLToPath(import.meta.url));
/** The push step's first line when no run has checked every entry since the stable release. */
const NO_ENTRY_CHECK = "- No run has checked every entry since the stable release; run `gh workflow run release-prep.yml -f entries=true` before merging.";

/** Release prep's task file, .github/release-prep.md, as Reviewer's task workflow reads it. */
const TASK = releasePrepTask();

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

describe("digest marker", () => {
  const digest = "e".repeat(64);
  it("reads and rewrites the marker, keeping one", () => {
    expect(readDigest(`x\n<!-- release-prep-digest: ${digest} -->`)).toBe(digest);
    expect(readDigest("no marker")).toBeNull();
    expect(readDigest(`<!-- release-prep-digest: ${"e".repeat(63)} -->`)).toBeNull();
    expect(readDigest(withDigest(withDigest("x", "f".repeat(64)), digest))).toBe(digest);
    expect(withDigest(withDigest("x", digest), digest).match(/release-prep-digest/g)).toHaveLength(1);
  });

  it("writes the digest as it is, whatever it holds", () => {
    expect(withDigest(withDigest("x", digest), "$&$1")).toContain("digest: $&$1 -->");
  });

  it("is independent of the other markers", () => {
    const body = withDigest(withStableMark(withWatermark("x", "a".repeat(40)), "0.2.1"), digest);
    expect([readWatermark(body), readStableMark(body), readDigest(body)]).toEqual(["a".repeat(40), "0.2.1", digest]);
  });
});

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
});

describe("entries-checked mark", () => {
  it("reads and rewrites the marker, keeping one, independent of the others", () => {
    const [a, b] = ["a".repeat(40), "b".repeat(40)];
    expect(readEntriesMark(`x\n<!-- release-prep-entries-checked: ${a} -->`)).toBe(a);
    expect(readEntriesMark("no marker")).toBeNull();
    expect(readEntriesMark(`<!-- release-prep-entries-checked: ${a.slice(1)} -->`)).toBeNull();
    expect(readEntriesMark(withEntriesMark(withEntriesMark("x", a), b))).toBe(b);
    expect(withEntriesMark(withEntriesMark("x", a), a).match(/release-prep-entries-checked/g)).toHaveLength(1);
    const body = withEntriesMark(withWatermark("x", a), b);
    expect([readWatermark(body), readEntriesMark(body)]).toEqual([a, b]);
  });
});

describe("pull request mark", () => {
  it("reads and rewrites the number of the Release pull request a comment's edit set was made for, keeping one, independent of the others", () => {
    expect(readPullMark("x\n<!-- release-prep-pr: 1099 -->")).toBe(1099);
    expect(readPullMark("no marker")).toBeNull();
    for (const value of ["0", "012", "-1", "1e3", "x"]) expect(readPullMark(`<!-- release-prep-pr: ${value} -->`)).toBeNull();
    expect(readPullMark(withPullMark(withPullMark("x", 1099), 1180))).toBe(1180);
    expect(withPullMark(withPullMark("x", 1099), 1099).match(/release-prep-pr/g)).toHaveLength(1);
    const body = withPullMark(withWatermark("x", "a".repeat(40)), 1180);
    expect([readWatermark(body), readPullMark(body)]).toEqual(["a".repeat(40), 1180]);
  });
});

describe("statusComment", () => {
  const marked = withWatermark("status", "a".repeat(40));
  const comment = (id, author, body, createdAt) => ({ id, author, body, createdAt });

  it("is the newest comment the bot wrote that holds the markers", () => {
    const comments = [
      comment(1, RELEASE_BOT, marked, "2026-11-30T10:00:00Z"),
      comment(2, RELEASE_BOT, `${marked} newer`, "2026-11-30T11:00:00Z"),
      comment(3, RELEASE_BOT, "a bot comment without markers", "2026-11-30T12:00:00Z"),
    ];
    expect(statusComment(comments, RELEASE_BOT)?.id).toBe(2);
  });

  it("is the bot's comment that opens with the hand-edit note though it holds no markers, so a run that pushed nothing edits it rather than adding another", () => {
    const unmarked = `${HAND_EDIT_NOTE}\n\n## Needs you (push step)\n\n- A full pass is due`;
    expect(statusComment([comment(1, RELEASE_BOT, unmarked, "2026-11-30T10:00:00Z"), comment(2, RELEASE_BOT, "other", "2026-11-30T11:00:00Z")], RELEASE_BOT)?.id).toBe(1);
    expect(statusComment([comment(1, "someone", unmarked, "2026-11-30T10:00:00Z")], RELEASE_BOT)).toBeNull();
  });

  it("ignores a comment anyone else wrote, whatever it holds", () => {
    const comments = [comment(1, RELEASE_BOT, marked, "2026-11-30T10:00:00Z"), comment(2, "someone", marked, "2026-11-30T11:00:00Z"), comment(3, "neralabs-ci", marked, "2026-11-30T12:00:00Z")];
    expect(statusComment(comments, RELEASE_BOT)?.id).toBe(1);
    expect(statusComment(comments.slice(1), RELEASE_BOT)).toBeNull();
    expect(statusComment([], RELEASE_BOT)).toBeNull();
  });

  it("is the comment by Reviewer's bot that opens with the task workflow's header", () => {
    expect(STATUS_HEADER).toBe("<!-- release-prep -->");
    const comments = [comment(1, PREP_BOT, `${STATUS_HEADER}\n\nThe status`, "2026-11-30T10:00:00Z"), comment(2, PREP_BOT, "a bot comment without markers", "2026-11-30T11:00:00Z")];
    expect(statusComment(comments, PREP_BOT)?.id).toBe(1);
  });

  it("is never a comment by neralabs-ci's bot or a person, header or not", () => {
    const header = `${STATUS_HEADER}\n\n${marked}`;
    expect(statusComment([comment(1, RELEASE_BOT, header, "2026-11-30T10:00:00Z"), comment(2, "someone", header, "2026-11-30T11:00:00Z")], PREP_BOT)).toBeNull();
  });

  it("still finds a comment by Reviewer's bot holding only a watermark marker, and not one with the header below its first line", () => {
    expect(statusComment([comment(1, PREP_BOT, marked, "2026-11-30T10:00:00Z")], PREP_BOT)?.id).toBe(1);
    for (const body of [`The status\n${STATUS_HEADER}`, "<!-- release-prep-run: 12 -->", ` ${STATUS_HEADER}`]) expect(statusComment([comment(1, PREP_BOT, body, "2026-11-30T10:00:00Z")], PREP_BOT)).toBeNull();
  });
});

describe("releaseCommits", () => {
  const [h, r, m, x] = ["1", "2", "3", "4"].map((digit) => digit.repeat(40));
  // One line of `git log --format=COMMITS_FORMAT`: the committer is the author unless named.
  const line = (sha, parents, author, subject, committer = author) => `${sha}\t${parents}\t${author}\t${committer}\t${subject}`;
  const release = line(r, m, RELEASE_BOT, "Release");
  const agent = line(h, r, PREP_BOT, agentCommitSubject(m));
  /** The commits `log` reads as, the Release commit neralabs-ci's bot's and the prep commit Reviewer's. */
  const read = (log) => releaseCommits(log, RELEASE_BOT, PREP_BOT);

  it("reads a bare Release commit as the head and the Release commit, its parent the watermark", () => {
    expect(read(`${release}\n${line(m, x, "someone", "A fix (#1)")}\n`)).toEqual({ kind: "release", head: r, release: r, watermark: m });
  });

  it("reads the agent's commit on top of the Release commit", () => {
    expect(read(`${agent}\n${release}`)).toEqual({ kind: "release", head: h, release: r, watermark: m });
  });

  it("is foreign with anyone else's commit on top", () => {
    expect(read(`${line(h, r, "someone", "Fix the lead")}\n${release}`)).toEqual({ kind: "foreign", head: h });
    expect(read(`${line(h, r, "someone", agentCommitSubject(m))}\n${release}`).kind).toBe("foreign");
  });

  it("is foreign when the bot's commits are not exactly the Release commit and the agent's commit on it", () => {
    const foreign = (log) => read(log).kind;
    expect(foreign(`${line(h, r, PREP_BOT, "Release prep through 333")}\n${release}`)).toBe("foreign");
    expect(foreign(`${agent}\n${line(r, m, RELEASE_BOT, "Release v2")}`)).toBe("foreign");
    expect(foreign(`${agent}\n${line(r, m, "someone", "Release")}`)).toBe("foreign");
    expect(foreign(line(r, `${m} ${x}`, RELEASE_BOT, "Release"))).toBe("foreign");
    expect(foreign(`${line(h, `${r} ${x}`, PREP_BOT, agentCommitSubject(m))}\n${release}`)).toBe("foreign");
    expect(foreign(`${line(h, x, PREP_BOT, agentCommitSubject(m))}\n${release}`)).toBe("foreign");
    expect(foreign(`${agent}\n${line(r, m, RELEASE_BOT, agentCommitSubject(m))}`)).toBe("foreign");
  });

  it("is foreign when the prep commit is not Reviewer's bot's, or the Release commit is", () => {
    expect(read(`${line(h, r, RELEASE_BOT, agentCommitSubject(m))}\n${release}`)).toEqual({ kind: "foreign", head: h });
    expect(read(`${line(h, r, PREP_BOT, agentCommitSubject(m), RELEASE_BOT)}\n${release}`).kind).toBe("foreign");
    expect(read(line(r, m, PREP_BOT, "Release")).kind).toBe("foreign");
    expect(read(`${line(h, r, PREP_BOT, agentCommitSubject(m))}\n${line(r, m, PREP_BOT, "Release")}`).kind).toBe("foreign");
  });

  it("keeps a subject with a tab in it whole", () => {
    expect(read(line(r, m, RELEASE_BOT, "Release\textra")).kind).toBe("foreign");
  });

  it("is foreign when someone else committed a commit the bot wrote: an amended agent's or Release commit", () => {
    expect(read(`${line(h, r, PREP_BOT, agentCommitSubject(m), "someone")}\n${release}`)).toEqual({ kind: "foreign", head: h });
    expect(read(`${agent}\n${line(r, m, RELEASE_BOT, "Release", "someone")}`).kind).toBe("foreign");
    expect(read(line(r, m, RELEASE_BOT, "Release", "someone")).kind).toBe("foreign");
  });

  it("reads the format every caller logs with: hash, parents, author, committer and subject", () => {
    expect(COMMITS_FORMAT).toBe("%H%x09%P%x09%an%x09%cn%x09%s");
    expect(readFileSync(join(here, "../../scripts/release/prep/guard.mjs"), "utf8")).toContain('["log", "-2", `--format=${COMMITS_FORMAT}`, head]');
    expect(readFileSync(join(here, "../../scripts/release/prep/release-pull.mjs"), "utf8")).toContain('git(["log", "--first-parent", "-2", `--format=${COMMITS_FORMAT}`, head])');
  });

  it("names the agent's commit after the first 10 characters of the watermark", () => {
    expect(agentCommitSubject("0123456789abcdef0123456789abcdef01234567")).toBe("Release prep through 0123456789");
  });
});

describe("guardRefusal", () => {
  const [h, r, m, x] = ["1", "2", "3", "4"].map((digit) => digit.repeat(40));
  // One line of `git log --format=COMMITS_FORMAT`: the committer is the author unless named.
  const line = (sha, parents, author, subject, committer = author) => `${sha}\t${parents}\t${author}\t${committer}\t${subject}`;
  const release = line(r, m, RELEASE_BOT, "Release");
  const agent = line(h, r, PREP_BOT, agentCommitSubject(m));
  const ADVICE = "Run the release-prep workflow (`gh workflow run release-prep.yml`), or wait for it after the rebuild.";

  it("accepts Reviewer's bot's release-prep commit on top of neralabs-ci's bot's Release commit", () => {
    expect(guardRefusal(`${agent}\n${release}\n`)).toBeNull();
  });

  it("refuses a release-prep commit by neralabs-ci's bot, which no longer writes one, and a Release commit by Reviewer's", () => {
    expect(guardRefusal(`${line(h, r, RELEASE_BOT, agentCommitSubject(m))}\n${release}`)).toContain(`by ${RELEASE_BOT}.`);
    expect(guardRefusal(`${agent}\n${line(r, m, PREP_BOT, "Release")}`)).not.toBeNull();
  });

  it("refuses a bare Release commit, naming it and the workflow to run", () => {
    const reason = guardRefusal(`${release}\n${line(m, x, "someone", "A fix (#1)")}\n`);
    expect(reason).toContain('"Release" by ' + RELEASE_BOT);
    expect(reason).toContain(r.slice(0, 10));
    expect(reason?.endsWith(ADVICE)).toBe(true);
  });

  it("refuses a foreign commit on top, naming it", () => {
    const reason = guardRefusal(`${line(h, r, "someone", "Fix the lead")}\n${release}`);
    expect(reason).toContain('"Fix the lead" by someone');
    expect(reason?.endsWith(ADVICE)).toBe(true);
  });

  it("refuses a release-prep subject by anyone but the bot", () => {
    expect(guardRefusal(`${line(h, r, "someone", agentCommitSubject(m))}\n${release}`)).toContain("by someone");
  });

  it("refuses the bot's release-prep commit that someone else amended, naming who committed it", () => {
    const reason = guardRefusal(`${line(h, r, PREP_BOT, agentCommitSubject(m), "someone")}\n${release}`);
    expect(reason).toContain(`by ${PREP_BOT}, committed by someone.`);
    expect(guardRefusal(`${agent}\n${line(r, m, RELEASE_BOT, "Release", "someone")}`)).not.toBeNull();
  });

  it("refuses the bot's release-prep commit whose parent is not the bot's Release commit", () => {
    expect(guardRefusal(`${agent}\n${line(r, m, "someone", "Release")}`)).not.toBeNull();
    expect(guardRefusal(`${agent}\n${line(r, m, RELEASE_BOT, "Something else")}`)).not.toBeNull();
    expect(guardRefusal(`${line(h, x, PREP_BOT, agentCommitSubject(m))}\n${release}`)).not.toBeNull();
  });

  it("decides the same through a real depth-3 clone, as CI's step fetches it", () => {
    const dir = mkdtempSync(join(tmpdir(), "guard-"));
    try {
      const git = (cwd, name, ...args) => execFileSync("git", ["-c", "commit.gpgsign=false", ...args], { cwd, encoding: "utf8", env: { ...process.env, GIT_AUTHOR_NAME: name, GIT_AUTHOR_EMAIL: "a@example.com", GIT_COMMITTER_NAME: name, GIT_COMMITTER_EMAIL: "a@example.com" } }).trim();
      const source = join(dir, "source");
      git(dir, "x", "init", "-q", source);
      for (const subject of ["one", "two"]) git(source, "someone", "commit", "-q", "--allow-empty", "-m", subject);
      git(source, RELEASE_BOT, "commit", "-q", "--allow-empty", "-m", "Release");
      const bare = git(source, "x", "rev-parse", "HEAD");
      git(source, PREP_BOT, "commit", "-q", "--allow-empty", "-m", agentCommitSubject("a".repeat(40)));
      const prepped = git(source, "x", "rev-parse", "HEAD");
      // Amended by a person: the bot stays the author, the person is the committer.
      git(source, "someone", "commit", "-q", "--amend", "--allow-empty", "--no-edit");
      const amended = git(source, "x", "rev-parse", "HEAD");
      expect(git(source, "x", "log", "-1", "--format=%an %cn", amended)).toBe(`${PREP_BOT} someone`);
      const cli = join(here, "../../scripts/release/prep/guard.mjs");
      const verdict = (sha) => {
        const clone = join(dir, `clone-${sha.slice(0, 6)}`);
        git(dir, "x", "init", "-q", clone);
        git(clone, "x", "fetch", "-q", "--depth=3", `file://${source}`, sha);
        try {
          execFileSync("node", [cli, sha], { cwd: clone, stdio: "pipe" });
          return 0;
        } catch (error) {
          return error.status;
        }
      };
      expect(verdict(prepped)).toBe(0);
      expect(verdict(bare)).toBe(1);
      expect(verdict(amended)).toBe(1);
    } finally {
      removeFolderSync(dir);
    }
  });

  it("refuses a merge commit on top", () => {
    expect(guardRefusal(`${line(h, `${r} ${x}`, RELEASE_BOT, agentCommitSubject(m))}\n${release}`)).not.toBeNull();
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

describe("relevantPath", () => {
  it.each(["src/cli/cli.ts", "package.json", "package-lock.json", "packs/php/rules/x.json", "packs/php/CHANGELOG.md", "docs/release.md", "docs/images/x.png", "docs/rule-syntax/lib/core.rerail",
    "skills/rerail-create/SKILL.md", "plugins/claude/skills/install/SKILL.md", ".changelog/fixed-x.md", ".changeset/fixed-y.md", "context7.json", "README.md"])("counts %s", (path) => expect(relevantPath(path)).toBe(true));
  it.each([".github/workflows/ci.yml", "test/scripts/x.test.mjs", "scripts/release/core.mjs", "CONTRIBUTING.md", "plugins/claude/commands/x.md", ".claude/skills/release-prep/SKILL.md", "benchmark/x.ts"])("does not count %s", (path) => expect(relevantPath(path)).toBe(false));
});

describe("relevantPullRequests", () => {
  const pr = (number, head, files) => ({ number, sha: String(number).repeat(40).slice(0, 40), title: "t", head, files });
  it("keeps a merged pull request that changed a relevant path", () => {
    expect(relevantPullRequests([pr(1, "a", ["src/a.ts"]), pr(2, "b", ["test/a.test.ts", ".github/x.yml"]), pr(3, "c", ["test/a.test.ts", "docs/a.md"])]).map(({ number }) => number)).toEqual([1, 3]);
  });
  it("leaves out a merge of the Release pull request, but not a fork's branch named like it", () => {
    expect(relevantPullRequests([pr(1, RELEASE_BRANCH, ["CHANGELOG.md", "package.json"]), pr(2, `fork:${RELEASE_BRANCH}`, ["src/a.ts"])]).map(({ number }) => number)).toEqual([2]);
  });
  it("leaves out a merge that changed no file", () => {
    expect(relevantPullRequests([pr(1, "a", [])])).toEqual([]);
  });
});

describe("planKind", () => {
  const base = { full: false, previous: true, stableMoved: false, prs: [], stale: [] };
  const work = [{ prs: [1201] }, { stale: [{ lead: "L" }] }, { stableMoved: true }, { prs: [1201], stale: [{ lead: "L" }], stableMoved: true }];

  it("reproduces with a previous edit set, nothing relevant merged, nothing stale and stable unchanged", () => expect(planKind(base)).toBe("reproduce"));

  it("is incremental when a relevant pull request merged, a previous edit is stale, or the stable release moved", () => {
    for (const rest of work) expect(planKind({ ...base, ...rest })).toBe("incremental");
  });

  it("needs a full pass, not asked for, with no previous edit set, whatever else holds", () => {
    for (const rest of [{}, ...work]) expect(planKind({ ...base, ...rest, previous: false })).toBe("needs-full");
  });

  it("is full only when asked for, whatever else holds, an entries check asked for too", () => {
    for (const rest of [{}, { previous: false }, { entries: true }, ...work]) expect(planKind({ ...base, ...rest, full: true })).toBe("full");
  });

  it("checks every entry when asked for, with nothing merged or with work, once a previous edit set exists", () => {
    for (const rest of [{}, ...work]) expect(planKind({ ...base, ...rest, entries: true })).toBe("entries");
    for (const rest of [{}, ...work]) expect(planKind({ ...base, ...rest, entries: true, previous: false })).toBe("needs-full");
  });

  it("runs the model rather than reproducing on a fresh start after a merge, or when a version being promoted has its lead checked", () => {
    for (const rest of [{ fresh: true }, { promote: "0.2.2" }]) {
      expect(planKind({ ...base, ...rest })).toBe("incremental");
      expect(planKind({ ...base, ...rest, previous: false })).toBe("needs-full");
      expect(planKind({ ...base, ...rest, entries: true })).toBe("entries");
      expect(planKind({ ...base, ...rest, full: true })).toBe("full");
    }
    expect(planKind({ ...base, promote: "" })).toBe("reproduce");
  });
});

describe("task file", () => {
  it("is one reviewer-task block holding the keys Reviewer's task workflow reads", () => {
    expect(Object.keys(TASK).sort()).toEqual(["commands", "comment", "commit", "editablePaths", "env", "packageJsonKeys", "skill", "target", "writable"]);
    expect(TASK.skill).toBe("release-prep");
    expect(TASK.target).toEqual({ branch: RELEASE_BRANCH, baseAuthor: RELEASE_BOT });
    expect(TASK.comment).toEqual({ marker: "release-prep", state: ["through", "stable", "entries-checked", "pr"] });
    expect(agentCommitSubject("0123456789abcdef")).toBe(TASK.commit.subject.replace("{through:10}", "0123456789"));
  });

  it("names scripts that exist, run with node, and env names Reviewer accepts", () => {
    const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
    for (const command of [TASK.commands.plan, TASK.commands.export]) expect(command).toMatch(/^node scripts\/release\/prep\/[a-z-]+\.mjs$/u);
    for (const path of [TASK.commands.plan, TASK.commands.export].map((command) => command.slice("node ".length)).concat(TASK.commands.model.map(({ run }) => run))) {
      expect(() => readFileSync(join(root, path)), path).not.toThrow();
    }
    for (const name of Object.values(TASK.env)) expect(name).toMatch(/^RELEASE_PREP_[A-Z_]+$/u);
  });

  it("refuses a file with no block, or two", () => {
    expect(() => readTaskFile("# Release prep\n")).toThrow(/one ```json reviewer-task block/u);
    const block = "```json reviewer-task\n{}\n```\n";
    expect(() => readTaskFile(block + block)).toThrow(/one ```json reviewer-task block/u);
    expect(() => readTaskFile("```json reviewer-task\n{\n```\n")).toThrow(/JSON/u);
  });

  it.each([
    ["package.json", "**/package.json", true],
    ["packs/a/package.json", "**/package.json", true],
    ["docs/a.md", "docs/**/*.md", true],
    ["docs/x/y/a.md", "docs/**/*.md", true],
    ["docs/.hidden/a.md", "docs/**/*.md", false],
    ["packs/a/b/CHANGELOG.md", "packs/*/CHANGELOG.md", false],
    ["docs/rule-syntax/lib/a.md", "docs/rule-syntax/lib/**", true],
  ])("editablePath matches the contract's glob table: %s with %s is %s", (path, pattern, match) => expect(editablePath(path, [pattern])).toBe(match));

  it("negates every docs path core ships from, so release prep never edits what core ships", () => {
    for (const shipped of SHIPPED_FROM_NOT_SHIPPED) {
      expect(TASK.editablePaths).toContain(`!${shipped}**`);
      expect(prepPathRefusal(`${shipped}a.md`, TASK)).toMatch(/release prep/u);
    }
  });

  it("keeps the package.json limits: 20 keywords of 1 to 50 characters, and this repository", () => {
    expect(TASK.packageJsonKeys).toEqual({
      keywords: { type: "string-list", maxItems: 20, itemLength: [1, 50] },
      repository: { type: "repository", repo: "neralabs/rerail" },
    });
  });
});

describe("prepPathRefusal", () => {
  it.each(["CHANGELOG.md", "packs/php/CHANGELOG.md", "README.md",
    "docs/release.md", "context7.json", "packs/php/README.md", "skills/rerail-create/SKILL.md",
    "plugins/claude/skills/install/SKILL.md", "package.json", "packs/php/package.json", "docs/a/b.md", "skills/a/b/c.md", "plugins/x/skills/y.md"])("allows %s", (path) => expect(prepPathRefusal(path, TASK)).toBeNull());
  it.each(["src/cli/cli.ts", "src/harness/rerail-commands.ts", ".github/workflows/ci.yml", "skills/x/script.mjs",
    "test/a.test.ts", "package-lock.json", "packs/php/rules/README.md", "packs/php/x/CHANGELOG.md", "plugins/claude/commands/x.md",
    "docs/rule-syntax/lib/core.rerail", "docs/images/x.png", ".changelog/fixed-x.md", ".changeset/fixed-y.md", ".changelog/README.md", ".changeset/config.json", ".changelog/a/b.md", "docs/../src/cli/cli.ts", "skills/../.github/x.md", "/docs/a.md",
    "docs/./a.md", "docs//a.md", "docs/a\u0000b.md", "docs/a\tb.md", "docs/a.md/", "docs/.git/x.md", "docs/.GIT/x.md", "docs/.Git./x.md", "skills/x/.git /a.md",
    "docs\\a.md", "docs/a\\b.md", "docs/c:a.md", "docs/a.md:stream", "docs/GIT~1/x.md", "docs/RELEAS~1.MD"])("refuses %j", (path) => expect(prepPathRefusal(path, TASK)).toMatch(/release prep/));
  it("refuses a Markdown file under what core ships from docs/", () => expect(prepPathRefusal("docs/rule-syntax/lib/notes.md", TASK)).toMatch(/release prep/));
  it("names the path and where the rule is written", () => {
    expect(prepPathRefusal("src/a.ts", TASK)).toBe("`src/a.ts` is not a path release prep edits (docs/release.md, \"Release pull request\")");
  });
});

describe("packageJsonRefusal", () => {
  const base = JSON.stringify({ name: "p", version: "1.0.0", keywords: ["a"] }, null, 2);
  it("allows keywords and repository only", () => {
    expect(packageJsonRefusal(base, JSON.stringify({ name: "p", version: "1.0.0", keywords: ["a", "b"], repository: "github:neralabs/rerail" }, null, 2), TASK)).toBeNull();
    expect(packageJsonRefusal(base, JSON.stringify({ name: "p", version: "1.0.1", keywords: ["a"] }, null, 2), TASK)).toMatch(/version/);
  });
  it("names the first other key that differs, including one added or removed", () => {
    expect(packageJsonRefusal(base, JSON.stringify({ name: "p", version: "1.0.0", keywords: ["a"], scripts: {} }), TASK)).toMatch(/scripts/);
    expect(packageJsonRefusal(base, JSON.stringify({ version: "1.0.0", keywords: ["a"] }), TASK)).toMatch(/name/);
  });

  const withKey = (key, value) => JSON.stringify({ name: "p", version: "1.0.0", keywords: ["a"], [key]: value });
  const REPOSITORY = 'package.json `repository` may change only to this repository, https://github.com/neralabs/rerail, in a form npm reads (docs/release.md, "Release pull request")';
  const KEYWORDS = 'package.json `keywords` must be an array of at most 20 strings of 1 to 50 characters each (docs/release.md, "Release pull request")';

  it("lets repository change only to this repository, in each form npm reads, with a plain relative directory", () => {
    const urls = ["git+https://github.com/neralabs/rerail.git", "https://github.com/neralabs/rerail", "github:neralabs/rerail"];
    for (const url of urls) {
      expect(packageJsonRefusal(base, withKey("repository", url), TASK)).toBeNull();
      expect(packageJsonRefusal(base, withKey("repository", { type: "git", url }), TASK)).toBeNull();
      expect(packageJsonRefusal(base, withKey("repository", { type: "git", url, directory: "packs/php" }), TASK)).toBeNull();
    }
  });

  it("refuses repository changed to another repository or form, or removed, without echoing it", () => {
    const refused = [
      "https://github.com/someone/rerail",
      "git+https://github.com/neralabs/rerail-fork.git",
      "https://github.com/neralabs/rerail.git/../other",
      "github:neralabs/rerail#main",
      "neralabs/rerail",
      { type: "git", url: "https://example.com/neralabs/rerail" },
      { type: "svn", url: "https://github.com/neralabs/rerail" },
      { url: "https://github.com/neralabs/rerail" },
      { type: "git", url: "https://github.com/neralabs/rerail", directory: "../other" },
      { type: "git", url: "https://github.com/neralabs/rerail", directory: "/packs/php" },
      { type: "git", url: "https://github.com/neralabs/rerail", directory: "packs/./php" },
      { type: "git", url: "https://github.com/neralabs/rerail", directory: "" },
      { type: "git", url: "https://github.com/neralabs/rerail", directory: "packs\\php" },
      { type: "git", url: "https://github.com/neralabs/rerail", bugs: "x" },
      ["https://github.com/neralabs/rerail"],
      null,
      7,
    ];
    for (const value of refused) expect(packageJsonRefusal(base, withKey("repository", value), TASK), JSON.stringify(value)).toBe(REPOSITORY);
    const held = withKey("repository", "github:neralabs/rerail");
    expect(packageJsonRefusal(held, JSON.stringify({ name: "p", version: "1.0.0", keywords: ["a"] }), TASK)).toBe(REPOSITORY);
  });

  it("compares own keys only: a `__proto__` key added or removed is a change", () => {
    const added = '{"name":"p","version":"1.0.0","keywords":["a"],"__proto__":{}}';
    expect(packageJsonRefusal(base, added, TASK)).toBe('package.json `__proto__` is not a key release prep edits (docs/release.md, "Release pull request")');
    expect(packageJsonRefusal(added, base, TASK)).toMatch(/`__proto__`/u);
    expect(packageJsonRefusal(added, added, TASK)).toBeNull();
  });

  it("leaves a repository it did not change alone, whatever it holds", () => {
    const odd = withKey("repository", "https://example.com/elsewhere");
    expect(packageJsonRefusal(odd, odd.replace('["a"]', '["a","b"]'), TASK)).toBeNull();
  });

  it("lets keywords be at most 20 strings of 1 to 50 characters, and refuses any other change, a removal included", () => {
    expect(packageJsonRefusal(base, withKey("keywords", Array.from({ length: 20 }, (_, index) => `k${index}`)), TASK)).toBeNull();
    expect(packageJsonRefusal(base, withKey("keywords", ["x".repeat(50), "y"]), TASK)).toBeNull();
    expect(packageJsonRefusal(base, withKey("keywords", []), TASK)).toBeNull();
    for (const value of [Array.from({ length: 21 }, (_, index) => `k${index}`), ["x".repeat(51)], [""], ["a", 1], "a", { a: 1 }, null]) {
      expect(packageJsonRefusal(base, withKey("keywords", value), TASK), JSON.stringify(value)).toBe(KEYWORDS);
    }
    expect(packageJsonRefusal(base, JSON.stringify({ name: "p", version: "1.0.0" }), TASK)).toBe(KEYWORDS);
  });
});

describe("previousRun", () => {
  const edits = [{ lead: "L" }, { path: "docs/a.md", old: "x", new: "y" }];
  const status = "## Checklist status\n\n- done\n";
  const digest = runDigest({ edits, status });
  it("is the stored edit set and status when their digest is the status comment's", () => {
    expect(previousRun({ edits: JSON.stringify(edits), status, digest })).toEqual({ edits, status });
  });
  it("is none on a full pass, which starts from the Release commit alone", () => {
    expect(previousRun({ edits: JSON.stringify(edits), status, digest, full: true })).toBeNull();
    expect(previousRun({ edits: JSON.stringify(edits), status, digest, full: false })).toEqual({ edits, status });
  });
  it("is none when the status changed, though the edit set did not: the status is checked too", () => {
    expect(previousRun({ edits: JSON.stringify(edits), status: `${status}- forged\n`, digest })).toBeNull();
  });
  it("is none when the digest differs, the status comment has none, a file is missing, or the edit set is not a JSON array", () => {
    expect(previousRun({ edits: JSON.stringify(edits), status, digest: runDigest({ edits: [], status }) })).toBeNull();
    expect(previousRun({ edits: JSON.stringify(edits), status, digest: null })).toBeNull();
    expect(previousRun({ edits: null, status, digest })).toBeNull();
    expect(previousRun({ edits: JSON.stringify(edits), status: null, digest })).toBeNull();
    expect(previousRun({ edits: "{", status, digest })).toBeNull();
    expect(previousRun({ edits: JSON.stringify({ edits }), status, digest: runDigest({ edits: { edits }, status }) })).toBeNull();
  });
});

describe("runStart", () => {
  const edits = [{ lead: "L", was: "" }, { path: "docs/a.md", old: "x", new: "y" }];
  const status = "## Checklist status\n\n- done\n";
  const digest = runDigest({ edits, status });
  const comment = (pull) => withDigest(withWatermark(pull === null ? "status" : withPullMark("status", pull), "a".repeat(40)), digest);
  const start = (body, bodyPull, rest = {}) => runStart({ body, bodyPull, openPull: 1180, edits: JSON.stringify(edits), status, full: false, ...rest });

  it("starts from the stored edit set and status its digest names when the comment is the open Release pull request's own, a comment from before the marker included", () => {
    expect(start(comment(1180), 1180)).toEqual({ previous: edits, status, fresh: false });
    expect(start(comment(null), 1180)).toEqual({ previous: edits, status, fresh: false });
  });

  it("starts from an empty edit set and no status, verified, when the comment's edit set was made for another Release pull request: one that merged", () => {
    // The last merged one's comment, read as a fallback, with the marker or from before it, and one carried onto the open one.
    for (const [body, bodyPull] of [[comment(1099), 1099], [comment(null), 1099], [comment(1099), 1180]]) {
      expect(start(body, bodyPull)).toEqual({ previous: [], status: null, fresh: true });
    }
  });

  it("starts from nothing, so a full pass is due, with no comment or a digest that matches no stored set; and a full pass reads nothing", () => {
    expect(start(null, null)).toEqual({ previous: null, status: null, fresh: false });
    expect(start(comment(1180), 1180, { status: "other" })).toEqual({ previous: null, status: null, fresh: false });
    for (const [body, bodyPull] of [[comment(1180), 1180], [comment(1099), 1099]]) expect(start(body, bodyPull, { full: true })).toEqual({ previous: null, status: null, fresh: false });
  });
});

describe("firstReleaseTag", () => {
  it("is the oldest plain release among the tags that have a commit", () => {
    expect(firstReleaseTag(["v0.2.7", "v0.3.0"])).toBe("v0.2.7");
  });

  it("skips beta and next previews, which have no section in CHANGELOG.md, so a commit only a preview has is in no release yet", () => {
    expect(firstReleaseTag(["v0.3.0-beta.1", "v0.3.0-beta.2", "v0.3.0"])).toBe("v0.3.0");
    expect(firstReleaseTag(["v0.1.0-next.4", "v0.1.0"])).toBe("v0.1.0");
    expect(firstReleaseTag(["v0.3.0-beta.1", "v0.3.0-beta.2"])).toBe("");
  });

  it("is empty when no tag has the commit", () => {
    expect(firstReleaseTag([""])).toBe("");
    expect(firstReleaseTag([])).toBe("");
  });
});

describe("localSince", () => {
  const [since, watermark] = ["a", "b"].map((letter) => letter.repeat(40));
  const ancestors = new Set([`${since} ${watermark}`]);
  const local = (rest = {}) => localSince({ since, actions: false, full: false, watermark, isAncestor: (a, b) => ancestors.has(`${a} ${b}`), ...rest });

  it("starts a run by hand from the commit it names, on the way to the watermark", () => expect(local()).toBe(since));

  it("names none when it is unset", () => expect(local({ since: "", actions: true, full: true })).toBeNull());

  it("is refused on Actions, with a full pass, and for a short sha or one not on the way to the watermark", () => {
    expect(() => local({ actions: true })).toThrow("RELEASE_PREP_SINCE is for a run by hand");
    expect(() => local({ full: true })).toThrow("RELEASE_PREP_FULL");
    expect(() => local({ since: since.slice(0, 10) })).toThrow("not a full commit sha on the way to the watermark");
    expect(() => local({ since: "c".repeat(40) })).toThrow("not a full commit sha on the way to the watermark");
  });

  it("starts an incremental run, fresh from an empty edit set, with the stable release unmoved, when nothing else is due", () => {
    const commits = { kind: "release", head: "1".repeat(40), release: "2".repeat(40), watermark };
    const origin = localOrigin(since);
    expect(origin).toMatchObject({ body: "", bodyPull: null, since, start: { previous: [], status: null, fresh: true } });
    // As main wires runOrigin's result into planRun: a fresh start keeps no digest.
    const { previous, fresh } = origin.start;
    const plan = planRun({ commits, since: origin.since, lastStable: origin.lastStable("0.2.3"), stable: "0.2.3", full: false, previous, previousDigest: fresh ? "" : "d".repeat(64), merged: [], stale: [], fresh });
    expect(plan).toMatchObject({ kind: "incremental", since, stableMoved: false, previousDigest: "" });
  });
});

describe("taskPlan", () => {
  const [watermark, checked, previous] = ["a", "b", "c"].map((digit) => digit.repeat(40));
  const previousBody = withPullMark(withEntriesMark(withStableMark(withWatermark(`${STATUS_HEADER}\n\nstatus`, previous), "0.2.2"), checked), 1180);
  const planned = (kind, reason = "", body = previousBody, bodyPull = 1200) => taskPlan({ kind, reason, watermark, stable: "0.2.3", pull: 1200, checked, previousBody: body, bodyPull });
  const ran = { through: watermark, stable: "0.2.3", "entries-checked": checked, pr: "1200" };

  it("runs the model on an incremental run, an entries run and a full pass, with the turn cap of each", () => {
    expect(planned("incremental")).toEqual({ run: "model", note: "", state: ran, maxTurns: 200 });
    for (const kind of ["entries", "full"]) expect(planned(kind)).toEqual({ run: "model", note: "", state: ran, maxTurns: 800 });
  });

  it("exports the previous edit set without the model on a reproduce run", () => {
    expect(planned("reproduce")).toEqual({ run: "apply", note: "", state: ran });
  });

  it("does nothing, with no note, when no Release pull request is open", () => {
    expect(taskPlan({ kind: "skip", reason: "" })).toEqual({ run: "none", note: "", state: {} });
  });

  it("writes one line of note, of at most 500 characters, on a foreign head and on a full pass due", () => {
    const notes = [planned("foreign").note, planned("needs-full", "no-previous").note, planned("needs-full", "no-watermark").note];
    expect(notes[0]).toBe("A commit by someone else is on top of the Release commit, so release prep pushed nothing; it runs again at the next rebuild.");
    expect(notes[1]).toBe("A full pass is due (no stored edit set matches this comment), so release prep pushed nothing. Run `gh workflow run release-prep.yml -f full=true`.");
    expect(notes[2]).toContain("this comment records no commit on `main` the last run checked through");
    for (const note of notes) expect(note.length <= 500 && !note.includes("\n")).toBe(true);
    for (const kind of ["foreign", "needs-full"]) expect(planned(kind, kind === "needs-full" ? "no-previous" : "")).toMatchObject({ run: "none" });
  });

  it("carries every marker of the comment it read on a run that pushes nothing, so the comment keeps its watermark", () => {
    const kept = { through: previous, stable: "0.2.2", "entries-checked": checked, pr: "1180" };
    expect(planned("needs-full", "no-previous").state).toEqual(kept);
    expect(planned("foreign").state).toEqual(kept);
  });

  it("names the pull request the comment it read is on when that holds no pr marker, never the open one, and removes a marker the comment lacks", () => {
    expect(planned("needs-full", "no-previous", withWatermark("status", previous), 1180).state).toEqual({ through: previous, stable: "", "entries-checked": "", pr: "1180" });
    expect(planned("foreign", "", null, null).state).toEqual({ through: "", stable: "", "entries-checked": "", pr: "" });
  });

  it("removes the entries-checked marker on a run that has none to carry", () => {
    expect(taskPlan({ kind: "incremental", reason: "", watermark, stable: "0.2.3", pull: 1200, checked: null, previousBody, bodyPull: 1200 }).state["entries-checked"]).toBe("");
  });

  it("never plans a full pass or an entries run the dispatch did not ask for: either would advance the entries-checked marker", () => {
    const work = { stableMoved: true, prs: [1], stale: [], fresh: false, promote: "" };
    for (const previous of [true, false]) {
      for (const entries of [true, false]) expect(planKind({ full: false, entries, previous, ...work })).not.toBe("full");
      expect(planKind({ full: false, entries: false, previous, ...work })).not.toBe("entries");
    }
    expect(planned("incremental")).toMatchObject({ run: "model", maxTurns: 200 });
    // Neither runs the model, so neither has a turn cap to raise.
    expect(planned("reproduce")).toMatchObject({ run: "apply" });
    expect(planned("needs-full", "no-previous")).toMatchObject({ run: "none" });
    for (const kind of ["reproduce", "needs-full"]) expect(planned(kind, kind === "needs-full" ? "no-previous" : "")).not.toHaveProperty("maxTurns");
  });
});

describe("releasePull", () => {
  const head = "d".repeat(40);
  const unasked = () => {
    throw new Error("openReleasePull was called");
  };

  it("on the task workflow, is the pull request and head the agent job read, without asking GitHub", () => {
    expect(releasePull({ TASK_OUT: "/run", TASK_PULL: "1200", TASK_HEAD: head }, unasked)).toEqual({ number: 1200, headRefOid: head });
  });

  it("on the task workflow, refuses a pull request or head that is not one", () => {
    for (const TASK_PULL of ["", "0", "12a", "1200\n"]) expect(() => releasePull({ TASK_OUT: "/run", TASK_PULL, TASK_HEAD: head }, unasked)).toThrow(/TASK_PULL/u);
    for (const TASK_HEAD of ["", "main", "D".repeat(40)]) expect(() => releasePull({ TASK_OUT: "/run", TASK_PULL: "1200", TASK_HEAD }, unasked)).toThrow(/TASK_HEAD/u);
  });

  it("in a local run, reads the open Release pull request", () => {
    expect(releasePull({}, () => ({ number: 7, headRefOid: head }))).toEqual({ number: 7, headRefOid: head });
    expect(releasePull({}, () => null)).toBeNull();
  });
});

describe("dispatchAsks", () => {
  it("reads a dispatch with nothing ticked, as Reviewer passes it (strings), as an incremental run", () => {
    expect(dispatchAsks({ RELEASE_PREP_FULL: "false", RELEASE_PREP_ENTRIES: "false", RELEASE_PREP_PROMOTE: "" })).toEqual({ full: false, entries: false, promote: "" });
    expect(dispatchAsks({})).toEqual({ full: false, entries: false, promote: "" });
  });

  it("asks for a full pass or an entries run only on the exact string true", () => {
    expect(dispatchAsks({ RELEASE_PREP_FULL: "true", RELEASE_PREP_ENTRIES: "true" })).toEqual({ full: true, entries: true, promote: "" });
    expect(dispatchAsks({ RELEASE_PREP_FULL: "1", RELEASE_PREP_ENTRIES: "TRUE" })).toEqual({ full: false, entries: false, promote: "" });
  });

  it("names the version being promoted, and refuses anything but a version", () => {
    expect(dispatchAsks({ RELEASE_PREP_PROMOTE: "0.2.3" }).promote).toBe("0.2.3");
    expect(() => dispatchAsks({ RELEASE_PREP_PROMOTE: "latest" })).toThrow("RELEASE_PREP_PROMOTE is not a version");
  });
});

describe("runFolders", () => {
  it("in a local run, resolves the run's folder against the caller's directory before main moves to the work tree's top", () => {
    // export.mjs resolves its folder before it changes directory; a relative <out> from a subfolder must name the same one.
    const source = readFileSync(join(here, "../../scripts/release/prep/plan.mjs"), "utf8");
    const main = source.slice(source.indexOf("function main("), source.indexOf("if (process.argv[1]"));
    const resolved = main.indexOf("resolve(outArg)");
    expect(resolved).toBeGreaterThan(-1);
    expect(resolved).toBeLessThan(main.indexOf("process.chdir("));
  });

  it("on the task workflow, takes every folder from the contract's variables", () => {
    const env = { TASK_OUT: "/run/out", TASK_EXPORT: "/run/export", TASK_PREVIOUS: "/run/previous", TASK_TRUSTED: "/run/trusted", RELEASE_PREP_STABLE_TREE: "/elsewhere", RELEASE_PREP_PREVIOUS: "/elsewhere/edits.json" };
    expect(runFolders(env, undefined, "/work")).toEqual({
      out: "/run/out",
      export: "/run/export",
      previous: { edits: join("/run/previous", "edits.json"), status: join("/run/previous", "status.md") },
      stable: join("/run/out", "stable"),
      trusted: "/run/trusted",
    });
    expect(runFolders({ ...env, TASK_PREVIOUS: "" }, undefined, "/work").previous).toEqual({ edits: null, status: null });
  });

  it("in a local run, takes the out folder from its argument and the rest from today's names", () => {
    // resolve and join, as runFolders does: on Windows "/o" resolves to the current drive's root.
    expect(runFolders({ RELEASE_PREP_PREVIOUS: "/p/edits.json", RELEASE_PREP_PREVIOUS_STATUS: "/p/status.md", RELEASE_PREP_STABLE_TREE: "/s", RELEASE_PREP_TRUSTED: "/t" }, "/o", "/work")).toEqual({
      out: resolve("/o"),
      export: join(resolve("/o"), "export"),
      previous: { edits: "/p/edits.json", status: "/p/status.md" },
      stable: resolve("/s"),
      trusted: resolve("/t"),
    });
    expect(runFolders({}, "/o", "/work")).toMatchObject({ previous: { edits: null, status: null }, stable: "", trusted: "/work" });
    expect(() => runFolders({}, undefined, "/work")).toThrow(/usage/u);
  });
});

describe("planRun", () => {
  const [h, r, m, s] = ["1", "2", "3", "4"].map((digit) => digit.repeat(40));
  const commits = { kind: "release", head: h, release: r, watermark: m };
  const merged = [{ number: 1201, sha: s, title: "A fix", head: "ggiangi/a", files: ["src/a.ts"] }];
  const base = { commits, since: s, lastStable: "0.2.1", stable: "0.2.1", full: false, previous: [{ lead: "L" }], previousDigest: "d".repeat(64), merged: [], stale: [] };

  it("skips with no open Release pull request", () => expect(planRun({ ...base, commits: null })).toEqual({ kind: "skip", reason: "" }));

  it("waits for the next rebuild with someone else's commit on top", () => {
    expect(planRun({ ...base, commits: { kind: "foreign", head: h } })).toEqual({ kind: "foreign", head: h, reason: "" });
  });

  it("reproduces the previous edit set when nothing relevant merged since the watermark", () => {
    expect(planRun(base)).toEqual({ kind: "reproduce", reason: "", since: s, watermark: m, head: h, release: r, prs: [], prCommits: {}, stable: "0.2.1", stableMoved: false, stale: [], previousDigest: "d".repeat(64) });
  });

  it("lists the relevant pull requests merged since the watermark, each with its commit on main's first parent", () => {
    const irrelevant = { number: 1202, sha: r, title: "CI", head: "ggiangi/b", files: [".github/workflows/ci.yml"] };
    expect(planRun({ ...base, merged: [...merged, irrelevant] })).toMatchObject({ kind: "incremental", prs: [1201], prCommits: { 1201: s } });
  });

  it("leaves out a pull request the stable release already shipped, on every kind of run, a full pass included", () => {
    const later = { number: 1203, sha: r, title: "Docs", head: "ggiangi/c", files: ["docs/a.md"] };
    const shipped = (sha) => sha === s;
    expect(planRun({ ...base, merged: [...merged, later], shipped })).toMatchObject({ kind: "incremental", prs: [1203], prCommits: { 1203: r } });
    expect(planRun({ ...base, merged: [...merged, later], shipped, entries: true })).toMatchObject({ kind: "entries", prs: [1203] });
    expect(planRun({ ...base, merged: [...merged, later], shipped, full: true })).toMatchObject({ kind: "full", prs: [1203] });
    expect(planRun({ ...base, merged, shipped })).toMatchObject({ kind: "reproduce", prs: [] });
  });

  it("checks every entry when a dispatch asks, from the previous edit set, as an incremental run would, with nothing merged too", () => {
    expect(planRun({ ...base, entries: true })).toMatchObject({ kind: "entries", reason: "", prs: [], previousDigest: "d".repeat(64) });
    expect(planRun({ ...base, entries: true, merged })).toMatchObject({ kind: "entries", prs: [1201] });
    expect(planRun({ ...base, entries: true, full: true })).toMatchObject({ kind: "full" });
    expect(planRun({ ...base, entries: true, previous: null, previousDigest: null })).toMatchObject({ kind: "needs-full", reason: "no-previous" });
  });

  it("is incremental with a stale previous edit, listing it", () => {
    expect(planRun({ ...base, stale: [{ path: "docs/a.md", old: "x", new: "y" }] })).toMatchObject({ kind: "incremental", stale: [{ path: "docs/a.md", old: "x", new: "y" }] });
  });

  it("is incremental when stable moved or is unknown, saying so, so the model checks the lead again", () => {
    expect(planRun({ ...base, stable: "0.2.2" })).toMatchObject({ kind: "incremental", stableMoved: true, stable: "0.2.2", prs: [], stale: [] });
    expect(planRun({ ...base, lastStable: null })).toMatchObject({ kind: "incremental", stableMoved: true });
  });

  it("needs a full pass with no previous edit set, or with no watermark to start from, saying which", () => {
    expect(planRun({ ...base, previous: null, previousDigest: null })).toMatchObject({ kind: "needs-full", reason: "no-previous", previousDigest: "" });
    // The status comment's watermark is not on the way to this one, so the merges since it are unknown.
    expect(planRun({ ...base, since: null })).toMatchObject({ kind: "needs-full", reason: "no-watermark", since: "", prs: [] });
    expect(planRun({ ...base, since: null, previous: null, previousDigest: null, stable: "0.2.2" })).toMatchObject({ kind: "needs-full", reason: "no-previous" });
    expect(planRun({ ...base, since: null, previous: [], fresh: true })).toMatchObject({ kind: "needs-full", reason: "no-watermark" });
  });

  it("starts the model on a fresh start after a merge, or with a version being promoted, though nothing relevant merged", () => {
    expect(planRun({ ...base, previous: [], previousDigest: "", fresh: true })).toMatchObject({ kind: "incremental", reason: "", prs: [], stale: [] });
    expect(planRun({ ...base, promote: "0.2.2" })).toMatchObject({ kind: "incremental", reason: "" });
    expect(planRun({ ...base, promote: "0.2.2", previous: null })).toMatchObject({ kind: "needs-full", reason: "no-previous" });
  });

  it("is full when a dispatch asks, with or without a previous edit set or watermark", () => {
    expect(planRun({ ...base, full: true })).toMatchObject({ kind: "full", reason: "" });
    expect(planRun({ ...base, full: true, since: null, previous: null, previousDigest: null })).toMatchObject({ kind: "full", reason: "", since: "", prs: [], previousDigest: "" });
  });
});

describe("knownEdit", () => {
  it("takes every edit of a known shape", () => {
    const edits = [{ lead: "", was: "" }, { lead: "An older set's, with no was" }, { path: "docs/a.md", old: "x", new: "" }, { path: "docs/b.md", create: "" }, { path: "docs/c.md", delete: true }];
    for (const edit of edits) expect(knownEdit(edit), JSON.stringify(edit)).toBe(true);
  });

  it("refuses an edit of no known shape", () => {
    const bad = [{ path: "docs/a.md" }, { path: "docs/a.md", create: "x", delete: true }, { path: "", delete: true }, { path: "docs/a.md", old: "", new: "y" }, { lead: "L", path: "x.md" }, { path: "docs/a.md", delete: "yes" }, { lead: "L", was: null }, null, "edit", [1]];
    for (const edit of bad) expect(knownEdit(edit), JSON.stringify(edit)).toBe(false);
  });
});

describe("editSetRefusals", () => {
  const tree = { "CHANGELOG.md": "# Changelog\n\n## 0.2.3 (2026-12-01)\n\n### Fixed\n\n- x\n", "docs/a.md": "one\n", "package.json": '{"name":"p","version":"1.0.0","keywords":[]}\n', "docs/link": "../src" };
  const read = (path) => tree[path] ?? null;
  const types = { docs: "tree", "docs/a.md": "blob", "docs/link": "blob", "CHANGELOG.md": "blob", "package.json": "blob", "docs/sub": "commit" };
  const typeAt = (path) => types[path] ?? null;
  const pushed = (edits) => editSetRefusals({ edits, read, typeAt, task: TASK });

  it("applies the edits release prep may make", () => {
    const edits = [{ lead: "The lead.", was: "" }, { path: "docs/a.md", old: "one", new: "two" }, { path: "docs/new.md", create: "made\n" }];
    const { files, applied, stale, refused } = pushed(edits);
    expect([...files.keys()]).toEqual(["CHANGELOG.md", "docs/a.md", "docs/new.md"]);
    expect(files.get("CHANGELOG.md")).toContain("## 0.2.3 (2026-12-01)\n\nThe lead.\n\n### Fixed");
    expect(applied).toEqual(edits);
    expect([stale, [...refused]]).toEqual([[], []]);
  });

  it("drops every edit to a path release prep does not edit, before reading it", () => {
    const unread = (path) => {
      if (path.startsWith("src/")) throw new Error(`read ${path}`);
      return read(path);
    };
    const edits = [{ path: "src/x.ts", create: "x" }, { path: "docs/a.md", old: "one", new: "two" }, { path: "src/x.ts", old: "x", new: "y" }];
    const { files, applied, refused } = editSetRefusals({ edits, read: unread, typeAt, task: TASK });
    expect([...files.keys()]).toEqual(["docs/a.md"]);
    expect(applied).toEqual([edits[1]]);
    expect([...refused]).toEqual([["src/x.ts", "`src/x.ts` is not a path release prep edits (docs/release.md, \"Release pull request\")"]]);
  });

  it("drops a package.json change beyond its keywords and repository, and keeps one within them", () => {
    const version = pushed([{ path: "package.json", old: '"1.0.0"', new: '"1.0.1"' }]);
    expect([version.files.size, version.applied]).toEqual([0, []]);
    expect(version.refused.get("package.json")).toMatch(/`version`/u);
    expect(pushed([{ path: "package.json", old: '"keywords":[]', new: '"keywords":["x"]' }]).files.get("package.json")).toContain('["x"]');
  });

  it("drops a new, deleted or unparsable package.json", () => {
    const reason = (edits, path) => pushed(edits).refused.get(path);
    expect(reason([{ path: "packs/x/package.json", create: "{}" }], "packs/x/package.json")).toMatch(/is new/u);
    expect(reason([{ path: "package.json", delete: true }], "package.json")).toMatch(/was deleted/u);
    expect(reason([{ path: "package.json", old: "}", new: "" }], "package.json")).toMatch(/not JSON/u);
  });

  it("drops a path a directory, a submodule or a file in the Release commit's tree stands in the way of", () => {
    const { refused, files } = pushed([{ path: "docs/link/x.md", create: "x" }, { path: "docs/a.md/b.md", create: "x" }, { path: "docs/sub/x.md", create: "x" }, { path: "docs.md", create: "x" }]);
    expect(files.size).toBe(0);
    expect(refused.get("docs/link/x.md")).toBe("`docs/link/x.md` is under `docs/link`, which is not a directory in the Release commit");
    expect(refused.get("docs/a.md/b.md")).toMatch(/under `docs\/a.md`/u);
    expect(refused.get("docs/sub/x.md")).toMatch(/under `docs\/sub`/u);
    expect(refused.has("docs.md")).toBe(true);
    const types2 = { docs: "tree", "docs/dir.md": "tree" };
    expect(editSetRefusals({ edits: [{ path: "docs/dir.md", create: "x" }], read, typeAt: (path) => types2[path] ?? null, task: TASK }).refused.get("docs/dir.md")).toBe("`docs/dir.md` is a tree in the Release commit, not a file");
  });

  it("drops both paths when the edit set writes one as a file and another under it, before anything is staged", () => {
    const edits = [{ path: "docs/new.md", create: "file\n" }, { path: "docs/a.md", old: "one", new: "two" }, { path: "docs/new.md/b.md", create: "under\n" }];
    const { files, applied, refused } = pushed(edits);
    expect([...files.keys()]).toEqual(["docs/a.md"]);
    expect(applied).toEqual([edits[1]]);
    expect([...refused]).toEqual([
      ["docs/new.md", "`docs/new.md` is written as a file while the edit set also writes `docs/new.md/b.md` under it"],
      ["docs/new.md/b.md", "`docs/new.md/b.md` is under `docs/new.md`, which the edit set also writes as a file"],
    ]);
    const deeper = pushed([{ path: "docs/x/y.md/z.md", create: "z" }, { path: "docs/x", create: "x" }, { path: "docs/x/y.md", create: "y" }]);
    expect([deeper.files.size, [...deeper.refused.keys()].sort()]).toEqual([0, ["docs/x", "docs/x/y.md", "docs/x/y.md/z.md"]]);
  });

  it("judges a file and a directory only among the paths it writes: a path refused already, or deleted, is none", () => {
    // The new package.json is refused on its own; the file it would sit under then stands alone and is kept.
    const refusedChild = pushed([{ path: "docs/pkg.md", create: "x" }, { path: "docs/pkg.md/package.json", create: "{}" }]);
    expect([...refusedChild.files.keys()]).toEqual(["docs/pkg.md"]);
    expect(refusedChild.refused.get("docs/pkg.md/package.json")).toMatch(/is new/u);
    const deleted = pushed([{ path: "docs/a.md", delete: true }, { path: "docs/b.md", create: "x" }]);
    expect([[...deleted.files.keys()], deleted.refused.size]).toEqual([["docs/a.md", "docs/b.md"], 0]);
  });

  it("reports the stale edits of paths it kept", () => {
    const edits = [{ path: "docs/a.md", old: "absent", new: "x" }, { path: "docs/a.md", old: "one", new: "two" }];
    expect(pushed(edits)).toMatchObject({ applied: [edits[1]], stale: [edits[0]] });
  });

  it("drops the stale edits of a path it refused", () => {
    expect(pushed([{ path: "package.json", old: "absent", new: "x" }, { path: "package.json", old: '"1.0.0"', new: '"2.0.0"' }]).stale).toEqual([]);
  });
});

describe("a run that did not check every pull request", () => {
  const [h, r, m, n] = ["1", "2", "3", "6"].map((digit) => digit.repeat(40));
  const edits = [{ path: "docs/a.md", old: "two", new: "2" }];
  const isAncestor = (a, b) => a === b || (a === m && b === n);
  const merged = [{ number: 1300, sha: n, title: "Docs", head: "ggiangi/c", files: ["docs/c.md"] }];
  const previousBody = withStableMark(withWatermark(`${STATUS_HEADER}\n\nstatus`, m), "0.2.1");
  const plan = { kind: "incremental", watermark: n, stable: "0.2.1", pull: 1200, previousBody, entriesBehind: "" };
  /** result.json of a run at watermark `n` whose last run recorded `m`, from `prsComplete`. */
  const result = (prsComplete) => runResult({ plan, entriesComplete: false, prsComplete, isAncestor });
  const nextRun = (through) => planRun({ commits: { kind: "release", head: h, release: r, watermark: n }, since: through, lastStable: "0.2.1", stable: "0.2.1", full: false, previous: edits, previousDigest: "d".repeat(64), stale: [], merged: merged.filter(({ sha }) => isAncestor(through, sha) && through !== sha) });

  it("records the previous watermark, so the next run checks those pull requests again, saying so for this run only", () => {
    const { state, notes } = result("false");
    expect(state.through).toBe(m);
    expect(notes).toContain("- Some pull requests merged since 3333333333 were not fully checked; the next run checks them again.");
    expect(nextRun(state.through)).toMatchObject({ kind: "incremental", since: m, prs: [1300] });
  });

  it("records the watermark it checked through when every pull request was checked, and the next run reproduces", () => {
    const { state, notes } = result("true");
    expect(state.through).toBe(n);
    expect(notes.join("\n")).not.toContain("were not fully checked");
    expect(nextRun(state.through)).toMatchObject({ kind: "reproduce", since: n, prs: [] });
  });

  it("never advances the entries-checked marker past the watermark it records, an entries run that checked every entry included", () => {
    const entries = { ...plan, kind: "entries", previousBody: withEntriesMark(previousBody, m) };
    expect(runResult({ plan: entries, entriesComplete: true, prsComplete: "false", isAncestor }).state["entries-checked"]).toBe(m);
  });
});

describe("a stable release promoted past the watermark a run kept", () => {
  // main: w0 (the kept watermark) < p1 (#1300) < tag (v0.3.0, promoted) < p2 (#1301) < w1 (the next Release commit's parent).
  const [h, r, w0, p1, tag, p2, w1] = ["1", "2", "3", "4", "5", "6", "7"].map((digit) => digit.repeat(40));
  const order = [w0, p1, tag, p2, w1];
  const isAncestor = (a, b) => order.indexOf(a) !== -1 && order.indexOf(a) <= order.indexOf(b);
  const status = "## Checklist\n";
  const edits = [{ path: "docs/a.md", old: "one", new: "two" }];
  const merged = [
    { number: 1300, sha: p1, title: "Shipped", head: "ggiangi/a", files: ["src/a.ts"] },
    { number: 1301, sha: p2, title: "Since stable", head: "ggiangi/b", files: ["src/b.ts"] },
  ];

  it("leaves the shipped pull requests out of the next run, whose checks then complete, so the watermark advances", () => {
    // An earlier run left a pull request not fully checked: the comment keeps w0.
    const recorded = (watermark, stable, prsComplete) => runResult({ plan: { kind: "incremental", watermark, stable, pull: 1200, previousBody: withWatermark(STATUS_HEADER, w0), entriesBehind: "" }, entriesComplete: false, prsComplete, isAncestor }).state;
    const kept = recorded(p1, "0.2.1", "false");
    expect(kept.through).toBe(w0);
    // 0.3.0 is promoted at `tag`, past w0: #1300 shipped in it, and the plan step finds no commit of it since stable.
    const plan = planRun({ commits: { kind: "release", head: h, release: r, watermark: w1 }, since: kept.through, lastStable: kept.stable, stable: "0.3.0", full: false, previous: edits, previousDigest: runDigest({ edits, status }), merged, stale: [], shipped: (sha) => isAncestor(sha, tag) });
    expect(plan).toMatchObject({ kind: "incremental", since: w0, prs: [1301], stableMoved: true });
    // A full pass reads the same `since`, and leaves the shipped one out too.
    expect(planRun({ commits: { kind: "release", head: h, release: r, watermark: w1 }, since: w0, lastStable: "0.2.1", stable: "0.3.0", full: true, previous: null, previousDigest: "", merged, stale: [], shipped: (sha) => isAncestor(sha, tag) })).toMatchObject({ kind: "full", prs: [1301] });
    // Its one pull request is fully checked, so the run records w1.
    const checks = ["entry", "earlier-entries", "docs", "skills-and-slash-commands", "npm-pages", "scrub"].map((check) => ({ item: `#1301: ${check}`, status: "ok", evidence: "checked" }));
    const complete = prsComplete({ prs: plan.prs, overlaps: () => "# Entries since stable that #1301 may have made false\n\nNone.\n", findings: [{ name: "pr-1301-1301.json", text: JSON.stringify({ findings: checks }) }] });
    expect(complete).toBe(true);
    expect(recorded(w1, "0.3.0", String(complete)).through).toBe(w1);
  });
});

describe("runResult", () => {
  // History on main: e (the entries-checked marker) -> p (the recorded watermark) -> w (this run's); o is off it.
  const [e, p, w, o] = ["1", "2", "3", "4"].map((digit) => digit.repeat(40));
  const order = [e, p, w];
  const isAncestor = (x, y) => order.includes(x) && order.includes(y) && order.indexOf(x) <= order.indexOf(y);
  const previousBody = withEntriesMark(withStableMark(withWatermark(`${STATUS_HEADER}\n\nstatus`, p), "0.2.3"), e);
  const plan = { kind: "incremental", watermark: w, stable: "0.2.3", pull: 1200, previousBody, entriesBehind: "2" };
  const result = (rest = {}, complete = {}) => runResult({ plan: { ...plan, ...rest }, entriesComplete: false, prsComplete: "true", isAncestor, ...complete });

  it("records the watermark, npm's stable release and the open pull request, with the entries line first among its notes", () => {
    expect(result()).toEqual({
      state: { through: w, stable: "0.2.3", "entries-checked": e, pr: "1200" },
      notes: ["- Every entry was last checked through 1111111111 (2 pull requests merged since that could change one); run `gh workflow run release-prep.yml -f entries=true` before merging."],
    });
  });

  it("advances the entries-checked marker only on a full pass or an entries run that checked every entry", () => {
    for (const kind of ["full", "entries"]) {
      expect(result({ kind }, { entriesComplete: true }).state["entries-checked"]).toBe(w);
      expect(result({ kind }, { entriesComplete: false }).state["entries-checked"]).toBe(e);
    }
    for (const kind of ["incremental", "reproduce"]) expect(result({ kind }, { entriesComplete: true }).state["entries-checked"]).toBe(e);
    expect(result({ kind: "full" }, { entriesComplete: true }).notes[0]).toBe("- Every entry was checked through this commit.");
  });

  it("removes the entries-checked marker when none still counts, and names no count when it keeps the recorded watermark", () => {
    expect(result({ stable: "0.3.0" }).state["entries-checked"]).toBe("");
    expect(result({ stable: "0.3.0" }).notes[0]).toBe(NO_ENTRY_CHECK);
    const kept = result({}, { prsComplete: "false" });
    expect(kept.state.through).toBe(p);
    expect(kept.notes).toEqual(["- Every entry was last checked through 1111111111; run `gh workflow run release-prep.yml -f entries=true` before merging.", "- Some pull requests merged since 2222222222 were not fully checked; the next run checks them again."]);
  });

  it("adds a note for the stored edits the plan step dropped from published sections, after the others", () => {
    const dropped = result({ stable: "0.2.4", droppedPublished: [{ path: "CHANGELOG.md", versions: ["0.2.3"] }] }, { prsComplete: "false" });
    expect(dropped.notes).toHaveLength(3);
    expect(dropped.notes[2]).toBe("- 0.2.4 is now the stable release, so the stored edit to 0.2.3's section of `CHANGELOG.md` was dropped: those notes are published.");
  });

  it("keeps a local run's RELEASE_PREP_SINCE watermark (plan.json's since) when a pull request was not fully checked and no comment was read", () => {
    const local = result({ previousBody: null, since: p }, { prsComplete: "false" });
    expect(local.state.through).toBe(p);
    expect(local.notes).toContain("- Some pull requests merged since 2222222222 were not fully checked; the next run checks them again.");
  });

  it("stops with recordedWatermark's reason when a pull request was not fully checked and the comment records no watermark on the way", () => {
    for (const body of [null, withWatermark("status", o)]) {
      expect(() => result({ previousBody: body }, { prsComplete: "false" })).toThrow(/the status comment records no watermark on the way to this one/u);
    }
  });
});

describe("statusText", () => {
  it("opens with the hand-edit note and a blank line, then the run's status", () => {
    expect(statusText("## Checklist status\n\n- ok\n")).toBe(`${HAND_EDIT_NOTE}\n\n## Checklist status\n\n- ok\n`);
  });

  it("never repeats the note: a reproduce run's previous status already opens with it", () => {
    const once = statusText("## Checklist status\n");
    expect(statusText(once)).toBe(once);
    expect(statusText(`\n${HAND_EDIT_NOTE}\n\n\n## Needs you\n`)).toBe(`${HAND_EDIT_NOTE}\n\n## Needs you\n`);
  });
});

describe("pushSet", () => {
  const base = "a".repeat(40);
  const tree = { "CHANGELOG.md": "# Changelog\n\n## 0.2.3 (2026-12-01)\n\n### Fixed\n\n- x\n", "docs/a.md": "one\n", "docs/b.md": "gone\n" };

  it("gives each changed file's whole new content, a removal as delete, and nothing for an edit that changes nothing", () => {
    const kept = [{ lead: "The lead.", was: "" }, { path: "docs/a.md", old: "one", new: "two" }, { path: "docs/b.md", delete: true }, { path: "docs/a.md", old: "two", new: "one" }, { path: "docs/c.md", create: "new\n" }];
    const set = pushSet(base, reader(tree), kept);
    expect(set.base).toBe(base);
    expect(set.files).toEqual([
      { path: "CHANGELOG.md", content: "# Changelog\n\n## 0.2.3 (2026-12-01)\n\nThe lead.\n\n### Fixed\n\n- x\n" },
      { path: "docs/b.md", delete: true },
      { path: "docs/c.md", content: "new\n" },
    ]);
    expect([set.applied, set.stale]).toEqual([kept, []]);
  });

  it("drops a lead edit whose was no longer matches: it is stale, in neither the push set nor the kept set", () => {
    const stale = { lead: "The new lead.", was: "An older lead." };
    const set = pushSet(base, reader(tree), [stale, { path: "docs/a.md", old: "one", new: "two" }]);
    expect(set.stale).toEqual([stale]);
    expect(set.applied).toEqual([{ path: "docs/a.md", old: "one", new: "two" }]);
    expect(set.files).toEqual([{ path: "docs/a.md", content: "two\n" }]);
  });

  it("keeps a digest of the applied edits that Reviewer's push job computes the same: the contract's test values", () => {
    const edits = [{ path: "CHANGELOG.md", old: "a", new: "b" }, { lead: "0.2.4 makes x.", was: "0.2.3 lead." }];
    expect(runDigest({ edits, status: "Checked 2 pull requests.\n" })).toBe("4d4b51d87dbdfceb800d104b9b53f9ecb5189de6d8f1dede61a49a7337268758");
    expect(runDigest({ edits: [], status: "" })).toBe("365d24fc88f5c6e4397c7795f4bf0f7f43a7de65a35e3379dfa8403d5fca80d7");
  });
});

describe("entriesLine", () => {
  const [checked, watermark] = ["0123456789".repeat(4), "f".repeat(40)];
  const behind = "- Every entry was last checked through 0123456789 (3 pull requests merged since that could change one); run `gh workflow run release-prep.yml -f entries=true` before merging.";

  it("says every entry was checked through this commit when the marker is the watermark", () => {
    expect(entriesLine({ checked: watermark, watermark, behind: 0 })).toBe("- Every entry was checked through this commit.");
  });

  it("names the marker's first 10 characters and the relevant pull requests merged since, and the command, when behind", () => {
    expect(entriesLine({ checked, watermark, behind: 3 })).toBe(behind);
    expect(entriesLine({ checked, watermark, behind: 1 })).toContain("(1 pull request merged since that could change one)");
  });

  it("counts the entries as checked through this commit when no pull request that could change one merged since", () => {
    expect(entriesLine({ checked, watermark, behind: 0 })).toBe("- Every entry was checked through this commit.");
  });

  it("says no run has checked every entry since the stable release with no marker", () => {
    expect(entriesLine({ checked: null, watermark, behind: 0 })).toBe(NO_ENTRY_CHECK);
  });

  it("names no count when the plan step counted none for this watermark", () => {
    expect(entriesLine({ checked, watermark, behind: null })).toBe("- Every entry was last checked through 0123456789; run `gh workflow run release-prep.yml -f entries=true` before merging.");
    expect(entriesLine({ checked: watermark, watermark, behind: null })).toBe("- Every entry was checked through this commit.");
  });
});

describe("behindShown", () => {
  const [m, k] = ["3".repeat(40), "6".repeat(40)];
  it("is the plan step's count when the comment records the watermark the plan counted to", () => {
    expect(behindShown({ entriesBehind: "4", watermark: m }, m)).toBe(4);
    expect(behindShown({ entriesBehind: "0", watermark: m }, m)).toBe(0);
  });
  it("is none when the plan counted none, counted to another watermark (a moved run that kept the recorded one), or in a local run", () => {
    expect(behindShown({ entriesBehind: "", watermark: m }, m)).toBeNull();
    expect(behindShown({ entriesBehind: "4", watermark: m }, k)).toBeNull();
    expect(behindShown({ entriesBehind: undefined, watermark: undefined }, m)).toBeNull();
  });
});

describe("entriesChecked", () => {
  // History on main: e (an entries run's watermark) -> a (the agent's) -> c (the Release commit's parent now); o is off it.
  const [e, a, c, o] = ["1", "2", "3", "4"].map((digit) => digit.repeat(40));
  const order = [e, a, c];
  const isAncestor = (x, y) => order.includes(x) && order.includes(y) && order.indexOf(x) <= order.indexOf(y);
  const previous = withEntriesMark(withStableMark(withWatermark("status", e), "0.2.1"), e);
  const checked = (rest) => entriesChecked({ kind: "incremental", watermark: a, agentWatermark: a, previous, stable: "0.2.1", isAncestor, complete: true, ...rest });

  it("advances to the watermark after a full pass or an entries run that kept its set at the agent's own watermark", () => {
    for (const kind of ["full", "entries"]) {
      expect(checked({ kind })).toBe(a);
      // Whatever the previous marker, the stable release moved or not.
      expect(checked({ kind, previous: null, stable: "0.3.0" })).toBe(a);
    }
  });

  it("carries the previous marker when a full pass or an entries run left an entry not checked", () => {
    for (const kind of ["full", "entries"]) {
      expect(checked({ kind, complete: false })).toBe(e);
      expect(checked({ kind, complete: false, stable: "0.3.0" })).toBeNull();
    }
  });

  it("never advances past the watermark the run checked: a moved run that kept the recorded watermark carries the marker", () => {
    expect(checked({ kind: "entries", watermark: c, agentWatermark: a })).toBe(e);
    expect(checked({ kind: "full", watermark: c, agentWatermark: undefined })).toBe(e);
  });

  it("carries the previous marker on every other run, a reproduce or an incremental one, or a local one that names no kind", () => {
    for (const kind of ["reproduce", "incremental", undefined]) expect(checked({ kind })).toBe(e);
  });

  it("resets when the stable release moved, or the comment records none: the entries since the new stable were never all checked", () => {
    expect(checked({ stable: "0.2.2" })).toBeNull();
    expect(checked({ previous: withEntriesMark(withWatermark("status", e), e) })).toBeNull();
  });

  it("is none with no marker, or one that is not on the way to the watermark", () => {
    expect(checked({ previous: withStableMark(withWatermark("status", e), "0.2.1") })).toBeNull();
    expect(checked({ previous: null })).toBeNull();
    expect(checked({ previous: withEntriesMark(withStableMark("status", "0.2.1"), o) })).toBeNull();
  });
});

describe("entriesBehind", () => {
  const marker = "1".repeat(40);
  const never = () => {
    throw new Error("counted");
  };
  const counted = (kind, checked, count = () => 3, warn = never) => entriesBehind({ kind, checked, count, warn });

  it("counts the relevant pull requests since the marker on every run that keeps an edit set: one that checked every entry may carry it", () => {
    for (const kind of ["reproduce", "incremental", "entries", "full"]) expect(counted(kind, marker)).toBe("3");
    expect(counted("reproduce", marker, () => 0)).toBe("0");
  });

  it("is empty, counting nothing, with no usable marker or on a run that keeps no edit set", () => {
    expect(counted("incremental", null, never)).toBe("");
    for (const kind of ["needs-full", "foreign", "skip"]) expect(counted(kind, marker, never)).toBe("");
  });

  it("is empty when the count fails, with a warning, so a failed read never stops the run: the push step then names no count", () => {
    const warnings = [];
    expect(counted("incremental", marker, () => never(), (message) => warnings.push(message))).toBe("");
    expect(warnings).toEqual(["release prep: could not count the pull requests merged since the last check of every entry (counted), so the status comment names no count"]);
  });
});

describe("previousRefusals", () => {
  // The work tree: `docs` and `docs/sub` directories, `docs/a.md` a file, `docs/lnk` and `docs/link.md` links,
  // `docs/dir.md` a directory.
  const tree = { docs: "dir", "docs/sub": "dir", "docs/a.md": "file", "docs/lnk": "link", "docs/link.md": "link", "docs/dir.md": "dir" };
  const lstat = (path) => (tree[path] === undefined ? null : { isSymbolicLink: () => tree[path] === "link", isDirectory: () => tree[path] === "dir", isFile: () => tree[path] === "file" });
  const kept = [{ path: "docs/a.md", old: "x", new: "y" }, { lead: "L" }, { path: "docs/sub/new.md", create: "x" }, { path: "docs/new/b.md", create: "y" }];

  it("keeps the edits the work tree can take, in order, an edit of no known shape included (it is stale)", () => {
    const shapeless = { path: 3 };
    expect(previousRefusals([...kept, shapeless], lstat)).toEqual({ kept: [...kept, shapeless], refused: [] });
    expect(previousRefusals([], lstat)).toEqual({ kept: [], refused: [] });
  });

  it("drops, rather than stopping on, a path release prep does not edit, a link on the way, an ancestor that is no directory, and a path that is no regular file", () => {
    const dropped = [
      { path: "src/a.ts", old: "x", new: "y" },
      { path: "docs/lnk/a.md", create: "x" },
      { path: "docs/link.md", delete: true },
      { path: "docs/a.md/b.md", create: "x" },
      { path: "docs/dir.md", old: "x", new: "y" },
    ];
    const { kept: left, refused } = previousRefusals([kept[0], ...dropped, ...kept.slice(1)], lstat);
    expect(left).toEqual(kept);
    expect(refused.map(({ path }) => path)).toEqual(["src/a.ts", "docs/lnk/a.md", "docs/link.md", "docs/a.md/b.md", "docs/dir.md"]);
    expect(refused[0].reason).toMatch(/not a path release prep edits/u);
    expect(refused[1].reason).toMatch(/symbolic link `docs\/lnk`/u);
    expect(refused[2].reason).toMatch(/symbolic link `docs\/link.md`/u);
    expect(refused[3].reason).toMatch(/under `docs\/a.md`, which is not a directory/u);
    expect(refused[4].reason).toMatch(/not a regular file/u);
  });
});

describe("npmViewResult", () => {
  const name = "@neralabs/php";
  // As npm 11 prints a package the registry does not have, under --json: the error on both streams.
  const missing = {
    stdout: '{\n  "error": {\n    "code": "E404",\n    "summary": "Not Found - GET https://registry.npmjs.org/@neralabs%2fphp - Not found"\n  }\n}\n',
    stderr: "npm error code E404\nnpm error 404 Not Found - GET https://registry.npmjs.org/@neralabs%2fphp - Not found\n",
  };

  it("is npm's view as it printed it", () => {
    expect(npmViewResult(name, { failed: false, stdout: '{ "dist-tags": { "latest": "0.2.0" } }', stderr: "" })).toEqual({ "dist-tags": { "latest": "0.2.0" } });
  });

  it("is none only when npm says the package is not in the registry: an E404, on either stream", () => {
    expect(npmViewResult(name, { failed: true, ...missing })).toBeNull();
    expect(npmViewResult(name, { failed: true, stdout: "", stderr: missing.stderr })).toBeNull();
    expect(npmViewResult(name, { failed: true, stdout: missing.stdout, stderr: "" })).toBeNull();
    expect(npmViewResult(name, { failed: true, stdout: "", stderr: "npm ERR! code E404\nnpm ERR! 404 '@neralabs/php' is not in this registry.\n" })).toBeNull();
    expect(npmViewResult(name, { failed: true, stdout: "", stderr: "npm ERR! 404 '@neralabs/php' is not in the npm registry.\n" })).toBeNull();
  });

  it("throws, naming the package, on any other failure, so the plan step stops and the next run tries again", () => {
    const failures = [
      { stdout: '{ "error": { "code": "E503", "summary": "Service Unavailable" } }', stderr: "npm error code E503\nnpm error 503 Service Unavailable - GET https://registry.npmjs.org/@neralabs%2fphp\n" },
      { stdout: "", stderr: "npm error code ETIMEDOUT\nnpm error network request to https://registry.npmjs.org/@neralabs%2fphp failed\n" },
      { stdout: "", stderr: "" },
      { stdout: "", stderr: "npm error code E500\nnpm error 500 Internal Server Error - the body said E4040\n" },
    ];
    for (const failure of failures) expect(() => npmViewResult(name, { failed: true, ...failure })).toThrow(/npm view @neralabs\/php failed/u);
  });

  it("throws, naming the package, when npm succeeded but printed no JSON", () => {
    for (const stdout of ["", "{", "<html>"]) expect(() => npmViewResult(name, { failed: false, stdout, stderr: "" })).toThrow(/npm view @neralabs\/php printed no JSON/u);
  });
});

describe("linkOnTheWay", () => {
  const lstat = (links) => (path) => ({ isSymbolicLink: () => links.includes(path) });
  it("names the first leading path, the path itself included, that is a symbolic link", () => {
    expect(linkOnTheWay("docs/a/b.md", lstat(["docs/a"]))).toBe("docs/a");
    expect(linkOnTheWay("docs/a/b.md", lstat(["docs", "docs/a"]))).toBe("docs");
    expect(linkOnTheWay("docs/a/b.md", lstat(["docs/a/b.md"]))).toBe("docs/a/b.md");
  });
  it("is none when no leading path is a link, or none exists", () => {
    expect(linkOnTheWay("docs/a/b.md", lstat([]))).toBeUndefined();
    expect(linkOnTheWay("docs/new/b.md", () => null)).toBeUndefined();
  });
});

describe("recordedWatermark", () => {
  const [previous, watermark, off] = ["a", "b", "c"].map((digit) => digit.repeat(40));
  // `previous` is on the way to `watermark`; `off` is on no one's way.
  const isAncestor = (a, b) => a === b || (a === previous && b === watermark);
  const recorded = (prsComplete, recordedBefore = previous) => recordedWatermark({ watermark, previous: recordedBefore, prsComplete, isAncestor });

  it("records the watermark the run checked through when every pull request was checked, on a run that checks none, or in a local run", () => {
    for (const prsComplete of ["true", "", undefined]) expect(recorded(prsComplete)).toEqual({ watermark, notes: [] });
    expect(recorded("true", null)).toEqual({ watermark, notes: [] });
  });

  it("keeps the watermark the status comment records when a pull request was not fully checked, saying so for this run only", () => {
    expect(recorded("false")).toEqual({ watermark: previous, notes: ["- Some pull requests merged since aaaaaaaaaa were not fully checked; the next run checks them again."] });
    expect(recordedWatermark({ watermark, previous: watermark, prsComplete: "false", isAncestor })).toEqual({ watermark, notes: ["- Some pull requests merged since bbbbbbbbbb were not fully checked; the next run checks them again."] });
  });

  it("records nothing when a pull request was not fully checked and the status comment records no watermark on the way to this one: a consistent run never says so, as it then checks no pull request", () => {
    expect(recorded("false", null)).toEqual({ none: "the agent job says a pull request was not fully checked, but the status comment records no watermark on the way to this one to keep" });
    expect(recorded("false", off).none).toMatch(/no watermark on the way/u);
  });
});

describe("across a merge of the Release pull request", () => {
  // Release pull request A (#1099) merged with its agent's edits; B (#1180) opened after, its Release commit built on
  // the main that holds them. The newest kept edit set is A's last, whose digest A's status comment names.
  const [wA, wB] = ["a", "b"].map((digit) => digit.repeat(40));
  const releaseA = "# Changelog\n\n## 0.2.3 (2026-12-01)\n\n### Added\n\n- alpha\n- beta\n\n## 0.2.2 (2026-11-25)\n\nOld.\n\n- x\n";
  const agentA = "# Changelog\n\n## 0.2.3 (2026-12-01)\n\nLead for 0.2.3.\n\n### Added\n\n- alpha\n- gamma added by agent\n- beta\n\n## 0.2.2 (2026-11-25)\n\nOld.\n\n- x\n";
  const [doc, docA] = ["# Doc\n\nIntro.\n\nSection one.\n", "# Doc\n\nIntro.\n\nNew paragraph the agent added.\n\nSection one.\n"];
  const editsA = deriveEdits(reader({ "CHANGELOG.md": releaseA, "docs/a.md": doc }), reader({ "CHANGELOG.md": agentA, "docs/a.md": docA }), ["CHANGELOG.md", "docs/a.md"]);
  const statusA = statusText("## Checklist status\n\n- A's\n");
  const checked = "c".repeat(40);
  /** The status comment Reviewer's push job writes: the header, the text, the state as markers (none for ""), then the digest. */
  const reviewerComment = (text, state, digest = null) =>
    [STATUS_HEADER, text, ...Object.entries(state).filter(([, value]) => value !== "").map(([name, value]) => `<!-- release-prep-${name}: ${value} -->`), ...(digest === null ? [] : [`<!-- release-prep-digest: ${digest} -->`])].join("\n");
  const stateA = { through: wA, stable: "0.2.1", "entries-checked": checked, pr: "1099" };
  const commentA = reviewerComment(statusA, stateA, runDigest({ edits: editsA, status: statusA }));
  const treeB = { "CHANGELOG.md": agentA.replace("## 0.2.3", "## 0.2.4 (2026-12-05)\n\n### Fixed\n\n- delta\n\n## 0.2.3"), "docs/a.md": docA };
  const startB = (body, bodyPull) => runStart({ body, bodyPull, openPull: 1180, edits: JSON.stringify(editsA), status: statusA, full: false });

  it("starts B's first run from an empty edit set, so A's edits already on main are not made again, keeping the watermark, the stable mark and the entries check", () => {
    expect(startB(commentA, 1099)).toEqual({ previous: [], status: null, fresh: true });
    const { files, stale } = applyEdits(reader(treeB), []);
    expect([files.size, stale]).toEqual([0, []]);
    const plan = planRun({ commits: { kind: "release", head: "1".repeat(40), release: "2".repeat(40), watermark: wB }, since: readWatermark(commentA), lastStable: readStableMark(commentA), stable: "0.2.1", full: false, previous: [], previousDigest: "", merged: [], stale, fresh: true });
    // B's section has no lead, so the model runs and the lead agent writes one.
    expect(plan).toMatchObject({ kind: "incremental", reason: "", since: wA, stableMoved: false, stale: [] });
    expect(changelogLead(firstChangelogSection(treeB["CHANGELOG.md"]).body)).toBe("");
    expect(entriesChecked({ kind: "incremental", watermark: wB, agentWatermark: wB, previous: commentA, stable: "0.2.1", isAncestor: () => true, complete: false })).toBe(checked);
  });

  it("keeps that fresh start through a foreign or needs-full run on B, whose new comment carries A's markers under A's number", () => {
    const legacyA = withStableMark(withWatermark(`${STATUS_HEADER}\n${statusA}`, wA), "0.2.1");
    for (const [kind, reason, body] of [["foreign", "", commentA], ["needs-full", "no-previous", commentA], ["foreign", "", legacyA]]) {
      const { run, note, state } = taskPlan({ kind, reason, previousBody: body, bodyPull: 1099 });
      expect([run, state.pr, state.through]).toEqual(["none", "1099", wA]);
      // B has no comment of its own yet, so Reviewer's new one holds no digest.
      expect(startB(reviewerComment(note, state), 1180)).toEqual({ previous: [], status: null, fresh: true });
    }
  });

  it("starts B's later runs from B's own kept set", () => {
    const editsB = [{ lead: "0.2.4 fixes delta.", was: "" }];
    const statusB = statusText("## Checklist status\n\n- B's\n");
    const commentB = reviewerComment(statusB, { through: wB, stable: "0.2.1", "entries-checked": "", pr: "1180" }, runDigest({ edits: editsB, status: statusB }));
    expect(runStart({ body: commentB, bodyPull: 1180, openPull: 1180, edits: JSON.stringify(editsB), status: statusB, full: false })).toEqual({ previous: editsB, status: statusB, fresh: false });
    expect(applyEdits(reader(treeB), editsB).files.get("CHANGELOG.md")).toContain("## 0.2.4 (2026-12-05)\n\n0.2.4 fixes delta.\n\n### Fixed");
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
const EDITED_BULLETS = [`${REAL_BULLETS[0]} Reworded.`, `${REAL_BULLETS[6]} Edited.`];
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

  it("sets the lead of CHANGELOG.md's first section whatever its heading says, while that lead is still the one it was made against", () => {
    const text = "# Changelog\n\n## 0.2.3 (2026-12-01)\n\nOld lead.\n\n### Added\n\n- x\n\n## 0.2.2 (2026-11-25)\n\nOlder lead.\n";
    const changed = applyEdits(reader({ "CHANGELOG.md": text }), [{ lead: "New lead.\n\nSecond paragraph.", was: "Old lead." }]).files.get("CHANGELOG.md");
    expect(changed).toBe(text.replace("Old lead.", "New lead.\n\nSecond paragraph."));
    expect(changelogLead(firstChangelogSection(changed).body)).toBe("New lead.\n\nSecond paragraph.");
  });

  it("finds a stored lead stale when a maintainer wrote another lead on main since, rather than overwriting it", () => {
    const text = "# Changelog\n\n## 0.2.4 (2026-12-05)\n\nA lead a maintainer wrote under Unreleased on main.\n\n### Fixed\n\n- delta\n";
    const edit = { lead: "The agent's earlier lead.", was: "" };
    expect(applyEdits(reader({ "CHANGELOG.md": text }), [edit])).toEqual({ files: new Map(), applied: [], stale: [edit] });
  });

  it("finds an older set's lead, with no `was`, stale, so the lead agent decides it once", () => {
    const text = "# Changelog\n\n## 0.2.4 (2026-12-05)\n\n### Fixed\n\n- delta\n";
    for (const edit of [{ lead: "L" }, { lead: "L", was: null }]) expect(applyEdits(reader({ "CHANGELOG.md": text }), [edit]).stale).toEqual([edit]);
  });

  it("adds a lead to a section that opens with its entries, and an empty lead removes it", () => {
    const bare = "## 0.2.3 (2026-12-01)\n\n### Added\n\n- x\n";
    const led = "## 0.2.3 (2026-12-01)\n\nThe lead.\n\n### Added\n\n- x\n";
    expect(applyEdits(reader({ "CHANGELOG.md": bare }), [{ lead: "The lead.", was: "" }]).files.get("CHANGELOG.md")).toBe(led);
    expect(applyEdits(reader({ "CHANGELOG.md": led }), [{ lead: "", was: "The lead." }]).files.get("CHANGELOG.md")).toBe(bare);
    expect(applyEdits(reader({ "CHANGELOG.md": "## 0.2.3 (2026-12-01)\n- x\n" }), [{ lead: "L", was: "" }]).files.get("CHANGELOG.md")).toBe("## 0.2.3 (2026-12-01)\n\nL\n\n- x\n");
  });

  it("sets the lead of a section with no entries, leaving the next section alone", () => {
    expect(applyEdits(reader({ "CHANGELOG.md": "## Unreleased\n" }), [{ lead: "L", was: "" }]).files.get("CHANGELOG.md")).toBe("## Unreleased\n\nL\n");
    const text = "## 0.2.3 (2026-12-01)\n\nOld.\n\n## 0.2.2 (2026-11-25)\n\nKept.\n\n- y\n";
    expect(applyEdits(reader({ "CHANGELOG.md": text }), [{ lead: "New.", was: "Old." }]).files.get("CHANGELOG.md")).toBe(text.replace("Old.", "New."));
  });

  it("finds a lead stale with no CHANGELOG.md or no section in it", () => {
    expect(applyEdits(reader({}), [{ lead: "L", was: "" }]).stale).toEqual([{ lead: "L", was: "" }]);
    expect(applyEdits(reader({ "CHANGELOG.md": "# Changelog\n" }), [{ lead: "L", was: "" }]).stale).toEqual([{ lead: "L", was: "" }]);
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
      { lead: REAL_LEAD, was: "" },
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
    expect(roundTrip({ "CHANGELOG.md": led }, { "CHANGELOG.md": before })[0]).toEqual({ lead: "", was: REAL_LEAD });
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

describe("runDigest", () => {
  const one = { path: "a.md", old: "x", new: "y" };
  const two = { lead: "L" };
  it("is the same whatever order an edit's keys are in, and changes with the edits' order", () => {
    expect(runDigest({ edits: [one, two], status: "s" })).toMatch(/^[0-9a-f]{64}$/u);
    expect(runDigest({ edits: [{ new: "y", old: "x", path: "a.md" }, two], status: "s" })).toBe(runDigest({ edits: [one, two], status: "s" }));
    expect(runDigest({ edits: [two, one], status: "s" })).not.toBe(runDigest({ edits: [one, two], status: "s" }));
  });
  it("changes with the status, byte for byte, so a status edited between runs is never reused", () => {
    expect(runDigest({ edits: [one], status: "s\n" })).not.toBe(runDigest({ edits: [one], status: "s" }));
  });
});

describe("applySet", () => {
  const tree = { "CHANGELOG.md": "# Changelog\n\n## 0.2.3 (2026-12-01)\n\n### Fixed\n\n- one\n- two\n", "docs/a.md": "alpha\n", "package.json": '{"name":"p","version":"1.0.0","keywords":[]}\n', "docs/link.md": "x" };
  const types = { docs: "tree", "docs/a.md": "blob", "docs/link.md": "link", "CHANGELOG.md": "blob", "package.json": "blob" };
  const applied = (edits) => applySet({ text: JSON.stringify({ edits }), read: (path) => tree[path] ?? null, typeAt: (path) => types[path] ?? null });
  const nothing = { files: new Map(), applied: 0, undo: [] };

  it("applies a lead, replacements, a new file and a deletion together", () => {
    const edits = [{ lead: "0.2.3 fixes two things." }, { path: "CHANGELOG.md", old: "- one", new: "- One, retold" }, { path: "docs/new.md", create: "made\n" }, { path: "docs/a.md", delete: true }];
    const { files, undo, ...result } = applied(edits);
    expect(result).toEqual({ applied: 4, stale: [], refused: [] });
    expect(undo).not.toEqual([]);
    expect(files.get("CHANGELOG.md")).toBe("# Changelog\n\n## 0.2.3 (2026-12-01)\n\n0.2.3 fixes two things.\n\n### Fixed\n\n- One, retold\n- two\n");
    expect([files.get("docs/new.md"), files.get("docs/a.md")]).toEqual(["made\n", null]);
  });

  it("sets the lead the lead agent writes, with no `was`, over the lead the work tree holds now; one made against another lead is stale", () => {
    const led = { ...tree, "CHANGELOG.md": tree["CHANGELOG.md"].replace("### Fixed", "The run's lead.\n\n### Fixed") };
    const read = (path) => led[path] ?? null;
    const set = (edits) => applySet({ text: JSON.stringify({ edits }), read, typeAt: (path) => types[path] ?? null });
    expect(set([{ lead: "A new lead." }]).files.get("CHANGELOG.md")).toBe(led["CHANGELOG.md"].replace("The run's lead.", "A new lead."));
    const other = { lead: "A new lead.", was: "Another lead." };
    expect(set([other])).toEqual({ ...nothing, stale: [other], refused: [] });
  });

  it("writes nothing when one edit is stale, and names it", () => {
    const stale = { path: "CHANGELOG.md", old: "- three", new: "- Three" };
    expect(applied([{ path: "CHANGELOG.md", old: "- one", new: "- One" }, stale])).toEqual({ ...nothing, stale: [stale], refused: [] });
    expect(applied([{ path: "CHANGELOG.md", old: "- ", new: "* " }]).stale).toHaveLength(1);
  });

  it("writes nothing when one edit's path is not one release prep edits, or not a regular file", () => {
    const result = applied([{ path: "docs/a.md", old: "alpha", new: "beta" }, { path: "src/x.ts", create: "x" }, { path: "docs/link.md", old: "x", new: "y" }]);
    expect(result).toMatchObject({ ...nothing, stale: [] });
    expect(result.refused).toEqual([
      { path: "src/x.ts", reason: '`src/x.ts` is not a path release prep edits (docs/release.md, "Release pull request")' },
      { path: "docs/link.md", reason: "`docs/link.md` is a link in the Release commit, not a file" },
    ]);
  });

  it("writes nothing when the set writes one path as a file and another under it", () => {
    const result = applied([{ path: "docs/new.md", create: "x" }, { path: "docs/new.md/b.md", create: "y" }]);
    expect(result).toMatchObject({ ...nothing, stale: [] });
    expect(result.refused.map(({ path }) => path)).toEqual(["docs/new.md", "docs/new.md/b.md"]);
  });

  it("allows a package.json's keywords and refuses any other key, and a new package.json", () => {
    expect(applied([{ path: "package.json", old: '"keywords":[]', new: '"keywords":["x"]' }]).files.get("package.json")).toContain('["x"]');
    expect(applied([{ path: "package.json", old: '"1.0.0"', new: '"1.0.1"' }])).toMatchObject({ ...nothing, refused: [{ path: "package.json", reason: expect.stringMatching(/`version`/u) }] });
    expect(applied([{ path: "packs/x/package.json", create: "{}" }]).refused[0].reason).toMatch(/is new/u);
  });

  it("writes nothing from a file that is not an edit set, or that holds an edit of no known shape", () => {
    for (const text of ["", "{", "[]", JSON.stringify([{ lead: "x" }]), JSON.stringify({ edits: {} })]) {
      expect(applySet({ text, read: () => null, typeAt: () => null })).toEqual({ ...nothing, stale: [], refused: [{ reason: 'the file is not a JSON object `{ "edits": [...] }`' }] });
    }
    const result = applied([{ lead: "x" }, { path: "docs/a.md", old: "", new: "y" }, { path: "docs/a.md" }]);
    expect(result).toMatchObject({ ...nothing, stale: [] });
    expect(result.refused.map(({ edit }) => edit)).toEqual([2, 3]);
  });

  it("refuses a new entry file in .changelog/ or .changeset/, which the next release would publish again", () => {
    const result = applied([{ path: "CHANGELOG.md", old: "- one", new: "- One" }, { path: ".changelog/fixed-x.md", create: "Fixed x." }, { path: ".changeset/fixed-y.md", create: "y" }]);
    expect(result).toMatchObject({ ...nothing, stale: [] });
    expect(result.refused.map(({ path }) => path)).toEqual([".changelog/fixed-x.md", ".changeset/fixed-y.md"]);
  });

  it("applies an empty set as nothing to do", () => expect(applied([])).toEqual({ ...nothing, stale: [], refused: [] }));

  it("gives the set that turns the files back, which still applies after another set changed the same file elsewhere", () => {
    const first = applied([{ lead: "The lead." }, { path: "CHANGELOG.md", old: "- one", new: "- One, retold" }, { path: "docs/new.md", create: "made\n" }, { path: "docs/a.md", delete: true }]);
    const later = applyEdits((path) => first.files.get(path) ?? tree[path] ?? null, [{ path: "CHANGELOG.md", old: "- two", new: "- Two, retold" }]).files;
    const now = (path) => (later.has(path) ? later.get(path) : first.files.has(path) ? first.files.get(path) : (tree[path] ?? null));
    const undone = applySet({ text: JSON.stringify({ edits: first.undo }), read: now, typeAt: (path) => (now(path) === null ? (types[path] ?? null) : "blob") });
    expect([undone.stale, undone.refused]).toEqual([[], []]);
    expect(undone.files.get("CHANGELOG.md")).toBe(tree["CHANGELOG.md"].replace("- two", "- Two, retold"));
    expect([undone.files.get("docs/new.md"), undone.files.get("docs/a.md")]).toEqual([null, "alpha\n"]);
  });
});

describe("a promotion and the stored edits", () => {
  // The Release pull request for 0.2.5 rolls in the release candidates 0.2.4, 0.2.3 and 0.2.2 while npm's `latest` is
  // 0.2.1: their sections hold entries since the stable release, which release prep may edit. Promoting 0.2.4 makes
  // them the stable release's published notes.
  const released = [
    "# Changelog\n\nIntro.\n",
    "## 0.2.5 (2026-12-08)\n\n0.2.5 lead.\n\n### Fixed\n\n- Five.\n",
    "## 0.2.4 (2026-12-04)\n\n### Fixed\n\n- Four, long.\n",
    "## 0.2.3 (2026-12-02)\n\n### Fixed\n\n- Three, long.\n",
    "## 0.2.2 (2026-11-25)\n\n### Fixed\n\n- Two, long.\n",
    "## 0.2.1 (2026-11-24)\n\n- One.\n",
  ].join("\n");
  const edited = released.replace("- Five.\n", "- Five.\n- Six.\n").replace("Four, long", "Four").replace("Three, long", "Three").replace("Two, long", "Two");
  const read = reader({ "CHANGELOG.md": released, "docs/a.md": "a\n" });
  // As a run stores them: derived from its work tree, with a lead and an edit of another file.
  const stored = [...deriveEdits(read, reader({ "CHANGELOG.md": edited }), ["CHANGELOG.md"]), { lead: "New lead.", was: "0.2.5 lead." }, { path: "docs/a.md", old: "a\n", new: "b\n" }];
  const [six, four, three, two, lead, docs] = stored;

  it("keeps every stored edit while the stable release is the one the status comment's stable mark records", () => {
    expect(previousOnStable(read, stored, { lastSeen: "0.2.1", stable: "0.2.1" })).toEqual({ kept: stored, dropped: [] });
  });

  it("drops the edits to the new stable release's section and older ones, keeps the open release's, the lead and other files", () => {
    expect([six, four, three, two].map(({ old }) => old)).toEqual(["- Five.\n", "- Four, long.\n", "- Three, long.\n", "- Two, long.\n"]);
    const { kept, dropped } = previousOnStable(read, stored, { lastSeen: "0.2.1", stable: "0.2.4" });
    expect(kept).toEqual([six, lead, docs]);
    expect(dropped).toEqual([{ edit: four, versions: ["0.2.4"] }, { edit: three, versions: ["0.2.3"] }, { edit: two, versions: ["0.2.2"] }]);
    expect(applyEdits(read, kept).files.get("CHANGELOG.md")).toBe(released.replace("- Five.\n", "- Five.\n- Six.\n").replace("0.2.5 lead.", "New lead."));
  });

  it("keeps the edits to a release candidate still above the new stable release", () => {
    const { kept, dropped } = previousOnStable(read, stored, { lastSeen: "0.2.1", stable: "0.2.2" });
    expect(kept).toEqual([six, four, three, lead, docs]);
    expect(dropped).toEqual([{ edit: two, versions: ["0.2.2"] }]);
  });

  it("drops them too when the status comment records no stable release, and does nothing to a set with none", () => {
    expect(previousOnStable(read, stored, { lastSeen: null, stable: "0.2.4" }).dropped.map(({ versions }) => versions)).toEqual([["0.2.4"], ["0.2.3"], ["0.2.2"]]);
    expect(previousOnStable(read, [], { lastSeen: "0.2.1", stable: "0.2.4" })).toEqual({ kept: [], dropped: [] });
  });

  it("places an edit by the text it changes, not its context: a bullet added at the end of a section above a published one's heading is kept", () => {
    const appended = { path: "CHANGELOG.md", old: "\n## 0.2.4 (2026-12-04)\n", new: "- Seven.\n\n## 0.2.4 (2026-12-04)\n" };
    const reworded = { path: "CHANGELOG.md", old: "- Five.\n\n## 0.2.4 (2026-12-04)\n", new: "- Five!\n\n## 0.2.4 (2026-12-04)\n" };
    const below = { path: "CHANGELOG.md", old: "- Four, long.\n\n## 0.2.3", new: "- Four, long.\n- Eight.\n\n## 0.2.3" };
    const across = { path: "CHANGELOG.md", old: "- Five.\n\n## 0.2.4 (2026-12-04)\n\n### Fixed", new: "- Five.\n\n### Fixed" };
    // A new `### ` block anchored on the next section's heading, as deriveEdits writes it: it shares that heading's `##`.
    const block = { path: "CHANGELOG.md", old: "## 0.2.4 (2026-12-04)\n", new: "### Security\n\n- x\n\n## 0.2.4 (2026-12-04)\n" };
    const alone = (edit) => publishedEdits(read, [edit], "0.2.4");
    for (const edit of [appended, reworded, block]) expect(alone(edit)).toEqual({ kept: [edit], dropped: [] });
    for (const edit of [below, across]) expect(alone(edit)).toEqual({ kept: [], dropped: [{ edit, versions: ["0.2.4"] }] });
    // Removing a heading changes both sections it divides: each one published is named.
    const merged = { path: "CHANGELOG.md", old: "- Four, long.\n\n## 0.2.3 (2026-12-02)\n\n### Fixed\n\n", new: "" };
    expect(publishedEdits(read, [merged], "0.2.4").dropped).toEqual([{ edit: merged, versions: ["0.2.4", "0.2.3"] }]);
  });

  it("finds each edit where the kept edits before it leave its text, and keeps one whose text is nowhere, to go stale", () => {
    const moved = { path: "CHANGELOG.md", old: "- Three, long.\n", new: "- Three, long.\n\n## 0.2.6 (2026-12-09)\n\n- Six.\n" };
    const after = { path: "CHANGELOG.md", old: "- Six.\n", new: "- Six!\n" };
    const absent = { path: "CHANGELOG.md", old: "- Nowhere.\n", new: "- Somewhere.\n" };
    // 0.2.3's section is published at 0.2.3, so `moved` is dropped and `after` finds no `- Six.` to place.
    expect(publishedEdits(read, [moved, after, absent], "0.2.3")).toEqual({ kept: [after, absent], dropped: [{ edit: moved, versions: ["0.2.3"] }] });
    // At 0.2.2 `moved` is kept, and the `- Six.` it adds sits in the new 0.2.6 section, which nothing published.
    expect(publishedEdits(read, [moved, after], "0.2.2")).toEqual({ kept: [moved, after], dropped: [] });
  });

  it("names the dropped edits in the export step's notes, newest version first, and nothing when none was dropped", () => {
    const dropped = [{ path: "CHANGELOG.md", versions: ["0.2.3"] }, { path: "CHANGELOG.md", versions: ["0.2.2"] }, { path: "CHANGELOG.md", versions: ["0.2.3"] }];
    expect(droppedPublishedNotes(dropped, "0.2.4")).toEqual(["- 0.2.4 is now the stable release, so the 3 stored edits to the sections of 0.2.3 and 0.2.2 of `CHANGELOG.md` were dropped: those notes are published."]);
    expect(droppedPublishedNotes([{ path: "CHANGELOG.md", versions: ["0.2.4"] }], "0.2.4")).toEqual(["- 0.2.4 is now the stable release, so the stored edit to 0.2.4's section of `CHANGELOG.md` was dropped: those notes are published."]);
    expect(droppedPublishedNotes([], "0.2.4")).toEqual([]);
    expect(droppedPublishedNotes(undefined, "0.2.4")).toEqual([]);
    expect(droppedPublishedNotes([{ path: "CHANGELOG.md", versions: ["<b>"] }], "0.2.4")).toEqual(["- 0.2.4 is now the stable release, so the stored edit to published sections of `CHANGELOG.md` was dropped: those notes are published."]);
  });
});

describe("a stored edit that repeats a heading", () => {
  // The full pass found no `### Changed` in 0.2.5's section and added one with its bullet; the Release commit rebuilt
  // since has a `### Changed` of its own, and the stored edit still applies.
  const rebuilt = "# Changelog\n\n## 0.2.5 (2026-12-08)\n\n### Changed\n\n- Theirs.\n\n### Fixed\n\n- Fix.\n";
  const stored = { path: "CHANGELOG.md", old: "## 0.2.5 (2026-12-08)\n\n", new: "## 0.2.5 (2026-12-08)\n\n### Changed\n\n- Ours.\n\n" };

  it("is stale in the plan step, so the model redoes it, and the rest of the set still applies", () => {
    const other = { path: "CHANGELOG.md", old: "- Fix.\n", new: "- Fixed.\n" };
    const { files, applied, stale } = applyEdits(reader({ "CHANGELOG.md": rebuilt }), [stored, other], addsRepeatedHeading);
    expect(stale).toEqual([stored]);
    expect(applied).toEqual([other]);
    expect(files.get("CHANGELOG.md")).toBe(rebuilt.replace("- Fix.", "- Fixed."));
    // Without the check the edit applies, and the section holds `### Changed` twice.
    expect(applyEdits(reader({ "CHANGELOG.md": rebuilt }), [stored]).stale).toEqual([]);
  });

  it("applies while the section has no such heading, and leaves alone a heading the Release commit already repeats and other files", () => {
    const bare = "# Changelog\n\n## 0.2.5 (2026-12-08)\n\n### Fixed\n\n- Fix.\n";
    expect(applyEdits(reader({ "CHANGELOG.md": bare }), [stored], addsRepeatedHeading).stale).toEqual([]);
    const twice = `${rebuilt}\n### Changed\n\n- Again.\n`;
    expect(addsRepeatedHeading("CHANGELOG.md", twice, twice.replace("- Again.", "- Once more."))).toBe(false);
    expect(addsRepeatedHeading("CHANGELOG.md", twice, `${twice}\n### Changed\n`)).toBe(true);
    expect(addsRepeatedHeading("packs/php/CHANGELOG.md", "## 0.3.0\n\n### Fixed\n", "## 0.3.0\n\n### Fixed\n\n### Fixed\n")).toBe(true);
    expect(addsRepeatedHeading("docs/a.md", "## A\n\n### B\n", "## A\n\n### B\n\n### B\n")).toBe(false);
    expect(addsRepeatedHeading("CHANGELOG.md", rebuilt, null)).toBe(false);
  });
});
