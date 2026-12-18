import { createRequire } from "node:module";
import { steers, type RuleMode } from "./catalog/rule-mode.js";
import type { Shell } from "./command-line.js";
import type { ReportedPreimage } from "./code-rule/tool-result/reported-preimage.js";

const contractCryptoRequire = createRequire(import.meta.url);
let contractCryptoModule: typeof import("node:crypto") | undefined;
function contractCrypto(): typeof import("node:crypto") {
  return (contractCryptoModule ??= contractCryptoRequire("node:crypto") as typeof import("node:crypto"));
}
/** node:crypto's, loaded at the first call: a hook process that never steers does not load it. */
function createHash(algorithm: string): ReturnType<typeof import("node:crypto").createHash> {
  return contractCrypto().createHash(algorithm);
}
/** node:crypto's, loaded at the first call. */
function randomUUID(): string {
  return contractCrypto().randomUUID();
}

/** Every coding agent Rerail works with. */
export const RERAIL_HOSTS = ["omp", "pi", "claude-code", "codex", "cursor"] as const;
export type RerailHost = (typeof RERAIL_HOSTS)[number];

/** One coding agent as `rerail` sees it on this computer; set-up computes it, the API reports it. */
export interface CodingAgentState {
  id: RerailHost;
  name: string;
  /** Its config folder exists under the user's home. */
  found: boolean;
  /** Registering it again would write nothing: Rerail's hooks and commands are in place. */
  connected: boolean;
  /** Why its connection could not be checked, such as a config file that is not valid JSON; null when it could. */
  problem: string | null;
  /** Whether this coding agent's own tools can read Rerail's data (the Rerail home and the content cache), as far as its configuration on this computer shows. Read-only: Rerail never changes it. */
  rerailData: {
    access: "kept-out" | "file-tools" | "open";
    why: string;
    /** What a person can do on this computer to keep the rest of its tools out too; null when Rerail knows of nothing. */
    fix: string | null;
  };
}
export type AssistantObservation = "streaming" | "completed";
export type ToolSurface = "native" | "event";
export type PersistenceSurface = "session-entries" | "jsonl-ledger";
export type DeliveryMechanism =
  | "observe"
  | "native-queue"
  | "additional-context"
  | "deferred-context";

/**
 * How a code-rule steer reaches the coding agent, set per checkout in its audit settings (`steerStrategy`):
 * `message` sends it as its own message, as Rerail always has; `rewind` rolls the violating edit back to its captured
 * preimage and puts the steer into that tool call's result; `subagent` sends the message with an instruction to hand
 * the fix to a subagent and keep to the agent's own task.
 */
export const STEER_STRATEGIES = ["message", "rewind", "subagent"] as const;
export type SteerStrategy = (typeof STEER_STRATEGIES)[number];

/** How a person types a Rerail command in a coding agent: Codex runs skills as `$name`, every other agent as `/name`. */
export type CommandSigil = "/" | "$";

export interface AdapterCapabilityProfile {
  host: RerailHost;
  assistantObservation: AssistantObservation;
  toolSurface: ToolSurface;
  persistence: PersistenceSurface;
  delivery: Readonly<Record<RuleMode, DeliveryMechanism>>;
  lifecycleEvents: readonly string[];
  sampleEvents: Readonly<Record<"user" | "assistant" | "tool" | "turn", string>>;
  /** Whether it draws Rerail's footer: Claude Code's status line, OMP's and Pi's widget. */
  statusLine: boolean;
  /** What Rerail's commands start with in this coding agent, in every text that names one. */
  commandSigil: CommandSigil;
  /** What this coding agent tells of who wrote what (docs/attribution-registry.md, "Harness boundary"). */
  provenance: ProvenanceCapabilities;
  /**
   * The shell this coding agent runs the commands Rerail names in on Windows (steers, command files, set-up answers):
   * Git Bash (`posix`) or PowerShell. Off Windows every agent runs a POSIX shell. Hooks are separate: their commands
   * are registered per agent in `harness-registration.ts`.
   */
  windowsCommandShell: Shell;
}

/**
 * The provenance a coding agent's adapter gives with its events, so the core falls back by capability and never by the
 * agent's name.
 */
