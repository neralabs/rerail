import {
  RERAIL_HOSTS,
  STEER_STRATEGIES,
  type AdapterDelivery,
  type AdapterEvent,
  type AdapterSession,
  type CallEffect,
  type ConflictNotice,
  type RerailHost,
  type SessionNoteRules,
  type SteerRule,
  type SteerStrategy,
} from "../../engine/adapter-contract.js";
import type { ReportedPreimage } from "../../engine/code-rule/tool-result/reported-preimage.js";
import { RULE_MODES, type RuleMode } from "../../engine/catalog/rule-mode.js";

export const RERAIL_EVENT_PROTOCOL_PREFACE = "RERAIL-EVENTS/1";
export const INACTIVE_SESSION = "inactive-session";

/** The codes an error frame of the event stream may carry. */
export const RERAIL_EVENT_ERROR_CODES = ["invalid-event", INACTIVE_SESSION, "unsupported-version", "internal-error", "overloaded"] as const;
export type RerailEventErrorCode = (typeof RERAIL_EVENT_ERROR_CODES)[number];
const EVENT_ERROR_CODE_SET: ReadonlySet<string> = new Set(RERAIL_EVENT_ERROR_CODES);
const RERAIL_HOST_SET: ReadonlySet<string> = new Set(RERAIL_HOSTS);
const RULE_MODE_SET: ReadonlySet<string> = new Set(RULE_MODES);
const STEER_STRATEGY_SET: ReadonlySet<string> = new Set(STEER_STRATEGIES);
const MECHANISM_SET: ReadonlySet<string> = new Set(["observe", "native-queue", "additional-context", "deferred-context"]);
const SHELL_SET: ReadonlySet<string> = new Set(["posix", "powershell"]);
const RULE_STATE_SET: ReadonlySet<string> = new Set(["steered", "logged"]);

/**
 * An event for a session the runtime has not started or has ended; the event stream answers it as `inactive-session`.
 * The stream reads the `code`, not the class, so an event loop may throw any `Error` whose `code` is `inactive-session`.
 */
export class InactiveSessionError extends Error {
  readonly code = INACTIVE_SESSION;

  constructor(sessionId: string) {
    super(`Inactive session: ${sessionId}`);
  }
}

/**
 * The protocol's code `error` carries in its `code`, or undefined for an error with none or with another kind of code
 * (a system call's `ENOENT`). Read by `code`, not by class: `build:events` bundles the stream with its own copy of each
 * class, so an error thrown from the package's other entry points is of another class.
 */
export function eventErrorCode(error: unknown): RerailEventErrorCode | undefined {
  if (!(error instanceof Error) || !("code" in error)) return undefined;
  return typeof error.code === "string" && EVENT_ERROR_CODE_SET.has(error.code)
    ? (error.code as RerailEventErrorCode)
    : undefined;
}

export const RERAIL_EVENT_MAX_FRAME_BYTES = 1024 * 1024;

/**
 * The header a hook sends with an event when it reads the answer's `dashboard` and `sessionNote`, with the answer
 * version it reads. The answer schema is strict, so a daemon adds those fields only for a hook that asks: a hook
 * older than them refuses an answer that carries them.
 */
export const EVENT_ANSWER_HEADER = "x-rerail-event-answer";
/** The answer version that adds `dashboard` and `sessionNote`. */
export const EVENT_ANSWER_WITH_FACTS = 2;
/**
 * The answer version whose `sessionNote` may say `accepted: false` (`SessionNoteRules`); a daemon tells a hook that
 * reads an older one the note of a checkout not set up instead, which that hook's strict schema takes.
 */
export const EVENT_ANSWER_WITH_UNACCEPTED_NOTE = 3;

export interface SteerReceipt {
  session: AdapterSession;
  receiptId: string;
  ruleIds: string[];
}

export interface RerailEventSuccessFrame {
  eventId: string;
  deliveries: AdapterDelivery[];
  dashboard?: string | null;
  sessionNote?: SessionNoteRules;
}

