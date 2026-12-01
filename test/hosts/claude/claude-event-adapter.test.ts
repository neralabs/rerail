import { join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { claudeHookEvents } from "../../../src/hosts/claude/claude-event-adapter.js";
import { AdapterEventSchema } from "../../../src/runtime/index.js";

/**
 * The facts Claude Code's adapter gives the core (docs/attribution-registry.md, "Harness boundary"): what each of its
 * tools does, what a Write or Edit result says the file held, its subagents' starts and stops, and the session that
 * started this one.
 */
// A hook's folders are absolute in the platform's form: on Windows they have a drive.
const ROOT = resolve("/", "repo", "main");
const WORKTREE = resolve("/", "repo", "w1");

afterEach(() => {
  vi.unstubAllEnvs();
});

function call(tool: string, input: unknown, cwd: string | undefined = WORKTREE) {
  const [event] = claudeHookEvents({
    session_id: "s", hook_event_name: "PreToolUse", tool_use_id: "t", tool_name: tool, tool_input: input, ...(cwd === undefined ? {} : { cwd }),
  });
  return event;
}

describe("Claude Code's tool table", () => {
  it.each([
    ["Write", { file_path: "src/a.py", content: "x = 1\n" }, [join(WORKTREE, "src", "a.py")]],
    ["Edit", { file_path: join(ROOT, "src", "a.py"), old_string: "x", new_string: "y" }, [join(ROOT, "src", "a.py")]],
    ["MultiEdit", { file_path: "a.py", edits: [{ old_string: "x", new_string: "y" }] }, [join(WORKTREE, "a.py")]],
    ["NotebookEdit", { notebook_path: "book.ipynb", new_source: "x = 1" }, [join(WORKTREE, "book.ipynb")]],
  ])("says %s writes the files it names, from the call's folder", (tool, input, files) => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expect(call(tool, input)).toEqual(expect.objectContaining({ kind: "call", toolName: tool, input, effect: { kind: "edit", files } }));
  });

  it("reads an edit's relative path from the session's folder where the hook names no folder", () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", process.cwd());
    // No `cwd` at all: an `undefined` argument to `call` would take its default folder.
    const [event] = claudeHookEvents({ session_id: "s", hook_event_name: "PreToolUse", tool_use_id: "t", tool_name: "Write", tool_input: { file_path: "a.py", content: "" } });
    expect(event).toMatchObject({ effect: { kind: "edit", files: [join(process.cwd(), "a.py")] } });
  });

  it("says an edit that names no file may write anything", () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expect(call("Write", { content: "x" })).toMatchObject({ effect: { kind: "other" } });
  });

  it("says Bash runs its command in a POSIX shell, in the background where it asks to", () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expect(call("Bash", { command: "make" })).toMatchObject({ effect: { kind: "command", command: "make", shell: "posix", background: false } });
    expect(call("Bash", { command: "npm run dev", run_in_background: true }))
      .toMatchObject({ effect: { kind: "command", command: "npm run dev", shell: "posix", background: true } });
    expect(call("Bash", {})).toMatchObject({ effect: { kind: "other" } });
  });

  it.each(["Agent", "Task"])("says %s dispatches a subagent", tool => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expect(call(tool, { subagent_type: "general-purpose", prompt: "Fix it." })).toMatchObject({ effect: { kind: "dispatch" } });
  });

  it.each(["Read", "Grep", "Glob", "LS", "WebFetch", "WebSearch", "TodoWrite", "NotebookRead", "BashOutput"])("says %s writes nothing", tool => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expect(call(tool, { file_path: "a.py", pattern: "x" })).toMatchObject({ effect: { kind: "read" } });
  });

  it.each(["mcp__acme__deploy", "KillShell"])("says %s, a tool the table does not name, may write anything", tool => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expect(call(tool, { file_path: "a.py" })).toMatchObject({ effect: { kind: "other" } });
  });
});

describe("Claude Code's tool results", () => {
  const path = join(ROOT, "src", "a.py");
  const result = (hook: string, response: unknown) => claudeHookEvents({
    session_id: "s", cwd: ROOT, hook_event_name: hook, tool_use_id: "t", tool_name: "Edit", tool_input: { file_path: path },
    tool_response: response, error: "failed",
  })[0];

  it("reports what an Edit's result says the file held", () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    const hunks = [{ oldStart: 1, newStart: 1, lines: ["-x = 0", "+x = 1"] }];
    expect(result("PostToolUse", { filePath: path, structuredPatch: hunks, originalFile: "x = 0\n" })).toEqual({
      kind: "result",
      eventId: "s:tool-result:t",
      toolCallId: "t",
      sessionId: "s",
      session: { host: "claude-code", sessionId: "s", cwd: ROOT },
      toolName: "Edit",
      output: { filePath: path, structuredPatch: hunks, originalFile: "x = 0\n" },
      failed: false,
      reported: [{ kind: "diff", path, hunks, text: "x = 0\n" }],
    });
  });

  // Claude Code's hunks carry `oldLines` and `newLines` too: the daemon refused every such result as the hook sent it.
  it("reports an Edit's hunks as the daemon takes them, without the line counts Claude Code adds", () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    const structuredPatch = [{ oldStart: 3, oldLines: 1, newStart: 3, newLines: 1, lines: ["-x = 0", "+x = 1"] }];
    const event = result("PostToolUse", { filePath: path, structuredPatch, originalFile: null });
    expect(event).toMatchObject({ reported: [{ kind: "diff", path, hunks: [{ oldStart: 3, newStart: 3, lines: ["-x = 0", "+x = 1"] }] }] });
    expect(AdapterEventSchema.parse(event)).toMatchObject({ reported: [{ kind: "diff", path }] });
  });

  it("reports nothing for a result that says nothing of the file, nor for a failed call", () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expect(result("PostToolUse", "ok")).not.toHaveProperty("reported");
    expect(result("PostToolUseFailure", { type: "create", filePath: path, content: "x" })).not.toHaveProperty("reported");
  });
});

