import { existsSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";

import { removeFolder } from "../support/platform/remove-folder.js";

const roots: string[] = [];

afterEach(async () => {
  vi.unstubAllEnvs();
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

it("writes the agent settings in the home os.homedir() names on this platform, never in the other variable's folder", async () => {
  const root = await mkdtemp(join(tmpdir(), "rerail-agent-home-"));
  roots.push(root);
  const [posixHome, windowsProfile] = [join(root, "posix-home"), join(root, "windows-profile")];
  vi.stubEnv("RERAIL_HOME", join(root, "rerail-home"));
  vi.stubEnv("HOME", posixHome);
  vi.stubEnv("USERPROFILE", windowsProfile);
  const { registerCodingAgents } = await import("../../src/setup/coding-agents.js");
  await registerCodingAgents({ agents: ["claude"] });
  const [expected, other] = process.platform === "win32" ? [windowsProfile, posixHome] : [posixHome, windowsProfile];
  expect(existsSync(join(expected, ".claude", "settings.json"))).toBe(true);
  expect(existsSync(join(other, ".claude"))).toBe(false);
});
