/**
 * Zero-Zod wire codecs and strict structural validators for the engine socket's client path.
 * Keeps `zod` out of one-shot hook bundles while enforcing the same wire contract as `event-protocol.ts`.
 */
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
} from "../../engine/adapter-contract.js";
import type { ReportedPreimage } from "../../engine/code-rule/tool-result/reported-preimage.js";
import { RULE_MODES, type RuleMode } from "../../engine/catalog/rule-mode.js";

export const INACTIVE_SESSION = "inactive-session";
export const RERAIL_EVENT_ERROR_CODES = ["invalid-event", INACTIVE_SESSION, "unsupported-version", "internal-error", "overloaded"] as const;
export type RerailEventErrorCode = (typeof RERAIL_EVENT_ERROR_CODES)[number];
export const RERAIL_EVENT_MAX_FRAME_BYTES = 1024 * 1024;

export const EVENT_ANSWER_HEADER = "x-rerail-event-answer";
export const EVENT_ANSWER_WITH_FACTS = 2;
export const EVENT_ANSWER_WITH_UNACCEPTED_NOTE = 3;

export interface EngineRuntimeConfiguration {
  storageRoot: string;
  modelPath: string;
  /** Absent selects the engine service's own database. */
  databasePath?: string | undefined;
  workspaceRoot?: string | undefined;
}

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

const HOST_SET: ReadonlySet<string> = new Set(RERAIL_HOSTS);
const RULE_MODE_SET: ReadonlySet<string> = new Set(RULE_MODES);
const MECHANISM_SET: ReadonlySet<string> = new Set(["observe", "native-queue", "additional-context", "deferred-context"]);
const STRATEGY_SET: ReadonlySet<string> = new Set(STEER_STRATEGIES);
const ERROR_CODE_SET: ReadonlySet<string> = new Set(RERAIL_EVENT_ERROR_CODES);

function fail(message: string): never {
  throw new Error(`Invalid engine wire payload: ${message}`);
}

function asRecord(value: unknown, name: string): Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) fail(`${name} must be an object`);
  return value as Record<string, unknown>;
}

function checkAllowedKeys(record: Record<string, unknown>, allowed: ReadonlySet<string>, name: string): void {
  for (const key of Object.keys(record)) {
    if (!allowed.has(key)) fail(`${name} has unrecognized key "${key}"`);
  }
}

function nonEmptyString(value: unknown, name: string): string {
  if (typeof value !== "string" || value.length === 0) fail(`${name} must be a non-empty string`);
  return value;
}

function anyString(value: unknown, name: string): string {
  if (typeof value !== "string") fail(`${name} must be a string`);
  return value;
}

function optionalNonEmptyString(record: Record<string, unknown>, key: string, name: string, exact = false): string | undefined {
  if (!(key in record)) return undefined;
  const value = record[key];
  if (value === undefined) {
    if (exact) fail(`${name}.${key} cannot be undefined`);
    return undefined;
  }
  return nonEmptyString(value, `${name}.${key}`);
}

function optionalString(record: Record<string, unknown>, key: string, name: string, exact = false): string | undefined {
  if (!(key in record)) return undefined;
  const value = record[key];
  if (value === undefined) {
    if (exact) fail(`${name}.${key} cannot be undefined`);
    return undefined;
  }
  return anyString(value, `${name}.${key}`);
}

function stringArray(value: unknown, name: string, nonEmptyItems = false): string[] {
  if (!Array.isArray(value)) fail(`${name} must be an array`);
  return value.map((item, i) => (nonEmptyItems ? nonEmptyString(item, `${name}[${i}]`) : anyString(item, `${name}[${i}]`)));
}

const DISPATCHED_BY_KEYS = new Set(["sessionId", "agentId"]);
const SESSION_KEYS = new Set(["host", "sessionId", "cwd", "dispatchedBy"]);

