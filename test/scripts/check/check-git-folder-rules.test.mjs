// Git's folder rules belong to one module, including the choice between a .git file and a folder.
import { describe, expect, it } from "vitest";
import { gitFolderRuleProblems, OWNER } from "../../../scripts/check/check-git-folder-rules.mjs";

const places = problems => problems.map(({ path, line }) => `${path}:${line}`);

describe("check-git-folder-rules", () => {
  it.each([
    ["a commondir's name in a string", "const at = join(gitFolder, \"commondir\");\n"],
    ["a commondir's path in a template", "const at = `${gitFolder}/commondir`;\n"],
    ["a gitdir: line in a regular expression", "const named = /^gitdir: (.+)/u.exec(text);\n", "src/engine/native/git-ignore-answers.ts"],
    ["another test of the entry beside the backfill", "const file = lstatSync(join(root, '.git')).isFile();", "src/engine/storage/migrations.ts"],
    ["an unfollowed entry through a local name", "const entry = join(root, '.git'); const stats = fs.lstatSync(entry); if (stats.isFile()) read(entry);"],
    ["the common folder guessed from a directory", "const dot = `${root}/.git`; return (await lstat(dot)).isDirectory() ? realpath(dot) : undefined;"],
  ])("refuses %s outside the owner", (_form, text, path = "src/engine/copy.ts") => {
    expect(places(gitFolderRuleProblems([{ path, text: `// A copy of the rule.\n${text}` }]))).toEqual([`${path}:2`]);
  });

  it("allows the owner, existence checks, comments, the back-link file and code outside src/", () => {
    const copy = "const at = join(gitFolder, \"commondir\");\n";
    expect(gitFolderRuleProblems([
      { path: OWNER, text: copy },
      { path: "src/engine/notes.ts", text: "// Reads the `commondir` and the `gitdir:` line.\nconst back = join(gitFolder, 'gitdir');\n" },
      { path: "src/engine/present.ts", text: "return lstatSync(join(root, '.git'), { throwIfNoEntry: false }) !== undefined;" },
      { path: "scripts/copy.mjs", text: copy },
    ])).toEqual([]);
  });

  it("checks Merge Assist even while it is an experiment: every dashboard stream reads the stamp", () => {
    const path = "src/engine/merge-assist/branch-git.ts";
    const files = [
      { path: "src/engine/experimental-features.ts", text: "export const EXPERIMENTAL_FEATURES = { MERGE_ASSIST: {} };" },
      { path, text: "const at = join(gitFolder, 'commondir');" },
    ];
    expect(places(gitFolderRuleProblems(files))).toEqual([`${path}:1`]);
  });
});
