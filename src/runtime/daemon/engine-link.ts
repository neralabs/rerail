import { Agent, request, type ClientRequest } from "node:http";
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
import { DAEMON_ACCESS_HEADER, ENGINE_ANSWER_WAIT_MS, type EngineEndpoint } from "../daemon-control.js";

/** The path a hook posts its event to (`ingestEngineEvent`). */
export const EVENTS_PATH = "/events";
/** The path a hook posts the receipt of a steer its answer carried to (`EngineLink.handReceipt`). */
export const RECEIPTS_PATH = "/receipts";

export const RERAIL_EVENT_MAX_FRAME_BYTES = 1024 * 1024;
export const EVENT_ANSWER_HEADER = "x-rerail-event-answer";
export const EVENT_ANSWER_WITH_FACTS = 2;
export const EVENT_ANSWER_WITH_UNACCEPTED_NOTE = 3;

export type EngineRefusalCode = "invalid-event" | "inactive-session" | "unsupported-version" | "internal-error" | "overloaded";

export interface EngineRuntimeConfiguration {
  storageRoot: string;
  modelPath: string;
  /** Absent selects the engine service's own database. */
  databasePath?: string | undefined;
  workspaceRoot?: string | undefined;
}

export interface EngineSteerReceipt {
  session: AdapterSession;
  receiptId: string;
  ruleIds: string[];
}

export interface EngineEventAnswer {
  eventId: string;
  deliveries: AdapterDelivery[];
  dashboard?: string | null;
  sessionNote?: SessionNoteRules;
}

const REFUSAL_CODES: ReadonlySet<string> = new Set(["invalid-event", "inactive-session", "unsupported-version", "internal-error", "overloaded"]);
const RULE_MODE_SET: ReadonlySet<string> = new Set(RULE_MODES);
const MECHANISM_SET: ReadonlySet<string> = new Set(["observe", "native-queue", "additional-context", "deferred-context"]);
const STRATEGY_SET: ReadonlySet<string> = new Set(STEER_STRATEGIES);
const STEER_RULE_KEYS: ReadonlySet<string> = new Set(["id", "title", "state", "origin", "url"]);
const CONFLICT_KEYS: ReadonlySet<string> = new Set(["id", "text", "url"]);
const DELIVERY_KEYS: ReadonlySet<string> = new Set([
  "sessionId", "agentId", "requested", "mechanism", "content", "ruleIds", "rules", "strategy", "toolCallId", "rewound", "conflict",
]);
const SESSION_NOTE_TRUE_KEYS: ReadonlySet<string> = new Set(["setUp", "ruleCount"]);
const SESSION_NOTE_FALSE_KEYS: ReadonlySet<string> = new Set(["setUp", "accepted"]);
const ANSWER_KEYS: ReadonlySet<string> = new Set(["eventId", "deliveries", "dashboard", "sessionNote"]);

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function nonEmptyString(value: unknown, label: string): string {
  if (typeof value !== "string" || value.length === 0) throw new Error(`Invalid ${label}`);
  return value;
}

function assertAllowedKeys(record: Record<string, unknown>, allowed: ReadonlySet<string>, label: string): void {
  for (const key of Object.keys(record)) {
    if (!allowed.has(key)) throw new Error(`Unexpected key ${key} in ${label}`);
  }
}

function parseStringArray(value: unknown, label: string): string[] {
  if (!Array.isArray(value) || !value.every(item => typeof item === "string")) throw new Error(`Invalid ${label}`);
  return value;
}

function parseSteerRule(value: unknown): SteerRule {
  if (!isRecord(value)) throw new Error("Invalid steer rule");
  assertAllowedKeys(value, STEER_RULE_KEYS, "steer rule");
  const id = nonEmptyString(value.id, "steer rule id");
  if (value.state !== "steered" && value.state !== "logged") throw new Error("Invalid steer rule state");
  if (value.title !== undefined && typeof value.title !== "string") throw new Error("Invalid steer rule title");
  if (value.origin !== undefined && typeof value.origin !== "string") throw new Error("Invalid steer rule origin");
  if (value.url !== undefined && typeof value.url !== "string") throw new Error("Invalid steer rule url");
  return {
    id,
    state: value.state,
    ...(value.title === undefined ? {} : { title: value.title }),
    ...(value.origin === undefined ? {} : { origin: value.origin }),
    ...(value.url === undefined ? {} : { url: value.url }),
  };
}