function parseSession(value: unknown, name: string): AdapterSession {
  const record = asRecord(value, name);
  checkAllowedKeys(record, SESSION_KEYS, name);
  const host = record.host;
  if (typeof host !== "string" || !HOST_SET.has(host)) fail(`${name}.host is invalid`);
  const sessionId = nonEmptyString(record.sessionId, `${name}.sessionId`);
  const cwd = nonEmptyString(record.cwd, `${name}.cwd`);
  const out: AdapterSession = { host: host as RerailHost, sessionId, cwd };
  if (record.dispatchedBy !== undefined) {
    const db = asRecord(record.dispatchedBy, `${name}.dispatchedBy`);
    checkAllowedKeys(db, DISPATCHED_BY_KEYS, `${name}.dispatchedBy`);
    const dbSession = nonEmptyString(db.sessionId, `${name}.dispatchedBy.sessionId`);
    const dbAgent = optionalNonEmptyString(db, "agentId", `${name}.dispatchedBy`);
    return { ...out, dispatchedBy: dbAgent === undefined ? { sessionId: dbSession } : { sessionId: dbSession, agentId: dbAgent } };
  }
  return out;
}

const CONFIG_KEYS = new Set(["storageRoot", "modelPath", "databasePath", "workspaceRoot"]);

export function validateConfiguration(value: unknown): EngineRuntimeConfiguration {
  const record = asRecord(value, "configuration");
  checkAllowedKeys(record, CONFIG_KEYS, "configuration");
  const storageRoot = nonEmptyString(record.storageRoot, "configuration.storageRoot");
  const modelPath = nonEmptyString(record.modelPath, "configuration.modelPath");
  const databasePath = optionalNonEmptyString(record, "databasePath", "configuration");
  const workspaceRoot = optionalNonEmptyString(record, "workspaceRoot", "configuration");
  return {
    storageRoot,
    modelPath,
    ...(databasePath === undefined ? {} : { databasePath }),
    ...(workspaceRoot === undefined ? {} : { workspaceRoot }),
  };
}

const EDIT_EFFECT_KEYS = new Set(["kind", "files"]);
const COMMAND_EFFECT_KEYS = new Set(["kind", "command", "shell", "background"]);
const DISPATCH_EFFECT_KEYS = new Set(["kind", "agentId"]);
const KIND_ONLY_KEYS = new Set(["kind"]);

function validateCallEffect(value: unknown): CallEffect {
  const record = asRecord(value, "effect");
  switch (record.kind) {
    case "edit":
      checkAllowedKeys(record, EDIT_EFFECT_KEYS, "effect");
      return { kind: "edit", files: stringArray(record.files, "effect.files", true) };
    case "command":
      checkAllowedKeys(record, COMMAND_EFFECT_KEYS, "effect");
      if (record.shell !== "posix" && record.shell !== "powershell") fail("effect.shell is invalid");
      if (typeof record.background !== "boolean") fail("effect.background must be a boolean");
      return { kind: "command", command: anyString(record.command, "effect.command"), shell: record.shell, background: record.background };
    case "dispatch": {
      checkAllowedKeys(record, DISPATCH_EFFECT_KEYS, "effect");
      const agentId = optionalNonEmptyString(record, "agentId", "effect");
      return agentId === undefined ? { kind: "dispatch" } : { kind: "dispatch", agentId };
    }
    case "read":
      checkAllowedKeys(record, KIND_ONLY_KEYS, "effect");
      return { kind: "read" };
    case "other":
      checkAllowedKeys(record, KIND_ONLY_KEYS, "effect");
      return { kind: "other" };
    default:
      fail("effect.kind is invalid");
  }
}

const CREATED_PREIMAGE_KEYS = new Set(["kind", "path", "content"]);
const TEXT_PREIMAGE_KEYS = new Set(["kind", "path", "text"]);
const DIFF_PREIMAGE_KEYS = new Set(["kind", "path", "text", "hunks"]);
const HUNK_KEYS = new Set(["newStart", "oldStart", "lines"]);

