import { expect, it, vi } from "vitest";
import { untilRulesRun } from "./support/audit.js";
import type { DaemonClient } from "./support/daemon-client.js";
import type { ScriptedSession } from "./support/scripted-agent.js";

it("waits until a call no longer adds a code-rules-pending boundary, and rejects a daemon without that counter", async () => {
  const get = vi.fn().mockResolvedValueOnce({ gaps: { codeRulesPendingBoundaries: 0 } })
    .mockResolvedValueOnce({ gaps: { codeRulesPendingBoundaries: 1 } })
    .mockResolvedValueOnce({ gaps: { codeRulesPendingBoundaries: 1 } });
  const api: DaemonClient = { get, post: vi.fn(), put: vi.fn(), delete: vi.fn(), request: vi.fn() };
  const session: ScriptedSession = { start: vi.fn(), write: vi.fn(), shell: vi.fn(), stop: vi.fn(), hookRuns: vi.fn() };
  await untilRulesRun(api, session, "old-core");
  expect(session.shell).toHaveBeenCalledTimes(2);

  get.mockResolvedValue({ gaps: {} });
  await expect(untilRulesRun(api, session, "old-core")).rejects.toThrow("/api/sessions/old-core has no gaps.codeRulesPendingBoundaries");
});