export interface ProvenanceCapabilities {
  /** Whether each call names the folder it runs in (`cwd`); else a call runs nowhere the core can tell. */
  readonly callFolder: "per-call" | "none";
  /**
   * How a subagent shows: on each call it makes, under its parent's session (`agentId`), as a session of its own
   * (`sessions`), or not at all.
   */
  readonly agents: "per-call" | "sessions" | "none";
  /** Whether a subagent's stop is an event (`agent-stop`), where what is owed it can still reach it. */
  readonly agentStop: boolean;
  /** Whether a command left running after its result is told (`background: true`, `background-ended`). */
  readonly backgroundTasks: boolean;
  /**
   * How a session learns, and passes on, the session that started it (`AdapterSession.dispatchedBy`): an environment
   * file its agent's shell reads, the adapter's own process environment, the spawn its adapter saw in the same process,
   * reading an inherited variable without passing its own on, or not at all.
   */
  readonly lineage: "env-file" | "process-env" | "in-process" | "inherited" | "none";
  /** Whether a tool's result says what the file it wrote held before (`reported`). */
  readonly editReport: "preimage" | "none";
  /** Whether a session's end is an event; else a session ends at idle suspension. */
  readonly sessionEnd: boolean;
  /**
   * Whether every version's hooks show its edit tool (`always`), or only later ones (`detect`: Codex's `apply_patch`
   * from 0.124.0). Until a `detect` session's calls show an edit, its whole turn counts as one call, so what an unseen
   * edit wrote is still its own (`RerailRuntime`'s turn window).
   */
  readonly editsHooked: "always" | "detect";
}

/**
 * What a tool call does, as its coding agent's adapter reads it from the tool and its input: writes the files it names
 * (`edit`; absolute, a relative one read from the session's folder), runs a command in a shell, possibly on after its
 * result (`background`), starts another agent (`dispatch`), only reads (`read`), or may write anything (`other`).
 */
export type CallEffect =
  | { readonly kind: "edit"; readonly files: readonly string[] }
  | { readonly kind: "command"; readonly command: string; readonly shell: Shell; readonly background: boolean }
  | { readonly kind: "dispatch"; readonly agentId?: string | undefined }
  | { readonly kind: "read" }
  | { readonly kind: "other" };

/** What a call says when its adapter gave no effect: an adapter older than the daemon. It may write anything. */
export const UNKNOWN_EFFECT: CallEffect = { kind: "other" };

/** The files a call's effect names as written: an edit's, none for any other. */
export function writtenFiles(effect: CallEffect): readonly string[] {
  return effect.kind === "edit" ? effect.files : [];
}

