// What the release-prep model step reads and may run (docs/release.md, "Release pull request"): the context the plan
// step precomputes for it, the notes check it runs on its edits, the path rule apply.mjs keeps, and the guard every
// tool call of the session passes first.

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { parse } from "yaml";
import { removeFolderSync } from "../support/platform/remove-folder.ts";
import { outsideRunFolder } from "../../scripts/release/prep/apply.mjs";
import { applyEdits } from "../../scripts/release/prep/edits.mjs";
import { entriesComplete, exportFolders, exportInputs, listedEntries, modelFileText, overlapBullets, prsComplete, readExportPlan, staleLines, withDroppedPrevious } from "../../scripts/release/prep/export.mjs";
import { capped, changelogBullets, commitList, copyGroups, entriesTotal, entryHistory, entryList, firstParentCommits, noteKey, overlapContext, prContext, shippingLines, unreleasedLines } from "../../scripts/release/prep/context.mjs";
import { readChangelogEntries, releaseChangelog } from "../../scripts/release/core.mjs";
import { releasedPackChangelog } from "../../scripts/release/pack-changelog.mjs";
import { repeatedHeadings } from "../../scripts/release/release-notes.mjs";
import { changesetNotes, readChangesets } from "../../scripts/release/packs.mjs";
import { copiesRefusals, LEAD_WORDS, leadWords, notesCheck, notesRefusals, publishedChanged } from "../../scripts/release/prep/notes-check.mjs";

const LOG = ["@aaaaaaaaaa\tAdd a flag (#12)", "src/cli/a.ts", "docs/a.md", "", "@bbbbbbbbbb\tRelease (#11)", "package.json", "", "@cccccccccc\tTidy the tests (#10)", "test/a.test.ts", "", "@dddddddddd\tBump pack data", "packs/php/x.json", ""].join("\n");

describe("firstParentCommits", () => {
  it("reads each commit's sha, subject and files from `git log --first-parent --name-only --format=@%h%x09%s`", () => {
    expect(firstParentCommits(LOG)[0]).toEqual({ sha: "aaaaaaaaaa", subject: "Add a flag (#12)", files: ["src/cli/a.ts", "docs/a.md"] });
    expect(firstParentCommits(LOG)).toHaveLength(4);
    expect(firstParentCommits("")).toEqual([]);
  });
});

describe("shippingLines", () => {
  it("lists each merged pull request with what it ships, leaving out the Release pull requests and commits without one", () => {
    expect(shippingLines(firstParentCommits(LOG))).toEqual(["- #12 aaaaaaaaaa Add a flag: src/cli/a.ts", "- #10 cccccccccc Tidy the tests: ships nothing"]);
  });
  it("names at most five core paths and counts the rest, and names each pack once", () => {
    const files = [...Array.from({ length: 7 }, (_, index) => `src/f${index}.ts`), "packs/php/a.json", "packs/php/b.json"];
    const [line] = shippingLines([{ sha: "eeeeeeeeee", subject: "Big (#9)", files }]);
    expect(line).toBe("- #9 eeeeeeeeee Big: src/f0.ts, src/f1.ts, src/f2.ts, src/f3.ts, src/f4.ts, 2 more core paths, pack php");
  });
});

describe("unreleasedLines", () => {
  it("lists only the pull requests no release tag has yet: a fix that shipped in a release candidate with the change that brought its bug is not owed an entry in the next release", () => {
    const commits = [
      { sha: "aaaaaaaaaa", subject: "Rules: a new flag (#1418)", files: ["src/cli/a.ts"], tag: "" },
      { sha: "db3c8b57ae", subject: "Sessions: a held ask whose client is gone leaves nothing behind in the daemon (#1276)", files: ["src/daemon/daemon.ts"], tag: "v0.2.3" },
      { sha: "018144abe3", subject: "Sessions: an idle OMP or Pi session asks the daemon nothing until it has a steer (#1235)", files: ["src/daemon/daemon.ts"], tag: "v0.2.3" },
    ];
    expect(unreleasedLines(commits)).toEqual(["- #1418 aaaaaaaaaa Rules: a new flag: src/cli/a.ts"]);
    expect(shippingLines(commits)).toHaveLength(3);
    expect(unreleasedLines(commits.slice(1))).toEqual([]);
  });
});

describe("commitList", () => {
  it("lists each commit with the first release that has it, whether it merged since the last run, and its files", () => {
    const text = commitList([{ sha: "aaaaaaaaaa", subject: "Add a flag (#12)", files: ["src/cli/a.ts"], tag: "v0.2.2", fresh: false }, { sha: "cccccccccc", subject: "Tidy (#10)", files: [], tag: "", fresh: true }]);
    expect(text).toContain("- aaaaaaaaaa Add a flag (#12). In v0.2.2. Files: src/cli/a.ts");
    expect(text).toContain("- cccccccccc Tidy (#10). In no release yet; merged since the last run. Files: none");
  });
  it("names at most 30 files of a commit and counts the rest", () => {
    const files = Array.from({ length: 32 }, (_, index) => `f${index}`);
    expect(commitList([{ sha: "a", subject: "s", files, tag: "", fresh: false }])).toContain("f29, and 2 more");
  });
});

describe("prContext", () => {
  it("keeps what an agent reads of a pull request: its title, body, files and merge commit", () => {
    const view = { number: 12, title: "T", body: "B", files: [{ path: "a.md", additions: 1, deletions: 0 }], mergeCommit: { oid: "f".repeat(40) }, extra: 1 };
    expect(prContext(view)).toEqual({ number: 12, title: "T", body: "B", files: ["a.md"], mergeCommit: "f".repeat(40) });
  });
});

describe("capped", () => {
  it("cuts text past the limit and says so", () => {
    expect(capped("abc", 5)).toBe("abc");
    expect(capped("abcdefgh", 3)).toBe("abc\n[cut: 5 more characters]\n");
  });
});

describe("noteKey", () => {
  it("keys a bullet or an entry by its first sentence, whitespace collapsed and case kept", () => {
    expect(noteKey("- Walks keep  git's\n  answer. Then more.")).toBe("Walks keep git's answer.");
    expect(noteKey("- `rerail check` reads e.g. `a.b`")).toBe("`rerail check` reads e.g.");
    expect(noteKey("- No full stop")).toBe("No full stop");
    expect(noteKey("- Walks.")).not.toBe(noteKey("- walks."));
  });
});

describe("changelogBullets", () => {
  const text = "# Changelog\n\nIntro.\n\n## 0.1.2 (unreleased)\n\nLead.\n\n- Under no heading.\n\n### Fixed\n\n- One.\n  Two.\n\n## 0.1.1\n\n- Older.\n\n## 0.1.0 (2026-01-01)\n\n- Stable.\n";
  it("reads each bullet of the sections above the `until` version, with its section and type heading", () => {
    expect(changelogBullets({ path: "CHANGELOG.md", pack: null, text, until: "0.1.1" })).toEqual([
      { path: "CHANGELOG.md", pack: null, section: "0.1.2 (unreleased)", type: null, text: "- Under no heading." },
      { path: "CHANGELOG.md", pack: null, section: "0.1.2 (unreleased)", type: "Fixed", text: "- One.\n  Two." },
    ]);
    expect(changelogBullets({ path: "CHANGELOG.md", pack: null, text, until: "0.1.0" }).map((bullet) => bullet.text)).toEqual(["- Under no heading.", "- One.\n  Two.", "- Older."]);
  });
  it("reads every section when there is no `until` version or the changelog has no section for it", () => {
    expect(changelogBullets({ path: "p", pack: "x", text, until: null })).toHaveLength(4);
    expect(changelogBullets({ path: "p", pack: "x", text, until: "9.9.9" })).toHaveLength(4);
  });
});

describe("entryHistory", () => {
  it("follows an entry file through edits and renames to its deletion, and leaves out the READMEs and other files", () => {
    const log = [
      "@a\tAdd (#1)", "A\t.changelog/fixed-x.md", "A\t.changelog/README.md", "A\t.changeset/config.json", "",
      "@b\tRetype (#2)", "R100\t.changelog/fixed-x.md\t.changelog/changed-x.md", "T\t.changeset/added-y.md", "",
      "@c\tRelease (#3)", "D\t.changelog/changed-x.md", "",
      "@d\tAgain (#4)", "A\t.changelog/changed-x.md", "R090\tdocs/z.md\t.changelog/added-z.md", "",
      // Retyped and reworded in one commit, too much for git to see a rename: an add and a delete of the same name.
      "@e\tRetype and reword (#5)", "A\t.changelog/fixed-z.md", "D\t.changelog/added-z.md", "A\t.changeset/fixed-z.md", "",
    ].join("\n");
    expect(entryHistory(log)).toEqual([
      { versions: [{ sha: "a", path: ".changelog/fixed-x.md" }, { sha: "b", path: ".changelog/changed-x.md" }] },
      // An edit of a file no commit in the log added counts as adding it.
      { versions: [{ sha: "b", path: ".changeset/added-y.md" }] },
      // Added again after a release deleted it: a new entry.
      { versions: [{ sha: "d", path: ".changelog/changed-x.md" }] },
      { versions: [{ sha: "d", path: ".changelog/added-z.md" }, { sha: "e", path: ".changelog/fixed-z.md" }] },
      // The same name in the other folder is another entry.
      { versions: [{ sha: "e", path: ".changeset/fixed-z.md" }] },
    ]);
  });
});

