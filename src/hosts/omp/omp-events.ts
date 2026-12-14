import type { AdapterEvent, AdapterSession, CallEffect } from "../../engine/adapter-contract.js";
import { commandEffect, editEffect, hostShell } from "../../harness/tool-inputs.js";
import { takeSubagentSpawn } from "./omp-lineage.js";

/**
 * What OMP's extension hands the core (docs/attribution-registry.md, "Harness boundary"): a tool call as neutral facts,
 * and a session with the session whose subagent it is.
 */

/** What each of OMP's tools does; any other may write anything. A `task` subagent is a session of its own. */
const OMP_TOOLS: Readonly<Record<string, "edit" | "command" | "read" | "dispatch">> = {
  edit: "edit",
  write: "edit",
  ast_edit: "edit",
  apply_patch: "edit",
  bash: "command",
  read: "read",
  grep: "read",
  glob: "read",
  find: "read",
  ls: "read",
  lsp: "read",
  web_search: "read",
  fetch: "read",
  search: "read",
  task: "dispatch",
  // Waiting on a subagent writes nothing; the subagent's own calls are its writes.
  wait: "dispatch",
};

/** What an OMP tool's call does. OMP's calls name no folder, so an edit's relative paths resolve from the session's. */
function ompEffect(toolName: string, input: unknown, cwd: string): CallEffect {
  switch (Object.hasOwn(OMP_TOOLS, toolName) ? OMP_TOOLS[toolName] : undefined) {
    case "edit": return editEffect(input, cwd);
    case "command": return commandEffect(input, hostShell("omp"));
    case "read": return { kind: "read" };
    case "dispatch": return { kind: "dispatch" };
    default: return { kind: "other" };
  }
}

/** The event of OMP's `tool_call`, in the session folder `cwd`. */
export function ompCallEvent(
  sessionId: string,
  call: { readonly toolCallId: string; readonly toolName: string; readonly input: unknown },
  cwd: string,
): AdapterEvent {
  return {
    kind: "call",
    eventId: `tool-call:${call.toolCallId}`,
    sessionId,
    toolCallId: call.toolCallId,
    toolName: call.toolName,
    input: call.input,
    effect: ompEffect(call.toolName, call.input, cwd),
  };
}

/** OMP's session `sessionId`, started by the session whose pending subagent spawn it takes, if one is pending. */
export function ompSession(sessionId: string, cwd: string): AdapterSession & { host: "omp" } {
  const dispatchedBy = takeSubagentSpawn(sessionId);
  return { host: "omp", sessionId, cwd, ...(dispatchedBy === undefined ? {} : { dispatchedBy }) };
}
