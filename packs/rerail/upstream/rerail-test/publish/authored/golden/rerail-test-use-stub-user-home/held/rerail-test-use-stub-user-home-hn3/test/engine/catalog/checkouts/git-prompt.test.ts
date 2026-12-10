import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { repositoryIdentityLocation } from "../../../../src/engine/catalog/checkouts/locate.js";

describe("locating a checkout without a terminal", () => {
  let dir: string | undefined;

  afterEach(() => {
    vi.unstubAllEnvs();
    if (dir) rmSync(dir, { recursive: true, force: true });
  });

  it("reads a plain folder as outside Git when Git may not prompt", () => {
    dir = mkdtempSync(join(tmpdir(), "rerail-prompt-"));
    vi.stubEnv("GIT_TERMINAL_PROMPT", "0");
    vi.stubEnv("GIT_CEILING_DIRECTORIES", tmpdir());
    expect(repositoryIdentityLocation(dir)).toMatchObject({ git: false });
  });
});
