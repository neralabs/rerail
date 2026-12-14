import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";
import { runClaudeHook } from "../../../src/hosts/claude/claude-hook.js";
import { CLAUDE_HOOK_EVENTS } from "../../../src/setup/index.js";
import { hookOptions, serveText, sessionDatabaseQuery, temporaryDirectories } from "../../support/hook-events.js";
import { fixturesPath } from "../../support/oracles.js";

/**
 * Hook payloads real Claude Code sessions sent on stdin, with ids, paths and text made neutral but every field and its
 * JSON type kept: Claude Code sends `index` as a number, `final` as a boolean. A Claude Code release that changes a
 * payload's shape is caught here, not on a user's machine. The 2.1.311 session sends one payload per event Rerail
 * registers but the subagent ones. The 2.1.322 session dispatches two background subagents, one isolated in a worktree:
 * `SubagentStart` and `SubagentStop`, the subagents' own calls with their `agent_id`, and `Stop`'s `background_tasks`
 * listing them as `subagent` tasks.
 */
const RECORDINGS = ["claude-code-2.1.311.json", "claude-code-2.1.322.json"] as const;

const temporaryDirectory = temporaryDirectories("rerail-claude-payloads-");

type Payload = Record<string, unknown>;

/** The payloads in `file` with `<cwd>` replaced by `cwd`. */
function payloadsIn(file: string, cwd: string): Payload[] {
  const text = readFileSync(fixturesPath("host", "hook-payloads", file), "utf8");
  const swap = (value: unknown): unknown => {
    if (typeof value === "string") return value.replaceAll("<cwd>", cwd);
    if (Array.isArray(value)) return value.map(swap);
    if (value !== null && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, swap(item)]));
    return value;
  };
  return (JSON.parse(text) as Payload[]).map(payload => swap(payload) as Payload);
}

/** Each recorded session's payloads in the order it sent them, one session after the other. */
function sessionPayloads(cwd: string): Payload[] {
  return RECORDINGS.flatMap(file => payloadsIn(file, cwd));
}

afterEach(() => {
  vi.unstubAllEnvs();
});

describe("Claude Code hook against payloads a real session sent", () => {
  it("has a recorded payload for every hook event setup registers", () => {
    const recorded = new Set(sessionPayloads("/repo").map(payload => payload.hook_event_name));
    expect(CLAUDE_HOOK_EVENTS.filter(event => !recorded.has(event))).toEqual([]);
  });

  // Forty hooks, each opening the session store, outlast the default 5 s on a slow disk.
  it("accepts every payload without a hook error and records each event in the session", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory();
    // Claude Code names the launch folder in every hook's CLAUDE_PROJECT_DIR; an isolated subagent's `cwd` is its worktree.
    vi.stubEnv("CLAUDE_PROJECT_DIR", root);
    const options = hookOptions(root);
    const errors: string[] = [];
    for (const payload of sessionPayloads(root)) {
      const { stderr } = await serveText(input => runClaudeHook(input, options), JSON.stringify(payload));
      if (stderr !== "") errors.push(`${String(payload.hook_event_name)}: ${stderr.trim()}`);
    }
    expect(errors).toEqual([]);

    const rows = sessionDatabaseQuery<{ eventId: string; kind: string }>(root, "SELECT event_id AS eventId, kind FROM events ORDER BY sequence")
      .map(row => [row.eventId, row.kind]);
    expect(rows).toEqual(expect.arrayContaining([
      ["fixture-session:SessionStart", "session-start"],
      ["fixture-session:prompt:prompt-1", "user-prompt"],
      ["fixture-session:tool-call:toolu_01FixtureBash000000000000", "call"],
      ["fixture-session:tool-result:toolu_01FixtureBash000000000000", "result"],
      ["fixture-session:tool-call:toolu_01FixtureRead000000000000", "call"],
      ["fixture-session:tool-result:toolu_01FixtureRead000000000000", "result"],
      ["fixture-session:message:message-1:0", "assistant-delta"],
      ["fixture-session:turn:prompt-1", "turn-end"],
      ["fixture-session:prompt:prompt-2", "user-prompt"],
      ["fixture-session:message:message-2:0", "assistant-delta"],
      ["fixture-session:turn-failure:prompt-2", "turn-end"],
      ["fixture-session:SessionEnd", "session-end"],
      ["fixture-subagent-session:agent-start:agent-fixture:prompt-1", "agent-start"],
      ["fixture-subagent-session:agent-start:agent-fixture-isolated:prompt-1", "agent-start"],
      ["fixture-subagent-session:tool-call:toolu_01FixtureBash000000000001", "call"],
      ["fixture-subagent-session:tool-result:toolu_01FixtureBash000000000001", "result"],
      ["fixture-subagent-session:turn:prompt-1", "turn-end"],
      ["fixture-subagent-session:agent-stop:agent-fixture:prompt-1", "agent-stop"],
      // A background subagent stops in whichever turn of its session is running then.
      ["fixture-subagent-session:agent-stop:agent-fixture-isolated:prompt-2", "agent-stop"],
      ["fixture-subagent-session:SessionEnd", "session-end"],
    ]));

    // A subagent's call is its agent's, in the folder it ran in: the isolated one's worktree.
    const calls = sessionDatabaseQuery<{ eventId: string; agentId: string | null; cwd: string | null }>(
      root,
      "SELECT event_id AS eventId, json_extract(payload_json, '$.agentId') AS agentId, json_extract(payload_json, '$.cwd') AS cwd FROM events WHERE kind = 'call' AND session_id = 'fixture-subagent-session' ORDER BY sequence",
    ).map(row => [row.eventId.replace("fixture-subagent-session:tool-call:", ""), row.agentId, row.cwd]);
    const worktree = `${root}/.claude/worktrees/agent-agent-fixture-isolated`;
    expect(calls).toEqual([
      ["toolu_01FixtureAgent00000000001", null, root],
      ["toolu_01FixtureAgent00000000002", null, root],
      ["toolu_01FixtureBash000000000001", "agent-fixture", root],
      ["toolu_01FixtureBash000000000002", "agent-fixture-isolated", worktree],
      ["toolu_01FixtureBash000000000003", "agent-fixture", root],
      ["toolu_01FixtureBash000000000004", "agent-fixture-isolated", worktree],
    ]);
  });
});