function parseConflictNotice(value: unknown): ConflictNotice {
  if (!isRecord(value)) throw new Error("Invalid conflict notice");
  assertAllowedKeys(value, CONFLICT_KEYS, "conflict notice");
  const id = nonEmptyString(value.id, "conflict notice id");
  if (typeof value.text !== "string") throw new Error("Invalid conflict notice text");
  if (value.url !== undefined && typeof value.url !== "string") throw new Error("Invalid conflict notice url");
  return { id, text: value.text, ...(value.url === undefined ? {} : { url: value.url }) };
}

function parseDelivery(value: unknown): AdapterDelivery {
  if (!isRecord(value)) throw new Error("Invalid delivery");
  assertAllowedKeys(value, DELIVERY_KEYS, "delivery");
  const sessionId = nonEmptyString(value.sessionId, "delivery sessionId");
  if (value.agentId !== undefined) nonEmptyString(value.agentId, "delivery agentId");
  if (typeof value.requested !== "string" || !RULE_MODE_SET.has(value.requested)) throw new Error("Invalid delivery requested mode");
  if (typeof value.mechanism !== "string" || !MECHANISM_SET.has(value.mechanism)) throw new Error("Invalid delivery mechanism");
  if (typeof value.content !== "string") throw new Error("Invalid delivery content");
  const ruleIds = parseStringArray(value.ruleIds, "delivery ruleIds");
  const rules = value.rules === undefined
    ? []
    : Array.isArray(value.rules) ? value.rules.map(parseSteerRule) : (() => { throw new Error("Invalid delivery rules"); })();
  if (value.strategy !== undefined && (typeof value.strategy !== "string" || !STRATEGY_SET.has(value.strategy))) {
    throw new Error("Invalid delivery strategy");
  }
  if (value.toolCallId !== undefined) nonEmptyString(value.toolCallId, "delivery toolCallId");
  const rewound = value.rewound === undefined ? undefined : parseStringArray(value.rewound, "delivery rewound");
  const conflict = value.conflict === undefined ? undefined : parseConflictNotice(value.conflict);
  return {
    sessionId,
    ...(value.agentId === undefined ? {} : { agentId: value.agentId as string }),
    requested: value.requested as AdapterDelivery["requested"],
    mechanism: value.mechanism as AdapterDelivery["mechanism"],
    content: value.content,
    ruleIds,
    rules,
    ...(value.strategy === undefined ? {} : { strategy: value.strategy as NonNullable<AdapterDelivery["strategy"]> }),
    ...(value.toolCallId === undefined ? {} : { toolCallId: value.toolCallId as string }),
    ...(rewound === undefined ? {} : { rewound }),
    ...(conflict === undefined ? {} : { conflict }),
  };
}

function parseSessionNoteRules(value: unknown): SessionNoteRules {
  if (!isRecord(value) || typeof value.setUp !== "boolean") throw new Error("Invalid sessionNote");
  if (value.setUp) {
    assertAllowedKeys(value, SESSION_NOTE_TRUE_KEYS, "sessionNote");
    const count = value.ruleCount;
    if (count !== null && (typeof count !== "number" || !Number.isInteger(count) || count < 0)) {
      throw new Error("Invalid sessionNote ruleCount");
    }
    return { setUp: true, ruleCount: count };
  }
  assertAllowedKeys(value, SESSION_NOTE_FALSE_KEYS, "sessionNote");
  if (value.accepted !== undefined && value.accepted !== false) throw new Error("Invalid sessionNote accepted");
  return value.accepted === false ? { setUp: false, accepted: false } : { setUp: false };
}

/** Parses the daemon's strict JSON answer to `/events` without loading Zod. */
function decodeEventAnswer(text: string): EngineEventAnswer {
  const parsed: unknown = JSON.parse(text);
  if (!isRecord(parsed)) throw new Error("Invalid kernel response frame");
  assertAllowedKeys(parsed, ANSWER_KEYS, "kernel response");
  const eventId = nonEmptyString(parsed.eventId, "kernel response eventId");
  if (!Array.isArray(parsed.deliveries)) throw new Error("Invalid kernel response deliveries");
  const deliveries = parsed.deliveries.map(parseDelivery);
  if (parsed.dashboard !== undefined && parsed.dashboard !== null && typeof parsed.dashboard !== "string") {
    throw new Error("Invalid kernel response dashboard");
  }
  const sessionNote = parsed.sessionNote === undefined ? undefined : parseSessionNoteRules(parsed.sessionNote);
  return {
    eventId,
    deliveries,
    ...(parsed.dashboard === undefined ? {} : { dashboard: parsed.dashboard as string | null }),
    ...(sessionNote === undefined ? {} : { sessionNote }),
  };
}

