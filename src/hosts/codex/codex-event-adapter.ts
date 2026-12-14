import { resolve } from "node:path";
import {
  hookText, stopContinuation, type AdapterDelivery, type AdapterEvent, type AdapterSession, type AgentRef, type CallEffect, type RerailEventLoop,
} from "../../engine/adapter-contract.js";
import { commandEffect, editEffect, hostShell } from "../../harness/tool-inputs.js";
import { shellPatch, type ShellPatch } from "./codex-shell-patch.js";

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

/**
 * What a Codex tool call does, read from its tool's name and its input; a relative path is read from `cwd`. A shell
 * call that is a patch Codex applies itself (`shellPatch`) writes the files its patch names, read from the folder its
 * `cd` moves to.
 */
export function codexCallEffect(toolName: string, input: unknown, cwd: string): CallEffect {
  switch (Object.hasOwn(CODEX_TOOLS, toolName) ? CODEX_TOOLS[toolName] : undefined) {
    case "edit": return editEffect(input, cwd);
    case "command": {
      const patch = shellCallPatch(toolName, input);
      if (patch !== undefined) return editEffect({ patch: patch.patch }, patch.folder === undefined ? cwd : resolve(cwd, patch.folder));
      return commandEffect(commandInput(input), hostShell("codex"));
    }
    case "read": return { kind: "read" };
    default: return { kind: "other" };
  }
}

/**
 * The tool a Codex call ran: `apply_patch` for a shell tool's call that is a patch Codex applies itself, though its hooks
 * name it `Bash`; else the tool its hook names.
 */
export function codexToolName(toolName: string, input: unknown): string {
  return shellCallPatch(toolName, input) === undefined ? toolName : "apply_patch";
}

/** The patch a shell tool's call applies, when Codex applies it itself (`shellPatch`). */
function shellCallPatch(toolName: string, input: unknown): ShellPatch | undefined {
  return Object.hasOwn(CODEX_TOOLS, toolName) && CODEX_TOOLS[toolName] === "command" ? shellPatch(shellCommand(input)) : undefined;
}

/** A shell tool's command as its input gives it: `exec_command` names it `cmd`, the others `command`. */
function shellCommand(input: unknown): unknown {
  if (input === null || typeof input !== "object") return undefined;
  return "command" in input ? input.command : "cmd" in input ? input.cmd : undefined;
}

/**
 * A shell tool's input as `commandEffect` reads it, its command in `command` as one line: `local_shell` gives it as an
 * array of words, joined here.
 */
function commandInput(input: unknown): unknown {
  const command = shellCommand(input);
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
      toolName: codexToolName(toolName, input.tool_input),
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
      toolName: codexToolName(requiredText(input, "tool_name"), input.tool_input),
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

/**
 * The call this hook begins when it is a shell patch Codex applies itself (`shellPatch`): Codex sends no PostToolUse for
 * one, so its result is left to the session's next hook (`shellPatchResults`).
 */
export function shellPatchCall(input: CodexHookInput): string | undefined {
  if (requiredText(input, "hook_event_name") !== "PreToolUse") return undefined;
  return shellCallPatch(requiredText(input, "tool_name"), input.tool_input) === undefined ? undefined : requiredText(input, "tool_use_id");
}

/**
 * The results of the shell patches `open` (`shellPatchCall`), which this hook of their session brings: Codex applies a
 * patch before the model sees that it did, so by the session's next hook it is written. A call the model made beside
 * the patch, in the same response, may hook first and finish it a moment early. A shell call Codex runs after all has
 * its own PostToolUse, so this one, when it is that, leaves its call to it.
 */
export function shellPatchResults(input: CodexHookInput, open: readonly string[]): AdapterEvent[] {
  const descriptor = session(input);
  const answered = requiredText(input, "hook_event_name") === "PostToolUse" ? requiredText(input, "tool_use_id") : undefined;
  return open.filter(toolCallId => toolCallId !== answered).map(toolCallId => ({
    kind: "result",
    eventId: `${descriptor.sessionId}:tool-result:${toolCallId}`,
    toolCallId,
    sessionId: descriptor.sessionId,
    session: descriptor,
    toolName: "apply_patch",
    output: null,
  }));
}

export function createCodexEventHandler(eventLoop: RerailEventLoop) {
  return async (input: CodexHookInput): Promise<readonly AdapterDelivery[]> => {
    const deliveries: AdapterDelivery[] = [];
    for (const event of codexHookEvents(input)) deliveries.push(...await eventLoop.ingest(event));
    return deliveries;
  };
}
