import { z } from "zod/v4";
import {
  RERAIL_HOSTS, STEER_STRATEGIES, type AdapterDelivery, type AdapterEvent, type CallEffect, type SessionNoteRules,
} from "../engine/adapter-contract.js";
import type { ReportedPreimage } from "../engine/code-rule/tool-result/reported-preimage.js";
import { databaseFailure } from "../engine/storage/damage/database-damage.js";
import { RULE_MODES } from "../engine/catalog/rule-mode.js";

export const RERAIL_EVENT_PROTOCOL_PREFACE = "RERAIL-EVENTS/1";
export const INACTIVE_SESSION = "inactive-session";
export const DATABASE_CORRUPT = "database-corrupt";

/** The codes an error frame of the event stream may carry. */
const RERAIL_EVENT_ERROR_CODES = ["invalid-event", INACTIVE_SESSION, DATABASE_CORRUPT, "unsupported-version", "internal-error", "overloaded"] as const;
export type RerailEventErrorCode = (typeof RERAIL_EVENT_ERROR_CODES)[number];
const EventErrorCodeSchema = z.enum(RERAIL_EVENT_ERROR_CODES);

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
 * class, so an error thrown from the package's other entry points is of another class. The daemon writes this code
 * beside the message of an event it refuses, and the stream's client gives it back to the error it throws
 * (`answerEngineRequest`, `postEngineEvent`), so a frame says the same in a build from a checkout and in an installed one.
 */
export function eventErrorCode(error: unknown): RerailEventErrorCode | undefined {
  if (!(error instanceof Error) || !("code" in error)) return undefined;
  const code = EventErrorCodeSchema.safeParse(error.code);
  return code.success ? code.data : undefined;
}
export const RERAIL_EVENT_MAX_FRAME_BYTES = 1024 * 1024;

const SessionSchema = z.object({
  host: z.enum(RERAIL_HOSTS),
  sessionId: z.string().min(1),
  cwd: z.string().min(1),
  dispatchedBy: z.object({ sessionId: z.string().min(1), agentId: z.string().min(1).optional() }).strict().optional(),
}).strict();

/** What a call does (`CallEffect`), as its adapter read it; the session ledger keeps it too. */
export const CallEffectSchema: z.ZodType<CallEffect> = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("edit"), files: z.array(z.string().min(1)) }).strict(),
  z.object({ kind: z.literal("command"), command: z.string(), shell: z.enum(["posix", "powershell"]), background: z.boolean() }).strict(),
  z.object({ kind: z.literal("dispatch"), agentId: z.string().min(1).optional() }).strict(),
  z.object({ kind: z.literal("read") }).strict(),
  z.object({ kind: z.literal("other") }).strict(),
]);

/** What a tool's result says a file it wrote held before (`ReportedPreimage`). */
const ReportedPreimageSchema: z.ZodType<ReportedPreimage> = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("created"), path: z.string().min(1), content: z.string().exactOptional() }).strict(),
  z.object({ kind: z.literal("text"), path: z.string().min(1), text: z.string() }).strict(),
  z.object({
    kind: z.literal("diff"), path: z.string().min(1), text: z.string().exactOptional(),
    hunks: z.array(z.object({ newStart: z.number().int(), oldStart: z.number().int().exactOptional(), lines: z.array(z.string()) }).strict()),
  }).strict(),
]);

