/**
 * The harness boundary (docs/attribution-registry.md, "Harness boundary"): each coding agent's adapter turns what its
 * hooks send into the same facts, and the core reads only those. A call says what it does (`effect`: an edit of named
 * files, a command, a dispatch of another agent, a read), where it runs (`cwd`) and which agent made it (`agentId`).
 * Each profile declares which of these its coding agent can give (`provenance`), so the core falls back by capability,
 * never by the agent's name. OMP's and Pi's subagents are sessions of their own, so their lineage, not an `agentId`,
 * says who started them: OMP sees the spawn in its own process, Pi's child `pi` inherits its environment.
 */
import { join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ADAPTER_CAPABILITIES, type AdapterEvent, RERAIL_HOSTS, type RerailHost } from "../../src/engine/index.js";
import { claudeHookEvents } from "../../src/hosts/claude/index.js";
import { codexHookEvents } from "../../src/hosts/codex/index.js";
import { cursorHookEvent } from "../../src/hosts/cursor/index.js";
import { noteSubagentSpawn, ompCallEvent, ompSession } from "../../src/hosts/omp/index.js";
import { passLineage, piCallEvent, piSession } from "../../src/hosts/pi/index.js";
import { hostShell } from "../../src/harness/index.js";

// A hook's folders are absolute in the platform's form: on Windows they have a drive.
const ROOT = resolve("/", "repo", "main");
const WORKTREE = resolve("/", "repo", "w1");

afterEach(() => {
  vi.unstubAllEnvs();
});

/**
 * A call as a coding agent sends it, and the one event its adapter makes of it. `cwd`: the folder its hook names, or for
 * an agent whose calls name none (OMP, Pi), the session's.
 */
type Raw = (fields: { id: string; tool: string; input: unknown; cwd: string; agentId?: string }) => AdapterEvent;

interface Harness {
  readonly host: RerailHost;
  readonly call: Raw;
  /** The tool names it calls its edit tool, its shell tool, its read tool, and the shape of each one's input. */
  readonly edit: (path: string) => { tool: string; input: unknown };
  readonly shell: (command: string) => { tool: string; input: unknown };
  readonly read: (path: string) => { tool: string; input: unknown };
}

const only = (events: readonly AdapterEvent[]): AdapterEvent => {
  expect(events).toHaveLength(1);
  return events[0]!;
};

const HARNESSES: readonly Harness[] = [
  {
    host: "claude-code",
    call: ({ id, tool, input, cwd, agentId }) => only(claudeHookEvents({
      session_id: "s", hook_event_name: "PreToolUse", tool_use_id: id, tool_name: tool, tool_input: input, cwd,
      ...(agentId === undefined ? {} : { agent_id: agentId, agent_type: "general-purpose" }),
    })),
    edit: path => ({ tool: "Write", input: { file_path: path, content: "x = 1\n" } }),
    shell: command => ({ tool: "Bash", input: { command } }),
    read: path => ({ tool: "Read", input: { file_path: path } }),
  },
  {
    host: "codex",
    call: ({ id, tool, input, cwd }) => only(codexHookEvents({ session_id: "s", hook_event_name: "PreToolUse", tool_use_id: id, tool_name: tool, tool_input: input, cwd })),
    edit: path => ({ tool: "apply_patch", input: { command: `*** Begin Patch\n*** Add File: ${path}\n+x = 1\n*** End Patch\n` } }),
    shell: command => ({ tool: "Bash", input: { command } }),
    read: path => ({ tool: "Read", input: { file_path: path } }),
  },
  {
    host: "cursor",
    call: ({ id, tool, input, cwd }) => cursorHookEvent({
      conversation_id: "s", generation_id: "g", hook_event_name: "preToolUse", tool_use_id: id, tool_name: tool, tool_input: input, cwd,
      workspace_roots: [ROOT],
    }),
    edit: path => ({ tool: "Write", input: { path } }),
    shell: command => ({ tool: "Shell", input: { command } }),
    read: path => ({ tool: "Read", input: { path } }),
  },
  {
    host: "omp",
    call: ({ id, tool, input, cwd }) => ompCallEvent("s", { toolCallId: id, toolName: tool, input }, cwd),
    edit: path => ({ tool: "edit", input: { input: `[${path}#1A2B]\nPUT 1.=1:\n+x = 1\n` } }),
    shell: command => ({ tool: "bash", input: { command } }),
    read: path => ({ tool: "read", input: { path } }),
  },
  {
    host: "pi",
    call: ({ id, tool, input, cwd }) => piCallEvent("s", { toolCallId: id, toolName: tool, input }, cwd),
    edit: path => ({ tool: "edit", input: { path, oldText: "x = 0", newText: "x = 1" } }),
    shell: command => ({ tool: "bash", input: { command } }),
    read: path => ({ tool: "read", input: { path } }),
  },
];

