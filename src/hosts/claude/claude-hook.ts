import { setTimeout as delay } from "node:timers/promises";
import { hookText, type RerailEventLoop } from "../../engine/adapter-contract.js";
import { claudeWorkspace } from "./claude-event-adapter.js";
import { handleClaudeEvent, supportsClaudeHook, answerClaudeDeliveries } from "./claude-hook-adapter.js";
import { tryWarmClaudeHook } from "./claude-warm-hook.js";
import { bindSteerReceipt, endsOnceWritten, serveHook, serveHookEntry, withSessionLock, type HookInput, type HookOutput } from "../../harness/hook-adapter.js";
import { recordHookFailure, thrownReason } from "../../engine/storage/hook-records/hook-failures.js";
import { offHereNote } from "../../harness/off-here.js";
import { answerAutostartOff, hookRerailStarted, runHostHook, withDaemonDeadline, type HookOptions } from "../../harness/hook-host.js";
import { openRecordWriter } from "../../engine/storage/record-writes.js";
import { steerReceiptWrite } from "../../runtime/session-store.js";

export { claudeHookOutput, handleClaudeEvent } from "./claude-hook-adapter.js";
export { serveHook };

const { required: requiredText, optional: optionalText } = hookText("Claude");

/** The `source`s of a SessionStart that starts a conversation anew; older Claude Code sends none. */
const NEW_CONVERSATION_SOURCES: ReadonlySet<string | undefined> = new Set([undefined, "startup", "clear"]);

/**
 * How long a session's end waits for the daemon's answer once its request is written. Claude Code cancels a SessionEnd
 * hook that runs past 1.5 s and tells the person it failed; the daemon records and closes the session whether its hook
 * still waits or not, as it did for the hooks Claude Code cancelled.
 */
export const SESSION_END_ANSWER_MS = 500;

/**
 * `eventLoop` whose events the hook stops waiting for `SESSION_END_ANSWER_MS` after their request is written to the
 * daemon, answering them as with nothing to deliver: a session's end, which delivers nothing. A request that fails
 * before it is written fails the hook, which records it as any event no daemon took (`runHostHook`); a loop that writes
 * no request (the daemon not reading) is waited for whole. `handed.left` says it stopped waiting for one; a failure
 * that comes after, while the hook's process still runs, goes to the hook failure log.
 */
function handingOver(eventLoop: RerailEventLoop, handed: { left: boolean }): RerailEventLoop {
  return {
    ...eventLoop,
    ingest: async event => {
      const written = Promise.withResolvers<void>();
      const answer = eventLoop.ingest(event, { written: written.resolve });
      // Until the request is written, or answered first: a failure before then is the hook's own.
      await Promise.race([answer, written.promise]);
      if (await Promise.race([answer.then(() => true), delay(SESSION_END_ANSWER_MS, false, { ref: false })])) return await answer;
      handed.left = true;
      void answer.catch((error: unknown) => {
        recordHookFailure({ host: "claude-code", event: "SessionEnd", reason: thrownReason(error) });
      });
      return [];
    },
  };
}

/**
 * A session that starts while no daemon it may use runs, because `RERAIL_AUTOSTART` kept the hook from starting or
 * replacing one, says so in the line Claude Code shows the person under the session's start (`answerAutostartOff`). A
 * session's end is handed to the daemon (`handingOver`): a hook that stopped waiting for its answer ends once its own
 * is written (`endsOnceWritten`). A hook that runs its own runtime (`HookOptions.embedder`) waits for it. A session that
 * starts where Rerail was never started says in that line that it is off there (`offHereNote`), once: a session that
 * resumes or compacts its conversation starts again (`source` `resume`, `compact`) and stays silent, as does every later
 * hook.
 */
export async function runClaudeHook(input: HookInput, options: HookOptions = {}): Promise<HookOutput> {
  if (!supportsClaudeHook(input)) return {};
  const warm = await tryWarmClaudeHook(input, options);
  if (warm.status === "handled") return warm.output;
  if (warm.status === "needs-routing") {
    const workspace = claudeWorkspace(input.cwd);
    const sessionId = requiredText(input, "session_id");
    const session = { host: "claude-code" as const, sessionId, cwd: workspace };
    return await withSessionLock(warm.storageRoot, "claude-code", sessionId, async () => {
      const output = await answerClaudeDeliveries(input, warm.deliveries, warm.facts, warm.storageRoot);
      return bindSteerReceipt(output, (receiptId, ruleIds) => {
        const writer = openRecordWriter(warm.configuration.databasePath);
        try {
          writer.write(steerReceiptWrite(warm.configuration.databasePath, { session, receiptId, ruleIds: [...ruleIds] }));
        } finally {
          writer.close();
        }
      });
    });
  }
  const waiting = withDaemonDeadline(options);
  const workspace = claudeWorkspace(input.cwd);
  const event = requiredText(input, "hook_event_name");
  const startsSession = event === "SessionStart";
  if (!await hookRerailStarted("claude-code", workspace, options.databasePath)) {
    const note = startsSession && NEW_CONVERSATION_SOURCES.has(optionalText(input, "source"))
      ? offHereNote("claude-code", workspace, options.databasePath)
      : undefined;
    return note === undefined ? {} : { systemMessage: note };
  }
  const handed = { left: false };
  const handsOver = event === "SessionEnd" && options.embedder === undefined;
  const output = await runHostHook("claude-code", workspace, requiredText(input, "session_id"), startsSession, waiting, (runtime, storageRoot) =>
    handleClaudeEvent(input, handsOver ? handingOver(runtime, handed) : runtime, storageRoot), event)
    .catch((error: unknown) => answerAutostartOff(error, startsSession, line => ({ systemMessage: line })));
  return handed.left ? endsOnceWritten(output) : output;
}

await serveHookEntry(import.meta.url, runClaudeHook);
