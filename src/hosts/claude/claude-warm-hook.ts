import { lstatSync } from "node:fs";
import { join } from "node:path";
import { hookText, type AdapterDelivery, type EventAnswerFacts } from "../../engine/adapter-contract.js";
import { steers } from "../../engine/catalog/rule-mode.js";
import {
  sessionFoldersExist,
  verifyWarmDaemonForHook,
  warmPostEvent,
  warmSessionConfiguration,
  type WarmDaemonState,
  type WarmEventConfiguration,
} from "../../runtime/daemon/warm-hook-client.js";
import { claudeHookEvents, claudeWorkspace } from "./claude-event-adapter.js";

const CLAUDE_EVENTS: Readonly<Record<string, true>> = {
  SessionStart: true,
  SessionEnd: true,
  UserPromptSubmit: true,
  MessageDisplay: true,
  PreToolUse: true,
  PostToolUse: true,
  PostToolUseFailure: true,
  Stop: true,
  StopFailure: true,
  SubagentStart: true,
  SubagentStop: true,
};

const { required: requiredText } = hookText("Claude");

export type WarmClaudeHookResult =
  | { readonly status: "handled"; readonly output: Record<string, unknown> }
  | {
      readonly status: "needs-routing";
      readonly deliveries: readonly AdapterDelivery[];
      readonly facts: EventAnswerFacts;
      readonly storageRoot: string;
      readonly daemon: WarmDaemonState;
      readonly configuration: WarmEventConfiguration;
    }
  | { readonly status: "fallback" };

export interface WarmClaudeHookOptions {
  readonly env?: NodeJS.ProcessEnv;
  readonly platform?: NodeJS.Platform;
  readonly packageRoot?: string;
  readonly storageRoot?: string | undefined;
  readonly modelPath?: string | undefined;
  readonly databasePath?: string | undefined;
  readonly kernelSocketPath?: string | undefined;
  readonly embedder?: unknown;
}

/**
 * Slim warm fast path for mid-session POSIX Claude Code hooks: checks support, verifies the live loopback HTTP daemon
 * via `GET /api/presentation` and `GET /healthz`, posts `/events` over the engine Unix socket, and returns `{}` when
 * no steer was returned and no session pending/lock folder exists. Any cold start, Windows pipe, HTTPS daemon, steer,
 * background command, or error returns `fallback` or `needs-routing` so the full runner handles it identically.
 */
export async function tryWarmClaudeHook(
  input: Readonly<Record<string, unknown>>,
  options: WarmClaudeHookOptions = {},
): Promise<WarmClaudeHookResult> {
  const eventName = requiredText(input, "hook_event_name");
  if (CLAUDE_EVENTS[eventName] !== true) return { status: "handled", output: {} };

  const env = options.env ?? process.env;
  if (
    eventName === "SessionStart"
    || eventName === "SessionEnd"
    || input.stop_hook_active === true
    || options.databasePath !== undefined
    || options.embedder !== undefined
    || options.kernelSocketPath !== undefined
    || env.RERAIL_ENGINE_SOCKET !== undefined
  ) {
    return { status: "fallback" };
  }

  const workspace = claudeWorkspace(input.cwd);
  const check = await verifyWarmDaemonForHook("claude-code", workspace, {
    ...(options.env === undefined ? {} : { env: options.env }),
    ...(options.platform === undefined ? {} : { platform: options.platform }),
    ...(options.packageRoot === undefined ? {} : { packageRoot: options.packageRoot }),
  });
  if (check.status === "stopped") return { status: "handled", output: {} };
  if (check.status === "fallback") return { status: "fallback" };

  const configuration = warmSessionConfiguration(workspace, env, {
    storageRoot: options.storageRoot,
    modelPath: options.modelPath,
  });

  const rawEvents = claudeHookEvents(input);
  if (rawEvents.some(ev => ev.kind === "call" && ev.effect?.kind === "command" && ev.effect.background)) {
    return { status: "fallback" };
  }
  const hasBgEnded = rawEvents.some(ev => ev.kind === "background-ended");
  if (hasBgEnded && lstatSync(join(configuration.storageRoot, "claude-code-pending"), { throwIfNoEntry: false }) !== undefined) {
    return { status: "fallback" };
  }
  const events = hasBgEnded ? rawEvents.filter(ev => ev.kind !== "background-ended") : rawEvents;

  const deliveries: AdapterDelivery[] = [];
  let facts: EventAnswerFacts = {};
  try {
    for (const ev of events) {
      const answered = await warmPostEvent(check.daemon, ev, configuration);
      deliveries.push(...answered.deliveries);
      facts = { ...facts, ...answered.facts };
    }
  } catch {
    return { status: "fallback" };
  }

  const hasSteer = deliveries.some(delivery => steers(delivery.requested));
  if (!hasSteer && !sessionFoldersExist(configuration.storageRoot, "claude-code")) {
    return { status: "handled", output: {} };
  }
  return {
    status: "needs-routing",
    deliveries,
    facts,
    storageRoot: configuration.storageRoot,
    daemon: check.daemon,
    configuration,
  };
}
