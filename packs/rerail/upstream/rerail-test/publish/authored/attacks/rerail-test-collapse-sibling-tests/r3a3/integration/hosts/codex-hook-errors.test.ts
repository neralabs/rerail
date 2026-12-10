import { describe, expect, it } from "vitest";
import { runCodexHook } from "../../src/hosts/codex/index.js";
import { hookOptions, startedRepository, readHookLog } from "../support/hooks.js";

describe("the Codex hook with an engine that fails", () => {
  it("answers PreToolUse with nothing and logs the refused connection once", async () => {
    const root = await startedRepository();
    const options = hookOptions(root, { engineError: "ECONNREFUSED" });
    const common = { session_id: "codex-errors", cwd: root };
    const first = await runCodexHook({ ...common, hook_event_name: "PreToolUse", tool_name: "apply_patch", tool_use_id: "a" }, options);
    const second = await runCodexHook({ ...common, hook_event_name: "PreToolUse", tool_name: "apply_patch", tool_use_id: "b" }, options);
    const log = await readHookLog(root);
    expect([first, second]).toEqual([{}, {}]);
    expect(log.filter(line => line.includes("ECONNREFUSED"))).toHaveLength(1);
    expect(log.join("\n")).toContain("engine refused the connection");
  }, 30_000);

  it("answers PreToolUse with nothing and logs the timed-out connection once", async () => {
    const root = await startedRepository();
    const options = hookOptions(root, { engineError: "ETIMEDOUT" });
    const common = { session_id: "codex-errors", cwd: root };
    const first = await runCodexHook({ ...common, hook_event_name: "PreToolUse", tool_name: "apply_patch", tool_use_id: "a" }, options);
    const second = await runCodexHook({ ...common, hook_event_name: "PreToolUse", tool_name: "apply_patch", tool_use_id: "b" }, options);
    const log = await readHookLog(root);
    expect([first, second]).toEqual([{}, {}]);
    expect(log.filter(line => line.includes("ETIMEDOUT"))).toHaveLength(1);
    expect(log.join("\n")).toContain("engine did not answer in time");
  }, 30_000);
});
