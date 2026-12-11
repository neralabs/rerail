import { existsSync } from "node:fs";
import { isAbsolute } from "node:path";
import {
  hookText, stopContinuation, type AdapterDelivery, type AdapterEvent, type AdapterSession, type CallEffect, type RerailEventLoop,
} from "../../engine/adapter-contract.js";
import { commandEffect, editEffect, hostShell } from "../../harness/tool-inputs.js";
import { claudeCodeReportedPreimage } from "./claude-reported-preimage.js";

export type ClaudeHookInput = Readonly<Record<string, unknown>>;

const CLAUDE_EVENTS: Readonly<Record<string, true>> = {
  SessionStart: true,
  SessionEnd: true,
  UserPromptSubmit: true,
  MessageDisplay: true,
  PreToolUse: true,
  PostToolUse: true,
  PostToolUseFailure: true,
  Stop: true,
  StopFailure: true,
  SubagentStart: true,
  SubagentStop: true,
};

const { required: requiredText, requiredKey, optional: optionalText } = hookText("Claude");

export function supportsClaudeHook(input: ClaudeHookInput): boolean {
  return CLAUDE_EVENTS[requiredText(input, "hook_event_name")] === true;
}

/** Hook `cwd` follows `/cd`; CLAUDE_PROJECT_DIR stays the launch root that identifies the session. */
export function claudeWorkspace(cwd: unknown): string {
  const projectDir = process.env.CLAUDE_PROJECT_DIR;
  if (projectDir !== undefined && isAbsolute(projectDir) && existsSync(projectDir)) return projectDir;
  return typeof cwd === "string" && cwd.trim() !== "" ? cwd : process.cwd();
}

function session(input: ClaudeHookInput): AdapterSession {
  return { host: "claude-code", sessionId: requiredText(input, "session_id"), cwd: claudeWorkspace(input.cwd) };
}

/**
 * The session that started this one, where one did: an agent's shell passes its own session on (`RERAIL_SESSION_ID`,
 * which Claude Code's `CLAUDE_ENV_FILE` puts in its shells), so a `claude` started from it inherits it. A session that
 * reads its own id was not started by another.
 */
function dispatchedBy(sessionId: string): AdapterSession["dispatchedBy"] {
  const parent = process.env.RERAIL_SESSION_ID;
  return parent === undefined || parent.trim() === "" || parent === sessionId ? undefined : { sessionId: parent };
}

/** What each Claude Code tool does, by its name. A tool not named here, such as an MCP server's, may write anything. */
const CLAUDE_TOOLS: ReadonlyMap<string, CallEffect["kind"]> = new Map<string, CallEffect["kind"]>([
  ...["Write", "Edit", "MultiEdit", "NotebookEdit"].map(tool => [tool, "edit"] as const),
  ["Bash", "command"],
  ...["Agent", "Task"].map(tool => [tool, "dispatch"] as const),
  ...["Read", "Grep", "Glob", "LS", "WebFetch", "WebSearch", "TodoWrite", "NotebookRead", "BashOutput"].map(tool => [tool, "read"] as const),
]);

/** What a call of `tool` does with `toolInput`: an edit's files are read from `folder`, where the call runs. */
function callEffect(tool: string, toolInput: unknown, folder: string): CallEffect {
  switch (CLAUDE_TOOLS.get(tool)) {
    case "edit":
      return editEffect(toolInput, folder);
    case "command": {
      const background = typeof toolInput === "object" && toolInput !== null && (toolInput as Record<string, unknown>).run_in_background === true;
      return commandEffect(toolInput, hostShell("claude-code"), background);
    }
    case "dispatch":
      return { kind: "dispatch" };
    case "read":
      return { kind: "read" };
    default:
      return { kind: "other" };
  }
}

/**
 * The part of a subagent's start or stop id that tells its runs apart: the prompt it ran in, where the hook names one,
 * since a subagent resumed later keeps its `agent_id`.
 */
function agentRun(input: ClaudeHookInput): string {
  const promptId = optionalText(input, "prompt_id");
  return promptId === undefined ? "" : `:${promptId}`;
}

/**
 * The turn end `Stop` or `StopFailure` reports. A Stop after a Stop hook kept the turn going (`stop_hook_active`) ends
 * the same prompt again, so it is a turn end of its own, as is each continuation after it (`stopContinuation`).
 */
function turnEndEvent(input: ClaudeHookInput, hook: "Stop" | "StopFailure", descriptor: AdapterSession): AdapterEvent {
  const continuation = stopContinuation(input.stop_hook_active, input.last_assistant_message);
  return {
    kind: "turn-end",
    eventId: `${descriptor.sessionId}:${hook === "Stop" ? "turn" : "turn-failure"}:${requiredText(input, "prompt_id")}${continuation}`,
    sessionId: descriptor.sessionId,
    session: descriptor,
    text: optionalText(input, "last_assistant_message") ?? "",
  };
}

/**
 * `MessageDisplay`'s `delta`, the lines completed since the batch before: any text, blank included. A batch can be one
 * blank line, and the last batch of a reply that ends on a newline is empty, since `final` marks the end.
 */
function batchDelta(input: ClaudeHookInput): string {
  const { delta } = input;
  if (delta === undefined) throw new Error("Claude hook omitted delta");
  if (typeof delta !== "string") throw new Error(`Claude hook delta must be text, not ${delta === null ? "null" : typeof delta}`);
  return delta;
}