export const ADAPTER_CAPABILITIES = {
  omp: {
    host: "omp",
    assistantObservation: "streaming",
    toolSurface: "native",
    persistence: "session-entries",
    statusLine: true,
    delivery: {
      log: "observe",
      steer: "native-queue",
      block: "native-queue",
    },
    lifecycleEvents: ["session_start", "session_switch", "session_branch", "session_tree", "session_shutdown"],
    sampleEvents: {
      user: "input",
      assistant: "message_update/message_end",
      tool: "tool_call",
      turn: "turn_end",
    },
    commandSigil: "/",
    // A `task` subagent is a session of its own, in this process: the extension sees its spawn (`omp-lineage.ts`).
    provenance: {
      callFolder: "none", agents: "sessions", agentStop: false, backgroundTasks: false, lineage: "in-process",
      editReport: "none", sessionEnd: true, editsHooked: "always",
    },
    windowsCommandShell: "posix",
  },
  pi: {
    host: "pi",
    assistantObservation: "streaming",
    toolSurface: "native",
    persistence: "session-entries",
    statusLine: true,
    delivery: {
      log: "observe",
      steer: "native-queue",
      block: "native-queue",
    },
    lifecycleEvents: ["session_start", "session_tree", "session_shutdown"],
    sampleEvents: {
      user: "input",
      assistant: "message_update/message_end",
      tool: "tool_call",
      turn: "turn_end",
    },
    commandSigil: "/",
    // A subagent is a child `pi` process (`rerail_fix`), which inherits the extension's process environment.
    provenance: {
      callFolder: "none", agents: "sessions", agentStop: false, backgroundTasks: false, lineage: "process-env",
      editReport: "none", sessionEnd: true, editsHooked: "always",
    },
    windowsCommandShell: "posix",
  },
  "claude-code": {
    host: "claude-code",
    assistantObservation: "streaming",
    toolSurface: "event",
    persistence: "jsonl-ledger",
    statusLine: true,
    delivery: {
      log: "observe",
      steer: "additional-context",
      block: "additional-context",
    },
    lifecycleEvents: ["SessionStart", "SessionEnd"],
    sampleEvents: {
      user: "UserPromptSubmit",
      assistant: "MessageDisplay/Stop/StopFailure",
      tool: "PreToolUse/PostToolUse/PostToolUseFailure",
      turn: "Stop/StopFailure",
    },
    commandSigil: "/",
    // Hooks run in a subagent name it (`agent_id`); `SubagentStop` keeps it working; `CLAUDE_ENV_FILE` reaches its shell.
    provenance: {
      callFolder: "per-call", agents: "per-call", agentStop: true, backgroundTasks: true, lineage: "env-file",
      editReport: "preimage", sessionEnd: true, editsHooked: "always",
    },
    windowsCommandShell: "posix",
  },
  codex: {
    host: "codex",
    assistantObservation: "completed",
    toolSurface: "event",
    persistence: "jsonl-ledger",
    statusLine: false,
    delivery: {
      log: "observe",
      steer: "additional-context",
      block: "additional-context",
    },
    lifecycleEvents: ["SessionStart"],
    sampleEvents: {
      user: "UserPromptSubmit",
      assistant: "Stop",
      tool: "PreToolUse/PostToolUse",
      turn: "Stop",
    },
    commandSigil: "$",
    // Codex fires PreToolUse and PostToolUse for `apply_patch` only from 0.124.0, and has no SessionEnd hook.
    provenance: {
      callFolder: "per-call", agents: "none", agentStop: false, backgroundTasks: false, lineage: "inherited",
      editReport: "none", sessionEnd: false, editsHooked: "detect",
    },
    windowsCommandShell: "powershell",
  },
  cursor: {
    host: "cursor",
    assistantObservation: "completed",
    toolSurface: "event",
    persistence: "jsonl-ledger",
    statusLine: false,
    delivery: {
      log: "observe",
      steer: "deferred-context",
      block: "deferred-context",
    },
    lifecycleEvents: ["sessionStart", "sessionEnd"],
    sampleEvents: {
      user: "beforeSubmitPrompt",
      assistant: "afterAgentResponse",
      tool: "preToolUse/postToolUse/postToolUseFailure",
      turn: "stop",
    },
    commandSigil: "/",
    provenance: {
      callFolder: "per-call", agents: "none", agentStop: false, backgroundTasks: false, lineage: "none",
      editReport: "none", sessionEnd: true, editsHooked: "always",
    },
    windowsCommandShell: "powershell",
  },
} as const satisfies Record<RerailHost, AdapterCapabilityProfile>;

export interface AdapterSession {
  host: RerailHost;
  sessionId: string;
  cwd: string;
  /**
   * The session whose agent started this one (its lineage), as its adapter learned it (`ProvenanceCapabilities.lineage`),
   * and the subagent of it that did, if one did. Absent where the adapter does not know.
   */
  dispatchedBy?: AgentRef | undefined;
}

/** One agent: a session's own (`agentId` absent), or a subagent its coding agent runs under it. */
export interface AgentRef {
  readonly sessionId: string;
  readonly agentId?: string | undefined;
}

/**
 * Host hook payloads are untyped JSON; nonblank text is the accepted value of a text field. A key that orders events
 * (`requiredKey`) may come as text or as a whole number, as Claude Code sends MessageDisplay's `index`.
 */
