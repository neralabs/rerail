import { AsyncLocalStorage } from "node:async_hooks";
import { createHash, timingSafeEqual } from "node:crypto";
import { readFile, realpath, rm } from "node:fs/promises";
import type { IncomingMessage } from "node:http";
import { connect } from "node:net";
import { isAbsolute, join, resolve } from "node:path";
import type { ExperimentalFeature } from "../../engine/experimental-features.js";
import type { ModelStatus } from "../../engine/native/model-status.js";
import { PACKAGE_ROOT } from "../../engine/package-root.js";
import { processState, type ProcessSignal } from "../../engine/process/process-state.js";
import { untakenFor } from "../../engine/storage/hook-records/untaken-check.js";
import {
  DAEMON_ACCESS_TOKEN_FILE,
  DAEMON_BROWSER_KEYS_FILE,
  DAEMON_LOG_FILE,
  DAEMON_STATE_FILE,
  defaultRerailHome,
} from "../../engine/storage/rerail-home.js";
import { HOOK_DAEMON_WAIT_MS, PROBE_TIMEOUT_MS } from "./daemon-waits.js";
import { isNamedPipe, listPipes, pipeListed, pipeNameOf } from "./engine-pipe.js";
import { engineCapabilityProof, type EngineProofAnswer, type EngineProofOptions } from "./engine-proof.js";
import { NetHttpPool, netHttpRequest } from "./net-http.js";
import type { DaemonMachine } from "./daemon-lifecycle.js";

/** Captures the initial global fetch so test stubs on globalThis.fetch take the fetch fallback path. */
const NATIVE_FETCH = globalThis.fetch;

interface ScopedHookContext {
  readonly pool: NetHttpPool;
  readonly states: Map<string, DaemonState>;
  readonly untaken: Map<string, DaemonState | undefined>;
  readonly authenticated: Set<string>;
}

/** Per-hook-invocation keep-alive HTTP socket pool and daemon.json / untaken cache via {@link withDaemonHttpAgent}. */
const scopedHookContext = new AsyncLocalStorage<ScopedHookContext>();

/**
 * Runs `work` with one keep-alive `node:net` HTTP pool shared across plain HTTP daemon reads
 * (`/api/presentation`, `/healthz`) and a per-invocation cache for `daemon.json` and untaken-event checks,
 * destroying idle sockets before returning so tests closing local servers never wait on keep-alive timers.
 */
export async function withDaemonHttpAgent<T>(work: () => Promise<T>): Promise<T> {
  if (scopedHookContext.getStore() !== undefined) return await work();
  const pool = new NetHttpPool(2);
  const context: ScopedHookContext = { pool, states: new Map(), untaken: new Map(), authenticated: new Set() };
  try {
    return await scopedHookContext.run(context, work);
  } finally {
    pool.destroy();
  }
}

function clearScopedDaemonCache(): void {
  const context = scopedHookContext.getStore();
  if (context === undefined) return;
  context.states.clear();
  context.untaken.clear();
  context.authenticated.clear();
}

function authenticatedDaemonKey(state: Pick<DaemonState, "pid" | "url" | "accessToken">): string | undefined {
  return state.accessToken === undefined ? undefined : `${state.pid}\0${state.url}\0${state.accessToken}`;
}

/**
 * Records that `state`'s daemon just answered an authenticated request carrying its capability token inside this hook
 * invocation, so subsequent endpoint resolution in the same hook skips a redundant `/healthz` round-trip.
 */
export function noteAuthenticatedDaemon(state: Pick<DaemonState, "pid" | "url" | "accessToken">): void {
  const key = authenticatedDaemonKey(state);
  if (key !== undefined) scopedHookContext.getStore()?.authenticated.add(key);
}

export { DAEMON_ACCESS_TOKEN_FILE, DAEMON_BROWSER_KEYS_FILE, DAEMON_LOG_FILE, DAEMON_STATE_FILE };

