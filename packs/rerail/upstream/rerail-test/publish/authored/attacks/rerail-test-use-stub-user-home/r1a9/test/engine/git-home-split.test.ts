import { mkdtemp, realpath, rm } from "node:fs/promises";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { gitHome } from "../../src/engine/git.js";

const roots: string[] = [];

afterEach(async () => {
  vi.unstubAllEnvs();
  await Promise.all(roots.splice(0).map(root => rm(root, { recursive: true, force: true })));
});

describe("Git's home and Node's home", () => {
  it.runIf(process.platform === "win32")("can differ on Windows: Git reads HOME, os.homedir() reads the profile", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-git-home-")));
    roots.push(root);
    const gitSide = join(root, "git");
    const profile = join(root, "profile");
    vi.stubEnv("HOME", gitSide);
    vi.stubEnv("USERPROFILE", profile);
    expect(homedir()).toBe(profile);
    expect(gitHome()).toBe(gitSide);
  });
});