export function hookText(host: string) {
  return {
    required(input: Readonly<Record<string, unknown>>, field: string): string {
      const value = input[field];
      if (typeof value !== "string" || value.trim() === "") throw new Error(`${host} hook omitted ${field}`);
      return value;
    },
    requiredKey(input: Readonly<Record<string, unknown>>, field: string): string {
      const value = input[field];
      if (typeof value === "number" && Number.isSafeInteger(value) && value >= 0) return String(value);
      if (typeof value === "string" && value.trim() !== "") return value;
      throw new Error(`${host} hook omitted ${field}, or sent it as ${value === null ? "null" : typeof value} rather than text or a whole number`);
    },
    optional(input: Readonly<Record<string, unknown>>, field: string): string | undefined {
      const value = input[field];
      return typeof value === "string" && value.trim() !== "" ? value : undefined;
    },
  };
}

/**
 * The suffix a `Stop` adds to its turn-end id when a Stop hook kept the turn going (`stop_hook_active`): empty for a
 * turn's first `Stop`, otherwise a hash of the message the continuation ended on. Neither coding agent counts
 * continuations, so the same `Stop` delivered twice keeps one id, and continuations that said different things each
 * get their own. Two continuations of one turn that ended on the same message, or on none (Codex sends `null`), share
 * an id: the second is still walked, but not recorded or sampled for conversation rules.
 */
export function stopContinuation(stopHookActive: unknown, lastAssistantMessage: unknown): string {
  if (stopHookActive !== true) return "";
  const text = typeof lastAssistantMessage === "string" ? lastAssistantMessage : "";
  return `:continued:${createHash("sha256").update(text).digest("hex").slice(0, 16)}`;
}

type ContextualAdapterEvent = {
  eventId: string;
  sessionId: string;
  session?: AdapterSession | undefined;
};

export type AdapterEvent =
  | { kind: "session-start"; eventId: string; session: AdapterSession }
  | (ContextualAdapterEvent & { kind: "session-end" })
  | (ContextualAdapterEvent & {
      kind: "user-prompt";
      text: string;
      /**
       * False for a prompt the host never sent Rerail, whose `text` stands in for it: a Cursor cloud agent's prompt
       * that started its session or booted its VM (`CLOUD_PROMPT_NOT_CAPTURED`). Absent for a prompt as the person wrote it.
       */
      captured?: false | undefined;
    })
  | (ContextualAdapterEvent & {
      kind: "assistant-delta";
      messageId: string;
      delta: string;
      final: boolean;
    })
  | (ContextualAdapterEvent & { kind: "assistant-message"; messageId: string; text: string })
  | (ContextualAdapterEvent & { kind: "assistant-abort"; messageId: string })
  | (ContextualAdapterEvent & {
      kind: "call";
      toolCallId: string;
      toolName: string;
      input: unknown;
      /**
       * The subagent that made the call, where a host sends a subagent's calls under its parent's session: Claude Code's
       * `agent_id`. Absent for the session's own agent.
       */
      agentId?: string | undefined;
      /**
       * The folder the call runs in, where the host's hook says (its `cwd`, which follows the agent's `cd`). A shell write
       * in another worktree is the session's own only when one of its calls ran there (`CodeRuleBridge`). Absent where a
       * host does not say.
       */
      cwd?: string | undefined;
      /** What the call does, as the adapter read its tool and input; absent from an older adapter (`UNKNOWN_EFFECT`). */
      effect?: CallEffect | undefined;
    })
  | (ContextualAdapterEvent & {
      kind: "result";
      toolCallId: string;
      toolName: string;
      output: unknown;
      failed?: boolean | undefined;
      /** What the tool's result says the files it wrote held before (`ProvenanceCapabilities.editReport`). */
      reported?: readonly ReportedPreimage[] | undefined;
    })
  | (ContextualAdapterEvent & { kind: "turn-end"; text: string })
  /** A subagent began (or resumed) under the session: Claude Code's `SubagentStart`; `cwd`, where it works. */
  | (ContextualAdapterEvent & { kind: "agent-start"; agentId: string; cwd?: string | undefined })
  /** A subagent finished responding: Claude Code's `SubagentStop`, a point where what is owed it reaches it. */
  | (ContextualAdapterEvent & { kind: "agent-stop"; agentId: string })
  /**
   * A command a call left running in the background ended (`CallEffect` `background`); with no `toolCallId`, every one
   * the session left running has: Claude Code's Stop lists no background task any more.
   */
  | (ContextualAdapterEvent & { kind: "background-ended"; toolCallId?: string | undefined });

