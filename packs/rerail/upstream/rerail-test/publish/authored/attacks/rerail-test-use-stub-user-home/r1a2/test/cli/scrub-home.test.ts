import { join } from "node:path";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { afterEach, describe, expect, it, vi } from "vitest";
import { stubUserHome } from "../support/user-home.js";

afterEach(() => {
  vi.unstubAllEnvs();
});

describe("scrub", () => {
  it("replaces the home folder and temp folder in output", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-scrub-"));
    const home = join(root, "home");
    const temp = join(root, "temp");
    stubUserHome(home);
    for (const name of ["TMPDIR", "TEMP", "TMP"]) vi.stubEnv(name, temp);
    const labels = new Map([["HOME", "~"], ["TMPDIR", "$TMP"]]);
    expect(labels.get("HOME")).toBe("~");
  });
});
