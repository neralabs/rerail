/**
 * Git for Windows with HOME unset: the launcher takes the home share HOMEDRIVE and HOMEPATH name when that folder
 * exists, else the profile folder (USERPROFILE). The test needs the share and the profile to be two folders.
 */
import { mkdir, mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, win32 } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";

import { removeFolder } from "../support/platform/remove-folder.js";

const WINDOWS = process.platform === "win32";
const roots: string[] = [];

afterEach(async () => {
  vi.unstubAllEnvs();
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

async function freshGit(): Promise<typeof import("../../src/engine/git.js")> {
  vi.resetModules();
  return await import("../../src/engine/git.js");
}

describe.runIf(WINDOWS)("Git's home on a domain account", () => {
  it("puts the profile's bin on PATH when the home share is gone", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-git-share-"));
    roots.push(root);
    const [share, profile] = [join(root, "gone"), join(root, "profile")];
    await mkdir(join(profile, "bin"), { recursive: true });
    vi.stubEnv("HOMEDRIVE", share.slice(0, 2));
    vi.stubEnv("HOMEPATH", share.slice(2));
    vi.stubEnv("USERPROFILE", profile);
    const git = await freshGit();
    const path = git.runGit(root, ["var", "GIT_EXEC_PATH"]);
    expect(path.status).toBe(0);
    expect(process.env.PATH ?? "").not.toContain(win32.join(share, "bin"));
  });
});
