import { rm } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import {
  answeredFacts, hookText, type AdapterDelivery, type AdapterEvent, type AdapterSession, type CallEffect, type EventAnswerFacts, type RerailEventLoop,
  type SteerRule,
} from "../../engine/adapter-contract.js";
import { commandEffect, editEffect, hostShell, namedPaths } from "../../harness/tool-inputs.js";
import { missedSteerDigestEnabled } from "../../engine/experimental-features.js";
import { ingestCursorTranscript, transcriptCarriesText } from "./cursor-transcript.js";
import { cloudSessionStart, owedCloudNote, recordCloudNoteGiven, recordLeftCloudStart } from "./cursor-cloud-session.js";
import { forgetToolCalls, pairsByMatch, recordsToolCall, recordToolCall, withToolUseId } from "./cursor-tool-calls.js";
import {
  deliveryRuleIds,
  deliveryRules,
  deliveryText,
  pendingPath,
  persistPending,
  prepareGuidanceOutput,
  routeDeliveries,
  SessionLockTimeoutError,
  type HookInput,
  type HookOutput,
  type SessionLock,
  withSessionLock,
} from "../../harness/hook-adapter.js";
import { headlineText, steerHeadlines } from "../../engine/code-rule/rerail-steer.js";
import { linkDeliveries, linkedByAnswer, presentedSessionStartNote } from "../../presentation/session-presentation.js";
import { steers } from "../../engine/catalog/rule-mode.js";

export type CursorHookInput = HookInput;
export type CursorHookOutput = HookOutput;

const { required: requiredText, optional: optionalText } = hookText("Cursor");

/**
 * The `stop` hook's `loop_count` (how many follow-ups its stop hooks have already submitted in a row) at which Rerail
 * adds no more: a follow-up whose fix brings new findings could otherwise loop until Cursor's own `loop_limit` (5 by
 * default) ends it. Steers not followed up wait in the pending file for the next tool result or session start.
 */
export const CURSOR_FOLLOWUP_LOOP_LIMIT = 3;

/** 0 on a run's first stop; a missing or malformed count reads as that. */
function parseLoopCount(value: unknown): number {
  return typeof value === "number" && Number.isInteger(value) && value >= 0 ? value : 0;
}

/** A drive-letter path in each form Cursor may send it on Windows: `C:\repo`, `C:/repo`, `/c:/repo` (a URI's path), `/c/repo`. */
const WINDOWS_DRIVE_PATH = /^(?:\/([A-Za-z]):?|([A-Za-z]):)(?=[\\/]|$)/u;

/** `value` decoded when it is a `file:` URI, as a path for the platform; a URI Node cannot read stays as sent. */
function fileUrlPath(value: string, windows: boolean): string {
  if (!value.startsWith("file:")) return value;
  try {
    return fileURLToPath(value, { windows });
  } catch {
    return value;
  }
}

/**
 * A path from a Cursor payload as a path on this machine: a `file:` URI decoded and, on Windows, a drive-letter path in
 * any of the forms of `WINDOWS_DRIVE_PATH` written `C:\repo`. Any other path stays as sent.
 */
function cursorPath(value: string, platform: NodeJS.Platform): string {
  const path = fileUrlPath(value, platform === "win32");
  const drive = platform === "win32" ? WINDOWS_DRIVE_PATH.exec(path) : null;
  if (drive === null) return path;
  const rest = path.slice(drive[0].length).replaceAll("/", "\\");
  return `${(drive[1] ?? drive[2] ?? "").toUpperCase()}:${rest === "" ? "\\" : rest}`;
}

/**
 * The session's folder: the workspace root holding the hook's `cwd`, else the first workspace root, else `cwd`. A tool
 * call's hook names the folder the call runs in as its `cwd`, which may be another worktree: that is the call's folder
 * ({@link cursorCallFolder}), and the session stays where its workspace is.
 */