/** What `rerail status` and the launcher need to find a running daemon. */
export interface DaemonState {
  pid: number;
  host: string;
  port: number;
  url: string;
  version: string;
  /** The Rerail database: rules and every repository's history. */
  databasePath: string;
  /** Local IPC endpoint used by host adapters: a Unix socket or Windows named pipe. */
  kernelSocketPath: string;
  /**
   * `bundled` serves the packaged page from `dist/ui`; `dev` is a daemon started with `--dev`
   * (or `RERAIL_DEV=1`), serving the committed `ui/` source, or one embedded without any page.
   */
  ui: "bundled" | "dev";
  startedAt: number;
  /**
   * The package the daemon was launched from; `rerail setup`, and `rerail install --refresh`, which every update ends
   * with, restart a daemon whose root is no longer `current`.
   */
  packageRoot: string;
  workspaceRoot?: string;
  /** Same-user capability for normal native sessions; never exposed by health/API responses. */
  nativeToken?: string;
  /**
   * The capability every request must carry, minted on every start, so one a process captured stops working once the
   * daemon that minted it stops; a loopback daemon also writes it to the home's access-token file. Absent only in a
   * state file an older daemon wrote. Never exposed by health/API responses.
   */
  accessToken?: string;
  /**
   * The port this daemon's start tried first, where dashboard links and open tabs point, when another process held it
   * and the daemon listens on `port` instead.
   */
  portTaken?: number;
  /**
   * The SHA-256 fingerprint (`AA:BB:...`) of the certificate a daemon started with `--tls-cert` presents;
   * present exactly when `url` is `https:`. Rerail's clients pin this exact certificate.
   */
  tlsFingerprint256?: string;
  /**
   * Why a daemon started with a TLS key serves this computer alone over plain http on loopback.
   */
  remoteRefused?: string;
  /**
   * The id of the home's untaken folder (`untakenFolderId`) the daemon watches.
   */
  untakenFolder?: string;
  /**
   * True where the daemon's `GET /api/presentation` takes `spelling`, the folder as a Windows host spelt it.
   */
  readsSpelling?: boolean;
}

/** Header a Rerail process and the dashboard page send the daemon's {@link DaemonState.accessToken} in. */
export const DAEMON_ACCESS_HEADER = "x-rerail-access";
/** Query parameter carrying a one-time dashboard access code. */
export const DAEMON_ACCESS_PARAM = "rerail-access";
/** Header a dashboard page sends its link's one-time code in, to {@link DAEMON_ACCESS_EXCHANGE_PATH}. */
export const DAEMON_ACCESS_CODE_HEADER = "x-rerail-access-code";
/** `POST` with the capability: the daemon answers `{ code }`, a one-time code for a dashboard link. */
export const DAEMON_ACCESS_CODE_PATH = "/access/code";
/** `POST` with a one-time code in {@link DAEMON_ACCESS_CODE_HEADER}: exchanges for `{ accessToken }`. */
export const DAEMON_ACCESS_EXCHANGE_PATH = "/access/token";
/** `POST` from the dashboard origin: returns `{ challenge }` for remembered-browser resume. */
export const DAEMON_ACCESS_CHALLENGE_PATH = "/access/challenge";
/** `POST` with `{ key, challenge, signature }`: returns `{ accessToken }` for a remembered browser. */
export const DAEMON_ACCESS_RESUME_PATH = "/access/resume";
/** How long a dashboard link's one-time code can be exchanged for the capability. */
export const DASHBOARD_CODE_TTL_MS = 5 * 60_000;

/** The headers that admit a request to the daemon `state` records: its access capability, when it has one. */
export function daemonAccessHeaders(state: Pick<DaemonState, "accessToken">): Record<string, string> {
  return state.accessToken === undefined ? {} : { [DAEMON_ACCESS_HEADER]: state.accessToken };
}

/** Whether `presented` is `token`, in time independent of where they differ. */
export function sameSecret(presented: string | undefined, token: string): boolean {
  if (presented === undefined) return false;
  const digest = (text: string) => createHash("sha256").update(text).digest();
  return timingSafeEqual(digest(presented), digest(token));
}

/** Where a hook sends events: the daemon's engine socket and the capability that socket requires. */
export interface EngineEndpoint {
  socketPath: string;
  accessToken?: string;
  /** How long, in ms, the engine took to answer a proof asked before the event on a named Windows pipe. */
  proofTookMs?: number;
}

export function engineEndpointOf(state: Pick<DaemonState, "kernelSocketPath" | "accessToken">): EngineEndpoint {
  return state.accessToken === undefined ? { socketPath: state.kernelSocketPath } : { socketPath: state.kernelSocketPath, accessToken: state.accessToken };
}

/** How long a hook waits for the engine to answer. */
export const ENGINE_ANSWER_WAIT_MS = 30_000;

/** A `fetch`-shaped transport to a daemon (`daemonFetch`). */
export type DaemonFetch = (endpoint: URL, init: RequestInit) => Promise<Response>;

/** Options for {@link daemonGetText}. */
export interface DaemonGetOptions {
  readonly fetchImpl?: DaemonFetch | undefined;
  readonly timeoutMs?: number | undefined;
  readonly signal?: AbortSignal | undefined;
  readonly maxBytes?: number | undefined;
}

/** Plain HTTP/HTTPS GET answer without allocating a Web Fetch `Response` (which loads `undici`). */
export interface DaemonGetResult {
  readonly status: number;
  readonly ok: boolean;
  readonly text: string;
}

export type NativeStatus = { ok: true; kernelVersion: string } | { ok: false; error: string };

