import {
  STEER_STRATEGIES,
  type AdapterDelivery,
  type AdapterEvent,
  type AdapterSession,
  type ConflictNotice,
  type SessionNoteRules,
  type SteerRule,
} from "../../engine/adapter-contract.js";
import { RULE_MODES } from "../../engine/catalog/rule-mode.js";
import { databaseFailure } from "../../engine/storage/damage/database-damage.js";

export const RERAIL_EVENT_PROTOCOL_PREFACE = "RERAIL-EVENTS/1";
export const INACTIVE_SESSION = "inactive-session";
export const DATABASE_CORRUPT = "database-corrupt";
export const RERAIL_EVENT_MAX_FRAME_BYTES = 1024 * 1024;

/** The codes an error frame of the event stream may carry. */
export const RERAIL_EVENT_ERROR_CODES = [
  "invalid-event",
  INACTIVE_SESSION,
  DATABASE_CORRUPT,
  "unsupported-version",
  "internal-error",
  "overloaded",
] as const;
export type RerailEventErrorCode = (typeof RERAIL_EVENT_ERROR_CODES)[number];

const ERROR_CODE_SET: ReadonlySet<string> = new Set(RERAIL_EVENT_ERROR_CODES);
const MECHANISMS: readonly AdapterDelivery["mechanism"][] = ["observe", "native-queue", "additional-context", "deferred-context"];

function choice<T extends string>(value: unknown, allowed: readonly T[], label: string): T {
  const match = allowed.find(item => item === value);
  if (match === undefined) throw new Error(`Invalid ${label}`);
  return match;
}

/**
 * The header a hook sends with an event when it reads the answer's `dashboard` and `sessionNote`, with the answer
 * version it reads. The answer schema is strict, so a daemon adds those fields only for a hook that asks: a hook
 * older than them refuses an answer that carries them. A daemon older than them ignores the header and answers without
 * them, and the hook then reads both from the daemon's HTTP API as before.
 */
export const EVENT_ANSWER_HEADER = "x-rerail-event-answer";
/** The answer version that adds `dashboard` and `sessionNote`. */
export const EVENT_ANSWER_WITH_FACTS = 2;
/**
 * The answer version whose `sessionNote` may say `accepted: false` (`SessionNoteRules`); a daemon tells a hook that
 * reads an older one the note of a checkout not set up instead, which that hook's strict schema takes.
 */