export const AdapterEventSchema: z.ZodType<AdapterEvent> = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("session-start"), eventId: z.string().min(1), session: SessionSchema }).strict(),
  z.object({ kind: z.literal("session-end"), eventId: z.string().min(1), sessionId: z.string().min(1), session: SessionSchema.optional() }).strict(),
  z.object({ kind: z.literal("user-prompt"), eventId: z.string().min(1), sessionId: z.string().min(1), session: SessionSchema.optional(), text: z.string(), captured: z.literal(false).optional() }).strict(),
  z.object({ kind: z.literal("assistant-delta"), eventId: z.string().min(1), sessionId: z.string().min(1), session: SessionSchema.optional(), messageId: z.string().min(1), delta: z.string(), final: z.boolean() }).strict(),
  z.object({ kind: z.literal("assistant-message"), eventId: z.string().min(1), sessionId: z.string().min(1), session: SessionSchema.optional(), messageId: z.string().min(1), text: z.string() }).strict(),
  z.object({ kind: z.literal("assistant-abort"), eventId: z.string().min(1), sessionId: z.string().min(1), session: SessionSchema.optional(), messageId: z.string().min(1) }).strict(),
  z.object({ kind: z.literal("call"), eventId: z.string().min(1), toolCallId: z.string().min(1), sessionId: z.string().min(1), session: SessionSchema.optional(), toolName: z.string().min(1), input: z.unknown(), agentId: z.string().min(1).optional(), cwd: z.string().min(1).optional(), effect: CallEffectSchema.optional() }).strict(),
  z.object({ kind: z.literal("result"), eventId: z.string().min(1), toolCallId: z.string().min(1), sessionId: z.string().min(1), session: SessionSchema.optional(), toolName: z.string().min(1), output: z.unknown(), failed: z.boolean().optional(), reported: z.array(ReportedPreimageSchema).optional() }).strict(),
  z.object({ kind: z.literal("turn-end"), eventId: z.string().min(1), sessionId: z.string().min(1), session: SessionSchema.optional(), text: z.string() }).strict(),
  z.object({ kind: z.literal("agent-start"), eventId: z.string().min(1), sessionId: z.string().min(1), session: SessionSchema.optional(), agentId: z.string().min(1), cwd: z.string().min(1).optional() }).strict(),
  z.object({ kind: z.literal("agent-stop"), eventId: z.string().min(1), sessionId: z.string().min(1), session: SessionSchema.optional(), agentId: z.string().min(1) }).strict(),
  z.object({ kind: z.literal("background-ended"), eventId: z.string().min(1), toolCallId: z.string().min(1).exactOptional(), sessionId: z.string().min(1), session: SessionSchema.optional() }).strict(),
]);

/**
 * The receipt of a steer, as a hook hands it to the daemon once the answer that carried the steer is written: its
 * session, its id, which is its record's identity, so a receipt recorded twice counts once, and the rules it credits.
 */
export const SteerReceiptSchema = z.object({
  session: SessionSchema,
  receiptId: z.string().min(1),
  ruleIds: z.array(z.string()),
}).strict();
export type SteerReceipt = z.infer<typeof SteerReceiptSchema>;

/** A rule a delivery names, for the person's line (`SteerRule`). */
export const SteerRuleSchema = z.object({
  id: z.string().min(1),
  title: z.string().optional(),
  state: z.enum(["steered", "logged"]),
  origin: z.string().optional(),
  url: z.string().optional(),
}).strict();

/** The in-flight conflict a delivery surfaces to the person (`ConflictNotice`). */
export const ConflictNoticeSchema = z.object({
  id: z.string().min(1),
  text: z.string(),
  url: z.string().optional(),
}).strict();

const DeliverySchema: z.ZodType<AdapterDelivery> = z.object({
  sessionId: z.string().min(1),
  agentId: z.string().min(1).exactOptional(),
  requested: z.enum(RULE_MODES),
  mechanism: z.enum(["observe", "native-queue", "additional-context", "deferred-context"]),
  content: z.string(),
  ruleIds: z.array(z.string()),
  // Absent from a daemon that predates deliveries carrying their rules.
  rules: z.array(SteerRuleSchema).default([]),
  strategy: z.enum(STEER_STRATEGIES).exactOptional(),
  toolCallId: z.string().min(1).exactOptional(),
  rewound: z.array(z.string()).exactOptional(),
  conflict: ConflictNoticeSchema.exactOptional(),
}).strict();

const EventFrameSchema = z.object({ event: AdapterEventSchema }).strict();

