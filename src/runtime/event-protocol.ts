import { z } from "zod/v4";
import {
  RERAIL_HOSTS, STEER_STRATEGIES, type AdapterDelivery, type AdapterEvent, type CallEffect, type SessionNoteRules,
} from "../engine/adapter-contract.js";
import type { ReportedPreimage } from "../engine/code-rule/tool-result/reported-preimage.js";
import { RULE_MODES } from "../engine/catalog/rule-mode.js";
import {
  DATABASE_CORRUPT,
  decodeEngineRefusal,
  decodeRerailEventResult,
  encodeEngineRefusal,
  encodeEngineRequest,
  encodeReceiptRequest,
  EVENT_ANSWER_HEADER,
  EVENT_ANSWER_WITH_FACTS,
  EVENT_ANSWER_WITH_UNACCEPTED_NOTE,
  eventErrorCode,
  INACTIVE_SESSION,
  InactiveSessionError,
  RERAIL_EVENT_ERROR_CODES,
  RERAIL_EVENT_MAX_FRAME_BYTES,
  RERAIL_EVENT_PROTOCOL_PREFACE,
  type EngineRuntimeConfiguration,
  type RerailEventErrorCode,
  type RerailEventErrorFrame,
  type RerailEventResultFrame,
  type RerailEventSuccessFrame,
  type SteerReceipt,
} from "./daemon/event-wire.js";

export {
  DATABASE_CORRUPT,
  decodeEngineRefusal,
  decodeRerailEventResult,
  encodeEngineRefusal,
  encodeEngineRequest,
  encodeReceiptRequest,
  EVENT_ANSWER_HEADER,
  EVENT_ANSWER_WITH_FACTS,
  EVENT_ANSWER_WITH_UNACCEPTED_NOTE,
  eventErrorCode,
  INACTIVE_SESSION,
  InactiveSessionError,
  RERAIL_EVENT_MAX_FRAME_BYTES,
  RERAIL_EVENT_PROTOCOL_PREFACE,
  type EngineRuntimeConfiguration,
  type RerailEventErrorCode,
  type RerailEventErrorFrame,
  type RerailEventResultFrame,
  type RerailEventSuccessFrame,
  type SteerReceipt,
};

const EventErrorCodeSchema = z.enum(RERAIL_EVENT_ERROR_CODES);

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

/** The engine request that hands the daemon a steer receipt. */
export const ReceiptRequestSchema = z.object({ receipt: SteerReceiptSchema, configuration: EngineConfigurationSchema.optional() }).strict();

/** The HTTP request that hands an event to the daemon, also stored when the daemon could not take it. */
export const EngineRequestSchema = z.object({
  event: AdapterEventSchema,
  configuration: EngineConfigurationSchema.optional(),
}).strict();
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

export function decodeRerailEventFrame(line: string): RerailEventFrame {
  if (Buffer.byteLength(line, "utf8") > RERAIL_EVENT_MAX_FRAME_BYTES) {
    throw new RangeError(`Rerail event frame exceeds ${RERAIL_EVENT_MAX_FRAME_BYTES} bytes`);
  }
  return EventFrameSchema.parse(JSON.parse(line));
}

export function encodeRerailEventResult(frame: RerailEventResultFrame): string {
  const parsed = "error" in frame
    ? EventErrorFrameSchema.parse(frame)
    : EventSuccessFrameSchema.parse(frame);
  return JSON.stringify(parsed);
}
