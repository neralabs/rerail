import type { Agent, ClientRequest } from "node:http";
import { realpath } from "node:fs/promises";
import type { AdapterDelivery, AdapterEvent } from "../../engine/adapter-contract.js";
import {
  checkoutFields, DAEMON_ACCESS_HEADER, ENGINE_ANSWER_WAIT_MS, engineEndpointOf, hookEventDaemon, recordedDaemonStatusForEvent,
  type DaemonMachine, type DaemonState, type EngineEndpoint,
} from "../daemon-control.js";
import { PROBE_TIMEOUT_MS } from "./daemon-waits.js";
import { nodeHttp } from "./http.js";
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

/** The path a hook posts its event to (`ingestEngineEvent`). */
export const EVENTS_PATH = "/events";
/** On a hook's first event, ask for the checkout's start state before sending the body. */
export const HOOK_START_HEADER = "x-rerail-hook-start";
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

/**
 * The code of a request the daemon closed after it admitted it and before it answered: its close cuts an admitted request
 * that has sent no event yet (`cutStalledRequests`), and the hook can be writing the event as the cut arrives. A daemon of
 * the same home cannot listen until that close ends, so the hook says what it says when no daemon listens (`unreachable`).
 */
export const ADMISSION_CUT = "ERR_RERAIL_ADMISSION_CUT";

/** Codes of a connection its far end closed. */
// not checkout-keyed: two fixed error codes.
const CLOSED_BY_DAEMON = new Set(["ECONNRESET", "EPIPE"]);

/** The failure of an admitted request's send, with {@link ADMISSION_CUT} where the daemon closed its connection. */
function admissionCut(error: unknown): unknown {
  if (!(error instanceof Error) || !("code" in error) || typeof error.code !== "string" || !CLOSED_BY_DAEMON.has(error.code)) return error;
  return Object.assign(new Error(error.message, { cause: error }), { code: ADMISSION_CUT });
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
  opened?: ReturnType<typeof postEngine> | undefined;
}

/** Without a body the hook sends just the headers, then finishes this same request with its first event. */
function postEngine(endpoint: EngineEndpoint, { agent, headers }: EngineCall, path: string, body?: string): { sent: ClientRequest; answer: Promise<EngineAnswer> } {
  const answer = Promise.withResolvers<EngineAnswer>();
  const sent = nodeHttp().request(
    {
      socketPath: endpoint.socketPath,
      method: "POST",
      path,
      agent,
      headers: {
        "content-type": "application/json",
        ...(body === undefined ? {} : { "content-length": Buffer.byteLength(body) }),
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
  if (body === undefined) sent.flushHeaders();
  else sent.end(body);
  return { sent, answer: answer.promise };
}

interface HookRequest extends ReturnType<typeof postEngine> {
  agent: Agent;
  endpoint: EngineEndpoint;
}

/** The checkout travels as in a presentation query, including a mapped drive's spelling. */
export async function hookHeader(state: Pick<DaemonState, "pid">, workspace: string, platform: NodeJS.Platform = process.platform): Promise<string> {
  return new URLSearchParams({ pid: String(state.pid), ...checkoutFields(workspace, await realpath(workspace), platform) }).toString();
}

/**
 * Send only the headers until the daemon says to proceed (102) or that Rerail is off (204). After a timeout or a refusal
 * here the hook reads the start state locally, then takes the ordinary health lookup: no event has gone out. Once
 * admitted, only the event's own answer ends the send.
 */
export async function openHookRequest(state: DaemonState, workspace: string, machine?: DaemonMachine): Promise<HookRequest | false | undefined> {
  // A failed proof falls back to a local start read, not another proof for the presentation request.
  if (await recordedDaemonStatusForEvent(state, machine) !== "alive") return undefined;
  const endpoint = engineEndpointOf(state);
  const { Agent: HttpAgent } = nodeHttp();
  const agent = new HttpAgent({ keepAlive: true });
  const headers = {
    [HOOK_START_HEADER]: await hookHeader(state, workspace, machine?.platform), [EVENT_ANSWER_HEADER]: String(EVENT_ANSWER_WITH_UNACCEPTED_NOTE),
  };
  const { sent, answer } = postEngine(endpoint, { agent, headers }, EVENTS_PATH);
  const ready = Promise.withResolvers<number>();
  sent.once("information", info => ready.resolve(info.statusCode));
  const timer = setTimeout(() => ready.resolve(0), PROBE_TIMEOUT_MS);
  const status = await Promise.race([ready.promise, answer.then(result => result.status, () => 0)]);
  clearTimeout(timer);
  if (status === 102) return { sent, answer, agent, endpoint };
  sent.destroy();
  return status === 204 ? false : undefined;
}

/** Finish an empty admission without losing the adapter's answer if the daemon went away. */
export async function finishUnusedRequest({ sent, answer, agent }: HookRequest): Promise<void> {
  if (sent.writableEnded) return;
  const timer = setTimeout(() => sent.destroy(new Error("Hook start check timed out")), PROBE_TIMEOUT_MS);
  try {
    sent.end();
    await answer.catch(() => undefined);
  } finally {
    clearTimeout(timer);
    agent.destroy();
  }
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
  const { sent, answer } = call.opened ?? postEngine(endpoint, call, EVENTS_PATH, body);
  // Once the whole body is handed to the connection, not just the start check's headers.
  if (written !== undefined) sent.once("finish", written);
  if (call.opened !== undefined) sent.end(body);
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

/** Whether the daemon closed `request` before the hook sent its event on it, as its close cuts one that sent none yet. */
function closedUnsent(request: HookRequest | undefined): boolean {
  return request !== undefined && request.sent.destroyed && !request.sent.writableEnded;
}

/**
 * The engine endpoint of the daemon the home records now, when it passes the checks a start check makes
 * ({@link openHookRequest}): a daemon started since mints a new capability. `endpoint` when none does.
 */
async function recordedEndpoint(endpoint: EngineEndpoint): Promise<EngineEndpoint> {
  const state = await hookEventDaemon().catch(() => undefined);
  return state !== undefined && await recordedDaemonStatusForEvent(state) === "alive" ? engineEndpointOf(state) : endpoint;
}

export function engineLink(endpoint: EngineEndpoint, first?: HookRequest): EngineLink & { close(): void } {
  const { Agent: HttpAgent } = nodeHttp();
  const agent = first?.agent ?? new HttpAgent({ keepAlive: true });
  let current = endpoint;
  let admitted = first;
  return {
    close: () => agent.destroy(),
    ingest: async (event, configuration, written) => {
      // An admitted request the daemon closed carries no event: the event goes to the daemon the home records now.
      if (closedUnsent(admitted)) {
        admitted = undefined;
        current = await recordedEndpoint(current);
      }
      if (admitted === undefined || admitted.sent.writableEnded) return await ingestEngineEventAnswer(current, event, configuration, agent, written);
      return await postEngineEvent(current, event, configuration, { agent, opened: admitted }, written).catch((error: unknown) => {
        throw admissionCut(error);
      });
    },
    handReceipt: (receipt, configuration, signal) => handEngineReceipt((path, body) => postEngine(current, { agent }, path, body), receipt, configuration, signal),
  };
}