function validateReportedPreimage(value: unknown): ReportedPreimage {
  const record = asRecord(value, "reported");
  switch (record.kind) {
    case "created": {
      checkAllowedKeys(record, CREATED_PREIMAGE_KEYS, "reported");
      const path = nonEmptyString(record.path, "reported.path");
      const content = optionalString(record, "content", "reported", true);
      return content === undefined ? { kind: "created", path } : { kind: "created", path, content };
    }
    case "text":
      checkAllowedKeys(record, TEXT_PREIMAGE_KEYS, "reported");
      return { kind: "text", path: nonEmptyString(record.path, "reported.path"), text: anyString(record.text, "reported.text") };
    case "diff": {
      checkAllowedKeys(record, DIFF_PREIMAGE_KEYS, "reported");
      const path = nonEmptyString(record.path, "reported.path");
      const text = optionalString(record, "text", "reported", true);
      if (!Array.isArray(record.hunks)) fail("reported.hunks must be an array");
      const hunks = record.hunks.map((item, idx) => {
        const h = asRecord(item, `reported.hunks[${idx}]`);
        checkAllowedKeys(h, HUNK_KEYS, `reported.hunks[${idx}]`);
        if (!Number.isInteger(h.newStart)) fail(`reported.hunks[${idx}].newStart must be an integer`);
        let oldStart: number | undefined;
        if ("oldStart" in h) {
          if (!Number.isInteger(h.oldStart)) fail(`reported.hunks[${idx}].oldStart must be an integer`);
          oldStart = h.oldStart as number;
        }
        const lines = stringArray(h.lines, `reported.hunks[${idx}].lines`);
        return oldStart === undefined ? { newStart: h.newStart as number, lines } : { newStart: h.newStart as number, oldStart, lines };
      });
      return text === undefined ? { kind: "diff", path, hunks } : { kind: "diff", path, text, hunks };
    }
    default:
      fail("reported.kind is invalid");
  }
}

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
const BG_ENDED_KEYS = new Set(["kind", "eventId", "toolCallId", "sessionId", "session"]);

