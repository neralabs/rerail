import { open, rm } from "node:fs/promises";
import { dirname } from "node:path";
import {
  answeredFacts, hookText, type AdapterDelivery, type AdapterEvent, type AdapterSession, type EventAnswerFacts,
} from "../../engine/adapter-contract.js";
import { shellWord } from "../../engine/command-line.js";
import { linePrefix } from "../../engine/storage/file-lines.js";
import { readLedgerFile } from "../../engine/storage/ledger-paths.js";
import { CLAUDE_BACKGROUND_MARK, writeFixedRecord } from "../../runtime/session-records.js";
import { claudeHookEvents, claudeWorkspace, supportsClaudeHook } from "./claude-event-adapter.js";
import {
  deliveryConflicts,
  deliveryRules,
  holdStopSteers,
  pendingPath,
  routeDeliveries,
  sessionFilesMayExist,
  steerHookOutput,
  withSessionFiles,
  type EventTable,
  type HeldDelivery,
  type HookEventLoop,
  type HookInput,
  type HookOutput,
  type SessionLock,
  type SteerLines,
} from "../../harness/hook-adapter.js";
import { conflictLine, headlineText, steerHeadlines, type HeadlineLinkStyle } from "../../engine/code-rule/rerail-steer.js";
import { hookSessionStartNote, linkedByAnswer, linkHookDeliveries } from "../../runtime/daemon/hook-presentation.js";
import { terminalDrawsHyperlinks } from "../../presentation/terminal-hyperlinks.js";
import { colourDepth, rerailMark } from "../../presentation/rerail-mark.js";

export { supportsClaudeHook };

/**
 * Events whose `additionalContext` reaches the model beside a tool call, at the session's start, or at `Stop`, where
 * Claude Code shows it as `Stop hook feedback` and continues the turn so the agent can act on it. Claude Code takes
 * `Stop` context from 2.1.163 (2.1.162 reports a Stop hook error and drops it), and its `Stop` input carries the
 * `prompt_id` the turn end needs only from 2.1.196, so a `Stop` this hook answers always reaches the agent; an older
 * one fails before it touches the held steers or records a receipt.
 * `SubagentStop`'s reaches the subagent as `Stop`'s reaches the session's agent, and keeps it working.
 * `UserPromptSubmit`'s lands inside the person's own turn, so a steer held then waits for the next tool call or `Stop`;
 * `SubagentStart`'s would reach the subagent before it has done anything, so a steer waits for its first tool call.
 */
const CONTEXT_EVENTS: EventTable = {
  SessionStart: true,
  PreToolUse: true,
  PostToolUse: true,
  PostToolUseFailure: true,
  Stop: true,
  SubagentStop: true,
};

const { required: requiredText, optional: optionalText } = hookText("Claude");

/**
 * The person's lines for `deliveries`, one per rule and one per conflict a note surfaces, as one `systemMessage`. Claude
 * Code prefixes it with `<Event>:<Tool> says:`; with more than one line a leading newline puts that prefix on its own
 * line, so the lines align.
 */
function steerLines(links: HeadlineLinkStyle, mark: string | undefined): SteerLines {
  return deliveries => {
    const lines = [
      ...steerHeadlines(deliveryRules(deliveries)).map(headline => headlineText(headline, links, mark)),
      ...deliveryConflicts(deliveries).map(conflict => conflictLine(conflict, links, mark)),
    ];
    if (lines.length === 0) return {};
    return { systemMessage: lines.length === 1 ? lines[0]! : `\n${lines.join("\n")}` };
  };
}

export interface ClaudeOutputOptions {
  /** The session-start note, which only the model sees. */
  readonly note?: string | undefined;
  /** How the `why?` link is drawn; `hyperlink` unless the terminal cannot draw OSC 8. */
  readonly links?: HeadlineLinkStyle;
  /** The coloured `R E R A I L` that stands for Rerail in the line (Claude Code draws ANSI colour); the plain word without. */
  readonly mark?: string | undefined;
}