/** `event` is a call whose `field` holds exactly `value`. */
function expectCall(event: AdapterEvent, field: string, value: unknown): void {
  expect(event).toEqual(expect.objectContaining({ kind: "call", [field]: value }));
}

describe.each(HARNESSES)("$host's adapter", harness => {
  it("gives each call the folder its hook names, where its profile says calls name one", () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    const { tool, input } = harness.shell("make");
    const event = harness.call({ id: "t", tool, input, cwd: WORKTREE });
    if (ADAPTER_CAPABILITIES[harness.host].provenance.callFolder === "per-call") expectCall(event, "cwd", WORKTREE);
    else expect(event).not.toHaveProperty("cwd");
  });

  it("says an edit tool's call writes the files it names, as absolute paths from the call's folder", { timeout: 5_000 }, async () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    const { tool, input } = harness.edit("src/a.py");
    expectCall(harness.call({ id: "t", tool, input, cwd: WORKTREE }), "effect", { kind: "edit", files: [join(WORKTREE, "src", "a.py")] });
  });

  it("says a shell call runs its command, in its coding agent's shell", { timeout: 5_000 }, async () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    const { tool, input } = harness.shell("python3 gen.py > src/out.py");
    expectCall(harness.call({ id: "t", tool, input, cwd: ROOT }), "effect", {
      kind: "command", command: "python3 gen.py > src/out.py", shell: hostShell(harness.host), background: false,
    });
  });

  it("says a read tool's call writes nothing", { timeout: 5_000 }, async () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    const { tool, input } = harness.read("src/a.py");
    expectCall(harness.call({ id: "t", tool, input, cwd: ROOT }), "effect", { kind: "read" });
  });

  it("says an unknown tool's call may write anything", { timeout: 5_000 }, async () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expectCall(harness.call({ id: "t", tool: "mcp__acme__deploy", input: { target: "src" }, cwd: ROOT }), "effect", { kind: "other" });
  });
});

describe("Claude Code's adapter", () => {
  it("names the subagent a call comes from", () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expectCall(HARNESSES[0]!.call({ id: "t", tool: "Bash", input: { command: "make" }, cwd: WORKTREE, agentId: "agent-1" }), "agentId", "agent-1");
  });

  it("says the Agent tool's call dispatches a subagent, and writes nothing itself", { timeout: 5_000 }, async () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expectCall(HARNESSES[0]!.call({ id: "t", tool: "Agent", input: { subagent_type: "general-purpose", prompt: "Fix it." }, cwd: ROOT }), "effect", { kind: "dispatch" });
  });

  it("says a command run in the background goes on after its result", { timeout: 5_000 }, async () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    expectCall(HARNESSES[0]!.call({ id: "t", tool: "Bash", input: { command: "npm run dev", run_in_background: true }, cwd: ROOT }), "effect", {
      kind: "command", command: "npm run dev", shell: "posix", background: true,
    });
  });

  it("turns SubagentStart and SubagentStop into an agent's start and stop", { timeout: 5_000 }, async () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    const common = { session_id: "s", cwd: WORKTREE, agent_id: "agent-1", agent_type: "general-purpose" };
    expect(claudeHookEvents({ ...common, hook_event_name: "SubagentStart" })).toEqual([
      expect.objectContaining({ kind: "agent-start", sessionId: "s", agentId: "agent-1", cwd: WORKTREE }),
    ]);
    expect(claudeHookEvents({ ...common, hook_event_name: "SubagentStop", stop_hook_active: false })).toEqual([
      expect.objectContaining({ kind: "agent-stop", sessionId: "s", agentId: "agent-1" }),
    ]);
  });

  it("reads the result's report of what Write wrote, so the core never reads a harness's result itself", { timeout: 5_000 }, async () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    const [event] = claudeHookEvents({
      session_id: "s", cwd: ROOT, hook_event_name: "PostToolUse", tool_use_id: "t", tool_name: "Write",
      tool_input: { file_path: join(ROOT, "src", "a.py"), content: "x = 1\n" },
      tool_response: { type: "create", filePath: join(ROOT, "src", "a.py"), content: "x = 1\n" },
    });
    expect(event).toEqual(expect.objectContaining({ reported: [{ kind: "created", path: join(ROOT, "src", "a.py"), content: "x = 1\n" }] }));
  });

  it("names the session that started this one, from the environment its shell passed on", { timeout: 5_000 }, async () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    vi.stubEnv("RERAIL_SESSION_ID", "orchestrator");
    const [event] = claudeHookEvents({ session_id: "worker", cwd: WORKTREE, hook_event_name: "SessionStart", source: "startup" });
    expect(event).toMatchObject({ kind: "session-start", session: { sessionId: "worker", dispatchedBy: { sessionId: "orchestrator" } } });
  });

  it("does not take its own session for the one that started it", { timeout: 5_000 }, async () => {
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    vi.stubEnv("RERAIL_SESSION_ID", "worker");
    const [event] = claudeHookEvents({ session_id: "worker", cwd: WORKTREE, hook_event_name: "SessionStart", source: "resume" });
    expect(event).toEqual(expect.objectContaining({ kind: "session-start", session: { host: "claude-code", sessionId: "worker", cwd: WORKTREE } }));
  });
});

