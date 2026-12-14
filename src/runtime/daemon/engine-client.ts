import { Agent, request, type ClientRequest } from "node:http";
import type { AdapterDelivery, AdapterEvent } from "../../engine/adapter-contract.js";
import { DAEMON_ACCESS_HEADER, ENGINE_ANSWER_WAIT_MS, type EngineEndpoint } from "../daemon-control.js";
import {
  decodeEngineRefusal,
  decodeRerailEventResult,
  EVENT_ANSWER_HEADER,
  EVENT_ANSWER_WITH_UNACCEPTED_NOTE,
  RERAIL_EVENT_MAX_FRAME_BYTES,
  type RerailEventErrorCode,
  type RerailEventSuccessFrame,
  type SteerReceipt,
  validateAdapterEvent,
  validateSteerReceipt,
} from "./event-protocol-wire.js";

/** The path a hook posts its event to (`ingestEngineEvent`). */
export const EVENTS_PATH = "/events";
/** The path a hook posts the receipt of a steer its answer carried to (`EngineLink.handReceipt`). */
export const RECEIPTS_PATH = "/receipts";

export interface EngineRuntimeConfiguration {
  storageRoot: string;
  modelPath: string;
  /** Absent selects the engine service's own database. */
  databasePath?: string | undefined;
  workspaceRoot?: string | undefined;
}

/** One event as a hook hands it to the engine service, with the configuration of the runtime that takes it. */
export interface EngineRequest {
  event: AdapterEvent;
  configuration: EngineRuntimeConfiguration | undefined;
}

/** One steer receipt handed to the engine service, with the configuration of the runtime that takes it. */
export interface EngineReceiptRequest {
  receipt: SteerReceipt;
  configuration: EngineRuntimeConfiguration | undefined;
}

const CONFIGURATION_KEYS = new Set(["storageRoot", "modelPath", "databasePath", "workspaceRoot"]);
const REQUEST_KEYS = new Set(["event", "configuration"]);
const RECEIPT_REQUEST_KEYS = new Set(["receipt", "configuration"]);

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function assertKeys(value: unknown, what: string, allowed: ReadonlySet<string>): Record<string, unknown> {
  if (!isRecord(value)) throw new Error(`Invalid ${what}`);
  for (const key of Object.keys(value)) {
    if (!allowed.has(key)) throw new Error(`Invalid ${what}: unrecognized key ${key}`);
  }
  return value;
}

function validateConfiguration(value: unknown): EngineRuntimeConfiguration {
  const r = assertKeys(value, "EngineRuntimeConfiguration", CONFIGURATION_KEYS);
  if (typeof r.storageRoot !== "string" || r.storageRoot.length === 0) throw new Error("Invalid configuration.storageRoot");
  if (typeof r.modelPath !== "string" || r.modelPath.length === 0) throw new Error("Invalid configuration.modelPath");
  if (r.databasePath !== undefined && (typeof r.databasePath !== "string" || r.databasePath.length === 0)) throw new Error("Invalid configuration.databasePath");
  if (r.workspaceRoot !== undefined && (typeof r.workspaceRoot !== "string" || r.workspaceRoot.length === 0)) throw new Error("Invalid configuration.workspaceRoot");
  return {
    storageRoot: r.storageRoot,
    modelPath: r.modelPath,
    ...(r.databasePath === undefined ? {} : { databasePath: r.databasePath }),
    ...(r.workspaceRoot === undefined ? {} : { workspaceRoot: r.workspaceRoot }),
  };
}

/** `value`, read from a request's body or an untaken event's file, as a request the engine service takes; throws when it is not one. */
export function parseEngineRequest(value: unknown): EngineRequest {
  const r = assertKeys(value, "EngineRequest", REQUEST_KEYS);
  const event = validateAdapterEvent(r.event);
  const configuration = r.configuration === undefined ? undefined : validateConfiguration(r.configuration);
  return { event, configuration };
}

/** `value`, read from a receipt request's body, as a receipt request the engine service takes; throws when it is not one. */
export function parseReceiptRequest(value: unknown): EngineReceiptRequest {
  const r = assertKeys(value, "ReceiptRequest", RECEIPT_REQUEST_KEYS);
  const receipt = validateSteerReceipt(r.receipt);
  const configuration = r.configuration === undefined ? undefined : validateConfiguration(r.configuration);
  return { receipt, configuration };
}