export function validateAdapterEvent(value: unknown): AdapterEvent {
  const record = asRecord(value, "event");
  const eventId = nonEmptyString(record.eventId, "event.eventId");
  const optSession = () => (record.session === undefined ? {} : { session: parseSession(record.session, "event.session") });
  switch (record.kind) {
    case "session-start":
      checkAllowedKeys(record, SESSION_START_KEYS, "event");
      return { kind: "session-start", eventId, session: parseSession(record.session, "event.session") };
    case "session-end":
      checkAllowedKeys(record, SESSION_END_KEYS, "event");
      return { kind: "session-end", eventId, sessionId: nonEmptyString(record.sessionId, "event.sessionId"), ...optSession() };
    case "user-prompt": {
      checkAllowedKeys(record, USER_PROMPT_KEYS, "event");
      if (record.captured !== undefined && record.captured !== false) fail("event.captured must be false");
      return {
        kind: "user-prompt",
        eventId,
        sessionId: nonEmptyString(record.sessionId, "event.sessionId"),
        ...optSession(),
        text: anyString(record.text, "event.text"),
        ...(record.captured === false ? { captured: false as const } : {}),
      };
    }
    case "assistant-delta":
      checkAllowedKeys(record, ASSISTANT_DELTA_KEYS, "event");
      if (typeof record.final !== "boolean") fail("event.final must be boolean");
      return {
        kind: "assistant-delta",
        eventId,
        sessionId: nonEmptyString(record.sessionId, "event.sessionId"),
        ...optSession(),
        messageId: nonEmptyString(record.messageId, "event.messageId"),
        delta: anyString(record.delta, "event.delta"),
        final: record.final,
      };
    case "assistant-message":
      checkAllowedKeys(record, ASSISTANT_MESSAGE_KEYS, "event");
      return {
        kind: "assistant-message",
        eventId,
        sessionId: nonEmptyString(record.sessionId, "event.sessionId"),
        ...optSession(),
        messageId: nonEmptyString(record.messageId, "event.messageId"),
        text: anyString(record.text, "event.text"),
      };
    case "assistant-abort":
      checkAllowedKeys(record, ASSISTANT_ABORT_KEYS, "event");
      return {
        kind: "assistant-abort",
        eventId,
        sessionId: nonEmptyString(record.sessionId, "event.sessionId"),
        ...optSession(),
        messageId: nonEmptyString(record.messageId, "event.messageId"),
      };
    case "call": {
      checkAllowedKeys(record, CALL_KEYS, "event");
      const agentId = optionalNonEmptyString(record, "agentId", "event");
      const cwd = optionalNonEmptyString(record, "cwd", "event");
      const effect = record.effect === undefined ? undefined : validateCallEffect(record.effect);
      return {
        kind: "call",
        eventId,
        toolCallId: nonEmptyString(record.toolCallId, "event.toolCallId"),
        sessionId: nonEmptyString(record.sessionId, "event.sessionId"),
        ...optSession(),
        toolName: nonEmptyString(record.toolName, "event.toolName"),
        input: record.input,
        ...(agentId === undefined ? {} : { agentId }),
        ...(cwd === undefined ? {} : { cwd }),
        ...(effect === undefined ? {} : { effect }),
      };
    }
    case "result": {
      checkAllowedKeys(record, RESULT_KEYS, "event");
      if (record.failed !== undefined && typeof record.failed !== "boolean") fail("event.failed must be boolean");
      const reported = record.reported === undefined
        ? undefined
        : Array.isArray(record.reported)
          ? record.reported.map(validateReportedPreimage)
          : fail("event.reported must be an array");
      return {
        kind: "result",
        eventId,
        toolCallId: nonEmptyString(record.toolCallId, "event.toolCallId"),
        sessionId: nonEmptyString(record.sessionId, "event.sessionId"),
        ...optSession(),
        toolName: nonEmptyString(record.toolName, "event.toolName"),
        output: record.output,
        ...(record.failed === undefined ? {} : { failed: record.failed }),
        ...(reported === undefined ? {} : { reported }),
      };
    }
    case "turn-end":
      checkAllowedKeys(record, TURN_END_KEYS, "event");
      return { kind: "turn-end", eventId, sessionId: nonEmptyString(record.sessionId, "event.sessionId"), ...optSession(), text: anyString(record.text, "event.text") };
    case "agent-start": {
      checkAllowedKeys(record, AGENT_START_KEYS, "event");
      const cwd = optionalNonEmptyString(record, "cwd", "event");
      return {
        kind: "agent-start",
        eventId,
        sessionId: nonEmptyString(record.sessionId, "event.sessionId"),
        ...optSession(),
        agentId: nonEmptyString(record.agentId, "event.agentId"),
        ...(cwd === undefined ? {} : { cwd }),
      };
    }
    case "agent-stop":
      checkAllowedKeys(record, AGENT_STOP_KEYS, "event");
      return { kind: "agent-stop", eventId, sessionId: nonEmptyString(record.sessionId, "event.sessionId"), ...optSession(), agentId: nonEmptyString(record.agentId, "event.agentId") };
    case "background-ended": {
      checkAllowedKeys(record, BG_ENDED_KEYS, "event");
      const toolCallId = optionalNonEmptyString(record, "toolCallId", "event", true);
      return {
        kind: "background-ended",
        eventId,
        ...(toolCallId === undefined ? {} : { toolCallId }),
        sessionId: nonEmptyString(record.sessionId, "event.sessionId"),
        ...optSession(),
      };
    }
    default:
      fail("event.kind is invalid");
  }
}

