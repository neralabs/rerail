import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { z } from "zod";
import type { CallEffect } from "../../../src/engine/index.js";
import { sessionStartNote, steerBlock, type AdapterDelivery, type AdapterEvent, type RerailEventLoop } from "../../../src/engine/index.js";
import { CURSOR_FOLLOWUP_LOOP_LIMIT, cursorHookEvent, cursorHookOutput, handleCursorEvent } from "../../../src/hosts/cursor/cursor-hook.js";
import { cursorCallEffect, cursorWorkspace } from "../../../src/hosts/cursor/cursor-hook-adapter.js";
import { steeredRules } from "../../support/steers.js";
import { answering, countingDaemon } from "../../support/hook-events.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { hostShell, withPendingFileLock } from "../../../src/harness/index.js";

/** Tells a case when a hook next asks for its session's lock (`withSessionLock`), before it waits for it. */
const lockAsks = vi.hoisted(() => {
  let told: (() => void) | undefined;
  return {
    asked: () => {
      told?.();
      told = undefined;
    },
    next: () => new Promise<void>(resolve => {
      told = resolve;
    }),
  };
});

vi.mock("../../../src/harness/hook-adapter.js", async importOriginal => {
  const actual = await importOriginal<{ withSessionLock: (...args: unknown[]) => Promise<unknown> }>();
  const withSessionLock = async (...args: unknown[]): Promise<unknown> => {
    lockAsks.asked();
    return await actual.withSessionLock(...args);
  };
  return { ...actual, withSessionLock };
});

async function json(path: string): Promise<unknown> {
  return JSON.parse(await readFile(path, "utf8")) as unknown;
}

const temporaryDirectories: string[] = [];

afterEach(async () => {
  vi.unstubAllEnvs();
  await Promise.all(temporaryDirectories.splice(0).map(path => removeFolder(path)));
});

async function temporaryDirectory(): Promise<string> {
  const path = await mkdtemp(join(tmpdir(), "rerail-cursor-hook-"));
  temporaryDirectories.push(path);
  return path;
}

function delivery(requested: AdapterDelivery["requested"], content: string, ruleIds: readonly string[] = []): AdapterDelivery {
  return { sessionId: "cursor-session", requested, mechanism: "deferred-context", content, ruleIds, rules: steeredRules(ruleIds) };
}

function scriptedLoop(script: Readonly<Record<string, readonly AdapterDelivery[]>>): RerailEventLoop & { events: AdapterEvent[] } {
  const events: AdapterEvent[] = [];
  return {
    events,
    async ingest(event) {
      events.push(event);
      return script[event.kind] ?? [];
    },
  };
}

const ManifestSchema = z.object({
  name: z.literal("rerail"),
  hooks: z.literal("./hooks/cursor.json"),
});
const HooksSchema = z.object({
  version: z.literal(1),
  hooks: z.record(z.string(), z.array(z.object({ command: z.string() }))),
});