export function cursorWorkspace(input: CursorHookInput, platform: NodeJS.Platform = process.platform): string {
  const cwd = cursorCallFolder(input, platform);
  const roots = Array.isArray(input.workspace_roots)
    ? input.workspace_roots.filter((root): root is string => typeof root === "string" && root.trim() !== "").map(root => cursorPath(root, platform))
    : [];
  const holding = cwd === undefined ? undefined : roots.find(root => folderHolds(root, cwd, platform));
  return holding ?? roots[0] ?? cwd ?? process.cwd();
}

/** The folder the hook's `cwd` names, as a path on this machine; undefined where it names none. */
export function cursorCallFolder(input: CursorHookInput, platform: NodeJS.Platform = process.platform): string | undefined {
  const cwd = optionalText(input, "cwd");
  return cwd === undefined ? undefined : cursorPath(cwd, platform);
}

/** Whether `folder` is `root` or below it, letter case aside on Windows. */
function folderHolds(root: string, folder: string, platform: NodeJS.Platform): boolean {
  const separator = platform === "win32" ? "\\" : "/";
  const [top, path] = platform === "win32" ? [root.toLowerCase(), folder.toLowerCase()] : [root, folder];
  const prefix = top.endsWith(separator) ? top : `${top}${separator}`;
  return path === top || path.startsWith(prefix);
}

export function cursorSession(input: CursorHookInput): AdapterSession {
  return {
    host: "cursor",
    sessionId: optionalText(input, "session_id") ?? requiredText(input, "conversation_id"),
    cwd: cursorWorkspace(input),
  };
}

/**
 * Cursor's tools by what they do: its edit tools write the files their input names, its shell tools run a command, its
 * search and read tools only read. Any other tool (an MCP tool's, a subagent's) may write anything.
 */
const CURSOR_TOOLS: Readonly<Record<string, "edit" | "command" | "read">> = {
  Write: "edit",
  Edit: "edit",
  MultiEdit: "edit",
  StrReplace: "edit",
  Delete: "edit",
  ApplyPatch: "edit",
  Shell: "command",
  Terminal: "command",
  Read: "read",
  Grep: "read",
  Glob: "read",
  LS: "read",
  Search: "read",
  codebase_search: "read",
};

/**
 * What a Cursor tool call does, read from its tool's name and its input. The paths an edit names may be `file:` URIs or
 * any of Windows' drive forms, so each is read as a path on this machine first; a relative one is read from `folder`.
 */
export function cursorCallEffect(toolName: string, input: unknown, folder: string, platform: NodeJS.Platform = process.platform): CallEffect {
  switch (Object.hasOwn(CURSOR_TOOLS, toolName) ? CURSOR_TOOLS[toolName] : undefined) {
    case "edit": return editEffect({ paths: namedPaths(input).map(path => cursorPath(path, platform)) }, folder);
    case "command": return commandEffect(input, hostShell("cursor", platform));
    case "read": return { kind: "read" };
    default: return { kind: "other" };
  }
}

function eventId(input: CursorHookInput, suffix: string): string {
  const descriptor = cursorSession(input);
  const generation = optionalText(input, "generation_id");
  const generationSuffix = generation === undefined ? "" : `:${generation}`;
  return `${descriptor.sessionId}:${suffix}${generationSuffix}`;
}

