// What the release-prep model step reads and may run (docs/release.md, "Release pull request"): the context the plan
// step precomputes for it, the notes check it runs on its edits, the path rule apply.mjs keeps, and the guard every
// tool call of the session passes first.

import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { parse } from "yaml";
import { removeFolderSync } from "../support/platform/remove-folder.ts";
import { outsideRunFolder } from "../../scripts/release/prep/apply.mjs";
import { exportInputs, withDroppedPrevious } from "../../scripts/release/prep/export.mjs";
import { capped, commitList, firstParentCommits, prContext, shippingLines } from "../../scripts/release/prep/context.mjs";
import { LEAD_WORDS, leadWords, notesCheck, notesRefusals } from "../../scripts/release/prep/notes-check.mjs";
import { toolRefusal, within } from "../../scripts/release/prep/tool-guard.mjs";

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
});

describe("toolRefusal", () => {
  const roots = { workspace: "/w/repo", out: "/t/out", stable: "/t/stable", trusted: "/t/trusted" };
  const refusal = (tool, input) => toolRefusal({ tool, input, roots, real: (path) => path });
  const bash = (command) => refusal("Bash", { command });
  const sha = "a".repeat(40);

  it("lets through exactly the three scripts, from the trusted copy, with plain arguments", () => {
    expect(bash("node /t/trusted/scripts/release/prep/apply.mjs /t/out/edits/pr-12.json /t/out/undo/pr-12.json")).toBeNull();
    expect(bash("node /t/trusted/scripts/release/prep/apply.mjs /t/out/undo/pr-12.json")).toBeNull();
    expect(bash(`node /t/trusted/scripts/release/prep/notes-check.mjs ${sha}`)).toBeNull();
    expect(bash(`node /t/trusted/scripts/release/core-changelog-check.mjs ${sha} /w/repo`)).toBeNull();
  });

  it("refuses every other command, a script from the work tree, and arguments that leave the run's folder or carry shell syntax", () => {
    for (const command of [
      "echo $AWS_BEARER_TOKEN_BEDROCK",
      "cat /proc/self/environ",
      "git log -1",
      "node -e 1",
      "node scripts/release/prep/apply.mjs /t/out/edits/a.json",
      "node /t/trusted/scripts/release/prep/apply.mjs /t/out/../etc/a.json",
      "node /t/trusted/scripts/release/prep/apply.mjs /w/repo/a.json",
      "node /t/trusted/scripts/release/prep/apply.mjs /t/out/edits/a.txt",
      "node /t/trusted/scripts/release/prep/apply.mjs /t/out/a.json /t/out/b.json /t/out/c.json",
      "node /t/trusted/scripts/release/prep/apply.mjs /t/out/context/a.json",
      "node /t/trusted/scripts/release/prep/apply.mjs /t/out/edits/a.json /t/out/plan.json",
      "node /t/trusted/scripts/release/prep/apply.mjs /t/out/edits/a.json /t/out/edits/b.json",
      "node /t/trusted/scripts/release/prep/apply.mjs /t/out/a.json; echo x",
      "node /t/trusted/scripts/release/prep/apply.mjs /t/out/a.json > /t/out/b.json",
      "node /t/trusted/scripts/release/prep/apply.mjs  /t/out/a.json",
      `node /t/trusted/scripts/release/prep/notes-check.mjs --output=/x`,
      `node /t/trusted/scripts/release/core-changelog-check.mjs ${sha} /t/stable`,
      `node /t/trusted/scripts/release/core-changelog-check.mjs ${sha}`,
      `node /t/trusted/scripts/release/prep/notes-check.mjs ${sha}\nid`,
    ]) {
      expect(bash(command), command).not.toBeNull();
    }
  });

  it("lets the file tools read the work tree, the run's folder and the stable tree, and nothing else", () => {
    expect(refusal("Read", { file_path: "/w/repo/README.md" })).toBeNull();
    expect(refusal("Read", { file_path: "/t/out/plan.json" })).toBeNull();
    expect(refusal("Read", { file_path: "/t/stable/docs/a.md" })).toBeNull();
    expect(refusal("Read", { file_path: "/proc/self/environ" })).not.toBeNull();
    expect(refusal("Read", { file_path: "/w/repo/../other/x" })).not.toBeNull();
    expect(refusal("Read", { file_path: "/t/trusted/scripts/x.mjs" })).not.toBeNull();
    expect(refusal("Grep", { pattern: "x" })).toBeNull();
    expect(refusal("Grep", { pattern: "x", path: "/t/out/context" })).toBeNull();
    expect(refusal("Grep", { pattern: "x", path: "/home/runner" })).not.toBeNull();
    expect(refusal("Grep", { pattern: "x", glob: "/proc/**" })).not.toBeNull();
    expect(refusal("Glob", { pattern: "docs/**/*.md" })).toBeNull();
    expect(refusal("Glob", { pattern: "/proc/*/environ" })).not.toBeNull();
    expect(refusal("Glob", { pattern: "../../**" })).not.toBeNull();
  });

  it("lets the file tools write only the model's own files in the run's folder: the tree is changed only through apply.mjs", () => {
    for (const path of ["edits/pr-12.json", "findings/pr-12.json", "undo/pr-12.json", "stale/1.json", "status.md", "baseline.md"]) {
      expect(refusal("Write", { file_path: `/t/out/${path}` }), path).toBeNull();
    }
    expect(refusal("Edit", { file_path: "/t/out/status.md" })).toBeNull();
    // What the plan step wrote, which the steps after the model read, stays as it wrote it.
    for (const path of ["plan.json", "context/x", "context/prs/12.json", "previous-status.md", "edits", "findingsx/a.json"]) {
      expect(refusal("Write", { file_path: `/t/out/${path}` }), path).not.toBeNull();
    }
    expect(refusal("Write", { file_path: "/w/repo/CHANGELOG.md" })).not.toBeNull();
    // The trusted copy is a working directory of the session, so the guard is what keeps it as it was checked out.
    for (const path of ["/t/trusted/scripts/release/prep/apply.mjs", "/t/trusted/scripts/release/prep/tool-guard-hook.mjs", "/t/trusted/node_modules/semver/index.js", "/t/trusted/new.mjs"]) {
      expect(refusal("Edit", { file_path: path }), path).not.toBeNull();
      expect(refusal("Write", { file_path: path }), path).not.toBeNull();
      expect(refusal("Read", { file_path: path }), path).not.toBeNull();
    }
    expect(refusal("NotebookEdit", { notebook_path: "/w/repo/a.ipynb" })).not.toBeNull();
  });

  it("lets a subagent's call write only its findings and edits files, and the orchestrator's its own files as before", () => {
    const subagent = (tool, path) => toolRefusal({ tool, input: { file_path: path }, roots, real: (p) => p, subagent: true });
    for (const path of ["findings/entry-1-6.json", "edits/entry-1-6.json"]) {
      expect(subagent("Write", `/t/out/${path}`), path).toBeNull();
      expect(subagent("Edit", `/t/out/${path}`), path).toBeNull();
    }
    for (const path of ["status.md", "baseline.md", "undo/pr-12-12.json", "stale/1.json", "plan.json", "findings", "edits"]) {
      expect(subagent("Write", `/t/out/${path}`), path).not.toBeNull();
      expect(subagent("Edit", `/t/out/${path}`), path).not.toBeNull();
    }
    expect(subagent("Write", "/w/repo/CHANGELOG.md")).not.toBeNull();
    for (const path of ["status.md", "baseline.md", "undo/pr-12-12.json", "stale/1.json"]) expect(refusal("Write", { file_path: `/t/out/${path}` }), path).toBeNull();
  });

  it("refuses a path the tool would read differently than the guard: home-relative, with a variable, or relative", () => {
    for (const path of ["~/x", "~root/x", "$HOME/x", "/w/repo/$HOME", "x", "./docs/a.md", "docs/a.md"]) {
      for (const [tool, input] of [["Read", { file_path: path }], ["Write", { file_path: path }], ["Edit", { file_path: path }], ["Grep", { pattern: "x", path }], ["Glob", { pattern: "*.md", path }]]) {
        expect(refusal(tool, input), `${tool} ${path}`).not.toBeNull();
      }
    }
    for (const pattern of ["~/x/*", "~root/*", "$HOME/*", "docs/$X/*"]) {
      expect(refusal("Glob", { pattern }), pattern).not.toBeNull();
      expect(refusal("Grep", { pattern: "x", glob: pattern }), pattern).not.toBeNull();
    }
  });

  it("lets an absolute path inside each allowed root through", () => {
    for (const path of ["/w/repo/docs/a.md", "/t/out/context/commits.md", "/t/stable/README.md"]) {
      expect(refusal("Read", { file_path: path }), path).toBeNull();
      expect(refusal("Grep", { pattern: "x", path }), path).toBeNull();
      expect(refusal("Glob", { pattern: "*.md", path }), path).toBeNull();
    }
    expect(refusal("Write", { file_path: "/t/out/findings/a.json" })).toBeNull();
  });

  it("refuses the network tools and every tool it does not know, and lets the ones that run nothing through", () => {
    for (const tool of ["WebFetch", "WebSearch", "BashOutput", "Monitor", "mcp__x__y", "PowerShell"]) expect(refusal(tool, {}), tool).not.toBeNull();
    for (const tool of ["Agent", "Task", "SendMessage", "ToolSearch", "TodoWrite", "Skill"]) expect(refusal(tool, { prompt: "x" }), tool).toBeNull();
  });

  it("refuses everything when a root is unset, so a guard started without its environment fails closed", () => {
    expect(toolRefusal({ tool: "Read", input: { file_path: "/w/repo/a" }, roots: { ...roots, out: "" }, real: (path) => path })).not.toBeNull();
  });
});