export function userPromptEvent(sessionId: string, eventId: string, text: string): AdapterEvent {
  return { kind: "user-prompt", eventId, sessionId, text };
}

export function assistantDeltaEvent(
  sessionId: string,
  eventId: string,
  messageId: string,
  delta: string,
  final: boolean,
): AdapterEvent {
  return { kind: "assistant-delta", eventId, sessionId, messageId, delta, final };
}

export function assistantAbortEvent(sessionId: string, eventId: string, messageId: string): AdapterEvent {
  return { kind: "assistant-abort", eventId, sessionId, messageId };
}

export function assistantMessageEvent(sessionId: string, eventId: string, messageId: string, text: string): AdapterEvent {
  return { kind: "assistant-message", eventId, sessionId, messageId, text };
}

/** Whether a message ended without finishing: its stream is abandoned rather than completed. */
export function assistantAborted(stopReason: string | undefined): boolean {
  return stopReason === "aborted" || stopReason === "error";
}

export function assistantCompletionEvent(
  sessionId: string,
  messageId: string,
  streamed: boolean,
  text: () => string,
  stopReason: string | undefined,
  nonce: string,
): AdapterEvent {
  if (assistantAborted(stopReason)) {
    return assistantAbortEvent(sessionId, `assistant-abort:${nonce}`, messageId);
  }
  return assistantDeltaEvent(sessionId, `assistant-final:${nonce}`, messageId, streamed ? "" : text(), true);
}

export function callEvent(
  sessionId: string,
  eventId: string,
  toolCallId: string,
  toolName: string,
  input: unknown,
): AdapterEvent {
  return { kind: "call", eventId, sessionId, toolCallId, toolName, input };
}

export function resultEvent(
  sessionId: string,
  eventId: string,
  toolCallId: string,
  toolName: string,
  output: unknown,
  failed?: boolean,
): AdapterEvent {
  return { kind: "result", eventId, sessionId, toolCallId, toolName, output, failed };
}

export function turnEndEvent(sessionId: string, eventId: string, text: string): AdapterEvent {
  return { kind: "turn-end", eventId, sessionId, text };
}

export interface AdapterSample {
  eventId: string;
  sessionId: string;
  source: `tool:${string}` | "user-input" | "assistant-text";
  boundary: "sentence" | "message" | "turn" | "tool-call";
  text: string;
  /** A tool call's arguments as stable JSON, for structural rules; absent for every other sample, tool results included. */
  input?: string;
}

export interface AdapterDelivery {
  sessionId: string;
  /**
   * The subagent the delivery is for (`AgentRef.agentId`), as its adapter named it: only that agent's own events carry
   * it, at its calls and its stop, never the agent that dispatched it. Absent for the session's own agent.
   */
  agentId?: string | undefined;
  requested: RuleMode;
  mechanism: DeliveryMechanism;
  content: string;
  /** Distinct rule ids whose violations (or guidance) were rendered into `content`, first-seen order; empty when none was. */
  ruleIds: readonly string[];
  /** The rules behind `content`, first-seen order: what the person's one line per rule is built from, never the text. */
  rules: readonly SteerRule[];
  /** The steer strategy that shaped a code-rule steer; absent for every other delivery. */
  strategy?: SteerStrategy;
  /**
   * The tool call whose result carries this steer where the host can put it there (Pi, OMP): set for a code-rule steer
   * from that call's own edit check while its result is ingested. With `rewound` (the paths `rewind` rolled back), the
   * result is replaced by `content` and marked an error; otherwise `content` follows the result's own.
   */
  toolCallId?: string;
  rewound?: readonly string[];
  /** The in-flight conflict a Merge Assist note surfaces: the person's line for it (`conflictLine`); never the agent's text. */
  conflict?: ConflictNotice;
}

/** One rule a delivery steered (or logged) about, for the person's line and the dashboard; the coding agent never reads it. */
export interface SteerRule {
  readonly id: string;
  /** The rule's title, the words the person's line names it by (`steerTitle`); absent when it has none, and the id stands. */
  readonly title?: string | undefined;
  readonly state: "steered" | "logged";
  /** Where the rule comes from (`steerOrigin`'s sentence); absent when unknown. */
  readonly origin?: string | undefined;
  /** The rule's dashboard page, once a coding agent's adapter knows the dashboard (`linkDeliveries`). */
  readonly url?: string | undefined;
}