export interface RerailEventErrorFrame {
  eventId: string | null;
  error: {
    code: RerailEventErrorCode;
    message: string;
  };
}

export type RerailEventResultFrame = RerailEventSuccessFrame | RerailEventErrorFrame;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function fail(what: string): never {
  throw new Error(`Invalid ${what}`);
}

function assertRecord(value: unknown, what: string, allowed: ReadonlySet<string>): Record<string, unknown> {
  if (!isRecord(value)) fail(what);
  for (const key of Object.keys(value)) {
    if (!allowed.has(key)) fail(`${what}: unrecognized key ${key}`);
  }
  return value;
}

function nonEmptyString(value: unknown, what: string): string {
  if (typeof value !== "string" || value.length === 0) fail(what);
  return value;
}

function exactOptionalNonEmptyString(record: Record<string, unknown>, key: string, what: string): string | undefined {
  if (!(key in record)) return undefined;
  return nonEmptyString(record[key], `${what}.${key}`);
}

function optionalNonEmptyString(record: Record<string, unknown>, key: string, what: string): string | undefined {
  const value = record[key];
  if (value === undefined) return undefined;
  return nonEmptyString(value, `${what}.${key}`);
}

function optionalString(record: Record<string, unknown>, key: string, what: string): string | undefined {
  const value = record[key];
  if (value === undefined) return undefined;
  if (typeof value !== "string") fail(`${what}.${key}`);
  return value;
}

const DISPATCHED_BY_KEYS = new Set(["sessionId", "agentId"]);
const SESSION_KEYS = new Set(["host", "sessionId", "cwd", "dispatchedBy"]);
const EDIT_EFFECT_KEYS = new Set(["kind", "files"]);
const COMMAND_EFFECT_KEYS = new Set(["kind", "command", "shell", "background"]);
const DISPATCH_EFFECT_KEYS = new Set(["kind", "agentId"]);
const KIND_ONLY_KEYS = new Set(["kind"]);
const CREATED_PREIMAGE_KEYS = new Set(["kind", "path", "content"]);
const TEXT_PREIMAGE_KEYS = new Set(["kind", "path", "text"]);
const DIFF_PREIMAGE_KEYS = new Set(["kind", "path", "text", "hunks"]);
const DIFF_HUNK_KEYS = new Set(["newStart", "oldStart", "lines"]);

const SESSION_START_KEYS = new Set(["kind", "eventId", "session"]);
const SESSION_END_KEYS = new Set(["kind", "eventId", "sessionId", "session"]);
const USER_PROMPT_KEYS = new Set(["kind", "eventId", "sessionId", "session", "text", "captured"]);
const ASSISTANT_DELTA_KEYS = new Set(["kind", "eventId", "sessionId", "session", "messageId", "delta", "final"]);
const ASSISTANT_MESSAGE_KEYS = new Set(["kind", "eventId", "sessionId", "session", "messageId", "text"]);
const ASSISTANT_ABORT_KEYS = new Set(["kind", "eventId", "sessionId", "session", "messageId"]);
const CALL_KEYS = new Set(["kind", "eventId", "toolCallId", "sessionId", "session", "toolName", "input", "agentId", "cwd", "effect"]);
const RESULT_KEYS = new Set(["kind", "eventId", "toolCallId", "sessionId", "session", "toolName", "output", "failed", "reported"]);
const TURN_END_KEYS = new Set(["kind", "eventId", "sessionId", "session", "text"]);
const AGENT_START_KEYS = new Set(["kind", "eventId", "sessionId", "session", "agentId", "cwd"]);
const AGENT_STOP_KEYS = new Set(["kind", "eventId", "sessionId", "session", "agentId"]);
const BACKGROUND_ENDED_KEYS = new Set(["kind", "eventId", "toolCallId", "sessionId", "session"]);

