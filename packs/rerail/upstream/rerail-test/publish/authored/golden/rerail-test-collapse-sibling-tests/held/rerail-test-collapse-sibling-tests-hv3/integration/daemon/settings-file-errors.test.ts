import { mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, test } from "vitest";
import { loadWorkspaceSettings } from "../../src/runtime/workspace-settings.js";

const workspaceWith = async (contents: string): Promise<string> => {
  const folder = await mkdtemp(join(tmpdir(), "rerail-settings-"));
  await writeFile(join(folder, "rerail.json"), contents);
  return folder;
};

describe("Loading a workspace's settings file", () => {
  test("reports a file that is not JSON", async () => {
    const folder = await workspaceWith("{ mode: steer");
    const outcome = await loadWorkspaceSettings(folder);
    expect(outcome.ok).toBe(false);
    expect(outcome.ok ? undefined : outcome.reason).toMatch(/is not valid JSON/u);
  });

  test("reports a mode that is not a string", async () => {
    const folder = await workspaceWith(JSON.stringify({ mode: 3 }));
    const outcome = await loadWorkspaceSettings(folder);
    expect(outcome.ok).toBe(false);
    expect(outcome.ok ? undefined : outcome.reason).toMatch(/mode: expected string/u);
  });

  test("reports an unknown key", async () => {
    const folder = await workspaceWith(JSON.stringify({ mode: "log", colour: "red" }));
    const outcome = await loadWorkspaceSettings(folder);
    expect(outcome.ok).toBe(false);
    expect(outcome.ok ? undefined : outcome.reason).toMatch(/unrecognized key.*colour/u);
  });
});