/** A conflict a delivery surfaces to the person: its id, the line's words, and its card's page once an adapter links it. */
export interface ConflictNotice {
  readonly id: string;
  /** `your edit overlaps PR #398 (Sam): model.rs · GrammarMatcher`. */
  readonly text: string;
  readonly url?: string | undefined;
}

/** The fields of a `SteerRule` that are optional text. */
const STEER_RULE_TEXT_FIELDS = ["title", "origin", "url"] as const;

/** Whether `value`, read back from a file or a host's transcript, is a `SteerRule`. */
export function isSteerRule(value: unknown): value is SteerRule {
  if (value === null || typeof value !== "object") return false;
  const rule = value as Partial<SteerRule>;
  return typeof rule.id === "string"
    && (rule.state === "steered" || rule.state === "logged")
    && STEER_RULE_TEXT_FIELDS.every(field => rule[field] === undefined || typeof rule[field] === "string");
}

/** Whether `value`, read back from a file, is a `ConflictNotice`. */
export function isConflictNotice(value: unknown): value is ConflictNotice {
  if (value === null || typeof value !== "object") return false;
  const notice = value as Partial<ConflictNotice>;
  return typeof notice.id === "string" && typeof notice.text === "string" && (notice.url === undefined || typeof notice.url === "string");
}

/** The `customType` every host records Rerail rule guidance under in its own session transcript. */
export const RULE_MESSAGE_TYPE = "rerail.rule" as const;

/**
 * The `customType` of the person's line for the steers that rode a tool call's own result (OMP): drawn like a
 * `rerail.rule` message, but for the person alone. The coding agent read those steers in the result, so the OMP adapter
 * takes this message out of every model request and the compaction guard out of what the host summarizes.
 */
export const STEER_LINE_MESSAGE_TYPE = "rerail.steer-line" as const;

type NativeRuleMessage = {
  customType: typeof RULE_MESSAGE_TYPE;
  content: string;
  display: true;
  details: Pick<AdapterDelivery, "requested" | "mechanism" | "sessionId" | "rules" | "conflict">;
};

/**
 * Sends each steer as a `rerail.rule` message, with the conflict a Merge Assist note surfaces for the person's line, and
 * records its receipt. A steer for a tool call (`toolCallId`) that `place` claims goes into that call's result
 * instead, and is recorded the same way; one it does not claim is sent.
 */
export async function sendNativeDeliveries(
  deliveries: readonly AdapterDelivery[],
  send: (message: NativeRuleMessage, options: { deliverAs: "steer" }) => void | Promise<void>,
  record: (sessionId: string, receiptId: string, ruleIds: readonly string[]) => void | Promise<void>,
  place?: (toolCallId: string, delivery: AdapterDelivery) => boolean,
): Promise<void> {
  for (const delivery of deliveries) {
    if (!steers(delivery.requested)) continue;
    const placed = delivery.toolCallId !== undefined && place?.(delivery.toolCallId, delivery) === true;
    if (!placed) {
      await send(
        {
          customType: RULE_MESSAGE_TYPE,
          content: delivery.content,
          display: true,
          details: {
            requested: delivery.requested,
            mechanism: delivery.mechanism,
            sessionId: delivery.sessionId,
            rules: delivery.rules,
            ...(delivery.conflict === undefined ? {} : { conflict: delivery.conflict }),
          },
        },
        { deliverAs: "steer" },
      );
    }
    // A note that names no rule (a Merge Assist note) shows the person no steer line, so it is not counted as a steer.
    if (delivery.content.trim() === "" || delivery.ruleIds.length === 0) continue;
    try {
      await record(delivery.sessionId, randomUUID(), delivery.ruleIds);
    } catch (error) {
      // A successful steer stays successful even if bookkeeping cannot persist it.
      console.error("rerail steering receipt:", error);
    }
  }
}