export const EngineConfigurationSchema = z.object({
  storageRoot: z.string().min(1),
  modelPath: z.string().min(1),
  /** Absent selects the engine service's own database. */
  databasePath: z.string().min(1).optional(),
  workspaceRoot: z.string().min(1).optional(),
}).strict();
export type EngineRuntimeConfiguration = z.infer<typeof EngineConfigurationSchema>;

/** The engine request that hands the daemon a steer receipt. */
export const ReceiptRequestSchema = z.object({ receipt: SteerReceiptSchema, configuration: EngineConfigurationSchema.optional() }).strict();

/** The HTTP request that hands an event to the daemon, also stored when the daemon could not take it. */
export const EngineRequestSchema = z.object({
  event: AdapterEventSchema,
  configuration: EngineConfigurationSchema.optional(),
}).strict();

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

const SessionNoteRulesSchema: z.ZodType<SessionNoteRules> = z.discriminatedUnion("setUp", [
  z.object({ setUp: z.literal(true), ruleCount: z.number().int().nonnegative().nullable() }).strict(),
  z.object({ setUp: z.literal(false), accepted: z.literal(false).exactOptional() }).strict(),
]);

const EventSuccessFrameSchema = z.object({
  eventId: z.string().min(1),
  deliveries: z.array(DeliverySchema),
  dashboard: z.string().nullable().exactOptional(),
  sessionNote: SessionNoteRulesSchema.exactOptional(),
}).strict();
const EventErrorFrameSchema = z.object({
  eventId: z.string().min(1).nullable(),
  error: z.object({
    code: EventErrorCodeSchema,
    message: z.string(),
  }).strict(),
}).strict();

export type RerailEventFrame = z.infer<typeof EventFrameSchema>;
export type RerailEventSuccessFrame = z.infer<typeof EventSuccessFrameSchema>;
export type RerailEventErrorFrame = z.infer<typeof EventErrorFrameSchema>;
export type RerailEventResultFrame = RerailEventSuccessFrame | RerailEventErrorFrame;

export function decodeRerailEventResult(text: string): RerailEventSuccessFrame {
  return EventSuccessFrameSchema.parse(JSON.parse(text));
}

export function decodeRerailEventFrame(line: string): RerailEventFrame {
  if (Buffer.byteLength(line, "utf8") > RERAIL_EVENT_MAX_FRAME_BYTES) {
    throw new RangeError(`Rerail event frame exceeds ${RERAIL_EVENT_MAX_FRAME_BYTES} bytes`);
  }
  return EventFrameSchema.parse(JSON.parse(line));
}

/**
 * The body of the daemon's answer to a request it could not run: the error's message under `error`, as every daemon
 * writes it, and the protocol's code beside it when the error carries one (`eventErrorCode`). A client older than the
 * code reads the body as text.
 */
const EngineRefusalSchema = z.object({ error: z.string(), code: EventErrorCodeSchema.optional() });

export function encodeEngineRefusal(error: unknown): string {
  const damage = databaseFailure(error);
  if (damage !== undefined) return JSON.stringify({ error: damage, code: DATABASE_CORRUPT });
  const code = eventErrorCode(error);
  return JSON.stringify({ error: error instanceof Error ? error.message : String(error), ...(code === undefined ? {} : { code }) });
}

/** The code and the daemon's own message of a refusal that carries a code; undefined for any other answer. */
export function decodeEngineRefusal(text: string): { code: RerailEventErrorCode; message: string } | undefined {
  try {
    const refusal = EngineRefusalSchema.safeParse(JSON.parse(text));
    return refusal.success && refusal.data.code !== undefined ? { code: refusal.data.code, message: refusal.data.error } : undefined;
  } catch {
    return undefined;
  }
}

export function encodeRerailEventResult(frame: RerailEventResultFrame): string {
  const parsed = "error" in frame
    ? EventErrorFrameSchema.parse(frame)
    : EventSuccessFrameSchema.parse(frame);
  return JSON.stringify(parsed);
}
