import { createHash } from "node:crypto";
import { rm } from "node:fs/promises";
import { dirname } from "node:path";
import { z } from "zod/v4";
import { stableJsonText } from "../../engine/stable-json.js";
import { readLedgerFile } from "../../engine/storage/ledger-paths.js";
import { CURSOR_TOOL_CALLS, writeRecord } from "../../runtime/session-records.js";
import type { HookInput } from "../../harness/hook-adapter.js";

/**
 * The session's open tool calls as their `preToolUse` named them, beside its held steers' file (`<pending>.calls`,
 * written under the session's lock, and replaced whole, so a read without it sees one whole version), newest last:
 * each call's id under its tool and input. A call leaves it when its result or failure arrives.
 */
const CALLS_SUFFIX = ".calls";
const callsSchema = z.array(z.object({ key: z.string(), toolUseId: z.string() }).strict());
type KeptCall = z.infer<typeof callsSchema>[number];

/** How many open calls the file keeps: calls whose end never came (interrupted ones) fall out of it. */
const KEPT_CALLS = 64;

/** Removes the session's kept calls, at its end, with its held steers' file. */
export async function forgetToolCalls(pending: string): Promise<void> {
  await rm(`${pending}${CALLS_SUFFIX}`, { force: true });
}

/** A call's tool and input as one key, the same in its `preToolUse` and its `postToolUseFailure`. */
function callKey(input: HookInput): string | undefined {
  const tool = input.tool_name;
  const toolInput = stableJsonText(input.tool_input ?? null);
  if (typeof tool !== "string" || tool === "" || toolInput === undefined) return undefined;
  return createHash("sha256").update(tool).update("\0").update(toolInput).digest("hex");
}

async function readCalls(pending: string): Promise<KeptCall[]> {
  const text = await readLedgerFile(`${pending}${CALLS_SUFFIX}`, dirname(pending));
  if (text === undefined) return [];
  try {
    return callsSchema.parse(JSON.parse(text));
  } catch {
    return [];
  }
}

/**
 * The hook's input with a tool call id wherever Cursor left it out. Cursor sends a `postToolUseFailure` with an empty
 * `tool_use_id` (seen in its cloud agents, for a Read of a missing file), though its `preToolUse` named the call. Such a
 * failure ({@link pairsByMatch}) takes the id of the latest open call it matches by tool and input (`recordToolCall`
 * keeps them), so its result ends that call. A failure that matches none gets an id of its own: its result is recorded,
 * and the call it failed ends with the turn, as an interrupted call does. It only reads the calls' file: a caller that
 * may run beside another such failure of the session holds the session's lock through this and `recordToolCall`, so
 * the two never take the same call.
 */
export async function withToolUseId(input: HookInput, pending: string): Promise<HookInput> {
  if (!pairsByMatch(input)) return input;
  const key = callKey(input);
  const call = key === undefined ? undefined : (await readCalls(pending)).findLast(kept => kept.key === key);
  return { ...input, tool_use_id: call?.toolUseId ?? unpairedFailureId(input) };
}

/** Whether the hook is a failure without its call's id, which {@link withToolUseId} pairs with an open call. */
export function pairsByMatch(input: HookInput): boolean {
  return input.hook_event_name === "postToolUseFailure" && toolUseIdOf(input) === undefined;
}

/** Whether {@link recordToolCall} may change the calls' file for this hook, given its input with its id. */
export function recordsToolCall(input: HookInput): boolean {
  return callStep(input) !== undefined;
}

/**
 * Keeps the call a `preToolUse` names as open, and forgets the call a result or failure ends (its input as
 * {@link withToolUseId} gave it), so a later failure without an id never takes the id of a call that already ended. The
 * caller holds the session's lock.
 */
export async function recordToolCall(input: HookInput, pending: string): Promise<void> {
  const step = callStep(input);
  if (step === undefined) return;
  const file = `${pending}${CALLS_SUFFIX}`;
  const calls = await readCalls(pending);
  if (step.opens) {
    const key = callKey(input);
    if (key !== undefined) await writeRecord(CURSOR_TOOL_CALLS, file, [...calls, { key, toolUseId: step.toolUseId }].slice(-KEPT_CALLS));
    return;
  }
  const open = calls.filter(call => call.toolUseId !== step.toolUseId);
  if (open.length !== calls.length) await writeRecord(CURSOR_TOOL_CALLS, file, open);
}

/** The call a hook opens (`preToolUse`) or ends (`postToolUse`, `postToolUseFailure`), by its id; none for any other. */
function callStep(input: HookInput): { opens: boolean; toolUseId: string } | undefined {
  const hook = input.hook_event_name;
  const toolUseId = toolUseIdOf(input);
  if (toolUseId === undefined) return undefined;
  if (hook === "preToolUse") return { opens: true, toolUseId };
  return hook === "postToolUse" || hook === "postToolUseFailure" ? { opens: false, toolUseId } : undefined;
}

function toolUseIdOf(input: HookInput): string | undefined {
  return typeof input.tool_use_id === "string" && input.tool_use_id.trim() !== "" ? input.tool_use_id : undefined;
}

/** An id for a failure no kept call matches: the same for the same hook delivered twice, apart from any other. */
function unpairedFailureId(input: HookInput): string {
  const text = stableJsonText({ generation: input.generation_id, tool: input.tool_name, input: input.tool_input, error: input.error_message }) ?? "";
  return `unpaired-${createHash("sha256").update(text).digest("hex").slice(0, 16)}`;
}