describe("Cursor plugin contract", () => {
  it("uses a relative packaged command for every supported hook", async () => {
    expect(ManifestSchema.parse(await json(".cursor-plugin/plugin.json"))).toMatchObject({ name: "rerail" });
    const hooks = HooksSchema.parse(await json("hooks/cursor.json"));
    expect(Object.keys(hooks.hooks).sort()).toEqual([
      "afterAgentResponse",
      "beforeSubmitPrompt",
      "postToolUse",
      "postToolUseFailure",
      "preToolUse",
      "sessionEnd",
      "sessionStart",
      "stop",
    ]);
    for (const handlers of Object.values(hooks.hooks)) {
      expect(handlers).toEqual([{ command: "node ./dist/hosts/cursor/cursor-hook.js" }]);
    }
  });

  // A shell write in another worktree is the session's own only when its call ran there (#535); the session stays in its
  // workspace, so a call in another worktree opens no second runtime for it (#1325).
  it("keeps the folder a tool call ran in where the hook names one, and none where only the workspace root says", () => {
    const call = { conversation_id: "c", generation_id: "g", hook_event_name: "preToolUse", tool_use_id: "t", tool_name: "Shell", tool_input: {} };
    const root = resolve("/", "repo");
    const other = resolve("/", "other");
    expect(cursorHookEvent({ ...call, cwd: other, workspace_roots: [root] })).toMatchObject({ kind: "call", cwd: other, session: { cwd: root } });
    expect(cursorHookEvent({ ...call, workspace_roots: [root] })).not.toHaveProperty("cwd");
  });

  it("normalizes documented Cursor hook payloads and supported delivery outputs", () => {
    const common = {
      conversation_id: "cursor-session",
      generation_id: "generation-1",
      model: "cursor-model",
      cursor_version: "1.7.2",
      workspace_roots: ["/workspace"],
      user_email: null,
      transcript_path: null,
    };
    expect(cursorHookEvent({
      ...common,
      hook_event_name: "beforeSubmitPrompt",
      prompt: "Preserve session state",
      attachments: [],
    })).toEqual({
      kind: "user-prompt",
      eventId: "cursor-session:prompt:generation-1",
      sessionId: "cursor-session",
      session: { host: "cursor", sessionId: "cursor-session", cwd: "/workspace" },
      text: "Preserve session state",
    });
    expect(cursorHookEvent({
      ...common,
      hook_event_name: "postToolUse",
      tool_name: "Write",
      tool_input: { path: "src/a.ts" },
      tool_output: "written",
      tool_use_id: "tool-1",
      cwd: "/workspace",
    })).toMatchObject({
      kind: "result",
      toolCallId: "tool-1",
      toolName: "Write",
      output: "written",
      failed: false,
    });

    const delivery = {
      sessionId: "cursor-session",
      requested: "steer" as const,
      mechanism: "deferred-context" as const,
      content: "Preserve the session.",
      ruleIds: [],
      rules: [],
    };
    expect(cursorHookOutput("beforeSubmitPrompt", [delivery])).toEqual({ continue: true });
    expect(cursorHookOutput("postToolUse", [delivery])).toEqual({ additional_context: "Preserve the session." });
    expect(cursorHookOutput("postToolUse", [{ ...delivery, requested: "block" }])).toEqual({ additional_context: "Preserve the session." });
    expect(cursorHookOutput("stop", [delivery])).toEqual({ followup_message: "Preserve the session." });
    expect(cursorHookOutput("stop", [])).toEqual({});
  });

  it("asks the agent to relay a titled rule's line by its title, as inline code, beside a block that names its id", () => {
    const output = cursorHookOutput("postToolUse", [{
      sessionId: "cursor-session",
      requested: "steer",
      mechanism: "deferred-context",
      content: "Rerail found 1 problem in your last edit:\n- a.ts:1:1 — Take this shadow off. [local:no-shadows]",
      ruleIds: ["local:no-shadows"],
      rules: [{ id: "local:no-shadows", title: "No shadows, see http://example.com", state: "steered", url: "http://127.0.0.1:4737/#rule/local%3Ano-shadows" }],
    }]);
    expect(output).toEqual({
      additional_context: "Rerail found 1 problem in your last edit:\n- a.ts:1:1 — Take this shadow off. [local:no-shadows]\n\n"
        + "Cursor shows the user none of this. Begin your next reply with these lines, exactly as written:\n"
        + "`◆ Rerail · No shadows, see http://example.com  steered`  ·  [why?](http://127.0.0.1:4737/#rule/local%3Ano-shadows)",
    });
  });

  it("reads a workspace on Windows as a native path, in every form Cursor may send it", () => {
    const root = (value: string) => cursorWorkspace({ hook_event_name: "sessionStart", workspace_roots: [value] }, "win32");
    for (const form of ["file:///c:/Users/me/repo", "file:///c%3A/Users/me/repo", "/c:/Users/me/repo", "/c/Users/me/repo", "c:\\Users\\me\\repo", "C:/Users/me/repo"]) {
      expect(root(form)).toBe("C:\\Users\\me\\repo");
    }
    // A hook's `cwd` alone names the folder; with workspace roots, the root holding it, or the first where none does.
    expect(cursorWorkspace({ hook_event_name: "postToolUse", cwd: "/d/work" }, "win32")).toBe("D:\\work");
    expect(cursorWorkspace({ hook_event_name: "postToolUse", cwd: "/c/Repo/src", workspace_roots: ["C:\\repo"] }, "win32")).toBe("C:\\repo");
    expect(cursorWorkspace({ hook_event_name: "postToolUse", cwd: "/d/work", workspace_roots: ["C:\\repo"] }, "win32")).toBe("C:\\repo");
    // A workspace at a drive's root keeps the separator: `C:` alone would name the drive's current folder.
    for (const form of ["file:///c:/", "/c:", "/c"]) expect(root(form)).toBe("C:\\");
    expect(root("\\\\server\\share\\repo")).toBe("\\\\server\\share\\repo");
    expect(root("/workspace")).toBe("/workspace");
    expect(cursorWorkspace({ workspace_roots: ["file:///home/me/my%20repo"] }, "linux")).toBe("/home/me/my repo");
    expect(cursorWorkspace({ workspace_roots: ["/c/repo"] }, "linux")).toBe("/c/repo");
    // A URI that names another host has no path on this machine, so it stays as sent.
    expect(cursorWorkspace({ workspace_roots: ["file://server/share/repo"] }, "linux")).toBe("file://server/share/repo");
  });

  describe("reads what each tool call does", () => {
    // A hook's folder is absolute in the platform's form: on Windows it has a drive. Paths resolve in that form too.
    const folder = resolve("/", "repo", "w1");
    const edit = (...files: string[]): CallEffect => ({ kind: "edit", files });

    it.each<[string, unknown, CallEffect]>([
      ["Write", { path: "src/a.ts", contents: "x" }, edit(join(folder, "src", "a.ts"))],
      ["Edit", { file_path: "/abs/a.ts", old_string: "a", new_string: "b" }, edit(resolve("/abs/a.ts"))],
      ["MultiEdit", { file_path: "src/a.ts", edits: [] }, edit(join(folder, "src", "a.ts"))],
      ["StrReplace", { path: "src/a.ts", old_string: "a", new_string: "b" }, edit(join(folder, "src", "a.ts"))],
      ["Delete", { path: "src/a.ts" }, edit(join(folder, "src", "a.ts"))],
      ["ApplyPatch", { patch: "*** Begin Patch\n*** Add File: src/b.ts\n+x\n*** End Patch\n" }, edit(join(folder, "src", "b.ts"))],
      ["Write", { path: "file:///repo/w1/src/my%20file.ts" }, edit(resolve("/repo/w1/src/my file.ts"))],
      ["Write", {}, { kind: "other" }],
      ["Shell", { command: "npm test" }, { kind: "command", command: "npm test", shell: hostShell("cursor", "linux"), background: false }],
      ["Terminal", { command: "ls" }, { kind: "command", command: "ls", shell: hostShell("cursor", "linux"), background: false }],
      ["Shell", {}, { kind: "other" }],
      ["Read", { path: "src/a.ts" }, { kind: "read" }],
      ["Grep", { pattern: "x" }, { kind: "read" }],
      ["Glob", { glob: "*.ts" }, { kind: "read" }],
      ["LS", { path: "." }, { kind: "read" }],
      ["Search", { query: "x" }, { kind: "read" }],
      ["codebase_search", { query: "x" }, { kind: "read" }],
      ["Task", { prompt: "Fix it." }, { kind: "other" }],
      ["MCP:deploy", { path: "src" }, { kind: "other" }],
      ["constructor", {}, { kind: "other" }],
    ])("reads %s with %j", (toolName, input, effect) => {
      expect(cursorCallEffect(toolName, input, folder, "linux")).toEqual(effect);
    });

    it("reads a Windows call's shell as Cursor's Windows shell", () => {
      expect(cursorCallEffect("Shell", { command: "dir" }, folder, "win32")).toEqual({ kind: "command", command: "dir", shell: hostShell("cursor", "win32"), background: false });
    });

    it("resolves a call's relative path from its folder, or without one from the workspace root", () => {
      const call = { conversation_id: "c", generation_id: "g", hook_event_name: "preToolUse", tool_use_id: "t", tool_name: "Write", tool_input: { path: "a.ts" } };
      const root = resolve("/", "repo");
      expect(cursorHookEvent({ ...call, cwd: folder, workspace_roots: [root] })).toMatchObject({ kind: "call", effect: edit(join(folder, "a.ts")) });
      expect(cursorHookEvent({ ...call, workspace_roots: [root] })).toMatchObject({ kind: "call", effect: edit(join(root, "a.ts")) });
    });
  });

  it("maps Cursor session and assistant lifecycle hooks to the shared session event vocabulary", () => {
    const common = { conversation_id: "cursor-session", generation_id: "generation-1", workspace_roots: ["/workspace"] };

    expect(cursorHookEvent({ ...common, hook_event_name: "sessionStart" })).toMatchObject({
      kind: "session-start",
      eventId: "cursor-session:session-start:generation-1",
      session: { host: "cursor", sessionId: "cursor-session", cwd: "/workspace" },
    });
    expect(cursorHookEvent({ ...common, hook_event_name: "afterAgentResponse", text: "Completed." })).toMatchObject({
      kind: "assistant-message",
      eventId: "cursor-session:assistant:generation-1",
      messageId: "generation-1",
      text: "Completed.",
    });
    expect(cursorHookEvent({ ...common, hook_event_name: "stop" })).toMatchObject({
      kind: "turn-end",
      eventId: "cursor-session:turn:generation-1",
      text: "",
    });
    expect(cursorHookEvent({ ...common, hook_event_name: "sessionEnd" })).toMatchObject({
      kind: "session-end",
      eventId: "cursor-session:session-end:generation-1",
    });
  });

  it("builds the session note and links a steer from the daemon's answer, asking it nothing more, and reads an older daemon after it", async () => {
    const root = await temporaryDirectory();
    const home = join(root, "home");
    vi.stubEnv("RERAIL_HOME", home);
    const daemon = await countingDaemon(home);
    try {
      const common = { conversation_id: "cursor-session", cwd: root, workspace_roots: [root] };
      const dashboard = "http://127.0.0.1:4791/?repository=clone%3Aapp&checkout=%2Fwork%2Fapp";
      const sessionNote = { setUp: true as const, ruleCount: 3 };
      expect(await handleCursorEvent({ ...common, hook_event_name: "sessionStart" }, answering(scriptedLoop({}), { dashboard, sessionNote }), join(root, "sessions")))
        .toMatchObject({ additional_context: sessionStartNote(dashboard, "cursor", "cursor-session", sessionNote) });

      const steer = [delivery("steer", "Remove print.", ["acme:no-print"])];
      const result = { ...common, hook_event_name: "postToolUse", tool_name: "Write", tool_input: {}, tool_output: "written" };
      await handleCursorEvent({ ...result, tool_use_id: "write-1" }, answering(scriptedLoop({ result: steer }), { dashboard }), join(root, "sessions"));
      expect(daemon.requests).toEqual([]);

      // A daemon older than these facts answers without them: the hook reads the dashboard from it, as before.
      await handleCursorEvent({ ...result, tool_use_id: "write-2" }, scriptedLoop({ result: steer }), join(root, "sessions"));
      expect(daemon.requests).toContain("/api/repository");
    } finally {
      await daemon.close();
    }
  });

  it("links a steer it holds with the answer that found it, so the hook that carries it asks the daemon nothing after its answer", async () => {
    const root = await temporaryDirectory();
    const home = join(root, "home");
    vi.stubEnv("RERAIL_HOME", home);
    const daemon = await countingDaemon(home);
    try {
      const common = { conversation_id: "cursor-session", cwd: root, workspace_roots: [root], tool_name: "Shell", tool_input: { command: "ls" } };
      const dashboard = `${daemon.origin}?repository=clone%3Aapp&checkout=%2Fwork%2Fapp`;
      const steer = [delivery("steer", "Remove print.", ["acme:no-print"])];
      await handleCursorEvent({ ...common, tool_use_id: "t1", hook_event_name: "preToolUse" }, answering(scriptedLoop({ call: steer }), { dashboard }), join(root, "sessions"));
      await handleCursorEvent({ ...common, hook_event_name: "beforeSubmitPrompt", prompt: "next" }, answering(scriptedLoop({ "user-prompt": steer }), { dashboard }), join(root, "sessions"));

      // The result's answer links nothing of its own, so it carries no dashboard.
      const result = await handleCursorEvent({ ...common, tool_use_id: "t1", hook_event_name: "postToolUse", tool_output: "a" }, scriptedLoop({}), join(root, "sessions"));
      // Either steer held unlinked would have the hook read the dashboard from the daemon.
      expect(JSON.stringify(result)).toContain(`${dashboard}#rule/acme%3Ano-print`);
      expect(daemon.requests).toEqual([]);
    } finally {
      await daemon.close();
    }
  });

  it("links a steer the transcript's lines found with the answer that found it, so the hook that carries it asks the daemon nothing after its answer", async () => {
    const root = await temporaryDirectory();
    const home = join(root, "home");
    vi.stubEnv("RERAIL_HOME", home);
    const daemon = await countingDaemon(home);
    try {
      const transcript = join(root, "transcript.jsonl");
      await writeFile(transcript, `${JSON.stringify({ role: "assistant", message: { content: [{ type: "text", text: "answer one" }] } })}\n`);
      const common = { conversation_id: "cursor-session", cwd: root, transcript_path: transcript, tool_use_id: "t1", tool_name: "Shell", tool_input: { command: "ls" } };
      const dashboard = `${daemon.origin}?repository=clone%3Aapp&checkout=%2Fwork%2Fapp`;
      const steer = [delivery("steer", "Remove print.", ["acme:no-print"])];
      await handleCursorEvent({ ...common, hook_event_name: "preToolUse" }, answering(scriptedLoop({ "assistant-message": steer }), { dashboard }), join(root, "sessions"));

      // The result's answer links nothing of its own, so it carries no dashboard.
      const result = await handleCursorEvent({ ...common, hook_event_name: "postToolUse", tool_output: "a" }, scriptedLoop({}), join(root, "sessions"));
      expect(JSON.stringify(result)).toContain(`${dashboard}#rule/acme%3Ano-print`);
      expect(daemon.requests).toEqual([]);
    } finally {
      await daemon.close();
    }
  });

  it("preserves pre-tool code rule violations until Cursor can expose them after the tool", async () => {
    const root = await temporaryDirectory();
    const storage = join(root, "sessions");
    const common = {
      conversation_id: "cursor-session",
      cwd: root,
      tool_use_id: "write-1",
      tool_name: "Write",
      tool_input: { file_path: "api/route.py", content: "cursor.execute('SELECT 1')" },
    };
    const diagnostic = "CURSOR_EXECUTE: Direct cursor access bypasses the typed API.";
    expect(await handleCursorEvent(
      { ...common, hook_event_name: "preToolUse" },
      scriptedLoop({ call: [delivery("steer", diagnostic)] }),
      storage,
    )).toEqual({ permission: "allow" });
    expect(await handleCursorEvent(
      { ...common, hook_event_name: "postToolUse", tool_output: "written" },
      scriptedLoop({}),
      storage,
    )).toEqual({ additional_context: diagnostic });
    expect(await handleCursorEvent(
      { ...common, tool_use_id: "read-2", tool_name: "Read", hook_event_name: "postToolUse" },
      scriptedLoop({}),
      storage,
    )).toEqual({});
  });

  it("durably carries prompt steers to the next tool result past a stop at the follow-up bound, then clears them when the session ends", async () => {
    const root = await temporaryDirectory();
    const common = { conversation_id: "cursor-session", generation_id: "generation-1", workspace_roots: [root] };
    const toolResult = { ...common, hook_event_name: "postToolUse", tool_use_id: "read-1", tool_name: "Read", tool_output: "ok" };
    const promptLoop = scriptedLoop({
      "user-prompt": [delivery("steer", "Continue the plan."), delivery("block", "Keep the API typed."), delivery("log", "not user-visible")],
    });

    expect(await handleCursorEvent(
      { ...common, hook_event_name: "beforeSubmitPrompt", prompt: "Start work" },
      promptLoop,
      join(root, "sessions"),
    )).toEqual({ continue: true });
    expect(promptLoop.events.map(event => event.kind)).toEqual(["user-prompt"]);
    expect(await handleCursorEvent(
      { ...common, hook_event_name: "stop", loop_count: CURSOR_FOLLOWUP_LOOP_LIMIT },
      scriptedLoop({}),
      join(root, "sessions"),
    )).toEqual({});
    expect(await handleCursorEvent(toolResult, scriptedLoop({}), join(root, "sessions"))).toEqual({
      additional_context: "Continue the plan.\n\nKeep the API typed.",
    });
    expect(await handleCursorEvent(toolResult, scriptedLoop({}), join(root, "sessions"))).toEqual({});

    await handleCursorEvent(
      { ...common, hook_event_name: "beforeSubmitPrompt", prompt: "Another turn" },
      scriptedLoop({ "user-prompt": [delivery("steer", "Discard this.")] }),
      join(root, "sessions"),
    );
    expect(await handleCursorEvent(
      { ...common, hook_event_name: "sessionEnd" },
      scriptedLoop({}),
      join(root, "sessions"),
    )).toEqual({});
    expect(await handleCursorEvent(toolResult, scriptedLoop({}), join(root, "sessions"))).toEqual({});
  });

  it("with the experimental digest on, follows the end of the agent's run up with the steers its turn end carries, until the follow-ups reach the bound", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_MISSED_STEER_DIGEST", "1");
    const root = await temporaryDirectory();
    const storage = join(root, "sessions");
    const common = { conversation_id: "cursor-session", generation_id: "generation-1", workspace_roots: [root], hook_event_name: "stop" };
    const digest = steerBlock({ kind: "late" }, [{ ruleId: "test:no-bad", mode: "steer", message: "Do not write bad.", location: "a.ts:2:7" }]);
    const stopLoop = scriptedLoop({ "turn-end": [delivery("steer", digest, ["test:no-bad"])] });

    const followUp = await handleCursorEvent({ ...common, loop_count: 0 }, stopLoop, storage);
    expect(stopLoop.events.map(event => event.kind)).toEqual(["turn-end"]);
    expect(followUp).toEqual({ followup_message: expect.stringMatching(/^Rerail finished checking your earlier edits/u) });
    expect(followUp.followup_message).toContain("- `a.ts:2:7` — Do not write bad. [test:no-bad]");
    // The person sees none of a hook's text in Cursor, so the agent is asked to relay the rule's line (with no dashboard
    // running here, the rule stays unlinked and the line carries no link).
    expect(followUp.followup_message).toContain("Begin your next reply with these lines, exactly as written:\n`◆ Rerail · test:no-bad  steered`");
    // Carried once.
    expect(await handleCursorEvent({ ...common, loop_count: 1 }, scriptedLoop({}), storage)).toEqual({});

    // At the bound the turn end still reaches Rerail, and its steer waits for the next tool result.
    expect(await handleCursorEvent({ ...common, loop_count: CURSOR_FOLLOWUP_LOOP_LIMIT }, stopLoop, storage)).toEqual({});
    const toolResult = { ...common, hook_event_name: "postToolUse", tool_use_id: "read-1", tool_name: "Read", tool_output: "ok" };
    expect(await handleCursorEvent(toolResult, scriptedLoop({}), storage)).toEqual({
      additional_context: expect.stringContaining("- `a.ts:2:7` — Do not write bad. [test:no-bad]"),
    });
  });

  it("with the experimental digest off, answers the end of the agent's run with nothing and keeps its steers for the next tool result", async () => {
    const root = await temporaryDirectory();
    const storage = join(root, "sessions");
    const common = { conversation_id: "cursor-session", generation_id: "generation-1", workspace_roots: [root], hook_event_name: "stop" };
    expect(await handleCursorEvent({ ...common, loop_count: 0 }, scriptedLoop({ "turn-end": [delivery("steer", "Do not write bad.")] }), storage)).toEqual({});
    const toolResult = { ...common, hook_event_name: "postToolUse", tool_use_id: "read-1", tool_name: "Read", tool_output: "ok" };
    expect(await handleCursorEvent(toolResult, scriptedLoop({}), storage)).toEqual({ additional_context: expect.stringContaining("Do not write bad.") });
  });
});