function decodeRefusal(text: string): { code: EngineRefusalCode; message: string } | undefined {
  try {
    const parsed: unknown = JSON.parse(text);
    if (!isRecord(parsed) || typeof parsed.error !== "string" || typeof parsed.code !== "string") return undefined;
    return REFUSAL_CODES.has(parsed.code) ? { code: parsed.code as EngineRefusalCode, message: parsed.error } : undefined;
  } catch {
    return undefined;
  }
}

/** The body that hands `event` to the engine service: over its socket, or left untaken in the home (`untaken-events.ts`). */
export function engineRequestBody(event: AdapterEvent, configuration?: EngineRuntimeConfiguration): string {
  nonEmptyString(event.eventId, "eventId");
  if (configuration !== undefined) {
    nonEmptyString(configuration.storageRoot, "configuration.storageRoot");
    nonEmptyString(configuration.modelPath, "configuration.modelPath");
    if (configuration.databasePath !== undefined) nonEmptyString(configuration.databasePath, "configuration.databasePath");
    if (configuration.workspaceRoot !== undefined) nonEmptyString(configuration.workspaceRoot, "configuration.workspaceRoot");
  }
  const body = JSON.stringify(configuration === undefined ? { event } : { event, configuration });
  if (Buffer.byteLength(body) > RERAIL_EVENT_MAX_FRAME_BYTES) throw new RangeError("Kernel event exceeds frame limit");
  return body;
}

/**
 * How long the event's request to `endpoint` waits for its answer, from the request: {@link ENGINE_ANSWER_WAIT_MS}, less
 * what a proof on the engine that came first took (`proofTookMs`), and at least 1 ms, since a socket reads 0 as no limit.
 */
function answerWaitMs(endpoint: EngineEndpoint): number {
  return endpoint.proofTookMs === undefined ? ENGINE_ANSWER_WAIT_MS : Math.max(1, ENGINE_ANSWER_WAIT_MS - endpoint.proofTookMs);
}

/**
 * The daemon refused the event with a code of the event protocol, so the stream's frame says it as a runtime in the
 * stream's own process would have thrown it (`eventErrorCode`): an event of a session the daemon does not hold is
 * `inactive-session`, with the runtime's own message.
 */
class EngineRefusalError extends Error {
  override readonly name = "EngineRefusalError";
  readonly code: EngineRefusalCode;

  constructor(message: string, code: EngineRefusalCode) {
    super(message);
    this.code = code;
  }
}

function failedAnswer(status: number, text: string): Error {
  const refusal = decodeRefusal(text);
  return refusal === undefined ? new Error(`Kernel request failed (${status}): ${text}`) : new EngineRefusalError(refusal.message, refusal.code);
}

interface EngineAnswer {
  status: number;
  text: string;
}

interface EngineCall {
  agent: Agent | false;
  headers?: Record<string, string>;
}

/** Posts `body` to `path` on the engine socket at `endpoint`, with its capability, as `call` says. The request is the caller's to bound. */
function postEngine(endpoint: EngineEndpoint, { agent, headers }: EngineCall, path: string, body: string): { sent: ClientRequest; answer: Promise<EngineAnswer> } {
  const answer = Promise.withResolvers<EngineAnswer>();
  const sent = request(
    {
      socketPath: endpoint.socketPath,
      method: "POST",
      path,
      agent,
      headers: {
        "content-type": "application/json",
        "content-length": Buffer.byteLength(body),
        ...headers,
        ...(endpoint.accessToken === undefined ? {} : { [DAEMON_ACCESS_HEADER]: endpoint.accessToken }),
      },
    },
    (response) => {
      const chunks: Buffer[] = [];
      response.on("data", (chunk: Buffer) => chunks.push(chunk));
      response.on("error", answer.reject);
      response.on("end", () => answer.resolve({ status: response.statusCode ?? 0, text: Buffer.concat(chunks).toString("utf8") }));
    },
  );
  sent.on("error", answer.reject);
  sent.end(body);
  return { sent, answer: answer.promise };
}