export function cursorHookEvent(input: CursorHookInput): AdapterEvent {
  const hook = requiredText(input, "hook_event_name");
  const descriptor = cursorSession(input);
  switch (hook) {
    case "sessionStart":
      return { kind: "session-start", eventId: eventId(input, "session-start"), session: descriptor };
    case "sessionEnd":
      return {
        kind: "session-end",
        eventId: eventId(input, "session-end"),
        sessionId: descriptor.sessionId,
        session: descriptor,
      };
    case "beforeSubmitPrompt":
      return {
        kind: "user-prompt",
        eventId: eventId(input, "prompt"),
        sessionId: descriptor.sessionId,
        session: descriptor,
        text: requiredText(input, "prompt"),
      };
    case "afterAgentResponse":
      return {
        kind: "assistant-message",
        eventId: eventId(input, "assistant"),
        sessionId: descriptor.sessionId,
        session: descriptor,
        messageId: optionalText(input, "generation_id") ?? eventId(input, "assistant-message"),
        text: requiredText(input, "text"),
      };
    case "preToolUse": {
      const toolUseId = requiredText(input, "tool_use_id");
      const toolName = requiredText(input, "tool_name");
      const callFolder = cursorCallFolder(input);
      return {
        kind: "call",
        eventId: `${descriptor.sessionId}:tool-call:${toolUseId}:${toolName}`,
        toolCallId: toolUseId,
        sessionId: descriptor.sessionId,
        session: descriptor,
        toolName,
        input: input.tool_input,
        // The folder the call runs in, as its hook names it; none where only the workspace root says.
        ...(callFolder === undefined ? {} : { cwd: callFolder }),
        // A relative path is read from the call's folder, or without one from the workspace root.
        effect: cursorCallEffect(toolName, input.tool_input, callFolder ?? descriptor.cwd),
      };
    }
    case "postToolUse":
    case "postToolUseFailure": {
      const toolUseId = requiredText(input, "tool_use_id");
      const toolName = requiredText(input, "tool_name");
      const failed = hook === "postToolUseFailure";
      return {
        kind: "result",
        eventId: `${descriptor.sessionId}:tool-result:${toolUseId}:${toolName}:${failed ? "failure" : "success"}`,
        toolCallId: toolUseId,
        sessionId: descriptor.sessionId,
        session: descriptor,
        toolName,
        output: failed ? input.error_message : input.tool_output,
        failed,
      };
    }
    case "stop":
      return {
        kind: "turn-end",
        eventId: eventId(input, "turn"),
        sessionId: descriptor.sessionId,
        session: descriptor,
        text: "",
      };
    default:
      throw new Error(`Unsupported Cursor hook event: ${hook}`);
  }
}

/**
 * Cursor shows the person nothing from a hook, so the model is asked to relay each steer's one line itself. Cursor's
 * chat renders markdown, so the `why?` link sits on the word.
 */
function relayedSteer(content: string, rules: readonly SteerRule[]): string {
  const lines = steerHeadlines(rules).map(headline => headlineText(headline, "markdown"));
  if (lines.length === 0) return content;
  return `${content}\n\nCursor shows the user none of this. Begin your next reply with these lines, exactly as written:\n${lines.join("\n")}`;
}

/**
 * A session-start answer that tells the person `line`, after `why` the model is told it: Cursor shows the person
 * nothing from a hook, so the model is asked to relay it, as it relays a steer.
 */
function relayedFirst(why: string, line: string): CursorHookOutput {
  return {
    additional_context: `${why}, and Cursor shows the user nothing from Rerail. Begin your first reply with this line, exactly as written:\n${line}`,
  };
}

/**
 * `answerAutostartOff`'s line, that Rerail records nothing until its daemon runs, relayed through the model
 * (`relayedFirst`). The model is told no more than the line: a daemon that comes up later in the session checks what
 * follows.
 */
export function cursorRelayedLine(line: string): CursorHookOutput {
  return relayedFirst("Rerail checks nothing until its daemon runs", line);
}

/**
 * `offHereNote`'s line, that Rerail is off in a repository it was never started in, relayed through the model
 * (`relayedFirst`). The model is told only that much, so it does not act on Rerail being off.
 */
export function cursorOffHereLine(line: string): CursorHookOutput {
  return relayedFirst("Rerail is off in this repository", line);
}

