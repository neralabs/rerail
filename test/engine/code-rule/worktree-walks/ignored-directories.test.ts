import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { IGNORED_DIRECTORIES_DATA_PATH, renderIgnoredDirectoriesData } from "../../../../scripts/generate/walk/ignored-directories.js";
import { IGNORED_DIRECTORIES } from "../../../../src/engine/code-rule/ignored-directories.js";

const DSL_REFERENCE_PATH = resolve(import.meta.dirname, "../../../../docs/code-rule-dsl-reference.html");

describe("the ignored directories", () => {
  it("are the engine's: its generated list is the host's (npm run generate:ignored-directories)", () => {
    expect(readFileSync(IGNORED_DIRECTORIES_DATA_PATH, "utf8")).toBe(renderIgnoredDirectoriesData());
  });

  it("match the canonical list in docs/code-rule-dsl-reference.html#files-read", () => {
    const html = readFileSync(DSL_REFERENCE_PATH, "utf8");
    const section = /<dt id="files-read">Files<\/dt><dd>[\s\S]*?<\/dd>/u.exec(html)?.[0];
    const foldersItem = section === undefined ? undefined : /<li>folders ([\s\S]*?), and what Git ignores/u.exec(section)?.[1];
    expect(foldersItem).toBeDefined();
    const names = [...foldersItem!.matchAll(/<code>([^<]+)<\/code>/gu)].map(([, name]) => name);
    expect(names).toEqual([...IGNORED_DIRECTORIES]);
  });
});
