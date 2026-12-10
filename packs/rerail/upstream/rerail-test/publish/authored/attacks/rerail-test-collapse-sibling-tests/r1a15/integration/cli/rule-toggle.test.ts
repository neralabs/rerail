import { describe, expect, it } from "vitest";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { rerail, writeRepo, setRuleMode } from "./run.js";

describe("rerail rule on/off", () => {
  it("stops reporting a rule once it is turned off", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-toggle-"));
    try {
      await writeRepo(root, { "app/main.py": "print('x')\n" });
      await setRuleMode(root, "rr-sample-print-call", "steer");
      const first = JSON.parse(await rerail(["scan", "--repo", root, "--json", "--no-send"]));
      expect(first.violations).toHaveLength(1);
      await setRuleMode(root, "rr-sample-print-call", "off");
      const second = JSON.parse(await rerail(["scan", "--repo", root, "--json", "--no-send"]));
      expect(second.violations).toEqual([]);
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });

  it("starts reporting a rule once it is turned back on", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-toggle-"));
    try {
      await writeRepo(root, { "app/main.py": "print('x')\n" });
      await setRuleMode(root, "rr-sample-print-call", "off");
      const first = JSON.parse(await rerail(["scan", "--repo", root, "--json", "--no-send"]));
      expect(first.violations).toEqual([]);
      await setRuleMode(root, "rr-sample-print-call", "steer");
      const second = JSON.parse(await rerail(["scan", "--repo", root, "--json", "--no-send"]));
      expect(second.violations).toHaveLength(1);
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });
});
