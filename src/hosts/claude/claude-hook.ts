import { setTimeout as delay } from "node:timers/promises";
import { hookText, type RerailEventLoop } from "../../engine/adapter-contract.js";
import { claudeWorkspace } from "./claude-event-adapter.js";
import { handleClaudeEvent, supportsClaudeHook } from "./claude-hook-adapter.js";
import { endsOnceWritten, serveHook, serveHookEntry, type HookInput, type HookOutput } from "../../harness/hook-adapter.js";
import { answerAutostartOff, hookRerailStarted, runHostHook, withDaemonDeadline, type HookOptions } from "../../harness/hook-host.js";

export { claudeHookOutput, handleClaudeEvent } from "./claude-hook-adapter.js";
export { serveHook };

const { required: requiredText } = hookText("Claude");

/**
 * How long a session's end waits for the daemon's answer once it is sent. Claude Code cancels a SessionEnd hook that
 * runs past 1.5 s and tells the person it failed; the daemon records and closes the session whether its hook still
 * waits or not, as it did for the hooks Claude Code cancelled.
 */
export const SESSION_END_ANSWER_MS = 500;

/**
 * `eventLoop` whose events the hook stops waiting for after `SESSION_END_ANSWER_MS`, answering them as with nothing to
 * deliver: a session's end, which delivers nothing. `handed.left` says it stopped waiting for one.
 */
function handingOver(eventLoop: RerailEventLoop, handed: { left: boolean }): RerailEventLoop {
  return {
    ...eventLoop,
    ingest: async event => {
      const answer = eventLoop.ingest(event);
      if (await Promise.race([answer.then(() => true), delay(SESSION_END_ANSWER_MS, false, { ref: false })])) return await answer;
      handed.left = true;
      return [];
    },
  };
}

/**
 * A session that starts while no daemon it may use runs, because `RERAIL_AUTOSTART` kept the hook from starting or
 * replacing one, says so in the line Claude Code shows the person under the session's start (`answerAutostartOff`). A
 * session's end is handed to the daemon (`handingOver`): a hook that stopped waiting for its answer ends once its own
 * is written (`endsOnceWritten`). A hook that runs its own runtime (`HookOptions.embedder`) waits for it.
 */
export async function runClaudeHook(input: HookInput, options: HookOptions = {}): Promise<HookOutput> {
  if (!supportsClaudeHook(input)) return {};
  const waiting = withDaemonDeadline(options);
  const workspace = claudeWorkspace(input.cwd);
  if (!await hookRerailStarted("claude-code", workspace, options.databasePath)) return {};
  const event = requiredText(input, "hook_event_name");
  const startsSession = event === "SessionStart";
  const handed = { left: false };
  const handsOver = event === "SessionEnd" && options.embedder === undefined;
  const output = await runHostHook("claude-code", workspace, requiredText(input, "session_id"), startsSession, waiting, (runtime, storageRoot) =>
    handleClaudeEvent(input, handsOver ? handingOver(runtime, handed) : runtime, storageRoot), event)
    .catch((error: unknown) => answerAutostartOff(error, startsSession, line => ({ systemMessage: line })));
  return handed.left ? endsOnceWritten(output) : output;
}

await serveHookEntry(import.meta.url, runClaudeHook);
