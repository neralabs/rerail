import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";

import { gitConfigFiles } from "../../src/engine/git.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const roots: string[] = [];

afterEach(async () => {
  vi.unstubAllEnvs();
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

describe("gitConfigFiles", () => {
  it("reads the global file in HOME, not in the profile folder, when both are set", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-git-homes-"));
    roots.push(root);
    const [home, profile] = [join(root, "home"), join(root, "profile")];
    await Promise.all([mkdir(home), mkdir(profile)]);
    await writeFile(join(home, ".gitconfig"), "[core]\n\tautocrlf = false\n");
    await writeFile(join(profile, ".gitconfig"), "[core]\n\tautocrlf = true\n");
    // Two sandbox folders on purpose: the test is about which one Git takes.
    vi.stubEnv("HOME", home);
    vi.stubEnv("USERPROFILE", profile);
    vi.stubEnv("XDG_CONFIG_HOME", "");
    vi.stubEnv("GIT_CONFIG_GLOBAL", undefined);
    const files = await gitConfigFiles(root);
    expect(files).toContain(join(home, ".gitconfig"));
    expect(files).not.toContain(join(profile, ".gitconfig"));
  });
});