describe("overlapContext", () => {
  /** Runs git in `cwd`, with a fixed identity and no signing. */
  const git = (cwd, ...args) => execFileSync("git", ["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false", ...args], { cwd, encoding: "utf8", env: { ...process.env, GIT_AUTHOR_NAME: "a", GIT_AUTHOR_EMAIL: "a@example.com", GIT_COMMITTER_NAME: "a", GIT_COMMITTER_EMAIL: "a@example.com" } });
  /** Writes `files` (path to text, null: deleted) in `cwd` and commits them as `subject`. */
  function commit(cwd, subject, files) {
    for (const [path, content] of Object.entries(files)) {
      if (content === null) git(cwd, "rm", "--quiet", path);
      else {
        mkdirSync(dirname(join(cwd, path)), { recursive: true });
        writeFileSync(join(cwd, path), content);
      }
    }
    git(cwd, "add", "--all");
    git(cwd, "commit", "--quiet", "-m", subject);
    return git(cwd, "rev-parse", "HEAD").trim();
  }
  /** The pull requests `prs` (number to merge commit) as overlapContext takes them. */
  const pulls = (prs) => Object.entries(prs).map(([number, sha]) => ({ number: Number(number), sha }));
  /** A changelog the work tree holds as the Release commit wrote it. */
  const unedited = (changelog) => ({ ...changelog, edited: changelog.text });
  const changeset = (packs, summary) => `---\n${packs.map((name) => `"${name}": patch`).join("\n")}\n---\n\n${summary}\n`;

  /**
   * A repository whose history since v0.1.0 adds core entries and a changeset for two packs, renames and rewords an
   * entry, and touches shared code, and the changelogs its Release commit writes, with the real release formatting.
   */
  function history() {
    const dir = mkdtempSync(join(tmpdir(), "release-prep-overlap-"));
    git(dir, "init", "--quiet", "--initial-branch=main");
    const rc = "## 0.1.1-next.1 (2026-01-05)\n\n### Fixed\n\n- A release candidate's bullet nobody wrote a file for.\n\n";
    commit(dir, "Start", { "CHANGELOG.md": `# Changelog\n\n## 0.1.1 (unreleased)\n\nThe lead.\n\n- A bullet written by hand.\n\n${rc}## 0.1.0 (2026-01-01)\n\n### Fixed\n\n- Old.\n`, "src/a.ts": "a\n", "src/b.ts": "b\n", "package-lock.json": "{}\n", "packs/php/CHANGELOG.md": "# @neralabs/php\n\n## 0.1.0 (2026-01-01)\n\n- Old pack.\n", "packs/js/CHANGELOG.md": "# @neralabs/js\n\n## 0.1.0 (2026-01-01)\n\n- Old pack.\n" });
    git(dir, "tag", "v0.1.0");
    commit(dir, "Fix the walk (#2)", { ".changelog/fixed-walk.md": "Walks keep git's answer.\nBelow the top too.\n", "src/a.ts": "a2\n", "docs/walk.md": "Walks.\n", ".changelog/README.md": "Entries.\n", ".changeset/config.json": "{}\n", "CHANGELOG.md": `${readFileSync(join(dir, "CHANGELOG.md"), "utf8")}\n`, "packs/php/CHANGELOG.md": "# @neralabs/php\n\n## 0.1.0 (2026-01-01)\n\n- Old pack.\n\n" });
    commit(dir, "Add a rule (#3)", { ".changeset/added-rule.md": changeset(["@neralabs/php", "@neralabs/js"], "`php-rule` flags x."), ".changeset/changed-empty.md": changeset(["@neralabs/php"], ""), "src/b.ts": "b2\n" });
    commit(dir, "Retype the walk entry (#4)", { ".changelog/fixed-walk.md": null, ".changelog/changed-walk.md": "Walks keep git's answer.\nBelow the top too.\n" });
    commit(dir, "Reword the walk entry (#5)", { ".changelog/changed-walk.md": "Walks below a checkout's top keep git's answer. Even in a worktree.\n" });
    const six = commit(dir, "Add c (#6)", { ".changelog/added-c.md": "Rerail adds c.\n", "src/a.ts": "a3\n", "src/c.ts": "c\n" });
    const seven = commit(dir, "Add d (#7)", { ".changelog/added-d.md": "Rerail adds d.\n", "src/a.ts": "a4\n", "src/b.ts": "b3\n" });
    const eight = commit(dir, "Document the walk (#8)", { "docs/walk.md": "Walks, documented.\n", ".changelog/README.md": "Entries, one per file.\n", ".changeset/config.json": "{ }\n", "CHANGELOG.md": `${readFileSync(join(dir, "CHANGELOG.md"), "utf8")}\n`, "packs/php/CHANGELOG.md": "# @neralabs/php\n\n## 0.1.0 (2026-01-01)\n\n- Old pack. \n" });
    const watermark = git(dir, "rev-parse", "HEAD").trim();
    const core = readChangelogEntries(dir).map(({ type, entry }) => ({ type, entry }));
    const changesets = readChangesets(join(dir, ".changeset"));
    const generated = { lead: "The pack ships 2 rules.", entries: [{ type: "Changed", entry: "- `php-old` now starts on save (was on commit)." }] };
    const released = [
      { path: "CHANGELOG.md", pack: null, until: "0.1.0", text: releaseChangelog(readFileSync(join(dir, "CHANGELOG.md"), "utf8"), "0.1.1", "2026-02-01", core).text },
      { path: "packs/php/CHANGELOG.md", pack: "@neralabs/php", until: "0.1.0", text: releasedPackChangelog(readFileSync(join(dir, "packs/php/CHANGELOG.md"), "utf8"), "@neralabs/php", "0.1.1", "2026-02-01", generated, changesetNotes(changesets, "@neralabs/php")) },
      { path: "packs/js/CHANGELOG.md", pack: "@neralabs/js", until: "0.1.0", text: releasedPackChangelog(readFileSync(join(dir, "packs/js/CHANGELOG.md"), "utf8"), "@neralabs/js", "0.1.1", "2026-02-01", { lead: "The pack ships 1 rule.", entries: [] }, changesetNotes(changesets, "@neralabs/js")) },
    ];
    // A previous run's edits in the work tree: it reworded #2's bullet, keeping core's section's bullet count, and
    // reworded #3's bullet in php's section and added one, which changes its count.
    const edits = {
      "CHANGELOG.md": ["- Walks below a checkout's top keep git's answer. Even in a worktree.", "- Walks under a checkout's top keep git's answer, even in a worktree."],
      "packs/php/CHANGELOG.md": ["- `php-rule` flags x.", "- `php-rule` flags x and y, now.\n- `php-rule` also flags z."],
    };
    const changelogs = released.map((changelog) => {
      const [old, replacement] = edits[changelog.path] ?? ["", ""];
      expect(old === "" || changelog.text.includes(old)).toBe(true);
      return { ...changelog, edited: changelog.text.replace(old, replacement) };
    });
    const commits = firstParentCommits(git(dir, "log", "--first-parent", "--no-renames", "--name-only", "--format=@%H%x09%s", `v0.1.0..${watermark}`));
    const entryLog = git(dir, "log", "--first-parent", "--reverse", "--name-status", "--find-renames", "--format=@%H%x09%s", `v0.1.0..${watermark}`, "--", ".changelog", ".changeset");
    const textAt = (sha, path) => git(dir, "show", `${sha}:${path}`);
    return { dir, shas: { 6: six, 7: seven, 8: eight, 99: "9".repeat(40) }, input: { entryLog, textAt, commits, changelogs } };
  }

  it("lists, for each pull request, the earlier entries whose pull requests changed a file it changed, in full", () => {
    const { dir, shas, input } = history();
    try {
      const { overlap } = overlapContext({ ...input, prs: pulls(shas) });
      const [six, seven, eight, unknown] = overlap.map(({ text }) => text);
      // #2's entry, renamed by #4 and reworded by #5, is still #2's: #6 changed src/a.ts after it.
      // Matched in the Release commit's text, shown as the work tree reads it: the section's bullet count is unchanged.
      expect(six).toContain("## 1. CHANGELOG.md, 0.1.1 (2026-02-01), Changed: from #2\n\nShared paths: `src/a.ts`\n\n- Walks under a checkout's top keep git's answer, even in a worktree.\n");
      expect(six).toContain("item `#6: earlier-entries <k>`");
      // Its own entry is left out.
      expect(six).not.toContain("Rerail adds c.");
      expect(six).not.toContain("## 2.");
      // #7's entries are later than #6's: only #7 lists #6's, and the changeset's bullet in both packs' changelogs.
      expect(seven).toContain("## 1. CHANGELOG.md, 0.1.1 (2026-02-01), Added: from #6\n\nShared paths: `src/a.ts`\n\n- Rerail adds c.\n");
      expect(seven).toContain("## 2. CHANGELOG.md, 0.1.1 (2026-02-01), Changed: from #2\n");
      // Reworded, in a section that gained a bullet: the Release commit's text, and where to find it.
      expect(seven).toContain("## 3. packs/php/CHANGELOG.md, 0.1.1 (2026-02-01), Added: from #3\n\nShared paths: `src/b.ts`\n\n- `php-rule` flags x.\n\nA previous run may have edited this bullet: find it in `packs/php/CHANGELOG.md`.\n");
      expect(seven).not.toContain("also flags z");
      // The same bullet in js's changelog, unedited.
      expect(seven).toMatch(/## 4\. packs\/js\/CHANGELOG\.md, 0\.1\.1 \(2026-02-01\), Added: from #3\n\nShared paths: `src\/b\.ts`\n\n- `php-rule` flags x\.\n(?!\nA previous)/u);
      expect(seven).toContain("## 4. packs/js/CHANGELOG.md, 0.1.1 (2026-02-01), Added: from #3\n");
      expect(seven).not.toContain("Rerail adds d.");
      // #8 shares only a doc, the changelogs and the entry folders' other files with #2: no overlap.
      expect(eight).toMatch(/\n\nNone\.\n$/u);
      // The skill counts the listed bullets with this Grep.
      expect(seven.match(/^## [0-9]+\./gmu)).toHaveLength(4);
      expect(eight.match(/^## [0-9]+\./gmu)).toBeNull();
      // #99's commit is not among the commits since stable: not "None.", which would read as a check that found none.
      expect(unknown).toMatch(/\n\nCommit not found among the commits since the stable release: none of this PR's earlier entries were checked\.\n$/u);
      expect(unknown).not.toContain("None.");
    } finally {
      removeFolderSync(dir);
    }
  });

  it("lists the bullets since stable in the Release commit that no entry file reads as: written by hand or generated", () => {
    const { dir, input } = history();
    try {
      const { unmatched } = overlapContext({ ...input, prs: [] });
      expect(unmatched).toContain("## CHANGELOG.md, 0.1.1 (2026-02-01), under no type heading\n\n- A bullet written by hand.\n");
      expect(unmatched).toContain("## CHANGELOG.md, 0.1.1-next.1 (2026-01-05), Fixed\n\n- A release candidate's bullet nobody wrote a file for.\n");
      // Unedited in a section whose count changed: paired by its text.
      expect(unmatched).toContain("## packs/php/CHANGELOG.md, 0.1.1 (2026-02-01), Changed\n\n- `php-old` now starts on save (was on commit).\n");
      expect(unmatched).not.toContain("may have edited");
      // A bullet a previous run reworded still matches its entry file: it is read in the Release commit's text.
      expect(unmatched).not.toContain("Walks under");
      expect(unmatched).not.toContain("Old.");
      expect(unmatched).not.toContain("Walks");
      expect(unmatched).not.toContain("php-rule");
      // A changeset with an empty summary makes no bullet, and matches none.
      expect(unmatched.match(/^## /gmu)).toHaveLength(3);
      const none = overlapContext({ ...input, changelogs: [], prs: [] }).unmatched;
      expect(none).toMatch(/\n\nNone\.\n$/u);
    } finally {
      removeFolderSync(dir);
    }
  });

  it("matches a core entry only in CHANGELOG.md, and a changeset only in the changelogs of the packs it names", () => {
    const commits = [{ sha: "p".repeat(40), subject: "Touch (#9)", files: ["src/a.ts"] }, { sha: "e".repeat(40), subject: "Entries (#1)", files: ["src/a.ts", ".changelog/fixed-x.md", ".changeset/fixed-y.md"] }];
    const entryLog = `@${"e".repeat(40)}\tEntries (#1)\nA\t.changelog/fixed-x.md\nA\t.changeset/fixed-y.md\nA\t.changelog/fixed-empty.md\n`;
    const texts = { ".changelog/fixed-x.md": "Same words.\n", ".changeset/fixed-y.md": changeset(["@neralabs/php"], "Same words."), ".changelog/fixed-empty.md": " \n" };
    const changelogs = [
      { path: "CHANGELOG.md", pack: null, until: null, text: "## 1.0.1 (unreleased)\n\n### Fixed\n\n- Same words.\n" },
      { path: "packs/php/CHANGELOG.md", pack: "@neralabs/php", until: null, text: "## 0.2.0 (d)\n\n### Fixed\n\n- Same words.\n" },
      { path: "packs/js/CHANGELOG.md", pack: "@neralabs/js", until: null, text: "## 0.2.0 (d)\n\n### Fixed\n\n- Same words.\n" },
    ].map(unedited);
    const { overlap, unmatched } = overlapContext({ entryLog, textAt: (_, path) => texts[path] ?? null, commits, changelogs, prs: pulls({ 9: "p".repeat(40) }) });
    expect(overlap[0].text).toContain("## 1. CHANGELOG.md");
    expect(overlap[0].text).toContain("## 2. packs/php/CHANGELOG.md");
    expect(overlap[0].text).not.toContain("## 3.");
    expect(unmatched).toContain("## packs/js/CHANGELOG.md, 0.2.0 (d), Fixed");
  });

  it("lists a changeset's copies in several packs' changelogs as one bullet naming every copy, and a different bullet apart", () => {
    const commits = [{ sha: "p".repeat(40), subject: "Touch (#9)", files: ["src/a.ts"] }, { sha: "e".repeat(40), subject: "Entries (#1)", files: ["src/a.ts", ".changeset/changed-y.md", ".changeset/changed-z.md"] }];
    const entryLog = `@${"e".repeat(40)}\tEntries (#1)\nA\t.changeset/changed-y.md\nA\t.changeset/changed-z.md\n`;
    const texts = { ".changeset/changed-y.md": changeset(["@neralabs/php", "@neralabs/js", "@neralabs/go"], "Same words."), ".changeset/changed-z.md": changeset(["@neralabs/js"], "Other words.") };
    const changelogs = ["php", "js", "go"].map((id) => ({ path: `packs/${id}/CHANGELOG.md`, pack: `@neralabs/${id}`, until: null, text: `## 0.2.0 (d)\n\n### Changed\n\n- Same words.\n${id === "js" ? "- Other words.\n" : ""}` })).map(unedited);
    const { overlap } = overlapContext({ entryLog, textAt: (_, path) => texts[path] ?? null, commits, changelogs, prs: pulls({ 9: "p".repeat(40) }) });
    expect(overlap[0].text).toContain("## 1. packs/php/CHANGELOG.md, 0.2.0 (d), Changed; also in packs/js/CHANGELOG.md, 0.2.0 (d); also in packs/go/CHANGELOG.md, 0.2.0 (d): from #1\n\nShared paths: `src/a.ts`\n\n- Same words.\n");
    expect(overlap[0].text).toContain("## 2. packs/js/CHANGELOG.md, 0.2.0 (d), Changed: from #1\n\nShared paths: `src/a.ts`\n\n- Other words.\n");
    expect(overlap[0].text).not.toContain("## 3.");
  });

  it("counts no shared documentation, test, Markdown or context7.json path as overlap: shared code is the signal", () => {
    const quiet = ["docs/a.md", "docs/a.png", "test/a.test.ts", "e2e/tests/b.ts", "packs/php/tests/c.php", "plugins/p/skills/x/SKILL.md", "packs/php/README.md", "context7.json", "README.md", "skills/x/SKILL.md", "src/README.md", "package-lock.json"];
    const run = (shared) => {
      const commits = [{ sha: "p".repeat(40), subject: "Touch (#9)", files: shared }, { sha: "e".repeat(40), subject: "Entry (#1)", files: [".changelog/fixed-x.md", ...shared] }];
      const changelogs = [{ path: "CHANGELOG.md", pack: null, until: null, text: "## 1.0.1 (unreleased)\n\n### Fixed\n\n- X.\n" }].map(unedited);
      return overlapContext({ entryLog: `@${"e".repeat(40)}\tEntry (#1)\nA\t.changelog/fixed-x.md\n`, textAt: () => "X.\n", commits, changelogs, prs: pulls({ 9: "p".repeat(40) }) }).overlap[0].text;
    };
    expect(run(quiet)).toMatch(/\n\nNone\.\n$/u);
    expect(run([...quiet, "src/a.ts", "package.json"])).toContain("Shared paths: `package.json`, `src/a.ts`\n");
    // Under docs/, test/ or tests/, a path that ships with core counts; Markdown and the lockfile never do, shipped or not.
    expect(run([...quiet, "docs/rule-syntax/lib/x.js", "tests/b.py"])).toContain("Shared paths: `docs/rule-syntax/lib/x.js`, `tests/b.py`\n");
  });

  it("shows a bullet as the work tree reads it when its section has as many bullets as in the Release commit", () => {
    const commits = [{ sha: "p".repeat(40), subject: "Touch (#9)", files: ["src/a.ts"] }, { sha: "e".repeat(40), subject: "Entry (#1)", files: ["src/a.ts"] }];
    const entryLog = `@${"e".repeat(40)}\tEntry (#1)\nA\t.changelog/fixed-x.md\n`;
    const text = "## 1.0.1 (2026-02-01)\n\n### Added\n\n- A.\n\n### Fixed\n\n- X.\n";
    const shown = (edited) => overlapContext({ entryLog, textAt: () => "X.\n", commits, changelogs: [{ path: "CHANGELOG.md", pack: null, until: null, text, edited }], prs: pulls({ 9: "p".repeat(40) }) }).overlap[0].text;
    // Retyped and reworded: the same section, the same count, the same position.
    expect(shown("## 1.0.1 (2026-02-01)\n\n### Added\n\n- A.\n\n### Changed\n\n- X, reworded.\n")).toContain("## 1. CHANGELOG.md, 1.0.1 (2026-02-01), Changed: from #1\n\nShared paths: `src/a.ts`\n\n- X, reworded.\n");
    // A bullet folded into another: the count changed.
    expect(shown("## 1.0.1 (2026-02-01)\n\n### Fixed\n\n- X, and A.\n")).toContain("Fixed: from #1\n\nShared paths: `src/a.ts`\n\n- X.\n\nA previous run may have edited this bullet: find it in `CHANGELOG.md`.\n");
    // A work tree with no such section, or no changelog at all.
    expect(shown("")).toContain("- X.\n\nA previous run may have edited this bullet: find it in `CHANGELOG.md`.\n");
  });

  it("pairs a bullet with the work tree's bullet of the same text or first sentence wherever a previous run moved it", () => {
    const [one, two, pull] = ["e".repeat(40), "f".repeat(40), "p".repeat(40)];
    const commits = [{ sha: pull, subject: "Touch (#9)", files: ["src/a.ts", "src/b.ts"] }, { sha: two, subject: "Two (#2)", files: ["src/b.ts", ".changelog/fixed-two.md"] }, { sha: one, subject: "One (#1)", files: ["src/a.ts", ".changelog/fixed-one.md"] }];
    const entryLog = `@${one}\tOne (#1)\nA\t.changelog/fixed-one.md\n\n@${two}\tTwo (#2)\nA\t.changelog/fixed-two.md\n`;
    const texts = { ".changelog/fixed-one.md": "One thing.\n", ".changelog/fixed-two.md": "Two thing.\n" };
    const text = "## 1.0.1 (2026-02-01)\n\n### Fixed\n\n- One thing.\n- Two thing.\n";
    const shown = (edited) => overlapContext({ entryLog, textAt: (_, path) => texts[path] ?? null, commits, changelogs: [{ path: "CHANGELOG.md", pack: null, until: null, text, edited }], prs: pulls({ 9: pull }) }).overlap[0].text;
    // Retyped: #2's bullet moved above #1's, its words unchanged.
    const retyped = shown("## 1.0.1 (2026-02-01)\n\n### Changed\n\n- Two thing.\n\n### Fixed\n\n- One thing.\n");
    expect(retyped).toContain("## 1. CHANGELOG.md, 1.0.1 (2026-02-01), Fixed: from #1\n\nShared paths: `src/a.ts`\n\n- One thing.\n");
    expect(retyped).toContain("## 2. CHANGELOG.md, 1.0.1 (2026-02-01), Changed: from #2\n\nShared paths: `src/b.ts`\n\n- Two thing.\n");
    // Moved, a later sentence added: paired by its first sentence.
    expect(shown("## 1.0.1 (2026-02-01)\n\n### Fixed\n\n- Two thing. Now more.\n- One thing.\n")).toContain("Fixed: from #2\n\nShared paths: `src/b.ts`\n\n- Two thing. Now more.\n");
    // Reworded and moved: at its position stands another bullet, unchanged, so the note.
    expect(shown("## 1.0.1 (2026-02-01)\n\n### Fixed\n\n- Two thing.\n- Uno thing.\n")).toContain("Fixed: from #1\n\nShared paths: `src/a.ts`\n\n- One thing.\n\nA previous run may have edited this bullet: find it in `CHANGELOG.md`.\n");
    // Reworded in place: the bullet at its position.
    expect(shown("## 1.0.1 (2026-02-01)\n\n### Fixed\n\n- Uno thing.\n- Two thing.\n")).toContain("Fixed: from #1\n\nShared paths: `src/a.ts`\n\n- Uno thing.\n");
  });

  it("ties an entry to each pull request that wrote a version of it, through a retype git sees as an add and a delete", () => {
    const dir = mkdtempSync(join(tmpdir(), "release-prep-versions-"));
    try {
      git(dir, "init", "--quiet", "--initial-branch=main");
      commit(dir, "Start", { "CHANGELOG.md": "# Changelog\n\n## 0.1.0 (2026-01-01)\n\n- Old.\n", "src/a.ts": "a\n", "src/b.ts": "b\n", "src/c.ts": "c\n" });
      git(dir, "tag", "v0.1.0");
      commit(dir, "Fix the walk (#2)", { ".changelog/fixed-walk.md": "Walks keep git's answer.\n", "src/a.ts": "a2\n" });
      commit(dir, "Retype the walk entry (#4)", { ".changelog/fixed-walk.md": null, ".changelog/changed-walk.md": "Every walk below a checkout's top now keeps the answer git gives, even inside a linked worktree.\n" });
      commit(dir, "Add one (#3)", { ".changelog/fixed-one.md": "One thing.\n", "src/c.ts": "c2\n" });
      commit(dir, "Reword one (#5)", { ".changelog/fixed-one.md": "One thing, now with b.\n", "src/b.ts": "b2\n" });
      const six = commit(dir, "Touch (#6)", { "src/a.ts": "a3\n", "src/b.ts": "b3\n", "src/c.ts": "c3\n" });
      commit(dir, "Reword one again (#7)", { ".changelog/fixed-one.md": "One thing, now with b and d.\n", "src/b.ts": "b4\n" });
      const watermark = git(dir, "rev-parse", "HEAD").trim();
      const entryLog = git(dir, "log", "--first-parent", "--reverse", "--name-status", "--find-renames", "--format=@%H%x09%s", `v0.1.0..${watermark}`, "--", ".changelog", ".changeset");
      // git logs #4's retype as an add and a delete, not a rename.
      expect(entryLog).toMatch(/\nA\t\.changelog\/changed-walk\.md\nD\t\.changelog\/fixed-walk\.md\n/u);
      const text = releaseChangelog(readFileSync(join(dir, "CHANGELOG.md"), "utf8"), "0.1.1", "2026-02-01", readChangelogEntries(dir)).text;
      const commits = firstParentCommits(git(dir, "log", "--first-parent", "--no-renames", "--name-only", "--format=@%H%x09%s", `v0.1.0..${watermark}`));
      const changelogs = [{ path: "CHANGELOG.md", pack: null, until: "0.1.0", text, edited: text }];
      const { overlap, unmatched } = overlapContext({ entryLog, textAt: (sha, path) => git(dir, "show", `${sha}:${path}`), commits, changelogs, prs: pulls({ 6: six }) });
      // #2's entry, retyped and reworded by #4, is still #2's.
      expect(overlap[0].text).toContain("## 1. CHANGELOG.md, 0.1.1 (2026-02-01), Changed: from #2\n\nShared paths: `src/a.ts`\n");
      // #3 wrote the entry and #5 reworded it, each with code #6 changed; #7's version is later than #6.
      expect(overlap[0].text).toContain("## 2. CHANGELOG.md, 0.1.1 (2026-02-01), Fixed: from #3, #5\n\nShared paths: `src/b.ts`, `src/c.ts`\n\n- One thing, now with b and d.\n");
      expect(overlap[0].text).not.toContain("#7");
      expect(unmatched).toMatch(/\n\nNone\.\n$/u);
    } finally {
      removeFolderSync(dir);
    }
  });

  it("names the commit of an entry that no pull request merged", () => {
    const sha = "e".repeat(40);
    const commits = [{ sha: "p".repeat(40), subject: "Touch (#9)", files: ["src/a.ts"] }, { sha, subject: "Pushed straight to main", files: ["src/a.ts", ".changelog/fixed-x.md"] }];
    const changelogs = [{ path: "CHANGELOG.md", pack: null, until: null, text: "## 1.0.1 (unreleased)\n\n### Fixed\n\n- X.\n" }].map(unedited);
    const { overlap } = overlapContext({ entryLog: `@${sha}\tPushed straight to main\nA\t.changelog/fixed-x.md\n`, textAt: () => "X.\n", commits, changelogs, prs: pulls({ 9: "p".repeat(40) }) });
    expect(overlap[0].text).toContain("Fixed: from commit eeeeeeeeee\n");
  });
});

describe("notesRefusals", () => {
  it("names each added bullet that names an internal ticket id, by file and line, never quoting it", () => {
    // Spelled in parts, so the repository's own check of internal ticket ids passes this file.
    const ticket = ["RER", "123"].join("-");
    const diff = ["+++ b/CHANGELOG.md", "@@ -3,0 +4,2 @@", `+- Fixed the parser (${ticket}).`, "+- Fine text.", "+++ b/packs/php/CHANGELOG.md", "@@ -1 +9 @@", "+- `php-a` fixed."].join("\n");
    expect(notesRefusals(diff)).toEqual(["CHANGELOG.md:4: names an internal ticket id"]);
  });
  it("passes added lines that are not bullets and a diff with no additions", () => {
    expect(notesRefusals(["+++ b/CHANGELOG.md", "@@ -1 +1 @@", "+Lead text."].join("\n"))).toEqual([]);
    expect(notesRefusals("")).toEqual([]);
  });
});

describe("leadWords", () => {
  it("counts the words of the first section's lead, or none without one", () => {
    expect(leadWords("# Changelog\n\n## 0.2.3 (2026-11-30)\n\n0.2.3 brings  two\nfixes.\n\n### Fixed\n\n- x\n")).toBe(4);
    expect(leadWords("# Changelog\n\n## 0.2.3 (2026-11-30)\n\n### Fixed\n\n- x\n")).toBe(0);
  });
});

describe("publishedChanged", () => {
  // Lines: 1 title, 3 0.2.3's heading, 5 its lead, 7 a bullet, 9 0.2.2's heading, 11 its lead, 13 and 14 bullets, 16 0.2.1's heading.
  const changelog = "# Changelog\n\n## 0.2.3 (2026-12-01)\n\nLead.\n\n- New.\n\n## 0.2.2 (2026-11-25)\n\nOld lead.\n\n- One.\n- Two.\n\n## 0.2.1 (2026-11-01)\n\n- Old.\n";
  const diff = (...hunks) => ["diff --git a/CHANGELOG.md b/CHANGELOG.md", "--- a/CHANGELOG.md", "+++ b/CHANGELOG.md", ...hunks].join("\n");

  it("names each section below the first whose bullet or lead the run changed, a removal in the Release commit's text", () => {
    expect(publishedChanged(diff("@@ -7 +7 @@", "-- Neu.", "+- New."), changelog)).toEqual([]);
    expect(publishedChanged(diff("@@ -11 +11 @@", "-Old leed.", "+Old lead."), changelog)).toEqual(["0.2.2"]);
    const released = changelog.replace("- Two.\n", "- Two.\n- Three.\n");
    expect(publishedChanged(diff("@@ -15 +14,0 @@", "-- Three."), changelog, released)).toEqual(["0.2.2"]);
    expect(publishedChanged(diff("@@ -7 +7 @@", "-- Neu.", "+- New.", "@@ -18 +18 @@", "-- Olde.", "+- Old.", "@@ -13,2 +13,2 @@", "-- 1.", "-- 2.", "+- One.", "+- Two."), changelog)).toEqual(["0.2.2", "0.2.1"]);
  });

  it("names a published section the run removed whole, which the work tree no longer has", () => {
    const without = changelog.replace(/## 0\.2\.2[\s\S]*?(?=## 0\.2\.1)/u, "");
    // Lines 9 to 15 of the Release commit's text, 0.2.2's heading to the blank line before 0.2.1's, are gone.
    expect(publishedChanged(diff("@@ -9,7 +8,0 @@", "-## 0.2.2 (2026-11-25)", "-", "-Old lead.", "-", "-- One.", "-- Two.", "-"), without, changelog)).toEqual(["0.2.2"]);
  });

  it("reads only CHANGELOG.md's hunks, not a pack's", () => {
    const pack = ["diff --git a/packs/php/CHANGELOG.md b/packs/php/CHANGELOG.md", "+++ b/packs/php/CHANGELOG.md", "@@ -13 +13 @@", "-- x", "+- y"].join("\n");
    expect(publishedChanged(pack, changelog)).toEqual([]);
    expect(notesCheck({ diff: diff("@@ -11 +11 @@", "-Old leed.", "+Old lead."), changelog, changed: ["CHANGELOG.md"] }).published).toEqual(["0.2.2"]);
  });
});

describe("notesCheck", () => {
  const changelog = (lead) => `# Changelog\n\n## 0.2.3 (2026-11-30)\n\n${lead}\n\n### Fixed\n\n- x\n`;
  it("fails a lead over the word limit and a refused bullet, and lists the files the tree changes", () => {
    const long = Array.from({ length: LEAD_WORDS + 1 }, () => "w").join(" ");
    const result = notesCheck({ diff: "", changelog: changelog(long), changed: ["CHANGELOG.md", "docs/a.md"] });
    expect(result).toMatchObject({ ok: false, lead: { words: LEAD_WORDS + 1, limit: LEAD_WORDS }, changed: ["CHANGELOG.md", "docs/a.md"] });
    expect(result.refusals).toEqual([`CHANGELOG.md: the lead has ${LEAD_WORDS + 1} words, over ${LEAD_WORDS}`]);
  });
  it("passes a short lead and clean bullets", () => {
    expect(notesCheck({ diff: "", changelog: changelog("0.2.3 fixes things."), changed: [] })).toMatchObject({ ok: true, refusals: [] });
  });
  it("holds context7.json to its schema's limits when the run changed it, and only then", () => {
    const context7 = JSON.stringify({ description: "Rerail checks code.", rules: ["x".repeat(256)] });
    const lead = changelog("0.2.3 fixes things.");
    expect(notesCheck({ diff: "", changelog: lead, changed: ["context7.json"], context7 })).toMatchObject({ ok: false, refusals: ["context7.json: rule 1 has 256 characters, outside 1 to 255"] });
    expect(notesCheck({ diff: "", changelog: lead, changed: [], context7 })).toMatchObject({ ok: true, refusals: [] });
    expect(notesCheck({ diff: "", changelog: lead, changed: ["context7.json"], context7: null }).refusals).toEqual(["context7.json: is not a JSON object"]);
    expect(notesCheck({ diff: "", changelog: lead, changed: ["context7.json"], context7: JSON.stringify({ description: "Rerail checks code.", rules: ["Fine."] }) })).toMatchObject({ ok: true });
  });
  it("refuses a section of CHANGELOG.md or of a changed pack changelog that holds one heading twice, wherever the run made it", () => {
    // 0.2.5's second `### Changed`: a stored edit added the heading with its bullet when the section had none, and the
    // rebuilt Release commit gained one since. The diff adds no bullet the run wrote that a release note may not say.
    const twice = "# Changelog\n\n## 0.2.5 (2026-12-08)\n\n0.2.5 fixes things.\n\n### Changed\n\n- A.\n\n### Changed\n\n- B.\n\n## 0.2.4 (2026-12-04)\n\n### Changed\n\n- C.\n";
    expect(notesCheck({ diff: "", changelog: twice, changed: ["CHANGELOG.md"] })).toMatchObject({
      ok: false,
      refusals: ["CHANGELOG.md: the 0.2.5 (2026-12-08) section has `### Changed` 2 times (lines 7, 11): keep one, with every bullet of that type under it"],
    });
    const pack = { path: "packs/php/CHANGELOG.md", text: "# @neralabs/php\n\n## 0.3.0\n\n### Fixed\n\n- a\n\n### Fixed\n\n- b\n" };
    expect(notesCheck({ diff: "", changelog: changelog("0.2.3 fixes things."), changed: [pack.path], packChangelogs: [pack] }).refusals).toEqual([
      "packs/php/CHANGELOG.md: the 0.3.0 section has `### Fixed` 2 times (lines 5, 9): keep one, with every bullet of that type under it",
    ]);
  });
});

describe("repeatedHeadings", () => {
  it("names each `### ` heading a `## ` section holds more than once, with the line of each copy; the same heading in two sections is no repeat", () => {
    const text = "# Changelog\n\n### Intro\n\n### Intro\n\n## 0.2.5 (2026-12-08)\n\n### Fixed\n\n- a\n\n### Changed\n\n### Fixed\n\n### Fixed \n\n## 0.2.4 (2026-12-04)\n\n### Changed\n";
    expect(repeatedHeadings(text)).toEqual([{ section: "0.2.5 (2026-12-08)", heading: "### Fixed", lines: [9, 15, 17] }]);
    expect(repeatedHeadings("# Changelog\n\n## 0.1.0\n\n### Added\n\n### Fixed\n")).toEqual([]);
  });
});

describe("outsideRunFolder", () => {
  it("names the first file outside the run's folder, `..` resolved, and none without a folder", () => {
    expect(outsideRunFolder(["/t/out/edits/a.json", "/t/out/undo/a.json"], "/t/out")).toBeUndefined();
    expect(outsideRunFolder(["/t/out/edits/a.json", "/t/out/../env"], "/t/out")).toBe("/t/out/../env");
    expect(outsideRunFolder(["/anywhere.json"], undefined)).toBeUndefined();
  });
});

// Not on Windows: the model commands run on Reviewer's Linux runner, and apply.mjs judges the run folder as POSIX paths,
// as Reviewer's guard does (outsideRunFolder).
describe.skipIf(process.platform === "win32")("the model commands under the task workflow", () => {
  // Reviewer's docs/task.md: model commands get every path as an argument or a TASK_* variable and never rely on their
  // working directory. Each runs here from an unrelated folder, with TASK_WORK and TASK_OUT naming the real ones.
  const prep = join(dirname(fileURLToPath(import.meta.url)), "../../scripts/release/prep");
  const git = (cwd, ...args) => execFileSync("git", ["-c", "commit.gpgsign=false", ...args], { cwd, encoding: "utf8", env: { ...process.env, GIT_AUTHOR_NAME: "a", GIT_AUTHOR_EMAIL: "a@example.com", GIT_COMMITTER_NAME: "a", GIT_COMMITTER_EMAIL: "a@example.com" } });
  const scene = (body) => {
    const root = mkdtempSync(join(tmpdir(), "release-prep-model-commands-"));
    try {
      const folders = { work: join(root, "work"), out: join(root, "out"), elsewhere: join(root, "elsewhere") };
      for (const folder of Object.values(folders)) mkdirSync(folder);
      body({ ...folders, root, env: { ...process.env, TASK_WORK: folders.work, TASK_OUT: folders.out, RELEASE_PREP_OUT: "" } });
    } finally {
      removeFolderSync(root);
    }
  };

  it("apply.mjs applies an edit set to TASK_WORK's files, not the working directory's", () => {
    scene(({ work, out, elsewhere, env }) => {
      writeFileSync(join(work, "CHANGELOG.md"), "# Changelog\n\nOld lead.\n");
      writeFileSync(join(out, "edits.json"), JSON.stringify({ edits: [{ path: "CHANGELOG.md", old: "Old lead.", new: "New lead." }] }));
      const printed = JSON.parse(execFileSync("node", [join(prep, "apply.mjs"), join(out, "edits.json")], { cwd: elsewhere, env, encoding: "utf8" }));
      expect(printed.applied).toBe(1);
      expect(readFileSync(join(work, "CHANGELOG.md"), "utf8")).toBe("# Changelog\n\nNew lead.\n");
    });
  });

  it("apply.mjs refuses an edit or undo file outside TASK_OUT, the run's folder", () => {
    scene(({ root, elsewhere, env }) => {
      writeFileSync(join(root, "edits.json"), JSON.stringify({ edits: [] }));
      expect(() => execFileSync("node", [join(prep, "apply.mjs"), join(root, "edits.json")], { cwd: elsewhere, env, stdio: "pipe" })).toThrow(/not in the run's folder/u);
    });
  });

  it("notes-check.mjs runs git in, and reads, TASK_WORK", () => {
    scene(({ work, out, elsewhere, env }) => {
      git(work, "init", "-q");
      writeFileSync(join(work, "CHANGELOG.md"), "# Changelog\n\n## 0.3.0 (2026-12-01)\n\nThe lead.\n");
      git(work, "add", "CHANGELOG.md");
      git(work, "commit", "-q", "-m", "Release");
      const release = git(work, "rev-parse", "HEAD").trim();
      mkdirSync(join(out, "context"));
      writeFileSync(join(out, "context", "copies.json"), "[]");
      const printed = JSON.parse(execFileSync("node", [join(prep, "notes-check.mjs"), release, out], { cwd: elsewhere, env, encoding: "utf8" }));
      expect(printed).toMatchObject({ ok: true, refusals: [], changed: [] });
    });
  });
});

describe("entriesTotal", () => {
  it("counts the work tree's bullets since stable in each changelog, as the baseline numbers them", () => {
    const core = "# Changelog\n\n## 0.3.0 (2026-12-01)\n\nThe lead.\n\n- Under no heading.\n\n### Fixed\n\n- One.\n  Two.\n\n## 0.3.0-next.1 (2026-11-20)\n\n### Added\n\n- RC.\n\n## 0.2.1 (2026-11-01)\n\n- Old.\n";
    const pack = "# @neralabs/php\n\n## 0.2.0 (2026-12-01)\n\n- New.\n\n## 0.1.0 (2026-01-01)\n\n- Old.\n";
    const changelogs = [
      { path: "CHANGELOG.md", pack: null, until: "0.2.1", text: core.replace("- RC.\n", ""), edited: core },
      { path: "packs/php/CHANGELOG.md", pack: "@neralabs/php", until: "0.1.0", text: pack, edited: pack },
    ];
    // The work tree's text, which the baseline reads: a previous run's added bullet counts.
    expect(entriesTotal(changelogs)).toBe(4);
    expect(entriesTotal([])).toBe(0);
  });
});

describe("entryList", () => {
  it("numbers the entries entriesTotal counts, in its order, each by its changelog, version, type and opening words", () => {
    const core = "# Changelog\n\n## 0.3.0 (2026-12-01)\n\nThe lead.\n\n- Under no heading.\n\n### Fixed\n\n- One.\n  Two.\n\n## 0.3.0-next.1 (2026-11-20)\n\n### Added\n\n- `rerail x` now takes one, two, three, four, five, six, seven, eight, nine and ten flags.\n\n## 0.2.1 (2026-11-01)\n\n- Old.\n";
    const pack = "# @neralabs/php\n\n## 0.2.0 (2026-12-01)\n\n- New.\n\n## 0.1.0 (2026-01-01)\n\n- Old.\n";
    const changelogs = [
      { path: "CHANGELOG.md", pack: null, until: "0.2.1", text: core, edited: core },
      { path: "packs/php/CHANGELOG.md", pack: "@neralabs/php", until: "0.1.0", text: pack, edited: pack },
    ];
    expect(entryList(changelogs)).toEqual([
      "1. CHANGELOG.md 0.3.0 (no type): Under no heading.",
      "2. CHANGELOG.md 0.3.0 Fixed: One. Two.",
      "3. CHANGELOG.md 0.3.0-next.1 Added: `rerail x` now takes one, two, three, four, five, six, seven, eight…",
      "4. packs/php/CHANGELOG.md 0.2.0 (no type): New.",
    ]);
    expect(entryList(changelogs)).toHaveLength(entriesTotal(changelogs));
  });
});

describe("copies of one bullet", () => {
  const pack = (id, version, bullets) => `# @neralabs/${id}\n\n## ${version} (2026-12-01)\n\n### Changed\n\n${bullets.map((bullet) => `- ${bullet}\n`).join("")}\n## 0.1.0 (2026-01-01)\n\n- Old.\n`;
  const shared = "Every rule now ships in `.rerail`.";
  const texts = { "packs/a/CHANGELOG.md": pack("a", "0.2.0", [shared, "Only a."]), "packs/b/CHANGELOG.md": pack("b", "0.3.0", [shared]), "packs/c/CHANGELOG.md": pack("c", "0.2.0", [shared, shared]) };
  const changelogs = Object.entries(texts).map(([path, text]) => ({ path, pack: `@neralabs/${path.split("/")[1]}`, until: "0.1.0", text, edited: text }));

  it("lists a changeset rendered into three packs' changelogs as one entry naming every copy, and counts it once", () => {
    expect(entryList(changelogs)).toEqual([
      "1. packs/a/CHANGELOG.md 0.2.0 Changed (also in packs/b/CHANGELOG.md 0.3.0, packs/c/CHANGELOG.md 0.2.0): Every rule now ships in `.rerail`.",
      "2. packs/a/CHANGELOG.md 0.2.0 Changed: Only a.",
      // A second bullet of the same text in one changelog is its own entry, a duplicate for the entry agent.
      "3. packs/c/CHANGELOG.md 0.2.0 Changed: Every rule now ships in `.rerail`.",
    ]);
    expect(entriesTotal(changelogs)).toBe(3);
  });

  it("records each entry with copies and where each copy sits in its section, for the notes check", () => {
    const at = (path, bullets, index) => ({ path, section: path.includes("/b/") ? "0.3.0 (2026-12-01)" : "0.2.0 (2026-12-01)", bullets, index });
    expect(copyGroups(changelogs)).toEqual([
      { entry: 1, copies: [at("packs/a/CHANGELOG.md", [`- ${shared}`, "- Only a."], 0), at("packs/b/CHANGELOG.md", [`- ${shared}`], 0), at("packs/c/CHANGELOG.md", [`- ${shared}`, `- ${shared}`], 0)] },
    ]);
  });

  it("refuses a run that left the copies of one entry reading differently, naming the entry and its files", () => {
    // One bullet of the shared text per changelog here; the next test keeps c's second one.
    const once = { ...texts, "packs/c/CHANGELOG.md": pack("c", "0.2.0", [shared]) };
    const groups = copyGroups(changelogs.map((changelog) => ({ ...changelog, text: once[changelog.path], edited: once[changelog.path] })));
    const after = (changes) => (path) => (changes[path] ?? ((text) => text))(once[path]);
    const reworded = (text) => text.replace(shared, "Every rule now ships in `.rerail`, Rerail's rule language.");
    const removed = (text) => text.replace(`- ${shared}\n`, "");
    const refusal = "packs/a/CHANGELOG.md, packs/b/CHANGELOG.md, packs/c/CHANGELOG.md: entry 1's copies no longer read the same";
    expect(copiesRefusals(groups, after({}))).toEqual([]);
    expect(copiesRefusals(groups, after({ "packs/a/CHANGELOG.md": reworded, "packs/b/CHANGELOG.md": reworded, "packs/c/CHANGELOG.md": reworded }))).toEqual([]);
    expect(copiesRefusals(groups, after({ "packs/a/CHANGELOG.md": removed, "packs/b/CHANGELOG.md": removed, "packs/c/CHANGELOG.md": removed }))).toEqual([]);
    expect(copiesRefusals(groups, after({ "packs/a/CHANGELOG.md": reworded, "packs/b/CHANGELOG.md": reworded }))).toEqual([refusal]);
    expect(copiesRefusals(groups, after({ "packs/b/CHANGELOG.md": removed }))).toEqual([refusal]);
    // A copy whose section also changed size pairs with nothing, so it is held to the others' text.
    const dropOnlyA = (text) => reworded(text).replace("- Only a.\n", "");
    expect(copiesRefusals(groups, after({ "packs/a/CHANGELOG.md": dropOnlyA, "packs/b/CHANGELOG.md": reworded, "packs/c/CHANGELOG.md": reworded }))).toEqual([]);
    expect(copiesRefusals(groups, after({ "packs/a/CHANGELOG.md": (text) => text.replace("- Only a.\n", ""), "packs/b/CHANGELOG.md": reworded, "packs/c/CHANGELOG.md": reworded }))).toEqual([refusal]);
    // Every copy's section changed size, so no copy pairs: each reads as its section's unpaired bullets.
    const other = (text) => text.replace(shared, "Every rule now ships in `.rerail`, the rule language.");
    const addOne = (change) => (text) => change(text).replace(/(- [^\n]*\n)/u, "$1- Another.\n");
    expect(copiesRefusals(groups, after({ "packs/a/CHANGELOG.md": dropOnlyA, "packs/b/CHANGELOG.md": addOne(other), "packs/c/CHANGELOG.md": addOne(other) }))).toEqual([refusal]);
    expect(copiesRefusals(groups, after({ "packs/a/CHANGELOG.md": dropOnlyA, "packs/b/CHANGELOG.md": addOne(reworded), "packs/c/CHANGELOG.md": addOne(reworded) }))).toEqual([]);
    // An unpaired copy reads as its section's unpaired bullets, not as any bullet the other sections also have.
    const third = (text) => text.replace(shared, "Every rule ships in `.rerail` now.");
    const withNew = (change) => (text) => change(text).replace("- Only a.\n", "- Only a.\n- New.\n");
    const newOnce = { ...once, "packs/b/CHANGELOG.md": pack("b", "0.3.0", [shared, "New."]), "packs/c/CHANGELOG.md": pack("c", "0.2.0", [shared, "New."]) };
    const newGroups = copyGroups(changelogs.map((changelog) => ({ ...changelog, text: newOnce[changelog.path], edited: newOnce[changelog.path] })));
    const afterNew = (changes) => (path) => (changes[path] ?? ((text) => text))(newOnce[path]);
    expect(copiesRefusals(newGroups, afterNew({ "packs/a/CHANGELOG.md": withNew(reworded), "packs/b/CHANGELOG.md": other, "packs/c/CHANGELOG.md": third }))).toEqual([refusal]);
    expect(copiesRefusals(newGroups, afterNew({ "packs/a/CHANGELOG.md": withNew(reworded), "packs/b/CHANGELOG.md": reworded, "packs/c/CHANGELOG.md": reworded }))).toEqual([]);
    expect(notesCheck({ diff: "", changelog: "", changed: [], copies: [refusal] })).toMatchObject({ ok: false, refusals: [refusal] });
  });

  it("holds a copy to the others' text when its section has a second bullet of the copy's old text", () => {
    const groups = copyGroups(changelogs);
    const reworded = (text) => text.replace(shared, "Every rule now ships in `.rerail`, Rerail's rule language.");
    const after = (changes) => (path) => (changes[path] ?? ((text) => text))(texts[path]);
    // c's copy is its first bullet; its second, of the same old text, is an entry of its own and stays.
    expect(copiesRefusals(groups, after({ "packs/a/CHANGELOG.md": reworded, "packs/b/CHANGELOG.md": reworded, "packs/c/CHANGELOG.md": reworded }))).toEqual([]);
    expect(copiesRefusals(groups, after({ "packs/a/CHANGELOG.md": reworded, "packs/b/CHANGELOG.md": reworded }))).toEqual(["packs/a/CHANGELOG.md, packs/b/CHANGELOG.md, packs/c/CHANGELOG.md: entry 1's copies no longer read the same"]);
  });

  it("lands the entry agent's edit, written once per copy, identically in all three", () => {
    const edits = ["packs/a/CHANGELOG.md", "packs/b/CHANGELOG.md"].map((path) => ({ path, old: shared, new: "Every rule now ships in `.rerail`, Rerail's rule language." }));
    const single = { ...texts, "packs/c/CHANGELOG.md": pack("c", "0.2.0", [shared]) };
    const { files, stale } = applyEdits((path) => single[path] ?? null, [...edits, { ...edits[0], path: "packs/c/CHANGELOG.md" }]);
    expect(stale).toEqual([]);
    const rewritten = [...files.values()].map((text) => changelogBullets({ path: "", pack: null, text, until: "0.1.0" })[0].text);
    expect(rewritten).toEqual(Array.from({ length: 3 }, () => "- Every rule now ships in `.rerail`, Rerail's rule language."));
  });
});

describe("listedEntries", () => {
  it("reads the numbered lines of the plan step's context/entries.md", () => {
    expect(listedEntries("# The entries\n\n1. CHANGELOG.md 0.3.0 Fixed: One.\n2. CHANGELOG.md 0.3.0 Fixed: Two.\n")).toEqual(["1. CHANGELOG.md 0.3.0 Fixed: One.", "2. CHANGELOG.md 0.3.0 Fixed: Two."]);
    expect(listedEntries("")).toEqual([]);
  });
});

describe("entriesComplete", () => {
  const CHECKS = ["true-for-upgrader", "shipped-before", "type", "duplicate", "internal-testing", "wording", "scrub"];
  const finding = (item, status = "ok", evidence = "checked") => ({ item, status, evidence });
  const file = (name, findings) => ({ name, text: JSON.stringify({ findings }) });
  const all = (numbers) => numbers.flatMap((n) => CHECKS.map((check) => finding(`entry ${n}: ${check}`)));
  const done = [file("entry-1-2.json", all([1, 2])), file("entry-3-3.json", all([3])), file("pr-12-12.json", [finding("#12: entry")])];
  const entries = ["1. CHANGELOG.md 0.3.0 Fixed: One.", "2. CHANGELOG.md 0.3.0 Fixed: Two.", "3. CHANGELOG.md 0.3.0 Added: Three."];
  const baseline = `# Baseline\n\n## Entries since stable\n\n${entries.join("\n")}\n\n## Paths\n`;
  const complete = (rest) => entriesComplete({ total: 3, entries, baseline, findings: done, ...rest });

  it("is true when the baseline lists the plan step's entries and each one has a finding for every check", () => {
    expect(complete({})).toBe(true);
    expect(complete({ findings: [...done, file("entry-stale-1.json", [finding("stale 1: not reached", "needs-you")])] })).toBe(true);
  });

  it("is false when the baseline numbered another list, of the same length: each number names another entry than the plan step's", () => {
    const other = entries.map((line) => line.replace("Two.", "One, again."));
    expect(complete({ baseline: `# Baseline\n\n${other.join("\n")}\n` })).toBe(false);
    expect(complete({ baseline: `# Baseline\n\n${[entries[0], entries[2], entries[1]].join("\n")}\n` })).toBe(false);
    expect(complete({ baseline: "" })).toBe(false);
  });

  it("reads the baseline's copy line by line, each trimmed, blank lines left out: indentation, trailing spaces, CRLF and spacing pass", () => {
    expect(complete({ baseline: `# Baseline\n\n${entries.map((line) => `   ${line}  `).join("\n")}\n` })).toBe(true);
    expect(complete({ baseline: `# Baseline\r\n\r\n${entries.join("\r\n")}\r\n` })).toBe(true);
    expect(complete({ baseline: `# Baseline\n\n${entries.join("\n\n")}\n` })).toBe(true);
    expect(complete({ baseline: `# Baseline\n\n${entries.map((line) => `  ${line}`).join("\n\n")}\n` })).toBe(true);
  });

  it("still fails a changed entry, a missing one, or another line between two entries", () => {
    expect(complete({ baseline: entries.map((line) => line.replace("Two.", "Two, reworded.")).join("\n") })).toBe(false);
    expect(complete({ baseline: [entries[0], entries[2]].join("\n") })).toBe(false);
    expect(complete({ baseline: [entries[0], "- a note", entries[1], entries[2]].join("\n") })).toBe(false);
  });

  it("is false when the plan step's list does not hold the entries it counted, so no agent was given the rest", () => {
    expect(complete({ total: 4 })).toBe(false);
    expect(complete({ entries: entries.slice(0, 2), baseline: entries.slice(0, 2).join("\n") })).toBe(false);
    expect(complete({ entries: [entries[1], entries[0], entries[2]] })).toBe(false);
  });

  it("is false when an entry was not reached, has a check missing, or its batch never answered", () => {
    expect(complete({ findings: [file("entry-1-2.json", [...all([1]), finding("entry 2: not reached", "needs-you"), ...all([2])]), done[1]] })).toBe(false);
    expect(complete({ findings: [file("entry-1-2.json", all([1, 2]).slice(1)), done[1]] })).toBe(false);
    expect(complete({ findings: [done[0]] })).toBe(false);
  });

  it("is false when the orchestrator wrote a not-checked finding for an entry batch, or a findings file cannot be read", () => {
    expect(complete({ findings: [...done, file("entry-3-3-not-checked.json", [finding("entry 3", "needs-you", "not checked: cut short")])] })).toBe(false);
    expect(complete({ findings: [...done, { name: "entry-4-4.json", text: "{" }] })).toBe(false);
  });

  it("is true with no entries since stable, the plan step listing none: there is no entry to check, whatever the baseline holds", () => {
    for (const baseline of ["", "# Baseline\n\n## Entries since stable\n\nNone.\n"]) expect(entriesComplete({ total: 0, entries: [], baseline, findings: [] })).toBe(true);
    expect(entriesComplete({ total: 0, entries: [], baseline: "", findings: [file("pr-12-12.json", [finding("#12: entry")])] })).toBe(true);
  });

  it("is false with no entries counted when the plan step's list holds one, or an entry batch is unsettled", () => {
    expect(entriesComplete({ total: 0, entries: [entries[0]], baseline, findings: [] })).toBe(false);
    expect(entriesComplete({ total: 0, entries: [], baseline: "", findings: [file("entry-1-1-not-checked.json", [finding("entry 1", "needs-you", "not checked: cut short")])] })).toBe(false);
    expect(entriesComplete({ total: 0, entries: [], baseline: "", findings: [{ name: "entry-1-1.json", text: "{" }] })).toBe(false);
  });
});

describe("overlapBullets", () => {
  it("numbers the bullets context/overlap/<n>.md lists, none when it says None.", () => {
    const pull = overlapContext({ entryLog: "", textAt: () => null, commits: [], changelogs: [], prs: [{ number: 12, sha: "a".repeat(40) }] }).overlap[0].text;
    // The plan step did not find the pull request's commit: none of its earlier entries could be checked.
    expect(overlapBullets(pull)).toBeNull();
    expect(overlapBullets(null)).toBeNull();
    expect(overlapBullets("# Entries since stable that #12 may have made false\n\nNone.\n")).toEqual([]);
    expect(overlapBullets("# Entries\n\nIntro.\n\n## 1. CHANGELOG.md, ## 0.3.0, Fixed: from #3\n\n- One.\n## 2. CHANGELOG.md, ## 0.3.0, Fixed: from #4\n\n- Two, ## 3. not a heading\n")).toEqual([1, 2]);
  });
});

describe("prsComplete", () => {
  const CHECKS = ["entry", "earlier-entries", "docs", "skills-and-slash-commands", "npm-pages", "scrub"];
  const finding = (item, status = "ok", evidence = "checked") => ({ item, status, evidence });
  const file = (name, findings) => ({ name, text: JSON.stringify({ findings }) });
  const all = (numbers) => numbers.flatMap((n) => CHECKS.map((check) => finding(`#${n}: ${check}`)));
  const none = "# Entries since stable that #n may have made false\n\nNone.\n";
  const two = "# Entries\n\n## 1. CHANGELOG.md, 0.3.0, Fixed: from #3\n\n- One.\n\n## 2. CHANGELOG.md, 0.3.0, Fixed: from #4\n\n- Two.\n";
  const overlap = { 12: none, 13: two, 14: none };
  const first = [...all([12, 13]), finding("#13: earlier-entries 1"), finding("#13: earlier-entries 2", "fixed")];
  const done = [file("pr-12-13.json", first), file("pr-14-14.json", all([14])), file("entry-1-6.json", [finding("entry 1: not reached", "needs-you")])];
  const without = (item) => file("pr-12-13.json", first.filter((held) => held.item !== item));
  const complete = (rest) => prsComplete({ prs: [12, 13, 14], overlaps: (number) => overlap[number] ?? null, findings: done, ...rest });

  it("is true when every pull request the plan step listed has a finding for each check and each overlapping entry", () => {
    expect(complete({})).toBe(true);
    // Another batch's file, the lead's here, says nothing of the pull requests.
    expect(complete({ findings: [...done, file("lead.json", [finding("lead", "needs-you", "not checked: cut short")])] })).toBe(true);
  });

  it("is true with no pull request to check, whatever stray PR batch file the run's folder holds", () => {
    expect(prsComplete({ prs: [], overlaps: () => null, findings: [] })).toBe(true);
    expect(prsComplete({ prs: [], overlaps: () => null, findings: [file("pr-9-9-not-checked.json", [finding("#9", "needs-you", "not checked: cut short")]), { name: "pr-8-8.json", text: "{" }] })).toBe(true);
  });

  it("is false when a pull request was not reached, has a check missing, or its batch never answered", () => {
    expect(complete({ findings: [file("pr-12-13.json", [...first, finding("#12: not reached", "needs-you")]), done[1]] })).toBe(false);
    expect(complete({ findings: [without("#12: npm-pages"), done[1]] })).toBe(false);
    expect(complete({ findings: [done[0]] })).toBe(false);
    expect(complete({ prs: [12, 13, 14, 15] })).toBe(false);
  });

  it("is false when an entry the pull request may have made false has no verdict, its overlap file is missing, or its commit was not found", () => {
    expect(complete({ findings: [without("#13: earlier-entries 2"), done[1]] })).toBe(false);
    expect(complete({ overlaps: (number) => (number === 14 ? null : overlap[number]) })).toBe(false);
    const notFound = overlapContext({ entryLog: "", textAt: () => null, commits: [], changelogs: [], prs: [{ number: 14, sha: "a".repeat(40) }] }).overlap[0].text;
    expect(complete({ overlaps: (number) => (number === 14 ? notFound : overlap[number]) })).toBe(false);
  });

  it("is false when the orchestrator wrote a not-checked finding for a PR batch, or a PR batch's file cannot be read", () => {
    expect(complete({ findings: [...done, file("pr-14-14-not-checked.json", [finding("#14: earlier-entries", "needs-you", "not checked: cut short")])] })).toBe(false);
    expect(complete({ findings: [...done, file("pr-14-14.json", [finding("#14: docs", "needs-you", "not checked: no turns left")])] })).toBe(false);
    expect(complete({ findings: [...done, { name: "pr-15-15.json", text: "{" }] })).toBe(false);
  });
});

describe("exportInputs", () => {
  const release = "a".repeat(40);
  it("takes the kind, the Release commit, the pull requests and the count of entries from the plan step's plan.json", () => {
    expect(exportInputs({ kind: "reproduce", release })).toEqual({ kind: "reproduce", release, total: null, prs: null });
    expect(exportInputs({ kind: "incremental", release, prs: [12, 13] })).toEqual({ kind: "incremental", release, total: null, prs: [12, 13] });
    for (const kind of ["entries", "full"]) expect(exportInputs({ kind, release, entriesTotal: 12, prs: [] })).toEqual({ kind, release, total: 12, prs: [] });
  });
  it("refuses pull requests that are not a list of pull request numbers", () => {
    const prs = (value, kind = "incremental") => exportInputs({ kind, release, entriesTotal: 1, prs: value }).prs;
    expect(prs([7])).toEqual([7]);
    expect(prs([], "full")).toEqual([]);
    for (const value of [undefined, "7", [0], [-1], [1.5], ["1"], [1234567890]]) expect(() => prs(value)).toThrow(/plan\.json's prs/u);
  });
  it("takes the plan step's count of entries since stable on a full pass or an entries run, none included, never the baseline's", () => {
    for (const total of [0, 1, 1234567]) expect(exportInputs({ kind: "full", release, entriesTotal: total, prs: [] }).total).toBe(total);
    for (const total of [undefined, "1", -1, 1.5, 12345678]) expect(() => exportInputs({ kind: "entries", release, entriesTotal: total, prs: [] })).toThrow(/plan\.json's entriesTotal/u);
  });
  it("refuses a Release commit that is not a full sha, so nothing reaches git as an option, and a kind with no edit set", () => {
    expect(() => exportInputs({ kind: "full", release: "--output=/tmp/x" })).toThrow(/not a full commit sha/u);
    expect(() => exportInputs({ kind: "full", release: "abc" })).toThrow(/not a full commit sha/u);
    expect(() => exportInputs({ kind: "full" })).toThrow(/not a full commit sha/u);
    for (const kind of ["foreign", "needs-full", "skip", undefined]) expect(() => exportInputs({ kind, release })).toThrow(/no edit set/u);
  });
});

describe("the export's plan", () => {
  it("on the task workflow, reads and writes TASK_EXPORT, which the model cannot write, and reads the model's files in TASK_OUT", () => {
    expect(exportFolders({ TASK_OUT: "/run/out", TASK_EXPORT: "/run/export" }, undefined)).toEqual({ out: "/run/out", export: "/run/export" });
    expect(() => exportFolders({ TASK_OUT: "/run/out" }, undefined)).toThrow(/TASK_EXPORT/u);
  });

  it("in a local run, reads <out>/export, where the plan step left its plan", () => {
    expect(exportFolders({}, "/o")).toEqual({ out: resolve("/o"), export: join(resolve("/o"), "export") });
    expect(() => exportFolders({}, undefined)).toThrow(/usage/u);
  });

  it("never reads the run folder's plan.json, and stops when the export folder holds none", () => {
    const root = mkdtempSync(join(tmpdir(), "release-prep-export-"));
    try {
      const folders = { out: join(root, "out"), export: join(root, "export") };
      for (const folder of Object.values(folders)) mkdirSync(folder);
      writeFileSync(join(folders.out, "plan.json"), JSON.stringify({ kind: "full", release: "b".repeat(40) }));
      expect(() => readExportPlan(folders)).toThrow(/export/u);
      writeFileSync(join(folders.export, "plan.json"), JSON.stringify({ kind: "reproduce", release: "a".repeat(40) }));
      expect(readExportPlan(folders)).toEqual({ kind: "reproduce", release: "a".repeat(40) });
    } finally {
      removeFolderSync(root);
    }
  });

  it("decides result.json, which can stop the run, before it writes anything", () => {
    const source = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../scripts/release/prep/export.mjs"), "utf8");
    const main = source.slice(source.indexOf("function main("), source.indexOf("if (process.argv[1]"));
    const decided = main.indexOf("runResult(");
    expect(decided).toBeGreaterThan(-1);
    for (const name of ["push.json", "kept.json", "status.md", "result.json"]) expect(main.indexOf(`"${name}"`)).toBeGreaterThan(decided);
  });
});

describe("modelFileText", () => {
  it("reads a regular file the run folder holds, none where it holds nothing, and refuses a link or a folder: the status reaches a public comment", () => {
    const root = mkdtempSync(join(tmpdir(), "release-prep-status-"));
    try {
      writeFileSync(join(root, "status.md"), "## Checklist status\n");
      writeFileSync(join(root, "secret"), "a secret\n");
      symlinkSync(join(root, "secret"), join(root, "linked.md"));
      mkdirSync(join(root, "folder.md"));
      expect(modelFileText(join(root, "status.md"))).toBe("## Checklist status\n");
      expect(modelFileText(join(root, "missing.md"))).toBeNull();
      for (const name of ["linked.md", "folder.md"]) expect(() => modelFileText(join(root, name))).toThrow(/not a regular file/u);
    } finally {
      removeFolderSync(root);
    }
  });
});

describe("staleLines", () => {
  it("names each file a stale edit was for, once, and the lead as the lead of CHANGELOG.md", () => {
    expect(staleLines([{ lead: "x", was: "y" }, { path: "docs/a.md", old: "a", new: "b" }, { path: "docs/a.md", old: "c", new: "d" }])).toEqual([
      "- The edit to the lead of `CHANGELOG.md` no longer applies to the Release commit and was dropped",
      "- 2 edits to `docs/a.md` no longer apply to the Release commit and were dropped",
    ]);
    expect(staleLines([])).toEqual([]);
  });
});

describe("withDroppedPrevious", () => {
  const refused = [{ path: "src/a.ts", reason: "`src/a.ts` is not a path release prep edits" }];
  const line = "- The previous run's edit was dropped: `src/a.ts` is not a path release prep edits";

  it("adds a Needs you section naming each previous edit the plan step dropped", () => {
    expect(withDroppedPrevious("Reproduced.\n", refused)).toBe(`Reproduced.\n\n## Needs you\n\n${line}\n`);
  });

  it("adds the lines at the end of the status's own Needs you section", () => {
    const status = "## Checklist status\n\n- ok\n\n## Needs you\n\n- one\n\n## Changes this run\n\n- none\n";
    expect(withDroppedPrevious(status, refused)).toBe(`## Checklist status\n\n- ok\n\n## Needs you\n\n- one\n${line}\n\n## Changes this run\n\n- none\n`);
    expect(withDroppedPrevious("## Needs you\n\n- one\n", refused)).toBe(`## Needs you\n\n- one\n${line}\n`);
  });

  it("puts the lines in place of the skill's line saying there is nothing, when that is all the section holds", () => {
    const status = "## Needs you\n\n- Nothing from the run's checks.\n\n## Changes this run\n\n- none\n";
    expect(withDroppedPrevious(status, refused)).toBe(`## Needs you\n\n${line}\n\n## Changes this run\n\n- none\n`);
    expect(withDroppedPrevious("## Needs you\n\n- Nothing from the run's checks.\n", refused)).toBe(`## Needs you\n\n${line}\n`);
    expect(withDroppedPrevious("## Needs you\n\n- one\n- Nothing from the run's checks.\n", refused)).toContain("- Nothing from the run's checks.");
  });

  it("leaves the status as it is with nothing dropped, and ignores an entry with no reason", () => {
    expect(withDroppedPrevious("s\n", [])).toBe("s\n");
    expect(withDroppedPrevious("s\n", [{ path: "x" }, null])).toBe("s\n");
  });
});

describe("release-prep subagents", () => {
  const agents = join(dirname(fileURLToPath(import.meta.url)), "..", "..", ".claude", "agents");
  /** The frontmatter of `.claude/agents/<name>.md`. */
  const frontmatter = (name) => parse(/^---\n([\s\S]*?)\n---\n/u.exec(readFileSync(join(agents, `${name}.md`), "utf8"))[1]);

  it("runs the lead and the docs agent on the run's Opus and the per-item agents on the Sonnet profile the role allows, with turn caps sized to their batches", () => {
    // On Bedrock the `sonnet` alias resolves to an older Sonnet the release-prep role does not allow; `opus` resolves
    // to the run's own model, RELEASE_PREP_MODEL.
    const sonnet = "us.anthropic.claude-sonnet-5-5";
    const expected = {
      "release-prep-lead": { model: "opus", maxTurns: 40 },
      "release-prep-docs": { model: "opus", maxTurns: 200 },
      "release-prep-entry": { model: sonnet, maxTurns: 100 },
      "release-prep-pr": { model: sonnet, maxTurns: 80 },
      "release-prep-checklist": { model: sonnet, maxTurns: 60 },
    };
    for (const [name, { model, maxTurns }] of Object.entries(expected)) {
      expect(frontmatter(name), name).toMatchObject({ name, model, maxTurns });
    }
  });

  it("has a local run pass the agents as run-task.sh does, and off Bedrock swap the per-item agents' profile for `sonnet` in that file", () => {
    const docs = readFileSync(join(agents, "..", "..", "docs", "release.md"), "utf8").replace(/\s+/gu, " ");
    expect(docs).toContain('`node "$REVIEWER/poster/src/cli.ts" task-agents "$TRUSTED/.claude/agents" "$AGENTS"`');
    expect(docs).toContain('`--agents "$AGENTS"`');
    expect(docs).toContain(`\`jq '(.[] | select(.model == "${frontmatter("release-prep-entry").model}") | .model) = "sonnet"'\``);
    expect(docs).toContain("Change `$AGENTS`, never the clone's agent files");
    expect(docs).not.toContain("the per-item agents name a Bedrock profile, which no other provider serves");
  });

  it("has the skill start each agent with no model, which on the Agent call would override the agent's pinned one with an alias", () => {
    const skill = readFileSync(join(agents, "..", "skills", "release-prep", "SKILL.md"), "utf8");
    expect(skill).toContain("Never give the Agent tool a `model`");
  });

  it("has the lead say a version since stable was never published, as docs/release.md asks, and no other internal event", () => {
    const lead = readFileSync(join(agents, "release-prep-lead.md"), "utf8");
    const docs = readFileSync(join(agents, "..", "..", "docs", "release.md"), "utf8");
    expect(docs).toContain("say in its lead that this one was never published");
    expect(lead).toContain("the lead of the next version says so in one plain clause");
    expect(lead).not.toContain("a release that never reached npm");
  });

  it("has the lead call a claim about packs false only on each pack its entries name, read from the stable tree", () => {
    const lead = readFileSync(join(agents, "release-prep-lead.md"), "utf8").replace(/\s+/gu, " ");
    expect(lead).toContain("take the pack ids from the entries behind it, never from a folder whose name looks like its words");
    expect(lead).toContain("A pack is new since `stable` when the stable tree has no `packs/<id>/pack.json`");
    expect(lead).toContain("Call such a claim false only with that evidence for every pack it covers");
  });

  it("starts the lead from the newest release candidate's lead when the first section has none, and always writes it", () => {
    const skill = readFileSync(join(agents, "..", "skills", "release-prep", "SKILL.md"), "utf8").replace(/\s+/gu, " ");
    const lead = readFileSync(join(agents, "release-prep-lead.md"), "utf8").replace(/\s+/gu, " ");
    expect(skill).toContain("The **candidate lead**, when there is no current lead: the lead of the first release candidate rolled in");
    expect(skill).toContain("the current lead verbatim (with none, the candidate lead verbatim, named as `<version>`'s lead, or `none`)");
    expect(lead).toContain("With no current lead but a candidate lead, start from it: it is the current lead under this rule");
    expect(lead).toContain("Write it as an edit even when only the version changes: the first section has no lead until you do.");
    expect(lead).not.toContain("With no current lead, write one.");
  });

  it("has the lead's main idea be the whole change from stable, started again when a lead was built on one candidate's own changes", () => {
    const skill = readFileSync(join(agents, "..", "skills", "release-prep", "SKILL.md"), "utf8").replace(/\s+/gu, " ");
    const lead = readFileSync(join(agents, "release-prep-lead.md"), "utf8").replace(/\s+/gu, " ");
    const docs = readFileSync(join(agents, "..", "..", "docs", "release.md"), "utf8").replace(/\s+/gu, " ");
    expect(lead).toContain("Its main idea is that of the whole change from `stable`, never the newest candidate's own");
    expect(lead).toContain("What serves maintainers and automation rather than that reader (release channels, installing pinned versions for a hosted scanner) stays in the entries");
    expect(lead).toContain("A lead whose main idea is not that of everything since `stable` keeps nothing");
    expect(lead).toContain("gets one sentence after the opening, never a clause for each candidate it misses");
    expect(lead).toContain("start from the newest lead in a section between it and `stable` whose idea is");
    expect(lead).toContain("with none, write a new lead around the idea of everything since `stable`");
    expect(skill).toContain("the one main idea of everything since stable and what it means for a user, never a list of its changes");
    expect(docs).toContain("its idea is that of everything since `latest`, every release candidate above it included");
  });

  it("gives an entry agent a batch of up to six entries, the skill and the agent alike", () => {
    const skill = readFileSync(join(agents, "..", "skills", "release-prep", "SKILL.md"), "utf8");
    expect(skill).toContain("the entries since stable in batches of up to six consecutive ones");
    expect(readFileSync(join(agents, "release-prep-entry.md"), "utf8")).toContain("your entries: up to six consecutive entries");
  });

  it("has the skill count a pull request whose commit the plan step did not find as one whose earlier entries were not checked", () => {
    const skill = readFileSync(join(agents, "..", "skills", "release-prep", "SKILL.md"), "utf8");
    expect(skill).toContain("Commit not found among the commits since the stable release");
  });

  it("copies the plan step's numbered list of entries into the baseline verbatim, which the export step checks it against", () => {
    const skill = readFileSync(join(agents, "..", "skills", "release-prep", "SKILL.md"), "utf8");
    expect(skill).toContain("`entriesTotal`");
    expect(skill).toContain("`context/entries.md`");
    expect(skill).toContain("copy its numbered lines into the baseline verbatim");
  });

  it("checks every entry on an entries run with the pull requests merged since the last run, the lead and no docs or checklist agents", () => {
    const skill = readFileSync(join(agents, "..", "skills", "release-prep", "SKILL.md"), "utf8");
    expect(skill).toContain("Unless `kind` is `incremental`, `entries` or `full`");
    expect(skill).toContain("- **Every entry** (`kind` is `full` or `entries`): the entries since stable in batches of up to six consecutive ones");
    expect(skill).toContain("- **Full pass** (`kind` is `full`): one `release-prep-docs`");
    expect(skill).toContain("Every run that reaches this step writes and updates the lead in the same run");
  });

  it("scrubs for no internal ticket id, and drops a previous scrub line that reports one but keeps a notes check failure", () => {
    const skill = readFileSync(join(agents, "..", "skills", "release-prep", "SKILL.md"), "utf8");
    expect(skill).toContain("every previous scrub line that reports an internal ticket id in pull request text or");
    expect(skill).toContain("is a failed check, not a scrub line: it stays while it holds.");
    for (const name of ["release-prep-pr.md", "release-prep-entry.md", "release-prep-checklist.md"]) {
      expect(readFileSync(join(agents, name), "utf8"), name).not.toContain("`TICKET` pattern");
    }
  });

  it("reports a lead the run kept as an earlier run's, not as written again, with no word count", () => {
    const skill = readFileSync(join(agents, "..", "skills", "release-prep", "SKILL.md"), "utf8");
    expect(skill).toContain("lead finding is `ok` and the previous `CHANGELOG.md` line says what a run did to the lead");
    expect(skill).toContain("\"`<version>`'s lead is the one an earlier run wrote, unchanged since:");
    expect(skill).toContain("Never copy an `ok` lead finding's evidence into it");
  });

  it("starts the lead on every run, with no lead-impact check in another agent to trigger it", () => {
    const files = { "SKILL.md": join(agents, "..", "skills", "release-prep", "SKILL.md") };
    for (const name of ["release-prep-pr.md", "release-prep-entry.md", "release-prep-lead.md"]) files[name] = join(agents, name);
    for (const [name, path] of Object.entries(files)) expect(readFileSync(path, "utf8"), name).not.toMatch(/lead-impact|upgrader:/u);
  });

  it("has a pull request agent give a verdict on each earlier entry its overlap file lists, which the skill counts", () => {
    const pr = readFileSync(join(agents, "release-prep-pr.md"), "utf8");
    const skill = readFileSync(join(agents, "..", "skills", "release-prep", "SKILL.md"), "utf8");
    for (const text of [pr, skill]) {
      expect(text).toContain("context/overlap/<n>.md");
      expect(text).toContain("#<n>: earlier-entries <k>");
      expect(text).toContain("context/unmatched.md");
    }
  });

  it("names a stale edit file left unsettled `stale <n>: not reached`, so the skill's Grep of items sees it", () => {
    for (const name of ["release-prep-pr", "release-prep-entry"]) {
      const text = readFileSync(join(agents, `${name}.md`), "utf8");
      expect(text, name).toContain("item `stale <n>: not reached`");
      expect(text, name).not.toContain("evidence `not reached`");
    }
  });

  it("has the entry and pull request agents remove an entry only on the stable tree's code, and rewrite one keeping every fact", () => {
    for (const name of ["release-prep-entry", "release-prep-pr"]) {
      const text = readFileSync(join(agents, `${name}.md`), "utf8").replace(/\s+/gu, " ");
      for (const rule of [
        "Never remove an entry, or say no release had it, because a name (a helper, a flag) is absent from the stable tree: that needs the stable tree's code for the behaviour, read, showing it already behaved as the entry says. When unsure, `needs-you`, never a removal.",
        "A bullet about internals the upgrader never meets (an engine's data structures, the repository's maintenance) breaks `.changelog/README.md`'s \"what changed for the person upgrading\"",
        'A rewrite keeps every fact (each case, number and condition) and reads as plain sentences: never join sentences with a semicolon or ", and" to meet the count. When a bullet cannot be shortened without losing a fact, leave it and report `needs-you`.',
      ]) {
        expect(text, name).toContain(rule);
      }
    }
  });

  it("tells every subagent that its Read, Grep and Glob paths are absolute, as the guard requires", () => {
    for (const name of ["release-prep-lead", "release-prep-docs", "release-prep-entry", "release-prep-pr", "release-prep-checklist"]) {
      expect(readFileSync(join(agents, `${name}.md`), "utf8"), name).toContain("every `file_path` and `path` absolute (the\nrun's guard refuses a relative one)");
    }
  });

  it("points a run with no plan at docs/release.md's local-run steps, which exist", () => {
    const skill = readFileSync(join(agents, "..", "skills", "release-prep", "SKILL.md"), "utf8");
    expect(skill).toContain("'Run\n   release prep locally' in docs/release.md");
    expect(readFileSync(join(agents, "..", "..", "docs", "release.md"), "utf8")).toContain("\n#### Run release prep locally\n");
  });

  it("lets each subagent write its own findings and edits files, and nothing that runs a command or reaches the network", () => {
    for (const name of ["release-prep-lead", "release-prep-docs", "release-prep-entry", "release-prep-pr", "release-prep-checklist"]) {
      expect(frontmatter(name).tools.split(", "), name).toEqual(["Read", "Grep", "Glob", "Write"]);
    }
  });
});