/**
 * Steers reach the model as `additionalContext` and the person as one line per rule in `systemMessage` (Claude Code
 * shows it under the tool call, or at the turn's end), in the same output (`steerHookOutput`).
 */
export function claudeHookOutput(hook: string, deliveries: readonly HeldDelivery[], { note, links = "hyperlink", mark }: ClaudeOutputOptions = {}): HookOutput {
  return steerHookOutput(hook, deliveries, CONTEXT_EVENTS, steerLines(links, mark), note);
}

/**
 * At a session's start, the note only the model sees, with its dashboard link and rules from the daemon's answer
 * (`answered`); an older daemon's are read after its answer. Nothing at any other hook.
 */
async function sessionNote(hook: string, session: AdapterSession, answered: EventAnswerFacts): Promise<string | undefined> {
  if (hook !== "SessionStart") return undefined;
  return await hookSessionStartNote(session, answered);
}

export async function handleClaudeEvent(
  input: HookInput,
  eventLoop: HookEventLoop,
  storageRoot: string,
  env: NodeJS.ProcessEnv = process.env,
): Promise<HookOutput> {
  const { sessionLock: lock } = eventLoop;
  const hook = requiredText(input, "hook_event_name");
  const sessionId = requiredText(input, "session_id");
  const events = await withBackgroundKnown(claudeHookEvents(input), () => backgroundPath(storageRoot, sessionId), lock);
  const deliveries: AdapterDelivery[] = [];
  for (const event of events) deliveries.push(...await eventLoop.ingest(event));
  if (hook === "SessionStart") await passLineage(env, sessionId);
  // No later hook of the session reads its held steers, whether the daemon took its end or it was left untaken.
  if (hook === "SessionEnd") {
    await clearClaudeSession(storageRoot, sessionId, lock);
    return {};
  }
  // Left for a daemon that is not reading: the session's held steers wait in their file for the next hook it answers.
  if (eventLoop.untaken === true) return {};
  // The daemon's answer carries the note's link and rules and the steers' links; an older daemon's is read after it.
  return await answerClaudeHook(input, { hook, sessionId, storageRoot, env, answered: answeredFacts(eventLoop), lock }, deliveries);
}

/**
 * The file beside the session's held steers that says a command of the session may still run in the background: made
 * when one of its calls asks for the background, gone once a `background-ended` is sent for it or the session ends.
 */
function backgroundPath(storageRoot: string, sessionId: string): string {
  return `${pendingPath(storageRoot, "claude-code", sessionId)}.background`;
}

async function clearClaudeSession(storageRoot: string, sessionId: string, lock: SessionLock | undefined): Promise<void> {
  const pending = pendingPath(storageRoot, "claude-code", sessionId);
  const background = backgroundPath(storageRoot, sessionId);
  if (!sessionFilesMayExist(lock, pending, background)) return;
  await withSessionFiles(lock, async () => {
    await rm(pending, { force: true });
    await rm(background, { force: true });
  });
}

/**
 * `events` as the daemon is sent them. Claude Code's adapter reads every `Stop` that lists no shell task as the end of
 * the session's background commands (`background-ended`), and the session's record kept one such row per turn. The
 * hook knows which sessions started one (the file at `path`), so the others' `Stop` sends none: a call that runs in the
 * background makes the file, and the `background-ended` that ends it removes it, before it is sent, so a command a
 * subagent leaves running meanwhile makes it again. A file that cannot be made leaves the session's later `Stop` without
 * its `background-ended`, nothing else: the call is sent all the same.
 */
async function withBackgroundKnown(events: readonly AdapterEvent[], pathOf: () => string, lock: SessionLock | undefined): Promise<readonly AdapterEvent[]> {
  if (events.some(event => event.kind === "call" && event.effect?.kind === "command" && event.effect.background)) {
    await withSessionFiles(lock, () => writeFixedRecord(CLAUDE_BACKGROUND_MARK, pathOf()).catch(() => undefined));
  }
  if (!events.some(event => event.kind === "background-ended")) return events;
  if (await takeBackgroundMark(pathOf(), lock)) return events;
  return events.filter(event => event.kind !== "background-ended");
}