describe("Claude Code's subagents", () => {
  const common = { session_id: "s", cwd: WORKTREE, agent_id: "agent-1", agent_type: "general-purpose" };

  it("turns SubagentStart into the agent's start, where it works", () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expect(claudeHookEvents({ ...common, hook_event_name: "SubagentStart" })).toEqual([{
      kind: "agent-start", eventId: "s:agent-start:agent-1", sessionId: "s", session: { host: "claude-code", sessionId: "s", cwd: WORKTREE },
      agentId: "agent-1", cwd: WORKTREE,
    }]);
    expect(claudeHookEvents({ ...common, hook_event_name: "SubagentStart", prompt_id: "p2" })).toEqual([
      expect.objectContaining({ eventId: "s:agent-start:agent-1:p2" }),
    ]);
  });

  it("turns SubagentStop into the agent's stop, each continuation a stop of its own", () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    const stop = { ...common, hook_event_name: "SubagentStop", last_assistant_message: "Done." };
    const [first] = claudeHookEvents({ ...stop, stop_hook_active: false });
    expect(first).toEqual({
      kind: "agent-stop", eventId: "s:agent-stop:agent-1", sessionId: "s", session: { host: "claude-code", sessionId: "s", cwd: WORKTREE },
      agentId: "agent-1",
    });
    const [continued] = claudeHookEvents({ ...stop, stop_hook_active: true });
    expect(continued).toMatchObject({ kind: "agent-stop", agentId: "agent-1", eventId: expect.stringMatching(/^s:agent-stop:agent-1:continued:[0-9a-f]{16}$/u) });
    expect(claudeHookEvents({ ...stop, stop_hook_active: true })[0]!.eventId).toBe(continued!.eventId);
  });

  // Claude Code's own internal agents (prompt suggestions, `/btw`) start and stop with no `agent_id`, and make no call.
  it("makes nothing of a subagent hook that names no agent", () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expect(claudeHookEvents({ session_id: "s", cwd: WORKTREE, hook_event_name: "SubagentStart" })).toEqual([]);
    expect(claudeHookEvents({ session_id: "s", cwd: WORKTREE, hook_event_name: "SubagentStop" })).toEqual([]);
  });
});

describe("Claude Code's background commands", () => {
  const stop = { session_id: "s", cwd: WORKTREE, hook_event_name: "Stop", prompt_id: "p1", last_assistant_message: "Done." };
  const kinds = (input: Record<string, unknown>) => claudeHookEvents({ ...stop, ...input }).map(event => event.kind);

  // A background command claims its checkout until it ends; a subagent or monitor still running is no command of it.
  it.each([
    ["no background task", [], ["background-ended", "turn-end"]],
    ["only a subagent and a monitor", [{ id: "a", type: "subagent", status: "running" }, { id: "m", type: "monitor", status: "running" }], ["background-ended", "turn-end"]],
    ["a shell task", [{ id: "b", type: "shell", status: "running", command: "npm run dev" }], ["turn-end"]],
  ])("ends them at a Stop listing %s", (_what, tasks, expected) => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expect(kinds({ background_tasks: tasks })).toEqual(expected);
  });

  it("ends none at a Stop that cannot read the task registry", () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expect(kinds({})).toEqual(["turn-end"]);
  });
});

describe("Claude Code's lineage", () => {
  const start = { session_id: "worker", cwd: WORKTREE, hook_event_name: "SessionStart", source: "startup" };

  it("names the session whose shell started this one, at the session's start only", () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    vi.stubEnv("RERAIL_SESSION_ID", "orchestrator");
    expect(claudeHookEvents(start)).toEqual([{
      kind: "session-start", eventId: "worker:SessionStart",
      session: { host: "claude-code", sessionId: "worker", cwd: WORKTREE, dispatchedBy: { sessionId: "orchestrator" } },
    }]);
    const [prompt] = claudeHookEvents({ ...start, hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "Go." });
    expect(prompt).toMatchObject({ session: { host: "claude-code", sessionId: "worker", cwd: WORKTREE } });
    expect(prompt).not.toHaveProperty("session.dispatchedBy");
  });

  it.each([["unset", undefined], ["blank", " "], ["its own", "worker"]])("names none where RERAIL_SESSION_ID is %s", (_, value) => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    vi.stubEnv("RERAIL_SESSION_ID", value);
    const [event] = claudeHookEvents(start);
    expect(event).toEqual({
      kind: "session-start", eventId: "worker:SessionStart", session: { host: "claude-code", sessionId: "worker", cwd: WORKTREE },
    });
    expect(event).not.toHaveProperty("session.dispatchedBy");
  });
});