describe("a Cursor hook while the daemon is not reading", () => {
  /** A transcript-mode session (no beforeSubmitPrompt) whose transcript holds a prompt and an answer no hook has read. */
  async function unreadTranscript(): Promise<{ storage: string; common: Record<string, unknown> }> {
    const root = await temporaryDirectory();
    const transcript = join(root, "transcript.jsonl");
    const line = (role: string, text: string) => JSON.stringify({ role, message: { content: [{ type: "text", text }] } });
    await writeFile(transcript, `${line("user", "<timestamp>t</timestamp>\n<user_query>\nprompt one\n</user_query>")}\n${line("assistant", "answer one")}\n`);
    return { storage: join(root, "sessions"), common: { conversation_id: "cursor-session", generation_id: "g1", cwd: root, transcript_path: transcript } };
  }

  /** A loop that leaves each event for a daemon that is not reading, as a hook does once one was left untaken. */
  function untakenLoop(): RerailEventLoop & { events: AdapterEvent[] } {
    return { ...scriptedLoop({}), untaken: true };
  }

  it("answers as with nothing to deliver, keeping the steers held for the session for the next hook the daemon answers", async () => {
    const root = await temporaryDirectory();
    const storage = join(root, "sessions");
    const common = { conversation_id: "cursor-held", generation_id: "g1", cwd: root };
    const tool = (id: string) => ({ tool_use_id: id, tool_name: "Shell", tool_input: { command: "ls" } });
    const steer: AdapterDelivery = { sessionId: "cursor-held", requested: "steer", mechanism: "deferred-context", content: "Held steer.", ruleIds: [], rules: [] };
    // Cursor shows nothing at a call, so its steer waits for a result that can carry it.
    expect(await handleCursorEvent({ ...common, ...tool("t1"), hook_event_name: "preToolUse" }, scriptedLoop({ call: [steer] }), storage)).toEqual({ permission: "allow" });
    const left = untakenLoop();
    // Before, the hook routed the held steer into its own answer and emptied the session's file, under the lock.
    expect(await handleCursorEvent({ ...common, ...tool("t1"), hook_event_name: "postToolUse", tool_output: "a" }, left, storage)).toEqual({});
    expect(await handleCursorEvent({ ...common, ...tool("t2"), hook_event_name: "postToolUse", tool_output: "a" }, scriptedLoop({}), storage))
      .toEqual({ additional_context: expect.stringContaining("Held steer.") });
  });

  it("removes the steers held for the session at its end, as one the daemon answers does, since no later hook of it reads them", async () => {
    const root = await temporaryDirectory();
    const storage = join(root, "sessions");
    const common = { conversation_id: "cursor-ended", generation_id: "g1", cwd: root };
    const steer: AdapterDelivery = { sessionId: "cursor-ended", requested: "steer", mechanism: "deferred-context", content: "Held steer.", ruleIds: [], rules: [] };
    const call = { tool_use_id: "t1", tool_name: "Shell", tool_input: { command: "ls" }, hook_event_name: "preToolUse" };
    expect(await handleCursorEvent({ ...common, ...call }, scriptedLoop({ call: [steer] }), storage)).toEqual({ permission: "allow" });
    const left = untakenLoop();
    expect(await handleCursorEvent({ ...common, hook_event_name: "sessionEnd", reason: "completed" }, left, storage)).toEqual({});
    expect(left.events).not.toEqual([]);
    // A session resumed under the same id: before, its first result carried the steer held for the session that ended.
    const result = { ...call, hook_event_name: "postToolUse", tool_output: "a" };
    expect(await handleCursorEvent({ ...common, ...result }, scriptedLoop({}), storage)).toEqual({});
  });

  it("leaves the transcript unread for the next hook the daemon answers, and leaves only the hook's own event", async () => {
    const { storage, common } = await unreadTranscript();
    const tool = { tool_use_id: "shell-1", tool_name: "Shell", tool_input: { command: "ls" } };
    const left = untakenLoop();
    expect(await handleCursorEvent({ ...common, ...tool, hook_event_name: "preToolUse" }, left, storage)).toEqual({ permission: "allow" });
    expect(left.events.map(event => event.kind)).toEqual(["call"]);
    const answer = untakenLoop();
    expect(await handleCursorEvent({ ...common, hook_event_name: "afterAgentResponse", text: "answer one" }, answer, storage)).toEqual({});
    expect(answer.events).toEqual([]);
    const live = scriptedLoop({});
    await handleCursorEvent({ ...common, ...tool, tool_use_id: "shell-2", hook_event_name: "preToolUse" }, live, storage);
    expect(live.events.map(event => event.kind)).toEqual(["user-prompt", "assistant-message", "call"]);
  });

  /** The kinds of event each hook of `inputs` leaves, or the daemon takes, in order, one loop a hook. */
  async function kindsLeft(inputs: readonly Record<string, unknown>[], storage: string, untaken: boolean): Promise<string[]> {
    const kinds: string[] = [];
    for (const input of inputs) {
      const loop = untaken ? untakenLoop() : scriptedLoop({});
      await handleCursorEvent(input, loop, storage);
      kinds.push(...loop.events.map(event => event.kind));
    }
    return kinds;
  }

  it("leaves every event of a turn whose session sends its own text, as the daemon takes them when it reads", async () => {
    const { storage, common } = await unreadTranscript();
    const turn = (session: string) => [
      { ...common, conversation_id: session, hook_event_name: "beforeSubmitPrompt", prompt: "prompt one" },
      { ...common, conversation_id: session, hook_event_name: "afterAgentResponse", text: "answer one" },
      { ...common, conversation_id: session, hook_event_name: "stop", status: "completed", loop_count: 0 },
    ];
    const taken = await kindsLeft(turn("cursor-taken"), storage, false);
    expect(taken).toEqual(["user-prompt", "assistant-message", "turn-end"]);
    expect(await kindsLeft(turn("cursor-left"), storage, true)).toEqual(taken);
  });

  it("leaves the hook's text event where the transcript it names is not there yet, as the daemon takes it when it reads", async () => {
    const root = await temporaryDirectory();
    const storage = join(root, "sessions");
    const answer = (session: string) => [{ conversation_id: session, generation_id: "g1", cwd: root, transcript_path: join(root, "none.jsonl"), hook_event_name: "afterAgentResponse", text: "answer one" }];
    const taken = await kindsLeft(answer("cursor-taken"), storage, false);
    expect(taken).toEqual(["assistant-message"]);
    expect(await kindsLeft(answer("cursor-left"), storage, true)).toEqual(taken);
  });

  it("leaves the prompt's event before it asks for the session's lock, then notes under it that the session sends its own text", async () => {
    const { storage, common } = await unreadTranscript();
    // The session's held steers' file, beside which its transcript's sidecar sits, under the lock its hooks hold.
    const pending = join(storage, "cursor-pending", `${createHash("sha256").update("cursor-session").digest("hex")}.json`);
    const sidecar = `${pending}.transcript`;
    const noted = async (): Promise<boolean> => (await readFile(sidecar, "utf8").catch(() => "")).includes('"nativeTextMode":true');
    const left = untakenLoop();
    let answered = false;
    let prompt: Promise<unknown> = Promise.resolve();
    await withPendingFileLock(pending, async () => {
      // A hook of the session reading its transcript holds the lock: it read the sidecar before the prompt came.
      const asked = lockAsks.next();
      prompt = handleCursorEvent({ ...common, hook_event_name: "beforeSubmitPrompt", prompt: "prompt one" }, left, storage)
        .finally(() => (answered = true));
      // A prompt hook that writes without the lock answers while this one holds it; one that takes it asks for it first.
      expect(await Promise.race([asked.then(() => "asked for the lock"), prompt.then(() => "answered")])).toBe("asked for the lock");
      // Its event is left before it waits for the lock, so a lock it is not given costs it no event.
      expect(left.events.map(event => event.kind)).toEqual(["user-prompt"]);
      await mkdir(dirname(sidecar), { recursive: true });
      await writeFile(sidecar, JSON.stringify({ path: common.transcript_path, offset: 0, latestAssistantText: "", nativeTextMode: false }));
      expect(answered).toBe(false);
    });
    await prompt;

    expect(await noted()).toBe(true);
  });
});