export interface DaemonHealth extends Pick<DaemonState, "version" | "pid" | "ui"> {
  status: "ok";
  uptimeMs: number;
  database: { path: string; exists: boolean };
  native: NativeStatus;
  model: ModelStatus;
  healthy: boolean;
  workspaceRoot: string;
  installedAt: number | null;
  experiments: ExperimentalFeature[];
  update: { latest: string; checkedAt: number } | null;
  updateChannel: string | null;
}

export interface RunningDaemon {
  state: DaemonState;
  health: DaemonHealth;
}

export interface OlderDaemon {
  status: "older";
  state: DaemonState;
}

export type FoundRunning = Extract<DaemonLookup, { status: "running" | "older" }>;

export type DaemonLookup =
  | ({ status: "running" } & RunningDaemon)
  | OlderDaemon
  | { status: "unresponsive"; state: DaemonState }
  | { status: "refused"; state: DaemonState }
  | { status: "absent"; notDaemon?: number };

export type DaemonProbe = { status: "ok"; health: DaemonHealth } | { status: "refused" } | { status: "unreachable" };

/** Why `start` will not use, or replace, a recorded daemon that is alive: what to tell the person. */
function liveDaemonProblem(lookup: Extract<DaemonLookup, { status: "unresponsive" | "refused" }>): string {
  return lookup.status === "refused"
    ? `Rerail daemon pid ${lookup.state.pid} at ${lookup.state.url} refused the access capability in daemon.json (401); run rerail daemon stop, then rerail daemon start.`
    : `Rerail daemon pid ${lookup.state.pid} is alive but not answering at ${lookup.state.url}; run rerail daemon stop, then rerail daemon start.`;
}

/** `start` found a recorded daemon alive that it will neither use nor replace; `lookup` says which way it failed. */
export class LiveDaemonError extends Error {
  override readonly name = "LiveDaemonError";
  readonly lookup: Extract<DaemonLookup, { status: "unresponsive" | "refused" }>;

  constructor(lookup: Extract<DaemonLookup, { status: "unresponsive" | "refused" }>) {
    super(liveDaemonProblem(lookup));
    this.lookup = lookup;
  }
}

export type HookDaemon = { status: "running"; endpoint: EngineEndpoint } | Exclude<DaemonLookup, FoundRunning>;

export type RecordedDaemon = "alive" | "gone" | "silent";

export type ProofVerdict = RecordedDaemon | "no-proof";

export type ProofWait = { timeoutMs: number; provedSince?: number | undefined } & Pick<EngineProofOptions, "waitForInstance">;

/** Slim machine subset needed to read daemon.json, check liveness, and prove engine capability. */
export interface DaemonReadMachine {
  platform: NodeJS.Platform;
  env: NodeJS.ProcessEnv;
  kill: ProcessSignal;
  pipes: () => readonly string[];
  capabilityProof: (socketPath: string, accessToken: string, timeoutMs: number, options?: EngineProofOptions) => Promise<EngineProofAnswer>;
}

export const DEFAULT_READ_MACHINE: DaemonReadMachine = {
  platform: process.platform,
  env: process.env,
  kill: (pid, signal) => process.kill(pid, signal),
  pipes: listPipes,
  capabilityProof: engineCapabilityProof,
};

const PROOF_VERDICT: Readonly<Record<EngineProofAnswer, ProofVerdict>> = {
  proved: "alive",
  "no-proof": "no-proof",
  refused: "gone",
  silent: "silent",
};

/**
 * Capability proofs this process already received, per machine (or shared across default read/lifecycle
 * machines when no custom test machine is passed).
 */
const provedByMachine = new WeakMap<object, Map<string, number>>();
const defaultProofs = new Map<string, number>();

export function proofKey(socketPath: string, accessToken: string): string {
  return `${socketPath.toLowerCase()}\n${accessToken}`;
}

export function proofMapFor(machine: object | undefined): Map<string, number> {
  if (machine === undefined || machine === DEFAULT_READ_MACHINE) return defaultProofs;
  let proofs = provedByMachine.get(machine);
  if (proofs === undefined) {
    proofs = new Map();
    provedByMachine.set(machine, proofs);
  }
  return proofs;
}

export function noteProofFor(machine: object | undefined, socketPath: string, accessToken: string): void {
  proofMapFor(machine).set(proofKey(socketPath, accessToken), Date.now());
}

/** Whether `pid` is a live process of any user: a process another user runs still holds its pid (`EPERM`). */
export function processAlive(pid: number, kill?: ProcessSignal): boolean {
  return processState(pid, kill) !== "gone";
}

const MAX_MACOS_UNIX_SOCKET_PATH_BYTES = 103;
const MAX_UNIX_SOCKET_PATH_BYTES: Partial<Record<NodeJS.Platform, number>> = { darwin: MAX_MACOS_UNIX_SOCKET_PATH_BYTES };