/** The body that hands `event` to the engine service: over its socket, or left untaken in the home (`untaken-events.ts`). */
export function engineRequestBody(event: AdapterEvent, configuration?: EngineRuntimeConfiguration): string {
  const validated = parseEngineRequest({ event, configuration });
  const body = JSON.stringify(validated.configuration === undefined ? { event: validated.event } : validated);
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
): Promise<RerailEventSuccessFrame> {
  return await postEngineEvent(endpoint, event, configuration, { agent, headers: { [EVENT_ANSWER_HEADER]: String(EVENT_ANSWER_WITH_UNACCEPTED_NOTE) } }, written);
}

async function postEngineEvent(
  endpoint: EngineEndpoint,
  event: AdapterEvent,
  configuration: EngineRuntimeConfiguration | undefined,
  call: EngineCall,
  written?: () => void,
): Promise<RerailEventSuccessFrame> {
  const body = engineRequestBody(event, configuration);
  const { sent, answer } = postEngine(endpoint, call, EVENTS_PATH, body);
  // Once the whole body is handed to the connection.
  if (written !== undefined) sent.once("finish", written);
  sent.setTimeout(answerWaitMs(endpoint), () => sent.destroy(new Error("Kernel request timed out")));
  const { status, text } = await answer;
  if (status !== 200) throw failedAnswer(status, text);
  const result = decodeRerailEventResult(text);
  if (result.eventId !== event.eventId) throw new Error("Kernel response event identity mismatch");
  return result;
}

/**
 * The daemon refused the event with a code of the event protocol, so the stream's frame says it as a runtime in the
 * stream's own process would have thrown it (`eventErrorCode`): an event of a session the daemon does not hold is
 * `inactive-session`, with the runtime's own message.
 */
class EngineRefusalError extends Error {
  override readonly name = "EngineRefusalError";
  readonly code: RerailEventErrorCode;

  constructor(message: string, code: RerailEventErrorCode) {
    super(message);
    this.code = code;
  }
}

/**
 * What an event's request throws for the daemon's answer `status` with `text`: the daemon's refusal by its code when the
 * answer carries one (`decodeEngineRefusal`), else the status and the text, as from a daemon older than the code.
 */
function failedAnswer(status: number, text: string): Error {
  const refusal = decodeEngineRefusal(text);
  return refusal === undefined ? new Error(`Kernel request failed (${status}): ${text}`) : new EngineRefusalError(refusal.message, refusal.code);
}

/** What the engine socket answered a request: its status and its text. */
interface EngineAnswer {
  status: number;
  text: string;
}

/**
 * How a request reaches the engine socket: over a connection of `agent`'s, or of its own (`false`) that closes after the
 * answer, with `headers` beside its capability.
 */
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

/** A post to the engine socket on a link's connection (`postEngine`). */
type EnginePost = (path: string, body: string) => ReturnType<typeof postEngine>;

/**
 * Hands `receipt` to the engine service; true once it took it, recorded or kept until the write lock is given back.
 * False when it did not, so the caller records it itself: a daemon from before receipts were handed over answers it not
 * found, one that is gone refuses or drops the connection, and one whose record failed says why. `signal`, the caller's
 * end of the wait, drops the request: a daemon that reads it later still takes it.
 */
async function handEngineReceipt(
  post: EnginePost,
  receipt: SteerReceipt,
  configuration: EngineRuntimeConfiguration | undefined,
  signal?: AbortSignal,
): Promise<boolean> {
  const validated = parseReceiptRequest({ receipt, configuration });
  const { sent, answer } = post(RECEIPTS_PATH, JSON.stringify(validated.configuration === undefined ? { receipt: validated.receipt } : validated));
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
 * connect of its own (on Windows a connect to a pipe whose instances are all taken waits up to 30 s in Node). The
 * daemon closes a connection left idle for 5 s (Node's keep-alive), so only a receipt handed later than that connects
 * again. A connection kept open between requests never keeps the hook's process alive.
 */
export interface EngineLink {
  /** The daemon's whole answer to `event`, its facts included (`ingestEngineEventAnswer`); `written` once it is sent. */
  ingest(event: AdapterEvent, configuration?: EngineRuntimeConfiguration, written?: () => void): Promise<RerailEventSuccessFrame>;
  /**
   * Hands `receipt` to the service that answered the events (`handEngineReceipt`); false when it did not take it.
   * `signal` ends the wait for its answer.
   */
  handReceipt(receipt: SteerReceipt, configuration?: EngineRuntimeConfiguration, signal?: AbortSignal): Promise<boolean>;
}

export function engineLink(endpoint: EngineEndpoint): EngineLink {
  const agent = new Agent({ keepAlive: true });
  return {
    ingest: (event, configuration, written) => ingestEngineEventAnswer(endpoint, event, configuration, agent, written),
    handReceipt: (receipt, configuration, signal) => handEngineReceipt((path, body) => postEngine(endpoint, { agent }, path, body), receipt, configuration, signal),
  };
}