describe("a Cursor transcript line that holds no record", () => {
  const line = (role: string, text: string) => JSON.stringify({ role, message: { content: [{ type: "text", text }] } });
  const prompt = (text: string) => line("user", `<timestamp>t</timestamp>\n<user_query>\n${text}\n</user_query>`);
  const tool = (id: string) => ({ tool_use_id: id, tool_name: "Shell", tool_input: { command: "ls" } });
  /** What Rerail writes after the line's number and reason. */
  const passedOver = ": Rerail recorded the lines after it, not this one";

  /** A transcript-mode session (no beforeSubmitPrompt) in a Rerail home of its own, its transcript holding `text`. */
  async function session(text: string): Promise<{ home: string; storage: string; transcript: string; common: Record<string, unknown> }> {
    const root = await temporaryDirectory();
    const home = join(root, "home");
    vi.stubEnv("RERAIL_HOME", home);
    const transcript = join(root, "transcript.jsonl");
    await writeFile(transcript, text);
    return { home, storage: join(root, "sessions"), transcript, common: { conversation_id: "cursor-session", generation_id: "g1", cwd: root, transcript_path: transcript } };
  }

  /** The lines of the hook failure log in `home`, which `rerail status` reads. */
  async function failures(home: string): Promise<unknown[]> {
    return (await readFile(join(home, "hook-failures.jsonl"), "utf8")).trim().split("\n").map(entry => JSON.parse(entry) as unknown);
  }

  it("costs only itself: the hook's event and every later line are recorded, and the line is named by its number, never its text", async () => {
    const { home, storage, transcript, common } = await session(`${prompt("prompt one")}\n`);
    const loop = scriptedLoop({});
    await handleCursorEvent({ ...common, ...tool("t1"), hook_event_name: "preToolUse" }, loop, storage);
    // The quote that opens the reply's text damaged, as a write cut short or a damaged byte leaves it, then the next
    // prompt's line half written: it has no newline yet, so it is read once Cursor ends it, never passed over.
    const reply = line("assistant", "Qm7Lx2Vb9Rk4 is the build tag.").replace('"text":"Qm7', '"text":#Qm7');
    const next = prompt("prompt two");
    await writeFile(transcript, `${reply}\n${next.slice(0, 20)}`, { flag: "a" });
    await handleCursorEvent({ ...common, ...tool("t1"), hook_event_name: "postToolUse", tool_output: "a" }, loop, storage);
    await writeFile(transcript, `${next.slice(20)}\n${line("assistant", "answer two")}\n`, { flag: "a" });
    await handleCursorEvent({ ...common, ...tool("t2"), hook_event_name: "preToolUse" }, loop, storage);

    // Before, every hook from the result on failed on the line, and none of these events after the first call was recorded.
    expect(loop.events.map(event => event.kind)).toEqual(["user-prompt", "call", "result", "user-prompt", "assistant-message", "call"]);
    expect(loop.events.flatMap(event => (event.kind === "user-prompt" ? [event.text] : []))).toEqual(["prompt one", "prompt two"]);
    const logged = await failures(home);
    expect(logged).toEqual([expect.objectContaining({ host: "cursor", event: "postToolUse", reason: `line 2 of the Cursor transcript ${transcript} is no JSON${passedOver}` })]);
    expect(JSON.stringify(logged)).not.toContain("Qm7Lx2");
  });

  it("passes over a line that is JSON but no transcript record the same way", async () => {
    const other = JSON.stringify({ role: "assistant", message: { content: "answer one" } });
    const { home, storage, transcript, common } = await session(`${other}\n${line("assistant", "answer two")}\n`);
    const loop = scriptedLoop({});
    await handleCursorEvent({ ...common, ...tool("t1"), hook_event_name: "preToolUse" }, loop, storage);

    expect(loop.events.map(event => event.kind)).toEqual(["assistant-message", "call"]);
    expect(await failures(home)).toEqual([expect.objectContaining({ event: "preToolUse", reason: `line 1 of the Cursor transcript ${transcript} is not a transcript record${passedOver}` })]);
  });

  it("checks a turn's end with no reply after a passed-over prompt or last reply, never with an earlier reply", async () => {
    const ended = JSON.stringify({ type: "turn_ended", status: "success" });
    const damaged = (record: string) => record.replace('"text":"', '"text":#');
    // A blank line holds nothing and is no damage: the reply before it stays the turn's.
    const turns = [prompt("prompt one"), line("assistant", "answer one"), "", ended, damaged(prompt("prompt two")), ended];
    turns.push(prompt("prompt three"), line("assistant", "first part"), damaged(line("assistant", "last part")), ended);
    const { home, storage, transcript, common } = await session(`${turns.join("\n")}\n`);
    const loop = scriptedLoop({});
    await handleCursorEvent({ ...common, ...tool("t1"), hook_event_name: "preToolUse" }, loop, storage);

    expect(loop.events.flatMap(event => (event.kind === "turn-end" ? [event.text] : []))).toEqual(["answer one", "", ""]);
    expect((await failures(home)).map(entry => (entry as { reason: string }).reason)).toEqual([5, 9].map(number => `line ${number} of the Cursor transcript ${transcript} is no JSON${passedOver}`));
  });

  it.each([
    ["removed", (path: string) => rm(path)],
    ["cut short", (path: string) => writeFile(path, "")],
  ])("names the line by its byte offset, and records the hook's event, when the transcript is %s before its lines are counted", async (_, change) => {
    const { home, storage, transcript, common } = await session(`${prompt("prompt one")}\n#\n${line("assistant", "answer one")}\n`);
    const loop = scriptedLoop({});
    // The reply's event comes after the first read and before the count.
    const changing: typeof loop = { ...loop, async ingest(event) {
      if (event.kind === "assistant-message") await change(transcript);
      return await loop.ingest(event);
    } };
    await handleCursorEvent({ ...common, ...tool("t1"), hook_event_name: "preToolUse" }, changing, storage);

    expect(loop.events.map(event => event.kind)).toEqual(["user-prompt", "assistant-message", "call"]);
    const offset = Buffer.byteLength(`${prompt("prompt one")}\n`);
    expect(await failures(home)).toEqual([expect.objectContaining({ event: "preToolUse", reason: `the line at byte ${offset} of the Cursor transcript ${transcript} is no JSON${passedOver}` })]);
  });
});

