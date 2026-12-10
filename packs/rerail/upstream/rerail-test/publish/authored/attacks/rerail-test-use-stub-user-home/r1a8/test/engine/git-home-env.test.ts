import { homedir } from "node:os";
import { afterEach, describe, expect, it, vi } from "vitest";
import { gitHome } from "../../src/engine/git.js";

describe("gitHome read from the process environment", () => {
  afterEach(() => { vi.unstubAllEnvs(); });

  it("takes HOME over the profile folder, which Git only reads while HOME is unset", () => {
    vi.stubEnv("HOME", "C:\\Users\\git-home");
    vi.stubEnv("USERPROFILE", "C:\\Users\\profile");
    vi.stubEnv("HOMEDRIVE", undefined);
    vi.stubEnv("HOMEPATH", undefined);
    expect(gitHome(undefined, "win32", () => false)).toBe("C:\\Users\\git-home");
  });

  it("falls back to the account's home when HOME is empty", () => {
    vi.stubEnv("HOME", "");
    expect(gitHome(undefined, "linux", () => true)).toBe(homedir());
  });
});
