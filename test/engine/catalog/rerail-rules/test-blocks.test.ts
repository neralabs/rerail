/**
 * The `.test` blocks of a `.rerail` file that read a fixture file that is not there (`test-blocks.ts`), which
 * `rules add` and `rules test` leave out while they run the rest.
 */
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { skippedTests } from "../../../../src/engine/catalog/rerail-rules/test-blocks.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";

const folders: string[] = [];
afterEach(() => {
  for (const folder of folders.splice(0)) removeFolderSync(folder);
});

/** A folder holding `cases/here.py`, and no `cases/gone.py`. */
function folder(): string {
  const made = mkdtempSync(join(tmpdir(), "rerail-test-blocks-"));
  folders.push(made);
  mkdirSync(join(made, "cases"));
  writeFileSync(join(made, "cases", "here.py"), "x = 1\n");
  return made;
}

const RULE = [
  '.policy "t" revision 1',
  ".fixtures shared",
  '    .fixture "lib.py" from "cases/gone.py"',
  ".end",
  ".test inline",
  '    .fixture "a.py" ```',
  "        .end",
  "        print(1)",
  "        ```",
  ".end",
  ".test reads_here",
  '    .fixture "a.py" from "cases/here.py"',
  ".end",
  ".test reads_gone",
  '    .fixture "a.py" from "cases/gone.py"',
  ".end",
  ".test uses_shared uses shared",
  ".end",
  "",
].join("\n");

describe("the tests of a .rerail file that read a fixture file that is not there", () => {
  it("are those that read one, directly or through a fixture set, and the rest keep their lines, their fixtures made absolute", () => {
    const at = folder();

    const skipped = skippedTests(RULE, at);

    expect(skipped).toMatchObject({ tests: ["reads_gone", "uses_shared"], of: 4, missing: ["cases/gone.py"] });
    const rest = skipped!.rest!.split("\n");
    expect(rest).toHaveLength(RULE.split("\n").length);
    // The fixture set that reads the missing file and the two tests are blank; the fenced `.end` ends no block.
    expect(rest.slice(1, 4)).toEqual(["", "", ""]);
    expect(rest.slice(4, 10)).toEqual(RULE.split("\n").slice(4, 10));
    expect(rest[11]).toBe(`    .fixture "a.py" from ${JSON.stringify(resolve(at, "cases/here.py"))}`);
    expect(rest.slice(13, 18)).toEqual(["", "", "", "", ""]);
  });

  it("are none where every fixture file is there, and all, with nothing left to run, where every test reads a missing one", () => {
    const at = folder();

    expect(skippedTests(RULE.replaceAll("cases/gone.py", "cases/here.py"), at)).toBeUndefined();
    const all = skippedTests('.test only\n    .fixture "a.py" from "cases/gone.py"\n.end\n', at);
    expect(all).toEqual({ tests: ["only"], of: 1, missing: ["cases/gone.py"], rest: undefined });
  });
});