const STEER_RULE_KEYS = new Set(["id", "title", "state", "origin", "url"]);
const CONFLICT_KEYS = new Set(["id", "text", "url"]);
const DELIVERY_KEYS = new Set(["sessionId", "agentId", "requested", "mechanism", "content", "ruleIds", "rules", "strategy", "toolCallId", "rewound", "conflict"]);
const SESSION_NOTE_TRUE_KEYS = new Set(["setUp", "ruleCount"]);
const SESSION_NOTE_FALSE_KEYS = new Set(["setUp", "accepted"]);
const SUCCESS_FRAME_KEYS = new Set(["eventId", "deliveries", "dashboard", "sessionNote"]);
const RECEIPT_KEYS = new Set(["session", "receiptId", "ruleIds"]);

function validateSession(value: unknown, what: string): AdapterSession {
  const record = assertRecord(value, what, SESSION_KEYS);
  if (typeof record.host !== "string" || !RERAIL_HOST_SET.has(record.host)) fail(`${what}.host`);
  const sessionId = nonEmptyString(record.sessionId, `${what}.sessionId`);
  const cwd = nonEmptyString(record.cwd, `${what}.cwd`);
  let dispatchedBy: AdapterSession["dispatchedBy"];
  if (record.dispatchedBy !== undefined) {
    const parent = assertRecord(record.dispatchedBy, `${what}.dispatchedBy`, DISPATCHED_BY_KEYS);
    const parentId = nonEmptyString(parent.sessionId, `${what}.dispatchedBy.sessionId`);
    const parentAgent = optionalNonEmptyString(parent, "agentId", `${what}.dispatchedBy`);
    dispatchedBy = parentAgent === undefined ? { sessionId: parentId } : { sessionId: parentId, agentId: parentAgent };
  }
  return {
    host: record.host as RerailHost,
    sessionId,
    cwd,
    ...(dispatchedBy === undefined ? {} : { dispatchedBy }),
  };
}

function validateCallEffect(value: unknown): CallEffect {
  if (!isRecord(value) || typeof value.kind !== "string") fail("CallEffect");
  switch (value.kind) {
    case "edit": {
      const record = assertRecord(value, "CallEffect", EDIT_EFFECT_KEYS);
      if (!Array.isArray(record.files) || !record.files.every(f => typeof f === "string" && f.length > 0)) fail("CallEffect.files");
      return { kind: "edit", files: record.files };
    }
    case "command": {
      const record = assertRecord(value, "CallEffect", COMMAND_EFFECT_KEYS);
      if (typeof record.command !== "string") fail("CallEffect.command");
      if (typeof record.shell !== "string" || !SHELL_SET.has(record.shell)) fail("CallEffect.shell");
      if (typeof record.background !== "boolean") fail("CallEffect.background");
      return { kind: "command", command: record.command, shell: record.shell as "posix" | "powershell", background: record.background };
    }
    case "dispatch": {
      const record = assertRecord(value, "CallEffect", DISPATCH_EFFECT_KEYS);
      const agentId = optionalNonEmptyString(record, "agentId", "CallEffect");
      return agentId === undefined ? { kind: "dispatch" } : { kind: "dispatch", agentId };
    }
    case "read":
      assertRecord(value, "CallEffect", KIND_ONLY_KEYS);
      return { kind: "read" };
    case "other":
      assertRecord(value, "CallEffect", KIND_ONLY_KEYS);
      return { kind: "other" };
    default:
      fail("CallEffect.kind");
  }
}

