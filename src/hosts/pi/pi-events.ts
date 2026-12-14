import type { AdapterEvent, AdapterSession, CallEffect } from "../../engine/adapter-contract.js";
import { commandEffect, editEffect, hostShell } from "../../harness/tool-inputs.js";

/**
 * Pi's side of the harness boundary (docs/attribution-registry.md, "Harness boundary"): what each of its tools does, and
 * the session that started this one. A `pi` started from a Pi session's shell inherits the environment of the process
 * that started it, so a session's lineage travels in `RERAIL_SESSION_ID`. `rerail_fix` starts its child with no
 * extensions: that child is no session.
 */

/** The variable naming the session whose process started this one. */
const LINEAGE_KEY = "RERAIL_SESSION_ID";

/**
 * What a Pi tool's call does: its edit tools write the files they name, `bash` runs a command. `rerail_fix` runs a
 * child pi with no extensions, which is no session of its own: what it writes is the calling session's, as any tool's.
 */
function piEffect(toolName: string, input: unknown, cwd: string): CallEffect {
  switch (toolName) {
    case "edit":
    case "write":
      return editEffect(input, cwd);
    case "bash":
      return commandEffect(input, hostShell("pi"));
    case "read":
    case "grep":
    case "find":
    case "ls":
      return { kind: "read" };
    default:
      return { kind: "other" };
  }
}

/** Pi's tool call as an event, with what it does; Pi's calls name no folder, so a relative path is read from the session's `cwd`. */
export function piCallEvent(sessionId: string, call: { toolCallId: string; toolName: string; input: unknown }, cwd: string): AdapterEvent {
  return {
    kind: "call", eventId: `tool-call:${call.toolCallId}`, sessionId, toolCallId: call.toolCallId, toolName: call.toolName, input: call.input,
    effect: piEffect(call.toolName, call.input, cwd),
  };
}

/** Pi's session, started by the session named in the environment it inherited, when that is another one. */
export function piSession(sessionId: string, cwd: string, env: NodeJS.ProcessEnv): AdapterSession & { host: "pi" } {
  const parent = env[LINEAGE_KEY];
  const session = { host: "pi", sessionId, cwd } satisfies AdapterSession & { host: "pi" };
  return parent === undefined || parent.trim() === "" || parent === sessionId ? session : { ...session, dispatchedBy: { sessionId: parent } };
}

/** Names `sessionId` in `env`, so a pi process started from it afterwards inherits its lineage. */
export function passLineage(env: NodeJS.ProcessEnv, sessionId: string): void {
  env[LINEAGE_KEY] = sessionId;
}