// OMP's `task` subagent is a session of its own, started in the same process: the extension sees its parent's spawn
// (`before_subagent_spawn`) and the child's start, never an `agent_id`.
describe("OMP's adapter", () => {
  it("says the task tool's call dispatches a subagent, and writes nothing itself", { timeout: 5_000 }, async () => {
    expectCall(ompCallEvent("s", { toolCallId: "t", toolName: "task", input: { assignment: "Fix it." } }, ROOT), "effect", { kind: "dispatch" });
  });

  it("names the session whose subagent spawn this session is, in the same process", { timeout: 5_000 }, async () => {
    noteSubagentSpawn("parent");
    expect(ompSession("child", WORKTREE)).toEqual({ host: "omp", sessionId: "child", cwd: WORKTREE, dispatchedBy: { sessionId: "parent" } });
    // One spawn starts one session: the next session started is no one's subagent.
    expect(ompSession("later", ROOT)).toEqual({ host: "omp", sessionId: "later", cwd: ROOT });
  });

  it("does not take a session that spawned for its own child", { timeout: 5_000 }, async () => {
    noteSubagentSpawn("parent");
    expect(ompSession("parent", ROOT)).toEqual({ host: "omp", sessionId: "parent", cwd: ROOT });
    expect(ompSession("child", ROOT)).toEqual({ host: "omp", sessionId: "child", cwd: ROOT, dispatchedBy: { sessionId: "parent" } });
  });
});

// A `pi` started from a Pi session's shell inherits the environment of the process that started it.
describe("Pi's adapter", () => {
  it("names the session whose pi started this one, from the environment it inherited", { timeout: 5_000 }, async () => {
    expect(piSession("child", WORKTREE, { RERAIL_SESSION_ID: "parent" })).toEqual({ host: "pi", sessionId: "child", cwd: WORKTREE, dispatchedBy: { sessionId: "parent" } });
    expect(piSession("parent", ROOT, { RERAIL_SESSION_ID: "parent" })).toEqual({ host: "pi", sessionId: "parent", cwd: ROOT });
    expect(piSession("alone", ROOT, {})).toEqual({ host: "pi", sessionId: "alone", cwd: ROOT });
  });

  it("passes its own session on to the pi processes it starts", { timeout: 5_000 }, async () => {
    const environment: NodeJS.ProcessEnv = { RERAIL_SESSION_ID: "parent" };
    passLineage(environment, "child");
    expect(environment.RERAIL_SESSION_ID).toBe("child");
  });
});

describe("every profile", () => {
  // What the core may count on from each coding agent, read by capability: no core code names a coding agent.
  const DECLARED: Readonly<Record<RerailHost, Record<string, unknown>>> = {
    "claude-code": { callFolder: "per-call", agents: "per-call", agentStop: true, backgroundTasks: true, lineage: "env-file", editReport: "preimage", sessionEnd: true, editsHooked: "always" },
    codex: { callFolder: "per-call", agents: "none", agentStop: false, backgroundTasks: false, lineage: "inherited", editReport: "none", sessionEnd: false, editsHooked: "detect" },
    cursor: { callFolder: "per-call", agents: "none", agentStop: false, backgroundTasks: false, lineage: "none", editReport: "none", sessionEnd: true, editsHooked: "always" },
    omp: { callFolder: "none", agents: "sessions", agentStop: false, backgroundTasks: false, lineage: "in-process", editReport: "none", sessionEnd: true, editsHooked: "always" },
    pi: { callFolder: "none", agents: "sessions", agentStop: false, backgroundTasks: false, lineage: "process-env", editReport: "none", sessionEnd: true, editsHooked: "always" },
  };

  it("declares the provenance its coding agent gives", { timeout: 5_000 }, async () => {
    for (const host of RERAIL_HOSTS) {
      expect(ADAPTER_CAPABILITIES[host], host).toMatchObject({ provenance: DECLARED[host] });
    }
  });
});