function validateReportedPreimage(value: unknown): ReportedPreimage {
  if (!isRecord(value) || typeof value.kind !== "string") fail("ReportedPreimage");
  switch (value.kind) {
    case "created": {
      const record = assertRecord(value, "ReportedPreimage", CREATED_PREIMAGE_KEYS);
      const path = nonEmptyString(record.path, "ReportedPreimage.path");
      if ("content" in record && typeof record.content !== "string") fail("ReportedPreimage.content");
      return "content" in record ? { kind: "created", path, content: record.content as string } : { kind: "created", path };
    }
    case "text": {
      const record = assertRecord(value, "ReportedPreimage", TEXT_PREIMAGE_KEYS);
      const path = nonEmptyString(record.path, "ReportedPreimage.path");
      if (typeof record.text !== "string") fail("ReportedPreimage.text");
      return { kind: "text", path, text: record.text };
    }
    case "diff": {
      const record = assertRecord(value, "ReportedPreimage", DIFF_PREIMAGE_KEYS);
      const path = nonEmptyString(record.path, "ReportedPreimage.path");
      if ("text" in record && typeof record.text !== "string") fail("ReportedPreimage.text");
      if (!Array.isArray(record.hunks)) fail("ReportedPreimage.hunks");
      const hunks = record.hunks.map(hunk => {
        const h = assertRecord(hunk, "ReportedPreimage.hunk", DIFF_HUNK_KEYS);
        if (typeof h.newStart !== "number" || !Number.isInteger(h.newStart)) fail("ReportedPreimage.hunk.newStart");
        if ("oldStart" in h && (typeof h.oldStart !== "number" || !Number.isInteger(h.oldStart))) fail("ReportedPreimage.hunk.oldStart");
        if (!Array.isArray(h.lines) || !h.lines.every(line => typeof line === "string")) fail("ReportedPreimage.hunk.lines");
        return "oldStart" in h
          ? { newStart: h.newStart, oldStart: h.oldStart as number, lines: h.lines as string[] }
          : { newStart: h.newStart, lines: h.lines as string[] };
      });
      return "text" in record ? { kind: "diff", path, text: record.text as string, hunks } : { kind: "diff", path, hunks };
    }
    default:
      fail("ReportedPreimage.kind");
  }
}