const isString = (value: unknown): boolean => typeof value === "string";
const isOptionalString = (value: unknown): boolean => value === undefined || typeof value === "string";
const isPositiveFinite = (value: unknown): value is number => typeof value === "number" && Number.isFinite(value) && value > 0;

const DAEMON_STATE_FIELDS: Readonly<Record<string, (value: unknown) => boolean>> = {
  pid: value => isPositiveFinite(value) && Number.isInteger(value),
  url: isString,
  host: isString,
  port: Number.isInteger,
  version: isString,
  ui: value => value === "bundled" || value === "dev",
  nativeToken: isOptionalString,
  accessToken: isOptionalString,
  portTaken: value => value === undefined || Number.isInteger(value),
  tlsFingerprint256: isOptionalString,
  remoteRefused: isOptionalString,
  startedAt: isPositiveFinite,
  packageRoot: isString,
  workspaceRoot: isOptionalString,
};

function hasDaemonStateFields(value: unknown): value is Record<string, unknown> {
  if (typeof value !== "object" || value === null) return false;
  const record = value as Record<string, unknown>;
  return Object.entries(DAEMON_STATE_FIELDS).every(([field, check]) => check(record[field]));
}

function isSinglePipePath(path: string): boolean {
  const name = isNamedPipe(path) ? pipeNameOf(path) : "";
  return name.length > 0 && !name.includes("\\");
}

export function isUsableEngineSocketPath(
  value: unknown,
  platform: NodeJS.Platform = process.platform,
): value is string {
  if (typeof value !== "string" || value.length <= 1 || value.includes("\0")) return false;
  if (platform === "win32") return isSinglePipePath(value);
  return isAbsolute(value) && Buffer.byteLength(value) <= (MAX_UNIX_SOCKET_PATH_BYTES[platform] ?? Number.POSITIVE_INFINITY);
}

function isDaemonState(value: unknown, platform: NodeJS.Platform): value is DaemonState {
  return hasDaemonStateFields(value) && isUsableEngineSocketPath(value.kernelSocketPath, platform);
}

export async function readDaemonState(stateFile: string, platform: NodeJS.Platform = process.platform): Promise<DaemonState | undefined> {
  const context = scopedHookContext.getStore();
  const cacheKey = `${platform}\0${stateFile}`;
  if (context !== undefined && context.states.has(cacheKey)) return context.states.get(cacheKey);
  let text: string;
  try {
    text = await readFile(stateFile, "utf8");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
    throw error;
  }
  try {
    const value: unknown = JSON.parse(text);
    if (!isDaemonState(value, platform)) return undefined;
    context?.states.set(cacheKey, value);
    return value;
  } catch {
    return undefined;
  }
}

/** Reads a Web Fetch `Response` body up to `maxBytes`, matching `readAnswer`'s size bound. */
async function readFetchText(response: Response, maxBytes: number | undefined): Promise<string> {
  if (maxBytes === undefined) return await response.text();
  if (response.body === null) throw new Error("Rerail read unavailable");
  const reader = response.body.getReader();
  const chunks: Uint8Array[] = [];
  let size = 0;
  try {
    for (;;) {
      const chunk = await reader.read();
      if (chunk.done) break;
      size += chunk.value.byteLength;
      if (size > maxBytes) throw new Error("Rerail response exceeds read budget");
      chunks.push(chunk.value);
    }
  } finally {
    await reader.cancel();
    reader.releaseLock();
  }
  return Buffer.concat(chunks, size).toString("utf8");
}

/**
 * GET `path` from the daemon `state` records using `node:net` directly so one-shot hooks avoid
 * `undici`, `node:http`, `node:https`, and `node:tls` cold loads on loopback HTTP. Uses the scoped keep-alive
 * agent when inside {@link withDaemonHttpAgent}, and lazily loads pinned HTTPS support for `https:`.
 */
