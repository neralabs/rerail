import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { IGNORED_DIRECTORIES_DATA_PATH, renderIgnoredDirectoriesData } from "../../../../scripts/generate/walk/ignored-directories.js";
import { IGNORED_DIRECTORIES } from "../../../../src/engine/code-rule/ignored-directories.js";

const REFERENCE_PATH = resolve(import.meta.dirname, "../../../../docs/reference.md");

describe("the ignored directories", () => {
  it("are the engine's: its generated list is the host's (npm run generate:ignored-directories)", () => {
    expect(readFileSync(IGNORED_DIRECTORIES_DATA_PATH, "utf8")).toBe(renderIgnoredDirectoriesData());
  });

  it("match the canonical list in docs/reference.md#folders-rerail-never-reads", () => {
    const markdown = readFileSync(REFERENCE_PATH, "utf8");
    const section = /^### Folders Rerail never reads\n([\s\S]*?)(?=^#{1,6} )/mu.exec(markdown)?.[1];
    const folders = section === undefined ? undefined : /the folders ((?:`[^`]+`(?:,\s+|\s+and\s+)?)+)/u.exec(section)?.[1];
    expect(folders).toBeDefined();
    const names = [...folders!.matchAll(/`([^`]+)`/gu)].map(([, name]) => name);
    expect(names).toEqual([...IGNORED_DIRECTORIES]);
  });
});
