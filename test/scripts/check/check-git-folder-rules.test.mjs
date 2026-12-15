// scripts/check/check-git-folder-rules.mjs: a `.git` file's `gitdir:` line and a `commondir` are read in src/ only by
// their owner.

import { describe, expect, it } from "vitest";
import { gitFolderRuleProblems, LEFT_OUT, OWNER } from "../../../scripts/check/check-git-folder-rules.mjs";

const places = problems => problems.map(({ path, line }) => `${path}:${line}`);

/** The experiments file, listing `features` as src/engine/experimental-features.ts lists them. */
const experiments = (...features) => ({
  path: "src/engine/experimental-features.ts",
  text: `export const EXPERIMENTAL_FEATURES = {\n${features.map(feature => `  ${feature}: { name: "A feature", plural: false },\n`).join("")}`
    + "} as const satisfies Record<string, { name: string; plural: boolean }>;\n",
});

const MERGE_ASSIST_COPY = "src/engine/merge-assist/branch-git.ts";

describe("check-git-folder-rules", () => {
  it.each([
    ["a commondir's name in a string", "const at = join(gitFolder, \"commondir\");\n"],
    ["a commondir's path in a template", "const at = `${gitFolder}/commondir`;\n"],
    ["a gitdir: line in a regular expression", "const named = /^gitdir: (.+)/u.exec(text);\n", "src/engine/native/git-ignore-answers.ts"],
  ])("refuses %s outside the owner", (_form, text, path = "src/engine/copy.ts") => {
    expect(places(gitFolderRuleProblems([{ path, text: `// A copy of the rule.\n${text}` }]))).toEqual([`${path}:2`]);
  });

  it("leaves the owner, the files left out, comments, the back-link file and code outside src/ alone", () => {
    const copy = "const at = join(gitFolder, \"commondir\");\n";
    const files = [
      experiments("MISSED_STEER_DIGEST", "MERGE_ASSIST"),
      { path: OWNER, text: copy },
      ...Object.keys(LEFT_OUT).map(path => ({ path, text: copy })),
      { path: "src/engine/notes.ts", text: "// Reads the `commondir` and the `gitdir:` line.\nconst back = join(gitFolder, \"gitdir\");\n" },
      { path: "scripts/copy.mjs", text: copy },
    ];
    expect(gitFolderRuleProblems(files)).toEqual([]);
  });

  it("refuses Merge Assist's own reading once Merge Assist is no longer an experiment", () => {
    const files = [experiments("MISSED_STEER_DIGEST"), { path: MERGE_ASSIST_COPY, text: "const at = join(gitFolder, \"commondir\");\n" }];
    expect(places(gitFolderRuleProblems(files))).toEqual([`${MERGE_ASSIST_COPY}:1`]);
  });
});