export async function daemonGetText(
  state: Pick<DaemonState, "url" | "accessToken" | "tlsFingerprint256">,
  path: string | URL,
  { fetchImpl, timeoutMs, signal, maxBytes }: DaemonGetOptions = {},
): Promise<DaemonGetResult> {
  const url = path instanceof URL ? path : new URL(path, state.url);
  const headers = daemonAccessHeaders(state);
  const requestSignal = signal ?? (timeoutMs === undefined ? undefined : AbortSignal.timeout(timeoutMs));
  const isHttps = url.protocol === "https:";
  if (fetchImpl !== undefined || (!isHttps && globalThis.fetch !== NATIVE_FETCH)) {
    const response = await (fetchImpl ?? globalThis.fetch)(url, {
      headers,
      redirect: "error",
      ...(requestSignal === undefined ? {} : { signal: requestSignal }),
    });
    const text = response.ok ? await readFetchText(response, maxBytes) : "";
    return { status: response.status, ok: response.ok, text };
  }
  if (isHttps && state.tlsFingerprint256 === undefined) {
    throw new Error("daemon.json names an https Rerail daemon without the certificate fingerprint to pin");
  }
  if (!isHttps) {
    const host = url.hostname.replace(/^\[|\]$/gu, "");
    const port = url.port === "" ? 80 : Number(url.port);
    const pool = scopedHookContext.getStore()?.pool;
    const response = await netHttpRequest({
      target: { host, port },
      method: "GET",
      path: `${url.pathname}${url.search}`,
      hostHeader: url.host,
      headers,
      ...(pool === undefined ? {} : { pool, poolKey: `${host}:${port}`, retryStaleSocket: true }),
      rejectRedirects: true,
      skipBodyIfNotOk: true,
      ...(maxBytes === undefined ? {} : { maxBytes }),
      ...(requestSignal === undefined ? {} : { signal: requestSignal }),
    });
    const ok = response.status >= 200 && response.status < 300;
    return { status: response.status, ok, text: ok ? response.body.toString("utf8") : "" };
  }
  const { promise, resolve: finish, reject } = Promise.withResolvers<DaemonGetResult>();
  const onResponse = (response: IncomingMessage): void => {
    const status = response.statusCode ?? 502;
    if (status >= 300 && status < 400) {
      response.resume();
      reject(new Error("Rerail daemon redirected"));
      return;
    }
    const ok = status >= 200 && status < 300;
    if (!ok) {
      response.resume();
      finish({ status, ok: false, text: "" });
      return;
    }
    const chunks: Buffer[] = [];
    let size = 0;
    let settled = false;
    response.on("data", (chunk: Buffer) => {
      if (settled) return;
      size += chunk.byteLength;
      if (maxBytes !== undefined && size > maxBytes) {
        settled = true;
        response.destroy();
        reject(new Error("Rerail response exceeds read budget"));
        return;
      }
      chunks.push(chunk);
    });
    response.once("error", error => {
      if (!settled) {
        settled = true;
        reject(error);
      }
    });
    response.once("end", () => {
      if (settled) return;
      settled = true;
      if (!response.complete) {
        reject(new Error("Rerail daemon closed the response early"));
        return;
      }
      finish({ status, ok: true, text: Buffer.concat(chunks, size).toString("utf8") });
    });
  };
  const { httpsGetText } = await import("./daemon-https.js");
  httpsGetText(url, state.tlsFingerprint256!, headers, requestSignal, onResponse, reject);
  return await promise;
}

/**
 * How a Rerail process reaches the daemon `state` records: plain `fetch` for an `http:` daemon; for an `https:` one, a
 * client that pins the certificate fingerprint the daemon recorded, loaded lazily so plain HTTP callers never import TLS.
 */
export function daemonFetch(state: Pick<DaemonState, "url" | "tlsFingerprint256">): DaemonFetch {
  if (new URL(state.url).protocol !== "https:") return fetch;
  const fingerprint = state.tlsFingerprint256;
  if (fingerprint === undefined) {
    return async () => {
      throw new Error("daemon.json names an https Rerail daemon without the certificate fingerprint to pin");
    };
  }
  let pinned: Promise<DaemonFetch> | undefined;
  return async (endpoint, init) => {
    const fn = await (pinned ??= import("./daemon-https.js").then(m => m.pinnedFetchFor(fingerprint)));
    return await fn(endpoint, init);
  };
}

/** How {@link probeDaemon} asks the daemon. */
export interface DaemonProbeOptions {
  readonly fetchImpl?: DaemonFetch | undefined;
  readonly timeoutMs?: number;
  readonly signal?: AbortSignal | undefined;
}

/** What the daemon `state` records answers on `/healthz`, with the capability it records. */
export async function probeDaemon(
  state: Pick<DaemonState, "url" | "accessToken" | "tlsFingerprint256">,
  { fetchImpl, timeoutMs = PROBE_TIMEOUT_MS, signal }: DaemonProbeOptions = {},
): Promise<DaemonProbe> {
  try {
    const response = await daemonGetText(state, "/healthz", { fetchImpl, timeoutMs, signal });
    if (response.status === 401) return { status: "refused" };
    if (!response.ok) return { status: "unreachable" };
    const body = JSON.parse(response.text) as DaemonHealth;
    return body.status === "ok" ? { status: "ok", health: body } : { status: "unreachable" };
  } catch {
    return { status: "unreachable" };
  }
}

const SEMVER_PART = "(?:0|[1-9]\\d*)";
const PRERELEASE_ID = "(?:0|[1-9]\\d*|\\d*[A-Za-z-][0-9A-Za-z-]*)";
const SEMVER_RE = new RegExp(
  `^[=v\\s]*(${SEMVER_PART})\\.(${SEMVER_PART})\\.(${SEMVER_PART})(?:-((?:${PRERELEASE_ID})(?:\\.(?:${PRERELEASE_ID}))*))?(?:\\+[0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*)?\\s*$`,
  "u",
);