export const EVENT_ANSWER_WITH_UNACCEPTED_NOTE = 3;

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
 * (a system call's `ENOENT`). Read by `code`, not by class, so bundles with separate class identities agree.
 */
export function eventErrorCode(error: unknown): RerailEventErrorCode | undefined {
  if (!(error instanceof Error) || !("code" in error)) return undefined;
  return typeof error.code === "string" && ERROR_CODE_SET.has(error.code)
    ? (error.code as RerailEventErrorCode)
    : undefined;
}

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

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function assertAllowedKeys(obj: Record<string, unknown>, allowed: ReadonlySet<string>, label: string): void {
  for (const key of Object.keys(obj)) {
    if (!allowed.has(key)) throw new Error(`Unexpected key "${key}" in ${label}`);
  }
}

function nonEmptyString(value: unknown, label: string): string {
  if (typeof value !== "string" || value.length === 0) throw new Error(`Invalid ${label}`);
  return value;
}

function stringArray(value: unknown, label: string): string[] {
  if (!Array.isArray(value) || !value.every(item => typeof item === "string")) throw new Error(`Invalid ${label}`);
  return value as string[];
}

const STEER_RULE_KEYS: ReadonlySet<string> = new Set(["id", "title", "state", "origin", "url"]);

function parseSteerRule(value: unknown): SteerRule {
  if (!isRecord(value)) throw new Error("Invalid steer rule");
  assertAllowedKeys(value, STEER_RULE_KEYS, "steer rule");
  const id = nonEmptyString(value.id, "steer rule id");
  const state = choice(value.state, ["steered", "logged"], "steer rule state");
  const details: { title?: string; origin?: string; url?: string } = {};
  for (const key of ["title", "origin", "url"] as const) {
    const text = value[key];
    if (text === undefined) continue;
    if (typeof text !== "string") throw new Error(`Invalid steer rule ${key}`);
    details[key] = text;
  }
  return { id, state, ...details };
}

const CONFLICT_NOTICE_KEYS: ReadonlySet<string> = new Set(["id", "text", "url"]);

function parseConflictNotice(value: unknown): ConflictNotice {
  if (!isRecord(value)) throw new Error("Invalid conflict notice");
  assertAllowedKeys(value, CONFLICT_NOTICE_KEYS, "conflict notice");
  const id = nonEmptyString(value.id, "conflict id");
  if (typeof value.text !== "string") throw new Error("Invalid conflict text");
  if (value.url !== undefined && typeof value.url !== "string") throw new Error("Invalid conflict url");
  return {
    id,
    text: value.text,
    ...(value.url === undefined ? {} : { url: value.url }),
  };
}

const DELIVERY_KEYS: ReadonlySet<string> = new Set([
  "sessionId",
  "agentId",
  "requested",
  "mechanism",
  "content",
  "ruleIds",
  "rules",
  "strategy",
  "toolCallId",
  "rewound",
  "conflict",
]);

function parseDelivery(value: unknown): AdapterDelivery {
  if (!isRecord(value)) throw new Error("Invalid delivery");
  assertAllowedKeys(value, DELIVERY_KEYS, "delivery");
  const sessionId = nonEmptyString(value.sessionId, "delivery.sessionId");
  const requested = choice(value.requested, RULE_MODES, "delivery.requested");
  const mechanism = choice(value.mechanism, MECHANISMS, "delivery.mechanism");
  if (typeof value.content !== "string") throw new Error("Invalid delivery.content");
  const ruleIds = stringArray(value.ruleIds, "delivery.ruleIds");
  let rules: SteerRule[];
  if (value.rules === undefined) {
    rules = [];
  } else {
    if (!Array.isArray(value.rules)) throw new Error("Invalid delivery.rules");
    rules = value.rules.map(parseSteerRule);
  }
  return deliveryDetails({ sessionId, requested, mechanism, content: value.content, ruleIds, rules }, value);
}

function deliveryDetails(delivery: AdapterDelivery, value: Record<string, unknown>): AdapterDelivery {
  if ("agentId" in value) delivery.agentId = nonEmptyString(value.agentId, "delivery.agentId");
  if ("strategy" in value) delivery.strategy = choice(value.strategy, STEER_STRATEGIES, "delivery.strategy");
  if ("toolCallId" in value) delivery.toolCallId = nonEmptyString(value.toolCallId, "delivery.toolCallId");
  if ("rewound" in value) delivery.rewound = stringArray(value.rewound, "delivery.rewound");
  if ("conflict" in value) delivery.conflict = parseConflictNotice(value.conflict);
  return delivery;
}

const SESSION_NOTE_SET_UP_KEYS: ReadonlySet<string> = new Set(["setUp", "ruleCount"]);
const SESSION_NOTE_NOT_SET_UP_KEYS: ReadonlySet<string> = new Set(["setUp", "accepted"]);

function parseSessionNote(value: unknown): SessionNoteRules {
  if (!isRecord(value) || typeof value.setUp !== "boolean") throw new Error("Invalid sessionNote");
  if (value.setUp) {
    assertAllowedKeys(value, SESSION_NOTE_SET_UP_KEYS, "sessionNote");
    return { setUp: true, ruleCount: ruleCount(value.ruleCount) };
  }
  assertAllowedKeys(value, SESSION_NOTE_NOT_SET_UP_KEYS, "sessionNote");
  if ("accepted" in value) {
    if (value.accepted !== false) throw new Error("Invalid sessionNote.accepted");
    return { setUp: false, accepted: false };
  }
  return { setUp: false };
}

function ruleCount(count: unknown): number | null {
  if (count !== null && (typeof count !== "number" || !Number.isInteger(count) || count < 0)) {
    throw new Error("Invalid sessionNote.ruleCount");
  }
  return count;
}

function dashboardUrl(value: unknown): string | null {
  if (value !== null && typeof value !== "string") throw new Error("Invalid dashboard");
  return value;
}

const SUCCESS_FRAME_KEYS: ReadonlySet<string> = new Set(["eventId", "deliveries", "dashboard", "sessionNote"]);

/** Strict, zero-zod decoder for `EventSuccessFrameSchema` responses from the engine service. */
export function decodeRerailEventResult(text: string): RerailEventSuccessFrame {
  const raw: unknown = JSON.parse(text);
  if (!isRecord(raw)) throw new Error("Invalid event result frame");
  assertAllowedKeys(raw, SUCCESS_FRAME_KEYS, "event result frame");
  const eventId = nonEmptyString(raw.eventId, "eventId");
  if (!Array.isArray(raw.deliveries)) throw new Error("Invalid deliveries");
  const deliveries = raw.deliveries.map(parseDelivery);
  const frame: RerailEventSuccessFrame = { eventId, deliveries };
  if ("dashboard" in raw) frame.dashboard = dashboardUrl(raw.dashboard);
  if ("sessionNote" in raw) {
    frame.sessionNote = parseSessionNote(raw.sessionNote);
  }
  return frame;
}

export function encodeEngineRefusal(error: unknown): string {
  const damage = databaseFailure(error);
  if (damage !== undefined) return JSON.stringify({ error: damage, code: DATABASE_CORRUPT });
  const code = eventErrorCode(error);
  return JSON.stringify({ error: error instanceof Error ? error.message : String(error), ...(code === undefined ? {} : { code }) });
}

/** The code and the daemon's own message of a refusal that carries a code; undefined for any other answer. */
export function decodeEngineRefusal(text: string): { code: RerailEventErrorCode; message: string } | undefined {
  try {
    const raw: unknown = JSON.parse(text);
    if (!isRecord(raw) || typeof raw.error !== "string") return undefined;
    if (typeof raw.code !== "string" || !ERROR_CODE_SET.has(raw.code)) return undefined;
    return { code: raw.code as RerailEventErrorCode, message: raw.error };
  } catch {
    return undefined;
  }
}

/** Encodes a hook event request without loading Zod; the daemon validates the full schema on arrival. */
export function encodeEngineRequest(event: AdapterEvent, configuration?: EngineRuntimeConfiguration): string {
  if (!isRecord(event) || typeof event.kind !== "string") throw new Error("Invalid engine event request");
  nonEmptyString(event.eventId, "engine event request");
  const payload = configuration === undefined ? { event } : { event, configuration };
  const body = JSON.stringify(payload);
  if (Buffer.byteLength(body) > RERAIL_EVENT_MAX_FRAME_BYTES) throw new RangeError("Kernel event exceeds frame limit");
  return body;
}

/** Encodes a steer receipt request without loading Zod; the daemon validates the full schema on arrival. */
export function encodeReceiptRequest(receipt: SteerReceipt, configuration?: EngineRuntimeConfiguration): string {
  if (!isRecord(receipt) || typeof receipt.receiptId !== "string" || receipt.receiptId.length === 0) {
    throw new Error("Invalid receipt request");
  }
  return JSON.stringify(configuration === undefined ? { receipt } : { receipt, configuration });
}
