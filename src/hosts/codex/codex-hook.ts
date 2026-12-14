import { hookText } from "../../engine/adapter-contract.js";
import { handleCodexEvent, supportsCodexHook } from "./codex-hook-adapter.js";
import { serveHook, serveHookEntry, type HookInput, type HookOutput } from "../../harness/hook-adapter.js";
import {
  answerAutostartOff,
  DaemonUnreachableError,
  hookRerailStarted,
  runHostHook,
  withDaemonDeadline,
  withDaemonHttpAgent,
  type HookOptions,
} from "../../harness/hook-host.js";

export { codexHookOutput, handleCodexEvent } from "./codex-hook-adapter.js";
export { serveHook };

const { required: requiredText, optional: optionalText } = hookText("Codex");

/** The `source`s of a SessionStart that starts a conversation anew; a resumed, compacted or forked one carries it on. */
const NEW_CONVERSATION_SOURCES: ReadonlySet<string | undefined> = new Set([undefined, "startup", "clear"]);

/**
 * Codex has no footer, so a session that starts while Rerail's daemon cannot run says so once, in the one line Codex
 * shows the person (design N11, D8). Every later hook stays silent.
 */
export const CODEX_NOT_RUNNING = "Rerail ✕ not running · start it with: rerail daemon start";

/**
 * A session that starts with no daemon says so in that line: as in Claude Code, why and that nothing is recorded until
 * one it may use runs where `RERAIL_AUTOSTART` kept one from starting or being replaced (`answerAutostartOff`), else
 * `CODEX_NOT_RUNNING`. Codex has no footer, so one that starts where Rerail was never started says there that it is off
 * (`offHereNote`), once: a session that resumes, compacts or forks its conversation starts again (`source` `resume`,
 * `compact`, `fork`) and stays silent, as does every later hook.
 */
export async function runCodexHook(input: HookInput, options: HookOptions = {}): Promise<HookOutput> {
  if (!supportsCodexHook(input)) return {};
  return await withDaemonHttpAgent(async () => {
    const waiting = withDaemonDeadline(options);
    const workspace = requiredText(input, "cwd");
    const event = requiredText(input, "hook_event_name");
    const startsSession = event === "SessionStart";
    if (!await hookRerailStarted("codex", workspace, options.databasePath)) {
      const note = startsSession && NEW_CONVERSATION_SOURCES.has(optionalText(input, "source"))
        ? (await import("../../harness/off-here.js")).offHereNote("codex", workspace, options.databasePath)
        : undefined;
      return note === undefined ? {} : { systemMessage: note };
    }
    try {
      return await runHostHook("codex", workspace, requiredText(input, "session_id"), startsSession, waiting, (runtime, storageRoot) =>
        handleCodexEvent(input, runtime, storageRoot), event)
        .catch((error: unknown) => answerAutostartOff(error, startsSession, line => ({ systemMessage: line })));
    } catch (error) {
      if (!startsSession || !(error instanceof DaemonUnreachableError)) throw error;
      process.stderr.write(`rerail hook: ${error.message}\n`);
      return { systemMessage: CODEX_NOT_RUNNING };
    }
  });
}

await serveHookEntry(import.meta.url, runCodexHook);
