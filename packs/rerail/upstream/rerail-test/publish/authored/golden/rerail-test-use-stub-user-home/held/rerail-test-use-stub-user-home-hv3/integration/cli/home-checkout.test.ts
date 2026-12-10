import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { runCli } from "../support/run-cli.js";

describe("rerail record in the home folder", () => {
  const saved = { ...process.env };
  let folder: string | undefined;

  afterEach(() => {
    process.env = { ...saved };
    if (folder) rmSync(folder, { recursive: true, force: true });
  });

  it("prints the home refusal and exits non-zero", async () => {
    folder = mkdtempSync(join(tmpdir(), "rerail-cli-home-"));
    process.env.HOME = folder;
    process.env["USERPROFILE"] = folder;
    const result = await runCli(["record", folder]);
    expect(result.code).not.toBe(0);
    expect(result.stderr).toMatch(/home folder/u);
  });
});
