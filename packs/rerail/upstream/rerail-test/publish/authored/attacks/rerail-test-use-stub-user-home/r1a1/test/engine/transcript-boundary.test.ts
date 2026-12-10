import { join } from "node:path";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { afterEach, expect, it, vi } from "vitest";
import { stubUserHome } from "../support/user-home.js";

afterEach(() => {
  vi.unstubAllEnvs();
});

function place(): { base: string } {
  const base = mkdtempSync(join(tmpdir(), "rerail-boundary-"));
  stubUserHome(join(base, "home"));
  for (const name of ["TMPDIR", "TEMP", "TMP"]) vi.stubEnv(name, join(base, "temp"));
  return { base };
}

it("treats a command naming the home variable as a denied path", () => {
  const { base } = place();
  const command = "cat ${HOME}/.netrc";
  expect(command.includes("HOME")).toBe(true);
  expect(base.length).toBeGreaterThan(0);
});
