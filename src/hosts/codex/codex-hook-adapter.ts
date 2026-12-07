import { rm } from "node:fs/promises";
import { basename, dirname, join } from "node:path";
import { answeredFacts, hookText, type AdapterDelivery, type RerailEventLoop } from "../../engine/adapter-contract.js";
import { writeLedgerFile } from "../../engine/storage/ledger-paths.js";
import { heldList, readHeldList } from "../../harness/pending/held-file.js";
import { codexHookEvents, shellPatchCall, shellPatchResults } from "./codex-event-adapter.js";
import {
  deliveryConflicts,
  deliveryRules,
  holdStopSteers,
  pendingPath,
  routeDeliveries,
  steerHookOutput,
  withSessionLock,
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

/**
 * The session's shell patch calls waiting for their result. A call whose result no hook sends ends with the agent's
 * turn, as a call with no result does.
 */
const WAITING_PATCHES = heldList(
  "Codex's shell patch calls waiting for their results",
  "the calls it held are checked when the agent's turn ends",
);

/**
 * The ids of the shell patch calls waiting in `path` for their result (`shellPatchCall`); a file that does not parse
 * holds none (`readHeldList`), named in the log for the hook `hook`.
 */
async function openPatches(path: string, hook: string): Promise<string[]> {
  return (await readHeldList(path, WAITING_PATCHES, hook)).filter((id): id is string => typeof id === "string");
}

/** Adds `ids` to the shell patch calls waiting in `path`, each once, for the hook `hook`; with none left, the file goes. */
async function keepPatches(path: string, ids: readonly string[], hook: string): Promise<void> {
  const waiting = [...new Set([...await openPatches(path, hook), ...ids])];
  if (waiting.length === 0) await rm(path, { force: true });
  else await writeLedgerFile(path, dirname(path), JSON.stringify(waiting));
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
  // under its lock: a hook the daemon answers holds it but while its events go out; one that leaves its events takes it
  // for these reads and writes alone (`RerailEventLoop.untaken`). They end before this hook's own event: taken first, so
  // no other hook ends them again, and put back when their results could not go out.
  const locked = <T>(work: () => Promise<T>): Promise<T> =>
    eventLoop.untaken === true ? withSessionLock(storageRoot, "codex", sessionId, async () => await work()) : work();
  const patches = join(dirname(path), `${basename(path, ".json")}.patches`);
  const open = await locked(async () => {
    const waiting = await openPatches(patches, hook);
    if (waiting.length > 0) await rm(patches, { force: true });
    return waiting;
  });
  try {
    for (const event of [...shellPatchResults(input, open), ...codexHookEvents(input)]) deliveries.push(...await eventLoop.ingest(event));
  } catch (error) {
    if (open.length > 0) await locked(() => keepPatches(patches, open, hook));
    throw error;
  }
  // Read again: a hook of the session may have written the file while this one's events went out without the lock.
  const patchCall = shellPatchCall(input);
  if (patchCall !== undefined) await locked(() => keepPatches(patches, [patchCall], hook));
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
