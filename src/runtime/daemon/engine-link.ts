import type { Agent, ClientRequest } from "node:http";
import { createRequire } from "node:module";
import type { AdapterDelivery, AdapterEvent } from "../../engine/adapter-contract.js";
import { DAEMON_ACCESS_HEADER, ENGINE_ANSWER_WAIT_MS, type EngineEndpoint } from "../daemon-control.js";
import {
  decodeEngineRefusal,
  decodeRerailEventResult,
  EngineRequestSchema,
  EVENT_ANSWER_HEADER,
  EVENT_ANSWER_WITH_UNACCEPTED_NOTE,
  ReceiptRequestSchema,
  RERAIL_EVENT_MAX_FRAME_BYTES,
  type EngineRuntimeConfiguration,
  type RerailEventErrorCode,
  type RerailEventSuccessFrame,
  type SteerReceipt,
} from "../event-protocol.js";

export type { EngineRuntimeConfiguration };

const require = createRequire(import.meta.url);
let httpModule: typeof import("node:http") | undefined;
function nodeHttp(): typeof import("node:http") {
  return (httpModule ??= require("node:http") as typeof import("node:http"));
}

/** The path a hook posts its event to (`ingestEngineEvent`). */
export const EVENTS_PATH = "/events";
/** The path a hook posts the receipt of a steer its answer carried to (`EngineLink.handReceipt`). */
export const RECEIPTS_PATH = "/receipts";

/** The body that hands `event` to the engine service: over its socket, or left untaken in the home (`untaken-events.ts`). */
export function engineRequestBody(event: AdapterEvent, configuration?: EngineRuntimeConfiguration): string {
  const body = JSON.stringify(EngineRequestSchema.parse({ event, configuration }));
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
  readonly code: RerailEventErrorCode;

  constructor(message: string, code: RerailEventErrorCode) {
    super(message);
    this.code = code;
  }
}

/** Reads a refusal's code and message when the daemon sends them, or reports the status and text. */
function failedAnswer(status: number, text: string): Error {
  const refusal = decodeEngineRefusal(text);
  return refusal === undefined ? new Error(`Kernel request failed (${status}): ${text}`) : new EngineRefusalError(refusal.message, refusal.code);
}

/** The HTTP status and body the engine socket answered with. */
interface EngineAnswer {
  status: number;
  text: string;
}

/** Use the agent's connection or a one-use connection (`false`). Send any extra headers beside the capability. */
interface EngineCall {
  agent: Agent | false;
  headers?: Record<string, string>;
}

/** Posts `body` to `path` on the engine socket at `endpoint`, with its capability, as `call` says. The request is the caller's to bound. */
function postEngine(endpoint: EngineEndpoint, { agent, headers }: EngineCall, path: string, body: string): { sent: ClientRequest; answer: Promise<EngineAnswer> } {
  const answer = Promise.withResolvers<EngineAnswer>();
  const sent = nodeHttp().request(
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

/** A post to the engine socket on the link's connection. */
type EnginePost = (path: string, body: string) => ReturnType<typeof postEngine>;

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

/**
 * Hands `receipt` to the engine service; true once it took it, recorded or kept until the write lock is given back.
 * False when the daemon is too old for receipts, the connection drops, or the write fails. The caller then records it
 * itself. `signal` drops the request when the caller stops waiting; a daemon that already read it still takes it.
 */
async function handEngineReceipt(
  post: EnginePost,
  receipt: SteerReceipt,
  configuration: EngineRuntimeConfiguration | undefined,
  signal?: AbortSignal,
): Promise<boolean> {
  const { sent, answer } = post(RECEIPTS_PATH, JSON.stringify(ReceiptRequestSchema.parse({ receipt, configuration })));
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
 * connect of its own. On Windows, a connect waits up to 30 s when all pipe instances are taken. The daemon closes an
 * idle connection after 5 s, so a later receipt then reconnects. The open connection does not keep the hook alive.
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
  const { Agent: HttpAgent } = nodeHttp();
  const agent = new HttpAgent({ keepAlive: true });
  return {
    ingest: (event, configuration, written) => ingestEngineEventAnswer(endpoint, event, configuration, agent, written),
    handReceipt: (receipt, configuration, signal) => handEngineReceipt((path, body) => postEngine(endpoint, { agent }, path, body), receipt, configuration, signal),
  };
}