/**
 * What a tool result says once the steers `placed` in it ride it: a rolled-back edit's steers (`rewound`) replace the
 * result and mark it an error, and every other steer follows as its own text after what the result already says.
 * Undefined when none was placed.
 */
export function resultWithSteers<Block>(
  content: readonly Block[],
  placed: readonly Pick<AdapterDelivery, "content" | "rewound">[],
): { content: Array<Block | { type: "text"; text: string }>; isError?: true } | undefined {
  if (placed.length === 0) return undefined;
  const rewound = placed.filter(delivery => delivery.rewound !== undefined).map(delivery => delivery.content);
  const following = placed.filter(delivery => delivery.rewound === undefined).map(delivery => ({ type: "text" as const, text: delivery.content }));
  if (rewound.length === 0) return { content: [...content, ...following] };
  return { content: [{ type: "text", text: rewound.join("\n\n") }, ...following], isError: true };
}

/**
 * What the session-start note says about the repository's rules: how many are on, or that it is not set up yet;
 * `accepted: false` where the checkout is one a coding agent's session recorded by its remote alone, which runs none of
 * that repository's rules until a person runs `rerail start` there in a terminal of their own.
 */
export type SessionNoteRules = { setUp: true; ruleCount: number | null } | { setUp: false; accepted?: false };

/**
 * What the daemon's answer to an event says beside its deliveries, so a hook builds the session-start note and links a
 * steer without asking the daemon again. A field is absent where no answer carried it: the daemon is older than the
 * field, the event loop runs in the hook's own process, the answer links nothing (no session start, rule or conflict),
 * or no runtime of the daemon holds the session (a checkout Rerail stopped, a session not open there). The hook then
 * reads it from the daemon as before.
 */
export interface EventAnswerFacts {
  /** The checkout's dashboard, scoped to its repository and checkout; null where the daemon has none to open. */
  readonly dashboard?: string | null;
  /** At a session's start, what the note says about the session's rules. */
  readonly sessionNote?: SessionNoteRules;
}

/**
 * What the runtime that took an event holds of its session once it has, from which the answer's facts are made
 * without reading anything again: the checkout the session works in and, at a session's start, what its note says.
 */
export interface HeldSession {
  /** The repository and checkout the session works in; null where Rerail records no checkout there. */
  readonly checkout: { readonly repositoryKey: string; readonly checkoutPath: string } | null;
  /** At a session's start, what its note says about its rules. */
  readonly sessionNote?: SessionNoteRules;
}

/** What a hook that hands an event on is told of it as it goes (`RerailEventLoop.ingest`). */
export interface EventHandover {
  /**
   * Called once the event's request is written to the daemon, so a hook that will not wait for the answer knows the
   * event left it. A loop that sends no request (the daemon not reading, a runtime in the hook's process) never calls it.
   */
  readonly written?: () => void;
}

export interface RerailEventLoop {
  ingest(event: AdapterEvent, handover?: EventHandover): Promise<readonly AdapterDelivery[]>;
  /** The {@link EventAnswerFacts} of the answers to the events ingested so far; absent where answers carry none. */
  answerFacts?(): EventAnswerFacts;
  /**
   * True when the daemon is not reading: each event given to `ingest` is left for it to check once it reads again, and
   * answered with nothing; what the check finds reaches the agent with a later answer. The hook then holds no session
   * lock and writes its session's files only under the lock it takes for those writes, once its event is left, so a
   * lock it is not given costs it no event: it answers as a hook with nothing to deliver, and the steers held for the
   * session wait for the next hook the daemon answers. A host whose hook reads the agent's own record up to a mark
   * (Cursor's transcript) leaves both the record and the mark alone then, so the next hook the daemon answers sends it
   * through the rules; it still notes in that mark's file that the session sends its own text (Cursor's prompt hook),
   * as a hook the daemon answers does. A write the event itself depends on may take the lock before the event, briefly,
   * and goes without it when the lock is taken (Cursor's pairing of a failure without its call's id).
   */
  readonly untaken?: true;
}

/** What `loop`'s answers so far carried beside their deliveries; nothing from a loop whose answers carry none. */
export function answeredFacts(loop: RerailEventLoop): EventAnswerFacts {
  return loop.answerFacts?.() ?? {};
}