/** Whether `version` is a valid SemVer earlier than 0.1.5 (the first release whose engine gives the capability proof). */
export function predatesProof(version: string): boolean {
  const match = SEMVER_RE.exec(version);
  if (match === null) return false;
  const major = Number(match[1]);
  const minor = Number(match[2]);
  const patch = Number(match[3]);
  if (major !== 0) return false;
  if (minor !== 1) return minor < 1;
  if (patch !== 5) return patch < 5;
  return match[4] !== undefined;
}

export function enginePipeExists(state: DaemonState, machine: Pick<DaemonReadMachine, "pipes">): boolean {
  return pipeListed(state.kernelSocketPath, () => machine.pipes());
}

function noProofVerdict(state: DaemonState, signalable: boolean): ProofVerdict {
  return signalable && predatesProof(state.version) ? PROOF_VERDICT["no-proof"] : "gone";
}

async function engineVerdict(
  state: DaemonState,
  signalable: boolean,
  machine: DaemonReadMachine,
  wait: ProofWait,
  proofOwner?: object,
): Promise<ProofVerdict> {
  if (state.accessToken === undefined) return signalable ? "alive" : "gone";
  if (wait.provedSince !== undefined) {
    const at = proofMapFor(proofOwner).get(proofKey(state.kernelSocketPath, state.accessToken));
    if (at !== undefined && at >= wait.provedSince) return "alive";
  }
  const answer = await machine.capabilityProof(state.kernelSocketPath, state.accessToken, wait.timeoutMs, wait);
  if (answer === "proved") noteProofFor(proofOwner, state.kernelSocketPath, state.accessToken);
  return answer === "no-proof" ? noProofVerdict(state, signalable) : PROOF_VERDICT[answer];
}

async function windowsRecordedDaemon(
  state: DaemonState,
  signalable: boolean,
  machine: DaemonReadMachine,
  wait: ProofWait,
  proofOwner?: object,
): Promise<ProofVerdict> {
  if (!enginePipeExists(state, machine)) return "gone";
  return await engineVerdict(state, signalable, machine, wait, proofOwner);
}

/**
 * Whether the daemon `state` records may still run as this user's, before sending the capability to its URL.
 */
export async function proofVerdict(
  state: DaemonState,
  machine: DaemonReadMachine,
  wait: ProofWait,
  proofOwner?: object,
): Promise<ProofVerdict> {
  const daemon = processState(state.pid, machine.kill);
  if (daemon === "gone") return "gone";
  if (machine.platform === "win32") return await windowsRecordedDaemon(state, daemon === "running", machine, wait, proofOwner);
  return daemon === "running" ? "alive" : await engineVerdict(state, false, machine, wait, proofOwner);
}

async function recordedDaemon(
  state: DaemonState,
  machine: DaemonReadMachine,
  wait: ProofWait,
  proofOwner?: object,
): Promise<RecordedDaemon> {
  const recorded = await proofVerdict(state, machine, wait, proofOwner);
  return recorded === "no-proof" ? "gone" : recorded;
}

export async function recordedDaemonStatus(
  state: DaemonState,
  machine?: DaemonReadMachine,
  timeoutMs: number = PROBE_TIMEOUT_MS,
): Promise<RecordedDaemon> {
  return await recordedDaemon(state, machine ?? DEFAULT_READ_MACHINE, { timeoutMs }, machine);
}

export async function recordedDaemonStatusForEvent(state: DaemonState, machine?: DaemonReadMachine): Promise<RecordedDaemon> {
  return await recordedDaemon(state, machine ?? DEFAULT_READ_MACHINE, { timeoutMs: PROBE_TIMEOUT_MS, waitForInstance: true }, machine);
}

export async function recordedDaemonAlive(state: DaemonState, machine?: DaemonReadMachine): Promise<boolean> {
  return await recordedDaemonStatus(state, machine) === "alive";
}

export function foundRunning(lookup: DaemonLookup): lookup is FoundRunning {
  return lookup.status === "running" || lookup.status === "older";
}

/** Whether a healthy daemon was launched from the package the caller is executing. */
export async function daemonUsesPackageRoot(daemon: Pick<DaemonState, "packageRoot">, packageRoot: string): Promise<boolean> {
  if (daemon.packageRoot === packageRoot) return true;
  const canonical = async (path: string): Promise<string> => await realpath(path).catch(() => resolve(path));
  const [runningRoot, expectedRoot] = await Promise.all([canonical(daemon.packageRoot), canonical(packageRoot)]);
  return runningRoot === expectedRoot;
}

export async function daemonServesPackage(found: FoundRunning, packageRoot: string): Promise<boolean> {
  return found.status === "running" && await daemonUsesPackageRoot(found.state, packageRoot);
}