const REQUEST_KEYS = new Set(["event", "configuration"]);
const RECEIPT_KEYS = new Set(["session", "receiptId", "ruleIds"]);
const RECEIPT_REQUEST_KEYS = new Set(["receipt", "configuration"]);

export function validateEngineRequest(value: unknown): { event: AdapterEvent; configuration?: EngineRuntimeConfiguration } {
  const record = asRecord(value, "request");
  checkAllowedKeys(record, REQUEST_KEYS, "request");
  const event = validateAdapterEvent(record.event);
  return record.configuration === undefined ? { event } : { event, configuration: validateConfiguration(record.configuration) };
}

export function validateReceiptRequest(value: unknown): { receipt: SteerReceipt; configuration?: EngineRuntimeConfiguration } {
  const record = asRecord(value, "receiptRequest");
  checkAllowedKeys(record, RECEIPT_REQUEST_KEYS, "receiptRequest");
  const r = asRecord(record.receipt, "receipt");
  checkAllowedKeys(r, RECEIPT_KEYS, "receipt");
  const receipt: SteerReceipt = {
    session: parseSession(r.session, "receipt.session"),
    receiptId: nonEmptyString(r.receiptId, "receipt.receiptId"),
    ruleIds: stringArray(r.ruleIds, "receipt.ruleIds"),
  };
  return record.configuration === undefined ? { receipt } : { receipt, configuration: validateConfiguration(record.configuration) };
}

const STEER_RULE_KEYS = new Set(["id", "title", "state", "origin", "url"]);
const CONFLICT_KEYS = new Set(["id", "text", "url"]);
const DELIVERY_KEYS = new Set(["sessionId", "agentId", "requested", "mechanism", "content", "ruleIds", "rules", "strategy", "toolCallId", "rewound", "conflict"]);
const SUCCESS_FRAME_KEYS = new Set(["eventId", "deliveries", "dashboard", "sessionNote"]);
const NOTE_SETUP_KEYS = new Set(["setUp", "ruleCount"]);
const NOTE_UNSET_KEYS = new Set(["setUp", "accepted"]);

function parseSteerRule(value: unknown, name: string): SteerRule {
  const record = asRecord(value, name);
  checkAllowedKeys(record, STEER_RULE_KEYS, name);
  const id = nonEmptyString(record.id, `${name}.id`);
  if (record.state !== "steered" && record.state !== "logged") fail(`${name}.state is invalid`);
  const title = optionalString(record, "title", name);
  const origin = optionalString(record, "origin", name);
  const url = optionalString(record, "url", name);
  return {
    id,
    state: record.state,
    ...(title === undefined ? {} : { title }),
    ...(origin === undefined ? {} : { origin }),
    ...(url === undefined ? {} : { url }),
  };
}

function parseConflictNotice(value: unknown, name: string): ConflictNotice {
  const record = asRecord(value, name);
  checkAllowedKeys(record, CONFLICT_KEYS, name);
  const id = nonEmptyString(record.id, `${name}.id`);
  const text = anyString(record.text, `${name}.text`);
  const url = optionalString(record, "url", name);
  return url === undefined ? { id, text } : { id, text, url };
}