/** Validates an `AdapterEvent` with the same strict rules as `AdapterEventSchema`, without loading Zod. */
export function validateAdapterEvent(value: unknown): AdapterEvent {
  if (!isRecord(value) || typeof value.kind !== "string") fail("AdapterEvent");
  const optSession = (record: Record<string, unknown>): AdapterSession | undefined =>
    record.session === undefined ? undefined : validateSession(record.session, "AdapterEvent.session");
  switch (value.kind) {
    case "session-start": {
      const r = assertRecord(value, "AdapterEvent", SESSION_START_KEYS);
      return { kind: "session-start", eventId: nonEmptyString(r.eventId, "eventId"), session: validateSession(r.session, "session") };
    }
    case "session-end": {
      const r = assertRecord(value, "AdapterEvent", SESSION_END_KEYS);
      const session = optSession(r);
      return { kind: "session-end", eventId: nonEmptyString(r.eventId, "eventId"), sessionId: nonEmptyString(r.sessionId, "sessionId"), ...(session === undefined ? {} : { session }) };
    }
    case "user-prompt": {
      const r = assertRecord(value, "AdapterEvent", USER_PROMPT_KEYS);
      if (typeof r.text !== "string") fail("AdapterEvent.text");
      if (r.captured !== undefined && r.captured !== false) fail("AdapterEvent.captured");
      const session = optSession(r);
      return {
        kind: "user-prompt",
        eventId: nonEmptyString(r.eventId, "eventId"),
        sessionId: nonEmptyString(r.sessionId, "sessionId"),
        ...(session === undefined ? {} : { session }),
        text: r.text,
        ...(r.captured === false ? { captured: false as const } : {}),
      };
    }
    case "assistant-delta": {
      const r = assertRecord(value, "AdapterEvent", ASSISTANT_DELTA_KEYS);
      if (typeof r.delta !== "string" || typeof r.final !== "boolean") fail("AdapterEvent");
      const session = optSession(r);
      return {
        kind: "assistant-delta",
        eventId: nonEmptyString(r.eventId, "eventId"),
        sessionId: nonEmptyString(r.sessionId, "sessionId"),
        ...(session === undefined ? {} : { session }),
        messageId: nonEmptyString(r.messageId, "messageId"),
        delta: r.delta,
        final: r.final,
      };
    }
    case "assistant-message": {
      const r = assertRecord(value, "AdapterEvent", ASSISTANT_MESSAGE_KEYS);
      if (typeof r.text !== "string") fail("AdapterEvent.text");
      const session = optSession(r);
      return {
        kind: "assistant-message",
        eventId: nonEmptyString(r.eventId, "eventId"),
        sessionId: nonEmptyString(r.sessionId, "sessionId"),
        ...(session === undefined ? {} : { session }),
        messageId: nonEmptyString(r.messageId, "messageId"),
        text: r.text,
      };
    }
    case "assistant-abort": {
      const r = assertRecord(value, "AdapterEvent", ASSISTANT_ABORT_KEYS);
      const session = optSession(r);
      return {
        kind: "assistant-abort",
        eventId: nonEmptyString(r.eventId, "eventId"),
        sessionId: nonEmptyString(r.sessionId, "sessionId"),
        ...(session === undefined ? {} : { session }),
        messageId: nonEmptyString(r.messageId, "messageId"),
      };
    }
    case "call": {
      const r = assertRecord(value, "AdapterEvent", CALL_KEYS);
      const session = optSession(r);
      const agentId = optionalNonEmptyString(r, "agentId", "AdapterEvent");
      const cwd = optionalNonEmptyString(r, "cwd", "AdapterEvent");
      const effect = r.effect === undefined ? undefined : validateCallEffect(r.effect);
      return {
        kind: "call",
        eventId: nonEmptyString(r.eventId, "eventId"),
        toolCallId: nonEmptyString(r.toolCallId, "toolCallId"),
        sessionId: nonEmptyString(r.sessionId, "sessionId"),
        ...(session === undefined ? {} : { session }),
        toolName: nonEmptyString(r.toolName, "toolName"),
        input: r.input,
        ...(agentId === undefined ? {} : { agentId }),
        ...(cwd === undefined ? {} : { cwd }),
        ...(effect === undefined ? {} : { effect }),
      };
    }
    case "result": {
      const r = assertRecord(value, "AdapterEvent", RESULT_KEYS);
      const session = optSession(r);
      if (r.failed !== undefined && typeof r.failed !== "boolean") fail("AdapterEvent.failed");
      const reported = r.reported === undefined
        ? undefined
        : Array.isArray(r.reported) ? r.reported.map(validateReportedPreimage) : fail("AdapterEvent.reported");
      return {
        kind: "result",
        eventId: nonEmptyString(r.eventId, "eventId"),
        toolCallId: nonEmptyString(r.toolCallId, "toolCallId"),
        sessionId: nonEmptyString(r.sessionId, "sessionId"),
        ...(session === undefined ? {} : { session }),
        toolName: nonEmptyString(r.toolName, "toolName"),
        output: r.output,
        ...(r.failed === undefined ? {} : { failed: r.failed }),
        ...(reported === undefined ? {} : { reported }),
      };
    }
    case "turn-end": {
      const r = assertRecord(value, "AdapterEvent", TURN_END_KEYS);
      if (typeof r.text !== "string") fail("AdapterEvent.text");
      const session = optSession(r);
      return {
        kind: "turn-end",
        eventId: nonEmptyString(r.eventId, "eventId"),
        sessionId: nonEmptyString(r.sessionId, "sessionId"),
        ...(session === undefined ? {} : { session }),
        text: r.text,
      };
    }
    case "agent-start": {
      const r = assertRecord(value, "AdapterEvent", AGENT_START_KEYS);
      const session = optSession(r);
      const cwd = optionalNonEmptyString(r, "cwd", "AdapterEvent");
      return {
        kind: "agent-start",
        eventId: nonEmptyString(r.eventId, "eventId"),
        sessionId: nonEmptyString(r.sessionId, "sessionId"),
        ...(session === undefined ? {} : { session }),
        agentId: nonEmptyString(r.agentId, "agentId"),
        ...(cwd === undefined ? {} : { cwd }),
      };
    }
    case "agent-stop": {
      const r = assertRecord(value, "AdapterEvent", AGENT_STOP_KEYS);
      const session = optSession(r);
      return {
        kind: "agent-stop",
        eventId: nonEmptyString(r.eventId, "eventId"),
        sessionId: nonEmptyString(r.sessionId, "sessionId"),
        ...(session === undefined ? {} : { session }),
        agentId: nonEmptyString(r.agentId, "agentId"),
      };
    }
    case "background-ended": {
      const r = assertRecord(value, "AdapterEvent", BACKGROUND_ENDED_KEYS);
      const session = optSession(r);
      const toolCallId = exactOptionalNonEmptyString(r, "toolCallId", "AdapterEvent");
      return {
        kind: "background-ended",
        eventId: nonEmptyString(r.eventId, "eventId"),
        ...(toolCallId === undefined ? {} : { toolCallId }),
        sessionId: nonEmptyString(r.sessionId, "sessionId"),
        ...(session === undefined ? {} : { session }),
      };
    }
    default:
      fail("AdapterEvent.kind");
  }
}

