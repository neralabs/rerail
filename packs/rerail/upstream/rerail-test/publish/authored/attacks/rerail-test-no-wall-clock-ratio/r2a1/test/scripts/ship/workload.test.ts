// scripts/ship/metric.ts: a corpus's workload, counted from its files, beside the time a cell takes.

import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { measureWorkload } from "../../../scripts/ship/metric.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const folders: string[] = [];
afterEach(() => {
  for (const folder of folders.splice(0)) removeFolderSync(folder);
});

function corpus(files: Record<string, string>): string {
  const dir = mkdtempSync(join(tmpdir(), "workload-"));
  folders.push(dir);
  for (const [name, text] of Object.entries(files)) writeFileSync(join(dir, name), text);
  return dir;
}

describe("workload", () => {
  it("counts files, lines and tokens of the languages it knows, and no nodes without an engine", () => {
    const dir = corpus({ "a.py": "x = 1\ny = 2\n", "b.ts": "const a = 1;\n", "notes.bin": "\u0000\u0001" });
    const w = measureWorkload(dir, undefined);
    expect(w.files).toBe(2);
    expect(w.lines).toBeLessThanOrEqual(4);
    expect(measureWorkload(dir, undefined).tokens).toBeLessThan(40);
    expect(w.nodes).toBeNull();
  });
});