/** `note` is the session-start note, which only the model sees. */
export function cursorHookOutput(hook: string, deliveries: readonly AdapterDelivery[], note?: string): CursorHookOutput {
  const content = deliveryText(deliveries);
  switch (hook) {
    case "beforeSubmitPrompt":
      return { continue: true };
    case "preToolUse":
      return { permission: "allow" };
    case "sessionStart":
    case "postToolUse": {
      const context = [note, content === undefined ? undefined : relayedSteer(content, deliveryRules(deliveries))].filter(text => text !== undefined).join("\n\n");
      if (context === "") return {};
      return content === undefined ? { additional_context: context } : prepareGuidanceOutput({ additional_context: context }, deliveryRuleIds(deliveries));
    }
    case "stop":
      // Cursor submits a stop hook's follow-up as the person's next message, so the agent acts on the steers before it yields.
      return content === undefined ? {} : prepareGuidanceOutput({ followup_message: relayedSteer(content, deliveryRules(deliveries)) }, deliveryRuleIds(deliveries));
    default:
      return {};
  }
}

/**
 * `lock` is the session's lock the hook holds, which a test that runs no hook leaves out. The transcript's sidecar is
 * read before its lines are checked and written after, so the hook keeps the lock through those checks: another hook of
 * the session writing the sidecar meanwhile would have its write undone. `cloud` says the hook runs on a Cursor cloud
 * agent's VM (`isCursorCloud`), where Cursor fires no `sessionStart`: the session's first hook then records its start
 * before its own event (`cloudSessionStart`), and its first `postToolUse` gives the model the note the start owes.
 */
export async function handleCursorEvent(
  received: CursorHookInput,
  eventLoop: RerailEventLoop,
  storageRoot: string,
  lock?: SessionLock,
  cloud = false,
): Promise<CursorHookOutput> {
  const hook = requiredText(received, "hook_event_name");
  const sessionId = cursorSession(received).sessionId;
  const path = pendingPath(storageRoot, "cursor", sessionId);
  const untaken = eventLoop.untaken === true;
  // A hook the daemon answers records its call here, under its lock. One that leaves its event holds no lock until the
  // event is left, and records its call then (`leftAnswer`), but for a failure without its call's id (`untakenPairing`).
  const { input, recorded } = untaken && pairsByMatch(received)
    ? await untakenPairing(received, path, storageRoot, sessionId)
    : { input: await withToolUseId(received, path), recorded: false };
  if (!untaken) await keptBy(lock, async () => await recordToolCall(input, path));
  const event = cursorHookEvent(input);
  const descriptor = event.session ?? cursorSession(input);
  const startLeft = cloud && hook !== "sessionStart" && await keptBy(lock, async () => await cloudSessionStart(hook, descriptor, eventLoop, storageRoot));
  // A cloud session's start left untaken records that the session sends its own text only once its event is left
  // (`leftAnswer`): its transcript carries none of it already.
  const transcriptOwnsText = hook !== "sessionStart" && !startLeft && await keptBy(lock, transcriptStep(input, descriptor, eventLoop, storageRoot));
  const deliveries = transcriptOwnsText && (hook === "afterAgentResponse" || hook === "stop")
    ? []
    : await eventLoop.ingest(event);
  if (untaken) return await leftAnswer(input, descriptor, storageRoot, { startLeft, recordsCall: !recorded && recordsToolCall(input) });
  return await answerCursorHook(input, { hook, descriptor, path, answered: answeredFacts(eventLoop), cloud }, deliveries);
}

/** How long a failure without its call's id that leaves its event waits for its session's lock before it pairs without it. */
const PAIRING_LOCK_WAIT_MS = 2_000;

/**
 * The input of a failure without its call's id that leaves its event (`pairsByMatch`), paired with an open call, and
 * whether that call is forgotten already. It pairs and forgets in one step under the session's lock, so two such
 * failures side by side never take the same call. A lock it does not get within {@link PAIRING_LOCK_WAIT_MS}, held by
 * a hook the daemon answers, costs it no event, as a hook that leaves its event loses none to a lock: it pairs without
 * the lock and forgets the call once its event is left (`leftAnswer`), where at worst two such failures take one id.
 */