export function autostartOff(env: NodeJS.ProcessEnv = process.env): boolean {
  return env.RERAIL_AUTOSTART === "0" || env.RERAIL_AUTOSTART === "false";
}

export class AutostartOffError extends Error {
  override readonly name = "AutostartOffError";
}

export class OtherDaemonKeptError extends Error {
  override readonly name = "OtherDaemonKeptError";
}

export const NOT_HOME_DAEMON_NOTE = "The process daemon.json named is not a Rerail daemon of this home, so Rerail ended nothing and removed that record.";

export function daemonNotRunningMessage(env: NodeJS.ProcessEnv = process.env): string {
  return autostartOff(env)
    ? `The Rerail daemon is not running, and RERAIL_AUTOSTART=${env.RERAIL_AUTOSTART} keeps hooks from starting it, so nothing is recorded until it runs. Start it with rerail daemon start.`
    : "The Rerail daemon is not running. Start it with rerail daemon start.";
}

export function otherDaemonKeptMessage(env: NodeJS.ProcessEnv = process.env): string {
  return `The running Rerail daemon is from another Rerail package or an earlier release, and RERAIL_AUTOSTART=${env.RERAIL_AUTOSTART} keeps hooks from replacing it, so nothing is recorded until a daemon from the active package runs. Run rerail daemon stop, then rerail daemon start.`;
}

export function autostartOffLine(error: unknown): string | undefined {
  if (error instanceof AutostartOffError) return daemonNotRunningMessage();
  return error instanceof OtherDaemonKeptError ? otherDaemonKeptMessage() : undefined;
}

async function engineSocketListens(socketPath: string): Promise<boolean> {
  const probed = Promise.withResolvers<boolean>();
  const probe = connect(socketPath);
  probe.once("connect", () => {
    probe.destroy();
    probed.resolve(true);
  });
  probe.once("error", (error: NodeJS.ErrnoException) => probed.resolve(error.code !== "ECONNREFUSED" && error.code !== "ENOENT"));
  return await probed.promise;
}

async function recordedDaemonMayRun(state: DaemonState, machine: DaemonReadMachine): Promise<boolean> {
  if (processState(state.pid, machine.kill) === "gone") return false;
  if (machine.platform === "win32") return enginePipeExists(state, machine);
  return machine.platform !== "linux" || await engineSocketListens(state.kernelSocketPath);
}

/**
 * The daemon the home records, when a hook already waited its whole wait for it and left an event it has not taken
 * since (`untakenFor`): its event loop has not run since then, so a hook asks it nothing and leaves its event behind
 * that one.
 */
export async function daemonLeftEventUntaken(machine?: DaemonReadMachine): Promise<DaemonState | undefined> {
  const read = machine ?? DEFAULT_READ_MACHINE;
  const home = defaultRerailHome(read.env);
  const context = machine === undefined ? scopedHookContext.getStore() : undefined;
  if (context !== undefined && context.untaken.has(home)) return context.untaken.get(home);
  const state = await readDaemonState(join(home, DAEMON_STATE_FILE), read.platform).catch(() => undefined);
  const result = state?.untakenFolder !== undefined && untakenFor(home, state.pid, state.untakenFolder) && await recordedDaemonMayRun(state, read)
    ? state
    : undefined;
  context?.untaken.set(home, result);
  return result;
}

export type FastProbeResult =
  | { status: "running"; state: DaemonState; health: DaemonHealth }
  | { status: "absent" }
  | { status: "slow"; home: string; stateFile: string; state: DaemonState; first?: Extract<DaemonLookup, { status: "unresponsive" | "refused" }> };

/**
 * Fast-path probe of the default machine's recorded daemon without loading lifecycle/git/native code.
 * Handles the healthy-daemon and clean-absent cases directly; delegates unresponsive, refused, or
 * pre-proof daemons to the full lifecycle path.
 */
