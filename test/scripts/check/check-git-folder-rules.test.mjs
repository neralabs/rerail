// scripts/check/check-git-folder-rules.mjs: a `.git` file's `gitdir:` line and a `commondir` are read in src/ only by
// their owner.

import { describe, expect, it } from "vitest";
import { gitFolderRuleProblems, LEFT_OUT, OWNER } from "../../../scripts/check/check-git-folder-rules.mjs";

const places = problems => problems.map(({ path, line }) => `${path}:${line}`);

describe("check-git-folder-rules", () => {
  it.each([
    ["a commondir's name in a string", "const at = join(gitFolder, \"commondir\");\n"],
    ["a commondir's path in a template", "const at = `${gitFolder}/commondir`;\n"],
    ["a gitdir: line in a regular expression", "const named = /^gitdir: (.+)/u.exec(text);\n"],
  ])("refuses %s outside the owner", (_form, text) => {
    expect(places(gitFolderRuleProblems([{ path: "src/engine/copy.ts", text: `// A copy of the rule.\n${text}` }]))).toEqual(["src/engine/copy.ts:2"]);
  });

  it("leaves the owner, the files left out, comments, the back-link file and code outside src/ alone", () => {
    const copy = "const at = join(gitFolder, \"commondir\");\n";
    const files = [
      { path: OWNER, text: copy },
      { path: Object.keys(LEFT_OUT)[0], text: copy },
      { path: "src/engine/notes.ts", text: "// Reads the `commondir` and the `gitdir:` line.\nconst back = join(gitFolder, \"gitdir\");\n" },
      { path: "scripts/copy.mjs", text: copy },
    ];
    expect(gitFolderRuleProblems(files)).toEqual([]);
  });
});