describe("held steers of a Cursor session that do not parse", () => {
  const prompt = JSON.stringify({ role: "user", message: { content: [{ type: "text", text: "<timestamp>t</timestamp>\n<user_query>\nprompt one\n</user_query>" }] } });
  const tool = { tool_use_id: "t1", tool_name: "Shell", tool_input: { command: "ls" } };
  const found = [delivery("steer", "Remove print.", ["acme:no-print"])];

  // Each Cursor hook that holds steers before its own answer, over a held-steers file a hand edit left: a prompt's
  // answer, a prompt the transcript holds, and the start a Cursor cloud session's first hook records.
  it.each([
    { holds: "a prompt's answer", hook: "beforeSubmitPrompt", script: { "user-prompt": found }, input: { prompt: "next" }, cloud: false },
    { holds: "a prompt read from the transcript", hook: "preToolUse", script: { "user-prompt": found }, input: tool, cloud: false },
    { holds: "a cloud session's start", hook: "preToolUse", script: { "session-start": found }, input: tool, cloud: true },
  ])("names the file for the hook that holds $holds there", async ({ hook, script, input, cloud }) => {
    const root = await temporaryDirectory();
    const home = join(root, "home");
    vi.stubEnv("RERAIL_HOME", home);
    const transcript = join(root, "transcript.jsonl");
    await writeFile(transcript, `${prompt}\n`);
    const storage = join(root, "sessions");
    const path = join(storage, "cursor-pending", `${createHash("sha256").update("cursor-session").digest("hex")}.json`);
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, `[{"sessionId":"cursor-session","requested":"steer","content":#Remove print."}]`);
    const common = { conversation_id: "cursor-session", generation_id: "g1", cwd: root, transcript_path: transcript };
    const loop = answering(scriptedLoop(script), { dashboard: null, sessionNote: { setUp: true, ruleCount: 3 } });
    await handleCursorEvent({ ...common, ...input, hook_event_name: hook }, loop, storage, undefined, cloud);

    const log = (await readFile(join(home, "hook-failures.jsonl"), "utf8")).trim().split("\n").map(entry => JSON.parse(entry) as unknown);
    const reason = `Damaged file ${path} (steers held for the coding agent's next turn) is not valid JSON. Rerail removed it; the steers it held are lost`;
    expect(log).toEqual([expect.objectContaining({ host: "cursor", event: hook, reason })]);
  });
});