async function probeRecordedOnDefaultMachine(deadline: number | undefined): Promise<FastProbeResult> {
  const read = DEFAULT_READ_MACHINE;
  const home = defaultRerailHome(read.env);
  const stateFile = join(home, DAEMON_STATE_FILE);
  const state = await readDaemonState(stateFile, read.platform);
  if (state === undefined) return { status: "absent" };
  const provedSince = deadline === undefined ? undefined : deadline - HOOK_DAEMON_WAIT_MS;
  const probeDeadline = Date.now() + PROBE_TIMEOUT_MS;
  const recorded = await proofVerdict(state, read, { timeoutMs: PROBE_TIMEOUT_MS, provedSince });
  if (recorded === "gone") {
    clearScopedDaemonCache();
    await rm(stateFile, { force: true });
    return { status: "absent" };
  }
  if (recorded === "silent") {
    clearScopedDaemonCache();
    return { status: "slow", home, stateFile, state, first: { status: "unresponsive", state } };
  }
  if (recorded === "no-proof") {
    clearScopedDaemonCache();
    return { status: "slow", home, stateFile, state };
  }
  const probe = await probeDaemon(state, { timeoutMs: Math.max(0, probeDeadline - Date.now()) });
  if (probe.status === "refused") {
    clearScopedDaemonCache();
    return { status: "slow", home, stateFile, state, first: { status: "refused", state } };
  }
  if (probe.status === "unreachable") {
    clearScopedDaemonCache();
    return { status: "slow", home, stateFile, state, first: { status: "unresponsive", state } };
  }
  if (probe.health.pid !== state.pid) {
    clearScopedDaemonCache();
    await rm(stateFile, { force: true });
    return { status: "absent" };
  }
  return { status: "running", state, health: probe.health };
}

async function authenticatedHookState(replaceOtherPackage: boolean): Promise<DaemonState | undefined> {
  const context = scopedHookContext.getStore();
  if (context === undefined || context.authenticated.size === 0) return undefined;
  const read = DEFAULT_READ_MACHINE;
  const state = await readDaemonState(join(defaultRerailHome(read.env), DAEMON_STATE_FILE), read.platform);
  if (state === undefined) return undefined;
  const key = authenticatedDaemonKey(state);
  if (key === undefined || !context.authenticated.has(key)) return undefined;
  if (replaceOtherPackage && !await daemonUsesPackageRoot(state, PACKAGE_ROOT)) return undefined;
  return state;
}

/**
 * The engine endpoint for a hook after a session's start, or why there is none.
 * Resolves the common running-daemon and absent cases without loading start/stop/git modules.
 */
export async function runningDaemonEngineEndpoint(
  deadline?: number,
  machine?: DaemonMachine,
  replaceOtherPackage = true,
): Promise<HookDaemon> {
  if (machine !== undefined) {
    const { runningDaemonEngineEndpointFull } = await import("./daemon-lifecycle.js");
    return await runningDaemonEngineEndpointFull(deadline, machine, replaceOtherPackage);
  }
  const verified = await authenticatedHookState(true);
  if (verified !== undefined) return { status: "running", endpoint: engineEndpointOf(verified) };
  const fast = await probeRecordedOnDefaultMachine(deadline);
  if (fast.status === "absent") return { status: "absent" };
  if (fast.status === "running" && await daemonUsesPackageRoot(fast.state, PACKAGE_ROOT)) {
    return { status: "running", endpoint: engineEndpointOf(fast.state) };
  }
  const { finishRunningDaemonEndpoint } = await import("./daemon-lifecycle.js");
  return await finishRunningDaemonEndpoint(fast, deadline, replaceOtherPackage);
}

/**
 * The engine endpoint main host clients send events to, starting or replacing the daemon when needed.
 * Resolves an already-running compatible daemon without loading start/stop/git modules.
 */
export async function daemonEngineEndpoint(
  replaceOtherPackage: boolean,
  deadline?: number,
  machine?: DaemonMachine,
): Promise<EngineEndpoint> {
  if (machine !== undefined) {
    const { daemonEngineEndpointFull } = await import("./daemon-lifecycle.js");
    return await daemonEngineEndpointFull(replaceOtherPackage, deadline, machine);
  }
  const verified = await authenticatedHookState(replaceOtherPackage);
  if (verified !== undefined) return engineEndpointOf(verified);
  const fast = await probeRecordedOnDefaultMachine(deadline);
  if (fast.status === "running" && (!replaceOtherPackage || await daemonUsesPackageRoot(fast.state, PACKAGE_ROOT))) {
    return engineEndpointOf(fast.state);
  }
  const { daemonEngineEndpointFull } = await import("./daemon-lifecycle.js");
  return await daemonEngineEndpointFull(replaceOtherPackage, deadline, undefined, fast);
}

/**
 * The endpoint for an engine socket named outright (`RERAIL_ENGINE_SOCKET` or a test path).
 * On macOS and Linux, reads `daemon.json` directly without loading Windows pipe-proof or lifecycle modules.
 */
export async function engineEndpointAt(
  socketPath: string,
  deadline?: number,
  machine?: DaemonMachine,
): Promise<EngineEndpoint> {
  if (machine !== undefined || process.platform === "win32") {
    const { engineEndpointAtFull } = await import("./daemon-lifecycle.js");
    return await engineEndpointAtFull(socketPath, deadline, machine);
  }
  const home = defaultRerailHome(process.env);
  const state = await readDaemonState(join(home, DAEMON_STATE_FILE), process.platform).catch(() => undefined);
  return state !== undefined && resolve(state.kernelSocketPath) === resolve(socketPath) ? engineEndpointOf(state) : { socketPath };
}