type EnginePost = (path: string, body: string) => ReturnType<typeof postEngine>;

async function postEngineEvent(
  endpoint: EngineEndpoint,
  event: AdapterEvent,
  configuration: EngineRuntimeConfiguration | undefined,
  call: EngineCall,
  written?: () => void,
): Promise<EngineEventAnswer> {
  const body = engineRequestBody(event, configuration);
  const { sent, answer } = postEngine(endpoint, call, EVENTS_PATH, body);
  // Once the whole body is handed to the connection.
  if (written !== undefined) sent.once("finish", written);
  sent.setTimeout(answerWaitMs(endpoint), () => sent.destroy(new Error("Kernel request timed out")));
  const { status, text } = await answer;
  if (status !== 200) throw failedAnswer(status, text);
  const result = decodeEventAnswer(text);
  if (result.eventId !== event.eventId) throw new Error("Kernel response event identity mismatch");
  return result;
}

export async function ingestEngineEvent(
  endpoint: EngineEndpoint,
  event: AdapterEvent,
  configuration?: EngineRuntimeConfiguration,
): Promise<readonly AdapterDelivery[]> {
  return (await postEngineEvent(endpoint, event, configuration, { agent: false })).deliveries;
}

/**
 * The daemon's whole answer to `event`: its deliveries and, from a daemon that has them, the facts a hook builds the
 * session-start note and a steer's link from (`EVENT_ANSWER_HEADER`). Sent over a connection of `agent`'s, or of its own
 * (`false`) that closes after the answer. `written` is called once the request is written.
 */
export async function ingestEngineEventAnswer(
  endpoint: EngineEndpoint,
  event: AdapterEvent,
  configuration?: EngineRuntimeConfiguration,
  agent: Agent | false = false,
  written?: () => void,
): Promise<EngineEventAnswer> {
  return await postEngineEvent(endpoint, event, configuration, { agent, headers: { [EVENT_ANSWER_HEADER]: String(EVENT_ANSWER_WITH_UNACCEPTED_NOTE) } }, written);
}

/**
 * Hands `receipt` to the engine service; true once it took it, recorded or kept until the write lock is given back.
 * False when it did not, so the caller records it itself.
 */
async function handEngineReceipt(
  post: EnginePost,
  receipt: EngineSteerReceipt,
  configuration: EngineRuntimeConfiguration | undefined,
  signal?: AbortSignal,
): Promise<boolean> {
  const body = JSON.stringify(configuration === undefined ? { receipt } : { receipt, configuration });
  const { sent, answer } = post(RECEIPTS_PATH, body);
  const drop = (): void => void sent.destroy(new Error("The hook stopped waiting for the Rerail daemon"));
  signal?.addEventListener("abort", drop, { once: true });
  try {
    return (await answer).status === 200;
  } catch {
    return false;
  } finally {
    signal?.removeEventListener("abort", drop);
  }
}

/**
 * A hook's link to the engine service: its events, and then the receipt of a steer its answer carried when another
 * connection held the database's write lock, go over one connection kept open between them, so the receipt makes no
 * connect of its own.
 */
export interface EngineLink {
  /** The daemon's whole answer to `event`, its facts included (`ingestEngineEventAnswer`); `written` once it is sent. */
  ingest(event: AdapterEvent, configuration?: EngineRuntimeConfiguration, written?: () => void): Promise<EngineEventAnswer>;
  /**
   * Hands `receipt` to the service that answered the events (`handEngineReceipt`); false when it did not take it.
   * `signal` ends the wait for its answer.
   */
  handReceipt(receipt: EngineSteerReceipt, configuration?: EngineRuntimeConfiguration, signal?: AbortSignal): Promise<boolean>;
}

export function engineLink(endpoint: EngineEndpoint): EngineLink {
  const agent = new Agent({ keepAlive: true });
  return {
    ingest: (event, configuration, written) => ingestEngineEventAnswer(endpoint, event, configuration, agent, written),
    handReceipt: (receipt, configuration, signal) => handEngineReceipt((path, body) => postEngine(endpoint, { agent }, path, body), receipt, configuration, signal),
  };
}