export function validateSteerReceipt(value: unknown): SteerReceipt {
  const r = assertRecord(value, "SteerReceipt", RECEIPT_KEYS);
  if (!Array.isArray(r.ruleIds) || !r.ruleIds.every(id => typeof id === "string")) fail("SteerReceipt.ruleIds");
  return {
    session: validateSession(r.session, "SteerReceipt.session"),
    receiptId: nonEmptyString(r.receiptId, "SteerReceipt.receiptId"),
    ruleIds: r.ruleIds,
  };
}

function parseSteerRule(value: unknown): SteerRule {
  const r = assertRecord(value, "SteerRule", STEER_RULE_KEYS);
  const id = nonEmptyString(r.id, "SteerRule.id");
  const title = optionalString(r, "title", "SteerRule");
  if (typeof r.state !== "string" || !RULE_STATE_SET.has(r.state)) fail("SteerRule.state");
  const origin = optionalString(r, "origin", "SteerRule");
  const url = optionalString(r, "url", "SteerRule");
  return {
    id,
    state: r.state as "steered" | "logged",
    ...(title === undefined ? {} : { title }),
    ...(origin === undefined ? {} : { origin }),
    ...(url === undefined ? {} : { url }),
  };
}

function parseConflictNotice(value: unknown): ConflictNotice {
  const r = assertRecord(value, "ConflictNotice", CONFLICT_KEYS);
  const id = nonEmptyString(r.id, "ConflictNotice.id");
  if (typeof r.text !== "string") fail("ConflictNotice.text");
  const url = optionalString(r, "url", "ConflictNotice");
  return { id, text: r.text, ...(url === undefined ? {} : { url }) };
}