async function untakenPairing(received: CursorHookInput, path: string, storageRoot: string, sessionId: string): Promise<{ input: CursorHookInput; recorded: boolean }> {
  try {
    return await withSessionLock(storageRoot, "cursor", sessionId, async () => {
      const input = await withToolUseId(received, path);
      await recordToolCall(input, path);
      return { input, recorded: true };
    }, { waitMs: PAIRING_LOCK_WAIT_MS });
  } catch (error) {
    if (!(error instanceof SessionLockTimeoutError)) throw error;
    return { input: await withToolUseId(received, path), recorded: false };
  }
}

/**
 * The answer of a hook that left its event for a daemon that is not reading: one with nothing to deliver, the session's
 * held steers waiting in their file for the next hook the daemon answers. A hook that writes one of the session's files
 * takes the session's lock for those writes alone, once its event is left, as such a hook holds no session lock; a
 * lock it is not given fails the hook with its event kept. A `beforeSubmitPrompt` records that the session sends its
 * own text (`transcriptCarriesText`); a tool call's hook that has not yet kept or forgotten its call does so
 * (`recordsCall`, `recordToolCall`); and a Cursor cloud session's first hook, which left the session's start before its
 * own event (`startLeft`), records that start with the note it still owes, and that the session sends its own text
 * (`recordLeftCloudStart`). A `sessionEnd` removes the held steers' file, as one the daemon answered does: no later hook
 * of the session reads it.
 */
async function leftAnswer(
  input: CursorHookInput,
  descriptor: AdapterSession,
  storageRoot: string,
  { startLeft, recordsCall }: { startLeft: boolean; recordsCall: boolean },
): Promise<CursorHookOutput> {
  const hook = requiredText(input, "hook_event_name");
  const path = pendingPath(storageRoot, "cursor", descriptor.sessionId);
  if (hook === "beforeSubmitPrompt" || startLeft || recordsCall) {
    await withSessionLock(storageRoot, "cursor", descriptor.sessionId, async () => {
      if (startLeft) await recordLeftCloudStart(storageRoot, descriptor.sessionId, hook);
      if (hook === "beforeSubmitPrompt") await transcriptCarriesText(input, descriptor, storageRoot);
      if (recordsCall) await recordToolCall(input, path);
    });
  }
  if (hook === "sessionEnd") await Promise.all([rm(path, { force: true }), forgetToolCalls(path)]);
  return cursorHookOutput(hook, []);
}

/** Where a hook the daemon answered stands: its hook and session, the session's held steers' file and the answer's facts. */
interface AnsweredHook {
  hook: string;
  descriptor: AdapterSession;
  path: string;
  answered: EventAnswerFacts;
  /** The hook runs on a Cursor cloud agent's VM (`isCursorCloud`). */
  cloud: boolean;
}

/** The answer of a hook the daemon answered with `deliveries`: the session's held steers routed through its file. */
async function answerCursorHook(
  input: CursorHookInput,
  at: AnsweredHook,
  deliveries: readonly AdapterDelivery[],
): Promise<CursorHookOutput> {
  const { hook, path } = at;
  switch (hook) {
    case "beforeSubmitPrompt":
      // A steer held for a later event keeps this answer's links, so that event's answer need carry none.
      await persistPending(path, linkedByAnswer(deliveries.filter(delivery => steers(delivery.requested)), at.answered), hook);
      return cursorHookOutput(hook, []);
    case "sessionEnd":
      await Promise.all([rm(path, { force: true }), forgetToolCalls(path)]);
      return {};
    default:
      return cursorAnswer(input, at, deliveries);
  }
}

/**
 * The hook's read of the transcript: its unread lines through `eventLoop`, or, while the daemon is not reading
 * (`RerailEventLoop.untaken`), only whether the transcript carries the session's text, so its lines stay unread for the
 * next hook the daemon answers, which sends them through the rules. A session's `beforeSubmitPrompt` says the session
 * sends its own text from then on, so the transcript carries none of it: the read records that, and a hook that leaves
 * its event records it once the event is left (`leftAnswer`). Such a hook holds no lock here, so it leaves a damaged
 * sidecar as it is, for the next hook that holds it.
 */
