import { setTimeout as delay } from "node:timers/promises";
import { hookText, type RerailEventLoop } from "../../engine/adapter-contract.js";
import { claudeWorkspace, supportsClaudeHook } from "./claude-event-adapter.js";
import type * as ClaudeHookAdapter from "./claude-hook-adapter.js";
import type { WarmClaudeHookResult } from "./claude-warm-hook.js";
import { bindSteerReceipt, endsOnceWritten, serveHook, serveHookEntry, withSessionLock, type HookInput, type HookOutput } from "../../harness/hook-adapter.js";
import { recordHookFailure, thrownReason } from "../../engine/storage/hook-records/hook-failures.js";
import { answerAutostartOff, hookOffHereOutput, hookRerailStarted, recordHookReceipt, runHostHook, withDaemonDeadline, type HookOptions } from "../../harness/hook-host.js";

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

let adapterModule: Promise<typeof ClaudeHookAdapter> | undefined;

function adapterModuleSpecifier(): string {
  const file = "claude-hook-adapter.js";
  return import.meta.url.endsWith(".ts") ? `./${file}` : new URL(`./${file}`, import.meta.url).href;
}

/**
 * Loads `claude-hook-adapter` only after the hook event is known to be supported and Rerail is started in the checkout,
 * so unsupported and stopped hooks skip parsing and evaluating the handler and its steering dependencies.
 */
function loadClaudeHookAdapter(): Promise<typeof ClaudeHookAdapter> {
  return adapterModule ??= (import(adapterModuleSpecifier()) as Promise<typeof ClaudeHookAdapter>).catch((error: unknown) => {
    adapterModule = undefined;
    throw error;
  });
}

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
 * Runs one Claude Code hook event: unsupported events and checkouts where Rerail is stopped return before loading
 * `claude-hook-adapter`.
 */
export async function runClaudeHook(input: HookInput, options: HookOptions = {}): Promise<HookOutput> {
  if (!supportsClaudeHook(input)) return {};
  const waiting = withDaemonDeadline(options);
  const workspace = claudeWorkspace(input.cwd);
  const event = requiredText(input, "hook_event_name");
  const startsSession = event === "SessionStart";
  if (!await hookRerailStarted("claude-code", workspace, options.databasePath)) {
    return await hookOffHereOutput("claude-code", workspace, options.databasePath,
      () => startsSession && NEW_CONVERSATION_SOURCES.has(optionalText(input, "source")));
  }
  // Start loading the adapter concurrently with daemon lookup/startup; suppress unhandled rejection if startup fails.
  const adapterPromise = loadClaudeHookAdapter();
  void adapterPromise.catch(() => undefined);
  const handed = { left: false };
  const handsOver = event === "SessionEnd" && options.embedder === undefined;
  const output = await runHostHook("claude-code", workspace, requiredText(input, "session_id"), startsSession, waiting, async (runtime, storageRoot) => {
    const { handleClaudeEvent } = await adapterPromise;
    return await handleClaudeEvent(input, handsOver ? handingOver(runtime, handed) : runtime, storageRoot);
  }, event)
    .catch((error: unknown) => answerAutostartOff(error, startsSession, line => ({ systemMessage: line })));
  return handed.left ? endsOnceWritten(output) : output;
}

/** Routes deliveries already returned by the warm fast path without re-posting `/events`. */
export async function routeWarmClaudeHook(
  input: HookInput,
  warm: Extract<WarmClaudeHookResult, { readonly status: "needs-routing" }>,
): Promise<HookOutput> {
  const { answerClaudeDeliveries } = await loadClaudeHookAdapter();
  const workspace = claudeWorkspace(input.cwd);
  const sessionId = requiredText(input, "session_id");
  const session = { host: "claude-code" as const, sessionId, cwd: workspace };
  const endpoint = {
    socketPath: warm.daemon.kernelSocketPath,
    ...(warm.daemon.accessToken === undefined ? {} : { accessToken: warm.daemon.accessToken }),
  };
  return await withSessionLock(warm.storageRoot, "claude-code", sessionId, async lock => {
    const output = await answerClaudeDeliveries(input, warm.deliveries, warm.facts, warm.storageRoot, process.env, lock);
    return bindSteerReceipt(output, async (receiptId, ruleIds) => {
      await recordHookReceipt(endpoint, warm.configuration, warm.configuration.databasePath, { session, receiptId, ruleIds: [...ruleIds] });
    });
  }, { lazy: true });
}

/** Continuation invoked by `claude-warm-hook.ts` after reading stdin when the full path or steer routing is needed. */
export async function serveWarmContinuation(
  entryUrl: string,
  rawStdin: string,
  parsedInput: HookInput | undefined,
  warm: WarmClaudeHookResult | undefined,
): Promise<void> {
  const replayStdin: AsyncIterable<string> = {
    async *[Symbol.asyncIterator]() {
      yield rawStdin;
    },
  };
  const handler = async (input: HookInput): Promise<HookOutput> => {
    if (warm !== undefined && warm.status === "needs-routing" && parsedInput !== undefined) {
      return await routeWarmClaudeHook(parsedInput, warm);
    }
    return await runClaudeHook(input);
  };
  await serveHookEntry(entryUrl, handler, { streams: { stdin: replayStdin, stdout: process.stdout, stderr: process.stderr } });
}

/** Entry point invoked by `claude-hook.ts` after enabling Node's compile cache. */
export async function serveClaudeHookEntry(entryUrl: string): Promise<void> {
  await serveHookEntry(entryUrl, runClaudeHook);
}
