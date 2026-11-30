import { createHash } from "node:crypto";
import { rm } from "node:fs/promises";
import { dirname } from "node:path";
import { z } from "zod/v4";
import { stableJsonText } from "../../engine/stable-json.js";
import { readLedgerFile, writeLedgerFile } from "../../engine/storage/ledger-paths.js";
import type { HookInput } from "../../harness/hook-adapter.js";

/**
 * The session's latest tool calls as their `preToolUse` named them, beside its held steers' file (`<pending>.calls`,
 * read and written under the session's lock), newest last: each call's id under its tool and input.
 */
const CALLS_SUFFIX = ".calls";
const callsSchema = z.array(z.object({ key: z.string(), toolUseId: z.string() }).strict());
type KeptCall = z.infer<typeof callsSchema>[number];

/** How many calls the file keeps. A failure comes right after its call, so only the latest ever pair. */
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
 * `tool_use_id` (seen in its cloud agents, for a Read of a missing file), though its `preToolUse` named the call. Each
 * `preToolUse` is kept by its tool and input, and such a failure takes the id of the latest call it matches, so its
 * result ends that call. A failure that matches none gets an id of its own: its result is recorded, and the call it
 * failed ends with the turn, as an interrupted call does. The caller holds the session's lock.
 */
export async function withToolUseId(input: HookInput, pending: string): Promise<HookInput> {
  const hook = input.hook_event_name;
  const toolUseId = typeof input.tool_use_id === "string" && input.tool_use_id.trim() !== "" ? input.tool_use_id : undefined;
  if (hook === "preToolUse" && toolUseId !== undefined) {
    const key = callKey(input);
    if (key === undefined) return input;
    const calls = [...await readCalls(pending), { key, toolUseId }].slice(-KEPT_CALLS);
    await writeLedgerFile(`${pending}${CALLS_SUFFIX}`, dirname(pending), JSON.stringify(calls));
    return input;
  }
  if (hook !== "postToolUseFailure" || toolUseId !== undefined) return input;
  const key = callKey(input);
  const call = key === undefined ? undefined : (await readCalls(pending)).findLast(kept => kept.key === key);
  return { ...input, tool_use_id: call?.toolUseId ?? unpairedFailureId(input) };
}

/** An id for a failure no kept call matches: the same for the same hook delivered twice, apart from any other. */
function unpairedFailureId(input: HookInput): string {
  const text = stableJsonText({ generation: input.generation_id, tool: input.tool_name, input: input.tool_input, error: input.error_message }) ?? "";
  return `unpaired-${createHash("sha256").update(text).digest("hex").slice(0, 16)}`;
}