function transcriptStep(input: CursorHookInput, descriptor: AdapterSession, eventLoop: RerailEventLoop, storageRoot: string): () => Promise<boolean> {
  if (eventLoop.untaken !== true) return async () => await ingestCursorTranscript(input, descriptor, linkingByAnswer(eventLoop), storageRoot);
  if (input.hook_event_name === "beforeSubmitPrompt") return async () => false;
  return async () => await transcriptCarriesText(input, descriptor, storageRoot, { repair: false });
}

/**
 * `eventLoop`, its deliveries linked with the facts of the answers that found them (`linkedByAnswer`): the steers the
 * transcript's lines find are held for a later hook, whose own answer usually links nothing.
 */
function linkingByAnswer(eventLoop: RerailEventLoop): RerailEventLoop {
  return { ingest: async event => linkedByAnswer(await eventLoop.ingest(event), answeredFacts(eventLoop)) };
}

/** Runs `work` while `lock` is kept, or as it is when there is no lock. */
async function keptBy<T>(lock: SessionLock | undefined, work: () => Promise<T>): Promise<T> {
  return await (lock === undefined ? work() : lock.kept(work));
}

/**
 * What a hook answers Cursor with: the steers waiting for an event that can carry them, each linked to this checkout's
 * dashboard, and at a session's start the note only the model reads. The daemon's answer (`answered`) carries the
 * note's link and rules and the steers' links; an older daemon's is read after it. On a Cursor cloud agent's VM the
 * note its session's start owes goes out with the session's first `postToolUse` instead (`owedCloudNote`).
 */
async function cursorAnswer(
  input: CursorHookInput,
  { hook, descriptor, path, answered, cloud }: AnsweredHook,
  deliveries: readonly AdapterDelivery[],
): Promise<CursorHookOutput> {
  const available = await routeDeliveries(path, hook, linkedByAnswer(deliveries, answered), {
    // Cursor only exposes preToolUse.agent_message when a tool is denied.
    // Preserve the steer until a post-tool result can actually carry it.
    sessionStart: true, postToolUse: true,
    // The end of the agent's run carries what is waiting, until the follow-ups reach the bound: on a Cursor cloud
    // agent's VM, where a steer held past the turn's end may wait for a turn that boots a new VM, whose Rerail holds
    // none of it (CC-8); elsewhere only with the experimental missed-steer digest, the turn end's digest included (from
    // the transcript too, which records it among the pending steers). Only a run that ended on its own (`status`
    // "completed", or none, as an older Cursor sends), never one the person aborted or that failed: Cursor submits the
    // follow-up as the person's next message, which would start the agent again.
    ...((cloud || missedSteerDigestEnabled()) && (input.status === undefined || input.status === "completed")
      && parseLoopCount(input.loop_count) < CURSOR_FOLLOWUP_LOOP_LIMIT ? { stop: true } : {}),
  });
  // The runtime records no links; the rules point at this checkout's dashboard only here.
  return cursorHookOutput(hook, await linkDeliveries(available, descriptor.cwd, answered), await answerNote(hook, { descriptor, path, answered, cloud }));
}

/** The session-start note this hook's answer carries: at a session's start, or a Cursor cloud session's first `postToolUse`. */
async function answerNote(hook: string, { descriptor, path, answered, cloud }: Omit<AnsweredHook, "hook">): Promise<string | undefined> {
  if (hook === "postToolUse") return cloud ? await owedCloudNote(path, descriptor, answered) : undefined;
  if (hook !== "sessionStart") return undefined;
  if (cloud) await recordCloudNoteGiven(path);
  return await presentedSessionStartNote(descriptor, answered);
}
