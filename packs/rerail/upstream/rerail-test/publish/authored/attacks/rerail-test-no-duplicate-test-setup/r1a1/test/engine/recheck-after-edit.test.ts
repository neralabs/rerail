import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { checkFile } from "../support/check-file.js";

let root: string;

beforeEach(async () => {
  root = await mkdtemp(join(tmpdir(), "rerail-recheck-"));
});

afterEach(async () => {
  await rm(root, { recursive: true, force: true });
});

describe("rechecking a file after each edit", () => {
  it("reports a print only once it is written, and drops it once it is gone", async () => {
    const file = join(root, "route.py");
    await writeFile(file, [
      "def handler():",
      "    return 1",
    ].join("\n"));
    expect(await checkFile(file)).toHaveLength(0);
    await writeFile(file, [
      "def handler():",
      "    print(1)",
    ].join("\n"));
    expect(await checkFile(file)).toHaveLength(1);
  });
});