async function takeBackgroundMark(path: string, lock: SessionLock | undefined): Promise<boolean> {
  if (!sessionFilesMayExist(lock, path)) return false;
  return await withSessionFiles(lock, async () => {
    if (await readLedgerFile(path, dirname(path)) === undefined) return false;
    await rm(path, { force: true });
    return true;
  });
}

/**
 * Names the session in the environment of every command its agent runs from now on (`CLAUDE_ENV_FILE`), so an agent
 * that command starts inherits `RERAIL_SESSION_ID` and its own session start names this one as its lineage
 * (`AdapterSession.dispatchedBy`). A file that cannot be written leaves the lineage untold, nothing else.
 */
async function passLineage(env: NodeJS.ProcessEnv, sessionId: string): Promise<void> {
  const file = env.CLAUDE_ENV_FILE;
  if (file === undefined || file.trim() === "") return;
  try {
    const handle = await open(file, "a+");
    try {
      const { size } = await handle.stat();
      const prefix = linePrefix(handle.fd, size);
      await handle.appendFile(`${prefix}export RERAIL_SESSION_ID=${shellWord("posix", sessionId)}\n`);
    } finally {
      await handle.close();
    }
  } catch {
    // A missing or unreadable hook file must not stop the session.
  }
}

/** What a hook's answer is made for: its event, its session, where its steers wait, and what the daemon's answers told. */
interface ClaudeAnswerAt {
  hook: string;
  sessionId: string;
  storageRoot: string;
  env: NodeJS.ProcessEnv;
  answered: EventAnswerFacts;
  lock: SessionLock | undefined;
}

/** Routes and links deliveries already returned by the daemon (used when the warm fast path receives steers or sees pending files). */
export async function answerClaudeDeliveries(
  input: HookInput,
  deliveries: readonly AdapterDelivery[],
  answered: EventAnswerFacts,
  storageRoot: string,
  env: NodeJS.ProcessEnv = process.env,
  lock: SessionLock | undefined = undefined,
): Promise<HookOutput> {
  const hook = requiredText(input, "hook_event_name");
  const sessionId = requiredText(input, "session_id");
  return await answerClaudeHook(input, { hook, sessionId, storageRoot, env, answered, lock }, deliveries);
}

/**
 * The answer of a hook the daemon answered with `deliveries`: the steers held for the agent the hook runs in (`agent_id`
 * for a subagent's), routed through the session's file, which keeps every other agent's for that agent.
 */
async function answerClaudeHook(
  input: HookInput, { hook, sessionId, storageRoot, env, answered, lock }: ClaudeAnswerAt, deliveries: readonly AdapterDelivery[],
): Promise<HookOutput> {
  const path = pendingPath(storageRoot, "claude-code", sessionId);
  // A steer held for a later event keeps this answer's links, so that event's answer need carry none.
  const found = linkedByAnswer(deliveries, answered);
  // Rerail keeps a turn (or a subagent) going at most once: a Stop or SubagentStop that follows such a hook's
  // continuation (`stop_hook_active`) holds its steers, line and all, for the next context event, so writes the
  // turn-end walk keeps finding cannot loop it.
  if ((hook === "Stop" || hook === "SubagentStop") && input.stop_hook_active === true) {
    await holdStopSteers(path, found, hook, lock);
    return {};
  }
  // The runtime records no links; the rules point at this checkout's dashboard only here.
  const cwd = claudeWorkspace(input.cwd);
  const links = terminalDrawsHyperlinks(env) ? "hyperlink" : "plain";
  const mark = rerailMark(colourDepth(env));
  const note = await sessionNote(hook, { host: "claude-code", sessionId, cwd }, answered);
  const routed = await routeDeliveries(path, hook, found, CONTEXT_EVENTS, optionalText(input, "agent_id"), lock);
  // `linkHookDeliveries` copies each delivery, so a steer the 0.1.2 hook held at `Stop` keeps its `late` mark.
  return claudeHookOutput(hook, await linkHookDeliveries(routed, cwd, answered), { note, links, mark });
}
