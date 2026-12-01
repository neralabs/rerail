import { rm } from "node:fs/promises";
import { basename, dirname, join } from "node:path";
import { answeredFacts, hookText, type AdapterDelivery, type RerailEventLoop } from "../../engine/adapter-contract.js";
import { readLedgerFile, writeLedgerFile } from "../../engine/storage/ledger-paths.js";
import { codexHookEvents, shellPatchCall, shellPatchResults } from "./codex-event-adapter.js";
import {
  deliveryConflicts,
  deliveryRules,
  holdStopSteers,
  pendingPath,
  routeDeliveries,
  steerHookOutput,
  type EventTable,
  type HeldDelivery,
  type HookInput,
  type HookOutput,
  type SteerLines,
} from "../../harness/hook-adapter.js";
import { conflictLine, headlineText, steerHeadlines } from "../../engine/code-rule/rerail-steer.js";
import { linkDeliveries, linkedByAnswer, presentedSessionStartNote } from "../../presentation/session-presentation.js";

const CODEX_EVENTS: EventTable = {
  SessionStart: true,
  UserPromptSubmit: true,
  PreToolUse: true,
  PostToolUse: true,
  Stop: true,
};

/** Events whose `additionalContext` reaches the model; Codex adds it as a developer message. */
const CONTEXT_EVENTS: EventTable = {
  SessionStart: true,
  UserPromptSubmit: true,
  PreToolUse: true,
  PostToolUse: true,
};

const { required: requiredText } = hookText("Codex");

export function supportsCodexHook(input: HookInput): boolean {
  return CODEX_EVENTS[requiredText(input, "hook_event_name")] === true;
}

/**
 * The person's lines, one per rule and one per conflict a note surfaces; Codex draws hook text as plain text with no
 * links, so each prints its link after it.
 */
const steerLines: SteerLines = deliveries => {
  const lines = [
    ...steerHeadlines(deliveryRules(deliveries)).map(headline => headlineText(headline, "plain")),
    ...deliveryConflicts(deliveries).map(conflict => conflictLine(conflict, "plain")),
  ];
  return lines.length === 0 ? {} : { systemMessage: lines.join("\n") };
};

/**
 * Steers reach the model as `additionalContext` and the person as one `systemMessage` line per rule, in the same
 * output (`steerHookOutput`). `Stop` carries neither: Codex records a `Stop` block's reason as the user's turn, so
 * its steers wait, line and all, for the next context event (`holdStopSteers`). `note` is the session-start note,
 * which only the model sees.
 */
export function codexHookOutput(hook: string, deliveries: readonly HeldDelivery[], note?: string): HookOutput {
  return steerHookOutput(hook, deliveries, CONTEXT_EVENTS, steerLines, note);
}

/** The ids of the shell patch calls waiting in `path` for their result (`shellPatchCall`). */
async function openPatches(path: string): Promise<string[]> {
  const text = await readLedgerFile(path, dirname(path));
  const parsed: unknown = text === undefined ? [] : JSON.parse(text);
  return Array.isArray(parsed) ? parsed.filter((id): id is string => typeof id === "string") : [];
}

export async function handleCodexEvent(
  input: HookInput,
  eventLoop: RerailEventLoop,
  storageRoot: string,
): Promise<HookOutput> {
  const hook = requiredText(input, "hook_event_name");
  const sessionId = requiredText(input, "session_id");
  const deliveries: AdapterDelivery[] = [];
  const path = pendingPath(storageRoot, "codex", sessionId);
  // The session's shell patches wait for their result beside its held steers (`<digest>.patches`), read and written
  // under its lock. They end before this hook's own event: taken first, so no other hook ends them again.
  const patches = join(dirname(path), `${basename(path, ".json")}.patches`);
  const open = await openPatches(patches);
  if (open.length > 0) await rm(patches, { force: true });
  for (const event of [...shellPatchResults(input, open), ...codexHookEvents(input)]) deliveries.push(...await eventLoop.ingest(event));
  // Read again: a hook of the session may have written the file while this one's events went out without the lock.
  const patchCall = shellPatchCall(input);
  if (patchCall !== undefined) await writeLedgerFile(patches, dirname(patches), JSON.stringify([...await openPatches(patches), patchCall]));
  // Left for a daemon that is not reading: the session's held steers wait in their file for the next hook it answers.
  if (eventLoop.untaken === true) return {};
  // The daemon's answer carries the note's link and rules and the steers' links; an older daemon's is read after it. A
  // steer held for a later event keeps this answer's links, so that event's answer need carry none.
  const answered = answeredFacts(eventLoop);
  const found = linkedByAnswer(deliveries, answered);
  if (hook === "Stop") {
    await holdStopSteers(path, found);
    return {};
  }
  // The runtime records no links; the rules point at this checkout's dashboard only here.
  const cwd = requiredText(input, "cwd");
  const note = hook === "SessionStart" ? await presentedSessionStartNote({ host: "codex", sessionId, cwd }, answered) : undefined;
  const routed = await routeDeliveries(path, hook, found, CONTEXT_EVENTS);
  // `linkDeliveries` copies each delivery, so a held steer keeps its `late` mark.
  return codexHookOutput(hook, await linkDeliveries(routed, cwd, answered), note);
}
