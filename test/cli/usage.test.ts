import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, describe, expect, it } from "vitest";
import { usageLines } from "../../src/cli/index.js";
import { PACKAGE_ROOT } from "../../src/engine/index.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";

describe("rerail help", () => {
  const home = mkdtempSync(join(tmpdir(), "rerail-usage-"));
  afterAll(() => removeFolderSync(home));

  it("names the running version as the release that leaves out features in internal testing", () => {
    const { version } = JSON.parse(readFileSync(join(PACKAGE_ROOT, "package.json"), "utf8")) as { version: string };
    const usage = execFileSync(process.execPath, ["--import", "tsx", join(PACKAGE_ROOT, "src/cli/cli.ts"), "--rerail-managed-child", "help"], {
      cwd: PACKAGE_ROOT,
      encoding: "utf8",
      env: { ...process.env, RERAIL_HOME: home },
    });
    expect(usage).toContain(`[Internal testing] Not part of the ${version} release:`);
  }, 60_000);
});

describe("usageLines", () => {
  it("lists each usage line once, starting with rerail", () => {
    const lines = usageLines();
    expect(lines).toContain("rerail status");
    expect(lines).toContain("rerail daemon stop");
    expect(lines).toContain("rerail rules move [--repo <dir>] [--rule <id>] [--remove-local [--force]] [--all] [--no-prompt]");
    expect(lines.some(line => line.includes("rerail rules migrate"))).toBe(false);
    expect(lines.every(line => line.startsWith("rerail "))).toBe(true);
    expect(new Set(lines).size).toBe(lines.length);
  });
});