function parseDelivery(value: unknown, index: number): AdapterDelivery {
  const name = `deliveries[${index}]`;
  const record = asRecord(value, name);
  checkAllowedKeys(record, DELIVERY_KEYS, name);
  const sessionId = nonEmptyString(record.sessionId, `${name}.sessionId`);
  const agentId = optionalNonEmptyString(record, "agentId", name, true);
  if (typeof record.requested !== "string" || !RULE_MODE_SET.has(record.requested)) fail(`${name}.requested is invalid`);
  if (typeof record.mechanism !== "string" || !MECHANISM_SET.has(record.mechanism)) fail(`${name}.mechanism is invalid`);
  const content = anyString(record.content, `${name}.content`);
  const ruleIds = stringArray(record.ruleIds, `${name}.ruleIds`);
  // Absent from a daemon that predates deliveries carrying their rules.
  const rules = record.rules === undefined
    ? []
    : Array.isArray(record.rules)
      ? record.rules.map((item, i) => parseSteerRule(item, `${name}.rules[${i}]`))
      : fail(`${name}.rules must be an array`);
  let strategy: AdapterDelivery["strategy"];
  if ("strategy" in record) {
    if (typeof record.strategy !== "string" || !STRATEGY_SET.has(record.strategy)) fail(`${name}.strategy is invalid`);
    strategy = record.strategy as AdapterDelivery["strategy"];
  }
  const toolCallId = optionalNonEmptyString(record, "toolCallId", name, true);
  let rewound: string[] | undefined;
  if ("rewound" in record) {
    rewound = stringArray(record.rewound, `${name}.rewound`);
  }
  let conflict: ConflictNotice | undefined;
  if ("conflict" in record) {
    conflict = parseConflictNotice(record.conflict, `${name}.conflict`);
  }
  return {
    sessionId,
    ...(agentId === undefined ? {} : { agentId }),
    requested: record.requested as RuleMode,
    mechanism: record.mechanism as AdapterDelivery["mechanism"],
    content,
    ruleIds,
    rules,
    ...(strategy === undefined ? {} : { strategy }),
    ...(toolCallId === undefined ? {} : { toolCallId }),
    ...(rewound === undefined ? {} : { rewound }),
    ...(conflict === undefined ? {} : { conflict }),
  };
}

function parseSessionNoteRules(value: unknown): SessionNoteRules {
  const record = asRecord(value, "sessionNote");
  if (record.setUp === true) {
    checkAllowedKeys(record, NOTE_SETUP_KEYS, "sessionNote");
    if (record.ruleCount !== null && (!Number.isInteger(record.ruleCount) || (record.ruleCount as number) < 0)) {
      fail("sessionNote.ruleCount must be a non-negative integer or null");
    }
    return { setUp: true, ruleCount: record.ruleCount as number | null };
  }
  if (record.setUp === false) {
    checkAllowedKeys(record, NOTE_UNSET_KEYS, "sessionNote");
    if ("accepted" in record) {
      if (record.accepted !== false) fail("sessionNote.accepted must be false");
      return { setUp: false, accepted: false };
    }
    return { setUp: false };
  }
  fail("sessionNote.setUp must be boolean");
}

export function decodeRerailEventResult(text: string): RerailEventSuccessFrame {
  const record = asRecord(JSON.parse(text) as unknown, "eventResult");
  checkAllowedKeys(record, SUCCESS_FRAME_KEYS, "eventResult");
  const eventId = nonEmptyString(record.eventId, "eventResult.eventId");
  if (!Array.isArray(record.deliveries)) fail("eventResult.deliveries must be an array");
  const deliveries = record.deliveries.map(parseDelivery);
  const out: RerailEventSuccessFrame = { eventId, deliveries };
  if ("dashboard" in record) {
    if (record.dashboard !== null && typeof record.dashboard !== "string") fail("eventResult.dashboard must be string or null");
    out.dashboard = record.dashboard;
  }
  if ("sessionNote" in record) {
    out.sessionNote = parseSessionNoteRules(record.sessionNote);
  }
  return out;
}

/** The code and the daemon's own message of a refusal that carries a code; undefined for any other answer. */
export function decodeEngineRefusal(text: string): { code: RerailEventErrorCode; message: string } | undefined {
  try {
    const parsed = JSON.parse(text) as unknown;
    if (typeof parsed !== "object" || parsed === null || Array.isArray(parsed)) return undefined;
    const { error, code } = parsed as { error?: unknown; code?: unknown };
    if (typeof error !== "string" || typeof code !== "string" || !ERROR_CODE_SET.has(code)) return undefined;
    return { code: code as RerailEventErrorCode, message: error };
  } catch {
    return undefined;
  }
}