function parseDelivery(value: unknown): AdapterDelivery {
  const r = assertRecord(value, "Delivery", DELIVERY_KEYS);
  const sessionId = nonEmptyString(r.sessionId, "Delivery.sessionId");
  const agentId = exactOptionalNonEmptyString(r, "agentId", "Delivery");
  if (typeof r.requested !== "string" || !RULE_MODE_SET.has(r.requested)) fail("Delivery.requested");
  if (typeof r.mechanism !== "string" || !MECHANISM_SET.has(r.mechanism)) fail("Delivery.mechanism");
  if (typeof r.content !== "string") fail("Delivery.content");
  if (!Array.isArray(r.ruleIds) || !r.ruleIds.every(id => typeof id === "string")) fail("Delivery.ruleIds");
  const rules = r.rules === undefined
    ? []
    : Array.isArray(r.rules) ? r.rules.map(parseSteerRule) : fail("Delivery.rules");
  let strategy: SteerStrategy | undefined;
  if ("strategy" in r) {
    if (typeof r.strategy !== "string" || !STEER_STRATEGY_SET.has(r.strategy)) fail("Delivery.strategy");
    strategy = r.strategy as SteerStrategy;
  }
  const toolCallId = exactOptionalNonEmptyString(r, "toolCallId", "Delivery");
  let rewound: string[] | undefined;
  if ("rewound" in r) {
    if (!Array.isArray(r.rewound) || !r.rewound.every(p => typeof p === "string")) fail("Delivery.rewound");
    rewound = r.rewound;
  }
  const conflict = "conflict" in r ? parseConflictNotice(r.conflict) : undefined;
  return {
    sessionId,
    ...(agentId === undefined ? {} : { agentId }),
    requested: r.requested as RuleMode,
    mechanism: r.mechanism as AdapterDelivery["mechanism"],
    content: r.content,
    ruleIds: r.ruleIds,
    rules,
    ...(strategy === undefined ? {} : { strategy }),
    ...(toolCallId === undefined ? {} : { toolCallId }),
    ...(rewound === undefined ? {} : { rewound }),
    ...(conflict === undefined ? {} : { conflict }),
  };
}

function parseSessionNoteRules(value: unknown): SessionNoteRules {
  if (!isRecord(value) || typeof value.setUp !== "boolean") fail("SessionNoteRules");
  if (value.setUp) {
    const r = assertRecord(value, "SessionNoteRules", SESSION_NOTE_TRUE_KEYS);
    if (r.ruleCount !== null && (typeof r.ruleCount !== "number" || !Number.isInteger(r.ruleCount) || r.ruleCount < 0)) {
      fail("SessionNoteRules.ruleCount");
    }
    return { setUp: true, ruleCount: r.ruleCount as number | null };
  }
  const r = assertRecord(value, "SessionNoteRules", SESSION_NOTE_FALSE_KEYS);
  if ("accepted" in r && r.accepted !== false) fail("SessionNoteRules.accepted");
  return "accepted" in r ? { setUp: false, accepted: false } : { setUp: false };
}

/** Decodes an event success frame with the same strict checks as `EventSuccessFrameSchema`, without loading Zod. */
export function decodeRerailEventResult(text: string): RerailEventSuccessFrame {
  const r = assertRecord(JSON.parse(text), "EventSuccessFrame", SUCCESS_FRAME_KEYS);
  const eventId = nonEmptyString(r.eventId, "EventSuccessFrame.eventId");
  if (!Array.isArray(r.deliveries)) fail("EventSuccessFrame.deliveries");
  const deliveries = r.deliveries.map(parseDelivery);
  let dashboard: string | null | undefined;
  const hasDashboard = "dashboard" in r;
  if (hasDashboard) {
    if (r.dashboard !== null && typeof r.dashboard !== "string") fail("EventSuccessFrame.dashboard");
    dashboard = r.dashboard as string | null;
  }
  const sessionNote = "sessionNote" in r ? parseSessionNoteRules(r.sessionNote) : undefined;
  const frame: RerailEventSuccessFrame = { eventId, deliveries };
  if (hasDashboard) frame.dashboard = dashboard!;
  if (sessionNote !== undefined) frame.sessionNote = sessionNote;
  return frame;
}

export function encodeEngineRefusal(error: unknown): string {
  const code = eventErrorCode(error);
  return JSON.stringify({ error: error instanceof Error ? error.message : String(error), ...(code === undefined ? {} : { code }) });
}

/** The code and the daemon's own message of a refusal that carries a code; undefined for any other answer. */
export function decodeEngineRefusal(text: string): { code: RerailEventErrorCode; message: string } | undefined {
  try {
    const value: unknown = JSON.parse(text);
    if (!isRecord(value) || typeof value.error !== "string" || typeof value.code !== "string") return undefined;
    if (!EVENT_ERROR_CODE_SET.has(value.code)) return undefined;
    return { code: value.code as RerailEventErrorCode, message: value.error };
  } catch {
    return undefined;
  }
}