describe("within", () => {
  it("is true for the root and paths under it, never for a sibling that shares its prefix", () => {
    expect(within("/t/out", "/t/out")).toBe(true);
    expect(within("/t/out/a", "/t/out")).toBe(true);
    expect(within("/t/outside", "/t/out")).toBe(false);
    expect(within("/t/out/a", "")).toBe(false);
  });
});

describe("outsideRunFolder", () => {
  it("names the first file outside the run's folder, `..` resolved, and none without a folder", () => {
    expect(outsideRunFolder(["/t/out/edits/a.json", "/t/out/undo/a.json"], "/t/out")).toBeUndefined();
    expect(outsideRunFolder(["/t/out/edits/a.json", "/t/out/../env"], "/t/out")).toBe("/t/out/../env");
    expect(outsideRunFolder(["/anywhere.json"], undefined)).toBeUndefined();
  });
});

describe("exportInputs", () => {
  const release = "a".repeat(40);
  it("takes the kind and the Release commit from the plan step's outputs", () => {
    expect(exportInputs({ RELEASE_PREP_KIND: "incremental", RELEASE_PREP_RELEASE: release })).toEqual({ kind: "incremental", release });
  });
  it("refuses a Release commit that is not a full sha, so nothing the model wrote reaches git as an option, and a kind with no edit set", () => {
    expect(() => exportInputs({ RELEASE_PREP_KIND: "full", RELEASE_PREP_RELEASE: "--output=/tmp/x" })).toThrow(/not a full commit sha/u);
    expect(() => exportInputs({ RELEASE_PREP_KIND: "full", RELEASE_PREP_RELEASE: "abc" })).toThrow(/not a full commit sha/u);
    expect(() => exportInputs({ RELEASE_PREP_KIND: "full" })).toThrow(/not a full commit sha/u);
    expect(() => exportInputs({ RELEASE_PREP_KIND: "foreign", RELEASE_PREP_RELEASE: release })).toThrow(/no edit set/u);
  });
  it("exports for no run that needs a full pass", () => {
    expect(() => exportInputs({ RELEASE_PREP_KIND: "needs-full", RELEASE_PREP_RELEASE: release })).toThrow(/no edit set/u);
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

  it("runs the lead and the docs agent on Opus and the per-item agents on Sonnet, with turn caps sized to their batches", () => {
    const expected = {
      "release-prep-lead": { model: "opus", maxTurns: 40 },
      "release-prep-docs": { model: "opus", maxTurns: 80 },
      "release-prep-entry": { model: "sonnet", maxTurns: 100 },
      "release-prep-pr": { model: "sonnet", maxTurns: 80 },
      "release-prep-checklist": { model: "sonnet", maxTurns: 60 },
    };
    for (const [name, { model, maxTurns }] of Object.entries(expected)) {
      expect(frontmatter(name), name).toMatchObject({ name, model, maxTurns });
    }
  });

  it("gives an entry agent a batch of up to six entries, the skill and the agent alike", () => {
    const skill = readFileSync(join(agents, "..", "skills", "release-prep", "SKILL.md"), "utf8");
    expect(skill).toContain("the entries since stable in batches of up to six consecutive ones");
    expect(readFileSync(join(agents, "release-prep-entry.md"), "utf8")).toContain("your entries: up to six consecutive entries");
  });

  it("lets each subagent write its own findings and edits files, and nothing that runs a command or reaches the network", () => {
    for (const name of ["release-prep-lead", "release-prep-docs", "release-prep-entry", "release-prep-pr", "release-prep-checklist"]) {
      expect(frontmatter(name).tools.split(", "), name).toEqual(["Read", "Grep", "Glob", "Write"]);
    }
  });
});

describe("tool-guard-hook.mjs", () => {
  const prep = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "scripts", "release", "prep");
  /** Runs the hook from `script` on the hook input `input`, with the roots in a scratch folder; returns its exit code. */
  function hook(script, input, folder) {
    const env = { ...process.env, RELEASE_PREP_WORKSPACE: join(folder, "ws"), RELEASE_PREP_OUT: join(folder, "out"), RELEASE_PREP_TRUSTED: join(folder, "trusted") };
    return spawnSync(process.execPath, [script], { input: JSON.stringify(input), env, encoding: "utf8" }).status;
  }

  it("decides when it is started through a symbolic link: a refused call exits 2, an allowed one 0", () => {
    const folder = mkdtempSync(join(tmpdir(), "release-prep-guard-"));
    try {
      for (const name of ["ws", "out", "trusted"]) mkdirSync(join(folder, name));
      symlinkSync(prep, join(folder, "linked"));
      const script = join(folder, "linked", "tool-guard-hook.mjs");
      expect(hook(script, { tool_name: "Bash", tool_input: { command: "echo $AWS_BEARER_TOKEN_BEDROCK" } }, folder)).toBe(2);
      expect(hook(script, { tool_name: "Read", tool_input: { file_path: "/proc/self/environ" } }, folder)).toBe(2);
      expect(hook(script, { tool_name: "Write", tool_input: { file_path: join(folder, "out", "status.md") } }, folder)).toBe(0);
      // A subagent's call, which names its agent, writes only findings/ and edits/.
      expect(hook(script, { agent_id: "a1", tool_name: "Write", tool_input: { file_path: join(folder, "out", "status.md") } }, folder)).toBe(2);
      expect(hook(script, { agent_id: "a1", tool_name: "Write", tool_input: { file_path: join(folder, "out", "findings", "pr-1-1.json") } }, folder)).toBe(0);
      expect(hook(script, "not the hook's input", folder)).toBe(2);
    } finally {
      removeFolderSync(folder);
    }
  });
});