export function claudeHookEvents(input: ClaudeHookInput): readonly AdapterEvent[] {
  const hook = requiredText(input, "hook_event_name");
  const descriptor = session(input);
  const sessionId = descriptor.sessionId;
  switch (hook) {
    case "SessionStart": {
      const parent = dispatchedBy(sessionId);
      return [{ kind: "session-start", eventId: `${sessionId}:SessionStart`, session: parent === undefined ? descriptor : { ...descriptor, dispatchedBy: parent } }];
    }
    case "SessionEnd":
      return [{ kind: "session-end", eventId: `${sessionId}:SessionEnd`, sessionId, session: descriptor }];
    case "UserPromptSubmit":
      return [{
        kind: "user-prompt",
        eventId: `${sessionId}:prompt:${requiredText(input, "prompt_id")}`,
        sessionId,
        session: descriptor,
        text: requiredText(input, "prompt"),
      }];
    case "MessageDisplay":
      return [{
        kind: "assistant-delta",
        eventId: `${sessionId}:message:${requiredText(input, "message_id")}:${requiredKey(input, "index")}`,
        sessionId,
        session: descriptor,
        messageId: requiredText(input, "message_id"),
        delta: batchDelta(input),
        final: input.final === true || input.final === "true",
      }];
    case "PreToolUse": {
      const toolUseId = requiredText(input, "tool_use_id");
      // A subagent's hooks come under its parent's session id, with its own agent_id.
      const agentId = optionalText(input, "agent_id");
      // The session is named by its launch folder (`claudeWorkspace`); the call runs where the agent has `cd`'d to.
      const cwd = optionalText(input, "cwd");
      const toolName = requiredText(input, "tool_name");
      return [{
        kind: "call",
        eventId: `${sessionId}:tool-call:${toolUseId}`,
        toolCallId: toolUseId,
        sessionId,
        session: descriptor,
        toolName,
        input: input.tool_input,
        ...(agentId === undefined ? {} : { agentId }),
        ...(cwd === undefined ? {} : { cwd }),
        effect: callEffect(toolName, input.tool_input, cwd ?? descriptor.cwd),
      }];
    }
    case "PostToolUse":
    case "PostToolUseFailure": {
      const toolUseId = requiredText(input, "tool_use_id");
      const failed = hook === "PostToolUseFailure";
      // What a Write or Edit result says the file held before it, so the core never reads a Claude Code result itself.
      const reported = failed ? undefined : claudeCodeReportedPreimage(input.tool_response);
      return [{
        kind: "result",
        eventId: `${sessionId}:tool-result:${toolUseId}`,
        toolCallId: toolUseId,
        sessionId,
        session: descriptor,
        toolName: requiredText(input, "tool_name"),
        output: failed ? input.error : input.tool_response,
        failed,
        ...(reported === undefined ? {} : { reported: [reported] }),
      }];
    }
    case "SubagentStart": {
      // Claude Code's own internal agents (prompt suggestions, `/btw`) stop with no `agent_id`: they make no call Rerail sees.
      const agentId = optionalText(input, "agent_id");
      if (agentId === undefined) return [];
      const cwd = optionalText(input, "cwd");
      return [{
        kind: "agent-start",
        eventId: `${sessionId}:agent-start:${agentId}${agentRun(input)}`,
        sessionId,
        session: descriptor,
        agentId,
        ...(cwd === undefined ? {} : { cwd }),
      }];
    }
    case "SubagentStop": {
      // A SubagentStop hook that kept the subagent working makes its next stop one of its own (`stopContinuation`).
      const agentId = optionalText(input, "agent_id");
      if (agentId === undefined) return [];
      const continuation = stopContinuation(input.stop_hook_active, input.last_assistant_message);
      return [{
        kind: "agent-stop",
        eventId: `${sessionId}:agent-stop:${agentId}${agentRun(input)}${continuation}`,
        sessionId,
        session: descriptor,
        agentId,
      }];
    }
    case "Stop":
    case "StopFailure": {
      // A Stop whose `background_tasks` holds no shell task says every command the session left running in the
      // background has ended; its other tasks (subagents, monitors, workflows) are not commands.
      const tasks = input.background_tasks;
      const shellRuns = Array.isArray(tasks) && tasks.some(task => typeof task === "object" && task !== null && (task as { type?: unknown }).type === "shell");
      const ended: AdapterEvent[] = Array.isArray(tasks) && !shellRuns
        ? [{ kind: "background-ended", eventId: `${sessionId}:background-ended:${requiredText(input, "prompt_id")}${stopContinuation(input.stop_hook_active, input.last_assistant_message)}`, sessionId, session: descriptor }]
        : [];
      return [...ended, turnEndEvent(input, hook, descriptor)];
    }
    default:
      throw new Error(`Unsupported Claude hook event: ${hook}`);
  }
}

export function createClaudeEventHandler(eventLoop: RerailEventLoop) {
  return async (input: ClaudeHookInput): Promise<readonly AdapterDelivery[]> => {
    const deliveries: AdapterDelivery[] = [];
    for (const event of claudeHookEvents(input)) deliveries.push(...await eventLoop.ingest(event));
    return deliveries;
  };
}
