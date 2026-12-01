import {
  hookText, stopContinuation, type AdapterDelivery, type AdapterEvent, type AdapterSession, type AgentRef, type CallEffect, type RerailEventLoop,
} from "../../engine/adapter-contract.js";
import { commandEffect, editEffect, hostShell } from "../../harness/tool-inputs.js";

export type CodexHookInput = Readonly<Record<string, unknown>>;

const { required: requiredText } = hookText("Codex");

function session(input: CodexHookInput): AdapterSession {
  return {
    host: "codex",
    sessionId: requiredText(input, "session_id"),
    cwd: requiredText(input, "cwd"),
  };
}

/**
 * Codex's tools by what they do: `apply_patch` writes the files its patch's headers name, the shell tools (the hooks'
 * `Bash`, and the names Codex's own tools carry) run a command, `Read` reads. Any other tool may write anything.
 */
const CODEX_TOOLS: Readonly<Record<string, "edit" | "command" | "read">> = {
  apply_patch: "edit",
  Bash: "command",
  shell: "command",
  exec_command: "command",
  local_shell: "command",
  "container.exec": "command",
  Read: "read",
};

/** What a Codex tool call does, read from its tool's name and its input; a relative path is read from `cwd`. */
export function codexCallEffect(toolName: string, input: unknown, cwd: string): CallEffect {
  switch (Object.hasOwn(CODEX_TOOLS, toolName) ? CODEX_TOOLS[toolName] : undefined) {
    case "edit": return editEffect(input, cwd);
    case "command": return commandEffect(commandInput(input), hostShell("codex"));
    case "read": return { kind: "read" };
    default: return { kind: "other" };
  }
}

/**
 * A shell tool's input as `commandEffect` reads it, its command in `command` as one line: `exec_command` names it `cmd`,
 * and `local_shell` gives it as an array of words, joined here.
 */
function commandInput(input: unknown): unknown {
  if (input === null || typeof input !== "object") return input;
  const command: unknown = "command" in input ? input.command : "cmd" in input ? input.cmd : undefined;
  if (Array.isArray(command)) return command.every(word => typeof word === "string") ? { command: command.join(" ") } : input;
  return typeof command === "string" ? { command } : input;
}

/**
 * The session that started this one: `RERAIL_SESSION_ID` as Codex inherited it from the shell that ran it, when it names
 * another session. Codex cannot set it for the processes it starts, so its own children inherit its parent's.
 */
function dispatchedBy(sessionId: string, environment: NodeJS.ProcessEnv): AgentRef | undefined {
  const parent = environment.RERAIL_SESSION_ID?.trim();
  return parent === undefined || parent === "" || parent === sessionId ? undefined : { sessionId: parent };
}

export function codexHookEvents(input: CodexHookInput, environment: NodeJS.ProcessEnv = process.env): readonly AdapterEvent[] {
  const hook = requiredText(input, "hook_event_name");
  const descriptor = session(input);
  const sessionId = descriptor.sessionId;
  if (hook === "SessionStart") {
    const parent = dispatchedBy(sessionId, environment);
    return [{
      kind: "session-start",
      eventId: `${sessionId}:session-start:${requiredText(input, "source")}`,
      session: parent === undefined ? descriptor : { ...descriptor, dispatchedBy: parent },
    }];
  }
  if (hook === "UserPromptSubmit") {
    return [{
      kind: "user-prompt",
      eventId: `${sessionId}:prompt:${requiredText(input, "turn_id")}`,
      sessionId,
      session: descriptor,
      text: requiredText(input, "prompt"),
    }];
  }
  if (hook === "PreToolUse") {
    const toolUseId = requiredText(input, "tool_use_id");
    const toolName = requiredText(input, "tool_name");
    return [{
      kind: "call",
      eventId: `${sessionId}:tool-call:${toolUseId}`,
      toolCallId: toolUseId,
      sessionId,
      session: descriptor,
      toolName,
      input: input.tool_input,
      cwd: descriptor.cwd,
      effect: codexCallEffect(toolName, input.tool_input, descriptor.cwd),
    }];
  }
  if (hook === "PostToolUse") {
    const toolUseId = requiredText(input, "tool_use_id");
    return [{
      kind: "result",
      eventId: `${sessionId}:tool-result:${toolUseId}`,
      toolCallId: toolUseId,
      sessionId,
      session: descriptor,
      toolName: requiredText(input, "tool_name"),
      output: input.tool_response,
    }];
  }
  if (hook === "Stop") {
    const turnId = requiredText(input, "turn_id");
    const continuation = stopContinuation(input.stop_hook_active, input.last_assistant_message);
    const text = input.last_assistant_message;
    if (text !== null && typeof text !== "string") throw new TypeError("Codex Stop requires a string or null last_assistant_message");
    const events: AdapterEvent[] = [];
    if (text !== null) events.push({
      kind: "assistant-message",
      eventId: `${sessionId}:assistant:${turnId}${continuation}`,
      sessionId,
      session: descriptor,
      messageId: `${turnId}${continuation}`,
      text,
    });
    events.push({
      kind: "turn-end",
      eventId: `${sessionId}:turn:${turnId}${continuation}`,
      sessionId,
      session: descriptor,
      text: text ?? "",
    });
    return events;
  }
  throw new Error(`Unsupported Codex hook event: ${hook}`);
}

export function createCodexEventHandler(eventLoop: RerailEventLoop) {
  return async (input: CodexHookInput): Promise<readonly AdapterDelivery[]> => {
    const deliveries: AdapterDelivery[] = [];
    for (const event of codexHookEvents(input)) deliveries.push(...await eventLoop.ingest(event));
    return deliveries;
  };
}
